//! Pipe run - an Industrial-Park prop: four pipes on two steel trestles,
//! each painted by what it carries. Yellow gas and blue water run low, red
//! steam climbs over them in a loop that gives when it grows warm, green oil
//! comes up out of the ground through its valve. An enamel plate says which
//! is which without a word.

use std::f32::consts::PI;

use crate::catalogue::items::util::{bind, firm, id_quat, nest, quat_y, slab};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::coats::Coat;
use super::fittings::{Picture, collar, pipe, plate, rod, valve};

pub struct PipeRun;

impl CatalogueEntry for PipeRun {
    fn slug(&self) -> &'static str {
        "pipe_run"
    }
    fn name(&self) -> &'static str {
        "Pipe Run"
    }
    fn description(&self) -> &'static str {
        "Four pipes on steel trestles, painted by what they carry, with a loop, valves and enamel plates."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Prop
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::IndustrialPark]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::INDUSTRIAL_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 2.5,
            min_spawn_dist: 20.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// Half the run's length, and where its trestles stand along it.
const END: f32 = 3.0;
const TRESTLE: f32 = 2.1;
/// The tops of the trestles' two beams.
const LOW: f32 = 1.55;
const HIGH: f32 = 2.35;

fn trestle(z: f32) -> Vec<Generator> {
    let mut out = Vec::new();
    for x in [-0.95, 0.95] {
        out.push(firm(slab(
            [0.16, HIGH + 0.06, 0.16],
            [x, HIGH / 2.0 + 0.07, z],
            Coat::Steel,
        )));
        out.push(firm(slab([0.44, 0.32, 0.44], [x, 0.16, z], Coat::Stone)));
        out.push(slab([0.30, 0.07, 0.30], [x, 0.345, z], Coat::Steel));
    }
    out.push(slab([2.2, 0.14, 0.12], [0.0, HIGH - 0.07, z], Coat::Steel));
    out.push(slab([1.8, 0.12, 0.11], [0.0, LOW - 0.06, z], Coat::Steel));
    out.push(rod(
        [-0.95, 0.5, z],
        [0.95, LOW - 0.1, z],
        0.028,
        Coat::Steel,
    ));
    out.push(rod(
        [0.95, 0.5, z],
        [-0.95, LOW - 0.1, z],
        0.028,
        Coat::Steel,
    ));
    out
}

fn build_tree() -> Generator {
    let mut parts = trestle(TRESTLE);
    parts.extend(trestle(-TRESTLE).into_iter().skip(1));

    // Gas and water, straight through on the lower beam.
    parts.extend(pipe(
        &[[-0.52, LOW + 0.21, -END], [-0.52, LOW + 0.21, END]],
        0.3,
        0.21,
        Coat::Yellow,
    ));
    parts.extend(pipe(
        &[[0.05, LOW + 0.16, -END], [0.05, LOW + 0.16, END]],
        0.3,
        0.16,
        Coat::Blue,
    ));
    // Steam on the upper one, with its loop.
    let y = HIGH + 0.17;
    parts.extend(pipe(
        &[
            [-0.55, y, -END],
            [-0.55, y, -0.95],
            [-0.55, y + 1.25, -0.95],
            [-0.55, y + 1.25, 0.95],
            [-0.55, y, 0.95],
            [-0.55, y, END],
        ],
        0.30,
        0.17,
        Coat::Red,
    ));
    // Oil, up from the ground beside the run and away over it.
    parts.extend(pipe(
        &[[0.55, 0.0, 0.0], [0.55, y, 0.0], [0.55, y, END]],
        0.32,
        0.13,
        Coat::Green,
    ));
    parts.push(firm(slab(
        [0.62, 0.24, 0.62],
        [0.55, 0.12, 0.0],
        Coat::Stone,
    )));
    parts.extend(valve([0.55, 1.12, 0.0], [0.0, 0.0, -1.0], 0.26));
    parts.extend(valve([-0.52, LOW + 0.21, -0.2], [0.0, 1.0, 0.0], 0.30));
    parts.push(collar(
        [-0.52, LOW + 0.21, -0.2],
        [0.0, 0.0, 1.0],
        [0.30, 0.34],
        Coat::Steel,
    ));
    // White bands every few feet, so that a run shows its length.
    for z in [-1.35, 1.35] {
        parts.push(collar(
            [-0.52, LOW + 0.21, z],
            [0.0, 0.0, 1.0],
            [0.217, 0.22],
            Coat::White,
        ));
        parts.push(collar(
            [0.05, LOW + 0.16, z],
            [0.0, 0.0, 1.0],
            [0.167, 0.22],
            Coat::White,
        ));
    }

    // What burns and what is wet, on a plate at each end.
    parts.extend(plate(
        Picture::Flame,
        0.27,
        [0.0, 0.975, -TRESTLE - 0.01],
        id_quat(),
    ));
    parts.extend(plate(
        Picture::Drop,
        0.27,
        [0.0, 0.975, TRESTLE + 0.01],
        quat_y(PI),
    ));

    let mut root = firm(slab(
        [0.16, HIGH + 0.06, 0.16],
        [-0.95, HIGH / 2.0 + 0.07, -TRESTLE],
        Coat::Steel,
    ));
    root.transform.rotation = id_quat();
    nest(root, bind(parts))
}
