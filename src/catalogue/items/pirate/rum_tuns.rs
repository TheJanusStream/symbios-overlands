//! Rum tuns - a pirate prop. Three great casks out of a prize's hold on a
//! cradle under a striped awning, their heads painted with the sun, a rose
//! and a wave, the lowest broached; bottles, a basket of fruit and a parrot
//! keep the tap company.

use std::f32::consts::{FRAC_PI_2, TAU};

use crate::catalogue::items::util::{
    attach, carried, cut_round, disc, firm, footing, hoop, limb, nest, quat_x, quat_z, slab,
    tipped, worn,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::cargo::{bottle, cask, fruit};
use super::coats::{BLUE, CREAM, Coat, Hue, OAK, RED, YELLOW};
use super::figures::{Mark, parrot, scroll, sun};
use super::port::quay;
use super::rig::{Awning, bound, coil, hanging_lantern, knob, rope, spar};
use super::{PORT_BAND, fx};

pub struct RumTuns;

impl CatalogueEntry for RumTuns {
    fn slug(&self) -> &'static str {
        "rum_tuns"
    }
    fn name(&self) -> &'static str {
        "Rum Tuns"
    }
    fn description(&self) -> &'static str {
        "Three painted tuns on a cradle under a striped awning, the lowest broached, a parrot on top."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Prop
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Pirate]
    }
    fn prosperity_band(&self) -> ProsperityBand {
        PORT_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 3.2,
            min_spawn_dist: 12.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

const QUAY: f32 = 0.40;
/// A tun's bulge and length, and how high the lower two lie.
const TUN: [f32; 2] = [0.66, 1.62];
const LOW: f32 = QUAY + 0.24 + TUN[0];
/// How far from the middle the lower two lie, and the third over them.
const APART: f32 = 0.69;

/// One tun, its head to the front: staves, hoops, and a painted head.
fn tun(x: f32, y: f32, hue: Hue, head: Coat) -> Vec<Generator> {
    let [r, h] = TUN;
    let parts = cask([0.0, -h / 2.0, 0.0], TUN, hue, Coat::Brass);
    let mut parts = carried(parts, [x, y, 0.0], quat_x(-FRAC_PI_2), 1.0);
    let front = -h / 2.0;
    for e in [-1.0, 1.0] {
        parts.push(disc(
            0.715 * r,
            0.05,
            22,
            [x, y, e * (h / 2.0 - 0.035)],
            head,
        ));
    }
    parts.push(tipped(
        hoop(
            [0.66 * r, 0.022],
            [6, 26],
            [x, y, front + 0.008],
            Coat::Gold,
        ),
        quat_x(FRAC_PI_2),
    ));
    parts
}

fn build_tree() -> Generator {
    let (root, paving) = quay([4.3, 3.3], QUAY);
    let [r, h] = TUN;
    let front = -h / 2.0;
    let high = LOW + (4.0 * r * r - APART * APART).sqrt() - 0.01;
    let mut parts = vec![paving];
    // The cradle: two bearers with chocks between the casks.
    for z in [-0.48, 0.48] {
        parts.push(firm(worn(
            [3.05, 0.22, 0.24],
            0.03,
            [0.0, QUAY + 0.10, z],
            Coat::Lying(Hue::Oak, 0.12),
        )));
        for (x, turn) in [(-1.38, 0.55), (1.38, -0.55), (0.0, 0.0)] {
            let mut chock = worn([0.20, 0.42, 0.20], 0.03, [x, QUAY + 0.34, z], OAK);
            chock.transform.rotation = quat_z(turn);
            parts.push(chock);
        }
    }
    parts.extend(tun(-APART, LOW, Hue::Sun, RED));
    parts.extend(tun(APART, LOW, Hue::Sun, Coat::Plain(Hue::Teal)));
    parts.extend(tun(0.0, high, Hue::Sun, BLUE));
    // The painted heads: the sun, a compass rose, and three waves.
    parts.extend(sun([0.0, high, front - 0.01], 0.22, 12));
    for i in 0..8 {
        let (s, c) = (TAU * i as f32 / 8.0).sin_cos();
        let (long, wide, coat) = if i % 2 == 0 {
            (0.38, 0.050, CREAM)
        } else {
            (0.27, 0.040, YELLOW)
        };
        parts.push(limb(
            &[
                [-APART + 0.05 * c, LOW + 0.05 * s, front + 0.005, wide],
                [-APART + long * c, LOW + long * s, front + 0.005, 0.012],
            ],
            [6, 2],
            coat,
        ));
    }
    for (dx, dy, out) in [(-0.17, -0.10, 0.13), (0.15, -0.12, 0.13), (0.0, 0.15, 0.12)] {
        parts.push(scroll(
            [APART + dx, LOW + dy, front + 0.004],
            [out, 0.030],
            2.6,
            1.15,
            CREAM,
        ));
    }
    // The tap, driven into the left one, and the bucket under it.
    let tap = [-APART, LOW - 0.44, front];
    parts.push(limb(
        &[
            [tap[0], tap[1], tap[2] + 0.06, 0.040],
            [tap[0], tap[1], tap[2] - 0.20, 0.034],
            [tap[0], tap[1] - 0.10, tap[2] - 0.24, 0.026],
        ],
        [8, 3],
        Coat::Brass,
    ));
    parts.push(slab(
        [0.13, 0.035, 0.035],
        [tap[0], tap[1] + 0.07, tap[2] - 0.13],
        Coat::Brass,
    ));
    parts.push(cut_round(
        &[
            (0.0, 0.0),
            (0.15, 0.0),
            (0.19, 0.26),
            (0.165, 0.26),
            (0.14, 0.19),
            (0.0, 0.19),
        ],
        14,
        [tap[0], QUAY - 0.005, tap[2] - 0.24],
        Coat::Upright(Hue::Teal, 0.07),
    ));
    // A counter made of a hatch, and what stands on it.
    let counter = [0.78, QUAY + 0.62, -1.24];
    parts.push(firm(slab(
        [1.36, 0.07, 0.50],
        counter,
        Coat::Lying(Hue::Teal, 0.13),
    )));
    for e in [-1.0, 1.0] {
        parts.push(firm(slab(
            [0.10, 0.62, 0.40],
            [counter[0] + e * 0.52, QUAY + 0.30, counter[2]],
            Coat::Plain(Hue::Sun),
        )));
    }
    let top = counter[1] + 0.034;
    for (i, dx) in [-0.50, -0.33, 0.52].into_iter().enumerate() {
        parts.extend(bottle(
            [counter[0] + dx, top, counter[2] + 0.06 * (i as f32 - 1.0)],
            0.32 + 0.03 * i as f32,
            [Coat::Leaf, Coat::Amber, Coat::Plain(Hue::Blue)][i],
        ));
    }
    parts.extend(fruit([counter[0] + 0.12, top - 0.005, counter[2]], 0.23));
    parts.extend(awning(high + r + 0.62));
    parts.extend(parrot(
        Mark::yawed([0.34, high + r * 0.86, -0.38], -0.5, 0.85),
        false,
    ));
    parts.extend(coil([-1.72, QUAY, -1.15], 0.24, 3));
    let mut root = nest(root, bound(parts));
    attach(&mut root, footing(3.9, 2.9, [0.0, 0.0], 3.2));
    root.audio = fx::harbour_swell();
    root
}

/// Two spars and a sail over it all, a lantern under its front edge.
fn awning(high: f32) -> Vec<Generator> {
    let mut parts = Vec::new();
    for e in [-1.0, 1.0] {
        parts.push(firm(spar(
            [e * 1.86, QUAY - 0.05, 1.22],
            [e * 1.86, high + 0.16, 1.22],
            [0.075, 0.055],
            OAK,
        )));
        parts.push(firm(spar(
            [e * 1.86, QUAY - 0.05, -1.36],
            [e * 1.86, high - 0.34, -1.36],
            [0.070, 0.050],
            OAK,
        )));
        for (y, z) in [(high + 0.17, 1.22), (high - 0.33, -1.36)] {
            parts.extend(knob([e * 1.86, y + 0.04, z], 0.085, Coat::Gold));
        }
        parts.push(rope(
            [e * 1.86, high - 0.40, -1.36],
            [e * 2.02, QUAY + 0.02, -1.52],
            0.018,
        ));
    }
    parts.push(spar(
        [-2.02, high + 0.02, 1.22],
        [2.02, high + 0.02, 1.22],
        [0.050, 0.045],
        OAK,
    ));
    parts.push(spar(
        [-2.02, high - 0.47, -1.36],
        [2.02, high - 0.47, -1.36],
        [0.050, 0.045],
        OAK,
    ));
    parts.extend(
        Awning {
            at: [0.0, high + 0.10, 1.26],
            wide: 3.86,
            out: 2.78,
            fall: 0.48,
            skirt: 0.26,
            cloths: 9,
        }
        .of(0.0, [RED, CREAM]),
    );
    parts.extend(hanging_lantern(
        [-1.28, high - 0.50, -1.36],
        0.42,
        0.06,
        Some(high - 1.2 - QUAY),
    ));
    parts
}
