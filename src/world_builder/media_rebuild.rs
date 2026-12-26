//! Rebuilding the shown world when the outside-media policy switches
//! (#1976).
//!
//! Whether pictures and sounds from other websites load is
//! [`crate::guest::effective_external`]: a guest's visit decides for a
//! guest, the saved setting for everyone else. [`super::asset_failure`]
//! stamps it into the request path every frame - but a world asks for its
//! pictures, its sounds and its ground's textures once, as it is built, and
//! a refused asset leaves nothing behind to ask again. So a switch used to
//! apply only from the next world. The owner's decision of 2026-12-02: when
//! the effective policy changes while a world is shown, build that world
//! again, for a guest and a signed-in viewer alike.
//!
//! ## Only where it can change anything
//!
//! A world that never asked for anything at a web address - no picture, no
//! sound, no soundtrack, no ground layer - looks the same under either
//! policy, so a switch there only adopts the new policy: anything not yet
//! asked for is asked under it anyway. The image and audio caches remember
//! whether a web address was asked for, allowed or refused, since the world
//! was entered or last rebuilt.
//!
//! ## What the rebuild is
//!
//! [`rebuild_on_media_policy_change`] compares the policy with the one the
//! shown world was built under ([`MediaRebuildState`]) and, on a change,
//! first holds the player, then - once the hold has frozen the body - asks
//! for:
//!
//! - **A full compile** ([`ReplanRequest`]), which `compile_room_record`
//!   takes as a record change from an empty `CompiledWorld` - without
//!   stamping `LiveRoomRecord`, whose stamp is read by the undo capture, the
//!   peer broadcast, the ambient settle window and the record's other
//!   followers. Every sign, part, particle and construct sound is spawned
//!   again and asks again.
//! - **Fresh materials.** The part material caches hand a cached material
//!   back without asking the image cache at all (one painted with an
//!   outside picture when the switch was on, one left blank when it was
//!   off), so they are emptied first; and so are the instance sets' baked forms,
//!   where a set's item carries something from a web address.
//! - **The soundtrack dispatched again**, where it is on another website
//!   (`loading::AmbientRebakePending`), behind a fresh quiet window: refused,
//!   it publishes its silence and the bed stops; allowed, it is fetched and
//!   plays.
//! - **The ground repainted**, where a layer is on another website
//!   ([`crate::terrain::RepaintGround`]): the four layers bake and lay again
//!   over the standing heightmap.
//!
//! Contact sounds read the policy as they play, so they need nothing here.
//! A fetch already out when the switch goes off is dropped as it lands by
//! the image and audio caches and the ground's own fetch.
//!
//! ## The player is held
//!
//! The ground's heightfield stands throughout, but the world's own colliders
//! (a roof, a bridge, an instanced street's shells, the water a boat floats
//! on) are gone until the compile and the instance sets have spawned them
//! again. So the rebuild is held behind the portal arrival gate (#1231 f20):
//! a [`TravelingTo`] in the [`TravelPhase::Rebuilding`] phase freezes the
//! chassis and veils the scene. The colliders are taken down only once the
//! freeze is in effect, and [`RebuildGate`] - asked by
//! `player::release_travel_on_arrival` - lets go when the compile has
//! finished and every instance set is drawn, or at
//! [`REBUILD_HOLD_DEADLINE_SECS`]. The release leaves the player where they
//! stand and gives the body back the momentum it had ([`HeldMomentum`]).

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use avian3d::prelude::{AngularVelocity, LinearVelocity, RigidBody, RigidBodyDisabled};

use super::audio_resolver::BlobAudioCache;
use super::compile::ReplanRequest;
use super::image_cache::BlobImageCache;
use super::instances::InstanceBuilds;
use super::lsystem::LSystemMaterialCache;
use super::prim_cache::PrimMaterialCache;
use super::shape::ShapeMaterialCache;
use crate::guest::GuestVisit;
use crate::pds::{
    Placement, RoomRecord, SovereignAssetReference, SovereignAudioConfig, SovereignTextureConfig,
};
use crate::player::HeldMomentum;
use crate::state::{
    CurrentRoomDid, LiveAvatarRecord, LiveRoomRecord, LocalPlayer, LocalSettings, TravelPhase,
    TravelingTo,
};

/// How long a rebuild may hold the player before it lets go regardless, in
/// the shape of the re-roll announcement's own deadline: generously past
/// any rebuild seen, so that only a rebuild that can never finish - a set
/// that never draws, a compile that never ends - is cut short.
pub(crate) const REBUILD_HOLD_DEADLINE_SECS: f64 = 60.0;

/// A rebuild under way.
#[derive(Clone, Copy, Debug, PartialEq)]
struct RebuildHold {
    /// `Time::elapsed_secs_f64` when it was asked for.
    since_secs: f64,
    /// Whether the rebuild has been sent: the replan and the rest. Not until
    /// the hold has frozen the body.
    sent: bool,
    /// Whether anything holds the player: a rebuild's own marker or a
    /// journey's. Nothing does without a world to name, and then the
    /// rebuild is sent at once.
    holding: bool,
}

/// The outside-media policy the shown world was built under, and the
/// rebuild under way, if any.
///
/// `built` is `None` until the first frame in `InGame`, which adopts the
/// policy as it stands: the world on screen was built under it, during
/// `Loading`. Reset on leaving `InGame` ([`forget_built_media_policy`]), so
/// the next world's first frame adopts afresh. A portal travel or a world
/// load builds under the policy standing then, which is this one - neither
/// changes it, so neither rebuilds.
#[derive(Resource, Default, Debug, Clone, Copy, PartialEq)]
pub(crate) struct MediaRebuildState {
    built: Option<bool>,
    hold: Option<RebuildHold>,
}

impl MediaRebuildState {
    /// The policy the shown world was built under, if one is shown.
    #[cfg(test)]
    pub(crate) fn built(&self) -> Option<bool> {
        self.built
    }

    /// Whether a rebuild was asked for and is not yet let go: `Some(sent)`.
    #[cfg(test)]
    pub(crate) fn rebuilding(&self) -> Option<bool> {
        self.hold.map(|hold| hold.sent)
    }

    /// A rebuild sent at `since_secs`, for a test of its gate.
    #[cfg(test)]
    pub(crate) fn sent_at(since_secs: f64) -> Self {
        Self {
            built: Some(true),
            hold: Some(RebuildHold {
                since_secs,
                sent: true,
                holding: true,
            }),
        }
    }
}

/// What a rebuild sends, once the player is held.
#[derive(SystemParam)]
pub(crate) struct RebuildSteps<'w> {
    record: Option<Res<'w, LiveRoomRecord>>,
    replan: ResMut<'w, ReplanRequest>,
    lsystem_materials: ResMut<'w, LSystemMaterialCache>,
    shape_materials: ResMut<'w, ShapeMaterialCache>,
    prim_materials: ResMut<'w, PrimMaterialCache>,
    images: ResMut<'w, BlobImageCache>,
    audio: ResMut<'w, BlobAudioCache>,
    /// `Option`: test apps that build no instance sets leave it out.
    instances: Option<ResMut<'w, InstanceBuilds>>,
    /// `Option`, as the next: the soundtrack pipeline lives in the app, not
    /// this plugin.
    ambient: Option<ResMut<'w, crate::loading::AmbientRebakePending>>,
    settle: Option<ResMut<'w, crate::loading::AmbientSettle>>,
}

impl RebuildSteps<'_> {
    /// Whether the world on screen holds anything the policy decides: a
    /// web address asked for since it was entered or last rebuilt, or a
    /// soundtrack or a ground layer at one.
    fn could_change(&self) -> bool {
        self.images.asked_external()
            || self.audio.asked_external()
            || self.record.as_deref().is_some_and(|record| {
                outside_soundtrack(&record.0).is_some() || has_outside_ground_layer(&record.0)
            })
    }

    /// Ask for the shown world to be built again under `allow`.
    fn send(&mut self, commands: &mut Commands, allow: bool) {
        let Some(record) = self.record.as_deref() else {
            return;
        };
        let record = &record.0;
        info!(
            "Outside media switched {} - rebuilding the world",
            if allow { "on" } else { "off" }
        );
        self.replan.request();
        self.lsystem_materials.clear();
        self.shape_materials.clear();
        self.prim_materials.clear();
        if instance_sets_ask_the_web(record)
            && let Some(instances) = self.instances.as_mut()
        {
            instances.forget_forms();
        }
        // The compile asks again for all it shows: what it asks counts anew.
        self.images
            .bypass_change_detection()
            .forget_asked_external();
        self.audio.bypass_change_detection().forget_asked_external();
        if let Some(audio) = outside_soundtrack(record)
            && let Some(ambient) = self.ambient.as_mut()
        {
            ambient.request(audio.clone());
            // The new bed is born after the compile's stall, not inside it.
            if let Some(settle) = self.settle.as_mut() {
                settle.arm_for_rebuild();
            }
            // A failure explained the soundtrack as it was asked for before;
            // the dispatch writes its own outcome.
            commands.remove_resource::<crate::loading::AmbientResolveFailed>();
        }
        if has_outside_ground_layer(record) {
            commands.insert_resource(crate::terrain::RepaintGround);
        }
        // The arrival gate releases on `WorldCompiled`, which still stands
        // from the build being replaced.
        commands.remove_resource::<super::WorldCompiled>();
    }
}

/// Who a rebuild holds, and whether the hold has taken.
#[allow(clippy::type_complexity)]
#[derive(SystemParam)]
pub(crate) struct HoldArm<'w, 's> {
    room: Option<Res<'w, CurrentRoomDid>>,
    traveling: Option<Res<'w, TravelingTo>>,
    live: Option<Res<'w, LiveAvatarRecord>>,
    time: Option<Res<'w, Time>>,
    players: Query<
        'w,
        's,
        (
            Entity,
            &'static LinearVelocity,
            &'static AngularVelocity,
            Has<RigidBody>,
            Has<RigidBodyDisabled>,
        ),
        With<LocalPlayer>,
    >,
}

impl HoldArm<'_, '_> {
    fn now_secs(&self) -> f64 {
        self.time.as_deref().map_or(0.0, Time::elapsed_secs_f64)
    }

    /// Hold the player for a rebuild, and say whether anything holds them.
    /// A journey already holds them behind the same gate, and lands them at
    /// rest. Otherwise the rebuild's own marker holds them, and the body
    /// keeps the momentum it had, to be given back where it stands.
    fn hold(&self, commands: &mut Commands) -> bool {
        if self.traveling.is_some() {
            return true;
        }
        let Some(room) = self.room.as_deref() else {
            return false;
        };
        commands.insert_resource(TravelingTo {
            target_did: room.0.clone(),
            target_pos: None,
            target_label: None,
            phase: TravelPhase::Rebuilding,
        });
        let chassis = self
            .live
            .as_deref()
            .map(|live| live.0.locomotion.kind_tag());
        // Not over a momentum photo mode already keeps (#1973): that body
        // is frozen at no speed now, and what it was doing is the kept one,
        // which this rebuild's release gives back.
        for (entity, linear, angular, _, _) in &self.players {
            commands
                .entity(entity)
                .try_insert_if_new(HeldMomentum::new(linear.0, angular.0, chassis));
        }
        true
    }

    /// Whether every local body the physics moves is frozen.
    fn frozen(&self) -> bool {
        self.players
            .iter()
            .all(|(_, _, _, body, disabled)| !body || disabled)
    }
}

/// The world's soundtrack, where it is fetched from another website.
fn outside_soundtrack(record: &RoomRecord) -> Option<&SovereignAudioConfig> {
    let audio = &record.environment.ambient_audio;
    matches!(
        audio,
        SovereignAudioConfig::Referenced {
            source: SovereignAssetReference::Url { .. }
        }
    )
    .then_some(audio)
}

/// Whether one of the ground's layers is fetched from another website.
fn has_outside_ground_layer(record: &RoomRecord) -> bool {
    crate::pds::find_terrain_config(record).is_some_and(|terrain| {
        terrain.material.layers.iter().any(|layer| {
            layer.is_fetched()
                && matches!(
                    layer,
                    SovereignTextureConfig::Referenced {
                        source: SovereignAssetReference::Url { .. }
                    }
                )
        })
    })
}

/// The wire tag of a web-address reference, wherever a generator carries
/// one: a part's texture, a sign's picture, a particle's sprite, a sound.
const URL_TAG: &str = "network.symbios.sign.url";

/// Whether an instance set's item carries anything from a web address, at
/// any depth - read off the item's wire form, so every kind and every slot
/// that can hold a reference is covered by the one rule the wire has.
fn instance_sets_ask_the_web(record: &RoomRecord) -> bool {
    fn names_a_url(value: &serde_json::Value) -> bool {
        match value {
            serde_json::Value::Object(map) => {
                // Words and the textures drawn here are written as an address
                // too, one nobody asks (#2084, #2095).
                let nobodys = |url: &str| {
                    crate::pds::sign_words::is_words(url)
                        || crate::pds::drawn_texture::is_drawn_address(url)
                };
                let url = map.get("url").and_then(serde_json::Value::as_str);
                map.get("$type").and_then(serde_json::Value::as_str) == Some(URL_TAG)
                    && !url.is_some_and(nobodys)
                    || map.values().any(names_a_url)
            }
            serde_json::Value::Array(items) => items.iter().any(names_a_url),
            _ => false,
        }
    }
    record.placements.iter().any(|placement| {
        let Placement::Instances { generator_ref, .. } = placement else {
            return false;
        };
        record
            .generators
            .get(generator_ref)
            .and_then(|generator| serde_json::to_value(generator).ok())
            .is_some_and(|wire| names_a_url(&wire))
    })
}

/// Build the shown world again when the effective outside-media policy
/// changes (#1976). Registered in `InGame` only: the login backdrop and the
/// loading screen build under whatever stands, and the first `InGame` frame
/// adopts it.
///
/// Two steps. On the switch the player is held; once the hold has frozen
/// the body - the same frame where it already was frozen, the next where
/// the freeze is only queued - the rebuild is sent, so no physics step runs
/// with the world's colliders gone and the body loose. At most once a frame,
/// in either direction; a switch back while a rebuild is under way asks
/// again, and the compile reads the policy as it builds, so the world ends
/// up built under the policy standing last.
pub(crate) fn rebuild_on_media_policy_change(
    mut commands: Commands,
    (settings, guest): (Res<LocalSettings>, Option<Res<GuestVisit>>),
    mut state: ResMut<MediaRebuildState>,
    arm: HoldArm,
    mut steps: RebuildSteps,
) {
    let now = crate::guest::effective_external(&settings, guest.as_deref());
    let secs = arm.now_secs();
    if state.built != Some(now) {
        let before = state.built.replace(now);
        if before.is_some() {
            if steps.could_change() {
                let holding = arm.hold(&mut commands);
                state.hold = Some(RebuildHold {
                    since_secs: secs,
                    sent: false,
                    holding,
                });
            } else {
                info!(
                    "Outside media switched {} - nothing in this world is from another \
                     website, so nothing is rebuilt",
                    if now { "on" } else { "off" }
                );
            }
        }
    }
    let Some(hold) = state.hold else {
        return;
    };
    if !hold.sent {
        let expired = secs - hold.since_secs > REBUILD_HOLD_DEADLINE_SECS;
        if !hold.holding || arm.frozen() || expired {
            steps.send(&mut commands, now);
            state.hold = Some(RebuildHold { sent: true, ..hold });
        }
    } else if arm.traveling.is_none() {
        // Nothing holds the player any more - the rebuild was never held,
        // or the journey that held it has ended - so nothing is let go.
        state.hold = None;
    }
}

/// Forget the policy the shown world was built under, and any rebuild, on
/// leaving `InGame`: the next world's first frame adopts the policy it was
/// built under, and what it asks for counts afresh.
pub(crate) fn forget_built_media_policy(
    mut state: ResMut<MediaRebuildState>,
    mut images: ResMut<BlobImageCache>,
    mut audio: ResMut<BlobAudioCache>,
) {
    if *state != MediaRebuildState::default() {
        *state = MediaRebuildState::default();
    }
    images.bypass_change_detection().forget_asked_external();
    audio.bypass_change_detection().forget_asked_external();
}

/// The facts a rebuild's hold is let go on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct RebuildFacts {
    /// Seconds since the rebuild was asked for, if one is known.
    pub(crate) elapsed_secs: Option<f64>,
    /// Whether the rebuild has been sent (true where none is known).
    pub(crate) sent: bool,
    /// Whether a replan still waits for the compile to take it.
    pub(crate) replan_pending: bool,
    /// Whether `WorldCompiled` stands, and whether it was put back since the
    /// gate last looked: the frame the compile ends is the frame its last
    /// instance anchors appear, before their sets have started.
    pub(crate) compiled: bool,
    pub(crate) compiled_fresh: bool,
    /// Whether every instance set is drawn.
    pub(crate) instances_idle: bool,
}

/// Whether a rebuild's hold may be let go: the world built again - its
/// compile done, a frame old, nothing still to take, every instance set
/// drawn - or the deadline passed. No heightmap is asked for: a rebuild
/// regenerates no ground and moves nobody (#1976).
pub(crate) fn rebuild_settled(facts: RebuildFacts) -> bool {
    if facts
        .elapsed_secs
        .is_some_and(|secs| secs > REBUILD_HOLD_DEADLINE_SECS)
    {
        return true;
    }
    facts.sent
        && !facts.replan_pending
        && facts.compiled
        && !facts.compiled_fresh
        && facts.instances_idle
}

/// The arrival gate's half for a rebuild in place (#1976): asked by
/// `player::release_travel_on_arrival` while the marker reads
/// [`TravelPhase::Rebuilding`].
#[derive(SystemParam)]
pub(crate) struct RebuildGate<'w, 's> {
    state: Option<ResMut<'w, MediaRebuildState>>,
    compiled: Option<Res<'w, super::WorldCompiled>>,
    instances: Option<Res<'w, InstanceBuilds>>,
    replan: Option<Res<'w, ReplanRequest>>,
    time: Option<Res<'w, Time>>,
    held: Query<'w, 's, &'static mut HeldMomentum, With<LocalPlayer>>,
}

impl RebuildGate<'_, '_> {
    /// The facts as they stand.
    fn facts(&self) -> RebuildFacts {
        let hold = self.state.as_deref().and_then(|state| state.hold);
        let now = self.time.as_deref().map(Time::elapsed_secs_f64);
        RebuildFacts {
            elapsed_secs: hold.zip(now).map(|(hold, now)| now - hold.since_secs),
            sent: hold.is_none_or(|hold| hold.sent),
            replan_pending: self
                .replan
                .as_deref()
                .is_some_and(ReplanRequest::is_pending),
            compiled: self.compiled.is_some(),
            compiled_fresh: self.compiled.as_ref().is_some_and(|c| c.is_changed()),
            instances_idle: self
                .instances
                .as_deref()
                .is_none_or(InstanceBuilds::is_idle),
        }
    }

    /// Let the rebuild's hold go once the world is built again: the marker
    /// goes, the rebuild is over, and the body is told its momentum is its
    /// own again. Whether it was let go.
    pub(crate) fn release_when_built(&mut self, commands: &mut Commands) -> bool {
        if !rebuild_settled(self.facts()) {
            return false;
        }
        commands.remove_resource::<TravelingTo>();
        if let Some(state) = self.state.as_mut()
            && state.hold.is_some()
        {
            state.hold = None;
        }
        for mut momentum in &mut self.held {
            momentum.release();
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pds::{Fp3, Fp4, Generator, GeneratorKind, Placement, TransformData};
    use crate::state::AppState;
    use crate::world_builder::image_cache::{
        BlobImageEntry, BlobImageKey, SamplerFilter, SignSourceKey,
    };

    /// A scheme `reqwest` refuses before any lookup: a fetch a test provokes
    /// never leaves the machine.
    const OUTSIDE_SIGN: &str = "offline:sign.png";
    const OUTSIDE_PART: &str = "offline:part.png";
    const OUTSIDE_FILLER: &str = "offline:filler.png";
    const OUTSIDE_BED: &str = "offline:bed.ogg";
    const OUTSIDE_GROUND: &str = "offline:ground.png";

    fn url(at: &str) -> SovereignAssetReference {
        SovereignAssetReference::Url { url: at.into() }
    }

    /// A seeded world whose soundtrack and first ground layer are on another
    /// website.
    fn outside_world() -> RoomRecord {
        let mut record = crate::seeded_defaults::build_room_for_did("did:plc:owner");
        record.environment.ambient_audio = SovereignAudioConfig::Referenced {
            source: url(OUTSIDE_BED),
        };
        for generator in record.generators.values_mut() {
            if let GeneratorKind::Terrain(terrain) = &mut generator.kind {
                terrain.material.layers[0] = SovereignTextureConfig::Referenced {
                    source: url(OUTSIDE_GROUND),
                };
            }
        }
        record
    }

    /// The detector over `record`, in the app's states, with a world on
    /// screen: its finished compile and a player moving, whose body the
    /// physics does not move (so the hold counts as taken at once).
    fn detector_app(record: RoomRecord) -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::state::app::StatesPlugin));
        app.init_state::<AppState>()
            .init_resource::<LocalSettings>()
            .init_resource::<MediaRebuildState>()
            .init_resource::<ReplanRequest>()
            .init_resource::<LSystemMaterialCache>()
            .init_resource::<ShapeMaterialCache>()
            .init_resource::<PrimMaterialCache>()
            .init_resource::<BlobImageCache>()
            .init_resource::<BlobAudioCache>()
            .init_resource::<crate::loading::AmbientRebakePending>()
            .insert_resource(crate::loading::AmbientSettle::drained())
            .insert_resource(LiveRoomRecord(record))
            .insert_resource(CurrentRoomDid("did:plc:owner".into()))
            .insert_resource(super::super::WorldCompiled)
            .add_systems(
                Update,
                rebuild_on_media_policy_change.run_if(in_state(AppState::InGame)),
            )
            .add_systems(OnExit(AppState::InGame), forget_built_media_policy);
        app.world_mut().spawn((
            LocalPlayer,
            LinearVelocity(Vec3::new(0.0, 0.0, 40.0)),
            AngularVelocity(Vec3::new(0.0, 0.2, 0.0)),
        ));
        app
    }

    fn enter(app: &mut App, state: AppState) {
        app.world_mut()
            .resource_mut::<NextState<AppState>>()
            .set(state);
        app.update();
    }

    fn switch(app: &mut App, on: bool) {
        app.world_mut()
            .resource_mut::<LocalSettings>()
            .load_external_assets = on;
    }

    /// A sound at a web address asked for and refused, as a construct's
    /// would be: what tells the switch this world has something to change.
    fn ask_for_a_web_sound(app: &mut App) {
        use bevy::ecs::system::RunSystemOnce;
        app.world_mut()
            .resource_mut::<BlobAudioCache>()
            .stamp_external(false);
        app.world_mut()
            .run_system_once(
                |mut commands: Commands, mut cache: ResMut<BlobAudioCache>| {
                    super::super::audio_resolver::request_blob_audio(
                        &mut commands,
                        &mut cache,
                        &url("offline:hum.ogg"),
                        super::super::audio_resolver::AudioReferenceTarget::AmbientHandle,
                    );
                },
            )
            .expect("the request runs");
    }

    /// Every trace a rebuild leaves, as one value.
    #[derive(Debug, PartialEq, Eq)]
    struct Asked {
        replan: bool,
        soundtrack: bool,
        ground: bool,
        held: bool,
        gate_open: bool,
    }

    fn asked(app: &App) -> Asked {
        let world = app.world();
        Asked {
            replan: world.resource::<ReplanRequest>().is_pending(),
            soundtrack: world
                .resource::<crate::loading::AmbientRebakePending>()
                .waiting()
                .is_some(),
            ground: world.contains_resource::<crate::terrain::RepaintGround>(),
            held: world
                .get_resource::<TravelingTo>()
                .is_some_and(|t| t.phase == TravelPhase::Rebuilding),
            gate_open: !world.contains_resource::<super::super::WorldCompiled>(),
        }
    }

    const NOTHING: Asked = Asked {
        replan: false,
        soundtrack: false,
        ground: false,
        held: false,
        gate_open: false,
    };

    const EVERYTHING: Asked = Asked {
        replan: true,
        soundtrack: true,
        ground: true,
        held: true,
        gate_open: true,
    };

    /// Undo everything a rebuild asked for, as its consumers would.
    fn answer(app: &mut App) {
        let world = app.world_mut();
        *world.resource_mut::<ReplanRequest>() = ReplanRequest::default();
        *world.resource_mut::<crate::loading::AmbientRebakePending>() = Default::default();
        world.remove_resource::<crate::terrain::RepaintGround>();
        world.remove_resource::<TravelingTo>();
        world.insert_resource(super::super::WorldCompiled);
    }

    /// Fill each of the three part material caches with one material.
    fn fill_material_caches(app: &mut App) {
        let world = app.world_mut();
        world
            .resource_mut::<PrimMaterialCache>()
            .insert(7, 7, Handle::default());
        world.resource_mut::<LSystemMaterialCache>().insert(
            ("tree".into(), 0),
            7,
            Handle::default(),
        );
        world.resource_mut::<ShapeMaterialCache>().insert(
            ("house".into(), "wall".into()),
            7,
            Handle::default(),
        );
    }

    fn material_caches_empty(app: &App) -> [bool; 3] {
        let world = app.world();
        [
            world.resource::<PrimMaterialCache>().is_empty(),
            world.resource::<LSystemMaterialCache>().is_empty(),
            world.resource::<ShapeMaterialCache>().is_empty(),
        ]
    }

    /// **A switch in a world rebuilds it, once, and in both directions**
    /// (#1976): the full compile, the soundtrack behind a fresh quiet
    /// window, the ground, the hold and the player's kept momentum, with all
    /// three part material caches emptied - and nothing more on the frames
    /// after it.
    #[test]
    fn a_switch_rebuilds_once_each_way_and_empties_the_material_caches() {
        let mut app = detector_app(outside_world());
        enter(&mut app, AppState::InGame);
        app.update();
        assert_eq!(asked(&app), NOTHING, "entering the world rebuilt it");
        assert_eq!(
            app.world().resource::<MediaRebuildState>().built(),
            Some(true)
        );
        fill_material_caches(&mut app);

        switch(&mut app, false);
        app.update();
        assert_eq!(asked(&app), EVERYTHING);
        assert_eq!(
            material_caches_empty(&app),
            [true; 3],
            "a cached part material survived the switch (prim, L-system, shape)"
        );
        assert_eq!(
            app.world()
                .resource::<crate::loading::AmbientSettle>()
                .remaining(),
            0.4,
            "the soundtrack's quiet window was not armed again"
        );
        let traveling = app.world().resource::<TravelingTo>();
        assert_eq!(traveling.target_did, "did:plc:owner");
        let momentum = app
            .world_mut()
            .query::<&HeldMomentum>()
            .single(app.world())
            .copied()
            .expect("the player's momentum is kept");
        assert_eq!(momentum.linear, Vec3::new(0.0, 0.0, 40.0));
        assert_eq!(momentum.angular, Vec3::new(0.0, 0.2, 0.0));

        answer(&mut app);
        for _ in 0..3 {
            app.update();
        }
        assert_eq!(asked(&app), NOTHING, "one switch rebuilt more than once");

        switch(&mut app, true);
        app.update();
        assert_eq!(asked(&app), EVERYTHING, "switching back on rebuilt nothing");
    }

    /// **The colliders go only once the body is frozen** (#1976): the hold
    /// is armed on the switch, and the rebuild - the replan that takes the
    /// world's colliders down, and the rest - waits until the freeze is in
    /// effect on the local player, so no physics step runs with the body
    /// loose over a world that is not there. A switch back meanwhile asks
    /// nothing twice.
    #[test]
    fn the_rebuild_waits_for_the_freeze_before_the_colliders_go() {
        let mut app = detector_app(outside_world());
        let player = app
            .world_mut()
            .query_filtered::<Entity, With<LocalPlayer>>()
            .single(app.world())
            .expect("the player");
        app.world_mut()
            .entity_mut(player)
            .insert(RigidBody::Dynamic);
        enter(&mut app, AppState::InGame);
        app.update();

        switch(&mut app, false);
        app.update();
        let armed = Asked {
            held: true,
            ..NOTHING
        };
        assert_eq!(asked(&app), armed, "the rebuild went before the freeze");
        switch(&mut app, true);
        app.update();
        switch(&mut app, false);
        app.update();
        assert_eq!(asked(&app), armed, "the rebuild went before the freeze");

        app.world_mut().entity_mut(player).insert(RigidBodyDisabled);
        app.update();
        assert_eq!(
            asked(&app),
            EVERYTHING,
            "the freeze took and nothing was sent"
        );
        assert_eq!(
            app.world().resource::<MediaRebuildState>().rebuilding(),
            Some(true)
        );
    }

    /// **Nothing else rebuilds**: a switch on the login screen or while
    /// loading, the first frame in the world, a world load or a portal
    /// travel's record swap, and a return to a world after a switch made
    /// outside one.
    #[test]
    fn no_rebuild_outside_a_world_or_for_a_world_built_under_the_switch() {
        let mut app = detector_app(outside_world());
        switch(&mut app, false);
        app.update();
        assert_eq!(asked(&app), NOTHING, "the login screen");
        enter(&mut app, AppState::Loading);
        switch(&mut app, true);
        app.update();
        assert_eq!(asked(&app), NOTHING, "the loading screen");
        enter(&mut app, AppState::InGame);
        app.update();
        assert_eq!(asked(&app), NOTHING, "the first frames in the world");

        // A portal travel or a world load swaps the record: a new world,
        // built under the policy standing.
        let mut elsewhere = outside_world();
        elsewhere.environment.ambient_audio = SovereignAudioConfig::None;
        app.world_mut().resource_mut::<LiveRoomRecord>().0 = elsewhere;
        app.update();
        assert_eq!(asked(&app), NOTHING, "a record swap");

        enter(&mut app, AppState::Login);
        assert_eq!(app.world().resource::<MediaRebuildState>().built(), None);
        switch(&mut app, false);
        app.update();
        enter(&mut app, AppState::Loading);
        enter(&mut app, AppState::InGame);
        app.update();
        assert_eq!(asked(&app), NOTHING, "a world built after the switch");
    }

    /// **The trigger is the EFFECTIVE policy** (#1976): a guest's visit
    /// decides for a guest, so the saved setting moving under a guest builds
    /// nothing, and the visit's switch does.
    #[test]
    fn a_guests_visit_decides_what_rebuilds() {
        let mut app = detector_app(outside_world());
        app.insert_resource(GuestVisit::new(crate::guest::guest_did(3)));
        enter(&mut app, AppState::InGame);
        app.update();
        assert_eq!(
            app.world().resource::<MediaRebuildState>().built(),
            Some(false)
        );

        switch(&mut app, false);
        app.update();
        switch(&mut app, true);
        app.update();
        assert_eq!(
            asked(&app),
            NOTHING,
            "the saved setting decided for a guest"
        );

        app.world_mut().resource_mut::<GuestVisit>().external_media = true;
        app.update();
        assert_eq!(
            asked(&app),
            EVERYTHING,
            "the visit's switch rebuilt nothing"
        );
    }

    /// **A world with nothing from the web is not rebuilt** (#1976): no
    /// web address was asked for, and neither its soundtrack nor its ground
    /// is at one, so the switch only adopts the new policy. A web address
    /// asked for - a construct's sound here - makes the next switch rebuild,
    /// leaving the soundtrack and the ground alone; and a journey already
    /// under way keeps its own hold.
    #[test]
    fn only_a_world_that_asked_the_web_is_rebuilt() {
        let mut app = detector_app(crate::seeded_defaults::build_room_for_did("did:plc:owner"));
        enter(&mut app, AppState::InGame);
        app.update();
        switch(&mut app, false);
        app.update();
        assert_eq!(asked(&app), NOTHING, "a world with nothing from the web");
        assert_eq!(
            app.world().resource::<MediaRebuildState>().built(),
            Some(false),
            "the switch was not adopted"
        );

        ask_for_a_web_sound(&mut app);
        let journey = TravelingTo {
            target_did: "did:plc:alice".into(),
            target_pos: None,
            target_label: None,
            phase: TravelPhase::Building,
        };
        app.insert_resource(journey);
        switch(&mut app, true);
        app.update();
        let world = app.world();
        assert!(world.resource::<ReplanRequest>().is_pending());
        assert!(
            world
                .resource::<crate::loading::AmbientRebakePending>()
                .waiting()
                .is_none()
        );
        assert!(!world.contains_resource::<crate::terrain::RepaintGround>());
        assert!(!world.contains_resource::<super::super::WorldCompiled>());
        let traveling = world.resource::<TravelingTo>();
        assert_eq!(
            (traveling.phase, traveling.target_did.as_str()),
            (TravelPhase::Building, "did:plc:alice"),
            "the rebuild took over a journey's hold"
        );
        assert!(
            !world.resource::<BlobAudioCache>().asked_external(),
            "the rebuild did not start counting afresh"
        );
    }

    /// The instance sets' baked forms are let go only where a set's item
    /// carries something from a web address - at any depth, in any slot.
    #[test]
    fn instance_forms_go_only_for_a_set_that_asks_the_web() {
        let mut record = crate::seeded_defaults::build_room_for_did("did:plc:owner");
        record.generators.clear();
        let mut post = Generator::default_cuboid();
        record.generators.insert("post".into(), post.clone());
        record.placements = vec![Placement::Instances {
            generator_ref: "post".into(),
            transform: TransformData::default(),
            snap_to_terrain: true,
            solid: crate::pds::InstanceSolid::Shell,
            variants: Vec::new(),
            copies: Vec::new(),
            line: None,
        }];
        assert!(!instance_sets_ask_the_web(&record));
        let mut sign = GeneratorKind::default_sign();
        if let GeneratorKind::Sign { source, .. } = &mut sign {
            *source = url(OUTSIDE_SIGN);
        }
        post.children.push(Generator::from_kind(sign));
        record.generators.insert("post".into(), post);
        assert!(instance_sets_ask_the_web(&record));
    }

    // ---- The gate: when the hold lets go --------------------------------

    fn facts() -> RebuildFacts {
        RebuildFacts {
            elapsed_secs: Some(1.0),
            sent: true,
            replan_pending: false,
            compiled: true,
            compiled_fresh: false,
            instances_idle: true,
        }
    }

    /// The hold lets go on the world built again - sent, taken, compiled a
    /// frame ago, every instance set drawn - and on nothing less, unless the
    /// deadline has passed; no heightmap is among the facts.
    #[test]
    fn the_hold_lets_go_on_the_world_built_or_the_deadline() {
        assert!(rebuild_settled(facts()));
        for (what, short) in [
            (
                "not sent",
                RebuildFacts {
                    sent: false,
                    ..facts()
                },
            ),
            (
                "not taken",
                RebuildFacts {
                    replan_pending: true,
                    ..facts()
                },
            ),
            (
                "not compiled",
                RebuildFacts {
                    compiled: false,
                    ..facts()
                },
            ),
            (
                "compiled this frame",
                RebuildFacts {
                    compiled_fresh: true,
                    ..facts()
                },
            ),
            (
                "sets still drawing",
                RebuildFacts {
                    instances_idle: false,
                    ..facts()
                },
            ),
        ] {
            assert!(!rebuild_settled(short), "let go: {what}");
            let late = RebuildFacts {
                elapsed_secs: Some(REBUILD_HOLD_DEADLINE_SECS + 1.0),
                ..short
            };
            assert!(rebuild_settled(late), "held past the deadline: {what}");
        }
    }

    /// **The hold waits for the instance sets** (#1976): the compile done,
    /// its last anchors' sets are only starting, and their shells are what a
    /// player on an instanced street stands on. The hold never lets go
    /// while a set is still drawing.
    #[test]
    fn the_hold_waits_for_the_instance_sets() {
        use crate::world_builder::instances::test_support::{anchor, instances_app};
        let mut app = instances_app(vec![vec![
            crate::pds::InstanceCopy::at(0.0, 0.0, 0.0),
            crate::pds::InstanceCopy::at(4.0, 0.0, 0.0),
        ]]);
        app.insert_resource(MediaRebuildState::sent_at(0.0))
            .insert_resource(super::super::WorldCompiled)
            .insert_resource(TravelingTo {
                target_did: "did:plc:instances".into(),
                target_pos: None,
                target_label: None,
                phase: TravelPhase::Rebuilding,
            })
            .add_systems(
                Update,
                |mut commands: Commands,
                 traveling: Option<Res<TravelingTo>>,
                 mut gate: RebuildGate| {
                    if traveling.is_some_and(|t| t.phase == TravelPhase::Rebuilding) {
                        gate.release_when_built(&mut commands);
                    }
                },
            );
        anchor(&mut app, 0);
        let mut held_while_drawing = 0;
        for _ in 0..400 {
            app.update();
            let world = app.world();
            let idle = world.resource::<InstanceBuilds>().is_idle();
            let held = world.contains_resource::<TravelingTo>();
            assert!(held || idle, "let go while a set was still drawing");
            if held && !idle {
                held_while_drawing += 1;
            }
            if !held {
                break;
            }
        }
        assert!(held_while_drawing > 0, "the fixture: the set drew at once");
        assert!(
            !app.world().contains_resource::<TravelingTo>(),
            "never let go"
        );
        assert_eq!(
            app.world().resource::<MediaRebuildState>().rebuilding(),
            None
        );
    }

    // ---- The compile: what the rebuild shows -----------------------------

    fn at(x: f32, generator: &str) -> Placement {
        Placement::Absolute {
            generator_ref: generator.to_string(),
            transform: TransformData {
                translation: Fp3([x, 0.0, 0.0]),
                rotation: Fp4([0.0, 0.0, 0.0, 1.0]),
                scale: Fp3([1.0, 1.0, 1.0]),
            },
            snap_to_terrain: false,
            avoid_water: false,
            avoid_water_clearance: crate::pds::Fp(0.0),
            seed: None,
            params: Default::default(),
            size: Default::default(),
        }
    }

    fn textured_cuboid(at: &str) -> Generator {
        let mut part = GeneratorKind::default_cuboid();
        if let GeneratorKind::Cuboid { common, .. } = &mut part {
            common.material.texture = SovereignTextureConfig::Referenced { source: url(at) };
        }
        Generator::from_kind(part)
    }

    /// A world of a sign showing an outside picture and a part whose
    /// texture is one - the two ways a picture reaches a world: a material
    /// built fresh each time, and a material the part cache keeps.
    fn pictured_world() -> RoomRecord {
        let mut sign = GeneratorKind::default_sign();
        if let GeneratorKind::Sign { source, .. } = &mut sign {
            *source = url(OUTSIDE_SIGN);
        }
        let mut record = crate::seeded_defaults::build_room_for_did("did:plc:owner");
        record.generators.clear();
        record
            .generators
            .insert("sign".into(), Generator::from_kind(sign));
        record
            .generators
            .insert("part".into(), textured_cuboid(OUTSIDE_PART));
        record.placements = vec![at(0.0, "sign"), at(4.0, "part")];
        record
    }

    /// The pictured world and thousands of parts whose outside texture was
    /// never fetched: a compile too long for one slice, with a fetch out.
    fn crowded_world() -> RoomRecord {
        let mut record = pictured_world();
        record
            .generators
            .insert("filler".into(), textured_cuboid(OUTSIDE_FILLER));
        record
            .placements
            .extend((0..4000).map(|i| at(10.0 + i as f32 * 2.0, "filler")));
        record
    }

    fn key(at: &str) -> BlobImageKey {
        BlobImageKey {
            source: SignSourceKey::Url(at.into()),
            filter: SamplerFilter::Linear,
        }
    }

    /// Whether fetches land, so a test can keep them out across switches.
    #[derive(Resource)]
    struct FetchesLand;

    /// The real compile, the policy stamp and the detector, in `InGame`,
    /// with the switch at `on`, over `record`. The sign's and the part's
    /// pictures are already in the cache: what a switch off must stop
    /// showing.
    fn compile_app(on: bool, record: RoomRecord) -> App {
        let mut app = App::new();
        app.add_plugins((
            MinimalPlugins,
            bevy::asset::AssetPlugin::default(),
            bevy::state::app::StatesPlugin,
        ));
        app.init_asset::<Mesh>()
            .init_asset::<Image>()
            .init_asset::<StandardMaterial>()
            .init_asset::<crate::weathered::WeatheredMaterial>()
            .init_asset::<crate::water::WaterMaterial>();
        app.init_resource::<LSystemMaterialCache>()
            .init_resource::<super::super::lsystem::LSystemMeshCache>()
            .init_resource::<ShapeMaterialCache>()
            .init_resource::<super::super::shape::ShapeMeshCache>()
            .init_resource::<super::super::prim_cache::PrimMeshCache>()
            .init_resource::<PrimMaterialCache>()
            .init_resource::<bevy_symbios_shape::cache::ShapeMeshCache>()
            .init_resource::<super::super::spatial_audio::BakedAudioCache>()
            .insert_resource(super::super::fresh_texture_cache())
            .init_resource::<super::super::compile::CompiledWorld>()
            .init_resource::<super::super::compile::CompileJob>()
            .init_resource::<crate::water::WaterSurfaces>()
            .init_resource::<BlobImageCache>()
            .init_resource::<BlobAudioCache>()
            .init_resource::<crate::diagnostics::SessionLog>()
            .init_resource::<ReplanRequest>()
            .init_resource::<MediaRebuildState>()
            .insert_resource(LocalSettings {
                load_external_assets: on,
                ..Default::default()
            })
            .insert_resource(LiveRoomRecord(record))
            .init_state::<AppState>()
            .add_systems(PreUpdate, super::super::asset_failure::stamp_asset_policy)
            .add_systems(
                Update,
                (
                    rebuild_on_media_policy_change
                        .run_if(in_state(AppState::InGame))
                        .before(super::super::compile::compile_room_record),
                    super::super::compile::compile_room_record,
                    super::super::image_cache::poll_blob_image_tasks
                        .run_if(resource_exists::<FetchesLand>),
                ),
            );
        let picture = app
            .world_mut()
            .resource_mut::<Assets<Image>>()
            .add(Image::default());
        for at in [OUTSIDE_SIGN, OUTSIDE_PART] {
            app.world_mut()
                .resource_mut::<BlobImageCache>()
                .insert_bounded(
                    key(at),
                    BlobImageEntry::Ready {
                        image: picture.clone(),
                        decoded_bytes: 4,
                    },
                );
        }
        app.insert_resource(Picture(picture));
        app.world_mut()
            .resource_mut::<NextState<AppState>>()
            .set(AppState::InGame);
        settle(&mut app);
        app
    }

    #[derive(Resource)]
    struct Picture(Handle<Image>);

    fn compiling(app: &App) -> bool {
        let world = app.world();
        world
            .resource::<super::super::compile::CompileJob>()
            .progress()
            .is_some()
            || world.resource::<ReplanRequest>().is_pending()
    }

    fn settle(app: &mut App) {
        for _ in 0..400 {
            app.update();
            if !compiling(app) {
                return;
            }
        }
        panic!("the compile did not settle");
    }

    /// What the world's signs and parts show: whether each material standing
    /// is painted with the outside picture, signs first.
    fn showing(app: &mut App) -> (Vec<bool>, Vec<bool>) {
        let picture = app.world().resource::<Picture>().0.clone();
        let mut signs = Vec::new();
        let mut parts = Vec::new();
        let world = app.world_mut();
        let standard: Vec<_> = world
            .query::<&MeshMaterial3d<StandardMaterial>>()
            .iter(world)
            .map(|m| m.0.clone())
            .collect();
        let weathered: Vec<_> = world
            .query::<&MeshMaterial3d<crate::weathered::WeatheredMaterial>>()
            .iter(world)
            .map(|m| m.0.clone())
            .collect();
        let standard_assets = world.resource::<Assets<StandardMaterial>>();
        for handle in standard {
            let mat = standard_assets.get(&handle).expect("a sign's material");
            signs.push(mat.base_color_texture.as_ref() == Some(&picture));
        }
        let weathered_assets = world.resource::<Assets<crate::weathered::WeatheredMaterial>>();
        for handle in weathered {
            let mat = weathered_assets.get(&handle).expect("a part's material");
            parts.push(mat.base.base_color_texture.as_ref() == Some(&picture));
        }
        (signs, parts)
    }

    /// Every mesh the world draws, to tell a rebuilt world from a kept one.
    fn drawn(app: &mut App) -> std::collections::BTreeSet<Entity> {
        let world = app.world_mut();
        world
            .query_filtered::<Entity, With<Mesh3d>>()
            .iter(world)
            .collect()
    }

    /// **Switching off takes an outside picture down at once** (#1976), the
    /// cached one included: the part's material is one the part cache keeps,
    /// painted with the picture when the switch was on, and a rebuild that
    /// reused it would show the picture under the switch that refused it.
    #[test]
    fn switching_off_takes_a_shown_outside_picture_down() {
        let mut app = compile_app(true, pictured_world());
        assert_eq!(showing(&mut app), (vec![true], vec![true]), "the fixture");
        switch(&mut app, false);
        settle(&mut app);
        assert_eq!(showing(&mut app), (vec![false], vec![false]));
    }

    /// **Switching on asks for what was refused** (#1976): a refused picture
    /// left nothing in the image cache to ask again, and the part's blank
    /// material sat in the part cache, whose hit asks the image cache for
    /// nothing at all.
    #[test]
    fn switching_on_asks_for_a_refused_picture() {
        let mut app = compile_app(false, pictured_world());
        // Nothing was asked: the cache holds only what the fixture put in it.
        for at in [OUTSIDE_SIGN, OUTSIDE_PART] {
            app.world_mut()
                .resource_mut::<BlobImageCache>()
                .remove(&key(at));
        }
        assert_eq!(showing(&mut app), (vec![false], vec![false]), "the fixture");
        for at in [OUTSIDE_SIGN, OUTSIDE_PART] {
            assert_eq!(
                app.world().resource::<BlobImageCache>().status(&key(at)),
                None
            );
        }

        switch(&mut app, true);
        settle(&mut app);
        for at in [OUTSIDE_SIGN, OUTSIDE_PART] {
            assert_eq!(
                app.world().resource::<BlobImageCache>().status(&key(at)),
                Some(crate::world_builder::asset_failure::AssetStatus::Pending),
                "{at} was not asked for again"
            );
        }
    }

    /// **One web sign is enough to rebuild, and none is no rebuild**
    /// (#1976): a world of one plain part keeps every entity through a
    /// switch; a world with one sign at a web address is drawn anew.
    #[test]
    fn one_web_sign_makes_the_switch_rebuild() {
        let mut plain = pictured_world();
        plain
            .generators
            .insert("part".into(), Generator::default_cuboid());
        plain.placements = vec![at(4.0, "part")];
        let mut app = compile_app(true, plain);
        let before = drawn(&mut app);
        assert!(!before.is_empty(), "the fixture draws nothing");
        switch(&mut app, false);
        settle(&mut app);
        assert_eq!(
            drawn(&mut app),
            before,
            "a world with nothing from the web was rebuilt"
        );

        let mut signed = pictured_world();
        signed.placements = vec![at(0.0, "sign")];
        let mut app = compile_app(true, signed);
        let before = drawn(&mut app);
        switch(&mut app, false);
        settle(&mut app);
        let after = drawn(&mut app);
        assert!(
            after.is_disjoint(&before),
            "a world with a web sign was not rebuilt"
        );
    }

    /// **The rebuild is no edit** (#1976): the undo ring gains nothing and
    /// keeps its label, the live record stays the owner's unsaved edit, and
    /// the saved record is untouched - so the two still differ. The unsaved
    /// guard, the autosave and the broadcast read those two records and the
    /// live record's stamp, which the replan never writes (pinned by the
    /// executor's own test and by the switch-back test below).
    #[test]
    fn an_owners_undo_ring_and_both_records_survive_a_rebuild() {
        use crate::ui::undo::{PendingUndoLabels, RoomUndoHistory};
        let mut app = compile_app(true, pictured_world());
        let saved = app.world().resource::<LiveRoomRecord>().0.clone();
        app.insert_resource(crate::ui::room::placement_focus_tests::session(
            "did:plc:owner",
        ))
        .insert_resource(CurrentRoomDid("did:plc:owner".into()))
        .insert_resource(crate::state::StoredRoomRecord(saved.clone()))
        .init_resource::<crate::ui::room::RoomEditorState>()
        .init_resource::<RoomUndoHistory>()
        .init_resource::<crate::state::RoomWriteSignals>()
        .init_resource::<PendingUndoLabels>()
        .add_systems(Update, crate::ui::undo::capture_room_history);
        app.update();
        // The owner moves the part, and has not saved.
        app.world_mut()
            .resource_mut::<PendingUndoLabels>()
            .set_room("move the part");
        if let Placement::Absolute { transform, .. } = &mut app
            .world_mut()
            .resource_mut::<LiveRoomRecord>()
            .0
            .placements[1]
        {
            transform.translation = Fp3([9.0, 0.0, 0.0]);
        }
        settle(&mut app);
        let edited = app.world().resource::<LiveRoomRecord>().0.clone();
        let ring = |app: &App| {
            let history = app.world().resource::<RoomUndoHistory>();
            (
                history.len(),
                history.undo_label().map(str::to_owned),
                history.can_redo(),
            )
        };
        let before = ring(&app);
        assert_eq!(before.1.as_deref(), Some("move the part"), "the fixture");

        switch(&mut app, false);
        settle(&mut app);
        switch(&mut app, true);
        settle(&mut app);

        assert_eq!(ring(&app), before, "the rebuild reached the undo ring");
        let world = app.world();
        assert!(
            !crate::pds::records_differ(&world.resource::<LiveRoomRecord>().0, &edited),
            "the rebuild changed the owner's edit"
        );
        assert!(
            !crate::pds::records_differ(
                &world.resource::<crate::state::StoredRoomRecord>().0,
                &saved
            ),
            "the rebuild changed the saved copy"
        );
        assert!(
            crate::pds::records_differ(&edited, &saved),
            "the unsaved edit was lost"
        );
    }

    /// **The rebuild ends built under the policy standing last** (#1976):
    /// on, with the sign's and the part's pictures shown and a part's
    /// texture fetch out; then off, on and off again, each while the compile
    /// is still part-way through the world. Nothing outside is shown at the
    /// end, no fetch is left marked as out once the fetches have landed, and
    /// the live record was never stamped.
    #[test]
    fn off_on_off_mid_compile_ends_built_under_off() {
        use crate::world_builder::asset_failure::AssetStatus;
        let mut app = compile_app(true, crowded_world());
        let (signs, parts) = showing(&mut app);
        assert_eq!(signs, vec![true], "the fixture: the sign is shown");
        assert!(parts.contains(&true), "the fixture: the part is shown");
        assert_eq!(
            app.world()
                .resource::<BlobImageCache>()
                .status(&key(OUTSIDE_FILLER)),
            Some(AssetStatus::Pending),
            "the fixture: a fetch is out"
        );
        let stamped = app
            .world()
            .get_resource_change_ticks::<LiveRoomRecord>()
            .expect("the record")
            .changed;

        // Each switch lands while the compile is part-way through the world;
        // checked after the outcome, so a rebuild that did nothing fails on
        // what it shows rather than on the fixture.
        let mut mid_compile = Vec::new();
        for on in [false, true, false] {
            switch(&mut app, on);
            app.update();
            mid_compile.push(compiling(&app));
        }
        app.insert_resource(FetchesLand);
        settle(&mut app);
        for _ in 0..1000 {
            let out = app
                .world_mut()
                .query::<&super::super::image_cache::BlobImageTask>()
                .iter(app.world())
                .next()
                .is_some();
            if !out {
                break;
            }
            app.update();
        }

        let (signs, parts) = showing(&mut app);
        assert!(
            !signs.contains(&true) && !parts.contains(&true),
            "an outside picture is shown under off"
        );
        for at in [OUTSIDE_SIGN, OUTSIDE_PART, OUTSIDE_FILLER] {
            assert_ne!(
                app.world().resource::<BlobImageCache>().status(&key(at)),
                Some(AssetStatus::Pending),
                "{at} is still marked as out"
            );
        }
        assert_eq!(
            app.world().resource::<MediaRebuildState>().built(),
            Some(false)
        );
        assert_eq!(
            app.world()
                .get_resource_change_ticks::<LiveRoomRecord>()
                .expect("the record")
                .changed,
            stamped,
            "the rebuild stamped LiveRoomRecord"
        );
        assert_eq!(
            mid_compile, [true; 3],
            "the fixture: a switch found the compile done"
        );
    }
}
