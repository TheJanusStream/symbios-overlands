//! The play runtime in a Bevy app (#1988): a synthetic local body's
//! `Position` moved through zone and token entities over fixed steps, as
//! avian would leave it after each step. The schedule is run by hand, one
//! fixed step at a time, so every count is exact.

use avian3d::prelude::{LinearVelocity, Position, RigidBodyDisabled};
use bevy::ecs::message::Messages;
use bevy::prelude::*;

use super::geometry::ZoneVolume;
use super::runtime::{PlayResets, PlayState, apply_resets, step_play};
use super::*;
use crate::pds::{ZoneShape, ZoneVehicles};
use crate::player::{BodyRelocations, CarPreset, HumanoidPreset};
use crate::state::{CurrentRoomDid, LocalPlayer, TravelPhase, TravelingTo};
use crate::world_builder::WorldRebuilds;

const HZ: f64 = 64.0;
const DT: f64 = 1.0 / HZ;

/// The app: the runtime alone, in `FixedPostUpdate`, in a world entered.
fn app() -> App {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .add_message::<PlayEvent>()
        .insert_resource(Time::<Fixed>::from_hz(HZ))
        .insert_resource(CurrentRoomDid("did:plc:world".into()))
        .init_resource::<PlayState>()
        .init_resource::<PlayProgress>()
        .init_resource::<BodyRelocations>()
        .init_resource::<WorldRebuilds>()
        .init_resource::<PlayResets>()
        .add_systems(FixedPostUpdate, (apply_resets, step_play).chain());
    app
}

/// Where a walker's centre goes: a metre above the ground the zones stand
/// on and the tokens float a metre over.
const BODY_Y: f32 = 1.0;

/// A box zone 6 m wide, 4 m tall and 2 m deep across the +z path at `z`.
fn zone(app: &mut App, role: ZoneRole, order: u32, z: f32, vehicles: ZoneVehicles) -> Entity {
    app.world_mut()
        .spawn((
            PlayZone {
                course: "loop".into(),
                role,
                order,
                vehicles,
                volume: ZoneVolume {
                    shape: ZoneShape::Box,
                    size: Vec3::new(6.0, 4.0, 2.0),
                },
            },
            GlobalTransform::from_translation(Vec3::new(0.0, 0.0, z)),
            Visibility::Inherited,
        ))
        .id()
}

/// The course of the run tests: a start at z 0, a gate at 10, a finish at
/// 20; each entered at its near face, one metre before its centre.
fn course(app: &mut App) {
    zone(app, ZoneRole::Start, 0, 0.0, ZoneVehicles::Foot);
    zone(app, ZoneRole::Gate, 1, 10.0, ZoneVehicles::Any);
    zone(app, ZoneRole::Finish, 0, 20.0, ZoneVehicles::Any);
}

/// A collectible's node at `z` with its token as a child, as the dispatch
/// draws one, and a second child beside it (a pedestal); returns the node.
fn token(app: &mut App, hunt: &str, z: f32) -> Entity {
    let world = app.world_mut();
    let mesh = world
        .spawn((looks::TokenMotion { phase: 0.0 }, Visibility::Inherited))
        .id();
    let pedestal = world.spawn(Visibility::Inherited).id();
    world
        .spawn((
            PlayPiece { hunt: hunt.into() },
            GlobalTransform::from_translation(Vec3::new(0.0, 0.0, z)),
            Visibility::Inherited,
        ))
        .add_children(&[mesh, pedestal])
        .id()
}

/// A piece's children: its token first, then its pedestal.
fn parts(app: &App, piece: Entity) -> [Entity; 2] {
    let children = app.world().get::<Children>(piece).expect("a piece's parts");
    [children[0], children[1]]
}

fn visibility(app: &App, entity: Entity) -> Visibility {
    *app.world().get::<Visibility>(entity).expect("a visibility")
}

fn body(app: &mut App, z: f32) -> Entity {
    app.world_mut()
        .spawn((
            LocalPlayer,
            HumanoidPreset,
            Position(Vec3::new(0.0, BODY_Y, z)),
            LinearVelocity::ZERO,
        ))
        .id()
}

/// One fixed step with the body moved to `z` by its own motion: its
/// velocity explains the move exactly.
fn walk_to(app: &mut App, body: Entity, z: f32) {
    let mut entity = app.world_mut().entity_mut(body);
    let from = entity.get::<Position>().expect("a body").0;
    let to = Vec3::new(0.0, BODY_Y, z);
    entity.insert((Position(to), LinearVelocity((to - from) / DT as f32)));
    app.world_mut().run_schedule(FixedPostUpdate);
}

/// One fixed step with the body set down at `z` and no velocity: a move
/// it did not make itself.
fn set_down(app: &mut App, body: Entity, z: f32) {
    app.world_mut()
        .entity_mut(body)
        .insert((Position(Vec3::new(0.0, BODY_Y, z)), LinearVelocity::ZERO));
    app.world_mut().run_schedule(FixedPostUpdate);
}

/// One fixed step where the body does not move.
fn hold(app: &mut App) {
    app.world_mut().run_schedule(FixedPostUpdate);
}

/// Walk from `from` to `to` in half-metre steps (32 m/s), either way,
/// each position computed afresh so no rounding builds up.
fn walk(app: &mut App, body: Entity, from: f32, to: f32) {
    let stride = 0.5_f32.copysign(to - from);
    let steps = ((to - from) / stride).round() as i32;
    for k in 1..=steps {
        walk_to(app, body, from + stride * k as f32);
    }
}

fn events(app: &mut App) -> Vec<PlayEvent> {
    app.world_mut()
        .resource_mut::<Messages<PlayEvent>>()
        .drain()
        .collect()
}

fn finished(events: &[PlayEvent]) -> Option<f64> {
    events.iter().find_map(|event| match event {
        PlayEvent::RunFinished { seconds, .. } => Some(*seconds),
        _ => None,
    })
}

fn abandoned(events: &[PlayEvent]) -> Option<AbandonReason> {
    events.iter().find_map(|event| match event {
        PlayEvent::RunAbandoned { reason, .. } => Some(*reason),
        _ => None,
    })
}

fn started(events: &[PlayEvent]) -> bool {
    events
        .iter()
        .any(|event| matches!(event, PlayEvent::RunStarted { .. }))
}

/// A body walked through start, gate and finish runs the course, timed
/// from the start's face to the finish's to the sub-step.
#[test]
fn a_body_walked_through_the_course_runs_it_against_the_clock() {
    let mut app = app();
    course(&mut app);
    let body = body(&mut app, -5.2);
    hold(&mut app);
    walk(&mut app, body, -5.2, 0.3);
    let so_far = events(&mut app);
    assert!(started(&so_far), "{so_far:?}");
    let run = app.world().resource::<PlayProgress>().run.clone();
    assert_eq!(run.map(|run| (run.passed, run.gates)), Some((0, 1)));
    walk(&mut app, body, 0.3, 25.3);
    let rest = events(&mut app);
    assert!(
        rest.iter()
            .any(|event| matches!(event, PlayEvent::GatePassed { passed: 1, .. })),
        "{rest:?}"
    );
    // From z -1 to z 19 at 0.5 m a step: 40 steps.
    let seconds = finished(&rest).expect("the run finished");
    assert!((seconds - 40.0 * DT).abs() < 1e-4, "{seconds}");
    assert_eq!(app.world().resource::<PlayProgress>().run, None);
}

/// A body that is not one the start admits is refused, and runs nothing.
#[test]
fn a_car_at_a_foot_start_is_refused() {
    let mut app = app();
    course(&mut app);
    let body = body(&mut app, -5.2);
    app.world_mut()
        .entity_mut(body)
        .remove::<HumanoidPreset>()
        .insert(CarPreset);
    hold(&mut app);
    walk(&mut app, body, -5.2, 25.3);
    let events = events(&mut app);
    assert!(
        events.iter().any(|event| matches!(
            event,
            PlayEvent::RunRefused {
                allowed: ZoneVehicles::Foot,
                ..
            }
        )),
        "{events:?}"
    );
    assert!(!started(&events) && finished(&events).is_none());
}

/// A winged body counts as air for courses (#1993, the owner's decision):
/// walking, it is still refused at a foot start, and told why, and it runs
/// an air course on its feet. The record decides, read through
/// `LiveAvatarRecord`; a record that stops flying makes the body a walker
/// again, which ends a run going as a body swap does.
#[test]
fn a_winged_body_runs_air_courses_not_foot_ones() {
    let winged = || {
        let mut record = crate::pds::AvatarRecord::default_for_seed(1);
        let on_foot = crate::pds::HumanoidParams {
            flight: Some(crate::pds::FlightParams::default()),
            ..Default::default()
        };
        record.locomotion = crate::pds::LocomotionConfig::Humanoid(Box::new(on_foot));
        crate::state::LiveAvatarRecord(record)
    };
    let mut foot = app();
    foot.insert_resource(winged());
    course(&mut foot);
    let walker = body(&mut foot, -5.2);
    hold(&mut foot);
    walk(&mut foot, walker, -5.2, 25.3);
    let seen = events(&mut foot);
    assert!(
        seen.iter().any(|event| matches!(
            event,
            PlayEvent::RunRefused {
                allowed: ZoneVehicles::Foot,
                winged: true,
                ..
            }
        )),
        "{seen:?}"
    );
    assert!(!started(&seen));

    let mut air = app();
    air.insert_resource(winged());
    zone(&mut air, ZoneRole::Start, 0, 0.0, ZoneVehicles::Air);
    zone(&mut air, ZoneRole::Gate, 1, 10.0, ZoneVehicles::Any);
    zone(&mut air, ZoneRole::Finish, 0, 20.0, ZoneVehicles::Any);
    let walker = body(&mut air, -5.2);
    hold(&mut air);
    walk(&mut air, walker, -5.2, 5.0);
    assert!(started(&events(&mut air)), "an air course admits it");
    // The record stops flying mid-run: a walker now, the run ends.
    let mut live = air
        .world_mut()
        .resource_mut::<crate::state::LiveAvatarRecord>();
    if let crate::pds::LocomotionConfig::Humanoid(on_foot) = &mut live.0.locomotion {
        on_foot.flight = None;
    }
    walk(&mut air, walker, 5.0, 6.0);
    assert_eq!(abandoned(&events(&mut air)), Some(AbandonReason::BodySwap));
}

/// Frozen steps do not count: the clock reads the steps walked alone.
#[test]
fn steps_frozen_are_not_on_the_clock() {
    let mut app = app();
    course(&mut app);
    let body = body(&mut app, -5.2);
    hold(&mut app);
    walk(&mut app, body, -5.2, 5.3);
    app.world_mut().entity_mut(body).insert(RigidBodyDisabled);
    for _ in 0..100 {
        hold(&mut app);
    }
    app.world_mut()
        .entity_mut(body)
        .remove::<RigidBodyDisabled>();
    walk(&mut app, body, 5.3, 25.3);
    let seconds = finished(&events(&mut app)).expect("the run finished");
    assert!((seconds - 40.0 * DT).abs() < 1e-4, "{seconds}");
}

/// A frozen body moved by hand past the slide allowance was relocated.
#[test]
fn a_frozen_body_moved_by_hand_ends_the_run() {
    let mut app = app();
    course(&mut app);
    let body = body(&mut app, -5.2);
    hold(&mut app);
    walk(&mut app, body, -5.2, 5.3);
    app.world_mut().entity_mut(body).insert(RigidBodyDisabled);
    hold(&mut app);
    set_down(&mut app, body, 5.6);
    assert_eq!(abandoned(&events(&mut app)), None, "0.3 m is within it");
    set_down(&mut app, body, 7.0);
    assert_eq!(abandoned(&events(&mut app)), Some(AbandonReason::Relocated));
}

/// Each way a run ends without a time, and none of them ends a hunt but a
/// rebuild.
#[test]
fn a_relocation_a_journey_and_a_rebuild_end_the_run() {
    // The explicit count: a respawn set the body down a short way on.
    let mut app = app();
    course(&mut app);
    let body = body(&mut app, -5.2);
    hold(&mut app);
    walk(&mut app, body, -5.2, 5.3);
    events(&mut app);
    app.world_mut().resource_mut::<BodyRelocations>().bump();
    walk_to(&mut app, body, 5.8);
    assert_eq!(abandoned(&events(&mut app)), Some(AbandonReason::Relocated));

    // The backstop: ten metres in a step its velocity does not explain -
    // set down inside the gate, which is seeded, not passed.
    let mut app = self::app();
    course(&mut app);
    let body = self::body(&mut app, -5.2);
    hold(&mut app);
    walk(&mut app, body, -5.2, 0.3);
    events(&mut app);
    set_down(&mut app, body, 10.0);
    let now = events(&mut app);
    assert_eq!(abandoned(&now), Some(AbandonReason::Relocated));
    assert!(
        !now.iter()
            .any(|event| matches!(event, PlayEvent::GatePassed { .. })),
        "{now:?}"
    );
    // Walking on out of the gate enters nothing.
    walk(&mut app, body, 10.0, 12.0);
    assert!(events(&mut app).is_empty());

    // A journey.
    let mut app = self::app();
    course(&mut app);
    let body = self::body(&mut app, -5.2);
    hold(&mut app);
    walk(&mut app, body, -5.2, 0.3);
    events(&mut app);
    app.insert_resource(TravelingTo {
        target_did: "did:plc:elsewhere".into(),
        target_pos: None,
        target_label: None,
        phase: TravelPhase::Fetching,
    });
    hold(&mut app);
    assert_eq!(abandoned(&events(&mut app)), Some(AbandonReason::Travel));

    // A rebuild.
    let mut app = self::app();
    course(&mut app);
    let body = self::body(&mut app, -5.2);
    hold(&mut app);
    walk(&mut app, body, -5.2, 0.3);
    events(&mut app);
    app.world_mut().resource_mut::<WorldRebuilds>().bump();
    walk_to(&mut app, body, 0.8);
    assert_eq!(
        abandoned(&events(&mut app)),
        Some(AbandonReason::WorldRebuilt)
    );

    // Another world.
    let mut app = self::app();
    course(&mut app);
    let body = self::body(&mut app, -5.2);
    hold(&mut app);
    walk(&mut app, body, -5.2, 0.3);
    events(&mut app);
    app.insert_resource(CurrentRoomDid("did:plc:elsewhere".into()));
    walk_to(&mut app, body, 0.8);
    assert_eq!(abandoned(&events(&mut app)), Some(AbandonReason::LeftWorld));
}

/// A body spawned inside a start starts nothing until it leaves and comes
/// back.
#[test]
fn a_body_spawned_inside_the_start_starts_nothing() {
    let mut app = app();
    course(&mut app);
    let body = body(&mut app, 0.0);
    hold(&mut app);
    walk(&mut app, body, 0.0, 0.5);
    assert!(!started(&events(&mut app)));
    walk(&mut app, body, 0.5, 3.0);
    walk(&mut app, body, 3.0, 0.0);
    assert!(started(&events(&mut app)));
}

/// Tokens touched are found and hidden, the hunt completes with its time;
/// a relocation leaves the hunt be and a rebuild resets it. Only the token
/// hides (critic M2): the piece's node and what else it carries stand as
/// built, so nothing under it is left solid, sounding or running unseen.
#[test]
fn a_hunt_counts_hides_and_resets_only_on_a_rebuild() {
    let mut app = app();
    let first = token(&mut app, "gold", 5.0);
    let second = token(&mut app, "gold", 15.0);
    token(&mut app, "seeds", 100.0);
    let body = body(&mut app, -5.1);
    hold(&mut app);
    walk(&mut app, body, -5.1, 25.4);
    let found = events(&mut app);
    let seconds = found
        .iter()
        .find_map(|event| match event {
            PlayEvent::HuntCompleted {
                hunt,
                seconds,
                pieces: 2,
            } if hunt == "gold" => Some(*seconds),
            _ => None,
        })
        .expect("the gold hunt completed");
    // Reach 0.7 m (no collider box): touched at z 4.3 and 14.3, 0.8 of a step in each time: 20 steps.
    assert!((seconds - 20.0 * DT).abs() < 1e-4, "{seconds}");
    for piece in [first, second] {
        let [mesh, pedestal] = parts(&app, piece);
        assert_eq!(visibility(&app, mesh), Visibility::Hidden, "the token");
        assert_eq!(visibility(&app, piece), Visibility::Inherited, "the node");
        assert_eq!(visibility(&app, pedestal), Visibility::Inherited);
    }
    let progress = app.world().resource::<PlayProgress>().hunts.clone();
    assert_eq!(progress.len(), 2, "both hunts are listed: {progress:?}");
    assert!(progress[0].complete && progress[0].found == 2);
    assert_eq!((progress[1].found, progress[1].pieces), (0, 1));

    // A relocation back past the tokens: nothing is found again, nothing
    // forgotten.
    app.world_mut().resource_mut::<BodyRelocations>().bump();
    set_down(&mut app, body, -5.1);
    walk(&mut app, body, -5.1, 25.4);
    let again = events(&mut app);
    assert!(
        !again
            .iter()
            .any(|event| matches!(event, PlayEvent::PieceFound { .. })),
        "{again:?}"
    );
    assert_eq!(app.world().resource::<PlayProgress>().hunts[0].found, 2);

    // A rebuild: the tokens come back and the hunt starts over.
    app.world_mut().resource_mut::<WorldRebuilds>().bump();
    hold(&mut app);
    assert_eq!(
        visibility(&app, parts(&app, first)[0]),
        Visibility::Inherited
    );
    assert_eq!(app.world().resource::<PlayProgress>().hunts[0].found, 0);
    walk(&mut app, body, 25.4, 10.4);
    assert!(
        events(&mut app)
            .iter()
            .any(|event| matches!(event, PlayEvent::PieceFound { found: 1, .. })),
        "the second token is found again"
    );
}

/// Critic L1: while the world is still building nothing is detected or
/// counted, so a hunt cannot complete short of pieces still to come, nor a
/// course be run past gates not yet there; the first step after the build
/// seeds where the body stands, and play goes on from there.
#[test]
fn nothing_is_detected_while_the_world_is_still_building() {
    use crate::world_builder::compile::CompileJob;
    let mut app = app();
    app.insert_resource(CompileJob::running());
    course(&mut app);
    let coin = token(&mut app, "gold", 5.0);
    let body = body(&mut app, -5.1);
    hold(&mut app);
    walk(&mut app, body, -5.1, 25.4);
    let building = events(&mut app);
    assert!(building.is_empty(), "{building:?}");
    assert_eq!(
        visibility(&app, parts(&app, coin)[0]),
        Visibility::Inherited
    );

    // Built: the way back finds the coin, the way out runs the course.
    app.insert_resource(CompileJob::default());
    hold(&mut app);
    walk(&mut app, body, 25.4, -5.1);
    walk(&mut app, body, -5.1, 25.4);
    let built = events(&mut app);
    assert!(
        built
            .iter()
            .any(|event| matches!(event, PlayEvent::HuntCompleted { .. })),
        "{built:?}"
    );
    assert!(finished(&built).is_some(), "{built:?}");
}

/// A framed zone of `course`: its node with two frame parts, each painted
/// as the looks paint them (built material, `FramePaint`); returns the node
/// and its parts.
fn framed_zone(
    app: &mut App,
    course: &str,
    role: ZoneRole,
    order: u32,
    z: f32,
) -> (Entity, [Entity; 2]) {
    let paint = match role {
        ZoneRole::Gate => looks::Paint::Gate,
        ZoneRole::Start => looks::Paint::Start,
        _ => looks::Paint::Chequer,
    };
    let world = app.world_mut();
    let built = world.resource_scope(|world, mut looks: Mut<looks::LookAssets>| {
        let mut materials = world.resource_mut::<Assets<StandardMaterial>>();
        looks.shaded(paint, shade::Shade::AsBuilt, &mut materials)
    });
    let parts = [(); 2].map(|_| {
        world
            .spawn((looks::FramePaint(paint), MeshMaterial3d(built.clone())))
            .id()
    });
    let node = world
        .spawn((
            PlayZone {
                course: course.into(),
                role,
                order,
                vehicles: ZoneVehicles::Any,
                volume: ZoneVolume {
                    shape: ZoneShape::Box,
                    size: Vec3::new(6.0, 4.0, 2.0),
                },
            },
            GlobalTransform::from_translation(Vec3::new(0.0, 0.0, z)),
            Visibility::Inherited,
        ))
        .add_children(&parts)
        .id();
    (node, parts)
}

fn material(app: &App, part: Entity) -> Handle<StandardMaterial> {
    app.world()
        .get::<MeshMaterial3d<StandardMaterial>>(part)
        .expect("a part's material")
        .0
        .clone()
}

/// The glow and the dim on a walked course (#1989): the next gate glows,
/// a passed gate dims and the finish glows once it is next; the start,
/// another course's gate and every frame after the finish are as built.
/// Only the frame parts change, and only for the running course.
#[test]
fn the_next_gate_glows_a_passed_one_dims_and_all_come_back() {
    let mut app = app();
    app.init_resource::<looks::LookAssets>()
        .init_resource::<Assets<StandardMaterial>>()
        .add_systems(Update, shade::shade_zones);
    let (_, start) = framed_zone(&mut app, "loop", ZoneRole::Start, 0, 0.0);
    let (_, gate) = framed_zone(&mut app, "loop", ZoneRole::Gate, 1, 10.0);
    let (_, finish) = framed_zone(&mut app, "loop", ZoneRole::Finish, 0, 20.0);
    let (_, other) = framed_zone(&mut app, "dash", ZoneRole::Gate, 1, 10.0);
    let built = |app: &App, parts: [Entity; 2]| parts.map(|part| material(app, part));
    let (start_built, gate_built, finish_built, other_built) = (
        built(&app, start),
        built(&app, gate),
        built(&app, finish),
        built(&app, other),
    );
    let body = body(&mut app, -5.2);
    hold(&mut app);
    app.world_mut().run_schedule(Update);
    assert_eq!(built(&app, gate), gate_built, "no run: as built");

    walk(&mut app, body, -5.2, 0.3);
    app.world_mut().run_schedule(Update);
    let glowing = built(&app, gate);
    assert_ne!(glowing, gate_built, "the next gate glows");
    assert_eq!(glowing[0], glowing[1], "both its parts");
    let glow = app
        .world()
        .resource::<Assets<StandardMaterial>>()
        .get(&glowing[0])
        .expect("the glow's material")
        .emissive;
    assert!(glow.red > 1.0, "{glow:?}");
    assert_eq!(built(&app, finish), finish_built, "the finish is not next");
    assert_eq!(built(&app, start), start_built);
    assert_eq!(built(&app, other), other_built, "another course's gate");

    walk(&mut app, body, 0.3, 12.0);
    app.world_mut().run_schedule(Update);
    let dimmed = built(&app, gate);
    assert!(
        dimmed != gate_built && dimmed != glowing,
        "the passed gate dims"
    );
    assert_ne!(built(&app, finish), finish_built, "the finish glows");
    assert_eq!(built(&app, other), other_built);

    walk(&mut app, body, 12.0, 25.3);
    assert!(finished(&events(&mut app)).is_some());
    app.world_mut().run_schedule(Update);
    assert_eq!(built(&app, gate), gate_built, "back as built");
    assert_eq!(built(&app, finish), finish_built);
    assert_eq!(built(&app, start), start_built);
    assert_eq!(built(&app, other), other_built);
}

/// A zone of `course` with a ring (#1991), its parts spawned by the looks'
/// own spawn, as the dispatch spawns them for a running zone, hung under
/// its node; returns the node and its parts.
fn ringed_zone(
    app: &mut App,
    course: &str,
    role: ZoneRole,
    order: u32,
    z: f32,
) -> (Entity, Vec<Entity>) {
    use bevy::ecs::system::RunSystemOnce;
    let params = crate::pds::ZoneParams {
        role,
        order,
        course: course.into(),
        look: crate::pds::ZoneLook::Ring,
        size: crate::pds::Fp3([6.0, 4.0, 2.0]),
        ..Default::default()
    };
    let parts = app
        .world_mut()
        .run_system_once(
            move |mut commands: Commands,
                  mut looks: ResMut<looks::LookAssets>,
                  mut meshes: ResMut<Assets<Mesh>>,
                  mut materials: ResMut<Assets<StandardMaterial>>| {
                looks::spawn_look_parts(
                    &mut commands,
                    &mut looks,
                    &mut meshes,
                    &mut materials,
                    &params,
                )
            },
        )
        .expect("the parts spawn");
    let node = app
        .world_mut()
        .spawn((
            PlayZone {
                course: course.into(),
                role,
                order,
                vehicles: ZoneVehicles::Any,
                volume: ZoneVolume {
                    shape: ZoneShape::Box,
                    size: Vec3::new(6.0, 4.0, 2.0),
                },
            },
            GlobalTransform::from_translation(Vec3::new(0.0, 0.0, z)),
            Visibility::Inherited,
        ))
        .add_children(&parts)
        .id();
    (node, parts)
}

/// A ring is drawn with the frame's parts (#1991): each carries its built
/// paint, so the next gate's ring glows, a passed one dims, a finish's
/// light and dark segments glow once it is next, and all come back as
/// built when the run ends - as an arch's do.
#[test]
fn a_rings_parts_glow_and_dim_as_an_arch_does() {
    let mut app = app();
    app.init_resource::<looks::LookAssets>()
        .init_resource::<Assets<StandardMaterial>>()
        .init_resource::<Assets<Mesh>>()
        .add_systems(Update, shade::shade_zones);
    framed_zone(&mut app, "loop", ZoneRole::Start, 0, 0.0);
    let (_, gate) = ringed_zone(&mut app, "loop", ZoneRole::Gate, 1, 10.0);
    let (_, finish) = ringed_zone(&mut app, "loop", ZoneRole::Finish, 0, 20.0);
    let paints = |parts: &[Entity]| -> Vec<looks::Paint> {
        parts
            .iter()
            .map(|part| {
                app.world()
                    .get::<looks::FramePaint>(*part)
                    .expect("a paint")
                    .0
            })
            .collect()
    };
    assert_eq!(paints(&gate), vec![looks::Paint::Gate], "one amber hoop");
    let finish_paints = paints(&finish);
    assert!(finish_paints.len() >= 8, "{finish_paints:?}");
    assert!(finish_paints.contains(&looks::Paint::FinishLight));
    assert!(finish_paints.contains(&looks::Paint::FinishDark));
    let built = |app: &App, parts: &[Entity]| -> Vec<Handle<StandardMaterial>> {
        parts.iter().map(|part| material(app, *part)).collect()
    };
    let (gate_built, finish_built) = (built(&app, &gate), built(&app, &finish));

    let body = body(&mut app, -5.2);
    hold(&mut app);
    walk(&mut app, body, -5.2, 0.3);
    app.world_mut().run_schedule(Update);
    let glowing = built(&app, &gate);
    assert_ne!(glowing, gate_built, "the next gate's ring glows");
    assert_eq!(built(&app, &finish), finish_built, "the finish is not next");

    walk(&mut app, body, 0.3, 12.0);
    app.world_mut().run_schedule(Update);
    let dimmed = built(&app, &gate);
    assert!(
        dimmed != gate_built && dimmed != glowing,
        "the passed ring dims"
    );
    let lit = built(&app, &finish);
    assert!(
        lit.iter().zip(&finish_built).all(|(now, was)| now != was),
        "every segment of the finish's ring glows"
    );

    walk(&mut app, body, 12.0, 25.3);
    assert!(finished(&events(&mut app)).is_some());
    app.world_mut().run_schedule(Update);
    assert_eq!(built(&app, &gate), gate_built, "back as built");
    assert_eq!(built(&app, &finish), finish_built);
}

/// The Lap arch (#1991): a finish and a start in one volume, as the
/// catalogue piece builds them (a start child at the finish's own pose),
/// with a gate out along the way. Every crossing of the arch enters both
/// at the same instant, and the runtime takes the finish first: the first
/// crossing starts the run (no run to finish), and each later one, after
/// the gate, records the lap and starts the next.
#[test]
fn a_lap_arch_records_each_lap_and_starts_the_next() {
    let mut app = app();
    let arch = GlobalTransform::from_translation(Vec3::ZERO);
    // The child's world pose as the hierarchy makes it: the parent's times
    // its own identity, bit for bit the parent's.
    let child = arch * GlobalTransform::IDENTITY;
    assert_eq!(arch, child);
    for (role, at) in [(ZoneRole::Finish, arch), (ZoneRole::Start, child)] {
        app.world_mut().spawn((
            PlayZone {
                course: "loop".into(),
                role,
                order: 1,
                vehicles: ZoneVehicles::Any,
                volume: ZoneVolume {
                    shape: ZoneShape::Box,
                    size: Vec3::new(6.0, 4.0, 2.0),
                },
            },
            at,
            Visibility::Inherited,
        ));
    }
    zone(&mut app, ZoneRole::Gate, 1, 10.0, ZoneVehicles::Any);
    let body = body(&mut app, -5.2);
    hold(&mut app);

    // Out through the arch to the gate: the run starts, the gate passes.
    walk(&mut app, body, -5.2, 12.0);
    let out = events(&mut app);
    assert!(
        matches!(out.first(), Some(PlayEvent::RunStarted { .. })),
        "{out:?}"
    );
    assert!(finished(&out).is_none(), "{out:?}");
    assert!(
        out.iter()
            .any(|event| matches!(event, PlayEvent::GatePassed { .. })),
        "{out:?}"
    );

    // Back through the arch: the lap is recorded, then the next one starts.
    walk(&mut app, body, 12.0, -5.2);
    let back = events(&mut app);
    let finish_at = back
        .iter()
        .position(|event| matches!(event, PlayEvent::RunFinished { .. }))
        .unwrap_or_else(|| panic!("the lap is recorded: {back:?}"));
    let start_at = back
        .iter()
        .position(|event| matches!(event, PlayEvent::RunStarted { .. }))
        .unwrap_or_else(|| panic!("the next lap starts: {back:?}"));
    assert!(finish_at < start_at, "{back:?}");
    assert!(
        finished(&back).is_some_and(|seconds| seconds > 0.1),
        "{back:?}"
    );
}

/// #2013: starting a hunt over forgets this visitor's finds in it - its
/// found tokens show again and can be found again, its count and clock
/// restart, it is complete no more - and leaves every other hunt and a run
/// under way as they were.
#[test]
fn a_hunt_started_over_shows_its_tokens_and_counts_afresh() {
    let mut app = app();
    course(&mut app);
    let first = token(&mut app, "gold", 5.0);
    let second = token(&mut app, "gold", 15.0);
    let seed = token(&mut app, "seeds", 12.0);
    let body = body(&mut app, -5.2);
    hold(&mut app);
    // Through the start (a run begins), both coins, the seed and the gate.
    walk(&mut app, body, -5.2, 17.0);
    let seen = events(&mut app);
    assert!(started(&seen), "{seen:?}");
    let hunts = app.world().resource::<PlayProgress>().hunts.clone();
    assert!(hunts[0].complete && hunts[0].found == 2, "{hunts:?}");
    assert_eq!(hunts[1].found, 1);

    app.world_mut().resource_mut::<PlayResets>().request("gold");
    hold(&mut app);
    for piece in [first, second] {
        assert_eq!(
            visibility(&app, parts(&app, piece)[0]),
            Visibility::Inherited,
            "a gold token shows again"
        );
    }
    assert_eq!(
        visibility(&app, parts(&app, seed)[0]),
        Visibility::Hidden,
        "another hunt's token stays found"
    );
    let hunts = app.world().resource::<PlayProgress>().hunts.clone();
    assert_eq!(
        (hunts[0].found, hunts[0].seconds, hunts[0].complete),
        (0, 0.0, false),
        "{hunts:?}"
    );
    assert_eq!(hunts[1].found, 1, "the other hunt goes on");
    assert!(
        app.world().resource::<PlayProgress>().run.is_some(),
        "the run under way goes on"
    );
    assert!(
        abandoned(&events(&mut app)).is_none(),
        "a start-over ends no run"
    );

    // On to the finish, then back past the coins: found again from one.
    walk(&mut app, body, 17.0, 25.3);
    assert!(finished(&events(&mut app)).is_some());
    walk(&mut app, body, 25.3, 0.5);
    let again = events(&mut app);
    assert!(
        again.iter().any(
            |event| matches!(event, PlayEvent::PieceFound { hunt, found: 1, .. } if hunt == "gold")
        ),
        "{again:?}"
    );
    assert!(
        again
            .iter()
            .any(|event| matches!(event, PlayEvent::HuntCompleted { hunt, .. } if hunt == "gold")),
        "the hunt completes again: {again:?}"
    );
}
