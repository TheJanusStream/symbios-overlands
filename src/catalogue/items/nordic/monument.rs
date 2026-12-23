//! Owner Rune-Stone - the Nordic theme's monument. The owner's portrait on a
//! raised stone, a red serpent wound round it with its rune letters, under a
//! small gabled roof of scales whose beasts keep the rain and worse off it.

use std::f32::consts::{FRAC_PI_2, PI};

use crate::catalogue::items::fx::light::Lamp;
use crate::catalogue::items::util::{
    attach, battered, carried, cushion, firm, footing, id_quat, jitter, nest, pfp_panel, quat_y,
    slab, worn,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::arms::fire_bowl;
use super::beasts::{HONEYED, bird};
use super::carving::{Braid, Carving, ribbon};
use super::coats::Coat;
use super::green::grass;
use super::roofs::Gable;

pub struct NordicMonument;

impl CatalogueEntry for NordicMonument {
    fn slug(&self) -> &'static str {
        "nordic_monument"
    }
    fn name(&self) -> &'static str {
        "Owner Rune-Stone"
    }
    fn description(&self) -> &'static str {
        "The owner's portrait on a raised stone, in the coils of a red rune serpent under a small beast-gabled roof."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Monument
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Nordic]
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 2.7,
            min_spawn_dist: 8.0,
        }
    }
    fn build(&self, local_did: &str) -> Generator {
        build_tree(local_did)
    }
}

/// The portrait's side and its middle's height, and the stone's front.
const PANEL: f32 = 1.55;
const MIDDLE: f32 = 2.42;
const FRONT: f32 = -0.30;

/// The stone's face: the dark ground of the portrait, its frame, and the
/// serpent with its letters.
fn face(did: &str) -> Vec<Generator> {
    let z = FRONT - 0.04;
    let mut parts = vec![
        firm(slab(
            [PANEL + 0.14, PANEL + 0.14, 0.10],
            [0.0, MIDDLE, z + 0.03],
            Coat::Black,
        )),
        pfp_panel(did, PANEL, [0.0, MIDDLE, z - 0.045]),
    ];
    let half = PANEL / 2.0;
    let mut frame = Carving::new();
    for e in [-1.0, 1.0] {
        let far = e * (half + 0.045);
        frame.bar(
            Coat::Yellow,
            [far, MIDDLE - half - 0.09, z - 0.04],
            [far, MIDDLE + half + 0.09, z - 0.04],
            [0.09, 0.09],
        );
        frame.bar(
            Coat::Yellow,
            [-half, MIDDLE + far, z - 0.036],
            [half, MIDDLE + far, z - 0.036],
            [0.09, 0.09],
        );
    }
    // The serpent: round the portrait from its tail at the left foot to its
    // head at the right, a body broad enough for letters.
    let (wide, tall) = (half + 0.27, half + 0.28);
    let path: Vec<[f32; 2]> = [
        [0.62, -1.02],
        [0.94, -0.86],
        [1.0, -0.40],
        [1.0, 0.30],
        [0.97, 0.74],
        [0.70, 1.0],
        [0.25, 1.05],
        [-0.25, 1.05],
        [-0.70, 1.0],
        [-0.97, 0.74],
        [-1.0, 0.30],
        [-1.0, -0.40],
        [-0.94, -0.86],
        [-0.62, -1.02],
    ]
    .map(|[x, y]| [x * wide, MIDDLE + y * tall])
    .to_vec();
    let body: Vec<[f32; 3]> = path.iter().map(|[x, y]| [*x, *y, 0.0]).collect();
    parts.push(ribbon(&body, FRONT, [0.135, 0.055], Coat::Red));
    frame.runes(
        Coat::Chalk,
        "hiar:uarTaZ:sa:Tis:lantit:a",
        &path[1..13],
        FRONT - 0.060,
        [0.19, 0.024],
    );
    // Neck and head cross under the portrait, the tail's tip beneath them.
    let foot = MIDDLE - tall;
    parts.push(ribbon(
        &[
            [-0.62 * wide, foot - 0.02, 0.0],
            [-0.25, foot - 0.07, 0.03],
            [0.10, foot - 0.18, 0.05],
            [0.34, foot - 0.14, 0.05],
            [0.50, foot - 0.22, 0.05],
        ],
        FRONT,
        [0.125, 0.065],
        Coat::Red,
    ));
    parts.push(ribbon(
        &[
            [0.62 * wide, foot - 0.02, 0.0],
            [0.25, foot - 0.02, 0.0],
            [-0.05, foot - 0.26, 0.0],
            [-0.34, foot - 0.30, 0.0],
        ],
        FRONT,
        [0.075, 0.050],
        Coat::Red,
    ));
    frame.plate(
        Coat::Chalk,
        [0.42, foot - 0.13, FRONT - 0.14],
        [0.045, 0.035],
        0.03,
    );
    frame.plate(
        Coat::Black,
        [0.42, foot - 0.13, FRONT - 0.155],
        [0.020, 0.020],
        0.03,
    );
    parts.push(frame.at([0.0; 3], id_quat()));
    parts
}

/// The roof on its two carved posts.
fn shelter() -> Vec<Generator> {
    let mut parts = Vec::new();
    for e in [-1.0, 1.0] {
        let x = e * 1.52;
        parts.push(firm(slab(
            [0.26, 3.75, 0.30],
            [x, 0.40 + 1.80, 0.08],
            Coat::DarkKnots,
        )));
        parts.push(firm(worn(
            [0.46, 0.34, 0.52],
            0.05,
            [x, 0.48, 0.08],
            Coat::Granite,
        )));
    }
    parts.push(firm(slab([3.7, 0.30, 0.36], [0.0, 4.02, 0.08], Coat::Red)));
    for e in [-1.0, 1.0] {
        parts.extend(
            Braid {
                from: [e * 1.72, 4.02, -0.115],
                to: [0.0, 4.02, -0.115],
                face: [0.0, 0.0, -1.0],
                swing: 0.085,
                cord: 0.030,
                waves: 2.5,
            }
            .of(&[Coat::Yellow, Coat::Chalk]),
        );
    }
    // Plates over the posts, front to back, bear the roof.
    for e in [-1.0, 1.0] {
        parts.push(slab(
            [0.22, 0.26, 1.56],
            [e * 1.52, 4.07, 0.06],
            Coat::Knots,
        ));
    }
    let roof = Gable {
        ridge: [-0.08, 5.55, 0.0],
        long: 1.55,
        run: 2.05,
        fall: 1.62,
        keel: 0.0,
        courses: 4,
        thick: 0.07,
        kick: 0.12,
        coat: Coat::Scales,
    };
    let mut over = roof.slopes();
    over.push(roof.beam(0.075, 0.12, 0.05, Coat::Red));
    for e in [-1.0, 1.0] {
        over.push(roof.wall(e, 0.34, 0.10, Coat::Staves(0.16)));
    }
    over.extend(roof.barge(
        1.0,
        0.25,
        0.48,
        Coat::Red,
        &[Coat::Yellow, Coat::Chalk],
        Some((0.72, HONEYED)),
    ));
    over.extend(roof.barge(-1.0, 0.22, 0.30, Coat::Red, &[], None));
    parts.extend(carried(over, [0.0; 3], quat_y(FRAC_PI_2), 1.0));
    parts
}

fn build_tree(did: &str) -> Generator {
    let mound = firm(cushion(
        [2.05, 0.46, 1.25],
        [0.4, 0.5],
        [8, 28],
        [0.0, 0.0, 0.0],
        Coat::Turf,
    ));
    let mut parts = vec![firm(battered(
        [2.62, 3.72, 0.60],
        [0.0, 0.15, 0.0],
        [0.06, 0.0],
        0.09,
        Coat::Granite,
    ))];
    parts.extend(face(did));
    parts.extend(shelter());
    // Its back is carved as well: two serpents knotted round a cross.
    parts.extend(carried(
        super::rune_stones::reverse(),
        [0.0, -0.45, 0.062],
        id_quat(),
        1.0,
    ));

    parts.extend(fire_bowl(
        [-1.62, 0.26, -0.98],
        0.72,
        Lamp::Flame { over: 0.9 },
    ));
    parts.extend(bird([1.22, 0.42, -0.62], PI * 0.75, 0.80, false));
    for (i, [x, z, r]) in [
        [-1.75, 0.55, 0.30],
        [1.72, -0.72, 0.27],
        [1.30, 0.85, 0.24],
        [-0.6, 0.95, 0.22],
    ]
    .into_iter()
    .enumerate()
    {
        parts.push(firm(cushion(
            [r, r * 0.85, r * 0.8],
            [0.7; 2],
            [7, 11],
            [x, 0.42 - 0.05 * i as f32, z],
            Coat::Granite,
        )));
    }
    let tufts: Vec<_> = (0..14)
        .map(|i| {
            let x = 1.75 * (2.0 * (i as f32 + 0.5) / 14.0 - 1.0);
            let z = if i % 2 == 0 { -0.72 } else { 0.75 } + 0.16 * jitter(i, 2);
            [x, 0.40, z]
        })
        .collect();
    parts.extend(grass(&tufts, 0.24, 17));
    let mut stone = nest(mound, parts);
    attach(&mut stone, footing(3.3, 1.7, [0.0, 0.0], 2.7));
    stone
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalogue::items::util::assert_owner_panel;

    #[test]
    fn carries_exactly_one_square_owner_panel() {
        assert_owner_panel(&NordicMonument, "did:plc:test");
    }
}
