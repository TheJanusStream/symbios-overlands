//! Ring fort - a Nordic secondary that crowns a crest. One round bank of turf
//! on a course of field stones, a palisade of sharpened staves along its
//! crown; a passage through it on -Z under a gatehouse whose gable ends in
//! beasts; and inside a longhouse with a bowed turf roof, a lookout on four
//! logs, and the yard's fire.
//!
//! The rampart is a flattened torus and its stone course a tube, each
//! path-cut for the gate; a cut ring's gap sits at its own +X, so both are
//! turned a quarter about Y to bring it round to -Z, and neither is solid
//! (a ring's collider is the hull of the whole of it). The bailey floor,
//! which is not turned, is the earthworks' root.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use crate::catalogue::items::fx::fire::{Blaze, Fire};
use crate::catalogue::items::fx::light::Lamp;
use crate::catalogue::items::util::{
    attach, battered, boss, carried, cylinder_tapered, drum, firm, footing_disc, id_quat, jitter,
    nest, prim, prim_scaled, quat_y, round, slab, thrown, tube, turning, turns, windblown,
    with_cut,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::{Fp, Generator, GeneratorKind, PrimCommon};
use crate::seeded_defaults::ThemeArchetype;

use super::arms::{shields, torch};
use super::beasts::{HONEYED, goat};
use super::carving::{Carving, joined};
use super::coats::Coat;
use super::fx;
use super::green::grass;
use super::hall::{Dress, Hall, door, window, windows};
use super::roofs::{Gable, beam, gilt_vane, pennant, pole};

/// Spacing circle the settlement keeps round the fort.
const CLEARANCE: f32 = 16.0;

/// The rampart: centreline radius, half-width at the foot and the
/// flattening that sets its height (`minor * squash`). A squash of about
/// half is what makes the ring read as a low broad bank with a gentle slope
/// each side rather than as a tube lying on the ground.
const RING_R: f32 = 11.5;
const RING_MINOR: f32 = 4.0;
const RING_SQUASH: f32 = 0.55;

/// The gate passage: half its clear width, the half-thickness of its plank
/// linings, and the height of the floor over it.
const PASS_HALF: f32 = 1.5;
const LINING_T: f32 = 0.5;
const PASS_TOP: f32 = 2.45;

/// The bailey floor's top, just above the footing's 0.15 m reveal.
const FLOOR_TOP: f32 = 0.24;

/// The palisade's line on the bank's crown.
const FENCE_R: f32 = 12.1;

pub struct RingFort;

impl CatalogueEntry for RingFort {
    fn slug(&self) -> &'static str {
        "nordic_ring_fort"
    }
    fn name(&self) -> &'static str {
        "Ring Fort"
    }
    fn description(&self) -> &'static str {
        "Green ring bank crowned with a palisade, a gabled gatehouse, a turf longhouse and a lookout within."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    /// Leads a settlement of its theme as its landmark (#1783).
    fn leads(&self) -> bool {
        true
    }
    /// High ground, where a ring fort watches the fjord from.
    fn site(&self) -> crate::catalogue::SitePreference {
        crate::catalogue::SitePreference::Crest
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Nordic]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::NORDIC_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: CLEARANCE,
            min_spawn_dist: 44.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// A ring path-cut to leave `gap` metres clear at radius `r`, as
/// [`with_cut`] takes it.
fn ring_cut(gap: f32, r: f32) -> [f32; 2] {
    let g = gap / (TAU * r) * 0.5;
    [g, 1.0 - g]
}

/// How high the bank stands `r` metres from the middle.
fn bank_top(r: f32) -> f32 {
    RING_SQUASH * (RING_MINOR.powi(2) - (r - RING_R).powi(2)).max(0.0).sqrt()
}

/// The earthworks as one level piece: the bailey floor, sunk deep enough to
/// count as footing for the ruin pass, carrying the turf rampart and its
/// stone course.
fn earthworks() -> Generator {
    let floor_depth = 1.4;
    let floor = firm(prim(
        cylinder_tapered(9.8, floor_depth, 48, 0.0, Coat::Turf.into()),
        [0.0, FLOOR_TOP - floor_depth * 0.5, 0.0],
        id_quat(),
    ));
    let bank = with_cut(
        GeneratorKind::Torus {
            minor_radius: Fp(RING_MINOR),
            major_radius: Fp(RING_R),
            minor_resolution: 14,
            major_resolution: 72,
            common: PrimCommon::with_material(Coat::Turf.into()),
        },
        ring_cut(2.0 * (PASS_HALF + LINING_T) - 0.2, RING_R),
        [0.0, 1.0],
        0.0,
    );
    // The field stones the turf is laid on, showing at the bank's foot.
    let course_r = RING_R + RING_MINOR + 0.1;
    let course = with_cut(
        tube(course_r, course_r * 0.948, 1.6, 72, Coat::FieldStone.into()),
        ring_cut(2.0 * (PASS_HALF + LINING_T) + 0.6, course_r),
        [0.0, 1.0],
        0.0,
    );
    let mut parts = vec![
        prim_scaled(bank, [0.0; 3], quat_y(FRAC_PI_2), [1.0, RING_SQUASH, 1.0]),
        prim(course, [0.0, 0.12, 0.0], quat_y(FRAC_PI_2)),
    ];
    // Grass and flowers on both slopes.
    let tufts: Vec<_> = (0..46)
        .map(|i| {
            let turn = -FRAC_PI_2 + 0.26 + (TAU - 0.52) * (i as f32 + 0.5) / 46.0;
            let r = [13.3, 9.9, 14.4, 10.6][i % 4] + 0.4 * jitter(i, 3);
            round(turn, r, bank_top(r) - 0.02)
        })
        .collect();
    parts.extend(grass(&tufts, 0.52, 21));
    nest(floor, parts)
}

/// The palisade: straight lengths of staves on the bank's crown, solid, the
/// points and the rails of all of them one node.
fn palisade() -> Vec<Generator> {
    const LENGTHS: usize = 17;
    // What the gatehouse takes of the ring, each side of -Z.
    let gap = (PASS_HALF + LINING_T + 0.55) / FENCE_R;
    let share = (TAU - 2.0 * gap) / LENGTHS as f32;
    let long = 2.0 * FENCE_R * (share / 2.0).sin() + 0.10;
    let foot = bank_top(FENCE_R) - 0.25;
    const HIGH: f32 = 1.45;
    let mut parts = Vec::new();
    let mut spots = Vec::new();
    for i in 0..LENGTHS {
        let turn = -FRAC_PI_2 + gap + share * (i as f32 + 0.5);
        let r = FENCE_R * (share / 2.0).cos();
        let mut length = firm(slab(
            [long, HIGH, 0.15],
            round(turn, r, foot + HIGH / 2.0),
            Coat::TarStaves(0.24),
        ));
        // Drawn for the front, it looks out from the middle.
        length.transform.rotation = quat_y(-FRAC_PI_2 - turn);
        spots.push((round(turn, r, foot), length.transform.rotation));
        parts.push(length);
    }
    let mut points = Carving::new();
    let count = 16;
    for k in 0..count {
        let x = long * ((k as f32 + 0.5) / count as f32 - 0.5);
        let up = HIGH + 0.09 * ((k * 5 % 3) as f32 - 1.0);
        points.bar(
            Coat::Tarred,
            [x, 0.10, -0.03 - 0.02 * (k % 2) as f32],
            [x, up, -0.03 - 0.02 * (k % 2) as f32],
            [long / count as f32 * 0.86, 0.20],
        );
        points.stroke(
            Coat::Honey,
            [x, up - 0.01, -0.03 - 0.02 * (k % 2) as f32],
            [x, up + 0.34, -0.03 - 0.02 * (k % 2) as f32],
            [long / count as f32 * 0.86, 0.20],
            0.9,
        );
    }
    for y in [0.55, 1.12] {
        points.bar(
            Coat::Honey,
            [0.028 - long / 2.0, y, -0.17],
            [long / 2.0 - 0.028, y, -0.17],
            [0.13, 0.09],
        );
    }
    parts.push(points.each(&spots));
    parts
}

/// The way through the bank and the gatehouse over it: plank linings, a
/// floor, a breastwork hung with shields, and a steep gable that looks out
/// between two beasts.
fn gate() -> Generator {
    let (z0, z1) = (-(RING_R - RING_MINOR) + 0.1, -RING_R - RING_MINOR + 0.55);
    let zc = (z0 + z1) * 0.5;
    let len = z0 - z1;
    let lx = PASS_HALF + LINING_T * 0.5;
    let lining = |sx: f32| {
        firm(battered(
            [LINING_T, PASS_TOP + 0.05, len],
            [sx * lx, 0.0, zc],
            [0.0, 0.55],
            0.02,
            Coat::TarStaves(0.24),
        ))
    };
    let mut parts = vec![lining(1.0)];
    // The trodden way through the passage, out past the stone course.
    parts.push(firm(slab(
        [2.0 * PASS_HALF + 0.3, 0.3, len + 1.6],
        [0.0, 0.08, zc - 0.5],
        Coat::FieldStone,
    )));
    // The house over it.
    let (back, front) = (-10.4, -13.9);
    let mid = (back + front) / 2.0;
    let half = PASS_HALF + LINING_T + 0.25;
    let deep = back - front;
    parts.push(firm(slab(
        [2.0 * half + 0.3, 0.24, deep + 0.4],
        [0.0, PASS_TOP + 0.12, mid],
        Coat::Pine(0.2),
    )));
    let wall = PASS_TOP + 0.20;
    let head = wall + 2.0;
    for e in [-1.0, 1.0] {
        parts.push(firm(slab(
            [0.14, 2.0, deep - 0.1],
            [e * half, wall + 1.0, mid],
            Coat::Staves(0.2),
        )));
        // Corner posts from the ground up, carved on the face one meets.
        for z in [front, back] {
            parts.push(firm(slab(
                [0.34, head + 0.10, 0.34],
                [e * half, (head - 0.30) / 2.0, z],
                if z == front {
                    Coat::DarkKnots
                } else {
                    Coat::Tarred
                },
            )));
        }
        parts.push(beam(
            [e * half, PASS_TOP - 0.95, front - 0.03],
            [e * (half - 1.0), PASS_TOP + 0.02, front - 0.03],
            [0.20, 0.16],
            [0.0, 0.0, -1.0],
            Coat::Red,
        ));
    }
    parts.push(firm(slab(
        [2.0 * half - 0.1, 0.95, 0.14],
        [0.0, wall + 0.48, front + 0.02],
        Coat::Staves(0.2),
    )));
    parts.push(firm(slab(
        [2.0 * half - 0.1, 2.0, 0.14],
        [0.0, wall + 1.0, back],
        Coat::Staves(0.2),
    )));
    parts.push(slab(
        [2.0 * half + 0.5, 0.36, 0.40],
        [0.0, PASS_TOP + 0.12, front - 0.04],
        Coat::Knots,
    ));
    parts.push(slab(
        [2.0 * half + 0.1, 0.14, 0.24],
        [0.0, wall + 0.99, front - 0.01],
        Coat::Red,
    ));
    let spots: Vec<_> = (0..4)
        .map(|i| {
            let x = -1.35 + 0.90 * i as f32;
            ([x, wall + 0.50, front - 0.10], id_quat())
        })
        .collect();
    parts.extend(shields(0.42, &spots, 0));
    let roof = Gable {
        ridge: [-mid, head + 2.55, 0.0],
        long: deep + 1.1,
        run: half + 0.45,
        fall: (half + 0.45) * (2.55 / half),
        keel: 0.0,
        courses: 4,
        thick: 0.085,
        kick: 0.14,
        coat: Coat::Scales,
    };
    let mut over = roof.slopes();
    over.push(roof.beam(0.10, 0.30, 0.20, Coat::Red));
    over.push(roof.wall(1.0, 0.62, 0.12, Coat::Staves(0.2)));
    over.push(roof.wall(-1.0, 0.62, 0.12, Coat::Staves(0.2)));
    over.extend(roof.barge(
        1.0,
        0.30,
        0.62,
        Coat::Red,
        &[Coat::DarkKnots],
        Some((0.95, HONEYED)),
    ));
    over.extend(roof.barge(-1.0, 0.26, 0.45, Coat::Red, &[], None));
    parts.extend(carried(over, [0.0; 3], quat_y(FRAC_PI_2), 1.0));
    parts.extend(window(
        [0.0, head + 0.95, front + 0.02],
        0.0,
        [0.5, 0.6],
        Coat::Chalk,
        None,
    ));
    // Gate leaves, swung inward on hinges just behind the posts.
    let leaf_w = PASS_HALF - 0.05;
    let open = 1.25_f32;
    for sx in [-1.0_f32, 1.0] {
        let hinge = [sx * (PASS_HALF - 0.06), front + 0.55];
        let mut leaf = vec![firm(slab(
            [leaf_w, PASS_TOP - 0.35, 0.12],
            [0.0; 3],
            Coat::Staves(0.18),
        ))];
        for up in [-0.6, 0.6] {
            leaf.push(slab([leaf_w - 0.1, 0.10, 0.18], [0.0, up, 0.0], Coat::Iron));
        }
        parts.extend(carried(
            leaf,
            [
                hinge[0] - sx * leaf_w * 0.5 * open.cos(),
                PASS_TOP * 0.5 + 0.05,
                hinge[1] + leaf_w * 0.5 * open.sin(),
            ],
            quat_y(sx * open),
            1.0,
        ));
        parts.extend(torch([sx * half, 2.0, front - 0.17], id_quat(), 2.0));
    }
    nest(lining(-1.0), joined(parts))
}

/// The longhouse across the yard, its door to the gate.
fn longhouse() -> Vec<Generator> {
    const HALL: Hall = Hall {
        long: 10.4,
        end: 1.95,
        bow: 0.75,
        foot: 0.10,
        wall: 2.0,
        steep: 1.05,
        eave: 0.55,
        past: 0.45,
    };
    let roof = HALL.roof(3, 0.20, Coat::Turf);
    let mut parts = HALL.walls(Coat::Pine(0.2), Coat::Knots);
    parts.extend(HALL.posts(
        &[-4.4, -2.9, -1.35, 1.35, 2.9, 4.4],
        0.12,
        Some(0.85),
        Coat::Tarred,
    ));
    parts.extend(roof.slopes());
    parts.push(roof.beam(0.20, 0.05, 0.05, Coat::Turf));
    for e in [-1.0, 1.0] {
        parts.push(roof.wall(e, 0.42, 0.14, Coat::TarStaves(0.2)));
        parts.extend(roof.barge(e, 0.24, 0.55, Coat::Red, &[], None));
    }
    let front = -HALL.out(0.0) - 0.02;
    parts.extend(carried(
        door([1.05, 1.68], Coat::Red, Dress::Plain),
        [0.0, 0.14, front],
        id_quat(),
        1.0,
    ));
    let lights = [-2.12, 2.12].map(|x| ([x, 1.30, -HALL.out(x) - 0.01], 0.0));
    parts.push(windows(&lights, [0.5, 0.5], Coat::Chalk, None));

    let tufts: Vec<_> = (0..24)
        .map(|i| {
            let x = -4.6 + 9.2 * (i as f32 + 0.5) / 24.0;
            let z = if i % 2 == 0 { -1.0 } else { 1.0 } * (0.5 + 0.55 * (i % 5) as f32 / 1.4);
            [x, roof.top(x, z) - 0.03, z]
        })
        .collect();
    parts.extend(grass(&tufts, 0.36, 5));
    carried(parts, [0.8, FLOOR_TOP - 0.1, 2.9], id_quat(), 1.0)
}

/// The lookout: four logs raked together beside the gate, a railed deck on
/// them, and a steep small roof with a gilt vane.
fn lookout() -> Vec<Generator> {
    const DECK: f32 = 5.4;
    let mut parts = Vec::new();
    let leg = |y: f32| 1.35 - 0.45 * y / DECK;
    for (sx, sz) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        parts.push(firm(pole(
            [sx * leg(0.0), -0.1, sz * leg(0.0)],
            [sx * leg(DECK), DECK, sz * leg(DECK)],
            0.15,
            Coat::Tarred,
        )));
        parts.push(slab(
            [0.13, 2.75, 0.13],
            [sx * 1.0, DECK + 1.375, sz * 1.0],
            Coat::Tarred,
        ));
    }
    for (k, turn) in turns(4) {
        let (s, c) = turn.sin_cos();
        let on = |across: f32, y: f32, out: f32| {
            let r = leg(y) + out;
            [c * r - s * across * leg(y), y, s * r + c * across * leg(y)]
        };
        for (e, out) in [(-1.0, 0.04), (1.0, 0.11)] {
            parts.push(beam(
                on(-e, 0.6, out),
                on(e, 4.7, out),
                [0.12, 0.07],
                [c, 0.0, s],
                Coat::Honey,
            ));
        }
        let at = |across: f32, y: f32| [c * 1.12 - s * across, y, s * 1.12 + c * across];
        let mut rail = firm(slab(
            [2.36 - 0.03 * (k % 2) as f32, 0.90, 0.10],
            at(0.0, DECK + 0.55),
            Coat::Staves(0.16),
        ));
        rail.transform.rotation = quat_y(-FRAC_PI_2 - turn);
        parts.push(rail);
        parts.push(beam(
            at(-1.24, DECK + 1.02 + 0.015 * (k % 2) as f32),
            at(1.24, DECK + 1.02 + 0.015 * (k % 2) as f32),
            [0.12, 0.16],
            [c, 0.0, s],
            Coat::Red,
        ));
    }
    parts.push(firm(slab(
        [2.5, 0.18, 2.5],
        [0.0, DECK + 0.05, 0.0],
        Coat::Pine(0.2),
    )));
    let roof = Gable {
        ridge: [0.0, DECK + 4.0, 0.0],
        long: 3.1,
        run: 1.65,
        fall: 2.0,
        keel: 0.0,
        courses: 3,
        thick: 0.075,
        kick: 0.14,
        coat: Coat::Scales,
    };
    let mut over = roof.slopes();
    over.push(roof.beam(0.08, 0.25, 0.16, Coat::Red));
    for e in [-1.0, 1.0] {
        over.push(roof.wall(e, 0.35, 0.10, Coat::Staves(0.2)));
        over.extend(roof.barge(e, 0.20, 0.36, Coat::Red, &[], None));
    }
    parts.extend(carried(over, [0.0; 3], quat_y(FRAC_PI_2), 1.0));

    let mut rungs = Carving::new();
    let (foot, top) = ([0.0, 0.05, 2.9], [0.0, DECK + 1.0, 1.20]);
    for e in [-0.24, 0.24] {
        rungs.bar(
            Coat::Honey,
            [e, foot[1], foot[2]],
            [e, top[1], top[2]],
            [0.08, 0.08],
        );
    }
    for i in 0..14 {
        let t = (i as f32 + 0.5) / 14.5;
        let [y, z] = [1, 2].map(|k| foot[k] + (top[k] - foot[k]) * t);
        rungs.bar(Coat::Tarred, [-0.26, y, z], [0.26, y, z], [0.05, 0.05]);
    }
    parts.push(rungs.at([0.0; 3], id_quat()));
    let at = [-5.1, FLOOR_TOP - 0.05, -3.2];
    let mut parts = carried(parts, at, quat_y(0.30), 1.0);
    // The vane turns: its hub stands square to the world.
    let ridge = [at[0], at[1] + DECK + 3.95, at[2]];
    parts.extend(gilt_vane(ridge, 1.15, 0.72));
    parts
}

/// The yard's fire under a cauldron, wood for it, a sheep, and two banners.
fn yard() -> Vec<Generator> {
    let mut parts = Vec::new();
    let at = [3.7, FLOOR_TOP, -3.6];
    let mut kerb = Carving::new();
    for (_, a) in turns(9) {
        kerb.plate(
            Coat::Stone,
            [0.62 * a.cos(), 0.10, 0.62 * a.sin()],
            [0.19, 0.16],
            0.28,
        );
    }
    for (_, a) in turns(3) {
        let (s, c) = (a + 0.3).sin_cos();
        kerb.bar(
            Coat::Tarred,
            [0.85 * c, 0.0, 0.85 * s],
            [-0.05 * c, 2.0, -0.05 * s],
            [0.06, 0.06],
        );
    }
    kerb.bar(
        Coat::Iron,
        [0.0, 1.05, 0.0],
        [0.0, 1.95, 0.0],
        [0.025, 0.025],
    );
    parts.push(kerb.at(at, id_quat()));
    parts.push(boss(
        [0.52, 0.14, 0.52],
        [6, 16],
        [at[0], at[1] + 0.05, at[2]],
        Coat::Coals,
    ));
    parts.push(
        Fire::of(Blaze::Campfire, 1.15)
            .on(0.22)
            .lit(Lamp::Fire { over: 0.8 })
            .at([at[0], at[1] + 0.15, at[2]], 0x21F0_F12E),
    );
    let pot = [
        (0.0, 0.0),
        (0.22, 0.02),
        (0.33, 0.18),
        (0.31, 0.36),
        (0.34, 0.42),
        (0.28, 0.38),
        (0.0, 0.30),
    ];
    parts.push(thrown(&pot, 18, [at[0], at[1] + 0.72, at[2]], Coat::Iron));
    parts.extend(goat([5.6, FLOOR_TOP, -1.7], 2.2, true));

    for (k, (x, coat)) in [(-3.35, Coat::Madder), (3.35, Coat::Woad)]
        .into_iter()
        .enumerate()
    {
        let z = -11.4;
        let foot = bank_top(12.0);
        parts.push(firm(pole(
            [x, foot - 0.3, z],
            [x, foot + 5.2, z],
            0.075,
            Coat::Honey,
        )));
        let hub = [x, foot + 5.03, z];
        parts.push(turning(
            drum(0.09, 0.40, 8, hub, Coat::Gilt),
            [0.0, 1.0, 0.0],
            windblown(13.0 + 2.0 * k as f32),
            vec![pennant(hub, PI, 2.4, coat)],
        ));
    }
    parts
}

fn build_tree() -> Generator {
    let mut parts = palisade();
    parts.push(gate());
    parts.extend(longhouse());
    parts.extend(lookout());
    parts.extend(yard());

    let mut fort = earthworks();
    for part in joined(parts) {
        attach(&mut fort, part);
    }
    // Round footing under the rampart: its rim stays inside the turf.
    attach(&mut fort, footing_disc(12.6, CLEARANCE));
    attach(&mut fort, fx::hearth_smoke([3.7, 2.2, -3.6], 0x0F02_71A6));
    fort
}
