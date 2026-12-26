//! What of the world is built again when somebody shaped a piece of its
//! ground (`terrain::reshape`).
//!
//! A new terrain moves everything, and the whole world is built on it. A hill
//! moves what stands on the hill: whoever pulls at one must not see the town
//! across the lake come and go each time they let go of it. So the piece that
//! moved is asked of every placement here, and those it cannot reach keep
//! what they are built of.
//!
//! Asked too generously a placement is built again as it was; asked too
//! narrowly it would hang in the air over the new ground. So where a
//! placement looks further than the spot it stands on, the reach below is the
//! furthest it could look.

use bevy::math::Vec2;

use crate::pds::{Generator, GeneratorKind, Placement, RoomRecord, ScatterBounds};
use crate::terrain::GroundArea;

/// How far a placement that avoids water may be walked from its record's
/// spot (m): off the water, then off a steep slope, 180 m at most each, out
/// and in along its bearing from the world's middle.
const WALKED: f32 = 360.0;
/// How far apart that walk is asked about here (m): less than any ground
/// that moved is wide.
const WALKED_STEP: f32 = 6.0;
/// How far past its middle one thing reads the ground under it (m): a seeded
/// house's lot, the widest footing there is.
const FOOTING: f32 = 64.0;
/// How far past its bounds a scatter stands a tree, and how far over the
/// ground beside it a plant leans on the slope (m).
const BESIDE: f32 = 8.0;

/// Whether `placement` is built again when `area` of the ground moved.
pub(super) fn stands_on(area: &GroundArea, record: &RoomRecord, placement: &Placement) -> bool {
    // The terrain's own anchor, and water that lies in the land's dips.
    if placement
        .generator_ref()
        .and_then(|name| record.generators.get(name))
        .is_some_and(reads_the_whole_ground)
    {
        return true;
    }
    match placement {
        Placement::Absolute {
            transform,
            snap_to_terrain,
            avoid_water,
            avoid_water_clearance,
            size,
            generator_ref,
            ..
        } => {
            let at = flat(&transform.translation.0);
            let grown = size.0.max(1.0) * transform.scale.0[0].abs().max(1.0);
            let clear = avoid_water_clearance.0.max(0.0) * grown;
            // A craft's place meets the shore without snapping (#1782).
            let place = crate::seeded::names::KEPT_BY_NAME.contains(&generator_ref.as_str());
            if *avoid_water || place {
                let along = at.normalize_or(Vec2::X) * WALKED_STEP;
                let steps = (WALKED / WALKED_STEP) as i32;
                (-steps..=steps).any(|n| area.touches(at + along * n as f32, clear + FOOTING))
            } else {
                *snap_to_terrain && area.touches(at, FOOTING.min(clear + FOOTING * 0.25))
            }
        }
        Placement::Scatter {
            bounds,
            snap_to_terrain,
            ..
        } => {
            let (at, reach) = match bounds {
                ScatterBounds::Circle { center, radius } => (Vec2::from(center.0), radius.0),
                ScatterBounds::Rect {
                    center, extents, ..
                } => (Vec2::from(center.0), Vec2::from(extents.0).length()),
            };
            *snap_to_terrain && area.touches(at, reach + BESIDE)
        }
        Placement::Grid {
            transform,
            counts,
            gaps,
            snap_to_terrain,
            ..
        } => {
            let across = |n: usize| (counts[n].max(1) - 1) as f32 * gaps.0[n] * 0.5;
            let reach = Vec2::new(across(0), across(2)).length();
            *snap_to_terrain && area.touches(flat(&transform.translation.0), reach + BESIDE)
        }
        Placement::Instances {
            transform,
            copies,
            snap_to_terrain,
            ..
        } => {
            let reach = copies
                .iter()
                .map(|copy| {
                    let [x, _, z] = copy.position();
                    x.hypot(z)
                })
                .fold(0.0, f32::max);
            *snap_to_terrain && area.touches(flat(&transform.translation.0), reach + FOOTING)
        }
        Placement::Unknown => false,
    }
}

fn flat(at: &[f32; 3]) -> Vec2 {
    Vec2::new(at[0], at[2])
}

fn reads_the_whole_ground(generator: &Generator) -> bool {
    matches!(
        generator.kind,
        GeneratorKind::Terrain(_) | GeneratorKind::Water { .. }
    ) || generator.children.iter().any(reads_the_whole_ground)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pds::{Fp, Fp2, PlacementSize, TransformData};

    fn area(x: f32) -> GroundArea {
        GroundArea {
            lo: Vec2::new(x, -10.0),
            hi: Vec2::new(x + 20.0, 10.0),
        }
    }

    fn thing(snap: bool, avoid: bool) -> Placement {
        Placement::Absolute {
            generator_ref: "bench".into(),
            transform: TransformData::default(),
            snap_to_terrain: snap,
            avoid_water: avoid,
            avoid_water_clearance: Fp(0.0),
            size: PlacementSize(1.0),
            seed: None,
            params: Default::default(),
        }
    }

    #[test]
    fn only_what_the_moved_ground_reaches_is_built_again() {
        let record = crate::seeded_defaults::build_room_for_did("did:plc:moved");
        let on = |area: &GroundArea, placement: &Placement| stands_on(area, &record, placement);
        assert!(on(&area(-5.0), &thing(true, false)), "it stands on it");
        assert!(
            !on(&area(-5.0), &thing(false, false)),
            "it hangs where it is"
        );
        assert!(!on(&area(70.0), &thing(true, false)), "it is elsewhere");
        assert!(
            on(&area(370.0), &thing(true, true)),
            "it may be walked there"
        );
        let beside = GroundArea {
            lo: Vec2::new(-10.0, 80.0),
            hi: Vec2::new(10.0, 90.0),
        };
        assert!(!on(&beside, &thing(true, true)), "never that way");
        let wood = Placement::Scatter {
            generator_ref: "tree".into(),
            bounds: ScatterBounds::Circle {
                center: Fp2([0.0, 0.0]),
                radius: Fp(66.0),
            },
            count: 3,
            local_seed: 1,
            biome_filter: Default::default(),
            snap_to_terrain: true,
            random_yaw: false,
            avoid_urban: false,
            float_on_water: false,
            naturalness: Default::default(),
        };
        assert!(on(&area(70.0), &wood), "its edge reaches it");
        assert!(!on(&area(90.0), &wood));
        // The terrain's own anchor and its lakes, always.
        let ground = record
            .placements
            .iter()
            .find(|p| {
                p.generator_ref()
                    .and_then(|name| record.generators.get(name))
                    .is_some_and(reads_the_whole_ground)
            })
            .expect("a world has its ground");
        assert!(on(&area(4_000.0), ground));
    }
}
