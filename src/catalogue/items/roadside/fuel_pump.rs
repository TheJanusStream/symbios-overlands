//! Fuel Pump - a Roadside prop. A tall round-shouldered pump in cherry and
//! cream with a clock for a face, and on its head a lit globe with the
//! station's own saguaro at sunset. Its front looks to -Z; on its island
//! stand a bucket and a squeegee.

use std::f32::consts::{PI, TAU};

use crate::catalogue::items::util::{
    bind, boss, cushion, cut_round, disc, firm, hoop, limb, nest, quat_z, slab, tipped, upright,
    worn,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::{Fp4, Generator};
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::coats::Coat;
use super::signs::{self, Pen, back, circle, front};
use super::{desert, fx};

pub struct FuelPump;

impl CatalogueEntry for FuelPump {
    fn slug(&self) -> &'static str {
        "fuel_pump"
    }
    fn name(&self) -> &'static str {
        "Fuel Pump"
    }
    fn description(&self) -> &'static str {
        "Round-shouldered cherry pump with a clock face, a black hose and a glowing globe on its head."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Prop
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Roadside]
    }
    fn prosperity_band(&self) -> ProsperityBand {
        super::ROADSIDE_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 0.9,
            min_spawn_dist: 20.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

fn build_tree() -> Generator {
    let mut island = firm(worn(
        [1.02, 0.18, 0.80],
        0.06,
        [0.0, 0.09, 0.0],
        Coat::Concrete,
    ));
    island.audio = fx::neon_buzz();
    let mut parts = pump([0.0, 0.18, 0.0]);
    parts.extend(bucket([0.40, 0.18, -0.22]));
    parts.push(desert::drift([0.52, 0.11, 0.26], [0.34, 0.0, 0.42], 0.2));
    nest(island, bind(parts))
}

/// The pump, its foot at `at`: what the station's forecourt has three of.
/// The first part is its body.
pub(super) fn pump(at: [f32; 3]) -> Vec<Generator> {
    let mut parts = vec![
        firm(worn(
            [0.655, 1.02, 0.495],
            0.08,
            [0.0, 0.56, 0.0],
            Coat::Cherry,
        )),
        slab([0.56, 0.08, 0.40], [0.0, 0.03, 0.0], Coat::Iron),
        // Its shoulders and its head, one round mass.
        firm(cushion(
            [0.319, 0.52, 0.238],
            [0.62, 0.30],
            [14, 24],
            [0.0, 1.16, 0.0],
            Coat::Cream,
        )),
    ];
    let mut trim = Pen::new();
    // Bright bands where the two enamels meet, and at the foot.
    for (y, high, more) in [
        (1.075, 0.020, 0.012),
        (1.040, 0.014, 0.018),
        (0.115, 0.045, 0.014),
    ] {
        trim.block(
            Coat::Chrome,
            [0.655 + more, high, 0.495 + more],
            [0.0, y, 0.0],
        );
    }
    // Sunset stripes down the door and the back, a lock.
    for (x, coat) in [
        (-0.045, Coat::Amber),
        (0.0, Coat::Sunset),
        (0.045, Coat::Cream),
    ] {
        for z in [-0.249, 0.249] {
            trim.block(coat, [0.030, 0.78, 0.008], [x, 0.58, z]);
        }
    }
    trim.coin(Coat::Chrome, [0.018, 0.02], [0.23, 0.72, -0.252]);
    parts.push(trim.here());
    for (z, turn) in [(-0.246, front()), (0.246, back())] {
        parts.extend(clock([0.0, 1.32, z], turn));
    }
    parts.extend(globe([0.0, 1.66, 0.0]));
    parts.extend(hose());
    desert::set_down(parts, at)
}

/// The dial that counts: a hand a gallon.
fn clock(at: [f32; 3], turn: Fp4) -> Vec<Generator> {
    let mut face = Pen::new();
    face.sheet(Coat::Cream, &circle([0.0, 0.0], 0.185, 24), 0.004);
    for (i, [x, y]) in circle([0.0, 0.0], 0.152, 12).into_iter().enumerate() {
        let long = if i % 3 == 0 { 0.040 } else { 0.022 };
        let turn = -TAU * i as f32 / 12.0;
        face.block_turned(
            Coat::Dark,
            [0.011, long, 0.006],
            [x, y, 0.007],
            quat_z(turn),
        );
    }
    signs::hand(&mut face, Coat::Cherry, [0.0, 0.0], 0.9, 0.13);
    signs::hand(&mut face, Coat::Cherry, [0.0, 0.0], 0.9 + PI, 0.045);
    let ring = hoop([0.195, 0.020], [8, 28], at, Coat::Chrome);
    vec![face.part(at, turn), tipped(ring, upright())]
}

/// The lit glass on its neck: the same picture on both its faces.
fn globe(at: [f32; 3]) -> Vec<Generator> {
    let [x, y, z] = at;
    let middle = y + 0.32;
    let glass = disc(0.235, 0.17, 28, [x, middle, z], Coat::Opal);
    let mut parts = vec![
        cut_round(
            &[
                (0.0, -0.05),
                (0.13, -0.05),
                (0.13, 0.0),
                (0.07, 0.05),
                (0.09, 0.12),
                (0.0, 0.12),
            ],
            16,
            [x, y, z],
            Coat::Chrome,
        ),
        glass,
        tipped(
            hoop([0.238, 0.026], [8, 28], [x, middle, z], Coat::Chrome),
            upright(),
        ),
    ];
    let picture = signs::saguaro();
    for (far, turn) in [(-0.086, front()), (0.086, back())] {
        let mut pen = Pen::new();
        picture.paint(&mut pen, 0.36, [0.0, 0.0], 0.0);
        parts.push(pen.part([x, middle, z + far], turn));
    }
    parts
}

/// The hose from the pump's hip down in a loop and up to its nozzle.
fn hose() -> Vec<Generator> {
    let hang = |x: f32, y: f32, z: f32| [x, y, z, 0.022];
    let mut metal = Pen::new();
    metal.block(Coat::Chrome, [0.06, 0.10, 0.10], [-0.335, 1.14, 0.06]);
    metal.block(Coat::Chrome, [0.07, 0.05, 0.12], [-0.340, 0.74, -0.09]);
    metal.rod(
        Coat::Chrome,
        [-0.375, 0.68, -0.10],
        [-0.375, 0.93, -0.10],
        0.026,
        0.1,
    );
    metal.rod(
        Coat::Chrome,
        [-0.375, 0.92, -0.10],
        [-0.375, 0.985, -0.19],
        0.017,
        0.2,
    );
    metal.block(Coat::Iron, [0.022, 0.12, 0.05], [-0.375, 0.80, -0.145]);
    vec![
        metal.here(),
        limb(
            &[
                hang(-0.34, 1.16, 0.06),
                hang(-0.43, 1.10, 0.07),
                hang(-0.46, 0.80, 0.09),
                hang(-0.44, 0.40, 0.08),
                hang(-0.41, 0.24, 0.0),
                hang(-0.39, 0.38, -0.08),
                hang(-0.375, 0.69, -0.10),
            ],
            [8, 4],
            Coat::Rubber,
        ),
    ]
}

/// A bucket of water and the squeegee in it.
fn bucket(at: [f32; 3]) -> Vec<Generator> {
    let mut parts = vec![cut_round(
        &[
            (0.0, 0.0),
            (0.075, 0.0),
            (0.10, 0.19),
            (0.108, 0.19),
            (0.094, 0.16),
            (0.0, 0.16),
        ],
        14,
        [0.0; 3],
        Coat::Mint,
    )];
    let mut pen = Pen::new();
    pen.rod(
        Coat::Wood,
        [0.02, 0.12, 0.0],
        [0.085, 0.46, 0.05],
        0.011,
        0.0,
    );
    pen.rod(
        Coat::Rubber,
        [0.055, 0.465, 0.125],
        [0.115, 0.462, -0.025],
        0.016,
        0.0,
    );
    parts.push(pen.here());
    parts.push(boss(
        [0.04, 0.03, 0.05],
        [6, 8],
        [-0.03, 0.17, 0.02],
        Coat::Amber,
    ));
    desert::set_down(parts, at)
}
