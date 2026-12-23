//! Arcade block (#972): three great boxes of flats, each in a skin of its
//! own (rose concrete, petrol enamel, mint tile), pushed out of line on each
//! other over a row of shops behind red columns. A balcony to nearly every
//! flat, with washing, green or a lantern on it; on the front of the middle
//! box, which has none, a fox's mask in neon tube five metres wide; a tea
//! house, a garden and a water tank on the roof.
//!
//! All but the sign and its transformer is one grammar, `arcade_block.cga`,
//! over the shapes the night market's streets are made of: see
//! [`towers`](super::towers).

use crate::catalogue::items::util::slab;
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::coats::Coat;
use super::fx;
use super::pack::packed;
use super::street_market::market_rules;
use super::towers::{Tower, sign};
use super::tubes::{MASK, Sketch};

pub struct ArcadeBlock;

impl CatalogueEntry for ArcadeBlock {
    fn slug(&self) -> &'static str {
        "arcade_block"
    }
    fn name(&self) -> &'static str {
        "Arcade Block"
    }
    fn description(&self) -> &'static str {
        "Three boxes of flats out of line on a red arcade of shops, a neon fox on the front, a tea house on top."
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
            min_spawn_dist: 34.0,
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
const CLEARANCE: f32 = 18.0;
/// How far the footing's corners reach (m).
const GROUND_R: f32 = 10.0;
/// Half the lot it wants (m).
const LOT_HALF: f32 = 7.1;
/// How far a ruin's lean, and as far again its knock on the footing that
/// carries the building, may sway the top (m).
const RUIN_SWAY_M: f32 = 0.5;
/// Its highest point, the mast on its roof (m).
pub(super) const TIP: f32 = 32.2;

const BLOCK: Tower = Tower {
    rules: market_rules!("street_market_roof.cga", "towers.cga", "arcade_block.cga"),
    lot: [14.0, 14.0],
    fit: [2, 14, 13],
    storey_m: [5.3, 3.25],
    plinth: [14.0, 0.3, 14.0],
    founded: 6.0,
};

fn build_tree() -> Generator {
    let mut neon = Sketch::default();
    sign(
        &mut neon,
        &MASK,
        BLOCK.place([7.2, 15.9, -0.35]),
        5.4,
        0.075,
        0.75,
    );
    let signs = packed(vec![neon.at([0.0; 3])], &[]);
    let mut buzzing = slab(
        [0.62, 0.9, 0.34],
        BLOCK.place([12.6, 2.1, -2.45]),
        Coat::Yellow,
    );
    buzzing.audio = fx::neon_buzz();
    BLOCK.built(signs, vec![buzzing])
}
