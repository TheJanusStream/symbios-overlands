//! What the festival is finished in (#972): one palette for every piece of
//! the kit, so that a stadium, a boathouse and a goal read as one summer.
//!
//! The white is a cool one, of painted steel and tent cloth in open air. On
//! it run four bands, always in the same order from the top: sky, leaf,
//! yellow and orange, the first two broad in the whole set and the last one
//! a spice. The dark of an opening is a night blue, never black. By night
//! the masts burn white, the rooms warm, and the tents glow like lanterns.
//!
//! A surface with a texture leaves its base colour white and lets the
//! texture carry the colour, for a base colour multiplies its texture.

use bevy_symbios_texture::pavers::PaversLayout;

use crate::items::street::lit_from_dusk;
use crate::items::util::{finish, from_dusk, glow, textured, tint};
use crate::pds::{
    Fp, Fp3, Fp64, SovereignGravelConfig, SovereignMaterialSettings, SovereignPaversConfig,
    SovereignPlankConfig, SovereignStuccoConfig, SovereignTextureConfig,
};

pub(super) const WHITE: [f32; 3] = [0.86, 0.89, 0.92];
/// The Wave's four, from the top.
pub(super) const SKY: [f32; 3] = [0.13, 0.47, 0.80];
pub(super) const LEAF: [f32; 3] = [0.27, 0.56, 0.08];
pub(super) const YELLOW: [f32; 3] = [0.98, 0.70, 0.05];
pub(super) const ORANGE: [f32; 3] = [0.95, 0.33, 0.03];
/// The deeper blue and green that stand behind them.
pub(super) const DEEP: [f32; 3] = [0.03, 0.17, 0.48];
pub(super) const PINE: [f32; 3] = [0.03, 0.25, 0.11];
pub(super) const NIGHT: [f32; 3] = [0.02, 0.05, 0.12];
/// The light of a room, and of a mast.
pub(super) const WARM: [f32; 3] = [1.0, 0.62, 0.24];
pub(super) const FLOOD: [f32; 3] = [1.0, 0.95, 0.84];

/// What a part is finished in.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(in crate::items) enum Coat {
    /// Painted steel and cloth, and the same white as render on a wall.
    White,
    Render,
    /// The Wave's four, and the two deeper ones.
    Sky,
    Leaf,
    Yellow,
    Orange,
    Deep,
    Pine,
    /// The dark of an opening, a joint, a board behind lamps.
    Night,
    /// The pale sheets of a tent roof, which glow from dusk.
    Acrylic,
    Ice,
    /// The Wave's four as tent cloth, which the light under it shines
    /// through from dusk.
    SkyCloth,
    LeafCloth,
    YellowCloth,
    OrangeCloth,
    /// Bare metal, a cable, a chain.
    Silver,
    /// Red clay to run on, turf in its two mown greens, chalk, paving,
    /// asphalt, pale gravel.
    Clay,
    Turf,
    Mown,
    Chalk,
    Paving,
    Asphalt,
    Grit,
    /// Ash wood.
    Ash,
    Rubber,
    /// A pane by day and a room behind it from dusk.
    Room,
    /// A lamp of a floodlight, a warm lamp, and a dot of a score board.
    Flood,
    Lamp,
    Dot,
    /// Leaves, old and young.
    Shade,
    Fresh,
    /// The poor ground's paint, matt and a little paler. It is bright still,
    /// for a poor world lays its own grime over it.
    OldWhite,
    OldSky,
    OldLeaf,
    OldYellow,
    OldOrange,
    /// Cups and medals.
    Gold,
}

/// The Wave, from the top.
pub(in crate::items) const BANDS: [Coat; 4] = [Coat::Sky, Coat::Leaf, Coat::Yellow, Coat::Orange];
/// The same in old paint.
pub(super) const OLD_BANDS: [Coat; 4] = [
    Coat::OldSky,
    Coat::OldLeaf,
    Coat::OldYellow,
    Coat::OldOrange,
];

impl Coat {
    /// The coat as tent cloth that glows from dusk, if it is one of the
    /// Wave's.
    pub(super) fn cloth(self) -> Self {
        match self {
            Coat::Sky => Coat::SkyCloth,
            Coat::Leaf => Coat::LeafCloth,
            Coat::Yellow => Coat::YellowCloth,
            Coat::Orange => Coat::OrangeCloth,
            other => other,
        }
    }
}

impl From<Coat> for SovereignMaterialSettings {
    fn from(coat: Coat) -> Self {
        match coat {
            Coat::White => finish(WHITE, 0.42, 0.0),
            Coat::Render => render(WHITE),
            Coat::Sky => finish(SKY, 0.5, 0.0),
            Coat::Leaf => finish(LEAF, 0.5, 0.0),
            Coat::Yellow => finish(YELLOW, 0.5, 0.0),
            Coat::Orange => finish(ORANGE, 0.5, 0.0),
            Coat::Deep => finish(DEEP, 0.5, 0.0),
            Coat::Pine => finish(PINE, 0.55, 0.0),
            Coat::Night => finish(NIGHT, 0.6, 0.0),
            Coat::Acrylic => sheet([0.80, 0.90, 0.95], 0.55),
            Coat::Ice => sheet([0.56, 0.78, 0.90], 0.45),
            Coat::SkyCloth => sheet(SKY, 0.8),
            Coat::LeafCloth => sheet(LEAF, 0.7),
            Coat::YellowCloth => sheet(YELLOW, 0.55),
            Coat::OrangeCloth => sheet(ORANGE, 0.65),
            Coat::Silver => finish([0.70, 0.73, 0.77], 0.35, 0.55),
            Coat::Clay => grit([0.56, 0.17, 0.075], 60.0),
            Coat::Turf => grit([0.155, 0.36, 0.055], 44.0),
            Coat::Mown => grit([0.245, 0.47, 0.085], 44.0),
            Coat::Chalk => finish([0.90, 0.91, 0.90], 0.9, 0.0),
            Coat::Paving => paving(),
            Coat::Asphalt => grit([0.155, 0.165, 0.185], 62.0),
            Coat::Grit => grit([0.70, 0.68, 0.62], 40.0),
            Coat::Ash => boards([0.72, 0.52, 0.31]),
            Coat::Rubber => finish([0.030, 0.032, 0.038], 0.85, 0.0),
            Coat::Room => room(),
            Coat::Flood => glow(FLOOD, 1.8),
            Coat::Lamp => glow(WARM, 1.7),
            Coat::Dot => glow([1.0, 0.72, 0.10], 1.7),
            Coat::Shade => finish([0.085, 0.245, 0.040], 0.8, 0.0),
            Coat::Fresh => finish([0.30, 0.50, 0.075], 0.75, 0.0),
            Coat::OldWhite => finish([0.84, 0.84, 0.79], 0.8, 0.0),
            Coat::OldSky => finish([0.17, 0.50, 0.78], 0.85, 0.0),
            Coat::OldLeaf => finish([0.33, 0.60, 0.13], 0.85, 0.0),
            Coat::OldYellow => finish([0.98, 0.74, 0.14], 0.85, 0.0),
            Coat::OldOrange => finish([0.95, 0.38, 0.08], 0.85, 0.0),
            Coat::Gold => finish([0.96, 0.66, 0.16], 0.28, 0.7),
        }
    }
}

/// A clear sheet as the engine can show one: pale by day, and from dusk with
/// the light of what goes on under it.
fn sheet(color: [f32; 3], lit: f32) -> SovereignMaterialSettings {
    from_dusk(SovereignMaterialSettings {
        emission_color: Fp3(tint(color, [1.0, 0.93, 0.80])),
        emission_strength: Fp(lit),
        ..finish(color, 0.3, 0.0)
    })
}

/// A room behind its pane: blue glass by day, warm from dusk.
fn room() -> SovereignMaterialSettings {
    SovereignMaterialSettings {
        base_color: Fp3([0.12, 0.29, 0.42]),
        ..lit_from_dusk(glow(WARM, 1.5))
    }
}

/// Fine white render with a faint cloud in it.
fn render(color: [f32; 3]) -> SovereignMaterialSettings {
    textured(
        0.85,
        0.0,
        0.4,
        SovereignTextureConfig::Stucco(SovereignStuccoConfig {
            color_base: Fp3(color),
            color_shadow: Fp3(tint(color, [0.90, 0.91, 0.93])),
            scale: Fp64(6.0),
            normal_strength: Fp(0.8),
            ..Default::default()
        }),
    )
}

/// A ground of fine grains: clay, cut grass, asphalt, `grains` to 1.6 m.
fn grit(color: [f32; 3], grains: f64) -> SovereignMaterialSettings {
    textured(
        0.95,
        0.0,
        0.6,
        SovereignTextureConfig::Gravel(SovereignGravelConfig {
            scale: Fp64(grains),
            color_stone: Fp3(color),
            color_dark: Fp3(tint(color, [0.74; 3])),
            color_fines: Fp3(tint(color, [0.90; 3])),
            normal_strength: Fp(1.2),
            ..Default::default()
        }),
    )
}

/// Pale square slabs, 0.6 m.
fn paving() -> SovereignMaterialSettings {
    textured(
        1.0,
        0.0,
        1.0 / 2.4,
        SovereignTextureConfig::Pavers(SovereignPaversConfig {
            scale: Fp64(4.0),
            grout_width: Fp64(0.022),
            cell_variance: Fp64(0.06),
            roughness: Fp64(0.85),
            color_stone: Fp3([0.70, 0.71, 0.71]),
            color_grout: Fp3([0.47, 0.49, 0.50]),
            layout: PaversLayout::Square,
            normal_strength: Fp(1.3),
            ..Default::default()
        }),
    )
}

/// Narrow oiled boards.
fn boards(color: [f32; 3]) -> SovereignMaterialSettings {
    textured(
        1.0,
        0.0,
        0.7,
        SovereignTextureConfig::Plank(SovereignPlankConfig {
            plank_count: Fp64(10.0),
            // Long boards: joints along them made a wall of bricks of it.
            stagger: Fp64(0.0),
            color_wood_light: Fp3(tint(color, [1.15, 1.13, 1.08])),
            color_wood_dark: Fp3(tint(color, [0.80, 0.77, 0.72])),
            ..Default::default()
        }),
    )
}
