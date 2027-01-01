//! Playing stones (#2162) - blocks of granite as high as a step, a seat and
//! a table, and a ball of it, set down on a round of paving for whoever is
//! small enough: to sit on, to climb over, to jump from.
//!
//! Ten thousand trouser seats have polished the ball. At the stones' feet
//! somebody has drawn the sun and a fish, and has left the chalk.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use crate::items::util::{
    assemble, boss, cut_round, firm, quat_mul, quat_x, quat_y, quat_z, seat, tipped, worn,
};
use crate::making::tight::tight;
use crate::making::wrought::{P, Wrought, arc};
use crate::pds::Generator;
use crate::{CatalogueEntry, Footprint, StructureRole};

use super::super::coats::Coat;
use super::coats::Finish;

/// The round of paving: its top and its radius.
const TOP: f32 = 0.050;
const REACH: f32 = 1.250;
/// The ball.
const BALL: [f32; 3] = [-0.620, TOP + 0.375, 0.250];
const BALL_R: f32 = 0.420;

const WHITE: Finish = Finish::Of(Coat::Paint([0.820, 0.810, 0.770]));
const YELLOW: Finish = Finish::Of(Coat::Paint([0.860, 0.620, 0.130]));
const BLUE: Finish = Finish::Of(Coat::Paint([0.210, 0.440, 0.640]));

pub struct PlayingStones;

impl CatalogueEntry for PlayingStones {
    fn slug(&self) -> &'static str {
        "square_playing_stones"
    }
    fn name(&self) -> &'static str {
        "Playing Stones"
    }
    fn description(&self) -> &'static str {
        "Granite to climb over, a ball worn to a shine, and a sun in chalk."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Yard
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 1.35,
            min_spawn_dist: 0.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// A block of `size` whose foot is out of sight in the paving.
fn stone(size: [f32; 3], [x, z]: P, turn: f32, coat: Finish) -> Generator {
    let [wide, high, deep] = size;
    let sunk = 0.040;
    firm(tipped(
        worn(
            [wide, high + sunk, deep],
            0.030,
            [x, TOP + (high - sunk) / 2.0, z],
            coat,
        ),
        quat_y(turn),
    ))
}

/// A chalk line along `path`, drawn upright and laid down later.
fn line(into: &mut Wrought<Finish>, coat: Finish, path: &[P]) {
    into.strap(coat, path, [0.020; 2], 0.012, 0.0);
}

/// The sun: a face with a smile, and twelve rays.
fn sun() -> Wrought<Finish> {
    let mut sun = Wrought::new();
    sun.annulus(YELLOW, [0.185, 0.024, 0.012], 16, 0.0);
    let mut ray = Wrought::new();
    line(&mut ray, YELLOW, &[[0.0, 0.235], [0.0, 0.330]]);
    sun.dialled(&ray, 12);
    for side in [-1.0_f32, 1.0] {
        line(
            &mut sun,
            YELLOW,
            &[[side * 0.062, 0.030], [side * 0.060, 0.072]],
        );
    }
    line(
        &mut sun,
        YELLOW,
        &arc([0.0, 0.010], 0.100, [PI * 1.15, PI * 1.85], 5),
    );
    sun
}

/// The fish, and what it says.
fn fish() -> Wrought<Finish> {
    let mut fish = Wrought::new();
    let back = [
        [-0.300, 0.0],
        [-0.210, 0.090],
        [-0.060, 0.120],
        [0.100, 0.070],
        [0.270, -0.090],
    ];
    line(&mut fish, WHITE, &back);
    line(&mut fish, WHITE, &back.map(|[x, y]| [x, -y]));
    line(&mut fish, WHITE, &[[0.268, -0.096], [0.262, 0.096]]);
    for x in [-0.110_f32, -0.030, 0.050] {
        line(
            &mut fish,
            BLUE,
            &arc([x - 0.060, 0.0], 0.072, [-0.75, 0.75], 4),
        );
    }
    fish.block(BLUE, [0.030, 0.030, 0.013], [-0.215, 0.022, 0.0]);
    for (x, y, r) in [(-0.370, 0.090, 0.026_f32), (-0.400, 0.175, 0.036)] {
        let ring = (0..6).map(|i| {
            let (s, c) = (TAU * i as f32 / 6.0).sin_cos();
            [x + r * c, y + r * s]
        });
        let ring: Vec<P> = ring.collect();
        fish.ring(WHITE, &ring, 0.014, 0.012, 0.0);
    }
    fish
}

/// All that is chalk.
fn chalk() -> Wrought<Finish> {
    let mut all = Wrought::new();
    // Up in the picture is away from who stands in front of it.
    let flat = |turn: f32| quat_mul(quat_y(turn), quat_x(FRAC_PI_2));
    let y = TOP + 0.001;
    all.set(&sun(), [-0.420, y, -0.700], flat(0.25));
    all.set(&fish(), [0.480, y, -0.680], flat(-0.35));
    // The sticks it was drawn with.
    for (x, z, turn, coat) in [
        (0.040, -0.890, 0.5_f32, YELLOW),
        (0.085, -0.935, -0.7, WHITE),
    ] {
        all.drum(
            coat,
            [0.012, 0.070],
            [x, TOP + 0.011, z],
            quat_mul(quat_y(turn), quat_z(FRAC_PI_2)),
            0.1,
        );
    }
    all
}

fn build_tree() -> Generator {
    let round = firm(cut_round(
        &[
            (0.0, -0.800),
            (REACH, -0.800),
            (REACH, TOP - 0.015),
            (REACH - 0.015, TOP),
            (0.0, TOP),
        ],
        24,
        [0.0; 3],
        Finish::DarkGranite,
    ));
    let seats = |[x, y, z]: [f32; 3], turn: f32| tipped(seat([x, TOP + y, z], 1), quat_y(turn));
    assemble(vec![
        round,
        firm(boss([BALL_R; 3], [12, 22], BALL, Finish::Polished)),
        // A step, a seat, a lookout, and one for who looks the other way.
        stone(
            [0.540, 0.230, 0.460],
            [0.130, -0.060],
            0.28,
            Finish::Granite,
        ),
        stone(
            [0.600, 0.440, 0.560],
            [0.790, 0.120],
            -0.22,
            Finish::RedGranite,
        ),
        stone([0.580, 0.820, 0.520], [0.240, 0.620], 0.12, Finish::Granite),
        stone(
            [0.400, 0.400, 0.400],
            [-0.400, 0.930],
            -0.45,
            Finish::RedGranite,
        ),
        seats([0.790, 0.440, 0.120], -0.22),
        seats([0.240, 0.820, 0.620], 0.12),
        seats([-0.400, 0.400, 0.930], PI - 0.45),
        tight(chalk().here()),
    ])
}
