//! What her prims carry: the frames of her canopy and the light in it, the
//! seams of her skin, the inlets and louvres of her fairing, the grips of her
//! rotors and the plate between them, the rims of her shroud, and the shoes
//! and boards on her skids.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use bevy::math::{Quat, Vec3};

use crate::pds::generator::Generator;
use crate::seeded_defaults::WearTier;

use super::super::super::craftwork::air_loads::{
    blade_paint, handle, louvres, rotor_head, shown, steps, swash_plate,
};
use super::super::super::craftwork::{UPRIGHT, Work, along, stock};
use super::super::dim;
use super::fuselage::{BULKHEAD, CANOPY, EAVE, FAIRING, FAIRING_SINK, FAIRING_SQUASH, SILL, TIP};
use super::skids::{BOARD_Y, CROSS_Z, SKID_R, board_x, track};
use super::{Fit, cabin, fuselage, rotor, tail};

/// Hang on each hub that turns what turns with it.
pub(super) fn turning(kids: &mut [Generator], f: &Fit) {
    for hub in kids.iter_mut() {
        let Some(spin) = hub.spin.as_ref() else {
            continue;
        };
        let gear = if spin.axis.0[2] != 0.0 {
            pusher(f)
        } else {
            // The upper one turns the other way, and has a cap.
            blades(f, hub.children.len() > 1 + rotor::BLADES as usize)
        };
        hub.children.push(gear.here());
    }
}

/// How far up between her two rotors the plate is.
const PLATE: f32 = 0.62;

/// A rotor's grips and the paint on its blades.
fn blades(f: &Fit, upper: bool) -> Work {
    let plan = f.plan;
    let coats = [f.p.metal, f.p.dark, f.p.metal];
    let n = rotor::BLADES as usize;
    let offset = if upper { PI / n as f32 } else { 0.0 };
    // The upper one's links stand on the plate between the two, the lower
    // one's on the mast's boot.
    let foot = if upper {
        [0.064, rotor::ROTOR_GAP * (1.0 - PLATE)]
    } else {
        [0.060, 0.036]
    };
    let mut w = Work::new();
    w.put(
        &rotor_head(coats, n, plan.len(0.24), foot.map(|v| plan.len(v))),
        Vec3::ZERO,
        Quat::from_rotation_y(offset),
    );
    let paint = blade_paint(
        [if upper { f.p.second } else { f.p.accent }, f.p.metal],
        plan.len(rotor::ROTOR_R),
        plan.len(rotor::BLADE_CHORD),
        dim(plan.len(rotor::BLADE_THICK)),
    );
    // The edge that trails is the other one on the one that turns back.
    let over = Quat::from_rotation_x(if upper { PI } else { 0.0 });
    for i in 0..n {
        let turn = Quat::from_rotation_y(TAU * i as f32 / n as f32 + offset)
            * Quat::from_rotation_z(rotor::CONING_DEG.to_radians())
            * over;
        w.put(&paint, Vec3::ZERO, turn);
    }
    w
}

/// Her pusher's plate and the tips of its five blades.
fn pusher(f: &Fit) -> Work {
    let plan = f.plan;
    let mut w = Work::new();
    w.drum(
        f.p.dark,
        [plan.len(0.062), plan.len(0.016)],
        [0.0; 3],
        along(Vec3::Z),
        0.0,
    );
    for i in 0..tail::PROP_BLADES {
        let turn = Quat::from_rotation_z(-TAU * i as f32 / tail::PROP_BLADES as f32)
            * Quat::from_rotation_y(tail::PROP_PITCH_DEG.to_radians());
        let mut one = Work::new();
        one.block(
            f.p.accent,
            [
                plan.len(tail::PROP_CHORD) + 0.004,
                plan.len(0.034),
                dim(plan.len(tail::PROP_THICK)) + 0.004,
            ],
            [0.0, plan.len(tail::PROP_R - 0.018), 0.0],
        );
        w.put(&one, Vec3::ZERO, turn);
    }
    w
}

/// The frames of her canopy and her cabin's panes, and the light in them.
pub(super) fn frames(w: &mut Work, f: &Fit) {
    let k = f.k;
    let z = |v: f32| f.z(v);
    let frame = f.p.frame;
    let size = [0.020 * k, 0.012 * k];
    let hoop = |at: f32, from: f32, to: f32, n: usize| steps([z(at), from], [z(at), to], n);
    // The two hoops her roof ends at, the nose ring, and a post raked
    // forward either side that runs on over her crown.
    f.shell.lines(
        w,
        f.p.body,
        &hoop(CANOPY - 0.035, SILL, EAVE + 0.06, 3),
        [0.066 * k, 0.014 * k],
        -0.001,
    );
    f.shell
        .lines(w, frame, &hoop(CANOPY, SILL, FRAC_PI_2, 5), size, 0.002);
    f.shell
        .lines(w, frame, &hoop(TIP, SILL, FRAC_PI_2, 3), size, 0.001);
    f.shell
        .lines(w, frame, &hoop(BULKHEAD, SILL, EAVE, 2), size, 0.002);
    let raked = steps([z(1.300), SILL], [z(1.090), FRAC_PI_2], 4);
    f.shell
        .lines(w, frame, &raked, [0.016 * k, 0.012 * k], 0.002);
    let sill = steps([z(BULKHEAD), SILL], [z(TIP), SILL], 6);
    f.shell
        .lines(w, frame, &sill, [0.020 * k, 0.014 * k], 0.001);
    let eave = steps([z(BULKHEAD), EAVE], [z(CANOPY - 0.06), EAVE], 2);
    f.shell
        .lines(w, frame, &eave, [0.016 * k, 0.012 * k], 0.001);
    // A post amid her long side pane.
    f.shell.lines(
        w,
        frame,
        &hoop(0.610, SILL, EAVE, 2),
        [0.014 * k, 0.012 * k],
        0.001,
    );
    let spine = steps([z(CANOPY), FRAC_PI_2], [z(TIP), FRAC_PI_2], 4);
    f.shell
        .line(w, f.p.body, &spine, 1.0, [0.034 * k, 0.012 * k], 0.002);
    for side in [1.0f32, -1.0] {
        for (from, to, wide, n) in [
            ([0.975f32, 1.25f32], [1.100f32, SILL], 0.044f32, 2usize),
            ([1.035, 1.10], [1.140, SILL], 0.015, 2),
            ([1.225, 1.10], [1.352, SILL], 0.026, 2),
            ([0.445, EAVE], [0.550, SILL], 0.034, 1),
            ([0.655, EAVE], [0.760, SILL], 0.034, 1),
            ([0.705, EAVE], [0.810, SILL], 0.013, 1),
        ] {
            let run = [[z(from[0]), from[1]], [z(to[0]), to[1]]];
            f.shell.glint(w, f.p.glint, run, side, wide * k, n);
        }
    }
}

/// What is let into her skin.
pub(super) fn panels(w: &mut Work, f: &Fit) {
    let k = f.k;
    let z = |v: f32| f.z(v);
    let seam = [0.005, 0.005];
    for side in [1.0f32, -1.0] {
        // The chin windows.
        let chin = [[z(1.030), z(1.290)], [-1.10, -0.46]];
        f.shell.field(w, f.p.glass, chin, side, [2, 2], 0.005);
        // The door under each pane, its handle, and the rail it slides on.
        for at in [BULKHEAD + 0.02, CANOPY - 0.07] {
            let line = steps([z(at), SILL], [z(at), -0.78], 2);
            f.shell.line(w, f.p.dark, &line, side, seam, 0.001);
        }
        let foot = steps([z(BULKHEAD + 0.02), -0.78], [z(CANOPY - 0.07), -0.78], 2);
        f.shell.line(w, f.p.dark, &foot, side, seam, 0.001);
        let rail = steps([z(-0.050), 0.13], [z(BULKHEAD - 0.01), 0.10], 2);
        f.shell
            .line(w, f.p.metal, &rail, side, [0.012 * k, 0.012 * k], 0.004);
        let run = [[z(0.790), -0.30], [z(0.838), -0.30]];
        f.shell
            .line(w, f.p.metal, &run, side, [0.014 * k, 0.014 * k], 0.004);
        let at = [z(BULKHEAD - 0.045), 0.42];
        w.put(
            &handle(f.p.metal, 0.090 * k),
            f.shell.at(at, side, 0.0),
            shown(f.shell.out(at, side)),
        );
        // A ring round her cone, and a dart of her second hue down it.
        let ring = steps([z(-0.300), -FRAC_PI_2], [z(-0.300), FRAC_PI_2], 8);
        f.shell
            .line(w, f.p.dark, &ring, side, [0.005, 0.007], 0.0020);
        let dart = steps([z(-0.330), 0.45], [z(-1.080), 0.30], 3);
        f.shell
            .line(w, f.p.second, &dart, side, [0.040 * k, 0.005], 0.001);
        let small = steps([z(-0.330), 0.95], [z(-0.900), 0.78], 2);
        f.shell
            .line(w, f.p.second, &small, side, [0.016 * k, 0.005], 0.001);
    }
}

/// What stands on her: her fairing's inlets and louvres, her exhausts' lips,
/// the plate between her rotors, her shroud's rims and her fins' hinges.
pub(super) fn works(w: &mut Work, f: &Fit) {
    let (plan, k) = (f.plan, f.k);
    let on_fairing = |i: usize, turn: f32, side: f32| {
        let (z, r) = FAIRING[i];
        let (s, c) = turn.sin_cos();
        f.v(
            side * r * c,
            plan.crown(z) - FAIRING_SINK + r * s * FAIRING_SQUASH,
            z,
        )
    };
    for side in [1.0f32, -1.0] {
        // An inlet either side of the hump, its mouth ahead.
        let ahead = Vec3::new(side * 0.42, 0.10, 1.0).normalize();
        let at = on_fairing(2, 0.62, side) + ahead * 0.010 * k;
        w.drum(
            f.p.metal,
            [0.042 * k, 0.050 * k],
            at.to_array(),
            along(ahead),
            0.0,
        )
        .drum(
            stock::SHADE,
            [0.034 * k, 0.054 * k],
            at.to_array(),
            along(ahead),
            0.0,
        );
        let out = Vec3::new(side, 0.55, 0.0).normalize();
        w.put(
            &louvres(f.p.metal, [0.170 * k, 0.056 * k], 4),
            on_fairing(4, 0.62, side) + Vec3::Z * 0.030 * k,
            shown(out),
        );
        // The lips of her exhausts.
        let (mid, axis) = fuselage::exhaust_line(plan, side);
        let mouth = mid + axis * plan.len(0.050);
        w.drum(
            f.p.metal,
            [plan.len(0.036), 0.014 * k],
            (mouth - axis * 0.010 * k).to_array(),
            along(axis),
            0.0,
        )
        .drum(
            stock::SHADE,
            [plan.len(0.024), 0.010 * k],
            (mouth - axis * 0.002 * k).to_array(),
            along(axis),
            0.0,
        );
    }
    // The plate between the rotors with its rods, and the mast's boot.
    let coats = [f.p.metal, f.p.dark, stock::LIME];
    let [low, high] = rotor::hubs(plan).map(Vec3::from);
    w.put(
        &swash_plate(coats, plan.len(0.066), plan.len(0.110)),
        low.lerp(high, PLATE),
        Quat::IDENTITY,
    )
    .drum(
        f.p.second,
        [plan.len(0.052), plan.len(0.040)],
        low.lerp(high, 0.30).to_array(),
        UPRIGHT,
        0.30,
    )
    .drum(
        f.p.dark,
        [plan.len(0.062), plan.len(0.036)],
        (low - Vec3::Y * plan.len(0.052)).to_array(),
        UPRIGHT,
        0.25,
    );
    // The shroud's two rims and its rivets' band.
    let (mid, r, half) = tail::duct(plan);
    let mid = Vec3::from(mid);
    let sides = 16;
    for (dz, coat) in [
        (half - 0.008 * k, f.p.accent),
        (-half + 0.012 * k, f.p.metal),
    ] {
        let mut one = Work::new();
        let wide = 2.0 * r * (PI / sides as f32).tan() + 0.004;
        one.block(coat, [wide, 0.008, 0.016 * k], [0.0, r, dz]);
        for i in 0..sides {
            let turn = Quat::from_rotation_z(TAU * (i as f32 + 0.5) / sides as f32);
            w.put(&one, mid, turn);
        }
    }
    // Her fins: the hinge of each rudder, its horn, and the elevator's line.
    for side in [1.0f32, -1.0] {
        let (at, turn) = tail::fin(plan, side);
        let mut one = Work::new();
        one.block(
            f.p.dark,
            [plan.len(0.022) + 0.004, plan.len(0.330), 0.006],
            [0.0, -plan.len(0.050), -plan.len(0.055)],
        )
        .block(
            f.p.metal,
            [0.014 * k, 0.012 * k, 0.050 * k],
            [-side * plan.len(0.014), -plan.len(0.020), -plan.len(0.070)],
        );
        w.put(
            &one,
            Vec3::from(at),
            Quat::from_xyzw(turn[0], turn[1], turn[2], turn[3]),
        );
    }
    let y = tail::stab_y(plan);
    w.block(
        f.p.dark,
        [plan.len(0.780), plan.len(0.024) + 0.004, 0.006],
        plan.at_off(0.0, y, tail::STAB_Z, -0.050),
    );
    // A tail skid under her cone, and a whip on her back.
    let z = -1.420f32;
    let foot = f.v(0.0, plan.sill(z) + 0.010, z);
    w.line(
        f.p.metal,
        &[
            foot + Vec3::Z * 0.100 * k,
            foot + Vec3::new(0.0, -0.090, -0.020) * k,
            foot + Vec3::new(0.0, -0.100, -0.090) * k,
        ],
        0.007 * k,
    );
    let foot = f.v(0.0, plan.crown(-0.260) - 0.004, -0.260);
    w.drum(
        f.p.dark,
        [0.014 * k, 0.026 * k],
        foot.to_array(),
        UPRIGHT,
        0.3,
    )
    .rod(
        f.p.dark,
        foot.to_array(),
        (foot + Vec3::new(0.0, 0.120, -0.100) * k).to_array(),
        0.004 * k,
        0.0,
    );
}

/// What is clamped to her skids, drawn rigid off her cabin's rear as they
/// are.
pub(super) fn skids(w: &mut Work, f: &Fit) {
    let (plan, k) = (f.plan, f.k);
    let x = track(plan);
    let v = |x: f32, y: f32, z: f32| Vec3::from(cabin(plan, x, y, z));
    for side in [1.0f32, -1.0] {
        for z in [-0.220f32, 0.460] {
            w.block(
                f.p.dark,
                [0.028 * k, 0.012 * k, 0.190 * k],
                v(side * x, 0.0065, z).to_array(),
            );
        }
        for z in CROSS_Z {
            w.drum(
                f.p.dark,
                [plan.len(SKID_R + 0.007), 0.040 * k],
                v(side * x, SKID_R + 0.007, z).to_array(),
                along(Vec3::Z),
                0.0,
            );
        }
        let bx = side * board_x(plan);
        let size = [0.134 * k, plan.len(0.600)];
        f.slats(w, [f.p.metal, f.p.dark], v(bx, BOARD_Y, 0.460), size, 3);
        for z in [0.170f32, 0.750] {
            w.rod(
                f.p.metal,
                v(side * x, 0.026, z).to_array(),
                v(side * (x - 0.012), BOARD_Y - 0.012, z).to_array(),
                0.007 * k,
                0.0,
            );
        }
    }
}

/// What a hard life leaves on her.
pub(super) fn mended(w: &mut Work, f: &Fit) {
    let plates = [
        ([-0.200, -0.070, -0.50, -0.20], 1.0, 0.0),
        ([0.100, 0.230, -0.75, -0.35], -1.0, 0.0),
        ([-0.640, -0.500, -0.60, -0.10], -1.0, 0.0),
        ([0.040, 0.160, 0.75, 1.10], 1.0, 0.0),
        ([-1.050, -0.920, -0.60, -0.05], 1.0, 0.0),
    ];
    f.plates(w, &plates);
    if f.wear == WearTier::Battered {
        let z = |v: f32| f.z(v);
        for line in [
            [[z(1.000), 0.85], [z(1.120), 0.35]],
            [[z(1.010), 0.35], [z(1.100), 0.88]],
        ] {
            let line = steps(line[0], line[1], 3);
            f.shell
                .line(w, stock::CORK, &line, -1.0, [0.020 * f.k, 0.004], 0.0);
        }
    }
}
