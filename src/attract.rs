//! Attract-mode world backdrop behind the login screen (#897).
//!
//! While the app sits in [`AppState::Login`], this plugin seeds a demo
//! [`LiveRoomRecord`] from a per-visit random DID string and lets the
//! *real* terrain + world-builder pipeline compile it, so the login
//! screen orbits a genuine seeded overland - terrain, splat textures,
//! water, settlements, roads - instead of a flat backdrop. The login
//! UI keeps painting its sky-gradient fallback until the terrain mesh
//! lands (and forever, when the [`LoginScreenSettings::world_backdrop`]
//! toggle is off).
//!
//! Where the card leads to a world - a link's, or the first of the door's
//! list - that world stands behind it instead of a demo one, and a visit to
//! it keeps it ([`ahead`], #2076).
//!
//! ## How it plugs into the pipeline
//!
//! The terrain and world-builder system groups are gated on
//! [`world_pipeline_active`] - historically `not(in_state(Login))` -
//! which the [`AttractScene`] marker resource widens into `Login`. The
//! compile arm additionally ORs on [`AttractScene`] (there is no
//! loading screen to protect in `Login`, so `WorldCompileArmed`'s
//! one-frame delay is irrelevant here). Everything else (avatar spawn,
//! ambient audio bake, networking, editor) stays gated on its own
//! session resources and states and never runs for the demo world. Only a
//! world built ahead of a visit has its ambient bed baked here.
//!
//! ## Teardown
//!
//! `OnExit(Login)` - whether into `Loading` after a successful auth or
//! never (process exit) - [`end_attract_scene`] runs the shared
//! [`tear_down_demo_world`] sweep and hands the camera back at gameplay
//! framing. [`crate::terrain`] registers its own `cleanup_terrain` on
//! the same transition (gated on [`AttractScene`]), so heightmap, splat
//! and road state reset exactly like the #849 abort path. The session
//! resources the login flow inserted (`RelayHost`, the OAuth session)
//! are deliberately untouched - this is *not* a logout.
//!
//! ## Re-rolling
//!
//! The login screen offers a "Change the view" button (#978) that discards the
//! current demo overland and seeds another. It inserts [`AttractReroll`],
//! which drives the same two-part teardown as the exit path
//! ([`reroll_attract_scene`] plus `terrain::cleanup_terrain`, ordered
//! before it) and then simply lets [`start_attract_scene`] find an idle
//! screen again on its next run. The camera is left orbiting: only the
//! world underneath it changes.
//!
//! ## Camera
//!
//! [`drive_attract_camera`] steers the existing `PanOrbitCamera`
//! through its `target_*` fields, so the crate's own smoothing does
//! the easing. Input stays enabled: a user who right-drags merely
//! deflects the orbit for a moment - pitch and radius spring back and
//! the yaw keeps drifting.

pub mod ahead;

use bevy::prelude::*;
use bevy_panorbit_camera::{PanOrbitCamera, PanOrbitCameraSystemSet};

use ahead::{AheadLoad, BackdropWish, BuiltAhead, Next};

use crate::loading::fetch::LoadedRecord;
use crate::state::{AppState, LiveRoomRecord, LoginScreenSettings};
use crate::terrain::FinishedHeightMap;

/// Marker resource: the world currently compiled from [`LiveRoomRecord`]
/// is the login screen's backdrop, not a session's room. Its presence
/// widens the world pipeline gates into `Login` (see
/// [`world_pipeline_active`]) and arms the `OnExit(Login)` teardown.
#[derive(Resource)]
pub struct AttractScene;

/// Request marker: the login screen's "Change the view" button wants a
/// different demo overland (#978). Consumed on the next `Update` by
/// [`reroll_attract_scene`], which [`crate::terrain`] orders its own
/// `cleanup_terrain` ahead of so the heightmap, splat and road state are
/// already reset when the replacement seeds.
#[derive(Resource)]
pub struct AttractReroll;

/// What the login screen is doing right now, as far as the backdrop needs
/// to know (#1297 step 1). [`start_attract_scene`] used to query the
/// login flow's three task markers and its auto-submit latch itself,
/// which pointed the dependency arrow from this plugin into the egui
/// layer; every one of those reads asked the same question - "is this
/// Login state about to redirect?" - so that answer is what crosses now,
/// the [`crate::player::RigHold`] shape of #1158.
///
/// Mirrored once per frame in `PreUpdate` by
/// `ui::login::mirror_login_activity`, the only writer, guarded (#879).
/// The tasks are spawned and drained inside `ui::login`, so they stay
/// UI state; a task spawned through `Commands` becomes visible to the
/// mirror in the frame after its queue flushes, which is the same frame
/// the entity query it replaced first saw it - and the same flush that
/// retires the wasm boot handoff marker (#978), so no frame sees the
/// marker gone with the flight not yet reported. Absent latch: every
/// field `false`.
#[derive(Resource, Default, Clone, Copy, Debug, PartialEq, Eq)]
pub struct LoginActivity {
    /// An authorization round-trip is in flight: the PAR + `authorize`
    /// initiation, the code → token exchange, (wasm) the persisted-session
    /// resume, or a visit's preflight (#1969) - anything that hands the
    /// screen over to `Loading` when it lands.
    pub auth_in_flight: bool,
    /// The boot params' auto-submit has already fired this Login entry -
    /// what `boot_params::entry_plan` needs to tell an armed plan from a
    /// spent one.
    pub autosubmitted: bool,
}

/// Run condition for the terrain / world-builder system groups: the
/// historical `not(in_state(Login))` gate, widened to also pass while
/// the attract backdrop is active.
pub fn world_pipeline_active(
    state: Res<State<AppState>>,
    attract: Option<Res<AttractScene>>,
) -> bool {
    *state.get() != AppState::Login || attract.is_some()
}

/// Seed the backdrop once the idle login screen settles: the world the card
/// leads to ([`ahead`]), or the demo world. Runs every
/// `Update` frame in `Login` so it also catches the states the
/// `OnEnter` moment can't: a logout landing here after teardown, or a
/// cancelled wasm session-resume freeing the screen up.
///
/// The guards all mean "this Login state is (or may be) transient":
/// burning a multi-second world build behind a screen that is about to
/// redirect would slow the *real* login down for nothing.
#[allow(clippy::too_many_arguments)]
pub fn start_attract_scene(
    mut commands: Commands,
    login_screen: Res<LoginScreenSettings>,
    attract: Option<Res<AttractScene>>,
    record: Option<Res<LiveRoomRecord>>,
    activity: Res<LoginActivity>,
    boot: Option<Res<crate::boot_params::BootParams>>,
    // What the card wants behind it; none is a harness without the card.
    wish: Option<Res<BackdropWish>>,
    mut load: ResMut<AheadLoad>,
    time: Res<Time>,
    #[cfg(not(target_arch = "wasm32"))] native_wait: Option<
        Res<crate::oauth::NativeCallbackReceiver>,
    >,
    #[cfg(target_arch = "wasm32")] handoff: Option<Res<crate::oauth::AuthHandoffPending>>,
) {
    if !login_screen.world_backdrop || attract.is_some() || record.is_some() {
        return;
    }
    // An initiation, an exchange or (wasm) a resume is running: the
    // screen is about to redirect or hand over.
    if activity.auth_in_flight {
        return;
    }
    // An armed auto-submit fires on the first idle frame; only once it has
    // fired (and possibly failed back to the form) is the screen genuinely
    // idle. Asked through `entry_plan` (#1227): a link's destination no
    // longer submits itself, so `autosubmit && !autosubmitted` is now a
    // state the form sits in indefinitely - reading it as "about to fire"
    // would suppress the backdrop for the whole login.
    //
    // The shell's `--did X --guest` (#1969) fires the same way, into a
    // visit's preflight instead of a sign-in.
    if let Some(boot) = boot.as_deref()
        && matches!(
            crate::boot_params::entry_plan(boot, activity.autosubmitted, false),
            crate::boot_params::EntryPlan::Auto | crate::boot_params::EntryPlan::AutoGuest
        )
    {
        return;
    }
    #[cfg(not(target_arch = "wasm32"))]
    if native_wait.is_some() {
        return;
    }
    // The wasm boot handoff (#978): an OAuth callback or a persisted
    // session found in the URL/localStorage *before the App ran*. It
    // covers exactly the frames in which the resolving one-shots have
    // queued their task spawn but no other system can see it yet;
    // afterwards `activity.auth_in_flight` above takes over. Without it
    // the OAuth return seeded a whole demo world that the `Login → Loading`
    // handover discarded a second later - visible as a flash, and
    // expensive: on wasm a dropped `Task` does *not* cancel its future,
    // so the discarded world's heightmap and splat bakes ran on to
    // completion, holding the four-worker gen pool against the real
    // world's load.
    #[cfg(target_arch = "wasm32")]
    if handoff.is_some() {
        return;
    }

    let fetch = |did| <crate::pds::RoomRecord as LoadedRecord>::dispatch_fetch(did);
    match load.next(wish.as_deref(), time.elapsed_secs_f64(), fetch) {
        Next::Wait => {}
        Next::Demo => seed_demo_world(&mut commands),
        Next::World(of, record) => ahead::install(&mut commands, of, record),
    }
}

/// Mint a demo [`LiveRoomRecord`] and arm the pipeline gates for it.
///
/// A different world every visit: the wall clock (chrono is wasm-safe,
/// unlike `std::time`) hashed through the same recipe a first-visit room
/// takes, so the demo showcases what a fresh user would get - on its own
/// terrain, whatever source the seed draws (#1589, the owner's choice): a
/// Berlin region fetches its ground, and the login screen fetches nothing.
/// Shared with [`reroll_attract_scene`], whose whole job is to land on a
/// *different* millisecond.
///
/// The millisecond is stepped on to the first whose seed draws its own
/// terrain (#1772): a seed drawing Berlin would draw its theme as a Berlin
/// square does, evenly among them all, where a world on its own terrain
/// draws one that suits its land - and the backdrop is a world on its own
/// terrain. Three seeds in four draw it, so a step or two at most.
fn seed_demo_world(commands: &mut Commands) {
    let (demo_did, seed) = demo_world_after(chrono::Utc::now().timestamp_millis());
    info!("Attract backdrop: seeding demo world from {demo_did}");
    let record = crate::seeded_defaults::room::build::build_room_with_source(seed, &demo_did, None);
    commands.insert_resource(LiveRoomRecord(record));
    commands.insert_resource(AttractScene);
}

/// The demo world's DID and seed for the first millisecond from `ms` whose
/// seed draws its own terrain ([`seed_demo_world`]).
fn demo_world_after(ms: i64) -> (String, u64) {
    use crate::seeded_defaults::{RegionSource, SourceKind};
    (ms..)
        .map(|ms| {
            let did = format!("did:attract:{ms:x}");
            let seed = crate::seeded_defaults::fnv1a_64(&did);
            (did, seed)
        })
        .find(|(_, seed)| RegionSource::for_seed(*seed).kind == SourceKind::Procedural)
        .expect("three seeds in four draw their own terrain")
}

/// Slow cinematic orbit around the demo world's centre. Writes only the
/// `PanOrbitCamera` `target_*` fields - the crate's smoothing turns the
/// per-frame nudges into an even glide, and any user input deflection
/// eases back on its own.
///
/// Over the world the card leads to it does not go round: it stands where the
/// visitor will ([`ahead::hold_arrival_view`]).
pub fn drive_attract_camera(
    time: Res<Time>,
    heightmap: Option<Res<FinishedHeightMap>>,
    record: Option<Res<LiveRoomRecord>>,
    built_ahead: Option<ResMut<BuiltAhead>>,
    mut cams: Query<&mut PanOrbitCamera>,
) {
    use crate::config::attract as cfg;
    if let Some(mut world) = built_ahead
        && ahead::hold_arrival_view(&mut world, record.as_ref(), heightmap.as_ref(), &mut cams)
    {
        return;
    }
    let focus_h = heightmap
        .as_ref()
        .map(|h| h.world_height_at(0.0, 0.0))
        .unwrap_or(0.0);
    for mut cam in cams.iter_mut() {
        cam.target_focus = Vec3::new(0.0, focus_h + cfg::FOCUS_LIFT, 0.0);
        cam.target_radius = cfg::ORBIT_RADIUS;
        cam.target_pitch = cfg::ORBIT_PITCH;
        cam.target_yaw += cfg::YAW_RATE * time.delta_secs();
    }
}

/// Despawn the demo world and drop every resource that describes it, so
/// the next build - the real room after `Loading`, or the replacement
/// demo after a re-roll - starts from nothing. Shared by
/// [`end_attract_scene`] and [`reroll_attract_scene`]; the caller pairs
/// it with `terrain::cleanup_terrain` for the heightmap/splat/road half.
///
/// Deliberately leaves [`AttractScene`] alone: the exit path removes it,
/// while a re-roll holds it across the swap so the pipeline gates - and
/// the login screen's own "Change the view" button - never blink out for the
/// frame between one demo world and the next.
fn tear_down_demo_world(
    commands: &mut Commands,
    room_entities: &Query<Entity, With<crate::world_builder::RoomEntity>>,
) {
    // `try_despawn`, not `despawn` (#923): every node of a spawned tree
    // carries `RoomEntity`, and `despawn` is recursive - so a root's
    // despawn already takes its children, and the children's own queued
    // commands then hit dead entities. With the demo world now thousands
    // of entities (vegetation tiers), plain `despawn` turned this sweep
    // into a warning per node on every Login→Loading handover. The same
    // overlap exists across systems: `terrain::cleanup_terrain` retires
    // the water volumes on this same transition, and they are
    // `RoomEntity`s too. Same idiom as the executor's full-rebuild sweep
    // and `ui::logout::cleanup_on_logout`.
    for e in room_entities {
        commands.entity(e).try_despawn();
    }
    commands.remove_resource::<LiveRoomRecord>();
    // A stale `WorldCompiled` would let the loading gate unveil an
    // uncompiled world; a stale `WorldCompileArmed` would skip the
    // next pass's one-frame compile delay.
    commands.remove_resource::<crate::world_builder::WorldCompiled>();
    commands.remove_resource::<crate::world_builder::WorldCompileArmed>();
    // Removing `WorldCompiled` alone is not enough - the diff planner
    // skips any unit whose index *and* fingerprint still match what
    // `CompiledWorld` remembers, and every anchor it remembers has just
    // been despawned above. Two unrelated seeds rarely collide, but a
    // re-roll runs the same generators over the same placement slots, so
    // the odds stop being theoretical. Reset both wholesale, exactly as
    // `ui::logout::cleanup_on_logout` does.
    commands.insert_resource(crate::world_builder::compile::CompiledWorld::default());
    commands.insert_resource(crate::world_builder::compile::CompileJob::default());
}

/// Tear the demo world down when `Login` is left. See the module docs
/// for the split of responsibilities with `terrain::cleanup_terrain`
/// (registered on the same transition by [`crate::terrain`]).
///
/// A visit to the world built ahead of it keeps it as it stands
/// ([`BuiltAhead::is_kept_by`]), and the camera with it.
pub fn end_attract_scene(
    mut commands: Commands,
    attract: Option<Res<AttractScene>>,
    built_ahead: Option<Res<BuiltAhead>>,
    guest: Option<Res<crate::guest::GuestVisit>>,
    room: Option<Res<crate::state::CurrentRoomDid>>,
    room_entities: Query<Entity, With<crate::world_builder::RoomEntity>>,
    mut cams: Query<&mut PanOrbitCamera>,
) {
    // Whatever was still on its way is another showing's to ask for.
    commands.insert_resource(AheadLoad::default());
    if attract.is_none() {
        return;
    }
    commands.remove_resource::<AttractScene>();
    let kept = built_ahead
        .as_ref()
        .is_some_and(|ahead| ahead.is_kept_by(guest.as_deref(), room.as_deref()));
    if kept {
        commands.remove_resource::<AttractReroll>();
        return;
    }
    tear_down_demo_world(&mut commands, &room_entities);
    if built_ahead.is_some() {
        ahead::discard(&mut commands);
    }
    // A re-roll queued in the same frame as a successful login would
    // otherwise outlive the login screen and re-seed a demo world behind
    // `Loading`.
    commands.remove_resource::<AttractReroll>();
    // Hand the camera back at gameplay framing so the first `InGame`
    // frame doesn't start from a 150 m bird's eye; `follow_local_player`
    // takes the focus over from there.
    for mut cam in cams.iter_mut() {
        cam.target_focus = Vec3::ZERO;
        cam.target_radius = crate::config::camera::ORBIT_RADIUS;
        cam.target_pitch = crate::config::camera::ORBIT_PITCH;
    }
}

/// Swap the current demo overland for a freshly seeded one (#978). Same
/// sweep as the exit path, minus the camera handback - the orbit keeps
/// running while the world under it changes - and followed immediately
/// by [`seed_demo_world`], so [`AttractScene`] and the pipeline gates it
/// opens stay continuously armed across the swap.
///
/// [`crate::terrain`] registers `cleanup_terrain` `.before` this system
/// on the same [`AttractReroll`] condition, which both fixes the order
/// of the two teardown halves and puts an `ApplyDeferred` between them,
/// so the terrain reset has landed before the replacement record does.
///
/// The world the card leads to goes the same way: "Change the view" shows
/// another land, and a visit loads that world as any other.
pub fn reroll_attract_scene(
    mut commands: Commands,
    attract: Option<Res<AttractScene>>,
    built_ahead: Option<Res<BuiltAhead>>,
    room_entities: Query<Entity, With<crate::world_builder::RoomEntity>>,
) {
    // The flag comes off unconditionally: a request that arrives with no
    // demo world to replace (the backdrop toggle went off in the same
    // frame, say) must not latch on and re-fire this every frame.
    commands.remove_resource::<AttractReroll>();
    if attract.is_none() {
        return;
    }
    tear_down_demo_world(&mut commands, &room_entities);
    commands.insert_resource(AheadLoad::for_the_demo_only());
    if built_ahead.is_some() {
        ahead::discard(&mut commands);
        commands.remove_resource::<crate::state::CurrentRoomDid>();
    }
    seed_demo_world(&mut commands);
}

pub struct AttractPlugin;

impl Plugin for AttractPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<LoginActivity>()
            .init_resource::<BackdropWish>()
            .init_resource::<AheadLoad>()
            .add_systems(
                Update,
                start_attract_scene.run_if(in_state(AppState::Login)),
            )
            .add_systems(
                Update,
                reroll_attract_scene
                    .run_if(in_state(AppState::Login).and_then(resource_exists::<AttractReroll>)),
            )
            .add_systems(
                PostUpdate,
                drive_attract_camera
                    .before(PanOrbitCameraSystemSet)
                    .run_if(in_state(AppState::Login).and_then(resource_exists::<AttractScene>)),
            )
            .add_systems(OnExit(AppState::Login), end_attract_scene)
            .add_systems(OnExit(AppState::Loading), ahead::forget_built_ahead);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::seeded_defaults::{RegionSource, SourceKind};

    fn draws(ms: i64) -> SourceKind {
        let did = format!("did:attract:{ms:x}");
        RegionSource::for_seed(crate::seeded_defaults::fnv1a_64(&did)).kind
    }

    /// #1772: the backdrop's world is one whose seed draws its own terrain,
    /// as the backdrop builds it - a millisecond that draws Berlin steps on
    /// to the next that does not, and one that draws its own is kept.
    #[test]
    fn the_backdrop_steps_past_a_seed_that_draws_berlin() {
        let berlin = (0..10_000i64)
            .find(|ms| draws(*ms) == SourceKind::Berlin)
            .expect("one seed in four draws Berlin");
        let (did, seed) = demo_world_after(berlin);
        assert_eq!(RegionSource::for_seed(seed).kind, SourceKind::Procedural);
        assert_eq!(seed, crate::seeded_defaults::fnv1a_64(&did));
        let stepped = i64::from_str_radix(did.trim_start_matches("did:attract:"), 16).unwrap();
        assert!(stepped > berlin);
        assert!((berlin..stepped).all(|ms| draws(ms) == SourceKind::Berlin));

        let own = (0..10_000i64)
            .find(|ms| draws(*ms) == SourceKind::Procedural)
            .expect("three seeds in four draw their own");
        assert_eq!(demo_world_after(own).0, format!("did:attract:{own:x}"));
    }

    /// **An armed `--guest` holds the backdrop off like an armed `--did`**
    /// (#1969). The shell's visit fires on the first idle frame and hands
    /// the screen over, so a demo world seeded then would be built only to
    /// be thrown away; once it has fired (and maybe failed back to the
    /// form) the screen is idle and the backdrop comes.
    #[test]
    fn an_armed_guest_visit_holds_the_backdrop_like_an_armed_sign_in() {
        use bevy::ecs::system::RunSystemOnce;
        for guest in [false, true] {
            let mut app = App::new();
            app.init_resource::<LoginActivity>();
            app.init_resource::<AheadLoad>();
            app.init_resource::<Time>();
            app.insert_resource(LoginScreenSettings {
                world_backdrop: true,
                ..LoginScreenSettings::default()
            });
            app.insert_resource(crate::boot_params::BootParams {
                target_did: Some("did:plc:friend".into()),
                autosubmit: true,
                source: crate::boot_params::BootSource::Cli,
                guest,
                ..Default::default()
            });
            app.world_mut()
                .run_system_once(start_attract_scene)
                .expect("the backdrop start runs");
            assert!(
                !app.world().contains_resource::<AttractScene>(),
                "guest {guest}: seeded behind an armed entry"
            );
            app.world_mut()
                .resource_mut::<LoginActivity>()
                .autosubmitted = true;
            app.world_mut()
                .run_system_once(start_attract_scene)
                .expect("the backdrop start runs");
            assert!(
                app.world().contains_resource::<AttractScene>(),
                "guest {guest}: no backdrop once the entry has fired"
            );
        }
    }

    /// The post-deploy check (#1963, scripts/smoke_check.mjs) waits for the
    /// seeding line this module logs before it judges the backdrop, so
    /// rewording that line would turn every deploy red.
    #[test]
    fn the_post_deploy_check_waits_for_the_seeding_line_logged_here() {
        let wanted = include_str!("../scripts/smoke_check.mjs")
            .split_once("const SEEDING_LINE = '")
            .and_then(|(_, rest)| rest.split_once('\''))
            .expect("scripts/smoke_check.mjs has no SEEDING_LINE")
            .0;
        for (file, source) in [
            ("attract.rs", include_str!("attract.rs")),
            ("ahead.rs", include_str!("attract/ahead.rs")),
        ] {
            assert!(
                source.contains(&format!("info!(\"{wanted} the "))
                    || source.contains(&format!("info!(\"{wanted} demo ")),
                "{file} no longer logs `{wanted} ...`, which scripts/smoke_check.mjs waits for"
            );
        }
    }
}
