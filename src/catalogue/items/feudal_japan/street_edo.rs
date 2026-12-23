//! What the Edo town's five street buildings are built from (#972): the
//! shapes their rules share, read ahead of each building's own, and one
//! palette, so that a street of them is one town.
//!
//! - **Eaves** (`street_edo.cga`): strips of tile on a slope that hangs in a
//!   curve and lifts towards the corners, a white board and round tile ends
//!   along its edge (`Hood`, `Pent`).
//! - **Walls and openings** (the same file): posts and beams of dark cedar,
//!   paper windows (`Win`) with bamboo blinds, close bars before a home's
//!   (`KoshiHead`), a door up a step with paper in its leaves, a balcony
//!   with a red railing.
//! - **Roofs and shops** (`street_shops.cga`, left out of the farmhouse,
//!   which has neither): a slope with its verges and a ridge in four courses
//!   between finned tails (`RoofFront`), a gable to the street, cusped or
//!   hanging, with a round crest and a gilt pendant (`Gable`), a shop's bay
//!   under dyed cloths (`ShopBay`), a paper lantern (`Lamp`).

use std::collections::HashMap;

use crate::catalogue::items::util::{finish, quarter_turn, window_card};
use crate::pds::{
    Fp, Fp3, Fp64, SovereignCorrugatedConfig, SovereignMaterialSettings, SovereignTextureConfig,
};

use super::coats::Coat;

/// A row building's rules: the shared ones, then its own.
macro_rules! edo_rules {
    ($own:literal) => {
        concat!(
            include_str!("street_edo.cga"),
            "\n",
            include_str!("street_shops.cga"),
            "\n",
            include_str!($own)
        )
    };
}
pub(super) use edo_rules;

/// Ribs of round tiles, the ditches between them near black: a street has
/// too many eaves for ribs of their own.
fn ribbed() -> SovereignMaterialSettings {
    let ribs = 8.0;
    SovereignMaterialSettings {
        // The texture alone comes out a paler blue than the pieces' tiles.
        base_color: Fp3([0.42, 0.52, 0.72]),
        roughness: Fp(0.9),
        metallic: Fp(0.0),
        uv_scale: Fp(1.0 / (0.30 * ribs)),
        texture: SovereignTextureConfig::Corrugated(SovereignCorrugatedConfig {
            ridges: Fp64(f64::from(ribs)),
            ridge_depth: Fp64(0.8),
            color_metal: Fp3([0.036, 0.060, 0.122]),
            color_rust: Fp3([0.006, 0.011, 0.026]),
            rust_level: Fp64(1.0),
            roughness: Fp64(0.92),
            metallic: Fp(0.0),
            normal_strength: Fp(2.4),
            ..Default::default()
        }),
        ..Default::default()
    }
}

/// A window of paper: a card whose frame is dark cedar, its panes open to
/// what [`paper`] lies behind them.
fn screen(panes: [u32; 2], width: f32) -> SovereignMaterialSettings {
    const CEDAR: [f32; 3] = [0.085, 0.048, 0.030];
    let mut card = window_card(CEDAR, panes[0], panes[1], 0.05, width);
    card.base_color = Fp3([1.0; 3]);
    card.roughness = Fp(0.8);
    card.metallic = Fp(0.0);
    if let SovereignTextureConfig::Window(window) = &mut card.texture {
        window.mullion_thickness = Fp64(0.018);
        window.corner_radius = Fp64(0.0);
        window.grime_level = Fp64(0.0);
    }
    card
}

/// The paper behind a window's bars, `light` strong.
fn paper(color: [f32; 3], light: f32) -> SovereignMaterialSettings {
    SovereignMaterialSettings {
        base_color: Fp3(color),
        emission_color: Fp3([1.0, 0.60, 0.24]),
        emission_strength: Fp(light),
        roughness: Fp(0.9),
        ..Default::default()
    }
}

/// The town's street palette: every slot the shared rules and the five
/// buildings' own name.
pub(crate) fn materials() -> HashMap<String, SovereignMaterialSettings> {
    let coats = [
        ("White", Coat::White),
        ("Earth", Coat::Earth),
        ("RedEarth", Coat::RedEarth),
        ("Frame", Coat::CedarPlain),
        ("Board", Coat::HinokiPlain),
        ("Boards", Coat::CedarStaves(0.24)),
        ("Deck", Coat::Silver(0.2)),
        ("Stone", Coat::Stone),
        ("Namako", Coat::Namako),
        ("Rib", Coat::Tile),
        ("TileEnd", Coat::TileEnd),
        ("Red", Coat::Vermilion),
        ("Black", Coat::Black),
        ("Gold", Coat::Gold),
        ("Reed", Coat::Bamboo),
        ("Indigo", Coat::Indigo),
        ("Madder", Coat::Madder),
        ("Undyed", Coat::Undyed),
        ("Paper", Coat::Paper),
        ("Lantern", Coat::Lantern),
        ("Thatch", Coat::Thatch),
        ("StrawEdge", Coat::ThatchEdge),
    ]
    .map(|(slot, coat)| (slot, SovereignMaterialSettings::from(coat)));
    let lit = SovereignMaterialSettings {
        dusk_to_dawn: true,
        ..paper([0.62, 0.55, 0.40], 1.6)
    };
    let more = [
        ("Tile", ribbed()),
        // The same where the slope runs along the wall.
        ("TileZ", quarter_turn(ribbed())),
        ("Soot", finish([0.060, 0.062, 0.072], 0.55, 0.0)),
        ("Glass", screen([5, 4], 0.03)),
        ("ShopGlass", screen([4, 1], 0.025)),
        ("RoomLit", lit),
        ("RoomDark", paper([0.50, 0.46, 0.36], 0.0)),
        ("ShopLit", paper([0.80, 0.52, 0.26], 1.3)),
    ];
    coats
        .into_iter()
        .chain(more)
        .map(|(slot, material)| (slot.to_string(), material))
        .collect()
}
