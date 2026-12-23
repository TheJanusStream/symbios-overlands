//! Brass observatory - a Steampunk secondary built on a crest (#972): a drum
//! of cream tiles whose iron stems run on up as the ribs of its green copper
//! dome. One bay of the dome is rolled aside, and a great brass telescope
//! looks out; dome and telescope turn together, slowly, after a star. Before
//! it on the terrace an orrery goes round inside a standing ring of brass,
//! its sun a lamp.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use crate::catalogue::items::fx::light::{Lamp, lit};
use crate::catalogue::items::util::{
    bind, boss, cut_round, disc, drum, firm, footing_disc, hoop, id_quat, limb, nest, plus,
    quat_mul, quat_x, quat_y, quat_z, steady, thrown, turned, turning, up_along, upright, with_cut,
    wobbling,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::coats::Coat;
use super::fittings::{DOME, window};
use super::flora::{bud, leaves, lily, railing};
use super::fx;
use super::gears::{Run, Wheel};
use super::masonry::{door, marquise, steps};
use super::wrought::Wrought;

pub struct BrassObservatory;

/// Half the ground it keeps to itself.
const CLEARANCE: f32 = 12.0;

impl CatalogueEntry for BrassObservatory {
    fn slug(&self) -> &'static str {
        "brass_observatory"
    }
    fn name(&self) -> &'static str {
        "Brass Observatory"
    }
    fn description(&self) -> &'static str {
        "Tiled observatory whose copper dome turns with its brass telescope, an orrery before it."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    /// Leads a settlement of its theme as its landmark (#1783).
    fn leads(&self) -> bool {
        true
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Steampunk]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::STEAM_BAND
    }
    /// Built high, under the open sky, as its kind is.
    fn site(&self) -> crate::catalogue::SitePreference {
        crate::catalogue::SitePreference::Crest
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: CLEARANCE,
            min_spawn_dist: 40.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The round terrace.
const TERRACE: f32 = 8.6;
const FLOOR: f32 = 0.74;
/// The drum's middle, its radius and its walls' end.
const DRUM: [f32; 2] = [-2.15, 1.75];
const R: f32 = 4.55;
const WALL: f32 = 7.10;
/// The dome.
const DOME_R: f32 = 4.42;
const DOME_H: f32 = 4.55;
const BAYS: usize = 12;
/// The orrery's middle, its sun's height, and the ring it goes round in.
const SUN: [f32; 3] = [4.70, 4.15, -3.35];
const RING: f32 = 3.25;

fn build_tree() -> Generator {
    let mut parts = vec![footing_disc(TERRACE - 0.1, CLEARANCE)];
    parts.extend(steps(
        0.0,
        4.2,
        -TERRACE + 0.16,
        FLOOR,
        2,
        0.42,
        Coat::Stone,
    ));
    // What stands leans a little over its plinth in a worn world, and the
    // floor with it, so the plinth ends a hand under the floor.
    parts.push(firm(thrown(
        &[(TERRACE - 0.12, 0.0), (TERRACE - 0.16, 0.05), (0.0, 0.05)],
        32,
        [0.0, FLOOR - 0.005, 0.0],
        Coat::Floor,
    )));
    parts.push(cut_round(
        &[(TERRACE - 0.01, 0.0), (TERRACE - 0.01, 0.32)],
        40,
        [0.0, FLOOR - 0.36, 0.0],
        Coat::Oxblood,
    ));
    parts.push(cut_round(
        &[
            (TERRACE + 0.05, 0.0),
            (TERRACE + 0.05, 0.14),
            (TERRACE - 0.22, 0.14),
        ],
        40,
        [0.0, FLOOR - 0.10, 0.0],
        Coat::Garnet,
    ));
    parts.extend(house());
    parts.push(dome());
    parts.extend(orrery());
    // A rail round the terrace, open to the front.
    const SIDES: usize = 14;
    let far = TERRACE - 0.32;
    let one = railing(2.0 * far * (PI / SIDES as f32).sin() - 0.02, 1.05);
    let inner = far * (PI / SIDES as f32).cos();
    let mut rail = Wrought::new();
    for i in 1..SIDES {
        let turn = quat_y(TAU * i as f32 / SIDES as f32);
        // Every other one a hair lower, where their ends lap.
        let y = FLOOR - 0.006 * (i % 2) as f32;
        rail.set(&one, turned(turn, [0.0, y, -inner]), turn);
    }
    parts.push(rail.here());
    for side in [-1.0, 1.0] {
        let turn = quat_y(side * PI / SIDES as f32);
        let foot = turned(turn, [0.0, FLOOR, -far]);
        let out = quat_y(if side > 0.0 { 0.0 } else { PI });
        let at = |x: f32, y: f32, thick: f32| {
            let [x, y, z] = plus(foot, turned(out, [x, y, 0.0]));
            [x, y, z, thick]
        };
        parts.push(limb(
            &[
                at(0.0, -0.05, 0.10),
                at(0.02, 0.9, 0.065),
                at(0.02, 2.0, 0.052),
                at(-0.10, 2.75, 0.044),
                at(-0.40, 3.02, 0.038),
                at(-0.66, 2.88, 0.032),
                at(-0.70, 2.66, 0.028),
            ],
            [8, 3],
            Coat::Iron,
        ));
        parts.push(leaves(Coat::Brass, 0.10, 0.50, 6, 0.2).part(foot, id_quat()));
        let [x, y, z, _] = at(-0.70, 2.68, 0.0);
        parts.extend(lily(
            [x, y, z],
            0.50,
            Coat::Amber,
            Some(Lamp::Bulb { over: 2.2 }),
        ));
    }
    let floor = firm(cut_round(
        &[(TERRACE, 0.0), (TERRACE, FLOOR - 0.16), (0.0, FLOOR - 0.16)],
        40,
        [0.0; 3],
        Coat::Oxblood,
    ));
    let mut root = nest(floor, bind(parts));
    root.audio = fx::engine_chug();
    root
}

/// The tiled drum, its windows and its door.
fn house() -> Vec<Generator> {
    let [x, z] = DRUM;
    let foot = [x, FLOOR, z];
    let high = WALL - FLOOR;
    let mut parts = vec![
        firm(cut_round(
            &[(R, 0.0), (R, high), (0.0, high)],
            36,
            foot,
            Coat::Cream,
        )),
        cut_round(
            &[
                (R + 0.16, 0.0),
                (R + 0.16, 0.95),
                (R + 0.02, 1.02),
                (R + 0.02, 1.05),
            ],
            36,
            foot,
            Coat::Oxblood,
        ),
        cut_round(
            &[(R + 0.05, 0.0), (R + 0.05, 0.62), (R - 0.1, 0.62)],
            36,
            [x, WALL - 1.02, z],
            Coat::Diaper(0.22),
        ),
        cut_round(
            &[
                (R + 0.08, 0.0),
                (R + 0.24, 0.12),
                (R + 0.24, 0.30),
                (R + 0.40, 0.40),
                (R + 0.40, 0.52),
                (R - 0.4, 0.52),
            ],
            36,
            [x, WALL - 0.40, z],
            Coat::Garnet,
        ),
        hoop(
            [R + 0.18, 0.055],
            [6, 36],
            [x, FLOOR + 1.02, z],
            Coat::Ivory,
        ),
        hoop([R + 0.09, 0.050], [6, 36], [x, WALL - 1.04, z], Coat::Brass),
        hoop([R + 0.41, 0.055], [6, 36], [x, WALL + 0.06, z], Coat::Brass),
    ];
    // The stems: up the wall between the windows, and out under the dome.
    let mut stem = Wrought::new();
    stem.cane(
        Coat::Iron,
        &[
            [R + 0.34, 0.0, 0.0, 0.16],
            [R + 0.20, 0.8, 0.0, 0.125],
            [R + 0.12, 2.2, 0.0, 0.110],
            [R + 0.12, 4.6, 0.0, 0.100],
            [R + 0.20, 5.6, 0.0, 0.095],
            [R + 0.50, 6.20, 0.0, 0.085],
        ],
    );
    stem.set(
        &leaves(Coat::Brass, 0.11, 0.55, 5, 0.0),
        [R + 0.13, 4.7, 0.0],
        id_quat(),
    );
    let mut stems = Wrought::new();
    // The bay to the front is the door's.
    stems.round(&stem, BAYS, FRAC_PI_2 + PI / BAYS as f32);
    parts.push(stems.part(foot, id_quat()));
    let bay = |i: usize| quat_y(TAU * i as f32 / BAYS as f32);
    let light = window(1.24, 2.75, 2, [Coat::Garnet, Coat::Ivory], 0.13);
    for i in 1..BAYS {
        let turn = bay(i);
        let at = plus(foot, turned(turn, [0.0, 1.32, -R - 0.01]));
        parts.push(light.part(at, turn));
    }
    parts.push(door(1.45, 2.25, Coat::Garnet).part(plus(foot, [0.0, 0.04, -R - 0.10]), id_quat()));
    parts.extend(marquise(
        plus(foot, [0.0, 3.36, -R - 0.18]),
        1.75,
        2.0,
        id_quat(),
    ));
    parts
}

/// The dome with its telescope: all of it turns.
fn dome() -> Generator {
    let [x, z] = DRUM;
    let foot = [x, WALL + 0.10, z];
    let share = |out: f32, r: f32| -> Vec<(f32, f32)> {
        DOME.iter()
            .map(|[a, b]| (a * r + out, b * (DOME_H + out)))
            .collect()
    };
    let mut skin = share(0.0, DOME_R);
    let mut lining = share(-0.16, DOME_R);
    lining.reverse();
    skin.extend(lining);
    // A cut lathe opens round +X; the open bay looks to the front.
    let bay = 1.0 / BAYS as f32;
    let mut shell = thrown(&skin, 36, foot, Coat::Scales);
    shell.kind = with_cut(shell.kind, [bay / 2.0, 1.0 - bay / 2.0], [0.0, 1.0], 0.0);
    shell.transform.rotation = quat_y(FRAC_PI_2);
    let mut parts = vec![shell];
    // The bay's own shutter, rolled aside over its neighbour.
    let mut shutter = thrown(&share(0.14, DOME_R)[..7], 36, foot, Coat::Garnet);
    shutter.kind = with_cut(shutter.kind, [0.0, bay * 0.96], [0.0, 1.0], 0.0);
    shutter.transform.rotation = quat_y(FRAC_PI_2 - TAU * bay * 0.54);
    parts.push(shutter);
    let mut rib = Wrought::new();
    let run: Vec<[f32; 4]> = DOME
        .iter()
        .map(|[a, b]| [a * DOME_R + 0.05, b * DOME_H, 0.0, 0.105 - 0.03 * b])
        .collect();
    rib.cane(Coat::Iron, &run);
    let mut ribs = Wrought::new();
    ribs.round(&rib, BAYS, FRAC_PI_2 + PI / BAYS as f32);
    parts.push(ribs.part(foot, id_quat()));
    parts.push(hoop(
        [DOME_R + 0.10, 0.11],
        [6, 40],
        plus(foot, [0.0, 0.06, 0.0]),
        Coat::Brass,
    ));
    let crown = plus(foot, [0.0, DOME_H - 0.05, 0.0]);
    parts.push(thrown(
        &[
            (0.62, 0.0),
            (0.66, 0.10),
            (0.42, 0.24),
            (0.30, 0.52),
            (0.0, 0.60),
        ],
        16,
        crown,
        Coat::Brass,
    ));
    parts.extend(bud(plus(crown, [0.0, 0.50, 0.0]), 1.45, Coat::Brass));
    parts.extend(telescope(plus(foot, [0.0, 1.35, 0.4])));
    // A room lit from inside, seen past the telescope.
    parts.push(boss(
        [0.5, 0.5, 0.5],
        [6, 10],
        plus(foot, [0.0, 0.9, 1.6]),
        Coat::NightLamp,
    ));
    let hub = drum(DOME_R - 0.4, 0.10, 24, foot, Coat::Dark);
    turning(hub, [0.0, 1.0, 0.0], wobbling(16.0, 110.0), bind(parts))
}

/// The telescope on its pier, `at` its middle, looking out and up.
fn telescope(at: [f32; 3]) -> Vec<Generator> {
    let rise: f32 = 0.66;
    let way = [0.0, rise.sin(), -rise.cos()];
    let along = |far: f32| plus(at, way.map(|v| v * far));
    let turn = up_along(way);
    let tube = [
        (0.0, 0.0),
        (0.20, 0.0),
        (0.24, 0.40),
        (0.40, 0.55),
        (0.62, 0.95),
        (0.66, 1.05),
        (0.66, 4.70),
        (0.60, 4.80),
        (0.53, 4.90),
        (0.53, 7.30),
        (0.62, 7.42),
        (0.74, 8.35),
        (0.68, 8.35),
        (0.55, 7.50),
        (0.0, 7.48),
    ];
    let mut body = thrown(&tube, 22, along(-1.9), Coat::Brass);
    body.transform.rotation = turn;
    let mut parts = vec![body];
    let mut trim = Wrought::new();
    for (far, r, thick, coat) in [
        (-0.75, 0.71, 0.14, Coat::Garnet),
        (1.15, 0.70, 0.10, Coat::OldBrass),
        (2.70, 0.72, 0.16, Coat::Garnet),
        (4.15, 0.575, 0.09, Coat::OldBrass),
        (5.40, 0.61, 0.12, Coat::Garnet),
    ] {
        trim.drum(coat, [r, thick], [0.0, far, 0.0], id_quat(), 0.0);
    }
    // The finder on its back.
    trim.rod(Coat::Copper, [0.0, -0.6, 0.92], [0.0, 2.7, 0.92], 0.10, 0.0);
    trim.rod(Coat::Brass, [0.0, 2.6, 0.92], [0.0, 2.95, 0.92], 0.135, 0.0);
    for far in [0.0, 2.0] {
        trim.block(Coat::Brass, [0.09, 0.10, 0.34], [0.0, far, 0.80]);
    }
    parts.push(trim.part(at, turn));
    let mut lens = drum(0.60, 0.05, 20, along(5.72), Coat::Blue);
    lens.transform.rotation = turn;
    parts.push(lens);
    let mut pier = Wrought::new();
    for side in [-0.82, 0.82] {
        pier.block(Coat::Iron, [0.14, 1.7, 0.62], plus(at, [side, -0.65, 0.0]));
        pier.coin(Coat::Brass, [0.05, 0.05], plus(at, [side, 0.0, 0.0]));
    }
    parts.push(pier.here());
    parts
}

/// The orrery: its ring, its table of wheels, and five planets on their arms.
fn orrery() -> Vec<Generator> {
    let [x, y, z] = SUN;
    let foot = [x, FLOOR, z];
    let mut parts = vec![
        firm(cut_round(
            &[
                (1.62, 0.0),
                (1.62, 0.20),
                (1.36, 0.20),
                (1.36, 0.40),
                (0.0, 0.40),
            ],
            16,
            foot,
            Coat::Stone,
        )),
        firm(cut_round(
            &[
                (1.05, 0.0),
                (1.05, 0.08),
                (0.86, 0.16),
                (0.86, 0.74),
                (1.05, 0.84),
                (1.05, 0.94),
                (0.0, 0.94),
            ],
            16,
            plus(foot, [0.0, 0.38, 0.0]),
            Coat::Cream,
        )),
        hoop(
            [0.89, 0.04],
            [6, 20],
            plus(foot, [0.0, 0.60, 0.0]),
            Coat::Garnet,
        ),
        hoop(
            [0.89, 0.04],
            [6, 20],
            plus(foot, [0.0, 1.06, 0.0]),
            Coat::Garnet,
        ),
        thrown(
            &[
                (0.36, 0.0),
                (0.16, 0.20),
                (0.085, 0.55),
                (0.080, 1.6),
                (0.15, 1.74),
                (0.0, 1.74),
            ],
            12,
            plus(foot, [0.0, 1.30, 0.0]),
            Coat::Brass,
        ),
        lit(
            boss([0.40, 0.40, 0.40], [12, 20], SUN, Coat::Lamp),
            Lamp::Bulb { over: 3.2 },
        ),
    ];
    // The standing ring, marked by the hour, and the sun's rays.
    let mut ring = hoop([RING, 0.085], [8, 56], SUN, Coat::Brass);
    ring.transform.rotation = upright();
    parts.push(ring);
    let mut slant = hoop([RING - 0.14, 0.045], [6, 56], SUN, Coat::Copper);
    slant.transform.rotation = quat_z(0.41);
    parts.push(slant);
    let mut marks = Wrought::new();
    let mut mark = Wrought::new();
    mark.block(Coat::Garnet, [0.07, 0.24, 0.20], [0.0, RING, 0.0]);
    let mut small = Wrought::new();
    small.block(Coat::Iron, [0.035, 0.22, 0.18], [0.0, RING, 0.0]);
    for i in 0..24 {
        let what = if i % 6 == 0 { &mark } else { &small };
        marks.set(what, [0.0; 3], quat_z(TAU * i as f32 / 24.0));
    }
    let mut ray = Wrought::new();
    ray.sheet(
        Coat::Brass,
        &[[-0.05, 0.38], [0.05, 0.38], [0.0, 0.64]],
        0.0,
    );
    for i in 0..12 {
        marks.set(&ray, [0.0; 3], quat_z(TAU * (i as f32 + 0.5) / 12.0));
    }
    parts.push(marks.part(SUN, id_quat()));
    // The table: a wheel the size of the year, and the pinion that turns it.
    let year = Run::new([0.0, 0.0], 64, 0.032, 3.75);
    let day = year.meshed(16, -2.2);
    let flat = quat_x(-FRAC_PI_2);
    let table = FLOOR + 1.40;
    let wheel = |arms: usize, coats: [Coat; 3]| Wheel {
        thick: 0.09,
        arms,
        coats,
    };
    let place = |run: &Run| plus([x, table, z], turned(flat, [run.at[0], run.at[1], 0.0]));
    parts.push(
        wheel(6, [Coat::Brass, Coat::Garnet, Coat::Copper]).turned_on(&year, place(&year), flat),
    );
    parts.push(
        wheel(0, [Coat::Copper, Coat::Brass, Coat::Steel]).turned_on(&day, place(&day), flat),
    );
    let [dx, _, dz] = place(&day);
    let mut box_ = Wrought::new();
    box_.rod(
        Coat::Steel,
        [dx, FLOOR + 0.35, dz],
        [dx, table + 0.16, dz],
        0.035,
        0.0,
    );
    box_.drum(
        Coat::Walnut,
        [0.26, 0.42],
        [dx, FLOOR + 0.60, dz],
        id_quat(),
        0.0,
    );
    box_.drum(
        Coat::Brass,
        [0.28, 0.06],
        [dx, FLOOR + 0.79, dz],
        id_quat(),
        0.0,
    );
    parts.push(box_.here());
    // The planets: how far out, how big, how quick, and in what.
    for (i, (far, size, rate, coat)) in [
        (0.90, 0.090, 24.0, Coat::Copper),
        (1.32, 0.130, 15.0, Coat::Ivory),
        (1.80, 0.145, 10.0, Coat::Enamel),
        (2.32, 0.230, 6.0, Coat::Garnet),
        (2.86, 0.190, 3.75, Coat::OldBrass),
    ]
    .into_iter()
    .enumerate()
    {
        let level = y - 0.52 - 0.115 * i as f32;
        let mut arm = Wrought::new();
        arm.cane(
            Coat::Brass,
            &[
                [0.06, 0.0, 0.0, 0.030],
                [far * 0.72, 0.0, 0.0, 0.026],
                [far * 0.95, 0.07, 0.0, 0.022],
                [far, y - level - size * 0.7, 0.0, 0.016],
            ],
        );
        arm.drum(
            Coat::Garnet,
            [0.050, 0.07],
            [far * 0.72, 0.0, 0.0],
            id_quat(),
            0.0,
        );
        // Its counterweight.
        arm.rod(Coat::Brass, [0.0; 3], [-0.34, 0.0, 0.0], 0.028, 0.0);
        arm.drum(
            Coat::OldBrass,
            [0.070, 0.10],
            [-0.34, 0.0, 0.0],
            quat_z(FRAC_PI_2),
            0.0,
        );
        let start = 1.1 + 2.3 * i as f32;
        let turn = quat_y(start);
        let at = plus([x, level, z], turned(turn, [far, y - level, 0.0]));
        let mut goes = vec![
            arm.part([x, level, z], turn),
            boss([size; 3], [10, 16], at, coat),
        ];
        match i {
            2 => {
                // The earth has a moon, on an arm of its own.
                let mut moon = Wrought::new();
                moon.rod(Coat::Steel, [0.0; 3], [0.30, 0.0, 0.0], 0.010, 0.0);
                let hub = drum(
                    0.030,
                    0.05,
                    8,
                    plus(at, [0.0, size + 0.02, 0.0]),
                    Coat::Steel,
                );
                let far = plus(at, [0.30, size + 0.02, 0.0]);
                goes.push(turning(
                    hub,
                    [0.0, 1.0, 0.0],
                    steady(75.0),
                    vec![
                        moon.part(plus(at, [0.0, size + 0.02, 0.0]), id_quat()),
                        boss([0.052; 3], [6, 10], far, Coat::Face),
                    ],
                ));
            }
            3 => goes.push(hoop([size * 0.985, 0.030], [5, 18], at, Coat::Ivory)),
            4 => {
                let mut ring = disc(size * 1.95, 0.022, 24, at, Coat::Copper);
                ring.transform.rotation = quat_mul(turn, quat_x(FRAC_PI_2 - 0.35));
                goes.push(ring);
            }
            _ => {}
        }
        let hub = drum(0.085, 0.09, 10, [x, level, z], Coat::Brass);
        parts.push(turning(hub, [0.0, 1.0, 0.0], steady(rate), goes));
    }
    parts
}
