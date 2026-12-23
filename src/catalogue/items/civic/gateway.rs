//! Civic Gateway - the plain gate that any theme may fall back on (#972):
//! two piers, one long stone across them, and over it a sweep of bronze.
//!
//! It is given no theme of its own, so it is made of what every settlement
//! has had: weathered limestone, with the one profile of this folder (a
//! bead under a cove) at foot and head, and bronze gone green. The stone is
//! left plain because it is good; all the ornament is the overthrow, two
//! long scrolls that lean on each other and hold a bud between them, which
//! is what one sees of the gate from afar, against the sky. Two lanterns
//! hang before the piers. Under the lintel swallows have built.
//!
//! The veil fills the opening between the piers. Every edge of it lies a
//! hand deep in stone (`catalogue::items::gateway_fit` measures it).

use std::f32::consts::PI;

use crate::catalogue::items::fx::light::{Lamp, lit};
use crate::catalogue::items::solarpunk::plants::{Garden, Plant};
use crate::catalogue::items::util::{
    assemble, battered, boss, firm, footing, hoop, id_quat, limb, prim, quat_z, round_x, slab,
    thrown, tipped, worn,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::{Fp3, Generator, GeneratorKind};

use super::coats::Coat;
use super::craft::{bud, curl};
use super::life::{self, Bird};

/// Half the opening, and the middle of a pier.
const MOUTH: f32 = 1.50;
const PIER: f32 = 1.97;
/// The forecourt's top, the threshold's, and the lintel's underside.
const COURT: f32 = 0.20;
const SILL: f32 = 0.24;
const LINTEL: f32 = 4.16;

pub struct CivicGateway;

impl CatalogueEntry for CivicGateway {
    fn slug(&self) -> &'static str {
        "civic_gateway"
    }
    fn name(&self) -> &'static str {
        "Civic Gateway"
    }
    fn description(&self) -> &'static str {
        "Two stone piers, one long lintel and a sweep of green bronze. Swallows nest in it."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Gateway
    }
    // themes() stays empty: this is the cross-theme fallback gate, reached by
    // slug when a room's theme ships no bespoke gateway of its own.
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

/// One pier: plinth, foot with its bead, a shaft that leans in by a hair,
/// and the head that takes the lintel.
fn pier(side: f32) -> Vec<Generator> {
    let x = side * PIER;
    let ring = |wide: f32, deep: f32, [low, high]: [f32; 2], edge: f32| {
        firm(worn(
            [wide, high - low, deep],
            edge,
            [x, (low + high) / 2.0, 0.0],
            Coat::Stone,
        ))
    };
    vec![
        ring(1.10, 1.20, [COURT - 0.05, 0.520], 0.020),
        ring(1.04, 1.14, [0.500, 0.590], 0.040),
        ring(0.98, 1.08, [0.580, 0.665], 0.020),
        firm(battered(
            [0.92, 3.10, 1.02],
            [x, 0.650, 0.0],
            [0.030, 0.040],
            0.045,
            Coat::Stone,
        )),
        ring(0.955, 1.045, [3.560, 3.625], 0.030),
        ring(0.980, 1.080, [3.740, 3.845], 0.040),
        ring(1.045, 1.150, [3.835, 3.985], 0.020),
        ring(0.985, 1.095, [3.975, LINTEL + 0.03], 0.012),
    ]
}

/// The bronze over the lintel, drawn once and mirrored. The fallback
/// monument wears it as well.
pub(super) fn overthrow(foot: f32) -> Vec<Generator> {
    let mut parts = Vec::new();
    for side in [-1.0_f32, 1.0] {
        let bar = |path: &[[f32; 2]], thick: [f32; 2]| {
            let last = (path.len() - 1) as f32;
            let stations: Vec<[f32; 4]> = path
                .iter()
                .enumerate()
                .map(|(i, [x, y])| {
                    let t = i as f32 / last;
                    [
                        side * x,
                        foot + y,
                        0.0,
                        thick[0] + (thick[1] - thick[0]) * t,
                    ]
                })
                .collect();
            limb(&stations, [7, 3], Coat::Patina)
        };
        // The long scroll: a curl on the pier, a sweep up to the middle.
        let mut long: Vec<[f32; 2]> =
            curl([1.985, 0.285], [0.090, 0.275], [5.6, -PI * 0.5], 8).collect();
        long.extend([
            [1.62, 0.055],
            [1.24, 0.170],
            [0.86, 0.400],
            [0.52, 0.700],
            [0.24, 0.930],
            [0.055, 1.020],
        ]);
        parts.push(bar(&long, [0.026, 0.040]));
        // The short one under it, curled the other way.
        let mut short = vec![[1.30, 0.035], [1.00, 0.110], [0.72, 0.265]];
        short.extend(curl([0.420, 0.290], [0.235, 0.070], [1.75, 7.6], 10));
        parts.push(bar(&short, [0.028, 0.020]));
        // A leaf where the two part.
        parts.push(tipped(
            boss(
                [0.050, 0.170, 0.026],
                [7, 9],
                [side * 1.02, foot + 0.375, 0.0],
                Coat::Patina,
            ),
            quat_z(side * 0.98),
        ));
        parts.push(boss(
            [0.052; 3],
            [7, 10],
            [side * 1.985, foot + 0.285, 0.0],
            Coat::Bronze,
        ));
        parts.push(boss(
            [0.044; 3],
            [7, 10],
            [side * 0.420, foot + 0.290, 0.0],
            Coat::Bronze,
        ));
    }
    parts.push(limb(
        &[
            [0.0, foot - 0.02, 0.0, 0.042],
            [0.0, foot + 0.55, 0.0, 0.034],
            [0.0, foot + 1.03, 0.0, 0.040],
        ],
        [8, 2],
        Coat::Patina,
    ));
    parts.push(hoop(
        [0.068, 0.028],
        [6, 14],
        [0.0, foot + 1.015, 0.0],
        Coat::Bronze,
    ));
    parts.push(bud([0.0, foot + 1.02, 0.0], 0.44, Coat::Patina));
    parts
}

/// A lantern on a bronze arm before a pier.
fn lantern(side: f32) -> Vec<Generator> {
    let (x, y, z) = (side * PIER, 2.72, -0.83);
    let glass = thrown(
        &[
            (0.0, 0.0),
            (0.075, 0.0),
            (0.118, 0.080),
            (0.138, 0.175),
            (0.134, 0.265),
            (0.118, 0.330),
            (0.0, 0.330),
        ],
        16,
        [x, y - 0.165, z],
        Coat::Lamp,
    );
    let mut parts = vec![
        lit(glass, Lamp::Bulb { over: y }),
        thrown(
            &[
                (0.0, 0.0),
                (0.155, 0.0),
                (0.190, 0.008),
                (0.170, 0.036),
                (0.100, 0.085),
                (0.060, 0.140),
                (0.068, 0.160),
                (0.038, 0.195),
                (0.0, 0.200),
            ],
            16,
            [x, y + 0.155, z],
            Coat::Patina,
        ),
        thrown(
            &[
                (0.0, 0.0),
                (0.022, 0.008),
                (0.032, 0.040),
                (0.018, 0.065),
                (0.068, 0.095),
                (0.100, 0.122),
                (0.080, 0.138),
                (0.0, 0.138),
            ],
            14,
            [x, y - 0.292, z],
            Coat::Patina,
        ),
        boss(
            [0.095, 0.135, 0.040],
            [7, 12],
            [x, y + 0.120, -0.505],
            Coat::Patina,
        ),
        tipped(
            hoop([0.032, 0.012], [5, 10], [x, y + 0.375, z], Coat::Patina),
            round_x(),
        ),
    ];
    for k in 0..4 {
        let (s, c) = (k as f32 * PI / 2.0 + PI / 4.0).sin_cos();
        let rib = [
            (0.098, -0.170),
            (0.142, -0.040),
            (0.150, 0.065),
            (0.134, 0.165),
        ]
        .map(|(r, up)| [x + r * c, y + up, z + r * s, 0.012]);
        parts.push(limb(&rib, [4, 2], Coat::Patina));
    }
    // The arm: out of the pier, up, over and down in a hook.
    let mut arm = vec![
        [-0.480, y + 0.070],
        [-0.560, y + 0.150],
        [-0.585, y + 0.330],
    ];
    arm.extend(curl([-0.715, y + 0.440], [0.130, 0.125], [0.2, 3.0], 5));
    arm.extend([
        [-0.838, y + 0.390],
        [-0.870, y + 0.420],
        [-0.850, y + 0.455],
    ]);
    let stations: Vec<[f32; 4]> = arm.iter().map(|[z, y]| [x, *y, *z, 0.017]).collect();
    parts.push(limb(&stations, [6, 2], Coat::Patina));
    parts
}

/// The swallows' nest in the corner under the lintel, behind the veil, with
/// three open bills over its rim, and one of the parents on the pier's head.
fn swallows() -> Vec<Generator> {
    let at = [MOUTH - 0.010, LINTEL - 0.075, 0.415];
    let mud = Coat::Paint([0.36, 0.265, 0.170]);
    let mut parts = vec![
        boss([0.095, 0.080, 0.085], [7, 12], at, mud),
        boss(
            [0.074, 0.016, 0.066],
            [4, 10],
            [at[0] - 0.012, at[1] + 0.060, at[2]],
            Coat::Dark,
        ),
    ];
    for (dx, dz) in [(-0.062, -0.028), (-0.074, 0.008), (-0.058, 0.040)] {
        let head = [at[0] + dx, at[1] + 0.068, at[2] + dz];
        parts.push(boss(
            [0.018, 0.017, 0.016],
            [5, 7],
            head,
            Coat::Paint(Bird::SWALLOW.back),
        ));
        parts.push(tipped(
            boss(
                [0.016, 0.010, 0.012],
                [4, 6],
                [head[0] - 0.018, head[1] + 0.006, head[2]],
                Coat::Paint([0.90, 0.50, 0.06]),
            ),
            quat_z(-0.35),
        ));
    }
    parts.extend(life::bird(
        [-2.30, 3.985, -0.545],
        0.45,
        0.19,
        Bird::SWALLOW,
    ));
    parts
}

fn build_tree() -> Generator {
    let mut parts = vec![
        firm(worn(
            [5.70, 0.44, 2.80],
            0.030,
            [0.0, COURT - 0.22, 0.0],
            Coat::DarkStone,
        )),
        footing(5.40, 2.50, [0.0, 0.0], 3.5),
        firm(worn(
            [MOUTH * 2.0 + 0.10, 0.30, 1.44],
            0.018,
            [0.0, SILL - 0.15, 0.0],
            Coat::Stone,
        )),
    ];
    for side in [-1.0, 1.0] {
        parts.extend(pier(side));
    }
    // The long stone, its two beads, and the sill the bronze stands on.
    for (wide, deep, [low, high], edge) in [
        (5.02, 1.05, [LINTEL, 4.690], 0.030),
        (5.10, 1.13, [4.655, 4.735], 0.036),
        (5.22, 1.25, [4.725, 4.870], 0.022),
        (4.86, 0.72, [4.840, 4.945], 0.025),
    ] {
        parts.push(firm(worn(
            [wide, high - low, deep],
            edge,
            [0.0, (low + high) / 2.0, 0.0],
            Coat::Stone,
        )));
    }
    // One line cut along the lintel, front and back, and it is enough.
    for z in [-0.526, 0.526] {
        parts.push(slab([4.55, 0.030, 0.016], [0.0, 4.300, z], Coat::DarkStone));
    }
    parts.extend(overthrow(4.940));
    for side in [-1.0, 1.0] {
        parts.extend(lantern(side));
    }
    parts.extend(swallows());
    // Ivy over the right pier's shoulder, down its outer side.
    let ivy = Garden::new(8)
        .with(Plant::Ivy(6.0), [2.46, 4.875, -0.30], 80.0)
        .with(Plant::Ivy(8.0), [2.50, 4.875, 0.05], 95.0)
        .with(Plant::Ivy(4.0), [2.20, 4.875, -0.52], 8.0)
        .with(Plant::Ivy(5.0), [2.46, 4.875, 0.36], 120.0);
    parts.push(ivy.grown());
    // The walk-in zone (#1006): it fills the mouth and hides its edges in
    // pier, lintel and threshold.
    parts.push(prim(
        GeneratorKind::Gateway {
            size: Fp3([MOUTH * 2.0 + 0.12, LINTEL + 0.06 - (SILL - 0.06), 0.62]),
        },
        [0.0, (LINTEL + 0.06 + SILL - 0.06) / 2.0, 0.0],
        id_quat(),
    ));
    assemble(parts)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The functional zone must survive assembly - a gateway without its
    /// `GeneratorKind::Gateway` child is furniture, not a gate.
    #[test]
    fn build_carries_exactly_one_gateway_zone() {
        fn zones(node: &Generator) -> usize {
            let own = matches!(node.kind, GeneratorKind::Gateway { .. }) as usize;
            own + node.children.iter().map(zones).sum::<usize>()
        }
        assert_eq!(zones(&CivicGateway.build("")), 1);
    }
}
