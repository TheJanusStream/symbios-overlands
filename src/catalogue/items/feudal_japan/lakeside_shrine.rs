//! Lakeside shrine - a Feudal-Japan lead at the water's edge (#972). One
//! comes by a boardwalk from the lake, through a vermilion gate, over raked
//! gravel between two stone lanterns, to a hall on posts under a deep roof
//! of cypress bark; a wisteria trellis shades the court's one side, a pine
//! leans out on the other.
//!
//! The settlement turns a shore building's front to the water, so the gate,
//! the boardwalk and the hall's front look to -Z; the gate stands on the
//! court, within the footing, not in the water.

use std::f32::consts::{FRAC_PI_2, PI};

use crate::catalogue::items::util::{
    attach, bind, boss, cut_round, drum, firm, footing, limb, nest, slab,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::coats::Coat;
use super::fx;
use super::garden::{Tree, crane, head, racemes, rock, stepping_stone, stone_lantern};
use super::joinery::{
    SIDES, around, bracket, column, onion, railing_ring, screen, set, straw_rope, tassel,
    timber_frame,
};
use super::roofs::{Crest, Ends, Roof, Skin, bar};
use super::torii_gate::gate;

/// Spacing circle the settlement keeps round the shrine.
const CLEARANCE: f32 = 12.5;

/// The court: its half extent on X, its back edge and front edge on Z,
/// and the top of its gravel.
const COURT_X: f32 = 8.6;
const COURT_BACK: f32 = 8.8;
const COURT_FRONT: f32 = -8.0;
const COURT_TOP: f32 = 0.3;

/// The hall: its middle on Z, half its walls' width and depth, its floor and
/// its walls' heads; half its veranda.
const HALL_Z: f32 = 2.6;
const HALF: [f32; 2] = [4.2, 3.0];
const FLOOR: f32 = 1.35;
const HEAD: f32 = 4.60;
const PORCH: [f32; 2] = [5.7, 4.5];

/// The gate's place on Z.
const GATE_Z: f32 = -6.7;

/// The boardwalk: half its width, its far end and its deck's top.
const WALK_HALF: f32 = 1.2;
const WALK_END: f32 = -12.0;
const WALK_TOP: f32 = 0.44;

pub struct LakesideShrine;

impl CatalogueEntry for LakesideShrine {
    fn slug(&self) -> &'static str {
        "lakeside_shrine"
    }
    fn name(&self) -> &'static str {
        "Lakeside Shrine"
    }
    fn description(&self) -> &'static str {
        "Vermilion hall under a deep bark roof, its gate at the water, wisteria and a pine over the court."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    /// Leads a settlement of its theme as its landmark (#1783).
    fn leads(&self) -> bool {
        true
    }
    /// A shrine to the lake's kami stands at its edge.
    fn site(&self) -> crate::catalogue::SitePreference {
        crate::catalogue::SitePreference::Shore
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::FeudalJapan]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::FEUDAL_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: CLEARANCE,
            min_spawn_dist: 36.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The hall on its posts, its middle over the origin.
fn hall() -> Vec<Generator> {
    let [w, d] = HALF;
    let [pw, pd] = PORCH;
    let red = Coat::Vermilion;
    let mut parts = Vec::new();
    let mut plain = Vec::new();
    // The veranda's floor on its posts, white plaster mounds under it.
    parts.push(firm(slab(
        [2.0 * pw, 0.13, 2.0 * pd],
        [0.0, FLOOR - 0.065, 0.0],
        Coat::Hinoki(0.20),
    )));
    parts.push(firm(slab(
        [2.0 * w + 0.4, FLOOR - 0.2, 2.0 * d + 0.4],
        [0.0, FLOOR / 2.0, 0.0],
        Coat::White,
    )));
    for (turn, across) in SIDES {
        let [sw, sd] = if across { [pd, pw] } else { [pw, pd] };
        let count = if across { 4 } else { 5 };
        for i in 0..count {
            let x = (sw - 0.22) * (2.0 * i as f32 / count as f32 - 1.0);
            let at = around(turn, [x, FLOOR / 2.0 + 0.08, -sd + 0.22]);
            plain.push(slab([0.21, FLOOR - 0.2, 0.21], at, red));
            plain.push(slab(
                [0.36, 0.12, 0.36],
                [at[0], COURT_TOP + 0.02, at[2]],
                Coat::Stone,
            ));
        }
        let hair = if across { 0.004 } else { 0.0 };
        for (y, thick, coat) in [(FLOOR - 0.106, 0.20, red), (FLOOR - 0.62, 0.13, red)] {
            plain.push(bar(
                around(turn, [-sw - 0.04, y + hair, -sd + 0.02]),
                around(turn, [sw + 0.04, y + hair, -sd + 0.02]),
                [0.10, thick],
                coat,
            ));
        }
    }
    let railing = railing_ring([pw - 0.16, pd - 0.16], FLOOR, 0.72, Some(3.1), red);
    plain.extend(railing);
    // White walls between vermilion posts.
    let high = HEAD + 0.12 - FLOOR;
    parts.push(firm(slab(
        [2.0 * w, high, 2.0 * d],
        [0.0, FLOOR + high / 2.0, 0.0],
        Coat::Plaster,
    )));
    plain.extend(timber_frame(
        HALF,
        [FLOOR, HEAD + 0.05],
        [6, 4],
        &[FLOOR + 0.10, 3.66, HEAD - 0.52],
        0.20,
        red,
    ));
    for x in [-3.36, -1.68, 1.68, 3.36] {
        plain.extend(set(
            screen([1.46, 2.08], 1, [5, 7], Coat::Lattice),
            [x, FLOOR + 0.18, -d - 0.028],
            0.0,
        ));
    }
    // The doors in the middle, red, gilt at their hinges, a mirror between.
    plain.push(slab(
        [1.46, 2.10, 0.05],
        [0.0, FLOOR + 1.22, -d - 0.025],
        Coat::DeepRed,
    ));
    plain.push(slab(
        [0.05, 2.10, 0.09],
        [0.0, FLOOR + 1.22, -d - 0.03],
        Coat::Black,
    ));
    for e in [-1.0, 1.0] {
        for y in [0.42, 1.22, 2.02] {
            plain.push(slab(
                [0.40, 0.07, 0.08],
                [e * 0.50, FLOOR + y, -d - 0.028],
                Coat::Gold,
            ));
        }
    }
    for e in [-1.0, 1.0] {
        for z in [-1.0, 1.0] {
            plain.extend(set(
                screen([1.7, 1.15], 1, [6, 4], Coat::Lattice),
                [e * (w + 0.02), 2.35, z * 1.0],
                -e * FRAC_PI_2,
            ));
        }
    }
    for x in [-2.52, 0.0, 2.52] {
        plain.extend(set(
            screen([1.4, 1.15], 1, [5, 4], Coat::Lattice),
            [x, 2.35, d + 0.02],
            PI,
        ));
    }
    // Brackets on every post, front and back and sides.
    let one = bind(bracket(0.66, red, Coat::White));
    for (turn, across) in SIDES {
        let ([sw, sd], count) = if across { ([d, w], 4) } else { ([w, d], 6) };
        for i in 0..count {
            let x = sw * (2.0 * i as f32 / (count - 1) as f32 - 1.0);
            let y = HEAD - 0.50 + if across { 0.004 } else { 0.0 };
            plain.extend(set(one.clone(), around(turn, [x, y, -sd - 0.04]), turn));
        }
    }
    parts.extend(bind(plain));
    // A straw rope over the doors, the bell and its cloth cord, the box for
    // coins.
    parts.extend(straw_rope(
        [-1.62, 3.42, -d - 0.42],
        [1.62, 3.42, -d - 0.42],
        [0.16, 0.135],
        4,
    ));
    for x in [-0.9, 0.9] {
        parts.push(tassel([x, 3.18, -d - 0.42], 0.40));
    }
    // What the rope and the bell hang from.
    let mut hooks = vec![bar(
        [0.0, 3.40, -d - 0.86],
        [0.0, 3.40, -d - 0.02],
        [0.07, 0.07],
        Coat::Black,
    )];
    for x in [-1.60, 1.60] {
        hooks.push(bar(
            [x, 3.44, -d - 0.46],
            [x, 3.44, -d - 0.02],
            [0.07, 0.07],
            Coat::Black,
        ));
    }
    parts.extend(bind(hooks));
    parts.push(boss(
        [0.17, 0.16, 0.17],
        [8, 14],
        [0.0, 3.30, -d - 0.86],
        Coat::Gold,
    ));
    parts.push(limb(
        &[
            [0.0, 3.20, -d - 0.86, 0.035],
            [0.02, 2.6, -d - 0.85, 0.050],
            [-0.01, 1.95, -d - 0.87, 0.055],
            [0.0, 1.80, -d - 0.86, 0.085],
        ],
        [8, 3],
        Coat::Madder,
    ));
    parts.push(limb(
        &[[0.0, 3.42, -d - 0.86, 0.02], [0.0, 3.86, -d - 0.60, 0.02]],
        [5, 2],
        Coat::Cord,
    ));
    parts.push(firm(slab(
        [1.36, 0.50, 0.58],
        [0.0, FLOOR + 0.27, -d - 0.92],
        Coat::Silver(0.14),
    )));
    let mut slats = vec![
        slab(
            [1.46, 0.07, 0.68],
            [0.0, FLOOR + 0.52, -d - 0.92],
            Coat::CedarPlain,
        ),
        slab(
            [1.42, 0.08, 0.64],
            [0.0, FLOOR + 0.04, -d - 0.92],
            Coat::CedarPlain,
        ),
    ];
    for i in 0..9 {
        slats.push(slab(
            [0.07, 0.06, 0.60],
            [0.15 * (i as f32 - 4.0), FLOOR + 0.57, -d - 0.92],
            Coat::SilverPlain,
        ));
    }
    for e in [-1.0, 1.0] {
        slats.push(slab(
            [0.09, 0.44, 0.03],
            [e * 0.60, FLOOR + 0.28, -d - 1.222],
            Coat::Gold,
        ));
    }
    parts.extend(bind(slats));
    parts.push(
        Roof {
            straight: 0.50,
            lift: 0.80,
            reach: 3.9,
            skin: Skin::Bark,
            frame: Coat::Vermilion,
            crest: Crest::Finials,
            ..Roof::tiled([6.75, 5.5], 3.5, Ends::Gablet(2.55, 0.70), 2.30)
        }
        .on([0.0, HEAD, 0.0]),
    );
    parts
}

/// A trellis of wisteria over a bench with a red cloth, its middle at the
/// origin.
fn trellis() -> Vec<Generator> {
    let top = 2.62;
    let mut plain = Vec::new();
    let mut parts = Vec::new();
    for (x, z) in [(-1.35, -1.75), (1.35, -1.75), (1.35, 1.75), (-1.35, 1.75)] {
        parts.push(column(
            [x, z],
            [COURT_TOP - 0.1, top],
            0.085,
            Coat::SilverPlain,
        ));
    }
    for x in [-1.35, 1.35] {
        plain.push(bar(
            [x, top, -2.25],
            [x, top, 2.25],
            [0.11, 0.13],
            Coat::SilverPlain,
        ));
    }
    for i in 0..7 {
        let z = -2.1 + 0.7 * i as f32;
        plain.push(bar(
            [-1.85, top + 0.09, z],
            [1.85, top + 0.09, z],
            [0.06, 0.06],
            Coat::OldBamboo,
        ));
    }
    for i in 0..5 {
        let x = -1.6 + 0.8 * i as f32;
        plain.push(bar(
            [x, top + 0.14, -2.35],
            [x, top + 0.14, 2.35],
            [0.05, 0.05],
            Coat::OldBamboo,
        ));
    }
    // The bench.
    parts.push(firm(slab(
        [1.5, 0.09, 0.95],
        [0.0, COURT_TOP + 0.42, 0.1],
        Coat::Madder,
    )));
    for e in [-1.0, 1.0] {
        plain.push(slab(
            [0.09, 0.42, 0.85],
            [e * 0.62, COURT_TOP + 0.19, 0.1],
            Coat::CedarPlain,
        ));
    }
    // The vine: two old stems wound up the posts, leaves over the grid.
    for (x, z, s) in [(-1.35_f32, 1.75_f32, 1.0_f32), (1.35, -1.75, -1.0)] {
        parts.push(limb(
            &[
                [x - 0.26 * s, COURT_TOP - 0.08, z + 0.10, 0.095],
                [x + 0.10, 0.95, z - 0.13, 0.070],
                [x + 0.05, 1.55, z + 0.14, 0.060],
                [x - 0.12, 2.10, z - 0.05, 0.050],
                [x + 0.10 * s, 2.72, z - 0.1 * s, 0.045],
                [x + 0.9 * s, 2.85, z - 0.9 * s, 0.022],
            ],
            [8, 3],
            Coat::Bark,
        ));
    }
    for (k, (x, z, wide)) in [(-0.65, -1.35, 2.1), (0.70, 0.05, 2.3), (-0.55, 1.45, 2.2)]
        .into_iter()
        .enumerate()
    {
        let coat = if k % 2 == 0 {
            Coat::LeafLight
        } else {
            Coat::Leaf
        };
        parts.push(head(
            [x, top + 0.22 + 0.012 * k as f32, z],
            [wide, 0.17],
            40 + k,
            coat,
        ));
    }
    let mut spots = Vec::new();
    for i in 0..6 {
        for j in 0..4 {
            let hair = crate::catalogue::items::util::jitter(i * 4 + j, 71);
            // From the long canes, one row on the odd ones' places.
            let x = -1.6 + 0.8 * (j + i % 2) as f32 + 0.03 * hair;
            let z = -2.0
                + 0.80 * i as f32
                + 0.12 * crate::catalogue::items::util::jitter(i * 4 + j, 72);
            spots.push([x, top + 0.14, z, 0.72 + 0.30 * hair]);
        }
    }
    parts.extend(bind(plain));
    parts.extend(racemes(&spots));
    parts
}

/// The boardwalk over the shore, its deck solid, on piles that reach the
/// lake's floor.
fn boardwalk() -> Vec<Generator> {
    let near = GATE_Z + 1.2;
    let long = near - WALK_END;
    let mut parts = vec![firm(slab(
        [2.0 * WALK_HALF, 0.10, long],
        [0.0, WALK_TOP - 0.05, (near + WALK_END) / 2.0],
        Coat::SilverStaves(0.22),
    ))];
    let mut plain = Vec::new();
    for e in [-1.0, 1.0] {
        let x = e * (WALK_HALF - 0.05);
        plain.push(bar(
            [x, WALK_TOP - 0.17, WALK_END + 0.04],
            [x, WALK_TOP - 0.17, COURT_FRONT + 0.3],
            [0.13, 0.17],
            Coat::CedarPlain,
        ));
        for (k, z) in [COURT_FRONT - 0.25, -10.0, WALK_END + 0.22]
            .into_iter()
            .enumerate()
        {
            let top = if k == 1 {
                WALK_TOP - 0.06
            } else {
                WALK_TOP + 0.86
            };
            let x = e * (WALK_HALF + 0.02);
            let coat = if k == 1 {
                Coat::CedarPlain
            } else {
                Coat::Vermilion
            };
            parts.push(column([x, z], [-1.4, top], 0.115, coat));
            if k != 1 {
                plain.push(onion([x, top - 0.01, z], 0.135, Coat::Gold));
            }
        }
        let x = e * (WALK_HALF + 0.02);
        for (y, thick) in [(0.40, 0.05), (0.70, 0.075)] {
            plain.push(bar(
                [x, WALK_TOP + y, WALK_END + 0.22],
                [x, WALK_TOP + y, COURT_FRONT - 0.25],
                [thick, thick],
                Coat::Vermilion,
            ));
        }
        plain.push(slab(
            [0.06, 0.74, 0.06],
            [x, WALK_TOP + 0.34, -10.0],
            Coat::Vermilion,
        ));
    }
    parts.extend(bind(plain));
    parts
}

fn build_tree() -> Generator {
    let deep = COURT_BACK - COURT_FRONT;
    let middle = (COURT_BACK + COURT_FRONT) / 2.0;
    let root = firm(slab(
        [2.0 * COURT_X, 0.40, deep],
        [0.0, COURT_TOP - 0.20, middle],
        Coat::Gravel,
    ));
    let mut parts = vec![footing(2.0 * COURT_X, deep - 0.1, [0.0, middle], CLEARANCE)];
    // A kerb of long stones round the gravel.
    let mut kerb = Vec::new();
    for e in [-1.0, 1.0] {
        kerb.push(slab(
            [0.30, 0.34, deep + 0.1],
            [e * (COURT_X - 0.12), COURT_TOP - 0.10, middle],
            Coat::Stone,
        ));
        kerb.push(slab(
            [2.0 * COURT_X + 0.1, 0.345, 0.30],
            [0.0, COURT_TOP - 0.106, middle + e * (deep / 2.0 - 0.12)],
            Coat::Stone,
        ));
        // Furrows raked beside the way.
        for k in 0..5 {
            let x = e * (2.15 + 0.32 * k as f32);
            kerb.push(slab(
                [0.06, 0.035, 3.2 + 0.03 * k as f32],
                [x, COURT_TOP + 0.004, -4.6],
                Coat::White,
            ));
        }
    }
    parts.extend(bind(kerb));
    parts.push(firm(slab(
        [2.3, 0.10, 6.3],
        [0.0, COURT_TOP + 0.005, -4.85],
        Coat::Blocks,
    )));
    // Steps up to the veranda.
    let front = HALL_Z - PORCH[1];
    for k in 0..3 {
        let top = COURT_TOP + 0.262 * (k + 1) as f32;
        let run = 0.36 * (3 - k) as f32 + 0.06;
        parts.push(firm(slab(
            [2.9 - 0.06 * k as f32, top - COURT_TOP + 0.1, run],
            [
                0.0,
                (top + COURT_TOP - 0.1) / 2.0,
                front + 0.05 - 0.004 * k as f32 - run / 2.0,
            ],
            Coat::Hinoki(0.18),
        )));
    }
    parts.extend(set(hall(), [0.0, 0.0, HALL_Z], 0.0));
    parts.extend(set(gate(), [0.0, COURT_TOP - 0.24, GATE_Z], 0.0));
    for e in [-1.0, 1.0] {
        parts.extend(stone_lantern(
            [e * 3.4, COURT_TOP - 0.02, -4.4],
            1.22,
            Some(1.68),
        ));
    }
    parts.extend(set(trellis(), [6.55, 0.0, -4.7], 0.0));
    // The pine that leans over the shore, and what lies at its foot.
    parts.extend(Tree::Pine.planted([-6.6, COURT_TOP, -5.0], PI * 0.92, 1.35, 11));
    parts.push(rock(
        [-5.9, COURT_TOP + 0.05, -5.6],
        [0.62, 0.40, 0.46],
        0.5,
        Coat::Granite,
    ));
    parts.push(rock(
        [-6.9, COURT_TOP, -6.2],
        [0.95, 0.20, 0.70],
        1.1,
        Coat::Moss,
    ));
    parts.push(rock(
        [-7.4, COURT_TOP + 0.02, -4.4],
        [0.42, 0.50, 0.38],
        2.2,
        Coat::DarkStone,
    ));
    parts.push(stepping_stone([-4.6, -2.7], 0.40, COURT_TOP + 0.07, 2));
    parts.push(stepping_stone([-5.4, -2.2], 0.36, COURT_TOP + 0.07, 3));
    // A crane on the shore's rock.
    parts.push(rock(
        [-3.9, 0.02, -7.6],
        [0.50, 0.42, 0.40],
        0.9,
        Coat::Granite,
    ));
    parts.extend(crane([-3.9, 0.42, -7.6], 2.2, 1.35));
    parts.extend(boardwalk());
    // Sake casks in straw, an offering, on the veranda.
    for (x, y) in [(3.2, 0.0), (3.78, 0.0), (3.49, 0.50)] {
        let foot = [x, FLOOR + y, HALL_Z - HALF[1] - 0.85];
        parts.push(cut_round(
            &[
                (0.0, 0.0),
                (0.24, 0.0),
                (0.27, 0.25),
                (0.24, 0.50),
                (0.0, 0.50),
            ],
            14,
            foot,
            Coat::White,
        ));
        parts.push(drum(
            0.275,
            0.07,
            14,
            [x, FLOOR + y + 0.25, foot[2]],
            Coat::Rib,
        ));
        parts.push(drum(
            0.20,
            0.05,
            12,
            [x, FLOOR + y + 0.505, foot[2]],
            Coat::DeepRed,
        ));
    }
    // What each corner of the court has bound shares one book again.
    let mut root = nest(root, bind(parts));
    attach(
        &mut root,
        fx::incense_wisp([0.75, FLOOR + 0.75, HALL_Z - HALF[1] - 0.9], 0x5A1D_E00A),
    );
    root
}
