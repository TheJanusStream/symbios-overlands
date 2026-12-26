//! What the three runabouts are finished with, drawn with the pen: the
//! boards and seams of a deck, the bulkheads that close a cockpit, the
//! pleats of a bench, the dials, the glass and the ground tackle.

use std::f32::consts::PI;

use bevy::math::{Quat, Vec3};

use super::super::super::craftwork::machine_loads::{band, dial, pane};
use super::super::super::craftwork::{Coat, Work, along, fp4, ropework, stock};
use super::super::profile::HullProfile;
use super::Fit;
use super::hull::{CHINE, DECK_CROWN, HULL_HOLLOW, inner_half_width, sole_depth};

/// Glass seen from the front of it: the sky's streaks, for a pane itself is
/// nothing that can be drawn.
pub(super) const GLINT: Coat = Coat::metal([0.62, 0.74, 0.80], 0.12, 0.25);
/// Glass that is dark from outside.
pub(super) const SMOKED: Coat = Coat::metal([0.020, 0.030, 0.045], 0.06, 0.5);

/// The spot on a crowned deck `x` off the middle at `z`, and the way the
/// deck looks there.
pub(super) fn on_deck(hull: &HullProfile, z: f32, x: f32) -> (Vec3, Vec3) {
    let at = |z: f32, x: f32| {
        let r = hull.half_beam_at(z) * 0.985;
        let s = (1.0 - (x / r).powi(2)).max(0.0).sqrt();
        Vec3::new(
            x,
            hull.sheer_z(z) - hull.loa * 0.002 + r * DECK_CROWN * s,
            z,
        )
    };
    let e = 0.004;
    let along = at(z + e, x) - at(z - e, x);
    let across = at(z, x + e) - at(z, x - e);
    (at(z, x), along.cross(across).normalize_or(Vec3::Y))
}

/// A band laid along the deck from `z0` to `z1`, `x` off its middle, in `n`
/// stretches; where the deck grows too narrow for it, it ends.
pub(super) fn deck_line(
    w: &mut Work,
    coat: Coat,
    hull: &HullProfile,
    x: f32,
    [z0, z1]: [f32; 2],
    size: [f32; 2],
    n: usize,
) {
    let mut path = Vec::new();
    for i in 0..=n {
        let z = z0 + (z1 - z0) * i as f32 / n as f32;
        if x.abs() > hull.half_beam_at(z) * 0.80 {
            break;
        }
        path.push(on_deck(hull, z, x));
    }
    band(w, coat, &path, size);
}

/// A band that follows the deck's edge at the share `s` of the half beam.
pub(super) fn margin(
    w: &mut Work,
    coat: Coat,
    hull: &HullProfile,
    s: f32,
    [z0, z1]: [f32; 2],
    size: [f32; 2],
    n: usize,
) {
    let path: Vec<(Vec3, Vec3)> = (0..=n)
        .map(|i| {
            let z = z0 + (z1 - z0) * i as f32 / n as f32;
            on_deck(hull, z, hull.half_beam_at(z) * s)
        })
        .collect();
    band(w, coat, &path, size);
}

/// A wall across the bored hull at `z`, from the sole to the deck's crown.
pub(super) fn bulkhead(w: &mut Work, coat: Coat, hull: &HullProfile, z: f32) {
    let sheer = hull.sheer_z(z);
    let r = hull.half_beam_at(z);
    let deep = sole_depth(hull) * 1.04;
    let turn = r * hull.section * CHINE;
    let mut side = vec![(inner_half_width(hull, z, deep, HULL_HOLLOW + 0.04), -deep)];
    if turn < deep {
        side.push((inner_half_width(hull, z, turn, HULL_HOLLOW + 0.04), -turn));
    }
    side.push((r * 0.95, 0.0));
    let mut outline: Vec<[f32; 2]> = side.iter().map(|&(x, y)| [x, sheer + y]).collect();
    outline.extend((1..8).map(|i| {
        let a = PI * i as f32 / 8.0;
        [
            r * 0.95 * a.cos(),
            sheer - hull.loa * 0.002 + r * 0.975 * DECK_CROWN * a.sin(),
        ]
    }));
    outline.extend(side.iter().rev().map(|&(x, y)| [-x, sheer + y]));
    w.sheet(coat, &outline, z);
}

/// Dials in the dash at `z`: `at` their places as shares of the half beam
/// and of the sole's depth over the sheer, `turn` their hands.
pub(super) fn dials(w: &mut Work, f: &Fit, z: f32, at: &[([f32; 2], f32, f32)]) {
    let r = f.hull.half_beam_at(z);
    let sheer = f.hull.sheer_z(z);
    for &([x, y], big, turn) in at {
        w.put(
            &dial(f.p.bright, big * f.k, turn),
            Vec3::new(x * r, sheer + y * sole_depth(f.hull), z - 0.006 * f.k),
            Quat::from_rotation_y(PI),
        );
    }
}

/// Spokes and a boss in the rim that `hull::steering_wheel` turns at `at`,
/// square to the same column.
pub(super) fn spokes(w: &mut Work, coat: Coat, at: [f32; 3], r: f32) {
    let c = Vec3::from(at);
    // The column runs forward and down at 45 degrees; the rim stands across.
    let up = Vec3::new(0.0, 1.0, 1.0).normalize();
    let axis = Vec3::new(0.0, 1.0, -1.0).normalize();
    for a in [0.0f32, 2.2, -2.2] {
        let way = (up * a.cos() + Vec3::X * a.sin()) * -1.0;
        w.strip(coat, [c, c + way * r * 0.92], [r * 0.18, 0.006], axis);
    }
    w.drum(coat, [r * 0.26, r * 0.24], c.to_array(), along(axis), 0.3);
}

/// One bench as `hull::bench` built it: what lies on it and leans on it
/// reads its place here.
#[derive(Clone, Copy)]
pub(super) struct Bench {
    /// The middle of the cushion's top, and half its width and depth.
    pub(super) seat: Vec3,
    pub(super) half: [f32; 2],
    /// The middle of the back, its half width, height and thickness.
    pub(super) back: Vec3,
    pub(super) back_half: f32,
    pub(super) back_size: [f32; 2],
    pub(super) lean: f32,
}

impl Bench {
    fn on_back(&self, x: f32, up: f32, out: f32) -> Vec3 {
        let [h, t] = self.back_size;
        self.back + Quat::from_rotation_x(-self.lean) * Vec3::new(x, up * h / 2.0, t / 2.0 + out)
    }

    /// The top of its back, `x` off the middle.
    pub(super) fn crest(&self, x: f32) -> Vec3 {
        let [h, t] = self.back_size;
        self.back
            + Quat::from_rotation_x(-self.lean) * Vec3::new(x, h / 2.0, 0.0)
            + Vec3::Y * t * 0.1
    }

    /// Pleats on its cushion and its back, `rolls` of them, in turn of the
    /// one hide and the other, and a piped edge on top.
    pub(super) fn pleat(&self, w: &mut Work, hides: [Coat; 2], piping: Coat, rolls: usize) {
        let wide = self.half[0].min(self.back_half) * 1.86;
        let step = wide / rolls as f32;
        let r = step * 0.52;
        for i in 0..rolls {
            let x = step * (i as f32 - (rolls as f32 - 1.0) / 2.0);
            let coat = hides[usize::from(i % 2 == 1)];
            // Sunk to a third of a roll: a pleat, not a sausage.
            let sink = r * 0.62;
            w.rod(
                coat,
                (self.seat + Vec3::new(x, -sink, -self.half[1] * 0.60)).to_array(),
                (self.seat + Vec3::new(x, -sink, self.half[1] * 1.02)).to_array(),
                r,
                0.0,
            )
            .rod(
                coat,
                self.on_back(x, -0.70, -sink).to_array(),
                self.on_back(x, 0.90, -sink).to_array(),
                r,
                0.0,
            );
        }
        let edge = self.back_half * 0.985;
        let up = self.back_size[1] * 0.20;
        w.rod(
            piping,
            (self.crest(-edge)).to_array(),
            (self.crest(edge)).to_array(),
            up,
            0.0,
        );
    }
}

/// Boards on the sole from `za` to `zf`: the seams between them.
pub(super) fn sole_seams(w: &mut Work, f: &Fit, (za, zf): (f32, f32), sole_y: f32) {
    let r = f.hull.half_beam_at(za) * CHINE * 0.80;
    for i in 0..5 {
        let x = r * (i as f32 - 2.0) * 0.42;
        w.block(
            stock::SHADE,
            [0.007 * f.k, 0.006, (zf - za) * 0.985],
            [x, sole_y + 0.001, (za + zf) / 2.0],
        );
    }
}

/// A padded roll on the shell's edge round the cockpit, and across its after
/// end where `across` says so.
pub(super) fn coaming(
    w: &mut Work,
    coat: Coat,
    f: &Fit,
    (za, zf): (f32, f32),
    r: f32,
    across: bool,
) {
    let hull = f.hull;
    let wall = (1.0 + HULL_HOLLOW) / 2.0 - 0.02;
    let n = 5;
    for side in [-1.0f32, 1.0] {
        let run: Vec<Vec3> = (0..=n)
            .map(|i| {
                let z = za + (zf - za) * i as f32 / n as f32;
                Vec3::new(
                    side * hull.half_beam_at(z) * wall,
                    hull.sheer_z(z) + r * 0.35,
                    z,
                )
            })
            .collect();
        w.line(coat, &run, r);
    }
    if across {
        let run: Vec<Vec3> = (0..=6)
            .map(|i| {
                let x = hull.half_beam_at(za) * wall * (i as f32 / 3.0 - 1.0);
                on_deck(hull, za, x).0 + Vec3::Y * r * 0.2
            })
            .collect();
        w.line(coat, &run, r);
    }
}

/// The surface the windscreen's frame is bent round, by the share `x` of its
/// half width and `t` of its height.
pub(super) fn screen_at(
    hull: &HullProfile,
    [z, height, rake, reach]: [f32; 4],
) -> impl Fn(f32, f32) -> Vec3 {
    let hb = hull.half_beam_at(z) * reach;
    let dy = hull.sheer_z(z);
    let bent = move |s: f32| {
        // The frame's own points: forward in the middle, aft at the ends.
        if s < 0.55 {
            0.15 - 0.50 * (s / 0.55)
        } else {
            -0.35 - 0.65 * ((s - 0.55) / 0.42).min(1.0)
        }
    };
    let hull = *hull;
    move |x: f32, t: f32| {
        let s = x.abs();
        let zf = z + rake * (0.15 - 0.35 * s);
        let foot = on_deck(&hull, zf, x * hb * 0.985).0;
        let head = Vec3::new(x * hb * 0.97, dy + height * 1.01, z + rake * bent(s));
        foot.lerp(head, t)
    }
}

/// The sky in a windscreen: slanting streaks from rail to rail, on both
/// sides of the middle.
pub(super) fn streaks(w: &mut Work, on: &dyn Fn(f32, f32) -> Vec3) {
    for (x, wide) in [
        (-0.80f32, 0.17f32),
        (-0.56, 0.05),
        (0.16, 0.06),
        (0.36, 0.17),
        (0.62, 0.05),
    ] {
        let slope = 0.13;
        let c = [
            on(x, 0.0),
            on(x + wide, 0.0),
            on(x + wide + slope, 1.0),
            on(x + slope, 1.0),
        ];
        let out = (c[1] - c[0]).cross(c[3] - c[0]);
        pane(w, GLINT, &c, out, 0.0);
        w.rod(
            GLINT,
            on(x + wide * 0.5 + slope * 0.92, 0.92).to_array(),
            (on(x + wide * 0.5 + slope, 1.0) + Vec3::Y * 0.006).to_array(),
            0.003,
            0.0,
        );
    }
}

/// Smoked glass in the whole of a windscreen, a streak of sky on each side.
pub(super) fn visor(w: &mut Work, on: &dyn Fn(f32, f32) -> Vec3) {
    let steps = [-1.0f32, -0.78, -0.55, -0.28, 0.0, 0.28, 0.55, 0.78, 1.0];
    for pair in steps.windows(2) {
        let c = [
            on(pair[0], -0.04),
            on(pair[1], -0.04),
            on(pair[1], 1.0),
            on(pair[0], 1.0),
        ];
        let out = (c[1] - c[0]).cross(c[3] - c[0]);
        pane(w, SMOKED, &c, out, 0.0);
    }
    for (x, wide) in [(-0.70f32, 0.07f32), (0.34, 0.10), (0.47, 0.03)] {
        let c = [
            on(x, 0.14),
            on(x + wide, 0.14),
            on(x + wide + 0.06, 0.90),
            on(x + 0.06, 0.90),
        ];
        let out = (c[1] - c[0]).cross(c[3] - c[0]);
        pane(w, GLINT, &c, out, 0.004);
        // Both faces of the glass have the sky in them.
        pane(w, GLINT, &c, out, -0.004);
    }
}

/// Cleats on the deck, one to each side at each of `zs`.
pub(super) fn cleats(w: &mut Work, f: &Fit, zs: &[f32], s: f32) {
    for &z in zs {
        for side in [-1.0f32, 1.0] {
            let (at, out) = on_deck(f.hull, z, side * s * f.hull.half_beam_at(z));
            w.put(
                &ropework::cleat(0.9 * f.k),
                at - out * 0.006 * f.k,
                Quat::from_rotation_arc(Vec3::Y, out),
            );
        }
    }
}

/// A ventilator: a stalk and a mouth turned to +Z.
pub(super) fn ventilator(metal: Coat, k: f32) -> Work {
    let mut w = Work::new();
    w.rod(metal, [0.0, -0.006, 0.0], [0.0, 0.046, 0.0], 0.015, 0.0)
        .rod(metal, [0.0, 0.040, -0.012], [0.0, 0.054, 0.030], 0.021, 0.0)
        .drum(
            stock::SHADE,
            [0.017, 0.006],
            [0.0, 0.0545, 0.032],
            along(Vec3::new(0.0, 0.31, 0.95)),
            0.0,
        );
    w.scaled(k)
}

/// A figure or a drawing that lies on the deck at `z`, its top toward the
/// bow, `lift` clear of the crown.
///
/// It lies on a round plate of `ground`, `r` across, for the deck is round
/// both ways and a flat drawing on it would hang over at its sides.
pub(super) fn inlaid(
    w: &mut Work,
    hull: &HullProfile,
    (what, ground, r): (&Work, Coat, f32),
    z: f32,
    lift: f32,
) {
    let (at, out) = on_deck(hull, z, 0.0);
    w.drum(
        ground,
        [r, 2.0 * lift - 0.005],
        at.to_array(),
        along(out),
        0.0,
    );
    // Its own up is forward along the deck, its face up.
    let fore = Vec3::Z.reject_from(out).normalize_or(Vec3::Z);
    let turn = Quat::from_mat3(&bevy::math::Mat3::from_cols(fore.cross(out), fore, out));
    w.put(what, at + out * lift, turn);
}

/// The rope over a tarp from side to side, at each of `zs` shares of its
/// length: `at` says where the tarp's top is.
pub(super) fn lashed(w: &mut Work, at: &dyn Fn(f32, f32) -> Vec3, zs: &[f32], k: f32) {
    for &t in zs {
        let run: Vec<Vec3> = (0..=6)
            .map(|i| at(t, i as f32 / 3.0 - 1.0) + Vec3::Y * 0.003 * k)
            .collect();
        for pair in run.windows(2) {
            w.bar(
                stock::HEMP,
                pair[0].to_array(),
                pair[1].to_array(),
                0.010 * k,
            );
        }
    }
}

/// `what` turned so that its Z lies along `way` and its Y as near upright as
/// that lets it.
pub(super) fn lying(way: Vec3) -> Quat {
    let z = way.normalize_or(Vec3::Z);
    let x = Vec3::Y.cross(z).normalize_or(Vec3::X);
    Quat::from_mat3(&bevy::math::Mat3::from_cols(x, z.cross(x), z))
}

/// A turn about the upright axis, as the pen writes it.
pub(super) fn yawed(a: f32) -> crate::pds::types::Fp4 {
    fp4(Quat::from_rotation_y(a))
}
