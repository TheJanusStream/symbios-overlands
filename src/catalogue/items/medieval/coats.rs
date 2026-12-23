//! What the book of hours is painted in (#972): one palette for every piece
//! of the kit, so that a town of them reads as one page.
//!
//! The painters of 1410 showed castles limed white, roofed in blue slate and
//! gilded at every point; their towns in dark oak and coloured daub under
//! small red tiles; and heraldry in three colours, vermilion, lapis blue and
//! gold. The poor have wattle, mud and old straw.
//!
//! A surface with a texture leaves its base colour white and lets the
//! texture carry the colour, for a base colour multiplies its texture.

use crate::catalogue::items::street::lit_from_dusk;
use crate::catalogue::items::util::{
    finish, glow, quarter_turn, textured, tile, tiles_per_metre, tint, window_card,
};
use crate::pds::{
    Fp, Fp3, Fp64, SovereignAshlarConfig, SovereignDryStoneConfig, SovereignFabricConfig,
    SovereignGroundConfig, SovereignMaterialSettings, SovereignPlankConfig, SovereignShingleConfig,
    SovereignStainedGlassConfig, SovereignStuccoConfig, SovereignTextureConfig,
    SovereignThatchConfig,
};

const OAK: [f32; 3] = [0.150, 0.078, 0.040];
const BOARD: [f32; 3] = [0.30, 0.165, 0.075];
const GREY_WOOD: [f32; 3] = [0.24, 0.185, 0.125];
/// A flame behind horn, a forge, a cresset.
pub(super) const FLAME: [f32; 3] = [1.0, 0.45, 0.10];

/// What a part is finished in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::catalogue::items) enum Coat {
    /// Limewash over stone: a castle's wall, and the same smooth for a merlon.
    Lime,
    Limed,
    /// Dressed blocks of warm pale stone, the same smooth for what is
    /// carved, and paving.
    Ashlar,
    Dressing,
    Paving,
    /// Field stones laid dry, in courses.
    FieldStone,
    /// Roofs: blue slate cut like fish scales, small red clay tiles.
    Slate,
    Tile,
    /// Straw, new and old, and the withy that binds it.
    Thatch,
    OldThatch,
    Withy,
    /// Daub between the oak: cream, rose and ochre, and the poor's mud.
    Cream,
    Rose,
    Ochre,
    Mud,
    /// Oak: a frame's dark members, too thin to show a grain, and boards
    /// this wide lying along X or standing upright; the poor's grey wood, and
    /// the same with its grain upright.
    Oak,
    Boards(f32),
    Upright(f32),
    GreyWood,
    GreyPost,
    Bark,
    LogEnd,
    /// Woven hazel, and a basket.
    Wattle,
    Wicker,
    /// Heraldry, painted on wood or stone.
    Vermilion,
    Lapis,
    Gold,
    White,
    Green,
    /// Heraldry, woven.
    RedCloth,
    BlueCloth,
    GoldCloth,
    WhiteCloth,
    Sackcloth,
    Rope,
    Iron,
    /// Bright worn iron: an edge, an anvil's face.
    Steel,
    Lead,
    Bronze,
    Leather,
    /// The dark of an opening.
    Dark,
    /// Leaded panes, this many across and up; what is lit behind them from
    /// dusk; and a church's coloured glass.
    Leaded(u32, u32),
    Candlelit,
    Stained,
    /// Leaves in a garden, and moss on old straw.
    Leaf,
    Moss,
    /// Ground: grass, trodden earth, hay.
    Turf,
    Earth,
    Hay,
    Water,
    Bread,
    Cheese,
}

impl From<Coat> for SovereignMaterialSettings {
    fn from(coat: Coat) -> Self {
        match coat {
            Coat::Lime => plaster([0.87, 0.80, 0.67], [0.72, 0.62, 0.48], 0.4),
            Coat::Ashlar => blocks([0.72, 0.61, 0.45], 0.9),
            Coat::Dressing => finish([0.70, 0.58, 0.41], 0.9, 0.0),
            Coat::Limed => finish([0.81, 0.73, 0.59], 0.92, 0.0),
            Coat::Paving => blocks([0.56, 0.48, 0.37], 0.55),
            Coat::FieldStone => field_stone(),
            Coat::Slate => scales([0.042, 0.088, 0.190], [0.016, 0.034, 0.080], 1.0, 0.6),
            Coat::Tile => scales([0.350, 0.074, 0.030], [0.140, 0.030, 0.015], 0.45, 0.85),
            Coat::Thatch => straw([0.62, 0.45, 0.19]),
            Coat::OldThatch => straw([0.40, 0.315, 0.175]),
            Coat::Withy => finish([0.33, 0.20, 0.085], 0.9, 0.0),
            Coat::Cream => plaster([0.86, 0.72, 0.48], [0.68, 0.53, 0.32], 0.7),
            Coat::Rose => plaster([0.72, 0.33, 0.22], [0.54, 0.22, 0.14], 0.7),
            Coat::Ochre => plaster([0.80, 0.47, 0.13], [0.60, 0.31, 0.08], 0.7),
            Coat::Mud => plaster([0.54, 0.38, 0.22], [0.36, 0.23, 0.125], 0.6),
            Coat::Oak => finish(OAK, 0.82, 0.0),
            Coat::Boards(width) => boards(BOARD, width),
            Coat::Upright(width) => quarter_turn(boards(BOARD, width)),
            Coat::GreyWood => boards(GREY_WOOD, 0.16),
            Coat::GreyPost => quarter_turn(boards(GREY_WOOD, 0.16)),
            Coat::Bark => finish([0.190, 0.130, 0.082], 0.95, 0.0),
            Coat::LogEnd => finish([0.56, 0.37, 0.18], 0.9, 0.0),
            Coat::Wattle => woven([0.36, 0.225, 0.105], [0.22, 0.13, 0.060], 8.0, 0.95),
            Coat::Wicker => woven([0.56, 0.36, 0.15], [0.35, 0.20, 0.08], 9.0, 0.45),
            Coat::Vermilion => finish([0.60, 0.055, 0.022], 0.55, 0.0),
            Coat::Lapis => finish([0.030, 0.090, 0.360], 0.55, 0.0),
            Coat::Gold => finish([0.98, 0.62, 0.17], 0.32, 0.70),
            Coat::White => finish([0.86, 0.80, 0.68], 0.6, 0.0),
            Coat::Green => finish([0.045, 0.230, 0.110], 0.6, 0.0),
            Coat::RedCloth => cloth([0.60, 0.050, 0.025]),
            Coat::BlueCloth => cloth([0.030, 0.095, 0.380]),
            Coat::GoldCloth => cloth([0.90, 0.52, 0.08]),
            Coat::WhiteCloth => cloth([0.86, 0.79, 0.65]),
            Coat::Sackcloth => woven([0.62, 0.48, 0.30], [0.46, 0.33, 0.19], 24.0, 0.28),
            Coat::Rope => woven([0.50, 0.36, 0.18], [0.30, 0.20, 0.09], 8.0, 0.25),
            Coat::Iron => finish([0.085, 0.085, 0.095], 0.55, 0.55),
            Coat::Steel => finish([0.42, 0.43, 0.46], 0.35, 0.75),
            Coat::Lead => finish([0.20, 0.23, 0.27], 0.6, 0.4),
            Coat::Bronze => finish([0.62, 0.36, 0.12], 0.4, 0.75),
            Coat::Leather => finish([0.20, 0.085, 0.040], 0.7, 0.0),
            Coat::Dark => finish([0.022, 0.018, 0.018], 0.95, 0.0),
            Coat::Leaded(across, up) => leaded(across, up),
            Coat::Candlelit => lit_from_dusk(glow([1.0, 0.52, 0.18], 1.7)),
            Coat::Stained => stained(),
            Coat::Leaf => finish([0.13, 0.25, 0.060], 0.75, 0.0),
            Coat::Moss => ground([0.17, 0.19, 0.075], [0.10, 0.125, 0.045]),
            Coat::Turf => ground([0.175, 0.225, 0.070], [0.090, 0.145, 0.042]),
            Coat::Earth => ground([0.42, 0.31, 0.18], [0.28, 0.195, 0.105]),
            Coat::Hay => straw([0.72, 0.52, 0.18]),
            Coat::Water => finish([0.030, 0.085, 0.110], 0.08, 0.3),
            Coat::Bread => finish([0.56, 0.29, 0.09], 0.8, 0.0),
            Coat::Cheese => finish([0.86, 0.55, 0.14], 0.6, 0.0),
        }
    }
}

/// Dressed stone and oak with their textures, for a grammar, whose slots
/// store each material once. A built piece stores it with every part, so its
/// [`Coat::Dressing`] and [`Coat::Oak`] are plain.
pub(super) fn dressed() -> SovereignMaterialSettings {
    plaster([0.76, 0.64, 0.46], [0.60, 0.48, 0.32], 0.8)
}

pub(super) fn oak() -> SovereignMaterialSettings {
    boards(OAK, 0.30)
}

/// Limewash or daub: a base going over into its shadow, `scale` tiles to a
/// metre.
pub(super) fn plaster(color: [f32; 3], shadow: [f32; 3], scale: f32) -> SovereignMaterialSettings {
    textured(
        0.92,
        0.0,
        scale,
        SovereignTextureConfig::Stucco(SovereignStuccoConfig {
            color_base: Fp3(color),
            color_shadow: Fp3(shadow),
            scale: Fp64(5.0),
            normal_strength: Fp(1.4),
            ..Default::default()
        }),
    )
}

/// Dressed blocks, `scale` tiles of four courses to a metre.
fn blocks(color: [f32; 3], scale: f32) -> SovereignMaterialSettings {
    textured(
        0.88,
        0.0,
        scale,
        SovereignTextureConfig::Ashlar(SovereignAshlarConfig {
            rows: 4,
            cols: 3,
            color_stone: Fp3(color),
            color_mortar: Fp3(tint(color, [0.62, 0.58, 0.52])),
            cell_variance: Fp64(0.12),
            mortar_size: Fp64(0.022),
            chisel_depth: Fp64(0.2),
            bevel: Fp64(0.5),
            normal_strength: Fp(2.6),
            ..Default::default()
        }),
    )
}

fn field_stone() -> SovereignMaterialSettings {
    textured(
        0.95,
        0.0,
        0.62,
        SovereignTextureConfig::DryStone(SovereignDryStoneConfig {
            courses: 7,
            stones_per_course: 5,
            color_stone: Fp3([0.50, 0.43, 0.33]),
            color_stone_alt: Fp3([0.40, 0.36, 0.31]),
            color_gap: Fp3([0.12, 0.095, 0.070]),
            moss_level: Fp64(0.1),
            normal_strength: Fp(4.0),
            ..Default::default()
        }),
    )
}

/// Slates or clay tiles: `round` is 1 where their feet are cut to scales.
fn scales(
    color: [f32; 3],
    shadow: [f32; 3],
    round: f64,
    roughness: f32,
) -> SovereignMaterialSettings {
    textured(
        roughness,
        0.0,
        1.45 * tiles_per_metre(tile::SHINGLE).0,
        SovereignTextureConfig::Shingle(SovereignShingleConfig {
            scale: Fp64(6.0),
            shape_profile: Fp64(round),
            moss_level: Fp64(0.03),
            color_tile: Fp3(color),
            color_grout: Fp3(shadow),
            normal_strength: Fp(1.2),
            ..Default::default()
        }),
    )
}

/// The slates of a cone `radius` wide at its foot: a small one wears small
/// ones.
pub(in crate::catalogue::items) fn slates(radius: f32) -> SovereignMaterialSettings {
    let mut slate = SovereignMaterialSettings::from(Coat::Slate);
    slate.uv_scale.0 *= match radius {
        r if r < 0.7 => 2.6,
        r if r < 1.5 => 1.6,
        _ => 1.0,
    };
    slate
}

/// Straw laid in courses.
fn straw(color: [f32; 3]) -> SovereignMaterialSettings {
    textured(
        0.95,
        0.0,
        0.7,
        SovereignTextureConfig::Thatch(SovereignThatchConfig {
            density: Fp64(14.0),
            layer_count: Fp64(5.0),
            layer_shadow: Fp64(0.5),
            color_straw: Fp3(color),
            color_shadow: Fp3(tint(color, [0.38, 0.34, 0.30])),
            ..Default::default()
        }),
    )
}

/// Sawn wood in boards `width` wide, lying along X.
fn boards(color: [f32; 3], width: f32) -> SovereignMaterialSettings {
    const COUNT: f32 = 2.0;
    textured(
        0.82,
        0.0,
        1.0 / (width * COUNT),
        SovereignTextureConfig::Plank(SovereignPlankConfig {
            plank_count: Fp64(COUNT.into()),
            stagger: Fp64(0.0),
            knot_density: Fp64(0.12),
            color_wood_light: Fp3(tint(color, [1.25; 3])),
            color_wood_dark: Fp3(tint(color, [0.62; 3])),
            ..Default::default()
        }),
    )
}

/// Withies or threads, `threads` to a tile that is `size` metres.
fn woven(warp: [f32; 3], weft: [f32; 3], threads: f64, size: f32) -> SovereignMaterialSettings {
    textured(
        0.95,
        0.0,
        1.0 / size,
        SovereignTextureConfig::Fabric(SovereignFabricConfig {
            thread_count: Fp64(threads),
            fuzz: Fp64(0.3),
            color_warp: Fp3(warp),
            color_weft: Fp3(weft),
            ..Default::default()
        }),
    )
}

/// Wool or linen of one colour.
fn cloth(color: [f32; 3]) -> SovereignMaterialSettings {
    woven(color, tint(color, [0.80; 3]), 24.0, 0.5)
}

/// Small panes in lead: a card for one opening.
fn leaded(across: u32, up: u32) -> SovereignMaterialSettings {
    const LEAD: [f32; 3] = [0.085, 0.080, 0.080];
    let mut card = window_card(LEAD, across, up, 0.16, 0.05);
    card.base_color = Fp3([1.0; 3]);
    card.metallic = Fp(0.0);
    if let SovereignTextureConfig::Window(window) = &mut card.texture {
        window.mullion_thickness = Fp64(0.03);
    }
    card
}

/// A church's glass, coloured by day and lit from within by night.
fn stained() -> SovereignMaterialSettings {
    SovereignMaterialSettings {
        emission_color: Fp3([0.55, 0.42, 0.40]),
        emission_strength: Fp(0.35),
        ..textured(
            0.15,
            0.0,
            1.1,
            SovereignTextureConfig::StainedGlass(SovereignStainedGlassConfig {
                cell_count: 14,
                saturation: Fp(0.95),
                grime_level: Fp64(0.04),
                ..Default::default()
            }),
        )
    }
}

fn ground(dry: [f32; 3], moist: [f32; 3]) -> SovereignMaterialSettings {
    textured(
        0.97,
        0.0,
        0.45,
        SovereignTextureConfig::Ground(SovereignGroundConfig {
            color_dry: Fp3(dry),
            color_moist: Fp3(moist),
            macro_scale: Fp64(3.0),
            ..Default::default()
        }),
    )
}
