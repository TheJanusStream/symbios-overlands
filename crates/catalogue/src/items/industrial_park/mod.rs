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
//! One house is open to who comes: the [`works_canteen`].
//!
//! What the pieces share: their materials (`coats`), what they are plumbed,
//! lit and labelled with (`fittings`), the lorry and the turbine's rotor
//! (`lorry`), what grows over the closed ones (`ruin`), and the rules of the
//! street (`street_works`), from which the two great buildings are raised as
//! well (`works`). The stack smokes, the cooling tower steams and the
//! machinery hums from [`fx`].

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
pub mod works_canteen;
// The poor end of the theme.
pub mod derelict_shed;
mod ruin;
pub mod rusted_tank;
pub mod scrap_heap;

pub mod fx;

use crate::seeded::{ProsperityBand, ProsperityTier};

/// The band of the working kit; the poor end is the closed works
/// ([`derelict_shed`] and its like), tagged `Poor`.
pub(super) const INDUSTRIAL_BAND: ProsperityBand =
    ProsperityBand::range(ProsperityTier::Modest, ProsperityTier::Rich);

/// The band of what has closed: never picked for a modest or a rich room.
pub(super) const INDUSTRIAL_POOR: ProsperityBand = ProsperityBand::only(ProsperityTier::Poor);

#[cfg(test)]
mod tests;
