//! Cable gantry - where the city's wires cross a street (#972): a leaning
//! pole of concrete and a tower of petrol enamel, and between them a ladder
//! of iron under a bundle of cables that sag each in its own way. Lanterns
//! hang among them, a neon fan, a caged lamp; two crows own the place.

use crate::catalogue::items::fx::light::{Lamp, lit};
use crate::catalogue::items::util::{
    boss, carried, drum, firm, footing, limb, nest, quat_y, slab, turns,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::coats::Coat;
use super::fx;
use super::market::{bar, cable, cooler, crow, hung, lantern, plant, shrine};
use super::pack::packed;
use super::tubes::{FAN, Sketch};

pub struct CableArch;

impl CatalogueEntry for CableArch {
    fn slug(&self) -> &'static str {
        "cable_arch"
    }
    fn name(&self) -> &'static str {
        "Cable Gantry"
    }
    fn description(&self) -> &'static str {
        "Bundled cables over a street between two poles, hung with lanterns and a neon fan."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Prop
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Cyberpunk]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::CYBER_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 3.0,
            min_spawn_dist: 20.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// Where the tower and the pole stand, and how high the ladder lies.
const TOWER: f32 = 2.05;
const POLE: f32 = -2.10;
const LADDER: f32 = 4.42;

fn build_tree() -> Generator {
    let root = firm(slab([1.10, 0.24, 1.40], [TOWER, 0.12, 0.0], Coat::Stone));
    let mut hum = firm(slab([0.72, 3.0, 0.62], [TOWER, 1.72, 0.0], Coat::Petrol));
    hum.audio = fx::transformer_hum();
    let mut parts = vec![
        hum,
        firm(slab([1.00, 0.24, 1.40], [POLE, 0.12, 0.0], Coat::Stone)),
        // The pole leans a little out, as they all do.
        firm(limb(
            &[[POLE, 0.2, 0.0, 0.21], [POLE - 0.10, 5.35, 0.0, 0.13]],
            [14, 2],
            Coat::Rose,
        )),
        crow([0.62, LADDER + 0.07, -0.30], 0.34, 0.5),
        crow([-1.28, LADDER + 0.10, 0.28], 0.31, 2.4),
        fx::spark_burst([POLE + 0.32, 3.86, -0.02], 0xCAB1_E0F0),
    ];
    let mut plain = tower();
    plain.extend(pole());
    plain.extend(ladder());
    plain.push(cables());
    plain.push(lights());
    parts.extend(plain);
    parts.push(lit(
        boss([0.10, 0.13, 0.10], [8, 12], [-0.62, 3.62, 0.0], Coat::Bulb),
        Lamp::Bulb { over: 3.5 },
    ));
    let mut parts = packed(
        parts,
        &[(Coat::Dark, Coat::Iron), (Coat::Rubber, Coat::Iron)],
    );
    parts.push(footing(1.0, 1.3, [TOWER, 0.0], 3.0));
    parts.push(footing(0.9, 1.3, [POLE, 0.0], 3.0));
    nest(root, parts)
}

/// The tower's trim: its foot, its cap, a door to the front and a vent to
/// the back, a cooler, a stripe of warning, and the mast on its head.
fn tower() -> Vec<Generator> {
    let mut parts = vec![
        slab([0.80, 0.16, 0.70], [TOWER, 0.31, 0.0], Coat::Iron),
        slab([0.84, 0.10, 0.74], [TOWER, 3.25, 0.0], Coat::Iron),
        slab([0.50, 1.46, 0.04], [TOWER, 1.20, -0.32], Coat::Enamel),
        slab(
            [0.05, 0.22, 0.05],
            [TOWER - 0.17, 1.20, -0.35],
            Coat::Chrome,
        ),
        slab([0.40, 0.20, 0.05], [TOWER, 2.18, -0.315], Coat::Red),
        slab([0.46, 0.60, 0.04], [TOWER, 2.60, 0.315], Coat::Dark),
    ];
    for k in 0..5 {
        let y = 2.38 + 0.11 * k as f32;
        parts.push(slab([0.50, 0.045, 0.07], [TOWER, y, 0.33], Coat::Zinc));
    }
    for k in 0..6 {
        let coat = if k % 2 == 0 {
            Coat::Yellow
        } else {
            Coat::Rubber
        };
        parts.push(slab(
            [0.735, 0.085, 0.635],
            [TOWER, 0.46 + 0.085 * k as f32, 0.0],
            coat,
        ));
    }
    parts.extend(carried(
        cooler([0.0; 3], Coat::Zinc),
        [TOWER + 0.02, 2.72, -0.42],
        quat_y(0.0),
        0.72,
    ));
    for [x, z] in [[-0.26, -0.24], [0.26, -0.24], [0.26, 0.24], [-0.26, 0.24]] {
        parts.push(bar(
            [TOWER + x, 3.28, z],
            [TOWER + x * 0.75, 5.10, z],
            0.032,
            Coat::Iron,
        ));
    }
    for (k, y) in [3.72, 4.16, 4.66, 5.06].into_iter().enumerate() {
        let w = 0.52 - 0.035 * k as f32;
        parts.push(slab([w, 0.045, 0.03], [TOWER, y, -0.24], Coat::Iron));
        parts.push(slab([w, 0.045, 0.03], [TOWER, y, 0.24], Coat::Iron));
        parts.push(slab(
            [0.03, 0.045, 0.48],
            [TOWER - w / 2.0, y - 0.05, 0.0],
            Coat::Iron,
        ));
        parts.push(slab(
            [0.03, 0.045, 0.48],
            [TOWER + w / 2.0, y - 0.05, 0.0],
            Coat::Iron,
        ));
    }
    parts.extend(plant([TOWER - 0.32, 0.24, -0.50], 0.62, Coat::Red, 2));
    parts
}

/// The pole's irons: two arms with their insulators, a transformer, the
/// climbing pegs, a coil of spare cable - and a shrine at its foot.
fn pole() -> Vec<Generator> {
    let mut parts = shrine([POLE + 0.02, 0.24, -0.42], 0.78);
    parts.push(drum(0.245, 0.30, 14, [POLE, 0.38, 0.0], Coat::Iron));
    for y in [LADDER - 0.02, 5.02] {
        parts.push(slab([0.10, 0.10, 1.30], [POLE - 0.08, y, 0.0], Coat::Iron));
        for z in [-0.58, -0.32, 0.32, 0.58] {
            parts.push(drum(
                0.045,
                0.13,
                8,
                [POLE - 0.08, y + 0.11, z],
                Coat::Cream,
            ));
        }
    }
    parts.push(drum(0.21, 0.62, 16, [POLE + 0.30, 3.55, 0.06], Coat::Zinc));
    parts.push(drum(0.225, 0.06, 16, [POLE + 0.30, 3.86, 0.06], Coat::Iron));
    parts.push(slab(
        [0.30, 0.06, 0.10],
        [POLE + 0.12, 3.40, 0.06],
        Coat::Iron,
    ));
    parts.push(slab(
        [0.30, 0.06, 0.10],
        [POLE + 0.12, 3.70, 0.06],
        Coat::Iron,
    ));
    for k in 0..5 {
        let (y, side) = (2.5 + 0.36 * k as f32, if k % 2 == 0 { 0.2 } else { -0.2 });
        parts.push(bar(
            [POLE - 0.05, y, 0.0],
            [POLE - 0.05, y, side * 1.6],
            0.014,
            Coat::Iron,
        ));
    }
    for (y, coat) in [(2.55, Coat::Red), (2.66, Coat::Cream), (2.46, Coat::Yellow)] {
        parts.push(drum(0.235, 0.07, 14, [POLE - 0.04, y, 0.0], coat));
    }
    parts
}

/// The iron ladder the cables lie on.
fn ladder() -> Vec<Generator> {
    let mut parts = Vec::new();
    for z in [-0.30, 0.30] {
        parts.push(bar(
            [TOWER, LADDER, z],
            [POLE - 0.08, LADDER + 0.05, z],
            0.035,
            Coat::Iron,
        ));
    }
    for k in 0..9 {
        let x = 1.62 - 0.42 * k as f32;
        parts.push(slab(
            [0.045, 0.03, 0.62],
            [x, LADDER + 0.025, 0.0],
            Coat::Iron,
        ));
    }
    parts
}

/// Nine cables, each with its own colour and its own sag.
fn cables() -> Generator {
    const RUNS: [(Coat, f32, f32, f32, f32); 9] = [
        (Coat::Rubber, 4.52, -0.20, 0.10, 0.060),
        (Coat::Rubber, 4.54, 0.02, 0.22, 0.045),
        (Coat::Red, 4.53, 0.16, 0.34, 0.028),
        (Coat::Yellow, 4.51, -0.08, 0.46, 0.022),
        (Coat::Rubber, 4.55, 0.24, 0.56, 0.034),
        (Coat::Blue, 4.52, -0.26, 0.30, 0.024),
        (Coat::Rubber, 5.09, -0.32, 0.42, 0.018),
        (Coat::Rubber, 5.09, 0.32, 0.55, 0.018),
        (Coat::Pink, 5.08, 0.20, 0.66, 0.018),
    ];
    let mut sketch = Sketch::default();
    for (coat, y, z, sag, r) in RUNS {
        cable(
            &mut sketch,
            coat,
            [TOWER, y, z * 0.7],
            [POLE - 0.08, y + 0.03, z],
            sag,
            8,
            r,
        );
    }
    // Two that have come loose hang down and up again.
    cable(
        &mut sketch,
        Coat::Rubber,
        [1.55, 4.40, -0.24],
        [0.72, 4.42, -0.26],
        0.62,
        6,
        0.017,
    );
    cable(
        &mut sketch,
        Coat::Red,
        [-0.70, 4.40, 0.24],
        [-1.62, 4.42, 0.22],
        0.50,
        6,
        0.017,
    );
    sketch.at([0.0; 3])
}

/// Lanterns front and back, and the fan on its two irons.
fn lights() -> Generator {
    let mut sketch = Sketch::default();
    let papers = [Coat::Lantern, Coat::Bulb, Coat::Lantern];
    for (k, x) in [1.42, 1.02, -0.98, -1.40, -1.74].into_iter().enumerate() {
        let drop = [0.18, 0.40, 0.44, 0.20, 0.52][k];
        let z = if k % 2 == 0 { -0.325 } else { -0.31 };
        sketch.rod(Coat::Iron, [x, LADDER, z], [x, LADDER - drop, z], 0.008);
        lantern(&mut sketch, [x, LADDER - drop, z], 0.15, papers[k % 3]);
    }
    for (k, x) in [1.30, 0.30, -0.42].into_iter().enumerate() {
        let drop = [0.34, 0.20, 0.42][k];
        sketch.rod(
            Coat::Iron,
            [x, LADDER, 0.34],
            [x, LADDER - drop, 0.34],
            0.008,
        );
        lantern(
            &mut sketch,
            [x, LADDER - drop, 0.34],
            0.14,
            papers[(k + 1) % 3],
        );
    }
    for x in [-0.26, 0.42] {
        sketch.rod(Coat::Iron, [x, LADDER, -0.30], [x, 3.72, -0.30], 0.012);
    }
    sketch.picture(
        &FAN,
        [0.08, 3.62, -0.325],
        1.16,
        0.019,
        [Coat::Magenta, Coat::Cyan, Coat::Acid],
    );
    // The lamp's cage under the ladder.
    let hook = hung([-0.62, LADDER, 0.0], [-0.62, 3.80, 0.0], 0.0, 1.0);
    sketch.rod(Coat::Iron, [-0.62, LADDER, 0.0], hook, 0.012);
    sketch.drum(Coat::Iron, [-0.62, 3.72, 0.0], 0.15, 0.10, 0.5);
    for (_, turn) in turns(6) {
        let (s, c) = turn.sin_cos();
        sketch.rod(
            Coat::Iron,
            [-0.62 + 0.13 * c, 3.73, 0.13 * s],
            [-0.62 + 0.09 * c, 3.46, 0.09 * s],
            0.007,
        );
    }
    sketch.at([0.0; 3])
}
