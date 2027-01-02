//! #2174: every house of the catalogue that one walks into lets a person in -
//! from the street, the W key held, up its steps and over its sill to a pace
//! behind its door - at every size a seeded world stands it, and where the
//! ground falls away before it.

use avian3d::prelude::*;
use bevy::prelude::*;

use super::footing_tests::person;
use super::sim::{BENCH_HZ, WalkBench};
use crate::catalogue::{CatalogueEntry, entries};
use crate::foundation::member_sink;
use crate::measure::{Bounds, mesh_bounds};
use crate::mesher::solid_parts;
use crate::pds::{Generator, SlideTerm, SpinTerm};
use overlands_worlds::room::town::style::sizes_as_a_lead;

/// How far before its door the walk begins (m), and how far behind it one is
/// in.
const FROM_M: f32 = 9.0;
const IN_M: f32 = 1.0;

/// How much lower the street may lie than the ground under the house (m): a
/// town stands one where the ground falls at most twice that over all of it.
const FALLS_M: f32 = 0.3;

/// Whether `node` is a door.
fn opens(node: &Generator) -> bool {
    let turns = node.spin.as_ref().is_some_and(|spin| {
        let door = |term: &SpinTerm| matches!(term, SpinTerm::Opens { .. });
        spin.terms.iter().any(door)
    });
    let slides = node.slide.as_ref().is_some_and(|slide| {
        let door = |term: &SlideTerm| matches!(term, SlideTerm::Opens { .. });
        slide.terms.iter().any(door)
    });
    turns || slides
}

/// What `node` itself draws, placed by `at`: a primitive, or what a grammar
/// does - the boards of a leaf are bound into one.
fn drawn(node: &Generator, at: Transform) -> Option<Bounds> {
    let Some(def) = node.kind.shape_def() else {
        return mesh_bounds(&node.kind, &at);
    };
    let terminals = crate::world_builder::spawned(&def).expect("the catalogue's grammars derive");
    terminals
        .iter()
        .flat_map(|(own, points)| points.iter().map(|&p| (at * *own).transform_point(p)))
        .fold(None, |so_far, p| {
            join(so_far, Some(Bounds { min: p, max: p }))
        })
}

fn join(one: Option<Bounds>, other: Option<Bounds>) -> Option<Bounds> {
    match (one, other) {
        (Some(a), Some(b)) => Some(Bounds {
            min: a.min.min(b.min),
            max: a.max.max(b.max),
        }),
        (one, other) => one.or(other),
    }
}

/// The leaves of `tree`, each with all that hangs on it, as they stand shut
/// under the tree's origin.
fn leaves(tree: &Generator) -> Vec<Bounds> {
    fn all_of(node: &Generator, under: Transform) -> Option<Bounds> {
        let at = under * Transform::from(&node.transform);
        node.children.iter().fold(drawn(node, at), |so_far, child| {
            join(so_far, all_of(child, at))
        })
    }
    fn walk(node: &Generator, under: Transform, out: &mut Vec<Bounds>) {
        if opens(node) {
            out.extend(all_of(node, under));
            return;
        }
        let at = under * Transform::from(&node.transform);
        for child in &node.children {
            walk(child, at, out);
        }
    }
    let mut out = Vec::new();
    walk(tree, Transform::IDENTITY, &mut out);
    out
}

/// The doorway on the street's side, its leaves together: a house's front
/// looks down its own -Z.
fn street_door(tree: &Generator) -> Bounds {
    let leaves = leaves(tree);
    let front = *leaves
        .iter()
        .min_by(|a, b| a.center().z.total_cmp(&b.center().z))
        .expect("a house one walks into has a door");
    leaves
        .iter()
        .filter(|leaf| {
            (leaf.center().z - front.center().z).abs() < 0.5
                && leaf.min.x < front.max.x + 0.3
                && leaf.max.x > front.min.x - 0.3
        })
        .fold(front, |door, leaf| {
            join(Some(door), Some(*leaf)).expect("both are there")
        })
}

/// What of `tree` is solid, a grammar's terminals among it: nothing that
/// moves, nor what hangs on it.
fn solid(tree: &Generator) -> Vec<(Transform, Collider)> {
    fn at_rest(node: &mut Generator) {
        let moves = |node: &Generator| {
            node.moving_spin().is_some()
                || node.moving_slide().is_some()
                || node.moving_swell().is_some()
        };
        node.children.retain(|child| !moves(child));
        node.children.iter_mut().for_each(at_rest);
    }
    fn grammars(node: &Generator, under: Transform, out: &mut Vec<(Transform, Collider)>) {
        let at = under * Transform::from(&node.transform);
        if let Some(def) = node.kind.shape_def() {
            out.extend(crate::world_builder::solid_of(&def).map(|solid| (at, solid)));
        }
        for child in &node.children {
            grammars(child, at, out);
        }
    }
    let mut tree = tree.clone();
    at_rest(&mut tree);
    let mut out = solid_parts(&tree);
    grammars(&tree, Transform::IDENTITY, &mut out);
    out
}

/// The panes of `tree` that stand still, each in its own frame and where it is.
fn panes(tree: &Generator) -> Vec<(Transform, Bounds)> {
    fn walk(node: &Generator, under: Transform, out: &mut Vec<(Transform, Bounds)>) {
        if opens(node) {
            return;
        }
        let at = under * Transform::from(&node.transform);
        if crate::world_builder::glazes(&node.kind) {
            out.extend(mesh_bounds(&node.kind, &Transform::IDENTITY).map(|pane| (at, pane)));
        }
        for child in &node.children {
            walk(child, at, out);
        }
    }
    let mut out = Vec::new();
    walk(tree, Transform::IDENTITY, &mut out);
    out
}

/// How a walk into a house ended.
struct Walked {
    /// How far it came behind the door, and how high over the street (m).
    behind: f32,
    feet: f32,
    /// What lies ahead of where it ended, in the house's own frame.
    ahead: Vec<String>,
}

/// What a body whose feet are at `feet` would meet within a pace, each once:
/// where, in the frame of `house`, and how large the solid is.
fn what_is_ahead(bench: &mut WalkBench, feet: Vec3, house: Transform) -> Vec<String> {
    use bevy::ecs::system::RunSystemOnce;
    let into = house.compute_affine().inverse();
    let look = move |spatial: SpatialQuery, solids: Query<&ColliderAabb>| {
        let mut met: Vec<(Entity, String)> = Vec::new();
        for up in [0.05f32, 0.2, 0.35, 0.6, 1.0, 1.4, 1.75] {
            for side in [-0.25f32, 0.0, 0.25] {
                let from = feet + Vec3::new(side, up, 0.0);
                let none = SpatialQueryFilter::default();
                let far = spatial.ray_hits(from, Dir3::NEG_Z, 1.0, 8, true, &none);
                for hit in far.iter().filter(|hit| hit.distance > 0.0) {
                    if met.iter().any(|(one, _)| *one == hit.entity) {
                        continue;
                    }
                    let at = into.transform_point3(from + Vec3::NEG_Z * hit.distance);
                    let of = solids.get(hit.entity).map(|solid| {
                        let (a, b) = (
                            into.transform_point3(solid.min),
                            into.transform_point3(solid.max),
                        );
                        (a.min(b), a.max(b))
                    });
                    met.push((
                        hit.entity,
                        format!("{up} up, {side} aside: at {at:.2} of {of:.2?}"),
                    ));
                }
            }
        }
        met.into_iter().map(|(_, what)| what).collect::<Vec<_>>()
    };
    bench.world_mut().run_system_once(look).expect("it looks")
}

/// Walk from the street at the `door` of `tree`, `scale` times its size and
/// sunk by `sunk`, until one is in, or for twelve seconds.
fn walk_into(tree: &Generator, door: Vec3, scale: f32, sunk: f32) -> Walked {
    let record = person();
    let mut bench = WalkBench::standing(&record, 0.0, 0.0);
    let stood = bench.position().y;
    let door = door * scale;
    let turn = Quat::from_rotation_y(std::f32::consts::PI);
    let house = Transform::from_xyz(door.x, -sunk, -FROM_M + door.z)
        .with_rotation(turn)
        .with_scale(Vec3::splat(scale));
    for (at, collider) in solid(tree) {
        bench
            .world_mut()
            .spawn((RigidBody::Static, collider, house * at));
    }
    bench.step();
    bench.hold(&[KeyCode::KeyW]);
    let behind = |bench: &WalkBench| -FROM_M - bench.position().z;
    for _ in 0..(12.0 * BENCH_HZ) as usize {
        bench.step();
        if behind(&bench) >= IN_M {
            break;
        }
    }
    let (at, feet) = (bench.position(), bench.position().y - stood);
    let ahead = if behind(&bench) < IN_M {
        what_is_ahead(&mut bench, at - Vec3::Y * stood, house)
    } else {
        Vec::new()
    };
    Walked {
        behind: behind(&bench),
        feet,
        ahead,
    }
}

/// The sizes a seeded world stands `entry` at: in a street, and where it leads
/// its place.
fn sizes(entry: &dyn CatalogueEntry) -> Vec<f32> {
    let mut sizes = vec![0.95, 1.0];
    if let Some([least, most]) = sizes_as_a_lead(entry.slug()) {
        sizes.extend([0.0, 0.25, 0.5, 0.75, 1.0].map(|t| least + (most - least) * t));
    }
    sizes
}

#[test]
fn every_open_house_lets_a_person_in() {
    let (mut houses, mut shut) = (0, Vec::new());
    for entry in entries().iter() {
        let Some(deep) = entry.walk_in() else {
            continue;
        };
        houses += 1;
        let tree = entry.build("did:plc:indoors");
        let door = street_door(&tree).center();
        for scale in sizes(*entry) {
            let sunk = member_sink(Some(deep), scale);
            for falls in [0.0, FALLS_M] {
                let way = walk_into(&tree, door, scale, sunk - falls);
                let floor = (deep + 0.06) * scale - sunk + falls;
                let line = format!(
                    "{:<16} x{scale:<5.3} sunk {sunk:.2} falls {falls:.1}: {:+.2} m behind the \
                     door, {:+.2} m up, the floor at {floor:+.2}",
                    entry.slug(),
                    way.behind,
                    way.feet
                );
                println!("{line}");
                if way.behind < IN_M {
                    for what in &way.ahead {
                        println!("    {what}");
                    }
                    shut.push(line);
                }
            }
        }
    }
    assert!(houses >= 8, "only {houses} houses");
    assert!(shut.is_empty(), "nobody gets in:\n  {}", shut.join("\n  "));
}

/// Of the places in the room of `entry` a person can stand in, how many there
/// are and at how many the camera is in the room with them.
fn places_within(entry: &dyn CatalogueEntry) -> (usize, usize) {
    use bevy::camera::primitives::Aabb;
    use bevy::ecs::system::RunSystemOnce;
    use std::collections::BTreeSet;
    /// Half a pace, and the middle of a person over the floor.
    const STEP: f32 = 0.5;
    const MIDDLE: f32 = 0.9;
    /// Over a stool and under a sill.
    const SHIN: f32 = 0.45;
    let tree = entry.build("did:plc:indoors");
    let door = street_door(&tree);
    let floor = entry.walk_in().expect("one walks in") + 0.06;
    let mut bench = WalkBench::standing(&person(), 0.0, 60.0);
    let world = bench.world_mut();
    for (at, collider) in solid(&tree) {
        world.spawn((RigidBody::Static, collider, at));
    }
    for (at, pane) in panes(&tree) {
        let pane = Aabb::from_min_max(pane.min, pane.max);
        world.spawn((
            crate::world_builder::Pane,
            at,
            GlobalTransform::from(at),
            pane,
        ));
    }
    bench.step();
    let look = move |solids: crate::camera::Solids| {
        let middle = |[x, z]: [i32; 2]| {
            let back = Vec3::new(x as f32 * STEP, floor + MIDDLE, z as f32 * STEP);
            Vec3::new(door.center().x, 0.0, door.max.z + 0.75) + back
        };
        // Over the floor of the house, under its ceiling, and not in a wall.
        let stands = |at: Vec3| {
            solids.off(at, Dir3::Y, 20.0).is_some_and(|up| up > 0.3)
                && solids
                    .off(at, Dir3::NEG_Y, MIDDLE + 0.3)
                    .is_some_and(|down| down > 0.1)
        };
        let goes_on = |place: [i32; 2]| {
            [[1, 0], [-1, 0], [0, 1], [0, -1]]
                .map(|[dx, dz]| [place[0] + dx, place[1] + dz])
                .into_iter()
                .filter(|&there| {
                    let (from, to) = (middle(place), middle(there));
                    let way = Dir3::new(to - from).expect("half a pace");
                    let free = |down: f32| solids.off(from - Vec3::Y * down, way, STEP).is_none();
                    there[1] >= 0 && free(0.0) && free(MIDDLE - SHIN) && stands(to)
                })
                .collect::<Vec<_>>()
        };
        // From the first place behind the door with room to turn round in.
        let first = (0..6)
            .flat_map(|z| [0, 1, -1, 2, -2].map(|x| [x, z]))
            .find(|&place| stands(middle(place)) && goes_on(place).len() >= 3);
        let mut next = Vec::from_iter(first);
        let mut seen = BTreeSet::from_iter(first);
        while let Some(place) = next.pop() {
            for there in goes_on(place) {
                if seen.len() < 2000 && seen.insert(there) {
                    next.push(there);
                }
            }
        }
        let inside = seen
            .iter()
            .filter(|&&place| solids.is_a_room(middle(place)))
            .count();
        (seen.len(), inside)
    };
    bench.world_mut().run_system_once(look).expect("it looks")
}

/// Behind its door a house is a room to the camera as well, which stands in it
/// with whoever is there. A bar on the beach has no walls to speak of, and who
/// sits there is seen from the beach.
#[test]
fn the_camera_stands_in_every_open_house() {
    const NO_WALLS: [&str; 1] = ["parasol_bar"];
    let mut out = Vec::new();
    for entry in entries().iter().filter(|one| one.walk_in().is_some()) {
        let (places, inside) = places_within(*entry);
        let line = format!("{:<16} {inside} of {places}", entry.slug());
        println!("{line}");
        if places < 20 || inside * 10 < places * 7 && !NO_WALLS.contains(&entry.slug()) {
            out.push(line);
        }
    }
    assert!(out.is_empty(), "seen from without:\n  {}", out.join("\n  "));
}

/// Where a world fought, a third of a house's parts are down, one of which may
/// lie in the way: most doors let one in all the same, and who is in stands on
/// the floor.
#[test]
fn most_open_houses_let_a_person_in_where_a_world_fought() {
    const SEEDS: u64 = 4;
    let (mut ways, mut shut) = (0, Vec::new());
    for entry in entries().iter() {
        let Some(deep) = entry.walk_in() else {
            continue;
        };
        let whole = entry.build("did:plc:indoors");
        let door = street_door(&whole).center();
        let sunk = member_sink(Some(deep), 1.0);
        for seed in 0..SEEDS {
            let mut tree = whole.clone();
            crate::pds::ruin::apply_ruin_level(&mut tree, 1.0, seed, entry.ruin_bounds());
            let way = walk_into(&tree, door, 1.0, sunk);
            let floor = deep + 0.06 - sunk;
            let line = format!(
                "{:<16} ruined by seed {seed}: {:+.2} m behind the door, {:+.2} m up, the floor \
                 at {floor:+.2}",
                entry.slug(),
                way.behind,
                way.feet
            );
            println!("{line}");
            ways += 1;
            if way.behind < IN_M || way.feet < floor - 0.05 {
                for what in &way.ahead {
                    println!("    {what}");
                }
                shut.push(line);
            }
        }
    }
    assert!(
        shut.len() * 4 <= ways,
        "{} of {ways} ways in are shut:\n  {}",
        shut.len(),
        shut.join("\n  ")
    );
}
