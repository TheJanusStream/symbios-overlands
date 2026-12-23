//! The tilt: the cloth over a covered wagon, and what each world makes of it.
//!
//! One swept half pipe over five hoops, sagging a little between them and
//! raised at both ends, bored thin so its ends are open. It is the largest
//! thing a wagon shows, so the theme's own colours and its figure are on it:
//! cloth in two colours over every other bay, stripes along it, a band along
//! the hem, and in a world of steam a copper barrel instead of cloth.

use std::f32::consts::PI;

use bevy::math::{Quat, Vec3};

use crate::pds::generator::Generator;
use crate::pds::texture::SovereignMaterialSettings;
use crate::pds::types::Fp;
use crate::seeded_defaults::ThemeArchetype::{self, *};
use crate::seeded_defaults::WearTier;

use super::super::super::craftwork::land_loads::{FUR, PUMPKIN, RED, STRAW, YOLK, pane};
use super::super::super::craftwork::{
    Coat, Grain, UPRIGHT, Work, along, device, faced, flag, land_loads, stock,
};
use super::bed::Flank;
use super::{Fit, half_pipe};

/// How many bays there are between the hoops.
const BAYS: usize = 4;
/// How far the cloth sags in the middle of a bay, over its radius.
const SAG: f32 = 0.040;
/// How far paint stands off the cloth (m).
const PAINTED: f32 = 0.0045;

/// How a world paints its tilt.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Pattern {
    /// One colour, with a band along the hem.
    Hem,
    /// Every other bay in the second colour.
    Parti,
    /// Three stripes from end to end.
    Stripes,
}

/// What a theme's tilt is made of and painted with.
#[derive(Clone, Copy, Debug)]
struct Cloth {
    ground: [f32; 3],
    /// Metal, for a tilt that is beaten rather than sewn.
    metal: bool,
    second: Coat,
    /// What its figure is painted in, if it has one.
    figure: Option<Coat>,
    pattern: Pattern,
}

const CREAM: [f32; 3] = [0.80, 0.73, 0.57];

impl Cloth {
    fn of(style: ThemeArchetype, f: &Fit) -> Self {
        let own = Coat::new(f.c.canvas.base_color.0, 0.9);
        let wheel = f.p.wheel;
        let plain = Self {
            ground: own.rgb(),
            metal: false,
            second: wheel.clear_of(own, FUR),
            figure: Some(wheel.clear_of(own, RED)),
            pattern: Pattern::Hem,
        };
        match style {
            Medieval => Self {
                ground: CREAM,
                pattern: Pattern::Parti,
                ..plain
            },
            Nordic => Self {
                ground: CREAM,
                second: Coat::new([0.46, 0.08, 0.05], 0.95),
                figure: None,
                pattern: Pattern::Stripes,
                ..plain
            },
            // Night over a wagon, and the moon on it.
            Fantasy => Self {
                ground: [0.065, 0.085, 0.24],
                second: Coat::new([0.72, 0.50, 0.20], 0.45),
                figure: Some(Coat::new([0.90, 0.80, 0.50], 0.6)),
                ..plain
            },
            // A reed mat.
            Mesoamerican => Self {
                ground: [0.62, 0.45, 0.19],
                second: Coat::new([0.02, 0.33, 0.33], 0.8),
                figure: Some(Coat::new([0.52, 0.06, 0.04], 0.8)),
                ..plain
            },
            // Whatever was found.
            PostApoc => Self {
                ground: [0.20, 0.235, 0.16],
                second: Coat::new([0.09, 0.22, 0.42], 0.7),
                figure: None,
                pattern: Pattern::Parti,
                ..plain
            },
            // An old topsail, tarred.
            Pirate => Self {
                ground: [0.065, 0.060, 0.062],
                second: Coat::new([0.46, 0.06, 0.05], 0.9),
                figure: Some(stock::LIME),
                pattern: Pattern::Hem,
                ..plain
            },
            Steampunk => Self {
                ground: [0.62, 0.27, 0.13],
                metal: true,
                second: stock::BRASS,
                figure: Some(stock::BRASS),
                ..plain
            },
            _ => Self {
                ground: [0.86, 0.80, 0.66],
                ..plain
            },
        }
    }
}

/// The tilt as every part of its dress reads it.
pub(super) struct Tilt {
    /// Its after and forward ends, and the height of its hem (m).
    a: f32,
    f: f32,
    hem: f32,
    /// The rise of the hem at both ends (m).
    sheer: f32,
    r: f32,
    /// How much higher than half as wide it is.
    pub(super) sy: f32,
}

impl Tilt {
    pub(super) fn new(f: &Fit, fl: &Flank, front: f32) -> Self {
        let plan = f.plan;
        let r = fl.half(fl.h) + 0.012 * f.k;
        let rise = plan.height * 1.45 - plan.datum_height() - fl.h;
        Self {
            a: plan.bed_z().0 + plan.length * 0.012,
            f: front,
            hem: fl.h,
            sheer: plan.length * 0.030,
            r,
            sy: (rise / plan.half_w() / 1.02).max(0.6) * plan.half_w() * 1.02 / r,
        }
    }

    fn end(t: f32) -> f32 {
        (2.0 * t - 1.0).powi(4)
    }

    /// The middle of the hem's chord and the radius at the share `t` from its
    /// after end to its forward one.
    fn ring(&self, t: f32) -> (Vec3, f32) {
        let e = Self::end(t);
        let sag = SAG * (PI * BAYS as f32 * t).sin().powi(2);
        (
            Vec3::new(
                0.0,
                self.hem + self.sheer * e,
                self.a + (self.f - self.a) * t,
            ),
            self.r * (1.0 + 0.10 * e - sag),
        )
    }

    /// The point at the angle `turn` over the hem (0 is the near side's hem,
    /// a half turn the far one's), `off` outside the cloth, and the way the
    /// cloth looks there.
    pub(super) fn at(&self, t: f32, turn: f32, off: f32) -> (Vec3, Vec3) {
        let (mid, r) = self.ring(t);
        let (s, c) = turn.sin_cos();
        let out = Vec3::new(c, s / self.sy, 0.0).normalize();
        (
            mid + Vec3::new(c * r, s * r * self.sy, 0.0) + out * off,
            out,
        )
    }

    /// The run of the pipe between two shares, `proud` times as wide.
    fn run(&self, from: f32, to: f32, n: usize, proud: f32) -> Vec<([f32; 3], f32)> {
        (0..=n)
            .map(|i| {
                let (mid, r) = self.ring(from + (to - from) * i as f32 / n as f32);
                (mid.to_array(), r * proud)
            })
            .collect()
    }

    /// The hoop at `t`, `off` outside the cloth, in `n` stretches, from the
    /// angle `from` to `to`.
    fn arc(&self, t: f32, off: f32, n: usize, [from, to]: [f32; 2]) -> Vec<Vec3> {
        (0..=n)
            .map(|i| self.at(t, from + (to - from) * i as f32 / n as f32, off).0)
            .collect()
    }
}

/// `m` in another colour, laid as cloth is or beaten as metal is.
fn sewn(m: &SovereignMaterialSettings, rgb: [f32; 3], metal: bool) -> SovereignMaterialSettings {
    let mut m = m.clone();
    m.base_color.0 = rgb;
    if metal {
        m.metallic = Fp(0.55);
        m.roughness = Fp(0.38);
        return Grain::None.over(m, 1.0, 0.0);
    }
    Grain::Cloth.over(m, 5.0, 0.0)
}

/// Draw it, painted and laced down.
pub(super) fn pitch(
    kids: &mut Vec<Generator>,
    w: &mut Work,
    f: &Fit,
    flanks: &[Flank; 2],
    front: f32,
) -> Tilt {
    let (k, p) = (f.k, f.p);
    let tilt = Tilt::new(f, &flanks[1], front);
    let cloth = Cloth::of(f.kit.style, f);
    let ground = sewn(&f.c.canvas, cloth.ground, cloth.metal);
    let second = {
        let m: SovereignMaterialSettings = cloth.second.into();
        sewn(&m, cloth.second.rgb(), cloth.metal)
    };
    let whole = [0.0, 0.5];
    let pipe = |from: f32, to: f32, n: usize, proud: f32, cut, m: &_| {
        half_pipe(&tilt.run(from, to, n, proud), tilt.sy, 0.95, cut, m)
    };
    kids.push(pipe(0.0, 1.0, 2 * BAYS, 1.0, whole, &ground));
    let bay = 1.0 / BAYS as f32;
    match cloth.pattern {
        Pattern::Hem => {
            for cut in [[0.0, 0.052], [0.448, 0.5]] {
                kids.push(pipe(0.0, 1.0, 2 * BAYS, 1.010, cut, &second));
            }
        }
        Pattern::Parti => {
            for i in [0, 2] {
                let from = i as f32 * bay;
                kids.push(pipe(from, from + bay, 2, 1.010, whole, &second));
            }
        }
        Pattern::Stripes => {
            for middle in [0.085f32, 0.25, 0.415] {
                let cut = [middle - 0.030, middle + 0.030];
                kids.push(pipe(0.0, 1.0, 2 * BAYS, 1.010, cut, &second));
            }
        }
    }
    // The hoops, seen from within and framing both mouths.
    for i in 0..=BAYS {
        let ends = i == 0 || i == BAYS;
        let n = if ends { 12 } else { 6 };
        let thick = if ends { 0.026 } else { 0.018 };
        let arc = tilt.arc(i as f32 * bay, -0.024 * k, n, [0.0, PI]);
        for s in arc.windows(2) {
            let lap = (s[1] - s[0]) * 0.06;
            w.strip(
                p.ash,
                [s[0] - lap, s[1] + lap],
                [0.030 * k, thick * k],
                (s[0] + s[1]) * 0.5 - tilt.ring(i as f32 * bay).0,
            );
        }
    }
    // The rope along the hem, and the lacing down to the rail.
    for (fl, turn) in [(&flanks[1], 0.0f32), (&flanks[0], PI)] {
        let on = |t: f32| tilt.at(t, turn, 0.004 * k).0;
        let run: Vec<Vec3> = (0..=8).map(|i| on(i as f32 / 8.0)).collect();
        w.line(stock::HEMP, &run, 0.009 * k);
        const N: usize = 12;
        let zig: Vec<Vec3> = (0..=N)
            .map(|i| {
                let t = 0.03 + 0.94 * i as f32 / N as f32;
                let up = on(t);
                if i % 2 == 0 {
                    up
                } else {
                    fl.at(up.z, fl.top(up.z) - 0.078 * k, 0.010 * k)
                }
            })
            .collect();
        w.line(stock::HEMP, &zig, 0.0055 * k);
        for at in zig.iter().skip(1).step_by(2) {
            w.block_turned(
                stock::IRON,
                [0.018 * k, 0.014 * k, 0.030 * k],
                at.to_array(),
                faced(Vec3::Y, fl.out()),
            );
        }
    }
    curtains(
        w,
        f,
        &tilt,
        Coat::new(cloth.ground, 0.9).shade(if cloth.metal { 0.5 } else { 0.86 }),
    );
    if let Some(coat) = cloth.figure {
        figure(w, f, &tilt, coat);
    }
    trimmings(w, f, &tilt, cloth.second);
    if f.w != WearTier::Pristine {
        mended(w, f, &tilt);
    }
    tilt
}

/// The curtains of the after mouth, drawn aside and tied.
fn curtains(w: &mut Work, f: &Fit, tilt: &Tilt, coat: Coat) {
    let k = f.k;
    let (mid, r) = tilt.ring(0.0);
    let z = mid.z + 0.020 * k;
    for s in [-1.0f32, 1.0] {
        let p = |x: f32, y: f32| Vec3::new(s * x * r, mid.y + y * r * tilt.sy, z);
        let mut rim = vec![p(0.60, -0.02), p(0.94, -0.02)];
        rim.extend((0..=6).map(|i| {
            let a = 0.05 + 1.47 * i as f32 / 6.0;
            p(0.955 * a.cos(), 0.955 * a.sin())
        }));
        rim.extend([p(0.30, 0.78), p(0.52, 0.50), p(0.70, 0.30)]);
        pane(w, coat, &rim, Vec3::Y, Vec3::NEG_Z);
        w.block(
            f.p.wheel,
            [0.27 * r, 0.020 * k, 0.018 * k],
            p(0.82, 0.30).to_array(),
        );
    }
}

/// Her world's figure on both sides of the cloth, amid the second bay from
/// astern, which is the one the chase camera sees most of.
fn figure(w: &mut Work, f: &Fit, tilt: &Tilt, coat: Coat) {
    let long = tilt.f - tilt.a;
    let t = 0.375;
    let half = (long / BAYS as f32 * 0.46).min(0.23 * f.k);
    let tall = tilt.r * tilt.sy;
    for (side, turn) in [(1.0f32, 0.0f32), (-1.0, PI)] {
        let on = |[across, up]: [f32; 2]| {
            let angle = 0.72 + up / tall;
            let turn = if side > 0.0 { angle } else { turn - angle };
            tilt.at(t - side * across / long, turn, PAINTED)
        };
        w.put(
            &device::laid(f.kit.mood(), coat, half, on),
            Vec3::ZERO,
            Quat::IDENTITY,
        );
    }
}

/// A flat drawing that looks along +Z, set on the cloth.
fn set(w: &mut Work, tilt: &Tilt, what: &Work, t: f32, turn: f32, off: f32) {
    let (at, out) = tilt.at(t, turn, off);
    w.put(what, at, super::bed::shown(out));
}

/// What each world sews, nails or paints onto its tilt.
fn trimmings(w: &mut Work, f: &Fit, tilt: &Tilt, second: Coat) {
    let k = f.k;
    let bands = |w: &mut Work, coat: Coat, wide: f32, ts: &[f32]| {
        for t in ts {
            let arc = tilt.arc(*t, 0.004 * k, 12, [0.02, PI - 0.02]);
            let mid = tilt.ring(*t).0;
            for (i, s) in arc.windows(2).enumerate() {
                let lap = (s[1] - s[0]) * 0.03;
                w.strip(
                    coat,
                    [s[0] - lap, s[1] + lap],
                    [wide, (0.012 + 0.002 * (i % 2) as f32) * k],
                    (s[0] + s[1]) * 0.5 - mid,
                );
            }
        }
    };
    let dags = |w: &mut Work, coat: Coat, n: usize, deep: f32| {
        let step = (tilt.f - tilt.a) / n as f32;
        let mut dag = Work::new();
        dag.sheet(
            coat,
            &[
                [0.0, -deep],
                [step * 0.5, 0.0],
                [step * 0.5, 0.012 * k],
                [-step * 0.5, 0.012 * k],
                [-step * 0.5, 0.0],
            ],
            0.0,
        );
        for turn in [0.0, PI] {
            for i in 0..n {
                let t = (i as f32 + 0.5) / n as f32;
                let (at, _) = tilt.at(t, turn, 0.014 * k);
                w.put(&dag, at, super::bed::shown(Vec3::X * turn.cos()));
            }
        }
    };
    match f.kit.style {
        Medieval => {
            dags(w, second, 16, 0.075 * k);
            pennon(w, f, tilt, second);
        }
        Nordic => {
            beasts(w, f, tilt, 0.0, -1.0);
            beasts(w, f, tilt, 1.0, 1.0);
        }
        Fantasy => {
            let mut star = Work::new();
            for turn in [0.0, PI / 2.0] {
                let r = 0.040 * k;
                let long = [[-0.17 * r, 0.0], [0.0, -r], [0.17 * r, 0.0], [0.0, r]];
                let long: Vec<[f32; 2]> = long
                    .iter()
                    .map(|&[x, y]| {
                        let (s, c) = f32::sin_cos(turn);
                        [x * c - y * s, x * s + y * c]
                    })
                    .collect();
                star.sheet(second, &long, 0.0);
            }
            // Clear of the moon, which has the second bay to itself.
            for (t, a) in [
                (0.06, 0.62),
                (0.12, 1.12),
                (0.19, 0.42),
                (0.20, 0.86),
                (0.55, 0.50),
                (0.58, 1.05),
                (0.66, 0.74),
                (0.72, 0.40),
                (0.79, 1.12),
                (0.84, 0.62),
                (0.93, 0.92),
                (0.35, 1.30),
            ] {
                // Small and flat: they lie deeper than the wide figures.
                set(w, tilt, &star, t, a, PAINTED - 0.0015);
                set(w, tilt, &star, t, PI - a, PAINTED - 0.0015);
            }
            bands(w, second, 0.034 * k, &[0.0, 1.0]);
            for (t, ahead) in [(0.0, -1.0), (1.0, 1.0)] {
                curl(w, f, tilt, t, ahead, second);
            }
        }
        Mesoamerican => {
            bands(w, second, 0.050 * k, &[0.25, 0.75]);
            bands(w, RED, 0.060 * k, &[0.0]);
            feathers(w, f, tilt);
        }
        PostApoc => {
            // Corrugated iron over the third bay, and a road sign.
            let rust = Coat::new([0.34, 0.15, 0.07], 0.85);
            for i in 0..11 {
                let turn = 0.42 + 2.30 * i as f32 / 10.0;
                let [a, b] = [0.70, 0.965].map(|t| tilt.at(t, turn, 0.010 * k));
                w.strip(
                    if i % 4 == 1 { stock::IRON } else { rust },
                    [a.0, b.0],
                    [0.128 * k, (0.012 + 0.010 * (i % 2) as f32) * k],
                    a.1,
                );
            }
            sign(w, f, tilt);
        }
        Pirate => {
            bands(w, second, 0.055 * k, &[0.0, 1.0]);
            pennon(w, f, tilt, stock::LIME);
        }
        Steampunk => {
            bands(w, stock::BRASS, 0.052 * k, &[0.0, 0.25, 0.5, 0.75, 1.0]);
            let mut port = Work::new();
            port.drum(
                stock::BRASS,
                [0.088 * k, 0.026 * k],
                [0.0; 3],
                along(Vec3::Z),
                0.0,
            )
            .drum(
                stock::SHADE,
                [0.066 * k, 0.034 * k],
                [0.0; 3],
                along(Vec3::Z),
                0.0,
            )
            .block(stock::BRASS, [0.012 * k, 0.130 * k, 0.040 * k], [0.0; 3])
            .block(stock::BRASS, [0.130 * k, 0.012 * k, 0.038 * k], [0.0; 3]);
            for t in [0.625, 0.125] {
                for a in [0.72, PI - 0.72] {
                    set(w, tilt, &port, t, a, 0.004 * k);
                }
            }
            stovepipe(w, f, tilt);
        }
        _ => {
            dags(w, second, 20, 0.042 * k);
            let hen = land_loads::hen(PUMPKIN.shade(0.55));
            let (top, _) = tilt.at(0.62, PI / 2.0, -0.008 * k);
            w.put(&hen.scaled(1.25 * k), top, Quat::from_rotation_y(0.9));
        }
    }
}

/// A little pennon on a staff at the front hoop.
fn pennon(w: &mut Work, f: &Fit, tilt: &Tilt, coat: Coat) {
    let k = f.k;
    let (top, _) = tilt.at(1.0, PI / 2.0, 0.0);
    let high = (0.26 * k).min(f.headroom(top.y));
    if high < 0.12 * k {
        return;
    }
    let head = top + Vec3::Y * high;
    w.line(f.p.ash, &[top - Vec3::Y * 0.03 * k, head], 0.009 * k)
        .drum(
            stock::BRASS,
            [0.015 * k, 0.022 * k],
            head.to_array(),
            UPRIGHT,
            0.4,
        );
    let fly = flag::streaming(coat, [0.34 * k, 0.11 * k], 0.12, 5);
    w.put(&fly, head - Vec3::Y * 0.066 * k, Quat::IDENTITY);
}

/// Two bargeboards that cross over a mouth and end in beasts' heads.
fn beasts(w: &mut Work, f: &Fit, tilt: &Tilt, t: f32, ahead: f32) {
    let k = f.k;
    let (top, _) = tilt.at(t, PI / 2.0, 0.0);
    let over = (0.17 * k).min(f.headroom(top.y));
    for s in [-1.0f32, 1.0] {
        let z = ahead * (0.020 + 0.010 * s) * k;
        let turn = |a: f32| if s > 0.0 { a } else { PI - a };
        let mut run: Vec<Vec3> = [0.02f32, 0.32, 0.64, 0.96, 1.24]
            .map(|a| tilt.at(t, turn(a), 0.010 * k).0 + Vec3::Z * z)
            .to_vec();
        run.push(top + Vec3::new(-s * 0.055 * k, over * 0.42, z));
        run.push(top + Vec3::new(-s * 0.120 * k, over * 0.72, z));
        for (i, pair) in run.windows(2).enumerate() {
            let lap = (pair[1] - pair[0]) * 0.05;
            w.strip(
                f.p.ash,
                [pair[0] - lap, pair[1] + lap],
                [0.056 * k, (0.026 + 0.002 * (i % 2) as f32) * k],
                Vec3::Z,
            );
        }
        // The head: two jaws, an eye and a crest.
        let neck = run[6];
        let way = Vec3::new(-s, 0.0, 0.0);
        w.strip(
            f.p.wheel,
            [neck, neck + way * 0.085 * k + Vec3::Y * over * 0.12],
            [0.030 * k, 0.026 * k],
            Vec3::Z,
        )
        .strip(
            f.p.wheel,
            [neck, neck + way * 0.070 * k - Vec3::Y * 0.034 * k],
            [0.020 * k, 0.026 * k],
            Vec3::Z,
        )
        .strip(
            f.p.wheel,
            [
                neck - way * 0.012 * k,
                neck - way * 0.040 * k + Vec3::Y * over * 0.20,
            ],
            [0.026 * k, 0.020 * k],
            Vec3::Z,
        )
        .drum(
            f.p.gilt,
            [0.009 * k, 0.034 * k],
            (neck + way * 0.018 * k + Vec3::Y * 0.004 * k).to_array(),
            along(Vec3::Z),
            0.0,
        );
    }
}

/// A gilt fern curl standing over a mouth.
fn curl(w: &mut Work, f: &Fit, tilt: &Tilt, t: f32, ahead: f32, coat: Coat) {
    let k = f.k;
    let (top, _) = tilt.at(t, PI / 2.0, 0.0);
    let r = (0.075 * k).min(f.headroom(top.y) * 0.42);
    let eye = top + Vec3::new(0.0, r * 1.15, ahead * r * 0.4);
    let mut run = vec![top - Vec3::Y * 0.02 * k];
    run.extend((0..9).map(|i| {
        let a = -2.2 + i as f32 * 0.74;
        eye + Vec3::new(0.0, a.sin(), ahead * a.cos()) * r * (1.0 - 0.09 * i as f32)
    }));
    for (i, s) in run.windows(2).enumerate() {
        let way = s[1] - s[0];
        w.strip(
            coat,
            [s[0], s[1] + way * 0.14],
            [
                (0.030 - 0.0022 * i as f32) * k,
                (0.020 + 0.002 * (i % 2) as f32) * k,
            ],
            way.cross(Vec3::X),
        );
    }
}

/// A crest of feathers round the forward mouth.
fn feathers(w: &mut Work, f: &Fit, tilt: &Tilt) {
    let k = f.k;
    let teal = Coat::new([0.02, 0.33, 0.33], 0.8);
    let (top, _) = tilt.at(1.0, PI / 2.0, 0.0);
    let long = (0.21 * k).min(f.headroom(top.y));
    const N: usize = 17;
    let blade = |coat: Coat, by: f32| {
        let mut one = Work::new();
        let l = long * by;
        let half = 0.036 * k;
        one.sheet(
            coat,
            &[
                [-half * 0.4, -0.02 * k],
                [half * 0.4, -0.02 * k],
                [half, l * 0.62],
                [half * 0.55, l * 0.92],
                [0.0, l],
                [-half * 0.55, l * 0.92],
                [-half, l * 0.62],
            ],
            0.0,
        )
        .sheet(
            YOLK,
            &[
                [-half * 0.5, l * 0.62],
                [half * 0.5, l * 0.62],
                [0.0, l * 0.88],
            ],
            0.004,
        )
        .sheet(
            YOLK,
            &[
                [-half * 0.5, l * 0.62],
                [half * 0.5, l * 0.62],
                [0.0, l * 0.88],
            ],
            -0.004,
        );
        one
    };
    let kinds = [blade(teal, 1.0), blade(RED, 0.82)];
    for i in 0..N {
        let turn = 0.16 + (PI - 0.32) * i as f32 / (N - 1) as f32;
        let (at, out) = tilt.at(1.0, turn, 0.0);
        let lean = (out + Vec3::Z * 0.28).normalize();
        let q = faced(lean, Vec3::Z);
        let z = 0.004 * (i % 2) as f32;
        w.set(&kinds[i % 2], (at + Vec3::Z * z * k).to_array(), q);
    }
    let arc = tilt.arc(1.0, 0.006 * k, 12, [0.02, PI - 0.02]);
    for s in arc.windows(2) {
        w.strip(
            RED,
            [s[0], s[1]],
            [0.050 * k, 0.026 * k],
            (s[0] + s[1]) * 0.5 - tilt.ring(1.0).0,
        );
    }
}

/// A road sign that patches the near side: a yellow lozenge with a bend in
/// the road on it.
fn sign(w: &mut Work, f: &Fit, tilt: &Tilt) {
    let k = f.k;
    let mut one = Work::new();
    let r = 0.19 * k;
    one.sheet(
        stock::SHADE,
        &[[0.0, -r], [r, 0.0], [0.0, r], [-r, 0.0]],
        0.0,
    )
    .sheet(
        YOLK,
        &[
            [0.0, -r * 0.9],
            [r * 0.9, 0.0],
            [0.0, r * 0.9],
            [-r * 0.9, 0.0],
        ],
        0.004,
    )
    // The bend, and the head of its arrow.
    .strap(
        stock::SHADE,
        &[
            [-r * 0.16, -r * 0.48],
            [-r * 0.16, -r * 0.05],
            [r * 0.12, r * 0.18],
        ],
        [r * 0.16; 2],
        0.010,
        0.006,
    )
    .sheet(
        stock::SHADE,
        &[
            [r * 0.02, r * 0.40],
            [r * 0.12, r * 0.02],
            [r * 0.38, r * 0.40],
        ],
        0.012,
    );
    for x in [-0.6f32, 0.6] {
        one.drum(
            stock::IRON,
            [0.012 * k, 0.014 * k],
            [x * r, 0.0, 0.004],
            along(Vec3::Z),
            0.0,
        );
    }
    for a in [0.80, PI - 0.80] {
        set(w, tilt, &one, 0.375, a, 0.016 * k);
    }
}

/// A stovepipe with a hat, through the copper.
fn stovepipe(w: &mut Work, f: &Fit, tilt: &Tilt) {
    let k = f.k;
    let (foot, _) = tilt.at(0.80, 1.12, -0.020 * k);
    let (top, _) = tilt.at(1.0, PI / 2.0, 0.0);
    let head = (foot.y + 0.42 * k).min(top.y + f.headroom(top.y) - 0.05 * k);
    let up = Vec3::new(foot.x, head, foot.z);
    let round = UPRIGHT;
    w.line(stock::IRON, &[foot, up], 0.036 * k)
        .drum(
            stock::BRASS,
            [0.052 * k, 0.026 * k],
            (foot + Vec3::Y * 0.040 * k).to_array(),
            round,
            0.3,
        )
        .drum(
            stock::BRASS,
            [0.040 * k, 0.016 * k],
            foot.lerp(up, 0.6).to_array(),
            round,
            0.0,
        )
        .drum(
            stock::IRON,
            [0.066 * k, 0.040 * k],
            (up + Vec3::Y * 0.018 * k).to_array(),
            round,
            0.75,
        );
}

/// Patches of old cloth, one a wear step.
fn mended(w: &mut Work, f: &Fit, tilt: &Tilt) {
    let k = f.k;
    let n = if f.w == WearTier::Battered { 4 } else { 2 };
    let spots = [(0.62f32, 0.62f32), (0.86, 1.05), (0.18, 2.35), (0.66, 2.0)];
    for (i, (t, a)) in spots.into_iter().take(n).enumerate() {
        let coat = [f.p.patch, STRAW][i % 2];
        let mut one = Work::new();
        let (x, y) = (0.085 * k, 0.070 * k);
        one.sheet(
            coat,
            &[[-x, -y], [x, -y * 0.9], [x * 0.94, y], [-x, y * 0.92]],
            0.0,
        );
        for e in [-1.0f32, 1.0] {
            one.block(
                stock::HEMP,
                [x * 1.7, 0.006 * k, 0.020 * k],
                [0.0, e * y * 0.82, -0.007 * k],
            );
        }
        set(w, tilt, &one, t, a, 0.006 * k);
    }
}
