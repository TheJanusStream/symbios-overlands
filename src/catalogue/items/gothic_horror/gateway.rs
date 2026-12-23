//! Lychgate - the Gothic-Horror social gateway (#758). The roofed churchyard
//! gate where a coffin rested on its way: two stone piers under a steep slate
//! roof with fretted barge boards, iron leaves standing open toward the
//! visitor, and an owl on each gatepost.
//!
//! The only functional element is the [`GeneratorKind::Gateway`] zone in the
//! opening - stepping into it opens the destination picker. Its edges are
//! bedded in the piers, the lintel and the threshold.

use std::f32::consts::{FRAC_PI_2, PI};

use crate::catalogue::items::fx::light::Lamp;
use crate::catalogue::items::util::{
    attach, battered, firm, footing, id_quat, nest, prim, quat_y, quat_z, worn,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::{Fp3, Generator, GeneratorKind};
use crate::seeded_defaults::ThemeArchetype;

use super::coats::Coat;
use super::fx;
use super::haunts::{ivy, lantern, owl, raven, rose};
use super::ironwork::{cross, gate_leaf};
use super::stonework::{Window, arcade, buttress, cresting, face};
use super::tracery::{Arch, P, Tracery, foil};

/// The threshold's top, the piers' middle and half width, the lintel's
/// underside.
const FLOOR: f32 = 0.30;
const PIER: f32 = 1.66;
const HALF: f32 = 0.34;
const HEAD: f32 = 3.48;
/// Half the piers' depth, and half the roof's.
const DEEP: f32 = 0.42;
const ROOF: f32 = 1.50;
/// The roof's eaves and its ridge, out from the middle and up.
const EAVES: P = [2.55, 3.55];
const RIDGE: f32 = 6.35;

pub struct GothicHorrorGateway;

impl CatalogueEntry for GothicHorrorGateway {
    fn slug(&self) -> &'static str {
        "gothic_horror_gateway"
    }
    fn name(&self) -> &'static str {
        "Lychgate"
    }
    fn description(&self) -> &'static str {
        "Lychgate of stone and slate with fretted barge boards; iron leaves stand open and an owl sits on each post."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Gateway
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::GothicHorror]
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

/// The ornament of a pier: a blind window on each face, a buttress outside.
fn piers() -> Generator {
    let mut t = Tracery::new();
    let blind = Window {
        arch: Arch {
            half: 0.17,
            spring: 1.75,
            sharp: 1.2,
        },
        sill: 0.75,
        lights: 1,
        deep: 0.05,
        glass: None,
    };
    let mut panel = face(HALF - 0.03, [FLOOR + 0.1, 3.0], &[(0.0, blind)]);
    panel.plate(
        Coat::Sunk,
        &[[-0.2, 0.7], [0.2, 0.7], [0.2, 2.3], [-0.2, 2.3]],
        0.085,
    );
    panel.block(
        Coat::Trim,
        [2.0 * HALF + 0.04, 0.12, 0.12],
        [0.0, 2.62, 0.02],
    );
    panel.roll(
        Coat::Trim,
        &foil([0.0, 2.86], 0.10, 4, 2, 0.785),
        0.03,
        0.0,
        true,
    );
    let panel = t.motif(panel);
    let mut stay = Tracery::new();
    stay.add(buttress(0.44, 2.9, &[0.52, 0.34]), [0.0; 3], id_quat());
    let stay = t.motif(stay);
    for e in [-1.0, 1.0] {
        for (turn, z) in [(0.0, -DEEP - 0.07), (PI, DEEP + 0.07)] {
            t.set(panel, [e * PIER, 0.0, z], quat_y(turn));
        }
        t.set(
            stay,
            [e * (PIER + HALF - 0.02), 0.0, 0.0],
            quat_y(-e * FRAC_PI_2),
        );
    }
    // Little arches hang from the lintel, before and behind the veil.
    for (turn, z) in [(0.0, -DEEP - 0.02), (PI, DEEP + 0.02)] {
        t.add(
            arcade(2.0 * (PIER - HALF) + 0.02, 7, 0.30),
            [0.0, HEAD - 0.20, z],
            quat_y(turn),
        );
    }
    t.at([0.0; 3])
}

/// The roof: oak plates on braces, slates, fretted barge boards, a fretted
/// board across each gable.
fn roof() -> Generator {
    let mut t = Tracery::new();
    let oak = Coat::Oak(0.16);
    for e in [-1.0, 1.0] {
        t.solid(
            oak,
            [0.22, 0.22, 2.0 * ROOF - 0.1],
            [e * PIER, HEAD + 0.52, 0.0],
        );
        t.block(oak, [0.16, 0.16, 2.0 * ROOF - 0.2], [e * 2.28, 3.86, 0.0]);
        for front in [-1.0, 1.0] {
            t.strut(
                oak,
                [e * PIER, 2.75, front * (DEEP - 0.02)],
                [e * PIER, HEAD + 0.46, front * (ROOF - 0.18)],
                [0.14, 0.16],
                0.0,
                0.0,
            );
        }
        let run = [EAVES[0], RIDGE - EAVES[1]];
        t.solid_turned(
            Coat::Slate,
            [
                0.12 + 0.004 * e,
                run[0].hypot(run[1]) + 0.10,
                2.0 * ROOF + 0.004 * e,
            ],
            [e * run[0] / 2.0, (RIDGE + EAVES[1]) / 2.0 + 0.02, 0.0],
            quat_z(e * run[0].atan2(run[1])),
        );
    }
    let mut gable = Tracery::new();
    // The barge boards: a band down both slopes, its lower edge in cusps.
    let [w, low] = EAVES;
    let on = |u: f32, down: f32| -> P { [w * u, RIDGE + (low - RIDGE) * u - down] };
    let mut board: Vec<P> = vec![on(1.03, 0.0), on(0.0, -0.10)];
    board.push([-on(1.03, 0.0)[0], on(1.03, 0.0)[1]]);
    let mut under: Vec<P> = Vec::new();
    const CUSPS: usize = 7;
    for i in 0..CUSPS {
        let u = |k: f32| 0.06 + 0.97 * (i as f32 + k) / CUSPS as f32;
        under.push(on(u(0.05), 0.60));
        under.push(on(u(0.30), 0.44));
        under.push(on(u(0.70), 0.44));
        under.push(on(u(0.95), 0.60));
    }
    board.extend(under.iter().rev().map(|&[x, y]| [-x, y]));
    board.extend(under.iter().copied());
    gable.cut(oak, &board, [0.0, 0.07]);
    // The tie across, with a trefoil and two leaves let into it.
    let tie: Vec<P> = vec![
        [-1.72, HEAD + 0.50],
        [1.72, HEAD + 0.50],
        [0.0, RIDGE - 0.35],
    ];
    let leaf = |e: f32| foil([e * 0.80, 4.40], 0.25, 3, 6, FRAC_PI_2);
    gable.cut_with(
        oak,
        &tie,
        &[
            foil([0.0, 5.02], 0.40, 3, 6, FRAC_PI_2),
            leaf(-1.0),
            leaf(1.0),
        ],
        [0.16, 0.23],
    );
    gable.block(oak, [3.6, 0.20, 0.16], [0.0, HEAD + 0.50, 0.18]);
    gable.plate(
        Coat::Amber,
        &super::tracery::ring([0.0, 5.02], 0.48, 10),
        0.215,
    );
    // Each light in a pale moulding, so the board reads as a tracery window.
    gable.roll(
        Coat::Trim,
        &super::tracery::ring([0.0, 5.02], 0.47, 16),
        0.045,
        0.155,
        true,
    );
    for e in [-1.0, 1.0] {
        let c = [e * 0.80, 4.40];
        gable.plate(Coat::Ruby, &super::tracery::ring(c, 0.31, 10), 0.215);
        gable.roll(
            Coat::Trim,
            &super::tracery::ring(c, 0.30, 16),
            0.035,
            0.155,
            true,
        );
    }
    let gable = t.motif(gable);
    t.set(gable, [0.0, 0.0, -ROOF - 0.03], id_quat());
    t.set(gable, [0.0, 0.0, ROOF + 0.03], quat_y(PI));
    t.add(
        cresting(2.0 * ROOF - 0.3, 0.36),
        [0.0, RIDGE + 0.06, 0.0],
        quat_y(FRAC_PI_2),
    );
    t.add(cross(0.95), [0.0, RIDGE + 0.02, -ROOF - 0.01], id_quat());
    t.at([0.0; 3])
}

fn build_tree() -> Generator {
    let sole = firm(worn(
        [4.5, 0.80, 3.3],
        0.08,
        [0.0, FLOOR - 0.40, -0.12],
        Coat::Rubble,
    ));
    let mut parts = vec![
        // The way through, bedded a little proud of the rubble.
        firm(worn(
            [2.62, 0.14, 3.1],
            0.04,
            [0.0, FLOOR - 0.06, -0.12],
            Coat::Flags,
        )),
        firm(worn(
            [2.0 * (PIER + HALF) + 0.10, 0.44, 2.0 * DEEP - 0.05],
            0.03,
            [0.0, HEAD + 0.22, 0.0],
            Coat::Stone,
        )),
        piers(),
        roof(),
    ];
    for e in [-1.0, 1.0] {
        let tall = HEAD - FLOOR + 0.20;
        parts.push(firm(worn(
            [2.0 * HALF, tall, 2.0 * DEEP],
            0.02,
            [e * PIER, FLOOR - 0.10 + tall / 2.0, 0.0],
            Coat::Stone,
        )));
        parts.push(firm(battered(
            [0.86, 0.50, 1.04],
            [e * (PIER + 0.10), FLOOR - 0.06, 0.0],
            [0.12, 0.12],
            0.03,
            Coat::Trim,
        )));
        // The gatepost, and who sits on it.
        let [x, z] = [e * 1.98, -1.42];
        parts.push(firm(battered(
            [0.40, 1.42, 0.40],
            [x, FLOOR - 0.05, z],
            [0.12; 2],
            0.03,
            Coat::Carved,
        )));
        parts.push(firm(worn(
            [0.50, 0.13, 0.50],
            0.03,
            [x, FLOOR + 1.41, z],
            Coat::Trim,
        )));
        parts.extend(owl([x, FLOOR + 1.475, z], -e * 0.35, 1.15));
    }
    // The leaves stand open, each against its post.
    let mut iron = Tracery::new();
    for (e, open) in [(-1.0, 1.40), (1.0, 1.28)] {
        iron.add(
            gate_leaf(-e, 1.02, [1.30, 1.72]),
            [e * (PIER - 0.22), FLOOR + 0.05, -DEEP - 0.10],
            quat_y(-e * open),
        );
    }
    parts.push(iron.at([0.0; 3]));
    // A lantern under the front gable.
    let at = [0.0, 4.02, -ROOF + 0.02];
    parts.extend(lantern(
        [at[0], at[1] - 0.10, at[2] + 0.42],
        0.66,
        Coat::Candle,
        Some(Lamp::Flame { over: 3.6 }),
    ));
    let mut hang = Tracery::new();
    hang.block(Coat::Iron, [0.026, 2.05, 0.026], [0.0, 1.25, 0.42]);
    parts.push(hang.at(at));
    let climb: [&[P]; 2] = [
        &[
            [1.92, 0.3],
            [1.72, 1.2],
            [1.95, 2.1],
            [1.70, 3.0],
            [2.0, 3.6],
        ],
        &[[1.75, 1.3], [1.52, 1.9], [1.60, 2.5]],
    ];
    let mut wall = ivy(&climb, 0.15, 0.13, 6.0);
    let bloom = wall.motif(rose(Coat::Rose, 0.085));
    for [x, y] in [[1.88, 1.05], [1.60, 1.75], [1.86, 2.35], [1.72, 3.05]] {
        wall.set(bloom, [x, y, -0.10], id_quat());
    }
    parts.push(wall.at([0.0, 0.0, -DEEP - 0.10]));
    parts.extend(raven([-1.35, 5.03, 0.35], 1.2, 1.1));
    // The walk-in zone.
    let size = [2.0 * (PIER - HALF) + 0.08, HEAD - FLOOR + 0.08, 0.64];
    parts.push(prim(
        GeneratorKind::Gateway { size: Fp3(size) },
        [0.0, (HEAD + FLOOR) / 2.0, 0.0],
        id_quat(),
    ));
    let mut gate = nest(sole, parts);
    attach(&mut gate, footing(4.4, 3.2, [0.0, -0.12], 3.5));
    attach(&mut gate, fx::ground_mist([0.0, 0.3, -2.3], 0x60F0_1CE7));
    gate
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The functional zone must survive assembly - a gateway without its
    /// `GeneratorKind::Gateway` child is furniture, not a gate.
    #[test]
    fn build_carries_exactly_one_gateway_zone() {
        let g = GothicHorrorGateway.build("");
        fn count_zones(node: &Generator) -> usize {
            let own = matches!(node.kind, GeneratorKind::Gateway { .. }) as usize;
            own + node.children.iter().map(count_zones).sum::<usize>()
        }
        assert_eq!(count_zones(&g), 1);
    }
}
