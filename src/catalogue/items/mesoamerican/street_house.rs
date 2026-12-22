//! Berlin's street house in the painted city's dress (#1598, redrawn #972): a
//! tower house that climbs like a temple.
//!
//! - **The rain god keeps the door**: his mask over it, a feathered serpent
//!   coming down the wall to either side with its head on the pavement.
//! - **Every storey is a temple's step**: a sloping foot, windows between
//!   blue jambs, a lime moulding and a carved frieze set with ochre discs.
//! - **One wash to a house**, lime, rose, ochre or sky, rolled once; what is
//!   carved or moulded names its own colour.
//! - **Shops or a home**: market stalls under slanting cloths where it
//!   trades, windows over a red foot where it does not.
//! - **The roof** has a crest of stepped merlons, and behind it a comb with
//!   the sun's face under a fan of feathers, or a pavilion under palm.
//!
//! What it shares with the city's other four is in
//! [`street_painted`](super::street_painted).

use crate::catalogue::items::street::{StreetKind, StreetSpec};
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::street_painted::{materials, painted_rules};

/// The house (see the module docs); its rules are `street_house.cga`.
pub const SPEC: StreetSpec = StreetSpec {
    slug: "mesoamerican_street_house",
    name: "Painted Talud House",
    description: "A painted tower house: the rain god's mask over its door between two \
                  feathered serpents, a sloping foot and a carved frieze to every storey, stepped \
                  merlons, and the sun's face in a comb on its roof.",
    themes: &[ThemeArchetype::Mesoamerican],
    kind: StreetKind::House,
    band: ProsperityBand::ANY,
    // A market storey, then the house's storeys.
    storey_m: (4.0, 3.4),
    rules: painted_rules!("street_house.cga"),
    seed: 0x005E_EDA1_7BA6_0001,
    materials,
    round_meshes: &["Tube", "Disc", "Plume"],
    solid_meshes: &[
        "Wall", "Door", "Pane", "Roof", "Trim", "Talud", "Frieze", "Lintel", "Merlon", "Canopy",
        "Disc", "Tube",
    ],
};
