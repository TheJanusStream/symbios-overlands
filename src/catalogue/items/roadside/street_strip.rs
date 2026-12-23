//! What the five street buildings of the set are built from (#972): the
//! shapes and openings their rules share (`street_strip.cga`), read ahead of
//! each building's own, and one palette, so that a street of them is one
//! stretch of the same highway.
//!
//! - **Shapes**: a box, an upright drum, a rod from point to point, a plate
//!   that faces the street, the sunset's three stripes, a saguaro.
//! - **Neon** (`street_neon.cga`): a round sign with one of four pictures - a
//!   cactus before the sun, a cup that steams, a rocket, the moon - each a
//!   sheet of light a little larger than the enamel before it; and the star
//!   of rods with a bulb at every tip.
//! - **The end walls** (`street_ends.cga`), which show wherever a neighbour is
//!   lower, are the painters' best places: the sun going down behind the
//!   mesas, stripes that climb, a picture in neon, a starburst.
//! - **Roofs** (`street_roofs.cga`): the zigzag with a line of pink light
//!   along its edge, the wing that climbs to the street, the flat one behind
//!   its parapet; `street_deck.cga` puts parasols, loungers and a pool on it.
//! - **Towers** (`street_tall.cga`): the round one of glass brick under three
//!   fins, or a cherry fin that carries a picture; and the storeys behind.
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

use super::coats::{CREAM, Coat, LAMPLIGHT, MINT, ROSE, SUNSET, plaster, window};

/// A building's rules: the shared ones, then the files it names in turn.
macro_rules! strip_rules {
    ($($own:literal),+) => {
        concat!(include_str!("street_strip.cga") $(, "\n", include_str!($own))+)
    };
}
pub(super) use strip_rules;

/// The meshes turned round, and those one cannot walk through; the rest is
/// trim.
pub(super) const ROUND: &[&str] = &["Tube", "Disc"];
pub(super) const SOLID: &[&str] = &["Wall", "Door", "Pane", "Roof"];
/// The same where there is a hearth: a seeded world finds a chimney by its
/// mesh's name and lights its smoke.
pub(super) const SOLID_HEARTH: &[&str] = &["Wall", "Door", "Pane", "Roof", "Chimney"];

/// A paint let down with cream, for a wall of many storeys: a street of real
/// Berlin is seen in shade and under every sky.
fn pale(color: [f32; 3], share: f32) -> [f32; 3] {
    [0, 1, 2].map(|i| color[i] + (CREAM[i] * 1.05 - color[i]) * share)
}

/// The street palette: every slot the shared rules and the five buildings'
/// own name.
pub(crate) fn materials() -> HashMap<String, SovereignMaterialSettings> {
    let coats = [
        ("W", Coat::Cream),
        ("H", Coat::Cherry),
        ("O", Coat::Sunset),
        ("A", Coat::Amber),
        ("M", Coat::Mint),
        ("S", Coat::Steel),
        ("K", Coat::Dusk),
        ("N", Coat::Pink),
        ("T", Coat::Green),
        ("L", Coat::Opal),
        ("G", Coat::GlassBrick),
        ("E", Coat::Soffit),
        ("D", Coat::Concrete),
        ("F", Coat::Fluted),
        ("V", Coat::Paint([0.075, 0.27, 0.14])),
        ("Y", Coat::Water),
        ("R", Coat::Rose),
        ("Do", Coat::Paint([0.56, 0.27, 0.085])),
    ]
    .map(|(slot, coat)| (slot, SovereignMaterialSettings::from(coat)));
    let walls = [
        ("Cr", plaster(pale(CREAM, 0.0))),
        ("Me", plaster(pale(SUNSET, 0.45))),
        ("Mi", plaster(pale(MINT, 0.30))),
        ("Ad", plaster(pale(ROSE, 0.40))),
    ];
    let openings = [
        ("Glass", window([2, 1])),
        ("ShopGlass", window([3, 1])),
        ("RoomLit", lit_from_dusk(glow(LAMPLIGHT, 1.7))),
        ("RoomDark", finish([0.075, 0.125, 0.165], 0.12, 0.3)),
        ("ShopLit", glow(LAMPLIGHT, 1.4)),
    ];
    coats
        .into_iter()
        .chain(walls)
        .chain(openings)
        .map(|(slot, material)| (slot.to_string(), material))
        .collect()
}
