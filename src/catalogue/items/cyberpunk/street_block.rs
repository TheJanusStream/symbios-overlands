//! The night market's street block (#1598, redrawn #972): a slab of homes for
//! a long footprint, and one of two kinds by its fit.
//!
//! - **Streets in the air**: an open gallery to every storey, its parapet in
//!   fields of red, yellow and petrol, with washing, green or lanterns along
//!   it and a red door to every flat.
//! - **The frame**: every second field holds a hung capsule, and half way up
//!   runs a garden from end to end.
//!
//! A red shaft with the stairs climbs one end of the front, lit through a slot
//! as high as the house; on the middle hangs a bowl of noodles or a carp in
//! neon tube, five storeys high. Below are shops under awnings, or homes; on
//! the roof tanks, a hut, a garden and a tea house.
//!
//! What it shares with the market's other four is in
//! [`street_market`](super::street_market), and the conventions every theme's
//! street buildings keep in [`crate::catalogue::items::street`].

use crate::catalogue::items::street::{StreetKind, StreetSpec};
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::street_market::{ROUND, SOLID, market_rules, materials};

/// The block (see the module docs); its rules are `street_block.cga`.
pub const SPEC: StreetSpec = StreetSpec {
    slug: "cyberpunk_street_block",
    name: "Neon Megablock",
    description: "A slab of a hundred homes with streets in the air: open galleries, hung rooms, a picture in neon six storeys high.",
    themes: &[ThemeArchetype::Cyberpunk],
    kind: StreetKind::Block,
    band: ProsperityBand::ANY,
    // A shop arcade, then low flats.
    storey_m: (4.2, 3.0),
    rules: market_rules!(
        "street_signs.cga",
        "street_market_roof.cga",
        "street_block.cga"
    ),
    seed: 0x005E_EDA1_7BA3_0002,
    materials,
    round_meshes: &ROUND,
    solid_meshes: &SOLID,
};
