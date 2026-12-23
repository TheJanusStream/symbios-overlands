//! Signal fire - a Post-Apocalypse prop: the camp's light for whoever is
//! still on the road (#972). The drum of a washing machine sits on a
//! signpost braced with pipe; the fire in it shines out through every hole,
//! and a satellite dish painted as a sun throws it down the road. The arrow
//! below points home.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use crate::catalogue::items::fx::light::{Lamp, lit};
use crate::catalogue::items::util::{
    attach, boss, cone, drum, firm, hoop, id_quat, jitter, nest, plus, prim, quat_mul, quat_x,
    quat_y, quat_z, thrown, tipped, turned, turns, up_along,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::coats::{BONE, CORAL, Coat, SUN};
use super::fx;
use super::garden::grass;
use super::salvage::{bound, rod, rubble, wash_drum};
use super::stencils::cut;
use super::stencils::{Sign, sign, star};

pub struct SignalFire;

impl CatalogueEntry for SignalFire {
    fn slug(&self) -> &'static str {
        "signal_fire"
    }
    fn name(&self) -> &'static str {
        "Signal Fire"
    }
    fn description(&self) -> &'static str {
        "Washing-machine drum on a road sign's post, a fire in it, a painted dish behind to throw the light."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Prop
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::PostApoc]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::POSTAPOC_BAND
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

/// The post's height, and the drum's half width and depth.
const POST: f32 = 2.30;
const DRUM_R: f32 = 0.36;
const DRUM_H: f32 = 0.52;

fn build_tree() -> Generator {
    let root = firm(drum(0.055, POST, 12, [0.0, POST / 2.0, 0.0], Coat::Steel));
    let mut parts = Vec::new();
    // Three braces of pipe, their feet let into the ground.
    for (i, turn) in turns(3) {
        let turn = turn + 0.52;
        let foot = [0.72 * turn.cos(), -0.08, 0.72 * turn.sin()];
        parts.push(rod(
            foot,
            [0.0, 1.30 + 0.03 * i as f32, 0.0],
            0.030,
            Coat::Iron,
        ));
        parts.push(drum(0.08, 0.05, 10, [foot[0], 0.02, foot[2]], Coat::Iron));
    }
    parts.push(drum(0.085, 0.09, 12, [0.0, 1.32, 0.0], Coat::Iron));

    // The arrow home, and a triangle turned to the road behind.
    parts.extend(sign(
        Sign::Way(1.25),
        0.54,
        [0.0, 1.66, -0.085],
        quat_z(0.04),
    ));
    parts.extend(sign(Sign::Bend, 0.40, [0.0, 1.02, 0.080], quat_y(PI)));

    // The drum on its three claws, embers behind its holes.
    let base = POST + 0.03;
    let middle = [0.0, base + DRUM_H / 2.0, 0.0];
    let mut basket = wash_drum(DRUM_R, DRUM_H, Coat::Steel);
    for hole in basket.iter_mut().skip(1) {
        if let Some(common) = hole.kind.common_mut() {
            common.material = Coat::Ember.into();
        }
    }
    parts.extend(basket.into_iter().map(|mut part| {
        part.transform.translation.0 = plus(part.transform.translation.0, middle);
        part
    }));
    parts.push(drum(0.20, 0.06, 14, [0.0, base - 0.01, 0.0], Coat::Iron));
    parts.push(hoop(
        [DRUM_R + 0.012, 0.018],
        [6, 24],
        plus(middle, [0.0, 0.13, 0.0]),
        CORAL,
    ));

    // Billets that stick up out of the fire.
    for (i, turn) in turns(6) {
        let lean = 0.16 + 0.05 * jitter(i, 2);
        let foot = [0.10 * turn.cos(), middle[1] - 0.10, 0.10 * turn.sin()];
        let high = DRUM_H * 0.5 + 0.20 + 0.06 * jitter(i, 4);
        let tip = plus(
            foot,
            [lean * 1.3 * turn.cos(), high, lean * 1.3 * turn.sin()],
        );
        parts.push(rod(foot, tip, 0.036, Coat::Dark));
    }
    // The fire's heart: the lamp. Tongues round it.
    let mut fire = lit(
        boss(
            [0.25, 0.17, 0.25],
            [8, 14],
            plus(middle, [0.0, 0.17, 0.0]),
            Coat::Ember,
        ),
        Lamp::Fire { over: 2.75 },
    );
    fire.audio = fx::fire_crackle();
    parts.push(fire);
    for (i, turn) in turns(5) {
        let at = plus(
            middle,
            [
                0.13 * turn.cos(),
                0.34 + 0.03 * jitter(i, 6),
                0.13 * turn.sin(),
            ],
        );
        let lean = up_along([0.16 * turn.cos(), 1.0, 0.16 * turn.sin()]);
        let high = 0.34 + 0.08 * jitter(i, 7);
        parts.push(tipped(
            prim(cone(0.075, high, 8, Coat::Ember.into()), at, id_quat()),
            lean,
        ));
    }

    // The dish behind it, on an arm from the post.
    let back = quat_x(-1.38);
    let dish = [0.0, POST + 0.74, 0.58];
    let outline = [
        (0.0, 0.0),
        (0.22, 0.02),
        (0.42, 0.08),
        (0.60, 0.18),
        (0.61, 0.195),
        (0.59, 0.20),
        (0.41, 0.10),
        (0.22, 0.04),
        (0.0, 0.02),
    ];
    parts.push(tipped(thrown(&outline, 28, dish, BONE), back));
    let face = |out: f32| plus(dish, turned(back, [0.0, out, 0.0]));
    let flat = quat_mul(back, quat_x(FRAC_PI_2));
    parts.push(cut(&star(12, 0.58), [0.88; 2], face(0.105), flat, SUN));
    parts.push(tipped(drum(0.17, 0.02, 20, face(0.125), CORAL), back));
    parts.push(rod(
        [0.0, POST - 0.35, 0.04],
        plus(dish, [0.0, -0.02, 0.02]),
        0.026,
        Coat::Iron,
    ));
    parts.push(rod(
        [0.0, POST - 0.35, 0.02],
        [0.0, POST - 0.35, 0.10],
        0.040,
        Coat::Iron,
    ));

    // Firewood from crates, stacked against a brace.
    for k in 0..7 {
        let layer = k / 2;
        let across = layer % 2 == 1;
        let off = if k % 2 == 0 { -0.10 } else { 0.10 };
        let at = [-0.42, 0.035 + 0.07 * layer as f32, 0.38];
        let turn = quat_y(0.35 + if across { FRAC_PI_2 } else { 0.0 });
        let coat = [
            Coat::Wood,
            BONE,
            Coat::Wood,
            SUN,
            Coat::Wood,
            CORAL,
            Coat::Wood,
        ][k];
        let size = [0.46 - 0.02 * (k % 3) as f32, 0.066, 0.085];
        parts.push(tipped(
            crate::catalogue::items::util::slab(
                size,
                plus(at, turned(turn, [0.0, 0.0, off])),
                coat,
            ),
            turn,
        ));
    }
    parts.extend(rubble([0.05, 0.0, 0.0], [0.34, 0.34], 0.17, 9, 3));
    for i in 0..4 {
        let turn = TAU * i as f32 / 4.0 + 0.2;
        parts.extend(grass(
            [0.52 * turn.cos(), 0.0, 0.52 * turn.sin()],
            0.22,
            i % 3,
        ));
    }

    let mut root = nest(root, bound(parts));
    attach(
        &mut root,
        fx::fire_flame([0.0, middle[1] + 0.42, 0.0], 0x0A57_F2E2),
    );
    root
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalogue::items::util::has_emissive;

    /// The beacon burns: a glowing fire and the flame over it.
    #[test]
    fn the_signal_burns() {
        let tree = build_tree();
        assert!(has_emissive(&tree));
        let flame =
            |g: &Generator| matches!(g.kind, crate::pds::GeneratorKind::ParticleSystem { .. });
        assert!(tree.children.iter().any(flame));
    }
}
