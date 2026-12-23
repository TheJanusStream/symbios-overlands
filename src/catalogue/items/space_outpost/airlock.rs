//! Airlock - a Space-Outpost prop. A white lock the size of a bathing hut,
//! its round hatch thrown up like an awning. In it somebody has hung an
//! orange suit to air, the helmet over it, and left the boots on the mat;
//! two bottles of air are strapped to its back.

use std::f32::consts::{FRAC_PI_2, PI};

use crate::catalogue::items::util::{
    bind, boss, cushion, cut_round, disc, drum, firm, hoop, limb, nest, plus, quat_x, slab, tipped,
    upright,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::coats::Coat;
use super::fx;
use super::garden::Garden;
use super::pictures::Picture;
use super::shells::{Can, bellows, bottle, facing, porthole, rod, stripes};

/// The top of the round step it stands on, and the middle of its hatch.
const STEP: f32 = 0.36;
const HATCH_Y: f32 = 1.38;
/// How far the hatch's collar stands out, and the wall inside it.
const COLLAR: f32 = -1.52;
const NICHE: f32 = -1.19;

pub struct Airlock;

impl CatalogueEntry for Airlock {
    fn slug(&self) -> &'static str {
        "airlock"
    }
    fn name(&self) -> &'static str {
        "Airlock"
    }
    fn description(&self) -> &'static str {
        "A little white lock with its round hatch thrown up like an awning, an orange space suit hanging inside."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Prop
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::SpaceOutpost]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::OUTPOST_BAND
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

/// The collar round the hatch, the wall inside, and a ring of light that
/// burns from dusk.
fn collar() -> Vec<Generator> {
    let at = [0.0, HATCH_Y, 0.0];
    let ring = |z: f32| [0.0, HATCH_Y, z];
    let throat = [
        (0.99, 0.55),
        (0.99, -COLLAR - 0.05),
        (0.95, -COLLAR),
        (0.86, -COLLAR),
        (0.82, -COLLAR - 0.05),
        (0.82, 0.90),
    ];
    vec![
        tipped(cut_round(&throat, 28, at, Coat::White), quat_x(-FRAC_PI_2)),
        disc(0.84, 0.06, 28, ring(NICHE), Coat::Sky),
        tipped(
            hoop([0.965, 0.052], [8, 32], ring(COLLAR + 0.02), Coat::Orange),
            upright(),
        ),
        tipped(
            hoop([0.785, 0.026], [6, 28], ring(NICHE - 0.09), Coat::NightLamp),
            upright(),
        ),
    ]
}

/// The hatch, hinged over its collar and held open by two rods.
fn hatch() -> Vec<Generator> {
    const OPEN: f32 = 1.02;
    let hinge = [0.0, HATCH_Y + 0.98, COLLAR + 0.06];
    // Away from the hinge, in the hatch's own plane.
    let out = |by: f32, off: f32| {
        plus(
            hinge,
            [
                0.0,
                by * OPEN.sin() + off * OPEN.cos(),
                -by * OPEN.cos() + off * OPEN.sin(),
            ],
        )
    };
    let lying = quat_x(FRAC_PI_2 - OPEN);
    let round =
        |r: f32, thick: f32, at: [f32; 3], coat: Coat| tipped(drum(r, thick, 28, at, coat), lying);
    let mut parts = vec![
        round(0.92, 0.10, out(0.92, 0.0), Coat::White),
        round(0.80, 0.05, out(0.92, -0.06), Coat::Orange),
        tipped(
            hoop([0.90, 0.045], [6, 32], out(0.92, -0.02), Coat::Red),
            lying,
        ),
        tipped(
            hoop([0.27, 0.05], [6, 18], out(0.92, 0.06), Coat::Orange),
            lying,
        ),
        round(0.26, 0.17, out(0.92, 0.0), Coat::Room),
        rod(
            [-0.16, hinge[1], hinge[2]],
            [0.16, hinge[1], hinge[2]],
            0.06,
            Coat::Silver,
        ),
    ];
    for e in [-1.0, 1.0] {
        let low = [e * 0.90, HATCH_Y + 0.32, COLLAR + 0.02];
        let [_, y, z] = out(1.05, -0.04);
        parts.push(rod(low, [e * 0.72, y, z], 0.022, Coat::Silver));
    }
    parts
}

/// The suit on its peg, the helmet over it, the boots under it.
fn suit() -> Vec<Generator> {
    let z = NICHE - 0.17;
    let at = |x: f32, up: f32, out: f32| [x, HATCH_Y + up, z - out];
    let on = |x: f32, up: f32, out: f32, r: f32| {
        let [x, y, z] = at(x, up, out);
        [x, y, z, r]
    };
    let mut parts = vec![
        cushion(
            [0.215, 0.27, 0.125],
            [0.6, 0.7],
            [10, 14],
            at(0.0, 0.08, 0.0),
            Coat::Orange,
        ),
        cushion(
            [0.13, 0.085, 0.05],
            [0.4; 2],
            [6, 10],
            at(0.0, 0.10, 0.115),
            Coat::White,
        ),
        boss([0.185; 3], [10, 16], at(0.0, 0.50, 0.0), Coat::White),
        cushion(
            [0.135, 0.105, 0.09],
            [0.8; 2],
            [8, 14],
            at(0.0, 0.51, 0.115),
            Coat::Gold,
        ),
        hoop([0.135, 0.032], [6, 16], at(0.0, 0.335, 0.0), Coat::Silver),
        slab([0.055, 0.03, 0.02], at(-0.05, 0.13, 0.165), Coat::Red),
        slab([0.055, 0.03, 0.02], at(0.05, 0.13, 0.166), Coat::Sky),
    ];
    for e in [-1.0, 1.0] {
        parts.push(limb(
            &[
                on(e * 0.19, 0.24, 0.0, 0.082),
                on(e * 0.32, 0.06, 0.03, 0.078),
                on(e * 0.345, -0.20, 0.08, 0.060),
            ],
            [8, 3],
            Coat::Orange,
        ));
        parts.push(boss(
            [0.058, 0.08, 0.05],
            [6, 10],
            at(e * 0.35, -0.28, 0.09),
            Coat::White,
        ));
        parts.push(limb(
            &[
                on(e * 0.105, -0.12, 0.0, 0.105),
                on(e * 0.125, -0.40, 0.03, 0.095),
                on(e * 0.13, -0.62, 0.02, 0.080),
            ],
            [8, 3],
            Coat::Orange,
        ));
        parts.push(hoop(
            [0.093, 0.020],
            [6, 14],
            at(e * 0.126, -0.42, 0.03),
            Coat::White,
        ));
    }
    parts
}

/// The boots on the round step, beside the hatch.
fn boots() -> Vec<Generator> {
    let mut parts = Vec::new();
    for (x, z, turn) in [(0.86, -0.98, 0.25), (1.06, -0.80, 0.55)] {
        let at = |up: f32, out: f32, thick: f32| {
            [
                x + out * f32::sin(turn),
                STEP + up,
                z - out * f32::cos(turn),
                thick,
            ]
        };
        parts.push(limb(
            &[
                at(0.30, 0.0, 0.062),
                at(0.10, 0.0, 0.066),
                at(0.055, 0.06, 0.060),
                at(0.045, 0.15, 0.052),
            ],
            [8, 3],
            Coat::White,
        ));
        let [x, y, z, _] = at(0.30, 0.0, 0.0);
        parts.push(hoop([0.060, 0.016], [6, 14], [x, y, z], Coat::Orange));
    }
    parts
}

/// What hangs on its back: two bottles of air, a hose, rungs to its roof.
fn back() -> Vec<Generator> {
    let mut parts = Vec::new();
    for (i, x) in [-0.24, 0.24].into_iter().enumerate() {
        let foot = [x, STEP - 0.02, 1.27];
        parts.push(firm(bottle(
            foot,
            [0.19, 1.09],
            [Coat::Sky, Coat::White][i],
        )));
        parts.push(drum(
            0.05,
            0.14,
            10,
            plus(foot, [0.0, 1.09, 0.0]),
            Coat::Silver,
        ));
        parts.push(drum(
            0.20,
            0.06,
            24,
            plus(foot, [0.0, 0.72, 0.0]),
            Coat::Red,
        ));
    }
    parts.push(slab(
        [0.96, 0.07, 0.10],
        [0.0, STEP + 0.40, 1.14],
        Coat::Silver,
    ));
    parts.push(limb(
        &[
            [-0.24, STEP + 1.16, 1.27, 0.025],
            [-0.20, STEP + 1.42, 1.30, 0.025],
            [0.10, STEP + 1.50, 1.24, 0.025],
            [0.12, STEP + 1.36, 1.08, 0.025],
        ],
        [6, 4],
        Coat::Orange,
    ));
    for i in 0..5 {
        let y = STEP + 0.35 + 0.33 * i as f32;
        parts.push(rod([-1.22, y, 0.30], [-1.14, y, 0.62], 0.020, Coat::Silver));
        for z in [0.30, 0.62] {
            let x = if z < 0.5 { -1.22 } else { -1.14 };
            parts.push(rod([x, y, z], [0.86 * x, y, 0.86 * z], 0.016, Coat::Silver));
        }
    }
    parts
}

fn build_tree() -> Generator {
    let step = firm(drum(1.42, STEP, 28, [0.0, STEP / 2.0, 0.0], Coat::Printed));
    let body = Can {
        r: 1.17,
        h: 2.42,
        foot: 0.12,
        shoulder: 0.62,
    };
    let mut parts = vec![
        body.at([0.0, STEP - 0.02, 0.0], Coat::Shell),
        drum(1.46, 0.07, 28, [0.0, STEP - 0.05, 0.0], Coat::Clay),
    ];
    parts.extend(stripes([0.0, STEP + 0.30, 0.0], 1.17, 0.34));
    parts.extend(collar());
    parts.extend(hatch());
    parts.extend(suit());
    parts.extend(boots());
    parts.extend(back());
    for turn in [0.0, PI] {
        let at = [1.16 * turn.cos(), HATCH_Y + 0.25, 0.0];
        parts.extend(porthole(at, facing(turn), 0.22, Coat::Orange));
    }
    parts.push(Picture::Pot.at([1.195, HATCH_Y + 0.22, 0.0], facing(0.0), 0.34));
    parts.extend(Picture::Planet.plate(
        [0.0, HATCH_Y + 0.55, 1.165],
        facing(FRAC_PI_2),
        0.50,
        Coat::Navy,
    ));
    // Its vent, which hisses, and its aerial.
    let mut vent = bellows([0.55, 2.62, 0.35], [0.55, 2.98, 0.35], 0.15, 3);
    vent.audio = fx::seal_hiss();
    parts.push(vent);
    parts.push(drum(0.17, 0.05, 16, [0.55, 2.99, 0.35], Coat::Orange));
    parts.push(rod(
        [-0.45, 2.60, 0.40],
        [-0.45, 3.45, 0.40],
        0.018,
        Coat::Silver,
    ));
    parts.push(boss([0.055; 3], [6, 10], [-0.45, 3.47, 0.40], Coat::Amber));
    // Somebody waters this.
    let mut pot = Garden::new(3);
    pot.flower([-1.02, STEP + 0.24, -0.78], 0.42, Coat::Orange);
    pot.flower([-1.10, STEP + 0.24, -0.70], 0.34, Coat::Blossom);
    pot.flower([-0.94, STEP + 0.24, -0.70], 0.30, Coat::Red);
    parts.extend(pot.grown());
    parts.push(firm(cut_round(
        &[
            (0.0, 0.0),
            (0.12, 0.0),
            (0.17, 0.27),
            (0.14, 0.27),
            (0.13, 0.22),
            (0.0, 0.22),
        ],
        14,
        [-1.02, STEP, -0.76],
        Coat::Clay,
    )));
    nest(step, bind(parts))
}
