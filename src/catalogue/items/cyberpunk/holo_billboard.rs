//! The block round the whale (#972), shown as "Media Facade Block": a market
//! hall, two slim towers hung with capsules on its sides and a great box of
//! flats laid across them. The hole they leave goes right through, nine
//! metres wide and fifteen high, and in it, over a black pool in a garden,
//! swims a whale: a hologram in thin lines, twelve metres long, its brow out
//! over the street. It turns a little to and fro, a few degrees in as many
//! seconds.
//!
//! All but the whale is one grammar, `holo_billboard.cga`, over the shapes
//! the night market's streets are made of: see [`towers`](super::towers).

use crate::catalogue::items::util::{turning, wobbling};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::coats::Coat;
use super::street_market::market_rules;
use super::towers::Tower;
use super::tubes::whale;

pub struct HoloBillboard;

impl CatalogueEntry for HoloBillboard {
    fn slug(&self) -> &'static str {
        "holo_billboard"
    }
    fn name(&self) -> &'static str {
        "Media Facade Block"
    }
    fn description(&self) -> &'static str {
        "Two towers and a box of flats laid across them; through the hole swims a whale of light over a black pool."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Cyberpunk]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::CYBER_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: CLEARANCE,
            min_spawn_dist: 30.0,
        }
    }
    fn lot_half_width(&self) -> f32 {
        LOT_HALF
    }
    fn ground_radius(&self) -> Option<f32> {
        Some(GROUND_R)
    }
    fn ruin_max_lean(&self) -> Option<f32> {
        Some(RUIN_SWAY_M / TIP)
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// How far other buildings keep away, as a circle (m): it keeps every prop
/// of a settlement clear of the walls (#1559).
const CLEARANCE: f32 = 17.0;
/// How far the footing's corners reach (m).
const GROUND_R: f32 = 9.4;
/// Half the lot it wants (m).
const LOT_HALF: f32 = 7.0;
/// How far a ruin's lean, and as far again its knock on the footing that
/// carries the building, may sway the top (m).
const RUIN_SWAY_M: f32 = 0.5;
/// Its highest point, the mast on its roof (m).
pub(super) const TIP: f32 = 37.3;

const BLOCK: Tower = Tower {
    rules: market_rules!("street_market_roof.cga", "towers.cga", "holo_billboard.cga"),
    lot: [13.2, 13.2],
    fit: [2, 12, 13],
    storey_m: [4.6, 3.0],
    plinth: [13.2, 0.3, 13.2],
    founded: 6.0,
};

fn build_tree() -> Generator {
    let swimming = whale(
        BLOCK.place([6.4, 16.3, -5.2]),
        0.95,
        11.6,
        0.06,
        [Coat::Cyan, Coat::Magenta],
    );
    let swimming = turning(swimming, [0.0, 1.0, 0.0], wobbling(4.0, 11.0), Vec::new());
    BLOCK.built(Vec::new(), vec![swimming])
}
