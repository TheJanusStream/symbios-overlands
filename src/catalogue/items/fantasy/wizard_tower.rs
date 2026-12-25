//! Wizard's tower - the High-Fantasy landmark (#721). A tower that has grown
//! as much as it was built: out of its roots it leans in a long S, swells
//! into a chamber of coloured windows, and wears a hat of violet slates bent
//! over at the tip, a star hung from it. Half way up a balcony with a
//! spyglass, across from it a turret in a hat of its own, and on a stone arm
//! an orb of amethyst light in golden claws.

use std::f32::consts::TAU;

use crate::catalogue::items::fx::light::{Lamp, lit};
use crate::catalogue::items::util::{
    attach, boss, cushion, cut_round, firm, footing, hoop, limb, nest, plus, quat_y, round, thrown,
    tipped, upright, worn,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::{Fp4, Generator};
use crate::seeded_defaults::ThemeArchetype;

use super::building::Hat;
use super::coats::Coat;
use super::fx;
use super::growth::{NIGHT, RED, Toadstool, root, tuft, wisteria};
use super::ornament::{Door, Lancet, bracket, crescent, glint, lantern, moon_window, star};

pub struct WizardTower;

impl CatalogueEntry for WizardTower {
    fn slug(&self) -> &'static str {
        "wizard_tower"
    }
    fn name(&self) -> &'static str {
        "Wizard Tower"
    }
    fn description(&self) -> &'static str {
        "Tower leaning in a long S under a bent violet hat, a balcony, a turret, and an orb held in golden claws."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Landmark
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Fantasy]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::FANTASY_BAND
    }
    fn site(&self) -> crate::catalogue::SitePreference {
        crate::catalogue::SitePreference::Crest
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 9.0,
            min_spawn_dist: 50.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The shaft: its middle and its radius at each height.
const SHAFT: [[f32; 4]; 9] = [
    [0.00, -0.30, 0.0, 2.85],
    [0.00, 0.50, 0.0, 2.50],
    [0.10, 1.90, 0.0, 2.16],
    [0.42, 3.80, 0.0, 1.92],
    [0.60, 5.60, 0.0, 1.78],
    [0.44, 7.40, 0.0, 1.68],
    [0.06, 8.80, 0.0, 1.64],
    [-0.18, 9.60, 0.0, 1.84],
    [-0.30, 10.20, 0.0, 2.30],
];
/// The chamber on it: its middle, its floor and how high its wall is.
const HEART: [f32; 3] = [-0.30, 10.20, 0.0];
const CHAMBER: f32 = 2.70;
/// The balcony: its middle, on the floor's top, and its radius.
const BALCONY: [f32; 3] = [1.00, 6.55, -1.00];
const GALLERY: f32 = 2.05;
/// The turret's middle, at its floor.
const TURRET: [f32; 3] = [-1.72, 5.05, 0.70];
/// The orb.
const ORB: [f32; 3] = [3.05, 10.75, 0.75];
/// The door's sill.
const SILL: f32 = 0.90;

/// The shaft's middle and radius at the height `y`.
fn shaft(y: f32) -> [f32; 4] {
    let i = SHAFT.iter().rposition(|at| at[1] <= y).unwrap_or(0);
    let [from, to] = [SHAFT[i], SHAFT[(i + 1).min(SHAFT.len() - 1)]];
    let t = ((y - from[1]) / (to[1] - from[1]).max(1e-3)).clamp(0.0, 1.0);
    [0, 1, 2, 3].map(|k| from[k] + (to[k] - from[k]) * t)
}

/// A point of the shaft's face at the height `y`, `proud` of it.
fn face(y: f32, turn: f32, proud: f32) -> [f32; 3] {
    let [x, y, z, r] = shaft(y);
    plus([x, 0.0, z], round(turn, r + proud, y))
}

/// The turn of what looks out along `turn`.
fn looking(turn: f32) -> Fp4 {
    quat_y(-turn - TAU / 4.0)
}

/// Toward the front.
const FRONT: f32 = -TAU / 4.0;

/// The foot of it: roots, three round steps, the door and its lanterns.
fn foot() -> Vec<Generator> {
    let mut parts = Vec::new();
    for i in 0..8 {
        let turn = FRONT + 0.68 + 0.69 * i as f32;
        let up = [1.9, 1.3, 1.6][i % 3];
        let reach = [1.7, 1.2, 1.45, 1.1][i % 4];
        parts.push(firm(root(turn, [2.12, up], reach, 0.40, i + 3)));
    }
    for (i, r) in [1.95, 1.60, 1.25].into_iter().enumerate() {
        let top = SILL * (i + 1) as f32 / 3.0;
        let step = [
            (r, -0.30),
            (r, top - 0.08),
            (r + 0.05, top - 0.06),
            (r + 0.05, top - 0.015),
            (r, top),
            (0.0, top),
        ];
        parts.push(firm(cut_round(&step, 24, [0.0, 0.0, -2.55], Coat::Smooth)));
    }
    let door = Door {
        half: 0.62,
        tall: 1.45,
        round: false,
        frame: Coat::Smooth,
    };
    let [.., z] = face(SILL + 1.2, FRONT, 0.02);
    parts.extend(door.at([0.08, SILL, z - 0.02], quat_y(0.0)));
    parts.push(crescent(
        [0.08, 3.72, z + 0.18],
        0.34,
        0.09,
        TAU / 4.0,
        Coat::Gold,
    ));
    parts.push(glint([0.08, 3.78, z + 0.20], 0.17, Coat::Gold));
    for (i, x) in [-1.02, 1.22].into_iter().enumerate() {
        let turn = FRONT + (x - 0.08) / 2.2;
        let (arm, hook) = bracket(face(2.75, turn, -0.05), 0.55);
        parts.push(arm);
        let light = Lamp::Flame { over: 2.6 };
        parts.extend(lantern(hook, 0.62, (i == 0).then_some(light)));
    }
    parts
}

/// The old tree that winds up round it, and its blossom.
fn bough() -> Vec<Generator> {
    const FROM: f32 = 0.10;
    let turn = |i: usize| FRONT + 1.05 + 0.36 * i as f32;
    let high = |i: usize| -0.10 + 0.66 * i as f32;
    let line: Vec<[f32; 4]> = (0..15)
        .map(|i| {
            let [x, y, z] = face(high(i), turn(i), FROM);
            [x, y, z, 0.29 - 0.0165 * i as f32]
        })
        .collect();
    let mut parts = vec![limb(&line, [9, 3], Coat::Bark)];
    for (i, (at, half)) in [
        (4, [0.52, 0.34, 0.46]),
        (6, [0.44, 0.26, 0.42]),
        (8, [0.66, 0.40, 0.58]),
        (10, [0.46, 0.28, 0.44]),
        (14, [0.50, 0.34, 0.48]),
    ]
    .into_iter()
    .enumerate()
    {
        let out = face(high(at), turn(at) + 0.08, 0.30);
        let coat = [Coat::Blossom, Coat::Leaf][i % 2];
        // Six lumps, not seven: with a world's weather on its 240 parts the
        // tower stood at the brim of what one record may hold.
        parts.push(tuft(out, half, 6, i + 1, coat));
        if i % 2 == 0 {
            parts.push(wisteria(plus(out, [0.0, -half[1] * 0.5, 0.0]), 0.95, 0.15));
        }
    }
    parts
}

/// The balcony on its curved timbers, a rail of gold, and the spyglass.
fn balcony() -> Vec<Generator> {
    let [x, top, z] = BALCONY;
    let floor = [
        (GALLERY - 0.16, -0.26),
        (GALLERY, -0.20),
        (GALLERY, 0.0),
        (0.0, 0.0),
    ];
    let mut parts = vec![firm(cut_round(&floor, 28, BALCONY, Coat::Wood))];
    for i in 0..5 {
        let turn = -0.80 + 0.46 * (i as f32 - 2.0);
        let [ex, _, ez] = round(turn, GALLERY - 0.22, 0.0);
        let [wx, _, wz] = face(4.7, turn, -0.10);
        let mid = [(wx + x + ex) / 2.0, (wz + z + ez) / 2.0];
        parts.push(limb(
            &[
                [wx, top - 1.80, wz, 0.13],
                [mid[0], top - 1.15, mid[1], 0.12],
                [x + ex, top - 0.18, z + ez, 0.10],
            ],
            [7, 4],
            Coat::Wood,
        ));
    }
    // The rail, round the part of the floor that is out of the wall.
    let on = |turn: f32, y: f32| plus([x, 0.0, z], round(turn, GALLERY - 0.12, top + y));
    let from = -2.62;
    let along = |i: usize| from + 3.72 * i as f32 / 11.0;
    for i in 0..12 {
        let [px, _, pz] = on(along(i), 0.0);
        let knob = i % 3 == 1;
        parts.push(limb(
            &[[px, top - 0.02, pz, 0.055], [px, top + 0.88, pz, 0.034]],
            [6, 2],
            Coat::Pale,
        ));
        if knob {
            parts.push(boss([0.10; 3], [8, 10], on(along(i), 1.00), Coat::Gold));
        }
    }
    for (y, thick) in [(0.90, 0.052), (0.13, 0.034)] {
        let line: Vec<[f32; 4]> = (0..12)
            .map(|i| {
                let [px, py, pz] = on(along(i), y);
                [px, py, pz, thick]
            })
            .collect();
        parts.push(firm(limb(&line, [7, 3], Coat::Gold)));
    }
    // The way out onto it.
    let door = Door {
        half: 0.42,
        tall: 1.15,
        round: false,
        frame: Coat::Smooth,
    };
    let turn = FRONT + 0.25;
    parts.extend(door.at(face(top + 0.02, turn, -0.02), looking(turn)));
    // The spyglass, on the sky.
    let eye = plus(BALCONY, [0.95, 1.12, -0.55]);
    let ray = |t: f32, r: f32| {
        let [px, py, pz] = plus(eye, [0.62 * t, 0.52 * t, -0.42 * t]);
        [px, py, pz, r]
    };
    for (from, to, r, coat) in [
        (-0.62, 0.15, 0.085, Coat::Gold),
        (0.05, 0.75, 0.115, Coat::VioletPaint),
        (0.68, 1.42, 0.150, Coat::Gold),
    ] {
        parts.push(limb(&[ray(from, r), ray(to, r)], [12, 2], coat));
    }
    parts.push(limb(
        &[ray(1.36, 0.125), ray(1.44, 0.125)],
        [12, 2],
        Coat::Mana,
    ));
    for i in 0..3 {
        let turn = TAU * i as f32 / 3.0 + 0.4;
        let [fx, _, fz] = round(turn, 0.36, 0.0);
        parts.push(limb(
            &[
                [eye[0], eye[1], eye[2], 0.034],
                [eye[0] + fx, top - 0.01, eye[2] + fz, 0.028],
            ],
            [6, 2],
            Coat::Wood,
        ));
    }
    for (i, turn) in [-1.75, 0.15].into_iter().enumerate() {
        let at = plus([x, 0.0, z], round(turn, GALLERY + 0.02, top - 0.05));
        parts.push(tuft(
            at,
            [0.42, 0.20, 0.36],
            6,
            i + 31,
            [Coat::Leaf, Coat::Blossom][i % 2],
        ));
        parts.push(wisteria(
            plus(at, [0.0, -0.10, 0.0]),
            0.62 + 0.2 * (i % 2) as f32,
            0.13,
        ));
    }

    parts
}

/// The turret on its corbel, in a hat of its own.
fn turret() -> Vec<Generator> {
    let wall = [
        (0.0, -1.75),
        (0.16, -1.62),
        (0.30, -1.20),
        (0.62, -0.45),
        (0.96, -0.02),
        (0.96, 0.12),
        (0.86, 0.20),
        (0.84, 1.90),
        (0.0, 1.90),
    ];
    let mut parts = vec![firm(thrown(&wall, 20, TURRET, Coat::Stone))];
    parts.push(hoop(
        [0.965, 0.045],
        [6, 22],
        plus(TURRET, [0.0, 0.05, 0.0]),
        Coat::Gold,
    ));
    parts.push(boss(
        [0.15, 0.22, 0.15],
        [8, 10],
        plus(TURRET, [0.0, -1.80, 0.0]),
        Coat::Gold,
    ));
    let window = Lancet {
        half: 0.21,
        tall: 0.62,
        rows: 2,
        glass: 0,
    };
    for turn in [-2.30, 2.75] {
        let at = plus(TURRET, round(turn, 0.845, 0.52));
        parts.extend(window.at(at, looking(turn)));
    }
    let hat = Hat {
        eaves: plus(TURRET, [0.0, 1.92, 0.0]),
        radius: 1.28,
        height: 2.75,
        lean: [-0.75, 0.10],
        slates: Coat::Indigo,
        trim: Coat::Gold,
    };
    parts.extend(hat.build());
    parts.push(hat.band(0.48));
    parts.push(hat.drop());
    parts
}

/// The chamber: ribs that spread to carry it, windows of coloured glass all
/// round, gold between them.
fn chamber() -> Vec<Generator> {
    let wall = [
        (2.24, -0.08),
        (2.52, 0.04),
        (2.54, 0.24),
        (2.36, 0.38),
        (2.40, 0.55),
        (2.40, 2.30),
        (2.30, CHAMBER),
        (0.0, CHAMBER),
    ];
    let mut parts = vec![firm(thrown(&wall, 30, HEART, Coat::Smooth))];
    parts.push(hoop(
        [2.545, 0.05],
        [6, 32],
        plus(HEART, [0.0, 0.14, 0.0]),
        Coat::Gold,
    ));
    let window = Lancet {
        half: 0.40,
        tall: 1.02,
        rows: 2,
        glass: 0,
    };
    for i in 0..6 {
        let turn = FRONT + TAU * i as f32 / 6.0;
        let at = plus(HEART, round(turn, 2.415, 0.56));
        parts.extend(Lancet { glass: i, ..window }.at(at, looking(turn)));
        // A rib from the shaft out under the chamber, and up its wall.
        let turn = turn + TAU / 12.0;
        let [ax, ay, az] = face(8.75, turn, 0.0);
        let [bx, by, bz] = plus(HEART, round(turn, 1.98, -0.62));
        let [cx, cy, cz] = plus(HEART, round(turn, 2.50, -0.02));
        parts.push(limb(
            &[[ax, ay, az, 0.08], [bx, by, bz, 0.13], [cx, cy, cz, 0.15]],
            [7, 4],
            Coat::Smooth,
        ));
        let up = |out: f32, y: f32, r: f32| {
            let [x, y, z] = plus(HEART, round(turn, out, y));
            [x, y, z, r]
        };
        parts.push(limb(
            &[
                up(2.40, 0.34, 0.085),
                up(2.42, 1.30, 0.075),
                up(2.38, 2.45, 0.080),
            ],
            [7, 3],
            Coat::Gold,
        ));
    }
    parts
}

/// The great hat, its dormer, and the star at its tip.
fn hat() -> Vec<Generator> {
    let hat = Hat {
        eaves: plus(HEART, [0.0, CHAMBER + 0.02, 0.0]),
        radius: 3.35,
        height: 5.75,
        lean: [2.05, 0.25],
        slates: Coat::Violet,
        trim: Coat::Gold,
    };
    let mut parts = hat.build();
    parts.push(hat.band(0.30));
    parts.push(hat.band(0.60));
    let [x, y, z] = hat.tip();
    parts.push(limb(
        &[[x, y + 0.05, z, 0.022], [x, y - 0.45, z, 0.022]],
        [6, 2],
        Coat::Gold,
    ));
    parts.extend(star([x, y - 0.82, z], 0.46, Coat::Gold));
    // The dormer.
    let [dx, dy, dz] = plus(hat.eaves, [0.05, 0.0, -1.80]);
    parts.push(worn(
        [1.02, 1.30, 1.70],
        0.30,
        [dx, dy + 0.98, dz + 0.35],
        Coat::Smooth,
    ));
    parts.extend(moon_window([dx, dy + 1.02, dz - 0.515], 0.45, quat_y(0.0)));
    let small = Hat {
        eaves: [dx, dy + 1.58, dz + 0.12],
        radius: 0.92,
        height: 1.65,
        lean: [-0.45, -0.05],
        slates: Coat::Indigo,
        trim: Coat::Gold,
    };
    parts.extend(small.build());
    parts.push(small.drop());
    parts
}

/// The orb: a stone arm out of the shaft, golden claws, amethyst light.
fn orb() -> Vec<Generator> {
    const R: f32 = 0.62;
    let [x, y, z] = ORB;
    let mut parts = vec![
        limb(
            &[
                [0.90, 7.90, 0.35, 0.34],
                [2.10, 8.10, 0.60, 0.27],
                [2.90, 8.80, 0.75, 0.21],
                [x, y - R - 0.25, z, 0.19],
            ],
            [10, 4],
            Coat::Smooth,
        ),
        cushion(
            [0.36, 0.13, 0.36],
            [0.7, 1.0],
            [8, 16],
            [x, y - R - 0.16, z],
            Coat::Gold,
        ),
        lit(
            boss([R; 3], [16, 24], ORB, Coat::Violetlight),
            Lamp::Bulb { over: 3.4 },
        ),
        tipped(hoop([R + 0.10, 0.028], [6, 30], ORB, Coat::Gold), upright()),
    ];
    for i in 0..5 {
        let turn = TAU * i as f32 / 5.0 + 0.3;
        let on = |out: f32, up: f32, r: f32| {
            let [px, py, pz] = plus(ORB, round(turn, out, up));
            [px, py, pz, r]
        };
        parts.push(limb(
            &[
                on(0.20, -R - 0.14, 0.085),
                on(0.62, -0.50, 0.085),
                on(0.76, 0.02, 0.070),
                on(0.58, 0.46, 0.045),
                on(0.40, 0.60, 0.014),
            ],
            [7, 3],
            Coat::Gold,
        ));
    }
    parts
}

fn build_tree() -> Generator {
    let shaft_line = firm(limb(&SHAFT, [28, 3], Coat::Stone));
    let mut parts = foot();
    parts.extend(bough());
    parts.extend(balcony());
    parts.extend(turret());
    parts.extend(chamber());
    parts.extend(hat());
    parts.extend(orb());
    for y in [4.45, 8.35] {
        let [x, y, z, r] = shaft(y);
        parts.push(hoop([r + 0.015, 0.06], [6, 30], [x, y, z], Coat::Gold));
    }
    // Windows up the stair.
    parts.extend(moon_window(face(5.35, -2.05, 0.02), 0.50, looking(-2.05)));
    let slit = Lancet {
        half: 0.24,
        tall: 0.80,
        rows: 2,
        glass: 3,
    };
    for (y, turn) in [(2.85, -2.75), (2.30, 0.10), (5.05, 1.75)] {
        parts.extend(slit.at(face(y, turn, -0.03), looking(turn)));
    }
    for (foot, height, radius, turn, night) in [
        ([-2.35, 0.0, -2.75], 0.62, 0.30, 3.6, false),
        ([2.65, 0.0, -2.35], 0.70, 0.30, 5.6, true),
    ] {
        let kind = if night { NIGHT } else { RED };
        parts.extend(
            Toadstool {
                foot,
                height,
                radius,
                turn,
                spots: 3,
                ..kind
            }
            .build(),
        );
    }
    parts.push(footing(5.2, 5.2, [0.0, 0.0], 9.0));
    let mut tower = nest(shaft_line, parts);
    // Its life: an arcane hum, and sparks that whirl about the orb.
    tower.audio = fx::arcane_hum();
    attach(&mut tower, fx::arcane_sparkle(ORB, 0x0A5C_0B12));
    tower
}
