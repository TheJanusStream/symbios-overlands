//! Harbour tavern - a pirate secondary. The after half of a galleon set on a
//! washed coral ground floor: her stern is the front, two galleries of
//! leaded windows with a cupola at either corner, held up over the door by
//! two mermaids. Her quarterdeck is a terrace under a striped sail, her
//! mizzen mast still stands, and by the quay a kraken's arm with a tankard
//! swings for a sign. Two doors open onto the taproom for who comes: a bar
//! before three casks, and two long tables to sit down at.

use std::f32::consts::{FRAC_PI_2, PI};

use crate::items::indoors::{
    Joinery, OVER, Opening, Swing, Wall, burning, hung, joists, keeper, low_stoop, row,
};
use crate::items::util::{
    attach, battered, bind, boss, carried, cut_round, drum, firm, footing, id_quat, limb, nest,
    plus, quat_mul, quat_x, quat_y, seat, slab, worn,
};
use crate::making::bind_tight;
use crate::pds::Generator;
use crate::seeded::{ProsperityBand, ThemeArchetype};
use crate::{CatalogueEntry, Footprint, SitePreference, StructureRole};

use super::cargo::{bottle, keg};
use super::coats::{BLUE, CREAM, Coat, Hue, OAK, RED, TEAL, YELLOW};
use super::figures::{AT_REST, Mark, RAISED, kraken_arm, mermaid, parrot};
use super::port::{creeper, open_window, pot, quay, window};
use super::rig::{
    Awning, band, furled, hanging_lantern, knob, pennant, plate, rod, rope, shrouds, spar, stamped,
    swinging, turned_up,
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

    fn walk_in(&self) -> Option<f32> {
        Some(QUAY - OVER)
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
/// How thick its walls are, and the boards over the taproom.
const THICK: f32 = 0.42;
const CEILING: f32 = 3.27;
/// An open window of it, and how high the middle of one is over the quay.
const WINDOW: [f32; 2] = [1.0, 1.22];
const EYE: f32 = 1.62;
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

/// The coral ground floor: a doorway in the middle, an open window to either
/// side, and the taproom behind.
fn ground_floor() -> Vec<Generator> {
    let mid = (HEAD + QUAY) / 2.0;
    let tall = HEAD - QUAY + 0.10;
    let deep = BACK - FRONT;
    let foot = QUAY - 0.05;
    let light = |x: f32| {
        let middle = QUAY + EYE - foot;
        Opening::window(
            x,
            WINDOW[0],
            [middle - WINDOW[1] / 2.0, middle + WINDOW[1] / 2.0],
        )
    };
    let door = Opening::door(0.0, 2.0 * DOOR, LINTEL - 0.02 - foot);
    let front = Wall {
        wide: 2.0 * HALF,
        tall,
        thick: THICK,
        openings: &[light(-2.55), door, light(2.55)],
    };
    let mut parts = carried(
        front.of(Coat::White, Coat::White),
        [0.0, foot, FRONT],
        id_quat(),
        1.0,
    );
    for e in [-1.0, 1.0] {
        let wide = HALF - DOOR;
        parts.extend(open_window(
            [e * 2.55, QUAY + EYE, FRONT],
            0.0,
            WINDOW,
            Some(TEAL),
        ));
        parts.push(firm(slab(
            [THICK, tall - 0.01, deep - 0.45],
            [e * (HALF - 0.23), mid, (FRONT + BACK) / 2.0 + 0.2],
            Coat::White,
        )));
        let out = if e > 0.0 { -FRAC_PI_2 } else { FRAC_PI_2 };
        for z in [-0.6, 2.4] {
            parts.extend(window(
                [e * (HALF - 0.02), QUAY + EYE, z],
                out,
                WINDOW,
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

/// The two leaves of the door, teal boards with a porthole each.
fn doors() -> Vec<Generator> {
    const WIDE: f32 = 0.95;
    const TALL: f32 = 2.43;
    [-1.0_f32, 1.0]
        .into_iter()
        .map(|e| {
            let hinge = [e * WIDE, QUAY + 0.01, FRONT + THICK];
            let at = |x: f32, y: f32| plus(hinge, [-e * x, y, 0.0]);
            let mut leaf = vec![slab(
                [WIDE - 0.01, TALL, 0.060],
                at(WIDE / 2.0, TALL / 2.0),
                Coat::Upright(Hue::Teal, 0.16),
            )];
            for y in [0.30, 1.14, 2.20] {
                leaf.push(slab(
                    [WIDE * 0.84, 0.07, 0.084],
                    at(WIDE * 0.43, y),
                    Coat::Iron,
                ));
            }
            leaf.push(plate(at(WIDE / 2.0, 1.66), 0.22, 0.10, Coat::Brass));
            leaf.push(plate(
                at(WIDE / 2.0, 1.66),
                0.165,
                0.11,
                Coat::Plain(Hue::Sky),
            ));
            leaf.push(slab(
                [0.045, 0.26, 0.15],
                at(WIDE - 0.10, 1.05),
                Coat::Brass,
            ));
            hung(hinge, TALL, -e, Swing::Inward, Coat::Iron, leaf)
        })
        .collect()
}

/// The taproom: a counter of ship's planks before three casks on their
/// stillage, two long tables with a lantern over each, boards on beams.
fn taproom() -> Vec<Generator> {
    const BAR: f32 = 1.35;
    const STILLAGE: f32 = 3.5;
    let inside = [HALF - THICK, FRONT + THICK, BACK - THICK];
    let mut parts = vec![
        firm(slab(
            [4.6, 1.02, 0.62],
            [0.0, QUAY + 0.50, BAR],
            Coat::Upright(Hue::Blue, 0.16),
        )),
        firm(slab(
            [4.8, 0.09, 0.82],
            [0.0, QUAY + 1.05, BAR],
            Coat::Lying(Hue::Sun, 0.18),
        )),
        firm(slab(
            [2.0 * inside[0] + 0.3, 0.10, inside[2] - inside[1] + 0.3],
            [0.0, CEILING + 0.05, (inside[1] + inside[2]) / 2.0],
            Coat::Lying(Hue::Bone, 0.22),
        )),
        firm(slab([5.6, 0.12, 0.7], [0.0, QUAY + 0.90, STILLAGE], OAK)),
    ];
    parts.extend(joists(
        row(5, 1.95),
        CEILING,
        [inside[1] - 0.02, inside[2] + 0.02],
        [0.17, 0.17],
        OAK,
    ));
    for x in [-2.5, -0.88, 0.88, 2.5] {
        parts.push(slab([0.16, 0.86, 0.56], [x, QUAY + 0.42, STILLAGE], OAK));
    }
    let joinery = Joinery {
        board: Coat::Plain(Hue::Sun).into(),
        leg: OAK.into(),
        pad: None,
    };
    for e in [-1.0, 1.0] {
        let [x, z] = [e * 2.75, -0.72];
        let stand = |parts, z: f32, turn: f32| carried(parts, [x, QUAY, z], quat_y(turn), 1.0);
        parts.extend(stand(joinery.table([1.90, 0.76, 0.74]), z, 0.0));
        // Whoever sits on this side of it looks at whoever sits on that.
        parts.extend(stand(joinery.bench(1.80, 3), z + 0.62, 0.0));
        parts.extend(stand(joinery.bench(1.80, 3), z - 0.62, PI));
        let top = QUAY + 0.76;
        parts.extend(bottle([x + 0.12, top, z + 0.06], 0.32, Coat::Leaf));
        for (u, v) in [(-0.55, -0.20), (0.62, 0.18), (-0.20, 0.22)] {
            parts.push(drum(
                0.055,
                0.15,
                10,
                [x + u, top + 0.07, z + v],
                Coat::Brass,
            ));
        }
        parts.extend(burning(hanging_lantern(
            [x, CEILING, z],
            0.40,
            0.26,
            Some(2.1),
        )));
    }
    parts.extend(burning(hanging_lantern(
        [0.0, CEILING, 1.9],
        0.40,
        0.16,
        Some(2.2),
    )));
    for (i, x) in [-1.75, 0.0, 1.75].into_iter().enumerate() {
        parts.extend(carried(
            keg([0.0, -0.575, 0.0], [0.60, 1.15], Hue::Sun, Coat::Brass),
            [x, QUAY + 1.55, STILLAGE],
            quat_x(FRAC_PI_2),
            1.0,
        ));
        parts.push(plate(
            [x, QUAY + 1.55, STILLAGE - 0.56],
            0.42,
            0.05,
            [RED, YELLOW, TEAL][i],
        ));
        parts.extend(bottle(
            [x + 0.45, QUAY + 1.09, BAR - 0.05],
            0.34,
            [Coat::Leaf, Coat::Plain(Hue::Clay), BLUE][i],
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
    // window.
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
        parts.extend(shrouds([e * 0.10, 10.6, 1.35], &feet, 6, 0.022));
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
    for at in [[-2.2, DECK + 0.04, 3.0], [2.1, DECK + 0.04, 2.4]] {
        parts.extend(cask_table(at, TEAL));
    }
    parts
}

/// A round board on a keg, a bottle on it.
fn cask_table(at: [f32; 3], board: Coat) -> Vec<Generator> {
    let mut parts = keg(at, [0.30, 0.74], Hue::Sun, Coat::Brass);
    parts.push(firm(drum(
        0.55,
        0.06,
        18,
        plus(at, [0.0, 0.76, 0.0]),
        board,
    )));
    parts.extend(bottle(plus(at, [-0.12, 0.79, 0.05]), 0.32, Coat::Leaf));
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
    parts.extend(carried(
        low_stoop(QUAY, 2.6, CREAM),
        [0.0, 0.0, -6.3],
        id_quat(),
        1.0,
    ));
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
    // A table by the quay, flowers up the corner.
    parts.extend(cask_table([3.9, QUAY - 0.01, -4.75], BLUE));
    for (x, z, coat) in [(3.05, -4.55, RED), (4.72, -4.95, YELLOW)] {
        parts.extend(turned_up(
            [x, QUAY - 0.01, z],
            &[(0.19, 0.0), (0.15, 0.24), (0.22, 0.42), (0.22, 0.47)],
            coat,
        ));
        parts.push(seat([x, QUAY + 0.46, z], 1));
    }
    parts.push(drum(
        0.055,
        0.15,
        10,
        [4.06, QUAY + 0.85, -4.83],
        Coat::Brass,
    ));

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
    let mut parts = bind_tight(parts);
    parts.extend(doors());
    // Out before the bar: a cask keeps nobody from standing in it.
    parts.push(keeper(
        [0.0, QUAY, 0.45],
        1.0,
        ThemeArchetype::Pirate,
        0x7A4,
    ));
    parts.push(hung);
    let mut root = nest(root, parts);
    attach(&mut root, footing(12.8, 12.0, [0.0, 0.0], 9.0));
    root.audio = fx::harbour_swell();
    root
}
