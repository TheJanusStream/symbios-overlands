//! Floodlight - an Industrial-Park prop, and Berlin's street lamp where a
//! Berlin world wears this kit: slim, light, and good from all sides. A
//! blue-black mast on a white foot with a painted stripe at the height of the
//! eye, a yoke on its head, and on the yoke two green enamel shades with
//! amber bulbs under them.

use crate::catalogue::items::fx::ballast_buzz;
use crate::catalogue::items::fx::light::{Lamp, lit_at};
use crate::catalogue::items::util::{bind, boss, cut_round, firm, limb, nest, slab, thrown};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::coats::Coat;
use super::fittings::{collar, rod};

pub struct Floodlight;

impl CatalogueEntry for Floodlight {
    fn slug(&self) -> &'static str {
        "floodlight"
    }
    fn name(&self) -> &'static str {
        "Floodlight"
    }
    fn description(&self) -> &'static str {
        "A slim steel mast with two green enamel shades on its yoke, their bulbs glowing amber."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Prop
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::IndustrialPark]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::INDUSTRIAL_BAND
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

/// The height of the yoke's middle, and how far out its shades hang.
const YOKE: f32 = 6.55;
const OUT: f32 = 0.92;

fn build_tree() -> Generator {
    // One buzz for the lamp, from its foot.
    let mut foot = firm(cut_round(
        &[
            (0.0, 0.0),
            (0.42, 0.0),
            (0.42, 0.40),
            (0.36, 0.48),
            (0.17, 0.56),
            (0.13, 0.95),
            (0.0, 0.95),
        ],
        14,
        [0.0; 3],
        Coat::White,
    ));
    foot.audio = ballast_buzz();

    let mut parts = vec![
        firm(limb(
            &[[0.0, 0.9, 0.0, 0.092], [0.0, YOKE + 0.5, 0.0, 0.055]],
            [10, 2],
            Coat::Steel,
        )),
        // The stripe: this lamp's own among the works' paints.
        collar(
            [0.0, 1.62, 0.0],
            [0.0, 1.0, 0.0],
            [0.115, 0.26],
            Coat::Yellow,
        ),
        collar([0.0, 1.45, 0.0], [0.0, 1.0, 0.0], [0.11, 0.08], Coat::White),
        collar([0.0, 1.79, 0.0], [0.0, 1.0, 0.0], [0.11, 0.08], Coat::White),
        collar(
            [0.0, YOKE, 0.0],
            [0.0, 1.0, 0.0],
            [0.10, 0.22],
            Coat::Yellow,
        ),
        boss(
            [0.10, 0.12, 0.10],
            [6, 10],
            [0.0, YOKE + 0.56, 0.0],
            Coat::Yellow,
        ),
        // A fitter's box at the back, clear of the pavement.
        slab([0.20, 0.42, 0.14], [0.0, 1.12, 0.17], Coat::Steel),
    ];
    // The yoke: one bow from shade to shade over the mast.
    let bow: Vec<[f32; 4]> = [
        [-OUT, -0.02],
        [-0.80, 0.16],
        [-0.45, 0.13],
        [0.0, 0.0],
        [0.45, 0.13],
        [0.80, 0.16],
        [OUT, -0.02],
    ]
    .map(|[x, y]| [x, YOKE + y, 0.0, 0.034])
    .to_vec();
    parts.push(limb(&bow, [6, 2], Coat::Steel));
    for x in [-1.0, 1.0] {
        parts.push(rod(
            [x * 0.06, YOKE + 0.46, 0.0],
            [x * 0.62, YOKE + 0.15, 0.0],
            0.014,
            Coat::Steel,
        ));
        let at = [x * OUT, YOKE - 0.42, 0.0];
        parts.push(thrown(
            &[
                (0.27, 0.05),
                (0.33, 0.0),
                (0.34, 0.03),
                (0.22, 0.19),
                (0.085, 0.27),
                (0.065, 0.42),
                (0.0, 0.42),
            ],
            14,
            at,
            Coat::Green,
        ));
        let bulb = boss(
            [0.17, 0.12, 0.17],
            [6, 12],
            [at[0], at[1] + 0.06, 0.0],
            Coat::Lamp,
        );
        // One light for the pair, between them.
        parts.push(if x < 0.0 {
            lit_at(
                bulb,
                Lamp::Street { over: YOKE - 0.4 },
                [0.0, YOKE - 0.45, 0.0],
            )
        } else {
            bulb
        });
    }
    nest(foot, bind(parts))
}
