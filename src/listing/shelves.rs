//! The Catalogue's shelves (#2081): where a person looks for a thing they
//! have no word for.
//!
//! [`crate::catalogue::StructureRole`] and the themes are how the world generator sorts
//! the Catalogue, and [`crate::catalogue::CatalogueCategory`] follows them: of its 589
//! things 520 are "Buildings", a bench among them. A shelf is the answer to
//! "where would I look for it?": seven plain ones, and an eighth for the
//! ready-made worlds, which are no things - loading one replaces the world a
//! person has, so they never lie between a bench and a lantern.
//!
//! Everything stands on exactly one shelf, under one heading, in the order it
//! is shown. The pictures are packed by shelf in the same order
//! ([`super::pictures`]), so opening a shelf fetches one file and its first
//! rows are at the file's start.

use super::Thing;
use crate::catalogue::StreetKind;
use crate::catalogue::StructureRole;

/// One shelf of the Catalogue.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Shelf {
    #[default]
    Garden,
    Furniture,
    Houses,
    Nature,
    Life,
    Games,
    Vehicles,
    Worlds,
}

impl Shelf {
    pub const ALL: [Self; 8] = [
        Self::Garden,
        Self::Furniture,
        Self::Houses,
        Self::Nature,
        Self::Life,
        Self::Games,
        Self::Vehicles,
        Self::Worlds,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Garden => "Garden",
            Self::Furniture => "Furniture",
            Self::Houses => "Houses",
            Self::Nature => "Nature",
            Self::Life => "Animals and people",
            Self::Games => "Games",
            Self::Vehicles => "Vehicles and avatars",
            Self::Worlds => "Whole worlds",
        }
    }

    /// The name of its file of pictures, without the ending.
    pub fn file_stem(self) -> &'static str {
        match self {
            Self::Garden => "garden",
            Self::Furniture => "furniture",
            Self::Houses => "houses",
            Self::Nature => "nature",
            Self::Life => "life",
            Self::Games => "games",
            Self::Vehicles => "vehicles",
            Self::Worlds => "worlds",
        }
    }

    /// The shelf `thing` stands on.
    pub fn of(thing: Thing) -> Self {
        place_of(thing).0
    }

    /// What stands on this shelf, in the order it is shown: its headings, and
    /// under each the things.
    pub fn sections(self) -> Vec<(&'static str, Vec<Thing>)> {
        let mut placed: Vec<((usize, usize), &'static str, Thing)> = Thing::all()
            .filter_map(|thing| {
                let (shelf, heading, at) = place_of(thing);
                (shelf == self).then_some((at, heading, thing))
            })
            .collect();
        // Stable: things a list does not order keep the Catalogue's order.
        placed.sort_by_key(|(at, _, _)| *at);
        let mut sections: Vec<(&'static str, Vec<Thing>)> = Vec::new();
        for (_, heading, thing) in placed {
            match sections.last_mut() {
                Some((last, things)) if *last == heading => things.push(thing),
                _ => sections.push((heading, vec![thing])),
            }
        }
        sections
    }
}

/// What a list names, by hand: the things a role says too little about. A
/// lamp, a barrel and a tombstone are all "Prop" to the world generator.
/// Shelf, heading, and the slugs in the order they are shown; a slug stands
/// in one line only (`tests::a_slug_is_listed_once_and_is_there`).
const LISTED: &[(Shelf, &str, &[&str])] = &[
    (
        Shelf::Garden,
        "To sit and to see by",
        &[
            "bench",
            "deck_chair",
            "beach_umbrella",
            "lantern",
            "street_lamp",
            "stone_lantern",
            "campus_lamp",
            "gas_lamp",
            "solar_lamp",
            "brazier",
            "fire_bowl",
            "magic_flame",
        ],
    ),
    (
        Shelf::Garden,
        "Signs to write on",
        &["signpost", "message_board", "paper_note"],
    ),
    (
        Shelf::Garden,
        "Beds, pots and water",
        &[
            "garden_bed",
            "planter",
            "veggie_planter",
            "bonsai",
            "clay_pots",
            "urn",
            "fountain",
            "koi_pond",
            "well_house",
            "water_channel",
            "wind_pump",
            "beehive",
            "compost_heap",
            "scarecrow",
            "greenhouse",
            "poly_tunnel",
            "green_pavilion",
            "laundry_line",
        ],
    ),
    (
        Shelf::Garden,
        "Fences",
        &[
            "picket_fence",
            "rail_fence",
            "bamboo_fence",
            "iron_fence",
            "frontier_fence",
            "hitching_post",
            "guardrail",
        ],
    ),
    (
        Shelf::Garden,
        "Statues and flags",
        &[
            "statue",
            "statue_plinth",
            "idol",
            "gargoyle",
            "totem_pole",
            "torii_gate",
            "stone_cross",
            "column_drum",
            "banner",
            "banner_pole",
            "flagpole",
            "world_banner",
        ],
    ),
    (
        Shelf::Nature,
        "Stones and crystals",
        &[
            "standing_stone",
            "stone_circle",
            "runestone",
            "rune_stones",
            "obelisk_ring",
            "crystal_cluster",
            "monolith_shard",
            "glyph_stone",
            "glyph_rubble",
        ],
    ),
    (
        Shelf::Nature,
        "Mushrooms and strange growth",
        &[
            "glow_mushroom",
            "toadstool_ring",
            "fae_ring",
            "mana_font",
            "biolume_stalk",
            "tendril",
            "pod_cluster",
            "egg_sac",
            "husk_pods",
            "spore_vent",
            "creep_patch",
            "rot_patch",
            "spawning_pools",
        ],
    ),
    (Shelf::Nature, "Hills and burrows", &["burrow"]),
    (
        Shelf::Nature,
        "Dead wood and bones",
        &["dead_tree", "tumbleweed", "bone_pile", "tideline_bones"],
    ),
    (
        Shelf::Games,
        "Treasure hunts and races",
        &[
            "play_coin",
            "play_gem",
            "play_seed",
            "play_shrine",
            "play_beacon",
            "play_flame",
            "play_pressure_plate",
            "play_start_arch",
            "play_finish_arch",
            "play_lap_arch",
            "play_gate_arch",
            "play_gate_ring",
        ],
    ),
    (
        Shelf::Life,
        "In the streets and on the farm",
        &[
            "life_people",
            "life_dog",
            "life_corgi",
            "life_cat",
            "life_cows",
            "life_sheep",
            "life_horses",
            "life_goats",
            "life_pigs",
            "life_donkey",
            "life_hens",
            "life_rooster",
            "life_geese",
            "life_peacocks",
        ],
    ),
    (
        Shelf::Life,
        "By the water and in the air",
        &[
            "life_ducks",
            "life_swans",
            "life_flamingos",
            "life_penguins",
            "life_songbirds",
            "life_ravens",
            "life_parrots",
            "life_butterflies",
        ],
    ),
    (
        Shelf::Life,
        "In the wild",
        &[
            "life_deer",
            "life_rabbits",
            "life_squirrels",
            "life_fox",
            "life_wolves",
            "life_bear",
            "life_elephants",
            "life_zebras",
            "life_giraffes",
            "life_camels",
        ],
    ),
    (
        Shelf::Life,
        "Long ago and once upon a time",
        &[
            "life_unicorns",
            "life_dragon",
            "life_triceratops",
            "life_brachiosaurs",
            "life_tyrannosaur",
        ],
    ),
    (Shelf::Life, "Somewhere to sit", &["life_seat", "life_bed"]),
    (
        Shelf::Games,
        "Playground and sport",
        &[
            "swing_set",
            "carousel",
            "goalpost",
            "rec_court",
            "ball_court",
            "backstop",
            "players_bench",
            "bleachers",
            "scoreboard",
            "tire_stack",
            "traffic_cone",
            "pelican_bicycle",
        ],
    ),
    (
        Shelf::Vehicles,
        "To park and to moor",
        &[
            "parked_car",
            "minivan",
            "rover",
            "tractor",
            "wagon",
            "handcart",
            "wrecked_car",
            "burning_wreck",
            "dinghy",
            "longboat",
            "longship",
        ],
    ),
    (
        Shelf::Vehicles,
        "To travel",
        &["my_teleporter", "airlock_cabin"],
    ),
];

/// Every heading a rule gives rather than a list, after [`LISTED`]'s in the
/// order they are shown.
const HOUSES: &str = "Houses";
const TOWN: &str = "Town houses and halls";
const BUILDINGS: &str = "Other buildings";
const LANDMARKS: &str = "Large and famous";
const GATES: &str = "Gates to other worlds";
const PORTRAITS: &str = "Your picture on a stand";
const PLANTS: &str = "Trees and plants";
const PATTERNS: &str = "Patterns";
const THINGS: &str = "Furniture and useful things";
const MORE_GAMES: &str = "More for games";
const PORTS: &str = "Places for a craft";
const AVATARS: &str = "Avatars to wear";
const WEAR: &str = "Things to wear";
const WORLDS: &str = "Whole worlds";
const LIVES: &str = "More who live here";
const YARDS: &str = "For squares and yards";

/// The shelf and heading `thing` stands under, and where among the rest.
fn place_of(thing: Thing) -> (Shelf, &'static str, (usize, usize)) {
    let slug = thing.slug();
    for (list, (shelf, heading, slugs)) in LISTED.iter().enumerate() {
        if let Some(at) = slugs.iter().position(|listed| *listed == slug) {
            // Nature opens on its trees, which come from a rule.
            return (*shelf, heading, (10 + list, at));
        }
    }
    let (shelf, heading, rank) = match thing {
        Thing::World(_) => (Shelf::Worlds, WORLDS, 0),
        Thing::Avatar(_) => (Shelf::Vehicles, AVATARS, 0),
        Thing::Item(entry) => match (entry.street().map(|spec| spec.kind()), entry.role()) {
            (Some(StreetKind::Detached | StreetKind::Low), _) => (Shelf::Houses, HOUSES, 0),
            (Some(_), _) => (Shelf::Houses, TOWN, 50),
            (None, StructureRole::Plant) => (Shelf::Nature, PLANTS, 0),
            (None, StructureRole::Pattern) => (Shelf::Nature, PATTERNS, 90),
            (None, StructureRole::Attachment) => (Shelf::Vehicles, WEAR, 1),
            (None, StructureRole::Port) => (Shelf::Vehicles, PORTS, 90),
            (None, StructureRole::Dweller) => (Shelf::Life, LIVES, 90),
            (None, StructureRole::Yard) => (Shelf::Furniture, YARDS, 1),
            (None, StructureRole::Tool) => (Shelf::Games, MORE_GAMES, 90),
            (None, StructureRole::Prop) => (Shelf::Furniture, THINGS, 0),
            (None, StructureRole::Secondary) => (Shelf::Houses, BUILDINGS, 51),
            (None, StructureRole::Landmark) => (Shelf::Houses, LANDMARKS, 52),
            (None, StructureRole::Gateway) => (Shelf::Houses, GATES, 53),
            (None, StructureRole::Monument) => (Shelf::Houses, PORTRAITS, 54),
        },
    };
    (shelf, heading, (rank, 0))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn everything_stands_on_one_shelf_once() {
        let mut seen = HashSet::new();
        for shelf in Shelf::ALL {
            let sections = shelf.sections();
            assert!(!sections.is_empty(), "{shelf:?} is empty");
            let mut headings = HashSet::new();
            for (heading, things) in sections {
                assert!(headings.insert(heading), "{shelf:?} says {heading} twice");
                for thing in things {
                    assert_eq!(Shelf::of(thing), shelf);
                    assert!(seen.insert(thing.slug()), "{} twice", thing.slug());
                }
            }
        }
        assert_eq!(seen.len(), Thing::all().count());
    }

    #[test]
    fn a_slug_is_listed_once_and_is_there() {
        let mut seen = HashSet::new();
        for (_, heading, slugs) in LISTED {
            for slug in *slugs {
                assert!(seen.insert(slug), "{slug} is listed twice");
                assert!(Thing::by_slug(slug).is_some(), "{heading}: no {slug}");
            }
        }
    }

    /// What a person opens a shelf for is on it, near its front.
    #[test]
    fn the_shelves_hold_what_they_are_named_for() {
        for (shelf, slug) in [
            (Shelf::Garden, "bench"),
            (Shelf::Nature, "lsys_oak"),
            (Shelf::Houses, "medieval_street_detached"),
            (Shelf::Furniture, "market_stall"),
            (Shelf::Life, "life_people"),
            (Shelf::Games, "play_coin"),
            (Shelf::Vehicles, "avatar_boat_sloop"),
            (Shelf::Worlds, "worlds_medieval"),
        ] {
            let first = &shelf.sections()[0].1;
            assert!(
                first.iter().any(|thing| thing.slug() == slug),
                "{shelf:?} does not open with {slug}"
            );
        }
    }
}
