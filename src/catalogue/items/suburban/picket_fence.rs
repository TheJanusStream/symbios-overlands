//! A run of white pickets whose tops swing from post to post, a balled cap on
//! each post, a climbing rose let loose along it and a bluebird who has the
//! place for the morning. It lines paths, copy after copy, so it is light:
//! the pickets are one sheet of rules.

use crate::catalogue::items::util::{bind, boss, firm, id_quat, jitter, limb, nest, slab};
use crate::catalogue::{CatalogueEntry, Footprint, Lining, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::coats::Coat;
use super::garden::cutout;
use super::house::GABLE;

/// Post middle to post middle.
const SPAN: f32 = 4.0;
const POST_W: f32 = 0.14;
const PICKETS: usize = 17;
/// A picket: its width, its thickness, and how high it starts.
const BOARD: [f32; 2] = [0.105, 0.03];
const LIFT: f32 = 0.09;
/// How long its point is.
const POINT: f32 = 0.075;

pub struct PicketFence;

impl CatalogueEntry for PicketFence {
    fn slug(&self) -> &'static str {
        "picket_fence"
    }
    fn name(&self) -> &'static str {
        "Picket Fence"
    }
    fn description(&self) -> &'static str {
        "White pickets that swing from post to post, climbing roses along them and a bluebird on the end."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Prop
    }
    fn lines_paths(&self) -> Option<Lining> {
        // Post to post, the caps' overhang included.
        Some(Lining::Run {
            length: SPAN + POST_W + 0.04,
        })
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Suburban]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::SUB_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 1.5,
            min_spawn_dist: 20.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// How high the picket at share `t` of the run stands: it hangs between the
/// posts as a rope does.
fn top_at(t: f32) -> f32 {
    let from_middle = 2.0 * t - 1.0;
    0.86 + 0.24 * from_middle * from_middle
}

fn build_tree() -> Generator {
    let rail = |y: f32| firm(slab([SPAN, 0.085, 0.045], [0.0, y, 0.02], Coat::White));
    let mut parts = vec![rail(0.70)];
    for i in 0..PICKETS {
        let t = (i as f32 + 0.5) / PICKETS as f32;
        let x = (t - 0.5) * (SPAN - POST_W);
        // Steps of 2 cm, so that a height and its mirror share one rule.
        let top = (top_at(t) * 50.0).round() / 50.0;
        let high = top - LIFT;
        let board = high - POINT;
        parts.push(slab(
            [BOARD[0], board, BOARD[1]],
            [x, LIFT + board / 2.0, -0.012],
            Coat::White,
        ));
        parts.push(cutout(
            &GABLE,
            [BOARD[0], POINT + 0.01],
            [x, top - (POINT + 0.01) / 2.0, -0.012],
            id_quat(),
            Coat::White,
        ));
    }
    for s in [-1.0, 1.0] {
        let x = s * SPAN / 2.0;
        parts.push(firm(slab(
            [POST_W, 1.12, POST_W],
            [x, 0.56, 0.0],
            Coat::White,
        )));
        parts.push(slab(
            [POST_W + 0.05, 0.05, POST_W + 0.05],
            [x, 1.13, 0.0],
            Coat::White,
        ));
        parts.push(boss([0.075; 3], [8, 12], [x, 1.215, 0.0], Coat::White));
    }
    parts.extend(rose());
    parts.extend(bird([SPAN / 2.0, 1.285, 0.0]));
    nest(rail(0.30), bind(parts))
}

/// The rose: two canes wound through the pickets, their leaves and blooms.
fn rose() -> Vec<Generator> {
    let mut parts = vec![
        limb(
            &[
                [-1.86, 0.0, 0.10, 0.018],
                [-1.72, 0.35, -0.07, 0.016],
                [-1.40, 0.62, -0.06, 0.014],
                [-1.02, 0.80, 0.07, 0.013],
                [-0.62, 0.70, -0.06, 0.012],
                [-0.22, 0.80, 0.03, 0.010],
            ],
            [6, 3],
            Coat::Wood,
        ),
        limb(
            &[
                [1.30, 0.0, 0.10, 0.016],
                [1.22, 0.40, -0.06, 0.014],
                [0.92, 0.66, -0.07, 0.012],
                [0.58, 0.84, 0.04, 0.010],
            ],
            [6, 3],
            Coat::Wood,
        ),
    ];
    let along = [
        [-1.74, 0.30],
        [-1.55, 0.54],
        [-1.24, 0.72],
        [-0.92, 0.80],
        [-0.58, 0.72],
        [-0.24, 0.80],
        [1.24, 0.34],
        [1.06, 0.56],
        [0.74, 0.76],
    ];
    for (i, [x, y]) in along.into_iter().enumerate() {
        let big = 0.095 + 0.02 * jitter(i, 5);
        let side = [-1.0, 1.0][i % 2];
        let near = -0.075;
        parts.push(boss(
            [big * 1.25, big, 0.07],
            [5, 9],
            [x, y, near],
            Coat::Box,
        ));
        parts.push(boss(
            [big * 0.85, big * 0.75, 0.06],
            [5, 8],
            [x + side * big * 1.2, y - 0.4 * big, near + 0.01],
            Coat::Box,
        ));
        // Three blooms on the leaves, no two clusters alike.
        let coat = [Coat::Flamingo, Coat::Coral][usize::from(i > 5)];
        for k in 0..3 {
            let turn = 2.1 * k as f32 + 1.3 * i as f32;
            let [out, up] = [0.62 * turn.cos(), 0.62 * turn.sin()];
            let r = 0.036 + 0.008 * jitter(i, k + 6);
            parts.push(boss(
                [r, r * 0.95, r * 0.8],
                [5, 8],
                [x + out * big * 1.25, y + up * big, near - 0.062],
                coat,
            ));
        }
    }
    parts
}

/// A bluebird on `foot`, looking down the street.
fn bird(foot: [f32; 3]) -> Vec<Generator> {
    let [x, y, z] = foot;
    vec![
        limb(
            &[
                [x + 0.13, y + 0.035, z, 0.012],
                [x + 0.05, y + 0.055, z, 0.030],
                [x - 0.015, y + 0.055, z, 0.047],
                [x - 0.045, y + 0.11, z, 0.036],
                [x - 0.060, y + 0.128, z, 0.022],
            ],
            [8, 2],
            Coat::Powder,
        ),
        boss(
            [0.036, 0.034, 0.034],
            [6, 8],
            [x - 0.032, y + 0.045, z],
            Coat::Coral,
        ),
        limb(
            &[
                [x - 0.07, y + 0.127, z, 0.012],
                [x - 0.105, y + 0.12, z, 0.010],
            ],
            [5, 2],
            Coat::Lemon,
        ),
    ]
}
