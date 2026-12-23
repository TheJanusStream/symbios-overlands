//! Parking stack (#972): the robot garage. An open rack of red steel, four
//! decks of four cells and each with a car in it, nose to the street and its
//! lights on, over a cookshop and two yellow gates; beside it a petrol tower
//! with the lift on its front, a red car on its way up between two yellow
//! rails. On the top deck two cars stand in the sun and somebody has made a
//! garden; on the tower a car in neon tube.
//!
//! All but the sign is one grammar, `parking_stack.cga`, over the shapes the
//! night market's streets are made of: see [`towers`](super::towers).

use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::coats::Coat;
use super::pack::packed;
use super::street_market::market_rules;
use super::towers::{Tower, sign};
use super::tubes::{CAR, Sketch};

pub struct ParkingStack;

impl CatalogueEntry for ParkingStack {
    fn slug(&self) -> &'static str {
        "parking_stack"
    }
    fn name(&self) -> &'static str {
        "Parking Stack"
    }
    fn description(&self) -> &'static str {
        "A robot garage: a car in every cell of a red rack, one going up on the lift, a garden on the top deck."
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
const CLEARANCE: f32 = 20.0;
/// How far the footing's corners reach (m).
const GROUND_R: f32 = 11.4;
/// Half the lot it wants (m).
const LOT_HALF: f32 = 8.5;
/// How far a ruin's lean, and as far again its knock on the footing that
/// carries the building, may sway the top (m).
const RUIN_SWAY_M: f32 = 0.5;
/// Its highest point, the mast on its tower (m).
pub(super) const TIP: f32 = 25.1;

const STACK: Tower = Tower {
    rules: market_rules!("street_market_roof.cga", "towers.cga", "parking_stack.cga"),
    lot: [16.9, 14.9],
    fit: [2, 14, 13],
    storey_m: [3.5, 2.95],
    plinth: [16.9, 0.3, 14.9],
    founded: 6.0,
};

fn build_tree() -> Generator {
    let mut neon = Sketch::default();
    sign(
        &mut neon,
        &CAR,
        STACK.place([2.1, 21.5, -1.8]),
        3.6,
        0.055,
        0.7,
    );
    // The beams of its lamps run past the rack's end.
    let [x, y, z] = STACK.place([2.1, 21.5, -1.8]);
    for (up, out) in [(0.12, 0.79), (0.0, 0.71)] {
        let end = |by: f32| [x - by * 3.6, y + up * 3.6, z + 0.075];
        neon.rod(Coat::Iron, end(0.25), end(out), 0.022);
    }
    let signs = packed(vec![neon.at([0.0; 3])], &[]);
    STACK.built(signs, Vec::new())
}
