//! What would be scrap elsewhere and is a garden here: tyres painted and
//! planted with geraniums, a round-shouldered refrigerator that keeps ferns
//! now, a dead television with a cactus on every channel, and one flamingo
//! who has seen better lawns.

use std::f32::consts::FRAC_PI_2;

use crate::catalogue::items::util::{
    bind, boss, carried, cushion, drum, firm, hoop, jitter, limb, nest, quat_x, quat_z, round,
    slab, tipped, turns, worn,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::coats::Coat;
use super::garden::{Neck, flamingo, stood};

pub struct YardJunk;

impl CatalogueEntry for YardJunk {
    fn slug(&self) -> &'static str {
        "yard_junk"
    }
    fn name(&self) -> &'static str {
        "Yard Junk"
    }
    fn description(&self) -> &'static str {
        "A yard of treasures: painted tyres full of geraniums, a fridge that grows ferns, and a leaning flamingo."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Prop
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Suburban]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::SUB_POOR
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

/// Enamel in the shade of its own shelves.
const LINER: Coat = Coat::Paint([0.50, 0.66, 0.62]);
/// Young fern.
const FERN: Coat = Coat::Paint([0.17, 0.46, 0.05]);

fn build_tree() -> Generator {
    // The fridge is the mass the rest leans on.
    let [x, z] = [-0.42, 0.34];
    let fridge = firm(cushion(
        [0.34, 0.70, 0.31],
        [0.32, 0.25],
        [14, 24],
        [x, 0.74, z],
        Coat::Turquoise,
    ));
    let mut parts = vec![
        slab([0.58, 0.08, 0.50], [x, 0.04, z], Coat::Iron),
        // Its inside in a white rim, the shelves, and the door left open.
        slab([0.56, 1.12, 0.02], [x, 0.78, z - 0.306], Coat::White),
        slab([0.49, 1.05, 0.02], [x, 0.78, z - 0.312], LINER),
        slab([0.49, 0.025, 0.11], [x, 0.30, z - 0.345], Coat::Chrome),
        slab([0.49, 0.025, 0.11], [x, 0.68, z - 0.345], Coat::Chrome),
        slab([0.49, 0.025, 0.11], [x, 1.02, z - 0.345], Coat::Chrome),
        slab([0.46, 0.92, 0.03], [x, 0.78, z + 0.302], Coat::Iron),
    ];
    // The coil on its back.
    for i in 0..8 {
        let y = 0.40 + 0.108 * i as f32;
        parts.push(slab([0.41, 0.022, 0.03], [x, y, z + 0.325], Coat::Chrome));
    }
    parts.extend(stood(
        vec![
            firm(cushion(
                [0.31, 0.66, 0.055],
                [0.3, 0.3],
                [12, 20],
                [0.31, 0.0, 0.0],
                Coat::Turquoise,
            )),
            slab([0.05, 0.26, 0.05], [0.54, 0.05, -0.07], Coat::Chrome),
            slab([0.22, 0.05, 0.03], [0.30, 0.42, -0.06], Coat::Chrome),
            slab([0.50, 1.12, 0.02], [0.31, 0.0, 0.052], Coat::White),
            // Two bottles nobody has fetched since the ferns moved in.
            slab([0.42, 0.06, 0.09], [0.31, -0.30, 0.095], Coat::Chrome),
            drum(0.036, 0.20, 10, [0.22, -0.17, 0.10], Coat::Coral),
            drum(0.036, 0.16, 10, [0.34, -0.19, 0.10], Coat::Lemon),
        ],
        [x - 0.32, 0.76, z - 0.31],
        1.95,
    ));
    for (i, [fx, fy]) in [
        [-0.12, 0.31],
        [0.13, 0.31],
        [0.02, 0.69],
        [-0.13, 1.03],
        [0.12, 1.03],
    ]
    .into_iter()
    .enumerate()
    {
        parts.extend(fern([x + fx, fy, z - 0.365], i));
    }
    parts.extend(tyres([0.68, 0.0, 0.44]));
    parts.extend(television([0.40, 0.0, -0.30]));
    // He leans: one of his wires has gone soft.
    let bird = flamingo(Neck::High, [1.0, 0.0, -0.22], 2.0, 0.95);
    parts.extend(carried(bird, [-0.08, 0.07, 0.0], quat_z(-0.13), 1.0));
    parts.push(tipped(
        drum(0.19, 0.03, 16, [0.06, 0.18, 0.20], Coat::Chrome),
        quat_x(1.25),
    ));
    nest(fridge, bind(parts))
}

/// A fern in its pot, let go over the edge of a shelf.
fn fern(foot: [f32; 3], salt: usize) -> Vec<Generator> {
    let [x, y, z] = foot;
    let coat = [Coat::Stone, Coat::Tangerine, Coat::Lemon][salt % 3];
    let mut parts = vec![drum(0.052, 0.09, 10, [x, y + 0.045, z], coat)];
    parts.extend((0..7).map(|i| {
        let side = 0.045 * (i as f32 - 3.0) + 0.04 * jitter(i, salt);
        let [up, out] = [0.03 * jitter(i, salt + 5), 0.03 * (i % 2) as f32];
        limb(
            &[
                [x, y + 0.08, z, 0.010],
                [x + side * 0.5, y + 0.19 + up, z - 0.03 - out, 0.026],
                [x + side, y + 0.15 + up, z - 0.08 - out, 0.024],
                [x + side * 1.25, y + 0.03 + up, z - 0.10 - out, 0.010],
            ],
            [5, 3],
            FERN,
        )
    }));
    parts
}

/// Three tyres in three paints, geraniums over the top.
fn tyres(foot: [f32; 3]) -> Vec<Generator> {
    let [x, y, z] = foot;
    let mut parts = Vec::new();
    let coats = [Coat::White, Coat::Tangerine, Coat::White];
    for (i, coat) in coats.into_iter().enumerate() {
        let at = [
            x + 0.03 * jitter(i, 8),
            y + 0.11 + 0.20 * i as f32,
            z + 0.03 * jitter(i, 9),
        ];
        parts.push(firm(hoop([0.25, 0.115], [8, 22], at, coat)));
    }
    let top = y + 0.60;
    parts.push(boss([0.26, 0.13, 0.26], [6, 12], [x, top, z], Coat::Box));
    for (i, turn) in turns(8) {
        let [dx, _, dz] = round(turn, 0.17 + 0.05 * jitter(i, 4), 0.0);
        let up = top + 0.13 + 0.05 * jitter(i, 5);
        parts.push(boss(
            [0.055, 0.045, 0.055],
            [5, 8],
            [x + dx, up, z + dz],
            Coat::Flamingo,
        ));
    }
    parts
}

/// The television on a milk crate, rabbit ears up; a cactus where the
/// picture was.
fn television(foot: [f32; 3]) -> Vec<Generator> {
    let mut parts = vec![
        firm(slab([0.42, 0.30, 0.36], [0.0, 0.15, 0.0], Coat::Lemon)),
        slab([0.44, 0.05, 0.38], [0.0, 0.17, 0.0], Coat::White),
        firm(worn([0.56, 0.44, 0.36], 0.05, [0.0, 0.52, 0.0], Coat::Wood)),
        cushion(
            [0.185, 0.155, 0.02],
            [0.35, 0.35],
            [6, 16],
            [-0.055, 0.53, -0.178],
            Coat::Dark,
        ),
        limb(
            &[
                [-0.07, 0.40, -0.20, 0.05],
                [-0.07, 0.56, -0.21, 0.045],
                [-0.07, 0.62, -0.21, 0.02],
            ],
            [8, 2],
            Coat::Box,
        ),
        limb(
            &[
                [-0.07, 0.47, -0.21, 0.022],
                [0.02, 0.48, -0.22, 0.024],
                [0.025, 0.55, -0.22, 0.018],
            ],
            [7, 2],
            Coat::Box,
        ),
        boss([0.022; 3], [5, 8], [-0.07, 0.645, -0.21], Coat::Flamingo),
        // Its back: the board with its slits, the hump of the tube.
        slab([0.44, 0.32, 0.03], [0.0, 0.53, 0.180], Coat::Dark),
        worn([0.20, 0.18, 0.12], 0.03, [0.08, 0.57, 0.23], Coat::Iron),
    ];
    for i in 0..4 {
        let y = 0.43 + 0.055 * i as f32;
        parts.push(slab([0.14, 0.02, 0.02], [-0.13, y, 0.197], Coat::Lemon));
    }
    for y in [0.60, 0.51] {
        parts.push(tipped(
            drum(0.028, 0.04, 10, [0.205, y, -0.19], Coat::Chrome),
            quat_x(FRAC_PI_2),
        ));
    }
    for s in [-1.0, 1.0] {
        parts.push(limb(
            &[[0.02 * s, 0.73, 0.05, 0.012], [0.27 * s, 1.18, 0.10, 0.010]],
            [5, 2],
            Coat::Chrome,
        ));
    }
    stood(parts, foot, -0.35)
}
