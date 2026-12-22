//! What the storybook quarter's five street buildings are built from (#972):
//! the shapes and openings their rules share (`street_storybook.cga`), read
//! ahead of each building's own, and one palette, so that a street of them
//! is one town.
//!
//! - **Shapes**: a tube from point to point (`Seg`), a round plate facing the
//!   street (`Plate`), the witch's hat that leans and bends over at its tip
//!   (`Hat`), a gilded star (`Star`), a moon window (`MoonWin`), and a bough
//!   in blossom that climbs a wall (`Bough`).
//! - **Openings**: leaded windows with panes of coloured glass over them
//!   under a pointed hood (`Bays`), a door up a step under a hat of its own
//!   (`DoorCol`), and shop windows between timber posts (`Shops`).
//! - **Turrets**: a round oriel on a corbel, a window in each storey, under
//!   its hat (`Turret`), and a dormer with a moon in it (`Dormer`).

use std::collections::HashMap;

use crate::catalogue::items::street::lit_from_dusk;
use crate::catalogue::items::util::window_card;
use crate::pds::{Fp, Fp3, SovereignMaterialSettings};

use super::coats::{Coat, glass, render, roof_slates};

/// A building's rules: the shared ones, then its own.
macro_rules! storybook_rules {
    ($own:literal) => {
        concat!(
            include_str!("street_storybook.cga"),
            "\n",
            include_str!($own)
        )
    };
}
pub(super) use storybook_rules;

/// Leaded glass: a window card whose frame is dark lead.
fn leaded(panes: [u32; 2], width: f32, open: f32) -> SovereignMaterialSettings {
    const LEAD: [f32; 3] = [0.16, 0.10, 0.075];
    let mut card = window_card(LEAD, panes[0], panes[1], open, width);
    card.base_color = Fp3([1.0; 3]);
    card.roughness = Fp(0.5);
    card.metallic = Fp(0.0);
    card
}

/// The wall of a room behind its glass, and its light.
fn room(color: [f32; 3], light: f32) -> SovereignMaterialSettings {
    SovereignMaterialSettings {
        base_color: Fp3(color),
        emission_color: Fp3(color),
        emission_strength: Fp(light),
        roughness: Fp(0.9),
        ..Default::default()
    }
}

/// The blue of a pane by day: deeper than the pieces' own, a street has
/// hundreds.
fn night_glass() -> SovereignMaterialSettings {
    let mut pane = glass(2);
    pane.base_color = Fp3([0.05, 0.19, 0.42]);
    pane
}

/// The quarter's street palette: every slot the shared rules and the five
/// buildings' own name.
pub(crate) fn materials() -> HashMap<String, SovereignMaterialSettings> {
    let coats = [
        ("Stone", Coat::Stone),
        ("Pale", Coat::Smooth),
        ("Timber", Coat::Timber(0.2)),
        ("Violet", Coat::Violet),
        ("Indigo", Coat::Indigo),
        ("Thatch", Coat::Thatch),
        ("Gold", Coat::Gold),
        ("Blossom", Coat::Blossom),
        ("Leaf", Coat::Leaf),
        ("Lamp", Coat::Candle),
        ("Mana", Coat::Mana),
    ]
    .map(|(slot, coat)| (slot, SovereignMaterialSettings::from(coat)));
    // A whole roof of slates is calmer than a hat of them, and its pattern
    // comes round less often.
    let roofs = [
        ("VioletRoof", roof_slates([0.105, 0.065, 0.160])),
        ("IndigoRoof", roof_slates([0.055, 0.075, 0.165])),
    ];
    // The daubs a house front is washed in.
    let washes = [
        ("Cream", render([0.90, 0.76, 0.54], [0.72, 0.56, 0.40])),
        ("Lilac", render([0.64, 0.52, 0.82], [0.48, 0.37, 0.65])),
        ("Rose", render([0.86, 0.60, 0.54], [0.68, 0.45, 0.43])),
        ("Sage", render([0.54, 0.72, 0.58], [0.40, 0.56, 0.46])),
    ];
    let openings = [
        ("GlassRose", glass(1)),
        ("GlassBlue", night_glass()),
        ("Glass", leaded([3, 4], 0.07, 0.30)),
        ("ShopGlass", leaded([4, 3], 0.05, 0.25)),
        ("RoomLit", lit_from_dusk(room([1.0, 0.56, 0.20], 1.9))),
        ("RoomDark", room([0.040, 0.036, 0.070], 0.0)),
        ("ShopLit", room([1.0, 0.62, 0.28], 1.6)),
    ];
    coats
        .into_iter()
        .chain(roofs)
        .chain(washes)
        .chain(openings)
        .map(|(slot, material)| (slot.to_string(), material))
        .collect()
}
