//! Bicycles at their hoops (#2162) - three steel hoops let into the
//! pavement and four machines locked to them: a black one and a red one
//! that share a hoop head to tail, a blue one, and a yellow one whose front
//! wheel has gone without it. Every bicycle is [`super::bike::Bike`]; what
//! tells them apart is their paint, their frame and how they lean.
//!
//! The yellow one has stood there since the spring. Somebody has stood
//! its fork in a pot of earth where the wheel was, and that is in flower.

use std::f32::consts::FRAC_PI_2;

use bevy::math::Vec3;

use crate::items::util::{
    assemble, carried, cut_round, firm, quat_mul, quat_x, quat_y, slab, turned,
};
use crate::making::bind_tight;
use crate::making::wrought::Wrought;
use crate::pds::Generator;
use crate::{CatalogueEntry, Footprint, StructureRole};

use super::super::coats::Coat;
use super::bike::{Bike, HUB};

const BLACK: Coat = Coat::Dark;
const RED: Coat = Coat::Paint([0.470, 0.050, 0.035]);
const BLUE: Coat = Coat::Paint([0.050, 0.170, 0.330]);
const YELLOW: Coat = Coat::Paint([0.780, 0.450, 0.050]);

/// The hoops: how far apart, how high and half how long.
const APART: f32 = 1.100;
const HIGH: f32 = 0.820;
const LONG: f32 = 0.400;

pub struct Bicycles;

impl CatalogueEntry for Bicycles {
    fn slug(&self) -> &'static str {
        "square_bicycles"
    }
    fn name(&self) -> &'static str {
        "Bicycles at the Hoops"
    }
    fn description(&self) -> &'static str {
        "Four bicycles locked to three hoops, and flowers where a wheel is missing."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Yard
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 1.95,
            min_spawn_dist: 0.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// A hoop of steel tube across the row, `x` along it, and the rail low
/// between its posts, which is what stops a walker.
fn rack(into: &mut Wrought<Coat>, x: f32) -> Generator {
    let bend = 0.110;
    let path = [
        [-LONG, -0.300],
        [-LONG, HIGH - bend],
        [-LONG + 0.032, HIGH - 0.032],
        [-LONG + bend, HIGH],
        [LONG - bend, HIGH],
        [LONG - 0.032, HIGH - 0.032],
        [LONG, HIGH - bend],
        [LONG, -0.300],
    ];
    let path = path.map(|[z, y]| Vec3::new(x, y, z));
    into.line(Coat::Tin, &path, 0.024);
    firm(slab([0.026, 0.060, 2.0 * LONG], [x, 0.330, 0.0], Coat::Tin))
}

/// The lock: a loop of cable through the frame and round the hoop.
fn lock(into: &mut Wrought<Coat>, [x, y, z]: [f32; 3], wide: f32) {
    let ring: [[f32; 2]; 6] = [
        [-1.0, 0.1],
        [-0.5, 0.9],
        [0.5, 0.9],
        [1.0, 0.1],
        [0.5, -0.8],
        [-0.5, -0.8],
    ];
    for i in 0..6 {
        let at = |i: usize| {
            let [u, v] = ring[i % 6];
            [x + u * wide, y + v * 0.085, z + 0.012 * v]
        };
        into.bar(Coat::Dark, at(i), at(i + 1), 0.018);
    }
    into.block(Coat::Dark, [0.050, 0.036, 0.036], [x, y - 0.080, z]);
}

/// The pot the empty fork stands in, and what flowers round it.
fn pot(at: [f32; 3]) -> Vec<Generator> {
    let mut flowers = Wrought::new();
    for i in 0..6 {
        let turn = 2.4 * i as f32;
        let lean = 0.10 + 0.07 * i as f32;
        let mut stem = Wrought::new();
        let high = 0.235 - 0.016 * i as f32;
        stem.bar(GREEN, [0.0, 0.0, 0.0], [lean * 0.6, high, 0.0], 0.007);
        let mut head = Wrought::new();
        let mut petal = Wrought::new();
        petal.petal(
            RED,
            &[
                [0.006, 0.0, 0.006],
                [0.030, 0.008, 0.016],
                [0.046, 0.004, 0.004],
            ],
        );
        head.round(&petal, 5, 0.0);
        head.block(YELLOW, [0.016, 0.014, 0.016], [0.0, 0.006, 0.0]);
        stem.set(&head, [lean * 0.6, high, 0.0], quat_y(0.4));
        let mut leaf = Wrought::new();
        leaf.petal(
            GREEN,
            &[
                [0.004, 0.0, 0.006],
                [0.060, 0.055, 0.022],
                [0.120, 0.050, 0.002],
            ],
        );
        stem.set(&leaf, [0.0; 3], quat_y(0.9));
        flowers.set(&stem, [0.0; 3], quat_y(turn));
    }
    vec![
        cut_round(
            &[
                (0.0, 0.0),
                (0.135, 0.0),
                (0.182, 0.280),
                (0.212, 0.285),
                (0.212, 0.360),
                (0.178, 0.360),
                (0.174, 0.325),
                (0.0, 0.330),
            ],
            14,
            at,
            Coat::Terracotta,
        ),
        flowers
            .scaled(1.45)
            .part([at[0], 0.325, at[2]], quat_y(0.0)),
    ]
}

const GREEN: Coat = Coat::Paint([0.085, 0.190, 0.050]);

fn build_tree() -> Generator {
    let mut drawn = Wrought::new();
    let mut parts: Vec<Generator> = [-APART, 0.0, APART].map(|x| rack(&mut drawn, x)).to_vec();
    // Paint, whether one steps through, hoop, side of it, and nose to the
    // front or to the back. Each leans on its hoop.
    let row = [
        (BLACK, false, -APART, -1.0_f32, true),
        (RED, true, -APART, 1.0, false),
        (BLUE, false, 0.0, 1.0, true),
        (YELLOW, true, APART, -1.0, true),
    ];
    for (i, (paint, step, hoop, side, front)) in row.into_iter().enumerate() {
        let bike = Bike {
            paint,
            step,
            front: i != 3,
            fine: false,
        };
        // Forward is +X as it is drawn; turned, it looks along the hoop.
        let ahead = if front { FRAC_PI_2 } else { -FRAC_PI_2 };
        // Its own +Z is to the right of its way.
        let right = if front { -1.0 } else { 1.0 };
        let lean = quat_x(-side * right * 0.060);
        let turn = quat_mul(quat_y(ahead + [0.05, 0.03, -0.06, 0.03][i]), lean);
        let at = [hoop + side * 0.125, 0.0, [0.05, -0.02, -0.06, -0.16][i]];
        drawn.set(&bike.drawn(), at, turn);
        parts.extend(carried(bike.round(), at, turn, 1.0));
        // Round the hoop's bar and the top of the saddle's tube.
        let behind = if front { 0.235 } else { -0.235 };
        lock(
            &mut drawn,
            [hoop + side * 0.060, 0.765, at[2] + behind],
            0.085,
        );
        if i == 3 {
            // The fork stands in the pot's earth, and the pot on the ground.
            let fork = turned(turn, [HUB[0], 0.0, 0.0]);
            parts.extend(pot([at[0] + fork[0], 0.0, at[2] + fork[2]]));
        }
    }
    parts.push(drawn.here());
    assemble(bind_tight(parts))
}
