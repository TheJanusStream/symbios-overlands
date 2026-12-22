//! High-Fantasy-theme catalogue structures (redrawn #972): the storybook
//! quarter, an illustrated fairy tale of about 1900, as much grown as built.
//!
//! Two prosperity registers share one enchanted identity: the established
//! ([`FANTASY_BAND`]) quarter (a wizard's tower, an enchanted library, a fae
//! ring, a crystal shrine, a runestone, glowing mushrooms, a spell circle, a
//! mana font and a crystal cluster) and the poor ([`FANTASY_POOR`]) hedge
//! witch's holding (her hut, a standing stone, a toadstool ring).
//!
//! What makes it one place:
//!
//! - **Moon-pale stone and old timber** under tall witch's hats of small
//!   violet and indigo slates that lean and bend over at the tip
//!   (`building`), round moon windows and pointed glass in many colours.
//! - **Roots and blossoming boughs** that carry the walls (`growth`).
//! - **Gilded stars, moons and tendrils** on what matters (`ornament`).
//! - **Magic in two colours only**, mana teal and amethyst ([`fx`]); every
//!   other light is a candle's.
//!
//! Every colour and surface is a `Coat` (`coats`). The theme's magic-mote
//! accent lives in [`crate::seeded_defaults::room::accent`].

pub mod crystal_cluster;
pub mod crystal_shrine;
pub mod enchanted_library;
// Shore leader (#1796).
pub mod fae_lake_palace;
pub mod fae_ring;
pub mod gateway;
pub mod glow_mushroom;
pub mod mana_font;
pub mod monument;
pub mod runestone;
pub mod spell_circle;
pub mod street_block;
pub mod street_detached;
pub mod street_hall;
pub mod street_house;
pub mod street_low;
mod street_storybook;
pub mod wizard_tower;
// Poor (hedge-magic) variants - the prosperity-Poor end of the theme.
pub mod hedge_hut;
pub mod standing_stone;
pub mod toadstool_ring;

mod building;
mod coats;
pub mod fx;
mod growth;
mod ornament;

use crate::catalogue::items::util::{cuboid_tapered, id_quat, prim, quat_z};
use crate::pds::{Generator, SovereignMaterialSettings};
use crate::seeded_defaults::{ProsperityBand, ProsperityTier};

/// Shared prosperity band for the high-magic kit - wizard towers and crystal
/// shrines read as a Modest-to-Rich arcane seat. The poor end of the theme is
/// the separate hedge-magic kit ([`hedge_hut`], …), tagged `Poor`, so a
/// destitute fantasy room grows the hedge-witch's holding instead.
pub(super) const FANTASY_BAND: ProsperityBand =
    ProsperityBand::range(ProsperityTier::Modest, ProsperityTier::Rich);

/// Prosperity band for the hedge-magic kit - the destitute end of the theme,
/// never picked for a modest or affluent fantasy room.
pub(super) const FANTASY_POOR: ProsperityBand = ProsperityBand::only(ProsperityTier::Poor);

/// A cluster of glowing rune strokes standing proud of a stone face - a
/// central stave crossed by a couple of angled branches, the Elder-Futhark
/// look. Thin, saturated strokes on dark stone *read*, where a single flat
/// glowing panel over-brightens and washes to a pale blank. `center` is the
/// face-centre world position (its Z already nudged proud of the wall), `h`
/// the rune height. Returns the strokes for an `assemble` list. The Fantasy set
/// has runes of its own (`ornament::rune`); the Alien Monolithic theme carves these.
pub(super) fn rune_marks(
    center: [f32; 3],
    h: f32,
    mat: SovereignMaterialSettings,
) -> Vec<Generator> {
    let [cx, cy, cz] = center;
    let t = h * 0.13; // stroke thickness
    let mut v = vec![
        // Central stave.
        prim(
            cuboid_tapered([t, h, t * 0.7], 0.0, mat.clone()),
            [cx, cy, cz],
            id_quat(),
        ),
    ];
    // Two angled branches off the stave (the ᚠ / ᚱ look).
    for (dy, s) in [(h * 0.26, 1.0_f32), (-h * 0.06, 1.0_f32)] {
        v.push(prim(
            cuboid_tapered([h * 0.42, t, t * 0.7], 0.0, mat.clone()),
            [cx + h * 0.2 * s, cy + dy, cz],
            quat_z(-0.55 * s),
        ));
    }
    v
}

#[cfg(test)]
mod tests;
