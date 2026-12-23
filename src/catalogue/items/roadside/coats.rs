//! What the strip is finished in (#972): the paint chart of the old highway
//! in 1956, seen at dusk.
//!
//! Porcelain enamel in cream, cherry and mint for whole faces; the colours of
//! a sunset - amber, orange, rose - in stripes and on shades; stainless steel
//! in bands; a deep violet dusk behind every picture in neon, so that the
//! tubes show by day as well. At the foot lies red desert dust. The poor end
//! of the strip has the same paints, sun-bleached, over rust and driftwood.
//!
//! Small parts take the plain paints: every textured part costs a record 200
//! bytes and more. A surface with a texture leaves its base colour white.

use bevy_symbios_texture::encaustic::EncausticPattern;

use crate::catalogue::items::util::{finish, glow, textured, tint};
use crate::pds::{
    Fp, Fp3, Fp64, SovereignAsphaltConfig, SovereignBrickConfig, SovereignConcreteConfig,
    SovereignCorrugatedConfig, SovereignEncausticConfig, SovereignFabricConfig,
    SovereignMaterialSettings, SovereignPlankConfig, SovereignSandConfig, SovereignStuccoConfig,
    SovereignTextureConfig, SovereignWindowConfig,
};

/// The enamels.
pub(super) const CREAM: [f32; 3] = [0.84, 0.73, 0.53];
pub(super) const CHERRY: [f32; 3] = [0.60, 0.030, 0.040];
pub(super) const MINT: [f32; 3] = [0.33, 0.68, 0.55];
pub(super) const SUNSET: [f32; 3] = [0.90, 0.24, 0.045];
pub(super) const AMBER: [f32; 3] = [0.93, 0.55, 0.07];
pub(super) const ROSE: [f32; 3] = [0.85, 0.30, 0.25];
/// The sky behind a neon picture.
pub(super) const DUSK: [f32; 3] = [0.055, 0.035, 0.105];
/// The desert.
pub(super) const DUST: [f32; 3] = [0.47, 0.245, 0.135];
/// The light of the bulbs and of every room.
pub(super) const LAMPLIGHT: [f32; 3] = [1.0, 0.62, 0.26];

/// What a part is finished in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::catalogue::items) enum Coat {
    /// Porcelain enamel, plain.
    Cream,
    Cherry,
    Mint,
    Sunset,
    Amber,
    Rose,
    Dusk,
    /// Any other enamel, and one that has stood in the sun for years.
    Paint([f32; 3]),
    Faded([f32; 3]),
    /// Stainless steel: plain, fluted lengthwise, and what is chromed.
    Steel,
    Fluted,
    Chrome,
    /// Painted structural steel in the shade, tyres, the inside of things.
    Iron,
    Rubber,
    Dark,
    /// The lot: asphalt, poured concrete, the red dust that drifts over both.
    Asphalt,
    Concrete,
    Dust,
    DustFlat,
    /// Sheet iron that rusts.
    Rust,
    /// Boards the sun has bleached, and one plain board; new wood.
    Drift,
    Board,
    Wood,
    /// Striped or plain canvas.
    Canvas([f32; 3]),
    /// Water in the sun, and lit from below at night.
    Water,
    /// Glass that shows the evening sky; a room's glass, lit from dusk.
    Sky,
    Pane,
    /// The far wall of a room one looks into, and what stands in it.
    Room,
    /// Blocks of glass with a light behind them.
    GlassBrick,
    /// The underside of a canopy, washed by its own lamps from dusk.
    Soffit,
    /// Neon tube.
    Pink,
    Green,
    Gold,
    /// A bulb that burns, one that does not, and a lamp's opal glass.
    Bulb,
    Unlit,
    Opal,
    /// A tail lamp, a reflector.
    Ruby,
}

impl From<Coat> for SovereignMaterialSettings {
    fn from(coat: Coat) -> Self {
        match coat {
            Coat::Cream => enamel(CREAM),
            Coat::Cherry => enamel(CHERRY),
            Coat::Mint => enamel(MINT),
            Coat::Sunset => enamel(SUNSET),
            Coat::Amber => enamel(AMBER),
            Coat::Rose => enamel(ROSE),
            Coat::Dusk => finish(DUSK, 0.45, 0.0),
            Coat::Paint(color) => enamel(color),
            Coat::Faded(color) => finish(color, 0.85, 0.0),
            Coat::Steel => finish([0.70, 0.73, 0.76], 0.34, 0.5),
            Coat::Fluted => fluted(),
            Coat::Chrome => finish([0.80, 0.82, 0.84], 0.2, 0.7),
            Coat::Iron => finish([0.050, 0.055, 0.065], 0.55, 0.2),
            Coat::Rubber => finish([0.024, 0.023, 0.025], 0.9, 0.0),
            Coat::Dark => finish([0.030, 0.026, 0.030], 0.9, 0.0),
            Coat::Asphalt => asphalt(),
            Coat::Concrete => concrete(),
            Coat::Dust => dust(),
            Coat::DustFlat => finish(DUST, 0.95, 0.0),
            Coat::Rust => finish([0.30, 0.105, 0.040], 0.95, 0.0),
            Coat::Drift => drift(),
            Coat::Board => finish([0.36, 0.285, 0.205], 0.9, 0.0),
            Coat::Wood => finish([0.34, 0.150, 0.060], 0.6, 0.0),
            Coat::Canvas(color) => canvas(color),
            Coat::Water => from_dusk(
                [0.03, 0.42, 0.46],
                0.75,
                finish([0.03, 0.44, 0.48], 0.1, 0.2),
            ),
            Coat::Sky => finish([0.15, 0.27, 0.34], 0.10, 0.35),
            Coat::Pane => from_dusk(LAMPLIGHT, 1.4, Coat::Sky.into()),
            Coat::Room => from_dusk(LAMPLIGHT, 0.75, finish([0.62, 0.44, 0.24], 0.9, 0.0)),
            Coat::GlassBrick => from_dusk([0.42, 0.92, 0.72], 0.42, glass_brick()),
            Coat::Soffit => from_dusk([1.0, 0.70, 0.40], 0.42, finish(CREAM, 0.6, 0.0)),
            Coat::Pink => glow([1.0, 0.10, 0.20], 3.0),
            Coat::Green => glow([0.04, 0.85, 0.60], 2.6),
            Coat::Gold => glow([1.0, 0.42, 0.04], 2.8),
            Coat::Bulb => glow([1.0, 0.66, 0.30], 2.0),
            Coat::Unlit => finish([0.70, 0.58, 0.38], 0.25, 0.0),
            Coat::Opal => glow([1.0, 0.72, 0.40], 1.5),
            Coat::Ruby => glow([1.0, 0.05, 0.03], 1.5),
        }
    }
}

/// Porcelain enamel fired on steel: a hard clean colour with a soft shine.
fn enamel(color: [f32; 3]) -> SovereignMaterialSettings {
    finish(color, 0.42, 0.0)
}

/// `by_day`, which shines in `color` from dusk to dawn.
fn from_dusk(
    color: [f32; 3],
    strength: f32,
    by_day: SovereignMaterialSettings,
) -> SovereignMaterialSettings {
    SovereignMaterialSettings {
        dusk_to_dawn: true,
        emission_color: Fp3(color),
        emission_strength: Fp(strength),
        ..by_day
    }
}

/// Smooth plaster with a faint cloud in it: a wall of many storeys.
pub(super) fn plaster(color: [f32; 3]) -> SovereignMaterialSettings {
    textured(
        0.85,
        0.0,
        0.4,
        SovereignTextureConfig::Stucco(SovereignStuccoConfig {
            color_base: Fp3(color),
            color_shadow: Fp3(tint(color, [0.86, 0.83, 0.82])),
            scale: Fp64(6.0),
            normal_strength: Fp(1.0),
            ..Default::default()
        }),
    )
}

/// A window's frame of bright steel round its panes.
pub(super) fn window(panes: [u32; 2]) -> SovereignMaterialSettings {
    textured(
        0.5,
        0.1,
        1.0,
        SovereignTextureConfig::Window(SovereignWindowConfig {
            panes_x: panes[0],
            panes_y: panes[1],
            frame_width: Fp64(0.05),
            mullion_thickness: Fp64(0.03),
            corner_radius: Fp64(0.0),
            glass_opacity: Fp64(0.1),
            grime_level: Fp64(0.0),
            color_frame: Fp3([0.72, 0.75, 0.76]),
            ..Default::default()
        }),
    )
}

/// Square enamelled panels 0.6 m wide, a thin joint between them.
pub(super) fn panels(color: [f32; 3]) -> SovereignMaterialSettings {
    textured(
        0.75,
        0.0,
        1.0 / 2.4,
        SovereignTextureConfig::Brick(SovereignBrickConfig {
            scale: Fp64(4.0),
            row_offset: Fp64(0.0),
            aspect_ratio: Fp64(1.0),
            mortar_size: Fp64(0.022),
            bevel: Fp64(0.2),
            cell_variance: Fp64(0.05),
            roughness: Fp64(0.5),
            color_brick: Fp3(color),
            color_mortar: Fp3(tint(color, [0.55; 3])),
            normal_strength: Fp(1.2),
            ..Default::default()
        }),
    )
}

/// Blocks of green glass 0.3 m wide in cream joints.
fn glass_brick() -> SovereignMaterialSettings {
    textured(
        0.4,
        0.1,
        1.0 / 1.2,
        SovereignTextureConfig::Brick(SovereignBrickConfig {
            scale: Fp64(4.0),
            row_offset: Fp64(0.0),
            aspect_ratio: Fp64(1.0),
            mortar_size: Fp64(0.075),
            bevel: Fp64(0.6),
            cell_variance: Fp64(0.12),
            roughness: Fp64(0.5),
            color_brick: Fp3([0.36, 0.70, 0.60]),
            color_mortar: Fp3(CREAM),
            normal_strength: Fp(2.5),
            ..Default::default()
        }),
    )
}

/// Tiles 0.3 m wide, every other one cream.
pub(super) fn checker(color: [f32; 3]) -> SovereignMaterialSettings {
    textured(
        0.6,
        0.0,
        1.0 / 1.2,
        SovereignTextureConfig::Encaustic(SovereignEncausticConfig {
            scale: Fp64(4.0),
            pattern: EncausticPattern::Checkerboard,
            grout_width: Fp64(0.02),
            color_a: Fp3(color),
            color_b: Fp3(CREAM),
            color_grout: Fp3(tint(CREAM, [0.5; 3])),
            ..Default::default()
        }),
    )
}

/// Stainless sheet rolled in flutes of 0.09 m that run along the wall.
fn fluted() -> SovereignMaterialSettings {
    let mut m = textured(
        0.5,
        0.35,
        1.0 / 0.72,
        SovereignTextureConfig::Corrugated(SovereignCorrugatedConfig {
            ridges: Fp64(8.0),
            ridge_depth: Fp64(1.0),
            roughness: Fp64(0.5),
            rust_level: Fp64(0.0),
            metallic: Fp(0.35),
            color_metal: Fp3([0.74, 0.77, 0.80]),
            normal_strength: Fp(5.0),
            ..Default::default()
        }),
    );
    m.uv_rotation = Fp(90.0);
    m
}

/// Roofing sheet, its paint going to rust.
pub(super) fn corrugated(color: [f32; 3]) -> SovereignMaterialSettings {
    textured(
        0.85,
        0.1,
        1.0,
        SovereignTextureConfig::Corrugated(SovereignCorrugatedConfig {
            ridges: Fp64(10.0),
            rust_level: Fp64(0.42),
            metallic: Fp(0.1),
            roughness: Fp64(0.8),
            color_metal: Fp3(color),
            color_rust: Fp3([0.33, 0.12, 0.045]),
            ..Default::default()
        }),
    )
}

/// Blacktop the sun has greyed, stained where cars stand.
fn asphalt() -> SovereignMaterialSettings {
    textured(
        0.95,
        0.0,
        0.35,
        SovereignTextureConfig::Asphalt(SovereignAsphaltConfig {
            color_base: Fp3([0.085, 0.075, 0.080]),
            color_aggregate: Fp3([0.30, 0.25, 0.23]),
            stain_level: Fp64(0.18),
            ..Default::default()
        }),
    )
}

/// Pale poured concrete with a warm cast.
fn concrete() -> SovereignMaterialSettings {
    textured(
        0.92,
        0.0,
        0.42,
        SovereignTextureConfig::Concrete(SovereignConcreteConfig {
            color_base: Fp3([0.56, 0.47, 0.38]),
            color_pit: Fp3([0.40, 0.31, 0.24]),
            formwork_lines: Fp64(2.0),
            formwork_depth: Fp64(0.06),
            pit_density: Fp64(0.08),
            normal_strength: Fp(1.0),
            ..Default::default()
        }),
    )
}

/// Red dust in low ripples.
fn dust() -> SovereignMaterialSettings {
    textured(
        1.0,
        0.0,
        0.5,
        SovereignTextureConfig::Sand(SovereignSandConfig {
            color_crest: Fp3([0.56, 0.255, 0.125]),
            color_trough: Fp3([0.37, 0.140, 0.065]),
            ..Default::default()
        }),
    )
}

/// Upright boards, silver from the sun.
fn drift() -> SovereignMaterialSettings {
    let mut m = textured(
        0.95,
        0.0,
        1.0 / 1.2,
        SovereignTextureConfig::Plank(SovereignPlankConfig {
            plank_count: Fp64(7.0),
            stagger: Fp64(0.0),
            knot_density: Fp64(0.15),
            color_wood_light: Fp3([0.47, 0.375, 0.275]),
            color_wood_dark: Fp3([0.25, 0.185, 0.125]),
            ..Default::default()
        }),
    );
    m.uv_rotation = Fp(90.0);
    m
}

/// Awning cloth, coarse and bleached.
fn canvas(color: [f32; 3]) -> SovereignMaterialSettings {
    textured(
        0.95,
        0.0,
        2.0,
        SovereignTextureConfig::Fabric(SovereignFabricConfig {
            thread_count: Fp64(16.0),
            color_warp: Fp3(color),
            color_weft: Fp3(tint(color, [0.86; 3])),
            ..Default::default()
        }),
    )
}

/// A melon's rind, dark stripes on light.
pub(super) fn melon() -> SovereignMaterialSettings {
    textured(
        0.6,
        0.0,
        2.4,
        SovereignTextureConfig::Plank(SovereignPlankConfig {
            plank_count: Fp64(12.0),
            stagger: Fp64(0.0),
            knot_density: Fp64(0.0),
            grain_warp: Fp64(0.9),
            joint_width: Fp64(0.0),
            color_wood_light: Fp3([0.22, 0.44, 0.12]),
            color_wood_dark: Fp3([0.030, 0.14, 0.035]),
            normal_strength: Fp(0.5),
            ..Default::default()
        }),
    )
}
