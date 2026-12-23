//! Boathouse - a Nordic secondary for the shore. A steep scale roof on carved
//! posts, its gable open to the water; in it a boat with a spiral stem on her
//! rollers, painted oars under the rafters, nets and floats along the side
//! aisle, and beasts crossed over the gable.

use std::f32::consts::{FRAC_PI_2, PI};

use crate::catalogue::items::util::{
    attach, boss, carried, cylinder_tapered, drum, firm, footing, hoop, id_quat, limb, nest, prim,
    quat_x, quat_y, quat_z, slab, tipped, worn,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::arms::{shields_of, torch};
use super::beasts::{HONEYED, beast_head, bird, looking};
use super::carving::{Carving, joined};
use super::coats::Coat;
use super::hall::{Dress, door, window};
use super::hull::Hull;
use super::roofs::{Gable, beam, gilt_vane, pole};

pub struct Boathouse;

impl CatalogueEntry for Boathouse {
    fn slug(&self) -> &'static str {
        "boathouse"
    }
    fn name(&self) -> &'static str {
        "Boathouse"
    }
    fn description(&self) -> &'static str {
        "Steep scale roof on carved posts, open to the water, a spiral-prowed boat on rollers under its beasts."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    /// Leads a settlement of its theme as its landmark (#1783).
    fn leads(&self) -> bool {
        true
    }
    fn serves(&self) -> Option<crate::catalogue::Craft> {
        Some(crate::catalogue::Craft::Boat)
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Nordic]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::NORDIC_BAND
    }
    fn site(&self) -> crate::catalogue::SitePreference {
        crate::catalogue::SitePreference::Shore
    }

    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 7.0,
            min_spawn_dist: 32.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The house runs back from the shore: its open gable's line, its back, the
/// middle of its bay on X and half its width.
const FRONT: f32 = -3.7;
const BACK: f32 = 3.9;
const BAY: f32 = 0.75;
const HALF: f32 = 2.85;
const EAVES: f32 = 2.75;
const RIDGE: f32 = 7.05;
/// The floor's top.
const FLOOR: f32 = 0.34;

/// The side aisle's outer wall and how high its eaves are.
const AISLE: f32 = BAY - HALF - 1.95;
const AISLE_EAVES: f32 = 1.75;

fn roof() -> Gable {
    let run = HALF + 0.45;
    let steep = (RIDGE - EAVES) / HALF;
    Gable {
        ridge: [-(FRONT + BACK) / 2.0, RIDGE, 0.0],
        long: BACK - FRONT + 1.0,
        run,
        fall: run * steep,
        keel: 0.45,
        courses: 7,
        thick: 0.085,
        kick: 0.14,
        coat: Coat::Scales,
    }
}

/// The great roof with its crossed boards and what rides on it.
fn over() -> Vec<Generator> {
    let roof = roof();
    let mut along = roof.slopes();
    along.push(roof.beam(0.13, 0.55, 0.42, Coat::Red));
    along.extend(roof.finials(0.55, 0.42, 0.92, HONEYED));
    along.push(roof.wall(-1.0, 0.45, 0.14, Coat::TarStaves(0.18)));
    along.extend(roof.barge(
        1.0,
        0.36,
        0.10,
        Coat::Red,
        &[Coat::Yellow, Coat::Chalk],
        None,
    ));
    along.extend(roof.barge(-1.0, 0.30, 0.10, Coat::Red, &[], None));
    carried(along, [BAY, 0.0, 0.0], quat_y(FRAC_PI_2), 1.0)
}

/// Walls of upright boards, posts, and the frame of the open gable: a tie
/// beam, a king post with a braid, two braces.
fn frame() -> Vec<Generator> {
    let mut parts = Vec::new();
    let high = EAVES - FLOOR + 0.25;
    let mid = FLOOR + high / 2.0 - 0.06;
    let deep = BACK - FRONT - 0.5;
    let boards = |size: [f32; 3], at: [f32; 3], coat: Coat| firm(slab(size, at, coat));
    parts.push(boards(
        [0.16, high, deep],
        [BAY + HALF, mid, (FRONT + BACK) / 2.0 + 0.2],
        Coat::Staves(0.18),
    ));
    parts.push(boards(
        [2.0 * HALF, high - 0.03, 0.16],
        [BAY, mid, BACK - 0.35],
        Coat::Staves(0.18),
    ));
    for (i, x) in [BAY + HALF, BAY - HALF].into_iter().enumerate() {
        for k in 0..4 {
            let z = FRONT + 0.05 + (BACK - FRONT - 0.45) * k as f32 / 3.0;
            let e = if i == 0 { 1.0 } else { -1.0 };
            let thick = if k == 0 { 0.21 } else { 0.15 };
            parts.push(firm(limb(
                &[
                    [x + e * 0.06, -0.20, z, thick * 1.1],
                    [x + e * 0.06, 1.4, z, thick * 0.95],
                    [x + e * 0.06, EAVES - 0.22, z, thick],
                ],
                [10, 3],
                Coat::Tarred,
            )));
        }
        // The wall plate over them.
        parts.push(slab(
            [0.24, 0.26, BACK - FRONT + 0.4],
            [x, EAVES - 0.16, (FRONT + BACK) / 2.0 - 0.1],
            Coat::Knots,
        ));
    }
    // Carved posts either side of the mouth.
    for e in [-1.0, 1.0] {
        let x = BAY + e * (HALF + 0.06);
        parts.push(firm(slab(
            [0.42, EAVES - 0.1, 0.16],
            [x, EAVES / 2.0, FRONT - 0.16],
            Coat::DarkKnots,
        )));
        parts.push(beam(
            [x, EAVES - 1.0, FRONT - 0.05],
            [x - e * 1.0, EAVES + 0.05, FRONT - 0.05],
            [0.20, 0.16],
            [0.0, 0.0, -1.0],
            Coat::Tarred,
        ));
    }
    let tie = EAVES + 0.14;
    for (y, half, z) in [
        (tie, HALF - 0.08, FRONT - 0.08),
        (tie + 2.05, 1.50, FRONT - 0.05),
    ] {
        parts.push(slab(
            [2.0 * half, 0.36, 0.26],
            [BAY, y, z],
            if y == tie { Coat::Red } else { Coat::Tarred },
        ));
    }
    parts.push(slab(
        [2.0 * HALF - 0.44, 0.20, 0.06],
        [BAY, tie, FRONT - 0.215],
        Coat::DarkKnots,
    ));
    parts.push(slab(
        [0.34, RIDGE - tie - 0.2, 0.20],
        [BAY, (RIDGE + tie) / 2.0, FRONT + 0.02],
        Coat::Tarred,
    ));
    // Rafters inside, and ties one sees from the mouth.
    for k in 1..4 {
        let z = FRONT + (BACK - FRONT - 0.4) * k as f32 / 3.4;
        parts.push(slab([2.0 * HALF, 0.22, 0.18], [BAY, tie, z], Coat::Honey));
        for e in [-1.0, 1.0] {
            parts.push(beam(
                [BAY + e * HALF, EAVES + 0.05, z + 0.012 * e],
                [BAY, RIDGE - 0.10, z + 0.012 * e],
                [0.16, 0.12],
                [0.0, 0.0, -1.0],
                Coat::Honey,
            ));
        }
    }
    parts
}

/// The side aisle: a lower roof leaning on the house, half open to the
/// front, nets and barrels in it.
fn aisle() -> Vec<Generator> {
    let mut parts = Vec::new();
    let (inner, outer) = (BAY - HALF - 0.10, AISLE - 0.35);
    let (top, low) = (EAVES - 0.02, AISLE_EAVES - 0.10);
    let (z0, z1) = (FRONT + 0.75, BACK - 0.25);
    // Three courses, each lapped over the next.
    for k in 0..3 {
        let at = |t: f32| [inner + (outer - inner) * t, top + (low - top) * t];
        let ([ax, ay], [bx, by]) = (at(k as f32 / 3.0 - 0.02), at((k + 1) as f32 / 3.0 + 0.06));
        let lift = 0.06;
        let mut course = firm(slab(
            [
                (bx - ax).hypot(by - ay),
                0.075,
                z1 - z0 + 0.5 - 0.02 * k as f32,
            ],
            [
                (ax + bx) / 2.0,
                (ay + by) / 2.0 + lift + 0.03,
                (z0 + z1) / 2.0,
            ],
            Coat::Scales,
        ));
        course.transform.rotation = quat_z(((ay - by) / (ax - bx)).atan() - 0.06);
        parts.push(course);
    }
    parts.push(firm(slab(
        [0.14, AISLE_EAVES + 0.15, z1 - z0],
        [AISLE, AISLE_EAVES / 2.0, (z0 + z1) / 2.0],
        Coat::Staves(0.18),
    )));
    parts.push(firm(slab(
        [inner - AISLE, AISLE_EAVES + 0.1, 0.14],
        [(inner + AISLE) / 2.0, AISLE_EAVES / 2.0, z1 - 0.08],
        Coat::Staves(0.18),
    )));
    for z in [z0, (z0 + z1) / 2.0, z1] {
        parts.push(firm(pole(
            [AISLE - 0.10, -0.2, z],
            [AISLE - 0.10, AISLE_EAVES + 0.02, z],
            0.12,
            Coat::Tarred,
        )));
    }
    parts.push(beam(
        [AISLE - 0.15, AISLE_EAVES, z0 - 0.02],
        [inner - 0.30, EAVES - 0.45, z0 - 0.02],
        [0.22, 0.12],
        [0.0, 0.0, -1.0],
        Coat::Red,
    ));
    // Barrels, a chest, and the net hung to dry before them.
    for (x, z, coat) in [
        (-3.35, -2.35, Coat::Staves(0.08)),
        (-2.70, -2.05, Coat::TarStaves(0.08)),
    ] {
        parts.push(firm(drum(0.31, 0.86, 16, [x, FLOOR + 0.40, z], coat)));
        for up in [0.16, 0.66] {
            parts.push(hoop(
                [0.315, 0.022],
                [5, 18],
                [x, FLOOR + up, z],
                Coat::Iron,
            ));
        }
    }
    let mut net = Carving::new();
    let point = |u: f32, v: f32| {
        let sag = 0.22 * (PI * u).sin() * (1.0 - 0.4 * v);
        [
            AISLE + 0.05 + 1.72 * u,
            AISLE_EAVES + 0.55 * u - 0.05 - sag - 0.95 * v,
            0.05 * (7.0 * u + 3.0 * v).sin(),
        ]
    };
    for i in 0..=7 {
        for k in 0..3 {
            let (u, v) = (i as f32 / 7.0, k as f32 / 3.0);
            net.bar(
                Coat::Rope,
                point(u, v),
                point(u, v + 1.0 / 3.0),
                [0.014, 0.014],
            );
        }
    }
    for k in 0..=4 {
        for i in 0..4 {
            let (u, v) = (i as f32 / 4.0, k as f32 / 4.0);
            net.bar(Coat::Rope, point(u, v), point(u + 0.25, v), [0.014, 0.014]);
        }
    }
    for i in 0..5 {
        net.knob(
            [Coat::Red, Coat::Chalk][i % 2],
            point(0.05 + 0.225 * i as f32, 1.02),
            [0.06, 0.06],
            0.10,
            0.3,
        );
    }
    parts.push(net.at([0.0, 0.0, z0 - 0.12], id_quat()));
    parts
}

/// The boat, her stem to the water, on rollers that lead out to it.
fn boat() -> Vec<Generator> {
    const HULL: Hull = Hull {
        half: 2.75,
        beam: 0.86,
        depth: 0.80,
        sheer: 0.62,
        rocker: 0.40,
        strakes: 5,
    };
    let mut parts = HULL.planks(
        [Coat::Staves(0.07), Coat::TarStaves(0.07)],
        Coat::Blue,
        Coat::Yellow,
    );
    let coil = |hub: [f32; 2], out: f32, thick: f32| {
        let mut lines = vec![[0.05, 0.72, 0.11], [0.22, 1.15, 0.12], [0.36, 1.60, thick]];
        for i in 0..10 {
            let t = i as f32 / 9.0;
            let turn = -0.10 + 2.0 * PI * 1.1 * t;
            let r = out * (1.0 - 0.66 * t);
            lines.push([
                hub[0] + r * turn.cos(),
                hub[1] + r * turn.sin(),
                thick * (1.0 - 0.45 * t),
            ]);
        }
        lines
    };
    let bow = coil([0.05, 2.42], 0.36, 0.105);
    let last = bow[bow.len() - 1];
    parts.push(HULL.stem(1.0, &bow, Coat::DarkKnots));
    parts.push(HULL.stem(-1.0, &coil([0.05, 1.95], 0.28, 0.095), Coat::DarkKnots));
    parts.extend(beast_head(
        [HULL.half + last[0], last[1] + 0.03, 0.0],
        looking(0.0, 0.1),
        0.32,
        HONEYED,
        false,
    ));
    parts.push(firm(crate::catalogue::items::util::cushion(
        [2.45, 0.28, 0.66],
        [0.5, 1.0],
        [8, 22],
        [0.0, 0.32, 0.0],
        Coat::Tar(0.14),
    )));
    for x in [-1.3, -0.3, 0.7, 1.6] {
        let [y, z] = HULL.skin(x, 0.82);
        parts.push(slab([0.20, 0.05, 2.0 * z], [x, y, 0.0], Coat::Honey));
    }
    let mut spots = Vec::new();
    for e in [-1.0, 1.0] {
        for i in 0..5 {
            let x = -1.5 + 0.72 * i as f32;
            let [y, z] = HULL.skin(x, 0.94);
            let turn = if e < 0.0 { 0.0 } else { PI };
            spots.push(([x, y, e * (z + 0.13)], quat_y(turn)));
        }
    }
    parts.extend(shields_of(3, 0.31, &spots, 2));
    let mut parts = carried(parts, [BAY, FLOOR + 0.26, -2.05], quat_y(FRAC_PI_2), 1.0);
    for (i, z) in [0.6, -0.9, -2.4, -3.9, -5.0].into_iter().enumerate() {
        let y = if z > -4.2 { FLOOR + 0.12 } else { 0.20 };
        parts.push(firm(tipped(
            prim(
                cylinder_tapered(
                    0.13,
                    2.5 - 0.1 * (i % 2) as f32,
                    12,
                    0.0,
                    Coat::Birch.into(),
                ),
                [BAY, y, z],
                id_quat(),
            ),
            quat_z(FRAC_PI_2),
        )));
    }
    parts
}

/// Oars under the ties, lanterns, ropes, a crane of coiled line, a gull.
fn gear() -> Vec<Generator> {
    let mut parts = Vec::new();
    let mut c = Carving::new();
    let y = EAVES + 0.34;
    for (i, x) in [-1.7, -1.35, 1.35, 1.7].into_iter().enumerate() {
        let at = |z: f32| [BAY + x, y + 0.004 * i as f32, z];
        c.bar(Coat::Honey, at(-2.9), at(2.0), [0.055, 0.055]);
        c.bar(Coat::Red, at(-3.7), at(-2.9), [0.17, 0.035]);
        c.bar(Coat::Chalk, at(-3.45), at(-3.30), [0.18, 0.042]);
    }
    parts.push(c.at([0.0; 3], id_quat()));
    for e in [-1.0, 1.0] {
        parts.extend(torch(
            [BAY + e * (HALF + 0.06), 2.0, FRONT - 0.24],
            id_quat(),
            2.0,
        ));
    }
    for (i, at) in [
        [BAY + HALF + 0.22, 1.5, -1.6],
        [BAY + HALF + 0.22, 1.42, 0.7],
    ]
    .into_iter()
    .enumerate()
    {
        for k in 0..3 {
            parts.push(tipped(
                hoop(
                    [0.24 + 0.012 * k as f32, 0.026],
                    [6, 16],
                    [
                        at[0],
                        at[1] - 0.05 * k as f32,
                        at[2] + 0.03 * (k as f32 - 1.0 + i as f32),
                    ],
                    Coat::Rope,
                ),
                quat_z(FRAC_PI_2 + 0.06 * k as f32),
            ));
        }
    }
    // An anchor against the front, its stock of wood.
    let mut anchor = Carving::new();
    anchor.bar(Coat::Iron, [0.0, 0.05, 0.0], [0.0, 1.25, 0.0], [0.07, 0.07]);
    anchor.bar(
        Coat::Honey,
        [-0.42, 1.10, 0.0],
        [0.42, 1.10, 0.0],
        [0.11, 0.11],
    );
    for e in [-1.0, 1.0] {
        anchor.bar(
            Coat::Iron,
            [0.0, 0.06, 0.0],
            [e * 0.30, 0.20, 0.0],
            [0.08, 0.090 + 0.008 * e],
        );
        anchor.stroke(
            Coat::Iron,
            [e * 0.27, 0.17, 0.0],
            [e * 0.46, 0.50, 0.0],
            [0.10, 0.07],
            0.7,
        );
    }
    parts.push(anchor.at([BAY + HALF + 0.75, 0.10, FRONT + 0.05], quat_x(0.14)));
    parts.extend(gilt_vane([BAY, RIDGE + 0.55, 0.4], 0.95, 0.62));
    parts.extend(bird([AISLE + 0.9, 2.42, 1.2], 0.4, 0.9, true));
    parts.push(boss(
        [0.19, 0.17, 0.19],
        [8, 12],
        [-3.4, FLOOR + 0.12, FRONT + 0.25],
        Coat::Red,
    ));
    parts
}

/// The land side: a door for who comes from the house, a window beside it,
/// and another in the gable.
fn rear() -> Vec<Generator> {
    let wall = BACK - 0.27;
    let gable = BACK + 0.115;
    let about = quat_y(PI);
    let mut parts = carried(
        door([1.05, 2.0], Coat::Blue, Dress::Plain),
        [BAY + 1.35, FLOOR, wall + 0.02],
        about,
        1.0,
    );
    parts.extend(window(
        [BAY - 1.25, FLOOR + 1.35, wall],
        PI,
        [0.80, 0.72],
        Coat::Chalk,
        Some(Coat::Blue),
    ));
    parts.push(slab(
        [2.0 * HALF + 0.3, 0.30, 0.20],
        [BAY, EAVES + 0.12, gable],
        Coat::Knots,
    ));
    parts.extend(window(
        [BAY, EAVES + 1.55, gable - 0.03],
        PI,
        [0.60, 0.70],
        Coat::Chalk,
        None,
    ));
    parts
}

fn build_tree() -> Generator {
    // The floor of field stones; a slip of planks leads down from its front.
    let floor = firm(worn(
        [8.0, 0.74, BACK - FRONT + 0.7],
        0.10,
        [-0.20, FLOOR - 0.37, (FRONT + BACK) / 2.0],
        Coat::FieldStone,
    ));
    let mut parts = vec![firm(tipped(
        slab([3.4, 0.16, 2.1], [BAY, 0.05, FRONT - 1.12], Coat::Tar(0.22)),
        quat_x(-0.13),
    ))];
    parts.extend(over());
    parts.extend(frame());
    parts.extend(aisle());
    parts.extend(boat());
    parts.extend(gear());
    parts.extend(rear());

    let mut house = nest(floor, joined(parts));
    attach(
        &mut house,
        footing(7.7, BACK - FRONT + 0.4, [-0.20, (FRONT + BACK) / 2.0], 7.0),
    );
    house
}
