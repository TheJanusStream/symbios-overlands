//! Tumbleweed - a poor Wild West prop. A ball of dry brush that came to rest
//! against a warm stone and rocks there in every breath of wind; a horned
//! lizard basks beside it and does not mind.
//!
//! Its twigs leave one knot, bend over at the ball's skin and run on along
//! it, which is what makes it roll.

use bevy::math::{Vec3, Vec3Swizzles};

use crate::catalogue::items::util::{
    bind, boss, carried, cushion, firm, id_quat, jitter, nest, turning, wobbling,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::coats::Coat;
use super::desert::{lizard, sandstone, stone, tuft};
use super::joinery::{rod, rods};

pub struct Tumbleweed;

impl CatalogueEntry for Tumbleweed {
    fn slug(&self) -> &'static str {
        "tumbleweed"
    }
    fn name(&self) -> &'static str {
        "Tumbleweed"
    }
    fn description(&self) -> &'static str {
        "Ball of dry brush rocking in the wind beside a warm stone where a horned lizard basks."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Prop
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::WildWest]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::FRONTIER_POOR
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

/// The ball's middle and its half width.
const MIDDLE: [f32; 3] = [0.24, 0.43, 0.06];
const HALF: f32 = 0.42;

/// Which way the `i`th twig sets out, spread evenly over the ball, and the
/// way it curls on.
fn ways(i: usize, of: usize) -> [Vec3; 2] {
    let up = 1.0 - 2.0 * (i as f32 + 0.5) / of as f32;
    let turn = 2.4 * i as f32 + 0.3 * jitter(i, 1);
    let flat = (1.0 - up * up).sqrt();
    let out = Vec3::new(flat * turn.cos(), up, flat * turn.sin());
    let side = Vec3::new(jitter(i, 2), jitter(i, 3), jitter(i, 4)) + 0.2 * out.zxy();
    [out, side.reject_from(out).normalize()]
}

/// The brush: twigs that leave the knot, bend over at the ball's skin and
/// run on along it, forked once.
fn brush() -> Vec<Generator> {
    const TWIGS: usize = 38;
    const COATS: [Coat; 4] = [Coat::Straw, Coat::Raw, Coat::Silver, Coat::Straw];
    let mut parts = Vec::new();
    let middle = Vec3::from(MIDDLE);
    for i in 0..TWIGS {
        let [out, side] = ways(i, TWIGS);
        // `along` is how far it has curled, `share` how far out it is.
        let on = |along: f32, share: f32, thick: f32| {
            let spot = middle + HALF * share * (out * along.cos() + side * along.sin());
            [spot.x, spot.y.max(0.012), spot.z, thick]
        };
        let run = 1.15 + 0.35 * jitter(i, 5);
        let coat = COATS[i % 4];
        parts.extend(rods(
            &[
                on(0.0, 0.10, 0.016),
                on(0.10, 0.62, 0.014),
                on(0.30, 0.93, 0.012),
                on(0.30 + 0.38 * run, 1.0, 0.011),
                on(0.30 + 0.76 * run, 0.97, 0.010),
                on(0.30 + run, 0.88, 0.010),
            ],
            coat,
        ));
        let fork = 0.30 + 0.30 * run;
        let aside = out * fork.cos() + side * fork.sin() + 0.45 * side.cross(out);
        let tip = middle + HALF * 1.03 * aside.normalize();
        let [a, b, c, _] = on(fork, 0.99, 0.0);
        parts.push(rod(
            [a, b, c],
            [tip.x, tip.y.max(0.012), tip.z],
            [0.010; 2],
            coat,
        ));
    }
    parts
}

fn build_tree() -> Generator {
    let knot = boss([0.055, 0.050, 0.060], [6, 10], MIDDLE, Coat::Raw);
    let ball = bind(brush());
    let mut beds = sandstone([0.62, 0.24, 0.46], [-0.42, -0.02, 0.02], 0.25, true);
    let mut parts = lizard([-0.44, 0.205, 0.0], 0.55, 0.40);
    parts.extend(carried(tuft(0.26, 4), [-0.12, 0.0, 0.34], id_quat(), 1.0));
    parts.push(stone(
        [0.19, 0.13, 0.15],
        [-0.02, 0.04, -0.40],
        0.6,
        Coat::PaleRock,
    ));
    parts.push(turning(knot, [0.0, 0.0, 1.0], wobbling(7.0, 3.1), ball));
    // The lowest bed carries all the rest, so it lies square.
    beds.remove(0);
    parts.extend(beds);
    let root = firm(cushion(
        [0.31, 0.06, 0.23],
        [0.38, 0.62],
        [8, 16],
        [-0.42, 0.04, 0.02],
        Coat::Rock,
    ));
    nest(root, parts)
}
