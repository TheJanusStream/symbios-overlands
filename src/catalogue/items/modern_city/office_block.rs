//! The office block of 1931 (#972): three tiers of buff brick over a
//! limestone storey of tall windows, each tier a step in from the one below
//! and its terrace planted. Stone piers run from the pavement past every
//! parapet with fluted bronze between the windows, and a lantern stands on
//! top, lit from dusk, a gilded sunburst over each of its four faces under a
//! copper roof in steps.
//!
//! It has no back: the same windows and shops go all the way round. The
//! building is one grammar (`office_block.cga`) over the street's shared
//! rules; the globes at its door and the flag are parts of their own.

use crate::catalogue::items::fx::light::Lamp;
use crate::catalogue::items::util::{attach, footing};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::masonry::raised;
use super::ornament::{flag, wall_globe};
use super::street_metropolis::metropolis_rules;
use super::{CITY_BAND, fx};

/// The ground storey, wall to wall.
const LOT: [f32; 2] = [14.0, 11.0];
/// The top step of the copper roof.
const TOP: f32 = 28.7;

const RULES: &str = metropolis_rules!("office_block.cga");

pub struct OfficeBlock;

impl CatalogueEntry for OfficeBlock {
    fn slug(&self) -> &'static str {
        "office_block"
    }
    fn name(&self) -> &'static str {
        "Office Block"
    }
    fn description(&self) -> &'static str {
        "Offices of 1931 in three planted tiers, fluted bronze, gilded sunbursts round a lit lantern."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    /// Leads a settlement of its theme as its landmark (#1783).
    fn leads(&self) -> bool {
        true
    }
    fn prosperity_band(&self) -> ProsperityBand {
        CITY_BAND
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::ModernCity]
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 8.0,
            min_spawn_dist: 32.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        let [frontage, depth] = LOT;
        let mut root = footing(frontage + 1.0, depth + 2.2, [0.0, 0.0], 8.0);
        attach(&mut root, raised(RULES, LOT, 5));
        let door = -depth / 2.0;
        let lamp = Lamp::Bulb { over: 2.6 };
        for (x, lamp) in [(-1.95, Some(lamp)), (1.95, Some(lamp))] {
            for part in wall_globe(0.19, [x, 2.55, door - 0.42], 0.42, lamp) {
                attach(&mut root, part);
            }
        }
        for part in flag([0.0, TOP, 0.0], 4.4) {
            attach(&mut root, part);
        }
        root.audio = fx::ac_hum();
        root
    }
}
