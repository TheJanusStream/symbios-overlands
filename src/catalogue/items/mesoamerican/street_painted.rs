//! What the painted city's five street buildings are built from (#972): the
//! shapes and openings their rules share (`street_painted.cga`), read ahead
//! of each building's own, and one palette, so that a street of them is one
//! city.
//!
//! - **Shapes**: a tube from point to point (`Seg`), a round plate facing the
//!   street (`Plate`), a fan of quetzal feathers in three hues (`Fan`), the
//!   rain god's mask with its curled nose (`Mask`), a feathered serpent down
//!   a wall with its head on the ground (`Serpent`), and a comb for a roof
//!   with the sun's face in it (`SunComb`).
//! - **Openings**: reed screens between blue jambs under a carved lintel
//!   (`Bays`), a door up a step (`DoorCol`), and market stalls, each a bench
//!   under a slanting cloth (`Stalls`).
//! - **Bands**: a carved frieze with a row of ochre discs, a lime moulding, a
//!   sloping foot of three courses (`Talud`), and stepped merlons along a
//!   parapet (`MerlonRun`).

use std::collections::HashMap;

use crate::catalogue::items::street::lit_from_dusk;
use crate::catalogue::items::util::window_card;
use crate::pds::{Fp, Fp3, Fp64, SovereignMaterialSettings, SovereignTextureConfig};

use super::coats::{Coat, SMOOTH, render};

/// A building's rules: the shared ones, then its own.
macro_rules! painted_rules {
    ($own:literal) => {
        concat!(include_str!("street_painted.cga"), "\n", include_str!($own))
    };
}
pub(super) use painted_rules;

/// A screen of reeds over an opening: a window card with next to no glass.
/// The card's colour is its frame's alone, so its base stays white.
fn screen(panes: [u32; 2], width: f32, glass: f32) -> SovereignMaterialSettings {
    const REED: [f32; 3] = [0.16, 0.085, 0.045];
    let mut card = window_card(REED, panes[0], panes[1], glass, width);
    card.base_color = Fp3([1.0; 3]);
    card.roughness = Fp(0.8);
    card.metallic = Fp(0.0);
    if let SovereignTextureConfig::Window(window) = &mut card.texture {
        window.mullion_thickness = Fp64(0.035);
        window.corner_radius = Fp64(0.06);
        window.grime_level = Fp64(0.1);
    }
    card
}

/// The wall of a room behind a screen, and its light.
fn room(color: [f32; 3], light: f32) -> SovereignMaterialSettings {
    SovereignMaterialSettings {
        base_color: Fp3(color),
        emission_color: Fp3(color),
        emission_strength: Fp(light),
        roughness: Fp(0.9),
        ..Default::default()
    }
}

/// The city's street palette: every slot the shared rules and the five
/// buildings' own name.
pub(crate) fn materials() -> HashMap<String, SovereignMaterialSettings> {
    let coats = [
        ("Lime", Coat::Lime),
        ("Ochre", Coat::Ochre),
        ("Red", Coat::Red),
        ("Blue", Coat::Blue),
        ("Stone", Coat::Stone),
        ("Carved", Coat::CarvedRed),
        ("CarvedB", Coat::CarvedBlue),
        ("Green", Coat::Green),
        ("Wood", Coat::Timber(0.2)),
        ("Thatch", Coat::Palm),
    ]
    .map(|(slot, coat)| (slot, SovereignMaterialSettings::from(coat)));
    // Washes for a whole front, paler than the paint on its ornaments.
    let washes = [
        (
            "Rose",
            render([0.66, 0.20, 0.11], [0.44, 0.11, 0.06], SMOOTH),
        ),
        (
            "Sky",
            render([0.16, 0.44, 0.47], [0.09, 0.32, 0.36], SMOOTH),
        ),
        (
            "Adobe",
            render([0.52, 0.27, 0.13], [0.36, 0.17, 0.08], SMOOTH),
        ),
    ];
    let openings = [
        ("Glass", screen([3, 3], 0.05, 0.16)),
        ("ShopGlass", screen([2, 1], 0.035, 0.12)),
        ("RoomLit", lit_from_dusk(room([1.0, 0.52, 0.20], 2.0))),
        ("RoomDark", room([0.055, 0.040, 0.032], 0.0)),
        ("ShopLit", room([1.0, 0.60, 0.28], 1.7)),
    ];
    coats
        .into_iter()
        .chain(washes)
        .chain(openings)
        .map(|(slot, material)| (slot.to_string(), material))
        .collect()
}
