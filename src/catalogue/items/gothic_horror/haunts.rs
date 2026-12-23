//! What haunts the drowned parish (#972): ravens and owls, bats' wings and
//! angels' wings, clean skulls and long bones, ivy, thorned roses, hourglasses
//! and the candles somebody still lights.
//!
//! Everything faces the front (-Z). A part of its own is a [`Generator`];
//! what is flat and comes in numbers - leaves, feathers, petals - is cut into
//! a [`Tracery`].

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use crate::catalogue::items::fx::light::{Lamp, lit};
use crate::catalogue::items::util::{
    blob_box, blob_ellipsoid, blob_group, boss, carried, carved, cushion, drum, id_quat, jitter,
    lathe, limb, plus, prim, quat_mul, quat_x, quat_y, quat_z, slab, thrown, tipped, tooth,
};
use crate::pds::{Fp4, Generator, SovereignMaterialSettings};

use super::coats::Coat;
use super::tracery::{Arch, P, Tracery, spun};

// ---------------------------------------------------------------------------
// Birds
// ---------------------------------------------------------------------------

/// A raven with folded wings, its feet at `at`, `size` 1 half a metre from
/// beak to tail.
pub(in crate::catalogue::items) fn raven(at: [f32; 3], turn: f32, size: f32) -> Vec<Generator> {
    let mut parts = vec![limb(
        &[
            [0.0, 0.13, 0.19, 0.014],
            [0.0, 0.165, 0.10, 0.055],
            [0.0, 0.195, 0.01, 0.080],
            [0.0, 0.235, -0.06, 0.074],
            [0.0, 0.285, -0.105, 0.048],
            [0.0, 0.325, -0.130, 0.052],
            [0.0, 0.330, -0.172, 0.036],
            [0.0, 0.322, -0.205, 0.012],
        ],
        [10, 3],
        Coat::Raven,
    )];
    parts.push(limb(
        &[
            [0.0, 0.326, -0.185, 0.023],
            [0.0, 0.322, -0.235, 0.017],
            [0.0, 0.300, -0.272, 0.010],
        ],
        [6, 2],
        Coat::Iron,
    ));
    parts.push(tipped(
        cushion(
            [0.040, 0.010, 0.11],
            [0.6; 2],
            [6, 10],
            [0.0, 0.115, 0.23],
            Coat::Raven,
        ),
        quat_x(0.35),
    ));
    for e in [-1.0, 1.0] {
        let wing = cushion(
            [0.017, 0.055, 0.155],
            [0.9, 0.8],
            [6, 12],
            [e * 0.072, 0.190, 0.055],
            Coat::Raven,
        );
        parts.push(tipped(wing, quat_mul(quat_y(e * 0.16), quat_x(0.42))));
        parts.push(limb(
            &[
                [e * 0.035, 0.14, 0.0, 0.016],
                [e * 0.038, 0.0, -0.01, 0.010],
                [e * 0.042, -0.012, -0.055, 0.010],
            ],
            [5, 2],
            Coat::Iron,
        ));
    }
    parts.push(boss(
        [0.052, 0.010, 0.010],
        [4, 8],
        [0.0, 0.338, -0.142],
        Coat::Gilt,
    ));
    carried(parts, at, quat_y(turn), size)
}

/// The outline of a feather `long`, `wide` at its widest, its quill at the
/// origin.
fn feather(long: f32, wide: f32) -> Vec<P> {
    vec![
        [-0.30 * wide, 0.0],
        [0.30 * wide, 0.0],
        [0.50 * wide, 0.62 * long],
        [0.40 * wide, 0.86 * long],
        [0.0, long],
        [-0.36 * wide, 0.93 * long],
        [-0.50 * wide, 0.66 * long],
    ]
}

/// A feathered wing on the side `e`, its shoulder at the origin, spread in
/// the plane of X and Y: raised high, its tips pointing up and out.
pub(super) fn feathered_wing(coat: Coat, e: f32, span: f32) -> Tracery {
    let mut t = Tracery::new();
    // The arm, from the shoulder up to the wrist.
    let arm =
        [[0.0, 0.0], [0.16, 0.20], [0.30, 0.46], [0.34, 0.62]].map(|p: P| p.map(|v| v * span));
    let on_arm = |u: f32| -> P {
        let s = u * 3.0;
        let i = (s as usize).min(2);
        let f = s - i as f32;
        [0, 1].map(|k| arm[i][k] * (1.0 - f) + arm[i + 1][k] * f)
    };
    // Three rows, the long ones behind.
    for (row, (n, long, wide, from, to)) in [
        (10, 0.62, 0.115, 2.35, 0.42),
        (9, 0.40, 0.100, 2.20, 0.55),
        (7, 0.22, 0.090, 2.05, 0.70),
    ]
    .into_iter()
    .enumerate()
    {
        for i in 0..n {
            let u = i as f32 / (n - 1) as f32;
            let [x, y] = on_arm(u);
            let lean = from + (to - from) * u;
            let long = span * long * (0.62 + 0.38 * u);
            let z = -0.022 * row as f32 * span - 0.004 * i as f32 * span + 0.01;
            // Each feather lies a little askew, so that light tells them apart.
            let turn = quat_mul(quat_z(-e * lean), quat_y(0.22 + 0.05 * (i % 3) as f32));
            t.plate_turned(coat, &feather(long, span * wide), [e * x, y, z], turn);
        }
    }
    for i in 0..3 {
        let [a, b] = [arm[i], arm[i + 1]];
        let w = span * (0.075 - 0.012 * i as f32);
        t.strut(
            coat,
            [e * a[0], a[1], -0.05 * span],
            [e * b[0], b[1] + 0.02 * span, -0.05 * span],
            [w, w],
            0.78,
            0.0,
        );
    }
    t
}

/// A bat's wing on the side `e`, its shoulder at the origin, half open in
/// the plane of X and Y: its skin a plate, its fingers bars in `bone`.
pub(super) fn bat_wing(skin: Coat, bone: Coat, e: f32, span: f32) -> Tracery {
    let mut t = Tracery::new();
    let of = |p: P| [e * p[0] * span, p[1] * span];
    let wrist = [0.36, 0.52];
    // The tips of the fingers, from the topmost to the one by the body.
    const TIPS: [P; 5] = [
        [0.84, 0.86],
        [1.0, 0.36],
        [0.82, -0.06],
        [0.48, -0.30],
        [0.10, -0.42],
    ];
    let mut outline = vec![[0.0, 0.05], wrist];
    for (i, tip) in TIPS.into_iter().enumerate() {
        if i > 0 {
            // The skin hangs in a bay between two fingers.
            let from = TIPS[i - 1];
            for u in [0.28, 0.5, 0.72_f32] {
                let sag = 0.62 * (u * (1.0 - u));
                let on = [0, 1].map(|k| from[k] * (1.0 - u) + tip[k] * u);
                outline.push([0, 1].map(|k| on[k] + (wrist[k] - on[k]) * sag * 1.5));
            }
        }
        outline.push(tip);
    }
    outline.push([0.0, -0.22]);
    let outline: Vec<P> = outline.into_iter().map(of).collect();
    t.plate(skin, &outline, 0.0);
    let bar = |t: &mut Tracery, a: P, b: P, w: f32, taper: f32| {
        let [a, b] = [of(a), of(b)];
        let w = w * span;
        t.strut(
            bone,
            [a[0], a[1], 0.0],
            [b[0], b[1], 0.0],
            [w, w],
            0.78,
            taper,
        );
    };
    bar(&mut t, [0.0, 0.0], [0.38, 0.55], 0.085, 0.25);
    for tip in TIPS {
        bar(&mut t, wrist, tip, 0.052, 0.65);
    }
    // The claw at the wrist.
    bar(&mut t, wrist, [0.33, 0.70], 0.055, 0.9);
    t
}

/// An owl, its feet at `at`, `size` 1 half a metre tall. Its eyes have a
/// spark in them.
pub(in crate::catalogue::items) fn owl(at: [f32; 3], turn: f32, size: f32) -> Vec<Generator> {
    let egg = [
        (0.0, 0.0),
        (0.085, 0.01),
        (0.130, 0.10),
        (0.135, 0.20),
        (0.112, 0.30),
        (0.090, 0.35),
        (0.0, 0.37),
    ];
    let mut parts = vec![
        thrown(&egg, 14, [0.0; 3], Coat::Owl),
        cushion(
            [0.122, 0.095, 0.105],
            [0.9, 0.85],
            [10, 16],
            [0.0, 0.40, -0.01],
            Coat::Owl,
        ),
        cushion(
            [0.085, 0.13, 0.05],
            [0.9; 2],
            [8, 12],
            [0.0, 0.17, -0.098],
            Coat::Bone,
        ),
        tooth(0.018, 0.055, 6, [0.0, 0.375, -0.118], Coat::Iron),
    ];
    for e in [-1.0, 1.0] {
        parts.push(tipped(
            boss(
                [0.062, 0.066, 0.026],
                [8, 14],
                [e * 0.052, 0.405, -0.088],
                Coat::Bone,
            ),
            quat_y(e * 0.30),
        ));
        parts.push(boss(
            [0.028, 0.028, 0.016],
            [6, 12],
            [e * 0.054, 0.408, -0.112],
            Coat::Candle,
        ));
        parts.push(boss(
            [0.014, 0.015, 0.010],
            [6, 8],
            [e * 0.053, 0.408, -0.125],
            Coat::Dark,
        ));
        parts.push(limb(
            &[
                [e * 0.060, 0.455, -0.040, 0.030],
                [e * 0.092, 0.530, -0.020, 0.010],
            ],
            [6, 2],
            Coat::Owl,
        ));
        let wing = cushion(
            [0.030, 0.150, 0.085],
            [0.9, 0.8],
            [8, 12],
            [e * 0.120, 0.175, 0.02],
            Coat::Bark,
        );
        parts.push(tipped(wing, quat_z(e * 0.10)));
        parts.push(cushion(
            [0.032, 0.018, 0.040],
            [0.7; 2],
            [6, 8],
            [e * 0.050, 0.010, -0.085],
            Coat::Iron,
        ));
    }
    carried(parts, at, quat_y(turn), size)
}

/// A beast of stone that leans out of a wall and spits the rain off: its
/// shoulders at `at`, its neck out along -Z once turned, `size` 1 a metre
/// long.
pub(super) fn spout(at: [f32; 3], turn: f32, size: f32) -> Vec<Generator> {
    let mut parts = vec![
        limb(
            &[
                [0.0, -0.10, 0.25, 0.15],
                [0.0, -0.04, -0.05, 0.145],
                [0.0, 0.03, -0.35, 0.105],
                [0.0, 0.11, -0.62, 0.085],
                [0.0, 0.14, -0.78, 0.110],
                [0.0, 0.12, -0.92, 0.080],
                [0.0, 0.09, -1.02, 0.050],
            ],
            [8, 3],
            Coat::Carved,
        ),
        // Its jaw hangs open.
        limb(
            &[
                [0.0, 0.06, -0.76, 0.060],
                [0.0, -0.03, -0.90, 0.045],
                [0.0, -0.05, -0.98, 0.022],
            ],
            [6, 2],
            Coat::Carved,
        ),
    ];
    for e in [-1.0, 1.0] {
        parts.push(limb(
            &[
                [e * 0.06, 0.20, -0.76, 0.040],
                [e * 0.13, 0.31, -0.66, 0.026],
                [e * 0.12, 0.38, -0.54, 0.010],
            ],
            [5, 2],
            Coat::Carved,
        ));
    }
    carried(parts, at, quat_y(turn), size)
}

/// A hooded mourner in stone with great wings, `size` 1 a man's height
/// without them: it bows over the hourglass in its hands.
pub(super) fn mourner(at: [f32; 3], turn: f32, size: f32, span: f32) -> Vec<Generator> {
    let mut parts = vec![
        limb(
            &[
                [0.0, 0.0, 0.0, 0.330],
                [0.0, 0.10, 0.0, 0.300],
                [0.0, 0.45, 0.02, 0.225],
                [0.0, 0.85, 0.02, 0.170],
                [0.0, 1.10, 0.0, 0.185],
                [0.0, 1.27, -0.02, 0.150],
                [0.0, 1.38, -0.05, 0.080],
            ],
            [16, 4],
            Coat::Carved,
        ),
        cushion(
            [0.255, 0.105, 0.145],
            [0.9; 2],
            [8, 16],
            [0.0, 1.23, -0.01],
            Coat::Carved,
        ),
        // The hood, and nothing in it.
        limb(
            &[
                [0.0, 1.34, 0.02, 0.120],
                [0.0, 1.47, -0.03, 0.140],
                [0.0, 1.58, -0.05, 0.120],
                [0.0, 1.68, -0.02, 0.070],
                [0.0, 1.73, 0.04, 0.012],
            ],
            [12, 4],
            Coat::Carved,
        ),
        tipped(
            boss(
                [0.085, 0.115, 0.055],
                [8, 14],
                [0.0, 1.475, -0.130],
                Coat::Dark,
            ),
            quat_x(-0.18),
        ),
    ];
    // The folds of the robe.
    for i in 0..7 {
        let a = -1.25 + 2.5 * i as f32 / 6.0;
        let (s, c) = a.sin_cos();
        let out = |r: f32, y: f32, thick: f32| [r * s, y, -r * c, thick];
        parts.push(limb(
            &[
                out(0.165, 1.02 - 0.05 * (i % 2) as f32, 0.012),
                out(0.195, 0.72, 0.026),
                out(0.250, 0.38, 0.036),
                out(0.325, 0.03, 0.046),
            ],
            [5, 3],
            Coat::Carved,
        ));
    }
    for e in [-1.0, 1.0] {
        // An arm in its wide sleeve.
        parts.push(limb(
            &[
                [e * 0.215, 1.24, -0.02, 0.075],
                [e * 0.285, 1.05, -0.09, 0.085],
                [e * 0.215, 0.96, -0.24, 0.100],
                [e * 0.110, 0.965, -0.325, 0.085],
            ],
            [8, 4],
            Coat::Carved,
        ));
        parts.push(limb(
            &[
                [e * 0.125, 0.97, -0.32, 0.030],
                [e * 0.075, 0.955, -0.385, 0.028],
                [e * 0.030, 0.930, -0.400, 0.018],
            ],
            [6, 3],
            Coat::Trim,
        ));
        let wing = feathered_wing(Coat::Trim, e, span);
        parts.push(wing.at([e * 0.05, 1.02, 0.17]));
    }
    parts.extend(hourglass([0.0, 0.925, -0.385], 0.30, Coat::Gilt));
    carried(parts, at, quat_y(turn), size)
}

// ---------------------------------------------------------------------------
// Bones
// ---------------------------------------------------------------------------

/// A clean skull, its jaw on the ground at the origin, `size` 1 a quarter of
/// a metre high. `eyes` is what is in its sockets.
pub(in crate::catalogue::items) fn skull(
    at: [f32; 3],
    turn: Fp4,
    size: f32,
    coat: Coat,
    eyes: Coat,
) -> Vec<Generator> {
    let mut lumps = vec![
        blob_ellipsoid([0.0, 0.165, 0.025], [0.098, 0.092, 0.122], 0.03),
        blob_ellipsoid([0.0, 0.130, -0.055], [0.080, 0.050, 0.060], 0.03),
        blob_box([0.0, 0.070, -0.075], [0.040, 0.042, 0.040], 0.03),
        blob_box([0.0, 0.020, -0.072], [0.044, 0.018, 0.042], 0.015),
        blob_ellipsoid([-0.068, 0.090, -0.060], [0.022, 0.018, 0.050], 0.02),
        blob_ellipsoid([0.068, 0.090, -0.060], [0.022, 0.018, 0.050], 0.02),
        blob_box([-0.054, 0.045, -0.035], [0.010, 0.035, 0.020], 0.015),
        blob_box([0.054, 0.045, -0.035], [0.010, 0.035, 0.020], 0.015),
    ];
    for e in [-1.0, 1.0] {
        lumps.push(carved(blob_ellipsoid(
            [e * 0.040, 0.122, -0.118],
            [0.028, 0.026, 0.044],
            0.008,
        )));
    }
    lumps.push(carved(blob_ellipsoid(
        [0.0, 0.080, -0.122],
        [0.013, 0.021, 0.028],
        0.006,
    )));
    let mut parts = vec![prim(
        blob_group(lumps, 30, coat.into()),
        [0.0; 3],
        id_quat(),
    )];
    for e in [-1.0, 1.0] {
        parts.push(boss(
            [0.024, 0.022, 0.012],
            [6, 10],
            [e * 0.040, 0.122, -0.080],
            eyes,
        ));
    }
    // Its teeth, a dark line between two rows.
    parts.push(cushion(
        [0.036, 0.013, 0.012],
        [0.4; 2],
        [4, 10],
        [0.0, 0.040, -0.106],
        Coat::Dark,
    ));
    for x in [-0.024, -0.008, 0.008, 0.024_f32] {
        parts.push(slab(
            [0.013, 0.020, 0.010],
            [x, 0.046, -0.114 + x * x * 6.0],
            coat,
        ));
    }
    carried(parts, at, turn, size)
}

/// A long bone from `a`, `long` metres along Y once turned: a knuckled head
/// at either end.
pub(in crate::catalogue::items) fn long_bone(
    at: [f32; 3],
    turn: Fp4,
    long: f32,
    thick: f32,
    coat: impl Into<SovereignMaterialSettings>,
) -> Generator {
    let profile = [
        (0.0, 0.0),
        (1.5, 0.012),
        (1.95, 0.05),
        (1.7, 0.10),
        (1.08, 0.18),
        (0.95, 0.34),
        (0.90, 0.55),
        (1.05, 0.78),
        (1.75, 0.90),
        (2.0, 0.95),
        (1.45, 0.988),
        (0.0, 1.0),
    ]
    .map(|(r, y): (f32, f32)| (r * thick, y * long));
    prim(lathe(&profile, 10, true, coat.into()), at, turn)
}

// ---------------------------------------------------------------------------
// Leaves and roses
// ---------------------------------------------------------------------------

/// An ivy leaf hanging from the origin, `size` long.
fn ivy_leaf(size: f32) -> Vec<P> {
    const HALF: [P; 5] = [
        [0.13, 0.05],
        [0.42, 0.06],
        [0.30, -0.26],
        [0.52, -0.46],
        [0.17, -0.58],
    ];
    let mut outline = vec![[0.0, -1.0]];
    outline.extend(HALF.iter().rev().copied());
    outline.push([0.0, -0.04]);
    outline.extend(HALF.iter().map(|&[x, y]| [-x, y]));
    spun(&outline, size, 0.0)
}

/// Ivy on a wall that faces the front at the plane z = 0: it grows from
/// `roots` up along `run` (points on the wall), `spread` to either side.
/// `leaf` is a leaf's length and `thick` how many sprigs stand to a metre.
pub(super) fn ivy(runs: &[&[P]], leaf: f32, spread: f32, thick: f32) -> Tracery {
    let mut t = Tracery::new();
    // A sprig: seven leaves, no two in one plane.
    let mut sprig = Tracery::new();
    let shape = ivy_leaf(leaf);
    for i in 0..7 {
        let turn = TAU * i as f32 / 7.0 + jitter(i, 3) * 0.4;
        let out = leaf * (0.30 + 0.45 * ((i * 3) % 7) as f32 / 6.0);
        let hang = quat_mul(
            quat_z(jitter(i, 5) * 0.9),
            quat_mul(
                quat_x(0.45 + 0.25 * jitter(i, 7)),
                quat_y(jitter(i, 9) * 0.5),
            ),
        );
        sprig.plate_turned(
            Coat::Ivy,
            &shape,
            [
                out * turn.cos(),
                out * turn.sin() + leaf * 0.5,
                -0.02 * leaf - 0.035 * leaf * i as f32,
            ],
            hang,
        );
    }
    let sprig = t.motif(sprig);
    let mut salt = 0;
    for path in runs {
        for step in path.windows(2) {
            let [a, b] = [step[0], step[1]];
            let long = (b[0] - a[0]).hypot(b[1] - a[1]);
            t.strut(
                Coat::Bark,
                [a[0], a[1], -0.008],
                [b[0], b[1], -0.008],
                [leaf * 0.20, leaf * 0.20],
                0.6,
                0.25,
            );
            let n = (long * thick).round().max(1.0) as usize;
            for i in 0..n {
                salt += 1;
                let u = (i as f32 + 0.5) / n as f32;
                let off = spread * jitter(salt, 11);
                let at = [0, 1].map(|k| a[k] + (b[k] - a[k]) * u);
                let across = [(b[1] - a[1]) / long, (a[0] - b[0]) / long];
                t.set(
                    sprig,
                    [
                        at[0] + across[0] * off,
                        at[1] + across[1] * off,
                        -0.004 - 0.02 * leaf * (salt % 4) as f32,
                    ],
                    quat_z(jitter(salt, 13) * 1.4),
                );
            }
        }
    }
    t
}

/// A blown rose facing the front, `r` to its outer petals' edge.
pub(super) fn rose(coat: Coat, r: f32) -> Tracery {
    let mut t = Tracery::new();
    let petal = [
        [-0.30, 0.0],
        [0.30, 0.0],
        [0.50, 0.55],
        [0.30, 0.95],
        [-0.24, 1.0],
        [-0.50, 0.60],
    ];
    for (n, long, open, z, from) in [
        (5, 1.0, 0.45, 0.0, 0.0),
        (5, 0.74, 0.85, -0.08, 0.6),
        (3, 0.50, 1.20, -0.14, 0.2),
    ] {
        for i in 0..n {
            let turn = from + TAU * i as f32 / n as f32;
            t.plate_turned(
                coat,
                &spun(&petal, r * long, 0.0),
                [0.0, 0.0, z * r],
                quat_mul(quat_z(turn), quat_x(-open)),
            );
        }
    }
    t
}

// ---------------------------------------------------------------------------
// Time and light
// ---------------------------------------------------------------------------

/// An hourglass, its foot at `at`, `h` high: bronze caps on three posts, two
/// bulbs of moon-pale glass and what sand is left.
pub(super) fn hourglass(at: [f32; 3], h: f32, frame: Coat) -> Vec<Generator> {
    let r = h * 0.27;
    let bulbs: Vec<(f32, f32)> = [
        (0.0, 0.07),
        (0.78, 0.08),
        (0.84, 0.18),
        (0.66, 0.34),
        (0.16, 0.48),
        (0.16, 0.52),
        (0.66, 0.66),
        (0.84, 0.82),
        (0.78, 0.92),
        (0.0, 0.93),
    ]
    .into_iter()
    .map(|(x, y)| (x * r, y * h))
    .collect();
    let mut parts = vec![thrown(&bulbs, 16, at, Coat::Moon)];
    for y in [0.04, 0.96] {
        parts.push(drum(
            r * 1.12,
            h * 0.08,
            16,
            plus(at, [0.0, y * h, 0.0]),
            frame,
        ));
    }
    for i in 0..3 {
        let a = TAU * i as f32 / 3.0 + FRAC_PI_2;
        let post = [at[0] + r * a.cos(), at[1] + h / 2.0, at[2] + r * a.sin()];
        parts.push(drum((r * 0.10).max(0.010), h * 0.88, 8, post, frame));
    }
    parts
}

/// A candle `h` high with its flame, its foot at `at`; `lamp` where it is the
/// one that lights the place.
pub(in crate::catalogue::items) fn candle(
    at: [f32; 3],
    h: f32,
    lamp: Option<Lamp>,
) -> Vec<Generator> {
    let r = 0.030;
    let wax = [
        (0.0, 0.0),
        (r * 2.1, 0.0),
        (r * 1.5, 0.018),
        (r * 1.05, 0.05),
        (r, h - 0.01),
        (r * 0.75, h),
        (0.0, h - 0.012),
    ];
    let flame = boss(
        [0.016, 0.038, 0.016],
        [8, 10],
        plus(at, [0.0, h + 0.030, 0.0]),
        Coat::Candle,
    );
    vec![
        thrown(&wax, 10, at, Coat::Wax),
        match lamp {
            Some(lamp) => lit(flame, lamp),
            None => flame,
        },
    ]
}

/// A pointed lantern, the middle of its glass at `at`, `h` high over all.
pub(in crate::catalogue::items) fn lantern(
    at: [f32; 3],
    h: f32,
    glass: Coat,
    lamp: Option<Lamp>,
) -> Vec<Generator> {
    vec![lantern_cage(h).at(at), lantern_glass(at, h, glass, lamp)]
}

/// The glass of such a lantern alone, for a building that has its cage among
/// its own ironwork.
pub(super) fn lantern_glass(at: [f32; 3], h: f32, glass: Coat, lamp: Option<Lamp>) -> Generator {
    let [across, tall] = [h * 0.40 - h * 0.0192, h * 0.44 - h * 0.032];
    let pane = slab([across, tall, across], at, glass);
    match lamp {
        Some(lamp) => lit(pane, lamp),
        None => pane,
    }
}

/// The cage alone, round the middle of its glass: iron, a pointed arch in
/// each side, under a spike and a ring.
pub(super) fn lantern_cage(h: f32) -> Tracery {
    let w = h * 0.20;
    let tall = h * 0.44;
    let mut cage = Tracery::new();
    let bar = h * 0.032;
    let arch = Arch {
        half: w - bar,
        spring: tall * 0.05,
        sharp: 1.2,
    };
    for side in 0..4 {
        let turn = quat_y(side as f32 * FRAC_PI_2);
        let mut face = Tracery::new();
        face.bars(Coat::Iron, &arch.head(3), [bar * 0.7, bar], -w, false);
        face.block(Coat::Iron, [bar * 0.6, tall, bar * 0.8], [0.0, 0.0, -w]);
        cage.add(face, [0.0; 3], turn);
        let post = crate::catalogue::items::util::turned(turn, [w, 0.0, w]);
        cage.block(Coat::Iron, [bar * 1.3, tall - bar * 0.4, bar * 1.3], post);
    }
    let lid = 2.0 * w + bar * 3.2;
    cage.block(Coat::Iron, [lid, bar * 1.2, lid], [0.0, -tall / 2.0, 0.0]);
    cage.block(Coat::Iron, [lid, bar * 1.2, lid], [0.0, tall / 2.0, 0.0]);
    cage.spike(
        Coat::Iron,
        [lid * 0.94, h * 0.26, lid * 0.94],
        [0.0, tall / 2.0, 0.0],
        id_quat(),
        0.86,
    );
    cage.spike(
        Coat::Iron,
        [lid * 0.42, h * 0.10, lid * 0.42],
        [0.0, -tall / 2.0, 0.0],
        quat_x(PI),
        0.8,
    );
    let eye = super::tracery::ring([0.0, tall / 2.0 + h * 0.29], h * 0.045, 8);
    cage.bars(Coat::Iron, &eye, [bar * 0.7, bar * 0.7], 0.0, true);
    cage
}
