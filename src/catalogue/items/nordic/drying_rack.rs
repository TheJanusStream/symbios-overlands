//! Drying rack - a Nordic prop. A fisherman's hjell: poles lashed crosswise,
//! stockfish hung over them by the tails in pairs, a net with its floats over
//! one end, a basket of the day's catch, and a gull that has seen it.

use std::f32::consts::PI;

use crate::catalogue::items::util::{
    cushion, firm, hoop, id_quat, jitter, limb, nest, plus, quat_mul, quat_x, quat_y, quat_z,
    thrown, turning, windblown,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::beasts::bird;
use super::carving::Carving;
use super::coats::Coat;
use super::roofs::pole;

pub struct DryingRack;

impl CatalogueEntry for DryingRack {
    fn slug(&self) -> &'static str {
        "drying_rack"
    }
    fn name(&self) -> &'static str {
        "Drying Rack"
    }
    fn description(&self) -> &'static str {
        "Stockfish hung in pairs on lashed poles, a net with wooden floats, and a gull looking on."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Prop
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Nordic]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::NORDIC_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 1.8,
            min_spawn_dist: 20.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// Half its length, and where the ridge pole and the two pairs of side poles
/// lie: height and how far out.
const HALF: f32 = 1.75;
const RIDGE: f32 = 2.72;
const SIDES: [[f32; 2]; 2] = [[2.02, 0.33], [1.34, 0.655]];

/// The crossed legs at either end, their lashings, and the poles they bear.
fn poles() -> Vec<Generator> {
    let mut parts = Vec::new();
    for e in [-1.0, 1.0] {
        for (i, f) in [-1.0, 1.0].into_iter().enumerate() {
            let x = e * (HALF - 0.12 + 0.10 * i as f32);
            parts.push(firm(pole(
                [x + e * 0.06, -0.10, f * 1.28],
                [x, 3.12, -f * 0.20],
                0.066,
                Coat::Honey,
            )));
        }
        for turn in [-0.5, 0.5] {
            let mut lash = hoop(
                [0.105, 0.020],
                [6, 12],
                [e * (HALF - 0.07), RIDGE - 0.02, 0.0],
                Coat::Rope,
            );
            lash.transform.rotation = quat_mul(quat_y(PI / 2.0), quat_x(PI / 2.0 + turn));
            parts.push(lash);
        }
    }
    let run = |y: f32, z: f32, coat: Coat| {
        limb(
            &[
                [-HALF - 0.28, y + 0.02, z, 0.042],
                [0.0, y - 0.05, z, 0.048],
                [HALF + 0.30, y + 0.01, z, 0.036],
            ],
            [8, 4],
            coat,
        )
    };
    parts.push(run(RIDGE + 0.06, 0.0, Coat::Tarred));
    for [y, z] in SIDES {
        for f in [-1.0, 1.0] {
            parts.push(run(y, f * (z + 0.06), Coat::Honey));
        }
    }
    parts
}

/// Two split cod tied by their tails over a pole at the origin.
fn pair(lean: f32) -> Carving {
    let mut c = Carving::new();
    c.bar(
        Coat::Rope,
        [0.0, 0.035, -0.085],
        [0.0, 0.035, 0.085],
        [0.06, 0.05],
    );
    for f in [-1.0, 1.0] {
        let z = f * 0.075;
        let at = |down: f32| [lean * down * f, -down, z + f * 0.05 * down];
        c.stroke(Coat::Fish, at(-0.05), at(0.11), [0.12, 0.018], 0.6);
        c.stroke(Coat::Fish, at(0.40), at(0.08), [0.17, 0.045], 0.72);
        c.stroke(Coat::Bone, at(0.36), at(0.14), [0.07, 0.060], 0.6);
        c.stroke(Coat::Fish, at(0.40), at(0.56), [0.17, 0.045], 0.35);
    }
    c
}

/// The catch: fixed rows along the poles, and one row that sways.
fn catch() -> Vec<Generator> {
    let mut parts = Vec::new();
    let sag = |x: f32| -0.05 * (1.0 - (x / HALF).powi(2));
    for (row, [y, z]) in [
        [RIDGE + 0.06, 0.0],
        [SIDES[0][0], SIDES[0][1] + 0.06],
        [SIDES[0][0], -SIDES[0][1] - 0.06],
        [SIDES[1][0], SIDES[1][1] + 0.06],
        [SIDES[1][0], -SIDES[1][1] - 0.06],
    ]
    .into_iter()
    .enumerate()
    {
        let spots: Vec<_> = (0..8)
            .filter(|i| (i + 2 * row) % 7 != 5)
            .map(|i| {
                let x = -1.45 + 0.40 * i as f32 + 0.05 * jitter(i, row);
                ([x, y + sag(x), z], quat_y(0.25 * jitter(i, row + 9)))
            })
            .collect();
        let lean = 0.05 * jitter(row, 3);
        if row == 0 {
            // It hangs from the ridge pole and turns about it.
            let about = crate::catalogue::items::util::drum(
                0.03,
                0.05,
                6,
                [0.0, RIDGE + 0.01, 0.0],
                Coat::Rope,
            );
            parts.push(turning(
                about,
                [1.0, 0.0, 0.0],
                windblown(7.0),
                vec![pair(lean).each(&spots)],
            ));
        } else {
            parts.push(pair(lean).each(&spots));
        }
    }
    parts
}

/// The net thrown over the end at +X: a mesh of cords, floats on its hem.
fn net() -> Generator {
    let mut c = Carving::new();
    let at = |u: f32, v: f32| {
        // Down the near slope of the poles, sagging between them.
        let y = 2.10 - 1.35 * v;
        let z = -0.41 - 0.50 * v - 0.05 * (v * PI).sin();
        [1.62 - 0.62 * u + 0.04 * (6.0 * v).sin(), y, z]
    };
    for i in 0..=5 {
        let u = i as f32 / 5.0;
        for k in 0..3 {
            let v = k as f32 / 3.0;
            c.bar(Coat::Rope, at(u, v), at(u, v + 1.0 / 3.0), [0.012, 0.012]);
        }
    }
    for k in 0..=5 {
        let v = k as f32 / 5.0;
        c.bar(Coat::Rope, at(0.0, v), at(1.0, v), [0.012, 0.012]);
    }
    for i in 0..4 {
        let [x, y, z] = at(0.08 + 0.28 * i as f32, 1.0);
        c.knob(
            [Coat::Red, Coat::Birch][i % 2],
            [x, y - 0.03, z],
            [0.065, 0.065],
            0.06,
            0.3,
        );
    }
    c.at([0.0; 3], id_quat())
}

/// A basket of herring by the near legs.
fn basket(at: [f32; 3]) -> Vec<Generator> {
    let outline = [
        (0.20, 0.0),
        (0.25, 0.10),
        (0.29, 0.30),
        (0.27, 0.30),
        (0.24, 0.22),
        (0.0, 0.20),
    ];
    let mut herring = Carving::new();
    for i in 0..9 {
        let turn = 2.4 * i as f32;
        let (s, c) = turn.sin_cos();
        let r = 0.05 + 0.014 * i as f32;
        let y = 0.24 + 0.018 * (i % 4) as f32;
        let head = [r * c + 0.10 * s, y + 0.05, r * s - 0.10 * c];
        let tail = [r * c - 0.13 * s, y, r * s + 0.13 * c];
        herring.stroke(Coat::Steel, head, tail, [0.075, 0.045], 0.75);
    }
    vec![
        firm(thrown(&outline, 16, at, Coat::Linen)),
        hoop(
            [0.28, 0.022],
            [6, 18],
            plus(at, [0.0, 0.30, 0.0]),
            Coat::Rope,
        ),
        hoop(
            [0.265, 0.016],
            [6, 18],
            plus(at, [0.0, 0.13, 0.0]),
            Coat::Tarred,
        ),
        herring.at(at, id_quat()),
    ]
}

fn build_tree() -> Generator {
    // A flat skerry the legs are wedged against: what the rack stands on.
    let rock = firm(cushion(
        [0.62, 0.20, 0.36],
        [0.7, 0.8],
        [8, 14],
        [-0.55, 0.06, 0.10],
        Coat::Granite,
    ));
    let mut parts = poles();
    parts.extend(catch());
    parts.push(net());
    parts.extend(basket([-0.55, 0.24, 0.08]));
    parts.extend(bird([0.95, RIDGE + 0.04, 0.0], -PI / 2.0 - 0.7, 0.85, true));
    // A coil of line over the leg's fork.
    let mut coil = hoop([0.20, 0.035], [7, 18], [-1.72, 2.02, -0.36], Coat::Rope);
    coil.transform.rotation = quat_mul(quat_z(0.12), quat_x(PI / 2.0 - 0.25));
    parts.push(coil);
    nest(rock, parts)
}
