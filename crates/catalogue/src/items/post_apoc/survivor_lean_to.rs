//! Survivor lean-to - the landmark of a Post-Apocalypse camp that is poor:
//! a home under a motorway sign (#972). The great blue board still stands on
//! its two posts and still points the ways; from its foot a roof of patched
//! sailcloth runs down to the ground behind, car doors and a quilt of tin
//! close the sides, and the front stands open: a stove made of a washing
//! machine's drum, a car's back seat, a bed under a blanket, jars of light.

use std::f32::consts::{FRAC_PI_2, PI};

use crate::items::util::{
    attach, boss, cushion, drum, firm, footing, id_quat, jitter, plus, quat_mul, quat_x, quat_y,
    quat_z, slab, tipped, turned, turns, worn,
};
use crate::making::light::{Lamp, lit};
use crate::pds::Generator;
use crate::seeded::ThemeArchetype;
use crate::{CatalogueEntry, Footprint, StructureRole};

use super::coats::{BONE, CORAL, Coat, DENIM, Hue, SUN, TURQUOISE};
use super::fx;
use super::garden::{bush, creeper, flowers, grass, lettuce, sunflower, tomato};
use super::salvage::{
    bathtub, bunting, car_door, hub_cap, lights, oil_drum, pot, quilt, rod, stamped, tyre,
    umbrella, wash_drum, windmill,
};
use super::stencils::{Sign, board, sign, sun};
use super::yard::{G, stood, yard};

pub struct SurvivorLeanTo;

impl CatalogueEntry for SurvivorLeanTo {
    fn slug(&self) -> &'static str {
        "survivor_lean_to"
    }
    fn name(&self) -> &'static str {
        "Survivor Lean-To"
    }
    fn description(&self) -> &'static str {
        "Home under a motorway sign: a roof of patched canvas behind it, a stove, a sofa, a garden in a bathtub."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Landmark
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::PostApoc]
    }
    fn prosperity_band(&self) -> crate::seeded::ProsperityBand {
        super::POSTAPOC_POOR
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 6.0,
            min_spawn_dist: 34.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The board: its size, the height of its lower edge, and its posts.
const BOARD: [f32; 2] = [5.60, 2.70];
const FOOT: f32 = G + 2.75;
const POST_X: f32 = 2.45;
/// The floor of the shelter, and where the roof meets the ground.
const FLOOR: f32 = G + 0.16;
const BACK: f32 = 3.10;

fn build_tree() -> Generator {
    let mut whole = gantry();
    whole.extend(shelter());
    whole.extend(inside());
    let mut root = stood(
        yard([4.7, 4.4]),
        footing(7.4, 6.9, [0.0, 0.0], 6.0),
        whole,
        vec![mill(), garden(), porch(), edge()],
    );
    let stove = [-1.55, FLOOR, 0.15];
    let mut fire = lit(
        boss(
            [0.17, 0.13, 0.05],
            [8, 14],
            plus(stove, [0.0, 0.56, -0.08]),
            Coat::Ember,
        ),
        Lamp::Fire { over: 0.9 },
    );
    fire.audio = fx::fire_crackle();
    attach(&mut root, fire);
    root
}

/// The board on its two posts of steel box, braced behind.
fn gantry() -> Vec<Generator> {
    let [w, h] = BOARD;
    let middle = FOOT + h / 2.0;
    let mut parts = Vec::new();
    for x in [-POST_X, POST_X] {
        parts.push(firm(slab(
            [0.26, FOOT + h - 0.20, 0.26],
            [x, (FOOT + h) / 2.0 - 0.15, 0.0],
            Coat::Worn(Hue::Bone),
        )));
        parts.push(slab([0.62, 0.16, 0.62], [x, G + 0.06, 0.0], Coat::Concrete));
        for (dx, dz) in [(-0.2, -0.2), (0.2, -0.2), (-0.2, 0.2), (0.2, 0.2)] {
            parts.push(drum(0.035, 0.10, 6, [x + dx, G + 0.16, dz], Coat::Iron));
        }
        parts.push(rod(
            [x, FOOT + 1.5, 0.05],
            [x, G - 0.10, 1.75],
            0.06,
            Coat::Steel,
        ));
    }
    // Three rails behind the sheet, which is firm: birds sit on it.
    for (k, y) in [0.35, 1.35, 2.35].into_iter().enumerate() {
        parts.push(slab(
            [w - 0.30 - 0.02 * k as f32, 0.14, 0.12],
            [0.0, FOOT + y, -0.17],
            Coat::Steel,
        ));
    }
    parts.push(firm(slab([w, h, 0.05], [0.0, middle, -0.245], Coat::Steel)));
    parts.extend(board(
        [w + 0.06, h + 0.06],
        [0.0, middle, -0.285],
        Coat::Paint(Hue::Way),
    ));
    // Somebody has given it a sun, and mended a corner in another colour.
    parts.extend(sun(0.42, [-0.22, FOOT + 2.10, -0.325], SUN, CORAL));
    parts.extend(stamped(
        quilt(
            [1.05, 0.62],
            [3, 2],
            &[TURQUOISE, SUN, BONE, Coat::Paint(Hue::Country)],
            3,
        ),
        [2.24, FOOT + 0.36, -0.340],
        id_quat(),
    ));
    // Its back, painted by the children: a big sun on bare steel.
    parts.extend(crate::items::util::carried(
        sun(0.95, [0.0; 3], SUN, CORAL),
        [0.55, FOOT + 1.55, -0.205],
        quat_y(PI),
        1.0,
    ));
    parts
}

/// The roof of canvas from the board's foot to the ground behind, on poles,
/// and the two sides.
fn shelter() -> Vec<Generator> {
    let mut parts = vec![firm(worn(
        [5.20, 0.40, 3.05],
        0.03,
        [0.0, FLOOR - 0.20, 1.18],
        Coat::Boards(0.18),
    ))];
    let [high, low] = [FOOT + 0.10, G + 0.62];
    let run = BACK - 0.05;
    let slope = (high - low).atan2(run);
    let long = run.hypot(high - low);
    let turn = quat_x(slope);
    let on = |x: f32, along: f32, up: f32| {
        let foot = [x, high, 0.05];
        plus(foot, turned(turn, [0.0, up, along]))
    };
    // Six cloths side by side, each of three lengths sewn together.
    let hues = [
        Hue::Bone,
        Hue::Turquoise,
        Hue::Sun,
        Hue::Bone,
        Hue::Denim,
        Hue::Coral,
    ];
    for i in 0..6 {
        let x = 2.30 - 0.92 * i as f32;
        for k in 0..3 {
            let hue = hues[(i + 2 * k) % 6];
            let deep = long / 3.0;
            let up = 0.012 * ((i + 2 * k) % 4) as f32;
            parts.push(super::salvage::plate(
                [0.96, 0.030, deep + 0.06 + 0.012 * (i % 2) as f32],
                on(x, deep * (k as f32 + 0.5), up),
                turn,
                Coat::Cloth(hue),
            ));
        }
    }
    let mut under = slab(
        [5.30, 0.05, long - 0.10],
        on(0.0, long / 2.0, -0.055),
        Coat::Wood,
    );
    under.transform.rotation = turn;
    parts.push(firm(under));
    // Poles it lies on, and stones on its hem.
    for x in [-2.55, 0.0, 2.55] {
        let [a, b] = [on(x, -0.15, -0.14), on(x, long + 0.10, -0.14)];
        parts.push(rod(a, b, 0.045, Coat::Wood));
    }
    for i in 0..6 {
        let at = [
            2.35 - 0.94 * i as f32,
            G + 0.10,
            BACK + 0.22 + 0.06 * jitter(i, 2),
        ];
        parts.push(cushion(
            [0.17, 0.13, 0.14],
            [0.75; 2],
            [6, 10],
            at,
            Coat::Broken,
        ));
    }
    // The sides: a car's doors below, tin above, cut to the roof's fall.
    for e in [-1.0, 1.0] {
        let out = quat_y(-e * FRAC_PI_2);
        let x = e * 2.615;
        let tin = if e < 0.0 { Hue::Coral } else { Hue::Turquoise };
        // The sheet is a triangle with its foot cut off by the ground.
        let outline = [[0.0, 0.0], [1.0, 0.0], [1.0, 0.24], [0.0, 1.0]];
        let mirrored = outline.map(|[u, v]| [1.0 - u, v]);
        parts.push(super::stencils::cut(
            if e < 0.0 { &mirrored } else { &outline },
            [2.95, 2.62],
            [x, FLOOR + 1.29, 1.52],
            out,
            Coat::Ribbed(tin),
        ));
        for (k, coat) in [
            [Coat::Worn(Hue::Sun), Coat::Worn(Hue::Bone)],
            [Coat::Worn(Hue::Denim), Coat::Worn(Hue::Coral)],
        ][(e > 0.0) as usize]
            .into_iter()
            .enumerate()
        {
            let z = 0.62 + 1.04 * k as f32;
            parts.extend(stamped(
                car_door(coat, Some(Coat::Honey)),
                [x + 0.075 * e, G + 0.72 - 0.02 * k as f32, z],
                out,
            ));
        }
    }
    parts
}

/// What one sees from the road: the stove, the seat, the bed, a shelf.
fn inside() -> Vec<Generator> {
    let mut parts = Vec::new();
    // The stove: a washing machine's drum on edge, its mouth to the front.
    let stove = [-1.55, FLOOR, 0.15];
    let mouth = quat_x(-FRAC_PI_2);
    parts.extend(stamped(
        wash_drum(0.34, 0.44, Coat::Steel),
        plus(stove, [0.0, 0.62, 0.06]),
        mouth,
    ));
    parts.push(firm(slab(
        [0.62, 0.26, 0.52],
        plus(stove, [0.0, 0.13, 0.06]),
        Coat::Paint(Hue::Rust),
    )));
    parts.push(rod(
        plus(stove, [0.0, 0.90, 0.14]),
        plus(stove, [0.0, 3.05, 0.14]),
        0.075,
        Coat::Iron,
    ));
    for (i, turn) in turns(4) {
        let foot = plus(stove, [0.13 * turn.cos(), 0.34, -0.06 + 0.02 * i as f32]);
        parts.push(rod(
            foot,
            plus(foot, [-0.20 * turn.cos(), 0.12, 0.06]),
            0.030,
            Coat::Dark,
        ));
    }
    parts.push(boss(
        [0.10, 0.09, 0.10],
        [8, 14],
        plus(stove, [0.16, 1.03, 0.04]),
        DENIM,
    ));
    parts.push(rod(
        plus(stove, [0.24, 1.04, 0.04]),
        plus(stove, [0.36, 1.12, 0.04]),
        0.018,
        DENIM,
    ));

    // The back seat of a car, in a warm red, on two crates.
    let seat = [0.35, FLOOR, 0.72];
    let turn = quat_y(0.10);
    let on = |x: f32, y: f32, z: f32| plus(seat, turned(turn, [x, y, z]));
    for x in [-0.40, 0.40] {
        parts.push(tipped(
            firm(slab([0.62, 0.26, 0.50], on(x, 0.13, 0.02), Coat::Wood)),
            turn,
        ));
        parts.push(tipped(
            cushion(
                [0.42, 0.11, 0.30],
                [0.35; 2],
                [8, 20],
                on(x, 0.36, 0.0),
                Coat::Cloth(Hue::Coral),
            ),
            turn,
        ));
        parts.push(tipped(
            cushion(
                [0.41, 0.33, 0.09],
                [0.35; 2],
                [8, 20],
                on(x, 0.72, 0.30),
                Coat::Cloth(Hue::Coral),
            ),
            quat_mul(turn, quat_x(0.22)),
        ));
    }
    parts.push(tipped(
        cushion(
            [0.17, 0.17, 0.07],
            [0.5; 2],
            [8, 16],
            on(-0.52, 0.62, 0.12),
            SUN,
        ),
        quat_mul(turn, quat_x(0.35)),
    ));
    parts.push(tipped(
        cushion(
            [0.16, 0.16, 0.07],
            [0.5; 2],
            [8, 16],
            on(0.50, 0.61, 0.12),
            TURQUOISE,
        ),
        quat_mul(turn, quat_mul(quat_x(0.35), quat_z(0.3))),
    ));

    parts.push(tipped(
        crate::items::util::seat(on(0.0, 0.46, -0.03), 2),
        turn,
    ));

    // A bed behind it, under a striped blanket, its head to the front.
    let bed = [1.72, FLOOR, 1.30];
    parts.push(tipped(
        crate::items::util::bed(plus(bed, [0.0, 0.47, 0.05])),
        quat_y(std::f32::consts::PI),
    ));
    parts.push(firm(slab(
        [0.98, 0.24, 1.90],
        plus(bed, [0.0, 0.12, 0.0]),
        Coat::Wood,
    )));
    parts.push(cushion(
        [0.47, 0.13, 0.93],
        [0.3; 2],
        [8, 24],
        plus(bed, [0.0, 0.34, 0.0]),
        Coat::Cloth(Hue::Bone),
    ));
    for i in 0..5 {
        let coat = [TURQUOISE, SUN, TURQUOISE, CORAL, TURQUOISE][i];
        let z = 0.12 + 0.17 * i as f32;
        let half = [0.50, 0.150 + 0.003 * (i % 2) as f32, 0.095];
        parts.push(cushion(
            half,
            [0.3; 2],
            [6, 16],
            plus(bed, [0.0, 0.345, z]),
            coat,
        ));
    }
    parts.push(cushion(
        [0.32, 0.09, 0.18],
        [0.5; 2],
        [8, 16],
        plus(bed, [0.0, 0.50, -0.66]),
        BONE,
    ));

    // A rug by the stove, and drums of water behind it.
    parts.push(slab(
        [1.50, 0.025, 1.0],
        [-0.55, FLOOR + 0.010, -0.02],
        Coat::Cloth(Hue::Denim),
    ));
    for k in 0..3 {
        let x = -1.05 + 0.50 * k as f32;
        parts.push(slab([0.16, 0.014, 0.98], [x, FLOOR + 0.020, -0.02], SUN));
    }
    let mut drums = oil_drum(
        [-2.10, FLOOR - 0.01, 0.86],
        Coat::Worn(Hue::Turquoise),
        BONE,
        false,
    )
    .into_iter();
    parts.extend(drums.next().map(firm));
    parts.extend(drums);
    // Jars of light under the board, from post to post.
    parts.extend(lights(
        [2.36, FOOT - 0.10, 0.02],
        [-2.36, FOOT - 0.10, 0.02],
        0.26,
        9,
    ));
    parts
}

fn mill() -> Vec<Generator> {
    let top = FOOT + BOARD[1] + 0.95;
    let x = POST_X;
    vec![
        rod(
            [x, FOOT + BOARD[1] - 0.60, 0.05],
            [x, top + 0.08, 0.05],
            0.042,
            Coat::Steel,
        ),
        slab([0.11, 0.11, 0.28], [x, top, -0.04], Coat::Iron),
        windmill(0.74, [x, top, -0.22], [SUN, CORAL], 40.0),
    ]
}

/// The bathtub under the left end of the board, and what stands about it.
fn garden() -> Vec<Generator> {
    let at = [3.42, G, -1.25];
    let mut parts = crate::items::util::carried(bathtub(BONE, Coat::Soil), at, quat_y(1.05), 1.0);
    let turn = quat_y(1.05);
    let on = |x: f32, z: f32| plus(at, plus([0.0, 0.66, 0.0], turned(turn, [x, 0.0, z])));
    parts.extend(tomato(on(-0.46, 0.0), 0.86, 7, 1));
    parts.extend(lettuce(on(-0.05, -0.08), 0.20, 1));
    parts.extend(tomato(on(0.36, 0.04), 0.76, 6, 4));
    for (i, (x, z, coat)) in [
        (3.95, 0.30, CORAL),
        (-3.75, -0.55, TURQUOISE),
        (-3.35, -1.55, SUN),
    ]
    .into_iter()
    .enumerate()
    {
        parts.push(firm(tyre(0.40, 0.24, [x, G + 0.11, z], id_quat(), coat)));
        parts.push(drum(0.26, 0.10, 16, [x, G + 0.16, z], Coat::Soil));
        let bed = [x, G + 0.21, z];
        match i {
            0 => {
                parts.extend(sunflower(bed, 1.95, 0.26, 0.25));
                parts.extend(bush(bed, 0.26, 0.36, 7, 1));
            }
            1 => {
                parts.extend(sunflower(bed, 2.20, 0.28, -0.25));
                parts.extend(flowers(bed, 0.26, 0.40, 7, [CORAL, BONE], 2));
            }
            _ => {
                parts.extend(lettuce(bed, 0.26, 2));
                parts.extend(flowers(
                    bed,
                    0.24,
                    0.36,
                    5,
                    [Coat::Paint(Hue::Rose), SUN],
                    1,
                ));
            }
        }
    }
    parts
}

/// The umbrella over the table that is a cable drum, before the open front.
fn porch() -> Vec<Generator> {
    let at = [1.45, G, -2.45];
    let mut parts = vec![
        firm(drum(0.48, 0.07, 24, plus(at, [0.0, 0.62, 0.0]), Coat::Wood)),
        drum(0.22, 0.60, 16, plus(at, [0.0, 0.30, 0.0]), Coat::Wood),
        drum(0.46, 0.07, 24, plus(at, [0.0, 0.05, 0.0]), Coat::Wood),
        drum(0.045, 0.10, 12, plus(at, [0.22, 0.70, -0.14]), CORAL),
        drum(0.045, 0.10, 12, plus(at, [-0.20, 0.70, -0.20]), TURQUOISE),
    ];
    parts.extend(stamped(
        umbrella(1.15, [TURQUOISE, BONE], 1.95),
        plus(at, [0.0, 2.45, 0.0]),
        quat_z(0.05),
    ));
    for (i, (dx, dz, coat)) in [(-0.95, 0.10, SUN), (0.80, -0.45, Coat::Rubber)]
        .into_iter()
        .enumerate()
    {
        let seat = plus(at, [dx, 0.0, dz]);
        for k in 0..2 {
            let y = 0.10 + 0.20 * k as f32;
            let coat = if k == 1 {
                coat
            } else {
                [Coat::Rubber, CORAL][i]
            };
            parts.push(firm(tyre(
                0.29 - 0.006 * k as f32,
                0.20,
                plus(seat, [0.0, y, 0.0]),
                quat_y(k as f32),
                coat,
            )));
        }
        parts.push(cushion(
            [0.22, 0.06, 0.22],
            [0.5, 1.0],
            [6, 16],
            plus(seat, [0.0, 0.40, 0.0]),
            Coat::Cloth(Hue::Bone),
        ));
    }
    parts
}

fn edge() -> Vec<Generator> {
    let mut parts = bunting(
        [-2.45, FOOT - 0.02, -0.16],
        [-3.95, G + 1.70, -2.60],
        0.14,
        7,
    );
    parts.push(rod(
        [-3.95, G - 0.10, -2.62],
        [-3.95, G + 2.30, -2.62],
        0.038,
        Coat::Steel,
    ));
    parts.extend(sign(
        Sign::Hill,
        0.70,
        [-3.95, G + 1.98, -2.68],
        quat_y(-0.15),
    ));
    parts.push(hub_cap(0.17, [-3.95, G + 1.42, -2.655], quat_x(-FRAC_PI_2)));
    parts.extend(pot(0.13, 0.27, [0.98, G, -0.72], CORAL));
    parts.extend(flowers(
        [0.98, G + 0.27, -0.72],
        0.11,
        0.30,
        6,
        [SUN, BONE],
        2,
    ));
    parts.extend(creeper(
        &[
            [0.0, 0.0],
            [0.10, 0.85],
            [-0.06, 1.70],
            [0.12, 2.50],
            [-0.10, 3.20],
        ],
        0.36,
        [-POST_X, G, -0.13],
        id_quat(),
        5,
    ));
    for (i, [x, z]) in [
        [2.40, -0.55],
        [-2.80, -0.40],
        [3.10, 1.60],
        [-3.05, 1.40],
        [-2.90, 2.85],
        [0.40, 3.45],
        [2.60, 3.10],
        [4.10, -2.00],
        [-0.40, -2.90],
        [-4.10, 0.40],
        [1.90, -2.60],
    ]
    .into_iter()
    .enumerate()
    {
        parts.extend(grass([x, G, z], 0.32 + 0.07 * (i % 2) as f32, i % 3));
    }
    parts
}
