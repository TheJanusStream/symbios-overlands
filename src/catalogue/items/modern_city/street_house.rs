//! The street house in the great city's dress (#1598, redrawn #972): the
//! building a Berlin street is made of, and one of three ages by its fit.
//!
//! - **The apartment house of 1931**: buff brick or limestone, piers that run
//!   on past the roof, fluted bronze between the windows, and a stepped
//!   parapet with a gilded sunburst.
//! - **The terraced house**: canted bays from the course to a copper cap,
//!   hooded sashes, a bronze cornice on consoles, and a mansard in zinc,
//!   copper or red tile with barrel dormers and its chimneys.
//! - **The cast-iron loft**: glass from pier to pier, a band over every
//!   storey, and a fire escape down the front.
//!
//! All stand on a limestone storey with shops under striped awnings or a
//! home's windows, a door under a fan between two globes. What a flat roof
//! carries hangs on the fit too: a cedar water tank, or a garden and a skylight.
//!
//! The reference street building: the conventions every theme's street
//! buildings keep are in [`crate::catalogue::items::street`], and this, with
//! its rules in `street_house.cga`, is how they read in a grammar. What it
//! shares with the city's other four is in
//! [`street_metropolis`](super::street_metropolis).

use crate::catalogue::items::street::{StreetKind, StreetSpec};
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::street_metropolis::{materials, metropolis_rules};

/// The house (see the module docs); its rules are `street_house.cga`.
pub const SPEC: StreetSpec = StreetSpec {
    slug: "city_street_house",
    name: "City Street House",
    description: "A city house of three ages: bronze and a sunburst, bays under a mansard, or a cast-iron loft.",
    themes: &[ThemeArchetype::ModernCity],
    kind: StreetKind::House,
    band: ProsperityBand::ANY,
    // Tall rooms: the ground storey under its stone course, then the others.
    storey_m: (4.4, 3.6),
    rules: metropolis_rules!("street_metropolis_bays.cga", "street_house.cga"),
    seed: 0x005E_EDA1_7BA0_0001,
    materials,
    round_meshes: &["Tube", "Disc"],
    solid_meshes: &[
        "Wall", "Door", "Pane", "Roof", "Trim", "Rail", "Tube", "Disc",
    ],
};
