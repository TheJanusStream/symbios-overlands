//! Rune stones - a Nordic secondary. A picture stone as Gotland raised them,
//! whitewashed and painted: a rider on his eight-legged horse is met with a
//! horn above, a ship under a chequered sail sails below. A rune serpent
//! winds round the stone beside it, and small stones and flowers ring them.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use crate::catalogue::items::util::{
    attach, battered, boss, cushion, firm, footing, hoop, jitter, limb, nest, quat_mul, quat_x,
    quat_y, quat_z, slab, thrown, tipped,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::{Fp3, Generator};
use crate::seeded_defaults::ThemeArchetype;

use super::beasts::bird;
use super::carving::{Carving, curl, ribbon, ring};
use super::coats::Coat;
use super::green::{grass, scattered};

pub struct RuneStones;

impl CatalogueEntry for RuneStones {
    fn slug(&self) -> &'static str {
        "rune_stones"
    }
    fn name(&self) -> &'static str {
        "Rune Stones"
    }
    fn description(&self) -> &'static str {
        "A painted picture stone with a rider and a ship, a rune serpent on the next, in a ring of small stones."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Nordic]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::NORDIC_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 5.0,
            min_spawn_dist: 28.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The picture stone's front, the middle of its head and that head's half
/// width and height.
const FRONT: f32 = -0.24;
const HEAD: [f32; 2] = [0.0, 3.05];
const CAP: [f32; 2] = [1.30, 0.98];

/// A flat painted figure's limb on the stone's front, `over` it.
fn stroke(stations: &[[f32; 3]], over: f32, coat: Coat) -> Generator {
    const FLAT: f32 = 0.28;
    let lifted: Vec<[f32; 4]> = stations.iter().map(|[x, y, t]| [*x, *y, 0.0, *t]).collect();
    let mut part = limb(&lifted, [6, 3], coat);
    part.transform.scale = Fp3([1.0, 1.0, FLAT]);
    part.transform.translation = Fp3([0.0, 0.0, FRONT - 0.035 - over]);
    part
}

/// The stone: a stem, and a cap on it as broad as a mushroom's.
fn stone() -> Vec<Generator> {
    let plate = |half: [f32; 2], deep: f32, z: f32, coat: Coat| {
        tipped(
            cushion(
                [half[0], deep, half[1]],
                [0.2, 0.95],
                [8, 30],
                [HEAD[0], HEAD[1], z],
                coat,
            ),
            quat_x(FRAC_PI_2),
        )
    };
    vec![
        firm(plate(CAP, 0.245, 0.02, Coat::Granite)),
        plate(
            [CAP[0] - 0.17, CAP[1] - 0.16],
            0.05,
            FRONT + 0.012,
            Coat::Chalk,
        ),
        battered(
            [1.52, 1.36, 0.10],
            [0.0, 0.70, FRONT + 0.012],
            [0.12, 0.0],
            0.02,
            Coat::Chalk,
        ),
    ]
}

/// The border: a red band round the cap between two of black, and runes
/// round the foot.
fn border() -> Vec<Generator> {
    let path = |grow: f32| {
        ring(
            HEAD,
            [CAP[0] - 0.13 + grow, CAP[1] - 0.12 + grow],
            -1.12,
            TAU - 0.92,
            16,
        )
        .into_iter()
        .map(|[x, y]| [x, y, 0.0])
        .collect::<Vec<_>>()
    };
    let mut parts = vec![ribbon(&path(0.0), FRONT, [0.058, 0.045], Coat::Red)];
    // Beads along it, and what divides the two scenes.
    let mut c = Carving::new();
    for i in 0..26 {
        let [x, y] = ring(HEAD, [CAP[0] - 0.13, CAP[1] - 0.12], -1.05, TAU - 1.05, 26)[i];
        c.plate(Coat::Yellow, [x, y, FRONT - 0.045], [0.026, 0.026], 0.02);
    }
    for (y, half) in [(2.07, 0.62), (0.72, 0.76)] {
        c.bar(
            Coat::Black,
            [half, y, FRONT - 0.045],
            [-half, y, FRONT - 0.045],
            [0.035, 0.02],
        );
    }
    for i in 0..11 {
        let x = 0.60 - 0.12 * i as f32;
        c.stroke(
            Coat::Red,
            [x, 2.09, FRONT - 0.045],
            [x, 2.20, FRONT - 0.045],
            [0.10, 0.018],
            0.96,
        );
    }
    c.runes(
        Coat::Red,
        "ulfr:raisti:stain",
        &[[0.78, 0.50], [-0.78, 0.50]],
        FRONT - 0.012,
        [0.26, 0.026],
    );
    parts.push(c.at([0.0; 3], quat_y(0.0)));
    parts
}

/// The rider on Sleipnir, and who greets him with a horn.
fn rider() -> Vec<Generator> {
    let mut parts = vec![
        // The horse: trunk and neck, head, tail.
        stroke(
            &[
                [-0.36, 2.88, 0.10],
                [-0.18, 2.90, 0.135],
                [0.08, 2.88, 0.115],
                [0.27, 2.94, 0.135],
                [0.42, 3.12, 0.095],
                [0.50, 3.28, 0.070],
                [0.60, 3.26, 0.058],
                [0.70, 3.17, 0.036],
            ],
            0.0,
            Coat::Red,
        ),
        stroke(
            &[
                [-0.42, 2.92, 0.045],
                [-0.58, 2.98, 0.040],
                [-0.68, 2.86, 0.035],
                [-0.64, 2.70, 0.02],
            ],
            0.0,
            Coat::Black,
        ),
        // The man: his body, his arm with the spear, his cloak.
        stroke(
            &[
                [-0.02, 2.96, 0.075],
                [-0.02, 3.18, 0.085],
                [0.0, 3.32, 0.05],
            ],
            0.03,
            Coat::Black,
        ),
        stroke(
            &[
                [-0.04, 3.28, 0.05],
                [-0.18, 3.16, 0.075],
                [-0.30, 3.02, 0.03],
            ],
            0.02,
            Coat::Blue,
        ),
        stroke(
            &[[0.0, 3.40, 0.062], [0.0, 3.46, 0.058]],
            0.03,
            Coat::Yellow,
        ),
        stroke(
            &[[0.0, 3.24, 0.030], [0.20, 3.20, 0.026]],
            0.05,
            Coat::Yellow,
        ),
        // The welcome: a woman in a trailing gown, her arm and the horn.
        stroke(
            &[
                [0.86, 3.24, 0.03],
                [0.87, 3.10, 0.065],
                [0.90, 2.90, 0.085],
                [0.95, 2.74, 0.115],
            ],
            0.0,
            Coat::Blue,
        ),
        stroke(&[[0.86, 3.33, 0.052], [0.89, 3.31, 0.045]], 0.0, Coat::Red),
    ];
    // Eight legs, trotting.
    for i in 0..8 {
        let x = [-0.38, -0.31, -0.24, -0.17, 0.12, 0.19, 0.26, 0.33][i];
        let bend = [-0.10, 0.06, -0.04, 0.10, -0.06, 0.10, 0.04, 0.16][i];
        parts.push(stroke(
            &[
                [x, 2.84, 0.040],
                [x + bend, 2.70, 0.026],
                [x + bend * 0.6, 2.56, 0.024],
            ],
            0.0,
            Coat::Red,
        ));
    }
    let mut c = Carving::new();
    let z = FRONT - 0.075;
    c.bar(
        Coat::Black,
        [-0.34, 3.10, z],
        [0.50, 3.46, z],
        [0.022, 0.018],
    );
    c.stroke(
        Coat::Red,
        [0.48, 3.45, z],
        [0.60, 3.505, z],
        [0.06, 0.016],
        0.95,
    );
    c.stroke(
        Coat::Yellow,
        [0.70, 3.20, z],
        [0.84, 3.12, z],
        [0.05, 0.02],
        0.7,
    );
    // The sun over them, whirling.
    c.plate(
        Coat::Yellow,
        [0.52, 3.70, FRONT - 0.045],
        [0.10, 0.10],
        0.02,
    );
    c.plate(
        Coat::Yellow,
        [-0.50, 3.62, FRONT - 0.045],
        [0.12, 0.12],
        0.02,
    );
    c.plate(Coat::Red, [-0.50, 3.62, FRONT - 0.058], [0.05, 0.05], 0.02);
    parts.push(c.at([0.0; 3], quat_y(0.0)));
    parts
}

/// The ship under her chequered sail, her crew, and the sea.
fn ship() -> Vec<Generator> {
    let mut parts = vec![
        stroke(
            &[
                [0.44, 1.52, 0.022],
                [0.55, 1.55, 0.030],
                [0.60, 1.44, 0.040],
                [0.52, 1.24, 0.055],
                [0.32, 1.11, 0.075],
                [0.0, 1.06, 0.085],
                [-0.32, 1.11, 0.075],
                [-0.52, 1.24, 0.055],
                [-0.60, 1.44, 0.040],
                [-0.55, 1.55, 0.030],
                [-0.44, 1.52, 0.022],
            ],
            0.0,
            Coat::Red,
        ),
        stroke(
            &[
                [0.62, 0.88, 0.030],
                [0.46, 0.96, 0.034],
                [0.31, 0.87, 0.034],
                [0.15, 0.95, 0.034],
                [0.0, 0.87, 0.034],
                [-0.15, 0.95, 0.034],
                [-0.31, 0.87, 0.034],
                [-0.46, 0.96, 0.034],
                [-0.62, 0.88, 0.030],
            ],
            0.0,
            Coat::Blue,
        ),
    ];
    let mut c = Carving::new();
    let z = FRONT - 0.040;
    c.bar(Coat::Black, [0.0, 1.10, z], [0.0, 2.02, z], [0.030, 0.02]);
    for row in 0..3 {
        for col in 0..6 {
            let coat = [Coat::Red, Coat::Yellow][(row + col) % 2];
            let (x, y) = (0.425 - 0.17 * col as f32, 1.62 + 0.135 * row as f32);
            c.bar(
                coat,
                [x, y, z - 0.012],
                [x, y + 0.13, z - 0.012],
                [0.165, 0.02],
            );
        }
    }
    for e in [-1.0, 1.0] {
        c.bar(
            Coat::Black,
            [e * 0.50, 1.62, z],
            [e * 0.30, 1.22, z],
            [0.014, 0.016],
        );
    }
    for i in 0..5 {
        let x = 0.34 - 0.17 * i as f32;
        c.plate(Coat::Black, [x, 1.375, z], [0.040, 0.045], 0.03);
        c.plate(
            [Coat::Yellow, Coat::Chalk][i % 2],
            [x, 1.235, z - 0.030],
            [0.068, 0.068],
            0.02,
        );
        c.plate(Coat::Red, [x, 1.235, z - 0.044], [0.024, 0.024], 0.02);
    }
    parts.push(c.at([0.0; 3], quat_y(0.0)));
    parts
}

/// The back of the picture stone: two serpents knotted in a ring, and a line
/// of runes at its foot. Drawn for the front and turned about.
pub(super) fn reverse() -> Vec<Generator> {
    let z = -0.222;
    let mut parts = Vec::new();
    for (k, coat) in [Coat::Red, Coat::Black].into_iter().enumerate() {
        let points: Vec<[f32; 3]> = (0..16)
            .map(|i| {
                let t = i as f32 / 15.0;
                let turn = TAU * 0.96 * t + PI * k as f32;
                // Four lobes: each serpent crosses the other at every waist.
                let r = 0.60 + 0.20 * (2.0 * turn + PI * k as f32).sin();
                let over = 0.030 * (0.5 + 0.5 * (4.0 * turn).cos() * (1.0 - 2.0 * k as f32));
                [1.18 * r * turn.cos(), HEAD[1] + 0.92 * r * turn.sin(), over]
            })
            .collect();
        parts.push(ribbon(&points, z, [0.070, 0.045], coat));
        let [x, y, _] = points[15];
        parts.push(boss(
            [0.115, 0.085, 0.045],
            [7, 12],
            [x, y, z - 0.03],
            Coat::Chalk,
        ));
    }
    let mut c = Carving::new();
    for i in 0..4 {
        let (s, co) = (FRAC_PI_2 * i as f32).sin_cos();
        c.stroke(
            Coat::Red,
            [0.27 * co, HEAD[1] + 0.27 * s, z - 0.015],
            [0.0, HEAD[1], z - 0.015],
            [0.17, 0.03],
            0.72,
        );
    }
    c.runes(
        Coat::Red,
        "auk:kunar:hiaku",
        &[[0.70, 1.55], [-0.70, 1.55]],
        -0.238,
        [0.30, 0.030],
    );
    parts.push(c.at([0.0; 3], quat_y(0.0)));
    crate::catalogue::items::util::carried(parts, [0.0; 3], quat_y(PI), 1.0)
}

/// The lower stone: a serpent along its edge with an epitaph on its body,
/// biting its own tail, and a cross-ring in the middle.
fn serpent_stone() -> Vec<Generator> {
    const AT: [f32; 3] = [-2.35, 0.0, 0.12];
    let mut parts = vec![firm(tipped(
        cushion(
            [0.82, 0.22, 1.42],
            [0.25, 0.62],
            [8, 24],
            [0.0, 1.18, 0.0],
            Coat::Granite,
        ),
        quat_x(FRAC_PI_2),
    ))];
    let front = -0.215;
    let body: Vec<[f32; 3]> = [
        [0.10, 0.62, 0.0],
        [0.42, 0.56, 0.0],
        [0.55, 0.88, 0.0],
        [0.56, 1.35, 0.0],
        [0.50, 1.85, 0.0],
        [0.26, 2.20, 0.0],
        [0.0, 2.28, 0.0],
        [-0.26, 2.20, 0.0],
        [-0.50, 1.85, 0.0],
        [-0.56, 1.35, 0.0],
        [-0.55, 0.88, 0.0],
        [-0.42, 0.56, 0.0],
        [-0.12, 0.60, 0.02],
        [0.16, 0.86, 0.045],
        [0.12, 1.02, 0.03],
    ]
    .to_vec();
    parts.push(ribbon(&body, front, [0.115, 0.045], Coat::Red));
    // Its head, drawn from above, two eyes and a lock.
    parts.push(ribbon(
        &[
            [0.10, 0.60, 0.05],
            [-0.06, 0.66, 0.05],
            [-0.20, 0.78, 0.05],
            [-0.28, 0.90, 0.05],
        ],
        front - 0.01,
        [0.125, 0.06],
        Coat::Chalk,
    ));
    let mut c = Carving::new();
    let z = front - 0.052;
    c.runes(
        Coat::Chalk,
        "aft:arnbiurn:brTur:sin:kuTan",
        &[
            [0.55, 0.80],
            [0.56, 1.35],
            [0.50, 1.85],
            [0.26, 2.20],
            [0.0, 2.28],
            [-0.26, 2.20],
            [-0.50, 1.85],
            [-0.56, 1.35],
            [-0.55, 0.80],
        ],
        z,
        [0.165, 0.020],
    );
    for (x, y) in [(-0.075, 0.755), (-0.165, 0.665)] {
        c.plate(Coat::Black, [x, y, z - 0.035], [0.026, 0.026], 0.02);
    }
    for i in 0..4 {
        let a = FRAC_PI_2 * i as f32 + FRAC_PI_2 / 2.0;
        let (s, co) = a.sin_cos();
        c.stroke(
            Coat::Yellow,
            [0.36 * co, 1.50 + 0.36 * s, front - 0.02],
            [0.0, 1.50, front - 0.02],
            [0.21, 0.03],
            0.75,
        );
    }
    parts.push(c.at([0.0; 3], quat_y(0.0)));
    parts.push(tipped(
        hoop(
            [0.25, 0.028],
            [6, 22],
            [0.0, 1.50, front - 0.012],
            Coat::Chalk,
        ),
        quat_x(FRAC_PI_2),
    ));
    let turn = quat_mul(quat_y(-0.34), quat_z(-0.045));
    crate::catalogue::items::util::carried(parts, AT, turn, 1.0)
}

/// The third stone, older and leaning, with one whirl cut on it.
fn whirl_stone() -> Vec<Generator> {
    let mut parts = vec![firm(tipped(
        cushion(
            [0.62, 0.20, 1.06],
            [0.3, 0.75],
            [8, 20],
            [0.0, 0.84, 0.0],
            Coat::Granite,
        ),
        quat_x(FRAC_PI_2),
    ))];
    for i in 0..3 {
        let a = TAU * i as f32 / 3.0 + 0.4;
        let hub = [0.19 * a.cos(), 1.18 + 0.19 * a.sin(), -0.195];
        parts.push(curl(hub, [0.17, 0.040], a + PI, 1.35, Coat::Red));
    }
    crate::catalogue::items::util::carried(
        parts,
        [2.20, 0.0, 0.42],
        quat_mul(quat_y(0.42), quat_z(0.10)),
        1.0,
    )
}

/// The ring of small stones, grass at their feet, and a bowl of ale left
/// before the picture stone.
fn hallowed_ground() -> Vec<Generator> {
    let mut parts = Vec::new();
    for i in 0..13 {
        let a = TAU * i as f32 / 13.0 + 0.24;
        // Open to the front, where one walks in.
        if (a - 1.5 * PI).abs() < 0.42 {
            continue;
        }
        let r = 3.55 + 0.12 * jitter(i, 1);
        let size = 0.26 + 0.07 * jitter(i, 2);
        let mut stone = firm(cushion(
            [size, size * 1.25, size * 0.8],
            [0.75, 0.7],
            [7, 10],
            [r * a.cos(), size * 0.62, r * a.sin()],
            Coat::Granite,
        ));
        stone.transform.rotation = quat_mul(quat_y(a + jitter(i, 3)), quat_z(0.2 * jitter(i, 4)));
        parts.push(stone);
    }
    let spots: Vec<_> = scattered(34, [-3.3, -1.0], [3.3, 2.4], 8, |_, _| 0.02)
        .into_iter()
        .filter(|[x, _, z]| x.hypot(*z) < 3.4 && !(x.abs() < 0.9 && z.abs() < 0.3))
        .collect();
    parts.extend(grass(&spots, 0.34, 4));
    let bowl = [
        (0.0, 0.0),
        (0.13, 0.0),
        (0.22, 0.08),
        (0.25, 0.17),
        (0.23, 0.17),
        (0.18, 0.10),
        (0.0, 0.07),
    ];
    parts.push(firm(slab(
        [0.80, 0.34, 0.52],
        [0.0, 0.05, -1.30],
        Coat::Granite,
    )));
    parts.push(thrown(&bowl, 16, [0.10, 0.215, -1.30], Coat::Honey));
    parts.push(boss(
        [0.20, 0.02, 0.20],
        [6, 14],
        [0.10, 0.345, -1.30],
        Coat::Yellow,
    ));
    parts.extend(bird(
        [0.42, HEAD[1] + CAP[1] - 0.09, 0.0],
        -2.2,
        0.85,
        false,
    ));
    parts
}

fn build_tree() -> Generator {
    let stem = firm(battered(
        [1.86, 2.75, 0.48],
        [0.0, -0.25, 0.0],
        [0.24, 0.0],
        0.07,
        Coat::Granite,
    ));
    let mut parts = stone();
    parts.extend(border());
    parts.extend(rider());
    parts.extend(ship());
    parts.extend(reverse());
    parts.extend(serpent_stone());
    parts.extend(whirl_stone());
    parts.extend(hallowed_ground());
    let mut stones = nest(stem, parts);
    attach(&mut stones, footing(1.7, 0.48, [0.0, 0.0], 5.0));
    stones
}
