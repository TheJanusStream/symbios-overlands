//! What is looked for wherever the ground and a tunnel meet: a gap to fall
//! through, a step to stumble over, a floor nobody knows of.

use avian3d::prelude::RigidBody;
use bevy::prelude::*;
use bevy_symbios_ground::{HeightMap, build_heightfield_collider};

use super::*;
use crate::pds::{Fp, LandShapeKind, ShapedPiece, TunnelEnd, TunnelMade, limits};

/// A ridge 30 m high along the world's Z, on land that is never flat.
pub(crate) fn ridge() -> HeightMap {
    let mut hm = HeightMap::new(129, 129, 2.0);
    for z in 0..129 {
        for x in 0..129 {
            let at = Vec2::new(x as f32, z as f32) * 2.0 - 128.0;
            let hill = 30.0 * (-(at.x / 24.0).powi(2)).exp();
            let rough = (at.x * 0.31).sin() * 0.4 + (at.y * 0.23 + at.x * 0.1).cos() * 0.5;
            hm.set(x, z, 10.0 + hill + rough);
        }
    }
    hm
}

fn tunnel(points: &[[f32; 2]], made: TunnelMade) -> ShapedPiece {
    let mut piece = ShapedPiece::new(LandShapeKind::Tunnel, points.iter().copied());
    piece.made = made;
    piece
}

/// The plainest one there is, through [`ridge`].
pub(crate) fn through() -> ShapedPiece {
    tunnel(&[[-52.0, 3.0], [50.0, -6.0]], TunnelMade::Rock)
}

/// A straight way through the ridge, a bent one, one beside it at a slant and
/// a cave.
fn pieces() -> Vec<(&'static str, Vec<ShapedPiece>)> {
    let straight = |made| tunnel(&[[-52.0, 3.0], [50.0, -6.0]], made);
    let mut cave = tunnel(&[[-48.0, -40.0], [-4.0, -38.0]], TunnelMade::Rock);
    cave.end = TunnelEnd::Cave;
    let mut wide = straight(TunnelMade::Concrete);
    wide.width = Fp(9.0);
    wide.height = Fp(6.0);
    vec![
        ("rock", vec![straight(TunnelMade::Rock)]),
        ("stone", vec![straight(TunnelMade::Stone)]),
        ("timber", vec![straight(TunnelMade::Timber)]),
        ("wide", vec![wide]),
        ("metal", vec![straight(TunnelMade::Metal)]),
        (
            "bent",
            vec![tunnel(
                &[[-50.0, -20.0], [-8.0, -2.0], [12.0, 24.0], [55.0, 20.0]],
                TunnelMade::Rock,
            )],
        ),
        ("cave", vec![cave.clone()]),
        (
            "crossing",
            vec![
                straight(TunnelMade::Rock),
                tunnel(&[[-50.0, -25.0], [52.0, 28.0]], TunnelMade::Rock),
                cave,
            ],
        ),
    ]
}

struct Solid(Vec<Collider>);

impl Solid {
    fn of(hm: &HeightMap, dug: &Dug) -> Self {
        let mut all = vec![dug.open_collider(&build_heightfield_collider(hm))];
        all.extend(dug.colliders.iter().map(|(collider, _)| collider.clone()));
        Self(all)
    }

    fn hit(&self, from: Vec3, way: Vec3, far: f32) -> Option<f32> {
        self.0
            .iter()
            .filter_map(|collider| {
                collider
                    .cast_ray(Vec3::ZERO, Quat::IDENTITY, from, way, far, true)
                    .map(|(far, _)| far)
            })
            .min_by(f32::total_cmp)
    }

    /// How far a body's foot falls from `from`. A ray that runs down the very
    /// edge two triangles share may miss both of them: a slit counts from 2 mm.
    fn drop(&self, from: Vec3, far: f32) -> Option<f32> {
        [Vec3::ZERO, Vec3::X, Vec3::NEG_X, Vec3::Z, Vec3::NEG_Z]
            .iter()
            .filter_map(|way| self.hit(from + *way * 0.002, Vec3::NEG_Y, far))
            .min_by(f32::total_cmp)
    }
}

fn dug(name: &str, hm: &HeightMap, pieces: &[ShapedPiece]) -> Dug {
    let dug = dig(hm, pieces, None).expect("a tunnel");
    for told in dug.plan.told() {
        assert!(told.is_ok(), "{name}: {told:?}");
    }
    dug
}

#[test]
fn a_way_through_has_two_mouths_and_a_cave_one() {
    let hm = ridge();
    for (name, pieces) in pieces() {
        let dug = dug(name, &hm, &pieces);
        for (told, piece) in dug.plan.told().iter().zip(&pieces) {
            let told = told.as_ref().expect("dug");
            let cave = piece.end == TunnelEnd::Cave;
            assert_eq!(told.cave, cave, "{name}");
            assert_eq!(told.mouths.len(), if cave { 1 } else { 2 }, "{name}");
            for mouth in &told.mouths {
                let land = super::super::ground_height(&hm, mouth.x, mouth.z);
                assert!(land > mouth.y, "{name}: the hill is over its mouth");
            }
            let inside = dug.plan.at(told.end + Vec3::Y, || {
                super::super::ground_height(&hm, told.end.x, told.end.z)
            });
            if cave {
                let inside = inside.expect("its chamber");
                assert!(
                    inside.covered && inside.daylight < 0.1,
                    "{name}: {inside:?}"
                );
            }
        }
    }
}

#[test]
fn what_cannot_be_dug_says_why() {
    let hm = ridge();
    let why = |piece: ShapedPiece, sea| {
        dig(&hm, &[piece], sea).expect("asked for").plan.told()[0].clone()
    };
    let rock = |points: &[[f32; 2]]| tunnel(points, TunnelMade::Rock);
    assert_eq!(
        why(rock(&[[0.0, 0.0], [2.0, 0.0]]), None),
        Err(Why::TooShort)
    );
    assert_eq!(
        why(rock(&[[-100.0, -50.0], [-100.0, 50.0]]), None),
        Err(Why::NoHill)
    );
    assert_eq!(
        why(rock(&[[-52.0, 0.0], [50.0, 0.0]]), Some(20.0)),
        Err(Why::Drowned)
    );
    assert!(dig(&hm, &[], None).is_none(), "no tunnel pays nothing");
}

/// A body dropped anywhere along the way lands: on the land, or on the
/// tunnel's floor, and never under either.
#[test]
fn nothing_falls_through_anywhere_along_the_way() {
    let hm = ridge();
    for (name, pieces) in pieces() {
        let dug = dug(name, &hm, &pieces);
        let solid = Solid::of(&hm, &dug);
        let land = |at: Vec2| super::super::ground_height(&hm, at.x, at.y);
        let mut inside = 0;
        for cell in &dug.plan.cells {
            let [a, b, c] = cell.plan.map(|p| p.as_vec2());
            for (s, t) in [
                (0.0, 0.0),
                (0.5, 0.5),
                (0.5, 0.0),
                (0.33, 0.33),
                (0.01, 0.98),
            ] {
                let at = a + (b - a) * s + (c - a) * t;
                let ground = land(at);
                // From the sky.
                let from = Vec3::new(at.x, 90.0, at.y);
                let fell = solid
                    .drop(from, 200.0)
                    .unwrap_or_else(|| panic!("{name}: fell from the sky at {at}"));
                let floor = dug.plan.floor_under(at, ground);
                let low = ground.min(floor.unwrap_or(ground));
                assert!(
                    90.0 - fell > low - 0.02,
                    "{name}: {at} lands {}, under {low}",
                    90.0 - fell
                );
                // From a hand's breadth over the floor, inside.
                let p = Vec3::new(at.x, cell.floor.at(at.as_dvec2()) as f32 + 0.3, at.y);
                let Some(within) = dug.plan.at(p, || ground) else {
                    continue;
                };
                inside += 1;
                let fell = solid
                    .drop(p, 50.0)
                    .unwrap_or_else(|| panic!("{name}: fell through the floor at {p}"));
                assert!(
                    fell < p.y - within.floor + 0.02,
                    "{name}: {p} lands {fell} below, its floor at {}",
                    within.floor
                );
            }
        }
        assert!(inside > 300, "{name}: {inside} places tried inside");
    }
}

/// From inside, whichever way one looks, there is a wall or the open air: no
/// ray gets into the hill.
#[test]
fn there_is_no_gap_between_the_hole_and_the_walls() {
    let hm = ridge();
    for (name, pieces) in pieces() {
        let dug = dug(name, &hm, &pieces);
        let solid = Solid::of(&hm, &dug);
        let land = |p: Vec3| super::super::ground_height(&hm, p.x, p.z);
        for (n, cell) in dug.plan.cells.iter().enumerate().step_by(3) {
            let at = ((cell.plan[0] + cell.plan[1] + cell.plan[2]) / 3.0).as_vec2();
            let p = Vec3::new(at.x, cell.floor.at(at.as_dvec2()) as f32 + 0.9, at.y);
            if dug.plan.at(p, || land(p)).is_none() {
                continue;
            }
            for k in 0..40 {
                let up = 1.0 - 2.0 * (k as f32 + 0.5) / 40.0;
                let turn = (k as f32 + n as f32 * 0.37) * 2.399_963;
                let flat = (1.0 - up * up).sqrt();
                let way = Vec3::new(flat * turn.cos(), up, flat * turn.sin());
                let far = solid.hit(p, way, 60.0).unwrap_or(60.0);
                // As far as it flies it is over the land or in a tunnel.
                let steps = (far / 0.2) as usize;
                for step in 1..steps {
                    let q = p + way * (step as f32 * 0.2);
                    if q.x.abs().max(q.z.abs()) > 127.0 {
                        break;
                    }
                    assert!(
                        q.y > land(q) - 0.05 || dug.plan.near(q, 0.05),
                        "{name}: from {p} along {way} into the hill at {q}, {} under it",
                        land(q) - q.y
                    );
                }
            }
        }
    }
}

/// The land over a tunnel is whole, and one walks on it as before.
#[test]
fn the_hill_over_it_is_whole() {
    let hm = ridge();
    for (name, pieces) in pieces() {
        let dug = dug(name, &hm, &pieces);
        let solid = Solid::of(&hm, &dug);
        let mut over = 0;
        for (tri, _) in dug.plan.roofed() {
            let at = (tri[0] + tri[1] + tri[2]) / 3.0;
            let ground = super::super::ground_height(&hm, at.x, at.y);
            let fell = solid
                .drop(Vec3::new(at.x, 90.0, at.y), 200.0)
                .expect("the hill");
            // A frame may stand on it, a hole may not be in it.
            assert!(
                90.0 - fell > ground - 0.02,
                "{name}: a hole over it at {at}"
            );
            assert!(!dug.plan.opens_at(at) || 90.0 - fell > ground - 0.02);
            let p = Vec3::new(at.x, ground + 0.5, at.y);
            assert_eq!(dug.plan.at(p, || ground), None, "{name}: on the hill");
            over += 1;
        }
        assert!(over > 50, "{name}: {over}");
    }
}

/// One steps from the land onto the floor, not over a sill.
#[test]
fn there_is_no_step_on_the_threshold() {
    let hm = ridge();
    for (name, pieces) in pieces() {
        let dug = dug(name, &hm, &pieces);
        let solid = Solid::of(&hm, &dug);
        for told in dug.plan.told() {
            let told = told.as_ref().expect("dug");
            for (n, mouth) in told.mouths.iter().enumerate() {
                let into = match told.mouths.get(1 - n) {
                    Some(other) => (*other - *mouth).with_y(0.0).normalize(),
                    None => (told.end - *mouth).with_y(0.0).normalize(),
                };
                let mut before: Option<f32> = None;
                for step in -80..40 {
                    let at = *mouth + into * (step as f32 * 0.05);
                    let from = at.with_y(mouth.y + 1.2);
                    if from.y < super::super::ground_height(&hm, at.x, at.z)
                        && dug.plan.at(from, || f32::MAX).is_none()
                    {
                        before = None;
                        continue;
                    }
                    let y = from.y - solid.drop(from, 20.0).expect("ground");
                    if let Some(before) = before {
                        assert!(
                            (y - before).abs() < 0.08,
                            "{name}: a step of {} at {at}",
                            y - before
                        );
                    }
                    before = Some(y);
                }
            }
        }
    }
}

/// What is drawn is what bears: the opened mesh has whole triangles, its new
/// corners look as the old ones did, and its tangents run as the tunnel's.
#[test]
fn the_opened_mesh_is_whole() {
    let hm = ridge();
    let heights = super::super::FinishedHeightMap(hm.clone(), None);
    let mut mesh = super::super::heightmap::mesh_of(&heights.0);
    let faces = mesh.indices().expect("faces").len();
    let old = mesh.count_vertices();
    let dug = dug("rock", &hm, &pieces()[0].1);
    dug.open_mesh(&mut mesh, &hm);
    assert!(!dug.gone.is_empty());
    let new = mesh.count_vertices();
    assert_eq!(
        mesh.indices().expect("faces").len(),
        faces - dug.gone.len() * 3 + (new - old)
    );
    assert!(mesh.indices().expect("faces").iter().all(|n| n < new));
    for (attribute, values) in mesh.attributes() {
        assert_eq!(values.len(), new, "{}", attribute.name);
    }
    let Some(VertexAttributeValues::Float32x4(tangents)) = mesh.attribute(Mesh::ATTRIBUTE_TANGENT)
    else {
        panic!("tangents");
    };
    assert!(tangents.iter().all(|t| t[3] == GROUND_TANGENT));
    let Some(VertexAttributeValues::Float32x3(places)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION)
    else {
        panic!("positions");
    };
    for p in &places[old..] {
        let land = super::super::ground_height(&hm, p[0] - 128.0, p[2] - 128.0);
        assert!((land - p[1]).abs() < 0.02, "{p:?} on the land at {land}");
    }
    // Every triangle faces up still.
    let Some(Indices::U32(indices)) = mesh.indices() else {
        panic!("indices");
    };
    for face in indices[indices.len() - (new - old)..].chunks(3) {
        let [a, b, c] = [0, 1, 2].map(|n| Vec3::from_array(places[face[n] as usize]));
        assert!((b - a).cross(c - a).y > -1e-3, "{a} {b} {c}");
    }
    for part in &dug.parts {
        let (at, normal) = (
            part.mesh
                .attribute(Mesh::ATTRIBUTE_POSITION)
                .expect("places"),
            part.mesh
                .attribute(Mesh::ATTRIBUTE_NORMAL)
                .expect("normals"),
        );
        let (VertexAttributeValues::Float32x3(at), VertexAttributeValues::Float32x3(normal)) =
            (at, normal)
        else {
            panic!("three numbers each");
        };
        for (at, normal) in at.chunks(3).zip(normal.chunks(3)) {
            let [a, b, c] = [0, 1, 2].map(|n| Vec3::from_array(at[n]));
            let out = (b - a).cross(c - a);
            let drawn: Vec3 = normal.iter().map(|&n| Vec3::from_array(n)).sum();
            assert!(out.dot(drawn) > -1e-3, "its back is turned at {a}");
        }
    }
}

/// Stand what was dug into a bench's world, as the game lays it: the ground
/// and the tunnel's own parts under one static body.
fn stand(world: &mut World, hm: &HeightMap, dug: &Dug) {
    for collider in Solid::of(hm, dug).0 {
        world.spawn((RigidBody::Static, collider, Transform::IDENTITY));
    }
}

/// From the land into the hill and out on the other side with the throttle
/// held: no sill throws the car, no seam of the floor stops it.
#[test]
fn a_car_drives_through() {
    use crate::player::sim::DriveBench;
    let mut record = crate::vehicles::avatar_for_did("did:plc:tunnel");
    record.locomotion = crate::pds::LocomotionConfig::Car(Default::default());
    let hm = ridge();
    for (name, pieces) in pieces()
        .into_iter()
        .filter(|(name, _)| *name != "bent" && *name != "cave")
    {
        let mut pieces = pieces;
        pieces[0].width = Fp(6.0);
        let dug = dug(name, &hm, &pieces[..1]);
        let told = dug.plan.told()[0].as_ref().expect("dug");
        let into = (told.mouths[1] - told.mouths[0]).with_y(0.0).normalize();
        for speed in [4.0, 10.0, 18.0] {
            let from = told.mouths[0] - into * 6.0;
            let land = super::super::ground_height(&hm, from.x, from.z);
            let at = Transform::from_translation(from.with_y(land + 1.4)).looking_to(into, Vec3::Y);
            let mut bench = DriveBench::new(&record, at);
            stand(bench.world_mut(), &hm, &dug);
            bench.run(0.5);
            let far = (told.mouths[1] - told.mouths[0]).with_y(0.0).length();
            let mut slowest = f32::MAX;
            let mut through = false;
            for _ in 0..(40.0 * crate::player::sim::BENCH_HZ) as usize {
                let p = bench.position();
                let along = (p - told.mouths[0]).dot(into);
                if along < -3.0 {
                    bench.set_velocity(into * speed + Vec3::Y * bench.velocity().y);
                }
                bench.hold(if bench.velocity().length() < speed {
                    &[KeyCode::KeyW]
                } else {
                    &[]
                });
                bench.step();
                if along > 0.0 && along < far {
                    slowest = slowest.min(bench.velocity().dot(into));
                    let ground = super::super::ground_height(&hm, p.x, p.z);
                    assert!(
                        dug.plan.at(p, || ground).is_some() || p.y > ground,
                        "{name} at {speed} m/s: the car is in the hill at {p}"
                    );
                }
                if along > far + 3.0 {
                    through = true;
                    break;
                }
            }
            assert!(
                through,
                "{name} at {speed} m/s: stuck at {}",
                bench.position()
            );
            assert!(
                slowest > speed * 0.6,
                "{name} at {speed} m/s: down to {slowest} on the way"
            );
        }
    }
}

/// The one question everybody asks, as they ask it: the floor for somebody
/// inside, the land for somebody on the hill or beside it.
#[test]
fn the_floor_inside_is_not_the_hill_over_it() {
    let hm = ridge();
    let dug = dug("rock", &hm, &[through()]);
    let told = dug.plan.told()[0].as_ref().expect("dug").clone();
    let ground =
        super::super::FinishedHeightMap(hm, super::super::Beside::of(None, Some(dug.plan.clone())));
    let deep = (told.mouths[0] + told.mouths[1]) / 2.0;
    let land = ground.world_height_at(deep.x, deep.z);
    assert!(land > deep.y + 15.0, "deep in the hill");
    let feet = deep + Vec3::Y * 0.1;
    assert!((ground.floor_at(feet) - deep.y).abs() < 0.6);
    let inside = ground.in_tunnel(feet + Vec3::Y).expect("inside");
    assert!(inside.covered && inside.daylight < 0.2, "{inside:?}");
    assert_eq!(
        ground.floor_at(deep.with_y(land + 1.0)),
        land,
        "on the hill"
    );
    assert_eq!(ground.in_tunnel(deep.with_y(land + 1.0)), None);
    assert_eq!(
        ground.in_tunnel(deep.with_y(land - 3.0)),
        None,
        "in the rock"
    );
    // Set down there by a landing or a link that says how high.
    assert_eq!(
        ground.stands_at(deep.x, Some(deep.y + 1.0), deep.z),
        (ground.floor_at(feet), Vec3::Y)
    );
    assert_eq!(ground.stands_at(deep.x, None, deep.z).0, land);
    // An arm's length into the wall is no hill to climb.
    assert!(ground.floor_for(feet, deep.x, deep.z + 6.0) < deep.y + 1.0);
    // Nothing is set down in the open cut, and everything over the hill is.
    assert!(!ground.opens_at(deep.xz()));
    let open = dug.plan.cells.iter().any(|cell| {
        let [a, b, c] = cell.plan.map(|p| p.as_vec2());
        ground.opens_at((a + b + c) / 3.0)
    });
    assert!(open, "its mouths");
}

/// Nobody begins a tunnel in a lake, and one is dug under a lake.
#[test]
fn a_tunnel_does_not_begin_in_a_lake() {
    use crate::water::{WaterPlane, WaterSurfaces};
    let hm = ridge();
    let sketched = |level: f32| {
        let water = WaterSurfaces {
            planes: vec![WaterPlane {
                world_from_local: Transform::from_xyz(0.0, level, 0.0),
                local_half_extents: Vec2::splat(120.0),
                flow_strength: 0.0,
                owner: WaterPlane::NO_OWNER,
                cells: None,
                depth: None,
                withheld: false,
            }],
            ..Default::default()
        };
        sketch(&hm, &through(), None, Some(&water)).map(|_| ())
    };
    assert_eq!(sketched(5.0), Ok(()));
    assert_eq!(sketched(14.0), Err(Why::Drowned));
}

/// A pile of tunnels in one place, which would hold every visitor up for
/// seconds, is dug as far as it is cheap; one says so that is left out. As
/// many side by side are no trouble.
#[test]
fn a_pile_of_tunnels_is_not_dug_to_the_bottom() {
    let hm = ridge();
    let across = |z: f32| {
        let mut piece = tunnel(&[[-52.0, z], [50.0, z]], TunnelMade::Timber);
        piece.width = Fp(3.0);
        piece
    };
    let dug = |step: f32| {
        let pieces: Vec<_> = (0..limits::MAX_TUNNELS)
            .map(|n| across(n as f32 * step - step * 16.0))
            .collect();
        let plan = dig(&hm, &pieces, None).expect("dug").plan;
        let there = plan.told().iter().filter(|told| told.is_ok()).count();
        for (piece, told) in pieces.iter().zip(plan.told()) {
            assert_eq!(plan.left_out(piece), told.as_ref().err().copied());
        }
        (there, plan.told().last().cloned().expect("the last"))
    };
    let (beside, _) = dug(7.0);
    assert_eq!(beside, limits::MAX_TUNNELS);
    let (piled, last) = dug(0.05);
    assert!((2..limits::MAX_TUNNELS).contains(&piled), "{piled}");
    assert_eq!(last, Err(Why::TooMany));
}

/// Whoever stands on the hill just over a mouth stands on the hill, however
/// thin the land is there: not on the floor of the tunnel under it.
#[test]
fn on_the_thin_edge_over_a_mouth_one_is_on_the_hill() {
    let hm = ridge();
    let plan = dug("rock", &hm, &[through()]).plan;
    let mut asked = 0;
    for cell in &plan.cells {
        let [a, b, c] = cell.plan.map(|p| p.as_vec2());
        for (s, t) in
            (0..=6).flat_map(|i| (0..=6 - i).map(move |j| (i as f32 / 6.0, j as f32 / 6.0)))
        {
            let at = a + (b - a) * s + (c - a) * t;
            let land = super::super::ground_height(&hm, at.x, at.y);
            if land <= cell.vault.at(at.as_dvec2()) as f32 + 0.03 {
                continue;
            }
            for up in [0.0, 0.4] {
                let p = Vec3::new(at.x, land + up, at.y);
                assert_eq!(plan.at(p, || land), None, "{p}, the land at {land}");
                asked += 1;
            }
        }
    }
    assert!(asked > 10_000, "{asked}");
}

/// A cave whose way comes round again to where its own chamber lies: the
/// chamber opens to it and stands no wall across.
#[test]
fn a_chamber_over_its_own_way_in_is_open_to_it() {
    let mut hm = HeightMap::new(257, 257, 2.0);
    for (x, z) in (0..257).flat_map(|z| (0..257).map(move |x| (x, z))) {
        let east = x as f32 * 2.0 - 256.0;
        hm.set(x, z, 10.0 + 60.0 * ((east + 90.0) / 30.0).clamp(0.0, 1.0));
    }
    for hall in [4.0, 18.0, 22.0] {
        let line = [
            [-95.0, 0.0],
            [15.0, 0.0],
            [25.0, 10.0],
            [15.0, 20.0],
            [-10.0, 20.0],
        ];
        let mut cave = tunnel(&line, TunnelMade::Rock);
        cave.end = TunnelEnd::Cave;
        cave.sides = Fp(hall);
        let dug = dug("round", &hm, &[cave]);
        let inside = Solid(dug.colliders.iter().map(|(c, _)| c.clone()).collect());
        let wall = inside.hit(Vec3::new(-80.0, 11.2, 0.0), Vec3::X, 92.0);
        assert_eq!(wall, None, "a chamber of {hall} m walls its way off");
    }
}

/// Squares of two centimetres, as a record may ask for: a tunnel there would
/// hold a visitor up for seconds and is left out. One through land of eight
/// centimetres is dug.
#[test]
fn land_of_the_finest_squares_is_left_whole() {
    let dug = |squares: usize| {
        let cell = 20.0 / squares as f32;
        let mut hm = HeightMap::new(squares + 1, squares + 1, cell);
        for (x, z) in (0..=squares).flat_map(|z| (0..=squares).map(move |x| (x, z))) {
            let east = (x as f32 * cell - 10.0).abs();
            hm.set(x, z, if east > 7.0 { 10.0 } else { 13.0 });
        }
        let mut piece = tunnel(&[[-7.6, 0.0], [7.6, 0.0]], TunnelMade::Rock);
        piece.width = Fp(2.0);
        piece.height = Fp(2.0);
        let dug = dig(&hm, &[piece], None).expect("asked for");
        dug.plan.told()[0].clone().map(|_| ())
    };
    assert_eq!(dug(256), Ok(()));
    assert_eq!(dug(1024), Err(Why::TooMany));
}

/// Any tunnels through any land: nothing panics, and nobody falls through.
#[test]
fn nobody_falls_through_any_tunnel() {
    let luck = |n: &mut u32| {
        *n = n.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (*n >> 8) as f32 / (1 << 24) as f32
    };
    let mut ways = 0;
    for seed in 0..30_u32 {
        let mut n = seed.wrapping_mul(7919) + 1;
        let cell = [0.5, 1.0, 2.0, 3.7, 8.0][seed as usize % 5];
        let half = 48.0 * cell;
        let waves: Vec<[f32; 4]> = (0..5)
            .map(|_| [12.0 / half, 12.0 / half, 6.3, half * 0.12].map(|most| luck(&mut n) * most))
            .collect();
        let mut hm = HeightMap::new(97, 97, cell);
        for (x, z) in (0..97).flat_map(|z| (0..97).map(move |x| (x, z))) {
            let at = Vec2::new(x as f32, z as f32) * cell - half;
            let wave = |w: &[f32; 4]| (at.x * w[0] + at.y * w[1] + w[2]).sin() * w[3];
            hm.set(x, z, 100.0 + waves.iter().map(wave).sum::<f32>());
        }
        let pieces: Vec<ShapedPiece> = (0..1 + seed % 6)
            .map(|_| {
                let ends = 2 + (luck(&mut n) * 3.0) as usize;
                let line: Vec<[f32; 2]> = (0..ends)
                    .map(|_| [(); 2].map(|()| (luck(&mut n) * 1.8 - 0.9) * half))
                    .collect();
                let mut piece = tunnel(&line, TunnelMade::ALL[(luck(&mut n) * 4.99) as usize]);
                piece.width = Fp(1.5 + luck(&mut n) * 9.0);
                piece.height = Fp(2.0 + luck(&mut n) * 6.0);
                piece.sides = Fp(luck(&mut n) * 12.0);
                piece.seed = n;
                piece.end = TunnelEnd::ALL[(luck(&mut n) * 2.99) as usize];
                piece
            })
            .collect();
        let dug = dig(&hm, &pieces, None).expect("asked for");
        ways += dug.plan.told().iter().filter(|told| told.is_ok()).count();
        let solid = Solid::of(&hm, &dug);
        for cell in dug.plan.cells.iter().step_by(5) {
            let [a, b, c] = cell.plan.map(|p| p.as_vec2());
            for (s, t) in [(0.33, 0.33), (0.0, 0.5), (0.02, 0.02)] {
                let at = a + (b - a) * s + (c - a) * t;
                let sky = Vec3::new(at.x, 400.0, at.y);
                assert!(
                    solid.drop(sky, 500.0).is_some(),
                    "{seed}: from the sky at {at}"
                );
                let floor = cell.floor.at(at.as_dvec2()) as f32;
                let p = Vec3::new(at.x, floor + 0.3, at.y);
                let land = super::super::ground_height(&hm, at.x, at.y);
                if dug.plan.at(p, || land).is_some() {
                    assert!(solid.drop(p, 500.0).is_some(), "{seed}: inside at {p}");
                }
            }
        }
    }
    assert!(ways > 20, "{ways}");
}
