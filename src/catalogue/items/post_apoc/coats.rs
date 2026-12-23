//! What the years after are finished in (#972): one palette for every piece
//! of the kit, so that a camp of them reads as one place.
//!
//! The people here patch, paint and plant. What they found is rust orange
//! and pale concrete; what they brought back is colour, whatever was left in
//! the tins: a faded turquoise first, then sun yellow, coral and denim on
//! bone white, and everywhere the green of what they grow. A sheet of old
//! paint shows rust where it has worn through ([`Coat::Worn`]), a new coat
//! is plain ([`Coat::Paint`]).
//!
//! A surface with a texture leaves its base colour white and lets the
//! texture carry the colour, for a base colour multiplies its texture.

use bevy_symbios_texture::metal::MetalStyle;

use crate::catalogue::items::street::lit_from_dusk;
use crate::catalogue::items::util::{ageing, finish, from_dusk, glow, textured, tint};
use crate::pds::{
    Fp, Fp3, Fp64, SovereignBroadleafConfig, SovereignConcreteConfig, SovereignCorrugatedConfig,
    SovereignFabricConfig, SovereignForestFloorConfig, SovereignMaterialSettings,
    SovereignMetalConfig, SovereignMossConfig, SovereignPlankConfig, SovereignSandConfig,
    SovereignStuccoConfig, SovereignTextureConfig,
};

/// The paints in the tins, and what they are painted on. They are a third
/// lighter than they need to be by themselves: there is hardly a peaceful world
/// of this theme, and the finish of a fought-over one takes half of the light
/// and a third of the colour from every plain paint.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::catalogue::items) enum Hue {
    Turquoise,
    Sun,
    Coral,
    Bone,
    Denim,
    Leaf,
    Rust,
    /// A motorway board's blue and a country road's green.
    Way,
    Country,
    Zinc,
    Rose,
}

impl Hue {
    pub const fn rgb(self) -> [f32; 3] {
        match self {
            Hue::Turquoise => [0.110, 0.560, 0.530],
            Hue::Sun => [1.000, 0.600, 0.030],
            Hue::Coral => [0.880, 0.170, 0.070],
            Hue::Bone => [0.930, 0.850, 0.680],
            Hue::Denim => [0.090, 0.270, 0.600],
            Hue::Leaf => [0.300, 0.540, 0.080],
            Hue::Rust => [0.680, 0.235, 0.060],
            Hue::Way => [0.030, 0.220, 0.680],
            Hue::Country => [0.020, 0.340, 0.180],
            Hue::Zinc => [0.560, 0.600, 0.590],
            Hue::Rose => [0.900, 0.420, 0.340],
        }
    }
}

/// What a part is finished in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::catalogue::items) enum Coat {
    /// New paint, flat.
    Paint(Hue),
    /// Old paint on steel, rust where it has worn through.
    Worn(Hue),
    /// Sheet in ribs, painted once, rust along its edges.
    Ribbed(Hue),
    /// Sailcloth, blankets and tarpaulin.
    Cloth(Hue),
    /// Boards this wide, silver from the weather or painted.
    Boards(f32),
    PaintedBoards(Hue, f32),
    /// Planed wood, where it is small.
    Wood,
    /// Poured concrete, warm and pale, its stain in it; and broken faces.
    Concrete,
    Broken,
    /// Trodden ground, garden soil, sand.
    Ground,
    Soil,
    Sand,
    Rubber,
    Dark,
    /// Bare steel that hands keep bright, and a hub cap.
    Steel,
    Chrome,
    Iron,
    /// Glass by day; bottles.
    Glass,
    Bottle,
    Amber,
    Clear,
    /// Leaves: in the light, in the shade, and a young shoot.
    Leaf,
    Shade,
    Shoot,
    /// A sunflower's heart, bark and stems.
    Seeds,
    /// The young petals of a sunflower.
    Lemon,
    Stem,
    Tomato,
    /// A lamp that burns at every hour, one from dusk, a lit room, embers
    /// and a signal.
    Lamp,
    Bulb,
    Room,
    Ember,
    Signal,
    /// Jars of coloured glass over a bulb, and bottle ends in a window with
    /// a lit room behind them; from dusk.
    Berry,
    Mint,
    Green,
    Honey,
    Pale,
}

pub(super) const TURQUOISE: Coat = Coat::Paint(Hue::Turquoise);
pub(super) const SUN: Coat = Coat::Paint(Hue::Sun);
pub(super) const CORAL: Coat = Coat::Paint(Hue::Coral);
pub(super) const BONE: Coat = Coat::Paint(Hue::Bone);
pub(super) const DENIM: Coat = Coat::Paint(Hue::Denim);
pub(super) const RUST: Coat = Coat::Paint(Hue::Rust);

/// The light of jars, headlamps and bulbs run off a windmill.
const WARM: [f32; 3] = [1.0, 0.52, 0.15];
/// Embers and flames.
pub(super) const FIRE: [f32; 3] = [1.0, 0.34, 0.055];
/// The lamp on a masthead.
const SIGNAL: [f32; 3] = [1.0, 0.085, 0.04];

impl From<Coat> for SovereignMaterialSettings {
    fn from(coat: Coat) -> Self {
        match coat {
            Coat::Paint(hue) => finish(hue.rgb(), 0.6, 0.0),
            Coat::Worn(Hue::Rust) => rusted(),
            Coat::Worn(hue) => worn(hue.rgb()),
            Coat::Ribbed(hue) => ribbed(hue.rgb()),
            Coat::Cloth(hue) => cloth(hue.rgb()),
            Coat::Boards(wide) => boards([0.550, 0.430, 0.285], wide),
            Coat::PaintedBoards(hue, wide) => boards(hue.rgb(), wide),
            Coat::Wood => finish([0.520, 0.310, 0.140], 0.8, 0.0),
            Coat::Concrete => concrete(),
            Coat::Broken => finish([0.600, 0.520, 0.420], 0.95, 0.0),
            Coat::Ground => ground(),
            Coat::Soil => finish([0.130, 0.075, 0.040], 0.95, 0.0),
            Coat::Sand => sand(),
            Coat::Rubber => finish([0.026, 0.026, 0.029], 0.85, 0.0),
            Coat::Dark => finish([0.020, 0.018, 0.017], 0.9, 0.0),
            Coat::Steel => finish([0.600, 0.620, 0.620], 0.45, 0.3),
            Coat::Chrome => finish([0.780, 0.790, 0.780], 0.25, 0.65),
            Coat::Iron => finish([0.140, 0.110, 0.100], 0.7, 0.2),
            Coat::Glass => finish([0.055, 0.115, 0.125], 0.15, 0.3),
            Coat::Bottle => finish([0.030, 0.260, 0.110], 0.15, 0.1),
            Coat::Amber => finish([0.480, 0.150, 0.015], 0.15, 0.1),
            Coat::Clear => finish([0.420, 0.620, 0.600], 0.15, 0.1),
            Coat::Leaf => finish([0.170, 0.420, 0.060], 0.8, 0.0),
            Coat::Shade => finish([0.075, 0.240, 0.050], 0.85, 0.0),
            Coat::Shoot => finish([0.420, 0.620, 0.080], 0.8, 0.0),
            Coat::Seeds => finish([0.220, 0.100, 0.040], 0.95, 0.0),
            Coat::Lemon => finish([1.000, 0.740, 0.100], 0.6, 0.0),
            Coat::Stem => finish([0.200, 0.340, 0.070], 0.85, 0.0),
            Coat::Tomato => finish([0.900, 0.080, 0.030], 0.3, 0.0),
            Coat::Lamp => glow(WARM, 1.9),
            Coat::Bulb => from_dusk(glow(WARM, 2.0)),
            Coat::Room => lit_from_dusk(glow([1.0, 0.47, 0.13], 1.5)),
            Coat::Ember => glow(FIRE, 2.2),
            Coat::Signal => glow(SIGNAL, 2.4),
            Coat::Berry => from_dusk(glow([1.0, 0.16, 0.10], 1.7)),
            Coat::Mint => from_dusk(glow([0.10, 0.80, 0.60], 1.5)),
            Coat::Green => from_dusk(glow([0.10, 0.62, 0.20], 1.4)),
            Coat::Honey => from_dusk(glow([1.0, 0.36, 0.05], 1.6)),
            Coat::Pale => from_dusk(glow([0.75, 0.80, 0.55], 1.4)),
        }
    }
}

/// Slabs of rust, orange over brown: the colour of everything nobody has
/// got round to yet.
fn rusted() -> SovereignMaterialSettings {
    textured(
        1.0,
        0.1,
        0.42,
        SovereignTextureConfig::Metal(SovereignMetalConfig {
            style: MetalStyle::Hammered,
            roughness: Fp64(0.9),
            metallic: Fp(0.1),
            rust_level: Fp64(0.7),
            color_metal: Fp3([0.400, 0.150, 0.060]),
            color_rust: Fp3([0.640, 0.225, 0.050]),
            weathering: ageing::corroded(0x15, 0.6),
            normal_strength: Fp(2.0),
            ..Default::default()
        }),
    )
}

/// Paint on steel that has seen some winters.
pub(super) fn worn(color: [f32; 3]) -> SovereignMaterialSettings {
    // Rust in few places and deep in colour: more of it is a cow's hide.
    let mut weathering = ageing::corroded(0x2B, 0.85);
    weathering.corrosion.coverage = Fp(0.055);
    weathering.corrosion.color = Fp3([0.300, 0.105, 0.035]);
    weathering.edge_wear.amount = Fp(0.2);
    textured(
        1.0,
        0.05,
        0.48,
        SovereignTextureConfig::Metal(SovereignMetalConfig {
            style: MetalStyle::Hammered,
            roughness: Fp64(0.62),
            metallic: Fp(0.05),
            rust_level: Fp64(0.05),
            color_metal: Fp3(color),
            color_rust: Fp3([0.420, 0.150, 0.045]),
            weathering,
            normal_strength: Fp(1.2),
            ..Default::default()
        }),
    )
}

/// Corrugated sheet, its ribs 7.5 cm apart, the paint thin on them.
pub(super) fn ribbed(color: [f32; 3]) -> SovereignMaterialSettings {
    const RIBS: f32 = 16.0;
    textured(
        1.0,
        0.05,
        1.0 / (0.075 * RIBS),
        SovereignTextureConfig::Corrugated(SovereignCorrugatedConfig {
            ridges: Fp64(RIBS.into()),
            ridge_depth: Fp64(0.9),
            roughness: Fp64(0.75),
            metallic: Fp(0.05),
            rust_level: Fp64(0.22),
            color_metal: Fp3(color),
            color_rust: Fp3([0.500, 0.180, 0.055]),
            normal_strength: Fp(3.5),
            ..Default::default()
        }),
    )
}

/// A wash of colour on old plaster, cloudy, paler where the rain has run.
pub(super) fn plaster(color: [f32; 3]) -> SovereignMaterialSettings {
    textured(
        0.9,
        0.0,
        0.30,
        SovereignTextureConfig::Stucco(SovereignStuccoConfig {
            color_base: Fp3(color),
            color_shadow: Fp3(tint(color, [0.74, 0.70, 0.66])),
            scale: Fp64(6.0),
            normal_strength: Fp(1.6),
            weathering: ageing::stained(0x31, 0.45),
            ..Default::default()
        }),
    )
}

/// Cloth of a coarse weave.
pub(super) fn cloth(color: [f32; 3]) -> SovereignMaterialSettings {
    textured(
        1.0,
        0.0,
        2.6,
        SovereignTextureConfig::Fabric(SovereignFabricConfig {
            thread_count: Fp64(20.0),
            fuzz: Fp64(0.35),
            color_warp: Fp3(tint(color, [1.12, 1.10, 1.08])),
            color_weft: Fp3(tint(color, [0.82, 0.82, 0.84])),
            normal_strength: Fp(2.0),
            ..Default::default()
        }),
    )
}

/// Boards this wide, their grain along them.
pub(super) fn boards(color: [f32; 3], wide: f32) -> SovereignMaterialSettings {
    const COUNT: f32 = 4.0;
    textured(
        0.95,
        0.0,
        1.0 / (wide * COUNT),
        SovereignTextureConfig::Plank(SovereignPlankConfig {
            plank_count: Fp64(COUNT.into()),
            stagger: Fp64(0.0),
            knot_density: Fp64(0.2),
            color_wood_light: Fp3(tint(color, [1.18, 1.18, 1.18])),
            color_wood_dark: Fp3(tint(color, [0.62, 0.60, 0.58])),
            ..Default::default()
        }),
    )
}

fn concrete() -> SovereignMaterialSettings {
    textured(
        0.95,
        0.0,
        0.36,
        SovereignTextureConfig::Concrete(SovereignConcreteConfig {
            color_base: Fp3([0.720, 0.650, 0.530]),
            color_pit: Fp3([0.460, 0.390, 0.300]),
            formwork_lines: Fp64(2.0),
            formwork_depth: Fp64(0.05),
            pit_density: Fp64(0.12),
            weathering: ageing::stained(0xC0, 0.5),
            ..Default::default()
        }),
    )
}

/// A yard's trodden earth, straw and chips in it.
fn ground() -> SovereignMaterialSettings {
    textured(
        1.0,
        0.0,
        1.1,
        SovereignTextureConfig::ForestFloor(SovereignForestFloorConfig {
            coverage: Fp64(0.35),
            color_humus: Fp3([0.380, 0.265, 0.155]),
            color_leaf: Fp3([0.560, 0.400, 0.220]),
            color_leaf_old: Fp3([0.430, 0.300, 0.165]),
            normal_strength: Fp(1.4),
            ..Default::default()
        }),
    )
}

fn sand() -> SovereignMaterialSettings {
    textured(
        1.0,
        0.0,
        0.5,
        SovereignTextureConfig::Sand(SovereignSandConfig {
            color_crest: Fp3([0.620, 0.480, 0.300]),
            color_trough: Fp3([0.480, 0.350, 0.205]),
            ..Default::default()
        }),
    )
}

/// Leaves close together, for a street's window boxes and beds: deep in the
/// shade, bright at their tips.
pub(super) fn hedge() -> SovereignMaterialSettings {
    textured(
        0.95,
        0.0,
        0.8,
        SovereignTextureConfig::Moss(SovereignMossConfig {
            cushion_scale: Fp64(7.0),
            filament_scale: Fp64(18.0),
            filament_weight: Fp64(0.6),
            color_deep: Fp3([0.045, 0.160, 0.030]),
            color_tip: Fp3([0.330, 0.540, 0.090]),
            color_dry: Fp3([0.500, 0.550, 0.100]),
            dry_patches: Fp64(0.25),
            normal_strength: Fp(3.0),
            ..Default::default()
        }),
    )
}

/// A climber's leaves, five by five on a card with nothing between them:
/// what hangs from a street's balconies.
pub(super) fn climber() -> SovereignMaterialSettings {
    textured(
        0.95,
        0.0,
        1.0,
        SovereignTextureConfig::Broadleaf(SovereignBroadleafConfig {
            seed: 5,
            variant_rows: 5,
            variant_cols: 5,
            color_base: Fp3([0.080, 0.250, 0.040]),
            color_edge: Fp3([0.320, 0.540, 0.080]),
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
