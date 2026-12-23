//! Signal beacon - a Nordic secondary for a crest. Four tarred logs raked
//! together from a ring of stones, braced and lashed with rope; a deck on
//! them whose corners end in beasts, shields along its rail; and on it an
//! iron basket in which the warning fire burns, day and night.

use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, PI};

use crate::catalogue::items::fx::light::Lamp;
use crate::catalogue::items::util::{
    attach, boss, cut_round, drum, firm, footing_disc, hoop, id_quat, jitter, limb, nest, quat_y,
    round, slab, thrown, tipped, turning, turns, windblown, worn,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::arms::{flame, shields};
use super::beasts::{HONEYED, dragon};
use super::carving::Carving;
use super::coats::Coat;
use super::fx;
use super::green::grass;
use super::roofs::{beam, pennant, pole};

pub struct SignalBeacon;

impl CatalogueEntry for SignalBeacon {
    fn slug(&self) -> &'static str {
        "signal_beacon"
    }
    fn name(&self) -> &'static str {
        "Signal Beacon"
    }
    fn description(&self) -> &'static str {
        "Four raked, tarred logs lashed under a deck with beast heads, where a fire burns in an iron basket."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Nordic]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::NORDIC_BAND
    }
    fn site(&self) -> crate::catalogue::SitePreference {
        crate::catalogue::SitePreference::Crest
    }

    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 4.0,
            min_spawn_dist: 30.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The deck's height, and how far out a leg stands on its corner at the
/// ground and under the deck.
const DECK: f32 = 5.30;
const LEG: [f32; 2] = [1.62, 0.86];

/// How far out on X and on Z a leg is at height `y`.
fn leg(y: f32) -> f32 {
    LEG[0] + (LEG[1] - LEG[0]) * (y / DECK)
}

/// The legs, their braces, and rope where they cross.
fn tower() -> Vec<Generator> {
    let mut parts = Vec::new();
    let mut lashes = Carving::new();
    for (sx, sz) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        let at = |y: f32| [sx * leg(y), y, sz * leg(y)];
        parts.push(firm(pole(
            at(0.05),
            at(DECK + 0.05),
            0.155,
            Coat::TarStaves(0.09),
        )));
        for y in [1.0, 2.75, 4.55] {
            let [x, _, z] = at(y);
            for k in 0..3 {
                let y = y - 0.09 + 0.075 * k as f32;
                lashes.rod(
                    Coat::Rope,
                    [x, y, z],
                    [x - sx * 0.006, y + 0.06, z - sz * 0.006],
                    0.185,
                );
            }
        }
    }
    // On each side two girts and a cross between them.
    for (k, turn) in turns(4) {
        let face = [turn.cos(), 0.0, turn.sin()];
        let on = |across: f32, y: f32, out: f32| {
            let r = leg(y) + out;
            [
                face[0] * r - face[2] * across * leg(y),
                y,
                face[2] * r + face[0] * across * leg(y),
            ]
        };
        for y in [1.0, 2.75, 4.55] {
            let y = y + 0.02 * k as f32;
            parts.push(beam(
                on(-1.18, y, 0.13),
                on(1.18, y, 0.13),
                [0.13, 0.10],
                face,
                Coat::Honey,
            ));
        }
        for (low, high) in [(1.05, 2.70), (2.80, 4.50)] {
            for (e, out) in [(-1.0, 0.03), (1.0, 0.10)] {
                parts.push(beam(
                    on(-e, low, out),
                    on(e, high, out),
                    [0.11, 0.07],
                    face,
                    Coat::Tarred,
                ));
            }
        }
    }
    parts.push(lashes.at([0.0; 3], id_quat()));
    parts
}

/// The deck, its rail with shields on it, and a beast on every corner.
fn deck() -> Vec<Generator> {
    const HALF: f32 = 1.42;
    let mut parts = vec![
        firm(worn(
            [2.0 * HALF, 0.16, 2.0 * HALF],
            0.03,
            [0.0, DECK + 0.12, 0.0],
            Coat::Pine(0.18),
        )),
        slab(
            [2.0 * HALF - 0.3, 0.20, 0.20],
            [0.0, DECK - 0.04, -0.86],
            Coat::Tarred,
        ),
        slab(
            [2.0 * HALF - 0.3, 0.20, 0.20],
            [0.0, DECK - 0.04, 0.86],
            Coat::Tarred,
        ),
    ];
    let mut spots = Vec::new();
    for (_, turn) in turns(4) {
        let (s, c) = turn.sin_cos();
        let on = |across: f32, y: f32, out: f32| [c * out - s * across, y, s * out + c * across];
        let top = DECK + 0.98;
        parts.push(beam(
            on(-HALF - 0.12, top, HALF),
            on(HALF + 0.12, top, HALF),
            [0.13, 0.11],
            [c, 0.0, s],
            Coat::Red,
        ));
        parts.push(beam(
            on(-HALF, DECK + 0.24, HALF + 0.02),
            on(HALF, DECK + 0.24, HALF + 0.02),
            [0.26, 0.09],
            [c, 0.0, s],
            Coat::Knots,
        ));
        for across in [-0.70, 0.70] {
            spots.push((
                on(across, DECK + 0.62, HALF + 0.09),
                quat_y(-FRAC_PI_2 - turn),
            ));
        }
        // The corner's post grows into a throat that looks out over it.
        let corner = turn + FRAC_PI_4;
        let r = HALF * std::f32::consts::SQRT_2;
        let at = round(corner, r, DECK - 0.25);
        parts.push(firm(drum(
            0.095,
            1.35,
            9,
            [at[0], DECK + 0.42, at[2]],
            Coat::Tarred,
        )));
        parts.extend(dragon(
            round(corner, r + 0.05, DECK + 1.06),
            -corner,
            0.66,
            HONEYED,
            false,
        ));
    }
    parts.extend(shields(0.40, &spots, 1));
    parts
}

/// The basket on its three feet, wood on the coals, and the fire.
fn fire() -> Vec<Generator> {
    let y = DECK + 0.20;
    let bowl = [
        (0.0, 0.42),
        (0.35, 0.45),
        (0.62, 0.66),
        (0.68, 0.80),
        (0.61, 0.79),
        (0.50, 0.66),
        (0.0, 0.62),
    ];
    let mut parts = vec![
        firm(thrown(&bowl, 20, [0.0, y, 0.0], Coat::Iron)),
        hoop([0.84, 0.032], [6, 22], [0.0, y + 1.30, 0.0], Coat::Iron),
        hoop([0.74, 0.026], [6, 22], [0.0, y + 1.02, 0.0], Coat::Iron),
        boss(
            [0.56, 0.17, 0.56],
            [8, 18],
            [0.0, y + 0.74, 0.0],
            Coat::Coals,
        ),
    ];
    for (_, turn) in turns(9) {
        let bar = [
            [0.60, 0.64, 0.024],
            [0.72, 0.96, 0.024],
            [0.84, 1.30, 0.024],
            [0.97, 1.44, 0.022],
            [0.98, 1.56, 0.014],
        ]
        .map(|[out, up, t]| {
            let [a, b, c] = round(turn, out, y + up);
            [a, b, c, t]
        });
        parts.push(limb(&bar, [6, 3], Coat::Iron));
    }
    for (_, turn) in turns(3) {
        let foot = [
            [0.42, 0.52, 0.045],
            [0.62, 0.28, 0.042],
            [0.72, -0.05, 0.050],
        ]
        .map(|[out, up, t]| {
            let [a, b, c] = round(turn + 0.4, out, y + up);
            [a, b, c, t]
        });
        parts.push(limb(&foot, [7, 3], Coat::Iron));
    }
    let mut logs = Carving::new();
    for i in 0..7 {
        let a = 0.9 * i as f32;
        logs.rod(
            [Coat::Pitch, Coat::Birch][i % 2],
            round(a, 0.52, y + 0.86),
            round(a + 2.8, 0.34 + 0.08 * jitter(i, 2), y + 1.16),
            0.075,
        );
    }
    parts.push(logs.at([0.0; 3], id_quat()));
    let mut tongues = flame([0.0, y + 0.88, 0.0], 1.75, Lamp::Fire { over: 6.2 });
    tongues[0].audio = fx::fire_crackle();
    parts.extend(tongues);
    parts
}

/// The way up, a horn to blow, a pennant, and what lies at the foot.
fn watch() -> Vec<Generator> {
    let mut parts = Vec::new();
    // The ladder leans against the back.
    let mut rungs = Carving::new();
    let (foot, head) = ([0.0, -0.05, 3.15], [0.0, DECK + 1.15, 1.56]);
    for e in [-0.24, 0.24] {
        parts.push(pole(
            [e, foot[1], foot[2]],
            [e, head[1], head[2]],
            0.050,
            Coat::Honey,
        ));
    }
    for i in 0..14 {
        let t = (i as f32 + 0.6) / 14.6;
        let [y, z] = [1, 2].map(|k| foot[k] + (head[k] - foot[k]) * t);
        rungs.bar(Coat::Tarred, [-0.27, y, z], [0.27, y, z], [0.05, 0.05]);
    }
    parts.push(rungs.at([0.0; 3], id_quat()));
    // A bronze horn on the front rail, curled like an ox's.
    let y = DECK + 0.60;
    parts.push(limb(
        &[
            [-0.32, y + 0.30, -1.52, 0.022],
            [-0.24, y + 0.02, -1.54, 0.030],
            [0.0, y - 0.13, -1.55, 0.044],
            [0.24, y - 0.02, -1.56, 0.062],
            [0.34, y + 0.20, -1.58, 0.095],
            [0.36, y + 0.27, -1.59, 0.125],
        ],
        [10, 4],
        Coat::Gilt,
    ));
    // A mast lashed to a corner, a pennant from its head.
    let at = [-1.30, 0.0, 1.30];
    parts.push(pole(
        [at[0], DECK + 0.1, at[2]],
        [at[0], DECK + 3.55, at[2]],
        0.045,
        Coat::Honey,
    ));
    let hub = [at[0], DECK + 3.40, at[2]];
    parts.push(turning(
        drum(0.055, 0.34, 8, hub, Coat::Gilt),
        [0.0, 1.0, 0.0],
        windblown(16.0),
        vec![pennant(hub, PI * 0.90, 1.75, Coat::Madder)],
    ));
    // Firewood and a barrel of tar beside the stones.
    let mut wood = Carving::new();
    for i in 0..6 {
        let (row, k) = if i < 3 {
            (0, i)
        } else if i < 5 {
            (1, i - 3)
        } else {
            (2, 0)
        };
        let x = 0.29 * (k as f32 + 0.5 * row as f32);
        wood.rod(
            [Coat::Birch, Coat::Tarred][i % 2],
            [x, 0.13 + 0.25 * row as f32, -0.55],
            [x, 0.13 + 0.25 * row as f32, 0.55],
            0.14,
        );
    }
    parts.push(wood.at([-2.45, 0.0, -0.75], quat_y(0.35)));
    let cask = [
        (0.0, 0.0),
        (0.27, 0.0),
        (0.34, 0.22),
        (0.355, 0.40),
        (0.34, 0.58),
        (0.27, 0.80),
        (0.24, 0.80),
        (0.24, 0.72),
        (0.0, 0.72),
    ];
    let place = [1.75, 0.0, -1.65];
    parts.push(firm(thrown(&cask, 16, place, Coat::Staves(0.09))));
    for up in [0.14, 0.62] {
        parts.push(hoop(
            [0.32, 0.020],
            [5, 18],
            [place[0], up, place[2]],
            Coat::Iron,
        ));
    }
    parts
}

fn build_tree() -> Generator {
    // The ring of stones the legs stand in, filled with sods.
    let ring = [
        (0.0, -0.30),
        (2.32, -0.30),
        (2.26, 0.20),
        (2.16, 0.52),
        (1.95, 0.58),
        (0.0, 0.60),
    ];
    let cairn = firm(cut_round(&ring, 26, [0.0; 3], Coat::FieldStone));
    let mut parts = vec![firm(tipped(
        drum(1.98, 0.20, 26, [0.0, 0.55, 0.0], Coat::Turf),
        id_quat(),
    ))];
    parts.extend(tower());
    parts.extend(deck());
    parts.extend(fire());
    parts.extend(watch());
    let tufts: Vec<_> = turns(22)
        .map(|(i, turn)| {
            let out = if i % 3 == 0 {
                2.55
            } else {
                1.72 + 0.14 * jitter(i, 3)
            };
            round(turn, out, if i % 3 == 0 { 0.0 } else { 0.62 })
        })
        .collect();
    parts.extend(grass(&tufts, 0.30, 6));
    let mut beacon = nest(cairn, parts);
    attach(&mut beacon, footing_disc(2.2, 4.0));
    let up = DECK + 1.6;
    attach(&mut beacon, fx::beacon_flame([0.0, up, 0.0], 0xB3AC_0F12));
    attach(
        &mut beacon,
        fx::rising_embers([0.0, up + 0.3, 0.0], 0xE3BE_0F12),
    );
    beacon
}
