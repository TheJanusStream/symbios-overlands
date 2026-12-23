//! What other kits borrow from this one's first drawing (#972): the round
//! lantern and forged iron, kept as they were for the pieces that wear
//! them.

use bevy_symbios_texture::metal::MetalStyle;

use crate::catalogue::items::fx::light::{Lamp, lit};
use crate::catalogue::items::util::{tile, tiles_per_metre};
use crate::pds::{
    Fp, Fp3, Fp64, Generator, SovereignMaterialSettings, SovereignMetalConfig,
    SovereignTextureConfig,
};

/// Wrought iron, near-black under its rust.
pub(in crate::catalogue::items) const IRON_BLACK: [f32; 3] = [0.17, 0.17, 0.18];
/// Cast bronze fittings: lantern caps and bases.
const BRONZE_FITTING: [f32; 3] = [0.44, 0.37, 0.21];
/// The amber of a lantern's glass.
const GLASS_AMBER: [f32; 3] = [0.58, 0.42, 0.20];
/// A lantern's flame at close range.
const LAMP_TALLOW: [f32; 3] = [1.0, 0.82, 0.48];
/// Deep amber for larger lit faces: it holds its hue where the pale gold of
/// the flame would go white.
pub(in crate::catalogue::items) const SIGN_AMBER: [f32; 3] = [0.95, 0.50, 0.12];

/// Wrought iron, rusting: the rust is the generator's own channel, for a
/// weathering block on every small fitting costs a record more than it shows.
/// `seed` varies the pattern, so that neighbours do not rust in lockstep.
pub(in crate::catalogue::items) fn iron(color: [f32; 3], seed: u32) -> SovereignMaterialSettings {
    SovereignMaterialSettings {
        base_color: Fp3(color),
        roughness: Fp(0.62),
        metallic: Fp(0.75),
        uv_scale: tiles_per_metre(tile::METAL),
        texture: SovereignTextureConfig::Metal(SovereignMetalConfig {
            seed,
            style: MetalStyle::Brushed,
            color_metal: Fp3(color),
            color_rust: Fp3([0.40, 0.21, 0.10]),
            roughness: Fp64(0.62),
            metallic: Fp(0.75),
            rust_level: Fp64(0.42),
            ..Default::default()
        }),
        ..Default::default()
    }
}

/// Cast bronze gone green, by the same channel.
fn bronze(color: [f32; 3], seed: u32) -> SovereignMaterialSettings {
    SovereignMaterialSettings {
        base_color: Fp3(color),
        roughness: Fp(0.45),
        metallic: Fp(0.8),
        uv_scale: tiles_per_metre(tile::METAL),
        texture: SovereignTextureConfig::Metal(SovereignMetalConfig {
            seed,
            style: MetalStyle::Brushed,
            color_metal: Fp3(color),
            color_rust: Fp3([0.16, 0.38, 0.30]),
            // A cast barrel has no rolled-plate seams to show.
            seam_count: Fp64(1.0),
            roughness: Fp64(0.45),
            metallic: Fp(0.8),
            // Higher than iron's, because here the channel is doing the
            // patina's work rather than corrosion's.
            rust_level: Fp64(0.5),
            ..Default::default()
        }),
        ..Default::default()
    }
}

/// How strongly a lit [`lantern`]'s glass glows.
const LIT_GLASS_GLOW: f32 = 1.2;

/// A lit [`lantern`]'s glass: tinted amber, smooth and without a texture (a
/// window card's panes are masked away and show what the solid was hiding,
/// #972 lesson 1), glowing with its flame's colour (#1927) at a strength that
/// holds a hue on a face the size of the drum rather than blooming it white -
/// so its light, read from this glow, is the flame's.
fn lit_glass() -> SovereignMaterialSettings {
    SovereignMaterialSettings {
        base_color: Fp3(GLASS_AMBER),
        emission_color: Fp3(LAMP_TALLOW),
        emission_strength: Fp(LIT_GLASS_GLOW),
        roughness: Fp(0.18),
        metallic: Fp(0.15),
        uv_scale: Fp(1.0),
        texture: SovereignTextureConfig::None,
        ..Default::default()
    }
}

/// How high a [`lantern`]'s flame is taken to hang over what it lights (m),
/// for its light's reach (#1923): about where a bracket or a hook holds one,
/// so it lights a pool under it and the wall it hangs on.
const LANTERN_OVER_M: f32 = 2.0;

/// A round lantern, `h` high over all: a bronze-capped glazed drum with a
/// flame inside it. Its glass glows and carries a flickering light (#1923,
/// #1927), for the glass is opaque and hides the flame.
pub(in crate::catalogue::items) fn lantern(at: [f32; 3], h: f32, seed: u32) -> Generator {
    use crate::catalogue::items::util::{
        cylinder_tapered, glow, id_quat, nest, prim, quat_x, solid, sphere, torus,
    };
    let r = h * 0.34;
    let flame = prim(
        sphere(r * 0.42, 3, glow(LAMP_TALLOW, 3.2)),
        [at[0], at[1] - h * 0.05, at[2]],
        id_quat(),
    );
    let drum = lit(
        prim(
            cylinder_tapered(r, h * 0.62, 10, 0.12, lit_glass()),
            at,
            id_quat(),
        ),
        Lamp::Flame {
            over: LANTERN_OVER_M,
        },
    );
    nest(
        drum,
        vec![
            // Flame, well inside the glass.
            flame,
            // Bronze cap, flared so rain runs off it.
            prim(
                solid(cylinder_tapered(
                    r * 1.25,
                    h * 0.16,
                    10,
                    0.5,
                    bronze(BRONZE_FITTING, seed),
                )),
                [at[0], at[1] + h * 0.39, at[2]],
                id_quat(),
            ),
            prim(
                solid(cylinder_tapered(
                    r * 1.2,
                    h * 0.1,
                    10,
                    0.0,
                    bronze(BRONZE_FITTING, seed ^ 0x11),
                )),
                [at[0], at[1] - h * 0.36, at[2]],
                id_quat(),
            ),
            // Suspension ring - a leaf prim, so its quarter turn carries
            // nothing with it (#972 lesson 22).
            prim(
                torus(0.015, r * 0.45, iron(IRON_BLACK, seed ^ 0x22)),
                [at[0], at[1] + h * 0.5, at[2]],
                quat_x(std::f32::consts::FRAC_PI_2),
            ),
        ],
    )
}
