//! What the farm is finished in (#972): one palette for every piece of the
//! kit, a quilt's, laid over the hills at harvest time.
//!
//! Four colours lie in big quiet fields: barn red, buttermilk, indigo and
//! straw gold; pumpkin orange comes in where somebody was pleased with what
//! they had grown. Under them are dry-laid fieldstone, split shakes and boards
//! nobody painted. Only lamps glow, and rooms from dusk.
//!
//! A surface with a texture leaves its base colour white and lets the
//! texture carry the colour, for a base colour multiplies its texture. A
//! part of its own stores its material whole, so what is small wears a flat
//! paint and only broad surfaces a texture.

use crate::catalogue::items::street::lit_from_dusk;
use crate::catalogue::items::util::{
    finish, glow, textured, tile, tiles_per_metre, tint, upright_boards,
};
use crate::pds::{
    Fp, Fp3, Fp64, SovereignCorrugatedConfig, SovereignDryStoneConfig, SovereignFabricConfig,
    SovereignGroundConfig, SovereignMaterialSettings, SovereignPlankConfig, SovereignShingleConfig,
    SovereignTextureConfig, SovereignThatchConfig,
};

/// The quilt's five colours.
pub(super) const RED: [f32; 3] = [0.390, 0.042, 0.027];
pub(super) const MILK: [f32; 3] = [0.860, 0.775, 0.580];
pub(super) const INDIGO: [f32; 3] = [0.050, 0.092, 0.245];
pub(super) const GOLD: [f32; 3] = [0.790, 0.480, 0.095];
pub(super) const ORANGE: [f32; 3] = [0.800, 0.215, 0.022];
/// Boards nobody painted, and oak that is oiled by hands and water.
pub(super) const GREY: [f32; 3] = [0.335, 0.285, 0.230];
pub(super) const OAK: [f32; 3] = [0.270, 0.160, 0.085];
/// Hay, and split cedar on the roofs.
pub(super) const HAY: [f32; 3] = [0.660, 0.470, 0.170];
pub(super) const CEDAR: [f32; 3] = [0.270, 0.190, 0.125];
/// Slates in the blue of a wet day.
pub(super) const SLATE: [f32; 3] = [0.120, 0.122, 0.131];
/// A lamp's flame through its glass.
pub(super) const LAMPLIGHT: [f32; 3] = [1.0, 0.50, 0.13];
/// A room's light behind a window.
const ROOM: [f32; 3] = [1.0, 0.54, 0.18];

/// What a part is finished in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Coat {
    /// Flat paint: trim, shutters, the patches of a quilt.
    Red,
    Milk,
    Indigo,
    Gold,
    Orange,
    /// Boards of 20 cm on end in one of the paints, their joints battened.
    Upright([f32; 3]),
    /// Lap siding in one of the paints, its boards lying along X.
    Lap([f32; 3]),
    /// Wood: plain, and in boards this wide along X or on end.
    Grey,
    Oak,
    Boards([f32; 3], f32),
    OnEnd([f32; 3], f32),
    /// Split shakes, and slates cut to scales, in a colour.
    Shakes([f32; 3]),
    Scales([f32; 3]),
    /// Ribbed tin that rusts away.
    Tin,
    /// Fieldstone laid dry; one stone of it; a dressed step.
    Fieldstone,
    Stone,
    PaleStone,
    /// What was cut and dried.
    Hay,
    Straw,
    Twine,
    Wicker,
    /// Metal: a vane's gilt copper, black iron, a churn's tin, rust.
    Copper,
    Iron,
    Zinc,
    Rust,
    /// Cloth.
    Linen,
    Burlap,
    RedCloth,
    BlueCloth,
    GoldCloth,
    Leather,
    Rubber,
    /// Glass: a lamp's, lit; a room's window, dark by day; a jar's.
    Lamp,
    Pane,
    Jar,
    /// The dark of an opening.
    Dark,
    Earth,
    Water,
    Leaf,
    /// Beasts.
    Goose,
    Beak,
    Hen,
    Comb,
    Ginger,
    Cow,
    Muzzle,
    Horn,
    Crow,
    Crust,
}

impl From<Coat> for SovereignMaterialSettings {
    fn from(coat: Coat) -> Self {
        match coat {
            Coat::Red => finish(RED, 0.75, 0.0),
            Coat::Milk => finish(MILK, 0.8, 0.0),
            Coat::Indigo => finish(INDIGO, 0.75, 0.0),
            Coat::Gold => finish(GOLD, 0.75, 0.0),
            Coat::Orange => finish(ORANGE, 0.7, 0.0),
            Coat::Upright(paint) => upright_boards(painted(paint, 0.20)),
            Coat::Lap(paint) => painted(paint, 0.17),
            // Poles and rails are thin and mostly seen from their dark side.
            Coat::Grey => finish([0.450, 0.390, 0.320], 0.92, 0.0),
            Coat::Oak => finish(OAK, 0.8, 0.0),
            Coat::Boards(wood, width) => boards(wood, width),
            Coat::OnEnd(wood, width) => upright_boards(boards(wood, width)),
            Coat::Shakes(wood) => shingles(wood, 0.12, 0.9),
            Coat::Scales(stone) => shingles(stone, 1.0, 1.05),
            Coat::Tin => tin(),
            Coat::Fieldstone => fieldstone(),
            Coat::Stone => finish([0.400, 0.350, 0.280], 0.95, 0.0),
            Coat::PaleStone => finish([0.560, 0.490, 0.380], 0.95, 0.0),
            Coat::Hay => hay(HAY),
            Coat::Straw => finish([0.720, 0.510, 0.190], 0.95, 0.0),
            Coat::Twine => finish([0.300, 0.150, 0.060], 0.95, 0.0),
            Coat::Wicker => woven([0.560, 0.360, 0.150], [0.340, 0.200, 0.080], 0.22),
            Coat::Copper => finish([0.900, 0.480, 0.130], 0.38, 0.65),
            Coat::Iron => finish([0.050, 0.050, 0.058], 0.6, 0.4),
            Coat::Zinc => finish([0.560, 0.570, 0.560], 0.45, 0.45),
            Coat::Rust => finish([0.330, 0.120, 0.045], 0.9, 0.1),
            Coat::Linen => finish([0.830, 0.780, 0.670], 0.95, 0.0),
            Coat::Burlap => finish([0.560, 0.400, 0.210], 0.95, 0.0),
            Coat::RedCloth => finish([0.470, 0.050, 0.035], 0.95, 0.0),
            Coat::BlueCloth => finish([0.075, 0.135, 0.300], 0.95, 0.0),
            Coat::GoldCloth => finish([0.780, 0.470, 0.110], 0.95, 0.0),
            Coat::Leather => finish([0.230, 0.095, 0.040], 0.6, 0.0),
            Coat::Rubber => finish([0.038, 0.036, 0.036], 0.9, 0.0),
            Coat::Lamp => glow(LAMPLIGHT, 1.7),
            Coat::Pane => lit_from_dusk(SovereignMaterialSettings {
                base_color: Fp3([0.055, 0.075, 0.090]),
                roughness: Fp(0.12),
                ..glow(ROOM, 1.6)
            }),
            Coat::Jar => finish([0.420, 0.550, 0.480], 0.12, 0.1),
            Coat::Dark => finish([0.022, 0.018, 0.016], 0.95, 0.0),
            Coat::Earth => earth(),
            Coat::Water => finish([0.055, 0.150, 0.170], 0.08, 0.3),
            Coat::Leaf => finish([0.120, 0.225, 0.045], 0.8, 0.0),
            Coat::Goose => finish([0.850, 0.830, 0.770], 0.85, 0.0),
            Coat::Beak => finish([0.880, 0.340, 0.040], 0.6, 0.0),
            Coat::Hen => finish([0.390, 0.130, 0.040], 0.85, 0.0),
            Coat::Comb => finish([0.620, 0.030, 0.020], 0.7, 0.0),
            Coat::Ginger => finish([0.700, 0.300, 0.080], 0.9, 0.0),
            Coat::Cow => finish([0.310, 0.130, 0.055], 0.85, 0.0),
            Coat::Muzzle => finish([0.740, 0.560, 0.460], 0.7, 0.0),
            Coat::Horn => finish([0.720, 0.640, 0.480], 0.5, 0.0),
            Coat::Crow => finish([0.026, 0.026, 0.034], 0.5, 0.1),
            Coat::Crust => finish([0.640, 0.330, 0.100], 0.8, 0.0),
        }
    }
}

/// Painted boards `width` wide, lying along X, the paint a little chalky.
pub(super) fn painted(paint: [f32; 3], width: f32) -> SovereignMaterialSettings {
    const COUNT: f32 = 6.0;
    textured(
        0.95,
        0.0,
        1.0 / (width * COUNT),
        SovereignTextureConfig::Plank(SovereignPlankConfig {
            plank_count: Fp64(COUNT.into()),
            stagger: Fp64(0.0),
            knot_density: Fp64(0.04),
            joint_width: Fp64(0.08),
            color_wood_light: Fp3(tint(paint, [1.15; 3])),
            color_wood_dark: Fp3(tint(paint, [0.80; 3])),
            normal_strength: Fp(2.4),
            ..Default::default()
        }),
    )
}

/// Sawn wood in boards `width` wide, lying along X.
pub(super) fn boards(wood: [f32; 3], width: f32) -> SovereignMaterialSettings {
    const COUNT: f32 = 4.0;
    textured(
        0.95,
        0.0,
        1.0 / (width * COUNT),
        SovereignTextureConfig::Plank(SovereignPlankConfig {
            plank_count: Fp64(COUNT.into()),
            stagger: Fp64(0.0),
            knot_density: Fp64(0.18),
            color_wood_light: Fp3(tint(wood, [1.28; 3])),
            color_wood_dark: Fp3(tint(wood, [0.62; 3])),
            ..Default::default()
        }),
    )
}

/// Split shakes, or, with `round` 1, slates cut to scales; `fine` makes them
/// smaller.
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
            color_grout: Fp3(tint(color, [0.40; 3])),
            normal_strength: Fp(1.5),
            ..Default::default()
        }),
    )
}

/// Ribbed sheet, dull with a little rust; on a slope that falls along Z its
/// ribs run down it.
pub(super) fn tin() -> SovereignMaterialSettings {
    textured(
        1.0,
        0.15,
        tiles_per_metre(tile::CORRUGATED_PITCH * 10.0).0,
        SovereignTextureConfig::Corrugated(SovereignCorrugatedConfig {
            color_metal: Fp3([0.205, 0.215, 0.215]),
            color_rust: Fp3([0.330, 0.120, 0.045]),
            ridges: Fp64(10.0),
            rust_level: Fp64(0.42),
            roughness: Fp64(0.9),
            metallic: Fp(0.15),
            normal_strength: Fp(2.4),
            ..Default::default()
        }),
    )
}

/// Fieldstone laid dry, warm and grey by turns.
pub(super) fn fieldstone() -> SovereignMaterialSettings {
    textured(
        0.97,
        0.0,
        0.60,
        SovereignTextureConfig::DryStone(SovereignDryStoneConfig {
            courses: 6,
            stones_per_course: 5,
            color_stone: Fp3([0.390, 0.345, 0.285]),
            color_stone_alt: Fp3([0.590, 0.470, 0.310]),
            color_gap: Fp3([0.090, 0.070, 0.050]),
            moss_level: Fp64(0.0),
            normal_strength: Fp(3.6),
            ..Default::default()
        }),
    )
}

/// Stalks lying close.
pub(super) fn hay(color: [f32; 3]) -> SovereignMaterialSettings {
    textured(
        0.97,
        0.0,
        1.5,
        SovereignTextureConfig::Thatch(SovereignThatchConfig {
            density: Fp64(14.0),
            layer_count: Fp64(3.0),
            layer_shadow: Fp64(0.35),
            color_straw: Fp3(tint(color, [1.15; 3])),
            color_shadow: Fp3(tint(color, [0.46, 0.42, 0.36])),
            ..Default::default()
        }),
    )
}

/// Cloth of two threads, `size` metres to a tile.
pub(super) fn woven(warp: [f32; 3], weft: [f32; 3], size: f32) -> SovereignMaterialSettings {
    textured(
        0.95,
        0.0,
        1.0 / size,
        SovereignTextureConfig::Fabric(SovereignFabricConfig {
            thread_count: Fp64(10.0),
            fuzz: Fp64(0.3),
            color_warp: Fp3(warp),
            color_weft: Fp3(weft),
            ..Default::default()
        }),
    )
}

/// Dug ground.
fn earth() -> SovereignMaterialSettings {
    textured(
        0.98,
        0.0,
        0.6,
        SovereignTextureConfig::Ground(SovereignGroundConfig {
            color_dry: Fp3([0.260, 0.165, 0.090]),
            color_moist: Fp3([0.130, 0.080, 0.045]),
            macro_scale: Fp64(3.0),
            ..Default::default()
        }),
    )
}
