//! Sawtooth mill - an Industrial-Park secondary building that may lead a
//! settlement: the spinning mill. Four white teeth in a row over a front of
//! oxblood brick and green glass, a picture in each tooth's end, its glass to
//! the north; beside them the engine house of white glazed brick, a drum of
//! glass bricks before it that glows like a lamp from dusk, a white tank and
//! the banded chimney on its roof. Three painted mains run from the engines
//! along the front, and the yarn waits under them, dyed.
//!
//! The building is one Shape from the street's shared rules and its own
//! (`sawtooth_mill.cga`), as [`super::works`] raises it.

use std::f32::consts::PI;

use crate::catalogue::items::util::{bind, firm, footing, nest, quat_y, slab};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::coats::Coat;
use super::fittings::{Picture, barrel, bars, bracket, case, chimney, hazard, plate};
use super::fx;
use super::street_works::works_rules;
use super::works::{Works, raised};

/// Its lot, and how high its yard stands over the ground.
const LOT: [f32; 2] = [20.6, 14.0];
const YARD: f32 = 0.2;
/// Where the chimney stands on the engine house's roof, and its lip.
const STACK: [f32; 2] = [7.55, 4.6];
const STACK_FOOT: f32 = YARD + 9.45;
const STACK_TOP: f32 = 18.6;

pub(super) const MILL: Works = Works {
    rules: works_rules!("street_works_roof.cga", "sawtooth_mill.cga"),
    lot: LOT,
    // These figures paint its stripes blue.
    fit: [1, 20, 13],
    storey_m: [6.5, 4.0],
};

pub struct SawtoothMill;

impl CatalogueEntry for SawtoothMill {
    fn slug(&self) -> &'static str {
        "sawtooth_mill"
    }
    fn name(&self) -> &'static str {
        "Sawtooth Mill"
    }
    fn description(&self) -> &'static str {
        "A brick mill under four white teeth of green glass, a glowing glass drum and a smoking chimney beside."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    /// Leads a settlement of its theme as its landmark (#1783).
    fn leads(&self) -> bool {
        true
    }
    fn prosperity_band(&self) -> ProsperityBand {
        super::INDUSTRIAL_BAND
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::IndustrialPark]
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 10.5,
            min_spawn_dist: 36.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        let [w, d] = LOT;
        let yard = firm(slab(
            [w + 0.7, YARD, d + 0.9],
            [0.0, YARD / 2.0, 0.0],
            Coat::Setts,
        ));
        let mut parts = vec![
            footing(w + 0.6, d + 0.8, [0.0, 0.0], 10.5),
            raised(&MILL, [0.0, YARD, 0.0]),
            fx::stack_smoke([STACK[0], STACK_TOP, STACK[1]], 0x5A57_0074),
        ];
        let [x, z] = STACK;
        let high = STACK_TOP - STACK_FOOT;
        parts.extend(chimney([x, STACK_FOOT, z], 1.05, high, Coat::Oxblood));
        parts.extend(plate(
            Picture::Gear,
            0.9,
            [-1.27, YARD + 4.6, 6.92],
            quat_y(PI),
        ));

        // Before the shed: the yarn in its colours, on deals, and what else
        // stands under a mill's windows.
        let front = -5.1;
        for (x, coat) in [(1.7, Coat::Red), (-1.7, Coat::Yellow), (-5.1, Coat::Blue)] {
            parts.push(slab(
                [1.9, 0.12, 1.15],
                [x, YARD + 0.06, front - 0.75],
                Coat::Deal(0.2),
            ));
            parts.extend(bars([x, YARD + 0.12, front - 0.75], 1.7, 0.17, 3, coat));
        }
        for x in [0.0, -3.4] {
            parts.extend(bracket([x, YARD + 3.95, front - 0.18], 0.0, 0.95, None));
        }
        parts.extend(case([1.0, 0.8, 0.8], [-6.75, YARD, front - 0.72], 0.12));
        parts.extend(case(
            [0.7, 0.55, 0.6],
            [-6.68, YARD + 0.81, front - 0.70],
            -0.2,
        ));
        parts.push(firm(barrel([-9.88, YARD, front - 0.75], Coat::Green)));
        parts.push(slab(
            [13.6, 0.02, 0.14],
            [-3.4, YARD + 0.008, -7.1],
            Coat::White,
        ));
        parts.push(hazard([2.6, 0.18], [-8.5, YARD - 0.09, -7.47], 0.0));
        let mut mill = nest(yard, bind(parts));
        mill.audio = fx::machine_hum();
        mill
    }
}
