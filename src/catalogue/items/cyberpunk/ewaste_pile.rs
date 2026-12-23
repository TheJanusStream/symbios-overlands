//! E-waste pile - what the towers throw down (#972): dead monitors, a
//! loudspeaker, a fan, a robot's arm that still points somewhere, coils of
//! cable. One screen has not given up and shows an eye; a sapling grows out
//! of another, and a cat has the best seat.

use crate::catalogue::items::util::{
    boss, carried, drum, firm, footing_disc, hoop, jitter, limb, nest, plus, quat_mul, quat_x,
    quat_y, quat_z, slab, tipped, worn,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::{Fp4, Generator};
use crate::seeded_defaults::ThemeArchetype;

use super::coats::Coat;
use super::fx;
use super::market::{bar, cat, clump, ring};
use super::pack::packed;
use super::tubes::{EYE, Sketch};

pub struct EwastePile;

impl CatalogueEntry for EwastePile {
    fn slug(&self) -> &'static str {
        "ewaste_pile"
    }
    fn name(&self) -> &'static str {
        "E-Waste Pile"
    }
    fn description(&self) -> &'static str {
        "A heap of dead screens and cable; one still shows an eye, a sapling grows from another."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Prop
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Cyberpunk]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::CYBER_POOR
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 1.3,
            min_spawn_dist: 20.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// Turned by `x`, then `z`, then about the upright.
fn askew(x: f32, y: f32, z: f32) -> Fp4 {
    quat_mul(quat_y(y), quat_mul(quat_x(x), quat_z(z)))
}

/// A dead monitor, its middle at `at`; without `glass` its case is open.
fn monitor(at: [f32; 3], turn: Fp4, size: f32, case: Coat, glass: bool) -> Vec<Generator> {
    let mut parts = vec![
        firm(worn([0.62, 0.50, 0.30], 0.04, [0.0, 0.0, -0.06], case)),
        slab([0.44, 0.36, 0.24], [0.0, 0.0, 0.20], Coat::Iron),
        slab([0.05, 0.03, 0.03], [0.20, -0.205, -0.215], Coat::Red),
        slab([0.05, 0.03, 0.03], [0.13, -0.205, -0.215], Coat::Iron),
    ];
    if glass {
        parts.push(slab([0.50, 0.34, 0.03], [0.0, 0.03, -0.205], Coat::Black));
    }
    carried(parts, at, turn, size)
}

/// Where the screen that still lives lies, and how.
const ALIVE: [f32; 3] = [0.05, 0.38, -0.38];

fn build_tree() -> Generator {
    // Trodden scrap to stand on, not a plinth.
    let root = firm(drum(1.02, 0.12, 14, [0.0, 0.06, 0.0], Coat::Rust));
    let look = askew(-0.24, 0.10, -0.05);
    let mut parts = monitor(
        [-0.42, 0.37, 0.24],
        askew(-0.10, 0.5, 0.0),
        1.05,
        Coat::Cream,
        true,
    );
    parts.extend(monitor(
        [0.44, 0.38, 0.28],
        askew(0.0, -0.35, 0.06),
        1.05,
        Coat::Zinc,
        true,
    ));
    parts.extend(monitor(ALIVE, look, 1.10, Coat::Cream, true));
    parts.extend(monitor(
        [-0.60, 0.31, -0.34],
        askew(0.2, 0.9, 0.5),
        0.80,
        Coat::Mint,
        true,
    ));
    parts.extend(monitor(
        [0.02, 0.88, 0.16],
        askew(-1.35, -0.18, 0.08),
        0.95,
        Coat::Zinc,
        false,
    ));

    let mut eye = Sketch::default();
    eye.picture(
        &EYE,
        [0.0, 0.033, -0.245],
        0.47,
        0.011,
        [Coat::Cyan, Coat::Magenta, Coat::Acid],
    );
    parts.push(tipped(eye.at(ALIVE), look));

    parts.extend(speaker());
    parts.extend(arm());
    parts.extend(coils());
    parts.extend(sapling([0.02, 1.02, 0.14]));
    parts.extend(cat([0.46, 0.655, 0.20], 0.40, -0.35, Coat::Iron));
    // Loose keys and boards, trodden flat.
    for i in 0..9 {
        let turn = i as f32 * 0.7 + 0.3 * jitter(i, 1);
        let out = 0.80 + 0.10 * jitter(i, 2);
        let at = [out * turn.cos(), 0.14, out * turn.sin()];
        let coat = [Coat::Enamel, Coat::Cream, Coat::Mint, Coat::Iron][i % 4];
        let size = [0.20 + 0.05 * jitter(i, 3), 0.035, 0.13];
        parts.push(tipped(slab(size, at, coat), askew(0.12, 1.9 * turn, 0.05)));
    }
    parts.push(electric([0.30, 0.62, -0.10]));
    // Nobody misses a second black among black things: each would be a draw.
    const PAINT: [(Coat, Coat); 6] = [
        (Coat::Black, Coat::Iron),
        (Coat::Rubber, Coat::Iron),
        (Coat::Dark, Coat::Iron),
        (Coat::Chrome, Coat::Zinc),
        (Coat::Leaf, Coat::Frond),
        (Coat::Enamel, Coat::Mint),
    ];
    let mut parts = packed(parts, &PAINT);
    parts.push(footing_disc(0.95, 1.3));
    nest(root, parts)
}

/// The sparks of the one that is still wired, and their crackle.
fn electric(at: [f32; 3]) -> Generator {
    let mut sparks = fx::spark_burst(at, 0xE0A5_7E00);
    sparks.audio = fx::electric_crackle();
    sparks
}

/// A loudspeaker on its side, two cones in its face.
fn speaker() -> Vec<Generator> {
    let mut parts = vec![
        firm(slab([0.40, 0.66, 0.34], [0.0; 3], Coat::Wood)),
        slab([0.36, 0.62, 0.02], [0.0, 0.0, -0.175], Coat::Rubber),
        ring([0.0, -0.11, -0.19], 0.135, 0.018, Coat::Zinc),
        ring([0.0, 0.17, -0.19], 0.075, 0.014, Coat::Zinc),
    ];
    let mut cones = Sketch::default();
    cones.plate(Coat::Iron, [0.0, -0.11, -0.19], 0.06, 0.02);
    cones.plate(Coat::Red, [0.0, 0.17, -0.19], 0.035, 0.02);
    parts.push(cones.at([0.0; 3]));
    carried(parts, [0.66, 0.33, -0.30], askew(0.12, 0.55, 1.45), 0.95)
}

/// A robot's arm out of the heap, its finger up.
fn arm() -> Vec<Generator> {
    let [a, b, c] = [
        [-0.52, 0.45, 0.10],
        [-0.86, 0.96, -0.02],
        [-0.62, 1.42, -0.16],
    ];
    let mut parts = vec![
        bar(a, b, 0.055, Coat::Yellow),
        bar(b, c, 0.045, Coat::Yellow),
        boss([0.085; 3], [8, 12], b, Coat::Iron),
        boss([0.070; 3], [8, 12], c, Coat::Iron),
        bar(
            plus(a, [0.0, 0.08, -0.08]),
            plus(b, [0.03, 0.0, -0.09]),
            0.016,
            Coat::Chrome,
        ),
    ];
    // One finger points, two are curled.
    parts.push(bar(c, plus(c, [0.07, 0.17, -0.03]), 0.020, Coat::Zinc));
    parts.push(bar(
        plus(c, [0.07, 0.16, -0.03]),
        plus(c, [0.09, 0.30, -0.04]),
        0.015,
        Coat::Zinc,
    ));
    for side in [-1.0, 1.0] {
        let knee = plus(c, [0.12, 0.07, 0.06 * side - 0.03]);
        parts.push(bar(c, knee, 0.020, Coat::Zinc));
        parts.push(bar(knee, plus(knee, [0.02, -0.09, 0.0]), 0.015, Coat::Zinc));
    }
    parts
}

/// Cable in coils, and lengths of it run down the heap.
fn coils() -> Vec<Generator> {
    let mut parts = Vec::new();
    for (k, coat) in [Coat::Rubber, Coat::Red, Coat::Rubber]
        .into_iter()
        .enumerate()
    {
        let r = 0.20 - 0.018 * k as f32;
        let at = [-0.26 + 0.02 * k as f32, 0.155 + 0.045 * k as f32, -0.76];
        parts.push(hoop([r, 0.024], [6, 20], at, coat));
    }
    let runs: [(Coat, &[[f32; 4]]); 3] = [
        (
            Coat::Yellow,
            &[
                [0.30, 0.90, -0.02, 0.017],
                [0.34, 0.70, -0.22, 0.017],
                [0.36, 0.34, -0.60, 0.017],
                [0.52, 0.14, -0.72, 0.017],
                [0.76, 0.14, -0.62, 0.017],
            ],
        ),
        (
            Coat::Red,
            &[
                [-0.10, 0.74, 0.40, 0.015],
                [-0.06, 0.40, 0.72, 0.015],
                [0.10, 0.14, 0.80, 0.015],
                [0.34, 0.14, 0.74, 0.015],
            ],
        ),
        (
            Coat::Rubber,
            &[
                [-0.24, 0.80, 0.10, 0.022],
                [-0.32, 0.72, -0.10, 0.022],
                [-0.24, 0.40, -0.40, 0.022],
                [-0.26, 0.16, -0.60, 0.022],
            ],
        ),
    ];
    for (coat, run) in runs {
        parts.push(limb(run, [6, 3], coat));
    }
    parts
}

/// A young tree out of the open monitor, in the soil somebody put there.
fn sapling(foot: [f32; 3]) -> Vec<Generator> {
    let mut parts = vec![
        limb(
            &[
                [foot[0], foot[1] - 0.10, foot[2], 0.026],
                [foot[0] + 0.03, foot[1] + 0.30, foot[2], 0.020],
                [foot[0] - 0.02, foot[1] + 0.62, foot[2] - 0.02, 0.012],
            ],
            [7, 3],
            Coat::Wood,
        ),
        slab(
            [0.40, 0.03, 0.30],
            plus(foot, [0.0, -0.02, 0.0]),
            Coat::Dark,
        ),
    ];
    const LEAVES: [([f32; 3], f32); 8] = [
        ([-0.02, 0.66, -0.02], 0.115),
        ([0.13, 0.56, -0.05], 0.095),
        ([-0.14, 0.54, 0.03], 0.10),
        ([0.05, 0.50, 0.12], 0.085),
        ([-0.05, 0.45, -0.13], 0.09),
        ([0.17, 0.40, 0.05], 0.065),
        ([-0.17, 0.38, -0.05], 0.060),
        ([0.03, 0.78, 0.0], 0.065),
    ];
    for (i, (by, r)) in LEAVES.into_iter().enumerate() {
        let coat = if i % 3 == 1 { Coat::Frond } else { Coat::Leaf };
        let turn = askew(0.4 * jitter(i, 4), 2.0 * jitter(i, 5), 0.4 * jitter(i, 6));
        parts.push(tipped(clump(plus(foot, by), r, coat), turn));
        parts.push(bar(
            plus(foot, [0.01, 0.34 + 0.03 * i as f32, 0.0]),
            plus(foot, by),
            0.007,
            Coat::Wood,
        ));
    }
    parts
}
