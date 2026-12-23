//! What the night market's five street buildings are built from (#972): the
//! shapes, openings and signs their rules share (`street_market.cga` and its
//! sisters), read ahead of each building's own, and one palette, so that a
//! street of them is one city that kept building on top of itself.
//!
//! - **Shapes** (`street_market.cga`): a box, a drum, a rod from point to
//!   point, a paper lantern; coolers, pipes in a bundle, beds of green,
//!   washing, a balcony somebody lives on; the end wall, which shows
//!   wherever a neighbour is lower; shops under striped awnings and the
//!   house door between its two lanterns.
//! - **Signs** (`street_signs.cga`, `street_signs_more.cga`): pictures in
//!   neon tube - a bowl of noodles, a carp, a fan, a fox's mask - alone or
//!   two over each other on a blade over the pavement. Never a word.
//! - **On the roof** (`street_market_roof.cga`): a water tank, a hut
//!   somebody lives in, a garden under an umbrella, a mast, a tea house with
//!   a swept roof.
//!
//! **A world draws all copies of a street building from two seeds**
//! (`terrain::derived::streets`), and a weighted choice at the head of the
//! rules falls the same way for one seed whatever the fit. So everything that
//! tells two neighbours apart is a sum over the fit's frontage, depth and
//! storeys, taken by its remainder; the seed only shifts where the sum begins
//! (`Look`).

use std::collections::HashMap;

use crate::catalogue::items::street::lit_from_dusk;
use crate::catalogue::items::util::{finish, glow, window_card};
use crate::pds::{Fp, Fp3, Fp64, SovereignMaterialSettings, SovereignTextureConfig};

use super::coats::{Coat, MINT, WARM, panels, ribbed, tiles};

/// A building's rules: the shared ones, then its own files in turn.
macro_rules! market_rules {
    ($($own:literal),+) => {
        concat!(include_str!("street_market.cga") $(, "\n", include_str!($own))+)
    };
}
pub(super) use market_rules;

/// What every street building of the theme draws round, and what of it a
/// visitor meets as solid.
pub(super) const ROUND: [&str; 2] = ["Disc", "Tube"];
pub(super) const SOLID: [&str; 6] = ["Door", "Pane", "Roof", "Trim", "Tube", "Wall"];

/// A window card this many panes across and up, in dark iron.
fn sash(panes: [u32; 2], width: f32, bar: f64) -> SovereignMaterialSettings {
    let mut card = window_card([0.045, 0.050, 0.056], panes[0], panes[1], 0.10, width);
    card.base_color = Fp3([1.0; 3]);
    card.metallic = Fp(0.0);
    if let SovereignTextureConfig::Window(window) = &mut card.texture {
        window.mullion_thickness = Fp64(bar);
        window.grime_level = Fp64(0.0);
    }
    card
}

/// The market's palette: every slot the shared rules and the buildings' own
/// name.
pub(super) fn materials() -> HashMap<String, SovereignMaterialSettings> {
    let coats = [
        ("Rose", Coat::Rose),
        ("Stone", Coat::Stone),
        ("Petrol", Coat::Petrol),
        ("Enamel", Coat::Enamel),
        ("Iron", Coat::Iron),
        ("Zinc", Coat::Zinc),
        ("Chrome", Coat::Chrome),
        ("Black", Coat::Black),
        ("Red", Coat::Red),
        ("Yellow", Coat::Yellow),
        ("Cream", Coat::Cream),
        ("Frond", Coat::Frond),
        ("Deck", Coat::Gravel),
        ("Magenta", Coat::Magenta),
        ("Cyan", Coat::Cyan),
        ("Acid", Coat::Acid),
        ("Lantern", Coat::Lantern),
    ]
    .map(|(slot, coat)| (slot, SovereignMaterialSettings::from(coat)));
    let walls = [
        ("Mint", tiles(MINT)),
        ("Plum", panels([0.27, 0.090, 0.135])),
        ("Rib", ribbed([0.60, 0.115, 0.055], 0.25)),
        ("RibT", ribbed([0.050, 0.30, 0.30], 0.25)),
        ("RibY", ribbed([0.78, 0.47, 0.055], 0.25)),
    ];
    let openings = [
        ("Glass", sash([2, 2], 0.06, 0.025)),
        ("ShopGlass", sash([3, 1], 0.03, 0.012)),
        ("RoomLit", lit_from_dusk(glow(WARM, 1.9))),
        ("RoomDark", finish([0.050, 0.120, 0.150], 0.10, 0.35)),
        ("ShopLit", glow([1.0, 0.58, 0.26], 1.5)),
    ];
    coats
        .into_iter()
        .chain(walls)
        .chain(openings)
        .map(|(slot, material)| (slot.to_string(), material))
        .collect()
}
