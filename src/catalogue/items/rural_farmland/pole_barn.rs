//! Pole barn - a Rural/Farmland *poor* secondary (#972). Nothing here was
//! bought: the poles are trees with the bark off, the roof is what was left
//! of four other roofs, held down with a tyre and some stones, and the boards
//! of the end wall come from a better barn, so that half a painted star looks
//! out from between them. It is dry, it smells of hay, and the cow has the
//! best place. It stands beside the
//! [`homestead_shack`](super::homestead_shack).

use crate::catalogue::items::solarpunk::plants::{Garden, Plant};
use crate::catalogue::items::util::{
    bind, bind_walls, carried, cushion, firm, footing, hoop, id_quat, jitter, limb, nest, quat_x,
    quat_y, slab, tipped, turned,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::beasts::{cow, hen};
use super::carpentry::{lantern, rod, stood};
use super::coats::{Coat, GREY, INDIGO, MILK, RED};
use super::quilts::Block;
use super::yard::{bale, cartwheel, churn, pail, pitchfork, shock, shock_cord, split_rail};

pub struct PoleBarn;

impl CatalogueEntry for PoleBarn {
    fn slug(&self) -> &'static str {
        "pole_barn"
    }
    fn name(&self) -> &'static str {
        "Pole Barn"
    }
    fn description(&self) -> &'static str {
        "Crooked poles under a roof of odd sheets, hay in one bay, a belted cow in the next, half a painted star."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::RuralFarmland]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::FARM_POOR
    }
    fn site(&self) -> crate::catalogue::SitePreference {
        crate::catalogue::SitePreference::ValleyFloor
    }

    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 5.0,
            min_spawn_dist: 24.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

const FLOOR: f32 = 0.20;
/// The rows of poles: how far to the sides, where they stand in depth, how
/// high the front and the back rows reach.
const COLUMNS: [f32; 4] = [-3.75, -1.25, 1.35, 3.75];
const FRONT: f32 = -2.55;
const BACK: f32 = 2.55;
const HIGH: f32 = 3.62;
const LOW: f32 = 2.66;

/// A peeled trunk for a pole, bent as it grew, its head at `head`.
fn pole(foot: [f32; 2], head: f32, salt: usize) -> Generator {
    let on = |t: f32, r: f32| {
        let bend = 0.085 * (t * 3.0 + salt as f32).sin() * (1.0 - t) * t * 4.0;
        [
            foot[0] + bend + 0.05 * jitter(salt, 3) * (1.0 - t),
            FLOOR - 0.06 + (head - FLOOR + 0.06) * t,
            foot[1] + 0.8 * bend * jitter(salt, 4),
            r,
        ]
    };
    firm(limb(
        &[
            on(0.0, 0.150),
            on(0.3, 0.125),
            on(0.6, 0.115),
            on(0.85, 0.105),
            on(1.0, 0.120),
        ],
        [9, 2],
        Coat::Grey,
    ))
}

/// The roof: sheet by sheet, no two alike, over the poles' heads.
fn roof() -> Generator {
    let run = BACK - FRONT;
    let lean = ((HIGH - LOW) / run).atan();
    let sheets = [
        (1.12, Coat::Tin, 0.0),
        (1.02, Coat::Upright([0.300, 0.075, 0.050]), 0.10),
        (1.18, Coat::Tin, -0.06),
        (0.92, Coat::OnEnd(GREY, 0.16), 0.16),
        (1.10, Coat::Upright([0.560, 0.500, 0.385]), -0.02),
        (1.16, Coat::Tin, 0.12),
        (0.98, Coat::OnEnd([0.200, 0.150, 0.110], 0.18), -0.08),
        (1.10, Coat::Tin, 0.05),
    ];
    let whole: f32 = sheets.iter().map(|sheet| sheet.0).sum();
    let mut x = -whole / 2.0;
    let mut parts = Vec::new();
    for (i, (wide, coat, slip)) in sheets.into_iter().enumerate() {
        let at = x + wide / 2.0;
        x += wide;
        let lift = 0.020 * (i % 2) as f32 + 0.012 * jitter(i, 7);
        let y = (HIGH + LOW) / 2.0 + 0.24 + lift;
        parts.push(firm(tipped(
            slab([wide + 0.07, 0.055, run + 1.10], [at, y, slip], coat),
            quat_x(lean + 0.010 * jitter(i, 8)),
        )));
    }
    let deck = parts.remove(0);
    // What keeps it down when it blows: a tyre, stones, a log.
    let on = |x: f32, z: f32, up: f32| {
        let t = (z - FRONT) / run;
        [x, HIGH + (LOW - HIGH) * t + 0.30 + up, z]
    };
    let mut tyre = hoop([0.27, 0.10], [8, 18], on(-2.3, -1.1, 0.10), Coat::Rubber);
    tyre.transform.rotation = quat_x(lean);
    parts.push(tyre);
    for (x, z, r) in [
        (0.4, 1.6, 0.17),
        (1.0, 1.9, 0.13),
        (3.2, -0.6, 0.18),
        (-3.6, 1.4, 0.15),
    ] {
        parts.push(cushion(
            [r, r * 0.62, r * 0.8],
            [0.8; 2],
            [7, 10],
            on(x, z, r * 0.45),
            Coat::Stone,
        ));
    }
    parts.push(rod(
        on(1.2, -2.2, 0.09),
        on(3.6, -2.05, 0.10),
        [0.10, 0.08],
        Coat::Grey,
    ));
    nest_turned(deck, parts)
}

/// `parts`, given where they stand, on a `root` that is itself turned.
fn nest_turned(mut root: Generator, parts: Vec<Generator>) -> Generator {
    // The first sheet leans; what rides with it hangs on an upright rib.
    let rib = [root.transform.translation.0[0], HIGH + 0.12, FRONT + 0.3];
    let purlin = slab([0.12, 0.12, 0.12], rib, Coat::Oak);
    let mut all = vec![{
        root.children.clear();
        root
    }];
    all.extend(parts);
    nest(purlin, all)
}

/// The end wall: boards from a better barn, and the half of its star that
/// came with them.
fn end_wall() -> Vec<Generator> {
    let mut parts = Vec::new();
    let coats = [
        Coat::Upright(RED),
        Coat::Upright(RED),
        Coat::Upright(RED),
        Coat::OnEnd(GREY, 0.17),
        Coat::Upright([0.560, 0.500, 0.385]),
        Coat::OnEnd([0.200, 0.150, 0.110], 0.17),
        Coat::Upright([0.095, 0.130, 0.215]),
    ];
    // Seen from outside: the boards run from the front to the back.
    let wide = 0.70;
    for (i, coat) in coats.into_iter().enumerate() {
        let x = -2.40 + wide / 2.0 + wide * i as f32;
        let tall = 1.72 + 0.10 * jitter(i, 5) - 0.02 * i as f32;
        parts.push(firm(slab(
            [wide - 0.012, tall, 0.05 + 0.006 * (i % 2) as f32],
            [x, 0.10 + tall / 2.0, 0.0],
            coat,
        )));
    }
    for y in [0.55, 1.45] {
        parts.push(slab([5.0, 0.10, 0.06], [0.05, y, 0.055], Coat::Oak));
    }
    // The star was cut in two when the boards came down: the half that came
    // here is nailed on the wrong way round.
    let half = std::f32::consts::FRAC_PI_2;
    let mid = [-0.34, 0.98];
    let mut painted = vec![super::quilts::cutout(
        &super::quilts::arc([0.0, 0.80], [-half, half], 14)[..15],
        [mid[0], mid[1], -0.036],
        Coat::Indigo,
    )];
    let star = Block::LoneStar.sewn(0.74, [Coat::Milk, Coat::Gold, Coat::Milk]);
    let kept = star.into_iter().filter(|patch| {
        // A patch hangs by its corner; its turn says which way it looks.
        let [x, _, _] = patch.transform.translation.0;
        let [dx, _, _] = turned(patch.transform.rotation, [0.05, 0.05, 0.0]);
        x + dx < 0.02
    });
    painted.extend(carried(
        kept.collect(),
        [mid[0], mid[1], -0.052],
        id_quat(),
        1.0,
    ));
    parts.extend(painted);
    parts
}

fn build_tree() -> Generator {
    let root = firm(slab([8.3, 0.34, 6.1], [0.0, 0.0, 0.0], Coat::Fieldstone));
    let mut parts = vec![firm(slab(
        [8.0, 0.06, 5.8],
        [0.0, FLOOR - 0.03, 0.0],
        Coat::Earth,
    ))];
    for (i, x) in COLUMNS.into_iter().enumerate() {
        parts.push(pole([x, FRONT], HIGH + 0.06, i + 1));
        parts.push(pole([x, BACK], LOW + 0.06, i + 7));
    }
    let mut frame = Vec::new();
    for (z, y) in [(FRONT, HIGH), (BACK, LOW)] {
        for (i, pair) in COLUMNS.windows(2).enumerate() {
            let sag = 0.05 * jitter(i, 9);
            let out = 0.24;
            frame.push(rod(
                [
                    pair[0] - out,
                    y + 0.10 + sag * 0.4,
                    z + 0.03 * (i % 2) as f32,
                ],
                [
                    pair[1] + out,
                    y + 0.10 - sag * 0.4,
                    z + 0.03 * (i % 2) as f32,
                ],
                [0.095, 0.080],
                Coat::Grey,
            ));
        }
        for (i, x) in COLUMNS.into_iter().enumerate() {
            let e = if i < 2 { 1.0 } else { -1.0 };
            frame.push(rod(
                [x, y - 0.62, z],
                [x + e * 0.62, y + 0.06, z],
                [0.050, 0.044],
                Coat::Grey,
            ));
        }
    }
    for x in [-3.3, -1.1, 1.2, 3.4] {
        frame.push(rod(
            [x, HIGH + 0.20, FRONT - 0.42],
            [x, LOW + 0.16, BACK + 0.40],
            [0.055, 0.050],
            Coat::Grey,
        ));
    }
    // The back is boarded waist-high in the hay's bay and the cow's.
    let mut boards = Vec::new();
    for i in 0..9 {
        let x = -3.55 + 0.90 * i as f32;
        let tall = 1.95 + 0.12 * jitter(i, 6);
        let coat = [
            Coat::OnEnd(GREY, 0.18),
            Coat::Upright([0.300, 0.075, 0.050]),
            Coat::OnEnd([0.200, 0.150, 0.110], 0.18),
            Coat::Upright(MILK),
        ][[0, 0, 1, 2, 0, 3, 0, 2, 0][i]];
        boards.push(firm(slab(
            [0.885, tall, 0.05 + 0.006 * (i % 2) as f32],
            [x, 0.12 + tall / 2.0, BACK + 0.14],
            coat,
        )));
    }
    boards.push(slab([7.9, 0.11, 0.06], [0.0, 1.45, BACK + 0.09], Coat::Oak));
    // Mended with the lid of a crate, painted for somebody's dowry.
    boards.extend(stood(end_wall(), [-3.96, 0.0, 0.10], 90.0));
    parts.extend(bind_walls(boards));
    let mended = Block::Pinwheel.board(
        0.36,
        [0.0; 3],
        [Coat::Milk, Coat::Indigo],
        [Coat::Gold, Coat::Red, Coat::Milk],
    );
    frame.extend(stood(mended, [1.85, 1.20, BACK + 0.17], 180.0));
    // Rails across the cow's bay.
    for (i, y) in [0.66, 1.06].into_iter().enumerate() {
        frame.push(split_rail(
            [COLUMNS[0] - 0.2, y, FRONT + 0.02],
            [COLUMNS[1] + 0.2, y + 0.04, FRONT - 0.02],
            i + 3,
        ));
    }
    parts.extend(bind(frame));
    parts.push(roof());
    // The cow in the end bay, her straw.
    parts.push(cushion(
        [1.15, 0.16, 1.7],
        [1.0, 0.8],
        [8, 20],
        [-2.5, FLOOR, 0.2],
        Coat::Hay,
    ));
    parts.extend(stood(cow(), [-2.52, FLOOR - 0.02, -0.75], 4.0));
    // The hay: bales in the far bay, a heap in the middle, the fork in it.
    let [long, high, deep] = [0.98, 0.46, 0.52];
    for (i, (x, layer, z, yaw)) in [
        (2.05, 0, 0.90, 2.0f32),
        (3.08, 0, 0.92, -2.0),
        (2.08, 0, 1.46, 0.0),
        (3.10, 0, 1.48, 3.0),
        (2.55, 1, 0.92, -3.0),
        (2.10, 1, 1.50, 1.0),
        (3.12, 1, 1.46, 0.0),
        (2.62, 2, 1.42, 5.0),
        (2.95, 0, -0.30, 24.0),
    ]
    .into_iter()
    .enumerate()
    {
        let _ = i;
        let at = [x, FLOOR + high * (layer as f32 + 0.5) - 0.01, z];
        parts.extend(bale([long, high, deep], at, yaw));
    }
    parts.push(cushion(
        [0.92, 0.72, 0.84],
        [1.0, 0.95],
        [10, 22],
        [0.35, FLOOR, 1.35],
        Coat::Hay,
    ));
    let mut small = pitchfork([0.55, FLOOR + 0.42, 0.72], [0.98, FLOOR + 1.62, 0.18]);
    parts.extend(carried(
        cartwheel(0.58, 10, [Coat::Red, Coat::Gold]),
        [1.35, FLOOR + 0.55, FRONT - 0.24],
        crate::catalogue::items::util::quat_mul(quat_y(0.10), quat_x(0.16)),
        1.0,
    ));
    // What the day needs, by the middle pole.
    parts.extend(stood(
        churn(Coat::Red, Coat::Gold),
        [-0.62, FLOOR - 0.02, FRONT + 0.20],
        20.0,
    ));
    parts.extend(stood(
        pail(0.15, Coat::Zinc, Coat::Milk),
        [-0.18, FLOOR - 0.02, FRONT + 0.05],
        0.0,
    ));
    small.push(firm(slab(
        [0.36, 0.04, 0.24],
        [0.28, FLOOR + 0.30, FRONT + 0.42],
        Coat::Oak,
    )));
    for (x, z) in [(-0.12, -0.06), (0.12, -0.06), (0.0, 0.07)] {
        small.push(rod(
            [0.28 + x, FLOOR + 0.29, FRONT + 0.42 + z],
            [0.28 + x * 1.5, FLOOR, FRONT + 0.42 + z * 1.6],
            [0.022, 0.018],
            Coat::Oak,
        ));
    }
    parts.extend(bind(small));
    parts.extend(lantern([0.05, HIGH + 0.02, FRONT + 0.02], 0.42, Some(2.4)));
    parts.extend(stood(hen(true), [0.75, FLOOR - 0.02, FRONT + 0.75], 70.0));
    parts.extend(stood(hen(false), [2.4, 0.0, FRONT - 0.95], -50.0));
    parts.extend(stood(hen(true), [1.95, 0.0, FRONT - 1.25], 100.0));
    // A shock of maize at the corner, pumpkins and flowers round it.
    let corner = [3.55, 0.0, FRONT - 0.85];
    parts.extend(shock_cord(corner, 1.9));
    let bed = shock(Garden::new(0x90B4).sides(4), corner, 1.9, 7).all([
        (Plant::Gourd(0.44), [2.98, 0.0, FRONT - 0.88], 0.0),
        (Plant::Gourd(0.34), [3.20, 0.0, FRONT - 1.32], 60.0),
        (Plant::Gourd(0.26), [2.78, 0.0, FRONT - 1.20], 120.0),
        (Plant::Sunflower(1.9), [-4.32, 0.0, -1.60], 90.0),
        (Plant::Sunflower(1.6), [-4.35, 0.0, 1.95], 80.0),
        (Plant::Sunflower(2.0), [-4.40, 0.0, 2.45], 90.0),
        (Plant::Tuft(0.65), [-4.30, 0.0, -0.45], 90.0),
        (Plant::Tuft(0.60), [-4.34, 0.0, 0.85], 60.0),
        (Plant::Wheat(0.80), [-4.36, 0.0, 0.25], 0.0),
        (Plant::Tuft(0.60), [-2.90, 0.0, -3.25], 0.0),
        (Plant::Tuft(0.55), [-1.50, 0.0, -3.22], 40.0),
        (Plant::Wheat(0.75), [-3.70, 0.0, -3.20], 0.0),
        (Plant::Tuft(0.55), [4.35, 0.0, 1.10], -80.0),
        (Plant::Hollyhock(1.5), [4.40, 0.0, 1.70], -90.0),
        (Plant::Hollyhock(1.3), [4.38, 0.0, 2.25], -90.0),
        (Plant::Wheat(0.85), [-1.80, 0.0, 3.35], 180.0),
        (Plant::Sunflower(1.8), [0.55, 0.0, 3.38], 180.0),
        (Plant::Tuft(0.60), [3.00, 0.0, 3.36], 180.0),
    ]);
    parts.push(bed.grown());
    parts.push(footing(8.1, 5.9, [0.0; 2], 5.0));
    let _ = INDIGO;
    nest(root, bind(parts))
}
