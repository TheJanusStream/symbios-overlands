//! Longship - a Nordic prop, and the steading's proudest. A dragon ship drawn
//! up on rollers: clinker planks that sweep from keel to stem, a prow that
//! rises into a carved spiral with a serpent's head in it, shields along both
//! gunwales, oars out, and a striped wool sail filling on its yard.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use crate::catalogue::items::util::{
    blade, boss, cushion, cylinder_tapered, drum, firm, hoop, id_quat, limb, nest, planted, prim,
    quat_mul, quat_x, quat_y, quat_z, slab, turned, worn,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::arms::shields;
use super::beasts::{HONEYED, beast_head, looking};
use super::carving::Carving;
use super::coats::Coat;
use super::hull::Hull;
use super::roofs::gilt_vane;

pub struct Longship;

impl CatalogueEntry for Longship {
    fn slug(&self) -> &'static str {
        "longship"
    }
    fn name(&self) -> &'static str {
        "Longship"
    }
    fn description(&self) -> &'static str {
        "Dragon ship on rollers: curved clinker planks, a carved spiral prow, painted shields and a striped sail."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Prop
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Nordic]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::NORDIC_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 5.0,
            min_spawn_dist: 24.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// How high the keel lies on its rollers.
const KEEL: f32 = 0.26;
const HULL: Hull = Hull {
    half: 4.15,
    beam: 1.08,
    depth: 1.12,
    sheer: 0.95,
    rocker: 0.62,
    strakes: 8,
};
/// The mast, and the turn of the yard: the wind is on her quarter.
const MAST: f32 = 6.1;
const YARD: f32 = 5.35;
const BRACED: f32 = 0.42;

/// `part` lifted from the hull's own ground onto the rollers.
fn afloat(mut part: Generator) -> Generator {
    part.transform.translation.0[1] += KEEL;
    part
}

/// The planks, the keel's body inside them and the deck.
fn hull() -> Vec<Generator> {
    let grain = Coat::Staves(0.07);
    let mut parts = HULL.planks([grain, Coat::TarStaves(0.07)], Coat::DarkKnots, Coat::Red);
    parts.push(firm(cushion(
        [3.75, 0.40, 0.90],
        [0.45, 1.0],
        [8, 24],
        [0.0, 0.46, 0.0],
        Coat::Tar(0.16),
    )));
    // Ribs and thwarts over the deck.
    for i in 0..7 {
        let x = -2.7 + 0.9 * i as f32;
        let [y, z] = HULL.skin(x, 0.86);
        parts.push(slab([0.16, 0.055, 2.0 * z], [x, y, 0.0], Coat::Honey));
        for e in [-1.0, 1.0] {
            let rib: Vec<[f32; 4]> = [0.62, 0.80, 0.97]
                .map(|up| {
                    let [y, z] = HULL.skin(x, up);
                    [x, y, e * (z - 0.10), 0.045]
                })
                .to_vec();
            parts.push(limb(&rib, [6, 2], Coat::Tarred));
        }
    }
    parts.into_iter().map(afloat).collect()
}

/// The stems: the prow wound into a spiral out of which a serpent looks, the
/// stern into a tail.
fn stems() -> Vec<Generator> {
    let mut parts = Vec::new();
    // The spiral's middle past the stem's foot, its first radius, and how
    // often it winds.
    for (e, hub, out, wound, thick) in [
        (1.0, [0.12_f32, 3.52_f32], 0.56_f32, 1.02, 0.15_f32),
        (-1.0, [0.10, 2.90], 0.42, 1.25, 0.125),
    ] {
        let mut lines = vec![
            [0.10, 0.98, 0.155],
            [0.36, 1.60, 0.165],
            [0.56, 2.25, thick * 1.08],
        ];
        for i in 0..10 {
            let t = i as f32 / 9.0;
            let turn = -0.15 + TAU * wound * t;
            let r = out * (1.0 - 0.66 * t);
            lines.push([
                hub[0] + r * turn.cos(),
                hub[1] + r * turn.sin(),
                thick * (1.0 - 0.45 * t),
            ]);
        }
        parts.push(HULL.stem(e, &lines, Coat::DarkKnots));
        // A pale edge along the outside, as if cut in two steps.
        let edge: Vec<[f32; 3]> = lines[..9]
            .iter()
            .map(|[x, y, t]| {
                let (dx, dy) = (x - hub[0], y - hub[1]);
                let far = dx.hypot(dy).max(0.01);
                let push = if *y < hub[1] - out * 0.6 {
                    [t * 0.9, -t * 0.3]
                } else {
                    [dx / far * t * 0.9, dy / far * t * 0.9]
                };
                [x + push[0], y + push[1], 0.045]
            })
            .collect();
        let stations: Vec<[f32; 4]> = edge
            .iter()
            .map(|[x, y, t]| [e * (HULL.half + x), *y, 0.0, *t])
            .collect();
        parts.push(limb(&stations, [6, 3], Coat::Yellow));
        let last = lines[lines.len() - 1];
        let at = [e * (HULL.half + last[0]), last[1], 0.0];
        if e > 0.0 {
            // The serpent in the prow looks ahead, out of its own coil.
            parts.extend(beast_head(
                [at[0] + 0.02, at[1] + 0.04, 0.0],
                looking(0.0, 0.10),
                0.44,
                HONEYED,
                true,
            ));
        } else {
            parts.push(boss([0.085; 3], [8, 12], at, Coat::Gilt));
        }
    }
    parts.into_iter().map(afloat).collect()
}

/// Shields along both gunwales, overlapping, each leaned as the planks lean.
fn row() -> Vec<Generator> {
    let mut spots = Vec::new();
    for e in [-1.0, 1.0] {
        for i in 0..9 {
            let x = -2.72 + 0.68 * i as f32;
            let [y, z] = HULL.skin(x, 0.93);
            // The hull narrows toward the stems, and the row with it.
            let yaw = ((HULL.out(x + 0.1) - HULL.out(x - 0.1)) / 0.2).atan();
            let turn = if e < 0.0 { yaw - 0.09 } else { PI - yaw - 0.09 };
            let turn = quat_mul(quat_y(turn), quat_x(0.10));
            spots.push(([x, KEEL + y + 0.02, e * (z + 0.155)], turn));
        }
    }
    shields(0.37, &spots, 0)
}

/// Six oars a side, run out through the sheer strake to the ground.
fn oars() -> Generator {
    let mut c = Carving::new();
    for e in [-1.0, 1.0] {
        for i in 0..6 {
            let x = -2.30 + 0.92 * i as f32;
            let [y, z] = HULL.skin(x, 0.72);
            let from = [x + 0.12, KEEL + y + 0.10, e * (z - 0.15)];
            let to = [x - 0.62, 0.10, e * (z + 1.62)];
            let along = |t: f32| [0, 1, 2].map(|k| from[k] + (to[k] - from[k]) * t);
            c.bar(Coat::Honey, from, along(0.72), [0.05, 0.05]);
            c.stroke(Coat::Honey, to, along(0.70), [0.17, 0.035], 0.55);
            c.bar(Coat::Red, along(0.86), along(0.93), [0.155, 0.045]);
        }
    }
    c.at([0.0; 3], id_quat())
}

/// The sail: seven cloths sewn side by side, bellied by the wind.
fn sail() -> Vec<Generator> {
    const WIDE: f32 = 4.3;
    const DROP: f32 = 3.05;
    const CLOTHS: usize = 7;
    let turn = quat_y(BRACED);
    let place = |x: f32, y: f32, z: f32| {
        let [a, b, c] = turned(turn, [x, y, z]);
        [a, b + YARD, c]
    };
    // Full below the middle, held at the yard and by the sheets.
    let belly = |u: f32, v: f32| {
        1.05 * (PI * v.powf(0.80)).sin().max(0.0) * (1.0 - 0.45 * u * u) + 0.16 * v
    };
    let mut parts = Vec::new();
    for i in 0..CLOTHS {
        let u = 2.0 * (i as f32 + 0.5) / CLOTHS as f32 - 1.0;
        const THICK: f32 = 0.030;
        let run: Vec<[f32; 3]> = (0..10)
            .map(|k| {
                let v = k as f32 / 9.0;
                [belly(u, v), 0.02 - DROP * v, THICK]
            })
            .collect();
        parts.push(planted(
            blade(
                -FRAC_PI_2,
                &run,
                WIDE / CLOTHS as f32 * 0.59 / THICK,
                [10, 3],
                [Coat::Madder, Coat::Linen][i % 2].into(),
            ),
            place(u * WIDE / 2.0, 0.0, 0.0),
            turn,
        ));
    }
    // The yard, its lashings, and the ropes: stays, braces and sheets.
    let [ax, ay, az] = place(-WIDE / 2.0 - 0.28, 0.02, 0.03);
    let [bx, by, bz] = place(WIDE / 2.0 + 0.28, 0.02, 0.03);
    parts.push(limb(
        &[
            [ax, ay, az, 0.045],
            [0.0, YARD + 0.05, 0.0, 0.075],
            [bx, by, bz, 0.045],
        ],
        [8, 4],
        Coat::Honey,
    ));
    let mut ropes = Carving::new();
    let head = [0.0, MAST - 0.25, 0.0];
    for e in [-1.0, 1.0] {
        let x = e * 3.65;
        ropes.bar(
            Coat::Rope,
            head,
            [x, KEEL + HULL.gunwale(x), 0.0],
            [0.028, 0.028],
        );
        for f in [-1.0, 1.0] {
            let x = f * 0.75;
            let z = e * HULL.out(x);
            ropes.bar(
                Coat::Rope,
                head,
                [x, KEEL + HULL.gunwale(x), z],
                [0.024, 0.024],
            );
        }
        let clew = place(e * WIDE / 2.0 * 0.92, -DROP, -belly(1.0, 1.0));
        ropes.bar(
            Coat::Rope,
            clew,
            [e * 2.6, KEEL + HULL.gunwale(2.6), e * HULL.out(2.6) * 0.8],
            [0.022, 0.022],
        );
        let arm = place(e * (WIDE / 2.0 + 0.2), 0.02, 0.03);
        ropes.bar(Coat::Rope, head, arm, [0.020, 0.020]);
    }
    parts.push(ropes.at([0.0; 3], id_quat()));
    parts
}

fn build_tree() -> Generator {
    // The rollers she was drawn up on; the middle one bears the rest.
    let roller = |x: f32| {
        firm(prim(
            cylinder_tapered(0.14, 2.3, 12, 0.0, Coat::Birch.into()),
            [x, 0.13, 0.0],
            quat_x(FRAC_PI_2),
        ))
    };
    let keel = firm(worn(
        [5.9, 0.24, 0.17],
        0.04,
        [0.0, KEEL + 0.02, 0.0],
        Coat::Tarred,
    ));
    let mut parts: Vec<Generator> = [-2.2, -0.1, 2.1].into_iter().map(roller).collect();
    parts.extend(hull());
    parts.extend(stems());
    parts.extend(row());
    parts.push(oars());
    parts.push(firm(drum(
        0.105,
        MAST - 0.7,
        12,
        [0.0, 0.7 + (MAST - 0.7) / 2.0, 0.0],
        Coat::Honey,
    )));
    parts.push(hoop(
        [0.12, 0.035],
        [6, 14],
        [0.0, YARD - 0.06, 0.0],
        Coat::Rope,
    ));
    parts.extend(sail());
    parts.extend(gilt_vane([0.0, MAST - 0.05, 0.0], 0.62, 0.52));
    // The steering oar on her right side, and a chest or two on deck.
    let x = -3.3;
    let z = HULL.out(x) + 0.12;
    parts.push(limb(
        &[
            [x + 0.15, 2.25, -z, 0.045],
            [x, 1.45, -z, 0.055],
            [x - 0.12, 0.85, -z - 0.03, 0.10],
            [x - 0.20, 0.28, -z - 0.05, 0.06],
        ],
        [8, 3],
        Coat::Honey,
    ));
    for (x, z, turn) in [(1.9, 0.25, 0.1), (-1.7, -0.2, -0.12)] {
        let mut chest = worn([0.62, 0.34, 0.36], 0.05, [x, 1.26, z], Coat::Pine(0.12));
        chest.transform.rotation = quat_mul(quat_y(turn), quat_z(0.0));
        parts.push(chest);
    }
    nest(keel, parts)
}
