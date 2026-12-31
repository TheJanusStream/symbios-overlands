//! Comms dish - a Space-Outpost structure. A dish of white ribs with the
//! triple stripe round its heart and a golden horn over it, on a fork that
//! never stands quite still. Under it is the cabin of whoever listens: a
//! round room with warm portholes, a ladder to its roof, and a bench beside
//! the door where one waits for the answer.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use crate::items::util::{
    battered, bind, boss, carried, cut_round, drum, firm, footing_disc, hoop, id_quat, nest,
    quat_x, quat_z, round, slab, thrown, tipped, turning, turns, wobbling, worn,
};
use crate::making::light::{Lamp, lit};
use crate::pds::Generator;
use crate::seeded::ThemeArchetype;
use crate::{CatalogueEntry, Footprint, StructureRole};

use super::coats::Coat;
use super::fx;
use super::garden::Garden;
use super::pictures::Picture;
use super::shells::{Can, facing, flat_ring, porthole, rod, round_door, stripes};

/// The top of the round step, of the cabin on it, and the fork's trunnion.
const STEP: f32 = 0.40;
const ROOF: f32 = 2.52;
const AXLE: f32 = 4.55;
/// How far the dish leans from the zenith toward the front.
const LEAN: f32 = 0.85;
/// The dish's radius, and its focal length.
const RIM: f32 = 2.7;
const FOCUS: f32 = 1.55;

pub struct CommsDish;

impl CatalogueEntry for CommsDish {
    fn slug(&self) -> &'static str {
        "comms_dish"
    }
    fn name(&self) -> &'static str {
        "Comms Dish"
    }
    fn description(&self) -> &'static str {
        "A lattice dish with a golden horn sways on a white fork, over a round cabin with a sky-blue door and a bench."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    /// Leads a settlement of its theme as its landmark (#1783).
    fn leads(&self) -> bool {
        true
    }
    /// High ground, as its kind is built on (#1783).
    fn site(&self) -> crate::SitePreference {
        crate::SitePreference::Crest
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::SpaceOutpost]
    }
    fn prosperity_band(&self) -> crate::seeded::ProsperityBand {
        super::OUTPOST_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 5.0,
            min_spawn_dist: 38.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// How deep the dish is, `r` from its middle.
fn bowl(r: f32) -> f32 {
    r * r / (4.0 * FOCUS)
}

/// The dish round the origin, open to the zenith.
fn dish() -> Vec<Generator> {
    let skin = |i: usize, high: f32| {
        let r = 1.62 * i as f32 / 5.0;
        (r, bowl(r) + high)
    };
    let under = (0..=5).map(|i| skin(i, 0.0));
    let over = (0..=5).rev().map(|i| skin(i, 0.035));
    let mut parts = vec![
        thrown(
            &under.chain(over).collect::<Vec<_>>(),
            28,
            [0.0; 3],
            Coat::White,
        ),
        // The hub at its back, and what it turns on.
        cut_round(
            &[
                (0.0, -0.62),
                (0.30, -0.62),
                (0.42, -0.50),
                (0.42, -0.02),
                (0.0, -0.02),
            ],
            18,
            [0.0; 3],
            Coat::Orange,
        ),
    ];
    for (from, to, coat) in [
        (0.58, 0.72, Coat::Amber),
        (0.78, 1.06, Coat::Orange),
        (1.12, 1.28, Coat::Red),
    ] {
        let ends = [from, to].map(|r| (r, bowl(r) + 0.040));
        parts.extend(flat_ring([0.0; 3], ends, 24, 0.024, coat));
    }
    for (r, thick, coat) in [
        (1.98, 0.020, Coat::Silver),
        (2.34, 0.020, Coat::Silver),
        (RIM, 0.050, Coat::Orange),
    ] {
        parts.push(hoop([r, thick], [6, 40], [0.0, bowl(r), 0.0], coat));
    }
    for (i, turn) in turns(24) {
        let ends = [1.50, 2.12, RIM];
        for pair in ends.windows(2) {
            let [a, b] = [pair[0], pair[1]].map(|r| round(turn, r, bowl(r) - 0.004));
            parts.push(rod(a, b, 0.024, Coat::White));
        }
        if i % 3 == 0 {
            parts.push(rod(
                round(turn, 0.40, -0.42),
                round(turn, 2.00, bowl(2.0) - 0.03),
                0.026,
                Coat::Silver,
            ));
        }
        // A net of crossed wires between the ribs.
        let next = turn + TAU / 24.0;
        for (a, b) in [(1.98, 2.34), (2.34, RIM)] {
            let [a, b] = if i % 2 == 0 { [a, b] } else { [b, a] };
            parts.push(rod(
                round(turn, a, bowl(a)),
                round(next, b, bowl(b)),
                0.010,
                Coat::Silver,
            ));
        }
    }
    // The horn over its focus, held by three legs, a red lamp at its tip.
    let top = FOCUS + 0.22;
    for (_, turn) in turns(3) {
        parts.push(rod(
            round(turn + 0.5, 1.60, bowl(1.60)),
            round(turn + 0.5, 0.12, top),
            0.030,
            Coat::Gold,
        ));
    }
    parts.push(cut_round(
        &[
            (0.27, -0.26),
            (0.14, 0.02),
            (0.15, 0.30),
            (0.08, 0.40),
            (0.0, 0.40),
        ],
        16,
        [0.0, top, 0.0],
        Coat::Gold,
    ));
    parts.push(drum(0.165, 0.07, 16, [0.0, top + 0.18, 0.0], Coat::Red));
    parts.push(lit(
        boss([0.095; 3], [8, 14], [0.0, top + 0.46, 0.0], Coat::Signal),
        Lamp::Beacon { over: 5.0 },
    ));
    parts
}

/// The fork with the dish in it, which sways about the upright.
fn fork() -> Generator {
    let mut table = drum(0.92, 0.26, 28, [0.0, ROOF + 0.11, 0.0], Coat::White);
    table.audio = fx::comms_static();
    let mut parts = vec![
        drum(0.96, 0.06, 28, [0.0, ROOF + 0.13, 0.0], Coat::Orange),
        worn(
            [2.12, 0.30, 0.66],
            0.06,
            [0.0, ROOF + 0.38, 0.0],
            Coat::White,
        ),
        tipped(
            drum(0.19, 2.44, 20, [0.0, AXLE, 0.0], Coat::Silver),
            quat_z(FRAC_PI_2),
        ),
    ];
    for e in [-1.0, 1.0] {
        parts.push(battered(
            [0.30, AXLE - ROOF - 0.10, 0.66],
            [e * 0.90, ROOF + 0.24, 0.0],
            [0.0, 0.34],
            0.06,
            Coat::White,
        ));
        parts.push(tipped(
            drum(0.33, 0.40, 24, [e * 0.91, AXLE, 0.0], Coat::White),
            quat_z(FRAC_PI_2),
        ));
        parts.push(tipped(
            drum(0.24, 0.52, 24, [e * 0.91, AXLE, 0.0], Coat::Orange),
            quat_z(FRAC_PI_2),
        ));
        // The counterweights behind.
        parts.push(rod(
            [e * 0.60, AXLE, 0.0],
            [e * 0.60, AXLE + 0.10, 1.10],
            0.05,
            Coat::Silver,
        ));
        parts.push(tipped(
            drum(0.23, 0.40, 24, [e * 0.60, AXLE + 0.10, 1.10], Coat::Navy),
            quat_z(FRAC_PI_2),
        ));
    }
    let along = [0.0, 0.45 * LEAN.cos(), -0.45 * LEAN.sin()];
    parts.extend(carried(
        dish(),
        [0.0, AXLE + along[1], along[2]],
        quat_x(-LEAN),
        1.0,
    ));
    turning(table, [0.0, 1.0, 0.0], wobbling(9.0, 40.0), bind(parts))
}

/// The cabin under it.
fn cabin() -> Vec<Generator> {
    let room = Can {
        r: 1.42,
        h: ROOF - STEP + 0.02,
        foot: 0.10,
        shoulder: 0.34,
    };
    let mut parts = vec![room.at([0.0, STEP - 0.02, 0.0], Coat::Shell)];
    parts.extend(stripes([0.0, STEP + 0.22, 0.0], 1.42, 0.40));
    parts.extend(round_door([0.0, STEP + 0.86, -1.36], id_quat(), 0.68, 0.24));
    // A little roof of its own over the door.
    parts.push(tipped(
        worn(
            [1.30, 0.07, 0.62],
            0.03,
            [0.0, STEP + 1.86, -1.58],
            Coat::Orange,
        ),
        quat_x(-0.12),
    ));
    for turn in [
        -0.30 * PI - 0.13,
        -0.70 * PI + 0.13,
        0.10 * PI,
        0.90 * PI,
        FRAC_PI_2,
    ] {
        let at = round(turn, 1.405, STEP + 1.24);
        parts.extend(porthole(at, facing(turn), 0.25, Coat::Orange));
    }
    let wave = 0.5 * PI + 0.62;
    parts.extend(Picture::Wave.plate(
        round(wave, 1.40, STEP + 1.24),
        facing(wave),
        0.52,
        Coat::Sky,
    ));
    let cat = -0.70 * PI + 0.13;
    parts.push(Picture::Cat.at(round(cat, 1.455, STEP + 1.21), facing(cat), 0.34));
    // Rungs to the roof, and a rail round it.
    for e in [-0.11, 0.11] {
        let side = |y: f32, out: f32| round(-0.10 * PI + e, out, y);
        parts.push(rod(
            side(STEP - 0.03, 1.60),
            side(ROOF + 0.42, 1.60),
            0.022,
            Coat::Silver,
        ));
        parts.push(rod(
            side(ROOF - 0.36, 1.60),
            side(ROOF - 0.36, 1.36),
            0.018,
            Coat::Silver,
        ));
    }
    for i in 0..7 {
        let y = STEP + 0.24 + 0.30 * i as f32;
        parts.push(rod(
            round(-0.10 * PI - 0.11, 1.60, y),
            round(-0.10 * PI + 0.11, 1.60, y),
            0.018,
            Coat::Silver,
        ));
    }
    parts
}

/// The bench beside the door, a pot and a cup.
fn bench() -> Vec<Generator> {
    let turn = -0.82 * PI;
    let way = facing(turn);
    let on = |along: f32, up: f32, out: f32| {
        let [x, _, z] = round(turn, 1.66 + out, 0.0);
        [x - along * turn.sin(), STEP + up, z + along * turn.cos()]
    };
    let mut parts = Vec::new();
    for e in [-1.0, 1.0] {
        parts.push(firm(tipped(
            slab([0.10, 0.36, 0.26], on(e * 0.34, 0.17, 0.0), Coat::Clay),
            way,
        )));
    }
    parts.push(firm(tipped(
        worn([0.98, 0.07, 0.34], 0.03, on(0.0, 0.38, 0.0), Coat::Amber),
        way,
    )));
    parts.push(drum(0.040, 0.09, 12, on(0.22, 0.455, 0.02), Coat::Red));
    parts.push(tipped(
        crate::items::util::seat(on(-0.14, 0.41, 0.0), 1),
        way,
    ));
    let pot = round(-0.16 * PI, 1.72, STEP);
    parts.push(firm(cut_round(
        &[
            (0.0, 0.0),
            (0.12, 0.0),
            (0.175, 0.28),
            (0.14, 0.28),
            (0.13, 0.23),
            (0.0, 0.23),
        ],
        14,
        pot,
        Coat::Clay,
    )));
    let mut plant = Garden::new(61);
    plant.bush([pot[0], pot[1] + 0.22, pot[2]], 0.26);
    plant.fruit(
        [pot[0] - 0.10, pot[1] + 0.40, pot[2] - 0.19],
        0.045,
        Coat::Fruit,
    );
    plant.fruit(
        [pot[0] + 0.13, pot[1] + 0.33, pot[2] - 0.17],
        0.045,
        Coat::Fruit,
    );
    parts.extend(plant.grown());
    parts
}

fn build_tree() -> Generator {
    let step = firm(drum(1.98, STEP, 32, [0.0, STEP / 2.0, 0.0], Coat::Printed));
    let mut parts = vec![
        footing_disc(1.86, 5.0),
        drum(2.02, 0.07, 32, [0.0, STEP - 0.05, 0.0], Coat::Clay),
        firm(slab([1.36, 0.22, 0.60], [0.0, 0.09, -2.12], Coat::Clay)),
    ];
    parts.extend(cabin());
    parts.extend(bench());
    parts.push(fork());
    nest(step, bind(parts))
}
