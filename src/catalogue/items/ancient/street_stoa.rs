//! What the painted town's five street buildings are built from (#972): the
//! shapes and openings their rules share (`street_stoa.cga`), read ahead of
//! each building's own, and one palette, so that a street of them is one
//! town with the rest of the kit.
//!
//! - **Shapes**: a tube from point to point (`Seg`), a round plate facing the
//!   street (`Plate`), a petal and a palmette of five (`Petal`, `Palmette`),
//!   a column red below and cream above (`Column`), a gable with a gold
//!   shield (`Pediment`), a cypress in a tub (`Cypress`).
//! - **Openings**: windows between blue shutters, some over a box of flowers
//!   (`Bays`), a door behind two columns (`Portal`), and shops, each a red
//!   counter with jars let into it under a slanting cloth (`Shops`).
//! - **Bands**: a blue frieze with gold roses, teeth, a cornice with
//!   leaf-shaped tiles along its edge (`Cornice`), garlands, and a low roof
//!   with round covers (`TileRoof`).

use std::collections::HashMap;

use crate::catalogue::items::street::lit_from_dusk;
use crate::catalogue::items::util::window_card;
use crate::pds::{Fp, Fp3, Fp64, SovereignMaterialSettings, SovereignTextureConfig};

use super::coats::{Coat, plaster};

/// A building's rules: the shared ones, then its own.
macro_rules! stoa_rules {
    ($own:literal) => {
        concat!(include_str!("street_stoa.cga"), "\n", include_str!($own))
    };
}
pub(super) use stoa_rules;

/// A wooden lattice over an opening: a window card with little glass. The
/// card's colour is its frame's alone, so its base stays white.
fn lattice(panes: [u32; 2], width: f32, glass: f32) -> SovereignMaterialSettings {
    const WOOD: [f32; 3] = [0.24, 0.115, 0.050];
    let mut card = window_card(WOOD, panes[0], panes[1], glass, width);
    card.base_color = Fp3([1.0; 3]);
    card.roughness = Fp(0.8);
    card.metallic = Fp(0.0);
    if let SovereignTextureConfig::Window(window) = &mut card.texture {
        window.mullion_thickness = Fp64(0.03);
        window.grime_level = Fp64(0.1);
    }
    card
}

/// The wall of a room behind a lattice, and its light.
fn room(color: [f32; 3], light: f32) -> SovereignMaterialSettings {
    SovereignMaterialSettings {
        base_color: Fp3(color),
        emission_color: Fp3(color),
        emission_strength: Fp(light),
        roughness: Fp(0.9),
        ..Default::default()
    }
}

/// The town's street palette: every slot the shared rules and the five
/// buildings' own name.
pub(crate) fn materials() -> HashMap<String, SovereignMaterialSettings> {
    let coats = [
        ("OchreWall", Coat::OchreWall),
        ("Red", Coat::RedWall),
        ("Blue", Coat::Blue),
        ("Gold", Coat::Gold),
        ("Cream", Coat::Cream),
        ("Tile", Coat::Tile),
        ("Tiles", Coat::Tiles),
        ("Wood", Coat::Timber(0.2)),
        ("Green", Coat::Laurel),
    ]
    .map(|(slot, coat)| (slot, SovereignMaterialSettings::from(coat)));
    // The pale wash is a sand, a shade under the cream of what frames it.
    let sand = plaster([0.80, 0.63, 0.40], [0.66, 0.47, 0.26], 0.5);
    let openings = [
        ("CreamWall", sand),
        ("Glass", lattice([3, 4], 0.05, 0.16)),
        ("ShopGlass", lattice([2, 1], 0.035, 0.10)),
        ("RoomLit", lit_from_dusk(room([1.0, 0.52, 0.20], 2.0))),
        ("RoomDark", room([0.060, 0.040, 0.032], 0.0)),
        ("ShopLit", room([1.0, 0.58, 0.26], 1.7)),
    ];
    coats
        .into_iter()
        .chain(openings)
        .map(|(slot, material)| (slot.to_string(), material))
        .collect()
}
