//! Barrel stack - a Medieval prop. Three casks lie on an oak cradle, the
//! uppermost with a painted head for the feast; the nearest is tapped into a
//! bucket, and a fourth stands by as a table for two jugs.

use std::f32::consts::FRAC_PI_2;

use crate::catalogue::items::util::{
    carried, disc, drum, firm, hoop, id_quat, nest, quat_mul, quat_x, quat_y, quat_z, slab, tipped,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::coats::Coat;
use super::heraldry::Charge;
use super::stores::{bucket, cask, jug};

/// A cask's belly and length, and how high the lower two lie.
const BELLY: f32 = 0.37;
const LONG: f32 = 0.98;
const LOW: f32 = 0.60;
/// How far to either side the lower two lie, and how high the third.
const APART: f32 = 0.385;
const HIGH: f32 = 1.232;

pub struct BarrelStack;

impl CatalogueEntry for BarrelStack {
    fn slug(&self) -> &'static str {
        "barrel_stack"
    }
    fn name(&self) -> &'static str {
        "Barrel Stack"
    }
    fn description(&self) -> &'static str {
        "Oak casks on a cradle, one tapped into a bucket and one with a painted head, by two glazed jugs."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Prop
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Medieval]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::MEDIEVAL_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 1.6,
            min_spawn_dist: 20.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

fn build_tree() -> Generator {
    // The cradle: two sleepers, with chocks hollowed for the casks.
    let sleeper = |z: f32| firm(slab([1.86, 0.17, 0.16], [0.0, 0.085, z], Coat::Oak));
    let mut parts = vec![sleeper(0.30)];
    for z in [-0.30, 0.30] {
        for x in [-0.83, 0.0, 0.83] {
            parts.push(slab([0.24, 0.22, 0.14], [x, 0.26, z], Coat::Oak));
        }
        for x in [-APART, APART] {
            parts.push(slab([0.34, 0.09, 0.12], [x, 0.205, z], Coat::Oak));
        }
    }
    // Casks lying, their heads to the front, each rolled its own way.
    for (x, y, roll) in [(-APART, LOW, 0.4), (APART, LOW, 0.0), (0.0, HIGH, 0.0)] {
        let turn = quat_mul(quat_z(roll), quat_x(-FRAC_PI_2));
        parts.extend(carried(cask(BELLY, LONG), [x, y, LONG / 2.0], turn, 1.0));
    }
    let face = -LONG / 2.0;
    // The feast's cask: a blue head with a gilded star.
    parts.push(disc(0.272, 0.05, 20, [0.0, HIGH, face + 0.05], Coat::Lapis));
    parts.push(tipped(
        hoop(
            [0.250, 0.014],
            [6, 20],
            [0.0, HIGH, face + 0.025],
            Coat::Gold,
        ),
        quat_x(FRAC_PI_2),
    ));
    parts.extend(carried(
        Charge::Star.of(Coat::Gold),
        [0.0, HIGH, face + 0.020],
        id_quat(),
        0.42,
    ));
    // The tap, and the bucket under it.
    let tap = [APART, LOW - 0.17, face];
    parts.push(tipped(
        drum(
            0.030,
            0.26,
            10,
            [tap[0], tap[1], tap[2] - 0.06],
            Coat::Bronze,
        ),
        quat_x(FRAC_PI_2),
    ));
    parts.push(drum(
        0.024,
        0.13,
        10,
        [tap[0], tap[1] - 0.05, tap[2] - 0.15],
        Coat::Bronze,
    ));
    parts.push(slab(
        [0.13, 0.026, 0.035],
        [tap[0], tap[1] + 0.07, tap[2] - 0.15],
        Coat::Bronze,
    ));
    parts.push(drum(
        0.013,
        0.08,
        6,
        [tap[0], tap[1] + 0.03, tap[2] - 0.15],
        Coat::Bronze,
    ));
    parts.extend(bucket([APART, 0.0, face - 0.17], 0.155, Coat::Ochre));

    // One stands beside them, with the jugs on it.
    let by = [-1.18, 0.0, -0.16];
    parts.extend(carried(cask(0.34, 0.92), by, quat_y(0.6), 1.0));
    parts.extend(jug([by[0] - 0.08, 0.874, by[2] - 0.07], 0.33, Coat::Green));
    parts.extend(carried(
        jug([0.0; 3], 0.22, Coat::Ochre),
        [by[0] + 0.13, 0.874, by[2] + 0.08],
        quat_y(2.2),
        1.0,
    ));
    nest(sleeper(-0.30), parts)
}
