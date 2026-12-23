//! The armoured car's turret: an octagonal drum with a sloped upper course, a
//! hatch lying on its roof, a commander's cupola off to the near quarter, two
//! lit vision blocks on its forward quarters and the seed's accent as a band
//! round its base.
//!
//! **No barrel anywhere.** Her own height is what says armoured car - about
//! 0.35 m of turret over a 0.48 m hull, the real proportion for a small one -
//! and the chase camera, looking down at 22.9 degrees, sees the roof, the
//! hatch and the cupola before anything else. Drawn without her, as a
//! commander's cupola straight on the roof, she is a low dome on a long box:
//! an armoured van.
//!
//! One node is the drum: a Bevel with a flat chamfer IS an octagonal prism,
//! and `taper` turns it into the frustum a real turret is. A Lathe cannot do
//! this - its ring normals are radial whatever its resolution, so a res-8
//! turret shades as a smooth dome.

use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, PI};

use bevy::math::{Quat, Vec3};

use crate::pds::avatar::livery::ArmouredColours;
use crate::pds::generator::Generator;
use crate::seeded_defaults::OrnatenessTier;

use super::super::super::craftwork::{UPRIGHT, Work, fp4, stock};
use super::{
    ArmouredPlan, CUPOLA_SHARE, Fit, NEAR, NO_TURN, TURRET_BED, TURRET_R, TURRET_TAPER, TURRET_Z,
    tapered_plate,
};

/// The chamfer every turret plate is cut at, as a fraction of its smaller
/// footprint axis: 0.29 is the octagon, where a square's corner is cut back
/// far enough that its eight faces are even.
const OCTAGON: f32 = 0.29;

/// The hatch's radius and the cupola's, each over the turret's TOP radius.
const HATCH_R: f32 = 0.62;
const CUPOLA_R: f32 = 0.46;

/// How far the open hatch's lid is thrown back (rad), and how far a vision
/// block stands round the turret from dead ahead.
const HATCH_LIFT: f32 = 1.15;
const BLOCK_AT: f32 = 0.62;

/// A vision block's half-width over the turret's radius, and its height over
/// the drum's.
const BLOCK: (f32, f32) = (0.30, 0.10);

/// Where the turret stands (m), which the drum, the hatch, the cupola, the
/// vision blocks and the band all read.
#[derive(Clone, Copy, Debug)]
struct Drum {
    /// Its station along the machine.
    z: f32,
    /// Its base radius.
    r: f32,
    /// Its base over the datum.
    base: f32,
    /// Its own height, cupola excluded.
    h: f32,
}

/// Where the turret stands.
///
/// It stands ON the flat roof, sunk [`TURRET_BED`] into it, and the drum plus
/// the cupola on it reach exactly the blueprint's own height. It may overhang
/// the roof facet onto the upper flanks, as a real turret overhangs its
/// ring, but never past the DRAWN flank at the height its base sits at, or
/// it hangs in the air.
fn turret_at(plan: &ArmouredPlan) -> Drum {
    let z = plan.at(TURRET_Z);
    let base = plan.crown_at(z) - plan.at(TURRET_BED);
    let r = (plan.half_width_at(z) * TURRET_R).min(plan.flank_x(z, base) * 0.99);
    let h = (plan.screen_top() - base) / (1.0 + CUPOLA_SHARE);
    Drum { z, r, base, h }
}

/// Where her cupola's lid is, and how wide (m): who has moved in stands on it.
pub(super) fn cupola_top(plan: &ArmouredPlan) -> (Vec3, f32) {
    let d = turret_at(plan);
    let rt = d.r * TURRET_TAPER;
    let r = rt * CUPOLA_R;
    let h = d.h * CUPOLA_SHARE / 1.16 + plan.at(0.012);
    (
        Vec3::new(
            NEAR * r * 0.55,
            d.base + d.h - plan.at(0.012) + h * 1.16,
            d.z + rt * 0.52,
        ),
        r,
    )
}

/// The far half of the turret's roof, for what stands on it (m).
pub(super) fn roof(plan: &ArmouredPlan) -> (Vec3, f32) {
    let d = turret_at(plan);
    let rt = d.r * TURRET_TAPER;
    (
        Vec3::new(-NEAR * rt * 0.52, d.base + d.h, d.z + rt * 0.48),
        rt,
    )
}

/// The drum's station, base radius and the height where it meets the roof
/// (m), for what is stacked round it.
pub(super) fn ring(plan: &ArmouredPlan) -> (f32, f32, f32) {
    let d = turret_at(plan);
    (d.z, d.r, plan.crown_at(d.z))
}

/// The turret, its cupola, and the seed's accent as a band round its base -
/// **identity**, in the slot the chase camera cannot miss, since it looks down
/// on the roof.
pub(super) fn plates(kids: &mut Vec<Generator>, plan: &ArmouredPlan, c: &ArmouredColours) {
    let d = turret_at(plan);
    kids.push(tapered_plate(
        [d.r * 2.0, d.h, d.r * 2.10],
        &c.hull,
        [0.0, d.base + d.h * 0.5, d.z],
        NO_TURN,
        OCTAGON,
        [1.0 - TURRET_TAPER; 2],
        [0.0; 2],
    ));
    let rt = d.r * TURRET_TAPER;
    let r = rt * CUPOLA_R;
    let h = d.h * CUPOLA_SHARE / 1.16 + plan.at(0.012);
    kids.push(tapered_plate(
        [r * 2.0, h * 1.16, r * 2.0],
        &c.hull,
        [
            NEAR * r * 0.55,
            d.base + d.h - plan.at(0.012) + h * 0.58,
            d.z + rt * 0.52,
        ],
        NO_TURN,
        OCTAGON,
        [0.14; 2],
        [0.0; 2],
    ));
    // Over the sunk foot of the drum, where it is seen.
    let y = (plan.crown_at(d.z) - d.base) / d.h + 0.10;
    let lean = 1.0 - (1.0 - TURRET_TAPER) * y;
    kids.push(tapered_plate(
        [d.r * 2.07 * lean, d.h * 0.15, d.r * 2.17 * lean],
        &c.flash,
        [0.0, d.base + d.h * y, d.z],
        NO_TURN,
        OCTAGON,
        [0.03; 2],
        [0.0; 2],
    ));
}

/// What is on the turret: the hatch, thrown OPEN at Ornate, the cupola's lid,
/// two lit vision blocks under their brows, grab rails and lifting eyes.
///
/// The open lid, hinged up on the roof, is the one thing that says "crew"
/// without saying "gun" from a camera looking down at her.
pub(super) fn fittings(w: &mut Work, fit: &Fit) {
    let (plan, p) = (fit.plan, fit.p);
    let l = plan.length;
    let d = turret_at(plan);
    let rt = d.r * TURRET_TAPER;
    let top = d.base + d.h;
    // A lid: two boxes across one another make eight sides of it.
    let lid = |r: f32, thick: f32| {
        let mut w = Work::new();
        w.block(p.hatch, [r * 2.0, thick, r * 1.16], [0.0; 3])
            .block(p.hatch, [r * 1.16, thick * 0.98, r * 2.0], [0.0; 3])
            .block_turned(
                p.hatch,
                [r * 1.64, thick * 0.96, r * 1.64],
                [0.0; 3],
                fp4(Quat::from_rotation_y(FRAC_PI_4)),
            )
            .block(
                p.arm,
                [r * 0.60, thick * 1.9, r * 0.12],
                [0.0, 0.0, r * 0.42],
            );
        w
    };
    let hr = rt * HATCH_R * 0.84;
    let hz = d.z - rt * 0.20;
    w.drum(
        p.arm,
        [hr * 1.10, 0.010 * l],
        [0.0, top + 0.002 * l, hz],
        UPRIGHT,
        0.0,
    );
    if fit.o == OrnatenessTier::Ornate {
        // The dark of the turret, and the lid up behind it.
        w.drum(
            stock::SHADE,
            [hr * 0.94, 0.012 * l],
            [0.0, top + 0.003 * l, hz],
            UPRIGHT,
            0.0,
        );
        let hinge = Vec3::new(0.0, top + 0.004 * l, hz - hr);
        let lean = Quat::from_rotation_x(-HATCH_LIFT - 0.55);
        w.put(&lid(hr, 0.014 * l), hinge + lean * Vec3::Z * hr, lean);
    } else {
        w.put(
            &lid(hr, 0.016 * l),
            Vec3::new(0.0, top + 0.009 * l, hz),
            Quat::IDENTITY,
        );
    }
    let (at, r) = cupola_top(plan);
    w.put(
        &lid(r * 0.80, 0.012 * l),
        at + Vec3::Y * 0.002 * l,
        Quat::IDENTITY,
    );
    // Two vision blocks on the turret's forward quarters, lit like every
    // other window band in the fleet, and one on either beam.
    let y = d.base + d.h * 0.70;
    let lean = |y: f32| 1.0 - (1.0 - TURRET_TAPER) * (y - d.base) / d.h;
    for a in [-BLOCK_AT, BLOCK_AT, -FRAC_PI_2, FRAC_PI_2] {
        // The octagon's flats stand at its radius, and its corners a little
        // out of it.
        let out = d.r * lean(y) * 0.985;
        let mut block = Work::new();
        let (wide, high) = (d.r * BLOCK.0 * 1.6, d.h * BLOCK.1);
        block
            .block(p.hatch, [wide * 1.20, high * 1.9, 0.016 * l], [0.0; 3])
            .block(p.glass, [wide, high, 0.020 * l], [0.0; 3])
            .block(
                p.hull,
                [wide * 1.24, high * 0.40, 0.034 * l],
                [0.0, high * 1.05, 0.004 * l],
            );
        w.put(
            &block,
            Vec3::new(a.sin() * out, y, d.z + a.cos() * out),
            Quat::from_rotation_y(a),
        );
    }
    // Grab rails on the after quarters, and an eye at each corner to lift it
    // by.
    for s in [-1.0f32, 1.0] {
        let a = s * (PI - BLOCK_AT);
        let out = Vec3::new(a.sin(), 0.0, a.cos());
        let along_it = Vec3::new(out.z, 0.0, -out.x) * d.r * 0.26;
        let y = d.base + d.h * 0.66;
        let on = Vec3::new(0.0, y, d.z) + out * d.r * lean(y) * 0.95;
        let off = on + out * 0.022 * l;
        w.line(
            p.arm,
            &[on - along_it, off - along_it, off + along_it, on + along_it],
            0.0050 * l,
        );
        for z in [-1.0f32, 1.0] {
            w.block(
                p.arm,
                [0.008 * l, 0.020 * l, 0.020 * l],
                [s * rt * 0.62, top + 0.004 * l, d.z + z * rt * 0.66],
            );
        }
    }
}
