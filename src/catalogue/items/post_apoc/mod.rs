//! Post-Apocalypse catalogue structures (#972): the colour comes back.
//!
//! Not the end but the years after it. The people here patch, paint and
//! plant: every part of every piece was something else before, and says so.
//! Road signs are shingles, car doors shutters, washing-machine drums hearths
//! and lamps, bathtubs and tyres beds for tomatoes; an airliner's tail, a
//! coaster, a bus stand where they stopped and are lived in. On rust orange
//! and bone concrete lie faded turquoise, sun yellow, coral and denim, and
//! over all of it something green climbs.
//!
//! What it must not be taken for: `pirate` is wood, rope and gilding, and
//! here a ship is riveted steel; `industrial_park` works and smokes, here the
//! works are over and the pipes are planted; `suburban` leaves toys on a
//! mown lawn. Signs say what they say with an arrow or a picture, never with
//! a word.
//!
//! Two prosperity registers share it: the settled camp ([`POSTAPOC_BAND`])
//! and those who have only just stopped walking ([`POSTAPOC_POOR`]: a van
//! with a roof beside it, a barricade that became a flower bed, a cold
//! hearth with sprouts in it).
//!
//! What the pieces are made of has modules of its own: [`coats`] is the
//! palette, [`stencils`] cuts signs, suns and hands, [`salvage`] has what was
//! found and what became of it, [`bodies`] the cars, [`garden`] what grows,
//! [`yard`] the ground they stand on, and [`fx`] burns and blows. The theme's
//! dust haze lives in [`crate::seeded_defaults::room::accent`].

pub mod beached_hulk;
pub mod burning_wreck;
pub mod fortified_ruin;
pub mod fuel_barrels;
pub mod fuel_depot;
pub mod gateway;
pub mod monument;
pub mod radio_mast;
pub mod salvage_shack;
pub mod scrap_wall;
pub mod signal_fire;
pub mod street_block;
pub mod street_detached;
pub mod street_hall;
pub mod street_house;
pub mod street_low;
mod street_patched;
pub mod tire_wall;
pub mod wrecked_car;
// Poor (drifter) variants - the prosperity-Poor end of the theme.
pub mod ash_pit;
pub mod rubble_barricade;
pub mod survivor_lean_to;

mod bodies;
pub(in crate::catalogue::items) mod coats;
pub mod fx;
mod garden;
mod salvage;
mod stencils;
mod yard;

use crate::seeded_defaults::{ProsperityBand, ProsperityTier};

/// The settled camp: a place with a mast, a depot and lights along the eaves
/// is Modest to Rich. The poor end of the theme is tagged [`POSTAPOC_POOR`].
pub(super) const POSTAPOC_BAND: ProsperityBand =
    ProsperityBand::range(ProsperityTier::Modest, ProsperityTier::Rich);

/// Those who have only just stopped walking, never picked for a modest or a
/// rich room.
pub(super) const POSTAPOC_POOR: ProsperityBand = ProsperityBand::only(ProsperityTier::Poor);

#[cfg(test)]
mod tests;
