//! Floating cube - an Alien-Monolithic prop. Eight blocks of volcanic glass
//! with light in the joints between them make one cube, standing on a corner
//! in the air over an eight-sided stand. The stand carries the site's sign
//! in a dark pool, and four horns that hold the cube up without touching it.
//! The cube turns slowly and rises and sinks a little; by night the ring
//! round the sign lights the stand. Lit trim the ruin pass can darken.
//!
//! A turning part has no collider, so a still ball hidden in the cube
//! ([`HEART_R`]) is what a visitor bumps into.

use std::f32::consts::FRAC_PI_4;

use crate::catalogue::items::fx::light::{Lamp, lit_at};
use crate::catalogue::items::util::{
    cuboid_tapered, cylinder_tapered, glow, id_quat, nest, prim, quat_mul, quat_x, quat_y, quat_z,
    solid, sphere, steady, torus, turning,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::{Fp, Generator, GeneratorKind, Slide, SlideTerm};
use crate::seeded_defaults::ThemeArchetype;

use super::relic::{WHOLE, bevelled, claw, drawn_in, honed, polished, pool, ring, sign, turned};
use super::{ENERGY_BLUE, GLYPH_CYAN, GLYPH_VIOLET, fx};

pub struct FloatingCube;

impl CatalogueEntry for FloatingCube {
    fn slug(&self) -> &'static str {
        "floating_cube"
    }
    fn name(&self) -> &'static str {
        "Floating Cube"
    }
    fn description(&self) -> &'static str {
        "Eight blocks of black glass, light in their joints, hovering as one cube on its corner above a lit stand."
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

/// The cube's middle and side, and the joint between its blocks.
const MIDDLE: f32 = 1.65;
const SIDE: f32 = 0.92;
const JOINT: f32 = 0.060;
/// The still ball inside it.
const HEART_R: f32 = 0.38;
/// The sign on the stand: high enough that no slope a seeded stand is set
/// on covers it.
const SIGN_Y: f32 = 0.373;
/// How far it rises and sinks.
const BOB: f32 = 0.05;

/// A horn of the stand: how far out, how high and how thick.
const HORN: [(f32, f32, f32); 4] = [
    (0.70, 0.33, 0.055),
    (0.74, 0.49, 0.045),
    (0.66, 0.66, 0.028),
    (0.55, 0.75, 0.010),
];

fn build_tree() -> Generator {
    let step = |radius: f32, height: f32, draw: f32, material| {
        solid(drawn_in(
            cylinder_tapered(radius, height, 8, 0.0, material),
            [draw, draw],
            0.0,
        ))
    };
    // An eight-sided thread of light where the stand's top oversails it.
    let mut thread = torus(0.013, 0.69, glow(ENERGY_BLUE, 2.2));
    if let GeneratorKind::Torus {
        minor_resolution,
        major_resolution,
        ..
    } = &mut thread
    {
        (*minor_resolution, *major_resolution) = (6, 8);
    }
    let mut parts = vec![
        prim(thread, [0.0, 0.285, 0.0], id_quat()),
        prim(
            step(0.70, 0.055, 0.10, polished()),
            [0.0, SIGN_Y - 0.041, 0.0],
            id_quat(),
        ),
        prim(
            cylinder_tapered(0.43, 0.04, 32, 0.0, pool()),
            [0.0, SIGN_Y - 0.024, 0.0],
            id_quat(),
        ),
        // Its light stands in the air over the sign, under the cube.
        lit_at(
            ring(
                0.485,
                0.018,
                WHOLE,
                [0.0, SIGN_Y - 0.009, 0.0],
                glow(ENERGY_BLUE, 2.4),
            ),
            Lamp::Bulb { over: 0.35 },
            [0.0, SIGN_Y + 0.35, 0.0],
        ),
    ];
    parts.extend(turned(
        sign(0.33, 0.010, glow(GLYPH_CYAN, 2.0), glow(GLYPH_VIOLET, 2.4)),
        id_quat(),
        [0.0, SIGN_Y, 0.0],
    ));
    for k in 0..4 {
        parts.push(claw(k as f32 / 4.0 + 0.125, &HORN, 6, polished()));
    }
    let mut heart = prim(
        solid(sphere(HEART_R, 3, glow(GLYPH_CYAN, 2.6))),
        [0.0, MIDDLE, 0.0],
        id_quat(),
    );
    heart.audio = fx::monolith_hum();
    parts.push(heart);
    parts.push(cube());
    nest(
        prim(
            step(0.80, 0.31, 0.16, honed()),
            [0.0, 0.155, 0.0],
            id_quat(),
        ),
        parts,
    )
}

/// The cube on its corner: eight blocks and the three sheets of light
/// between them, turning round a seed hidden in its middle.
fn cube() -> Generator {
    let block = (SIDE - JOINT) * 0.5;
    let out = (block + JOINT) * 0.5;
    let mut parts = Vec::new();
    for x in [-out, out] {
        for y in [-out, out] {
            for z in [-out, out] {
                parts.push(prim(
                    bevelled([block; 3], 0.022, 1, polished()),
                    [x, y, z],
                    id_quat(),
                ));
            }
        }
    }
    // Each a little smaller than the last, so no two end in one plane.
    let wide = [0.030, 0.036, 0.042].map(|short| SIDE - short);
    let thin = 0.026;
    for size in [
        [wide[0], wide[0], thin],
        [wide[1], thin, wide[1]],
        [thin, wide[2], wide[2]],
    ] {
        parts.push(prim(
            cuboid_tapered(size, 0.0, glow(GLYPH_CYAN, 1.9)),
            [0.0; 3],
            id_quat(),
        ));
    }
    // A corner straight down, then a little round, off the stand's flats.
    let on_corner = quat_mul(quat_x(0.5_f32.sqrt().atan()), quat_z(FRAC_PI_4));
    let at = [0.0, MIDDLE, 0.0];
    let mut hub = turning(
        prim(sphere(0.05, 2, glow(GLYPH_CYAN, 2.6)), at, id_quat()),
        [0.0, 1.0, 0.0],
        steady(9.0),
        turned(parts, quat_mul(quat_y(0.35), on_corner), at),
    );
    hub.slide = Some(Slide::along(
        [0.0, 1.0, 0.0],
        SlideTerm::Swing {
            amplitude: Fp(BOB),
            period: Fp(8.0),
            phase: Fp(0.0),
        },
    ));
    hub
}

#[cfg(test)]
mod tests {
    use super::super::relic::assert_no_slope_covers_the_pool;
    use super::*;
    use crate::catalogue::items::overhaul::{assert_no_z_fighting, assert_nothing_floats_but};
    use crate::catalogue::items::util::{
        assert_no_tilted_parents, assert_sanitize_stable, placed_at, triangle_count,
    };

    #[test]
    fn build_round_trips_through_sanitize() {
        assert_sanitize_stable(&build_tree(), "floating_cube");
    }

    /// The cube floats: nothing holds it but its idea.
    #[test]
    fn the_stand_is_whole_and_the_cube_floats() {
        let tree = build_tree();
        let n = tree.children.len();
        assert_no_tilted_parents(&tree, "floating_cube");
        assert_no_z_fighting(&tree, "floating_cube");
        assert_nothing_floats_but(&tree, "floating_cube", &[&[n - 2], &[n - 1]]);
    }

    #[test]
    fn no_slope_covers_the_sign() {
        assert_no_slope_covers_the_pool(&build_tree(), "floating_cube");
    }

    /// Wherever it is in its turn and its rise, the cube stands on its
    /// lowest corner over the stand's middle, clears the horns, and keeps
    /// the still ball inside it.
    #[test]
    fn the_cube_clears_its_stand_and_hides_its_heart() {
        let tree = build_tree();
        let hub = tree.children.len() - 1;
        let horns = HORN.iter().map(|h| h.1 + h.2).fold(0.0, f32::max);
        for k in 0..16 {
            let nodes = placed_at(&tree, f64::from(k) * 2.7, 1.0);
            let blocks: Vec<_> = nodes
                .iter()
                .filter(|p| p.path.len() == 2 && p.path[0] == hub)
                .take(8)
                .collect();
            assert_eq!(blocks.len(), 8);
            let half = (SIDE - JOINT) * 0.25;
            let mut lowest = bevy::math::Vec3::splat(f32::MAX);
            for b in &blocks {
                for x in [-half, half] {
                    for y in [-half, half] {
                        for z in [-half, half] {
                            let corner = b.at([x, y, z]);
                            if corner.y < lowest.y {
                                lowest = corner;
                            }
                        }
                    }
                }
            }
            // The hub and the ball, however far the cube has risen or sunk.
            let middle = |c: usize| {
                let node = nodes.iter().find(|p| p.path == [c]).expect("a middle");
                node.world.translation
            };
            let off = middle(hub).distance(middle(hub - 1));
            assert!(
                HEART_R + off < SIDE * 0.5 - 0.02,
                "the still ball shows through the cube, {off} m off its middle"
            );
            assert!(lowest.y > horns, "the cube sinks to {} m", lowest.y);
            assert!(
                lowest.x.hypot(lowest.z) < 0.02,
                "the cube stands on {lowest}, not on its corner"
            );
        }
    }

    #[test]
    fn its_cost_is_bounded() {
        let triangles = triangle_count(&build_tree());
        assert!(triangles < 6_000, "{triangles} triangles");
    }
}
