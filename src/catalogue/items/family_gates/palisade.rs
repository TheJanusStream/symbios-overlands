//! Palisade Gateway - a family gate for the timber north (#1796), stood by
//! Norse and medieval worlds beside their own. The gate of a stockade: two
//! towers of hewn logs, notched at their corners, under steep scale roofs with
//! pennants; a walkway over the way behind a parapet of painted points, a
//! braided lintel under it, a torch on each tower and a run of sharpened
//! stakes off either side.
//!
//! `themes()` stays empty, as `civic_gateway`'s does: the gate reaches the
//! Nordic and medieval pools through `kindred_gates`.

use std::f32::consts::PI;

use crate::catalogue::items::nordic::arms::torch;
use crate::catalogue::items::nordic::carving::{Braid, Carving};
use crate::catalogue::items::nordic::coats::Coat;
use crate::catalogue::items::nordic::roofs::{beam, pennant};
use crate::catalogue::items::util::{
    attach, boss, cuboid_tapered, drum, firm, footing, id_quat, limb, nest, prim, slab, turning,
    windblown, worn,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::{Fp3, Generator, GeneratorKind};

pub struct PalisadeGateway;

impl CatalogueEntry for PalisadeGateway {
    fn slug(&self) -> &'static str {
        "palisade_gateway"
    }
    fn name(&self) -> &'static str {
        "Palisade Gateway"
    }
    fn description(&self) -> &'static str {
        "Two notched log towers under steep scale roofs, a walkway of painted points and a braided lintel between."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Gateway
    }
    fn footprint(&self) -> Footprint {
        super::gate_footprint()
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// Half the opening between the towers' inner faces (m).
const HALF_OPENING: f32 = 1.4;
/// Top of the plank causeway through the gate.
const SILL_TOP: f32 = 0.3;
/// Underside of the carved lintel, the head of the opening.
const LINTEL_UNDER: f32 = 3.65;
/// Top of the walkway deck.
const DECK_TOP: f32 = 4.3;
/// Top of the towers' walls, under their roofs.
const TOWER_TOP: f32 = 5.25;
/// A tower's width and depth, and its middle on X.
const TOWER: [f32; 2] = [1.26, 1.60];
const TOWER_X: f32 = HALF_OPENING + TOWER[0] / 2.0;

/// Both towers: a body of laid logs whose notched ends stand out at the
/// corners, a jettied head, a roof in two flights, and what flies on it.
fn towers() -> Vec<Generator> {
    let mut parts = Vec::new();
    let mut ends = Carving::new();
    for k in 0..9 {
        // The logs of one pair of walls lie half a log over the other's.
        let y = SILL_TOP + 0.26 + 0.42 * k as f32;
        for f in [-1.0, 1.0] {
            let z = f * (TOWER[1] / 2.0 - 0.13);
            ends.bar(
                Coat::Honey,
                [-TOWER[0] / 2.0 - 0.15, y, z],
                [TOWER[0] / 2.0 + 0.15, y, z],
                [0.23, 0.22],
            );
        }
        for e in [-1.0, 1.0] {
            let x = e * (TOWER[0] / 2.0 - 0.13);
            ends.bar(
                Coat::Honey,
                [x, y + 0.21, -TOWER[1] / 2.0 - 0.15],
                [x, y + 0.21, TOWER[1] / 2.0 + 0.15],
                [0.22, 0.23],
            );
        }
    }
    // The jettied head's rail and its little windows' frames.
    for f in [-1.0, 1.0] {
        let z = f * (TOWER[1] / 2.0 + 0.16);
        ends.bar(Coat::Red, [-0.83, 4.28, z], [0.83, 4.28, z], [0.16, 0.10]);
        ends.bar(Coat::Dark, [0.0, 4.55, z], [0.0, 5.02, z], [0.24, 0.045]);
        for x in [-0.15, 0.15] {
            ends.bar(Coat::Chalk, [x, 4.50, z], [x, 5.07, z], [0.06, 0.08]);
        }
    }
    parts.push(ends.each(&[
        ([-TOWER_X, 0.0, 0.0], id_quat()),
        ([TOWER_X, 0.0, 0.0], id_quat()),
    ]));
    for e in [-1.0, 1.0] {
        let x = e * TOWER_X;
        parts.push(firm(slab(
            [TOWER[0], 4.1, TOWER[1]],
            [x, SILL_TOP + 2.0, 0.0],
            Coat::Pine(0.42),
        )));
        parts.push(firm(slab(
            [TOWER[0] + 0.32, TOWER_TOP - 4.22, TOWER[1] + 0.30],
            [x, (TOWER_TOP + 4.22) / 2.0, 0.0],
            Coat::TarStaves(0.16),
        )));
        parts.push(slab(
            [TOWER[0] + 0.92, 0.10, TOWER[1] + 0.92],
            [x, TOWER_TOP - 0.02, 0.0],
            Coat::Red,
        ));
        // A low flight and a steep one.
        for (wide, low, high, taper) in [(0.86, 0.0, 0.62, 0.48), (-0.02, 0.44, 2.05, 0.94)] {
            parts.push(firm(prim(
                cuboid_tapered(
                    [TOWER[0] + wide, high - low, TOWER[1] + wide],
                    taper,
                    Coat::Scales.into(),
                ),
                [x, TOWER_TOP + 0.03 + (low + high) / 2.0, 0.0],
                id_quat(),
            )));
        }
        let top = TOWER_TOP + 2.0;
        parts.push(drum(0.035, 1.05, 8, [x, top + 0.40, 0.0], Coat::Iron));
        parts.push(boss([0.085; 3], [8, 12], [x, top + 0.96, 0.0], Coat::Gilt));
        let hub = [x, top + 0.72, 0.0];
        parts.push(turning(
            drum(0.055, 0.32, 8, hub, Coat::Gilt),
            [0.0, 1.0, 0.0],
            windblown(16.0 + e),
            vec![pennant(hub, PI * 0.96, 1.25, Coat::Madder)],
        ));
        parts.extend(torch([x, 2.65, -TOWER[1] / 2.0 - 0.01], id_quat(), 2.9));
        // A brace from each tower up to the lintel, clear of the way.
        parts.push(beam(
            [e * (HALF_OPENING + 0.10), LINTEL_UNDER - 0.55, -0.46],
            [e * (HALF_OPENING - 0.55), LINTEL_UNDER + 0.08, -0.46],
            [0.15, 0.13],
            [0.0, 0.0, -1.0],
            Coat::Tarred,
        ));
    }
    parts
}

/// The lintel, the walkway over it and the points along both its edges.
fn walkway() -> Vec<Generator> {
    let long = 2.0 * HALF_OPENING;
    let mut parts = vec![
        firm(slab(
            [long + 0.4, 4.1 - LINTEL_UNDER, 1.0],
            [0.0, (4.1 + LINTEL_UNDER) / 2.0, 0.0],
            Coat::Red,
        )),
        firm(slab(
            [long + 0.1, DECK_TOP - 4.08, 1.86],
            [0.0, (DECK_TOP + 4.08) / 2.0, 0.0],
            Coat::Pine(0.2),
        )),
    ];
    for f in [-1.0, 1.0] {
        parts.extend(
            Braid {
                from: [HALF_OPENING + 0.05, 3.875, f * 0.505],
                to: [-HALF_OPENING - 0.05, 3.875, f * 0.505],
                face: [0.0, 0.0, f],
                swing: 0.125,
                cord: 0.040,
                waves: 3.0,
            }
            .of(&[Coat::Yellow, Coat::Chalk]),
        );
    }
    let mut points = Carving::new();
    for k in 0..9 {
        let x = 0.305 * (k as f32 - 4.0);
        let up = 0.70 + 0.05 * (k % 2) as f32;
        points.bar(
            [Coat::Tarred, Coat::Honey][k % 2],
            [x, -0.06, 0.0],
            [x, up, 0.0],
            [0.24, 0.10],
        );
        points.stroke(
            [Coat::Red, Coat::Yellow][k % 2],
            [x, up - 0.01, 0.0],
            [x, up + 0.24, 0.0],
            [0.24, 0.10],
            0.9,
        );
    }
    for y in [0.16, 0.52] {
        points.bar(
            Coat::Tarred,
            [-HALF_OPENING - 0.02, y, -0.075],
            [HALF_OPENING + 0.02, y, -0.075],
            [0.10, 0.08],
        );
    }
    parts.push(points.each(&[
        ([0.0, DECK_TOP, -0.84], id_quat()),
        (
            [0.0, DECK_TOP, 0.84],
            crate::catalogue::items::util::quat_y(PI),
        ),
    ]));
    parts
}

/// The palisade that runs off each tower's outer face: three stakes stepping
/// down away from the gate, lashed to a rail.
fn stakes() -> Vec<Generator> {
    let mut parts = Vec::new();
    let from = TOWER_X + TOWER[0] / 2.0 + 0.24;
    let mut lashes = Carving::new();
    for e in [-1.0, 1.0] {
        for (k, high) in [3.0_f32, 2.65, 2.3].into_iter().enumerate() {
            let x = e * (from + 0.27 * k as f32);
            let z = 0.02 * k as f32;
            parts.push(firm(limb(
                &[
                    [x, -0.30, z, 0.145],
                    [x, high - 0.36, z, 0.135],
                    [x, high - 0.34, z, 0.130],
                    [x, high, z, 0.012],
                ],
                [9, 2],
                if k % 2 == 0 {
                    Coat::TarStaves(0.12)
                } else {
                    Coat::Staves(0.12)
                },
            )));
            lashes.bar(
                Coat::Rope,
                [x - 0.09, 1.38, z - 0.24],
                [x + 0.09, 1.62, z - 0.24],
                [0.05, 0.05],
            );
            lashes.bar(
                Coat::Rope,
                [x - 0.09, 1.62, z - 0.244],
                [x + 0.09, 1.38, z - 0.244],
                [0.05, 0.05],
            );
        }
        parts.push(limb(
            &[
                [e * (from - 0.30), 1.52, -0.17, 0.065],
                [e * (from + 0.75), 1.48, -0.15, 0.060],
            ],
            [8, 2],
            Coat::Honey,
        ));
    }
    parts.push(lashes.at([0.0; 3], id_quat()));
    parts
}

fn build_tree() -> Generator {
    let causeway = firm(worn(
        [5.8, SILL_TOP + 0.25, 2.4],
        0.05,
        [0.0, (SILL_TOP - 0.25) / 2.0, 0.0],
        Coat::Tar(0.24),
    ));
    let mut parts = towers();
    parts.extend(walkway());
    parts.extend(stakes());
    // The walk-in zone, its edges bedded 4 cm in the towers, the lintel and
    // the causeway (#1006).
    let veil_h = LINTEL_UNDER - SILL_TOP + 0.08;
    parts.push(prim(
        GeneratorKind::Gateway {
            size: Fp3([2.0 * HALF_OPENING + 0.08, veil_h, 0.8]),
        },
        [0.0, SILL_TOP - 0.04 + veil_h * 0.5, 0.0],
        id_quat(),
    ));
    let mut gate = nest(causeway, parts);
    attach(&mut gate, footing(5.6, 2.2, [0.0, 0.0], 3.5));
    gate
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_is_a_family_gate() {
        super::super::assert_family_gate(&PalisadeGateway);
    }
}
