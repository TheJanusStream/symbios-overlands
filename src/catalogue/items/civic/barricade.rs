//! Barricade - two crossed trestles, a rail in their forks and a house door
//! propped along the front on bricks (#972). An escalation-Conflict scatter prop.
//!
//! It is drawn as people make one who mean to live behind it: cut from what
//! was at hand, lashed and not nailed, so that it can be taken down again.
//! The door still has its knob and its paint. Somebody hung a tin on the
//! rail, and a flower is out in it.

use crate::catalogue::items::solarpunk::plants::{Garden, Plant};
use crate::catalogue::items::util::{
    bind, boss, carried, firm, hoop, id_quat, limb, plus, quat_mul, quat_x, quat_y, quat_z, slab,
    tipped,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::{EscalationBand, EscalationTier, ThemeArchetype};

use super::coats::{Coat, Wood};
use super::craft::{held, lashing, tin, tin_earth};

/// Where the trestles stand, how high their poles cross, and the rail's
/// height over that fork.
const TRESTLE_X: f32 = 0.74;
const FORK: f32 = 1.06;
const RAIL: f32 = 1.165;

pub struct Barricade;

impl CatalogueEntry for Barricade {
    fn slug(&self) -> &'static str {
        "barricade"
    }
    fn name(&self) -> &'static str {
        "Barricade"
    }
    fn description(&self) -> &'static str {
        "Lashed trestles and somebody's front door, with a flower in a tin on the rail."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Prop
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        super::all_themes()
    }
    fn escalation_band(&self) -> EscalationBand {
        EscalationBand::only(EscalationTier::Conflict)
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 1.4,
            min_spawn_dist: 20.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// Two poles crossed at [`FORK`], one from the front and one from the back.
fn trestle(x: f32, i: usize) -> Vec<Generator> {
    let wood = [Coat::Plain(Wood::Grey), Coat::Plain(Wood::Oak)];
    let pole = |z: f32, dx: f32, top: f32, thick: f32, coat: Coat| {
        // From the foot through the fork to the head.
        let slope = -z / FORK;
        let at = |y: f32| z + slope * y;
        firm(limb(
            &[
                [x + dx, -0.28, at(-0.28), thick * 1.1],
                [x + dx * 1.3, FORK * 0.5, at(FORK * 0.5) + 0.008, thick],
                [x + dx * 0.9, top - 0.13, at(top - 0.13), thick * 0.86],
                [x + dx * 0.9, top, at(top), 0.012],
            ],
            [8, 2],
            coat,
        ))
    };
    let tops = [[1.66, 1.54], [1.57, 1.70]][i];
    vec![
        pole(-0.46, -0.044, tops[0], 0.050, wood[i]),
        pole(0.47, 0.044, tops[1], 0.053, wood[1 - i]),
        lashing([x, FORK + 0.005, 0.0], [1.0, 0.0, 0.0], [0.079, 0.13], 4.0),
    ]
}

/// The door, on its side, drawn flat round its own middle: along X, its
/// face to the front.
fn door() -> Vec<Generator> {
    let paint = Coat::Paint([0.260, 0.490, 0.465]);
    let faded = Coat::Paint([0.370, 0.600, 0.560]);
    let (long, high) = (1.86, 0.72);
    let mut parts = vec![
        firm(slab([long, high, 0.045], [0.0; 3], paint)),
        // The weather has had one corner down to the wood.
        slab(
            [0.30, 0.105, 0.052],
            [0.786, -0.314, 0.0],
            Coat::Plain(Wood::Grey),
        ),
    ];
    let mut small = Vec::new();
    for (x, y, wide, tall) in [
        (-0.515, 0.165, 0.68, 0.235),
        (-0.515, -0.160, 0.68, 0.235),
        (0.375, 0.165, 0.80, 0.235),
        (0.300, -0.160, 0.65, 0.235),
    ] {
        small.push(slab([wide, tall, 0.016], [x, y, -0.024], faded));
        small.push(slab(
            [wide - 0.10, tall - 0.10, 0.014],
            [x, y, -0.034],
            paint,
        ));
    }
    // The hinges it was lifted from, and a board nailed across a split.
    for x in [-0.70, 0.62] {
        small.push(slab([0.15, 0.030, 0.012], [x, 0.335, -0.026], Coat::Iron));
    }
    small.push(tipped(
        slab(
            [0.12, 0.84, 0.024],
            [-0.045, 0.012, -0.036],
            Coat::Plain(Wood::New),
        ),
        quat_z(0.09),
    ));
    parts.extend(bind(small));
    parts.push(boss(
        [0.030, 0.030, 0.028],
        [6, 10],
        [0.12, -0.285, -0.060],
        Coat::Bronze,
    ));
    for (x, y) in [
        (-0.015, 0.33),
        (-0.080, 0.34),
        (-0.010, -0.33),
        (-0.072, -0.32),
    ] {
        parts.push(boss([0.011; 3], [4, 6], [x, y, -0.050], Coat::Iron));
    }
    parts
}

/// A tin hung from the rail by its wire, a flower in it.
fn window_box(x: f32) -> Vec<Generator> {
    let size = [0.062, 0.135];
    let foot = [x, RAIL - 0.265, -0.095];
    let mut parts = tin(foot, size, Coat::Tin);
    parts.push(hoop(
        [size[0] + 0.001, 0.010],
        [5, 14],
        plus(foot, [0.0, 0.060, 0.0]),
        Coat::Paint([0.70, 0.17, 0.10]),
    ));
    parts.push(limb(
        &[
            [x - 0.060, foot[1] + 0.12, -0.095, 0.010],
            [x - 0.040, RAIL - 0.06, -0.125, 0.010],
            [x, RAIL + 0.075, -0.012, 0.010],
            [x + 0.040, RAIL - 0.06, -0.125, 0.010],
            [x + 0.060, foot[1] + 0.12, -0.095, 0.010],
        ],
        [4, 3],
        Coat::Iron,
    ));
    let earth = plus(foot, [0.0, tin_earth(size[1]), 0.0]);
    parts.push(
        Garden::new(4)
            .with(Plant::Rose(0.95), earth, 20.0)
            .with(Plant::Rose(0.80), plus(earth, [0.012, 0.0, -0.01]), 140.0)
            .grown(),
    );
    parts
}

fn build_tree() -> Generator {
    let mut parts = trestle(-TRESTLE_X, 0);
    parts.extend(trestle(TRESTLE_X, 1));
    // The rail: one long pole, thicker at its foot.
    parts.push(firm(limb(
        &[
            [-1.26, RAIL + 0.012, 0.0, 0.060],
            [-0.40, RAIL - 0.004, 0.004, 0.056],
            [0.45, RAIL + 0.006, -0.004, 0.050],
            [1.27, RAIL + 0.020, 0.0, 0.043],
        ],
        [9, 2],
        Coat::Plain(Wood::Oak),
    )));
    for (x, r, lean) in [(-1.262, 0.053, 1.0), (1.272, 0.037, -1.0)] {
        parts.push(tipped(
            boss(
                [0.008 + 0.004, r, r],
                [5, 9],
                [x, RAIL + 0.015, 0.0],
                Coat::Plain(Wood::New),
            ),
            quat_z(0.02 * lean),
        ));
    }
    // The door leans against the front poles.
    let lean = quat_mul(quat_x(0.410), quat_z(0.022));
    parts.extend(carried(door(), [0.02, 0.525, -0.317], lean, 1.0));
    // It stands on bricks, out of the wet.
    parts.extend(bind(
        [(-0.62, 0.10), (0.66, -0.16)]
            .into_iter()
            .flat_map(|(x, turn)| {
                [(0.028, 0.0, 0.52), (0.097, 0.22, 0.44), (0.166, 0.05, 0.49)].map(
                    |(y, more, red)| {
                        tipped(
                            slab(
                                [0.225, 0.068, 0.120],
                                [x, y, -0.460],
                                Coat::Paint([red, red * 0.42, red * 0.25]),
                            ),
                            quat_y(turn + more),
                        )
                    },
                )
            })
            .collect(),
    ));
    parts.extend(window_box(-0.27));
    // What was left of the rope.
    for (r, y) in [(0.115, 0.013), (0.100, 0.036), (0.108, 0.058)] {
        parts.push(tipped(
            hoop([r, 0.0135], [5, 14], [1.02, y, 0.20], Coat::Rope),
            if y < 0.02 { id_quat() } else { quat_x(0.06) },
        ));
    }
    let root = parts.remove(0);
    // Under the foot of the left trestle's back pole.
    held(root, [0.24, 0.24], [-TRESTLE_X, 0.47], parts)
}
