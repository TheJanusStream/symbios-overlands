//! The walk-up (#972): the poor end of the great city, and the house that
//! takes in the most people. Five storeys of tired terracotta over two
//! shops, a fire escape down the middle of the front, a bronze cornice that
//! lost a piece, and geraniums on three sills.
//!
//! Its life is on the roof: washing between two posts, a pigeon loft whose
//! birds take their turn over the street, a cedar tank, a stair house and a
//! chimney. The back has a wooden gallery to every floor.
//!
//! The house is one grammar (`tenement.cga`) over the street's shared rules;
//! what moves and what is lit is built here.

use std::f32::consts::PI;

use crate::catalogue::items::fx::light::Lamp;
use crate::catalogue::items::util::{
    attach, blade, boss, carried, cut_round, drum, firm, footing, jitter, limb, plus, quat_x,
    quat_y, quat_z, round, slab, steady, strut, tipped, turning, turns, windblown,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::coats::Coat;
use super::masonry::raised;
use super::ornament::{half_disc, pigeon, wall_globe};
use super::street_metropolis::metropolis_rules;
use super::{CITY_POOR, fx};

/// The house, wall to wall.
const LOT: [f32; 2] = [12.0, 9.0];
/// Where its front stands, and the gravel of its roof.
const FRONT: f32 = -4.5;
const ROOF: f32 = 15.2;

const RULES: &str = metropolis_rules!("street_metropolis_bays.cga", "tenement.cga");

pub struct Tenement;

impl CatalogueEntry for Tenement {
    fn slug(&self) -> &'static str {
        "tenement"
    }
    fn name(&self) -> &'static str {
        "Tenement"
    }
    fn description(&self) -> &'static str {
        "Five-storey walk-up over two shops: a fire escape, washing on the roof, pigeons round their loft."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Landmark
    }
    fn prosperity_band(&self) -> ProsperityBand {
        CITY_POOR
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::ModernCity]
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 9.0,
            min_spawn_dist: 40.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        let mut root = footing(LOT[0] + 1.0, LOT[1] + 1.6, [0.0, 0.0], 9.0);
        attach(&mut root, raised(RULES, LOT, 3));
        let lamp = Lamp::Bulb { over: 3.0 };
        let mut parts = wall_globe(0.17, [-4.35, 2.98, FRONT - 0.42], 0.42, Some(lamp));
        parts.extend(washing());
        parts.extend(loft([3.4, ROOF, 1.9]));
        parts.push(flock([0.0, ROOF + 5.4, 0.0]));
        parts.extend(bins());
        parts.push(fx::vent_steam([5.2, ROOF + 2.9, -2.1], 0x7E4E));
        for part in parts {
            attach(&mut root, part);
        }
        root
    }
}

/// A line of washing across the roof, each piece hung from it by its top.
fn washing() -> Vec<Generator> {
    const LINE: f32 = ROOF + 2.25;
    const Z: f32 = FRONT + 1.9;
    let [from, to] = [-3.9, 3.7];
    let post = |x: f32| firm(drum(0.06, 2.4, 8, [x, ROOF + 1.15, Z], Coat::Wood));
    let arm = |x: f32| slab([0.09, 0.09, 1.1], [x, LINE, Z], Coat::Wood);
    let line = |z: f32| strut([from, LINE, z], [to, LINE, z], 0.012, 4, Coat::Cream.into());
    let mut parts = vec![
        post(from),
        post(to),
        arm(from),
        arm(to),
        line(Z - 0.45),
        line(Z + 0.45),
    ];
    let hung = [
        (-3.2, 1.0, 1.35, Coat::Cream),
        (-2.0, 0.75, 0.80, Coat::Red),
        (-1.05, 0.65, 0.95, Coat::Blue),
        (0.1, 1.15, 1.35, Coat::Cream),
        (1.35, 0.70, 0.85, Coat::Taxi),
        (2.6, 1.10, 1.25, Coat::Ivory),
    ];
    for (i, (x, wide, long, coat)) in hung.into_iter().enumerate() {
        let z = if i % 2 == 0 { Z - 0.45 } else { Z + 0.45 };
        let peg = |x: f32| slab([0.03, 0.09, 0.05], [x, LINE, z], Coat::Wood);
        let mut cloth = vec![
            slab([wide, long, 0.02], [x, LINE - long / 2.0, z], coat),
            peg(x + wide * 0.4),
        ];
        // Shirts have sleeves; sheets have none.
        if long < 1.0 {
            for side in [-1.0, 1.0] {
                cloth.push(slab(
                    [0.2, 0.42, 0.034],
                    [x + side * (wide / 2.0 + 0.08), LINE - 0.24, z],
                    coat,
                ));
            }
        }
        parts.push(turning(
            peg(x - wide * 0.4),
            [1.0, 0.0, 0.0],
            windblown(20.0),
            cloth,
        ));
    }
    parts
}

/// The pigeon loft: a painted shed on legs, a row of round-headed holes over
/// a landing board, and who is at home.
fn loft(at: [f32; 3]) -> Vec<Generator> {
    let mut parts = vec![
        firm(slab([2.3, 1.25, 1.3], [0.0, 1.05, 0.0], Coat::Cedar(0.16))),
        slab([2.4, 0.08, 0.5], [0.0, 0.78, -0.80], Coat::Cream),
        tipped(
            slab([2.6, 0.08, 1.75], [0.0, 1.83, 0.0], Coat::Bronze),
            quat_x(0.22),
        ),
        slab([2.34, 0.10, 0.06], [0.0, 1.55, -0.66], Coat::Cream),
    ];
    for x in [-1.0, 1.0] {
        for z in [-0.5, 0.5] {
            parts.push(slab([0.12, 0.5, 0.12], [x, 0.23, z], Coat::Wood));
        }
    }
    for i in 0..4 {
        let x = -0.81 + 0.54 * i as f32;
        parts.push(slab([0.26, 0.30, 0.04], [x, 0.97, -0.65], Coat::Dark));
        parts.push(half_disc(0.13, 0.04, [x, 1.12, -0.65], Coat::Dark));
    }
    for (i, [x, y, z]) in [[-0.6, 0.82, -0.88], [0.3, 0.82, -0.92], [0.75, 1.93, -0.35]]
        .into_iter()
        .enumerate()
    {
        parts.extend(pigeon([x, y, z], 0.9 * jitter(i, 5)));
    }
    carried(parts, at, quat_y(0.0), 1.0)
}

/// Five birds that take their turn round the house, high over the street.
fn flock(at: [f32; 3]) -> Generator {
    const WING: [[f32; 3]; 3] = [[0.02, 0.0, 0.018], [0.20, 0.10, 0.020], [0.42, 0.14, 0.010]];
    let wing = |turn: f32| blade(turn, &WING, 7.0, [6, 3], Coat::Dove.into());
    let birds = turns(9).take(5).flat_map(|(i, turn)| {
        let bird = vec![
            limb(
                &[
                    [0.0, 0.0, -0.19, 0.022],
                    [0.0, 0.0, -0.08, 0.052],
                    [0.0, 0.0, 0.08, 0.040],
                    [0.0, 0.0, 0.24, 0.020],
                ],
                [8, 2],
                Coat::Dove,
            ),
            wing(0.0),
            wing(PI),
        ];
        let to = round(turn, 5.2 + 0.9 * jitter(i, 1), 0.7 * jitter(i, 2));
        carried(bird, plus(at, to), quat_y(PI - turn), 1.5)
    });
    turning(
        boss([0.02; 3], [4, 6], at, Coat::Dove),
        [0.0, 1.0, 0.0],
        steady(-26.0),
        birds.collect(),
    )
}

/// Two tin bins at the foot of the wall, one lid askew.
fn bins() -> Vec<Generator> {
    let mut parts = Vec::new();
    for (i, x) in [-0.35, 0.35].into_iter().enumerate() {
        let foot = [x, 0.0, 0.0];
        parts.push(firm(cut_round(
            &[
                (0.22, 0.0),
                (0.26, 0.62),
                (0.285, 0.62),
                (0.285, 0.68),
                (0.0, 0.68),
            ],
            14,
            foot,
            Coat::Tin,
        )));
        let lid = [
            (0.0, 0.0),
            (0.30, 0.0),
            (0.30, 0.05),
            (0.20, 0.12),
            (0.0, 0.14),
        ];
        let askew = quat_z(if i == 0 { 0.0 } else { 0.22 });
        parts.push(tipped(
            cut_round(&lid, 14, [x, 0.66 + 0.07 * i as f32, 0.0], Coat::Tin),
            askew,
        ));
    }
    carried(parts, [-2.2, 0.0, FRONT - 0.42], quat_y(0.1), 1.0)
}
