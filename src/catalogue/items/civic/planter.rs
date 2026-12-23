//! Planter - a broad terracotta bowl on a stone foot, with a lemon tree,
//! lavender and ivy (#972). A prosperity-Rich scatter prop: somebody is paid
//! to water it.
//!
//! The bowl is one turned body, its lip and the cord pressed into its belly
//! included, so it reads as thrown and not as built. The tree gives the
//! height, the lavender the ring of colour under it, and the ivy breaks the
//! line of the lip. On the lip sits a snail, on its way to the lavender.

use crate::catalogue::items::solarpunk::plants::{Garden, Plant, outward};
use crate::catalogue::items::util::{
    assemble, boss, cut_round, firm, hoop, round, soil, thrown, turns, worn,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::{ProsperityBand, ProsperityTier, ThemeArchetype};

use super::coats::Coat;
use super::life;

/// The height of the earth and of the lip, and the lip's radius.
const EARTH: f32 = 0.585;
const LIP: f32 = 0.640;
const LIP_R: f32 = 0.565;

pub struct Planter;

impl CatalogueEntry for Planter {
    fn slug(&self) -> &'static str {
        "planter"
    }
    fn name(&self) -> &'static str {
        "Planter"
    }
    fn description(&self) -> &'static str {
        "Lemon tree, lavender and ivy in a broad terracotta bowl, with a snail on its lip."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Prop
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        super::all_themes()
    }
    fn prosperity_band(&self) -> ProsperityBand {
        ProsperityBand::only(ProsperityTier::Rich)
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 1.1,
            min_spawn_dist: 20.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

fn planting() -> Generator {
    let mut bed = Garden::new(5)
        .sides(5)
        .with(Plant::Lemon(1.75), [0.0, EARTH, 0.0], 20.0);
    for (i, turn) in turns(6) {
        let turn = turn + 0.5;
        let size = [0.64, 0.56, 0.68, 0.60, 0.70, 0.58][i];
        bed = bed.with(
            Plant::Lavender(size),
            round(turn, 0.315, EARTH),
            outward(turn),
        );
    }
    // The ivy goes over the lip to the front, to one side and behind.
    let falls = [
        (-1.95_f32, 2.0),
        (-1.62, 1.0),
        (-0.75, 1.0),
        (0.92, 1.0),
        (1.25, 2.0),
        (2.75, 2.0),
        (3.08, 1.0),
    ];
    for (turn, long) in falls {
        bed = bed.with(
            Plant::Ivy(long),
            round(turn, 0.470, EARTH + 0.01),
            outward(turn),
        );
    }
    bed.grown()
}

fn build_tree() -> Generator {
    let foot = worn([0.66, 0.40, 0.66], 0.02, [0.0, -0.10, 0.0], Coat::Stone);
    let step = cut_round(
        &[
            (0.0, 0.09),
            (0.310, 0.09),
            (0.310, 0.135),
            (0.285, 0.155),
            (0.235, 0.165),
            (0.0, 0.165),
        ],
        20,
        [0.0; 3],
        Coat::Stone,
    );
    let bowl = thrown(
        &[
            (0.0, 0.155),
            (0.215, 0.155),
            (0.200, 0.195),
            (0.260, 0.240),
            (0.400, 0.330),
            (0.485, 0.450),
            (0.505, 0.560),
            (0.548, 0.590),
            (LIP_R, 0.615),
            (0.550, LIP),
            (0.500, 0.636),
            (0.482, 0.590),
            (0.478, 0.545),
            (0.0, 0.545),
        ],
        22,
        [0.0; 3],
        Coat::Terracotta,
    );
    let mut parts = vec![
        firm(foot),
        step,
        firm(bowl),
        // The cord the potter pressed round it while it was wet.
        hoop([0.478, 0.015], [5, 26], [0.0, 0.435, 0.0], Coat::Terracotta),
        boss([0.485, 0.055, 0.485], [5, 18], [0.0, 0.555, 0.0], soil()),
        planting(),
    ];
    parts.extend(life::snail(round(-1.28, 0.532, LIP - 0.004), 1.1, 0.10));
    assemble(parts)
}
