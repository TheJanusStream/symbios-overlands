//! Hydroponics - a Space-Outpost structure one walks into: a glass vault
//! over long white beds, salads in the front and tomatoes on their stakes
//! behind, warm lamps under the ridge. A module blown up like a cushion is
//! tied on at its end, and a blue ball on golden legs holds the water.

use std::f32::consts::PI;

use crate::catalogue::items::fx::light::{Lamp, lit};
use crate::catalogue::items::util::{
    bind, block, boss, cut_round, drum, firm, footing, hoop, id_quat, jitter, limb, nest, quat_y,
    round, slab, tipped, turns, worn,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::coats::Coat;
use super::fx;
use super::garden::Garden;
use super::pictures::Picture;
use super::shells::{bellows, facing, glints, leg, lying_x, passage, porthole, puffed, ramp, rod};

/// The top of the floor, and where the vault springs from its low wall.
const FLOOR: f32 = 0.34;
const SPRING: f32 = 1.16;
/// The vault's radius, and its two ends.
const R: f32 = 2.2;
const ENDS: [f32; 2] = [-4.3, 2.3];
const BAYS: usize = 5;
/// The middle of the way in, and half its width.
const WAY: f32 = -1.0;
const HALF: f32 = 0.66;
/// Where the vault's long bars run, as turns from its front spring.
const BARS: [f32; 5] = [0.20 * PI, 0.35 * PI, 0.5 * PI, 0.65 * PI, 0.80 * PI];

pub struct Hydroponics;

impl CatalogueEntry for Hydroponics {
    fn slug(&self) -> &'static str {
        "hydroponics"
    }
    fn name(&self) -> &'static str {
        "Hydroponics"
    }
    fn description(&self) -> &'static str {
        "A glass vault with salads and tomatoes in long beds, a puffed white module at its end, a blue ball of water."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    /// Leads a settlement of its theme as its landmark (#1783).
    fn leads(&self) -> bool {
        true
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::SpaceOutpost]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::OUTPOST_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 6.0,
            min_spawn_dist: 36.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The point of the vault `turn` round from its front spring, `out` of it.
fn vault(x: f32, turn: f32, out: f32) -> [f32; 3] {
    [x, SPRING + (R + out) * turn.sin(), -(R + out) * turn.cos()]
}

/// The x of rib `i`.
fn rib(i: usize) -> f32 {
    ENDS[0] + (ENDS[1] - ENDS[0]) * i as f32 / BAYS as f32
}

/// The vault: ribs, long bars, and light on some of its panes.
fn glass() -> Vec<Generator> {
    let mut parts = Vec::new();
    for i in 0..=BAYS {
        let end = i == 0 || i == BAYS;
        let arc: Vec<[f32; 4]> = (0..=10)
            .map(|k| {
                let [x, y, z] = vault(rib(i), PI * k as f32 / 10.0, 0.0);
                [x, y, z, if end { 0.095 } else { 0.060 }]
            })
            .collect();
        parts.push(limb(&arc, [8, 2], Coat::White));
    }
    for (k, turn) in BARS.into_iter().enumerate() {
        let thick = if k == 2 { 0.060 } else { 0.032 };
        parts.push(rod(
            vault(rib(0), turn, 0.0),
            vault(rib(BAYS), turn, 0.0),
            thick,
            Coat::White,
        ));
    }
    for i in 0..BAYS {
        let [a, b] = [rib(i) + 0.05, rib(i + 1) - 0.05];
        for (k, from, to) in [
            (0, 0.03 * PI, BARS[0]),
            (1, BARS[0], BARS[1]),
            (2, BARS[1], BARS[2]),
            (3, BARS[3], BARS[4]),
            (4, BARS[4], 0.97 * PI),
        ] {
            if (i * 3 + k * 2) % 5 > 1 || (k == 0 && i == 2) {
                continue;
            }
            let mid = (from + to) / 2.0;
            // The light comes down from the upper of its two bars.
            let [from, to] = if mid > PI / 2.0 {
                [to, from]
            } else {
                [from, to]
            };
            let pane = [
                vault(a, from, -0.01),
                vault(b, from, -0.01),
                vault(b, to, -0.01),
                vault(a, to, -0.01),
            ];
            parts.extend(glints(pane, [0.0, mid.sin(), -mid.cos()]));
        }
    }
    // The end toward the open: uprights and a crossbar in the arch.
    let x = ENDS[0];
    for z in [-1.1_f32, 0.0, 1.1] {
        parts.push(rod(
            [x, SPRING - 0.05, z],
            [x, SPRING + (R * R - z * z).sqrt(), z],
            0.040,
            Coat::White,
        ));
    }
    parts.push(rod([x, 2.42, -1.82], [x, 2.42, 1.82], 0.036, Coat::White));
    for (z0, z1, y0, y1) in [(-1.06, -0.05, 1.20, 2.40), (0.06, 1.05, 2.46, 3.10)] {
        // The upper pane's light comes up from the crossbar.
        let [y0, y1] = if y0 > 2.4 { [y1, y0] } else { [y0, y1] };
        let pane = [[x, y0, z0], [x, y0, z1], [x, y1, z1], [x, y1, z0]];
        parts.extend(glints(pane, [-1.0, 0.0, 0.0]));
    }
    parts
}

/// The low white walls the vault stands on, a stripe along their crown.
fn walls() -> Vec<Generator> {
    let mut parts = Vec::new();
    let high = SPRING - FLOOR + 0.06;
    let mid = FLOOR - 0.04 + high / 2.0;
    let mut run = |a: [f32; 2], b: [f32; 2]| {
        let along = (b[0] - a[0]).abs() > (b[1] - a[1]).abs();
        let mid = if along { mid } else { mid - 0.004 };
        let long = (b[0] - a[0]).hypot(b[1] - a[1]);
        let [x, z] = [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0];
        let size = |thick: f32, high: f32, more: f32| {
            if along {
                [long + more, high, thick]
            } else {
                [thick, high, long + more]
            }
        };
        parts.push(firm(worn(
            size(0.22, high, 0.0),
            0.05,
            [x, mid, z],
            Coat::White,
        )));
        for (up, high, coat) in [
            (0.52, 0.055, Coat::Amber),
            (0.595, 0.085, Coat::Orange),
            (0.675, 0.055, Coat::Red),
        ] {
            parts.push(slab(size(0.25, high, -0.09), [x, FLOOR + up, z], coat));
        }
    };
    run([ENDS[0] - 0.118, R], [ENDS[1] + 0.11, R]);
    run([ENDS[0] - 0.118, -R], [WAY - HALF, -R]);
    run([WAY + HALF, -R], [ENDS[1] + 0.11, -R]);
    run([ENDS[0], -R + 0.08], [ENDS[0], R - 0.08]);
    parts
}

/// The round porch before the way in, and the slope that leads up to it.
fn porch() -> Vec<Generator> {
    let mut parts = vec![ramp(WAY, [-5.0, -2.56], FLOOR, 1.5, Coat::Printed)];
    let [front, back] = [-3.02, -2.16];
    let top = FLOOR + 1.52;
    parts.extend(passage(WAY, [front, back], [FLOOR, top], 0.80));
    for e in [-1.0, 1.0] {
        // What its foot stands on.
        parts.push(firm(slab(
            [0.30, FLOOR, 0.86],
            [WAY + e * 0.84, FLOOR / 2.0 - 0.02, -2.72],
            Coat::Clay,
        )));
    }
    parts.extend(Picture::Leaf.plate(
        [WAY, top + 0.98, front - 0.02],
        id_quat(),
        0.62,
        Coat::White,
    ));
    parts.push(rod(
        [WAY, top + 0.74, front],
        [WAY, top + 1.05, front + 0.02],
        0.03,
        Coat::Silver,
    ));
    parts
}

/// The beds and what grows in them.
fn beds() -> Vec<Generator> {
    let mut parts = Vec::new();
    let mut green = Garden::new(71);
    let rim = 0.62;
    for (from, to, z) in [
        (-4.0, 1.95, 1.52),
        (-4.0, -1.95, -1.52),
        (-0.05, 1.95, -1.52),
    ] {
        let [x, long] = [(from + to) / 2.0, to - from];
        parts.push(firm(worn(
            [long, 0.36, 0.86],
            0.06,
            [x, FLOOR + rim - 0.16, z],
            Coat::White,
        )));
        parts.push(slab(
            [long - 0.12, 0.03, 0.74],
            [x, FLOOR + rim + 0.012, z],
            Coat::Earth,
        ));
        for e in [-1.0, 1.0] {
            parts.push(firm(slab(
                [0.16, 0.34, 0.60],
                [x + e * (long / 2.0 - 0.30), FLOOR + 0.14, z],
                Coat::Clay,
            )));
        }
        let top = FLOOR + rim + 0.02;
        if z > 0.0 {
            for i in 0..9 {
                let x = from + 0.36 + 0.655 * i as f32;
                let coat = if i % 4 == 3 { Coat::Amber } else { Coat::Red };
                green.staked(
                    [x, top, z + 0.10 * jitter(i, 4)],
                    1.05 + 0.18 * jitter(i, 5),
                    coat,
                );
            }
        } else {
            let n = (long / 0.36) as usize;
            for i in 0..n {
                for k in 0..2 {
                    let x = from + 0.22 + (long - 0.44) * i as f32 / (n - 1) as f32;
                    let coats = match (i / 2 + k) % 3 {
                        0 => [Coat::Fresh, Coat::Fresh],
                        1 => [Coat::Red, Coat::Leaf],
                        _ => [Coat::Leaf, Coat::Fresh],
                    };
                    green.rosette([x, top, z - 0.18 + 0.36 * k as f32], 0.27, coats);
                }
            }
        }
    }
    parts.extend(green.grown());
    // A basket of what was picked, on the path.
    parts.push(cut_round(
        &[
            (0.0, 0.0),
            (0.16, 0.0),
            (0.22, 0.20),
            (0.19, 0.20),
            (0.17, 0.14),
            (0.0, 0.14),
        ],
        16,
        [0.35, FLOOR - 0.01, 0.62],
        Coat::Amber,
    ));
    let mut picked = Garden::new(72);
    for i in 0..7 {
        let a = 0.9 * i as f32;
        let out = if i == 6 { 0.0 } else { 0.105 };
        let coat = [Coat::Red, Coat::Fruit][i % 2];
        picked.fruit(
            [
                0.35 + out * a.cos(),
                FLOOR + 0.19 + 0.05 * (i / 6) as f32,
                0.62 + out * a.sin(),
            ],
            0.052,
            coat,
        );
    }
    parts.extend(picked.grown());
    parts
}

/// The lamps under the ridge.
fn lamps() -> Vec<Generator> {
    let mut parts = Vec::new();
    for x in [-2.98, 0.98] {
        let y = 2.62;
        parts.push(rod(
            [x, y + 0.20, 0.0],
            [x, SPRING + R - 0.02, 0.0],
            0.012,
            Coat::Silver,
        ));
        parts.push(cut_round(
            &[
                (0.27, 0.0),
                (0.29, 0.015),
                (0.10, 0.20),
                (0.04, 0.26),
                (0.0, 0.26),
            ],
            18,
            [x, y, 0.0],
            Coat::Orange,
        ));
        parts.push(lit(
            boss(
                [0.135, 0.105, 0.135],
                [8, 14],
                [x, y + 0.01, 0.0],
                Coat::NightLamp,
            ),
            Lamp::Bulb { over: 2.0 },
        ));
    }
    parts
}

/// The puffed module at the end, on its saddles.
fn module() -> Vec<Generator> {
    let y = 1.66;
    let mut parts = puffed(
        [2.72, y, 0.0],
        [1.0, 0.0, 0.0],
        [3.2, 1.38],
        3,
        [Coat::Cloth, Coat::Orange],
    );
    parts.push(bellows([2.16, y, 0.0], [2.86, y, 0.0], 1.02, 4));
    parts.push(firm(tipped(
        drum(1.10, 0.10, 28, [ENDS[1] + 0.02, y, 0.0], Coat::White),
        lying_x(),
    )));
    for x in [3.70, 4.90] {
        parts.push(firm(block([0.34, 0.86, 1.70], [x, 0.36, 0.0], Coat::Clay)));
    }
    for x in [3.72, 4.88] {
        parts.extend(porthole(
            [x, y + 0.22, -1.345],
            id_quat(),
            0.27,
            Coat::Orange,
        ));
    }
    parts.push(Picture::Pot.at([3.72, y + 0.19, -1.380], id_quat(), 0.40));
    parts.extend(Picture::Orange.plate([5.915, y, 0.0], facing(0.0), 0.86, Coat::White));
    parts.extend(porthole(
        [4.30, y + 0.22, 1.345],
        quat_y(PI),
        0.27,
        Coat::Orange,
    ));
    parts
}

/// The ball of water on its legs, and the pipe that comes from it.
fn water() -> Vec<Generator> {
    let [x, y, z] = [-5.32, 2.12, 1.05];
    let r = 0.78;
    let mut pump = firm(drum(0.20, 0.44, 16, [x, 0.22, z], Coat::White));
    pump.audio = fx::hydro_pump();
    let mut parts = vec![
        firm(boss([r; 3], [14, 24], [x, y, z], Coat::Sky)),
        hoop([r + 0.005, 0.045], [6, 32], [x, y, z], Coat::White),
        drum(0.17, 0.12, 16, [x, y + r + 0.01, z], Coat::Orange),
        pump,
        rod([x, 0.40, z], [x, y - r + 0.05, z], 0.055, Coat::Silver),
        limb(
            &[
                [x + 0.10, 0.30, z, 0.045],
                [x + 0.50, 0.30, z, 0.045],
                [x + 0.60, 0.50, z, 0.045],
                [x + 0.78, 0.62, z, 0.045],
                [x + 1.10, 0.62, z, 0.045],
            ],
            [8, 3],
            Coat::Orange,
        ),
    ];
    for (_, turn) in turns(3) {
        let turn = turn + PI / 6.0;
        let at = |out: f32, y: f32| {
            let [dx, y, dz] = round(turn, out, y);
            [x + dx, y, z + dz]
        };
        parts.extend(leg(
            at(0.70, y - 0.20),
            at(0.80, 0.0),
            at(0.45, y - 0.60),
            0.055,
        ));
    }
    parts.extend(Picture::Drop.plate([x, y + 0.08, z - r + 0.02], id_quat(), 0.62, Coat::White));
    parts
}

fn build_tree() -> Generator {
    let floor = firm(slab(
        [6.94, FLOOR - 0.12, 4.80],
        [-1.0, FLOOR / 2.0 - 0.06, 0.0],
        Coat::Printed,
    ));
    // The floor one sees belongs to the footing: in a town in trouble all
    // that is not dug in is knocked askew, each part by itself.
    let mut parts = vec![nest(
        footing(6.8, 4.66, [-1.0, 0.0], 6.0),
        vec![
            firm(slab(
                [7.0, 0.24, 4.86],
                [-1.0, FLOOR - 0.12, 0.0],
                Coat::Printed,
            )),
            slab([6.56, 0.03, 4.36], [-1.0, FLOOR + 0.005, 0.0], Coat::Hexes),
        ],
    )];
    parts.extend(glass());
    parts.extend(walls());
    parts.extend(porch());
    parts.extend(beds());
    parts.extend(lamps());
    parts.extend(module());
    parts.extend(water());
    nest(floor, bind(parts))
}
