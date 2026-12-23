//! Bamboo fence - a Feudal-Japan prop (#972). Four metres of tea-garden
//! fence: canes tied close below, an open grid above, a cap of bound
//! brushwood, and irises at its foot.

use crate::catalogue::items::util::{bind, firm, id_quat, jitter, nest, quat_y, slab, tipped};
use crate::catalogue::{CatalogueEntry, Footprint, Lining, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::coats::Coat;
use super::garden::{iris, rock};
use super::joinery::column;
use super::roofs::bar;

pub struct BambooFence;

impl CatalogueEntry for BambooFence {
    fn slug(&self) -> &'static str {
        "bamboo_fence"
    }
    fn name(&self) -> &'static str {
        "Bamboo Fence"
    }
    fn description(&self) -> &'static str {
        "Tea-garden fence of tied canes, open at the top under a cap of brushwood, irises at its foot."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Prop
    }
    fn lines_paths(&self) -> Option<Lining> {
        // The rails' span.
        Some(Lining::Run { length: 4.0 })
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::FeudalJapan]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::FEUDAL_BAND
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

/// Half its length, and the heights of its rails.
const HALF: f32 = 1.96;
const RAILS: [f32; 3] = [0.22, 0.96, 1.38];

fn build_tree() -> Generator {
    // What a visitor walks into: the canes' own thickness of earth and wood.
    let root = firm(slab([3.72, 0.92, 0.05], [0.0, 0.50, 0.0], Coat::OldBamboo));
    let mut parts = Vec::new();
    for e in [-1.0, 1.0] {
        parts.push(column(
            [e * HALF, 0.0],
            [-0.3, 1.62],
            0.075,
            Coat::CedarPlain,
        ));
        parts.push(column(
            [e * HALF, 0.004],
            [1.60, 1.655],
            0.10,
            Coat::SilverPlain,
        ));
    }
    let mut plain = Vec::new();
    // Canes side by side, each a square turned on another: eight-sided.
    let count = 34;
    for i in 0..count {
        let x = (i as f32 + 0.5) / count as f32 * 3.72 - 1.86;
        let top = 1.02 + 0.035 * jitter(i, 3);
        let coat = [Coat::OldBamboo, Coat::OldBamboo, Coat::Bamboo][(i * 7 + i / 5) % 3];
        for (k, turn) in [0.0_f32, 0.785].into_iter().enumerate() {
            let side = 0.079 - 0.002 * k as f32;
            let high = top - 0.004 * k as f32;
            plain.push(tipped(
                slab(
                    [side, high, side],
                    [x, high / 2.0 + 0.034 + 0.002 * k as f32, 0.0],
                    coat,
                ),
                quat_y(turn),
            ));
        }
        // A knot in every cane, at its own height.
        let y = 0.55 + 0.26 * jitter(i, 9);
        plain.push(slab([0.088, 0.018, 0.088], [x, y, 0.0], Coat::StrawPlain));
    }
    // The open grid above them.
    for i in 0..12 {
        let x = (i as f32 + 0.5) / 12.0 * 3.72 - 1.86;
        plain.push(tipped(
            slab([0.034, 0.56, 0.034], [x, 1.26, 0.0], Coat::Bamboo),
            quat_y(0.785),
        ));
    }
    for (k, y) in RAILS.into_iter().enumerate() {
        let thick = [0.075, 0.075, 0.045][k];
        for e in [-1.0, 1.0] {
            let z = e * [0.062, 0.062, 0.034][k];
            let y = y + 0.003 * e;
            plain.push(bar(
                [-1.95, y, z],
                [1.95, y, z],
                [thick * 0.6, thick],
                Coat::OldBamboo,
            ));
        }
        // Black cords, crossed, their ends hanging.
        for i in 0..5 {
            let x = -1.52 + 0.76 * i as f32 + 0.15 * (k % 2) as f32;
            for e in [-1.0, 1.0] {
                let z = -(thick * 0.6 + 0.055);
                let s = thick * 0.72;
                plain.push(bar(
                    [x - s, y - e * s, z - 0.002 * e],
                    [x + s, y + e * s, z + 0.002 * e],
                    [0.018, 0.024],
                    Coat::Cord,
                ));
                plain.push(bar(
                    [x + 0.012 * e, y - 0.02, z - 0.006],
                    [x + 0.035 * e, y - 0.15 - 0.02 * e, z - 0.010],
                    [0.014, 0.014],
                    Coat::Cord,
                ));
            }
        }
    }
    // Brushwood bound over the top, thicker at its ends.
    for i in 0..7 {
        let x = -1.62 + 0.54 * i as f32;
        plain.push(slab([0.05, 0.142, 0.182], [x, 1.565, 0.0], Coat::Cord));
    }
    parts.extend(bind(plain));
    parts.push(tipped(
        crate::catalogue::items::util::limb(
            &[
                [-1.93, 1.57, 0.0, 0.082],
                [-1.0, 1.555, 0.0, 0.064],
                [1.0, 1.555, 0.0, 0.064],
                [1.93, 1.57, 0.0, 0.082],
            ],
            [8, 3],
            Coat::CypressEdge,
        ),
        id_quat(),
    ));
    parts.push(rock(
        [1.36, 0.05, -0.34],
        [0.24, 0.17, 0.17],
        0.4,
        Coat::Granite,
    ));
    parts.push(rock(
        [1.70, 0.02, -0.28],
        [0.13, 0.12, 0.11],
        1.3,
        Coat::Moss,
    ));
    parts.extend(iris([1.02, 0.0, -0.32], 0.78, 3, 1));
    nest(root, parts)
}
