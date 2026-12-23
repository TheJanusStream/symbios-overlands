//! The infants' hut (#972), the poor end of the university town: set up for
//! one winter, long ago, and loved ever since.
//!
//! `portable_classroom.cga` raises it: boards painted sea green on brick
//! piers, white frames, a tiled roof with a stove pipe and a white cote, a
//! string of paper lanterns under the eaves, a rainbow painted on one end and
//! a smiling sun on the other. In its windows hang the children's pictures; a
//! bell hangs in the cote, a ramp of boards leads to the door, and on the
//! flags a hopscotch is chalked.

use std::f32::consts::PI;

use crate::catalogue::items::util::{
    boss, carried, disc, firm, hoop, id_quat, limb, quat_y, quat_z, slab, thrown, tipped, turns,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::coats::Coat;
use super::emblems::fallen;
use super::halls::{FLOOR, on_flags, planted, pumpkins, raised};
use super::street_college::college_rules;

pub struct PortableClassroom;

impl CatalogueEntry for PortableClassroom {
    fn slug(&self) -> &'static str {
        "portable_classroom"
    }
    fn name(&self) -> &'static str {
        "Portable Classroom"
    }
    fn description(&self) -> &'static str {
        "Painted wooden hut on brick piers, children's pictures in its windows, a rainbow on one end."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Landmark
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::CivicCampus]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::CAMPUS_POOR
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 7.0,
            min_spawn_dist: 34.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The hut's lot (m); its floor lies 0.55 m over the ground.
const LOT: [f32; 2] = [9.0, 5.0];
const SILL: f32 = 0.55;

const RULES: &str = college_rules!("street_dorm.cga", "portable_classroom.cga");

/// What a child of six has painted.
#[derive(Clone, Copy)]
enum Picture {
    Sun,
    House,
    Tree,
    Owl,
    Boat,
}

/// A sheet of paper 0.46 m wide with a picture on it, facing the front.
fn painted(picture: Picture) -> Vec<Generator> {
    let spot = |r: f32, [x, y, z]: [f32; 3], coat: Coat| disc(r, 0.012, 12, [x, y, z], coat);
    let mut parts = vec![slab([0.46, 0.38, 0.012], [0.0; 3], Coat::Paper)];
    // Green grass along the foot of every picture but the owl's.
    if !matches!(picture, Picture::Owl) {
        let ground = match picture {
            Picture::Boat => Coat::Blue,
            _ => Coat::Hedge,
        };
        parts.push(slab([0.45, 0.08, 0.012], [0.0, -0.148, -0.006], ground));
    }
    match picture {
        Picture::Sun => {
            parts.push(spot(0.075, [0.0, 0.04, -0.008], Coat::Gold));
            parts.extend(turns(8).map(|(_, turn)| {
                tipped(
                    slab(
                        [0.018, 0.05, 0.010],
                        [0.125 * turn.sin(), 0.04 + 0.125 * turn.cos(), -0.009],
                        Coat::Gold,
                    ),
                    quat_z(-turn),
                )
            }));
        }
        Picture::House => {
            parts.push(slab([0.18, 0.15, 0.012], [0.02, -0.04, -0.008], Coat::Wine));
            parts.push(tipped(
                slab([0.14, 0.14, 0.010], [0.02, 0.045, -0.006], Coat::Blue),
                quat_z(PI / 4.0),
            ));
            parts.push(slab(
                [0.045, 0.078, 0.012],
                [0.02, -0.074, -0.012],
                Coat::Gold,
            ));
            parts.push(spot(0.036, [-0.15, 0.12, -0.008], Coat::Gold));
        }
        Picture::Tree => {
            parts.push(slab(
                [0.035, 0.14, 0.012],
                [0.0, -0.06, -0.0075],
                Coat::Leather,
            ));
            for (at, coat) in [
                ([0.0, 0.10, -0.012], Coat::Scarlet),
                ([-0.07, 0.04, -0.0095], Coat::Russet),
                ([0.07, 0.04, -0.0145], Coat::Gold),
            ] {
                parts.push(spot(0.065, at, coat));
            }
        }
        Picture::Owl => {
            parts.push(spot(0.115, [0.0, -0.04, -0.008], Coat::Leather));
            for x in [-0.05_f32, 0.05] {
                parts.push(disc(0.05, 0.012, 12, [x, 0.04, -0.016], Coat::Gold));
                parts.push(disc(0.02, 0.012, 8, [x, 0.04, -0.024], Coat::Dark));
            }
        }
        Picture::Boat => {
            parts.push(slab([0.20, 0.05, 0.012], [0.0, -0.09, -0.010], Coat::Wine));
            parts.push(slab(
                [0.014, 0.20, 0.012],
                [0.0, 0.03, -0.008],
                Coat::Leather,
            ));
            parts.push(slab(
                [0.09, 0.13, 0.010],
                [0.055, 0.04, -0.007],
                Coat::Pumpkin,
            ));
        }
    }
    parts
}

/// The pictures, stuck to the glass of the front and the back: how far along
/// the hut, how high, how crooked.
fn pictures() -> Vec<Generator> {
    let mut parts = Vec::new();
    for (picture, x, y, askew, front) in [
        (Picture::Sun, 3.30_f32, 2.30, 0.06_f32, true),
        (Picture::House, 2.66, 1.92, -0.05, true),
        (Picture::Owl, 1.10, 2.28, -0.07, true),
        (Picture::Boat, 0.42, 1.86, 0.04, true),
        (Picture::Tree, -2.62, 2.26, 0.05, true),
        (Picture::Sun, -3.32, 1.88, -0.04, true),
        (Picture::Tree, 2.40, 2.22, 0.05, false),
        (Picture::Owl, 0.32, 1.95, -0.06, false),
        (Picture::House, -2.44, 2.24, 0.04, false),
    ] {
        // Against the pane, which stands 8 cm back in its reveal.
        let (z, turn) = if front { (-2.388, 0.0) } else { (2.388, PI) };
        let picture = carried(painted(picture), [0.0; 3], quat_z(askew), 1.0);
        parts.extend(carried(picture, [x, y, z], quat_y(turn), 1.0));
    }
    parts
}

/// The ramp to the door, its boards laid across, a white rail on one side.
fn ramp(x: f32) -> Vec<Generator> {
    let [foot, head, wide] = [-6.0_f32, -2.72, 1.3];
    let [low, high] = [FLOOR + 0.03, SILL + 0.02];
    let lean = ((high - low) / (head - foot)).atan();
    let long = (head - foot).hypot(high - low);
    let middle = [x, (low + high) / 2.0 - 0.05, (foot + head) / 2.0];
    let mut parts = vec![firm(tipped(
        slab([wide, 0.10, long], middle, Coat::Boards(0.14)),
        crate::catalogue::items::util::quat_x(-lean),
    ))];
    for e in [-1.0_f32, 1.0] {
        let side = x + e * (wide / 2.0 + 0.05);
        let at = |t: f32, up: f32, thick: f32| {
            [
                side,
                low + (high - low) * t + up,
                foot + (head - foot) * t,
                thick,
            ]
        };
        parts.push(limb(
            &[at(0.03, 0.86, 0.032), at(1.0, 0.86, 0.032)],
            [8, 2],
            Coat::White,
        ));
        for t in [0.03_f32, 0.52, 1.0] {
            parts.push(firm(limb(
                &[
                    [side, FLOOR - 0.04, at(t, 0.0, 0.0)[2], 0.035],
                    at(t, 0.92, 0.035),
                ],
                [8, 2],
                Coat::White,
            )));
        }
    }
    parts
}

fn build_tree() -> Generator {
    let mut parts = vec![raised(RULES, LOT, 2)];
    parts.extend(pictures());
    // The door stands 1.117 m past the middle, to the visitor's right.
    let door = 4.5 - 5.617;
    parts.extend(ramp(door));
    // The bell in its cote.
    parts.extend(carried(
        vec![
            thrown(
                &[
                    (0.17, 0.0),
                    (0.18, 0.02),
                    (0.12, 0.12),
                    (0.09, 0.26),
                    (0.0, 0.31),
                    (0.0, 0.28),
                    (0.10, 0.10),
                    (0.15, 0.0),
                ],
                16,
                [0.0; 3],
                Coat::Bronze,
            ),
            boss([0.035; 3], [6, 8], [0.0, -0.01, 0.0], Coat::Iron),
            slab([0.05, 0.10, 0.05], [0.0, 0.33, 0.0], Coat::Iron),
            slab([0.62, 0.06, 0.06], [0.0, 0.37, 0.0], Coat::Oak),
        ],
        [door, SILL + 4.94, 0.0],
        id_quat(),
        1.0,
    ));
    // The hopscotch: chalk on the flags, one square, two, one, two, one.
    let squares = [
        [0.0, 0.0],
        [-0.25, 0.5],
        [0.25, 0.5],
        [0.0, 1.0],
        [-0.25, 1.5],
        [0.25, 1.5],
        [0.0, 2.0],
    ];
    for (i, [x, z]) in squares.into_iter().enumerate() {
        let coat = [Coat::Paper, Coat::Canvas, Coat::Paper][i % 3];
        parts.push(slab(
            [0.42, 0.012, 0.42],
            [2.6 + x, FLOOR + 0.004, -5.7 + z],
            coat,
        ));
    }
    parts.push(disc(
        0.05,
        0.03,
        10,
        [2.66, FLOOR + 0.05, -5.18],
        Coat::Wine,
    ));
    // Old tyres in pairs that the children have painted and planted, a hoop
    // left leaning, the harvest.
    for (x, [low, high], coat) in [
        (4.35_f32, [Coat::Pumpkin, Coat::White], Coat::Hedge),
        (-3.6, [Coat::Scarlet, Coat::White], Coat::Gold),
    ] {
        for (up, paint) in [(0.135, low), (0.375, high)] {
            parts.push(firm(hoop(
                [0.34, 0.14],
                [10, 20],
                [x, FLOOR + up, -3.45],
                paint,
            )));
        }
        parts.extend(planted([x, FLOOR, -3.45], coat));
    }
    parts.push(tipped(
        hoop(
            [0.42, 0.018],
            [6, 30],
            [0.62, FLOOR + 0.43, -2.78],
            Coat::Pumpkin,
        ),
        crate::catalogue::items::util::quat_x(1.32),
    ));
    parts.extend(pumpkins(&[
        ([-2.35, FLOOR, -3.1], 0.24),
        ([-2.78, FLOOR, -3.25], 0.16),
        ([-2.52, FLOOR, -3.5], 0.12),
    ]));
    parts.extend(fallen(
        &[
            [1.4, FLOOR, -5.4],
            [3.9, FLOOR, -5.2],
            [-3.1, FLOOR, -5.0],
            [-4.6, FLOOR, -4.2],
            [0.6, FLOOR, -4.0],
            [4.5, FLOOR, 2.9],
        ],
        3,
    ));
    on_flags([10.2, 9.6], [0.0, -1.55], 7.0, parts)
}
