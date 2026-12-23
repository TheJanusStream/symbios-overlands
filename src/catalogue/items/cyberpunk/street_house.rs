//! The night market's street house (#1598, redrawn #972): the building a
//! Berlin street is made of, and one of three kinds by its fit.
//!
//! - **The tenement**: a balcony to every flat, each with somebody's things
//!   on it - washing, a bed of green, a lantern, a cooler.
//! - **The frame**: every second field of a rose or petrol wall holds a
//!   capsule, a lit porthole of a room hung out over the street.
//! - **The shophouse**: verandas from end to end on red posts, lanterns under
//!   one, green along the next.
//!
//! All stand on shops under striped awnings or a home's windows, a red door
//! between two lanterns; a blade sign with two pictures in neon tube stands
//! out over the pavement, and pipes climb the other end. On the roof, by the
//! fit: a tea house, a water tank and a hut, a garden, or a picture in the
//! sky.
//!
//! What it shares with the market's other four is in
//! [`street_market`](super::street_market), and the conventions every theme's
//! street buildings keep in [`crate::catalogue::items::street`].

use crate::catalogue::items::street::{StreetKind, StreetSpec};
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::street_market::{ROUND, SOLID, market_rules, materials};

/// The house (see the module docs); its rules are `street_house.cga`.
pub const SPEC: StreetSpec = StreetSpec {
    slug: "cyberpunk_street_house",
    name: "Neon Tenement",
    description: "A tenement that kept growing: balconies, hung capsules or verandas, shops below, a garden or a tea house on top.",
    themes: &[ThemeArchetype::Cyberpunk],
    kind: StreetKind::House,
    band: ProsperityBand::ANY,
    // A shop's tall ground storey, then cramped flats.
    storey_m: (4.6, 3.2),
    rules: market_rules!(
        "street_signs.cga",
        "street_market_roof.cga",
        "street_house.cga"
    ),
    seed: 0x005E_EDA1_7BA3_0001,
    materials,
    round_meshes: &ROUND,
    solid_meshes: &SOLID,
};
