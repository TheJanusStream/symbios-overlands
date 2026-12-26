//! A pennant that flies: a wave cut into a few flat sheets, swung about its
//! own hoist.

use bevy::math::Vec3;

use crate::pds::generator::Generator;
use crate::pds::spin::{Spin, SpinTerm};

use super::{Coat, Work, faced};

/// How far a pennant swings to either side (degrees), and how long it takes
/// over it (s).
const SWING: f32 = 14.0;
const SWING_S: f32 = 1.9;

/// The points of a wave that runs `long` aft from the hoist, `deep` to either
/// side, and grows toward its fly.
fn wave(long: f32, deep: f32, n: usize) -> Vec<Vec3> {
    (0..=n)
        .map(|i| {
            let t = i as f32 / n as f32;
            Vec3::new(
                deep * (i as f32 * 1.35).sin() * t.powf(0.6),
                -0.08 * long * t * t,
                -long * t,
            )
        })
        .collect()
}

/// Cloth `[long, high]` streaming aft (-Z) from the origin, the middle of its
/// hoist, narrowed at the fly to the share `fly` of the hoist.
pub(crate) fn streaming(coat: Coat, [long, high]: [f32; 2], fly: f32, n: usize) -> Work {
    let mut w = Work::new();
    let run = wave(long, 0.075 * long, n);
    let half = |i: usize| high / 2.0 * (1.0 - (1.0 - fly) * i as f32 / n as f32);
    for (i, pair) in run.windows(2).enumerate() {
        let way = pair[1] - pair[0];
        // Its neighbours lap a millimetre or two.
        let l = way.length() + 0.002;
        let (a, b) = (half(i), half(i + 1));
        // The sheet's own Y is the way aft, its X the way down the hoist.
        w.sheet_turned(
            coat,
            &[[-a, 0.0], [a, 0.0], [b, l], [-b, l]],
            pair[0].to_array(),
            faced(way, Vec3::X),
        );
    }
    w
}

/// A pennant at `head`, the top of the spar it flies from.
pub(crate) fn pennant(coat: Coat, head: Vec3, size: [f32; 2]) -> Generator {
    let mut part = streaming(coat, size, 0.16, 6).here();
    part.transform.translation.0 = head.to_array();
    part.spin = Some(Spin {
        terms: vec![SpinTerm::Wobble {
            amplitude: crate::pds::types::Fp(SWING),
            period: crate::pds::types::Fp(SWING_S),
        }],
        ..Default::default()
    });
    part
}
