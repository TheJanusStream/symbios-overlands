//! Scrap boiler - a Steampunk secondary for the poor end of town (#972): a
//! pot-bellied boiler out of a scrapped locomotive, patched until it looks
//! back at you - two gauges that never agree for eyes, a fire door grinning
//! under them. It heats the street's kettle and dries its washing.

use std::f32::consts::{FRAC_PI_2, PI};

use crate::catalogue::items::util::{
    attach, block, boss, cut_round, disc, firm, footing_disc, hoop, id_quat, limb, plus, quat_mul,
    quat_x, quat_y, quat_z, thrown, turned, windblown,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::making::light::{Lamp, lit};
use crate::pds::{Generator, Spin};
use crate::seeded::ThemeArchetype;

use super::coats::Coat;
use super::cog_scrap::sparrow;
use super::fittings::{gauge, handwheel};
use super::flora::stand;
use super::fx;
use crate::catalogue::items::steampunk::coats::Wrought;
use crate::making::wrought::{P, arc, whip};

pub struct ScrapBoiler;

impl CatalogueEntry for ScrapBoiler {
    fn slug(&self) -> &'static str {
        "scrap_boiler"
    }
    fn name(&self) -> &'static str {
        "Scrap Boiler"
    }
    fn description(&self) -> &'static str {
        "Pot-bellied patched boiler with gauges for eyes, a kettle, and washing on its line."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Steampunk]
    }
    fn prosperity_band(&self) -> crate::seeded::ProsperityBand {
        super::STEAM_POOR
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 3.0,
            min_spawn_dist: 26.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The boiler's outline over its foot.
const BODY: [(f32, f32); 11] = [
    (0.0, 0.0),
    (0.66, 0.0),
    (0.82, 0.14),
    (1.04, 0.55),
    (1.10, 0.98),
    (1.00, 1.42),
    (0.80, 1.74),
    (0.70, 1.90),
    (0.62, 2.18),
    (0.26, 2.42),
    (0.0, 2.44),
];
const FOOT: f32 = 0.56;
/// Its middle, a little to one side of the washing.
const AT: [f32; 2] = [0.70, 0.10];

/// The boiler's radius at `y` over its foot.
fn wide(y: f32) -> f32 {
    let on = BODY.windows(2).find(|w| y <= w[1].1 && w[1].1 > w[0].1);
    let [(a, low), (b, high)] = on.map_or([BODY[9], BODY[10]], |w| [w[0], w[1]]);
    a + (b - a) * (y - low) / (high - low)
}

fn build_tree() -> Generator {
    let [bx, bz] = AT;
    let middle = [bx, FOOT, bz];
    let mut parts = vec![
        firm(thrown(&BODY, 18, middle, Coat::OldPlate)),
        hoop(
            [wide(0.55) + 0.02, 0.045],
            [6, 20],
            [bx, FOOT + 0.55, bz],
            Coat::Rust,
        ),
        hoop(
            [wide(1.90) + 0.02, 0.055],
            [6, 20],
            [bx, FOOT + 1.90, bz],
            Coat::OldBrass,
        ),
    ];
    for i in 0..3 {
        let turn = quat_y(0.5 + i as f32 * 2.094);
        let at = plus([bx, 0.0, bz], turned(turn, [0.62, 0.0, 0.0]));
        let mut leg = firm(block(
            [0.42, 0.44, 0.34],
            plus(at, [0.0, 0.40, 0.0]),
            Coat::Oxblood,
        ));
        leg.transform.rotation = turn;
        parts.push(leg);
    }
    // Its face: a place on its belly at `turn` from the front and `y` up.
    let on = |turn: f32, y: f32, out: f32| {
        let about = quat_y(turn);
        (plus(middle, turned(about, [0.0, y, -wide(y) - out])), about)
    };
    let (at, turn) = on(0.42, 1.52, -0.04);
    parts.extend(gauge(at, 0.25, turn));
    let (at, turn) = on(-0.40, 1.60, -0.04);
    parts.extend(gauge(at, 0.185, turn));
    let mut iron = Wrought::new();
    // Brows of copper pipe, one of them raised.
    for (side, y, r, lift) in [(0.42, 1.52, 0.36, 0.20), (-0.40, 1.60, 0.29, -0.30)] {
        let (at, turn) = on(side, y, 0.05);
        let bow: Vec<[f32; 4]> = arc([0.0, 0.0], r, [0.55, PI - 0.55], 6)
            .into_iter()
            .map(|[x, y]| [x, y, 0.0, 0.040])
            .collect();
        let mut brow = Wrought::new();
        brow.cane(Coat::Copper, &bow);
        brow.rod(Coat::Rust, [0.0, r, 0.0], [0.0, r - 0.05, 0.45], 0.020, 0.0);
        iron.set(&brow, at, quat_mul(turn, quat_z(lift)));
    }
    let (at, turn) = on(0.0, 1.18, 0.10);
    iron.set(&handwheel(Coat::Garnet, 0.15), at, turn);
    let (from, _) = on(0.0, 1.18, -0.05);
    iron.rod(Coat::OldBrass, from, at, 0.035, 0.0);
    // The mouth: a grate that grins.
    let (mouth, _) = on(0.0, 0.62, 0.0);
    let smile: Vec<P> = vec![
        [-0.44, 0.16],
        [-0.36, -0.06],
        [-0.20, -0.20],
        [0.0, -0.25],
        [0.20, -0.20],
        [0.36, -0.06],
        [0.44, 0.16],
    ];
    let mut lips = smile.clone();
    lips.push([0.0, 0.12]);
    let ahead = plus(mouth, [0.0, 0.0, -0.10]);
    let mut grin = Wrought::new();
    grin.sheet(Coat::Fire, &lips, 0.03);
    grin.ring(Coat::Rust, &lips, 0.09, 0.16, 0.0);
    for x in [-0.25, -0.125, 0.0, 0.125, 0.25] {
        grin.block(Coat::Rust, [0.030, 0.30, 0.04], [x, -0.03, -0.01]);
    }
    for x in [-0.46, 0.46] {
        grin.coin(Coat::OldBrass, [0.055, 0.20], [x, 0.17, 0.0]);
    }
    iron.set(&grin, ahead, id_quat());
    // The fire itself, behind the grate.
    parts.push(lit(
        disc(0.20, 0.12, 12, plus(mouth, [0.0, -0.04, 0.03]), Coat::Fire),
        Lamp::Fire { over: 1.1 },
    ));
    // Patches, each with its rivets.
    for (turn, y, size, tilt, coat) in [
        (1.02, 0.95, [0.46, 0.40], 0.12, Coat::Tin),
        (-0.95, 0.80, [0.40, 0.50], -0.18, Coat::Copper),
        (2.4, 1.10, [0.60, 0.46], 0.08, Coat::OldBrass),
        (-2.2, 0.60, [0.44, 0.36], 0.20, Coat::Tin),
    ] {
        let mut patch = Wrought::new();
        let [w, h] = size;
        patch.block(coat, [w, h, 0.05], [0.0; 3]);
        for (x, y) in [
            (-1.0, -1.0),
            (1.0, -1.0),
            (-1.0, 1.0),
            (1.0, 1.0),
            (0.0, 1.0),
            (0.0, -1.0),
        ] {
            patch.coin(
                Coat::Rust,
                [0.026, 0.09],
                [x * (w / 2.0 - 0.05), y * (h / 2.0 - 0.05), 0.0],
            );
        }
        // It leans with the belly.
        let slope = ((wide(y + 0.1) - wide(y - 0.1)) / 0.2).atan();
        let (at, about) = on(turn, y, 0.0);
        iron.set(
            &patch,
            at,
            quat_mul(about, quat_mul(quat_x(-slope), quat_z(tilt))),
        );
    }
    // The hatch in its back, off a ship, with a bar across to open it by.
    let mut hatch = Wrought::new();
    hatch.coin(Coat::OldBrass, [0.38, 0.16], [0.0; 3]);
    hatch.coin(Coat::Tin, [0.31, 0.22], [0.0; 3]);
    let mut dog = Wrought::new();
    dog.coin(Coat::Rust, [0.032, 0.23], [0.0, 0.345, 0.0]);
    hatch.dialled(&dog, 8);
    for tilt in [0.5, 0.5 + FRAC_PI_2] {
        hatch.block_turned(
            Coat::Copper,
            [0.050, 0.46, 0.30 - 0.008 * tilt],
            [0.0; 3],
            quat_z(tilt),
        );
    }
    hatch.coin(Coat::OldBrass, [0.07, 0.38], [0.0; 3]);
    let (at, about) = on(PI, 1.08, 0.0);
    iron.set(&hatch, at, quat_mul(about, quat_x(0.08)));
    // The arm it stands with akimbo, and the shelf on its other side.
    parts.push(limb(
        &[
            [bx + 0.98, FOOT + 1.36, bz, 0.065],
            [bx + 1.36, FOOT + 1.42, bz - 0.05, 0.065],
            [bx + 1.62, FOOT + 1.12, bz - 0.10, 0.065],
            [bx + 1.50, FOOT + 0.74, bz - 0.08, 0.065],
            [bx + 1.06, FOOT + 0.58, bz, 0.065],
        ],
        [7, 4],
        Coat::Copper,
    ));
    let shelf = [bx - 1.30, FOOT + 0.70, bz - 0.12];
    iron.block(Coat::Rust, [0.72, 0.05, 0.56], shelf);
    iron.rod(
        Coat::Rust,
        plus(shelf, [-0.24, 0.0, 0.0]),
        [bx - 0.86, FOOT + 0.22, bz - 0.08],
        0.025,
        0.0,
    );
    parts.push(iron.here());
    parts.extend(kettle(plus(shelf, [-0.10, 0.03, 0.0])));
    // The stack: three lengths that never met before, and its hat.
    let top = FOOT + 2.36;
    parts.push(limb(
        &[
            [bx, top, bz, 0.19],
            [bx + 0.02, top + 0.62, bz, 0.175],
            [bx + 0.26, top + 1.02, bz + 0.02, 0.170],
            [bx + 0.22, top + 1.62, bz + 0.02, 0.160],
        ],
        [10, 4],
        Coat::Rust,
    ));
    let mouth = [bx + 0.22, top + 1.60, bz + 0.02];
    let mut hat = Wrought::new();
    hat.drum(
        Coat::OldBrass,
        [0.215, 0.10],
        [bx + 0.01, top + 0.48, bz],
        id_quat(),
        0.0,
    );
    hat.drum(
        Coat::OldBrass,
        [0.195, 0.09],
        plus(mouth, [0.0, -0.08, 0.0]),
        id_quat(),
        0.0,
    );
    for i in 0..3 {
        let foot = turned(quat_y(i as f32 * 2.094), [0.15, 0.0, 0.0]);
        hat.rod(
            Coat::Rust,
            plus(mouth, foot),
            plus(mouth, plus(foot, [0.0, 0.26, 0.0])),
            0.014,
            0.0,
        );
    }
    hat.drum(
        Coat::Tin,
        [0.32, 0.20],
        plus(mouth, [0.0, 0.34, 0.0]),
        quat_z(0.12),
        0.94,
    );
    parts.push(hat.here());
    parts.push(fx::furnace_smoke(plus(mouth, [0.0, 0.3, 0.0]), 0x500F_5AC2));
    parts.extend(washing([bx + 0.18, top + 0.96, bz]));
    // What it burns.
    let mut logs = Wrought::new();
    for (x, y, long) in [
        (0.0, 0.11, 0.92),
        (0.23, 0.11, 0.86),
        (0.46, 0.11, 0.94),
        (0.115, 0.275, 0.88),
        (0.345, 0.275, 0.90),
        (0.23, 0.44, 0.84),
    ] {
        logs.drum(
            Coat::Walnut,
            [0.105, long],
            [x, y, 0.0],
            quat_x(FRAC_PI_2),
            0.0,
        );
        logs.drum(
            Coat::Deal(0.05),
            [0.088, long + 0.02],
            [x, y, 0.0],
            quat_x(FRAC_PI_2),
            0.0,
        );
    }
    parts.push(logs.part([1.86, 0.185, 0.65], quat_y(0.12)));
    let hearth = cut_round(
        &[(1.62, 0.0), (1.58, 0.20), (0.0, 0.20)],
        14,
        [bx, 0.0, bz],
        Coat::Setts,
    );
    let mut root = stand(firm(hearth), parts);
    let mut deep = footing_disc(1.52, 3.0);
    deep.transform.translation.0[0] = bx;
    deep.transform.translation.0[2] = bz;
    attach(&mut root, deep);
    root
}

/// A dented copper kettle on `at`, its breath at the spout.
fn kettle(at: [f32; 3]) -> Vec<Generator> {
    let pot = [
        (0.15, 0.0),
        (0.19, 0.04),
        (0.18, 0.15),
        (0.10, 0.23),
        (0.10, 0.25),
        (0.0, 0.29),
    ];
    let mut small = Wrought::new();
    small.cane(
        Coat::Copper,
        &[
            [-0.15, 0.08, 0.0, 0.036],
            [-0.25, 0.16, 0.0, 0.026],
            [-0.28, 0.25, 0.0, 0.020],
        ],
    );
    let grip: Vec<[f32; 4]> = arc([0.0, 0.22], 0.15, [0.35, PI - 0.35], 6)
        .into_iter()
        .map(|[x, y]| [x, y, 0.0, 0.014])
        .collect();
    small.cane(Coat::Walnut, &grip);
    small.drum(
        Coat::OldBrass,
        [0.030, 0.04],
        [0.0, 0.30, 0.0],
        id_quat(),
        0.3,
    );
    vec![
        thrown(&pot, 14, at, Coat::Copper),
        small.part(at, id_quat()),
        fx::wisp(plus(at, [-0.29, 0.28, 0.0]), 0x5e03),
    ]
}

/// The line from the stack at `from` to its post, and three things on it.
fn washing(from: [f32; 3]) -> Vec<Generator> {
    let post = [-2.35, 2.75, 0.35];
    let mut line = Wrought::new();
    let low = [
        (from[0] + post[0]) / 2.0 - 0.2,
        (from[1] + post[1]) / 2.0 - 0.34,
        (from[2] + post[2]) / 2.0,
    ];
    line.rod(Coat::Rope, from, low, 0.013, 0.0);
    line.rod(Coat::Rope, low, post, 0.013, 0.0);
    line.rod(
        Coat::Deal(0.05),
        [post[0] - 0.08, 0.0, post[2]],
        plus(post, [0.02, 0.18, 0.0]),
        0.055,
        0.2,
    );
    let hook = whip([0.0, 0.0], 1.2, 0.7, [0.0, -5.5, 2.0], 8);
    let mut curl = Wrought::new();
    curl.strap(Coat::Rust, &hook, [0.035, 0.02], 0.03, 0.0);
    line.set(&curl, plus(post, [0.0, 0.10, 0.0]), quat_y(PI));
    let mut parts = vec![line.here()];
    let shirt: &[P] = &[
        [-0.16, 0.0],
        [0.16, 0.0],
        [0.52, -0.16],
        [0.44, -0.34],
        [0.24, -0.25],
        [0.27, -0.86],
        [-0.27, -0.84],
        [-0.24, -0.25],
        [-0.44, -0.34],
        [-0.52, -0.16],
    ];
    let hose: &[P] = &[
        [-0.24, 0.0],
        [0.24, 0.0],
        [0.29, -0.92],
        [0.07, -0.90],
        [0.0, -0.36],
        [-0.07, -0.92],
        [-0.29, -0.90],
    ];
    let quilt: &[P] = &[[-0.36, 0.0], [0.36, 0.02], [0.35, -0.74], [-0.37, -0.76]];
    for (t, cut, coat, patch, sway) in [
        (0.26, hose, Coat::Boards(0.05), [0.17, -0.48], 14.0),
        (0.55, shirt, Coat::RedSilk, [0.08, -0.58], 18.0),
        (0.80, quilt, Coat::Canvas, [-0.12, -0.36], 16.0),
    ] {
        let along = |a: f32, b: f32, t: f32| a + (b - a) * t;
        let [a, b, t] = if t < 0.5 {
            [from, low, [t * 2.0; 3]]
        } else {
            [low, post, [t * 2.0 - 1.0; 3]]
        };
        let at = [0, 1, 2].map(|i| along(a[i], b[i], t[i]));
        let mut cloth = Wrought::new();
        cloth.sheet(coat, cut, 0.0);
        let [x, y] = patch;
        cloth.sheet(
            Coat::Silk,
            &[
                [x - 0.08, y],
                [x + 0.07, y + 0.01],
                [x + 0.08, y - 0.15],
                [x - 0.07, y - 0.14],
            ],
            -0.006,
        );
        for x in [-0.14, 0.14] {
            cloth.block(Coat::Deal(0.02), [0.022, 0.09, 0.030], [x, 0.0, 0.0]);
        }
        let mut cloth = cloth.part(at, id_quat());
        cloth.spin = Some(Spin::about([1.0, 0.0, 0.0], windblown(sway)));
        parts.push(cloth);
    }
    parts.extend(sparrow(plus(post, [0.02, 0.16, 0.0]), -0.6));
    let basket = [post[0] + 0.75, 0.0, post[2] - 0.55];
    parts.push(thrown(
        &[
            (0.24, 0.0),
            (0.33, 0.26),
            (0.30, 0.27),
            (0.22, 0.06),
            (0.0, 0.06),
        ],
        12,
        basket,
        Coat::Rope,
    ));
    parts.push(boss(
        [0.25, 0.12, 0.25],
        [6, 10],
        plus(basket, [0.0, 0.24, 0.0]),
        Coat::Silk,
    ));
    parts
}
