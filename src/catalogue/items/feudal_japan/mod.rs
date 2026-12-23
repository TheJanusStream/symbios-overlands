//! Feudal-Japan-theme catalogue structures - a woodblock print in four
//! seasons (#972): flat clear shapes, deep indigo tiles, vermilion lacquer,
//! white plaster, cypress gone silver, gold only at the points.
//!
//! Two prosperity registers share one identity: the established
//! ([`FEUDAL_BAND`]) temple and town (pagoda, dojo, lakeside shrine, machiya
//! row, tea house, torii gate, stone lantern, koi pond, bamboo fence,
//! bonsai) and the destitute ([`FEUDAL_POOR`]) farmstead ([`minka`],
//! [`rice_shed`], [`straw_bales`]).
//!
//! - **The roofs are the signature** ([`roofs`]): slopes that hang in a
//!   curve, eaves that lift towards every corner, round tile ends in a row,
//!   ridges that end in a flourish.
//! - **Under them the joiner's work** ([`joinery`]): brackets in tiers,
//!   screens of paper that glow from dusk, dyed cloths with round crests that
//!   are nobody's, straw ropes, blinds.
//! - **Plants belong to the architecture** ([`garden`]): cherry in bloom, red
//!   maple, pines trimmed into clouds, wisteria, moss; and among them the
//!   lanterns of stone and of paper, which are the set's light.
//! - **One palette** ([`coats`]) for the pieces, the gate, the monument and
//!   the street buildings of [`street_edo`].
//!
//! Petals fall, incense and hearth smoke rise, the temple bell and the
//! garden's water sound from [`fx`]. The theme's blossom accent (a warm rose
//! haze with drifting petals) lives in
//! [`crate::seeded_defaults::room::accent`].

pub mod bamboo_fence;
pub mod bonsai;
pub mod dojo;
pub mod gateway;
pub mod koi_pond;
pub mod lakeside_shrine;
pub mod machiya_row;
pub mod monument;
pub mod pagoda;
pub mod stone_lantern;
pub mod street_block;
pub mod street_detached;
pub mod street_hall;
pub mod street_house;
pub mod street_low;
pub mod tea_house;
pub mod torii_gate;
// Poor (farmstead) variants - the prosperity-Poor end of the theme.
pub mod minka;
pub mod rice_shed;
pub mod straw_bales;

pub(in crate::catalogue::items) mod coats;
pub mod fx;
pub(in crate::catalogue::items) mod garden;
pub(in crate::catalogue::items) mod joinery;
pub(in crate::catalogue::items) mod roofs;
mod street_edo;
#[cfg(test)]
mod tests;

use crate::seeded_defaults::{ProsperityBand, ProsperityTier};

/// Shared prosperity band for the established kit - lacquered halls, shops
/// and stone gardens read as a Modest-to-Rich settlement. The poor end is
/// the separate farmstead kit ([`minka`], …), tagged `Poor`.
pub(super) const FEUDAL_BAND: ProsperityBand =
    ProsperityBand::range(ProsperityTier::Modest, ProsperityTier::Rich);

/// Prosperity band for the farmstead kit - the destitute end of the theme,
/// never picked for a modest or affluent room.
pub(super) const FEUDAL_POOR: ProsperityBand = ProsperityBand::only(ProsperityTier::Poor);
