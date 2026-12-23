//! Tank farm - an Industrial-Park secondary structure: the store of what the
//! pipes carry, in the clearest shapes there are. Two tall white cylinders
//! and a white ball on legs, each hooped in the paint of its pipe and plated
//! with its picture; a long yellow bullet lies before them. A catwalk joins
//! their heads, and all four pipes run to one stand of valves at the front.

use std::f32::consts::{FRAC_PI_2, TAU};

use crate::catalogue::items::util::{
    bind, boss, cushion, cut_round, firm, footing, hoop, id_quat, nest, plus, quat_z, slab, tipped,
    turns,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::coats::Coat;
use super::fittings::{Picture, bracket, collar, hazard, ladder, pipe, plate, rail, rod, valve};
use super::fx;

pub struct TankFarm;

impl CatalogueEntry for TankFarm {
    fn slug(&self) -> &'static str {
        "tank_farm"
    }
    fn name(&self) -> &'static str {
        "Tank Farm"
    }
    fn description(&self) -> &'static str {
        "White tanks and a white ball on legs, hooped in the paints of the pipes that join them."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::IndustrialPark]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::INDUSTRIAL_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 7.0,
            min_spawn_dist: 32.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The pad's half sizes and its top.
const PAD: [f32; 2] = [6.3, 5.6];
const TOP: f32 = 0.24;
/// The tall tanks: their middles, radius and the height of their walls.
const TALL: [[f32; 2]; 2] = [[-4.05, 2.5], [-0.05, 2.9]];
const WIDE: f32 = 1.75;
const HIGH: f32 = 5.7;
/// The ball: its middle and its radius.
const BALL: [f32; 3] = [4.05, 3.65, 2.35];
const ROUND: f32 = 1.95;

/// A tall tank on `[x, z]`, hooped in `coat`.
fn tall([x, z]: [f32; 2], coat: Coat, wears: Picture) -> Vec<Generator> {
    let foot = [x, TOP, z];
    let r = WIDE;
    let mut out = vec![
        firm(cut_round(
            &[
                (0.0, 0.0),
                (r + 0.16, 0.0),
                (r + 0.16, 0.22),
                (r, 0.30),
                (r, HIGH),
                (r + 0.05, HIGH + 0.02),
                (r + 0.05, HIGH + 0.12),
                (r * 0.72, HIGH + 0.52),
                (0.30, HIGH + 0.80),
                (0.0, HIGH + 0.80),
            ],
            32,
            foot,
            Coat::White,
        )),
        boss([0.22, 0.16, 0.22], [6, 12], [x, TOP + HIGH + 0.84, z], coat),
    ];
    for (y, high) in [(1.45, 0.42), (HIGH - 0.75, 0.55), (HIGH - 1.45, 0.12)] {
        out.push(collar(
            [x, TOP + y, z],
            [0.0, 1.0, 0.0],
            [r + 0.03, high],
            coat,
        ));
    }
    out.push(collar(
        [x, TOP + 0.62, z],
        [0.0, 1.0, 0.0],
        [r + 0.02, 0.05],
        Coat::Steel,
    ));
    out.extend(plate(wears, 0.72, [x, TOP + 3.15, z - r + 0.02], id_quat()));
    out
}

/// The ball on its eight legs.
fn ball() -> Vec<Generator> {
    let [x, y, z] = BALL;
    let r = ROUND;
    let mut out = vec![
        firm(cushion([r, r, r], [1.0, 1.0], [22, 36], BALL, Coat::White)),
        collar(BALL, [0.0, 1.0, 0.0], [r + 0.03, 0.34], Coat::Yellow),
        collar(
            plus(BALL, [0.0, 0.26, 0.0]),
            [0.0, 1.0, 0.0],
            [r + 0.015, 0.07],
            Coat::Steel,
        ),
        collar(
            plus(BALL, [0.0, -0.26, 0.0]),
            [0.0, 1.0, 0.0],
            [r + 0.015, 0.07],
            Coat::Steel,
        ),
        cut_round(
            &[(0.42, -0.12), (0.42, 0.22), (0.0, 0.22)],
            14,
            [x, y + r, z],
            Coat::Yellow,
        ),
    ];
    let at = |a: f32, y: f32| [x + a.cos() * r * 0.98, y, z + a.sin() * r * 0.98];
    for (i, a) in turns(8) {
        out.push(firm(rod(at(a, TOP), at(a, y + 0.1), 0.11, Coat::White)));
        out.push(collar(
            at(a, TOP + 0.05),
            [0.0, 1.0, 0.0],
            [0.22, 0.10],
            Coat::Steel,
        ));
        let next = a + TAU / 8.0;
        let (low, high) = if i % 2 == 0 { (0.7, 2.5) } else { (2.5, 0.7) };
        out.push(rod(
            at(a, TOP + low),
            at(next, TOP + high),
            0.03,
            Coat::Steel,
        ));
    }
    out.extend(plate(
        Picture::Flame,
        0.62,
        [x, y + 0.02, z - r - 0.05],
        id_quat(),
    ));
    out
}

/// The bullet on its saddles, before the tall tanks.
fn bullet() -> Vec<Generator> {
    let (x, y, z, r, half) = (-2.6, TOP + 1.42, -1.55, 0.86, 1.75);
    let outline = [
        (0.0, -half - 0.62),
        (r * 0.55, -half - 0.48),
        (r * 0.90, -half - 0.20),
        (r, -half + 0.05),
        (r, half - 0.05),
        (r * 0.90, half + 0.20),
        (r * 0.55, half + 0.48),
        (0.0, half + 0.62),
    ];
    let shell = tipped(
        cut_round(&outline, 26, [x, y, z], Coat::Yellow),
        quat_z(FRAC_PI_2),
    );
    let mut out = vec![firm(shell)];
    for side in [-1.0, 1.0] {
        let at = x + side * 1.15;
        out.push(firm(slab(
            [0.34, 1.1, 1.35],
            [at, TOP + 0.55, z],
            Coat::Stone,
        )));
        out.push(collar(
            [at, y, z],
            [1.0, 0.0, 0.0],
            [r + 0.02, 0.16],
            Coat::Steel,
        ));
        out.push(collar(
            [x + side * 1.62, y, z],
            [1.0, 0.0, 0.0],
            [r + 0.012, 0.20],
            Coat::White,
        ));
    }
    out.extend(plate(Picture::Hand, 0.42, [x, y, z - r + 0.02], id_quat()));
    out.push(cut_round(
        &[(0.24, 0.0), (0.24, 0.34), (0.0, 0.34)],
        12,
        [x + 0.5, y + r - 0.06, z],
        Coat::Steel,
    ));
    out
}

fn build_tree() -> Generator {
    let pad = firm(slab(
        [2.0 * PAD[0], TOP, 2.0 * PAD[1]],
        [0.0, TOP / 2.0, 0.0],
        Coat::Setts,
    ));
    let mut parts = vec![footing(
        2.0 * PAD[0] - 0.1,
        2.0 * PAD[1] - 0.1,
        [0.0, 0.0],
        7.0,
    )];
    // The bund: a low wall round three sides, open at the front between two
    // striped stretches.
    let [edge, end] = [PAD[0] - 0.12, PAD[1] - 0.12];
    for ([w, d], [x, z], cap) in [
        ([2.0 * PAD[0] + 0.06, 0.30], [0.0, end], 0.09),
        ([0.30, 2.0 * end - 0.30], [-edge, 0.0], 0.075),
        ([0.30, 2.0 * end - 0.30], [edge, 0.0], 0.075),
        ([3.6, 0.30], [-PAD[0] + 1.79, -end], 0.09),
        ([3.6, 0.30], [PAD[0] - 1.79, -end], 0.09),
    ] {
        // From inside the pad to its cap.
        let wall = [w, 0.58, d];
        parts.push(firm(slab(wall, [x, 0.33, z], Coat::Concrete)));
        let lap = cap * 0.55;
        let cover = [w + lap, cap, d + lap];
        parts.push(slab(cover, [x, 0.62, z], Coat::White));
    }
    for side in [-1.0, 1.0] {
        let x = side * (PAD[0] - 1.83);
        parts.push(hazard([3.4, 0.24], [x, 0.40, -PAD[1] - 0.04], 0.0));
    }

    parts.extend(tall(TALL[0], Coat::Blue, Picture::Drop));
    parts.extend(tall(TALL[1], Coat::Green, Picture::Gear));
    parts.extend(ball());
    parts.extend(bullet());

    // The catwalk over their heads, with a ladder up to it.
    let deck = TOP + HIGH + 0.20;
    let [a, b] = TALL;
    parts.push(firm(slab(
        [4.7, 0.09, 0.95],
        [-2.05, deck, 2.7],
        Coat::Steel,
    )));
    let ends = [[-4.35, deck + 0.04, 2.24], [0.25, deck + 0.04, 2.24]];
    parts.extend(rail(&ends, Coat::Yellow));
    parts.extend(rail(
        &ends.map(|at| plus(at, [0.0, 0.0, 0.92])),
        Coat::Yellow,
    ));
    let foot = [b[0] + WIDE + 0.26, TOP, b[1] - 0.2];
    parts.extend(ladder(
        foot,
        [foot[0], deck + 0.9, foot[2]],
        [0.0, 0.0, 1.0],
        Coat::Yellow,
    ));
    for y in [2.4, 4.6] {
        parts.push(rod(
            [foot[0], y, foot[2]],
            [foot[0] - 0.36, y, foot[2]],
            0.03,
            Coat::Steel,
        ));
        parts.push(hoop(
            [0.38, 0.022],
            [5, 14],
            [foot[0] + 0.30, y + 0.5, foot[2]],
            Coat::Yellow,
        ));
    }

    // The valve stand: four pipes from the tanks side by side at the front.
    let stand = -3.9;
    let runs: [(f32, [f32; 3], Coat); 4] = [
        (0.35, [a[0] + 1.2, TOP + 0.62, a[1] - 1.2], Coat::Blue),
        (1.15, [b[0] + 0.22, TOP + 0.62, b[1] - 1.6], Coat::Green),
        (1.95, [BALL[0] - 0.7, TOP + 0.9, BALL[2]], Coat::Red),
        (2.75, [BALL[0], TOP + 0.9, BALL[2]], Coat::Yellow),
    ];
    for (i, (x, from, coat)) in runs.into_iter().enumerate() {
        let y = from[1] + 0.03 * i as f32;
        let mut path = vec![[from[0], y, from[2]]];
        if i >= 2 {
            path.insert(0, [from[0], BALL[1] - ROUND * 0.75, from[2]]);
        }
        let turn = 0.46 - 0.55 * i as f32;
        // To the stand, and down into the ground through a wheel.
        path.extend([
            [from[0], y, turn],
            [x, y, turn],
            [x, y, stand],
            [x, 0.0, stand],
        ]);
        parts.extend(pipe(&path, 0.25, 0.13, coat));
        parts.extend(valve([x, y, stand + 0.95], [0.0, 1.0, 0.0], 0.22));
        parts.push(collar(
            [x, y, stand + 0.95],
            [0.0, 0.0, 1.0],
            [0.20, 0.26],
            Coat::Steel,
        ));
        parts.push(cut_round(
            &[(0.16, 0.0), (0.16, 0.10), (0.0, 0.10)],
            12,
            [x, TOP + 0.37, stand],
            Coat::Steel,
        ));
    }
    parts.push(firm(slab(
        [3.3, 0.14, 0.7],
        [1.55, TOP + 0.05, stand],
        Coat::Stone,
    )));
    parts.push(slab(
        [3.2, 0.10, 0.10],
        [1.55, TOP + 0.44, stand + 1.45],
        Coat::Steel,
    ));
    for x in [0.0, 3.1] {
        parts.push(slab(
            [0.08, 0.5, 0.08],
            [x, TOP + 0.22, stand + 1.45],
            Coat::Steel,
        ));
    }
    // A lamp over the wheels, on a post at the bund.
    let post = [3.55, TOP, stand + 0.1];
    parts.push(rod(post, plus(post, [0.0, 3.0, 0.0]), 0.055, Coat::Steel));
    parts.extend(bracket(plus(post, [0.0, 2.85, 0.0]), FRAC_PI_2, 0.8, None));

    let relief = [BALL[0], BALL[1] + ROUND + 0.2, BALL[2]];
    parts.push(rod(
        relief,
        plus(relief, [0.0, 0.75, 0.0]),
        0.07,
        Coat::Steel,
    ));
    let mut hiss = fx::stack_vent(plus(relief, [0.0, 0.85, 0.0]), 0x57EA_DEE0);
    hiss.audio = fx::steam_hiss();
    parts.push(hiss);
    nest(pad, bind(parts))
}
