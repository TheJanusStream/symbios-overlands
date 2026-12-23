//! Statue plinth - an AncientClassical prop, and the painted town in one
//! figure: a goddess as her own time saw her, her gown cream and vermilion,
//! her helmet gold with a red crest, her shield blue with the gorgon's head
//! on it, on a pedestal hung with laurel.

use crate::catalogue::items::util::{firm, id_quat, nest, quat_y, slab, worn};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::coats::Coat;
use super::figures::{Goddess, Holds};
use super::garden::garland;
use super::relief::Band;
use crate::catalogue::items::util::bind;

pub struct StatuePlinth;

impl CatalogueEntry for StatuePlinth {
    fn slug(&self) -> &'static str {
        "statue_plinth"
    }
    fn name(&self) -> &'static str {
        "Statue Plinth"
    }
    fn description(&self) -> &'static str {
        "Athena in her painted gown, with spear, gold helmet and blue shield, on a garlanded marble pedestal."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Prop
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::AncientClassical]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::ANCIENT_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 1.4,
            min_spawn_dist: 20.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The die's side, its foot and its top.
const DIE: f32 = 0.92;
const FOOT: f32 = 0.42;
const TOP: f32 = 1.32;

fn pedestal() -> Vec<Generator> {
    let mut parts = vec![
        firm(worn(
            [1.16, 0.16, 1.16],
            0.03,
            [0.0, 0.36, 0.0],
            Coat::Marble,
        )),
        firm(slab(
            [DIE, TOP - FOOT + 0.04, DIE],
            [0.0, (TOP + FOOT) / 2.0, 0.0],
            Coat::Marble,
        )),
        slab([DIE + 0.10, 0.05, DIE + 0.10], [0.0, 0.455, 0.0], Coat::Red),
        slab([DIE + 0.07, 0.04, DIE + 0.07], [0.0, 1.10, 0.0], Coat::Gold),
        firm(worn(
            [1.22, 0.15, 1.22],
            0.03,
            [0.0, 1.39, 0.0],
            Coat::Marble,
        )),
        firm(worn(
            [0.94, 0.10, 0.94],
            0.03,
            [0.0, 1.50, 0.0],
            Coat::Marble,
        )),
    ];
    parts.push(Band::Meander(Coat::Gold, Coat::Blue).round_box(
        [DIE + 0.03, DIE + 0.03],
        [0.18, 0.07],
        0.0,
        [0.0, 1.21, 0.0],
    ));
    // A swag on every side, from corner to corner.
    for side in 0..4 {
        let turn = quat_y(side as f32 * std::f32::consts::FRAC_PI_2);
        let z = -DIE / 2.0 - 0.035;
        let swag = garland([-0.37, 1.03, z], [0.37, 1.03, z], 0.20, 0.048);
        parts.extend(crate::catalogue::items::util::carried(
            swag, [0.0; 3], turn, 1.0,
        ));
    }
    parts
}

fn build_tree() -> Generator {
    let step = firm(worn(
        [1.40, 0.46, 1.40],
        0.03,
        [0.0, 0.07, 0.0],
        Coat::Marble,
    ));
    let mut parts = pedestal();
    let athena = Goddess {
        gown: Coat::Cream,
        mantle: Coat::Red,
        holds: Holds::Arms,
        wings: false,
    };
    parts.extend(athena.at([0.02, 1.54, 0.02], 1.06, id_quat()));
    nest(step, bind(parts))
}
