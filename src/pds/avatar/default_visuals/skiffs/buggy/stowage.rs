//! What a buggy has on the roof, who sits beside the driver, and what hangs
//! on her side: the goods of her errand.
//!
//! The roof is a deck between the tops of her two hoops - over the canopy,
//! where she wears one - and what is on it is lashed down to her roof bars.

use std::f32::consts::{FRAC_PI_2, PI};

use bevy::math::{Quat, Vec3};

use crate::pds::generator::Generator;
use crate::seeded_defaults::BuggyVariant;

use super::super::super::common::quat_xyzw;
use super::super::super::craftwork::land_loads::{self as goods, FUR, LEAF, RED, YOLK};
use super::super::super::craftwork::{Coat, Work, flag, fp4, load, stock};
use super::cockpit::seat_at;
use super::dressing::CANOPY_RISE;
use super::errand::BuggyErrand;
use super::{Fit, NEAR, TUBE, sweep};

const FOAM: Coat = Coat::new([0.12, 0.42, 0.44], 0.50);
const OLIVE: Coat = Coat::new([0.20, 0.23, 0.10], 0.90);
const OCHRE: Coat = Coat::new([0.62, 0.38, 0.10], 0.90);

fn kit(fit: &Fit) -> load::Kit {
    load::Kit {
        wood: OCHRE.shade(0.7),
        pale: fit.p.bright,
        dark: stock::SHADE,
        cloth: stock::LIME,
    }
}

/// The roof as a deck: its middle, and the turn that lays it along the bars,
/// which drop a little to the front.
#[derive(Clone, Copy, Debug)]
struct Roof {
    at: Vec3,
    turn: Quat,
    /// Half its length and half its width (m).
    half: [f32; 2],
}

impl Roof {
    fn of(fit: &Fit) -> Self {
        let f = fit.f;
        let run = Vec3::new(0.0, f.rake_y - f.top_y, f.rake_z - f.main_z);
        let up = if f.plan.variant == BuggyVariant::Beach {
            CANOPY_RISE * f.top_x * 1.08 + 0.012 * f.l
        } else {
            TUBE * f.l
        };
        Self {
            at: Vec3::new(
                0.0,
                (f.rake_y + f.top_y) / 2.0 + up,
                (f.rake_z + f.main_z) / 2.0,
            ),
            turn: Quat::from_rotation_arc(Vec3::Z, run.normalize()),
            half: [run.length() / 2.0, f.top_x],
        }
    }

    /// The point `[x, y, z]` over the deck's middle.
    fn on(&self, x: f32, y: f32, z: f32) -> Vec3 {
        self.at + self.turn * Vec3::new(x, y, z)
    }
}

/// The deck itself: battens along the bars, and over a canopy the two
/// bearers and their feet that carry them clear of the cloth.
fn deck(w: &mut Work, fit: &Fit, roof: &Roof) {
    let l = fit.f.l;
    let coat = fit.p.alloy;
    let [hz, hx] = roof.half;
    let v = |x: f32, y: f32, z: f32| roof.on(x, y, z).to_array();
    if fit.f.plan.variant == BuggyVariant::Beach {
        let drop = CANOPY_RISE * fit.f.top_x * 1.08 + 0.012 * l;
        for z in [-0.72f32, 0.72] {
            let z = z * hz;
            let path = [
                roof.on(-hx, -drop, z),
                roof.on(-hx * 1.14, -drop * 0.45, z),
                roof.on(-hx * 0.90, -0.006 * l, z),
                roof.on(hx * 0.90, -0.006 * l, z),
                roof.on(hx * 1.14, -drop * 0.45, z),
                roof.on(hx, -drop, z),
            ];
            w.line(coat, &path, 0.0065 * l);
        }
    }
    let reach = if fit.f.plan.variant == BuggyVariant::Beach {
        0.86
    } else {
        1.02
    };
    for x in [-0.72f32, -0.24, 0.24, 0.72] {
        w.rod(
            coat,
            v(x * hx, -0.004 * l, -hz * reach),
            v(x * hx, -0.004 * l, hz * reach),
            0.0065 * l,
            0.0,
        );
    }
}

/// A rope over what is on the deck, from batten to batten: `points` are over
/// the deck's middle.
fn lash(w: &mut Work, fit: &Fit, roof: &Roof, coat: Coat, points: &[[f32; 3]]) {
    let run: Vec<Vec3> = points.iter().map(|&[x, y, z]| roof.on(x, y, z)).collect();
    w.line(coat, &run, 0.0035 * fit.f.l);
}

/// A surf board of `[long, wide]` lying keel up on `y = 0`, its nose along
/// +Z, at `at` and turned by `turn`.
fn board([long, wide]: [f32; 2], coat: Coat, at: Vec3, turn: Quat) -> Generator {
    const FLAT: f32 = 0.16;
    let half = wide / 2.0;
    let run: Vec<([f32; 3], f32)> = [
        (-0.50f32, 0.34f32, 0.0f32),
        (-0.42, 0.72, 0.0),
        (-0.18, 0.97, 0.0),
        (0.12, 1.0, 0.0),
        (0.34, 0.74, -0.006),
        (0.46, 0.34, -0.020),
        (0.50, 0.08, -0.028),
    ]
    .iter()
    .map(|&(t, r, y)| ([0.0, y * long, t * long], r * half))
    .collect();
    let mut node = sweep(&run, 10, [1.0, FLAT, 1.0], [0.0, 1.0], 0.0, coat.into());
    node.transform.translation.0 = (at + Vec3::Y * FLAT * half).to_array();
    node.transform.rotation = quat_xyzw(fp4(turn).0);

    node
}

/// What is painted on the bottom of a board of `[long, wide]`, and its three
/// fins, in the board's own place.
fn on_board([long, wide]: [f32; 2], band: Coat) -> Work {
    let mut w = Work::new();
    let top = wide * 0.16;
    w.block(
        band,
        [wide * 0.10, 0.004, long * 0.80],
        [0.0, top, -0.04 * long],
    );
    for (z, b) in [(0.18f32, 0.40f32), (0.23, 0.30)] {
        w.block(
            band,
            [wide * b, 0.004, long * 0.022],
            [0.0, top * 0.99, z * long],
        );
    }
    for (x, z, h) in [
        (0.0f32, -0.43f32, 0.085f32),
        (-0.25, -0.36, 0.060),
        (0.25, -0.36, 0.060),
    ] {
        // Raked: its tip stands behind its root.
        w.sheet_turned(
            stock::SHADE,
            &[[0.0, 0.0], [h, 0.0], [-h * 0.10, h], [-h * 0.36, h * 0.92]],
            [x * wide, top * 0.78, z * long],
            fp4(Quat::from_rotation_y(-FRAC_PI_2)),
        );
    }
    w
}

/// Everything of her errand.
pub(super) fn load(kids: &mut Vec<Generator>, w: &mut Work, fit: &Fit) {
    let (l, k, p) = (fit.f.l, fit.k, fit.p);
    let kit = kit(fit);
    let roof = Roof::of(fit);
    let [hz, hx] = roof.half;
    let rope = stock::HEMP;
    if fit.kit.errand != BuggyErrand::Kept {
        deck(w, fit, &roof);
    }
    let set = |w: &mut Work, what: &Work, x: f32, z: f32, turn: f32, by: f32| {
        w.put(
            &what.scaled(by * k),
            roof.on(x, -0.002, z),
            roof.turn * Quat::from_rotation_y(turn),
        );
    };
    let mut beside = Work::new();
    let mut hung: Vec<Work> = Vec::new();
    match fit.kit.errand {
        BuggyErrand::Surf => {
            for (x, z, size, coat, band, turn) in [
                (
                    -0.44f32,
                    -0.02f32,
                    [0.66 * l, 0.098 * l],
                    stock::LIME,
                    FOAM,
                    0.03f32,
                ),
                (0.46, -0.05, [0.56 * l, 0.092 * l], YOLK, RED, -0.05),
            ] {
                let at = roof.on(x * hx, 0.001, z * l);
                let turn = roof.turn * Quat::from_rotation_y(turn);
                kids.push(board(size, coat, at, turn));
                w.put(&on_board(size, band), at, turn);
            }
            for z in [-0.62f32, 0.58] {
                let y = 0.0185 * l;
                lash(
                    w,
                    fit,
                    &roof,
                    stock::SHADE,
                    &[
                        [-hx * 1.0, -0.006 * l, z * hz],
                        [-hx * 0.80, y * 0.8, z * hz],
                        [-hx * 0.44, y, z * hz],
                        [hx * 0.44, y, z * hz],
                        [hx * 0.80, y * 0.8, z * hz],
                        [hx * 1.0, -0.006 * l, z * hz],
                    ],
                );
            }
            beside
                .put(&goods::dog(FUR), Vec3::ZERO, Quat::IDENTITY)
                .put(&goods::goggles(p.bright), Vec3::ZERO, Quat::IDENTITY);
            // Its scarf, out behind.
            beside.put(
                &flag::streaming(RED, [0.150, 0.040], 0.7, 3),
                Vec3::new(0.022, 0.152, -0.028),
                Quat::from_rotation_y(0.2),
            );
            beside = beside.scaled(1.35);
            hung.push(towel(FOAM, stock::LIME));
            hung.push(towel(YOLK, RED));
        }
        BuggyErrand::Camping => {
            let wide = 1.7 * hx / k;
            set(
                w,
                &goods::roll(OCHRE, stock::SHADE, wide, 0.074),
                0.0,
                -hz * 0.62,
                0.0,
                1.0,
            );
            set(
                w,
                &goods::roll(OLIVE, stock::SHADE, wide * 0.86, 0.056),
                0.0,
                -hz * 0.02,
                0.0,
                1.0,
            );
            set(w, &load::hand_lamp(p.glass), hx * 0.62, hz * 0.42, 0.0, 1.3);
            set(w, &goods::bucket(&kit), -hx * 0.68, hz * 0.52, 0.4, 1.0);
            for x in [-0.50f32, 0.50] {
                lash(
                    w,
                    fit,
                    &roof,
                    rope,
                    &[
                        [x * hx, -0.004 * l, -hz * 0.98],
                        [x * hx, 0.120 * k, -hz * 0.86],
                        [x * hx, 0.151 * k, -hz * 0.62],
                        [x * hx, 0.115 * k, -hz * 0.02],
                        [x * hx, -0.004 * l, hz * 0.36],
                    ],
                );
            }
            beside = goods::bear(FUR.shade(0.8)).scaled(1.45);
            hung.push(goods::kettle(RED));
            hung.push(goods::pan(stock::IRON, 0.056));
        }
        BuggyErrand::Dig => {
            set(w, &goods::great_skull(), 0.0, -hz * 0.98, 0.0, 0.86);
            set(w, &goods::thigh(0.46), -hx * 0.70, -hz * 0.10, 0.12, 1.0);
            let y = 0.248 * 0.86 * k;
            lash(
                w,
                fit,
                &roof,
                rope,
                &[
                    [-hx * 1.0, -0.006 * l, -hz * 0.60],
                    [-hx * 0.42, y, -hz * 0.66],
                    [hx * 0.42, y, -hz * 0.66],
                    [hx * 1.0, -0.006 * l, -hz * 0.60],
                ],
            );
            beside = goods::egg().scaled(1.30);
            hung.push(goods::sieve(OCHRE.shade(0.7)));
            hung.push(brushes(&kit));
        }
        BuggyErrand::Picnic => {
            set(
                w,
                &goods::flamingo(0.92 * hx / k),
                0.0,
                -hz * 0.10,
                0.0,
                1.0,
            );
            for s in [-1.0f32, 1.0] {
                let r = 0.75 * 0.92 * hx;
                let y = 0.54 * 0.92 * hx + 0.004;
                lash(
                    w,
                    fit,
                    &roof,
                    rope,
                    &[
                        [s * hx * 0.24, -0.004 * l, -hz * 0.10 - r * 0.62],
                        [s * r * 0.62, y, -hz * 0.10 - r * 0.76],
                        [s * hx * 0.72, -0.004 * l, -hz * 0.10 - r * 1.28],
                    ],
                );
            }
            beside = goods::cool_box(RED).scaled(1.0);
            hung.push(goods::ball_in_net(0.070));
            hung.push(towel(YOLK, stock::LIME));
        }
        BuggyErrand::Kept => {
            beside = goods::gnome().scaled(1.12);
            hung.push(goods::dice(RED));
        }
    }
    // Beside the driver, set down in the bucket.
    let seat = seat_at(fit, -NEAR);
    w.put(
        &beside.scaled(k),
        seat + Vec3::new(0.0, -0.004, 0.044 * l),
        Quat::IDENTITY,
    );
    // The belt across whoever it is, down to the cushion's sides.
    let half = fit.f.plan.hw(fit.f.main_z) * 0.36;
    let (up, out) = (0.085 * k, 0.104 * k);
    let belt = [
        seat + Vec3::new(-half, -0.010 * l, 0.030 * l),
        seat + Vec3::new(-half * 0.7, up, 0.044 * l + out * 0.86),
        seat + Vec3::new(half * 0.7, up, 0.044 * l + out * 0.86),
        seat + Vec3::new(half, -0.010 * l, 0.030 * l),
    ];
    w.line(stock::SHADE, &belt, 0.006 * k);
    // And on her near roof bar, whatever is wanted first.
    let f = fit.f;
    if fit.kit.errand == BuggyErrand::Kept {
        // The dice hang where everybody has them.
        let at = Vec3::new(NEAR * f.top_x * 0.35, f.rake_y, f.rake_z);
        w.put(&hung[0].scaled(1.2 * k), at, Quat::from_rotation_y(PI));
    } else {
        for (i, t) in [0.34f32, 0.70].into_iter().enumerate() {
            let at = Vec3::new(f.top_x, f.top_y, f.main_z)
                .lerp(Vec3::new(f.top_x, f.rake_y, f.rake_z), t);
            for s in [NEAR, -NEAR] {
                let one = &hung[(i + usize::from(s != NEAR)) % hung.len()];
                w.put(
                    &one.scaled(1.25 * k),
                    Vec3::new(s * (at.x + 0.004 * l), at.y, at.z),
                    Quat::from_rotation_y(s * FRAC_PI_2),
                );
            }
        }
    }
}

/// A towel over the roof bar at `y = 0`, its stripes to +Z.
fn towel(cloth: Coat, band: Coat) -> Work {
    let mut w = Work::new();
    let (wide, long) = (0.120f32, 0.190f32);
    w.block(
        cloth,
        [wide, long, 0.012],
        [0.0, -long / 2.0 + 0.016, 0.022],
    )
    .block(cloth, [wide, 0.012, 0.050], [0.0, 0.028, 0.0])
    .block(
        cloth,
        [wide, long * 0.6, 0.012],
        [0.0, -long * 0.3 + 0.016, -0.022],
    );
    for y in [0.0f32, -0.050, -0.130] {
        w.block(band, [wide * 1.01, 0.018, 0.016], [0.0, y, 0.022]);
    }
    w
}

/// Three brushes and a trowel on a strap from `y = 0`.
fn brushes(kit: &load::Kit) -> Work {
    let mut w = Work::new();
    w.block(FUR, [0.130, 0.030, 0.012], [0.0, -0.016, 0.014])
        .block(FUR, [0.020, 0.050, 0.010], [0.0, 0.0, 0.006]);
    for (i, x) in [-0.045f32, -0.012, 0.022].into_iter().enumerate() {
        let h = 0.070 + 0.018 * i as f32;
        w.block(kit.wood, [0.012, h, 0.010], [x, -h / 2.0, 0.018])
            .stump(
                [STRAWY, stock::SHADE, STRAWY][i],
                [0.026, 0.036, 0.012],
                [x, -h - 0.014, 0.018],
                fp4(Quat::IDENTITY),
                0.25,
            );
    }
    w.block(LEAF, [0.012, 0.060, 0.012], [0.050, -0.030, 0.018])
        .sheet(
            stock::IRON.shade(2.6),
            &[[0.032, -0.056], [0.068, -0.056], [0.050, -0.120]],
            0.018,
        );
    w
}

const STRAWY: Coat = goods::STRAW;
