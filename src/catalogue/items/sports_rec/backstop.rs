//! The backstop of a poor ground (#972): a fence of wire on old pipes that
//! somebody painted. Children have woven strips of cloth through the mesh,
//! and together they make the Wave. A board keeps the count in chalk, a
//! plank on two crates is the bench, and the base is a slab somebody set in
//! the dust with care.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use crate::catalogue::items::util::{
    attach, bind, carried, drum, firm, footing, id_quat, limb, nest, quat_mul, quat_x, quat_y,
    quat_z, slab, strut, tipped, worn,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::bands::sheet;
use super::coats::{Coat, OLD_BANDS};
use super::figures::Figure;
use super::kit::{ball, net, set};

pub struct Backstop;

impl CatalogueEntry for Backstop {
    fn slug(&self) -> &'static str {
        "backstop"
    }
    fn name(&self) -> &'static str {
        "Backstop"
    }
    fn description(&self) -> &'static str {
        "Patched ball fence on painted pipes, coloured ribbons woven through its mesh into one long wave."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::SportsRec]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::SPORTS_POOR
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 3.5,
            min_spawn_dist: 26.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

const FLOOR: f32 = 0.50;
const HIGH: f32 = 3.2;

/// A panel of the fence, `wide`, its foot's middle at the origin: pipes,
/// wire, and the woven strips.
fn panel(wide: f32, phase: f32, pipes: Coat) -> Vec<Generator> {
    let mut parts = Vec::new();
    for y in [0.10, 1.62, HIGH] {
        parts.push(strut(
            [-wide / 2.0, y, 0.0],
            [wide / 2.0, y, 0.0],
            0.032,
            8,
            pipes.into(),
        ));
    }
    let mut wire = net([wide, HIGH - 0.12], 0.125, 0.011, Coat::Silver);
    wire = set(wire, [0.0, 0.11, 0.03], id_quat());
    parts.push(wire);
    // The strips go in and out of the mesh; what shows is a dash before it
    // and a gap where it runs behind.
    for (k, coat) in OLD_BANDS.into_iter().enumerate() {
        let dashes = (wide / 0.25) as usize;
        for i in 0..dashes {
            let x = -wide / 2.0 + 0.125 + 0.25 * i as f32;
            let at = |x: f32| {
                let t = (x + phase) / 7.4;
                2.15 - 0.135 * k as f32 - 0.32 * (TAU * t).sin()
            };
            let y = at(x);
            let slope = (at(x + 0.1) - at(x - 0.1)) / 0.2;
            let front = (i + k) % 2 == 0;
            let z = if front { 0.012 } else { 0.048 };
            parts.push(tipped(
                slab([0.265, 0.118, 0.010 + 0.002 * k as f32], [x, y, z], coat),
                quat_z(slope.atan()),
            ));
        }
    }
    parts
}

fn build_tree() -> Generator {
    let sole = firm(worn(
        [7.0, 0.50, 3.0],
        0.10,
        [0.0, FLOOR - 0.25, 0.0],
        Coat::Clay,
    ));
    let mut parts = Vec::new();
    const TURN: f32 = 0.62;
    const MID: f32 = 3.5;
    const WING: f32 = 1.9;
    let z = 1.02;
    let wing = |side: f32| {
        let x = side * (MID / 2.0 + WING / 2.0 * TURN.cos());
        ([x, FLOOR, z - WING / 2.0 * TURN.sin()], quat_y(side * TURN))
    };
    parts.extend(carried(
        panel(MID, 0.0, Coat::OldSky),
        [0.0, FLOOR, z],
        id_quat(),
        1.0,
    ));
    for side in [-1.0, 1.0] {
        let (at, turn) = wing(side);
        parts.extend(carried(
            panel(WING, side * 2.7, Coat::OldLeaf),
            at,
            turn,
            1.0,
        ));
    }
    // The posts, with a cap of paint on each.
    let end = MID / 2.0 + WING * TURN.cos();
    let near = z - WING * TURN.sin();
    let posts = [
        [-end, near],
        [-MID / 2.0, z],
        [0.0, z + 0.065],
        [MID / 2.0, z],
        [end, near],
    ];
    for (i, [x, pz]) in posts.into_iter().enumerate() {
        let coat = [
            Coat::OldYellow,
            Coat::OldOrange,
            Coat::OldWhite,
            Coat::OldOrange,
            Coat::OldYellow,
        ][i];
        parts.push(firm(drum(
            0.052,
            HIGH + 0.36,
            10,
            [x, FLOOR + HIGH / 2.0 + 0.02, pz],
            coat,
        )));
    }
    // A hood of wire leans out over the plate.
    let mut hood = net([MID, 1.15], 0.125, 0.011, Coat::Silver);
    hood = set(hood, [0.0, FLOOR + HIGH, z], quat_x(-0.95));
    parts.push(hood);
    let lip = [
        FLOOR + HIGH + 1.15 * 0.95_f32.cos(),
        z - 1.15 * 0.95_f32.sin(),
    ];
    for x in [-MID / 2.0, 0.0, MID / 2.0] {
        parts.push(limb(
            &[[x, FLOOR + HIGH, z, 0.030], [x, lip[0], lip[1], 0.026]],
            [8, 2],
            Coat::OldSky,
        ));
    }
    parts.push(strut(
        [-MID / 2.0, lip[0], lip[1]],
        [MID / 2.0, lip[0], lip[1]],
        0.030,
        8,
        Coat::OldSky.into(),
    ));
    // A sheet of plywood on one wing, a player on it.
    let (at, turn) = wing(1.0);
    let board = vec![
        slab([1.12, 1.30, 0.03], [0.0, 0.86, -0.055], Coat::OldWhite),
        slab([0.05, 1.36, 0.04], [-0.40, 0.86, -0.022], Coat::Ash),
        slab([0.05, 1.36, 0.04], [0.40, 0.86, -0.022], Coat::Ash),
        Figure::Server.drawn(
            [-0.02, 0.30, -0.072],
            id_quat(),
            0.98,
            [Coat::OldSky, Coat::OldOrange],
        ),
    ];
    parts.extend(carried(board, at, turn, 1.0));
    // The count, in chalk, on the other.
    let (at, turn) = wing(-1.0);
    let mut slate = vec![
        slab([1.05, 0.72, 0.035], [0.05, 1.02, -0.055], Coat::Night),
        slab([1.15, 0.05, 0.06], [0.05, 0.64, -0.06], Coat::Ash),
        slab([0.05, 1.04, 0.045], [-0.32, 1.13, -0.021], Coat::Ash),
        slab([0.05, 1.04, 0.045], [0.42, 1.13, -0.021], Coat::Ash),
    ];
    for i in 0..9 {
        let (row, k) = (i / 5, i % 5);
        let x = 0.38 - 0.10 * k as f32 - if k == 4 { -0.24 } else { 0.0 };
        let y = 1.18 - 0.30 * row as f32;
        let mark = slab([0.018, 0.20, 0.012], [x, y, -0.076], Coat::Chalk);
        slate.push(tipped(
            mark,
            quat_z(if k == 4 { 1.0 } else { 0.06 * (k as f32 - 1.0) }),
        ));
    }
    parts.extend(carried(slate, at, turn, 1.0));

    // The plate and its two boxes in chalk.
    let plate = sheet(
        [0.52, 0.52],
        &[[0.0, 1.0], [0.0, 0.45], [0.5, 0.0], [1.0, 0.45], [1.0, 1.0]],
        Coat::Chalk,
    );
    let base = FLOOR + 0.012;
    parts.push(set(
        plate,
        [0.0, base + 0.004, 0.02],
        quat_mul(quat_y(PI), quat_x(FRAC_PI_2)),
    ));
    for side in [-1.0, 1.0] {
        for x in [0.55, 1.35] {
            parts.push(slab(
                [0.06, 0.024, 1.5],
                [side * x, FLOOR, -0.42],
                Coat::Chalk,
            ));
        }
        for pz in [-1.14, 0.30] {
            parts.push(slab(
                [0.74, 0.022, 0.06],
                [side * 0.95, FLOOR, pz],
                Coat::Chalk,
            ));
        }
    }
    // A plank on two crates, a bucket of balls, two bats against the wire.
    for x in [-2.75, -1.75] {
        parts.push(firm(slab(
            [0.30, 0.36, 0.30],
            [x, FLOOR + 0.17, -0.92],
            Coat::Ash,
        )));
    }
    parts.push(firm(tipped(
        slab(
            [1.65, 0.05, 0.28],
            [-2.25, FLOOR + 0.375, -0.92],
            Coat::OldYellow,
        ),
        quat_z(0.012),
    )));
    parts.push(drum(
        0.17,
        0.30,
        14,
        [2.55, FLOOR + 0.14, -0.72],
        Coat::OldSky,
    ));
    for (i, [x, y, bz]) in [
        [2.50, 0.30, -0.76],
        [2.62, 0.31, -0.68],
        [2.54, 0.33, -0.63],
    ]
    .into_iter()
    .enumerate()
    {
        parts.extend(ball(
            [x, FLOOR + y, bz],
            0.065,
            &[
                Coat::OldWhite,
                [Coat::OldOrange, Coat::OldLeaf, Coat::OldYellow][i],
            ],
        ));
    }
    for (x, coat) in [(0.62, Coat::Ash), (0.80, Coat::OldOrange)] {
        parts.push(limb(
            &[
                [x, FLOOR, z - 0.34, 0.036],
                [x + 0.02, FLOOR + 0.42, z - 0.20, 0.033],
                [x + 0.03, FLOOR + 0.92, z - 0.03, 0.016],
            ],
            [8, 2],
            coat,
        ));
    }
    // One step up from the lawn.
    parts.push(firm(worn(
        [2.2, 0.5, 0.62],
        0.06,
        [0.0, 0.0, -1.68],
        Coat::Clay,
    )));
    let mut root = nest(sole, bind(parts));
    attach(&mut root, footing(6.7, 2.7, [0.0, 0.0], 3.5));
    root
}
