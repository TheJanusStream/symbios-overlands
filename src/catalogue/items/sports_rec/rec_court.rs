//! The rec court (#972), the poor world's landmark and its liveliest thing.
//! The ground is old asphalt, and the whole street has painted it: a sun as
//! wide as a room, the four ribbons of the Wave flung right across from
//! corner to corner, a runner and a jumper as long as houses, and over all of
//! it the lines of the game in chalk. The wall behind is painted as well.
//! One hoop is real, the other a crate on a pole; flags cut from old shirts
//! hang between them, and a patched sheet shades the bench.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use crate::catalogue::items::util::{
    attach, bind, boss, drum, firm, footing, hoop, id_quat, jitter, limb, nest, quat_y, slab,
    strut, tipped, upright, worn,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::bands::sheet;
use super::cloth::{Canopy, rope};
use super::coats::{Coat, OLD_BANDS};
use super::figures::{Figure, curve, outlined};
use super::kit::{ball, bunting, laid, rooted, set, tub};

pub struct RecCourt;

impl CatalogueEntry for RecCourt {
    fn slug(&self) -> &'static str {
        "rec_court"
    }
    fn name(&self) -> &'static str {
        "Rec Court"
    }
    fn description(&self) -> &'static str {
        "Street court with a painted floor: a sun, giant players and four ribbons of colour under the hoop."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Landmark
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::SportsRec]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::SPORTS_POOR
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 8.0,
            min_spawn_dist: 34.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

const FLOOR: f32 = 0.50;
/// Half the court's length and depth.
const LONG: f32 = 7.0;
const DEEP: f32 = 4.5;
/// The wall's front face.
const WALL: f32 = 4.12;

/// A shape painted on the ground, its outline in metres from the middle of
/// the court as one stands before it, `layer` coats of paint deep.
fn paint(outline: &[[f32; 2]], layer: usize, coat: Coat) -> Generator {
    let [lo, hi] = [f32::min, f32::max].map(|pick: fn(f32, f32) -> f32| {
        [0, 1].map(|axis| outline.iter().map(|p| p[axis]).reduce(pick).unwrap_or(0.0))
    });
    let size = [hi[0] - lo[0], hi[1] - lo[1]];
    let unit: Vec<[f32; 2]> = outline
        .iter()
        .map(|p| [(p[0] - lo[0]) / size[0], (p[1] - lo[1]) / size[1]])
        .collect();
    // One's right hand lies toward -X, and what is far lies toward +Z.
    let at = [
        -(lo[0] + hi[0]) / 2.0,
        FLOOR + 0.006 * (layer + 1) as f32,
        lo[1],
    ];
    set(sheet(size, &unit, coat), at, laid())
}

/// A round shape, `teeth` of them cut out of its rim if it is a sun.
fn round_of([x, y]: [f32; 2], r: f32, inner: f32, points: usize) -> Vec<[f32; 2]> {
    (0..points)
        .map(|i| {
            let a = TAU * i as f32 / points as f32;
            let r = if i % 2 == 0 { r } else { inner };
            [x + r * a.cos(), y + r * a.sin()]
        })
        .collect()
}

/// A line of the game, `wide` across, through `run`.
fn line(run: &[[f32; 2]], wide: f32, layer: usize) -> Generator {
    let mut out: Vec<[f32; 2]> = Vec::new();
    let last = run.len() - 1;
    for (side, order) in [(1.0, false), (-1.0, true)] {
        let walk: Vec<usize> = if order {
            (0..=last).rev().collect()
        } else {
            (0..=last).collect()
        };
        for i in walk {
            let [a, b] = [run[i.saturating_sub(1)], run[(i + 1).min(last)]];
            let turn = (b[1] - a[1]).atan2(b[0] - a[0]) + FRAC_PI_2;
            out.push([
                run[i][0] + side * wide / 2.0 * turn.cos(),
                run[i][1] + side * wide / 2.0 * turn.sin(),
            ]);
        }
    }
    paint(&out, layer, Coat::Chalk)
}

/// The whole floor.
fn floor() -> Vec<Generator> {
    let mut parts = vec![
        // Four fields of colour under everything, shaped like dunes: the
        // giants run and leap on two of them.
        paint(
            &[
                [-6.8, -4.3],
                [1.8, -4.3],
                [0.9, -3.0],
                [-0.6, -2.0],
                [-2.4, -1.5],
                [-4.2, -1.3],
                [-5.6, -0.6],
                [-6.8, 0.6],
            ],
            0,
            Coat::OldLeaf,
        ),
        paint(
            &[
                [6.8, 3.9],
                [-2.2, 3.9],
                [-1.2, 2.7],
                [0.4, 2.0],
                [2.2, 1.6],
                [4.1, 1.2],
                [5.7, 0.3],
                [6.8, -1.0],
            ],
            0,
            Coat::OldSky,
        ),
        paint(
            &[
                [2.05, -4.3],
                [6.8, -4.3],
                [6.8, -1.25],
                [5.5, 0.05],
                [4.0, 0.90],
                [2.0, 1.30],
                [0.6, 0.4],
                [0.3, -2.0],
                [1.15, -3.0],
            ],
            0,
            Coat::OldYellow,
        ),
        paint(
            &[
                [-2.45, 3.9],
                [-6.8, 3.9],
                [-6.8, 0.85],
                [-5.5, -0.35],
                [-4.0, -1.05],
                [-2.2, -1.25],
                [-0.6, -0.4],
                [-0.2, 1.75],
                [-1.45, 2.65],
            ],
            0,
            Coat::Deep,
        ),
        // The sun behind the middle.
        paint(&round_of([0.0, 0.0], 2.95, 2.35, 32), 1, Coat::OldOrange),
        paint(&round_of([0.0, 0.0], 2.12, 2.12, 30), 2, Coat::OldYellow),
    ];
    // The Wave, flung from the near left corner to the far right one.
    for (i, coat) in OLD_BANDS.into_iter().enumerate() {
        let off = 0.48 * (1.5 - i as f32);
        let run: Vec<[f32; 2]> = curve(
            &[
                [-6.6, -2.6],
                [-4.3, -2.9],
                [-1.9, -1.2],
                [0.0, 0.0],
                [1.9, 1.2],
                [4.3, 2.9],
                [6.6, 2.6],
            ],
            15,
        );
        let last = run.len() - 1;
        let moved: Vec<[f32; 2]> = (0..=last)
            .map(|k| {
                let [a, b] = [run[k.saturating_sub(1)], run[(k + 1).min(last)]];
                let turn = (b[1] - a[1]).atan2(b[0] - a[0]) + FRAC_PI_2;
                [run[k][0] + off * turn.cos(), run[k][1] + off * turn.sin()]
            })
            .collect();
        parts.push(paint(&outlined(&moved, 0.235), 3, coat));
    }
    // The two giants.
    let lay = |figure: Figure, x: f32, y: f32, high: f32, coats: [Coat; 2]| {
        let at = [-x, FLOOR + 0.006 * 5.0, y];
        figure.drawn(at, laid(), high, coats)
    };
    parts.push(lay(
        Figure::Jumper,
        -3.9,
        0.1,
        3.6,
        [Coat::OldWhite, Coat::OldOrange],
    ));
    parts.push(lay(
        Figure::Runner,
        3.9,
        -3.9,
        3.5,
        [Coat::Deep, Coat::OldOrange],
    ));
    // The game's own lines, over everything.
    let bow = |x: f32, r: f32, from: f32, to: f32| -> Vec<[f32; 2]> {
        (0..=12)
            .map(|i| {
                let a = from + (to - from) * i as f32 / 12.0;
                [x + r * a.cos(), r * a.sin()]
            })
            .collect()
    };
    const TOP: usize = 11;
    for s in [-1.0_f32, 1.0] {
        parts.push(line(
            &[[-6.72, s * 4.05 - 0.12], [6.72, s * 4.05 - 0.12]],
            0.08,
            TOP,
        ));
        parts.push(line(&[[s * 6.72, -4.2], [s * 6.72, 3.95]], 0.08, TOP + 1));
        for y in [-1.15, 1.15] {
            parts.push(line(&[[s * 6.7, y], [s * 3.6, y]], 0.08, TOP));
        }
        parts.push(line(&[[s * 3.6, -1.17], [s * 3.6, 1.17]], 0.08, TOP + 1));
        let turn = if s > 0.0 { FRAC_PI_2 } else { -FRAC_PI_2 };
        parts.push(line(&bow(s * 3.6, 1.15, turn, turn + PI), 0.08, TOP));
    }
    parts.push(line(&[[0.0, -4.2], [0.0, 3.95]], 0.08, TOP + 1));
    let ring: Vec<[f32; 2]> = bow(0.0, 1.25, 0.0, PI);
    parts.push(line(&ring, 0.08, TOP));
    let ring: Vec<[f32; 2]> = bow(0.0, 1.25, PI, TAU);
    parts.push(line(&ring, 0.08, TOP));
    parts
}

/// The real hoop: a bowed pole, a painted board, a ring and its chain net.
fn real_hoop() -> Vec<Generator> {
    let x = -6.55;
    let mut parts = vec![
        firm(drum(0.11, 2.2, 12, [x, FLOOR + 1.0, 0.0], Coat::OldSky)),
        limb(
            &[
                [x, FLOOR - 0.1, 0.0, 0.085],
                [x, FLOOR + 2.1, 0.0, 0.080],
                [x + 0.14, FLOOR + 2.85, 0.0, 0.072],
                [x + 0.62, FLOOR + 3.12, 0.0, 0.062],
                [x + 0.98, FLOOR + 3.12, 0.0, 0.058],
            ],
            [12, 4],
            Coat::OldSky,
        ),
        firm(slab(
            [0.05, 1.02, 1.62],
            [x + 1.02, FLOOR + 3.20, 0.0],
            Coat::OldWhite,
        )),
        limb(
            &[
                [x + 0.05, FLOOR + 2.2, 0.0, 0.028],
                [x + 0.98, FLOOR + 2.85, 0.0, 0.024],
            ],
            [8, 2],
            Coat::OldSky,
        ),
        // A sunburst painted behind the ring, and its square.
        set(
            sheet(
                [0.98, 0.98],
                &round_of([0.5, 0.5], 0.5, 0.33, 24),
                Coat::OldYellow,
            ),
            [x + 1.052, FLOOR + 2.72, 0.0],
            quat_y(-FRAC_PI_2),
        ),
        hoop(
            [0.235, 0.022],
            [8, 24],
            [x + 1.36, FLOOR + 2.90, 0.0],
            Coat::OldOrange,
        ),
        slab(
            [0.12, 0.05, 0.20],
            [x + 1.09, FLOOR + 2.90, 0.0],
            Coat::OldOrange,
        ),
    ];
    for (y, z, high, wide) in [
        (3.70, 0.0, 0.05, 1.70),
        (2.70, 0.0, 0.05, 1.70),
        (3.20, 0.83, 1.04, 0.05),
        (3.20, -0.83, 1.04, 0.05),
    ] {
        parts.push(slab(
            [if wide > high { 0.075 } else { 0.071 }, high, wide],
            [x + 1.02, FLOOR + y, z],
            Coat::OldOrange,
        ));
    }
    // The net: cords that cross on their way down.
    const CORDS: usize = 9;
    for i in 0..CORDS {
        for lean in [-1.0, 1.0] {
            let at = |t: f32, r: f32| {
                let a = TAU * (i as f32 + lean * 1.1 * t) / CORDS as f32;
                [x + 1.36 + r * a.sin(), FLOOR + 2.89 - 0.44 * t, r * a.cos()]
            };
            parts.push(strut(
                at(0.0, 0.23),
                at(1.0, 0.125),
                0.008,
                4,
                Coat::Chalk.into(),
            ));
        }
    }
    parts
}

/// The other one: a crate without its floor, nailed to a pole.
fn crate_hoop() -> Vec<Generator> {
    let x = 6.55;
    let mut parts = vec![
        firm(drum(0.075, 3.5, 10, [x, FLOOR + 1.65, 0.0], Coat::Ash)),
        slab([0.05, 0.86, 1.22], [x - 0.10, FLOOR + 3.02, 0.0], Coat::Ash),
        set(
            sheet(
                [0.60, 0.60],
                &round_of([0.5, 0.5], 0.5, 0.5, 20),
                Coat::OldSky,
            ),
            [x - 0.129, FLOOR + 2.76, 0.0],
            quat_y(FRAC_PI_2),
        ),
    ];
    for y in [2.50, 2.66, 2.82] {
        for s in [-1.0, 1.0] {
            parts.push(slab(
                [0.40, 0.10, 0.02],
                [x - 0.33, FLOOR + y, s * 0.20],
                Coat::OldOrange,
            ));
            parts.push(slab(
                [0.02, 0.10, 0.412],
                [x - 0.33 + s * 0.195, FLOOR + y + 0.004, 0.0],
                Coat::OldOrange,
            ));
        }
    }
    for [a, b] in [[-1.0, -1.0], [1.0, -1.0], [-1.0, 1.0], [1.0, 1.0]] {
        parts.push(slab(
            [0.035, 0.46, 0.035],
            [x - 0.33 + a * 0.178, FLOOR + 2.66, b * 0.182],
            Coat::OldOrange,
        ));
    }
    parts
}

fn build_tree() -> Generator {
    let sole = firm(worn(
        [2.0 * LONG, 0.52, 2.0 * DEEP],
        0.10,
        [0.0, FLOOR - 0.26, 0.0],
        Coat::Asphalt,
    ));
    // The paint is one with the ground it lies on.
    let mut parts: Vec<Generator> = bind(floor()).into_iter().map(rooted).collect();
    parts.extend(real_hoop());
    parts.extend(crate_hoop());

    // The wall behind, its top as broken as walls get, painted end to end.
    let mut x = LONG - 0.15;
    for (i, (wide, high)) in [
        (2.6, 2.05),
        (3.1, 2.32),
        (2.9, 2.20),
        (2.7, 2.38),
        (2.4, 1.92),
    ]
    .into_iter()
    .enumerate()
    {
        let deep = 0.26 + 0.004 * (i % 2) as f32;
        parts.push(firm(slab(
            [wide, high + 0.3, deep],
            [x - wide / 2.0, FLOOR + high / 2.0 - 0.15, WALL + 0.13],
            Coat::OldWhite,
        )));
        parts.push(slab(
            [wide + 0.02, 0.07, deep + 0.08],
            [x - wide / 2.0, FLOOR + high + 0.02, WALL + 0.13],
            Coat::Asphalt,
        ));
        x -= wide;
    }
    for front in [true, false] {
        let (yaw, z) = if front {
            (0.0, WALL + 0.004)
        } else {
            (PI, WALL + 0.276)
        };
        parts.extend(
            super::bands::Wave {
                at: [0.0, FLOOR + 0.86, z],
                long: 13.3,
                band: 0.20,
                rise: if front { 0.30 } else { -0.30 },
                yaw,
            }
            .boards(0.03, OLD_BANDS),
        );
    }
    for (x, y, figure, coats) in [
        (5.2, 0.05, Figure::Dancer, [Coat::Night, Coat::OldOrange]),
        (2.55, 0.02, Figure::Kicker, [Coat::Night, Coat::OldOrange]),
        (-2.6, 1.08, Figure::Swimmer, [Coat::Night, Coat::OldSky]),
        (-5.1, 1.02, Figure::Runner, [Coat::Night, Coat::OldYellow]),
    ] {
        let y = if x > 0.0 { FLOOR + 1.36 + y } else { FLOOR + y };
        let high = if x > 0.0 { 0.80 } else { 0.92 };
        parts.push(figure.drawn([x, y, WALL - 0.012], id_quat(), high, coats));
    }

    // Shirts for flags, from the wall's ends to the hoops and across.
    let tops = [
        [-6.6, FLOOR + 3.55, 0.0],
        [6.55, FLOOR + 3.38, 0.0],
        [-6.75, FLOOR + 3.05, WALL + 0.1],
        [6.75, FLOOR + 3.05, WALL + 0.1],
    ];
    for at in &tops[2..] {
        parts.push(strut(
            [at[0], 0.0, at[2] + 0.2],
            [at[0], at[1] + 0.1, at[2] + 0.2],
            0.045,
            8,
            Coat::Ash.into(),
        ));
    }
    let hooked = |at: [f32; 3]| [at[0], at[1], at[2] + if at[2] > 1.0 { 0.2 } else { 0.0 }];
    for (a, b, sag, flags) in [
        (tops[2], tops[3], 0.75, 22),
        (tops[0], tops[2], 0.42, 7),
        (tops[1], tops[3], 0.42, 7),
    ] {
        parts.extend(bunting(
            hooked(a),
            hooked(b),
            sag,
            flags,
            0.34,
            &[
                Coat::OldSky,
                Coat::OldYellow,
                Coat::OldLeaf,
                Coat::OldWhite,
                Coat::OldOrange,
            ],
        ));
    }

    // The bench in its corner, under a sheet sewn from five.
    let corner = [2.9, 6.5];
    let shade = Canopy {
        strips: 5,
        gap: 0.0,
        sag: 0.22,
        thick: 0.025,
    };
    let back = |u: f32| {
        [
            corner[0] + (corner[1] - corner[0]) * u,
            FLOOR + 2.36 + 0.10 * (1.0 - u),
            WALL - 0.02,
        ]
    };
    let front = |u: f32| {
        [
            corner[0] + 0.05 + (corner[1] - corner[0] - 0.1) * u,
            FLOOR + 2.02 - 0.28 * 4.0 * u * (1.0 - u) + 0.15 * u,
            2.05,
        ]
    };
    parts.extend(shade.cloth(back, front, |i| {
        [
            Coat::OldYellow,
            Coat::OldWhite,
            Coat::OldOrange,
            Coat::OldSky,
            Coat::OldLeaf,
        ][i]
    }));
    for u in [0.0, 1.0] {
        let [x, y, z] = front(u);
        parts.push(limb(
            &[[x, FLOOR - 0.05, z - 0.1, 0.045], [x, y + 0.12, z, 0.036]],
            [8, 2],
            Coat::Ash,
        ));
        parts.push(rope(
            [x, y, z],
            [x, FLOOR, z - 0.85],
            0.02,
            0.012,
            Coat::Chalk,
        ));
        let [x, y, z] = back(u);
        parts.push(strut(
            [x, 0.0, z - 0.03],
            [x, y + 0.06, z - 0.03],
            0.034,
            8,
            Coat::Ash.into(),
        ));
    }
    for (i, x) in [3.55, 5.85].into_iter().enumerate() {
        for k in 0..2 {
            parts.push(hoop(
                [0.23, 0.088],
                [10, 22],
                [x + 0.02 * k as f32, FLOOR + 0.08 + 0.17 * k as f32, 3.35],
                OLD_BANDS[(i * 2 + k) % 4],
            ));
        }
    }
    parts.push(firm(slab(
        [3.1, 0.06, 0.42],
        [4.7, FLOOR + 0.365, 3.35],
        Coat::Ash,
    )));
    parts.push(firm(slab(
        [0.62, 0.40, 0.24],
        [3.72, FLOOR + 0.59, 3.42],
        Coat::Night,
    )));
    for x in [3.57, 3.87] {
        parts.push(tipped(
            hoop(
                [0.088, 0.018],
                [6, 18],
                [x, FLOOR + 0.60, 3.298],
                Coat::Silver,
            ),
            upright(),
        ));
        parts.push(boss(
            [0.055, 0.055, 0.02],
            [6, 12],
            [x, FLOOR + 0.60, 3.298],
            Coat::Silver,
        ));
    }

    // Balls, a tub, weeds along the edge of the paint.
    parts.extend(ball(
        [-1.55, FLOOR + 0.14, -1.7],
        0.14,
        &[
            Coat::OldOrange,
            Coat::OldOrange,
            Coat::Night,
            Coat::OldOrange,
        ],
    ));
    parts.extend(ball(
        [5.9, FLOOR + 0.13, 1.5],
        0.13,
        &[
            Coat::OldWhite,
            Coat::OldSky,
            Coat::OldWhite,
            Coat::OldOrange,
        ],
    ));
    parts.extend(tub([-6.45, FLOOR - 0.02, 3.35], 0.36, 12));
    parts.extend(tub([6.55, FLOOR - 0.02, -3.95], 0.30, 14));
    for i in 0..9 {
        let t = i as f32 / 8.0;
        let x = -6.2 + 12.2 * t + 0.5 * jitter(i, 3);
        parts.push(weed(
            [x, FLOOR - 0.02, WALL - 0.05 - 0.06 * jitter(i, 5).abs()],
            0.26 + 0.1 * jitter(i, 8),
            i,
        ));
    }
    // One step up from the lawn.
    parts.push(firm(worn(
        [3.0, 0.5, 0.62],
        0.06,
        [0.0, 0.0, -4.72],
        Coat::Asphalt,
    )));
    let mut root = nest(sole, bind(parts));
    attach(&mut root, footing(13.7, 8.7, [0.0, 0.0], 8.0));
    root
}

/// A weed that found a crack.
fn weed(at: [f32; 3], high: f32, salt: usize) -> Generator {
    let leaf = sheet(
        [1.5 * high, high],
        &[
            [0.44, 0.0],
            [0.30, 0.34],
            [0.0, 0.72],
            [0.34, 0.52],
            [0.36, 1.0],
            [0.48, 0.55],
            [0.70, 0.92],
            [0.62, 0.48],
            [1.0, 0.60],
            [0.66, 0.30],
            [0.56, 0.0],
        ],
        if salt.is_multiple_of(2) {
            Coat::Fresh
        } else {
            Coat::Shade
        },
    );
    set(leaf, at, quat_y(0.7 * jitter(salt, 2)))
}
