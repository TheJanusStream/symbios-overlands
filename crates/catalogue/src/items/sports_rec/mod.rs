//! Sports / Recreation-theme catalogue structures (#972): a town dressed
//! for the games of one light summer.
//!
//! The idea every piece carries: **white, and four ribbons over it**. Tent
//! roofs hang from white masts ([`cloth`]); under them run sky, leaf, yellow
//! and orange in long low waves ([`bands`]), from the stadium's wall over
//! every fence and front to the houses of the street; seats lie in the same
//! coats like confetti; and what a place is for is said by one figure of
//! round strokes ([`figures`]), never by a word.
//!
//! Two prosperity registers share it. The established ([`SPORTS_BAND`]) have
//! the stadium, the gym, the clubhouse, the boathouse, the stands and what
//! goes with them, and the [`club_room`] one walks into. The destitute ([`SPORTS_POOR`]) have painted the same
//! ribbons themselves, on asphalt, a net and old tyres: a court with a mural
//! for a floor, a backstop with the Wave woven into its mesh.
//!
//! What the pieces are finished in is one list ([`coats`]); what they are put
//! together from - seats, banners, bunting, nets, lamps - is in [`kit`].
//! The pelican on its bicycle is older than all this and keeps its own
//! enamel, steel and paint, which stand below. The theme's bright field-day
//! accent lives in `overlands_worlds::room::accent`.

pub mod bleachers;
pub mod club_room;
pub mod clubhouse;
pub mod floodlight_mast;
pub mod gateway;
pub mod goalpost;
pub mod gym;
pub mod monument;
pub mod pelican_bicycle;
pub mod players_bench;
pub mod rowing_boathouse;
pub mod scoreboard;
pub mod stadium;
pub mod street_block;
pub mod street_detached;
mod street_games;
pub mod street_hall;
pub mod street_house;
pub mod street_low;
pub mod ticket_booth;
// Poor (rec-ground) variants - the prosperity-Poor end of the theme.
pub mod backstop;
pub mod rec_court;
pub mod tire_stack;

pub mod fx;

mod bands;
mod cloth;
pub(in crate::items) mod coats;
pub(in crate::items) mod figures;
mod kit;
#[cfg(test)]
mod tests;

use bevy_symbios_texture::metal::MetalStyle;

use super::util::{tile, tiles_per_metre};
use crate::pds::{
    Fp, Fp3, Fp64, SovereignEnamelConfig, SovereignMaterialSettings, SovereignMetalConfig,
    SovereignTextureConfig, SovereignWindowConfig,
};
use crate::seeded::{ProsperityBand, ProsperityTier};

/// Shared prosperity band for the established stadium - a working ground
/// reads as a Modest-to-Rich complex. The poor end of the theme is the
/// separate rec-ground kit ([`rec_court`], …), tagged `Poor`, so a destitute
/// sports room grows the cracked municipal court instead.
pub(super) const SPORTS_BAND: ProsperityBand =
    ProsperityBand::range(ProsperityTier::Modest, ProsperityTier::Rich);

/// Prosperity band for the rec-ground kit - the destitute end of the theme,
/// never picked for a modest or affluent sports room.
pub(super) const SPORTS_POOR: ProsperityBand = ProsperityBand::only(ProsperityTier::Poor);

/// Brushed structural steel.
pub(super) fn steel(color: [f32; 3]) -> SovereignMaterialSettings {
    SovereignMaterialSettings {
        base_color: Fp3(color),
        roughness: Fp(0.4),
        metallic: Fp(0.85),
        uv_scale: tiles_per_metre(tile::METAL),
        texture: SovereignTextureConfig::Metal(SovereignMetalConfig {
            style: MetalStyle::Brushed,
            color_metal: Fp3(color),
            color_rust: Fp3([0.34, 0.22, 0.12]),
            roughness: Fp64(0.4),
            metallic: Fp(0.85),
            rust_level: Fp64(0.08),
            ..Default::default()
        }),
        ..Default::default()
    }
}

/// Glossy painted enamel, smooth and coloured.
pub(super) fn enamel(color: [f32; 3]) -> SovereignMaterialSettings {
    SovereignMaterialSettings {
        base_color: Fp3(color),
        roughness: Fp(0.25),
        metallic: Fp(0.4),
        uv_scale: tiles_per_metre(tile::ENAMEL),
        texture: SovereignTextureConfig::Enamel(SovereignEnamelConfig {
            color: Fp3(color),
            gloss_roughness: Fp(0.25),
            metallic: Fp(0.4),
            ..Default::default()
        }),
        ..Default::default()
    }
}

/// Lit glass with a faint inner glow (`glow`): the lens of its lamp.
pub(super) fn glass(tint: [f32; 3], glow: f32) -> SovereignMaterialSettings {
    SovereignMaterialSettings {
        base_color: Fp3(tint),
        emission_color: Fp3(tint),
        emission_strength: Fp(glow),
        roughness: Fp(0.15),
        metallic: Fp(0.4),
        uv_scale: Fp(1.0),
        texture: SovereignTextureConfig::Window(SovereignWindowConfig {
            panes_x: 5,
            panes_y: 2,
            glass_opacity: Fp64(0.4),
            grime_level: Fp64(0.1),
            color_frame: Fp3([0.3, 0.31, 0.34]),
            ..Default::default()
        }),
        ..Default::default()
    }
}

/// Flat matte paint, a plain coloured surface with no texture.
pub(super) fn painted(color: [f32; 3]) -> SovereignMaterialSettings {
    SovereignMaterialSettings {
        base_color: Fp3(color),
        roughness: Fp(0.7),
        metallic: Fp(0.0),
        uv_scale: Fp(1.0),
        texture: SovereignTextureConfig::None,
        ..Default::default()
    }
}

/// The steel of the pelican's bicycle.
pub(super) const STEEL_GREY: [f32; 3] = [0.52, 0.54, 0.57];
