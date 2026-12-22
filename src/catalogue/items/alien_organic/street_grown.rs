//! What the hive's five street buildings are grown from (#972): the shapes
//! and openings their rules share (`street_grown.cga`), read ahead of each
//! building's own, and one palette, so that a street of them is one colony.
//!
//! - **Shapes**: a tube from point to point (`Seg`), a ring of them
//!   (`Ring`), a wing case - a kite of two flattened cones, in one of four
//!   hues (`Case`) - and a chimney in a claw of them (`Chimney`).
//! - **Openings**: a mouth for a door, with lips, teeth and a tongue for a
//!   step (`MouthCol`); round pod windows, a `Window` card with its corners
//!   rounded off, in a ring of flesh (`Bays`) or bare (`Flats`); an apron of
//!   wing cases under a roll of flesh between two storeys (`ApronBand`).
//! - **The roof's back** (`Back`, `RowAt`): a vault along the street, and
//!   rows of wing cases down either side of it.

use std::collections::HashMap;

use crate::catalogue::items::street::{self, Glazing};
use crate::catalogue::items::util::{from_dusk, window_card};
use crate::pds::{
    Fp, Fp3, Fp64, SovereignChitinConfig, SovereignMaterialSettings, SovereignTextureConfig,
};

use super::growth::{
    Veins, brood, creep, faint_lamp, flesh, ivory, lamp, petal, textured, wing_case,
};

/// A building's rules: the shared ones, then its own.
macro_rules! hive_rules {
    ($own:literal) => {
        concat!(include_str!("street_grown.cga"), "\n", include_str!($own))
    };
}
pub(super) use hive_rules;

/// The meshes drawn round, and those a visitor meets as solid. A building
/// lists only what it draws, so the one with a deck under its roof has a
/// list of its own.
pub(super) const ROUND: &[&str] = &["Tube", "Plate", "Door", "Disc", "Roof"];
pub(super) const SOLID: &[&str] = &["Wall", "Door", "Pane", "Roof", "Tube", "Disc"];
pub(super) const SOLID_WITH_DECK: &[&str] =
    &["Wall", "Door", "Pane", "Roof", "Trim", "Tube", "Disc"];

/// `material` at `scale` tiles to a metre: a wall is seen from further off
/// than a limb.
fn at_scale(material: SovereignMaterialSettings, scale: f32) -> SovereignMaterialSettings {
    SovereignMaterialSettings {
        uv_scale: Fp(scale),
        ..material
    }
}

/// A wall of shell: broader plates than a limb's, and duller, for a metal
/// shows what it reflects and a street's wall faces other walls.
fn wall(
    color: [f32; 3],
    deep: [f32; 3],
    scale: f32,
    plates: f64,
    [roughness, metallic, iridescence]: [f32; 3],
    chitin: SovereignChitinConfig,
) -> SovereignMaterialSettings {
    textured(
        roughness,
        metallic,
        scale,
        SovereignTextureConfig::Chitin(SovereignChitinConfig {
            color: Fp3(color),
            color_deep: Fp3(deep),
            gloss_roughness: Fp(roughness),
            metallic: Fp(metallic),
            scale: Fp64(plates),
            iridescence: Fp(iridescence),
            ..chitin
        }),
    )
}

/// A pod's rim: a window card with its corners rounded off as far as they
/// go. The card's colour is its frame's alone, so its base stays white.
pub(super) fn pod_rim(frame: [f32; 3], width: f32, glass: f32) -> SovereignMaterialSettings {
    let mut card = window_card(frame, 1, 1, glass, width);
    card.base_color = Fp3([1.0; 3]);
    card.metallic = Fp(0.1);
    if let SovereignTextureConfig::Window(window) = &mut card.texture {
        window.corner_radius = Fp64(0.4);
        window.grime_level = Fp64(0.1);
    }
    card
}

/// The colony's street palette: every slot the shared rules and the five
/// buildings' own name.
pub(crate) fn materials() -> HashMap<String, SovereignMaterialSettings> {
    const RIM: [f32; 3] = [0.13, 0.10, 0.26];
    let teal = Veins::SEAMS.glow;
    let lit_room = Veins {
        skin: [0.030, 0.22, 0.21],
        scale: 0.75,
        cells: 4.0,
        width: 0.16,
        falloff: 1.3,
        power: 1.5,
        roughness: 0.25,
        ..Veins::SEAMS
    };
    let lit_shop = Veins {
        glow: [0.07, 0.95, 0.86],
        skin: [0.04, 0.40, 0.38],
        scale: 0.55,
        cells: 4.0,
        width: 0.10,
        falloff: 1.2,
        power: 1.1,
        roughness: 0.25,
    };
    let dark_room = SovereignChitinConfig {
        seam_width: Fp64(0.10),
        ..Default::default()
    };
    let teal_wall = SovereignChitinConfig {
        seed: 5,
        ..Default::default()
    };
    // Every slot the openings read is given again below, but for what a
    // later opening might add.
    let mut m = street::opening_materials(Glazing {
        frame: RIM,
        panes: (1, 1),
        room: teal,
        shop: teal,
    });
    let dull = [0.42, 0.35, 0.6];
    m.extend(
        [
            (
                "Skin",
                wall(
                    [0.050, 0.034, 0.125],
                    [0.015, 0.075, 0.090],
                    0.40,
                    4.0,
                    dull,
                    SovereignChitinConfig::default(),
                ),
            ),
            (
                "Skin2",
                wall(
                    [0.030, 0.080, 0.105],
                    [0.040, 0.020, 0.095],
                    0.40,
                    5.0,
                    dull,
                    teal_wall,
                ),
            ),
            ("ShellA", wing_case(0)),
            ("ShellB", wing_case(1)),
            ("ShellC", wing_case(2)),
            ("ShellD", wing_case(3)),
            ("Flesh", flesh()),
            ("Dark", creep()),
            ("Rose", petal()),
            ("Ivory", ivory()),
            ("Seam", at_scale(Veins::SEAMS.material(), 0.55)),
            ("Vein", at_scale(Veins::BROOD.material(), 0.6)),
            ("Light", faint_lamp()),
            ("Lamp", lamp()),
            ("Brood", brood()),
            ("Glass", pod_rim(RIM, 0.10, 0.42)),
            ("ShopGlass", pod_rim(RIM, 0.05, 0.36)),
            ("RoomLit", from_dusk(lit_room.material())),
            (
                "RoomDark",
                wall(
                    [0.030, 0.085, 0.095],
                    [0.012, 0.030, 0.040],
                    0.75,
                    4.0,
                    [0.25, 0.1, 0.5],
                    dark_room,
                ),
            ),
            ("ShopLit", lit_shop.material()),
        ]
        .map(|(slot, material)| (slot.to_string(), material)),
    );
    m
}
