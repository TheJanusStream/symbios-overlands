//! Solar lamp - a Solarpunk prop. A lily of the valley as tall as a street
//! light: an ash stalk that bends over at its top, one bell of amber glass
//! hung from it, and leaves of solar cells that feed the bell by day. It
//! lines the garden paths, and the streets of a Berlin world.

use std::f32::consts::{FRAC_PI_2, PI};

use crate::catalogue::items::fx::light::{Lamp, lit};
use crate::catalogue::items::util::{
    assemble, blade, carried, cut_round, firm, glow, hoop, id_quat, limb, thrown,
};
use crate::catalogue::{CatalogueEntry, Footprint, Lining, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::coats::{Coat, Glass, TURQUOISE};
use super::joinery::whorl;

pub struct SolarLamp;

impl CatalogueEntry for SolarLamp {
    fn slug(&self) -> &'static str {
        "solar_lamp"
    }
    fn name(&self) -> &'static str {
        "Solar Lamp"
    }
    fn description(&self) -> &'static str {
        "Lily of the valley as tall as a street light: a bell of amber glass and solar leaves."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Prop
    }
    fn lines_paths(&self) -> Option<Lining> {
        Some(Lining::Post {
            stride: 12.0,
            face: 0.0,
        })
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Solarpunk]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::SOLAR_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 0.5,
            min_spawn_dist: 18.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// Where the bell hangs from the stalk.
const HANGS: [f32; 3] = [0.0, 2.92, -0.40];

fn build_tree() -> Generator {
    let mut parts = vec![firm(cut_round(
        &[
            (0.0, 0.0),
            (0.21, 0.0),
            (0.21, 0.09),
            (0.14, 0.15),
            (0.0, 0.15),
        ],
        14,
        [0.0; 3],
        Coat::Mosaic(TURQUOISE),
    ))];
    // The stalk in two: what one walks into, and what bends over one's head.
    parts.push(firm(limb(
        &[
            [0.0, 0.05, 0.02, 0.062],
            [0.012, 0.8, 0.06, 0.048],
            [0.0, 1.6, 0.075, 0.040],
            [-0.008, 2.3, 0.05, 0.035],
        ],
        [8, 4],
        Coat::Ash,
    )));
    parts.push(limb(
        &[
            [-0.008, 2.25, 0.053, 0.0355],
            [0.0, 2.78, 0.0, 0.030],
            [0.0, 3.06, -0.13, 0.026],
            [0.0, 3.10, -0.29, 0.021],
            [HANGS[0], HANGS[1] + 0.06, HANGS[2] - 0.005, 0.015],
            [HANGS[0], HANGS[1] - 0.04, HANGS[2], 0.013],
        ],
        [8, 4],
        Coat::Ash,
    ));
    parts.push(hoop(
        [0.040, 0.018],
        [6, 12],
        [-0.008, 2.27, 0.052],
        Coat::Copper,
    ));

    // The bell: its glass burns, its lip turns out in six points.
    let bell = [
        (0.0, 0.0),
        (0.050, -0.005),
        (0.125, -0.07),
        (0.150, -0.18),
        (0.140, -0.27),
        (0.165, -0.33),
        (0.150, -0.33),
        (0.120, -0.26),
        (0.0, -0.20),
    ];
    let bell = thrown(&bell, 18, HANGS, glow([1.0, 0.50, 0.10], 1.6));
    parts.push(lit(bell, Lamp::Bulb { over: 2.6 }));
    let lip = whorl(
        6,
        0.3,
        &[
            [0.135, 0.02, 0.006],
            [0.175, -0.035, 0.008],
            [0.225, -0.05, 0.002],
        ],
        8.0,
        &[Coat::Coral],
    );
    parts.extend(carried(
        lip,
        [0.0, HANGS[1] - 0.28, HANGS[2]],
        id_quat(),
        1.0,
    ));
    let cap = whorl(
        5,
        0.0,
        &[
            [0.01, 0.045, 0.006],
            [0.07, 0.02, 0.008],
            [0.145, -0.09, 0.002],
        ],
        7.0,
        &[Coat::Pane(Glass::Leaf)],
    );
    parts.extend(carried(cap, HANGS, id_quat(), 1.0));

    // The solar leaves: a pair at the bend, one behind it, and two long ones
    // that clasp the foot of the stalk.
    let high = [
        [0.02, 0.0, 0.010],
        [0.16, 0.26, 0.016],
        [0.32, 0.50, 0.015],
        [0.46, 0.84, 0.003],
    ];
    for (turn, size, glass) in [
        (0.35, 0.80, Glass::Leaf),
        (PI - 0.35, 0.72, Glass::Sky),
        (FRAC_PI_2, 0.95, Glass::Leaf),
    ] {
        let leaf = blade(turn, &high, 10.0, [8, 4], Coat::Cells(glass).into());
        parts.extend(carried(vec![leaf], [-0.004, 2.22, 0.055], id_quat(), size));
    }
    let low = [
        [0.03, 0.0, 0.012],
        [0.14, 0.36, 0.017],
        [0.20, 0.78, 0.014],
        [0.36, 1.12, 0.003],
    ];
    for (turn, size) in [(0.5, 1.0), (PI + 0.35, 0.82)] {
        let leaf = blade(turn, &low, 8.0, [8, 4], Coat::Cells(Glass::Leaf).into());
        parts.extend(carried(vec![leaf], [0.0, 0.10, 0.03], id_quat(), size));
    }
    assemble(parts)
}
