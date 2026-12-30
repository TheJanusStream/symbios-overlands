//! The flight prototype's model and its landings (#1861), flown on the
//! stand-in bird through the game's own systems and avian, stepped by hand
//! ([`FlightBench`]): deterministic, as the rotorcraft's and the airplane's
//! benches are.

use super::*;
use crate::for_tests::{BIRD_AVATAR, bird};
use crate::pds::Fp;
use crate::pds::avatar::AvatarRecord;
use crate::player::sim::{BENCH_HZ, FlightBench};

/// The bird, flying `flight`'s numbers instead of its own.
fn bird_flying(change: impl FnOnce(&mut FlightParams)) -> AvatarRecord {
    let mut record = bird();
    let LocomotionConfig::Humanoid(p) = &mut record.locomotion else {
        panic!("the bird walks on foot");
    };
    change(p.flight.as_mut().expect("the bird flies"));
    record.sanitize();
    record
}

/// The bird's own flight numbers.
fn params(record: &AvatarRecord) -> (FlightParams, Wings) {
    let LocomotionConfig::Humanoid(p) = &record.locomotion else {
        panic!("the bird walks on foot");
    };
    let flight = p.flight.clone().expect("the bird flies");
    let wings = Wings::of(&flight, p);
    (flight, wings)
}

/// A bench with the bird at `at`, already flying in `mode` toward -Z at
/// `velocity`, its nose `pitch` up.
fn launched(
    record: &AvatarRecord,
    at: Vec3,
    mode: FlightMode,
    pitch: f32,
    velocity: Vec3,
) -> FlightBench {
    let mut bench = FlightBench::new(record, at);
    let flight = Flight {
        mode,
        pitch,
        ..Flight::default()
    };
    bench.set_flight(flight);
    bench.set_rotation(flight.rotation());
    bench.set_velocity(velocity);
    bench
}

/// Step `seconds` of physics, calling `each` after every step.
fn fly(bench: &mut FlightBench, seconds: f32, mut each: impl FnMut(&FlightBench)) {
    let steps = (seconds * BENCH_HZ as f32).round() as usize;
    for _ in 0..steps {
        bench.step();
        each(bench);
    }
}

/// How high the bird's feet are over the bench floor (m).
fn feet_over_floor(bench: &FlightBench, wings: &Wings) -> f32 {
    bench.position().y - wings.feet
}

/// **The fixture is a bird that stands** (#1861): its record decodes and is
/// settled as given - the sanitiser moves nothing - and its drawn feet are
/// its capsule's bottom, where the walk stands it. Set down, it stands there on
/// its feet.
#[test]
fn the_stand_in_bird_stands_on_its_capsule() {
    let raw: AvatarRecord = serde_json::from_str(BIRD_AVATAR).expect("the bird decodes");
    let record = bird();
    assert_eq!(record, raw, "the sanitiser moved the fixture");
    let visuals = record.body.visuals().expect("a generator body");
    let visuals_fixture: crate::pds::Generator = serde_json::from_str(include_str!(
        "../../../tests/fixtures/winged/standin_bird_visuals.json"
    ))
    .expect("the bird's body decodes");
    assert_eq!(&visuals_fixture, visuals, "the two fixtures disagree");
    let LocomotionConfig::Humanoid(p) = &record.locomotion else {
        panic!("the bird walks on foot");
    };
    let bounds = crate::measure::tree_bounds(visuals).expect("it draws");
    let feet = -p.total_height() * 0.5;
    assert!(
        (bounds.min.y - feet).abs() < 0.01,
        "its drawn feet stand at {}, its capsule's bottom at {feet}",
        bounds.min.y
    );
    // Its wings reach out either side, and its beak forward.
    assert!(bounds.max.x > 0.7 && bounds.min.x < -0.7, "{bounds:?}");
    assert!(bounds.min.z < -0.4, "{bounds:?}");

    let mut bench = FlightBench::set_down(&record, 0.0, 0.0);
    fly(&mut bench, 1.0, |_| {});
    assert_eq!(bench.flight().mode(), FlightMode::Ground);
    assert!(bench.underside().abs() < 0.03, "{}", bench.underside());
    assert!(bench.velocity().length() < 0.05, "{}", bench.velocity());
}

/// **Space on the ground takes off, and holding it climbs** (#1861): the leap
/// and the take-off's beats lift the bird, it flaps while the key is held,
/// each beat spends stamina, and it climbs away from the ground.
#[test]
fn a_take_off_leaps_and_flapping_climbs() {
    let record = bird();
    let (_, wings) = params(&record);
    let mut bench = FlightBench::set_down(&record, 0.0, 0.0);
    fly(&mut bench, 0.5, |_| {});
    let start = bench.position();
    bench.hold(&[KeyCode::Space]);
    bench.tap();
    bench.step();
    assert_eq!(bench.flight().mode(), FlightMode::Takeoff);
    assert!(bench.velocity().y > 2.0, "the leap: {}", bench.velocity());
    let mut modes = vec![];
    fly(&mut bench, 3.0, |bench| {
        let mode = bench.flight().mode();
        if modes.last() != Some(&mode) {
            modes.push(mode);
        }
    });
    let flight = bench.flight();
    let climbed = feet_over_floor(&bench, &wings) - (start.y - wings.feet);
    let travelled = (bench.position() - start).with_y(0.0).length();
    assert_eq!(modes, [FlightMode::Takeoff, FlightMode::Flap], "{modes:?}");
    // About a metre a second at the defaults: `beat_speed` is the lever.
    assert!(climbed > 2.0, "climbed {climbed} m in 3 s");
    assert!(travelled > 8.0, "flew {travelled} m forward");
    // The take-off's two, then one a beat's period from its end.
    assert!(flight.beats() >= 9, "{} beats", flight.beats());
    let spent = flight.beats() as f32 * wings.beat_cost;
    assert!(
        (1.0 - flight.stamina() - spent).abs() < 1e-3,
        "{} left after {} beats",
        flight.stamina(),
        flight.beats()
    );
}

/// **A hands-off glide flies its polar** (#1861): from a glide begun near
/// its trim, the bird settles at its trim speed and sinks at `trim_speed /
/// glide_ratio`, travelling `glide_ratio` metres for each it gives up.
#[test]
fn a_glide_sinks_as_its_polar_says() {
    let record = bird();
    let (flight, wings) = params(&record);
    let start = Vec3::new(0.0, 80.0, 120.0);
    let mut bench = launched(
        &record,
        start,
        FlightMode::Glide,
        wings.trim_pitch(5.0),
        Vec3::new(0.0, -1.0, -5.0),
    );
    fly(&mut bench, 6.0, |_| {});
    let (settled, at) = (bench.position(), bench.elapsed());
    fly(&mut bench, 8.0, |bench| {
        assert_eq!(bench.flight().mode(), FlightMode::Glide);
    });
    let seconds = (bench.elapsed() - at) as f32;
    let fell = settled.y - bench.position().y;
    let went = (bench.position() - settled).with_y(0.0).length();
    let sink = fell / seconds;
    let speed = bench.velocity().length();
    let expected = flight.trim_sink();
    assert!(
        (sink - expected).abs() < 0.12 * expected,
        "sinks {sink} m/s, the polar {expected}"
    );
    assert!(
        (speed - flight.trim_speed.0).abs() < 0.08 * flight.trim_speed.0,
        "flies {speed} m/s, trim {}",
        flight.trim_speed.0
    );
    let ratio = went / fell;
    assert!(
        (ratio - flight.glide_ratio.0).abs() < 0.12 * flight.glide_ratio.0,
        "glides {ratio}:1, the polar {}:1",
        flight.glide_ratio.0
    );
    assert!(!bench.flight().stalled());
}

/// **A stall drops the nose and dives back to flying, never a plain fall**
/// (#1861): slowed to a walk in the air, the bird's wings stall, its nose
/// goes down, it dives, and it is flying again in a few seconds - forward,
/// with its fall caught far short of a stone's.
#[test]
fn a_stall_drops_the_nose_and_flies_again() {
    let record = bird();
    let (flight, _) = params(&record);
    let mut bench = launched(
        &record,
        Vec3::new(0.0, 100.0, 0.0),
        FlightMode::Glide,
        0.3,
        Vec3::new(0.0, 0.0, -1.0),
    );
    bench.step();
    assert!(bench.flight().stalled(), "slow wings stall");
    let mut steepest = 0.0f32;
    let mut lowest_nose = 0.0f32;
    fly(&mut bench, 0.75, |bench| {
        lowest_nose = lowest_nose.min(bench.flight().attitude().1);
    });
    assert!(lowest_nose < -0.5, "the nose only went to {lowest_nose}");
    let mut recovered = None;
    fly(&mut bench, 4.0, |bench| {
        steepest = steepest.min(bench.velocity().y);
        if recovered.is_none() && !bench.flight().stalled() {
            recovered = Some(bench.elapsed());
        }
    });
    let recovered = recovered.expect("it never flew again");
    assert!(recovered < 3.0, "flying again only at {recovered} s");
    // A stone dropped for the same 4.8 s falls at 47 m/s.
    assert!(steepest > -10.0, "it fell at {steepest} m/s");
    let over_ground = bench.velocity().with_y(0.0).length();
    assert!(
        over_ground > flight.stall_speed.0,
        "{over_ground} m/s forward at the end"
    );
}

/// **A held bank turns the bird** (#1861): D rolls it to its steepest bank at
/// its roll rate - the chassis' right wing visibly down - and the bank turns
/// its heading and its path to the right; let go, the wings level.
#[test]
fn a_bank_turns_and_levels() {
    let record = bird();
    let (flight, wings) = params(&record);
    let mut bench = launched(
        &record,
        Vec3::new(0.0, 100.0, 0.0),
        FlightMode::Glide,
        wings.trim_pitch(flight.trim_speed.0),
        Vec3::new(0.0, -1.3, -6.5),
    );
    bench.hold(&[KeyCode::KeyD]);
    let roll_in = flight.max_bank.0 / flight.roll_rate.0;
    fly(&mut bench, roll_in + 0.1, |_| {});
    let (_, _, bank) = bench.flight().attitude();
    assert!(
        (bank - wings.max_bank).abs() < 1e-3,
        "banked {} deg after {roll_in} s",
        bank.to_degrees()
    );
    let right_wing = bench.rotation() * Vec3::X;
    assert!(
        right_wing.y < -0.7,
        "the chassis does not show the bank: its right wing points {right_wing}"
    );
    fly(&mut bench, 0.6, |_| {});
    let path = bench.velocity().with_y(0.0).normalize();
    assert!(path.x > 0.5, "the path turned to {path}, not right");
    let heading = bench.flight().attitude().0;
    // Right of -Z is a heading below zero, wrapped: turned well round.
    let turned = std::f32::consts::TAU - heading;
    assert!(turned > 0.8, "turned {} deg", turned.to_degrees());
    assert!(!bench.flight().stalled());
    bench.hold(&[]);
    fly(&mut bench, roll_in + 0.1, |_| {});
    let (_, _, bank) = bench.flight().attitude();
    assert!(bank.abs() < 1e-3, "still banked {}", bank.to_degrees());
}

/// **Stamina drains with beats and comes back gliding** (#1861): a held flap
/// beats until the stamina is spent, then the bird glides with the key still
/// held and no beat comes; let go and gliding, it comes back at the record's
/// rate, and over a quarter it flaps again.
#[test]
fn stamina_drains_and_recovers() {
    let record = bird();
    let (flight, _) = params(&record);
    let mut bench = launched(
        &record,
        Vec3::new(0.0, 150.0, 200.0),
        FlightMode::Flap,
        0.1,
        Vec3::new(0.0, 0.0, -6.5),
    );
    bench.hold(&[KeyCode::Space]);
    // Flown until it is spent, and no further: gliding on, its stamina comes
    // back and a held key beats again once it is a quarter full.
    let mut spent_at = None;
    for _ in 0..(12.0 * BENCH_HZ) as usize {
        bench.step();
        if bench.flight().exhausted {
            spent_at = Some(bench.elapsed());
            break;
        }
    }
    let spent_at = spent_at.expect("the stamina never ran out");
    let expected = flight.stamina_beats.0 / flight.wingbeat_rate.0;
    assert!(
        (spent_at as f32 - expected).abs() < 1.0,
        "spent at {spent_at} s, {expected} s of beats"
    );
    // Still held, spent: it glides, and no beat comes.
    let beats = bench.flight().beats();
    fly(&mut bench, 0.5, |bench| {
        assert_eq!(bench.flight().mode(), FlightMode::Glide);
    });
    assert_eq!(bench.flight().beats(), beats, "a spent body beat");
    bench.hold(&[]);
    let before = bench.flight().stamina();
    fly(&mut bench, 2.0, |_| {});
    let gained = bench.flight().stamina() - before;
    let rate = 1.0 / flight.stamina_recovery.0;
    assert!(
        (gained - 2.0 * rate).abs() < 0.02,
        "gained {gained} in 2 s gliding"
    );
    bench.hold(&[KeyCode::Space]);
    fly(&mut bench, 0.5, |_| {});
    assert!(bench.flight().beats() > beats, "rested, it does not flap");
}

/// **A body with no flight power cannot flap, but leaps and glides**
/// (#1861): Space takes it off on a stronger leap than a bird's, holding it
/// in the air beats nothing, and from a height it glides far out.
#[test]
fn a_glider_cannot_flap_but_glides() {
    let glider = bird_flying(|flight| flight.flight_power = Fp(0.0));
    let (flight, wings) = params(&glider);
    assert!(!flight.can_flap());
    let mut bench = FlightBench::set_down(&glider, 0.0, 0.0);
    fly(&mut bench, 0.5, |_| {});
    bench.hold(&[KeyCode::Space]);
    bench.tap();
    let mut apex = 0.0f32;
    let mut modes = vec![];
    fly(&mut bench, 1.5, |bench| {
        apex = apex.max(feet_over_floor(bench, &wings));
        let mode = bench.flight().mode();
        if modes.last() != Some(&mode) {
            modes.push(mode);
        }
    });
    assert!(!modes.contains(&FlightMode::Flap), "{modes:?}");
    assert_eq!(bench.flight().beats(), 0);
    assert!(apex > 0.8, "leapt only {apex} m");
    let first_velocity = flight.takeoff_speed.0 * GLIDER_LEAP;
    assert!(first_velocity > flight.takeoff_speed.0);

    // From a height: dropped, it opens its wings and glides away.
    let start = Vec3::new(0.0, 60.0, 100.0);
    let mut bench = FlightBench::new(&glider, start);
    bench.hold(&[KeyCode::Space]);
    fly(&mut bench, 10.0, |bench| {
        assert_ne!(bench.flight().mode(), FlightMode::Flap);
    });
    assert_eq!(bench.flight().mode(), FlightMode::Glide);
    assert_eq!(bench.flight().beats(), 0);
    let fell = start.y - bench.position().y;
    let went = (bench.position() - start).with_y(0.0).length();
    assert!(went > 2.5 * fell, "{went} m out for {fell} m down");
}

/// The bench with a static block whose top is at `top`, `half` its
/// half-extents across, centred at `(x, z)`.
fn with_top(bench: &mut FlightBench, top: f32, x: f32, z: f32, half: Vec3) {
    bench.block(
        Transform::from_translation(Vec3::new(x, top - half.y, z)),
        half,
    );
}

/// Glide the bird hands-off from `at` toward -Z for `seconds`: the modes it
/// went through, in order.
fn glide_in(bench: &mut FlightBench, seconds: f32) -> Vec<FlightMode> {
    let mut modes = vec![];
    fly(bench, seconds, |bench| {
        let mode = bench.flight().mode();
        if modes.last() != Some(&mode) {
            modes.push(mode);
        }
    });
    modes
}

/// **A glide onto a roof lands on its top and stands there** (#1861): the
/// bird glides down onto a flat roof, flares over it, lands on it rather
/// than the ground below, and ends on its feet, at rest, on the ground mode.
/// A branch's top - a beam narrower than the bird, passed beside within the
/// capture radius - is landed on the same way.
#[test]
fn a_glide_lands_on_a_roof_top() {
    let record = bird();
    let (flight, wings) = params(&record);
    let top = 3.0;
    let velocity = Vec3::new(0.0, -flight.trim_sink(), -flight.trim_speed.0);
    for (name, half, aside) in [
        ("a roof", Vec3::new(3.0, 0.15, 4.0), 0.0),
        ("a branch's top", Vec3::new(0.12, 0.05, 3.0), 0.3),
    ] {
        let mut bench = launched(
            &record,
            Vec3::new(aside, top + wings.feet + 2.0, 10.0),
            FlightMode::Glide,
            wings.trim_pitch(flight.trim_speed.0),
            velocity,
        );
        with_top(&mut bench, top, 0.0, 0.0, half);
        let modes = glide_in(&mut bench, 5.0);
        assert!(
            modes.starts_with(&[FlightMode::Glide, FlightMode::Flare, FlightMode::Land]),
            "{name}: {modes:?}"
        );
        assert_eq!(bench.flight().mode(), FlightMode::Ground, "{name}");
        let at = bench.position();
        assert!(
            (bench.underside() - top).abs() < 0.05,
            "{name}: stands at {} over a top at {top}",
            bench.underside()
        );
        assert!(
            at.x.abs() < half.x + wings.capture && at.z.abs() < half.z,
            "{name}: off it, at {at}"
        );
        assert!(
            bench.velocity().length() < 0.1,
            "{name}: {}",
            bench.velocity()
        );
        let upright = bench.rotation() * Vec3::Y;
        assert!(upright.y > 0.999, "{name}: standing tilted, up {upright}");
    }
}

/// **A flare tips a bird's chassis up and leaves a griffin's level** (#2132), and a
/// person's: the engine rears a flier on four legs itself, about its hips. With the
/// bird's 55 degrees about the capsule's middle on top of that, a landing
/// dragon went into the ground behind. Every flier glides in at its own trim
/// and ends on its feet.
#[test]
fn a_flare_leaves_a_griffin_and_a_person_level() {
    use crate::pds::avatar::locomotion::worn_flier;
    let (mut level, mut tipped) = (0, 0);
    for (name, record) in winged_bodies() {
        let by = worn_flier(&record).expect("it flies");
        if by == Flier::Insect {
            // It hangs there and comes down only when it is told to.
            continue;
        }
        let (flight, wings) = params(&record);
        let mut bench = launched(
            &record,
            Vec3::Y * (wings.feet + 3.0),
            FlightMode::Glide,
            wings.trim_pitch(flight.trim_speed.0),
            Vec3::new(0.0, -flight.trim_sink(), -flight.trim_speed.0),
        );
        let (mut before, mut most, mut flares) = (0.0_f32, f32::MIN, 0);
        fly(&mut bench, 12.0, |bench| {
            let pitch = bench.flight().attitude().1;
            if bench.flight().mode() == FlightMode::Flare {
                flares += 1;
                most = most.max(pitch - before.max(0.0));
            } else {
                before = pitch;
            }
        });
        assert!(flares > 5, "{name}: flared {flares} steps");
        assert_eq!(bench.flight().mode(), FlightMode::Ground, "{name}");
        if by.rears() {
            level += 1;
            assert!(most < 1e-3, "{name}: its chassis tipped {most} rad up");
        } else {
            tipped += 1;
            assert!(most > 0.35, "{name}: its flare tipped it only {most} rad");
        }
    }
    assert!(level >= 5 && tipped >= 20, "{level} level, {tipped} tipped");
}

/// **The flare begins by time to contact, not by distance** (#1861): a slow
/// glide and a steep dive onto the same ground both flare with contact about
/// [`FLARE_TAU_S`] away - the dive from three times the height.
#[test]
fn the_flare_starts_by_time_to_contact() {
    let record = bird();
    let (flight, wings) = params(&record);
    let mut onsets = vec![];
    for (up, pitch, velocity, keys) in [
        (
            6.0,
            wings.trim_pitch(flight.trim_speed.0),
            Vec3::new(0.0, -flight.trim_sink(), -flight.trim_speed.0),
            vec![],
        ),
        (12.0, -0.6, Vec3::new(0.0, -5.0, -7.0), vec![KeyCode::KeyW]),
    ] {
        let mut bench = launched(
            &record,
            Vec3::new(0.0, up, 100.0),
            FlightMode::Glide,
            pitch,
            velocity,
        );
        bench.hold(&keys);
        let mut before = (feet_over_floor(&bench, &wings), bench.velocity());
        let mut onset = None;
        fly(&mut bench, 8.0, |bench| {
            if onset.is_none() && bench.flight().mode() == FlightMode::Flare {
                onset = Some(before);
            }
            before = (feet_over_floor(bench, &wings), bench.velocity());
        });
        let (height, moving) = onset.expect("it never flared");
        onsets.push((height, height / -moving.y));
    }
    for (height, tau) in &onsets {
        assert!(
            (tau - FLARE_TAU_S).abs() < 0.04,
            "flared {tau} s from contact, {height} m up: {onsets:?}"
        );
    }
    assert!(
        onsets[1].0 > 2.5 * onsets[0].0,
        "the dive flared no higher than the glide: {onsets:?}"
    );
}

/// **Shift folds the wings and dives** (#1861): the nose goes down, the bird
/// gathers speed far past its trim, and let go it opens and glides again.
#[test]
fn shift_folds_the_wings_and_dives() {
    let record = bird();
    let (flight, wings) = params(&record);
    let mut bench = launched(
        &record,
        Vec3::new(0.0, 150.0, 0.0),
        FlightMode::Glide,
        wings.trim_pitch(flight.trim_speed.0),
        Vec3::new(0.0, -1.3, -6.5),
    );
    bench.hold(&[KeyCode::ShiftLeft]);
    fly(&mut bench, 2.0, |bench| {
        assert_eq!(bench.flight().mode(), FlightMode::Dive);
    });
    assert!(bench.flight().attitude().1 < -0.9);
    let speed = bench.velocity().length();
    assert!(
        speed > 2.0 * flight.trim_speed.0,
        "dived only to {speed} m/s"
    );
    bench.hold(&[]);
    bench.step();
    assert_eq!(bench.flight().mode(), FlightMode::Glide);
}

/// **A body walking off a ledge opens its wings** (#1861), and a body whose
/// record has no flight walks off it and falls as a person does.
#[test]
fn a_ledge_opens_the_wings() {
    let record = bird();
    let mut bench = FlightBench::new(&record, Vec3::new(0.0, 30.0, 0.0));
    fly(&mut bench, 0.5, |_| {});
    assert_eq!(bench.flight().mode(), FlightMode::Glide);

    let mut walker = record.clone();
    let LocomotionConfig::Humanoid(p) = &mut walker.locomotion else {
        panic!("on foot");
    };
    p.flight = None;
    let mut bench = FlightBench::new(&walker, Vec3::new(0.0, 30.0, 0.0));
    bench.hold(&[KeyCode::Space]);
    bench.tap();
    fly(&mut bench, 1.0, |bench| {
        assert_eq!(bench.flight().mode(), FlightMode::Ground);
    });
    // Falling a second, through its record's linear damping.
    assert!(bench.velocity().y < -8.0, "{}", bench.velocity());
}

/// **Wings taken off in the air let a person down on their feet, and wings put
/// on give them their flight at once**: an angel diving from a height, whose
/// body is edited to one without wings, is upright on its feet from the next
/// step, falls as anybody does, and stands on the ground - and does not take off
/// on Space, but jumps. Wearing its wings again, the same key takes it off.
#[test]
fn a_person_who_takes_their_wings_off_comes_down_on_their_feet() {
    use crate::pds::avatar::locomotion::{fitted_record, winged_person};
    let angel = fitted_record(winged_person("angel", 1.75));
    let bare = fitted_record(winged_person(symbios_avatar::extras::NONE, 1.75));
    let (_, wings) = params(&angel);
    let LocomotionConfig::Humanoid(p) = &bare.locomotion else {
        panic!("on foot");
    };
    assert!(!p.flies(), "the premise: nobody flies without wings");
    // What an edit does within a preset: the chassis stays the one it was.
    let edited = |bench: &mut FlightBench, record: &AvatarRecord| {
        let live = LiveAvatarRecord(record.clone());
        bench.world_mut().insert_resource(live);
    };

    let mut bench = launched(
        &angel,
        Vec3::new(0.0, 40.0, 0.0),
        FlightMode::Glide,
        0.0,
        Vec3::new(0.0, -1.0, -wings.trim),
    );
    bench.hold(&[KeyCode::ShiftLeft]);
    fly(&mut bench, 0.7, |_| {});
    assert_eq!(bench.flight().mode(), FlightMode::Dive);
    let nose = (bench.rotation() * Vec3::NEG_Z).y;
    assert!(nose < -0.5, "the premise: head down, at {nose}");

    bench.hold(&[]);
    edited(&mut bench, &bare);
    bench.step();
    assert_eq!(bench.flight().mode(), FlightMode::Ground);
    fly(&mut bench, 5.0, |bench| {
        let up = (bench.rotation() * Vec3::Y).y;
        assert!(up > 0.99, "it stands {up} up");
    });
    assert!(bench.underside().abs() < 0.05, "{}", bench.underside());
    bench.tap();
    bench.step();
    assert_eq!(bench.flight().mode(), FlightMode::Ground);
    assert!(bench.velocity().y > 1.0, "it jumps: {}", bench.velocity());
    fly(&mut bench, 2.0, |_| {});

    edited(&mut bench, &angel);
    fly(&mut bench, 0.5, |_| {});
    assert!(bench.underside().abs() < 0.05, "{}", bench.underside());
    bench.tap();
    bench.step();
    assert_eq!(bench.flight().mode(), FlightMode::Takeoff);
}

/// **A body without flight jumps on Space, as it always did** (#1861).
#[test]
fn a_body_without_flight_jumps() {
    let mut walker = bird();
    let LocomotionConfig::Humanoid(p) = &mut walker.locomotion else {
        panic!("on foot");
    };
    p.flight = None;
    let jump = p.jump_impulse.0 / p.mass.0;
    let mut bench = FlightBench::set_down(&walker, 0.0, 0.0);
    fly(&mut bench, 0.5, |_| {});
    bench.tap();
    bench.step();
    assert_eq!(bench.flight().mode(), FlightMode::Ground);
    assert!(
        (bench.velocity().y - (jump - 9.81 / BENCH_HZ as f32)).abs() < 0.1,
        "{} against a jump of {jump}",
        bench.velocity().y
    );
}

/// **The modes' wire codes are append-only** (#1861): a peer reads a mode by
/// its code, so each keeps the one it shipped with, and a code past the last
/// is one this build does not know.
#[test]
fn the_modes_wire_codes_are_pinned() {
    let codes: Vec<(u8, &str)> = FlightMode::ALL
        .iter()
        .map(|mode| (mode.wire(), mode.word()))
        .collect();
    assert_eq!(
        codes,
        [
            (0, "ground"),
            (1, "takeoff"),
            (2, "flap"),
            (3, "glide"),
            (4, "dive"),
            (5, "flare"),
            (6, "land"),
        ]
    );
    for mode in FlightMode::ALL {
        assert_eq!(FlightMode::from_wire(mode.wire()), Some(mode));
    }
    assert_eq!(FlightMode::from_wire(7), None);
    let message = crate::protocol::OverlandsMessage::Flight {
        mode: FlightMode::Glide.wire(),
    };
    let bytes = message.to_chunk_bytes().expect("serializes");
    assert!(matches!(
        crate::protocol::OverlandsMessage::from_chunk_bytes(&bytes),
        Some(crate::protocol::OverlandsMessage::Flight { mode: 3 })
    ));
}

/// **The physics holds every rotation while the flight writes it, and gives
/// a lying body its turn back on its feet** (#1861): the locks follow the
/// mode through `sync_chassis`, not only the record.
#[test]
fn the_locks_follow_the_mode() {
    let record = bird();
    let mut bench = FlightBench::set_down(&record, 0.0, 0.0);
    fly(&mut bench, 0.3, |_| {});
    bench.hold(&[KeyCode::Space]);
    bench.tap();
    fly(&mut bench, 0.3, |_| {});
    let locked = bench
        .world_mut()
        .query_filtered::<&LockedAxes, With<LocalPlayer>>()
        .single(bench.world_mut())
        .expect("locked")
        .to_bits();
    let all = LockedAxes::new()
        .lock_rotation_x()
        .lock_rotation_y()
        .lock_rotation_z()
        .to_bits();
    assert_eq!(locked, all);

    // A beast lying along its capsule, given wings: level on its feet, held
    // whole in the air.
    let mut beast = record.clone();
    let LocomotionConfig::Humanoid(p) = &mut beast.locomotion else {
        panic!("on foot");
    };
    p.shape = crate::pds::avatar::OnFootShape::Lying {
        height: Fp(0.5),
        ahead: Fp(0.0),
    };
    let level = LockedAxes::new()
        .lock_rotation_x()
        .lock_rotation_z()
        .to_bits();
    let locks = |bench: &mut FlightBench| {
        let world = bench.world_mut();
        world
            .query_filtered::<&LockedAxes, With<LocalPlayer>>()
            .single(world)
            .expect("locked")
            .to_bits()
    };
    let mut bench = FlightBench::set_down(&beast, 0.0, 0.0);
    fly(&mut bench, 0.3, |_| {});
    assert_eq!(locks(&mut bench), level, "on its feet");
    bench.hold(&[KeyCode::Space]);
    bench.tap();
    fly(&mut bench, 0.3, |_| {});
    assert!(bench.flight().mode().airborne());
    assert_eq!(locks(&mut bench), all, "in the air");
    bench.hold(&[]);
    fly(&mut bench, 4.0, |_| {});
    assert_eq!(bench.flight().mode(), FlightMode::Ground);
    assert_eq!(locks(&mut bench), level, "back on its feet");
}

/// **The model is a pure step** (#1861): no physics is needed to read what a
/// mode does with its keys, and a hands-off glide's nose is the polar's
/// glide angle at its trim speed.
#[test]
fn the_hands_off_nose_is_the_polars() {
    let (flight, wings) = params(&bird());
    let glide = -(1.0 / flight.glide_ratio.0).asin();
    assert!((wings.trim_pitch(flight.trim_speed.0) - glide).abs() < 1e-6);
    assert!(wings.trim_pitch(0.5 * flight.trim_speed.0) < glide);
    assert!(wings.trim_pitch(1.5 * flight.trim_speed.0) > glide);
    // On its feet with no press, the walk moves it.
    let standing = Reading {
        position: Vec3::ZERO,
        velocity: Vec3::ZERO,
        facing: 1.0,
        on_ground: true,
        resting: true,
        approach: None,
        in_water: false,
        gravity: 9.81,
    };
    let (next, moved) =
        Flight::default().stepped(&wings, FlightKeys::default(), standing, 1.0 / 64.0);
    assert_eq!((next.mode(), moved), (FlightMode::Ground, None));
    // Into water from the air, it swims.
    let (next, moved) = Flight {
        mode: FlightMode::Glide,
        ..Flight::default()
    }
    .stepped(
        &wings,
        FlightKeys::default(),
        Reading {
            in_water: true,
            on_ground: false,
            resting: false,
            ..standing
        },
        1.0 / 64.0,
    );
    assert_eq!((next.mode(), moved), (FlightMode::Ground, None));
}

/// `record` set down on the bench floor and stood half a second, then taken
/// off: the lowest its collider reaches in the pose the flight writes on the
/// take-off's step, before avian moves it (m over the floor), and the nose
/// the flight set on that step (radians).
fn take_off(record: &AvatarRecord) -> (f32, f32) {
    let mut bench = FlightBench::set_down(record, 0.0, 0.0);
    fly(&mut bench, 0.5, |_| {});
    assert_eq!(
        bench.flight().mode(),
        FlightMode::Ground,
        "the premise: it stands"
    );
    bench.hold(&[KeyCode::Space]);
    bench.tap();
    let mut lowest = f32::NAN;
    bench.step_reading(|world| {
        let mut bodies =
            world.query_filtered::<(&Collider, &Position, &Rotation), With<LocalPlayer>>();
        let (collider, position, rotation) = bodies.single(world).expect("one body");
        lowest = collider.aabb(position.0, rotation.0, 0.0).min.y;
    });
    assert_eq!(
        bench.flight().mode(),
        FlightMode::Takeoff,
        "the premise: it leapt"
    );
    (lowest, bench.flight().attitude().1)
}

/// **A lying winged body takes off without its tail in the ground** (#1877):
/// its nose eases up at its pitch rate from level rather than being set to
/// the take-off's 20 degrees on the leap's step, which - turned about the
/// capsule's middle - wrote a bat's and a glider's tail into the ground it
/// leapt from. The pose the take-off step writes reaches no lower than the
/// body stood.
#[test]
fn a_lying_winged_body_takes_off_without_its_tail_in_the_ground() {
    use crate::pds::avatar::locomotion::{default_winged, fitted_record};
    use symbios_avatar::WingedFamily;
    for family in [WingedFamily::Bat, WingedFamily::Glider] {
        let record = fitted_record(default_winged(family));
        let LocomotionConfig::Humanoid(p) = &record.locomotion else {
            panic!("on foot");
        };
        assert!(
            p.is_lying(),
            "the premise: a {family:?} lies along its capsule"
        );
        let (lowest, pitch) = take_off(&record);
        assert_eq!(pitch, 0.0, "{family:?}: its nose set up at once");
        assert!(
            lowest > -0.002,
            "{family:?}: its take-off wrote it {:.1} mm into the ground",
            -lowest * 1000.0
        );
    }
}

/// **A bat flies: it takes off and climbs on its flap key** (#1877): its
/// beat pushes as hard a second as `for_height` sizes it to, at the engine's
/// slower wingbeat. Pushed only as hard a beat, a bat's leap fell back before
/// its stall speed and it beat along the ground, climbing nothing in three
/// seconds.
#[test]
fn a_bat_takes_off_and_climbs() {
    use crate::pds::avatar::locomotion::{default_winged, fitted_record};
    let record = fitted_record(default_winged(symbios_avatar::WingedFamily::Bat));
    let (climb, speed, ..) = flies(&record);
    assert!(
        climb > 0.5 && speed > 3.0,
        "climbed {climb:.2} m/s at {speed:.2} m/s with the flap key held"
    );
}

/// **Every other body takes off as the prototype did** (#1877): the stand-in
/// bird, a bird-led rigged body standing in its upright capsule, and a beast
/// wearing a flight section set the take-off's nose at once.
#[test]
fn every_other_body_sets_its_take_off_nose_at_once() {
    use crate::pds::avatar::locomotion::{default_winged, fitted_record};
    use crate::vehicles::beast_record;
    let mut beast = beast_record(crate::pds::avatar::locomotion::Beast::Dog);
    if let LocomotionConfig::Humanoid(p) = &mut beast.locomotion {
        p.flight = Some(FlightParams::default());
    }
    for (name, record) in [
        ("the stand-in bird", bird()),
        (
            "a bird",
            fitted_record(default_winged(symbios_avatar::WingedFamily::Bird)),
        ),
        ("a beast", beast),
    ] {
        let (_, pitch) = take_off(&record);
        assert_eq!(pitch, TAKEOFF_PITCH, "{name}");
    }
}

/// **A lying winged body is righted over the whole landing** (#1877, the W6
/// end review): righted at three times its pitch rate, a bat or a glider
/// turned about 8.5 degrees a frame, which a body lying along the chassis
/// shows as about 100 mm a frame at its ends. Shared over what is left of
/// [`LAND_S`], a touch-down tilt turns no more a frame than that tilt over the
/// landing's frames, and none is left for `set_down` to zero; every other body
/// is righted as before.
#[test]
fn a_lying_winged_body_is_righted_over_the_whole_landing() {
    let (_, upright) = params(&bird());
    let dt = 1.0 / 60.0;
    let touched = Reading {
        position: Vec3::ZERO,
        velocity: Vec3::ZERO,
        facing: 0.0,
        on_ground: true,
        resting: true,
        approach: None,
        in_water: false,
        gravity: 9.81,
    };
    let (pitch0, bank0) = (0.87_f32, -0.4_f32);
    // Every frame's (pitch, bank) from touch-down until it is set down; the
    // last is set_down's.
    let land = |wings: &Wings| {
        let mut flight = Flight::default();
        flight.enter(FlightMode::Land);
        flight.pitch = pitch0;
        flight.bank = bank0;
        let mut attitudes = vec![(flight.pitch, flight.bank)];
        while flight.mode() == FlightMode::Land {
            assert!(attitudes.len() < 120, "never set down");
            flight = flight.stepped(wings, FlightKeys::default(), touched, dt).0;
            attitudes.push((flight.pitch, flight.bank));
        }
        attitudes
    };
    let turns = |attitudes: &[(f32, f32)]| -> Vec<f32> {
        attitudes
            .windows(2)
            .map(|w| (w[1].0 - w[0].0).abs().max((w[1].1 - w[0].1).abs()))
            .collect()
    };

    let lying = land(&upright.eases(true));
    let share = pitch0.abs().max(bank0.abs()) * dt / LAND_S;
    let worst = turns(&lying).into_iter().fold(0.0_f32, f32::max);
    assert!(
        worst <= share * 1.08 + 1e-5,
        "a lying body turned {:.2} degrees in a frame, against its tilt over the landing's {:.2}",
        worst.to_degrees(),
        share.to_degrees()
    );
    let before = lying[lying.len() - 2];
    assert!(
        before.0.abs() < 1e-3 && before.1.abs() < 1e-3,
        "a lying body still tilted ({:.2}, {:.2}) degrees as it was set down",
        before.0.to_degrees(),
        before.1.to_degrees()
    );

    // An upright body keeps three times its pitch rate, frame for frame.
    let step = 3.0 * upright.pitch_rate.max(upright.roll_rate) * dt;
    for (i, w) in land(&upright).windows(2).enumerate() {
        let expected = (toward(w[0].0, 0.0, step), toward(w[0].1, 0.0, step));
        let set_down = w[1] == (0.0, 0.0);
        assert!(
            set_down || w[1] == expected,
            "frame {i}: an upright body righted to {:?}, not {expected:?}",
            w[1]
        );
    }
}

/// How `record` flies on the bench: a take-off and three seconds of the
/// flap key - its climb (m/s) and its speed (m/s) - then four seconds hands
/// off, the last two read - its glide's speed and sink (m/s) - and the mode
/// it ends in.
fn flies(record: &AvatarRecord) -> (f32, f32, f32, f32, FlightMode) {
    let mut bench = FlightBench::set_down(record, 0.0, 0.0);
    fly(&mut bench, 0.5, |_| {});
    let start = bench.position();
    bench.hold(&[KeyCode::Space]);
    bench.tap();
    let mut highest = start.y;
    fly(&mut bench, 3.0, |bench| {
        highest = highest.max(bench.position().y)
    });
    let climb = (bench.position().y - start.y) / 3.0;
    let flapping = bench.velocity().length();
    bench.hold(&[]);
    fly(&mut bench, 2.0, |_| {});
    let from = bench.position();
    fly(&mut bench, 2.0, |_| {});
    let glide = (bench.position() - from) / 2.0;
    (
        climb,
        flapping,
        glide.with_y(0.0).length(),
        -glide.y,
        bench.flight().mode(),
    )
}

/// Every winged body the fit is asked of (#1877): one of each species that
/// flies, fitted as the editor fits it.
fn winged_bodies() -> Vec<(String, AvatarRecord)> {
    use crate::pds::avatar::locomotion::{every_flier, fitted_record};
    let fitted = |(name, body): (&str, _)| (name.to_string(), fitted_record(body));
    every_flier().into_iter().map(fitted).collect()
}

/// `record` set down on the bench floor and taken off with one press of its
/// key, nothing held, and flown until it is on its feet again - six seconds
/// at most: the highest its feet rose (m), how far it went (m), and whether
/// it glided on the way.
fn leaps(record: &AvatarRecord) -> (f32, f32, bool) {
    let (_, wings) = params(record);
    let mut bench = FlightBench::set_down(record, 0.0, 0.0);
    fly(&mut bench, 0.5, |_| {});
    let start = bench.position();
    bench.hold(&[]);
    bench.tap();
    bench.step();
    assert_eq!(
        bench.flight().mode(),
        FlightMode::Takeoff,
        "the premise: it leapt"
    );
    let (mut apex, mut glided) = (0.0f32, false);
    for _ in 0..(6.0 * BENCH_HZ) as usize {
        bench.step();
        apex = apex.max(feet_over_floor(&bench, &wings) - (start.y - wings.feet));
        glided |= bench.flight().mode() == FlightMode::Glide;
        if bench.flight().mode() == FlightMode::Ground {
            break;
        }
    }
    (
        apex,
        (bench.position() - start).with_y(0.0).length(),
        glided,
    )
}

/// **A body that cannot flap leaps strongly into a glide** (#1877, the
/// owner's decision on #1859: "the glider glide-only with a strong leap"):
/// from level ground the default glider and every cross a glider leads leap
/// over a metre, glide, and come down metres off. Its take-off is twice what
/// its stand gives a flapper, on top of the prototype's own glider's leap.
/// With a flapper's take-off a glider leapt 0.35 m and was down 0.61 s
/// later, never gliding.
#[test]
fn a_body_that_cannot_flap_leaps_strongly_into_a_glide() {
    let mut gliders = 0;
    for (name, record) in winged_bodies() {
        let (flight, _) = params(&record);
        if flight.can_flap() {
            continue;
        }
        gliders += 1;
        let (apex, went, glided) = leaps(&record);
        assert!(
            glided && apex > 1.0 && went > 3.0,
            "{name}: leapt {apex:.2} m and came down {went:.2} m off, gliding {glided}"
        );
    }
    assert!(gliders > 0, "the premise: a body that cannot flap");
}

/// **Every winged body that may flap clears its stall and climbs** (#1877):
/// one of each species that flaps at all - at or over
/// [`FlightParams::MIN_FLAP_POWER`] - climbs at least 0.8 m/s over three
/// seconds of its key from a take-off on level ground, flying faster than its
/// stall. A weak flapper's beat pushes as hard as a bat's power does and
/// tires it sooner.
#[test]
fn every_winged_body_that_flaps_clears_its_stall_and_climbs() {
    let (mut flappers, mut wrong) = (0, Vec::new());
    for (name, record) in winged_bodies() {
        let (flight, _) = params(&record);
        if !flight.can_flap() {
            continue;
        }
        flappers += 1;
        let (climb, speed, ..) = flies(&record);
        let says = format!(
            "{name} (power {:.2}): climbed {climb:.2} m/s at {speed:.2} m/s against a {:.2} stall",
            flight.flight_power.0, flight.stall_speed.0
        );
        println!("{says}");
        if climb < 0.8 || speed <= flight.stall_speed.0 {
            wrong.push(says);
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    assert!(flappers >= 12, "the premise: {flappers} bodies that flap");
}

/// **Probe, not a gate** (#1877): how every winged body flies, one of each
/// species, as its fit sizes it: its flight
/// section, its climb and speed over three seconds of the flap key, its
/// glide hands off, and the leap of a take-off with nothing held. Prints a
/// table.
#[test]
#[ignore = "a probe: prints how the winged fits fly"]
fn probe_how_the_winged_fits_fly() {
    for (name, record) in winged_bodies() {
        let LocomotionConfig::Humanoid(p) = &record.locomotion else {
            panic!("on foot");
        };
        let f = p.flight.clone().expect("a winged fit flies");
        let (climb, flapping, speed, sink, ends) = flies(&record);
        let (apex, went, glided) = leaps(&record);
        println!(
            "{name}: {} power {:.2} trim {:.2} stall {:.2} beat {:.2} at {:.2} Hz, takeoff {:.2} | \
             climb {climb:.2} m/s at {flapping:.2}; glide {speed:.2} sinking {sink:.2}, ends {ends:?} | \
             leap apex {apex:.2} went {went:.2} glided {glided}",
            if p.is_lying() { "lying" } else { "upright" },
            f.flight_power.0,
            f.trim_speed.0,
            f.stall_speed.0,
            f.beat_speed.0,
            f.wingbeat_rate.0,
            f.takeoff_speed.0,
        );
    }
}

/// The flappers the game seeds (#1888): the default owl and bat, the smallest
/// bird and the largest, each as small, as usual and as large as they come,
/// fitted as the editor fits them.
fn seeded_flappers() -> Vec<(String, AvatarRecord)> {
    use crate::pds::avatar::locomotion::{at_size, every_flier, fitted_record};
    let flappers = every_flier().into_iter();
    let of_all = ["eagle owl", "fruit bat", "songbird", "swan", "griffin"];
    let these = flappers.filter(|(name, _)| of_all.contains(name));
    these
        .flat_map(|(name, body)| {
            [("a small", -1.0), ("a", 0.0), ("a large", 1.0)].map(|(which, size)| {
                let body = at_size(body.clone(), size);
                (format!("{which} {name}"), fitted_record(body))
            })
        })
        .collect()
}

/// `wings` beating with the flap key held, high over nothing at its trim
/// speed, through the pure model at the game's fixed step - from a full
/// stamina until it is spent, or `seconds` at most: when each beat came
/// (s), and when it was spent, if it was.
fn beats_held(wings: &Wings, seconds: f32) -> (Vec<f32>, Option<f32>) {
    const STEP: f32 = 1.0 / BENCH_HZ as f32;
    let mut flight = Flight {
        mode: FlightMode::Flap,
        pitch: 0.1,
        ..Flight::default()
    };
    let keys = FlightKeys {
        held: true,
        ..FlightKeys::default()
    };
    let mut velocity = Vec3::NEG_Z * wings.trim;
    let mut beats = Vec::new();
    for step in 0..(seconds / STEP).round() as usize {
        let now = Reading {
            position: Vec3::Y * 500.0,
            velocity,
            facing: 0.0,
            on_ground: false,
            resting: false,
            approach: None,
            in_water: false,
            gravity: 9.81,
        };
        let (next, moved) = flight.stepped(wings, keys, now, STEP);
        let at = (step + 1) as f32 * STEP;
        if next.beats() != flight.beats() {
            beats.push(at);
        }
        if next.exhausted {
            return (beats, Some(at));
        }
        flight = next;
        velocity = moved.unwrap_or(velocity) - Vec3::Y * 9.81 * STEP;
    }
    (beats, None)
}

/// The beats a second `beats` (their times, s) came at, first to last.
fn delivered(beats: &[f32]) -> f32 {
    (beats.len() - 1) as f32 / (beats[beats.len() - 1] - beats[0])
}

/// **Probe, not a gate** (#1888): the feel table - each seeded flapper on the
/// bench through the game's own systems and avian, flapping with its key
/// held from its trim speed and a full stamina until it is spent: the beats
/// a second its record promises and the bench delivered, how many beats a
/// full stamina held and how long it took to spend them, how fast it climbed
/// meanwhile and how much height it held over them.
#[test]
#[ignore = "a probe: prints the feel table of the seeded flappers"]
fn probe_the_flappers_feel_table() {
    println!(
        "| body | power | promised /s | delivered /s | beats a stamina | s to empty | climb m/s | height over the stamina m |"
    );
    for (name, record) in seeded_flappers() {
        let (flight, wings) = params(&record);
        let mut bench = launched(
            &record,
            Vec3::new(0.0, 300.0, 0.0),
            FlightMode::Flap,
            0.1,
            Vec3::NEG_Z * wings.trim,
        );
        bench.hold(&[KeyCode::Space]);
        let start = bench.position().y;
        let mut beats = Vec::new();
        let mut was = bench.flight().beats();
        let mut spent = None;
        let mut steps = 0;
        while spent.is_none() && steps < (30.0 * BENCH_HZ) as usize {
            bench.step();
            steps += 1;
            let now = bench.flight();
            if now.beats() != was {
                beats.push(bench.elapsed() as f32);
                was = now.beats();
            }
            if now.exhausted {
                spent = Some((bench.elapsed() as f32, bench.position().y));
            }
        }
        let (seconds, height) = spent.expect("a held key spends its stamina");
        let t0 = beats[0] - 1.0 / BENCH_HZ as f32;
        println!(
            "| {name} | {:.2} | {:.2} | {:.2} | {} | {:.2} | {:.2} | {:+.2} |",
            flight.flight_power.0,
            flight.wingbeat_rate.0,
            delivered(&beats),
            beats.len(),
            seconds - t0,
            (height - start) / (seconds - t0),
            height - start,
        );
    }
}

/// `record` with a stamina of `beats` full-power beats.
fn with_stamina(record: &AvatarRecord, beats: f32) -> AvatarRecord {
    let mut record = record.clone();
    let LocomotionConfig::Humanoid(p) = &mut record.locomotion else {
        panic!("on foot");
    };
    p.flight.as_mut().expect("a flight").stamina_beats = Fp(beats);
    record.sanitize();
    record
}

/// **A held key beats at its record's rate** (#1888): birds and bats of
/// several sizes, small, their own and large, and the stand-in bird at
/// 12 and at the fastest a record may beat ([`FlightParams::FASTEST_WINGBEAT`]),
/// each given a stamina it does not spend in eight seconds, beat within 1 %
/// of their record's wingbeat over those eight seconds. Beating at most once
/// a fixed step and starting each beat's period afresh at the step it came
/// in, a body delivered 64 / ceil(64 x period) beats a second: every rate
/// from about 21.4 to 32 beat 21.33 (the 5 cm owl's 24.21 at 88 %), and
/// 12 beat 10.67.
#[test]
fn a_held_key_beats_at_the_records_rate() {
    let mut bodies = seeded_flappers();
    for rate in [12.0, FlightParams::FASTEST_WINGBEAT] {
        bodies.push((
            format!("the stand-in bird at {rate}"),
            bird_flying(|f| f.wingbeat_rate = Fp(rate)),
        ));
    }
    let mut fast = 0;
    for (name, record) in &bodies {
        let (flight, wings) = params(&with_stamina(record, 500.0));
        assert!(flight.can_flap(), "the premise: {name} flaps");
        let (beats, spent) = beats_held(&wings, 8.0);
        assert!(spent.is_none(), "the premise: {name} spent its stamina");
        let rate = flight.wingbeat_rate.0;
        let got = delivered(&beats);
        fast += usize::from(rate > 21.4);
        assert!(
            (got / rate - 1.0).abs() < 0.01,
            "{name}: beat {got:.3} a second, its record {rate:.3}"
        );
    }
    assert!(fast >= 1, "the premise: a body beating over 21.4 a second");
}

/// **A full stamina holds its record's beats, at full power** (#1888): a
/// flapper spends `stamina_beats x flight_power` beats - the whole ones - from
/// a full stamina, and nothing comes back while it beats, so its key held
/// empties it in that many of its wingbeat's periods, whatever its rate: the
/// 5 cm owl's 24 beats in about a second, the bat's 16 in about six. Every
/// seeded flapper, and the stand-in bird at 7 beats a second and 48 beats a
/// stamina - spent within two fixed steps after the beats over the rate.
#[test]
fn a_full_stamina_holds_its_records_beats() {
    let mut bodies = seeded_flappers();
    bodies.push((
        "the stand-in bird at 7 a second, 48 a stamina".into(),
        bird_flying(|f| {
            f.wingbeat_rate = Fp(7.0);
            f.stamina_beats = Fp(48.0);
        }),
    ));
    for (name, record) in bodies {
        let (flight, wings) = params(&record);
        let held = (flight.stamina_beats.0 * flight.flight_power.0 + 1e-3).floor() as usize;
        let (beats, spent) = beats_held(&wings, 60.0);
        let spent = spent.unwrap_or_else(|| panic!("{name}: never spent"));
        assert_eq!(
            beats.len(),
            held,
            "{name}: a full stamina of {} beats at power {} held {}",
            flight.stamina_beats.0,
            flight.flight_power.0,
            beats.len()
        );
        // The first beat comes on the first step, and the spending is found
        // on the step the beat after the last falls due in.
        let periods = held as f32 / flight.wingbeat_rate.0;
        assert!(
            (periods..=periods + 2.0 / BENCH_HZ as f32).contains(&spent),
            "{name}: spent in {spent:.3} s, {held} beats at {:.2} a second {periods:.3} s",
            flight.wingbeat_rate.0
        );
    }
}

/// One approach to a slope's foot, rolled: how the ground lies, where the
/// flier is aimed, how it comes in, and what its keeper holds, then and once
/// it is down.
#[derive(Clone, Debug)]
struct Approaching {
    steep: f32,
    rough: f32,
    aim: f32,
    heading: f32,
    pitch: f32,
    speed: f32,
    mode: FlightMode,
    keys: [&'static [KeyCode]; 3],
    held: [f32; 2],
}

/// A number in the unit interval out of `n`, well mixed.
fn unit(n: u32) -> f32 {
    let n = (n ^ (n >> 16)).wrapping_mul(0x85eb_ca6b);
    let n = (n ^ (n >> 13)).wrapping_mul(0xc2b2_ae35);
    ((n ^ (n >> 16)) >> 8) as f32 / (1u32 << 24) as f32
}

impl Approaching {
    fn rolled(n: u32) -> Self {
        const HELD: [&[KeyCode]; 8] = [
            &[],
            &[KeyCode::ShiftLeft],
            &[KeyCode::KeyW],
            &[KeyCode::ShiftLeft, KeyCode::KeyW],
            &[KeyCode::ShiftLeft, KeyCode::KeyW],
            &[KeyCode::KeyS],
            &[KeyCode::Space],
            &[KeyCode::ShiftLeft, KeyCode::KeyA],
        ];
        let at = |axis: u32| unit(n.wrapping_mul(0x9e37_79b9) ^ axis.wrapping_mul(0x85eb_ca6b));
        let held = |axis| HELD[(at(axis) * HELD.len() as f32) as usize];
        let dive = at(5) < 0.5;
        Self {
            steep: 25.0 + 63.0 * at(0),
            rough: (at(10) - 0.4).max(0.0) * 1.5,
            aim: -8.0 - 6.0 * at(1),
            heading: (at(2) - 0.5) * std::f32::consts::TAU * at(11),
            pitch: if dive { DIVE_PITCH } else { -0.6 * at(3) },
            speed: 6.0 + 12.0 * at(4),
            mode: if dive {
                FlightMode::Dive
            } else {
                FlightMode::Glide
            },
            keys: [held(6), held(7), held(8)],
            held: [0.3 + 1.7 * at(9), 0.3 + 1.7 * at(12)],
        }
    }

    /// The ground: flat, then a wall up to a table, rough all over, read as its
    /// cells lie, a metre across.
    fn height(&self) -> impl Fn(Vec2) -> f32 + Copy + use<> {
        let rise = self.steep.to_radians().tan();
        let rough = self.rough;
        let sample = move |x: f32, z: f32| {
            let cell = (x as i32 as u32).wrapping_mul(0x9e37_79b9)
                ^ (z as i32 as u32).wrapping_mul(0xc2b2_ae35);
            (rise * (-10.0 - z)).clamp(0.0, 40.0) + rough * unit(cell)
        };
        move |at: Vec2| {
            let (near, over) = (at.floor(), at - at.floor());
            let along = |z: f32| sample(near.x, z).lerp(sample(near.x + 1.0, z), over.x);
            along(near.y).lerp(along(near.y + 1.0), over.y)
        }
    }

    /// Flown for five seconds by `record`: how far its capsule's core went under
    /// the ground (m), nothing where it never did.
    fn sank(&self, record: &AvatarRecord) -> f32 {
        let LocomotionConfig::Humanoid(p) = &record.locomotion else {
            panic!("a flier walks on foot");
        };
        let axis = if p.is_lying() { Vec3::Z } else { Vec3::Y };
        let half = p.capsule_length.0 * 0.5;
        let height = self.height();
        let flight = Flight {
            mode: self.mode,
            pitch: self.pitch,
            heading: self.heading,
            ..Flight::default()
        };
        let ahead = flight.nose();
        let foot = Vec3::new(0.0, height(Vec2::new(0.0, self.aim)), self.aim);
        // Far enough over it to be clear of the hill it may come over.
        let mut start = foot - ahead * 9.0;
        for beside in [-2.0, -1.0, 0.0, 1.0, 2.0] {
            start.y = start
                .y
                .max(height(Vec2::new(start.x, start.z + beside)) + 3.0);
        }
        let mut bench = FlightBench::new(record, start);
        bench.set_flight(flight);
        bench.set_rotation(flight.rotation());
        bench.set_velocity(ahead * self.speed);
        bench.terrain(height);
        let mut under = 0.0_f32;
        let left = 5.0 - self.held[0] - self.held[1];
        for (keys, seconds) in self.keys.iter().zip([self.held[0], self.held[1], left]) {
            bench.hold(keys);
            fly(&mut bench, seconds, |bench| {
                let along = bench.rotation() * axis * half;
                for share in [-1.0, -0.5, 0.0, 0.5, 1.0] {
                    let at = bench.position() + along * share;
                    under = under.max(height(Vec2::new(at.x, at.z)) - at.y);
                }
            });
        }
        under
    }
}

/// How far a core may read as under rough ground (m): its cells are two flat
/// triangles to the physics and one bent sheet to [`Approaching::height`].
const READ_UNDER: f32 = 0.15;

/// **A body turned beside a hill stays out of it** (#2132): sent at the foot of a
/// wall, diving or gliding, its keys pressed as they come, no flier's capsule gets
/// its core under the ground. Turned about their middles the long birds did, a
/// flamingo in one of a hundred such landings and a crane in more, and one in two
/// hundred fell out of the world. The rolls are those that found it.
#[test]
fn a_body_turned_beside_a_hill_stays_out_of_it() {
    let bodies = winged_bodies();
    let mut flown = 0;
    for name in ["flamingo", "heron", "crane", "dragon"] {
        let (_, record) = bodies.iter().find(|(of, _)| of == name).expect(name);
        for n in [116, 130, 327, 543] {
            let sank = Approaching::rolled(n).sank(record);
            assert!(
                sank < READ_UNDER,
                "{name} on roll {n}: its core went {sank:.2} m under the ground"
            );
            flown += 1;
        }
    }
    assert_eq!(flown, 16);
}

/// Every flier on many more approaches; `WHO` names some, `N` how many each.
#[test]
#[ignore = "a probe, not a claim"]
fn probe_approaches_to_a_hill() {
    use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
    let who = std::env::var("WHO").unwrap_or_default();
    let most: u32 = std::env::var("N").map_or(400, |n| n.parse().expect("a number"));
    let bodies: Vec<_> = winged_bodies()
        .into_iter()
        .filter(|(name, _)| who.is_empty() || who.split(',').any(|who| who == name))
        .collect();
    let next = AtomicUsize::new(0);
    let sank = std::sync::Mutex::new(vec![vec![]; bodies.len()]);
    std::thread::scope(|scope| {
        for _ in 0..std::thread::available_parallelism().map_or(8, |n| n.get()) {
            scope.spawn(|| {
                loop {
                    let job = next.fetch_add(1, Relaxed);
                    let (body, n) = (job / most as usize, (job % most as usize) as u32);
                    let Some((_, record)) = bodies.get(body) else {
                        break;
                    };
                    let deep = Approaching::rolled(n).sank(record);
                    if deep >= READ_UNDER {
                        sank.lock().expect("no poison")[body].push((deep, n));
                    }
                }
            });
        }
    });
    for ((name, _), mut sank) in bodies.iter().zip(sank.into_inner().expect("no poison")) {
        sank.sort_by(|a, b| b.0.total_cmp(&a.0));
        println!(
            "{name:18} {:3} of {most} under: {:.2?}",
            sank.len(),
            &sank[..sank.len().min(4)]
        );
    }
}

/// Every insect that flies, fitted as the editor fits it.
fn hoverers() -> Vec<(String, AvatarRecord)> {
    use crate::pds::avatar::locomotion::worn_flier;
    let mut all = winged_bodies();
    all.retain(|(_, record)| worn_flier(record) == Some(Flier::Insect));
    assert!(all.len() >= 12, "the premise: {} of them", all.len());
    all
}

/// **An insect hangs where it is left, and goes where its keys say** (#2151): it
/// takes off, climbs while Space is held, stays in the air within a hand's breadth
/// with no key, flies forward at its trim speed and backward slower, turns on the
/// spot, and sinks onto its feet with Shift.
#[test]
fn an_insect_hovers_and_goes_where_its_keys_say() {
    for (name, record) in hoverers() {
        let (flight, wings) = params(&record);
        let mut bench = FlightBench::set_down(&record, 0.0, 0.0);
        fly(&mut bench, 0.5, |_| {});
        bench.hold(&[KeyCode::Space]);
        bench.tap();
        bench.step();
        assert_eq!(bench.flight().mode(), FlightMode::Takeoff, "{name}");
        fly(&mut bench, 3.0, |_| {});
        let high = feet_over_floor(&bench, &wings);
        assert!(high > 3.0, "{name} climbs {high} m in 3 s");
        assert!(bench.flight().stamina() < 0.95, "{name} climbs for nothing");

        bench.hold(&[]);
        fly(&mut bench, 1.5, |_| {});
        let hangs = bench.position();
        let mut modes = vec![];
        fly(&mut bench, 4.0, |bench| modes.push(bench.flight().mode()));
        let off = bench.position().distance(hangs);
        assert!(off < 0.1, "{name} drifts {off} m in 4 s");
        assert!(modes.iter().all(|mode| *mode == FlightMode::Flap), "{name}");
        assert!(!bench.flight().stalled(), "{name}");

        bench.hold(&[KeyCode::KeyW]);
        fly(&mut bench, 2.0, |_| {});
        let ahead = bench.velocity();
        let nose = bench.flight().level_nose();
        let speed = ahead.dot(nose);
        assert!(
            (speed / flight.trim_speed.0 - 1.0).abs() < 0.05,
            "{name}: {speed} m/s"
        );
        assert!(
            ahead.y.abs() < 0.1,
            "{name} leaves its height by {} m/s",
            ahead.y
        );
        bench.hold(&[KeyCode::KeyS]);
        fly(&mut bench, 2.0, |_| {});
        assert!(bench.velocity().dot(nose) < -0.5, "{name} backs");

        bench.hold(&[KeyCode::KeyA]);
        fly(&mut bench, 2.0, |_| {});
        let from = bench.flight().attitude().0;
        fly(&mut bench, 0.5, |_| {});
        let turned = (bench.flight().attitude().0 - from).rem_euclid(std::f32::consts::TAU);
        assert!((1.0..1.4).contains(&turned), "{name} turns {turned} left");

        bench.hold(&[KeyCode::ShiftLeft]);
        let mut flared = false;
        fly(&mut bench, 12.0, |bench| {
            flared |= bench.flight().mode() == FlightMode::Flare
        });
        assert_eq!(bench.flight().mode(), FlightMode::Ground, "{name} lands");
        assert!(flared, "{name} reaches for the ground");
        let under = bench.underside();
        assert!(under.abs() < 0.05, "{name} stands {under} m off the ground");
    }
}

/// **A climb tires an insect, and hanging there rests it** (#2151): held up for longer
/// than its stamina lasts it stops climbing and stays where it is, and does not fall.
#[test]
fn a_tired_insect_stops_climbing_and_hangs_there() {
    let (name, record) = hoverers().swap_remove(0);
    let record = with_stamina(&record, 12.0);
    let mut bench = FlightBench::set_down(&record, 0.0, 0.0);
    fly(&mut bench, 0.5, |_| {});
    bench.hold(&[KeyCode::Space]);
    bench.tap();
    let mut tired = 0;
    let mut least = 0.0f32;
    fly(&mut bench, 8.0, |bench| {
        tired += usize::from(bench.flight().exhausted);
        least = least.min(bench.velocity().y);
    });
    assert!(tired > 60, "{name} is never tired");
    assert!(least > -0.3, "{name} falls at {least} m/s");
    bench.hold(&[]);
    fly(&mut bench, 10.0, |_| {});
    assert!(bench.flight().stamina() > 0.99, "{name} never rests");
}

/// **Off a ledge an insect stays in the air** (#2151).
#[test]
fn an_insect_walks_off_a_ledge_into_the_air() {
    let (name, record) = hoverers().swap_remove(0);
    let mut bench = launched(&record, Vec3::Y * 6.0, FlightMode::Ground, 0.0, Vec3::ZERO);
    fly(&mut bench, 3.0, |_| {});
    let high = bench.position().y;
    assert_eq!(bench.flight().mode(), FlightMode::Flap, "{name}");
    fly(&mut bench, 2.0, |_| {});
    let off = bench.position().y - high;
    assert!(
        high > 2.0 && off.abs() < 0.05,
        "{name} at {high} m moves {off} m"
    );
}
