//! Stone lantern - a Feudal-Japan prop (#972). A lantern of granite on six
//! sides, its roof curled up at the corners, a flame behind its stone
//! windows; a straw rope with paper streamers round its shaft.

use crate::catalogue::items::util::{cut_round, firm, nest};
use crate::catalogue::{CatalogueEntry, Footprint, Lining, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::coats::Coat;
use super::garden::{rock, stone_lantern};

pub struct StoneLantern;

impl CatalogueEntry for StoneLantern {
    fn slug(&self) -> &'static str {
        "stone_lantern"
    }
    fn name(&self) -> &'static str {
        "Stone Lantern"
    }
    fn description(&self) -> &'static str {
        "Six-sided granite lantern with a curled roof and a flame behind its stone windows."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Prop
    }
    fn lines_paths(&self) -> Option<Lining> {
        Some(Lining::Post {
            stride: 16.0,
            face: 0.0,
        })
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::FeudalJapan]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::FEUDAL_BAND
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

/// How much larger than a garden's own it stands.
const SIZE: f32 = 1.55;
/// The top of its step.
const STEP: f32 = 0.22;

fn build_tree() -> Generator {
    let root = firm(cut_round(
        &[
            (0.0, -0.35),
            (0.86, -0.35),
            (0.86, STEP - 0.03),
            (0.83, STEP),
            (0.0, STEP),
        ],
        6,
        [0.0; 3],
        Coat::Blocks,
    ));
    // The flame stands at 1.385 of the lantern's own two metres.
    let over = STEP + 1.385 * SIZE;
    let mut parts = stone_lantern([0.0, STEP - 0.01, 0.0], SIZE, Some(over));
    parts.push(rock(
        [0.52, STEP, 0.38],
        [0.20, 0.07, 0.15],
        0.6,
        Coat::Moss,
    ));
    parts.push(rock(
        [0.10, STEP + 2.55, 0.16],
        [0.26, 0.05, 0.20],
        0.3,
        Coat::Moss,
    ));
    nest(root, parts)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The lantern's flame glows: its light is authored on it.
    #[test]
    fn its_flame_glows() {
        assert!(crate::catalogue::items::util::has_emissive(
            &StoneLantern.build("")
        ));
    }
}
