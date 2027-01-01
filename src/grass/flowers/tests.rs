//! The flowers' tests (#2163): the shaders' mirrors of the Rust side, which
//! nothing in the build compiles; what grows in a world; and the tiles laid
//! for it.

use std::collections::HashSet;

use super::shapes::{GUEST_SCALE, Part, REACH};
use super::*;
use crate::config::grass::{HIGH, LOW, MEDIUM};
use crate::grass::GrassQuality;
use crate::grass::tests::{field_app, wgsl_fields};
use crate::pds::sanitize::limits;
use crate::state::LocalSettings;

const FLOWER: &str = include_str!("../../../assets/shaders/flower.wesl");
const COMMON: &str = include_str!("../../../assets/shaders/grass_common.wesl");

const WHITE: [f32; 3] = [0.9, 0.9, 0.85];
const RED: [f32; 3] = [0.7, 0.05, 0.03];
const BLUE: [f32; 3] = [0.1, 0.15, 0.7];
const YELLOW: [f32; 3] = [0.9, 0.7, 0.05];
const PINK: [f32; 3] = [0.8, 0.2, 0.45];

/// A world's grass that flowers in `flowers`, `share` of its blades.
fn grass(seed: u64, flowers: &[[f32; 3]], share: f32) -> GrassProfile {
    let mut grass = crate::grass::profile::derived_profile(&crate::worlds::build_room_for_did(""));
    grass.seed = seed;
    grass.flowers = flowers.to_vec();
    grass.flower_share = share;
    grass
}

fn flora(seed: u64, flowers: &[[f32; 3]], share: f32) -> Flora {
    Flora::of(&grass(seed, flowers, share), &HIGH).expect("it flowers")
}

/// The number a shader's `name` is set to.
fn constant(wgsl: &str, name: &str) -> f32 {
    let head = format!("const {name}: ");
    let line = wgsl
        .lines()
        .find(|l| l.starts_with(&head))
        .unwrap_or_else(|| panic!("no {name}"));
    let value = line.split_once('=').expect("a value").1;
    value
        .trim()
        .trim_end_matches(';')
        .trim_end_matches('u')
        .parse()
        .unwrap_or_else(|_| panic!("{line}"))
}

/// The block's two declarations are one layout, every member of 16 bytes and
/// all of it within a WebGL2 block; and what the shaders name after a Rust
/// constant is that constant.
#[test]
fn the_shaders_block_mirrors_the_rust_one() {
    let corners = format!("array<vec4<u32>, {ALL_CORNERS}>");
    let each = format!("array<vec4<f32>, {COLOURS}>");
    let expected = [
        ("reach", "vec4<f32>"),
        ("field", "vec4<f32>"),
        ("petal", each.as_str()),
        ("throat", each.as_str()),
        ("eye", each.as_str()),
        ("make", each.as_str()),
        ("corners", corners.as_str()),
    ];
    let actual = wgsl_fields(FLOWER, "FloraUniforms");
    let actual: Vec<(&str, &str)> = actual
        .iter()
        .map(|(n, t)| (n.as_str(), t.as_str()))
        .collect();
    assert_eq!(actual, expected, "flower.wesl's FloraUniforms drifted");
    let size = FloraUniforms::min_size().get() as usize;
    assert_eq!(size, 16 * (2 + 4 * COLOURS + ALL_CORNERS));
    assert!(size <= 16 * 1024, "{size} bytes");

    for (name, value) in [
        ("FLOWER_TILE_M", cfg::FLOWER_TILE_M),
        ("CORNERS", CORNERS as f32),
        ("CORNER_REACH", REACH),
        ("GUEST_SCALE", GUEST_SCALE),
        ("LARGER", LARGER),
        ("FAR_LARGER", FAR_LARGER),
        ("STAYS_BY_RANK", STAYS_BY_RANK),
        ("STEM", Part::Stem as u32 as f32),
        ("LEAF", Part::Leaf as u32 as f32),
        ("PETAL", Part::Petal as u32 as f32),
        ("EYE", Part::Eye as u32 as f32),
        ("GUEST", Part::Guest as u32 as f32),
    ] {
        assert_eq!(constant(FLOWER, name), value, "flower.wesl's {name}");
    }
    // A plant takes the fewer corners' shape before its tile draws them.
    let morph_from = constant(FLOWER, "MORPH_FROM");
    assert!(morph_from > 0.0 && morph_from < 1.0);
}

/// The drifts are the shader's: by them a tile knows how many plants can stand
/// in it, and one that thought too few would cut a drift off at its edge.
#[test]
fn the_drifts_are_the_shaders() {
    for (name, value) in [
        ("DRIFT_M", cfg::DRIFT_M),
        ("DRIFT_FINE_M", cfg::DRIFT_FINE_M),
        ("DRIFT_FROM", cfg::DRIFT_FROM),
        ("DRIFT_FULL", cfg::DRIFT_FULL),
        ("DRIFT_THIN", cfg::DRIFT_THIN),
        ("HAND_FROM", HAND_FROM),
        ("HAND_TO", 1.0),
    ] {
        assert_eq!(constant(COMMON, name), value, "grass_common.wesl's {name}");
    }
    for line in [
        "let turned = vec2<f32>(0.8 * xz.x - 0.6 * xz.y, 0.6 * xz.x + 0.8 * xz.y);",
        "let at = turned + vec2<f32>(37.7 * k + grass.shape.w, 91.3 * k - 0.7 * grass.shape.w);",
        "let n = value_noise(at / DRIFT_M) * 0.68 + value_noise(at / DRIFT_FINE_M) * 0.32;",
        "thick = max(thick, n);",
        "mix(DRIFT_THIN, 1.0, smoothstep(DRIFT_FROM, DRIFT_FULL, thick))",
    ] {
        assert!(COMMON.contains(line), "grass_common.wesl moved: {line}");
    }
    for line in [
        "let drift = flower_drift(at, count, own);",
        "let keep = density * flora.field.x * drift.y;",
    ] {
        assert!(FLOWER.contains(line), "flower.wesl moved: {line}");
    }
}

/// No drift stands thicker anywhere in a tile than the tile reckons with.
#[test]
fn a_tile_reckons_with_its_thickest_drift() {
    for (seed, count) in [(1, 1), (33, 3), (900, 4)] {
        let place = world_place(seed);
        for t in 0..60 {
            let lo = Vec2::new((t * 7 % 31) as f32 - 15.0, (t * 11 % 29) as f32 - 14.0)
                * cfg::FLOWER_TILE_M;
            let most = most_drift(lo, cfg::FLOWER_TILE_M, count, place);
            for i in 0..41 {
                for j in 0..41 {
                    let at = lo + Vec2::new(i as f32, j as f32) * (cfg::FLOWER_TILE_M / 40.0);
                    let here = drift(at, count, place);
                    assert!(here <= most + 1.0e-4, "{seed}: {here} > {most} at {at}");
                }
            }
        }
    }
}

/// A tile holds every plant that has not handed over in it: the shader's
/// `stays` and `handed_over`, pinned here, for every rank and number of its own
/// a plant can have, at every distance.
#[test]
fn a_tile_holds_what_has_not_handed_over() {
    assert!(FLOWER.contains(
        "let stays = STAYS_BY_RANK * saturate(1.0 - rank / flora.field.x) + (1.0 - STAYS_BY_RANK) * own.x;"
    ));
    for line in [
        "let until = grass.shape.z * mix(HAND_FROM, HAND_TO, own);",
        "return smoothstep(HAND_SOFT * until, until, distance);",
    ] {
        assert!(COMMON.contains(line), "grass_common.wesl moved: {line}");
    }
    let (reach, thickest) = (27.0, 0.6);
    for metre in 0..=270 {
        let distance = metre as f32 * 0.1;
        let held = thickest * staying(distance, reach);
        for rank in 0..60 {
            let rank = rank as f32 * 0.01;
            for own in [0.0, 0.5, 1.0] {
                let stays = STAYS_BY_RANK * (1.0 - rank / thickest) + (1.0 - STAYS_BY_RANK) * own;
                let until = reach * (HAND_FROM + (1.0 - HAND_FROM) * stays);
                assert!(
                    distance >= until || rank <= held + 1.0e-4,
                    "{distance} {rank}"
                );
            }
        }
    }
    assert_eq!(steps_for(0.0), None);
    assert_eq!(steps_for(0.01), Some(1));
    assert_eq!(steps_for(2.0), Some(cfg::FLOWER_SHARES));
}

/// What a kind is picked by: the world's terrain seed and the colour alone.
/// The same world has the same flowers whatever else its grass is set to,
/// another world others; and no kind is picked twice in one world while there
/// is another that wears the colour.
#[test]
fn a_world_s_kinds_are_its_own() {
    let colours = [WHITE, RED, BLUE, YELLOW];
    let mut seen = HashSet::new();
    for seed in 0..64 {
        let kinds = kinds_for(seed, &colours);
        assert_eq!(kinds, kinds_for(seed, &colours));
        for (i, kind) in kinds.iter().enumerate() {
            assert!(wearers(colours[i]).contains(kind), "{kind:?}");
            assert!(!kinds[..i].contains(kind), "{seed}: {kinds:?}");
        }
        seen.insert(kinds);
    }
    assert!(seen.len() > 20, "{} meadows in 64 worlds", seen.len());

    let mut set = grass(5, &colours, 0.01);
    let before = Flora::of(&set, &HIGH).expect("it flowers").kinds;
    set.flower_share = 0.5;
    set.height *= 2.0;
    assert_eq!(Flora::of(&set, &LOW).expect("it flowers").kinds, before);

    // A colour read back from a record, where it is ten-thousandths.
    let stored = colours.map(|c| c.map(|v| (v * 10_000.0).round() / 10_000.0));
    assert_eq!(kinds_for(9, &colours), kinds_for(9, &stored));
}

/// Every kind grows in some world.
#[test]
fn every_kind_is_worn() {
    let mut seen = HashSet::new();
    for seed in 0..64 {
        for colour in [WHITE, RED, BLUE, YELLOW, PINK] {
            seen.extend(kinds_for(seed, &[colour]));
        }
    }
    for kind in Kind::ALL {
        assert!(seen.contains(&kind), "{kind:?} grows nowhere");
    }
}

/// A world with no flower colour, or none of whose blades flowers, has none:
/// neither plants nor a distance at which its blades would give way to them.
#[test]
fn nothing_grows_without_a_colour_or_a_share() {
    for bare in [grass(1, &[], 0.5), grass(1, &[RED], 0.0)] {
        assert_eq!(Flora::of(&bare, &HIGH), None);
        assert_eq!(reach(&bare, &HIGH), 0.0);
    }
    assert_eq!(reach(&grass(1, &[RED], 0.01), &HIGH), HIGH.flowers.reach);
}

/// A world has the more plants the more of its blades flower, and no more than
/// a meadow holds; on average over its drifts as many as [`mean_plants`] says.
#[test]
fn the_share_sets_how_many_grow() {
    let mut last = 0.0;
    for step in 0..=100 {
        let plants = mean_plants(step as f32 / 100.0);
        assert!(plants >= last && plants <= cfg::MOST_FLOWERS_PER_M2);
        last = plants;
    }
    for count in 1..=COLOURS {
        let flora = flora(
            40 + count as u64,
            &[WHITE, RED, BLUE, YELLOW][..count],
            0.01,
        );
        assert!(flora.thickest < 1.0, "{count}");
        let mean = (0..90_000)
            .map(|i| {
                let at = Vec2::new((i % 300) as f32 - 150.0, (i / 300) as f32 - 150.0) * 0.7;
                drift(at, count, flora.place)
            })
            .sum::<f32>()
            / 90_000.0;
        let plants = mean * flora.thickest * cfg::FLOWERS_PER_M2;
        let asked = mean_plants(0.01);
        assert!((plants / asked - 1.0).abs() < 0.15, "{plants} for {asked}");
    }
}

/// A plant at its largest stays inside its tile's bounds, which the camera
/// culls it by: the shader's own numbers, read here, over every kind.
#[test]
fn the_bounds_hold_the_tallest_plant() {
    for line in [
        "let height = petal.w * (0.8 + 0.42 * own.y) * mix(0.86, 1.14, stand) * size;",
        "bend = bend * min(1.0, 0.85 * height / max(length(bend), 1.0e-5));",
        "let scale = size * LARGER * (0.82 + 0.4 * most.x) * (1.0 + FAR_LARGER * ",
        "offset.y + 0.8 * out_to * (1.0 - open)",
    ] {
        assert!(FLOWER.contains(line), "flower.wesl moved: {line}");
    }
    for kind in Kind::ALL {
        let colour = [WHITE, RED, BLUE, YELLOW, PINK]
            .into_iter()
            .find(|c| wearers(*c).contains(&kind))
            .expect("worn");
        let mut set = grass(1, &[colour], 0.01);
        set.height = limits::MAX_GRASS_HEIGHT;
        let seed = (0..200)
            .find(|&s| kinds_for(s, &[colour]) == [kind])
            .expect("grown");
        set.seed = seed;
        let flora = Flora::of(&set, &HIGH).expect("it flowers");
        let (up, aside) = flora.bounds();
        let stalk = flora.heights[0] * (0.8 + 0.42) * 1.14;
        let scale = LARGER * (0.82 + 0.4) * (1.0 + FAR_LARGER);
        for corner in kind.corners() {
            for word in [corner.x, corner.y, corner.z] {
                let part =
                    |shift: u32| ((word >> shift & 1023) as f32 / 1023.0 * 2.0 - 1.0) * REACH;
                let at = Vec3::new(part(0), part(10), part(20));
                for open in [0.0, 0.5, 1.0] {
                    let round = Vec2::new(at.x, at.z).length();
                    let shut = Vec3::new(
                        round * (0.42 + 0.58 * open),
                        at.y + 0.8 * round * (1.0 - open),
                        0.0,
                    );
                    let out = shut.length().max(at.length()) * scale;
                    assert!(stalk + out <= up + 0.01, "{kind:?}: {} > {up}", stalk + out);
                    assert!(0.85 * stalk + out <= aside + 0.01, "{kind:?}");
                }
            }
        }
    }
}

/// A tile's mesh at each detail: a plant is its pieces, four vertices and two
/// triangles each, and only the nearest detail's first plant has a guest's
/// besides.
#[test]
fn a_mesh_is_its_plants_pieces() {
    let roots = tiles::roots(places());
    assert_eq!(roots.len(), 126);
    let half = tiles::blades_below(roots.len(), 0.5);
    for (detail, pieces) in [(Detail::Near, 44), (Detail::Middle, 14), (Detail::Far, 8)] {
        assert_eq!(detail.pieces(), pieces);
        let guest = if detail == Detail::Near {
            GUEST_CORNERS
        } else {
            0
        };
        let mesh = tile_mesh(&roots, detail, 0.5);
        let vertices = half * pieces * 4 + guest;
        assert_eq!(mesh.count_vertices(), vertices, "{detail:?}");
        assert_eq!(mesh.indices().expect("indexed").len(), vertices / 4 * 6);
    }
}

/// The meshes of a round of tiles at its dearest - a field all of which
/// flowers, its drifts where they fall - hold no more vertices than a view's
/// budget allows: what a view sees is the wedge before it, a third of the
/// round at most.
#[test]
fn a_view_of_the_fullest_meadow_stays_in_its_budget() {
    let side = cfg::FLOWER_TILE_M;
    for field in [LOW, MEDIUM, HIGH] {
        for seed in 0..12 {
            let flora = Flora::of(&grass(seed, &[RED, WHITE, BLUE], 1.0), &field);
            let flora = flora.expect("it flowers");
            let eye = Vec3::new(2.0, 1.7, 2.0);
            let span = (field.flowers.reach / side).ceil() as i32 + 1;
            let mut round = 0;
            for z in -span..=span {
                for x in -span..=span {
                    let lo = IVec2::new(x, z).as_vec2() * side;
                    let nearest = tiles::nearest_in(eye, lo, side, 0.0);
                    if nearest >= field.flowers.reach {
                        continue;
                    }
                    let need = flora.thickest
                        * most_drift(lo, side, 3, flora.place)
                            .min(staying(nearest, field.flowers.reach));
                    let share = steps_for(need).unwrap_or(0) as f32 / cfg::FLOWER_SHARES as f32;
                    let plants = tiles::blades_below(places(), share);
                    round += plants * 4 * detail_at(nearest, &field.flowers).pieces();
                }
            }
            assert!(
                round / 3 <= 250_000,
                "{} m, {seed}: {round}",
                field.flowers.reach
            );
        }
    }
}

/// [`field_app`] with the flowers' systems, in a world that flowers in two
/// colours.
fn meadow(quality: GrassQuality, eye: Vec3) -> App {
    use crate::pds::{Fp, Fp3};
    let mut app = field_app(quality, eye);
    let mut record = crate::grass::profile::auto_world();
    let set = crate::pds::find_terrain_config_mut(&mut record).expect("a terrain");
    set.grass.flower_share = Some(Fp(0.02));
    set.grass.flower_colors = Some(vec![Fp3(RED), Fp3(BLUE)]);
    app.insert_resource(crate::state::LiveRoomRecord(record))
        .init_resource::<Assets<FlowerMaterial>>()
        .init_resource::<FlowerField>()
        .add_systems(
            Update,
            (sync_flower_material, lay_flower_tiles)
                .chain()
                .after(crate::grass::lay_grass_tiles),
        );
    app
}

fn laid(app: &mut App) -> Vec<(IVec2, Detail)> {
    let mut query = app.world_mut().query::<&FlowerTile>();
    query
        .iter(app.world())
        .map(|t| (t.coord, t.detail))
        .collect()
}

/// The tiles are laid round the camera out to the quality's reach, each at the
/// detail of its distance, fewer of them the lower the quality - and all gone
/// with the grass, or with the last flower colour.
#[test]
fn the_tiles_are_laid_round_the_camera_and_go_with_the_grass() {
    let eye = Vec3::new(1.0, 1.7, 1.0);
    let mut before = usize::MAX;
    for (quality, field) in [
        (GrassQuality::High, HIGH),
        (GrassQuality::Medium, MEDIUM),
        (GrassQuality::Low, LOW),
    ] {
        let mut app = meadow(quality, eye);
        app.update();
        let tiles = laid(&mut app);
        assert!(!tiles.is_empty(), "{quality:?}");
        for &(coord, detail) in &tiles {
            let lo = coord.as_vec2() * cfg::FLOWER_TILE_M;
            let nearest = tiles::nearest_in(eye, lo, cfg::FLOWER_TILE_M, 0.0);
            assert!(nearest < field.flowers.reach);
            assert_eq!(detail, detail_at(nearest, &field.flowers));
        }
        assert!(tiles.contains(&(IVec2::ZERO, Detail::Near)));
        assert!(tiles.len() < before);
        before = tiles.len();
    }

    let mut app = meadow(GrassQuality::High, eye);
    app.update();
    app.world_mut()
        .resource_mut::<LocalSettings>()
        .grass_quality = Some(GrassQuality::Off);
    app.update();
    app.update();
    assert!(laid(&mut app).is_empty());

    let mut app = meadow(GrassQuality::High, eye);
    app.update();
    let mut record = app
        .world_mut()
        .resource_mut::<crate::state::LiveRoomRecord>();
    crate::pds::find_terrain_config_mut(&mut record.0)
        .expect("a terrain")
        .grass
        .flower_colors = Some(Vec::new());
    app.update();
    app.update();
    assert!(laid(&mut app).is_empty());
}

/// How many frames the flowers' material was written in.
#[derive(Resource, Default)]
struct Writes(usize);

/// The material is written when what it shows changes and at no other time: a
/// write makes the render world's anew.
#[test]
fn the_flowers_material_is_written_only_on_a_change() {
    let mut app = meadow(GrassQuality::High, Vec3::new(1.0, 1.7, 1.0));
    app.init_resource::<Writes>().add_systems(
        Update,
        (|materials: Res<Assets<FlowerMaterial>>, mut writes: ResMut<Writes>| {
            writes.0 += usize::from(materials.is_changed());
        })
        .after(sync_flower_material),
    );
    for _ in 0..4 {
        app.update();
    }
    assert_eq!(app.world().resource::<Writes>().0, 1);
    app.world_mut()
        .resource_mut::<crate::wind::VegetationWind>()
        .speed = 9.0;
    app.update();
    app.update();
    assert_eq!(app.world().resource::<Writes>().0, 2, "for the wind");
}
