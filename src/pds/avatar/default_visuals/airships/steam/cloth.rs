//! What is painted on the steam dirigible's striped envelope, and the net
//! her spar hangs from.
//!
//! Four worlds build her, and each has a great roundel on either flank
//! ([`World`]): a clock that has stopped at ten past ten, a star in the loop
//! of a lasso, a cog between hazard stripes, a rose window with bats that
//! have just left it. Any other theme borrows the nearest.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use bevy::math::Vec3;

use crate::seeded_defaults::avatar::mood::Mood;
use crate::seeded_defaults::{ThemeArchetype, WearTier};

use super::super::super::craftwork::{Coat, Work, stock};
use super::super::HullPlan;
use super::super::canvas::{Brush, Canvas, ngon};
use super::super::kit::SkyKit;
use super::{ROPE_DEG, ROPE_X};

const fn cloth(rgb: [f32; 3]) -> Coat {
    Coat::new(rgb, 0.75)
}

const CREAM: Coat = cloth([0.86, 0.76, 0.56]);
const INK: Coat = cloth([0.035, 0.030, 0.035]);
const BRASS: Coat = cloth([0.70, 0.43, 0.11]);
const OXBLOOD: Coat = cloth([0.36, 0.035, 0.03]);
const AMBER: Coat = cloth([0.88, 0.50, 0.04]);
const SLATE: Coat = cloth([0.10, 0.13, 0.15]);
const BLUE: Coat = cloth([0.03, 0.10, 0.34]);
const RUBY: Coat = cloth([0.50, 0.02, 0.05]);
const PLUM: Coat = cloth([0.20, 0.04, 0.20]);
const TEAL: Coat = cloth([0.02, 0.22, 0.24]);

/// Whose workshop she comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum World {
    Clockwork,
    Range,
    Works,
    Rose,
}

impl World {
    pub(super) fn of(kit: &SkyKit) -> Self {
        match (kit.style, kit.mood) {
            (ThemeArchetype::WildWest, _) => Self::Range,
            (_, Mood::Steam | Mood::Regal | Mood::Neon) => Self::Clockwork,
            (_, Mood::Agrarian | Mood::Grubby | Mood::Martial) => Self::Range,
            (_, Mood::Working | Mood::Buccaneer) => Self::Works,
            (_, Mood::Sepulchral | Mood::NorseFey | Mood::Historic | Mood::Coastal) => Self::Rose,
        }
    }

    /// A strong colour and a light one, for what is hung about her.
    pub(super) fn pair(self) -> [Coat; 2] {
        match self {
            Self::Clockwork => [TEAL, BRASS],
            Self::Range => [OXBLOOD, CREAM],
            Self::Works => [SLATE, AMBER],
            Self::Rose => [PLUM, BRASS],
        }
    }
}

/// A brush on her flank to `side`, looking `up` degrees over the horizon, at
/// the share `x` of the skin: a figure's Y up.
fn flank(canvas: &Canvas, x: f32, side: f32, up: f32) -> Brush<'_> {
    let run = x * canvas.length();
    let (s, c) = up.to_radians().sin_cos();
    let turn = canvas.facing(run, Vec3::new(side * c, s, 0.0));
    Brush {
        canvas,
        patch: canvas.patch([turn, run], Vec3::Y),
    }
}

/// Everything painted on her envelope.
pub(super) fn paint(canvas: &Canvas, kit: &SkyKit, wear: WearTier) -> Vec<Work> {
    let [b, other] = [1.0f32, -1.0].map(|side| flank(canvas, 0.46, side, 15.0));
    match World::of(kit) {
        World::Clockwork => clock(&b),
        World::Range => star(&b, -1.0),
        World::Works => cog(&b),
        World::Rose => {
            rose(&b);
            for (x, up, size, tilt) in [
                (0.27, 30.0, 0.095, 0.25),
                (0.20, 8.0, 0.070, -0.2),
                (0.66, 34.0, 0.080, -0.3),
            ] {
                bat(&flank(canvas, x, 1.0, up), size, tilt);
            }
        }
    }
    let mut works = canvas.hang_twice(&b.patch, canvas, &other.patch, 1);
    for side in [-1.0, 1.0] {
        patches(canvas, side, wear);
    }
    let mut mended = Work::new();
    canvas.hang(&mut mended);
    works.push(mended);
    works
}

/// The ground of a roundel: its rim and its face.
fn roundel(b: &Brush, [rim, face]: [Coat; 2]) {
    b.fill(rim, &ngon(20, 0.285, 0.0, [0.0; 2]), 0);
    b.fill(face, &ngon(20, 0.255, 0.0, [0.0; 2]), 1);
}

/// A hand or a stroke from `[r0, r1]` out along the angle `a`.
fn stroke(b: &Brush, coat: Coat, a: f32, [r0, r1]: [f32; 2], [t0, t1]: [f32; 2]) {
    let (s, c) = a.sin_cos();
    let at = |r: f32, t: f32| [r * c - t * s, r * s + t * c];
    b.fill(coat, &[at(r0, -t0), at(r1, -t1), at(r1, t1), at(r0, t0)], 2);
}

fn clock(b: &Brush) {
    roundel(b, [BRASS, CREAM]);
    for i in 0..12 {
        let a = TAU * i as f32 / 12.0;
        let (from, wide) = if i % 3 == 0 {
            (0.178, 0.013)
        } else {
            (0.202, 0.0065)
        };
        stroke(b, INK, a, [from, 0.236], [wide, wide]);
    }
    let hour = FRAC_PI_2 + TAU * 1.83 / 12.0;
    let minute = FRAC_PI_2 - TAU * 2.0 / 12.0;
    stroke(b, INK, hour, [-0.030, 0.105], [0.013, 0.007]);
    stroke(b, INK, minute, [-0.045, 0.165], [0.010, 0.004]);
    b.fill(OXBLOOD, &ngon(8, 0.022, 0.0, [0.0; 2]), 3);
    // The little seconds dial.
    b.fill(BRASS, &ngon(10, 0.046, 0.0, [0.0, -0.100]), 2);
    b.fill(CREAM, &ngon(10, 0.036, 0.0, [0.0, -0.100]), 3);
}

/// A star in a lasso's loop, the rope's end flying aft.
fn star(b: &Brush, ahead: f32) {
    b.fill(OXBLOOD, &ngon(18, 0.262, 0.0, [0.0; 2]), 0);
    b.star([CREAM, AMBER], [5, 1], [0.205, 0.088], [0.0; 2]);
    b.fill(OXBLOOD, &ngon(10, 0.034, 0.0, [0.0; 2]), 2);
    let mut rope: Vec<[f32; 3]> = (0..=20)
        .map(|i| {
            let a = -PI * 0.35 + TAU * i as f32 / 20.0;
            let r = 0.268 + 0.006 * (a * 5.0).sin();
            [-ahead * r * a.cos(), r * a.sin(), 0.026]
        })
        .collect();
    b.ribbon(CREAM, &rope, 1);
    rope = (0..=12)
        .map(|i| {
            let t = i as f32 / 12.0;
            [
                -ahead * (0.13 + 0.80 * t),
                -0.235 + 0.10 * t + 0.050 * (t * 9.0).sin() * (0.4 + t),
                0.026 - 0.008 * t,
            ]
        })
        .collect();
    b.ribbon(CREAM, &rope, 1);
    // The honda, where the loop runs.
    b.fill(AMBER, &ngon(8, 0.026, 0.0, [-ahead * 0.125, -0.236]), 2);
}

/// A cog on slate between two rows of hazard stripes.
fn cog(b: &Brush) {
    for s in [-1.0f32, 1.0] {
        let [x0, x1] = [s * 0.30, s * 0.62];
        b.oblong(AMBER, [x0.min(x1), -0.085], [x0.max(x1), 0.085], 0);
        for i in 0..4 {
            let x = x0.min(x1) + 0.012 + 0.080 * i as f32;
            let slant = 0.034;
            b.fill(
                INK,
                &[
                    [x - 0.0, -0.085],
                    [x + 0.036, -0.085],
                    [x + 0.036 + slant, 0.085],
                    [x + slant, 0.085],
                ],
                1,
            );
        }
    }
    roundel(b, [AMBER, SLATE]);
    b.figure(Mood::Steam, AMBER, 0.195, [0.0; 2], 2);
}

/// A rose window: eight lights round an eye, in dark tracery.
fn rose(b: &Brush) {
    roundel(b, [BRASS, INK]);
    for i in 0..8 {
        let a = TAU * i as f32 / 8.0 + FRAC_PI_2;
        let (s, c) = a.sin_cos();
        let at = |r: f32, t: f32| [r * c - t * s, r * s + t * c];
        let light = [
            at(0.075, 0.0),
            at(0.120, -0.034),
            at(0.180, -0.055),
            at(0.225, -0.030),
            at(0.236, 0.0),
            at(0.225, 0.030),
            at(0.180, 0.055),
            at(0.120, 0.034),
        ];
        b.fill([RUBY, BLUE][i % 2], &light, 2);
        b.fill(AMBER, &ngon(6, 0.020, a, at(0.185, 0.0)), 3);
    }
    b.fill(AMBER, &ngon(8, 0.056, 0.0, [0.0; 2]), 2);
    b.fill(RUBY, &ngon(8, 0.030, 0.0, [0.0; 2]), 3);
}

/// A bat, `half` from its middle to a wing's tip.
fn bat(b: &Brush, half: f32, tilt: f32) {
    let (s, c) = tilt.sin_cos();
    let at = |x: f32, y: f32| [half * (x * c - y * s), half * (x * s + y * c)];
    b.fill(
        INK,
        &[
            at(0.0, -0.34),
            at(0.15, -0.05),
            at(0.13, 0.20),
            at(-0.13, 0.20),
            at(-0.15, -0.05),
        ],
        0,
    );
    for e in [-1.0f32, 1.0] {
        b.fill(
            INK,
            &[at(e * 0.03, 0.18), at(e * 0.13, 0.17), at(e * 0.13, 0.36)],
            0,
        );
        b.fill(
            INK,
            &[
                at(e * 0.08, 0.16),
                at(e * 0.09, -0.10),
                at(e * 0.36, 0.02),
                at(e * 0.50, 0.36),
            ],
            0,
        );
        b.fill(
            INK,
            &[
                at(e * 0.50, 0.36),
                at(e * 0.36, 0.02),
                at(e * 0.60, -0.14),
                at(e * 0.72, 0.10),
            ],
            0,
        );
        b.fill(
            INK,
            &[at(e * 0.50, 0.36), at(e * 0.70, 0.08), at(e * 1.0, -0.06)],
            0,
        );
    }
}

fn patches(canvas: &Canvas, side: f32, wear: WearTier) {
    let sewn: &[(f32, f32, f32)] = match (wear, side > 0.0) {
        (WearTier::Pristine, _) => &[],
        (WearTier::Worn, true) => &[(0.30, -12.0, 0.2)],
        (WearTier::Worn, false) => &[(0.70, 20.0, -0.2)],
        (WearTier::Battered, true) => {
            &[(0.30, -12.0, 0.2), (0.72, 26.0, -0.25), (0.62, -18.0, 0.1)]
        }
        (WearTier::Battered, false) => &[(0.70, 20.0, -0.2), (0.33, 48.0, 0.3)],
    };
    for (i, &(x, up, askew)) in sewn.iter().enumerate() {
        let coat = [OXBLOOD, BRASS, SLATE][i % 3];
        flank(canvas, x, side, up).patch([coat, CREAM], [0.066, 0.052], askew);
    }
}

/// Her net: a hoop of rope over the envelope at every fan of ropes, and a
/// rope along each flank that they are seized to.
pub(super) fn net(w: &mut Work, canvas: &Canvas, plan: &HullPlan) {
    let k = canvas.k();
    let share = |x: f32| canvas.run_at(|p| plan.z(x) - p.z);
    let (low, high) = (ROPE_DEG.to_radians(), PI - ROPE_DEG.to_radians());
    let ways = [low, high].map(|a| Vec3::new(a.cos(), a.sin(), 0.0));
    for x in ROPE_X {
        let run = share(x);
        let [from, to] = ways.map(|way| canvas.facing(run, way));
        canvas.rope(w, stock::HEMP, [[from, run], [to, run]], 20, 0.0050 * k);
    }
    for way in ways {
        let runs = [share(ROPE_X[0]), share(ROPE_X[6])];
        let turns = runs.map(|r| canvas.facing(r, way));
        canvas.rope(
            w,
            stock::HEMP,
            [[turns[0], runs[0]], [turns[1], runs[1]]],
            16,
            0.0070 * k,
        );
    }
}
