//! Berlin's detached house in the storybook quarter's dress (#1600, redrawn
//! #972): a cottage that has a wizard's tower.
//!
//! - **The tower** stands at one corner of the front (`Pick`ed once), from
//!   the ground to over the eaves, a window in every storey, under a bent
//!   witch's hat; the door is beside it.
//! - **Stone below, timbered daub over it**, windows on all four sides with
//!   coloured panes over them under pointed hoods.
//! - **The roof** is steep slate that reaches to the lot's edges, its ridge
//!   gilded and bent over at the end; a crooked chimney stands on it.
//! - **The garden**: a bough in blossom climbs the far corner.
//!
//! What it shares with the quarter's other four is in
//! [`street_storybook`](super::street_storybook).

use crate::catalogue::items::street::{StreetKind, StreetSpec};
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::street_storybook::{materials, storybook_rules};

/// The cottage (see the module docs); its rules are `street_detached.cga`.
pub const SPEC: StreetSpec = StreetSpec {
    slug: "fantasy_street_detached",
    name: "Storybook Cottage",
    description: "A cottage in its garden with a wizard's round tower at one corner under a bent hat, \
                  timbered daub over stone, coloured glass and a crooked chimney.",
    themes: &[ThemeArchetype::Fantasy],
    kind: StreetKind::Detached,
    band: ProsperityBand::ANY,
    // A cottage's stone ground storey, and the timbered storeys over it.
    storey_m: (3.2, 2.9),
    rules: storybook_rules!("street_detached.cga"),
    seed: 0x005E_EDA1_7BB1_0004,
    materials,
    round_meshes: &["Tube", "Disc"],
    solid_meshes: &[
        "Wall", "Door", "Pane", "Roof", "Trim", "Beam", "Light", "Tube", "Disc",
    ],
};
