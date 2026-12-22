//! Husk pods - an Alien-Organic *poor* secondary: what a pod cluster comes
//! to. Three dead stalks nod under lanterns of dry ribs with the last of
//! their paper between them, and one lies where it fell.

use std::f32::consts::TAU;

use crate::catalogue::items::util::{attach, footing, id_quat, nest, quat_mul, quat_y, quat_z};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::{Fp4, Generator};
use crate::seeded_defaults::ThemeArchetype;

use super::growth::{
    blade, bone, firm, gristle, husk, lump, mound, planted, plus, root, round, turned, turns, vine,
};

/// Spacing circle the settlement keeps round the pods.
const CLEARANCE: f32 = 4.0;

/// A stalk: which way it stands and nods, how far from the middle, how high
/// and how far over, and the lantern it holds: its size, and which of its
/// eight gaps still have their paper.
struct Stalk {
    turn: f32,
    out: f32,
    height: f32,
    nod: f32,
    lantern: [f32; 2],
    paper: u8,
}

const STALKS: [Stalk; 3] = [
    Stalk {
        turn: 0.5,
        out: 0.35,
        height: 2.75,
        nod: 1.00,
        lantern: [0.52, 1.05],
        paper: 0b0110_1011,
    },
    Stalk {
        turn: 2.5,
        out: 0.40,
        height: 2.10,
        nod: 0.85,
        lantern: [0.44, 0.90],
        paper: 0b1101_0110,
    },
    Stalk {
        turn: 4.3,
        out: 0.38,
        height: 1.65,
        nod: 0.80,
        lantern: [0.38, 0.78],
        paper: 0b0011_1001,
    },
];

pub struct HuskPods;

impl CatalogueEntry for HuskPods {
    fn slug(&self) -> &'static str {
        "husk_pods"
    }
    fn name(&self) -> &'static str {
        "Husk Pods"
    }
    fn description(&self) -> &'static str {
        "Dead stalks nodding under empty lanterns of dry ribs and torn paper."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::AlienOrganic]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::ORGANIC_POOR
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 4.0,
            min_spawn_dist: 26.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// A dried pod: a cage of ribs that meet at both ends, hanging from `at` and
/// turned by `turn`, with paper in the gaps `paper` names and the dead heart
/// in it.
fn lantern(at: [f32; 3], [r, h]: [f32; 2], turn: Fp4, paper: u8) -> Vec<Generator> {
    const OUTLINE: [(f32, f32); 6] = [
        (0.0, 0.0),
        (0.62, -0.10),
        (0.98, -0.38),
        (0.80, -0.70),
        (0.36, -0.92),
        (0.0, -1.06),
    ];
    const SHEET: [f32; 5] = [0.0, 0.050, 0.075, 0.055, 0.0];
    let mut parts = Vec::new();
    for (i, a) in turns(8) {
        let mut rib = Vec::new();
        for (j, (out, down)) in OUTLINE.into_iter().enumerate() {
            let [x, y, z] = plus(at, turned(turn, round(a, r * out, h * down)));
            rib.push([x, y, z, 0.060 * r * (1.0 - 0.09 * j as f32)]);
        }
        parts.push(vine(&rib, [6, 4], bone()));
        if paper >> i & 1 == 1 {
            let sheet = [0, 1, 2, 3, 4].map(|j| {
                let (out, down) = OUTLINE[j];
                [r * out * 0.93, h * down, SHEET[j] * r]
            });
            let sheet = blade(a + TAU / 16.0, &sheet, 5.0, [8, 6], husk());
            parts.push(planted(sheet, at, turn));
        }
    }
    // The heart, and the thread it hangs by.
    let heart = plus(at, turned(turn, [0.0, -h * 0.52, 0.0]));
    let thread = [(at, 0.06), (heart, 0.10)].map(|([x, y, z], thick)| [x, y, z, thick * r]);
    parts.push(vine(&thread, [5, 2], gristle()));
    parts.push(lump(
        heart,
        [r * 0.34, r * 0.36, r * 0.34],
        [8, 12],
        gristle(),
    ));
    parts
}

/// A stalk with its lantern and two dead leaves.
fn stalk(s: &Stalk) -> Vec<Generator> {
    let (out, h, nod) = (s.out, s.height, s.nod);
    let stations = [
        (out, 0.10, 0.12),
        (out - 0.10, h * 0.40, 0.090),
        (out + 0.02, h * 0.75, 0.070),
        (out + nod * 0.42, h * 0.97, 0.052),
        (out + nod * 0.82, h * 0.93, 0.038),
        (out + nod, h * 0.80, 0.024),
    ]
    .map(|(out, y, thick)| {
        let [x, y, z] = round(s.turn, out, y);
        [x, y, z, thick]
    });
    let mut parts = vec![firm(vine(&stations, [9, 5], gristle()))];
    let hook = round(s.turn, out + nod, h * 0.815);
    parts.extend(lantern(hook, s.lantern, id_quat(), s.paper));
    let leaf = [
        [0.0, 0.0, 0.0],
        [0.16, 0.10, 0.020],
        [0.36, 0.02, 0.028],
        [0.52, -0.24, 0.020],
        [0.56, -0.52, 0.0],
    ];
    let [x, y, z, _] = stations[2];
    for (side, down) in [(1.2, 0.0), (-1.2, 0.25)] {
        let leaf = blade(s.turn + side, &leaf, 4.6, [8, 6], husk());
        parts.push(planted(leaf, [x, y - down, z], id_quat()));
    }
    parts
}

fn build_tree() -> Generator {
    let mut parts = Vec::new();
    for (i, turn) in turns(10) {
        let far = 1.75 + 0.25 * (i % 2) as f32;
        let skin = if i % 3 == 0 { husk() } else { gristle() };
        let shape = [0.13, 0.06, 0.16];
        parts.push(root(turn, [0.6, far], shape, i + 300, 6, skin));
    }
    parts.extend(STALKS.iter().flat_map(stalk));
    // One lies where it fell.
    let fallen = quat_mul(quat_y(0.5), quat_z(1.45));
    parts.extend(lantern(
        [1.45, 0.42, -1.15],
        [0.42, 0.86],
        fallen,
        0b1001_1010,
    ));
    let mut pods = nest(mound([0.95, 0.34], 0.60, 9, 41, 26, gristle()), parts);
    // Buried footing under the mound, so pods on a slope show plinth, not
    // daylight, under their downhill edge.
    attach(&mut pods, footing(1.1, 1.1, [0.0, 0.0], CLEARANCE));
    pods
}
