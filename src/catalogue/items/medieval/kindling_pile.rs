//! Kindling pile - a poor Medieval prop. A winter's wood by a cottar's wall:
//! split logs stacked between stakes under a little lid of straw, two
//! faggots bound with withy, and an axe left in the block.

use std::f32::consts::{FRAC_PI_2, PI};

use crate::catalogue::items::util::{
    boss, carried, drum, firm, hoop, jitter, limb, nest, plus, prim, quat_mul, quat_x, quat_y,
    quat_z, slab, tipped, turns, wedge,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::carpentry::{Roof, beam};
use super::coats::Coat;

/// The stack's middle, and a log's length.
const STACK: [f32; 3] = [0.30, 0.0, 0.38];
const LOG: f32 = 0.52;

pub struct KindlingPile;

impl CatalogueEntry for KindlingPile {
    fn slug(&self) -> &'static str {
        "kindling_pile"
    }
    fn name(&self) -> &'static str {
        "Kindling Pile"
    }
    fn description(&self) -> &'static str {
        "Split logs under a lid of straw, two faggots bound with withy, and an axe left in the block."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Prop
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Medieval]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::MEDIEVAL_POOR
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 1.2,
            min_spawn_dist: 20.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// A bundle of brushwood lying along X, its middle at the origin.
fn faggot(long: f32) -> Vec<Generator> {
    let mut parts = Vec::new();
    for (ring, n, out) in [(0, 9, 0.105), (1, 5, 0.050)] {
        for (i, turn) in turns(n) {
            let k = i + 20 * ring;
            let [y, z] = [out * turn.sin(), out * turn.cos()];
            let half = long / 2.0 * (1.0 + 0.14 * jitter(k, 3));
            let flare = 1.35 + 0.25 * jitter(k, 7);
            let thick = 0.019 + 0.005 * jitter(k, 9);
            parts.push(limb(
                &[
                    [-half, y * flare, z * flare, thick],
                    [-0.1, y, z, thick],
                    [0.1, y, z, thick * 0.9],
                    [half, y * flare * 1.1, z * flare * 1.1, thick * 0.55],
                ],
                [5, 2],
                if k % 3 == 0 { Coat::Withy } else { Coat::Bark },
            ));
        }
    }
    for x in [-0.15, 0.15] {
        parts.push(tipped(
            hoop([0.128, 0.018], [6, 12], [x, 0.0, 0.0], Coat::Withy),
            quat_z(FRAC_PI_2),
        ));
    }
    parts
}

/// An axe, its blade's edge at the origin and pointing down, its helve
/// running out along +X.
fn axe() -> Vec<Generator> {
    vec![
        prim(
            wedge([0.030, 0.17, 0.15], Coat::Steel.into()),
            [0.0, 0.075, 0.0],
            quat_mul(quat_y(FRAC_PI_2), quat_x(PI)),
        ),
        slab([0.10, 0.10, 0.05], [0.0, 0.17, 0.0], Coat::Iron),
        limb(
            &[
                [-0.05, 0.17, 0.0, 0.019],
                [0.25, 0.19, 0.0, 0.017],
                [0.50, 0.17, 0.0, 0.018],
                [0.64, 0.14, 0.0, 0.024],
            ],
            [6, 3],
            Coat::Withy,
        ),
    ]
}

fn build_tree() -> Generator {
    let block = firm(drum(0.245, 0.42, 14, [-0.50, 0.21, -0.38], Coat::Bark));
    let top = [-0.50, 0.42, -0.38];
    let mut parts = vec![drum(
        0.225,
        0.02,
        14,
        plus(top, [0.0, 0.005, 0.0]),
        Coat::LogEnd,
    )];
    parts.extend(carried(
        axe(),
        plus(top, [0.02, -0.03, 0.02]),
        quat_mul(quat_y(-0.7), quat_z(0.52)),
        1.0,
    ));

    // The stack: five courses of split logs, their ends to the front.
    let [sx, _, sz] = STACK;
    for e in [-1.0, 1.0] {
        for f in [-1.0, 1.0] {
            let foot = [sx + e * 0.60, 0.0, sz + f * 0.19];
            let head = plus(foot, [e * 0.03, 1.04 - 0.03 * f, 0.0]);
            parts.push(beam(foot, head, [0.06, 0.06], Coat::GreyWood));
        }
    }
    let base = slab([1.10, 0.62, LOG - 0.10], [sx, 0.36, sz], Coat::Dark);
    parts.push(firm(base));
    for row in 0..5 {
        let odd = row % 2;
        let n = 7 - odd;
        for i in 0..n {
            let k = row * 8 + i;
            let x = sx + (i as f32 - (n - 1) as f32 / 2.0) * 0.165;
            let r = 0.086 + 0.007 * jitter(k, 2);
            let y = 0.085 + row as f32 * 0.143;
            let z = sz + 0.025 * jitter(k, 4);
            let at = [x, y, z];
            parts.push(tipped(
                drum(r, LOG, 7, at, Coat::Bark),
                quat_mul(quat_x(FRAC_PI_2), quat_y(k as f32)),
            ));
            parts.push(tipped(
                drum(
                    r * 0.88,
                    0.02,
                    7,
                    plus(at, [0.0, 0.0, -LOG / 2.0 - 0.002]),
                    Coat::LogEnd,
                ),
                quat_mul(quat_x(FRAC_PI_2), quat_y(k as f32)),
            ));
        }
    }
    let lid = Roof {
        at: [sx, 0.86, sz],
        long: 1.50,
        run: 0.46,
        rise: 0.27,
        sag: 0.05,
        thick: 0.11,
    };
    parts.extend(lid.slopes(Coat::OldThatch, true));
    parts.push(lid.ridge(0.07, Coat::OldThatch));

    // Two faggots: one lies before the stack, one leans on it.
    parts.extend(carried(
        faggot(0.95),
        [0.42, 0.16, -0.38],
        quat_y(0.25),
        1.0,
    ));
    parts.extend(carried(
        faggot(1.05),
        [-0.50, 0.52, 0.30],
        quat_mul(quat_y(0.35), quat_z(1.22)),
        1.0,
    ));
    // Chips round the block.
    for (i, turn) in turns(7) {
        let out = 0.33 + 0.07 * jitter(i, 6);
        let at = [top[0] + out * turn.cos(), 0.012, top[2] + out * turn.sin()];
        parts.push(tipped(
            slab([0.09, 0.018, 0.04], at, Coat::Bread),
            quat_y(turn * 2.3),
        ));
    }
    parts.push(boss(
        [0.05, 0.03, 0.05],
        [6, 8],
        [-0.86, 0.02, -0.2],
        Coat::GreyWood,
    ));
    nest(block, parts)
}
