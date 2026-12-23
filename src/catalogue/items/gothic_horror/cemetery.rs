//! Cemetery - the parish's full acre: headstones that lean on one another
//! round a tall ringed cross, a table tomb whose lid has moved, and a grave
//! still open, with the sexton's spade and lantern beside it. Iron gates to
//! the lane, an old wall round the rest.

use std::f32::consts::{FRAC_PI_2, PI};

use crate::catalogue::items::fx::light::Lamp;
use crate::catalogue::items::util::{
    attach, battered, cushion, firm, footing, id_quat, jitter, limb, nest, quat_mul, quat_x,
    quat_y, quat_z, tipped, worn,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::coats::Coat;
use super::fx;
use super::gravestone::hourglass_sign;
use super::haunts::{candle, feathered_wing, ivy, lantern, owl, raven, rose};
use super::ironwork::{gate_leaf, post, railing};
use super::stone_cross::{plait, ringed_head};
use super::stonework::{Window, face};
use super::tracery::{Arch, P, Tracery};

/// The top of the turf, and half the plot on X and on Z.
const TURF: f32 = 0.16;
const HALF: [f32; 2] = [3.95, 2.95];

pub struct Cemetery;

impl CatalogueEntry for Cemetery {
    fn slug(&self) -> &'static str {
        "cemetery"
    }
    fn name(&self) -> &'static str {
        "Cemetery"
    }
    fn description(&self) -> &'static str {
        "Leaning headstones round a ringed cross, a table tomb with its lid moved, and an open grave with a spade and a lantern."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::GothicHorror]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::GOTHIC_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 6.0,
            min_spawn_dist: 36.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// Four headstones, each about a metre high, standing on the origin.
fn headstones() -> [Tracery; 4] {
    let lines = |t: &mut Tracery, y: f32, w: f32, z: f32| {
        for i in 0..3 {
            let w = w * [1.0, 0.8, 0.9][i];
            t.block(
                Coat::Trim,
                [w, 0.020, 0.018],
                [0.0, y - 0.075 * i as f32, z],
            );
        }
    };
    // A pointed one with time's glass on it.
    let mut pointed = Tracery::new();
    let head = Arch {
        half: 0.29,
        spring: 0.62,
        sharp: 1.0,
    };
    pointed.cut(Coat::Carved, &head.opening(-0.3, 4), [-0.07, 0.07]);
    pointed.plate(Coat::Sunk, &head.inset(0.05).opening(0.10, 4), -0.073);
    let mut rim = vec![[0.24, 0.10]];
    rim.extend(head.inset(0.05).head(4));
    rim.push([-0.24, 0.10]);
    pointed.roll(Coat::Trim, &rim, 0.030, -0.070, true);
    let mut glass = Tracery::new();
    hourglass_sign(&mut glass, 0.22, 0.0);
    pointed.add(glass, [0.0, 0.76, -0.086], id_quat());
    lines(&mut pointed, 0.48, 0.34, -0.075);
    // A cross in its ring.
    let mut cross = Tracery::new();
    cross.block(Coat::Carved, [0.17, 0.95, 0.158], [0.0, 0.32, 0.0]);
    cross.solid_tapered(Coat::Carved, [0.46, 0.42, 0.34], [0.0, 0.02, 0.0], 0.25);
    let mut top = ringed_head(0.31, 0.32, Coat::Carved, Coat::Trim);
    plait(&mut top, Coat::Trim, [-0.72, -0.34], 0.045, 0.022, -0.085);
    cross.add(top, [0.0, 0.95, 0.0], id_quat());
    // A broad one with shoulders and a winged rose.
    let mut winged = Tracery::new();
    let outline: Vec<P> = vec![
        [-0.36, -0.3],
        [0.36, -0.3],
        [0.36, 0.62],
        [0.25, 0.66],
        [0.22, 0.76],
        [0.12, 0.84],
        [0.0, 0.87],
        [-0.12, 0.84],
        [-0.22, 0.76],
        [-0.25, 0.66],
        [-0.36, 0.62],
    ];
    winged.cut(Coat::Carved, &outline, [-0.08, 0.08]);
    for e in [-1.0, 1.0] {
        let wing = feathered_wing(Coat::Trim, e, 0.24);
        winged.add(wing, [e * 0.03, 0.56, -0.095], quat_z(-e * 0.70));
    }
    winged.add(rose(Coat::Trim, 0.07), [0.0, 0.64, -0.10], id_quat());
    winged.plate(
        Coat::Sunk,
        &[[-0.29, 0.04], [0.29, 0.04], [0.29, 0.46], [-0.29, 0.46]],
        -0.083,
    );
    lines(&mut winged, 0.38, 0.46, -0.085);
    // A needle on a foot.
    let mut needle = Tracery::new();
    needle.solid(Coat::Lichened, [0.52, 0.55, 0.52], [0.0, 0.0, 0.0]);
    needle.block(Coat::Trim, [0.42, 0.10, 0.42], [0.0, 0.31, 0.0]);
    needle.solid_tapered(Coat::Carved, [0.32, 1.25, 0.32], [0.0, 0.94, 0.0], 0.35);
    needle.spike(
        Coat::Trim,
        [0.25, 0.20, 0.25],
        [0.0, 1.55, 0.0],
        id_quat(),
        0.92,
    );
    [pointed, cross, winged, needle]
}

/// Where a headstone stands: x, z, which one, its size.
const STONES: [(f32, f32, usize, f32); 13] = [
    (-3.20, -1.75, 0, 1.05),
    (-2.15, -1.95, 2, 0.95),
    (-3.30, 0.05, 1, 1.05),
    (-2.25, -0.25, 0, 0.90),
    (-3.15, 1.75, 3, 1.10),
    (-2.10, 1.60, 2, 1.05),
    (-1.05, 2.15, 1, 0.95),
    (0.35, 2.25, 0, 1.10),
    (1.35, 1.95, 2, 1.00),
    (1.70, -1.90, 1, 0.90),
    (2.55, -2.05, 0, 1.00),
    (3.35, -1.60, 3, 0.95),
    (3.30, 2.20, 0, 0.95),
];

/// The headstones, each leaning its own way, in one node.
fn graves() -> (Generator, Vec<Generator>) {
    let mut t = Tracery::new();
    let kinds = headstones().map(|stone| t.motif(stone));
    let mut mounds = Vec::new();
    for (i, (x, z, kind, size)) in STONES.into_iter().enumerate() {
        let lean = quat_mul(
            quat_mul(quat_y(0.16 * jitter(i, 1)), quat_z(0.10 * jitter(i, 2))),
            quat_x(0.10 * jitter(i, 3)),
        );
        t.set(kinds[kind], [x, 0.0, z], lean);
        if z < 1.0 && kind != 3 {
            // Turf over whoever lies there, at the stone's back.
            mounds.push(firm(cushion(
                [0.34 * size, 0.17, 0.62],
                [0.8, 0.6],
                [8, 14],
                [x, TURF, z + 0.78],
                Coat::Moss,
            )));
        }
    }
    (t.at([0.0, TURF, 0.0]), mounds)
}

/// The tall cross in the middle, and what grows on it.
fn cross() -> Vec<Generator> {
    let at = [-0.35, 0.35];
    let step = |w: f32, h: f32, y: f32, coat: Coat| {
        firm(battered(
            [w, h, w],
            [at[0], y, at[1]],
            [0.05; 2],
            0.05,
            coat,
        ))
    };
    let mut t = Tracery::new();
    t.add(
        ringed_head(0.62, 0.60, Coat::Carved, Coat::Trim),
        [0.0, 3.05, 0.0],
        id_quat(),
    );
    plait(&mut t, Coat::Trim, [1.05, 2.40], 0.095, 0.036, -0.13);
    t.spike(
        Coat::Trim,
        [0.36, 0.28, 0.32],
        [0.0, 3.64, 0.0],
        id_quat(),
        0.82,
    );
    let climb: [&[P]; 2] = [
        &[
            [0.30, 0.55],
            [0.16, 1.0],
            [0.13, 1.6],
            [-0.02, 2.1],
            [-0.10, 2.6],
        ],
        &[[0.15, 1.35], [-0.12, 1.65]],
    ];
    vec![
        step(1.50, 0.34, 0.10, Coat::Rubble),
        step(1.08, 0.32, 0.40, Coat::Lichened),
        step(0.54, 0.40, 0.68, Coat::Carved),
        firm(battered(
            [0.35, 2.1, 0.238],
            [at[0], 0.95, at[1]],
            [0.16, 0.06],
            0.03,
            Coat::Carved,
        )),
        t.at([at[0], 0.0, at[1]]),
        ivy(&climb, 0.10, 0.09, 9.0).at([at[0], 0.0, at[1] - 0.16]),
    ]
}

/// A table tomb whose lid has been pushed aside from within.
fn table_tomb() -> Vec<Generator> {
    let (x, z) = (2.75, 0.30);
    let mut t = Tracery::new();
    let panel = Window {
        arch: Arch {
            half: 0.19,
            spring: 0.36,
            sharp: 1.0,
        },
        sill: 0.12,
        lights: 1,
        deep: 0.05,
        glass: None,
    };
    for (turn, half, out) in [
        (0.0, 0.42, 0.78),
        (PI, 0.42, 0.78),
        (1.0, 0.78, 0.42),
        (-1.0, 0.78, 0.42),
    ] {
        let turn = if turn == 1.0 || turn == -1.0 {
            turn * FRAC_PI_2
        } else {
            turn
        };
        let windows: Vec<(f32, Window)> = if half > 0.5 {
            let mut panel = panel;
            panel.arch.half = 0.22;
            panel.arch.spring = 0.27;
            vec![(-0.37, panel), (0.37, panel)]
        } else {
            vec![(0.0, panel)]
        };
        let mut side = face(half, [-0.05, 0.72], &windows);
        side.plate(
            Coat::Sunk,
            &[
                [-half + 0.06, 0.06],
                [half - 0.06, 0.06],
                [half - 0.06, 0.66],
                [-half + 0.06, 0.66],
            ],
            0.085,
        );
        let turn = quat_y(turn);
        t.add(
            side,
            crate::catalogue::items::util::turned(turn, [0.0, 0.0, -out]),
            turn,
        );
    }
    t.solid(Coat::Dark, [0.66, 0.66, 1.40], [0.0, 0.34, 0.0]);
    let base = firm(worn([1.10, 0.24, 1.82], 0.04, [x, TURF, z], Coat::Lichened));
    let lid = tipped(
        firm(worn(
            [1.02, 0.15, 1.74],
            0.03,
            [x + 0.17, TURF + 0.89, z + 0.05],
            Coat::Carved,
        )),
        quat_mul(quat_y(0.22), quat_z(-0.035)),
    );
    let mut parts = vec![base, t.at([x, TURF + 0.10, z]), lid];
    parts.extend(raven([x + 0.28, TURF + 0.945, z + 0.30], 2.3, 1.0));
    parts.extend(candle([x + 0.02, TURF + 0.965, z - 0.52], 0.17, None));
    parts.extend(candle([x + 0.14, TURF + 0.960, z - 0.44], 0.09, None));
    parts
}

/// A loose stone, `half` its size, turned by `turn`.
fn stone(half: [f32; 3], at: [f32; 3], turn: f32) -> Generator {
    tipped(
        cushion(half, [0.7, 0.5], [7, 10], at, Coat::Lichened),
        quat_y(turn),
    )
}

/// The open grave: turned earth, a spade stuck in it, the sexton's lantern.
fn open_grave() -> Vec<Generator> {
    let (x, z) = (1.15, 0.05);
    let mut parts = vec![
        firm(worn([0.74, 0.05, 1.56], 0.02, [x, TURF, z], Coat::Dark)),
        firm(cushion(
            [0.34, 0.36, 0.72],
            [0.9, 0.8],
            [9, 16],
            [x + 0.62, TURF, z + 0.05],
            Coat::Earth,
        )),
        firm(cushion(
            [0.22, 0.22, 0.34],
            [0.9; 2],
            [8, 12],
            [x + 0.55, TURF, z - 0.68],
            Coat::Earth,
        )),
    ];
    for (w, d, dx, dz) in [
        (0.12, 1.72, -0.42, 0.0),
        (0.12, 1.72, 0.42, 0.0),
        (0.74, 0.12, 0.0, 0.83),
        (0.74, 0.12, 0.0, -0.83),
    ] {
        let clod = [x + dx, TURF + 0.015, z + dz];
        parts.push(firm(worn([w, 0.14, d], 0.05, clod, Coat::Earth)));
    }
    for (i, (dx, dz)) in [(0.50, -0.95), (0.86, -0.42), (-0.50, 0.90)]
        .into_iter()
        .enumerate()
    {
        let r = 0.07 + 0.02 * jitter(i, 4);
        parts.push(stone([r, r * 0.7, r], [x + dx, TURF + 0.03, z + dz], 0.6));
    }
    // The spade.
    let mut spade = Tracery::new();
    spade.cut(
        Coat::Iron,
        &[
            [-0.11, 0.30],
            [-0.10, 0.04],
            [0.0, -0.06],
            [0.10, 0.04],
            [0.11, 0.30],
        ],
        [-0.012, 0.012],
    );
    spade.block(Coat::Wood, [0.036, 0.95, 0.036], [0.0, 0.74, 0.0]);
    spade.block(Coat::Wood, [0.20, 0.045, 0.045], [0.0, 1.23, 0.0]);
    let stuck = quat_mul(quat_y(0.5), quat_mul(quat_x(-0.16), quat_z(-0.13)));
    parts.push(spade.at_turned([x + 0.60, TURF + 0.24, z + 0.12], stuck));
    let lamp = Some(Lamp::Flame { over: 0.4 });
    parts.extend(lantern(
        [x + 0.02, TURF + 0.165, z - 0.99],
        0.46,
        Coat::Candle,
        lamp,
    ));
    parts
}

/// A thorn, long dead, in the corner behind the graves.
fn thorn() -> Vec<Generator> {
    let [x, z] = [-3.05, 2.35];
    let bough = |s: &[[f32; 4]], sides: u32| {
        let s: Vec<[f32; 4]> = s.iter().map(|&[a, b, c, r]| [x + a, b, z + c, r]).collect();
        limb(&s, [sides, 3], Coat::Bark)
    };
    let mut parts = vec![firm(bough(
        &[
            [0.05, 0.0, 0.0, 0.24],
            [0.0, 0.35, 0.0, 0.15],
            [0.10, 1.0, -0.05, 0.12],
            [0.02, 1.6, 0.05, 0.10],
            [-0.18, 2.2, 0.10, 0.07],
            [-0.22, 2.9, 0.0, 0.035],
            [-0.40, 3.5, 0.05, 0.010],
        ],
        9,
    ))];
    for stations in [
        &[
            [0.08, 1.05, -0.05, 0.075],
            [0.55, 1.55, -0.25, 0.055],
            [0.90, 2.25, -0.30, 0.035],
            [1.35, 2.60, -0.40, 0.010],
        ][..],
        &[
            [0.66, 1.78, -0.27, 0.035],
            [1.05, 1.92, -0.50, 0.022],
            [1.40, 2.20, -0.62, 0.010],
        ],
        &[
            [0.88, 2.20, -0.30, 0.030],
            [0.86, 2.75, -0.20, 0.018],
            [1.02, 3.10, -0.25, 0.010],
        ],
        &[
            [0.02, 1.60, 0.05, 0.060],
            [-0.38, 2.0, -0.35, 0.040],
            [-0.62, 2.60, -0.55, 0.022],
            [-0.95, 2.80, -0.60, 0.010],
        ],
        &[
            [-0.52, 2.35, -0.47, 0.026],
            [-0.45, 2.85, -0.72, 0.016],
            [-0.55, 3.20, -0.80, 0.010],
        ],
        &[
            [-0.18, 2.30, 0.10, 0.040],
            [0.22, 2.75, 0.18, 0.026],
            [0.36, 3.25, 0.10, 0.010],
        ],
        &[
            [0.12, 0.10, 0.0, 0.11],
            [0.45, 0.10, -0.18, 0.07],
            [0.72, 0.13, -0.22, 0.03],
        ],
        &[
            [-0.05, 0.10, 0.0, 0.11],
            [-0.35, 0.12, -0.25, 0.06],
            [-0.50, 0.13, -0.50, 0.03],
        ],
    ] {
        parts.push(bough(stations, 6));
    }
    parts.extend(owl([x + 0.52, 1.555, z - 0.24], 0.25, 0.85));
    parts
}

/// The iron to the lane: two runs of railing, the gates between them.
fn front() -> Generator {
    let mut t = Tracery::new();
    let run = 2.55;
    let mut rail = Tracery::new();
    railing(&mut rail, run, 9, [0.34, 1.02, 1.28]);
    let rail = t.motif(rail);
    let tall = t.motif(post(2.35));
    let short = t.motif(post(1.75));
    for e in [-1.0, 1.0] {
        t.solid(
            Coat::Lichened,
            [run + 0.1, 0.34, 0.26],
            [e * (1.16 + run / 2.0), 0.13, 0.0],
        );
        t.set(rail, [e * (1.12 + run / 2.0), 0.08, 0.0], id_quat());
        t.set(tall, [e * 1.02, 0.10, 0.0], id_quat());
        t.set(short, [e * 3.76, 0.10, 0.0], id_quat());
        // One leaf stands open, the other has not been moved for years.
        let open = if e < 0.0 { 1.15 } else { 0.18 };
        t.add(
            gate_leaf(-e, 0.90, [1.45, 1.95]),
            [e * 0.94, 0.13, 0.03],
            quat_y(e * open),
        );
    }
    t.at([0.0, 0.0, -HALF[1] + 0.10])
}

fn build_tree() -> Generator {
    let [hx, hz] = HALF;
    let plot = firm(worn(
        [2.0 * hx, 0.90, 2.0 * hz],
        0.10,
        [0.0, TURF - 0.45, 0.0],
        Coat::Sward,
    ));
    let (stones, mounds) = graves();
    let mut parts = vec![front(), stones];
    parts.extend(mounds);
    parts.extend(cross());
    parts.extend(table_tomb());
    parts.extend(open_grave());
    parts.extend(thorn());
    // The path from the gates to the cross.
    for (i, (x, z, w)) in [
        (0.05, -2.35, 1.0),
        (-0.12, -1.65, 0.9),
        (-0.10, -0.98, 0.95),
    ]
    .into_iter()
    .enumerate()
    {
        let flag = worn([w, 0.12, 0.60], 0.05, [x, TURF - 0.02, z], Coat::Flags);
        parts.push(tipped(firm(flag), quat_y(0.12 * jitter(i, 7))));
    }
    // The old wall, a stretch at a time, sinking and gapped at one corner.
    for (i, (x, z, long, h, along)) in [
        (-hx + 0.19, -1.45, 2.5, 0.95, false),
        (-hx + 0.20, 1.25, 2.9, 0.82, false),
        (hx - 0.19, -1.30, 2.8, 0.90, false),
        (hx - 0.20, 1.05, 1.9, 0.66, false),
        (-2.15, hz - 0.19, 3.4, 0.86, true),
        (1.05, hz - 0.20, 3.0, 0.98, true),
    ]
    .into_iter()
    .enumerate()
    {
        let turn = if along { 0.0 } else { FRAC_PI_2 };
        let turn = quat_y(turn + 0.012 * jitter(i, 8));
        let wall = battered(
            [long, h, 0.32],
            [x, 0.0, z],
            [0.01, 0.18],
            0.04,
            Coat::Rubble,
        );
        parts.push(tipped(firm(wall), turn));
        let cope = worn(
            [long + 0.05, 0.11, 0.38],
            0.03,
            [x, h + 0.03, z],
            Coat::Lichened,
        );
        parts.push(tipped(firm(cope), turn));
    }
    for (i, (x, z)) in [(3.55, 2.30), (3.20, 2.68), (2.80, 2.45)]
        .into_iter()
        .enumerate()
    {
        let r = 0.17 + 0.05 * jitter(i, 9);
        parts.push(firm(stone(
            [r * 1.3, r, r],
            [x, TURF + 0.05, z],
            0.8 * i as f32,
        )));
    }
    parts.extend(raven([-2.15, TURF + 0.80, -1.95], -0.5, 0.9));
    let mut acre = nest(plot, parts);
    attach(&mut acre, footing(7.8, 5.8, [0.0, 0.0], 6.0));
    attach(&mut acre, fx::ground_mist([0.0, 0.3, 0.0], 0x60F0_CE12));
    acre
}
