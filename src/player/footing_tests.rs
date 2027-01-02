//! #2036: what a body on foot walks up, and that the flat is as it was -
//! through the walking systems the game runs, over avian.

use bevy::prelude::*;

use super::footing::{Footing, step_up};
use super::sim::{BENCH_HZ, WalkBench};
use crate::pds::LocomotionConfig;
use crate::pds::avatar::AvatarRecord;
use crate::pds::avatar::locomotion::Beast;
use crate::pds::avatar::locomotion::{default_winged, fitted_record};
use crate::state::{TravelPhase, TravelingTo};
use crate::vehicles::beast_record;
use symbios_avatar::WingedFamily;

pub(super) fn person() -> AvatarRecord {
    let mut record = crate::vehicles::avatar_for_did("did:plc:footing-bench");
    record.locomotion = LocomotionConfig::Humanoid(Box::default());
    record
}

/// Every kind of body that walks: the default person, the three default
/// beasts, and a winged body of each family.
fn walkers() -> Vec<(String, AvatarRecord)> {
    let mut all = vec![("person".to_owned(), person())];
    all.extend(
        crate::pds::avatar::locomotion::Beast::ALL
            .map(|family| (format!("{family:?}"), beast_record(family))),
    );
    all.extend(
        [WingedFamily::Bird, WingedFamily::Bat, WingedFamily::Glider]
            .map(|family| (format!("{family:?}"), fitted_record(default_winged(family)))),
    );
    all
}

/// The keys of [`flat_walk`], and for how many fixed steps: a walk, a stop,
/// a run, a turn at the run, a reversal, a diagonal and a stop.
const SCRIPT: [(&[KeyCode], usize); 8] = [
    (&[KeyCode::KeyW], 96),
    (&[], 32),
    (&[KeyCode::KeyW, KeyCode::ShiftLeft], 96),
    (&[KeyCode::KeyD, KeyCode::ShiftLeft], 48),
    (&[KeyCode::KeyA, KeyCode::ShiftLeft], 64),
    (&[KeyCode::KeyS, KeyCode::KeyA], 64),
    (&[KeyCode::KeyW], 32),
    (&[], 48),
];

/// `record` through [`SCRIPT`] on the bench's level floor, jumping once in the
/// run: where it is and how fast it moves after every step.
fn flat_walk(record: &AvatarRecord, before: bool) -> Vec<(Vec3, Vec3)> {
    let mut bench = WalkBench::standing(record, 0.0, 0.0);
    if before {
        as_before(&mut bench);
    }
    let mut out = Vec::new();
    for (stage, (keys, steps)) in SCRIPT.into_iter().enumerate() {
        bench.hold(keys);
        for step in 0..steps {
            if stage == 2 && step == 40 {
                bench
                    .world_mut()
                    .resource_mut::<super::humanoid::JumpQueued>()
                    .0 = true;
            }
            bench.step();
            out.push((bench.position(), bench.velocity()));
        }
    }
    out
}

/// Without what the body remembers of the ground, the walk is the one there
/// was before slopes and steps.
fn as_before(bench: &mut WalkBench) {
    let body = bench.body();
    bench.world_mut().entity_mut(body).remove::<Footing>();
}

/// **The feel of the flat (#1323, #1810) is untouched**: every position and
/// every velocity of a walk, a run, a jump, turns and stops on level ground,
/// to the last bit, for every kind of body that walks.
#[test]
fn the_flat_is_as_it_was() {
    let bits = |(at, v): &(Vec3, Vec3)| {
        (
            at.to_array().map(f32::to_bits),
            v.to_array().map(f32::to_bits),
        )
    };
    for (name, record) in walkers() {
        let now = flat_walk(&record, false);
        let before = flat_walk(&record, true);
        for (step, (now, before)) in now.iter().zip(&before).enumerate() {
            assert_eq!(
                bits(now),
                bits(before),
                "{name}, step {step}: {now:?} was {before:?}"
            );
        }
    }
}

/// Where the default person was on that walk with the code as it stood before
/// #2036, written down then: at these steps, to the millimetre.
const PERSON_BEFORE: [(usize, [f32; 3]); 8] = [
    (31, [0.0000, 0.9000, -0.4698]),
    (95, [0.0000, 0.9000, -1.9075]),
    (159, [0.0000, 0.9000, -2.4724]),
    (207, [0.0000, 2.2948, -5.3891]),
    (271, [2.3725, 0.9000, -7.0361]),
    (335, [1.4825, 0.9000, -7.0361]),
    (399, [0.3436, 0.9000, -6.0652]),
    (479, [0.2761, 0.9000, -6.6577]),
];

#[test]
fn a_person_covers_the_ground_they_covered() {
    let now = flat_walk(&person(), false);
    for (step, before) in PERSON_BEFORE {
        let at = now[step].0;
        assert!(
            at.distance(Vec3::from_array(before)) < 1e-3,
            "step {step}: at {at}, was at {before:?}"
        );
    }
}

/// A bench whose floor under the walk is a slope of `deg`, rising toward -Z
/// from a metre and a half ahead of the body.
fn hill(record: &AvatarRecord, deg: f32) -> WalkBench {
    let mut bench = WalkBench::standing(record, 0.0, 0.0);
    let tilt = Quat::from_rotation_x(deg.to_radians());
    // The slope's top face passes through (y 0, z -1.5) and runs up 40 m.
    let (along, out) = (tilt * Vec3::NEG_Z, tilt * Vec3::Y);
    let half = Vec3::new(10.0, 1.0, 20.0);
    let at = Vec3::new(0.0, 0.0, -1.5) + along * half.z - out * half.y;
    bench.block(Transform::from_translation(at).with_rotation(tilt), half);
    bench.step();
    bench
}

/// A flight of `count` solid steps `rise` by `run`, across the way toward -Z,
/// the first riser a metre and a half ahead.
fn stairs(bench: &mut WalkBench, rise: f32, run: f32, count: usize) {
    for i in 0..count {
        let top = rise * (i + 1) as f32;
        let front = -1.5 - run * i as f32;
        // Each step runs on under the ones over it, as solid steps do.
        let back = -1.5 - run * count as f32 - 4.0;
        bench.block(
            Transform::from_xyz(0.0, top * 0.5, (front + back) * 0.5),
            Vec3::new(4.0, top * 0.5, (front - back) * 0.5),
        );
    }
    bench.step();
}

const WALK: &[KeyCode] = &[KeyCode::KeyW];
const RUN: &[KeyCode] = &[KeyCode::KeyW, KeyCode::ShiftLeft];

/// How a walk went, step by step.
#[derive(Debug, Default)]
struct Trace {
    at: Vec<Vec3>,
    v: Vec<Vec3>,
}

impl Trace {
    fn take(bench: &mut WalkBench, keys: &[KeyCode], secs: f64) -> Self {
        let mut trace = Self::default();
        for _ in 0..(secs * BENCH_HZ) as usize {
            trace.add(bench, keys);
        }
        trace
    }

    fn add(&mut self, bench: &mut WalkBench, keys: &[KeyCode]) {
        bench.hold(keys);
        bench.step();
        self.at.push(bench.position());
        self.v.push(bench.velocity());
    }

    fn climbed(&self) -> f32 {
        self.at[self.at.len() - 1].y - self.at[0].y
    }
    fn went(&self) -> f32 {
        self.at[0].z - self.at[self.at.len() - 1].z
    }
    /// The fastest rise and the fastest sinking (m/s).
    fn vertical(&self) -> (f32, f32) {
        self.v
            .iter()
            .fold((0.0, 0.0), |(up, down), v| (v.y.max(up), v.y.min(down)))
    }
    /// The most its height changes from one fixed step to the next (m).
    fn jolt(&self) -> f32 {
        self.at
            .windows(2)
            .map(|w| (w[1].y - w[0].y).abs())
            .fold(0.0, f32::max)
    }
}

/// Faster up or down than this and the avatar engine draws a leap or a fall
/// (2 m/s): no body may come near it by walking.
const DRAWN_WALKING: f32 = 1.8;

/// The bodies a person's rules are held to as well: all but the two smallest
/// winged ones, whose own pace on foot is a hand's breadth a second.
fn on_their_feet() -> Vec<(String, AvatarRecord)> {
    walkers()
        .into_iter()
        .filter(|(name, _)| name != "Bat" && name != "Glider")
        .collect()
}

/// #2036: people walk up a hill, slower the steeper it is, without leaping up
/// it or falling down it; what is steeper than 42 degrees is a wall.
#[test]
fn a_hill_is_walked_up_and_down_and_a_cliff_is_not() {
    for (name, record) in on_their_feet() {
        for keys in [WALK, RUN] {
            let mut last = f32::INFINITY;
            for deg in [12.0f32, 25.0, 32.0, 40.0] {
                let mut bench = hill(&record, deg);
                Trace::take(&mut bench, keys, 2.0);
                // A corgi is at its foot by then, and no more.
                for _ in 0..12 {
                    if bench.position().z > -2.5 {
                        Trace::take(&mut bench, keys, 0.25);
                    }
                }
                let up = Trace::take(&mut bench, keys, 1.5);
                assert!(
                    (up.climbed() / up.went() - deg.to_radians().tan()).abs() < 0.05,
                    "{name} on {deg} deg: rose {} over {}",
                    up.climbed(),
                    up.went()
                );
                assert!(up.went() > 0.3, "{name} on {deg} deg: went {}", up.went());
                assert!(up.went() < last, "{name}: no slower on {deg} deg");
                last = up.went();
                let turned: &[KeyCode] = if keys == RUN {
                    &[KeyCode::KeyS, KeyCode::ShiftLeft]
                } else {
                    &[KeyCode::KeyS]
                };
                let down = Trace::take(&mut bench, turned, 1.5);
                assert!(down.climbed() < -0.15, "{name} on {deg} deg: {down:?}");
                for trace in [up, down] {
                    let (rise, sink) = trace.vertical();
                    assert!(
                        rise < DRAWN_WALKING && sink > -DRAWN_WALKING,
                        "{name} on {deg} deg: {rise} up, {sink} down"
                    );
                }
            }
            // A horse at a run has the way on it to come some way up a wall.
            let cliff = if name == "Horse" { 55.0 } else { 46.0 };
            let mut bench = hill(&record, cliff);
            let up = Trace::take(&mut bench, keys, 3.0);
            assert!(
                up.climbed() < 0.1,
                "{name} walked up a cliff: {}",
                up.climbed()
            );
        }
    }
}

/// Standing still on a hill is standing still - with the keys let go, and with
/// the walk stood down while its owner types or a journey is on its way.
#[test]
fn nobody_slides_down_a_hill_they_stand_on() {
    for (name, record) in walkers() {
        for deg in [10.0, 25.0, 33.0, 40.0] {
            let mut bench = hill(&record, deg);
            Trace::take(&mut bench, RUN, 2.0);
            Trace::take(&mut bench, &[], 1.0);
            let stood = Trace::take(&mut bench, &[], 5.0);
            bench.world_mut().insert_resource(TravelingTo {
                target_did: "did:plc:elsewhere".into(),
                target_pos: None,
                target_label: None,
                phase: TravelPhase::Fetching,
            });
            let typing = Trace::take(&mut bench, WALK, 5.0);
            for (what, trace) in [("standing", stood), ("typing", typing)] {
                let slid = (trace.at[trace.at.len() - 1] - trace.at[0]).length();
                assert!(slid < 0.005, "{name} on {deg} deg, {what}: slid {slid} m");
            }
        }
    }
}

/// Walking across a hill is walking across it, not down it.
#[test]
fn a_path_across_a_hill_stays_at_its_height() {
    let mut bench = hill(&person(), 35.0);
    Trace::take(&mut bench, WALK, 3.0);
    Trace::take(&mut bench, &[KeyCode::KeyD], 0.5);
    let across = Trace::take(&mut bench, &[KeyCode::KeyD], 3.0);
    let along = across.at[across.at.len() - 1].x - across.at[0].x;
    assert!(along > 3.5, "went {along} m along the hill");
    assert!(
        across.climbed().abs() < 0.1,
        "and {} up it",
        across.climbed()
    );
}

/// #2036: a step up to 0.4 m, or a small body's share of its height, is walked
/// up - moving no faster than the eye follows - and a higher one is a wall.
#[test]
fn a_step_is_walked_up_and_a_ledge_is_not() {
    for (name, record) in on_their_feet() {
        let LocomotionConfig::Humanoid(params) = &record.locomotion else {
            panic!("a walker");
        };
        let most = step_up(params);
        for keys in [WALK, RUN] {
            for rise in [0.05, 0.12, most * 0.7, most] {
                let mut bench = WalkBench::standing(&record, 0.0, 0.0);
                stairs(&mut bench, rise, 30.0, 1);
                let up = Trace::take(&mut bench, keys, 3.0);
                assert!(
                    (up.climbed() - rise).abs() < 0.02,
                    "{name}, a step of {rise} m: climbed {}",
                    up.climbed()
                );
                let (rising, sinking) = up.vertical();
                assert!(
                    rising < DRAWN_WALKING && sinking > -DRAWN_WALKING,
                    "{name}, a step of {rise} m: {rising} up, {sinking} down"
                );
                assert!(
                    up.jolt() < 0.03,
                    "{name}, {rise} m: a jolt of {}",
                    up.jolt()
                );
            }
            let mut bench = WalkBench::standing(&record, 0.0, 0.0);
            stairs(&mut bench, most + 0.08, 30.0, 1);
            let up = Trace::take(&mut bench, keys, 3.0);
            assert!(up.climbed() < 0.02, "{name}: up a ledge, {}", up.climbed());
        }
    }
}

/// A ledge too narrow to stand on and the riser behind it are one step, and
/// are walked up where the two together are no higher than one may be: a kerb
/// before a boardwalk (#2174).
#[test]
fn a_kerb_before_a_step_is_walked_up_with_it() {
    for (name, record) in on_their_feet() {
        let LocomotionConfig::Humanoid(params) = &record.locomotion else {
            panic!("a walker");
        };
        let most = step_up(params);
        for keys in [WALK, RUN] {
            for (kerb, deep, top) in [
                (0.30, 0.15, 1.0),
                (0.28, 0.10, 0.8),
                (0.60, 0.05, 1.0),
                (0.50, 0.22, 0.9),
                (0.30, 0.10, 1.5),
            ] {
                let mut bench = WalkBench::standing(&record, 0.0, 0.0);
                stairs(&mut bench, most * top, 30.0, 1);
                bench.block(
                    Transform::from_xyz(0.0, most * kerb * 0.5, -1.5),
                    Vec3::new(4.0, most * kerb * 0.5, deep),
                );
                let up = Trace::take(&mut bench, keys, 3.0).climbed();
                let what = format!("{name}, a kerb of {kerb} by {deep} m before {top}: {up}");
                if top > 1.0 {
                    assert!(up < most * kerb + 0.02, "up a ledge, {what}");
                } else {
                    assert!((up - most * top).abs() < 0.02, "{what}");
                }
            }
        }
    }
}

/// A person keeps their pace over a step they walk at: it is a step, not a
/// stop.
#[test]
fn a_step_hardly_holds_a_person_up() {
    let mut level = WalkBench::standing(&person(), 0.0, 0.0);
    let flat = Trace::take(&mut level, WALK, 3.0).went();
    for rise in [0.1, 0.18, 0.3, 0.4] {
        let mut bench = WalkBench::standing(&person(), 0.0, 0.0);
        stairs(&mut bench, rise, 30.0, 1);
        let went = Trace::take(&mut bench, WALK, 3.0).went();
        assert!(went > flat - 0.35, "{rise} m: {went} m of {flat}");
    }
}

/// Up a flight of steps and down it again, walking and running, and coming
/// down is walking down, not falling.
#[test]
fn a_flight_of_steps_is_walked_up_and_down() {
    let mut wrong = Vec::new();
    for (name, record) in [
        ("person", person()),
        ("dog", beast_record(Beast::Dog)),
        ("horse", beast_record(Beast::Horse)),
    ] {
        let LocomotionConfig::Humanoid(params) = &record.locomotion else {
            panic!("a walker");
        };
        for keys in [WALK, RUN] {
            for (rise, run) in [(0.17f32, 0.29), (0.25, 0.3), (0.4, 0.5)] {
                // No higher than it steps: the highest is a ledge to a dog.
                let rise = rise.min(step_up(params));
                let count = 8;
                let mut bench = WalkBench::standing(&record, 0.0, 0.0);
                stairs(&mut bench, rise, run, count);
                let mut up = Trace::default();
                while up.at.len() < 640 && bench.position().z > -1.5 - run * count as f32 - 0.5 {
                    up.add(&mut bench, keys);
                }
                let top = rise * count as f32;
                assert!(
                    (up.climbed() - top).abs() < 0.05,
                    "{name}, {rise} x {run}: climbed {} of {top}",
                    up.climbed()
                );
                let turned: &[KeyCode] = if keys == RUN {
                    &[KeyCode::KeyS, KeyCode::ShiftLeft]
                } else {
                    &[KeyCode::KeyS]
                };
                let mut down = Trace::take(&mut bench, turned, 0.5);
                while down.at.len() < 640 && down.climbed() > 0.03 - top {
                    down.add(&mut bench, turned);
                }
                if (down.climbed() + top).abs() >= 0.05 {
                    wrong.push(format!(
                        "{name}, {rise} x {run}: came down {} of {top}",
                        down.climbed()
                    ));
                }
                for (way, trace) in [("up", up), ("down", down)] {
                    let (rising, sinking) = trace.vertical();
                    if rising >= DRAWN_WALKING || sinking <= -DRAWN_WALKING {
                        let first = trace.v.iter().position(|v| v.y.abs() >= DRAWN_WALKING);
                        let at = first.unwrap_or(0);
                        wrong.push(format!(
                            "{name}, {rise} x {run}, {way}: {rising} up, {sinking} down, first at \
                             {} going {}",
                            trace.at[at], trace.v[at]
                        ));
                    }
                }
            }
        }
    }
    assert!(
        wrong.is_empty(),
        "not walked as steps:\n{}",
        wrong.join("\n")
    );
}

/// A flight of `count` steps between two tall walls 2 m apart, a landing behind
/// it, turned by `turn` about its mouth 1.5 m ahead of the body.
fn stair_between_walls(bench: &mut WalkBench, rise: f32, run: f32, count: usize, turn: f32) {
    let turned = Transform::from_xyz(0.0, 0.0, -1.5).with_rotation(Quat::from_rotation_y(turn));
    let (long, top) = (run * count as f32 + 8.0, rise * count as f32);
    for i in 0..count {
        let high = rise * (i + 1) as f32 * 0.5;
        let front = run * i as f32;
        bench.block(
            turned * Transform::from_xyz(0.0, high, -(front + long) * 0.5),
            Vec3::new(1.2, high, (long - front) * 0.5),
        );
    }
    let high = (top + 3.0) * 0.5;
    for side in [-1.1, 1.1] {
        bench.block(
            turned * Transform::from_xyz(side, high, -long * 0.5),
            Vec3::new(0.1, high, long * 0.5),
        );
    }
    bench.step();
}

/// A stair is climbed at a slant too, along the wall beside it: a body that
/// leans on the cheek goes on up.
#[test]
fn a_stair_is_climbed_along_its_side_wall() {
    let mut stuck = Vec::new();
    for (name, record) in [("person", person()), ("dog", beast_record(Beast::Dog))] {
        for (keys, pace) in [(WALK, "walking"), (RUN, "running")] {
            for deg in [-45.0f32, -30.0, -15.0, 15.0, 30.0, 45.0] {
                for (rise, run) in [(0.17, 0.29), (0.3, 0.4)] {
                    let mut bench = WalkBench::standing(&record, 0.0, 0.0);
                    stair_between_walls(&mut bench, rise, run, 8, deg.to_radians());
                    let top = rise * 8.0;
                    let mut up = Trace::take(&mut bench, keys, 0.5);
                    while up.at.len() < 1000 && up.climbed() < top - 0.03 {
                        up.add(&mut bench, keys);
                    }
                    let (rising, _) = up.vertical();
                    if up.climbed() < top - 0.03 || rising >= DRAWN_WALKING {
                        stuck.push(format!(
                            "{name} {pace}, {rise} x {run} at {deg} deg: {} of {top} up, at {}, \
                             rising {rising}",
                            up.climbed(),
                            bench.position()
                        ));
                    }
                }
            }
        }
    }
    assert!(stuck.is_empty(), "not climbed:\n{}", stuck.join("\n"));
}

/// And a plain wall at a slant lifts nobody.
#[test]
fn a_wall_at_a_slant_is_no_step() {
    for (name, record) in [("person", person()), ("dog", beast_record(Beast::Dog))] {
        for keys in [WALK, RUN] {
            for deg in [15.0f32, 45.0, 75.0] {
                let mut bench = WalkBench::standing(&record, 0.0, 0.0);
                bench.block(
                    Transform::from_xyz(0.0, 1.5, -2.0)
                        .with_rotation(Quat::from_rotation_y(deg.to_radians())),
                    Vec3::new(20.0, 1.5, 0.1),
                );
                bench.step();
                let along = Trace::take(&mut bench, keys, 4.0);
                let start = along.at[0].y;
                let most = along.at.iter().map(|at| at.y - start).fold(0.0, f32::max);
                assert!(most < 0.02, "{name} at {deg} deg: rose {most}");
            }
        }
    }
}

/// A wall 80 m long and 3 m high whose face is 0.8 m from the body, turned from
/// square to its way by `deg`.
fn wall(bench: &mut WalkBench, deg: f32) {
    let turned = Quat::from_rotation_y(deg.to_radians());
    bench.block(
        Transform::from_translation(turned * Vec3::new(0.0, 1.5, -0.9)).with_rotation(turned),
        Vec3::new(40.0, 1.5, 0.1),
    );
    bench.step();
}

/// How fast a body goes that holds `keys` for five seconds, over the last of
/// them (level, m/s). By then the slowest here has reached a wall it all but
/// walks beside.
fn pace_after(bench: &mut WalkBench, keys: &[KeyCode]) -> f32 {
    Trace::take(bench, keys, 4.0);
    let last = Trace::take(bench, keys, 1.0);
    let way = last.at[last.at.len() - 1] - last.at[0];
    way.with_y(0.0).length() * BENCH_HZ as f32 / (last.at.len() - 1) as f32
}

/// Whoever walks into a wall at a slant goes along it, nearly as fast as their
/// way has it (#2098): friction held a person to it at 0.02 m/s. What the
/// ground's own friction takes off a walk, a slow one feels more.
#[test]
fn a_wall_at_a_slant_is_walked_along() {
    let mut slow = Vec::new();
    for (name, record) in [("person", person()), ("dog", beast_record(Beast::Dog))] {
        for (keys, pace) in [(WALK, "walking"), (RUN, "running")] {
            let open = pace_after(&mut WalkBench::standing(&record, 0.0, 0.0), keys);
            for deg in [20.0f32, 30.0, 45.0, 60.0, 75.0] {
                let mut bench = WalkBench::standing(&record, 0.0, 0.0);
                wall(&mut bench, deg);
                let along = pace_after(&mut bench, keys);
                let wanted = open * deg.to_radians().sin();
                println!("{name} {pace} at {deg} deg: {along:.2} m/s of {wanted:.2}");
                let least = if deg < 45.0 { 0.33 } else { 0.8 };
                if along < least * wanted || along > 1.05 * wanted {
                    slow.push(format!(
                        "{name} {pace} at {deg} deg: {along:.2} m/s, not {wanted:.2}"
                    ));
                }
            }
        }
    }
    assert!(slow.is_empty(), "held by the wall:\n{}", slow.join("\n"));
}

/// Square into a wall, and into a corner, a body comes to rest.
#[test]
fn a_wall_ahead_and_a_corner_are_where_the_way_ends() {
    for walls in [&[0.0f32][..], &[45.0, -45.0]] {
        let mut bench = WalkBench::standing(&person(), 0.0, 0.0);
        for deg in walls {
            wall(&mut bench, *deg);
        }
        let creeps = pace_after(&mut bench, WALK);
        assert!(creeps < 0.02, "walls at {walls:?}: still going at {creeps}");
    }
}

/// A person who jumps against a wall comes down as soon as beside it.
#[test]
fn a_jump_against_a_wall_does_not_hang_there() {
    let airborne = |walled: bool| {
        let mut bench = WalkBench::standing(&person(), 0.0, 0.0);
        if walled {
            wall(&mut bench, 0.0);
        }
        Trace::take(&mut bench, WALK, 3.0);
        let stood = bench.position().y;
        bench
            .world_mut()
            .resource_mut::<super::humanoid::JumpQueued>()
            .0 = true;
        let jump = Trace::take(&mut bench, WALK, 3.0);
        jump.at.iter().filter(|at| at.y > stood + 0.05).count()
    };
    let (open, against) = (airborne(false), airborne(true));
    assert!(open > 20, "no jump: {open} steps");
    assert!(
        against.abs_diff(open) <= 3,
        "{against} steps in the air against a wall, {open} in the open"
    );
}

/// What stands loose is still pushed along.
#[test]
fn a_loose_box_is_pushed() {
    use avian3d::prelude::*;
    let mut bench = WalkBench::standing(&person(), 0.0, 0.0);
    let loose = bench
        .world_mut()
        .spawn((
            RigidBody::Dynamic,
            Collider::cuboid(1.0, 1.0, 1.0),
            Mass(5.0),
            Transform::from_xyz(0.0, 0.501, -1.5),
        ))
        .id();
    Trace::take(&mut bench, WALK, 4.0);
    let at = bench.world_mut().get::<Position>(loose).expect("the box").0;
    assert!(at.z < -2.5, "the box stands at {at}");
}

/// Off a drop deeper than a step a body falls, as it did.
#[test]
fn a_drop_is_still_a_fall() {
    let speeds = [false, true].map(|before| {
        let mut bench = WalkBench::standing(&person(), 0.0, 0.0);
        bench.block(
            Transform::from_xyz(0.0, 0.5, -20.0),
            Vec3::new(4.0, 0.5, 2.0),
        );
        let body = bench.body();
        bench.world_mut().entity_mut(body).insert((
            avian3d::prelude::Position(Vec3::new(0.0, 1.9, -20.0)),
            Transform::from_xyz(0.0, 1.9, -20.0),
        ));
        Trace::take(&mut bench, &[], 0.5);
        if before {
            as_before(&mut bench);
        }
        Trace::take(&mut bench, RUN, 1.5).vertical().1
    });
    assert!(speeds[0] < -3.5, "fell at {}", speeds[0]);
    assert!((speeds[0] - speeds[1]).abs() < 0.2, "{speeds:?}");
}

/// What only looks like a step stays in the way: the top of a board, a step
/// under a roof too low to stand under, and a thing that is not fixed.
#[test]
fn a_board_a_low_roof_and_a_loose_box_are_not_steps() {
    let climbed = |build: &dyn Fn(&mut WalkBench)| {
        let mut bench = WalkBench::standing(&person(), 0.0, 0.0);
        build(&mut bench);
        bench.step();
        let mut highest = 0.0f32;
        let start = bench.position().y;
        bench.hold(WALK);
        for _ in 0..192 {
            bench.step();
            highest = highest.max(bench.position().y - start);
        }
        highest
    };
    let board = climbed(&|bench| {
        bench.block(
            Transform::from_xyz(0.0, 0.15, -1.5),
            Vec3::new(4.0, 0.15, 0.02),
        );
    });
    assert!(board < 0.05, "over a board's edge: {board}");
    let roofed = climbed(&|bench| {
        stairs(bench, 0.3, 30.0, 1);
        bench.block(
            Transform::from_xyz(0.0, 2.5, -4.0),
            Vec3::new(4.0, 0.45, 2.4),
        );
    });
    assert!(roofed < 0.05, "up under a low roof: {roofed}");
    let loose = climbed(&|bench| {
        use avian3d::prelude::*;
        bench.world_mut().spawn((
            RigidBody::Dynamic,
            Collider::cuboid(3.0, 0.3, 3.0),
            Mass(4_000.0),
            Transform::from_xyz(0.0, 0.151, -3.0),
        ));
    });
    assert!(loose < 0.05, "up onto a loose box: {loose}");
}

/// A jump goes as high from a hill or from the middle of a step as from the
/// flat.
#[test]
fn a_jump_is_as_high_from_a_hill_as_from_the_flat() {
    let jump = |bench: &mut WalkBench, keys: &[KeyCode]| {
        let from = bench.position().y;
        bench
            .world_mut()
            .resource_mut::<super::humanoid::JumpQueued>()
            .0 = true;
        bench.hold(keys);
        let mut highest = f32::NEG_INFINITY;
        for _ in 0..64 {
            bench.step();
            highest = highest.max(bench.position().y);
        }
        highest - from
    };
    let mut flat = WalkBench::standing(&person(), 0.0, 0.0);
    let flat = jump(&mut flat, &[]);
    let mut stood = hill(&person(), 35.0);
    Trace::take(&mut stood, WALK, 2.5);
    Trace::take(&mut stood, &[], 0.5);
    let stood = jump(&mut stood, &[]);
    assert!((stood - flat).abs() < 0.12, "{stood} of {flat}");
    let mut walked = hill(&person(), 35.0);
    Trace::take(&mut walked, WALK, 2.5);
    let walked = jump(&mut walked, WALK);
    assert!((walked - flat).abs() < 0.2, "{walked} of {flat}");
}

#[test]
#[ignore = "a probe: prints what each body walks up and down"]
fn probe_slopes_and_steps() {
    for (name, record) in walkers() {
        if let LocomotionConfig::Humanoid(p) = &record.locomotion {
            println!(
                "== {name}: steps up {:.2} m, radius {:.2}, stands {:.2}",
                step_up(p),
                p.capsule_radius.0,
                p.stand_height()
            );
        }
        for deg in [5.0, 12.0, 18.0, 25.0, 32.0, 38.0, 41.0, 45.0, 55.0] {
            let mut row = format!("  {deg:>4} deg:");
            for keys in [WALK, RUN] {
                let mut bench = hill(&record, deg);
                as_before(&mut bench);
                let was = Trace::take(&mut bench, keys, 4.0);
                row += &format!(" (was {:+.2} over {:.2})", was.climbed(), was.went());
                let mut bench = hill(&record, deg);
                let up = Trace::take(&mut bench, keys, 4.0);
                let stop = Trace::take(&mut bench, &[], 0.5);
                let still = Trace::take(&mut bench, &[], 3.0);
                let down = Trace::take(
                    &mut bench,
                    if keys == RUN {
                        &[KeyCode::KeyS, KeyCode::ShiftLeft]
                    } else {
                        &[KeyCode::KeyS]
                    },
                    2.0,
                );
                row += &format!(
                    " up {:+.2} m over {:.2} (vy {:+.2}), stop {:+.2}, slid {:.0} mm, down {:+.2} over {:.2} (vy {:+.2}) |",
                    up.climbed(),
                    up.went(),
                    up.vertical().0,
                    stop.climbed(),
                    (still.at[still.at.len() - 1] - still.at[0]).length() * 1e3,
                    down.climbed(),
                    down.went(),
                    down.vertical().1,
                );
            }
            println!("{row}");
        }
        for rise in [0.03, 0.05, 0.08, 0.12, 0.2, 0.3, 0.39, 0.45, 0.6] {
            let mut row = format!("  step {rise} m:");
            for keys in [WALK, RUN] {
                let mut bench = WalkBench::standing(&record, 0.0, 0.0);
                stairs(&mut bench, rise, 0.0, 1);
                let up = Trace::take(&mut bench, keys, 2.5);
                row += &format!(
                    " up {:+.3} over {:.2} (vy {:+.2}, jolt {:.0} mm) |",
                    up.climbed(),
                    up.went(),
                    up.vertical().0,
                    up.jolt() * 1e3
                );
            }
            println!("{row}");
        }
        for (rise, run) in [
            (0.17, 0.29),
            (0.2, 0.25),
            (0.25, 0.25),
            (0.3, 0.2),
            (0.4, 0.4),
            (0.4, 0.12),
        ] {
            let mut row = format!("  stairs {rise} x {run}:");
            for keys in [WALK, RUN] {
                let mut bench = WalkBench::standing(&record, 0.0, 0.0);
                stairs(&mut bench, rise, run, 8);
                let up = Trace::take(&mut bench, keys, 5.0);
                let down = Trace::take(
                    &mut bench,
                    if keys == RUN {
                        &[KeyCode::KeyS, KeyCode::ShiftLeft]
                    } else {
                        &[KeyCode::KeyS]
                    },
                    5.0,
                );
                row += &format!(
                    " up {:+.2} over {:.2} (vy {:+.2}, jolt {:.0} mm), down {:+.2} over {:.2} (vy {:+.2}) |",
                    up.climbed(),
                    up.went(),
                    up.vertical().0,
                    up.jolt() * 1e3,
                    down.climbed(),
                    down.went(),
                    down.vertical().1,
                );
            }
            println!("{row}");
        }
    }
}
