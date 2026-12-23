//! Beacon - a Space-Outpost prop. A little lander that came down first and
//! has called the others ever since: a white body in the triple stripe on
//! three golden legs, two solar wings, and a red lamp in an orange cage
//! that pings and breathes at every hour.

use crate::catalogue::items::fx::light::{Lamp, lit};
use crate::catalogue::items::util::{
    bind, boss, cut_round, drum, firm, hoop, limb, nest, plus, quat_mul, quat_x, quat_z, round,
    slab, tipped, turned, turns,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::coats::Coat;
use super::fx;
use super::garden::Garden;
use super::pictures::Picture;
use super::shells::{Can, facing, leg, rod, stripes};

/// The foot of its body, and of its lamp.
const BODY: f32 = 0.86;
const HEAD: f32 = 2.36;

pub struct Beacon;

impl CatalogueEntry for Beacon {
    fn slug(&self) -> &'static str {
        "beacon"
    }
    fn name(&self) -> &'static str {
        "Beacon"
    }
    fn description(&self) -> &'static str {
        "A little lander on three golden legs that calls the way home: a red lamp in a cage over two solar wings."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Prop
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::SpaceOutpost]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::OUTPOST_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 0.6,
            min_spawn_dist: 18.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// A solar wing on its arm, tilted to the sun; `e` is its side.
fn wing(e: f32) -> Vec<Generator> {
    let hub = [e * 0.20, 2.02, 0.0];
    let turn = quat_mul(quat_z(e * 0.10), quat_x(0.62));
    let on = |v: [f32; 3]| plus(hub, turned(turn, [e * v[0], v[1], v[2]]));
    let bar = |size: [f32; 3], at: [f32; 3], coat: Coat| tipped(slab(size, on(at), coat), turn);
    vec![
        rod([0.0, 2.0, 0.0], on([0.10, 0.0, 0.0]), 0.020, Coat::Silver),
        bar([0.52, 0.030, 0.62], [0.33, 0.02, 0.0], Coat::Cells),
        bar([0.56, 0.046, 0.034], [0.33, 0.022, 0.315], Coat::Gold),
        bar([0.56, 0.046, 0.034], [0.33, 0.022, -0.315], Coat::Gold),
        bar([0.030, 0.034, 0.60], [0.075, 0.024, 0.0], Coat::Gold),
        bar([0.030, 0.034, 0.60], [0.595, 0.024, 0.0], Coat::Gold),
        bar([0.53, 0.020, 0.030], [0.33, -0.004, 0.0], Coat::Silver),
    ]
}

/// The lamp in its cage, and the ping it sends.
fn lamp() -> Vec<Generator> {
    let middle = [0.0, HEAD + 0.27, 0.0];
    let mut globe = lit(
        boss([0.155, 0.19, 0.155], [12, 18], middle, Coat::Signal),
        Lamp::Beacon { over: HEAD + 0.27 },
    );
    globe.audio = fx::beacon_ping();
    let mut parts = vec![
        globe,
        cut_round(
            &[
                (0.05, -0.10),
                (0.20, 0.02),
                (0.235, 0.06),
                (0.235, 0.10),
                (0.0, 0.10),
            ],
            20,
            [0.0, HEAD, 0.0],
            Coat::White,
        ),
        cut_round(
            &[
                (0.215, 0.43),
                (0.225, 0.46),
                (0.13, 0.55),
                (0.03, 0.59),
                (0.0, 0.59),
            ],
            20,
            [0.0, HEAD, 0.0],
            Coat::Orange,
        ),
        hoop(
            [0.205, 0.014],
            [6, 20],
            [0.0, HEAD + 0.27, 0.0],
            Coat::Orange,
        ),
        boss([0.035; 3], [6, 10], [0.0, HEAD + 0.61, 0.0], Coat::Amber),
    ];
    for (_, turn) in turns(5) {
        let bar = [0.08, 0.27, 0.45].map(|up: f32| {
            let out = if up == 0.27 { 0.205 } else { 0.195 };
            let [x, y, z] = round(turn, out, HEAD + up);
            [x, y, z, 0.013]
        });
        parts.push(limb(&bar, [6, 2], Coat::Orange));
    }
    parts
}

fn build_tree() -> Generator {
    let probe = firm(drum(0.055, 1.30, 12, [0.0, 0.35, 0.0], Coat::Silver));
    let body = Can {
        r: 0.29,
        h: 1.02,
        foot: 0.07,
        shoulder: 0.21,
    };
    let mut parts = vec![
        body.at([0.0, BODY, 0.0], Coat::White),
        // The tank under it, in foil.
        cut_round(
            &[
                (0.10, -0.20),
                (0.22, -0.15),
                (0.26, -0.04),
                (0.26, 0.06),
                (0.0, 0.06),
            ],
            10,
            [0.0, BODY, 0.0],
            Coat::Foil,
        ),
        firm(drum(0.045, 0.56, 12, [0.0, 2.10, 0.0], Coat::Silver)),
        // The soil its probe threw up.
        boss([0.27, 0.10, 0.25], [6, 14], [0.0, -0.03, 0.0], Coat::Clay),
    ];
    parts.extend(stripes([0.0, BODY + 0.12, 0.0], 0.29, 0.30));
    for (_, turn) in turns(3) {
        let turn = turn - std::f32::consts::FRAC_PI_6;
        parts.extend(leg(
            round(turn, 0.27, BODY + 0.42),
            round(turn, 0.60, 0.0),
            round(turn, 0.24, BODY + 0.02),
            0.042,
        ));
    }
    let front = facing(-std::f32::consts::FRAC_PI_2);
    parts.extend(Picture::Wave.plate([0.0, BODY + 0.64, -0.275], front, 0.31, Coat::Sky));
    parts.extend(wing(1.0));
    parts.extend(wing(-1.0));
    parts.extend(lamp());
    // A long aerial, bent over by its own weight.
    parts.push(limb(
        &[
            [0.14, 1.78, 0.14, 0.010],
            [0.20, 2.40, 0.20, 0.010],
            [0.34, 2.95, 0.30, 0.010],
        ],
        [5, 4],
        Coat::Silver,
    ));
    let mut weeds = Garden::new(11);
    weeds.flower([0.20, 0.02, -0.20], 0.30, Coat::Blossom);
    weeds.flower([0.28, 0.02, -0.13], 0.24, Coat::Orange);
    weeds.grass([-0.20, 0.02, -0.17], 0.26);
    parts.extend(weeds.grown());
    nest(probe, bind(parts))
}
