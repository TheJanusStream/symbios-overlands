//! Tractor - a Rural/Farmland prop (#972). A small red farm tractor of the
//! kind that is handed down: a long rounded hood over an open four-cylinder
//! engine, a barred grille, mudguards arched over lugged tyres, a sprung pan
//! seat with a patchwork cushion. Somebody painted a star on each of its
//! yellow wheels. A crate of pumpkins rides on the carrier, and a hen on
//! that.
//!
//! It is drawn with its nose to -Z and set down with its nose to `+X`: the
//! broadside is what reads. Its engine ticks over ([`fx::engine_idle`]).

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use crate::catalogue::items::solarpunk::plants::{Garden, Plant};
use crate::catalogue::items::util::{
    bind, bind_walls, boss, carried, cushion, cut_round, drum, firm, hoop, id_quat, limb, nest,
    quat_x, quat_y, quat_z, slab, tipped, worn,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::beasts::hen;
use super::carpentry::{rod, stood};
use super::coats::Coat;
use super::fx;
use super::quilts::{Block, Hex};

pub struct Tractor;

impl CatalogueEntry for Tractor {
    fn slug(&self) -> &'static str {
        "tractor"
    }
    fn name(&self) -> &'static str {
        "Tractor"
    }
    fn description(&self) -> &'static str {
        "Little red tractor with yellow wheels, a star painted on each, and the day's pumpkins on its carrier."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Prop
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::RuralFarmland]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::FARM_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 1.6,
            min_spawn_dist: 20.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The rear wheels: where their axle lies, how large, how wide, how far out.
const REAR: [f32; 3] = [0.0, 0.76, 0.78];
const REAR_WIDE: f32 = 0.36;
const REAR_OUT: f32 = 0.72;
/// The front ones.
const FORE: [f32; 3] = [0.0, 0.37, -1.10];
const FORE_WIDE: f32 = 0.19;
const FORE_OUT: f32 = 0.52;

/// A tyre round the X axis with its middle on the origin, `lugs` pairs of
/// them set in arrows round its tread.
fn tyre(radius: f32, wide: f32, lugs: usize) -> Vec<Generator> {
    let [r, h] = [radius, wide / 2.0];
    let wall = [
        (r * 0.64, -h * 0.72),
        (r * 0.70, -h * 0.98),
        (r * 0.90, -h),
        (r * 0.955, -h * 0.80),
        (r * 0.965, 0.0),
        (r * 0.955, h * 0.80),
        (r * 0.90, h),
        (r * 0.70, h * 0.98),
        (r * 0.64, h * 0.72),
    ];
    let mut parts = vec![firm(tipped(
        cut_round(&wall, 28, [0.0; 3], Coat::Rubber),
        quat_z(FRAC_PI_2),
    ))];
    let mut tread = Vec::new();
    for i in 0..lugs {
        for (e, shift) in [(-1.0f32, 0.0), (1.0, 0.5)] {
            let turn = TAU * (i as f32 + shift) / lugs as f32;
            let lug = tipped(
                slab(
                    [wide * 0.54, r * 0.065, r * 0.060],
                    [e * wide * 0.235, r * 0.970, 0.0],
                    Coat::Rubber,
                ),
                quat_y(e * 0.55),
            );
            tread.extend(carried(vec![lug], [0.0; 3], quat_x(turn), 1.0));
        }
    }
    parts.extend(bind(tread));
    parts
}

/// A wheel whose outer side looks to -X, or to +X for `side` 1: the tyre and
/// a dished rim with a star painted on it.
fn wheel(at: [f32; 3], radius: f32, wide: f32, side: f32, lugs: usize) -> Vec<Generator> {
    let mut parts = tyre(radius, wide, lugs);
    let r = radius * 0.66;
    let mut rim = Hex::Rosette.sign(
        r * 0.90,
        [0.0, 0.0, -wide * 0.30],
        [Coat::Milk, Coat::Gold],
        [Coat::Red, Coat::Indigo, Coat::Milk],
    );
    rim.push(rod(
        [0.0, 0.0, wide * 0.42],
        [0.0, 0.0, -wide * 0.28],
        [r; 2],
        Coat::Gold,
    ));
    rim.push(rod(
        [0.0, 0.0, -wide * 0.30],
        [0.0, 0.0, -wide * 0.62],
        [r * 0.20, r * 0.14],
        Coat::Gold,
    ));
    parts.extend(bind(stood(
        rim,
        [0.0; 3],
        if side < 0.0 { 90.0 } else { -90.0 },
    )));
    carried(parts, at, id_quat(), 1.0)
}

/// The mudguard over a rear wheel: a band of sheet bent over it, its outer
/// edge turned down.
fn mudguard(side: f32) -> Vec<Generator> {
    const STEPS: usize = 9;
    const REACH: f32 = 0.875;
    let on = |i: f32| {
        // From behind the wheel over its top to the footplate.
        let turn = -0.35 + (PI + 0.05) * i / STEPS as f32;
        [REAR[1] + REACH * turn.sin(), REAR[2] + REACH * turn.cos()]
    };
    let mut parts = Vec::new();
    for i in 0..STEPS {
        let [a, b] = [on(i as f32), on(i as f32 + 1.0)];
        let [dy, dz] = [b[0] - a[0], b[1] - a[1]];
        let mid = [
            side * (REAR_OUT + 0.01),
            (a[0] + b[0]) / 2.0,
            (a[1] + b[1]) / 2.0,
        ];
        let turn = quat_x(-dy.atan2(dz));
        let long = dy.hypot(dz) + 0.022;
        parts.push(firm(tipped(
            slab([0.46, 0.030, long], mid, Coat::Red),
            turn,
        )));
        // Neighbours lap, so every second one stands a hair further out.
        let edge = [
            mid[0] + side * (0.235 + 0.003 * (i % 2) as f32),
            mid[1],
            mid[2],
        ];
        parts.push(tipped(slab([0.026, 0.085, long], edge, Coat::Milk), turn));
    }
    bind_walls(parts)
}

/// Hood, engine, grille and everything that hangs on them.
fn engine() -> Vec<Generator> {
    let mut parts = vec![
        // The hood: long and round-shouldered.
        firm(worn(
            [0.50, 0.36, 1.30],
            0.13,
            [0.0, 1.17, -0.56],
            Coat::Red,
        )),
        cushion(
            [0.255, 0.21, 0.28],
            [0.5, 0.7],
            [10, 18],
            [0.0, 1.17, 0.10],
            Coat::Red,
        ),
        firm(worn(
            [0.36, 0.38, 0.96],
            0.03,
            [0.0, 0.80, -0.50],
            Coat::Iron,
        )),
        // The grille's shell.
        worn([0.54, 0.74, 0.13], 0.05, [0.0, 0.99, -1.205], Coat::Milk),
        worn([0.44, 0.60, 0.10], 0.04, [0.0, 0.99, -1.232], Coat::Dark),
        // The exhaust: up from the manifold through the hood.
        limb(
            &[
                [-0.245, 0.93, -0.30, 0.036],
                [-0.300, 0.97, -0.40, 0.036],
                [-0.300, 1.10, -0.44, 0.036],
                [-0.300, 1.42, -0.44, 0.036],
            ],
            [10, 2],
            Coat::Rust,
        ),
        limb(
            &[[-0.300, 1.38, -0.44, 0.058], [-0.300, 1.74, -0.44, 0.058]],
            [12, 2],
            Coat::Iron,
        ),
        limb(
            &[
                [-0.300, 1.72, -0.44, 0.034],
                [-0.300, 1.90, -0.44, 0.034],
                [-0.300, 1.97, -0.40, 0.036],
                [-0.300, 1.99, -0.33, 0.040],
            ],
            [10, 2],
            Coat::Iron,
        ),
        // The air cleaner's glass.
        drum(0.050, 0.10, 12, [0.17, 1.43, -0.62], Coat::Jar),
        boss(
            [0.060, 0.036, 0.060],
            [6, 12],
            [0.17, 1.49, -0.62],
            Coat::Iron,
        ),
    ];
    let mut small = vec![
        rod(
            [0.17, 1.30, -0.62],
            [0.17, 1.40, -0.62],
            [0.026; 2],
            Coat::Iron,
        ),
        slab([0.514, 0.035, 1.12], [0.0, 1.115, -0.56], Coat::Gold),
        slab([0.10, 0.028, 0.10], [0.0, 1.355, -1.00], Coat::Gold),
        // The front axle, its pivot, the crank.
        rod(
            [-FORE_OUT, FORE[1], FORE[2]],
            [FORE_OUT, FORE[1], FORE[2]],
            [0.045; 2],
            Coat::Red,
        ),
        rod(
            [0.0, FORE[1], FORE[2]],
            [0.0, 0.76, FORE[2] + 0.06],
            [0.075; 2],
            Coat::Iron,
        ),
        rod(
            [0.0, 0.72, -1.22],
            [0.0, 0.72, -1.36],
            [0.022; 2],
            Coat::Iron,
        ),
        rod(
            [0.0, 0.72, -1.35],
            [0.13, 0.66, -1.35],
            [0.014; 2],
            Coat::Iron,
        ),
        rod(
            [0.13, 0.66, -1.35],
            [0.13, 0.66, -1.45],
            [0.018; 2],
            Coat::Oak,
        ),
        // The steering's long rod.
        rod(
            [0.15, 0.86, 0.22],
            [0.36, 0.46, -1.00],
            [0.018; 2],
            Coat::Iron,
        ),
    ];
    for i in 0..5 {
        let x = -0.16 + 0.08 * i as f32;
        small.push(slab([0.026, 0.56, 0.030], [x, 0.99, -1.285], Coat::Milk));
    }
    // Four cylinders: a pot, a plug and a pipe each.
    for i in 0..4 {
        let z = -0.84 + 0.22 * i as f32;
        small.push(rod(
            [-0.15, 0.93, z],
            [-0.245, 0.93, z],
            [0.036, 0.030],
            Coat::Rust,
        ));
        small.push(rod(
            [0.16, 0.86, z],
            [0.235, 0.88, z],
            [0.034, 0.026],
            Coat::Zinc,
        ));
        small.push(rod(
            [0.10, 0.74, z],
            [0.205, 0.74, z],
            [0.060; 2],
            Coat::Red,
        ));
        small.push(rod(
            [-0.10, 0.74, z],
            [-0.205, 0.74, z],
            [0.060; 2],
            Coat::Red,
        ));
        small.push(rod(
            [0.23, 0.88, z],
            [0.20, 0.965, -0.51],
            [0.008; 2],
            Coat::Dark,
        ));
    }
    small.push(rod(
        [-0.245, 0.93, -0.90],
        [-0.245, 0.93, -0.12],
        [0.036; 2],
        Coat::Rust,
    ));
    for e in [-1.0f32, 1.0] {
        let at = |z: f32| [e * 0.345, 1.16, z];
        small.push(rod(
            [e * 0.22, 1.10, -1.12],
            [e * 0.345, 1.13, -1.12],
            [0.018; 2],
            Coat::Iron,
        ));
        parts.push(tipped(
            cut_round(
                &[
                    (0.0, 0.0),
                    (0.045, 0.01),
                    (0.090, 0.10),
                    (0.100, 0.14),
                    (0.085, 0.14),
                    (0.0, 0.125),
                ],
                14,
                at(-1.06),
                Coat::Red,
            ),
            quat_x(-FRAC_PI_2),
        ));
        small.push(rod(at(-1.17), at(-1.196), [0.084, 0.070], Coat::Jar));
    }
    parts.extend(bind(small));
    parts
}

/// Where the driver sits: gearbox, pan seat, wheel, pedals.
fn stand() -> Vec<Generator> {
    let mut parts = vec![
        firm(worn(
            [0.34, 0.40, 0.90],
            0.06,
            [0.0, 0.80, 0.42],
            Coat::Iron,
        )),
        boss(
            [0.27, 0.27, 0.27],
            [10, 16],
            [0.0, 0.78, REAR[2]],
            Coat::Iron,
        ),
        limb(
            &[
                [0.0, 0.92, 0.98, 0.030],
                [0.0, 1.02, 1.06, 0.028],
                [0.0, 1.16, 1.00, 0.026],
                [0.0, 1.22, 0.86, 0.024],
            ],
            [8, 2],
            Coat::Iron,
        ),
        // The seat: a pan with a raised rim, a cushion somebody sewed.
        cut_round(
            &[
                (0.0, 0.02),
                (0.17, 0.0),
                (0.235, 0.055),
                (0.225, 0.075),
                (0.16, 0.035),
                (0.0, 0.045),
            ],
            18,
            [0.0, 1.21, 0.82],
            Coat::Red,
        ),
        tipped(
            cushion(
                [0.225, 0.13, 0.035],
                [0.6, 0.9],
                [8, 14],
                [0.0, 1.36, 1.035],
                Coat::Red,
            ),
            quat_x(0.22),
        ),
        worn([0.30, 0.06, 0.30], 0.025, [0.0, 1.265, 0.80], Coat::Linen),
    ];
    parts.extend(bind(carried(
        Block::Pinwheel.sewn(0.14, [Coat::Red, Coat::Indigo, Coat::Gold]),
        [0.0, 1.297, 0.80],
        quat_x(FRAC_PI_2),
        1.0,
    )));
    // The steering wheel looks along its column, at the driver.
    let [foot, hub] = [[0.0, 1.16, 0.18], [0.0, 1.50, 0.42]];
    let along = crate::catalogue::items::util::up_along([0.0, hub[1] - foot[1], hub[2] - foot[2]]);
    parts.push(tipped(hoop([0.185, 0.015], [8, 24], hub, Coat::Oak), along));
    let mut small = vec![
        rod(foot, hub, [0.026, 0.020], Coat::Iron),
        slab([1.10, 0.04, 0.46], [0.0, 0.60, 0.34], Coat::Grey),
        rod(
            [-REAR_OUT, REAR[1], REAR[2]],
            [REAR_OUT, REAR[1], REAR[2]],
            [0.105; 2],
            Coat::Iron,
        ),
        rod(
            [0.10, 1.00, 0.36],
            [0.14, 1.34, 0.48],
            [0.014; 2],
            Coat::Iron,
        ),
        rod(
            [0.14, 1.33, 0.48],
            [0.143, 1.375, 0.485],
            [0.026; 2],
            Coat::Red,
        ),
    ];
    small.extend(carried(
        [0.0, TAU / 3.0, 2.0 * TAU / 3.0]
            .map(|turn: f32| {
                rod(
                    [0.0; 3],
                    [0.18 * turn.sin(), 0.0, 0.18 * turn.cos()],
                    [0.012; 2],
                    Coat::Iron,
                )
            })
            .to_vec(),
        hub,
        along,
        1.0,
    ));
    for e in [-1.0f32, 1.0] {
        small.push(slab([0.08, 0.02, 0.11], [e * 0.27, 0.70, 0.20], Coat::Iron));
        small.push(rod(
            [e * 0.27, 0.70, 0.22],
            [e * 0.17, 0.78, 0.34],
            [0.014; 2],
            Coat::Iron,
        ));
    }
    parts.extend(bind(small));
    parts
}

/// The carrier behind: a slatted shelf, a crate, a churn's worth of harvest.
fn carrier() -> Vec<Generator> {
    let mut parts = vec![
        slab([0.10, 0.10, 0.86], [0.0, 0.52, 1.30], Coat::Iron),
        slab([0.98, 0.05, 0.10], [0.0, 0.73, 1.28], Coat::Iron),
    ];
    for i in 0..4 {
        parts.push(slab(
            [1.06, 0.035, 0.125],
            [0.0, 0.770, 1.34 + 0.150 * i as f32],
            Coat::Grey,
        ));
    }
    for e in [-1.0f32, 1.0] {
        parts.push(rod(
            [e * 0.40, 0.76, 1.80],
            [e * 0.10, 0.50, 1.05],
            [0.022; 2],
            Coat::Iron,
        ));
        parts.push(slab(
            [0.05, 0.05, 0.62],
            [e * 0.40, 0.735, 1.55],
            Coat::Iron,
        ));
        parts.push(slab(
            [0.64, 0.10, 0.030],
            [0.0, 0.86, 1.56 + e * 0.215],
            Coat::Gold,
        ));
        parts.push(slab(
            [0.64, 0.10, 0.030],
            [0.0, 0.98, 1.56 + e * 0.215],
            Coat::Gold,
        ));
        parts.push(slab(
            [0.030, 0.10, 0.42],
            [e * 0.322, 0.86, 1.56],
            Coat::Gold,
        ));
        parts.push(slab(
            [0.030, 0.10, 0.42],
            [e * 0.322, 0.98, 1.56],
            Coat::Gold,
        ));
        for f in [-1.0f32, 1.0] {
            parts.push(slab(
                [0.045, 0.26, 0.045],
                [e * 0.292, 0.915, 1.56 + f * 0.182],
                Coat::Grey,
            ));
        }
    }
    let mut parts = bind(parts);
    parts.extend(carried(hen(false), [0.30, 1.03, 1.70], quat_y(-0.8), 0.92));
    let bed = Garden::new(0x7AC7)
        .sides(8)
        .with(Plant::Gourd(0.33), [-0.13, 0.83, 1.50], 0.0)
        .with(Plant::Gourd(0.27), [0.15, 0.84, 1.49], 90.0)
        .with(Plant::Gourd(0.25), [0.12, 0.93, 1.66], 200.0)
        .with(Plant::Gourd(0.24), [-0.12, 1.00, 1.66], 200.0)
        .with(Plant::Wheat(0.44), [-0.26, 0.92, 1.70], 20.0);
    parts.push(bed.grown());
    parts
}

fn build_tree() -> Generator {
    let mut parts = Vec::new();
    for e in [-1.0f32, 1.0] {
        parts.extend(wheel(
            [e * REAR_OUT, REAR[1], REAR[2]],
            REAR[1],
            REAR_WIDE,
            e,
            14,
        ));
        parts.extend(wheel(
            [e * FORE_OUT, FORE[1], FORE[2]],
            FORE[1],
            FORE_WIDE,
            e,
            0,
        ));
        parts.extend(mudguard(e));
    }
    parts.extend(engine());
    parts.extend(stand());
    parts.extend(carrier());
    let parts = carried(parts, [0.35, 0.0, 0.0], quat_y(-FRAC_PI_2), 1.0);
    // What carries it all: the frame under the engine, its engine's voice.
    let mut root = firm(slab([2.10, 0.16, 0.30], [0.72, 0.58, 0.0], Coat::Iron));
    root.audio = fx::engine_idle();
    nest(root, bind(parts))
}
