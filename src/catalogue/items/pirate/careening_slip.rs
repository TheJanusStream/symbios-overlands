//! Careening slip - a pirate secondary that can lead a settlement. A sloop
//! hove down on the beach: her mast is hauled over to two posts and a
//! windlass ashore, and her whole bottom lies open to the sea. Half of it
//! is scraped and painted white, half still wears its green copper; a
//! staging, a ladder and a kettle of pitch over a fire stand by.

use std::f32::consts::{FRAC_PI_2, TAU};

use crate::catalogue::items::fx::light::{Lamp, lit};
use crate::catalogue::items::util::{
    attach, blade, boss, carried, cushion, cut_round, drum, firm, footing, hoop, id_quat, limb,
    nest, planted, quat_mul, quat_x, quat_y, quat_z, slab, tipped, turns, worn,
};
use crate::catalogue::{CatalogueEntry, Footprint, SitePreference, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::cargo::{cask, crate_box, palm};
use super::coats::{BLUE, CREAM, Coat, Hue, OAK, RED, YELLOW};
use super::figures::{AT_REST, Mark, mermaid, parrot, starfish};
use super::hull::Hull;
use super::port::tuft;
use super::rig::{Awning, band, bound, coil, pulley, ring, rod, rope, spar};
use super::stern::bullseye;
use super::{PORT_BAND, fx};

pub struct CareeningSlip;

impl CatalogueEntry for CareeningSlip {
    fn slug(&self) -> &'static str {
        "careening_slip"
    }
    fn name(&self) -> &'static str {
        "Careening Slip"
    }
    fn description(&self) -> &'static str {
        "A sloop hove down on the beach by her mast, her bottom half painted, pitch boiling beside her."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    /// Leads a settlement of its theme as its landmark (#1783).
    fn leads(&self) -> bool {
        true
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Pirate]
    }
    fn prosperity_band(&self) -> ProsperityBand {
        PORT_BAND
    }
    fn site(&self) -> SitePreference {
        SitePreference::Shore
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 12.0,
            min_spawn_dist: 26.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The beach, flat on top, and how far it reaches.
const SAND: f32 = 0.36;
const BEACH: [f32; 2] = [10.8, 7.9];

/// Her lines.
const HULL: Hull = Hull {
    fore: 6.4,
    aft: 5.4,
    beam: 2.05,
    depth: 2.75,
    sheer: [0.95, 0.65],
    rocker: [0.70, 0.18],
    rake: 0.20,
    transom: 0.62,
    bilge: 1.50,
    strakes: 9,
    over: false,
};
/// How far she is hove over, her keel toward the sea; where she lies.
const HEEL: f32 = 0.92;
const LIES: f32 = -1.75;
/// The logs she is bedded on.
const LOG: f32 = 0.24;

/// A point of the upright sloop where the beach has it.
fn hove([x, y, z]: [f32; 3]) -> [f32; 3] {
    let (s, c) = HEEL.sin_cos();
    [x, lift() + y * c - z * s, LIES + y * s + z * c]
}

/// How high her keel's line lies for her bilge to rest on the logs.
fn lift() -> f32 {
    let (s, c) = HEEL.sin_cos();
    let lowest = (0..=20)
        .map(|k| {
            let [_, y, z] = HULL.skin(0.0, k as f32 / 20.0, 1.0);
            y * c - z * s
        })
        .fold(f32::MAX, f32::min);
    SAND + 1.6 * LOG + 0.10 - lowest
}

/// Everything that is fast to her, upright in her own frame.
fn sloop() -> Vec<Generator> {
    // Scraped and painted aft of the staging, coppered before it.
    const DONE: f32 = 0.05;
    const STRAKES: usize = 12;
    let copper = [Coat::Plain(Hue::Copper), Coat::Plain(Hue::Patina)];
    let white = [CREAM, Coat::Plain(Hue::Bone)];
    let blue = [BLUE, Coat::Plain(Hue::Sky)];
    let coats = |bottom: [Coat; 2]| {
        let mut coats = [bottom; STRAKES];
        coats[7..].fill(blue);
        coats[9] = [YELLOW; 2];
        coats
    };
    let mut parts = HULL.laid(STRAKES, [-1.0, DONE], &coats(white));
    parts.extend(HULL.laid(STRAKES, [DONE, 1.0], &coats(copper)));
    parts.extend(HULL.quarters(0.09, RED));
    parts.extend(HULL.wale(0.60, 0.090, [-1.0, 0.985], Coat::Gold));
    parts.extend(HULL.wale(1.0, 0.085, [-1.01, 0.99], RED));
    parts.push(HULL.keelson(0.15, 0.40, OAK));
    parts.extend(HULL.board(0.16, &[CREAM, CREAM, BLUE, RED, BLUE]));
    // Her hold, and the deck over it.
    parts.push(firm(cushion(
        [4.4, 0.95, 1.20],
        [0.8, 0.95],
        [10, 24],
        [-0.2, 1.25, 0.0],
        OAK,
    )));
    parts.push(cushion(
        [5.55, 0.16, 1.88],
        [0.3, 0.80],
        [8, 28],
        [0.20, HULL.depth - 0.36, 0.0],
        Coat::Lying(Hue::Sun, 0.17),
    ));
    let deck = HULL.depth - 0.20;
    parts.push(slab([1.7, 0.62, 1.55], [-3.1, deck + 0.28, 0.0], CREAM));
    parts.push(slab([1.9, 0.09, 1.75], [-3.1, deck + 0.62, 0.0], RED));
    parts.push(slab([1.1, 0.24, 1.0], [1.75, deck + 0.08, 0.0], OAK));
    for i in 0..4 {
        parts.push(slab(
            [0.10, 0.05, 0.92],
            [1.42 + 0.22 * i as f32, deck + 0.215, 0.0],
            Coat::Plain(Hue::Sun),
        ));
    }
    // Her name's place on the stern: two round windows and the rudder.
    for e in [-1.0, 1.0] {
        parts.extend(carried(
            bullseye([0.0; 3], 0.21, Coat::Gold),
            [-HULL.aft - 0.09, HULL.depth + 0.10, e * 0.62],
            quat_y(FRAC_PI_2),
            1.0,
        ));
    }
    parts.push(slab(
        [0.62, 2.55, 0.12],
        [-HULL.aft - 0.36, 1.45, 0.0],
        CREAM,
    ));
    parts.push(rod(
        [-HULL.aft - 0.36, 2.70, 0.0],
        [-HULL.aft + 1.25, 3.60, 0.0],
        0.045,
        OAK,
    ));
    // The bowsprit, and the mermaid under it.
    let [x, y, _] = HULL.skin(1.0, 1.0, 1.0);
    parts.push(spar(
        [x - 1.4, y - 0.25, 0.0],
        [x + 2.05, y + 0.72, 0.0],
        [0.13, 0.07],
        OAK,
    ));
    parts.extend(mermaid(
        Mark {
            at: [x + 0.06, y - 1.62, 0.0],
            turn: quat_mul(quat_z(-0.38), quat_y(-FRAC_PI_2)),
            size: 0.92,
        },
        [AT_REST, AT_REST],
        YELLOW,
    ));
    // Her mast, struck to its lower half, with its bands.
    parts.push(spar(
        [0.9, 1.2, 0.0],
        [0.9, MASTHEAD, 0.0],
        [0.19, 0.13],
        Coat::Plain(Hue::Oak),
    ));
    for y in [3.6, 5.0, 6.4, 7.8] {
        parts.push(band([0.9, y, 0.0], 0.30, 0.200 - 0.0070 * (y - 1.2), CREAM));
    }
    for e in [-1.0, 1.0] {
        for t in [0.02_f32, 0.12, 0.22] {
            let [x, y, z] = HULL.skin(t, 1.0, e);
            parts.push(rope([x, y, z], [0.9, MASTHEAD - 0.25, e * 0.06], 0.022));
        }
    }
    parts
}

const MASTHEAD: f32 = 9.0;

/// The posts ashore, the tackles from her masthead, and a windlass.
fn purchase() -> Vec<Generator> {
    let head = hove([0.9, MASTHEAD - 0.3, 0.0]);
    let mut parts = Vec::new();
    for e in [-1.0, 1.0] {
        let foot = [0.9 + e * 2.3, SAND - 0.4, 6.35];
        parts.push(firm(spar(
            foot,
            [foot[0], 2.15, foot[2] + 0.25],
            [0.24, 0.20],
            OAK,
        )));
        parts.push(boss(
            [0.23, 0.12, 0.23],
            [7, 14],
            [foot[0], 2.18, foot[2] + 0.25],
            RED,
        ));
        let low = [foot[0], 1.55, foot[2] - 0.05];
        for d in [-0.07, 0.07] {
            parts.push(rope(
                [head[0], head[1] + d, head[2]],
                [low[0] + d, low[1], low[2]],
                0.026,
            ));
        }
        let at = |t: f32| [0, 1, 2].map(|k| low[k] + (head[k] - low[k]) * t);
        parts.extend(pulley(at(0.16), 0.46));
        parts.extend(pulley(at(0.88), 0.46));
        for i in 0..3 {
            parts.push(ring(
                [foot[0], 1.42 + 0.080 * i as f32, foot[2] + 0.14],
                0.275 - 0.008 * (i % 2) as f32,
                0.066,
                Coat::Rope,
            ));
        }
    }
    // The windlass the falls come down to.
    let mid = [0.9, SAND + 0.72, 6.7];
    parts.push(rod(
        [mid[0] - 1.05, mid[1], mid[2]],
        [mid[0] + 1.05, mid[1], mid[2]],
        0.17,
        CREAM,
    ));
    for e in [-1.0, 1.0] {
        parts.push(firm(worn(
            [0.16, 1.15, 0.50],
            0.03,
            [mid[0] + e * 1.12, SAND + 0.52, mid[2]],
            RED,
        )));
        for k in 0..2 {
            let turn = 0.5 + FRAC_PI_2 * k as f32;
            let (s, c) = turn.sin_cos();
            let x = mid[0] + e * 0.72;
            parts.push(rod(
                [x, mid[1] - 0.72 * s, mid[2] - 0.72 * c],
                [x, mid[1] + 0.72 * s, mid[2] + 0.72 * c],
                0.035,
                Coat::Plain(Hue::Sun),
            ));
        }
        for i in 0..3 {
            let at = [mid[0] + e * (0.22 + 0.062 * i as f32), mid[1], mid[2]];
            let turn = drum(0.215 - 0.006 * (i % 2) as f32, 0.050, 16, at, Coat::Rope);
            parts.push(tipped(turn, quat_z(FRAC_PI_2)));
        }
    }
    parts
}

/// The staging along her bottom, a ladder, what the painters left on it.
fn staging() -> Vec<Generator> {
    let z = -4.55;
    let y = SAND + 1.02;
    let mut parts = vec![firm(slab(
        [5.2, 0.09, 0.62],
        [-2.2, y, z],
        Coat::Lying(Hue::Sun, 0.20),
    ))];
    for x in [-4.4, -2.2, 0.0] {
        for e in [-1.0, 1.0] {
            parts.push(rod(
                [x + e * 0.32, SAND - 0.15, z - 0.24],
                [x - e * 0.06, y - 0.03, z - 0.18],
                0.045,
                OAK,
            ));
            parts.push(rod(
                [x + e * 0.32, SAND - 0.15, z + 0.24],
                [x - e * 0.06, y - 0.03, z + 0.18],
                0.045,
                OAK,
            ));
        }
        parts.push(rod(
            [x, y - 0.09, z - 0.30],
            [x, y - 0.09, z + 0.30],
            0.050,
            OAK,
        ));
    }
    // Buckets of white, and a long brush against her side.
    for (x, coat) in [
        (-3.6, Coat::Upright(Hue::Teal, 0.08)),
        (-1.2, Coat::Upright(Hue::Red, 0.08)),
    ] {
        parts.push(cut_round(
            &[
                (0.0, 0.0),
                (0.14, 0.0),
                (0.175, 0.28),
                (0.15, 0.28),
                (0.14, 0.25),
                (0.0, 0.25),
            ],
            14,
            [x, y + 0.04, z],
            coat,
        ));
        parts.push(drum(0.145, 0.03, 14, [x, y + 0.29, z], CREAM));
    }
    let top = hove([-1.8, 0.35, -1.05]);
    parts.push(rod(
        [-2.05, y + 0.05, z - 0.05],
        [top[0], top[1], top[2] - 0.18],
        0.028,
        OAK,
    ));
    parts.push(slab(
        [0.34, 0.11, 0.13],
        [top[0], top[1], top[2] - 0.14],
        CREAM,
    ));
    // The ladder up to her rail, seaward.
    let foot = [3.3, SAND - 0.05, -4.9];
    let head = [3.3, 3.55, -3.25];
    for e in [-0.26, 0.26] {
        parts.push(rod(
            [foot[0] + e, foot[1], foot[2]],
            [head[0] + e, head[1], head[2]],
            0.038,
            Coat::Plain(Hue::Sun),
        ));
    }
    for i in 0..9 {
        let t = (i as f32 + 0.8) / 9.5;
        let [y, z] = [1, 2].map(|k| foot[k] + (head[k] - foot[k]) * t);
        parts.push(rod(
            [foot[0] - 0.27, y, z],
            [foot[0] + 0.27, y, z],
            0.026,
            OAK,
        ));
    }
    parts
}

/// The kettle of pitch on its tripod over a driftwood fire.
fn fire([x, y, z]: [f32; 3]) -> Vec<Generator> {
    let mut parts = Vec::new();
    for (i, turn) in turns(8) {
        let (s, c) = turn.sin_cos();
        let r = 0.19 + 0.03 * (i % 3) as f32;
        parts.push(boss(
            [r, 0.75 * r, r],
            [7, 10],
            [x + 0.68 * c, y + 0.05, z + 0.68 * s],
            Coat::Coral,
        ));
    }
    parts.push(lit(
        boss([0.34, 0.20, 0.34], [8, 14], [x, y + 0.12, z], Coat::Amber),
        Lamp::Fire { over: 0.3 },
    ));
    for i in 0..5 {
        let turn = TAU * i as f32 / 5.0 + 0.3;
        let (s, c) = turn.sin_cos();
        parts.push(rod(
            [x + 0.50 * c, y + 0.04, z + 0.50 * s],
            [x - 0.10 * c, y + 0.32, z - 0.10 * s],
            0.055,
            OAK,
        ));
        let run = [
            [0.0, 0.0, 0.05],
            [0.10, 0.22, 0.06],
            [0.05, 0.46, 0.035],
            [0.09, 0.66, 0.004],
        ];
        parts.push(planted(
            blade(turn, &run, 2.0, [6, 2], Coat::Amber.into()),
            [x + 0.12 * c, y + 0.12, z + 0.12 * s],
            id_quat(),
        ));
    }
    for (_, turn) in turns(3) {
        let (s, c) = (turn + 0.4).sin_cos();
        parts.push(rod(
            [x + 0.95 * c, y - 0.05, z + 0.95 * s],
            [x - 0.06 * c, y + 2.05, z - 0.06 * s],
            0.045,
            Coat::Iron,
        ));
    }
    parts.push(rod([x, y + 1.96, z], [x, y + 1.28, z], 0.016, Coat::Iron));
    parts.push(cut_round(
        &[
            (0.0, 0.0),
            (0.26, 0.03),
            (0.40, 0.20),
            (0.42, 0.40),
            (0.36, 0.54),
            (0.42, 0.60),
            (0.37, 0.60),
            (0.32, 0.50),
            (0.0, 0.48),
        ],
        18,
        [x, y + 0.78, z],
        Coat::Iron,
    ));
    parts.push(hoop([0.37, 0.018], [6, 18], [x, y + 1.36, z], Coat::Iron));
    parts
}

fn build_tree() -> Generator {
    let root = firm(cushion(
        [BEACH[0], SAND, BEACH[1]],
        [0.35, 0.72],
        [10, 36],
        [0.0; 3],
        Coat::Sand,
    ));
    let mut parts = carried(sloop(), [0.0, lift(), LIES], quat_x(HEEL), 1.0);
    // The logs under her, and shores against her lee side.
    for x in [-3.9, -1.3, 1.3, 3.9] {
        parts.push(firm(limb(
            &[
                [x, SAND + 0.5 * LOG, -4.0, LOG],
                [x, SAND + 0.5 * LOG, 1.9, LOG * 0.92],
            ],
            [10, 2],
            OAK,
        )));
    }
    for x in [-2.9, -0.6, 2.6] {
        let [_, y, z] = hove([x, HULL.depth * 0.93, 1.95]);
        parts.push(rod([x, y, z], [x + 0.1, SAND - 0.15, z + 1.45], 0.085, OAK));
    }
    parts.extend(purchase());
    parts.extend(staging());
    let hearth = [6.6, SAND, -3.9];
    parts.extend(fire(hearth));
    // The carpenters' shade: a sail between spars, planks on trestles.
    let shade = [-7.1, 0.0, 3.9];
    for (dx, dz, y) in [
        (-1.5, 1.35, 2.75),
        (1.5, 1.35, 2.75),
        (-1.5, -1.35, 2.25),
        (1.5, -1.35, 2.25),
    ] {
        parts.push(firm(spar(
            [shade[0] + dx, SAND - 0.3, shade[2] + dz],
            [shade[0] + dx, y + 0.12, shade[2] + dz],
            [0.075, 0.055],
            OAK,
        )));
    }
    parts.extend(
        Awning {
            at: [shade[0], 2.86, shade[2] + 1.55],
            wide: 3.6,
            out: 3.1,
            fall: 0.50,
            skirt: 0.28,
            cloths: 8,
        }
        .of(0.0, [BLUE, CREAM]),
    );
    parts.push(firm(slab(
        [2.4, 0.09, 0.75],
        [shade[0], SAND + 0.78, shade[2] + 0.1],
        Coat::Lying(Hue::Sun, 0.18),
    )));
    for e in [-1.0, 1.0] {
        parts.push(slab(
            [0.12, 0.76, 0.60],
            [shade[0] + e * 0.85, SAND + 0.37, shade[2] + 0.1],
            OAK,
        ));
    }
    parts.extend(crate_box(
        [-8.7, SAND - 0.02, 2.5],
        [1.0, 0.78, 0.8],
        0.3,
        Hue::Sun,
    ));
    for (x, z, hue) in [
        (5.0, -4.6, Hue::Red),
        (5.45, -5.35, Hue::Sun),
        (8.1, -3.0, Hue::Sun),
    ] {
        parts.extend(cask([x, SAND - 0.03, z], [0.36, 0.88], hue, Coat::Iron));
    }
    parts.extend(coil([3.2, SAND - 0.02, 5.4], 0.42, 4));
    // Her upper spars, laid on the sand.
    for (dz, coat) in [(0.0, OAK), (0.42, Coat::Plain(Hue::Red))] {
        parts.push(spar(
            [4.1, SAND + 0.10, 4.1 + dz],
            [9.0, SAND + 0.10, 3.3 + dz],
            [0.12, 0.07],
            coat,
        ));
    }
    parts.extend(palm([8.3, SAND - 0.1, 4.9], 7.2, [-1.3, -0.6]));
    parts.extend(palm([-9.0, SAND - 0.1, 0.6], 5.6, [0.7, -0.9]));
    for (x, z, h) in [
        (-9.2, -2.6, 0.6),
        (9.3, 0.4, 0.6),
        (-5.0, 6.6, 0.55),
        (7.6, 6.0, 0.6),
        (-7.9, 5.3, 0.6),
    ] {
        parts.extend(tuft([x, SAND - 0.06, z], h, 8));
    }
    parts.extend(starfish([-6.6, SAND - 0.01, -5.4], 0.24, 0.3));
    let perch = hove([-3.1, HULL.depth + 0.5, -0.9]);
    parts.extend(parrot(
        Mark::yawed([perch[0], perch[1] + 0.02, perch[2]], 0.3, 1.0),
        false,
    ));
    let mut root = nest(root, bound(parts));
    attach(&mut root, footing(13.2, 9.6, [0.0, 1.0], 12.0));
    attach(
        &mut root,
        fx::hearth_smoke([hearth[0], SAND + 1.5, hearth[2]], 0xA0_11),
    );
    root.audio = fx::rigging_creak();
    root
}
