//! What the brass fair's five street buildings are built from (#972): the
//! shapes and openings their rules share (`street_fair.cga`), read ahead of
//! each building's own, and one palette, so that a street of them is one
//! boulevard.
//!
//! - **Shapes**: a box, an upright drum, a rod from point to point, a plate
//!   and half a plate that face the street; and from those the set's own: the
//!   peacock's fan in coloured glass, an iron stem that parts in two under
//!   what it carries, a dome of copper scales, a clock.
//! - **Large ones** (`street_fair_large.cga`): a round tower of glass and
//!   iron, wheels in mesh, a barrel of copper with a fan in its mouth.
//! - **The end walls**, which show wherever a neighbour is lower: tiles
//!   between corner piers, and on them a fan as big as the wall takes, laid
//!   in tiles, or creeper.
//! - **The courts** behind have a band to every storey, and up their middle a
//!   round stair of glass.
//! - **Openings**: panes in green iron, shops each under a round canopy of
//!   glass, and the house door in walnut under a fan.
//!
//! A world draws all copies of a street building from two seeds only
//! (`terrain::derived::streets`), and a choice left to the dice falls the
//! same way for one seed whatever the fit. So the wall's glaze hangs on the
//! fit alone, and with it the colour of its bands (each building's `Dye`),
//! while the kind of the house is a sum of the fit and the dice.

use std::collections::HashMap;

use crate::catalogue::items::street::lit_from_dusk;
use crate::catalogue::items::util::{finish, tint, window_card};
use crate::pds::{Fp, Fp3, Fp64, SovereignMaterialSettings, SovereignTextureConfig};

use super::coats::{Coat, GAS, PATINA, VERDIGRIS, scales};

/// A building's rules: the shared ones, then its own files in turn.
macro_rules! fair_rules {
    ($($own:literal),+) => {
        concat!(include_str!("street_fair.cga") $(, "\n", include_str!($own))+)
    };
}
pub(super) use fair_rules;

/// A window card this many panes across and up, in green iron.
fn panes(across: u32, up: u32, frame: f32, bar: f64) -> SovereignMaterialSettings {
    let mut card = window_card(VERDIGRIS, across, up, 0.12, frame);
    card.base_color = Fp3([1.0; 3]);
    card.metallic = Fp(0.0);
    if let SovereignTextureConfig::Window(window) = &mut card.texture {
        window.mullion_thickness = Fp64(bar);
        window.grime_level = Fp64(0.0);
    }
    card
}

/// The scales of a whole roof: a third of a metre each, on a tile of four, and
/// quite dull, for a roof this broad throws the sky back.
fn roof() -> SovereignMaterialSettings {
    let mut roof = scales();
    roof.uv_scale = Fp(0.25);
    roof.roughness = Fp(1.0);
    roof.metallic = Fp(0.0);
    if let SovereignTextureConfig::Shingle(shingle) = &mut roof.texture {
        shingle.scale = Fp64(12.0);
        shingle.color_tile = Fp3(tint(PATINA, [0.80; 3]));
    }
    roof
}

/// The wall of a room behind its glass, and its light.
fn room(light: f32) -> SovereignMaterialSettings {
    SovereignMaterialSettings {
        emission_color: Fp3(GAS),
        emission_strength: Fp(light),
        ..finish(GAS, 0.9, 0.0)
    }
}

/// The street palette: every slot the shared rules and the five buildings'
/// own name.
pub(crate) fn materials() -> HashMap<String, SovereignMaterialSettings> {
    let coats = [
        ("Cream", Coat::Cream),
        ("Ox", Coat::Oxblood),
        ("Honey", Coat::Honey),
        ("Ivory", Coat::Ivory),
        ("Garnet", Coat::Garnet),
        ("Enamel", Coat::Enamel),
        ("Diaper", Coat::Diaper(0.36)),
        ("Iron", Coat::Iron),
        ("Brass", Coat::Brass),
        ("Board", Coat::Boards(0.2)),
        ("Amber", Coat::Amber),
        ("Sea", Coat::Sea),
        ("Vault", Coat::Vault),
        ("Blue", Coat::Blue),
        ("Room", Coat::Room),
        ("Dial", Coat::Dial),
        ("Leaf", Coat::Leaf),
    ]
    .map(|(slot, coat)| (slot, SovereignMaterialSettings::from(coat)));
    let openings = [
        ("Scales", roof()),
        ("Glass", panes(2, 3, 0.07, 0.030)),
        ("ShopGlass", panes(3, 1, 0.04, 0.014)),
        ("RoomLit", lit_from_dusk(room(1.9))),
        ("RoomDark", Coat::Pane.into()),
        ("Moss", finish([0.165, 0.340, 0.080], 0.9, 0.0)),
        ("ShopLit", room(1.5)),
    ];
    coats
        .into_iter()
        .chain(openings)
        .map(|(slot, material)| (slot.to_string(), material))
        .collect()
}
