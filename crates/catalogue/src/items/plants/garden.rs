//! The garden's plants by themselves (#2157): the 22 species that beds,
//! planters, greenhouses and fields are planted with, each as a thing one can
//! set down.
//!
//! They are not drawn a second time here. An entry plants one of its kind in a
//! `Garden` of its own and lets it grow, so a species that is redrawn in
//! `solarpunk/garden.lsys` changes on the shelf and in every bed at once.
//!
//! Three of them hang: wisteria from a rib, ivy and nasturtium over an edge.
//! Each is lifted so that its lowest tip is at the ground it is set on,
//! and from there whoever builds with it raises it to its beam or its wall.

use crate::items::solarpunk::plants::{Garden, Plant};
use crate::pds::Generator;
use crate::{CatalogueEntry, StructureRole};

/// One species of the garden on the shelf.
pub struct GardenPlant {
    slug: &'static str,
    name: &'static str,
    description: &'static str,
    plant: Plant,
    /// How far above the ground it is planted, in metres: 0 for all that
    /// stand, and as far as it hangs down for one that hangs.
    lifted: f32,
}

impl GardenPlant {
    const fn standing(
        slug: &'static str,
        name: &'static str,
        description: &'static str,
        plant: Plant,
    ) -> Self {
        Self::hanging(slug, name, description, plant, 0.0)
    }

    const fn hanging(
        slug: &'static str,
        name: &'static str,
        description: &'static str,
        plant: Plant,
        lifted: f32,
    ) -> Self {
        Self {
            slug,
            name,
            description,
            plant,
            lifted,
        }
    }
}

impl CatalogueEntry for GardenPlant {
    fn slug(&self) -> &'static str {
        self.slug
    }
    fn name(&self) -> &'static str {
        self.name
    }
    fn description(&self) -> &'static str {
        self.description
    }
    fn role(&self) -> StructureRole {
        StructureRole::Plant
    }
    fn build(&self, _local_did: &str) -> Generator {
        Garden::new(SEED)
            .sides(6)
            .with(self.plant, [0.0, self.lifted, 0.0], 0.0)
            .grown()
    }
}

/// Which of its kind stands on the shelf: one whose meadow tuft and whose lily
/// are in flower.
const SEED: u64 = 3;

pub const FERN: GardenPlant = GardenPlant::standing(
    "garden_fern",
    "Garden Fern",
    "A rosette of arching fronds, knee-high, for a shady bed.",
    Plant::Fern(1.0),
);
pub const TREE_FERN: GardenPlant = GardenPlant::standing(
    "garden_tree_fern",
    "Tree Fern",
    "A bare dark stem taller than a person, with a crown of long fronds on top.",
    Plant::TreeFern(2.2, 2.0),
);
pub const RUNNER_BEANS: GardenPlant = GardenPlant::standing(
    "garden_runner_beans",
    "Runner Beans",
    "Two vines wound up a pole, in red flower and long green pod.",
    Plant::Bean(2.0),
);
pub const SUNFLOWER: GardenPlant = GardenPlant::standing(
    "garden_sunflower",
    "Sunflower",
    "A stalk taller than a person, broad leaves and one great golden head.",
    Plant::Sunflower(1.8),
);
pub const NASTURTIUM: GardenPlant = GardenPlant::hanging(
    "garden_nasturtium",
    "Nasturtium",
    "Round leaves with a pale eye and orange flowers, on shoots that trail over an edge.",
    Plant::Nasturtium(6.0),
    0.24,
);
pub const CHARD: GardenPlant = GardenPlant::standing(
    "garden_chard",
    "Chard",
    "Broad dark leaves on stalks of red, yellow or pink.",
    Plant::Chard(1.0),
);
pub const LETTUCE: GardenPlant = GardenPlant::standing(
    "garden_lettuce",
    "Lettuce",
    "A closed pale head in a ruff of frilled leaves.",
    Plant::Lettuce(1.0),
);
pub const LAVENDER: GardenPlant = GardenPlant::standing(
    "garden_lavender",
    "Lavender",
    "A low cushion of thin stalks, each with a violet spike.",
    Plant::Lavender(1.0),
);
pub const TOMATO: GardenPlant = GardenPlant::standing(
    "garden_tomato",
    "Tomato Plant",
    "Tied to a stake, with trusses that ripen from green to red.",
    Plant::Tomato(1.4),
);
pub const MEADOW_TUFT: GardenPlant = GardenPlant::standing(
    "garden_meadow_tuft",
    "Meadow Tuft",
    "A tuft of long grass with a daisy, a poppy or a cornflower in it.",
    Plant::Tuft(1.0),
);
pub const WISTERIA: GardenPlant = GardenPlant::hanging(
    "garden_wisteria",
    "Wisteria",
    "Violet racemes with their leaves, to hang from a beam or a pergola.",
    Plant::Wisteria,
    0.55,
);
pub const REED_MACE: GardenPlant = GardenPlant::standing(
    "garden_reed_mace",
    "Reed Mace",
    "Tall blades and brown velvet heads, for the edge of a pond.",
    Plant::Reed(1.4),
);
pub const WATER_LILY: GardenPlant = GardenPlant::standing(
    "garden_water_lily",
    "Water Lily",
    "Notched round pads that lie on the water, and a flower among them.",
    Plant::Lily(1.0),
);
pub const LEMON_TREE: GardenPlant = GardenPlant::standing(
    "garden_lemon_tree",
    "Lemon Tree",
    "A small round-headed tree hung with yellow fruit.",
    Plant::Lemon(2.2),
);
pub const ROSE: GardenPlant = GardenPlant::standing(
    "garden_rose",
    "Rose Spray",
    "A spray of leaves with coral flowers and buds, for a wall or an arch.",
    Plant::Rose(1.6),
);
pub const IVY: GardenPlant = GardenPlant::hanging(
    "garden_ivy",
    "Ivy Shoot",
    "Dark lobed leaves on shoots that fall over the edge of a wall or a box.",
    Plant::Ivy(6.0),
    1.17,
);
pub const HOLLYHOCK: GardenPlant = GardenPlant::standing(
    "garden_hollyhock",
    "Hollyhock",
    "A spire of coral flowers over broad leaves, buds at its tip.",
    Plant::Hollyhock(1.9),
);
pub const PUMPKIN_VINE: GardenPlant = GardenPlant::standing(
    "garden_pumpkin_vine",
    "Pumpkin Vine",
    "Vines that run over the ground under big lobed leaves, with their pumpkins.",
    Plant::Pumpkin(5.0),
);
pub const PUMPKIN: GardenPlant = GardenPlant::standing(
    "garden_pumpkin",
    "Pumpkin",
    "One ripe ribbed pumpkin with its stem.",
    Plant::Gourd(0.4),
);
pub const DWARF_APPLE: GardenPlant = GardenPlant::standing(
    "garden_dwarf_apple",
    "Dwarf Apple Tree",
    "A small garden tree with a round head, full of red apples.",
    Plant::AppleTree(3.0),
);
pub const WHEAT: GardenPlant = GardenPlant::standing(
    "garden_wheat",
    "Wheat",
    "A clump of ripe wheat, its ears bent over.",
    Plant::Wheat(0.9),
);
pub const MAIZE: GardenPlant = GardenPlant::standing(
    "garden_maize",
    "Maize",
    "A stalk gone golden dry, with long bent leaves, its cobs and its tassel.",
    Plant::Maize(2.0),
);
