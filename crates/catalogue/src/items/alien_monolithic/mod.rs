//! Alien-Monolithic-theme catalogue structures - a precise, geometric site of
//! black obsidian monoliths and levitating, glyph-lit machinery.
//!
//! Two prosperity registers share one inscrutable identity: the established
//! ([`MONOLITH_BAND`]) active site (a black monolith, a levitating platform, a
//! light pylon, a glyph arch, an obelisk ring, a floating cube, a glyph stone, an
//! energy node, a monolith shard, a light disc and a chamber one walks into) and the
//! destitute ([`MONOLITH_POOR`]) dormant kit (a broken monolith, a dead pylon, glyph rubble).
//!
//! One idea runs through the set (#972): someone cut perfect solids out of
//! black glass, and what was cut out still hangs beside the hole it left, in
//! exact register, with light in the gap. The poor pieces are the same things
//! after the fall. The six props share one glass, one written sign and their
//! claws and cut blocks, in [`relic`]; the larger pieces are cut from the
//! same glass with [`cuts`], and the five street buildings share their rules
//! and their palette in [`street_blackglass`].
//!
//! Monoliths hum and motes rise over the [`fx`] bed. The theme's blue-glow
//! accent lives in `overlands_worlds::room::accent`.

pub mod black_monolith;
pub mod energy_node;
pub mod floating_cube;
pub mod gateway;
pub mod glyph_arch;
pub mod glyph_stone;
pub mod levitating_platform;
pub mod light_disc;
pub mod light_pylon;
pub mod monolith_shard;
pub mod monument;
pub mod obelisk_ring;
pub mod still_chamber;
mod street_blackglass;
pub mod street_block;
pub mod street_detached;
pub mod street_hall;
pub mod street_house;
pub mod street_low;
// Poor (dormant) variants - the prosperity-Poor end of the theme.
pub mod broken_monolith;
pub mod dead_pylon;
pub mod glyph_rubble;

mod cuts;
pub mod fx;
mod relic;

use crate::seeded::{ProsperityBand, ProsperityTier};

/// Shared prosperity band for the active site - humming, glyph-lit monoliths
/// read as a Modest-to-Rich working array. The poor end of the theme is the
/// separate dormant kit ([`broken_monolith`], …), tagged `Poor`, so a
/// destitute alien room grows the dead, lightless site instead.
pub(super) const MONOLITH_BAND: ProsperityBand =
    ProsperityBand::range(ProsperityTier::Modest, ProsperityTier::Rich);

/// Prosperity band for the dormant kit - the destitute end of the theme, never
/// picked for a modest or affluent alien room.
pub(super) const MONOLITH_POOR: ProsperityBand = ProsperityBand::only(ProsperityTier::Poor);

// Emissive glyph / energy colours. Deeply saturated on purpose: `glow` sets
// both base_color and emission_color to these, and a too-pale colour
// over-brightens and washes to a near-white blank under bloom (the fantasy /
// steampunk over-bright-clips lesson - the original pale cyan/blue/violet all
// washed). Deep base hues with one channel near zero hold their colour driven
// emissive: cyan keeps red low, electric-blue keeps green low, violet keeps
// green near zero.
pub(super) const GLYPH_CYAN: [f32; 3] = [0.10, 0.82, 1.0];
pub(super) const ENERGY_BLUE: [f32; 3] = [0.18, 0.32, 1.0];
pub(super) const GLYPH_VIOLET: [f32; 3] = [0.46, 0.12, 1.0];

#[cfg(test)]
mod tests;
