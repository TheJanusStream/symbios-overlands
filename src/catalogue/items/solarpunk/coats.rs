//! What the set is finished in (#972): a greenhouse of 1905 that never
//! stopped growing.
//!
//! Lime plaster the colour of cream, ribs of laminated ash and honey-coloured
//! larch, broken tiles in curving bands - turquoise first, coral and honey
//! beside it - and petals of coloured glass whose panes are solar cells:
//! amber, leaf, sky and rose. The glass gives back at night what it took in
//! by day; it and the lamps are all that glows.
//!
//! A surface with a texture leaves its base colour white and lets the texture
//! carry the colour, for a base colour multiplies its texture. Small parts
//! take the plain paints: every textured part costs a record 200 bytes and
//! more, and [`bind`](crate::catalogue::items::util::bind) packs only the
//! plain ones.

use crate::catalogue::items::util::{finish, textured, tile, tiles_per_metre, tint};
use crate::pds::{
    Fp, Fp3, Fp64, SovereignCobblestoneConfig, SovereignForestFloorConfig,
    SovereignMaterialSettings, SovereignMossConfig, SovereignPlankConfig, SovereignShingleConfig,
    SovereignSolarPanelConfig, SovereignStuccoConfig, SovereignTextureConfig,
    SovereignThatchConfig, SovereignWindowConfig,
};

/// The plasters, as they are mixed for a wall.
pub(super) const CREAM: [f32; 3] = [0.80, 0.66, 0.43];
pub(super) const CLAY: [f32; 3] = [0.66, 0.40, 0.21];
/// The timbers.
pub(super) const HONEY: [f32; 3] = [0.62, 0.33, 0.105];
pub(super) const ASH: [f32; 3] = [0.84, 0.66, 0.38];
/// The glazes of the broken tiles.
pub(super) const TURQUOISE: [f32; 3] = [0.02, 0.34, 0.36];
pub(super) const CORAL: [f32; 3] = [0.86, 0.22, 0.10];
/// The lamplight of the whole set.
pub(super) const LAMPLIGHT: [f32; 3] = [1.0, 0.56, 0.18];

/// The four glasses.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::catalogue::items) enum Glass {
    Amber,
    Leaf,
    Sky,
    Rose,
}

impl Glass {
    /// The glass with the sun on it.
    pub(super) fn color(self) -> [f32; 3] {
        match self {
            Glass::Amber => [0.95, 0.42, 0.03],
            Glass::Leaf => [0.20, 0.50, 0.06],
            Glass::Sky => [0.05, 0.38, 0.66],
            Glass::Rose => [0.86, 0.17, 0.15],
        }
    }

    /// The glass with a lamp behind it.
    fn lit(self) -> [f32; 3] {
        match self {
            Glass::Amber => [1.0, 0.44, 0.05],
            Glass::Leaf => [0.36, 0.78, 0.10],
            Glass::Sky => [0.08, 0.46, 0.85],
            Glass::Rose => [1.0, 0.22, 0.16],
        }
    }
}

/// What a part is finished in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::catalogue::items) enum Coat {
    /// Smooth lime plaster, and the same as a plain paint.
    Plaster([f32; 3]),
    Lime,
    Clay,
    /// Laminated timber: honey boards along the part, and the plain bars.
    Boards,
    Honey,
    Ash,
    /// The dark timber: posts in the soil, handles, thresholds.
    Bog,
    /// A deck underfoot.
    Deck,
    /// Broken tiles set in cream, and one plain glaze of each.
    Mosaic([f32; 3]),
    Turquoise,
    Coral,
    Saffron,
    /// Petals of solar glass in cells, and a small plain pane.
    Cells(Glass),
    Pane(Glass),
    /// Shingles like the scales of a fish.
    Scales([f32; 3]),
    /// Straw, plaited or laid.
    Straw,
    /// Turf, close-grown.
    Sod,
    Soil,
    /// Water with the sky in it.
    Water,
    Copper,
    /// The dark of a doorway, a hole, an underside.
    Shade,
    /// The far wall of a room one looks into, warm from dusk.
    Room,
}

impl From<Coat> for SovereignMaterialSettings {
    fn from(coat: Coat) -> Self {
        match coat {
            Coat::Plaster(color) => plaster(color),
            Coat::Lime => finish(CREAM, 0.85, 0.0),
            Coat::Clay => finish(CLAY, 0.9, 0.0),
            Coat::Boards => boards(1.0),
            Coat::Honey => finish(HONEY, 0.55, 0.0),
            Coat::Ash => finish(ASH, 0.55, 0.0),
            Coat::Bog => finish([0.17, 0.085, 0.040], 0.75, 0.0),
            Coat::Deck => boards(1.6),
            Coat::Mosaic(color) => mosaic(color),
            Coat::Turquoise => finish(TURQUOISE, 0.4, 0.0),
            Coat::Coral => finish(CORAL, 0.45, 0.0),
            Coat::Saffron => finish([0.92, 0.50, 0.05], 0.5, 0.0),
            Coat::Cells(glass) => cells(glass),
            Coat::Pane(glass) => pane(glass),
            Coat::Scales(color) => scales(color),
            Coat::Straw => straw(),
            Coat::Sod => sod(),
            Coat::Soil => soil(),
            Coat::Water => finish([0.035, 0.34, 0.36], 0.06, 0.25),
            Coat::Copper => finish([0.78, 0.40, 0.20], 0.35, 0.65),
            Coat::Shade => finish([0.030, 0.032, 0.028], 0.95, 0.0),
            Coat::Room => dusk(finish([0.70, 0.44, 0.17], 0.9, 0.0), LAMPLIGHT, 0.9),
        }
    }
}

/// `material`, lit in `color` from dusk to dawn.
pub(super) fn dusk(
    material: SovereignMaterialSettings,
    color: [f32; 3],
    strength: f32,
) -> SovereignMaterialSettings {
    SovereignMaterialSettings {
        dusk_to_dawn: true,
        emission_color: Fp3(color),
        emission_strength: Fp(strength),
        ..material
    }
}

/// A pane of one plain colour, lit from dusk.
pub(super) fn pane(glass: Glass) -> SovereignMaterialSettings {
    dusk(finish(glass.color(), 0.14, 0.1), glass.lit(), 1.1)
}

/// A petal of solar cells, a hand's breadth each, lit from dusk: less than a
/// plain pane, for the cells are to be seen in it.
pub(super) fn cells(glass: Glass) -> SovereignMaterialSettings {
    let color = glass.color();
    dusk(
        textured(
            0.25,
            0.0,
            1.5,
            SovereignTextureConfig::SolarPanel(SovereignSolarPanelConfig {
                cells_x: Fp64(4.0),
                cells_y: Fp64(4.0),
                busbars: Fp64(2.0),
                busbar_width: Fp64(0.02),
                color_cell: Fp3(color),
                color_backing: Fp3([0, 1, 2].map(|i| 0.45 * color[i] + 0.55 * ASH[i])),
                color_wire: Fp3([0, 1, 2].map(|i| 0.5 * color[i] + 0.45)),
                cell_variance: Fp(0.32),
                ..Default::default()
            }),
        ),
        glass.lit(),
        0.55,
    )
}

/// Lime plaster laid on by hand: a faint cloud in it.
pub(super) fn plaster(color: [f32; 3]) -> SovereignMaterialSettings {
    textured(
        0.88,
        0.0,
        0.4,
        SovereignTextureConfig::Stucco(SovereignStuccoConfig {
            scale: Fp64(5.0),
            color_base: Fp3(color),
            color_shadow: Fp3(tint(color, [0.84, 0.80, 0.74])),
            normal_strength: Fp(1.0),
            ..Default::default()
        }),
    )
}

/// Boards of larch, `wide` times 0.1 m each, laid along X of a face.
pub(super) fn boards(wide: f32) -> SovereignMaterialSettings {
    textured(
        0.62,
        0.0,
        0.83 / wide,
        SovereignTextureConfig::Plank(SovereignPlankConfig {
            plank_count: Fp64(12.0),
            joint_width: Fp64(0.035),
            stagger: Fp64(0.0),
            knot_density: Fp64(0.02),
            grain_warp: Fp64(0.15),
            color_wood_light: Fp3(tint(HONEY, [1.2, 1.32, 1.6])),
            color_wood_dark: Fp3(tint(HONEY, [0.80, 0.78, 0.82])),
            normal_strength: Fp(1.2),
            ..Default::default()
        }),
    )
}

/// Broken tiles set in cream mortar, a palm's breadth each.
pub(super) fn mosaic(color: [f32; 3]) -> SovereignMaterialSettings {
    textured(
        0.42,
        0.0,
        0.8,
        SovereignTextureConfig::Cobblestone(SovereignCobblestoneConfig {
            scale: Fp64(11.0),
            gap_width: Fp64(0.10),
            cell_variance: Fp64(0.5),
            roundness: Fp64(0.4),
            color_stone: Fp3(color),
            color_mud: Fp3(CREAM),
            normal_strength: Fp(1.5),
            ..Default::default()
        }),
    )
}

/// Shingles with round ends, 0.2 m to a course.
pub(super) fn scales(color: [f32; 3]) -> SovereignMaterialSettings {
    textured(
        0.8,
        0.0,
        0.5,
        SovereignTextureConfig::Shingle(SovereignShingleConfig {
            scale: Fp64(9.0),
            shape_profile: Fp64(1.0),
            overlap: Fp64(0.35),
            stagger: Fp64(0.5),
            moss_level: Fp64(0.0),
            color_tile: Fp3(color),
            color_grout: Fp3(tint(color, [0.4; 3])),
            normal_strength: Fp(3.0),
            ..Default::default()
        }),
    )
}

fn straw() -> SovereignMaterialSettings {
    textured(
        0.95,
        0.0,
        tiles_per_metre(tile::THATCH).0,
        SovereignTextureConfig::Thatch(SovereignThatchConfig {
            color_straw: Fp3([0.80, 0.55, 0.19]),
            color_shadow: Fp3([0.40, 0.22, 0.07]),
            ..Default::default()
        }),
    )
}

/// Turf with a little of last year's in it, darker than the tufts on it.
fn sod() -> SovereignMaterialSettings {
    textured(
        0.95,
        0.0,
        0.8,
        SovereignTextureConfig::Moss(SovereignMossConfig {
            color_deep: Fp3([0.040, 0.105, 0.018]),
            color_tip: Fp3([0.135, 0.255, 0.045]),
            color_dry: Fp3([0.27, 0.28, 0.075]),
            normal_strength: Fp(3.5),
            ..Default::default()
        }),
    )
}

/// Garden soil, dug and mulched: brown, for a black one looks like a hole.
fn soil() -> SovereignMaterialSettings {
    textured(
        0.95,
        0.0,
        tiles_per_metre(tile::MULCH).0,
        SovereignTextureConfig::ForestFloor(SovereignForestFloorConfig {
            color_humus: Fp3([0.110, 0.062, 0.034]),
            color_leaf: Fp3([0.265, 0.150, 0.070]),
            color_leaf_old: Fp3([0.165, 0.092, 0.046]),
            coverage: Fp64(0.75),
            ..Default::default()
        }),
    )
}

/// A card for an opening: `panes` across and up in a frame of `color`, the
/// panes cut away. Once per card, never on a solid (`window_card`).
pub(super) fn lattice(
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
