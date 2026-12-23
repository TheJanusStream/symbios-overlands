//! What the games' five street buildings are built from (#972): the shapes
//! and openings their rules share (`street_games.cga`), read ahead of each
//! building's own, and one palette, so that a street of them is one town
//! dressed for one summer.
//!
//! - **The Wave** (`Wave`): four ribbons, sky, leaf, yellow and orange, along
//!   every front, back and end wall. It meets the edge of each lot at one
//!   height, so it runs on from house to house along a street.
//! - **Tents** (`Tent`, `Round`): four stages that narrow the higher they
//!   are, striped once, a pennant at the top; on a wall's crown, or on masts
//!   of their own over a roof garden (`Pavilion`).
//! - **Figures** (`F`): one that runs, one that leaps, one that swims and one
//!   that dances, each one outline of round strokes, large on a wall or
//!   before a sun (`Sign`). They are [`figures`](super::figures)' own.
//! - **Openings**: a window (`Win`), runs of them (`Row`), shops under
//!   striped awnings (`Shops`), and the house door under its round canopy
//!   (`Door`).
//! - **On the roof** a pitch with its two goals (`Pitch`), masts, green.
//! - **At the back** (`street_games_back.cga`) a round stair ringed in the
//!   four colours, and round balconies.
//!
//! **A world draws all copies of a street building from two seeds**
//! (`terrain::derived::streets`), so what tells two neighbours apart is a
//! sum over the fit's frontage, depth and storeys, taken by its remainder;
//! the seed only shifts where the sum begins.

use std::collections::HashMap;

use crate::catalogue::items::street::lit_from_dusk;
use crate::catalogue::items::util::{finish, glow, window_card};
use crate::pds::{Fp, Fp3, Fp64, SovereignMaterialSettings, SovereignTextureConfig};

use super::coats::{Coat, WARM};

/// A building's rules: the shared ones, then its own files in turn.
macro_rules! games_rules {
    ($($own:literal),+) => {
        concat!(include_str!("street_games.cga") $(, "\n", include_str!($own))+)
    };
}
pub(super) use games_rules;

/// A window card this many panes across and up, in white frames.
fn framed(panes: [u32; 2], width: f32, open: f32) -> SovereignMaterialSettings {
    let mut card = window_card([0.92, 0.94, 0.96], panes[0], panes[1], open, width);
    card.base_color = Fp3([1.0; 3]);
    card.metallic = Fp(0.0);
    if let SovereignTextureConfig::Window(window) = &mut card.texture {
        window.corner_radius = Fp64(0.04);
        window.mullion_thickness = Fp64(0.022);
        window.grime_level = Fp64(0.0);
    }
    card
}

/// The games' street palette: every slot the shared rules and the five
/// buildings' own name.
pub(crate) fn materials() -> HashMap<String, SovereignMaterialSettings> {
    let coats = [
        ("White", Coat::White),
        ("Render", Coat::Render),
        ("Sky", Coat::Sky),
        ("Leaf", Coat::Leaf),
        ("Yellow", Coat::Yellow),
        ("Orange", Coat::Orange),
        ("Deep", Coat::Deep),
        ("Acrylic", Coat::Acrylic),
        ("Shade", Coat::Shade),
        ("Deck", Coat::Grit),
    ]
    .map(|(slot, coat)| (slot, SovereignMaterialSettings::from(coat)));
    let openings = [
        // The three of the shared glazing rules (`street`).
        ("Glass", framed([2, 1], 0.045, 0.10)),
        ("ShopGlass", framed([3, 1], 0.03, 0.08)),
        ("ShopLit", glow([1.0, 0.70, 0.36], 1.4)),
        ("RoomLit", lit_from_dusk(glow(WARM, 1.6))),
        ("RoomDark", finish([0.075, 0.175, 0.270], 0.15, 0.2)),
    ];
    coats
        .into_iter()
        .chain(openings)
        .map(|(slot, material)| (slot.to_string(), material))
        .collect()
}
