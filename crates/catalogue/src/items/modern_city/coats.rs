//! What the great city is finished in (#972): one palette for every piece of
//! the kit, so that a street of them reads as one town.
//!
//! The city is the one its architects left in 1931. Buff brick and limestone
//! carry it; bronze gone green is the second colour, fluted between the
//! windows and seamed on the roofs; gilding sits on the crowns alone, and
//! taxi yellow on what moves. Terracotta, brownstone and cream cast iron are
//! the older houses' own. Glass mirrors the sky by day; a room behind it is
//! lit from dusk.
//!
//! A surface with a texture leaves its base colour white and lets the
//! texture carry the colour, for a base colour multiplies its texture.

use bevy_symbios_texture::encaustic::EncausticPattern;
use bevy_symbios_texture::foliage::FoliageConfig;
use bevy_symbios_texture::metal::MetalStyle;

use crate::items::street::lit_from_dusk;
use crate::items::util::{finish, glow, leafage, textured, tint};
use crate::pds::{
    Fp, Fp3, Fp64, SovereignAshlarConfig, SovereignBrickConfig, SovereignConcreteConfig,
    SovereignCorrugatedConfig, SovereignCreviceDirt, SovereignEncausticConfig,
    SovereignGravelConfig, SovereignMaterialSettings, SovereignMetalConfig, SovereignPaversConfig,
    SovereignPlankConfig, SovereignRoofTileConfig, SovereignTextureConfig,
    SovereignWeatheringConfig,
};

/// The warm light of a room, a globe or a marquee.
pub(super) const WARM: [f32; 3] = [1.0, 0.56, 0.20];

/// The colours the street's own palette is mixed from too.
pub(super) const BUFF: [f32; 3] = [0.66, 0.46, 0.235];
pub(super) const TERRACOTTA: [f32; 3] = [0.46, 0.145, 0.065];
pub(super) const BROWNSTONE: [f32; 3] = [0.27, 0.125, 0.075];
pub(super) const COMMON: [f32; 3] = [0.36, 0.215, 0.140];
pub(super) const LIMESTONE: [f32; 3] = [0.76, 0.66, 0.49];
pub(super) const IVORY: [f32; 3] = [0.80, 0.70, 0.51];
pub(super) const BRONZE_GREEN: [f32; 3] = [0.055, 0.255, 0.185];
pub(super) const PATINA: [f32; 3] = [0.036, 0.128, 0.100];

/// The lime of a brick wall's joints.
const JOINT: [f32; 3] = [0.55, 0.45, 0.33];

/// What a part is finished in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Coat {
    /// Brownstone, and limestone in dressed blocks.
    Brownstone,
    Limestone,
    /// Limestone where a part is too small to show its joints.
    Stone,
    /// Cast iron and render, painted ivory.
    Ivory,
    /// Bronze gone green: plain, fluted between two windows, and seamed on a
    /// roof.
    Bronze,
    Fluted,
    Copper,
    /// Bronze still brown where hands polish it.
    Brass,
    Gilt,
    /// Stainless steel, as the crowns of 1931 have it.
    Steel,
    /// Iron painted a green that is nearly black.
    Iron,
    /// Glass that mirrors the sky, and the dark behind an opening.
    Sky,
    Dark,
    /// A room behind its glass, lit from dusk; a globe that burns at every
    /// hour.
    Room,
    Lamp,
    /// Paint: taxi yellow, awning red, signal green, enamel black.
    Taxi,
    Red,
    Green,
    Black,
    Cream,
    /// Cedar in staves this wide, and planed wood where it is small.
    Cedar(f32),
    Wood,
    /// Underfoot: a pavement's flags, plain concrete, a road.
    Flags,
    Concrete,
    Asphalt,
    Zinc,
    Leaf,
    Rubber,
    /// A pigeon, a tin bin; and washed blue.
    Dove,
    Tin,
    Blue,
}

impl From<Coat> for SovereignMaterialSettings {
    fn from(coat: Coat) -> Self {
        match coat {
            Coat::Brownstone => blocks(BROWNSTONE, [0.12, 0.055, 0.035]),
            Coat::Limestone => blocks(LIMESTONE, [0.50, 0.41, 0.29]),
            Coat::Stone => finish([0.74, 0.65, 0.49], 0.8, 0.0),
            Coat::Ivory => finish(IVORY, 0.45, 0.0),
            Coat::Bronze => finish(BRONZE_GREEN, 0.5, 0.35),
            Coat::Fluted => fluted(tint(BRONZE_GREEN, [0.5; 3]), 0.075),
            Coat::Copper => seamed(PATINA),
            Coat::Brass => finish([0.62, 0.34, 0.11], 0.35, 0.7),
            Coat::Gilt => finish([1.0, 0.66, 0.20], 0.30, 0.62),
            Coat::Steel => finish([0.72, 0.76, 0.80], 0.24, 0.72),
            Coat::Iron => finish([0.028, 0.048, 0.040], 0.55, 0.3),
            Coat::Sky => finish([0.13, 0.30, 0.44], 0.08, 0.45),
            Coat::Dark => finish([0.020, 0.024, 0.028], 0.9, 0.0),
            Coat::Room => lit_from_dusk(glow(WARM, 1.5)),
            Coat::Lamp => glow(WARM, 1.7),
            Coat::Taxi => finish([0.95, 0.60, 0.020], 0.3, 0.0),
            Coat::Red => finish([0.50, 0.040, 0.030], 0.6, 0.0),
            Coat::Green => finish([0.030, 0.20, 0.11], 0.45, 0.0),
            Coat::Black => finish([0.018, 0.018, 0.020], 0.30, 0.0),
            Coat::Cream => finish([0.84, 0.74, 0.55], 0.6, 0.0),
            Coat::Cedar(width) => cedar(width),
            Coat::Wood => finish([0.26, 0.125, 0.052], 0.6, 0.0),
            Coat::Flags => flags(),
            Coat::Concrete => concrete([0.52, 0.48, 0.41]),
            Coat::Asphalt => finish([0.27, 0.25, 0.22], 0.95, 0.0),
            Coat::Zinc => seamed([0.150, 0.170, 0.190]),
            Coat::Leaf => leaves(),
            Coat::Dove => finish([0.26, 0.29, 0.34], 0.6, 0.1),
            Coat::Tin => finish([0.40, 0.43, 0.45], 0.5, 0.5),
            Coat::Blue => finish([0.09, 0.22, 0.42], 0.7, 0.0),
            Coat::Rubber => finish([0.020, 0.020, 0.022], 0.9, 0.0),
        }
    }
}

/// Bricks laid flat in a running bond, 0.24 m long with their joint.
pub(super) fn brickwork(color: [f32; 3]) -> SovereignMaterialSettings {
    textured(
        0.88,
        0.0,
        1.0 / 0.96,
        SovereignTextureConfig::Brick(SovereignBrickConfig {
            scale: Fp64(12.0),
            aspect_ratio: Fp64(1.0 / 3.0),
            row_offset: Fp64(0.5),
            cell_variance: Fp64(0.10),
            mortar_size: Fp64(0.06),
            color_brick: Fp3(color),
            // A joint only a shade off its brick: a stronger one shows from
            // across a street as a pattern of its own.
            color_mortar: Fp3(std::array::from_fn(|i| 0.72 * color[i] + 0.28 * JOINT[i])),
            normal_strength: Fp(2.0),
            ..Default::default()
        }),
    )
}

/// Dressed blocks 0.45 m high in courses.
pub(super) fn blocks(color: [f32; 3], joint: [f32; 3]) -> SovereignMaterialSettings {
    textured(
        0.82,
        0.0,
        1.0 / 1.8,
        SovereignTextureConfig::Ashlar(SovereignAshlarConfig {
            rows: 4,
            cols: 2,
            color_stone: Fp3(color),
            color_mortar: Fp3(joint),
            cell_variance: Fp64(0.09),
            mortar_size: Fp64(0.016),
            chisel_depth: Fp64(0.12),
            bevel: Fp64(0.4),
            normal_strength: Fp(2.2),
            ..Default::default()
        }),
    )
}

/// Sheet bronze pressed in flutes, each this wide, upright on a wall.
pub(super) fn fluted(color: [f32; 3], width: f32) -> SovereignMaterialSettings {
    const RIDGES: f32 = 8.0;
    textured(
        0.9,
        0.3,
        1.0 / (width * RIDGES),
        SovereignTextureConfig::Corrugated(SovereignCorrugatedConfig {
            ridges: Fp64(RIDGES.into()),
            ridge_depth: Fp64(0.9),
            roughness: Fp64(0.5),
            metallic: Fp(0.3),
            rust_level: Fp64(0.0),
            color_metal: Fp3(color),
            color_rust: Fp3(tint(color, [1.5, 1.3, 1.3])),
            normal_strength: Fp(4.0),
            ..Default::default()
        }),
    )
}

/// Sheet copper or zinc in pans 0.6 m wide, down a roof. The grime along the
/// seams draws them in the shade too, where a street front mostly is. And the
/// metal is as dull as it gets: under a low sun anything smoother lights the
/// roofs of a whole street like lamps.
pub(super) fn seamed(color: [f32; 3]) -> SovereignMaterialSettings {
    let mut pans = textured(
        1.0,
        0.1,
        1.0 / 3.6,
        SovereignTextureConfig::Metal(SovereignMetalConfig {
            style: MetalStyle::StandingSeam,
            seam_count: Fp64(6.0),
            seam_sharpness: Fp64(6.0),
            roughness: Fp64(1.0),
            metallic: Fp(0.1),
            rust_level: Fp64(0.5),
            color_metal: Fp3(color),
            color_rust: Fp3(tint(color, [1.45, 1.3, 1.3])),
            weathering: SovereignWeatheringConfig {
                crevice_dirt: SovereignCreviceDirt {
                    amount: Fp(1.0),
                    color: Fp3(tint(color, [0.25; 3])),
                    gravity: Fp(0.0),
                    ..Default::default()
                },
                ..Default::default()
            },
            normal_strength: Fp(2.0),
            ..Default::default()
        }),
    );
    pans.uv_rotation = Fp(90.0);
    pans
}

/// Clay tiles. Their relief is kept low, for a low sun makes a steep one
/// glitter; the shadow under each course is painted in instead.
pub(super) fn roof_tiles(color: [f32; 3]) -> SovereignMaterialSettings {
    textured(
        1.0,
        0.0,
        0.36,
        SovereignTextureConfig::RoofTile(SovereignRoofTileConfig {
            columns: Fp64(9.0),
            courses: Fp64(8.0),
            barrel: Fp64(0.45),
            cell_variance: Fp64(0.3),
            moss_level: Fp64(0.02),
            color_tile: Fp3(color),
            color_shadow: Fp3(tint(color, [0.25; 3])),
            normal_strength: Fp(1.2),
            ..Default::default()
        }),
    )
}

/// The gravel of a flat roof: pale enough that a roof seen from above is a
/// floor, not a hole.
pub(super) fn gravel(color: [f32; 3]) -> SovereignMaterialSettings {
    textured(
        0.95,
        0.0,
        0.45,
        SovereignTextureConfig::Gravel(SovereignGravelConfig {
            scale: Fp64(26.0),
            color_stone: Fp3(color),
            color_dark: Fp3(tint(color, [0.62; 3])),
            color_fines: Fp3(tint(color, [0.80; 3])),
            normal_strength: Fp(1.5),
            ..Default::default()
        }),
    )
}

/// Floor tiles 0.3 m wide, light and dark by turns.
pub(super) fn chequer(light: [f32; 3], dark: [f32; 3]) -> SovereignMaterialSettings {
    textured(
        0.45,
        0.0,
        1.0 / 1.2,
        SovereignTextureConfig::Encaustic(SovereignEncausticConfig {
            scale: Fp64(4.0),
            pattern: EncausticPattern::Checkerboard,
            grout_width: Fp64(0.015),
            color_a: Fp3(light),
            color_b: Fp3(dark),
            color_grout: Fp3(tint(light, [0.45; 3])),
            ..Default::default()
        }),
    )
}

fn flags() -> SovereignMaterialSettings {
    textured(
        0.85,
        0.0,
        0.42,
        SovereignTextureConfig::Pavers(SovereignPaversConfig {
            scale: Fp64(3.0),
            grout_width: Fp64(0.03),
            cell_variance: Fp64(0.08),
            color_stone: Fp3([0.54, 0.48, 0.38]),
            color_grout: Fp3([0.27, 0.23, 0.18]),
            normal_strength: Fp(2.0),
            ..Default::default()
        }),
    )
}

pub(super) fn concrete(color: [f32; 3]) -> SovereignMaterialSettings {
    textured(
        0.9,
        0.0,
        0.42,
        SovereignTextureConfig::Concrete(SovereignConcreteConfig {
            color_base: Fp3(color),
            color_pit: Fp3(tint(color, [0.7; 3])),
            formwork_lines: Fp64(3.0),
            formwork_depth: Fp64(0.06),
            ..Default::default()
        }),
    )
}

/// Cedar staves, upright, each this wide: a tank on a roof.
fn cedar(width: f32) -> SovereignMaterialSettings {
    const STAVES: f32 = 4.0;
    const RED: [f32; 3] = [0.34, 0.165, 0.070];
    let mut staves = textured(
        0.85,
        0.0,
        1.0 / (width * STAVES),
        SovereignTextureConfig::Plank(SovereignPlankConfig {
            plank_count: Fp64(STAVES.into()),
            stagger: Fp64(0.0),
            knot_density: Fp64(0.1),
            color_wood_light: Fp3(tint(RED, [1.25, 1.2, 1.15])),
            color_wood_dark: Fp3(tint(RED, [0.6; 3])),
            ..Default::default()
        }),
    );
    staves.uv_rotation = Fp(90.0);
    staves
}

/// Ivy, box and geranium leaves: whatever grows on a roof or up a wall.
pub(super) fn leaves() -> SovereignMaterialSettings {
    leafage(
        FoliageConfig::default(),
        0.06,
        [
            [0.010, 0.028, 0.010],
            [0.062, 0.158, 0.040],
            [0.135, 0.235, 0.055],
        ],
    )
}

/// Ivy on a wall: five-pointed leaves of a hand's breadth that hang.
pub(super) fn creeper(color: [f32; 3]) -> SovereignMaterialSettings {
    leafage(
        FoliageConfig::ivy(),
        0.12,
        [tint(color, [0.2; 3]), color, tint(color, [1.8, 1.5, 1.5])],
    )
}
