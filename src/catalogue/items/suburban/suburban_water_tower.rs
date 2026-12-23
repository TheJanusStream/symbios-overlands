//! The water tower that leads a suburb from its hill, painted by the town
//! council in a good mood: a beach ball of steel on six white legs, a white
//! belt of stars round it, a railed balcony, a warning lamp on its crown. A
//! ladder climbs the front leg; at the foot a little pump house under a
//! butterfly roof, piped to the riser.
//!
//! The tower hangs off the footing as one part rooted on its riser, so a
//! ruined suburb leans it whole; the pump house is the other.

use std::f32::consts::{FRAC_PI_2, TAU};

use crate::catalogue::items::util::{
    attach, bind, bind_walls, boss, carried, drum, firm, footing, glow, hoop, id_quat, limb, nest,
    pad, plus, prim, quat_y, quat_z, slab, thrown, tipped, tube, with_cut,
};
use crate::catalogue::{CatalogueEntry, Footprint, SitePreference, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::coats::{BUTTER, Coat};
use super::garden::{ball, starburst, stood, tub};
use super::house::{FRONT, REAR, RIGHT, door, porch_lamp, tray, window_at};

/// The tank's radius and the height of its waist.
const TANK_R: f32 = 6.5;
const WAIST: f32 = 26.0;
/// The legs: how many, the circle they stand on, their radius.
const LEGS: usize = 6;
const LEG_RING: f32 = 6.3;
const LEG_R: f32 = 0.35;
/// The waist balcony's deck, below the belt.
const BALCONY: f32 = WAIST - 1.6;
/// Ground the legs and riser stand on: the footing's top.
const GRADE: f32 = 0.15;
/// The pump house's centre (X), half width, depth and wall height.
const PUMP_X: f32 = 9.5;
const PUMP_HX: f32 = 2.0;
const PUMP_D: f32 = 3.6;
const PUMP_H: f32 = 2.7;
/// Spacing circle the settlement keeps round the tower.
const CLEARANCE: f32 = 11.0;
/// The warning lamp on the crown, lit at every hour.
const WARNING_RED: [f32; 3] = [1.0, 0.12, 0.08];

pub struct SuburbanWaterTower;

impl CatalogueEntry for SuburbanWaterTower {
    fn slug(&self) -> &'static str {
        "suburban_water_tower"
    }
    fn name(&self) -> &'static str {
        "Suburban Water Tower"
    }
    fn description(&self) -> &'static str {
        "Beach ball of steel on six white legs over the suburb, with a belt of stars, a ladder and a small pump house."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    /// Leads a settlement of its theme as its landmark (#1783).
    fn leads(&self) -> bool {
        true
    }
    /// The hill above the houses, for the head of water.
    fn site(&self) -> SitePreference {
        SitePreference::Crest
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Suburban]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::SUB_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: CLEARANCE,
            min_spawn_dist: 40.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// Where leg `k` stands, its first a half step round from +X so one leg
/// stands on the -Z front for the ladder.
fn leg_at(k: usize) -> [f32; 2] {
    let a = TAU * (k as f32 + 0.5) / LEGS as f32;
    [LEG_RING * a.cos(), LEG_RING * a.sin()]
}

/// A straight rod of white steel.
fn rod(a: [f32; 3], b: [f32; 3], r: f32, coat: Coat) -> Generator {
    limb(
        &[[a[0], a[1], a[2], r], [b[0], b[1], b[2], r]],
        [6, 2],
        coat,
    )
}

/// The tower, rooted on its riser.
fn tower() -> Generator {
    let mut parts = legs();
    parts.extend(tank());
    parts.extend(balcony());
    parts.extend(ladder());
    // The supply main from the riser's foot to the pump house.
    let long = PUMP_X - PUMP_HX + 0.1;
    let main = drum(
        0.25,
        long,
        12,
        [long * 0.5, GRADE + 0.6, 0.0],
        Coat::Turquoise,
    );
    parts.push(tipped(main, quat_z(FRAC_PI_2)));
    let high = WAIST - TANK_R + 0.3 - GRADE;
    let riser = firm(drum(
        0.8,
        high,
        20,
        [0.0, GRADE + high * 0.5, 0.0],
        Coat::Powder,
    ));
    nest(riser, bind(parts))
}

/// Six legs on their pads, a ring of ties at each panel, two crossed rods in
/// every panel, a little apart so that they pass one another.
fn legs() -> Vec<Generator> {
    let mut parts = Vec::new();
    let panels = [GRADE + 0.6, 6.6, 12.6, 18.6];
    for k in 0..LEGS {
        let [ax, az] = leg_at(k);
        let [bx, bz] = leg_at((k + 1) % LEGS);
        parts.push(firm(slab(
            [1.2, 0.7, 1.2],
            [ax, GRADE + 0.25, az],
            Coat::Stone,
        )));
        let high = WAIST - GRADE;
        parts.push(firm(drum(
            LEG_R,
            high,
            14,
            [ax, GRADE + high * 0.5, az],
            Coat::White,
        )));
        // A coloured ring on the leg at every panel.
        for (i, &y) in panels[1..].iter().enumerate() {
            let coat = [Coat::Turquoise, Coat::Lemon, Coat::Tangerine][i];
            parts.push(drum(LEG_R + 0.06, 0.5, 14, [ax, y, az], coat));
            parts.push(rod([ax, y, az], [bx, y, bz], 0.14, Coat::White));
        }
        let out = plus([0.0; 3], [(ax + bx) * 0.5, 0.0, (az + bz) * 0.5]);
        let far = out[0].hypot(out[2]);
        let by = [out[0] / far * 0.1, 0.0, out[2] / far * 0.1];
        for pair in panels.windows(2) {
            let [low, high] = [pair[0], pair[1]];
            parts.push(rod([ax, low, az], [bx, high, bz], 0.06, Coat::White));
            let [a, b] = [plus([bx, low, bz], by), plus([ax, high, az], by)];
            parts.push(rod(a, b, 0.06, Coat::White));
        }
    }
    parts
}

/// The ball: a white tank, every other gore of it in a paint, its button on
/// top and the belt with its stars.
fn tank() -> Vec<Generator> {
    let middle = [0.0, WAIST, 0.0];
    let mut parts = vec![firm(boss([TANK_R; 3], [32, 48], middle, Coat::White))];
    let paints = [Coat::Tangerine, Coat::Turquoise, Coat::Lemon];
    for i in 0..6 {
        let kind = pad(
            [TANK_R + 0.02; 3],
            [1.0, 1.0],
            [32, 6],
            paints[i % 3].into(),
        );
        let from = i as f32 / 6.0;
        let gore = with_cut(kind, [from, from + 1.0 / 12.0], [0.0, 1.0], 0.0);
        parts.push(prim(gore, middle, id_quat()));
    }
    let belt = tube(TANK_R + 0.10, TANK_R - 0.4, 1.7, 48, Coat::White.into());
    parts.push(prim(belt, plus(middle, [0.0, 0.5, 0.0]), id_quat()));
    for y in [-0.42, 1.42] {
        let coat = Coat::Turquoise;
        parts.push(hoop(
            [TANK_R + 0.10, 0.09],
            [6, 48],
            plus(middle, [0.0, y, 0.0]),
            coat,
        ));
    }
    for i in 0..8 {
        let turn = TAU * i as f32 / 8.0;
        let star = starburst(0.74, [0.0; 3], paints[i % 3], paints[(i + 1) % 3]);
        let far = TANK_R + 0.12;
        // The star faces the front; a turn about Y carries it round.
        let at = [-far * turn.sin(), WAIST + 0.5, -far * turn.cos()];
        parts.extend(carried(star, at, quat_y(turn), 1.0));
    }
    let crown = WAIST + TANK_R;
    let button = [
        (1.5, -0.32),
        (1.5, -0.12),
        (0.8, 0.10),
        (0.42, 0.18),
        (0.32, 0.62),
        (0.0, 0.66),
    ];
    parts.push(firm(thrown(&button, 24, [0.0, crown, 0.0], Coat::Lemon)));
    parts.push(boss(
        [0.22; 3],
        [8, 12],
        [0.0, crown + 0.84, 0.0],
        glow(WARNING_RED, 5.0),
    ));
    parts
}

fn balcony() -> Vec<Generator> {
    let deck = tube(TANK_R + 1.1, TANK_R - 0.5, 0.14, 48, Coat::White.into());
    let mut parts = vec![firm(prim(deck, [0.0, BALCONY, 0.0], id_quat()))];
    let ring = TANK_R + 1.0;
    for y in [0.5, 1.0] {
        parts.push(hoop(
            [ring, 0.045],
            [5, 48],
            [0.0, BALCONY + y, 0.0],
            Coat::White,
        ));
    }
    for i in 0..24 {
        let a = TAU * (i as f32 + 0.25) / 24.0;
        let foot = [ring * a.cos(), BALCONY, ring * a.sin()];
        parts.push(rod(foot, plus(foot, [0.0, 1.0, 0.0]), 0.04, Coat::White));
    }
    parts
}

/// The ladder up the front leg to the balcony, on brackets off the leg.
fn ladder() -> Vec<Generator> {
    let [x, z] = leg_at(LEGS * 3 / 4);
    let z = z - LEG_R - 0.25;
    let mut parts = Vec::new();
    for s in [-0.25, 0.25] {
        parts.push(rod(
            [x + s, GRADE, z],
            [x + s, BALCONY, z],
            0.04,
            Coat::Turquoise,
        ));
    }
    for i in 1..((BALCONY - GRADE) / 0.7) as usize {
        parts.push(slab(
            [0.5, 0.04, 0.04],
            [x, GRADE + i as f32 * 0.7, z],
            Coat::Turquoise,
        ));
    }
    for y in [3.0, 10.0, 17.0, 23.0] {
        parts.push(slab([0.6, 0.06, 0.42], [x, y, z + 0.18], Coat::Turquoise));
    }
    parts
}

/// The pump house: butter boards under a little butterfly, a tangerine door
/// on -Z with its lamp.
fn pump_house() -> Generator {
    let front = -PUMP_D * 0.5;
    let head = GRADE + PUMP_H - 0.05;
    let deep = [front - 0.45, -front + 0.35];
    let valley = PUMP_X - 0.45;
    let [w, e] = [PUMP_X - PUMP_HX - 0.4, PUMP_X + PUMP_HX + 0.4];
    let mut roof = tray(
        [w, head + 0.60],
        [valley + 0.04, head - 0.02],
        deep,
        Coat::TealTiles,
    );
    let deep = [deep[0] - 0.012, deep[1] + 0.012];
    roof.extend(tray(
        [valley - 0.04, head - 0.02],
        [e, head + 0.85],
        deep,
        Coat::TealTiles,
    ));
    let glass = |from: f32, to: f32, outline: &[[f32; 2]], rise: f32| {
        super::house::high_glass(outline, [from, to], head - 0.02, rise, front + 0.06)
    };
    let beam = firm(slab(
        [2.0 * PUMP_HX - 0.1, 0.12, PUMP_D - 0.1],
        [PUMP_X, head, 0.0],
        Coat::White,
    ));
    roof.push(glass(
        PUMP_X - PUMP_HX,
        valley,
        &super::house::FALLS_RIGHT,
        0.50,
    ));
    roof.push(glass(
        valley,
        PUMP_X + PUMP_HX,
        &super::house::FALLS_LEFT,
        0.72,
    ));
    let mut parts = vec![nest(beam, bind_walls(roof))];
    parts.extend(stood(
        door(Coat::Tangerine),
        [PUMP_X - 0.75, GRADE, front],
        FRONT,
    ));
    parts.extend(stood(
        porch_lamp(1.9),
        [PUMP_X + 0.15, GRADE + 1.75, front],
        FRONT,
    ));
    parts.extend(window_at(
        [PUMP_X + 1.1, GRADE + 1.6, front],
        FRONT,
        [1.0, 0.8],
        2,
        None,
    ));
    parts.extend(window_at(
        [PUMP_X, GRADE + 1.6, -front],
        REAR,
        [1.8, 0.8],
        3,
        None,
    ));
    parts.extend(window_at(
        [PUMP_X + PUMP_HX, GRADE + 1.6, 0.0],
        RIGHT,
        [1.6, 0.8],
        2,
        None,
    ));
    parts.push(ball(0.36, [PUMP_X + 1.15, GRADE - 0.05, front - 0.42]));
    parts.extend(tub(0.28, [PUMP_X - 1.75, GRADE - 0.05, front - 0.36]));
    let walls = firm(slab(
        [PUMP_HX * 2.0, PUMP_H, PUMP_D],
        [PUMP_X, GRADE + PUMP_H * 0.5 - 0.05, 0.0],
        Coat::Boards(BUTTER),
    ));
    nest(walls, bind(parts))
}

fn build_tree() -> Generator {
    let reach = LEG_RING + 0.7;
    let end = PUMP_X + PUMP_HX + 0.3;
    let middle = [(end - reach) * 0.5, 0.0];
    let mut root = footing(end + reach, reach * 2.0, middle, CLEARANCE);
    attach(&mut root, tower());
    attach(&mut root, pump_house());
    root
}
