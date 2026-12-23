//! Trade stall - a Medieval prop. A stall of the weekly market: a striped
//! awning with a scalloped edge over a counter hung with blue cloth, loaves,
//! cheeses, jugs and apples on it, onions and a horn lantern above.

use std::f32::consts::{FRAC_PI_2, PI};

use crate::catalogue::items::util::{
    boss, carried, disc, drum, firm, id_quat, limb, nest, plus, prim, quat_mul, quat_x, quat_y,
    slab,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::generator::PrimCommon;
use crate::pds::{Fp3, Generator, GeneratorKind};
use crate::seeded_defaults::ThemeArchetype;

use super::carpentry::{drape, finial, lantern};
use super::coats::Coat;
use super::heraldry::Charge;
use super::stores::{basket, cheese, heap, jug, loaf, sack};

/// Half the stall between its posts, and the counter's top.
const HALF: [f32; 2] = [1.18, 0.58];
const COUNTER: f32 = 0.94;
/// The awning's upper and lower edge: height, and how far forward.
const UPPER: [f32; 2] = [2.68, 0.66];
const LOWER: [f32; 2] = [2.12, -1.02];
const STRIPES: usize = 9;

pub struct TradeStall;

impl CatalogueEntry for TradeStall {
    fn slug(&self) -> &'static str {
        "trade_stall"
    }
    fn name(&self) -> &'static str {
        "Trade Stall"
    }
    fn description(&self) -> &'static str {
        "A market stall under a striped, scalloped awning: loaves, cheeses, jugs, apples and onions."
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

/// The awning: stripes of cloth that sag between its bars, each ending in a
/// scallop.
fn awning() -> Vec<Generator> {
    let wide = (2.0 * HALF[0] + 0.40) / STRIPES as f32;
    let [fall, run] = [UPPER[0] - LOWER[0], UPPER[1] - LOWER[1]];
    let half = fall.hypot(run) / 2.0;
    let mut parts = Vec::new();
    for i in 0..STRIPES {
        let x = (i as f32 - (STRIPES - 1) as f32 / 2.0) * wide;
        let red = i % 2 == 0;
        let coat = if red {
            Coat::RedCloth
        } else {
            Coat::WhiteCloth
        };
        // Two halves, each rising from the sunk middle to its own bar.
        for e in [-1.0_f32, 1.0] {
            let mut common = PrimCommon::with_material(coat.into());
            common.torture.bend = Fp3([0.0, 0.0, -0.10]);
            let kind = GeneratorKind::Cuboid {
                size: Fp3([wide - 0.002, half + 0.02 * e, 0.024]),
                common,
            };
            // Local Y runs out from the middle, local Z down through the cloth.
            let slope = fall.atan2(run);
            let turn = if e > 0.0 {
                quat_x(FRAC_PI_2 - slope)
            } else {
                quat_mul(quat_x(-FRAC_PI_2 - slope), quat_y(PI))
            };
            let middle = [
                x,
                (UPPER[0] + LOWER[0]) / 2.0 + e * fall / 4.0 - 0.10,
                (UPPER[1] + LOWER[1]) / 2.0 + e * run / 4.0,
            ];
            parts.push(prim(kind, middle, turn));
        }
        let [y, z] = LOWER;
        parts.push(slab(
            [wide - 0.004, 0.17, 0.028],
            [x, y - 0.085, z - 0.012],
            coat,
        ));
        parts.push(disc(
            wide / 2.0 - 0.002,
            0.026,
            18,
            [x, y - 0.17, z - 0.012],
            coat,
        ));
        parts.push(boss(
            [0.022; 3],
            [6, 8],
            [x, y - 0.17 - wide / 2.0, z - 0.012],
            Coat::Gold,
        ));
    }
    parts
}

/// Onions plaited on a cord that hangs from `hook`.
fn onions(hook: [f32; 3], n: usize) -> Vec<Generator> {
    let mut parts = vec![drum(
        0.011,
        0.14,
        5,
        plus(hook, [0.0, -0.05, 0.0]),
        Coat::Rope,
    )];
    for i in 0..n {
        let turn = i as f32 * 2.3;
        let at = plus(
            hook,
            [
                0.045 * turn.cos(),
                -0.13 - 0.062 * i as f32,
                0.045 * turn.sin(),
            ],
        );
        parts.push(boss(
            [0.052, 0.046, 0.052],
            [6, 9],
            at,
            if i % 3 == 0 { Coat::Bronze } else { Coat::Rose },
        ));
    }
    parts
}

fn build_tree() -> Generator {
    let [x, z] = HALF;
    let counter = firm(slab(
        [2.0 * x + 0.24, 0.075, 0.74],
        [0.0, COUNTER - 0.0375, -0.36],
        Coat::Boards(0.19),
    ));
    let mut parts = Vec::new();
    for e in [-1.0, 1.0] {
        // Front posts bear the awning's lower bar on a curved arm; the back
        // ones rise to the upper bar.
        parts.push(firm(slab([0.09, 2.14, 0.09], [e * x, 1.07, -z], Coat::Oak)));
        parts.push(firm(slab(
            [0.09, UPPER[0] + 0.02, 0.09],
            [e * x, UPPER[0] / 2.0, z],
            Coat::Oak,
        )));
        parts.push(slab([0.07, 0.09, 2.0 * z], [e * x, 0.44, 0.0], Coat::Oak));
        parts.push(limb(
            &[
                [e * x, 1.62, -z, 0.034],
                [e * x, 1.86, -z - 0.14, 0.036],
                [e * x, 2.02, -z - 0.30, 0.034],
                [e * x, 2.09, LOWER[1] + 0.02, 0.028],
            ],
            [6, 3],
            Coat::Oak,
        ));
        parts.push(finial([e * x, UPPER[0] + 0.02, z], 0.34, Coat::Gold));
    }
    for [y, at] in [UPPER, LOWER] {
        parts.push(limb(
            &[
                [-x - 0.26, y - 0.035, at, 0.034],
                [x + 0.26, y - 0.035, at, 0.034],
            ],
            [8, 2],
            Coat::Oak,
        ));
    }
    parts.push(slab([2.0 * x, 0.09, 0.07], [0.0, 2.08, -z], Coat::Oak));
    parts.extend(awning());

    // The cloth before the counter, with three gilded lilies.
    parts.push(drape(
        [2.0 * x - 0.12, 0.70, 0.03],
        [0.0, COUNTER - 0.42, -0.70],
        0.02,
        Coat::BlueCloth,
    ));
    parts.push(slab(
        [2.0 * x - 0.10, 0.07, 0.05],
        [0.0, COUNTER - 0.76, -0.70],
        Coat::GoldCloth,
    ));
    for i in 0..3 {
        let at = [(i as f32 - 1.0) * 0.76, COUNTER - 0.40, -0.715];
        parts.extend(carried(Charge::Lily.of(Coat::Gold), at, id_quat(), 0.46));
    }

    // Bread, cheese, jugs and apples on the counter.
    let on = COUNTER;
    for (lx, lz, up) in [
        (-0.98, -0.50, 0.075),
        (-0.70, -0.52, 0.075),
        (-0.86, -0.24, 0.075),
        (-0.58, -0.26, 0.075),
        (-0.78, -0.38, 0.215),
    ] {
        parts.extend(loaf([lx, on + up, lz], 0.135));
    }
    parts.push(cheese([-0.18, on, -0.40], 0.22, 0.13));
    parts.push(cheese([-0.16, on + 0.13, -0.38], 0.17, 0.11));
    parts.extend(jug([0.24, on, -0.24], 0.34, Coat::Green));
    parts.extend(jug([0.42, on, -0.46], 0.26, Coat::Ochre));
    let mut apples = basket(0.23, 0.17, None);
    apples.push(drum(0.19, 0.02, 14, [0.0, 0.13, 0.0], Coat::Hay));
    apples.extend(heap(
        8,
        0.21,
        0.175,
        0.06,
        &[Coat::Vermilion, Coat::Vermilion, Coat::Green],
    ));
    parts.extend(carried(apples, [0.86, on, -0.38], quat_y(0.4), 1.0));

    // Onions and a sheaf's herbs hang from the front beam.
    for (hx, n) in [(-0.90, 8), (-0.72, 6), (0.86, 7)] {
        parts.extend(onions([hx, 2.04, -z], n));
    }
    parts.extend(lantern([0.10, 2.04, -z], 0.12, 0.8));

    // A shelf at the back with pots, and what is still to be sold below.
    parts.push(slab(
        [2.0 * x, 0.05, 0.30],
        [0.0, 1.40, z - 0.06],
        Coat::Boards(0.15),
    ));
    for (i, px) in [-0.86, -0.52, -0.20, 0.16, 0.50, 0.84]
        .into_iter()
        .enumerate()
    {
        let glaze = [Coat::Ochre, Coat::Green, Coat::Rose][i % 3];
        parts.extend(jug(
            [px, 1.425, z - 0.06],
            0.22 + 0.03 * (i % 2) as f32,
            glaze,
        ));
    }
    parts.extend(carried(
        sack(0.22, 0.62),
        [-1.0, 0.0, 0.28],
        quat_y(0.4),
        1.0,
    ));
    parts.extend(carried(
        basket(0.27, 0.30, Some(Coat::Bread)),
        [0.80, 0.0, 0.26],
        id_quat(),
        1.0,
    ));
    nest(counter, parts)
}
