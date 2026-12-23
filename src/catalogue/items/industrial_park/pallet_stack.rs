//! Pallet stack - an Industrial-Park prop: what the yard has set down
//! between two trains. A leaning pile of deal pallets, a case shod with
//! battens on one of its own with a picture stencilled on its side, two oil
//! drums in the works' paints, and a sack barrow against the case.

use crate::catalogue::items::util::{
    bind_walls, firm, id_quat, jitter, nest, plus, quat_x, quat_y, slab, tipped, turned,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::coats::Coat;
use super::fittings::{Picture, barrel, case, collar, rod, stencil};

pub struct PalletStack;

impl CatalogueEntry for PalletStack {
    fn slug(&self) -> &'static str {
        "pallet_stack"
    }
    fn name(&self) -> &'static str {
        "Pallet Stack"
    }
    fn description(&self) -> &'static str {
        "A pile of deal pallets, a stencilled case, two painted oil drums and a sack barrow."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Prop
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::IndustrialPark]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::INDUSTRIAL_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 1.5,
            min_spawn_dist: 20.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// How high one pallet is.
const PALLET: f32 = 0.15;

/// A pallet with its underside's middle at `sole`, turned by `yaw`: three
/// bearers, boards over them and three under them.
fn pallet(sole: [f32; 3], yaw: f32, n: usize) -> Vec<Generator> {
    let turn = quat_y(yaw);
    let mut out = Vec::new();
    let mut lay = |size: [f32; 3], at: [f32; 3], coat: Coat, solid: bool| {
        let part = tipped(slab(size, plus(sole, turned(turn, at)), coat), turn);
        out.push(if solid { firm(part) } else { part });
    };
    for x in [-0.55, 0.0, 0.55] {
        lay([0.09, 0.09, 1.0], [x, 0.075, 0.0], Coat::Wood, false);
    }
    for i in 0..6 {
        let z = -0.44 + 0.176 * i as f32 + 0.012 * jitter(i, 40 + n);
        lay(
            [1.2, 0.026, 0.125],
            [0.012 * jitter(i, 60 + n), PALLET - 0.018, z],
            Coat::Deal(0.125),
            false,
        );
    }
    for z in [-0.42, 0.0, 0.42] {
        lay(
            [1.18, 0.024, 0.10],
            [0.0, 0.014, z],
            Coat::Deal(0.125),
            false,
        );
    }
    out
}

fn build_tree() -> Generator {
    let mut parts = Vec::new();
    const PILE: [f32; 3] = [-0.62, 0.0, 0.16];
    for i in 1..7 {
        let at = plus(
            PILE,
            [0.04 * jitter(i, 7), i as f32 * PALLET, 0.04 * jitter(i, 9)],
        );
        parts.extend(pallet(at, 0.09 * jitter(i, 3), i));
    }
    // One left to lean on the pile.
    let lean = pallet([0.0; 3], 0.0, 9).into_iter().map(|mut part| {
        let turn = quat_x(-1.24);
        let t = &mut part.transform;
        t.translation.0 = plus([-0.72, 0.455, -0.48], turned(turn, t.translation.0));
        t.rotation = turn;
        part
    });
    parts.extend(lean);

    // The case on its pallet.
    const CASE: [f32; 3] = [0.72, 0.0, 0.28];
    parts.extend(pallet(CASE, 0.16, 8));
    parts.extend(case(
        [1.05, 0.86, 0.92],
        plus(CASE, [0.0, PALLET, 0.0]),
        0.16,
    ));
    parts.push(stencil(
        Picture::Hand,
        Coat::Steel,
        0.46,
        plus(CASE, turned(quat_y(0.16), [0.0, PALLET + 0.43, -0.463])),
        quat_y(0.16),
    ));

    // Two drums, and a barrow against the case.
    parts.push(firm(barrel([0.30, 0.0, -0.78], Coat::Blue)));
    parts.push(firm(barrel([0.93, 0.0, -0.86], Coat::Yellow)));
    for (x, coat) in [(0.30, Coat::White), (0.93, Coat::Steel)] {
        let z = if x < 0.5 { -0.78 } else { -0.86 };
        parts.push(collar([x, 0.44, z], [0.0, 1.0, 0.0], [0.313, 0.14], coat));
    }
    let foot = [1.42, 0.13, 0.30];
    for z in [-0.17, 0.17] {
        parts.push(rod(
            plus(foot, [0.02, 0.0, z]),
            plus(foot, [-0.10, 1.12, z]),
            0.018,
            Coat::Red,
        ));
        parts.push(collar(
            plus(foot, [0.09, 0.0, z * 1.25]),
            [0.0, 0.0, 1.0],
            [0.125, 0.05],
            Coat::Rubber,
        ));
    }
    for (y, x) in [(0.18, 0.0), (0.5, -0.034), (0.82, -0.068), (1.1, -0.098)] {
        parts.push(rod(
            plus(foot, [x, y, -0.17]),
            plus(foot, [x, y, 0.17]),
            0.014,
            Coat::Red,
        ));
    }
    parts.push(slab(
        [0.03, 0.03, 0.44],
        plus(foot, [0.09, 0.0, 0.0]),
        Coat::Steel,
    ));

    let mut sole = firm(slab(
        [1.18, 0.15, 0.98],
        plus(PILE, [0.0, 0.075, 0.0]),
        Coat::Deal(0.125),
    ));
    sole.transform.rotation = id_quat();
    nest(sole, bind_walls(parts))
}
