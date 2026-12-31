//! Bench - oak slats laid along one long curve, from the rolled lip of the
//! seat up to the rolled head of the back, on two frames of forged iron
//! (#972). An escalation-Calm scatter prop: a place to sit down says a
//! settlement expects no harm.
//!
//! The curve is written once, as a [`SWEEP`] of points: each slat lies
//! between two of them, and the iron runs a finger under them all, so no
//! slat can stand off what carries it. The seat faces the -Z render front.
//!
//! One slat is newer than the others. Under the seat, where it is warm and
//! dry, a cat is asleep.

use crate::items::util::{assemble, bind_walls, firm, limb, plus, quat_x, slab, tipped, worn};
use crate::pds::Generator;
use crate::seeded::{EscalationBand, EscalationTier, ThemeArchetype};
use crate::{CatalogueEntry, Footprint, Lining, StructureRole};

use super::coats::{Coat, Wood};
use super::craft::curl;
use super::life;

/// How long a slat is, and where the two frames stand.
const LONG: f32 = 1.42;
const FRAME_X: f32 = 0.60;
/// The slats' own thickness, and the gap between two of them.
const THICK: f32 = 0.026;
const GAP: f32 = 0.011;
/// The iron's.
const IRON: f32 = 0.017;

/// Where the slats' edges lie from the lip to the head: how far back, and
/// how high.
const SWEEP: [[f32; 2]; 14] = [
    [-0.292, 0.398],
    [-0.226, 0.449],
    [-0.146, 0.450],
    [-0.064, 0.441],
    [0.018, 0.434],
    [0.100, 0.437],
    [0.174, 0.463],
    [0.226, 0.522],
    [0.260, 0.598],
    [0.287, 0.678],
    [0.312, 0.760],
    [0.340, 0.842],
    [0.382, 0.915],
    [0.446, 0.958],
];
/// Which slat is the new one.
const MENDED: usize = 9;

pub struct Bench;

impl CatalogueEntry for Bench {
    fn slug(&self) -> &'static str {
        "bench"
    }
    fn name(&self) -> &'static str {
        "Bench"
    }
    fn description(&self) -> &'static str {
        "Oak slats in one long curve on forged iron, and a cat asleep under the seat."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Prop
    }
    fn lines_paths(&self) -> Option<Lining> {
        Some(Lining::Post {
            stride: 32.0,
            face: 0.0,
        })
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        super::all_themes()
    }
    fn escalation_band(&self) -> EscalationBand {
        EscalationBand::only(EscalationTier::Calm)
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 1.1,
            min_spawn_dist: 20.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The slat between two points of the [`SWEEP`].
fn slat(i: usize) -> Generator {
    let [[z0, y0], [z1, y1]] = [SWEEP[i], SWEEP[i + 1]];
    let (dz, dy) = (z1 - z0, y1 - y0);
    let wide = dz.hypot(dy) - GAP;
    let wood = if i == MENDED { Wood::New } else { Wood::Oak };
    let board = slab(
        [LONG, THICK, wide],
        [0.0, (y0 + y1) / 2.0, (z0 + z1) / 2.0],
        Coat::Boards(wood, 0.09),
    );
    firm(tipped(board, quat_x(-dy.atan2(dz))))
}

/// The point a finger under point `i` of the [`SWEEP`].
fn under(i: usize) -> [f32; 2] {
    let [a, b] = [
        SWEEP[i.saturating_sub(1)],
        SWEEP[(i + 1).min(SWEEP.len() - 1)],
    ];
    let (dz, dy) = (b[0] - a[0], b[1] - a[1]);
    let off = (THICK / 2.0 + IRON * 0.8) / dz.hypot(dy);
    [SWEEP[i][0] + dy * off, SWEEP[i][1] - dz * off]
}

/// One forged frame: the rib under the slats, two legs, the arm with its
/// curl, and the scroll that fills the corner under it.
fn frame(x: f32) -> Vec<Generator> {
    let bar = |path: &[[f32; 2]], thick: f32| {
        let stations: Vec<[f32; 4]> = path.iter().map(|[z, y]| [x, *y, *z, thick]).collect();
        limb(&stations, [5, 2], Coat::Iron)
    };
    let rib: Vec<[f32; 2]> = (0..SWEEP.len()).map(under).collect();
    let mut arm = vec![
        [0.317, 0.700],
        [0.215, 0.712],
        [0.080, 0.690],
        [-0.070, 0.676],
    ];
    arm.extend(curl([-0.215, 0.625], [0.060, 0.024], [1.45, 6.4], 9));
    let mut filling = vec![[-0.050, 0.425], [0.020, 0.470]];
    filling.extend(curl([0.050, 0.570], [0.095, 0.026], [-0.9, 4.6], 9));
    vec![
        bar(&rib, IRON),
        bar(
            &[
                [-0.215, 0.425],
                [-0.262, 0.340],
                [-0.236, 0.220],
                [-0.222, 0.120],
                [-0.252, 0.045],
                [-0.300, 0.030],
            ],
            IRON * 1.1,
        ),
        bar(
            &[
                [0.165, 0.440],
                [0.232, 0.345],
                [0.205, 0.220],
                [0.212, 0.120],
                [0.262, 0.045],
                [0.320, 0.030],
            ],
            IRON * 1.1,
        ),
        bar(&arm, IRON * 0.9),
        bar(
            &[[-0.262, 0.600], [-0.248, 0.520], [-0.250, 0.425]],
            IRON * 0.8,
        ),
        bar(&filling, 0.011),
    ]
}

fn build_tree() -> Generator {
    // Two stones let into the ground, one under each frame.
    let mut parts: Vec<Generator> = [-FRAME_X, FRAME_X]
        .map(|x| {
            firm(worn(
                [0.13, 0.32, 0.78],
                0.02,
                [x, -0.14, 0.01],
                Coat::PlainStone,
            ))
        })
        .into();
    let mut iron: Vec<Generator> = [-FRAME_X, FRAME_X].into_iter().flat_map(frame).collect();
    // The rod that ties the frames, under the seat.
    iron.push(limb(
        &[
            [-FRAME_X, 0.235, 0.215, 0.012],
            [0.0, 0.330, 0.150, 0.012],
            [FRAME_X, 0.235, 0.215, 0.012],
        ],
        [5, 4],
        Coat::Iron,
    ));
    parts.extend(bind_walls((0..SWEEP.len() - 1).map(slat).collect()));
    parts.extend(iron);
    parts.push(crate::items::util::seat([0.0, 0.455, -0.04], 2));
    parts.extend(life::sleeping_cat(
        plus([0.0; 3], [0.24, 0.0, -0.02]),
        0.35,
        0.40,
    ));
    assemble(parts)
}
