//! Boot hill - a poor Wild West secondary. The graves of those who did not
//! leave town: a rise of red earth and rock, heaps of stones under leaning
//! crosses, a hat on one and boots at the foot of another, a dead tree with
//! a vulture in it. Somebody has left a lantern burning, and cactus flowers
//! where it was not asked.

use crate::catalogue::items::util::{
    attach, bind, boss, carried, cut_round, firm, footing_disc, id_quat, jitter, limb, nest, plus,
    quat_mul, quat_x, quat_y, quat_z, slab, tipped, turned,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::coats::Coat;
use super::desert::{barrel_cactus, prickly_pear, sandstone, stone, tuft, vulture};
use super::joinery::{lantern, rod, rods};

pub struct BootHill;

impl CatalogueEntry for BootHill {
    fn slug(&self) -> &'static str {
        "boot_hill"
    }
    fn name(&self) -> &'static str {
        "Boot Hill"
    }
    fn description(&self) -> &'static str {
        "Stone-heaped graves under leaning crosses on a red rise, a vulture in a dead tree, a lantern left."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::WildWest]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::FRONTIER_POOR
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 4.0,
            min_spawn_dist: 26.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The rise's top at its middle.
const TOP: f32 = 0.46;

/// How high the rise is at a place on it.
fn ground(x: f32, z: f32) -> f32 {
    let out = x.hypot(z);
    if out < 1.7 {
        TOP - 0.03 * out / 1.7
    } else {
        TOP - 0.03 - 0.30 * (out - 1.7) / 0.75
    }
}

/// A heap of stones over a grave, its head to +Z, about the origin.
fn heap(salt: usize) -> Vec<Generator> {
    let mut parts = vec![stone([0.66, 0.30, 1.44], [0.0, 0.02, 0.0], 0.0, Coat::Dust)];
    let coats = [Coat::PaleRock, Coat::RockFlat, Coat::Bone, Coat::PaleRock];
    for i in 0..11 {
        let k = i + salt * 13;
        let side = [-1.0, 1.0, 0.0][i % 3];
        let along = -0.60 + 1.20 * (i as f32 + 0.5) / 11.0;
        let size = 0.17 + 0.05 * jitter(k, 1);
        let up = if side == 0.0 { 0.17 } else { 0.07 };
        parts.push(tipped(
            stone(
                [size * 1.25, size * 0.95, size * 1.15],
                [side * 0.24 + 0.05 * jitter(k, 2), up, along],
                0.0,
                coats[k % 4],
            ),
            quat_mul(quat_y(jitter(k, 3)), quat_z(0.4 * jitter(k, 4))),
        ));
    }
    parts
}

/// A cross of two boards, `tall`, that leans; a name burnt in long ago.
fn cross(foot: [f32; 3], tall: f32, lean: f32, turn: f32) -> Vec<Generator> {
    let parts = vec![
        firm(slab(
            [0.13, tall, 0.06],
            [0.0, tall / 2.0 - 0.08, 0.0],
            Coat::Silver,
        )),
        slab(
            [tall * 0.62, 0.12, 0.05],
            [0.0, tall * 0.62, -0.035],
            Coat::Raw,
        ),
        slab(
            [tall * 0.40, 0.022, 0.01],
            [0.0, tall * 0.635, -0.062],
            Coat::Dark,
        ),
        slab(
            [tall * 0.26, 0.018, 0.01],
            [0.0, tall * 0.595, -0.062],
            Coat::Dark,
        ),
        slab([0.15, 0.04, 0.075], [0.0, tall * 0.62, -0.035], Coat::Rope),
    ];
    carried(parts, foot, quat_mul(quat_y(turn), quat_z(lean)), 1.0)
}

/// A hat hung on a cross' top, drawn round where it hangs.
fn hat(at: [f32; 3], turn: f32) -> Vec<Generator> {
    let felt = Coat::Saddle;
    let mut parts = vec![
        rod([0.0, 0.02, 0.0], [0.0, 0.17, 0.0], [0.105, 0.080], felt),
        rod(
            [0.0, 0.028, 0.0],
            [0.0, 0.060, 0.0],
            [0.110, 0.107],
            Coat::Dark,
        ),
        boss([0.060, 0.026, 0.088], [6, 12], [0.0, 0.175, 0.0], felt),
        boss([0.205, 0.018, 0.235], [6, 20], [0.0, 0.012, 0.0], felt),
    ];
    for e in [-1.0, 1.0] {
        parts.push(tipped(
            boss([0.075, 0.014, 0.20], [6, 12], [e * 0.165, 0.040, 0.0], felt),
            quat_z(e * 0.5),
        ));
    }
    carried(parts, at, quat_mul(quat_y(turn), quat_z(0.10)), 1.0)
}

/// A pair of boots left standing, toes to the front.
fn boots(at: [f32; 3], turn: f32) -> Vec<Generator> {
    let mut parts = Vec::new();
    for (x, lean) in [(-0.085, 0.03), (0.095, -0.12)] {
        let mut one = rods(
            &[
                [0.0, 0.03, 0.03, 0.052],
                [0.0, 0.13, 0.03, 0.054],
                [0.0, 0.36, 0.045, 0.074],
            ],
            Coat::Leather,
        );
        one.push(rod(
            [0.0, 0.055, 0.03],
            [0.0, 0.040, -0.15],
            [0.050, 0.030],
            Coat::Leather,
        ));
        one.push(slab([0.085, 0.022, 0.25], [0.0, 0.012, -0.06], Coat::Dark));
        one.push(rod(
            [0.0, 0.355, 0.045],
            [0.0, 0.368, 0.045],
            [0.066; 2],
            Coat::Dark,
        ));
        one.push(rod(
            [0.0, 0.31, 0.042],
            [0.0, 0.33, 0.043],
            [0.074; 2],
            Coat::Mustard,
        ));
        parts.extend(carried(one, [x, 0.0, 0.0], quat_z(lean), 1.0));
    }
    carried(parts, at, quat_y(turn), 1.0)
}

/// A tree that died of thirst, silver, reaching over the graves.
fn tree(foot: [f32; 3]) -> Vec<Generator> {
    let on = |x: f32, y: f32, z: f32, thick: f32| {
        let [a, b, c] = plus(foot, [x, y, z]);
        [a, b, c, thick]
    };
    let coat = Coat::Bark;
    let mut parts = vec![
        firm(limb(
            &[
                on(0.0, -0.12, 0.0, 0.27),
                on(0.02, 0.22, 0.02, 0.17),
                on(0.14, 0.85, 0.05, 0.145),
                on(0.08, 1.55, 0.0, 0.125),
                on(-0.12, 2.20, -0.08, 0.095),
            ],
            [10, 4],
            coat,
        )),
        limb(
            &[
                on(-0.10, 2.12, -0.08, 0.095),
                on(-0.52, 2.62, -0.22, 0.062),
                on(-1.00, 2.72, -0.30, 0.046),
                on(-1.34, 3.02, -0.42, 0.018),
            ],
            [8, 4],
            coat,
        ),
        limb(
            &[
                on(-0.12, 2.12, -0.08, 0.085),
                on(0.12, 2.75, 0.02, 0.060),
                on(0.02, 3.32, 0.14, 0.036),
                on(0.22, 3.72, 0.16, 0.012),
            ],
            [8, 4],
            coat,
        ),
        limb(
            &[
                on(0.10, 1.40, 0.02, 0.080),
                on(0.52, 1.86, 0.12, 0.054),
                on(0.80, 1.90, 0.10, 0.044),
                on(1.02, 2.30, 0.20, 0.014),
            ],
            [8, 4],
            coat,
        ),
    ];
    let twig = |a: [f32; 3], b: [f32; 3]| rod(plus(foot, a), plus(foot, b), [0.026, 0.010], coat);
    parts.extend([
        twig([-0.72, 2.66, -0.25], [-0.80, 3.16, -0.18]),
        twig([-0.80, 3.0, -0.2], [-1.02, 3.30, -0.10]),
        twig([-1.0, 2.72, -0.30], [-1.45, 2.62, -0.52]),
        twig([0.08, 2.95, 0.06], [0.52, 3.24, -0.06]),
        twig([0.05, 3.10, 0.10], [-0.32, 3.52, 0.20]),
        twig([0.64, 1.88, 0.11], [0.74, 2.32, -0.06]),
        twig([0.90, 2.05, 0.14], [1.32, 2.16, 0.06]),
        twig([0.06, 3.3, 0.14], [-0.10, 3.70, 0.06]),
    ]);
    parts.push(boss(
        [0.075, 0.095, 0.03],
        [6, 10],
        plus(foot, [0.10, 1.12, -0.125]),
        Coat::Dark,
    ));
    for i in 0..5 {
        let turn = 1.2 * i as f32 + 0.4;
        let out = 0.42 + 0.1 * jitter(i, 6);
        parts.push(rod(
            plus(foot, [0.10 * turn.cos(), 0.12, 0.10 * turn.sin()]),
            plus(foot, [out * turn.cos(), -0.08, out * turn.sin()]),
            [0.095, 0.03],
            coat,
        ));
    }
    parts
}

fn build_tree() -> Generator {
    let mut root = firm(cut_round(
        &[
            (0.0, 0.0),
            (2.58, 0.0),
            (2.56, 0.07),
            (2.42, 0.15),
            (1.75, TOP - 0.03),
            (0.0, TOP),
        ],
        26,
        [0.0; 3],
        Coat::Dust,
    ));
    let mut parts = Vec::new();
    // The living rock breaks out behind and at the side.
    for (size, foot, turn) in [
        ([1.9, 0.92, 1.0], [0.92, 0.05, 1.50], 0.3),
        ([0.95, 0.60, 0.8], [-2.02, 0.02, 0.35], 1.2),
        ([0.80, 0.42, 0.62], [1.95, 0.02, -0.72], 0.7),
    ] {
        let mut rock = sandstone(size, foot, turn, true);
        rock[0] = firm(rock[0].clone());
        parts.extend(rock);
    }
    // Four graves: where the heap lies, its turn, its cross and how it leans.
    let graves = [
        (-0.98, -0.30, 0.10, 1.10, 0.13),
        (0.12, -0.62, -0.06, 0.92, -0.17),
        (1.15, -0.42, -0.16, 1.24, 0.07),
        (-0.30, 1.28, 1.45, 0.84, -0.10),
    ];
    for (i, (x, z, turn, tall, lean)) in graves.into_iter().enumerate() {
        let at = [x, ground(x, z), z];
        parts.extend(carried(heap(i), at, quat_y(turn), 1.0));
        let head = plus(at, turned(quat_y(turn), [0.0, 0.0, 0.86]));
        parts.extend(cross(head, tall, lean, turn));
        match i {
            // The hat of the first, on the end of its cross.
            2 => {
                let top = turned(
                    quat_mul(quat_y(turn), quat_z(lean)),
                    [0.0, tall - 0.09, 0.0],
                );
                parts.extend(hat(plus(head, top), 0.5));
            }
            1 => {
                let foot = plus(at, turned(quat_y(turn), [0.0, 0.0, -0.92]));
                parts.extend(boots(
                    [foot[0], ground(foot[0], foot[2]) - 0.01, foot[2]],
                    0.35,
                ));
            }
            // A spade stands in the third's stones.
            0 => {
                let foot = plus(at, [0.20, 0.10, -0.30]);
                parts.push(rod(
                    foot,
                    plus(foot, [0.10, 0.92, 0.10]),
                    [0.018; 2],
                    Coat::Raw,
                ));
                parts.push(tipped(
                    slab(
                        [0.20, 0.27, 0.02],
                        plus(foot, [0.0, 0.05, 0.0]),
                        Coat::Steel,
                    ),
                    quat_mul(quat_x(0.10), quat_z(-0.10)),
                ));
                let top = plus(foot, [0.10, 0.92, 0.10]);
                parts.push(rod(
                    plus(top, [-0.07, 0.0, 0.0]),
                    plus(top, [0.07, 0.0, 0.0]),
                    [0.02; 2],
                    Coat::Raw,
                ));
            }
            _ => {}
        }
    }
    let trunk = [-1.42, ground(-1.42, 1.0) - 0.02, 1.02];
    parts.extend(tree(trunk));
    parts.extend(vulture(plus(trunk, [-0.86, 2.745, -0.28]), 0.35));
    let pear = prickly_pear(0.72, Coat::Pink);
    parts.extend(carried(pear, [1.72, 0.12, 0.42], quat_y(0.5), 1.0));
    parts.extend(carried(
        barrel_cactus(0.17),
        [-0.42, ground(-0.42, -1.75), -1.72],
        id_quat(),
        1.0,
    ));
    for (x, z, salt) in [
        (-1.75, -0.95, 1),
        (0.62, -1.62, 4),
        (0.55, 0.55, 6),
        (-1.0, 0.85, 7),
        (2.1, 0.1, 9),
    ] {
        parts.extend(carried(
            tuft(0.30, salt),
            [x, ground(x, z) - 0.02, z],
            id_quat(),
            1.0,
        ));
    }
    let mut whole = bind(parts);
    // The lantern hangs from the short arm of the middle cross.
    let hung = plus([0.12, ground(0.12, 0.24), 0.24], [-0.22, 0.50, -0.06]);
    whole.extend(lantern(hung, 0.02, Some(0.5)));
    attach(&mut root, footing_disc(2.3, 4.0));
    nest(root, whole)
}
