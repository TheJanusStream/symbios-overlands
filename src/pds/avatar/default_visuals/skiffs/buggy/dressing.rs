//! The buggy's masses: what makes a variant, and the ladder of what dresses
//! a tier - masses that read at play distance, never trinkets (#1359 F6).
//!
//! On every tier the beach buggy wears her striped canopy with its scallops,
//! and the raider her spare on the roll bar, two jerrycans on the near nerf
//! bar and the sand ladders on the far one (her diagonal is part of the
//! frame). Then, cumulatively:
//!
//! - **rail**: Adorned the light bar, four round lamps on the front hoop's
//!   top bar; Ornate the dune whip and its flag as well;
//! - **beach**: Adorned the whip, Ornate the light bar as well;
//! - **raider**: Adorned the light bar, Ornate the whip, its flag in rags,
//!   and a raven on the spare.
//!
//! Every one that is dressed at all has a fuel tank behind the seats in the
//! colour of her rims, a hula dancer on the dash, and flowers, ribbons or a
//! cone by her theme. Wear is every variant's and is drawn where it belongs:
//! the mismatched rim by the wheels, the rusted exhaust and the primer shroud
//! by the engine, the tape by the seats, sand and plasters by the panels.

use std::f32::consts::{FRAC_PI_2, PI};

use bevy::math::{Quat, Vec3};

use crate::seeded_defaults::{BuggyVariant, OrnatenessTier, ThemeArchetype};

use super::super::super::craftwork::land_loads::{self as goods, LEAF, RED, YOLK};
use super::super::super::craftwork::{Coat, UPRIGHT, Work, along, faced, flag, fp4, stock};
use super::running_gear::spare;
use super::{Fit, NEAR, RAIL, TUBE};

/// Rule 6's air draft (m): nothing a seeded craft draws may stand higher
/// over the ground. The dune whip is the first skiff part near it.
const AIR_CAP: f32 = 2.80;

/// The canopy's stripes, and its crown over its half-width.
const STRIPES: usize = 8;
pub(super) const CANOPY_RISE: f32 = 0.34;

/// The variant's masses, then the tier's.
pub(super) fn dress(w: &mut Work, fit: &Fit) {
    use OrnatenessTier::{Ornate, Plain};
    let v = fit.f.plan.variant;
    match v {
        BuggyVariant::Rail => {}
        BuggyVariant::Beach => canopy(w, fit),
        BuggyVariant::Raider => {
            roll_bar_spare(w, fit);
            jerrycans(w, fit);
            sand_ladder(w, fit);
        }
    }
    if fit.o == Plain {
        return;
    }
    tank(w, fit);
    dancer(w, fit);
    trinket(w, fit);
    if v != BuggyVariant::Beach || fit.o == Ornate {
        light_bar(w, fit);
    }
    if v == BuggyVariant::Beach || fit.o == Ornate {
        whip(w, fit);
    }
    if v == BuggyVariant::Raider && fit.o == Ornate {
        let f = fit.f;
        let at = Vec3::new(0.0, spare_at(fit).y + f.front.r * 0.99, spare_at(fit).z);
        w.put(
            &goods::raven().scaled(1.25 * fit.k),
            at,
            Quat::from_rotation_y(PI + 0.5),
        );
    }
}

/// Four round lamps along the front hoop's top bar, chrome backs to the chase
/// camera over the open roof, lenses lit ahead.
fn light_bar(w: &mut Work, fit: &Fit) {
    let (f, p) = (fit.f, fit.p);
    let l = f.l;
    let r = 0.020 * l;
    let mut lamp = Work::new();
    let ahead = along(Vec3::Z);
    lamp.drum(p.bright, [r, 0.022 * l], [0.0, 0.0, 0.0], ahead, 0.0)
        .drum(
            p.bright,
            [r * 0.98, 0.018 * l],
            [0.0, 0.0, -0.018 * l],
            along(Vec3::NEG_Z),
            0.45,
        )
        .drum(
            p.glass,
            [r * 0.62, 0.005 * l],
            [0.0, 0.0, 0.012 * l],
            ahead,
            0.0,
        )
        .block(p.frame, [0.008 * l, 0.024 * l, 0.010 * l], [0.0, -r, 0.0]);
    for u in [-0.72f32, -0.25, 0.25, 0.72] {
        let at = [
            u * f.top_x,
            f.rake_y + TUBE * l * 0.40 + r * 1.35,
            f.rake_z + 0.004 * l,
        ];
        w.set(&lamp, at, UPRIGHT);
    }
}

/// The dune whip: a thin rod off the main hoop's near top corner
/// and a safety-orange flag at its tip, in rags on a raider - held under
/// [`AIR_CAP`] at every size.
fn whip(out: &mut Work, fit: &Fit) {
    let (f, p) = (fit.f, fit.p);
    let l = f.l;
    let base = Vec3::new(NEAR * f.top_x, f.top_y, f.main_z);
    // The rod's full length, or what the cap leaves over the cage's top.
    let over_ground = f.top_y + f.plan.datum_height();
    let h = (0.30 * l).min(AIR_CAP - 0.04 - over_ground);
    if h < 0.02 {
        return;
    }
    let mut w = Work::new();
    let tip = Vec3::new(0.004 * l, h, -0.036 * l * h / (0.30 * l));
    w.cane(
        p.whip,
        &[
            [0.0, 0.0, 0.0, 0.0055 * l],
            [0.0015 * l, h * 0.5, tip.z * 0.35, 0.0040 * l],
            [tip.x, tip.y, tip.z, 0.0030 * l],
        ],
    )
    .drum(
        p.bright,
        [0.010 * l, 0.022 * l],
        [0.0, 0.008 * l, 0.0],
        UPRIGHT,
        0.3,
    );
    let size = [0.115 * l, 0.056 * l];
    let hoist = tip - Vec3::Y * size[1] * 0.52;
    if f.plan.variant == BuggyVariant::Raider {
        for (i, (y, long)) in [(0.34f32, 1.0f32), (0.0, 0.72), (-0.34, 1.12)]
            .into_iter()
            .enumerate()
        {
            let rag = flag::streaming(p.flag, [size[0] * long, size[1] * 0.36], 0.4, 3);
            w.put(
                &rag,
                hoist + Vec3::Y * size[1] * y,
                Quat::from_rotation_y(0.10 * (i as f32 - 1.0)),
            );
        }
    } else {
        w.put(
            &flag::streaming(p.flag, size, 0.18, 4),
            hoist,
            Quat::IDENTITY,
        );
    }
    out.put(&w, base, Quat::IDENTITY);
}

/// Where the raider's spare hangs: behind the main hoop, under its top.
fn spare_at(fit: &Fit) -> Vec3 {
    let f = fit.f;
    Vec3::new(
        0.0,
        (f.depth + f.top_y) * 0.52,
        f.main_z - f.front.w - 0.004 * f.l,
    )
}

/// The raider's spare, hung on the roll bar behind the seats, face to the
/// chase camera: a front-size wheel on a bracket off the main hoop's top bar,
/// and a rope across it.
fn roll_bar_spare(w: &mut Work, fit: &Fit) {
    let f = fit.f;
    let l = f.l;
    let hub = spare_at(fit);
    w.line(
        fit.p.frame,
        &[
            Vec3::new(0.0, f.top_y, f.main_z),
            Vec3::new(0.0, (f.top_y + hub.y) * 0.5, f.main_z - 0.004 * l),
            hub,
        ],
        0.009 * l,
    );
    w.put(
        &spare(fit, f.front.r, f.front.w),
        hub,
        Quat::from_rotation_y(PI),
    );
}

/// Two jerrycans standing on the near nerf bar, strapped to the frame: an
/// olive can and a red one, pressed, with their three handles.
fn jerrycans(w: &mut Work, fit: &Fit) {
    let (f, p) = (fit.f, fit.p);
    let (l, d) = (f.l, f.depth);
    let [wide, high, deep] = [0.036 * l, 0.100 * l, 0.070 * l];
    let x = NEAR * (f.plan.hw(f.main_z) + 0.028 * l);
    let y = -d * 0.92 + RAIL * l * 0.40 + high * 0.5;
    for (i, coat) in [p.can, p.can_red].into_iter().enumerate() {
        let z = f.main_z + 0.085 * l + i as f32 * 0.078 * l;
        let mut can = Work::new();
        can.block(coat, [wide, high, deep], [0.0; 3]).block(
            coat.shade(0.62),
            [wide * 0.20, high * 0.12, deep * 0.22],
            [0.0, high * 0.54, deep * 0.30],
        );
        for s in [-1.0f32, 0.0, 1.0] {
            can.block(
                coat,
                [wide * 0.13, high * 0.11, deep * 0.46],
                [s * wide * 0.30, high * 0.54, -deep * 0.12],
            );
        }
        // The cross pressed into each side.
        for s in [-1.0f32, 1.0] {
            let turn = (high * 0.70f32).atan2(deep * 0.70);
            can.block_turned(
                coat.shade(1.45),
                [wide * 1.05, high * 0.86, deep * 0.09],
                [0.0, 0.0, 0.0],
                fp4(Quat::from_rotation_x(s * (FRAC_PI_2 - turn))),
            );
        }
        w.set(&can, [x, y, z], UPRIGHT);
    }
    // One strap round both, to the hoop.
    let z = f.main_z + 0.124 * l;
    let out = x + NEAR * wide * 0.56;
    w.block(
        stock::HEMP,
        [0.003 * l, 0.012 * l, 0.158 * l],
        [out, y + high * 0.22, z],
    );
    for s in [-1.0f32, 1.0] {
        w.bar(
            stock::HEMP,
            [out, y + high * 0.22, z + s * 0.078 * l],
            [
                NEAR * f.plan.hw(f.main_z),
                y + high * 0.22,
                z + s * 0.080 * l,
            ],
            0.007 * l,
        );
    }
}

/// A sand ladder on the raider's far side, over the panel, holes and all, and
/// the shovel that goes with it.
fn sand_ladder(w: &mut Work, fit: &Fit) {
    let (f, p) = (fit.f, fit.p);
    let l = f.l;
    let x = -NEAR * (f.plan.hw(f.main_z) + 0.013 * l);
    let mid = (f.main_z + f.dash_z) / 2.0;
    let (long, high) = (0.290 * l, 0.066 * l);
    let y = -f.depth * 0.52;
    let mut plate = Work::new();
    plate.block(p.tape, [long, high, 0.007 * l], [0.0; 3]);
    let mut holes = Work::new();
    for i in 0..7 {
        for j in [-1.0f32, 1.0] {
            holes.block(
                stock::SHADE,
                [long * 0.085, high * 0.26, 0.0085 * l],
                [(i as f32 - 3.0) * long * 0.135, j * high * 0.22, 0.0],
            );
        }
    }
    plate.put(&holes, Vec3::ZERO, Quat::IDENTITY);
    let turn = Quat::from_rotation_y(-NEAR * FRAC_PI_2);
    w.put(&plate, Vec3::new(x, y, mid), turn);
    // Its two brackets, from the nerf bar's height into the frame.
    for z in [-0.30f32, 0.30] {
        w.bar(
            p.frame,
            [x, y, mid + z * long],
            [-NEAR * (f.plan.hw(f.main_z) - 0.006 * l), y, mid + z * long],
            0.012 * l,
        );
    }
}

/// The tank behind the seats: a drum across the frame, in straps.
fn tank(w: &mut Work, fit: &Fit) {
    let (f, p) = (fit.f, fit.p);
    let l = f.l;
    let r = 0.030 * l;
    let z = f.main_z - 0.004 * l - r;
    let half = f.plan.hw(z) - 0.008 * l;
    let y = f.plan.shoulder(z) * 0.55;
    let side = along(Vec3::X);
    w.drum(p.rim, [r, 2.0 * half], [0.0, y, z], side, 0.0).drum(
        p.bright,
        [0.011 * l, 0.012 * l],
        [0.45 * half, y + r, z],
        UPRIGHT,
        0.0,
    );
    for s in [-1.0f32, 1.0] {
        w.drum(
            p.bright,
            [r * 1.04, 0.012 * l],
            [s * half * 0.62, y, z],
            side,
            0.0,
        )
        // It rides on a bearer between the hoop's legs.
        .rod(
            p.frame,
            [s * f.plan.hw(f.main_z), y, f.main_z],
            [s * half * 0.80, y, z],
            0.007 * l,
            0.0,
        );
    }
}

/// She stands on the dash and dances whenever the engine runs.
fn dancer(w: &mut Work, fit: &Fit) {
    const SKIN: Coat = Coat::new([0.44, 0.22, 0.12], 0.80);
    let f = fit.f;
    let l = f.l;
    let mut one = Work::new();
    one.drum(
        goods::STRAW,
        [0.026, 0.050],
        [0.0, 0.028, 0.0],
        UPRIGHT,
        0.55,
    )
    .drum(
        SKIN,
        [0.011, 0.040],
        [0.003, 0.066, 0.0],
        fp4(Quat::from_rotation_z(0.14)),
        0.0,
    )
    .drum(RED, [0.0145, 0.012], [0.004, 0.074, 0.0], UPRIGHT, 0.0)
    .drum(SKIN, [0.012, 0.024], [0.0, 0.100, 0.0], UPRIGHT, 0.2)
    .drum(
        stock::SHADE,
        [0.013, 0.018],
        [0.0, 0.108, -0.003],
        UPRIGHT,
        0.4,
    )
    .drum(
        YOLK,
        [0.007, 0.006],
        [0.011, 0.108, 0.004],
        along(Vec3::X),
        0.0,
    )
    .cane(
        SKIN,
        &[
            [0.008, 0.082, 0.0, 0.0045],
            [0.034, 0.074, 0.006, 0.004],
            [0.052, 0.092, 0.006, 0.003],
        ],
    )
    .cane(
        SKIN,
        &[
            [-0.006, 0.082, 0.0, 0.0045],
            [-0.030, 0.092, 0.006, 0.004],
            [-0.046, 0.076, 0.006, 0.003],
        ],
    );
    let hw = f.plan.hw(f.dash_z);
    let y = f.plan.shoulder(f.dash_z) * 0.72 + 0.024 * l;
    w.put(
        &one.scaled(1.7 * fit.k),
        Vec3::new(-NEAR * hw * 0.10, y, f.dash_z - 0.014 * l),
        Quat::from_rotation_y(PI),
    );
}

/// The one thing her theme puts on her that no other does: flowers round the
/// hoop at the resort, ribbons in the suburbs, a road cone on the ruins'
/// roll bar, a lasso out west, a checked flag at the track, a tall tail light
/// at the roadside.
fn trinket(w: &mut Work, fit: &Fit) {
    use ThemeArchetype::*;
    let (f, p) = (fit.f, fit.p);
    let (l, k) = (f.l, fit.k);
    let guard = Vec3::new(0.0, f.tail_y, f.tail_z);
    match fit.kit.style {
        CoastalResort | Suburban => {
            // A lei along the engine guard.
            let mut bloom = Work::new();
            let r = 0.034 * k;
            let mut petal = Work::new();
            petal.block(
                if fit.kit.style == Suburban { YOLK } else { RED },
                [r * 0.72, r, 0.010 * k],
                [0.0, r * 0.62, 0.0],
            );
            bloom.dialled(&petal, 5).drum(
                stock::LIME,
                [r * 0.36, 0.020 * k],
                [0.0; 3],
                along(Vec3::Z),
                0.0,
            );
            for i in 0..7 {
                let t = i as f32 / 3.0 - 1.0;
                let at = guard + Vec3::new(t * f.tail_x * 0.80, 0.0, -RAIL * l);
                w.put(
                    &bloom,
                    at,
                    Quat::from_rotation_y(PI) * Quat::from_rotation_z(i as f32),
                );
                w.block(
                    LEAF,
                    [r * 1.7, r * 0.7, 0.006 * k],
                    [at.x + r * 0.5, at.y - r * 0.55, at.z + 0.002 * k],
                );
            }
        }
        PostApoc => {
            // Somebody's road cone, worn like a hat.
            let at = Vec3::new(-NEAR * f.top_x * 0.62, f.top_y + TUBE * l * 0.6, f.main_z);
            let mut cone = Work::new();
            cone.block(stock::CORK, [0.120, 0.014, 0.120], [0.0, 0.007, 0.0])
                .drum(
                    stock::CORK,
                    [0.046, 0.170],
                    [0.0, 0.095, 0.0],
                    UPRIGHT,
                    0.78,
                )
                .drum(
                    stock::LIME,
                    [0.037, 0.034],
                    [0.0, 0.090, 0.0],
                    UPRIGHT,
                    0.18,
                );
            w.put(
                &cone.scaled(1.2 * k),
                at,
                Quat::from_rotation_z(NEAR * 0.18),
            );
        }
        WildWest => {
            // A lasso on the guard's corner.
            let mut coil = Work::new();
            for (r, z) in [(0.074f32, 0.0f32), (0.064, 0.012), (0.078, 0.022)] {
                coil.annulus(stock::HEMP, [r, 0.011, 0.011], 12, z);
            }
            w.put(
                &coil.scaled(1.2 * k),
                guard + Vec3::new(-NEAR * f.tail_x * 0.62, -0.074 * k, -0.026 * k),
                Quat::IDENTITY,
            );
        }
        SportsRec => {
            // A checked flag stands at the guard.
            let mut flag = Work::new();
            let s = 0.040f32;
            flag.rod(p.bright, [0.0, 0.0, 0.0], [0.0, 0.300, 0.0], 0.006, 0.0)
                .block(
                    stock::LIME,
                    [0.006, 4.0 * s, 5.0 * s],
                    [0.0, 0.215, -2.5 * s],
                );
            for i in 0..4 {
                for j in 0..5 {
                    if (i + j) % 2 == 0 {
                        flag.block(
                            stock::SHADE,
                            [0.010, s, s],
                            [0.0, 0.215 + (i as f32 - 1.5) * s, -(j as f32 + 0.5) * s],
                        );
                    }
                }
            }
            w.put(
                &flag.scaled(k),
                guard + Vec3::new(-NEAR * f.tail_x * 0.86, 0.0, 0.0),
                Quat::from_rotation_x(-0.25),
            );
        }
        _ => {
            // Two fins from another car altogether.
            for s in [-1.0f32, 1.0] {
                let mut fin = Work::new();
                fin.sheet(
                    p.accent,
                    &[[0.0, 0.0], [0.230, 0.0], [0.300, 0.150], [0.200, 0.110]],
                    0.0,
                );
                w.set(
                    &fin.scaled(k),
                    [
                        s * f.tail_x * 0.90,
                        f.tail_y - 0.004 * l,
                        f.tail_z + 0.130 * k,
                    ],
                    faced(Vec3::Y, Vec3::X),
                );
            }
        }
    }
}

/// A striped surrey top on the cage's roof bars: a shallow barrel in
/// fore-and-aft stripes on three bows, with a scalloped edge all round.
fn canopy(w: &mut Work, fit: &Fit) {
    let (f, p) = (fit.f, fit.p);
    let l = f.l;
    let (aft, fwd) = (f.main_z - 0.030 * l, f.rake_z + 0.030 * l);
    let coat = |i: usize| {
        if i.is_multiple_of(2) {
            p.canvas
        } else {
            p.stripe
        }
    };
    let r = f.top_x * 1.06;
    let base = |z: f32| {
        let t = ((z - f.main_z) / (f.rake_z - f.main_z)).clamp(-0.2, 1.2);
        f.top_y + (f.rake_y - f.top_y) * t
    };
    let at = |i: f32, z: f32| {
        let a = PI * i / STRIPES as f32;
        Vec3::new(r * a.cos(), base(z) + CANOPY_RISE * r * a.sin(), z)
    };
    for i in 0..STRIPES {
        let (a, b) = (i as f32, i as f32 + 1.0);
        let mid = |z: f32| (at(a, z) + at(b, z)) / 2.0;
        let across = at(b, aft) - at(a, aft);
        let out = Vec3::new(across.y, -across.x, 0.0) * -1.0;
        let out = if out.y < 0.0 { -out } else { out };
        w.strip(
            coat(i),
            [mid(aft), mid(fwd)],
            [across.length() + 0.006, 0.007],
            out.normalize(),
        );
        // Its two ends hang down in a tongue each.
        for (z, s) in [(aft, -1.0f32), (fwd, 1.0)] {
            tongue(w, coat(i), at(a, z), at(b, z), Vec3::Z * s, 0.030 * l);
        }
    }
    // And along the sides.
    let n = 7;
    for s in [0.0f32, STRIPES as f32] {
        let x = if s == 0.0 { 1.0 } else { -1.0 };
        for i in 0..n {
            let z = |j: usize| aft + (fwd - aft) * j as f32 / n as f32;
            tongue(
                w,
                coat(i),
                at(s, z(i)),
                at(s, z(i + 1)),
                Vec3::X * x,
                0.034 * l,
            );
        }
    }
    // The bows it is stretched on, down to the roof bars.
    for z in [f.main_z, (f.main_z + f.rake_z) / 2.0, f.rake_z] {
        let run: Vec<Vec3> = (0..=STRIPES / 2)
            .map(|i| {
                let p = at(2.0 * i as f32, z);
                Vec3::new(p.x * 0.97, base(z) + (p.y - base(z)) * 0.93, z)
            })
            .collect();
        w.line(p.frame, &run, 0.005 * l);
    }
}

/// A rounded tongue of cloth hung between `a` and `b`, looking `out`.
fn tongue(w: &mut Work, coat: Coat, a: Vec3, b: Vec3, out: Vec3, deep: f32) {
    let up = Vec3::Y * 0.003;
    let down = |t: f32, h: f32| a.lerp(b, t) - Vec3::Y * h * deep;
    goods::pane(
        w,
        coat,
        &[
            a + up,
            down(0.04, 0.62),
            down(0.25, 0.93),
            down(0.50, 1.0),
            down(0.75, 0.93),
            down(0.96, 0.62),
            b + up,
        ],
        Vec3::Y,
        out,
    );
}
