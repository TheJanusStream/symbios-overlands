//! How the pieces of the camp stand (#972): on trodden ground, their body
//! on its footing, and what hangs on them loose enough to fall.

use std::f32::consts::{FRAC_PI_2, PI};

use crate::catalogue::items::util::{
    cushion, drum, firm, id_quat, nest, plus, quat_mul, quat_x, quat_y, slab, tipped, turned,
};
use crate::pds::{Fp4, Generator};

use super::coats::Coat;
use super::salvage::{bound, plate, rod, shingles, stamped};
use super::stencils::cut;

/// How high the trodden ground of a [`yard`] lies.
pub(super) const G: f32 = 0.10;

/// Trodden ground `2 x` by `2 z` metres about the origin: a piece's root.
/// It is a bank of earth a metre deep, so that its rim still stands in the
/// hill where the ground falls away.
pub(super) fn yard([x, z]: [f32; 2]) -> Generator {
    firm(cushion(
        [x, 0.60, z],
        [0.2, 0.55],
        [8, 40],
        [0.0, G - 0.60, 0.0],
        Coat::Ground,
    ))
}

/// A piece on its plot. A town at war loses parts, and those that stay lean:
/// `whole` hangs on the footing, which stays as it is, and only each group
/// of `loose` leans or falls by itself.
pub(super) fn stood(
    root: Generator,
    mut footing: Generator,
    whole: Vec<Generator>,
    loose: Vec<Vec<Generator>>,
) -> Generator {
    // A footing shows its top edge; the yard covers this one.
    footing.transform.translation.0[1] -= 0.24;
    let mut parts = vec![nest(footing, bound(whole))];
    for group in loose {
        parts.extend(gathered(group));
    }
    nest(root, parts)
}

/// `group` as one part where one of its own stands upright and still to
/// carry the rest.
fn gathered(group: Vec<Generator>) -> Vec<Generator> {
    let mut group = bound(group);
    let bears = |part: &Generator| {
        let t = &part.transform;
        t.rotation == id_quat() && t.scale.0 == [1.0; 3] && part.spin.is_none()
    };
    match group.iter().position(bears) {
        Some(i) => {
            let first = group.remove(i);
            vec![nest(first, group)]
        }
        None => group,
    }
}

/// A gabled roof of road-sign shingles whose ridge runs along X, `wide`
/// metres about `ridge`; each slope runs `run` out and falls `fall`.
pub(super) fn gable_roof(
    ridge: [f32; 3],
    wide: f32,
    [run, fall]: [f32; 2],
    coats: [Coat; 5],
    seed: u64,
) -> Vec<Generator> {
    let slope = fall.atan2(run);
    let long = run.hypot(fall);
    let mut parts = Vec::new();
    for (i, yaw) in [0.0, PI].into_iter().enumerate() {
        let turn = quat_mul(quat_y(yaw), quat_x(-slope));
        let on = |up: f32| {
            let middle = turned(turn, [0.0, up, 0.0]);
            let half = turned(quat_y(yaw), [0.0, -fall / 2.0, -run / 2.0]);
            plus(ridge, plus(middle, half))
        };
        // The second slope ends under the first one's edge.
        let more = 0.02 * i as f32;
        parts.push(tipped(
            firm(slab(
                [wide - 0.06 - more, 0.07, long - 0.02],
                on(-0.045),
                Coat::Wood,
            )),
            turn,
        ));
        parts.push(shingles(
            [wide, long],
            on(-0.012),
            turn,
            coats,
            seed + i as u64,
        ));
    }
    let [x, y, z] = ridge;
    parts.push(rod(
        [x - wide / 2.0 - 0.03, y + 0.035, z],
        [x + wide / 2.0 + 0.03, y + 0.035, z],
        0.075,
        Coat::Steel,
    ));
    parts
}

/// The two triangles under a [`gable_roof`], `apart` metres from each other
/// along X, their foot at `y`.
pub(super) fn gables(
    [x, y, z]: [f32; 3],
    apart: f32,
    [half, high]: [f32; 2],
    coat: Coat,
) -> Vec<Generator> {
    const GABLE: [[f32; 2]; 3] = [[0.0, 0.0], [1.0, 0.0], [0.5, 1.0]];
    [-1.0, 1.0]
        .into_iter()
        .map(|e| {
            cut(
                &GABLE,
                [2.0 * half, high],
                [x + e * apart / 2.0, y + high / 2.0, z],
                quat_y(FRAC_PI_2),
                coat,
            )
        })
        .collect()
}

/// A window `w` by `h` about `at` in a wall that faces the front once
/// turned by `turn`: a frame, a pane of `glass` and its bars. Its frame is a
/// stamp, for a row of windows has one make.
pub(super) fn window(
    [w, h]: [f32; 2],
    at: [f32; 3],
    turn: Fp4,
    frame: Coat,
    glass: Coat,
) -> Vec<Generator> {
    let bar = |size: [f32; 3], x: f32, y: f32, out: f32| slab(size, [x, y, -out], frame);
    let edge = 0.055;
    let mut bars = vec![
        bar([0.030, h, 0.030], 0.0, 0.0, 0.026),
        bar([w, 0.028, 0.034], 0.0, 0.14 * h, 0.027),
    ];
    for e in [-1.0, 1.0] {
        bars.push(bar([edge, h + 0.4 * edge, 0.07], e * w / 2.0, 0.0, 0.020));
        bars.push(bar([w + 1.6 * edge, edge, 0.08], 0.0, e * h / 2.0, 0.022));
    }
    let mut parts = stamped(bars, at, turn);
    let pane = plus(at, turned(turn, [0.0, 0.0, -0.012]));
    parts.push(plate([w - 0.02, h - 0.02, 0.02], pane, turn, glass));
    parts
}

/// A round window in a chrome ring `r` across its half inside, about `at` in
/// a wall that faces the front once turned to `yaw`.
pub(super) fn porthole(at: [f32; 3], yaw: f32, r: f32, glass: Coat) -> Vec<Generator> {
    let face = quat_x(-FRAC_PI_2);
    let mut pane = super::salvage::bulb([0.0; 3], [2.0 * r, 0.03], glass);
    pane.transform.translation.0 = plus([0.0, 0.0, -0.022], turned(face, [-r, -0.015, -r]));
    pane.transform.rotation = face;
    let ring = tipped(drum(1.28 * r, 0.05, 20, [0.0; 3], Coat::Chrome), face);
    stamped(vec![ring, pane], at, quat_y(yaw))
}

/// A door `w` by `h` standing on `foot`, painted, with a round window in it
/// and its knob, in a frame of another paint.
pub(super) fn door(
    [w, h]: [f32; 2],
    foot: [f32; 3],
    turn: Fp4,
    [leaf, frame]: [Coat; 2],
    glass: Coat,
) -> Vec<Generator> {
    let on = |x: f32, y: f32, out: f32| plus(foot, turned(turn, [x, y, -out]));
    let bar = |size: [f32; 3], place: [f32; 3], coat: Coat| tipped(slab(size, place, coat), turn);
    let round = |r: f32, thick: f32, place: [f32; 3], coat: Coat| {
        tipped(
            crate::catalogue::items::util::drum(r, thick, 18, place, coat),
            quat_mul(turn, quat_x(FRAC_PI_2)),
        )
    };
    let port = 0.24 * w;
    let mut pane = super::salvage::bulb([0.0; 3], [2.0 * port, 0.02], glass);
    let face = quat_mul(turn, quat_x(FRAC_PI_2));
    let middle = on(0.0, 0.70 * h, 0.050);
    pane.transform.translation.0 = plus(middle, turned(face, [-port, -0.01, -port]));
    pane.transform.rotation = face;
    let mut parts = vec![
        bar([w, h, 0.05], on(0.0, h / 2.0, 0.015), leaf),
        round(1.22 * port, 0.03, on(0.0, 0.70 * h, 0.038), Coat::Chrome),
        pane,
        bar([0.74 * w, 0.30 * h, 0.02], on(0.0, 0.26 * h, 0.042), frame),
        round(0.030, 0.07, on(0.38 * w, 0.46 * h, 0.06), Coat::Chrome),
        bar([w + 0.20, 0.09, 0.09], on(0.0, h + 0.03, 0.024), frame),
    ];
    for e in [-1.0, 1.0] {
        parts.push(bar(
            [0.09, h, 0.078],
            on(e * (w / 2.0 + 0.04), h / 2.0, 0.022),
            frame,
        ));
    }
    parts
}

/// A flight of treads from `foot` up along `turn`'s front (-Z): `n` risers of
/// `rise`, each tread `run` deep and `wide` across, on two stringers.
pub(super) fn stair(
    foot: [f32; 3],
    turn: Fp4,
    n: usize,
    [rise, run, wide]: [f32; 3],
    coats: [Coat; 2],
) -> Vec<Generator> {
    let on = |x: f32, y: f32, z: f32| plus(foot, turned(turn, [x, y, z]));
    let mut parts: Vec<Generator> = (0..n)
        .map(|i| {
            let at = on(0.0, rise * (i as f32 + 1.0) - 0.05, -run * (i as f32 + 0.5));
            let size = [wide, 0.10, run + 0.06 + 0.002 * (i % 2) as f32];
            firm(tipped(slab(size, at, coats[i % 2]), turn))
        })
        .collect();
    let [n, half] = [n as f32, wide / 2.0 - 0.08];
    for x in [-half, half] {
        parts.push(rod(
            on(x, -0.05, 0.02),
            on(x, rise * n - 0.16, -run * (n - 0.35)),
            0.045,
            Coat::Steel,
        ));
    }
    parts
}
