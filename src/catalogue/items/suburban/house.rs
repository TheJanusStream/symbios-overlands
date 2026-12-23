//! How the set builds a house (#972): the roof laid in trays, the picture
//! window with its curtains drawn aside, the front door with three lights,
//! the lamp beside it.
//!
//! A tray is a plane of white board with its own covering let into it, a
//! hand narrower all round, so that every roof of the set shows the same
//! white line to the street. Butterfly, folded plate and prow are trays laid
//! from point to point.

use std::collections::HashMap;
use std::f32::consts::FRAC_PI_2;

use crate::catalogue::items::fx::light::{Lamp, lit};
use crate::catalogue::items::util::{
    boss, drum, firm, id_quat, limb, numbers, plus, prim, quat_mul, quat_y, quat_z, slab, tipped,
    tooth, worn,
};
use crate::pds::{Fp3, Generator, GeneratorKind};

use super::coats::Coat;
use super::garden::{cutout, starburst, stood};

/// How thick a tray's board is, and how far its covering stands in from its
/// edge.
const BOARD: f32 = 0.16;
const LINE: f32 = 0.09;

/// A tray from one point of the front elevation to another, from `front` to
/// `back` along Z: its board and the covering on it. The points are on its
/// underside.
pub(super) fn tray(
    from: [f32; 2],
    to: [f32; 2],
    [front, back]: [f32; 2],
    skin: Coat,
) -> Vec<Generator> {
    let [run, rise] = [to[0] - from[0], to[1] - from[1]];
    let long = run.hypot(rise);
    let turn = quat_z(rise.atan2(run));
    let mid = [(from[0] + to[0]) / 2.0, (from[1] + to[1]) / 2.0];
    let up = [-rise / long, run / long];
    let at = |over: f32| {
        [
            mid[0] + up[0] * over,
            mid[1] + up[1] * over,
            (front + back) / 2.0,
        ]
    };
    let deep = back - front;
    // Turned a quarter, so that its courses lie across the fall.
    let sheet = slab(
        [deep - 2.0 * LINE, 0.09, long - 2.0 * LINE],
        at(BOARD - 0.005),
        skin,
    );
    vec![
        firm(tipped(
            slab([long, BOARD, deep], at(BOARD / 2.0), Coat::White),
            turn,
        )),
        firm(tipped(sheet, quat_mul(turn, quat_y(FRAC_PI_2)))),
    ]
}

/// A tray that runs along X from `left` to `right` and climbs toward the
/// back or the front: its points are how far out in front they are, and how
/// high.
pub(super) fn slope(
    from: [f32; 2],
    to: [f32; 2],
    [left, right]: [f32; 2],
    skin: Coat,
) -> Vec<Generator> {
    // Drawn along X as every tray is, then turned so that +X looks forward.
    let (from, to) = if from[0] <= to[0] {
        (from, to)
    } else {
        (to, from)
    };
    stood(tray(from, to, [left, right], skin), [0.0; 3], LEFT)
}

/// The outline of a pane under a slope that falls to the right, one that
/// falls to the left, and one under a gable.
pub(super) const FALLS_RIGHT: [[f32; 2]; 3] = [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]];
pub(super) const FALLS_LEFT: [[f32; 2]; 3] = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0]];
pub(super) const GABLE: [[f32; 2]; 3] = [[0.0, 0.0], [1.0, 0.0], [0.5, 1.0]];

/// Glass cut to `outline` over the wall from `from` to `to`, `rise` high,
/// its middle at `z`.
pub(super) fn high_glass(
    outline: &[[f32; 2]],
    [from, to]: [f32; 2],
    foot: f32,
    rise: f32,
    z: f32,
) -> Generator {
    let at = [(from + to) / 2.0, foot + rise / 2.0, z];
    cutout(outline, [to - from, rise], at, id_quat(), Coat::Pane)
}

/// A window `w` by `h` about its own middle on a wall that faces the front:
/// `panes` across, and curtains drawn aside if it has any.
pub(super) fn window([w, h]: [f32; 2], panes: usize, curtains: Option<Coat>) -> Vec<Generator> {
    let mut parts = vec![
        slab([w, h, 0.06], [0.0, 0.0, -0.01], Coat::Pane),
        slab(
            [w + 0.16, 0.08, 0.12],
            [0.0, h / 2.0 + 0.04, -0.04],
            Coat::White,
        ),
        slab(
            [w + 0.32, 0.07, 0.22],
            [0.0, -h / 2.0 - 0.035, -0.07],
            Coat::White,
        ),
    ];
    for s in [-1.0, 1.0] {
        parts.push(slab(
            [0.08, h, 0.115],
            [s * (w / 2.0 + 0.04), 0.0, -0.04],
            Coat::White,
        ));
        if let Some(coat) = curtains {
            let wide = (w * 0.17).min(0.42);
            parts.push(slab(
                [wide, h - 0.02, 0.03],
                [s * (w / 2.0 - wide / 2.0 - 0.01), 0.0, -0.045],
                coat,
            ));
        }
    }
    for i in 1..panes {
        let x = w * (i as f32 / panes as f32 - 0.5);
        parts.push(slab([0.045, h, 0.08], [x, 0.0, -0.05], Coat::White));
    }
    parts
}

/// A front door about the middle of its foot, in a wall that faces the
/// front: a leaf in a strong paint, three lights up its slope, and a small
/// starburst round the knob.
pub(super) fn door(coat: Coat) -> Vec<Generator> {
    let mut parts = vec![
        firm(slab([0.96, 2.08, 0.10], [0.0, 1.04, -0.01], coat)),
        slab([1.20, 0.11, 0.16], [0.0, 2.135, -0.05], Coat::White),
    ];
    for s in [-1.0, 1.0] {
        parts.push(slab(
            [0.11, 2.08, 0.155],
            [s * 0.535, 1.04, -0.05],
            Coat::White,
        ));
    }
    for i in 0..3 {
        let [x, y] = [-0.24 + 0.24 * i as f32, 1.70 - 0.24 * i as f32];
        parts.push(slab([0.20, 0.20, 0.05], [x, y, -0.05], Coat::Pane));
    }
    parts.extend(starburst(
        0.17,
        [0.30, 0.94, -0.075],
        Coat::Chrome,
        Coat::Chrome,
    ));
    parts
}

/// A porch lamp on a wall that faces the front: a cone of light under a
/// little hat, `over` metres over its step.
pub(super) fn porch_lamp(over: f32) -> Vec<Generator> {
    vec![
        slab([0.10, 0.18, 0.05], [0.0, 0.05, -0.02], Coat::Iron),
        limb(
            &[[0.0, 0.10, -0.03, 0.014], [0.0, 0.15, -0.20, 0.012]],
            [6, 2],
            Coat::Iron,
        ),
        tooth(0.11, 0.10, 14, [0.0, 0.10, -0.20], Coat::White),
        lit(
            tooth(0.085, 0.26, 12, [0.0, -0.05, -0.20], Coat::Lamp),
            Lamp::Bulb { over },
        ),
    ]
}

/// The shaft of a chimney on `foot`, drawn by a grammar under the name a
/// seeded world looks for when it lights the smoke of a hearth
/// (`measure::CHIMNEY_MESHES`).
pub(super) fn shaft([w, h, d]: [f32; 3], foot: [f32; 3], coat: Coat) -> Generator {
    let size = numbers(&[w, h, d]);
    let rules = format!("Lot --> Size({size}) Mat(\"A\") I(\"Chimney\")");
    let kind = GeneratorKind::Shape {
        grammar_source: rules,
        root_rule: "Lot".to_string(),
        footprint: Fp3([w, 0.0, d]),
        seed: 1,
        materials: HashMap::from([("A".to_string(), coat.into())]),
        round_meshes: Vec::new(),
        solid_meshes: vec!["Chimney".to_string()],
    };
    prim(kind, plus(foot, [-w / 2.0, 0.0, -d / 2.0]), id_quat())
}

/// A chimney of split sandstone standing on `foot`, its cap and two pots.
pub(super) fn chimney(size: [f32; 3], foot: [f32; 3]) -> Vec<Generator> {
    let [w, h, d] = size;
    let up = |y: f32| plus(foot, [0.0, y, 0.0]);
    let mut parts = vec![
        shaft(size, foot, Coat::Sandstone),
        slab([w + 0.16, 0.10, d + 0.16], up(h + 0.03), Coat::White),
    ];
    for s in [-1.0, 1.0] {
        let at = plus(up(h + 0.22), [s * w * 0.24, 0.0, 0.0]);
        parts.push(drum(0.11, 0.32, 10, at, Coat::Iron));
    }
    parts
}

/// Letters nobody can read: the house's number, `count` little bars and
/// rings on a wall that faces the front.
pub(super) fn number_plate(coat: Coat) -> Vec<Generator> {
    [[-0.12, 0.05], [0.0, 0.10], [0.12, 0.05]]
        .map(|[x, wide]| slab([wide, 0.16, 0.03], [x, 0.0, -0.015], coat))
        .to_vec()
}

/// A television aerial on its mast, `h` high over `foot`.
pub(super) fn aerial(h: f32, foot: [f32; 3]) -> Vec<Generator> {
    let rod = |a: [f32; 3], b: [f32; 3], r: f32| {
        let [a, b] = [plus(foot, a), plus(foot, b)];
        limb(
            &[[a[0], a[1], a[2], r], [b[0], b[1], b[2], r]],
            [5, 2],
            Coat::Iron,
        )
    };
    let mut parts = vec![
        rod([0.0, 0.0, 0.0], [0.0, h, 0.0], 0.016),
        rod([0.0, h - 0.06, -0.55], [0.0, h - 0.06, 0.55], 0.012),
    ];
    for (i, z) in [-0.5, -0.25, 0.0, 0.25, 0.5].into_iter().enumerate() {
        let half = 0.30 + 0.05 * i as f32;
        parts.push(rod([-half, h - 0.05, z], [half, h - 0.05, z], 0.010));
    }
    parts
}

/// A gas bottle, a dustbin, a barrel's cousin: a round-shouldered can.
pub(super) fn can(r: f32, h: f32, foot: [f32; 3], coat: Coat) -> Vec<Generator> {
    vec![
        firm(drum(r, h * 0.8, 14, plus(foot, [0.0, h * 0.4, 0.0]), coat)),
        boss(
            [r, h * 0.2, r],
            [6, 14],
            plus(foot, [0.0, h * 0.8, 0.0]),
            coat,
        ),
    ]
}

/// A doormat and a pair of milk bottles: somebody is expected.
pub(super) fn doorstep() -> Vec<Generator> {
    let mut parts = vec![worn(
        [0.80, 0.03, 0.45],
        0.01,
        [0.0, 0.015, -0.30],
        Coat::Wood,
    )];
    for x in [0.52, 0.64] {
        parts.push(drum(0.045, 0.20, 10, [x, 0.10, -0.12], Coat::White));
    }
    parts
}

/// The four ways a wall of a house may face, as turns about Y.
pub(super) const FRONT: f32 = 0.0;
pub(super) const LEFT: f32 = FRAC_PI_2;
pub(super) const RIGHT: f32 = -FRAC_PI_2;
pub(super) const REAR: f32 = std::f32::consts::PI;

/// [`window`] with its middle at `at` on a wall that faces `yaw`.
pub(super) fn window_at(
    at: [f32; 3],
    yaw: f32,
    size: [f32; 2],
    panes: usize,
    curtains: Option<Coat>,
) -> Vec<Generator> {
    stood(window(size, panes, curtains), at, yaw)
}
