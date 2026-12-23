//! Produce Stand - the poor Roadside landmark. An old pickup that will not
//! go again has become a shop: its bed is heaped with melons, from its stakes
//! an awning of four patches runs out over tiers of painted crates, all of
//! them full. A lantern hangs there at dusk, a roadrunner waits for what
//! falls down. One buys at its front (-Z).

use std::f32::consts::{FRAC_PI_2, PI};

use crate::catalogue::items::fx::light::{Lamp, lit};
use crate::catalogue::items::util::{
    attach, bind, blob_ellipsoid, blob_group, boss, carried, drum, firm, footing, id_quat, jitter,
    nest, prim, quat_mul, quat_x, quat_y, quat_z, slab, tipped, worn,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::coats::{self, Coat};
use super::signs::{self, Pen, front};
use super::{cars, desert, figures};

pub struct ProduceStand;

impl CatalogueEntry for ProduceStand {
    fn slug(&self) -> &'static str {
        "produce_stand"
    }
    fn name(&self) -> &'static str {
        "Produce Stand"
    }
    fn description(&self) -> &'static str {
        "Old pickup turned shop: melons in its bed, crates of fruit in tiers under a patched awning, a lantern."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Landmark
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Roadside]
    }
    fn prosperity_band(&self) -> ProsperityBand {
        super::ROADSIDE_POOR
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 5.0,
            min_spawn_dist: 34.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// Where the pickup stands, its nose to the visitor's left.
const TRUCK: [f32; 3] = [0.55, 0.10, 1.25];

const CANVAS: [Coat; 4] = [
    Coat::Canvas([0.62, 0.13, 0.08]),
    Coat::Canvas([0.74, 0.62, 0.42]),
    Coat::Canvas([0.24, 0.44, 0.38]),
    Coat::Canvas([0.78, 0.42, 0.10]),
];

fn build_tree() -> Generator {
    let mut root = footing(7.2, 4.6, [0.0, 0.2], 5.0);
    let pad = firm(worn([7.6, 0.24, 5.0], 0.5, [0.0, 0.0, 0.2], Coat::Dust));
    let truck = cars::pickup(
        Coat::Faded([0.24, 0.42, 0.40]),
        Coat::Faded([0.42, 0.10, 0.07]),
    );
    let mut parts = carried(truck, TRUCK, id_quat(), 1.0);
    parts.extend(melons());
    parts.extend(awning());
    parts.extend(crates());
    parts.extend(about());
    attach(&mut root, nest(pad, bind(parts)));
    root
}

/// A heap of round things in one skin: rows of them, each row lying in the
/// hollows of the one below. `half` is one's own, `room` the heap's.
fn heap(
    at: [f32; 3],
    half: [f32; 3],
    [rows, along]: [usize; 2],
    salt: usize,
    coat: impl Into<crate::pds::SovereignMaterialSettings>,
) -> Generator {
    let mut fruit = Vec::new();
    for layer in 0..2 {
        for r in 0..rows - layer {
            for a in 0..along - layer {
                if fruit.len() == 16 {
                    break;
                }
                let i = fruit.len();
                let x = (a as f32 - (along - layer - 1) as f32 / 2.0) * half[0] * 1.94;
                let z = (r as f32 - (rows - layer - 1) as f32 / 2.0) * half[2] * 1.94;
                let y = half[1] * (0.7 + 1.35 * layer as f32);
                let off = |k: usize| half[0] * 0.10 * jitter(i, salt + k);
                fruit.push(blob_ellipsoid(
                    [x + off(0), y + off(1), z + off(2)],
                    half,
                    0.004,
                ));
            }
        }
    }
    let cells = (40 + 4 * along as u32).min(48);
    prim(blob_group(fruit, cells, coat.into()), at, id_quat())
}

/// The load that never sold out: melons in the bed, up to the boards.
fn melons() -> Vec<Generator> {
    let [x, y, z] = TRUCK;
    let bed = y + cars::BED;
    vec![
        slab([1.62, 0.16, 1.34], [x - 1.20, bed + 0.07, z], Coat::Board),
        heap(
            [x - 1.62, bed + 0.12, z],
            [0.20, 0.165, 0.165],
            [4, 2],
            1,
            coats::melon(),
        ),
        heap(
            [x - 0.86, bed + 0.12, z],
            [0.20, 0.165, 0.165],
            [4, 2],
            5,
            coats::melon(),
        ),
    ]
}

/// The awning: four cloths sewn together, from the truck's far side down to
/// three crooked poles, a scalloped edge along the front.
fn awning() -> Vec<Generator> {
    // Across the front and down the slope: how high the cloth hangs there.
    let line = |x: f32, t: f32| -> [f32; 3] {
        let sag = 0.10 * (1.0 - ((x / 1.15 + 9.0).rem_euclid(1.0) * 2.0 - 1.0).powi(2));
        let y = 2.86 - 0.74 * t - sag * (0.4 + 0.6 * t) + 0.05 * (x * 1.7).sin();
        [x, y, 1.70 - 3.35 * t]
    };
    let mut parts = Vec::new();
    let mut pen = Pen::new();
    let edges = [-2.95_f32, -1.55, -0.10, 1.15, 2.55];
    for (i, pair) in edges.windows(2).enumerate() {
        let [a, b] = [pair[0], pair[1]];
        for k in 0..3 {
            let [t0, t1] = [k as f32 / 3.0, (k + 1) as f32 / 3.0];
            let corners = [line(a, t0), line(b, t0), line(a, t1), line(b, t1)];
            let middle = [0, 1, 2].map(|n| corners.iter().map(|c| c[n]).sum::<f32>() / 4.0);
            let fall = ((corners[0][1] + corners[1][1] - corners[2][1] - corners[3][1]) / 2.0)
                .atan2(corners[0][2] - corners[2][2]);
            let tip = ((corners[1][1] + corners[3][1] - corners[0][1] - corners[2][1]) / 2.0)
                .atan2(b - a);
            let size = [
                (b - a) + 0.05 - 0.01 * (k % 2) as f32,
                0.016,
                (corners[0][2] - corners[2][2]) / fall.cos() + 0.04,
            ];
            let turn = quat_mul(quat_z(tip), quat_x(-fall));
            let lift = 0.006 * (i % 2) as f32 + 0.003 * (k % 2) as f32;
            parts.push(tipped(
                slab(size, [middle[0], middle[1] + lift, middle[2]], CANVAS[i]),
                turn,
            ));
        }
        // The scallops of the edge.
        let n = 4;
        for s in 0..n {
            let step = (b - a) / n as f32;
            let x = a + step * (s as f32 + 0.5);
            let [_, y, z] = line(x, 1.0);
            let h = step / 2.0;
            let scallop = [
                [-h, 0.0],
                [h, 0.0],
                [h, -0.10],
                [h * 0.6, -0.19],
                [0.0, -0.225],
                [-h * 0.6, -0.19],
                [-h, -0.10],
            ];
            let coat = Coat::Faded(
                [
                    [0.55, 0.11, 0.07],
                    coats::CREAM,
                    [0.22, 0.42, 0.36],
                    [0.74, 0.40, 0.10],
                ][(i + s) % 4],
            );
            pen.sheet_turned(
                coat,
                &scallop,
                [x, y + 0.02, z - 0.012 - 0.003 * (s % 2) as f32],
                front(),
            );
        }
    }
    // A patch with its stitches, where the wind had it.
    let turn = quat_mul(quat_z(0.12), quat_x(-0.217));
    let at = line(0.45, 0.42);
    pen.block_turned(
        Coat::Faded([0.13, 0.20, 0.33]),
        [0.52, 0.02, 0.46],
        [at[0], at[1] + 0.03, at[2]],
        turn,
    );
    // Poles: three in front, two stakes on the truck.
    for (x, lean) in [(-2.85_f32, -0.10_f32), (-0.15, 0.06), (2.45, 0.12)] {
        let [_, y, z] = line(x, 0.97);
        pen.rod(
            Coat::Board,
            [x + lean, 0.04, z - 0.10],
            [x, y + 0.13, z],
            0.050,
            0.25,
        );
    }
    for x in [-2.80_f32, 2.40] {
        let [_, y, z] = line(x, 0.03);
        pen.rod(
            Coat::Board,
            [x, 0.04, z + 0.06],
            [x, y + 0.10, z],
            0.050,
            0.25,
        );
    }
    let bar = |t: f32, drop: f32| {
        let run: Vec<[f32; 4]> = edges
            .iter()
            .map(|&x| line(x, t))
            .map(|[x, y, z]| [x, y - drop, z, 0.032])
            .collect();
        run
    };
    pen.cane(Coat::Board, &bar(0.97, 0.03));
    pen.cane(Coat::Board, &bar(0.03, 0.03));
    // Chillies and corn on strings from the front bar.
    for (n, x) in [-2.3_f32, -1.95, 1.75, 2.1].into_iter().enumerate() {
        let [_, y, z] = line(x, 0.97);
        pen.rod(Coat::Board, [x, y, z], [x, y - 0.62, z], 0.008, 0.0);
        for k in 0..9 {
            let turn = 2.4 * k as f32 + n as f32;
            let from = [x, y - 0.16 - 0.05 * k as f32, z];
            let to = [
                x + 0.075 * turn.cos(),
                from[1] - 0.095,
                z + 0.075 * turn.sin(),
            ];
            let coat = [Coat::Cherry, Coat::Amber][n % 2];
            pen.rod(coat, from, to, 0.021, 0.7);
        }
    }
    parts.push(pen.here());
    parts
}

/// Two tiers of crates on trestles, each with its own fruit, the ends
/// painted by whoever picked it.
fn crates() -> Vec<Generator> {
    let mut parts = vec![
        firm(slab([4.7, 0.46, 0.56], [-0.20, 0.34, -0.62], Coat::Drift)),
        firm(slab([4.5, 0.16, 0.58], [-0.20, 0.18, -1.18], Coat::Drift)),
    ];
    let mut pen = Pen::new();
    let paints = [
        Coat::Faded([0.24, 0.47, 0.40]),
        Coat::Faded([0.74, 0.40, 0.10]),
        Coat::Faded([0.52, 0.10, 0.07]),
        Coat::Faded(coats::CREAM),
    ];
    let tilt = -0.30;
    let turn = quat_x(tilt);
    let orange = Coat::Paint([0.90, 0.30, 0.03]);
    let lemon = Coat::Paint([0.88, 0.62, 0.05]);
    let tomato = Coat::Paint([0.66, 0.045, 0.025]);
    let pepper = Coat::Paint([0.14, 0.36, 0.07]);
    let plum = Coat::Paint([0.17, 0.035, 0.12]);
    let peach = Coat::Paint([0.88, 0.40, 0.17]);
    let rows = [
        (
            0.66,
            -0.66,
            [
                (-1.96, orange),
                (-0.84, tomato),
                (0.28, lemon),
                (1.40, plum),
            ],
        ),
        (
            0.37,
            -1.26,
            [
                (-1.84, peach),
                (-0.72, pepper),
                (0.40, orange),
                (1.52, tomato),
            ],
        ),
    ];
    for (r, (y, z, row)) in rows.into_iter().enumerate() {
        for (c, (x, fruit)) in row.into_iter().enumerate() {
            let yaw = 0.05 * jitter(r * 4 + c, 31);
            let at = [x, y, z];
            let lie = quat_mul(quat_y(yaw), turn);
            pen.set(&crate_(paints[(r * 2 + c) % 4], (r * 4 + c) % 3), at, lie);
            let up = crate::catalogue::items::util::turned(lie, [0.0, 0.035, 0.0]);
            let mut full = heap(
                [at[0] + up[0], at[1] + up[1], at[2] + up[2]],
                [0.094, 0.090, 0.085],
                [2, 5],
                r * 7 + c,
                fruit,
            );
            full.transform.rotation = lie;
            parts.push(full);
        }
    }
    parts.push(pen.here());
    parts
}

/// A crate 1.0 m wide, its middle on its floor: slats in one paint, a
/// picture on the side toward the buyer (-Z).
fn crate_(paint: Coat, picture: usize) -> Pen {
    let mut pen = Pen::new();
    pen.block(Coat::Board, [1.0, 0.025, 0.44], [0.0, 0.0, 0.0]);
    for (z, high) in [(-0.225, 0.155), (0.225, 0.20)] {
        pen.block(paint, [1.02, high, 0.022], [0.0, high / 2.0 - 0.01, z]);
    }
    for x in [-0.50, 0.50] {
        pen.block(paint, [0.026, 0.20, 0.43], [x, 0.092, 0.0]);
        pen.block(Coat::Board, [0.04, 0.21, 0.035], [x * 0.965, 0.09, -0.236]);
    }
    let mut label = Pen::new();
    match picture {
        0 => {
            label.sheet(Coat::Amber, &signs::star(8, [0.068, 0.040]), 0.004);
            label.sheet(Coat::Cherry, &signs::circle([0.0, 0.0], 0.032, 10), 0.008);
        }
        1 => {
            label.sheet(Coat::Sunset, &signs::circle([0.0, 0.0], 0.058, 12), 0.004);
            label.sheet(
                Coat::Paint([0.10, 0.30, 0.08]),
                &[[0.0, 0.05], [0.07, 0.075], [0.03, 0.02]],
                0.008,
            );
        }
        _ => {
            label.sheet(Coat::Cream, &signs::star(4, [0.070, 0.022]), 0.004);
        }
    }
    let mut both = Pen::new();
    both.set(&label, [0.0, 0.0, 0.0], id_quat());
    pen.set(&both, [0.0, 0.068, -0.237], front());
    pen
}

/// The painted board that says melons, the scales, the lantern, the thief.
fn about() -> Vec<Generator> {
    let mut parts = Vec::new();
    let mut pen = Pen::new();
    // The sign, on two poles behind the cab, taller than the awning.
    let mut board = Pen::new();
    let shape = signs::boomerang(2.5, 1.55);
    signs::board(
        &mut board,
        &shape,
        0.07,
        [
            Coat::Faded(coats::CREAM),
            Coat::Drift,
            Coat::Faded([0.52, 0.10, 0.07]),
        ],
    );
    let slice = |r: f32| -> Vec<[f32; 2]> {
        let mut out = vec![[-r, 0.0]];
        out.extend((1..12).map(|i| {
            let a = PI * i as f32 / 12.0;
            [-r * a.cos(), -r * a.sin()]
        }));
        out.push([r, 0.0]);
        out
    };
    let mut melon = Pen::new();
    for (i, (r, coat)) in [
        (0.46, Coat::Paint([0.07, 0.26, 0.08])),
        (0.415, Coat::Faded(coats::CREAM)),
        (0.375, Coat::Paint([0.68, 0.055, 0.050])),
    ]
    .into_iter()
    .enumerate()
    {
        let cut: Vec<[f32; 2]> = slice(r)
            .into_iter()
            .map(|[x, y]| [x, y + 0.004 * i as f32])
            .collect();
        melon.sheet(coat, &cut, [0.0045, 0.0085, 0.0185][i]);
    }
    for i in 0..5 {
        let a = PI * (i as f32 + 0.7) / 5.4;
        let [x, y] = [-0.24 * a.cos(), -0.22 * a.sin()];
        melon.sheet(
            Coat::Dark,
            &[
                [x, y + 0.03],
                [x + 0.016, y - 0.012],
                [x - 0.016, y - 0.012],
            ],
            0.026,
        );
    }
    board.set(&melon, [0.0, 0.34, 0.0], quat_z(0.10));
    pen.set(&board, [2.35, 3.38, 1.62], quat_mul(front(), quat_z(-0.07)));
    pen.rod(
        Coat::Board,
        [1.75, 0.04, 1.72],
        [1.80, 3.45, 1.70],
        0.052,
        0.2,
    );
    pen.rod(
        Coat::Board,
        [2.90, 0.04, 1.74],
        [2.84, 3.50, 1.70],
        0.052,
        0.2,
    );
    // Scales on a chain at the front pole.
    let [x, z] = [-0.62, -1.42];
    pen.rod(Coat::Iron, [x, 2.24, z], [x, 1.72, z], 0.009, 0.0);
    pen.coin(Coat::Faded(coats::CREAM), [0.105, 0.05], [x, 1.62, z]);
    pen.coin(Coat::Cherry, [0.018, 0.07], [x, 1.62, z]);
    pen.rod(Coat::Iron, [x, 1.52, z], [x, 1.44, z], 0.009, 0.0);
    for a in 0..3 {
        let to = crate::catalogue::items::util::round(2.0944 * a as f32, 0.15, 0.0);
        pen.rod(
            Coat::Iron,
            [x, 1.45, z],
            [x + to[0], 1.24, z + to[2]],
            0.006,
            0.0,
        );
    }
    pen.rod(Coat::Steel, [x, 1.25, z], [x, 1.21, z], 0.175, 0.35);
    // A stool, a bucket of flowers, and a melon somebody has cut open.
    pen.rod(
        Coat::Wood,
        [2.75, 0.44, -0.55],
        [2.75, 0.49, -0.55],
        0.19,
        0.0,
    );
    for a in 0..3 {
        let to = crate::catalogue::items::util::round(2.0944 * a as f32 + 0.4, 0.17, 0.0);
        pen.rod(
            Coat::Wood,
            [2.75 + to[0], 0.08, -0.55 + to[2]],
            [2.75 + to[0] * 0.5, 0.46, -0.55 + to[2] * 0.5],
            0.022,
            0.0,
        );
    }
    pen.rod(
        Coat::Steel,
        [-2.95, 0.40, -1.10],
        [-2.95, 0.10, -1.10],
        0.15,
        0.22,
    );
    for i in 0..11 {
        let tip =
            crate::catalogue::items::util::round(2.4 * i as f32, 0.10 + 0.012 * i as f32, 0.0);
        let head = [-2.95 + tip[0], 0.86 - 0.022 * i as f32, -1.10 + tip[2]];
        pen.rod(
            Coat::Paint([0.12, 0.30, 0.08]),
            [-2.95, 0.36, -1.10],
            head,
            0.012,
            0.0,
        );
        signs::gem(
            &mut pen,
            [Coat::Amber, Coat::Sunset, Coat::Rose][i % 3],
            0.060,
            head,
        );
    }
    parts.push(pen.here());
    // The lantern: it hangs from the front bar over the crates.
    let at = [0.85, 1.98, -1.36];
    let mut cage = Pen::new();
    cage.rod(Coat::Iron, [0.0, 0.50, 0.0], [0.0, 0.17, 0.0], 0.008, 0.0);
    cage.rod(Coat::Rust, [0.0, 0.10, 0.0], [0.0, 0.18, 0.0], 0.075, 0.6);
    cage.rod(Coat::Rust, [0.0, -0.15, 0.0], [0.0, -0.09, 0.0], 0.085, 0.1);
    for a in 0..4 {
        let to = crate::catalogue::items::util::round(FRAC_PI_2 * a as f32 + 0.4, 0.078, 0.0);
        cage.rod(
            Coat::Rust,
            [to[0], -0.11, to[2]],
            [to[0] * 0.8, 0.12, to[2] * 0.8],
            0.007,
            0.0,
        );
    }
    parts.push(cage.part(at, id_quat()));
    let flame = boss([0.055, 0.095, 0.055], [8, 12], at, Coat::Opal);
    parts.push(lit(flame, Lamp::Flame { over: 1.9 }));
    parts.extend(figures::roadrunner([-1.10, 0.12, -1.98], 0.75, true));
    parts.push(drum(0.17, 0.02, 14, [-0.62, 0.130, -1.80], coats::melon()));
    parts.push(desert::drift([1.5, 0.26, 0.60], [1.6, 0.06, 2.25], 0.1));
    parts.push(desert::drift([1.0, 0.20, 0.55], [-3.0, 0.06, 1.35], 0.9));
    parts.extend(desert::set_down(
        desert::prickly_pear(1.15, desert::BLOOM),
        [-3.25, 0.12, 1.45],
    ));
    parts.extend(desert::set_down(desert::tuft(0.42, 4), [3.25, 0.10, 1.95]));
    parts.extend(desert::set_down(desert::tuft(0.34, 7), [2.95, 0.10, -1.75]));
    parts
}
