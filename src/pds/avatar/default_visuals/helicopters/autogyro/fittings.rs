//! What her prims carry: her engine's cylinders and leads, the hub and the
//! tips of her airscrew, her rotor's grips and paint, her wheels' discs, the
//! collars and wires of her pylon, her gear's springs, the rigging of her
//! tail, and the ribs under her cloth.
//!
//! What turns is hung on the hub that turns it ([`turning`]); what stands
//! still is drawn level and turned with her by her stance ([`works`]); and
//! what lies on her skin is drawn on her skin as she stands ([`skin`]).

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use bevy::math::{Quat, Vec3};

use crate::pds::generator::Generator;

use super::super::super::craftwork::air_loads::{
    blade_paint, louvres, radial_cylinder, rotor_head, shown, steps,
};
use super::super::super::craftwork::{UPRIGHT, Work, along, device, fp4, stock};
use super::super::dim;
use super::{Fit, engine, gear, rotor, stance, tail};

/// Hang on each hub that turns what turns with it.
pub(super) fn turning(kids: &mut [Generator], f: &Fit) {
    for hub in kids.iter_mut() {
        let Some(axis) = hub.spin.as_ref().map(|s| s.axis.0) else {
            continue;
        };
        // The tail wheel rolls on a hub inside the one that steers it, and is
        // let be: it is as large as a fist.
        let rolls = hub.children.len() == 2;
        let gear = match axis {
            [0.0, 0.0, _] => airscrew(f),
            [_, 0.0, 0.0] => wheel(f),
            _ if rolls || hub.children.len() == 1 => continue,
            _ => blades(f),
        };
        hub.children.push(gear.here());
    }
}

/// Her rotor's grips, and the paint and the weights at its blades' tips.
fn blades(f: &Fit) -> Work {
    let plan = f.plan;
    let coats = [f.p.metal, f.p.dark, f.p.metal];
    let n = rotor::BLADES as usize;
    let mut w = Work::new();
    w.put(
        &rotor_head(
            coats,
            n,
            plan.len(0.26),
            [0.056, 0.016].map(|v| plan.len(v)),
        ),
        Vec3::ZERO,
        Quat::IDENTITY,
    );
    let paint = blade_paint(
        [f.p.accent, f.p.metal],
        plan.len(rotor::ROTOR_R),
        plan.len(rotor::BLADE_CHORD),
        dim(plan.len(rotor::BLADE_THICK)),
    );
    for i in 0..n {
        let turn = Quat::from_rotation_y(TAU * i as f32 / n as f32)
            * Quat::from_rotation_x(rotor::BLADE_PITCH_DEG.to_radians());
        w.put(&paint, Vec3::ZERO, turn);
    }
    w
}

/// Her airscrew's plate and bolts, and the brass its blades are tipped with.
fn airscrew(f: &Fit) -> Work {
    let plan = f.plan;
    let mut w = Work::new();
    let ahead = along(Vec3::Z);
    w.drum(
        f.p.dark,
        [plan.len(0.056), plan.len(0.012)],
        [0.0, 0.0, plan.len(0.004)],
        ahead,
        0.0,
    );
    for side in [0.0f32, PI] {
        let blade = Quat::from_rotation_z(side)
            * Quat::from_rotation_y(engine::BLADE_PITCH_DEG.to_radians());
        let mut one = Work::new();
        let far = engine::BLADE_OUT + engine::BLADE[1] / 2.0;
        let chord = engine::BLADE[0];
        let thick = plan.len(engine::BLADE[2]);
        one.stump(
            stock::BRASS,
            [
                plan.len(chord * (1.0 - engine::BLADE_TAPER * 0.84)) + 0.005,
                plan.len(0.060),
                thick + 0.005,
            ],
            [0.0, plan.len(far - 0.029), 0.0],
            UPRIGHT,
            0.10,
        )
        .block(
            f.p.accent,
            [
                plan.len(chord * 0.80) + 0.004,
                plan.len(0.018),
                thick + 0.004,
            ],
            [0.0, plan.len(far - 0.110), 0.0],
        );
        w.put(&one, Vec3::ZERO, blade);
    }
    w
}

/// A main wheel's disc, its painted ring and its cap, on both faces.
fn wheel(f: &Fit) -> Work {
    let plan = f.plan;
    let mut w = Work::new();
    let across = along(Vec3::X);
    w.drum(
        f.p.second,
        [plan.len(0.094), plan.len(0.042)],
        [0.0; 3],
        across,
        0.0,
    )
    .drum(
        f.p.accent,
        [plan.len(0.074), plan.len(0.048)],
        [0.0; 3],
        across,
        0.0,
    )
    .drum(
        f.p.second,
        [plan.len(0.026), plan.len(0.092)],
        [0.0; 3],
        across,
        0.0,
    );
    // The hole one pumps it up through: the disc is seen to turn.
    for side in [1.0f32, -1.0] {
        w.drum(
            f.p.dark,
            [plan.len(0.014), plan.len(0.006)],
            [side * plan.len(0.0225), plan.len(0.083), 0.0],
            across,
            0.0,
        );
    }
    w
}

/// What stands still, drawn level.
pub(super) fn works(w: &mut Work, f: &Fit) {
    nose(w, f);
    pylon(w, f);
    legs(w, f);
    rigging(w, f);
}

/// The radial: every cylinder's fins, rods and lead, the ring that takes its
/// smoke, and the plate and the magnetos before it.
fn nose(w: &mut Work, f: &Fit) {
    let (plan, g) = (f.plan, f.plan.girth());
    let (_, yc, _) = plan.stations().next().expect("the fuselage has stations");
    let middle = f.v(0.0, yc, engine::CRANK_Z);
    let one = radial_cylinder(
        [f.p.metal, stock::SHADE],
        plan.len(engine::CYL_R * g),
        plan.len(engine::CYL_LEN * g),
        3,
    );
    let n = engine::CYLINDERS as usize;
    for i in 0..n {
        let turn = Quat::from_rotation_z(TAU * i as f32 / n as f32);
        let out = turn * Vec3::Y * plan.len(engine::CYL_RING * g);
        w.put(&one, middle + out, turn).drum(
            f.p.dark,
            [plan.len(engine::CYL_R * g), plan.len(engine::CYL_LEN * g)],
            (middle + out).to_array(),
            fp4(turn),
            0.0,
        );
    }
    let ahead = along(Vec3::Z);
    w.drum(
        f.p.second,
        [plan.len(0.058 * g), plan.len(0.020)],
        (middle + Vec3::Z * plan.len(0.080 * g)).to_array(),
        ahead,
        0.2,
    );
    // The straps round her cowl, and the clips that close it.
    for z in [engine::COWL_Z[0] + 0.030, engine::COWL_Z[1] - 0.030] {
        let r = plan.len(engine::COWL_R * g);
        let mut rim = Work::new();
        let sides = 14;
        let wide = 2.0 * r * (PI / sides as f32).tan() + 0.004;
        rim.block(f.p.metal, [wide, 0.006, 0.014 * f.k], [0.0, r + 0.001, 0.0]);
        for i in 0..sides {
            w.put(
                &rim,
                f.v(0.0, yc, z),
                Quat::from_rotation_z(TAU * (i as f32 + 0.5) / sides as f32),
            );
        }
    }
    // The stack's lip.
    let rake = Quat::from_rotation_x(engine::EXHAUST_RAKE_DEG.to_radians());
    let (x, y, z) = engine::exhaust_mouth(plan);
    let mouth = f.v(x, y, z);
    w.drum(
        f.p.metal,
        [plan.len(0.028), 0.014 * f.k],
        (mouth + rake * Vec3::Y * 0.010 * f.k).to_array(),
        fp4(rake),
        0.0,
    )
    .drum(
        stock::SHADE,
        [plan.len(0.017), 0.010 * f.k],
        (mouth + rake * Vec3::Y * 0.002 * f.k).to_array(),
        fp4(rake),
        0.0,
    );
}

/// The pylon's cuffs, the wires across its front legs, and the long stick
/// that hangs from her rotor's head into the after cockpit.
fn pylon(w: &mut Work, f: &Fit) {
    let (plan, k) = (f.plan, f.k);
    let legs = [1.0f32, -1.0].map(|side| {
        let (foot, top) = rotor::front_leg(plan, side);
        (Vec3::from(foot), Vec3::from(top))
    });
    for (foot, top) in legs {
        let way = (top - foot).normalize();
        w.drum(
            f.p.second,
            [plan.len(0.030), 0.046 * k],
            (foot + way * 0.040 * k).to_array(),
            along(way),
            0.25,
        );
    }
    let on = |i: usize, t: f32| legs[i].0.lerp(legs[i].1, t).to_array();
    w.rod(f.p.metal, on(0, 0.12), on(1, 0.72), 0.0032, 0.0).rod(
        f.p.metal,
        on(1, 0.12),
        on(0, 0.72),
        0.0032,
        0.0,
    );
    let head = Vec3::from(rotor::housing_at(plan));
    let lean = rotor::lean();
    let coil = |up: f32| (head + lean * Vec3::Y * plan.len(up)).to_array();
    w.drum(
        f.p.second,
        [plan.len(0.056), 0.016 * k],
        coil(0.044),
        fp4(lean),
        0.0,
    )
    .drum(
        f.p.dark,
        [plan.len(0.056), 0.012 * k],
        coil(-0.040),
        fp4(lean),
        0.0,
    );
    let grip = f.v(0.0, plan.crown(0.47) + 0.055, 0.470);
    let low = head - lean * Vec3::Y * plan.len(0.050) - Vec3::Z * plan.len(0.036);
    let bend = low.lerp(grip, 0.80) + Vec3::Z * 0.030 * k;
    w.line(f.p.metal, &[low, bend, grip], 0.007 * k).block(
        f.p.dark,
        [0.110 * k, 0.018 * k, 0.018 * k],
        grip.to_array(),
    );
}

/// The springs on her shock legs, the cuffs at her hubs and a step on her
/// belly's V.
fn legs(w: &mut Work, f: &Fit) {
    let (plan, k) = (f.plan, f.k);
    for side in [1.0f32, -1.0] {
        let (top, foot) = gear::shock_leg(plan, side);
        let (top, foot) = (Vec3::from(top), Vec3::from(foot));
        let way = (foot - top).normalize();
        let long = top.distance(foot);
        for i in 0..4 {
            let at = top + way * (long * 0.66 + i as f32 * 0.018 * k);
            w.drum(
                [f.p.second, f.p.dark][i % 2],
                [plan.len(0.034), 0.014 * k],
                at.to_array(),
                along(way),
                0.0,
            );
        }
        w.drum(
            f.p.dark,
            [plan.len(0.030), 0.030 * k],
            (top + way * 0.030 * k).to_array(),
            along(way),
            0.0,
        );
    }
}

/// The wires of her tail, the lines to it from the cockpit, and the figure
/// of her mood on either side of her fin.
fn rigging(w: &mut Work, f: &Fit) {
    let (plan, k) = (f.plan, f.k);
    let post = Vec3::from(tail::on_fin(plan, 0.62));
    let belly = f.v(0.0, plan.sill(-1.50) + 0.012, -1.500);
    let (y, _, _) = plan.pod_at(0.18);
    for side in [1.0f32, -1.0] {
        let tip = Vec3::from(tail::on_stabiliser(plan, side * 0.36));
        w.rod(f.p.metal, post.to_array(), tip.to_array(), 0.0030, 0.0)
            .rod(f.p.metal, belly.to_array(), tip.to_array(), 0.0030, 0.0)
            .block(f.p.dark, [0.016 * k, 0.022 * k, 0.026 * k], tip.to_array());
        // Out of her side behind the pilot, and aft to a horn.
        let from = f.v(side * (plan.flank(0.180, y) - 0.004), y, 0.180);
        let horn = Vec3::from(tail::on_stabiliser(plan, side * 0.075)) + Vec3::Y * 0.030 * k;
        w.rod(f.p.metal, from.to_array(), horn.to_array(), 0.0030, 0.0)
            .block(f.p.dark, [0.008 * k, 0.062 * k, 0.018 * k], horn.to_array())
            .block(f.p.dark, [0.016 * k, 0.020 * k, 0.044 * k], from.to_array());
        // The figure, flat on the fin.
        let half = 0.088 * k;
        let at = Vec3::from(tail::on_fin(plan, 0.25)) + Vec3::X * side * tail::fin_half(plan);
        w.put(
            &device::figure(f.out.mood, f.p.figure, half),
            at,
            shown(Vec3::X * side),
        );
    }
}

/// What lies on her skin as she stands: the stringers and the frames under
/// her cloth, the doors, the louvres behind her engine and the filler.
pub(super) fn skin(w: &mut Work, f: &Fit) {
    let k = f.k;
    let z = |v: f32| stance::station(f.plan, v);
    let rib = f.p.body.shade(0.70);
    let thin = [0.007 * k, 0.008];
    for up in [0.02f32, -0.55] {
        let line = steps([z(0.20), up], [z(-1.60), up], 5);
        f.shell.lines(w, rib, &line, thin, 0.0010);
    }
    for at in [-0.45f32, -1.05] {
        let line = steps([z(at), -FRAC_PI_2], [z(at), 0.18], 4);
        f.shell.lines(w, rib, &line, thin, 0.0015);
        let over = steps([z(at), 0.52], [z(at), FRAC_PI_2], 3);
        f.shell.lines(w, rib, &over, thin, 0.0015);
    }
    for side in [1.0f32, -1.0] {
        // A door to each cockpit, its handle, and the step under it.
        for (aft, fore) in super::fuselage::COCKPITS {
            let [a, b] = [aft + 0.05, fore - 0.03].map(z);
            let (low, high) = (-0.42, 0.16);
            for line in [
                [[a, low], [a, high]],
                [[b, low], [b, high]],
                [[a, low], [b, low]],
                [[a, high], [b, high]],
            ] {
                f.shell
                    .line(w, f.p.dark, &line, side, [0.005, 0.005], 0.001);
            }
            let hand = [[a + 0.012, 0.04], [a + 0.050, 0.04]];
            f.shell
                .line(w, stock::BRASS, &hand, side, [0.012 * k, 0.014 * k], 0.005);
        }
        let vent = [z(1.045), -0.02];
        w.put(
            &louvres(f.p.metal, [0.085 * k, 0.085 * k], 4),
            f.shell.at(vent, side, 0.0),
            shown(f.shell.out(vent, side)),
        );
    }
    let cap = [z(1.045), FRAC_PI_2];
    let up = f.shell.out(cap, 1.0);
    w.drum(
        stock::BRASS,
        [0.024 * k, 0.026 * k],
        f.shell.at(cap, 1.0, 0.008 * k).to_array(),
        along(up),
        0.12,
    );
}

/// The plates and the tape of a hard life.
pub(super) fn mended(w: &mut Work, f: &Fit) {
    let plates = [
        ([-0.72, -0.60, -0.42, -0.05], 1.0),
        ([-0.30, -0.16, -0.46, -0.08], -1.0),
        ([-1.12, -0.98, -0.50, -0.05], -1.0),
        ([-0.02, 0.12, -0.50, -0.08], 1.0),
    ];
    // Read in the stations of her stance.
    let n = match f.wear {
        crate::seeded_defaults::WearTier::Pristine => 0,
        crate::seeded_defaults::WearTier::Worn => 2,
        crate::seeded_defaults::WearTier::Battered => 4,
    };
    for (i, ([z0, z1, u0, u1], side)) in plates.into_iter().take(n).enumerate() {
        let coat = [stock::CORK, stock::HEMP][i % 2];
        let z = [z0, z1].map(|z| stance::station(f.plan, z));
        f.shell.field(w, coat, [z, [u0, u1]], side, [2, 2], 0.004);
        // Its stitches.
        for u in [u0 + 0.03, u1 - 0.03] {
            f.shell.line(
                w,
                stock::SHADE,
                &[[z[0], u], [z[1], u]],
                side,
                [0.004, 0.006],
                0.005,
            );
        }
    }
}
