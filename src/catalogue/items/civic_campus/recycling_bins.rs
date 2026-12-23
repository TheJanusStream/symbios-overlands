//! Recycling bins - a Civic/Campus *poor* prop (#972). Three round-shouldered
//! bins on wheels in blue, wine and moss green, each with the sign of what it
//! takes in white - paper, bottles, leaves - and what did not fit: a stack of
//! papers, a pair of bottles, leaves under a lid. On the middle one sits the
//! porter's black cat.

use crate::catalogue::items::util::{
    battered, blade, blob_ellipsoid, blob_group, boss, carried, cushion, cut_round, disc, firm,
    id_quat, limb, nest, planted, prim, quat_mul, quat_x, quat_y, quat_z, slab, thrown, tipped,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::coats::Coat;
use super::emblems::fallen;

pub struct RecyclingBins;

impl CatalogueEntry for RecyclingBins {
    fn slug(&self) -> &'static str {
        "recycling_bins"
    }
    fn name(&self) -> &'static str {
        "Recycling Bins"
    }
    fn description(&self) -> &'static str {
        "Three painted bins for paper, bottles and leaves, and the porter's black cat on the middle one."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Prop
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::CivicCampus]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::CAMPUS_POOR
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

/// How high a bin's rim stands, and how far apart the bins do.
const RIM: f32 = 0.98;
const APART: f32 = 0.64;

/// A bin on its two wheels about x = 0, its lid opened by `open`: the body
/// first, for the first of them is the piece's root.
fn bin(coat: Coat, open: f32) -> Vec<Generator> {
    let mut parts = vec![
        firm(battered(
            [0.52, RIM - 0.05, 0.56],
            [0.0, 0.05, 0.0],
            [-0.10, -0.12],
            0.06,
            coat,
        )),
        slab([0.60, 0.05, 0.66], [0.0, RIM - 0.02, 0.0], coat),
        // The bar one pulls it by, and the axle behind.
        limb(
            &[
                [-0.20, RIM, 0.32, 0.017],
                [-0.20, RIM + 0.02, 0.41, 0.017],
                [0.20, RIM + 0.02, 0.41, 0.017],
                [0.20, RIM, 0.32, 0.017],
            ],
            [6, 3],
            Coat::Iron,
        ),
        limb(
            &[[-0.29, 0.10, 0.22, 0.016], [0.29, 0.10, 0.22, 0.016]],
            [6, 2],
            Coat::Iron,
        ),
    ];
    for e in [-1.0_f32, 1.0] {
        parts.push(tipped(
            cut_round(
                &[
                    (0.0, -0.03),
                    (0.08, -0.03),
                    (0.10, -0.015),
                    (0.10, 0.015),
                    (0.08, 0.03),
                    (0.0, 0.03),
                ],
                14,
                [e * 0.275, 0.10, 0.22],
                Coat::Rubber,
            ),
            quat_z(std::f32::consts::FRAC_PI_2),
        ));
    }
    // The lid swings on the back rim.
    let turn = quat_x(open);
    parts.extend(carried(
        vec![cushion(
            [0.315, 0.055, 0.345],
            [0.5, 0.25],
            [8, 20],
            [0.0, 0.035, -0.335],
            coat,
        )],
        [0.0, RIM, 0.33],
        turn,
        1.0,
    ));
    parts
}

/// A white round on a bin's front, and in it what the bin takes.
fn sign(kind: usize) -> Vec<Generator> {
    // Drawn upright about its middle, then laid against the bin's front,
    // which leans out to its rim.
    let mut parts = vec![disc(0.145, 0.03, 20, [0.0, 0.0, -0.006], Coat::White)];
    let z = -0.026;
    match kind {
        // Paper: a sheet with two lines.
        0 => {
            parts.push(slab([0.13, 0.17, 0.014], [0.0, 0.0, z], Coat::Blue));
            for y in [0.03_f32, -0.02] {
                parts.push(slab(
                    [0.085, 0.016, 0.014],
                    [0.0, y, z - 0.006],
                    Coat::White,
                ));
            }
        }
        // A bottle.
        1 => {
            parts.push(slab([0.075, 0.12, 0.014], [0.0, -0.025, z], Coat::Wine));
            parts.push(disc(0.036, 0.008, 12, [0.0, 0.032, z], Coat::Wine));
            parts.push(slab(
                [0.030, 0.07, 0.014],
                [0.0, 0.075, z - 0.001],
                Coat::Wine,
            ));
        }
        // A leaf on its stalk.
        _ => {
            parts.push(planted(
                blade(
                    0.0,
                    &[
                        [0.0, 0.0, 0.005],
                        [0.05, 0.0, 0.010],
                        [0.11, 0.0, 0.008],
                        [0.17, 0.0, 0.002],
                    ],
                    5.0,
                    [6, 2],
                    Coat::Scarlet.into(),
                ),
                [0.0, -0.075, z],
                quat_mul(quat_z(1.35), quat_x(std::f32::consts::FRAC_PI_2)),
            ));
        }
    }
    carried(parts, [0.0, 0.60, -0.300], quat_x(-0.037), 1.0)
}

/// The cat, 0.36 high, sitting with its tail round its feet.
fn cat() -> Vec<Generator> {
    let mut parts = vec![prim(
        blob_group(
            vec![
                blob_ellipsoid([0.0, 0.10, 0.04], [0.095, 0.105, 0.115], 0.05),
                blob_ellipsoid([0.0, 0.19, -0.015], [0.070, 0.100, 0.075], 0.05),
                blob_ellipsoid([0.0, 0.305, -0.045], [0.062, 0.055, 0.062], 0.03),
                blob_ellipsoid([-0.035, 0.07, -0.07], [0.026, 0.080, 0.030], 0.03),
                blob_ellipsoid([0.035, 0.07, -0.07], [0.026, 0.080, 0.030], 0.03),
                blob_ellipsoid([-0.038, 0.365, -0.035], [0.017, 0.036, 0.012], 0.015),
                blob_ellipsoid([0.038, 0.365, -0.035], [0.017, 0.036, 0.012], 0.015),
            ],
            30,
            Coat::Rubber.into(),
        ),
        [0.0; 3],
        id_quat(),
    )];
    parts.push(limb(
        &[
            [0.05, 0.03, 0.13, 0.024],
            [0.15, 0.022, 0.08, 0.022],
            [0.14, 0.020, -0.06, 0.020],
            [0.04, 0.020, -0.12, 0.013],
        ],
        [6, 4],
        Coat::Rubber,
    ));
    for e in [-1.0_f32, 1.0] {
        parts.push(boss(
            [0.012, 0.010, 0.010],
            [6, 8],
            [e * 0.026, 0.312, -0.099],
            Coat::Gilt,
        ));
    }
    parts
}

fn build_tree() -> Generator {
    let mut parts = Vec::new();
    for (i, (coat, open, turn)) in [
        (Coat::Blue, 0.62, 0.0),
        (Coat::Wine, 0.0, -0.03),
        (Coat::Moss, 0.16, 0.08),
    ]
    .into_iter()
    .enumerate()
    {
        let at = [APART * (1.0 - i as f32), 0.0, 0.0];
        parts.extend(carried(bin(coat, open), at, quat_y(turn), 1.0));
        parts.extend(carried(sign(i), at, quat_y(turn), 1.0));
    }
    // Papers stand up out of the first; two more bundles never reached it.
    for (i, x) in [-0.12_f32, 0.02, 0.15].into_iter().enumerate() {
        parts.push(tipped(
            slab(
                [0.12, 0.52, 0.34],
                [APART + x, 0.92 + 0.03 * i as f32, -0.02],
                Coat::Paper,
            ),
            quat_z(0.14 - 0.12 * i as f32),
        ));
    }
    for (i, turn) in [0.25_f32, -0.1].into_iter().enumerate() {
        let y = 0.075 + 0.15 * i as f32;
        parts.push(tipped(
            slab([0.34, 0.15, 0.25], [APART + 0.03, y, -0.52], Coat::Paper),
            quat_y(turn),
        ));
        parts.push(tipped(
            slab([0.352, 0.156, 0.035], [APART + 0.03, y, -0.52], Coat::Wine),
            quat_y(turn),
        ));
    }
    parts.extend(carried(
        cat(),
        [0.02, RIM + 0.085, -0.02],
        quat_y(0.35),
        1.0,
    ));
    for (x, z) in [(-0.13_f32, -0.44_f32), (0.02, -0.50)] {
        parts.push(thrown(
            &[
                (0.0, 0.0),
                (0.042, 0.005),
                (0.042, 0.17),
                (0.016, 0.23),
                (0.016, 0.30),
                (0.0, 0.30),
            ],
            10,
            [x, 0.0, z],
            Coat::Sky,
        ));
    }
    parts.push(boss(
        [0.20, 0.10, 0.22],
        [8, 14],
        [-APART, RIM + 0.02, -0.04],
        Coat::Ivy,
    ));
    parts.extend(fallen(
        &[
            [-0.52, 0.0, -0.44],
            [-0.86, 0.0, -0.40],
            [-0.30, 0.0, -0.62],
            [0.28, 0.0, -0.66],
        ],
        2,
    ));
    let root = parts.remove(0);
    nest(root, parts)
}
