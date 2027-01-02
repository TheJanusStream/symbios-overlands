//! Gothic-Horror-theme catalogue structures - a fog-shrouded necropolis of
//! cathedral, crypt and grave.
//!
//! Two prosperity registers share one funereal identity: the established
//! ([`GOTHIC_BAND`]) consecrated kit (a cathedral, a mausoleum, a cemetery, a
//! bell tower, gravestones, a gargoyle, a dead tree, an iron fence, a stone
//! cross and the inn at the sign of the raven, which one can walk into) and the destitute ([`GOTHIC_POOR`]) forsaken kit (a ruined chapel, a
//! pauper's graves plot, a bone pile).
//!
//! An aquatint for a ghost story: everything too tall, too thin and pointed.
//! What the pieces share:
//!
//! - [`coats`]: bone-grey limestone with wet black joints, lead and slate,
//!   black iron, oxblood boards, stained glass that is lit after dusk.
//! - [`tracery`]: nets cut from flat stone - lights, foils, roses.
//! - [`stonework`]: windows, doors, buttresses, needles, gables.
//! - [`ironwork`] and [`haunts`]: fences and lanterns; ravens, owls,
//!   skulls, winged hourglasses, ivy with roses.
//! - [`fx`]: mist, moths, marsh light and the wind.

pub mod bell_tower;
pub mod cathedral;
pub mod cemetery;
pub mod dead_tree;
// Shore leader (#1796).
pub mod drowned_abbey;
pub mod gargoyle;
pub mod gateway;
pub mod gravestone;
pub mod iron_fence;
pub mod mausoleum;
pub mod monument;
pub mod raven_inn;
pub mod stone_cross;
pub mod street_block;
pub mod street_detached;
pub mod street_hall;
pub mod street_house;
pub mod street_low;
pub(super) mod street_parish;
// Poor (forsaken) variants - the prosperity-Poor end of the theme.
pub mod bone_pile;
pub mod pauper_graves;
pub mod ruined_chapel;

pub(super) mod coats;
pub mod fx;
mod grammar;
pub(super) mod haunts;
pub(super) mod ironwork;
pub(super) mod stonework;
#[cfg(test)]
mod tests;
pub(super) mod tracery;

use crate::seeded::{ProsperityBand, ProsperityTier};

/// Shared prosperity band for the consecrated kit - a cathedral and its
/// necropolis read as a Modest-to-Rich holy seat. The poor end of the theme is
/// the separate forsaken kit ([`ruined_chapel`], …), tagged `Poor`, so a
/// destitute gothic room grows the abandoned graveyard instead.
pub(super) const GOTHIC_BAND: ProsperityBand =
    ProsperityBand::range(ProsperityTier::Modest, ProsperityTier::Rich);

/// Prosperity band for the forsaken kit - the destitute end of the theme,
/// never picked for a modest or affluent gothic room.
pub(super) const GOTHIC_POOR: ProsperityBand = ProsperityBand::only(ProsperityTier::Poor);
