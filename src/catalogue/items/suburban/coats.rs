//! What the set is finished in (#972): the paint chart of a brochure of 1958.
//!
//! Four pastels for whole walls - mint, butter, coral, powder blue - with
//! white trim; three strong paints for what one should notice - tangerine,
//! turquoise, lemon - on a door, a panel, a parasol; sandstone and redwood
//! for what the architect was proud of; flamingo pink in small amounts. Only
//! lamps, curtained windows and signs glow, all of them warm.
//!
//! A surface with a texture leaves its base colour white and lets the
//! texture carry the colour, for a base colour multiplies its texture. Small
//! parts take the plain paints: every textured part costs a record 200
//! bytes and more.

use crate::catalogue::items::util::{finish, glow, textured, tint};
use crate::pds::{
    Fp, Fp3, Fp64, SovereignConcreteConfig, SovereignDryStoneConfig, SovereignGravelConfig,
    SovereignMaterialSettings, SovereignMossConfig, SovereignPlankConfig, SovereignRoofTileConfig,
    SovereignShingleConfig, SovereignStuccoConfig, SovereignTextureConfig, SovereignWindowConfig,
};

/// The pastels, as they are mixed for a wall.
pub(super) const MINT: [f32; 3] = [0.30, 0.60, 0.43];
pub(super) const BUTTER: [f32; 3] = [0.83, 0.60, 0.21];
pub(super) const CORAL: [f32; 3] = [0.78, 0.25, 0.17];
pub(super) const POWDER: [f32; 3] = [0.24, 0.49, 0.64];
pub(super) const WHITE: [f32; 3] = [0.84, 0.81, 0.73];
/// The lamplight of the whole set.
pub(super) const LAMPLIGHT: [f32; 3] = [1.0, 0.56, 0.20];

/// What a part is finished in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::catalogue::items) enum Coat {
    /// Boards laid flat in a pastel: a wall.
    Boards([f32; 3]),
    /// The same paint without its boards: what is too small to show them.
    Paint([f32; 3]),
    Mint,
    Butter,
    Coral,
    Powder,
    White,
    /// The strong paints, glossy.
    Tangerine,
    Turquoise,
    Lemon,
    Flamingo,
    /// Sandstone in long thin courses, and one plain stone of it.
    Sandstone,
    Stone,
    /// Redwood boards, upright, and a plain bar of it.
    Redwood,
    Wood,
    /// The dark: legs of tables, grilles, tyres, the inside of a doorway.
    Iron,
    Rubber,
    Dark,
    Chrome,
    /// Roofs: cedar shakes, tiles in teal and in rose, white pebbles.
    Shakes,
    TealTiles,
    RoseTiles,
    Pebbles,
    /// Clipped box, lawn, creeper.
    Box,
    Lawn,
    Terrazzo,
    /// Water with the sun on it.
    Pool,
    /// Glass that shows the sky, and a room's window: the sky by day, the
    /// light of the room from dusk.
    Sky,
    Pane,
    /// The far wall of a room one looks into, warm from dusk.
    Room,
    /// Riveted aluminium, polished on Sundays.
    Tin,
    /// A lamp that burns at every hour, a sign's tube.
    Lamp,
    Neon,
}

impl From<Coat> for SovereignMaterialSettings {
    fn from(coat: Coat) -> Self {
        match coat {
            Coat::Boards(color) => boards(color),
            Coat::Paint(color) => finish(color, 0.6, 0.0),
            Coat::Mint => finish(MINT, 0.6, 0.0),
            Coat::Butter => finish(BUTTER, 0.6, 0.0),
            Coat::Coral => finish(CORAL, 0.6, 0.0),
            Coat::Powder => finish(POWDER, 0.6, 0.0),
            Coat::White => finish(WHITE, 0.6, 0.0),
            Coat::Tangerine => finish([0.88, 0.20, 0.025], 0.6, 0.0),
            Coat::Turquoise => finish([0.02, 0.36, 0.38], 0.6, 0.0),
            Coat::Lemon => finish([0.92, 0.60, 0.05], 0.6, 0.0),
            Coat::Flamingo => finish([0.88, 0.17, 0.27], 0.5, 0.0),
            Coat::Sandstone => sandstone(),
            Coat::Stone => finish([0.66, 0.47, 0.30], 0.85, 0.0),
            Coat::Redwood => redwood(),
            Coat::Wood => finish([0.33, 0.125, 0.055], 0.65, 0.0),
            Coat::Iron => finish([0.030, 0.042, 0.048], 0.5, 0.2),
            Coat::Rubber => finish([0.022, 0.022, 0.024], 0.9, 0.0),
            Coat::Dark => finish([0.030, 0.026, 0.026], 0.9, 0.0),
            Coat::Chrome => finish([0.78, 0.80, 0.82], 0.22, 0.75),
            Coat::Shakes => shakes([0.34, 0.185, 0.095], 0.22),
            Coat::TealTiles => tiles([0.035, 0.225, 0.235]),
            Coat::RoseTiles => tiles([0.42, 0.105, 0.065]),
            Coat::Pebbles => pebbles(),
            Coat::Box => leaves([0.045, 0.16, 0.030], [0.13, 0.31, 0.055]),
            Coat::Lawn => leaves([0.085, 0.21, 0.030], [0.20, 0.38, 0.065]),
            Coat::Terrazzo => terrazzo(),
            Coat::Pool => finish([0.03, 0.46, 0.52], 0.08, 0.2),
            Coat::Sky => finish([0.13, 0.29, 0.38], 0.10, 0.35),
            Coat::Room => SovereignMaterialSettings {
                dusk_to_dawn: true,
                emission_color: Fp3(LAMPLIGHT),
                emission_strength: Fp(0.9),
                ..finish([0.62, 0.40, 0.17], 0.9, 0.0)
            },
            Coat::Tin => finish([0.66, 0.69, 0.72], 0.32, 0.55),
            Coat::Pane => SovereignMaterialSettings {
                dusk_to_dawn: true,
                emission_color: Fp3(LAMPLIGHT),
                emission_strength: Fp(1.5),
                ..Coat::Sky.into()
            },
            Coat::Lamp => glow(LAMPLIGHT, 1.7),
            Coat::Neon => glow([1.0, 0.16, 0.20], 1.7),
        }
    }
}

/// Painted boards laid flat, 0.18 m to a course.
pub(super) fn boards(color: [f32; 3]) -> SovereignMaterialSettings {
    textured(
        0.75,
        0.0,
        1.0 / 1.8,
        SovereignTextureConfig::Plank(SovereignPlankConfig {
            plank_count: Fp64(10.0),
            knot_density: Fp64(0.0),
            grain_warp: Fp64(0.1),
            stagger: Fp64(0.0),
            joint_width: Fp64(0.08),
            color_wood_light: Fp3(tint(color, [1.06; 3])),
            color_wood_dark: Fp3(tint(color, [0.86; 3])),
            normal_strength: Fp(3.0),
            ..Default::default()
        }),
    )
}

/// Smooth stucco with a faint cloud in it: a wall of many storeys.
pub(super) fn stucco(color: [f32; 3]) -> SovereignMaterialSettings {
    textured(
        0.85,
        0.0,
        0.4,
        SovereignTextureConfig::Stucco(SovereignStuccoConfig {
            color_base: Fp3(color),
            color_shadow: Fp3(tint(color, [0.84, 0.84, 0.82])),
            scale: Fp64(6.0),
            normal_strength: Fp(1.0),
            ..Default::default()
        }),
    )
}

/// Split sandstone in thin courses, buff and rose by turns.
fn sandstone() -> SovereignMaterialSettings {
    textured(
        0.9,
        0.0,
        0.42,
        SovereignTextureConfig::DryStone(SovereignDryStoneConfig {
            courses: 14,
            stones_per_course: 4,
            course_jitter: Fp64(0.6),
            gap_width: Fp64(0.07),
            irregularity: Fp64(0.15),
            face_relief: Fp64(0.35),
            cell_variance: Fp64(0.5),
            moss_level: Fp64(0.0),
            color_stone: Fp3([0.60, 0.36, 0.21]),
            color_stone_alt: Fp3([0.68, 0.50, 0.32]),
            color_gap: Fp3([0.17, 0.095, 0.055]),
            normal_strength: Fp(4.0),
            ..Default::default()
        }),
    )
}

/// Upright redwood boards, 0.14 m wide.
fn redwood() -> SovereignMaterialSettings {
    const RED: [f32; 3] = [0.36, 0.135, 0.058];
    let mut m = textured(
        0.75,
        0.0,
        1.0 / 1.12,
        SovereignTextureConfig::Plank(SovereignPlankConfig {
            plank_count: Fp64(8.0),
            stagger: Fp64(0.0),
            knot_density: Fp64(0.05),
            color_wood_light: Fp3(tint(RED, [1.22, 1.2, 1.15])),
            color_wood_dark: Fp3(tint(RED, [0.66; 3])),
            ..Default::default()
        }),
    );
    m.uv_rotation = Fp(90.0);
    m
}

/// Cedar shakes: `scale` tiles of sixteen courses to a metre.
pub(super) fn shakes(color: [f32; 3], scale: f32) -> SovereignMaterialSettings {
    textured(
        1.0,
        0.0,
        scale,
        SovereignTextureConfig::Shingle(SovereignShingleConfig {
            scale: Fp64(16.0),
            shape_profile: Fp64(0.0),
            overlap: Fp64(0.35),
            stagger: Fp64(0.5),
            moss_level: Fp64(0.0),
            color_tile: Fp3(color),
            color_grout: Fp3(tint(color, [0.42; 3])),
            normal_strength: Fp(4.0),
            ..Default::default()
        }),
    )
}

/// Flat glazed tiles 0.3 m wide. They are dull all over, for a low sun on a
/// smooth roof lights every tile of a street like a lamp.
pub(super) fn tiles(color: [f32; 3]) -> SovereignMaterialSettings {
    textured(
        1.0,
        0.0,
        0.27,
        SovereignTextureConfig::RoofTile(SovereignRoofTileConfig {
            columns: Fp64(12.0),
            courses: Fp64(12.0),
            barrel: Fp64(0.15),
            cell_variance: Fp64(0.28),
            moss_level: Fp64(0.0),
            color_tile: Fp3(color),
            color_shadow: Fp3(tint(color, [0.55; 3])),
            normal_strength: Fp(1.2),
            ..Default::default()
        }),
    )
}

/// The white pebbles of a flat roof.
fn pebbles() -> SovereignMaterialSettings {
    textured(
        0.95,
        0.0,
        0.45,
        SovereignTextureConfig::Gravel(SovereignGravelConfig {
            scale: Fp64(26.0),
            color_stone: Fp3([0.80, 0.75, 0.64]),
            color_dark: Fp3([0.58, 0.53, 0.43]),
            color_fines: Fp3([0.70, 0.65, 0.54]),
            normal_strength: Fp(1.3),
            ..Default::default()
        }),
    )
}

/// Creeper on a wall: leaves of a hand's breadth, light ones over dark ones,
/// which is what a gravel's stones are in green.
pub(super) fn creeper(color: [f32; 3]) -> SovereignMaterialSettings {
    textured(
        1.0,
        0.0,
        0.45,
        SovereignTextureConfig::Gravel(SovereignGravelConfig {
            scale: Fp64(14.0),
            color_stone: Fp3(tint(color, [1.35, 1.25, 1.2])),
            color_dark: Fp3(tint(color, [0.42, 0.50, 0.55])),
            color_fines: Fp3(tint(color, [0.75; 3])),
            normal_strength: Fp(5.0),
            ..Default::default()
        }),
    )
}

fn leaves(deep: [f32; 3], tip: [f32; 3]) -> SovereignMaterialSettings {
    textured(
        0.95,
        0.0,
        1.0,
        SovereignTextureConfig::Moss(SovereignMossConfig {
            color_deep: Fp3(deep),
            color_tip: Fp3(tip),
            color_dry: Fp3(tint(tip, [1.25, 1.05, 0.9])),
            normal_strength: Fp(3.5),
            ..Default::default()
        }),
    )
}

/// Ground stone poured in broad panels.
fn terrazzo() -> SovereignMaterialSettings {
    textured(
        0.8,
        0.0,
        0.5,
        SovereignTextureConfig::Concrete(SovereignConcreteConfig {
            color_base: Fp3([0.62, 0.54, 0.44]),
            color_pit: Fp3([0.44, 0.30, 0.24]),
            formwork_lines: Fp64(2.0),
            formwork_depth: Fp64(0.05),
            pit_density: Fp64(0.12),
            normal_strength: Fp(1.0),
            ..Default::default()
        }),
    )
}

/// A card for an opening: `panes` across and up in a frame of `color`, the
/// panes cut away. Once per card, never on a solid (`window_card`).
pub(super) fn card(
    color: [f32; 3],
    panes: [u32; 2],
    [frame, bar, corner]: [f64; 3],
) -> SovereignMaterialSettings {
    textured(
        0.55,
        0.0,
        1.0,
        SovereignTextureConfig::Window(SovereignWindowConfig {
            panes_x: panes[0],
            panes_y: panes[1],
            frame_width: Fp64(frame),
            mullion_thickness: Fp64(bar),
            corner_radius: Fp64(corner),
            glass_opacity: Fp64(0.1),
            grime_level: Fp64(0.0),
            color_frame: Fp3(color),
            ..Default::default()
        }),
    )
}

/// One breeze block: a ring with a cross in it.
pub(super) fn breeze_block() -> SovereignMaterialSettings {
    card(WHITE, [2, 2], [0.055, 0.075, 0.4])
}
