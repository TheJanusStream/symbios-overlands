//! Turf house - the landmark of a poor Nordic steading, and its greenest. Three
//! wooden gables, red, white and tarred, look out of one mound of sods and
//! grass; flowers grow on the roofs and a goat grazes among them, smoke comes
//! from a barrel in the turf, washing dries beside the door.

use std::f32::consts::{FRAC_PI_2, PI};

use crate::catalogue::items::util::{
    attach, battered, blade, carried, cushion, drum, firm, footing, hoop, id_quat, jitter, limb,
    nest, planted, quat_mul, quat_x, quat_y, quat_z, slab, thrown, tipped, turning, windblown,
    worn,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::arms::torch;
use super::beasts::{bird, goat};
use super::carving::{Carving, joined};
use super::coats::Coat;
use super::fx;
use super::green::grass;
use super::hall::{Dress, door, window};
use super::roofs::{Gable, pole};

pub struct TurfHouse;

impl CatalogueEntry for TurfHouse {
    fn slug(&self) -> &'static str {
        "turf_house"
    }
    fn name(&self) -> &'static str {
        "Turf House"
    }
    fn description(&self) -> &'static str {
        "Three painted wooden gables looking out of one green mound, a goat and flowers on its turf roofs."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Landmark
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Nordic]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::NORDIC_POOR
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 9.0,
            min_spawn_dist: 38.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// One of the three houses that share the mound: its ridge runs back from a
/// boarded gable.
struct House {
    x: f32,
    /// Half its width, the height of its eaves and of its ridge.
    half: f32,
    eaves: f32,
    ridge: f32,
    /// How far forward its gable stands.
    front: f32,
    boards: Coat,
    trim: Coat,
    trade: Trade,
}

/// What its gable shows.
enum Trade {
    Door,
    Window,
    Store,
}

const HOUSES: [House; 3] = [
    House {
        x: 0.15,
        half: 1.75,
        eaves: 2.05,
        ridge: 4.75,
        front: -3.05,
        boards: Coat::Tar(0.20),
        trim: Coat::Yellow,
        trade: Trade::Door,
    },
    House {
        x: 3.95,
        half: 1.50,
        eaves: 1.75,
        ridge: 3.95,
        front: -2.70,
        boards: Coat::Red,
        trim: Coat::Chalk,
        trade: Trade::Window,
    },
    House {
        x: -3.70,
        half: 1.50,
        eaves: 1.70,
        ridge: 3.80,
        front: -2.62,
        boards: Coat::Chalk,
        trim: Coat::Blue,
        trade: Trade::Store,
    },
];
/// Where every roof ends, sunk in the mound behind.
const BACK: f32 = 2.6;

impl House {
    /// Its roof, drawn along X with the gable at +X.
    fn roof(&self) -> Gable {
        let steep = (self.ridge - self.eaves) / self.half;
        let run = self.half + 0.30;
        Gable {
            ridge: [-(self.front + BACK) / 2.0, self.ridge, 0.0],
            long: BACK - self.front,
            run,
            fall: run * steep,
            keel: 0.0,
            courses: 2,
            thick: 0.24,
            kick: 0.10,
            coat: Coat::Turf,
        }
    }

    /// The roof's height over the ground where the world has `x` and `z`.
    fn top(&self, x: f32, z: f32) -> f32 {
        self.roof().top(-z, x - self.x)
    }

    fn parts(&self) -> Vec<Generator> {
        let roof = self.roof();
        let turn = quat_y(FRAC_PI_2);
        let mut along = roof.slopes();
        // The sod that lies over the ridge.
        along.push(firm(limb(
            &[
                [-BACK, self.ridge + 0.12, 0.0, 0.17],
                [-self.front * 0.4, self.ridge + 0.17, 0.0, 0.19],
                [-self.front - 0.02, self.ridge + 0.14, 0.0, 0.17],
            ],
            [9, 4],
            Coat::Turf,
        )));
        along.push(roof.wall(1.0, 0.30, 0.16, self.boards));
        along.extend(roof.barge(1.0, 0.26, 0.42, self.trim, &[], None));
        let mut parts = carried(along, [self.x, 0.0, 0.0], turn, 1.0);
        // The boarded front below the gable's triangle, posts at its edges.
        let face = self.front + 0.22;
        let wide = 2.0 * self.half;
        parts.push(firm(slab(
            [wide, self.eaves + 0.55, 0.16],
            [self.x, (self.eaves - 0.35) / 2.0, face + 0.10],
            self.boards,
        )));
        for e in [-1.0, 1.0] {
            parts.push(firm(slab(
                [0.17, self.eaves + 0.36, 0.24],
                [
                    self.x + e * (self.half - 0.05),
                    (self.eaves - 0.2) / 2.0,
                    face + 0.05,
                ],
                self.trim,
            )));
        }
        let on = |x: f32, y: f32| [self.x + x, y, face];
        match self.trade {
            Trade::Door => {
                parts.extend(carried(
                    door([1.05, 1.95], Coat::Red, Dress::Plain),
                    on(0.0, 0.18),
                    id_quat(),
                    1.0,
                ));
                parts.extend(window(on(0.0, 3.05), 0.0, [0.55, 0.55], Coat::Chalk, None));
                parts.extend(torch(on(0.98, 1.85), id_quat(), 1.9));
            }
            Trade::Window => {
                parts.extend(window(
                    on(0.0, 1.30),
                    0.0,
                    [0.72, 0.72],
                    Coat::Chalk,
                    Some(Coat::Blue),
                ));
                parts.extend(window(on(0.0, 2.62), 0.0, [0.42, 0.42], Coat::Chalk, None));
            }
            Trade::Store => {
                parts.extend(carried(
                    door([0.95, 1.62], Coat::Blue, Dress::Plain),
                    on(0.15, 0.12),
                    id_quat(),
                    1.0,
                ));
                parts.extend(window(on(0.0, 2.48), 0.0, [0.42, 0.42], Coat::Blue, None));
            }
        }
        parts
    }
}

/// Sods heaped between, beside and behind the houses, on a foot of field
/// stones.
fn mound() -> Vec<Generator> {
    let sod = |half: [f32; 3], at: [f32; 3], coat: Coat| {
        firm(cushion(half, [0.45, 0.42], [10, 26], at, coat))
    };
    let mut parts = Vec::new();
    for (x, wide, high, z) in [
        (2.20, 0.72, 2.25, -0.15),
        (-1.90, 0.70, 2.20, -0.12),
        (5.72, 0.80, 2.05, 0.05),
        (-5.45, 0.80, 2.00, 0.05),
    ] {
        parts.push(sod([wide, high, 2.65], [x, 0.10, z], Coat::Sods));
        parts.push(firm(battered(
            [wide * 1.5, 0.85, 0.7],
            [x, -0.1, z - 2.30],
            [0.12, 0.2],
            0.1,
            Coat::FieldStone,
        )));
        parts.push(sod(
            [wide * 1.02, 0.30, 2.45],
            [x, high + 0.02, z + 0.12],
            Coat::Turf,
        ));
    }
    parts.push(sod([6.05, 2.10, 1.75], [0.0, 0.0, 2.10], Coat::Turf));
    // Behind each house the mound swells up to its ridge and closes it.
    for house in &HOUSES {
        parts.push(firm(cushion(
            [house.half + 0.62, house.ridge + 0.02, 1.35],
            [0.95, 0.75],
            [14, 26],
            [house.x, 0.0, BACK - 0.35],
            Coat::Turf,
        )));
    }
    parts
}

/// The barrel that lets the smoke out, on the ridge at `x`, `z`.
fn chimney(at: [f32; 3]) -> Vec<Generator> {
    let cask = [
        (0.0, 0.0),
        (0.30, 0.0),
        (0.35, 0.30),
        (0.30, 0.66),
        (0.24, 0.66),
        (0.24, 0.45),
        (0.0, 0.45),
    ];
    vec![
        thrown(&cask, 16, at, Coat::Staves(0.09)),
        hoop(
            [0.335, 0.022],
            [5, 18],
            [at[0], at[1] + 0.17, at[2]],
            Coat::Iron,
        ),
        hoop(
            [0.325, 0.022],
            [5, 18],
            [at[0], at[1] + 0.52, at[2]],
            Coat::Iron,
        ),
    ]
}

/// The yard: flat stones to the door, a bench, washing on a line, a bucket,
/// and a sheep.
fn yard() -> Vec<Generator> {
    let mut parts = Vec::new();
    for (i, (x, z, r)) in [
        (0.15, -3.42, 0.46),
        (0.42, -4.05, 0.38),
        (-0.10, -4.62, 0.42),
    ]
    .into_iter()
    .enumerate()
    {
        parts.push(tipped(
            cushion(
                [r, 0.10, r * 0.72],
                [0.6, 0.7],
                [6, 14],
                [x, 0.07, z],
                Coat::Granite,
            ),
            quat_y(0.7 * i as f32),
        ));
    }
    // The line: two poles beside the store, wool in madder and woad on it.
    let (a, b) = ([-5.75, 2.02, -4.15], [-2.15, 2.02, -4.35]);
    for [x, y, z] in [a, b] {
        parts.push(firm(pole(
            [x, -0.1, z],
            [x, y + 0.14, z],
            0.06,
            Coat::Birch,
        )));
    }
    let mut rope = Carving::new();
    rope.bar(Coat::Rope, a, b, [0.025, 0.025]);
    parts.push(rope.at([0.0; 3], id_quat()));
    for (i, (t, wide, long, coat)) in [
        (0.20, 0.42, 1.05, Coat::Madder),
        (0.49, 0.34, 0.82, Coat::Linen),
        (0.76, 0.40, 1.00, Coat::Woad),
    ]
    .into_iter()
    .enumerate()
    {
        let at = [0, 1, 2].map(|k| a[k] + (b[k] - a[k]) * t);
        let run = [
            [0.0, 0.015, 0.018],
            [0.02, -long * 0.35, 0.020],
            [-0.02, -long * 0.7, 0.020],
            [0.05, -long, 0.018],
        ];
        let cloth = planted(
            blade(-FRAC_PI_2, &run, wide / 0.020, [8, 3], coat.into()),
            at,
            id_quat(),
        );
        parts.push(turning(
            tipped(drum(0.022, 0.10, 6, at, Coat::Rope), id_quat()),
            [1.0, 0.0, 0.0],
            windblown(7.0 + i as f32),
            vec![cloth],
        ));
    }
    // A bench by the red gable, a milk pail and a cheese on it.
    let at = [4.0, 0.0, -3.30];
    parts.push(firm(worn(
        [1.7, 0.10, 0.42],
        0.03,
        [at[0], 0.48, at[2]],
        Coat::Pine(0.14),
    )));
    for e in [-0.65, 0.65] {
        parts.push(firm(slab(
            [0.12, 0.55, 0.36],
            [at[0] + e, 0.18, at[2]],
            Coat::Tarred,
        )));
    }
    let pail = [
        (0.0, 0.0),
        (0.13, 0.0),
        (0.17, 0.30),
        (0.145, 0.30),
        (0.13, 0.24),
        (0.0, 0.24),
    ];
    parts.push(thrown(
        &pail,
        14,
        [at[0] - 0.45, 0.53, at[2]],
        Coat::Staves(0.05),
    ));
    parts.push(hoop(
        [0.158, 0.012],
        [5, 14],
        [at[0] - 0.45, 0.70, at[2]],
        Coat::Iron,
    ));
    parts.push(drum(
        0.17,
        0.13,
        16,
        [at[0] + 0.25, 0.595, at[2]],
        Coat::Yellow,
    ));
    parts.extend(goat([1.95, 0.0, -4.35], 0.5, true));
    parts.extend(goat([2.75, 0.0, -3.75], 2.5, true));
    parts
}

/// Behind, a low way in for sheep and firewood under a sod gable of its own.
fn postern() -> Vec<Generator> {
    const AT: f32 = 0.15;
    const FACE: f32 = 3.95;
    let about = quat_y(PI);
    let roof = Gable {
        ridge: [3.35, 3.28, 0.0],
        long: 1.75,
        run: 1.35,
        fall: 1.55,
        keel: 0.0,
        courses: 2,
        thick: 0.20,
        kick: 0.10,
        coat: Coat::Turf,
    };
    let mut over = roof.slopes();
    over.push(roof.wall(1.0, 0.26, 0.12, Coat::Staves(0.17)));
    over.extend(roof.barge(1.0, 0.24, 0.24, Coat::Red, &[], None));
    let mut parts = carried(over, [AT, 0.0, 0.0], quat_y(-FRAC_PI_2), 1.0);
    for e in [-1.0, 1.0] {
        parts.push(firm(battered(
            [0.55, 1.75, 1.0],
            [AT + e * 0.92, -0.1, FACE - 0.50],
            [0.10, 0.10],
            0.08,
            Coat::FieldStone,
        )));
    }
    parts.extend(carried(
        door([0.95, 1.60], Coat::Red, Dress::Plain),
        [AT, 0.0, FACE - 0.10],
        about,
        1.0,
    ));
    parts.extend(window(
        [AT, 2.48, FACE + 0.08],
        PI,
        [0.34, 0.34],
        Coat::Chalk,
        None,
    ));
    // Hay stacked round a pole, a rope over its shoulders, and who eats it.
    let hay = [3.35, 0.0, 4.05];
    let stack = [
        (0.0, 0.0),
        (0.72, 0.0),
        (0.92, 0.30),
        (0.98, 0.72),
        (0.82, 1.16),
        (0.52, 1.62),
        (0.20, 2.02),
        (0.0, 2.08),
    ];
    parts.push(firm(thrown(&stack, 18, hay, Coat::Hay)));
    parts.push(pole(
        [hay[0], 1.9, hay[2]],
        [hay[0] + 0.03, 2.62, hay[2]],
        0.045,
        Coat::Birch,
    ));
    parts.push(hoop(
        [0.87, 0.03],
        [5, 20],
        [hay[0], 1.12, hay[2]],
        Coat::Rope,
    ));
    parts.extend(goat([-1.75, 0.0, 4.45], -0.6, true));
    parts.extend(goat([2.05, 0.0, 4.60], 2.8, true));
    parts
}

fn build_tree() -> Generator {
    let sole = firm(cushion(
        [6.45, 0.40, 3.65],
        [0.3, 0.35],
        [8, 32],
        [0.0, -0.22, 0.35],
        Coat::Turf,
    ));
    let mut parts = mound();
    let mut tufts = Vec::new();
    for (k, house) in HOUSES.iter().enumerate() {
        parts.extend(house.parts());
        for i in 0..18 {
            // Down both slopes, closer together near the front.
            let e = if i % 2 == 0 { 1.0 } else { -1.0 };
            let across = e * house.half * (0.16 + 0.76 * ((i * 7 % 18) as f32 / 18.0));
            let z = house.front + 0.25 + 3.4 * (i as f32 / 18.0) + 0.12 * jitter(i, k);
            let x = house.x + across;
            tufts.push([x, house.top(x, z) - 0.15, z]);
        }
    }
    for i in 0..20 {
        let x = -4.9 + 9.8 * (i as f32 + 0.5) / 20.0;
        let z = 3.05 + 0.45 * jitter(i, 30);
        // The mound's own curve.
        let off = ((z - 2.10) / 1.75).powf(2.0 / 0.45);
        tufts.push([x, 2.10 * (1.0 - off).powf(0.45 / 2.0) - 0.14, z]);
    }
    for (x, z) in [
        (-6.2, -1.9),
        (-5.5, -2.8),
        (6.2, -1.7),
        (5.8, -2.7),
        (2.2, -2.9),
        (-1.9, -2.95),
        (5.6, -3.0),
        (-0.9, -3.4),
        (1.2, -3.35),
        (-4.9, -3.1),
    ] {
        tufts.push([x, 0.06, z]);
    }
    let (near, far) = tufts.split_at(40);
    parts.extend(grass(near, 0.40, 14));
    parts.extend(grass(far, 0.40, 23));
    let middle = &HOUSES[0];
    parts.extend(chimney([middle.x, middle.ridge + 0.10, 0.75]));
    // The goat has found the best grass, astride the red house's roof.
    let red = &HOUSES[1];
    let (x, z) = (red.x + 0.02, -1.2);
    parts.extend(goat([x, red.ridge + 0.27, z], FRAC_PI_2 - 0.35, false));
    let white = &HOUSES[2];
    parts.extend(bird(
        [white.x, white.ridge + 0.30, -1.9],
        PI * 0.8,
        0.9,
        false,
    ));
    parts.extend(yard());
    parts.extend(postern());

    // A wheel leaned against the mound's end, and a scythe.
    let mut wheel = vec![tipped(
        hoop([0.52, 0.055], [7, 22], [0.0; 3], Coat::Tarred),
        quat_x(FRAC_PI_2),
    )];
    let mut spokes = Carving::new();
    for i in 0..4 {
        let (s, c) = (PI * i as f32 / 4.0).sin_cos();
        let z = 0.004 * i as f32;
        spokes.bar(
            Coat::Honey,
            [0.5 * c, 0.5 * s, z],
            [-0.5 * c, -0.5 * s, z],
            [0.06, 0.05],
        );
    }
    spokes.knob(Coat::Tarred, [0.0, 0.0, -0.02], [0.10, 0.10], 0.16, 0.2);
    wheel.push(spokes.at([0.0; 3], id_quat()));
    parts.extend(carried(
        wheel,
        [2.20, 0.50, -3.02],
        quat_mul(quat_x(0.20), quat_z(0.3)),
        1.0,
    ));
    let mut house = nest(sole, joined(parts));
    attach(&mut house, footing(11.6, 6.2, [0.0, 0.35], 9.0));
    let top = middle.ridge + 0.85;
    attach(
        &mut house,
        fx::hearth_smoke([middle.x, top, 0.75], 0x70F0_DA11),
    );
    house
}
