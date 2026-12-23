//! The garage, its door swung up on a Sunday: powder-blue boards under two
//! folds of roof, diamonds on the door overhead, and inside it what the
//! family has been building since Easter - a rocket on soapbox wheels, all
//! but ready.
//!
//! One walks in at the front, `-Z`, under the raised door.

use std::f32::consts::FRAC_PI_2;

use crate::catalogue::items::util::{
    attach, bind, bind_walls, boss, cut_round, drum, firm, footing, hoop, limb, nest, quat_x,
    quat_z, slab, thrown, tipped, worn,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::coats::{Coat, POWDER};
use super::garden::{cutout, starburst, stood, tub};
use super::house::{GABLE, LEFT, REAR, RIGHT, can, high_glass, porch_lamp, tray, window_at};

pub struct DetachedGarage;

impl CatalogueEntry for DetachedGarage {
    fn slug(&self) -> &'static str {
        "detached_garage"
    }
    fn name(&self) -> &'static str {
        "Detached Garage"
    }
    fn description(&self) -> &'static str {
        "Garage with its diamond door swung up: inside stands a home-made rocket on soapbox wheels."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Suburban]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::SUB_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 5.0,
            min_spawn_dist: 24.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

const FLOOR: f32 = 0.16;
const HALF: f32 = 2.5;
const FACE: f32 = -2.8;
const BACK: f32 = 2.8;
const HEAD: f32 = 2.62;
/// The opening's half width and its head.
const MOUTH: f32 = 1.95;
const LINTEL: f32 = 2.32;

fn build_tree() -> Generator {
    let floor = firm(slab(
        [2.0 * HALF + 0.3, FLOOR + 0.06, 7.4],
        [0.0, FLOOR / 2.0 - 0.03, -0.7],
        Coat::Terrazzo,
    ));
    let mut root = nest(floor, vec![roof()]);
    let mut parts = walls();
    parts.extend(swung_door());
    parts.extend(workshop());
    parts.extend(outside());
    for part in bind(parts) {
        attach(&mut root, part);
    }
    attach(&mut root, footing(5.1, 6.6, [0.0, -0.5], 5.0));
    root
}

/// Two folds along the garage, glass in their gables.
fn roof() -> Generator {
    let deep = [FACE - 0.95, BACK + 0.55];
    let mut parts = Vec::new();
    let fold = HALF + 0.28;
    let rise = 0.95;
    for (i, left) in [-fold, 0.0].into_iter().enumerate() {
        let [a, m, b] = [left, left + fold / 2.0, left + fold];
        let nudge = 0.01 * i as f32;
        let near = [deep[0] - nudge, deep[1] + nudge];
        let far = [near[0] - 0.02, near[1] + 0.02];
        parts.extend(tray(
            [a, HEAD],
            [m + 0.03, HEAD + rise],
            near,
            Coat::TealTiles,
        ));
        parts.extend(tray(
            [m - 0.03, HEAD + rise],
            [b, HEAD],
            far,
            Coat::TealTiles,
        ));
        for z in [FACE + 0.10, BACK - 0.10] {
            parts.push(high_glass(&GABLE, [a, b], HEAD - 0.02, rise + 0.01, z));
            parts.push(slab(
                [0.09, rise, 0.13],
                [m, HEAD + rise / 2.0, z],
                Coat::White,
            ));
        }
    }
    parts.push(slab(
        [2.0 * HALF - 0.06, 0.22, 0.24],
        [0.0, HEAD - 0.12, BACK - 0.11],
        Coat::White,
    ));
    let beam = firm(slab(
        [2.0 * HALF - 0.06, 0.30, 0.24],
        [0.0, HEAD - 0.16, FACE + 0.11],
        Coat::White,
    ));
    nest(beam, bind_walls(parts))
}

fn walls() -> Vec<Generator> {
    let boards = Coat::Boards(POWDER);
    let high = HEAD - FLOOR - 0.02;
    let mid = FLOOR + high / 2.0;
    let mut parts = vec![firm(slab(
        [2.0 * HALF - 0.04, high, 0.16],
        [0.0, mid, BACK - 0.08],
        boards,
    ))];
    for s in [-1.0, 1.0] {
        parts.push(firm(slab(
            [0.16, high, BACK - FACE - 0.03],
            [s * (HALF - 0.08), mid, 0.0],
            boards,
        )));
        let wide = HALF - MOUTH - 0.02;
        parts.push(firm(slab(
            [wide, high - 0.14, 0.18],
            [s * (MOUTH + wide / 2.0), mid - 0.08, FACE + 0.10],
            boards,
        )));
        parts.push(slab(
            [0.12, LINTEL - FLOOR, 0.24],
            [s * (MOUTH + 0.02), (LINTEL + FLOOR) / 2.0, FACE + 0.09],
            Coat::White,
        ));
        for z in [FACE + 0.02, BACK - 0.01] {
            parts.push(slab(
                [0.18, high - 0.01, 0.14],
                [s * (HALF - 0.06), mid, z],
                Coat::White,
            ));
        }
    }
    parts.extend(window_at([0.0, 1.72, BACK], REAR, [1.8, 0.8], 3, None));
    parts.extend(window_at([-HALF, 1.65, 0.6], LEFT, [1.2, 0.9], 2, None));
    parts
}

/// The door, up and over: it leans out above the drive, its diamonds to the
/// street.
fn swung_door() -> Vec<Generator> {
    let tilt = quat_x(-1.18);
    let [y, z] = [LINTEL - 0.02, FACE - 0.42];
    let mut parts = vec![firm(tipped(
        slab(
            [2.0 * MOUTH - 0.10, 2.05, 0.07],
            [0.0, y, z],
            Coat::Tangerine,
        ),
        tilt,
    ))];
    let (s, c) = 1.18_f32.sin_cos();
    let on = |x: f32, up: f32, out: f32| [x, y + up * c + out * s, z - up * s - out * c];
    for up in [-0.52, 0.52] {
        for i in 0..4 {
            let x = -1.32 + 0.88 * i as f32;
            for out in [0.045, -0.045] {
                parts.push(cutout(
                    &[[0.5, 0.0], [1.0, 0.5], [0.5, 1.0], [0.0, 0.5]],
                    [0.74, 0.74],
                    on(x, up, out),
                    tilt,
                    Coat::White,
                ));
            }
        }
    }
    for x in [-MOUTH + 0.12, MOUTH - 0.12] {
        let end = on(x, 0.55, -0.05);
        parts.push(limb(
            &[[x, 1.55, FACE + 0.12, 0.02], [end[0], end[1], end[2], 0.02]],
            [6, 2],
            Coat::Chrome,
        ));
    }
    parts
}

/// What fills it: the rocket in the middle, the bench at the back, tools.
fn workshop() -> Vec<Generator> {
    let mut parts = stood(rocket(), [0.35, FLOOR, -0.55], -0.22);
    let back = BACK - 0.16;
    parts.extend([
        firm(slab(
            [3.4, 0.07, 0.62],
            [-0.55, 1.02, back - 0.32],
            Coat::Redwood,
        )),
        firm(slab(
            [0.55, 0.84, 0.52],
            [-1.90, 0.58, back - 0.30],
            Coat::Coral,
        )),
        slab([0.08, 0.84, 0.08], [1.05, 0.58, back - 0.55], Coat::Wood),
        slab([3.3, 1.02, 0.04], [-0.55, 1.88, back - 0.02], Coat::Butter),
        // A radio, a tin of brushes, the lamp over the bench.
        worn(
            [0.40, 0.24, 0.18],
            0.04,
            [0.55, 1.18, back - 0.25],
            Coat::Turquoise,
        ),
        drum(0.05, 0.02, 12, [0.65, 1.31, back - 0.25], Coat::Lemon),
        drum(0.06, 0.16, 10, [-0.35, 1.13, back - 0.22], Coat::White),
        limb(
            &[
                [-0.55, HEAD + 0.6, back - 0.55, 0.012],
                [-0.55, 2.10, back - 0.55, 0.012],
            ],
            [5, 2],
            Coat::Iron,
        ),
        cut_round(
            &[(0.24, 0.0), (0.23, 0.02), (0.07, 0.17), (0.0, 0.18)],
            14,
            [-0.55, 1.98, back - 0.55],
            Coat::Tangerine,
        ),
        boss(
            [0.09, 0.08, 0.09],
            [8, 12],
            [-0.55, 1.98, back - 0.55],
            Coat::Lamp,
        ),
    ]);
    // Tools on the board, each on its nail.
    for (i, x) in [-1.95, -1.60, -1.25, 0.15, 0.50].into_iter().enumerate() {
        let long = [0.42, 0.34, 0.50, 0.38, 0.30][i];
        parts.push(slab(
            [0.045, long, 0.03],
            [x, 2.02, back - 0.06],
            Coat::Wood,
        ));
        let head = [
            [0.20, 0.07],
            [0.10, 0.10],
            [0.24, 0.05],
            [0.16, 0.09],
            [0.08, 0.14],
        ][i];
        parts.push(slab(
            [head[0], head[1], 0.05],
            [x, 2.02 + long / 2.0, back - 0.06],
            Coat::Chrome,
        ));
    }
    for (i, y) in [0.10, 0.30].into_iter().enumerate() {
        parts.push(hoop(
            [0.27, 0.10],
            [8, 20],
            [-1.75 + 0.05 * i as f32, FLOOR + y, 0.6],
            Coat::Rubber,
        ));
    }
    parts.extend(stood(
        can(0.13, 0.36, [0.0; 3], Coat::Lemon),
        [1.95, FLOOR, 1.7],
        0.0,
    ));
    parts.extend(stood(
        can(0.13, 0.36, [0.0; 3], Coat::White),
        [1.62, FLOOR, 1.95],
        0.0,
    ));
    parts
}

/// The rocket: a white hull with a tangerine nose, three fins, a round
/// window, on a plank with four pram wheels. Its nose points to the door.
fn rocket() -> Vec<Generator> {
    let along = quat_x(-FRAC_PI_2);
    let y = 0.66;
    let hull = [
        (0.0, -1.25),
        (0.20, -1.25),
        (0.30, -0.85),
        (0.34, -0.30),
        (0.33, 0.25),
        (0.26, 0.72),
        (0.16, 1.02),
    ];
    let nose = [(0.165, 1.00), (0.10, 1.18), (0.035, 1.32), (0.0, 1.38)];
    let mut parts = vec![
        firm(tipped(thrown(&hull, 20, [0.0, y, 0.0], Coat::White), along)),
        tipped(thrown(&nose, 16, [0.0, y, 0.0], Coat::Tangerine), along),
        tipped(
            cut_round(
                &[(0.10, -1.34), (0.20, -1.42), (0.21, -1.40), (0.12, -1.22)],
                14,
                [0.0, y, 0.0],
                Coat::Chrome,
            ),
            along,
        ),
        // The seat cut into its back, and the wheel to steer by.
        boss(
            [0.20, 0.10, 0.30],
            [8, 14],
            [0.0, y + 0.28, 0.25],
            Coat::Dark,
        ),
        tipped(
            hoop([0.12, 0.014], [6, 16], [0.0, y + 0.43, -0.10], Coat::Coral),
            quat_x(0.9),
        ),
        slab([0.40, 0.06, 1.9], [0.0, 0.29, 0.05], Coat::Wood),
        slab([0.10, 0.12, 0.10], [0.0, 0.34, -0.55], Coat::Wood),
        slab([0.10, 0.12, 0.10], [0.0, 0.34, 0.65], Coat::Wood),
    ];
    for s in [-1.0, 1.0] {
        let port = hoop(
            [0.085, 0.018],
            [6, 14],
            [s * 0.325, y + 0.04, -0.35],
            Coat::Turquoise,
        );
        parts.push(tipped(port, quat_z(FRAC_PI_2)));
        parts.push(boss(
            [0.02, 0.075, 0.075],
            [6, 12],
            [s * 0.325, y + 0.04, -0.35],
            Coat::Sky,
        ));
        for z in [-0.62, 0.78] {
            let tyre = hoop([0.18, 0.026], [6, 18], [s * 0.36, 0.205, z], Coat::Rubber);
            parts.push(tipped(tyre, quat_z(FRAC_PI_2)));
            let hub = drum(0.17, 0.018, 14, [s * 0.36, 0.205, z], Coat::Lemon);
            parts.push(tipped(hub, quat_z(FRAC_PI_2)));
        }
    }
    for z in [-0.62, 0.78] {
        parts.push(limb(
            &[[-0.38, 0.205, z, 0.014], [0.38, 0.205, z, 0.014]],
            [6, 2],
            Coat::Iron,
        ));
    }
    let fin = [
        [0.0, 0.0],
        [1.0, 0.30],
        [1.0, 1.0],
        [0.72, 0.92],
        [0.0, 0.62],
    ];
    for turn in [FRAC_PI_2, FRAC_PI_2 + 2.2, FRAC_PI_2 - 2.2] {
        let (s, c) = turn.sin_cos();
        let at = [0.42 * c, y + 0.42 * s, 0.98];
        // A fin stands out from the hull, its length along it.
        let lie = crate::catalogue::items::util::quat_mul(quat_z(turn), quat_x(FRAC_PI_2));
        parts.push(cutout(&fin, [0.46, 0.75], at, lie, Coat::Tangerine));
    }
    parts
}

/// The lamp by the mouth, a star over it, the bicycle at the side.
fn outside() -> Vec<Generator> {
    let mut parts = stood(porch_lamp(1.9), [2.24, 1.95, FACE], 0.0);
    parts.extend(starburst(
        0.30,
        [-2.24, 1.95, FACE - 0.03],
        Coat::Lemon,
        Coat::White,
    ));
    parts.extend(tub(0.27, [2.62, 0.0, FACE - 0.70]));
    parts.extend(stood(bicycle(), [HALF + 0.28, 0.0, 0.4], RIGHT));
    parts
}

/// A bicycle leaning where it always leans, its nose to the left.
fn bicycle() -> Vec<Generator> {
    let rod = |a: [f32; 2], b: [f32; 2], coat: Coat| {
        limb(
            &[[a[0], a[1], 0.0, 0.017], [b[0], b[1], 0.0, 0.017]],
            [6, 2],
            coat,
        )
    };
    let [back, front] = [[0.52, 0.33], [-0.52, 0.33]];
    let [seat, crank, head] = [[0.20, 0.80], [0.12, 0.30], [-0.36, 0.82]];
    let mut parts = vec![
        rod(back, crank, Coat::Coral),
        rod(back, seat, Coat::Coral),
        rod(crank, seat, Coat::Coral),
        rod(crank, head, Coat::Coral),
        rod(seat, head, Coat::Coral),
        rod(front, head, Coat::Coral),
        rod(head, [-0.33, 1.00], Coat::Chrome),
        limb(
            &[
                [-0.33, 1.0, -0.26, 0.015],
                [-0.38, 1.03, 0.0, 0.015],
                [-0.33, 1.0, 0.26, 0.015],
            ],
            [6, 2],
            Coat::Chrome,
        ),
        worn([0.26, 0.06, 0.15], 0.02, [0.22, 0.87, 0.0], Coat::Dark),
        slab([0.26, 0.18, 0.24], [-0.55, 0.86, 0.0], Coat::Butter),
    ];
    for [x, y] in [back, front] {
        parts.push(tipped(
            hoop([0.31, 0.022], [6, 24], [x, y, 0.0], Coat::Rubber),
            quat_x(FRAC_PI_2),
        ));
        for i in 0..4 {
            let (s, c) = (0.785 * i as f32).sin_cos();
            let far = 0.30;
            parts.push(limb(
                &[
                    [x - far * c, y - far * s, 0.0, 0.010],
                    [x + far * c, y + far * s, 0.0, 0.010],
                ],
                [4, 2],
                Coat::Chrome,
            ));
        }
    }
    parts
}
