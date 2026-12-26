//! Tinkerer's shack - the landmark of the poor end of a Steampunk town
//! (#972): half a great boiler turned over for a roof, a front of deal with a
//! salvaged tower clock for a window, an awning of old balloon silk over the
//! workbench - and on the roof, on its launching rail, the flying machine that
//! is nearly finished. Its wings already beat.

use std::f32::consts::{FRAC_PI_2, PI};

use crate::catalogue::items::util::{
    bind, bind_walls, block, drum, firm, footing, id_quat, limb, nest, plus, quat_mul, quat_x,
    quat_y, quat_z, slab, thrown, turned, with_cut,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::{Fp, Generator, Spin, SpinTerm};
use crate::seeded::ThemeArchetype;

use super::coats::Coat;
use super::fittings::{dial, handwheel};
use super::flora::{curl, lily};
use super::fx;
use super::gears::{Run, Wheel};
use crate::catalogue::items::steampunk::coats::Wrought;
use crate::making::wrought::{P, arc};

pub struct TinkerersShack;

impl CatalogueEntry for TinkerersShack {
    fn slug(&self) -> &'static str {
        "tinkerers_shack"
    }
    fn name(&self) -> &'static str {
        "Tinkerer's Shack"
    }
    fn description(&self) -> &'static str {
        "Hut under half a copper boiler, a clock for its window, a flying machine on its roof."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Landmark
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Steampunk]
    }
    fn prosperity_band(&self) -> crate::seeded::ProsperityBand {
        super::STEAM_POOR
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 7.0,
            min_spawn_dist: 36.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The half boiler: its radius, half its length, and where it lies on its
/// low walls.
const R: f32 = 2.35;
const LONG: f32 = 2.3;
const SILL: f32 = 0.95;
const FLOOR: f32 = 0.28;

fn build_tree() -> Generator {
    let mut parts = hut();
    parts.extend(awning());
    parts.extend(flyer());
    let mut smoke = fx::furnace_smoke([1.42, SILL + 3.5, 1.35], 0x500F_5AC4);
    smoke.audio = fx::stove_roar();
    parts.push(smoke);
    let floor = firm(slab(
        [8.0, FLOOR, 6.0],
        [-0.9, FLOOR / 2.0, -0.2],
        Coat::Setts,
    ));
    let mut root = nest(floor, bind(parts));
    crate::catalogue::items::util::attach(&mut root, footing(7.9, 5.9, [-0.9, -0.2], 7.0));
    root
}

fn hut() -> Vec<Generator> {
    // Half a drum on its side: its cut face is down.
    let mut shell = drum(R, 2.0 * LONG, 28, [0.0, SILL, 0.0], Coat::OldPlate);
    shell.kind = with_cut(shell.kind, [0.0, 0.5], [0.0, 1.0], 0.0);
    shell.transform.rotation = quat_mul(quat_x(-FRAC_PI_2), id_quat());
    let mut parts = vec![firm(shell)];
    let mut walls = vec![
        firm(block(
            [2.0 * R, SILL - FLOOR + 0.04, 2.0 * LONG - 0.10],
            [0.0, (SILL + FLOOR) / 2.0, 0.0],
            Coat::Oxblood,
        )),
        firm(block(
            [2.0 * R + 0.14, 0.12, 2.0 * LONG + 0.10],
            [0.0, SILL - 0.02, 0.0],
            Coat::Walnut,
        )),
    ];
    // The step.
    walls.push(firm(block(
        [1.5, 0.16, 0.62],
        [-0.95, FLOOR + 0.08, -LONG - 0.34],
        Coat::Stone,
    )));
    parts.extend(bind_walls(walls));
    // Its front and its back, of deal, a hand inside the shell's end.
    let mut front = Wrought::new();
    let gable = arc([0.0, SILL], R - 0.09, [0.0, PI], 17);
    let mut boards = Wrought::new();
    boards.sheet(Coat::Deal(0.17), &gable, 0.0);
    for z in [-1.0, 1.0] {
        front.set(&boards, [0.0, 0.0, z * (LONG + 0.04)], id_quat());
    }
    let hoop = arc([0.0, SILL], R + 0.03, [-0.02, PI + 0.02], 17);
    for (z, coat, wide) in [
        (-LONG - 0.02, Coat::OldBrass, 0.14),
        (-LONG * 0.36, Coat::Rust, 0.10),
        (LONG * 0.36, Coat::Rust, 0.10),
        (LONG + 0.02, Coat::OldBrass, 0.14),
    ] {
        front.strap(coat, &hoop, [wide; 2], 0.18, z);
    }
    front.block(
        Coat::Walnut,
        [2.0 * R - 0.2, 0.12, 0.10],
        [0.0, SILL + 0.10, -LONG - 0.06],
    );
    // The door: planks, a bull's eye, a curl for a handle.
    let door = [-0.95, FLOOR + 0.16, -LONG - 0.09];
    front.block(
        Coat::Walnut,
        [1.18, 2.16, 0.10],
        plus(door, [0.0, 1.08, 0.02]),
    );
    front.block(
        Coat::Boards(0.14),
        [0.98, 2.02, 0.12],
        plus(door, [0.0, 1.02, -0.01]),
    );
    for y in [0.45, 1.70] {
        front.block(
            Coat::OldBrass,
            [0.92, 0.07, 0.18],
            plus(door, [0.0, y, 0.0]),
        );
    }
    front.coin(Coat::OldBrass, [0.22, 0.20], plus(door, [0.0, 1.30, 0.0]));
    front.coin(Coat::Room, [0.155, 0.23], plus(door, [0.0, 1.30, 0.0]));
    front.set(
        &curl(Coat::OldBrass, 0.30, 0.022),
        plus(door, [-0.40, 0.92, -0.10]),
        id_quat(),
    );
    // Three portholes in the back, no two from one ship, and the ladder to
    // what stands on the roof.
    for (x, y, r, glass) in [
        (-0.98, 0.92, 0.36, Coat::Room),
        (-0.10, 1.28, 0.46, Coat::Sea),
        (0.86, 0.98, 0.30, Coat::Room),
    ] {
        let at = [x, SILL + y, LONG + 0.03];
        front.coin(Coat::OldBrass, [r, 0.20], at);
        front.coin(glass, [r * 0.76, 0.25], at);
        for (turn, deep) in [(0.4, 0.30), (0.4 + FRAC_PI_2, 0.292)] {
            front.block_turned(Coat::Rust, [r * 1.6, 0.035, deep], at, quat_z(turn));
        }
    }
    let rail = |x: f32, k: f32| {
        [
            x,
            FLOOR + (SILL + R + 0.35 - FLOOR) * k,
            LONG + 0.42 - 0.35 * k,
        ]
    };
    for x in [1.12, 1.60] {
        front.rod(Coat::Deal(0.1), rail(x, 0.0), rail(x, 1.0), 0.035, 0.0);
    }
    // Two hooks hold it to the shell.
    for (x, k) in [(1.12, 0.80), (1.60, 0.67)] {
        let [_, y, z] = rail(x, k);
        front.rod(Coat::Rust, [x, y, z], [x, y - 0.03, LONG - 0.1], 0.018, 0.0);
    }
    for i in 1..9 {
        let k = i as f32 / 9.0;
        front.rod(Coat::Deal(0.1), rail(1.08, k), rail(1.64, k), 0.024, 0.0);
    }
    parts.push(front.here());
    // The clock that is its window, still going.
    parts.extend(dial(
        [0.88, SILL + 1.02, -LONG - 0.03],
        0.70,
        id_quat(),
        None,
    ));
    // The stovepipe.
    parts.push(limb(
        &[
            [1.55, SILL + 1.40, 1.30, 0.15],
            [1.60, SILL + 2.30, 1.30, 0.15],
            [1.40, SILL + 2.72, 1.34, 0.145],
            [1.42, SILL + 3.35, 1.35, 0.14],
        ],
        [9, 3],
        Coat::Rust,
    ));
    let mut hat = Wrought::new();
    hat.drum(
        Coat::OldBrass,
        [0.185, 0.09],
        [1.58, SILL + 2.15, 1.30],
        id_quat(),
        0.0,
    );
    hat.drum(
        Coat::OldBrass,
        [0.175, 0.09],
        [1.42, SILL + 3.32, 1.35],
        id_quat(),
        0.0,
    );
    parts.push(hat.here());
    // What leans on the other wall: a wheel kept for later, and a barrel.
    let what = Wheel {
        thick: 0.13,
        arms: 5,
        coats: [Coat::OldBrass, Coat::Rust, Coat::Rust],
    };
    let stands = quat_mul(quat_y(-FRAC_PI_2), quat_x(0.24));
    let up = turned(stands, [0.0, 0.052 * 12.9, 0.0]);
    let foot = [R + 0.42, FLOOR, 0.35];
    parts.push(what.drawn(24, 0.052).part(plus(foot, up), stands));
    parts.push(firm(thrown(
        &[
            (0.30, 0.0),
            (0.38, 0.25),
            (0.40, 0.45),
            (0.38, 0.65),
            (0.31, 0.90),
            (0.27, 0.90),
            (0.27, 0.78),
            (0.0, 0.78),
        ],
        14,
        [R + 0.40, FLOOR, -1.45],
        Coat::Boards(0.09),
    )));
    let mut bands = Wrought::new();
    for y in [0.20, 0.70] {
        bands.drum(
            Coat::Rust,
            [0.395, 0.05],
            [R + 0.40, FLOOR + y, -1.45],
            id_quat(),
            0.0,
        );
    }
    parts.push(bands.here());
    parts
}

/// The awning over the bench on the hut's left, and what is on the bench.
fn awning() -> Vec<Generator> {
    let mut parts = Vec::new();
    let mut cloth = Wrought::new();
    // Stripes of silk that sag between the wall and the pole.
    let line: [[f32; 2]; 5] = [
        [-1.75, SILL + 1.72],
        [-2.55, SILL + 1.35],
        [-3.35, SILL + 1.12],
        [-4.10, SILL + 1.04],
        [-4.42, SILL + 0.78],
    ];
    const STRIPES: usize = 7;
    let wide = 3.7 / STRIPES as f32;
    for i in 0..STRIPES {
        let coat = [Coat::RedSilk, Coat::Silk][i % 2];
        let mut stripe = Wrought::new();
        for (k, pair) in line.windows(2).enumerate() {
            let [a, b] = [pair[0], pair[1]];
            let run = [b[0] - a[0], b[1] - a[1]];
            let long = run[0].hypot(run[1]);
            // Its last fall ends in a tongue.
            let mut cut: Vec<P> = vec![[-wide / 2.0, 0.0], [wide / 2.0, 0.0], [wide / 2.0, long]];
            if k == 3 {
                cut.extend([[wide * 0.28, long + 0.13], [-wide * 0.28, long + 0.13]]);
            }
            cut.push([-wide / 2.0, long]);
            let turn = quat_mul(quat_z(-run[0].atan2(run[1])), quat_y(FRAC_PI_2));
            stripe.sheet_turned(coat, &cut, [a[0], a[1], 0.0], turn);
        }
        cloth.set(&stripe, [0.0, 0.0, -2.05 + wide * i as f32], id_quat());
    }
    cloth.sheet_turned(
        Coat::Canvas,
        &[[-0.2, 0.0], [0.17, 0.03], [0.2, 0.38], [-0.18, 0.36]],
        [-2.70, SILL + 1.32, -0.62],
        quat_mul(quat_z(1.28), quat_y(FRAC_PI_2)),
    );
    // Poles that were pipes and an oar.
    for (z, coat, lean) in [(-2.15, Coat::Copper, 0.05), (1.42, Coat::Walnut, -0.04)] {
        cloth.rod(
            coat,
            [-4.16 + lean, FLOOR, z],
            [-4.10, SILL + 1.10, z],
            0.05,
            0.1,
        );
        cloth.drum(
            Coat::OldBrass,
            [0.08, 0.10],
            [-4.10, SILL + 1.08, z],
            id_quat(),
            0.0,
        );
    }
    cloth.rod(
        Coat::Walnut,
        [-4.10, SILL + 1.02, -2.35],
        [-4.10, SILL + 1.02, 1.62],
        0.045,
        0.0,
    );
    // A rafter to hang the lamp from.
    cloth.rod(
        Coat::Walnut,
        [-4.10, SILL + 1.02, -0.60],
        [-2.05, SILL + 1.02, -0.60],
        0.030,
        0.0,
    );
    // The bench.
    for x in [-3.75, -2.75] {
        for z in [-1.05, 0.85] {
            cloth.block(Coat::Walnut, [0.10, 0.80, 0.10], [x, FLOOR + 0.40, z]);
        }
    }
    let top = FLOOR + 0.90;
    cloth.block(
        Coat::Walnut,
        [1.05, 0.10, 2.10],
        [-3.25, FLOOR + 0.24, -0.10],
    );
    // A vice, a tray of small wheels.
    cloth.block(Coat::Iron, [0.16, 0.20, 0.20], [-3.62, top + 0.10, -0.92]);
    cloth.block(Coat::Iron, [0.10, 0.14, 0.34], [-3.62, top + 0.26, -0.92]);
    cloth.rod(
        Coat::Steel,
        [-3.86, top + 0.12, -0.92],
        [-3.46, top + 0.12, -0.92],
        0.018,
        0.0,
    );
    parts.push(cloth.here());
    parts.push(firm(slab(
        [1.20, 0.10, 2.30],
        [-3.25, FLOOR + 0.85, -0.10],
        Coat::Deal(0.15),
    )));
    // The movement on its stand, running.
    let first = Run::new([-0.15, top + 0.30], 24, 0.020, 10.0);
    let second = first.meshed(12, 0.55);
    let third = second.shaft(20, 0.018);
    let fourth = third.meshed(16, 2.6);
    let what = |arms: usize, coats: [Coat; 3]| Wheel {
        thick: 0.035,
        arms,
        coats,
    };
    let old = [Coat::OldBrass, Coat::Rust, Coat::Steel];
    let new = [Coat::Brass, Coat::Garnet, Coat::Steel];
    let look = quat_y(FRAC_PI_2);
    // The train looks to the bench's outer side.
    let before = |run: &Run, x: f32| [-3.30 + x, run.at[1], -run.at[0] - 0.05];
    let mut pins = Wrought::new();
    for (run, x, what) in [
        (first, 0.0, what(5, new)),
        (second, 0.0, what(0, old)),
        (third, -0.06, what(4, old)),
        (fourth, -0.06, what(0, new)),
    ] {
        parts.push(what.turned_on(&run, before(&run, x), look));
    }
    // A pin to a shaft: the second wheel and the third share one.
    for (run, x) in [(first, 0.0), (third, -0.06), (fourth, -0.06)] {
        let at = before(&run, x);
        pins.rod(
            Coat::Steel,
            plus(at, [-0.05, 0.0, 0.0]),
            [-3.12, at[1], at[2]],
            0.012,
            0.0,
        );
    }
    pins.block(Coat::Walnut, [0.05, 0.74, 0.60], [-3.12, top + 0.36, -0.08]);
    pins.set(
        &handwheel(Coat::OldBrass, 0.11),
        [-3.20, top + 0.03, 0.72],
        quat_x(FRAC_PI_2),
    );
    parts.push(pins.here());
    parts.extend(lily([-3.55, SILL + 0.96, -0.60], 0.34, Coat::Amber, None));
    parts
}

/// The flying machine on its rail: a wicker boat, two beating wings of old
/// silk, a tail that is a fan, and the key that winds it.
fn flyer() -> Vec<Generator> {
    let deck = SILL + R;
    let mut rail = Wrought::new();
    // The rail rises to the front, on two trestles.
    let tilt = 0.16;
    let level = |z: f32| deck + 0.42 - z * tilt;
    for x in [-0.22, 0.22] {
        rail.block_turned(
            Coat::Walnut,
            [0.09, 0.11, 4.3],
            [x, level(-0.35), -0.35],
            quat_x(tilt),
        );
    }
    for z in [-1.75, 0.1, 1.6] {
        rail.block(Coat::Walnut, [0.62, 0.09, 0.12], [0.0, level(z) - 0.09, z]);
        for x in [-0.26, 0.26] {
            rail.block(
                Coat::Walnut,
                [0.08, level(z) - deck + 0.10, 0.08],
                [x, (level(z) + deck) / 2.0 - 0.07, z],
            );
        }
    }
    let at = |y: f32, z: f32| [0.0, level(z) + y, z];
    let mut parts = vec![limb(
        &[
            [0.0, level(-2.35) + 0.46, -2.35, 0.03],
            [0.0, level(-2.0) + 0.38, -2.0, 0.17],
            [0.0, level(-1.3) + 0.34, -1.3, 0.29],
            [0.0, level(-0.3) + 0.34, -0.3, 0.30],
            [0.0, level(0.7) + 0.40, 0.7, 0.17],
            [0.0, level(1.7) + 0.52, 1.7, 0.06],
        ],
        [10, 3],
        Coat::Boards(0.06),
    )];
    for (z, r) in [(-1.55, 0.285), (-0.75, 0.325), (0.10, 0.275)] {
        rail.drum(
            Coat::OldBrass,
            [r, 0.05],
            at(0.35, z),
            quat_x(FRAC_PI_2 + tilt),
            0.0,
        );
    }
    // The seat's back, the windscreen, the mainspring's key.
    rail.block(Coat::Walnut, [0.34, 0.40, 0.06], at(0.80, 0.18));
    let glass = arc([0.0, 0.0], 0.24, [0.0, PI], 7);
    let mut screen = Wrought::new();
    screen.sheet(Coat::Sea, &glass, 0.0);
    screen.strap(Coat::OldBrass, &glass, [0.03; 2], 0.03, 0.0);
    rail.set(&screen, at(0.60, -0.82), quat_x(0.45));
    parts.push(rail.here());
    // The tail: five feathers of patched silk.
    let mut tail = Wrought::new();
    for i in 0..5 {
        let mut feather = Wrought::new();
        let coat = [Coat::RedSilk, Coat::Silk, Coat::Canvas][i % 3];
        feather.sheet(
            coat,
            &[
                [-0.02, 0.0],
                [0.02, 0.0],
                [0.17, 0.72],
                [0.10, 0.96],
                [0.0, 1.03],
                [-0.10, 0.96],
                [-0.17, 0.72],
            ],
            0.0,
        );
        feather.strap(
            Coat::Walnut,
            &[[0.0, 0.0], [0.0, 1.0]],
            [0.030, 0.018],
            0.03,
            0.0,
        );
        tail.set(
            &feather,
            [0.0, 0.0, 0.004 * i as f32],
            quat_z(0.36 * (i as f32 - 2.0)),
        );
    }
    parts.push(tail.part(at(0.50, 1.55), quat_x(FRAC_PI_2 - 0.42)));
    // The wings: bamboo ribs with silk between, each beating on its hinge.
    for side in [-1.0, 1.0] {
        let mut wing = Wrought::new();
        let tips: [P; 6] = [
            [2.55, -0.95],
            [2.45, -0.10],
            [2.05, 0.52],
            [1.48, 0.86],
            [0.84, 0.98],
            [0.12, 0.92],
        ];
        let from = [0.0, -0.45];
        for (i, pair) in tips.windows(2).enumerate() {
            let coat = [
                Coat::Silk,
                Coat::RedSilk,
                Coat::Silk,
                Coat::Canvas,
                Coat::Silk,
            ][i];
            // Between two ribs the silk's edge is drawn in.
            let bay = [0, 1].map(|k| {
                let mid = (pair[0][k] + pair[1][k]) / 2.0;
                mid + (from[k] - mid) * 0.10
            });
            wing.sheet(coat, &[from, pair[0], bay, pair[1]], 0.0);
        }
        for (i, tip) in tips.iter().enumerate() {
            let mid = [tip[0] * 0.5 + 0.02, (tip[1] + from[1]) * 0.5 - 0.05];
            wing.cane(
                Coat::Walnut,
                &[
                    [from[0], from[1], 0.0, 0.034],
                    [mid[0], mid[1], 0.02, 0.026],
                    [tip[0], tip[1], 0.0, 0.012],
                ],
            );
            if i == 0 {
                wing.drum(
                    Coat::OldBrass,
                    [0.05, 0.14],
                    [mid[0], mid[1], 0.0],
                    quat_z(1.2),
                    0.0,
                );
            }
        }
        // A wing is drawn flat, its front down; laid out level and mirrored
        // to its side.
        let lay = quat_mul(
            quat_z(if side > 0.0 { 0.16 } else { -0.16 }),
            if side > 0.0 {
                quat_x(FRAC_PI_2)
            } else {
                quat_mul(quat_y(PI), quat_x(-FRAC_PI_2))
            },
        );
        let mut wing = wing.part(plus(at(0.66, -0.62), [side * 0.20, 0.0, 0.0]), lay);
        // The hinge runs along the machine, which in the wing's own frame is
        // its upright.
        wing.spin = Some(Spin::about(
            [0.0, 1.0, 0.0],
            SpinTerm::Swing {
                amplitude: Fp(9.0),
                period: Fp(3.2),
                phase: Fp(if side > 0.0 { 0.0 } else { 180.0 }),
            },
        ));
        parts.push(wing);
    }
    parts
}
