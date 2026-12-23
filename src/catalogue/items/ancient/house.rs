//! What the painted town's houses are put together from (#972): walls with
//! real openings, eight-sided storeys, doors, windows, poles and thatch.
//!
//! Every part is authored where it stands. Walls are solid; what hangs on
//! them is not.

use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, TAU};

use crate::catalogue::items::util::{
    cone, firm, id_quat, jitter, plus, prim, quat_x, quat_y, slab, tipped, turned, worn,
};
use crate::pds::Generator;

use super::coats::Coat;
use super::relief::Relief;

/// An opening in a [`pierced`] wall, seen from its front: where its middle
/// lies along the wall, how wide it is, and its sill and its head over the
/// wall's foot.
#[derive(Clone, Copy)]
pub(super) struct Hole {
    pub x: f32,
    pub wide: f32,
    pub sill: f32,
    pub head: f32,
}

/// A wall of `size` along X on `foot`, turned by `turn`, with `holes` from
/// -X to +X cut through it.
pub(super) fn pierced(
    size: [f32; 3],
    holes: &[Hole],
    foot: [f32; 3],
    turn: f32,
    coat: Coat,
) -> Vec<Generator> {
    let [long, tall, thick] = size;
    let facing = quat_y(turn);
    let mut parts = Vec::new();
    let mut piece = |from: f32, to: f32, low: f32, high: f32, thin: f32| {
        if to - from < 0.03 || high - low < 0.03 {
            return;
        }
        let at = [(from + to) / 2.0, (low + high) / 2.0, 0.0];
        parts.push(firm(tipped(
            slab(
                [to - from, high - low, thick - thin],
                plus(foot, turned(facing, at)),
                coat,
            ),
            facing,
        )));
    };
    let mut from = -long / 2.0;
    for hole in holes {
        let [left, right] = [hole.x - hole.wide / 2.0, hole.x + hole.wide / 2.0];
        piece(from, left, 0.0, tall, 0.0);
        // Let into the piers beside them, a hair behind their face.
        piece(left - 0.03, right + 0.03, 0.0, hole.sill, 0.012);
        piece(left - 0.03, right + 0.03, hole.head, tall, 0.012);
        from = right;
    }
    piece(from, long / 2.0, 0.0, tall, 0.0);
    parts
}

/// An upright block of eight sides, a flat one to the front: `apothem` from
/// its axis to a side. Four boxes laid over one another make it.
pub(super) fn octagon(apothem: f32, tall: f32, foot: [f32; 3], coat: Coat) -> Vec<Generator> {
    let side = 2.0 * apothem * (FRAC_PI_4 / 2.0).tan();
    (0..4)
        .map(|i| {
            // Their tops lie a hair apart, or they would flicker.
            let up = tall - 0.004 * i as f32;
            firm(tipped(
                slab(
                    [side, up, 2.0 * apothem],
                    plus(foot, [0.0, up / 2.0, 0.0]),
                    coat,
                ),
                quat_y(i as f32 * FRAC_PI_4),
            ))
        })
        .collect()
}

/// A round roof that rises to a point: tiles, and ribs of round ones over
/// their joints.
pub(super) fn cap(
    radius: f32,
    rise: f32,
    ribs: usize,
    foot: [f32; 3],
    [coat, rib]: [Coat; 2],
) -> Vec<Generator> {
    let mut covers = Relief::new(1.0);
    for i in 0..ribs {
        let turn = TAU * i as f32 / ribs as f32;
        let (sin, cos) = turn.sin_cos();
        covers = covers.tube(
            rib,
            [radius * 0.985 * sin, 0.03, -radius * 0.985 * cos],
            [radius * 0.06 * sin, rise * 0.955, -radius * 0.06 * cos],
            [0.055, 0.035],
        );
    }
    vec![
        firm(prim(
            cone(radius, rise, 32, coat.into()),
            plus(foot, [0.0, rise / 2.0, 0.0]),
            id_quat(),
        )),
        covers.at(foot, id_quat()),
    ]
}

/// A panelled door in its frame, `size` the opening's, standing on `foot`
/// and facing the front once turned: two leaves of `leaf` with gold studs,
/// a frame of `frame` with a red fillet.
pub(super) fn door(
    [wide, tall]: [f32; 2],
    foot: [f32; 3],
    turn: f32,
    [leaf, frame]: [Coat; 2],
) -> Vec<Generator> {
    let facing = quat_y(turn);
    let half = wide / 2.0;
    let mut work = Relief::new(1.0);
    for e in [-1.0, 1.0] {
        work = work
            .bar(
                frame,
                [e * (half + 0.07), tall / 2.0, -0.09],
                [0.18, tall + 0.02, 0.24],
                0.0,
            )
            .bar(
                Coat::Red,
                [e * (half + 0.165), tall / 2.0 + 0.04, -0.075],
                [0.03, tall + 0.10, 0.19],
                0.0,
            );
        // Each leaf has two panels and a ring to pull.
        for (from, to) in [(0.08, 0.40), (0.47, 0.93)] {
            work = work
                .bar(
                    Coat::Gold,
                    [e * half / 2.0, tall * (from + to) / 2.0, -0.035],
                    [half * 0.76, tall * (to - from), 0.03],
                    0.0,
                )
                .bar(
                    leaf,
                    [e * half / 2.0, tall * (from + to) / 2.0, -0.045],
                    [half * 0.62, tall * (to - from) - half * 0.14, 0.03],
                    0.0,
                );
        }
        work = work.oval(
            Coat::Gold,
            [e * half * 0.15, tall * 0.435, -0.05],
            [0.045, 0.045],
            0.05,
            0.0,
        );
    }
    work = work
        .bar(
            frame,
            [0.0, tall + 0.09, -0.11],
            [wide + 0.46, 0.20, 0.29],
            0.0,
        )
        .bar(
            Coat::Red,
            [0.0, tall + 0.215, -0.10],
            [wide + 0.40, 0.05, 0.25],
            0.0,
        )
        .bar(
            frame,
            [0.0, tall + 0.28, -0.13],
            [wide + 0.62, 0.09, 0.36],
            0.0,
        )
        .bar(
            Coat::Black,
            [0.0, tall / 2.0, -0.026],
            [0.02, tall, 0.02],
            0.0,
        );
    let mid = plus(foot, turned(facing, [0.0, tall / 2.0, 0.03]));
    vec![
        firm(tipped(
            slab([wide + 0.04, tall + 0.02, 0.10], mid, leaf),
            facing,
        )),
        work.at(foot, facing),
    ]
}

/// A small window: a frame round an opening in a wall, a lattice in it, and
/// a room behind that is lit from dusk. `at` is its middle on the wall's
/// face.
pub(super) fn window(
    [wide, tall]: [f32; 2],
    at: [f32; 3],
    turn: f32,
    [frame, lattice]: [Coat; 2],
) -> Generator {
    let mut work = Relief::new(1.0).bar(Coat::Room, [0.0; 3], [wide, tall, 0.04], 0.0);
    for e in [-1.0, 1.0] {
        work = work
            .bar(
                frame,
                [e * (wide / 2.0 + 0.04), 0.0, -0.03],
                [0.10, tall + 0.18, 0.14],
                0.0,
            )
            .bar(
                frame,
                [0.0, e * (tall / 2.0 + 0.045), -0.035],
                [wide + 0.26, 0.10, 0.16],
                0.0,
            );
    }
    let bars = (wide / 0.16).round().max(2.0) as usize;
    for i in 1..bars {
        let x = wide * (i as f32 / bars as f32 - 0.5);
        work = work.bar(lattice, [x, 0.0, -0.045], [0.028, tall, 0.03], 0.0);
    }
    let rows = (tall / 0.20).round().max(2.0) as usize;
    for i in 1..rows {
        let y = tall * (i as f32 / rows as f32 - 0.5);
        work = work.bar(lattice, [0.0, y, -0.055], [wide, 0.028, 0.03], 0.0);
    }
    work.at(at, quat_y(turn))
}

/// Poles side by side from `a`, each next one `step` further, all as long
/// and as steep as from `a` to `b`: rafters, roof logs, a ladder's rungs.
/// No two are quite as long.
pub(super) fn poles(
    a: [f32; 3],
    b: [f32; 3],
    step: [f32; 3],
    n: usize,
    thick: f32,
    coat: Coat,
) -> Generator {
    let mut row = Relief::new(1.0);
    for i in 0..n {
        let by = step.map(|along| along * i as f32);
        let longer = 0.03 * jitter(i, 41);
        let run = [0, 1, 2].map(|k| (b[k] - a[k]) * (1.0 + longer));
        let from = by;
        let to = plus(by, run);
        let r = thick * (1.0 + 0.12 * jitter(i, 43));
        row = row.tube(coat, from, to, [r, r * 0.86]);
    }
    row.at(a, id_quat())
}

/// A mat of reeds laid over poles: `size` its width, thickness and depth,
/// its middle at `at`, sloping down to the front by `slope`. Three layers,
/// none quite over the next, and a fringe along the front.
pub(super) fn thatch([wide, thick, deep]: [f32; 3], at: [f32; 3], slope: f32) -> Vec<Generator> {
    let lean = quat_x(-slope);
    let mut parts: Vec<Generator> = (0..3)
        .map(|i| {
            let i = i as f32;
            let by = [
                0.05 * (i - 1.0),
                thick * (0.34 * i - 0.34),
                0.07 * (i - 1.0),
            ];
            tipped(
                worn(
                    [wide - 0.13 * i, thick * 0.38, deep - 0.16 * i],
                    0.03,
                    plus(at, turned(lean, by)),
                    Coat::Reed,
                ),
                lean,
            )
        })
        .collect();
    let mut fringe = Relief::new(1.0);
    let n = (wide / 0.13) as usize;
    for i in 0..n {
        let x = wide * ((i as f32 + 0.5) / n as f32 - 0.5);
        let long = 0.20 + 0.06 * jitter(i, 17);
        fringe = fringe.tube(
            Coat::Straw,
            [x, 0.0, 0.10],
            [x + 0.03 * jitter(i, 19), -0.05, -long],
            [0.030, 0.014],
        );
    }
    let front = plus(at, turned(lean, [0.0, -thick * 0.2, -deep / 2.0]));
    parts.push(fringe.at(front, lean));
    parts
}

/// The turn of side `i` of `n` round a tower, side 0 to the front, and the
/// middle of that side `out` from the axis at height `y`.
pub(super) fn side(i: usize, n: usize, out: f32, y: f32) -> (f32, [f32; 3]) {
    let turn = TAU * i as f32 / n as f32;
    (turn, turned(quat_y(turn), [0.0, y, -out]))
}

/// The quarter turns that face a wall to the left and to the right.
pub(super) const LEFT: f32 = FRAC_PI_2;
pub(super) const RIGHT: f32 = -FRAC_PI_2;
