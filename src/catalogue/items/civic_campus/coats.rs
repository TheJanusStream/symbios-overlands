//! What the university town is finished in (#972): one palette for every
//! piece of the kit, so that a street of them reads as one place.
//!
//! The town is two hundred years old and it is October. Red brick and creamy
//! limestone carry it, white paint stands on its cupolas, porches and
//! sashes, and copper gone green on its domes. The strong colours are small:
//! college blue on doors and dials, gilding on hands and vanes, and the
//! scarlet of ivy and fallen leaves. The one building of 1965 has warm
//! concrete and glass in three colours of its own.
//!
//! A surface with a texture leaves its base colour white and lets the
//! texture carry the colour, for a base colour multiplies its texture.

use bevy_symbios_texture::metal::MetalStyle;

use crate::catalogue::items::util::{
    finish, glow, quarter_turn, textured, tile, tiles_per_metre, tint, window_card,
};
use crate::pds::{
    Fp, Fp3, Fp64, SovereignAshlarConfig, SovereignBrickConfig, SovereignBroadleafConfig,
    SovereignConcreteConfig, SovereignFabricConfig, SovereignMaterialSettings,
    SovereignMetalConfig, SovereignMossConfig, SovereignPaversConfig, SovereignPlankConfig,
    SovereignRoofTileConfig, SovereignStuccoConfig, SovereignTextureConfig,
};

/// The warm light of a room, a lantern or a dial.
pub(super) const WARM: [f32; 3] = [1.0, 0.56, 0.20];

/// The colours the street's own palette is mixed from too.
pub(super) const RED: [f32; 3] = [0.385, 0.086, 0.042];
pub(super) const PLUM: [f32; 3] = [0.235, 0.066, 0.052];
pub(super) const AMBER: [f32; 3] = [0.480, 0.200, 0.082];
pub(super) const COMMON: [f32; 3] = [0.360, 0.138, 0.070];
pub(super) const OCHRE: [f32; 3] = [0.620, 0.370, 0.155];
pub(super) const CREAM: [f32; 3] = [0.760, 0.620, 0.420];
pub(super) const LIMESTONE: [f32; 3] = [0.790, 0.670, 0.475];
pub(super) const PAINT: [f32; 3] = [0.860, 0.820, 0.730];
pub(super) const VERDIGRIS: [f32; 3] = [0.082, 0.182, 0.138];
pub(super) const COLLEGE: [f32; 3] = [0.014, 0.040, 0.130];
pub(super) const SIDING: [f32; 3] = [0.075, 0.215, 0.215];
pub(super) const CONCRETE: [f32; 3] = [0.640, 0.565, 0.455];

/// The lime of a brick wall's joints.
const JOINT: [f32; 3] = [0.62, 0.50, 0.36];

/// What a part is finished in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::catalogue::items) enum Coat {
    /// Limestone in dressed blocks, and plain where a part is too small to
    /// show its joints.
    Ashlar,
    Stone,
    /// Stone that rain has run over: a step, a plinth.
    OldStone,
    /// Paint on wood: white, college blue, a dark red, a moss green.
    White,
    Blue,
    Wine,
    Moss,
    /// Copper gone green: plain, and seamed on a roof.
    Patina,
    Seamed,
    Slate,
    Tile,
    /// Gilding that a floodlight keeps bright after dusk.
    Gilt,
    /// Brass that hands polish, and iron painted nearly black.
    Brass,
    Iron,
    Steel,
    /// A bell's metal.
    Bronze,
    /// Oak in boards this wide, and planed where it is small.
    Boards(f32),
    Oak,
    /// The concrete of 1965, its boards' marks on it.
    Concrete,
    /// Its glass: ruby, amber and cobalt, lit from dusk.
    Ruby,
    Amber,
    Cobalt,
    /// A bush gone scarlet, a clipped hedge; ivy's leaves on a card to lay on
    /// a wall; and fallen leaves.
    Ivy,
    Hedge,
    Creeper,
    Scarlet,
    Russet,
    Gold,
    Pumpkin,
    /// Underfoot: York stone flags.
    Flags,
    /// The dark behind an opening; a lamp that burns at every hour.
    Dark,
    Lamp,
    /// Glass that mirrors the sky.
    Sky,
    /// White sashes, this many panes across and up.
    Sash(u32, u32),
    /// Cloth: a banner's blue, a scarf's red, canvas.
    BlueCloth,
    RedCloth,
    Canvas,
    Leather,
    Rubber,
    Paper,
}

impl From<Coat> for SovereignMaterialSettings {
    fn from(coat: Coat) -> Self {
        match coat {
            Coat::Ashlar => blocks(LIMESTONE),
            Coat::Stone => finish(tint(LIMESTONE, [0.97; 3]), 0.8, 0.0),
            Coat::OldStone => finish([0.56, 0.47, 0.34], 0.9, 0.0),
            Coat::White => finish(PAINT, 0.5, 0.0),
            Coat::Blue => finish(COLLEGE, 0.32, 0.0),
            Coat::Wine => finish([0.250, 0.020, 0.022], 0.38, 0.0),
            Coat::Moss => finish([0.045, 0.105, 0.040], 0.4, 0.0),
            Coat::Patina => finish([0.085, 0.330, 0.250], 0.6, 0.15),
            Coat::Seamed => seamed(VERDIGRIS),
            Coat::Slate => slates([0.110, 0.118, 0.150]),
            Coat::Tile => roof_tiles([0.285, 0.068, 0.030]),
            Coat::Gilt => gilt(),
            Coat::Brass => finish([0.72, 0.42, 0.13], 0.32, 0.7),
            Coat::Iron => finish([0.026, 0.034, 0.040], 0.5, 0.3),
            Coat::Bronze => finish([0.34, 0.20, 0.075], 0.38, 0.65),
            Coat::Steel => finish([0.52, 0.55, 0.58], 0.3, 0.7),
            Coat::Boards(width) => boards([0.300, 0.150, 0.066], width),
            Coat::Oak => finish([0.270, 0.128, 0.052], 0.55, 0.0),
            Coat::Concrete => concrete(CONCRETE),
            Coat::Ruby => stained([0.62, 0.030, 0.030]),
            Coat::Amber => stained([0.92, 0.40, 0.035]),
            Coat::Cobalt => stained([0.030, 0.130, 0.560]),
            Coat::Ivy => foliage(
                [0.040, 0.030, 0.010],
                [0.380, 0.028, 0.016],
                [0.460, 0.130, 0.018],
            ),
            Coat::Creeper => creeper(),
            Coat::Hedge => foliage(
                [0.018, 0.050, 0.016],
                [0.12, 0.22, 0.055],
                [0.20, 0.19, 0.05],
            ),
            Coat::Scarlet => finish([0.560, 0.055, 0.022], 0.7, 0.0),
            Coat::Pumpkin => finish([0.660, 0.165, 0.016], 0.5, 0.0),
            Coat::Russet => finish([0.600, 0.200, 0.035], 0.7, 0.0),
            Coat::Gold => finish([0.820, 0.440, 0.055], 0.7, 0.0),
            Coat::Flags => flags(),
            Coat::Dark => finish([0.022, 0.024, 0.030], 0.9, 0.0),
            Coat::Lamp => glow(WARM, 1.7),
            Coat::Sky => finish([0.085, 0.160, 0.225], 0.10, 0.35),
            Coat::Sash(across, up) => sash(PAINT, [across, up], 0.06, 0.03),
            Coat::BlueCloth => cloth([0.020, 0.060, 0.230]),
            Coat::RedCloth => cloth([0.480, 0.035, 0.025]),
            Coat::Canvas => cloth([0.74, 0.62, 0.42]),
            Coat::Leather => finish([0.230, 0.090, 0.035], 0.55, 0.0),
            Coat::Rubber => finish([0.020, 0.020, 0.023], 0.9, 0.0),
            Coat::Paper => finish([0.88, 0.83, 0.70], 0.85, 0.0),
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
            cell_variance: Fp64(0.12),
            mortar_size: Fp64(0.06),
            color_brick: Fp3(color),
            // A joint only a shade off its brick: a stronger one shows from
            // across a street as a pattern of its own.
            color_mortar: Fp3([0, 1, 2].map(|i| 0.76 * color[i] + 0.24 * JOINT[i])),
            normal_strength: Fp(2.0),
            ..Default::default()
        }),
    )
}

/// Lime plaster, as smooth as a trowel leaves it.
pub(super) fn plaster(color: [f32; 3]) -> SovereignMaterialSettings {
    textured(
        0.92,
        0.0,
        tiles_per_metre(tile::STUCCO).0,
        SovereignTextureConfig::Stucco(SovereignStuccoConfig {
            color_base: Fp3(color),
            color_shadow: Fp3(tint(color, [0.84, 0.80, 0.74])),
            normal_strength: Fp(1.2),
            ..Default::default()
        }),
    )
}

/// Dressed blocks 0.45 m high in courses.
pub(super) fn blocks(color: [f32; 3]) -> SovereignMaterialSettings {
    textured(
        0.82,
        0.0,
        1.0 / 1.8,
        SovereignTextureConfig::Ashlar(SovereignAshlarConfig {
            rows: 4,
            cols: 2,
            color_stone: Fp3(color),
            color_mortar: Fp3(tint(color, [0.70, 0.64, 0.58])),
            cell_variance: Fp64(0.07),
            mortar_size: Fp64(0.016),
            chisel_depth: Fp64(0.10),
            bevel: Fp64(0.4),
            normal_strength: Fp(2.4),
            ..Default::default()
        }),
    )
}

/// Sheet copper in standing seams 0.6 m apart, which run down a roof and up
/// a dome.
pub(super) fn seamed(color: [f32; 3]) -> SovereignMaterialSettings {
    quarter_turn(textured(
        1.0,
        0.12,
        1.0 / 3.6,
        SovereignTextureConfig::Metal(SovereignMetalConfig {
            style: MetalStyle::StandingSeam,
            seam_count: Fp64(6.0),
            seam_sharpness: Fp64(3.0),
            roughness: Fp64(0.85),
            metallic: Fp(0.12),
            rust_level: Fp64(0.25),
            color_metal: Fp3(color),
            color_rust: Fp3(tint(color, [1.7, 1.25, 1.2])),
            normal_strength: Fp(2.5),
            ..Default::default()
        }),
    ))
}

/// Slates 0.2 m wide: the tile texture laid flat, whose courses keep to one
/// colour.
pub(super) fn slates(color: [f32; 3]) -> SovereignMaterialSettings {
    textured(
        0.88,
        0.0,
        0.42,
        SovereignTextureConfig::RoofTile(SovereignRoofTileConfig {
            columns: Fp64(12.0),
            courses: Fp64(12.0),
            barrel: Fp64(0.0),
            cell_variance: Fp64(0.26),
            normal_strength: Fp(1.0),
            moss_level: Fp64(0.02),
            color_tile: Fp3(color),
            color_shadow: Fp3(tint(color, [0.4; 3])),
            ..Default::default()
        }),
    )
}

pub(super) fn roof_tiles(color: [f32; 3]) -> SovereignMaterialSettings {
    textured(
        0.92,
        0.0,
        0.40,
        SovereignTextureConfig::RoofTile(SovereignRoofTileConfig {
            columns: Fp64(11.0),
            courses: Fp64(11.0),
            barrel: Fp64(0.12),
            cell_variance: Fp64(0.34),
            moss_level: Fp64(0.03),
            color_tile: Fp3(color),
            color_shadow: Fp3(tint(color, [0.35; 3])),
            normal_strength: Fp(1.6),
            ..Default::default()
        }),
    )
}

/// Concrete cast against boards, their marks upright on it.
pub(super) fn concrete(color: [f32; 3]) -> SovereignMaterialSettings {
    quarter_turn(textured(
        0.92,
        0.0,
        tiles_per_metre(tile::CONCRETE).0,
        SovereignTextureConfig::Concrete(SovereignConcreteConfig {
            color_base: Fp3(color),
            color_pit: Fp3(tint(color, [0.72; 3])),
            formwork_lines: Fp64(9.0),
            formwork_depth: Fp64(0.08),
            ..Default::default()
        }),
    ))
}

/// Sawn wood in boards `width` wide, lying along X.
pub(super) fn boards(color: [f32; 3], width: f32) -> SovereignMaterialSettings {
    const COUNT: f32 = 2.0;
    textured(
        0.75,
        0.0,
        1.0 / (width * COUNT),
        SovereignTextureConfig::Plank(SovereignPlankConfig {
            plank_count: Fp64(COUNT.into()),
            stagger: Fp64(0.0),
            knot_density: Fp64(0.08),
            color_wood_light: Fp3(tint(color, [1.22; 3])),
            color_wood_dark: Fp3(tint(color, [0.66; 3])),
            ..Default::default()
        }),
    )
}

/// York stone laid in squares, underfoot and on a flat roof: pale enough
/// that a roof seen from above is a floor, not a hole.
pub(super) fn flags() -> SovereignMaterialSettings {
    textured(
        0.88,
        0.0,
        tiles_per_metre(tile::PAVERS).0,
        SovereignTextureConfig::Pavers(SovereignPaversConfig {
            scale: Fp64(4.0),
            grout_width: Fp64(0.03),
            cell_variance: Fp64(0.10),
            color_stone: Fp3([0.48, 0.40, 0.29]),
            color_grout: Fp3([0.25, 0.20, 0.14]),
            normal_strength: Fp(2.0),
            ..Default::default()
        }),
    )
}

/// Leaves close together: deep in the shade, bright at their tips, turning
/// here and there.
fn foliage(deep: [f32; 3], tip: [f32; 3], turning: [f32; 3]) -> SovereignMaterialSettings {
    textured(
        0.95,
        0.0,
        0.55,
        SovereignTextureConfig::Moss(SovereignMossConfig {
            cushion_scale: Fp64(7.0),
            filament_scale: Fp64(18.0),
            filament_weight: Fp64(0.6),
            color_deep: Fp3(deep),
            color_tip: Fp3(tip),
            color_dry: Fp3(turning),
            dry_patches: Fp64(0.35),
            normal_strength: Fp(3.0),
            ..Default::default()
        }),
    )
}

/// Ivy in October: five by five leaves on a card, deep red in the middle and
/// scarlet at their points, with nothing between them.
fn creeper() -> SovereignMaterialSettings {
    textured(
        0.95,
        0.0,
        1.0,
        SovereignTextureConfig::Broadleaf(SovereignBroadleafConfig {
            seed: 3,
            variant_rows: 5,
            variant_cols: 5,
            color_base: Fp3([0.130, 0.002, 0.005]),
            color_edge: Fp3([0.340, 0.012, 0.004]),
            lobe_count: Fp64(5.0),
            lobe_depth: Fp64(0.42),
            fan_angle: Fp64(85.0),
            radius: Fp64(1.0),
            base_notch: Fp64(0.2),
            vein_width: Fp64(0.03),
            petiole_length: Fp64(0.02),
            normal_strength: Fp(1.0),
        }),
    )
}

/// Gilding, a floodlight on it after dusk.
pub(super) fn gilt() -> SovereignMaterialSettings {
    SovereignMaterialSettings {
        emission_color: Fp3([1.0, 0.52, 0.12]),
        emission_strength: Fp(0.55),
        dusk_to_dawn: true,
        ..finish([1.0, 0.64, 0.18], 0.30, 0.62)
    }
}

/// Glass of one colour, a room's light behind it from dusk.
pub(super) fn stained(color: [f32; 3]) -> SovereignMaterialSettings {
    SovereignMaterialSettings {
        emission_color: Fp3(color),
        emission_strength: Fp(1.5),
        dusk_to_dawn: true,
        ..finish(color, 0.12, 0.1)
    }
}

/// A window card this many panes across and up in a painted frame.
pub(super) fn sash(
    frame: [f32; 3],
    [across, up]: [u32; 2],
    width: f32,
    bar: f64,
) -> SovereignMaterialSettings {
    let mut card = window_card(frame, across, up, 0.12, width);
    card.base_color = Fp3([1.0; 3]);
    card.metallic = Fp(0.0);
    if let SovereignTextureConfig::Window(window) = &mut card.texture {
        window.mullion_thickness = Fp64(bar);
        window.grime_level = Fp64(0.0);
    }
    card
}

/// Wool or cotton of one colour.
fn cloth(color: [f32; 3]) -> SovereignMaterialSettings {
    textured(
        0.95,
        0.0,
        2.0,
        SovereignTextureConfig::Fabric(SovereignFabricConfig {
            thread_count: Fp64(24.0),
            fuzz: Fp64(0.3),
            color_warp: Fp3(color),
            color_weft: Fp3(tint(color, [0.80; 3])),
            ..Default::default()
        }),
    )
}
