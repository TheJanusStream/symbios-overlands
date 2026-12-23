//! What the farm street's five buildings are built from (#972): the shapes
//! and openings their rules share (`street_boards.cga`), read ahead of each
//! building's own, and one palette. A record keeps 16 KiB of a grammar, so
//! what only some houses have stands in files of its own, read by those: the
//! paints of a house that wears one (`street_paint.cga`), shop windows
//! (`street_shops.cga`), gambrels and the fronts they crown
//! (`street_gables.cga`, `street_crowns.cga`, `street_barns.cga`), cupolas
//! (`street_cupola.cga`), porches (`street_porch.cga`) and what stands about
//! (`street_yard.cga`).
//!
//! - **A big quiet field of one paint** - barn red, buttermilk, indigo, straw
//!   gold, or cedar nobody painted - on boards over a course of fieldstone,
//!   its trim in a second colour and its shutters in a third.
//! - **A gambrel** with its verge boards, a hay beam under its beak, or a
//!   cupola with a cock on it (`Gam`, `Beak`, `Cup`).
//! - **A quilt square** painted on the gable and on the end walls, one of
//!   four patterns (`Q`): the fit picks it, so neighbours differ.
//! - **Quilts on the rails** of the porches (`Bals`), window boxes in flower,
//!   pumpkins, painted churns and sunflowers at the door.
//! - **Pictures** say what a house sells, cut from a board: a tulip, a cow, a
//!   churn, a sheaf, a horseshoe (`Pict`, each house's own).
//!
//! **A world draws all copies of a street building from two seeds**
//! (`terrain::derived::streets`), so everything that tells two neighbours
//! apart is a sum over the fit's frontage, depth and storeys, taken by its
//! remainder. The seed only shifts the paints, by one `Pick` that falls the
//! same way everywhere in a building: so a rule deep in the grammar knows
//! its trim without being told.

use std::collections::HashMap;

use crate::catalogue::items::street::lit_from_dusk;
use crate::catalogue::items::util::{finish, tint, window_card};
use crate::pds::{Fp, Fp3, Fp64, SovereignMaterialSettings, SovereignTextureConfig};

use super::coats::{CEDAR, Coat, GOLD, GREY, INDIGO, MILK, RED, SLATE, shingles, tin};

/// A building's rules: the shared ones, then its own files in turn.
macro_rules! farm_rules {
    ($($own:literal),+) => {
        concat!(include_str!("street_boards.cga") $(, "\n", include_str!($own))+)
    };
}
pub(super) use farm_rules;

/// The meshes the shared rules turn, and the ones a visitor walks into: in
/// the order of their names, as the sanitiser keeps them.
pub(super) const ROUND: &[&str] = &["Disc", "Tube"];
pub(super) const SOLID: &[&str] = &["Disc", "Door", "Pane", "Roof", "Trim", "Tube", "Wall"];

/// A window card this many panes across and up in a buttermilk frame.
fn sash(panes: [u32; 2], width: f32, bar: f64, open: f32) -> SovereignMaterialSettings {
    let mut card = window_card(MILK, panes[0], panes[1], open, width);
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

/// The farm street's palette: every slot the shared rules and the five
/// buildings' own name.
pub(crate) fn materials() -> HashMap<String, SovereignMaterialSettings> {
    let coats = [
        ("Red", Coat::Upright(RED)),
        ("Milk", Coat::Lap(MILK)),
        ("Blue", Coat::Lap(tint(INDIGO, [0.74; 3]))),
        ("Gold", Coat::Upright(tint(GOLD, [0.80; 3]))),
        ("Field", Coat::Fieldstone),
        ("Hay", Coat::Hay),
        ("RedP", Coat::Red),
        ("MilkP", Coat::Milk),
        ("BlueP", Coat::Indigo),
        ("GoldP", Coat::Gold),
        ("Leaf", Coat::Leaf),
        ("Raw", Coat::Grey),
    ]
    .map(|(slot, coat)| (slot, SovereignMaterialSettings::from(coat)));
    let sheets = [
        ("Cedr", shingles(GREY, 0.10, 0.9)),
        ("Shak", shingles(CEDAR, 0.12, 0.9)),
        ("Slat", shingles(SLATE, 1.0, 1.05)),
        ("Tin", tin()),
        ("Glass", sash([2, 3], 0.05, 0.030, 0.12)),
        ("ShopGlass", sash([3, 2], 0.03, 0.016, 0.10)),
        ("Pump", finish([0.780, 0.285, 0.030], 0.6, 0.0)),
        ("RoomDark", finish([0.060, 0.082, 0.098], 0.12, 0.0)),
        ("RoomLit", lit_from_dusk(room([1.0, 0.54, 0.18], 1.9))),
        ("ShopLit", room([1.0, 0.60, 0.26], 1.5)),
    ];
    coats
        .into_iter()
        .chain(sheets)
        .map(|(slot, material)| (slot.to_string(), material))
        .collect()
}
