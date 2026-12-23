//! The brownstone row (#972): four houses of 5.3 m that share their party
//! walls and nothing else.
//!
//! Each stands on a basement with its parlour floor up six steps, a clipped
//! hedge behind a low rail before it. The first is brownstone and the third
//! buff brick, flat behind a parapet, with a water tank on one and a stepped
//! gable and a garden on the other; the second and fourth, terracotta and
//! rose, have canted bays to the street and a mansard with barrel dormers.
//! Every door stands under a hood with its gilded fan, between two globes on
//! the newels, and somebody's cat keeps the third stoop.
//!
//! The houses are one grammar (`rowhouse_terrace.cga`) over the street's
//! shared rules; the globes, which light the pavement, and the cat are parts
//! of their own.

use crate::catalogue::items::fx::light::Lamp;
use crate::catalogue::items::util::{attach, footing};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::CITY_BAND;
use super::coats::Coat;
use super::masonry::raised;
use super::ornament::{cat, globe};
use super::street_metropolis::metropolis_rules;

/// The lot: the four houses, their stoops and their yards.
const LOT: [f32; 2] = [22.0, 11.0];
/// The middle of each stoop, along the row.
const DOORS: [f32; 4] = [6.85, 1.55, -3.75, -9.05];
/// A stoop's newels stand this far to either side of it, and here.
const NEWEL: [f32; 3] = [0.96, 1.48, -5.2];

const RULES: &str = metropolis_rules!("street_metropolis_bays.cga", "rowhouse_terrace.cga");

pub struct RowhouseTerrace;

impl CatalogueEntry for RowhouseTerrace {
    fn slug(&self) -> &'static str {
        "rowhouse_terrace"
    }
    fn name(&self) -> &'static str {
        "Rowhouse Terrace"
    }
    fn description(&self) -> &'static str {
        "Four brownstones up their stoops: canted bays, mansards, gilded fans over doors, globes on newels."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    /// Residential street frontage for the established downtown - the
    /// destitute end of the theme is the separate [`super::tenement`].
    fn prosperity_band(&self) -> ProsperityBand {
        CITY_BAND
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::ModernCity]
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 10.0,
            min_spawn_dist: 34.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        let [frontage, depth] = LOT;
        let mut root = footing(frontage + 1.0, depth + 1.0, [0.0, 0.0], 10.0);
        attach(&mut root, raised(RULES, LOT, 7));
        let [aside, up, z] = NEWEL;
        for x in DOORS {
            let lamp = Lamp::Bulb { over: up };
            for (side, lamp) in [(-aside, Some(lamp)), (aside, None)] {
                for part in globe(0.15, [x + side, up, z], lamp) {
                    attach(&mut root, part);
                }
            }
        }
        for part in cat([DOORS[2] + 0.35, 0.67, -4.45], 0.5, Coat::Black) {
            attach(&mut root, part);
        }
        root
    }
}
