//! Veggie planter - a Solarpunk prop. A tub of larch staves as long as two
//! people, a belt of broken tiles round it and a leaf of bent ash over it:
//! runner beans climb the strings of the leaf, chard, lettuces and tomatoes
//! stand before them, and nasturtiums hang over the front.

use crate::catalogue::items::util::{
    assemble, bind, blade, firm, limb, prim_scaled, slab, strut, thrown,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::coats::{Coat, Glass, TURQUOISE};
use super::joinery::{swept, tub};
use super::plants::{Garden, Plant};

pub struct VeggiePlanter;

impl CatalogueEntry for VeggiePlanter {
    fn slug(&self) -> &'static str {
        "veggie_planter"
    }
    fn name(&self) -> &'static str {
        "Veggie Planter"
    }
    fn description(&self) -> &'static str {
        "Tub of larch staves: beans up their strings, tomatoes, chard, lettuces and nasturtiums."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Prop
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Solarpunk]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::SOLAR_BAND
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

/// How much longer the tub is than it is deep, and its soil's height.
const LONG: f32 = 1.95;
const SOIL: f32 = 0.51;

fn build_tree() -> Generator {
    let staves = [
        (0.0, 0.0),
        (0.37, 0.0),
        (0.43, 0.20),
        (0.48, 0.46),
        (0.52, 0.55),
        (0.50, 0.585),
        (0.45, 0.57),
        (0.43, 0.44),
        (0.0, 0.44),
    ];
    // A sledge under the tub: it is the root, for a stretched part would
    // stretch what hangs on it.
    let mut parts = vec![firm(slab([1.10, 0.07, 0.50], [0.0, 0.025, 0.0], Coat::Bog))];
    parts.push(firm(tub(&staves, LONG, 30, [0.0, 0.05, 0.0], Coat::Honey)));
    let belt = [(0.40, 0.17), (0.445, 0.17), (0.478, 0.35), (0.44, 0.35)];
    parts.push(tub(
        &belt,
        LONG,
        30,
        [0.0, 0.05, 0.0],
        Coat::Mosaic(TURQUOISE),
    ));
    let earth = thrown(
        &[(0.0, 0.40), (0.445, 0.44), (0.30, 0.47), (0.0, 0.49)],
        22,
        [0.0; 3],
        Coat::Soil,
    );
    parts.push(prim_scaled(
        earth.kind,
        [0.0; 3],
        earth.transform.rotation,
        [LONG, 1.0, 1.0],
    ));

    // The leaf behind the bed: two ribs that spring from the ends and cross
    // at the tip, and a string from every hand of them to the soil.
    const BACK: f32 = 0.24;
    let side = |s: f32| {
        swept(
            [
                [s * 0.80, 0.30, BACK],
                [s * 1.12, 1.35, BACK + 0.10],
                [s * 0.50, 2.05, BACK + 0.06],
                [-s * 0.07, 2.42, BACK],
            ],
            [0.034, 0.016],
            9,
        )
    };
    for s in [-1.0, 1.0] {
        parts.push(limb(&side(s), [6, 3], Coat::Ash));
        // A small petal of glass where the two part again.
        parts.push(crate::catalogue::items::util::planted(
            blade(
                if s > 0.0 { std::f32::consts::PI } else { 0.0 },
                &[[0.0, 0.0, 0.008], [0.10, 0.12, 0.014], [0.17, 0.30, 0.003]],
                9.0,
                [8, 3],
                Coat::Pane(if s > 0.0 { Glass::Amber } else { Glass::Sky }).into(),
            ),
            [-s * 0.05, 2.36, BACK],
            crate::catalogue::items::util::id_quat(),
        ));
    }
    let arch = side(1.0);
    let mut strings = Vec::new();
    for x in [-0.72, -0.48, -0.24, 0.0, 0.24, 0.48, 0.72_f32] {
        // Where the rib of that side passes over the string's foot.
        let top = arch
            .windows(2)
            .filter(|w| (w[0][0] - x.abs()) * (w[1][0] - x.abs()) <= 0.0)
            .map(|w| {
                let t = (x.abs() - w[0][0]) / (w[1][0] - w[0][0]);
                w[0][1] + t * (w[1][1] - w[0][1])
            })
            .fold(0.0, f32::max);
        strings.push(strut(
            [x, SOIL - 0.02, BACK],
            [x, top, BACK + 0.03],
            0.008,
            5,
            Coat::Lime.into(),
        ));
    }
    parts.extend(bind(strings));

    let y = SOIL;
    let bed = Garden::new(7).sides(6).all([
        (Plant::Bean(1.55), [-0.60, y, BACK - 0.02], 20.0),
        (Plant::Bean(1.80), [-0.22, y, BACK - 0.02], 130.0),
        (Plant::Bean(1.72), [0.16, y, BACK - 0.02], 250.0),
        (Plant::Bean(1.35), [0.56, y, BACK - 0.02], 320.0),
        (Plant::Sunflower(1.55), [0.80, y - 0.02, 0.0], -12.0),
        (Plant::Tomato(0.95), [-0.72, y, -0.02], 40.0),
        (Plant::Tomato(0.80), [0.42, y, -0.02], 140.0),
        (Plant::Chard(1.0), [-0.42, y, -0.06], 0.0),
        (Plant::Chard(1.1), [-0.08, y, -0.02], 50.0),
        (Plant::Lettuce(0.8), [-0.52, y, -0.27], 0.0),
        (Plant::Lettuce(0.9), [-0.17, y, -0.30], 33.0),
        (Plant::Lettuce(0.75), [0.17, y, -0.28], 61.0),
        (Plant::Nasturtium(6.0), [0.46, y + 0.05, -0.34], 14.0),
        (Plant::Nasturtium(5.0), [-0.80, y + 0.05, -0.18], -46.0),
        (Plant::Butterfly(1.0), [0.03, 0.95, -0.24], 30.0),
    ]);
    parts.push(bed.grown());
    assemble(parts)
}
