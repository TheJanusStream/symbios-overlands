//! Whose neighbourhood this is (#975): the owner is on television. A set of
//! 1958, three metres wide, stands on its splayed legs on a round rug, the
//! owner's portrait on its screen, rabbit ears up, the cat asleep on top
//! where it is warm.
//!
//! See [`civic::monument`](crate::catalogue::items::civic::monument) for the
//! rules this family shares.

use std::f32::consts::FRAC_PI_2;

use crate::catalogue::items::fx::light::{Lamp, lit};
use crate::catalogue::items::util::{
    attach, bind, boss, cushion, drum, firm, footing_disc, hoop, id_quat, limb, nest, pfp_panel,
    quat_x, quat_z, slab, thrown, tipped, tooth, worn,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::coats::Coat;
use super::garden::{Neck, flamingo, stood};
use super::house::REAR;

pub struct SuburbanMonument;

impl CatalogueEntry for SuburbanMonument {
    fn slug(&self) -> &'static str {
        "suburban_monument"
    }
    fn name(&self) -> &'static str {
        "Owner Yard Board"
    }
    fn description(&self) -> &'static str {
        "Giant television of 1958 on splayed legs, with its owner on the screen and a cat asleep on top."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Monument
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Suburban]
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 2.6,
            min_spawn_dist: 8.0,
        }
    }
    fn build(&self, local_did: &str) -> Generator {
        build_tree(local_did)
    }
}

/// The portrait, and where its middle is.
const PANEL: f32 = 1.56;
const SCREEN: [f32; 2] = [-0.46, 2.36];
/// The cabinet: half its width, its underside, its top, its front and back.
const HALF: f32 = 1.55;
const LOW: f32 = 1.16;
const TOP: f32 = 3.52;
const FACE: f32 = -0.46;
const BACK: f32 = 0.62;

fn build_tree(did: &str) -> Generator {
    let rug = firm(drum(1.98, 0.40, 40, [0.0, 0.20, 0.0], Coat::White));
    let mut root = nest(
        rug,
        vec![pfp_panel(did, PANEL, [SCREEN[0], SCREEN[1], FACE - 0.045])],
    );
    let mut parts = vec![
        // The rug's rings.
        firm(drum(1.84, 0.41, 40, [0.0, 0.215, 0.0], Coat::Tangerine)),
        firm(drum(1.52, 0.42, 36, [0.0, 0.225, 0.0], Coat::Lemon)),
        firm(drum(1.20, 0.43, 32, [0.0, 0.235, 0.0], Coat::Turquoise)),
    ];
    parts.extend(cabinet());
    parts.extend(controls());
    parts.extend(top());
    parts.extend(rear());
    parts.extend(flamingo(Neck::High, [1.62, 0.41, -0.55], 2.7, 0.95));
    for part in bind(parts) {
        attach(&mut root, part);
    }
    attach(&mut root, footing_disc(1.9, 2.6));
    root
}

/// The cabinet of redwood on its four legs, and the frame round the screen.
fn cabinet() -> Vec<Generator> {
    let high = TOP - LOW;
    let y = (TOP + LOW) / 2.0;
    let deep = BACK - FACE;
    let mut parts = vec![
        firm(slab(
            [2.0 * HALF, high, deep],
            [0.0, y, (BACK + FACE) / 2.0],
            Coat::Redwood,
        )),
        // The dark glass the picture is on.
        slab(
            [PANEL + 0.12, PANEL + 0.12, 0.10],
            [SCREEN[0], SCREEN[1], FACE + 0.02],
            Coat::Dark,
        ),
    ];
    for s in [-1.0, 1.0] {
        let x = s * (HALF + 0.03);
        parts.push(slab(
            [0.10, high + 0.10, deep + 0.12],
            [x, y, (BACK + FACE) / 2.0 - 0.01],
            Coat::Wood,
        ));
        let y = [LOW - 0.03, TOP + 0.03][usize::from(s > 0.0)];
        parts.push(firm(slab(
            [2.0 * HALF + 0.22, 0.10, deep + 0.16],
            [0.0, y, (BACK + FACE) / 2.0 - 0.01],
            Coat::Wood,
        )));
        for z in [FACE + 0.14, BACK - 0.12] {
            let out = if z < 0.0 { -0.16 } else { 0.16 };
            parts.push(limb(
                &[[s * 1.12, LOW, z, 0.075], [s * 1.36, 0.40, z + out, 0.040]],
                [10, 2],
                Coat::Wood,
            ));
            parts.push(drum(
                0.055,
                0.10,
                10,
                [s * 1.35, 0.47, z + out * 0.94],
                Coat::Chrome,
            ));
        }
        // The frame: white, wider at the corners than a picture's.
        let half = PANEL / 2.0;
        parts.push(worn(
            [0.15, PANEL + 0.30, 0.13],
            0.05,
            [SCREEN[0] + s * (half + 0.075), SCREEN[1], FACE - 0.03],
            Coat::White,
        ));
        parts.push(worn(
            [PANEL + 0.02, 0.15, 0.125],
            0.04,
            [SCREEN[0], SCREEN[1] + s * (half + 0.075), FACE - 0.03],
            Coat::White,
        ));
    }
    parts
}

/// At the screen's right: the channel wheel, two knobs, the cloth of the
/// loudspeaker behind its bars.
fn controls() -> Vec<Generator> {
    let x = 0.985;
    let face = |r: f32, thick: f32, y: f32, z: f32, coat: Coat| {
        tipped(drum(r, thick, 24, [x, y, z], coat), quat_x(FRAC_PI_2))
    };
    let mut parts = vec![
        slab(
            [0.82, PANEL + 0.24, 0.05],
            [x, SCREEN[1], FACE - 0.005],
            Coat::Butter,
        ),
        face(0.27, 0.06, 2.86, FACE - 0.05, Coat::White),
        face(0.20, 0.10, 2.86, FACE - 0.07, Coat::Turquoise),
        slab([0.06, 0.36, 0.08], [x, 2.86, FACE - 0.12], Coat::Chrome),
    ];
    for i in 0..12 {
        let (s, c) = (std::f32::consts::TAU * i as f32 / 12.0).sin_cos();
        parts.push(slab(
            [0.022, 0.022, 0.03],
            [x + 0.235 * s, 2.86 + 0.235 * c, FACE - 0.075],
            Coat::Dark,
        ));
    }
    for (s, coat) in [(-1.0, Coat::Tangerine), (1.0, Coat::Lemon)] {
        let at = [x + s * 0.20, 2.42, FACE - 0.07];
        parts.push(tipped(drum(0.095, 0.12, 16, at, coat), quat_x(FRAC_PI_2)));
        parts.push(tipped(
            drum(0.125, 0.03, 18, [at[0], at[1], FACE - 0.035], Coat::Chrome),
            quat_x(FRAC_PI_2),
        ));
    }
    parts.push(slab(
        [0.68, 0.58, 0.03],
        [x, 1.90, FACE - 0.03],
        Coat::Coral,
    ));
    for i in 0..7 {
        parts.push(slab(
            [0.028, 0.61, 0.05],
            [x - 0.27 + 0.09 * i as f32, 1.90, FACE - 0.045],
            Coat::White,
        ));
    }
    parts
}

/// On top: the ears, the lamp every set had, the cat.
fn top() -> Vec<Generator> {
    let y = TOP + 0.08;
    let mut parts = vec![firm(boss(
        [0.20, 0.13, 0.20],
        [8, 16],
        [0.62, y, 0.12],
        Coat::Turquoise,
    ))];
    for (s, tip) in [(-1.0, [-0.32, 5.15, 0.22]), (1.0, [1.72, 4.95, 0.30])] {
        let foot = [0.62 + 0.06 * s, y + 0.08, 0.12, 0.022];
        parts.push(limb(
            &[foot, [tip[0], tip[1], tip[2], 0.013]],
            [6, 2],
            Coat::Chrome,
        ));
        parts.push(boss([0.05; 3], [6, 10], tip, Coat::Tangerine));
    }
    // The lamp: a pot, a shade of two cones.
    let [x, z] = [1.22, 0.05];
    let pot = [
        (0.10, 0.0),
        (0.15, 0.04),
        (0.16, 0.14),
        (0.05, 0.26),
        (0.03, 0.34),
        (0.0, 0.34),
    ];
    parts.push(thrown(&pot, 14, [x, y, z], Coat::White));
    parts.push(lit(
        tipped(
            tooth(0.21, 0.24, 16, [x, y + 0.44, z], Coat::Lamp),
            id_quat(),
        ),
        Lamp::Bulb { over: 3.6 },
    ));
    parts.push(drum(0.215, 0.025, 16, [x, y + 0.33, z], Coat::Tangerine));
    parts.extend(cat([-0.62, y - 0.01, 0.06]));
    parts
}

/// The cat asleep, its tail down over the edge of the screen's frame.
fn cat(at: [f32; 3]) -> Vec<Generator> {
    let [x, y, z] = at;
    let ginger = Coat::Paint([0.66, 0.24, 0.05]);
    let mut parts = vec![
        cushion(
            [0.40, 0.19, 0.25],
            [0.8, 0.9],
            [12, 22],
            [x, y + 0.17, z],
            ginger,
        ),
        boss(
            [0.17, 0.14, 0.15],
            [10, 16],
            [x - 0.36, y + 0.19, z - 0.13],
            ginger,
        ),
        boss(
            [0.07, 0.05, 0.06],
            [6, 10],
            [x - 0.41, y + 0.15, z - 0.25],
            Coat::White,
        ),
        limb(
            &[
                [x + 0.32, y + 0.12, z + 0.02, 0.055],
                [x + 0.46, y + 0.09, z - 0.18, 0.050],
                [x + 0.40, y + 0.07, z - 0.44, 0.046],
                [x + 0.37, y - 0.02, z - 0.60, 0.043],
                [x + 0.38, y - 0.22, z - 0.63, 0.040],
                [x + 0.46, y - 0.33, z - 0.64, 0.030],
            ],
            [8, 3],
            ginger,
        ),
        limb(
            &[
                [x - 0.12, y + 0.05, z - 0.20, 0.05],
                [x - 0.34, y + 0.045, z - 0.33, 0.042],
            ],
            [8, 2],
            Coat::White,
        ),
    ];
    for s in [-1.0, 1.0] {
        let at = [x - 0.36 + 0.09 * s, y + 0.335, z - 0.12];
        parts.push(tipped(tooth(0.055, 0.11, 4, at, ginger), id_quat()));
    }
    // Its stripes.
    for (i, dx) in [-0.08, 0.06, 0.20].into_iter().enumerate() {
        let r = 0.196 - 0.012 * i as f32;
        let stripe = hoop([r, 0.016], [5, 20], [x + dx, y + 0.165, z], Coat::White);
        parts.push(tipped(stripe, quat_z(FRAC_PI_2)));
    }
    parts
}

/// Behind: the board with its slits, valves that glow through them, the
/// flex to nowhere.
fn rear() -> Vec<Generator> {
    let mut parts = vec![
        firm(slab([2.5, 1.9, 0.08], [0.0, 0.0, 0.0], Coat::Dark)),
        firm(worn(
            [1.15, 1.0, 0.36],
            0.10,
            [0.35, 0.10, -0.14],
            Coat::Iron,
        )),
        tipped(
            drum(0.20, 0.16, 18, [0.35, 0.12, -0.36], Coat::Chrome),
            quat_x(FRAC_PI_2),
        ),
    ];
    for i in 0..5 {
        let y = -0.64 + 0.22 * i as f32;
        parts.push(slab([0.62, 0.07, 0.05], [-0.72, y, -0.035], Coat::Neon));
    }
    parts.push(slab([0.70, 0.30, 0.03], [0.55, -0.68, -0.05], Coat::Lemon));
    let mut parts = stood(parts, [0.0, (TOP + LOW) / 2.0, BACK + 0.02], REAR);
    parts.push(limb(
        &[
            [0.7, 1.35, BACK + 0.04, 0.022],
            [0.8, 1.0, BACK + 0.24, 0.022],
            [0.75, 0.55, BACK + 0.35, 0.022],
            [0.5, 0.44, BACK + 0.55, 0.022],
            [0.0, 0.44, BACK + 0.62, 0.022],
        ],
        [6, 3],
        Coat::Iron,
    ));
    parts
}
