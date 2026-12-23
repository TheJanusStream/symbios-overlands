//! The tower a city is known by (#972): glass that mirrors the sky from the
//! podium to the crown, held between fins of limestone, its corners cut back
//! and its top drawn in by a step.
//!
//! The crown is steel: six vaults that cross, each a step in and up from the
//! last, a star of triangles in every end that burns from dusk, and a needle
//! over them. Eight steel eagles lean out from the corners. At the pavement
//! the podium is tall windows under a gilt line, the door under a sunburst
//! between two globes, and a planted roof round the shaft's foot.
//!
//! The tower is one grammar (`glass_skyscraper.cga`) over the street's
//! shared rules; the eagles and the lamps are parts of their own.

use std::f32::consts::FRAC_PI_4;

use crate::catalogue::items::fx::light::{Lamp, lit};
use crate::catalogue::items::util::{attach, boss, footing};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::coats::Coat;
use super::masonry::raised;
use super::ornament::{eagle, wall_globe};
use super::street_metropolis::metropolis_rules;
use super::{CITY_BAND, fx};

/// The podium, wall to wall.
const LOT: [f32; 2] = [24.0, 20.0];
/// Where the shaft's first step stands, and the needle's tip.
const STEP: f32 = 30.8;
const TIP: f32 = 56.1;

const RULES: &str = metropolis_rules!("glass_skyscraper.cga");

pub struct GlassSkyscraper;

impl CatalogueEntry for GlassSkyscraper {
    fn slug(&self) -> &'static str {
        "glass_skyscraper"
    }
    fn name(&self) -> &'static str {
        "Glass Skyscraper"
    }
    fn description(&self) -> &'static str {
        "Sky glass between limestone fins, steel eagles at its corners, a crown of arches with lit triangles."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Landmark
    }
    fn prosperity_band(&self) -> ProsperityBand {
        CITY_BAND
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::ModernCity]
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 16.0,
            min_spawn_dist: 65.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        let [frontage, depth] = LOT;
        let mut root = footing(frontage + 1.2, depth + 3.0, [0.0, 0.0], 16.0);
        attach(&mut root, raised(RULES, LOT, 9));
        let mut parts = Vec::new();
        let lamp = Lamp::Bulb { over: 2.9 };
        for x in [-2.15, 2.15] {
            let at = [x, 2.8, -depth / 2.0 - 1.15];
            parts.extend(wall_globe(0.24, at, 0.45, Some(lamp)));
        }
        for side in [-1.0f32, 1.0] {
            for front in [-1.0f32, 1.0] {
                // Out over the corner, half way between its two streets.
                let turn = -side * (FRAC_PI_4 + if front < 0.0 { 0.0 } else { 2.0 * FRAC_PI_4 });
                for [x, z, y] in [[6.95, 5.25, STEP - 0.2], [5.55, 5.75, STEP + 6.0]] {
                    let at = [side * x, y, front * z];
                    parts.extend(eagle(at, turn, 1.3));
                }
            }
        }
        parts.push(lit(
            boss([0.16; 3], [8, 12], [0.0, TIP, 0.0], Coat::Lamp),
            Lamp::Marker,
        ));
        for part in parts {
            attach(&mut root, part);
        }
        root.audio = fx::ac_hum();
        root
    }
}
