//! The festival's gate (#972): the four ribbons of the Wave come out of the
//! ground, go up beside a white frame, arch over it and come down again on
//! the other side, and through the arch a runner leaps. Two masts stand
//! beside it with tall banners and a flower of lamps each, and the murmur of
//! the stand comes from behind.

use std::f32::consts::PI;

use crate::catalogue::items::fx::light::Lamp;
use crate::catalogue::items::util::{
    attach, bind, boss, carried, drum, firm, footing, id_quat, limb, nest, prim, quat_x, slab,
    strut, worn,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::{Fp3, Generator, GeneratorKind};
use crate::seeded_defaults::ThemeArchetype;

use super::cloth::{cable, mast};
use super::coats::{BANDS, Coat};
use super::figures::Figure;
use super::fx;
use super::kit::{banner, flower, tub};

pub struct SportsRecGateway;

impl CatalogueEntry for SportsRecGateway {
    fn slug(&self) -> &'static str {
        "sports_rec_gateway"
    }
    fn name(&self) -> &'static str {
        "Stadium Gate"
    }
    fn description(&self) -> &'static str {
        "A rainbow of four thick ribbons springs over a white frame; a runner leaps through it between banners."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Gateway
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::SportsRec]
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

const FLOOR: f32 = 0.50;
/// The opening's half width and its lintel's underside.
const JAMB: f32 = 1.30;
const SOFFIT: f32 = 4.25;
/// Where the ribbons' arches spring.
const SPRING: f32 = 4.35;

fn build_tree() -> Generator {
    let sole = firm(worn(
        [5.9, 0.62, 3.0],
        0.08,
        [0.0, FLOOR - 0.31, 0.0],
        Coat::Paving,
    ));
    let mut parts = Vec::new();
    let mut trim = Vec::new();
    for side in [-1.0, 1.0] {
        // The jamb: the flat face the veil runs into.
        parts.push(firm(slab(
            [0.40, SOFFIT - FLOOR + 0.46, 0.98],
            [side * (JAMB + 0.20), (FLOOR + SOFFIT) / 2.0 + 0.20, 0.0],
            Coat::White,
        )));
        // A foot of deep blue, and a line of light colour up its edge.
        trim.push(slab(
            [0.46, 0.34, 1.06],
            [side * (JAMB + 0.255), FLOOR + 0.15, 0.0],
            Coat::Deep,
        ));
    }
    parts.push(firm(slab(
        [2.0 * JAMB + 0.78, 0.42, 0.94],
        [0.0, SOFFIT + 0.21, 0.0],
        Coat::White,
    )));
    // The ribbons, the sky's outermost.
    const CORD: f32 = 0.118;
    for (i, coat) in BANDS.into_iter().enumerate() {
        let r = JAMB + 0.40 + CORD + (3 - i) as f32 * 1.96 * CORD;
        let mut run = vec![
            [r, FLOOR - 0.10, 0.0, CORD],
            [r, FLOOR + 1.9, 0.0, CORD],
            [r, SPRING, 0.0, CORD],
        ];
        run.extend((1..10).map(|k| {
            let a = PI * k as f32 / 10.0;
            [r * a.cos(), SPRING + r * a.sin(), 0.0, CORD]
        }));
        run.extend([
            [-r, SPRING, 0.0, CORD],
            [-r, FLOOR + 1.9, 0.0, CORD],
            [-r, FLOOR - 0.10, 0.0, CORD],
        ]);
        parts.push(limb(&run, [12, 4], coat));
        // What stops a visitor at their feet.
        for side in [-1.0, 1.0] {
            trim.push(drum(
                CORD * 1.25,
                0.12,
                14,
                [side * r, FLOOR + 0.03, 0.0],
                Coat::White,
            ));
        }
    }
    for side in [-1.0, 1.0] {
        parts.push(firm(slab(
            [0.86, 2.2, 0.12],
            [side * (JAMB + 0.86), FLOOR + 1.05, 0.0],
            Coat::White,
        )));
    }
    // The runner on the lintel, under the arch.
    let mut runner = carried(
        Figure::Runner.modelled(1.46, [Coat::Deep, Coat::Yellow]),
        [0.02, SOFFIT + 0.36, 0.0],
        id_quat(),
        1.0,
    );
    runner[0].audio = fx::crowd_murmur();
    parts.extend(runner);

    // Two masts with their lamps, two with their banners.
    for side in [-1.0_f32, 1.0] {
        let (x, z) = (side * 2.72, -0.92);
        parts.push(mast([x, 0.1, z], [x, 6.3, z], 0.085, Coat::White));
        trim.push(firm(drum(0.10, 1.9, 12, [x, FLOOR + 0.9, z], Coat::White)));
        trim.push(boss([0.075; 3], [8, 12], [x, 6.32, z], Coat::Yellow));
        let over = 5.25;
        let light = Lamp::Flood {
            over,
            aim: [-0.25 * side, -1.0, -0.40],
        };
        parts.extend(flower(
            0.44,
            [x, over, z - 0.24],
            quat_x(-0.72),
            Some(light),
        ));
        trim.push(strut(
            [x, over - 0.25, z],
            [x, over, z - 0.22],
            0.028,
            8,
            Coat::White.into(),
        ));
        trim.push(cable([x, 6.1, z], [side * 2.2, SPRING + 1.2, 0.0], 0.014));
        let coats = if side > 0.0 {
            [Coat::Sky, Coat::White]
        } else {
            [Coat::Orange, Coat::White]
        };
        parts.extend(banner([x, 0.1, 1.05], 5.6, [0.56, 2.5], &coats));
        parts.extend(tub(
            [side * 2.06, FLOOR - 0.02, -1.05],
            0.28,
            4 + side as usize,
        ));
    }
    trim.push(firm(worn(
        [3.2, 0.50, 0.62],
        0.06,
        [0.0, 0.0, -1.70],
        Coat::Paving,
    )));
    trim.push(firm(worn(
        [3.2, 0.50, 0.62],
        0.06,
        [0.0, 0.0, 1.70],
        Coat::Paving,
    )));
    parts.extend(bind(trim));
    let mut root = nest(sole, parts);
    // The walk-in zone, fitted to the opening (#1006): its edges are bedded
    // in jambs, lintel and floor, so no edge of the veil shows.
    let (low, high) = (FLOOR - 0.05, SOFFIT + 0.05);
    let size = Fp3([2.0 * JAMB + 0.10, high - low, 0.80]);
    let zone = GeneratorKind::Gateway { size };
    attach(
        &mut root,
        prim(zone, [0.0, (low + high) / 2.0, 0.0], id_quat()),
    );
    attach(&mut root, footing(5.6, 2.7, [0.0, 0.0], 3.5));
    root
}
