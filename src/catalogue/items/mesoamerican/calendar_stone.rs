//! Calendar stone - a Mesoamerican prop. A stone of the sun, taller than a
//! person: the god's face in its middle, eight rays, a ring of the twenty
//! day signs, and two feathered serpents that come down its rim and look out
//! beside a skull.

use std::f32::consts::{FRAC_PI_2, TAU};

use crate::catalogue::items::util::{firm, id_quat, nest, plus, quat_x, quat_z, turns};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::coats::Coat;
use super::figures::{
    BREAST, Crest, PLUME, Plume, RAY, SERPENT, SerpentHead, flare, skull, tongue,
};
use super::masonry::{block, boss, cushion, disc, hoop, limb, tipped, upright};

/// The middle of the stone, and the plane its carving stands on.
const HUB: f32 = 1.72;
const FACE: f32 = -0.16;

pub struct CalendarStone;

impl CatalogueEntry for CalendarStone {
    fn slug(&self) -> &'static str {
        "calendar_stone"
    }
    fn name(&self) -> &'static str {
        "Calendar Stone"
    }
    fn description(&self) -> &'static str {
        "Stone of the sun: a golden face among eight rays and twenty day signs, two feathered serpents down its rim."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Prop
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Mesoamerican]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::MESO_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 1.5,
            min_spawn_dist: 20.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The point `out` from the stone's middle along `turn`, at depth `z`.
fn dial(turn: f32, out: f32, z: f32) -> [f32; 3] {
    [out * turn.cos(), HUB + out * turn.sin(), z]
}

/// The stone, and the rings, signs and rays carved on it.
fn wheel() -> Vec<Generator> {
    let mut parts = vec![
        firm(disc(1.14, 0.34, 40, [0.0, HUB, 0.0], Coat::Stone)),
        disc(1.04, 0.05, 40, [0.0, HUB, FACE - 0.005], Coat::Red),
        disc(0.80, 0.06, 36, [0.0, HUB, FACE - 0.02], Coat::Lime),
        disc(0.585, 0.06, 32, [0.0, HUB, FACE - 0.035], Coat::Blue),
    ];
    for (radius, thick, coat) in [
        (1.085, 0.045, Coat::Lime),
        (0.80, 0.022, Coat::OchrePaint),
        (0.585, 0.022, Coat::OchrePaint),
    ] {
        let ring = hoop([radius, thick], [6, 40], [0.0, HUB, FACE - 0.04], coat);
        parts.push(tipped(ring, upright()));
    }
    const SIGNS: [Coat; 4] = [
        Coat::RedPaint,
        Coat::BluePaint,
        Coat::OchrePaint,
        Coat::Green,
    ];
    for (i, turn) in turns(20) {
        let turn = turn + TAU / 40.0;
        let sign = cushion(
            [0.068, 0.062, 0.030],
            [0.35; 2],
            [6, 10],
            dial(turn, 0.69, FACE - 0.055),
            SIGNS[i % SIGNS.len()],
        );
        parts.push(tipped(sign, quat_z(turn - FRAC_PI_2)));
    }
    for (i, turn) in turns(8) {
        let turn = turn + FRAC_PI_2;
        let (reach, half, coat) = if i % 2 == 0 {
            (1.0, 0.115, Coat::Gold)
        } else {
            (0.60, 0.085, Coat::OchrePaint)
        };
        parts.push(
            Plume {
                foot: dial(turn, 0.36, FACE - 0.07),
                lean: turn - FRAC_PI_2,
                long: reach - 0.36,
                half,
                thick: 0.35,
                outline: RAY,
                mesh: [6, 3],
                ..PLUME
            }
            .of(coat),
        );
    }
    for (i, turn) in turns(16) {
        parts.push(boss(
            [0.045, 0.045, 0.03],
            [6, 8],
            dial(turn + TAU / 32.0, 0.935, FACE - 0.03),
            [Coat::Lime, Coat::BluePaint][i % 2],
        ));
    }
    parts
}

/// The sun's own face, its tongue a red blade.
fn face() -> Vec<Generator> {
    let on = |x: f32, y: f32, z: f32| plus([0.0, HUB, FACE - 0.075], [x, y, z]);
    let mut parts = vec![
        disc(0.40, 0.08, 28, on(0.0, 0.0, 0.0), Coat::OchrePaint),
        cushion(
            [0.27, 0.29, 0.13],
            [0.8; 2],
            [12, 20],
            on(0.0, 0.0, -0.03),
            Coat::Gold,
        ),
    ];
    for e in [-1.0, 1.0] {
        let eye = [0.058, 0.042, 0.035];
        parts.push(boss(
            eye,
            [8, 12],
            on(e * 0.105, 0.065, -0.140),
            Coat::Obsidian,
        ));
        let glint = [0.022, 0.022, 0.02];
        parts.push(boss(
            glint,
            [6, 8],
            on(e * 0.105, 0.065, -0.172),
            Coat::OldGold,
        ));
        let brow = [
            (on(e * 0.03, 0.13, -0.150), 0.014),
            (on(e * 0.11, 0.150, -0.145), 0.020),
            (on(e * 0.19, 0.10, -0.115), 0.012),
        ]
        .map(|([x, y, z], thick)| [x, y, z, thick]);
        parts.push(limb(&brow, [6, 3], Coat::OldGold));
        parts.push(flare(
            on(e * 0.295, -0.02, -0.06),
            quat_x(-FRAC_PI_2),
            [0.075, 0.05],
            Coat::Jade,
        ));
    }
    let nose = [
        (on(0.0, 0.08, -0.150), 0.020),
        (on(0.0, 0.0, -0.185), 0.030),
        (on(0.0, -0.045, -0.180), 0.040),
    ]
    .map(|([x, y, z], thick)| [x, y, z, thick]);
    parts.push(limb(&nose, [8, 3], Coat::Gold));
    parts.push(boss(
        [0.095, 0.038, 0.03],
        [8, 12],
        on(0.0, -0.115, -0.135),
        Coat::Dark,
    ));
    let blade = [
        [0.0, 0.0, 0.022],
        [0.055, -0.06, 0.024],
        [0.06, -0.17, 0.018],
        [0.04, -0.24, 0.006],
    ];
    parts.push(tongue(on(0.0, -0.11, -0.135), &blade));
    parts
}

/// One of the two serpents, down the rim on the side `e` and out at the
/// foot, feathers along its back.
fn guardian(e: f32) -> Vec<Generator> {
    const RIM: f32 = 1.19;
    let mut body: Vec<[f32; 4]> = (0..10)
        .map(|i| {
            let t = i as f32 / 9.0;
            let [x, y, z] = dial(-FRAC_PI_2 + e * (2.75 - t * 1.75), RIM, 0.03);
            [x, y, z, 0.012 + 0.115 * t.powf(0.6)]
        })
        .collect();
    body.extend([
        [e * 1.10, 0.72, -0.03, 0.130],
        [e * 1.12, 0.45, -0.10, 0.135],
        [e * 1.12, 0.26, -0.26, 0.130],
    ]);
    let mut parts = vec![limb(&body, [10, 3], Coat::Green)];
    let head = SerpentHead {
        ruff: 5,
        cells: 20,
        teeth: 0,
        ..SERPENT
    };
    parts.extend(head.at([e * 1.12, 0.24, -0.40], id_quat(), 0.80));
    for i in 0..6 {
        let turn = -FRAC_PI_2 + e * (2.50 - 0.27 * i as f32);
        parts.push(
            Plume {
                foot: dial(turn, RIM, 0.03),
                lean: turn - FRAC_PI_2 + e * 0.75,
                long: 0.34 + 0.02 * i as f32,
                half: 0.068,
                thick: 0.3,
                outline: BREAST,
                mesh: [6, 3],
                ..PLUME
            }
            .of([Coat::Teal, Coat::OchrePaint, Coat::Scarlet][i % 3]),
        );
    }
    parts
}

fn build_tree() -> Generator {
    let step = firm(block([1.9, 0.30, 1.0], [0.0, 0.15, 0.0], Coat::Stone));
    let mut parts = vec![firm(block(
        [1.55, 0.30, 0.74],
        [0.0, 0.44, 0.0],
        Coat::CarvedRed,
    ))];
    parts.extend(wheel());
    parts.extend(face());
    for e in [-1.0, 1.0] {
        parts.extend(guardian(e));
    }
    parts.extend(skull([0.0, 0.62, -0.36], id_quat(), 1.30));
    let crest = Crest {
        at: [0.0, 2.80, 0.05],
        hub: 0.05,
        feathers: 7,
        long: 0.52,
        half: 0.075,
        spread: 1.15,
        bend: 0.0,
    };
    parts.extend(crest.of(&[Coat::Green, Coat::Teal, Coat::Scarlet]));
    nest(step, parts)
}
