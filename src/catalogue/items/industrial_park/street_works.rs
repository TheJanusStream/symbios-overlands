//! What the works town's five street buildings are built from (#972): the
//! shapes and openings their rules share (`street_works.cga`), read ahead of
//! each building's own, and one palette, so that a street of them is one
//! town of many trades.
//!
//! - **Shapes**: a box, an upright drum, a rod from point to point, a plate
//!   that faces the street, and the works' pictures, which stand where
//!   another town would write: a gear, a flame, a hand (`Sign`).
//! - **On the roof** (`street_works_roof.cga`): a white tank, a banded
//!   chimney, teeth of green glass, ventilators and painted pipes, on a pale
//!   floor behind a coping. A roof is most of what a town shows from above.
//! - **The end walls**, which show wherever a neighbour is lower: brick
//!   between corner piers, with a picture as big as the wall takes, painted
//!   bands, creeper, or the works' pipes.
//! - **The courts** behind are of white glazed brick with a blue band to
//!   every storey, as Berlin's trade courts are, for the light.
//! - **Openings**: green panes in steel, shops under round-nosed canopies,
//!   and the house door in a painted frame.
//!
//! A world draws all copies of a street building from two seeds only
//! (`terrain::derived::streets`), and a choice left to the dice falls the
//! same way for one seed whatever the fit. So everything that tells two
//! neighbours apart hangs on a sum over the fit's frontage, depth and
//! storeys, taken by its remainder (`Look`); the seed only shifts where the
//! sum begins.

use std::collections::HashMap;

use crate::catalogue::items::street::lit_from_dusk;
use crate::catalogue::items::util::{finish, window_card};
use crate::pds::{Fp, Fp3, Fp64, SovereignMaterialSettings, SovereignTextureConfig};

use super::coats::{BLUE, Coat, PANE, SODIUM, STEEL, brickwork, creeper, gravel};

/// A building's rules: the shared ones, then its own files in turn.
macro_rules! works_rules {
    ($($own:literal),+) => {
        concat!(include_str!("street_works.cga") $(, "\n", include_str!($own))+)
    };
}
pub(super) use works_rules;

/// A window card this many panes across and up, its frame painted.
fn sash(
    frame: [f32; 3],
    panes: [u32; 2],
    width: f32,
    bar: f64,
    open: f32,
) -> SovereignMaterialSettings {
    let mut card = window_card(frame, panes[0], panes[1], open, width);
    card.base_color = Fp3([1.0; 3]);
    card.metallic = Fp(0.0);
    if let SovereignTextureConfig::Window(window) = &mut card.texture {
        window.mullion_thickness = Fp64(bar);
        window.grime_level = Fp64(0.0);
    }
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

/// The street palette: every slot the shared rules and the five buildings'
/// own name.
pub(crate) fn materials() -> HashMap<String, SovereignMaterialSettings> {
    let coats = [
        ("Buff", Coat::Buff),
        ("Ox", Coat::Oxblood),
        ("Milk", Coat::Milk),
        ("Plum", Coat::Plum),
        ("Diaper", Coat::Diaper),
        ("Yellow", Coat::Yellow),
        ("Blue", Coat::Blue),
        ("Red", Coat::Red),
        ("Green", Coat::Green),
        ("White", Coat::White),
        ("Steel", Coat::Steel),
        ("Stone", Coat::Stone),
        ("Zinc", Coat::Zinc),
        ("Bright", Coat::Bright),
        ("Copper", Coat::Copper),
        ("Tile", Coat::Tile),
        ("Pool", Coat::Pane),
        ("Block", Coat::GlassBrick),
        ("Leaf", Coat::Leaf),
        ("Board", Coat::Deal(0.2)),
        ("Shutter", Coat::Ribbed([0.20, 0.42, 0.44], 0.12)),
    ]
    .map(|(slot, coat)| (slot, SovereignMaterialSettings::from(coat)));
    let walls = [
        ("End", brickwork([0.60, 0.46, 0.31])),
        // The workers' houses are plastered in Bruno Taut's colours.
        ("Ochre", finish([0.80, 0.45, 0.085], 0.9, 0.0)),
        ("Rose", finish([0.62, 0.175, 0.085], 0.9, 0.0)),
        ("Sky", finish([0.155, 0.34, 0.50], 0.9, 0.0)),
        ("Chalk", finish([0.84, 0.80, 0.68], 0.9, 0.0)),
        ("Deck", gravel([0.47, 0.42, 0.33])),
        ("Ivy", creeper([0.050, 0.130, 0.032])),
        ("Sprig", creeper([0.125, 0.215, 0.045])),
    ];
    let openings = [
        ("Glass", sash(STEEL, [4, 5], 0.045, 0.014, 0.10)),
        ("Sash", sash([0.86, 0.84, 0.76], [2, 2], 0.085, 0.035, 0.12)),
        ("ShopGlass", sash(STEEL, [3, 1], 0.035, 0.012, 0.10)),
        ("Rail", sash(STEEL, [12, 1], 0.05, 0.014, 0.0)),
        ("North", sash([0.80, 0.80, 0.72], [14, 2], 0.03, 0.007, 0.0)),
        ("RoomLit", lit_from_dusk(room(SODIUM, 1.9))),
        ("RoomDark", finish(PANE, 0.10, 0.35)),
        ("ShopLit", room([1.0, 0.60, 0.24], 1.5)),
        ("SignLit", {
            // White enamel by day, a lit disc by night.
            let mut sign = finish([0.86, 0.84, 0.76], 0.4, 0.0);
            sign.emission_color = Fp3([1.0, 0.62, 0.22]);
            sign.emission_strength = Fp(1.3);
            sign.dusk_to_dawn = true;
            sign
        }),
        ("Ink", finish(BLUE, 0.5, 0.0)),
    ];
    coats
        .into_iter()
        .chain(walls)
        .chain(openings)
        .map(|(slot, material)| (slot.to_string(), material))
        .collect()
}
