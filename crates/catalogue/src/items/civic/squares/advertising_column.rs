//! The advertising column (#2162) - what Ernst Litfass put up at Berlin's
//! corners from 1855 on: a stout drum under a crown, hung all round with
//! whatever is on tonight. Here the bills say it in pictures alone: a violin,
//! a lion, a boat, a dancer's shoe, and small ones between them.
//!
//! **A bill is bent round the drum.** What is painted on it is drawn flat, in
//! metres across and up from the bill's middle, and cut into upright strips a
//! hand and a half wide ([`Bills::paste`]), each of which lies on the drum's
//! tangent there. So a picture of any outline that no upright line crosses
//! more than twice follows the drum, and all of them are one drawing.
//! What lies over something else lies a few millimetres further out
//! ([`LAYER`]).
//!
//! One corner of the shoe's bill has come off. Somebody looks out from under
//! it: last month's bill was a cat.

use std::f32::consts::{PI, TAU};

use crate::items::util::{assemble, cut_round, firm, quat_mul, quat_x, quat_y, quat_z};
use crate::making::tight::tight;
use crate::making::wrought::{P, Wrought};
use crate::pds::Generator;
use crate::{CatalogueEntry, Footprint, StructureRole};

use super::super::coats::Coat;
use super::super::craft::bud;
use super::coats::Finish;

/// The drum's radius, and how far a bill and each thing on it stand off.
const DRUM: f32 = 0.680;
const LAYER: f32 = 0.0035;
/// How wide a strip of a bill is: four to a great one, two to a small.
const STRIP: f32 = 0.215;
/// The drum's sides: one to a strip or so.
const SIDES: u32 = 32;

const CREAM: Finish = Finish::Of(Coat::Paper);
const DARK: Finish = Finish::Of(Coat::Dark);
const RED: Finish = Finish::Of(Coat::Paint([0.50, 0.075, 0.045]));
const BLUE: Finish = Finish::Of(Coat::Paint([0.050, 0.155, 0.330]));
const YELLOW: Finish = Finish::Of(Coat::Paint([0.72, 0.390, 0.060]));

pub struct AdvertisingColumn;

impl CatalogueEntry for AdvertisingColumn {
    fn slug(&self) -> &'static str {
        "square_advertising_column"
    }
    fn name(&self) -> &'static str {
        "Advertising Column"
    }
    fn description(&self) -> &'static str {
        "A stout drum under a crown, hung round with painted bills. One corner is coming off."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Yard
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 0.9,
            min_spawn_dist: 0.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The part of `outline` between two upright lines. An outline that no upright
/// line crosses more than twice stays in one piece.
fn between(outline: &[P], [from, to]: [f32; 2]) -> Vec<P> {
    let cut = |outline: &[P], at: f32, side: f32| {
        let mut kept: Vec<P> = Vec::new();
        for (i, a) in outline.iter().enumerate() {
            let b = outline[(i + 1) % outline.len()];
            let [da, db] = [(a[0] - at) * side, (b[0] - at) * side];
            if da >= 0.0 {
                kept.push(*a);
            }
            if da * db < 0.0 {
                let t = da / (da - db);
                kept.push([at, a[1] + (b[1] - a[1]) * t]);
            }
        }
        kept
    };
    cut(&cut(outline, from, 1.0), to, -1.0)
}

/// The corners of an oval.
fn oval([x, y]: P, [across, up]: P, corners: usize) -> Vec<P> {
    (0..corners)
        .map(|i| {
            let (s, c) = (TAU * (i as f32 + 0.5) / corners as f32).sin_cos();
            [x + across * c, y + up * s]
        })
        .collect()
}

/// A rectangle by its middle.
fn sheet([x, y]: P, [wide, high]: P) -> Vec<P> {
    let [a, b] = [wide / 2.0, high / 2.0];
    vec![
        [x - a, y - b],
        [x + a, y - b],
        [x + a, y + b],
        [x - a, y + b],
    ]
}

/// The same outline the other way round.
fn mirrored(outline: &[P]) -> Vec<P> {
    outline.iter().rev().map(|[x, y]| [-x, *y]).collect()
}

/// All the paper on the drum.
struct Bills(Wrought<Finish>);

/// One bill: where its middle hangs, as a turn from the back and a height.
#[derive(Clone, Copy)]
struct Bill {
    turn: f32,
    y: f32,
}

impl Bills {
    /// `outline` on a bill, so many layers out.
    fn paste(&mut self, on: Bill, layer: u32, coat: Finish, outline: &[P]) {
        let ends = outline.iter().map(|p| p[0]);
        let first = (ends.clone().fold(f32::MAX, f32::min) / STRIP).floor() as i32;
        let last = (ends.fold(f32::MIN, f32::max) / STRIP).ceil() as i32;
        for k in first..last {
            let left = STRIP * k as f32;
            let middle = left + STRIP / 2.0;
            let out = DRUM + LAYER * (layer + 1) as f32;
            // As wide as its tangent is there, or its neighbours part.
            let wider = out * (STRIP / 2.0 / DRUM).tan() / (STRIP / 2.0) + 0.003;
            let strip: Vec<P> = between(outline, [left, left + STRIP])
                .iter()
                .map(|[x, y]| [(x - middle) * wider, *y])
                .collect();
            let wide = strip
                .iter()
                .fold(0.0_f32, |w, p| w.max((p[0] - strip[0][0]).abs()));
            if strip.len() < 3 || wide < 0.004 {
                continue;
            }
            let turn = on.turn + middle / DRUM;
            let at = [out * turn.sin(), on.y, out * turn.cos()];
            self.0.sheet_turned(coat, &strip, at, quat_y(turn));
        }
    }

    /// The same on both sides of the bill's middle.
    fn pair(&mut self, on: Bill, layer: u32, coat: Finish, outline: &[P]) {
        self.paste(on, layer, coat, outline);
        self.paste(on, layer, coat, &mirrored(outline));
    }
}

/// A red violin and its bow on cream.
fn violin(bills: &mut Bills, on: Bill) {
    bills.paste(on, 0, CREAM, &sheet([0.0; 2], [0.86, 1.34]));
    // The body in three: the lower bout, the waist and the upper.
    bills.paste(
        on,
        1,
        RED,
        &[
            [-0.215, -0.290],
            [-0.205, -0.395],
            [-0.120, -0.470],
            [0.0, -0.485],
            [0.120, -0.470],
            [0.205, -0.395],
            [0.215, -0.290],
            [0.170, -0.190],
            [-0.170, -0.190],
        ],
    );
    bills.paste(
        on,
        1,
        RED,
        &[
            [-0.115, -0.190],
            [0.115, -0.190],
            [0.115, -0.060],
            [-0.115, -0.060],
        ],
    );
    bills.paste(
        on,
        1,
        RED,
        &[
            [-0.150, -0.060],
            [0.150, -0.060],
            [0.175, 0.020],
            [0.155, 0.105],
            [0.080, 0.150],
            [-0.080, 0.150],
            [-0.155, 0.105],
            [-0.175, 0.020],
        ],
    );
    bills.paste(on, 2, DARK, &sheet([0.0, 0.190], [0.046, 0.560]));
    bills.paste(on, 2, DARK, &sheet([0.0, -0.335], [0.058, 0.160]));
    bills.paste(on, 2, DARK, &oval([0.0, 0.505], [0.052, 0.060], 8));
    bills.pair(
        on,
        2,
        DARK,
        &[
            [0.072, -0.205],
            [0.088, -0.205],
            [0.080, -0.070],
            [0.064, -0.070],
        ],
    );
    bills.paste(
        on,
        2,
        DARK,
        &[
            [0.235, -0.440],
            [0.252, -0.450],
            [0.372, 0.560],
            [0.350, 0.560],
        ],
    );
}

/// A lion's head like a sun, on blue.
fn lion(bills: &mut Bills, on: Bill) {
    bills.paste(on, 0, BLUE, &sheet([0.0; 2], [0.86, 1.16]));
    let face: P = [0.0, 0.055];
    // The mane's points, two lengths of them by turns.
    for i in 0..10 {
        let turn = TAU * i as f32 / 10.0;
        let point = |turn: f32, out: f32| [out * turn.cos(), face[1] + out * turn.sin()];
        let tip = if i % 2 == 0 { 0.400 } else { 0.330 };
        let ray = [
            point(turn - 0.330, 0.210),
            point(turn, tip),
            point(turn + 0.330, 0.210),
        ];
        bills.paste(on, 1, YELLOW, &ray);
    }
    bills.pair(on, 3, YELLOW, &oval([0.150, 0.265], [0.058, 0.058], 8));
    bills.paste(on, 3, CREAM, &oval([0.0, 0.040], [0.165, 0.185], 10));
    bills.pair(on, 4, DARK, &oval([0.072, 0.090], [0.021, 0.027], 6));
    bills.paste(
        on,
        4,
        RED,
        &[[-0.045, 0.030], [0.0, -0.025], [0.045, 0.030]],
    );
    bills.pair(
        on,
        4,
        DARK,
        &[
            [0.0, -0.062],
            [0.045, -0.085],
            [0.088, -0.068],
            [0.050, -0.100],
            [0.0, -0.082],
        ],
    );
}

/// A boat under two sails before a red sun.
fn boat(bills: &mut Bills, on: Bill) {
    bills.paste(on, 0, YELLOW, &sheet([0.0; 2], [0.86, 1.30]));
    bills.paste(on, 1, RED, &oval([-0.170, 0.335], [0.150, 0.150], 10));
    bills.paste(
        on,
        2,
        CREAM,
        &[[0.020, -0.190], [0.330, -0.190], [0.020, 0.480]],
    );
    bills.paste(
        on,
        2,
        CREAM,
        &[[-0.270, -0.190], [-0.020, -0.190], [-0.020, 0.360]],
    );
    bills.paste(on, 2, DARK, &sheet([0.0, 0.130], [0.022, 0.820]));
    bills.paste(
        on,
        3,
        RED,
        &[
            [-0.330, -0.235],
            [-0.230, -0.410],
            [0.230, -0.410],
            [0.365, -0.235],
        ],
    );
    // The sea: three rows of waves, the nearest darkest.
    for (row, coat) in [(0_u32, CREAM), (1, BLUE)] {
        let y = -0.400 - 0.085 * row as f32;
        let crest = (0..9).map(|i| {
            let up = if (i + row) % 2 == 0 { 0.030 } else { -0.018 };
            [0.430 - 0.1075 * i as f32, y + up]
        });
        let mut sea = vec![[-0.430, -0.650], [0.430, -0.650]];
        sea.extend(crest);
        bills.paste(on, 4 + row, coat, &sea);
    }
}

/// A dancer's foot on its tip, the shoe's ribbons crossed round the ankle, on
/// red. The bill's lower corner is off the drum.
fn shoe(bills: &mut Bills, on: Bill) {
    let [a, b] = [0.43, 0.64];
    // Last month's bill, of which one eye shows.
    bills.paste(on, 0, BLUE, &sheet([0.300, -0.510], [0.260, 0.260]));
    bills.paste(on, 1, YELLOW, &oval([0.345, -0.525], [0.062, 0.043], 10));
    bills.paste(on, 2, DARK, &oval([0.345, -0.525], [0.014, 0.041], 6));
    bills.paste(
        on,
        3,
        RED,
        &[[-a, -b], [0.150, -b], [a, -0.360], [a, b], [-a, b]],
    );
    // The leg and the shoe, each as its left and its right edge go down.
    let leg = [
        [0.64, -0.135, 0.105],
        [0.48, -0.140, 0.085],
        [0.28, -0.095, 0.055],
        [0.13, -0.072, 0.045],
        [0.00, -0.078, 0.085],
    ];
    let slipper = [
        [0.00, -0.100, 0.055],
        [-0.07, -0.118, 0.105],
        [-0.17, -0.060, 0.128],
        [-0.28, 0.000, 0.122],
        [-0.39, 0.030, 0.098],
        [-0.47, 0.042, 0.082],
    ];
    for (edges, layer, coat) in [(&leg[..], 4, CREAM), (&slipper[..], 5, YELLOW)] {
        for pair in edges.windows(2) {
            let [[y0, l0, r0], [y1, l1, r1]] = [pair[0], pair[1]];
            bills.paste(on, layer, coat, &[[l1, y1], [r1, y1], [r0, y0], [l0, y0]]);
        }
    }
    // The ribbons: two bands that cross, and two ends in the wind.
    for band in [
        [
            [-0.100, -0.010],
            [0.070, 0.115],
            [0.070, 0.143],
            [-0.100, 0.020],
        ],
        [
            [0.085, -0.010],
            [0.085, 0.020],
            [-0.084, 0.143],
            [-0.084, 0.115],
        ],
        [
            [-0.084, 0.115],
            [-0.084, 0.143],
            [-0.340, 0.235],
            [-0.325, 0.205],
        ],
        [
            [-0.084, 0.115],
            [-0.060, 0.135],
            [-0.290, 0.055],
            [-0.300, 0.028],
        ],
    ] {
        bills.paste(on, 6, YELLOW, &band);
    }
    // The corner itself, bent out and down, its white back to the street.
    let fold = on.turn + 0.290 / DRUM;
    let out = DRUM + LAYER * 4.0;
    let at = [out * fold.sin(), on.y - 0.500, out * fold.cos()];
    let bent = quat_mul(quat_y(fold), quat_mul(quat_z(PI / 4.0), quat_x(0.95)));
    flap(&mut bills.0, at, bent);
}

/// The loose corner, from the fold outward.
fn flap(into: &mut Wrought<Finish>, at: [f32; 3], turn: crate::pds::Fp4) {
    into.sheet_turned(
        CREAM,
        &[[-0.195, 0.0], [0.0, -0.190], [0.195, 0.0]],
        at,
        turn,
    );
}

/// The small bills over and under the great ones: a moon, a balloon, a fish,
/// and an umbrella.
fn small(bills: &mut Bills, [moon, balloon, fish, umbrella]: [Bill; 4]) {
    bills.paste(moon, 0, DARK, &sheet([0.0; 2], [0.43, 0.56]));
    bills.paste(moon, 1, YELLOW, &oval([0.0, 0.010], [0.170, 0.170], 10));
    bills.paste(moon, 2, DARK, &oval([-0.075, 0.050], [0.140, 0.140], 10));

    bills.paste(balloon, 0, CREAM, &sheet([0.0; 2], [0.43, 0.66]));
    bills.paste(balloon, 1, BLUE, &oval([0.0, 0.085], [0.165, 0.180], 10));
    bills.paste(balloon, 2, YELLOW, &oval([0.0, 0.085], [0.064, 0.178], 8));
    bills.paste(balloon, 1, RED, &sheet([0.0, -0.205], [0.085, 0.070]));
    bills.pair(
        balloon,
        2,
        DARK,
        &[
            [0.036, -0.170],
            [0.044, -0.170],
            [0.088, -0.066],
            [0.080, -0.062],
        ],
    );

    bills.paste(fish, 0, CREAM, &sheet([0.0; 2], [0.43, 0.40]));
    bills.paste(fish, 1, BLUE, &oval([0.030, 0.0], [0.130, 0.078], 10));
    bills.paste(
        fish,
        2,
        BLUE,
        &[
            [-0.080, 0.0],
            [-0.185, 0.080],
            [-0.155, 0.0],
            [-0.185, -0.080],
        ],
    );
    bills.paste(fish, 2, YELLOW, &oval([0.115, 0.022], [0.016, 0.016], 6));

    bills.paste(umbrella, 0, YELLOW, &sheet([0.0; 2], [0.43, 0.46]));
    bills.paste(umbrella, 1, DARK, &sheet([0.0, -0.050], [0.018, 0.250]));
    bills.paste(umbrella, 1, DARK, &sheet([0.026, -0.170], [0.060, 0.018]));
    let gores: [(u32, Finish, [P; 6]); 2] = [
        (
            2,
            RED,
            [
                [-0.170, 0.005],
                [0.170, 0.005],
                [0.135, 0.105],
                [0.060, 0.155],
                [-0.060, 0.155],
                [-0.135, 0.105],
            ],
        ),
        (
            3,
            CREAM,
            [
                [-0.056, 0.005],
                [0.056, 0.005],
                [0.046, 0.105],
                [0.014, 0.154],
                [-0.014, 0.154],
                [-0.046, 0.105],
            ],
        ),
    ];
    for (layer, coat, gore) in gores {
        bills.paste(umbrella, layer, coat, &gore);
    }
}

/// Plinth, drum and the ledge that keeps the rain off the paper.
fn drum() -> Generator {
    firm(cut_round(
        &[
            (0.0, -0.300),
            (0.790, -0.300),
            (0.790, 0.300),
            (0.765, 0.335),
            (0.725, 0.360),
            (0.710, 0.470),
            (DRUM, 0.500),
            (DRUM, 2.640),
            (0.715, 2.665),
            (0.715, 2.710),
            (0.0, 2.710),
        ],
        SIDES,
        [0.0; 3],
        Finish::Granite,
    ))
}

/// The crown: a cornice, a dome in two swells and a bud on top.
fn crown(cast: &mut Wrought<Finish>) -> Vec<Generator> {
    let dome = cut_round(
        &[
            (0.0, 2.700),
            (0.740, 2.700),
            (0.835, 2.775),
            (0.850, 2.805),
            (0.835, 2.835),
            (0.755, 2.850),
            (0.735, 2.925),
            (0.660, 3.020),
            (0.520, 3.105),
            (0.340, 3.160),
            (0.200, 3.190),
            (0.150, 3.230),
            (0.0, 3.240),
        ],
        SIDES,
        [0.0; 3],
        Finish::CastGreen,
    );
    // A crest of cast leaves round the cornice.
    let mut leaf = Wrought::new();
    // One sheet a leaf, leaning out.
    leaf.sheet_turned(
        Finish::CastGreen,
        &[
            [-0.040, 0.0],
            [0.040, 0.0],
            [0.060, 0.065],
            [0.0, 0.150],
            [-0.060, 0.065],
        ],
        [0.800, 2.830, 0.0],
        quat_mul(quat_z(-0.45), quat_y(PI / 2.0)),
    );
    cast.round(&leaf, 24, 0.0);
    vec![dome, bud([0.0, 3.225, 0.0], 0.200, Coat::Gilt)]
}

fn build_tree() -> Generator {
    let mut bills = Bills(Wrought::new());
    // Two great bills hang high with small ones under them, two low with small
    // ones over them: none lies on another.
    let on = |quarter: f32, y: f32| Bill {
        turn: PI + PI / 2.0 * quarter,
        y,
    };
    violin(&mut bills, on(0.0, 1.920));
    lion(&mut bills, on(1.0, 1.960));
    boat(&mut bills, on(2.0, 1.190));
    shoe(&mut bills, on(3.0, 1.180));
    small(
        &mut bills,
        [
            on(0.93, 0.940),
            on(2.10, 2.230),
            on(-0.06, 0.870),
            on(3.04, 2.180),
        ],
    );
    let mut parts = vec![drum()];
    parts.extend(crown(&mut bills.0));
    parts.push(tight(bills.0.here()));
    assemble(parts)
}
