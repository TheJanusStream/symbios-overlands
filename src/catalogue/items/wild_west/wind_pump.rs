//! Wind pump - a Wild West prop. A timber tower over a stone well, on its
//! head a painted wheel of sixteen sails that a tail with a gilt star keeps
//! in the wind; below, a cast pump fills a tub.
//!
//! The head turns with the room's wind and carries the wheel, which turns
//! by itself: a hub within a hub.

use std::f32::consts::{FRAC_PI_2, FRAC_PI_4};

use crate::catalogue::items::util::{
    bind, boss, carried, drum, firm, hoop, id_quat, limb, nest, plus, quat_mul, quat_x, quat_y,
    quat_z, slab, steady, tipped, turning, turns, vane,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::coats::Coat;
use super::desert::tuft;
use super::fx;
use super::joinery::{cask, rod, rods};
use super::signs::{cutout, star};

pub struct WindPump;

impl CatalogueEntry for WindPump {
    fn slug(&self) -> &'static str {
        "wind_pump"
    }
    fn name(&self) -> &'static str {
        "Wind Pump"
    }
    fn description(&self) -> &'static str {
        "Timber wind pump over a stone well: a painted wheel of sixteen sails, its tail turned by the wind."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Prop
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::WildWest]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::FRONTIER_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 1.5,
            min_spawn_dist: 20.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The tower's height, and how far its legs stand out below and above.
const TALL: f32 = 5.6;
const FOOT: f32 = 0.82;
const TOP: f32 = 0.17;
/// The wheel's height, its half width, and how far before the tower it runs.
const HEAD: f32 = 5.98;
const WHEEL: f32 = 1.18;
const FRONT: f32 = 0.50;

/// Half the tower's width at `y`.
fn half(y: f32) -> f32 {
    FOOT + (TOP - FOOT) * y / TALL
}

/// Four legs, girts and crossed braces, a landing under the head, a ladder.
fn tower() -> Vec<Generator> {
    let mut parts = Vec::new();
    let corner = |i: usize, y: f32| {
        let turn = FRAC_PI_4 + FRAC_PI_2 * i as f32;
        let out = half(y) * std::f32::consts::SQRT_2;
        [out * turn.cos(), y, out * turn.sin()]
    };
    let levels = [0.55, 2.05, 3.45, 4.75];
    for i in 0..4 {
        let [a, b] = [corner(i, 0.0), corner(i, TALL)];
        parts.push(firm(limb(
            &[[a[0], a[1], a[2], 0.075], [b[0], b[1], b[2], 0.050]],
            [6, 2],
            Coat::Silver,
        )));
        for (k, &y) in levels.iter().enumerate() {
            let j = (i + 1) % 4;
            parts.push(rod(corner(i, y), corner(j, y), [0.036; 2], Coat::Raw));
            if k + 1 < levels.len() {
                let up = levels[k + 1];
                let [from, to] = if (i + k) % 2 == 0 { [i, j] } else { [j, i] };
                parts.push(rod(
                    corner(from, y),
                    corner(to, up),
                    [0.024; 2],
                    Coat::Silver,
                ));
            }
        }
    }
    let landing = 4.98;
    parts.push(slab(
        [1.02, 0.06, 1.02],
        [0.0, landing + 0.005, 0.0],
        Coat::Raw,
    ));
    for i in 0..4 {
        let turn = quat_y(FRAC_PI_2 * i as f32);
        let kick = [0.100, 0.094][i % 2];
        parts.extend(carried(
            vec![
                slab(
                    [1.10, kick, 0.05],
                    [0.0, landing + 0.02, -0.53],
                    Coat::Oxblood,
                ),
                rod(
                    [-0.49, landing, -0.49],
                    [-0.49, landing + 0.46, -0.49],
                    [0.022; 2],
                    Coat::Raw,
                ),
                rod(
                    [-0.49, landing + 0.44, -0.49],
                    [0.49, landing + 0.44, -0.49],
                    [0.018; 2],
                    Coat::Raw,
                ),
            ],
            [0.0; 3],
            turn,
            1.0,
        ));
    }
    for e in [-1.0, 1.0] {
        parts.push(rod(
            [FOOT + 0.10, 0.0, e * 0.17],
            [half(4.9) + 0.12, 4.95, e * 0.15],
            [0.026, 0.022],
            Coat::Raw,
        ));
    }
    for i in 0..13 {
        let y = 0.35 + 0.35 * i as f32;
        let x = half(y) + 0.10 + 0.02 * y / 4.9;
        parts.push(rod([x, y, -0.17], [x, y, 0.17], [0.016; 2], Coat::Raw));
    }
    // The rod that the wheel lifts, down to the pump.
    parts.push(rod(
        [0.0, 0.5, 0.0],
        [0.0, 5.7, 0.0],
        [0.020; 2],
        Coat::Oxblood,
    ));
    parts
}

/// The wheel round its own middle, facing the front: sails by turns in two
/// paints, set aslant to the wind.
fn wheel() -> Vec<Generator> {
    let r = WHEEL;
    let mut parts = Vec::new();
    let sail = [
        [-0.072 * r, 0.40 * r],
        [0.072 * r, 0.40 * r],
        [0.165 * r, 0.985 * r],
        [0.0, 1.0 * r],
        [-0.165 * r, 0.985 * r],
    ];
    let mut bits = Vec::new();
    for (i, turn) in turns(16) {
        let coat = if i % 2 == 0 {
            Coat::Cream
        } else {
            Coat::Oxblood
        };
        bits.extend(carried(
            vec![cutout(&sail, [0.0; 3], coat)],
            [0.0; 3],
            quat_mul(quat_z(turn), quat_y(0.42)),
            1.0,
        ));
        if i % 4 == 0 {
            let on = |out: f32| {
                [
                    out * r * (turn + 0.196).cos(),
                    out * r * (turn + 0.196).sin(),
                    0.02,
                ]
            };
            bits.push(rod(on(0.0), on(0.90), [0.020, 0.014], Coat::Iron));
        }
    }
    parts.extend(bind(bits));
    for (share, thick) in [(0.52, 0.016), (0.90, 0.018)] {
        parts.push(tipped(
            hoop([share * r, thick], [6, 32], [0.0, 0.0, 0.03], Coat::Iron),
            quat_x(FRAC_PI_2),
        ));
    }
    parts
}

/// The head on the tower's top: gear box, the wheel before it, and the tail
/// behind, with a star on both its sides.
fn head() -> Generator {
    let hub = boss([0.13, 0.15, 0.20], [8, 14], [0.0, HEAD, 0.0], Coat::Oxblood);
    let axle = boss([0.10, 0.10, 0.09], [8, 14], [0.0, HEAD, -FRONT], Coat::Gilt);
    let sails = carried(wheel(), [0.0, HEAD, -FRONT], id_quat(), 1.0);
    let mut parts = vec![rod(
        [0.0, HEAD, -0.42],
        [0.0, HEAD, 0.95],
        [0.036, 0.026],
        Coat::Iron,
    )];
    parts.push(rod(
        [0.0, HEAD - 0.30, 0.0],
        [0.0, HEAD, 0.0],
        [0.05; 2],
        Coat::Iron,
    ));
    parts.push(rod(
        [0.0, HEAD + 0.14, 0.05],
        [0.0, HEAD + 0.02, 0.92],
        [0.012; 2],
        Coat::Iron,
    ));
    let tail = [
        [0.0, -0.10],
        [0.30, -0.24],
        [0.86, -0.40],
        [0.74, 0.0],
        [0.86, 0.40],
        [0.30, 0.24],
        [0.0, 0.10],
    ];
    for e in [-1.0, 1.0] {
        let side = vec![
            cutout(
                &tail.map(|[x, y]| [e * x, y]),
                [0.0, 0.0, -0.006],
                Coat::Turquoise,
            ),
            cutout(&star(0.17), [-e * 0.45, 0.0, -0.014], Coat::Gilt),
        ];
        // Drawn to the front, the one side looks to -X now, the other to +X.
        let turn = quat_y(e * FRAC_PI_2);
        parts.extend(carried(side, [0.0, HEAD, 0.86], turn, 1.0));
    }
    let mut all = bind(parts);
    all.push(turning(axle, [0.0, 0.0, 1.0], steady(-55.0), sails));
    turning(hub, [0.0, 1.0, 0.0], vane([0.0, 0.0, 1.0]), all)
}

/// The cast pump on the well's lid, its spout over a tub.
fn pump() -> Vec<Generator> {
    let z = -0.30;
    let on = |x: f32, y: f32, dz: f32| [x, 0.46 + y, z + dz];
    let green = Coat::Turquoise;
    let mut parts = vec![
        drum(0.12, 0.03, 14, on(0.0, 0.015, 0.0), Coat::Iron),
        rod(on(0.0, 0.0, 0.0), on(0.0, 0.50, 0.0), [0.055, 0.050], green),
        rod(
            on(0.0, 0.42, 0.0),
            on(0.0, 0.66, 0.0),
            [0.085, 0.090],
            green,
        ),
        rod(
            on(0.0, 0.66, 0.0),
            on(0.0, 0.75, 0.0),
            [0.095, 0.035],
            Coat::Iron,
        ),
        rod(
            on(0.0, 0.72, 0.0),
            on(0.0, 0.98, 0.0),
            [0.014; 2],
            Coat::Iron,
        ),
    ];
    parts.extend(rods(
        &[
            [0.0, 0.98, z - 0.06, 0.034],
            [0.0, 0.99, z - 0.26, 0.030],
            [0.0, 0.92, z - 0.33, 0.028],
        ],
        green,
    ));
    parts.extend(rods(
        &[
            [0.0, 1.43, z - 0.01, 0.018],
            [0.12, 1.40, z + 0.02, 0.020],
            [0.40, 1.16, z + 0.06, 0.016],
            [0.50, 0.98, z + 0.06, 0.022],
        ],
        Coat::Iron,
    ));
    parts
}

fn build_tree() -> Generator {
    let well = firm(drum(0.56, 0.44, 24, [0.0, 0.20, 0.0], Coat::FieldStone));
    let mut parts = vec![
        drum(0.60, 0.05, 20, [0.0, 0.435, 0.0], Coat::Raw),
        slab([0.10, 0.03, 1.0], [0.20, 0.470, 0.0], Coat::Silver),
        slab([0.10, 0.03, 1.0], [-0.20, 0.470, 0.0], Coat::Silver),
    ];
    parts.extend(tower());
    parts.extend(pump());
    // The tub under the spout: the lower half of a cask.
    parts.extend(carried(
        cask(0.25, 0.44, Coat::Raw, Coat::Water),
        [0.0, 0.0, -0.92],
        id_quat(),
        1.0,
    ));
    for (x, z, salt) in [(-0.62, -0.62, 2), (0.66, -0.40, 6), (0.45, 0.72, 8)] {
        parts.extend(carried(
            tuft(0.28, salt),
            plus([0.0; 3], [x, 0.0, z]),
            id_quat(),
            1.0,
        ));
    }
    let mut parts = bind(parts);
    let mut head = head();
    head.audio = fx::windmill_creak();
    parts.push(head);
    nest(well, parts)
}
