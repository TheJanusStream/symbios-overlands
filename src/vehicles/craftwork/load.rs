//! What a craft carries: each a drawing that stands on `y = 0` about its own
//! middle, at the size it has on a boat about three metres long.
//!
//! [`Kit`] holds the few colours that change with the craft; what a crate or
//! a goose is coloured stays the same on all of them. Each drawing keeps to
//! three or four coats, and shares them with the others of its errand: every
//! further coat is a draw. A Kit whose colours the craft's other drawings
//! have too costs none.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use bevy::math::{Quat, Vec3};

use super::{Coat, UPRIGHT, Work, along, faced, fp4, stock};

const STRAW: Coat = Coat::new([0.62, 0.46, 0.20], 0.95);
const APPLE: Coat = Coat::new([0.60, 0.09, 0.05], 0.55);
const CLAY: Coat = Coat::new([0.55, 0.24, 0.12], 0.90);
const LEMON: Coat = Coat::new([0.90, 0.66, 0.08], 0.55);
const LEAF: Coat = Coat::new([0.10, 0.22, 0.045], 0.85);
const NET: Coat = Coat::new([0.10, 0.22, 0.24], 0.95);
const FISH: Coat = Coat::metal([0.55, 0.62, 0.66], 0.30, 0.3);
const FUR: Coat = Coat::new([0.70, 0.36, 0.12], 0.95);
const RED: Coat = Coat::new([0.55, 0.09, 0.06], 0.90);
const BLUE: Coat = Coat::new([0.10, 0.20, 0.42], 0.90);

/// The craft's own timbers, light and dark, and her cloth.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Kit {
    pub(crate) wood: Coat,
    pub(crate) pale: Coat,
    pub(crate) dark: Coat,
    pub(crate) cloth: Coat,
}

/// A share from 0 to 1 that hops about with `i`.
fn hop(i: usize) -> f32 {
    (i as f32 * 0.618_034 + 0.31).fract()
}

/// The points of an arch of radius `r`, `high` times as tall, from the ground
/// at +X over to the ground at -X.
fn arch(r: f32, high: f32, n: usize, base: f32) -> Vec<Vec3> {
    (0..=n)
        .map(|i| {
            let a = PI * i as f32 / n as f32;
            Vec3::new(r * a.cos(), base + r * high * a.sin(), 0.0)
        })
        .collect()
}

fn bars(w: &mut Work, coat: Coat, path: &[Vec3], thick: f32) {
    for pair in path.windows(2) {
        w.bar(coat, pair[0].to_array(), pair[1].to_array(), thick);
    }
}

/// A crate of apples.
pub(crate) fn crate_of_fruit(kit: &Kit) -> Work {
    let [w, h, d] = [0.19f32, 0.10f32, 0.14f32];
    let mut c = Work::new();
    for y in [h * 0.22, h * 0.64] {
        for e in [-1.0f32, 1.0] {
            c.block(kit.pale, [w, h * 0.32, 0.008], [0.0, y, e * d / 2.0])
                .block(kit.pale, [0.008, h * 0.32, d], [e * w / 2.0, y, 0.0]);
        }
    }
    for a in [-1.0f32, 1.0] {
        for b in [-1.0f32, 1.0] {
            let at = [a * (w / 2.0 - 0.008), h * 0.47, b * (d / 2.0 - 0.008)];
            c.block(kit.dark, [0.014, h * 0.94, 0.014], at);
        }
    }
    c.block(
        kit.dark,
        [w - 0.004, 0.016, d - 0.004],
        [0.0, h * 0.62, 0.0],
    );
    let mut apple = Work::new();
    apple.drum(APPLE, [0.022, 0.026], [0.0, 0.010, 0.0], UPRIGHT, 0.34);
    for i in 0..4 {
        for j in 0..3 {
            let lean = Quat::from_rotation_x(0.8 * (hop(i * 3 + j) - 0.5));
            let up = 0.006 * ((i + j) % 2) as f32;
            let at = Vec3::new(
                (i as f32 - 1.5) * w * 0.225,
                h * 0.66 + up,
                (j as f32 - 1.0) * d * 0.29,
            );
            c.put(&apple, at, lean);
        }
    }
    c
}

/// A barrel, standing.
pub(crate) fn barrel(kit: &Kit) -> Work {
    let [r, h] = [0.070f32, 0.20f32];
    let mut w = Work::new();
    w.drum(kit.wood, [r, h / 2.0], [0.0, h * 0.75, 0.0], UPRIGHT, 0.18)
        .drum(
            kit.wood,
            [r, h / 2.0],
            [0.0, h * 0.25, 0.0],
            fp4(Quat::from_rotation_x(PI)),
            0.18,
        )
        .drum(kit.pale, [r * 0.70, 0.006], [0.0, h, 0.0], UPRIGHT, 0.0);
    for (y, by) in [(0.12, 0.93), (0.36, 1.03), (0.64, 1.03), (0.88, 0.93)] {
        w.drum(
            kit.dark,
            [r * by, h * 0.06],
            [0.0, y * h, 0.0],
            UPRIGHT,
            0.0,
        );
    }
    w
}

/// A round basket with its handle.
fn basket(r: f32, h: f32) -> Work {
    let mut w = Work::new();
    let down = fp4(Quat::from_rotation_x(PI));
    w.drum(STRAW, [r, h], [0.0, h / 2.0, 0.0], down, 0.22)
        .drum(STRAW, [r * 1.06, 0.014], [0.0, h, 0.0], UPRIGHT, 0.0)
        .drum(
            stock::SHADE,
            [r * 0.90, 0.006],
            [0.0, h + 0.006, 0.0],
            UPRIGHT,
            0.0,
        );
    bars(&mut w, STRAW, &arch(r, 1.0, 5, h), 0.010);
    w
}

/// A basket of linen.
pub(crate) fn linen() -> Work {
    let mut w = basket(0.080, 0.070);
    for (i, coat) in [stock::LIME, BLUE, stock::LIME].into_iter().enumerate() {
        let turn = fp4(Quat::from_rotation_y(i as f32 * 1.1) * Quat::from_rotation_x(0.16));
        let at = [0.018 * (i as f32 - 1.0), 0.082 + 0.012 * i as f32, 0.0];
        w.block_turned(coat, [0.090, 0.022, 0.070], at, turn);
    }
    w
}

/// A goose that looks out of a basket.
pub(crate) fn goose() -> Work {
    let white = stock::LIME;
    let mut w = basket(0.085, 0.075);
    w.drum(
        white,
        [0.055, 0.12],
        [0.0, 0.105, 0.0],
        fp4(Quat::from_rotation_x(FRAC_PI_2 + 0.15)),
        0.45,
    );
    let neck = [
        Vec3::new(0.0, 0.110, 0.045),
        Vec3::new(0.0, 0.175, 0.072),
        Vec3::new(0.0, 0.208, 0.076),
    ];
    w.line(white, &neck, 0.015)
        .drum(
            white,
            [0.020, 0.040],
            [0.0, 0.212, 0.090],
            fp4(Quat::from_rotation_x(FRAC_PI_2)),
            0.3,
        )
        .block(APPLE, [0.014, 0.010, 0.034], [0.0, 0.208, 0.118])
        .stump(
            white,
            [0.050, 0.060, 0.018],
            [0.0, 0.128, -0.062],
            fp4(Quat::from_rotation_x(-0.8)),
            0.4,
        );
    w
}

/// A basket of fish, tails up.
pub(crate) fn fish() -> Work {
    let mut w = basket(0.085, 0.075);
    let mut one = Work::new();
    one.drum(FISH, [0.018, 0.090], [0.0, 0.045, 0.0], UPRIGHT, 0.55)
        .stump(
            FISH,
            [0.006, 0.040, 0.046],
            [0.0, 0.100, 0.0],
            fp4(Quat::from_rotation_x(PI)),
            0.6,
        );
    for (i, [x, z]) in [
        [-0.03, 0.02],
        [0.02, 0.035],
        [0.0, -0.035],
        [0.045, -0.01],
        [-0.04, -0.03],
    ]
    .into_iter()
    .enumerate()
    {
        let turn = Quat::from_rotation_y(i as f32 * 1.7) * Quat::from_rotation_x(0.50);
        w.put(&one, Vec3::new(x, 0.066, z), turn);
    }
    w
}

/// A lobster pot: hoops over a slatted floor, netted.
pub(crate) fn pot(kit: &Kit) -> Work {
    let [r, l] = [0.070f32, 0.20f32];
    let mut w = Work::new();
    w.block(kit.dark, [2.0 * r, 0.014, l], [0.0, 0.007, 0.0]);
    let mut hoop = Work::new();
    bars(&mut hoop, kit.pale, &arch(r, 1.15, 5, 0.008), 0.010);
    for z in [-0.5, 0.0, 0.5] {
        w.put(&hoop, Vec3::Z * z * (l - 0.010), Quat::IDENTITY);
    }
    let mut mesh = Work::new();
    bars(&mut mesh, NET, &arch(r, 1.13, 5, 0.008), 0.005);
    for z in [-0.25, 0.25] {
        w.put(&mesh, Vec3::Z * z * l, Quat::IDENTITY);
    }
    for i in 1..5 {
        let p = arch(r, 1.14, 5, 0.008)[i];
        w.block(NET, [0.005, 0.005, l], p.to_array());
    }
    w.drum(
        stock::CORK,
        [0.020, 0.056],
        [0.0, 0.094, 0.03],
        along(Vec3::X),
        0.3,
    );
    w
}

/// A drift net in a heap, its floats on it.
pub(crate) fn net() -> Work {
    let mut w = Work::new();
    for i in 0..9 {
        let a = i as f32 * 0.7;
        let r = 0.078 - 0.005 * i as f32;
        let y = 0.014 + 0.007 * i as f32;
        let p = |a: f32| Vec3::new(r * a.cos(), y, 1.3 * r * a.sin());
        w.strip(NET, [p(a), p(a + 1.3)], [0.056, 0.026], Vec3::Y);
    }
    for i in 0..7 {
        let a = i as f32 * 0.9;
        let at = [
            0.072 * a.cos(),
            0.036 + 0.009 * (i % 3) as f32,
            0.094 * a.sin(),
        ];
        w.drum(
            stock::CORK,
            [0.018, 0.028],
            at,
            along(Vec3::new(a.cos(), 0.2, -a.sin())),
            0.0,
        );
    }
    w
}

/// A sea chest with a round lid.
pub(crate) fn chest(kit: &Kit) -> Work {
    let [w, h, d] = [0.20f32, 0.085f32, 0.12f32];
    let across = along(Vec3::X);
    let mut c = Work::new();
    c.block(kit.wood, [w, h, d], [0.0, h / 2.0, 0.0]).drum(
        kit.wood,
        [d / 2.0, w],
        [0.0, h, 0.0],
        across,
        0.0,
    );
    for x in [-0.32, 0.32] {
        c.block(kit.dark, [0.016, h, d + 0.008], [x * w, h / 2.0, 0.0])
            .drum(
                kit.dark,
                [d / 2.0 + 0.004, 0.016],
                [x * w, h, 0.0],
                across,
                0.0,
            );
    }
    c.block(kit.pale, [0.030, 0.032, 0.012], [0.0, h * 0.90, d / 2.0]);
    c
}

/// A blanket rolled and strapped.
pub(crate) fn blanket(kit: &Kit) -> Work {
    let [r, l] = [0.034f32, 0.20f32];
    let across = along(Vec3::X);
    let mut w = Work::new();
    w.drum(RED, [r, l], [0.0, r, 0.0], across, 0.0);
    for x in [-0.30, 0.30] {
        w.drum(kit.cloth, [r + 0.002, 0.018], [x * l, r, 0.0], across, 0.0);
    }
    for x in [-0.12, 0.12] {
        w.drum(kit.dark, [r + 0.004, 0.009], [x * l, r, 0.0], across, 0.0);
    }
    w
}

/// A cat asleep in a ring.
pub(crate) fn cat() -> Work {
    const R: f32 = 0.050;
    let p = |i: f32| Vec3::new(R * (i * TAU / 7.0).cos(), 0.022, R * (i * TAU / 7.0).sin());
    let mut w = Work::new();
    for i in 0..6 {
        let [a, b] = [p(i as f32), p(i as f32 + 1.0)];
        let fat = 0.026 - 0.002 * (i as f32 - 2.0).abs();
        w.drum(
            FUR,
            [fat, 0.050],
            ((a + b) / 2.0).to_array(),
            along(b - a),
            0.0,
        );
    }
    let head = Vec3::new(R * 0.95, 0.034, -0.020);
    w.drum(FUR, [0.024, 0.038], head.to_array(), along(Vec3::Z), 0.25);
    for e in [-1.0f32, 1.0] {
        let ear = head + Vec3::new(e * 0.013, 0.026, 0.002);
        w.stump(FUR, [0.013, 0.020, 0.008], ear.to_array(), UPRIGHT, 0.7);
    }
    let tail = [
        Vec3::new(R * 0.9, 0.014, -0.034),
        Vec3::new(R * 0.2, 0.012, -R * 1.30),
        Vec3::new(-R * 0.6, 0.012, -R * 1.15),
    ];
    w.line(FUR, &tail, 0.009);
    w
}

/// A pot with a plant of upright leaves.
pub(crate) fn herbs(tall: f32) -> Work {
    let [r, h] = [0.046f32, 0.064f32];
    let mut w = pot_of_clay(r, h);
    let mut leaf = Work::new();
    let blade = [
        [-0.013, 0.0],
        [0.013, 0.0],
        [0.021, tall * 0.6],
        [0.0, tall],
        [-0.021, tall * 0.6],
    ];
    leaf.sheet(LEAF, &blade, 0.0);
    for i in 0..7 {
        let a = i as f32 * 2.4;
        let lean =
            Quat::from_rotation_y(FRAC_PI_2 - a) * Quat::from_rotation_x(0.15 + 0.45 * hop(i));
        w.put(
            &leaf,
            Vec3::new(r * 0.45 * a.cos(), h - 0.004, r * 0.45 * a.sin()),
            lean,
        );
    }
    w
}

fn pot_of_clay(r: f32, h: f32) -> Work {
    let mut w = Work::new();
    let down = fp4(Quat::from_rotation_x(PI));
    w.drum(CLAY, [r, h], [0.0, h / 2.0, 0.0], down, 0.25)
        .drum(CLAY, [r * 1.08, 0.014], [0.0, h - 0.004, 0.0], UPRIGHT, 0.0)
        .drum(
            stock::SHADE,
            [r * 0.92, 0.006],
            [0.0, h + 0.003, 0.0],
            UPRIGHT,
            0.0,
        );
    w
}

/// A lemon tree in a pot, `h` tall.
pub(crate) fn lemon_tree(h: f32, bark: Coat) -> Work {
    let mut w = pot_of_clay(0.068, 0.095);
    let stem = [
        Vec3::new(0.0, 0.09, 0.0),
        Vec3::new(0.012, 0.19, 0.004),
        Vec3::new(0.0, h * 0.78, 0.0),
    ];
    w.line(bark, &stem, 0.011);
    let middle = Vec3::Y * h * 0.76;
    let blade = [
        [-0.012, 0.0],
        [0.012, 0.0],
        [0.030, 0.050],
        [0.0, 0.110],
        [-0.030, 0.050],
    ];
    let leaves = [1.0, 0.62].map(|by| {
        let mut leaf = Work::new();
        leaf.sheet(LEAF.shade(by), &blade, 0.0);
        leaf
    });
    const N: usize = 34;
    let ball = |i: f32, n: f32| {
        let u = 1.0 - 2.0 * (i + 0.5) / n;
        let a = i * 2.399_963;
        let s = (1.0 - u * u).sqrt();
        Vec3::new(s * a.cos(), u, s * a.sin())
    };
    for i in 0..N {
        let out = ball(i as f32, N as f32);
        let turn = Quat::from_rotation_arc(Vec3::Y, out) * Quat::from_rotation_y(i as f32 * 1.7);
        w.put(&leaves[usize::from(i % 3 == 0)], middle + out * 0.008, turn);
    }
    for i in 0..7 {
        // Each on a leaf of its own, or it would hang in the air.
        let out = ball((i * 3 + 5) as f32, N as f32);
        let at = middle + out * 0.098;
        w.drum(
            LEMON,
            [0.017, 0.036],
            at.to_array(),
            along(out + Vec3::X * 0.4),
            0.3,
        );
    }
    w
}

/// A line of washing from `a` to `b`, blown to the side of `lee`.
pub(crate) fn washing(a: Vec3, b: Vec3, lee: f32, k: f32) -> Work {
    let line = super::ropework::slack(a, b, 0.045 * k, 4);
    let mut w = Work::new();
    w.line(stock::LIME, &line, 0.0045 * k);
    // The knots it is made fast with.
    for end in [a, b] {
        w.block(
            stock::LIME,
            [0.018 * k, 0.022 * k, 0.018 * k],
            end.to_array(),
        );
    }
    let run = Vec3::new(b.x - a.x, 0.0, b.z - a.z).normalize_or(Vec3::Z);
    let side = run.cross(Vec3::Y) * lee;
    let at = |t: f32| {
        let i = ((t * 4.0) as usize).min(3);
        line[i].lerp(line[i + 1], t * 4.0 - i as f32)
    };
    let shirt: &[[f32; 2]] = &[
        [-0.060, -0.165],
        [0.060, -0.165],
        [0.055, -0.058],
        [0.092, -0.088],
        [0.115, -0.060],
        [0.055, 0.0],
        [-0.055, 0.0],
        [-0.115, -0.060],
        [-0.092, -0.088],
        [-0.055, -0.058],
    ];
    let sheet: &[[f32; 2]] = &[
        [-0.125, -0.190],
        [0.030, -0.205],
        [0.125, -0.190],
        [0.120, 0.0],
        [-0.120, 0.0],
    ];
    let sock: &[[f32; 2]] = &[
        [-0.012, -0.105],
        [0.040, -0.110],
        [0.045, -0.092],
        [0.018, -0.075],
        [0.018, 0.0],
        [-0.018, 0.0],
    ];
    // What hangs, where along the line, and how far the wind has it. Never
    // blue, white and red side by side: that is a flag.
    type Hung<'a> = (f32, Coat, &'a [[f32; 2]], f32, f32);
    let all: [Hung; 5] = [
        (0.17, STRAW, shirt, 0.055, 0.10),
        (0.41, stock::LIME, sheet, 0.110, 0.16),
        (0.65, BLUE, shirt, 0.055, 0.12),
        (0.80, RED, sock, 0.0, 0.08),
        (0.88, RED, sock, 0.0, 0.18),
    ];
    for (t, coat, outline, peg, blown) in all {
        let from = at(t) + Vec3::Y * 0.004 * k;
        let up = (Vec3::Y - side * blown).normalize();
        let outline: Vec<[f32; 2]> = outline.iter().map(|p| p.map(|v| v * k)).collect();
        w.sheet_turned(coat, &outline, from.to_array(), faced(up, run.cross(up)));
        for x in if peg > 0.0 {
            vec![-peg, peg]
        } else {
            vec![0.0]
        } {
            w.block(
                STRAW,
                [0.009 * k, 0.030 * k, 0.012 * k],
                (at((t + x * k / a.distance(b)).clamp(0.0, 1.0)) - Vec3::Y * 0.002 * k).to_array(),
            );
        }
    }
    w
}

/// Her small lamp, stood down: the travelling craft's, not the one she burns.
pub(crate) fn hand_lamp(glass: Coat) -> Work {
    let mut w = Work::new();
    w.drum(
        stock::BRASS,
        [0.030, 0.018],
        [0.0, 0.009, 0.0],
        UPRIGHT,
        0.0,
    )
    .drum(glass, [0.021, 0.052], [0.0, 0.042, 0.0], UPRIGHT, 0.0)
    .drum(
        stock::BRASS,
        [0.030, 0.028],
        [0.0, 0.080, 0.0],
        UPRIGHT,
        0.6,
    );
    bars(&mut w, stock::SHADE, &arch(0.019, 1.6, 4, 0.078), 0.004);
    w
}
