//! The score board of a training ground (#972): a night blue board with round
//! corners between two white masts. It keeps its count in lamps, a row for
//! either side, beside a runner made of light, and the clock stands over it.
//! The Wave crosses under the board, and on its back a kicker is painted, so
//! those who come from behind see something too.

use std::f32::consts::PI;

use crate::catalogue::items::util::{
    bind, cushion, disc, drum, firm, hoop, id_quat, nest, quat_y, quat_z, slab, tipped, turns,
    upright, worn,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::bands::Wave;
use super::cloth::{cable, mast};
use super::coats::{BANDS, Coat};
use super::figures::Figure;
use super::fx;
use super::kit::{grammar, tub};

pub struct Scoreboard;

impl CatalogueEntry for Scoreboard {
    fn slug(&self) -> &'static str {
        "scoreboard"
    }
    fn name(&self) -> &'static str {
        "Scoreboard"
    }
    fn description(&self) -> &'static str {
        "Night blue board between two white masts: a runner in lamps, two rows of points, a clock on top."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Prop
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::SportsRec]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::SPORTS_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 2.5,
            min_spawn_dist: 24.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// Where the board's middle is, and half its size.
const BOARD: [f32; 3] = [0.0, 3.85, 0.0];
const HALF: [f32; 2] = [2.02, 1.02];
const FACE: f32 = 0.16;

fn build_tree() -> Generator {
    let sole = firm(worn(
        [4.7, 0.62, 1.1],
        0.06,
        [0.0, -0.14, 0.0],
        Coat::Paving,
    ));
    let mut parts = Vec::new();
    for x in [-2.24, 2.24] {
        parts.push(firm(drum(0.10, 2.4, 12, [x, 1.3, 0.0], Coat::White)));
        parts.push(mast([x, 2.3, 0.0], [x, 5.95, 0.0], 0.105, Coat::White));
        parts.push(drum(0.17, 0.16, 14, [x, 0.22, 0.0], Coat::Silver));
        // Four stays keep each mast upright.
        for z in [-0.48, 0.48] {
            parts.push(cable([x, 0.15, z], [x, 3.1, 0.0], 0.012));
        }
    }
    let [x, y, z] = BOARD;
    parts.push(firm(cushion(
        [HALF[0], HALF[1], FACE],
        [0.25, 0.25],
        [12, 28],
        BOARD,
        Coat::Night,
    )));
    // Two beams carry it from mast to mast.
    for up in [-0.62, 0.62] {
        parts.push(slab([4.5, 0.09, 0.12], [x, y + up, z + 0.01], Coat::White));
    }
    let face = z - FACE - 0.004;
    let mut runner = Figure::Runner.drawn(
        [1.10, y - 0.72, face],
        id_quat(),
        1.42,
        [Coat::Dot, Coat::Dot],
    );
    runner.audio = fx::tannoy_hum();
    parts.push(runner);
    parts.push(points([-0.72, y, face]));
    // The clock, its hands at ten past ten.
    let clock = [0.0, 5.42, 0.0];
    parts.push(tipped(
        hoop([0.50, 0.055], [8, 28], clock, Coat::White),
        upright(),
    ));
    parts.push(disc(0.49, 0.16, 28, clock, Coat::Deep));
    for back in [false, true] {
        let turn = if back { PI } else { 0.0 };
        let out = if back { 0.088 } else { -0.088 };
        for (long, wide, a) in [(0.36, 0.05, 1.05_f32), (0.26, 0.06, -0.95)] {
            let a = if back { a } else { -a };
            let hand = slab(
                [wide, long, 0.02],
                [
                    clock[0] - a.sin() * long * 0.42,
                    clock[1] + a.cos() * long * 0.42,
                    out * if wide < 0.055 { 1.10 } else { 1.0 },
                ],
                Coat::Yellow,
            );
            parts.push(tipped(hand, quat_z(a)));
        }
        let kicker = Figure::Kicker.drawn(
            [0.0, y - 0.80, FACE + 0.004],
            quat_y(turn),
            1.56,
            [Coat::White, Coat::Yellow],
        );
        if back {
            parts.push(kicker);
        }
    }
    parts.push(slab([0.10, 0.36, 0.10], [0.0, 4.92, 0.0], Coat::White));
    parts.extend(
        Wave {
            at: [0.0, 2.24, 0.0],
            long: 4.44,
            band: 0.13,
            rise: 0.13,
            yaw: 0.0,
        }
        .boards(0.09, BANDS),
    );
    parts.extend(tub([1.35, 0.16, -0.10], 0.34, 3));
    parts.extend(tub([-1.30, 0.16, 0.12], 0.30, 8));
    nest(sole, bind(parts))
}

/// Two rows of round lamps, a point each: the hosts have four of five.
fn points(at: [f32; 3]) -> Generator {
    let mut calls = Vec::new();
    for (row, won) in [(0.34, 4), (-0.34, 3)] {
        for i in 0..5 {
            let slot = match (i < won, row > 0.0) {
                (false, _) => "Off",
                (true, true) => "Hosts",
                (true, false) => "Guests",
            };
            let x = 0.76 - 0.38 * i as f32;
            calls.push(format!("~1: {slot}({x:.2},{row:.2})"));
        }
    }
    let rim: Vec<String> = turns(20)
        .map(|(_, a)| format!("({:.3},{:.3})", 0.5 + 0.5 * a.cos(), 0.5 + 0.5 * a.sin()))
        .collect();
    let lamp = |slot: &str, coat: &str| {
        format!(
            "\n{slot}(x,y) --> Translate(x-0.145,y-0.145,-0.006) Size(0.29,0.29,0.001) Mat(\"{coat}\") Lamp"
        )
    };
    let mut part = grammar(
        format!(
            "Lot --> Size(0.001,0.001,0.001) Split(Z) {{ {} }}\nLamp --> Polygon({}) I(\"Sheet\"){}{}{}",
            calls.join(" | "),
            rim.join(","),
            lamp("Hosts", "A"),
            lamp("Guests", "B"),
            lamp("Off", "C"),
        ),
        &[("A", Coat::Dot), ("B", Coat::Flood), ("C", Coat::Deep)],
        &[],
    );
    part.transform.translation = crate::pds::Fp3(at);
    part
}
