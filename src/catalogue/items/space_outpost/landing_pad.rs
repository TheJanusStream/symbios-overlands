//! Landing pad - a Space-Outpost structure. A round deck painted like a
//! sun, a rocket in its middle and eight warm lamps on its curb: all of it
//! is kept free, for a craft comes down here. What belongs to the port
//! stands round it: a fat little shuttle on golden legs on a table of its
//! own, a windsock, and a bench under a parasol for those who wait with
//! their luggage.

use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, FRAC_PI_8, PI, TAU};

use crate::catalogue::items::fx::light::{Lamp, lit};
use crate::catalogue::items::util::{
    bind, boss, cut_round, cylinder_tapered, drum, firm, footing, footing_disc, hoop, id_quat,
    limb, nest, plus, prim, quat_mul, quat_x, quat_y, round, round_x, slab, thrown, tipped, turned,
    turning, turns, vane, wedge, with_cut, worn,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::{Fp3, Generator};
use crate::seeded_defaults::ThemeArchetype;

use super::coats::Coat;
use super::pictures::{Picture, Sheet, arc, oval, painted};
use super::shells::{bottle, facing, girdle, leg, porthole, ramp, rod, round_door};

/// The deck. Its root's shape is what a craft's berth is found by: it stays
/// as it is.
const DECK_R: f32 = 6.0;
const DECK: f32 = 0.3;
/// The middle of the shuttle's own table, and the table's top. The shuttle
/// keeps clear of the deck's six metres.
const TABLE: [f32; 2] = [5.86, 5.86];
const TOP: f32 = 0.26;
/// How high all of it stands over the ground, on a plinth of printed soil:
/// twelve metres of level deck lie deep in the sand of any slope else.
const UP: f32 = 0.45;
/// Where the windsock stands, and those who wait.
const SOCK: [f32; 2] = [-6.2, 5.9];
const WAIT: [f32; 2] = [-6.35, -5.75];

pub struct LandingPad;

impl CatalogueEntry for LandingPad {
    fn slug(&self) -> &'static str {
        "landing_pad"
    }
    fn name(&self) -> &'static str {
        "Landing Pad"
    }
    fn description(&self) -> &'static str {
        "A round deck painted with a sun and a rocket in it; a fat little striped shuttle stands on golden legs beside it."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    fn serves(&self) -> Option<crate::catalogue::Craft> {
        Some(crate::catalogue::Craft::Helicopter)
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::SpaceOutpost]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::OUTPOST_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 8.0,
            min_spawn_dist: 42.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The sun and the rocket on the deck.
fn paint() -> Generator {
    const WIDE: f32 = 11.0;
    let m = |v: f32| v / WIDE;
    let ring = |r: f32, wide: f32, coat: Coat| -> Vec<Sheet> {
        (0..4)
            .map(|i| {
                let from = i as f32 / 4.0;
                (
                    coat,
                    arc([0.0; 2], [m(r), 1.0, 0.0], [from, from + 0.25], m(wide)),
                )
            })
            .collect()
    };
    let ray = |i: usize| -> Sheet {
        let a = TAU * (i as f32 + 0.5) / 16.0;
        let at = |r: f32, by: f32| [m(r) * (a + by).cos(), m(r) * (a + by).sin()];
        let (coat, long, wide) = if i.is_multiple_of(2) {
            (Coat::Orange, 4.42, 0.17)
        } else {
            (Coat::Amber, 3.85, 0.15)
        };
        (
            coat,
            vec![
                at(2.62, -wide),
                at(2.70, 0.0),
                at(2.62, wide),
                at(long, 0.0),
            ],
        )
    };
    let mut first = ring(5.35, 0.62, Coat::Orange);
    first.extend(ring(4.62, 0.16, Coat::Red));
    first.extend((0..16).map(ray));
    first.extend(ring(2.45, 0.30, Coat::White));
    first.push((Coat::Navy, oval([0.0; 2], m(2.15), 1.0, 0.0, 32)));
    let mut layers = vec![first];
    layers.extend(Picture::Rocket.layers(m(4.0)));
    painted(&layers, [0.0, DECK, 0.0], quat_x(FRAC_PI_2), WIDE)
}

/// The curb with its lamps, open where the slope comes up.
fn curb() -> Vec<Generator> {
    let mut parts = Vec::new();
    // Each ring is hollow: a cut turned shape closes its ends right in to its
    // axis, or in to its bore, and there are six metres of deck in between.
    for (outline, bore, gap, coat) in [
        (
            vec![(6.12, 0.13), (6.12, 0.38), (6.04, 0.45)],
            0.95,
            0.028,
            Coat::White,
        ),
        (
            vec![(6.145, 0.20), (6.145, 0.31)],
            0.95,
            0.0285,
            Coat::Orange,
        ),
    ] {
        let mut ring = cut_round(&outline, 56, [0.0; 3], coat);
        ring.kind = with_cut(ring.kind, [gap, 1.0 - gap], [0.0, 1.0], bore);
        parts.push(tipped(ring, quat_y(FRAC_PI_2)));
    }
    for (_, turn) in turns(8) {
        let foot = round(turn + FRAC_PI_8, 5.94, 0.44);
        parts.push(drum(
            0.135,
            0.07,
            16,
            plus(foot, [0.0, 0.03, 0.0]),
            Coat::Orange,
        ));
        parts.push(lit(
            boss(
                [0.105, 0.10, 0.105],
                [8, 14],
                plus(foot, [0.0, 0.09, 0.0]),
                Coat::Lamp,
            ),
            Lamp::Marker,
        ));
    }
    parts
}

/// The shuttle on its table.
fn shuttle() -> Vec<Generator> {
    let [cx, cz] = TABLE;
    let on = |turn: f32, out: f32, y: f32| {
        let [x, y, z] = round(turn, out, y);
        [cx + x, TOP + y, cz + z]
    };
    let foot = [cx, TOP, cz];
    let hull = [
        (0.0, 0.92),
        (0.62, 0.95),
        (1.00, 1.20),
        (1.20, 1.75),
        (1.23, 2.35),
        (1.13, 3.20),
        (0.90, 4.05),
        (0.58, 4.80),
        (0.24, 5.42),
        (0.0, 5.62),
    ];
    let mut parts = vec![
        firm(drum(2.08, TOP, 28, [cx, TOP / 2.0, cz], Coat::Printed)),
        drum(2.11, 0.06, 28, [cx, TOP - 0.05, cz], Coat::Clay),
        firm(thrown(&hull, 26, foot, Coat::White)),
        girdle(&hull, [1.30, 1.48], 0.030, foot, Coat::Amber),
        girdle(&hull, [1.53, 1.86], 0.032, foot, Coat::Orange),
        girdle(&hull, [1.91, 2.08], 0.030, foot, Coat::Red),
        girdle(&hull, [4.10, 4.24], 0.034, foot, Coat::Amber),
        // Its red nose, and the lamp-white tip of it.
        thrown(
            &[
                (0.60, 4.78),
                (0.45, 5.08),
                (0.265, 5.42),
                (0.09, 5.64),
                (0.0, 5.66),
            ],
            24,
            foot,
            Coat::Orange,
        ),
        drum(0.022, 0.62, 8, [cx, TOP + 5.90, cz], Coat::Silver),
        boss([0.07; 3], [8, 12], [cx, TOP + 6.22, cz], Coat::Red),
        // The engine's bell in foil.
        cut_round(
            &[
                (0.30, 1.00),
                (0.34, 0.86),
                (0.60, 0.40),
                (0.55, 0.40),
                (0.24, 0.90),
            ],
            18,
            foot,
            Coat::Foil,
        ),
    ];
    for (i, turn) in turns(4) {
        parts.extend(leg(
            on(turn, 1.12, 1.62),
            on(turn, 1.72, 0.0),
            on(turn, 0.86, 1.06),
            0.068,
        ));
        // A swept fin between two legs.
        let turn = turn + FRAC_PI_4;
        if i != 2 {
            let way = quat_mul(facing(turn), quat_y(PI));
            parts.push(prim(
                wedge([0.085, 1.45, 0.86], Coat::Orange.into()),
                on(turn, 1.40, 2.0),
                way,
            ));
            parts.push(prim(
                wedge([0.060, 0.62, 0.40], Coat::Red.into()),
                on(turn, 1.20, 0.98),
                way,
            ));
        }
    }
    // Its door toward the deck, a window over it, a ladder under it.
    let front = -0.75 * PI;
    parts.extend(round_door(on(front, 1.12, 2.62), facing(front), 0.46, 0.20));
    parts.extend(porthole(
        on(front, 0.985, 3.74),
        quat_mul(facing(front), quat_x(0.30)),
        0.27,
        Coat::Orange,
    ));
    for e in [-1.0, 1.0] {
        let turn = front + e * 0.86;
        parts.extend(porthole(
            on(turn, 1.045, 3.52),
            quat_mul(facing(turn), quat_x(0.24)),
            0.20,
            Coat::Orange,
        ));
        let side = |out: f32, y: f32| {
            plus(
                on(front, out, y),
                [-e * 0.20 * front.sin(), 0.0, e * 0.20 * front.cos()],
            )
        };
        parts.push(rod(side(1.36, 2.06), side(1.80, 0.0), 0.026, Coat::Amber));
    }
    for i in 0..6 {
        let t = (i as f32 + 0.5) / 6.3;
        let mid = on(front, 1.80 - 0.44 * t, 2.06 * t);
        let [dx, dz] = [-0.20 * front.sin(), 0.20 * front.cos()];
        parts.push(rod(
            plus(mid, [-dx, 0.0, -dz]),
            plus(mid, [dx, 0.0, dz]),
            0.020,
            Coat::Amber,
        ));
    }
    for turn in [-0.32 * PI, 0.42 * PI] {
        parts.extend(Picture::Planet.plate(
            on(turn, 1.15, 2.76),
            quat_mul(facing(turn), quat_x(0.08)),
            0.66,
            Coat::Sky,
        ));
    }
    // The gangway from the deck.
    let mid = 6.30 * FRAC_PI_4.cos();
    parts.push(firm(tipped(
        slab(
            [1.05, UP + 0.24, 1.10],
            [mid, 0.13 - UP / 2.0, mid],
            Coat::Clay,
        ),
        quat_y(FRAC_PI_4),
    )));
    parts
}

/// The windsock on its mast between two tanks.
fn windsock() -> Vec<Generator> {
    let [x, z] = SOCK;
    let high = 4.3;
    let hub = drum(0.055, 0.16, 12, [x, high, z], Coat::Silver);
    let mut sock = vec![tipped(
        hoop([0.25, 0.018], [6, 20], [x + 0.16, high, z], Coat::Silver),
        round_x(),
    )];
    for i in 0..5 {
        let at = |k: usize| {
            let t = k as f32 / 5.0;
            [
                x + 0.16 + 1.45 * t,
                high - 0.16 * t * t,
                z,
                0.245 - 0.10 * t,
            ]
        };
        sock.push(limb(
            &[at(i), at(i + 1)],
            [12, 2],
            [Coat::Orange, Coat::White][i % 2],
        ));
    }
    sock.push(rod(
        [x, high + 0.05, z],
        [x + 0.17, high + 0.24, z],
        0.012,
        Coat::Silver,
    ));
    sock.push(rod(
        [x, high - 0.05, z],
        [x + 0.17, high - 0.24, z],
        0.012,
        Coat::Silver,
    ));
    let mut parts = vec![
        firm(worn([1.9, 0.40, 1.3], 0.08, [x, 0.18, z], Coat::Printed)),
        firm(prim(
            cylinder_tapered(0.075, high - 0.36, 12, 0.35, Coat::White.into()),
            [x, 0.18 + high / 2.0, z],
            id_quat(),
        )),
        turning(hub, [0.0, 1.0, 0.0], vane([1.0, 0.0, 0.0]), sock),
        drum(0.092, 0.24, 12, [x, 1.70, z], Coat::Orange),
        drum(0.090, 0.10, 12, [x, 1.92, z], Coat::Red),
    ];
    for (e, coat) in [(-1.0, Coat::Sky), (1.0, Coat::White)] {
        parts.push(firm(bottle(
            [x + e * 0.56, 0.34, z + 0.05],
            [0.30, 1.34],
            coat,
        )));
        parts.push(drum(
            0.315,
            0.10,
            24,
            [x + e * 0.56, 0.74, z + 0.05],
            Coat::Orange,
        ));
        parts.push(drum(
            0.05,
            0.14,
            10,
            [x + e * 0.56, 1.72, z + 0.05],
            Coat::Gold,
        ));
    }
    parts.push(limb(
        &[
            [x - 0.56, 1.76, z + 0.05, 0.022],
            [x - 0.30, 1.98, z + 0.05, 0.022],
            [x + 0.30, 1.98, z + 0.05, 0.022],
            [x + 0.56, 1.76, z + 0.05, 0.022],
        ],
        [6, 4],
        Coat::Gold,
    ));
    parts
}

/// The bench under its parasol, and the luggage.
fn waiting() -> Vec<Generator> {
    let [cx, cz] = WAIT;
    // It looks to the deck's middle.
    let way = quat_y((-cx).atan2(-cz) + PI);
    let on = |v: [f32; 3]| plus([cx, 0.0, cz], turned(way, v));
    let put = |part: Generator| tipped(part, way);
    let mut parts = vec![
        firm(put(worn(
            [2.5, 0.20, 1.5],
            0.06,
            on([0.0, 0.08, 0.0]),
            Coat::Printed,
        ))),
        firm(put(worn(
            [1.75, 0.08, 0.44],
            0.03,
            on([0.12, 0.60, 0.10]),
            Coat::Orange,
        ))),
        put(worn(
            [1.75, 0.34, 0.07],
            0.03,
            on([0.12, 0.98, 0.36]),
            Coat::Orange,
        )),
        firm(drum(0.045, 2.5, 12, on([0.92, 1.40, 0.44]), Coat::White)),
    ];
    for e in [-1.0, 1.0] {
        parts.push(firm(put(slab(
            [0.09, 0.44, 0.38],
            on([0.12 + e * 0.62, 0.36, 0.10]),
            Coat::White,
        ))));
        parts.push(put(slab(
            [0.07, 0.62, 0.05],
            on([0.12 + e * 0.62, 0.84, 0.31]),
            Coat::White,
        )));
    }
    // The parasol, in eight fields.
    let top = on([0.92, 2.72, 0.44]);
    for (i, turn) in turns(8) {
        let coat = [Coat::White, Coat::Amber][i % 2];
        let mut field = cut_round(
            &[
                (1.18, -0.46),
                (0.72, -0.18),
                (0.0, 0.0),
                (0.0, -0.03),
                (0.72, -0.21),
                (1.17, -0.49),
            ],
            16,
            top,
            coat,
        );
        field.kind = with_cut(field.kind, [0.0, 0.125], [0.0, 1.0], 0.0);
        parts.push(tipped(field, quat_y(turn)));
    }
    parts.push(boss(
        [0.05; 3],
        [6, 10],
        plus(top, [0.0, 0.03, 0.0]),
        Coat::Red,
    ));
    // Two cases and a round box.
    for (size, at, coat, band) in [
        (
            [0.62, 0.42, 0.20],
            [-0.98, 0.39, -0.10],
            Coat::Red,
            Coat::Amber,
        ),
        (
            [0.44, 0.32, 0.18],
            [-0.92, 0.34, -0.42],
            Coat::Sky,
            Coat::White,
        ),
    ] {
        parts.push(firm(put(worn(size, 0.05, on(at), coat))));
        for e in [-1.0, 1.0] {
            parts.push(put(slab(
                [0.05, size[1] + 0.012, size[2] + 0.012],
                on(plus(at, [e * 0.28 * size[0], 0.0, 0.0])),
                band,
            )));
        }
        parts.push(put(slab(
            [0.16, 0.05, 0.03],
            on(plus(at, [0.0, size[1] / 2.0 + 0.02, 0.0])),
            Coat::Navy,
        )));
    }
    parts
}

/// What lifts it all over the ground, and the way over to the bench.
fn plinths() -> Vec<Generator> {
    let high = UP + 0.10;
    let y = high / 2.0;
    let [tx, tz] = TABLE;
    let look = (-WAIT[0]).atan2(-WAIT[1]) + PI;
    let out = WAIT[0].hypot(WAIT[1]);
    let over = 6.85 / out;
    vec![
        firm(drum(5.93, high, 56, [0.0, y, 0.0], Coat::Printed)),
        firm(drum(2.00, high, 28, [tx, y, tz], Coat::Printed)),
        firm(slab([1.80, high, 1.20], [SOCK[0], y, SOCK[1]], Coat::Clay)),
        firm(tipped(
            slab([2.40, high, 1.40], [WAIT[0], y, WAIT[1]], Coat::Clay),
            quat_y(look),
        )),
        firm(tipped(
            slab(
                [1.05, UP + 0.25, 2.0],
                [WAIT[0] * over, (UP + 0.23) / 2.0, WAIT[1] * over],
                Coat::Clay,
            ),
            quat_y(look),
        )),
    ]
}

fn build_tree() -> Generator {
    // The root lies lower than the deck one sees, which belongs to the
    // footing: in a town in trouble all that is not dug in is knocked askew,
    // each part by itself, and the paint would sink into its own deck.
    let root = firm(drum(
        DECK_R,
        DECK,
        28,
        [0.0, UP + DECK / 2.0 - 0.12, 0.0],
        Coat::Printed,
    ));
    let [tx, tz] = TABLE;
    let mut under = footing_disc(1.95, 8.0);
    under.transform.translation = Fp3(plus(under.transform.translation.0, [tx, 0.0, tz]));
    let deck = [0.0, DECK - 0.11, 0.0];
    let mut laid = vec![
        paint(),
        firm(drum(DECK_R + 0.02, 0.22, 56, deck, Coat::Hexes)),
    ];
    laid.extend(curb());
    for part in &mut laid {
        part.transform.translation.0[1] += UP;
    }
    let mut parts = shuttle();
    parts.extend(windsock());
    parts.extend(waiting());
    for part in &mut parts {
        part.transform.translation.0[1] += UP;
    }
    parts.extend([
        nest(footing_disc(5.85, 8.0), laid),
        under,
        footing(1.7, 1.1, SOCK, 8.0),
        tipped(
            footing(2.3, 1.3, WAIT, 8.0),
            quat_y((-WAIT[0]).atan2(-WAIT[1]) + PI),
        ),
        ramp(0.0, [-8.8, -5.84], UP + DECK + 0.015, 1.9, Coat::Printed),
    ]);
    parts.extend(plinths());
    nest(root, bind(parts))
}
