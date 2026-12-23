//! Factory - the Industrial-Park landmark: the works that is proud of
//! itself. A casting hall of buff brick under one great barrel of zinc, a fan
//! of lit glass and a gear in its end, its bay open so that a visitor sees
//! the ladle hang there full of white-hot metal; the offices beside it in
//! oxblood brick, with a round white stair tower at their corner and a
//! lantern on its head; behind both the banded chimney, smoking.
//!
//! In the yard the ingots cool on their truck, a rotor waits on its chocks, a
//! lorry is loaded, and the mains run down the hall's side in the paints of
//! what they carry.
//!
//! The building is one Shape from the street's shared rules and its own
//! (`factory.cga`), as [`super::works`] raises it.

use std::f32::consts::FRAC_PI_2;

use crate::catalogue::items::fx::light::Lamp;
use crate::catalogue::items::util::{
    bind, cut_round, disc, firm, footing, nest, quat_z, slab, tipped,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::coats::Coat;
use super::fittings::{barrel, bracket, case, chimney, collar, hazard, pipe, rod, valve};
use super::fx;
use super::lorry::{lorry, rotor};
use super::street_works::works_rules;
use super::works::{Works, raised};

/// The building's lot, its middle the origin.
const LOT: [f32; 2] = [22.0, 13.0];
/// The yard: its size, how far it lies towards the front, and its top.
const YARD: [f32; 2] = [27.0, 21.0];
const YARD_Z: f32 = -1.4;
const TOP: f32 = 0.5;
/// The hall's face and its middle, where the bay stands open.
const FACE: f32 = -6.5;
const BAY: f32 = -4.5;
/// Where the chimney stands, between the hall and the offices, and how high.
const STACK: [f32; 2] = [1.9, 7.75];
const STACK_H: f32 = 18.0;

pub(super) const WORKS: Works = Works {
    rules: works_rules!("street_works_roof.cga", "factory.cga"),
    lot: LOT,
    // These figures paint its stripes blue.
    fit: [3, 22, 14],
    storey_m: [4.2, 3.6],
};

pub struct Factory;

impl CatalogueEntry for Factory {
    fn slug(&self) -> &'static str {
        "factory"
    }
    fn name(&self) -> &'static str {
        "Factory"
    }
    fn description(&self) -> &'static str {
        "A casting hall under a zinc barrel, white-hot metal in its bay, a white stair tower and a tall chimney."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Landmark
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::IndustrialPark]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::INDUSTRIAL_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 17.0,
            min_spawn_dist: 55.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The ladle in the bay, tipped, and the metal running from it into the
/// mould; ingots cool on a truck on the rails before it.
fn casting() -> Vec<Generator> {
    let [x, y, z] = [BAY + 0.35, TOP + 2.25, FACE + 1.9];
    let pot = [
        (0.0, -0.62),
        (0.52, -0.62),
        (0.66, -0.45),
        (0.78, 0.62),
        (0.86, 0.64),
        (0.86, 0.74),
        (0.70, 0.74),
        (0.68, 0.56),
        (0.0, 0.56),
    ];
    let lean = quat_z(0.42);
    let mut out = vec![
        tipped(cut_round(&pot, 20, [x, y, z], Coat::Steel), lean),
        tipped(
            disc(0.69, 0.05, 20, [x - 0.24, y + 0.53, z], Coat::Hot),
            lean,
        ),
        tipped(
            collar([x, y, z], [-0.408, 0.913, 0.0], [0.80, 0.16], Coat::Red),
            quat_z(0.0),
        ),
        // The stream, the mould and its light on the floor.
        rod(
            [x - 1.07, y + 0.32, z],
            [x - 1.12, TOP + 0.62, z],
            0.06,
            Coat::Hot,
        ),
        firm(slab(
            [1.5, 0.62, 1.1],
            [x - 1.0, TOP + 0.31, z],
            Coat::Steel,
        )),
        slab([1.3, 0.05, 0.9], [x - 1.0, TOP + 0.62, z], Coat::Hot),
    ];
    for side in [-1.0, 1.0] {
        let at = z + side * 0.92;
        out.push(rod(
            [x, y, z + side * 0.7],
            [x, y, at + side * 0.06],
            0.09,
            Coat::Bright,
        ));
        out.push(rod(
            [x, y - 0.05, at],
            [x, TOP + 4.0, at],
            0.05,
            Coat::Yellow,
        ));
    }
    out.push(slab([0.30, 0.24, 2.3], [x, TOP + 4.02, z], Coat::Yellow));
    out.push(slab([0.5, 0.45, 0.6], [x, TOP + 4.25, z], Coat::Steel));

    // The rails out of the bay, and the truck on them.
    for side in [-1.0, 1.0] {
        out.push(slab(
            [0.09, 0.09, 8.6],
            [BAY + side * 0.5, TOP + 0.03, FACE - 1.0],
            Coat::Bright,
        ));
    }
    for k in 0..9 {
        let at = FACE - 4.9 + k as f32;
        out.push(slab([1.5, 0.05, 0.22], [BAY, TOP + 0.01, at], Coat::Wood));
    }
    let truck = FACE - 2.7;
    out.push(firm(slab(
        [1.35, 0.20, 2.3],
        [BAY, TOP + 0.55, truck],
        Coat::Steel,
    )));
    out.push(slab([1.45, 0.08, 2.4], [BAY, TOP + 0.50, truck], Coat::Red));
    for side in [-1.0, 1.0] {
        for end in [-0.75, 0.75] {
            let hub = [BAY + side * 0.52, TOP + 0.29, truck + end];
            out.push(collar(hub, [1.0, 0.0, 0.0], [0.24, 0.10], Coat::Steel));
            out.push(collar(hub, [1.0, 0.0, 0.0], [0.10, 0.14], Coat::Yellow));
        }
    }
    for (i, at) in [-0.72, 0.0, 0.72].into_iter().enumerate() {
        out.push(slab(
            [1.05, 0.30, 0.42],
            [BAY, TOP + 0.79, truck + at],
            Coat::Hot,
        ));
        if i < 2 {
            out.push(slab(
                [0.95, 0.28, 0.40],
                [BAY, TOP + 1.07, truck + at + 0.36],
                Coat::Hot,
            ));
        }
    }
    out
}

/// The mains down the hall's outer side, on three frames, each through a
/// wheel into the ground at the front.
fn mains() -> Vec<Generator> {
    let mut out = Vec::new();
    let runs = [
        (-11.75, 4.05, Coat::Yellow),
        (-12.30, 4.05, Coat::Blue),
        (-12.85, 4.05, Coat::Red),
    ];
    for (i, (x, high, coat)) in runs.into_iter().enumerate() {
        let y = TOP + high;
        let back = 5.6 - 0.5 * i as f32;
        let front = FACE + 0.9 - 0.35 * i as f32;
        out.extend(pipe(
            &[
                [-10.7, y, back],
                [x, y, back],
                [x, y, front],
                [x, TOP, front],
            ],
            0.34,
            0.155,
            coat,
        ));
        out.extend(valve([x, TOP + 1.35, front], [0.0, 0.0, -1.0], 0.24));
    }
    for z in [-4.4, -0.6, 3.2] {
        for x in [-11.4, -13.15] {
            out.push(firm(slab(
                [0.16, 4.1, 0.16],
                [x, TOP + 2.05, z],
                Coat::Steel,
            )));
            out.push(slab([0.36, 0.26, 0.36], [x, TOP + 0.13, z], Coat::Stone));
        }
        out.push(slab(
            [2.0, 0.16, 0.14],
            [-12.28, TOP + 3.81, z],
            Coat::Steel,
        ));
        out.push(rod(
            [-11.4, TOP + 2.6, z],
            [-13.15, TOP + 3.7, z],
            0.03,
            Coat::Steel,
        ));
    }
    out
}

fn build_tree() -> Generator {
    let [w, d] = YARD;
    let yard = firm(slab([w, TOP, d], [0.0, TOP / 2.0, YARD_Z], Coat::Setts));
    let mut parts = vec![
        footing(w - 0.1, d - 0.1, [0.0, YARD_Z], 17.0),
        raised(&WORKS, [0.0, TOP, 0.0]),
        fx::stack_smoke([STACK[0], TOP + STACK_H + 0.5, STACK[1]], 0x5AC0_5E11),
    ];
    parts.extend(chimney(
        [STACK[0], TOP, STACK[1]],
        1.08,
        STACK_H,
        Coat::Oxblood,
    ));
    parts.extend(casting());
    parts.extend(mains());

    // The yard's edge: a white kerb, and the striped boards where the rails
    // come out.
    let edge = YARD_Z - d / 2.0;
    let out = w / 2.0 - 0.02;
    for (from, to) in [(-out, BAY - 1.2), (BAY + 1.2, out)] {
        let long = to - from;
        let x = (from + to) / 2.0;
        parts.push(slab(
            [long, 0.12, 0.34],
            [x, TOP + 0.05, edge + 0.15],
            Coat::White,
        ));
    }
    for side in [-1.0, 1.0] {
        parts.push(hazard(
            [2.4, 0.26],
            [BAY + side * 2.5, TOP - 0.17, edge - 0.012],
            0.0,
        ));
        parts.push(firm(cut_round(
            &[
                (0.0, 0.0),
                (0.15, 0.0),
                (0.15, 0.78),
                (0.10, 0.90),
                (0.0, 0.92),
            ],
            12,
            [BAY + side * 1.35, TOP, edge + 0.75],
            Coat::Yellow,
        )));
    }

    // What stands in the yard.
    parts.extend(rotor([-10.6, TOP, -9.3], 0.35, 3.3));
    parts.extend(lorry([6.4, TOP, -9.9], FRAC_PI_2, Coat::Green));
    parts.extend(case([1.2, 0.95, 1.1], [4.4, TOP + 1.12, -9.9], 0.05));
    parts.extend(case([0.9, 0.75, 0.9], [5.5, TOP + 1.12, -9.8], -0.12));
    parts.extend(case([1.1, 0.9, 0.9], [3.2, TOP, FACE - 0.55], 0.0));
    parts.push(firm(barrel([4.15, TOP, FACE - 0.25], Coat::Blue)));
    parts.push(firm(barrel([4.05, TOP, FACE - 0.88], Coat::Yellow)));
    parts.push(firm(barrel([12.4, TOP, -6.6], Coat::Red)));
    parts.push(firm(barrel([12.7, TOP, -5.9], Coat::Blue)));

    // The yard's lamp.
    let post = [0.9, TOP, edge + 0.7];
    let head = TOP + 4.9;
    parts.push(firm(cut_round(
        &[
            (0.0, 0.0),
            (0.24, 0.0),
            (0.24, 0.5),
            (0.09, 0.62),
            (0.07, 5.1),
            (0.0, 5.2),
        ],
        12,
        post,
        Coat::Steel,
    )));
    for (yaw, lamp) in [
        (FRAC_PI_2, Some(Lamp::Street { over: head - TOP })),
        (-FRAC_PI_2, None),
    ] {
        parts.extend(bracket([post[0], head, post[2]], yaw, 1.0, lamp));
    }
    let mut works = nest(yard, bind(parts));
    works.audio = fx::machine_hum();
    works
}
