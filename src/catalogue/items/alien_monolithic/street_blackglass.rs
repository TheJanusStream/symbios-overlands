//! What the site's five street buildings share (#972): their palette and the
//! rules in `street_blackglass.cga`, read ahead of each building's own.
//!
//! The street keeps the large pieces' idea ([`cuts`](super::cuts)): masses of
//! black glass cut clean apart, with light in the cuts. No wall has a window
//! cut in it - the windows are the cuts - and each kind is cut its own way,
//! so the five are told apart by their outlines: the house in upright slabs,
//! the block in drawers, the low building under a hanging capstone, the
//! detached house in eight, the hall in slices.
//!
//! A look hangs on the fit and on a throw of the seed together, so that two
//! neighbours of one size still differ and one size alone does not repeat.

use std::collections::HashMap;

use crate::catalogue::items::street::lit_from_dusk;
use crate::catalogue::items::util::{glow, window_card};
use crate::pds::{Fp, Fp3, SovereignMaterialSettings};

use super::cuts::{broad, mirror, satin, seam};
use super::relic::plain;
use super::{GLYPH_CYAN, GLYPH_VIOLET};

/// The shared rules with a building's own after them.
macro_rules! blackglass_rules {
    ($own:literal) => {
        concat!(
            include_str!("street_blackglass.cga"),
            "\n",
            include_str!($own)
        )
    };
}
pub(super) use blackglass_rules;

/// The dark metal that holds a pane.
const FRAME: [f32; 3] = [0.018, 0.021, 0.040];

/// A room behind glass, `light` strong. It is a broad surface: pale and
/// weak, for a deep blue pane reads as paint.
fn room(light: f32) -> SovereignMaterialSettings {
    let color = [0.34, 0.60, 1.0];
    SovereignMaterialSettings {
        emission_color: Fp3(color),
        emission_strength: Fp(light),
        ..plain(color.map(|c| c * 0.2), 0.9)
    }
}

/// One tile of the glass's flow over a whole building (m).
const FLOW: f32 = 17.0;

/// A glass of the site's drawn out to the size of a street.
fn street(coat: SovereignMaterialSettings) -> SovereignMaterialSettings {
    SovereignMaterialSettings {
        uv_scale: Fp(1.0 / FLOW),
        ..coat
    }
}

/// The palette of all five.
pub(crate) fn materials() -> HashMap<String, SovereignMaterialSettings> {
    let night = broad([0.030, 0.040, 0.092], [0.078, 0.110, 0.240], 0.16, 0.25);
    let leaf = broad([0.050, 0.060, 0.125], [0.105, 0.135, 0.270], 0.22, 0.3);
    [
        ("Jet", street(mirror())),
        ("Night", street(night)),
        ("Satin", street(satin())),
        ("Leaf", leaf),
        ("Deck", plain([0.060, 0.066, 0.096], 0.9)),
        ("Seam", seam()),
        ("Line", glow(GLYPH_CYAN, 2.0)),
        ("Mark", glow(GLYPH_VIOLET, 2.3)),
        ("Glass", window_card(FRAME, 1, 2, 0.30, 0.05)),
        ("ShopGlass", window_card(FRAME, 2, 1, 0.24, 0.025)),
        ("RoomLit", lit_from_dusk(room(0.55))),
        ("RoomDark", plain([0.035, 0.060, 0.125], 0.12)),
        ("ShopLit", room(0.62)),
    ]
    .into_iter()
    .map(|(slot, material)| (slot.to_string(), material))
    .collect()
}
