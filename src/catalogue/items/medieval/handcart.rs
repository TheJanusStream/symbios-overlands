//! Handcart - a Medieval prop. A carter's two-wheeled cart, its shafts let
//! down on a prop: slatted sides between turned stakes, spoked wheels with
//! iron tyres, and a load of sacks, a cask, apples and a rolled red cloth.
//!
//! The load is laid out on the bed like furniture on a floor (#972): every
//! piece inside the sides, and no two in one place.

use std::f32::consts::FRAC_PI_2;

use crate::catalogue::items::util::{
    boss, carried, drum, firm, hoop, limb, nest, plus, quat_x, quat_y, quat_z, slab, tipped,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::carpentry::{along, beam};
use super::coats::Coat;
use super::stores::{basket, bucket, cask, heap, sack, wheel};

/// The bed's top, and half its length and width inside the sides.
const BED: f32 = 0.80;
const HALF: [f32; 2] = [0.98, 0.50];
/// The wheels' size and how far out they run.
const WHEEL: f32 = 0.56;
const OUT: f32 = 0.70;

pub struct Handcart;

impl CatalogueEntry for Handcart {
    fn slug(&self) -> &'static str {
        "handcart"
    }
    fn name(&self) -> &'static str {
        "Handcart"
    }
    fn description(&self) -> &'static str {
        "A carter's two-wheeled cart, let down on its prop with sacks, a cask, apples and red cloth."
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
            clearance: 1.8,
            min_spawn_dist: 20.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

fn build_tree() -> Generator {
    let [x, z] = HALF;
    let bed = firm(slab(
        [2.0 * x + 0.10, 0.09, 2.0 * z + 0.10],
        [0.0, BED - 0.045, 0.0],
        Coat::Boards(0.16),
    ));
    let mut parts = Vec::new();
    // Two long shafts run under the bed and rise to the carter's hands.
    for e in [-1.0, 1.0] {
        let side = e * 0.38;
        parts.push(firm(slab(
            [2.0, 0.11, 0.09],
            [0.0, BED - 0.135, side],
            Coat::Oak,
        )));
        parts.push(limb(
            &[
                [0.96, BED - 0.135, side, 0.055],
                [1.35, BED - 0.12, side, 0.050],
                [1.80, BED - 0.02, side * 1.05, 0.044],
                [2.25, BED + 0.06, side * 1.10, 0.038],
            ],
            [8, 3],
            Coat::Oak,
        ));
        parts.push(boss(
            [0.06, 0.05, 0.05],
            [6, 10],
            [2.27, BED + 0.062, side * 1.10],
            Coat::Oak,
        ));
    }
    parts.push(beam(
        [2.12, BED + 0.035, -0.46],
        [2.12, BED + 0.035, 0.46],
        [0.06, 0.06],
        Coat::Oak,
    ));
    // The prop, let down from the shafts.
    parts.push(beam(
        [1.52, 0.0, 0.0],
        [1.44, BED - 0.06, 0.0],
        [0.07, 0.07],
        Coat::Oak,
    ));
    parts.push(beam(
        [1.42, BED - 0.085, -0.41],
        [1.42, BED - 0.085, 0.41],
        [0.07, 0.06],
        Coat::Oak,
    ));
    // Stakes and slats round the bed.
    for e in [-1.0, 1.0] {
        for at in along(5, 2.0 * x) {
            let foot = [at, BED - 0.06, e * (z + 0.02)];
            parts.push(beam(
                foot,
                plus(foot, [0.0, 0.50, e * 0.10]),
                [0.05, 0.045],
                Coat::Oak,
            ));
        }
        for (y, out) in [(0.14, 0.05), (0.31, 0.084)] {
            parts.push(tipped(
                slab(
                    [2.0 * x + 0.12, 0.125, 0.028],
                    [0.0, BED + y, e * (z + out - 0.028)],
                    Coat::Boards(0.13),
                ),
                quat_x(e * 0.197),
            ));
        }
        parts.push(limb(
            &[
                [-x - 0.09, BED + 0.44, e * (z + 0.115), 0.030],
                [x + 0.09, BED + 0.44, e * (z + 0.115), 0.030],
            ],
            [8, 2],
            Coat::Oak,
        ));
        for (y, deep) in [(0.12, 1.03), (0.30, 1.10)] {
            parts.push(slab(
                [0.03, 0.14, deep],
                [e * (x + 0.02), BED + y, 0.0],
                Coat::Boards(0.13),
            ));
        }
    }
    // The axle and its wheels.
    parts.push(tipped(
        drum(0.045, 2.0 * OUT + 0.22, 8, [0.0, WHEEL, 0.0], Coat::Iron),
        quat_x(FRAC_PI_2),
    ));
    parts.push(slab(
        [0.15, 0.14, 1.06],
        [0.0, WHEEL + 0.075, 0.0],
        Coat::Oak,
    ));
    for e in [-1.0, 1.0] {
        parts.extend(carried(
            wheel([0.0; 3], WHEEL, 10),
            [0.0, WHEEL, e * OUT],
            quat_y(FRAC_PI_2 * e),
            1.0,
        ));
    }

    // The load.
    for (at, turn, size) in [([-0.70, -0.20], 0.3, 1.0), ([-0.66, 0.24], -0.5, 0.92)] {
        let to = [at[0], BED, at[1]];
        parts.extend(carried(sack(0.23, 0.66), to, quat_y(turn), size));
    }
    let lying = quat_x(FRAC_PI_2);
    parts.extend(carried(
        cask(0.26, 0.76),
        [-0.12, BED + 0.26, -0.38],
        lying,
        1.0,
    ));
    let to = [0.62, BED, -0.20];
    let mut apples = basket(0.27, 0.30, None);
    apples.push(drum(0.22, 0.02, 14, [0.0, 0.24, 0.0], Coat::Hay));
    apples.extend(heap(
        9,
        0.24,
        0.285,
        0.062,
        &[Coat::Vermilion, Coat::Vermilion, Coat::Ochre],
    ));
    parts.extend(carried(apples, to, quat_y(0.0), 1.0));
    // The cloth lies rolled across the front, tied twice.
    let roll = [0.52, BED + 0.115, 0.30];
    parts.push(tipped(
        drum(0.115, 0.86, 14, roll, Coat::RedCloth),
        quat_z(FRAC_PI_2),
    ));
    for e in [-0.25, 0.25] {
        parts.push(tipped(
            hoop(
                [0.115, 0.014],
                [6, 14],
                plus(roll, [e, 0.0, 0.0]),
                Coat::Rope,
            ),
            quat_z(FRAC_PI_2),
        ));
    }
    // A bucket hangs under the tail.
    parts.extend(bucket([-0.80, BED - 0.36, 0.0], 0.12, Coat::Dark));
    nest(bed, parts)
}
