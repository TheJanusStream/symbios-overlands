//! Berlin's low building in the solarpunk theme's dress (#1598, redrawn
//! #972): where it houses people, a row of cottages under one roof; where it
//! trades, a greenhouse market.
//!
//! - **The cottages**: as many as the lot's frontage holds, each in a wash
//!   of its own - cream, blush, sage - with a leaf-green door under a fan of
//!   coloured glass, a round-headed window over a box of flowers, and a
//!   gable like a leaf; behind the gables a roof of turf in flower, or one of
//!   turquoise scales with petals of solar glass in it.
//! - **The greenhouse market**: tall glass between ribs of ash that branch
//!   under the eaves, each bay under a sunrise of petals, crates of flowers
//!   at its feet, and a glass roof with a garden under it.
//!
//! What it shares with the theme's other four is in
//! [`street_petal`](super::street_petal).

use crate::catalogue::items::street::{StreetKind, StreetSpec};
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::street_petal::{materials, petal_rules};

/// The low building (see the module docs); its rules are `street_low.cga`.
pub const SPEC: StreetSpec = StreetSpec {
    slug: "solarpunk_street_low",
    name: "Green-Roof Cottages",
    description: "A row of coloured cottages with leaf gables under one flowering sod roof - or, \
                  where the street trades, a greenhouse market.",
    themes: &[ThemeArchetype::Solarpunk],
    kind: StreetKind::Low,
    band: ProsperityBand::ANY,
    // A cottage's or the market's storey, and a timber storey over it.
    storey_m: (3.4, 2.9),
    rules: petal_rules!("street_back.cga", "street_roof.cga", "street_low.cga"),
    seed: 0x005E_EDA1_7BAF_0003,
    materials,
    round_meshes: &["Disc", "Tube"],
    solid_meshes: &["Disc", "Door", "Pane", "Roof", "Trim", "Tube", "Wall"],
};
