//! Watchtower - a Medieval secondary building. One slim round tower limed
//! white, with a stair turret on its side, an oak hoarding round its head and
//! a tall cone of blue slate under a gilded vane; a warden's cottage in oak
//! and rose daub leans on it inside a low wall.

use std::f32::consts::{FRAC_PI_2, PI};

use crate::catalogue::items::util::{
    boss, carried, disc, firm, footing, id_quat, nest, plus, quat_x, quat_y, slab, tipped, worn,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::carpentry::{
    Framing, Roof, beam, bracket, casement, corners, door, finial, framed, lantern, shutters,
};
use super::coats::Coat;
use super::heraldry::{Charge, Gonfalon, shield, weathervane};
use super::stonework::{Tower, lancet, outward, pointed, spire, string, taken_round};
use super::stores::{cask, sheaf};

/// The yard's top, and half its width.
const YARD: f32 = 0.24;
const HALF: f32 = 6.3;
/// Where the tower stands.
const AT: [f32; 3] = [-1.75, YARD - 0.04, 0.95];
const RADIUS: f32 = 2.15;
const TALL: f32 = 14.2;
/// The cottage's middle, half its width and depth, and its plate.
const COTTAGE: [f32; 3] = [2.75, YARD, 1.25];
const ROOM: [f32; 2] = [2.05, 1.70];
const PLATE: f32 = 2.62;

pub struct Watchtower;

impl CatalogueEntry for Watchtower {
    fn slug(&self) -> &'static str {
        "watchtower"
    }
    fn name(&self) -> &'static str {
        "Watchtower"
    }
    fn description(&self) -> &'static str {
        "A slim white round tower with an oak hoarding under a tall blue cone, and a warden's cottage."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Medieval, ThemeArchetype::AncientClassical]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::MEDIEVAL_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 9.5,
            min_spawn_dist: 35.0,
        }
    }
    /// Leads a settlement of its theme as its landmark (#1783).
    fn leads(&self) -> bool {
        true
    }
    /// High ground, as its kind is built on (#1783).
    fn site(&self) -> crate::catalogue::SitePreference {
        crate::catalogue::SitePreference::Crest
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

fn tower() -> Vec<Generator> {
    let shaft = Tower {
        radius: RADIUS,
        tall: TALL,
        batter: [0.62, 2.5],
        sides: 28,
        coat: Coat::Lime,
    };
    let mut parts = shaft.shaft();
    parts.push(string(RADIUS, 7.4, 28));
    let (gallery, eave) = shaft.hoarding(12, 0.78, Coat::Vermilion);
    parts.extend(gallery);
    parts.extend(spire([0.0, eave, 0.0], RADIUS + 1.22, 7.6, 24));
    parts.push(weathervane([0.0, eave + 8.1, 0.0], 1.25));
    parts.extend(shaft.slits(
        &[
            (-2.45, 5.2),
            (0.35, 6.4),
            (1.2, 10.6),
            (2.3, 9.2),
            (-0.75, 11.4),
        ],
        [0.17, 1.05],
    ));
    // Two lit chambers look out over the door.
    for y in [5.45, 10.35] {
        parts.extend(taken_round(
            lancet([0.0, y, -RADIUS + 0.03], [0.72, 1.75], Coat::Candlelit),
            -FRAC_PI_2,
        ));
    }
    // The door, and the arms over it.
    let front = -RADIUS - 0.50;
    let mut entry = pointed([1.80, 2.80], 0.70, [0.0, 0.0, front + 0.26], Coat::Ashlar);
    entry.extend(lancet(
        [0.0, 0.16, front - 0.10],
        [1.08, 2.20],
        Coat::Vermilion,
    ));
    for y in [0.62, 1.35] {
        entry.push(slab(
            [0.98, 0.075, 0.03],
            [0.0, 0.16 + y, front - 0.155],
            Coat::Iron,
        ));
    }
    entry.push(firm(slab(
        [1.86, 0.20, 0.75],
        [0.0, 0.08, front - 0.42],
        Coat::Dressing,
    )));
    parts.extend(entry);
    parts.extend(shield(
        [0.0, 3.75, -RADIUS - 0.02],
        1.15,
        Coat::Lapis,
        (Charge::Lion, Coat::Gold),
    ));
    // Two long banners hang from the gallery.
    let banner = Gonfalon {
        wide: 0.92,
        tall: 3.6,
        field: Coat::BlueCloth,
        border: Coat::GoldCloth,
        charge: Charge::Lily,
        metal: Coat::Gold,
    };
    for turn in [-FRAC_PI_2 - 0.62, -FRAC_PI_2 + 0.62] {
        parts.extend(taken_round(
            banner.hung([0.0, TALL - 1.75, -RADIUS - 0.13]),
            turn,
        ));
    }
    // The stair climbs in a turret of its own.
    let stair = Tower {
        radius: 0.88,
        tall: 10.4,
        batter: [0.30, 1.7],
        sides: 18,
        coat: Coat::Lime,
    };
    let mut turret = stair.shaft();
    turret.extend(super::stonework::corbels(
        12,
        0.88,
        10.38,
        0.22,
        Coat::Dressing,
    ));
    turret.extend(spire([0.0, 10.36, 0.0], 1.18, 3.3, 18));
    turret.extend(stair.slits(&[(2.7, 3.2), (-2.6, 5.8), (2.9, 8.4)], [0.14, 0.75]));
    parts.extend(carried(turret, [-2.05, 0.0, 0.85], id_quat(), 1.0));
    parts
}

/// The warden's cottage, one room under red tiles.
fn cottage() -> Vec<Generator> {
    let [x, z] = ROOM;
    let mut parts = Vec::new();
    let front = Framing {
        wide: 2.0 * x,
        tall: PLATE,
        member: 0.15,
        posts: &[-0.62, 0.62],
        rails: &[0.86],
        knees: &[
            ([-1.95, PLATE - 0.10], [1.0, -1.0], 0.95),
            ([1.95, PLATE - 0.10], [-1.0, -1.0], 0.95),
        ],
    };
    let mut wall = framed(&front, Coat::Rose, Coat::Oak);
    wall.extend(door([0.0, 0.10, -0.04], [0.88, 1.92], Coat::Green));
    wall.extend(casement([1.30, 1.60, 0.0], [0.62, 0.78], [3, 4]));
    parts.extend(carried(wall, [0.0, 0.0, -z], id_quat(), 1.0));
    let mut back = framed(&front, Coat::Rose, Coat::Oak);
    back.extend(casement([0.0, 1.62, 0.0], [0.82, 0.80], [3, 4]));
    back.extend(shutters([0.0, 1.62, 0.0], [0.82, 0.80], Coat::Green));
    parts.extend(carried(back, [0.0, 0.0, z], quat_y(PI), 1.0));
    let side = Framing {
        wide: 2.0 * z - 0.10,
        tall: PLATE,
        member: 0.15,
        posts: &[0.0],
        rails: &[0.86],
        knees: &[],
    };
    for e in [-1.0, 1.0] {
        parts.extend(carried(
            framed(&side, Coat::Rose, Coat::Oak),
            [e * x, 0.0, 0.0],
            quat_y(-e * FRAC_PI_2),
            1.0,
        ));
    }
    parts.extend(corners([0.0; 3], [x, z], PLATE, 0.21, Coat::Oak));
    let roof = Roof {
        at: [0.0; 3],
        long: 2.0 * x + 0.80,
        run: 2.20,
        rise: 2.45,
        sag: 0.15,
        thick: 0.12,
    }
    .on_walls(z, PLATE);
    parts.extend(roof.slopes(Coat::Tile, false));
    parts.push(roof.ridge(0.10, Coat::Tile));
    parts.extend(roof.barges(Coat::Oak));
    for e in [-1.0, 1.0] {
        parts.extend(roof.gable_end(e, 0.34, [z, PLATE - 0.02], Coat::Rose, Coat::Oak));
        let tip = e * (roof.long / 2.0 + 0.03);
        parts.push(finial(
            [tip, roof.ridge_at(tip) + 0.09, 0.0],
            0.5,
            Coat::Gold,
        ));
    }
    parts.push(firm(worn(
        [0.66, 2.3, 0.66],
        0.05,
        [1.25, PLATE + 2.1, 0.75],
        Coat::FieldStone,
    )));
    parts.push(slab(
        [0.80, 0.12, 0.80],
        [1.25, PLATE + 3.24, 0.75],
        Coat::Dressing,
    ));
    parts
}

fn build_tree() -> Generator {
    let yard = firm(worn(
        [2.0 * HALF, YARD + 0.05, 2.0 * HALF],
        0.08,
        [0.0, (YARD - 0.05) / 2.0, 0.0],
        Coat::Turf,
    ));
    let mut parts = vec![footing(2.0 * HALF, 2.0 * HALF, [0.0, 0.0], 9.5)];
    // A trodden way in to both doors.
    parts.push(slab(
        [1.9, 0.05, 4.54],
        [AT[0], YARD + 0.01, -4.0],
        Coat::Earth,
    ));
    parts.push(slab(
        [4.8, 0.05, 1.2],
        [AT[0] + 2.6, YARD, -1.65],
        Coat::Earth,
    ));

    parts.extend(carried(tower(), AT, id_quat(), 1.0));
    parts.extend(carried(cottage(), COTTAGE, id_quat(), 1.0));

    // The yard's wall, open at the way in.
    // Each stretch lies a hair lower than the one it meets.
    let run = |from: [f32; 2], to: [f32; 2], sunk: f32| {
        let [dx, dz] = [to[0] - from[0], to[1] - from[1]];
        let size = [dx.abs().max(0.46), 0.95, dz.abs().max(0.46)];
        let mid = [(from[0] + to[0]) / 2.0, -sunk, (from[1] + to[1]) / 2.0];
        vec![
            firm(slab(
                size,
                plus(mid, [0.0, YARD + 0.42, 0.0]),
                Coat::FieldStone,
            )),
            worn(
                [size[0] + 0.10, 0.14, size[2] + 0.10],
                0.05,
                plus(mid, [0.0, YARD + 0.94, 0.0]),
                Coat::Dressing,
            ),
        ]
    };
    let edge = HALF - 0.36;
    let way = [AT[0] - 1.15, AT[0] + 1.15];
    parts.extend(run([-edge + 0.24, -edge], [way[0], -edge], 0.0));
    parts.extend(run([way[1], -edge], [edge - 0.24, -edge], 0.0));
    parts.extend(run([-edge, -edge - 0.25], [-edge, 0.0], 0.012));
    parts.extend(run([edge, -edge - 0.25], [edge, 0.0], 0.012));
    for px in way {
        parts.push(firm(worn(
            [0.62, 1.55, 0.62],
            0.05,
            [px, YARD + 0.74, -edge],
            Coat::Ashlar,
        )));
        parts.push(boss(
            [0.24; 3],
            [10, 16],
            [px, YARD + 1.72, -edge],
            Coat::Dressing,
        ));
    }

    // A butt to shoot at, a cask, a sheaf, and the lantern at the door.
    let butt = [4.1, YARD, -3.6];
    let straw = [
        tipped(
            disc(0.62, 0.30, 22, [0.0, 1.05, 0.0], Coat::Hay),
            quat_x(-FRAC_PI_2 + 0.10),
        ),
        tipped(
            disc(0.42, 0.04, 22, [0.0, 1.05, -0.155], Coat::Vermilion),
            quat_x(-FRAC_PI_2 + 0.10),
        ),
        tipped(
            disc(0.26, 0.04, 18, [0.0, 1.05, -0.172], Coat::White),
            quat_x(-FRAC_PI_2 + 0.10),
        ),
        tipped(
            disc(0.11, 0.04, 14, [0.0, 1.05, -0.189], Coat::Gold),
            quat_x(-FRAC_PI_2 + 0.10),
        ),
        beam(
            [-0.62, 0.0, 0.0],
            [-0.10, 1.80, 0.22],
            [0.08, 0.08],
            Coat::Oak,
        ),
        beam(
            [0.62, 0.0, 0.0],
            [0.10, 1.80, 0.22],
            [0.08, 0.08],
            Coat::Oak,
        ),
        beam([0.0, 0.0, 0.85], [0.0, 1.80, 0.22], [0.08, 0.08], Coat::Oak),
    ];
    parts.extend(carried(
        straw.to_vec(),
        butt,
        outward(-FRAC_PI_2 - 0.9),
        1.0,
    ));
    parts.extend(carried(
        cask(0.38, 1.0),
        [1.05, YARD, -1.35],
        quat_y(0.3),
        1.0,
    ));
    parts.extend(sheaf([4.35, YARD, -1.0], 1.05, Coat::Hay, Coat::Withy));
    let arm = [AT[0] + 1.24, YARD + 2.75, AT[2] - 1.70];
    let tip = plus(arm, [0.16, 0.0, -0.75]);
    parts.extend(bracket(arm, tip));
    parts.extend(lantern(plus(tip, [0.0, 0.0, 0.05]), 0.14, 2.2));
    nest(yard, parts)
}
