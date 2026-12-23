//! The wagon's running gear: open spoked wheels, and the axles, bolsters and
//! perch the bed stands on.

use std::f32::consts::FRAC_PI_2;

use bevy::math::{Quat, Vec3};

use crate::pds::generator::Generator;
use crate::seeded_defaults::OrnatenessTier;

use super::super::super::common::quat_z;
use super::super::super::craftwork::{UPRIGHT, Work, along, bound, stock};
use super::super::dim;
use super::{Fit, turned};

/// The felloe's radial depth over the wheel's radius. The band is bored to
/// what is left, with `hollow` - see the module docs for why that is what
/// makes the wheel open.
const FELLOE: f32 = 0.13;
/// The iron tyre's radial depth over the wheel's radius. The sanitiser caps
/// `hollow` at 0.95, so a tyre drawn as a bored band cannot be thinner than
/// 5 % of the radius: this is as thin as it may be with a little room.
const TYRE: f32 = 0.055;
/// The tread's half-width over the wheel's radius - narrow, the brief's.
const TREAD: f32 = 0.055;

/// How far a nave stands proud of the spoke plane each way, over the wheel's
/// radius, at its plain size.
pub(super) const NAVE_HALF_LENGTH: f32 = 0.30;

/// How a wheel is drawn.
#[derive(Clone, Copy, Debug)]
pub(super) struct WheelStyle {
    pub(super) spokes: usize,
    /// How wide a spoke is at the nave, over the wheel's radius.
    pub(super) broad: f32,
    /// An iron tyre band round the felloe, or the bare felloe.
    pub(super) tyre: bool,
    /// The nave's size over its plain one.
    pub(super) nave: f32,
}

/// The wagon wheel: twelve spokes, an iron tyre, a plain nave.
pub(super) const WAGON_WHEEL: WheelStyle = WheelStyle {
    spokes: 12,
    broad: 0.085,
    tyre: true,
    nave: 1.0,
};

/// Which way a wheel's turned parts face: outboard on both sides, like the
/// roadster's. `-0.0` counts as the right-hand side, as `+0.0` does.
fn side(x: f32) -> f32 {
    if x < 0.0 { -1.0 } else { 1.0 }
}

/// Spokes and nave of a wheel of radius `r` round the origin, looking along
/// +Z: tapered spokes let into the felloe, a turned nave with two iron bands,
/// and on a wagon somebody has painted a line down every spoke.
fn star(f: &Fit, r: f32, style: WheelStyle) -> Work {
    let p = f.p;
    let r_f = if style.tyre { r * (1.0 - TYRE) } else { r };
    let r_in = r_f - r * FELLOE * 0.5;
    let (hr, hl) = (r * 0.165 * style.nave, r * NAVE_HALF_LENGTH * style.nave);
    let (from, deep) = (hr * 0.6, r * 0.055);
    let long = r_in - from;
    let mut spoke = Work::new();
    spoke.stump(
        p.wheel,
        [r * style.broad, long, deep],
        [0.0, from + long / 2.0, 0.0],
        UPRIGHT,
        0.42,
    );
    if f.o != OrnatenessTier::Plain {
        spoke.block(
            p.gilt,
            [
                (r * style.broad * 0.24).max(0.006),
                long * 0.46,
                deep * 0.98,
            ],
            [0.0, from + long * 0.50, 0.0],
        );
    }
    let axis = along(Vec3::Z);
    let mut w = Work::new();
    w.dialled(&spoke, style.spokes)
        .drum(p.wheel, [hr, hl * 1.50], [0.0, 0.0, 0.0], axis, 0.18)
        .drum(
            stock::IRON,
            [hr * 0.62, hl * 1.92],
            [0.0, 0.0, hl * 0.04],
            axis,
            0.0,
        );
    for z in [-0.42f32, 0.40] {
        w.drum(
            stock::IRON,
            [hr * 1.04, hl * 0.16],
            [0.0, 0.0, z * hl],
            axis,
            0.0,
        );
    }
    w.drum(
        p.gilt,
        [hr * 0.44, hl * 0.10],
        [0.0, 0.0, hl * 0.99],
        axis,
        0.3,
    );
    w
}

/// Her wheel drawn whole, looking along +Z, for one that does not turn: a
/// spare.
pub(super) fn spare(f: &Fit, r: f32, style: WheelStyle) -> Work {
    let mut w = star(f, r, style);
    w.annulus(f.p.wheel, [r * 0.885, r * 0.125, r * 0.10], 20, 0.0)
        .annulus(stock::IRON, [r * 0.968, r * 0.055, r * 0.085], 20, 0.0);
    w
}

/// The turn that lays what looks along +Z across the machine, outboard on
/// the side `s`.
pub(super) fn outboard(s: f32) -> Quat {
    Quat::from_rotation_y(s * FRAC_PI_2)
}

/// Every wheel of the plan, drawn in `style`.
///
/// The iron tyre and the felloe are Lathe BANDS bored with `hollow`, so their
/// end caps are annuli and the ground shows between the spokes; what is
/// inside them is one drawing.
pub(super) fn wheels(kids: &mut Vec<Generator>, f: &Fit, style: WheelStyle) {
    for (at, r) in f.plan.wheels() {
        let lay = quat_z(-side(at[0]) * FRAC_PI_2);
        let hw = dim(r * TREAD);
        let r_f = if style.tyre { r * (1.0 - TYRE) } else { r };
        let band = |r: f32, hw: f32, m, bore: f32| {
            let run = [(r, -hw), (r, hw)];
            turned(&run, 36, false, m, at, lay, bore, [0.0, 1.0])
        };
        let mut parts = Vec::new();
        if style.tyre {
            let bore = (r_f * 0.995 / r).min(0.95);
            parts.push(band(r, hw * 0.92, &f.c.iron, bore));
        }
        let bore = (r_f - r * FELLOE) / (r_f * 1.004);
        parts.push(band(r_f * 1.004, hw, &f.c.wheel, bore));
        // The drawing stands in the machine's frame, as every part does that
        // is handed to a road wheel.
        let mut inside = Work::new();
        inside.put(&star(f, r, style), Vec3::ZERO, outboard(side(at[0])));
        for mut part in bound(&[inside]) {
            part.transform.translation.0 = at;
            parts.push(part);
        }
        // Rolling, and steering on the front axle (#1604).
        kids.push(super::super::road_wheel(
            at,
            r,
            f.plan.steers(at),
            parts,
            &f.c.iron,
        ));
    }
}

/// An iron axle hub to hub at each axle's own height, and a timber bolster
/// from it up into the floor - so the bed stands ON its running gear whatever
/// the seed's wheels and beltline. `bolster` is the bolster's `[width,
/// depth]` as fractions of the half width and of the length.
pub(super) fn axles(w: &mut Work, f: &Fit, bolster: [f32; 2], top: f32) {
    let (l, k) = (f.plan.length, f.k);
    let half_track = f.plan.track * 0.5;
    let lines = f.plan.axle_lines();
    for &(z, y) in &lines {
        w.rod(
            stock::IRON,
            [-half_track, y, z],
            [half_track, y, z],
            l * 0.011,
            0.0,
        );
        let bot = y - l * 0.006;
        let h = (top - bot).max(l * 0.022);
        let wide = f.plan.half_w() * bolster[0];
        w.block(
            f.p.timber,
            [wide, h, l * bolster[1]],
            [0.0, top - h * 0.5, z],
        );
        // Iron straps down it.
        for s in [-1.0f32, 1.0] {
            w.block(
                stock::IRON,
                [0.030 * k, h + 0.006 * k, l * bolster[1] + 0.010 * k],
                [s * wide * 0.36, top - h * 0.5, z],
            );
        }
    }
    // The perch: the long timber from the one bolster to the other.
    if let [(fz, fy), (az, ay)] = lines[..] {
        let y = |a: f32| (a + top) * 0.5;
        w.bar(f.p.timber, [0.0, y(fy), fz], [0.0, y(ay), az], 0.052 * k);
    }
}
