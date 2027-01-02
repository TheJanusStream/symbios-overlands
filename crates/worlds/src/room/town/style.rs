//! What a place is built of (#2117): the landmark its theme is known for,
//! drawn before its land is made, so that the ground can be made for it; the
//! kinds of house its people live in; and the small things they stand about.

use super::Use;
use crate::catalogue::{
    CatalogueEntry, SitePreference, StreetFit, StreetKind, StructureRole, entries_for,
    entries_for_room,
};
use crate::room::land::Roll;
use crate::room::layout::Court;
use crate::room::settlement::{ground_radius, landmark_top};
use crate::room::strange::Strangeness;
use crate::seeded::{
    Aspect, EscalationTier, LandKind, PlaceKind, ProsperityTier, Recipe, Sliders, ThemeArchetype,
};

/// The dice of the landmark, apart from the place's.
const LANDMARK_SALT: u64 = 0x1A4D_3A2C_2117_0001;

/// The landmark a world is known for, as large as it stands.
#[derive(Clone, Copy)]
pub struct Landmark {
    pub entry: &'static dyn CatalogueEntry,
    pub scale: f32,
    /// The radius of the ground it stands on (m).
    pub radius: f32,
    /// How tall it stands over that ground (m).
    pub top: f32,
    /// The seed its grammar and its ruin draw with.
    pub seed: u64,
}

/// What faces a row of houses.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Front {
    /// The square: shops, the best houses.
    Square,
    /// A street through the place.
    Street,
    /// A way out of it.
    Edge,
}

/// A house drawn for a row.
#[derive(Clone, Copy, Debug)]
pub struct House {
    pub kind: StreetKind,
    pub fit: StreetFit,
}

/// How the people of a theme build: which houses stand where, how high, how
/// close, and along how broad a street.
#[derive(Clone, Copy, Debug)]
pub struct Look {
    /// How many of ten houses are detached, low, tall, halls and long blocks
    /// (in [`KINDS`]' order): round a square, along a street, on the way out.
    mix: [[u8; 5]; 3],
    /// The storeys of a tall house, in a hamlet and in a town.
    tall: [f32; 2],
    /// How wide a main street is (m).
    pub broad: f32,
    /// How much further apart its houses stand than wall to wall.
    pub airy: f32,
    /// Whether trees stand in rows on its broad streets.
    pub trees: bool,
    /// How full its markets are.
    pub stalls: f32,
    /// How far past its edge a street is paved (m): to the doors, or not at
    /// all, where gardens come up to it.
    pub apron: f32,
}

/// The kinds of house in the order [`Look::mix`] counts them.
const KINDS: [StreetKind; 5] = [
    StreetKind::Detached,
    StreetKind::Low,
    StreetKind::House,
    StreetKind::Hall,
    StreetKind::Block,
];

fn look(theme: ThemeArchetype) -> Look {
    use ThemeArchetype as T;
    // Square, street, edge: detached, low, tall, hall, block. Then a tall
    // house's storeys, the street's width, the gaps, trees, stalls.
    let (mix, tall, broad, airy, trees, stalls) = match theme {
        T::AncientClassical => (
            [[0, 4, 4, 1, 1], [2, 5, 3, 0, 0], [8, 1, 0, 1, 0]],
            [3.0, 4.0],
            7.5,
            0.8,
            false,
            1.0,
        ),
        T::Medieval => (
            [[1, 3, 5, 0, 1], [2, 5, 3, 0, 0], [7, 1, 0, 2, 0]],
            [3.0, 4.0],
            6.0,
            0.7,
            false,
            1.2,
        ),
        T::Nordic => (
            [[2, 3, 4, 1, 0], [4, 3, 2, 1, 0], [8, 0, 0, 2, 0]],
            [3.0, 3.4],
            7.0,
            1.5,
            false,
            0.8,
        ),
        T::FeudalJapan => (
            [[0, 4, 4, 1, 1], [1, 7, 1, 1, 0], [8, 0, 0, 2, 0]],
            [3.0, 3.6],
            5.2,
            0.7,
            false,
            0.9,
        ),
        T::Mesoamerican => (
            [[1, 2, 3, 1, 3], [5, 4, 1, 0, 0], [9, 0, 0, 1, 0]],
            [3.0, 3.4],
            12.0,
            1.8,
            false,
            1.2,
        ),
        T::ModernCity => (
            [[0, 1, 6, 0, 3], [0, 2, 6, 0, 2], [1, 5, 2, 2, 0]],
            [4.0, 7.4],
            12.5,
            0.4,
            true,
            0.7,
        ),
        T::Suburban => (
            [[1, 6, 1, 2, 0], [8, 1, 1, 0, 0], [10, 0, 0, 0, 0]],
            [3.0, 3.4],
            9.0,
            3.0,
            true,
            0.5,
        ),
        T::RuralFarmland => (
            [[1, 6, 2, 1, 0], [5, 3, 1, 1, 0], [7, 0, 0, 3, 0]],
            [3.0, 3.2],
            8.0,
            2.2,
            false,
            1.0,
        ),
        T::IndustrialPark => (
            [[0, 3, 3, 2, 2], [0, 3, 3, 4, 0], [2, 1, 0, 7, 0]],
            [3.0, 5.4],
            11.0,
            1.5,
            false,
            0.6,
        ),
        T::CoastalResort => (
            [[0, 3, 5, 1, 1], [2, 4, 4, 0, 0], [8, 2, 0, 0, 0]],
            [3.0, 5.0],
            12.0,
            1.0,
            true,
            1.0,
        ),
        T::Roadside => (
            [[0, 6, 2, 2, 0], [1, 5, 2, 2, 0], [6, 1, 0, 3, 0]],
            [3.0, 3.6],
            14.5,
            3.6,
            false,
            0.5,
        ),
        T::CivicCampus => (
            [[0, 3, 3, 2, 2], [3, 2, 3, 1, 1], [8, 0, 0, 2, 0]],
            [3.0, 4.6],
            10.0,
            2.4,
            true,
            0.5,
        ),
        T::SportsRec => (
            [[1, 4, 3, 1, 1], [4, 3, 2, 1, 0], [8, 0, 0, 2, 0]],
            [3.0, 4.4],
            10.0,
            2.0,
            true,
            0.8,
        ),
        T::Cyberpunk => (
            [[0, 1, 6, 1, 2], [0, 3, 6, 0, 1], [3, 6, 0, 1, 0]],
            [4.0, 7.4],
            7.0,
            0.3,
            false,
            1.2,
        ),
        T::Steampunk => (
            [[0, 3, 5, 1, 1], [1, 3, 5, 1, 0], [5, 3, 0, 2, 0]],
            [3.0, 5.6],
            8.5,
            0.7,
            false,
            0.9,
        ),
        T::Solarpunk => (
            [[0, 4, 4, 1, 1], [5, 4, 1, 0, 0], [9, 0, 0, 1, 0]],
            [3.0, 4.4],
            7.0,
            1.9,
            false,
            1.0,
        ),
        T::SpaceOutpost => (
            [[1, 4, 2, 2, 1], [4, 4, 1, 1, 0], [7, 0, 0, 3, 0]],
            [3.0, 3.8],
            10.0,
            2.8,
            false,
            0.6,
        ),
        T::Fantasy => (
            [[1, 4, 4, 0, 1], [5, 4, 1, 0, 0], [10, 0, 0, 0, 0]],
            [3.0, 3.6],
            6.0,
            1.5,
            false,
            1.1,
        ),
        T::GothicHorror => (
            [[0, 3, 6, 0, 1], [2, 3, 5, 0, 0], [7, 1, 0, 2, 0]],
            [3.0, 5.0],
            6.0,
            0.6,
            false,
            0.6,
        ),
        T::AlienOrganic => (
            [[3, 3, 2, 1, 1], [6, 3, 1, 0, 0], [9, 0, 0, 1, 0]],
            [3.0, 4.4],
            8.0,
            2.2,
            false,
            0.8,
        ),
        T::AlienMonolithic => (
            [[1, 3, 3, 1, 2], [5, 2, 3, 0, 0], [8, 0, 0, 2, 0]],
            [3.0, 5.6],
            11.0,
            4.0,
            false,
            0.5,
        ),
        T::PostApoc => (
            [[1, 5, 2, 2, 0], [4, 5, 0, 1, 0], [6, 2, 0, 2, 0]],
            [3.0, 4.6],
            9.0,
            2.4,
            false,
            1.0,
        ),
        T::WildWest => (
            [[0, 6, 3, 1, 0], [1, 5, 3, 1, 0], [6, 0, 0, 4, 0]],
            [3.0, 3.4],
            14.0,
            0.6,
            false,
            0.7,
        ),
        T::Pirate => (
            [[0, 4, 4, 1, 1], [2, 5, 3, 0, 0], [7, 0, 0, 3, 0]],
            [3.0, 4.2],
            8.0,
            1.0,
            false,
            1.1,
        ),
    };
    Look {
        mix,
        tall,
        broad,
        airy,
        trees,
        stalls,
        apron: match theme {
            T::Suburban
            | T::Nordic
            | T::RuralFarmland
            | T::Solarpunk
            | T::Fantasy
            | T::CivicCampus
            | T::SportsRec
            | T::AlienOrganic
            | T::PostApoc => 0.0,
            T::FeudalJapan | T::SpaceOutpost => 1.2,
            _ => 2.4,
        },
    }
}

/// How often a building leads a place of its theme, against the theme's
/// others: a town, a castle's hill, a camp, a farm. It need not be of the
/// theme's own shelf - a medieval farm's windmill is the farmers'.
struct Lead(&'static str, u32, u32, u32, u32);

fn leads(theme: ThemeArchetype) -> &'static [Lead] {
    use ThemeArchetype as T;
    match theme {
        T::AncientClassical => &[
            Lead("ruined_temple", 4, 5, 2, 0),
            Lead("amphitheatre", 3, 1, 0, 0),
            Lead("villa", 1, 3, 0, 7),
            Lead("aqueduct", 2, 0, 0, 1),
            Lead("observatory", 2, 3, 0, 0),
            Lead("ziggurat", 1, 3, 0, 0),
            Lead("bathhouse", 2, 0, 0, 1),
            Lead("stone_circle", 0, 0, 4, 0),
        ],
        T::Medieval => &[
            Lead("medieval_castle", 4, 9, 0, 0),
            Lead("medieval_hill_fort", 1, 3, 3, 0),
            Lead("market_hall", 4, 0, 0, 1),
            Lead("chapel", 3, 0, 0, 1),
            Lead("watchtower", 2, 1, 3, 0),
            Lead("windmill", 1, 0, 0, 6),
        ],
        T::Nordic => &[
            Lead("mead_hall", 4, 6, 3, 5),
            Lead("stave_church", 5, 2, 0, 0),
            Lead("nordic_ring_fort", 1, 3, 3, 0),
            Lead("stone_circle", 1, 0, 2, 0),
            Lead("turf_house", 0, 0, 1, 5),
        ],
        T::FeudalJapan => &[
            Lead("pagoda", 5, 8, 0, 0),
            Lead("dojo", 3, 1, 2, 0),
            Lead("minka", 1, 0, 1, 7),
            Lead("tea_house", 1, 0, 4, 1),
        ],
        T::Mesoamerican => &[
            Lead("step_pyramid", 6, 8, 0, 0),
            Lead("palace_range", 2, 2, 0, 0),
            Lead("ball_court", 1, 0, 0, 0),
            Lead("shrine", 1, 0, 5, 1),
            Lead("adobe_hut", 0, 0, 1, 6),
        ],
        T::ModernCity => &[
            Lead("glass_skyscraper", 5, 5, 1, 0),
            Lead("office_block", 3, 1, 0, 0),
            Lead("tenement", 1, 0, 0, 1),
        ],
        T::Suburban => &[
            Lead("community_center", 3, 3, 0, 0),
            Lead("suburban_water_tower", 4, 2, 1, 1),
            Lead("church", 2, 1, 0, 0),
            Lead("trailer_home", 0, 0, 4, 1),
        ],
        T::RuralFarmland => &[
            Lead("windmill", 4, 4, 3, 4),
            Lead("barn", 3, 1, 1, 5),
            Lead("church", 3, 1, 0, 0),
            Lead("farmhouse", 1, 1, 0, 5),
        ],
        T::IndustrialPark => &[
            Lead("factory", 4, 3, 0, 0),
            Lead("cooling_tower", 4, 3, 1, 0),
            Lead("sawtooth_mill", 3, 1, 0, 1),
            Lead("gantry_crane", 1, 0, 3, 0),
        ],
        T::CoastalResort => &[
            Lead("clifftop_lighthouse", 5, 5, 1, 1),
            Lead("grand_hotel", 3, 4, 0, 0),
            Lead("carousel", 3, 0, 3, 0),
        ],
        T::Roadside => &[
            Lead("overlook_tower", 4, 5, 2, 0),
            Lead("gas_station", 4, 1, 0, 0),
            Lead("roadside_diner", 3, 0, 1, 0),
            Lead("motel", 2, 1, 1, 0),
            Lead("produce_stand", 0, 0, 2, 3),
        ],
        T::CivicCampus => &[
            Lead("town_hall", 4, 3, 0, 1),
            Lead("clock_tower", 4, 1, 1, 0),
            Lead("library", 3, 2, 0, 0),
            Lead("hilltop_observatory", 2, 5, 0, 0),
        ],
        T::SportsRec => &[
            Lead("stadium", 5, 5, 0, 0),
            Lead("gym", 2, 1, 0, 1),
            Lead("clubhouse", 2, 1, 4, 0),
        ],
        T::Cyberpunk => &[
            Lead("neon_megatower", 4, 5, 0, 0),
            Lead("data_spire", 4, 4, 1, 0),
            Lead("holo_billboard", 2, 0, 1, 0),
            Lead("scrap_shanty", 0, 0, 3, 1),
        ],
        T::Steampunk => &[
            Lead("cog_tower", 4, 3, 0, 0),
            Lead("airship_dock", 4, 3, 5, 0),
            Lead("brass_observatory", 3, 4, 0, 0),
            Lead("foundry", 2, 0, 0, 1),
        ],
        T::Solarpunk => &[
            Lead("biodome", 4, 3, 1, 1),
            Lead("vertical_farm", 3, 2, 0, 1),
            Lead("wind_turbine", 3, 4, 2, 2),
            Lead("green_pavilion", 1, 0, 3, 0),
            Lead("cob_roundhouse", 1, 0, 2, 5),
        ],
        T::SpaceOutpost => &[
            Lead("habitat_dome", 4, 3, 0, 1),
            Lead("comms_dish", 4, 5, 3, 0),
            Lead("hydroponics", 1, 0, 0, 3),
            Lead("crash_shelter", 0, 0, 5, 1),
        ],
        T::Fantasy => &[
            Lead("wizard_tower", 5, 7, 1, 1),
            Lead("enchanted_library", 3, 2, 0, 0),
            Lead("crystal_shrine", 1, 0, 3, 0),
            Lead("hedge_hut", 0, 0, 3, 5),
        ],
        T::GothicHorror => &[
            Lead("cathedral", 5, 8, 0, 0),
            Lead("bell_tower", 4, 2, 1, 0),
            Lead("mausoleum", 1, 0, 1, 1),
            Lead("ruined_chapel", 1, 0, 3, 1),
        ],
        T::AlienOrganic => &[
            Lead("chitinous_hive", 5, 5, 1, 1),
            Lead("fleshy_spire", 4, 4, 2, 1),
            Lead("withered_hive", 1, 0, 2, 1),
        ],
        T::AlienMonolithic => &[
            Lead("black_monolith", 4, 5, 2, 1),
            Lead("obelisk_ring", 4, 4, 3, 0),
            Lead("levitating_platform", 2, 1, 1, 0),
            Lead("glyph_arch", 1, 0, 1, 0),
            Lead("broken_monolith", 1, 0, 2, 0),
        ],
        T::PostApoc => &[
            Lead("fortified_ruin", 5, 5, 2, 0),
            Lead("radio_mast", 3, 4, 3, 1),
            Lead("fuel_depot", 3, 0, 1, 1),
            Lead("survivor_lean_to", 0, 0, 3, 2),
        ],
        T::WildWest => &[
            Lead("saloon", 5, 2, 0, 0),
            Lead("water_tower", 4, 4, 3, 2),
            Lead("church", 3, 2, 0, 0),
            Lead("prospector_shack", 0, 0, 4, 1),
            Lead("barn", 0, 0, 0, 5),
        ],
        T::Pirate => &[
            Lead("headland_redoubt", 4, 7, 0, 0),
            Lead("harbour_battery", 2, 3, 0, 0),
            Lead("harbour_tavern", 3, 0, 1, 1),
            Lead("rotting_hulk", 2, 0, 5, 1),
            Lead("prize_warehouse", 1, 0, 0, 1),
        ],
    }
}

/// Buildings beside its own second ones that a theme's place stands, those
/// that led it before anything grander was built.
fn older(theme: ThemeArchetype) -> &'static [&'static str] {
    use ThemeArchetype as T;
    match theme {
        T::AncientClassical => &["mudbrick_hut"],
        T::Nordic => &["turf_house"],
        T::FeudalJapan => &["minka"],
        T::Mesoamerican => &["adobe_hut"],
        T::RuralFarmland => &["barn", "homestead_shack"],
        T::CoastalResort => &[
            "carousel",
            "fishing_shack",
            "beach_house",
            "boardwalk_shops",
        ],
        T::Roadside => &["produce_stand"],
        T::CivicCampus => &["bus_shelter"],
        T::SportsRec => &["rec_court"],
        T::Steampunk => &["tinkerers_shack"],
        T::Solarpunk => &["cob_roundhouse"],
        T::SpaceOutpost => &["crash_shelter"],
        T::Fantasy => &["hedge_hut"],
        T::WildWest => &["prospector_shack"],
        T::Pirate => &["harbour_tavern", "rotting_hulk"],
        _ => &[],
    }
}

/// The small things a theme stands about, by what they are there for.
struct Kit {
    centre: &'static [&'static str],
    market: &'static [&'static str],
    wayside: &'static [&'static str],
    yard: &'static [&'static str],
    kerb: &'static [&'static str],
    hut: &'static [&'static str],
    fire: &'static [&'static str],
}

fn kit(theme: ThemeArchetype) -> Kit {
    use ThemeArchetype as T;
    let (centre, market, wayside, yard): (&[_], &[_], &[_], &[_]) = match theme {
        T::AncientClassical => (
            &["fountain", "statue"],
            &["market_stall", "statue_plinth", "urn"],
            &["brazier", "urn", "bench"],
            &["column_drum", "garden_bed", "urn"],
        ),
        T::Medieval => (
            &["well_house", "fountain"],
            &["trade_stall", "market_stall", "handcart"],
            &["lantern", "bench", "banner_pole"],
            &[
                "kindling_pile",
                "barrel_stack",
                "laundry_line",
                "garden_bed",
            ],
        ),
        T::Nordic => (
            &["totem_pole", "well_house"],
            &["market_stall", "shield_rack", "drying_rack"],
            &["lantern", "bench"],
            &["drying_rack", "laundry_line", "wood_pile"],
        ),
        T::FeudalJapan => (
            &["koi_pond", "statue"],
            &["market_stall", "bonsai", "straw_bales"],
            &["stone_lantern", "stone_lantern", "bench"],
            &["straw_bales", "bonsai", "garden_bed"],
        ),
        T::Mesoamerican => (
            &["calendar_stone", "stela"],
            &["market_stall", "clay_pots", "idol"],
            &["fire_bowl", "idol"],
            &["clay_pots", "garden_bed", "kindling_pile"],
        ),
        T::ModernCity => (
            &["fountain", "statue"],
            &["market_stall", "planter", "bench"],
            &["street_lamp", "bench", "street_lamp"],
            &["parked_car", "dumpster", "trash_bags"],
        ),
        T::Suburban => (
            &["fountain", "swing_set"],
            &["bench", "planter", "market_stall"],
            &["street_lamp", "mailbox", "bench"],
            &["minivan", "yard_junk", "garden_bed", "swing_set"],
        ),
        T::RuralFarmland => (
            &["well_house", "scarecrow"],
            &["market_stall", "hay_bales", "handcart"],
            &["lantern", "bench"],
            &["hay_bales", "tractor", "garden_bed", "farm_junk"],
        ),
        T::IndustrialPark => (
            &["pipe_run", "statue"],
            &["shipping_containers", "pallet_stack"],
            &["floodlight", "floodlight", "bench"],
            &["pallet_stack", "scrap_heap", "shipping_containers"],
        ),
        T::CoastalResort => (
            &["fountain", "beach_umbrella"],
            &["market_stall", "beach_umbrella", "deck_chair"],
            &["lantern", "bench", "planter"],
            &["crab_traps", "dinghy", "garden_bed"],
        ),
        T::Roadside => (
            &["fuel_pump", "statue"],
            &["vending_machine", "market_stall", "oil_drums"],
            &["street_lamp", "road_sign", "bench"],
            &["oil_drums", "parked_car", "guardrail"],
        ),
        T::CivicCampus => (
            &["statue", "fountain", "flagpole"],
            &["bench", "notice_board", "planter"],
            &["campus_lamp", "bench", "campus_lamp"],
            &["bike_rack", "recycling_bins", "garden_bed"],
        ),
        T::SportsRec => (
            &["statue", "scoreboard"],
            &["market_stall", "players_bench", "bench"],
            &["floodlight_mast", "bench"],
            &["tire_stack", "goalpost", "pelican_bicycle"],
        ),
        T::Cyberpunk => (
            &["neon_kiosk", "cable_arch"],
            &["neon_kiosk", "market_stall", "busted_terminal"],
            &["street_lamp", "drone_perch", "busted_terminal"],
            &["ewaste_pile", "drone_perch", "trash_bags"],
        ),
        T::Steampunk => (
            &["pressure_tank", "fountain"],
            &["market_stall", "gear_pile", "coal_hopper"],
            &["gas_lamp", "gas_lamp", "bench"],
            &["pipework", "cog_scrap", "coal_hopper"],
        ),
        T::Solarpunk => (
            &["water_channel", "fountain"],
            &["market_stall", "veggie_planter", "bench"],
            &["solar_lamp", "bench", "veggie_planter"],
            &["compost_heap", "beehive", "solar_panel", "garden_bed"],
        ),
        T::SpaceOutpost => (
            &["beacon", "airlock"],
            &["cargo_crate", "rover"],
            &["beacon", "cargo_crate"],
            &["cargo_crate", "scrap_canister", "rover"],
        ),
        T::Fantasy => (
            &["mana_font", "spell_circle"],
            &["market_stall", "crystal_cluster", "toadstool_ring"],
            &["lantern", "runestone", "magic_flame"],
            &[
                "glow_mushroom",
                "crystal_cluster",
                "garden_bed",
                "toadstool_ring",
            ],
        ),
        T::GothicHorror => (
            &["gargoyle", "stone_cross", "well_house"],
            &["gargoyle", "stone_cross", "bench"],
            &["lantern", "gravestone", "dead_tree"],
            &["gravestone", "dead_tree", "bone_pile"],
        ),
        T::AlienOrganic => (
            &["spore_vent", "tendril"],
            &["egg_sac", "creep_patch", "biolume_stalk"],
            &["biolume_stalk", "biolume_stalk", "tendril"],
            &["egg_sac", "rot_patch", "creep_patch"],
        ),
        T::AlienMonolithic => (
            &["light_disc", "monolith_shard"],
            &["floating_cube", "glyph_stone", "light_disc"],
            &["energy_node", "glyph_stone"],
            &["glyph_rubble", "monolith_shard"],
        ),
        T::PostApoc => (
            &["signal_fire", "barrel_fire"],
            &["fuel_barrels", "tire_wall", "scrap_wall"],
            &["barrel_fire", "fuel_barrels"],
            &["wrecked_car", "scrap_pile", "ash_pit", "tire_wall"],
        ),
        T::WildWest => (
            &["wind_pump", "well_house"],
            &["wagon", "market_stall", "barrel_stack"],
            &["hitching_post", "lantern", "bench"],
            &["wagon", "barrel_stack", "tumbleweed"],
        ),
        T::Pirate => (
            &["signal_mast", "quay_capstan"],
            &["market_stall", "rum_tuns", "barrel_stack"],
            &["lantern", "barrel_stack"],
            &["rum_tuns", "longboat", "barrel_stack"],
        ),
    };
    Kit {
        centre,
        market,
        wayside,
        yard,
        kerb: kerb(theme),
        hut: hut(theme),
        fire: fire(theme),
    }
}

/// Where a theme's people sleep on the way.
fn hut(theme: ThemeArchetype) -> &'static [&'static str] {
    use ThemeArchetype as T;
    match theme {
        T::AncientClassical => &["mudbrick_hut", "tarp_shelter"],
        T::Medieval => &["lean_to", "tarp_shelter", "trade_stall"],
        T::Nordic => &["sod_shelter", "sod_shelter", "lean_to"],
        T::FeudalJapan => &["rice_shed", "tarp_shelter"],
        T::Mesoamerican => &["maize_granary", "adobe_hut", "tarp_shelter"],
        T::ModernCity | T::Cyberpunk => &["tarp_shelter", "container_stack", "shanty"],
        T::Suburban => &["tarp_shelter", "carport", "shanty"],
        T::RuralFarmland => &["wagon", "pole_barn", "tarp_shelter"],
        T::IndustrialPark => &["shipping_containers", "tarp_shelter", "shanty"],
        T::CoastalResort => &["tarp_shelter", "shanty", "beach_umbrella"],
        T::Roadside => &["boarded_shack", "tarp_shelter", "shanty"],
        T::CivicCampus => &["tarp_shelter", "trade_stall"],
        T::SportsRec => &["ticket_booth", "tarp_shelter"],
        T::Steampunk => &["scrap_boiler", "tarp_shelter", "wagon"],
        T::Solarpunk => &["sod_shelter", "tarp_shelter", "veggie_planter"],
        T::SpaceOutpost => &["solar_wreck", "airlock", "cargo_crate"],
        T::Fantasy => &["hedge_hut", "sod_shelter", "tarp_shelter"],
        T::GothicHorror => &["lean_to", "wagon", "tarp_shelter"],
        T::AlienOrganic => &["pod_cluster", "husk_pods", "egg_sac"],
        T::AlienMonolithic => &["dead_pylon", "light_pylon", "floating_cube"],
        T::PostApoc => &["salvage_shack", "shanty", "tarp_shelter"],
        T::WildWest => &["wagon", "lean_to", "wagon"],
        T::Pirate => &["tarp_shelter", "longboat", "shanty"],
    }
}

/// What a theme's market has for a roof.
fn sail(theme: ThemeArchetype) -> &'static [&'static str] {
    use ThemeArchetype as T;
    match theme {
        T::SportsRec => &["ticket_booth"],
        T::Nordic | T::WildWest | T::RuralFarmland => &["wagon"],
        T::SpaceOutpost => &["rover"],
        T::AlienMonolithic => &["light_pylon"],
        T::AlienOrganic => &["husk_pods"],
        T::Fantasy => &["standing_stone"],
        T::GothicHorror => &["wagon"],
        T::ModernCity | T::Suburban => &["parked_car"],
        T::IndustrialPark => &["shipping_containers"],
        T::CivicCampus => &["bus_shelter"],
        _ => &["tarp_shelter"],
    }
}

/// What they sit on round it: nothing that gives light, the fire does.
fn seat(theme: ThemeArchetype) -> &'static [&'static str] {
    use ThemeArchetype as T;
    match theme {
        T::SpaceOutpost => &["cargo_crate"],
        T::PostApoc => &["tire_stack"],
        T::AlienOrganic => &["egg_sac"],
        T::AlienMonolithic => &["floating_cube"],
        T::Mesoamerican => &["clay_pots"],
        T::Pirate => &["barrel_stack"],
        _ => &["bench"],
    }
}

/// What they sit round.
fn fire(theme: ThemeArchetype) -> &'static [&'static str] {
    use ThemeArchetype as T;
    match theme {
        T::Mesoamerican | T::Pirate | T::CoastalResort | T::Solarpunk => &["fire_bowl"],
        T::SpaceOutpost => &["beacon"],
        T::Fantasy => &["magic_flame"],
        T::AlienOrganic => &["spore_vent"],
        T::AlienMonolithic => &["light_disc"],
        T::ModernCity
        | T::Suburban
        | T::RuralFarmland
        | T::IndustrialPark
        | T::Roadside
        | T::Cyberpunk
        | T::PostApoc => &["barrel_fire"],
        _ => &["brazier"],
    }
}

/// What stands on the edge of a theme's broad streets; nothing in one whose
/// ways are for walking.
fn kerb(theme: ThemeArchetype) -> &'static [&'static str] {
    use ThemeArchetype as T;
    match theme {
        T::ModernCity => &["parked_car", "parked_car"],
        T::Suburban => &["minivan", "parked_car"],
        T::Roadside => &["parked_car", "vending_machine", "road_sign"],
        T::WildWest => &["wagon", "hitching_post", "hitching_post"],
        T::Mesoamerican => &["fire_bowl", "idol"],
        T::CoastalResort => &["market_stall", "deck_chair", "beach_umbrella"],
        T::IndustrialPark => &["shipping_containers", "pallet_stack"],
        T::CivicCampus | T::SportsRec => &["bench", "planter"],
        T::SpaceOutpost => &["rover", "cargo_crate"],
        T::AlienMonolithic => &["light_disc", "floating_cube"],
        T::PostApoc => &["wrecked_car", "tire_wall"],
        T::Steampunk => &["gear_pile", "coal_hopper"],
        _ => &["market_stall", "handcart"],
    }
}

/// How a world of one theme builds.
pub struct Style {
    pub theme: ThemeArchetype,
    pub prosperity: ProsperityTier,
    pub landmark: Landmark,
    /// Whether the landmark goes up on a perch, where its land has one.
    pub perched: bool,
    pub look: Look,
    /// Whether its ways are only trodden: nobody paves a camp.
    pub trodden: bool,
    /// The ground the gate, the monument and the banner of its arrival take.
    pub court: Court,
    /// What is strange about it.
    pub strange: Strangeness,
}

/// The band a landmark's size is drawn from.
const SCALE: (f32, f32) = (0.92, 1.3);

/// How much larger it stands on a hill over the place, where it is seen from
/// further off.
const PERCHED: f32 = 1.35;

/// The widest ground a landmark is given (m): the largest stand smaller.
const MOST_RADIUS: f32 = 30.0;

/// The smallest and the largest a place draws the building `slug` that may lead
/// it, a little more than it ever does: `None` for one that leads none, which
/// stands at its own size or a little smaller. For the test that walks into
/// the open houses (#2174).
#[cfg(any(test, feature = "test-kit"))]
pub fn sizes_as_a_lead(slug: &str) -> Option<[f32; 2]> {
    ThemeArchetype::ALL
        .iter()
        .any(|&theme| leads(theme).iter().any(|lead| lead.0 == slug))
        .then_some([SCALE.0, SCALE.1 * PERCHED])
}

impl Style {
    pub fn drawn(recipe: &Recipe) -> Self {
        let theme = recipe.theme;
        let prosperity = recipe.scene().prosperity_tier();
        let mut roll = Roll::new(recipe.seed_of(Aspect::Place) ^ LANDMARK_SALT);
        let strange = Strangeness::of(recipe);
        let mut landmark = Landmark::drawn(strange.leader(theme), prosperity, recipe, &mut roll);
        // A castle looks down on its town; what is built for a crest gets
        // one, and of the rest one in three.
        let raised = roll.unit();
        // A headland is there to have something on its point.
        let often = match (recipe.land, recipe.place) {
            (LandKind::Headland, _) => 0.8,
            // Seen from the water, over the roofs.
            (_, PlaceKind::HarbourFront) => 0.55,
            _ => 0.34,
        };
        let perched = recipe.place == PlaceKind::Castle
            || landmark.entry.site() == SitePreference::Crest
            || (landmark.radius < 14.0 && raised < often);
        if perched {
            landmark.grow(PERCHED);
        }
        Self {
            theme,
            prosperity,
            landmark,
            perched,
            look: look(theme),
            trodden: recipe.place == PlaceKind::Camp,
            court: Court::of(recipe.theme, recipe.seed),
            strange,
        }
    }

    /// The Catalogue's house of `kind` in this style.
    pub fn street(&self, kind: StreetKind) -> Option<&'static dyn CatalogueEntry> {
        street_of(self.theme, kind)
    }

    /// The house of `kind` its guests build.
    pub fn guest_street(&self, kind: StreetKind) -> Option<&'static dyn CatalogueEntry> {
        street_of(self.strange.guests?, kind)
    }

    /// A house for a row before `front`. Every house takes the same dice.
    pub fn house(&self, front: Front, sliders: Sliders, roll: &mut Roll) -> House {
        let (what, broad, deep, high, shop) = (
            roll.unit(),
            roll.unit(),
            roll.unit(),
            roll.unit(),
            roll.unit(),
        );
        let settled = sliders.settled;
        let row = match front {
            Front::Square => 0,
            Front::Street => 1,
            Front::Edge => 2,
        };
        // A hamlet's houses are low and stand alone; a town's rise.
        let mix = &self.look.mix[row];
        let weigh = |i: usize| {
            f32::from(mix[i])
                * match KINDS[i] {
                    StreetKind::House => (0.25 + 1.5 * settled).min(1.2),
                    StreetKind::Block => ((settled - 0.3) * 2.2).clamp(0.0, 1.2),
                    StreetKind::Hall => 0.4 + 0.8 * settled,
                    _ => 1.0,
                }
        };
        let whole: f32 = (0..5).map(weigh).sum();
        let mut left = what * whole;
        let mut kind = KINDS[(0..5).find(|&i| mix[i] > 0).unwrap_or(0)];
        for (i, &one) in KINDS.iter().enumerate() {
            let weight = weigh(i);
            if weight > 0.0 {
                kind = one;
                if left < weight {
                    break;
                }
                left -= weight;
            }
        }
        let of =
            |steps: &[u16], u: f32| steps[((u * steps.len() as f32) as usize).min(steps.len() - 1)];
        let (frontage, depth, storeys) = match kind {
            StreetKind::Detached => (
                of(&[8, 10, 10, 12, 12, 16], broad),
                of(&[10, 12], deep),
                if high < 0.45 - 0.2 * settled { 1 } else { 2 },
            ),
            StreetKind::Low => (
                of(&[8, 12, 12, 16], broad),
                of(&[9, 13], deep),
                if high < 0.5 { 1 } else { 2 },
            ),
            StreetKind::House => (of(&[12, 12, 16], broad), of(&[11, 14], deep), {
                let [least, most] = self.look.tall;
                let top = least + (most - least) * settled;
                (3.0 + (top - 3.0 + 0.6) * high) as u8
            }),
            StreetKind::Hall => (of(&[16, 24], broad), 16, 1),
            StreetKind::Block => (24, 14, 6),
        };
        let trade = shop
            < match front {
                Front::Square => 0.85,
                Front::Street => 0.35,
                Front::Edge => 0.05,
            };
        House {
            kind,
            fit: StreetFit::new(frontage, depth, storeys, trade).snapped(kind),
        }
    }

    /// The theme's buildings a place stands beside its houses, none of them
    /// its landmark: those its land has a place for.
    pub fn buildings(&self, land: LandKind) -> Vec<&'static dyn CatalogueEntry> {
        let own = entries_for_room(
            self.theme,
            StructureRole::Secondary,
            self.prosperity,
            EscalationTier::Calm,
        )
        .filter(|entry| entry.street().is_none() && fits_land(*entry, land))
        // A timbered tower with a blue cone is a town of another age.
        .filter(|entry| {
            !(self.theme == ThemeArchetype::AncientClassical && entry.slug() == "watchtower")
        });
        let older = older(self.theme)
            .iter()
            .filter_map(|slug| crate::catalogue::by_slug(slug));
        own.chain(older)
            .filter(|entry| entry.slug() != self.landmark.entry.slug())
            .collect()
    }

    /// What the theme fences with, in lengths of twice its clearance.
    pub fn fence(&self) -> Option<&'static dyn CatalogueEntry> {
        use ThemeArchetype as T;
        crate::catalogue::by_slug(match self.theme {
            T::WildWest => "frontier_fence",
            T::PostApoc => "scrap_wall",
            T::FeudalJapan => "bamboo_fence",
            T::GothicHorror => "iron_fence",
            T::Suburban | T::CoastalResort => "picket_fence",
            T::Roadside => "guardrail",
            T::RuralFarmland | T::Medieval | T::Nordic | T::Solarpunk | T::Fantasy => "rail_fence",
            T::Pirate => "sandbag_wall",
            _ => return None,
        })
    }

    /// Whether what leads its place is a house somebody lives in: a farm
    /// then needs no other.
    pub fn homely(&self) -> bool {
        matches!(
            self.landmark.entry.slug(),
            "villa"
                | "mead_hall"
                | "turf_house"
                | "minka"
                | "adobe_hut"
                | "farmhouse"
                | "cob_roundhouse"
                | "hedge_hut"
                | "tenement"
        )
    }

    /// What the theme hangs or stands over a way, and how wide the way
    /// through it is (m).
    pub fn arch(&self) -> Option<(&'static dyn CatalogueEntry, f32)> {
        let (slug, opening) = match self.theme {
            ThemeArchetype::FeudalJapan => ("torii_gate", 5.0),
            ThemeArchetype::Cyberpunk => ("cable_arch", 3.9),
            ThemeArchetype::AlienMonolithic => ("glyph_arch", 2.9),
            _ => return None,
        };
        crate::catalogue::by_slug(slug).map(|entry| (entry, opening))
    }

    /// The theme's buildings that are made to stand at the water.
    pub fn shore_buildings(&self) -> Vec<&'static dyn CatalogueEntry> {
        entries_for_room(
            self.theme,
            StructureRole::Secondary,
            self.prosperity,
            EscalationTier::Calm,
        )
        .filter(|entry| {
            entry.street().is_none()
                && entry.slug() != self.landmark.entry.slug()
                && entry.site() == SitePreference::Shore
        })
        .collect()
    }

    /// The radius each of [`Self::shore_buildings`] stands on (m).
    pub fn shore_rooms(&self) -> Vec<f32> {
        self.shore_buildings()
            .into_iter()
            .map(|entry| ground_radius(entry, 1.0))
            .collect()
    }

    /// Whether its landmark is one that looks out over the water from its
    /// edge.
    pub fn ashore(&self) -> bool {
        !self.perched && self.landmark.entry.site() == SitePreference::Shore
    }

    /// The small things for `used`, the likelier first: those of its kit the
    /// Catalogue has.
    pub fn things(&self, used: Use) -> Vec<&'static dyn CatalogueEntry> {
        let kit = kit(self.theme);
        let slugs = match used {
            Use::Centre => kit.centre,
            Use::Market => kit.market,
            Use::Wayside => kit.wayside,
            // What a theme has beside its streets, its light comes first.
            Use::Light => &kit.wayside[..1],
            Use::Yard => kit.yard,
            Use::Kerb => kit.kerb,
            Use::Hut => kit.hut,
            Use::Fire => kit.fire,
            Use::Sail => sail(self.theme),
            Use::Seat => seat(self.theme),
            Use::Arch | Use::Fence => &[],
        };
        slugs
            .iter()
            .filter_map(|slug| crate::catalogue::by_slug(slug))
            .collect()
    }
}

fn street_of(theme: ThemeArchetype, kind: StreetKind) -> Option<&'static dyn CatalogueEntry> {
    entries_for(theme, StructureRole::Secondary)
        .find(|entry| entry.street().is_some_and(|street| street.kind() == kind))
}

/// Whether an entry can stand on `land` where the plan puts it: what is built
/// for the shore needs one near.
fn fits_land(entry: &dyn CatalogueEntry, _land: LandKind) -> bool {
    entry.site() != SitePreference::Shore
}

impl Landmark {
    fn drawn(
        theme: ThemeArchetype,
        prosperity: ProsperityTier,
        recipe: &Recipe,
        roll: &mut Roll,
    ) -> Self {
        let weights = |lead: &Lead| match recipe.place {
            PlaceKind::Castle => lead.2,
            PlaceKind::Camp => lead.3,
            PlaceKind::Farm => lead.4,
            _ => lead.1,
        };
        // Those of its means are met three times as often as the others; one
        // that no other place of the theme asks for never leads another.
        let all = leads(theme);
        let asked = all.iter().any(|lead| weights(lead) > 0);
        let indices: Vec<usize> = (0..all.len()).collect();
        let chosen = roll.weighted(&indices, |i| {
            let lead = &all[i];
            let Some(entry) = crate::catalogue::by_slug(lead.0) else {
                return 0;
            };
            let means = entry.prosperity_band().accepts(prosperity);
            let weight = if asked { weights(lead) } else { lead.1 };
            weight * if means { 3 } else { 1 }
        });
        let entry = chosen
            .and_then(|i| crate::catalogue::by_slug(all[i].0))
            .or_else(|| entries_for(theme, StructureRole::Landmark).next())
            .expect("every theme that is built has a landmark");
        let drawn = roll.between(SCALE.0, SCALE.1);
        let seed = roll.seed();
        let worn = EscalationTier::from_unit(recipe.wear());
        let mut stood = Self {
            entry,
            scale: 1.0,
            radius: ground_radius(entry, 1.0).max(1.0),
            top: landmark_top(entry, 1.0, seed, worn),
            seed,
        };
        stood.grow(drawn);
        stood
    }

    /// How far off it is looked at from in a street (m): from where it fills
    /// a third of the picture.
    pub fn view(&self) -> f32 {
        (self.top * 3.3).max(self.radius * 2.9).clamp(44.0, 104.0)
    }

    /// `by` times as large, on no wider ground than a landmark is given.
    fn grow(&mut self, by: f32) {
        let by = by.min(MOST_RADIUS / self.radius).max(0.4);
        self.scale *= by;
        self.radius *= by;
        self.top *= by;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every small thing a theme's kit names is in the Catalogue, and is one.
    #[test]
    fn every_kit_is_in_the_catalogue() {
        for theme in ThemeArchetype::ALL {
            let kit = kit(theme);
            for list in [
                kit.centre,
                kit.market,
                kit.wayside,
                kit.yard,
                kit.kerb,
                kit.fire,
                seat(theme),
            ] {
                assert!(!list.is_empty(), "{theme:?}");
                for slug in list {
                    let entry = crate::catalogue::by_slug(slug);
                    assert!(entry.is_some(), "{theme:?} names {slug}");
                    let small = entry.is_some_and(|e| e.footprint().clearance <= 4.5);
                    assert!(small, "{slug} is no small thing");
                }
            }
        }
    }

    /// Every building a theme's place is led by, or keeps beside it, is in
    /// the Catalogue, and every kind of place has one that leads it or a
    /// town's.
    #[test]
    fn every_lead_is_in_the_catalogue() {
        for theme in ThemeArchetype::ALL {
            for slug in leads(theme)
                .iter()
                .map(|lead| lead.0)
                .chain(older(theme).iter().copied())
            {
                assert!(
                    crate::catalogue::by_slug(slug).is_some(),
                    "{theme:?} names {slug}"
                );
            }
            assert!(leads(theme).iter().any(|lead| lead.1 > 0), "{theme:?}");
            assert!(leads(theme).iter().any(|lead| lead.2 > 0), "{theme:?}");
        }
    }

    /// Every theme has the five kinds of house a row may ask for.
    #[test]
    fn every_style_has_every_house() {
        for seed in 0..60 {
            let style = Style::drawn(&Recipe::for_seed(seed));
            for kind in StreetKind::ALL {
                assert!(style.street(kind).is_some(), "{:?} {kind:?}", style.theme);
            }
        }
    }
}
