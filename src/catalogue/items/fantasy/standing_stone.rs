//! Standing stone - a High-Fantasy *poor* secondary. A holed menhir that
//! has leaned for a thousand years, ivy up its back and old spirals still
//! faintly awake on its face. A thorn grew up beside it; whoever wishes
//! ties a ribbon to it and leaves a candle.

use crate::catalogue::items::util::{
    blob_box, blob_ellipsoid, blob_group, carved, cushion, firm, footing_disc, glow, id_quat, limb,
    nest, prim, quat_mul, quat_x, quat_y, quat_z, slab, thrown, tipped, turning, windblown,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::coats::{Coat, TEAL};
use super::growth::{RED, Toadstool, tuft};
use super::ornament::{candle, rune};

pub struct StandingStone;

impl CatalogueEntry for StandingStone {
    fn slug(&self) -> &'static str {
        "standing_stone"
    }
    fn name(&self) -> &'static str {
        "Standing Stone"
    }
    fn description(&self) -> &'static str {
        "Leaning holed menhir with old spirals faintly awake on it, wishing ribbons on the thorn beside it."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Fantasy]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::FANTASY_POOR
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 3.0,
            min_spawn_dist: 26.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The stone, leaning as it was grown and not as it is turned, for it
/// carries nothing and nothing hangs from it.
fn menhir() -> Generator {
    let lumps = vec![
        blob_box([-0.02, 0.35, 0.02], [0.56, 0.50, 0.24], 0.0),
        blob_box([0.06, 1.15, 0.0], [0.50, 0.50, 0.20], 0.30),
        blob_box([0.16, 1.95, -0.02], [0.47, 0.50, 0.18], 0.30),
        blob_box([0.27, 2.62, -0.03], [0.36, 0.34, 0.15], 0.30),
        blob_ellipsoid([0.36, 3.05, -0.04], [0.22, 0.32, 0.14], 0.30),
        blob_ellipsoid([-0.40, 0.75, 0.05], [0.20, 0.45, 0.18], 0.20),
        carved(blob_ellipsoid([0.25, 2.48, 0.0], [0.20, 0.24, 0.60], 0.06)),
    ];
    prim(
        blob_group(lumps, 44, Coat::Rock.into()),
        [0.0, 0.0, 0.0],
        id_quat(),
    )
}

/// The thorn: a bent trunk, its boughs, a few leaves, and the ribbons.
fn thorn() -> Vec<Generator> {
    let mut parts = vec![
        limb(
            &[
                [1.02, -0.15, 0.42, 0.15],
                [0.98, 0.30, 0.40, 0.11],
                [1.12, 0.85, 0.30, 0.095],
                [0.98, 1.35, 0.32, 0.080],
                [1.14, 1.80, 0.22, 0.062],
                [1.42, 2.12, 0.10, 0.045],
                [1.75, 2.26, -0.06, 0.028],
                [1.98, 2.20, -0.16, 0.012],
            ],
            [8, 3],
            Coat::Bark,
        ),
        limb(
            &[
                [1.00, 1.32, 0.32, 0.055],
                [0.80, 1.72, 0.42, 0.045],
                [0.78, 2.10, 0.55, 0.032],
                [0.94, 2.42, 0.62, 0.014],
            ],
            [7, 3],
            Coat::Bark,
        ),
        limb(
            &[
                [1.12, 0.88, 0.30, 0.050],
                [1.42, 1.14, 0.16, 0.040],
                [1.60, 1.42, -0.08, 0.026],
                [1.82, 1.50, -0.22, 0.012],
            ],
            [7, 3],
            Coat::Bark,
        ),
    ];
    for (i, (at, half)) in [
        ([1.72, 2.38, -0.04], [0.44, 0.30, 0.38]),
        ([0.92, 2.46, 0.58], [0.36, 0.28, 0.34]),
        ([1.70, 1.58, -0.12], [0.28, 0.14, 0.24]),
        ([1.24, 2.10, 0.20], [0.26, 0.15, 0.24]),
    ]
    .into_iter()
    .enumerate()
    {
        parts.push(tuft(
            at,
            half,
            9,
            i + 3,
            [Coat::Blossom, Coat::Leaf][(i / 2) % 2],
        ));
    }
    for (i, [x, y, z]) in [
        [1.50, 2.14, 0.06],
        [1.86, 2.23, -0.12],
        [1.42, 1.14, 0.16],
        [1.66, 1.46, -0.12],
        [0.79, 1.92, 0.48],
    ]
    .into_iter()
    .enumerate()
    {
        let coat = [
            Coat::Cap,
            Coat::Wax,
            Coat::VioletPaint,
            Coat::Blossom,
            Coat::IndigoPaint,
        ][i];
        let long = 0.42 + 0.09 * (i % 3) as f32;
        let knot = cushion([0.045, 0.035, 0.045], [1.0; 2], [6, 8], [x, y, z], coat);
        let tail = |e: f32, long: f32| {
            let cloth = slab(
                [0.055, long, 0.010],
                [x + e * 0.03, y - long / 2.0, z + e * 0.012],
                coat,
            );
            tipped(cloth, quat_mul(quat_y(0.3 * e), quat_z(e * 0.10)))
        };
        parts.push(turning(
            knot,
            [1.0, 0.0, 0.0],
            windblown(22.0),
            vec![tail(-1.0, long), tail(1.0, long * 0.78)],
        ));
    }
    parts
}

fn build_tree() -> Generator {
    let mound = cushion(
        [1.40, 0.30, 1.20],
        [0.6, 1.0],
        [8, 22],
        [0.18, 0.0, 0.05],
        Coat::Moss,
    );
    let mut parts = vec![firm(menhir())];
    let old = |strength: f32| glow(TEAL, strength);
    for (kind, at, tall) in [
        (0, [0.06, 1.45, -0.262], 0.62),
        (1, [0.00, 0.74, -0.285], 0.46),
    ] {
        parts.extend(rune(kind, at, tall, old(0.75)));
    }
    parts.extend(thorn());
    for (i, (at, half)) in [
        ([-0.42, 0.55, 0.16], [0.26, 0.42, 0.22]),
        ([-0.36, 1.15, 0.15], [0.20, 0.36, 0.17]),
        ([-0.27, 1.70, 0.12], [0.16, 0.30, 0.15]),
        ([-0.20, 2.15, 0.10], [0.12, 0.20, 0.12]),
        ([0.45, 0.24, -0.62], [0.24, 0.10, 0.18]),
    ]
    .into_iter()
    .enumerate()
    {
        parts.push(tuft(at, half, 10, i + 11, Coat::Leaf));
    }
    // Two that fell, and one that is on its way.
    for (at, half, [x, y, z]) in [
        ([-0.86, 0.20, -0.42], [0.20, 0.36, 0.15], [0.10, 0.4, 0.55]),
        ([0.62, 0.17, 0.86], [0.42, 0.17, 0.20], [0.05, 0.5, 0.10]),
        ([-0.70, 0.12, 0.62], [0.24, 0.15, 0.19], [0.2, 1.0, 0.0]),
    ] {
        let stone = cushion(half, [0.55, 0.5], [8, 14], at, Coat::Rock);
        parts.push(firm(tipped(
            stone,
            quat_mul(quat_y(y), quat_mul(quat_x(x), quat_z(z))),
        )));
    }
    // What was left at its foot: two candles, burnt low, and a bowl.
    parts.extend(candle([-0.20, 0.22, -0.52], 0.16, None));
    parts.extend(candle([-0.36, 0.21, -0.48], 0.09, None));
    let bowl = [
        (0.0, 0.0),
        (0.07, 0.01),
        (0.12, 0.07),
        (0.105, 0.07),
        (0.0, 0.03),
    ];
    parts.push(thrown(&bowl, 14, [0.08, 0.23, -0.58], Coat::OldGold));
    for (foot, height, radius) in [
        ([0.95, 0.16, -0.40], 0.26, 0.12),
        ([1.10, 0.14, -0.30], 0.17, 0.08),
        ([-0.95, 0.12, 0.20], 0.20, 0.10),
    ] {
        let stool = Toadstool {
            foot,
            height,
            radius,
            turn: 5.2,
            spots: 6,
            ..RED
        };
        parts.extend(stool.build());
    }
    parts.push(footing_disc(1.0, 3.0));
    nest(firm(mound), parts)
}
