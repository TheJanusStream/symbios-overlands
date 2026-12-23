//! What a wagon wears: the ornament painted on her sides and her ends in her
//! own world's hand, and the ladder of secondary masses by ornateness and
//! wear.
//!
//! - **every tier**: a painted panel between every two standards, her world's
//!   figure on the tailboard;
//! - **Ornate**: a water cask on the near side in iron straps (cart,
//!   buckboard), and gilding instead of white lead;
//! - **Worn**: a pale replacement board on the near side;
//! - **Battered**: a spare wheel hung on the tailboard (cart, hearse). The
//!   buckboard has no tailboard to hang one on.
//!
//! Worn and Battered both carry the Worn mass, as the roadster's ladder does.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use bevy::math::{Quat, Vec3};

use crate::catalogue::items::steampunk::wrought::{P, leaf, moved, whip};
use crate::seeded_defaults::ThemeArchetype::*;
use crate::seeded_defaults::{OrnatenessTier, WearTier};

use super::super::super::craftwork::land_loads as goods;
use super::super::super::craftwork::{Coat, UPRIGHT, Work, along, device, load, stock};
use super::bed::{Flank, shown};
use super::running_gear::{WAGON_WHEEL, spare};
use super::{FRONT_WHEEL, Fit, NEAR};

/// A point's mirror image across the upright.
fn mirrored(path: &[P]) -> Vec<P> {
    path.iter().map(|&[x, y]| [-x, y]).collect()
}

fn poly(w: &mut Work, coat: Coat, points: &[P], z: f32) {
    let n = points.len();
    let area: f32 = (0..n)
        .map(|i| {
            let ([a, b], [c, d]) = (points[i], points[(i + 1) % n]);
            a * d - c * b
        })
        .sum();
    let mut points = points.to_vec();
    if area < 0.0 {
        points.reverse();
    }
    w.sheet(coat, &points, z);
}

/// The ornament of one panel `[hl, hh]` half across and half high, about its
/// middle and looking along +Z, in her world's own hand.
pub(super) fn panel(f: &Fit, [hl, hh]: [f32; 2]) -> Work {
    let (p, k) = (f.p, f.k);
    let (a, b) = (p.trim, p.gilt.clear_of(p.paint, stock::LIME));
    let mut w = Work::new();
    // A line round it, which is what makes it a panel.
    let edge = |w: &mut Work, coat: Coat, thick: f32| {
        for e in [-1.0f32, 1.0] {
            w.block(
                coat,
                [hl * 2.0, thick, 0.006],
                [0.0, e * (hh - thick * 0.5), 0.0],
            )
            .block(
                coat,
                [thick, hh * 2.0 - thick, 0.008],
                [e * (hl - thick * 0.5), 0.0, 0.0],
            );
        }
    };
    let deep = 0.010;
    match f.kit.style {
        // Lozenges, each with its heart.
        Medieval => {
            let n = 3;
            let s = hl / n as f32;
            for i in 0..n {
                let x = (2 * i + 1) as f32 * s - hl;
                let r = |by: f32| {
                    [
                        [x, -hh * by],
                        [x + s * by, 0.0],
                        [x, hh * by],
                        [x - s * by, 0.0],
                    ]
                };
                poly(&mut w, a, &r(0.98), 0.0);
                poly(&mut w, b, &r(0.44), 0.004);
            }
        }
        // A worm that winds from end to end and bites on nothing.
        Nordic => {
            edge(&mut w, a, 0.014 * k);
            const N: usize = 18;
            let run = |phase: f32| -> Vec<P> {
                (0..=N)
                    .map(|i| {
                        let t = i as f32 / N as f32;
                        [
                            (t * 2.0 - 1.0) * hl * 0.86,
                            hh * 0.52 * (t * TAU * 1.5 + phase).sin(),
                        ]
                    })
                    .collect()
            };
            w.strap(b, &run(0.0), [0.030 * k; 2], deep, 0.001).strap(
                a,
                &run(PI),
                [0.024 * k; 2],
                deep,
                0.004,
            );
        }
        // Two ferns from the middle, and a leaf between them.
        Fantasy | GothicHorror => {
            edge(&mut w, a, 0.010 * k);
            let long = hl * 1.30;
            let fern = whip([hl * 0.06, -hh * 0.62], 0.34, long, [0.55, 5.2, 2.6], 11);
            for path in [fern.clone(), mirrored(&fern)] {
                w.strap(b, &path, [0.026 * k, 0.012 * k], deep, 0.002);
            }
            for (x, turn) in [(0.26f32, 1.25f32), (0.44, 1.05)] {
                let one = moved(&leaf(hh * 0.80, hh * 0.34, 0.0), turn, [hl * x, -hh * 0.46]);
                poly(&mut w, a, &one, 0.003);
                poly(&mut w, a, &mirrored(&one), 0.003);
            }
            let bud = moved(
                &leaf(hh * 1.25, hh * 0.46, 0.0),
                FRAC_PI_2,
                [0.0, -hh * 0.66],
            );
            poly(&mut w, b, &bud, 0.004);
        }
        // The stepped fret.
        Mesoamerican => {
            let teal = Coat::new([0.02, 0.33, 0.33], 0.8);
            w.block(
                goods::YOLK,
                [hl * 2.0, hh * 0.20, 0.006],
                [0.0, hh * 0.90, 0.0],
            )
            .block(
                goods::YOLK,
                [hl * 2.0, hh * 0.20, 0.006],
                [0.0, -hh * 0.90, 0.0],
            );
            let s = hl / 2.0;
            for i in 0..2 {
                let x = (2 * i + 1) as f32 * s - hl;
                let coat = [goods::RED, teal][i];
                for (j, wide) in [0.94f32, 0.62, 0.30].into_iter().enumerate() {
                    let y = -hh * 0.80 + hh * 0.42 * (j as f32 + 0.5);
                    w.block(coat, [s * 2.0 * wide, hh * 0.42, 0.008], [x, y, 0.0]);
                }
                w.block(
                    goods::YOLK,
                    [s * 0.34, hh * 0.30, 0.012],
                    [x, -hh * 0.52, 0.0],
                );
            }
        }
        // Waves, one after the other.
        Pirate => {
            edge(&mut w, b, 0.012 * k);
            let n = 3;
            let s = hl * 1.7 / n as f32;
            for i in 0..n {
                let x = (i as f32 - 1.5) * s;
                let wave = whip([x, -hh * 0.60], 0.10, s * 1.75, [0.9, 5.6, 2.2], 10);
                w.strap(
                    a,
                    &wave,
                    [0.030 * k, 0.012 * k],
                    deep,
                    0.002 + 0.003 * i as f32,
                );
            }
            w.block(a, [hl * 1.8, 0.022 * k, 0.008], [0.0, -hh * 0.64, 0.001]);
        }
        // Three plates off three other machines.
        PostApoc => {
            let rust = Coat::new([0.34, 0.15, 0.07], 0.85);
            let coats = [rust, Coat::new([0.09, 0.22, 0.42], 0.7), p.trim];
            for (i, coat) in coats.into_iter().enumerate() {
                let x = (i as f32 - 1.0) * hl * 0.66;
                let turn = [0.05f32, -0.04, 0.07][i];
                w.block_turned(
                    coat,
                    [
                        hl * 0.70,
                        hh * [1.70, 1.45, 1.80][i],
                        0.008 + 0.004 * i as f32,
                    ],
                    [x, 0.0, 0.0],
                    super::super::super::craftwork::fp4(Quat::from_rotation_z(turn)),
                );
                for e in [-1.0f32, 1.0] {
                    for g in [-1.0f32, 1.0] {
                        let at = [x + e * hl * 0.26, g * hh * 0.58, 0.008];
                        w.drum(stock::IRON, [0.009 * k, 0.012], at, along(Vec3::Z), 0.0);
                    }
                }
            }
        }
        // A riveted brass frame and a pressure gauge.
        Steampunk => {
            edge(&mut w, stock::BRASS, 0.024 * k);
            for i in 0..7 {
                let x = (i as f32 / 6.0 * 2.0 - 1.0) * (hl - 0.012 * k);
                for e in [-1.0f32, 1.0] {
                    let at = [x, e * (hh - 0.012 * k), 0.005];
                    w.drum(p.paint, [0.006 * k, 0.010], at, along(Vec3::Z), 0.0);
                }
            }
            let r = hh * 0.56;
            w.coin(stock::BRASS, [r, 0.026], [0.0; 3])
                .coin(stock::LIME, [r * 0.80, 0.034], [0.0; 3])
                .bar(
                    stock::SHADE,
                    [-r * 0.12, -r * 0.16, 0.019],
                    [r * 0.38, r * 0.50, 0.019],
                    0.007,
                );
            for e in [-1.0f32, 1.0] {
                w.rod(
                    stock::BRASS,
                    [e * r * 0.9, 0.0, 0.004],
                    [e * (hl - 0.02 * k), 0.0, 0.004],
                    0.011 * k,
                    0.0,
                );
            }
        }
        // A plain line, and two ears of corn that lean together.
        _ => {
            edge(&mut w, b, 0.010 * k);
            let ear = |s: f32| {
                let mut one = Work::new();
                let stalk = [[s * hl * 0.72, -hh * 0.62], [s * hl * 0.10, hh * 0.50]];
                one.strap(a, &stalk, [0.014 * k; 2], deep, 0.002);
                for i in 0..4 {
                    let t = 0.46 + 0.16 * i as f32;
                    let from = [0, 1].map(|j| stalk[0][j] + (stalk[1][j] - stalk[0][j]) * t);
                    for turn in [0.5f32, -0.5] {
                        let way =
                            (stalk[1][1] - stalk[0][1]).atan2(stalk[1][0] - stalk[0][0]) + turn;
                        poly(
                            &mut one,
                            a,
                            &moved(&leaf(hh * 0.52, hh * 0.22, 0.0), way, from),
                            0.004,
                        );
                    }
                }
                one
            };
            for s in [-1.0f32, 1.0] {
                w.put(&ear(s), Vec3::Z * 0.003 * s, Quat::IDENTITY);
            }
        }
    }
    w
}

/// Panels on both flanks, one between every two of the shares `standards`.
pub(super) fn panels(w: &mut Work, f: &Fit, flanks: &[Flank; 2], standards: &[f32]) {
    let k = f.k;
    for (j, pair) in standards.windows(2).enumerate() {
        for fl in flanks {
            let [z0, z1] = [pair[0], pair[1]].map(|t| fl.a + (fl.f - fl.a) * t);
            let hl = (z1 - z0) * 0.5 - 0.034 * k;
            let hh = fl.h * 0.5 - 0.034 * k;
            if hl <= 0.02 * k || hh <= 0.02 * k {
                continue;
            }
            let mid = (z0 + z1) * 0.5;
            let at = fl.at(mid, fl.h * 0.5, 0.004);
            // The Worn mass: one panel is a new board that nobody has had
            // the time to paint.
            if f.w != WearTier::Pristine && fl.s == NEAR && j == 1 {
                let mut new = Work::new();
                new.block(f.p.patch, [hl * 2.0, hh * 1.1, 0.014], [0.0; 3]);
                for e in [-1.0f32, 1.0] {
                    for g in [-1.0f32, 1.0] {
                        let at = [e * hl * 0.9, g * hh * 0.36, 0.0];
                        new.drum(stock::IRON, [0.008 * k, 0.022], at, along(Vec3::Z), 0.0);
                    }
                }
                w.put(&new, at, fl.shown());
            } else {
                w.put(&panel(f, [hl, hh]), at, fl.shown());
            }
        }
    }
}

/// Her world's figure amid the board at `at` that looks `out`, `half` across,
/// between two scrolls that fill it out to `wide` half across.
pub(super) fn crest(w: &mut Work, f: &Fit, at: Vec3, out: Vec3, half: f32, wide: f32) {
    let (p, k) = (f.p, f.k);
    let coat = p.gilt.clear_of(p.paint, stock::LIME);
    let turn = shown(out);
    w.put(
        &device::figure(f.kit.mood(), coat, half),
        at + out * 0.004,
        turn,
    );
    let room = wide - half * 1.25;
    if room < 0.05 * k {
        return;
    }
    let mut scroll = Work::new();
    let path = whip(
        [wide * 0.98, -half * 0.75],
        PI - 0.30,
        room * 1.75,
        [-0.9, -5.0, 2.4],
        10,
    );
    for path in [path.clone(), mirrored(&path)] {
        scroll.strap(p.trim, &path, [0.024 * k, 0.010 * k], 0.010, 0.0);
    }
    w.put(&scroll, at + out * 0.004, turn);
}

/// The Ornate cask on the near side, in two iron straps off the rail.
pub(super) fn cask(w: &mut Work, f: &Fit, fl: &Flank, z: f32) {
    if f.o != OrnatenessTier::Ornate {
        return;
    }
    let k = f.k;
    let kit = load::Kit {
        wood: f.p.ash,
        pale: f.p.patch,
        dark: stock::IRON,
        cloth: stock::LIME,
    };
    let r = 0.070 * 1.25 * k;
    let at = fl.at(z, fl.h * 0.46, r * 0.96);
    let long = 0.10 * 1.25 * k;
    let lying = Quat::from_rotation_x(FRAC_PI_2);
    w.put(
        &load::barrel(&kit).scaled(1.25 * k),
        at - Vec3::Z * long,
        lying,
    );
    for e in [-0.5f32, 0.5] {
        let z = z + e * long;
        let run = [
            fl.at(z, fl.h * 0.95, 0.0),
            at + Vec3::new(fl.s * r * 0.55, r * 0.92, e * long),
            at + Vec3::new(fl.s * r * 1.02, 0.0, e * long),
            at + Vec3::new(fl.s * r * 0.40, -r * 0.96, e * long),
            fl.at(z, fl.h * 0.06, 0.0),
        ];
        for s in run.windows(2) {
            w.strip(
                stock::IRON,
                [s[0], s[1]],
                [0.022 * k, 0.010 * k],
                (s[0] + s[1]) * 0.5 - at,
            );
        }
    }
    // Its spigot, and the tin mug on it.
    let tap = at + Vec3::new(0.0, -r * 0.5, -long + 0.012 * k);
    w.line(stock::BRASS, &[tap, tap - Vec3::Z * 0.063 * k], 0.010 * k)
        .drum(
            stock::BRASS,
            [0.022 * k, 0.040 * k],
            (tap + Vec3::new(0.0, -0.026, -0.058) * k).to_array(),
            UPRIGHT,
            0.0,
        );
}

/// The Battered spare: a front wheel hung flat against the tailboard, and
/// the rope that holds it.
pub(super) fn spare_on_tail(w: &mut Work, f: &Fit, h: f32) -> bool {
    if f.w != WearTier::Battered {
        return false;
    }
    let (l, k) = (f.plan.length, f.k);
    let r = f.plan.wheel_r * FRONT_WHEEL;
    let at = Vec3::new(0.0, h * 0.5 + r * 0.1, f.plan.bed_z().0 - l * 0.024);
    w.put(&spare(f, r, WAGON_WHEEL), at, Quat::from_rotation_y(PI));
    for s in [-1.0f32, 1.0] {
        let run = [
            at + Vec3::new(s * r * 0.40, r * 0.80, -0.030 * k),
            at + Vec3::new(s * r * 0.46, r * 0.62, l * 0.030),
        ];
        w.line(stock::HEMP, &run, 0.010 * k);
    }
    true
}
