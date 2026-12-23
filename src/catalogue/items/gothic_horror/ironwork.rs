//! What the parish's smith makes (#972): railings of crossed pointed arches,
//! pinnacled posts, spear heads, scrolls, hinges, crosses and vanes. All of
//! it is cut into a [`Tracery`], black iron about 3 cm thick.

use std::f32::consts::{FRAC_PI_2, PI};

use crate::catalogue::items::util::{id_quat, quat_mul, quat_y, quat_z};

use super::coats::Coat;
use super::tracery::{Arch, P, Tracery, foil};

const IRON: Coat = Coat::Iron;

/// A spear head standing on the origin, `h` high: two leaves crossed, and a
/// collar under them.
pub(super) fn spear(h: f32) -> Tracery {
    let mut t = Tracery::new();
    let leaf: Vec<P> = [
        [-0.07, 0.0],
        [0.07, 0.0],
        [0.24, 0.30],
        [0.12, 0.62],
        [0.0, 1.0],
        [-0.12, 0.62],
        [-0.24, 0.30],
    ]
    .map(|p: P| p.map(|v| v * h))
    .to_vec();
    for turn in [0.0, FRAC_PI_2] {
        t.plate_turned(IRON, &leaf, [0.0; 3], quat_y(turn));
    }
    t.block(IRON, [h * 0.30, h * 0.10, h * 0.30], [0.0, h * 0.02, 0.0]);
    t
}

/// A scroll in the plane of X and Y: it rises from the origin along +Y and
/// curls over to the side `e`, `h` high.
pub(super) fn scroll(e: f32, h: f32, w: f32) -> Tracery {
    let mut t = Tracery::new();
    let r = h * 0.26;
    let mut path: Vec<P> = vec![[0.0, 0.0], [0.0, h * 0.36], [e * h * 0.03, h * 0.62]];
    let middle = [e * (r + h * 0.03), h - r];
    for i in 0..9 {
        let a = PI - 0.25 - i as f32 * 0.62;
        let r = r * (1.0 - 0.085 * i as f32);
        path.push([middle[0] + e * r * a.cos(), middle[1] + r * a.sin()]);
    }
    t.bars(IRON, &path, [w, w * 1.1], 0.0, false);
    t
}

/// A bat with its wings out, `half` its span, cut from sheet iron.
pub(super) fn bat_sign(half: f32) -> Tracery {
    let mut t = Tracery::new();
    const WING: [P; 13] = [
        [0.07, 0.24],
        [0.10, 0.36],
        [0.13, 0.20],
        [0.30, 0.30],
        [0.55, 0.46],
        [0.68, 0.40],
        [1.0, 0.10],
        [0.84, 0.10],
        [0.74, -0.10],
        [0.58, 0.0],
        [0.42, -0.24],
        [0.28, -0.10],
        [0.12, -0.26],
    ];
    let mut outline: Vec<P> = WING.iter().rev().map(|&p| p.map(|v| v * half)).collect();
    outline.extend(WING.iter().map(|&[x, y]| [-x * half, y * half]));
    outline.push([0.0, -0.48 * half]);
    t.cut(IRON, &outline, [-0.012, 0.012]);
    t
}

/// A post `h` high standing on the origin: a square standard with a moulded
/// foot, four gablets round its head and a spike with a ball on it.
pub(super) fn post(h: f32) -> Tracery {
    let mut t = Tracery::new();
    let shaft = h * 0.70;
    t.solid(IRON, [0.105, shaft, 0.105], [0.0, shaft / 2.0, 0.0]);
    for (y, w, tall) in [
        (0.05, 0.17, 0.10),
        (0.14, 0.14, 0.06),
        (shaft * 0.58, 0.14, 0.05),
        (shaft - 0.05, 0.15, 0.05),
        (shaft + 0.02, 0.18, 0.05),
    ] {
        t.block(IRON, [w, tall, w], [0.0, y, 0.0]);
    }
    let mut gable = Tracery::new();
    gable.cut(
        IRON,
        &[[-0.075, 0.0], [0.075, 0.0], [0.0, 0.17]],
        [-0.092, -0.070],
    );
    let gable = t.motif(gable);
    for side in 0..4 {
        t.set(
            gable,
            [0.0, shaft + 0.04, 0.0],
            quat_y(side as f32 * FRAC_PI_2),
        );
    }
    t.spike(
        IRON,
        [0.13, h * 0.24, 0.13],
        [0.0, shaft + 0.03, 0.0],
        id_quat(),
        0.80,
    );
    let head = shaft + 0.03 + h * 0.24;
    t.spike(
        IRON,
        [0.075, 0.075, 0.075],
        [0.0, head - 0.045, 0.0],
        quat_y(0.785),
        0.0,
    );
    let tip = t.motif(spear(0.16));
    t.set(tip, [0.0, head + 0.015, 0.0], id_quat());
    t
}

/// A railing `long` in the middle of X with `n` bars: a rail at each of
/// `rails`, arches crossing between them from the middle one up, a spear on
/// each bar and scrolls at their feet.
pub(super) fn railing(t: &mut Tracery, long: f32, n: usize, [foot, middle, top]: [f32; 3]) {
    let apart = long / (n + 1) as f32;
    let x = |i: f32| -long / 2.0 + apart * (i + 1.0);
    for (y, h) in [(foot, 0.045), (middle, 0.035), (top, 0.040)] {
        t.solid(IRON, [long + 0.07, h, 0.084], [0.0, y, 0.0]);
    }
    let head = t.motif(spear(0.17));
    let mut arches = Tracery::new();
    let arch = Arch {
        half: apart,
        spring: 0.0,
        sharp: 0.92,
    };
    arches.bars(IRON, &arch.head(4), [0.026, 0.026], 0.0, false);
    let arches = t.motif(arches);
    let rise = top - middle;
    let mut eye = Tracery::new();
    eye.bars(
        IRON,
        &foil([0.0, 0.0], rise * 0.36, 4, 3, 0.785),
        [0.020, 0.022],
        0.0,
        true,
    );
    let eye = t.motif(eye);
    let curls = [-1.0, 1.0].map(|e| t.motif(scroll(e, apart * 1.05, 0.020)));
    for i in 0..n {
        let tall = top + 0.10 + 0.07 * (i % 2) as f32;
        t.block(
            IRON,
            [0.030, tall - foot + 0.06, 0.072],
            [x(i as f32), (tall + foot - 0.06) / 2.0, 0.0],
        );
        t.set(head, [x(i as f32), tall, 0.0], id_quat());
        for (k, curl) in curls.into_iter().enumerate() {
            let z = [0.008, -0.008][k];
            t.set(curl, [x(i as f32), foot + 0.01, z], id_quat());
        }
    }
    for i in 0..=n {
        t.set(
            eye,
            [x(i as f32 - 0.5), middle + rise / 2.0, 0.0],
            id_quat(),
        );
    }
    for i in 0..n {
        t.set(
            arches,
            [x(i as f32), middle - apart * 1.55, 0.0084 * (i % 2) as f32],
            id_quat(),
        );
    }
}

/// A strap hinge from the origin along +X for the side `e`, `long` metres,
/// ending in two curls round a leaf.
pub(super) fn hinge(e: f32, long: f32) -> Tracery {
    let mut t = Tracery::new();
    t.block(
        IRON,
        [long * 0.8, 0.045, 0.030],
        [e * long * 0.40, 0.0, 0.0],
    );
    for up in [-1.0, 1.0] {
        let curl = scroll(-up * e, long * 0.36, 0.028);
        t.add(
            curl,
            [e * long * 0.52, 0.0, 0.004 * up],
            quat_z(-e * FRAC_PI_2 + up * e * 0.55),
        );
    }
    t.add(
        spear(long * 0.24),
        [e * long * 0.79, 0.0, 0.0],
        quat_z(-e * FRAC_PI_2),
    );
    t
}

/// A cross of iron standing on the origin, `h` high, each of its three free
/// ends a trefoil.
pub(super) fn cross(h: f32) -> Tracery {
    let mut t = Tracery::new();
    let w = h * 0.05;
    let at = h * 0.62;
    t.block(IRON, [w, h * 0.92, w], [0.0, h * 0.46, 0.0]);
    t.block(IRON, [h * 0.52, w, w * 1.1], [0.0, at, 0.0]);
    let ring = super::tracery::ring([0.0, at], h * 0.13, 10);
    t.bars(IRON, &ring, [w * 0.7, w * 0.7], 0.0, true);
    let end = t.motif({
        let mut end = Tracery::new();
        end.cut(
            IRON,
            &foil([0.0, h * 0.05], h * 0.075, 3, 4, FRAC_PI_2),
            [-w * 0.45, w * 0.45],
        );
        end
    });
    t.set(end, [0.0, h * 0.90, 0.0], id_quat());
    for e in [-1.0, 1.0] {
        t.set(
            end,
            [e * h * 0.25, at, 0.0],
            quat_mul(quat_z(-e * FRAC_PI_2), id_quat()),
        );
    }
    t
}

/// One leaf of a pair of gates, hung at the origin and reaching along +X to
/// the side `e`, `w` wide: bars under a top rail that climbs from `low` at
/// the hinge to `high` where the leaves meet, a rose of foils in its middle.
pub(super) fn gate_leaf(e: f32, w: f32, [low, high]: [f32; 2]) -> Tracery {
    let mut t = Tracery::new();
    let top = |x: f32| low + (high - low) * (1.0 - (FRAC_PI_2 * x / w).cos()).powf(0.8);
    for (x, h, thick) in [(0.03, low + 0.10, 0.086), (w - 0.03, high + 0.05, 0.066)] {
        t.block(IRON, [thick, h, thick], [e * x, h / 2.0, 0.0]);
    }
    let rails = [0.10, low * 0.34, low * 0.44];
    for (i, y) in rails.into_iter().enumerate() {
        t.block(
            IRON,
            [w - 0.02, 0.045 - 0.006 * i as f32, 0.04],
            [e * w / 2.0, y, 0.0],
        );
    }
    let rail: Vec<P> = (0..=6)
        .map(|i| {
            let x = w * i as f32 / 6.0;
            [e * x, top(x)]
        })
        .collect();
    t.bars(IRON, &rail, [0.045, 0.045], 0.0, false);
    let head = t.motif(spear(0.17));
    let n = (w / 0.17).round() as usize;
    for i in 1..n {
        let x = w * i as f32 / n as f32;
        let h = top(x) + 0.09;
        t.block(
            IRON,
            [0.028, h - 0.08, 0.028],
            [e * x, (h + 0.08) / 2.0, 0.0],
        );
        t.set(head, [e * x, h, 0.0], id_quat());
    }
    // Foils between the two lower rails, and a wheel over them.
    let apart = w / n as f32;
    let gap = rails[2] - rails[1];
    let mut eye = Tracery::new();
    eye.bars(
        IRON,
        &foil([0.0; 2], gap * 0.40, 4, 2, 0.785),
        [0.018, 0.022],
        0.0,
        true,
    );
    let eye = t.motif(eye);
    for i in 0..n {
        let at = [
            e * apart * (i as f32 + 0.5),
            (rails[1] + rails[2]) / 2.0,
            0.0,
        ];
        t.set(eye, at, id_quat());
    }
    let wheel = [e * w * 0.52, low * 0.74];
    let r = w * 0.27;
    t.bars(
        IRON,
        &super::tracery::ring(wheel, r, 16),
        [0.035, 0.045],
        0.004,
        true,
    );
    t.bars(
        IRON,
        &foil(wheel, r * 0.86, 5, 4, FRAC_PI_2),
        [0.026, 0.040],
        -0.004,
        true,
    );
    for up in [0.12, low * 0.92] {
        t.block(IRON, [0.11, 0.07, 0.11], [e * 0.03, up, 0.0]);
    }
    t
}
