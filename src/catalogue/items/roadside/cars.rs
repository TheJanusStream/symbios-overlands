//! What stops here (#972): the convertible of the year, all fins and chrome,
//! and the pickup that has carried a farm's fruit to the road for twenty.
//!
//! Each stands on the ground round the origin with its nose to +X; the first
//! of its parts is its body, which stands for the whole. The rolled bodies
//! are the family car's own shells (`suburban/cars.rs`).

use std::f32::consts::PI;

use crate::catalogue::items::suburban::cars::Shell;
use crate::catalogue::items::util::{
    boss, cushion, firm, hoop, id_quat, limb, quat_y, quat_z, slab, tipped, worn,
};
use crate::pds::Generator;

use super::coats::Coat;
use super::signs::Pen;

const SIDES: [f32; 2] = [1.0, -1.0];
const ALL: [f32; 2] = [0.0, 1.0];

/// A wheel that faces +Z, its tyre `r`: whitewall, a coloured rim, a cap.
fn wheel(r: f32, wall: Coat, rim: Coat, cap: Coat) -> Pen {
    let mut pen = Pen::new();
    pen.coin(Coat::Rubber, [r, 0.19], [0.0; 3]);
    pen.coin(wall, [r * 0.80, 0.204], [0.0; 3]);
    pen.coin(rim, [r * 0.56, 0.214], [0.0; 3]);
    pen.rod(cap, [0.0, 0.0, 0.0], [0.0, 0.0, 0.15], r * 0.36, 0.55);
    pen
}

fn wheels(pen: &mut Pen, wheel: &Pen, xs: [f32; 2], r: f32, out: f32) {
    for x in xs {
        pen.set(wheel, [x, r, out], id_quat());
        pen.set(wheel, [x, r, -out], quat_y(PI));
    }
}

/// The convertible, its top down: `paint` over a flash of `flash` on its
/// flanks. 4.9 m from bumper to fin.
pub(super) fn convertible(paint: Coat, flash: Coat) -> Vec<Generator> {
    const BODY: Shell = Shell {
        half: [2.36, 0.31, 0.90],
        at: [0.0, 0.67, 0.0],
        rise: 0.50,
        plan: 0.24,
    };
    let mut parts = vec![
        firm(BODY.skin(0.0, ALL, ALL, [16, 44], paint)),
        // The bonnet's and the boot's long swellings.
        cushion(
            [0.92, 0.13, 0.60],
            [0.9, 0.5],
            [6, 20],
            [1.36, 0.93, 0.0],
            paint,
        ),
        cushion(
            [0.66, 0.12, 0.64],
            [0.9, 0.45],
            [6, 20],
            [-1.68, 0.93, 0.0],
            paint,
        ),
        firm(slab([3.7, 0.10, 1.46], [0.0, 0.36, 0.0], Coat::Iron)),
    ];
    let [a, b] = [BODY.turn_at(1.30), BODY.turn_at(-2.16)];
    for turns in [[a, b], [1.0 - b, 1.0 - a]] {
        let band = BODY.band([0.56, 0.80]);
        parts.push(BODY.skin(0.007, band, turns, [5, 10], flash));
    }
    // Two benches behind a bent windscreen.
    for (x, high) in [(-0.26, 0.40), (-1.10, 0.34)] {
        let y = 0.95 + high / 2.0;
        parts.push(worn(
            [0.17, high, 1.40],
            0.06,
            [x - 0.26, y, 0.0],
            Coat::Cherry,
        ));
        parts.push(worn(
            [0.52, 0.12, 1.40],
            0.05,
            [x + 0.02, 1.01, 0.0],
            Coat::Cream,
        ));
    }
    parts.push(firm(cushion(
        [0.13, 0.09, 0.93],
        [0.7, 0.3],
        [6, 16],
        [2.36, 0.48, 0.0],
        Coat::Chrome,
    )));
    parts.push(firm(cushion(
        [0.12, 0.09, 0.93],
        [0.7, 0.3],
        [6, 16],
        [-2.38, 0.50, 0.0],
        Coat::Chrome,
    )));
    for side in SIDES {
        // A fin that leaves the door and ends in a pair of rockets.
        let mut fin = limb(
            &[
                [0.55, 0.0, 0.0, 0.03],
                [-0.35, 0.035, 0.0, 0.08],
                [-1.10, 0.095, 0.0, 0.13],
                [-1.72, 0.19, 0.0, 0.155],
                [-2.02, 0.25, 0.0, 0.10],
            ],
            [10, 3],
            paint,
        );
        fin.transform.translation.0 = [-0.52, 0.93, side * 0.80];
        fin.transform.scale.0 = [1.0, 1.0, 0.42];
        parts.push(fin);
        for (y, r) in [(1.03, 0.058), (0.90, 0.050)] {
            parts.push(boss(
                [0.13, r, r],
                [6, 10],
                [-2.40, y, side * 0.80],
                Coat::Ruby,
            ));
        }
        parts.push(boss(
            [0.10, 0.075, 0.075],
            [6, 10],
            [2.42, 0.56, side * 0.46],
            Coat::Chrome,
        ));
    }
    parts.push(tipped(
        hoop([0.185, 0.014], [6, 18], [0.24, 1.09, 0.36], Coat::Cream),
        quat_z(-1.05),
    ));
    let mut pen = Pen::new();
    let tyre = wheel(0.345, Coat::Cream, paint, Coat::Chrome);
    wheels(&mut pen, &tyre, [1.42, -1.42], 0.345, 0.80);
    // The cockpit: dark between the benches, a bright rim round it.
    pen.block(Coat::Dark, [2.02, 0.05, 1.46], [-0.42, 0.95, 0.0]);
    for side in SIDES {
        pen.block(
            Coat::Chrome,
            [2.04, 0.03, 0.03],
            [-0.42, 0.985, side * 0.745],
        );
        // The lance along the flank, and the wheel wells.
        let flank = side * 0.912;
        pen.rod(
            Coat::Chrome,
            [1.95, 0.815, flank * 0.985],
            [-2.10, 0.815, flank],
            0.018,
            0.0,
        );
        pen.rod(
            Coat::Chrome,
            [1.28, 0.555, flank],
            [-2.10, 0.555, flank],
            0.014,
            0.0,
        );
        pen.rod(
            Coat::Chrome,
            [1.28, 0.555, flank],
            [1.42, 0.815, flank],
            0.014,
            0.0,
        );
        for x in [1.42, -1.42] {
            pen.coin(Coat::Dark, [0.40, 0.05], [x, 0.36, side * 0.872]);
        }
        pen.block(
            Coat::Chrome,
            [0.15, 0.022, 0.03],
            [-0.10, 0.86, side * 0.915],
        );
        // Twin lamps under a hood.
        let ahead = crate::catalogue::items::util::aim_y([1.0, 0.0, 0.0]);
        for z in [0.60, 0.775] {
            let at = [2.27 - 0.5 * (z - 0.60), 0.80, side * z];
            pen.drum(Coat::Chrome, [0.086, 0.12], at, ahead, 0.0);
            pen.drum(Coat::Opal, [0.066, 0.135], at, ahead, 0.15);
        }
        pen.rod(
            Coat::Cherry,
            [0.30, 0.93, side * 0.45],
            [0.30, 1.0, side * 0.45],
            0.02,
            0.0,
        );
    }
    // The grille's teeth, the badge, the plates.
    pen.block(Coat::Dark, [0.06, 0.15, 1.00], [2.325, 0.68, 0.0]);
    for i in 0..9 {
        let z = -0.44 + 0.11 * i as f32;
        pen.block(Coat::Chrome, [0.05, 0.13, 0.045], [2.35, 0.68, z]);
    }
    pen.rod(
        Coat::Chrome,
        [2.16, 1.0, 0.0],
        [1.30, 1.075, 0.0],
        0.022,
        0.6,
    );
    pen.block(Coat::Amber, [0.02, 0.11, 0.32], [-2.40, 0.68, 0.0]);
    // The windscreen: glass leaning back between two bright bars.
    let lean = |y: f32| 0.60 - 0.42 * (y - 0.95);
    for (y, r) in [(0.97, 0.018), (1.345, 0.022)] {
        let x = lean(y);
        for side in SIDES {
            pen.rod(
                Coat::Chrome,
                [x, y, 0.0],
                [x - 0.02, y, side * 0.52],
                r,
                0.0,
            );
            pen.rod(
                Coat::Chrome,
                [x - 0.02, y, side * 0.52],
                [x - 0.17, y, side * 0.73],
                r,
                0.0,
            );
        }
    }
    for side in SIDES {
        let foot = [lean(0.95) - 0.17, 0.95, side * 0.73];
        pen.rod(
            Coat::Chrome,
            foot,
            [lean(1.345) - 0.17, 1.345, side * 0.73],
            0.02,
            0.0,
        );
    }
    pen.rod(
        Coat::Chrome,
        [lean(1.345), 1.33, 0.0],
        [lean(1.24), 1.24, 0.0],
        0.012,
        0.0,
    );
    pen.block(
        Coat::Chrome,
        [0.04, 0.055, 0.20],
        [lean(1.24) - 0.02, 1.235, 0.0],
    );
    parts.push(pen.here());
    parts
}

/// The old pickup: a round cab, a long nose, wings that stand off it, and a
/// bed of boards. `paint` is what the sun has left. The bed's floor is at
/// [`BED`], between -2.05 and -0.35 along X and 0.66 to each side.
pub(super) fn pickup(paint: Coat, wings: Coat) -> Vec<Generator> {
    let mut parts = vec![
        firm(cushion(
            [0.62, 0.62, 0.76],
            [0.55, 0.42],
            [14, 28],
            [0.30, 1.20, 0.0],
            paint,
        )),
        firm(cushion(
            [0.80, 0.34, 0.46],
            [0.60, 0.55],
            [12, 24],
            [1.32, 0.98, 0.0],
            paint,
        )),
        firm(slab([4.05, 0.12, 0.86], [-0.10, 0.52, 0.0], Coat::Iron)),
        firm(slab(
            [1.74, 0.10, 1.44],
            [-1.20, BED - 0.05, 0.0],
            Coat::Board,
        )),
        // The windows: a dark band sunk in the cab.
        cushion(
            [0.632, 0.20, 0.60],
            [0.35, 0.42],
            [6, 24],
            [0.30, 1.47, 0.0],
            Coat::Sky,
        ),
        cushion(
            [0.44, 0.19, 0.772],
            [0.35, 0.42],
            [6, 24],
            [0.27, 1.47, 0.0],
            Coat::Sky,
        ),
    ];
    for side in SIDES {
        let z = side * 0.66;
        // The front wing runs down into the running board.
        let mut wing = limb(
            &[
                [2.02, 0.42, 0.0, 0.10],
                [1.90, 0.74, 0.0, 0.17],
                [1.52, 0.90, 0.0, 0.19],
                [1.10, 0.76, 0.0, 0.16],
                [0.78, 0.46, 0.0, 0.10],
                [0.20, 0.40, 0.0, 0.075],
                [-0.42, 0.40, 0.0, 0.07],
            ],
            [10, 3],
            wings,
        );
        wing.transform.translation.0[2] = z;
        parts.push(wing);
        let mut rear = limb(
            &[
                [-0.96, 0.44, 0.0, 0.09],
                [-1.10, 0.74, 0.0, 0.15],
                [-1.48, 0.85, 0.0, 0.16],
                [-1.86, 0.70, 0.0, 0.14],
                [-1.98, 0.42, 0.0, 0.08],
            ],
            [10, 3],
            wings,
        );
        rear.transform.translation.0[2] = side * 0.80;
        parts.push(rear);
        parts.push(boss(
            [0.10, 0.115, 0.115],
            [8, 12],
            [1.98, 1.02, side * 0.52],
            Coat::Steel,
        ));
        // The bed's sides are boards on stakes.
        parts.push(firm(slab(
            [1.72, 0.30, 0.05],
            [-1.20, BED + 0.13, side * 0.70],
            Coat::Board,
        )));
    }
    let mut pen = Pen::new();
    let tyre = wheel(0.36, Coat::Rubber, wings, Coat::Rust);
    wheels(&mut pen, &tyre, [1.48, -1.48], 0.36, 0.72);
    let ahead = crate::catalogue::items::util::aim_y([1.0, 0.0, 0.0]);
    for side in SIDES {
        pen.drum(
            Coat::Unlit,
            [0.095, 0.05],
            [2.07, 1.02, side * 0.52],
            ahead,
            0.0,
        );
        for x in [-2.0, -1.2, -0.4] {
            pen.block(
                Coat::Wood,
                [0.07, 0.62, 0.04],
                [x, BED + 0.20, side * 0.742],
            );
        }
        pen.block(
            Coat::Drift,
            [1.80, 0.09, 0.035],
            [-1.20, BED + 0.42, side * 0.735],
        );
        pen.block(Coat::Steel, [0.13, 0.025, 0.03], [0.02, 1.16, side * 0.765]);
    }
    pen.block(Coat::Drift, [0.05, 0.36, 1.40], [-0.36, BED + 0.16, 0.0]);
    // Its grille, its bumper, a lamp that is gone.
    for i in 0..6 {
        pen.block(
            Coat::Steel,
            [0.03, 0.40, 0.030],
            [2.10, 0.96, -0.20 + 0.08 * i as f32],
        );
    }
    pen.block(Coat::Steel, [0.07, 0.10, 1.62], [2.22, 0.55, 0.0]);
    for side in SIDES {
        pen.block(Coat::Iron, [0.34, 0.05, 0.05], [2.05, 0.55, side * 0.34]);
    }
    parts.push(pen.here());
    parts
}

/// The floor of the pickup's bed.
pub(super) const BED: f32 = 0.88;
