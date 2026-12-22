//! Glyph stone - an Alien-Monolithic prop. Two polished slabs of volcanic
//! glass stand on a stepped plinth with a sheet of light between them, so a
//! bright line runs round the stone's edge from every side. Both faces carry
//! the site's sign; the front (`-Z`) has lines of small writing under it, read
//! outward from one stem. The writing is emissive trim the ruin pass can
//! darken.

use std::f32::consts::FRAC_PI_2;

use crate::catalogue::items::util::{
    cuboid_tapered, cylinder_tapered, glow, id_quat, nest, prim, quat_x, solid,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::relic::{bevelled, drawn_in, honed, polished, pool, sign, turned};
use super::{GLYPH_CYAN, GLYPH_VIOLET};

pub struct GlyphStone;

impl CatalogueEntry for GlyphStone {
    fn slug(&self) -> &'static str {
        "glyph_stone"
    }
    fn name(&self) -> &'static str {
        "Glyph Stone"
    }
    fn description(&self) -> &'static str {
        "Two slabs of black volcanic glass with light between them, a round sign and lines of writing on the front."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Prop
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::AlienMonolithic]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::MONOLITH_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 0.8,
            min_spawn_dist: 18.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// One slab: its width at the foot, its height and its thickness.
const SLAB: [f32; 3] = [0.86, 1.74, 0.15];
/// How much of its width a slab loses by its top.
const DRAW: f32 = 0.10;
/// Half the gap between the slabs.
const GAP: f32 = 0.018;
/// Where the slabs stand on their plinth.
const FOOT: f32 = 0.17;
/// The slab's front, that the writing stands on.
const FACE: f32 = -(SLAB[2] + GAP);
const SIGN_Y: f32 = FOOT + SLAB[1] * 0.5 + 0.40;

/// The writing, a line to a row from the top: the marks' lengths outward
/// from the stem, on its left and on its right. A length below zero is
/// written in violet.
const WRITING: [[&[f32]; 2]; 9] = [
    [&[0.035, -0.06], &[0.035]],
    [&[0.06], &[0.10]],
    [&[0.035, 0.035], &[-0.06, 0.035, 0.035]],
    [&[0.10], &[0.035, 0.10, 0.035]],
    [&[0.10, 0.10], &[0.10]],
    [&[-0.035, 0.035, 0.035], &[0.06, 0.06]],
    [&[0.10, 0.035], &[0.10, 0.10]],
    [&[0.035, -0.10], &[0.06, 0.035]],
    [&[0.10], &[0.10]],
];

fn build_tree() -> Generator {
    let mid = FOOT + SLAB[1] * 0.5;
    let mut parts = vec![prim(
        bevelled([0.96, 0.05, 0.52], 0.018, 1, polished()),
        [0.0, 0.155, 0.0],
        id_quat(),
    )];
    for side in [-1.0, 1.0] {
        parts.push(prim(
            solid(drawn_in(
                bevelled(SLAB, 0.030, 2, polished()),
                [DRAW, 0.0],
                0.0,
            )),
            [0.0, mid, side * (SLAB[2] * 0.5 + GAP)],
            id_quat(),
        ));
    }
    // The light between them, a little short of their edges.
    parts.push(prim(
        drawn_in(
            cuboid_tapered(
                [SLAB[0] - 0.035, SLAB[1] - 0.03, 2.0 * GAP - 0.002],
                0.0,
                glow(GLYPH_CYAN, 1.7),
            ),
            [DRAW, 0.0],
            0.0,
        ),
        [0.0, mid, 0.0],
        id_quat(),
    ));
    // The sign on the front, and once more on the back.
    let mut plate = vec![prim(
        cylinder_tapered(0.335, 0.01, 40, 0.0, pool()),
        [0.0, -0.001, 0.0],
        id_quat(),
    )];
    plate.extend(sign(
        0.29,
        0.0105,
        glow(GLYPH_CYAN, 2.2),
        glow(GLYPH_VIOLET, 2.6),
    ));
    for side in [-1.0, 1.0] {
        parts.extend(turned(
            plate.clone(),
            quat_x(side * FRAC_PI_2),
            [0.0, SIGN_Y, side * (0.004 - FACE)],
        ));
    }
    parts.extend(writing(mid));
    nest(
        prim(
            solid(bevelled([1.02, 0.14, 0.60], 0.035, 2, honed())),
            [0.0, 0.07, 0.0],
            id_quat(),
        ),
        parts,
    )
}

/// The stem and the marks of [`WRITING`], below the sign.
fn writing(mid: f32) -> Vec<Generator> {
    let z = FACE - 0.003;
    let mark = |size: [f32; 2], x: f32, y: f32, color: [f32; 3]| {
        prim(
            cuboid_tapered([size[0], size[1], 0.012], 0.0, glow(color, 2.2)),
            [x, y, z],
            id_quat(),
        )
    };
    let mut parts = vec![mark([0.012, 0.82], 0.0, mid - 0.36, GLYPH_CYAN)];
    for (row, sides) in WRITING.iter().enumerate() {
        for (marks, side) in sides.iter().zip([-1.0, 1.0]) {
            let mut x = 0.045;
            for &long in marks.iter() {
                let color = if long < 0.0 { GLYPH_VIOLET } else { GLYPH_CYAN };
                let long = long.abs();
                parts.push(mark(
                    [long, 0.016],
                    side * (x + long * 0.5),
                    mid - row as f32 * 0.083,
                    color,
                ));
                x += long + 0.028;
            }
        }
    }
    parts
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalogue::items::overhaul::{assert_no_z_fighting, assert_nothing_floats};
    use crate::catalogue::items::util::{
        assert_no_tilted_parents, assert_sanitize_stable, placed, triangle_count,
    };

    #[test]
    fn build_round_trips_through_sanitize() {
        assert_sanitize_stable(&build_tree(), "glyph_stone");
    }

    #[test]
    fn the_stone_stands_whole() {
        let stone = build_tree();
        assert_no_tilted_parents(&stone, "glyph_stone");
        assert_no_z_fighting(&stone, "glyph_stone");
        assert_nothing_floats(&stone, "glyph_stone");
    }

    /// Everything written lies on a slab's face: inside its edges, which
    /// draw in toward the top, and clear of the plinth.
    #[test]
    fn the_writing_stays_on_the_slab() {
        let stone = build_tree();
        let mut written = 0;
        for p in placed(&stone) {
            let Some(b) = &p.drawn else { continue };
            // The parts proud of either face, but not the plinth under them.
            let proud = b.min.z.min(-b.max.z) < FACE - 0.001;
            if !proud || b.max.y < FOOT + 0.02 {
                continue;
            }
            written += 1;
            let up = (b.max.y - FOOT) / SLAB[1];
            let half = SLAB[0] * 0.5 * (1.0 - DRAW * up);
            assert!(
                b.min.y > FOOT && up < 1.0 && b.max.x.max(-b.min.x) < half - 0.02,
                "a mark at {} leaves the slab",
                p.world.translation
            );
        }
        let marks: usize = WRITING.iter().flatten().map(|m| m.len()).sum();
        assert!(written > marks, "only {written} parts are written");
    }

    #[test]
    fn its_cost_is_bounded() {
        let triangles = triangle_count(&build_tree());
        assert!(triangles < 6_000, "{triangles} triangles");
    }
}
