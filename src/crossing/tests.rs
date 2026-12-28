//! Walked, run, jumped, driven and flown through two halves in one region, on
//! the player's own benches: the game's systems over avian, and the crossing's
//! after its step as the game has them.

use std::f32::consts::PI;

use avian3d::prelude::*;
use bevy::ecs::schedule::Schedules;
use bevy::prelude::*;

use super::door::{self, Gate, Verdict, Why};
use super::frame::Frame;
use super::journey::{Passage, Stage};
use super::{CameOut, CrossedOver, Opening, Unsaved, UnsavedWork, pass};
use crate::next_region::NextRegion;
use crate::pds::avatar::AvatarRecord;
use crate::pds::avatar::locomotion::Beast;
use crate::pds::{Half, LocomotionConfig, PlacedHalf};
use crate::player::sim::{BENCH_HZ, DriveBench, FlightBench, WalkBench, frame_rate_app};
use crate::state::{CurrentRoomDid, TravelPhase, TravelingTo};
use crate::vehicles::beast_record;

const HERE: &str = "did:plc:here";

fn wearing(locomotion: LocomotionConfig) -> AvatarRecord {
    let mut record = crate::vehicles::avatar_for_did("did:plc:crossing-bench");
    record.locomotion = locomotion;
    record
}

fn person() -> AvatarRecord {
    wearing(LocomotionConfig::Humanoid(Box::default()))
}

/// The crossing's own systems in `world`, as the plugin has them, and a camera
/// behind the body for the walk to read its way from.
fn install(world: &mut World) {
    world.init_resource::<CameOut>();
    world.init_resource::<pass::Passing>();
    world.init_resource::<Messages<CrossedOver>>();
    world.init_resource::<crate::player::BodyRelocations>();
    world.insert_resource(CurrentRoomDid(HERE.into()));
    world.spawn((
        Camera3d::default(),
        crate::camera::WorldCamera,
        Transform::from_xyz(0.0, 5.0, 12.0),
        GlobalTransform::from(Transform::from_xyz(0.0, 5.0, 12.0)),
    ));
    world.resource_mut::<Schedules>().add_systems(
        FixedPostUpdate,
        (
            door::judge,
            door::hang_panes,
            super::journey::watch,
            pass::look_for_crossing,
            pass::cross,
        )
            .chain()
            .after(PhysicsSystems::Last),
    );
}

/// An opening of the region standing at `at`.
fn opening(name: &str, to: &str, size: Vec3, at: Transform, order: usize) -> impl Bundle {
    (
        Opening {
            half: Half {
                name: name.into(),
                to: to.into(),
                ..default()
            },
            target_did: HERE.into(),
            target_pos: Vec3::ZERO,
            size,
            key: (order, Vec::new()),
            arrives: true,
        },
        Gate::default(),
        at,
        GlobalTransform::from(at),
        Visibility::default(),
    )
}

const DOOR: Vec3 = Vec3::new(3.0, 3.0, 0.0);

/// A standing transform turned `yaw` about Y.
fn stood(at: Vec3, yaw: f32) -> Transform {
    Transform::from_translation(at).with_rotation(Quat::from_rotation_y(yaw))
}

/// Two halves: "near" across the bench body's way at `z = ahead`, its front
/// toward the body, and "far" at `far`.
fn pair(world: &mut World, ahead: f32, size: Vec3, far: Transform, far_size: Vec3) {
    install(world);
    world.spawn(opening(
        "near",
        "far",
        size,
        stood(Vec3::new(0.0, 0.0, ahead), PI),
        0,
    ));
    world.spawn(opening("far", "near", far_size, far, 1));
}

/// Stand the half "near" at `to` instead.
fn move_near(world: &mut World, to: Transform) {
    for (opening, mut at, mut seen) in world
        .query::<(&Opening, &mut Transform, &mut GlobalTransform)>()
        .iter_mut(world)
    {
        if opening.half.name == "near" {
            *at = to;
            *seen = GlobalTransform::from(to);
        }
    }
}

fn gate(world: &mut World, name: &str) -> Gate {
    world
        .query::<(&Opening, &Gate)>()
        .iter(world)
        .find(|(opening, _)| opening.half.name == name)
        .map(|(_, gate)| *gate)
        .expect("it stands")
}

fn crossings(world: &World) -> usize {
    world.resource::<crate::player::BodyRelocations>().count() as usize
}

/// What the tests ask of any bench.
trait Bench {
    fn step(&mut self);
    fn at(&self) -> Vec3;
    fn turned(&self) -> Quat;
    fn speed(&self) -> Vec3;
    fn world(&mut self) -> &mut World;
}

macro_rules! bench {
    ($($bench:ty),*) => {$(
        impl Bench for $bench {
            fn step(&mut self) { <$bench>::step(self); }
            fn at(&self) -> Vec3 { self.position() }
            fn turned(&self) -> Quat { self.rotation() }
            fn speed(&self) -> Vec3 { self.velocity() }
            fn world(&mut self) -> &mut World { self.world_mut() }
        }
    )*};
}
bench!(WalkBench, DriveBench, FlightBench);

/// One crossing as it was measured: the step before it and the step it was
/// done in.
#[derive(Debug)]
struct Seen {
    before: (Vec3, Quat, Vec3),
    after: (Vec3, Quat, Vec3),
}

/// Step until the body has gone through an opening once more.
fn until_through(bench: &mut impl Bench, seconds: f64) -> Seen {
    let done = crossings(bench.world());
    for _ in 0..(seconds * BENCH_HZ) as usize {
        let before = (bench.at(), bench.turned(), bench.speed());
        bench.step();
        if crossings(bench.world()) > done {
            let after = (bench.at(), bench.turned(), bench.speed());
            return Seen { before, after };
        }
    }
    panic!("nobody went through in {seconds} s: at {}", bench.at());
}

/// Tell and check what a crossing kept: the speed within what one step of the
/// body's own acceleration changes, the way it goes and faces turned by
/// `yaw`, and the place in the opening to the step it went on by.
fn kept(what: &str, seen: &Seen, near: &Frame, far: &Frame, yaw: f32) {
    let (was, faced, went) = seen.before;
    let (is, faces, goes) = seen.after;
    let turn = Quat::from_rotation_y(yaw);
    let (a, b) = (near.to_local(was), far.to_local(is));
    println!(
        "{what:<26} speed {:6.3} -> {:6.3} m/s, across {:+.3} -> {:+.3} m, over the floor \
         {:.3} -> {:.3} m, {:+.3} m before the line -> {:+.3} m past it",
        went.length(),
        goes.length(),
        a.x,
        -b.x,
        a.y,
        b.y,
        a.z,
        -b.z,
    );
    assert!(
        (turn * went).distance(goes) < 0.6,
        "{what}: went {went}, goes {goes}"
    );
    assert!(
        (turn * faced * Vec3::NEG_Z).distance(faces * Vec3::NEG_Z) < 0.06,
        "{what}: the heading"
    );
    // One step on from where it was, in the far opening's own frame.
    let step = went.length() / BENCH_HZ as f32 + 0.03;
    assert!((a.x + b.x).abs() < step, "{what}: across {} {}", a.x, b.x);
    assert!((a.y - b.y).abs() < step, "{what}: height {} {}", a.y, b.y);
    // Past the line; or, taken where it stood within a space, not back.
    let back = if a.z < -0.5 { 0.01 - a.z } else { 0.0 };
    assert!(
        (-b.z - a.z) < step && b.z <= back,
        "{what}: {} {}",
        a.z,
        b.z
    );
}

fn frame(at: Transform, size: Vec3) -> Frame {
    Frame::of(&GlobalTransform::from(at), size).expect("it stands")
}

/// On foot, running and jumping, with the far half turned every which way: the
/// speed, the heading and the place in the opening are kept, and the key held
/// goes on meaning ahead.
#[test]
fn a_person_goes_through_as_they_went_in() {
    for quarter in [0.0, 0.5, 1.0, 1.5, 0.3] {
        let yaw = quarter * PI;
        for (what, keys, jumps) in [
            ("walking", &[KeyCode::KeyW][..], false),
            ("running", &[KeyCode::KeyW, KeyCode::ShiftLeft][..], false),
            (
                "running and jumping",
                &[KeyCode::KeyW, KeyCode::ShiftLeft][..],
                true,
            ),
        ] {
            let mut bench = WalkBench::standing(&person(), 0.8, 0.0);
            let far = stood(Vec3::new(60.0, 0.0, 30.0), yaw);
            pair(bench.world_mut(), -8.0, DOOR, far, DOOR);
            bench.hold(keys);
            while bench.position().z > -7.4 {
                bench.step();
                assert!(
                    bench.elapsed() < 20.0,
                    "it is stuck at {}",
                    bench.position()
                );
            }
            if jumps {
                bench.jump();
            }
            let seen = until_through(&mut bench, 5.0);
            let near = frame(stood(Vec3::new(0.0, 0.0, -8.0), PI), DOOR);
            let far = frame(far, DOOR);
            kept(
                &format!("{what}, turned {quarter} pi"),
                &seen,
                &near,
                &far,
                yaw,
            );
            if jumps {
                assert!(seen.after.2.y > 1.0, "the jump goes on: {:?}", seen.after);
            }
            // The key still held goes on out of the front.
            bench.run(1.5);
            let on = far.to_local(bench.position());
            assert!(on.z < -2.0, "it goes on out: {on}");
            assert!((on.x - 0.8).abs() < 0.2, "straight on: {on}");
            assert_eq!(crossings(bench.world_mut()), 1, "and only once");
        }
    }
}

#[test]
fn animals_go_through_as_they_went_in() {
    for family in crate::pds::avatar::locomotion::Beast::ALL {
        let mut bench = WalkBench::standing(&beast_record(family), 0.0, 0.0);
        let far = stood(Vec3::new(60.0, 0.0, 30.0), 0.5 * PI);
        pair(bench.world_mut(), -12.0, DOOR, far, DOOR);
        bench.hold(&[KeyCode::KeyW, KeyCode::ShiftLeft]);
        let seen = until_through(&mut bench, 10.0);
        let near = frame(stood(Vec3::new(0.0, 0.0, -12.0), PI), DOOR);
        kept(
            &format!("{family:?}"),
            &seen,
            &near,
            &frame(far, DOOR),
            0.5 * PI,
        );
        bench.run(1.0);
        assert!(frame(far, DOOR).to_local(bench.position()).z < -2.0);
    }
}

const GATE: Vec3 = Vec3::new(8.0, 6.0, 0.0);

#[test]
fn a_car_at_speed_goes_through_as_it_went_in() {
    for quarter in [0.0, 0.5, 1.0] {
        let yaw = quarter * PI;
        let record = wearing(LocomotionConfig::Car(Box::default()));
        let mut bench = DriveBench::parked(&record, 0.0, 0.0);
        let far = stood(Vec3::new(100.0, 0.0, 60.0), yaw);
        pair(bench.world_mut(), -60.0, GATE, far, GATE);
        bench.hold(&[KeyCode::KeyW]);
        let seen = until_through(&mut bench, 15.0);
        let near = frame(stood(Vec3::new(0.0, 0.0, -60.0), PI), GATE);
        kept(
            &format!("car, turned {quarter} pi"),
            &seen,
            &near,
            &frame(far, GATE),
            yaw,
        );
        assert!(seen.after.2.length() > 10.0, "it was at speed");
        let bobbed = bench.position().y;
        bench.run(1.0);
        assert!(
            (bench.position().y - bobbed).abs() < 0.1,
            "it neither hops nor sinks"
        );
        assert!(frame(far, GATE).to_local(bench.position()).z < -8.0);
    }
}

#[test]
fn a_flight_goes_on_through_a_ring_in_the_air() {
    let ring = Vec3::new(16.0, 16.0, 0.0);
    let plane = wearing(LocomotionConfig::Airplane(Box::default()));
    let rotor = wearing(LocomotionConfig::Helicopter(Box::default()));
    // An airplane flies on by itself; W would put its nose down.
    let ahead: &[KeyCode] = &[KeyCode::KeyW];
    for (what, record, keys) in [("airplane", plane, &[][..]), ("helicopter", rotor, ahead)] {
        let mut bench = FlightBench::new(&record, Vec3::new(0.0, 60.0, 0.0)).aloft();
        bench.set_velocity(Vec3::new(0.0, 0.0, -18.0));
        bench.set_throttle(1.0);
        let far = stood(Vec3::new(90.0, 80.0, 10.0), 0.5 * PI);
        pair(bench.world_mut(), -30.0, ring, far, ring);
        move_near(bench.world_mut(), stood(Vec3::new(0.0, 52.0, -30.0), PI));
        bench.hold(keys);
        let seen = until_through(&mut bench, 10.0);
        let near = frame(stood(Vec3::new(0.0, 52.0, -30.0), PI), ring);
        kept(what, &seen, &near, &frame(far, ring), 0.5 * PI);
        assert!(bench.position().y > 80.0, "still in the air");
    }
}

/// Between a small and a large one the place is shared out, and one stands on
/// the far floor either way.
#[test]
fn unlike_openings_share_out_the_place() {
    let large = Vec3::new(9.0, 6.0, 0.0);
    let far = stood(Vec3::new(60.0, 0.0, 30.0), 0.0);
    let mut bench = WalkBench::standing(&person(), 0.8, 0.0);
    pair(bench.world_mut(), -6.0, DOOR, far, large);
    bench.hold(&[KeyCode::KeyW]);
    let seen = until_through(&mut bench, 8.0);
    assert!((seen.after.0.x - 62.4).abs() < 0.05, "{:?}", seen.after.0);
    assert!((seen.after.0.y - seen.before.0.y).abs() < 0.02);
}

/// Out of an opening and not back in by standing about in it - and straight
/// back through it once one turns round and has left it.
#[test]
fn nobody_is_thrown_to_and_fro() {
    let far = stood(Vec3::new(60.0, 0.0, 30.0), 0.0);
    let mut bench = WalkBench::standing(&person(), 0.0, 0.0);
    pair(bench.world_mut(), -5.0, DOOR, far, DOOR);
    bench.hold(&[KeyCode::KeyW]);
    until_through(&mut bench, 8.0);
    // Stop right there, then shuffle back and forth across the line.
    bench.hold(&[]);
    bench.run(3.0);
    assert_eq!(crossings(bench.world_mut()), 1);
    // A good way out, and back.
    bench.hold(&[KeyCode::KeyW]);
    bench.run(1.0);
    bench.hold(&[KeyCode::KeyS]);
    let back = until_through(&mut bench, 5.0);
    assert!(back.after.0.distance(Vec3::new(0.0, 0.9, -5.0)) < 0.5);
    bench.run(1.0);
    let z = bench.position().z;
    assert!(z > -4.0, "out of the near one's front: {z}");
    assert_eq!(crossings(bench.world_mut()), 2);
}

/// Backed over the line the moment one arrives - before one has left it - it
/// lets one through to its back and not to the other side.
#[test]
fn an_opening_not_yet_left_does_not_take_one_in() {
    let far = stood(Vec3::new(60.0, 0.0, 30.0), 0.0);
    let mut bench = WalkBench::standing(&person(), 0.0, 0.0);
    pair(bench.world_mut(), -5.0, DOOR, far, DOOR);
    bench.hold(&[KeyCode::KeyW]);
    until_through(&mut bench, 8.0);
    bench.hold(&[KeyCode::KeyS]);
    bench.run(0.5);
    let on = frame(far, DOOR).to_local(bench.position());
    if on.z < 0.0 {
        panic!("it never came back over the line: {on}");
    }
    assert_eq!(crossings(bench.world_mut()), 1);
}

/// What keeps an opening shut, and what is read there: the far half gone,
/// renamed, leading elsewhere, latched; its own latch; a body too large.
#[test]
fn a_shut_opening_is_a_wall_that_says_why() {
    let far = stood(Vec3::new(60.0, 0.0, 30.0), 0.0);
    type Change = fn(&mut Opening);
    type Which = fn(&Opening) -> bool;
    let far_of = |opening: &Opening| opening.half.name == "far";
    let near_of = |opening: &Opening| opening.half.name == "near";
    let cases: [(&str, Which, Change, Why); 8] = [
        (
            "renamed",
            far_of,
            |it| it.half.name = "den".into(),
            Why::NobodyThere,
        ),
        (
            "elsewhere",
            far_of,
            |it| it.half.to = "attic".into(),
            Why::LeadsElsewhere,
        ),
        ("far latch", far_of, |it| it.half.shut = true, Why::FarLatch),
        (
            "a scatter's",
            far_of,
            |it| it.arrives = false,
            Why::NobodyThere,
        ),
        (
            "own latch",
            near_of,
            |it| it.half.shut = true,
            Why::OwnLatch,
        ),
        (
            "itself",
            near_of,
            |it| it.half.to = "near".into(),
            Why::Itself,
        ),
        ("narrow", near_of, |it| it.size.x = 0.5, Why::TooWide),
        ("low", far_of, |it| it.size.y = 1.5, Why::TooTall),
    ];
    for (what, which, change, why) in cases {
        let mut bench = WalkBench::standing(&person(), 0.0, 0.0);
        pair(bench.world_mut(), -5.0, DOOR, far, DOOR);
        let world = bench.world_mut();
        for mut opening in world.query::<&mut Opening>().iter_mut(world) {
            if which(&opening) {
                change(&mut opening);
            }
        }
        bench.hold(&[KeyCode::KeyW, KeyCode::ShiftLeft]);
        bench.run(3.0);
        assert_eq!(
            gate(bench.world_mut(), "near").verdict,
            Verdict::Shut(why),
            "{what}"
        );
        assert_eq!(crossings(bench.world_mut()), 0, "{what}");
        if what != "narrow" {
            let z = bench.position().z;
            assert!((-5.0..-4.0).contains(&z), "{what}: stopped before it: {z}");
        }
    }
}

/// Opened again while somebody leans on it, it lets them in; shut on somebody
/// who stands in it, it does not squeeze them.
#[test]
fn a_latch_turned_while_one_stands_there() {
    let far = stood(Vec3::new(60.0, 0.0, 30.0), 0.0);
    let mut bench = WalkBench::standing(&person(), 0.0, 0.0);
    pair(bench.world_mut(), -5.0, DOOR, far, DOOR);
    let latch = |bench: &mut WalkBench, shut: bool| {
        let world = bench.world_mut();
        for mut opening in world.query::<&mut Opening>().iter_mut(world) {
            if opening.half.name == "far" {
                opening.half.shut = shut;
            }
        }
    };
    latch(&mut bench, true);
    bench.hold(&[KeyCode::KeyW]);
    bench.run(3.0);
    assert_eq!(crossings(bench.world_mut()), 0);
    latch(&mut bench, false);
    until_through(&mut bench, 1.0);
    // They stand in the far one now, as it is shut again.
    bench.hold(&[]);
    latch(&mut bench, true);
    let stood_at = bench.position();
    bench.run(1.0);
    assert!(
        bench.position().distance(stood_at) < 0.3,
        "pushed out of it"
    );
    bench.hold(&[KeyCode::KeyW]);
    bench.run(1.0);
    let off = bench.position().distance(stood_at);
    assert!(off > 1.0, "they can walk off: {off}");
    // And behind them it is a wall.
    bench.hold(&[KeyCode::KeyS]);
    bench.run(3.0);
    let on = frame(far, DOOR).to_local(bench.position());
    assert!(on.z < -0.2, "a wall again: {on}");
}

/// The far floor higher and lower than the near one, uneven, and a wall close
/// behind and before the far opening: on the ground, not in it, not in a wall.
#[test]
fn one_stands_on_the_far_floor_and_never_in_a_wall() {
    let half = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
    for (what, blocks, floor) in [
        (
            "a floor 2 m up",
            vec![(Vec3::new(60.0, 1.0, 30.0), half(6.0, 1.0, 6.0))],
            2.0,
        ),
        (
            "a floor 0.4 m over its opening's",
            vec![(Vec3::new(60.0, 0.2, 30.0), half(6.0, 0.2, 6.0))],
            0.0,
        ),
        (
            "a wall right behind it",
            vec![(Vec3::new(60.0, 2.0, 30.6), half(4.0, 2.0, 0.5))],
            0.0,
        ),
        (
            "a wall it stands in",
            vec![(Vec3::new(60.0, 2.0, 30.0), half(4.0, 2.0, 0.3))],
            0.0,
        ),
    ] {
        for record in [
            person(),
            beast_record(Beast::Horse),
            beast_record(Beast::Cat),
        ] {
            let mut bench = WalkBench::standing(&record, 0.0, 0.0);
            let stands = bench.position().y;
            for (at, half) in &blocks {
                bench.block(Transform::from_translation(*at), *half);
            }
            let far = stood(Vec3::new(60.0, floor, 30.0), 0.0);
            pair(bench.world_mut(), -7.0, DOOR, far, DOOR);
            bench.hold(&[KeyCode::KeyW]);
            // A cat takes its time over seven metres.
            let seen = until_through(&mut bench, 20.0);
            let ground = if what.starts_with("a floor") {
                blocks[0].1.y * 2.0
            } else {
                0.0
            };
            let over = seen.after.0.y - stands - ground;
            println!("{what}: {:?}, {over:+.3} m over its ground", seen.after.0);
            assert!(over.abs() < 0.06, "{what}: {over}");
            // Whatever it was set into would throw it out at once.
            bench.step();
            assert!(bench.velocity().length() < 12.0, "{what}: thrown");
            let collider = bench.collider().clone();
            let (at, turned) = (bench.position(), bench.rotation());
            for (block, half) in &blocks {
                let gone = collider.aabb(at + Vec3::Y * 0.1, turned, 0.0);
                let (low, high) = (gone.min + 0.05, gone.max - 0.05);
                let inside = (high.cmpgt(*block - *half) & low.cmplt(*block + *half)).all();
                assert!(!inside, "{what}: in the block at {at}");
            }
        }
    }
}

/// A ring on the grass, 4 m deep, that one steps into from the side.
#[test]
fn a_space_takes_one_in_from_any_side() {
    let ring = Vec3::new(4.0, 3.0, 4.0);
    let far = stood(Vec3::new(60.0, 0.0, 30.0), 0.5 * PI);
    let mut bench = WalkBench::standing(&person(), 0.0, 0.0);
    pair(bench.world_mut(), -8.0, ring, far, ring);
    // Its side toward the body.
    move_near(
        bench.world_mut(),
        stood(Vec3::new(0.0, 0.0, -8.0), 0.5 * PI),
    );
    bench.hold(&[KeyCode::KeyW]);
    let seen = until_through(&mut bench, 8.0);
    assert!((seen.before.2.length() - seen.after.2.length()).abs() < 0.2);
    assert!(seen.after.0.distance(Vec3::new(60.0, 0.9, 30.0)) < 2.2);
    bench.run(3.0);
    assert_eq!(crossings(bench.world_mut()), 1);
}

/// The cabin of an airlock: 5.6 m wide, 5 high, 10.4 deep.
const CABIN: Vec3 = Vec3::new(5.6, 5.0, 10.4);

/// Before the cabin "near", whose way through a rule hides, with "far" at
/// `far` hidden as well.
fn before_the_cabin(far: Transform) -> WalkBench {
    let mut bench = WalkBench::standing(&person(), 0.7, 0.0);
    pair(bench.world_mut(), -8.0, CABIN, far, CABIN);
    hide(bench.world_mut(), "near", true);
    hide(bench.world_mut(), "far", true);
    bench
}

fn hide(world: &mut World, name: &str, hidden: bool) {
    let named: Vec<Entity> = world
        .query::<(Entity, &Opening)>()
        .iter(world)
        .filter(|(_, opening)| opening.half.name == name)
        .map(|(entity, _)| entity)
        .collect();
    for entity in named {
        if hidden {
            world.entity_mut(entity).insert(ColliderDisabled);
        } else {
            world.entity_mut(entity).remove::<ColliderDisabled>();
        }
    }
}

/// **A space that turns open round somebody takes them in**, once, just as
/// they are; hidden it is nothing at all, and hidden the far one is one to
/// come out of.
#[test]
fn a_space_that_opens_round_somebody_takes_them() {
    let far = stood(Vec3::new(60.0, 0.0, 30.0), 0.3 * PI);
    for walks in [true, false] {
        let mut bench = before_the_cabin(far);
        bench.hold(&[KeyCode::KeyW]);
        while bench.position().z > -6.0 {
            bench.step();
            assert!(bench.elapsed() < 10.0, "something is in the way");
        }
        if !walks {
            bench.hold(&[]);
            bench.run(1.0);
        }
        let world = bench.world_mut();
        assert_eq!(gate(world, "near").verdict, Verdict::Hidden);
        assert!(panes(world).is_empty(), "nothing hangs in it");
        assert_eq!(crossings(world), 0);
        hide(world, "near", false);
        let seen = until_through(&mut bench, 0.2);
        let near = frame(stood(Vec3::new(0.0, 0.0, -8.0), PI), CABIN);
        kept(
            if walks {
                "in a cabin, walking"
            } else {
                "in a cabin, standing"
            },
            &seen,
            &near,
            &frame(far, CABIN),
            0.3 * PI,
        );
        // They came out of the far one: shown as well, it leaves them alone.
        hide(bench.world_mut(), "far", false);
        bench.run(1.0);
        assert_eq!(crossings(bench.world_mut()), 1);
    }
}

/// Not who came out of it or was set down in it, till they have left it; and
/// nobody while the World Editor is open, nor as it is closed.
#[test]
fn a_space_that_opens_leaves_alone_who_did_not_walk_in() {
    use crate::play::rules::EditorOpen;
    let far = stood(Vec3::new(60.0, 0.0, 30.0), 0.0);
    // Set down in it.
    let mut bench = before_the_cabin(far);
    let set = |bench: &mut WalkBench, to: Vec3| {
        let world = bench.world_mut();
        for mut at in world
            .query_filtered::<&mut Position, With<crate::state::LocalPlayer>>()
            .iter_mut(world)
        {
            at.0 = to;
        }
        world
            .resource_mut::<crate::player::BodyRelocations>()
            .bump();
    };
    bench.run(0.2);
    set(&mut bench, Vec3::new(0.0, 0.9, -8.0));
    bench.run(0.2);
    let before = crossings(bench.world_mut());
    hide(bench.world_mut(), "near", false);
    bench.run(0.5);
    assert_eq!(crossings(bench.world_mut()), before, "set down in it");
    // Out of it and in again, it takes them.
    set(&mut bench, Vec3::new(0.0, 0.9, 0.0));
    bench.run(0.2);
    bench.hold(&[KeyCode::KeyW]);
    until_through(&mut bench, 5.0);

    // The owner builds.
    let mut bench = before_the_cabin(far);
    bench.world_mut().insert_resource(EditorOpen(true));
    bench.hold(&[KeyCode::KeyW]);
    while bench.position().z > -6.0 {
        bench.step();
    }
    bench.hold(&[]);
    hide(bench.world_mut(), "near", false);
    bench.run(0.5);
    bench.world_mut().insert_resource(EditorOpen(false));
    bench.run(0.5);
    assert_eq!(
        crossings(bench.world_mut()),
        0,
        "carried off while building"
    );
}

/// Unsaved work is asked about once the space shows, and answered in it: that
/// opens it, and it takes them.
#[test]
fn unsaved_work_is_answered_in_the_space() {
    let mut bench = before_the_way_out(Some(Ok(vec![over_there("far", "near")])));
    let world = bench.world_mut();
    for mut near in world.query::<&mut Opening>().iter_mut(world) {
        near.size = CABIN;
    }
    move_near(world, stood(Vec3::new(0.0, 0.0, -8.0), PI));
    hide(world, "near", true);
    world.insert_resource(UnsavedWork {
        state: Unsaved::Asks,
        without: None,
    });
    bench.hold(&[KeyCode::KeyW]);
    while bench.position().z > -6.0 {
        bench.step();
        assert!(bench.elapsed() < 10.0);
    }
    bench.hold(&[]);
    hide(bench.world_mut(), "near", false);
    bench.run(0.5);
    let world = bench.world_mut();
    assert_eq!(gate(world, "near").verdict, Verdict::Shut(Why::Unsaved));
    assert_eq!(panes(world), [true], "nobody is squeezed");
    assert_eq!(stage(world), None);
    world.resource_mut::<UnsavedWork>().without = Some(THERE.into());
    bench.run(0.1);
    assert_eq!(stage(bench.world_mut()), Some(Stage::AtTheLine));
    // And turned back at the last moment, they stand where they stood.
    let stood_at = bench.position();
    bench.world_mut().resource_mut::<Passage>().stage = Stage::TurnedBack;
    bench.world_mut().resource_mut::<UnsavedWork>().without = None;
    bench.run(0.5);
    let world = bench.world_mut();
    assert_eq!(stage(world), None);
    assert!(bench.position().distance(stood_at) < 0.1);
}

/// A one-way entrance within the region: onto its spot, still going.
#[test]
fn a_one_way_entrance_keeps_one_going() {
    let mut bench = WalkBench::standing(&person(), 0.0, 0.0);
    install(bench.world_mut());
    let at = stood(Vec3::new(0.0, 0.0, -5.0), PI);
    let entity = bench.world_mut().spawn(opening("", "", DOOR, at, 0)).id();
    bench
        .world_mut()
        .get_mut::<Opening>(entity)
        .expect("it stands")
        .target_pos = Vec3::new(40.0, 0.9, 40.0);
    bench.hold(&[KeyCode::KeyW]);
    let seen = until_through(&mut bench, 5.0);
    assert!(seen.after.0.distance(Vec3::new(40.0, 0.9, 40.0)) < 0.05);
    assert!(seen.after.2.distance(seen.before.2) < 0.2);
}

/// **On the screen**: at 60, 144 and 40 frames a second the drawn body goes on
/// at its own pace through the crossing - no frame in which it stands, and
/// none in which it is drawn on its way across the region.
#[test]
fn the_drawn_body_never_stands_and_never_slides_across() {
    for fps in [60.0, 144.0, 40.0] {
        let at = Transform::from_xyz(0.0, 0.95, 0.0);
        let keys = [KeyCode::KeyW, KeyCode::ShiftLeft];
        let (mut app, body) = frame_rate_app(&person(), at, None, &keys, fps);
        let far = stood(Vec3::new(60.0, 0.0, 30.0), 0.5 * PI);
        pair(app.world_mut(), -12.0, DOOR, far, DOOR);
        let far = frame(far, DOOR);
        let mut drawn: Vec<Vec3> = Vec::new();
        for _ in 0..(5.0 * fps) as usize {
            app.update();
            drawn.push(
                app.world()
                    .get::<Transform>(body)
                    .expect("a body")
                    .translation,
            );
        }
        assert_eq!(crossings(app.world()), 1, "{fps}");
        let over = drawn
            .windows(2)
            .position(|pair| pair[0].distance(pair[1]) > 10.0)
            .expect("it is drawn over there");
        let steps: Vec<f32> = drawn
            .windows(2)
            .map(|pair| pair[0].distance(pair[1]))
            .collect();
        let pace = steps[over - 8..over - 1].iter().sum::<f32>() / 7.0;
        // Where the last frame before stood in the near opening, against where
        // the first one after stands in the far one.
        let near = frame(stood(Vec3::new(0.0, 0.0, -12.0), PI), DOOR);
        let jump = -far.to_local(drawn[over + 1]).z - near.to_local(drawn[over]).z;
        println!(
            "{fps} fps: {pace:.4} m a frame before, {jump:.4} m over the seam, {:.4} m after",
            steps[over + 1]
        );
        assert!(
            (jump - pace).abs() < pace * 0.35,
            "{fps}: {jump} against {pace}"
        );
        for step in &steps[over + 1..over + 8] {
            assert!(
                (step - pace).abs() < pace * 0.35,
                "{fps}: {step} against {pace}"
            );
        }
    }
}

// ---------------------------------------------------------------------
// Into another region
// ---------------------------------------------------------------------

const THERE: &str = "did:plc:there";

/// What this region was told of the halves there, if it was.
type Told = Option<Result<Vec<PlacedHalf>, Why>>;

/// The half `name` of the region there, as this one is told of it.
fn over_there(name: &str, to: &str) -> PlacedHalf {
    PlacedHalf {
        half: Half {
            name: name.into(),
            to: to.into(),
            ..default()
        },
        target_did: HERE.into(),
        placement: 0,
        path: Vec::new(),
        at: [0.0; 3],
        size: DOOR.to_array(),
    }
}

/// A person before the half "near", 5 m off, that leads to "far" over there.
fn before_the_way_out(told: Told) -> WalkBench {
    let mut bench = WalkBench::standing(&person(), 0.6, 0.0);
    let world = bench.world_mut();
    install(world);
    world.spawn(opening(
        "near",
        "far",
        DOOR,
        stood(Vec3::new(0.0, 0.0, -5.0), PI),
        0,
    ));
    for mut near in world.query::<&mut Opening>().iter_mut(world) {
        near.target_did = THERE.into();
    }
    if let Some(told) = told {
        world.insert_resource(NextRegion::told(THERE, told));
    }
    bench
}

fn stage(world: &World) -> Option<Stage> {
    world.get_resource::<Passage>().map(|passage| passage.stage)
}

/// The game's hold on a body on its way.
fn held(bench: &mut WalkBench, steps: usize) {
    for _ in 0..steps {
        let world = bench.world_mut();
        for mut velocity in world.query::<&mut LinearVelocity>().iter_mut(world) {
            velocity.0 = Vec3::ZERO;
        }
        bench.step();
    }
}

/// Nobody goes in but where the far half leads back, and unsaved work keeps it
/// shut until somebody has said what becomes of it.
#[test]
fn the_way_out_is_open_on_a_yes_and_on_nothing_unsaved() {
    let yes = || Some(Ok(vec![over_there("far", "near")]));
    let cases: [(&str, Told, Unsaved, Verdict); 7] = [
        ("yes", yes(), Unsaved::Nothing, Verdict::Open),
        ("not asked yet", None, Unsaved::Nothing, Verdict::Asking),
        (
            "nobody there",
            Some(Ok(Vec::new())),
            Unsaved::Nothing,
            Verdict::Shut(Why::NobodyThere),
        ),
        (
            "no yes",
            Some(Ok(vec![over_there("far", "roof")])),
            Unsaved::Nothing,
            Verdict::Shut(Why::LeadsElsewhere),
        ),
        (
            "out of reach",
            Some(Err(Why::OutOfReach)),
            Unsaved::Nothing,
            Verdict::Shut(Why::OutOfReach),
        ),
        ("unsaved", yes(), Unsaved::Asks, Verdict::Shut(Why::Unsaved)),
        ("saving", yes(), Unsaved::Saving, Verdict::Shut(Why::Saving)),
    ];
    for (what, told, state, verdict) in cases {
        let mut bench = before_the_way_out(told);
        bench.world_mut().insert_resource(UnsavedWork {
            state,
            without: None,
        });
        bench.hold(&[KeyCode::KeyW]);
        bench.run(5.0);
        let world = bench.world_mut();
        assert_eq!(gate(world, "near").verdict, verdict, "{what}");
        let out = (verdict == Verdict::Open).then_some(Stage::AtTheLine);
        assert_eq!(stage(world), out, "{what}");
    }
    let mut bench = before_the_way_out(yes());
    bench.world_mut().insert_resource(UnsavedWork {
        state: Unsaved::Asks,
        without: Some(THERE.into()),
    });
    bench.run(0.1);
    assert_eq!(gate(bench.world_mut(), "near").verdict, Verdict::Open);
}

/// Out of one region and into the next: as fast, in the same place across the
/// opening, facing as they went in, standing on the ground there.
#[test]
fn one_comes_out_over_there_as_one_went_in_here() {
    // The last one's far half is hidden by a rule over there: its record says
    // yes, and one comes out of it all the same.
    for (quarter, hidden) in [(0.0, false), (0.5, false), (1.0, false), (0.5, true)] {
        let yaw = quarter * PI;
        let mut bench = before_the_way_out(Some(Ok(vec![over_there("far", "near")])));
        bench.hold(&[KeyCode::KeyW, KeyCode::ShiftLeft]);
        while stage(bench.world_mut()).is_none() {
            bench.step();
            assert!(bench.elapsed() < 10.0);
        }
        bench.hold(&[]);
        let went = bench.world_mut().resource::<Passage>().going;
        assert!(went.velocity.length() > 3.0, "{went:?}");
        // The journey: held, then another region stands, and is landed in.
        let world = bench.world_mut();
        world.resource_mut::<Passage>().stage = Stage::OnTheWay;
        world.insert_resource(TravelingTo {
            target_did: THERE.into(),
            target_pos: Some(Vec3::ZERO),
            target_label: None,
            phase: TravelPhase::Fetching,
        });
        held(&mut bench, 20);
        let far = stood(Vec3::new(60.0, 0.0, 30.0), yaw);
        let world = bench.world_mut();
        let gone: Vec<Entity> = world
            .query_filtered::<Entity, With<Opening>>()
            .iter(world)
            .collect();
        for entity in gone {
            world.despawn(entity);
        }
        world.insert_resource(CurrentRoomDid(THERE.into()));
        world.resource_mut::<TravelingTo>().phase = TravelPhase::Building;
        let stands = world.spawn(opening("far", "near", DOOR, far, 3)).id();
        if hidden {
            world.entity_mut(stands).insert(ColliderDisabled);
        }
        held(&mut bench, 5);
        assert_eq!(
            stage(bench.world_mut()),
            Some(Stage::OnTheWay),
            "not built yet"
        );
        for _ in 0..12 {
            let world = bench.world_mut();
            if let Some(mut passage) = world.get_resource_mut::<Passage>() {
                assert!(passage.lands(THERE));
            }
            held(&mut bench, 1);
        }
        let world = bench.world_mut();
        assert!(!world.contains_resource::<TravelingTo>(), "landed");
        assert!(!world.contains_resource::<Passage>());
        assert_eq!(world.resource::<CameOut>().0, Some((3, Vec::new())));
        let gives = world
            .query::<&crate::player::HeldMomentum>()
            .iter(world)
            .next()
            .copied()
            .expect("its speed is kept for it");
        let turn = Quat::from_rotation_y(yaw);
        assert!(
            gives.linear.distance(turn * went.velocity) < 1e-3,
            "{gives:?}"
        );
        let on = frame(far, DOOR).to_local(bench.position());
        println!(
            "into the next region, turned {quarter} pi: across {:+.3} -> {:+.3} m, {:.3} -> {:.3} m/s, over the floor {:.3} -> {:.3} m",
            went.point.x,
            on.x,
            went.velocity.length(),
            gives.linear.length(),
            went.point.y,
            on.y,
        );
        assert!((on.x - went.point.x).abs() < 0.01, "across: {on}");
        assert!(on.z.abs() < 0.2 && (on.y - 0.9).abs() < 0.02, "{on}");
        let faces = bench.rotation() * Vec3::NEG_Z;
        assert!(faces.distance(turn * went.rotation * Vec3::NEG_Z) < 1e-3);

        if hidden {
            assert_eq!(gate(bench.world_mut(), "far").verdict, Verdict::Hidden);
            assert!(panes(bench.world_mut()).is_empty());
            continue;
        }
        // The way back has not been asked about yet, so a pane hangs in it:
        // not round who comes out of it, and a wall once they are gone.
        assert_eq!(gate(bench.world_mut(), "far").verdict, Verdict::Asking);
        assert_eq!(panes(bench.world_mut()), [true], "one can walk out of it");
        let away = frame(far, DOOR).to_world(Vec3::new(0.0, 0.9, -3.0));
        let world = bench.world_mut();
        for mut at in world
            .query_filtered::<&mut Position, With<crate::state::LocalPlayer>>()
            .iter_mut(world)
        {
            at.0 = away;
        }
        held(&mut bench, 3);
        assert_eq!(panes(bench.world_mut()), [false]);
    }
}

/// Every pane that hangs, and whether one can walk through it.
fn panes(world: &mut World) -> Vec<bool> {
    world
        .query_filtered::<Has<Sensor>, With<door::Pane>>()
        .iter(world)
        .collect()
}

/// A body that a game's rule sets down on the far side of an opening went
/// through nothing.
#[test]
fn a_body_set_down_beyond_an_opening_did_not_go_through_it() {
    for (set_down, through) in [(true, 0), (false, 1)] {
        let mut bench = WalkBench::standing(&person(), 0.0, 0.0);
        let far = stood(Vec3::new(60.0, 0.0, 30.0), 0.0);
        pair(bench.world_mut(), -1.0, DOOR, far, DOOR);
        bench
            .world_mut()
            .init_resource::<Messages<crate::player::FacingSet>>();
        bench.run(0.2);
        let world = bench.world_mut();
        for mut at in world
            .query_filtered::<&mut Position, With<crate::state::LocalPlayer>>()
            .iter_mut(world)
        {
            at.0.z = -1.4;
        }
        if set_down {
            world.write_message(crate::player::FacingSet(Quat::IDENTITY, None));
        }
        bench.run(0.1);
        assert_eq!(crossings(bench.world_mut()), through);
    }
}

/// A journey that comes to nothing gives the body back a step before the
/// opening, at rest, and the opening stays one to go in at.
#[test]
fn a_journey_that_comes_to_nothing_gives_one_back() {
    for turned_back in [true, false] {
        let mut bench = before_the_way_out(Some(Ok(vec![over_there("far", "near")])));
        bench.hold(&[KeyCode::KeyW]);
        while stage(bench.world_mut()).is_none() {
            bench.step();
            assert!(bench.elapsed() < 10.0);
        }
        bench.hold(&[]);
        // Refused at the line; or on the way, and the journey ended.
        bench.world_mut().resource_mut::<Passage>().stage = if turned_back {
            Stage::TurnedBack
        } else {
            Stage::OnTheWay
        };
        held(&mut bench, 4);
        let (at, world) = (bench.position(), bench.world_mut());
        assert!(!world.contains_resource::<Passage>());
        assert!((-4.5..-3.5).contains(&at.z), "before it: {at}");
        assert!(
            (at.x - 0.6).abs() < 0.1 && (at.y - 0.9).abs() < 0.05,
            "{at}"
        );
        assert_eq!(world.resource::<CurrentRoomDid>().0, HERE);
        bench.hold(&[KeyCode::KeyW]);
        bench.run(2.0);
        assert_eq!(stage(bench.world_mut()), Some(Stage::AtTheLine), "in again");
    }
}
