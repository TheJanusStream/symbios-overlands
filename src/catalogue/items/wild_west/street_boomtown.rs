//! What the boomtown's five street buildings are built from (#972): the
//! shapes and openings their rules share (`street_boomtown.cga`), read ahead
//! of each building's own, and one palette. A record keeps 16 KiB of a
//! grammar, so the crowns and porches (`street_front.cga`) and the outside
//! stair (`street_stair.cga`) are read only by the houses that have them.
//!
//! - **The front** is everything: lap siding in one of five paints, its trim
//!   in a second and its brackets in a third, under a crown that hides the
//!   roof - stepped, scalloped, a sunburst, a great bow, a gable (`Crown`).
//! - **Porches and galleries** stand on turned posts with sawn brackets
//!   (`Row`), over a boardwalk (`Walk`).
//! - **Pictures** say what a house sells, cut from a sheet: a boot, a cup, a
//!   golden bull, a mortar, a horseshoe, a hat (`Pic`).
//! - **Behind the front** it is honest raw boards: the end walls with a
//!   picture painted on them, the back with its outside stair (`Esc`), and
//!   the gable of tin or shakes that the crown hides (`Gable`).
//!
//! **A world draws all copies of a street building from two seeds**
//! (`terrain::derived::streets`), so everything that tells two neighbours
//! apart is a sum over the fit's frontage, depth and storeys, taken by its
//! remainder. The seed only shifts the paints, by one `Pick` that falls the
//! same way everywhere in a building: so a rule deep in the grammar knows
//! its trim without being told.

use std::collections::HashMap;

use crate::catalogue::items::street::{OPENINGS, lit_from_dusk, statements};
use crate::catalogue::items::util::window_card;
use crate::pds::{
    Fp, Fp3, Fp64, Generator, GeneratorKind, SovereignMaterialSettings, SovereignTextureConfig,
};

use super::coats::{
    CREAM, Coat, MUSTARD, OXBLOOD, SAGE, TURQUOISE, boards, field_stone, seamed, shingles, siding,
};

/// A building's rules: the shared ones, then its own files in turn.
macro_rules! boomtown_rules {
    ($($own:literal),+) => {
        concat!(include_str!("street_boomtown.cga") $(, "\n", include_str!($own))+)
    };
}
pub(super) use boomtown_rules;

/// Raw boards the sun has had for ten years: darker than the trim's silver, for a
/// whole end wall of them would outshine the paint.
const BARE: [f32; 3] = [0.215, 0.168, 0.120];

/// The meshes the shared rules turn, and the ones a visitor walks into: in
/// the order of their names, as the sanitiser keeps them.
pub(super) const ROUND: &[&str] = &["Disc", "Tube"];
pub(super) const SOLID: &[&str] = &[
    "Disc", "Door", "Pane", "Rail", "Roof", "Trim", "Tube", "Wall",
];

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

/// The boomtown's street palette: every slot the shared rules and the five
/// buildings' own name.
pub(crate) fn materials() -> HashMap<String, SovereignMaterialSettings> {
    let walls = [
        ("Turq", siding(TURQUOISE)),
        ("Must", siding(MUSTARD)),
        ("Oxbl", siding(OXBLOOD)),
        ("Sage", siding(SAGE)),
        ("Crea", siding(CREAM)),
        ("Raw", boards(BARE, 0.2)),
        ("Shake", shingles([0.265, 0.195, 0.130], 0.15, 0.8)),
        ("Scale", shingles([0.330, 0.085, 0.050], 1.0, 1.0)),
        ("Tin", seamed([0.230, 0.160, 0.120])),
        ("Field", field_stone()),
    ];
    let paints = [
        ("Pale", Coat::Cream),
        ("Red", Coat::Oxblood),
        ("Blue", Coat::Turquoise),
        ("Gold", Coat::Mustard),
        ("Gilt", Coat::Gilt),
        ("Iron", Coat::Iron),
        ("Leaf", Coat::CactusFlat),
        ("Hay", Coat::Straw),
    ]
    .map(|(slot, coat)| (slot, SovereignMaterialSettings::from(coat)));
    let openings = [
        ("Glass", sash(CREAM, [2, 2], 0.06, 0.035, 0.12)),
        ("ShopGlass", sash(CREAM, [3, 1], 0.03, 0.014, 0.10)),
        ("Bars", sash(CREAM, [13, 1], 0.05, 0.022, 0.0)),
        ("RoomLit", lit_from_dusk(room([1.0, 0.52, 0.16], 1.9))),
        ("RoomDark", Coat::Bottle([0.085, 0.120, 0.130]).into()),
        ("ShopLit", room([1.0, 0.58, 0.24], 1.5)),
    ];
    walls
        .into_iter()
        .chain(paints)
        .chain(openings)
        .map(|(slot, material)| (slot.to_string(), material))
        .collect()
}

/// `rules` raised on a lot of `[frontage, depth]`, its middle over the
/// origin and its front to -Z, as one part: so the kit's own houses are
/// framed by the carpenters of its streets, at the cost of their rules. The
/// rules start at `Lot`, whose origin is the lot's corner; along a front
/// face x runs from +X to -X.
pub(super) fn raised(rules: &str, [frontage, depth]: [f32; 2], seed: u64) -> Generator {
    let grammar_source = statements(rules)
        .into_iter()
        .chain(OPENINGS.iter().map(|rule| rule.to_string()))
        .collect::<Vec<_>>()
        .join("\n");
    let mut palette = materials();
    palette.retain(|slot, _| grammar_source.contains(&format!("Mat(\"{slot}\"")));
    let drawn = |meshes: &[&str]| {
        meshes
            .iter()
            .filter(|mesh| grammar_source.contains(&format!("I(\"{mesh}\")")))
            .map(|mesh| mesh.to_string())
            .collect()
    };
    let (round_meshes, solid_meshes) = (drawn(ROUND), drawn(SOLID));
    let mut building = Generator::from_kind(GeneratorKind::Shape {
        grammar_source,
        root_rule: "Lot".to_string(),
        footprint: Fp3([frontage, 0.0, depth]),
        seed,
        materials: palette,
        round_meshes,
        solid_meshes,
    });
    building.transform.translation = Fp3([-frontage / 2.0, 0.0, -depth / 2.0]);
    building
}
