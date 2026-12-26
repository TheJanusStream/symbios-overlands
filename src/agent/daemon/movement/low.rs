//! Flying a rotorcraft low (#2113): `walk-to --low`. An ordinary flight
//! ([`super::flight`]) climbs over whatever stands in its way, so it never
//! goes through a gate: over Crow Harbour's floor it met the glass wall that
//! leans in over the docks, 21 m before the gate it was sent to. A person at
//! the keys flies in underneath, and so does this.
//!
//! It holds its underside a hand over the floor ([`LOW_HOVER_M`]), as the body
//! would stand on it: the highest thing under its footprint, now and in the
//! next half second ([`road`]). So it goes up and down ramps, over a kerb, and
//! off a ledge to the floor under it. It rises over what a person walks up
//! ([`LOW_STEP_M`]) and no more: a wall, a crate or a lintel lower than its top
//! is in its way, and it comes up to that and is `stuck`, down on the floor, as
//! a walker is. It goes no faster than it can stop before what it sees, nose
//! first, on a level keel: the keys push a rotorcraft without tilting it.
//!
//! What it sees is its own body, set down and swept along its way in steps of
//! [`LOW_SAMPLE_M`], each at the height it would have there: a sweep straight on
//! would take a ramp for a wall.

use bevy::prelude::*;

use crate::config::agent::{
    APPROACH_BRAKE_SHARE, ARRIVE_ON_FOOT_M, LOW_AHEAD_SECS, LOW_ARRIVE_M, LOW_ASIDE_GAIN,
    LOW_ASIDE_M_S, LOW_CLIMB_BAND, LOW_GAP_M, LOW_HEIGHT_GAIN, LOW_HOVER_M, LOW_LOOK_M,
    LOW_NOSE_HOLD_M, LOW_OVER_M, LOW_SAMPLE_M, LOW_SPEED_M_S, LOW_STEP_M, LOW_STOPPED_M_S,
    LOW_SWING_DEG, LOW_THRUST_BAND, LOW_UNDER_M,
};

use super::flight::{
    Craft, Flight, Flown, Phase, Rotor, Terrain, climb_key_within, flat, fly_to,
    thrust_keys_within, yaw_key,
};
use super::heading_off;

/// The rooms a body goes through low, read with the body itself.
pub(super) trait Rooms {
    /// Where its underside would come to rest, let down `off` from where it
    /// is with its underside at the height `from`: a floor, what stands on it,
    /// or water.
    fn floor_at(&self, off: Vec2, from: f32) -> f32;
    /// How far it can go along `toward` (unit) from `off` beside where it is,
    /// its underside at the height `underside`, before it touches something -
    /// up to `reach`.
    fn clear_from(&self, off: Vec2, underside: f32, toward: Vec2, reach: f32) -> f32;
}

/// How a low flight is to go.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Low {
    /// The way of a line that ends in its point, to keep to and to face along:
    /// in at a gate, square to it. Without one it goes straight at its point.
    pub(super) line: Option<Vec2>,
    /// The least height of its underside, for an opening up in the air.
    pub(super) hold: Option<f32>,
    /// Whether it lands on its point, or only stops over it.
    pub(super) land: bool,
}

impl Low {
    /// Straight at its point, and down on it.
    pub(super) fn to_land() -> Self {
        Self {
            line: None,
            hold: None,
            land: true,
        }
    }

    /// The height its underside goes at over `floor`.
    fn over(&self, floor: f32) -> f32 {
        let hover = floor + LOW_HOVER_M;
        self.hold.map_or(hover, |hold| hover.max(hold))
    }
}

/// What the next stretch of the way is like.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Road {
    /// The highest floor under the body, now and as far on as it is to be up
    /// for.
    floor: f32,
    /// How far on it can go.
    clear: f32,
}

/// Look `reach` metres along `toward`, and at the floor `near` metres along.
fn road(rooms: &dyn Rooms, craft: &Craft, low: &Low, toward: Vec2, reach: f32, near: f32) -> Road {
    let mut floor = craft.below;
    let mut highest = floor;
    let mut at = 0.0;
    while at < reach {
        let step = LOW_SAMPLE_M.min(reach - at);
        let stands = low.over(floor) - LOW_HOVER_M;
        let ahead = rooms.floor_at(toward * (at + step), low.over(floor) + LOW_STEP_M);
        // Higher than a step is no floor: the sweep at this one's height finds
        // its face.
        let next = if ahead > stands + LOW_STEP_M {
            floor
        } else {
            ahead
        };
        let gone = rooms.clear_from(toward * at, low.over(floor.max(next)), toward, step);
        if at < near {
            highest = highest.max(next);
        }
        at += gone;
        if gone < step {
            break;
        }
        floor = next;
    }
    Road {
        floor: highest,
        clear: at.min(reach),
    }
}

/// Fly `craft` on toward `target` (x, z), low.
pub(super) fn fly_low<R: Rooms + Terrain>(
    rotor: &Rotor,
    flight: &mut Flight,
    craft: &Craft,
    rooms: &R,
    low: &Low,
    target: Vec2,
    now: f64,
) -> Flown {
    // Coming down is the same from any height.
    if let Phase::Landing { .. } | Phase::Landed = flight.phase {
        return fly_to(rotor, flight, craft, rooms, target, now);
    }
    flight.phase = Phase::Cruising;
    let offset = target - craft.position.xz();
    let distance = offset.length();
    let toward = low
        .line
        .unwrap_or_else(|| offset.normalize_or(flat(craft.forward)));
    let left = offset.dot(toward).max(0.0);
    let aside = offset - toward * offset.dot(toward);
    let speed = craft.velocity.xz().length();

    let reach = left.min(LOW_LOOK_M);
    let near = speed * LOW_AHEAD_SECS + LOW_SAMPLE_M;
    let road = road(rooms, craft, low, toward, reach, near);
    let blocked = road.clear < reach;
    let room = if blocked {
        road.clear - LOW_GAP_M
    } else {
        left
    };

    // At its point - or as near as a wall beside the point lets a body of its
    // width, where that is as near as a walker comes.
    let near_enough =
        distance <= LOW_ARRIVE_M || blocked && room <= LOW_GAP_M && distance <= ARRIVE_ON_FOOT_M;
    if near_enough && speed <= LOW_STOPPED_M_S {
        if !low.land {
            return Flown::Landed;
        }
        flight.phase = Phase::Landing {
            spot: craft.position.xz(),
            resting: None,
            standing: false,
        };
    }

    let mut keys = Vec::new();
    let mut swinging = false;
    if low.line.is_some() || distance > LOW_NOSE_HOLD_M {
        let off = heading_off(craft.forward, toward);
        swinging = off.abs() > LOW_SWING_DEG;
        keys.extend(yaw_key(off, craft.yaw_rate, rotor));
    }
    let short = low.over(road.floor) - craft.underside;
    let want = if swinging || short > LOW_UNDER_M || short < -LOW_OVER_M {
        Vec2::ZERO
    } else {
        let braking = rotor.cyclic_accel * APPROACH_BRAKE_SHARE;
        let room = room.max(0.0);
        // The last of the way slower than it could: a frame is long there.
        let pace = (2.0 * braking * room)
            .sqrt()
            .min(2.0 * room)
            .min(LOW_SPEED_M_S);
        toward * pace + (aside * LOW_ASIDE_GAIN).clamp_length_max(LOW_ASIDE_M_S)
    };
    let climb = (short * LOW_HEIGHT_GAIN).clamp(-rotor.vertical_speed, rotor.vertical_speed);
    keys.extend(climb_key_within(craft.velocity.y, climb, LOW_CLIMB_BAND));
    thrust_keys_within(
        craft.forward,
        craft.velocity.xz(),
        want,
        LOW_THRUST_BAND,
        &mut keys,
    );
    if flight.still.nowhere_for_too_long(craft, now) {
        return Flown::Stuck;
    }
    Flown::Hold(keys)
}

#[cfg(test)]
pub(super) mod tests {
    use super::super::tests::{Daemon, person, stand_in};
    use super::super::{MoveOutcome, walk_to};
    use super::*;
    use crate::pds::LocomotionConfig;
    use crate::pds::avatar::AvatarRecord;
    use crate::player::sim::{DriveBench, FlightBench};

    /// Kairos's floating workshop, 3.4 x 1.8 x 3.4 m, as their record has it
    /// (`exports/kairos/src/avatar.json`, 2026-12-26).
    pub(in super::super) fn workshop() -> AvatarRecord {
        let mut record = stand_in(false);
        let mut locomotion: LocomotionConfig = serde_json::from_value(serde_json::json!({
            "$type": "network.symbios.locomotion.helicopter",
            "angular_damping": 50000,
            "chassis_half_extents": [16930, 9170, 16930],
            "cyclic_force": 8717844,
            "hover_thrust": 10061418,
            "linear_damping": 8000,
            "mass": 1025629,
            "stabilize_torque": 20334746,
            "strafe_force": 7846060,
            "vertical_speed": 60000,
            "yaw_torque": 9595073
        }))
        .expect("Kairos's locomotion reads");
        locomotion.sanitize();
        record.locomotion = locomotion;
        record
    }

    /// A gate across the way at `z`, `width` by `height` in the clear, in a
    /// wall 24 m long and 8 m high.
    pub(in super::super) fn gate(bench: &mut FlightBench, z: f32, width: f32, height: f32) {
        let side = (24.0 - width) * 0.25;
        for x in [-1.0, 1.0] {
            bench.block(
                Transform::from_xyz(x * (width * 0.5 + side), 4.0, z),
                Vec3::new(side, 4.0, 0.2),
            );
        }
        bench.block(
            Transform::from_xyz(0.0, height + (8.0 - height) * 0.5, z),
            Vec3::new(width * 0.5, (8.0 - height) * 0.5, 0.2),
        );
    }

    /// How a low flight went.
    #[derive(Debug)]
    struct Went {
        outcome: MoveOutcome,
        /// Over what is below it as it ended.
        height: f64,
        at: Vec3,
        /// The highest its underside was, and the highest over what was below
        /// it at the time.
        top: f32,
        over: f32,
        fastest: f32,
        /// The least its up pointed up (1 is level).
        level: f32,
        secs: f64,
    }

    /// Set `record` down at the origin, facing -Z, in the hall `build` builds,
    /// and send it low to `target`.
    fn go(record: &AvatarRecord, target: Vec2, build: impl FnOnce(&mut FlightBench)) -> Went {
        let mut bench = FlightBench::set_down(record, 0.0, 0.0);
        build(&mut bench);
        let mut daemon = Daemon::over(bench);
        // Down on its own weight before it sets off.
        for _ in 0..30 {
            daemon.frame();
        }
        walk_to(daemon.world(), target, false, true).expect("a walk");
        let (mut top, mut over, mut fastest, mut level) = (0.0_f32, 0.0_f32, 0.0_f32, 1.0_f32);
        let from = daemon.now;
        while daemon.endings().is_empty() {
            assert!(
                daemon.now - from < 90.0,
                "no end, at {}",
                daemon.bench.position()
            );
            daemon.frame();
            top = top.max(daemon.bench.underside());
            over = over.max(daemon.height());
            fastest = fastest.max(daemon.bench.velocity().xz().length());
            level = level.min((daemon.bench.rotation() * Vec3::Y).y);
        }
        let (outcome, height) = daemon.endings()[0];
        Went {
            outcome,
            height: height.expect("it flies"),
            at: daemon.bench.position(),
            top,
            over,
            fastest,
            level,
            secs: daemon.now - from,
        }
    }

    fn down(went: &Went) -> bool {
        went.height.abs() <= 0.05
    }

    /// THE CASE (#2113): a glass wall that leans in over the way, from over the
    /// gate to 21 m before it at a height of 20 m, and behind it the gate, as
    /// wide and as high as the barn's.
    #[test]
    fn a_low_flight_goes_in_under_a_leaning_wall_and_through_the_gate() {
        let went = go(&workshop(), Vec2::new(0.0, -36.0), |bench| {
            gate(bench, -30.0, 4.76, 4.58);
            let (foot, head) = (Vec3::new(0.0, 5.0, -30.0), Vec3::new(0.0, 25.0, -9.0));
            let up = head - foot;
            bench.block(
                Transform::from_translation((foot + head) * 0.5)
                    .with_rotation(Quat::from_rotation_arc(Vec3::Y, up.normalize())),
                Vec3::new(12.0, up.length() * 0.5, 0.1),
            );
        });
        println!("leaning wall: {went:?}");
        assert_eq!(went.outcome, MoveOutcome::Arrived, "{went:?}");
        assert!(down(&went), "{went:?}");
        assert!(
            went.at.xz().distance(Vec2::new(0.0, -36.0)) <= 1.0,
            "{went:?}"
        );
        assert!(went.top < 0.8, "a hand over the floor: {went:?}");
        assert!(went.level > 0.995, "level: {went:?}");
        assert!(went.fastest < LOW_SPEED_M_S + 0.5, "{went:?}");
        assert!(went.secs < 25.0, "{went:?}");
    }

    /// The same gate up a ramp of 5 m with 0.6 m of rise, and down another one
    /// behind it; and a kerb as high as a person walks up.
    #[test]
    fn it_follows_the_floor_up_and_down() {
        let ramp = |z: f32, rises: f32| {
            let angle = rises * (0.6_f32 / 5.0).atan();
            let tilt = Quat::from_rotation_x(angle);
            Transform::from_translation(Vec3::new(0.0, 0.3, z) - tilt * Vec3::Y * 0.1)
                .with_rotation(tilt)
        };
        let half = 0.5 * 5.0_f32.hypot(0.6);
        let went = go(&workshop(), Vec2::new(0.0, -32.0), |bench| {
            bench.block(ramp(-10.5, 1.0), Vec3::new(3.0, 0.1, half));
            bench.block(
                Transform::from_xyz(0.0, 0.3, -17.0),
                Vec3::new(3.0, 0.3, 4.0),
            );
            bench.block(ramp(-23.5, -1.0), Vec3::new(3.0, 0.1, half));
            bench.block(
                Transform::from_xyz(0.0, 3.6, -17.0),
                Vec3::new(3.0, 0.2, 0.2),
            );
        });
        println!("ramps: {went:?}");
        assert_eq!(went.outcome, MoveOutcome::Arrived, "{went:?}");
        assert!(down(&went) && went.at.y < 1.0, "{went:?}");
        assert!(went.top > 0.6 && went.top < 1.4, "over the deck: {went:?}");
        assert!(went.over < 1.0, "close to the floor all the way: {went:?}");

        let kerb = go(&workshop(), Vec2::new(0.0, -14.0), |bench| {
            bench.block(
                Transform::from_xyz(0.0, 0.2, -12.0),
                Vec3::new(6.0, 0.2, 6.0),
            );
        });
        println!("kerb: {kerb:?}");
        assert_eq!(kerb.outcome, MoveOutcome::Arrived, "{kerb:?}");
        assert!(down(&kerb) && kerb.at.y > 1.2, "on the kerb: {kerb:?}");
    }

    /// A lintel lower than its top, a gate narrower than it, a crate higher
    /// than a step and a wall: none is climbed over, and it says so on the
    /// floor before it, where a walker would.
    #[test]
    fn what_is_in_its_way_stops_it_down_on_the_floor() {
        type Build = fn(&mut FlightBench);
        let ways: [(&str, Build); 4] = [
            ("a low lintel", |bench| gate(bench, -12.0, 4.76, 1.9)),
            ("a narrow gate", |bench| gate(bench, -12.0, 3.0, 4.58)),
            ("a crate", |bench| {
                bench.block(
                    Transform::from_xyz(0.0, 0.3, -12.8),
                    Vec3::new(1.0, 0.3, 1.0),
                );
            }),
            ("a wall", |bench| gate(bench, -12.0, 0.1, 0.1)),
        ];
        for (what, build) in ways {
            let went = go(&workshop(), Vec2::new(0.0, -24.0), build);
            println!("{what}: {went:?}");
            assert_eq!(went.outcome, MoveOutcome::Stuck, "{what}: {went:?}");
            assert!(down(&went), "{what}: {went:?}");
            assert!(went.top < 0.8, "{what}, not climbed: {went:?}");
            let front = went.at.z - 1.693;
            assert!(
                (-12.0..=-11.0).contains(&front),
                "{what}: it came up to it: {went:?}"
            );
        }
    }

    /// Behind it and off a ledge 3 m down; and a Zeppelin, the heaviest and
    /// slowest of the fleet, over an empty floor.
    #[test]
    fn it_swings_round_first_and_comes_down_off_a_ledge() {
        let mut bench = FlightBench::new(&workshop(), Vec3::new(0.0, 3.95, 0.0));
        bench.block(Transform::from_xyz(0.0, 1.5, 0.0), Vec3::new(4.0, 1.5, 6.0));
        let mut daemon = Daemon::over(bench);
        for _ in 0..30 {
            daemon.frame();
        }
        walk_to(daemon.world(), Vec2::new(2.0, 16.0), false, true).expect("a walk");
        while daemon.endings().is_empty() {
            assert!(daemon.now < 60.0, "at {}", daemon.bench.position());
            daemon.frame();
        }
        assert_eq!(daemon.endings()[0].0, MoveOutcome::Arrived);
        let at = daemon.bench.position();
        assert!(
            at.xz().distance(Vec2::new(2.0, 16.0)) <= 1.0 && at.y < 1.0,
            "{at}"
        );

        let went = go(&stand_in(false), Vec2::new(10.0, -40.0), |_| {});
        println!("Zeppelin: {went:?}");
        assert_eq!(went.outcome, MoveOutcome::Arrived, "{went:?}");
        assert!(down(&went) && went.top < 1.0, "{went:?}");
    }

    /// Halted low over the floor it comes down onto it, near as that is.
    #[test]
    fn halted_it_stands_on_the_floor() {
        let mut daemon = Daemon::over(FlightBench::set_down(&workshop(), 0.0, 0.0));
        walk_to(daemon.world(), Vec2::new(0.0, -40.0), false, true).expect("a walk");
        while daemon.bench.position().z > -10.0 {
            assert!(daemon.now < 30.0, "at {}", daemon.bench.position());
            daemon.frame();
        }
        super::super::halt(daemon.world()).expect("halts");
        while daemon.endings().is_empty() {
            assert!(daemon.now < 60.0, "at {}", daemon.bench.position());
            daemon.frame();
        }
        let (outcome, height) = daemon.endings()[0];
        assert_eq!(outcome, MoveOutcome::Halted);
        assert!(
            height.is_some_and(|height| height.abs() <= 0.05),
            "{height:?}"
        );
    }

    /// On foot and on wheels it is the same walk with it as without; an
    /// airplane is refused.
    #[test]
    fn low_changes_nothing_for_who_does_not_hover() {
        let target = Vec2::new(3.0, -12.0);
        let walked = |low: bool| {
            let mut daemon = Daemon::on_foot(&person());
            walk_to(daemon.world(), target, false, low).expect("a walk");
            while daemon.endings().is_empty() {
                assert!(daemon.now < 60.0);
                daemon.frame();
            }
            (daemon.endings(), daemon.bench.position())
        };
        assert_eq!(walked(true), walked(false));
        let mut car = stand_in(false);
        car.locomotion = LocomotionConfig::Car(Box::default());
        let driven = |low: bool| {
            let mut daemon = Daemon::over(DriveBench::parked(&car, 0.0, 0.0));
            walk_to(daemon.world(), target, false, low).expect("a drive");
            while daemon.endings().is_empty() {
                assert!(daemon.now < 60.0);
                daemon.frame();
            }
            (daemon.endings(), daemon.bench.position())
        };
        assert_eq!(driven(true), driven(false));

        let mut plane = Daemon::wearing(&stand_in(true), Vec3::new(0.0, 1.2, 0.0));
        let refused = walk_to(plane.world(), target, false, true);
        assert!(refused.is_err_and(|why| why.contains("hover")));
    }
}
