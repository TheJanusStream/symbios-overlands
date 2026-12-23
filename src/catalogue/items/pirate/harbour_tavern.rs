//! Harbour tavern - a pirate secondary. The after half of a galleon set on a
//! washed coral ground floor: her stern is the front, two galleries of
//! leaded windows with a cupola at either corner, held up over the door by
//! two mermaids. Her quarterdeck is a terrace under a striped sail, her
//! mizzen mast still stands, and by the quay a kraken's arm with a tankard
//! swings for a sign.

use std::f32::consts::{FRAC_PI_2, PI};

use crate::catalogue::items::util::{
    attach, battered, bind, boss, carried, cut_round, drum, firm, footing, id_quat, limb, nest,
    quat_mul, quat_x, quat_y, slab, worn,
};
use crate::catalogue::{CatalogueEntry, Footprint, SitePreference, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::cargo::{bottle, cask, keg, palm};
use super::coats::{BLUE, CREAM, Coat, Hue, OAK, RED, TEAL, YELLOW};
use super::figures::{AT_REST, Mark, RAISED, kraken_arm, mermaid, parrot};
use super::port::{creeper, pot, quay, window};
use super::rig::{
    Awning, band, bound, furled, hanging_lantern, knob, pennant, plate, rod, rope, shrouds, spar,
    stamped, swinging, turned_up,
};
use super::stern::{PROUD, Stern, bullseye, gunport};
use super::{PORT_BAND, fx};

pub struct HarbourTavern;

impl CatalogueEntry for HarbourTavern {
    fn slug(&self) -> &'static str {
        "harbour_tavern"
    }
    fn name(&self) -> &'static str {
        "Harbour Tavern"
    }
    fn description(&self) -> &'static str {
        "A galleon's gilded stern for a front, mermaids at its door, a striped terrace on her quarterdeck."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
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
            clearance: 9.0,
            min_spawn_dist: 22.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// How high the quay stands.
const QUAY: f32 = 0.36;
/// The stone ground floor: half its width, its front and back, its head.
const HALF: f32 = 4.55;
const FRONT: f32 = -2.75;
const BACK: f32 = 4.55;
const HEAD: f32 = 3.42;
/// Half the doorway, and how high it is.
const DOOR: f32 = 1.05;
const LINTEL: f32 = 2.85;
/// The quarterdeck, and where the stern's own deck ends.
const DECK: f32 = 5.75;
const BREAK: f32 = -0.62;

const STERN: Stern = Stern {
    at: [0.0, 3.72, -3.62],
    half: 4.05,
    storey: 1.92,
    rows: 2,
    lights: 7,
    deep: 3.0,
    crown: 1.55,
    quarter: 0.98,
    dress: PROUD,
};

/// The dressed stones of a corner whose walls run off along -X and +Z: long
/// and short by turns on either face.
fn quoins() -> Vec<Generator> {
    (0..5)
        .flat_map(|i| {
            let long = if i % 2 == 0 { 0.62 } else { 0.40 };
            let y = 0.50 * i as f32;
            [
                slab([long, 0.40, 0.14], [0.055 - long / 2.0, y, 0.035], CREAM),
                slab(
                    [0.14, 0.40, 1.02 - long],
                    [-0.03, y + 0.002, 0.455 - long / 2.0],
                    CREAM,
                ),
            ]
        })
        .collect()
}

/// The coral ground floor: an open doorway in the middle, a shuttered window
/// to either side, and the taproom behind.
fn ground_floor() -> Vec<Generator> {
    let mid = (HEAD + QUAY) / 2.0;
    let tall = HEAD - QUAY + 0.10;
    let deep = BACK - FRONT;
    let mut parts = Vec::new();
    for e in [-1.0, 1.0] {
        let wide = HALF - DOOR;
        parts.push(firm(slab(
            [wide, tall, 0.42],
            [e * (DOOR + wide / 2.0), mid, FRONT + 0.21],
            Coat::White,
        )));
        parts.push(firm(slab(
            [0.42, tall - 0.01, deep - 0.45],
            [e * (HALF - 0.23), mid, (FRONT + BACK) / 2.0 + 0.2],
            Coat::White,
        )));
        parts.extend(window(
            [e * 2.55, QUAY + 1.62, FRONT],
            0.0,
            [1.0, 1.22],
            Some(TEAL),
        ));
        let out = if e > 0.0 { -FRAC_PI_2 } else { FRAC_PI_2 };
        for z in [-0.6, 2.4] {
            parts.extend(window(
                [e * (HALF - 0.02), QUAY + 1.62, z],
                out,
                [1.0, 1.22],
                Some(TEAL),
            ));
        }
        // A pink base course, dressed corners.
        parts.push(slab(
            [wide - 0.02, 0.42, 0.16],
            [e * (DOOR + wide / 2.0), QUAY + 0.18, FRONT + 0.03],
            Coat::Plain(Hue::Pink),
        ));
        parts.push(slab(
            [0.16, 0.42, deep - 0.3],
            [e * (HALF - 0.05), QUAY + 0.18, (FRONT + BACK) / 2.0],
            Coat::Plain(Hue::Pink),
        ));
        let corners = if e > 0.0 { [0.0, 3.0] } else { [1.0, 2.0] };
        for (z, turn) in [FRONT, BACK].into_iter().zip(corners) {
            parts.extend(stamped(
                quoins(),
                [e * HALF, QUAY + 0.62, z],
                quat_y(turn * FRAC_PI_2),
            ));
        }
        // The jamb of the door.
        parts.push(slab(
            [0.22, LINTEL - QUAY, 0.56],
            [e * (DOOR + 0.02), (LINTEL + QUAY) / 2.0, FRONT + 0.20],
            CREAM,
        ));
    }
    parts.push(firm(slab(
        [2.0 * DOOR + 0.1, HEAD - LINTEL + 0.08, 0.44],
        [0.0, (HEAD + LINTEL) / 2.0 + 0.02, FRONT + 0.23],
        Coat::White,
    )));
    parts.push(slab(
        [2.0 * DOOR + 0.62, 0.26, 0.62],
        [0.0, LINTEL + 0.09, FRONT + 0.20],
        CREAM,
    ));
    parts.push(firm(slab(
        [2.0 * HALF - 0.5, tall - 0.02, 0.40],
        [0.0, mid, BACK - 0.22],
        Coat::White,
    )));
    parts
}

/// The taproom one sees through the door: a counter of ship's planks, three
/// casks on their stillage, a lamp.
fn taproom() -> Vec<Generator> {
    let mut parts = vec![
        firm(slab(
            [4.6, 1.02, 0.62],
            [0.0, QUAY + 0.50, 1.55],
            Coat::Upright(Hue::Blue, 0.16),
        )),
        firm(slab(
            [4.8, 0.09, 0.82],
            [0.0, QUAY + 1.05, 1.55],
            Coat::Lying(Hue::Sun, 0.18),
        )),
        slab(
            [8.1, 2.9, 0.06],
            [0.0, QUAY + 1.45, BACK - 0.45],
            super::port::room_light(),
        ),
        slab(
            [5.6, 0.12, 0.7],
            [0.0, QUAY + 0.90, 3.3],
            Coat::Plain(Hue::Oak),
        ),
    ];
    for x in [-2.5, -0.88, 0.88, 2.5] {
        parts.push(slab(
            [0.16, 0.86, 0.56],
            [x, QUAY + 0.42, 3.3],
            Coat::Plain(Hue::Oak),
        ));
    }
    for (i, x) in [-1.75, 0.0, 1.75].into_iter().enumerate() {
        parts.extend(carried(
            keg([0.0, -0.575, 0.0], [0.60, 1.15], Hue::Sun, Coat::Brass),
            [x, QUAY + 1.55, 3.3],
            quat_x(FRAC_PI_2),
            1.0,
        ));
        parts.push(plate(
            [x, QUAY + 1.55, 3.3 - 0.56],
            0.42,
            0.05,
            [RED, YELLOW, TEAL][i],
        ));
        parts.extend(bottle(
            [x + 0.45, QUAY + 1.09, 1.5],
            0.34,
            [Coat::Leaf, Coat::Amber, BLUE][i],
        ));
    }
    parts
}

/// The hull behind the stern: planked sides that lean in, wales, gunports,
/// and the quarterdeck on top with its rail.
fn after_body() -> Vec<Generator> {
    let deep = BACK + 0.25 - BREAK;
    let mid = (BACK + 0.25 + BREAK) / 2.0;
    let tall = DECK - HEAD + 0.05;
    let mut hold = battered(
        [2.0 * HALF + 0.30, tall, deep + 0.3],
        [0.0, HEAD - 0.02, mid - 0.15],
        [0.085, 0.0],
        0.10,
        Coat::Lying(Hue::Blue, 0.19),
    );
    hold = firm(hold);
    let mut parts = vec![hold];
    let side = |y: f32| (HALF + 0.15) * (1.0 - 0.085 * (y - HEAD) / tall);
    for (y, thick, coat) in [
        (HEAD + 0.10, 0.11, Coat::Gold),
        (HEAD + 0.72, 0.085, RED),
        (HEAD + 1.78, 0.085, RED),
        (DECK - 0.03, 0.11, Coat::Gold),
    ] {
        for e in [-1.0, 1.0] {
            let x = e * (side(y) + 0.01);
            parts.push(rod([x, y, BREAK - 0.1], [x, y, BACK + 0.28], thick, coat));
        }
        let x = side(y) + 0.01;
        parts.push(rod(
            [-x, y, BACK + 0.29],
            [x, y, BACK + 0.29],
            thick * 0.985,
            coat,
        ));
    }
    for e in [-1.0, 1.0] {
        for z in [0.55, 2.05, 3.55] {
            let y = HEAD + 1.24;
            let lean = 0.085 * (HALF + 0.15) / tall;
            let port = gunport([0.0; 3], 0.62, RED);
            parts.extend(carried(
                port,
                [e * (side(y) + 0.02), y, z],
                quat_mul(quat_y(-e * FRAC_PI_2), quat_x(lean)),
                1.0,
            ));
        }
    }
    // The stern's back over the quarterdeck: a door and two round windows.
    let poop = STERN.top();
    parts.push(firm(slab(
        [1.05, poop - DECK - 0.42, 0.10],
        [0.0, (poop + DECK) / 2.0 - 0.17, BREAK + 0.02],
        TEAL,
    )));
    for e in [-1.0, 1.0] {
        parts.push(slab(
            [0.14, poop - DECK - 0.36, 0.16],
            [e * 0.58, (poop + DECK) / 2.0 - 0.16, BREAK + 0.03],
            CREAM,
        ));
        parts.extend(carried(
            bullseye([0.0; 3], 0.36, Coat::Gold),
            [e * 2.1, DECK + 1.02, BREAK + 0.03],
            quat_y(PI),
            1.0,
        ));
    }
    // The back of the ground floor: her sawn end hangs over a door and a
    // window, a stack of casks between them.
    parts.extend(window(
        [-2.3, QUAY + 1.62, BACK],
        PI,
        [1.0, 1.22],
        Some(TEAL),
    ));
    parts.extend(super::port::door(
        [1.9, QUAY, BACK + 0.03],
        PI,
        [1.15, 2.15],
        TEAL,
    ));
    for x in [-2.6, 0.0, 2.6] {
        parts.extend(carried(
            bullseye([0.0; 3], 0.40, Coat::Gold),
            [x, HEAD + 1.25, BACK + 0.30],
            quat_y(PI),
            1.0,
        ));
    }
    for (x, y, z, hue) in [
        (0.35, QUAY, BACK + 0.60, Hue::Sun),
        (-0.50, QUAY, BACK + 0.62, Hue::Red),
        (-0.05, QUAY + 0.92, BACK + 0.60, Hue::Sun),
    ] {
        parts.extend(keg([x, y, z], [0.38, 0.92], hue, Coat::Iron));
    }
    parts
}

/// A rail of turned balusters along `from` to `to`, both on the deck.
fn rail(from: [f32; 3], to: [f32; 3]) -> Vec<Generator> {
    let far = (to[0] - from[0]).hypot(to[2] - from[2]);
    let n = (far / 0.42).round().max(1.0) as usize;
    let at = |t: f32, y: f32| {
        [
            from[0] + (to[0] - from[0]) * t,
            from[1] + y,
            from[2] + (to[2] - from[2]) * t,
        ]
    };
    let mut parts = vec![
        rod(at(0.0, 0.82), at(1.0, 0.82), 0.062, RED),
        rod(at(0.0, 0.10), at(1.0, 0.10), 0.045, CREAM),
    ];
    let baluster = [0.10, 0.80].map(|end| {
        limb(
            &[[0.0, 0.45, 0.0, 0.052], [0.0, end, 0.0, 0.027]],
            [6, 2],
            CREAM,
        )
    });
    for i in 0..=n {
        let foot = at(i as f32 / n as f32, 0.0);
        parts.extend(stamped(baluster.to_vec(), foot, id_quat()));
    }
    parts
}

/// What stands on the decks: rails, the striped sail over its tables, the
/// mizzen mast with its yard and shrouds.
fn decks() -> Vec<Generator> {
    let poop = STERN.top();
    let x = HALF * 0.915;
    let z = BACK + 0.12;
    let mut parts = Vec::new();
    for e in [-1.0, 1.0] {
        parts.extend(rail([e * x, DECK, BREAK + 0.25], [e * x, DECK, z]));
        parts.extend(knob([e * x, DECK + 0.98, z], 0.12, Coat::Gold));
        parts.push(firm(slab([0.16, 0.92, 0.16], [e * x, DECK + 0.45, z], RED)));
        // What keeps a visitor aboard is a low wall inside the rail.
        parts.push(firm(slab(
            [0.10, 0.50, z - BREAK - 0.5],
            [e * (x - 0.02), DECK + 0.22, (z + BREAK) / 2.0 + 0.1],
            BLUE,
        )));
    }
    parts.extend(rail([-x + 0.2, DECK, z], [x - 0.2, DECK, z]));
    parts.push(firm(slab(
        [2.0 * x - 0.3, 0.50, 0.10],
        [0.0, DECK + 0.21, z - 0.02],
        BLUE,
    )));
    let mast = [0.0, DECK - 0.1, 1.35];
    let head = 12.1;
    parts.push(firm(spar(mast, [0.0, head, 1.35], [0.20, 0.10], OAK)));
    parts.extend(knob([0.0, head + 0.10, 1.35], 0.17, Coat::Gold));
    parts.push(pennant([0.0, head - 0.15, 1.35], 2.6, RED));
    for y in [DECK + 0.45, DECK + 1.9, DECK + 3.3] {
        parts.push(band(
            [0.0, y, 1.35],
            0.16,
            0.250 - 0.014 * (y - DECK),
            CREAM,
        ));
    }
    // The lateen yard with its sail furled, and the shrouds to her sides.
    let [a, b] = [[0.32, 8.45, -0.75], [0.32, 11.45, 3.85]];
    parts.push(spar(b, a, [0.085, 0.060], OAK));
    parts.extend(furled(
        [0.46, 8.55, -0.55],
        [0.46, 11.25, 3.60],
        0.22,
        Coat::Canvas,
    ));
    for e in [-1.0, 1.0] {
        let feet = [0.55, 1.20, 1.85].map(|z| [e * (HALF + 0.10), HEAD + 1.85, z]);
        parts.extend(shrouds([e * 0.10, 10.6, 1.35], &feet, 8, 0.022));
        parts.push(slab(
            [0.34, 0.09, 1.75],
            [e * (HALF + 0.02), HEAD + 1.82, 1.20],
            CREAM,
        ));
    }
    parts.extend(
        Awning {
            at: [0.0, poop + 0.32, BREAK + 0.25],
            wide: 7.4,
            out: 4.35,
            fall: 0.72,
            skirt: 0.30,
            cloths: 11,
        }
        .of(PI, [RED, CREAM]),
    );
    parts.push(rod(
        [-3.8, poop + 0.28, BREAK + 0.30],
        [3.8, poop + 0.28, BREAK + 0.30],
        0.06,
        OAK,
    ));
    for e in [-1.0, 1.0] {
        let top = [e * 3.62, poop - 0.44, z - 0.18];
        parts.push(spar(
            [e * 3.62, DECK - 0.05, z - 0.18],
            top,
            [0.065, 0.055],
            OAK,
        ));
    }
    parts.push(rod(
        [-3.8, poop - 0.42, z - 0.18],
        [3.8, poop - 0.42, z - 0.18],
        0.05,
        OAK,
    ));
    // The poop: its planks, a low rail behind the crown, a ladder up.
    parts.push(firm(slab(
        [2.0 * STERN.half - 0.5, 0.10, 2.35],
        [0.0, poop + 0.035, BREAK - 1.20],
        Coat::Lying(Hue::Sun, 0.20),
    )));
    parts.push(firm(slab(
        [2.0 * x - 0.1, 0.08, z - BREAK + 0.1],
        [0.0, DECK + 0.012, (z + BREAK) / 2.0],
        Coat::Lying(Hue::Sun, 0.20),
    )));
    // Two tables with their stools.
    for (tx, tz) in [(-2.2, 3.0), (2.1, 2.4)] {
        parts.extend(keg(
            [tx, DECK + 0.04, tz],
            [0.30, 0.74],
            Hue::Sun,
            Coat::Brass,
        ));
        parts.push(drum(0.52, 0.06, 18, [tx, DECK + 0.80, tz], TEAL));
        parts.extend(bottle([tx + 0.1, DECK + 0.81, tz], 0.30, Coat::Leaf));
    }
    parts
}

/// The kraken's arm that holds up a tankard, on a yard by the quay's edge.
fn sign() -> (Vec<Generator>, Generator) {
    let post = [-5.55, QUAY - 0.05, -4.35];
    let high = 4.75;
    let y = high - 0.42;
    let mut parts = vec![
        firm(spar(post, [post[0], high, post[2]], [0.13, 0.095], CREAM)),
        boss(
            [0.16; 3],
            [8, 12],
            [post[0], high + 0.08, post[2]],
            Coat::Gold,
        ),
        spar(
            [post[0] - 0.35, y, post[2]],
            [post[0] + 1.95, y + 0.10, post[2]],
            [0.075, 0.045],
            OAK,
        ),
        rope(
            [post[0], high - 0.05, post[2]],
            [post[0] + 1.80, y + 0.14, post[2]],
            0.018,
        ),
    ];
    for i in 0..3 {
        let y = QUAY + 0.9 + 1.0 * i as f32;
        parts.push(band(
            [post[0], y, post[2]],
            0.42,
            0.142 - 0.006 * i as f32,
            BLUE,
        ));
    }
    let hang = [post[0] + 1.12, y - 0.20, post[2]];
    let rail = rod([-0.55, 0.0, 0.0], [0.55, 0.0, 0.0], 0.035, Coat::Iron);
    let mut rail = rail;
    rail.transform.translation = crate::pds::Fp3(hang);
    let at = |x: f32, y: f32, r: f32| [hang[0] + x, hang[1] + y, hang[2], r];
    // The arm comes down from the rail, swings out and curls round the mug.
    let mut hung = kraken_arm(
        &[
            at(-0.34, 0.02, 0.115),
            at(-0.42, -0.36, 0.125),
            at(-0.30, -0.78, 0.120),
            at(0.02, -1.10, 0.105),
            at(0.38, -1.06, 0.085),
            at(0.55, -0.80, 0.066),
            at(0.40, -0.56, 0.052),
            at(0.18, -0.62, 0.040),
            at(0.16, -0.78, 0.028),
        ],
        [0.0, 0.0, -1.0],
        Coat::Plain(Hue::Pink),
    );
    let mug = [hang[0] + 0.36, hang[1] - 0.84, hang[2] - 0.02];
    hung.push(cut_round(
        &[
            (0.0, 0.0),
            (0.17, 0.0),
            (0.155, 0.10),
            (0.150, 0.36),
            (0.165, 0.40),
            (0.0, 0.40),
        ],
        14,
        mug,
        Coat::Brass,
    ));
    hung.push(boss(
        [0.17, 0.085, 0.17],
        [7, 14],
        [mug[0], mug[1] + 0.41, mug[2]],
        Coat::Shell,
    ));
    hung.push(rope(
        at3(at(-0.5, 0.0, 0.0)),
        at3(at(-0.5, -0.25, 0.0)),
        0.016,
    ));
    for e in [-1.0, 1.0] {
        parts.push(rope(
            [hang[0] + e * 0.48, hang[1] + 0.03, hang[2]],
            [hang[0] + e * 0.48, y + 0.06, hang[2]],
            0.018,
        ));
    }
    (parts, swinging(rail, bind(hung), 12.0))
}

fn at3([x, y, z, _]: [f32; 4]) -> [f32; 3] {
    [x, y, z]
}

fn build_tree() -> Generator {
    let (root, paving) = quay([13.4, 12.6], QUAY);
    let mut parts = vec![paving];
    parts.extend(ground_floor());
    parts.extend(taproom());
    parts.extend(STERN.build());
    parts.extend(STERN.lanterns(1.05, None));
    parts.extend(after_body());
    parts.extend(decks());
    // Two mermaids carry the galleries on either side of the door.
    for e in [-1.0_f32, 1.0] {
        let x = e * 1.52;
        parts.push(firm(worn(
            [0.62, 0.62, 0.62],
            0.05,
            [x, QUAY + 0.29, -3.22],
            Coat::Coral,
        )));
        let arms = if e > 0.0 {
            [RAISED, AT_REST]
        } else {
            [AT_REST, RAISED]
        };
        parts.extend(mermaid(
            Mark::front([x, QUAY + 0.58, -3.22], 1.22),
            arms,
            if e > 0.0 { RED } else { YELLOW },
        ));
        parts.extend(hanging_lantern(
            [e * 0.72, 3.42, -3.30],
            0.50,
            0.08,
            Some(2.5),
        ));
        // Knees under the counter.
        for x in [e * 2.3, e * 3.4] {
            parts.push(rod(
                [x, 2.30, FRONT + 0.05],
                [x, 2.86, FRONT - 0.24],
                0.105,
                Coat::Gold,
            ));
            parts.push(rod(
                [x, 2.80, FRONT - 0.21],
                [x, 3.30, FRONT - 0.62],
                0.115,
                Coat::Gold,
            ));
        }
        parts.extend(pot([e * 1.52, QUAY - 0.01, -4.05], 0.24));
    }
    let (post, hung) = sign();
    parts.extend(post);
    // A table by the quay, a palm, flowers up the corner.
    parts.extend(cask(
        [3.9, QUAY - 0.01, -4.75],
        [0.36, 0.84],
        Hue::Sun,
        Coat::Brass,
    ));
    parts.push(drum(0.60, 0.07, 18, [3.9, QUAY + 0.855, -4.75], BLUE));
    for (x, z, coat) in [(3.05, -4.55, RED), (4.72, -4.95, YELLOW)] {
        parts.extend(turned_up(
            [x, QUAY - 0.01, z],
            &[(0.19, 0.0), (0.15, 0.24), (0.22, 0.42), (0.22, 0.47)],
            coat,
        ));
    }
    parts.extend(bottle([3.78, QUAY + 0.87, -4.70], 0.34, Coat::Leaf));
    parts.push(drum(
        0.06,
        0.15,
        12,
        [4.06, QUAY + 0.96, -4.83],
        Coat::Brass,
    ));
    parts.extend(palm([5.75, QUAY - 0.05, 2.6], 7.4, [1.0, -0.7]));
    parts.extend(creeper(
        [-HALF - 0.10, QUAY, 3.6],
        &[
            [-HALF - 0.16, 3.0, 3.2],
            [-HALF - 0.14, 3.3, 4.2],
            [-HALF - 0.16, 2.1, 1.4],
        ],
        0.30,
    ));
    parts.extend(parrot(
        Mark::yawed([-5.55 + 1.75, 4.49, -4.35], 0.3, 0.9),
        true,
    ));
    let mut parts = bound(parts);
    parts.push(hung);
    let mut root = nest(root, parts);
    attach(&mut root, footing(12.8, 12.0, [0.0, 0.0], 9.0));
    root.audio = fx::harbour_swell();
    root
}
