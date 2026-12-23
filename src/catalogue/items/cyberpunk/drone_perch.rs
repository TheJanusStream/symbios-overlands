//! Drone perch - where the carriers rest (#972). A post of petrol enamel with
//! a ringed landing plate, a parcel locker round its foot; over the plate
//! hovers a drone as round as a bumblebee, one great eye in its face and a
//! parcel in its claws, and on the plate its sister sleeps.

use crate::catalogue::items::util::{
    boss, carried, cushion, drum, firm, footing, id_quat, limb, nest, plus, quat_y, slab, steady,
    turning, turns, wobbling,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::coats::Coat;
use super::fx;
use super::market::{bar, circle, plant};
use super::pack::packed;
use super::tubes::Sketch;

pub struct DronePerch;

impl CatalogueEntry for DronePerch {
    fn slug(&self) -> &'static str {
        "drone_perch"
    }
    fn name(&self) -> &'static str {
        "Drone Perch"
    }
    fn description(&self) -> &'static str {
        "A ringed landing post with a parcel locker; a round one-eyed drone hovers over it."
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
            clearance: 1.5,
            min_spawn_dist: 20.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The landing plate's top.
const PLATE: f32 = 2.36;

fn build_tree() -> Generator {
    let root = firm(slab([1.4, 0.2, 1.4], [0.0, 0.1, 0.0], Coat::Stone));
    let mut parts = vec![
        firm(slab([0.62, 1.10, 0.52], [0.0, 0.74, 0.0], Coat::Enamel)),
        firm(drum(0.10, 1.1, 12, [0.0, 1.80, 0.0], Coat::Iron)),
        firm(drum(0.62, 0.09, 24, [0.0, PLATE - 0.045, 0.0], Coat::Stone)),
    ];
    let mut plain = vec![
        slab([0.70, 0.06, 0.60], [0.0, 1.31, 0.0], Coat::Red),
        slab([0.66, 0.10, 0.56], [0.0, 0.25, 0.0], Coat::Iron),
        drum(0.17, 0.07, 14, [0.0, 1.37, 0.0], Coat::Iron),
        drum(0.655, 0.035, 24, [0.0, PLATE - 0.05, 0.0], Coat::Yellow),
    ];
    // The locker's doors, front and back, one of them ajar on a parcel.
    for side in [-1.0, 1.0] {
        for (i, x) in [-0.15, 0.15].into_iter().enumerate() {
            for k in 0..3 {
                let at = [x, 0.47 + 0.29 * k as f32, side * 0.265];
                let coat =
                    [Coat::Cream, Coat::Mint, Coat::Yellow][(i + k + (side > 0.0) as usize) % 3];
                plain.push(slab([0.265, 0.25, 0.022], at, coat));
                plain.push(slab(
                    [0.03, 0.08, 0.03],
                    plus(at, [0.09, 0.0, side * 0.01]),
                    Coat::Iron,
                ));
            }
        }
    }
    // Struts under the plate, and rungs up the post for whoever mends it.
    for (_, turn) in turns(4) {
        let (s, c) = (turn + 0.785).sin_cos();
        plain.push(bar(
            [0.08 * c, 1.88, 0.08 * s],
            [0.52 * c, PLATE - 0.09, 0.52 * s],
            0.022,
            Coat::Iron,
        ));
    }
    for y in [1.50, 1.72] {
        plain.push(bar([-0.20, y, 0.0], [0.20, y, 0.0], 0.015, Coat::Chrome));
    }
    plain.extend(plant([0.52, 0.2, -0.46], 0.55, Coat::Red, 5));

    let mut lit = Sketch::default();
    // The ring on the plate, and its cross.
    for i in 0..18 {
        let at = |i: usize| {
            let turn = std::f32::consts::TAU * i as f32 / 18.0;
            [0.50 * turn.cos(), PLATE + 0.012, 0.50 * turn.sin()]
        };
        lit.rod(Coat::Cyan, at(i), at(i + 1), 0.014);
    }
    lit.rod(
        Coat::Lantern,
        [0.0, PLATE - 0.02, -0.67],
        [0.0, PLATE - 0.10, -0.67],
        0.045,
    );
    plain.push(lit.at([0.0; 3]));
    let (asleep, soft) = body(false);
    plain.extend(carried(
        asleep,
        [0.12, PLATE + 0.17, 0.14],
        quat_y(0.6),
        0.62,
    ));
    parts.extend(plain);
    parts.extend(carried(soft, [0.12, PLATE + 0.17, 0.14], quat_y(0.6), 0.62));
    let mut parts = packed(parts, &[]);
    parts.push(footing(1.3, 1.3, [0.0, 0.0], 1.5));
    parts.push(hovering([-0.02, 3.30, -0.06]));
    nest(root, parts)
}

/// Where a drone's four rotors turn, from its middle.
const ROTORS: [[f32; 3]; 4] = [
    [-0.42, 0.17, -0.34],
    [0.42, 0.17, -0.34],
    [0.42, 0.17, 0.34],
    [-0.42, 0.17, 0.34],
];

/// A drone about the origin, its face to the front: what binds, and its two
/// round shells.
fn body(awake: bool) -> (Vec<Generator>, Vec<Generator>) {
    let soft = vec![
        cushion(
            [0.27, 0.23, 0.28],
            [0.9, 0.9],
            [14, 20],
            [0.0; 3],
            Coat::Yellow,
        ),
        boss(
            [0.235, 0.20, 0.13],
            [10, 18],
            [0.0, 0.01, -0.19],
            Coat::Enamel,
        ),
    ];
    let mut parts = Vec::new();
    for at in ROTORS {
        let [x, y, z] = at;
        parts.push(bar(
            [x * 0.3, 0.04, z * 0.3],
            [x, y - 0.06, z],
            0.024,
            Coat::Iron,
        ));
        parts.push(drum(0.042, 0.11, 10, [x, y - 0.05, z], Coat::Iron));
    }
    // Two dark belts round its back, like a bee's.
    for (z, r) in [(0.06, 0.281), (0.17, 0.236)] {
        parts.push(limb(
            &[
                [0.0, 0.0, z - 0.03, r * 0.985],
                [0.0, 0.0, z + 0.03, r * 0.955],
            ],
            [20, 2],
            Coat::Iron,
        ));
    }
    for x in [-0.10, 0.10] {
        parts.push(bar(
            [x * 0.7, 0.17, -0.20],
            [x * 1.5, 0.35, -0.27],
            0.009,
            Coat::Iron,
        ));
    }
    let mut eye = Sketch::default();
    if awake {
        eye.plate(Coat::Black, [0.0, 0.015, -0.315], 0.125, 0.03);
        circle(&mut eye, Coat::Cyan, [0.0, 0.015, -0.335], 0.095, 14, 0.014);
        eye.plate(Coat::Cyan, [-0.015, 0.025, -0.335], 0.036, 0.02);
    } else {
        eye.line(
            Coat::Cyan,
            &[
                [0.09, 0.02, -0.319],
                [0.05, -0.012, -0.325],
                [0.0, -0.022, -0.328],
                [-0.05, -0.012, -0.325],
                [-0.09, 0.02, -0.319],
            ],
            0.011,
        );
        // Its rotors stand still.
        for at in ROTORS {
            eye.bar(
                Coat::Chrome,
                plus(at, [0.0, 0.015, 0.0]),
                [0.44, 0.012, 0.045],
            );
        }
    }
    for x in [-0.15, 0.15] {
        eye.plate(Coat::Lantern, [x, 0.36, -0.275], 0.020, 0.03);
    }
    parts.push(eye.at([0.0; 3]));
    (parts, soft)
}

/// The one at work, rocking a little, its rotors a blur.
fn hovering(at: [f32; 3]) -> Generator {
    let (mut plain, mut soft) = body(true);
    // A parcel in its claws, tied with a ribbon.
    plain.push(slab([0.30, 0.20, 0.24], [0.0, -0.42, 0.0], Coat::Cream));
    plain.push(slab([0.306, 0.206, 0.04], [0.0, -0.42, 0.0], Coat::Red));
    plain.push(slab([0.04, 0.212, 0.246], [0.0, -0.42, 0.0], Coat::Red));
    for [x, z] in [[-0.16, -0.08], [0.16, -0.08], [0.16, 0.08], [-0.16, 0.08]] {
        plain.push(bar(
            [x * 0.7, -0.15, z],
            [x * 1.15, -0.30, z],
            0.012,
            Coat::Iron,
        ));
        plain.push(bar(
            [x * 1.15, -0.29, z],
            [x * 0.99, -0.43, z],
            0.012,
            Coat::Iron,
        ));
    }
    let hub = soft.remove(0);
    let mut parts = soft;
    parts.extend(packed(plain, &[(Coat::Black, Coat::Iron)]));
    for (i, spot) in ROTORS.into_iter().enumerate() {
        let way = if i % 2 == 0 { 900.0 } else { -900.0 };
        let blade = slab(
            [0.46, 0.010, 0.05],
            plus(spot, [0.0, 0.015, 0.0]),
            Coat::Chrome,
        );
        parts.push(turning(blade, [0.0, 1.0, 0.0], steady(way), Vec::new()));
    }
    let mut drone = turning(hub, [0.0, 1.0, 0.0], wobbling(8.0, 7.0), parts);
    drone.transform.translation = crate::pds::Fp3(at);
    drone.transform.rotation = id_quat();
    drone.audio = fx::drone_whir();
    drone
}
