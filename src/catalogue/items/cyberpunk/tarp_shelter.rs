//! Tarp shelter - a night's lodging (#972): a patched sail between four
//! poles of four heights, a mattress on pallets, a fire in a barrel with a
//! kettle over it, and one warm lamp. A red umbrella keeps the rain off the
//! open side, and a cat has the pillow.

use crate::catalogue::items::fx::light::{Lamp, lit};
use crate::catalogue::items::util::{
    boss, cushion, drum, firm, footing, limb, nest, quat_mul, quat_x, quat_y, quat_z, slab, tipped,
    turns,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::coats::Coat;
use super::fx;
use super::market::{bar, canopy, cat, plant};
use super::pack::packed;
use super::tubes::Sketch;

pub struct TarpShelter;

impl CatalogueEntry for TarpShelter {
    fn slug(&self) -> &'static str {
        "tarp_shelter"
    }
    fn name(&self) -> &'static str {
        "Tarp Shelter"
    }
    fn description(&self) -> &'static str {
        "A patched sail on four crooked poles over a bed of pallets, a barrel fire and a lamp."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Cyberpunk]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::CYBER_POOR
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 3.5,
            min_spawn_dist: 30.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// Half the sail's width, and how high it hangs at a point: two corners up,
/// two down, its middle heavy with rain.
const SAIL: f32 = 1.62;
fn sail(x: f32, z: f32) -> f32 {
    let (u, v) = (x / SAIL, z / SAIL);
    2.42 - 0.42 * u * v - 0.20 * v - 0.26 * (1.0 - u * u) * (1.0 - v * v)
}

fn build_tree() -> Generator {
    let root = firm(slab([3.1, 0.20, 3.0], [0.0, 0.10, 0.0], Coat::Stone));
    let mut parts = Vec::new();

    // The poles, and the stays that hold them.
    let poles = [[-1.38, -1.34], [1.38, -1.34], [1.36, 1.34], [-1.38, 1.34]];
    for (k, [x, z]) in poles.into_iter().enumerate() {
        let out = 1.10;
        let (tx, tz) = (x * out, z * out);
        parts.push(bar(
            [x * 0.98, 0.12, z * 0.98],
            [tx, sail(tx, tz) + 0.10, tz],
            0.045,
            if k == 1 { Coat::Yellow } else { Coat::Wood },
        ));
        parts.push(bar(
            [tx, sail(tx, tz) + 0.02, tz],
            [x * 1.04, 0.16, z * 0.60],
            0.010,
            Coat::Cream,
        ));
    }
    parts.extend(canopy(
        [-SAIL, SAIL],
        [-SAIL, SAIL],
        [7, 7],
        0.016,
        sail,
        |i, k| match (i * 5 + k * 3) % 11 {
            0 => Coat::Yellow,
            4 => Coat::Cream,
            7 => Coat::Mint,
            _ => Coat::Blue,
        },
    ));
    // The back is hung with cloth against the wind.
    for (k, x) in [-1.12, -0.56, 0.0, 0.56, 1.12].into_iter().enumerate() {
        let top = sail(x, 1.46) - 0.01;
        let foot = 0.55 + 0.16 * ((k * 2) % 3) as f32;
        let coat = [Coat::Plum, Coat::Blue, Coat::Plum, Coat::Red, Coat::Plum][k];
        parts.push(tipped(
            slab(
                [0.58, top - foot, 0.022],
                [x, (top + foot) / 2.0, 1.44 + 0.012 * (k % 2) as f32],
                coat,
            ),
            quat_z(0.02 * (k as f32 - 2.0)),
        ));
    }
    parts.extend(bed());
    parts.extend(fire());

    // Crates that are a table, and what stands on them.
    parts.push(firm(slab(
        [0.62, 0.52, 0.50],
        [0.98, 0.45, 0.96],
        Coat::Deck,
    )));
    parts.push(tipped(
        slab([0.44, 0.34, 0.40], [0.94, 0.87, 0.98], Coat::Mint),
        quat_y(0.3),
    ));
    parts.push(drum(0.045, 0.11, 10, [1.18, 0.76, 0.82], Coat::Cream));
    parts.push(drum(0.035, 0.24, 10, [0.80, 1.15, 0.94], Coat::Frond));
    parts.extend(plant([1.12, 0.20, 0.36], 0.60, Coat::Yellow, 17));
    parts.extend(umbrella());

    // The lamp on its wire.
    let wire = sail(0.25, -0.35);
    parts.push(bar(
        [0.25, wire, -0.35],
        [0.25, 1.86, -0.35],
        0.009,
        Coat::Iron,
    ));
    parts.push(limb(
        &[[0.25, 1.80, -0.35, 0.16], [0.25, 1.91, -0.35, 0.05]],
        [14, 2],
        Coat::Red,
    ));
    parts.push(lit(
        boss(
            [0.085, 0.105, 0.085],
            [8, 12],
            [0.25, 1.76, -0.35],
            Coat::Bulb,
        ),
        Lamp::Bulb { over: 1.55 },
    ));
    parts.push(fx::brazier_flame([-0.72, 1.02, -0.56], 0xB7A2_F1A3));
    const PAINT: [(Coat, Coat); 7] = [
        (Coat::Mint, Coat::Cream),
        (Coat::Plum, Coat::Red),
        (Coat::Pink, Coat::Red),
        (Coat::Deck, Coat::Wood),
        (Coat::Rust, Coat::Red),
        (Coat::Chrome, Coat::Cream),
        (Coat::Acid, Coat::Yellow),
    ];
    let mut parts = packed(parts, &PAINT);
    parts.push(footing(3.0, 2.9, [0.0, 0.0], 3.5));
    nest(root, parts)
}

/// Two pallets, a mattress, a blanket thrown back, and whose bed it is.
fn bed() -> Vec<Generator> {
    let mut parts = Vec::new();
    for k in 0..6 {
        let z = 0.42 + 0.17 * k as f32;
        parts.push(slab([1.62, 0.035, 0.13], [-0.42, 0.385, z], Coat::Wood));
    }
    for x in [-1.14, -0.42, 0.30] {
        parts.push(firm(slab([0.12, 0.17, 0.98], [x, 0.285, 0.84], Coat::Wood)));
    }
    parts.push(cushion(
        [0.80, 0.10, 0.47],
        [0.35, 0.3],
        [8, 20],
        [-0.42, 0.49, 0.85],
        Coat::Cream,
    ));
    parts.push(cushion(
        [0.46, 0.075, 0.50],
        [0.4, 0.4],
        [8, 18],
        [-0.045, 0.553, 0.837],
        Coat::Plum,
    ));
    parts.push(cushion(
        [0.17, 0.085, 0.30],
        [0.7, 0.6],
        [8, 16],
        [-1.00, 0.62, 0.86],
        Coat::Pink,
    ));
    parts.extend(cat([-0.46, 0.575, 0.84], 0.40, 0.2, Coat::Iron));
    parts
}

/// The barrel, its holes red from within, and a kettle on two irons.
fn fire() -> Vec<Generator> {
    let at = [-0.72, 0.20, -0.56];
    let [x, y, z] = at;
    let mut parts = vec![
        firm(drum(0.29, 0.72, 16, [x, y + 0.36, z], Coat::Rust)),
        drum(0.30, 0.04, 16, [x, y + 0.24, z], Coat::Iron),
        drum(0.30, 0.04, 16, [x, y + 0.50, z], Coat::Iron),
    ];
    let mut coals = Sketch::default();
    coals.drum(Coat::Lantern, [x, y + 0.70, z], 0.245, 0.035, 0.0);
    for (i, turn) in turns(7) {
        let (s, c) = turn.sin_cos();
        let up = y + if i % 2 == 0 { 0.12 } else { 0.37 };
        coals.bar(
            Coat::Lantern,
            [x + 0.275 * c, up, z + 0.275 * s],
            [0.055, 0.075, 0.055],
        );
    }
    for by in [-0.09, 0.09] {
        coals.rod(
            Coat::Iron,
            [x - 0.36, y + 0.755, z + by],
            [x + 0.36, y + 0.755, z + by],
            0.012,
        );
    }
    parts.push(coals.at([0.0; 3]));
    parts.push(boss(
        [0.125, 0.10, 0.125],
        [10, 16],
        [x + 0.10, y + 0.85, z],
        Coat::Chrome,
    ));
    parts.push(bar(
        [x + 0.19, y + 0.86, z],
        [x + 0.31, y + 0.95, z],
        0.020,
        Coat::Chrome,
    ));
    parts.push(drum(0.03, 0.04, 8, [x + 0.10, y + 0.955, z], Coat::Iron));
    parts
}

/// An open umbrella of waxed paper, leaning on the front pole.
fn umbrella() -> Vec<Generator> {
    let lean = quat_mul(quat_y(0.5), quat_x(-1.05));
    let hub = [0.98, 0.72, -1.02];
    let at = |v: [f32; 3]| {
        crate::catalogue::items::util::plus(hub, crate::catalogue::items::util::turned(lean, v))
    };
    let shade = |[y, r]: [f32; 2]| {
        let [x, y, z] = at([0.0, y, 0.0]);
        [x, y, z, r]
    };
    let cone = [[0.24, 0.03], [0.17, 0.26], [0.0, 0.60]].map(shade);
    let mut parts = vec![limb(&cone, [18, 2], Coat::Red)];
    parts.push(bar(
        at([0.0, 0.26, 0.0]),
        at([0.0, -0.62, 0.0]),
        0.013,
        Coat::Wood,
    ));
    for (_, turn) in turns(9) {
        let (s, c) = turn.sin_cos();
        parts.push(bar(
            at([0.03 * c, 0.19, 0.03 * s]),
            at([0.57 * c, -0.02, 0.57 * s]),
            0.007,
            Coat::Wood,
        ));
    }
    parts
}
