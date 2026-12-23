//! The hall in the works town's dress (#1600, redrawn #972): the works
//! itself, as a street sees it.
//!
//! - **The turbine hall**: steel piers with tall green panes between them
//!   under a barrel of zinc, brick pylons at the ends, and behind the largest
//!   window the turbine, polished and lit.
//! - **The spinning hall**: teeth of green glass along the street, white
//!   silos at one end and a banded chimney.

use crate::catalogue::items::street::{StreetKind, StreetSpec};
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::street_works::{materials, works_rules};

/// The building (see the module docs); its rules are `street_hall.cga`.
pub const SPEC: StreetSpec = StreetSpec {
    slug: "industrial_park_street_hall",
    name: "Brick Factory Hall",
    description: "A turbine hall with its polished machine behind the glass, or a hall under teeth of green glass.",
    themes: &[ThemeArchetype::IndustrialPark],
    kind: StreetKind::Hall,
    band: ProsperityBand::ANY,
    // The machine floor, then a gallery over it.
    storey_m: (6.5, 4.0),
    rules: works_rules!("street_works_roof.cga", "street_hall.cga"),
    seed: 0x005E_EDA1_7BA9_0005,
    materials,
    round_meshes: &["Tube", "Disc", "Stack"],
    solid_meshes: &[
        "Wall", "Door", "Pane", "Roof", "Trim", "Rail", "Tube", "Disc", "Stack",
    ],
};
