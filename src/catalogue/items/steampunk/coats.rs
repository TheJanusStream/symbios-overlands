//! What the world's fair of brass is finished in (#972): one palette for
//! every piece of the kit, so that a street of them reads as one town.
//!
//! It is the great exhibition of 1889 as if clockwork had won. Cream glazed
//! tiles carry it, oxblood tiles band it; its ironwork is painted the deep
//! green of verdigris and grows like a plant; roofs are copper gone pale;
//! what moves is polished brass, and what it rests in is walnut. Glass opens
//! as a peacock's fan does, amber at its heart and peacock blue at its rim,
//! and burns at dusk. The poor pieces have the same copper and brass, long
//! after.
//!
//! A surface with a texture leaves its base colour white and lets the
//! texture carry the colour, for a base colour multiplies its texture.

use bevy_symbios_texture::encaustic::EncausticPattern;
use bevy_symbios_texture::metal::MetalStyle;
use bevy_symbios_texture::pavers::PaversLayout;

use crate::catalogue::items::street::lit_from_dusk;
use crate::catalogue::items::util::{ageing, finish, glow, textured, tint};
use crate::pds::{
    Fp, Fp3, Fp64, SovereignBrickConfig, SovereignEncausticConfig, SovereignFabricConfig,
    SovereignGravelConfig, SovereignMaterialSettings, SovereignMetalConfig, SovereignPaversConfig,
    SovereignPlankConfig, SovereignShingleConfig, SovereignTextureConfig,
};

/// Gas light, amber; and the little peacock blue among it.
pub(in crate::catalogue::items) const GAS: [f32; 3] = [1.0, 0.68, 0.32];
pub(super) const PEACOCK_LIGHT: [f32; 3] = [0.03, 0.42, 0.72];
/// A fire's mouth.
const EMBER: [f32; 3] = [1.0, 0.30, 0.04];

/// The glazed tiles.
pub(super) const CREAM: [f32; 3] = [0.68, 0.555, 0.345];
pub(super) const OXBLOOD: [f32; 3] = [0.270, 0.030, 0.022];
pub(super) const PEACOCK: [f32; 3] = [0.012, 0.185, 0.30];
/// The paint of all ironwork, and the copper of the roofs.
pub(super) const VERDIGRIS: [f32; 3] = [0.018, 0.205, 0.150];
pub(super) const PATINA: [f32; 3] = [0.095, 0.300, 0.235];
/// The metals.
pub(super) const BRASS: [f32; 3] = [0.93, 0.58, 0.17];
pub(super) const COPPER: [f32; 3] = [0.82, 0.31, 0.13];
const WALNUT: [f32; 3] = [0.215, 0.085, 0.034];

/// A drawing in this palette, which is what everything of the fair draws.
pub(in crate::catalogue::items) type Wrought = crate::making::wrought::Wrought<Coat>;

/// What a part is finished in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Coat {
    /// Glazed tiles in a running bond, a hand high.
    Cream,
    Oxblood,
    Honey,
    /// The same glazes where a part is too small to show a tile.
    Ivory,
    Garnet,
    Enamel,
    /// Tiles of cream and oxblood set on their corners, each this wide.
    Diaper(f32),
    /// A floor of octagons, cream and peacock.
    Floor,
    /// Pale stone for steps and kerbs, and the setts of a yard.
    Stone,
    Setts,
    /// Painted iron: the stems, ribs and curls of everything.
    Iron,
    /// Copper gone pale green, in scales and plain.
    Scales,
    Patina,
    /// Polished brass, brass that hands never reach, bright copper, and blued
    /// steel.
    Brass,
    OldBrass,
    Copper,
    Steel,
    /// Oiled walnut, plain and in boards this wide.
    Walnut,
    Boards(f32),
    /// Coloured glass: its own colour by day, lit from dusk.
    Amber,
    Sea,
    Blue,
    /// The same green in a whole roof: a hall's lamps through it, faintly.
    Vault,
    /// A clear pane by day: the dark behind it. A room behind its panes, lit
    /// from dusk.
    Pane,
    Room,
    Dark,
    /// The white face of a clock or a gauge, lit from dusk, and one that
    /// is never lit.
    Dial,
    Face,
    Ink,
    /// Gas light at every hour and from dusk, and a fire's mouth.
    Lamp,
    NightLamp,
    Fire,
    /// Doped silk, cream and oxblood; rope; velvet.
    Silk,
    RedSilk,
    Rope,
    Velvet,
    Coal,
    Leaf,
    Water,
    /// The poor pieces: rust, plate rusting under its rivets, tinned sheet,
    /// deal boards this wide, patched balloon cloth.
    Rust,
    OldPlate,
    Tin,
    Deal(f32),
    Canvas,
    /// The brick, the white bands and the steel of the works next door, for
    /// what stands in both towns.
    Buff,
    Milk,
    Blueblack,
}

impl From<Coat> for SovereignMaterialSettings {
    fn from(coat: Coat) -> Self {
        match coat {
            Coat::Cream => tiles(CREAM, [0.40, 0.31, 0.18]),
            Coat::Oxblood => tiles(OXBLOOD, [0.130, 0.026, 0.020]),
            Coat::Honey => tiles([0.54, 0.315, 0.105], [0.30, 0.165, 0.055]),
            Coat::Ivory => finish(CREAM, 0.42, 0.0),
            Coat::Garnet => finish(OXBLOOD, 0.36, 0.0),
            Coat::Enamel => finish(PEACOCK, 0.32, 0.0),
            Coat::Diaper(wide) => laid(EncausticPattern::Diamond, wide, CREAM, OXBLOOD),
            Coat::Floor => laid(EncausticPattern::Octagon, 0.42, CREAM, PEACOCK),
            Coat::Stone => finish([0.60, 0.53, 0.40], 0.80, 0.0),
            Coat::Setts => setts(),
            Coat::Iron => finish(VERDIGRIS, 0.42, 0.25),
            Coat::Scales => scales(),
            Coat::Patina => finish(PATINA, 0.62, 0.15),
            Coat::Brass => finish(BRASS, 0.26, 0.72),
            Coat::OldBrass => finish([0.60, 0.33, 0.085], 0.40, 0.65),
            Coat::Copper => finish(COPPER, 0.27, 0.70),
            Coat::Steel => finish([0.075, 0.115, 0.165], 0.34, 0.60),
            Coat::Walnut => finish(WALNUT, 0.48, 0.0),
            Coat::Boards(wide) => boards(wide, WALNUT, 0.55),
            Coat::Amber => glass([0.86, 0.36, 0.035], [1.0, 0.66, 0.29], 1.45),
            Coat::Sea => glass([0.060, 0.42, 0.28], [0.10, 0.72, 0.40], 0.85),
            Coat::Blue => glass([0.012, 0.215, 0.40], PEACOCK_LIGHT, 1.25),
            Coat::Pane => finish([0.045, 0.105, 0.105], 0.08, 0.35),
            Coat::Vault => glass([0.060, 0.42, 0.28], [0.12, 0.66, 0.38], 0.32),
            Coat::Room => glass([0.120, 0.200, 0.195], GAS, 1.35),
            Coat::Dark => finish([0.024, 0.022, 0.020], 0.9, 0.0),
            Coat::Dial => glass([0.88, 0.84, 0.72], [1.0, 0.76, 0.42], 1.15),
            Coat::Face => finish([0.88, 0.84, 0.72], 0.35, 0.0),
            Coat::Ink => finish([0.030, 0.024, 0.022], 0.5, 0.0),
            Coat::Lamp => glow(GAS, 1.7),
            Coat::NightLamp => lit_from_dusk(glow(GAS, 1.8)),
            Coat::Fire => glow(EMBER, 2.2),
            Coat::Silk => finish([0.72, 0.58, 0.34], 0.50, 0.0),
            Coat::RedSilk => finish([0.30, 0.030, 0.024], 0.46, 0.0),
            Coat::Rope => finish([0.50, 0.36, 0.17], 0.9, 0.0),
            Coat::Velvet => finish([0.26, 0.016, 0.026], 0.95, 0.0),
            Coat::Coal => coal(),
            Coat::Leaf => finish([0.115, 0.285, 0.060], 0.8, 0.0),
            Coat::Water => finish([0.030, 0.200, 0.215], 0.06, 0.25),
            Coat::Rust => sheet(MetalStyle::Hammered, [0.46, 0.185, 0.070], 0.75),
            Coat::OldPlate => sheet(MetalStyle::Riveted, [0.50, 0.225, 0.120], 0.35),
            Coat::Tin => finish([0.44, 0.46, 0.44], 0.45, 0.5),
            Coat::Deal(wide) => boards(wide, [0.50, 0.300, 0.130], 0.85),
            Coat::Canvas => cloth([0.60, 0.44, 0.24]),
            Coat::Buff => buff_brick(),
            Coat::Milk => finish([0.86, 0.84, 0.76], 0.42, 0.0),
            Coat::Blueblack => finish([0.040, 0.062, 0.085], 0.45, 0.4),
        }
    }
}

/// Glazed tiles 0.30 m by 0.15 m, their joints a darker shade of the glaze.
/// Not so smooth that a low sun lights a whole wall like a lamp.
pub(super) fn tiles(color: [f32; 3], joint: [f32; 3]) -> SovereignMaterialSettings {
    textured(
        0.48,
        0.0,
        1.0 / 1.2,
        SovereignTextureConfig::Brick(SovereignBrickConfig {
            scale: Fp64(8.0),
            aspect_ratio: Fp64(0.5),
            row_offset: Fp64(0.5),
            cell_variance: Fp64(0.08),
            mortar_size: Fp64(0.05),
            color_brick: Fp3(color),
            color_mortar: Fp3(joint),
            normal_strength: Fp(2.2),
            ..Default::default()
        }),
    )
}

/// The buff brick of the industrial park.
fn buff_brick() -> SovereignMaterialSettings {
    textured(
        0.62,
        0.0,
        1.0 / 0.96,
        SovereignTextureConfig::Brick(SovereignBrickConfig {
            scale: Fp64(12.0),
            aspect_ratio: Fp64(1.0 / 3.0),
            row_offset: Fp64(0.5),
            cell_variance: Fp64(0.11),
            mortar_size: Fp64(0.06),
            color_brick: Fp3([0.74, 0.50, 0.225]),
            color_mortar: Fp3([0.70, 0.50, 0.265]),
            normal_strength: Fp(2.0),
            ..Default::default()
        }),
    )
}

/// Encaustic tiles of two colours, each this wide.
pub(super) fn laid(
    pattern: EncausticPattern,
    wide: f32,
    a: [f32; 3],
    b: [f32; 3],
) -> SovereignMaterialSettings {
    const TILES: f32 = 4.0;
    textured(
        0.50,
        0.0,
        1.0 / (wide * TILES),
        SovereignTextureConfig::Encaustic(SovereignEncausticConfig {
            pattern,
            scale: Fp64(TILES.into()),
            grout_width: Fp64(0.03),
            color_a: Fp3(a),
            color_b: Fp3(b),
            color_grout: Fp3(tint(a, [0.55; 3])),
            normal_strength: Fp(1.0),
            ..Default::default()
        }),
    )
}

/// Copper in fish scales a hand across, gone pale; dull, as a roof must be.
pub(super) fn scales() -> SovereignMaterialSettings {
    textured(
        0.80,
        0.10,
        1.0 / 1.5,
        SovereignTextureConfig::Shingle(SovereignShingleConfig {
            scale: Fp64(6.0),
            shape_profile: Fp64(0.95),
            overlap: Fp64(0.45),
            moss_level: Fp64(0.0),
            color_tile: Fp3(PATINA),
            color_grout: Fp3([0.012, 0.075, 0.062]),
            normal_strength: Fp(4.5),
            ..Default::default()
        }),
    )
}

/// Sheet metal, `worn` of it rusted away.
fn sheet(style: MetalStyle, color: [f32; 3], worn: f64) -> SovereignMaterialSettings {
    textured(
        0.92,
        0.20,
        0.80,
        SovereignTextureConfig::Metal(SovereignMetalConfig {
            style,
            roughness: Fp64(0.85),
            metallic: Fp(0.2),
            rust_level: Fp64(worn),
            color_metal: Fp3(color),
            color_rust: Fp3([0.55, 0.175, 0.045]),
            weathering: ageing::corroded(0x51, 0.6),
            normal_strength: Fp(2.0),
            ..Default::default()
        }),
    )
}

/// Boards each this wide, their grain along them.
fn boards(wide: f32, color: [f32; 3], rough: f32) -> SovereignMaterialSettings {
    const BOARDS: f32 = 4.0;
    textured(
        rough,
        0.0,
        1.0 / (wide * BOARDS),
        SovereignTextureConfig::Plank(SovereignPlankConfig {
            plank_count: Fp64(BOARDS.into()),
            stagger: Fp64(0.0),
            knot_density: Fp64(0.10),
            color_wood_light: Fp3(tint(color, [1.3, 1.25, 1.15])),
            color_wood_dark: Fp3(tint(color, [0.62, 0.58, 0.52])),
            ..Default::default()
        }),
    )
}

/// Glass of this colour, and the light of a gas flame behind it from dusk.
fn glass(color: [f32; 3], light: [f32; 3], strength: f32) -> SovereignMaterialSettings {
    SovereignMaterialSettings {
        emission_color: Fp3(light),
        emission_strength: Fp(strength),
        dusk_to_dawn: true,
        ..finish(color, 0.16, 0.0)
    }
}

/// Coarse cloth.
fn cloth(color: [f32; 3]) -> SovereignMaterialSettings {
    textured(
        0.72,
        0.0,
        0.9,
        SovereignTextureConfig::Fabric(SovereignFabricConfig {
            color_warp: Fp3(color),
            color_weft: Fp3(tint(color, [0.86; 3])),
            ..Default::default()
        }),
    )
}

/// Hexagonal setts, warm and pale.
fn setts() -> SovereignMaterialSettings {
    textured(
        0.85,
        0.0,
        0.55,
        SovereignTextureConfig::Pavers(SovereignPaversConfig {
            layout: PaversLayout::Hexagonal,
            scale: Fp64(6.0),
            grout_width: Fp64(0.05),
            cell_variance: Fp64(0.14),
            color_stone: Fp3([0.50, 0.43, 0.32]),
            color_grout: Fp3([0.22, 0.18, 0.13]),
            normal_strength: Fp(2.0),
            ..Default::default()
        }),
    )
}

fn coal() -> SovereignMaterialSettings {
    textured(
        0.45,
        0.10,
        1.1,
        SovereignTextureConfig::Gravel(SovereignGravelConfig {
            scale: Fp64(10.0),
            color_stone: Fp3([0.050, 0.050, 0.056]),
            color_dark: Fp3([0.010, 0.010, 0.012]),
            color_fines: Fp3([0.024, 0.023, 0.024]),
            normal_strength: Fp(6.0),
            ..Default::default()
        }),
    )
}
