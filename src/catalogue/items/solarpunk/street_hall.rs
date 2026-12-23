//! Berlin's hall in the solarpunk theme's dress (#1600, redrawn #972): a
//! maker hall, or, where it trades, a market under glass.
//!
//! - **The maker hall**: bays between ribs of ash that branch into pointed
//!   leaf gables, each gable a window of coloured solar petals, wide green
//!   doors below, boards of larch and bands of broken tiles; on the roof a
//!   sawtooth of solar glass over beds of meadow.
//! - **The market hall**: the same ribs with tall glass between them, a
//!   sunrise of petals over every bay, planted awnings, and glass houses
//!   along the roof.
//!
//! What it shares with the theme's other four is in
//! [`street_petal`](super::street_petal).

use crate::catalogue::items::street::{StreetKind, StreetSpec};
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::street_petal::{materials, petal_rules};

/// The building (see the module docs); its rules are `street_hall.cga`.
pub const SPEC: StreetSpec = StreetSpec {
    slug: "solarpunk_street_hall",
    name: "Solar Maker Hall",
    description: "A maker hall of larch behind branching ribs, every bay a leaf gable of coloured \
                  solar glass - or, where it trades, a market under glass.",
    themes: &[ThemeArchetype::Solarpunk],
    kind: StreetKind::Hall,
    band: ProsperityBand::ANY,
    // A maker hall's clear height below, and a gallery storey over it.
    storey_m: (6.0, 4.0),
    rules: petal_rules!("street_back.cga", "street_roof.cga", "street_hall.cga"),
    seed: 0x005E_EDA1_7BAF_0005,
    materials,
    round_meshes: &["Disc", "Tube"],
    solid_meshes: &["Disc", "Door", "Pane", "Roof", "Trim", "Tube", "Wall"],
};
