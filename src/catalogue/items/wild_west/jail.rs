//! Jail - a Wild West secondary. A strongbox of red sandstone in dressed
//! blocks under a stepped front with a gilt star, windows whose iron bars
//! stand deep in the wall, and a timber porch where the sheriff's chair
//! rocks. Round the back someone has bent a bar, and the rope still hangs
//! from it.

use std::f32::consts::{FRAC_PI_2, PI};

use crate::catalogue::items::util::{
    attach, bind, bind_walls, carried, drum, firm, footing, id_quat, nest, plus, quat_x, quat_y,
    slab, tipped, turning, wobbling,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::coats::Coat;
use super::desert::{barrel_cactus, crow, stone, tuft};
use super::joinery::{boardwalk, cask, fretwork, lantern, lasso, punched, rod, rods, turned_post};
use super::signs::{Picture, arc, cutout, star};

pub struct Jail;

impl CatalogueEntry for Jail {
    fn slug(&self) -> &'static str {
        "jail"
    }
    fn name(&self) -> &'static str {
        "Jail"
    }
    fn description(&self) -> &'static str {
        "Sandstone jail with a stepped front and gilt star, deep barred windows and a rope on a bent bar."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::WildWest]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::FRONTIER_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 5.0,
            min_spawn_dist: 36.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The walls: their width, their depth and their height over the plinth.
const WIDE: f32 = 6.0;
const DEEP: f32 = 4.8;
const TALL: f32 = 3.2;
const PLINTH: f32 = 0.30;
const THICK: f32 = 0.42;
const WALL: Coat = Coat::Blocks;
const DRESSED: Coat = Coat::PaleRock;

/// A barred window in an opening of `size` whose foot's middle is `at` on a
/// wall's face: a stone sill and lintel, five bars deep in the wall, dark or
/// lamplight behind; `bent` says whether two of its bars have been.
fn barred(at: [f32; 3], [wide, tall]: [f32; 2], lit: bool, bent: bool) -> Vec<Generator> {
    let on = |x: f32, y: f32, z: f32| plus(at, [x, y, z]);
    let mut parts = vec![
        slab([wide + 0.40, 0.16, 0.24], on(0.0, -0.068, 0.06), DRESSED),
        slab(
            [wide + 0.56, 0.30, 0.20],
            on(0.0, tall + 0.138, 0.05),
            DRESSED,
        ),
        slab([0.26, 0.36, 0.24], on(0.0, tall + 0.16, 0.05), DRESSED),
        slab(
            [wide + 0.04, tall + 0.04, 0.05],
            on(0.0, tall / 2.0, THICK - 0.04),
            if lit { Coat::Candlelit } else { Coat::Dark },
        ),
        slab([wide, 0.05, 0.05], on(0.0, tall * 0.5, 0.17), Coat::Iron),
    ];
    let count = 5;
    for i in 0..count {
        let x = wide * ((i as f32 + 0.5) / count as f32 - 0.5);
        if bent && (i == 2 || i == 3) {
            let out = if i == 2 { 0.13 } else { -0.11 };
            let run = [
                [x, 0.0, 0.17],
                [x + out * 0.8, tall * 0.35, 0.10],
                [x + out, tall * 0.55, 0.06],
                [x, tall, 0.17],
            ];
            let run = run.map(|p| {
                let [a, b, c] = on(p[0], p[1], p[2]);
                [a, b, c, 0.022]
            });
            parts.extend(rods(&run, Coat::Iron));
        } else {
            parts.push(rod(
                on(x, -0.02, 0.17),
                on(x, tall + 0.02, 0.17),
                [0.022; 2],
                Coat::Iron,
            ));
        }
    }
    parts
}

fn walls() -> Vec<Generator> {
    let mut parts = Vec::new();
    let sides = [
        (
            0,
            [0.0, PLINTH, -DEEP / 2.0],
            WIDE,
            vec![
                [-1.85, 0.95, 1.05, 2.05],
                [0.0, 1.10, 0.0, 2.20],
                [1.85, 0.95, 1.05, 2.05],
            ],
        ),
        (
            2,
            [0.0, PLINTH, DEEP / 2.0],
            WIDE,
            vec![[-1.3, 0.80, 1.45, 2.15], [1.3, 0.80, 1.45, 2.15]],
        ),
        (
            1,
            [-WIDE / 2.0 + 0.012, PLINTH, 0.0],
            DEEP - 0.03,
            vec![[0.5, 0.80, 1.45, 2.15]],
        ),
        (
            3,
            [WIDE / 2.0 - 0.012, PLINTH, 0.0],
            DEEP - 0.03,
            vec![[-0.5, 0.80, 1.45, 2.15]],
        ),
    ];
    for (quarter, to, wide, holes) in sides {
        // What the side walls share a corner with is a hair taller.
        let less = if quarter % 2 == 1 { 0.012 } else { 0.0 };
        let turn = quat_y(FRAC_PI_2 * quarter as f32);
        let mut wall = punched([wide, TALL - less, THICK], &holes, WALL);
        for (i, [x, w, foot, head]) in holes.into_iter().enumerate() {
            if foot > 0.5 {
                let bent = quarter == 2 && i == 0;
                wall.extend(barred([x, foot, 0.0], [w, head - foot], quarter == 0, bent));
            }
        }
        // Dressed quoins, long and short.
        for e in [-1.0, 1.0] {
            for k in 0..6 {
                let long = if (k + quarter) % 2 == 0 { 0.52 } else { 0.32 };
                wall.push(slab(
                    [long, 0.36 - less, 0.10],
                    [
                        e * (wide / 2.0 - long / 2.0 + 0.03),
                        0.27 + 0.533 * k as f32,
                        0.015,
                    ],
                    DRESSED,
                ));
            }
        }
        wall.push(slab(
            [wide + 0.16, 0.14 - less, 0.20],
            [0.0, TALL + 0.05, 0.02],
            DRESSED,
        ));
        parts.extend(carried(wall, to, turn, 1.0));
    }
    parts
}

/// What stands over the walls: a low parapet on three sides, a stepped one
/// in front with a star in a sunk round.
fn crown() -> Vec<Generator> {
    let foot = PLINTH + TALL + 0.12;
    let mut parts = Vec::new();
    let side = WIDE / 2.0 - 0.012;
    for (quarter, to, wide, thick) in [
        (2, [0.0, foot, DEEP / 2.0], WIDE, 0.110),
        (1, [-side, foot + 0.006, 0.0], DEEP - 0.03, 0.092),
        (3, [side, foot + 0.006, 0.0], DEEP - 0.03, 0.092),
    ] {
        let wall = vec![
            firm(slab([wide, 0.42, 0.34], [0.0, 0.21, 0.17], WALL)),
            slab([wide + 0.10, thick, 0.44], [0.0, 0.47, 0.16], DRESSED),
        ];
        parts.extend(carried(wall, to, quat_y(FRAC_PI_2 * quarter as f32), 1.0));
    }
    let front = -DEEP / 2.0;
    for (wide, from, high) in [(WIDE, 0.0, 0.62), (4.3, 0.62, 0.62), (2.5, 1.24, 0.62)] {
        parts.push(firm(slab(
            [wide, high, 0.42],
            [0.0, foot + from + high / 2.0, front + 0.21],
            WALL,
        )));
        let up = foot + from + high + 0.05;
        if wide < 2.6 {
            let top = [wide + 0.12, 0.12, 0.54];
            parts.push(slab(top, [0.0, up, front + 0.20], DRESSED));
            continue;
        }
        for e in [-1.0, 1.0] {
            parts.push(slab(
                [1.0, 0.12, 0.54],
                [e * (wide / 2.0 - 0.44), up, front + 0.20],
                DRESSED,
            ));
        }
    }
    let round = [0.0, foot + 1.02, front];
    parts.push(cutout(
        &arc([0.0, 0.66], [0.0, 2.0 * PI], 28),
        plus(round, [0.0, 0.0, -0.022]),
        Coat::Oxblood,
    ));
    parts.push(cutout(
        &arc([0.62, 0.74], [0.0, 2.0 * PI], 28),
        plus(round, [0.0, 0.0, -0.05]),
        Coat::Cream,
    ));
    parts.push(cutout(
        &star(0.56),
        plus(round, [0.0, 0.0, -0.045]),
        Coat::Gilt,
    ));
    parts.push(cutout(
        &star(0.30),
        plus(round, [0.0, 0.0, -0.065]),
        Coat::Brass,
    ));
    for i in 0..5 {
        let turn = FRAC_PI_2 + 2.0 * PI * i as f32 / 5.0;
        let tip = plus(round, [0.55 * turn.cos(), 0.55 * turn.sin(), -0.040]);
        parts.push(rod(
            tip,
            plus(tip, [0.0, 0.0, -0.03]),
            [0.045; 2],
            Coat::Gilt,
        ));
    }
    // The roof behind, and two spouts that drain it.
    parts.push(firm(slab(
        [WIDE - 0.5, 0.12, DEEP - 0.5],
        [0.0, foot + 0.02, 0.05],
        Coat::Dust,
    )));
    for e in [-1.0, 1.0] {
        parts.push(rod(
            [e * (WIDE / 2.0 - 0.2), foot + 0.12, 1.2],
            [e * (WIDE / 2.0 + 0.42), foot + 0.04, 1.2],
            [0.075; 2],
            Coat::Silver,
        ));
    }
    parts
}

/// The porch: a boardwalk, four turned posts, a roof of split shakes.
fn porch() -> Vec<Generator> {
    let front = -DEEP / 2.0;
    let z = front - 1.45;
    let top = PLINTH + 2.62;
    let mut parts = boardwalk(
        [5.4, 0.26, 1.72],
        [0.0, PLINTH + 0.004, front - 0.82],
        Coat::Boards(0.18),
    );
    let post = turned_post(top - PLINTH, 0.15, [Coat::Turquoise, Coat::Cream]);
    for x in [-2.45, -0.95, 0.95, 2.45] {
        parts.extend(carried(post.clone(), [x, PLINTH, z], id_quat(), 1.0));
        parts.push(firm(slab(
            [0.13, 1.9, 0.13],
            [x, PLINTH + 0.95, z],
            Coat::Turquoise,
        )));
        for e in [-1.0, 1.0] {
            if (x + e * 0.3).abs() < 2.6 {
                parts.push(fretwork(
                    [x + e * 0.075, top, z],
                    [0.42, 0.46],
                    e,
                    Coat::Cream,
                ));
            }
        }
    }
    parts.push(slab(
        [5.24, 0.16, 0.14],
        [0.0, top + 0.08, z],
        Coat::Turquoise,
    ));
    for x in [-2.45, -0.95, 0.95, 2.45] {
        parts.push(tipped(
            slab(
                [0.09, 0.12, 1.85],
                [x, top + 0.34, front - 0.86],
                Coat::Cream,
            ),
            quat_x(-0.22),
        ));
    }
    parts.push(firm(tipped(
        slab(
            [5.7, 0.08, 1.98],
            [0.0, top + 0.43, front - 0.90],
            Coat::Shakes,
        ),
        quat_x(-0.22),
    )));
    parts.push(slab(
        [5.72, 0.15, 0.05],
        [0.0, top + 0.215, front - 1.88],
        Coat::Cream,
    ));
    // A step before the door.
    parts.push(firm(slab(
        [1.5, 0.15, 0.40],
        [0.0, 0.075, front - 1.86],
        Coat::Raw,
    )));
    parts
}

/// The door of iron-bound planks, its hatch barred.
fn iron_door() -> Vec<Generator> {
    let at = [0.0, PLINTH, -DEEP / 2.0 + 0.20];
    let on = |x: f32, y: f32, z: f32| plus(at, [x, y, z]);
    let mut parts = vec![
        firm(slab(
            [1.12, 2.22, 0.10],
            on(0.0, 1.11, 0.05),
            Coat::Upright(0.18),
        )),
        slab([0.40, 0.34, 0.03], on(0.0, 1.70, -0.005), Coat::Dark),
        rod(
            on(-0.40, 1.0, 0.0),
            on(-0.40, 1.0, -0.09),
            [0.035; 2],
            Coat::Iron,
        ),
        slab([0.14, 0.22, 0.03], on(-0.40, 0.98, -0.01), Coat::Iron),
        slab(
            [1.60, 0.32, 0.24],
            [0.0, PLINTH + 2.35, -DEEP / 2.0 + 0.04],
            DRESSED,
        ),
    ];
    for y in [0.30, 1.25, 1.98] {
        parts.push(slab([1.08, 0.09, 0.03], on(0.0, y, -0.012), Coat::Iron));
        for x in [-0.44, -0.15, 0.15, 0.44] {
            parts.push(rod(
                on(x, y, -0.02),
                on(x, y, -0.05),
                [0.022, 0.014],
                Coat::Iron,
            ));
        }
    }
    for x in [-0.12, -0.04, 0.04, 0.12] {
        parts.push(rod(
            on(x, 1.52, -0.025),
            on(x, 1.88, -0.025),
            [0.012; 2],
            Coat::Iron,
        ));
    }
    parts
}

/// The sheriff's chair on its rockers, drawn round the point it rocks on.
fn chair(at: [f32; 3]) -> Generator {
    let on = |x: f32, y: f32, z: f32| plus(at, [x, y, z]);
    let coat = Coat::Mustard;
    let mut parts = vec![
        slab([0.50, 0.045, 0.46], on(0.0, 0.42, 0.0), Coat::Walnut),
        slab([0.44, 0.10, 0.035], on(0.0, 1.06, 0.33), coat),
    ];
    for i in 0..5 {
        let x = -0.18 + 0.09 * i as f32;
        parts.push(rod(on(x, 0.44, 0.21), on(x, 1.04, 0.33), [0.014; 2], coat));
    }
    for e in [-1.0, 1.0] {
        let x = e * 0.23;
        parts.push(rod(
            on(x, 0.08, -0.18),
            on(x, 0.66, -0.19),
            [0.020; 2],
            coat,
        ));
        parts.push(rod(on(x, 0.08, 0.17), on(x, 1.14, 0.35), [0.022; 2], coat));
        parts.push(slab([0.06, 0.03, 0.46], on(x, 0.67, -0.02), coat));
        let run = [
            [x, 0.10, -0.42, 0.020],
            [x, 0.03, -0.18, 0.022],
            [x, 0.018, 0.02, 0.022],
            [x, 0.05, 0.26, 0.022],
            [x, 0.13, 0.46, 0.018],
        ];
        parts.extend(rods(
            &run.map(|[a, b, c, r]| {
                let [a, b, c] = on(a, b, c);
                [a, b, c, r]
            }),
            coat,
        ));
    }
    let hub = slab([0.45, 0.03, 0.05], on(0.0, 0.20, -0.18), Coat::Walnut);
    turning(hub, [1.0, 0.0, 0.0], wobbling(4.0, 2.9), bind(parts))
}

/// A board of faces with a price: papers with a portrait and lines.
fn wanted(at: [f32; 3]) -> Vec<Generator> {
    let on = |x: f32, y: f32, z: f32| plus(at, [x, y, z]);
    let mut parts = vec![
        slab([0.98, 0.76, 0.05], on(0.0, 0.0, 0.0), Coat::Raw),
        slab([1.08, 0.06, 0.08], on(0.0, 0.40, -0.01), Coat::Oxblood),
    ];
    for (x, y, tilt) in [(-0.25, 0.02, 0.05), (0.24, -0.04, -0.07)] {
        let sheet = vec![
            slab([0.38, 0.54, 0.008], [0.0, 0.0, 0.0], Coat::Cream),
            cutout(
                &arc([0.0, 0.085], [0.0, 2.0 * PI], 10),
                [0.0, 0.05, -0.008],
                Coat::Leather,
            ),
            slab([0.20, 0.09, 0.006], [0.0, -0.075, -0.004], Coat::Leather),
            slab([0.26, 0.022, 0.006], [0.0, 0.215, -0.004], Coat::Dark),
            slab([0.22, 0.018, 0.006], [0.0, -0.165, -0.004], Coat::Dark),
            slab([0.16, 0.018, 0.006], [0.0, -0.205, -0.004], Coat::Dark),
        ];
        let mut sheet = sheet;
        sheet.extend(Picture::Hat.of([0.24, 0.11], [0.0, 0.085, -0.012], Coat::Dark));
        parts.extend(carried(
            sheet,
            on(x, y, -0.035),
            crate::catalogue::items::util::quat_z(tilt),
            1.0,
        ));
    }
    parts
}

fn build_tree() -> Generator {
    let front = -DEEP / 2.0;
    let mut root = firm(slab(
        [WIDE + 0.30, PLINTH, DEEP + 0.30],
        [0.0, PLINTH / 2.0, 0.0],
        Coat::FieldStone,
    ));
    let mut parts = walls();
    parts.extend(crown());
    parts.extend(porch());
    parts.extend(iron_door());
    parts.extend(wanted([-0.98, PLINTH + 1.62, front - 0.03]));
    parts.extend(carried(
        lasso([0.0; 3], 0.20),
        [1.02, PLINTH + 2.0, front - 0.02],
        id_quat(),
        1.0,
    ));
    // A bench, a bucket cask, the keys.
    parts.push(slab(
        [1.25, 0.06, 0.36],
        [-1.85, PLINTH + 0.44, front - 0.28],
        Coat::Walnut,
    ));
    for e in [-1.0, 1.0] {
        parts.push(slab(
            [0.06, 0.42, 0.32],
            [-1.85 + e * 0.52, PLINTH + 0.21, front - 0.28],
            Coat::Walnut,
        ));
    }
    parts.extend(carried(
        cask(0.24, 0.66, Coat::Raw, Coat::Water),
        [2.62, PLINTH, front - 0.36],
        id_quat(),
        1.0,
    ));
    // Behind: the rope from the bent bar, and what stood below it.
    let bar = [1.38, PLINTH + 1.80, DEEP / 2.0 + 0.02];
    parts.extend(rods(
        &[
            [bar[0], bar[1], bar[2] - 0.16, 0.016],
            [bar[0], bar[1] - 0.10, bar[2] + 0.06, 0.016],
            [bar[0] + 0.03, bar[1] - 1.2, bar[2] + 0.07, 0.016],
            [bar[0] + 0.02, 0.02, bar[2] + 0.22, 0.016],
            [bar[0] + 0.55, 0.018, bar[2] + 0.55, 0.016],
            [bar[0] + 0.20, 0.018, bar[2] + 0.85, 0.016],
        ],
        Coat::Rope,
    ));
    parts.push(drum(
        0.045,
        0.07,
        10,
        [bar[0], bar[1] - 0.02, bar[2] + 0.02],
        Coat::Rope,
    ));
    parts.push(stone(
        [0.50, 0.38, 0.44],
        [0.70, 0.13, DEEP / 2.0 + 0.45],
        0.3,
        Coat::RockFlat,
    ));
    for (x, z, salt) in [
        (-2.9, -2.9, 1),
        (3.3, 0.9, 4),
        (-3.3, 1.6, 7),
        (0.2, 2.8, 9),
    ] {
        parts.extend(carried(tuft(0.30, salt), [x, 0.0, z], id_quat(), 1.0));
    }
    parts.extend(carried(
        barrel_cactus(0.26),
        [3.55, 0.0, -1.6],
        id_quat(),
        1.0,
    ));
    parts.extend(crow([-1.75, PLINTH + TALL + 0.12 + 1.35, front + 0.2], 0.5));

    let mut whole = bind_walls(parts);
    whole.push(chair([1.86, PLINTH, front - 0.86]));
    whole.extend(lantern([0.0, PLINTH + 3.04, front - 0.80], 0.48, Some(2.1)));
    attach(&mut root, footing(WIDE + 0.2, DEEP + 0.2, [0.0, 0.0], 5.0));
    attach(&mut root, footing(5.2, 1.6, [0.0, front - 0.80], 5.0));
    nest(root, whole)
}
