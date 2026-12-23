//! What the five street buildings of the set are built from (#972): the
//! shapes and openings their rules share (`street_petal.cga` and the files
//! beside it), read ahead of each building's own, and one palette, so that a
//! street of them is one town.
//!
//! - **Timber**: ribs of ash and honey-coloured larch, square in section as
//!   laminated timber is, that rise along a front and bend out under what
//!   they carry (`Stem`).
//! - **Glass**: petals of coloured solar cells, alone (`Pt`), in a fan
//!   (`Fan`) over a door, a gable or a window, or round a disc on a stalk
//!   (`Sun`), and glass houses with plants in them (`Glas`).
//! - **Plants**: cards of many leaves each - a meadow (`Mead`), coral sage
//!   (`Posy`), lavender (`Lav`), ferns that hang (`Drip`) and creepers
//!   (`Vine`) - in rows along what is planted, for in a grammar every card is
//!   drawn by itself.
//! - **Walls** of cream, blush or sage plaster or of larch boards, over
//!   bands of broken tiles.
//!
//! **A world draws all copies of a street building from two seeds**, so what
//! tells two neighbours apart hangs on the fit: the kind of building, its
//! wash and its roof are sums over its frontage, depth and storeys taken by
//! their remainder, and the seed only shifts where the sum begins (`Look`).

use std::collections::HashMap;

use crate::catalogue::items::street::lit_from_dusk;
use crate::catalogue::items::util::{finish, textured};
use crate::pds::{
    Fp, Fp3, Fp64, SovereignBroadleafConfig, SovereignGrassTuftConfig, SovereignMaterialSettings,
    SovereignNeedleConfig, SovereignTextureConfig,
};

use super::coats::{ASH, CORAL, CREAM, Coat, Glass, HONEY, LAMPLIGHT, TURQUOISE, lattice, scales};

/// A building's rules: the shared ones, then its own files in turn.
macro_rules! petal_rules {
    ($($own:literal),+) => {{
        const FILES: &str = concat!(include_str!("street_petal.cga") $(, "\n", include_str!($own))+);
        const RULES: ([u8; FILES.len()], usize) =
            crate::catalogue::items::civic_campus::street_college::squeezed(FILES);
        match std::str::from_utf8(RULES.0.split_at(RULES.1).0) {
            Ok(rules) => rules,
            Err(_) => panic!("the rules are plain text"),
        }
    }};
}
pub(super) use petal_rules;

/// Creepers: 36 leaves to a card, five points each.
fn vine() -> SovereignTextureConfig {
    SovereignTextureConfig::Broadleaf(SovereignBroadleafConfig {
        seed: 5,
        variant_rows: 6,
        variant_cols: 6,
        color_base: Fp3([0.040, 0.125, 0.018]),
        color_edge: Fp3([0.150, 0.310, 0.045]),
        lobe_count: Fp64(5.0),
        lobe_depth: Fp64(0.36),
        fan_angle: Fp64(85.0),
        radius: Fp64(1.0),
        base_notch: Fp64(0.2),
        petiole_length: Fp64(0.02),
        ..Default::default()
    })
}

/// A meadow's edge: four tufts to a card.
fn meadow() -> SovereignTextureConfig {
    SovereignTextureConfig::GrassTuft(SovereignGrassTuftConfig {
        variant_rows: 1,
        variant_cols: 4,
        color_base: Fp3([0.080, 0.180, 0.030]),
        color_tip: Fp3([0.260, 0.430, 0.075]),
        ..Default::default()
    })
}

/// What flowers in spikes among its leaves, `n` tufts side by side: sage,
/// lavender. A tuft's dry blades are its flowers.
fn spikes(n: u32, seed: u32, [tip, flower]: [[f32; 3]; 2]) -> SovereignTextureConfig {
    SovereignTextureConfig::GrassTuft(SovereignGrassTuftConfig {
        seed,
        variant_rows: 1,
        variant_cols: n,
        blade_count: 13,
        color_base: Fp3([0.060, 0.160, 0.030]),
        color_tip: Fp3(tip),
        color_dry: Fp3(flower),
        blade_width: Fp64(0.052),
        blade_taper: Fp64(0.55),
        height_min: Fp64(0.50),
        height_max: Fp64(1.0),
        fan_spread: Fp64(0.40),
        base_spread: Fp64(0.34),
        dry_fraction: Fp64(0.62),
        ..Default::default()
    })
}

/// Ferns that hang from the top of the card, eight fronds side by side.
fn hanging() -> SovereignTextureConfig {
    SovereignTextureConfig::Needle(SovereignNeedleConfig {
        variant_rows: 1,
        variant_cols: 8,
        pair_count: 20,
        color_base: Fp3([0.040, 0.145, 0.020]),
        color_tip: Fp3([0.140, 0.330, 0.045]),
        color_shoot: Fp3([0.10, 0.19, 0.03]),
        needle_angle: Fp64(66.0),
        needle_length: Fp64(0.55),
        needle_width: Fp64(0.03),
        length_taper: Fp64(0.55),
        shoot_length: Fp64(0.97),
        shoot_width: Fp64(0.014),
        normal_strength: Fp(0.7),
        ..Default::default()
    })
}

/// The wall of a room behind a pane, and its light.
fn room(color: [f32; 3], light: f32) -> SovereignMaterialSettings {
    SovereignMaterialSettings {
        base_color: Fp3(color),
        emission_color: Fp3(color),
        emission_strength: Fp(light),
        roughness: Fp(0.9),
        ..Default::default()
    }
}

/// The set's street palette: every slot the shared rules and the five
/// buildings' own name.
pub(crate) fn materials() -> HashMap<String, SovereignMaterialSettings> {
    let coats = [
        ("Cream", Coat::Plaster(CREAM)),
        ("Blush", Coat::Plaster([0.72, 0.36, 0.20])),
        ("Sage", Coat::Plaster([0.42, 0.50, 0.26])),
        ("Larch", Coat::Boards),
        ("Honey", Coat::Honey),
        ("Ash", Coat::Ash),
        ("MosT", Coat::Mosaic(TURQUOISE)),
        ("MosC", Coat::Mosaic(CORAL)),
        ("Turq", Coat::Turquoise),
        ("Amb", Coat::Cells(Glass::Amber)),
        ("Lef", Coat::Cells(Glass::Leaf)),
        ("Sky", Coat::Cells(Glass::Sky)),
        ("Ros", Coat::Cells(Glass::Rose)),
        ("Sod", Coat::Sod),
        ("Bog", Coat::Bog),
    ]
    .map(|(slot, coat)| {
        let mut coat = SovereignMaterialSettings::from(coat);
        if slot == "Sky" {
            // Every other house has shutters of it: after dark the street is
            // to be honey, not blue.
            coat.emission_strength = Fp(0.16);
        }
        (slot, coat)
    });
    let card = |texture| textured(0.85, 0.0, 1.0, texture);
    let coral = [[0.95, 0.42, 0.20], [0.92, 0.12, 0.07]];
    let lilac = [[0.62, 0.45, 0.86], [0.42, 0.22, 0.74]];
    let others = [
        ("Scale", scales([0.035, 0.330, 0.340])),
        ("Glass", lattice(ASH, [2, 3], [0.055, 0.030, 0.0])),
        ("ShopGlass", lattice(HONEY, [3, 1], [0.030, 0.012, 0.0])),
        ("Net", lattice(ASH, [4, 3], [0.022, 0.012, 0.0])),
        ("RoomLit", lit_from_dusk(room(LAMPLIGHT, 1.9))),
        ("RoomDark", finish([0.055, 0.100, 0.110], 0.12, 0.3)),
        ("ShopLit", room([1.0, 0.62, 0.26], 1.5)),
        ("Vine", card(vine())),
        ("Mead", card(meadow())),
        ("Posy", card(spikes(5, 7, coral))),
        ("Drip", card(hanging())),
        ("Lav", card(spikes(3, 11, lilac))),
    ];
    coats
        .into_iter()
        .chain(others)
        .map(|(slot, material)| (slot.to_string(), material))
        .collect()
}
