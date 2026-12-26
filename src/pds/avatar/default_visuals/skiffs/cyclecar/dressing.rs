//! The cyclecar's ladder: masses that read at play distance, never trinkets
//! (#1359 F6), and wear where the chase camera looks. Cumulatively:
//!
//! - **Adorned**: a dorsal TAIL FIN drawn up off the pod's tail crown - the
//!   streamliner's fin, and the first thing the chase camera sees;
//! - **Ornate**: CYCLE WINGS as well, an arc over each front tyre and a stay
//!   down to its hub - the Morgan's - and white walls to the tyres;
//! - **Battered**: a PRIMER PATCH on the tail's top.
//!
//! A worn cyclecar's near-front rim in bare steel is drawn with the wheels.
//!
//! And her [`Dress`]: what her skin is worked with and what she wears on her
//! nose, by the theme she was built in.

use std::f32::consts::PI;

use bevy::math::{Quat, Vec3};

use crate::pds::generator::Generator;
use crate::pds::types::Fp3;
use crate::seeded_defaults::{OrnatenessTier, WearTier};

use super::super::super::common::{prim, sweep, with_cut};
use super::super::super::craftwork::machine_loads::{LEAF, Skin, ball, band, glazed, skinned};
use super::super::super::craftwork::{Coat, UPRIGHT, Work, along, faced, stock};
use super::pod::stud;
use super::{Dress, Fit, dim};

/// The tier's masses, then the wear's, then what the dress works into her.
pub(super) fn dress(kids: &mut Vec<Generator>, w: &mut Work, f: &Fit) {
    if f.ornateness >= OrnatenessTier::Adorned {
        tail_fin(kids, w, f);
    }
    if f.ornateness == OrnatenessTier::Ornate {
        cycle_wings(kids, w, f);
    }
    if f.wear == WearTier::Battered {
        patch(w, f);
    }
    match f.kit.dress {
        Dress::Aeroplane => aeroplane(w, f),
        Dress::Leaf => leaf(w, f),
        Dress::Fish => fish(w, f),
        Dress::Seed => seed(w, f),
    }
}

/// The fin's stations, `(z, rise over the crown, radius)` as fractions of the
/// length, from its root over the tail forward to its tip over the tail's
/// end.
const FIN: [(f32, f32, f32); 5] = [
    (-0.160, -0.010, 0.030),
    (-0.260, 0.020, 0.036),
    (-0.360, 0.060, 0.034),
    (-0.430, 0.090, 0.022),
    (-0.460, 0.098, 0.012),
];
/// How thin the fin is over how tall.
const FIN_THIN: f32 = 0.22;

/// The fin's middle, how high it stands there and its half-thickness, at a
/// station of the table.
fn fin_at(f: &Fit, i: usize) -> (Vec3, f32) {
    let (zf, rise, rad) = FIN[i];
    let z = f.plan.at(zf);
    let y = f.plan.crown_at(z) + f.plan.at(rise) - f.plan.at(rad) * 0.4;
    (Vec3::new(0.0, y, z), f.plan.at(rad))
}

/// Adorned: a dorsal fin drawn up off the pod's tail crown and flattened
/// athwartships, facing the chase camera - stiffened on either cheek the way
/// her dress stiffens things.
fn tail_fin(kids: &mut Vec<Generator>, w: &mut Work, f: &Fit) {
    let (p, k) = (f.p, f.k);
    let pts: Vec<([f32; 3], f32)> = (0..FIN.len())
        .map(|i| {
            let (at, r) = fin_at(f, i);
            (at.to_array(), r)
        })
        .collect();
    let mut node = prim(sweep(&pts, 10, 3, f.c.body.clone()), [0.0; 3], UPRIGHT);
    node.transform.scale = Fp3([FIN_THIN, 1.0, 1.0]);
    kids.push(node);
    // Rays over its edge: from the skin up the cheek to just past the tip.
    for i in 1..4 {
        let (at, r) = fin_at(f, i);
        let up = Vec3::new(0.0, 0.90, -0.42).normalize();
        match f.kit.dress {
            Dress::Fish => {
                w.rod(
                    p.trim,
                    (at - up * r * 0.6).to_array(),
                    (at + up * (r * 1.05 + 0.040 * k)).to_array(),
                    0.0085 * k,
                    0.5,
                );
            }
            Dress::Leaf => {
                w.rod(
                    p.trim,
                    (at - up * r * 0.6).to_array(),
                    (at + up * r * 1.02).to_array(),
                    0.0075 * k,
                    0.3,
                );
            }
            Dress::Aeroplane => {
                for e in [-1.0f32, 1.0] {
                    for j in 0..3 {
                        let up = (j as f32 - 0.7) * 0.5 * r;
                        let y = (up / r).abs().min(0.9);
                        let x = e * r * FIN_THIN * (1.0 - y * y).sqrt();
                        stud(
                            w,
                            p.bright,
                            [0.0055 * k, 0.007 * k],
                            (at + Vec3::new(x, up, 0.0), Vec3::X * e),
                        );
                    }
                }
            }
            Dress::Seed => {}
        }
    }
}

/// The cycle wing's arc radius over the tyre's, and the angles its five
/// stations stand at round the hub (degrees, from behind the tyre over its
/// crown to ahead of it).
const WING_ARC: f32 = 1.14;
const WING_AT: [f32; 5] = [170.0, 130.0, 90.0, 52.0, 25.0];
/// How flat the wing's shell is pressed: its node's scale across.
const WING_FLAT: f32 = 3.2;

/// Ornate: a cycle wing over each front tyre - half a tube bent over the
/// tyre's crown from behind it round to ahead of it, open underneath - and a
/// stay from its middle down to the hub, where the stub axle ends.
fn cycle_wings(kids: &mut Vec<Generator>, w: &mut Work, f: &Fit) {
    let plan = f.plan;
    let l = plan.length;
    let a = plan.axle(true);
    let arc_r = a.r * WING_ARC;
    let tube = dim(a.w * 1.38 / WING_FLAT);
    for s in [-1.0f32, 1.0] {
        let x = s * plan.track * 0.5;
        let arc: Vec<([f32; 3], f32)> = WING_AT
            .iter()
            .enumerate()
            .map(|(i, &deg)| {
                let t = deg.to_radians();
                let r = if i % 4 == 0 { tube * 0.86 } else { tube };
                (
                    [x / WING_FLAT, a.y + arc_r * t.sin(), a.z - arc_r * t.cos()],
                    dim(r),
                )
            })
            .collect();
        // It sets out straight up, so the frame's first axis is along the
        // machine and the outer half is a quarter round.
        let mut node = prim(
            with_cut(
                sweep(&arc, 10, 3, f.c.body.clone()),
                [0.25, 0.75],
                [0.0, 1.0],
                0.80,
            ),
            [0.0; 3],
            UPRIGHT,
        );
        node.transform.scale = Fp3([WING_FLAT, 1.0, 1.0]);
        kids.push(node);
        let hub = Vec3::new(s * (plan.track * 0.5 - 1.35 * a.w), a.y, a.z);
        let top = a.y + arc_r + tube * 0.80;
        let stay = [
            Vec3::new(s * plan.track * 0.5, top, a.z),
            Vec3::new(hub.x, top - 0.6 * a.w, a.z),
            hub,
            Vec3::new(s * plan.track * 0.5, a.y, a.z),
        ];
        w.line(stock::IRON, &stay, 0.0065 * l);
    }
}

/// Battered: a panel patched in primer on the tail's top, where the chase
/// camera looks, and riveted down.
fn patch(w: &mut Work, f: &Fit) {
    let (z0, z1) = (f.plan.at(-0.405), f.plan.at(-0.295));
    let inside = Vec3::new(0.0, 0.0, (z0 + z1) / 2.0);
    let on = skinned(
        |u, v| f.on(z0 + (z1 - z0) * v, -0.26 - 0.92 * u, 0.0).0,
        inside,
    );
    glazed(w, f.p.primer, &on, [3, 2], 0.002 * f.k);
    for (u, v) in [
        (0.06, 0.08),
        (0.5, 0.06),
        (0.94, 0.08),
        (0.06, 0.92),
        (0.5, 0.94),
        (0.94, 0.92),
    ] {
        let (at, out) = on.at(u, v);
        stud(
            w,
            stock::IRON,
            [0.007 * f.k, 0.022 * f.k],
            (at + out * 0.006 * f.k, out),
        );
    }
}

/// A moulding on the skin through these `(station, angle)`s, `wide` across:
/// laid in stretches so short that the skin does not rise through them.
fn vein(w: &mut Work, f: &Fit, coat: Coat, way: &[(f32, f32)], wide: f32) {
    let mut path = Vec::new();
    for pair in way.windows(2) {
        let [(z0, a0), (z1, a1)] = [pair[0], pair[1]];
        let run = ((z1 - z0) * 2.4).hypot((a1 - a0) * 0.36);
        let n = (run / 0.060).ceil().max(1.0) as usize;
        for i in 0..n {
            let t = i as f32 / n as f32;
            path.push((z0 + (z1 - z0) * t, a0 + (a1 - a0) * t));
        }
    }
    path.extend(way.last());
    let laid: Vec<(Vec3, Vec3)> = path
        .into_iter()
        .map(|(z, a)| f.on(f.plan.at(z), a, 0.0025 * f.k))
        .collect();
    band(w, coat, &laid, [wide * f.k, 0.009 * f.k]);
}

/// The nose's very end, where a mascot is stepped (m).
fn nose(f: &Fit) -> Vec3 {
    Vec3::new(0.0, 0.0, f.plan.nose_z())
}

/// The aeroplane that never left the ground: joints with their rivets, a pair
/// of louvred cheeks, and a varnished propeller on her nose.
fn aeroplane(w: &mut Work, f: &Fit) {
    let (plan, p, k) = (f.plan, f.p, f.k);
    for zf in [-0.300f32, 0.335] {
        vein(w, f, stock::SHADE, &[(zf, -1.5), (zf, 1.5)], 0.006);
        for i in 0..9 {
            let a = (i as f32 / 4.0 - 1.0) * 1.36;
            for dz in [-0.0085f32, 0.0085] {
                stud(
                    w,
                    p.bright,
                    [0.0058 * k, 0.007 * k],
                    f.on(plan.at(zf + dz), a, 0.002 * k),
                );
            }
        }
    }
    for s in [-1.0f32, 1.0] {
        for i in 0..5 {
            let z = plan.at(0.262 + 0.013 * i as f32);
            let slot: Vec<(Vec3, Vec3)> = [0.86f32, 1.10, 1.34]
                .iter()
                .map(|&a| f.on(z, s * a, 0.001))
                .collect();
            band(w, stock::SHADE, &slot, [0.008 * k, 0.006]);
            let lip: Vec<(Vec3, Vec3)> = [0.86f32, 1.10, 1.34]
                .iter()
                .map(|&a| f.on(z + 0.007 * k, s * a, 0.004 * k))
                .collect();
            band(w, p.body, &lip, [0.007 * k, 0.009 * k]);
        }
    }
    // Two blades, one drawn and turned about, on a spinner.
    let hub = nose(f) + Vec3::Z * 0.004 * k;
    let mut prop = Work::new();
    let blade = [
        [-0.012, 0.0],
        [0.012, 0.0],
        [0.026, 0.075],
        [0.021, 0.155],
        [0.0, 0.178],
        [-0.014, 0.150],
        [-0.020, 0.070],
    ];
    let tip = [
        [-0.015, 0.146],
        [0.0225, 0.146],
        [0.021, 0.157],
        [0.0, 0.181],
        [-0.015, 0.153],
    ];
    let mut one = Work::new();
    one.sheet(p.wood, &blade, 0.0).sheet(p.bright, &tip, 0.0012);
    for e in [0.0f32, PI] {
        prop.put(
            &one,
            Vec3::ZERO,
            Quat::from_rotation_z(e) * Quat::from_rotation_y(0.55),
        );
    }
    prop.drum(
        p.bright,
        [0.030, 0.050],
        [0.0, 0.0, 0.012],
        along(Vec3::Z),
        0.65,
    )
    .drum(
        p.wood,
        [0.029, 0.022],
        [0.0, 0.0, -0.010],
        along(Vec3::Z),
        0.0,
    );
    w.put(&prop.scaled(k), hub, Quat::from_rotation_z(0.62));
}

/// Grown rather than built: a rib down her back with veins off it, sun cells
/// either side of it, and a dragonfly that rides on her nose.
fn leaf(w: &mut Work, f: &Fit) {
    let (plan, p, k) = (f.plan, f.p, f.k);
    let vine = p.trim;
    vein(
        w,
        f,
        vine,
        &[(-0.465, 0.0), (-0.400, 0.0), (-0.300, 0.0), (-0.190, 0.0)],
        0.0085,
    );
    vein(
        w,
        f,
        vine,
        &[(0.230, 0.0), (0.320, 0.0), (0.400, 0.0), (0.462, 0.0)],
        0.0085,
    );
    for s in [-1.0f32, 1.0] {
        for (z, reach) in [(0.400f32, 0.105f32), (0.330, 0.110)] {
            let way = [
                (z, 0.0),
                (z - reach * 0.30, s * 0.50),
                (z - reach * 0.75, s * 1.05),
                (z - reach, s * 1.42),
            ];
            vein(w, f, vine, &way, 0.010);
        }
        // The cells: dark glass in a pale lattice.
        let (z0, z1) = (plan.at(-0.375), plan.at(-0.205));
        let on = skinned(
            |u, v| f.on(z0 + (z1 - z0) * v, s * (0.30 + 0.84 * u), 0.0).0,
            Vec3::new(0.0, 0.0, (z0 + z1) / 2.0),
        );
        glazed(w, CELL, &on, [3, 3], 0.003 * k);
        let rail = |u0: f32, v0: f32, u1: f32, v1: f32| -> Vec<(Vec3, Vec3)> {
            (0..=3)
                .map(|i| {
                    let t = i as f32 / 3.0;
                    let (at, out) = on.at(u0 + (u1 - u0) * t, v0 + (v1 - v0) * t);
                    (at + out * 0.008 * k, out)
                })
                .collect()
        };
        for i in 0..4 {
            let t = i as f32 / 3.0;
            let wide = if i % 3 == 0 { 0.013 } else { 0.006 } * k;
            band(w, p.frame, &rail(t, 0.0, t, 1.0), [wide, 0.012 * k]);
            band(w, p.frame, &rail(0.0, t, 1.0, t), [wide, 0.014 * k]);
        }
    }
    // The dragonfly.
    let (at, out) = f.on(plan.at(0.415), 0.0, 0.0);
    let mut fly = Work::new();
    fly.rod(p.bright, [0.0; 3], [0.0, 0.052, 0.0], 0.006, 0.0)
        .rod(
            p.trim,
            [0.0, 0.055, 0.030],
            [0.0, 0.060, -0.085],
            0.009,
            0.5,
        );
    ball(&mut fly, p.bright, 0.015, Vec3::new(0.0, 0.056, 0.040));
    let wing = [
        [0.0, -0.004],
        [0.035, -0.016],
        [0.098, -0.013],
        [0.108, 0.002],
        [0.090, 0.013],
        [0.0, 0.006],
    ];
    for s in [-1.0f32, 1.0] {
        for (z, sweep) in [(0.016f32, 0.22f32), (-0.010, -0.26)] {
            let mut pane = Work::new();
            pane.sheet_turned(WING, &wing, [0.0; 3], faced(Vec3::NEG_Z, Vec3::Y));
            let turn = if s > 0.0 { 0.0 } else { PI };
            fly.put(
                &pane,
                Vec3::new(s * 0.004, 0.062 + 0.002 * z.signum(), z),
                Quat::from_rotation_y(turn + s * sweep) * Quat::from_rotation_z(0.16),
            );
        }
    }
    w.put(
        &fly.scaled(k * 1.15),
        at,
        Quat::from_rotation_x((out.z).asin() * 0.6),
    );
}

/// A sun cell, and an insect's wing.
const CELL: Coat = Coat::metal([0.020, 0.045, 0.16], 0.22, 0.35);
const WING: Coat = Coat::metal([0.66, 0.86, 0.80], 0.20, 0.30);

/// A deep-sea fish out for a drive: gills, a smile, scales down her back and
/// a fin a side. Her eyes are her lamps.
fn fish(w: &mut Work, f: &Fit) {
    let (plan, p, k) = (f.plan, f.p, f.k);
    for s in [-1.0f32, 1.0] {
        for i in 0..3 {
            let z = 0.317 - 0.026 * i as f32;
            let way: Vec<(f32, f32)> = (0..=4)
                .map(|j| {
                    let t = j as f32 / 4.0;
                    (z - 0.026 * (PI * t).sin(), s * (0.88 + 0.98 * t))
                })
                .collect();
            vein(w, f, p.trim, &way, 0.013);
        }
        // The pectoral fin, swept back and down off the flank.
        let (root, _) = f.on(plan.at(0.085), s * 1.88, -0.012 * k);
        let mut fin = Work::new();
        let web = [
            [0.0, 0.045],
            [0.075, 0.030],
            [0.150, -0.020],
            [0.128, -0.038],
            [0.112, -0.074],
            [0.076, -0.072],
            [0.048, -0.098],
            [0.022, -0.070],
            [0.0, -0.058],
        ];
        let flat = faced(Vec3::Z, Vec3::Y);
        fin.sheet_turned(p.body, &web, [0.0; 3], flat);
        for (x, z) in [(0.143f32, 0.018f32), (0.106, 0.067), (0.046, 0.088)] {
            fin.bar(p.trim, [-0.004, 0.006, -0.012], [-x, 0.006, -z], 0.0075);
        }
        // Drawn for the -X side, whose +X is its root.
        let over = if s < 0.0 { 0.0 } else { PI };
        let turn = Quat::from_rotation_z(-s * 0.42 + over);
        w.put(&fin.scaled(k * 1.5), root, turn);
    }
    // The smile, low across the nose.
    let lip = stock::SHADE.clear_of(p.lower, p.trim);
    let way: Vec<(f32, f32)> = (0..=8)
        .map(|j| {
            let t = j as f32 / 4.0 - 1.0;
            (0.474 - 0.040 * t * t, PI - 1.28 * t)
        })
        .collect();
    vein(w, f, lip, &way, 0.017);
    // Scales: scallops in rows down her back, each row between the last.
    let scale = if p.body.luma() > 0.35 {
        p.body.shade(0.62)
    } else {
        p.body.shade(1.9)
    };
    for row in 0..4 {
        let z = -0.235 - 0.043 * row as f32;
        for col in -3..=3i32 {
            let a = (col as f32 + 0.5 * (row % 2) as f32) * 0.30;
            if a.abs() < 0.12 || a.abs() > 1.05 {
                continue;
            }
            let way = [
                (z, a - 0.14),
                (z - 0.022, a - 0.085),
                (z - 0.029, a),
                (z - 0.022, a + 0.085),
                (z, a + 0.14),
            ];
            vein(w, f, scale, &way, 0.0070);
        }
    }
}

/// A seed of something that has not come up yet: ribs from end to end, a
/// ring where the husk will part, and a sprout on her tail.
fn seed(w: &mut Work, f: &Fit) {
    let (plan, p, k) = (f.plan, f.p, f.k);
    for a in [-1.10f32, -0.66, -0.22, 0.22, 0.66, 1.10] {
        vein(
            w,
            f,
            p.trim,
            &[(-0.470, a), (-0.400, a), (-0.300, a), (-0.190, a)],
            0.011,
        );
        vein(
            w,
            f,
            p.trim,
            &[(0.230, a), (0.330, a), (0.430, a), (0.478, a)],
            0.011,
        );
    }
    // Two feelers off the nose, each with a bead of her own light.
    for s in [-1.0f32, 1.0] {
        let (foot, _) = f.on(plan.at(0.425), s * 0.42, -0.004 * k);
        let v = |x: f32, y: f32, z: f32| foot + Vec3::new(s * x, y, z) * k;
        let way = [
            v(0.0, 0.0, 0.0),
            v(0.022, 0.070, 0.026),
            v(0.055, 0.128, 0.016),
            v(0.094, 0.142, -0.022),
            v(0.106, 0.118, -0.048),
        ];
        w.line(p.frame, &way, 0.0065 * k);
        ball(w, p.glass, 0.019 * k, way[4]);
    }
    // The sprout, out of the very tip of the tail.
    let (tip, _) = f.on(plan.at(-0.478), 0.0, -0.004 * k);
    let stem = [
        tip,
        tip + Vec3::new(0.0, 0.050, -0.020) * k,
        tip + Vec3::new(0.0, 0.092, -0.052) * k,
    ];
    w.line(LEAF.shade(1.6), &stem, 0.0070 * k);
    let blade = [
        [-0.008, 0.0],
        [0.008, 0.0],
        [0.032, 0.040],
        [0.026, 0.080],
        [0.0, 0.112],
        [-0.026, 0.080],
        [-0.032, 0.040],
    ];
    for s in [-1.0f32, 1.0] {
        let mut leaf = Work::new();
        leaf.sheet(LEAF.shade(if s < 0.0 { 1.9 } else { 1.5 }), &blade, 0.0);
        w.put(
            &leaf.scaled(k),
            stem[2],
            Quat::from_rotation_z(-s * 0.85) * Quat::from_rotation_x(-0.45),
        );
    }
}
