//! The palette of the woodblock print (#972): deep indigo tiles, vermilion
//! lacquer, white plaster, cypress gone silver, gold only at the points, and
//! the four seasons' leaves and blossoms.
//!
//! A print is flat, so most coats are plain colours; a texture stands where
//! a broad surface would look empty without one.

use bevy_symbios_texture::fabric::WeaveKind;

use crate::items::util::{finish, from_dusk, glow, quarter_turn, textured, tint};
use crate::pds::{
    Fp, Fp3, Fp64, SovereignAshlarConfig, SovereignEncausticConfig, SovereignFabricConfig,
    SovereignFurConfig, SovereignGravelConfig, SovereignLichenConfig, SovereignMaterialSettings,
    SovereignMossConfig, SovereignPlankConfig, SovereignShingleConfig, SovereignStuccoConfig,
    SovereignTextureConfig,
};

const HINOKI: [f32; 3] = [0.66, 0.42, 0.20];
const SILVER: [f32; 3] = [0.42, 0.37, 0.31];
const CEDAR: [f32; 3] = [0.115, 0.064, 0.038];
const PLASTER: [f32; 3] = [0.86, 0.83, 0.75];

/// What a part is made of.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::items) enum Coat {
    /// A tile roof: its hollow tiles, the round ribs over their seams, the
    /// round end of each row, and the white mortar under the ridges.
    Tile,
    Rib,
    TileEnd,
    Mortar,
    /// A roof of cypress bark, and its thick cut edge.
    Cypress,
    CypressEdge,
    /// Bark in a small piece: a plain coat in the roof's mean colour.
    CypressPlain,
    /// A roof of straw, new and old, and the cut edge of its layers.
    Thatch,
    OldThatch,
    ThatchEdge,
    OldEdge,
    /// Boards of a width in metres, and the same wood plain: hinoki, cypress
    /// gone silver, dark cedar.
    Hinoki(f32),
    HinokiPlain,
    Silver(f32),
    SilverStaves(f32),
    SilverPlain,
    CedarStaves(f32),
    CedarPlain,
    /// Lacquer: vermilion, its shadow, black; and the green of a lattice.
    Vermilion,
    DeepRed,
    Black,
    Lattice,
    /// White plaster, the same as a plain paint, ochre earth, red earth.
    Plaster,
    White,
    Earth,
    /// The same where a stone of a wall is small and a record full.
    EarthPlain,
    RedEarth,
    /// Metals.
    Gold,
    Verdigris,
    Iron,
    /// Paper with a light behind it from dusk on, and a lit lantern's.
    Paper,
    Lantern,
    /// A lantern's in a room, where one reads by it.
    RoomLantern,
    /// A screen's paper from within: white, the day behind it.
    Screen,
    /// Coals, seen in a stove's mouth.
    Embers,
    /// Cloth: indigo, madder, undyed.
    Indigo,
    Madder,
    Undyed,
    /// Stone: granite with lichen, dressed blocks, plain, dark, moss on it,
    /// raked gravel.
    Granite,
    Blocks,
    Stone,
    /// Dark tiles set on the diagonal in raised white joints.
    Namako,
    DarkStone,
    Moss,
    Gravel,
    /// Pine needles in the shade and in the light, and bark.
    Pine,
    PineLight,
    Bark,
    /// Blossoms and leaves of the seasons.
    Cherry,
    CherryLight,
    Maple,
    MapleDeep,
    Wisteria,
    WisteriaLight,
    Leaf,
    LeafLight,
    /// Bamboo, green and seasoned, and the black cord that ties it.
    Bamboo,
    OldBamboo,
    Cord,
    /// Still water, and the pale line of a ripple on it.
    Water,
    Ripple,
    KoiOrange,
    Persimmon,
    Straw,
    StrawPlain,
    /// Mats of rush, their weave along X and along Z; beaten earth; a ceiling
    /// of cedar boards this wide.
    Mat,
    MatAcross,
    Beaten,
    CedarBoards(f32),
    /// Gold leaf on paper, and the colours of sweets: blossom and green tea.
    GoldLeaf,
    Blush,
    Tea,
    /// The dark of a room.
    Dark,
}

impl From<Coat> for SovereignMaterialSettings {
    fn from(coat: Coat) -> Self {
        match coat {
            Coat::Tile => finish([0.050, 0.090, 0.185], 0.90, 0.0),
            Coat::Rib => finish([0.088, 0.150, 0.285], 0.86, 0.0),
            Coat::TileEnd => finish([0.36, 0.44, 0.56], 0.7, 0.0),
            Coat::Mortar => finish([0.80, 0.80, 0.78], 0.85, 0.0),
            Coat::Cypress => bark_roof(),
            Coat::CypressEdge => finish([0.150, 0.092, 0.056], 0.9, 0.0),
            Coat::CypressPlain => finish([0.215, 0.140, 0.092], 0.95, 0.0),
            Coat::Thatch => straw(3.2, [0.36, 0.23, 0.080], [0.80, 0.60, 0.27]),
            Coat::OldThatch => straw(3.2, [0.185, 0.130, 0.070], [0.48, 0.38, 0.23]),
            Coat::ThatchEdge => finish([0.455, 0.345, 0.175], 0.95, 0.0),
            Coat::OldEdge => finish([0.290, 0.225, 0.140], 0.95, 0.0),
            Coat::Hinoki(wide) => boards(HINOKI, wide),
            Coat::HinokiPlain => finish(HINOKI, 0.7, 0.0),
            Coat::Silver(wide) => boards(SILVER, wide),
            Coat::SilverStaves(wide) => quarter_turn(boards(SILVER, wide)),
            Coat::SilverPlain => finish(SILVER, 0.8, 0.0),
            Coat::CedarStaves(wide) => quarter_turn(boards(CEDAR, wide)),
            Coat::CedarPlain => finish(CEDAR, 0.7, 0.0),
            Coat::Vermilion => finish([0.70, 0.085, 0.022], 0.42, 0.0),
            Coat::DeepRed => finish([0.33, 0.030, 0.014], 0.5, 0.0),
            Coat::Black => finish([0.022, 0.020, 0.024], 0.35, 0.0),
            Coat::Lattice => finish([0.060, 0.245, 0.165], 0.6, 0.0),
            Coat::Plaster => plaster(PLASTER),
            Coat::White => finish(PLASTER, 0.85, 0.0),
            Coat::Earth => plaster([0.62, 0.40, 0.17]),
            Coat::EarthPlain => finish([0.585, 0.375, 0.158], 0.9, 0.0),
            Coat::RedEarth => plaster([0.46, 0.125, 0.062]),
            Coat::Gold => finish([1.0, 0.63, 0.16], 0.32, 0.7),
            Coat::Verdigris => finish([0.17, 0.40, 0.33], 0.62, 0.25),
            Coat::Iron => finish([0.060, 0.062, 0.070], 0.55, 0.35),
            Coat::Paper => from_dusk(paper([0.90, 0.83, 0.66], [1.0, 0.60, 0.22], 0.85)),
            Coat::Lantern => paper([0.95, 0.70, 0.38], [1.0, 0.46, 0.12], 1.5),
            Coat::Indigo => cloth([0.030, 0.070, 0.215], [0.048, 0.105, 0.290]),
            Coat::Madder => cloth([0.52, 0.060, 0.032], [0.62, 0.090, 0.048]),
            Coat::Undyed => cloth([0.84, 0.78, 0.64], [0.74, 0.67, 0.52]),
            Coat::Granite => granite([0.31, 0.31, 0.305]),
            Coat::Blocks => blocks(),
            Coat::Stone => finish([0.40, 0.40, 0.385], 0.92, 0.0),
            Coat::Namako => textured(
                0.55,
                0.0,
                0.8,
                SovereignTextureConfig::Encaustic(SovereignEncausticConfig {
                    pattern: bevy_symbios_texture::encaustic::EncausticPattern::Diamond,
                    color_a: Fp3([0.075, 0.090, 0.130]),
                    color_b: Fp3([0.055, 0.066, 0.100]),
                    color_grout: Fp3([0.86, 0.85, 0.80]),
                    scale: Fp64(3.0),
                    ..Default::default()
                }),
            ),
            Coat::DarkStone => finish([0.155, 0.160, 0.170], 0.92, 0.0),
            Coat::Moss => tufts(
                [0.060, 0.135, 0.024],
                [0.24, 0.36, 0.060],
                [0.32, 0.34, 0.085],
                0.9,
            ),
            Coat::Gravel => gravel(),
            Coat::Pine => tufts(
                [0.010, 0.050, 0.030],
                [0.050, 0.150, 0.062],
                [0.090, 0.180, 0.060],
                1.5,
            ),
            Coat::PineLight => tufts(
                [0.022, 0.085, 0.040],
                [0.120, 0.270, 0.085],
                [0.190, 0.310, 0.090],
                1.5,
            ),
            Coat::Bark => finish([0.125, 0.078, 0.054], 0.95, 0.0),
            Coat::Cherry => tufts(
                [0.62, 0.22, 0.30],
                [0.93, 0.58, 0.63],
                [0.98, 0.80, 0.80],
                1.3,
            ),
            Coat::CherryLight => tufts(
                [0.86, 0.50, 0.55],
                [1.0, 0.82, 0.82],
                [1.0, 0.93, 0.90],
                1.3,
            ),
            Coat::Maple => tufts(
                [0.34, 0.024, 0.012],
                [0.78, 0.120, 0.020],
                [0.90, 0.300, 0.030],
                1.4,
            ),
            Coat::MapleDeep => tufts(
                [0.17, 0.010, 0.012],
                [0.46, 0.040, 0.018],
                [0.62, 0.090, 0.020],
                1.4,
            ),
            Coat::Wisteria => finish([0.30, 0.17, 0.62], 0.8, 0.0),
            Coat::WisteriaLight => finish([0.62, 0.47, 0.86], 0.8, 0.0),
            Coat::Leaf => finish([0.055, 0.190, 0.050], 0.75, 0.0),
            Coat::LeafLight => finish([0.200, 0.380, 0.075], 0.75, 0.0),
            Coat::Bamboo => finish([0.235, 0.385, 0.105], 0.5, 0.0),
            Coat::OldBamboo => finish([0.66, 0.48, 0.205], 0.5, 0.0),
            Coat::Cord => finish([0.032, 0.026, 0.024], 0.95, 0.0),
            Coat::Water => finish([0.014, 0.092, 0.150], 0.30, 0.0),
            Coat::Ripple => finish([0.34, 0.56, 0.62], 0.3, 0.0),
            Coat::KoiOrange => finish([0.92, 0.21, 0.020], 0.35, 0.0),
            Coat::Persimmon => finish([0.90, 0.25, 0.020], 0.45, 0.0),
            Coat::Straw => straw(4.0, [0.42, 0.28, 0.085], [0.88, 0.68, 0.30]),
            Coat::StrawPlain => finish([0.72, 0.52, 0.21], 0.95, 0.0),
            Coat::RoomLantern => paper([0.96, 0.84, 0.62], [1.0, 0.70, 0.36], 1.3),
            Coat::Screen => SovereignMaterialSettings {
                base_color: Fp3([0.90, 0.86, 0.76]),
                roughness: Fp(0.95),
                metallic: Fp(0.0),
                ..glow([1.0, 0.95, 0.84], 0.10)
            },
            Coat::Embers => glow([1.0, 0.30, 0.05], 3.0),
            Coat::Mat => rush(),
            Coat::MatAcross => quarter_turn(rush()),
            Coat::Beaten => plaster([0.30, 0.225, 0.155]),
            Coat::CedarBoards(wide) => boards([0.21, 0.125, 0.075], wide),
            Coat::GoldLeaf => finish([0.83, 0.59, 0.20], 0.48, 0.25),
            Coat::Blush => finish([0.90, 0.46, 0.50], 0.55, 0.0),
            Coat::Tea => finish([0.36, 0.50, 0.17], 0.55, 0.0),
            Coat::Dark => finish([0.020, 0.016, 0.016], 0.95, 0.0),
        }
    }
}

/// A plastered wall, a little cloudy.
pub(super) fn plaster(color: [f32; 3]) -> SovereignMaterialSettings {
    textured(
        0.9,
        0.0,
        0.4,
        SovereignTextureConfig::Stucco(SovereignStuccoConfig {
            color_base: Fp3(color),
            color_shadow: Fp3(tint(color, [0.80, 0.78, 0.74])),
            scale: Fp64(5.0),
            normal_strength: Fp(0.9),
            ..Default::default()
        }),
    )
}

/// Boards `wide` metres each in unbroken lengths.
pub(super) fn boards(color: [f32; 3], wide: f32) -> SovereignMaterialSettings {
    const COUNT: f32 = 4.0;
    textured(
        0.8,
        0.0,
        1.0 / (wide * COUNT),
        SovereignTextureConfig::Plank(SovereignPlankConfig {
            plank_count: Fp64(COUNT.into()),
            stagger: Fp64(0.0),
            knot_density: Fp64(0.06),
            joint_width: Fp64(0.06),
            color_wood_light: Fp3(tint(color, [1.14, 1.15, 1.17])),
            color_wood_dark: Fp3(tint(color, [0.70, 0.66, 0.62])),
            normal_strength: Fp(2.4),
            ..Default::default()
        }),
    )
}

/// Paper with a flame behind it.
fn paper(color: [f32; 3], light: [f32; 3], strength: f32) -> SovereignMaterialSettings {
    SovereignMaterialSettings {
        base_color: Fp3(color),
        roughness: Fp(0.9),
        metallic: Fp(0.0),
        ..glow(light, strength)
    }
}

/// Bark laid in courses a hand's breadth thin.
fn bark_roof() -> SovereignMaterialSettings {
    textured(
        0.95,
        0.0,
        0.55,
        SovereignTextureConfig::Shingle(SovereignShingleConfig {
            scale: Fp64(14.0),
            shape_profile: Fp64(0.0),
            overlap: Fp64(0.55),
            moss_level: Fp64(0.12),
            color_tile: Fp3([0.250, 0.165, 0.110]),
            color_grout: Fp3([0.105, 0.064, 0.042]),
            normal_strength: Fp(2.6),
            ..Default::default()
        }),
    )
}

/// Straw that hangs down a slope.
fn straw(tiles: f32, root: [f32; 3], tip: [f32; 3]) -> SovereignMaterialSettings {
    textured(
        1.0,
        0.0,
        tiles / 4.0,
        SovereignTextureConfig::Fur(SovereignFurConfig {
            density: Fp64(26.0),
            length: Fp64(0.55),
            curl: Fp64(0.12),
            color_root: Fp3(root),
            color_tip: Fp3(tip),
            ..Default::default()
        }),
    )
}

fn cloth(warp: [f32; 3], weft: [f32; 3]) -> SovereignMaterialSettings {
    textured(
        0.95,
        0.0,
        2.4,
        SovereignTextureConfig::Fabric(SovereignFabricConfig {
            weave: WeaveKind::Plain,
            thread_count: Fp64(24.0),
            fuzz: Fp64(0.4),
            color_warp: Fp3(warp),
            color_weft: Fp3(weft),
            ..Default::default()
        }),
    )
}

/// Rush woven tight on a thread: fine ribs of a pale straw green.
fn rush() -> SovereignMaterialSettings {
    textured(
        0.85,
        0.0,
        1.6,
        SovereignTextureConfig::Fabric(SovereignFabricConfig {
            weave: WeaveKind::Plain,
            thread_count: Fp64(48.0),
            fuzz: Fp64(0.15),
            color_warp: Fp3([0.50, 0.47, 0.235]),
            color_weft: Fp3([0.60, 0.55, 0.30]),
            ..Default::default()
        }),
    )
}

fn granite(color: [f32; 3]) -> SovereignMaterialSettings {
    textured(
        0.95,
        0.0,
        0.9,
        SovereignTextureConfig::Lichen(SovereignLichenConfig {
            coverage: Fp64(0.16),
            patch_scale: Fp64(4.0),
            color_rock: Fp3(color),
            color_lichen_a: Fp3([0.30, 0.36, 0.22]),
            color_lichen_b: Fp3([0.50, 0.50, 0.42]),
            color_rim: Fp3([0.42, 0.43, 0.38]),
            grain_strength: Fp64(0.28),
            relief: Fp64(0.25),
            normal_strength: Fp(1.8),
            ..Default::default()
        }),
    )
}

/// Dressed stones, close-jointed.
fn blocks() -> SovereignMaterialSettings {
    textured(
        0.95,
        0.0,
        0.5,
        SovereignTextureConfig::Ashlar(SovereignAshlarConfig {
            color_stone: Fp3([0.47, 0.465, 0.44]),
            color_mortar: Fp3([0.19, 0.19, 0.175]),
            normal_strength: Fp(2.4),
            ..Default::default()
        }),
    )
}

fn gravel() -> SovereignMaterialSettings {
    textured(
        0.95,
        0.0,
        1.2,
        SovereignTextureConfig::Gravel(SovereignGravelConfig {
            color_stone: Fp3([0.66, 0.65, 0.61]),
            color_dark: Fp3([0.44, 0.43, 0.41]),
            color_fines: Fp3([0.52, 0.51, 0.47]),
            normal_strength: Fp(1.6),
            ..Default::default()
        }),
    )
}

/// What grows in tufts: needles, moss, a head of blossom.
fn tufts(deep: [f32; 3], tip: [f32; 3], dry: [f32; 3], scale: f32) -> SovereignMaterialSettings {
    textured(
        1.0,
        0.0,
        scale,
        SovereignTextureConfig::Moss(SovereignMossConfig {
            cushion_scale: Fp64(6.0),
            color_deep: Fp3(deep),
            color_tip: Fp3(tip),
            color_dry: Fp3(dry),
            dry_patches: Fp64(0.25),
            normal_strength: Fp(4.0),
            ..Default::default()
        }),
    )
}
