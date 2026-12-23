//! The street house in the works town's dress (#1598, redrawn #972): the
//! building a Berlin street is made of, and one of three trades by its fit.
//!
//! - **The loft**: tall green panes from pier to pier over panels of tiles
//!   set on their corners, a round white stair tower hung over the door with
//!   glass bricks up its front and a lit lantern on its head, and the works'
//!   painted pipes, which run along the roof and down the wall.
//! - **The workers' house**, plastered in the strong colours Berlin's
//!   estates had in 1928, with round white balconies full of leaves, a stair
//!   behind glass bricks, and red tiles over it.
//! - **The warehouse**, its gable to the street: banded brick, a painted door
//!   to every storey, and a crate on the hoist.
//!
//! All stand on a painted stripe at eye level, with shops under round-nosed
//! canopies or a home's windows, and a gear, a flame or a hand over the door
//! where another town would write. What a flat roof carries hangs on the fit
//! too: a white tank with its ventilators, or teeth of green glass.

use crate::catalogue::items::street::{StreetKind, StreetSpec};
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::street_works::{materials, works_rules};

/// The building (see the module docs); its rules are `street_house.cga`.
pub const SPEC: StreetSpec = StreetSpec {
    slug: "industrial_park_street_house",
    name: "Brick Loft Building",
    description: "A works street house: a glazed-brick loft, a painted workers' house, or a warehouse with its hoist.",
    themes: &[ThemeArchetype::IndustrialPark],
    kind: StreetKind::House,
    band: ProsperityBand::ANY,
    // A loft's tall workrooms: the ground storey, and every storey above.
    storey_m: (4.6, 4.0),
    rules: works_rules!("street_works_roof.cga", "street_house.cga"),
    seed: 0x005E_EDA1_7BA9_0001,
    materials,
    round_meshes: &["Tube", "Disc", "Stack"],
    solid_meshes: &[
        "Wall", "Door", "Pane", "Roof", "Trim", "Rail", "Tube", "Disc", "Stack",
    ],
};
