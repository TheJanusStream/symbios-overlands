//! Mesoamerican-theme catalogue structures - a painted city of lime plaster
//! and feathers in the jungle.
//!
//! Two prosperity registers share one identity: the established
//! ([`MESO_BAND`]) ceremonial city (a step pyramid, a causeway temple, a
//! palace, a ball court, a shrine, a cacao house one walks into, a stela, a
//! skull rack, an idol, a fire bowl and a calendar stone) and the destitute ([`MESO_POOR`]) commoners'
//! kit (an adobe hut, a maize granary, clay pots).
//!
//! The whole kit was redrawn as one set (#972), the five street buildings
//! with it. Every surface comes from [`coats`], every course, stair and roof
//! from [`masonry`], every serpent, mask, sun and feather from [`figures`],
//! and the street's grammars read theirs from [`street_painted`]. Fire,
//! embers, copal smoke, a crackle and a slow ritual drum come from [`fx`].
//! The theme's warm jungle-gold accent lives in
//! `overlands_worlds::room::accent`.

pub mod ball_court;
pub mod cacao_house;
pub mod calendar_stone;
pub mod causeway_temple;
pub mod fire_bowl;
pub mod gateway;
pub mod idol;
pub mod monument;
pub mod palace_range;
pub mod shrine;
pub mod skull_rack;
pub mod stela;
pub mod step_pyramid;
pub mod street_block;
pub mod street_detached;
pub mod street_hall;
pub mod street_house;
pub mod street_low;
// Poor (commoner) variants - the prosperity-Poor end of the theme.
pub mod adobe_hut;
pub mod clay_pots;
pub mod maize_granary;

pub(super) mod coats;
pub(super) mod figures;
pub mod fx;
pub(super) mod masonry;
mod street_painted;

use crate::seeded::{ProsperityBand, ProsperityTier};

/// Shared prosperity band for the established monumental kit - painted
/// pyramids and stone gardens read as a Modest-to-Rich city. The poor end
/// is the separate commoner kit ([`adobe_hut`], …), tagged `Poor`.
pub(super) const MESO_BAND: ProsperityBand =
    ProsperityBand::range(ProsperityTier::Modest, ProsperityTier::Rich);

/// Prosperity band for the commoner kit - the destitute end of the theme,
/// never picked for a modest or affluent room.
pub(super) const MESO_POOR: ProsperityBand = ProsperityBand::only(ProsperityTier::Poor);

#[cfg(test)]
mod tests;
