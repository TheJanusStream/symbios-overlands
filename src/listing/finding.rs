//! Finding a thing in the Catalogue by typing a word for it (#2081).
//!
//! One search for everybody: the Catalogue window, the agent client's
//! `catalogue` listing and the render tool's `--catalogue-sizes` all ask
//! here, so they find the same things in the same order. Until #2081 the
//! window looked for the typed text anywhere in a name or a slug - "tree"
//! found 121 buildings, because their slugs hold "s-tree-t" - and the agents
//! had a matcher of their own.
//!
//! The rules, in the words of the help line under an empty result:
//!
//! - **Several words, each of them found.** "red lamp" is two words, and both
//!   must be there.
//! - **At the start of a word.** "tree" finds "Tree" and "trees", not
//!   "street". A plural finds the singular: "lamps" finds "Street Lamp".
//! - **Names first.** A thing named by the word stands before one that is
//!   called by it ([`EVERYDAY`]), then one filed under it (its section, role,
//!   theme or slug), then one whose description holds it.
//! - **Everyday words.** A person types "chest", "seat" or "sofa"; no name in
//!   the Catalogue holds them. [`EVERYDAY`] says what a word like that means
//!   here - written down by hand, short, and only where the name is not what
//!   a person would type.
//! - **Only when nothing at all starts with a word** is it looked for inside
//!   names, so "house" typed as "ouse" still finds something and "tree" never
//!   finds a street.

use super::avatars::{AVATARS, AvatarEntry};
use super::worlds::{Ground, WORLDS, WorldEntry};
use crate::catalogue::StreetKind;
use crate::catalogue::{CatalogueEntry, StructureRole, entries};
use crate::seeded::ChassisFamily;

/// Anything the Catalogue lists.
#[derive(Clone, Copy)]
pub enum Thing {
    /// Something to place: [`entries`].
    Item(&'static dyn CatalogueEntry),
    /// A ready-made avatar, which is worn: [`AVATARS`].
    Avatar(&'static AvatarEntry),
    /// A ready-made world, which is loaded: [`WORLDS`].
    World(&'static WorldEntry),
}

impl Thing {
    /// Everything there is, in the Catalogue's own order.
    pub fn all() -> impl Iterator<Item = Thing> {
        entries()
            .iter()
            .map(|e| Thing::Item(*e))
            .chain(AVATARS.iter().map(Thing::Avatar))
            .chain(WORLDS.iter().map(Thing::World))
    }

    /// The thing a slug names: the slugs of the three kinds share one
    /// namespace.
    pub fn by_slug(slug: &str) -> Option<Thing> {
        crate::catalogue::by_slug(slug)
            .map(Thing::Item)
            .or_else(|| super::avatars::avatar_by_slug(slug).map(Thing::Avatar))
            .or_else(|| super::worlds::world_by_slug(slug).map(Thing::World))
    }

    pub fn slug(self) -> &'static str {
        match self {
            Self::Item(e) => e.slug(),
            Self::Avatar(e) => e.slug,
            Self::World(e) => e.slug,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Item(e) => e.name(),
            Self::Avatar(e) => e.name,
            Self::World(e) => e.name,
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Item(e) => e.description(),
            Self::Avatar(e) => e.description,
            Self::World(e) => e.description,
        }
    }

    /// The headings it is filed under anywhere in the Catalogue: "wearable"
    /// has to find every wearable, because the app itself says to look for
    /// one (#1275 f255).
    fn labels(self) -> Vec<&'static str> {
        match self {
            Self::Item(e) => {
                let mut labels = vec![e.category().label(), e.role().label()];
                // A thing that suits every theme is told by none of them.
                if e.themes().len() < crate::seeded::ThemeArchetype::ALL.len() {
                    labels.extend(e.themes().iter().map(|t| t.label()));
                }
                labels
            }
            Self::Avatar(e) => {
                let mut labels = vec![
                    super::avatars::CATEGORY,
                    e.family_label(),
                    super::avatars::family_group(e.family()),
                ];
                labels.extend(e.craft_type().map(|craft| craft.label()));
                labels.extend(e.species().map(|species| species.family.name()));
                labels
            }
            Self::World(e) => {
                let mut labels = vec![super::worlds::CATEGORY, e.theme.label(), e.group()];
                match e.ground {
                    Ground::Procedural { land, place, biome } => {
                        labels.extend([land.label(), place.label(), biome.label()]);
                    }
                    Ground::Berlin(borough) => labels.push(borough.name()),
                }
                labels
            }
        }
    }

    /// What a person would call it, where its name does not say: the words of
    /// its kind, then [`EVERYDAY`]'s for it alone.
    fn everyday(self) -> impl Iterator<Item = &'static str> {
        let slug = self.slug();
        let kind = match self {
            Self::Item(e) => match (e.role(), e.street().map(|spec| spec.kind())) {
                (_, Some(StreetKind::House)) => "house home building flats apartments",
                (_, Some(StreetKind::Block)) => "building flats apartments block",
                (_, Some(StreetKind::Low)) => "house home building shop",
                (_, Some(StreetKind::Detached)) => "house home building villa",
                (_, Some(StreetKind::Hall)) => "building warehouse",
                (StructureRole::Gateway, _) => "gate portal door entrance arch travel",
                (StructureRole::Monument, _) => "picture portrait photo profile monument",
                (StructureRole::Attachment, _) => "clothes clothing wear",
                (StructureRole::Dweller, _) => "alive living inhabitants life",
                _ => "",
            },
            Self::Avatar(e) => match e.family() {
                ChassisFamily::Humanoid => "person human body character",
                ChassisFamily::Beast => "animal pet body character",
                ChassisFamily::Winged => "animal body character fly",
                ChassisFamily::Dinosaur => {
                    "animal body character dinosaur dino prehistoric reptile extinct jurassic"
                }
                ChassisFamily::Bug => "animal body character insect bug creepy crawly",
                ChassisFamily::Boat => "ship vehicle",
                ChassisFamily::Skiff => "car vehicle automobile",
                ChassisFamily::Helicopter => "vehicle fly aircraft",
                ChassisFamily::Airplane => "plane vehicle fly aircraft",
                ChassisFamily::Airship => "balloon zeppelin blimp vehicle fly aircraft",
            },
            Self::World(_) => "map place",
        };
        kind.split(' ').filter(|word| !word.is_empty()).chain(
            EVERYDAY
                .iter()
                .filter(move |(_, slugs)| slugs.contains(&slug))
                .flat_map(|(words, _)| words.split(' ')),
        )
    }
}

/// What a person would type, and what the Catalogue has for it: words apart
/// by spaces, then the slugs. A slug may stand in several lines. Only what a
/// name, a heading or [`Thing::everyday`]'s words for its kind do not already
/// say; `tests::every_everyday_word_names_something_there` holds the slugs to
/// the registry.
const EVERYDAY: &[(&str, &[&str])] = &[
    // --- Those who live in a world ---
    (
        "person villagers crowd folk passers-by npc humans",
        &["life_people"],
    ),
    (
        "farm animal cattle livestock",
        &[
            "life_cows",
            "life_sheep",
            "life_goats",
            "life_pigs",
            "life_horses",
            "life_donkey",
            "life_hens",
            "life_rooster",
            "life_geese",
            "life_ducks",
        ],
    ),
    (
        "herd",
        &["life_cows", "life_sheep", "life_goats", "life_deer"],
    ),
    ("chicken chickens", &["life_hens", "life_rooster"]),
    ("lamb", &["life_sheep"]),
    ("pony foal", &["life_horses"]),
    ("pet animal", &["life_dog", "life_corgi", "life_cat"]),
    ("puppy", &["life_dog", "life_corgi"]),
    ("kitten", &["life_cat"]),
    (
        "bird birds animal",
        &[
            "life_ducks",
            "life_swans",
            "life_flamingos",
            "life_penguins",
            "life_songbirds",
            "life_ravens",
            "life_parrots",
            "life_peacocks",
        ],
    ),
    ("sparrow robin", &["life_songbirds"]),
    ("crow crows", &["life_ravens"]),
    (
        "wild animal",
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
        "safari",
        &[
            "life_elephants",
            "life_zebras",
            "life_giraffes",
            "life_flamingos",
        ],
    ),
    ("stag doe", &["life_deer"]),
    ("bunny hare", &["life_rabbits"]),
    ("insect", &["life_butterflies"]),
    (
        "dinosaur dino prehistoric animal",
        &["life_triceratops", "life_brachiosaurs", "life_tyrannosaur"],
    ),
    ("t-rex trex", &["life_tyrannosaur"]),
    ("seat chair bench", &["life_seat"]),
    ("bed sleep", &["life_bed"]),
    // --- Growing things ---
    (
        "tree",
        &[
            "lsys_oak",
            "lsys_young_oak",
            "lsys_birch",
            "lsys_apple",
            "lsys_flowering_tree",
            "lsys_monopodial_tree",
            "lsys_sympodial_tree",
            "lsys_ternary_gravity",
            "lsys_ternary_props",
            "lsys_maple",
            "lsys_robinia",
            "lsys_poplar",
            "lsys_palm",
            "lsys_acacia",
            "lsys_mangrove",
            "lsys_yew",
            "lsys_hazel",
            "lsys_topiary_standard",
            "bonsai",
            "garden_dwarf_apple",
            "garden_lemon_tree",
            "garden_tree_fern",
            "lsys_baobab",
            "lsys_kapok",
            "lsys_banana",
        ],
    ),
    (
        "pine fir conifer evergreen christmas",
        &["lsys_monopodial_tree", "lsys_yew"],
    ),
    ("blossom sakura", &["lsys_flowering_tree"]),
    ("plane", &["lsys_sympodial_tree"]),
    ("lime", &["lsys_ternary_props"]),
    ("robinia locust", &["lsys_robinia"]),
    ("umbrella thorn", &["lsys_acacia"]),
    ("savanna", &["lsys_acacia", "lsys_baobab"]),
    (
        "flower flowers bloom",
        &[
            "lsys_coneflower",
            "garden_bed",
            "planter",
            "lsys_gorse",
            "lsys_flowering_tree",
            "garden_sunflower",
            "garden_hollyhock",
            "garden_lavender",
            "garden_rose",
            "garden_wisteria",
            "garden_nasturtium",
            "garden_water_lily",
            "garden_meadow_tuft",
            "lsys_siphon_lily",
        ],
    ),
    (
        "bush shrub hedge",
        &[
            "lsys_bush",
            "lsys_gorse",
            "lsys_hazel",
            "lsys_dead_shrub",
            "lsys_yew",
        ],
    ),
    (
        "climber vine creeper",
        &[
            "lsys_trailing_ivy",
            "garden_ivy",
            "garden_wisteria",
            "garden_runner_beans",
            "garden_rose",
        ],
    ),
    (
        "desert",
        &[
            "lsys_cactus",
            "lsys_agave",
            "lsys_prickly_pear",
            "tumbleweed",
            "lsys_dead_shrub",
        ],
    ),
    ("cactus succulent", &["lsys_agave", "lsys_prickly_pear"]),
    ("opuntia nopal", &["lsys_prickly_pear"]),
    (
        "jungle",
        &["lsys_kapok", "lsys_banana", "lsys_bamboo", "lsys_palm"],
    ),
    ("liana lianas ceiba", &["lsys_kapok"]),
    (
        "alien",
        &["lsys_siphon_lily", "lsys_nerve_fan", "lsys_glass_reed"],
    ),
    (
        "fantasy enchanted magic glowing",
        &["lsys_lantern_tree", "lsys_fiddlehead"],
    ),
    ("tropical beach", &["lsys_palm", "lsys_mangrove"]),
    ("tropical", &["lsys_banana"]),
    (
        "mushroom fungus",
        &["toadstool_ring", "fae_ring", "glow_mushroom"],
    ),
    (
        "vegetables veg allotment",
        &[
            "veggie_planter",
            "poly_tunnel",
            "greenhouse",
            "garden_bed",
            "garden_runner_beans",
            "garden_tomato",
            "garden_chard",
            "garden_lettuce",
            "garden_pumpkin",
            "garden_pumpkin_vine",
            "garden_maize",
        ],
    ),
    ("corn cereal crop", &["garden_maize", "garden_wheat"]),
    ("salad", &["garden_lettuce", "garden_chard"]),
    ("cattail bulrush reeds", &["garden_reed_mace"]),
    ("halloween", &["garden_pumpkin"]),
    (
        "fruit orchard",
        &["garden_lemon_tree", "garden_dwarf_apple", "lsys_apple"],
    ),
    ("pot tub", &["planter", "clay_pots", "urn", "bonsai"]),
    ("vase jar", &["urn", "clay_pots"]),
    (
        "rock stone boulder",
        &[
            "standing_stone",
            "stone_circle",
            "runestone",
            "rune_stones",
            "crystal_cluster",
        ],
    ),
    (
        "fractal",
        &["lsys_koch_island", "lsys_sierpinski", "lsys_branching"],
    ),
    // --- A garden and what stands in one ---
    (
        "seat chair sit sofa",
        &["bench", "deck_chair", "players_bench", "bleachers"],
    ),
    ("sunbed lounger", &["deck_chair"]),
    ("parasol sunshade shade", &["beach_umbrella"]),
    (
        "lamp light",
        &[
            "lantern",
            "stone_lantern",
            "floodlight",
            "floodlight_mast",
            "brazier",
            "light_pylon",
            "biolume_stalk",
        ],
    ),
    (
        "lantern",
        &["street_lamp", "campus_lamp", "gas_lamp", "solar_lamp"],
    ),
    (
        "path way walk",
        &[
            "lantern",
            "stone_lantern",
            "street_lamp",
            "campus_lamp",
            "gas_lamp",
            "solar_lamp",
            "road_sign",
            "rail_fence",
            "picket_fence",
            "garden_arch_gateway",
        ],
    ),
    (
        "fire campfire bonfire",
        &[
            "brazier",
            "fire_bowl",
            "play_flame",
            "barrel_fire",
            "signal_fire",
            "signal_beacon",
            "magic_flame",
            "burning_wreck",
        ],
    ),
    ("firewood logs", &["wood_pile", "kindling_pile"]),
    (
        "water",
        &[
            "fountain",
            "koi_pond",
            "well_house",
            "mana_font",
            "wind_pump",
        ],
    ),
    ("pond pool lake fish", &["koi_pond", "fountain"]),
    (
        "statue sculpture figure",
        &[
            "statue_plinth",
            "idol",
            "gargoyle",
            "totem_pole",
            "stela",
            "scarecrow",
        ],
    ),
    ("washing clothesline", &["laundry_line", "drying_rack"]),
    ("bee honey", &["beehive"]),
    // --- Animals by another name ---
    ("ladybug", &["avatar_animal_ladybird"]),
    (
        "bee honey bumble",
        &["avatar_animal_honeybee", "avatar_animal_bumblebee"],
    ),
    ("hornet yellowjacket", &["avatar_animal_wasp"]),
    ("dung beetle egyptian", &["avatar_animal_scarab"]),
    ("hercules beetle", &["avatar_animal_rhinoceros_beetle"]),
    ("cricket locust", &["avatar_animal_grasshopper"]),
    ("mantid", &["avatar_animal_praying_mantis"]),
    (
        "arachnid",
        &[
            "avatar_animal_jumping_spider",
            "avatar_animal_tarantula",
            "avatar_animal_garden_spider",
            "avatar_animal_black_widow",
            "avatar_animal_scorpion",
        ],
    ),
    (
        "wings flying fly",
        &[
            "avatar_animal_ladybird",
            "avatar_animal_stag_beetle",
            "avatar_animal_rhinoceros_beetle",
            "avatar_animal_scarab",
            "avatar_animal_bumblebee",
            "avatar_animal_honeybee",
            "avatar_animal_wasp",
            "avatar_animal_grasshopper",
            "avatar_animal_praying_mantis",
            "avatar_animal_butterfly",
            "avatar_animal_moth",
            "avatar_animal_dragonfly",
            "avatar_animal_pteranodon",
        ],
    ),
    ("trex rex tyrant", &["avatar_animal_tyrannosaurus"]),
    ("raptor", &["avatar_animal_velociraptor"]),
    ("pterodactyl pterosaur", &["avatar_animal_pteranodon"]),
    (
        "longneck brontosaurus sauropod",
        &["avatar_animal_brachiosaurus"],
    ),
    ("hadrosaur", &["avatar_animal_parasaurolophus"]),
    ("post letters", &["mailbox"]),
    // --- Things ---
    (
        "treasure",
        &["play_coin", "play_gem", "play_seed", "play_shrine"],
    ),
    (
        "chest box",
        &[
            "play_coin",
            "play_gem",
            "cargo_crate",
            "shipping_containers",
            "crate_conveyor",
        ],
    ),
    (
        "gold money token pickup collect",
        &["play_coin", "play_gem", "play_seed"],
    ),
    ("jewel diamond", &["play_gem", "crystal_cluster"]),
    (
        "barrel keg cask",
        &["rum_tuns", "oil_drums", "fuel_barrels"],
    ),
    (
        "sign signpost board",
        &[
            "signpost",
            "message_board",
            "paper_note",
            "road_sign",
            "notice_board",
            "billboard",
            "holo_billboard",
            "roadside_gateway",
        ],
    ),
    (
        "message poster news",
        &["message_board", "paper_note", "notice_board", "billboard"],
    ),
    (
        "text words write writing letters note letter label",
        &["message_board", "paper_note", "signpost"],
    ),
    (
        "flag",
        &["banner", "banner_pole", "world_banner", "sashimono"],
    ),
    (
        "rubbish trash garbage bin litter",
        &[
            "trash_bags",
            "dumpster",
            "recycling_bins",
            "scrap_pile",
            "scrap_heap",
            "yard_junk",
        ],
    ),
    ("bicycle", &["bike_rack"]),
    (
        "grave tomb tombstone",
        &[
            "gravestone",
            "pauper_graves",
            "mausoleum",
            "cemetery",
            "boot_hill",
        ],
    ),
    (
        "skeleton bones skull",
        &["bone_pile", "skull_rack", "tideline_bones"],
    ),
    ("soda drinks", &["vending_machine"]),
    ("computer screen", &["busted_terminal"]),
    // --- Buildings ---
    (
        "house home",
        &[
            "beach_house",
            "suburban_house",
            "farmhouse",
            "craftsman_bungalow",
            "minka",
            "machiya_row",
            "turf_house",
            "villa",
            "rowhouse_terrace",
            "trailer_home",
            "cob_roundhouse",
            "mudbrick_hut",
            "adobe_hut",
            "hedge_hut",
            "wattle_hovel",
            "homestead_shack",
        ],
    ),
    (
        "cottage cabin hut",
        &[
            "hedge_hut",
            "mudbrick_hut",
            "adobe_hut",
            "wattle_hovel",
            "homestead_shack",
            "fishing_shack",
            "prospector_shack",
            "cob_roundhouse",
            "turf_house",
            "medieval_street_detached",
            "fantasy_street_detached",
        ],
    ),
    (
        "shed",
        &[
            "rice_shed",
            "derelict_shed",
            "pole_barn",
            "detached_garage",
            "boathouse",
        ],
    ),
    (
        "shop store market kiosk",
        &[
            "corner_store",
            "general_store",
            "mini_mart",
            "market_stall",
            "trade_stall",
            "produce_stand",
            "boardwalk_shops",
            "market_hall",
            "neon_kiosk",
            "bait_stand",
        ],
    ),
    (
        "castle fort fortress palace",
        &[
            "medieval_castle",
            "lake_castle",
            "fae_lake_palace",
            "medieval_hill_fort",
            "nordic_ring_fort",
            "headland_redoubt",
            "fortified_ruin",
        ],
    ),
    (
        "church temple shrine",
        &[
            "chapel",
            "cathedral",
            "stave_church",
            "church",
            "drowned_abbey",
            "ruined_chapel",
            "ruined_temple",
            "causeway_temple",
            "lakeside_shrine",
            "pagoda",
        ],
    ),
    (
        "ruin old",
        &[
            "ruined_temple",
            "ruined_wall",
            "ruined_chapel",
            "drowned_abbey",
            "column_drum",
            "fortified_ruin",
        ],
    ),
    ("pyramid", &["ziggurat", "step_pyramid"]),
    (
        "skyscraper",
        &["neon_megatower", "data_spire", "office_block"],
    ),
    (
        "pub inn bar tavern",
        &["harbour_tavern", "saloon", "mead_hall"],
    ),
    (
        "cafe restaurant food",
        &["roadside_diner", "tea_house", "produce_stand"],
    ),
    (
        "school university college",
        &["lecture_hall", "portable_classroom", "dormitory", "library"],
    ),
    (
        "theatre theater stage concert",
        &["amphitheatre", "waterfront_concert_hall"],
    ),
    (
        "telescope stars",
        &["observatory", "hilltop_observatory", "brass_observatory"],
    ),
    ("mill", &["watermill", "windmill", "sawtooth_mill"]),
    ("prison", &["jail"]),
    ("petrol fuel", &["gas_station", "fuel_pump", "fuel_depot"]),
    ("train bus station stop", &["bus_shelter", "transit_stop"]),
    (
        "tent shelter camp",
        &["tarp_shelter", "lean_to", "survivor_lean_to"],
    ),
    ("gazebo pavilion", &["green_pavilion"]),
    (
        "pier dock harbour harbor quay",
        &[
            "jetty",
            "resort_pier",
            "neon_dock",
            "river_landing",
            "container_crane_quay",
        ],
    ),
    // --- Play ---
    (
        "game play fun",
        &[
            "play_coin",
            "play_gem",
            "play_seed",
            "play_start_arch",
            "play_finish_arch",
            "play_gate_ring",
            "play_pressure_plate",
            "carousel",
            "swing_set",
            "rec_court",
            "ball_court",
            "goalpost",
        ],
    ),
    (
        "race racing course track",
        &[
            "play_start_arch",
            "play_finish_arch",
            "play_lap_arch",
            "play_gate_arch",
            "play_gate_ring",
            "tyre_stack",
            "tire_stack",
            "tire_wall",
            "traffic_cone",
        ],
    ),
    ("checkpoint hoop", &["play_gate_arch", "play_gate_ring"]),
    ("button switch", &["play_pressure_plate"]),
    ("playground", &["swing_set", "carousel"]),
    ("merry roundabout fair ride", &["carousel"]),
    (
        "football soccer sport",
        &["goalpost", "stadium", "rec_court"],
    ),
    ("basketball tennis sport", &["rec_court"]),
    ("baseball", &["backstop", "bleachers"]),
    // --- Getting about ---
    (
        "boat ship",
        &[
            "dinghy",
            "longboat",
            "longship",
            "rotting_hulk",
            "beached_hulk",
        ],
    ),
    ("car", &["minivan", "rover", "wrecked_car", "burning_wreck"]),
    ("cart", &["handcart", "wagon"]),
    ("helicopter", &["helipad"]),
    ("airship balloon", &["mooring_mast", "airship_dock"]),
    ("airplane runway airport", &["windsock"]),
    ("portal door travel", &["my_teleporter"]),
    (
        "lift elevator station cabin capsule spaceship",
        &["airlock_cabin"],
    ),
    ("tunnel cave hole den hill mound", &["burrow"]),
    // --- To wear ---
    ("hat crown", &["circlet", "headlamp_helmet"]),
    ("bag backpack", &["satchel"]),
    (
        "dog cat horse",
        &["beast_collar", "saddle_pad", "leg_band", "ear_bow"],
    ),
];

/// `text` lower-cased with the umlauts and the sharp s spelled as plain
/// letters, so "neukolln" finds Neuk\u{f6}lln.
fn fold(text: &str) -> String {
    text.to_lowercase()
        .replace('\u{e4}', "a")
        .replace('\u{f6}', "o")
        .replace('\u{fc}', "u")
        .replace('\u{df}', "ss")
}

/// The words of `text`: what stands between anything that is no letter or
/// digit.
fn words_of(text: &str) -> impl Iterator<Item = &str> {
    text.split(|c: char| !c.is_alphanumeric())
        .filter(|word| !word.is_empty())
}

/// One typed word: how it was typed, and its singular where it looks like a
/// plural.
struct Word {
    typed: String,
    singular: Option<String>,
}

impl Word {
    fn new(typed: &str) -> Self {
        let singular = match typed {
            _ if typed.len() < 4 || typed.ends_with("ss") => None,
            // benches, boxes, torches - and houses, whose own singular
            // ("house") starts with what is left.
            _ if ["ches", "shes", "xes", "sses"]
                .iter()
                .any(|end| typed.ends_with(end)) =>
            {
                Some(typed[..typed.len() - 2].to_owned())
            }
            _ if typed.ends_with("ies") => Some(format!("{}y", &typed[..typed.len() - 3])),
            _ => typed.strip_suffix('s').map(str::to_owned),
        };
        Self {
            typed: typed.to_owned(),
            singular,
        }
    }

    /// How `word` of a text answers: `Some(true)` as the whole word,
    /// `Some(false)` as its start.
    fn meets(&self, word: &str) -> Option<bool> {
        if word == self.typed || self.singular.as_deref() == Some(word) {
            Some(true)
        } else {
            word.starts_with(&self.typed).then_some(false)
        }
    }

    /// The best answer any word of `text` gives.
    fn best_in(&self, text: &str) -> Option<bool> {
        let mut best = None;
        for word in words_of(text) {
            match self.meets(word) {
                Some(true) => return Some(true),
                Some(false) => best = Some(false),
                None => {}
            }
        }
        best
    }
}

/// How far from a thing's name a typed word was found, best first.
fn distance(thing: Thing, word: &Word) -> Option<u32> {
    match word.best_in(&fold(thing.name())) {
        Some(true) => return Some(0),
        Some(false) => return Some(1),
        None => {}
    }
    let mut best: Option<bool> = None;
    for everyday in thing.everyday() {
        if let Some(whole) = word.meets(everyday) {
            best = Some(best.unwrap_or(false) || whole);
        }
    }
    if let Some(whole) = best {
        return Some(if whole { 2 } else { 3 });
    }
    // The slug's own words: an agent types them. `_` is no letter, so they
    // come apart by themselves.
    let filed = thing
        .labels()
        .iter()
        .any(|label| word.best_in(&fold(label)).is_some())
        || word.best_in(thing.slug()).is_some();
    if filed {
        return Some(4);
    }
    word.best_in(&fold(thing.description())).map(|_| 6)
}

/// The typed text as words.
fn typed(query: &str) -> Vec<Word> {
    words_of(&fold(query)).map(Word::new).collect()
}

/// How well `thing` answers all of `words`: the sum of how far each was
/// found from its name, `None` when one was not found at all.
fn score(thing: Thing, words: &[Word]) -> Option<u32> {
    words.iter().map(|word| distance(thing, word)).sum()
}

/// Whether a search for `query` lists `thing`. No words list everything.
pub(crate) fn finds(thing: Thing, query: &str) -> bool {
    score(thing, &typed(query)).is_some()
}

/// Everything a search for `query` finds, best first: of two that answer
/// equally well the one called just that, then the Catalogue's own order. No
/// words find everything, in that order.
pub fn search_all(query: &str) -> Vec<Thing> {
    let words = typed(query);
    let mut found: Vec<(u32, Thing)> = Thing::all()
        .filter_map(|thing| score(thing, &words).map(|score| (score, thing)))
        .collect();
    if found.is_empty() {
        // Half a word from its middle: better a name that holds it than
        // nothing.
        found = Thing::all()
            .filter(|thing| {
                let name = fold(thing.name());
                words.iter().all(|word| name.contains(&word.typed))
            })
            .map(|thing| (0, thing))
            .collect();
    }
    // "bench" is the Bench before it is the Players' Bench.
    found.sort_by_key(|(score, thing)| {
        let longer = words_of(thing.name()).count() > words.len();
        (*score, !words.is_empty() && *score == 0 && longer)
    });
    found.into_iter().map(|(_, thing)| thing).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn slugs(query: &str) -> Vec<&'static str> {
        search_all(query).into_iter().map(Thing::slug).collect()
    }

    /// The words of the review (#2081) that found nothing or the wrong
    /// thing, and what each has to find - near the top, where a person looks.
    #[test]
    fn the_words_people_typed_find_what_they_meant() {
        for (query, wanted) in [
            ("ladybug", "avatar_animal_ladybird"),
            ("bee", "avatar_animal_honeybee"),
            ("spider", "avatar_animal_tarantula"),
            ("insect", "avatar_animal_ant"),
            ("beetle", "avatar_animal_stag_beetle"),
            ("dinosaur", "avatar_animal_triceratops"),
            ("t-rex", "avatar_animal_tyrannosaurus"),
            ("raptor", "avatar_animal_velociraptor"),
            ("pterodactyl", "avatar_animal_pteranodon"),
            ("tree", "lsys_oak"),
            ("trees", "lsys_apple"),
            ("treasure", "play_coin"),
            ("treasure hunt", "play_coin"),
            ("chest", "play_coin"),
            ("seat", "bench"),
            ("benches", "bench"),
            ("lamp", "lantern"),
            ("lamps", "street_lamp"),
            ("lantern", "gas_lamp"),
            ("path", "lantern"),
            ("flowers", "garden_bed"),
            ("christmas tree", "lsys_monopodial_tree"),
            ("sign", "signpost"),
            ("write", "message_board"),
            ("car", "parked_car"),
            ("boat", "dinghy"),
            ("portal", "my_teleporter"),
            ("tunnel", "burrow"),
            ("lift", "airlock_cabin"),
            ("hat", "circlet"),
        ] {
            let found = slugs(query);
            let at = found.iter().position(|slug| *slug == wanted);
            assert!(
                at.is_some_and(|at| at < 24),
                "\"{query}\" finds {wanted} at {at:?} of {}",
                found.len()
            );
        }
    }

    /// "tree" is not in "street": no building of a Berlin street is found by
    /// it unless its own words hold a tree.
    #[test]
    fn a_word_is_met_at_its_start_alone() {
        let found = slugs("tree");
        for slug in &found {
            assert!(
                !slug.contains("_street_")
                    || Thing::by_slug(slug)
                        .is_some_and(|thing| fold(thing.description()).contains(" tree")),
                "\"tree\" finds {slug}"
            );
        }
        assert!(found.len() < 80, "\"tree\" finds {}", found.len());
        // A plant stands before every building that only mentions one.
        let last_plant = found
            .iter()
            .rposition(|slug| slug.starts_with("lsys_") && *slug != "lsys_dead_shrub")
            .expect("plants");
        let first_house = found.iter().position(|slug| slug.contains("_street_"));
        assert!(
            first_house.is_none_or(|house| house > found.len() / 2 || house > last_plant),
            "a building stands at {first_house:?} before the plants' last {last_plant}"
        );
    }

    #[test]
    fn names_stand_before_descriptions() {
        let found = slugs("bench");
        assert_eq!(found[0], "bench");
        let words = typed("bench");
        let scores: Vec<u32> = search_all("bench")
            .into_iter()
            .filter_map(|thing| score(thing, &words))
            .collect();
        assert!(scores.is_sorted(), "{scores:?}");
    }

    #[test]
    fn every_word_must_be_there_and_none_lists_everything() {
        let all = Thing::all().count();
        assert_eq!(slugs("").len(), all);
        assert_eq!(slugs("  ").len(), all);
        for slug in slugs("stone lantern") {
            assert!(slugs("stone").contains(&slug) && slugs("lantern").contains(&slug));
        }
        assert!(slugs("bench zzzz").is_empty());
    }

    /// Half a word finds what holds it, only where nothing starts with it.
    #[test]
    fn the_middle_of_a_word_is_the_last_resort() {
        assert!(slugs("ighthouse").contains(&"lighthouse"));
    }

    /// A line of [`EVERYDAY`] that names a slug nobody ships would be a word
    /// that quietly finds nothing.
    #[test]
    fn every_everyday_word_names_something_there() {
        for (words, slugs) in EVERYDAY {
            assert!(!words.is_empty() && !slugs.is_empty());
            assert_eq!(*words, fold(words), "written as it is matched");
            for slug in *slugs {
                assert!(
                    Thing::by_slug(slug).is_some(),
                    "\"{words}\" names {slug}, which the Catalogue does not have"
                );
            }
        }
    }
}
