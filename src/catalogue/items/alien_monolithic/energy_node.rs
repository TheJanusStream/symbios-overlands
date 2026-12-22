//! Energy node - an Alien-Monolithic prop. Three claws of volcanic glass
//! rise from a six-sided foot and hold a small star between them without
//! touching it; two thin rings turn round it, one tumbling over its own
//! width, one running round with four beads on it. The star is the lamp:
//! by night it lights the ground round the foot. Lit trim the ruin pass can
//! darken.

use crate::catalogue::items::fx::light::{Lamp, lit};
use crate::catalogue::items::util::{
    cylinder_tapered, glow, id_quat, lathe, nest, prim, quat_x, quat_z, solid, sphere, steady,
    turning,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::{Generator, Spin};
use crate::seeded_defaults::ThemeArchetype;

use super::relic::{STAR, WHOLE, claw, drawn_in, honed, polished, ring, round, turned};
use super::{ENERGY_BLUE, GLYPH_CYAN, GLYPH_VIOLET, fx};

pub struct EnergyNode;

impl CatalogueEntry for EnergyNode {
    fn slug(&self) -> &'static str {
        "energy_node"
    }
    fn name(&self) -> &'static str {
        "Energy Node"
    }
    fn description(&self) -> &'static str {
        "Three claws of black glass holding a small star between them, two thin rings turning round it."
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
            clearance: 0.6,
            min_spawn_dist: 18.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The star's height and size, and the two rings round it.
const STAR_Y: f32 = 1.12;
const STAR_R: f32 = 0.15;
const TUMBLING_R: f32 = 0.235;
const BEADED_R: f32 = 0.285;
/// How far the beaded ring leans.
const LEAN: f32 = -0.80;

/// A claw: how far out, how high and how thick, from its foot to its tip.
const CLAW: [(f32, f32, f32); 6] = [
    (0.30, 0.13, 0.075),
    (0.45, 0.42, 0.070),
    (0.50, 0.80, 0.056),
    (0.44, 1.16, 0.040),
    (0.30, 1.42, 0.024),
    (0.17, 1.53, 0.011),
];

fn build_tree() -> Generator {
    let foot = |radius: f32, height: f32, draw: f32, material| {
        drawn_in(
            cylinder_tapered(radius, height, 6, 0.0, material),
            [draw, draw],
            0.0,
        )
    };
    let mut parts = vec![
        prim(
            foot(0.36, 0.10, 0.16, polished()),
            [0.0, 0.165, 0.0],
            id_quat(),
        ),
        ring(0.27, 0.014, WHOLE, [0.0, 0.216, 0.0], glow(GLYPH_CYAN, 2.6)),
        // A drop drawn up toward the star.
        prim(
            lathe(
                &[
                    (0.0, 0.0),
                    (0.20, 0.0),
                    (0.12, 0.05),
                    (0.05, 0.10),
                    (0.03, 0.20),
                    (0.0, 0.26),
                ],
                24,
                true,
                polished(),
            ),
            [0.0, 0.21, 0.0],
            id_quat(),
        ),
    ];
    for k in 0..3 {
        let turn = k as f32 / 3.0 + 0.25;
        parts.push(claw(turn, &CLAW, 8, polished()));
        // A vein of light up its inner side.
        let vein: Vec<(f32, f32, f32)> = CLAW[1..5]
            .iter()
            .map(|&(out, y, thick)| (out - thick * 0.86, y + 0.01, 0.012))
            .collect();
        parts.push(claw(turn, &vein, 6, glow(GLYPH_CYAN, 2.6)));
    }
    parts.extend(star());
    nest(
        prim(
            solid(foot(0.46, 0.12, 0.10, honed())),
            [0.0, 0.06, 0.0],
            id_quat(),
        ),
        parts,
    )
}

/// The star with its two rings.
fn star() -> Vec<Generator> {
    let at = [0.0, STAR_Y, 0.0];
    let mut star = lit(
        prim(sphere(STAR_R, 5, glow(STAR, 3.0)), at, id_quat()),
        Lamp::Bulb { over: STAR_Y },
    );
    star.audio = fx::power_shimmer();
    // Tumbling about its own width.
    let mut tumbling = ring(TUMBLING_R, 0.013, WHOLE, at, glow(ENERGY_BLUE, 2.8));
    tumbling.transform.rotation = quat_x(0.95);
    tumbling.spin = Some(Spin::about([1.0, 0.0, 0.0], steady(24.0)));
    // Running round its own axis, which only its beads show. The hub is a
    // seed hidden in the star.
    let mut beaded = vec![ring(
        BEADED_R,
        0.011,
        WHOLE,
        [0.0; 3],
        glow(GLYPH_VIOLET, 2.8),
    )];
    for k in 0..4 {
        beaded.push(prim(
            sphere(0.022, 3, glow(GLYPH_VIOLET, 2.8)),
            round(BEADED_R, k as f32 / 4.0 + 0.1, 0.0),
            id_quat(),
        ));
    }
    let (sin, cos) = LEAN.sin_cos();
    let beads = turning(
        prim(sphere(0.02, 2, glow(STAR, 3.0)), at, id_quat()),
        [-sin, cos, 0.0],
        steady(-18.0),
        turned(beaded, quat_z(LEAN), at),
    );
    vec![star, tumbling, beads]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalogue::items::overhaul::{assert_no_z_fighting, assert_nothing_floats_but};
    use crate::catalogue::items::util::{
        assert_no_tilted_parents, assert_sanitize_stable, placed, placed_at, triangle_count,
    };

    #[test]
    fn build_round_trips_through_sanitize() {
        assert_sanitize_stable(&build_tree(), "energy_node");
    }

    /// The star and its rings hang in the claws' hold, touching nothing.
    #[test]
    fn the_node_stands_whole_but_for_its_star() {
        let node = build_tree();
        let n = node.children.len();
        assert_no_tilted_parents(&node, "energy_node");
        assert_no_z_fighting(&node, "energy_node");
        assert_nothing_floats_but(&node, "energy_node", &[&[n - 3], &[n - 2], &[n - 1]]);
    }

    /// The rings turn clear of the star, of each other and of the claws,
    /// whichever way they stand.
    #[test]
    fn the_rings_turn_clear() {
        let thick = 0.022;
        assert!(TUMBLING_R - thick > STAR_R);
        assert!(BEADED_R - thick > TUMBLING_R + 0.013);
        let star = bevy::math::Vec2::new(0.0, STAR_Y);
        for pair in CLAW.windows(2) {
            for k in 0..=20 {
                let t = k as f32 / 20.0;
                let mix = |a: f32, b: f32| a + (b - a) * t;
                let (a, b) = (pair[0], pair[1]);
                let at = bevy::math::Vec2::new(mix(a.0, b.0), mix(a.1, b.1));
                let gap = at.distance(star) - mix(a.2, b.2) - BEADED_R - thick;
                assert!(gap > 0.02, "a claw stands {gap} m from the rings");
            }
        }
    }

    /// The beaded ring runs in its own plane: every bead keeps to the ring
    /// as it turns.
    #[test]
    fn the_beads_run_along_their_ring() {
        let node = build_tree();
        let plane = |t: f64| {
            let nodes = placed_at(&node, t, 1.0);
            let hub = node.children.len() - 1;
            nodes
                .iter()
                .filter(|p| p.path.len() == 2 && p.path[0] == hub)
                .map(|p| p.world.translation)
                .collect::<Vec<_>>()
        };
        let still = placed(&node);
        let ring = still
            .iter()
            .find(|p| p.path == [node.children.len() - 1, 0])
            .expect("the ring is the hub's first part");
        let up = ring.world.rotation * bevy::math::Vec3::Y;
        let middle = ring.world.translation;
        let (rest, later) = (plane(0.0), plane(3.0));
        assert_eq!(later.len(), 5);
        for bead in &later[1..] {
            let arm = *bead - middle;
            assert!(arm.dot(up).abs() < 2e-3, "a bead leaves the ring: {arm}");
            assert!((arm.length() - BEADED_R).abs() < 2e-3);
        }
        assert!(rest[1].distance(later[1]) > 0.1, "the beads stand still");
    }

    #[test]
    fn its_cost_is_bounded() {
        let triangles = triangle_count(&build_tree());
        assert!(triangles < 9_000, "{triangles} triangles");
    }
}
