//! Glyph rubble - an Alien-Monolithic *poor* prop: the
//! [`glyph_stone`](super::glyph_stone) after its fall. The stump still
//! stands with the last lines of writing on it, and the head leans on it
//! with the sign tumbled over; the light between the slabs has gone out and
//! the writing is pale and cold. Splintered edges, chips and dust round it.
//! Nothing on it glows.

use std::f32::consts::{FRAC_PI_2, PI};

use crate::catalogue::items::util::{
    cuboid_tapered, cylinder_tapered, id_quat, nest, prim, quat_mul, quat_x, quat_y, quat_z, solid,
    superellipsoid,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::{Generator, SovereignMaterialSettings};
use crate::seeded_defaults::ThemeArchetype;

use super::relic::{bevelled, dead_glass, drawn_in, plain, sign, turned};

pub struct GlyphRubble;

impl CatalogueEntry for GlyphRubble {
    fn slug(&self) -> &'static str {
        "glyph_rubble"
    }
    fn name(&self) -> &'static str {
        "Glyph Rubble"
    }
    fn description(&self) -> &'static str {
        "A glyph stone broken in two, the head leaning on its stump, its sign and its writing gone dark."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Prop
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::AlienMonolithic]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::MONOLITH_POOR
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 1.0,
            min_spawn_dist: 18.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// One slab's thickness, and half the gap between the two.
const THICK: f32 = 0.15;
const GAP: f32 = 0.016;
/// The slab's front, that the writing stands on.
const FACE: f32 = -(THICK + GAP);

/// The writing left on the stump, a line to a row: the marks' lengths left
/// and right of the stem.
const WRITING: [[f32; 2]; 5] = [
    [0.05, 0.14],
    [0.14, 0.05],
    [0.09, 0.14],
    [0.09, 0.14],
    [0.14, 0.05],
];

/// The dust's half-extents.
const DUST: [f32; 3] = [0.98, 0.13, 0.80];
/// The chips: where, how big, and how they are turned.
const CHIPS: [[f32; 4]; 7] = [
    [-0.62, -0.20, 0.13, 0.4],
    [-0.40, -0.46, 0.09, 1.1],
    [0.72, 0.24, 0.12, 2.0],
    [0.42, 0.44, 0.08, 0.8],
    [0.02, 0.52, 0.07, 2.6],
    [-0.78, 0.18, 0.07, 0.2],
    [0.80, -0.38, 0.07, 1.7],
];

/// What the writing has faded to: its lines, and its once violet marks.
fn faded() -> [SovereignMaterialSettings; 2] {
    [
        plain([0.47, 0.56, 0.62], 0.75),
        plain([0.48, 0.42, 0.60], 0.75),
    ]
}

fn build_tree() -> Generator {
    let [line, mark] = faded();
    // The stump, leaning a little where it still stands.
    let mut stump = slabs([0.84, 0.66], 0.02);
    stump.extend(splinters(
        0.80,
        0.33,
        1.0,
        [[0.42, 0.24, 0.62, 0.06], [0.58, 0.13, 0.45, -0.08]],
    ));
    let z = FACE - 0.002;
    stump.push(prim(
        cuboid_tapered([0.012, 0.40, 0.012], 0.0, line.clone()),
        [0.0, -0.02, z],
        id_quat(),
    ));
    for (row, lengths) in WRITING.iter().enumerate() {
        let ink = if row % 3 == 0 { &mark } else { &line };
        for (long, side) in lengths.iter().zip([-1.0, 1.0]) {
            stump.push(prim(
                cuboid_tapered([*long, 0.016, 0.012], 0.0, ink.clone()),
                [side * (0.04 + long * 0.5), 0.13 - row as f32 * 0.083, z],
                id_quat(),
            ));
        }
    }
    let mut parts = turned(
        stump,
        quat_mul(quat_z(0.09), quat_x(-0.10)),
        [-0.20, 0.36, 0.26],
    );
    // The head, slid off and tumbled, leaning on the stump.
    let mut head = slabs([0.80, 0.60], 0.03);
    head.extend(splinters(
        0.76,
        -0.30,
        -1.0,
        [[0.55, 0.13, 0.45, 0.08], [0.45, 0.20, 0.60, -0.05]],
    ));
    let mut front = vec![prim(
        cylinder_tapered(0.31, 0.012, 36, 0.0, plain([0.055, 0.06, 0.08], 0.6)),
        [0.0; 3],
        id_quat(),
    )];
    front.extend(turned(
        sign(0.27, 0.0105, line, mark),
        id_quat(),
        [0.0, 0.004, 0.0],
    ));
    head.extend(turned(front, quat_x(-FRAC_PI_2), [0.0, 0.03, z]));
    parts.extend(turned(
        head,
        quat_mul(quat_mul(quat_y(-0.20), quat_x(0.62)), quat_z(-0.42)),
        [0.20, 0.43, -0.20],
    ));
    parts.extend(CHIPS.map(chip));
    nest(
        prim(
            solid(superellipsoid(
                DUST,
                1.0,
                1.0,
                plain([0.27, 0.265, 0.29], 0.95),
            )),
            [0.0, -0.02, 0.0],
            id_quat(),
        ),
        parts,
    )
}

/// The two slabs of a broken piece round its middle, `[width, height]`, and
/// the dead seam between them.
fn slabs([wide, high]: [f32; 2], draw: f32) -> Vec<Generator> {
    let mut parts: Vec<Generator> = [-1.0, 1.0]
        .into_iter()
        .map(|side| {
            prim(
                solid(drawn_in(
                    bevelled([wide, high, THICK], 0.026, 1, dead_glass()),
                    [draw, 0.0],
                    0.0,
                )),
                [0.0, 0.0, side * (THICK * 0.5 + GAP)],
                id_quat(),
            )
        })
        .collect();
    parts.push(prim(
        cuboid_tapered(
            [wide - 0.05, high - 0.04, GAP * 2.0 + 0.002],
            0.0,
            plain([0.055, 0.06, 0.08], 0.6),
        ),
        [0.0; 3],
        id_quat(),
    ));
    parts
}

/// The splintered edge of a broken piece at height `y`, pointing `up` (1) or
/// down (-1): along `wide`, each tooth's share of it, its height, how far it
/// draws in and how far it leans.
fn splinters(wide: f32, y: f32, up: f32, teeth: [[f32; 4]; 2]) -> Vec<Generator> {
    let mut parts = Vec::new();
    let mut x = -wide * 0.5;
    for [share, high, draw, lean] in teeth {
        for side in [-1.0, 1.0] {
            parts.push(prim(
                drawn_in(
                    bevelled([share * wide, high, THICK * 0.96], 0.012, 1, dead_glass()),
                    [draw, 0.12],
                    lean,
                ),
                [
                    x + share * wide * 0.5,
                    y + up * (high * 0.5 - 0.03),
                    side * (THICK * 0.5 + GAP),
                ],
                if up > 0.0 { id_quat() } else { quat_x(PI) },
            ));
        }
        x += share * wide;
    }
    parts
}

/// A chip lying in the dust.
fn chip([x, z, size, turn]: [f32; 4]) -> Generator {
    let away = (x / DUST[0]).powi(2) + (z / DUST[2]).powi(2);
    let dust = DUST[1] * (1.0 - away).max(0.0).sqrt() - 0.02;
    let material = if size > 0.08 {
        dead_glass()
    } else {
        plain([0.27, 0.27, 0.32], 0.92)
    };
    prim(
        solid(drawn_in(
            bevelled(
                [size * 1.7, size * 1.1, size * 1.25],
                size * 0.12,
                1,
                material,
            ),
            [0.35, 0.2],
            0.15 * size,
        )),
        [x, dust.max(0.0) + size * 0.32, z],
        quat_mul(quat_y(turn), quat_z(0.25)),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalogue::items::overhaul::{assert_no_z_fighting, assert_nothing_floats};
    use crate::catalogue::items::util::{
        assert_no_tilted_parents, assert_sanitize_stable, has_emissive, triangle_count,
    };

    #[test]
    fn build_round_trips_through_sanitize() {
        assert_sanitize_stable(&build_tree(), "glyph_rubble");
    }

    #[test]
    fn the_rubble_lies_whole_and_dark() {
        let rubble = build_tree();
        assert_no_tilted_parents(&rubble, "glyph_rubble");
        assert_no_z_fighting(&rubble, "glyph_rubble");
        assert_nothing_floats(&rubble, "glyph_rubble");
        assert!(!has_emissive(&rubble), "the light has gone out of it");
    }

    #[test]
    fn its_cost_is_bounded() {
        let triangles = triangle_count(&build_tree());
        assert!(triangles < 10_000, "{triangles} triangles");
    }
}
