//! Crash shelter - the poor Space-Outpost landmark. A capsule came down on
//! its side, black from the air, and whoever crawled out of it stayed. Its
//! parachute is stretched over the door as a porch, a stovepipe smokes over
//! it, its seats stand outside round a crate, and in the bowl of its heat
//! shield there is a garden.

use std::f32::consts::{FRAC_PI_2, TAU};

use bevy::math::{Mat3, Quat, Vec3};

use crate::catalogue::items::fx::light::{Lamp, lit};
use crate::catalogue::items::util::{
    bind, block, boss, cushion, cut_round, drum, firm, footing_disc, hoop, nest, plus, quat_mul,
    quat_x, quat_y, quat_z, slab, thrown, tipped, turned, up_along, upright, worn,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::{Fp4, Generator};
use crate::seeded_defaults::ThemeArchetype;

use super::coats::Coat;
use super::fx;
use super::garden::Garden;
use super::pictures::Picture;
use super::shells::{cat, girdle, panel, porthole, rod, strap};

/// The trodden ground it all stands on.
const GROUND: f32 = 0.24;
/// The middle of the capsule's broad end, and the way its nose points.
const FOOT: [f32; 3] = [-2.55, 1.62, 1.25];
const NOSE: [f32; 3] = [0.965, -0.235, -0.05];
/// The capsule's outline from its broad end to its nose.
/// Its long flank has points of its own, or the curve through them bulges
/// out over all that lies on it.
const HULL: [(f32, f32); 11] = [
    (0.0, 0.0),
    (1.72, 0.02),
    (1.95, 0.16),
    (1.98, 0.42),
    (1.815, 0.995),
    (1.65, 1.57),
    (1.485, 2.145),
    (1.32, 2.72),
    (1.12, 3.02),
    (0.86, 3.12),
    (0.0, 3.12),
];
/// The porch: its back edge high on the hull, its front edge on three poles.
const PORCH: [f32; 2] = [-2.75, 1.75];
const BACK: [f32; 2] = [2.92, 0.55];
const FRONT: [f32; 2] = [2.32, -2.95];

pub struct CrashShelter;

impl CatalogueEntry for CrashShelter {
    fn slug(&self) -> &'static str {
        "crash_shelter"
    }
    fn name(&self) -> &'static str {
        "Crash Shelter"
    }
    fn description(&self) -> &'static str {
        "A scorched capsule on its side made into a home: its striped parachute is the porch, a stove smokes, salad grows."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Landmark
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::SpaceOutpost]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::OUTPOST_POOR
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 7.0,
            min_spawn_dist: 36.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The point `along` the capsule's axis, `out` from it toward `turn`, which
/// counts from straight up toward the front.
fn on_hull(along: f32, out: f32, turn: f32) -> [f32; 3] {
    let axis = NOSE;
    let up = [-axis[1], axis[0], 0.0];
    [0, 1, 2].map(|k| {
        let front = [0.0, 0.0, -1.0][k];
        FOOT[k] + axis[k] * along + out * (turn.cos() * up[k] + turn.sin() * front)
    })
}

/// The hull's radius `along` its axis.
fn wide(along: f32) -> f32 {
    let at = HULL
        .windows(2)
        .find(|ends| ends[0].1 <= along && along <= ends[1].1);
    at.map_or(0.0, |ends| {
        let [(r, a), (s, b)] = [ends[0], ends[1]];
        r + (s - r) * (along - a) / (b - a)
    })
}

/// The point on the capsule's skin `along` its axis toward `turn`, `proud` of
/// it, and how a thing lies there: its Y out of the skin, its X toward the
/// nose.
fn on_skin(along: f32, turn: f32, proud: f32) -> ([f32; 3], Fp4) {
    let axis = Vec3::from(NOSE).normalize();
    let out = Vec3::from(on_hull(0.0, 1.0, turn)) - Vec3::from(FOOT);
    let out = (out - axis * out.dot(axis)).normalize();
    let slope = (wide(along + 0.08) - wide(along - 0.08)) / 0.16;
    let normal = (out - slope * axis).normalize();
    let ahead = (axis + slope * out).normalize();
    let lie = Quat::from_mat3(&Mat3::from_cols(ahead, normal, ahead.cross(normal)));
    let at = Vec3::from(on_hull(along, wide(along), turn)) + proud * normal;
    (at.to_array(), Fp4(lie.to_array()))
}

/// How a thing that looks along -Z looks out of a skin it would lie on.
fn looking_out(lie: Fp4) -> Fp4 {
    quat_mul(lie, quat_x(FRAC_PI_2))
}

/// The capsule: scorched skin, what is left of its stripes, patches.
fn capsule() -> Vec<Generator> {
    let way = up_along(NOSE);
    let band = |ends: [f32; 2], proud: f32, coat: Coat| {
        tipped(girdle(&HULL, ends, proud, FOOT, coat), way)
    };
    let mut parts = vec![
        firm(tipped(thrown(&HULL, 28, FOOT, Coat::Scorched), way)),
        band([0.55, 0.72], 0.022, Coat::Amber),
        band([0.78, 1.10], 0.024, Coat::Orange),
        band([1.16, 1.32], 0.022, Coat::Red),
        band([2.60, 2.78], 0.035, Coat::Silver),
        // The ring its shield was bolted to.
        tipped(
            hoop([1.80, 0.07], [8, 36], on_hull(0.06, 0.0, 0.0), Coat::Rust),
            way,
        ),
        // The collar at its nose, shut with a lid.
        tipped(
            drum(0.66, 0.50, 24, on_hull(3.28, 0.0, 0.0), Coat::Faded),
            way,
        ),
        tipped(
            hoop([0.66, 0.06], [8, 28], on_hull(3.50, 0.0, 0.0), Coat::Orange),
            way,
        ),
        tipped(
            drum(0.52, 0.06, 24, on_hull(3.545, 0.0, 0.0), Coat::Rust),
            way,
        ),
    ];
    // Patches: a flap of foil, a hatch lid, a plank or two.
    for (along, turn, size, coat) in [
        (1.95, -0.10, [0.62, 0.05, 0.46], Coat::Sky),
        (1.66, 0.34, [0.42, 0.05, 0.40], Coat::Faded),
        (1.78, -1.92, [0.62, 0.05, 0.46], Coat::Rust),
        (0.86, -0.80, [0.40, 0.06, 0.56], Coat::Faded),
        (2.26, -0.78, [0.40, 0.05, 0.34], Coat::Orange),
    ] {
        // One lies on the stripes, which stand out of the skin themselves.
        let proud = if along < 1.2 { 0.048 } else { 0.014 };
        let (at, lie) = on_skin(along, turn, proud);
        parts.push(tipped(slab(size, at, coat), lie));
        for e in [-1.0, 1.0] {
            let v = [e * (size[0] / 2.0 - 0.05), 0.025, size[2] / 2.0 - 0.06];
            parts.push(tipped(
                slab([0.05, 0.035, 0.05], plus(at, turned(lie, v)), Coat::Navy),
                lie,
            ));
        }
    }
    // What holds its nose up.
    parts.push(firm(tipped(
        block([0.70, 0.52, 0.90], [0.35, 0.32, 1.10], Coat::Clay),
        quat_y(0.2),
    )));
    parts.push(firm(tipped(
        block([0.60, 0.44, 0.60], [-1.0, 0.26, 2.45], Coat::Clay),
        quat_y(0.6),
    )));
    parts
}

/// The way in: a round hatch with a warm room behind its curtain, its lid
/// thrown open for a step.
fn door() -> Vec<Generator> {
    let at = [-1.55, 1.22, -0.44];
    let look = quat_x(-0.10);
    let out = |v: [f32; 3]| plus(at, turned(look, v));
    let lying = quat_mul(look, quat_x(-FRAC_PI_2));
    let ring = quat_mul(look, upright());
    let mut parts = vec![
        tipped(
            cut_round(
                &[
                    (0.0, -0.30),
                    (0.80, -0.30),
                    (0.80, 0.05),
                    (0.74, 0.10),
                    (0.0, 0.10),
                ],
                28,
                at,
                Coat::White,
            ),
            lying,
        ),
        tipped(
            hoop([0.74, 0.06], [8, 32], out([0.0, 0.0, -0.10]), Coat::Orange),
            ring,
        ),
        tipped(
            drum(0.68, 0.04, 28, out([0.0, 0.0, -0.095]), Coat::Room),
            lying,
        ),
        rod(
            out([-0.66, 0.36, -0.17]),
            out([0.66, 0.36, -0.17]),
            0.018,
            Coat::Gold,
        ),
    ];
    // The curtain, drawn to one side.
    for (i, x) in [0.56, 0.45, 0.34, 0.24].into_iter().enumerate() {
        let deep = -0.165 - 0.022 * (i % 2) as f32;
        parts.push(tipped(
            slab(
                [0.115, 0.84 - 0.05 * (i as f32 - 1.0).abs(), 0.022],
                out([x, -0.06, deep]),
                [Coat::Red, Coat::Faded][i % 2],
            ),
            look,
        ));
    }
    // Somebody's plant on the sill of what one sees of the room.
    parts.push(Picture::Pot.at(out([-0.30, -0.22, -0.125]), look, 0.46));
    parts.push(firm(tipped(
        drum(0.72, 0.13, 28, [-1.55, GROUND + 0.05, -1.35], Coat::White),
        quat_z(0.03),
    )));
    parts.push(tipped(
        hoop(
            [0.60, 0.035],
            [6, 28],
            [-1.55, GROUND + 0.115, -1.35],
            Coat::Orange,
        ),
        quat_z(0.03),
    ));
    // Two portholes beside it, two in a row behind.
    for (along, turn, r) in [
        (2.05, 1.36, 0.24),
        (0.32, 1.30, 0.20),
        (1.62, -1.25, 0.22),
        (2.20, -1.25, 0.22),
    ] {
        let (at, lie) = on_skin(along, turn, 0.008);
        parts.extend(porthole(at, looking_out(lie), r, Coat::Orange));
    }
    parts
}

/// The parachute over the door: seven gores, each a shade longer than its
/// neighbour, sagging from the hull to the poles.
fn porch() -> Vec<Generator> {
    const GORES: usize = 7;
    const STEPS: usize = 4;
    let mut parts = Vec::new();
    let each = (PORCH[1] - PORCH[0]) / GORES as f32;
    let sag = |t: f32| {
        let y = BACK[0] + (FRONT[0] - BACK[0]) * t - 0.42 * t * (1.0 - t);
        [y, BACK[1] + (FRONT[1] - BACK[1]) * t]
    };
    for i in 0..GORES {
        let x = PORCH[0] + each * (i as f32 + 0.5);
        let coat = [Coat::Orange, Coat::White][i % 2];
        for k in 0..STEPS {
            let [a, b] = [k, k + 1].map(|k| sag(k as f32 / STEPS as f32));
            let up = [0.0, a[1] - b[1], b[0] - a[0]];
            parts.push(strap(
                [x, a[0], a[1]],
                [x, b[0], b[1]],
                up,
                [
                    each + 0.003 * (k % 2) as f32 - 0.004,
                    0.024 + 0.003 * (i % 2) as f32,
                ],
                coat,
            ));
        }
        // The hem hangs, cut round by the wind.
        let [y, z] = sag(1.0);
        parts.push(tipped(
            slab(
                [each - 0.03, 0.24 + 0.05 * (i % 2) as f32, 0.022],
                [x, y - 0.11, z - 0.015],
                coat,
            ),
            quat_x(0.10),
        ));
    }
    for (i, x) in [PORCH[0] + 0.06, -0.50, PORCH[1] - 0.06]
        .into_iter()
        .enumerate()
    {
        let [y, z] = sag(1.0);
        parts.push(firm(drum(
            0.055,
            y - 0.02,
            10,
            [x, y / 2.0 + 0.02, z + 0.03],
            Coat::Bark,
        )));
        parts.push(boss(
            [0.075; 3],
            [6, 10],
            [x, y + 0.05, z + 0.03],
            Coat::Amber,
        ));
        // Its guy rope.
        let out = [-0.55, 0.05, 0.55][i];
        parts.push(rod(
            [x, y + 0.02, z + 0.03],
            [x + out, 0.02, z - 1.05],
            0.012,
            Coat::Faded,
        ));
        parts.push(rod(
            [x + out, -0.15, z - 1.0],
            [x + out, 0.18, z - 1.12],
            0.025,
            Coat::Bark,
        ));
    }
    // A string of lanterns under its edge; the middle one is a real lamp.
    let [y, z] = sag(1.0);
    for k in 0..6 {
        let x = PORCH[0] + 0.42 + 0.732 * k as f32;
        let hang = 0.30 + 0.07 * (k % 2) as f32;
        parts.push(rod(
            [x, y + 0.01, z + 0.16],
            [x, y - hang + 0.10, z + 0.16],
            0.008,
            Coat::Navy,
        ));
        let coat = Coat::NightLamp;
        let globe = boss([0.095, 0.11, 0.095], [8, 12], [x, y - hang, z + 0.16], coat);
        parts.push(if k == 3 {
            lit(globe, Lamp::Bulb { over: 1.8 })
        } else {
            globe
        });
    }
    parts
}

/// The stove's pipe over the roof.
fn stove() -> Vec<Generator> {
    let foot = on_hull(1.30, wide(1.30) - 0.10, -0.35);
    let [x, y, z] = foot;
    vec![
        drum(0.17, 0.16, 16, [x, y + 0.10, z], Coat::Rust),
        drum(0.105, 1.20, 14, [x, y + 0.60, z], Coat::Silver),
        drum(0.118, 0.07, 14, [x, y + 0.62, z], Coat::Rust),
        cut_round(
            &[(0.0, 1.30), (0.22, 1.30), (0.05, 1.44), (0.0, 1.44)],
            14,
            foot,
            Coat::Rust,
        ),
        rod(
            [x - 0.08, y + 1.15, z],
            [x - 0.12, y + 1.32, z],
            0.012,
            Coat::Rust,
        ),
        rod(
            [x + 0.08, y + 1.15, z],
            [x + 0.12, y + 1.32, z],
            0.012,
            Coat::Rust,
        ),
        fx::stove_smoke([x, y + 1.40, z], 0x5EA),
    ]
}

/// The garden in the bowl of the heat shield.
fn garden() -> Vec<Generator> {
    let at = [3.62, 0.0, -0.95];
    let mut parts = vec![
        firm(thrown(
            &[
                (0.0, -0.10),
                (0.75, -0.02),
                (1.30, 0.24),
                (1.62, 0.56),
                (1.60, 0.62),
                (1.50, 0.60),
                (1.35, 0.46),
                (0.0, 0.46),
            ],
            30,
            at,
            Coat::Scorched,
        )),
        hoop(
            [1.60, 0.055],
            [6, 36],
            plus(at, [0.0, 0.585, 0.0]),
            Coat::Orange,
        ),
        drum(1.40, 0.05, 28, plus(at, [0.0, 0.455, 0.0]), Coat::Earth),
    ];
    let mut green = Garden::new(141);
    for i in 0..9 {
        let a = TAU * i as f32 / 9.0;
        let coats = match i % 3 {
            0 => [Coat::Red, Coat::Leaf],
            1 => [Coat::Fresh; 2],
            _ => [Coat::Leaf, Coat::Fresh],
        };
        green.rosette(
            plus(at, [1.10 * a.cos(), 0.47, 1.10 * a.sin()]),
            0.32,
            coats,
        );
    }
    for i in 0..4 {
        let a = TAU * (i as f32 + 0.5) / 4.0;
        green.staked(
            plus(at, [0.58 * a.cos(), 0.47, 0.58 * a.sin()]),
            1.15,
            Coat::Red,
        );
    }
    let trunk = green.tree(plus(at, [0.0, 0.46, 0.0]), 1.75, 9);
    parts.push(trunk);
    parts.extend(green.grown());
    parts
}

/// Its two seats, now outside, a crate between them, a cat, a water can.
fn yard() -> Vec<Generator> {
    let mut parts = Vec::new();
    for (at, turn) in [([0.62, GROUND, -1.30], 0.55), ([1.05, GROUND, -2.55], 2.05)] {
        let way = quat_y(turn);
        let on = |v: [f32; 3]| plus(at, turned(way, v));
        parts.push(firm(tipped(
            slab([0.46, 0.24, 0.44], on([0.0, 0.10, 0.0]), Coat::Faded),
            way,
        )));
        parts.push(tipped(
            cushion(
                [0.26, 0.08, 0.26],
                [0.5; 2],
                [8, 14],
                on([0.0, 0.28, 0.0]),
                Coat::Orange,
            ),
            way,
        ));
        parts.push(tipped(
            cushion(
                [0.25, 0.38, 0.075],
                [0.5; 2],
                [8, 14],
                on([0.0, 0.62, 0.27]),
                Coat::Orange,
            ),
            quat_mul(way, quat_x(0.18)),
        ));
        for e in [-1.0, 1.0] {
            parts.push(tipped(
                slab(
                    [0.035, 0.66, 0.036],
                    on([e * 0.10, 0.62, 0.202]),
                    Coat::White,
                ),
                quat_mul(way, quat_x(0.18)),
            ));
        }
    }
    let crate_at = [0.18, GROUND, -2.10];
    parts.push(firm(tipped(
        worn(
            [0.56, 0.46, 0.50],
            0.05,
            plus(crate_at, [0.0, 0.21, 0.0]),
            Coat::White,
        ),
        quat_y(0.3),
    )));
    parts.push(tipped(
        slab(
            [0.575, 0.09, 0.515],
            plus(crate_at, [0.0, 0.17, 0.0]),
            Coat::Sky,
        ),
        quat_y(0.3),
    ));
    parts.push(drum(
        0.045,
        0.10,
        12,
        plus(crate_at, [0.10, 0.485, 0.05]),
        Coat::Red,
    ));
    parts.push(drum(
        0.15,
        0.02,
        20,
        plus(crate_at, [-0.10, 0.45, -0.04]),
        Coat::Amber,
    ));
    let mut fruit = Garden::new(151);
    fruit.fruit(plus(crate_at, [-0.14, 0.51, -0.06]), 0.055, Coat::Fruit);
    fruit.fruit(plus(crate_at, [-0.05, 0.51, -0.02]), 0.055, Coat::Fruit);
    parts.extend(fruit.grown());
    parts.extend(cat([-0.62, GROUND, -1.72], quat_y(-0.5), Coat::Amber));
    // A wing that makes a little power, leaned on the hull's broad end.
    parts.extend(panel(
        [-4.10, 1.02, -0.35],
        quat_mul(quat_y(0.55), quat_x(-0.95)),
        [1.3, 2.0],
        true,
    ));
    // The mast it still calls from, with a rag for a flag.
    let mast = on_hull(2.45, wide(2.45) - 0.05, -0.4);
    let top = plus(mast, [0.25, 2.3, 0.1]);
    parts.push(rod(mast, top, 0.024, Coat::Silver));
    parts.push(boss([0.055; 3], [6, 10], top, Coat::Red));
    parts.push(strap(
        plus(top, [0.0, -0.22, 0.0]),
        plus(top, [0.62, -0.30, 0.06]),
        [0.0, 0.0, -1.0],
        [0.34, 0.02],
        Coat::Orange,
    ));
    parts.push(strap(
        plus(top, [0.02, -0.225, 0.0]),
        plus(top, [0.63, -0.305, 0.06]),
        [0.0, 0.0, -1.0],
        [0.10, 0.032],
        Coat::White,
    ));
    let mut weeds = Garden::new(161);
    weeds.grass([-3.55, 0.12, -1.60], 0.42);
    weeds.grass([1.85, 0.12, 1.30], 0.46);
    weeds.flower([-3.20, 0.16, -1.85], 0.42, Coat::Amber);
    weeds.flower([-3.42, 0.14, -2.02], 0.34, Coat::Blossom);
    weeds.bush([-1.95, 0.10, 2.95], 0.55);
    parts.extend(weeds.grown());
    parts
}

fn build_tree() -> Generator {
    let ground = firm(cushion(
        [4.3, GROUND, 3.55],
        [0.35, 0.9],
        [8, 32],
        [-0.75, 0.0, -0.30],
        Coat::Gravel,
    ));
    let mut parts = vec![footing_disc(2.9, 7.0)];
    parts.extend(capsule());
    parts.extend(door());
    parts.extend(porch());
    parts.extend(stove());
    parts.extend(garden());
    parts.extend(yard());
    let (at, lie) = on_skin(2.05, 0.68, 0.0);
    parts.extend(Picture::Planet.plate(at, looking_out(lie), 0.62, Coat::Navy));
    nest(ground, bind(parts))
}
