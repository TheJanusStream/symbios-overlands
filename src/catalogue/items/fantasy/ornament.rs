//! What the storybook quarter hangs, gilds and lights (#972): stars, moons
//! and curling tendrils in gold, crystals, runes, candles, lanterns and
//! books.
//!
//! Every group here is drawn round the origin or at the point it is given,
//! facing the front (-Z), and is not solid; `carried` turns it elsewhere.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use crate::catalogue::items::fx::light::{Lamp, lit};
use crate::catalogue::items::util::{
    battered, boss, carried, cone, cushion, cut_round, disc, hoop, id_quat, limb, plus, prim,
    prim_scaled, quat_z, slab, thrown, tipped, turning, upright, worn,
};
use crate::pds::{Fp, Fp4, Generator, Slide, SlideTerm, SovereignMaterialSettings, SpinTerm};

use super::coats::Coat;

/// A five-pointed star like one folded from paper, a ridge down each point.
pub(super) fn star(at: [f32; 3], r: f32, coat: Coat) -> Vec<Generator> {
    (0..5)
        .map(|i| {
            let turn = TAU * i as f32 / 5.0;
            let out = [-turn.sin(), turn.cos()].map(|side| side * r * 0.47);
            prim_scaled(
                cone(r * 0.37, r * 1.06, 4, coat.into()),
                plus(at, [out[0], out[1], 0.0]),
                quat_z(turn),
                // Each a little thinner than the last: they cross at the
                // star's middle, and share no face there.
                [1.0, 1.0, 0.42 - 0.02 * i as f32],
            )
        })
        .collect()
}

/// A four-pointed glint, one part: for the many small stars of a dome or a
/// hem.
pub(super) fn glint(at: [f32; 3], r: f32, coat: Coat) -> Generator {
    cushion([r * 0.7, r, r * 0.22], [2.4, 1.0], [6, 8], at, coat)
}

/// A crescent moon of `r`, fattest at its back and open toward `open` in
/// the plane that faces the front (0 is +X, a quarter turn is up).
pub(super) fn crescent(
    at: [f32; 3],
    r: f32,
    thick: f32,
    open: f32,
    coat: impl Into<SovereignMaterialSettings>,
) -> Generator {
    const STATIONS: usize = 11;
    let stations: Vec<[f32; 4]> = (0..STATIONS)
        .map(|i| {
            let t = i as f32 / (STATIONS - 1) as f32;
            let turn = open + 0.75 + (TAU - 1.5) * t;
            let [x, y, z] = plus(at, [r * turn.cos(), r * turn.sin(), 0.0]);
            [x, y, z, thick * (0.06 + 0.94 * (PI * t).sin())]
        })
        .collect();
    limb(&stations, [8, 2], coat)
}

/// A tendril that climbs from `foot` toward the side `e` and rolls up:
/// `size` is its height.
pub(super) fn tendril(foot: [f32; 3], e: f32, size: f32, coat: Coat) -> Generator {
    const CURL: [[f32; 3]; 12] = [
        [0.00, 0.00, 0.070],
        [0.08, 0.32, 0.064],
        [0.28, 0.66, 0.058],
        [0.58, 0.88, 0.052],
        [0.88, 0.82, 0.047],
        [1.02, 0.55, 0.043],
        [0.90, 0.30, 0.039],
        [0.66, 0.24, 0.036],
        [0.51, 0.40, 0.033],
        [0.57, 0.59, 0.031],
        [0.73, 0.60, 0.034],
        [0.76, 0.48, 0.050],
    ];
    let stations = CURL.map(|[out, up, thick]| {
        let [x, y, z] = plus(foot, [e * out * size, up * size, 0.0]);
        [x, y, z, (thick * size).max(0.01)]
    });
    limb(&stations, [7, 2], coat)
}

/// A crystal standing on `foot`, `r` half as wide and `h` high, leaned by
/// `lean`: eight flat sides, and a point.
pub(super) fn crystal(
    foot: [f32; 3],
    r: f32,
    h: f32,
    lean: Fp4,
    coat: impl Into<SovereignMaterialSettings>,
) -> Vec<Generator> {
    const NARROWS: f32 = 0.12;
    let coat = coat.into();
    let w = 2.0 * r;
    let point = (h * 0.38).min(w * 1.5);
    let shaft = h - point;
    let top = w * (1.0 - NARROWS);
    carried(
        vec![
            battered(
                [w, shaft, w],
                [0.0; 3],
                [NARROWS; 2],
                w * 0.27,
                coat.clone(),
            ),
            battered(
                [top, point, top],
                [0.0, shaft, 0.0],
                [0.96; 2],
                top * 0.27,
                super::coats::paler(coat),
            ),
        ],
        foot,
        lean,
        1.0,
    )
}

/// The quarter's runes, by number: a spiral, a tree, a moon with its star,
/// a serpent, an eye. `h` is a rune's height, its middle at `at`.
pub(super) fn rune(
    kind: usize,
    at: [f32; 3],
    h: f32,
    coat: impl Into<SovereignMaterialSettings>,
) -> Vec<Generator> {
    let coat: SovereignMaterialSettings = coat.into();
    let thick = (h * 0.055).max(0.012);
    let on = |x: f32, y: f32| {
        let [x, y, z] = plus(at, [x * h, y * h, 0.0]);
        [x, y, z, thick]
    };
    match kind % 5 {
        0 => {
            let coil: Vec<[f32; 4]> = (0..14)
                .map(|i| {
                    let t = i as f32 / 13.0;
                    let turn = 2.2 * TAU * t;
                    let r = 0.05 + 0.42 * t;
                    on(r * turn.cos(), r * turn.sin())
                })
                .collect();
            vec![limb(&coil, [5, 3], coat)]
        }
        1 => vec![
            limb(
                &[on(0.0, -0.5), on(0.0, 0.0), on(0.0, 0.5)],
                [5, 2],
                coat.clone(),
            ),
            limb(
                &[
                    on(-0.30, 0.45),
                    on(-0.24, 0.12),
                    on(0.0, -0.08),
                    on(0.24, 0.12),
                    on(0.30, 0.45),
                ],
                [5, 3],
                coat,
            ),
        ],
        2 => vec![
            crescent(at, h * 0.40, thick * 1.7, 0.5, coat.clone()),
            boss(
                [thick * 1.8, thick * 1.8, thick],
                [6, 8],
                plus(at, [h * 0.14, h * 0.08, 0.0]),
                coat,
            ),
        ],
        3 => vec![limb(
            &[
                on(0.20, 0.50),
                on(-0.10, 0.42),
                on(-0.20, 0.20),
                on(0.02, 0.02),
                on(0.20, -0.18),
                on(0.08, -0.40),
                on(-0.22, -0.50),
            ],
            [5, 3],
            coat,
        )],
        _ => vec![
            tipped(
                hoop([h * 0.34, thick], [5, 18], at, coat.clone()),
                upright(),
            ),
            boss([thick * 2.0, thick * 2.0, thick], [6, 8], at, coat),
        ],
    }
}

/// A candle with its flame, its wax run down one side.
pub(super) fn candle(foot: [f32; 3], h: f32, light: Option<Lamp>) -> Vec<Generator> {
    let r = 0.045 + 0.05 * h;
    let wax = [
        (0.0, 0.0),
        (r * 1.7, 0.0),
        (r * 1.45, h * 0.10),
        (r, h * 0.28),
        (r * 1.08, h * 0.62),
        (r * 0.96, h * 0.97),
        (r * 0.55, h),
        (0.0, h * 0.95),
    ];
    let flame = boss(
        [r * 0.55, r * 1.35, r * 0.55],
        [7, 8],
        plus(foot, [0.0, h + r * 1.1, 0.0]),
        Coat::Candle,
    );
    vec![
        thrown(&wax, 9, foot, Coat::Wax),
        match light {
            Some(lamp) => lit(flame, lamp),
            None => flame,
        },
    ]
}

/// A lantern hung from `hook`: a small witch's hat over a drop of glass,
/// `size` high from ring to foot.
pub(super) fn lantern(hook: [f32; 3], size: f32, light: Option<Lamp>) -> Vec<Generator> {
    let s = size;
    let hat = [
        (0.0, -0.40),
        (0.27, -0.42),
        (0.21, -0.33),
        (0.12, -0.22),
        (0.05, -0.08),
        (0.0, 0.0),
    ]
    .map(|(r, y)| (r * s, y * s));
    let glass = [
        (0.0, -1.0),
        (0.13, -0.84),
        (0.205, -0.62),
        (0.16, -0.40),
        (0.0, -0.38),
    ]
    .map(|(r, y)| (r * s, y * s));
    let glass = thrown(&glass, 10, hook, Coat::Candle);
    vec![
        cut_round(&hat, 10, hook, Coat::VioletPaint),
        match light {
            Some(lamp) => lit(glass, lamp),
            None => glass,
        },
        hoop(
            [0.215 * s, (0.022 * s).max(0.01)],
            [5, 14],
            plus(hook, [0.0, -0.61 * s, 0.0]),
            Coat::Gold,
        ),
    ]
}

/// A gilded bracket out of a wall at `at`, `reach` toward the front, that
/// ends in a hook; returns where a lantern hangs from it.
pub(super) fn bracket(at: [f32; 3], reach: f32) -> (Generator, [f32; 3]) {
    let on = |out: f32, up: f32, thick: f32| {
        let [x, y, z] = plus(at, [0.0, up * reach, -out * reach]);
        [x, y, z, (thick * reach).max(0.012)]
    };
    let arm = limb(
        &[
            on(-0.15, -0.35, 0.05),
            on(0.10, -0.25, 0.05),
            on(0.40, 0.18, 0.045),
            on(0.80, 0.30, 0.04),
            on(1.02, 0.10, 0.035),
            on(1.00, -0.06, 0.03),
        ],
        [7, 3],
        Coat::Gold,
    );
    (arm, plus(at, [0.0, -0.02 * reach, -reach]))
}

/// A closed book lying at `foot`, `size` its width, height and depth.
pub(super) fn book(foot: [f32; 3], size: [f32; 3], turn: Fp4, coat: Coat) -> Vec<Generator> {
    let [w, h, d] = size;
    let board = (h * 0.16).max(0.0101);
    carried(
        vec![
            slab([w, board, d], [0.0, board / 2.0, 0.0], coat),
            slab([w, board, d], [0.0, h - board / 2.0, 0.0], coat),
            slab(
                [w * 0.92, h - board, d * 0.90],
                [-w * 0.02, h / 2.0, 0.0],
                Coat::Paper,
            ),
            cushion(
                [h * 0.30, h * 0.49, d * 0.495],
                [1.0, 0.2],
                [6, 12],
                [w * 0.47, h / 2.0, 0.0],
                coat,
            ),
        ],
        foot,
        turn,
        1.0,
    )
}

/// A book in flight, its spine at `at` and its covers for wings: they beat,
/// and it rises and falls. `phase` keeps two of a flock out of step.
pub(super) fn flying_book(at: [f32; 3], size: f32, phase: f32, coat: Coat) -> Generator {
    let s = size;
    let mut wings = Vec::new();
    for e in [-1.0_f32, 1.0] {
        let hinge = boss(
            [0.022 * s; 3],
            [4, 6],
            plus(at, [e * 0.03 * s, 0.0, 0.0]),
            Coat::Gold,
        );
        let lift = |out: f32, up: f32| plus(at, [e * out * s, up * s, 0.0]);
        let tilt = quat_z(e * 0.42);
        let wing = vec![
            tipped(
                slab([0.50 * s, 0.028 * s, 0.70 * s], lift(0.255, 0.105), coat),
                tilt,
            ),
            tipped(
                worn(
                    [0.46 * s, 0.075 * s, 0.64 * s],
                    0.02 * s,
                    lift(0.225, 0.145),
                    Coat::Paper,
                ),
                tilt,
            ),
        ];
        let beat = SpinTerm::Swing {
            amplitude: Fp(e * 16.0),
            period: Fp(1.8),
            phase: Fp(phase),
        };
        wings.push(turning(hinge, [0.0, 0.0, 1.0], beat, wing));
    }
    let spine = cushion(
        [0.035 * s, 0.025 * s, 0.355 * s],
        [1.0, 0.3],
        [6, 10],
        at,
        coat,
    );
    let mut book = crate::catalogue::items::util::nest(spine, wings);
    book.slide = Some(Slide::along(
        [0.0, 1.0, 0.0],
        SlideTerm::Swing {
            amplitude: Fp(0.14 * s),
            period: Fp(5.2),
            phase: Fp(phase),
        },
    ));
    book
}

/// A round window of moon glass, `r` to the outside of its stone ring: a
/// lit crescent and its star on night blue. Its back is the wall it stands
/// against.
pub(super) fn moon_window(at: [f32; 3], r: f32, turn: Fp4) -> Vec<Generator> {
    let parts = vec![
        tipped(
            hoop([r * 0.88, r * 0.15], [7, 24], [0.0; 3], Coat::Pale),
            upright(),
        ),
        disc(r * 0.84, 0.07, 24, [0.0, 0.0, 0.0], super::coats::glass(2)),
        tipped(
            hoop(
                [r * 0.73, r * 0.035],
                [6, 22],
                [0.0, 0.0, -r * 0.07],
                Coat::Gold,
            ),
            upright(),
        ),
        crescent(
            [-r * 0.06, 0.0, -0.045],
            r * 0.42,
            r * 0.17,
            0.5,
            Coat::Room,
        ),
        glint([r * 0.20, r * 0.10, -0.045], r * 0.20, Coat::Room),
    ];
    carried(parts, at, turn, 1.0)
}

/// A plain round window, a candle behind its crossed bars: the poor's own.
pub(super) fn round_window(at: [f32; 3], r: f32, turn: Fp4) -> Vec<Generator> {
    let bar = r * 0.14;
    let parts = vec![
        tipped(
            hoop([r * 0.90, r * 0.17], [7, 20], [0.0; 3], Coat::Wood),
            upright(),
        ),
        disc(r * 0.88, r * 0.20, 18, [0.0; 3], Coat::Room),
        slab([bar, r * 1.7, bar], [0.0, 0.0, -r * 0.09], Coat::Wood),
        slab([r * 1.7, bar, bar], [0.0, 0.0, -r * 0.075], Coat::Wood),
    ];
    carried(parts, at, turn, 1.0)
}

/// A pointed window: panes of coloured glass between gold bars, in a stone
/// frame that comes to a point.
#[derive(Clone, Copy)]
pub(super) struct Lancet {
    /// Half its width inside the frame, and the height to where the point
    /// begins.
    pub half: f32,
    pub tall: f32,
    /// Panes one over another under the head.
    pub rows: usize,
    /// Which glass is the lowest.
    pub glass: usize,
}

impl Lancet {
    /// The window standing on `sill`, its face `turn`ed from the front.
    pub fn at(&self, sill: [f32; 3], turn: Fp4) -> Vec<Generator> {
        let Self {
            half,
            tall,
            rows,
            glass,
        } = *self;
        let color = |i: usize| super::coats::glass(glass + i);
        let bar = (half * 0.05).max(0.014);
        let edge = (half * 0.15).max(0.035);
        let mut parts = Vec::new();
        let row = tall / rows as f32;
        for i in 0..rows {
            let y = row * (i as f32 + 0.5);
            // Every pane a hair behind the one below it.
            let back = 0.004 * i as f32;
            parts.push(slab(
                [2.0 * half, row + 0.02, 0.06],
                [0.0, y, back],
                color(i),
            ));
            if i > 0 && half > 0.5 {
                parts.push(slab(
                    [2.0 * half, 2.0 * bar, 0.05],
                    [0.0, row * i as f32, -0.045],
                    Coat::Gold,
                ));
            }
        }
        parts.push(cushion(
            [half, half * 1.45, 0.036],
            [1.25, 0.3],
            [8, 12],
            [0.0, tall, 0.004 * rows as f32 + 0.012],
            color(rows),
        ));
        parts.push(slab(
            [2.0 * bar, tall + half, 0.05],
            [0.0, (tall + half) / 2.0, -0.055],
            Coat::Gold,
        ));
        parts.push(slab(
            [2.0 * half, 2.2 * bar, 0.05],
            [0.0, tall, -0.050],
            Coat::Gold,
        ));
        parts.push({
            let w = half + edge * 0.4;
            let line = [
                [-w, 0.0, 0.0, edge],
                [-w, tall, 0.0, edge],
                [-w * 0.66, tall + half * 0.95, 0.0, edge],
                [0.0, tall + half * 1.66, 0.0, edge * 0.9],
                [w * 0.66, tall + half * 0.95, 0.0, edge],
                [w, tall, 0.0, edge],
                [w, 0.0, 0.0, edge],
            ];
            limb(&line, [6, 3], Coat::Pale)
        });
        parts.push(worn(
            [2.0 * half + 5.0 * edge, edge * 1.6, 0.34],
            0.03,
            [0.0, -edge * 0.5, -0.05],
            Coat::Pale,
        ));
        carried(parts, sill, turn, 1.0)
    }
}

/// The line of a pointed arch, `half` as wide and upright for `tall`, in a
/// moulding `thick`.
pub(super) fn arch(half: f32, tall: f32, thick: f32) -> [[f32; 4]; 11] {
    const SIDE: [[f32; 2]; 6] = [
        [1.0, 0.0],
        [1.0, 0.55],
        [1.0, 1.0],
        [0.88, 0.62],
        [0.50, 1.18],
        [0.0, 1.62],
    ];
    std::array::from_fn(|i| {
        let (e, j) = if i < 6 { (-1.0, i) } else { (1.0, 10 - i) };
        let [out, up] = SIDE[j];
        let y = if j < 3 { up * tall } else { tall + up * half };
        [e * out * half, y, 0.0, thick]
    })
}

/// A plank door under a pointed or a round head, standing on its sill and
/// facing the front: upright planks of their own lengths, gilded hinges that
/// curl, a small moon-glass pane, and a stone frame.
#[derive(Clone, Copy)]
pub(super) struct Door {
    pub half: f32,
    pub tall: f32,
    /// Round-headed, as a hut's is, or pointed.
    pub round: bool,
    pub frame: Coat,
}

impl Door {
    pub fn at(&self, sill: [f32; 3], turn: Fp4) -> Vec<Generator> {
        const PLANKS: usize = 4;
        let Self {
            half,
            tall,
            round,
            frame,
        } = *self;
        let rise = if round { 1.0 } else { 1.62 };
        // How high the head stands `out` from the middle.
        let head = |out: f32| {
            let out = (out / half).abs().min(1.0);
            let share = if round {
                (1.0 - out * out).sqrt()
            } else {
                1.0 - out.powf(1.4)
            };
            tall + half * rise * share
        };
        let wide = 2.0 * half / PLANKS as f32;
        let back = (half * 0.22).min(0.10);
        let mut parts: Vec<Generator> = (0..PLANKS)
            .map(|i| {
                let x = wide * (i as f32 + 0.5) - half;
                let top = head(x.abs() - wide * 0.15);
                let thick = back + 0.012 * (i % 2) as f32;
                worn(
                    [wide - 0.012, top - 0.012, thick],
                    0.02,
                    [x, top / 2.0 + 0.006, 0.0],
                    Coat::Wood,
                )
            })
            .collect();
        parts.push(slab(
            [2.0 * half, tall + half * 0.5 - 0.05, (back * 0.3).max(0.01)],
            [0.0, (tall + half * 0.5) / 2.0, back * 0.25],
            Coat::Dark,
        ));
        for y in [0.30, 0.82] {
            let y = y * tall;
            let hinge = [
                [-half, y, 0.030],
                [-half * 0.4, y, 0.026],
                [half * 0.18, y, 0.022],
                [half * 0.42, y + half * 0.16, 0.018],
                [half * 0.26, y + half * 0.30, 0.015],
                [half * 0.12, y + half * 0.20, 0.014],
            ]
            .map(|[x, y, thick]| {
                [
                    x,
                    y,
                    -(half * 0.11).min(0.05) - 0.015,
                    thick * (half / 0.45).min(1.0),
                ]
            });
            parts.push(limb(&hinge, [6, 3], Coat::OldGold));
        }
        parts.push(disc(
            half * 0.24,
            0.06,
            14,
            [0.0, tall * 1.02, -(half * 0.11).min(0.05)],
            Coat::Room,
        ));
        parts.push(tipped(
            hoop(
                [half * 0.25, (half * 0.045).max(0.01)],
                [6, 16],
                [0.0, tall * 1.02, -(half * 0.11).min(0.05) - 0.03],
                Coat::Gold,
            ),
            upright(),
        ));
        parts.push(boss(
            [half * 0.09; 3],
            [6, 8],
            [
                half * 0.68,
                tall * 0.50,
                -(half * 0.11).min(0.05) - half * 0.06,
            ],
            Coat::Gold,
        ));
        let edge = half * 0.20;
        let line: Vec<[f32; 4]> = if round {
            let mut line = vec![[-half - edge * 0.4, -0.05, 0.0, edge * 1.1]];
            line.extend((0..=6).map(|i| {
                let turn = PI - PI * i as f32 / 6.0;
                let r = half + edge * 0.4;
                [r * turn.cos(), tall + r * turn.sin(), 0.0, edge]
            }));
            line.push([half + edge * 0.4, -0.05, 0.0, edge * 1.1]);
            line
        } else {
            arch(half + edge * 0.4, tall, edge).to_vec()
        };
        parts.push(limb(&line, [8, 3], frame));
        carried(parts, sill, turn, 1.0)
    }
}

/// Three gold rings one in another, each turned from the last, about a light
/// at their heart: how the quarter keeps its stars. `turn`s slowly when it
/// is let.
pub(super) fn armillary(at: [f32; 3], r: f32, heart: Coat) -> Generator {
    let heart = boss([r * 0.30; 3], [10, 16], at, heart);
    let ring = |share: f32, turn: Fp4| {
        tipped(
            hoop([r * share, (r * 0.035).max(0.012)], [6, 30], at, Coat::Gold),
            turn,
        )
    };
    let bead = |turn: f32| {
        boss(
            [r * 0.085; 3],
            [6, 8],
            plus(at, [r * 0.82 * turn.cos(), 0.0, r * 0.82 * turn.sin()]),
            Coat::Gold,
        )
    };
    turning(
        heart,
        [0.0, 1.0, 0.0],
        crate::catalogue::items::util::steady(9.0),
        vec![
            ring(1.0, quat_z(FRAC_PI_2 - 0.40)),
            ring(0.90, upright()),
            ring(0.82, id_quat()),
            bead(0.6),
            bead(3.4),
            prim(
                cone(r * 0.05, r * 0.72, 6, Coat::Gold.into()),
                plus(at, [0.0, r * 0.62, 0.0]),
                id_quat(),
            ),
        ],
    )
}
