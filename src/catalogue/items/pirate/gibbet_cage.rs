//! Gibbet cage - a poor pirate prop. The cage that nobody has hung in for
//! years: its door stands open, a pair of parrots have built in it, and a
//! hand-painted board under it says so.

use std::f32::consts::TAU;

use crate::catalogue::items::util::{
    attach, bind, blob_ellipsoid, blob_group, boss, carried, drum, firm, footing_disc, hoop,
    id_quat, jitter, limb, lump, nest, prim, quat_mul, quat_y, quat_z, slab, turning, turns,
    windblown,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::coats::{BLUE, CREAM, Coat, Hue, YELLOW};
use super::figures::{Mark, parrot, starfish};
use super::port::{bank, tuft};
use super::rig::{bound, coil, rod, rope};
use super::{PORT_POOR, fx};

pub struct GibbetCage;

impl CatalogueEntry for GibbetCage {
    fn slug(&self) -> &'static str {
        "gibbet_cage"
    }
    fn name(&self) -> &'static str {
        "Gibbet Cage"
    }
    fn description(&self) -> &'static str {
        "An old iron cage on a leaning post, its door open: two parrots have built their nest in it."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Prop
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Pirate]
    }
    fn prosperity_band(&self) -> ProsperityBand {
        PORT_POOR
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 3.0,
            min_spawn_dist: 13.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// How high the sand lies, where the post stands and the arm ends.
const SAND: f32 = 0.34;
const POST: [f32; 2] = [-0.75, 0.18];
const ARM: [f32; 3] = [0.88, 4.18, -0.12];
/// The cage's own radius, its floor and its shoulder under its ring.
const CAGE: f32 = 0.46;
const TALL: f32 = 1.42;

/// The cage round the origin, its ring at y = 0: bars that swell over a
/// floor, three bands, and a door swung wide.
fn cage() -> Vec<Generator> {
    let bar = |turn: f32, coat: Coat| {
        let (s, c) = turn.sin_cos();
        let at = |r: f32, y: f32| [CAGE * r * c, y, CAGE * r * s, 0.020];
        limb(
            &[
                at(0.10, -0.12),
                at(0.55, -0.22),
                at(0.92, -0.44),
                at(1.0, -0.80),
                at(0.92, -TALL + 0.16),
                at(0.66, -TALL),
            ],
            [6, 3],
            coat,
        )
    };
    let mut parts = Vec::new();
    for i in 0..10 {
        // Two are gone where the door is.
        if i == 7 || i == 8 {
            continue;
        }
        parts.push(bar(TAU * i as f32 / 10.0, Coat::Iron));
    }
    for (r, y) in [(0.93, -0.44), (1.01, -0.86), (0.68, -TALL)] {
        parts.push(hoop([CAGE * r, 0.026], [6, 22], [0.0, y, 0.0], Coat::Iron));
    }
    parts.push(boss(
        [0.07, 0.10, 0.07],
        [7, 12],
        [0.0, -0.12, 0.0],
        Coat::Iron,
    ));
    // Its floor, straw heaped on it, and three eggs.
    parts.push(drum(
        CAGE * 0.70,
        0.04,
        16,
        [0.0, -TALL, 0.0],
        Coat::Lying(Hue::Grey, 0.12),
    ));
    parts.push(prim(
        blob_group(
            vec![
                blob_ellipsoid([0.0, 0.0, 0.0], [0.34, 0.08, 0.32], 0.05),
                blob_ellipsoid([0.10, 0.05, 0.06], [0.22, 0.07, 0.22], 0.05),
            ],
            18,
            Coat::Palm.into(),
        ),
        [0.0, -TALL + 0.07, 0.0],
        id_quat(),
    ));
    for i in 0..9 {
        let turn = TAU * i as f32 / 9.0 + 0.4 * jitter(i, 2);
        let (s, c) = turn.sin_cos();
        let tip = 0.42 + 0.10 * jitter(i, 3);
        parts.push(rod(
            [0.18 * s, -TALL + 0.10, -0.18 * c],
            [tip * c, -TALL + 0.13 + 0.09 * jitter(i, 4), tip * s],
            0.011,
            YELLOW,
        ));
    }
    for (x, z) in [(-0.10, -0.10), (0.02, -0.17), (0.10, -0.08)] {
        parts.push(lump(
            [x, -TALL + 0.21, z],
            [0.050, 0.064, 0.050],
            [7, 10],
            Coat::Shell.into(),
        ));
    }
    // The door, on its hinge at the gap's side, hanging open.
    let door: Vec<Generator> = {
        let mut leaf = Vec::new();
        for (y, w) in [(-0.46, 0.34), (-0.86, 0.38), (-TALL + 0.18, 0.34)] {
            leaf.push(rod([0.0, y, 0.0], [w, y, 0.0], 0.020, Coat::Iron));
        }
        for x in [0.17, 0.33] {
            leaf.push(rod(
                [x, -0.46, 0.0],
                [x, -TALL + 0.18, 0.0],
                0.018,
                Coat::Iron,
            ));
        }
        leaf
    };
    let (s, c) = (TAU * 9.0 / 10.0).sin_cos();
    parts.extend(carried(
        door,
        [CAGE * 0.97 * c, 0.0, CAGE * 0.97 * s],
        quat_y(1.25),
        1.0,
    ));
    parts.extend(parrot(
        Mark::yawed([0.02, -TALL + 0.17, 0.06], 0.25, 0.95),
        true,
    ));
    parts
}

/// The board nailed to the post: a parrot's heart and a feather, painted by
/// somebody who had only two colours.
fn board(at: [f32; 3]) -> Vec<Generator> {
    let mut parts = vec![
        slab([0.92, 0.27, 0.05], [0.0, 0.14, 0.0], Coat::Plain(Hue::Grey)),
        slab([0.84, 0.25, 0.046], [0.05, -0.135, 0.004], CREAM),
    ];
    for e in [-1.0, 1.0] {
        parts.push(limb(
            &[
                [-0.24, -0.05, -0.03, 0.040],
                [-0.24 + e * 0.10, 0.07, -0.03, 0.050],
                [-0.24 + e * 0.05, 0.135, -0.03, 0.040],
                [-0.24, 0.08, -0.03, 0.030],
            ],
            [6, 3],
            Coat::Plain(Hue::Red),
        ));
    }
    parts.push(limb(
        &[
            [0.05, -0.16, -0.03, 0.014],
            [0.20, 0.0, -0.032, 0.050],
            [0.36, 0.14, -0.03, 0.016],
        ],
        [6, 3],
        BLUE,
    ));
    carried(parts, at, quat_mul(quat_y(0.10), quat_z(-0.07)), 1.0)
}

fn build_tree() -> Generator {
    let [px, pz] = POST;
    let foot = [px - 0.20, -0.20, pz];
    let head = [px + 0.12, 4.55, pz - 0.02];
    let on = |t: f32| [0, 1, 2].map(|k| foot[k] + (head[k] - foot[k]) * t);
    let wood = Coat::Upright(Hue::Grey, 0.13);
    let mut parts = vec![
        firm(limb(
            &[
                [foot[0], foot[1], foot[2], 0.185],
                [on(0.5)[0] - 0.03, on(0.5)[1], foot[2], 0.165],
                [head[0], head[1], head[2], 0.150],
            ],
            [8, 3],
            wood,
        )),
        // The arm, and the bent knee that carries it.
        limb(
            &[
                [px - 0.42, ARM[1] + 0.10, pz, 0.105],
                [ARM[0] + 0.30, ARM[1] + 0.13, ARM[2], 0.080],
            ],
            [8, 2],
            wood,
        ),
        limb(
            &[
                [on(0.62)[0], on(0.62)[1], pz, 0.075],
                [px + 0.36, 3.55, pz - 0.08, 0.090],
                [px + 1.02, 4.20, pz - 0.16, 0.075],
            ],
            [8, 3],
            wood,
        ),
    ];
    // Rope lashings where they cross, and a gull's-eye cap of tar on top.
    for i in 0..4 {
        let y = ARM[1] - 0.10 + 0.075 * i as f32;
        parts.push(hoop(
            [0.165, 0.040],
            [6, 16],
            [px + 0.09, y, pz],
            Coat::Rope,
        ));
    }
    parts.push(boss(
        [0.17, 0.09, 0.17],
        [7, 14],
        [head[0], head[1], head[2]],
        Coat::Tar,
    ));
    parts.extend(board([px - 0.05, 2.12, pz - 0.18]));
    // Stones wedged round the foot, grass, driftwood, a star.
    for (i, turn) in turns(6) {
        let out = 0.42 + 0.08 * jitter(i, 51);
        let r = 0.24 + 0.05 * jitter(i, 52);
        parts.push(firm(lump(
            [
                foot[0] + 0.06 + out * turn.cos(),
                SAND + 0.02,
                pz + out * turn.sin(),
            ],
            [r, 0.72 * r, 0.9 * r],
            [8, 12],
            Coat::Lumps.into(),
        )));
    }
    for (x, z, h) in [
        (-1.55, -0.55, 0.52),
        (0.35, 0.95, 0.46),
        (-0.55, 1.10, 0.40),
        (1.45, -0.30, 0.36),
    ] {
        parts.extend(tuft([x, SAND - 0.13, z], h, 7));
    }
    parts.push(limb(
        &[
            [0.35, SAND + 0.02, -1.30, 0.085],
            [0.85, SAND + 0.05, -1.02, 0.095],
            [1.45, SAND - 0.02, -0.92, 0.075],
            [1.80, SAND + 0.02, -0.66, 0.045],
        ],
        [8, 3],
        wood,
    ));
    parts.extend(starfish([-0.35, SAND - 0.02, -1.22], 0.16, 0.4));
    parts.extend(coil([-1.12, SAND - 0.03, -0.78], 0.20, 2));
    parts.extend(parrot(
        Mark::yawed([-0.08, ARM[1] + 0.225, pz - 0.08], -0.35, 0.92),
        false,
    ));
    // The cage hangs from its chain and turns a little in the wind.
    let ring = hoop([0.046, 0.022], [6, 14], ARM, Coat::Iron);
    let mut hanging = cage();
    hanging = carried(hanging, [ARM[0], ARM[1] - 0.52, ARM[2]], id_quat(), 1.0);
    hanging.push(rope(
        [ARM[0], ARM[1] + 0.10, ARM[2]],
        [ARM[0], ARM[1] - 0.62, ARM[2]],
        0.024,
    ));
    parts.push(turning(
        ring,
        [0.0, 0.0, 1.0],
        windblown(5.0),
        bind(hanging),
    ));
    let mut root = nest(bank([2.35, 1.95], SAND), bound(parts));
    attach(&mut root, footing_disc(1.5, 3.0));
    root.audio = fx::rigging_creak();
    root
}
