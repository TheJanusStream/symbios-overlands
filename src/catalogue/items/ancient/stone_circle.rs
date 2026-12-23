//! Stone circle - older than the town, and never painted: raw stones on
//! end, some still capped, some down in the grass, gold lichen on their
//! weather side and spirals pecked into the two at the entrance. On the
//! altar stands the one made thing, a bronze disc gone green, with the sun,
//! the moon and the seven stars on it in gold.
//!
//! The root is the altar; every stone goes its own way down into the
//! ground, so a slope shows no daylight under any.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use crate::catalogue::items::fx::light::{Lamp, lit};
use crate::catalogue::items::util::{
    attach, boss, carried, cushion, disc, firm, footing, hoop, id_quat, jitter, limb, nest, plus,
    quat_mul, quat_x, quat_y, quat_z, tipped, turned, upright,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::{Fp, Fp2, Generator};
use crate::seeded_defaults::ThemeArchetype;

use super::coats::Coat;
use super::fx;
use super::garden::poppies;
use super::order::bowl;
use super::relief::Relief;
use crate::catalogue::items::util::bind;

pub struct StoneCircle;

impl CatalogueEntry for StoneCircle {
    fn slug(&self) -> &'static str {
        "stone_circle"
    }
    fn name(&self) -> &'static str {
        "Stone Circle"
    }
    fn description(&self) -> &'static str {
        "Ring of raw standing stones, some capped, some fallen; a bronze disc of sun, moon and stars on the altar."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Landmark
    }

    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::AncientClassical, ThemeArchetype::Nordic]
    }
    fn site(&self) -> crate::catalogue::SitePreference {
        crate::catalogue::SitePreference::Crest
    }

    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 10.0,
            min_spawn_dist: 40.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The ring's radius, and how deep a stone is rooted.
const RING: f32 = 5.0;
const ROOT: f32 = 1.5;

/// A raw stone standing `tall` over the ground at `at`, its broad face to
/// the front once turned by `turn`: it narrows as it rises, twists a little
/// and leans its own way.
fn menhir([wide, tall, deep]: [f32; 3], [x, z]: [f32; 2], turn: f32, salt: usize) -> Generator {
    let full = tall + ROOT;
    let mut stone = cushion(
        [wide / 2.0, full / 2.0, deep / 2.0],
        [0.34, 0.50],
        [14, 20],
        [x, tall - full / 2.0, z],
        Coat::Megalith,
    );
    if let Some(torture) = stone.kind.torture_mut() {
        torture.taper = Fp2([0.20 + 0.08 * jitter(salt, 1), 0.14 + 0.08 * jitter(salt, 2)]);
        torture.twist = Fp(0.10 * jitter(salt, 3));
        torture.shear = Fp2([0.05 * jitter(salt, 6), 0.0]);
    }
    let lean = quat_mul(
        quat_x(0.045 * jitter(salt, 4)),
        quat_z(0.05 * jitter(salt, 5)),
    );
    firm(tipped(stone, quat_mul(quat_y(turn), lean)))
}

/// A place on the ring, `turn` round from the front toward -X, and which
/// way a stone there faces to look outward.
fn on_ring(turn: f32, out: f32) -> [f32; 2] {
    [-out * turn.sin(), -out * turn.cos()]
}

/// Gold and grey lichen in patches on a face.
fn lichen(at: [f32; 3], turn: f32, n: usize, salt: usize) -> Generator {
    let mut patches = Relief::new(1.0);
    for i in 0..n {
        let r = 0.10 + 0.06 * jitter(i, salt);
        patches = patches.oval(
            [Coat::Lichen, Coat::PaleClay, Coat::Lichen][i % 3],
            [
                0.42 * jitter(i, salt + 1),
                0.85 * jitter(i, salt + 2),
                0.055 + 0.0024 * i as f32,
            ],
            [r, r * (0.75 + 0.2 * jitter(i, salt + 3))],
            0.16,
            jitter(i, salt + 4),
        );
    }
    patches.at(at, quat_y(turn))
}

/// A spiral pecked into a face, `radius` wide.
fn spiral(at: [f32; 3], radius: f32, turn: f32, hand: f32) -> Generator {
    let facing = quat_y(turn);
    let line: Vec<[f32; 4]> = (0..15)
        .map(|i| {
            let t = i as f32 / 14.0;
            let a = hand * (0.6 + 2.55 * TAU * t.sqrt());
            let r = radius * (0.10 + 0.90 * t.sqrt());
            let [x, y, z] = plus(at, turned(facing, [r * a.cos(), r * a.sin(), 0.0]));
            [x, y, z, 0.026]
        })
        .collect();
    limb(&line, [6, 3], Coat::PaleClay)
}

/// The disc of the sky: 1.3 m of green bronze, gold on it.
fn sky_disc(at: [f32; 3]) -> Vec<Generator> {
    let r = 0.66;
    let mut sky = Relief::new(r)
        // The full moon or the sun, and the young moon beside it.
        .oval(Coat::Gold, [0.30, 0.12, -0.06], [0.24, 0.24], 0.06, 0.0)
        .oval(Coat::Gold, [-0.40, 0.10, -0.06], [0.24, 0.24], 0.05, 0.0)
        .oval(
            Coat::Verdigris,
            [-0.50, 0.19, -0.065],
            [0.225, 0.225],
            0.065,
            0.0,
        );
    for i in 0..7 {
        let a = TAU * i as f32 / 6.0;
        let out = if i == 6 { 0.0 } else { 0.115 };
        sky = sky.oval(
            Coat::Gold,
            [-0.06 + out * a.cos(), 0.58 + out * a.sin(), -0.06],
            [0.038, 0.038],
            0.06,
            0.0,
        );
    }
    for i in 0..14 {
        let a = TAU * (i as f32 * 0.618).fract();
        let out = 0.62 + 0.20 * jitter(i, 8);
        let [x, y] = [out * a.cos(), out * a.sin()];
        if y > 0.42 && x.abs() < 0.3 {
            continue;
        }
        sky = sky.oval(
            Coat::Gold,
            [x, y, -0.06 - 0.0025 * (i % 5) as f32],
            [0.034, 0.034],
            0.054,
            0.0,
        );
    }
    // The horizon at the sides, the boat of the sun below.
    for i in 0..7 {
        let t = i as f32 / 6.0 - 0.5;
        for (middle, wide) in [(0.0, 0.92), (PI, 0.92), (-FRAC_PI_2, 0.64)] {
            let a = middle + t * wide;
            let lean = FRAC_PI_2 - a;
            let out = if middle == -FRAC_PI_2 { 0.74 } else { 0.90 };
            sky = sky.bar(
                Coat::Gold,
                [out * a.cos(), out * a.sin(), -0.06 + 0.004 * (i % 2) as f32],
                [0.14, 0.09, 0.055],
                lean,
            );
        }
    }
    let parts = vec![
        disc(r, 0.07, 40, [0.0; 3], Coat::Verdigris),
        tipped(hoop([r, 0.032], [7, 40], [0.0; 3], Coat::Bronze), upright()),
        sky.at([0.0; 3], id_quat()),
    ];
    carried(parts, at, quat_x(0.10), 1.0)
}

fn build_tree() -> Generator {
    // The altar: a slab as it was found, on two others.
    let top = 0.98;
    let mut table = cushion(
        [1.30, 0.19, 0.74],
        [0.34, 0.45],
        [10, 24],
        [0.0, top - 0.19, 0.0],
        Coat::Megalith,
    );
    if let Some(torture) = table.kind.torture_mut() {
        torture.taper = Fp2([0.05, 0.08]);
    }
    let foot = firm(cushion(
        [0.36, 0.92, 0.55],
        [0.3, 0.45],
        [10, 16],
        [0.0, -0.10, 0.02],
        Coat::Megalith,
    ));
    let mut parts = vec![firm(table)];
    for (e, turn) in [(-1.0, 0.12), (1.0, -0.08)] {
        parts.push(firm(tipped(
            cushion(
                [0.20, 0.80, 0.52],
                [0.3, 0.45],
                [10, 16],
                [e * 0.84, 0.02, 0.0],
                Coat::Megalith,
            ),
            quat_y(turn),
        )));
    }
    parts.extend(sky_disc([0.0, top + 0.62, 0.20]));
    // Two stones wedge the disc, and what people still bring.
    for e in [-1.0, 1.0] {
        parts.push(firm(cushion(
            [0.15, 0.13, 0.17],
            [0.6, 0.6],
            [8, 12],
            [e * 0.30, top + 0.09, 0.20],
            Coat::Megalith,
        )));
    }
    parts.push(bowl(0.17, [-0.72, top - 0.02, -0.22], Coat::Clay));
    parts.push(boss(
        [0.13, 0.05, 0.13],
        [6, 12],
        [-0.72, top + 0.13, -0.22],
        Coat::Red,
    ));
    parts.push(poppies([0.76, top - 0.05, -0.18], 5, 0.26, 21));

    // The ring. Turns run from the entrance; the entrance itself is open.
    let step = TAU / 10.0;
    let capped = [1.5, 4.0, 6.0, 8.5];
    for (k, middle) in capped.into_iter().enumerate() {
        let turn = middle * step;
        let half = 1.32;
        let [mx, mz] = on_ring(turn, RING);
        let tall = 3.75 + 0.10 * jitter(k, 11);
        for e in [-1.0, 1.0] {
            let [dx, _, dz] = turned(quat_y(turn), [e * half, 0.0, 0.0]);
            parts.push(menhir(
                [1.34 + 0.12 * jitter(k, 12), tall + 0.06, 0.92],
                [mx + dx, mz + dz],
                turn,
                k * 2 + usize::from(e > 0.0),
            ));
        }
        let mut lintel = cushion(
            [2.12, 0.40, 0.52],
            [0.32, 0.42],
            [12, 24],
            [mx, tall + 0.32, mz],
            Coat::Megalith,
        );
        if let Some(torture) = lintel.kind.torture_mut() {
            torture.taper = Fp2([0.05, 0.10]);
        }
        parts.push(firm(tipped(
            lintel,
            quat_mul(quat_y(turn), quat_z(0.025 * jitter(k, 13))),
        )));
        // Lichen where the weather comes from.
        let [x, z] = on_ring(turn, RING + 0.40);
        let [dx, _, dz] = turned(quat_y(turn), [half, 0.0, 0.0]);
        parts.push(lichen([x + dx, 2.45, z + dz], turn, 9, 30 + k));
    }
    // Stones that stand alone.
    for (k, (at, tall)) in [(2.75, 2.7), (5.0, 3.1), (7.25, 2.3)]
        .into_iter()
        .enumerate()
    {
        let turn = at * step;
        parts.push(menhir(
            [1.25, tall, 0.80],
            on_ring(turn, RING),
            turn,
            20 + k,
        ));
    }
    // The two at the entrance, spirals on them.
    for (e, tall) in [(-1.0, 3.15), (1.0, 2.85)] {
        let [x, z] = [e * 1.55, -RING - 0.35];
        parts.push(tipped(
            menhir([1.30, tall, 0.80], [x, z], 0.0, 40),
            quat_y(-e * 0.10),
        ));
        let face = z - 0.375;
        parts.push(spiral([x, 1.72, face], 0.36, -e * 0.10, e));
        parts.push(spiral(
            [x + e * 0.10, 0.98, face - 0.02],
            0.22,
            -e * 0.10,
            -e,
        ));
    }
    // Down in the grass: a cap that slid, an upright that broke.
    for (size, [x, z], turn, lean) in [
        ([1.95, 0.42, 0.62], on_ring(2.9 * step, 6.9), 0.5, 0.10),
        ([1.25, 0.36, 0.66], on_ring(7.35 * step, 6.7), 1.9, -0.08),
        ([0.52, 0.34, 0.46], on_ring(7.0 * step, 7.7), 0.7, 0.2),
        ([0.42, 0.26, 0.36], on_ring(3.4 * step, 3.2), 2.1, 0.1),
    ] {
        parts.push(firm(tipped(
            cushion(size, [0.34, 0.45], [10, 18], [x, 0.10, z], Coat::Megalith),
            quat_mul(quat_y(turn), quat_z(lean)),
        )));
    }
    for (i, turn) in [0.55, 2.3, 4.4, 5.6, 7.9, 9.4].into_iter().enumerate() {
        let [x, z] = on_ring(turn * step, RING - 1.0 + 0.4 * jitter(i, 50));
        parts.push(poppies([x, 0.0, z], 6, 0.46, 60 + i));
    }
    // Two fires in stone bowls before the altar.
    for e in [-1.0, 1.0] {
        let [x, z] = [e * 1.95, -1.35];
        parts.push(firm(cushion(
            [0.36, 0.72, 0.36],
            [0.36, 0.7],
            [10, 18],
            [x, 0.0, z],
            Coat::Megalith,
        )));
        parts.push(firm(bowl(0.40, [x, 0.62, z], Coat::Megalith)));
        parts.push(lit(
            boss([0.33, 0.12, 0.33], [7, 16], [x, 0.99, z], Coat::Coals),
            Lamp::Flame { over: 1.0 },
        ));
    }
    let mut circle = nest(foot, bind(parts));
    attach(&mut circle, footing(1.8, 1.0, [0.0, 0.0], 10.0));
    for (i, e) in [-1.0_f32, 1.0].into_iter().enumerate() {
        attach(
            &mut circle,
            fx::brazier_flame([e * 1.95, 1.02, -1.35], 0x57C1 + i as u64),
        );
    }
    circle
}
