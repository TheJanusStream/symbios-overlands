//! Container crane quay - an Industrial-Park secondary that leads a port
//! works, built at the water. A red portal crane stands on its rails over the
//! quay's edge on -Z, white where its boom runs out over the water, a blue
//! container on its ropes; behind it the boxes of a voyage stand stacked in
//! the paints of the works, and a glass-roofed dock office keeps the books.
//! Bollards, tyres and a striped edge line the water.
//!
//! Primitive-built in one flat ground-relative frame. The deck, the crane,
//! the stack and the office each hang off the footing as one sub-assembly, so
//! a ruined quay knocks each as a whole. The office is the street's own low
//! building (`street_low.cga`), at its smallest fit.

use std::f32::consts::FRAC_PI_2;

use crate::catalogue::items::fx::light::{Lamp, lit_at};
use crate::catalogue::items::street::StreetFit;
use crate::catalogue::items::util::{
    attach, bind, boss, cushion, cut_round, firm, footing, hoop, limb, nest, plus, quat_y, slab,
    tipped, upright,
};
use crate::catalogue::{CatalogueEntry, Footprint, SitePreference, StructureRole};
use crate::pds::{Fp3, Generator};
use crate::seeded_defaults::ThemeArchetype;

use super::coats::{BLUE, Coat, GREEN, RED, YELLOW};
use super::fittings::{Picture, bracket, collar, hazard, ladder, plate, rail, rod};
use super::shipping_containers::{SIZE, container};

/// Top of the quay deck.
const DECK_TOP: f32 = 1.0;
/// Half the deck's width (X); its front edge (the water) and back (Z).
const DECK_HX: f32 = 14.0;
const DECK_FRONT: f32 = -11.0;
const DECK_BACK: f32 = 10.6;
/// The crane's legs stand at +-`LEG_X` on the sea and land rails.
const LEG_X: f32 = 4.5;
const SEA_RAIL: f32 = -8.0;
const LAND_RAIL: f32 = 1.0;
/// Top of the rails, which the crane's bogies ride.
const RAIL_TOP: f32 = DECK_TOP + 0.14;
/// Underside of the portal girders the legs carry, and of the boom.
const PORTAL_Y: f32 = 13.8;
const BOOM_Y: f32 = 15.0;
/// How far the boom runs out over the water, and back over the land.
const BOOM_TIP: f32 = -18.0;
const BOOM_TAIL: f32 = 7.0;
/// Half the gap between the boom's two box girders, centre to centre.
const BOOM_HX: f32 = 1.3;
/// The A-frame's apex above the portal.
const APEX: [f32; 3] = [0.0, 23.0, -3.5];
/// Spacing circle the settlement keeps round the quay.
const CLEARANCE: f32 = 15.0;

pub struct ContainerCraneQuay;

impl CatalogueEntry for ContainerCraneQuay {
    fn slug(&self) -> &'static str {
        "container_crane_quay"
    }
    fn name(&self) -> &'static str {
        "Container Crane Quay"
    }
    fn description(&self) -> &'static str {
        "A red crane over the water with a blue box on its ropes, painted containers and a glass-roofed dock office."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    /// Leads a settlement of its theme as its landmark (#1783).
    fn leads(&self) -> bool {
        true
    }
    /// A quay is built at the water, its boom over it.
    fn site(&self) -> SitePreference {
        SitePreference::Shore
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::IndustrialPark]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::INDUSTRIAL_BAND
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

/// The quay deck: setts behind a white cap along the water, its face striped,
/// tyres hung on it, bollards, and the crane's rails.
fn deck() -> Generator {
    let depth = DECK_BACK - DECK_FRONT;
    let mid_z = (DECK_BACK + DECK_FRONT) * 0.5;
    let mut parts = vec![
        firm(slab(
            [DECK_HX * 2.0 + 0.4, 0.3, 0.7],
            [0.0, DECK_TOP, DECK_FRONT + 0.15],
            Coat::White,
        )),
        slab(
            [DECK_HX * 2.0 - 0.3, 0.06, depth - 0.7],
            [0.0, DECK_TOP + 0.01, mid_z + 0.32],
            Coat::Setts,
        ),
    ];
    for i in 0..7 {
        let x = -12.0 + i as f32 * 4.0;
        if i < 6 {
            let at = [x + 2.0, DECK_TOP - 0.36, DECK_FRONT - 0.012];
            parts.push(hazard([2.4, 0.32], at, 0.0));
        }
        let tyre = [x, 0.50, DECK_FRONT - 0.10];
        parts.push(tipped(
            hoop([0.38, 0.15], [7, 16], tyre, Coat::Rubber),
            upright(),
        ));
        parts.push(rod(
            [x, 0.86, DECK_FRONT - 0.08],
            [x, DECK_TOP + 0.1, DECK_FRONT - 0.18],
            0.03,
            Coat::Steel,
        ));
    }
    // Bollards, red on their heads, a pace back from the edge.
    for i in 0..6 {
        let x = -12.5 + i as f32 * 5.0;
        let at = [x, DECK_TOP, DECK_FRONT + 1.2];
        let shaft = [
            (0.0, 0.0),
            (0.32, 0.0),
            (0.32, 0.10),
            (0.19, 0.18),
            (0.18, 0.48),
            (0.0, 0.5),
        ];
        parts.push(firm(cut_round(&shaft, 16, at, Coat::Steel)));
        let ring = |y: f32, r: f32| [x, DECK_TOP + y, at[2], r];
        for ends in [
            [ring(0.45, 0.20), ring(0.55, 0.33)],
            [ring(0.55, 0.33), ring(0.70, 0.22)],
        ] {
            parts.push(limb(&ends, [16, 2], Coat::Red));
        }
    }
    for z in [SEA_RAIL, LAND_RAIL] {
        parts.push(firm(slab(
            [DECK_HX * 2.0 - 0.4, 0.16, 0.14],
            [0.0, RAIL_TOP - 0.08, z],
            Coat::Bright,
        )));
        for side in [-0.75, 0.75] {
            let at = [0.0, DECK_TOP + 0.045, z + side];
            parts.push(slab([DECK_HX * 2.0 - 0.5, 0.02, 0.12], at, Coat::Yellow));
        }
    }
    let body = firm(slab(
        [DECK_HX * 2.0, DECK_TOP, depth],
        [0.0, DECK_TOP * 0.5, mid_z],
        Coat::Concrete,
    ));
    nest(body, bind(parts))
}

/// The portal crane, rooted on its first bogie.
fn crane() -> Generator {
    let bogie_y = RAIL_TOP + 0.33;
    let mut parts = Vec::new();
    let gauge = LAND_RAIL - SEA_RAIL;
    let mid_z = (LAND_RAIL + SEA_RAIL) * 0.5;
    for z in [SEA_RAIL, LAND_RAIL] {
        for x in [-LEG_X, LEG_X] {
            parts.push(firm(slab(
                [2.6, 0.55, 0.8],
                [x, bogie_y + 0.05, z],
                Coat::Steel,
            )));
            for end in [-1.32, 1.32] {
                parts.push(slab(
                    [0.10, 0.40, 0.70],
                    [x + end, bogie_y + 0.05, z],
                    Coat::Yellow,
                ));
            }
            for dx in [-0.8_f32, 0.8] {
                for dz in [-0.42_f32, 0.42] {
                    let hub = [x + dx, bogie_y - 0.1, z + dz];
                    parts.push(collar(hub, [0.0, 0.0, 1.0], [0.32, 0.10], Coat::Bright));
                }
            }
            // A leg, on a white foot with a blue line.
            let foot = bogie_y + 0.3;
            let high = PORTAL_Y + 0.2 - foot;
            parts.push(firm(slab(
                [0.86, high, 0.86],
                [x, foot + high / 2.0, z],
                Coat::Red,
            )));
            parts.push(slab([0.96, 1.5, 0.96], [x, foot + 0.75, z], Coat::White));
            parts.push(slab([0.98, 0.24, 0.98], [x, foot + 1.18, z], Coat::Blue));
        }
    }
    for x in [-LEG_X, LEG_X] {
        // The portal's girders, the ties half way up, a cross of rods between.
        parts.push(firm(slab(
            [1.0, 1.2, gauge + 1.4],
            [x, PORTAL_Y + 0.6, mid_z],
            Coat::Red,
        )));
        parts.push(firm(slab(
            [0.6, 0.6, gauge - 0.4],
            [x, 7.0, mid_z],
            Coat::Red,
        )));
        parts.push(slab(
            [0.64, 0.16, gauge - 0.8],
            [x, 7.06, mid_z],
            Coat::White,
        ));
        for (a, b) in [(SEA_RAIL, LAND_RAIL), (LAND_RAIL, SEA_RAIL)] {
            let lean = 0.3 * (b - a).signum();
            let from = [x, 7.3, a + lean];
            parts.push(rod(from, [x, PORTAL_Y + 0.1, b - lean], 0.13, Coat::Red));
        }
    }
    for z in [SEA_RAIL, LAND_RAIL] {
        let at = [0.0, BOOM_Y - 0.45, z];
        parts.push(firm(slab([LEG_X * 2.0 - 0.6, 1.0, 0.8], at, Coat::Red)));
    }
    // The boom: two girders, red over the quay and white over the water, with
    // a striped tip that says where they end.
    let boom_cy = BOOM_Y + 0.8;
    for x in [-BOOM_HX, BOOM_HX] {
        for (from, to, coat) in [
            (BOOM_TIP, BOOM_TIP + 1.6, Coat::Red),
            (BOOM_TIP + 1.6, BOOM_TIP + 3.2, Coat::White),
            (BOOM_TIP + 3.2, BOOM_TIP + 4.8, Coat::Red),
            (BOOM_TIP + 4.8, SEA_RAIL - 0.8, Coat::White),
            (SEA_RAIL - 0.8, BOOM_TAIL, Coat::Red),
        ] {
            let size = [0.7, 1.6, to - from];
            parts.push(firm(slab(size, [x, boom_cy, (from + to) * 0.5], coat)));
        }
        // A walk with its rail along the outer side.
        let out = x + x.signum() * 0.72;
        parts.push(slab(
            [0.75, 0.07, 22.0],
            [out, BOOM_Y + 0.32, -5.6],
            Coat::Steel,
        ));
        let hand = out + x.signum() * 0.33;
        let line = [[hand, BOOM_Y + 0.35, -16.5], [hand, BOOM_Y + 0.35, 5.3]];
        parts.extend(rail(&line, Coat::Yellow));
    }
    let mut z = BOOM_TIP + 2.0;
    while z < BOOM_TAIL - 1.0 {
        let at = [0.0, BOOM_Y + 1.4, z];
        parts.push(slab([BOOM_HX * 2.0 - 0.6, 0.3, 0.3], at, Coat::Red));
        z += 3.5;
    }
    let tip = [0.0, boom_cy, BOOM_TIP + 0.1];
    parts.push(firm(slab([3.4, 1.5, 0.7], tip, Coat::White)));
    for side in [-0.75, 0.75] {
        let at = plus(tip, [side, 0.0, -0.45]);
        parts.push(collar(at, [1.0, 0.0, 0.0], [0.62, 0.26], Coat::Bright));
        parts.push(collar(at, [1.0, 0.0, 0.0], [0.22, 0.34], Coat::Red));
    }
    // The A-frame over the portal, its apex beam and warning light, and the
    // stays that hold the boom out.
    let [_, ay, az] = APEX;
    parts.push(firm(slab(
        [BOOM_HX * 2.0 + 1.0, 0.8, 0.8],
        APEX,
        Coat::White,
    )));
    for s in [-1.0_f32, 1.0] {
        for z in [SEA_RAIL, LAND_RAIL] {
            let from = [s * LEG_X, PORTAL_Y + 1.1, z];
            parts.push(rod(from, [s * (BOOM_HX + 0.2), ay, az], 0.27, Coat::Red));
        }
        for end in [BOOM_TIP + 1.0, BOOM_TIP + 9.0, BOOM_TAIL - 0.6] {
            let to = [s * BOOM_HX, BOOM_Y + 1.55, end];
            parts.push(rod([s * BOOM_HX, ay, az], to, 0.09, Coat::Steel));
        }
        let sheave = [s * BOOM_HX, ay + 0.1, az];
        parts.push(collar(sheave, [1.0, 0.0, 0.0], [0.62, 0.30], Coat::Yellow));
    }
    parts.push(collar(
        [0.0, ay + 0.45, az],
        [0.0, 1.0, 0.0],
        [0.20, 0.2],
        Coat::Steel,
    ));
    parts.push(boss(
        [0.22, 0.26, 0.22],
        [8, 12],
        [0.0, ay + 0.65, az],
        Coat::Hot,
    ));
    // The machinery's house on the boom's tail, white under a round roof, and
    // the picture of the works on both its sides.
    let house = [0.0, BOOM_Y + 1.6, BOOM_TAIL - 3.0];
    parts.push(firm(slab(
        [2.2, 2.4, 5.0],
        plus(house, [0.0, 1.15, 0.0]),
        Coat::White,
    )));
    parts.push(cushion(
        [1.18, 0.62, 2.58],
        [0.9, 0.25],
        [10, 24],
        plus(house, [0.0, 2.34, 0.0]),
        Coat::Zinc,
    ));
    parts.push(slab(
        [2.24, 0.26, 5.04],
        plus(house, [0.0, 0.40, 0.0]),
        Coat::Blue,
    ));
    for s in [-1.0, 1.0] {
        let at = plus(house, [s * 1.10, 1.45, 0.0]);
        parts.extend(plate(Picture::Gear, 0.72, at, quat_y(-s * FRAC_PI_2)));
    }
    for z in [-15.0, -5.0] {
        for x in [-BOOM_HX, BOOM_HX] {
            let flood = slab([0.5, 0.14, 0.5], [x, BOOM_Y - 0.05, z], Coat::Lamp);
            // One light for each pair across the boom, between them (#1923).
            parts.push(if x < 0.0 {
                lit_at(
                    flood,
                    Lamp::Flood {
                        over: BOOM_Y,
                        aim: [0.0, -1.0, 0.0],
                    },
                    [0.0, BOOM_Y - 0.13, z],
                )
            } else {
                flood
            });
        }
    }
    // The way up: along a leg, landing by landing, to the boom.
    let leg = LEG_X + 0.62;
    let across = [0.0, 0.0, 1.0];
    parts.extend(ladder(
        [leg, 2.0, LAND_RAIL],
        [leg, 15.4, LAND_RAIL],
        across,
        Coat::Yellow,
    ));
    for y in [5.6, 10.2, 14.4] {
        parts.push(slab(
            [1.0, 0.07, 1.5],
            [LEG_X + 0.85, y, LAND_RAIL],
            Coat::Steel,
        ));
        let out = LEG_X + 1.32;
        let line = [[out, y, LAND_RAIL - 0.72], [out, y, LAND_RAIL + 0.72]];
        parts.extend(rail(&line, Coat::Yellow));
    }

    // The trolley between the girders, the driver's cab slung under it, round
    // and green, and the ropes down to a spreader with a box over the water.
    let trolley_z = -11.5;
    let trolley = [0.0, BOOM_Y - 0.4, trolley_z];
    parts.push(firm(slab(
        [BOOM_HX * 2.0 - 0.6, 1.0, 3.0],
        trolley,
        Coat::Yellow,
    )));
    for z in [-0.8, 0.5] {
        let at = plus(trolley, [0.0, 0.55, z]);
        parts.push(collar(at, [1.0, 0.0, 0.0], [0.42, 1.5], Coat::Bright));
    }
    let cab = [0.0, BOOM_Y - 1.75, trolley_z + 1.1];
    parts.push(firm(cushion(
        [0.95, 1.0, 0.95],
        [0.4, 0.45],
        [10, 26],
        cab,
        Coat::White,
    )));
    parts.push(cushion(
        [0.98, 0.48, 0.98],
        [0.25, 0.45],
        [8, 26],
        plus(cab, [0.0, 0.10, 0.0]),
        Coat::Pane,
    ));
    let spreader_y = 9.5;
    for x in [-0.6_f32, 0.6] {
        for dz in [-1.0_f32, -0.3] {
            let foot = [x * 2.6, spreader_y + 0.10, trolley_z + dz];
            parts.push(rod(
                foot,
                [x, BOOM_Y - 0.80, trolley_z + dz],
                0.04,
                Coat::Steel,
            ));
        }
    }
    let load_z = trolley_z - 0.65;
    parts.push(firm(slab(
        [SIZE[0] - 0.2, 0.30, 1.0],
        [0.0, spreader_y, load_z],
        Coat::Yellow,
    )));
    for x in [-1.0, 1.0] {
        let at = [x * (SIZE[0] / 2.0 - 0.24), spreader_y - 0.03, load_z];
        parts.push(slab([0.30, 0.34, SIZE[2] - 0.1], at, Coat::Yellow));
    }
    let hung = [0.0, spreader_y - 0.19 - SIZE[1], load_z];
    parts.extend(container(hung, 0.0, (BLUE, Coat::Blue), Picture::Drop));

    let root = parts.remove(0);
    nest(root, bind(parts))
}

/// The boxes of a voyage behind the crane: three rows, three high at most.
fn stack() -> Generator {
    let [long, high, wide] = SIZE;
    let x0 = LEG_X + 1.9 + long / 2.0;
    let z0 = LAND_RAIL + 1.6 + wide / 2.0;
    let paints = [
        (RED, Coat::Red),
        (YELLOW, Coat::Yellow),
        (GREEN, Coat::Green),
        (BLUE, Coat::Blue),
        ([0.80, 0.78, 0.68], Coat::White),
    ];
    let rows: [&[(usize, Picture)]; 3] = [
        &[(0, Picture::Flame)],
        &[(3, Picture::Drop), (4, Picture::Gear)],
        &[(2, Picture::Hand), (1, Picture::Gear), (0, Picture::Flame)],
    ];
    let mut boxes = Vec::new();
    for (r, row) in rows.into_iter().enumerate() {
        for (k, (paint, wears)) in row.iter().enumerate() {
            let sole = [
                x0 + [0.0, 0.10, -0.12][(r + k) % 3],
                DECK_TOP + 0.04 + k as f32 * high,
                z0 + r as f32 * (wide + 0.20),
            ];
            boxes.extend(container(sole, 0.0, paints[*paint], *wears));
        }
    }
    let root = boxes.remove(0);
    nest(root, bind(boxes))
}

/// The dock office on the deck, and the lamp on a bracket at its door.
fn office() -> [Generator; 2] {
    let fit = StreetFit {
        frontage: 8,
        depth: 6,
        storeys: 1,
        trade: true,
    };
    let mut house = Generator::from_kind(super::street_low::SPEC.grammar(fit));
    house.transform.translation = Fp3([-13.4, DECK_TOP + 0.04, 3.4]);
    let at = [-13.0, DECK_TOP + 3.4, 3.4];
    let mut lamp = bracket(at, 0.0, 0.9, Some(Lamp::Bulb { over: 3.2 }));
    let arm = lamp.remove(0);
    [house, nest(arm, lamp)]
}

fn build_tree() -> Generator {
    let mut root = footing(
        DECK_HX * 2.0,
        DECK_BACK - DECK_FRONT,
        [0.0, (DECK_BACK + DECK_FRONT) * 0.5],
        CLEARANCE,
    );
    for part in [deck(), crane(), stack()].into_iter().chain(office()) {
        attach(&mut root, part);
    }
    root
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A landmark's record stays well inside the 100 KiB budget.
    #[test]
    fn stays_well_inside_the_record_budget() {
        let bytes = serde_json::to_vec(&ContainerCraneQuay.build(""))
            .expect("a built entry serialises")
            .len();
        assert!(
            bytes < 60_000,
            "container_crane_quay serialises to {bytes} B"
        );
    }
}
