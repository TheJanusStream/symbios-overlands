//! Berlin's detached house in the painted town's dress (#1600, redrawn #972): a
//! villa in its garden.
//!
//! - **A porch of two columns** under a blue gable with a gold shield and
//!   palmettes, a cypress in a tub to either side of the front.
//! - **Windows all round** between blue shutters, boxes of flowers on some
//!   sills, a red foot under them, a paved step round the house.
//! - **A hipped roof of tiles** to the lot's edges over a blue frieze with
//!   gold roses, leaf-shaped tiles round its eaves and a gold palmette at
//!   either end of the ridge.
//!
//! What it shares with the town's other four is in
//! [`street_stoa`](super::street_stoa).

use crate::catalogue::items::street::{StreetKind, StreetSpec};
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::street_stoa::{materials, stoa_rules};

/// The detached house (see the module docs); its rules are `street_detached.cga`.
pub const SPEC: StreetSpec = StreetSpec {
    slug: "ancient_street_detached",
    name: "Roman Villa",
    description: "A villa in its garden: a painted porch, blue shutters, flowers, gold palmettes on its roof.",
    themes: &[ThemeArchetype::AncientClassical],
    kind: StreetKind::Detached,
    band: ProsperityBand::ANY,
    // The storeys of a house, no shop under them.
    storey_m: (3.4, 3.0),
    rules: stoa_rules!("street_detached.cga"),
    seed: 0x005E_EDA1_7BA1_0004,
    materials,
    round_meshes: &["Tube", "Disc"],
    solid_meshes: &[
        "Wall", "Door", "Pane", "Roof", "Trim", "Cornice", "Lintel", "Frieze", "Disc", "Tube",
    ],
};
