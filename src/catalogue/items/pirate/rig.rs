//! Everything that came down from the masts (#972): ropes, shrouds, striped
//! awnings cut from sails, flags in the wind, and the ship's lanterns that
//! light the port by night.
//!
//! What is straight and plain is left to [`bind`], which gathers it; what sags
//! or flies is swept.

use std::f32::consts::{FRAC_PI_2, PI};

use crate::catalogue::items::fx::light::{Lamp, lit};
use crate::catalogue::items::util::{
    bind, blade, carried, cut_round, drum, id_quat, limb, planted, plus, quat_x, quat_y, quat_z,
    slab, tipped, turned, turning, up_along, vane, windblown,
};
use crate::pds::{Fp4, Generator, GeneratorKind, SovereignMaterialSettings};

use super::coats::{BLUE, CREAM, Coat, Hue, OAK, RED, YELLOW};

/// `parts`, made round their own origin, as one ornament at `at` turned by
/// `turn`. What is equal is written once in a piece's record, however often
/// it stands there: a cage, a shutter, a frond, a gun's carriage. So what
/// comes twice is made at the same size and set down with this.
pub(in crate::catalogue::items) fn stamped(
    parts: Vec<Generator>,
    at: [f32; 3],
    turn: Fp4,
) -> Vec<Generator> {
    carried(bind(parts), at, turn, 1.0)
}

/// `bind` for a whole piece: what is stamped more than once lies side by
/// side, so that its rules are written in one book and not in each.
pub(in crate::catalogue::items) fn bound(mut parts: Vec<Generator>) -> Vec<Generator> {
    fn stamp(part: &Generator) -> &str {
        match &part.kind {
            GeneratorKind::Shape { grammar_source, .. } => grammar_source,
            _ => "",
        }
    }
    parts.sort_by(|a, b| stamp(a).cmp(stamp(b)));
    bind(parts)
}

/// A tight rope, or a thin rod.
pub(in crate::catalogue::items) fn rope(a: [f32; 3], b: [f32; 3], thick: f32) -> Generator {
    rod(a, b, thick, Coat::Rope)
}

/// A straight round timber or rod.
pub(in crate::catalogue::items) fn rod(
    [ax, ay, az]: [f32; 3],
    [bx, by, bz]: [f32; 3],
    thick: f32,
    coat: Coat,
) -> Generator {
    limb(&[[ax, ay, az, thick], [bx, by, bz, thick]], [7, 2], coat)
}

/// A band painted round an upright mast, `high` metres from its foot `at`.
pub(in crate::catalogue::items) fn band(at: [f32; 3], high: f32, r: f32, coat: Coat) -> Generator {
    drum(r, high, 16, plus(at, [0.0, high / 2.0, 0.0]), coat)
}

/// A rope that hangs `drop` below its ends' line at its middle.
pub(in crate::catalogue::items) fn sag(
    a: [f32; 3],
    b: [f32; 3],
    drop: f32,
    thick: f32,
) -> Generator {
    let run: Vec<[f32; 4]> = (0..=4)
        .map(|i| {
            let t = i as f32 / 4.0;
            let [x, y, z] = [0, 1, 2].map(|k| a[k] + (b[k] - a[k]) * t);
            [x, y - drop * 4.0 * t * (1.0 - t), z, thick]
        })
        .collect();
    limb(&run, [6, 2], Coat::Rope)
}

/// A mast or a yard, thick at its foot, between two iron-red bands.
pub(in crate::catalogue::items) fn spar(
    a: [f32; 3],
    b: [f32; 3],
    [thick, thin]: [f32; 2],
    coat: Coat,
) -> Generator {
    let [[ax, ay, az], [bx, by, bz]] = [a, b];
    limb(&[[ax, ay, az, thick], [bx, by, bz, thin]], [12, 2], coat)
}

/// Shrouds from a mast's `top` down to `feet`, rungs of rope across them.
pub(in crate::catalogue::items) fn shrouds(
    top: [f32; 3],
    feet: &[[f32; 3]],
    rungs: usize,
    thick: f32,
) -> Vec<Generator> {
    let mut parts: Vec<Generator> = feet.iter().map(|foot| rope(*foot, top, thick)).collect();
    for i in 1..=rungs {
        // None where the shrouds have all but met.
        let t = 0.84 * i as f32 / rungs as f32;
        let at = |foot: [f32; 3]| [0, 1, 2].map(|k| foot[k] + (top[k] - foot[k]) * t);
        for pair in feet.windows(2) {
            parts.push(rope(at(pair[0]), at(pair[1]), thick * 0.72));
        }
    }
    parts
}

/// An awning cut from a striped sail.
#[derive(Clone, Copy)]
pub(in crate::catalogue::items) struct Awning {
    /// The middle of its upper edge, and how wide it is.
    pub at: [f32; 3],
    pub wide: f32,
    /// How far it reaches out and how far it falls to that edge.
    pub out: f32,
    pub fall: f32,
    /// How deep its scalloped edge hangs.
    pub skirt: f32,
    pub cloths: usize,
}

impl Awning {
    /// The cloths in `coats` by turns, reaching out toward the front turned
    /// by `yaw`: each four flat lengths, falling flatter outward, and a
    /// tongue over the edge.
    pub fn of(&self, yaw: f32, coats: [Coat; 2]) -> Vec<Generator> {
        const THICK: f32 = 0.030;
        let wide = self.wide / self.cloths as f32;
        let (o, f) = (self.out, self.fall);
        let turn = quat_y(yaw);
        let cloth = |i: usize| -> Vec<Generator> {
            // Every other cloth hangs a hair lower, and its tongue a little
            // longer.
            let low = 0.012 * i as f32;
            let tongue = self.skirt * (1.0 + 0.18 * i as f32);
            let run = [
                [0.0, -low],
                [o * 0.30, -f * 0.40 - low],
                [o * 0.65, -f * 0.76 - low],
                [o, -f - low],
                [o + 0.02, -f - tongue - low],
            ];
            run.windows(2)
                .map(|pair| {
                    let [[a, b], [c, d]] = [pair[0], pair[1]];
                    let long = (c - a).hypot(d - b) + 0.7 * THICK;
                    let bend = (d - b).atan2(c - a);
                    tipped(
                        slab(
                            [wide * 1.01, THICK, long],
                            [0.0, (b + d) / 2.0, -(a + c) / 2.0],
                            coats[i],
                        ),
                        quat_x(bend),
                    )
                })
                .collect()
        };
        (0..self.cloths)
            .flat_map(|i| {
                let x = -self.wide / 2.0 + wide * (i as f32 + 0.5);
                stamped(
                    cloth(i % 2),
                    plus(self.at, turned(turn, [x, 0.0, 0.0])),
                    turn,
                )
            })
            .collect()
    }
}

/// What a flag shows.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::catalogue::items) enum Device {
    /// A cross, a diagonal cross, a square in the middle, a border, stripes
    /// down it, a disc.
    Cross,
    Saltire,
    Square,
    Quarters,
    Pales,
    Disc,
}

/// A signal flag's cloth, `size` along X from its hoist at the origin and
/// down, in two colours: plain bits for `bind`.
pub(in crate::catalogue::items) fn signal(
    hoist: [f32; 3],
    [long, high]: [f32; 2],
    device: Device,
    [field, mark]: [Coat; 2],
) -> Vec<Generator> {
    let at = |x: f32, y: f32| plus(hoist, [x * long, (y - 0.5) * high, 0.0]);
    let both = 0.030;
    let bar = |x: f32, y: f32, w: f32, h: f32, deep: f32| {
        slab([w * long, h * high, deep], at(x, y), mark)
    };
    let mut parts = vec![slab([long, high, 0.016], at(0.5, 0.0), field)];
    match device {
        Device::Cross => {
            parts.push(bar(0.5, 0.0, 0.22, 0.99, both));
            parts.push(bar(0.5, 0.0, 0.99, 0.26, both + 0.004));
        }
        Device::Saltire => {
            let far = (0.80 * long).hypot(0.80 * high);
            for (i, e) in [-1.0, 1.0].into_iter().enumerate() {
                let turn = quat_z(e * (0.80 * high).atan2(0.80 * long));
                let size = [far, 0.20 * high, both + 0.004 * i as f32];
                parts.push(tipped(slab(size, at(0.5, 0.0), mark), turn));
            }
        }
        Device::Square => parts.push(bar(0.5, 0.0, 0.46, 0.46, both)),
        Device::Quarters => {
            parts.push(bar(0.25, 0.25, 0.49, 0.49, both));
            parts.push(bar(0.745, -0.245, 0.49, 0.49, both));
        }
        Device::Pales => {
            for x in [0.17, 0.83] {
                parts.push(bar(x, 0.0, 0.32, 0.99, both));
            }
        }
        Device::Disc => {
            let r = 0.32 * high.min(long);
            let mut spot = drum(r, both, 14, at(0.5, 0.0), mark);
            spot.transform.rotation = quat_x(FRAC_PI_2);
            parts.push(spot);
        }
    }
    parts
}

/// The coats two neighbours of a string of flags wear.
pub(in crate::catalogue::items) const SIGNALS: [(Device, [Coat; 2]); 8] = [
    (Device::Cross, [RED, CREAM]),
    (Device::Quarters, [CREAM, BLUE]),
    (Device::Disc, [YELLOW, BLUE]),
    (Device::Saltire, [BLUE, CREAM]),
    (Device::Pales, [CREAM, RED]),
    (Device::Square, [CREAM, BLUE]),
    (Device::Quarters, [RED, YELLOW]),
    (Device::Saltire, [CREAM, RED]),
];

/// The turn that stands a level blade up on its edge, its far end along +X.
fn flying() -> Fp4 {
    quat_x(FRAC_PI_2)
}

/// A big flag of several cloths one over the other, flying from its hoist
/// along +X in waves, split at its end if `tails`. Its cloths hang on a
/// short staff that points it downwind.
pub(in crate::catalogue::items) fn great_flag(
    hoist: [f32; 3],
    [long, high]: [f32; 2],
    cloths: &[Coat],
    tails: bool,
    device: Vec<Generator>,
) -> Generator {
    const THICK: f32 = 0.028;
    let each = high / cloths.len() as f32;
    let mut parts: Vec<Generator> = cloths
        .iter()
        .enumerate()
        .map(|(i, coat)| {
            let y = -each * (i as f32 + 0.5);
            let middle = (i as f32 + 0.5) / cloths.len() as f32 - 0.5;
            let far = if tails {
                0.72 + 0.56 * middle.abs()
            } else {
                1.0
            };
            let run: Vec<[f32; 3]> = (0..9)
                .map(|k| {
                    let t = k as f32 / 8.0;
                    [t * long * far, wave(t * far, long), THICK]
                })
                .collect();
            planted(
                blade(0.0, &run, each * 0.54 / THICK, [8, 3], (*coat).into()),
                plus(hoist, [0.0, y, 0.0]),
                flying(),
            )
        })
        .collect();
    parts.extend(device);
    let staff = drum(
        0.045,
        high + 0.2,
        8,
        plus(hoist, [0.0, -high / 2.0, 0.0]),
        Coat::Brass,
    );
    turning(staff, [0.0, 1.0, 0.0], vane([1.0, 0.0, 0.0]), bind(parts))
}

/// How far a flag `long` metres long stands out of its plane at the share
/// `t` of its length, toward the back.
pub(in crate::catalogue::items) fn wave(t: f32, long: f32) -> f32 {
    0.075 * long * (0.25 + 0.75 * t) * (t * 2.6 * PI).sin()
}

/// A long pennant streaming from a masthead.
pub(in crate::catalogue::items) fn pennant(at: [f32; 3], long: f32, coat: Coat) -> Generator {
    const THICK: f32 = 0.018;
    let run: Vec<[f32; 3]> = (0..10)
        .map(|k| {
            let t = k as f32 / 9.0;
            [t * long, 0.7 * wave(t, long), THICK * (1.0 - 0.92 * t)]
        })
        .collect();
    let cloth = planted(blade(0.0, &run, 7.5, [6, 3], coat.into()), at, flying());
    let staff = drum(0.03, 0.34, 6, at, Coat::Brass);
    turning(staff, [0.0, 1.0, 0.0], vane([1.0, 0.0, 0.0]), vec![cloth])
}

/// Something turned of a few plain steps - radius and height from its foot
/// `at` up - for `bind`: a knob, a cap, a small dome.
pub(in crate::catalogue::items) fn turned_up(
    at: [f32; 3],
    line: &[(f32, f32)],
    coat: Coat,
) -> Vec<Generator> {
    line.windows(2)
        .filter(|pair| pair[1].1 - pair[0].1 > 0.004)
        .map(|pair| {
            let [(r0, y0), (r1, y1)] = [pair[0], pair[1]];
            limb(
                &[
                    [at[0], at[1] + y0, at[2], r0.max(0.012)],
                    [at[0], at[1] + y1, at[2], r1.max(0.012)],
                ],
                [12, 2],
                coat,
            )
        })
        .collect()
}

/// A ball, near enough: four turned steps.
pub(in crate::catalogue::items) fn knob(at: [f32; 3], r: f32, coat: Coat) -> Vec<Generator> {
    let line = [-1.0, -0.62, 0.0, 0.62, 1.0].map(|y: f32| (r * (1.0 - y * y).sqrt(), y * r));
    stamped(turned_up([0.0; 3], &line, coat), at, id_quat())
}

/// A flat round plate that faces the front, for `bind`.
pub(in crate::catalogue::items) fn plate(
    at: [f32; 3],
    r: f32,
    thick: f32,
    coat: impl Into<SovereignMaterialSettings>,
) -> Generator {
    tipped(drum(r, thick, 20, at, coat), quat_x(FRAC_PI_2))
}

/// A flat ring round something upright and closed, its middle at `at`.
pub(in crate::catalogue::items) fn ring(at: [f32; 3], r: f32, high: f32, coat: Coat) -> Generator {
    drum(r, high, 20, at, coat)
}

/// A ship's lantern `high` metres tall, its foot at `at`: a many-sided glass
/// that widens upward in a gilt cage, under a crown with a ball on it. The
/// light it throws is measured for `over`, its height over the ground; with
/// none it only glows.
pub(in crate::catalogue::items) fn ship_lantern(
    at: [f32; 3],
    high: f32,
    over: Option<f32>,
) -> Vec<Generator> {
    let h = high;
    let up = |y: f32| plus(at, [0.0, y * h, 0.0]);
    let glass = cut_round(
        &[
            (0.0, 0.0),
            (0.155 * h, 0.0),
            (0.27 * h, 0.44 * h),
            (0.0, 0.46 * h),
        ],
        8,
        up(0.17),
        Coat::Amber,
    );
    let glass = match over {
        Some(over) => lit(glass, Lamp::Flame { over }),
        None => glass,
    };
    let sized = |line: &[(f32, f32)]| -> Vec<(f32, f32)> {
        line.iter().map(|(r, y)| (r * h, y * h)).collect()
    };
    let mut cage = Vec::new();
    cage.extend(turned_up(
        [0.0; 3],
        &sized(&[(0.05, 0.0), (0.06, 0.08), (0.18, 0.13), (0.19, 0.18)]),
        Coat::Gold,
    ));
    cage.extend(turned_up(
        [0.0, 0.60 * h, 0.0],
        &sized(&[
            (0.31, 0.0),
            (0.315, 0.05),
            (0.20, 0.13),
            (0.10, 0.26),
            (0.045, 0.29),
            (0.080, 0.33),
            (0.030, 0.40),
        ]),
        Coat::Gold,
    ));
    // The bars of its cage stand on the glass's corners.
    for i in 0..8 {
        let (s, c) = (PI * i as f32 / 4.0).sin_cos();
        let [low, wide] = [0.165 * h, 0.280 * h];
        cage.push(rod(
            [low * c, 0.16 * h, low * s],
            [wide * c, 0.62 * h, wide * s],
            (0.016 * h).max(0.010),
            Coat::Gold,
        ));
    }
    let mut parts = vec![glass];
    parts.extend(stamped(cage, at, id_quat()));
    parts
}

/// The same lantern hung by its ring from `at`, swaying in the wind.
pub(in crate::catalogue::items) fn hanging_lantern(
    at: [f32; 3],
    high: f32,
    drop: f32,
    over: Option<f32>,
) -> Vec<Generator> {
    let foot = plus(at, [0.0, -drop - high, 0.0]);
    let mut parts = ship_lantern(foot, high, over);
    parts.push(rod(
        plus(at, [0.0, 0.02, 0.0]),
        plus(at, [0.0, -drop - 0.03, 0.0]),
        0.014,
        Coat::Iron,
    ));
    parts
}

/// A sign's or a banner's rail at `at`, and what hangs from it, swaying to
/// and from the front.
pub(in crate::catalogue::items) fn swinging(
    rail: Generator,
    hung: Vec<Generator>,
    sway: f32,
) -> Generator {
    turning(rail, [1.0, 0.0, 0.0], windblown(sway), hung)
}

/// A rope coiled flat, `turns` high, the dark in its middle on top.
pub(in crate::catalogue::items) fn coil(at: [f32; 3], out: f32, turns: usize) -> Vec<Generator> {
    let thick = out * 0.17;
    let mut parts = Vec::new();
    for i in 0..turns {
        let wide = out + thick - 0.03 * out * ((i * 2 + 1) % 3) as f32;
        let foot = 1.7 * thick * i as f32;
        let line = [
            (wide - 0.55 * thick, foot),
            (wide, foot + 0.55 * thick),
            (wide, foot + 1.15 * thick),
            (wide - 0.55 * thick, foot + 1.7 * thick),
        ];
        parts.extend(turned_up([0.0; 3], &line, Coat::Rope));
    }
    let top = 1.7 * thick * turns as f32;
    parts.push(drum(
        out - thick,
        0.016,
        16,
        [0.0, top, 0.0],
        Coat::Plain(Hue::Oak),
    ));
    stamped(parts, at, id_quat())
}

/// A block of a tackle: a cheeked wooden shell with its wheel's pin.
pub(in crate::catalogue::items) fn pulley(at: [f32; 3], size: f32) -> Vec<Generator> {
    let shell = [
        (0.10, -0.5),
        (0.24, -0.34),
        (0.29, 0.0),
        (0.24, 0.34),
        (0.10, 0.5),
    ];
    let mut parts = turned_up([0.0; 3], &shell.map(|(r, y)| (r * size, y * size)), OAK);
    parts.push(plate([0.0; 3], 0.13 * size, 0.62 * size, Coat::Brass));
    stamped(parts, at, id_quat())
}

/// A sail furled on its yard from `a` to `b`: a long roll of canvas tied
/// with gaskets.
pub(in crate::catalogue::items) fn furled(
    a: [f32; 3],
    b: [f32; 3],
    thick: f32,
    coat: impl Into<SovereignMaterialSettings>,
) -> Vec<Generator> {
    const TIES: usize = 5;
    let at = |t: f32| [0, 1, 2].map(|k| a[k] + (b[k] - a[k]) * t);
    let run: Vec<[f32; 4]> = (0..=10)
        .map(|i| {
            let t = 0.04 + 0.92 * i as f32 / 10.0;
            let [x, y, z] = at(t);
            // Fat between the ties, held in at each.
            let bulge = (t * TIES as f32 * PI).sin().abs();
            let ends = (1.0 - (2.0 * t - 1.0).powi(6)).max(0.12);
            [
                x,
                y - 0.3 * thick * bulge,
                z,
                thick * ends * (0.72 + 0.38 * bulge),
            ]
        })
        .collect();
    let mut parts = vec![limb(&run, [9, 2], coat)];
    let along = up_from(a, b);
    for i in 1..TIES {
        let tie = drum(
            thick * 0.92,
            thick * 0.30,
            12,
            at(i as f32 / TIES as f32),
            Coat::Rope,
        );
        parts.push(tipped(tie, along));
    }
    parts
}

/// The turn that sets a level ring round a run from `a` to `b`.
pub(in crate::catalogue::items) fn up_from(a: [f32; 3], b: [f32; 3]) -> Fp4 {
    up_along([0, 1, 2].map(|k| b[k] - a[k]))
}

/// A banner that hangs from a rail along X, tapering to a tongue.
pub(in crate::catalogue::items) fn banner(
    at: [f32; 3],
    [wide, long]: [f32; 2],
    coat: Coat,
) -> Generator {
    const THICK: f32 = 0.020;
    let run = [
        [0.0, 0.0, THICK],
        [0.03, -long * 0.33, THICK],
        [0.0, -long * 0.66, THICK],
        [0.05, -long * 0.9, THICK * 0.6],
        [0.06, -long, THICK * 0.15],
    ];
    planted(
        blade(-FRAC_PI_2, &run, wide * 0.5 / THICK, [8, 3], coat.into()),
        at,
        id_quat(),
    )
}

/// An iron arm out of a wall at `at` toward the front, stayed from below,
/// and the place at its end to hang something from.
pub(in crate::catalogue::items) fn bracket(at: [f32; 3], out: f32) -> (Vec<Generator>, [f32; 3]) {
    let end = plus(at, [0.0, 0.0, -out]);
    let parts = vec![
        slab(
            [0.055, 0.06, out + 0.08],
            plus(at, [0.0, 0.0, 0.04 - out / 2.0]),
            Coat::Iron,
        ),
        limb(
            &[
                [at[0], at[1] - out * 0.55, at[2] + 0.02, 0.022],
                [at[0], at[1] - out * 0.42, at[2] - out * 0.42, 0.022],
                [at[0], at[1] - 0.02, at[2] - out * 0.72, 0.020],
            ],
            [6, 3],
            Coat::Iron,
        ),
    ];
    (parts, plus(end, [0.0, -0.02, 0.06]))
}
