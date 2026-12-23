//! Black monolith - the Alien-Monolithic landmark and the kit's lit hero. A
//! slab of volcanic glass eleven metres high hangs over a round dark pool. A
//! perfect half circle is cut from its head, and the ball it was cut for
//! hangs in it, a hand from the walls, turning slowly; one ring of light runs
//! round both, half of it written on the slab and half on the air. Writing
//! runs down the front from under the cut, the site's sign stands on the
//! back, four claws lean in over the pool's rim.
//!
//! [`head`] is shared with the poor landmark, which is this slab after its
//! fall. Every light on it is trim the ruin pass can darken.

use crate::catalogue::items::fx::light::{Lamp, lit_at};
use crate::catalogue::items::util::{
    attach, bind, footing_disc, glow, id_quat, nest, prim, prim_scaled, quat_mul, quat_x, quat_z,
    sphere, steady, torus, turning, with_cut,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::{Generator, GeneratorKind, SovereignMaterialSettings};
use crate::seeded_defaults::ThemeArchetype;

use super::cuts::{
    Ink, ball, hollow, hollow_ends, inks, leaves, mirror, plate, satin, seam, stand, thread,
    upright_ring, written_pool,
};
use super::relic::{WHOLE, claw, polished, pool, ring};
use super::{ENERGY_BLUE, GLYPH_CYAN, fx};

pub struct BlackMonolith;

impl CatalogueEntry for BlackMonolith {
    fn slug(&self) -> &'static str {
        "black_monolith"
    }
    fn name(&self) -> &'static str {
        "Black Monolith"
    }
    fn description(&self) -> &'static str {
        "A great slab of black glass hanging over a dark pool, its hollowed head holding a black ball that touches nothing."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Landmark
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::AlienMonolithic]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::MONOLITH_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 9.0,
            min_spawn_dist: 50.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The slab: half its width, its depth and the joint between its two halves.
pub(super) const HALF: f32 = 1.70;
pub(super) const DEEP: f32 = 1.20;
pub(super) const JOINT: f32 = 0.08;
/// Its foot over the ground, and the middle of the round cut in its head,
/// where its two horns end.
const FOOT: f32 = 1.05;
const HEAD: f32 = 11.0;
/// The round cut and the ball that hangs in it.
pub(super) const CUT: f32 = 1.28;
pub(super) const BALL: f32 = 1.10;
/// The stand: its radius, its height and the middle of its rim of stones.
pub(super) const STAND: f32 = 5.2;
pub(super) const TOP: f32 = 0.44;
const RIM: f32 = 4.2;
pub(super) const STONES: usize = 16;

/// A claw at the pool's rim: how far out, how high and how thick.
pub(super) const CLAW: [(f32, f32, f32); 5] = [
    (4.35, 0.36, 0.25),
    (4.78, 1.15, 0.225),
    (4.86, 1.95, 0.170),
    (4.62, 2.70, 0.100),
    (4.15, 3.25, 0.020),
];

/// The slab from height `from` up to its horns, `cut` metres of a round cut's
/// middle at `head`: its two halves, and the walls of the cut in each.
pub(super) fn head(from: f32, head: f32, coat: &SovereignMaterialSettings) -> Vec<Generator> {
    let mut parts = leaves(
        [-HALF, from, -DEEP * 0.5],
        [HALF, head - hollow_ends(CUT), DEEP * 0.5],
        JOINT,
        0.10,
        coat,
    );
    let leaf = (DEEP - JOINT) * 0.5;
    for z in [-1.0, 1.0] {
        let at = [0.0, head, z * (JOINT + leaf) * 0.5];
        parts.extend(hollow(at, CUT, HALF, leaf, 1.0, coat));
    }
    parts
}

/// One stone of the pool's rim, a length of a ring pressed flat.
pub(super) fn rim_stone(k: usize, coat: SovereignMaterialSettings) -> Generator {
    const JOINTS: f32 = 0.06;
    let turns = [JOINTS, 1.0 - JOINTS].map(|t| (k as f32 + t) / STONES as f32);
    let mut kind = torus(0.31, RIM, coat);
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
        [0.0, TOP + 0.01, 0.0],
        id_quat(),
        [1.0, 0.42, 1.0],
    )
}

fn build_tree() -> Generator {
    let face = DEEP * 0.5;
    let mut parts = vec![
        thread(STAND * 0.9 + 0.005, 0.022, 48, [0.0, 0.27, 0.0]),
        // The light under the rim, seen in its joints.
        ring(RIM, 0.09, WHOLE, [0.0, TOP + 0.01, 0.0], seam()),
    ];
    parts.extend((0..STONES).map(|k| rim_stone(k, polished())));
    parts.extend(written_pool(3.3, 0.014, [0.0, TOP + 0.03, 0.0]));
    for k in 0..4 {
        let turn = k as f32 / 4.0 + 0.125;
        parts.push(claw(turn, &CLAW, 8, polished()));
        let vein: Vec<(f32, f32, f32)> = CLAW[1..4]
            .iter()
            .map(|&(out, y, thick)| (out - thick * 0.93, y, 0.022))
            .collect();
        parts.push(claw(turn, &vein, 6, glow(GLYPH_CYAN, 2.4)));
    }
    // What hangs, from here on: the slab, its light and its writing.
    let mut slab = head(FOOT, HEAD, &mirror());
    let [line, heart] = inks();
    let mut light = Ink::default();
    let tall = HEAD - FOOT;
    for x in [-1.0, 1.0] {
        light.stroke(
            [x * (HALF - 0.05), FOOT + tall * 0.5, 0.0],
            [0.06, tall - 0.04, JOINT + 0.004],
        );
        light.stroke(
            [x * (HALF + CUT * 1.03) * 0.5, HEAD - 0.05, 0.0],
            [HALF - CUT - 0.20, 0.06, JOINT + 0.004],
        );
    }
    light.stroke(
        [0.0, FOOT + 0.05, 0.0],
        [HALF * 2.0 - 0.16, 0.06, JOINT + 0.004],
    );
    slab.push(light.dry([seam(), heart.clone()]));
    let mut writing = Ink::default();
    writing.lines([0.0, 9.05, -face], [-1.0, 0.0], 20, 3.6, |_| 1.45);
    slab.push(writing.dry([line, heart]));
    let mut slab = bind(slab);
    slab.extend(plate(1.25, [0.0, 5.3, face], false, inks(), pool()));
    // The seam in the cut, and the ring round it: written on the slab below
    // the horns, on the air above them.
    slab.push(upright_ring(
        CUT + 0.13,
        0.035,
        [0.5, 1.0],
        [0.0, HEAD, 0.0],
        seam(),
    ));
    for z in [-1.0, 1.0] {
        for span in [[0.52, 0.98], [0.02, 0.215], [0.285, 0.48]] {
            slab.push(upright_ring(
                1.49,
                0.021,
                span,
                [0.0, HEAD, z * (face + 0.022)],
                glow(GLYPH_CYAN, 2.4),
            ));
        }
    }
    let hub = slab.remove(0);
    parts.push(nest(hub, slab));
    let tilt = quat_mul(quat_z(0.42), quat_x(0.30));
    let at = [0.0, HEAD, 0.0];
    parts.push(turning(
        prim(sphere(0.1, 2, glow(GLYPH_CYAN, 2.4)), at, id_quat()),
        [0.0, 1.0, 0.0],
        steady(5.0),
        ball(BALL, at, tilt),
    ));
    // The lamps are the light the slab hangs on: one before it, one behind.
    for (k, z) in [-2.4, 2.4].into_iter().enumerate() {
        parts.push(lit_at(
            ring(
                1.05 + 0.10 * k as f32,
                0.03,
                WHOLE,
                [0.0, TOP + 0.05, 0.0],
                glow(ENERGY_BLUE, 2.4),
            ),
            Lamp::Bulb { over: 2.4 },
            [0.0, 2.2, z],
        ));
    }
    let mut root = nest(stand(STAND, TOP, satin()), parts);
    root.audio = fx::monolith_hum();
    attach(&mut root, footing_disc(STAND, 9.0));
    attach(&mut root, fx::energy_motes([0.0, 0.7, 0.0], 0x0A30_8112));
    root
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalogue::items::util::has_emissive;

    /// The kit's lit hero keeps its light, so escalation's ruin pass has
    /// something to snuff.
    #[test]
    fn the_monolith_is_lit() {
        assert!(has_emissive(&BlackMonolith.build("")));
    }

    /// The ball hangs clear of the cut on every side.
    #[test]
    fn the_ball_touches_nothing() {
        assert!((0.10..0.25).contains(&(CUT - BALL)));
    }
}
