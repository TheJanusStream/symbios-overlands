//! Crab traps - a prop of the fishing hamlet (#972): last night's work.
//! Creels of bent withies and tarred net piled three and one, floats on their
//! lines in colours the sun has eaten, a coil of rope, a box of shells, and
//! one that got away and means to be seen doing it.

use std::f32::consts::{FRAC_PI_2, PI};

use crate::catalogue::items::pirate::rig::coil;
use crate::catalogue::items::steampunk::wrought::arc;
use crate::catalogue::items::util::{
    boss, firm, id_quat, nest, quat_mul, quat_x, quat_y, quat_z, slab,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::RESORT_POOR;
use super::coats::{Coat, Hue};
use super::figures::{crab, gull};
use super::icing::{Icing, bound, shell, starfish};

pub struct CrabTraps;

impl CatalogueEntry for CrabTraps {
    fn slug(&self) -> &'static str {
        "crab_traps"
    }
    fn name(&self) -> &'static str {
        "Crab Traps"
    }
    fn description(&self) -> &'static str {
        "Creels of withies and net in a pile, faded floats on their lines, and the one that got away."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Prop
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::CoastalResort]
    }
    fn prosperity_band(&self) -> ProsperityBand {
        RESORT_POOR
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 1.2,
            min_spawn_dist: 20.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// A creel's length, its half width and how high its hoops spring.
const LONG: f32 = 0.78;
const HALF: f32 = 0.235;
const SPRING: f32 = 0.12;
const TALL: f32 = SPRING + HALF + 0.03;

/// A creel about X on the origin: a slatted floor, hoops of bent withy,
/// laths, and a net of tarred cord over them.
pub(super) fn creel() -> Icing {
    let wood = Coat::Paint(Hue::Drift);
    let mut w = Icing::new();
    for i in 0..5 {
        let z = -0.20 + 0.10 * i as f32;
        w.block(wood, [LONG, 0.018, 0.060], [0.0, 0.030, z]);
    }
    let line = {
        let mut line = vec![[HALF, 0.02]];
        line.extend(arc([0.0, SPRING], HALF, [0.0, PI], 9));
        line.push([-HALF, 0.02]);
        line
    };
    let mut hoop = Icing::new();
    hoop.strap(wood, &line, [0.026; 2], 0.030, 0.0);
    hoop.block(wood, [2.0 * HALF, 0.030, 0.045], [0.0, 0.015, 0.0]);
    for i in 0..3 {
        let x = (LONG / 2.0 - 0.03) * (i as f32 - 1.0);
        w.set(&hoop, [x, 0.0, 0.0], quat_y(FRAC_PI_2));
    }
    // Laths along it.
    let out = HALF + 0.015;
    for a in [0.12, 0.30, 0.50, 0.70, 0.88] {
        let (s, c) = (PI * a).sin_cos();
        w.block_turned(
            wood,
            [LONG - 0.02, 0.012, 0.034],
            [0.0, SPRING + out * s, out * c],
            quat_x(FRAC_PI_2 - PI * a),
        );
    }
    // The net: cords that run round it aslant, both ways.
    const MESH: usize = 7;
    let ring: Vec<[f32; 2]> = {
        let mut ring = vec![[HALF - 0.006, 0.04]];
        ring.extend(arc([0.0, SPRING], HALF - 0.006, [0.0, PI], 6));
        ring.push([0.006 - HALF, 0.04]);
        ring
    };
    let step = (LONG - 0.06) / MESH as f32;
    let mut mesh = Icing::new();
    for (k, pair) in ring.windows(2).enumerate() {
        let [a, b] = [pair[0], pair[1]];
        for way in [0.0, 1.0] {
            let flip = if (k % 2 == 0) == (way == 0.0) {
                0.0
            } else {
                1.0
            };
            mesh.bar(
                Coat::Net,
                [step * flip, a[1], a[0]],
                [step * (1.0 - flip), b[1], b[0]],
                0.0085,
            );
        }
    }
    for i in 0..MESH {
        let x = -LONG / 2.0 + 0.03 + step * i as f32;
        w.set(&mesh, [x, 0.0, 0.0], id_quat());
    }
    // Its two ends, a net with a hole in it.
    let mut end = Icing::new();
    for i in 0..6 {
        let a = PI * (i as f32 + 0.5) / 6.0;
        let (s, c) = a.sin_cos();
        end.bar(
            Coat::Net,
            [HALF * c, SPRING + HALF * s, 0.0],
            [-0.10 * c, SPRING + 0.02 - 0.085 * s, 0.0],
            0.0085,
        );
    }
    let mouth = arc([0.0, SPRING + 0.045], 0.085, [0.0, 2.0 * PI], 9);
    end.strap(wood, &mouth, [0.020; 2], 0.020, 0.0);
    for e in [-1.0, 1.0] {
        w.set(&end, [e * (LONG / 2.0 - 0.03), 0.0, 0.0], quat_y(FRAC_PI_2));
    }
    w
}

/// A fish box on the origin, slatted, `wide` across.
pub(super) fn fish_box(wide: f32, hue: Hue) -> Icing {
    let coat = Coat::Paint(hue);
    let deep = 0.62 * wide;
    let mut w = Icing::new();
    w.block(coat, [wide - 0.02, 0.02, deep - 0.02], [0.0, 0.014, 0.0]);
    for i in 0..2 {
        let y = 0.058 + 0.095 * i as f32;
        for e in [-1.0, 1.0] {
            w.block(coat, [wide, 0.080, 0.018], [0.0, y, e * deep / 2.0]);
            w.block(
                coat,
                [0.018, 0.078, deep - 0.02],
                [e * (wide / 2.0 - 0.012), y, 0.0],
            );
        }
    }
    for e in [-1.0, 1.0] {
        for f in [-1.0, 1.0] {
            w.block(
                coat,
                [0.034, 0.20, 0.034],
                [e * (wide / 2.0 - 0.032), 0.10, f * (deep / 2.0 - 0.026)],
            );
        }
    }
    w
}

fn build_tree() -> Generator {
    // The pallet they stand on, the only thing here that is straight.
    let wood = Coat::Paint(Hue::Drift);
    let mut parts = vec![firm(slab([1.52, 0.09, 0.98], [0.0, 0.040, 0.08], wood))];
    let mut slats = Icing::new();
    for i in 0..6 {
        let z = -0.33 + 0.165 * i as f32;
        slats.block_turned(
            wood,
            [1.60, 0.026, 0.120],
            [0.0, 0.094, z],
            quat_y(0.012 * [1.0, -1.0, 0.5][i % 3]),
        );
    }
    parts.push(slats.here());
    let floor = 0.107;
    let one = creel();
    for (at, turn) in [
        ([-0.02, floor, -0.13], 0.05),
        ([0.03, floor, 0.37], -0.03),
        ([-0.04, floor + TALL - 0.060, 0.12], 0.10),
    ] {
        parts.push(one.part(at, quat_y(turn)));
    }
    // What stops a visitor: the pile's own middle, unseen among the nets.
    parts.push(firm(slab([0.66, 0.24, 0.80], [0.0, 0.24, 0.12], Coat::Net)));
    // The fourth has slid down and leans there.
    parts.push(one.part([-0.72, 0.02, -0.34], quat_mul(quat_y(1.12), quat_z(0.42))));
    // Floats on their lines.
    let hues = [
        Hue::OldPink,
        Hue::Lemon,
        Hue::OldBlue,
        Hue::OldWhite,
        Hue::Coral,
    ];
    let spots = [
        [0.60, 0.215, -0.33],
        [0.70, 0.205, -0.08],
        [0.52, 0.205, -0.52],
        [0.05, floor + 2.0 * TALL + 0.02, 0.06],
        [0.74, 0.095, -0.56],
    ];
    let mut cords = Icing::new();
    for (i, at) in spots.into_iter().enumerate() {
        parts.push(boss(
            [0.105, 0.095, 0.095],
            [8, 14],
            at,
            Coat::Paint(hues[i]),
        ));
        let [x, y, z] = at;
        cords.block(Coat::Paint(Hue::OldWhite), [0.034, 0.194, 0.194], [x, y, z]);
        cords.bar(
            Coat::Rope,
            [x, y + 0.08, z],
            [x - 0.12, y + 0.13, z + 0.06],
            0.012,
        );
        cords.bar(
            Coat::Rope,
            [x - 0.12, y + 0.13, z + 0.06],
            [0.10, 0.30 + 0.12 * (i % 3) as f32, 0.02],
            0.012,
        );
    }
    parts.push(cords.here());
    parts.extend(crate::catalogue::items::pirate::hull::moved(
        coil([0.0; 3], 0.19, 4),
        [0.72, floor, 0.40],
    ));
    // The box of shells.
    let box_at = [-0.06, 0.0, -0.78];
    parts.push(fish_box(0.50, Hue::OldBlue).part(box_at, quat_y(0.16)));
    let hues = [Hue::Shell, Hue::White, Hue::Peach, Hue::Aqua];
    for (i, hue) in hues.into_iter().enumerate() {
        let x = -0.15 + 0.10 * i as f32;
        let coats = [Coat::Paint(hue), Coat::Paint(Hue::White)];
        parts.push(shell(0.11, 5, coats, Coat::Paint(Hue::White)).part(
            [
                box_at[0] + x,
                0.13 + 0.01 * (i % 2) as f32,
                box_at[2] + 0.03 * (i % 3) as f32,
            ],
            quat_mul(quat_y(0.7 * i as f32), quat_x(-0.5)),
        ));
    }
    parts.push(starfish(0.085, Coat::Paint(Hue::Peach)).part(
        [0.42, 0.022, -0.86],
        quat_mul(quat_y(0.3), quat_x(FRAC_PI_2)),
    ));
    parts.extend(crab([0.34, 0.002, -0.92], 0.5, 1.15));
    parts.extend(gull([-0.18, floor + 2.0 * TALL - 0.078, 0.16], 2.4));
    let root = parts.remove(0);
    nest(root, bound(parts))
}
