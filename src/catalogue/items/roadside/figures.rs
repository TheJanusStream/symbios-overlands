//! Who and what stands about the strip (#972): the roadrunner that lives
//! there, and the giants one pulls over for.

use std::f32::consts::PI;

use crate::catalogue::items::util::{blade, boss, carried, limb, planted, quat_y, quat_z};
use crate::pds::Generator;

use super::coats::Coat;
use super::signs::Pen;

const FEATHER: Coat = Coat::Faded([0.215, 0.125, 0.070]);
const BREAST: Coat = Coat::Faded([0.62, 0.47, 0.31]);

/// A roadrunner on its feet at `at`, its beak along +X before it is turned by
/// `turn`, 0.3 m high at the crest. `runs` stretches it out flat.
pub(super) fn roadrunner(at: [f32; 3], turn: f32, runs: bool) -> Vec<Generator> {
    // How far its back leans up toward the neck, and its tail's lift.
    let (rise, lift) = if runs { (0.03, 0.02) } else { (0.10, 0.15) };
    let neck = [0.135, 0.20 + rise];
    let head = [neck[0] + 0.055, neck[1] + 0.085];
    let mut parts = vec![
        limb(
            &[
                [-0.15, 0.165, 0.0, 0.022],
                [-0.09, 0.165, 0.0, 0.052],
                [0.01, 0.165 + 0.25 * rise, 0.0, 0.064],
                [0.09, 0.18 + 0.6 * rise, 0.0, 0.048],
                [neck[0], neck[1], 0.0, 0.028],
                [head[0] - 0.01, head[1] - 0.01, 0.0, 0.030],
                [head[0] + 0.03, head[1] - 0.005, 0.0, 0.020],
            ],
            [10, 3],
            FEATHER,
        ),
        boss(
            [0.085, 0.045, 0.045],
            [6, 10],
            [0.03, 0.142 + 0.2 * rise, 0.0],
            BREAST,
        ),
    ];
    // The tail, as long as the bird, and its folded wings.
    for (i, more) in [0.0, 0.05].into_iter().enumerate() {
        let tail = blade(
            PI,
            &[
                [0.0, 0.0, 0.010],
                [0.13, (lift + more) * 0.55, 0.009],
                [0.27, lift + more, 0.004],
            ],
            [3.2, 2.2][i],
            [6, 3],
            FEATHER.into(),
        );
        parts.push(planted(
            tail,
            [-0.12, 0.165 + 0.004 * i as f32, 0.0],
            quat_z(0.0),
        ));
    }
    for side in [1.0, -1.0] {
        let mut wing = boss(
            [0.10, 0.034, 0.012],
            [6, 10],
            [-0.02, 0.18, side * 0.058],
            BREAST,
        );
        wing.transform.rotation = quat_z(0.12);
        parts.push(wing);
    }
    // Beak, crest, eye, legs.
    let mut pen = Pen::new();
    let [x, y] = head;
    pen.rod(
        Coat::Dark,
        [x + 0.03, y - 0.004, 0.0],
        [x + 0.105, y - 0.018, 0.0],
        0.010,
        0.7,
    );
    for (back, up) in [(-0.060, 0.040), (-0.036, 0.058), (-0.008, 0.062)] {
        pen.rod(
            FEATHER,
            [x, y + 0.012, 0.0],
            [x + back, y + up, 0.0],
            0.010,
            0.7,
        );
    }
    for side in [1.0, -1.0] {
        let eye = [x + 0.012, y + 0.004, side * 0.026];
        pen.block(Coat::Paint([0.05, 0.22, 0.42]), [0.034, 0.012, 0.010], eye);
        let stride = if runs { side * 0.085 } else { side * 0.018 };
        let knee = [-0.005 + stride * 0.5, 0.075, side * 0.028];
        let foot = [0.012 + stride, 0.008, side * 0.030];
        pen.rod(Coat::Wood, [0.0, 0.14, side * 0.026], knee, 0.009, 0.0);
        pen.rod(Coat::Wood, knee, foot, 0.007, 0.0);
        pen.rod(
            Coat::Wood,
            foot,
            [foot[0] + 0.05, 0.006, foot[2]],
            0.006,
            0.0,
        );
    }
    parts.push(pen.here());
    carried(parts, at, quat_y(turn), 1.0)
}
