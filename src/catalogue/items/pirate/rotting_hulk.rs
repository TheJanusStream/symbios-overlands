//! Rotting hulk - the poor pirate landmark. A ship that broke her back on
//! the beach and was moved into: the lamps are lit in her old stern cabin,
//! a patched sail roofs her deck, a stove pipe smokes and the washing hangs
//! out between her ribs. Her paint has faded and her gilding is brown, but
//! the sun on her stern still smiles.

use std::f32::consts::{FRAC_PI_2, PI};

use crate::catalogue::items::util::{
    attach, blade, carried, cushion, firm, footing, id_quat, jitter, limb, nest, planted, plus,
    quat_mul, quat_x, quat_y, quat_z, slab, tipped, turned,
};
use crate::catalogue::{CatalogueEntry, Footprint, SitePreference, StructureRole};
use crate::pds::{Fp4, Generator};
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::cargo::{cask, crate_box, palm};
use super::coats::{CREAM, Coat, Hue, OAK};
use super::figures::{Mark, parrot, scroll, starfish};
use super::hull::Hull;
use super::port::{pot, tuft};
use super::rig::{Awning, banner, bound, bracket, hanging_lantern, rod, rope, sag, spar, swinging};
use super::stern::{Dress, Stern};
use super::{PORT_POOR, fx};

pub struct RottingHulk;

impl CatalogueEntry for RottingHulk {
    fn slug(&self) -> &'static str {
        "rotting_hulk"
    }
    fn name(&self) -> &'static str {
        "Rotting Hulk"
    }
    fn description(&self) -> &'static str {
        "A ship broken on the beach and lived in: lamps in her stern, a patched sail for a roof, washing out."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Landmark
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Pirate]
    }
    fn prosperity_band(&self) -> ProsperityBand {
        PORT_POOR
    }
    fn site(&self) -> SitePreference {
        SitePreference::Shore
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 13.0,
            min_spawn_dist: 30.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

const SAND: f32 = 0.36;
/// Her lines while she was whole. Her stern is to the front.
const HULL: Hull = Hull {
    fore: 8.2,
    aft: 6.5,
    beam: 2.85,
    depth: 4.3,
    sheer: [1.30, 1.10],
    rocker: [1.00, 0.35],
    rake: 0.20,
    transom: 0.76,
    bilge: 1.75,
    strakes: 12,
    over: false,
};
/// How deep her keel lies under the sand's top.
const DEEP: f32 = 1.0;
/// Her deck over her keel.
const DECK: f32 = 3.55;

/// The ribs that stand where she broke: where along her, and how much of
/// each is left on either side.
const RIBS: [f32; 4] = [0.06, 0.17, 0.28, 0.39];
const STANDING: [[f32; 2]; 4] = [[0.97, 0.72], [0.84, 0.78], [0.96, 1.0], [1.0, 0.97]];

/// Years of weather over the same paint.
const WEATHERED: Dress = Dress {
    wall: Coat::Lying(Hue::OldBlue, 0.17),
    friezes: [Coat::Plain(Hue::OldRed), Coat::Plain(Hue::Grey)],
    gilt: Coat::OldGold,
    frame: Coat::Plain(Hue::Bone),
    dome: Coat::Plain(Hue::Copper),
    crown: Coat::Plain(Hue::OldRed),
    belly: Coat::Lying(Hue::Grey, 0.18),
};

/// The after half: where her keel line's middle lies, and how she leans.
fn after(parts: Vec<Generator>) -> Vec<Generator> {
    let turn = quat_mul(quat_z(0.055), quat_y(-FRAC_PI_2));
    carried(parts, [0.0, SAND - DEEP, 0.4], turn, 1.0)
}

/// The fore half has fallen away from it the other way.
fn fallen() -> ([f32; 3], Fp4) {
    let turn = quat_mul(
        quat_y(0.20),
        quat_mul(quat_z(-0.13), quat_mul(quat_x(-0.05), quat_y(-FRAC_PI_2))),
    );
    ([-0.35, SAND - DEEP - 0.35, 0.9], turn)
}

fn fore(parts: Vec<Generator>) -> Vec<Generator> {
    let (at, turn) = fallen();
    carried(parts, at, turn, 1.0)
}

/// Boards missing where the sea has had them.
fn gone(boards: Vec<Generator>, share: f32, salt: usize) -> Vec<Generator> {
    boards
        .into_iter()
        .enumerate()
        .filter(|(i, _)| jitter(*i, salt) > 2.0 * share - 1.0)
        .map(|(_, board)| board)
        .collect()
}

fn planking() -> Vec<Generator> {
    let grey = [Coat::Plain(Hue::Grey), Coat::Plain(Hue::Sun)];
    let blue = [Coat::Plain(Hue::OldBlue); 2];
    let red = [Coat::Plain(Hue::OldRed); 2];
    let coats = [
        grey, grey, grey, grey, grey, grey, grey, red, blue, blue, blue, red,
    ];
    let bone = Coat::Plain(Hue::Grey);
    // The half that is lived in is whole but for a board or two.
    let mut aft = HULL.laid(12, [-1.0, -0.02], &coats);
    aft = gone(aft, 0.02, 3);
    aft.extend(HULL.wale(0.60, 0.085, [-1.0, 0.03], Coat::OldGold));
    aft.extend(HULL.wale(1.0, 0.110, [-1.0, -0.03], Coat::Plain(Hue::OldRed)));
    aft.push(firm(cushion(
        [3.15, 1.75, 2.15],
        [0.35, 0.35],
        [8, 20],
        [-3.25, 1.75, 0.0],
        OAK,
    )));
    aft.push(firm(slab(
        [6.1, 0.16, 5.0],
        [-3.25, DECK, 0.0],
        Coat::Lying(Hue::Grey, 0.20),
    )));
    // The wall that shuts her hold where she broke, a door in it.
    aft.extend(HULL.bulkhead(-0.06, 0.14, 8, &[grey[0], grey[1], blue[0], grey[0]]));
    aft.push(slab(
        [0.10, 1.75, 0.95],
        [-0.29, 2.05, 0.35],
        Coat::Plain(Hue::Teal),
    ));
    for e in [-1.0, 1.0] {
        aft.push(slab(
            [0.16, 1.85, 0.12],
            [-0.29, 2.08, 0.35 + e * 0.52],
            CREAM,
        ));
    }
    let mut parts = after(aft);

    let mut bow = gone(HULL.laid(12, [0.46, 1.0], &coats), 0.14, 8);
    bow.extend(gone(
        HULL.laid(
            12,
            [0.24, 0.46],
            &[
                grey, grey, grey, grey, grey, grey, grey, grey, blue, blue, blue, blue,
            ],
        ),
        0.55,
        11,
    ));
    bow.push(HULL.keelson(0.20, 0.55, bone));
    let [x, y, _] = HULL.skin(1.0, 1.0, 1.0);
    bow.push(scroll(
        [x - 0.16, y + 0.86, 0.0],
        [0.40, 0.13],
        -0.9,
        1.25,
        Coat::OldGold,
    ));
    bow.extend(HULL.wale(1.0, 0.105, [0.52, 0.99], Coat::Plain(Hue::OldRed)));
    for (i, t) in RIBS.into_iter().enumerate() {
        for e in [-1.0, 1.0] {
            let high = STANDING[i][(e > 0.0) as usize];
            let rib = HULL.rib(t, high, e, 0.15, bone);
            bow.push(if i % 2 == 0 { firm(rib) } else { rib });
        }
    }
    parts.extend(fore(bow));
    parts
}

/// The old stern cabin, lit.
fn cabin() -> Vec<Generator> {
    let stern = Stern {
        at: [0.0, 2.05, 0.4 - HULL.aft - 0.20],
        half: 2.12,
        storey: 1.62,
        rows: 2,
        lights: 5,
        deep: 1.2,
        crown: 1.05,
        quarter: 0.62,
        dress: WEATHERED,
    };
    let mut parts = stern.build();
    // One pane was mended with a plank, the middle lantern is long gone.
    parts.push(slab(
        [0.62, 0.17, 0.05],
        [-0.86, 3.0, stern.at[2] + 0.02],
        OAK,
    ));
    parts.push(tipped(
        slab(
            [0.70, 0.13, 0.05],
            [0.92, 4.55, stern.at[2] - 0.24],
            Coat::Plain(Hue::Sun),
        ),
        quat_z(0.3),
    ));
    carried(parts, [0.0; 3], quat_z(0.055), 1.0)
}

/// What the people who live in her have put up.
fn household() -> Vec<Generator> {
    let deck = SAND - DEEP + DECK + 0.08;
    let mut parts = Vec::new();
    // The stump of the mizzen, and a sail over it for a roof.
    let mast = [-0.05, deck, -2.7];
    let top = [-0.45, deck + 4.6, -2.7];
    parts.push(firm(spar(mast, top, [0.21, 0.17], Coat::Plain(Hue::Oak))));
    let ridge = deck + 2.55;
    parts.push(spar(
        [-0.25, ridge, -5.0],
        [-0.25, ridge + 0.15, 0.5],
        [0.075, 0.060],
        OAK,
    ));
    for (e, coats) in [
        (1.0, [Coat::Plain(Hue::Bone), Coat::Plain(Hue::OldRed)]),
        (-1.0, [Coat::Plain(Hue::Bone), Coat::Plain(Hue::OldBlue)]),
    ] {
        parts.extend(
            Awning {
                at: [-0.25, ridge + 0.10, -2.2],
                wide: 4.9,
                out: 2.45,
                fall: 1.35,
                skirt: 0.16,
                cloths: 6,
            }
            .of(-e * FRAC_PI_2, coats),
        );
        for z in [-4.5, 0.1] {
            parts.push(rod(
                [-0.25 + e * 2.38, deck - 0.05, z],
                [-0.25 + e * 2.38, ridge - 1.20, z],
                0.050,
                OAK,
            ));
        }
        // Patches sewn on, each its own cloth.
        for (i, z) in [-3.4, -1.3].into_iter().enumerate() {
            let hue = [Hue::Teal, Hue::Yellow, Hue::Pink, Hue::OldRed][i + (e > 0.0) as usize * 2];
            parts.push(tipped(
                slab(
                    [0.62, 0.035, 0.55],
                    [-0.25 + e * 1.35, ridge - 0.70, z],
                    Coat::Plain(hue),
                ),
                quat_mul(quat_z(-e * 0.44), quat_y(0.25)),
            ));
        }
    }
    parts.push(rope(top, [-0.25, ridge + 0.2, -5.0], 0.022));
    // The stove's pipe, through the side and up.
    let pipe = [2.62, deck - 0.55, -3.9];
    parts.push(limb(
        &[
            [pipe[0] - 0.7, pipe[1], pipe[2], 0.115],
            [pipe[0], pipe[1] + 0.05, pipe[2], 0.115],
            [pipe[0] + 0.12, pipe[1] + 0.35, pipe[2], 0.115],
            [pipe[0] + 0.10, pipe[1] + 3.3, pipe[2], 0.110],
        ],
        [10, 3],
        Coat::Iron,
    ));
    parts.push(rod(
        [pipe[0] + 0.10, pipe[1] + 3.1, pipe[2]],
        [pipe[0] + 0.10, pipe[1] + 3.5, pipe[2]],
        0.03,
        Coat::Iron,
    ));
    parts.push(rod(
        [pipe[0] + 0.10, pipe[1] + 3.42, pipe[2]],
        [pipe[0] + 0.10, pipe[1] + 3.60, pipe[2]],
        0.20,
        Coat::Plain(Hue::OldRed),
    ));
    for y in [1.0, 2.2] {
        parts.push(rod(
            [pipe[0] - 0.35, pipe[1] + y, pipe[2]],
            [pipe[0] + 0.12, pipe[1] + y, pipe[2]],
            0.025,
            Coat::Iron,
        ));
    }
    parts
}

/// Where the pipe ends, for its smoke.
const PIPE: [f32; 3] = [2.72, SAND - DEEP + DECK + 3.2, -3.9];

/// A ladder up her side to a gap in the rail, a lamp beside it.
fn way_up() -> Vec<Generator> {
    let deck = SAND - DEEP + DECK;
    let foot = [-4.25, SAND - 0.10, -1.0];
    let head = [-2.62, deck + 1.15, -1.0];
    let mut parts = Vec::new();
    for e in [-0.27, 0.27] {
        parts.push(rod(
            [foot[0], foot[1], foot[2] + e],
            [head[0], head[1], head[2] + e],
            0.045,
            Coat::Plain(Hue::Sun),
        ));
    }
    for i in 0..9 {
        let t = (i as f32 + 0.6) / 9.5;
        let [x, y] = [0, 1].map(|k| foot[k] + (head[k] - foot[k]) * t);
        parts.push(rod(
            [x, y, foot[2] - 0.29],
            [x, y, foot[2] + 0.29],
            0.030,
            OAK,
        ));
    }
    let (iron, end) = bracket([0.0; 3], 0.50);
    let mut lamp = iron;
    lamp.extend(hanging_lantern(end, 0.52, 0.05, Some(2.4)));
    parts.extend(carried(
        lamp,
        [-2.72, deck - 0.05, -2.3],
        quat_y(FRAC_PI_2),
        1.0,
    ));
    parts
}

/// The washing, from her mast's stump to a rib of the fore part.
fn washing() -> (Vec<Generator>, Generator) {
    let from = [-0.38, SAND - DEEP + DECK + 3.6, -2.5];
    let to = [-1.55, 4.35, 4.45];
    let at = |t: f32| {
        let [x, y, z] = [0, 1, 2].map(|k| from[k] + (to[k] - from[k]) * t);
        [x, y - 0.75 * 4.0 * t * (1.0 - t), z]
    };
    let line = sag(from, to, 0.75, 0.018);
    // The wash sways about the line's own middle, as one.
    let mid = at(0.62);
    let mut rail = rod([0.0, 0.0, -0.05], [0.0, 0.0, 0.05], 0.022, OAK);
    rail.transform.translation = crate::pds::Fp3(mid);
    rail.transform.rotation = id_quat();
    let mut hung = Vec::new();
    for (i, t) in [0.46_f32, 0.54, 0.62, 0.70, 0.78].into_iter().enumerate() {
        let hue = [Hue::Cream, Hue::OldRed, Hue::Yellow, Hue::Teal, Hue::Pink][i];
        let [wide, long] = [
            [0.62, 0.95],
            [0.50, 0.70],
            [0.72, 1.05],
            [0.46, 0.80],
            [0.60, 0.62],
        ][i];
        let spot = at(t);
        let cloth = banner([0.0; 3], [wide, long], Coat::Plain(hue));
        hung.extend(carried(vec![cloth], spot, quat_y(FRAC_PI_2 + 0.16), 1.0));
    }
    let wash = swinging(rail, hung, 7.0);
    (vec![line], wash)
}

fn build_tree() -> Generator {
    let root = firm(cushion(
        [5.7, SAND, 10.6],
        [0.35, 0.80],
        [10, 34],
        [0.0, 0.0, 0.6],
        Coat::Sand,
    ));
    let mut parts = planking();
    parts.extend(cabin());
    parts.extend(household());
    parts.extend(way_up());
    let (line, wash) = washing();
    parts.extend(line);
    // Sand drifted against her, and into her where she broke.
    for (x, z, size) in [
        (2.2, -1.5, [1.5, 0.75, 3.4]),
        (-2.3, 4.6, [1.4, 0.62, 2.8]),
        (0.3, 2.2, [2.2, 0.50, 1.6]),
    ] {
        parts.push(firm(cushion(
            size,
            [0.9, 1.0],
            [9, 20],
            [x, SAND - 0.12, z],
            Coat::Sand,
        )));
    }
    // Shores that keep her from rolling over.
    for (x, z) in [(3.0, -5.0), (3.05, -0.4)] {
        parts.push(rod(
            [x - 0.35, 2.75, z],
            [x + 1.15, SAND - 0.2, z + 0.1],
            0.10,
            OAK,
        ));
    }
    // The yard before her: a table, barrels, a garden in tubs.
    parts.extend(cask(
        [-3.6, SAND - 0.03, -4.4],
        [0.38, 0.92],
        Hue::Sun,
        Coat::Iron,
    ));
    parts.extend(cask(
        [-3.05, SAND - 0.03, -5.05],
        [0.36, 0.60],
        Hue::Teal,
        Coat::Iron,
    ));
    parts.extend(crate_box(
        [3.75, SAND - 0.04, -6.35],
        [1.05, 0.70, 0.80],
        0.35,
        Hue::Sun,
    ));
    parts.extend(pot([-2.35, SAND - 0.03, -6.6], 0.30));
    parts.extend(pot([2.55, SAND - 0.03, -6.95], 0.26));
    parts.extend(pot([-4.35, SAND - 0.03, -3.6], 0.24));
    // A hammock between two ribs.
    let run: Vec<[f32; 3]> = (0..6)
        .map(|k| {
            let t = k as f32 / 5.0;
            [2.1 * t, -0.62 * 4.0 * t * (1.0 - t), 0.022]
        })
        .collect();
    parts.push(planted(
        blade(
            PI * 0.5,
            &run,
            17.0,
            [8, 3],
            Coat::Plain(Hue::Yellow).into(),
        ),
        [1.75, 2.75, 1.55],
        id_quat(),
    ));
    let (at, turn) = fallen();
    for (rib, end) in [(0, 1.55), (3, 3.65)] {
        let high = HULL.skin(RIBS[rib], STANDING[rib][0] - 0.03, -1.0);
        parts.push(rope(plus(at, turned(turn, high)), [1.75, 2.75, end], 0.026));
    }
    parts.extend(palm([4.35, SAND - 0.1, 4.4], 6.2, [0.7, -0.7]));
    for (x, z, h) in [
        (-4.6, 2.2, 0.6),
        (4.7, -2.6, 0.55),
        (-3.4, 8.2, 0.55),
        (2.9, 8.6, 0.6),
        (-4.7, -1.9, 0.5),
    ] {
        parts.extend(tuft([x, SAND - 0.08, z], h, 7));
    }
    parts.extend(starfish([1.4, SAND - 0.02, -8.0], 0.20, 0.6));
    parts.extend(parrot(
        Mark::yawed([-0.45, SAND - DEEP + DECK + 4.76, -2.7], 0.3, 1.05),
        true,
    ));
    let mut parts = bound(parts);
    parts.push(wash);
    let mut root = nest(root, parts);
    attach(&mut root, footing(6.6, 12.5, [0.0, 0.6], 13.0));
    attach(&mut root, fx::hearth_smoke(PIPE, 0x60_1D));
    root.audio = fx::rigging_creak();
    root
}
