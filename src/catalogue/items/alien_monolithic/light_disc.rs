//! Light disc - an Alien-Monolithic prop. A raised pad to stand on: twelve
//! rounded stones of volcanic glass with light in their joints round a dark
//! pool, the site's sign written across it, four fins leaning in over the
//! rim. Three rings of light stand over the pad and rise and sink one after
//! another, under a small star that lights the pad by night. Lit trim the
//! ruin pass can darken.

use crate::catalogue::items::fx::light::{Lamp, lit};
use crate::catalogue::items::util::{
    cylinder_tapered, glow, id_quat, lathe, nest, prim, prim_scaled, solid, sphere, torus, with_cut,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::{Fp, Generator, GeneratorKind, Slide, SlideTerm};
use crate::seeded_defaults::ThemeArchetype;

use super::relic::{STAR, WHOLE, claw, honed, polished, pool, ring, sign, turned};
use super::{ENERGY_BLUE, GLYPH_CYAN, GLYPH_VIOLET, fx};

pub struct LightDisc;

impl CatalogueEntry for LightDisc {
    fn slug(&self) -> &'static str {
        "light_disc"
    }
    fn name(&self) -> &'static str {
        "Light Disc"
    }
    fn description(&self) -> &'static str {
        "A raised pad of black glass stones round a dark pool, a sign of light across it and rings of light standing over it."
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
            clearance: 1.2,
            min_spawn_dist: 18.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The rim's stones, and the share of its place each fills.
const STONES: usize = 12;
const FILLS: f32 = 0.90;
/// The top of the pool, that the sign is written on: high enough that no
/// slope a seeded pad is set on covers it.
const POOL_Y: f32 = 0.37;
/// The middle of the rim's stones.
const RIM_Y: f32 = POOL_Y - 0.025;
/// The star over the pad.
const STAR_Y: f32 = 1.43;
/// The rings over the pad: radius, height and colour.
const RINGS: [(f32, f32, [f32; 3]); 3] = [
    (0.60, 0.67, ENERGY_BLUE),
    (0.44, 0.97, GLYPH_CYAN),
    (0.27, 1.23, GLYPH_VIOLET),
];
/// How far a ring rises and sinks.
const BOB: f32 = 0.05;

/// The drum under the pad, its foot flared: how far out and how high.
const DRUM: [(f32, f32); 6] = [
    (0.0, 0.0),
    (1.26, 0.0),
    (1.26, 0.06),
    (1.19, 0.10),
    (1.16, 0.32),
    (0.0, 0.32),
];

/// A fin and the vein of light on its inner side: how far out, how high and
/// how thick.
const FIN: [(f32, f32, f32); 4] = [
    (1.14, 0.37, 0.085),
    (1.20, 0.65, 0.070),
    (1.17, 0.97, 0.046),
    (1.05, 1.23, 0.012),
];
const VEIN: [(f32, f32, f32); 3] = [
    (1.09, 0.55, 0.014),
    (1.125, 0.70, 0.014),
    (1.12, 0.91, 0.012),
];

fn build_tree() -> Generator {
    let mut parts = vec![
        // The light under the rim, seen in its joints.
        ring(
            1.12,
            0.045,
            WHOLE,
            [0.0, RIM_Y, 0.0],
            glow(ENERGY_BLUE, 1.8),
        ),
        // And a thread of it in the shadow under them.
        ring(
            1.165,
            0.014,
            WHOLE,
            [0.0, RIM_Y - 0.075, 0.0],
            glow(ENERGY_BLUE, 2.2),
        ),
        prim(
            solid(cylinder_tapered(0.965, 0.06, 48, 0.0, pool())),
            [0.0, POOL_Y - 0.03, 0.0],
            id_quat(),
        ),
        ring(
            0.945,
            0.014,
            WHOLE,
            [0.0, POOL_Y + 0.004, 0.0],
            glow(GLYPH_CYAN, 2.2),
        ),
    ];
    parts.extend((0..STONES).map(stone));
    parts.extend(turned(
        sign(0.74, 0.017, glow(GLYPH_CYAN, 2.2), glow(GLYPH_VIOLET, 2.5)),
        id_quat(),
        [0.0, POOL_Y + 0.004, 0.0],
    ));
    for k in 0..4 {
        let turn = k as f32 / 4.0 + 0.125;
        parts.push(claw(turn, &FIN, 6, polished()));
        parts.push(claw(turn, &VEIN, 6, glow(GLYPH_CYAN, 2.2)));
    }
    for (k, (radius, y, color)) in RINGS.into_iter().enumerate() {
        let mut light = ring(radius, 0.011, WHOLE, [0.0, y, 0.0], glow(color, 2.3));
        light.slide = Some(Slide::along(
            [0.0, 1.0, 0.0],
            SlideTerm::Swing {
                amplitude: Fp(BOB),
                period: Fp(6.0),
                // One after another, from the pad up.
                phase: Fp((360.0 - 60.0 * k as f32) % 360.0),
            },
        ));
        parts.push(light);
    }
    let mut star = lit(
        prim(
            sphere(0.055, 4, glow(STAR, 3.0)),
            [0.0, STAR_Y, 0.0],
            id_quat(),
        ),
        Lamp::Bulb {
            over: STAR_Y - POOL_Y,
        },
    );
    star.audio = fx::power_shimmer();
    parts.push(star);
    nest(
        prim(
            solid(lathe(&DRUM, 48, false, honed())),
            [0.0, 0.0, 0.0],
            id_quat(),
        ),
        parts,
    )
}

/// One stone of the rim: a length of a ring pressed flat, a joint short of
/// the next.
fn stone(k: usize) -> Generator {
    let gap = (1.0 - FILLS) * 0.5;
    let turns = [gap, 1.0 - gap].map(|t| (k as f32 + t) / STONES as f32);
    let mut kind = torus(0.155, 1.13, polished());
    if let GeneratorKind::Torus {
        minor_resolution,
        major_resolution,
        ..
    } = &mut kind
    {
        (*minor_resolution, *major_resolution) = (10, 6);
    }
    prim_scaled(
        with_cut(kind, turns, WHOLE, 0.0),
        [0.0, RIM_Y, 0.0],
        id_quat(),
        [1.0, 0.52, 1.0],
    )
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
        assert_sanitize_stable(&build_tree(), "light_disc");
    }

    /// The rings and the star stand in the air over the pad.
    #[test]
    fn the_pad_is_whole_and_its_rings_float() {
        let disc = build_tree();
        let n = disc.children.len();
        assert_no_tilted_parents(&disc, "light_disc");
        assert_no_z_fighting(&disc, "light_disc");
        let floating: Vec<[usize; 1]> = (n - 4..n).map(|k| [k]).collect();
        let floating: Vec<&[usize]> = floating.iter().map(|p| p.as_slice()).collect();
        assert_nothing_floats_but(&disc, "light_disc", &floating);
    }

    #[test]
    fn no_slope_covers_the_pad() {
        assert_no_slope_covers_the_pool(&build_tree(), "light_disc");
    }

    /// The rings keep their order as they rise and sink, below the star and
    /// inside the fins.
    #[test]
    fn the_rings_keep_apart() {
        let disc = build_tree();
        let n = disc.children.len();
        for k in 0..24 {
            let nodes = placed_at(&disc, f64::from(k) * 0.37, 1.0);
            let heights: Vec<f32> = (n - 4..n)
                .map(|c| {
                    let node = nodes.iter().find(|p| p.path == [c]).expect("a ring");
                    node.world.translation.y
                })
                .collect();
            for pair in heights.windows(2) {
                assert!(pair[1] - pair[0] > 0.08, "two rings meet at {heights:?}");
            }
        }
        let tip = FIN[3].0 - FIN[3].2;
        assert!(RINGS.iter().all(|r| r.0 + 0.1 < tip));
    }

    #[test]
    fn its_cost_is_bounded() {
        let triangles = triangle_count(&build_tree());
        assert!(triangles < 14_000, "{triangles} triangles");
    }
}
