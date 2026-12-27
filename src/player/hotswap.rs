//! Locomotion / visuals hot-swap: rebuild the local chassis when the
//! owner changes their locomotion *variant*, repaint visuals on
//! intra-variant edits, mirror avatar-record changes onto remote peers,
//! and lift the player above freshly hot-loaded terrain.

use avian3d::prelude::*;
use bevy::prelude::*;

use crate::pds::AvatarRecord;
use crate::state::{LiveAvatarRecord, LocalPlayer, RemotePeer};
use crate::world_builder::AvatarVisualPrim;

use super::preset::{build_preset_components, chassis_collider, re_seat, strip_preset_components};
use super::visuals;

/// [`visuals::spawn_avatar_visuals`] with its synchronous main-thread wall
/// time recorded under `runtime.avatar_rebuild.ms` (#807): the histogram
/// attributes the re-roll hitch - with texture bakes offloaded on wasm, what
/// remains in here is dominated by part meshing.
///
/// The registry is reached through `deps.caches.metrics` - `Option`al, so a
/// headless / test app without the diagnostics plugin never panics - and
/// deliberately NOT as an own `ResMut<MetricsRegistry>` parameter on the
/// calling systems: `GeneratorCaches` (inside `deps`) carries that access
/// since #921, and a sibling parameter aliases it - a B0002 panic at
/// schedule build (#924).
#[allow(clippy::too_many_arguments)]
fn timed_spawn_avatar_visuals(
    commands: &mut Commands,
    chassis: Entity,
    body: &crate::pds::AvatarBody,
    existing_children: Option<&Children>,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    images: &mut Assets<Image>,
    deps: &mut visuals::AvatarSpawnDeps,
    is_local: bool,
    owner: Option<&str>,
) -> f64 {
    let start = bevy::platform::time::Instant::now();
    visuals::spawn_avatar_visuals(
        commands,
        chassis,
        body,
        existing_children,
        meshes,
        materials,
        images,
        deps,
        is_local,
        owner,
    );
    let elapsed = start.elapsed().as_secs_f64();
    if let Some(m) = deps.caches.metrics.as_deref_mut() {
        crate::diagnostics::samplers::avatar_rebuild_secs(m, elapsed);
    }
    elapsed
}

/// Snapshot of the last `AvatarRecord` whose visuals have been painted onto
/// a remote peer. `detect_remote_change` listens to the broad
/// `Changed<RemotePeer>` signal (which also fires on mute/handle/DID edits)
/// and compares against this snapshot so an unrelated field flip doesn't
/// re-enter the expensive visual rebuild path.
#[derive(Component)]
pub(crate) struct AppliedAvatar(pub(crate) AvatarRecord);

/// The least time between two rebuilds of one peer's body (s). A body is
/// rebuilt on the frame, in one go, and its owner may send a changed one as
/// often as they like (#2069): someone dragging a slider needs no more than
/// this to be watched, and someone who means harm gets no more.
pub(crate) const PEER_REBUILD_SECS: f64 = 1.5;

/// The longest a heavy body makes its next rebuild wait (s).
const PEER_REST_MAX_SECS: f64 = 30.0;

/// How long a peer's body, or their outfit, is left alone after a rebuild
/// that took `took` seconds: [`PEER_REBUILD_SECS`], and for one that took
/// long ten times as long as it did, so that however heavy a body is, and
/// however slow this machine, its changes get a tenth of the time at most.
pub(crate) fn peer_rest(took: f64) -> f64 {
    (10.0 * took).clamp(PEER_REBUILD_SECS, PEER_REST_MAX_SECS)
}

/// From when a peer's body may be rebuilt again, on the session's clock.
#[derive(Component)]
pub(crate) struct RestsUntil(f64);

/// A peer whose record changed again while [`RestsUntil`] holds. It holds
/// nothing of the change: what is built when the time is up is the record the
/// peer has then, so the newest wins and none before it is built for nothing.
#[derive(Component)]
pub(crate) struct RebuildOwed;

/// The body the local chassis's visual children were last painted for,
/// with nothing worn ([`crate::pds::AvatarBody::sans_attachments`]) -
/// the local twin of [`AppliedAvatar`] (#1104).
///
/// [`rebuild_local_visuals`] used to respawn on *every* `LiveAvatarRecord`
/// change, and [`visuals::spawn_avatar_visuals`] clears every chassis child -
/// the rigged body's root included - so a worn prop's offset nudge tore
/// the whole body down; the rigged pipeline then saw no root, kicked an
/// async build, and the avatar was gone until it landed. Worn props are
/// dressed from the record by `attachments::sync_rigged_attachments`, so
/// they never needed the body respawned. Lives on the chassis (not a
/// `Local`) so a fresh chassis - room travel, respawn - carries no
/// snapshot and paints from scratch.
#[derive(Component)]
pub(super) struct AppliedLocalBody(crate::pds::AvatarBody);

impl AppliedLocalBody {
    /// The snapshot for a chassis whose children were just painted from
    /// `body` - stamped by every local paint site (first spawn, the
    /// locomotion hot-swap, and the visuals rebuild itself).
    pub(super) fn painted(body: &crate::pds::AvatarBody) -> Self {
        Self(body.sans_attachments())
    }
}

/// Whether a record change owes the chassis a visual respawn through
/// [`visuals::spawn_avatar_visuals`] (#1104): nothing painted yet, a
/// body-kind change, or a generator tree that differs from the one
/// painted. Two rigged bodies never do - that path spawns nothing for
/// them, and the rigged pipeline (`rigged::kick_rigged_builds`) already
/// compares the engine record itself and replaces the standing root only
/// once the new build has landed, so a body edit no longer shows a naked
/// capsule in between either.
fn needs_visual_respawn(
    applied: Option<&crate::pds::AvatarBody>,
    live_sans_attachments: &crate::pds::AvatarBody,
) -> bool {
    use crate::pds::AvatarBody;
    match applied {
        None => true,
        Some(AvatarBody::Rigged(_)) if matches!(live_sans_attachments, AvatarBody::Rigged(_)) => {
            false
        }
        Some(applied) => applied != live_sans_attachments,
    }
}

/// Request flag set when the local player's locomotion needs to be
/// rebuilt on the main thread. This exists because Avian components
/// cannot be added/removed from `Query`-held mutable borrows - we have
/// to defer the surgery to a commands-only system.
#[derive(Component)]
pub(super) struct NeedsLocomotionRebuild;

/// Watch the live avatar record and flag the local player for rebuild
/// whenever the locomotion *variant* changes (intra-variant tuning edits
/// are handled by the per-frame sync systems). A
/// `Local<Option<&'static str>>` memoises the last-seen kind so we don't
/// rebuild on every frame the resource is `Changed` - the kinematics
/// sliders fire `Changed` constantly and would otherwise drop a dozen
/// rebuilds per second.
pub(super) fn detect_local_locomotion_change(
    mut commands: Commands,
    live: Res<LiveAvatarRecord>,
    player: Query<Entity, With<LocalPlayer>>,
    mut last_kind: Local<Option<&'static str>>,
) {
    let kind = live.0.locomotion.kind_tag();
    if Some(kind) == *last_kind {
        return;
    }
    *last_kind = Some(kind);
    if let Ok(entity) = player.single() {
        commands.entity(entity).insert(NeedsLocomotionRebuild);
    }
}

/// Apply a queued locomotion rebuild to the local player: strip the old
/// preset's components and visual children, then install the new preset's
/// components and visuals. Runs in `Update` on the main schedule so Avian
/// sees the removed/inserted components on the next physics step without
/// a race.
///
/// Runs under the visuals-edit freeze too. From #867 until #1894 it was
/// deferred to the freeze's release, because the freeze then "parked" a
/// body that stayed in the simulation, touching the terrain, and a
/// collider replaced under it was blamed for the #867 meltdown (a fall
/// through the world on release, then a runaway respawn into NaN). The
/// freeze now disables the body: it has no contacts while it holds, avian
/// files the new collider as a disabled body's, and the release finds
/// the ground afresh. `a_frozen_body_is_rebuilt_and_repainted_at_once`,
/// below, holds this system and [`rebuild_local_visuals`] to running on a
/// frozen body, and the freeze tests in `player` hold the body to standing
/// on the ground after the release
/// (`a_re_seed_under_the_freeze_stands_on_the_ground_after_release`
/// re-seeds through three families under it, and
/// `reroll_tests::a_person_re_rolled_under_the_freeze_stands_on_the_ground`
/// re-rolls a body of every family into a person under it).
#[allow(clippy::type_complexity, clippy::too_many_arguments)]
pub(super) fn apply_local_locomotion_rebuild(
    mut commands: Commands,
    players: Query<
        (
            Entity,
            Option<&Children>,
            Option<&Collider>,
            Option<(&Position, &Rotation)>,
        ),
        (With<LocalPlayer>, With<NeedsLocomotionRebuild>),
    >,
    // Where the rebuilt body stands (#1898). Absent from a world with no
    // physics.
    ground: Option<SpatialQuery>,
    sensors: Query<Entity, With<Sensor>>,
    orphan_visuals: Query<Entity, (With<AvatarVisualPrim>, Without<ChildOf>)>,
    live: Res<LiveAvatarRecord>,
    // Whose DID seeds the body's lights: the account's, or a guest's
    // visit (#1967), so a respawn re-seeds them as the first spawn did.
    seed: crate::guest::LocalSeed,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
    mut avatar_deps: visuals::AvatarSpawnDeps,
) {
    let owner = seed.did();
    for (entity, children, built, pose) in players.iter() {
        // Stood on the ground it stood on (#1898): centred where the old
        // chassis was, a person's capsule rebuilt from a helicopter's box
        // started with its core in the terrain, made no contact with it, and
        // fell through the world.
        if let (Some(old), Some((position, rotation))) = (built, pose) {
            let filter = super::ground_ray_filter(entity, sensors.iter());
            if let Some(y) = re_seat(
                position.0,
                rotation.0,
                old,
                &chassis_collider(&live.0.locomotion),
                ground.as_ref().map(|query| (query, &filter)),
            ) {
                commands.queue(move |world: &mut World| {
                    if let Some(mut position) = world.get_mut::<Position>(entity) {
                        position.y = y;
                    }
                });
            }
        }
        strip_preset_components(&mut commands, entity);
        build_preset_components(&mut commands, entity, &live.0.locomotion);
        // As `preset::sync_chassis` wakes a body it reshapes in place: avian
        // wakes a sleeping body for a changed pose, never for a new collider.
        // Silenced as avian queues it itself: a body outside the simulation
        // has nothing to wake.
        commands.queue_silenced(WakeBody(entity));
        despawn_orphan_avatar_visuals(&mut commands, &orphan_visuals);
        timed_spawn_avatar_visuals(
            &mut commands,
            entity,
            &live.0.body,
            children,
            &mut meshes,
            &mut materials,
            &mut images,
            &mut avatar_deps,
            true,
            owner,
        );
        commands
            .entity(entity)
            .insert(AppliedLocalBody::painted(&live.0.body));
        commands.entity(entity).remove::<NeedsLocomotionRebuild>();
    }
}

/// Despawn any avatar-visual entity that has been orphaned from the
/// chassis hierarchy - typically the entity the editor gizmo detached
/// (and stamped with a world-space `Transform`) so it could render at
/// the actual world pose during a drag. The chassis-children iteration
/// in `spawn_avatar_visuals` cleans up the live tree, but a detached
/// entity has no `ChildOf` link back to anything reachable from the
/// chassis, so it survives the despawn cascade and lingers as a phantom
/// mesh until a tag-based sweep like this finds it.
///
/// Selecting orphans by `Without<ChildOf>` keeps the sweep narrow -
/// every node spawned by the avatar pipeline is parented to either the
/// chassis or another visuals node, so a missing parent uniquely
/// identifies the gizmo-detached case (and any future error path that
/// leaves an avatar visual orphaned).
fn despawn_orphan_avatar_visuals(
    commands: &mut Commands,
    orphan_visuals: &Query<Entity, (With<AvatarVisualPrim>, Without<ChildOf>)>,
) {
    for orphan in orphan_visuals.iter() {
        commands.entity(orphan).despawn();
    }
}

/// Non-variant changes (slider tweaks inside the *same* preset, or
/// visuals-tree edits) only need new visual children - rigid-body
/// identity stays intact.
///
/// A body owed a rebuild is skipped: [`apply_local_locomotion_rebuild`]
/// paints its visuals, and runs before this in the same frame. (#870 had
/// let a frozen body repaint here as well, while #867 deferred its
/// rebuild for the whole editing session; #1894 ended the deferral.)
#[allow(clippy::type_complexity, clippy::too_many_arguments)]
pub(super) fn rebuild_local_visuals(
    mut commands: Commands,
    live: Res<LiveAvatarRecord>,
    players: Query<
        (Entity, Option<&Children>, Option<&AppliedLocalBody>),
        (With<LocalPlayer>, Without<NeedsLocomotionRebuild>),
    >,
    orphan_visuals: Query<Entity, (With<AvatarVisualPrim>, Without<ChildOf>)>,
    // Whose DID seeds the body's lights: the account's, or a guest's
    // visit (#1967), so a respawn re-seeds them as the first spawn did.
    seed: crate::guest::LocalSeed,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
    mut avatar_deps: visuals::AvatarSpawnDeps,
) {
    if !live.is_changed() {
        return;
    }
    let owner = seed.did();
    let live_body = live.0.body.sans_attachments();
    for (entity, children, applied) in players.iter() {
        // Attachment-only edits, and rigged-to-rigged body edits, owe no
        // respawn here (#1104): the props and the skinned body each have
        // their own diff-driven pipeline. The snapshot still advances so
        // the next comparison is against what is actually painted.
        if !needs_visual_respawn(applied.map(|a| &a.0), &live_body) {
            if applied.is_none_or(|a| a.0 != live_body) {
                commands
                    .entity(entity)
                    .insert(AppliedLocalBody::painted(&live.0.body));
            }
            continue;
        }
        despawn_orphan_avatar_visuals(&mut commands, &orphan_visuals);
        commands
            .entity(entity)
            .insert(AppliedLocalBody::painted(&live.0.body));
        timed_spawn_avatar_visuals(
            &mut commands,
            entity,
            &live.0.body,
            children,
            &mut meshes,
            &mut materials,
            &mut images,
            &mut avatar_deps,
            true,
            owner,
        );
    }
}

/// Rebuild a remote peer's visual children whenever their avatar record
/// actually changes (initial fetch, live-preview broadcast, or visuals
/// edit). Remote peers are pure kinematic visual transforms - they never
/// carry a `RigidBody`, so installing a `Collider` / `Mass` / `LockedAxes`
/// here would register them as Static, and every per-frame `Transform`
/// update from `smooth_remote_transforms` would thrash the broadphase
/// spatial trees. We therefore only rebuild visuals and leave physics
/// alone. The `AppliedAvatar` snapshot gates this path so that muting or
/// relabelling a peer (both of which also trigger `Changed<RemotePeer>`)
/// doesn't redundantly despawn and rebuild every mesh - that expensive
/// path is reserved for genuine avatar-record changes.
#[allow(clippy::type_complexity, clippy::too_many_arguments)]
pub(super) fn detect_remote_change(
    mut commands: Commands,
    peers: Query<
        (
            Entity,
            &RemotePeer,
            Option<&AppliedAvatar>,
            Option<&Children>,
            Option<&RestsUntil>,
            Has<RebuildOwed>,
        ),
        Or<(Changed<RemotePeer>, With<RebuildOwed>)>,
    >,
    time: Res<Time>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
    mut avatar_deps: visuals::AvatarSpawnDeps,
) {
    let now = time.elapsed_secs_f64();
    for (entity, peer, applied, children, rests, owed) in peers.iter() {
        // A muted peer's record does not get to spend this client's frame
        // time (#1219 f287) - the rebuild despawns and re-spawns a whole
        // visual tree, for a body that is hidden anyway. `Changed<RemotePeer>`
        // fires on the mute flip itself, so an unmute lands here on the very
        // next frame and rebuilds.
        if peer.muted {
            continue;
        }
        let Some(record) = peer.avatar.as_ref() else {
            continue;
        };
        // Before the records are compared: a peer waiting its turn is looked
        // at every frame.
        if rests.is_some_and(|until| now < until.0) {
            if !owed {
                commands.entity(entity).try_insert(RebuildOwed);
            }
            continue;
        }
        if owed {
            commands.entity(entity).try_remove::<RebuildOwed>();
        }
        if applied.is_some_and(|a| &a.0 == record) {
            continue;
        }
        // The same discipline as the local path (#1104, extended to peers by
        // #1112): a changed record does not by itself owe a respawn, and
        // `spawn_avatar_visuals` clears EVERY chassis child - the rigged
        // root and its worn props included - while spawning nothing for a
        // rigged body.
        //
        // A live preview is the case that made this visible. `resolved` is
        // `#[serde(skip)]`, so every `AvatarStateUpdate` arrives with the
        // references unresolved; comparing whole records therefore reported
        // a difference on every debounced keystroke and tore the peer's body
        // down until a wardrobe round-trip and a fresh build replaced it.
        // `kick_rigged_builds` deliberately treats rigged-but-unresolved as
        // a WAIT so the standing body survives exactly that window - this
        // path was undoing that decision from the other side.
        let live_body = record.body.sans_attachments();
        let applied_body = applied.map(|a| a.0.body.sans_attachments());
        if needs_visual_respawn(applied_body.as_ref(), &live_body) {
            let took = timed_spawn_avatar_visuals(
                &mut commands,
                entity,
                &record.body,
                children,
                &mut meshes,
                &mut materials,
                &mut images,
                &mut avatar_deps,
                false,
                peer.did.as_deref(),
            );
            commands
                .entity(entity)
                .try_insert(RestsUntil(now + peer_rest(took)));
        }
        // `try_`: a peer can be despawned by another system this frame (#1410).
        commands
            .entity(entity)
            .try_insert(AppliedAvatar(record.clone()));
    }
}

/// Lift the player above freshly hot-loaded terrain (a region re-seed can
/// raise the ground under their feet mid-session).
#[allow(clippy::type_complexity)]
pub(super) fn lift_player_above_new_ground(
    hm_res: Option<Res<crate::terrain::FinishedHeightMap>>,
    live: Option<Res<LiveAvatarRecord>>,
    mut query: Query<
        (
            &mut Position,
            &mut LinearVelocity,
            &mut AngularVelocity,
            Option<&mut super::helicopter::RotorLift>,
            (
                Option<&mut super::airplane::Throttle>,
                Option<&mut super::flight::Flight>,
            ),
        ),
        With<LocalPlayer>,
    >,
    // The play kit's count of moves the body did not make itself (#1988).
    relocations: Option<ResMut<super::BodyRelocations>>,
    // The piece of the standing ground somebody shaped, where one landed.
    reshaped: Option<Res<crate::terrain::LastReshaped>>,
) {
    let Some(hm_res) = hm_res else {
        return;
    };
    if !hm_res.is_changed() {
        return;
    }
    let Ok((mut pos, mut lin_vel, mut ang_vel, lift, (throttle, flight))) = query.single_mut()
    else {
        return;
    };
    // A hill raised in place lifts who stands where it rose, and nobody else:
    // the rest of the ground is where it was, and so is a body rolling on it.
    if !hm_res.is_added()
        && reshaped.is_some_and(|moved| !moved.0.touches(Vec2::new(pos.x, pos.z), 0.0))
    {
        return;
    }
    let clearance = live
        .as_deref()
        .map_or(crate::basis::bodies::SPAWN_HEIGHT_OFFSET, |live| {
            super::preset::set_down_height(&live.0.locomotion)
        });
    // Raised out of ground that rose under it, it is set down (#1612),
    // an airplane's throttle closed with it (#1615).
    if snap_above_ground(&hm_res, clearance, &mut pos, &mut lin_vel, &mut ang_vel) {
        super::respawn::note_relocation(relocations);
        super::helicopter::set_down(lift);
        super::airplane::set_down(throttle);
        super::flight::set_down(flight);
    }
}

/// Raise `pos` to stand on `hm` if it is currently below it, killing the
/// momentum that a fall through the old ground would otherwise carry.
///
/// Split out of [`lift_player_above_new_ground`] for #1231 f20's arrival
/// gate, which needs the same snap on a schedule that system's
/// `is_added()` trigger cannot cover: a travel whose destination terrain
/// config serialises identically to the origin's never produces a new
/// `FinishedHeightMap` at all, and a gateway hop with a drop-pin landing
/// arrives at a literal `y = 0.0` - so the one arrival most in need of a
/// lift was the one arrival that never got one.
///
/// `clearance` is how high over the ground the body's origin has to be -
/// its [`set_down_height`](super::preset::set_down_height) (#1612). Whether
/// it moved the body.
pub(super) fn snap_above_ground(
    heightmap: &crate::terrain::FinishedHeightMap,
    clearance: f32,
    pos: &mut Position,
    lin_vel: &mut LinearVelocity,
    ang_vel: &mut AngularVelocity,
) -> bool {
    // In a tunnel its own floor (#2122): the hill over it is no ground to
    // stand on for whoever is inside.
    let ground_y = heightmap.floor_at(pos.0);
    let min_y = ground_y + clearance;
    if pos.y < min_y {
        pos.y = min_y;
        lin_vel.0 = Vec3::ZERO;
        ang_vel.0 = Vec3::ZERO;
        return true;
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pds::AvatarBody;
    use crate::pds::avatar::wardrobe::engine_default_for_did;

    fn rigged(seed: &str) -> AvatarBody {
        let mut body = AvatarBody::rigged("3jzfcijpj2z2a");
        if let Some(rig) = body.rigged_mut() {
            rig.resolved = Some(crate::pds::avatar::ResolvedRig {
                body: engine_default_for_did(seed),
                attachments: Vec::new(),
            });
        }
        body
    }

    /// Whoever stands where somebody raises a hill ends on top of it, and
    /// whoever stands beside it - or hangs over it - is left alone.
    #[test]
    fn who_stands_where_a_hill_rises_ends_on_top_of_it() {
        use crate::terrain::{FinishedHeightMap, GroundArea, LastReshaped};
        let stand = |at: Vec3| {
            let mut app = App::new();
            app.insert_resource(FinishedHeightMap(
                bevy_symbios_ground::HeightMap::new(65, 65, 2.0),
                None,
            ))
            .add_systems(Update, lift_player_above_new_ground);
            app.update();
            let falls = LinearVelocity(Vec3::NEG_Y);
            let body = app
                .world_mut()
                .spawn((LocalPlayer, Position(at), falls, AngularVelocity::ZERO))
                .id();
            {
                let mut ground = app.world_mut().resource_mut::<FinishedHeightMap>();
                for z in 0..65 {
                    for x in 40..65 {
                        ground.0.set(x, z, 12.0);
                    }
                }
            }
            app.insert_resource(LastReshaped(GroundArea {
                lo: Vec2::new(14.0, -64.0),
                hi: Vec2::splat(64.0),
            }));
            app.update();
            let body = app.world().entity(body);
            (
                body.get::<Position>().expect("placed").0,
                body.get::<LinearVelocity>().expect("moving").0,
            )
        };
        let (on_top, still) = stand(Vec3::new(40.0, 1.0, 0.0));
        assert_eq!((on_top.x, on_top.z, still), (40.0, 0.0, Vec3::ZERO));
        assert!(on_top.y > 12.0 && on_top.y < 16.0, "{on_top}");
        let beside = Vec3::new(-40.0, 0.2, 0.0);
        assert_eq!(stand(beside), (beside, Vec3::NEG_Y), "not on that piece");
        let above = Vec3::new(40.0, 40.0, 0.0);
        assert_eq!(stand(above), (above, Vec3::NEG_Y), "in the air");
    }

    /// **A peer's seeded vehicle arrives lit** (#1924): its record crosses
    /// the wire as a broadcast does, is read and sanitised as a guest reads
    /// it, and the peer's body is painted by the real system - every light
    /// its record carries spawns under the peer's chassis.
    #[test]
    fn a_peers_seeded_vehicle_from_the_wire_spawns_its_lights() {
        use bevy::ecs::system::RunSystemOnce;
        let seed = (0u64..400)
            .find(|&s| {
                crate::seeded::CraftType::for_seed(s)
                    == Some(crate::seeded::CraftType::Skiff(
                        crate::seeded::SkiffType::Roadster,
                    ))
            })
            .expect("a roadster seed");
        let record = crate::vehicles::avatar_for_seed(seed);
        fn lights(g: &crate::pds::Generator) -> usize {
            usize::from(g.light.is_some()) + g.children.iter().map(lights).sum::<usize>()
        }
        let carried = lights(record.body.visuals().expect("a vehicle"));
        assert!(carried >= 2, "the premise: her headlights and tail light");
        let crate::protocol::OverlandsMessage::AvatarStateUpdate { record_json } =
            crate::protocol::OverlandsMessage::avatar_state_update(&record).expect("broadcasts")
        else {
            panic!("an avatar update");
        };
        let mut arrived =
            crate::protocol::OverlandsMessage::decode_avatar_state(&record_json).expect("reads");
        arrived.sanitize();

        let mut app = crate::player::visuals::spawn_path_app();
        app.init_resource::<crate::diagnostics::MetricsRegistry>();
        let peer_id = serde_json::from_value(serde_json::Value::String(String::from(
            "00000000-0000-0000-0000-000000000001",
        )))
        .expect("valid uuid");
        let peer = app
            .world_mut()
            .spawn((
                RemotePeer {
                    peer_id,
                    did: Some(String::from("did:plc:peer")),
                    handle: None,
                    muted: false,
                    avatar: Some(arrived),
                    build: None,
                    connected_at: 0.0,
                },
                Transform::default(),
            ))
            .id();
        app.world_mut()
            .run_system_once(detect_remote_change)
            .expect("paints");
        let world = app.world_mut();
        let lit: Vec<Entity> = world
            .query_filtered::<Entity, With<crate::world_builder::light::NodeLight>>()
            .iter(world)
            .collect();
        assert_eq!(lit.len(), carried, "a light for each its record carries");
        for light in lit {
            let mut up = light;
            while up != peer {
                up = world.get::<ChildOf>(up).expect("under the peer").parent();
            }
        }
    }

    /// A seeded roadster's record: a body with several lights.
    fn a_lit_roadster() -> crate::pds::AvatarRecord {
        let seed = (0u64..400)
            .find(|&s| {
                crate::seeded::CraftType::for_seed(s)
                    == Some(crate::seeded::CraftType::Skiff(
                        crate::seeded::SkiffType::Roadster,
                    ))
            })
            .expect("a roadster seed");
        crate::vehicles::avatar_for_seed(seed)
    }

    /// **A peer's body is rebuilt no oftener than once in a while** (#2069),
    /// however often they send a changed one: the newest wins, and the last
    /// one sent is always drawn in the end.
    #[test]
    fn a_peer_who_changes_every_frame_is_rebuilt_now_and_then_and_the_last_look_wins() {
        let looking = |n: i16| {
            let mut record = a_lit_roadster();
            let body = record.body.visuals_mut().expect("a vehicle");
            body.transform.translation = crate::pds::Fp3([0.0, f32::from(n), 0.0]);
            record
        };
        let mut app = crate::player::visuals::spawn_path_app();
        app.init_resource::<crate::diagnostics::MetricsRegistry>();
        let peer_id = serde_json::from_value(serde_json::Value::String(String::from(
            "00000000-0000-0000-0000-000000000001",
        )))
        .expect("valid uuid");
        let peer = app
            .world_mut()
            .spawn((
                RemotePeer {
                    peer_id,
                    did: Some(String::from("did:plc:peer")),
                    handle: None,
                    muted: false,
                    avatar: Some(looking(0)),
                    build: None,
                    connected_at: 0.0,
                },
                Transform::default(),
            ))
            .id();
        // Registered, not run once: it is to see a change once, as it does in
        // the schedule.
        let paint = app.world_mut().register_system(detect_remote_change);
        let frame = |app: &mut App| {
            app.world_mut()
                .resource_mut::<Time>()
                .advance_by(std::time::Duration::from_millis(100));
            app.world_mut().run_system(paint).expect("paints");
            // As on a machine where a rebuild takes no time: how long it took
            // here would make the pause longer, and this test another one.
            let now = app.world().resource::<Time>().elapsed_secs_f64();
            if let Some(mut rests) = app.world_mut().get_mut::<RestsUntil>(peer) {
                rests.0 = rests.0.min(now + PEER_REBUILD_SECS);
            }
            app.world()
                .get::<AppliedAvatar>(peer)
                .expect("painted")
                .0
                .clone()
        };

        let mut drawn = frame(&mut app);
        assert!(drawn == looking(0), "the first look is drawn at once");
        // Six seconds of a new look every frame.
        let mut rebuilds = 0;
        for n in 1..=60 {
            app.world_mut()
                .get_mut::<RemotePeer>(peer)
                .expect("there")
                .avatar = Some(looking(n));
            let now = frame(&mut app);
            if now != drawn {
                assert!(now == looking(n), "what is built is the newest look");
                rebuilds += 1;
                drawn = now;
            }
        }
        assert!((3..=4).contains(&rebuilds), "{rebuilds} rebuilds in 6 s");
        // They stop: what they sent last is drawn, with nothing more sent.
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(std::time::Duration::from_secs_f64(PEER_REBUILD_SECS));
        for _ in 0..2 {
            drawn = frame(&mut app);
        }
        assert!(drawn == looking(60), "the last look was lost");
        assert!(
            app.world().get::<RebuildOwed>(peer).is_none(),
            "nothing is owed when the newest is drawn"
        );
    }

    /// **A body made to stop everybody is drawn, and drawn plainer** (#2069):
    /// three parts of 285 bytes each that would draw millions of triangles
    /// come, through the real spawn, to no more than one body's budget, and
    /// their maker's editor says so.
    #[test]
    fn a_body_of_endless_plants_is_drawn_within_its_budget_and_its_maker_is_told() {
        use crate::world_builder::grammar_diag::{GrammarDiagnostics, GrammarStatus};
        use bevy::ecs::system::RunSystemOnce;
        let mut record = a_lit_roadster();
        let body = record.body.visuals_mut().expect("a vehicle");
        body.children = (1..=3)
            .map(|seed: u32| {
                serde_json::from_value(serde_json::json!({
                    "$type": "network.symbios.gen.lsystem",
                    "source_code": "omega: A\na1: A -> + F A A A",
                    "finalization_code": "", "iterations": 11, "angle": 200000,
                    "step": 100, "width": 100, "elasticity": 0, "mesh_resolution": 32,
                    "materials": {}, "prop_mappings": {}, "prop_scale": 1000,
                    "seed": seed.to_string(),
                }))
                .expect("a plant")
            })
            .collect();
        record.sanitize();

        let mut app = crate::player::visuals::spawn_path_app();
        app.init_resource::<crate::diagnostics::MetricsRegistry>();
        app.init_resource::<GrammarDiagnostics>();
        app.insert_resource(LiveAvatarRecord(record));
        app.world_mut().spawn((LocalPlayer, Transform::default()));
        app.world_mut()
            .run_system_once(rebuild_local_visuals)
            .expect("paints");

        let world = app.world_mut();
        let drawn: Vec<Handle<Mesh>> = world
            .query::<&Mesh3d>()
            .iter(world)
            .map(|mesh| mesh.0.clone())
            .collect();
        let meshes = world.resource::<Assets<Mesh>>();
        let triangles: usize = drawn
            .iter()
            .filter_map(|mesh| meshes.get(mesh)?.indices())
            .map(|indices| indices.len() / 3)
            .sum();
        let budget = crate::world_builder::grammar_budget::BODY_BUDGET as usize;
        // The craft's own hull is a few thousand beside them.
        assert!(triangles <= budget + 20_000, "{triangles} triangles");
        assert!(
            triangles > budget / 2,
            "{triangles}: hardly anything is drawn"
        );
        let diagnostics = world.resource::<GrammarDiagnostics>();
        for part in 0..3 {
            let status = diagnostics.get(&format!("visuals/{part}"));
            assert!(
                matches!(status, Some(GrammarStatus::Reduced { message }) if message.contains("one body")),
                "part {part}: {status:?}"
            );
        }
    }

    /// A heavy body rests longer, and none so long that it seems stuck.
    #[test]
    fn a_heavy_body_rests_ten_times_what_it_took() {
        assert_eq!(peer_rest(0.02), PEER_REBUILD_SECS);
        assert_eq!(peer_rest(0.5), 5.0);
        assert_eq!(peer_rest(60.0), PEER_REST_MAX_SECS);
    }

    /// Whose client draws a body, for [`seeds_drawn`].
    enum Client<'a> {
        /// The owner's own, signed in as this DID.
        Owner(&'a str),
        /// Another's, seeing a peer who announced this DID.
        Peer(&'a str),
        /// A guest's own, on a visit under this identifier (#1967).
        Guest(&'a str),
    }

    /// The seeds of the lights `record`'s body spawns on `client`, sorted,
    /// through the real system that paints it there, and the chassis it
    /// hangs on - spawned after `spare` other entities, as each client
    /// numbers its entities for itself.
    fn seeds_drawn(
        record: &crate::pds::AvatarRecord,
        client: Client,
        spare: usize,
    ) -> (Vec<u64>, Entity) {
        use bevy::ecs::system::RunSystemOnce;
        let mut app = crate::player::visuals::spawn_path_app();
        app.init_resource::<crate::diagnostics::MetricsRegistry>();
        for _ in 0..spare {
            app.world_mut().spawn_empty();
        }
        let chassis = match client {
            Client::Owner(_) | Client::Guest(_) => {
                if let Client::Owner(did) = client {
                    app.insert_resource(crate::player::visuals::signed_in(did));
                }
                if let Client::Guest(did) = client {
                    app.insert_resource(crate::guest::GuestVisit::new(did.to_owned()));
                }
                app.insert_resource(LiveAvatarRecord(record.clone()));
                let chassis = app
                    .world_mut()
                    .spawn((LocalPlayer, Transform::default()))
                    .id();
                app.world_mut()
                    .run_system_once(rebuild_local_visuals)
                    .expect("paints");
                chassis
            }
            Client::Peer(did) => {
                let peer_id = serde_json::from_value(serde_json::Value::String(String::from(
                    "00000000-0000-0000-0000-000000000001",
                )))
                .expect("valid uuid");
                let chassis = app
                    .world_mut()
                    .spawn((
                        RemotePeer {
                            peer_id,
                            did: Some(String::from(did)),
                            handle: None,
                            muted: false,
                            avatar: Some(record.clone()),
                            build: None,
                            connected_at: 0.0,
                        },
                        Transform::default(),
                    ))
                    .id();
                app.world_mut()
                    .run_system_once(detect_remote_change)
                    .expect("paints");
                chassis
            }
        };
        let world = app.world_mut();
        let mut seeds: Vec<u64> = world
            .query::<&crate::world_builder::light::NodeLight>()
            .iter(world)
            .map(|light| light.seed)
            .collect();
        seeds.sort_unstable();
        (seeds, chassis)
    }

    /// **A body's lights are seeded alike wherever it is drawn** (#1924):
    /// its owner's client and a peer's each number the chassis for
    /// themselves, yet a flicker or pulse on the body keeps one phase on
    /// both - its seeds read from whose body it is and the tree. And two
    /// players' craft built alike are seeded apart, so they do not pulse in
    /// step, nor take up each other's fades when one is respawned beside
    /// the other.
    #[test]
    fn a_bodys_light_seeds_are_its_owners_on_every_client() {
        let record = a_lit_roadster();
        let (own, own_chassis) = seeds_drawn(&record, Client::Owner("did:plc:alice"), 0);
        let (seen, seen_chassis) = seeds_drawn(&record, Client::Peer("did:plc:alice"), 9);
        assert!(own.len() >= 2, "the premise: her lights, {own:?}");
        assert_ne!(
            own_chassis.index(),
            seen_chassis.index(),
            "the premise: two clients number the chassis apart"
        );
        assert_eq!(own, seen, "her lights' seeds on her client and a peer's");
        let (other, _) = seeds_drawn(&record, Client::Peer("did:plc:bob"), 0);
        assert_eq!(other.len(), own.len());
        assert!(
            other.iter().all(|seed| !own.contains(seed)),
            "two players' craft built alike share a seed: {own:?} {other:?}"
        );
    }

    /// **A guest's body is re-lit as it was first lit** (#1967): a local
    /// respawn seeded the lights from the session alone, so a guest's lights
    /// lost their owner on the first rebuild and fell back to the chassis's
    /// own number. They are seeded from the visit's identifier, exactly as a
    /// peer would seed a body announced under it.
    #[test]
    fn a_guests_respawned_lights_are_seeded_from_the_visit() {
        let record = a_lit_roadster();
        let visit = crate::guest::guest_did(12);
        let (own, _) = seeds_drawn(&record, Client::Guest(&visit), 0);
        let (seen, _) = seeds_drawn(&record, Client::Peer(&visit), 9);
        assert!(own.len() >= 2, "the premise: its lights, {own:?}");
        assert_eq!(own, seen, "a guest's lights are not the visit's");
    }

    /// The respawn decision (#1104), case by case: a fresh chassis paints;
    /// two rigged bodies never respawn through the generator path, even
    /// when the engine record differs (the rigged pipeline owns that); a
    /// generator body respawns exactly when its tree changed; a kind
    /// change always respawns.
    #[test]
    fn a_visual_respawn_is_owed_only_for_generator_or_kind_changes() {
        let gen_a = AvatarBody::generator(crate::pds::Generator::default());
        let gen_b = {
            let mut g = crate::pds::Generator::default();
            g.transform.translation = crate::pds::types::Fp3([1.0, 0.0, 0.0]);
            AvatarBody::generator(g)
        };
        assert!(needs_visual_respawn(None, &rigged("did:plc:a")));
        assert!(needs_visual_respawn(None, &gen_a));
        assert!(!needs_visual_respawn(
            Some(&rigged("did:plc:a")),
            &rigged("did:plc:a")
        ));
        assert!(
            !needs_visual_respawn(Some(&rigged("did:plc:a")), &rigged("did:plc:b")),
            "a rigged body edit is the rigged pipeline's to land"
        );
        assert!(!needs_visual_respawn(Some(&gen_a), &gen_a));
        assert!(needs_visual_respawn(Some(&gen_a), &gen_b));
        assert!(needs_visual_respawn(Some(&gen_a), &rigged("did:plc:a")));
        assert!(needs_visual_respawn(Some(&rigged("did:plc:a")), &gen_a));
    }

    /// **The Avatar editor's freeze defers nothing** (#1894): a re-seed that
    /// changes the locomotion kind while the freeze holds the body is
    /// rebuilt and repainted on that frame, through the real
    /// [`apply_local_locomotion_rebuild`] and [`rebuild_local_visuals`] in
    /// the order `PlayerPlugin` chains them, and a body edit after it is
    /// repainted at once; the freeze still holds after both. From #867
    /// until #1894 both waited for the release (`Without<VisualsEditFreeze>`
    /// on the rebuild's query), which this fails on.
    #[test]
    fn a_frozen_body_is_rebuilt_and_repainted_at_once() {
        use super::super::VisualsEditFreeze;
        use super::super::preset::{CarPreset, ChassisBuilt, HumanoidPreset};
        use crate::pds::LocomotionConfig;
        use bevy::ecs::system::RunSystemOnce;

        let mut app = super::super::visuals::spawn_path_app();
        app.init_resource::<crate::diagnostics::MetricsRegistry>();
        let mut person = crate::vehicles::avatar_for_did("did:plc:hotswap-freeze");
        person.body = rigged("did:plc:hotswap-freeze");
        person.locomotion = LocomotionConfig::Humanoid(Box::default());
        app.insert_resource(LiveAvatarRecord(person.clone()));
        let body = app
            .world_mut()
            .spawn((
                LocalPlayer,
                RigidBody::Dynamic,
                Transform::default(),
                GlobalTransform::default(),
            ))
            .id();
        let mut commands = app.world_mut().commands();
        build_preset_components(&mut commands, body, &person.locomotion);
        app.world_mut().flush();
        app.world_mut().entity_mut(body).insert((
            AppliedLocalBody::painted(&person.body),
            VisualsEditFreeze,
            RigidBodyDisabled,
        ));
        let run = |app: &mut App| {
            app.world_mut()
                .run_system_once(apply_local_locomotion_rebuild)
                .expect("the rebuild runs");
            app.world_mut()
                .run_system_once(rebuild_local_visuals)
                .expect("the repaint runs");
        };
        let frozen = |app: &App| {
            let at = app.world().entity(body);
            at.contains::<VisualsEditFreeze>() && at.contains::<RigidBodyDisabled>()
        };

        // A re-seed to a car: what `detect_local_locomotion_change` flags.
        let mut car = person.clone();
        car.locomotion = LocomotionConfig::Car(Box::default());
        app.insert_resource(LiveAvatarRecord(car.clone()));
        app.world_mut()
            .entity_mut(body)
            .insert(NeedsLocomotionRebuild);
        run(&mut app);
        let want = {
            let mut world = World::new();
            let fresh = world.spawn_empty().id();
            let mut commands = world.commands();
            build_preset_components(&mut commands, fresh, &car.locomotion);
            world.flush();
            *world.get::<ChassisBuilt>(fresh).expect("a stamp")
        };
        let at = app.world().entity(body);
        assert!(
            !at.contains::<NeedsLocomotionRebuild>(),
            "the rebuild waited for the freeze to let go"
        );
        assert_eq!(
            at.get::<ChassisBuilt>(),
            Some(&want),
            "the frozen body was not rebuilt as the car"
        );
        assert!(
            at.contains::<CarPreset>() && !at.contains::<HumanoidPreset>(),
            "the frozen body kept the person's preset"
        );
        assert!(frozen(&app), "the rebuild let go of the freeze");

        // A body edit after it: the repaint's snapshot moves on at once.
        let mut edited = car.clone();
        edited.body = rigged("did:plc:hotswap-freeze-edited");
        assert_ne!(
            edited.body, car.body,
            "the fixture: the edit changes the body"
        );
        app.insert_resource(LiveAvatarRecord(edited.clone()));
        run(&mut app);
        let painted = app
            .world()
            .get::<AppliedLocalBody>(body)
            .map(|applied| applied.0.clone());
        assert!(
            painted == Some(edited.body.sans_attachments()),
            "the frozen body was not repainted for the edit"
        );
        assert!(frozen(&app), "the repaint let go of the freeze");
    }

    /// The peer half of the same decision (#1112). A live-preview
    /// broadcast arrives with `resolved` empty - it never rides the wire -
    /// so the record differs from the applied snapshot on every debounced
    /// keystroke. `detect_remote_change` used to compare whole records and
    /// despawn every chassis child on any difference, which for a rigged
    /// body meant tearing the wearer down and spawning nothing in its
    /// place: the peer blinked out for a wardrobe round-trip plus a build.
    #[test]
    fn an_unresolved_peer_body_owes_no_respawn() {
        let standing = rigged("did:plc:peer");
        // What arrives on the wire: same body kind, same wardrobe rkey,
        // no resolution.
        let off_the_wire = AvatarBody::rigged("3jzfcijpj2z2a");
        assert!(
            off_the_wire
                .rigged_ref()
                .is_some_and(|r| r.resolved.is_none())
        );
        assert_ne!(
            standing, off_the_wire,
            "the records genuinely differ - which is why comparing them was the bug"
        );
        assert!(
            !needs_visual_respawn(
                Some(&standing.sans_attachments()),
                &off_the_wire.sans_attachments()
            ),
            "an unresolved rigged record must not tear the standing body down"
        );
    }

    /// #1104 bug 2, reproduced in-app: a worn prop's offset nudge used to
    /// flip `LiveAvatarRecord`'s change tick into a whole-body respawn -
    /// `spawn_avatar_visuals` clears every chassis child, the rigged root
    /// included - so the avatar vanished until the async rebuild landed.
    /// After the edit the standing root must be the same entity.
    #[test]
    fn an_attachment_only_edit_keeps_the_rigged_body_standing() {
        use bevy::ecs::system::RunSystemOnce;
        let (mut app, _crown) = super::super::attachments::tests::dressed_app();
        let mut roots = app
            .world_mut()
            .query_filtered::<(Entity, &ChildOf), With<super::super::rigged::RiggedRoot>>();
        let (root, child_of) = roots.single(app.world()).expect("one root");
        let chassis = child_of.parent();
        // What the spawn path stamps when it paints the chassis.
        let painted = {
            let live = app.world().resource::<LiveAvatarRecord>();
            AppliedLocalBody::painted(&live.0.body)
        };
        app.world_mut().entity_mut(chassis).insert(painted);

        // The gizmo commit's write: one offset, nothing else.
        {
            let mut live = app.world_mut().resource_mut::<LiveAvatarRecord>();
            let rig = live.0.body.rigged_mut().expect("rigged");
            let resolved = rig.resolved.as_mut().expect("resolved");
            resolved.attachments[0].record.offset.translation =
                crate::pds::types::Fp3([0.0, 0.05, 0.0]);
        }
        app.world_mut()
            .run_system_once(rebuild_local_visuals)
            .expect("the rebuild system runs");

        assert!(
            app.world().get_entity(root).is_ok(),
            "the rigged root was torn down by an attachment-only edit"
        );
        let (root_after, _) = roots.single(app.world()).expect("still one root");
        assert_eq!(root_after, root, "the body kept its entity");

        // The snapshot advanced with the record, so the next comparison is
        // against what stands (a second identical run is a no-op too).
        app.world_mut()
            .run_system_once(rebuild_local_visuals)
            .expect("runs again");
        assert!(app.world().get_entity(root).is_ok());
    }
}
