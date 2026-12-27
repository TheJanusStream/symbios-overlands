//! Seeded worlds on the ground they are drawn with. A seeder sites its lake,
//! its hamlet and its arrival on a map of a few metres a cell; here the whole
//! map, the water on it and the walk of a building off a steep place have
//! their say.

use crate::pds::WaterSurface;
use crate::pds::generator::{GeneratorKind, Placement};
use overlands_worlds::room::build::{build_room_planned, build_room_with_source};
use overlands_worlds::room::layout::{GATE_BEHIND, Layout};
use overlands_worlds::room::viewpoint::Viewpoint;

/// How far over the ground a body is looked at.
const FOCUS_UP: f32 = crate::basis::bodies::SPAWN_HEIGHT_OFFSET;

fn distance(a: [f32; 2], b: [f32; 2]) -> f32 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

/// #1793: some worlds have a lake up in their land - their terrain's second
/// water layer, calmer than their sea - and the full map draws it, at its
/// level or at its brim, its water and its bank reaching no seeded building, gate,
/// monument, path or the landing.
#[test]
fn a_seeded_lake_lies_clear_of_its_settlement() {
    let (mut lakes, mut lost) = (0, Vec::new());
    for seed in 0..240u64 {
        let record = build_room_with_source(seed, "did:plc:lake", None);
        let layers = crate::pds::room::water::terrain_layers(&record);
        if layers.len() == 2 {
            lakes += 1;
            if !lies_clear(seed, &record, &layers[1]) {
                lost.push(seed);
            }
        }
    }
    assert!(lakes >= 8, "{lakes} worlds of 240 have a lake");
    assert!(lost.is_empty(), "{lakes} lakes, dry: {lost:?}");
}

/// Whether the full map holds the lake of `record`, its `layer`; it panics
/// where that is not as a seeded lake is.
fn lies_clear(
    seed: u64,
    record: &crate::pds::RoomRecord,
    layer: &bevy::prelude::Transform,
) -> bool {
    let base = &record.generators["base_terrain"];
    let surfaces: Vec<&WaterSurface> = base
        .children
        .iter()
        .filter_map(|child| match &child.kind {
            GeneratorKind::Water { surface } => Some(surface),
            _ => None,
        })
        .collect();
    let calmer = surfaces[1].wave_scale.0 < surfaces[0].wave_scale.0;
    assert!(calmer, "seed {seed}");
    assert!(
        !record.generators.contains_key("signature_feature"),
        "seed {seed}: the lake is its feature"
    );
    let hm = crate::terrain::rebuild_terrain_for_record(record);
    let Some(lake) = crate::water::bodies::lake(&hm.0, layer) else {
        return false;
    };
    assert!(lake.level <= layer.translation.y, "seed {seed}");
    for placement in &record.placements {
        if let Placement::Absolute {
            generator_ref,
            transform,
            avoid_water: true,
            ..
        } = placement
        {
            let [x, _, z] = transform.translation.0;
            assert!(
                !lake.cells.reaches(x, z),
                "seed {seed}: {generator_ref} at ({x}, {z})"
            );
        }
    }
    let landing = record.default_landing.as_ref().expect("a landing").pos.0;
    assert!(!lake.cells.reaches(landing[0], landing[1]), "the landing");
    let paths = &crate::pds::find_terrain_config(record)
        .expect("a terrain")
        .paths;
    for point in paths.lines.iter().flatten() {
        assert!(
            !lake.cells.reaches(point.0[0], point.0[1]),
            "a path at {point:?}"
        );
    }
    true
}

/// #2117: every house of a seeded town stands on the full map as a building
/// does: over the sea, buried no deeper than its floor, clear of every
/// building where the compile walks it; its footing reaches the ground under
/// its lot at all but one in fifty.
#[test]
fn a_seeded_towns_houses_stand_dry_and_whole_on_the_full_map() {
    use crate::seeded::names::is_house_set;
    let (mut houses, mut daylight) = (0, 0);
    let mut wrong = Vec::new();
    for seed in 0u64..32 {
        let record = build_room_with_source(seed, "did:plc:houses", None);
        let hm = crate::terrain::rebuild_terrain_for_record(&record);
        let sea = crate::pds::room::water::terrain_layers(&record)[0]
            .translation
            .y;
        let water = super::water::drawn_water(&record, Some(&hm));
        let ground = super::pad::AnchorGround::new(&hm, &water);
        let walked: Vec<([f32; 2], f32, String)> = record
            .placements
            .iter()
            .filter_map(|p| match p {
                Placement::Absolute {
                    generator_ref,
                    transform,
                    snap_to_terrain: true,
                    avoid_water: true,
                    avoid_water_clearance,
                    ..
                } => {
                    let at = super::pad::snapped_absolute_anchor(
                        &ground,
                        generator_ref,
                        transform,
                        true,
                        avoid_water_clearance.0,
                    );
                    let [x, _, z] = transform.translation.0;
                    let walk = (at.x - x).hypot(at.z - z);
                    let name = format!("{generator_ref}, which walked {walk:.1} m");
                    Some(([at.x, at.z], avoid_water_clearance.0, name))
                }
                _ => None,
            })
            .collect();
        let sets = record.placements.iter().filter_map(|p| match p {
            Placement::Instances {
                generator_ref,
                variants,
                copies,
                ..
            } if is_house_set(generator_ref) => Some((generator_ref, variants, copies)),
            _ => None,
        });
        for (name, variants, copies) in sets {
            for copy in copies {
                houses += 1;
                let variant = &variants[copy.variant as usize];
                let (frontage, depth) = crate::grounds::hamlet::hamlet_lot(Some(variant));
                let [x, y, z] = copy.position();
                let footing = super::pad::copy_footing(name, Some(variant), copy);
                let floor = crate::world_builder::snapped_ground_y(&hm.0, x, z, footing) + y;
                // The lot under it, turned as it is.
                let turn = -(copy.yaw_ddeg as f32 / 10.0).to_radians();
                let (sin, cos) = (turn.sin(), turn.cos());
                let (mut low, mut high) = (f32::MAX, f32::MIN);
                for i in 0..=8 {
                    for j in 0..=8 {
                        let (lx, lz) = (
                            (i as f32 / 8.0 - 0.5) * frontage,
                            (j as f32 / 8.0 - 0.5) * depth,
                        );
                        let (wx, wz) = (x + lx * cos + lz * sin, z - lx * sin + lz * cos);
                        let h = crate::world_builder::snapped_ground_y(&hm.0, wx, wz, None);
                        low = low.min(h);
                        high = high.max(h);
                    }
                }
                let mut must = |holds: bool, what: String| {
                    if !holds {
                        wrong.push(format!("{seed}: a house at ({x}, {z}) {what}"));
                    }
                };
                must(low > sea, format!("in the sea, {} m", low - sea));
                must(high - floor <= 0.4, format!("buried {} m", high - floor));
                let reach = crate::grounds::hamlet::house_reach(frontage, depth);
                let covers = crate::foundation::required_depth(reach);
                daylight += usize::from(floor - covers > low);
                let half = frontage.min(depth) * 0.5;
                for &(at, r, ref name) in &walked {
                    let apart = (at[0] - x).hypot(at[1] - z) - r - half;
                    // A building keeps more ground clear than it stands on,
                    // and one that walks off a steep place may take some of it.
                    must(apart >= -2.0, format!("{apart} m from {name}"));
                }
            }
        }
    }
    assert!(houses > 600, "only {houses} houses in 32 worlds");
    assert!(
        wrong.is_empty(),
        "{} of {houses}:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
    assert!(
        daylight * 50 <= houses,
        "{daylight} of {houses} over daylight"
    );
}

/// #2075 across seeded worlds, on the ground they are drawn with: the
/// arrival camera stands its whole rest distance behind the visitor, and
/// still does once the body has settled a little.
#[test]
fn every_arrival_keeps_its_camera_at_its_distance() {
    use bevy::math::{Quat, Vec3};
    const SEEDS: u64 = 48;
    // Beside the numbered seeds, the newcomer it was seen on.
    let seen = crate::seeded::fnv1a_64("did:plc:newcomer222222222222222a");
    let next = std::sync::atomic::AtomicU64::new(0);
    let views = std::sync::atomic::AtomicU64::new(0);
    std::thread::scope(|scope| {
        for _ in 0..4 {
            scope.spawn(|| {
                loop {
                    let n = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    if n > SEEDS {
                        break;
                    }
                    let seed = if n == SEEDS { seen } else { n };
                    let record = build_room_with_source(seed, "did:plc:arrival", None);
                    let terrain = crate::terrain::rebuild_terrain_for_record(&record);
                    let landing =
                        super::landing_on(&record, &terrain).expect("a seeded world has a landing");
                    let Some(pitch) = landing.pitch_deg else {
                        continue;
                    };
                    views.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    let [x, z] = landing.pos.0;
                    let facing = crate::pds::room::spawn_facing(landing.yaw_deg.0);
                    let yaw = crate::camera::yaw_behind(facing).expect("a level facing");
                    let turn =
                        Quat::from_rotation_y(yaw) * Quat::from_rotation_x(-pitch.0.to_radians());
                    let rest = crate::basis::view::ORBIT_RADIUS;
                    for up in [FOCUS_UP, FOCUS_UP - 0.2] {
                        let focus = Vec3::new(x, terrain.world_height_at(x, z) + up, z);
                        let at = crate::camera::clear_of_terrain(
                            focus,
                            focus + turn * Vec3::new(0.0, 0.0, rest),
                            &crate::state::LocalSettings::default(),
                            &terrain,
                            None,
                        );
                        assert!(
                            at.distance(focus) > rest - 0.01,
                            "seed {seed}: the camera is held {} m off",
                            at.distance(focus)
                        );
                    }
                }
            });
        }
    });
    assert!(
        views.into_inner() > SEEDS / 2,
        "few seeded worlds have a viewpoint"
    );
}

/// #2092 over the seeded worlds 0 to 299: every world that has a
/// viewpoint arrives by a way it always arrives by; no way is the only one
/// one meets, and each comes up: a shore's needs a harbour, a grove's a place
/// in the country (#2116); the visitor stands on dry and gentle ground,
/// inside no building, tree or rock; and the gate is in the first frame
/// or a few steps behind.
#[test]
fn every_seeded_arrival_is_clear_and_shows_its_gate() {
    use std::sync::atomic::{AtomicU64, Ordering};
    const SEEDS: u64 = 300;
    let next = AtomicU64::new(0);
    let counts = std::sync::Mutex::new([0usize; Layout::ALL.len()]);
    let all_wrong = std::sync::Mutex::new(Vec::new());
    std::thread::scope(|scope| {
        for _ in 0..4 {
            scope.spawn(|| {
                loop {
                    let seed = next.fetch_add(1, Ordering::Relaxed);
                    if seed >= SEEDS {
                        break;
                    }
                    let mut wrong = Vec::new();
                    let layout = arrives(seed, &mut wrong);
                    all_wrong.lock().expect("one list at a time").extend(wrong);
                    if let Some(layout) = layout {
                        counts.lock().expect("one count at a time")[layout as usize] += 1;
                    }
                }
            });
        }
    });
    let wrong = all_wrong.into_inner().expect("listed");
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    let counts = counts.into_inner().expect("counted");
    println!("arrivals {counts:?}");
    let all: usize = counts.iter().sum();
    assert!(all > 270, "only {all} of {SEEDS} arrive at a viewpoint");
    for (layout, count) in Layout::ALL.into_iter().zip(counts) {
        let share = 100.0 * count as f32 / all as f32;
        assert!(
            (3.0..=52.0).contains(&share),
            "{layout:?}: {share} worlds of 100, {counts:?}"
        );
    }

    /// How the world of `seed` arrives, what is wrong there added to
    /// `wrong`; `None` for one with no viewpoint.
    fn arrives(seed: u64, wrong: &mut Vec<String>) -> Option<Layout> {
        let (record, plan) = build_room_planned(seed, "did:plc:arrival", None);
        let view = plan.viewpoint?;
        let mut must = |holds: bool, what: String| {
            if !holds {
                wrong.push(format!("seed {seed}, {}: {what}", view.layout.label()));
            }
        };
        if seed.is_multiple_of(25) {
            let (_, again) = build_room_planned(seed, "did:plc:other", None);
            must(again.viewpoint == Some(view), "another arrival".into());
        }
        let terrain = crate::terrain::rebuild_terrain_for_record(&record);
        let landing = super::landing_on(&record, &terrain).expect("a seeded world has a landing");
        let at = landing.pos.0;
        let slope = terrain.normal_at(at[0], at[1]).y.acos().to_degrees();
        must(slope < 25.0, format!("set down on {slope} degrees"));
        for cluster in &plan.clusters {
            let members = cluster.landmark.iter().chain(&cluster.secondaries);
            for member in members.chain(&cluster.props) {
                let off = distance(member.offset, view.landing) - member.ground_radius();
                must(off > 2.0, format!("{} {off} m from them", member.slug));
            }
        }
        for (stand, clear) in view.stands.all() {
            let off = distance(stand, view.landing) - clear;
            must(off > 1.5, format!("a gate or a stone {off} m from them"));
        }
        let grown = super::scatter_points(&record, &terrain);
        let grown: Vec<(f32, f32)> = grown.into_iter().flatten().flatten().collect();
        let nearest = |to: [f32; 2]| {
            let far = grown.iter().map(|&(x, z)| distance([x, z], to));
            far.fold(f32::INFINITY, f32::min)
        };
        must(nearest(at) >= 3.0, "a tree or a rock on the landing".into());
        // A grove's own trees grow, whatever its ground is covered with,
        // but for those on the settlement's own ground.
        let trees = view.trees();
        let stand = trees.iter().filter(|tree| nearest(**tree) < 1.5).count();
        must(
            trees.is_empty() || stand >= 4,
            format!("{stand} trees of {}", trees.len()),
        );
        // Where the compile stands the gate, which it walks off steep and
        // wet ground the probe did not show.
        let gate = gate_stands(&record, &terrain);
        let far = distance(gate, at);
        must(
            off_the_frame(&view, gate) < 0.0 || far <= GATE_BEHIND + 6.0,
            format!("the gate out of the frame, {far} m away"),
        );
        Some(view.layout)
    }

    /// Where the compile stands `record`'s gate over `terrain`.
    fn gate_stands(
        record: &crate::pds::RoomRecord,
        terrain: &crate::terrain::FinishedHeightMap,
    ) -> [f32; 2] {
        use crate::world_builder::{AnchorGround, compile::drawn_water, snapped_absolute_anchor};
        let water = drawn_water(record, Some(terrain));
        let ground = AnchorGround::new(terrain, &water);
        record
            .placements
            .iter()
            .find_map(|placement| match placement {
                crate::pds::Placement::Absolute {
                    generator_ref,
                    transform,
                    avoid_water_clearance,
                    size,
                    ..
                } if generator_ref == "social_gateway" => {
                    let clear = avoid_water_clearance.0 * size.0;
                    let at =
                        snapped_absolute_anchor(&ground, generator_ref, transform, true, clear);
                    Some([at.x, at.z])
                }
                _ => None,
            })
            .expect("a seeded world has a gate")
    }

    /// How far outside the first frame's edge `at` stands (rad), under
    /// nought inside it.
    fn off_the_frame(view: &Viewpoint, at: [f32; 2]) -> f32 {
        let back = crate::basis::view::ORBIT_RADIUS * view.pitch.cos();
        let to = [
            at[0] - view.landing[0] + view.toward[0] * back,
            at[1] - view.landing[1] + view.toward[1] * back,
        ];
        let on = to[0] * view.toward[0] + to[1] * view.toward[1];
        let off = (to[0] * view.toward[1] - to[1] * view.toward[0]).abs();
        let half = ((crate::basis::view::LENS_FOV * 0.5).tan() * 16.0 / 9.0).atan();
        off.atan2(on) - half
    }
}

/// `TerrainProbe::relax_unsatisfiable_bands` decides whether a microbiome band
/// (#913) is worth keeping by measuring coverage on the **proxy** heightmap,
/// while the sampler that honours the band reads the **full-resolution** map.
/// That is only sound while the two agree about the terrain's height
/// distribution, so guard it.
///
/// This was written as a throwaway diagnostic while chasing a scatter that
/// placed nothing, to rule the proxy in or out. It ruled it out - the two track
/// each other to within a couple of percent - and the measurement is worth
/// keeping, because if that ever stops being true the relaxation starts
/// trusting the wrong map and the symptom is a silently empty patch of ground
/// rather than a failure.
#[test]
fn proxy_tracks_the_full_map_closely_enough_to_relax_bands_against() {
    for seed in [1u64, 3, 9, 12] {
        // The procedural terrain the proxy stands for, whatever source
        // the seed draws (#1589): seed 3 draws Berlin.
        let record = crate::worlds::build_room_with_source(seed, "did:plc:probe", None);
        // The land under the shapes: they are laid on either map as they are.
        let cfg = crate::pds::find_terrain_config(&record)
            .expect("a terrain")
            .unshaped();
        let proxy = gen_jobs::run_heightmap_proxy(&crate::pds::terrain::heightmap_params(&cfg), 96);
        let full = crate::terrain::rebuild_generated_land_for_record(&record).0;

        let pmax = proxy.data.iter().cloned().fold(f32::MIN, f32::max);
        let fmax = full.data().iter().cloned().fold(f32::MIN, f32::max);
        let pmean = proxy.data.iter().sum::<f32>() / proxy.data.len() as f32;
        let fmean = full.data().iter().sum::<f32>() / full.data().len() as f32;

        // Generous bounds - this guards against the proxy drifting into
        // a different terrain, not against ordinary resampling error.
        let rel = |a: f32, b: f32| (a - b).abs() / b.abs().max(1.0);
        assert!(
            rel(pmax, fmax) < 0.10,
            "seed {seed}: proxy max {pmax:.1} vs full {fmax:.1}"
        );
        assert!(
            rel(pmean, fmean) < 0.10,
            "seed {seed}: proxy mean {pmean:.1} vs full {fmean:.1}"
        );
    }
}
