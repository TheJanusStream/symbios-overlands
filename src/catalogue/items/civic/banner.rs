//! Banner - a linen gonfalon under a gilt bud (#972). A prosperity-Rich
//! scatter prop: means enough to hang good cloth out in the weather.
//!
//! The cloth is one [`hung`] sheet, flat in the middle where the needlework
//! is and folded toward its edges, with a band along the hem and three tails.
//! It sways from its bar. In front a sprig is worked on it in gold; whoever
//! walks round sees the same sprig from behind, and a small red bird sits
//! in it that the front keeps quiet about.

use std::f32::consts::PI;

use crate::catalogue::items::util::{
    assemble, boss, cushion, cut_round, firm, hoop, limb, quat_x, quat_z, strut, tipped, turning,
    windblown, worn,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::{ProsperityBand, ProsperityTier, ThemeArchetype};

use super::coats::{Coat, Dye, Wood};
use super::craft::{bud, hung};

/// The bar the cloth hangs from, and how far before the pole.
const BAR_Y: f32 = 3.02;
const BAR_Z: f32 = -0.175;
/// The cloth's width and length.
const WIDE: f32 = 0.84;
const LONG: f32 = 1.55;
/// The folds, from edge to edge.
const FOLDS: [f32; 15] = [
    0.030, -0.034, -0.012, 0.036, -0.006, -0.020, -0.010, -0.012, -0.010, -0.020, -0.004, 0.036,
    -0.014, -0.034, 0.030,
];

pub struct Banner;

impl CatalogueEntry for Banner {
    fn slug(&self) -> &'static str {
        "banner"
    }
    fn name(&self) -> &'static str {
        "Banner"
    }
    fn description(&self) -> &'static str {
        "Indigo linen with a sprig in gold thread. Its back has a bird the front has not."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Prop
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        super::all_themes()
    }
    fn prosperity_band(&self) -> ProsperityBand {
        ProsperityBand::only(ProsperityTier::Rich)
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 1.0,
            min_spawn_dist: 20.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The sprig, worked on the face at depth `z`: a bent stem, leaves in pairs
/// and three buds.
fn sprig(z: f32) -> Vec<Generator> {
    let thread = Coat::Gilt;
    let foot = BAR_Y - 1.22;
    let mut parts = vec![limb(
        &[
            [-0.050, foot, z, 0.012],
            [0.010, foot + 0.22, z, 0.012],
            [0.004, foot + 0.48, z, 0.011],
            [-0.018, foot + 0.72, z, 0.010],
        ],
        [5, 3],
        thread,
    )];
    for (i, (x, up, lean)) in [
        (0.082, 0.165, -0.95_f32),
        (-0.092, 0.225, 1.00),
        (0.104, 0.335, -0.85),
        (-0.092, 0.400, 0.90),
        (0.086, 0.505, -0.75),
        (-0.092, 0.560, 0.80),
    ]
    .into_iter()
    .enumerate()
    {
        let long = 0.088 - 0.005 * i as f32;
        parts.push(tipped(
            cushion(
                [0.034, long, 0.010],
                [1.25, 1.0],
                [6, 8],
                [x, foot + up, z],
                thread,
            ),
            quat_z(lean),
        ));
    }
    for (x, up, lean) in [
        (-0.018, 0.775, 0.05),
        (0.062, 0.690, -0.60),
        (-0.090, 0.700, 0.60),
    ] {
        parts.push(tipped(
            cushion(
                [0.026, 0.050, 0.010],
                [1.0; 2],
                [6, 8],
                [x, foot + up, z],
                Coat::Cloth(Dye::Madder),
            ),
            quat_z(lean),
        ));
    }
    parts
}

/// The bird on the back: a wren, tail up, on the highest pair of leaves.
fn wren(z: f32) -> Vec<Generator> {
    let red = Coat::Cloth(Dye::Madder);
    let at = [0.095, BAR_Y - 0.560];
    vec![
        tipped(
            cushion(
                [0.066, 0.046, 0.011],
                [1.0; 2],
                [7, 10],
                [at[0], at[1], z],
                red,
            ),
            quat_z(-0.35),
        ),
        boss(
            [0.034, 0.032, 0.012],
            [6, 8],
            [at[0] - 0.055, at[1] + 0.045, z],
            red,
        ),
        tipped(
            cushion(
                [0.044, 0.014, 0.010],
                [0.8; 2],
                [5, 6],
                [at[0] + 0.075, at[1] + 0.022, z],
                red,
            ),
            quat_z(1.0),
        ),
        tipped(
            cushion(
                [0.036, 0.020, 0.010],
                [1.0; 2],
                [5, 7],
                [at[0] + 0.012, at[1] - 0.002, z + 0.009],
                Coat::Cloth(Dye::Ochre),
            ),
            quat_z(-0.45),
        ),
        limb(
            &[
                [at[0] - 0.080, at[1] + 0.046, z, 0.010],
                [at[0] - 0.112, at[1] + 0.050, z, 0.010],
            ],
            [4, 2],
            Coat::Gilt,
        ),
        boss(
            [0.010; 3],
            [4, 6],
            [at[0] - 0.062, at[1] + 0.052, z + 0.008],
            Coat::Cloth(Dye::Linen),
        ),
    ]
}

/// The cloth and everything sewn to it, swaying from its bar.
fn gonfalon() -> Generator {
    let bar = limb(
        &[
            [-0.50, BAR_Y, BAR_Z, 0.017],
            [0.0, BAR_Y, BAR_Z, 0.020],
            [0.50, BAR_Y, BAR_Z, 0.017],
        ],
        [8, 2],
        Coat::Plain(Wood::Oak),
    );
    let field = Coat::Cloth(Dye::Indigo);
    let edge = Coat::Cloth(Dye::Ochre);
    let hem = BAR_Y - LONG;
    let mut parts = vec![
        hung(
            [WIDE, LONG, 0.010],
            &FOLDS,
            [0.0, 0.80],
            [0.0, BAR_Y, BAR_Z],
            field,
        ),
        hung(
            [WIDE + 0.006, 0.075, 0.019],
            &FOLDS,
            [0.0, 0.04],
            [0.0, hem + 0.115, BAR_Z],
            edge,
        ),
        hung(
            [WIDE + 0.004, 0.105, 0.040],
            &[0.0; 5],
            [0.0, 0.0],
            [0.0, BAR_Y + 0.030, BAR_Z],
            edge,
        ),
    ];
    // The tails hang on by the hem's own folds: a cloth that narrows upward,
    // turned over.
    for (i, x) in [-0.28_f32, 0.0, 0.28].into_iter().enumerate() {
        let part = i * 5;
        let waves: Vec<f32> = FOLDS[part..part + 5].iter().map(|z| -z).collect();
        let long = [0.35, 0.43, 0.35][i];
        let tail = hung(
            [0.275, long, 0.010],
            &waves,
            [0.97, 0.6],
            [x, hem + 0.062, 0.0],
            field,
        );
        let mut tail = tipped(tail, quat_x(PI));
        tail.transform.translation.0[2] = BAR_Z;
        parts.push(tail);
        let mut tassel = bud([x, hem - long + 0.082, BAR_Z], 0.085, Coat::Gilt);
        tassel.transform.rotation = quat_x(PI);
        parts.push(tassel);
    }
    for side in [-1.0_f32, 1.0] {
        parts.push(boss(
            [0.036; 3],
            [7, 10],
            [side * 0.515, BAR_Y, BAR_Z],
            Coat::Gilt,
        ));
    }
    // Front and back: how far the cloth's middle stands out either way.
    parts.extend(sprig(BAR_Z - 0.016));
    parts.extend(sprig(BAR_Z - 0.001));
    parts.extend(wren(BAR_Z + 0.002));
    turning(bar, [1.0, 0.0, 0.0], windblown(6.0), parts)
}

fn build_tree() -> Generator {
    let foot = worn([0.40, 0.42, 0.40], 0.02, [0.0, -0.10, 0.0], Coat::Stone);
    let collar = cut_round(
        &[
            (0.0, 0.10),
            (0.150, 0.10),
            (0.150, 0.135),
            (0.110, 0.165),
            (0.085, 0.175),
            (0.070, 0.225),
            (0.0, 0.225),
        ],
        16,
        [0.0; 3],
        Coat::Stone,
    );
    let pole = limb(
        &[
            [0.0, 0.15, 0.0, 0.050],
            [0.0, 1.20, 0.0, 0.046],
            [0.0, 2.40, 0.0, 0.038],
            [0.0, 3.34, 0.0, 0.031],
        ],
        [10, 2],
        Coat::Plain(Wood::Oak),
    );
    let mut parts = vec![firm(foot), collar, firm(pole)];
    parts.push(bud([0.0, 3.33, 0.0], 0.26, Coat::Gilt));
    for y in [0.30, 1.30, 3.02] {
        parts.push(hoop(
            [0.047 - 0.004 * y, 0.013],
            [5, 12],
            [0.0, y, 0.0],
            Coat::Patina,
        ));
    }
    // Two irons that hold the bar off the pole, and a stay above them.
    for side in [-0.13_f32, 0.13] {
        parts.push(strut(
            [0.0, BAR_Y - 0.02, 0.0],
            [side, BAR_Y, BAR_Z],
            0.012,
            6,
            Coat::Iron.into(),
        ));
        parts.push(strut(
            [0.0, 3.24, 0.0],
            [side * 1.6, BAR_Y + 0.012, BAR_Z],
            0.010,
            5,
            Coat::Iron.into(),
        ));
    }
    parts.push(gonfalon());
    assemble(parts)
}
