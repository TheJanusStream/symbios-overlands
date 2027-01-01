//! The kiosk (#2162) - eight painted walls under a green copper roof with a
//! scalloped hem, as they stood at Berlin's crossings from 1905 on: papers
//! and picture books at its corners, fruit under them, sweets in jars on the
//! hatch's board, a milk-glass lamp that comes on at dusk, and two stools
//! for those who have an hour.
//!
//! All the joinery is one drawing. A wall is drawn once, looking to the
//! front, and set round; the hatch is the one that is left out.
//!
//! What is for sale has no names on it, only pictures. At the back, over the
//! door and under the eaves, somebody has built without a permit.

use std::f32::consts::{FRAC_PI_4, PI};

use crate::items::util::{
    assemble, boss, cut_round, drum, firm, limb, quat_mul, quat_x, quat_y, quat_z, seat, steady,
    thrown, tipped, turning,
};
use crate::making::light::{Lamp, lit};
use crate::making::tight::tight;
use crate::making::wrought::{P, Wrought};
use crate::pds::Generator;
use crate::{CatalogueEntry, Footprint, StructureRole};

use super::super::coats::{Coat, Wood};
use super::super::craft::bud;
use super::coats::Finish;

/// Petrol blue, many coats of it, and the cream it is set off with.
const BLUE: Finish = Finish::Of(Coat::Paint([0.030, 0.150, 0.175]));
const CREAM: Finish = Finish::Of(Coat::Paint([0.760, 0.690, 0.520]));
const RED: Finish = Finish::Of(Coat::Paint([0.560, 0.065, 0.040]));
const GOLD: Coat = Coat::Paint([0.800, 0.420, 0.060]);
const YELLOW: Finish = Finish::Of(GOLD);

/// From the middle to a wall, and half of a wall's width.
const WALL: f32 = 0.960;
const HALF: f32 = 0.3977;
/// The floor, the sill, the head of the hatch and the eaves.
const FLOOR: f32 = 0.120;
const SILL: f32 = 0.960;
const HEAD: f32 = 1.980;
const EAVES: f32 = 2.260;
/// From the middle to the middle of the roof's side, and to its corner.
const HEM: f32 = 1.200;
const CORNER: f32 = 1.300;
/// The middle of the swallows' nest, up the wall.
const NEST: f32 = 2.020;
/// Where the stools stand.
const STOOL: P = [0.400, -1.480];
const PERCH: f32 = 0.620;

pub struct Kiosk;

impl CatalogueEntry for Kiosk {
    fn slug(&self) -> &'static str {
        "square_kiosk"
    }
    fn name(&self) -> &'static str {
        "Kiosk"
    }
    fn description(&self) -> &'static str {
        "Papers, fruit and sweets under a scalloped copper roof, and two stools."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Yard
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 1.75,
            min_spawn_dist: 0.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

type Drawing = Wrought<Finish>;

/// A panel on the wall that looks to the front: a cream frame, and a field
/// in it that stands a little prouder.
fn panel(of: &mut Drawing, [low, high]: [f32; 2], half: f32) {
    let [tall, y] = [high - low, (high + low) / 2.0];
    of.block(CREAM, [2.0 * half, tall, 0.030], [0.0, y, -WALL - 0.030]);
    of.block(
        BLUE,
        [2.0 * half - 0.070, tall - 0.070, 0.030],
        [0.0, y, -WALL - 0.036],
    );
}

/// What a wall has above its sill.
#[derive(Clone, Copy, PartialEq)]
enum Upper {
    Window,
    Papers(f32),
    Door,
}

/// A wall from its sill to the eaves, looking to the front.
fn upper(kind: Upper) -> Drawing {
    let mut wall = Wrought::new();
    wall.block(
        BLUE,
        [2.0 * HALF, EAVES - SILL, 0.050],
        [0.0, (EAVES + SILL) / 2.0, -WALL],
    );
    match kind {
        Upper::Window => {
            let y = 1.560;
            wall.block(CREAM, [0.600, 0.840, 0.030], [0.0, y, -WALL - 0.030]);
            wall.block(
                Finish::MilkGlass,
                [0.520, 0.760, 0.020],
                [0.0, y, -WALL - 0.040],
            );
            wall.block(CREAM, [0.026, 0.780, 0.030], [0.0, y, -WALL - 0.046]);
            wall.block(CREAM, [0.540, 0.026, 0.026], [0.0, 1.700, -WALL - 0.046]);
        }
        Upper::Papers(turn) => {
            // Three laths, and the papers that hang over them.
            for y in [1.180, 1.540, 1.900] {
                wall.block(CREAM, [0.700, 0.026, 0.026], [0.0, y, -WALL - 0.038]);
            }
            let prints = [paper(0), paper(1), paper(2)];
            let places = [[-0.215, 1.760], [0.020, 1.770], [0.235, 1.755]];
            for (i, [x, y]) in places.into_iter().enumerate() {
                for (row, print) in [(0, i), (1, i + 1)] {
                    let tilt = turn * [0.05, -0.035, 0.03][(i + row) % 3];
                    wall.set(
                        &prints[print % 3],
                        [x, y - 0.360 * row as f32, -WALL - 0.056 - 0.003 * i as f32],
                        quat_mul(quat_x(-0.06), quat_z(tilt)),
                    );
                }
            }
        }
        Upper::Door => panel(&mut wall, [1.060, 1.920], 0.300),
    }
    wall
}

/// A picture paper: a hill and the sun, a sail on the sea, a tulip.
fn paper(which: usize) -> Drawing {
    let mut sheet = Wrought::new();
    let [a, b] = [0.108, 0.150];
    let coat = [CREAM, YELLOW, CREAM][which];
    sheet.sheet(coat, &[[-a, -b], [a, -b], [a, b], [-a, b]], 0.0);
    let mut print = |coat: Finish, outline: &[P], layer: f32| {
        sheet.sheet(coat, outline, -0.002 * layer);
    };
    match which {
        0 => {
            print(
                RED,
                &[
                    [-0.01, 0.03],
                    [0.05, 0.03],
                    [0.07, 0.08],
                    [0.02, 0.11],
                    [-0.03, 0.08],
                ],
                1.0,
            );
            print(
                BLUE,
                &[
                    [-0.09, -0.13],
                    [0.09, -0.13],
                    [0.09, -0.02],
                    [-0.03, 0.05],
                    [-0.09, 0.0],
                ],
                2.0,
            );
        }
        1 => {
            print(
                BLUE,
                &[[-0.09, -0.13], [0.09, -0.13], [0.09, -0.05], [-0.09, -0.05]],
                1.0,
            );
            print(CREAM, &[[-0.05, -0.03], [0.05, -0.03], [0.0, 0.12]], 2.0);
            print(
                RED,
                &[[-0.04, -0.07], [0.04, -0.07], [0.07, -0.04], [-0.07, -0.04]],
                3.0,
            );
        }
        _ => {
            print(
                RED,
                &[
                    [-0.03, 0.0],
                    [0.03, 0.0],
                    [0.06, 0.10],
                    [0.0, 0.06],
                    [-0.06, 0.10],
                ],
                1.0,
            );
            print(
                BLUE,
                &[[-0.01, -0.13], [0.01, -0.13], [0.01, 0.0], [-0.01, 0.0]],
                1.5,
            );
            print(BLUE, &[[0.0, -0.12], [0.06, -0.03], [0.02, -0.06]], 2.0);
        }
    }
    sheet
}

/// A tray of fruit under the papers, its back to the wall.
fn tray(fruit: Finish) -> Drawing {
    let mut apple = Wrought::new();
    apple.drum(fruit, [0.050, 0.030], [0.0; 3], quat_y(0.0), 0.0);
    apple.drum(fruit, [0.050, 0.026], [0.0, 0.028, 0.0], quat_y(0.0), 0.42);
    apple.drum(fruit, [0.050, 0.026], [0.0, -0.028, 0.0], quat_x(PI), 0.42);
    let mut tray = Wrought::new();
    tray.block(CREAM, [0.660, 0.020, 0.300], [0.0, 0.0, 0.0]);
    for side in [-1.0_f32, 1.0] {
        tray.block(CREAM, [0.660, 0.085, 0.018], [0.0, 0.030, side * 0.150]);
        tray.block(CREAM, [0.018, 0.084, 0.290], [side * 0.325, 0.030, 0.0]);
    }
    for i in 0..13 {
        let row = [0, 0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2][i];
        let place = [0, 1, 2, 3, 4, 0, 1, 2, 3, 0, 1, 2, 3][i] as f32;
        let x = if row == 0 {
            place * 0.118 - 0.236
        } else {
            place * 0.122 - 0.183 + 0.030 * (row - 1) as f32
        };
        let y = [0.046, 0.056, 0.047][row] + 0.003 * (i % 3) as f32;
        let lean = quat_z(0.30 * ((i * 5) % 7) as f32 - 0.9);
        tray.set(&apple, [x, y, row as f32 * 0.088 - 0.090], lean);
    }
    tray
}

/// All that is joined and painted.
fn joinery() -> Drawing {
    let mut all = Wrought::new();
    let mut post = Wrought::new();
    post.block(
        CREAM,
        [0.085, EAVES - FLOOR + 0.02, 0.085],
        [0.0, (EAVES + FLOOR) / 2.0, -1.030],
    );
    all.round(&post, 8, FRAC_PI_4 / 2.0);

    let mut lower = Wrought::new();
    lower.block(
        BLUE,
        [2.0 * HALF, SILL - FLOOR + 0.02, 0.050],
        [0.0, (SILL + FLOOR) / 2.0, -WALL],
    );
    panel(&mut lower, [0.240, 0.800], 0.300);
    lower.block(
        CREAM,
        [0.800, 0.040, 0.130],
        [0.0, SILL - 0.005, -WALL - 0.010],
    );
    // The eaves' hem, four tongues a side in two colours.
    let wide = 2.0 * HEM * (FRAC_PI_4 / 2.0).tan() / 4.0;
    for (i, coat) in [RED, CREAM, RED, CREAM].into_iter().enumerate() {
        let a = wide / 2.0;
        lower.sheet_turned(
            coat,
            &[
                [-a, 0.0],
                [-a, -0.070],
                [-0.68 * a, -0.125],
                [0.0, -0.148],
                [0.68 * a, -0.125],
                [a, -0.070],
                [a, 0.0],
            ],
            [wide * (i as f32 - 1.5), EAVES + 0.010, -HEM + 0.004],
            quat_y(0.0),
        );
    }
    all.round(&lower, 8, 0.0);

    // Counted from the hatch round by the left: papers beside it on both
    // sides, then windows, and the door at the back.
    for (i, kind) in [
        Upper::Papers(1.0),
        Upper::Window,
        Upper::Papers(-0.6),
        Upper::Door,
        Upper::Window,
        Upper::Window,
        Upper::Papers(-1.0),
    ]
    .into_iter()
    .enumerate()
    {
        let turn = FRAC_PI_4 * (i + 1) as f32;
        all.set(&upper(kind), [0.0; 3], quat_y(turn));
    }
    for (turn, fruit) in [(FRAC_PI_4, RED), (-FRAC_PI_4, YELLOW)] {
        let out = [-turn.sin(), -turn.cos()].map(|v| v * (WALL + 0.195));
        all.set(
            &tray(fruit),
            [out[0], SILL + 0.050, out[1]],
            quat_mul(quat_y(turn), quat_x(-0.22)),
        );
        // What holds it up.
        let mut under = Wrought::new();
        for side in [-1.0_f32, 1.0] {
            under.bar(
                CREAM,
                [side * 0.24, 0.820, -WALL - 0.030],
                [side * 0.24, SILL + 0.035, -WALL - 0.260],
                0.030,
            );
        }
        all.set(&under, [0.0; 3], quat_y(turn));
    }

    // The hatch: its head, its board on two brackets, and a shelf inside.
    all.block(
        BLUE,
        [2.0 * HALF, EAVES - HEAD, 0.050],
        [0.0, (EAVES + HEAD) / 2.0, -WALL],
    );
    all.block(CREAM, [0.740, 0.050, 0.070], [0.0, HEAD, -WALL - 0.012]);
    all.block(
        CREAM,
        [0.860, 0.040, 0.440],
        [0.0, SILL + 0.045, -WALL - 0.130],
    );
    for side in [-1.0_f32, 1.0] {
        all.bar(
            CREAM,
            [side * 0.30, 0.690, -WALL - 0.040],
            [side * 0.30, SILL + 0.020, -WALL - 0.290],
            0.040,
        );
    }
    all.block(CREAM, [0.760, 0.030, 0.220], [0.0, 1.240, WALL - 0.140]);
    for (i, coat) in [RED, YELLOW, CREAM, RED, YELLOW, RED]
        .into_iter()
        .enumerate()
    {
        let high = [0.20, 0.15, 0.24, 0.17, 0.21, 0.14][i];
        all.block(
            coat,
            [0.085, high, 0.130],
            [0.110 * i as f32 - 0.275, 1.255 + high / 2.0, WALL - 0.140],
        );
    }
    // The sweets on the board, in jars with lids, and a pile of papers.
    for (x, coat) in [(-0.335, RED), (-0.215, YELLOW), (-0.095, RED)] {
        let foot = SILL + 0.065;
        all.drum(
            coat,
            [0.050, 0.110],
            [x, foot + 0.055, -1.120],
            quat_y(0.0),
            0.0,
        );
        all.drum(
            CREAM,
            [0.038, 0.030],
            [x, foot + 0.125, -1.120],
            quat_y(0.0),
            0.1,
        );
    }
    let pile = SILL + 0.065;
    all.block_turned(
        CREAM,
        [0.230, 0.050, 0.300],
        [0.255, pile + 0.025, -1.110],
        quat_y(0.06),
    );
    all.set(&paper(1), [0.255, pile + 0.054, -1.110], quat_x(PI / 2.0));
    // The stick of the windmill at the hatch's post.
    all.bar(
        YELLOW,
        [0.400, 1.440, -0.980],
        [0.450, 1.560, -1.196],
        0.014,
    );
    // The arm the lamp hangs from.
    let [out, under] = [-WALL - 0.110, HEAD + 0.070];
    all.bar(
        YELLOW,
        [0.0, under, -WALL],
        [0.0, under, out - 0.010],
        0.022,
    );
    all.bar(YELLOW, [0.0, under, out], [0.0, 1.890, out], 0.020);
    // The open bills in the swallows' nest (`nest`).
    for (x, lift) in [(-0.036, 0.0), (0.040, 0.014)] {
        let over = quat_x(0.95);
        all.drum(
            YELLOW,
            [0.017, 0.040],
            [x, NEST + 0.086 + lift, WALL + 0.146],
            over,
            0.7,
        );
    }
    // The door's knob.
    all.drum(
        YELLOW,
        [0.026, 0.060],
        [-0.230, 1.020, WALL + 0.090],
        quat_x(PI / 2.0),
        0.0,
    );
    all
}

/// The roof: a bell of copper over the eaves, and a small one on that.
fn roof() -> Vec<Generator> {
    let bell = cut_round(
        &[
            (0.0, EAVES - 0.010),
            (CORNER, EAVES - 0.010),
            (CORNER, EAVES + 0.045),
            (1.060, EAVES + 0.145),
            (0.760, EAVES + 0.330),
            (0.520, EAVES + 0.560),
            (0.400, EAVES + 0.740),
            (0.440, EAVES + 0.765),
            (0.430, EAVES + 0.800),
            (0.350, EAVES + 0.930),
            (0.180, EAVES + 1.040),
            (0.0, EAVES + 1.080),
        ],
        8,
        [0.0; 3],
        Coat::Patina,
    );
    vec![
        firm(tipped(bell, quat_y(FRAC_PI_4 / 2.0))),
        bud([0.0, EAVES + 1.060, 0.0], 0.260, GOLD),
    ]
}

/// A paper windmill on the hatch's post: what every child is bought.
fn windmill() -> Generator {
    let at = [0.450, 1.560, -1.200];
    let mut sails = Wrought::new();
    for (i, coat) in [RED, YELLOW].into_iter().enumerate() {
        let mut sail = Wrought::new();
        sail.sheet_turned(
            coat,
            &[[0.0, 0.0], [0.120, 0.020], [0.110, 0.115]],
            [0.0; 3],
            quat_y(0.28),
        );
        let mut two = Wrought::new();
        two.dialled(&sail, 2);
        sails.set(&two, [0.0; 3], quat_z(PI / 2.0 * i as f32));
    }
    let hub = boss([0.016, 0.016, 0.016], [5, 8], at, CREAM);
    turning(
        hub,
        [0.0, 0.0, 1.0],
        steady(70.0),
        vec![sails.part([at[0], at[1], at[2] - 0.012], quat_y(0.0))],
    )
}

/// The swallows' nest on the wall over the door, and who looks out of it.
fn nest() -> Vec<Generator> {
    let [y, z] = [NEST, WALL + 0.040];
    let head = |x: f32, lift: f32| {
        [
            [x, y + 0.070 + lift, z + 0.108, 0.010],
            [x, y + 0.082 + lift, z + 0.070, 0.026],
            [x, y + 0.060 + lift, z + 0.030, 0.026],
        ]
    };
    let mut both = head(-0.036, 0.0).to_vec();
    both.extend(head(0.040, 0.014).into_iter().rev());
    vec![
        boss(
            [0.100, 0.085, 0.085],
            [7, 12],
            [0.0, y, z],
            Coat::Plain(Wood::Grey),
        ),
        limb(&both, [7, 2], BLUE),
    ]
}

fn stool(x: f32) -> Vec<Generator> {
    vec![
        firm(cut_round(
            &[
                (0.0, -0.300),
                (0.170, -0.300),
                (0.170, 0.015),
                (0.045, 0.060),
                (0.026, 0.250),
                (0.115, 0.270),
                (0.026, 0.290),
                (0.026, PERCH - 0.060),
            ],
            14,
            [x, 0.0, STOOL[1]],
            BLUE,
        )),
        thrown(
            &[
                (0.0, PERCH - 0.070),
                (0.150, PERCH - 0.070),
                (0.172, PERCH - 0.030),
                (0.0, PERCH),
            ],
            16,
            [x, 0.0, STOOL[1]],
            RED,
        ),
        tipped(seat([x, PERCH, STOOL[1]], 1), quat_y(PI)),
    ]
}

fn build_tree() -> Generator {
    let mut parts = vec![firm(drum(
        1.160,
        0.800,
        24,
        [0.0, FLOOR - 0.400, 0.0],
        Coat::PlainStone,
    ))];
    // What a walker runs into: the room below the hatch's board, out of sight.
    parts.push(firm(drum(
        WALL - 0.035,
        SILL - FLOOR,
        8,
        [0.0, (SILL + FLOOR) / 2.0, 0.0],
        BLUE,
    )));
    parts.push(tight(joinery().here()));
    parts.extend(roof());
    let lamp = [0.0, 1.830, -WALL - 0.110];
    parts.push(lit(
        boss([0.085, 0.085, 0.085], [8, 14], lamp, Finish::MilkGlass),
        Lamp::Bulb { over: lamp[1] },
    ));
    parts.push(windmill());
    parts.extend(nest());
    for side in [-1.0_f32, 1.0] {
        parts.extend(stool(side * STOOL[0]));
    }
    assemble(parts)
}
