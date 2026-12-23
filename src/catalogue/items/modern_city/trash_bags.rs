//! What waits for the morning's cart (#972): three sacks tied at the neck, a
//! fruit crate somebody has planted with geraniums and nobody has the heart
//! to take away, a newspaper bundle, and a pigeon that has found the bread.

use crate::catalogue::items::util::{
    assemble, boss, carried, firm, jitter, limb, quat_y, slab, turns,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::coats::Coat;
use super::ornament::pigeon;

pub struct TrashBags;

impl CatalogueEntry for TrashBags {
    fn slug(&self) -> &'static str {
        "trash_bags"
    }
    fn name(&self) -> &'static str {
        "Trash Bags"
    }
    fn description(&self) -> &'static str {
        "Three tied sacks and a bundle of papers beside a crate of geraniums, a pigeon at the crumbs."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Prop
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::ModernCity]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::CITY_POOR
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 1.0,
            min_spawn_dist: 20.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        let mut parts = sack([-0.30, 0.0, 0.20], 0.42, 0);
        parts.extend(sack([0.30, 0.0, 0.42], 0.34, 1));
        parts.extend(sack([-0.62, 0.0, -0.28], 0.27, 2));
        parts.extend(geraniums([0.45, 0.0, -0.18]));
        parts.extend(papers([-0.12, 0.0, -0.46]));
        parts.extend(pigeon([0.16, 0.0, -0.74], 2.2));
        for (i, turn) in turns(6) {
            let (s, c) = turn.sin_cos();
            parts.push(boss(
                [0.022, 0.012, 0.018],
                [4, 6],
                [
                    0.24 + 0.12 * c,
                    0.008,
                    -0.86 + (0.05 + 0.02 * jitter(i, 3)) * s,
                ],
                Coat::Cream,
            ));
        }
        assemble(parts)
    }
}

/// A sack with its weight in its foot, gathered and tied at the neck.
fn sack([x, y, z]: [f32; 3], r: f32, salt: usize) -> Vec<Generator> {
    let lean = 0.10 * jitter(salt, 1);
    let foot = [r, r * 0.78, r * 0.92];
    let mut parts = vec![
        firm(boss(foot, [10, 16], [x, y + r * 0.70, z], Coat::Black)),
        limb(
            &[
                [x, y + r * 1.15, z, r * 0.62],
                [x + lean * 0.6, y + r * 1.50, z, r * 0.24],
                [x + lean, y + r * 1.62, z, r * 0.12],
                [x + lean * 1.2, y + r * 1.76, z, r * 0.20],
                [x + lean * 1.4, y + r * 1.88, z + 0.02, r * 0.26],
            ],
            [9, 3],
            Coat::Black,
        ),
        boss(
            [r * 0.16, r * 0.07, r * 0.16],
            [6, 10],
            [x + lean, y + r * 1.62, z],
            Coat::Taxi,
        ),
    ];
    // Folds that run up to the knot.
    for (i, turn) in turns(5) {
        let (s, c) = (turn + 0.4 * jitter(i, salt + 7)).sin_cos();
        parts.push(limb(
            &[
                [x + 0.97 * r * c, y + r * 0.62, z + 0.89 * r * s, r * 0.03],
                [x + 0.80 * r * c, y + r * 1.12, z + 0.74 * r * s, r * 0.07],
                [
                    x + 0.22 * r * c + lean,
                    y + r * 1.50,
                    z + 0.2 * r * s,
                    r * 0.05,
                ],
            ],
            [5, 3],
            Coat::Black,
        ));
    }
    parts
}

/// The crate: slats on corner posts, earth, leaves and red heads.
fn geraniums(at: [f32; 3]) -> Vec<Generator> {
    let mut parts = vec![firm(slab([0.50, 0.22, 0.32], [0.0, 0.13, 0.0], Coat::Dark))];
    for side in [-1.0f32, 1.0] {
        for y in [0.06, 0.15, 0.24] {
            parts.push(slab([0.56, 0.07, 0.02], [0.0, y, side * 0.175], Coat::Wood));
            parts.push(slab([0.02, 0.07, 0.33], [side * 0.265, y, 0.0], Coat::Wood));
        }
    }
    for i in 0..5 {
        let x = -0.20 + 0.10 * i as f32;
        let z = 0.07 * jitter(i, 2);
        let high = 0.42 + 0.05 * jitter(i, 4);
        parts.push(boss(
            [0.085, 0.07, 0.085],
            [6, 9],
            [x, 0.29, z],
            Coat::Green,
        ));
        parts.push(limb(
            &[[x, 0.28, z, 0.010], [x + 0.02, high, z, 0.010]],
            [4, 2],
            Coat::Green,
        ));
        parts.push(boss(
            [0.050, 0.042, 0.050],
            [6, 9],
            [x + 0.02, high + 0.02, z],
            Coat::Red,
        ));
    }
    carried(parts, at, quat_y(-0.25), 1.0)
}

/// Yesterday's papers, tied both ways.
fn papers(at: [f32; 3]) -> Vec<Generator> {
    let mut parts: Vec<Generator> = (0..4)
        .map(|i| {
            let mut sheet = slab(
                [0.36, 0.055, 0.26],
                [0.0, 0.03 + 0.057 * i as f32, 0.0],
                if i % 2 == 0 { Coat::Cream } else { Coat::Ivory },
            );
            sheet.transform.rotation = quat_y(0.05 * jitter(i, 6));
            sheet
        })
        .collect();
    parts.push(slab([0.025, 0.245, 0.29], [0.0, 0.118, 0.0], Coat::Wood));
    parts.push(slab([0.39, 0.24, 0.025], [0.0, 0.118, 0.0], Coat::Wood));
    carried(parts, at, quat_y(0.5), 1.0)
}
