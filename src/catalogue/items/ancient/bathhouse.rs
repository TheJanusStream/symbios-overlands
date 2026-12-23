//! Bathhouse - an AncientClassical secondary. A small bath as a rich man
//! gave it to his town: a square hall under a green bronze dome with gold
//! ribs, a round room with half a dome at each side, a painted porch, and in
//! front the warm pool, two gilded dolphins leaping over it.

use std::f32::consts::{FRAC_PI_2, PI};

use crate::catalogue::items::fx::WaterDrip;
use crate::catalogue::items::fx::light::{Lamp, lit};
use crate::catalogue::items::util::{
    attach, boss, carried, drum, firm, footing, hoop, id_quat, limb, nest, plus, quat_mul, quat_x,
    quat_y, quat_z, slab, thrown, turned, turns, worn,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::coats::Coat;
use super::figures::{Goddess, Holds};
use super::fx;
use super::garden::{Amphora, dove, potted_cypress};
use super::house::{LEFT, RIGHT, door, side, window};
use super::order::{Entablature, Gable, Head, Order, arch};
use super::relief::{Band, Relief};
use crate::catalogue::items::util::bind;

pub struct Bathhouse;

impl CatalogueEntry for Bathhouse {
    fn slug(&self) -> &'static str {
        "bathhouse"
    }
    fn name(&self) -> &'static str {
        "Bathhouse"
    }
    fn description(&self) -> &'static str {
        "Domed bath of cream and red walls, gold-ribbed bronze roof, painted porch, and a steaming pool with dolphins."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::AncientClassical]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::ANCIENT_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 6.5,
            min_spawn_dist: 32.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The paved court, and the floor of the bath.
const COURT: f32 = 0.18;
const FLOOR: f32 = 0.52;
/// The hall: its side, its middle on Z, and the top of its walls.
const HALL: f32 = 4.5;
const MID: f32 = 2.05;
const WALLS: f32 = 3.55;
/// The dome: its springing and its radius.
const SPRING: f32 = 4.62;
const DOME: f32 = 1.98;

/// The hall's walls: red below, cream above, piers at the corners, a key
/// under the cornice.
fn hall() -> Vec<Generator> {
    let front = MID - HALL / 2.0;
    let mut parts = vec![
        firm(slab(
            [HALL, WALLS - FLOOR + 0.1, HALL],
            [0.0, (WALLS + FLOOR) / 2.0 - 0.05, MID],
            Coat::CreamWall,
        )),
        firm(slab(
            [HALL + 0.05, 1.02, HALL + 0.05],
            [0.0, FLOOR + 0.48, MID],
            Coat::RedWall,
        )),
        slab(
            [HALL + 0.09, 0.07, HALL + 0.09],
            [0.0, FLOOR + 1.02, MID],
            Coat::Gold,
        ),
        firm(worn(
            [HALL + 0.62, 0.18, HALL + 0.62],
            0.03,
            [0.0, WALLS + 0.09, MID],
            Coat::Marble,
        )),
        firm(slab(
            [HALL + 0.28, 0.40, HALL + 0.28],
            [0.0, WALLS + 0.34, MID],
            Coat::CreamWall,
        )),
        firm(worn(
            [HALL + 0.42, 0.12, HALL + 0.42],
            0.03,
            [0.0, WALLS + 0.58, MID],
            Coat::Marble,
        )),
    ];
    for x in [-1.0, 1.0] {
        for z in [-1.0, 1.0] {
            let at = [
                x * (HALL / 2.0 - 0.16),
                (WALLS + FLOOR) / 2.0,
                MID + z * (HALL / 2.0 - 0.16),
            ];
            parts.push(firm(slab(
                [0.42, WALLS - FLOOR + 0.02, 0.42],
                at,
                Coat::Marble,
            )));
        }
    }
    parts.push(Band::Meander(Coat::Cream, Coat::Blue).round_box(
        [HALL + 0.03, HALL + 0.03],
        [0.30, 0.10],
        0.0,
        [0.0, WALLS - 0.25, MID],
    ));
    parts.push(Band::Dentils(Coat::Cream).round_box(
        [HALL + 0.11, HALL + 0.11],
        [0.10, 0.18],
        0.006,
        [0.0, WALLS - 0.045, MID],
    ));
    // Small high windows, warm at night: two in front, two behind.
    for x in [-1.62, 1.62] {
        parts.push(window(
            [0.52, 0.80],
            [x, FLOOR + 1.92, front - 0.01],
            0.0,
            [Coat::Cream, Coat::Bronze],
        ));
        parts.push(window(
            [0.52, 0.80],
            [x, FLOOR + 1.92, MID + HALL / 2.0 + 0.01],
            PI,
            [Coat::Cream, Coat::Bronze],
        ));
    }
    parts
}

/// The back wall, seen from the gardens: a niche with a nymph who pours.
fn niche() -> Vec<Generator> {
    let back = MID + HALL / 2.0;
    let mut parts = vec![arch(
        0.52,
        [0.16, 0.16],
        9,
        Coat::Red,
        [0.0, FLOOR + 2.02, back + 0.03],
        PI,
    )];
    parts.push(
        Relief::new(1.0)
            .oval(Coat::Blue, [0.0, 0.0, 0.01], [0.53, 0.53], 0.08, 0.0)
            .bar(Coat::Blue, [0.0, -0.80, 0.0], [1.06, 1.60, 0.08], 0.0)
            .bar(Coat::Cream, [-0.60, -0.80, -0.03], [0.16, 1.60, 0.16], 0.0)
            .bar(Coat::Cream, [0.60, -0.80, -0.03], [0.16, 1.60, 0.16], 0.0)
            .bar(Coat::Gold, [-0.60, 0.0, -0.04], [0.22, 0.08, 0.20], 0.0)
            .bar(Coat::Gold, [0.60, 0.0, -0.04], [0.22, 0.08, 0.20], 0.0)
            .at([0.0, FLOOR + 2.02, back + 0.02], quat_y(PI)),
    );
    parts.push(firm(worn(
        [1.46, 0.50, 0.52],
        0.03,
        [0.0, FLOOR + 0.22, back + 0.20],
        Coat::Marble,
    )));
    let nymph = Goddess {
        gown: Coat::Cream,
        mantle: Coat::Blue,
        holds: Holds::Jar,
        wings: false,
    };
    parts.extend(nymph.at([0.0, FLOOR + 0.46, back + 0.24], 0.98, quat_y(PI)));
    let jar = Amphora {
        foot: [0.24, FLOOR + 1.98, back + 0.26],
        radius: 0.11,
        height: 0.36,
    };
    parts.extend(jar.of(Coat::Gold));
    parts
}

/// The drum with its eight windows, the dome, its ribs and its pine cone.
fn dome() -> Vec<Generator> {
    let foot = WALLS + 0.60;
    let mut parts = vec![
        firm(drum(
            DOME + 0.02,
            SPRING - foot + 0.10,
            40,
            [0.0, (SPRING + foot) / 2.0 - 0.05, MID],
            Coat::CreamWall,
        )),
        hoop(
            [DOME + 0.04, 0.075],
            [8, 40],
            [0.0, SPRING, MID],
            Coat::Marble,
        ),
        hoop(
            [DOME + 0.03, 0.045],
            [7, 40],
            [0.0, foot + 0.04, MID],
            Coat::Red,
        ),
    ];
    let shell: Vec<(f32, f32)> = (0..=8)
        .map(|i| {
            let a = FRAC_PI_2 * i as f32 / 8.0;
            (DOME * a.cos().max(0.0), DOME * 0.86 * a.sin())
        })
        .collect();
    parts.push(firm(thrown(
        &shell,
        40,
        [0.0, SPRING, MID],
        Coat::Verdigris,
    )));
    for (_, turn) in turns(12) {
        let (sin, cos) = turn.sin_cos();
        let rib: Vec<[f32; 4]> = (0..=5)
            .map(|i| {
                let a = (FRAC_PI_2 - 0.10) * i as f32 / 5.0;
                let out = DOME * a.cos() + 0.012;
                [
                    out * sin,
                    SPRING + 0.02 + DOME * 0.86 * a.sin(),
                    MID - out * cos,
                    0.040,
                ]
            })
            .collect();
        parts.push(limb(&rib, [6, 3], Coat::Gold));
    }
    let top = SPRING + DOME * 0.86;
    parts.push(drum(0.30, 0.16, 20, [0.0, top + 0.02, MID], Coat::Gold));
    let cone = [
        (0.0, 0.0),
        (0.10, 0.02),
        (0.20, 0.14),
        (0.22, 0.26),
        (0.15, 0.44),
        (0.05, 0.58),
        (0.0, 0.62),
    ];
    parts.push(thrown(&cone, 14, [0.0, top + 0.08, MID], Coat::Bronze));
    for i in 0..8 {
        let (turn, at) = side(i, 8, DOME + 0.005, (SPRING + foot) / 2.0 + 0.01);
        parts.push(window(
            [0.50, 0.24],
            plus(at, [0.0, 0.0, MID]),
            turn,
            [Coat::Cream, Coat::Bronze],
        ));
    }
    parts
}

/// The two round rooms, half a dome on each.
fn wings() -> Vec<Generator> {
    let r = 1.22;
    let top = 2.50;
    let mut parts = Vec::new();
    for (e, turn) in [(-1.0, LEFT), (1.0, RIGHT)] {
        let at = |y: f32| [e * (HALL / 2.0 - 0.10), y, MID];
        parts.push(firm(drum(
            r,
            top - COURT + 0.1,
            32,
            at((top + COURT) / 2.0 - 0.05),
            Coat::CreamWall,
        )));
        parts.push(firm(drum(
            r + 0.03,
            1.02,
            32,
            at(FLOOR + 0.48),
            Coat::RedWall,
        )));
        parts.push(hoop(
            [r + 0.02, 0.035],
            [6, 32],
            at(FLOOR + 1.02),
            Coat::Gold,
        ));
        parts.push(hoop([r + 0.03, 0.085], [8, 32], at(top), Coat::Marble));
        let shell: Vec<(f32, f32)> = (0..=6)
            .map(|i| {
                let a = FRAC_PI_2 * i as f32 / 6.0;
                (r * a.cos().max(0.0), r * 0.72 * a.sin())
            })
            .collect();
        parts.push(firm(thrown(&shell, 32, at(top), Coat::Verdigris)));
        for i in 0..5 {
            let turn = turn + (i as f32 - 2.0) * 0.62;
            let out = turned(quat_y(turn), [0.0, 0.0, -1.0]);
            let rib: Vec<[f32; 4]> = (0..=4)
                .map(|k| {
                    let a = (FRAC_PI_2 - 0.12) * k as f32 / 4.0;
                    let along = r * a.cos() + 0.01;
                    let [x, y, z] = at(top + 0.02 + r * 0.72 * a.sin());
                    [x + along * out[0], y, z + along * out[2], 0.032]
                })
                .collect();
            parts.push(limb(&rib, [6, 3], Coat::Gold));
        }
        for i in [-1.0, 1.0] {
            let turn = turn + i * 0.52;
            let out = turned(quat_y(turn), [0.0, 0.0, -r - 0.005]);
            parts.push(window(
                [0.36, 0.62],
                plus(at(FLOOR + 1.50), out),
                turn,
                [Coat::Cream, Coat::Bronze],
            ));
        }
    }
    parts
}

/// The porch: four columns, a gable with a shell in it, the bronze door.
fn porch() -> Vec<Generator> {
    let front = MID - HALL / 2.0;
    let row = front - 1.10;
    let order = Order {
        radius: 0.17,
        height: 2.45,
        head: Head::Corinthian,
        dressed: true,
    };
    let mut parts = order.stand(
        FLOOR,
        &[[-1.62, row], [-0.72, row], [0.72, row], [1.62, row]],
        0.0,
    );
    let beam = Entablature {
        plan: [3.68, 1.42],
        at: [0.0, FLOOR + 2.44, front - 0.60],
        height: 0.52,
        frieze: Band::Lotus(Coat::Cream, Coat::Red),
        reach: 0.14,
    };
    parts.extend(beam.build());
    parts.extend(
        Gable {
            size: [4.10, 0.78, 1.62],
            at: [0.0, beam.top() - 0.02, front - 0.62],
            turn: 0.0,
            field: Coat::Blue,
            courses: 4,
            crown: 0.30,
        }
        .build(),
    );
    // A golden shell in the gable.
    let mut shell = Relief::new(1.0);
    for i in 0..7 {
        let lean = (i as f32 - 3.0) * 0.36;
        let long = 0.20 - 0.018 * (i as f32 - 3.0).abs();
        shell = shell.oval(
            [Coat::Gold, Coat::Cream][i % 2],
            [long * lean.sin(), 0.03 + long * lean.cos(), 0.0],
            [0.050, long],
            0.07 + 0.009 * i as f32,
            lean,
        );
    }
    let field = front - 0.62 - 0.81 + 0.15;
    parts.push(shell.at([0.0, beam.top() + 0.13, field], id_quat()));
    parts.extend(door(
        [1.10, 1.98],
        [0.0, FLOOR, front - 0.04],
        0.0,
        [Coat::Verdigris, Coat::Cream],
    ));
    // Its lamp hangs from the beam.
    let lamp = [0.0, FLOOR + 1.98, row + 0.34];
    parts.push(limb(
        &[
            [0.0, FLOOR + 2.50, lamp[2], 0.012],
            [0.0, lamp[1] + 0.10, lamp[2], 0.012],
        ],
        [6, 2],
        Coat::Bronze,
    ));
    parts.push(boss(
        [0.15, 0.055, 0.15],
        [7, 16],
        plus(lamp, [0.0, -0.05, 0.0]),
        Coat::Bronze,
    ));
    parts.push(lit(
        boss(
            [0.050, 0.085, 0.050],
            [7, 10],
            plus(lamp, [0.0, 0.05, 0.0]),
            Coat::Flame,
        ),
        Lamp::Flame { over: 2.0 },
    ));
    parts
}

/// A dolphin leaping, 1 m from beak to tail, its head to +X.
fn dolphin(coat: Coat) -> Vec<Generator> {
    let mut parts = vec![limb(
        &[
            [0.50, 0.12, 0.0, 0.016],
            [0.42, 0.18, 0.0, 0.034],
            [0.34, 0.27, 0.0, 0.082],
            [0.18, 0.40, 0.0, 0.118],
            [-0.04, 0.47, 0.0, 0.112],
            [-0.24, 0.40, 0.0, 0.074],
            [-0.38, 0.24, 0.0, 0.040],
            [-0.46, 0.10, 0.0, 0.020],
        ],
        [12, 4],
        coat,
    )];
    let mut fins = Relief::new(1.0)
        .leaf(
            Coat::Blue,
            [-0.06, 0.60, 0.0],
            [0.055, 0.016, 0.10],
            quat_z(0.6),
        )
        .leaf(
            Coat::Black,
            [0.355, 0.315, 0.0],
            [0.014, 0.080, 0.014],
            id_quat(),
        );
    for e in [-1.0, 1.0] {
        fins = fins
            .leaf(
                Coat::Blue,
                [0.17, 0.26, e * 0.13],
                [0.045, 0.014, 0.10],
                quat_mul(quat_x(-e * 0.9), quat_z(0.5)),
            )
            .leaf(
                Coat::Blue,
                [-0.53, 0.07, e * 0.085],
                [0.045, 0.014, 0.11],
                quat_mul(quat_x(e * 1.1), quat_z(0.9)),
            );
    }
    parts.push(fins.at([0.0; 3], id_quat()));
    parts
}

/// The pool: a kerb with a wave along it, a mosaic step round it, the two
/// dolphins, and lions that keep it filled.
fn pool() -> Vec<Generator> {
    let [wide, deep] = [4.7, 2.1];
    let z = -3.62;
    let rim = 0.66;
    let mut parts = Vec::new();
    for (size, at) in [
        ([wide + 0.03, 0.60, 0.32], [0.0, z - deep / 2.0 + 0.15]),
        ([wide + 0.03, 0.60, 0.32], [0.0, z + deep / 2.0 - 0.15]),
        ([0.30, 0.59, deep - 0.5], [-wide / 2.0 + 0.15, z]),
        ([0.30, 0.59, deep - 0.5], [wide / 2.0 - 0.15, z]),
    ] {
        let [x, z] = at;
        let [w, h, d] = size;
        parts.push(firm(slab(size, [x, rim - 0.06 - h / 2.0, z], Coat::Marble)));
        parts.push(firm(worn(
            [w + 0.10, 0.10, d + 0.10],
            0.03,
            [x, rim - 0.04 - 1.2 * (0.60 - h), z],
            Coat::Marble,
        )));
    }
    parts.push(Band::Lotus(Coat::Cream, Coat::Blue).round_box(
        [wide, deep],
        [0.25, 0.07],
        0.025,
        [0.0, COURT + 0.22, z],
    ));
    let mut water = slab(
        [wide - 0.5, 0.12, deep - 0.5],
        [0.0, rim - 0.16, z],
        Coat::Water,
    );
    water.audio = WaterDrip {
        pitch_hz: 1500.0,
        per_sec: 2,
        echo: 0.35,
    }
    .patch();
    parts.push(water);
    for (e, turn) in [(-1.0, 0.0), (1.0, PI)] {
        let lean = quat_mul(quat_y(turn), quat_z(0.12));
        parts.extend(carried(
            dolphin(Coat::Gold),
            [e * 0.85, rim - 0.12, z],
            lean,
            1.25,
        ));
        // Foam round its tail.
        parts.push(hoop(
            [0.16, 0.035],
            [6, 16],
            [e * 1.45, rim - 0.10, z],
            Coat::Cream,
        ));
    }
    parts
}

fn build_tree() -> Generator {
    let court = firm(worn(
        [7.3, 0.62, 9.7],
        0.05,
        [0.0, COURT - 0.31, 0.05],
        Coat::Paving,
    ));
    let mut parts = vec![
        firm(worn(
            [5.5, FLOOR - COURT + 0.2, 6.75],
            0.04,
            [0.0, (FLOOR + COURT) / 2.0 - 0.10, 1.40],
            Coat::Marble,
        )),
        firm(slab(
            [3.3, 0.04, 1.02],
            [0.0, FLOOR + 0.004, -0.78],
            Coat::Chequer(0.14),
        )),
    ];
    parts.extend(hall());
    parts.extend(niche());
    parts.extend(dome());
    parts.extend(wings());
    parts.extend(porch());
    parts.extend(pool());
    for (e, salt) in [(-1.0, 4), (1.0, 7)] {
        parts.extend(potted_cypress(
            [e * 3.18, COURT - 0.01, -1.50],
            0.30,
            2.9,
            salt,
        ));
    }
    parts.extend(dove([-1.7, 0.67, -2.62], 2.6, Coat::Cream));
    parts.extend(dove([-1.35, 0.67, -2.68], -2.4, Coat::PaleClay));
    // Towels over the kerb, a jar of oil.
    parts.push(worn(
        [0.42, 0.045, 0.52],
        0.02,
        [1.75, 0.685, -2.72],
        Coat::Red,
    ));
    parts.push(worn(
        [0.40, 0.36, 0.035],
        0.015,
        [1.75, 0.50, -2.50],
        Coat::Red,
    ));
    let mut bath = nest(court, bind(parts));
    attach(&mut bath, footing(7.2, 9.6, [0.0, 0.05], 6.5));
    for (i, x) in [-1.2, 0.0, 1.2].into_iter().enumerate() {
        attach(
            &mut bath,
            fx::wisp([x, 0.62, -3.6], 1.1, fx::STEAM, 0xBA74 + i as u64),
        );
    }
    bath
}
