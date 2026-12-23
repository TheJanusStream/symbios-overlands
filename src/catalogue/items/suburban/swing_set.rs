//! The swings: a frame striped like a candy stick, a star over it, and two
//! seats that never quite hang still. The one on the right is taken: a teddy
//! bear got there first.

use std::f32::consts::FRAC_PI_2;

use crate::catalogue::items::util::{
    bind, boss, drum, firm, hoop, limb, nest, quat_z, slab, tipped, turning, wobbling, worn,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::coats::Coat;
use super::fx;
use super::garden::starburst;

pub struct SwingSet;

impl CatalogueEntry for SwingSet {
    fn slug(&self) -> &'static str {
        "swing_set"
    }
    fn name(&self) -> &'static str {
        "Swing Set"
    }
    fn description(&self) -> &'static str {
        "A swing set striped like a candy stick, a teddy bear on one of its two seats."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Prop
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Suburban]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::SUB_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 2.0,
            min_spawn_dist: 20.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The bar the swings hang from, half its length, and how far the legs
/// stand apart at the ground.
const BAR: f32 = 2.42;
const HALF: f32 = 1.85;
const SPLAY: f32 = 0.92;
/// A seat's height at rest, and how far apart its chains are.
const SEAT: f32 = 0.52;
const CHAINS: f32 = 0.23;

const BEAR: Coat = Coat::Paint([0.50, 0.25, 0.085]);

fn build_tree() -> Generator {
    let bar = firm(tipped(
        drum(0.05, 2.0 * HALF + 0.3, 12, [0.0, BAR, 0.0], Coat::Turquoise),
        quat_z(FRAC_PI_2),
    ));
    let mut parts = Vec::new();
    for s in [-1.0, 1.0] {
        for f in [-1.0, 1.0] {
            // A leg in six lengths, red and white by turns.
            let at = |t: f32| [s * (HALF + 0.22 * t), BAR * (1.0 - t), f * SPLAY * t];
            for i in 0..6 {
                let [a, b] = [at(i as f32 / 6.0), at((i + 1) as f32 / 6.0)];
                let coat = [Coat::Tangerine, Coat::White][i % 2];
                parts.push(limb(
                    &[[a[0], a[1], a[2], 0.045], [b[0], b[1], b[2], 0.045]],
                    [10, 2],
                    coat,
                ));
            }
            let foot = at(1.0);
            parts.push(firm(drum(
                0.10,
                0.05,
                12,
                [foot[0], 0.025, foot[2]],
                Coat::Iron,
            )));
        }
        let t = 0.62;
        let brace = |f: f32| [s * (HALF + 0.22 * t), BAR * (1.0 - t), f * SPLAY * t, 0.028];
        parts.push(limb(&[brace(-1.0), brace(1.0)], [8, 2], Coat::Lemon));
        parts.push(boss(
            [0.10; 3],
            [8, 12],
            [s * (HALF + 0.02), BAR, 0.0],
            Coat::Lemon,
        ));
    }
    parts.push(drum(0.018, 0.34, 8, [0.0, BAR + 0.20, 0.0], Coat::White));
    parts.extend(starburst(
        0.36,
        [0.0, BAR + 0.62, 0.0],
        Coat::Lemon,
        Coat::Tangerine,
    ));
    let mut parts = bind(parts);
    parts.push(swing(-0.88, Coat::Tangerine, Vec::new(), [13.0, 3.4]));
    parts.push(swing(
        0.88,
        Coat::Lemon,
        teddy([0.88, SEAT + 0.03, 0.0]),
        [8.0, 2.9],
    ));
    let mut root = with_ground(bar, parts);
    root.audio = fx::swing_creak();
    root
}

/// The frame nested on a sill of its own feet: the root stands on the ground.
fn with_ground(bar: Generator, mut parts: Vec<Generator>) -> Generator {
    parts.push(bar);
    let sill = firm(slab(
        [0.44, 0.06, 0.10],
        [HALF + 0.22, 0.01, SPLAY],
        Coat::Iron,
    ));
    nest(sill, parts)
}

/// A swing at `x`: its seat, its two chains and who sits there, turning about
/// the bar.
fn swing(x: f32, coat: Coat, rider: Vec<Generator>, [far, slow]: [f32; 2]) -> Generator {
    let hub = drum(0.012, 0.012, 6, [x, BAR, 0.0], Coat::Iron);
    let mut parts = vec![worn([0.56, 0.045, 0.24], 0.015, [x, SEAT, 0.0], coat)];
    for s in [-1.0, 1.0] {
        let at = x + s * CHAINS;
        parts.push(limb(
            &[[at, BAR, 0.0, 0.013], [at, SEAT, 0.0, 0.013]],
            [5, 2],
            Coat::Iron,
        ));
        parts.push(tipped(
            hoop([0.062, 0.015], [6, 12], [at, BAR, 0.0], Coat::Lemon),
            quat_z(FRAC_PI_2),
        ));
    }
    let mut parts = bind(parts);
    parts.extend(rider);
    turning(hub, [1.0, 0.0, 0.0], wobbling(far, slow), parts)
}

/// The bear, sitting on `foot` and holding on.
fn teddy(foot: [f32; 3]) -> Vec<Generator> {
    let [x, y, z] = foot;
    let mut parts = vec![
        boss([0.115, 0.13, 0.10], [10, 14], [x, y + 0.12, z + 0.01], BEAR),
        boss(
            [0.075, 0.085, 0.03],
            [8, 12],
            [x, y + 0.12, z - 0.083],
            Coat::Butter,
        ),
        boss(
            [0.105, 0.095, 0.095],
            [10, 14],
            [x, y + 0.31, z - 0.01],
            BEAR,
        ),
        boss(
            [0.045, 0.036, 0.040],
            [8, 10],
            [x, y + 0.29, z - 0.098],
            Coat::Butter,
        ),
        boss(
            [0.016, 0.012, 0.012],
            [6, 8],
            [x, y + 0.305, z - 0.138],
            Coat::Dark,
        ),
        hoop([0.075, 0.018], [6, 14], [x, y + 0.225, z], Coat::Turquoise),
    ];
    for s in [-1.0, 1.0] {
        parts.push(boss(
            [0.038, 0.038, 0.020],
            [6, 10],
            [x + s * 0.085, y + 0.395, z],
            BEAR,
        ));
        parts.push(boss(
            [0.011; 3],
            [5, 8],
            [x + s * 0.038, y + 0.335, z - 0.098],
            Coat::Dark,
        ));
        parts.push(limb(
            &[
                [x + s * 0.06, y + 0.05, z - 0.03, 0.048],
                [x + s * 0.09, y + 0.035, z - 0.20, 0.044],
            ],
            [8, 2],
            BEAR,
        ));
        parts.push(limb(
            &[
                [x + s * 0.09, y + 0.19, z, 0.036],
                [x + s * 0.17, y + 0.20, z - 0.02, 0.032],
                [x + s * (CHAINS - 0.005), y + 0.27, z, 0.036],
            ],
            [8, 2],
            BEAR,
        ));
    }
    parts
}
