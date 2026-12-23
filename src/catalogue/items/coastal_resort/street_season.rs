//! What the season's five street buildings are built from (#972): the shapes
//! and openings their rules share (`street_season.cga`), read ahead of each
//! building's own, and one palette, so that a street of them is one
//! promenade.
//!
//! - **Shapes** (`street_season.cga`): a box, an upright drum, a plate that
//!   faces the street; and from those the set's own: a scallop over every
//!   window, a balustrade, an onion dome in turquoise scales with a gilded
//!   spike, a cornice with tongues under it, a string of bulbs, bougainvillea.
//! - **Shops** (`street_season_shops.cga`): the striped awning with its skirt
//!   of tongues, and the balcony that has one.
//! - **Rows** (`street_season_row.cga`): the end walls, which show wherever a
//!   neighbour is lower, a travel poster painted on the stucco, the sun over
//!   the sea, or bougainvillea; and the courts behind, balconies with a
//!   bather's towel over the rail, shutters, and creeper in flower.
//! - **Roofs** (`street_season_roofs.cga`): a round turret under its dome, a
//!   steep roof of scales along the street with round dormers.
//! - **Gables** (`street_season_gables.cga`): a round gable with a shell as
//!   wide as a door; the vaults behind such gables
//!   (`street_season_vaults.cga`).
//! - **The minaret** (`street_season_minaret.cga`).
//!
//! A grammar holds 16 KiB, so a building reads only the sisters it draws
//! from.
//!
//! A world draws all copies of a street building from two seeds only
//! (`terrain::derived::streets`), and a choice left to the dice falls the
//! same way for one seed whatever the fit. So the colour of a wall hangs on
//! the fit alone, and with it that of its shutters (each building's `Dye`),
//! while the kind of the house is a sum of the fit and the dice.

use std::collections::HashMap;

use crate::catalogue::items::street::lit_from_dusk;
use crate::catalogue::items::util::{finish, tint, window_card};
use crate::pds::{Fp, Fp3, Fp64, SovereignMaterialSettings, SovereignTextureConfig};

use super::coats::{Coat, Hue, WARM};

/// A building's rules: the shared ones, then its own files in turn.
macro_rules! season_rules {
    ($($own:literal),+) => {
        concat!(include_str!("street_season.cga") $(, "\n", include_str!($own))+)
    };
}
pub(super) use season_rules;

/// The meshes that are drawn round, and all that a building may be hit by.
pub(super) const ROUND: &[&str] = &["Tube", "Disc"];
pub(super) const SOLID: &[&str] = &["Wall", "Door", "Pane", "Roof", "Trim", "Tube", "Disc"];
/// The same for what has vaults and domes, and no roof of slopes.
pub(super) const SOLID_BUT_ROOFS: &[&str] = &["Wall", "Door", "Pane", "Trim", "Tube", "Disc"];

/// A window card this many panes across and up, in white wood.
fn panes(across: u32, up: u32, frame: f32, bar: f64) -> SovereignMaterialSettings {
    let mut card = window_card(Hue::White.rgb(), across, up, 0.12, frame);
    card.base_color = Fp3([1.0; 3]);
    card.metallic = Fp(0.0);
    if let SovereignTextureConfig::Window(window) = &mut card.texture {
        window.mullion_thickness = Fp64(bar);
        window.grime_level = Fp64(0.0);
    }
    card
}

/// The scales of a whole roof, a third of a metre each on a tile of four.
fn roof(hue: Hue) -> SovereignMaterialSettings {
    let mut roof: SovereignMaterialSettings = Coat::Scales(hue).into();
    roof.uv_scale = Fp(0.25);
    roof.roughness = Fp(1.0);
    if let SovereignTextureConfig::Shingle(shingle) = &mut roof.texture {
        shingle.scale = Fp64(12.0);
        shingle.color_tile = Fp3(tint(hue.rgb(), [1.10, 0.92, 0.92]));
    }
    roof
}

/// The wall of a room behind its glass, and its light.
fn room(light: f32) -> SovereignMaterialSettings {
    SovereignMaterialSettings {
        emission_color: Fp3(WARM),
        emission_strength: Fp(light),
        ..finish([1.0, 0.66, 0.34], 0.9, 0.0)
    }
}

/// The street palette: every slot the shared rules and the five buildings'
/// own name.
pub(crate) fn materials() -> HashMap<String, SovereignMaterialSettings> {
    let coats = [
        ("Peach", Coat::Stucco(Hue::Peach)),
        ("Shell", Coat::Stucco(Hue::Shell)),
        ("Pist", Coat::Stucco(Hue::Pistachio)),
        ("Cream", Coat::Stucco(Hue::Cream)),
        ("White", Coat::Paint(Hue::White)),
        ("Turq", Coat::Paint(Hue::Turquoise)),
        ("Aqua", Coat::Paint(Hue::Aqua)),
        ("Coral", Coat::Paint(Hue::Coral)),
        ("Lemon", Coat::Paint(Hue::Lemon)),
        ("Gold", Coat::Gold),
        ("Bulb", Coat::Bulb),
        ("Leaf", Coat::Leaf),
        ("Bloom", Coat::Bloom),
    ]
    .map(|(slot, coat)| (slot, SovereignMaterialSettings::from(coat)));
    let openings = [
        ("Scales", roof(Hue::Turquoise)),
        ("Rose", roof(Hue::Coral)),
        ("Glass", panes(2, 4, 0.08, 0.034)),
        ("ShopGlass", panes(3, 1, 0.04, 0.016)),
        ("RoomLit", lit_from_dusk(room(1.7))),
        ("RoomDark", finish([0.075, 0.15, 0.175], 0.6, 0.0)),
        ("ShopLit", room(1.3)),
    ];
    coats
        .into_iter()
        .chain(openings)
        .map(|(slot, material)| (slot.to_string(), material))
        .collect()
}
