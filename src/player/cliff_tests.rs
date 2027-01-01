//! #2167: nobody on foot is held fast by steep ground - through the walking
//! systems the game runs, over avian.

use avian3d::prelude::*;
use bevy::prelude::*;
use bevy_symbios_ground::HeightMap;

use super::footing_tests::person;
use super::sim::{BENCH_HZ, WalkBench};
use crate::pds::avatar::AvatarRecord;
use crate::pds::avatar::locomotion::Beast;
use crate::vehicles::beast_record;

/// Every way the four keys go, in the bench's frame.
const WAYS: [&[KeyCode]; 8] = [
    &[KeyCode::KeyW],
    &[KeyCode::KeyW, KeyCode::KeyD],
    &[KeyCode::KeyD],
    &[KeyCode::KeyS, KeyCode::KeyD],
    &[KeyCode::KeyS],
    &[KeyCode::KeyS, KeyCode::KeyA],
    &[KeyCode::KeyA],
    &[KeyCode::KeyW, KeyCode::KeyA],
];

/// Numbers that are the same every run.
struct Dice(u64);

impl Dice {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn unit(&mut self) -> f32 {
        (self.next() >> 40) as f32 / (1u64 << 24) as f32
    }
}

/// The height of `land` at a point of the world.
fn height(land: &HeightMap, x: f32, z: f32) -> f32 {
    let half = (land.width() - 1) as f32 * land.scale() * 0.5;
    land.get_height_at(x + half, z + half)
}

/// What the body touches: each contact's normal, out of what it touches.
fn touched(bench: &mut WalkBench) -> Vec<Vec3> {
    let body = bench.body();
    let graph = bench.world_mut().resource::<ContactGraph>();
    graph
        .contact_pairs_with(body)
        .filter(|pair| pair.is_touching())
        .flat_map(|pair| {
            let out = if pair.collider1 == body { -1.0 } else { 1.0 };
            pair.manifolds
                .iter()
                .filter(|m| m.points.iter().any(|p| p.penetration > -0.02))
                .map(move |m| m.normal * out)
        })
        .collect()
}

/// How far a body gets from where it is, trying every way for `secs` each and
/// a jump at the start of each.
fn gets_away(bench: &mut WalkBench, secs: f64) -> (f32, f32) {
    let from = bench.position();
    let (mut far, mut up) = (0.0f32, 0.0f32);
    for keys in WAYS {
        bench.hold(keys);
        bench.jump();
        for _ in 0..(secs * BENCH_HZ) as usize {
            bench.step();
            let off = bench.position() - from;
            far = far.max(off.with_y(0.0).length());
            up = up.max(off.y);
        }
        if far > 1.0 {
            break;
        }
    }
    (far, up)
}

/// How far off somebody comes who wants out of where they are: at a run, a jump
/// every half second, one way after another for two seconds each, three rounds
/// of them at most.
fn gets_out(bench: &mut WalkBench) -> f32 {
    let from = bench.position();
    let mut far = 0.0f32;
    for turn in 0..3 * WAYS.len() {
        let mut keys = WAYS[turn % WAYS.len()].to_vec();
        keys.push(KeyCode::ShiftLeft);
        bench.hold(&keys);
        for step in 0..(2.0 * BENCH_HZ) as usize {
            if step % 32 == 16 {
                bench.jump();
            }
            bench.step();
            far = far.max((bench.position() - from).with_y(0.0).length());
            if far > OUT_M {
                return far;
            }
        }
    }
    far
}

/// Who came as far as this is out of a cleft (m).
const OUT_M: f32 = 4.0;

/// The ground of seeded world `seed`.
fn seeded(seed: u64) -> HeightMap {
    let record =
        overlands_worlds::room::build::build_room_with_source(seed, "did:plc:cliffs", None);
    crate::terrain::rebuild_terrain_for_record(&record).0
}

/// Instrument: bodies let fall on the steep ground of seeded worlds - or, with
/// `AT=clefts`, into its steepest clefts - which then walk, run and jump about;
/// whoever gets no further tries every way out.
#[test]
#[ignore = "instrument"]
fn probe_stuck_at_cliffs() {
    let list = |name: &str, or: &str| std::env::var(name).unwrap_or(or.into());
    let drops: usize = list("DROPS", "150").parse().unwrap();
    let bodies = list("BODIES", "person,dog,horse");
    for seed in list("SEEDS", "10,41").split(',') {
        let seed: u64 = seed.parse().unwrap();
        let land = seeded(seed);
        let places = (list("AT", "") == "clefts").then(|| clefts(&land));
        for (name, body) in walkers() {
            if bodies.contains(name) {
                let (dropped, stuck) =
                    walk_the_cliffs(seed, &land, places.as_deref(), &body, drops);
                for one in &stuck {
                    println!("STUCK seed {seed} {name} {one}");
                }
                println!(
                    "seed {seed} {name}: {dropped} dropped, STUCK {}",
                    stuck.len()
                );
            }
        }
    }
}

/// The steepest clefts of two rocky worlds, whoever falls into them (#2167).
#[test]
fn nobody_is_stuck_at_the_cliffs_of_a_seeded_world() {
    for seed in [11, 13] {
        let land = seeded(seed);
        let places = clefts(&land);
        for (name, body) in walkers() {
            let (dropped, stuck) = walk_the_cliffs(seed, &land, Some(&places), &body, 12);
            assert_eq!(dropped, 12, "world {seed} has clefts");
            assert!(
                stuck.is_empty(),
                "{name}, world {seed}:\n  {}",
                stuck.join("\n  ")
            );
        }
    }
}

/// Where steep ground rises on two opposite sides of a sample of `land`: how
/// steeply on the less steep of the two (degrees), steepest first, and where.
fn clefts(land: &HeightMap) -> Vec<(f32, Vec2)> {
    let (w, h, cell) = (land.width(), land.height(), land.scale());
    let half = (w - 1) as f32 * cell * 0.5;
    let mut found = Vec::new();
    for z in 1..h - 1 {
        for x in 1..w - 1 {
            let here = land.get(x, z);
            let rises = |dx: isize, dz: isize| {
                let there = land.get(x.wrapping_add_signed(dx), z.wrapping_add_signed(dz));
                let off = ((dx * dx + dz * dz) as f32).sqrt() * cell;
                ((there - here) / off).atan().to_degrees()
            };
            let steepest = [(1, 0), (0, 1), (1, 1), (1, -1)]
                .map(|(dx, dz)| rises(dx, dz).min(rises(-dx, -dz)))
                .into_iter()
                .fold(f32::MIN, f32::max);
            if steepest > 42.0 {
                let at = Vec2::new(x as f32, z as f32) * cell - half;
                found.push((steepest, at));
            }
        }
    }
    found.sort_by(|a, b| b.0.total_cmp(&a.0));
    found
}

/// Let `record` down at `drops` of `places`, or at as many steep ones the dice
/// pick, and have it go about there: how many it was, and where it got stuck.
fn walk_the_cliffs(
    seed: u64,
    land: &HeightMap,
    places: Option<&[(f32, Vec2)]>,
    record: &AvatarRecord,
    drops: usize,
) -> (usize, Vec<String>) {
    let mut dice = Dice(0x9e37_79b9_7f4a_7c15 ^ seed);
    let mut bench = WalkBench::standing(record, 0.0, 0.0);
    bench.land(land);
    let half = (land.width() - 1) as f32 * land.scale() * 0.5 - 10.0;
    let slope = |at: Vec2| {
        let rise = |off: Vec2| height(land, at.x + off.x, at.y + off.y);
        Vec2::new(
            rise(Vec2::X * 0.5) - rise(Vec2::X * -0.5),
            rise(Vec2::Y * 0.5) - rise(Vec2::Y * -0.5),
        )
    };
    let mut steep = Vec::new();
    if let Some(places) = places {
        steep.extend(places.iter().take(drops).map(|(_, at)| *at));
    } else {
        for _ in 0..400_000 {
            let at = Vec2::new(dice.unit() - 0.5, dice.unit() - 0.5) * 2.0 * half;
            if steep.len() < drops && slope(at).length() > 1.0 {
                steep.push(at);
            }
        }
    }
    let mut stuck = Vec::new();
    for at in &steep {
        let fling = if places.is_some() { 0.0 } else { 4.0 };
        let way = Vec2::from_angle(dice.unit() * std::f32::consts::TAU) * fling;
        bench.put(
            Vec3::new(at.x, height(land, at.x, at.y) + 2.0, at.y),
            Vec3::new(way.x, 0.0, way.y),
        );
        if places.is_some() {
            bench.hold(&[]);
            bench.run(1.5);
            let from = bench.position();
            let far = gets_out(&mut bench);
            if far < OUT_M {
                stuck.push(format!(
                    "at {from:.2}: never came further off than {far:.2} m"
                ));
            }
            bench.put(from, Vec3::ZERO);
        }
        // About for a quarter of a minute, a new way each second, half of them at
        // the cliff, at a run as often as not, and with a jump here and there.
        for _ in 0..12 {
            let here = bench.position();
            let up = slope(Vec2::new(here.x, here.z)).normalize_or_zero();
            let turn = if dice.unit() < 0.5 {
                ((up.x.atan2(-up.y) / std::f32::consts::FRAC_PI_4).round() as i32).rem_euclid(8)
            } else {
                (dice.next() % 8) as i32
            };
            let mut keys = WAYS[turn as usize].to_vec();
            if dice.unit() < 0.5 {
                keys.push(KeyCode::ShiftLeft);
            }
            bench.hold(&keys);
            for _ in 0..(1.25 * BENCH_HZ) as usize {
                if dice.unit() < 0.02 {
                    bench.jump();
                }
                bench.step();
            }
            let at = bench.position();
            if at.distance(here) > 0.25 {
                continue;
            }
            let normals = touched(&mut bench);
            let (far, up) = gets_away(&mut bench, 1.0);
            if far < 1.0 {
                let normals: Vec<_> = normals
                    .iter()
                    .map(|n| {
                        let steep = n.y.clamp(-1.0, 1.0).acos().to_degrees();
                        format!("{steep:.0} deg toward {:.2},{:.2}", n.x, n.z)
                    })
                    .collect();
                stuck.push(format!(
                    "at {at:.2}, {:+.2} over the ground: got {far:.2} m away, {up:.2} up; touches {}",
                    at.y - height(land, at.x, at.z),
                    normals.join("; ")
                ));
                break;
            }
        }
    }
    (steep.len(), stuck)
}

/// Land `height` over each point (x, z), half a metre a cell, 64 m across.
fn land(height: impl Fn(f32, f32) -> f32) -> HeightMap {
    const CELLS: usize = 128;
    const CELL_M: f32 = 0.5;
    let mut land = HeightMap::new(CELLS + 1, CELLS + 1, CELL_M);
    let at = |i: usize| (i as f32 - CELLS as f32 * 0.5) * CELL_M;
    for z in 0..=CELLS {
        for x in 0..=CELLS {
            land.set(x, z, height(at(x), at(z)));
        }
    }
    land
}

/// A cleft along Z whose sides rise at `deg`, its bottom rising toward -Z at
/// `line`.
fn cleft(deg: f32, line: f32) -> HeightMap {
    let (side, line) = (deg.to_radians().tan(), line.to_radians().tan());
    land(move |x, z| (x.abs() * side).min(20.0) - z * line)
}

/// `record` let down onto `land` from `over` above its middle.
fn let_down(record: &AvatarRecord, land: &HeightMap, over: f32) -> WalkBench {
    let mut bench = WalkBench::standing(record, 0.0, 0.0);
    bench.land(land);
    bench.put(Vec3::Y * over, Vec3::ZERO);
    bench.hold(&[]);
    bench.run(2.0);
    bench
}

/// The bodies these are asked of.
fn walkers() -> [(&'static str, AvatarRecord); 3] {
    [
        ("person", person()),
        ("dog", beast_record(Beast::Dog)),
        ("horse", beast_record(Beast::Horse)),
    ]
}

/// How high `bench`'s body gets over where it is by a jump (m).
fn jumps(bench: &mut WalkBench, keys: &[KeyCode]) -> f32 {
    let from = bench.position().y;
    bench.hold(keys);
    bench.jump();
    let mut up = 0.0f32;
    for _ in 0..(1.0 * BENCH_HZ) as usize {
        bench.step();
        up = up.max(bench.position().y - from);
    }
    up
}

/// #2167: between two slopes too steep to stand on a body walks along, stands
/// still and jumps as it does on the flat. Friction held it there from every
/// side, and the jump found nothing under its feet.
#[test]
fn a_cleft_is_walked_along_and_jumped_out_of() {
    let mut held = Vec::new();
    for (name, record) in walkers() {
        let flat = jumps(&mut WalkBench::standing(&record, 0.0, 0.0), &[]);
        for deg in [46.0f32, 52.0, 58.0, 64.0, 70.0, 76.0] {
            for line in [0.0f32, 12.0, 30.0] {
                let ground = cleft(deg, line);
                let mut bench = let_down(&record, &ground, 4.0);
                let stood = bench.position();
                bench.run(3.0);
                let slid = bench.position().distance(stood);
                if slid > 0.05 {
                    held.push(format!("{name} in {deg}/{line} deg: slid {slid:.2} m"));
                }
                for (keys, way) in [(WAYS[0], -1.0), (WAYS[4], 1.0), (WAYS[1], -1.0)] {
                    let mut bench = let_down(&record, &ground, 4.0);
                    let from = bench.position();
                    bench.hold(keys);
                    bench.run(3.0);
                    let went = (bench.position().z - from.z) * way;
                    if went < 1.0 {
                        held.push(format!(
                            "{name} in {deg}/{line} deg, {keys:?}: went {went:.2} m"
                        ));
                    }
                }
                let up = jumps(&mut let_down(&record, &ground, 4.0), &[]);
                if (up - flat).abs() > 0.15 * flat {
                    held.push(format!(
                        "{name} in {deg}/{line} deg: jumps {up:.2} m, on the flat {flat:.2}"
                    ));
                }
            }
        }
    }
    assert!(held.is_empty(), "held:\n  {}", held.join("\n  "));
}

/// A cleft too steep along its bottom is no place to stand: a body slides down
/// it, and does not hang there by friction.
#[test]
fn a_steep_gully_is_slid_down() {
    for (name, record) in walkers() {
        for deg in [50.0f32, 60.0, 70.0] {
            let mut bench = WalkBench::standing(&record, 0.0, 0.0);
            bench.land(&cleft(deg, 52.0));
            bench.put(Vec3::Y * 4.0, Vec3::ZERO);
            bench.hold(&[]);
            bench.run(2.0);
            let from = bench.position();
            bench.run(3.0);
            let fell = from.y - bench.position().y;
            assert!(fell > 0.5, "{name} in {deg} deg: hangs, {fell:.2} m down");
        }
    }
}

/// Shut in by steep ground all round, a body still jumps.
#[test]
fn a_pit_is_jumped_in() {
    for (name, record) in walkers() {
        let flat = jumps(&mut WalkBench::standing(&record, 0.0, 0.0), &[]);
        for deg in [50.0f32, 60.0] {
            let side = deg.to_radians().tan();
            let pit = land(move |x, z| (x.hypot(z) * side).min(20.0));
            let up = jumps(&mut let_down(&record, &pit, 4.0), &[]);
            assert!(
                (up - flat).abs() < 0.2 * flat,
                "{name} in a pit of {deg} deg: jumps {up:.2} m, on the flat {flat:.2}"
            );
        }
    }
}

/// What lets go of a body does not help it up: whoever pushes at a cliff, and
/// jumps and jumps, comes no higher than one jump from its foot.
#[test]
fn a_cliff_is_still_not_climbed() {
    for (name, record) in walkers() {
        let flat = jumps(&mut WalkBench::standing(&record, 0.0, 0.0), &[]);
        for deg in [48.0f32, 55.0, 65.0, 80.0] {
            let side = deg.to_radians().tan();
            let cliff = land(move |_, z| ((-4.0 - z) * side).clamp(0.0, 40.0));
            let mut bench = let_down(&record, &cliff, 1.0);
            let from = bench.position().y;
            let mut up = 0.0f32;
            bench.hold(&[KeyCode::KeyW, KeyCode::ShiftLeft]);
            for step in 0..(20.0 * BENCH_HZ) as usize {
                if step % 16 == 0 {
                    bench.jump();
                }
                bench.step();
                up = up.max(bench.position().y - from);
            }
            assert!(
                up < flat * 1.6 + 0.3,
                "{name} at {deg} deg: {up:.2} m up, {flat:.2} by one jump"
            );
        }
    }
}

/// Against a trunk on a cliff, too, a body is not wedged for good: it walks off
/// to either side, and jumps.
#[test]
fn a_trunk_on_a_cliff_holds_nobody() {
    for (name, record) in walkers() {
        for deg in [48.0f32, 60.0] {
            let side = deg.to_radians().tan();
            let cliff = land(move |_, z| (-z * side).clamp(-30.0, 30.0));
            let behind = |keys: &[KeyCode], jump: bool| {
                let mut bench = WalkBench::standing(&record, 0.0, 0.0);
                bench.land(&cliff);
                bench.block(Transform::IDENTITY, Vec3::new(0.25, 40.0, 0.25));
                // Uphill of the trunk, from where it slides down to it.
                bench.put(Vec3::new(0.0, 1.5 * side + 2.0, -1.5), Vec3::ZERO);
                bench.hold(&[]);
                bench.run(4.0);
                let from = bench.position();
                bench.hold(keys);
                if jump {
                    bench.jump();
                }
                let mut up = 0.0f32;
                for _ in 0..(1.5 * BENCH_HZ) as usize {
                    bench.step();
                    up = up.max(bench.position().y - from.y);
                }
                (from, bench.position().distance(from), up)
            };
            for keys in [WAYS[2], WAYS[6]] {
                let (from, went, _) = behind(keys, false);
                assert!(
                    went > 0.8,
                    "{name} at {deg} deg, {keys:?} from {from:.2}: went {went:.2} m"
                );
            }
            let (from, _, up) = behind(&[], true);
            assert!(up > 0.6, "{name} at {deg} deg, {from:.2}: jumps {up:.2} m");
        }
    }
}
