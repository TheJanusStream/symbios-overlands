//! The Industrial Park's catalogue structures, redrawn as one set (#972): a
//! works that was proud of itself, as the precisionist painters of 1930 saw
//! one. Clear volumes - barrels, drums, teeth, a tapered stack - in buff and
//! oxblood glazed brick and white enamel, tall steel windows with green panes,
//! round white stair towers, and pipes painted by what they carry: yellow,
//! blue, red, green. It has no words: a gear, a flame, a hand and a drop
//! stand where another town would write. At night the sodium lamps, the glass
//! bricks and the white-hot metal light it.
//!
//! Two prosperity registers share one identity: the working kit
//! ([`INDUSTRIAL_BAND`]) and what thirty years without work make of it
//! ([`INDUSTRIAL_POOR`]) - rust, broken panes, gold birches in the roof.
//!
//! What the pieces share: their materials (`coats`), what they are plumbed,
//! lit and labelled with (`fittings`), the lorry and the turbine's rotor
//! (`lorry`), what grows over the closed ones (`ruin`), and the rules of the
//! street (`street_works`), from which the two great buildings are raised as
//! well (`works`). The stack smokes, the cooling tower steams and the
//! machinery hums from [`fx`]. [`cladding`], [`concrete`] and [`brick`] are
//! what the family's works gate and plaque are built of.

mod coats;
pub mod container_crane_quay;
pub mod cooling_tower;
pub mod crate_conveyor;
pub mod factory;
mod fittings;
pub mod floodlight;
pub mod gantry_crane;
pub mod gateway;
pub mod loading_dock;
mod lorry;
pub mod monument;
pub mod pallet_stack;
pub mod pipe_run;
pub mod sawtooth_mill;
pub mod shipping_containers;
pub mod street_block;
pub mod street_detached;
pub mod street_hall;
pub mod street_house;
pub mod street_low;
mod street_works;
pub mod tank_farm;
mod works;
// The poor end of the theme.
pub mod derelict_shed;
mod ruin;
pub mod rusted_tank;
pub mod scrap_heap;

pub mod fx;

use super::util::{ageing, tile, tiles_per_metre};

use crate::pds::{
    Fp, Fp3, Fp64, SovereignBrickConfig, SovereignConcreteConfig, SovereignCorrugatedConfig,
    SovereignMaterialSettings, SovereignTextureConfig,
};
use crate::seeded_defaults::{ProsperityBand, ProsperityTier};

/// The band of the working kit; the poor end is the closed works
/// ([`derelict_shed`] and its like), tagged `Poor`.
pub(super) const INDUSTRIAL_BAND: ProsperityBand =
    ProsperityBand::range(ProsperityTier::Modest, ProsperityTier::Rich);

/// The band of what has closed: never picked for a modest or a rich room.
pub(super) const INDUSTRIAL_POOR: ProsperityBand = ProsperityBand::only(ProsperityTier::Poor);

/// Ribbed corrugated cladding.
pub(super) fn cladding(color: [f32; 3]) -> SovereignMaterialSettings {
    SovereignMaterialSettings {
        base_color: Fp3(color),
        roughness: Fp(0.6),
        metallic: Fp(0.7),
        // Broad surface. See `CORRUGATED_BROAD`.
        uv_scale: tiles_per_metre(tile::CORRUGATED_PITCH * tile::CORRUGATED_BROAD * 16.0),
        texture: SovereignTextureConfig::Corrugated(SovereignCorrugatedConfig {
            color_metal: Fp3(color),
            color_rust: Fp3([0.42, 0.24, 0.12]),
            ridges: Fp64(16.0),
            ridge_depth: Fp64(0.9),
            roughness: Fp64(0.55),
            metallic: Fp(0.7),
            rust_level: Fp64(0.12),
            weathering: ageing::corroded(0x11, 0.75),
            ..Default::default()
        }),
        ..Default::default()
    }
}

/// Board-formed concrete.
pub(super) fn concrete(color: [f32; 3]) -> SovereignMaterialSettings {
    SovereignMaterialSettings {
        base_color: Fp3(color),
        roughness: Fp(0.9),
        uv_scale: tiles_per_metre(tile::CONCRETE),
        texture: SovereignTextureConfig::Concrete(SovereignConcreteConfig {
            color_base: Fp3(color),
            formwork_lines: Fp64(5.0),
            formwork_depth: Fp64(0.12),
            pit_density: Fp64(0.12),
            weathering: ageing::stained(0x12, 0.8),
            ..Default::default()
        }),
        ..Default::default()
    }
}

/// Sooty red brick.
pub(super) fn brick(color: [f32; 3]) -> SovereignMaterialSettings {
    SovereignMaterialSettings {
        base_color: Fp3(color),
        roughness: Fp(0.9),
        uv_scale: tiles_per_metre(tile::BRICK),
        texture: SovereignTextureConfig::Brick(SovereignBrickConfig {
            color_brick: Fp3(color),
            color_mortar: Fp3([0.45, 0.43, 0.40]),
            scale: Fp64(5.0),
            cell_variance: Fp64(0.2),
            weathering: ageing::stained(0x14, 0.6),
            ..Default::default()
        }),
        ..Default::default()
    }
}

// ---------------------------------------------------------------------------
// Shared industrial construction helpers
// ---------------------------------------------------------------------------

/// The greys and the brick of the family's works gate and plaque.
pub(super) const STEEL_BLUE: [f32; 3] = [0.42, 0.46, 0.50];
pub(super) const CONCRETE_GREY: [f32; 3] = [0.55, 0.55, 0.56];
pub(super) const BRICK_DARK: [f32; 3] = [0.40, 0.25, 0.21];
pub(super) const WINDOW_LIT: [f32; 3] = [0.85, 0.86, 0.70];

#[cfg(test)]
mod tests;
