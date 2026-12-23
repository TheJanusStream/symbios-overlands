//! The armoured car's hull: three plates stepped one on another, the Wedge
//! glacis at her nose, and what is riveted, hinged, painted and bolted on
//! them: lit vision slits under lids that stand ajar, the side doors, the
//! driver's hatch, the louvres of the engine deck, her armoured lamps and her
//! theme's camouflage.
//!
//! Every drawing here is laid on the face it lies on ([`Slope`]), so nothing
//! can float off the drawn flank or sink into it at any size.

use std::f32::consts::PI;

use bevy::math::{Quat, Vec3};

use crate::pds::avatar::default_visuals::lights;
use crate::pds::avatar::livery::ArmouredColours;
use crate::pds::generator::Generator;
use crate::pds::types::Fp4;
use crate::seeded_defaults::ThemeArchetype;

use super::super::super::craftwork::land_loads::{self as goods, RED, YOLK, cut};
use super::super::super::craftwork::{Coat, UPRIGHT, Work, along, faced, fp4, stock};
use super::{
    ArmouredPlan, Fit, GLACIS_BED, GLACIS_H, GLACIS_RUN, NO_TURN, along_z, ramp, solid,
    tapered_plate,
};

/// The chamfer a hull plate's vertical edges are cut at, as a fraction of its
/// smaller footprint axis - a bevelled edge on a welded plate, not a rounded
/// one.
const HULL_CHAMFER: f32 = 0.075;

/// The fighting compartment's after end (of the length), its width over the
/// lower hull's and how far its flanks slope in toward its roof.
///
/// Its forward end is the hull's own nose. Three steps of plate under a
/// turret is what the chase camera reads as armour rather than as a van: the
/// unstepped plate box was crisper than the swept hull it replaced and still
/// one long slab from nose to tail.
pub(super) const CASE_Z0: f32 = -0.310;
pub(super) const CASE_W: f32 = 0.82;
pub(super) const CASE_TAPER: [f32; 2] = [0.34, 0.10];

/// The rear deck's height over the hull's crown, and how far its own flanks
/// slope in. Abaft the compartment this is the DRAWN top.
pub(super) const CASE_BASE: f32 = 0.40;
const DECK_TAPER: f32 = 0.20;

/// The hull as ARMOUR PLATE: a tapered belly tub the machine's whole length,
/// a rear deck over the after body, and the fighting compartment stepped in
/// over the forward two thirds.
///
/// Each is cut to the section the plan already publishes - `taper_bottom` 0.5
/// reproduces the lower half of the hexagon exactly and `taper` 0.5 the upper
/// half - so every mount reads the same numbers whichever form is drawn and
/// only the SHADING changes.
pub(super) fn plates(kids: &mut Vec<Generator>, plan: &ArmouredPlan, c: &ArmouredColours) {
    let (z0, z1) = (plan.tail_z(), plan.nose());
    // The BELLY TUB runs the machine's whole length: its vertical bow plate
    // is what keeps the glacis above it from reading as a plough blade.
    let (zt, tub_run) = ((z0 + plan.nose_z()) * 0.5, plan.nose_z() - z0);
    let (zc, run) = ((z0 + z1) * 0.5, z1 - z0);
    let (hw, crown) = (plan.half_width_at(zc), plan.crown_at(zc));
    kids.push(tapered_plate(
        [hw * 2.0, crown, tub_run],
        &c.hull,
        [0.0, -crown * 0.5, zt],
        NO_TURN,
        HULL_CHAMFER,
        [0.0; 2],
        [0.5, 0.0],
    ));
    kids.push(tapered_plate(
        [hw * 2.0, crown * CASE_BASE, run],
        &c.hull,
        [0.0, crown * CASE_BASE * 0.5, zc],
        NO_TURN,
        HULL_CHAMFER,
        [DECK_TAPER, 0.0],
        [0.0; 2],
    ));
    let (cz0, cz1) = (plan.at(CASE_Z0), plan.nose());
    kids.push(tapered_plate(
        [hw * 2.0 * CASE_W, crown * (1.0 - CASE_BASE), cz1 - cz0],
        &c.hull,
        [0.0, crown * (1.0 + CASE_BASE) * 0.5, (cz0 + cz1) * 0.5],
        NO_TURN,
        HULL_CHAMFER,
        CASE_TAPER,
        [0.0; 2],
    ));
}

/// The glacis wedge's box: `(its centre z, its centre y, its half height, its
/// run in z)`.
///
/// The ramp stands ON the belly tub's roof - the datum - and rises toward the
/// driver's plate, which keeps its share of the face above it. See
/// [`GLACIS_H`] for why it is the lower nose only.
pub(super) fn glacis_box(plan: &ArmouredPlan) -> (f32, f32, f32, f32) {
    let zf = plan.nose();
    let half_h = plan.crown_at(zf) * GLACIS_H * 0.5;
    let run = plan.at(GLACIS_RUN);
    (zf + run * (0.5 - GLACIS_BED), half_h, half_h, run)
}

/// Where the glacis ramp stands at height `y`, `bed` inside it (m).
///
/// The wedge rises from its front-bottom edge to its back-top one, so its
/// face is one straight line in `(y, z)` and everything laid on it - the tow
/// cable, a bolted plate - reads the same number.
pub(super) fn glacis_z(plan: &ArmouredPlan, y: f32, bed: f32) -> f32 {
    let (zc, yc, half_h, run) = glacis_box(plan);
    zc + run * 0.5 - run * (y - yc + half_h) / (2.0 * half_h) - bed
}

/// The sloped front plate: a Wedge whose upright face is bedded into the
/// hull's nose and whose ramp runs down and forward to the bottom of the bow
/// - the facet the chase camera sees whenever she is coming at you.
pub(super) fn glacis(kids: &mut Vec<Generator>, plan: &ArmouredPlan, c: &ArmouredColours) {
    let (zc, yc, half_h, run) = glacis_box(plan);
    let w = plan.half_width_at(plan.nose()) * 2.0 * 0.98;
    kids.push(ramp(
        [w, half_h * 2.0, run],
        &c.hull,
        [0.0, yc, zc],
        NO_TURN,
    ));
}

/// A face of her upper works that drawings are laid on: the slope of the
/// fighting compartment on the side `s`.
#[derive(Clone, Copy, Debug)]
pub(super) struct Slope {
    s: f32,
    hw: f32,
    crown: f32,
}

impl Slope {
    pub(super) fn of(plan: &ArmouredPlan, s: f32) -> Self {
        let z = plan.nose();
        Self {
            s,
            hw: plan.half_width_at(z),
            crown: plan.crown_at(z),
        }
    }

    /// The way up it.
    fn up(&self) -> Vec3 {
        Vec3::new(
            -self.s * CASE_W * CASE_TAPER[0] * self.hw,
            (1.0 - CASE_BASE) * self.crown,
            0.0,
        )
    }

    /// The way it looks.
    pub(super) fn out(&self) -> Vec3 {
        let up = self.up();
        Vec3::new(self.s * up.y, up.x.abs(), 0.0).normalize()
    }

    /// How high it is, along itself (m).
    pub(super) fn high(&self) -> f32 {
        self.up().length()
    }

    /// The point on it at the station `z`, `u` of the way up, `out` of it.
    pub(super) fn at(&self, z: f32, u: f32, out: f32) -> Vec3 {
        Vec3::new(self.s * CASE_W * self.hw, CASE_BASE * self.crown, z)
            + self.up() * u
            + self.out() * out
    }

    /// The turn that lays a drawing on it. Its own X then runs aft on the
    /// near side and forward on the far one: see [`Self::fore`].
    pub(super) fn turn(&self) -> Fp4 {
        faced(self.up(), self.out())
    }

    /// The sign of a drawing's own X that is toward her nose.
    pub(super) fn fore(&self) -> f32 {
        -self.s
    }
}

/// A flank slit's length, height and centre station (of the length).
const SLIT: [f32; 3] = [0.150, 0.026, 0.170];

/// A vision slit `[long, high]`, lit, in its frame under a lid that stands
/// ajar.
fn slit(fit: &Fit, [long, high]: [f32; 2]) -> Work {
    let (p, l) = (fit.p, fit.plan.length);
    let mut w = Work::new();
    w.block(
        p.hatch,
        [long * 1.16, high * 1.75, 0.008 * l],
        [0.0, 0.0, 0.0],
    )
    .block(p.glass, [long, high * 0.62, 0.011 * l], [0.0, 0.0, 0.0])
    .block_turned(
        p.hull,
        [long * 1.10, high * 1.10, 0.006 * l],
        [0.0, high * 1.15, 0.0105 * l],
        fp4(Quat::from_rotation_x(-1.05)),
    );
    for e in [-1.0f32, 1.0] {
        w.rod(
            p.arm,
            [e * long * 0.36 - 0.012 * l, high * 1.36, 0.003 * l],
            [e * long * 0.36 + 0.012 * l, high * 1.36, 0.003 * l],
            0.0045 * l,
            0.0,
        );
    }
    w
}

/// A row of `n` rivets from `a` to `b` in a plane that looks to +Z.
fn rivets(coat: Coat, a: f32, b: f32, n: usize, size: f32) -> Work {
    let mut w = Work::new();
    for i in 0..n {
        let x = a + (b - a) * i as f32 / (n - 1) as f32;
        w.block(coat, [size, size, size * 0.8], [x, 0.0, 0.0]);
    }
    w
}

/// Her one flank on the side `s`: rivets, the lit slit with its lid, a line
/// of the seed's accent, a side door with its hinges, and on her paint what
/// her theme has put there. It is the mirror of the other: a guard holds the
/// two together.
pub(super) fn flank(w: &mut Work, fit: &Fit, s: f32) {
    let (plan, p) = (fit.plan, fit.p);
    let l = plan.length;
    let slope = Slope::of(plan, s);
    let (d, high, turn) = (slope.fore(), slope.high(), slope.turn());
    let mid = plan.at(0.055);
    let mut face = Work::new();
    // The drawing's own X at the station `z`.
    let x = |z: f32| d * (plan.at(z) - mid);
    camouflage(&mut face, fit, d, high, mid);
    let row = rivets(p.hull, x(-0.250), x(0.410), 15, 0.008 * l);
    for y in [0.94f32, 0.24] {
        face.put(&row, Vec3::new(0.0, high * y, 0.002 * l), Quat::IDENTITY);
    }
    // The accent, a line along her foot.
    face.block(
        p.flash,
        [plan.at(0.700), high * 0.13, 0.004 * l],
        [0.0, high * 0.095, 0.0],
    )
    .put(
        &slit(fit, [plan.at(SLIT[0]), plan.at(SLIT[1])]),
        Vec3::new(x(SLIT[2]), high * 0.56, 0.001 * l),
        Quat::IDENTITY,
    );
    // A pistol port no one has opened for years: a disc on one hinge.
    face.drum(
        p.hatch,
        [0.017 * l, 0.010 * l],
        [x(0.335), high * 0.58, 0.002 * l],
        along(Vec3::Z),
        0.0,
    )
    .block(
        p.arm,
        [0.010 * l, 0.016 * l, 0.012 * l],
        [x(0.335), high * 0.58 + 0.017 * l, 0.002 * l],
    );
    w.set(&face, slope.at(mid, 0.0, 0.0).to_array(), turn);
    side_door(w, fit, s);
}

/// The door between the wheels, on the slope of the belly under the side
/// board, and grab handles over it.
fn side_door(w: &mut Work, fit: &Fit, s: f32) {
    let (plan, p) = (fit.plan, fit.p);
    let l = plan.length;
    let (hw, crown) = (plan.half_width_at(0.0), plan.crown_at(0.0));
    let up = Vec3::new(s * 0.5 * hw, crown, 0.0);
    let out = Vec3::new(s * up.y, -up.x.abs(), 0.0).normalize();
    let foot = Vec3::new(s * 0.5 * hw, -crown, 0.0);
    let turn = faced(up, out);
    let high = up.length();
    let mut door = Work::new();
    door.block(
        p.hatch,
        [0.150 * l, high * 0.66, 0.006 * l],
        [0.0, high * 0.50, 0.0],
    );
    for e in [-1.0f32, 1.0] {
        for y in [0.30f32, 0.70] {
            door.block(
                p.arm,
                [0.034 * l, 0.012 * l, 0.012 * l],
                [e * 0.070 * l, high * y, 0.001 * l],
            );
        }
    }
    door.put(
        &rivets(p.hull, -0.190 * l, 0.190 * l, 9, 0.008 * l),
        Vec3::new(0.0, high * 0.10, 0.001 * l),
        Quat::IDENTITY,
    );
    w.set(&door, foot.to_array(), turn);
}

/// Her paint, by her theme: long dazzle wedges in town, warning stripes at
/// the works, and whatever was left in the tins in the ruins.
fn camouflage(w: &mut Work, fit: &Fit, d: f32, high: f32, mid: f32) {
    use ThemeArchetype::*;
    let (plan, p) = (fit.plan, fit.p);
    let l = plan.length;
    let x = |z: f32| d * (z * l - mid);
    let (lo, hi) = (high * 0.17, high * 0.985);
    let z = 0.0022 * l;
    match fit.kit.style {
        PostApoc => {
            // Ragged tongues, brushed on.
            for (at, wide, coat) in [
                (0.375f32, 0.050f32, p.plate),
                (0.245, 0.032, p.hatch),
                (0.030, 0.046, p.plate),
                (-0.190, 0.040, p.hatch),
            ] {
                let v = |t: f32| lo + (hi - lo) * t;
                goods::cut(
                    w,
                    coat,
                    &[
                        [x(at - wide), v(1.0)],
                        [x(at + wide), v(1.0)],
                        [x(at + wide * 0.35), v(0.62)],
                        [x(at + wide * 0.80), v(0.40)],
                        [x(at - wide * 0.10), v(0.0)],
                        [x(at - wide * 0.55), v(0.44)],
                        [x(at - wide * 0.30), v(0.66)],
                    ],
                    z,
                );
            }
        }
        IndustrialPark => {
            // Stripes that lean, at both ends of her.
            for (from, n) in [(-0.300f32, 3usize), (0.345, 2)] {
                for i in 0..n {
                    let at = from + 0.036 * i as f32;
                    goods::cut(
                        w,
                        [YOLK, stock::SHADE][i % 2],
                        &[
                            [x(at), lo],
                            [x(at + 0.036), lo],
                            [x(at + 0.060), hi],
                            [x(at + 0.024), hi],
                        ],
                        z,
                    );
                }
            }
        }
        _ => {
            for (a, b, c) in [
                (-0.300f32, -0.180f32, -0.255f32),
                (0.090, 0.270, 0.150),
                (0.400, 0.300, 0.415),
            ] {
                goods::cut(
                    w,
                    p.hatch,
                    &[
                        [x(a), lo],
                        [x(b), lo],
                        [x(c), hi],
                        [x((a + c) / 2.0 - 0.012), hi],
                    ],
                    z,
                );
            }
        }
    }
}

/// The driver's slit across the plate over the glacis - a horizontal lit bar
/// on the one upright face the machine shows head-on - with his hatch on the
/// roof behind it, and the rivets, the shackles and the camouflage of her
/// bow.
pub(super) fn bow(w: &mut Work, fit: &Fit) {
    let (plan, p) = (fit.plan, fit.p);
    let l = plan.length;
    let zf = plan.nose();
    let (hw, crown) = (plan.half_width_at(zf), plan.crown_at(zf));
    // The compartment's front leans back a tenth of its half-length.
    let lean = CASE_TAPER[1] * (zf - plan.at(CASE_Z0)) * 0.5;
    let up = Vec3::new(0.0, crown * (1.0 - CASE_BASE), -lean);
    let out = Vec3::new(0.0, lean, up.y).normalize();
    let mut face = Work::new();
    face.put(
        &slit(fit, [hw * 0.92, 0.030 * l]),
        Vec3::new(0.0, up.length() * 0.42, 0.0),
        Quat::IDENTITY,
    );
    w.set(&face, [0.0, crown * CASE_BASE, zf], faced(up, out));
    // The glacis: a row of rivets under the crest and a shackle either side.
    let (_, yc, half_h, run) = glacis_box(plan);
    let slope = Vec3::new(0.0, 2.0 * half_h, -run);
    let face = Vec3::new(0.0, run, 2.0 * half_h).normalize();
    let turn = faced(slope, face);
    let mut ramp = Work::new();
    let high = slope.length();
    ramp.put(
        &rivets(p.hull, -hw * 0.88, hw * 0.88, 9, 0.008 * l),
        Vec3::new(0.0, high * 0.14, 0.002 * l),
        Quat::IDENTITY,
    )
    .block(
        p.flash,
        [hw * 1.94, high * 0.07, 0.004 * l],
        [0.0, high * 0.24, 0.0],
    );
    ramp.put(
        &grin(fit, [hw * 0.62, high * 0.30]),
        Vec3::new(0.0, high * 0.66, 0.0035),
        Quat::IDENTITY,
    );
    w.set(
        &ramp,
        [0.0, yc - half_h, glacis_z(plan, yc - half_h, 0.0)],
        turn,
    );
    for s in [-1.0f32, 1.0] {
        let at = [s * hw * 0.62, -crown * 0.24, plan.nose_z()];
        w.block(p.arm, [0.012 * l, 0.034 * l, 0.034 * l], at).line(
            p.arm,
            &[
                Vec3::new(at[0] - 0.018 * l, at[1], at[2] + 0.010 * l),
                Vec3::new(at[0] - 0.016 * l, at[1] - 0.034 * l, at[2] + 0.012 * l),
                Vec3::new(at[0] + 0.016 * l, at[1] - 0.034 * l, at[2] + 0.012 * l),
                Vec3::new(at[0] + 0.018 * l, at[1], at[2] + 0.010 * l),
                Vec3::new(at[0] - 0.018 * l, at[1], at[2] + 0.010 * l),
            ],
            0.0055 * l,
        );
    }
    // The driver's hatch on the roof, its two hinges and its periscope.
    let z = plan.at(0.300);
    let mut hatch = Work::new();
    hatch
        .block(
            p.hatch,
            [hw * 0.62, 0.014 * l, 0.110 * l],
            [0.0, 0.002 * l, 0.0],
        )
        .block(
            p.hull,
            [0.046 * l, 0.034 * l, 0.036 * l],
            [0.0, 0.010 * l, 0.066 * l],
        )
        .block(
            p.glass,
            [0.034 * l, 0.012 * l, 0.004 * l],
            [0.0, 0.016 * l, 0.084 * l],
        );
    for e in [-1.0f32, 1.0] {
        hatch.block(
            p.arm,
            [0.018 * l, 0.012 * l, 0.026 * l],
            [e * hw * 0.20, 0.008 * l, -0.056 * l],
        );
    }
    w.set(&hatch, [0.0, crown, z], UPRIGHT);
}

/// What somebody has painted between her headlamps: with those for eyes, a
/// whole face. A raider shows her teeth and the others only smile, with one
/// tooth gone. `[half, high]` is the mouth's reach from its middle.
fn grin(fit: &Fit, [half, high]: [f32; 2]) -> Work {
    const N: usize = 8;
    let lip = |x: f32, deep: f32| high * (0.50 * x * x - deep * (1.0 - x * x));
    let at = |i: usize| 2.0 * i as f32 / N as f32 - 1.0;
    let mouth = |by: f32, top: f32, foot: f32| -> Vec<[f32; 2]> {
        let upper = (0..=N).map(|i| [at(i) * half * by, lip(at(i), top)]);
        let lower = (1..N).rev().map(|i| [at(i) * half * by, lip(at(i), foot)]);
        upper.chain(lower).collect()
    };
    let mut w = Work::new();
    cut(&mut w, RED, &mouth(1.05, -0.06, 0.70), 0.0);
    cut(&mut w, stock::SHADE, &mouth(0.98, 0.0, 0.62), 0.0025);
    let teeth = if fit.kit.style == ThemeArchetype::PostApoc {
        11
    } else {
        9
    };
    for i in 0..teeth {
        let x = 0.86 * (2.0 * (i as f32 + 0.5) / teeth as f32 - 1.0);
        let t = 0.86 * half / teeth as f32;
        let room = 0.62 * high * (1.0 - x * x);
        let top = lip(x, 0.0);
        if teeth == 11 {
            let foot = lip(x, 0.62);
            for (from, way) in [(top, -1.0f32), (foot, 1.0)] {
                let fang = [
                    [x * half - t * 0.92, from],
                    [x * half + t * 0.92, from],
                    [x * half, from + way * room * 0.62],
                ];
                cut(&mut w, stock::LIME, &fang, 0.005);
            }
        } else if i != 5 {
            w.block(
                stock::LIME,
                [t * 1.80, room * 0.42, 0.004],
                [x * half, top - room * 0.21, 0.0045],
            );
        }
    }
    w
}

/// The engine deck: two louvred covers with their handles, and the stern
/// plate with its rails, its step and its row of rivets.
///
/// **A plate hull's stern is a PLANE**, not a swept form's ball, so anything
/// laid on it has to reach INSIDE it.
pub(super) fn stern(w: &mut Work, fit: &Fit) {
    let (plan, p) = (fit.plan, fit.p);
    let l = plan.length;
    let zt = plan.tail_z();
    let (hw, crown) = (plan.half_width_at(zt), plan.crown_at(zt));
    let y = crown * CASE_BASE;
    let (z0, z1) = (zt + 0.008 * l, plan.at(CASE_Z0) - 0.006 * l);
    let mut cover = Work::new();
    let (wide, run) = (hw * 0.70, z1 - z0);
    cover.block(p.hatch, [wide, 0.008 * l, run * 0.92], [0.0; 3]);
    for i in 0..5 {
        cover.block_turned(
            p.hull,
            [wide * 0.86, 0.004 * l, run * 0.13],
            [0.0, 0.005 * l, run * 0.165 * (i as f32 - 2.0)],
            fp4(Quat::from_rotation_x(0.42)),
        );
    }
    for s in [-1.0f32, 1.0] {
        w.set(
            &cover,
            [s * hw * 0.375, y + 0.001 * l, (z0 + z1) / 2.0],
            UPRIGHT,
        );
    }
    // The stern plate: two rails, and brackets for them.
    for yf in [0.24f32, -0.42] {
        let y = crown * yf;
        let half = hw * if yf > 0.0 { 0.90 } else { 0.72 };
        w.rod(
            p.arm,
            [-half, y, zt - 0.010 * l],
            [half, y, zt - 0.010 * l],
            0.008 * l,
            0.0,
        );
        for s in [-1.0f32, 1.0] {
            w.block(
                p.arm,
                [0.012 * l, 0.020 * l, 0.030 * l],
                [s * half * 0.92, y, zt - 0.002 * l],
            );
        }
    }
    let mut row = Work::new();
    row.put(
        &rivets(p.hull, -hw * 0.92, hw * 0.92, 11, 0.008 * l),
        Vec3::ZERO,
        Quat::IDENTITY,
    );
    w.put(
        &row,
        Vec3::new(0.0, crown * 0.06, zt),
        Quat::from_rotation_y(PI),
    );
    // A warning board either side of the spare, as every slow thing has.
    for s in [-1.0f32, 1.0] {
        let mut board = Work::new();
        let (a, b) = (0.030 * l, 0.036 * l);
        board.block(stock::LIME, [2.0 * a, 2.0 * b, 0.006 * l], [0.0; 3]);
        for i in 0..2 {
            let y = b * (i as f32 * 0.9 - 0.75);
            goods::cut(
                &mut board,
                RED,
                &[
                    [-a, y - s * a * 0.30],
                    [a, y + s * a * 0.30],
                    [a, y + s * a * 0.30 + b * 0.42],
                    [-a, y - s * a * 0.30 + b * 0.42],
                ],
                0.004 * l,
            );
        }
        w.put(
            &board,
            Vec3::new(s * hw * 0.66, -crown * 0.24, zt - 0.014 * l),
            Quat::from_rotation_y(PI),
        );
    }
}

/// Two armoured headlamps on the driver's plate, each a turned shell with a
/// lit lens and a guard hoop over it; and two tail lamps on the stern plate,
/// reaching inside it as the rails do.
pub(super) fn lamps(kids: &mut Vec<Generator>, w: &mut Work, fit: &Fit) {
    let (plan, c, p) = (fit.plan, fit.c, fit.p);
    let l = plan.length;
    let zf = plan.nose();
    let k = l / 2.7 * 0.62;
    // A beam from each lens and a red glow from each tail lamp (#1925),
    // each light at its own lamp.
    let ground = -plan.datum_height();
    let ahead = along(Vec3::Z);
    for s in [-1.0f32, 1.0] {
        let hw = plan.half_width_at(zf);
        let x = s * hw * 0.70;
        let y = plan.crown_at(zf) * 0.78;
        let z = zf + plan.at(0.004);
        w.drum(
            p.hull,
            [0.085 * k, 0.050 * k],
            [x, y, z + 0.013 * k],
            ahead,
            0.0,
        )
        .drum(
            p.hull,
            [0.084 * k, 0.074 * k],
            [x, y, z - 0.047 * k],
            along(Vec3::NEG_Z),
            0.55,
        )
        .drum(
            p.arm,
            [0.090 * k, 0.012 * k],
            [x, y, z + 0.032 * k],
            ahead,
            0.0,
        );
        let lens = [(0.0, 0.0), (0.070 * k, 0.0), (0.070 * k, 0.010 * k)];
        let glass = solid(&lens, 10, false, &c.lamp, [x, y, z + 0.032 * k], along_z());
        kids.push(lights::headlights(glass, ground));
        let hoop = [
            Vec3::new(x - 0.105 * k, y - 0.070 * k, z - 0.020 * k),
            Vec3::new(x - 0.098 * k, y + 0.090 * k, z + 0.050 * k),
            Vec3::new(x + 0.098 * k, y + 0.090 * k, z + 0.050 * k),
            Vec3::new(x + 0.105 * k, y - 0.070 * k, z - 0.020 * k),
        ];
        w.line(p.arm, &hoop, 0.0060 * l);
        // Its foot, down to the driver's plate.
        w.rod(
            p.arm,
            [x, y, z - 0.020 * k],
            [x * 0.98, y - 0.120 * k, z - 0.040 * k],
            0.0085 * l,
            0.0,
        );
    }
    let zt = plan.tail_z();
    let tail = [
        (0.0, 0.0),
        (plan.at(0.018), 0.0),
        (plan.at(0.018), plan.at(0.012)),
    ];
    for s in [-1.0f32, 1.0] {
        let hw = plan.half_width_at(zt);
        let (y, z) = (plan.crown_at(zt) * 0.10, zt - plan.at(0.012));
        let at = [s * hw * 0.80, y, z];
        w.drum(
            p.arm,
            [0.023 * l, 0.016 * l],
            [at[0], at[1], zt - 0.002 * l],
            along(Vec3::Z),
            0.0,
        );
        let lamp = solid(&tail, 10, false, &c.tail_lamp, at, along_z());
        kids.push(lights::running(lamp));
    }
}
