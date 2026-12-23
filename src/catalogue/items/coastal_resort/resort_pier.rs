//! Resort pier - a resort secondary that leads its settlement (#972): a
//! white promenade on piles. Two minarets and a scalloped arch let one in
//! from the land; between balusters and lamps, under strings of bulbs, one
//! walks out over the water to an open pavilion with a turquoise dome, where
//! the band would be playing.
//!
//! A piece at the shore is turned with its front, -Z, to the water, so the
//! pier runs out along -Z and its stairs come up from +Z.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use crate::catalogue::items::fx::light::{Lamp, lit};
use crate::catalogue::items::util::{
    attach, boss, cut_round, firm, footing, id_quat, limb, nest, plus, quat_mul, quat_x, quat_y,
    slab, tipped, turned,
};
use crate::catalogue::{CatalogueEntry, Footprint, SitePreference, StructureRole};
use crate::pds::{Fp3, Generator};
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::beach::{bench, bulb, flag, lamp_post, pennants, strung, tub};
use super::coats::{CORAL, Coat, Hue, LEMON, TURQUOISE, WHITE};
use super::domes::{Kiosk, Swell, minaret, ring};
use super::figures::{gull, lifebelt};
use super::icing::{
    Arch, Head, Icing, balustrade, bound, knob, rail, row, scallops, shell, starfish, steps, waves,
};
use super::{RESORT_BAND, fx};

pub struct ResortPier;

impl CatalogueEntry for ResortPier {
    fn slug(&self) -> &'static str {
        "resort_pier"
    }
    fn name(&self) -> &'static str {
        "Resort Pier"
    }
    fn description(&self) -> &'static str {
        "A white pier over the water: minarets at its gate, bulbs along it, a domed bandstand at its head."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    /// Leads a settlement of its theme as its landmark (#1783).
    fn leads(&self) -> bool {
        true
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::CoastalResort]
    }
    fn prosperity_band(&self) -> ProsperityBand {
        RESORT_BAND
    }
    fn site(&self) -> SitePreference {
        SitePreference::Shore
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: CLEARANCE,
            min_spawn_dist: 38.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

const CLEARANCE: f32 = 8.0;
/// The promenade's top, half its width, where it begins on the land and
/// where it reaches its head.
const DECK: f32 = 1.60;
const HALF: f32 = 2.20;
const LAND: f32 = 3.40;
const SEA: f32 = -13.20;
/// The head: its middle and its corners' distance, on so many sides.
const HEAD: f32 = -17.60;
const WIDE: f32 = 5.20;
const SIDES: usize = 10;
/// The bandstand in its middle.
const STAND: f32 = 2.95;
/// How deep the piles go under the land's level: the shore falls away under
/// the head of it.
const PILES: f32 = 5.0;

/// The turn that sets a flat of the head to the land.
fn head_turn() -> f32 {
    PI / SIDES as f32
}

/// Decks, piles and the arches between them.
fn frame() -> Vec<Generator> {
    let [long, mid] = [LAND - SEA, (LAND + SEA) / 2.0];
    let mut parts = vec![
        firm(slab(
            [2.0 * HALF, 0.16, long + 0.9],
            [0.0, DECK - 0.08, mid - 0.45],
            Coat::Lying(Hue::Deck, 0.16),
        )),
        firm(tipped(
            cut_round(
                &[
                    (0.0, 0.0),
                    (WIDE - 0.05, 0.0),
                    (WIDE, 0.06),
                    (WIDE, 0.17),
                    (0.0, 0.17),
                ],
                SIDES as u32,
                [0.0, DECK - 0.165, HEAD],
                Coat::Lying(Hue::Deck, 0.16),
            ),
            quat_y(head_turn()),
        )),
        footing(2.0 * HALF, 6.0, [0.0, 0.4], CLEARANCE),
    ];
    // Piles two by two, white over the water, dark at their foot.
    let bays = 5;
    let bay = (long - 0.6) / bays as f32;
    let z = |i: usize| LAND - 0.3 - bay * i as f32;
    for i in 0..=bays {
        for e in [-1.0, 1.0] {
            parts.push(firm(limb(
                &[
                    [e * (HALF - 0.16), -PILES, z(i), 0.17],
                    [e * (HALF - 0.20), DECK - 0.10, z(i), 0.15],
                ],
                [10, 2],
                WHITE,
            )));
        }
    }
    let mut under = Icing::new();
    let mut side = Icing::new();
    side.block(TURQUOISE, [long + 0.02, 0.24, 0.05], [0.0, -0.13, 0.0]);
    side.set(
        &waves(WHITE, long, 0.18, 46),
        [0.0, -0.13, -0.031],
        id_quat(),
    );
    side.block(WHITE, [long + 0.02, 0.055, 0.13], [0.0, -0.275, 0.0]);
    let hem = scallops(bay - 0.30, 0.30, 9, [WHITE; 2]);
    let spandrel = {
        let mut w = Icing::new();
        w.set(&hem, [0.0, -0.29, 0.02], id_quat());
        for e in [-1.0, 1.0] {
            w.strap(
                WHITE,
                &[
                    [e * (bay / 2.0 - 0.14), -1.25],
                    [e * (bay / 2.0 - 0.30), -0.80],
                    [e * (bay / 2.0 - 0.66), -0.48],
                    [e * (bay / 2.0 - 1.15), -0.34],
                ],
                [0.10, 0.07],
                0.08,
                0.03,
            );
        }
        w
    };
    side.set(&row(&spandrel, bays, bay), [0.0; 3], id_quat());
    for e in [-1.0, 1.0] {
        under.set(
            &side,
            [e * (HALF + 0.02), DECK - 0.009, mid],
            quat_y(-e * FRAC_PI_2),
        );
    }
    // Crossed braces between each pair of piles.
    for i in 1..=bays {
        let r = HALF - 0.20;
        for (k, e) in [-1.0, 1.0].into_iter().enumerate() {
            let z = z(i) + 0.05 * k as f32;
            under.bar(WHITE, [e * r, -1.4, z], [-e * r, DECK - 0.35, z], 0.085);
        }
        under.bar(WHITE, [-r, -1.45, z(i)], [r, -1.45, z(i)], 0.10);
    }
    parts.push(under.here());
    // The head stands on a ring of its own.
    let mut rim = Icing::new();
    let mut span = Icing::new();
    let side_long = 2.0 * WIDE * (PI / SIDES as f32).sin();
    let near = WIDE * (PI / SIDES as f32).cos();
    span.block(
        TURQUOISE,
        [side_long + 0.03, 0.24, 0.05],
        [0.0, -0.13, -near - 0.015],
    );
    span.set(
        &waves(WHITE, side_long - 0.02, 0.18, 9),
        [0.0, -0.13, -near - 0.046],
        id_quat(),
    );
    span.block(
        WHITE,
        [side_long + 0.05, 0.055, 0.13],
        [0.0, -0.275, -near - 0.015],
    );
    span.set(
        &scallops(side_long - 0.20, 0.30, 9, [WHITE; 2]),
        [0.0, -0.29, -near],
        id_quat(),
    );
    // Every other one a hair lower: they meet at the corners.
    let mut two = Icing::new();
    two.set(&span, [0.0; 3], id_quat());
    two.set(&span, [0.0, -0.004, 0.0], quat_y(TAU / SIDES as f32));
    rim.round(&two, SIDES / 2, 0.0);
    let mut brace = Icing::new();
    let r = WIDE - 0.5;
    let [a, b] = [0.0_f32, TAU / SIDES as f32].map(|t| [r * t.cos(), r * t.sin()]);
    brace.bar(WHITE, [a[0], -3.0, a[1]], [b[0], -0.45, b[1]], 0.080);
    brace.bar(WHITE, [b[0], -3.0, b[1]], [a[0], -0.45, a[1]], 0.078);
    rim.round(&brace, SIDES, head_turn() + FRAC_PI_2);
    parts.push(rim.part([0.0, DECK, HEAD], id_quat()));
    for i in 0..SIDES {
        let yaw = TAU * (i as f32 + 0.5) / SIDES as f32;
        let at = turned(quat_y(yaw), [0.0, 0.0, -r]);
        parts.push(firm(limb(
            &[
                [at[0], -PILES, HEAD + at[2], 0.18],
                [at[0], DECK - 0.12, HEAD + at[2], 0.16],
            ],
            [10, 2],
            WHITE,
        )));
    }
    parts.extend(steps(
        [0.0, DECK, LAND],
        PI,
        3.3,
        4,
        0.36,
        [Coat::Stucco(Hue::White), Coat::Paint(Hue::Deck)],
    ));
    parts
}

/// The gate at the land's end.
fn gate() -> Vec<Generator> {
    let mut parts = Vec::new();
    let z = LAND - 0.35;
    let x = HALF + 0.30;
    for e in [-1.0, 1.0] {
        parts.extend(minaret(
            [e * x, DECK - 0.10, z],
            0.46,
            4.30,
            Coat::Stucco(Hue::Peach),
            Hue::Turquoise,
        ));
        // It stands on a pier of its own beside the deck.
        parts.push(firm(slab(
            [1.24, DECK + 1.5, 1.24],
            [e * x, (DECK - 1.5) / 2.0 - 0.05, z],
            Coat::Stucco(Hue::White),
        )));
        let mut foot = Icing::new();
        foot.block(WHITE, [1.36, 0.12, 1.36], [0.0, DECK - 0.13, 0.0]);
        foot.set(&starfish(0.26, CORAL), [0.0, 0.85, 0.635], quat_y(PI));
        parts.push(foot.part([e * x, 0.0, z], id_quat()));
    }
    // The arch between them carries the town's shell, both ways.
    let inner = 2.0 * (x - 0.40);
    let arch = Arch {
        long: inner,
        wide: inner - 0.30,
        spring: 1.55,
        top: 4.05,
        thick: 0.20,
        head: Head::Foils(7),
    };
    let mut w = Icing::new();
    w.set(&arch.draw(WHITE, TURQUOISE), [0.0; 3], id_quat());
    w.block(WHITE, [inner, 0.16, 0.36], [0.0, 4.10, 0.0]);
    w.block(CORAL, [inner, 0.09, 0.30], [0.0, 3.98, 0.0]);
    let mut crest = Icing::new();
    crest.set(
        &shell(0.80, 11, [Coat::Paint(Hue::Shell), WHITE], Coat::Gold),
        [0.0, 4.16, -0.10],
        id_quat(),
    );
    crest.set(
        &scallops(inner, 0.17, 15, [CORAL, WHITE]),
        [0.0, 4.04, -0.17],
        id_quat(),
    );
    // A bulb over every foil and every cusp between two.
    let r = arch.opening() / 2.0;
    let step = PI / 14.0;
    for i in 1..14 {
        let a = step * i as f32;
        let out = r * [1.0, step.cos() + step.sin()][i % 2] + 0.12;
        crest.set(
            &knob(Coat::Bulb, 0.060),
            [out * a.cos(), arch.spring + out * a.sin(), -0.13],
            id_quat(),
        );
    }
    w.set(&crest, [0.0; 3], id_quat());
    w.set(&crest, [0.0; 3], quat_y(PI));
    parts.push(w.part([0.0, DECK, z], id_quat()));
    for e in [-1.0, 1.0] {
        parts.extend(tub(
            [e * 1.98, 0.0, LAND + 1.55],
            0.30,
            Coat::Bloom,
            [0.46, 1.0],
        ));
    }
    parts
}

/// The promenade: balusters, lamps, benches, what is strung along it.
fn promenade() -> Vec<Generator> {
    let mut parts = Vec::new();
    let [from, to] = [LAND - 1.10, SEA + 0.35];
    let long = from - to;
    let n = 4;
    let bay = long / n as f32;
    let mut fence = Icing::new();
    let one = balustrade(WHITE, bay - 0.062, 0.94, true);
    for e in [-1.0, 1.0] {
        for i in 0..n {
            let at = [e * (HALF - 0.12), DECK, from - bay * (i as f32 + 0.5)];
            fence.set(&one, at, quat_y(FRAC_PI_2));
            parts.push(rail(bay, 0.94, at, FRAC_PI_2));
        }
    }
    parts.push(fence.here());
    // Lamps by turns on either side, two of them lights.
    let lamp_at = |i: usize, e: f32| [e * (HALF - 0.42), DECK - 0.01, from - bay * i as f32 - 0.1];
    for i in 1..n {
        for e in [-1.0, 1.0] {
            let lights = (i % 2 == 1) == (e > 0.0);
            parts.extend(lamp_post(
                lamp_at(i, e),
                3.10,
                FRAC_PI_2,
                (lights && i != 2).then_some(3.2),
            ));
        }
    }
    let bulbs = [bulb(0.052)];
    let mut strings = Icing::new();
    for e in [-1.0, 1.0] {
        let mut from_at = [e * (HALF + 0.12), DECK + 4.05, LAND - 0.45];
        for i in 1..=n {
            let next = if i < n {
                plus(lamp_at(i, e), [0.0, 3.32, 0.0])
            } else {
                [e * 1.9, DECK + 3.75, HEAD + 2.55]
            };
            strings.set(&strung(from_at, next, 0.50, 8, &bulbs), [0.0; 3], id_quat());
            from_at = next;
        }
    }
    parts.push(strings.here());
    for (e, i) in [(-1.0, 0.5), (1.0, 1.5), (-1.0, 2.5), (1.0, 3.4)] {
        let at = [e * (HALF - 0.55), DECK, from - bay * i];
        parts.push(bench(1.70).part(at, quat_y(e * FRAC_PI_2)));
        parts.push(firm(slab(
            [0.44, 0.40, 1.64],
            plus(at, [0.0, 0.215, 0.0]),
            WHITE,
        )));
    }
    for (e, z) in [(-1.0, -1.2), (1.0, -7.6)] {
        parts.extend(lifebelt([0.0; 3], 0.27, CORAL).into_iter().map(|mut part| {
            let turn = quat_y(-e * FRAC_PI_2);
            let t = &mut part.transform;
            t.rotation = quat_mul(turn, t.rotation);
            t.translation = Fp3([e * (HALF + 0.02), DECK + 0.56, z]);
            part
        }));
    }
    parts
}

/// The head: its fence, the bandstand, flags on its corners.
fn head() -> Vec<Generator> {
    let mut parts = Vec::new();
    let r = WIDE - 0.16;
    let half = PI / SIDES as f32;
    let side = 2.0 * r * half.sin();
    let one = balustrade(WHITE, side - 0.20, 0.94, false);
    let mut post = Icing::new();
    post.block(WHITE, [0.20, 1.02, 0.20], [0.0, 0.50, -r]);
    post.set(&knob(TURQUOISE, 0.13), [0.0, 1.13, -r], id_quat());
    let mut fence = Icing::new();
    for i in 0..SIDES {
        let yaw = TAU * i as f32 / SIDES as f32;
        fence.set(&post, [0.0; 3], quat_y(yaw + half));
        // Open where the promenade comes in.
        if i == SIDES / 2 {
            continue;
        }
        let at = turned(quat_y(yaw), [0.0, 0.0, -r * half.cos()]);
        fence.set(&one, at, quat_y(yaw));
        parts.push(rail(side, 0.94, plus(at, [0.0, DECK, HEAD]), yaw));
    }
    parts.push(fence.part([0.0, DECK, HEAD], id_quat()));
    let stand = Kiosk {
        r: STAND,
        column: 0.095,
        sides: SIDES,
        spring: 2.10,
        top: 3.35,
        foils: 5,
        dome: [STAND * 1.02, 3.25],
        swell: Swell::Bell,
        ribs: 10,
        wall: WHITE,
        bead: TURQUOISE,
        tiles: Hue::Turquoise,
    };
    let mut pavilion = stand.build([0.0, DECK - 0.01, HEAD], true);
    // Its spike makes way for a little lantern.
    pavilion.pop();
    parts.extend(pavilion);
    let eaves = DECK + 3.35 + 0.38;
    let neck = eaves + 3.25 * 0.86;
    parts.push(ring([0.0, neck, HEAD], 0.62, [0.24, 0.22], 20));
    parts.extend(
        Kiosk {
            r: 0.60,
            column: 0.042,
            sides: 6,
            spring: 0.62,
            top: 1.00,
            foils: 3,
            dome: [0.66, 0.95],
            swell: Swell::Onion,
            ribs: 6,
            wall: WHITE,
            bead: TURQUOISE,
            tiles: Hue::Turquoise,
        }
        .build([0.0, neck + 0.20, HEAD], false),
    );
    parts.push(boss(
        [0.17, 0.24, 0.17],
        [8, 12],
        [0.0, neck + 0.46, HEAD],
        Coat::Globe,
    ));
    // Bulbs under its eaves, and the lamp in its middle over the band.
    let mut hung = Icing::new();
    hung.set(&bulb(0.060), [0.0, 0.0, -STAND - 0.42], id_quat());
    let mut bulbs = Icing::new();
    bulbs.round(&hung, 2 * SIDES, 0.0);
    parts.push(bulbs.part([0.0, eaves - 0.28, HEAD], id_quat()));
    parts.push(cut_round(
        &[
            (0.0, 0.0),
            (STAND + 0.1, 0.0),
            (STAND + 0.1, 0.07),
            (0.0, 0.07),
        ],
        24,
        [0.0, eaves - 0.435, HEAD],
        Coat::Paint(Hue::Aqua),
    ));
    let lamp = [0.0, DECK + 2.62, HEAD];
    let mut chain = Icing::new();
    chain.bar(
        Coat::Gold,
        plus(lamp, [0.0, 0.18, 0.0]),
        plus(lamp, [0.0, 0.74, 0.0]),
        0.03,
    );
    chain.stump(
        Coat::Gold,
        [0.34, 0.10, 0.34],
        plus(lamp, [0.0, 0.22, 0.0]),
        id_quat(),
        0.5,
    );
    parts.push(chain.here());
    parts.push(lit(
        boss([0.21; 3], [10, 16], lamp, Coat::Globe),
        Lamp::Bulb { over: 2.6 },
    ));
    // The band has gone to supper: a stage, stands with their music, a drum.
    let stage = DECK + 0.20;
    parts.push(firm(cut_round(
        &[(0.0, 0.0), (1.75, 0.0), (1.75, 0.20), (0.0, 0.20)],
        SIDES as u32 * 2,
        [0.0, DECK, HEAD],
        Coat::Paint(Hue::Shell),
    )));
    parts.push(ring([0.0, stage - 0.055, HEAD], 1.74, [0.05, 0.075], 24));
    let mut music = Icing::new();
    let mut desk = Icing::new();
    desk.bar(Coat::Brass, [0.0; 3], [0.0, 0.98, 0.0], 0.028);
    desk.block_turned(
        Coat::Brass,
        [0.42, 0.30, 0.02],
        [0.0, 1.10, 0.0],
        quat_x(0.45),
    );
    desk.block_turned(WHITE, [0.36, 0.25, 0.02], [0.0, 1.12, 0.018], quat_x(0.45));
    for turn in [0.0_f32, 2.1, 4.2] {
        desk.bar(
            Coat::Brass,
            [0.0, 0.16, 0.0],
            [0.18 * turn.cos(), 0.0, 0.18 * turn.sin()],
            0.02,
        );
    }
    for yaw in [-0.9, -0.3, 0.3, 0.9] {
        let turn = quat_y(PI + yaw);
        music.set(&desk, turned(turn, [0.0, 0.0, -1.15]), turn);
    }
    let mut kettle = Icing::new();
    kettle.stump(CORAL, [0.62, 0.34, 0.62], [0.0, 0.30, 0.0], id_quat(), 0.0);
    kettle.block_turned(
        CORAL,
        [0.62, 0.335, 0.62],
        [0.0, 0.30, 0.0],
        quat_y(PI / 4.0),
    );
    for y in [0.13, 0.47] {
        kettle.block(LEMON, [0.65, 0.05, 0.65], [0.0, y, 0.0]);
        kettle.block_turned(LEMON, [0.65, 0.042, 0.65], [0.0, y, 0.0], quat_y(PI / 4.0));
    }
    kettle.block(WHITE, [0.58, 0.03, 0.58], [0.0, 0.49, 0.0]);
    let mut leg = Icing::new();
    leg.bar(Coat::Brass, [0.36, -0.01, 0.0], [0.26, 0.20, 0.0], 0.030);
    kettle.round(&leg, 4, PI / 4.0);
    music.set(&kettle, [0.25, 0.0, -0.55], id_quat());
    parts.push(music.part([0.0, stage, HEAD], id_quat()));
    // Flags at the four corners toward the sea.
    for (k, i) in [1, 3, 6, 8].into_iter().enumerate() {
        let yaw = TAU * (i as f32 + 0.5) / SIDES as f32;
        let at = turned(quat_y(yaw), [0.0, 0.0, -r]);
        let [x, z] = [at[0], HEAD + at[2]];
        parts.push(limb(
            &[[x, DECK + 1.0, z, 0.036], [x, DECK + 4.30, z, 0.024]],
            [7, 2],
            WHITE,
        ));
        let coats = [
            [CORAL, WHITE],
            [TURQUOISE, WHITE],
            [LEMON, WHITE],
            [CORAL, LEMON],
        ][k];
        parts.push(flag(1.05, 0.64, coats).part([x, DECK + 4.25, z], quat_y(0.6)));
    }
    let mut lines = Icing::new();
    let flags = pennants(0.18, 0.26);
    for e in [-1.0, 1.0] {
        lines.set(
            &strung(
                [e * 1.9, DECK + 3.75, HEAD + 2.55],
                [e * (WIDE - 0.55), DECK + 1.25, HEAD + 1.6],
                0.15,
                6,
                &flags,
            ),
            [0.0; 3],
            id_quat(),
        );
    }
    parts.push(lines.here());
    for (yaw, turn) in [(0.15, 0.5), (-1.20, -0.6)] {
        let at = turned(quat_y(yaw), [0.0, 0.0, -(r * half.cos())]);
        parts.extend(gull([at[0], DECK + 0.93, HEAD + at[2]], turn));
    }
    for yaw in [-0.63, 0.63] {
        let at = turned(quat_y(yaw), [0.0, 0.0, -(WIDE - 1.15)]);
        let at = plus(at, [0.0, DECK, HEAD]);
        parts.push(bench(1.6).part(at, quat_y(yaw)));
    }
    parts
}

fn build_tree() -> Generator {
    let mut parts = frame();
    parts.extend(gate());
    parts.extend(promenade());
    parts.extend(head());
    let root = parts.remove(0);
    let mut root = nest(root, bound(parts));
    root.audio = fx::surf_wash();
    attach(
        &mut root,
        fx::sea_mist([0.0, 0.6, HEAD - WIDE + 0.4], 0x05EA_1DE0),
    );
    root
}
