//! Bonsai - a Feudal-Japan prop (#972). An old pine in an indigo tray, its
//! trunk thrown out over the edge of a black lacquer stand, its needles
//! pruned into clouds; beside it a stone and a seedling maple.

use crate::catalogue::items::util::{
    battered, bind, boss, cushion, drum, firm, limb, nest, slab, thrown,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::coats::Coat;
use super::garden::{Bough, Tree, rock};

pub struct Bonsai;

impl CatalogueEntry for Bonsai {
    fn slug(&self) -> &'static str {
        "bonsai"
    }
    fn name(&self) -> &'static str {
        "Bonsai"
    }
    fn description(&self) -> &'static str {
        "Old pine pruned into clouds, leaning out of an indigo tray on a black lacquer stand."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Prop
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::FeudalJapan]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::FEUDAL_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 0.8,
            min_spawn_dist: 20.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The height of the stand's top and of the soil in the tray.
const STAND: f32 = 0.56;
const SOIL: f32 = 0.74;

fn build_tree() -> Generator {
    let root = firm(slab(
        [1.18, 0.05, 0.66],
        [0.0, STAND - 0.025, 0.0],
        Coat::Black,
    ));
    let mut plain = vec![
        slab(
            [1.24, 0.028, 0.72],
            [0.0, STAND - 0.062, 0.0],
            Coat::Vermilion,
        ),
        slab([1.04, 0.10, 0.52], [0.0, STAND - 0.12, 0.0], Coat::Black),
        slab([0.98, 0.028, 0.46], [0.0, 0.13, 0.0], Coat::Black),
    ];
    let mut parts = Vec::new();
    // Four legs that swell at the knee and end in a scroll.
    for (x, z) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        let p = |out: f32, y: f32, r: f32| [x * (0.50 + out), y, z * (0.24 + out), r];
        parts.push(limb(
            &[
                p(0.0, STAND - 0.09, 0.045),
                p(0.055, 0.36, 0.045),
                p(0.0, 0.16, 0.030),
                p(0.02, 0.04, 0.034),
                p(0.06, 0.02, 0.026),
            ],
            [8, 3],
            Coat::Black,
        ));
        plain.push(slab(
            [0.10, 0.05, 0.10],
            [x * 0.50, STAND - 0.092, z * 0.24],
            Coat::Gold,
        ));
    }
    // A cloud cut into the apron, gilt.
    for e in [-1.0, 1.0] {
        plain.push(slab(
            [0.34, 0.030, 0.012],
            [0.0, STAND - 0.135, e * 0.262],
            Coat::Gold,
        ));
        plain.push(slab(
            [0.18, 0.026, 0.012],
            [0.0, STAND - 0.108, e * 0.2615],
            Coat::Gold,
        ));
    }
    // The tray: an indigo glaze over four feet, a lip round the soil.
    let mut tray = battered(
        [0.70, 0.17, 0.42],
        [-0.12, STAND + 0.035, 0.0],
        [-0.12, -0.14],
        0.05,
        Coat::Rib,
    );
    tray = firm(tray);
    parts.push(tray);
    for (x, z) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        plain.push(slab(
            [0.09, 0.05, 0.08],
            [-0.12 + x * 0.27, STAND + 0.022, z * 0.14],
            Coat::Tile,
        ));
    }
    for e in [-1.0, 1.0] {
        plain.push(slab(
            [0.81, 0.045, 0.05],
            [-0.12, SOIL - 0.010, e * 0.225],
            Coat::Rib,
        ));
        plain.push(slab(
            [0.05, 0.049, 0.47],
            [-0.12 + e * 0.385, SOIL - 0.0105, 0.0],
            Coat::Rib,
        ));
        plain.push(slab(
            [0.60, 0.018, 0.010],
            [-0.12, STAND + 0.125, e * 0.222],
            Coat::White,
        ));
    }
    parts.push(cushion(
        [0.35, 0.07, 0.19],
        [0.8, 0.5],
        [6, 14],
        [-0.12, SOIL - 0.02, 0.0],
        Coat::Moss,
    ));
    parts.push(rock(
        [0.12, SOIL + 0.03, -0.09],
        [0.08, 0.08, 0.06],
        0.5,
        Coat::Granite,
    ));
    // The pine: out over the edge, then up again.
    let bough = |on, to, wide| Bough { on, to, wide };
    parts.extend(Tree::Pine.grown(
        &[
            [-0.24, SOIL - 0.04, 0.02, 0.085],
            [-0.20, SOIL + 0.10, 0.01, 0.062],
            [-0.02, SOIL + 0.26, -0.02, 0.055],
            [0.03, SOIL + 0.42, -0.03, 0.045],
            [-0.12, SOIL + 0.56, 0.0, 0.036],
            [-0.14, SOIL + 0.70, 0.02, 0.026],
            [-0.05, SOIL + 0.84, 0.02, 0.016],
        ],
        &[
            bough(2, [0.46, SOIL + 0.20, -0.06], 0.50),
            bough(3, [0.34, SOIL + 0.50, 0.08], 0.44),
            bough(4, [-0.46, SOIL + 0.50, 0.04], 0.46),
            bough(5, [-0.30, SOIL + 0.76, -0.10], 0.38),
            bough(6, [0.02, SOIL + 0.90, 0.02], 0.42),
        ],
        4,
    ));
    // Roots that grip the moss.
    for (k, turn) in [0.3_f32, 1.9, 3.4, 5.0].into_iter().enumerate() {
        let (s, c) = turn.sin_cos();
        let long = 0.13 + 0.02 * k as f32;
        parts.push(limb(
            &[
                [-0.24 + 0.03 * c, SOIL + 0.07, 0.02 + 0.03 * s, 0.034],
                [-0.24 + long * c, SOIL + 0.02, 0.02 + 0.8 * long * s, 0.014],
            ],
            [6, 2],
            Coat::Bark,
        ));
    }
    // A seedling maple in a bowl of its own.
    let bowl = [0.44, STAND, -0.15];
    parts.push(thrown(
        &[
            (0.0, 0.0),
            (0.05, 0.0),
            (0.05, 0.015),
            (0.085, 0.05),
            (0.095, 0.10),
            (0.080, 0.10),
            (0.070, 0.085),
            (0.0, 0.085),
        ],
        14,
        bowl,
        Coat::Vermilion,
    ));
    parts.push(drum(
        0.066,
        0.02,
        10,
        [bowl[0], STAND + 0.085, bowl[2]],
        Coat::Bark,
    ));
    let twig = |x: f32, y: f32, r: f32| [bowl[0] + x, STAND + y, bowl[2], r];
    parts.push(limb(
        &[
            twig(0.0, 0.08, 0.014),
            twig(0.012, 0.17, 0.010),
            twig(-0.01, 0.25, 0.010),
        ],
        [6, 2],
        Coat::Bark,
    ));
    for (x, y, z, r) in [(-0.045, 0.25, 0.01, 0.07), (0.045, 0.29, -0.02, 0.065)] {
        let at = [bowl[0] + x, STAND + y, bowl[2] + z];
        parts.push(boss([r, r * 0.55, r * 0.9], [6, 10], at, Coat::Maple));
    }
    parts.extend(bind(plain));
    nest(root, parts)
}
