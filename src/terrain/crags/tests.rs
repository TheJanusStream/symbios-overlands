//! What holds of the rock whatever it looks like.

use std::sync::Arc;

use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use bevy::tasks::futures_lite::future::block_on;
use bevy_symbios_ground::{HeightMap, SplatMapper, SplatRule};

use super::land::Land;
use super::mesh::Rock;
use super::{Crag, Crags, Form, Mason, STONES, has_rock, rubble};
use crate::camera::WorldCamera;
use crate::config::terrain::crags as cfg;
use crate::ground_cover::{CoverMask, GroundCover, GroundFrame, ShelterMap};
use crate::pace::Pace;
use crate::pds::RoomRecord;
use crate::state::{EditableRecord, LiveRoomRecord};
use crate::terrain::{FinishedHeightMap, SplatMaterialHandle, TerrainMesh};

/// A land 128 m a side with a wall 24 m high across it, rising over 14 m to
/// the east from `x` = -7.
fn walled() -> HeightMap {
    let mut hm = HeightMap::new(65, 65, 2.0);
    for z in 0..65 {
        for x in 0..65 {
            let at = x as f32 * 2.0 - 64.0;
            let roll = (z as f32 * 0.35).sin();
            hm.set(x, z, 24.0 * ((at + 7.0 + roll) / 14.0).clamp(0.0, 1.0));
        }
    }
    hm
}

/// Steep ground in the third layer, the rest in the first.
fn rules() -> SplatMapper {
    let flat = SplatRule::new((-1.0e3, 1.0e3), (0.0, 0.2), 0.5);
    let steep = SplatRule::new((-1.0e3, 1.0e3), (0.2, 1.0), 0.5);
    let none = SplatRule::new((1.0e6, 1.1e6), (0.0, 1.0), 1.0);
    SplatMapper::new([flat, none.clone(), steep, none])
}

fn open() -> CoverMask {
    CoverMask::open(128, 1.0, Vec2::splat(-64.0))
}

fn land(mask: &CoverMask) -> Land {
    survey(&walled(), mask.clone())
}

fn survey(hm: &HeightMap, built: CoverMask) -> Land {
    let mut pace = Pace::at_once();
    block_on(Land::survey(
        hm,
        rules(),
        Arc::new(built),
        None,
        7,
        &mut pace,
    ))
}

/// The rock of each square without its stones.
fn rock(land: &Land, form: Form) -> Vec<(IVec2, Rock)> {
    land.pieces
        .keys()
        .map(|&at| {
            let mut mason = Mason::new(land, at, form);
            for _ in 0..mason.steps {
                assert!(mason.work(land));
            }
            (at, mason.rock)
        })
        .collect()
}

/// The stones alone.
fn stones(land: &Land) -> Rock {
    let mut rock = Rock::up_to(usize::MAX);
    for &at in land.pieces.keys() {
        for row in 0..STONES as i32 {
            let first = at * STONES as i32 + IVec2::Y * row;
            let step = cfg::CHUNK_M / STONES as f32;
            rubble::lay_row(land, first, STONES, step, &mut rock);
        }
    }
    rock
}

/// The wall has rock on it, in both forms, and the level ground below and
/// above it none; nor has a land without a wall.
#[test]
fn rock_lies_on_a_cliff_alone() {
    let wall = land(&open());
    for form in [Form::Near, Form::Plain] {
        let laid: Vec<Vec3> = rock(&wall, form)
            .iter()
            .flat_map(|(_, rock)| rock.corners().to_vec())
            .collect();
        assert!(laid.len() > 1000, "{form:?}: {}", laid.len());
        for at in &laid {
            assert!((-14.0..14.0).contains(&at.x), "{form:?}: rock at {at}");
        }
        let highest = laid.iter().map(|p| p.y).fold(0.0, f32::max);
        assert!(highest > 20.0, "{form:?}: only {highest} m up");
    }
    let low = HeightMap::new(65, 65, 2.0);
    let flat = survey(&low, open());
    assert!(flat.pieces.is_empty());
}

/// It stands out of the ground, never far, and where it ends it is under it.
#[test]
fn rock_stands_out_of_the_hill_and_no_further_than_it_may() {
    let wall = land(&open());
    let most = 2.1 * cfg::LEDGE_MOST + cfg::BUTTRESS_OUT + 0.05;
    for form in [Form::Near, Form::Plain] {
        let mut furthest = 0.0f32;
        for (_, rock) in rock(&wall, form) {
            for &at in rock.corners() {
                let out = (at.y - wall.height(at.xz())) * wall.normal(at.xz()).y;
                assert!(out > -0.3, "{form:?}: {out} m at {at}");
                furthest = furthest.max(out);
            }
        }
        assert!(furthest < most, "{form:?}: {furthest} m out");
        assert!(furthest > 0.5, "{form:?}: only {furthest} m out");
    }
}

/// No hole in it: along every edge inside it another piece goes on, across the
/// seams of its squares as well. Where two beds meet, the joints of one end
/// in the middle of a block of the other, so an edge may meet several.
#[test]
fn rock_has_no_holes() {
    let wall = land(&open());
    for form in [Form::Near, Form::Plain] {
        let mut edges: HashMap<[IVec3; 2], (i32, [Vec3; 2])> = HashMap::default();
        let key = |p: Vec3| (p * 200.0).round().as_ivec3();
        for (_, rock) in rock(&wall, form) {
            for [a, b] in rock.rims() {
                let (from, to) = (key(a), key(b));
                let (ends, way) = if from.to_array() < to.to_array() {
                    ([from, to], 1)
                } else {
                    ([to, from], -1)
                };
                let met = edges.entry(ends).or_insert((0, [a, b]));
                met.0 += way;
            }
        }
        let all = edges.len();
        assert!(all > 1000, "{form:?}: {all}");
        let alone: Vec<[Vec3; 2]> = edges
            .into_iter()
            .filter(|([a, b], (met, _))| a != b && *met != 0)
            .map(|(_, (_, ends))| ends)
            .collect();
        for [a, b] in &alone {
            let middle = a.midpoint(*b);
            if wall.cliff(middle.xz()) < 0.3 || middle.z.abs() > 60.0 {
                continue;
            }
            let gap = alone
                .iter()
                .filter(|[c, d]| (c, d) != (a, b) && (*d - *c).dot(*b - *a) < 0.0)
                .map(|[c, d]| {
                    let along = (*d - *c).normalize_or_zero();
                    let on = (middle - *c).dot(along).clamp(0.0, c.distance(*d));
                    middle.distance(*c + along * on)
                })
                .fold(f32::MAX, f32::min);
            assert!(gap < 0.03, "{form:?}: a gap of {gap} m at {middle}");
        }
    }
}

/// None near what somebody built, neither the rock nor its stones.
#[test]
fn rock_keeps_off_what_is_built() {
    let mut mask = open();
    let house = [Vec2::new(-20.0, -8.0), Vec2::new(20.0, 8.0)];
    mask.block_where(|at| at.cmpge(house[0]).all() && at.cmple(house[1]).all());
    let built = land(&mask);
    let free = land(&open());
    let near = |land: &Land| -> usize {
        let (skin, stones) = (rock(land, Form::Near), stones(land));
        skin.iter()
            .flat_map(|(_, rock)| rock.corners())
            .chain(stones.corners())
            .filter(|p| p.z.abs() < 8.0 && p.x.abs() < 20.0)
            .count()
    };
    assert!(near(&free) > 300);
    assert_eq!(near(&built), 0);
}

/// Stones lie at the foot of the wall, on the ground, and none far from it: a
/// few on its brow.
#[test]
fn stones_lie_at_the_foot() {
    let wall = land(&open());
    let rock = stones(&wall);
    assert!(rock.triangles() > 300, "{} triangles", rock.triangles());
    let below = rock.corners().iter().filter(|at| at.x < 0.0).count();
    assert!(below * 5 > rock.corners().len() * 4);
    for at in rock.corners() {
        assert!(at.x.abs() < 20.0, "a stone at {at}");
        let over = at.y - wall.height(at.xz());
        assert!(over < 2.0 * cfg::STONE.2, "a stone {over} m up");
    }
}

/// The same land has the same rock, and a dug hole makes only the squares
/// round it anew.
#[test]
fn a_square_is_made_anew_when_its_ground_moves() {
    let wall = land(&open());
    assert_eq!(wall.pieces, land(&open()).pieces);
    let mut dug = walled();
    dug.set(32, 62, 3.0);
    let after = survey(&dug, open());
    let moved: Vec<IVec2> = wall
        .pieces
        .iter()
        .filter(|(at, mark)| after.pieces.get(*at) != Some(*mark))
        .map(|(at, _)| *at)
        .collect();
    assert!(!moved.is_empty());
    assert!(moved.iter().all(|at| at.y == 1), "{moved:?}");
    assert!(wall.pieces.len() > moved.len() + 2);
}

/// The land ends in the middle of a square, and its rock with it: a cliff at
/// the edge does not go on into the air.
#[test]
fn rock_ends_where_the_land_does() {
    let mut hm = HeightMap::new(65, 65, 1.9);
    for z in 0..65 {
        for x in 0..65 {
            hm.set(x, z, walled().get(x, z));
        }
    }
    let land = survey(&hm, CoverMask::open(128, 0.95, Vec2::splat(-60.8)));
    assert!(land.half < 2.0 * cfg::CHUNK_M - 3.0);
    for form in [Form::Near, Form::Plain] {
        for (_, rock) in rock(&land, form) {
            for at in rock.corners() {
                assert!(at.z.abs() < land.half + 0.6, "{form:?}: rock at {at}");
            }
        }
    }
    for at in stones(&land).corners() {
        assert!(at.z.abs() < land.half + cfg::STONE.2, "a stone at {at}");
    }
}

/// Anybody's record may ask for a land of needles, or for one of cells of a
/// centimetre: its rock is none, or no more than a square may have.
#[test]
fn no_land_has_rock_without_end() {
    let open = || CoverMask::open(128, 1.0, Vec2::splat(-64.0));
    let tall = |height: f32, wide: f32| {
        let mut hm = HeightMap::new(65, 65, 2.0);
        for z in 0..65 {
            for x in 0..65 {
                let at = Vec2::new(x as f32, z as f32) * 2.0 / wide;
                hm.set(x, z, height * crate::terrain::far::fbm(at, 5));
            }
        }
        hm
    };
    for (height, wide) in [(10_000.0, 0.7), (10_000.0, 32.0), (1_500.0, 32.0)] {
        let land = survey(&tall(height, wide), open());
        assert!(!land.pieces.is_empty());
        for (form, most) in [(Form::Near, cfg::MOST.0), (Form::Plain, cfg::MOST.1)] {
            for &at in land.pieces.keys() {
                let mut mason = Mason::new(&land, at, form);
                while mason.work(&land) {
                    let corners = mason.rock.corners().len();
                    assert!(corners < most + 1000, "{form:?}: {corners} at {at}");
                }
                let too_much = mason.rock.is_too_much();
                assert!(!too_much || mason.rock.mesh(land.half).is_none());
            }
        }
    }
    let record = RoomRecord::default_for_did("did:plc:crags");
    for (cell, some) in [(0.01, false), (0.5, true), (2.0, true), (64.0, false)] {
        let land = FinishedHeightMap(HeightMap::new(65, 65, cell), None);
        assert_eq!(has_rock(&record, &land), some, "{cell} m");
    }
}

/// What the GPU is given: every attribute the shader tells rock apart by, and
/// a vertex of no more than 32 bytes.
#[test]
fn the_mesh_is_small_and_has_what_the_shader_asks() {
    let wall = land(&open());
    let mesh = wall
        .pieces
        .keys()
        .find_map(|&at| {
            let rock = Mason::new(&wall, at, Form::Near).finish(&wall);
            rock.mesh(wall.half)
        })
        .expect("a square with rock in it");
    for attribute in [
        Mesh::ATTRIBUTE_UV_1,
        Mesh::ATTRIBUTE_COLOR,
        Mesh::ATTRIBUTE_TANGENT,
    ] {
        assert!(mesh.contains_attribute(attribute.id), "{attribute:?}");
    }
    assert_eq!(mesh.get_vertex_size(), 32);
}

/// The whole of it, in an app: the squares near the eye stand, follow it, and
/// go when it leaves them; what somebody builds clears them; another ground
/// starts anew.
#[test]
fn rock_stands_round_the_eye() {
    bevy::tasks::AsyncComputeTaskPool::get_or_init(Default::default);
    let hm = walled();
    let frame = GroundFrame::of(&hm);
    let (size, texel) = (frame.cover_texels as usize, frame.cover_texel());
    let open = CoverMask::open(size, texel, Vec2::splat(-frame.half));
    let mut app = App::new();
    app.init_resource::<Assets<Mesh>>()
        .insert_resource(LiveRoomRecord(RoomRecord::default_for_did("did:plc:crags")))
        .insert_resource(SplatMaterialHandle(Handle::default()))
        .insert_resource(GroundCover {
            frame,
            height: Handle::default(),
            weights: None,
            maxima: None,
            cover: Handle::default(),
            mask: open.clone(),
            built: open.clone(),
            shelter: Handle::default(),
            daylight: Vec::new(),
            shelter_map: ShelterMap::open(size, texel, Vec2::splat(-frame.half)),
            weight_layer: None,
            lakes: None,
            revision: 0,
        })
        .insert_resource(FinishedHeightMap(hm, None));
    super::register(&mut app);
    let ground = app.world_mut().spawn(TerrainMesh).id();
    let eye = app
        .world_mut()
        .spawn((
            Camera3d::default(),
            WorldCamera,
            GlobalTransform::from_xyz(-20.0, 2.0, 0.0),
        ))
        .id();
    let settle = |app: &mut App| {
        for _ in 0..4000 {
            app.update();
            if !app.world().resource::<Crags>().pending() {
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
        panic!("the rock never settled");
    };
    let count = |app: &mut App| {
        let world = app.world_mut();
        world.query::<&Crag>().iter(world).count()
    };

    // Before the cover is drawn nobody knows what is built: it stands all the
    // same, and whoever wants the last word goes on waiting.
    for _ in 0..4000 {
        app.update();
        if app.world().resource::<Crags>().stand() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
    let all = count(&mut app);
    assert!(all >= 4, "{all} squares");
    assert!(app.world().resource::<Crags>().pending());
    app.world_mut().resource_mut::<GroundCover>().revision = 1;
    settle(&mut app);
    assert_eq!(count(&mut app), all);

    // A house on all of it.
    let mut built = open.clone();
    built.block_where(|_| true);
    let mut cover = app.world_mut().resource_mut::<GroundCover>();
    cover.built = built;
    cover.revision = 2;
    settle(&mut app);
    assert_eq!(count(&mut app), 0);
    let mut cover = app.world_mut().resource_mut::<GroundCover>();
    cover.built = open;
    cover.revision = 3;
    settle(&mut app);
    assert_eq!(count(&mut app), all);

    // Out of sight.
    app.world_mut()
        .entity_mut(eye)
        .insert(GlobalTransform::from_xyz(3000.0, 2.0, 0.0));
    app.update();
    assert_eq!(count(&mut app), 0);
    assert!(!app.world().resource::<Crags>().pending());

    // And back, on another ground that came in the same moment as the last
    // one went: a level one, which has none of the last one's.
    let back = GlobalTransform::from_xyz(-20.0, 2.0, 0.0);
    app.world_mut().entity_mut(eye).insert(back);
    settle(&mut app);
    assert_eq!(count(&mut app), all);
    let mut ground = ground;
    let mut next = |app: &mut App, hm: HeightMap| {
        app.world_mut().entity_mut(ground).despawn();
        ground = app.world_mut().spawn(TerrainMesh).id();
        app.insert_resource(FinishedHeightMap(hm, None));
        settle(app);
    };
    next(&mut app, HeightMap::new(65, 65, 2.0));
    assert_eq!(count(&mut app), 0);
    next(&mut app, walled());
    assert_eq!(count(&mut app), all);

    // A square of Berlin has none.
    let mut record = app.world_mut().resource_mut::<LiveRoomRecord>();
    record.0.geo_source = Some(Default::default());
    settle(&mut app);
    assert_eq!(count(&mut app), 0);
}

/// How long a whole world's cliffs take, and how large they are: for a look,
/// `--ignored --nocapture`.
#[test]
#[ignore = "a measurement"]
fn what_a_land_costs() {
    let ms = |since: std::time::Instant| since.elapsed().as_secs_f32() * 1000.0;
    let mut hm = HeightMap::new(512, 512, 1.9);
    for z in 0..512 {
        for x in 0..512 {
            let at = Vec2::new(x as f32, z as f32) * 1.9;
            hm.set(x, z, 260.0 * crate::terrain::far::fbm(at / 170.0, 3));
        }
    }
    let open = CoverMask::open(1022, 0.95, Vec2::splat(-485.45));
    let started = std::time::Instant::now();
    let land = survey(&hm, open);
    println!(
        "survey {:.1} ms, {} squares",
        ms(started),
        land.pieces.len()
    );
    for form in [Form::Near, Form::Plain] {
        let mut largest = (0.0f32, 0usize);
        let (mut vertices, mut triangles) = (0, 0);
        let started = std::time::Instant::now();
        for &at in land.pieces.keys() {
            let began = std::time::Instant::now();
            let rock = Mason::new(&land, at, form).finish(&land);
            triangles += rock.triangles();
            let count = rock.corners().len();
            vertices += count;
            let _mesh = rock.mesh(land.half);
            largest = (largest.0.max(ms(began)), largest.1.max(count));
        }
        println!(
            "{form:?}: {:.1} ms, {vertices} vertices, {triangles} triangles; the largest {:.1} ms, \
             {} vertices",
            ms(started),
            largest.0,
            largest.1
        );
    }
}
