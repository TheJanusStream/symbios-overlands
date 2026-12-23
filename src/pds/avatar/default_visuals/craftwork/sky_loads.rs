//! What an airship carries on her errand: each a drawing that stands on
//! `y = 0` about its own middle and looks along `+Z`, at the size it has on a
//! ship of the air some three and a half metres long.
//!
//! The boats' goods are in [`load`](super::load), and an airship borrows
//! what suits her there - a goose, a barrel, the sleeping cat. Here is what
//! only goes up: a hamper and a dog with a scarf, the mail, a telescope and
//! charts, a parasol, luggage, a tea table.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use bevy::math::{Quat, Vec3};

use super::{Coat, UPRIGHT, Work, along, faced, fp4, stock};

const STRAW: Coat = Coat::new([0.62, 0.46, 0.20], 0.95);
const CRUST: Coat = Coat::new([0.72, 0.40, 0.13], 0.85);
const RED: Coat = Coat::new([0.55, 0.06, 0.05], 0.85);
const PAPER: Coat = Coat::new([0.82, 0.74, 0.56], 0.90);
const BROWN: Coat = Coat::new([0.44, 0.27, 0.13], 0.90);
const SACK: Coat = Coat::new([0.64, 0.55, 0.38], 0.95);
const FUR: Coat = Coat::new([0.60, 0.30, 0.10], 0.95);
const GREEN: Coat = Coat::new([0.07, 0.19, 0.09], 0.35);

/// `w`'s own bar from `a` to `b`, `[wide, thick]`, its flat side to `face`.
fn plank(w: &mut Work, coat: Coat, a: Vec3, b: Vec3, wt: [f32; 2], face: Vec3) {
    w.strip(coat, [a, b], wt, face);
}

/// A hamper with a checked cloth over its edge, a loaf and a bottle.
pub(crate) fn hamper() -> Work {
    let mut w = Work::new();
    w.block(STRAW, [0.150, 0.080, 0.100], [0.0, 0.040, 0.0]);
    // Its weave: two rails and five stakes a side.
    let mut face = Work::new();
    for y in [0.016, 0.062] {
        face.block(BROWN, [0.154, 0.010, 0.006], [0.0, y, 0.051]);
    }
    for i in 0..5 {
        face.block(
            STRAW,
            [0.012, 0.078, 0.008],
            [0.032 * (i as f32 - 2.0), 0.040, 0.052],
        );
    }
    w.set(&face, [0.0; 3], UPRIGHT)
        .set(&face, [0.0; 3], fp4(Quat::from_rotation_y(PI)));
    // The lid stands open against the wind.
    let lid = fp4(Quat::from_rotation_x(-0.42));
    w.block_turned(STRAW, [0.150, 0.092, 0.010], [0.0, 0.118, -0.066], lid)
        .block_turned(BROWN, [0.154, 0.010, 0.014], [0.0, 0.156, -0.083], lid);
    // The cloth hangs out over the front, two colours of check.
    w.block(PAPER, [0.096, 0.008, 0.084], [-0.014, 0.084, 0.012]);
    w.block(PAPER, [0.096, 0.052, 0.006], [-0.014, 0.062, 0.057]);
    for i in 0..3 {
        for j in 0..2 {
            if (i + j) % 2 == 0 {
                let x = -0.014 + 0.032 * (i as f32 - 1.0);
                w.block(
                    RED,
                    [0.032, 0.026, 0.004],
                    [x, 0.074 - 0.026 * j as f32, 0.060],
                );
            }
        }
    }
    // A loaf as long as the hamper is wide, and a bottle.
    w.rod(
        CRUST,
        [-0.061, 0.090, 0.023],
        [0.030, 0.180, -0.030],
        0.014,
        0.2,
    );
    w.drum(GREEN, [0.014, 0.070], [0.046, 0.112, 0.010], UPRIGHT, 0.0)
        .drum(GREEN, [0.012, 0.030], [0.046, 0.160, 0.010], UPRIGHT, 0.5)
        .drum(RED, [0.007, 0.014], [0.046, 0.176, 0.010], UPRIGHT, 0.0);
    w
}

/// A dog that sits up and looks out over an edge before it, its ears and its
/// scarf in the wind. Its chin is 0.15 over its seat and 0.06 ahead of it.
pub(crate) fn dog(scarf: Coat) -> Work {
    let mut w = Work::new();
    let v = Vec3::new;
    w.rod(FUR, [0.0, 0.0, -0.030], [0.0, 0.120, 0.004], 0.040, 0.30);
    // Forepaws on the edge.
    for x in [-0.024, 0.024] {
        w.line(
            FUR,
            &[v(x, 0.082, 0.008), v(x, 0.118, 0.046), v(x, 0.112, 0.070)],
            0.0095,
        );
    }
    w.drum(
        FUR,
        [0.021, 0.040],
        [0.0, 0.130, 0.008],
        along(v(0.0, 1.0, 0.3)),
        0.0,
    );
    // Head, snout, nose, two bright eyes.
    let head = v(0.0, 0.168, 0.020);
    w.drum(FUR, [0.031, 0.046], head.to_array(), along(Vec3::Z), 0.15)
        .stump(
            PAPER,
            [0.030, 0.036, 0.026],
            [0.0, 0.158, 0.056],
            along(Vec3::Z),
            0.25,
        )
        .block(stock::SHADE, [0.014, 0.011, 0.010], [0.0, 0.168, 0.074]);
    for x in [-0.014, 0.014] {
        w.block(stock::SHADE, [0.007, 0.009, 0.006], [x, 0.180, 0.042]);
    }
    // One ear flies, the other flaps.
    for (x, droop) in [(-0.024f32, 0.010), (0.026, -0.018)] {
        w.strip(
            BROWN,
            [v(x, 0.188, 0.012), v(x * 1.7, 0.186 + droop, -0.040)],
            [0.022, 0.008],
            Vec3::Y,
        );
    }
    // The scarf, and its two ends astern.
    w.drum(
        scarf,
        [0.027, 0.018],
        [0.0, 0.136, 0.010],
        along(v(0.0, 1.0, 0.3)),
        0.0,
    );
    for (x, y) in [(-0.012f32, 0.014), (0.014, -0.010)] {
        plank(
            &mut w,
            scarf,
            v(x, 0.138, -0.010),
            v(x * 1.6, 0.138 + y, -0.060),
            [0.018, 0.005],
            v(0.4, 1.0, 0.0),
        );
        plank(
            &mut w,
            scarf,
            v(x * 1.6, 0.138 + y, -0.058),
            v(x * 1.2, 0.130 + y * 2.0, -0.105),
            [0.020, 0.005],
            v(-0.5, 1.0, 0.0),
        );
    }
    w
}

/// A letter, `[wide, high]`, its flap and its seal to +Z, standing on its
/// lower edge.
fn letter(w: &mut Work, at: Vec3, turn: Quat, [wide, high]: [f32; 2]) {
    let mut one = Work::new();
    one.block(PAPER, [wide, high, 0.006], [0.0, high / 2.0, 0.0])
        .sheet(
            SACK,
            &[[-wide / 2.0, high], [0.0, high * 0.42], [wide / 2.0, high]],
            0.005,
        )
        .coin(RED, [0.008, 0.006], [0.0, high * 0.48, 0.006]);
    w.put(&one, at, turn);
}

/// A sack of mail, open at the neck, letters standing out of it.
pub(crate) fn mail_sack(band: Coat) -> Work {
    let mut w = Work::new();
    let down = fp4(Quat::from_rotation_x(PI));
    w.drum(SACK, [0.062, 0.090], [0.0, 0.045, 0.0], down, 0.18)
        .drum(SACK, [0.060, 0.034], [0.0, 0.106, 0.0], UPRIGHT, 0.30)
        .drum(stock::HEMP, [0.046, 0.010], [0.0, 0.124, 0.0], UPRIGHT, 0.0)
        .drum(SACK, [0.054, 0.024], [0.0, 0.138, 0.0], down, 0.22)
        .drum(
            stock::SHADE,
            [0.047, 0.004],
            [0.0, 0.151, 0.0],
            UPRIGHT,
            0.0,
        )
        .drum(band, [0.0640, 0.018], [0.0, 0.064, 0.0], down, 0.04);
    for (x, z, turn, lean) in [(-0.016, 0.012, 0.3, 0.2), (0.018, -0.008, -0.4, -0.25)] {
        letter(
            &mut w,
            Vec3::new(x, 0.130, z),
            Quat::from_rotation_y(turn) * Quat::from_rotation_z(lean),
            [0.056, 0.060],
        );
    }
    w
}

/// Three parcels on each other, corded crosswise.
pub(crate) fn parcels(ribbon: Coat) -> Work {
    let mut w = Work::new();
    let mut y = 0.0;
    for (i, ([x, h, z], coat)) in [
        ([0.130, 0.062, 0.100], BROWN),
        ([0.092, 0.048, 0.080], PAPER),
        ([0.060, 0.040, 0.050], ribbon),
    ]
    .into_iter()
    .enumerate()
    {
        let cord = if i == 2 { PAPER } else { ribbon };
        let mut one = Work::new();
        one.block(coat, [x, h, z], [0.0; 3])
            .block(cord, [0.010, h + 0.006, z + 0.006], [0.0; 3])
            .block(cord, [x + 0.006, h + 0.004, 0.010], [0.0; 3]);
        for s in [-1.0f32, 1.0] {
            one.block_turned(
                cord,
                [0.026, 0.006, 0.012],
                [0.014 * s, h / 2.0 + 0.009, 0.0],
                fp4(Quat::from_rotation_z(0.5 * s)),
            );
        }
        let turn = [0.0, 0.35, -0.3][i];
        w.put(
            &one,
            Vec3::new(0.0, y + h / 2.0, 0.0),
            Quat::from_rotation_y(turn),
        );
        y += h - 0.001;
    }
    w
}

/// A post horn hung flat by its cord, its bell down to +X: the sign of the
/// mail in most of the world, and no letter. Its eye is at the origin.
pub(crate) fn post_horn() -> Work {
    const R: f32 = 0.040;
    let mut w = Work::new();
    let mut ring = Work::new();
    ring.annulus(stock::BRASS, [R, 0.010, 0.010], 12, 0.0);
    w.set(&ring, [0.0, -0.075, 0.0], UPRIGHT);
    w.rod(
        stock::BRASS,
        [0.002, -0.075 - R, 0.0],
        [0.062, -0.062 - R, 0.0],
        0.006,
        0.0,
    )
    .drum(
        stock::BRASS,
        [0.021, 0.034],
        [0.070, -0.060 - R, 0.0],
        along(Vec3::new(-1.0, -0.2, 0.0)),
        0.70,
    )
    .rod(
        stock::BRASS,
        [0.002, -0.075 - R, 0.0],
        [-0.055, -0.066 - R, 0.0],
        0.005,
        0.0,
    );
    for x in [-1.0f32, 1.0] {
        w.rod(
            RED,
            [0.0, 0.0, 0.0],
            [x * R * 0.75, -0.075 + R * 0.70, 0.0],
            0.004,
            0.0,
        );
    }
    w
}

/// A brass telescope on three legs, looking up and ahead.
pub(crate) fn telescope(legs: Coat) -> Work {
    let mut w = Work::new();
    let head = Vec3::new(0.0, 0.150, 0.0);
    for i in 0..3 {
        let a = TAU * i as f32 / 3.0 + 0.5;
        let foot = Vec3::new(0.062 * a.cos(), 0.0, 0.062 * a.sin());
        w.rod(legs, foot.to_array(), head.to_array(), 0.006, 0.0);
    }
    w.drum(stock::BRASS, [0.013, 0.026], head.to_array(), UPRIGHT, 0.0);
    let way = Vec3::new(0.0, 0.42, 1.0).normalize();
    let at = |d: f32| (head + Vec3::Y * 0.020 + way * d).to_array();
    w.rod(stock::IRON, at(-0.020), at(0.115), 0.0190, 0.0)
        .rod(stock::BRASS, at(-0.075), at(-0.018), 0.0145, 0.0)
        .rod(stock::BRASS, at(-0.090), at(-0.073), 0.0170, 0.0)
        .rod(stock::BRASS, at(0.112), at(0.128), 0.0230, 0.0)
        .rod(stock::BRASS, at(0.030), at(0.040), 0.0215, 0.0);
    w
}

/// A tub of rolled charts, one of them half open over the edge.
pub(crate) fn charts(tub: Coat) -> Work {
    let mut w = Work::new();
    let down = fp4(Quat::from_rotation_x(PI));
    w.drum(tub, [0.046, 0.080], [0.0, 0.040, 0.0], down, 0.15)
        .drum(
            stock::BRASS,
            [0.0475, 0.009],
            [0.0, 0.068, 0.0],
            UPRIGHT,
            0.0,
        )
        .drum(
            stock::SHADE,
            [0.040, 0.005],
            [0.0, 0.080, 0.0],
            UPRIGHT,
            0.0,
        );
    for (i, (a, lean, long)) in [
        (0.2f32, 0.22, 0.190),
        (1.5, 0.30, 0.165),
        (2.9, 0.18, 0.210),
        (4.2, 0.33, 0.150),
    ]
    .into_iter()
    .enumerate()
    {
        let way = Vec3::new(a.cos() * lean, 1.0, a.sin() * lean).normalize();
        let foot = Vec3::new(a.cos() * 0.012, 0.020, a.sin() * 0.012);
        let top = foot + way * long;
        w.rod(PAPER, foot.to_array(), top.to_array(), 0.0125, 0.0)
            .drum(
                [RED, GREEN][i % 2],
                [0.0140, 0.010],
                (foot + way * long * 0.72).to_array(),
                along(way),
                0.0,
            );
    }
    w
}

/// The heavens in three brass hoops round a small sun, on a turned foot.
pub(crate) fn armillary(wood: Coat) -> Work {
    const R: f32 = 0.062;
    let middle = Vec3::new(0.0, 0.142, 0.0);
    let mut w = Work::new();
    w.drum(wood, [0.040, 0.014], [0.0, 0.007, 0.0], UPRIGHT, 0.2)
        .drum(wood, [0.012, 0.074], [0.0, 0.048, 0.0], UPRIGHT, 0.4);
    let mut hoop = Work::new();
    hoop.annulus(stock::BRASS, [R, 0.007, 0.010], 14, 0.0);
    w.put(&hoop, middle, Quat::IDENTITY)
        .put(&hoop, middle, Quat::from_rotation_y(FRAC_PI_2))
        .put(
            &hoop,
            middle,
            Quat::from_rotation_z(0.42) * Quat::from_rotation_x(FRAC_PI_2),
        );
    let axis = Vec3::new(-0.36, 1.0, 0.0).normalize() * (R + 0.012);
    w.rod(
        stock::IRON,
        (middle - axis).to_array(),
        (middle + axis).to_array(),
        0.0035,
        0.0,
    );
    for turn in [0.0, PI] {
        w.drum(
            CRUST,
            [0.021, 0.020],
            (middle + Quat::from_rotation_x(turn) * Vec3::Y * 0.0095).to_array(),
            fp4(Quat::from_rotation_x(turn)),
            0.55,
        );
    }
    w
}

/// A parasol of eight panels in two colours on its stick, `r` across from
/// its stick to its edge and `tall` over its foot.
pub(crate) fn parasol([a, b]: [Coat; 2], r: f32, tall: f32) -> Work {
    let mut w = Work::new();
    w.rod(PAPER, [0.0; 3], [0.0, tall + 0.020, 0.0], 0.005, 0.0);
    let rise = 0.36 * r;
    let slope = (rise / r).atan();
    let half = (PI / 8.0).tan() * r;
    let long = r.hypot(rise);
    let mut two = Work::new();
    for (i, coat) in [a, b].into_iter().enumerate() {
        let turn = Quat::from_rotation_y(TAU * i as f32 / 8.0);
        // A panel runs from the crown down to the edge, with a valance.
        let down = Quat::from_rotation_x(FRAC_PI_2 + slope);
        two.sheet_turned(
            coat,
            &[
                [-0.004, 0.0],
                [0.004, 0.0],
                [half + 0.002, long],
                [-half - 0.002, long],
            ],
            [0.0, tall, 0.0],
            fp4(turn * down),
        );
        let edge = turn * Vec3::new(0.0, tall - rise - 0.008, r);
        two.block_turned(
            coat,
            [2.0 * half + 0.004, 0.022, 0.006],
            edge.to_array(),
            fp4(turn),
        );
    }
    w.round(&two, 4, 0.0);
    w
}

/// Two suitcases, one on the other, and a hatbox.
pub(crate) fn luggage(hide: Coat, box_: Coat) -> Work {
    let mut w = Work::new();
    let mut case = |size: [f32; 3], y: f32, coat: Coat, turn: f32| {
        let [x, h, z] = size;
        let mut one = Work::new();
        one.block(coat, size, [0.0; 3])
            .block(
                stock::BRASS,
                [0.012, 0.012, z + 0.004],
                [-0.28 * x, 0.0, 0.0],
            )
            .block(
                stock::BRASS,
                [0.012, 0.012, z + 0.004],
                [0.28 * x, 0.0, 0.0],
            );
        for s in [-1.0f32, 1.0] {
            one.block(
                BROWN,
                [0.016, h + 0.004, z + 0.006],
                [s * 0.36 * x, 0.0, 0.0],
            );
        }
        one.block(BROWN, [0.036, 0.008, 0.012], [0.0, 0.006, z / 2.0 + 0.005]);
        w.put(&one, Vec3::Y * (y + h / 2.0), Quat::from_rotation_y(turn));
    };
    case([0.170, 0.050, 0.100], 0.0, hide, 0.0);
    case([0.130, 0.040, 0.084], 0.049, BROWN.shade(0.55), 0.16);
    w.drum(box_, [0.038, 0.050], [0.012, 0.113, 0.0], UPRIGHT, 0.0)
        .drum(PAPER, [0.040, 0.012], [0.012, 0.136, 0.0], UPRIGHT, 0.0)
        .drum(PAPER, [0.0385, 0.006], [0.012, 0.100, 0.0], UPRIGHT, 0.0);
    w
}

/// A round table laid for tea: a cloth, a pot with its spout, two cups and
/// a cake with one slice gone.
pub(crate) fn tea_table(cloth: Coat, pot: Coat) -> Work {
    let mut w = Work::new();
    w.drum(stock::IRON, [0.040, 0.010], [0.0, 0.005, 0.0], UPRIGHT, 0.0)
        .drum(stock::IRON, [0.008, 0.090], [0.0, 0.050, 0.0], UPRIGHT, 0.0)
        .drum(cloth, [0.076, 0.026], [0.0, 0.087, 0.0], UPRIGHT, 0.06)
        .drum(PAPER, [0.074, 0.006], [0.0, 0.102, 0.0], UPRIGHT, 0.0);
    let top = 0.104;
    w.drum(
        pot,
        [0.022, 0.018],
        [-0.024, top + 0.009, -0.010],
        UPRIGHT,
        0.0,
    )
    .drum(
        pot,
        [0.022, 0.014],
        [-0.024, top + 0.024, -0.010],
        UPRIGHT,
        0.45,
    )
    .drum(
        pot,
        [0.005, 0.010],
        [-0.024, top + 0.035, -0.010],
        UPRIGHT,
        0.0,
    )
    .rod(
        pot,
        [-0.006, top + 0.010, -0.004],
        [0.012, top + 0.026, 0.002],
        0.0045,
        0.0,
    );
    for (x, z) in [(0.034f32, 0.034f32), (-0.030, 0.042)] {
        w.drum(pot, [0.0155, 0.004], [x, top + 0.001, z], UPRIGHT, 0.0)
            .drum(pot, [0.010, 0.014], [x, top + 0.009, z], UPRIGHT, 0.0);
    }
    for i in 0..5 {
        let a = i as f32 * TAU / 6.0;
        let at = [
            0.036 + 0.009 * a.cos(),
            top + 0.008,
            -0.030 + 0.009 * a.sin(),
        ];
        w.stump(
            RED,
            [0.019, 0.016, 0.018],
            at,
            fp4(Quat::from_rotation_y(-a)),
            0.0,
        );
    }
    w
}

/// A blanket folded for the cat, who is asleep on it.
pub(crate) fn cat_bed(cloth: Coat) -> Work {
    let mut w = Work::new();
    w.block(cloth, [0.150, 0.022, 0.150], [0.0, 0.011, 0.0])
        .block(PAPER, [0.152, 0.008, 0.030], [0.0, 0.011, 0.045])
        .block_turned(
            cloth.shade(0.72),
            [0.140, 0.018, 0.140],
            [0.0, 0.029, 0.0],
            fp4(Quat::from_rotation_y(0.08)),
        );
    w.put(
        &super::load::cat(),
        Vec3::Y * 0.034,
        Quat::from_rotation_y(0.7),
    );
    w
}

/// A camera on three legs under its black cloth, looking ahead and down.
pub(crate) fn camera(wood: Coat) -> Work {
    let mut w = Work::new();
    let head = Vec3::new(0.0, 0.130, 0.0);
    for i in 0..3 {
        let a = TAU * i as f32 / 3.0 + 0.5;
        let foot = Vec3::new(0.056 * a.cos(), 0.0, 0.056 * a.sin());
        w.rod(wood, foot.to_array(), head.to_array(), 0.006, 0.0);
    }
    let tip = Quat::from_rotation_x(0.22);
    let mut box_ = Work::new();
    box_.block(wood, [0.066, 0.064, 0.030], [0.0, 0.0, -0.014])
        .stump(
            stock::SHADE,
            [0.058, 0.044, 0.056],
            [0.0, 0.0, 0.020],
            along(Vec3::Z),
            0.35,
        )
        .block(wood, [0.050, 0.050, 0.010], [0.0, 0.0, 0.044])
        .drum(
            stock::BRASS,
            [0.017, 0.024],
            [0.0, 0.0, 0.058],
            along(Vec3::Z),
            0.0,
        )
        .drum(
            stock::SHADE,
            [0.012, 0.004],
            [0.0, 0.0, 0.071],
            along(Vec3::Z),
            0.0,
        )
        .block(stock::SHADE, [0.074, 0.010, 0.056], [0.0, 0.036, -0.030])
        .block(stock::SHADE, [0.074, 0.090, 0.010], [0.0, -0.004, -0.058]);
    w.put(&box_, head + Vec3::Y * 0.028, tip);
    w
}

/// A sandbag hung by its neck from the origin.
pub(crate) fn sandbag(cloth: Coat) -> Work {
    let mut w = Work::new();
    w.line(stock::HEMP, &[Vec3::ZERO, Vec3::NEG_Y * 0.036], 0.004)
        .drum(cloth, [0.017, 0.016], [0.0, -0.036, 0.0], UPRIGHT, 0.0)
        .drum(
            stock::HEMP,
            [0.013, 0.007],
            [0.0, -0.045, 0.0],
            UPRIGHT,
            0.0,
        )
        .drum(cloth, [0.030, 0.026], [0.0, -0.060, 0.0], UPRIGHT, 0.55)
        .drum(cloth, [0.031, 0.044], [0.0, -0.094, 0.0], UPRIGHT, 0.0);
    w
}

/// A string of little flags from `a` to `b`, hanging `sag` in the middle,
/// each flag's face to `out`.
pub(crate) fn bunting(coats: &[Coat], a: Vec3, b: Vec3, sag: f32, n: usize, out: Vec3) -> Work {
    let mut w = Work::new();
    let line = super::ropework::slack(a, b, sag, n);
    w.line(stock::HEMP, &line, 0.003);
    for (i, pair) in line.windows(2).enumerate() {
        let run = pair[1] - pair[0];
        let half = run.length() * 0.40;
        let down = Vec3::NEG_Y;
        w.sheet_turned(
            coats[i % coats.len()],
            &[[-half, 0.0], [half, 0.0], [0.0, half * 2.3]],
            ((pair[0] + pair[1]) / 2.0).to_array(),
            faced(down, out),
        );
    }
    w
}
