//! What the great city's five street buildings are built from (#972): the
//! shapes and openings their rules share (`street_metropolis.cga`), read
//! ahead of each building's own, and one palette, so that a street of them
//! is one town of many ages.
//!
//! - **Shapes**: a box, an upright drum, a rod from point to point, a plate
//!   that faces the street, and the sunburst fan of 1931 (`Fan`).
//! - **On the roof**: a cedar water tank on iron legs (`Tank`), a chimney
//!   with its pots (`Stack`), a stair house (`Hut`), a skylight (`Sky`), a
//!   vent, and a garden somebody keeps (`Garden`). A roof is most of what a
//!   city shows from above, so it is a floor of pale gravel behind a coping.
//! - **The end walls**, which show wherever a neighbour is lower: common
//!   brick between corner piers, with a painted band, the ghost of a painted
//!   sunburst, a chimney breast, or creeper.
//! - **Openings**: a sash with its blind half down here and there (`Win`),
//!   shops under striped awnings, and the house door under its fan.
//!
//! **A world draws all copies of a street building from two seeds**
//! (`terrain::derived::streets`), and a `Pick` or a weighted choice at the
//! head of the rules falls the same way for one seed whatever the fit. Left
//! to the dice, a whole Berlin wears one house in one brick. So everything
//! that tells two neighbours apart - age, brick, roof, what stands on a flat
//! one, the end walls, the awnings - is a sum over the fit's frontage, depth
//! and storeys, taken by its remainder; the seed only shifts where the sum
//! begins (`Look`). The steps of the sums are chosen so that two copies that
//! differ in one of the three always differ in their look.

use std::collections::HashMap;

use crate::catalogue::items::street::lit_from_dusk;
use crate::catalogue::items::util::{finish, window_card};
use crate::pds::{Fp, Fp3, Fp64, SovereignMaterialSettings, SovereignTextureConfig};

use super::coats::{
    BRONZE_GREEN, BUFF, COMMON, Coat, IVORY, TERRACOTTA, brickwork, creeper, gravel, roof_tiles,
};

/// A building's rules: the shared ones, then its own files in turn.
macro_rules! metropolis_rules {
    ($($own:literal),+) => {
        concat!(include_str!("street_metropolis.cga") $(, "\n", include_str!($own))+)
    };
}
pub(super) use metropolis_rules;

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

/// The city's street palette: every slot the shared rules and the five
/// buildings' own name.
pub(crate) fn materials() -> HashMap<String, SovereignMaterialSettings> {
    let coats = [
        ("Lime", Coat::Limestone),
        ("Stone", Coat::Stone),
        ("Brown", Coat::Brownstone),
        ("Ivory", Coat::Ivory),
        ("Green", Coat::Bronze),
        ("Fluted", Coat::Fluted),
        ("Copper", Coat::Copper),
        ("Zinc", Coat::Zinc),
        ("Gilt", Coat::Gilt),
        ("Iron", Coat::Iron),
        ("Wood", Coat::Cedar(0.16)),
        ("Leaf", Coat::Leaf),
        ("White", Coat::Cream),
        ("Red", Coat::Red),
        ("Steel", Coat::Steel),
        ("Sky", Coat::Sky),
    ]
    .map(|(slot, coat)| (slot, SovereignMaterialSettings::from(coat)));
    let bricks = [
        ("Buff", brickwork(BUFF)),
        ("Terra", brickwork(TERRACOTTA)),
        ("Rose", brickwork([0.56, 0.27, 0.17])),
        ("End", brickwork(COMMON)),
    ];
    let roofs = [
        ("Deck", gravel([0.34, 0.295, 0.225])),
        ("Tile", roof_tiles([0.44, 0.13, 0.055])),
        ("Ivy", creeper([0.050, 0.115, 0.032])),
        ("Sprig", creeper([0.115, 0.190, 0.045])),
    ];
    let openings = [
        ("Glass", sash(IVORY, [2, 3], 0.07, 0.03, 0.12)),
        ("ShopGlass", sash(BRONZE_GREEN, [3, 1], 0.035, 0.012, 0.10)),
        (
            "Rail",
            sash([0.028, 0.048, 0.040], [12, 1], 0.05, 0.012, 0.0),
        ),
        ("RoomLit", lit_from_dusk(room([1.0, 0.56, 0.20], 1.9))),
        ("RoomDark", finish([0.075, 0.155, 0.225], 0.10, 0.35)),
        ("ShopLit", room([1.0, 0.62, 0.28], 1.5)),
    ];
    coats
        .into_iter()
        .chain(bricks)
        .chain(roofs)
        .chain(openings)
        .map(|(slot, material)| (slot.to_string(), material))
        .collect()
}
