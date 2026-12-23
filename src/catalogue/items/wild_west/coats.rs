//! What the boomtown is finished in (#972): one palette for every piece of
//! the kit, a show poster's of 1885 that has hung in the sun.
//!
//! The street side is painted: faded turquoise, mustard, oxblood, cream and
//! sage, and gilt for the pictures over the doors. Behind the front the
//! boards are raw and have gone silver. The land comes in with red
//! sandstone, cactus and its flowers. Only lamps glow, and rooms from dusk.
//!
//! A surface with a texture leaves its base colour white and lets the
//! texture carry the colour, for a base colour multiplies its texture. A
//! part of its own stores its material whole, so what is small wears a flat
//! paint and only broad surfaces a texture.

use bevy_symbios_texture::metal::MetalStyle;

use crate::catalogue::items::street::lit_from_dusk;
use crate::catalogue::items::util::{
    finish, glow, quarter_turn, textured, tile, tiles_per_metre, tint,
};
use crate::pds::{
    Fp, Fp3, Fp64, SovereignAshlarConfig, SovereignCactusSkinConfig, SovereignCorrugatedConfig,
    SovereignDryStoneConfig, SovereignFabricConfig, SovereignGroundConfig,
    SovereignMaterialSettings, SovereignMetalConfig, SovereignPlankConfig, SovereignRockConfig,
    SovereignShingleConfig, SovereignStainedGlassConfig, SovereignTextureConfig,
};

/// The poster's five paints.
pub(super) const TURQUOISE: [f32; 3] = [0.115, 0.400, 0.380];
pub(super) const MUSTARD: [f32; 3] = [0.740, 0.410, 0.075];
pub(super) const OXBLOOD: [f32; 3] = [0.370, 0.045, 0.030];
pub(super) const CREAM: [f32; 3] = [0.860, 0.740, 0.520];
pub(super) const SAGE: [f32; 3] = [0.330, 0.420, 0.235];
/// Boards that never saw paint, and the same after thirty summers.
pub(super) const RAW: [f32; 3] = [0.480, 0.340, 0.205];
pub(super) const SILVER: [f32; 3] = [0.420, 0.370, 0.300];
/// A lamp's flame through its glass.
pub(super) const LAMPLIGHT: [f32; 3] = [1.0, 0.46, 0.10];
/// The land.
const SANDSTONE: [f32; 3] = [0.580, 0.230, 0.110];
const CACTUS: [f32; 3] = [0.120, 0.270, 0.115];

/// What a part is finished in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::catalogue::items) enum Coat {
    /// Flat paint: posts, brackets, trim.
    Turquoise,
    Mustard,
    Oxblood,
    Cream,
    Sage,
    /// The church's two, which stand in the plains and the suburbs as well.
    White,
    Pine,
    /// Lap siding in one of the paints, its boards lying along X.
    Siding([f32; 3]),
    /// Sawn wood: plain, in boards this wide along X, and on end.
    Raw,
    Silver,
    Boards(f32),
    Upright(f32),
    /// Staves on end in one of the paints.
    Staves([f32; 3]),
    /// The same gone silver.
    OldBoards(f32),
    OldUpright(f32),
    /// Dark wood oiled by hands, and a tree's bark.
    Walnut,
    Bark,
    /// Split cedar on roofs, and shingles cut to scales in a colour.
    Shakes,
    Scales([f32; 3]),
    /// Ribbed tin on roofs, and the same rusting away.
    Tin,
    RustyTin,
    /// Metal: gilt, brass, cast iron, bright iron, zinc pails.
    Gilt,
    Brass,
    Iron,
    Steel,
    Zinc,
    /// Cloth and hides.
    Canvas,
    Burlap,
    RedCloth,
    BlueCloth,
    Rope,
    Leather,
    Saddle,
    Bone,
    Horn,
    /// Glass: a lamp's, lit; a church's, in many tints and in one; a room's
    /// light from dusk.
    Lamp,
    Stained,
    Pane([f32; 3]),
    Candlelit,
    Bottle([f32; 3]),
    /// The dark of an opening.
    Dark,
    /// The land: living rock, dressed blocks and field stone of it, dust.
    Rock,
    RockFlat,
    PaleRock,
    Blocks,
    FieldStone,
    Dust,
    Water,
    /// What grows on it.
    Cactus,
    CactusFlat,
    Agave,
    Straw,
    Pink,
    Yellow,
    /// Beasts: a crow's feathers, a burro's coat and muzzle.
    Feather,
    Burro,
    Muzzle,
    Red,
}

impl From<Coat> for SovereignMaterialSettings {
    fn from(coat: Coat) -> Self {
        match coat {
            Coat::Turquoise => finish(TURQUOISE, 0.75, 0.0),
            Coat::Mustard => finish(MUSTARD, 0.75, 0.0),
            Coat::Oxblood => finish(OXBLOOD, 0.75, 0.0),
            Coat::Cream => finish(CREAM, 0.8, 0.0),
            Coat::Sage => finish(SAGE, 0.75, 0.0),
            Coat::White => finish([0.880, 0.865, 0.810], 0.75, 0.0),
            Coat::Pine => finish([0.060, 0.165, 0.145], 0.7, 0.0),
            Coat::Siding(paint) => siding(paint),
            Coat::Raw => finish(RAW, 0.88, 0.0),
            Coat::Silver => finish(SILVER, 0.92, 0.0),
            Coat::Boards(width) => boards(RAW, width),
            Coat::Upright(width) => quarter_turn(boards(RAW, width)),
            Coat::Staves(paint) => quarter_turn(siding(paint)),
            Coat::OldBoards(width) => boards(tint(SILVER, [0.74; 3]), width),
            Coat::OldUpright(width) => quarter_turn(boards(tint(SILVER, [0.74; 3]), width)),
            Coat::Walnut => finish([0.200, 0.090, 0.042], 0.6, 0.0),
            Coat::Bark => finish([0.300, 0.250, 0.200], 0.95, 0.0),
            Coat::Shakes => shingles([0.265, 0.195, 0.130], 0.15, 1.0),
            Coat::Scales(paint) => shingles(paint, 1.0, 1.25),
            Coat::Tin => ribbed([0.400, 0.390, 0.370], 0.22),
            Coat::RustyTin => ribbed([0.240, 0.135, 0.090], 0.60),
            Coat::Gilt => finish([0.980, 0.600, 0.150], 0.34, 0.70),
            Coat::Brass => finish([0.800, 0.480, 0.130], 0.36, 0.70),
            Coat::Iron => finish([0.070, 0.070, 0.080], 0.55, 0.5),
            Coat::Steel => finish([0.420, 0.430, 0.450], 0.4, 0.7),
            Coat::Zinc => finish([0.500, 0.520, 0.530], 0.5, 0.45),
            Coat::Canvas => woven([0.860, 0.780, 0.620], [0.760, 0.670, 0.510], 0.32),
            Coat::Burlap => finish([0.560, 0.400, 0.220], 0.95, 0.0),
            Coat::RedCloth => finish([0.520, 0.055, 0.040], 0.9, 0.0),
            Coat::BlueCloth => finish([0.065, 0.130, 0.260], 0.9, 0.0),
            Coat::Rope => finish([0.620, 0.460, 0.260], 0.95, 0.0),
            Coat::Leather => finish([0.230, 0.095, 0.040], 0.6, 0.0),
            Coat::Saddle => finish([0.420, 0.170, 0.060], 0.5, 0.0),
            Coat::Bone => finish([0.860, 0.790, 0.640], 0.75, 0.0),
            Coat::Horn => finish([0.360, 0.270, 0.170], 0.5, 0.0),
            Coat::Lamp => glow(LAMPLIGHT, 1.7),
            Coat::Stained => stained(),
            Coat::Pane(tint) => SovereignMaterialSettings {
                dusk_to_dawn: true,
                ..glow(tint, 1.5)
            },
            Coat::Candlelit => lit_from_dusk(glow([1.0, 0.50, 0.17], 1.7)),
            Coat::Bottle(color) => finish(color, 0.15, 0.2),
            Coat::Dark => finish([0.026, 0.020, 0.018], 0.95, 0.0),
            Coat::Rock => rock(SANDSTONE, [0.400, 0.150, 0.080], 0.20),
            Coat::RockFlat => finish([0.470, 0.215, 0.125], 0.95, 0.0),
            Coat::PaleRock => finish([0.650, 0.410, 0.265], 0.95, 0.0),
            Coat::Blocks => blocks(),
            Coat::FieldStone => field_stone(),
            Coat::Dust => dust(),
            Coat::Water => finish([0.050, 0.150, 0.170], 0.08, 0.3),
            Coat::Cactus => cactus(),
            Coat::CactusFlat => finish(CACTUS, 0.75, 0.0),
            Coat::Agave => finish([0.200, 0.340, 0.270], 0.7, 0.0),
            Coat::Straw => finish([0.700, 0.510, 0.220], 0.95, 0.0),
            Coat::Pink => finish([0.780, 0.090, 0.210], 0.7, 0.0),
            Coat::Yellow => finish([0.950, 0.560, 0.060], 0.7, 0.0),
            Coat::Feather => finish([0.030, 0.028, 0.034], 0.55, 0.1),
            Coat::Burro => finish([0.330, 0.260, 0.205], 0.95, 0.0),
            Coat::Muzzle => finish([0.700, 0.620, 0.520], 0.95, 0.0),
            Coat::Red => finish([0.550, 0.040, 0.025], 0.6, 0.0),
        }
    }
}

/// Lap siding: five boards of 16 cm to a tile, painted, the paint chalked
/// by the sun.
pub(super) fn siding(paint: [f32; 3]) -> SovereignMaterialSettings {
    const COUNT: f32 = 5.0;
    textured(
        0.95,
        0.0,
        1.0 / (0.16 * COUNT),
        SovereignTextureConfig::Plank(SovereignPlankConfig {
            plank_count: Fp64(COUNT.into()),
            stagger: Fp64(0.0),
            knot_density: Fp64(0.05),
            joint_width: Fp64(0.07),
            color_wood_light: Fp3(tint(paint, [1.14; 3])),
            color_wood_dark: Fp3(tint(paint, [0.80; 3])),
            normal_strength: Fp(2.0),
            ..Default::default()
        }),
    )
}

/// Sawn wood in boards `width` wide, lying along X.
pub(super) fn boards(color: [f32; 3], width: f32) -> SovereignMaterialSettings {
    const COUNT: f32 = 4.0;
    textured(
        0.95,
        0.0,
        1.0 / (width * COUNT),
        SovereignTextureConfig::Plank(SovereignPlankConfig {
            plank_count: Fp64(COUNT.into()),
            stagger: Fp64(0.0),
            knot_density: Fp64(0.18),
            color_wood_light: Fp3(tint(color, [1.28; 3])),
            color_wood_dark: Fp3(tint(color, [0.60; 3])),
            ..Default::default()
        }),
    )
}

/// Split cedar shingles, or, with `round` 1, shingles cut to scales; `fine`
/// makes them smaller.
pub(super) fn shingles(color: [f32; 3], round: f64, fine: f32) -> SovereignMaterialSettings {
    textured(
        1.0,
        0.0,
        1.2 * fine * tiles_per_metre(tile::SHINGLE).0,
        SovereignTextureConfig::Shingle(SovereignShingleConfig {
            scale: Fp64(6.0),
            shape_profile: Fp64(round),
            moss_level: Fp64(0.0),
            color_tile: Fp3(color),
            color_grout: Fp3(tint(color, [0.38; 3])),
            normal_strength: Fp(1.4),
            ..Default::default()
        }),
    )
}

/// Ribbed sheet, its ribs running down a slope whose texture lies along the
/// ridge.
pub(super) fn ribbed(color: [f32; 3], rust: f64) -> SovereignMaterialSettings {
    quarter_turn(textured(
        1.0,
        0.15,
        tiles_per_metre(tile::CORRUGATED_PITCH * 10.0).0,
        SovereignTextureConfig::Corrugated(SovereignCorrugatedConfig {
            color_metal: Fp3(color),
            color_rust: Fp3([0.400, 0.145, 0.050]),
            ridges: Fp64(10.0),
            rust_level: Fp64(rust),
            roughness: Fp64(0.8),
            metallic: Fp(0.15),
            normal_strength: Fp(2.4),
            ..Default::default()
        }),
    ))
}

/// Standing seams on a street's roof: the one texture whose roughness can
/// be brought to 1, so that a low sun draws no stripes on it.
pub(super) fn seamed(color: [f32; 3]) -> SovereignMaterialSettings {
    quarter_turn(textured(
        1.0,
        0.1,
        0.5,
        SovereignTextureConfig::Metal(SovereignMetalConfig {
            style: MetalStyle::StandingSeam,
            color_metal: Fp3(color),
            color_rust: Fp3([0.360, 0.140, 0.060]),
            roughness: Fp64(1.0),
            metallic: Fp(0.1),
            rust_level: Fp64(0.18),
            ..Default::default()
        }),
    ))
}

/// Cloth of two threads, `size` metres to a tile.
pub(super) fn woven(warp: [f32; 3], weft: [f32; 3], size: f32) -> SovereignMaterialSettings {
    textured(
        0.95,
        0.0,
        1.0 / size,
        SovereignTextureConfig::Fabric(SovereignFabricConfig {
            thread_count: Fp64(24.0),
            fuzz: Fp64(0.3),
            color_warp: Fp3(warp),
            color_weft: Fp3(weft),
            ..Default::default()
        }),
    )
}

/// Coloured glass: by day its colours, from dusk the light within.
pub(super) fn stained() -> SovereignMaterialSettings {
    SovereignMaterialSettings {
        base_color: Fp3([0.62; 3]),
        emission_color: Fp3([1.0, 0.74, 0.52]),
        emission_strength: Fp(0.9),
        dusk_to_dawn: true,
        ..textured(
            0.2,
            0.0,
            1.6,
            SovereignTextureConfig::StainedGlass(SovereignStainedGlassConfig {
                cell_count: 16,
                saturation: Fp(0.95),
                grime_level: Fp64(0.0),
                ..Default::default()
            }),
        )
    }
}

/// Red sandstone in its beds.
pub(super) fn rock(light: [f32; 3], dark: [f32; 3], scale: f32) -> SovereignMaterialSettings {
    textured(
        0.97,
        0.0,
        scale,
        SovereignTextureConfig::Rock(SovereignRockConfig {
            color_light: Fp3(light),
            color_dark: Fp3(dark),
            scale: Fp64(2.0),
            octaves: 5,
            normal_strength: Fp(1.5),
            ..Default::default()
        }),
    )
}

/// The same, cut square and laid in courses.
pub(super) fn blocks() -> SovereignMaterialSettings {
    textured(
        0.95,
        0.0,
        0.62,
        SovereignTextureConfig::Ashlar(SovereignAshlarConfig {
            rows: 5,
            cols: 3,
            color_stone: Fp3([0.600, 0.265, 0.135]),
            color_mortar: Fp3([0.640, 0.430, 0.280]),
            cell_variance: Fp64(0.16),
            mortar_size: Fp64(0.026),
            chisel_depth: Fp64(0.35),
            bevel: Fp64(0.5),
            normal_strength: Fp(3.0),
            ..Default::default()
        }),
    )
}

/// The same, as it came out of the field.
pub(super) fn field_stone() -> SovereignMaterialSettings {
    textured(
        0.97,
        0.0,
        0.62,
        SovereignTextureConfig::DryStone(SovereignDryStoneConfig {
            courses: 6,
            stones_per_course: 5,
            color_stone: Fp3([0.570, 0.260, 0.140]),
            color_stone_alt: Fp3([0.660, 0.420, 0.260]),
            color_gap: Fp3([0.150, 0.070, 0.045]),
            moss_level: Fp64(0.0),
            normal_strength: Fp(3.6),
            ..Default::default()
        }),
    )
}

fn dust() -> SovereignMaterialSettings {
    textured(
        0.98,
        0.0,
        0.4,
        SovereignTextureConfig::Ground(SovereignGroundConfig {
            color_dry: Fp3([0.620, 0.360, 0.195]),
            color_moist: Fp3([0.460, 0.235, 0.120]),
            macro_scale: Fp64(3.0),
            ..Default::default()
        }),
    )
}

/// A cactus' ribs and its spines.
fn cactus() -> SovereignMaterialSettings {
    textured(
        0.8,
        0.0,
        1.0,
        SovereignTextureConfig::CactusSkin(SovereignCactusSkinConfig {
            rib_count: 5,
            areole_rows: 6,
            color_skin: Fp3([0.170, 0.360, 0.160]),
            color_valley: Fp3([0.060, 0.160, 0.075]),
            ..Default::default()
        }),
    )
}
