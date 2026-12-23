//! Rune Gateway - the Nordic theme's own gate. Two painted rune stones, a
//! serpent winding up each with an epitaph on its body, bear a braided beam
//! on which two beasts turn their backs to one another; over it stand the
//! jaws of a whale, tip to tip, as at the way down to a harbour.
//!
//! The veil's edges lie in the stones, the beam and the threshold.

use std::f32::consts::PI;

use crate::catalogue::items::util::{
    attach, battered, boss, cushion, firm, footing, id_quat, jitter, limb, nest, prim, quat_y,
    slab, worn,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::{Fp3, Generator, GeneratorKind};
use crate::seeded_defaults::ThemeArchetype;

use super::arms::torch;
use super::beasts::{HONEYED, bird, dragon};
use super::carving::{Braid, Carving, curl, ribbon};
use super::coats::Coat;
use super::green::grass;

pub struct NordicGateway;

impl CatalogueEntry for NordicGateway {
    fn slug(&self) -> &'static str {
        "nordic_gateway"
    }
    fn name(&self) -> &'static str {
        "Rune Gateway"
    }
    fn description(&self) -> &'static str {
        "Two red-painted rune stones under a braided beam with two beasts, a whale's jaws arching over them."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Gateway
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Nordic]
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 3.5,
            min_spawn_dist: 8.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// Half the opening at its foot, the threshold's top and the beam's
/// underside.
const HALF: f32 = 1.32;
const SILL: f32 = 0.30;
const BEAM: f32 = 4.05;
/// A stone's width, and the plane of its front.
const STONE: f32 = 0.98;
const FRONT: f32 = -0.36;

/// One rune stone at the side `e`: its face, the serpent that climbs it, and
/// a whirl at its foot.
fn stone(e: f32) -> Vec<Generator> {
    let x = e * (HALF + STONE / 2.0);
    let mut parts = vec![
        firm(battered(
            [STONE, BEAM - SILL + 0.20, 0.72],
            [x, SILL - 0.05, 0.0],
            [0.02, 0.10],
            0.07,
            Coat::Granite,
        )),
        // A heap of stones holds its foot.
        firm(cushion(
            [0.34, 0.34, 0.62],
            [0.7, 0.7],
            [8, 14],
            [x + e * 0.62, SILL + 0.10, 0.05],
            Coat::Granite,
        )),
    ];
    // The stone leans back a little: its front recedes as it rises.
    let lean = |y: f32| 0.036 * (y - SILL) / (BEAM - SILL);
    let line: Vec<[f32; 3]> = (0..13)
        .map(|i| {
            let t = i as f32 / 12.0;
            let y = SILL + 0.72 + 2.55 * t;
            let swing = 0.235 * (PI * 2.0 * 1.25 * t + 0.4).sin() * e;
            [x + swing, y, -lean(y)]
        })
        .collect();
    parts.push(ribbon(&line, FRONT, [0.105, 0.050], Coat::Red));
    // Its head looks down at who comes in, its tail curls at the foot.
    let [hx, hy, _] = line[12];
    parts.push(ribbon(
        &[
            [hx, hy - 0.04, 0.03],
            [hx - e * 0.10, hy + 0.16, 0.03],
            [hx - e * 0.26, hy + 0.17, 0.03],
            [hx - e * 0.36, hy + 0.04, 0.03],
        ],
        FRONT,
        [0.115, 0.065],
        Coat::Red,
    ));
    let [tx, ty, _] = line[0];
    parts.push(curl(
        [tx + e * 0.02, ty - 0.24, FRONT - 0.015],
        [0.21, 0.050],
        PI / 2.0,
        if e > 0.0 { 1.2 } else { -1.2 },
        Coat::Red,
    ));
    let mut c = Carving::new();
    let mut path: Vec<[f32; 2]> = line[1..12].iter().map(|[x, y, _]| [*x, *y]).collect();
    // Read upward on one stone, down the other.
    if e > 0.0 {
        path.reverse();
    }
    c.runes(
        Coat::Chalk,
        if e > 0.0 {
            "bruniTuisi:kuTum"
        } else {
            "uarTi:hrafnZ:uiTi"
        },
        &path,
        FRONT - 0.052,
        [0.155, 0.021],
    );
    c.plate(
        Coat::Chalk,
        [hx - e * 0.18, hy + 0.17, FRONT - 0.100],
        [0.056, 0.046],
        0.02,
    );
    c.plate(
        Coat::Black,
        [hx - e * 0.18, hy + 0.17, FRONT - 0.112],
        [0.026, 0.026],
        0.02,
    );
    // Its crest, and the fork of its tongue.
    for (k, [ox, oy, long]) in [[0.02, 0.10, 0.24], [0.12, 0.02, 0.20]]
        .into_iter()
        .enumerate()
    {
        c.stroke(
            Coat::Yellow,
            [hx + e * ox, hy + oy + 0.10, FRONT],
            [
                hx + e * (ox + long * 0.8),
                hy + oy + 0.10 + long * (0.7 - 0.5 * k as f32),
                FRONT + 0.01,
            ],
            [0.07, 0.10],
            0.8,
        );
    }
    for up in [-0.16, -0.24] {
        c.stroke(
            Coat::Yellow,
            [hx - e * 0.37, hy - 0.02, FRONT],
            [hx - e * (0.24 - up * 0.6), hy + up, FRONT + 0.005],
            [0.028, 0.09],
            0.6,
        );
    }

    parts.push(c.at([0.0; 3], id_quat()));
    // What one sees going home: a sun wheel, and a ship under sail.
    let mut back = Carving::new();
    let y = SILL + 2.55;
    back.plate(Coat::Red, [0.0, y, -0.325], [0.36, 0.36], 0.06);
    back.plate(Coat::Chalk, [0.0, y, -0.336], [0.29, 0.29], 0.06);
    back.plate(Coat::Red, [0.0, y, -0.347], [0.12, 0.12], 0.06);
    for i in 0..8 {
        let (s, c) = (PI * i as f32 / 4.0).sin_cos();
        back.stroke(
            Coat::Red,
            [0.10 * c, y + 0.10 * s, -0.372 - 0.001 * i as f32],
            [0.30 * c, y + 0.30 * s, -0.372 - 0.001 * i as f32],
            [0.09, 0.03],
            0.7,
        );
    }
    let y = SILL + 1.15;
    for (k, [x0, y0, x1, y1]) in [
        [-0.24, 0.0, 0.24, 0.0],
        [0.22, 0.0, 0.36, 0.16],
        [0.36, 0.14, 0.34, 0.34],
        [-0.22, 0.0, -0.36, 0.16],
        [-0.36, 0.14, -0.34, 0.34],
        [0.0, 0.0, 0.0, 0.84],
    ]
    .into_iter()
    .enumerate()
    {
        back.bar(
            Coat::Red,
            [x0, y + y0, -0.352 - 0.002 * k as f32],
            [x1, y + y1, -0.352 - 0.002 * k as f32],
            [if k == 0 { 0.13 } else { 0.06 }, 0.05],
        );
    }
    for i in 0..4 {
        back.bar(
            if i % 2 == 0 { Coat::Chalk } else { Coat::Red },
            [-0.24 + 0.16 * i as f32, y + 0.30, -0.368],
            [-0.24 + 0.16 * i as f32, y + 0.74, -0.366],
            [0.155, 0.03],
        );
    }
    parts.push(back.at([x, 0.0, 0.0], quat_y(PI)));
    parts
}

/// The beam over the stones, braided front and back, red caps on its ends
/// and a beast over each stone.
fn over() -> Vec<Generator> {
    let mut parts = vec![firm(slab(
        [2.0 * (HALF + STONE) + 0.50, 0.56, 0.62],
        [0.0, BEAM + 0.28, 0.0],
        Coat::Tar(0.28),
    ))];
    for (up, coat) in [(0.02, Coat::Red), (0.54, Coat::Red)] {
        parts.push(slab(
            [2.0 * (HALF + STONE) + 0.56, 0.09, 0.70],
            [0.0, BEAM + up, 0.0],
            coat,
        ));
    }
    for face in [-1.0, 1.0] {
        for e in [-1.0, 1.0] {
            parts.extend(
                Braid {
                    from: [e * (HALF + STONE + 0.10), BEAM + 0.28, face * 0.315],
                    to: [0.0, BEAM + 0.28, face * 0.315],
                    face: [0.0, 0.0, face],
                    swing: 0.135,
                    cord: 0.044,
                    waves: 2.5,
                }
                .of(&[Coat::Yellow, Coat::Chalk]),
            );
        }
    }
    parts.push(slab(
        [0.46, 0.62, 0.74],
        [0.0, BEAM + 0.28, 0.0],
        Coat::DarkKnots,
    ));
    for (e, yaw) in [(1.0, 0.0), (-1.0, PI)] {
        parts.extend(dragon(
            [e * (HALF + 0.72), BEAM + 0.66, 0.0],
            yaw,
            1.05,
            HONEYED,
            true,
        ));
    }
    parts
}

/// The whale's jaws, from the ground outside the stones to where they meet.
fn jaws() -> Vec<Generator> {
    let mut parts = Vec::new();
    for e in [-1.0, 1.0] {
        parts.push(limb(
            &[
                [2.62, 0.10, 0.62, 0.215],
                [2.72, 1.20, 0.62, 0.165],
                [2.66, 2.60, 0.62, 0.145],
                [2.38, 4.00, 0.62, 0.130],
                [1.80, 5.20, 0.62, 0.115],
                [1.00, 6.05, 0.62, 0.100],
                [0.06, 6.52, 0.62, 0.080],
            ]
            .map(|[x, y, z, t]| [e * x, y, z + 0.015 * e, t]),
            [11, 4],
            Coat::Bone,
        ));
    }
    let mut c = Carving::new();
    for i in -2..=2 {
        c.bar(
            Coat::Rope,
            [0.055 * i as f32, 6.36, 0.62],
            [0.055 * i as f32, 6.66, 0.62],
            [0.045, 0.22],
        );
    }
    // A bronze bell between them would ring; here hangs a hammer.
    c.bar(
        Coat::Rope,
        [0.0, 5.80, 0.62],
        [0.0, 6.42, 0.62],
        [0.025, 0.025],
    );
    c.bar(
        Coat::Gilt,
        [0.0, 5.38, 0.62],
        [0.0, 5.82, 0.62],
        [0.075, 0.075],
    );
    c.bar(
        Coat::Gilt,
        [-0.20, 5.36, 0.62],
        [0.20, 5.36, 0.62],
        [0.17, 0.12],
    );
    c.stroke(
        Coat::Gilt,
        [0.0, 5.29, 0.62],
        [0.0, 5.14, 0.62],
        [0.24, 0.12],
        0.9,
    );
    parts.push(c.at([0.0; 3], id_quat()));
    parts
}

fn build_tree() -> Generator {
    let sill = firm(worn(
        [5.9, 0.62, 2.4],
        0.08,
        [0.0, SILL - 0.31, 0.0],
        Coat::Granite,
    ));
    let mut parts = Vec::new();
    for e in [-1.0, 1.0] {
        parts.extend(stone(e));
        parts.extend(torch(
            [e * (HALF + STONE + 0.02), 2.55, -0.02],
            quat_y(-e * PI / 2.0),
            2.4,
        ));
    }
    parts.extend(over());
    parts.extend(jaws());
    parts.extend(bird([0.42, BEAM + 0.585, -0.08], -2.0, 0.85, false));
    let tufts: Vec<_> = (0..16)
        .map(|i| {
            let e = if i % 2 == 0 { 1.0 } else { -1.0 };
            [
                e * (2.0 + 1.05 * (i as f32 / 16.0)),
                if i > 11 { 0.02 } else { SILL - 0.02 },
                0.85 * jitter(i, 5) - 0.15,
            ]
        })
        .collect();
    parts.extend(grass(&tufts, 0.28, 12));
    parts.push(boss(
        [0.20, 0.13, 0.17],
        [7, 10],
        [-2.45, SILL + 0.06, -0.80],
        Coat::Stone,
    ));
    // The veil: its edges lie bedded in the stones, the beam and the sill.
    let high = BEAM - SILL + 0.08;
    parts.push(prim(
        GeneratorKind::Gateway {
            size: Fp3([2.0 * HALF + 0.14, high, 0.40]),
        },
        [0.0, SILL - 0.04 + high / 2.0, 0.0],
        id_quat(),
    ));
    let mut gate = nest(sill, parts);
    attach(&mut gate, footing(5.6, 2.1, [0.0, 0.0], 3.5));
    gate
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The functional zone must survive assembly - a gateway without its
    /// `GeneratorKind::Gateway` child is furniture, not a gate.
    #[test]
    fn build_carries_exactly_one_gateway_zone() {
        fn count_zones(node: &Generator) -> usize {
            let own = matches!(node.kind, GeneratorKind::Gateway { .. }) as usize;
            own + node.children.iter().map(count_zones).sum::<usize>()
        }
        assert_eq!(count_zones(&NordicGateway.build("")), 1);
    }
}
