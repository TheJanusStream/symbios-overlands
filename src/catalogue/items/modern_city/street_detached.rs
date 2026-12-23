//! The detached house in the great city's dress (#1598, redrawn #972), one of
//! two by its fit:
//!
//! - **The villa**: brick under a hipped roof of red tile, zinc or copper, a
//!   canted bay to one side of the door, a balcony on the porch over it, a
//!   barrel dormer and one tall chimney.
//! - **The streamlined house**: white, with a round stair whose slot of glass
//!   is lit from the ground to its bronze lid, three dark lines round the
//!   parapet, and a garden with a parasol on the roof.
//!
//! It is seen from all sides, so its flanks have windows too, and the garden
//! side a balcony.
//!
//! What it shares with the city's other four is in
//! [`street_metropolis`](super::street_metropolis).

use crate::catalogue::items::street::{StreetKind, StreetSpec};
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::street_metropolis::{materials, metropolis_rules};

/// The house (see the module docs); its rules are `street_detached.cga`.
pub const SPEC: StreetSpec = StreetSpec {
    slug: "city_street_detached",
    name: "City Detached House",
    description: "A brick villa with a bay and a porch, or a white streamlined house with a round stair.",
    themes: &[ThemeArchetype::ModernCity],
    kind: StreetKind::Detached,
    band: ProsperityBand::ANY,
    // A family house's rooms: a little taller below, where it is entered.
    storey_m: (3.0, 2.8),
    rules: metropolis_rules!("street_metropolis_bays.cga", "street_detached.cga"),
    seed: 0x005E_EDA1_7BA0_0004,
    materials,
    round_meshes: &["Tube", "Disc"],
    solid_meshes: &[
        "Wall", "Door", "Pane", "Roof", "Trim", "Rail", "Tube", "Disc",
    ],
};
