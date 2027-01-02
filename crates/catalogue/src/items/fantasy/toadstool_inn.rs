//! Toadstool inn - a High-Fantasy secondary one walks into (#2174): a
//! toadstool as large as a house, which is what it is. A round door stands
//! between its roots, its windows are round, its red cap hangs low over
//! them with a dormer in it, and a crooked stove pipe has come out at the
//! top.
//!
//! Within, the gills run together over one's head like the beams of a round
//! hall, and glow-worms hang their threads from them. Tables are slices of a
//! trunk, the stools are toadstools, the bar goes round with the wall. A
//! stair winds up the other side to a very small round door, where somebody
//! has put out their boots.

use std::f32::consts::{PI, TAU};

use crate::items::fx::fire::{Blaze, Fire};
use crate::items::indoors::{
    OVER, Opening, Swing, Wall, burning, hung, keeper, massed, pane, ringed, stoop,
};
use crate::items::util::{
    attach, boss, carried, cut_round, drum, finish, firm, footing_disc, hoop, id_quat, jitter,
    limb, plus, quat_mul, quat_x, quat_y, quat_z, seat, slab, thrown, tipped, turning, windblown,
    window_card,
};
use crate::making::bind_tight;
use crate::making::light::{Lamp, lit};
use crate::making::wrought::{P, Wrought};
use crate::pds::{Fp4, Generator, SovereignMaterialSettings};
use crate::seeded::ThemeArchetype;
use crate::{CatalogueEntry, Footprint, StructureRole};

use super::coats::{Coat, render};
use super::fx;
use super::growth::{NIGHT, Toadstool, cat, root, snail, tuft};
use super::ornament::{candle, lantern};

/// The floor over the ground, the ceiling over the floor, and how far the
/// walls stand from the middle, within; how thick they are.
const FLOOR: f32 = 0.38;
const HIGH: f32 = 3.40;
const WITHIN: f32 = 3.72;
const THICK: f32 = 0.34;
/// The wall goes round in straight lengths: one for the door, which takes
/// this much to either side (degrees from the front), and eleven more.
const DOOR_SHARE: f32 = 22.6;
const LENGTHS: usize = 11;
/// The doorway: a circle whose foot the floor cuts off.
const ROUND: f32 = 1.15;
const MIDDLE: f32 = 0.98;
/// The face of the door's own wall, and how thick that is.
const FRONT: f32 = -3.965;
const DEEP: f32 = 0.42;
/// A window: a circle too.
const PORT: f32 = 0.64;
/// The bar and the stair: from where to where they go (degrees).
const BAR: [f32; 2] = [108.0, 186.0];
const BAR_OUT: f32 = 2.12;
const LANDING: f32 = 1.40;
/// Where the stove stands.
const STOVE: [f32; 2] = [88.0, 3.02];

pub struct ToadstoolInn;

impl CatalogueEntry for ToadstoolInn {
    fn slug(&self) -> &'static str {
        "toadstool_inn"
    }
    fn name(&self) -> &'static str {
        "Toadstool Inn"
    }
    fn description(&self) -> &'static str {
        "Inn in a giant toadstool one walks into: a round door, gills for a ceiling, glow-worms on their threads, tables sliced from a trunk and a stair that winds up to a very small door."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Fantasy]
    }
    fn prosperity_band(&self) -> crate::seeded::ProsperityBand {
        super::FANTASY_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 6.3,
            min_spawn_dist: 30.0,
        }
    }
    fn walk_in(&self) -> Option<f32> {
        Some(FLOOR - OVER)
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

// ---------------------------------------------------------------------------
// What it is made of
// ---------------------------------------------------------------------------

/// The inn's own finishes beside the quarter's.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Of {
    Kit(Coat),
    /// The stem's flesh without, and plastered within.
    Flesh,
    Plaster,
    /// The cap's skin.
    Scarlet,
    /// A gill, and the floor they hang from.
    Gill,
    Bed,
    /// A slice of a trunk: its bark, its wood and the darker rings in it.
    Rind,
    Wood,
    Ring,
    /// The boards of the floor and of the wall's foot.
    Boards,
    Wainscot,
    /// The door's blue, and the night over the wall.
    Door,
    Night,
    /// Glazed clay, for the stove and the pots.
    Clay,
    Iron,
}

impl From<Of> for SovereignMaterialSettings {
    fn from(of: Of) -> Self {
        match of {
            Of::Kit(coat) => coat.into(),
            Of::Flesh => render([0.78, 0.68, 0.52], [0.56, 0.43, 0.33]),
            Of::Plaster => render([0.80, 0.56, 0.38], [0.66, 0.42, 0.28]),
            Of::Scarlet => render([0.62, 0.035, 0.035], [0.40, 0.015, 0.030]),
            Of::Gill => finish([0.74, 0.54, 0.44], 0.9, 0.0),
            Of::Bed => finish([0.64, 0.40, 0.32], 0.95, 0.0),
            Of::Rind => finish([0.115, 0.070, 0.050], 0.95, 0.0),
            Of::Wood => finish([0.58, 0.36, 0.17], 0.7, 0.0),
            Of::Ring => finish([0.34, 0.18, 0.080], 0.75, 0.0),
            Of::Boards => Coat::Timber(0.24).into(),
            Of::Wainscot => crate::items::util::upright_boards(SovereignMaterialSettings::from(
                Coat::Timber(0.17),
            )),
            Of::Door => finish([0.020, 0.140, 0.185], 0.5, 0.0),
            Of::Night => finish([0.030, 0.045, 0.190], 0.85, 0.0),
            Of::Clay => finish([0.42, 0.135, 0.055], 0.35, 0.0),
            Of::Iron => finish([0.045, 0.042, 0.050], 0.6, 0.45),
        }
    }
}

type Work = Wrought<Of>;

const GOLD: Of = Of::Kit(Coat::Gold);
const CREAM: Of = Of::Kit(Coat::Cream);

fn on(x: f32, up: f32, z: f32) -> [f32; 3] {
    [x, FLOOR + up, z]
}

/// The place `out` from the middle at `turn` degrees from the front, which
/// go to the right (+X) first, `up` over the floor.
fn about(turn: f32, out: f32, up: f32) -> [f32; 3] {
    let (s, c) = turn.to_radians().sin_cos();
    on(out * s, up, -out * c)
}

/// The turn of what looks away from the middle there; and toward it.
fn outward(turn: f32) -> Fp4 {
    quat_y(-turn.to_radians())
}
fn inward(turn: f32) -> Fp4 {
    quat_y(PI - turn.to_radians())
}

/// A straight round bar from `a` to `b`, `ra` and `rb` thick.
fn rod(a: [f32; 3], b: [f32; 3], [ra, rb]: [f32; 2], coat: Of) -> Generator {
    limb(
        &[[a[0], a[1], a[2], ra], [b[0], b[1], b[2], rb]],
        [10, 2],
        coat,
    )
}

fn length(k: usize) -> f32 {
    DOOR_SHARE + (360.0 - 2.0 * DOOR_SHARE) / LENGTHS as f32 * (k as f32 + 0.5)
}

/// The lengths that have a window, and how high its middle is: two to the
/// street, one beside the stove, and one over the stair.
const PORTS: [(usize, f32); 4] = [(0, 1.45), (1, 1.45), (10, 1.45), (8, 2.30)];

/// A slice of a trunk, `r` across half and `thick`, its top at 0: bark, and
/// the years in it.
fn slice(r: f32, thick: f32) -> Work {
    let mut work = Work::new();
    for (i, (share, coat)) in [
        (1.0, Of::Rind),
        (0.93, Of::Wood),
        (0.74, Of::Ring),
        (0.69, Of::Wood),
        (0.44, Of::Ring),
        (0.39, Of::Wood),
        (0.14, Of::Ring),
    ]
    .into_iter()
    .enumerate()
    {
        let up = 0.0035 * i as f32;
        work.drum(
            coat,
            [share * r, thick],
            [0.0, up - thick / 2.0 - 0.021, 0.0],
            id_quat(),
            0.0,
        );
    }
    work
}

/// A toadstool to sit on, `high` to the top of its cap.
fn stool(high: f32, cap: Of) -> Work {
    let mut work = Work::new();
    let drums = [
        (CREAM, 0.15, high - 0.06, (high - 0.06) / 2.0, 0.35),
        (CREAM, 0.215, 0.03, high - 0.105, 0.0),
        (cap, 0.245, 0.06, high - 0.065, 0.10),
        (cap, 0.221, 0.035, high - 0.0175, 0.22),
    ];
    for (coat, r, h, y, taper) in drums {
        work.drum(coat, [r, h], [0.0, y, 0.0], id_quat(), taper);
    }
    for i in 0..5 {
        let turn = TAU * i as f32 / 5.0 + 0.4;
        let out = 0.222 - 0.012 * (i % 2) as f32;
        work.drum(
            CREAM,
            [0.030 - 0.006 * (i % 2) as f32, 0.02],
            [out * turn.cos(), high - 0.040, out * turn.sin()],
            quat_mul(quat_y(-turn), quat_z(-0.9)),
            0.3,
        );
    }
    work
}

// ---------------------------------------------------------------------------
// The stem
// ---------------------------------------------------------------------------

/// The round frame of an opening `r` across half in a wall `deep`, its
/// middle the origin and the wall's face at z = 0: what fills the corners of
/// the square hole, and the wood round it.
fn frame(r: f32, deep: f32, wood: f32, bars: usize) -> Work {
    let mut work = Work::new();
    let fill = 0.48 * r;
    work.annulus(
        Of::Flesh,
        [r + fill / 2.0, fill, deep - 0.02],
        bars,
        deep / 2.0,
    );
    work.annulus(
        Of::Ring,
        [r + wood / 2.0 - 0.02, wood, deep + 0.10],
        bars,
        deep / 2.0,
    );
    let mut stud = Work::new();
    for z in [-0.055, deep + 0.055] {
        stud.coin(GOLD, [0.030, 0.024], [0.0, r + wood / 2.0 - 0.02, z]);
    }
    work.dialled(&stud, 8);
    work
}

/// The walls with their openings, the frames of these, and the door.
fn stem() -> Vec<Generator> {
    let tall = HIGH + 0.10;
    let mut parts = carried(
        Wall {
            wide: 3.24,
            tall,
            thick: DEEP,
            openings: &[Opening::door(0.0, 2.0 * ROUND, MIDDLE + ROUND)],
        }
        .of(Of::Flesh, Of::Plaster),
        on(0.0, 0.0, FRONT),
        id_quat(),
        1.0,
    );
    // Nobody steps through the corners the circle leaves at its foot.
    for e in [-1.0, 1.0] {
        for (x, [y0, y1]) in [(0.86, [0.0, 0.20]), (1.0, [0.20, 0.42])] {
            let wide = ROUND + 0.02 - x;
            parts.push(firm(slab(
                [wide, y1 - y0, DEEP - 0.06],
                on(e * (x + wide / 2.0), (y0 + y1) / 2.0, FRONT + DEEP / 2.0),
                Of::Flesh,
            )));
        }
    }
    let out = WITHIN + THICK;
    let wide = 2.07;
    for k in 0..LENGTHS {
        let turn = length(k);
        let hole = PORTS
            .iter()
            .find(|port| port.0 == k)
            .map(|port| Opening::window(0.0, 2.0 * PORT, [port.1 - PORT, port.1 + PORT]));
        let wall = Wall {
            wide,
            tall,
            thick: THICK,
            openings: hole.as_slice(),
        };
        parts.extend(carried(
            wall.of(Of::Flesh, Of::Plaster),
            about(turn, out, 0.0),
            outward(turn),
            1.0,
        ));
    }
    let mut frames = Work::new();
    frames.set(
        &frame(ROUND, DEEP, 0.20, 20),
        on(0.0, MIDDLE, FRONT),
        id_quat(),
    );
    let mut port = frame(PORT, THICK, 0.13, 16);
    let z = THICK / 2.0;
    port.block(Of::Ring, [0.040, 2.0 * PORT, 0.05], [0.0, 0.0, z]);
    port.block(Of::Ring, [2.0 * PORT, 0.040, 0.044], [0.0, 0.0, z]);
    for (k, up) in PORTS {
        let turn = length(k);
        frames.set(&port, about(turn, out, up), outward(turn));
        let glass = pane(
            [0.0, 0.0, z + 0.03],
            [2.0 * PORT; 2],
            window_card([0.10, 0.06, 0.04], 1, 1, 0.14, 0.01),
        );
        parts.extend(carried(
            vec![glass],
            about(turn, out, up),
            outward(turn),
            1.0,
        ));
    }
    parts.push(frames.part([0.0; 3], id_quat()));
    parts.extend(door());
    parts
}

/// The two halves of the round door, shut.
fn door() -> Vec<Generator> {
    const R: f32 = ROUND - 0.015;
    let z = FRONT + 0.22;
    // Half a circle over the floor, its middle the circle's own.
    let foot = (0.03 - MIDDLE) / R;
    let half = |r: f32, sign: f32| -> Vec<P> {
        let from = foot.asin();
        let mut path: Vec<P> = vec![[0.0, r * foot]];
        for i in 0..=11 {
            let turn = from + (PI / 2.0 - from) * i as f32 / 11.0;
            path.push([r * turn.cos(), r * turn.sin()]);
        }
        if sign < 0.0 {
            path.reverse();
        }
        path.iter().map(|&[x, y]| [sign * x, y]).collect()
    };
    [-1.0, 1.0]
        .into_iter()
        .map(|e: f32| {
            let mut leaf = Work::new();
            let outline: Vec<P> = half(R, e)
                .into_iter()
                .map(|[x, y]| [if x == 0.0 { e * 0.004 } else { x }, y])
                .collect();
            for z in [-0.032, 0.032] {
                leaf.sheet(Of::Door, &outline, z);
            }
            // Its meeting edge, the seams of its boards, and the straps.
            leaf.block(
                Of::Rind,
                [0.05, R * (1.0 - foot) - 0.02, 0.09],
                [e * 0.029, R * (1.0 + foot) / 2.0, 0.0],
            );
            for x in [0.28, 0.50, 0.72] {
                let top = (R * R - x * x).sqrt() - 0.02;
                let low = (R * foot).max(-top) + 0.01;
                leaf.block(
                    Of::Night,
                    [0.018, top - low, 0.070],
                    [e * x, (top + low) / 2.0, 0.0],
                );
            }
            for (y, side) in [(-0.52_f32, 1.0), (0.66, -1.0)] {
                let long = (R * R - y * y).sqrt() - 0.02;
                leaf.block(
                    GOLD,
                    [long - 0.16, 0.075, 0.080],
                    [e * (long + 0.16) / 2.0, y, 0.0],
                );
                // The strap ends in a curl.
                let curl: Vec<P> = (0..9)
                    .map(|i| {
                        let turn = side * (-PI / 2.0 + 0.62 * i as f32);
                        let r = 0.10 - 0.008 * i as f32;
                        [
                            e * (0.19 - r * turn.cos()),
                            y + side * 0.10 + r * turn.sin(),
                        ]
                    })
                    .collect();
                for z in [-0.040, 0.040] {
                    leaf.strap(GOLD, &curl, [0.030, 0.016], 0.010, z);
                }
            }
            leaf.coin(Of::Kit(Coat::Room), [0.155, 0.078], [e * 0.50, 0.14, 0.0]);
            for z in [-0.045, 0.045] {
                leaf.set(
                    Work::new().annulus(GOLD, [0.17, 0.045, 0.024], 12, 0.0),
                    [e * 0.50, 0.14, z],
                    id_quat(),
                );
                leaf.coin(GOLD, [0.045, 0.06], [e * 0.13, -0.10, 1.5 * z]);
            }
            let hinge = on(e * R, 0.02, z);
            hung(
                hinge,
                2.0,
                -e,
                Swing::Inward,
                Of::Iron,
                vec![leaf.part(on(0.0, MIDDLE, z), id_quat())],
            )
        })
        .collect()
}

/// What a toadstool's stem has on it without: the ribs of its flesh, which
/// spread to roots, the ragged skirt under its cap, shelves of fungus.
fn flesh() -> Vec<Generator> {
    let mut work = Work::new();
    let step = (360.0 - 2.0 * DOOR_SHARE) / LENGTHS as f32;
    for k in 0..=LENGTHS {
        let turn = DOOR_SHARE + step * k as f32;
        // Those by the door keep clear of the steps.
        let spread = if k == 0 || k == LENGTHS { 0.35 } else { 1.0 };
        let bow = 2.2 * jitter(k, 11);
        let at = |bow: f32, out: f32, up: f32, r: f32| {
            let [x, y, z] = about(turn + bow, out, up);
            [x, y, z, r]
        };
        work.cane(
            Of::Flesh,
            &[
                at(bow * spread, 4.28 + 0.45 * spread, -0.42, 0.20),
                at(bow * 0.6 * spread, 4.20 + 0.14 * spread, 0.12, 0.26),
                at(0.0, 4.16, 0.85, 0.20),
                at(-bow * 0.5, 4.13, 1.90, 0.155),
                at(0.0, 4.18, 2.95, 0.19),
            ],
        );
        if (1..LENGTHS).contains(&k) {
            // A thinner rib between two, where there is no window.
            let here = length(k - 1);
            if PORTS.iter().all(|port| port.0 != k - 1) && !(6..=7).contains(&k) {
                let at = |out: f32, up: f32, r: f32| {
                    let [x, y, z] = about(here + 1.5 * bow, out, up);
                    [x, y, z, r]
                };
                work.cane(
                    Of::Flesh,
                    &[
                        at(4.24, -0.30, 0.19),
                        at(4.07, 0.55, 0.12),
                        at(4.05, 2.95, 0.10),
                    ],
                );
            }
        }
    }
    // Shelves of fungus up the back and one side.
    for (i, (turn, up, r)) in [
        (152.0, 0.55, 0.42),
        (146.0, 0.98, 0.34),
        (154.0, 1.38, 0.38),
        (149.0, 1.80, 0.27),
        (118.0, 1.05, 0.36),
        (124.0, 1.50, 0.28),
        (290.0, 0.70, 0.34),
        (297.0, 1.08, 0.26),
    ]
    .into_iter()
    .enumerate()
    {
        let at = about(turn, 4.14, up);
        let lean = quat_mul(outward(turn), quat_x(0.10 * jitter(i, 2)));
        work.drum(Of::Wood, [r, 0.07], at, lean, 0.25);
        work.drum(
            CREAM,
            [r - 0.02, 0.05],
            plus(at, [0.0, -0.055, 0.0]),
            lean,
            0.0,
        );
        work.drum(
            Of::Ring,
            [r * 0.72, 0.05],
            plus(at, [0.0, 0.030, 0.0]),
            lean,
            0.3,
        );
    }
    let mut parts = vec![work.part([0.0; 3], id_quat())];
    for (k, turn) in [50.0_f32, 80.0, 137.0, 252.0, 311.0]
        .into_iter()
        .enumerate()
    {
        let reach = 1.15 + 0.2 * jitter(k, 9);
        // A root's own turn is from +X toward +Z.
        parts.push(root(
            (turn - 90.0).to_radians(),
            [4.12, 0.75],
            reach,
            0.27,
            k,
        ));
    }
    let mut rag = Work::new();
    let mut three = Work::new();
    for (i, (long, wide)) in [(0.20, 0.13), (0.11, 0.15), (0.16, 0.14)]
        .into_iter()
        .enumerate()
    {
        let mut one = Work::new();
        // Whole at the stem, torn at its hem.
        one.petal(
            CREAM,
            &[
                [3.95, 2.94, 0.232],
                [4.40, 2.85, 0.260],
                [4.72, 2.64, 0.278],
                [4.82, 2.47, 0.284 * wide / 0.15],
                [4.83, 2.47 - long, 0.0],
            ],
        );
        three.set(&one, [0.0; 3], quat_y(TAU * i as f32 / 54.0));
    }
    rag.round(&three, 18, 0.0);
    parts.push(rag.part(on(0.0, 0.0, 0.0), id_quat()));
    parts
}

// ---------------------------------------------------------------------------
// The cap
// ---------------------------------------------------------------------------

/// How far the cap reaches, and how high it goes over its rim.
const CAP: [f32; 2] = [5.66, 3.35];

/// The cap in a frame of its own, its foot the origin, which is then put on
/// a little askew: the skin and its warts, the gills that show under it, the
/// dormer.
fn cap() -> Vec<Generator> {
    let [a, b] = CAP;
    let skin = |t: f32| [a * t.cos(), b * t.sin()];
    let mut outline = vec![
        (0.0, 0.02),
        (4.10, 0.02),
        (5.24, -0.40),
        (5.50, -0.46),
        (5.66, -0.30),
        (a, 0.0),
    ];
    for t in [0.22_f32, 0.46, 0.72, 1.00, 1.30] {
        let [r, y] = skin(t);
        outline.push((r, y));
    }
    outline.push((0.0, b));
    let mut parts = vec![
        thrown(&outline, 36, [0.0; 3], Of::Scarlet),
        cut_round(
            &[
                (4.02, -0.06),
                (4.10, -0.04),
                (5.27, -0.45),
                (5.20, -0.50),
                (4.02, -0.061),
            ],
            36,
            [0.0; 3],
            Of::Bed,
        ),
    ];
    let mut work = Work::new();
    let mut gill = Work::new();
    gill.block_turned(
        Of::Gill,
        [1.28, 0.24, 0.030],
        [4.66, -0.36, 0.0],
        quat_z(-0.345),
    );
    work.round(&gill, 56, 0.0);
    // Its warts: rings of them, each a little heap of its own.
    let mut wart = Work::new();
    for (r, h, y, taper) in [(0.36, 0.10, 0.02, 0.30), (0.25, 0.08, 0.105, 0.55)] {
        wart.drum(CREAM, [r, h], [0.0, y, 0.0], id_quat(), taper);
    }
    let small = wart.scaled(0.62);
    let mut i = 0;
    for (t, n, from) in [
        (0.20_f32, 13, 0.2_f32),
        (0.52, 10, 0.5),
        (0.86, 7, 0.1),
        (1.18, 4, 0.7),
        (1.50, 1, 0.0),
    ] {
        for k in 0..n {
            i += 1;
            let turn = TAU * (k as f32 + 0.28 * jitter(i, 3)) / n as f32 + from;
            let t = t + 0.07 * jitter(i, 5);
            // Not where the dormer looks out.
            if (turn + PI / 2.0).sin().abs() < 0.24 && turn.sin() < 0.0 && t < 0.8 {
                continue;
            }
            let [r, y] = skin(t);
            let lean = (t.cos() / a).atan2(t.sin() / b);
            let way = quat_mul(quat_y(-turn), quat_z(-lean));
            work.set(
                if (k + n) % 3 == 1 { &small } else { &wart },
                [r * turn.cos(), y, r * turn.sin()],
                way,
            );
        }
    }
    parts.push(work.part([0.0; 3], id_quat()));
    parts.extend(carried(dormer(), [0.0, 1.22, -4.05], id_quat(), 1.0));
    parts
}

/// A round window in the cap, somebody still up behind it, under a violet
/// cap of its own.
fn dormer() -> Vec<Generator> {
    let mut work = Work::new();
    work.rod(Of::Flesh, [0.0, 0.0, 1.2], [0.0, 0.0, -1.05], 0.66, 0.0);
    work.annulus(Of::Rind, [0.56, 0.15, 0.14], 16, -1.07);
    work.coin(Of::Kit(Coat::Room), [0.50, 0.04], [0.0, 0.0, -1.045]);
    work.block(Of::Rind, [0.045, 1.0, 0.05], [0.0, 0.0, -1.085]);
    work.block(Of::Rind, [1.0, 0.045, 0.044], [0.0, 0.0, -1.085]);
    work.block(Of::Rind, [1.05, 0.07, 0.26], [0.0, -0.64, -1.13]);
    for x in [-0.34, -0.12, 0.10, 0.33] {
        work.drum(
            if x < 0.0 {
                Of::Kit(Coat::Blossom)
            } else {
                Of::Kit(Coat::Wisteria)
            },
            [0.10, 0.15],
            [x, -0.545, -1.17],
            id_quat(),
            0.5,
        );
    }
    let hat = [
        (0.0, -0.02),
        (0.55, -0.08),
        (0.92, -0.16),
        (0.97, -0.04),
        (0.80, 0.28),
        (0.42, 0.56),
        (0.0, 0.68),
    ];
    let mut spots = Work::new();
    for (i, turn) in [-2.5_f32, -1.9, -1.25, -0.7].into_iter().enumerate() {
        let [r, y] = if i % 2 == 0 {
            [0.80, 0.27]
        } else {
            [0.58, 0.45]
        };
        spots.drum(
            CREAM,
            [0.085, 0.06],
            [r * turn.cos(), y, r * turn.sin()],
            quat_mul(quat_y(-turn), quat_z(-0.75)),
            0.3,
        );
    }
    let mut parts = vec![work.part([0.0; 3], id_quat())];
    parts.extend(carried(
        vec![
            thrown(&hat, 20, [0.0; 3], Coat::VioletPaint),
            spots.part([0.0; 3], id_quat()),
        ],
        [0.0, 0.50, -0.55],
        quat_mul(quat_x(-0.10), quat_z(0.07)),
        1.0,
    ));
    parts
}

/// The stove's pipe where it has come out of the cap, with a little hat of
/// its own on, and the smoke.
fn chimney() -> Vec<Generator> {
    let foot = about(STOVE[0], STOVE[1], 0.0);
    let at = |dx: f32, y: f32, dz: f32, r: f32| [foot[0] + dx, FLOOR + y, foot[2] + dz, r];
    let run = [
        at(0.0, HIGH + 1.7, 0.0, 0.25),
        at(0.06, HIGH + 3.05, 0.0, 0.24),
        at(0.32, HIGH + 3.60, -0.05, 0.225),
        at(0.16, HIGH + 4.25, -0.06, 0.215),
        at(0.24, HIGH + 4.65, -0.05, 0.21),
    ];
    let [x, y, z, _] = run[4];
    let hat = [
        (0.0, 0.10),
        (0.34, 0.02),
        (0.40, 0.06),
        (0.30, 0.22),
        (0.0, 0.34),
    ];
    let mut work = Work::new();
    for (i, [x, y, z, r]) in [run[1], run[3]].into_iter().enumerate() {
        work.drum(
            GOLD,
            [r + 0.025, 0.07],
            [x, y, z],
            quat_z(0.1 * (1.0 - 2.0 * i as f32)),
            0.0,
        );
    }
    for turn in [0.4_f32, 2.5, 4.6] {
        let [dx, dz] = [0.16 * turn.cos(), 0.16 * turn.sin()];
        work.rod(
            Of::Iron,
            [x + dx, y - 0.05, z + dz],
            [x + dx, y + 0.24, z + dz],
            0.018,
            0.0,
        );
    }
    vec![
        limb(&run, [14, 4], Of::Clay),
        tipped(
            thrown(&hat, 16, [x, y + 0.14, z], Coat::VioletPaint),
            quat_z(0.12),
        ),
        work.part([0.0; 3], id_quat()),
        fx::chimney_smoke([x, y + 0.40, z], 0x70AD),
    ]
}

/// The room over the stair, seen from without: a bay that has grown out of
/// the stem behind, under a small cap.
fn bay() -> Vec<Generator> {
    let turn = length(6);
    let at = |up: f32| about(turn, 4.64, up);
    let mut parts = vec![firm(drum(0.88, 1.50, 20, at(2.0), Of::Flesh))];
    let mut work = Work::new();
    for (r, h, y, taper) in [(0.88, 0.45, 1.03, 0.30), (0.61, 0.55, 0.53, 0.72)] {
        work.drum(Of::Flesh, [r, h], at(y), quat_x(PI), taper);
    }
    let mut window = Work::new();
    window.annulus(Of::Rind, [0.38, 0.12, 0.14], 14, 0.0);
    window.coin(Of::Kit(Coat::Room), [0.34, 0.05], [0.0, 0.0, 0.0]);
    window.block(Of::Rind, [0.04, 0.68, 0.05], [0.0, 0.0, -0.02]);
    window.block(Of::Rind, [0.68, 0.04, 0.044], [0.0, 0.0, -0.02]);
    let [x, y, z] = at(1.98);
    let (sin, cos) = (turn - 6.0).to_radians().sin_cos();
    window.block(Of::Rind, [0.86, 0.07, 0.24], [0.0, -0.45, -0.08]);
    for (i, x) in [-0.30, -0.10, 0.11, 0.31].into_iter().enumerate() {
        let coat = [Coat::Wisteria, Coat::Leaf, Coat::Blossom, Coat::Wisteria][i];
        window.drum(
            Of::Kit(coat),
            [0.10, 0.14],
            [x, -0.36, -0.10],
            id_quat(),
            0.5,
        );
    }
    work.set(
        &window,
        [x + 0.865 * sin, y, z - 0.865 * cos],
        outward(turn - 6.0),
    );
    parts.push(work.part([0.0; 3], id_quat()));
    let hat = [
        (0.0, -0.10),
        (0.86, -0.05),
        (1.10, -0.12),
        (1.16, 0.0),
        (0.94, 0.28),
        (0.48, 0.47),
        (0.0, 0.53),
    ];
    parts.push(thrown(&hat, 24, about(turn, 4.90, 2.80), Coat::VioletPaint));
    parts
}

// ---------------------------------------------------------------------------
// The room
// ---------------------------------------------------------------------------

/// The floor, the foot of the wall in boards, the painted night over it, the
/// roots that hold it up, and the gills.
fn shell() -> Vec<Generator> {
    let mut parts = vec![
        firm(drum(3.96, 0.12, 24, on(0.0, -0.045, 0.0), Of::Boards)),
        firm(drum(4.10, 0.14, 24, on(0.0, HIGH + 0.07, 0.0), Of::Bed)),
        // What carries the cap, for whoever lands on it.
        firm(drum(4.55, 1.50, 20, on(0.0, HIGH + 0.94, 0.0), Of::Bed)),
        firm(drum(3.30, 1.00, 16, on(0.0, HIGH + 2.16, 0.0), Of::Bed)),
    ];
    let wide = 1.97;
    let mut work = Work::new();
    let mut star = Work::new();
    star.sheet(GOLD, &star_of(0.085, 5), 0.0);
    let mut small = Work::new();
    small.sheet(GOLD, &star_of(0.045, 4), 0.0);
    for k in 0..LENGTHS {
        let turn = length(k);
        parts.push(firm(tipped(
            slab(
                [wide, 0.82, 0.05],
                about(turn, WITHIN - 0.015, 0.41),
                Of::Wainscot,
            ),
            inward(turn),
        )));
        work.block_turned(
            Of::Rind,
            [wide - 0.11, 0.07, 0.11],
            about(turn, WITHIN - 0.03, 0.845),
            inward(turn),
        );
        // The night, with its stars.
        work.block_turned(
            Of::Night,
            [wide - 0.10, 0.52, 0.03],
            about(turn, WITHIN - 0.01, HIGH - 0.26),
            inward(turn),
        );
        work.block_turned(
            GOLD,
            [wide - 0.11, 0.025, 0.05],
            about(turn, WITHIN - 0.015, HIGH - 0.53),
            inward(turn),
        );
        for i in 0..3 {
            let across = 13.0 * (i as f32 - 1.0) + 2.5 * jitter(3 * k + i, 4);
            let near = (WITHIN - 0.031) / across.to_radians().cos();
            work.set(
                if (i + k) % 3 == 1 { &star } else { &small },
                about(
                    turn + across,
                    near - 0.006,
                    HIGH - 0.24 - 0.10 * jitter(3 * k + i, 8),
                ),
                inward(turn),
            );
        }
    }
    // The front has the same, over the door and beside it.
    let z = FRONT + DEEP;
    work.block(
        Of::Night,
        [2.98, 0.52, 0.03],
        on(0.0, HIGH - 0.26, z + 0.01),
    );
    work.block(GOLD, [2.96, 0.025, 0.05], on(0.0, HIGH - 0.53, z + 0.015));
    for (x, y) in [
        (-1.1_f32, 0.20),
        (-0.62, 0.34),
        (-0.2, 0.18),
        (0.25, 0.30),
        (0.7, 0.22),
        (1.12, 0.36),
    ] {
        work.set(
            if x.abs() < 0.3 { &star } else { &small },
            on(x, HIGH - y, z + 0.033),
            id_quat(),
        );
    }
    // Roots in the corners, which go over into the gills.
    let step = (360.0 - 2.0 * DOOR_SHARE) / LENGTHS as f32;
    for k in 0..=LENGTHS {
        let turn = DOOR_SHARE + step * k as f32;
        let at = |bow: f32, out: f32, up: f32, r: f32| {
            let [x, y, z] = about(turn + bow, out, up);
            [x, y, z, r]
        };
        let bow = 1.6 * jitter(k, 13);
        work.cane(
            Of::Rind,
            &[
                at(0.0, 3.80, -0.02, 0.15),
                at(bow, 3.82, 1.10, 0.095),
                at(-bow, 3.80, 2.55, 0.085),
                at(0.0, 3.48, HIGH - 0.10, 0.075),
            ],
        );
    }
    let mut gills = Work::new();
    gills.block(Of::Gill, [2.95, 0.20, 0.026], [2.20, -0.09, 0.0]);
    let mut short = Work::new();
    short.block(Of::Gill, [1.60, 0.14, 0.022], [2.88, -0.06, 0.0]);
    gills.set(&short, [0.0; 3], quat_y(TAU / 72.0));
    let mut all = Work::new();
    all.round(&gills, 36, 0.0);
    all.drum(Of::Gill, [0.78, 0.16], [0.0, -0.07, 0.0], id_quat(), 0.0);
    work.set(&all, on(0.0, HIGH, 0.0), id_quat());
    parts.push(work.part([0.0; 3], id_quat()));
    parts
}

/// A star of `n` points, `r` from its middle to each.
fn star_of(r: f32, n: usize) -> Vec<P> {
    (0..2 * n)
        .map(|i| {
            let turn = PI * i as f32 / n as f32 + PI / 2.0;
            let r = if i.is_multiple_of(2) { r } else { r * 0.42 };
            [r * turn.cos(), r * turn.sin()]
        })
        .collect()
}

/// Glow-worms: threads from the gills with beads of light on them, and the
/// lamp in the middle of the room.
fn glowworms() -> Vec<Generator> {
    let mana = Of::Kit(Coat::Mana);
    let thread = |long: f32, beads: usize| {
        let mut work = Work::new();
        work.block(Of::Gill, [0.010, long, 0.010], [0.0, -long / 2.0, 0.0]);
        for i in 0..beads {
            let y = -long + 0.13 * i as f32;
            let r = 0.026 - 0.005 * i as f32;
            work.drum(mana, [r, 2.2 * r], [0.0, y, 0.0], id_quat(), 0.25);
        }
        work
    };
    let kinds = [
        thread(0.34, 3),
        thread(0.56, 4),
        thread(0.78, 4),
        thread(0.22, 2),
    ];
    let mut work = Work::new();
    for i in 0..46 {
        let turn = 137.5 * i as f32;
        let out = 0.95 + 2.45 * ((i as f32 + 0.5) / 46.0).sqrt();
        // Not where one goes in and out, nor up the stair.
        let way = turn.rem_euclid(360.0);
        let low = (200.0..290.0).contains(&way) || !(24.0..336.0).contains(&way);
        let kind = if low { 3 } else { i % 4 };
        work.set(&kinds[kind], about(turn, out, HIGH - 0.02), id_quat());
    }
    // A root bent to a ring, on three cords, candles round it.
    let hub = on(0.0, 2.34, 0.0);
    let mut parts = vec![hoop([0.66, 0.045], [7, 20], hub, Coat::Bark)];
    for i in 0..3 {
        let turn = TAU * i as f32 / 3.0 + 0.5;
        let [x, z] = [0.66 * turn.cos(), 0.66 * turn.sin()];
        work.rod(
            Of::Kit(Coat::Rope),
            plus(hub, [x, 0.0, z]),
            [0.0, FLOOR + HIGH - 0.10, 0.0],
            0.012,
            0.0,
        );
    }
    let mut light = Work::new();
    light.drum(CREAM, [0.035, 0.13], [0.66, 0.10, 0.0], id_quat(), 0.15);
    light.drum(Of::Iron, [0.06, 0.02], [0.66, 0.045, 0.0], id_quat(), 0.0);
    light.drum(
        Of::Kit(Coat::Candle),
        [0.018, 0.07],
        [0.66, 0.205, 0.0],
        id_quat(),
        0.7,
    );
    let mut ring = Work::new();
    ring.round(&light, 6, 0.2);
    work.set(&ring, hub, id_quat());
    parts.push(work.part([0.0; 3], id_quat()));
    parts.extend(lantern(
        plus(hub, [0.0, 0.42, 0.0]),
        0.62,
        Some(Lamp::Bulb { over: 2.8 }),
    ));
    parts.push(rod(
        plus(hub, [0.0, 0.40, 0.0]),
        on(0.0, HIGH - 0.10, 0.0),
        [0.014; 2],
        Of::Iron,
    ));
    parts
}

/// The stair along the wall, the landing it winds up to, its rail of bent
/// wood, and the very small door up there.
fn stair() -> Vec<Generator> {
    const STEPS: [f32; 4] = [283.0, 270.0, 257.0, 244.0];
    const RISE: f32 = 0.28;
    const INNER: f32 = 2.70;
    let mut parts = Vec::new();
    let mut work = Work::new();
    let middle = (INNER + WITHIN) / 2.0 + 0.02;
    let deep = WITHIN - INNER + 0.06;
    let mut step = |turn: f32, wide: f32, top: f32| {
        let turned = outward(turn);
        parts.push(firm(tipped(
            slab(
                [wide, top - 0.04, deep],
                about(turn, middle, top / 2.0 - 0.02),
                Of::Plaster,
            ),
            turned,
        )));
        parts.push(firm(tipped(
            slab(
                [wide + 0.06, 0.06, deep + 0.04],
                about(turn, middle - 0.03, top - 0.03),
                Of::Wood,
            ),
            turned,
        )));
    };
    for (i, turn) in STEPS.into_iter().enumerate() {
        step(turn, 0.90 - 0.012 * i as f32, RISE * (i + 1) as f32);
    }
    step(226.5, 1.24, LANDING);
    step(206.0, 1.22, LANDING - 0.006);
    // A glow-worm in a jar at every step, and casks under the landing.
    for (i, turn) in STEPS.into_iter().enumerate() {
        let up = RISE * (i + 1) as f32 - 0.15;
        let at = about(turn, INNER - 0.03, up);
        work.set(
            Work::new().coin(Of::Rind, [0.065, 0.05], [0.0; 3]).coin(
                Of::Kit(Coat::Mana),
                [0.042, 0.05],
                [0.0, 0.0, -0.01],
            ),
            at,
            inward(turn),
        );
    }
    let mut cask = Work::new();
    cask.coin(Of::Rind, [0.34, 0.16], [0.0; 3]);
    cask.coin(Of::Ring, [0.30, 0.16], [0.0, 0.0, -0.008]);
    cask.annulus(Of::Iron, [0.33, 0.035, 0.05], 14, -0.075);
    for x in [-0.15, 0.0, 0.15] {
        cask.block(Of::Rind, [0.012, 0.54, 0.02], [x, 0.0, -0.085]);
    }
    cask.rod(GOLD, [0.0, -0.18, -0.06], [0.0, -0.18, -0.20], 0.022, 0.0);
    cask.block(GOLD, [0.09, 0.025, 0.025], [0.0, -0.135, -0.17]);
    for turn in [234.0, 217.5, 201.0] {
        work.set(&cask, about(turn, INNER - 0.045, 0.52), inward(turn));
    }
    // The rail.
    let rail = |turn: f32| {
        let up = ((288.0 - turn) / 13.0 * RISE).clamp(0.10, LANDING);
        about(
            turn,
            INNER + 0.05,
            up + 0.92 + 0.02 * jitter(turn as usize, 1),
        )
    };
    let path: Vec<[f32; 4]> = [
        291.0, 284.0, 270.0, 257.0, 244.0, 231.0, 216.0, 203.0, 196.0,
    ]
    .into_iter()
    .map(|turn| {
        let [x, y, z] = rail(turn);
        [x, y, z, 0.040]
    })
    .collect();
    work.cane(Of::Rind, &path);
    for (i, turn) in [
        290.0, 281.0, 268.0, 255.0, 242.0, 231.0, 220.0, 209.0, 197.0,
    ]
    .into_iter()
    .enumerate()
    {
        let head = rail(turn);
        let up = [0.0, RISE, 2.0 * RISE, 3.0 * RISE, 4.0 * RISE, LANDING][i.min(5)];
        let foot = about(turn + 1.5 * jitter(i, 6), INNER + 0.05, up - 0.02);
        let thick = if i == 0 { 0.055 } else { 0.024 };
        work.rod(Of::Rind, foot, head, thick, 0.15);
    }
    // Across the far end as well.
    let [end, wall] = [about(194.5, INNER + 0.05, 0.0), about(194.5, WITHIN, 0.0)];
    for y in [LANDING + 0.50, LANDING + 0.92] {
        work.rod(
            Of::Rind,
            plus(end, [0.0, y, 0.0]),
            plus(wall, [0.0, y, 0.0]),
            0.032,
            0.0,
        );
    }
    // The door, for somebody small.
    let turn = length(6);
    let mut small = Work::new();
    small.annulus(Of::Rind, [0.62, 0.15, 0.14], 18, 0.0);
    small.coin(Of::Door, [0.58, 0.06], [0.0; 3]);
    for x in [-0.24, 0.0, 0.24] {
        small.block(Of::Night, [0.016, 1.06, 0.02], [x, 0.0, -0.026]);
    }
    small.coin(Of::Kit(Coat::Candle), [0.11, 0.06], [0.0, 0.20, -0.012]);
    let mut eye = Work::new();
    eye.annulus(GOLD, [0.125, 0.035, 0.03], 10, 0.0);
    small.set(&eye, [0.0, 0.20, -0.035], id_quat());
    small.coin(GOLD, [0.040, 0.10], [0.36, -0.06, -0.03]);
    let mut raised = Work::new();
    raised.set(&small, [0.0; 3], id_quat());
    work.set(
        &raised,
        about(turn, WITHIN - 0.02, LANDING + 0.60),
        inward(turn),
    );
    // And their boots.
    let mut boot = Work::new();
    boot.drum(Of::Clay, [0.042, 0.17], [0.0, 0.105, 0.02], id_quat(), 0.0);
    boot.block(Of::Clay, [0.075, 0.07, 0.15], [0.0, 0.045, -0.035]);
    boot.block(Of::Rind, [0.082, 0.02, 0.165], [0.0, 0.010, -0.032]);
    for (by, lean) in [(-7.4, 0.25), (-5.2, -0.15)] {
        work.set(
            &boot,
            about(turn + by, 3.38, LANDING),
            quat_mul(inward(turn), quat_y(lean)),
        );
    }
    parts.push(work.part([0.0; 3], id_quat()));
    parts
}

/// The bar: birch rods before it, a top of sliced wood, what stands on it
/// and behind it.
fn bar() -> Vec<Generator> {
    const PIECES: usize = 4;
    const TOP: f32 = 1.06;
    let [from, to] = BAR;
    let share = (to - from) / PIECES as f32;
    let mut parts = Vec::new();
    for i in 0..PIECES {
        let turn = from + share * (i as f32 + 0.5);
        let hair = 0.005 * (i % 2) as f32;
        parts.push(firm(tipped(
            slab(
                [0.84, TOP - 0.05, 0.36],
                about(turn, BAR_OUT + 0.02, (TOP - 0.05) / 2.0),
                Of::Ring,
            ),
            inward(turn),
        )));
        parts.push(firm(tipped(
            slab(
                [0.95, 0.07, 0.62],
                about(turn, BAR_OUT, TOP - 0.035 - hair),
                Of::Wood,
            ),
            inward(turn),
        )));
    }
    let mut work = Work::new();
    for i in 0..27 {
        let turn = from - 3.0 + (to - from + 6.0) * i as f32 / 26.0;
        let birch = i % 4 == 2;
        let lean = 0.5 * jitter(i, 2);
        let out = BAR_OUT - 0.185;
        work.rod(
            if birch { CREAM } else { Of::Rind },
            about(turn + lean, out, 0.02),
            about(turn - lean, out, TOP - 0.07),
            0.050,
            0.12,
        );
        if birch {
            for y in [0.26, 0.55, 0.78] {
                work.drum(
                    Of::Rind,
                    [0.0515, 0.035 + 0.02 * jitter(i, 6)],
                    about(turn + lean * (1.0 - 2.0 * y), out, y + 0.05 * jitter(i, 4)),
                    id_quat(),
                    0.0,
                );
            }
        } else if i % 4 == 0 {
            work.drum(
                Of::Kit(Coat::Mana),
                [0.022, 0.05],
                about(turn, out - 0.075, TOP - 0.13),
                id_quat(),
                0.3,
            );
        }
    }
    // Mugs, a cheese under its cut, and the jug.
    for (i, turn) in [121.0, 126.0, 168.0].into_iter().enumerate() {
        work.set(
            &mug(),
            about(turn, BAR_OUT - 0.10 + 0.06 * i as f32, TOP),
            quat_y(1.9 * i as f32),
        );
    }
    let cheese = about(156.0, BAR_OUT, TOP);
    work.drum(
        Of::Wood,
        [0.20, 0.03],
        plus(cheese, [0.0, 0.015, 0.0]),
        id_quat(),
        0.0,
    );
    work.drum(
        Of::Kit(Coat::Paper),
        [0.145, 0.10],
        plus(cheese, [0.0, 0.08, 0.0]),
        id_quat(),
        0.0,
    );
    work.block_turned(
        Of::Ring,
        [0.02, 0.06, 0.24],
        plus(cheese, [0.13, 0.13, 0.05]),
        quat_mul(quat_y(0.6), quat_x(0.15)),
    );
    // Shelves on two lengths of the wall, and what is kept on them.
    for (n, k) in [3, 4].into_iter().enumerate() {
        let turn = length(k);
        let mut shelf = Work::new();
        for (row, y) in [1.22, 1.68, 2.14].into_iter().enumerate() {
            shelf.block(Of::Wood, [1.62, 0.045, 0.24], [0.0, y - 0.0225, 0.0]);
            for x in [-0.62, 0.62] {
                shelf.block(Of::Rind, [0.05, 0.14, 0.18], [x, y - 0.115, 0.03]);
            }
            for i in 0..7 {
                let j = i + 7 * row + 21 * n;
                let x = -0.66 + 0.22 * i as f32 + 0.03 * jitter(j, 1);
                shelf.set(&jar(j % 6), [x, y, 0.02 * jitter(j, 3)], id_quat());
            }
        }
        work.set(&shelf, about(turn, WITHIN - 0.13, 0.0), inward(turn));
    }
    parts.push(work.part([0.0; 3], id_quat()));
    // Two casks on their cradle between the shelves and the landing.
    for (i, x) in [-0.31, 0.31].into_iter().enumerate() {
        let turn = length(5) - 2.0;
        let put = |z: f32| {
            plus(
                about(turn, 3.30, 0.52),
                crate::making::turned(inward(turn), [x, 0.0, z]),
            )
        };
        for z in [-0.26, 0.26] {
            parts.push(rod(put(0.0), put(z), [0.29, 0.24], Of::Wood));
        }
        for z in [-0.18, 0.18] {
            parts.push(rod(put(z - 0.02), put(z + 0.02), [0.268; 2], Of::Iron));
        }
        parts.push(rod(put(-0.25), put(-0.38), [0.022; 2], GOLD));
        parts.push(firm(tipped(
            slab(
                [0.10 + 0.01 * i as f32, 0.30, 0.44],
                plus(put(0.0), [0.0, -0.37, 0.0]),
                Of::Ring,
            ),
            inward(turn),
        )));
    }
    parts.push(lit(
        boss(
            [0.10, 0.13, 0.10],
            [8, 10],
            about(182.0, BAR_OUT, TOP + 0.14),
            Coat::Mana,
        ),
        Lamp::Bulb { over: 1.3 },
    ));
    parts.extend(ringed(
        &[(0.13, 0.0), (0.13, 0.03), (0.05, 0.05)],
        12,
        about(182.0, BAR_OUT, TOP),
        Of::Rind,
    ));
    parts.push(keeper(
        about(147.0, 2.92, 0.0),
        1.0,
        ThemeArchetype::Fantasy,
        0x70AD,
    ));
    parts
}

/// A wooden mug with foam on it.
fn mug() -> Work {
    let mut work = Work::new();
    work.drum(Of::Ring, [0.055, 0.14], [0.0, 0.07, 0.0], id_quat(), 0.12);
    work.drum(CREAM, [0.046, 0.03], [0.0, 0.140, 0.0], id_quat(), 0.2);
    work.drum(Of::Iron, [0.056, 0.014], [0.0, 0.035, 0.0], id_quat(), 0.0);
    work.block(Of::Ring, [0.016, 0.085, 0.02], [0.088, 0.075, 0.0]);
    for y in [0.040, 0.110] {
        work.block(Of::Ring, [0.05, 0.016, 0.018], [0.066, y, 0.0]);
    }
    work
}

/// What is on the shelves, by number: bottles, jars, a little of it alight.
fn jar(i: usize) -> Work {
    let mut work = Work::new();
    let mut up = |coat: Of, r: f32, [y0, y1]: [f32; 2], taper: f32| {
        work.drum(
            coat,
            [r, y1 - y0],
            [0.0, (y0 + y1) / 2.0, 0.0],
            id_quat(),
            taper,
        );
    };
    match i {
        0 => {
            up(Of::Kit(Coat::VioletPaint), 0.065, [0.0, 0.16], 0.1);
            up(Of::Kit(Coat::VioletPaint), 0.025, [0.15, 0.27], 0.0);
            up(Of::Wood, 0.020, [0.265, 0.30], 0.0);
        }
        1 => {
            up(Of::Kit(Coat::Mana), 0.055, [0.012, 0.11], 0.0);
            up(Of::Iron, 0.060, [0.0, 0.015], 0.0);
            up(Of::Ring, 0.058, [0.11, 0.15], 0.0);
        }
        2 => {
            up(Of::Clay, 0.075, [0.0, 0.13], 0.0);
            up(Of::Clay, 0.060, [0.13, 0.18], 0.0);
            up(Of::Kit(Coat::Paper), 0.068, [0.18, 0.20], 0.2);
        }
        3 => {
            up(Of::Door, 0.050, [0.0, 0.20], 0.0);
            up(Of::Door, 0.050, [0.20, 0.25], 0.6);
            up(Of::Wood, 0.018, [0.25, 0.30], 0.0);
        }
        4 => {
            up(CREAM, 0.085, [0.0, 0.05], 0.0);
            up(Of::Scarlet, 0.080, [0.05, 0.12], 0.7);
        }
        _ => {
            up(Of::Kit(Coat::AmethystGem), 0.060, [0.0, 0.10], 0.0);
            up(Of::Kit(Coat::AmethystGem), 0.060, [0.10, 0.17], 0.65);
            up(GOLD, 0.024, [0.165, 0.21], 0.0);
        }
    }
    work
}

/// The stove: a clay toadstool with a fire in its stem.
fn stove() -> Vec<Generator> {
    let [turn, out] = STOVE;
    let foot = about(turn, out, 0.0);
    let pot = [
        (0.0, 0.0),
        (0.54, 0.0),
        (0.58, 0.16),
        (0.47, 0.50),
        (0.42, 0.86),
        (0.42, 1.02),
        (0.66, 0.98),
        (0.70, 1.08),
        (0.52, 1.36),
        (0.20, 1.52),
        (0.0, 1.54),
    ];
    let mut parts = vec![
        firm(drum(0.44, 1.20, 12, plus(foot, [0.0, 0.60, 0.0]), Of::Clay)),
        thrown(&pot, 22, foot, Of::Clay),
        firm(drum(
            0.86,
            0.06,
            20,
            plus(foot, [-0.10, 0.03, 0.0]),
            Coat::Rock,
        )),
        rod(
            plus(foot, [0.0, 1.45, 0.0]),
            on(foot[0], HIGH + 0.05, foot[2]),
            [0.13, 0.12],
            Of::Iron,
        ),
    ];
    let mut work = Work::new();
    // Its mouth: a round arch of bricks about the dark, and the coals.
    let r = 0.20;
    let mut arch: Vec<P> = vec![[r, -0.20]];
    for i in 0..=8 {
        let turn = PI * i as f32 / 8.0;
        arch.push([r * turn.cos(), r * turn.sin()]);
    }
    arch.push([-r, -0.20]);
    work.sheet(Of::Iron, &arch, -0.492);
    work.strap(Of::Ring, &arch, [0.075; 2], 0.10, -0.49);
    work.block(Of::Ring, [0.56, 0.05, 0.26], [0.0, -0.225, -0.56]);
    for (i, x) in [-0.11, 0.0, 0.10].into_iter().enumerate() {
        work.block_turned(
            Of::Rind,
            [0.06, 0.06, 0.20],
            [x, -0.165 + 0.02 * (i % 2) as f32, -0.57],
            quat_y(0.5 * jitter(i, 2)),
        );
    }
    let mut spots = Work::new();
    for (i, by) in [-1.9_f32, -0.9, 0.0, 0.95, 1.8].into_iter().enumerate() {
        let way = -PI / 2.0 + by;
        let [r, y] = if i % 2 == 0 {
            [0.60, 0.77]
        } else {
            [0.40, 0.95]
        };
        spots.drum(
            CREAM,
            [0.075, 0.035],
            [r * way.cos(), y, r * way.sin()],
            quat_mul(quat_y(-way), quat_z(-0.75)),
            0.3,
        );
    }
    work.set(&spots, [0.0; 3], id_quat());
    for y in [1.10, 1.45] {
        work.drum(GOLD, [0.145, 0.04], [0.0, y + 0.2, 0.0], id_quat(), 0.0);
    }
    parts.push(work.part(plus(foot, [0.0, 0.50, 0.0]), inward(turn)));
    parts.push(
        Fire::of(Blaze::Torch, 0.34)
            .on(0.09)
            .smokeless()
            .lit(Lamp::Fire { over: 1.9 })
            .at(plus(about(turn, out - 0.57, 0.0), [0.0, 0.37, 0.0]), 0x70AE),
    );
    parts
}

/// A table sliced from a trunk, on its own stump; gives its top.
fn table(at: [f32; 3], r: f32) -> Vec<Generator> {
    const TOP: f32 = 0.74;
    let mut work = Work::new();
    work.set(&slice(r, 0.085), [0.0, TOP, 0.0], id_quat());
    for i in 0..4 {
        let turn = TAU * i as f32 / 4.0 + 0.5;
        let on = |out: f32, y: f32, r: f32| [out * turn.cos(), y, out * turn.sin(), r];
        work.cane(
            Of::Rind,
            &[
                on(0.30, 0.02, 0.045),
                on(0.17, 0.16, 0.075),
                on(0.12, 0.60, 0.05),
            ],
        );
    }
    vec![
        firm(drum(
            r - 0.03,
            0.06,
            16,
            plus(at, [0.0, TOP - 0.06, 0.0]),
            Of::Rind,
        )),
        firm(drum(0.15, 0.66, 12, plus(at, [0.0, 0.33, 0.0]), Of::Rind)),
        work.part(at, id_quat()),
    ]
}

/// A seat on a toadstool at `at`, looking the way `turn` turns it.
fn perch(at: [f32; 3], turn: Fp4, high: f32) -> Vec<Generator> {
    // What is solid of it stands within its stem.
    vec![
        firm(drum(
            0.085,
            high - 0.10,
            10,
            plus(at, [0.0, (high - 0.06) / 2.0, 0.0]),
            Coat::Cream,
        )),
        tipped(seat(plus(at, [0.0, high, 0.0]), 1), turn),
    ]
}

/// A log along the wall at `turn`, with moss on it to sit in: two places.
fn log(turn: f32) -> Vec<Generator> {
    const LONG: f32 = 1.46;
    let mut parts = vec![
        firm(slab([LONG, 0.36, 0.36], [0.0, 0.18, 0.0], Of::Rind)),
        rod(
            [-LONG / 2.0 - 0.05, 0.22, 0.0],
            [LONG / 2.0 + 0.05, 0.22, 0.0],
            [0.215, 0.215],
            Of::Rind,
        ),
        firm(slab(
            [LONG - 0.06, 0.10, 0.40],
            [0.0, 0.42, -0.01],
            Coat::Moss,
        )),
        seat([0.0, 0.47, -0.02], 2),
    ];
    for e in [-1.0, 1.0] {
        for (r, out, coat) in [
            (0.195, 0.058, Of::Wood),
            (0.12, 0.062, Of::Ring),
            (0.095, 0.066, Of::Wood),
        ] {
            parts.push(rod(
                [e * (LONG / 2.0), 0.22, 0.0],
                [e * (LONG / 2.0 + out), 0.22, 0.0],
                [r; 2],
                coat,
            ));
        }
    }
    carried(parts, about(turn, 3.44, 0.0), inward(turn), 1.0)
}

/// The tables with what is on them, and where one sits.
fn company() -> Vec<Generator> {
    let mut parts = Vec::new();
    let mut work = Work::new();
    let red = stool(0.46, Of::Scarlet);
    let violet = stool(0.46, Of::Kit(Coat::VioletPaint));
    for (n, (log_at, turn, out, stools)) in [
        (length(0), 41.0, 2.50, [(86.0, 1.0), (172.0, 0.95)]),
        (length(10), 319.0, 2.50, [(-86.0, 1.0), (-172.0, 0.95)]),
    ]
    .into_iter()
    .enumerate()
    {
        parts.extend(log(log_at));
        let at = about(turn, out, 0.0);
        parts.extend(table(at, 0.48));
        for (i, (way, off)) in stools.into_iter().enumerate() {
            // From the table, by degrees from the front as all else.
            let (s, c) = f32::to_radians(way).sin_cos();
            let foot = plus(at, [0.76 * off * s, 0.0, -0.76 * off * c]);
            parts.extend(perch(foot, quat_y(PI - f32::to_radians(way) + PI), 0.46));
            work.set(
                if (i + n) % 2 == 0 { &red } else { &violet },
                foot,
                quat_y(i as f32),
            );
        }
        let top = plus(at, [0.0, 0.74, 0.0]);
        for (i, [x, z]) in [[-0.24, 0.14], [0.22, -0.18]].into_iter().enumerate() {
            work.set(
                &mug(),
                plus(top, [x, 0.0, z]),
                quat_y(2.2 * i as f32 + n as f32),
            );
        }
        // A plate each, with a tart and with a few berries.
        for (i, [x, z]) in [[0.20, 0.20], [-0.20, -0.20]].into_iter().enumerate() {
            let plate = plus(top, [x, 0.0, z]);
            work.drum(
                Of::Clay,
                [0.10, 0.016],
                plus(plate, [0.0, 0.008, 0.0]),
                quat_x(PI),
                0.3,
            );
            if i == n {
                work.drum(
                    Of::Wood,
                    [0.062, 0.04],
                    plus(plate, [0.0, 0.034, 0.0]),
                    quat_x(PI),
                    0.25,
                );
                work.drum(
                    Of::Kit(Coat::AmethystGem),
                    [0.050, 0.014],
                    plus(plate, [0.0, 0.056, 0.0]),
                    id_quat(),
                    0.3,
                );
            } else {
                for k in 0..4 {
                    let turn = 1.7 * k as f32;
                    work.drum(
                        Of::Scarlet,
                        [0.022, 0.035],
                        plus(plate, [0.035 * turn.cos(), 0.032, 0.035 * turn.sin()]),
                        id_quat(),
                        0.4,
                    );
                }
            }
        }
        parts.extend(candle(plus(top, [0.02, 0.0, 0.02]), 0.17, None));
    }
    // At the bar, higher ones; and one drawn up to the stove.
    let tall = stool(0.72, Of::Scarlet);
    for turn in [122.0, 145.0, 168.0] {
        let foot = about(turn, 1.50, 0.0);
        parts.extend(perch(foot, outward(turn), 0.72));
        work.set(&tall, foot, quat_y(turn));
    }
    let foot = about(62.0, 2.92, 0.0);
    let [sx, _, sz] = about(STOVE[0], STOVE[1] - 0.4, 0.0);
    let look = (foot[0] - sx).atan2(foot[2] - sz);
    parts.extend(perch(foot, quat_y(look), 0.46));
    work.set(&violet, foot, id_quat());
    // A rug in rings.
    for (i, (r, coat)) in [
        (1.22, Of::Night),
        (1.14, Of::Kit(Coat::VioletPaint)),
        (0.84, GOLD),
        (0.80, Of::Night),
        (0.46, Of::Clay),
    ]
    .into_iter()
    .enumerate()
    {
        let up = 0.018 + 0.0035 * i as f32;
        work.drum(coat, [r, 0.012], on(0.0, up, 0.02), id_quat(), 0.0);
    }
    let mut rays = Work::new();
    rays.sheet_turned(CREAM, &star_of(0.11, 5), [0.99, 0.0, 0.0], quat_x(PI / 2.0));
    let mut ring = Work::new();
    ring.round(&rays, 10, 0.3);
    ring.sheet_turned(GOLD, &star_of(0.36, 8), [0.0, 0.016, 0.0], quat_x(PI / 2.0));
    work.set(&ring, on(0.0, 0.030, 0.02), id_quat());
    parts.push(work.part([0.0; 3], id_quat()));
    parts.extend(cat(about(106.0, 3.35, 0.0), 2.4, 0.42));
    parts
}

// ---------------------------------------------------------------------------
// Before the house
// ---------------------------------------------------------------------------

/// The crook by the steps with the lantern and the sign, a table in the
/// open, small folk of the same kind about its foot.
fn before() -> Vec<Generator> {
    let mut parts = Vec::new();
    let post = [-2.05, 0.0, -4.62];
    let on = |x: f32, y: f32, z: f32, r: f32| [post[0] + x, y, post[2] + z, r];
    parts.push(limb(
        &[
            on(0.05, -0.30, 0.0, 0.11),
            on(0.0, 0.9, 0.0, 0.075),
            on(-0.10, 2.0, 0.0, 0.062),
            on(0.02, 2.75, 0.0, 0.055),
            on(0.42, 2.98, 0.0, 0.045),
            on(0.74, 2.80, 0.0, 0.035),
            on(0.72, 2.62, 0.0, 0.020),
        ],
        [9, 3],
        Coat::Bark,
    ));
    parts.push(limb(
        &[
            on(-0.08, 2.20, 0.0, 0.050),
            on(-0.42, 2.46, 0.0, 0.040),
            on(-0.90, 2.50, 0.0, 0.028),
        ],
        [7, 3],
        Coat::Bark,
    ));
    parts.extend(lantern(
        plus(post, [0.72, 2.64, 0.0]),
        0.66,
        Some(Lamp::Flame { over: 2.1 }),
    ));
    // The sign: a slice of wood, and on it the house itself beside a mug.
    let hang = plus(post, [-0.58, 2.47, 0.0]);
    let mut sign = Work::new();
    for (r, thick, coat) in [
        (0.36, 0.050, Of::Rind),
        (0.335, 0.064, Of::Wood),
        (0.27, 0.074, Of::Ring),
        (0.25, 0.084, Of::Wood),
    ] {
        sign.coin(coat, [r, thick], [0.0, -0.50, 0.0]);
    }
    for e in [-1.0_f32, 1.0] {
        let z = e * 0.052;
        sign.sheet(
            CREAM,
            &[
                [-0.045, -0.70],
                [0.045, -0.70],
                [0.030, -0.50],
                [-0.030, -0.50],
            ],
            z,
        );
        let cap: Vec<P> = (0..=10)
            .map(|i| {
                let turn = PI * i as f32 / 10.0;
                [0.21 * turn.cos(), -0.51 + 0.20 * turn.sin()]
            })
            .collect();
        sign.sheet(Of::Scarlet, &cap, e * 0.054);
        for (x, y, r) in [
            (-0.10, -0.43, 0.026),
            (0.01, -0.37, 0.032),
            (0.11, -0.45, 0.024),
        ] {
            sign.coin(CREAM, [r, 0.006], [x, y, e * 0.060]);
        }
    }
    for x in [-0.20, 0.20] {
        sign.rod(
            Of::Kit(Coat::Rope),
            [x, 0.0, 0.0],
            [x, -0.22, 0.0],
            0.010,
            0.0,
        );
    }
    parts.push(turning(
        drum(0.022, 0.05, 6, hang, Of::Iron),
        [1.0, 0.0, 0.0],
        windblown(8.0),
        vec![sign.part(hang, id_quat())],
    ));
    // A table for a fine evening.
    let yard = [3.55, 0.0, -3.72];
    parts.extend(carried(
        {
            let mut all = table([0.0; 3], 0.46);
            let mut work = Work::new();
            let red = stool(0.46, Of::Scarlet);
            for (i, way) in [0.5_f32, 2.9].into_iter().enumerate() {
                let foot = [0.74 * way.cos(), 0.0, -0.74 * way.sin()];
                all.extend(perch(foot, quat_y(way - PI / 2.0 + PI), 0.46));
                work.set(&red, foot, quat_y(i as f32));
            }
            work.set(&mug(), [0.12, 0.74, 0.10], id_quat());
            work.set(&mug(), [-0.16, 0.74, -0.08], quat_y(2.0));
            all.push(work.part([0.0; 3], id_quat()));
            all
        },
        yard,
        id_quat(),
        1.0,
    ));
    parts.extend(
        Toadstool {
            foot: [-3.95, -0.1, -3.35],
            height: 1.75,
            radius: 0.92,
            turn: 3.9,
            lean: 0.14,
            stout: 1.1,
            ..NIGHT
        }
        .build(),
    );
    let mut small = Work::new();
    let one = stool(0.42, Of::Scarlet);
    for (i, (x, z, size)) in [
        (-3.25, -4.15, 1.0),
        (-2.95, -4.45, 0.6),
        (-4.55, -2.55, 0.8),
        (1.75, -4.45, 0.85),
        (2.05, -4.72, 0.55),
        (4.75, -1.75, 1.15),
        (5.05, -1.30, 0.65),
        (-1.55, 4.75, 0.9),
        (3.6, 3.5, 1.1),
        (3.95, 3.1, 0.6),
    ]
    .into_iter()
    .enumerate()
    {
        let lean = quat_mul(quat_y(i as f32), quat_x(0.12));
        small.set(&one.scaled(size), [x, -0.03, z], lean);
    }
    for (turn, out, r) in [(60.0, 4.75, 0.60), (168.0, 4.72, 0.66), (196.0, 4.8, 0.4)] {
        let [x, _, z] = about(turn, out, 0.0);
        let moss = Of::Kit(Coat::Moss);
        small.drum(moss, [r, 0.34], [x, 0.02, z], id_quat(), 0.55);
    }
    parts.push(small.part([0.0; 3], id_quat()));
    parts.extend(snail([1.50, 0.62 + FLOOR - 0.38, -4.28], 2.2, 0.34));
    parts.push(firm(drum(0.20, 0.86, 10, [1.50, 0.20, -4.28], Of::Rind)));
    let [x, _, z] = about(262.0, 4.72, 0.0);
    parts.push(tuft([x, 0.06, z], [0.60, 0.22, 0.55], 7, 4, Coat::Moss));
    parts
}

fn build_tree() -> Generator {
    let mut root = footing_disc(4.20, 6.3);
    let mut parts = vec![
        firm(drum(
            4.36,
            0.76,
            28,
            [0.0, FLOOR - 0.14 - 0.38, 0.0],
            Coat::Rock,
        )),
        firm(drum(4.46, 0.15, 28, [0.0, FLOOR - 0.075, 0.0], Coat::Moss)),
    ];
    parts.extend(carried(
        stoop(FLOOR, 1.7, Coat::Stone),
        [0.0, 0.0, -4.36],
        id_quat(),
        1.0,
    ));
    parts.extend(stem());
    parts.extend(flesh());
    parts.extend(carried(
        cap(),
        on(0.0, HIGH + 0.20, 0.0),
        quat_mul(quat_x(-0.045), quat_z(0.035)),
        1.0,
    ));
    parts.extend(chimney());
    parts.extend(bay());
    parts.extend(before());
    let mut room = shell();
    room.extend(glowworms());
    room.extend(stair());
    room.extend(bar());
    room.extend(stove());
    room.extend(company());
    parts.extend(burning(room));
    for part in bind_tight(massed(parts)) {
        attach(&mut root, part);
    }
    root
}
