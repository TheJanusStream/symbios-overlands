//! The garage (#972): four decks with rounded corners, white bands over
//! shadow and a green line under each, and at their side the ramp, a spiral
//! that anybody may drive - or walk - from the street to the roof.
//!
//! The ramp winds round a fluted mast with a lit lantern and a sunburst, so
//! that the way up is seen from down the street. Yellow cabs and the day's
//! motor cars stand on the decks; on the roof they stand in the open, which
//! is what a neighbour looks down on.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use bevy::math::{Mat3, Quat, Vec3};

use crate::catalogue::items::fx::light::{Lamp, lit};
use crate::catalogue::items::util::{
    assemble, boss, carried, cuboid_tapered, cuboid_tapered_xz, cushion, cylinder_tapered, drum,
    firm, footing, id_quat, prim, quat_x, quat_y, quat_z, slab, tipped, with_cut, worn,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::{Fp, Fp4, Generator, GeneratorKind};
use crate::seeded_defaults::ThemeArchetype;

use super::coats::Coat;
use super::ornament::{flag, sunburst};

/// The decks: their middle along X, their width and depth, and the radius of
/// the corners away from the ramp.
const MID: f32 = -4.1;
const WIDE: f32 = 9.7;
const DEEP: f32 = 11.6;
const ROUND: f32 = 2.0;
/// The yard the whole stands on, a hand's breadth over the street.
const YARD: f32 = 0.18;
/// The ramp: its middle, its outer and inner radius, its rise in a turn.
const RAMP: [f32; 2] = [4.75, 0.0];
const OUTER: f32 = 4.1;
const INNER: f32 = 0.95;
const TURN: f32 = 3.6;
/// The ramp starts at the front (-Z) and meets a deck after three quarters
/// of a turn, and one more each turn.
const DECKS: [f32; 3] = [0.75 * TURN, 1.75 * TURN, 2.75 * TURN];

pub struct ParkingGarage;

impl CatalogueEntry for ParkingGarage {
    fn slug(&self) -> &'static str {
        "parking_garage"
    }
    fn name(&self) -> &'static str {
        "Parking Garage"
    }
    fn description(&self) -> &'static str {
        "White decks with rounded corners and a spiral ramp to the roof, yellow cabs, a lantern on its mast."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::ModernCity]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::CITY_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 9.0,
            min_spawn_dist: 34.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        let mut parts = vec![firm(slab(
            [17.8, YARD, 12.4],
            [0.0, YARD / 2.0, 0.0],
            Coat::Concrete,
        ))];
        parts.extend(DECKS.iter().flat_map(|&y| deck(y)));
        parts.extend(columns());
        parts.extend(ramp());
        parts.extend(mast());
        parts.extend(kiosk());
        parts.extend(cars());
        parts.push(footing(17.8, 12.4, [0.0, 0.0], 9.0));
        assemble(parts)
    }
}

/// A deck with its floor at `y`, and the band round it: straight along the
/// front, the back and the far end, bent round the two far corners, open to
/// the ramp.
fn deck(y: f32) -> Vec<Generator> {
    const HIGH: f32 = 1.05;
    const THICK: f32 = 0.18;
    const GATE: f32 = 1.9;
    let [far, near] = [MID - WIDE / 2.0, MID + WIDE / 2.0];
    let edge = DEEP / 2.0;
    let up = y + HIGH / 2.0 - 0.28;
    let mut parts = vec![
        firm(slab(
            [WIDE - ROUND - 0.06, 0.26, DEEP - 0.1],
            [MID + ROUND / 2.0 - 0.03, y - 0.13, 0.0],
            Coat::Concrete,
        )),
        firm(slab(
            [ROUND - 0.08, 0.20, DEEP - 2.0 * ROUND],
            [far + ROUND / 2.0 + 0.05, y - 0.12, 0.0],
            Coat::Concrete,
        )),
        firm(slab(
            [THICK, HIGH, DEEP - 2.0 * ROUND],
            [far + THICK / 2.0, up, 0.0],
            Coat::Ivory,
        )),
        slab(
            [THICK, 0.14, DEEP - 2.0 * ROUND],
            [far + THICK / 2.0 - 0.03, up - HIGH / 2.0 - 0.04, 0.0],
            Coat::Bronze,
        ),
    ];
    for side in [-1.0f32, 1.0] {
        let run = WIDE - ROUND;
        let x = near - run / 2.0;
        parts.push(firm(slab(
            [run, HIGH, THICK],
            [x, up, side * (edge - THICK / 2.0)],
            Coat::Ivory,
        )));
        parts.push(slab(
            [run - 0.05, 0.14, THICK],
            [
                x - 0.025,
                up - HIGH / 2.0 - 0.04,
                side * (edge - THICK / 2.0 + 0.03),
            ],
            Coat::Bronze,
        ));
        // The edge to the ramp, on either side of the way through.
        let run = edge - GATE;
        parts.push(firm(slab(
            [THICK, HIGH, run - THICK - 0.02],
            [near - THICK / 2.0, up, side * (GATE + (run - THICK) / 2.0)],
            Coat::Ivory,
        )));
        // Round the corner: a quarter of a hollow drum, and the quarter of
        // floor inside it.
        let from = if side < 0.0 { 0.5 } else { 0.25 };
        let quarter = |radius: f32, high: f32, bore: f32, coat: Coat| {
            with_cut(
                cylinder_tapered(radius, high, 32, 0.0, coat.into()),
                [from, from + 0.25],
                [0.0, 1.0],
                bore,
            )
        };
        let at = |y: f32| [far + ROUND, y, side * (edge - ROUND)];
        let turn = id_quat();
        parts.push(prim(
            quarter(ROUND, HIGH, 1.0 - THICK / ROUND, Coat::Ivory),
            at(up),
            turn,
        ));
        parts.push(prim(
            quarter(ROUND + 0.03, 0.14, 1.0 - THICK / ROUND, Coat::Bronze),
            at(up - HIGH / 2.0 - 0.04),
            turn,
        ));
        parts.push(firm(prim(
            quarter(ROUND - 0.08, 0.20, 0.0, Coat::Concrete),
            at(y - 0.12),
            turn,
        )));
    }
    // Flower boxes on the bands: the green that hangs from an open deck.
    let box_at = |size: [f32; 3], at: [f32; 3]| worn(size, 0.45, at, Coat::Leaf);
    for x in [far + ROUND + 1.0, near - 1.5] {
        parts.push(box_at(
            [2.0, 0.34, 0.36],
            [x, up + HIGH / 2.0 + 0.04, -edge + 0.06],
        ));
        parts.push(box_at(
            [2.0, 0.34, 0.36],
            [x, up + HIGH / 2.0 + 0.04, edge - 0.06],
        ));
    }
    parts.push(box_at(
        [0.36, 0.34, 4.2],
        [far + 0.06, up + HIGH / 2.0 + 0.04, 0.0],
    ));
    // The sill the ramp is left over.
    parts.push(firm(slab(
        [0.8, 0.22, 1.9],
        [near + 0.15, y - 0.09, 0.0],
        Coat::Asphalt,
    )));
    parts
}

/// Round columns from the yard to the highest deck.
fn columns() -> Vec<Generator> {
    let mut parts = Vec::new();
    for x in [-7.4, -4.1, -0.8] {
        for z in [-3.4, 3.4] {
            let high = DECKS[2] - 0.3;
            parts.push(firm(drum(
                0.24,
                high,
                14,
                [x, high / 2.0 + 0.1, z],
                Coat::Ivory,
            )));
        }
    }
    parts
}

/// The ramp, plate by plate, each a wedge of the ring, with a band outside
/// it. A plate is twisted, for on a spiral the way is steeper the nearer the
/// middle; flat plates would meet in teeth.
fn ramp() -> Vec<Generator> {
    const EACH: usize = 18;
    const THICK: f32 = 0.20;
    let count = (2.75 * EACH as f32).ceil() as usize;
    let step = TAU / EACH as f32;
    let climb = TURN / EACH as f32;
    let middle = (OUTER + INNER) / 2.0;
    let slope = |out: f32| (climb / (out * step)).atan();
    let long = |out: f32| out * step / slope(out).cos() * 1.015;
    let mut parts = Vec::with_capacity(2 * count);
    for i in 0..count {
        let turn = -FRAC_PI_2 + (i as f32 + 0.5) * step;
        let y = (i as f32 + 0.5) * climb;
        let (s, c) = turn.sin_cos();
        let inward = Vec3::new(-c, 0.0, -s);
        // Along the way up, at the ramp's outer edge.
        let ahead = Vec3::new(-s, slope(OUTER).tan(), c).normalize();
        // A plate's own Y runs to the middle, where it is narrow.
        let stand = Quat::from_mat3(&Mat3::from_cols(ahead, inward, ahead.cross(inward)));
        let at = |out: f32, up: f32| [RAMP[0] + out * c, up, RAMP[1] + out * s];
        let mut plate = cuboid_tapered_xz(
            [long(OUTER), OUTER - INNER, THICK],
            [1.0 - long(INNER) / long(OUTER), 0.0],
            Coat::Asphalt.into(),
        );
        if let GeneratorKind::Cuboid { common, .. } = &mut plate {
            common.torture.twist = Fp(slope(OUTER) - slope(INNER));
        }
        parts.push(firm(prim(
            plate,
            at(middle, y - THICK / 2.0),
            Fp4(stand.to_array()),
        )));
        // The band outside: open where a deck is met.
        let meets = |deck: &f32| (y - deck).abs() < climb * 1.6;
        if DECKS.iter().any(meets) || i == 0 {
            continue;
        }
        let up = Vec3::new(c, 0.0, s).cross(ahead).normalize();
        let up = if up.y < 0.0 { -up } else { up };
        let stand = Quat::from_mat3(&Mat3::from_cols(ahead, up, ahead.cross(up)));
        parts.push(firm(prim(
            cuboid_tapered([OUTER * step * 1.035, 0.95, 0.13], 0.0, Coat::Ivory.into()),
            at(OUTER, y + 0.22),
            Fp4(stand.to_array()),
        )));
    }
    // The wall it ends at, past the highest deck.
    let (s, c) = (count as f32 * step - FRAC_PI_2).sin_cos();
    parts.push(firm(prim(
        cuboid_tapered([OUTER - INNER + 0.1, 1.0, 0.13], 0.0, Coat::Ivory.into()),
        [
            RAMP[0] + middle * c,
            count as f32 * climb + 0.25,
            RAMP[1] + middle * s,
        ],
        Fp4(Quat::from_rotation_y(-s.atan2(c)).to_array()),
    )));
    parts
}

/// The mast the ramp winds round, its lantern, its flag, and the sunbursts
/// that show the way in.
fn mast() -> Vec<Generator> {
    const TOP: f32 = 14.4;
    let [x, z] = RAMP;
    let ring = |y: f32, r: f32, high: f32, coat: Coat| drum(r, high, 24, [x, y, z], coat);
    let mut parts = vec![
        firm(ring(TOP / 2.0, INNER + 0.05, TOP, Coat::Fluted)),
        ring(TOP - 0.35, INNER + 0.14, 0.16, Coat::Gilt),
        ring(TOP + 0.10, INNER + 0.40, 0.22, Coat::Ivory),
        lit(
            ring(TOP + 0.85, INNER - 0.12, 1.3, Coat::Lamp),
            Lamp::Bulb { over: 5.0 },
        ),
        ring(TOP + 1.60, INNER + 0.30, 0.22, Coat::Ivory),
        ring(TOP + 1.85, INNER - 0.05, 0.30, Coat::Bronze),
        ring(TOP + 2.12, INNER - 0.40, 0.26, Coat::Gilt),
    ];
    for i in 0..8 {
        let (s, c) = (TAU * i as f32 / 8.0).sin_cos();
        let out = INNER - 0.05;
        parts.push(slab(
            [0.09, 1.36, 0.09],
            [x + out * c, TOP + 0.85, z + out * s],
            Coat::Bronze,
        ));
    }
    parts.extend(flag([x, TOP + 2.2, z], 3.0));
    // Over the way in, a sunburst on a white fin.
    let front = -DEEP / 2.0 - 0.02;
    parts.push(firm(slab(
        [2.4, 1.5, 0.20],
        [MID, DECKS[2] + 1.35, front + 0.14],
        Coat::Ivory,
    )));
    parts.push(slab(
        [2.6, 0.14, 0.36],
        [MID, DECKS[2] + 2.15, front + 0.14],
        Coat::Bronze,
    ));
    parts.extend(sunburst(
        1.05,
        11,
        [MID, DECKS[2] + 0.88, front],
        Coat::Bronze,
    ));
    parts
}

/// The attendant's box at the foot of the ramp, and the bar it lifts.
fn kiosk() -> Vec<Generator> {
    let [x, z] = [1.85, -5.2];
    // The bar is up: it stands on its post and leans over the way in.
    let foot = [x + 1.35, 1.05, z + 0.4];
    let (s, c) = 1.05f32.sin_cos();
    vec![
        firm(worn([1.1, 0.95, 1.1], 0.2, [x, 0.57, z], Coat::Bronze)),
        worn([1.0, 0.95, 1.0], 0.2, [x, 1.50, z], Coat::Room),
        worn([1.4, 0.14, 1.4], 0.3, [x, 2.02, z], Coat::Ivory),
        firm(drum(0.10, 1.05, 10, [foot[0], 0.60, foot[2]], Coat::Taxi)),
        tipped(
            slab(
                [0.05, 0.10, 2.6],
                [foot[0], foot[1] + 1.25 * s, foot[2] + 1.25 * c],
                Coat::Red,
            ),
            quat_x(-1.05),
        ),
    ]
}

/// The cars: on the yard, on the decks, and on the roof under the sky.
fn cars() -> Vec<Generator> {
    let mut parts = Vec::new();
    let mut park = |x: f32, floor: f32, z: f32, turn: f32, coat: Coat| {
        parts.extend(car([x, floor, z], turn, coat));
    };
    let [first, second, roof] = DECKS;
    park(-5.7, YARD, 3.0, PI, Coat::Taxi);
    park(-2.5, YARD, 3.0, PI, Coat::Black);
    for (x, coat) in [(-6.2, Coat::Red), (-2.6, Coat::Taxi)] {
        park(x, first, -3.5, 0.0, coat);
    }
    for (x, coat) in [(-5.4, Coat::Cream), (-2.2, Coat::Taxi)] {
        park(x, second, -3.5, 0.0, coat);
    }
    for (x, coat) in [(-7.0, Coat::Taxi), (-4.6, Coat::Blue), (-0.7, Coat::Taxi)] {
        park(x, roof, -3.5, 0.0, coat);
    }
    for (x, coat) in [(-6.0, Coat::Cream), (-3.4, Coat::Red), (-1.0, Coat::Taxi)] {
        park(x, roof, 3.5, PI, coat);
    }
    parts
}

/// A motor car of 1931, its nose to the front: a long bonnet, a cabin of
/// dark glass under its roof, wings over the wheels, two lamps.
fn car(at: [f32; 3], turn: f32, coat: Coat) -> Vec<Generator> {
    let mut parts = vec![
        firm(cushion(
            [0.70, 0.36, 1.95],
            [0.35, 0.45],
            [8, 16],
            [0.0, 0.70, 0.05],
            coat,
        )),
        cushion(
            [0.66, 0.40, 0.92],
            [0.35, 0.4],
            [8, 14],
            [0.0, 1.16, 0.55],
            Coat::Dark,
        ),
        cushion(
            [0.70, 0.14, 0.98],
            [0.6, 0.4],
            [6, 14],
            [0.0, 1.50, 0.55],
            coat,
        ),
    ];
    for z in [-1.25, 1.30] {
        parts.push(tipped(
            drum(0.34, 1.66, 14, [0.0, 0.34, z], Coat::Rubber),
            quat_z(FRAC_PI_2),
        ));
        parts.push(cushion(
            [0.88, 0.17, 0.50],
            [0.8, 0.5],
            [6, 14],
            [0.0, 0.66, z],
            Coat::Black,
        ));
    }
    for x in [-0.48, 0.48] {
        parts.push(boss(
            [0.12, 0.12, 0.09],
            [6, 10],
            [x, 0.86, -1.72],
            Coat::Cream,
        ));
    }
    carried(parts, at, quat_y(turn), 1.0)
}
