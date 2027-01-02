//! Still Chamber - an Alien-Monolithic secondary building one walks into
//! (#2174). A block of black glass with nothing on it: what there is to see
//! was cut out of it. The round piece out of its roof hangs over the hole it
//! left, on four threads of light; the slender ones out of its sides stand
//! before the slits they left, in register. The one thing that is lit is the
//! way in, a slab that slides into the wall without a sound.
//!
//! Within, the stone is pale, for that is what black glass keeps to itself.
//! Under the round hole a cube cut in eight turns on its corner over still
//! water, and six stones to sit on look at it. There is nothing else to do
//! here, and the keeper has a bowl for whoever wants one.

use std::f32::consts::{FRAC_PI_2, FRAC_PI_4};

use bevy::math::{Quat, Vec3};

use crate::items::indoors::{OVER, Opening, Wall, burning, keeper, massed, pane, row, stoop};
use crate::items::util::{
    boss, carried, cut_round, drum, finish, firm, footing, glow, hoop, id_quat, nest, plane, plus,
    prim, quat_y, quat_z, seat, slab, steady, tipped, turning, window_card,
};
use crate::making::bind_tight;
use crate::making::light::{Lamp, lit_at};
use crate::making::wrought::{Wrought, fp4};
use crate::pds::{Fp, Generator, Slide, SlideTerm, SovereignMaterialSettings};
use crate::seeded::ThemeArchetype;
use crate::{CatalogueEntry, Footprint, StructureRole};

use super::cuts::{self, mirror, satin};
use super::{ENERGY_BLUE, GLYPH_CYAN, fx};

type Draw = Wrought<Coat>;

pub struct StillChamber;

impl CatalogueEntry for StillChamber {
    fn slug(&self) -> &'static str {
        "still_chamber"
    }
    fn name(&self) -> &'static str {
        "Still Chamber"
    }
    fn description(&self) -> &'static str {
        "A block of black glass with one lit door; within, a cube cut in eight turns over still water."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::AlienMonolithic]
    }
    fn prosperity_band(&self) -> crate::seeded::ProsperityBand {
        super::MONOLITH_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: CLEARANCE,
            min_spawn_dist: 24.0,
        }
    }
    fn walk_in(&self) -> Option<f32> {
        Some(FLOOR - OVER)
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

const CLEARANCE: f32 = 6.5;
/// The floor over the ground. Heights are over the floor from here on.
const FLOOR: f32 = 0.34;
/// Half the block, how thick its walls are and how high it stands.
const HALF: [f32; 2] = [4.10, 3.90];
const THICK: f32 = 0.46;
const TALL: f32 = 4.10;
/// The underside of the roof, and how thick it is.
const CEILING: f32 = 3.55;
const ROOF: f32 = 0.42;

/// The front wall is two leaves with a joint between them, and the door runs
/// in the joint.
const LEAF: f32 = 0.16;
const DOOR: Opening = Opening::door(0.0, 1.50, 2.50);
/// The slits in either side, and the long one in the back.
const SLITS: [f32; 3] = [-2.05, 0.0, 2.05];
const SLIT: [f32; 3] = [0.34, 0.36, 2.94];
const BACK: Opening = Opening::window(0.0, 3.60, [1.34, 1.86]);

/// The middle of the room, over which the roof is open, and how wide.
const MIDDLE: f32 = 0.15;
const ROUND: f32 = 1.12;

/// What the chamber is cut from.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Coat {
    /// The glass: as it is cut, and honed.
    Mirror,
    Satin,
    /// What it is within: the walls, and the ceiling, which is paler.
    Pale,
    Moon,
    /// The floor, and water that does not move.
    Floor,
    Water,
    /// Light in a joint, the light of the door, and of a star.
    Seam,
    Line,
    Star,
}

impl From<Coat> for SovereignMaterialSettings {
    fn from(coat: Coat) -> Self {
        match coat {
            Coat::Mirror => mirror(),
            Coat::Satin => satin(),
            Coat::Pale => finish([0.66, 0.69, 0.76], 0.88, 0.0),
            Coat::Moon => finish([0.78, 0.81, 0.87], 0.90, 0.0),
            Coat::Floor => finish([0.060, 0.066, 0.105], 0.16, 0.20),
            Coat::Water => finish([0.012, 0.016, 0.034], 0.05, 0.40),
            Coat::Seam => glow(ENERGY_BLUE, 1.6),
            Coat::Line => glow(GLYPH_CYAN, 2.2),
            Coat::Star => glow([0.66, 0.82, 1.0], 2.4),
        }
    }
}

/// The front: two leaves, the lit way between them, and over it the block
/// that was cut out, standing half out of the wall.
fn front() -> Vec<Generator> {
    let [x, z] = HALF;
    let foot = FLOOR - 0.03;
    let leaf = |wide: f32, openings: &[Opening], inside: Coat| {
        Wall {
            wide,
            tall: if inside == Coat::Pale {
                CEILING + 0.10
            } else {
                TALL + 0.03
            },
            thick: LEAF,
            openings,
        }
        .of(Coat::Mirror, inside)
    };
    let mut parts = carried(
        leaf(2.0 * x - 0.014, &[DOOR], Coat::Mirror),
        [0.0, foot, -z],
        id_quat(),
        1.0,
    );
    parts.extend(carried(
        leaf(2.0 * (x - THICK) + 0.06, &[DOOR], Coat::Pale),
        [0.0, foot, -z + THICK - LEAF],
        id_quat(),
        1.0,
    ));
    // The joint is shut over the room, where the sun would find its way in.
    parts.push(slab(
        [2.0 * (x - THICK), 0.10, THICK - 2.0 * LEAF + 0.04],
        [0.0, FLOOR + CEILING - 0.01, -z + THICK / 2.0],
        Coat::Satin,
    ));
    let mut w = Draw::new();
    let half = DOOR.wide / 2.0;
    // The light round the way in, on the face and on the inside.
    for (at, out) in [(-z - 0.004, 1.0), (-z + THICK + 0.004, 0.55)] {
        for e in [-1.0, 1.0] {
            w.block(
                Coat::Line,
                [0.07 * out, DOOR.head + 0.035, 0.030],
                [
                    e * (half + 0.035 * out - 0.008),
                    FLOOR + DOOR.head / 2.0 + 0.018,
                    at,
                ],
            );
        }
        // The head of it is the lamp that lights the ground before it.
        let head = slab(
            [DOOR.wide + 0.14 * out, 0.07 * out, 0.044],
            [0.0, FLOOR + DOOR.head + 0.035 * out - 0.008, at],
            Coat::Line,
        );
        parts.push(if out == 1.0 {
            let before = [0.0, FLOOR + 2.2, -z - 0.8];
            lit_at(head, Lamp::Bulb { over: 2.2 }, before)
        } else {
            head
        });
    }
    // What was cut out over it, with the light still in its joint.
    let (y, tall) = (FLOOR + 3.34, 1.06);
    w.block(
        Coat::Line,
        [DOOR.wide + 0.05, tall + 0.05, 0.05],
        [0.0, y, -z - 0.012],
    );
    parts.push(cuts::cut_block(
        [-half, y - tall / 2.0, -z - 0.46],
        [half, y + tall / 2.0, -z - 0.030],
        0.012,
        Coat::Mirror.into(),
    ));
    // The sign on it: a ring, and the cube on its corner within.
    let mut sign = Draw::new();
    sign.annulus(Coat::Line, [0.33, 0.030, 0.016], 32, 0.0);
    sign.block_turned(Coat::Line, [0.20, 0.20, 0.016], [0.0; 3], quat_z(FRAC_PI_4));
    sign.block_turned(
        Coat::Floor,
        [0.155, 0.155, 0.020],
        [0.0, 0.0, -0.004],
        quat_z(FRAC_PI_4),
    );
    w.set(&sign, [0.0, y, -z - 0.464], id_quat());
    parts.push(w.here());
    parts
}

/// The door: a slab of honed glass with a line of light down its edge, which
/// goes into the joint of the wall.
fn door() -> Generator {
    let wide = DOOR.wide + 0.10;
    let at = [0.0, FLOOR + 0.018 + DOOR.head / 2.0, -HALF[1] + THICK / 2.0];
    let mut panel = firm(slab([wide, DOOR.head + 0.02, 0.085], at, Coat::Satin));
    if let Some(common) = panel.kind.common_mut() {
        common.solid = false;
    }
    let mut w = Draw::new();
    for e in [-1.0, 1.0] {
        // A hand's breadth of light where one would push, on either face.
        w.block(
            Coat::Line,
            [0.030, 1.30, 0.012],
            plus(at, [0.52, 0.0, e * 0.044]),
        );
    }
    let mut panel = nest(panel, vec![w.here()]);
    panel.slide = Some(Slide::along(
        [1.0, 0.0, 0.0],
        SlideTerm::Opens {
            by: Fp(-1.56),
            near: Fp(2.3),
        },
    ));
    panel
}

/// The sides and the back, with the slits that were cut out of them.
fn sides() -> Vec<Generator> {
    let [x, z] = HALF;
    let foot = FLOOR - 0.03;
    let wall = |wide: f32, tall: f32, openings: &[Opening]| {
        Wall {
            wide,
            tall,
            thick: THICK,
            openings,
        }
        .of(Coat::Mirror, Coat::Pale)
    };
    let glass = |at: [f32; 3], size: [f32; 2]| {
        pane(at, size, window_card([0.05, 0.06, 0.09], 1, 1, 0.02, 0.0))
    };
    // A frame of honed glass on the inside of an opening.
    let frame = |w: &mut Draw, hole: &Opening| {
        let [wide, tall] = hole.size();
        let [mx, my, _] = hole.middle();
        for e in [-1.0, 1.0] {
            w.block(
                Coat::Floor,
                [0.11, tall + 0.22, 0.05],
                [mx + e * (wide / 2.0 + 0.047), my, THICK + 0.012],
            );
            w.block(
                Coat::Floor,
                [wide + 0.02, 0.11, 0.036],
                [mx, my + e * (tall / 2.0 + 0.047), THICK + 0.012],
            );
        }
    };
    let mut parts = Vec::new();
    let deep = 2.0 * (z - THICK) + 0.06;
    let [wide, sill, head] = SLIT;
    for e in [-1.0, 1.0] {
        // From one end of the wall to the other, as it is built.
        let mut holes = SLITS.map(|at| Opening::window(-e * at, wide, [sill, head]));
        if e > 0.0 {
            holes.reverse();
        }
        let mut side = wall(deep, TALL + 0.022, &holes);
        let mut w = Draw::new();
        for hole in &holes {
            frame(&mut w, hole);
            let [mx, my, _] = hole.middle();
            side.push(glass([mx, my, THICK / 2.0], hole.size()));
        }
        side.push(w.here());
        parts.extend(carried(
            side,
            [e * x, foot, 0.0],
            quat_y(-e * FRAC_PI_2),
            1.0,
        ));
        // What the slits were: each before its own, as far out as it is thick.
        for at in SLITS {
            let low = [e * (x + 1.02) - THICK / 2.0, -0.45, at - wide / 2.0];
            parts.push(cuts::cut_block(
                low,
                [low[0] + THICK, FLOOR + head, low[2] + wide],
                0.008,
                Coat::Mirror.into(),
            ));
        }
    }
    let mut back = wall(2.0 * x - 0.014, TALL + 0.03, &[BACK]);
    let mut w = Draw::new();
    frame(&mut w, &BACK);
    back.push(w.here());
    back.push(glass(
        plus(BACK.middle(), [0.0, 0.0, THICK / 2.0]),
        BACK.size(),
    ));
    parts.extend(carried(
        back,
        [0.0, foot, z],
        quat_y(std::f32::consts::PI),
        1.0,
    ));
    parts
}

/// The roof with its round hole, the pane in it, and the piece that was cut
/// out, on four threads of light.
fn roof() -> Vec<Generator> {
    let [x, z] = HALF.map(|half| half - THICK + 0.05);
    let side = ROUND + 0.06;
    let mut parts = Vec::new();
    for (low, thick, coat, hair) in [
        (CEILING, 0.06, Coat::Moon, 0.0),
        (CEILING + 0.055, ROOF - 0.055, Coat::Satin, 0.008),
    ] {
        let y = FLOOR + low + thick / 2.0;
        let edge = side + hair;
        for e in [-1.0, 1.0] {
            // The two that run through, and the two between them.
            let end = MIDDLE + e * edge;
            parts.push(firm(slab(
                [2.0 * x, thick, z - e * end],
                [0.0, y, (e * z + end) / 2.0],
                coat,
            )));
            parts.push(firm(slab(
                [x - edge, thick, 2.0 * edge],
                [e * (x + edge) / 2.0, y, MIDDLE],
                coat,
            )));
        }
    }
    // The collar: it closes the corners between the round and the square.
    let at = [0.0, FLOOR, MIDDLE];
    let wide = side * std::f32::consts::SQRT_2 + 0.03;
    let top = CEILING + ROOF + 0.46;
    parts.push(cut_round(
        &[
            (ROUND, CEILING - 0.012),
            (wide, CEILING - 0.012),
            (wide, CEILING + ROOF + 0.05),
            (ROUND + 0.20, CEILING + ROOF + 0.05),
            (ROUND + 0.20, top),
            (ROUND, top),
            (ROUND, CEILING - 0.012),
        ],
        48,
        at,
        Coat::Satin,
    ));
    parts.push(prim(
        plane(
            [2.0 * ROUND; 2],
            window_card([0.05, 0.06, 0.09], 1, 1, 0.01, 0.0),
        ),
        plus(at, [0.0, top - 0.16, 0.0]),
        id_quat(),
    ));
    // A thread of pale light round the hole stands in for the day.
    parts.push(lit_at(
        hoop(
            [ROUND + 0.20, 0.014],
            [6, 48],
            plus(at, [0.0, CEILING - 0.016, 0.0]),
            Coat::Star,
        ),
        Lamp::Bulb { over: 3.2 },
        plus(at, [0.0, CEILING - 0.45, -0.7]),
    ));
    // The piece itself, as thick as the collar is high.
    let hang = top + 1.02;
    parts.push(firm(cut_round(
        &[
            (0.0, hang),
            (ROUND - 0.03, hang),
            (ROUND - 0.01, hang + 0.02),
            (ROUND - 0.01, hang + 0.86),
            (ROUND - 0.03, hang + 0.88),
            (0.0, hang + 0.88),
        ],
        48,
        at,
        Coat::Mirror,
    )));
    let mut w = Draw::new();
    for k in 0..4 {
        let (s, c) = (FRAC_PI_4 + FRAC_PI_2 * k as f32).sin_cos();
        let r = ROUND - 0.03;
        w.rod(
            Coat::Seam,
            [r * c, top - 0.05, r * s],
            [r * c, hang + 0.02, r * s],
            0.011,
            0.0,
        );
    }
    parts.push(w.part(at, id_quat()));
    parts
}

/// How high the rim of the basin is, and how high the cube's middle hangs.
const RIM: f32 = 0.43;
const HANG: f32 = 1.72;

/// The basin, the water, and the cube cut in eight that turns over it on a
/// thread of light.
fn cube() -> Vec<Generator> {
    let at = [0.0, 0.0, MIDDLE];
    let mut parts = vec![
        firm(cut_round(
            &[
                (0.0, 0.0),
                (1.20, 0.0),
                (1.20, 0.06),
                (1.27, 0.06),
                (1.27, RIM - 0.02),
                (1.25, RIM),
                (0.92, RIM),
                (0.92, 0.30),
                (0.0, 0.30),
            ],
            48,
            at,
            Coat::Satin,
        )),
        drum(
            0.93,
            0.02,
            40,
            plus(at, [0.0, RIM - 0.07, 0.0]),
            Coat::Water,
        ),
        hoop(
            [0.905, 0.011],
            [6, 48],
            plus(at, [0.0, RIM - 0.055, 0.0]),
            Coat::Seam,
        ),
    ];
    const SIDE: f32 = 0.35;
    const GAP: f32 = 0.045;
    // Its corner down: what was (1, 1, 1) is up.
    let turn = Quat::from_rotation_arc(Vec3::ONE.normalize(), Vec3::Y);
    let mut whole = Draw::new();
    for k in 0..8 {
        let way = |bit: usize| if k >> bit & 1 == 1 { 1.0 } else { -1.0 };
        whole.block(
            Coat::Mirror,
            [SIDE; 3],
            [way(0), way(1), way(2)].map(|e| e * (SIDE + GAP) / 2.0),
        );
    }
    whole.block(Coat::Star, [2.0 * SIDE - 0.02; 3], [0.0; 3]);
    let reach = (SIDE + GAP / 2.0) * 3.0_f32.sqrt();
    let mut w = Draw::new();
    w.set(&whole, plus(at, [0.0, HANG, 0.0]), fp4(turn));
    let (low, high) = (RIM - 0.08, HANG - reach + 0.03);
    parts.push(turning(
        drum(
            0.010,
            high - low,
            6,
            plus(at, [0.0, (low + high) / 2.0, 0.0]),
            Coat::Line,
        ),
        [0.0, 1.0, 0.0],
        steady(5.0),
        vec![w.here()],
    ));
    let (low, high) = (HANG + reach - 0.03, CEILING + ROOF + 0.30);
    parts.push(lit_at(
        drum(
            0.010,
            high - low,
            6,
            plus(at, [0.0, (low + high) / 2.0, 0.0]),
            Coat::Star,
        ),
        Lamp::Bulb { over: 2.2 },
        plus(at, [0.0, HANG + 0.95, 0.0]),
    ));
    parts
}

/// A bowl, and what is in it.
fn bowl(full: Coat) -> Draw {
    let mut w = Draw::new();
    w.drum(
        Coat::Mirror,
        [0.058, 0.055],
        [0.0, 0.028, 0.0],
        crate::items::util::quat_x(std::f32::consts::PI),
        0.35,
    );
    w.drum(full, [0.050, 0.006], [0.0, 0.055, 0.0], id_quat(), 0.0);
    w
}

/// Six stones about the water, a bowl before each.
fn stones() -> Vec<Generator> {
    let mut parts = Vec::new();
    let mut w = Draw::new();
    for turn in [52.0_f32, 88.0, 124.0].map(f32::to_radians) {
        for e in [-1.0, 1.0] {
            // From the front, to either side.
            let (s, c) = (e * turn).sin_cos();
            let at = |r: f32, y: f32| [r * s, y, MIDDLE - r * c];
            // It looks at the middle.
            let look = quat_y(std::f32::consts::PI - e * turn);
            parts.push(firm(tipped(
                slab([0.48, 0.44, 0.46], at(2.06, 0.22), Coat::Satin),
                look,
            )));
            parts.push(tipped(seat(at(2.04, 0.44), 1), look));
            w.set(&bowl(Coat::Water), at(1.09, RIM), id_quat());
        }
    }
    parts.push(w.here());
    parts
}

/// The keeper's stone: a line of light under its top, five bowls in a row,
/// the middle one with a star in it.
fn counter() -> Vec<Generator> {
    let z = 2.30;
    let mut parts = vec![
        firm(slab([2.30, 0.92, 0.42], [0.0, 0.46, z], Coat::Satin)),
        slab([2.26, 0.03, 0.38], [0.0, 0.935, z], Coat::Line),
        firm(slab([2.36, 0.08, 0.50], [0.0, 0.99, z], Coat::Satin)),
    ];
    let mut w = Draw::new();
    for (k, x) in row(5, 0.24).enumerate() {
        let full = if k == 2 { Coat::Star } else { Coat::Water };
        w.set(&bowl(full), [x, 1.03, z], id_quat());
    }
    parts.push(w.here());
    // The star in the middle one lights whoever comes for it.
    parts.push(lit_at(
        boss([0.035; 3], [8, 12], [0.0, 1.105, z], Coat::Star),
        Lamp::Bulb { over: 1.4 },
        [0.0, 1.55, z - 0.1],
    ));
    parts.extend(cuts::ball(0.17, [0.88, 1.03 + 0.168, z], id_quat()));
    parts
}

fn furniture() -> Vec<Generator> {
    let [x, z] = HALF.map(|half| half - THICK);
    let mut parts = cube();
    parts.extend(stones());
    parts.extend(counter());
    // The floor, a line in it from the door to the water, and a line of
    // light where the walls stand on it.
    let mut w = Draw::new();
    w.block(Coat::Line, [0.05, 0.016, 2.0], [0.0, 0.004, -2.28]);
    for e in [-1.0, 1.0] {
        w.block(
            Coat::Seam,
            [0.03, 0.05, 2.0 * z - 0.02],
            [e * (x - 0.008), 0.045, 0.0],
        );
    }
    parts.push(w.here());
    parts.push(slab(
        [2.0 * x - 0.02, 0.05, 0.03],
        [0.0, 0.045, z - 0.008],
        Coat::Seam,
    ));
    burning(parts)
}

/// Before the house: a stone to sit on, and a trough of still water.
fn forecourt() -> Vec<Generator> {
    let z = -HALF[1] - 0.50;
    let mut parts = vec![
        firm(slab(
            [1.50, 0.44, 0.46],
            [2.55, FLOOR + 0.22, z],
            Coat::Satin,
        )),
        seat([2.55, FLOOR + 0.44, z - 0.02], 2),
    ];
    let at = [-2.55, FLOOR, z];
    let mut w = Draw::new();
    for e in [-1.0, 1.0] {
        w.block(
            Coat::Floor,
            [1.50, 0.44, 0.07],
            plus(at, [0.0, 0.22, e * 0.195]),
        );
        w.block(
            Coat::Floor,
            [0.07, 0.432, 0.34],
            plus(at, [e * 0.705, 0.216, 0.0]),
        );
    }
    w.block(Coat::Water, [1.40, 0.39, 0.36], plus(at, [0.0, 0.195, 0.0]));
    parts.push(w.here());
    parts
}

fn build_tree() -> Generator {
    let [x, z] = HALF;
    // It goes further out to the front than to the back.
    let sole = firm(slab(
        [2.0 * x + 0.60, FLOOR + 0.05, 2.0 * z + 1.20],
        [0.0, (FLOOR - 0.05) / 2.0, -0.30],
        Coat::Satin,
    ));
    let mut parts = vec![
        footing(2.0 * x + 0.5, 2.0 * z + 1.1, [0.0, -0.30], CLEARANCE),
        firm(slab(
            [2.0 * (x - THICK) + 0.04, 0.02, 2.0 * (z - THICK) + 0.34],
            [0.0, FLOOR + 0.002, -0.14],
            Coat::Floor,
        )),
    ];
    parts.extend(carried(
        stoop(FLOOR, 2.2, Coat::Satin),
        [0.0, 0.0, -z - 0.86],
        id_quat(),
        1.0,
    ));
    parts.extend(front());
    parts.push(door());
    parts.extend(sides());
    parts.extend(roof());
    parts.extend(forecourt());
    parts.extend(carried(
        furniture(),
        [0.0, FLOOR + 0.012, 0.0],
        id_quat(),
        1.0,
    ));
    parts.push(keeper(
        [0.0, FLOOR, 2.98],
        1.0,
        ThemeArchetype::AlienMonolithic,
        0x571,
    ));
    parts.push(fx::energy_motes([0.0, FLOOR + 4.6, MIDDLE], 0x571));
    nest(sole, bind_tight(massed(parts)))
}
