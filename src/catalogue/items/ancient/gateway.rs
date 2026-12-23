//! Classical Propylaea - the AncientClassical gateway (#751). A temple's
//! gate as its own time painted it: two red piers with a column before each,
//! a lotus frieze and a gable over the way between them, and Victory just
//! landed on the ridge with a wreath for whoever comes through.
//!
//! The only working part is the one [`GeneratorKind::Gateway`] zone between
//! the piers: walking into it opens the destination picker. Its edges are
//! bedded in the piers, the threshold and the beam.

use crate::catalogue::items::fx::light::Lamp;
use crate::catalogue::items::util::{
    attach, firm, footing, id_quat, nest, prim, quat_y, slab, worn,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::{Fp3, Generator, GeneratorKind};
use crate::seeded_defaults::ThemeArchetype;

use super::coats::Coat;
use super::figures::{Goddess, Holds};
use super::fx;
use super::garden::{garland, tripod, wreath};
use super::house::{LEFT, RIGHT};
use super::order::{Entablature, Gable, Head, Order, steps};
use super::relief::Band;
use crate::catalogue::items::util::bind;

pub struct AncientGateway;

impl CatalogueEntry for AncientGateway {
    fn slug(&self) -> &'static str {
        "ancient_gateway"
    }
    fn name(&self) -> &'static str {
        "Classical Propylaea"
    }
    fn description(&self) -> &'static str {
        "Painted marble gate between red piers, winged Victory on its gable, a tripod of fire at either side."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Gateway
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::AncientClassical]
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

/// The threshold, and the underside of the beam over it.
const FLOOR: f32 = 0.60;
const CLEAR: f32 = 4.20;
/// Half the way's width, a pier's width and its depth.
const WAY: f32 = 1.40;
const PIER: f32 = 0.95;
const DEEP: f32 = 1.10;

/// A pier: red over a black foot, a cream corner on each edge, a gold key
/// at the height of a hand, a wreath on its outer side.
fn pier(e: f32) -> Vec<Generator> {
    let x = e * (WAY + PIER / 2.0);
    let mid = (CLEAR + FLOOR) / 2.0;
    let mut parts = vec![
        firm(slab(
            [PIER, CLEAR - FLOOR + 0.1, DEEP],
            [x, mid, 0.0],
            Coat::RedWall,
        )),
        firm(worn(
            [PIER + 0.10, 0.42, DEEP + 0.12],
            0.03,
            [x, FLOOR + 0.18, 0.0],
            Coat::Marble,
        )),
        slab(
            [PIER + 0.06, 0.06, DEEP + 0.07],
            [x, FLOOR + 0.42, 0.0],
            Coat::Gold,
        ),
        firm(worn(
            [PIER + 0.12, 0.26, DEEP + 0.14],
            0.03,
            [x, CLEAR - 0.12, 0.0],
            Coat::Marble,
        )),
        slab(
            [PIER + 0.07, 0.07, DEEP + 0.08],
            [x, CLEAR - 0.29, 0.0],
            Coat::Gold,
        ),
    ];
    for sx in [-1.0, 1.0] {
        for sz in [-1.0, 1.0] {
            parts.push(firm(slab(
                [0.15, CLEAR - FLOOR, 0.15],
                [x + sx * (PIER / 2.0 - 0.05), mid, sz * (DEEP / 2.0 - 0.05)],
                Coat::Marble,
            )));
        }
    }
    parts.push(Band::Meander(Coat::Gold, Coat::Blue).round_box(
        [PIER - 0.005, DEEP - 0.005],
        [0.26, 0.07],
        0.0,
        [x, FLOOR + 1.42, 0.0],
    ));
    parts.extend(wreath(
        [e * (WAY + PIER + 0.045), FLOOR + 2.45, 0.0],
        0.27,
        quat_y(if e > 0.0 { RIGHT } else { LEFT }),
    ));
    parts
}

fn build_tree() -> Generator {
    let mut treads = steps(
        [6.3, 3.7],
        [0.0, 0.0, 0.0],
        2,
        [FLOOR / 2.0, 0.34],
        Coat::Marble,
    );
    let base = treads.remove(0);
    let mut parts = treads;
    parts.push(firm(slab(
        [2.0 * WAY + 0.02, 0.05, 2.7],
        [0.0, FLOOR, 0.0],
        Coat::Chequer(0.175),
    )));
    parts.extend(pier(-1.0));
    parts.extend(pier(1.0));
    let order = Order {
        radius: 0.235,
        height: CLEAR - FLOOR,
        head: Head::Corinthian,
        dressed: false,
    };
    let x = WAY + PIER / 2.0;
    let row = -1.02;
    parts.extend(order.stand(FLOOR, &[[-x, row], [x, row], [-x, -row], [x, -row]], 0.0));
    // The beam is one with the piers: the veil's upper edge lies in it.
    let beam = Entablature {
        plan: [2.0 * (WAY + PIER) + 0.10, 2.56],
        at: [0.0, CLEAR - 0.01, 0.0],
        height: 0.92,
        frieze: Band::Lotus(Coat::Cream, Coat::Blue),
        reach: 0.24,
    };
    parts.extend(beam.build());
    let roof = Gable {
        size: [5.42, 1.05, 3.12],
        at: [0.0, beam.top() - 0.02, 0.0],
        turn: 0.0,
        field: Coat::Red,
        courses: 5,
        crown: 0.48,
    };
    parts.extend(roof.build());
    // A gold wreath in each gable, garlands over the way in and out.
    for (z, turn) in [(-1.0_f32, 0.0), (1.0, std::f32::consts::PI)] {
        parts.extend(wreath(
            [0.0, beam.top() + 0.43, z * 1.365],
            0.25,
            quat_y(turn),
        ));
        let z = z * 1.30;
        parts.extend(garland(
            [-1.35, CLEAR + 0.06, z],
            [0.0, CLEAR + 0.06, z],
            0.24,
            0.055,
        ));
        parts.extend(garland(
            [0.0, CLEAR + 0.06, z],
            [1.35, CLEAR + 0.06, z],
            0.24,
            0.055,
        ));
    }
    // Victory, on a pedestal astride the ridge.
    let ridge = beam.top() + 1.05 + 0.18;
    parts.push(firm(worn(
        [0.72, 0.62, 0.72],
        0.03,
        [0.0, ridge + 0.05, 0.0],
        Coat::Marble,
    )));
    parts.push(slab(
        [0.78, 0.06, 0.78],
        [0.0, ridge + 0.26, 0.0],
        Coat::Gold,
    ));
    let victory = Goddess {
        gown: Coat::Cream,
        mantle: Coat::Blue,
        holds: Holds::Wreath,
        wings: true,
    };
    parts.extend(victory.at([0.0, ridge + 0.35, 0.02], 1.12, id_quat()));
    // The fires.
    let mut fires = Vec::new();
    for e in [-1.0, 1.0] {
        let foot = [e * 2.72, FLOOR / 2.0 - 0.01, -1.42];
        parts.extend(tripod(foot, 1.12, Some(Lamp::Flame { over: 1.4 })));
        fires.push([foot[0], foot[1] + 1.08, foot[2]]);
    }
    let mut gate = nest(base, bind(parts));
    attach(
        &mut gate,
        prim(
            GeneratorKind::Gateway {
                size: Fp3([2.92, 3.73, 0.75]),
            },
            [0.0, 2.425, 0.0],
            id_quat(),
        ),
    );
    attach(&mut gate, footing(6.2, 3.6, [0.0, 0.0], 3.5));
    for (i, fire) in fires.into_iter().enumerate() {
        attach(&mut gate, fx::brazier_flame(fire, 0x6A7E + i as u64));
    }
    gate
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The functional zone must survive assembly - a gateway without its
    /// `GeneratorKind::Gateway` child is a porch, not a gate.
    #[test]
    fn build_carries_exactly_one_gateway_zone() {
        fn count_zones(node: &Generator) -> usize {
            let own = matches!(node.kind, GeneratorKind::Gateway { .. }) as usize;
            own + node.children.iter().map(count_zones).sum::<usize>()
        }
        assert_eq!(count_zones(&AncientGateway.build("")), 1);
    }
}
