//! The owner's place of honour (#972): the winners' steps, and on the highest
//! a target of four rings in the festival's colours with the room owner's
//! portrait in the middle. Over it a jumper is up in the air with the ball,
//! and a flower of lamps on a bowed arm shines on the face from dusk. From
//! behind one sees a dancer in the same rings.

use std::f32::consts::PI;

use crate::catalogue::items::fx::light::Lamp;
use crate::catalogue::items::util::{
    attach, bind, carried, disc, firm, footing, hoop, id_quat, limb, nest, pfp_panel, quat_mul,
    quat_x, quat_y, slab, strut, tipped, upright, worn,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::coats::{BANDS, Coat};
use super::figures::Figure;
use super::kit::{flower, tub};

/// The portrait's side, and its middle's height.
const PANEL: f32 = 2.0;
const PANEL_Y: f32 = 3.42;

pub struct SportsRecMonument;

impl CatalogueEntry for SportsRecMonument {
    fn slug(&self) -> &'static str {
        "sports_rec_monument"
    }
    fn name(&self) -> &'static str {
        "Owner Scoreboard"
    }
    fn description(&self) -> &'static str {
        "The room owner's portrait in four rings of colour on the winners' steps, a jumper in the air over it."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Monument
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::SportsRec]
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 2.8,
            min_spawn_dist: 8.0,
        }
    }
    fn build(&self, local_did: &str) -> Generator {
        build_tree(local_did)
    }
}

const FLOOR: f32 = 0.42;

fn build_tree(did: &str) -> Generator {
    let sole = firm(worn(
        [4.7, 0.62, 2.1],
        0.08,
        [0.0, FLOOR - 0.31, 0.0],
        Coat::Paving,
    ));
    let mut parts = vec![
        // The winners' steps.
        firm(worn(
            [1.50, 1.12, 1.30],
            0.05,
            [0.0, FLOOR + 0.54, 0.08],
            Coat::White,
        )),
        firm(worn(
            [1.36, 0.78, 1.22],
            0.05,
            [1.40, FLOOR + 0.37, 0.08],
            Coat::White,
        )),
        firm(worn(
            [1.36, 0.56, 1.22],
            0.05,
            [-1.40, FLOOR + 0.26, 0.08],
            Coat::White,
        )),
        // The face of the target, dark behind the portrait.
        disc(1.60, 0.22, 48, [0.0, PANEL_Y, 0.10], Coat::Night),
        slab(
            [PANEL + 0.10, PANEL + 0.10, 0.10],
            [0.0, PANEL_Y, -0.045],
            Coat::Night,
        ),
        pfp_panel(did, PANEL, [0.0, PANEL_Y, -0.125]),
    ];
    // Its rings, each a little before the next.
    for (i, coat) in BANDS.into_iter().enumerate() {
        let r = 1.98 - 0.115 * i as f32;
        parts.push(tipped(
            hoop(
                [r, 0.064],
                [10, 56],
                [0.0, PANEL_Y, 0.06 + 0.014 * i as f32],
                coat,
            ),
            upright(),
        ));
    }
    let mut trim = Vec::new();
    // Bands on the steps' faces, front and back, in the order one wins.
    for (x, wide, top, coat) in [
        (0.0, 1.40, 1.10, Coat::Yellow),
        (1.40, 1.24, 0.76, Coat::Sky),
        (-1.40, 1.24, 0.54, Coat::Orange),
    ] {
        for out in [-0.555, 0.715] {
            trim.push(slab([wide, 0.17, 0.05], [x, FLOOR + top - 0.17, out], coat));
        }
    }
    // Two struts carry the target from the highest step.
    for side in [-1.0, 1.0] {
        trim.push(strut(
            [side * 0.52, FLOOR + 1.02, 0.30],
            [side * 1.12, PANEL_Y - 1.38, 0.14],
            0.075,
            12,
            Coat::White.into(),
        ));
    }
    // The back: a dancer in the rings.
    trim.push(Figure::Dancer.drawn(
        [0.0, PANEL_Y - 1.22, 0.216],
        quat_y(PI),
        2.35,
        [Coat::White, Coat::Yellow],
    ));
    // A jumper over it all.
    parts.extend(carried(
        Figure::Jumper.modelled(1.62, [Coat::White, Coat::Orange]),
        [0.02, PANEL_Y + 1.93, 0.10],
        id_quat(),
        1.0,
    ));
    trim.push(limb(
        &[
            [0.62, PANEL_Y + 1.78, 0.10, 0.045],
            [0.57, PANEL_Y + 2.0, 0.10, 0.050],
            [0.59, PANEL_Y + 2.04, 0.10, 0.050],
        ],
        [8, 2],
        Coat::White,
    ));
    // The lamps, on an arm bowed out over the steps from behind the rings.
    let head = [0.0, PANEL_Y + 2.12, -1.72];
    for side in [-1.0, 1.0] {
        trim.push(limb(
            &[
                [side * 1.30, PANEL_Y + 1.42, 0.12, 0.045],
                [side * 1.18, PANEL_Y + 1.95, -0.45, 0.040],
                [side * 0.70, PANEL_Y + 2.20, -1.25, 0.034],
                [side * 0.24, head[1] + 0.05, head[2] + 0.06, 0.030],
            ],
            [8, 4],
            Coat::White,
        ));
    }
    let light = Lamp::Flood {
        over: head[1],
        aim: [0.0, -2.1, 1.6],
    };
    // It looks back down at the face.
    let turn = quat_mul(quat_y(PI), quat_x(-0.92));
    parts.extend(flower(0.36, head, turn, Some(light)));
    for (x, z, salt) in [(1.98, -0.80, 2), (-1.98, -0.80, 9)] {
        parts.extend(tub([x, FLOOR - 0.02, z], 0.24, salt));
    }
    parts.extend(bind(trim));
    let mut root = nest(sole, parts);
    attach(&mut root, footing(4.4, 1.8, [0.0, 0.0], 2.8));
    root
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalogue::items::util::assert_owner_panel;

    #[test]
    fn carries_exactly_one_square_owner_panel() {
        assert_owner_panel(&SportsRecMonument, "did:plc:test");
    }
}
