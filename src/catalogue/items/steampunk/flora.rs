//! What grows on the fair's iron (#972): lamps that hang as lilies, leaves at
//! the foot of a stem, tendrils, and the peacock's fan, the sign of the whole
//! kit - feathers of coloured glass round one hub, each with its eye.

use std::f32::consts::{FRAC_PI_2, PI};

use crate::catalogue::items::util::{
    id_quat, limb, nest, plus, quat_mul, quat_x, quat_y, quat_z, thrown,
};
use crate::making::light::{Lamp, lit};
use crate::pds::Generator;

use super::coats::Coat;
use crate::catalogue::items::steampunk::coats::Wrought;
use crate::making::wrought::{P, leaf, moved, whip};

const IRON: Coat = Coat::Iron;

/// A round stem through `stations` - x, y, z and thickness.
pub(in crate::catalogue::items) fn stem(stations: &[[f32; 4]], rings: u32) -> Generator {
    limb(stations, [8, rings], IRON)
}

/// A lamp that hangs as a lily does: a bell of `glass`, `size` high with its
/// neck at `neck`, a brass calyx over it and its sepals round that.
pub(in crate::catalogue::items) fn lily(
    neck: [f32; 3],
    size: f32,
    glass: Coat,
    lamp: Option<Lamp>,
) -> Vec<Generator> {
    let s = size;
    let bell = [
        (0.40 * s, 0.035 * s),
        (0.47 * s, 0.0),
        (0.49 * s, 0.015 * s),
        (0.36 * s, 0.16 * s),
        (0.285 * s, 0.38 * s),
        (0.255 * s, 0.62 * s),
        (0.17 * s, 0.86 * s),
        (0.0, 0.93 * s),
    ];
    let cap = [
        (0.20 * s, 0.0),
        (0.21 * s, 0.03 * s),
        (0.13 * s, 0.17 * s),
        (0.055 * s, 0.25 * s),
        (0.045 * s, 0.38 * s),
    ];
    let mut sepal = Wrought::new();
    sepal.petal(
        IRON,
        &[
            [0.05 * s, 0.0, 0.05 * s],
            [0.225 * s, -0.10 * s, 0.10 * s],
            [0.315 * s, -0.33 * s, 0.075 * s],
            [0.42 * s, -0.46 * s, 0.0],
        ],
    );
    let mut calyx = Wrought::new();
    calyx.round(&sepal, 5, 0.3);
    let mouth = plus(neck, [0.0, -s, 0.0]);
    let glass = thrown(&bell, 12, mouth, glass);
    let glass = match lamp {
        Some(lamp) => lit(glass, lamp),
        None => glass,
    };
    vec![
        glass,
        thrown(&cap, 10, plus(neck, [0.0, -0.20 * s, 0.0]), Coat::Brass),
        calyx.part(plus(neck, [0.0, 0.02 * s, 0.0]), id_quat()),
    ]
}

/// The leaves a stem of `radius` stands in: `n` of them, `tall`, their tips
/// curling out.
pub(in crate::catalogue::items) fn leaves(
    coat: Coat,
    radius: f32,
    tall: f32,
    n: usize,
    from: f32,
) -> Wrought {
    let wide = PI * radius / n as f32 * 1.5;
    let mut one = Wrought::new();
    one.petal(
        coat,
        &[
            [radius * 1.02, 0.0, wide * 0.75],
            [radius * 1.10, tall * 0.34, wide],
            [radius * 1.22, tall * 0.66, wide * 0.72],
            [radius * 1.55 + 0.10 * tall, tall * 0.92, wide * 0.42],
            [radius * 1.75 + 0.26 * tall, tall * 0.90, 0.0],
        ],
    );
    let mut all = Wrought::new();
    all.round(&one, n, from);
    all
}

/// The tendril of the kit, rising from the origin and curling over to +X,
/// about `h` high, with a leaf where its side shoot leaves it. Turned by half
/// a turn it curls the other way.
pub(in crate::catalogue::items) fn curl(coat: Coat, h: f32, wide: f32) -> Wrought {
    let mut w = Wrought::new();
    let main = whip([0.0, 0.0], FRAC_PI_2 + 0.10, h * 1.65, [0.0, -6.6, 2.6], 12);
    w.strap(coat, &main, [wide, wide * 0.62], wide * 1.1, 0.0);
    let shoot = whip(main[2], FRAC_PI_2 + 0.5, h * 0.72, [0.0, 5.4, 2.2], 7);
    w.strap(coat, &shoot, [wide * 0.75, wide * 0.5], wide * 0.8, 0.0);
    let bud = main[main.len() - 1];
    w.coin(coat, [wide * 0.85, wide * 1.4], [bud[0], bud[1], 0.0]);
    let blade = moved(&leaf(h * 0.42, h * 0.13, 0.10 * h), 0.62, main[3]);
    w.sheet(coat, &blade, 0.0);
    w
}

/// A bracket in the corner under something that sticks out along +X: a stem
/// from `drop` below the origin that swings out `reach` to its underside, and
/// curls back into the corner.
pub(in crate::catalogue::items) fn bracket(
    coat: Coat,
    reach: f32,
    drop: f32,
    wide: f32,
) -> Wrought {
    let mut w = Wrought::new();
    let n = 9;
    let sweep: Vec<P> = (0..=n)
        .map(|i| {
            let a = FRAC_PI_2 * i as f32 / n as f32;
            [reach * (1.0 - a.cos()), -drop * (1.0 - a.sin())]
        })
        .collect();
    w.strap(coat, &sweep, [wide, wide], wide * 1.1, 0.0);
    let small = reach.min(drop);
    let tendril = whip(
        sweep[3],
        FRAC_PI_2 + 0.15,
        small * 1.25,
        [0.0, 6.4, 2.0],
        10,
    );
    w.strap(coat, &tendril, [wide * 0.75, wide * 0.5], wide * 0.8, 0.0);
    let blade = moved(
        &leaf(small * 0.40, small * 0.13, -0.05 * small),
        1.25,
        sweep[5],
    );
    w.sheet(coat, &blade, 0.0);
    w
}

/// How a fan is glazed, from its hub to its rim, and the eye of a feather.
pub(in crate::catalogue::items) const GLASS: [Coat; 3] = [Coat::Amber, Coat::Sea, Coat::Blue];

/// The peacock's fan: `n` feathers of glass round a hub at the origin, `r`
/// long, opening `half` to each side of the upright. `cup` bends the feathers
/// forward, as a shell; 0 is a flat window.
pub(in crate::catalogue::items) fn fan(r: f32, n: usize, half: f32, cup: f32) -> Wrought {
    let step = 2.0 * half / n as f32;
    let s = (step / 2.0).tan();
    let iron = (r * 0.028).clamp(0.018, 0.09);
    // One feather, upright: its two ribs' halves are left to the ribs.
    let mut feather = Wrought::new();
    let inset = iron * 0.4;
    let band = |from: f32, to: f32| -> Vec<P> {
        let [a, b] = [from * r, to * r];
        let [p, q] = [a * s - inset, b * s - inset];
        vec![
            [-p, a],
            [0.0, a + 0.10 * p],
            [p, a],
            [q, b],
            [q * 0.5, b + 0.16 * q],
            [0.0, b + 0.22 * q],
            [-q * 0.5, b + 0.16 * q],
            [-q, b],
        ]
    };
    let tip = 0.74 * r;
    let wide = tip * s;
    let lobe = r - tip;
    let crown = |grow: f32| -> Vec<P> {
        (0..=8)
            .map(|i| {
                let a = PI * i as f32 / 8.0;
                [
                    (wide * 1.04 + grow) * a.cos(),
                    tip + (lobe + grow) * a.sin().max(0.0).powf(0.85),
                ]
            })
            .collect()
    };
    feather.sheet(GLASS[0], &band(0.14, 0.42), 0.0);
    feather.sheet(GLASS[1], &band(0.45, 0.70), 0.0);
    let mut head = crown(-inset);
    head.push([-wide * 0.9, tip * 0.985]);
    head.push([wide * 0.9, tip * 0.985]);
    feather.sheet(GLASS[2], &head, 0.0);
    let eye = (wide * 0.52).min(lobe * 0.34);
    let middle = [0.0, tip + lobe * 0.44, 0.0];
    feather.coin(GLASS[0], [eye, iron * 0.9], middle);
    feather.coin(Coat::Enamel, [eye * 0.52, iron * 1.5], middle);
    feather.strap(IRON, &crown(0.0), [iron * 1.2; 2], iron * 1.5, 0.0);
    for [at, bow] in [[0.435, 0.0], [0.72, 0.0]] {
        let y = at * r;
        let x = y * s;
        feather.strap(
            IRON,
            &[[-x, y], [bow, y + 0.13 * x], [x, y]],
            [iron * 0.8; 2],
            iron,
            0.0,
        );
    }
    let mut rib = Wrought::new();
    rib.strap(
        IRON,
        &[[0.0, 0.06 * r], [0.0, 0.42 * r], [0.0, 0.755 * r]],
        [iron * 1.6, iron],
        iron * 1.8,
        0.0,
    );
    let mut w = Wrought::new();
    let lean = |a: f32| quat_mul(quat_z(a), quat_x(-cup));
    for i in 0..n {
        w.set(&feather, [0.0; 3], lean(half - step * (i as f32 + 0.5)));
    }
    for i in 0..=n {
        w.set(&rib, [0.0; 3], lean(half - step * i as f32));
    }
    w.coin(Coat::Brass, [r * 0.115, iron * 3.2], [0.0; 3]);
    w.coin(IRON, [r * 0.060, iron * 4.2], [0.0; 3]);
    w
}

/// A bud on the end of something upright: a brass drop, `h` high from `foot`,
/// in a cup of leaves.
pub(in crate::catalogue::items) fn bud(foot: [f32; 3], h: f32, coat: Coat) -> Vec<Generator> {
    let drop = [
        (0.10 * h, 0.0),
        (0.17 * h, 0.05 * h),
        (0.11 * h, 0.12 * h),
        (0.22 * h, 0.26 * h),
        (0.235 * h, 0.38 * h),
        (0.13 * h, 0.62 * h),
        (0.045 * h, 0.80 * h),
        (0.0, h),
    ];
    // The cup lies on the drop's outside, its tips curling off it.
    let mut leaf = Wrought::new();
    leaf.petal(
        IRON,
        &[
            [0.135 * h, 0.10 * h, 0.050 * h],
            [0.250 * h, 0.25 * h, 0.105 * h],
            [0.262 * h, 0.38 * h, 0.085 * h],
            [0.290 * h, 0.47 * h, 0.045 * h],
            [0.360 * h, 0.52 * h, 0.0],
        ],
    );
    let mut cup = Wrought::new();
    cup.round(&leaf, 5, 0.0);
    vec![thrown(&drop, 10, foot, coat), cup.part(foot, id_quat())]
}

/// A railing `long` metres in the middle of X and `high`: two rails, stems
/// that rise between them in pairs and part under the upper one, and an eye
/// of glass where they part.
pub(in crate::catalogue::items) fn railing(long: f32, high: f32) -> Wrought {
    let n = (long / (0.62 * high)).round().max(1.0) as usize;
    let apart = long / n as f32;
    let mut one = Wrought::new();
    let half = apart / 2.0;
    let rise = high - 0.16;
    let side = whip([0.0, 0.10], FRAC_PI_2, rise * 1.22, [-0.35, -3.6, 3.0], 8);
    let mut arm = Wrought::new();
    // It ends under the rail, whatever the room between two of them.
    let far = side.iter().map(|p| p[0]).fold(0.0, f32::max);
    let top = side.iter().map(|p| p[1]).fold(0.0, f32::max);
    let side: Vec<P> = side
        .iter()
        .map(|p| {
            [
                0.018 + p[0] * (half * 0.86 / far),
                0.10 + (p[1] - 0.10) * (high - 0.12) / (top - 0.10) * 0.97,
            ]
        })
        .collect();
    arm.strap(IRON, &side, [0.030, 0.020], 0.030, 0.0);
    one.pair(&arm, [0.0; 3]);
    one.block(IRON, [0.030, high - 0.06, 0.036], [half, high / 2.0, 0.0]);
    one.coin(Coat::Brass, [0.034, 0.05], [0.0, high * 0.60, 0.0]);
    let mut w = Wrought::new();
    for i in 0..n {
        let x = -long / 2.0 + apart * (i as f32 + 0.5);
        w.set(&one, [x, 0.0, 0.0], id_quat());
    }
    w.block(
        IRON,
        [0.050, high - 0.05, 0.050],
        [-long / 2.0, high / 2.0, 0.0],
    );
    w.block(IRON, [long + 0.04, 0.045, 0.045], [0.0, 0.09, 0.0]);
    w.block(IRON, [long + 0.07, 0.055, 0.075], [0.0, high, 0.0]);
    w
}

/// A crest `long` metres for a ridge: curls back to back, a bud between.
pub(in crate::catalogue::items) fn crest(long: f32, high: f32) -> Wrought {
    let n = (long / (1.3 * high)).round().max(1.0) as usize;
    let apart = long / n as f32;
    let one = curl(IRON, high * 0.80, high * 0.085);
    let mut w = Wrought::new();
    w.block(
        IRON,
        [long, high * 0.10, high * 0.16],
        [0.0, high * 0.05, 0.0],
    );
    let mut spear = Wrought::new();
    spear.rod(
        IRON,
        [0.0, high * 0.03, 0.0],
        [0.0, high * 0.8, 0.0],
        high * 0.045,
        0.4,
    );
    spear.sheet(
        Coat::Brass,
        &moved(
            &leaf(high * 0.42, high * 0.20, 0.0),
            FRAC_PI_2,
            [0.0, high * 0.70],
        ),
        0.0,
    );
    for i in 0..=n {
        let x = -long / 2.0 + apart * i as f32;
        w.set(&spear, [x, 0.0, 0.0], id_quat());
        if i < n {
            w.set(&one, [x + high * 0.08, high * 0.08, 0.004], id_quat());
        }
        if i > 0 {
            w.set(&one, [x - high * 0.08, high * 0.08, -0.004], quat_y(PI));
        }
    }
    w
}

/// `root` with `parts` standing on it, their ornaments bound.
pub(in crate::catalogue::items) fn stand(root: Generator, parts: Vec<Generator>) -> Generator {
    nest(root, crate::catalogue::items::util::bind(parts))
}
