//! Gear pile - a Steampunk prop (#972): new wheels fresh from the cutter,
//! stacked by size on a spindle, the largest leaning on the stack, and the
//! fitter's oil can.

use std::f32::consts::FRAC_PI_2;

use crate::catalogue::items::util::{
    block, drum, firm, limb, plus, quat_mul, quat_x, quat_y, thrown, turned,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded::ThemeArchetype;

use super::coats::Coat;
use super::flora::stand;
use super::gears::Wheel;
use crate::catalogue::items::steampunk::coats::Wrought;

pub struct GearPile;

impl CatalogueEntry for GearPile {
    fn slug(&self) -> &'static str {
        "gear_pile"
    }
    fn name(&self) -> &'static str {
        "Gear Pile"
    }
    fn description(&self) -> &'static str {
        "New brass and copper wheels stacked by size on a pallet, the largest leaning on them."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Prop
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Steampunk]
    }
    fn prosperity_band(&self) -> crate::seeded::ProsperityBand {
        super::STEAM_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 1.0,
            min_spawn_dist: 18.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The spindle's foot: a little behind the middle, for what leans on it.
const SPINDLE: [f32; 2] = [0.12, 0.16];

fn build_tree() -> Generator {
    let [sx, sz] = SPINDLE;
    let mut parts = Vec::new();
    for (i, z) in [-0.58, -0.29, 0.0, 0.29, 0.58].into_iter().enumerate() {
        let long = 1.62 - 0.05 * (i % 2) as f32;
        parts.push(block([long, 0.06, 0.25], [0.0, 0.19, z], Coat::Walnut));
    }
    let flat = quat_x(FRAC_PI_2);
    let wheel = |thick: f32, arms: usize, coats: [Coat; 3]| Wheel { thick, arms, coats };
    for (what, teeth, module, y, off, turn) in [
        (
            wheel(0.15, 5, [Coat::Brass, Coat::Garnet, Coat::Brass]),
            24,
            0.052,
            0.30,
            0.0,
            0.1,
        ),
        (
            wheel(0.13, 5, [Coat::Copper, Coat::Iron, Coat::Brass]),
            20,
            0.050,
            0.455,
            0.015,
            0.9,
        ),
        (
            wheel(0.12, 4, [Coat::Brass, Coat::Enamel, Coat::Copper]),
            16,
            0.046,
            0.59,
            -0.012,
            0.4,
        ),
        (
            wheel(0.11, 0, [Coat::OldBrass, Coat::Brass, Coat::Iron]),
            12,
            0.042,
            0.715,
            0.008,
            0.2,
        ),
    ] {
        let at = [sx + off, y, sz - off];
        parts.push(
            what.drawn(teeth, module)
                .part(at, quat_mul(quat_y(turn), flat)),
        );
    }
    // What a visitor meets of the stack, inside its wheels.
    parts.push(firm(drum(0.21, 0.42, 12, [sx, 0.43, sz], Coat::Steel)));
    let mut iron = Wrought::new();
    iron.rod(Coat::Steel, [sx, 0.2, sz], [sx, 1.02, sz], 0.035, 0.0);
    iron.rod(Coat::Brass, [sx, 0.98, sz], [sx, 1.10, sz], 0.065, 0.55);
    parts.push(iron.here());
    // The great wheel, and a small one on the other side.
    for (what, teeth, module, foot, turn, lean) in [
        (
            wheel(0.13, 5, [Coat::Brass, Coat::Iron, Coat::Copper]),
            28,
            0.052,
            [-0.62, -0.46],
            0.62,
            0.30,
        ),
        (
            wheel(0.10, 0, [Coat::Copper, Coat::Brass, Coat::Steel]),
            12,
            0.050,
            [0.74, -0.36],
            -0.75,
            0.42,
        ),
    ] {
        let stands = quat_mul(quat_y(turn), quat_x(lean));
        let up = turned(stands, [0.0, module * (teeth as f32 / 2.0 + 0.86), 0.0]);
        let at = plus([foot[0], 0.225, foot[1]], up);
        parts.push(what.drawn(teeth, module).part(at, stands));
    }
    let can = [0.30, 0.22, -0.56];
    parts.push(thrown(
        &[
            (0.125, 0.0),
            (0.13, 0.02),
            (0.12, 0.13),
            (0.035, 0.235),
            (0.035, 0.29),
            (0.0, 0.29),
        ],
        12,
        can,
        Coat::Copper,
    ));
    parts.push(limb(
        &[
            [can[0], can[1] + 0.27, can[2], 0.017],
            [can[0] - 0.10, can[1] + 0.42, can[2] - 0.02, 0.013],
            [can[0] - 0.27, can[1] + 0.47, can[2] - 0.03, 0.010],
        ],
        [6, 3],
        Coat::Brass,
    ));
    let skids = block([1.56, 0.16, 1.30], [0.0, 0.08, 0.0], Coat::Walnut);
    stand(firm(skids), parts)
}
