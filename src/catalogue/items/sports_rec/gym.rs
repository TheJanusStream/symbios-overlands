//! The sports hall (#972), whose roof is the Wave itself: four ribbons as
//! broad as a room, sky, leaf, yellow and orange, slung between two high
//! side walls, over their tops and down their flanks to the ground. The roof
//! hangs low in the middle and high at both ends; under it the front is all
//! glass, and gymnasts are cut from dark sheet before the panes, so that by
//! night they turn and leap against the light. The back wall is white, with
//! a jumper as high as the hall.

use std::f32::consts::PI;

use crate::catalogue::items::util::{
    attach, bind, bind_walls, boss, firm, footing, id_quat, limb, nest, quat_y, slab, strut, worn,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::cloth::{Sail, cable, fascia, sail};
use super::coats::{BANDS, Coat};
use super::figures::Figure;
use super::kit::{banner, tub};

pub struct Gym;

impl CatalogueEntry for Gym {
    fn slug(&self) -> &'static str {
        "gym"
    }
    fn name(&self) -> &'static str {
        "Gym"
    }
    fn description(&self) -> &'static str {
        "Sports hall whose roof is four broad ribbons of colour, slung from wall to wall and down to the ground."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    /// Leads a settlement of its theme as its landmark (#1783).
    fn leads(&self) -> bool {
        true
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::SportsRec]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::SPORTS_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 9.0,
            min_spawn_dist: 40.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

const FLOOR: f32 = 0.55;
/// Where the ribbons cross the side walls: half their span and how high.
const HALF: f32 = 6.25;
const TOP: f32 = 7.5;
const SAG: f32 = 2.15;
/// The front's plane and the back's.
const FRONT: f32 = -3.75;
const REAR: f32 = 4.05;

/// The underside of the roof over `x`.
fn under(x: f32) -> f32 {
    let t = x / HALF;
    TOP - SAG * (1.0 - t * t)
}

fn build_tree() -> Generator {
    let sole = firm(worn(
        [14.0, 0.62, 10.0],
        0.12,
        [0.0, FLOOR - 0.31, 0.0],
        Coat::Paving,
    ));
    let mut parts = Vec::new();
    // The ribbons, from the front to the back, white between and beside them.
    let wide = 1.72;
    let mut z = FRONT - 0.95;
    let mut lay = |deep: f32, coat: Coat, proud: f32| {
        let middle = z + deep / 2.0;
        z += deep;
        let y = TOP + 0.14 + proud;
        parts.push(firm(sail(
            Sail {
                from: [HALF + 0.15, y, middle],
                to: [-HALF - 0.15, y, middle],
                across: [[0.0, 0.0, 1.0]; 2],
                wide: [deep - 0.012; 2],
                sag: SAG,
                belly: 0.0,
                thick: 0.18,
            },
            coat,
        )));
        // Over the wall's top and down its flank, leaning out to the ground.
        for side in [-1.0, 1.0] {
            let run = [
                [side * (HALF + 0.02), y + 0.02, middle],
                [side * (HALF + 0.52), 0.0, middle],
            ];
            parts.push(sail(
                Sail {
                    from: run[0],
                    to: run[1],
                    across: [[0.0, 0.0, 1.0]; 2],
                    wide: [deep - 0.020; 2],
                    sag: 0.10,
                    belly: 0.0,
                    thick: 0.17 + proud,
                },
                coat,
            ));
        }
    };
    lay(0.62, Coat::White, 0.0);
    for coat in BANDS {
        lay(wide, coat, 0.035);
        lay(0.42, Coat::White, 0.0);
    }

    // The walls under it.
    let mut walls = Vec::new();
    for side in [-1.0, 1.0] {
        let long = REAR - FRONT + 0.4;
        walls.push(firm(slab(
            [0.42, TOP - FLOOR, long],
            [
                side * (HALF - 0.12),
                (TOP + FLOOR) / 2.0,
                (FRONT + REAR) / 2.0,
            ],
            Coat::White,
        )));
    }
    const BAYS: usize = 12;
    let step = (2.0 * HALF - 0.6) / BAYS as f32;
    for i in 0..BAYS {
        let x = HALF - 0.3 - step * (i as f32 + 0.5);
        // As high as the lower of its two corners, and a little more: the
        // white edge of the roof hides the rest.
        let high = under(x.abs().max(step / 2.0) - step / 2.0) + 0.16 - FLOOR;
        walls.push(firm(slab(
            [step + 0.01, high, 0.22 - 0.006 * (i % 2) as f32],
            [x, FLOOR + high / 2.0, REAR],
            Coat::White,
        )));
        parts.push(firm(slab(
            [step - 0.02, high - 0.4, 0.12],
            [x, FLOOR + 0.4 + (high - 0.4) / 2.0, FRONT],
            Coat::Room,
        )));
        // The post at the bay's right hand, and two bars across it.
        let edge = x + step / 2.0;
        if i > 0 {
            let tall = under(edge) + 0.2 - FLOOR;
            walls.push(slab(
                [0.09, tall, 0.26],
                [edge, FLOOR + tall / 2.0, FRONT - 0.02],
                Coat::White,
            ));
        }
        for y in [2.62, 4.25] {
            if y < high - 0.7 {
                walls.push(slab(
                    [step, 0.07, 0.20],
                    [x, FLOOR + y, FRONT - 0.01],
                    Coat::White,
                ));
            }
        }
    }
    walls.push(firm(slab(
        [2.0 * HALF - 0.6, 0.46, 0.32],
        [0.0, FLOOR + 0.21, FRONT],
        Coat::White,
    )));
    parts.extend(bind_walls(walls));
    // The roof's front edge and its back one.
    for (z, thick) in [(FRONT - 0.96, 0.10), (REAR + 0.44, 0.10)] {
        parts.push(fascia(
            [HALF + 0.12, TOP - 0.02, z],
            [-HALF - 0.12, TOP - 0.02, z],
            [0.52, thick],
            SAG,
            Coat::White,
        ));
    }
    // The soffit closes the eave between glass and edge.
    let mut trim = Vec::new();

    // The gymnasts before the panes.
    for (x, y, figure, high) in [
        (4.95, 0.55, Figure::Dancer, 2.55),
        (2.95, 0.55, Figure::Jumper, 1.95),
        (-2.85, 0.55, Figure::Server, 1.95),
        (-4.54, 0.55, Figure::Runner, 2.5),
    ] {
        trim.push(figure.drawn(
            [x, FLOOR + y, FRONT - 0.165],
            id_quat(),
            high,
            [Coat::Night, Coat::Night],
        ));
    }
    // The way in: a white frame with a vault of clear sheet on two masts.
    let door = FRONT - 0.10;
    trim.push(slab(
        [2.5, 2.52, 0.20],
        [0.0, FLOOR + 1.25, door],
        Coat::White,
    ));
    for x in [-0.56, 0.56] {
        trim.push(slab(
            [1.04, 2.24, 0.20],
            [x, FLOOR + 1.14, door - 0.03],
            Coat::Room,
        ));
        trim.push(strut(
            [x * 0.28, FLOOR + 0.75, door - 0.20],
            [x * 0.28, FLOOR + 1.45, door - 0.20],
            0.02,
            8,
            Coat::Silver.into(),
        ));
        for y in [0.78, 1.42] {
            trim.push(strut(
                [x * 0.28, FLOOR + y, door - 0.20],
                [x * 0.28, FLOOR + y, door - 0.10],
                0.015,
                6,
                Coat::Silver.into(),
            ));
        }
    }
    for i in 0..3 {
        let x = 1.05 - 1.05 * i as f32;
        parts.push(sail(
            Sail {
                from: [x, FLOOR + 2.60, FRONT - 0.05],
                to: [x * 1.15, FLOOR + 2.86, FRONT - 1.55],
                across: [[1.0, 0.0, 0.0]; 2],
                wide: [0.96, 1.12],
                sag: 0.12,
                belly: 0.0,
                thick: 0.03,
            },
            [Coat::Sky, Coat::White, Coat::Yellow][i],
        ));
    }
    for x in [-1.78, 1.78] {
        let head = [x, FLOOR + 2.88, FRONT - 1.56];
        trim.push(strut(
            [x, 0.1, FRONT - 1.62],
            head,
            0.045,
            10,
            Coat::White.into(),
        ));
        trim.push(boss([0.07; 3], [8, 12], head, Coat::White));
        trim.push(cable(head, [x * 1.12, FLOOR + 4.4, FRONT - 0.1], 0.014));
    }
    trim.push(limb(
        &[
            [-1.78, FLOOR + 2.88, FRONT - 1.56, 0.035],
            [1.78, FLOOR + 2.88, FRONT - 1.56, 0.035],
        ],
        [8, 2],
        Coat::White,
    ));

    // The back: a jumper as high as the hall, his ball the sun.
    trim.push(Figure::Jumper.drawn(
        [-1.6, FLOOR + 0.35, REAR + 0.118],
        quat_y(PI),
        3.55,
        [Coat::Deep, Coat::Orange],
    ));
    trim.push(Figure::Swimmer.drawn(
        [3.55, FLOOR + 0.55, REAR + 0.118],
        quat_y(PI),
        2.7,
        [Coat::Deep, Coat::Sky],
    ));
    trim.push(slab(
        [0.98, 2.1, 0.20],
        [-4.75, FLOOR + 1.03, REAR + 0.05],
        Coat::Deep,
    ));
    trim.push(slab(
        [1.12, 2.2, 0.16],
        [-4.75, FLOOR + 1.08, REAR + 0.05],
        Coat::Yellow,
    ));

    for (x, coats) in [
        (5.9, [Coat::Leaf, Coat::White]),
        (-5.9, [Coat::Orange, Coat::White]),
    ] {
        parts.extend(banner([x, FLOOR - 0.05, -4.62], 5.2, [0.62, 2.4], &coats));
    }
    parts.extend(tub([1.95, FLOOR - 0.02, -4.25], 0.36, 6));
    parts.extend(tub([-1.95, FLOOR - 0.02, -4.25], 0.36, 9));
    parts.push(firm(worn(
        [3.6, 0.50, 0.60],
        0.06,
        [0.0, 0.03, -5.12],
        Coat::Paving,
    )));
    parts.extend(bind(trim));
    let mut root = nest(sole, parts);
    attach(&mut root, footing(13.4, 9.5, [0.0, 0.0], 9.0));
    root
}
