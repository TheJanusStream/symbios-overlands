//! Signal mast - a pirate prop. A sloop's topmast set up on the shore, white
//! with blue bands, a crow's nest at its hounds. Two strings of signal flags
//! run down from its yard in bright patterns; the locker they live in stands
//! at its foot with its pigeonholes full.

use std::f32::consts::FRAC_PI_4;

use crate::catalogue::items::util::{
    attach, boss, carried, cut_round, firm, footing_disc, hoop, jitter, limb, nest, quat_y, slab,
    turns, worn,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::coats::{BLUE, CREAM, Coat, Hue, OAK, RED, YELLOW};
use super::figures::{Mark, parrot};
use super::rig::{SIGNALS, band, bound, coil, knob, pennant, rod, rope, shrouds, signal, spar};
use super::{PORT_BAND, fx};

pub struct SignalMast;

impl CatalogueEntry for SignalMast {
    fn slug(&self) -> &'static str {
        "signal_mast"
    }
    fn name(&self) -> &'static str {
        "Signal Mast"
    }
    fn description(&self) -> &'static str {
        "A white and blue topmast with a crow's nest, two strings of bright signal flags and a flag locker."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Prop
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Pirate]
    }
    fn prosperity_band(&self) -> ProsperityBand {
        PORT_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 4.4,
            min_spawn_dist: 14.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The two steps of coral stone, the yard, the nest's floor, the masthead.
const STEP: f32 = 0.30;
const TOP: f32 = 0.62;
const YARD: f32 = 5.55;
const NEST: f32 = 6.35;
const HEAD: f32 = 9.0;
/// Half the yard's length.
const REACH: f32 = 2.85;

/// The mast itself: white, banded with blue, its topmast stepped before it.
fn mast() -> Vec<Generator> {
    let mut parts = vec![firm(limb(
        &[
            [0.0, TOP - 0.05, 0.0, 0.185],
            [0.0, 3.4, 0.0, 0.170],
            [0.0, NEST + 0.75, 0.0, 0.130],
        ],
        [14, 2],
        CREAM,
    ))];
    for i in 0..4 {
        let y = 1.15 + 1.02 * i as f32;
        let r = 0.187 - 0.0085 * (y - TOP);
        parts.push(band([0.0, y, 0.0], 0.42, r + 0.012, BLUE));
        for y in [y, y + 0.42] {
            parts.push(hoop([r + 0.008, 0.022], [6, 16], [0.0, y, 0.0], Coat::Gold));
        }
    }
    parts.push(spar(
        [0.0, NEST - 0.35, -0.22],
        [0.0, HEAD, -0.22],
        [0.095, 0.055],
        Coat::Plain(Hue::Red),
    ));
    parts.extend(knob([0.0, HEAD + 0.08, -0.22], 0.13, Coat::Gold));
    parts.push(pennant([0.0, HEAD - 0.32, -0.22], 2.5, RED));
    parts
}

/// The crow's nest: a tub of planks on brackets, a rail of rope round it.
fn nest_top() -> Vec<Generator> {
    let line = [
        (0.0, 0.0),
        (0.46, 0.0),
        (0.62, 0.72),
        (0.57, 0.72),
        (0.42, 0.10),
        (0.0, 0.10),
    ];
    let mut parts = vec![cut_round(
        &line,
        16,
        [0.0, NEST, 0.0],
        Coat::Upright(Hue::Sun, 0.14),
    )];
    for (y, r, coat) in [
        (0.03, 0.475, Coat::Gold),
        (0.38, 0.555, RED),
        (0.72, 0.60, Coat::Gold),
    ] {
        parts.push(hoop([r, 0.028], [6, 22], [0.0, NEST + y, 0.0], coat));
    }
    for (_, turn) in turns(6) {
        let (s, c) = turn.sin_cos();
        parts.push(rod(
            [0.12 * c, NEST - 0.42, 0.12 * s],
            [0.44 * c, NEST + 0.02, 0.44 * s],
            0.030,
            OAK,
        ));
    }
    parts
}

/// A string of flags on its halyard, from the yard's end `e` down to a cleat
/// at the steps.
fn hoist(e: f32, first: usize) -> Vec<Generator> {
    let top = [e * (REACH - 0.18), YARD - 0.05, 0.0];
    let foot = [e * 1.62, TOP + 0.10, -0.08];
    let at = |t: f32| [0, 1, 2].map(|k| top[k] + (foot[k] - top[k]) * t);
    let mut parts = vec![rope(top, foot, 0.016)];
    for i in 0..4 {
        let (device, coats) = SIGNALS[(first + i) % SIGNALS.len()];
        let hoist = at(0.05 + 0.205 * i as f32);
        // Each flies in along the wind from its halyard, a little its own
        // way.
        let yaw = 0.34 + 0.16 * jitter(first + i, 31);
        let flag = signal([0.0; 3], [0.98, 0.76], device, coats);
        parts.extend(carried(flag, hoist, quat_y(yaw), 1.0));
    }
    parts
}

/// The locker: a painted chest of pigeonholes, a rolled flag in each.
fn locker(at: [f32; 3], yaw: f32) -> Vec<Generator> {
    let mut parts = vec![
        firm(slab([1.10, 0.82, 0.40], [0.0, 0.41, 0.0], BLUE)),
        slab([1.00, 0.66, 0.05], [0.0, 0.41, -0.185], Coat::Dark),
        firm(worn([1.24, 0.08, 0.52], 0.03, [0.0, 0.85, 0.0], CREAM)),
    ];
    for y in [0.075, 0.30, 0.52, 0.745] {
        parts.push(slab([1.06, 0.035, 0.07], [0.0, y, -0.205], CREAM));
    }
    for i in 0..5 {
        let x = -0.515 + 0.2575 * i as f32;
        parts.push(slab([0.035, 0.68, 0.062], [x, 0.41, -0.205], CREAM));
    }
    let coats = [RED, YELLOW, CREAM, BLUE, Coat::Plain(Hue::Teal)];
    for i in 0..12 {
        let x = -0.386 + 0.2575 * (i % 4) as f32;
        let y = 0.17 + 0.222 * (i / 4) as f32;
        let r = 0.072 + 0.010 * jitter(i, 41);
        parts.push(rod(
            [x, y, -0.12],
            [x, y, -0.235 - 0.02 * jitter(i, 42).abs()],
            r,
            coats[(i * 2 + i / 4) % 5],
        ));
    }
    carried(parts, at, quat_y(yaw), 1.0)
}

fn build_tree() -> Generator {
    let round = |r: f32, from: f32, to: f32, coat: Coat| {
        firm(cut_round(
            &[
                (0.0, from),
                (r, from),
                (r, to - 0.11),
                (r + 0.05, to - 0.09),
                (r + 0.03, to),
                (0.0, to),
            ],
            8,
            [0.0; 3],
            coat,
        ))
    };
    let root = round(2.35, -0.30, STEP, Coat::Coral);
    let mut parts = vec![round(1.55, STEP - 0.05, TOP, Coat::White)];
    parts.push(cut_round(
        &[
            (0.0, 0.0),
            (0.42, 0.0),
            (0.34, 0.16),
            (0.27, 0.20),
            (0.0, 0.20),
        ],
        8,
        [0.0, TOP - 0.01, 0.0],
        RED,
    ));
    parts.extend(mast());
    parts.extend(nest_top());
    // Shrouds to rings in the lower step, a pair to every corner.
    for (_, turn) in turns(4) {
        let feet = [-0.17, 0.17].map(|d| {
            let (s, c) = (turn + FRAC_PI_4 + d).sin_cos();
            [2.12 * c, STEP + 0.02, 2.12 * s]
        });
        let (s, c) = (turn + FRAC_PI_4).sin_cos();
        parts.extend(shrouds([0.13 * c, NEST - 0.30, 0.13 * s], &feet, 5, 0.020));
        for [x, y, z] in feet {
            parts.push(boss([0.055, 0.085, 0.055], [6, 10], [x, y + 0.07, z], OAK));
        }
    }
    parts.push(limb(
        &[
            [-REACH, YARD + 0.02, 0.0, 0.040],
            [0.0, YARD + 0.02, -0.21, 0.082],
            [REACH, YARD + 0.02, 0.0, 0.040],
        ],
        [9, 3],
        OAK,
    ));
    for e in [-1.0, 1.0] {
        parts.push(rope(
            [e * (REACH - 0.25), YARD + 0.05, 0.0],
            [0.0, NEST + 0.02, -0.1],
            0.014,
        ));
        parts.extend(knob([e * REACH, YARD + 0.02, 0.0], 0.07, Coat::Gold));
    }
    parts.extend(hoist(1.0, 0));
    parts.extend(hoist(-1.0, 4));
    parts.extend(locker([0.0, TOP - 0.01, -0.98], 0.0));
    parts.extend(coil([-0.98, TOP, -0.80], 0.22, 3));
    parts.extend(parrot(
        Mark::yawed([-1.15, YARD + 0.10, -0.10], 0.5, 0.80),
        true,
    ));
    let mut root = nest(root, bound(parts));
    attach(&mut root, footing_disc(2.2, 4.4));
    root.audio = fx::rigging_creak();
    root
}
