//! What the colony's five street buildings are built from (#972): the
//! shapes and openings their rules share (`street_colony.cga`), read ahead
//! of each building's own, and one palette, so that a street of them is one
//! town.
//!
//! - **Shapes**: a box, an upright drum, a rod from point to point, a plate
//!   that faces the street, each in the colony's coats.
//! - **The triple stripe**: red, orange and amber, along a front and round
//!   its corners, or down from the roof and round a bend (`Bend`).
//! - **Living tubes and bowls** (`street_colony_rooms.cga`): a room to a
//!   tube with a round window at its end (`TubeRun`), and a balcony like a
//!   saucer (`Bowl`).
//! - **Openings**: a window with its corners rounded off (`Win`), a porthole
//!   (`Port`), shops under striped awnings (`Shops`), and the round hatch of
//!   the house door (`Hatch`).
//! - **Signs**: a planet, a rocket, a leaf, a sun and an orange in a round
//!   field (`Badge`): what a door leads to is said in pictures.
//! - **On the roof**: a glass garden (`Green`), a water ball on gold legs
//!   (`Ball`), a dish that listens (`Dish`), a mast.
//!
//! **A world draws all copies of a street building from two seeds**
//! (`terrain::derived::streets`), so what tells two neighbours apart is a
//! sum over the fit's frontage, depth and storeys, taken by its remainder;
//! the seed only shifts where the sum begins.

use std::collections::HashMap;

use crate::catalogue::items::street::lit_from_dusk;
use crate::catalogue::items::util::{finish, glow, window_card};
use crate::pds::{Fp, Fp3, Fp64, SovereignMaterialSettings, SovereignTextureConfig};

use super::coats::{Coat, WARM, WHITE, gravel};

/// A building's rules: the shared ones, then its own files in turn.
macro_rules! colony_rules {
    ($($own:literal),+) => {
        concat!(include_str!("street_colony.cga") $(, "\n", include_str!($own))+)
    };
}
pub(super) use colony_rules;

/// A window card this many panes across and up, the corners of its frame
/// rounded off by `round`, up to 0.4 where a square card shows a porthole.
fn rounded(
    frame: [f32; 3],
    panes: [u32; 2],
    width: f32,
    round: f64,
    open: f32,
) -> SovereignMaterialSettings {
    let mut card = window_card(frame, panes[0], panes[1], open, width);
    card.base_color = Fp3([1.0; 3]);
    card.metallic = Fp(0.0);
    if let SovereignTextureConfig::Window(window) = &mut card.texture {
        window.corner_radius = Fp64(round);
        window.mullion_thickness = Fp64(0.02);
        window.grime_level = Fp64(0.0);
    }
    card
}

/// The colony's street palette: every slot the shared rules and the five
/// buildings' own name.
pub(crate) fn materials() -> HashMap<String, SovereignMaterialSettings> {
    let coats = [
        ("Shell", Coat::Shell),
        ("White", Coat::White),
        ("Red", Coat::Red),
        ("Orange", Coat::Orange),
        ("Amber", Coat::Amber),
        ("Sky", Coat::Sky),
        ("Navy", Coat::Navy),
        ("Print", Coat::Printed),
        ("Leaf", Coat::Leaf),
        ("Fresh", Coat::Fresh),
    ]
    .map(|(slot, coat)| (slot, SovereignMaterialSettings::from(coat)));
    let openings = [
        ("Deck", gravel([0.62, 0.47, 0.35])),
        // The three of the shared glazing rules (`street`).
        (
            "Glass",
            rounded([0.90, 0.22, 0.010], [1, 1], 0.08, 0.26, 0.10),
        ),
        ("ShopGlass", rounded(WHITE, [3, 1], 0.05, 0.10, 0.08)),
        ("ShopLit", glow([1.0, 0.60, 0.25], 1.4)),
        ("PortGlass", rounded(WHITE, [1, 1], 0.05, 0.40, 0.10)),
        ("Lattice", rounded(WHITE, [4, 2], 0.035, 0.0, 0.0)),
        ("RoomLit", lit_from_dusk(glow(WARM, 1.6))),
        ("RoomDark", finish([0.060, 0.120, 0.190], 0.12, 0.35)),
    ];
    coats
        .into_iter()
        .chain(openings)
        .map(|(slot, material)| (slot.to_string(), material))
        .collect()
}
