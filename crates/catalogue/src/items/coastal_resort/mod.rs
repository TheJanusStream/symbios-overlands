//! Coastal-Resort-theme catalogue structures (#972): the season of 1925.
//!
//! A Riviera travel poster one can walk about in. Everything built is stucco
//! in peach, shell pink, pistachio, lemon or cream, iced in white like a
//! wedding cake: balustrades, cornices with tongues under them, scallops over
//! the windows. Slender minarets and onion domes in turquoise scales stand
//! over it, a gilded spike on each, and by night strings of round bulbs. The
//! creatures of the sea are its ornament: sea-horses, starfish, shells.
//!
//! `pirate` is the same water with the wind up: everything there was a ship
//! first, tarred, gilded and patched. Here nothing ever was anything else,
//! and it was painted this spring.
//!
//! [`parasol_bar`] is the one house of it one walks into.
//!
//! Two prosperity registers share it: the season's own guests
//! ([`RESORT_BAND`]) and the fishermen who were there before them
//! ([`RESORT_POOR`]), who build from what drifts ashore and paint it with
//! what the resort had left over.
//!
//! What the pieces are made of has modules of its own: [`coats`] is the
//! palette, [`icing`] pipes the white work, [`domes`] raises minarets and
//! onions, [`figures`] carves sea-horses, gulls and horses, [`beach`] has
//! awnings, bulbs and tubs of flowers, [`drift`] is the poor end's timber,
//! and [`fx`] is the breeze and the surf. The street buildings share
//! `street_season`.

pub mod beach_house;
pub mod beach_umbrella;
pub mod boardwalk_shops;
pub mod buoy;
pub mod carousel;
pub mod clifftop_lighthouse;
pub mod deck_chair;
pub mod dinghy;
pub mod gateway;
pub mod grand_hotel;
pub mod lifeguard_tower;
pub mod monument;
pub mod parasol_bar;
pub mod resort_pier;
pub mod street_block;
pub mod street_detached;
pub mod street_hall;
pub mod street_house;
pub mod street_low;
mod street_season;
// Poor (fishing-hamlet) variants - the prosperity-Poor end of the theme.
pub mod bait_stand;
pub mod crab_traps;
pub mod fishing_shack;

pub mod fx;

// What the pieces are drawn with.
pub(in crate::items) mod beach;
pub(in crate::items) mod coats;
pub(in crate::items) mod domes;
pub(in crate::items) mod drift;
pub(in crate::items) mod figures;
pub(in crate::items) mod icing;

use crate::pds::{Fp, Fp3, SovereignMaterialSettings, SovereignTextureConfig};
use crate::seeded::{ProsperityBand, ProsperityTier};

/// Shared prosperity band for the season's own pieces: palaces and painted
/// piers read as Modest to Rich. The poor end is the fishing hamlet
/// ([`RESORT_POOR`]), so a destitute coastal room grows that instead.
pub(super) const RESORT_BAND: ProsperityBand =
    ProsperityBand::range(ProsperityTier::Modest, ProsperityTier::Rich);

/// Prosperity band for the fishing hamlet, never picked for a modest or
/// affluent resort room.
pub(super) const RESORT_POOR: ProsperityBand = ProsperityBand::only(ProsperityTier::Poor);

// -- lent to other kits ------------------------------------------------------

/// Wet pool water - a glassy turquoise surface with a faint inner glow so the
/// blue reads under the bright sky rather than going matte grey. The civic
/// fountain idiom (low roughness + emission ~0.5).
pub(super) fn water(color: [f32; 3]) -> SovereignMaterialSettings {
    SovereignMaterialSettings {
        base_color: Fp3(color),
        emission_color: Fp3(color),
        emission_strength: Fp(0.5),
        roughness: Fp(0.1),
        metallic: Fp(0.0),
        // No texture, so `uv_scale` is inert - pinned at 1.0 so it does not
        // read as a stale pre-#936 repeat count.
        uv_scale: Fp(1.0),
        texture: SovereignTextureConfig::None,
        ..Default::default()
    }
}

#[cfg(test)]
mod tests;
