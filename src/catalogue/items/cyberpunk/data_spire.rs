//! The helix tower (#972): thirty square floors on one axis over a market
//! hall, each turned six degrees past the one under it. What a floor keeps on
//! each of its sides climbs the tower as a ribbon - red panels, a hedge,
//! petrol panels, lanterns - and from corner to corner runs a thread of neon,
//! magenta on one side and cyan on the other. Every tenth floor is a garden
//! in the open; on top, a tea house, and over it a crane before the moon.
//!
//! All but the moon is one grammar, `data_spire.cga`, over the shapes the
//! night market's streets are made of: see [`towers`](super::towers).

use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::coats::Coat;
use super::market::circle;
use super::pack::packed;
use super::street_market::market_rules;
use super::towers::Tower;
use super::tubes::{CRANE, Sketch};

pub struct DataSpire;

impl CatalogueEntry for DataSpire {
    fn slug(&self) -> &'static str {
        "data_spire"
    }
    fn name(&self) -> &'static str {
        "Helix Tower"
    }
    fn description(&self) -> &'static str {
        "Thirty floors turning round one axis, a hedge and red panels winding up them, a neon crane and moon on top."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    /// Leads a settlement of its theme as its landmark (#1783).
    fn leads(&self) -> bool {
        true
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
const GROUND_R: f32 = 8.6;
/// Half the lot it wants (m).
const LOT_HALF: f32 = 9.8;
/// How far a ruin's lean, and as far again its knock on the footing that
/// carries the building, may sway the top (m).
const RUIN_SWAY_M: f32 = 0.5;
/// Its highest point, the top of the moon (m).
pub(super) const TIP: f32 = 119.0;

const SPIRE: Tower = Tower {
    rules: market_rules!("street_market_roof.cga", "towers.cga", "data_spire.cga"),
    lot: [14.0, 14.0],
    fit: [2, 14, 13],
    storey_m: [4.6, 3.2],
    plinth: [12.0, 0.5, 12.0],
    founded: 6.0,
};

fn build_tree() -> Generator {
    // The moon hangs between the two masts of the grammar's `Head`, seven
    // metres off the axis' foot in either plan direction.
    let at = SPIRE.place([7.0, 113.2, -7.0]);
    let mut moon = Sketch::default();
    circle(&mut moon, Coat::Acid, at, 5.3, 32, 0.14);
    circle(&mut moon, Coat::Acid, at, 4.9, 32, 0.05);
    let gas = [Coat::Mint, Coat::Cyan, Coat::Red];
    moon.picture(&CRANE, at, 8.6, 0.12, gas);
    for (y, half) in [(-2.4, 4.7), (-1.0, 5.2), (0.6, 5.2), (2.2, 4.8)] {
        let end = |x: f32| [at[0] + x, at[1] + y, at[2]];
        moon.rod(Coat::Iron, end(-half), end(half), 0.05);
    }
    SPIRE.built(packed(vec![moon.at([0.0; 3])], &[]), Vec::new())
}
