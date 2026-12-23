//! Berlin's street house in the solarpunk theme's dress (#1598, redrawn
//! #972): four kinds of house of three to seven storeys, no two neighbours
//! alike.
//!
//! - **The lily**: cream or sage plaster, up whose middle two ribs of ash
//!   branch round a stack of leaf-shaped balconies that drip with ferns, to
//!   a crown of seven petals of coloured solar glass.
//! - **The terraces**: a planted balcony along the whole of every storey
//!   between slender ash posts, and a glass house on the roof.
//! - **The scales**: a steep gable of turquoise scales over a larch oriel,
//!   a rose window of petals in it.
//! - **The honey house**: larch boards and round-headed windows, a creeper
//!   up one side, and flowers of solar glass on stalks in its roof meadow.
//! - **All of them** stand on a storey of broken tiles: shops under petal
//!   fanlights where the ground floor trades, a home's windows where it does
//!   not, and a leaf-green door under a fan of glass. The back has planted
//!   balconies, a creeper and a stair turret under a cone of scales.
//!
//! What it shares with the theme's other four is in
//! [`street_petal`](super::street_petal).

use crate::catalogue::items::street::{StreetKind, StreetSpec};
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::street_petal::{materials, petal_rules};

/// The building (see the module docs); its rules are `street_house.cga`.
pub const SPEC: StreetSpec = StreetSpec {
    slug: "solarpunk_street_house",
    name: "Timber Townhouse",
    description: "A plastered or larch town house of the garden quarter: ribs that branch round \
                  planted balconies, and a crown of coloured solar glass.",
    themes: &[ThemeArchetype::Solarpunk],
    kind: StreetKind::House,
    band: ProsperityBand::ANY,
    // A shop's or a hall's ground storey, then timber-framed storeys.
    storey_m: (4.0, 3.3),
    rules: petal_rules!("street_back.cga", "street_roof.cga", "street_house.cga"),
    seed: 0x005E_EDA1_7BAF_0001,
    materials,
    round_meshes: &["Disc", "Tube"],
    solid_meshes: &["Disc", "Door", "Pane", "Roof", "Trim", "Tube", "Wall"],
};
