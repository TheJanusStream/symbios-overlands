//! Owner Herm - the AncientClassical identity monument (#975). The porch of
//! the maidens, for one person: two painted women bear a frieze and a gable,
//! and between them, where the god's picture would be, hangs the room
//! owner's portrait in a frame of gold and blue.
//!
//! See [`civic::monument`](crate::catalogue::items::civic::monument) for the
//! rules this family shares - square panel, blank-legible frame, backing plate.

use std::f32::consts::PI;

use crate::catalogue::items::fx::light::Lamp;
use crate::catalogue::items::util::{
    attach, firm, footing, id_quat, nest, pfp_panel, quat_y, slab, worn,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::coats::Coat;
use super::figures::{Goddess, Holds};
use super::fx;
use super::garden::{dove, garland, tripod, wreath};
use super::order::{Entablature, Gable, steps};
use super::relief::{Band, Relief};
use crate::catalogue::items::util::bind;

pub struct AncientMonument;

impl CatalogueEntry for AncientMonument {
    fn slug(&self) -> &'static str {
        "ancient_monument"
    }
    fn name(&self) -> &'static str {
        "Owner Herm"
    }
    fn description(&self) -> &'static str {
        "Two painted maidens carry a gable over the owner's portrait in its gold frame, a tripod of fire at each side."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Monument
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::AncientClassical]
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

/// The portrait's side and its middle's height.
const PANEL: f32 = 1.7;
const PANEL_Y: f32 = 3.10;
/// The top of the steps, of the pedestal, and the maidens' size.
const STEPS: f32 = 0.60;
const DADO: f32 = 1.42;
const SIZE: f32 = 1.44;
/// Where the maidens stand.
const ASIDE: f32 = 1.42;
const FORE: f32 = -0.46;
/// The foot of the beam.
const BEAM: f32 = DADO + 0.10 + 1.90 * SIZE;

/// The pedestal: marble, a gold key on blue round it, a garland in front.
fn pedestal() -> Vec<Generator> {
    let mut parts = vec![
        firm(slab(
            [3.56, DADO - STEPS + 0.05, 1.62],
            [0.0, (DADO + STEPS) / 2.0 - 0.02, 0.0],
            Coat::Marble,
        )),
        firm(worn(
            [3.74, 0.16, 1.80],
            0.03,
            [0.0, STEPS + 0.06, 0.0],
            Coat::Marble,
        )),
        slab([3.64, 0.05, 1.70], [0.0, STEPS + 0.16, 0.0], Coat::Red),
        firm(worn(
            [3.78, 0.14, 1.84],
            0.03,
            [0.0, DADO + 0.03, 0.0],
            Coat::Marble,
        )),
    ];
    parts.push(Band::Meander(Coat::Gold, Coat::Blue).round_box(
        [3.58, 1.64],
        [0.20, 0.07],
        0.0,
        [0.0, DADO - 0.16, 0.0],
    ));
    for x in [-1.15, 0.0, 1.15] {
        parts.extend(garland(
            [x - 0.50, DADO - 0.33, -0.86],
            [x + 0.50, DADO - 0.33, -0.86],
            0.19,
            0.045,
        ));
    }
    parts
}

/// The wall that carries the portrait: dark behind it, a gold frame with
/// blue round it, red to the wall's edge; behind, a wreath on red.
fn portrait(did: &str) -> Vec<Generator> {
    let face = 0.02;
    let mut parts = vec![
        firm(slab(
            [2.36, BEAM - DADO + 0.02, 0.34],
            [0.0, (BEAM + DADO) / 2.0, face + 0.19],
            Coat::RedWall,
        )),
        slab(
            [PANEL + 0.06, PANEL + 0.06, 0.06],
            [0.0, PANEL_Y, face - 0.015],
            Coat::Dark,
        ),
        pfp_panel(did, PANEL, [0.0, PANEL_Y, face - 0.07]),
    ];
    let half = PANEL / 2.0;
    let mut frame = Relief::new(1.0);
    for (at, wide, deep, coat) in [
        (half + 0.035, 0.07, 0.17, Coat::Gold),
        (half + 0.118, 0.093, 0.13, Coat::Blue),
        (half + 0.192, 0.05, 0.15, Coat::Gold),
    ] {
        for e in [-1.0, 1.0] {
            frame = frame
                .bar(
                    coat,
                    [e * at, 0.0, -deep / 2.0],
                    [wide, 2.0 * at - wide, deep],
                    0.0,
                )
                .bar(
                    coat,
                    [0.0, e * at, -deep / 2.0 - 0.004],
                    [2.0 * at + wide, wide, deep],
                    0.0,
                );
        }
    }
    // A gold flower at each corner.
    for x in [-1.0, 1.0] {
        for y in [-1.0, 1.0] {
            let at = [x * (half + 0.115), y * (half + 0.115), -0.137];
            frame = frame.oval(Coat::Gold, at, [0.095, 0.095], 0.05, 0.0).oval(
                Coat::Red,
                [at[0], at[1], -0.155],
                [0.045, 0.045],
                0.05,
                0.0,
            );
        }
    }
    parts.push(frame.at([0.0, PANEL_Y, face], id_quat()));
    // The back: a wreath and a swag on the red.
    let back = face + 0.36;
    parts.extend(wreath([0.0, PANEL_Y + 0.10, back + 0.05], 0.52, quat_y(PI)));
    parts.extend(garland(
        [0.95, BEAM - 0.25, back + 0.05],
        [-0.95, BEAM - 0.25, back + 0.05],
        0.22,
        0.06,
    ));
    parts
}

/// The owl of the city in the gable, a sprig of olive beside it.
fn owl() -> Relief {
    let mut owl = Relief::new(1.0)
        .oval(Coat::Gold, [0.0, -0.05, 0.0], [0.155, 0.205], 0.10, 0.0)
        .oval(Coat::Cream, [0.0, -0.07, -0.02], [0.095, 0.150], 0.10, 0.0)
        .oval(Coat::Gold, [0.0, 0.16, -0.015], [0.165, 0.135], 0.12, 0.0)
        .oval(Coat::Ochre, [0.0, 0.115, -0.05], [0.022, 0.045], 0.10, 0.0);
    for e in [-1.0, 1.0] {
        owl = owl
            .oval(
                Coat::Cream,
                [e * 0.073, 0.165, -0.03],
                [0.070, 0.070],
                0.11,
                0.0,
            )
            .oval(
                Coat::Black,
                [e * 0.068, 0.165, -0.04],
                [0.034, 0.034],
                0.11,
                0.0,
            )
            .oval(
                Coat::Ochre,
                [e * 0.140, -0.05, -0.015],
                [0.042, 0.165],
                0.10,
                e * 0.12,
            )
            .oval(
                Coat::Red,
                [e * 0.050, -0.245, -0.01],
                [0.040, 0.025],
                0.10,
                0.0,
            );
        for i in 0..5 {
            let along = 0.26 + 0.115 * i as f32;
            owl = owl.oval(
                Coat::Laurel,
                [e * along, -0.165 + 0.03 * (i % 2) as f32, 0.0],
                [0.030, 0.085],
                0.06,
                e * [0.9, 2.2][i % 2],
            );
        }
        owl = owl.bar(
            Coat::Bark,
            [e * 0.46, -0.19, 0.01],
            [0.62, 0.022, 0.05],
            0.0,
        );
    }
    owl
}

fn build_tree(did: &str) -> Generator {
    let mut treads = steps([4.4, 2.8], [0.0; 3], 2, [STEPS / 2.0, 0.24], Coat::Marble);
    let base = treads.remove(0);
    let mut parts = treads;
    parts.extend(pedestal());
    parts.extend(portrait(did));
    for (e, gown, mantle) in [
        (-1.0, Coat::Cream, Coat::Blue),
        (1.0, Coat::Cream, Coat::Red),
    ] {
        let maiden = Goddess {
            gown,
            mantle,
            holds: Holds::Beam,
            wings: false,
        };
        parts.extend(maiden.at([e * ASIDE, DADO + 0.10, FORE], SIZE, quat_y(-e * 0.10)));
        // The cushion on her head, and the slab the beam lies on.
        let crown = [e * ASIDE, BEAM - 0.20, FORE + 0.015];
        parts.push(
            Relief::new(1.0)
                .tube(
                    Coat::Gold,
                    [0.0, -0.05, 0.0],
                    [0.0, 0.10, 0.0],
                    [0.15, 0.27],
                )
                .tube(
                    Coat::Red,
                    [0.0, 0.08, 0.0],
                    [0.0, 0.12, 0.0],
                    [0.275, 0.275],
                )
                .bar(Coat::Cream, [0.0, 0.16, 0.0], [0.60, 0.10, 0.60], 0.0)
                .at(crown, id_quat()),
        );
        parts.push(firm(slab(
            [0.42, BEAM - DADO - 0.2, 0.42],
            [e * ASIDE, (BEAM + DADO) / 2.0 - 0.1, 0.24],
            Coat::Marble,
        )));
    }
    let beam = Entablature {
        plan: [3.48, 1.24],
        at: [0.0, BEAM - 0.01, -0.14],
        height: 0.62,
        frieze: Band::Lotus(Coat::Cream, Coat::Blue),
        reach: 0.17,
    };
    parts.extend(beam.build());
    let roof = Gable {
        size: [3.90, 0.80, 1.56],
        at: [0.0, beam.top() - 0.02, beam.at[2]],
        turn: 0.0,
        field: Coat::Red,
        courses: 4,
        crown: 0.40,
    };
    parts.extend(roof.build());
    let field = beam.at[2] - 0.78 + 0.16;
    parts.push(owl().at([0.0, beam.top() + 0.30, field], id_quat()));
    let mut fires = Vec::new();
    for e in [-1.0, 1.0] {
        let foot = [e * 1.92, STEPS / 2.0 - 0.01, -1.16];
        parts.extend(tripod(foot, 0.95, Some(Lamp::Flame { over: 1.4 })));
        fires.push([foot[0], foot[1] + 0.92, foot[2]]);
    }
    parts.extend(dove([0.62, DADO + 0.10, -0.62], 0.6, Coat::Cream));
    let mut shrine = nest(base, bind(parts));
    attach(&mut shrine, footing(4.3, 2.7, [0.0, 0.0], 2.8));
    for (i, fire) in fires.into_iter().enumerate() {
        attach(&mut shrine, fx::brazier_flame(fire, 0x0E4B + i as u64));
    }
    shrine
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalogue::items::util::assert_owner_panel;

    #[test]
    fn carries_exactly_one_square_owner_panel() {
        assert_owner_panel(&AncientMonument, "did:plc:test");
    }
}
