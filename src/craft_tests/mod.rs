//! The seeded craft in the game: set down on its physics, turned by its spinners, lit and sent as it does. They stand
//! here because the vehicles do not know the game (`overlands-vehicles`).

mod floater;

use bevy::math::{Quat, Vec3};
use overlands_vehicles::for_tests::stand::{ground_deg, wheels_of};
use overlands_vehicles::for_tests::{AIR_DRAFT_CAP, GATEWAY_MOUTH, touch};

use crate::pds::LightSource;
use crate::seeded::{AirplaneBlueprint, AirplaneType, ChassisFamily, CraftType, VehicleBlueprint};

/// The seeds of type `t` under `n`.
fn seeds_of(t: AirplaneType, n: u64) -> impl Iterator<Item = u64> {
    (0..n).filter(move |&s| {
        ChassisFamily::for_seed(s) == ChassisFamily::Airplane && AirplaneType::for_seed(s) == t
    })
}

/// Set down on the game's own physics, a seeded airplane settles tail-down
/// at her drawn angle - the high-wing's ten degrees, the biplane's twelve,
/// the twin's eleven, the racer's ten - with every tyre she draws ON the
/// ground - its lowest
/// point within a millimetre of it - and her box's tail corner clear of it
/// (the #1617 review); and knocked in roll there, she comes to rest again
/// (#1625). The guards round this one read her in her own frame, where her
/// legs and her rays agree; standing, her rays fall plumb while her legs
/// lean with her, and her mains stood a centimetre off the ground with every
/// one of them green. Her record as her seed publishes it, for the first
/// seed of each type and those of it under 400 at each extreme of her
/// blueprint.
#[test]
fn set_down_her_drawn_tyres_stand_on_the_ground() {
    use crate::player::sim::FlightBench;
    let mut picked = Vec::new();
    for t in AirplaneType::ALL {
        let seeds: Vec<(u64, AirplaneBlueprint)> = seeds_of(t, 400)
            .map(|s| {
                let bp = VehicleBlueprint::from_seed(s)
                    .and_then(|b| b.airplane().copied())
                    .expect("an airplane seed carries an airplane blueprint");
                (s, bp)
            })
            .collect();
        picked.push(seeds[0].0);
        let keys: [fn(&AirplaneBlueprint) -> f32; 3] = [|b| b.length, |b| b.girth, |b| b.cabin];
        for key in keys {
            let by = |a: &&(u64, AirplaneBlueprint), b: &&(u64, AirplaneBlueprint)| {
                key(&a.1).total_cmp(&key(&b.1))
            };
            picked.extend(seeds.iter().min_by(by).map(|s| s.0));
            picked.extend(seeds.iter().max_by(by).map(|s| s.0));
        }
    }
    picked.sort_unstable();
    picked.dedup();
    // The travel pose turns her round: her drawn nose is +Z, her body's -Z.
    let turned = Quat::from_rotation_y(std::f32::consts::PI);
    for s in picked {
        let record = crate::vehicles::avatar_for_seed(s);
        let mut bench = FlightBench::set_down(&record, 0.0, 100.0);
        for _ in 0..4 * 64 {
            bench.step();
        }
        let (at, rotation) = (bench.position(), bench.rotation());
        let pitch = (rotation * Vec3::NEG_Z).y.asin().to_degrees();
        let want = ground_deg(AirplaneType::for_seed(s));
        assert!(
            (pitch - want).abs() < 0.1,
            "seed {s}: she stands {pitch:.3} degrees tail-down, {want} drawn"
        );
        let wheels = wheels_of(s);
        assert!(!wheels.is_empty(), "seed {s}: an airplane seed has wheels");
        for (i, (hub, radius)) in wheels.into_iter().enumerate() {
            let lowest = (at + rotation * (turned * hub)).y - radius;
            assert!(
                lowest.abs() < 1e-3,
                "seed {s}: wheel {i}'s tyre bottoms {:.2} mm {} the ground",
                lowest.abs() * 1e3,
                if lowest > 0.0 { "over" } else { "into" }
            );
        }
        let clear = bench.underside();
        assert!(
            clear > 0.01,
            "seed {s}: her box's tail corner stands {clear:.4} m over the ground"
        );
        // Knocked in roll, she comes to rest: the twin's mains, far out under
        // her nacelles, damped her roll past what a step can follow, and she
        // rocked on them without end (#1625).
        bench.set_angular_velocity(rotation * Vec3::NEG_Z * 0.5);
        for _ in 0..2 * 64 {
            bench.step();
        }
        let still = bench.position();
        let mut fastest = 0.0f32;
        for _ in 0..64 {
            bench.step();
            fastest = fastest.max(bench.angular_velocity().length());
        }
        let moved = bench.position().distance(still);
        assert!(
            fastest < 0.01 && moved < 1e-3,
            "seed {s}: knocked in roll, she still turns at {fastest:.3} rad/s, \
             {moved:.4} m moved"
        );
    }
}

/// On the game's own physics the biplane flies as her handling says (#1623
/// Q-G): set down on her three wheels, full power alone lifts her within
/// the run the agent's pilot sweeps clear (40 m) - her stance is her wings'
/// angle, as the high-wing's is - and held at full power hands off, she
/// settles near 21 m/s, well under the high-wing on the same engine.
#[test]
fn a_biplane_takes_off_on_power_alone_and_tops_out_under_the_high_wing() {
    use crate::pds::AvatarRecord;
    use crate::player::sim::FlightBench;
    use bevy::prelude::KeyCode;
    let record = |t: AirplaneType| {
        crate::vehicles::avatar_for_seed(seeds_of(t, 600).next().expect("a seed of the type"))
    };
    let biplane = record(AirplaneType::Biplane);
    let mut bench = FlightBench::set_down(&biplane, 0.0, 100.0);
    bench.hold(&[KeyCode::Space]);
    let mut lifted = None;
    for _ in 0..8 * 64 {
        bench.step();
        if lifted.is_none() && bench.underside() > 1.0 {
            lifted = Some(100.0 - bench.position().z);
        }
    }
    let lifted = lifted.expect("she never left the ground");
    assert!(lifted < 38.0, "a {lifted:.1} m take-off run");
    let top = |record: &AvatarRecord| {
        let mut bench = FlightBench::new(record, Vec3::new(0.0, 120.0, 400.0));
        bench.set_velocity(Vec3::new(0.0, 0.0, -18.0));
        bench.set_throttle(1.0);
        bench.hold(&[]);
        for _ in 0..30 * 64 {
            bench.step();
        }
        bench.velocity().length()
    };
    // Measured at the port: 21.6 against the high-wing's 25.1, and a 19 m
    // run.
    let (b, h) = (top(&biplane), top(&record(AirplaneType::HighWing)));
    assert!((20.0..23.0).contains(&b), "she tops out at {b:.2} m/s");
    assert!(
        h - b > 2.5,
        "she tops out at {b:.2} m/s, the high-wing at {h:.2}"
    );
}

/// On the game's own physics the twin flies as her handling says (#1625
/// Q-G): set down on her three wheels, full power alone lifts her within
/// 38 m, inside the 40 m run the agent's pilot sweeps clear, and held at
/// full power hands off she tops out over a metre a second faster than the
/// high-wing on the same power for her weight.
#[test]
fn a_twin_takes_off_on_power_alone_and_tops_out_over_the_high_wing() {
    use crate::pds::AvatarRecord;
    use crate::player::sim::FlightBench;
    use bevy::prelude::KeyCode;
    let record = |t: AirplaneType| {
        crate::vehicles::avatar_for_seed(seeds_of(t, 3000).next().expect("a seed of the type"))
    };
    let twin = record(AirplaneType::Twin);
    let mut bench = FlightBench::set_down(&twin, 0.0, 100.0);
    bench.hold(&[KeyCode::Space]);
    let mut lifted = None;
    for _ in 0..8 * 64 {
        bench.step();
        if lifted.is_none() && bench.underside() > 1.0 {
            lifted = Some(100.0 - bench.position().z);
        }
    }
    let lifted = lifted.expect("she never left the ground");
    assert!(lifted < 38.0, "a {lifted:.1} m take-off run");
    let top = |record: &AvatarRecord| {
        let mut bench = FlightBench::new(record, Vec3::new(0.0, 120.0, 400.0));
        bench.set_velocity(Vec3::new(0.0, 0.0, -20.0));
        bench.set_throttle(1.0);
        bench.hold(&[]);
        for _ in 0..30 * 64 {
            bench.step();
        }
        bench.velocity().length()
    };
    let (w, h) = (top(&twin), top(&record(AirplaneType::HighWing)));
    assert!(
        w - h > 1.0,
        "she tops out at {w:.2} m/s, the high-wing at {h:.2}"
    );
}

/// On the game's own physics the racer flies as her handling says (#1629
/// Q-G): set down on her three wheels, full power alone lifts her within
/// 38 m, inside the 40 m run the agent's pilot sweeps clear, and held at
/// full power hands off she tops out over 3 m/s faster than the twin - the
/// fastest of the four.
#[test]
fn a_racer_takes_off_on_power_alone_and_tops_out_over_the_twin() {
    use crate::pds::AvatarRecord;
    use crate::player::sim::FlightBench;
    use bevy::prelude::KeyCode;
    let record = |t: AirplaneType| {
        crate::vehicles::avatar_for_seed(seeds_of(t, 3000).next().expect("a seed of the type"))
    };
    let racer = record(AirplaneType::Racer);
    let mut bench = FlightBench::set_down(&racer, 0.0, 100.0);
    bench.hold(&[KeyCode::Space]);
    let mut lifted = None;
    for _ in 0..8 * 64 {
        bench.step();
        if lifted.is_none() && bench.underside() > 1.0 {
            lifted = Some(100.0 - bench.position().z);
        }
    }
    let lifted = lifted.expect("she never left the ground");
    assert!(lifted < 38.0, "a {lifted:.1} m take-off run");
    let top = |record: &AvatarRecord| {
        let mut bench = FlightBench::new(record, Vec3::new(0.0, 120.0, 400.0));
        bench.set_velocity(Vec3::new(0.0, 0.0, -20.0));
        bench.set_throttle(1.0);
        bench.hold(&[]);
        for _ in 0..30 * 64 {
            bench.step();
        }
        bench.velocity().length()
    };
    let (r, w) = (top(&racer), top(&record(AirplaneType::Twin)));
    assert!(
        r - w > 3.0,
        "she tops out at {r:.2} m/s, the twin at {w:.2}"
    );
}

/// Every kind of terminal a grammar draws, turned and set off its
/// node's middle, under a node that is turned, moved and scaled
/// itself: each vertex the spawner places lies in that terminal's
/// part, its extents are the vertices' own bounds, and a point off
/// its middle past its faces lies outside.
#[test]
fn a_grammar_is_read_as_the_spawner_draws_it() {
    use crate::pds::generator::GeneratorKind;
    use crate::pds::types::Fp3;
    use bevy::math::{Quat, Vec3};
    let kind = GeneratorKind::Shape {
        grammar_source: "Lot --> Size(1, 1, .0001) Split(Z) { ~1: A | ~1: B | ~1: C | \
                         ~1: D | ~1: E | ~1: F }\n\
            A --> Translate(.4, .1, 0) Size(.3, .2, .1) I(\"Bar\")\n\
            B --> Translate(0, .5, .2) Rotate(.9239, .3827, 0, 0) Size(.1, .9, .1) \
                  Taper(.5) I(\"Bar\")\n\
            C --> Translate(-.5, 0, .1) Rotate(.9239, 0, 0, .3827) Size(.02, 1.2, .02) \
                  I(\"Disc\")\n\
            D --> Translate(-.5, .4, .6) Size(.4, .5, .4) Taper(1) I(\"Disc\")\n\
            E --> Translate(1, 0, 0) Rotate(.9239, 0, .3827, 0) Size(.6, .5, .002) \
                  Polygon((0,0),(1,0),(.4,.4),(0,1)) I(\"Sheet\")\n\
            F --> Translate(1, 1, 0) Size(.6, .5, .6) Taper(.3) I(\"Disc\")"
            .to_string(),
        root_rule: "Lot".to_string(),
        footprint: Fp3([0.001, 0.0, 0.001]),
        seed: 1,
        materials: Default::default(),
        round_meshes: vec!["Disc".to_string()],
        solid_meshes: vec!["None".to_string()],
    };
    let def = kind.shape_def().expect("a grammar");
    let placed = crate::world_builder::spawned(&def).expect("it derives");
    let mut node = crate::making::prim(kind, [0.3, -0.2, 1.0], crate::making::id_quat());
    node.transform.rotation = crate::pds::types::Fp4([0.0, 0.3827, 0.0, 0.9239]);
    node.transform.scale = Fp3([0.7; 3]);
    let parts = touch::parts_of(&node, true);
    assert_eq!(parts.len(), placed.len(), "a part for each terminal");
    let turn = Quat::from_array(node.transform.rotation.0).normalize();
    let shift = Vec3::from(node.transform.translation.0);
    for (part, (at, points)) in parts.iter().zip(&placed) {
        let (mut lo, mut hi) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
        for p in points {
            let p = shift + turn * (0.7 * at.transform_point(*p));
            assert!(part.contains(p), "{}: {p} is drawn", part.name);
            lo = lo.min(p);
            hi = hi.max(p);
        }
        assert!(
            lo.distance(part.lo) < 1e-4 && hi.distance(part.hi) < 1e-4,
            "{}: {lo}..{hi} read as {}..{}",
            part.name,
            part.lo,
            part.hi
        );
        assert!(!part.contains(hi + 0.01), "{}: past a corner", part.name);
        assert!(!part.contains(lo - 0.01), "{}: past a corner", part.name);
    }
}

/// #1382. The two gate constants are MEASURED against the catalogue's own
/// gateways rather than remembered from a survey.
///
/// [`AIR_DRAFT_CAP`] and [`GATEWAY_MOUTH`] came from one pass over the
/// gateways on 2026-09-17 ("lowest lintel 2.86 m, narrowest mouth 2.6 m")
/// and nothing tied either to the catalogue after that. #972 is the
/// STANDING catalogue overhaul and it re-authors gateways, so the day one
/// comes out lower or narrower every vehicle guard in this module would
/// stay green while the fleet sailed through a lintel. This is the tie.
///
/// A gateway's clear opening is its **veil** box - the zone the world
/// builder cuts the doorway out of - which `catalogue::items::gateway_fit`
/// already measures for `render --gateway-fit`. The veil's `x` span is the
/// mouth and its `max.y` is the lintel; the sill (`min.y`, 0.20-0.56 m) is
/// not subtracted, because a vehicle drives over a threshold rather than
/// through it.
///
/// Today: 25 gateways, narrowest mouth 2.600 m (the Hive Maw and the
/// Solarpunk arch), lowest lintel 2.860 m (the Hive Maw), so the cap sits
/// 0.060 m under the lowest lintel. Both are asserted as bounds, not as
/// equalities - a wider catalogue is not a failure.
#[test]
fn the_gate_constants_clear_every_seeded_gateway() {
    use crate::catalogue::{StructureRole, entries};
    use overlands_catalogue::items::gateway_fit::measure;
    let (mut narrowest, mut lowest) = (f32::MAX, f32::MAX);
    let (mut narrow_who, mut low_who) = ("", "");
    let mut checked = 0;
    for entry in entries() {
        if entry.role() != StructureRole::Gateway {
            continue;
        }
        let geo = measure(&entry.build("did:plc:gateconstants"))
            .unwrap_or_else(|| panic!("{}: no Gateway zone to measure", entry.slug()));
        let (mouth, lintel) = (geo.veil.size().x, geo.veil.max.y);
        if mouth < narrowest {
            (narrowest, narrow_who) = (mouth, entry.slug());
        }
        if lintel < lowest {
            (lowest, low_who) = (lintel, entry.slug());
        }
        checked += 1;
    }
    assert!(checked >= 20, "only {checked} gateways were measured");
    assert!(
        GATEWAY_MOUTH <= narrowest,
        "the narrowest gateway is {narrow_who} at {narrowest} m, under the \
         {GATEWAY_MOUTH} m every vehicle guard is written against - widen \
         the craft or lower this constant, but do not leave them disagreeing"
    );
    assert!(
        AIR_DRAFT_CAP <= lowest,
        "the lowest lintel is {low_who}'s at {lowest} m, under the \
         {AIR_DRAFT_CAP} m cap every rig is resolved against"
    );
    // And the cap is not slack to the point of meaninglessness: a cap a
    // metre under the lowest lintel would pass this while costing every
    // rig a metre of mast for nothing.
    assert!(
        lowest - AIR_DRAFT_CAP < 0.5,
        "the cap is {} m under the lowest lintel ({low_who}) - it has \
         stopped being the constraint it is documented as",
        lowest - AIR_DRAFT_CAP
    );
}

/// Every seeded craft's lights are as the avatar sanitiser leaves them,
/// and cross the wire a peer reads a body from unchanged: what one client
/// authors, every other draws.
#[test]
fn every_seeded_crafts_lights_cross_the_wire_and_the_sanitiser_unchanged() {
    let lights_of = |record: &crate::pds::AvatarRecord| -> Vec<LightSource> {
        let root = record.body.visuals().expect("a vehicle draws a tree");
        let (mut lights, mut nodes) = (Vec::new(), vec![root]);
        while let Some(node) = nodes.pop() {
            lights.extend(node.light.clone());
            nodes.extend(&node.children);
        }
        lights
    };
    let mut lit = 0;
    let families = [
        ChassisFamily::Skiff,
        ChassisFamily::Boat,
        ChassisFamily::Helicopter,
        ChassisFamily::Airplane,
        ChassisFamily::Airship,
    ];
    for &c in families
        .iter()
        .flat_map(|&family| CraftType::all_of(family))
    {
        for seed in (0u64..60_000)
            .filter(|&s| CraftType::for_seed(s) == Some(c))
            .take(4)
        {
            let record = crate::vehicles::avatar_for_seed(seed);
            let mine = lights_of(&record);
            lit += mine.len();
            let wire = crate::protocol::OverlandsMessage::avatar_state_update(&record)
                .expect("a seeded record broadcasts");
            let crate::protocol::OverlandsMessage::AvatarStateUpdate { record_json } = wire else {
                panic!("an avatar update");
            };
            let mut theirs = crate::protocol::OverlandsMessage::decode_avatar_state(&record_json)
                .expect("a peer reads it");
            theirs.sanitize();
            assert_eq!(lights_of(&theirs), mine, "{c:?} seed {seed}");
        }
    }
    assert!(lit > 100, "{lit} lights read");
}
