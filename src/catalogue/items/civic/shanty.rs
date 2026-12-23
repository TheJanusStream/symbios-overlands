//! Shanty - one room under a bent sheet of tin, and somebody's home (#972).
//! A prosperity-Poor scatter prop.
//!
//! Nothing in it matches and all of it is looked after: the boards are cut
//! to the roof's curve one by one, the roof is patched and weighted with
//! stones, there is a curtain for a door and a window with a sill, and what
//! grows on the sill grows in tins. At night the window and the curtain
//! glow. By the step stand a pair of big boots and a very small pair.
//!
//! The door faces the -Z render front.

use std::f32::consts::{FRAC_PI_2, TAU};

use crate::catalogue::items::solarpunk::plants::{Garden, Plant};
use crate::catalogue::items::util::{
    assemble, bind, bind_walls, boss, carried, cushion, cut_round, cylinder_tapered, disc, drum,
    firm, from_dusk, hoop, limb, plus, prim, quat_mul, quat_x, quat_y, quat_z, slab, strut, thrown,
    tipped, upright, with_cut, worn,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::{Fp, Fp3, Generator, SovereignMaterialSettings};
use crate::seeded_defaults::{ProsperityBand, ProsperityTier, ThemeArchetype};

use super::coats::{Coat, Dye, Wood};
use super::craft::{hung, tin, tin_earth};

/// Half the room's width and depth, its floor, and the height the roof
/// springs from.
const HALF: [f32; 2] = [0.90, 0.68];
const FLOOR: f32 = 0.17;
const SPRING: f32 = 1.46;
/// The roof's own radius, and how far it reaches out over the walls.
const BEND: f32 = 1.22;
const OVER: [f32; 2] = [0.10, 0.17];
/// The door and the window: from, to; and the window's height.
const DOOR: [f32; 2] = [-0.62, 0.0];
const DOOR_TOP: f32 = 1.56;
const WINDOW: [f32; 2] = [0.24, 0.70];
const WINDOW_Y: [f32; 2] = [0.86, 1.34];

pub struct Shanty;

impl CatalogueEntry for Shanty {
    fn slug(&self) -> &'static str {
        "shanty"
    }
    fn name(&self) -> &'static str {
        "Shanty"
    }
    fn description(&self) -> &'static str {
        "One kept room under bent tin: tins in flower, big boots and tiny ones by the step."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Prop
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        super::all_themes()
    }
    fn prosperity_band(&self) -> ProsperityBand {
        ProsperityBand::only(ProsperityTier::Poor)
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 1.7,
            min_spawn_dist: 20.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The underside of the roof over `x`.
fn under_roof(x: f32) -> f32 {
    let half = HALF[0] + OVER[0];
    let middle = SPRING - (BEND * BEND - half * half).sqrt();
    middle + (BEND * BEND - x * x).sqrt()
}

/// `coat` with a lamp behind it from dusk on.
fn lamplit(coat: Coat, glow: [f32; 3], strength: f32) -> SovereignMaterialSettings {
    from_dusk(SovereignMaterialSettings {
        emission_color: Fp3(glow),
        emission_strength: Fp(strength),
        ..coat.into()
    })
}

/// The gable walls, board by board under the curve, with the door and the
/// window left out of the front one; and the side walls.
fn walls() -> Vec<Generator> {
    let mut parts = Vec::new();
    let coat = |i: usize| match i % 7 {
        1 | 5 => Coat::Staves(Wood::Oak, 0.12),
        3 => Coat::Paint([0.300, 0.540, 0.510]),
        6 => Coat::Staves(Wood::New, 0.12),
        _ => Coat::Staves(Wood::Grey, 0.12),
    };
    let mut board = |i: usize, [x0, x1]: [f32; 2], [y0, y1]: [f32; 2], z: f32| {
        let thick = 0.036 + 0.006 * (i % 3) as f32;
        parts.push(firm(slab(
            [x1 - x0 - 0.006, y1 - y0, thick],
            [(x0 + x1) / 2.0, (y0 + y1) / 2.0, z],
            coat(i),
        )));
    };
    // Edges of the boards: every opening ends on one.
    let front = [
        -0.90, -0.76, DOOR[0], DOOR[1], 0.12, WINDOW[0], 0.39, 0.55, WINDOW[1], 0.90,
    ];
    let top = |x0: f32, x1: f32| under_roof(x0.abs().max(x1.abs())) - 0.004;
    for (i, pair) in front.windows(2).enumerate() {
        let [x0, x1] = [pair[0], pair[1]];
        let high = top(x0, x1);
        let z = -HALF[1];
        if x0 >= DOOR[0] && x1 <= DOOR[1] {
            board(i, [x0, x1], [DOOR_TOP, high], z);
        } else if x0 >= WINDOW[0] && x1 <= WINDOW[1] {
            board(i, [x0, x1], [FLOOR - 0.05, WINDOW_Y[0]], z);
            board(i + 2, [x0, x1], [WINDOW_Y[1], high], z);
        } else {
            board(i, [x0, x1], [FLOOR - 0.05, high], z);
        }
    }
    for k in 0..11 {
        let [x0, x1] = [k, k + 1].map(|n| (n as f32 / 11.0 - 0.5) * 2.0 * HALF[0]);
        board(k + 4, [x0, x1], [FLOOR - 0.05, top(x0, x1)], HALF[1]);
    }
    for side in [-1.0_f32, 1.0] {
        for k in 0..5 {
            let y = [FLOOR - 0.06, 0.36, 0.64, 0.93, 1.20, SPRING + 0.02];
            let coat = [
                Coat::Boards(Wood::Grey, 0.14),
                Coat::Boards(Wood::Oak, 0.14),
            ][usize::from(k == 2)];
            parts.push(firm(slab(
                [
                    0.040 + 0.005 * (k % 2) as f32,
                    y[k + 1] - y[k] - 0.007,
                    HALF[1] * 2.0 - 0.03,
                ],
                [side * (HALF[0] - 0.015), (y[k] + y[k + 1]) / 2.0, 0.0],
                coat,
            )));
        }
    }
    bind_walls(parts)
}

/// A bent sheet round the roof's own middle: `share` of it to either side of
/// the crown turned by `turn`, `long` from front to back.
fn bent(proud: f32, turns: [f32; 2], long: f32, z: f32, coat: Coat) -> Generator {
    let half = HALF[0] + OVER[0];
    let middle = SPRING - (BEND * BEND - half * half).sqrt();
    let r = BEND + 0.022 + proud;
    // The cut counts from +X; the crown is three quarters round.
    let cut = turns.map(|t| 0.75 + t / TAU);
    prim(
        with_cut(
            cylinder_tapered(r, long, 56, 0.0, coat.into()),
            cut,
            [0.0, 1.0],
            0.95_f32.min(1.0 - 0.02 / r),
        ),
        [0.0, middle, z],
        quat_x(FRAC_PI_2),
    )
}

fn roof() -> Vec<Generator> {
    let half = ((HALF[0] + OVER[0]) / BEND).asin();
    let long = (HALF[1] + OVER[1]) * 2.0;
    let mut parts = vec![
        bent(0.0, [-half, half], long, 0.0, Coat::Sheet),
        // Two patches: a painted sheet, and a piece of flat tin.
        bent(
            0.016,
            [-half * 0.94, -half * 0.20],
            long * 0.56,
            -0.28,
            Coat::Paint([0.270, 0.520, 0.560]),
        ),
        bent(
            0.013,
            [half * 0.35, half * 0.72],
            0.50,
            0.36,
            Coat::RustPlain,
        ),
    ];
    // Stones on a rope keep it down.
    for z in [-0.48, 0.42] {
        let mut path: Vec<[f32; 4]> = (0..9)
            .map(|i| {
                let x = (HALF[0] + OVER[0] + 0.02) * (i as f32 / 4.0 - 1.0);
                [x, under_roof(x.clamp(-1.0, 1.0)) + 0.046, z, 0.011]
            })
            .collect();
        for (end, side) in [(0, -1.0_f32), (path.len() + 1, 1.0)] {
            let y = SPRING - 0.34;
            path.insert(
                end.min(path.len()),
                [side * (HALF[0] + OVER[0] + 0.045), y, z, 0.011],
            );
            parts.push(boss(
                [0.080, 0.100, 0.075],
                [6, 9],
                [side * (HALF[0] + OVER[0] + 0.050), y - 0.075, z],
                Coat::PlainStone,
            ));
        }
        parts.push(limb(&path, [5, 2], Coat::Rope));
    }
    // The stove's pipe, with a hat on.
    let pipe = [0.52, 0.0, 0.34];
    parts.push(drum(
        0.052,
        0.86,
        12,
        [pipe[0], 1.98, pipe[2]],
        Coat::RustPlain,
    ));
    parts.push(hoop(
        [0.055, 0.012],
        [5, 14],
        [pipe[0], 2.10, pipe[2]],
        Coat::Iron,
    ));
    parts.push(thrown(
        &[
            (0.0, 0.0),
            (0.105, 0.0),
            (0.100, 0.016),
            (0.030, 0.070),
            (0.0, 0.075),
        ],
        14,
        [pipe[0], 2.445, pipe[2]],
        Coat::RustPlain,
    ));
    for turn in [0.4_f32, 2.5, 4.6] {
        let (s, c) = turn.sin_cos();
        parts.push(strut(
            [pipe[0] + 0.046 * c, 2.39, pipe[2] + 0.046 * s],
            [pipe[0] + 0.060 * c, 2.46, pipe[2] + 0.060 * s],
            0.010,
            4,
            Coat::Iron.into(),
        ));
    }
    parts
}

fn window() -> Vec<Generator> {
    let [x0, x1] = WINDOW;
    let [y0, y1] = WINDOW_Y;
    let (x, y) = ((x0 + x1) / 2.0, (y0 + y1) / 2.0);
    let z = -HALF[1];
    let pane = lamplit(Coat::Glaze([0.115, 0.150, 0.150]), [1.0, 0.50, 0.15], 1.5);
    let mut wood = Vec::new();
    let paint = Coat::Paint([0.62, 0.56, 0.44]);
    for side in [-1.0_f32, 1.0] {
        wood.push(slab(
            [0.050, y1 - y0 + 0.07, 0.080],
            [x + side * (x1 - x0) / 2.0, y, z - 0.004],
            paint,
        ));
        wood.push(slab(
            [x1 - x0 + 0.02, 0.048, 0.072],
            [x, y + side * (y1 - y0) / 2.0, z - 0.004],
            paint,
        ));
    }
    wood.push(slab([0.026, y1 - y0, 0.034], [x, y, z - 0.010], paint));
    wood.push(slab(
        [x1 - x0, 0.026, 0.030],
        [x, y + 0.03, z - 0.010],
        paint,
    ));
    // The sill, and two brackets.
    wood.push(slab(
        [x1 - x0 + 0.16, 0.028, 0.170],
        [x, y0 - 0.032, z - 0.105],
        Coat::Plain(Wood::New),
    ));
    for side in [-0.16, 0.16] {
        wood.push(strut(
            [x + side, y0 - 0.17, z - 0.020],
            [x + side, y0 - 0.045, z - 0.150],
            0.013,
            5,
            Coat::Plain(Wood::Oak).into(),
        ));
    }
    let mut parts = vec![prim(
        crate::catalogue::items::util::cuboid_tapered([x1 - x0, y1 - y0, 0.02], 0.0, pane),
        [x, y, z + 0.012],
        crate::catalogue::items::util::id_quat(),
    )];
    parts.extend(bind(wood));
    // Tins on the sill.
    let sill = y0 - 0.018;
    let mut bed = Garden::new(3);
    for (dx, size, coat, plant) in [
        (
            -0.175,
            [0.048, 0.110],
            Coat::Paint([0.68, 0.17, 0.10]),
            Plant::Rose(0.85),
        ),
        (0.0, [0.043, 0.085], Coat::Tin, Plant::Lavender(0.42)),
        (
            0.170,
            [0.050, 0.100],
            Coat::Paint([0.70, 0.42, 0.10]),
            Plant::Rose(0.75),
        ),
    ] {
        let foot = [x + dx, sill, z - 0.115];
        parts.extend(tin(foot, size, coat));
        bed = bed.with(
            plant,
            plus(foot, [0.0, tin_earth(size[1]), 0.0]),
            dx * 400.0 + 90.0,
        );
    }
    parts.push(bed.grown());
    parts
}

fn doorway() -> Vec<Generator> {
    let x = (DOOR[0] + DOOR[1]) / 2.0;
    let z = -HALF[1];
    let wide = DOOR[1] - DOOR[0];
    let folds = [
        0.012, -0.026, 0.020, 0.028, -0.028, -0.010, 0.030, -0.024, 0.022, 0.014, -0.030, 0.016,
    ];
    let rod = DOOR_TOP - 0.055;
    let mut parts = vec![
        // The curtain, a lamp behind it at night, and a band along its hem.
        hung(
            [wide - 0.03, rod - FLOOR - 0.025, 0.010],
            &folds,
            [0.0, 0.45],
            [x, rod, z - 0.012],
            lamplit(Coat::Washed(Dye::Madder), [0.62, 0.13, 0.035], 0.24),
        ),
        hung(
            [wide - 0.026, 0.060, 0.020],
            &folds,
            [0.0, 0.02],
            [x, FLOOR + 0.130, z - 0.012],
            Coat::Washed(Dye::Ochre),
        ),
        limb(
            &[
                [DOOR[0] - 0.04, rod, z - 0.030, 0.012],
                [DOOR[1] + 0.05, rod, z - 0.030, 0.012],
            ],
            [6, 2],
            Coat::Bronze,
        ),
    ];
    let frame = [
        slab(
            [0.060, DOOR_TOP - FLOOR + 0.05, 0.090],
            [DOOR[0] - 0.005, 0.865, z - 0.002],
            Coat::Plain(Wood::Oak),
        ),
        slab(
            [0.060, DOOR_TOP - FLOOR + 0.05, 0.090],
            [DOOR[1] + 0.005, 0.865, z - 0.002],
            Coat::Plain(Wood::Oak),
        ),
        slab(
            [wide + 0.14, 0.070, 0.100],
            [x, DOOR_TOP + 0.020, z - 0.004],
            Coat::Plain(Wood::Oak),
        ),
    ];
    parts.extend(bind(frame.into()));
    parts
}

/// One boot, `long` from heel to toe.
fn boot(at: [f32; 3], turn: f32, long: f32, coat: Coat) -> Vec<Generator> {
    let parts = vec![
        limb(
            &[
                [0.0, 0.98, 0.26, 0.215],
                [0.0, 0.62, 0.25, 0.205],
                [0.0, 0.30, 0.20, 0.200],
                [0.0, 0.20, -0.10, 0.185],
                [0.0, 0.17, -0.38, 0.165],
                [0.0, 0.16, -0.50, 0.110],
            ],
            [9, 3],
            coat,
        ),
        cushion(
            [0.185, 0.045, 0.510],
            [0.4, 0.7],
            [5, 12],
            [0.0, 0.040, -0.06],
            Coat::Dark,
        ),
        hoop([0.200, 0.050], [5, 12], [0.0, 0.985, 0.26], coat),
        drum(0.180, 0.03, 10, [0.0, 1.005, 0.26], Coat::Dark),
    ];
    carried(parts, at, quat_y(turn), long)
}

fn build_tree() -> Generator {
    let mut parts = vec![
        firm(worn(
            [HALF[0] * 2.0 + 0.10, FLOOR + 0.30, HALF[1] * 2.0 + 0.10],
            0.02,
            [0.0, (FLOOR - 0.30) / 2.0, 0.0],
            Coat::DarkStone,
        )),
        // The step.
        firm(cut_round(
            &[
                (0.0, -0.22),
                (0.36, -0.22),
                (0.375, 0.060),
                (0.345, 0.085),
                (0.0, 0.085),
            ],
            10,
            [-0.30, 0.0, -1.00],
            Coat::Stone,
        )),
    ];
    parts.extend(walls());
    parts.extend(roof());
    parts.extend(window());
    parts.extend(doorway());
    // The boots: two that work, and two that will.
    let (big, small) = (
        Coat::Paint([0.120, 0.070, 0.045]),
        Coat::Paint([0.72, 0.40, 0.065]),
    );
    parts.extend(boot([0.150, 0.0, -0.885], 0.18, 0.270, big));
    parts.extend(boot([0.265, 0.0, -0.870], -0.05, 0.270, big));
    parts.extend(boot([0.385, 0.0, -0.900], 0.30, 0.125, small));
    parts.extend(boot([0.450, 0.0, -0.885], -0.12, 0.125, small));
    // The rain barrel under the eave, and the tub on its nail.
    let barrel = [1.13, 0.0, -0.30];
    parts.push(firm(cut_round(
        &[
            (0.0, -0.18),
            (0.165, -0.18),
            (0.195, 0.10),
            (0.205, 0.28),
            (0.190, 0.52),
            (0.178, 0.62),
            (0.155, 0.62),
            (0.155, 0.55),
            (0.0, 0.55),
        ],
        16,
        barrel,
        Coat::Staves(Wood::Oak, 0.08),
    )));
    parts.push(drum(
        0.160,
        0.02,
        14,
        plus(barrel, [0.0, 0.565, 0.0]),
        Coat::Water,
    ));
    for (y, r) in [(0.13, 0.200), (0.48, 0.196)] {
        parts.push(hoop(
            [r, 0.010],
            [4, 18],
            plus(barrel, [0.0, y, 0.0]),
            Coat::Iron,
        ));
    }
    let tub = vec![
        disc(0.225, 0.075, 22, [0.0; 3], Coat::Tin),
        tipped(
            hoop([0.222, 0.014], [5, 22], [0.0, 0.0, 0.030], Coat::Tin),
            upright(),
        ),
        boss([0.030, 0.012, 0.016], [4, 8], [0.0, 0.232, 0.0], Coat::Iron),
    ];
    parts.extend(carried(
        tub,
        [-HALF[0] - 0.052, 1.04, 0.10],
        quat_mul(quat_y(FRAC_PI_2), quat_z(0.1)),
        1.0,
    ));
    assemble(parts)
}
