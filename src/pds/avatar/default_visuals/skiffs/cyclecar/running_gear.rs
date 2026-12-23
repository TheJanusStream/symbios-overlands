//! The cyclecar's running gear: the stub axles that carry the front pair, the
//! trailing fork and the spat over the single rear wheel, and the three
//! wheels.
//!
//! Every wheel is carried and every arm ends inside its rim, at the hub (the
//! roadster's missing axles were the epic's first complaint, #1364). A wheel
//! is a tyre bent from one tube and what turns inside it, drawn
//! ([`web`]): wire on an aeroplane's cousin, spokes on a leaf, a disc on the
//! two that never saw a workshop.

use bevy::math::{Quat, Vec3};

use crate::pds::generator::Generator;
use crate::pds::types::Fp3;

use super::super::super::common::{prim, sweep, with_cut};
use super::super::super::craftwork::machine_loads::{
    Web, brake, dimmed, mounted, ring as bent, web, whitewall,
};
use super::super::super::craftwork::{UPRIGHT, Work, fp4, stock};
use super::{
    Dress, FAIRING_CLEAR, FAIRING_DROP, Fit, NEAR, TYRE_W, dim, fairing, outboard, side, spat_cut_y,
};
use crate::seeded_defaults::{OrnatenessTier, WearTier};

/// The stub axles' tube radius, as a fraction of the length.
const ARM_R: f32 = 0.0110;

/// The spat's half-width over the tyre's.
const SPAT_W: f32 = 2.10;

/// The front pair hang on swept stub axles: a lower and an upper arm a side,
/// each a V from two points inside the pod's flank out to the hub, ending
/// inside the rim - and a coil between the two.
pub(super) fn stub_axles(w: &mut Work, f: &Fit) {
    let plan = f.plan;
    let l = plan.length;
    let a = plan.axle(true);
    let half_track = plan.track * 0.5;
    let reach = plan.depth() * 0.85;
    let v = Vec3::new;
    for s in [-1.0f32, 1.0] {
        let hub_x = s * (half_track - 0.55 * a.w);
        for (dy, rr) in [(-0.012 * l, ARM_R), (0.020 * l, ARM_R * 0.85)] {
            let yy = (a.y + dy).clamp(-reach, reach);
            let inside = |dz: f32| v(s * plan.side_at(a.z + dz, yy) * 0.90, yy, a.z + dz);
            let arm = [
                inside(-0.055 * l),
                v(hub_x, a.y + dy, a.z),
                inside(0.055 * l),
            ];
            w.line(stock::IRON, &arm, rr * l);
        }
        // The coil: from the lower arm up to the flank.
        let flank = plan.side_at(a.z, a.y + 0.055 * l);
        let foot = v(s * (flank * 0.35 + half_track * 0.65), a.y - 0.008 * l, a.z);
        let head = v(s * flank * 0.96, a.y + 0.062 * l, a.z);
        w.rod(
            stock::IRON,
            foot.to_array(),
            head.to_array(),
            0.0055 * l,
            0.0,
        );
        for i in 1..5 {
            let at = foot.lerp(head, 0.10 + 0.15 * i as f32);
            w.drum(
                f.p.bright,
                [0.0115 * l, 0.0055 * l],
                at.to_array(),
                fp4(Quat::from_rotation_arc(
                    Vec3::Y,
                    (head - foot).normalize_or(Vec3::Y),
                )),
                0.0,
            );
        }
    }
}

/// What carries the single wheel: a trailing fork out of the pod's belly to
/// the hub, one leg a side of the tyre, inside the spat.
pub(super) fn fork(w: &mut Work, f: &Fit) {
    let plan = f.plan;
    let l = plan.length;
    let a = plan.axle(false);
    // The pivot is toward the middle of the machine.
    let fwd = if a.z < 0.0 { 1.0 } else { -1.0 };
    let zp = a.z + fwd * a.r * 1.05;
    let yp = (plan.sill_at(zp) * 0.70).min(a.y + a.r * 0.5);
    for s in [-1.0f32, 1.0] {
        let x = s * a.w * 1.25;
        let leg = [Vec3::new(x, yp, zp), Vec3::new(x, a.y, a.z)];
        w.line(stock::IRON, &leg, 0.010 * l);
    }
}

/// The single wheel's spat: an upper half-pipe swept fore and aft over the
/// tyre on the family's [`fairing`] profile, its cut plane under the axle -
/// in the scheme, or a two-tone's second colour.
pub(super) fn spat(kids: &mut Vec<Generator>, f: &Fit) {
    let plan = f.plan;
    let a = plan.axle(false);
    let y = spat_cut_y(plan);
    // Drawn out aft to a point: ended on the profile's own last station it
    // stood off behind the wheel like a boot.
    let tail = [(-1.72f32, 0.05f32), (-1.38, 0.24)];
    let pts: Vec<([f32; 3], f32)> = tail
        .into_iter()
        .chain(fairing().into_iter().skip(1))
        .map(|(dz, k)| {
            debug_assert!(k > 0.0, "a spat station at {dz} has radius {k}");
            ([0.0, y, a.z + dz * a.r], dim(k * a.r))
        })
        .collect();
    let top = 1.0 + FAIRING_DROP + FAIRING_CLEAR;
    let sx = a.w * SPAT_W / (top * a.r);
    let m = f.c.lower.as_ref().unwrap_or(&f.c.body).clone();
    let mut node = prim(
        with_cut(sweep(&pts, 14, 3, m), [0.0, 0.5], [0.0, 1.0], 0.0),
        [0.0; 3],
        UPRIGHT,
    );
    node.transform.scale = Fp3([sx, 1.0, 1.0]);
    kids.push(node);
}

/// A tyre's lip over its radius.
const LIP: f32 = 0.66;

/// The three wheels on the plan's anchors, the front pair first and then the
/// single rear one. A worn cyclecar's near-front rim - the one the chase
/// quarter shows whole - is bare steel.
pub(super) fn wheels(kids: &mut Vec<Generator>, f: &Fit) {
    let (plan, p) = (f.plan, f.p);
    let style = match f.kit.dress {
        Dress::Aeroplane => Web::Wire,
        Dress::Leaf => Web::Spoked,
        Dress::Fish | Dress::Seed => Web::Disc,
    };
    for (at, r) in plan.wheels() {
        let half = r * TYRE_W;
        let (tube, ring) = (r * (1.0 - LIP) / 2.0, r * (1.0 + LIP) / 2.0);
        let turn = outboard(at[0]);
        let mut tyre = prim(
            bent(tube, ring, f.c.tyre.clone()),
            at,
            fp4(turn * Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)),
        );
        tyre.transform.scale = Fp3([1.0, half / tube, 1.0]);
        let odd = f.wear != WearTier::Pristine && at[2] > 0.0 && side(at[0]) == NEAR;
        // A lit theme's rims keep their colour and a quarter of their light:
        // three whole wheels aglow are all one sees at dusk.
        let paint = dimmed(if odd { p.odd_rim } else { p.rim }, 0.25);
        let mut inside = web(style, [paint, p.bright], [r * LIP, half], 9);
        if f.ornateness == OrnatenessTier::Ornate {
            let white = whitewall(ring - tube * 0.10, tube * 0.62, half);
            inside.put(&white, Vec3::ZERO, Quat::IDENTITY);
        }
        let mut parts = vec![tyre];
        parts.extend(mounted(
            &[inside, brake([r * LIP, half])],
            Vec3::from(at),
            turn,
        ));
        // Rolling, and the front pair steering (#1604).
        kids.push(super::super::road_wheel(
            at,
            r,
            plan.steers(at),
            parts,
            &f.c.tyre,
        ));
    }
}
