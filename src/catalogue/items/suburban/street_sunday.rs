//! What the five street buildings of the set are built from (#972): the
//! shapes and openings their rules share (`street_sunday.cga`), read ahead
//! of each building's own, and one palette, so that a street of them is one
//! subdivision out of the same brochure.
//!
//! - **Shapes**: a box, an upright drum, a rod from point to point, a plate
//!   that faces the street, a triangle of glass, and the starburst (`Star`).
//! - **Roofs**: a white tray with its own skin on it, laid from point to
//!   point (`V`), and out of trays the butterfly (`Fly`), the folded plate
//!   (`Folds`) and the prow (`Prow`), with lit glass under each.
//! - **On a flat roof**: white pebbles behind a white coping, and what its
//!   people keep up there: parasols, loungers, domes of glass, a pool.
//! - **The end walls**, which show wherever a neighbour is lower: a painted
//!   starburst, rising stripes, a creeper, or the sun over a hedge, by turns
//!   with the paint, so that a row never shows one of them twice running.
//! - **Openings**: a picture window with a curtain drawn to either side, a
//!   front door in a strong paint with three small lights, a screen of breeze
//!   blocks.
//!
//! A record holds 16 KiB of rules, so the shared ones lie in several files
//! and a building names those it uses, in reading order.
//!
//! **A world draws all copies of a street building from two seeds**
//! (`terrain::derived::streets`), and a `Pick` at the head of the rules falls
//! the same way for one seed whatever the fit. So what tells two neighbours
//! apart - roof, paint, end wall - is a sum over the fit's frontage, depth
//! and storeys, taken by its remainder; the seed only shifts where the sums
//! begin (`Look`).

use std::collections::HashMap;

use crate::catalogue::items::street::lit_from_dusk;
use crate::catalogue::items::util::{finish, glow};
use crate::pds::SovereignMaterialSettings;

use super::coats::{
    BUTTER, CORAL, Coat, LAMPLIGHT, MINT, POWDER, WHITE, boards, breeze_block, card, creeper,
    shakes, stucco, tiles,
};

/// A building's rules: the shared ones, then the files it names in turn.
macro_rules! sunday_rules {
    ($($own:literal),+) => {
        concat!(include_str!("street_sunday.cga") $(, "\n", include_str!($own))+)
    };
}
pub(super) use sunday_rules;

/// The meshes turned round, and those one can walk into; the rest is trim.
pub(super) const ROUND: &[&str] = &["Tube", "Disc"];
pub(super) const SOLID: &[&str] = &["Wall", "Door", "Pane", "Roof"];
/// The same where there is a hearth (`Hearth`, street_idle.cga): a seeded
/// world finds a chimney by its mesh's name and lights its smoke.
pub(super) const SOLID_HEARTH: &[&str] = &["Wall", "Door", "Pane", "Roof", "Chimney"];

/// A pastel with more white in it than the set's own pieces have: a street of
/// real Berlin is seen in shade and under every sky.
fn pale(color: [f32; 3]) -> [f32; 3] {
    color.map(|c| c + (0.92 - c) * 0.22)
}

/// The street palette: every slot the shared rules and the five buildings'
/// own name.
pub(crate) fn materials() -> HashMap<String, SovereignMaterialSettings> {
    let coats = [
        ("White", Coat::White),
        ("Tang", Coat::Tangerine),
        ("Turq", Coat::Turquoise),
        ("Lemon", Coat::Lemon),
        ("Pink", Coat::Flamingo),
        ("Stone", Coat::Sandstone),
        ("Wood", Coat::Redwood),
        ("Iron", Coat::Iron),
        ("Deck", Coat::Pebbles),
        ("Leaf", Coat::Box),
        ("Lawn", Coat::Lawn),
        ("Pool", Coat::Pool),
        ("Neon", Coat::Neon),
    ]
    .map(|(slot, coat)| (slot, SovereignMaterialSettings::from(coat)));
    // Paler than the pieces' own roofs, as the walls are than their walls.
    let roofs = [
        ("Shake", shakes([0.47, 0.29, 0.16], 0.22)),
        ("Teal", tiles([0.09, 0.36, 0.36])),
        ("Rose", tiles([0.53, 0.19, 0.13])),
    ];
    let walls = [
        ("Mint", boards(pale(MINT))),
        ("Butter", boards(pale(BUTTER))),
        ("Coral", boards(pale(CORAL))),
        ("Powder", boards(pale(POWDER))),
        ("MintS", stucco(pale(MINT))),
        ("ButterS", stucco(pale(BUTTER))),
        ("CoralS", stucco(pale(CORAL))),
        ("PowderS", stucco(pale(POWDER))),
        ("Cream", stucco(WHITE)),
        ("Ivy", creeper([0.070, 0.165, 0.035])),
        ("Sprig", creeper([0.170, 0.300, 0.060])),
    ];
    let openings = [
        ("Glass", card(WHITE, [2, 1], [0.045, 0.03, 0.0])),
        ("ShopGlass", card(WHITE, [3, 1], [0.03, 0.02, 0.0])),
        ("Breeze", breeze_block()),
        ("Cler", Coat::Pane.into()),
        ("RoomLit", lit_from_dusk(glow(LAMPLIGHT, 1.9))),
        ("RoomDark", finish([0.085, 0.165, 0.205], 0.12, 0.3)),
        ("ShopLit", glow([1.0, 0.62, 0.27], 1.5)),
    ];
    coats
        .into_iter()
        .chain(roofs)
        .chain(walls)
        .chain(openings)
        .map(|(slot, material)| (slot.to_string(), material))
        .collect()
}
