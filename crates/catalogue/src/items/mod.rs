//! Catalogue item registry. Entries live in per-theme subfolders
//! (`ancient`, `medieval`, …) for structures and per-role subfolders
//! (`plants`, `patterns`, `tools`, `play`) for everything else. Adding a new
//! entry is three steps: drop the file in the right subfolder, declare
//! it in that subfolder's `mod.rs`, and append `&path::Type` to
//! [`ENTRIES`].
//!
//! The flat [`ENTRIES`] list with categorisation via
//! [`super::CatalogueCategory`] (itself derived from
//! [`super::StructureRole`]) lets us re-bucket entries in the UI without
//! moving files - see the parent module's docstring for the rationale.

use super::CatalogueEntry;

pub mod airlock_cabin;
pub mod alien_monolithic;
pub mod alien_organic;
pub mod ancient;
pub mod attachments;
pub mod burrow;
pub mod civic;
pub mod civic_campus;
pub mod coastal_resort;
pub mod crafts;
pub mod cyberpunk;
pub mod dwellers;
pub mod family_gates;
pub mod family_monuments;
pub mod fantasy;
pub mod feudal_japan;
pub mod gothic_horror;
pub mod industrial_park;
pub mod medieval;
pub mod mesoamerican;
pub mod modern_city;
pub mod nordic;
pub mod patterns;
pub mod pirate;
pub mod plants;
pub mod play;
pub mod post_apoc;
pub mod roadside;
pub mod rural_farmland;
pub mod solarpunk;
pub mod space_outpost;
pub mod sports_rec;
pub mod steampunk;
pub mod street;
pub mod suburban;
pub mod tools;
pub mod wild_west;

pub mod foundation;
pub mod fx;
pub mod gateway_fit;
pub(crate) mod indoors;
pub(crate) mod life;
pub(crate) mod util;

#[cfg(test)]
mod lit_items;
#[cfg(test)]
mod overhaul;
#[cfg(test)]
mod shape_grammar_test;

/// The full set of catalogue entries the client ships with. Order is
/// preserved by the UI for display, so think of this as the
/// presentation order within each section.
pub const ENTRIES: &[&dyn CatalogueEntry] = &[
    // Buildings - Ancient/Classical theme (shape-grammar + primitive). Also
    // the settlement fallback theme, so it carries the deepest roster.
    &ancient::villa::Villa,
    &ancient::ruined_temple::RuinedTemple,
    &ancient::lighthouse::Lighthouse,
    &ancient::stone_circle::StoneCircle,
    &ancient::ziggurat::Ziggurat,
    &ancient::observatory::Observatory,
    &ancient::colonnade::Colonnade,
    &ancient::amphitheatre::Amphitheatre,
    &ancient::aqueduct::Aqueduct,
    &ancient::bathhouse::Bathhouse,
    &ancient::thermopolium::Thermopolium,
    &ancient::column_drum::ColumnDrum,
    &ancient::urn::Urn,
    &ancient::statue_plinth::StatuePlinth,
    &ancient::brazier::Brazier,
    &street::StreetEntry(&ancient::street_house::SPEC),
    &street::StreetEntry(&ancient::street_block::SPEC),
    &street::StreetEntry(&ancient::street_low::SPEC),
    &street::StreetEntry(&ancient::street_detached::SPEC),
    &street::StreetEntry(&ancient::street_hall::SPEC),
    // Buildings - Ancient/Classical poor (mudbrick) variants, prosperity Poor.
    &ancient::mudbrick_hut::MudbrickHut,
    &ancient::ruined_wall::RuinedWall,
    // Buildings - Medieval theme (landmark + secondaries + props).
    &medieval::medieval_castle::MedievalCastle,
    &medieval::watchtower::Watchtower,
    &medieval::medieval_hill_fort::HillFort,
    &medieval::lake_castle::LakeCastle,
    &medieval::chapel::Chapel,
    &medieval::blacksmith::Blacksmith,
    &medieval::alehouse::Alehouse,
    &medieval::market_hall::MarketHall,
    &medieval::well_house::WellHouse,
    &medieval::handcart::Handcart,
    &medieval::barrel_stack::BarrelStack,
    &medieval::trade_stall::TradeStall,
    &medieval::banner_pole::BannerPole,
    &street::StreetEntry(&medieval::street_house::SPEC),
    &street::StreetEntry(&medieval::street_block::SPEC),
    &street::StreetEntry(&medieval::street_low::SPEC),
    &street::StreetEntry(&medieval::street_detached::SPEC),
    &street::StreetEntry(&medieval::street_hall::SPEC),
    // Buildings - Medieval poor (cottar) variants, prosperity Poor.
    &medieval::wattle_hovel::WattleHovel,
    &medieval::lean_to::LeanTo,
    &medieval::kindling_pile::KindlingPile,
    // Buildings - Cyberpunk theme (landmark + secondaries + props).
    &cyberpunk::neon_megatower::NeonMegatower,
    &cyberpunk::data_spire::DataSpire,
    &cyberpunk::arcade_block::ArcadeBlock,
    &cyberpunk::holo_billboard::HoloBillboard,
    &cyberpunk::parking_stack::ParkingStack,
    &cyberpunk::neon_kiosk::NeonKiosk,
    &cyberpunk::noodle_bar::NoodleBar,
    &cyberpunk::drone_perch::DronePerch,
    &cyberpunk::cable_arch::CableArch,
    &cyberpunk::neon_dock::NeonDock,
    &street::StreetEntry(&cyberpunk::street_house::SPEC),
    &street::StreetEntry(&cyberpunk::street_block::SPEC),
    &street::StreetEntry(&cyberpunk::street_low::SPEC),
    &street::StreetEntry(&cyberpunk::street_detached::SPEC),
    &street::StreetEntry(&cyberpunk::street_hall::SPEC),
    // Buildings - Cyberpunk poor (undercity) variants, prosperity Poor.
    &cyberpunk::scrap_shanty::ScrapShanty,
    &cyberpunk::container_stack::ContainerStack,
    &cyberpunk::tarp_shelter::TarpShelter,
    &cyberpunk::ewaste_pile::EwastePile,
    &cyberpunk::busted_terminal::BustedTerminal,
    // Buildings - Nordic theme (landmark + secondaries + props).
    &nordic::mead_hall::MeadHall,
    &nordic::hearth_hall::HearthHall,
    &nordic::boathouse::Boathouse,
    &nordic::signal_beacon::SignalBeacon,
    &nordic::stave_church::StaveChurch,
    &nordic::nordic_ring_fort::RingFort,
    &nordic::rune_stones::RuneStones,
    &nordic::longship::Longship,
    &nordic::shield_rack::ShieldRack,
    &nordic::drying_rack::DryingRack,
    &nordic::totem_pole::TotemPole,
    &street::StreetEntry(&nordic::street_house::SPEC),
    &street::StreetEntry(&nordic::street_block::SPEC),
    &street::StreetEntry(&nordic::street_low::SPEC),
    &street::StreetEntry(&nordic::street_detached::SPEC),
    &street::StreetEntry(&nordic::street_hall::SPEC),
    // Buildings - Nordic poor (croft) variants, prosperity Poor.
    &nordic::turf_house::TurfHouse,
    &nordic::sod_shelter::SodShelter,
    &nordic::wood_pile::WoodPile,
    // Buildings - Feudal Japan theme (landmark + secondaries + props).
    &feudal_japan::pagoda::Pagoda,
    &feudal_japan::torii_gate::ToriiGate,
    &feudal_japan::tea_house::TeaHouse,
    &feudal_japan::dojo::Dojo,
    &feudal_japan::dumpling_house::DumplingHouse,
    &feudal_japan::machiya_row::MachiyaRow,
    &feudal_japan::lakeside_shrine::LakesideShrine,
    &feudal_japan::stone_lantern::StoneLantern,
    &feudal_japan::koi_pond::KoiPond,
    &feudal_japan::bamboo_fence::BambooFence,
    &feudal_japan::bonsai::Bonsai,
    &street::StreetEntry(&feudal_japan::street_house::SPEC),
    &street::StreetEntry(&feudal_japan::street_block::SPEC),
    &street::StreetEntry(&feudal_japan::street_low::SPEC),
    &street::StreetEntry(&feudal_japan::street_detached::SPEC),
    &street::StreetEntry(&feudal_japan::street_hall::SPEC),
    // Buildings - Feudal Japan poor (farmstead) variants, prosperity Poor.
    &feudal_japan::minka::Minka,
    &feudal_japan::rice_shed::RiceShed,
    &feudal_japan::straw_bales::StrawBales,
    // Buildings - Mesoamerican theme (landmark + secondaries + props).
    &mesoamerican::step_pyramid::StepPyramid,
    &mesoamerican::ball_court::BallCourt,
    &mesoamerican::shrine::Shrine,
    &mesoamerican::cacao_house::CacaoHouse,
    &mesoamerican::palace_range::PalaceRange,
    &mesoamerican::causeway_temple::CausewayTemple,
    &mesoamerican::stela::Stela,
    &mesoamerican::skull_rack::SkullRack,
    &mesoamerican::idol::Idol,
    &mesoamerican::fire_bowl::FireBowl,
    &mesoamerican::calendar_stone::CalendarStone,
    &street::StreetEntry(&mesoamerican::street_house::SPEC),
    &street::StreetEntry(&mesoamerican::street_block::SPEC),
    &street::StreetEntry(&mesoamerican::street_low::SPEC),
    &street::StreetEntry(&mesoamerican::street_detached::SPEC),
    &street::StreetEntry(&mesoamerican::street_hall::SPEC),
    // Buildings - Mesoamerican poor (commoner) variants, prosperity Poor.
    &mesoamerican::adobe_hut::AdobeHut,
    &mesoamerican::maize_granary::MaizeGranary,
    &mesoamerican::clay_pots::ClayPots,
    // Buildings - Modern City theme (landmark + secondaries + props).
    &modern_city::glass_skyscraper::GlassSkyscraper,
    &modern_city::office_block::OfficeBlock,
    &modern_city::parking_garage::ParkingGarage,
    &modern_city::rowhouse_terrace::RowhouseTerrace,
    &modern_city::waterfront_concert_hall::WaterfrontConcertHall,
    &street::StreetEntry(&modern_city::street_house::SPEC),
    &street::StreetEntry(&modern_city::street_block::SPEC),
    &street::StreetEntry(&modern_city::street_low::SPEC),
    &street::StreetEntry(&modern_city::street_detached::SPEC),
    &street::StreetEntry(&modern_city::street_hall::SPEC),
    &modern_city::transit_stop::TransitStop,
    &modern_city::street_lamp::StreetLamp,
    &modern_city::traffic_light::TrafficLight,
    &modern_city::parked_car::ParkedCar,
    &modern_city::dumpster::Dumpster,
    // Buildings - Modern City poor (inner-city) variants, prosperity Poor.
    &modern_city::tenement::Tenement,
    &modern_city::corner_cafe::CornerCafe,
    &modern_city::corner_store::CornerStore,
    &modern_city::trash_bags::TrashBags,
    // Buildings - Suburban theme (landmark + secondaries + props).
    &suburban::community_center::CommunityCenter,
    &suburban::suburban_house::SuburbanHouse,
    &suburban::craftsman_bungalow::CraftsmanBungalow,
    &suburban::sunday_home::SundayHome,
    &suburban::suburban_water_tower::SuburbanWaterTower,
    &suburban::detached_garage::DetachedGarage,
    &suburban::mini_mart::MiniMart,
    &suburban::picket_fence::PicketFence,
    &suburban::mailbox::Mailbox,
    &suburban::minivan::Minivan,
    &suburban::swing_set::SwingSet,
    &street::StreetEntry(&suburban::street_house::SPEC),
    &street::StreetEntry(&suburban::street_block::SPEC),
    &street::StreetEntry(&suburban::street_low::SPEC),
    &street::StreetEntry(&suburban::street_detached::SPEC),
    &street::StreetEntry(&suburban::street_hall::SPEC),
    // Buildings - Suburban poor (trailer-lot) variants, prosperity Poor.
    &suburban::trailer_home::TrailerHome,
    &suburban::carport::Carport,
    &suburban::yard_junk::YardJunk,
    // Buildings - Rural/Farmland theme (landmark + secondaries + props).
    &rural_farmland::barn::Barn,
    &rural_farmland::cider_house::CiderHouse,
    &rural_farmland::farmhouse::Farmhouse,
    &rural_farmland::grain_silo::GrainSilo,
    &rural_farmland::windmill::Windmill,
    &rural_farmland::watermill::Watermill,
    &rural_farmland::greenhouse::Greenhouse,
    &rural_farmland::tractor::Tractor,
    &rural_farmland::hay_bales::HayBales,
    &rural_farmland::scarecrow::Scarecrow,
    &rural_farmland::rail_fence::RailFence,
    &street::StreetEntry(&rural_farmland::street_house::SPEC),
    &street::StreetEntry(&rural_farmland::street_block::SPEC),
    &street::StreetEntry(&rural_farmland::street_low::SPEC),
    &street::StreetEntry(&rural_farmland::street_detached::SPEC),
    &street::StreetEntry(&rural_farmland::street_hall::SPEC),
    // Buildings - Rural/Farmland poor (hardscrabble) variants, prosperity Poor.
    &rural_farmland::homestead_shack::HomesteadShack,
    &rural_farmland::pole_barn::PoleBarn,
    &rural_farmland::farm_junk::FarmJunk,
    // Buildings - Industrial Park theme (landmark + secondaries + props).
    &industrial_park::factory::Factory,
    &industrial_park::cooling_tower::CoolingTower,
    &industrial_park::loading_dock::LoadingDock,
    &industrial_park::works_canteen::WorksCanteen,
    &industrial_park::tank_farm::TankFarm,
    &industrial_park::shipping_containers::ShippingContainers,
    &industrial_park::sawtooth_mill::SawtoothMill,
    &industrial_park::container_crane_quay::ContainerCraneQuay,
    &industrial_park::pipe_run::PipeRun,
    &industrial_park::pallet_stack::PalletStack,
    &industrial_park::floodlight::Floodlight,
    &street::StreetEntry(&industrial_park::street_house::SPEC),
    &street::StreetEntry(&industrial_park::street_block::SPEC),
    &street::StreetEntry(&industrial_park::street_low::SPEC),
    &street::StreetEntry(&industrial_park::street_detached::SPEC),
    &street::StreetEntry(&industrial_park::street_hall::SPEC),
    // Buildings - Industrial Park poor (derelict) variants, prosperity Poor.
    &industrial_park::derelict_shed::DerelictShed,
    &industrial_park::rusted_tank::RustedTank,
    &industrial_park::scrap_heap::ScrapHeap,
    // Industrial Park, placed from the Catalogue alone (#1940): crates riding
    // a belt under a press, and a yard crane whose cable swells with its hook.
    &industrial_park::crate_conveyor::CrateConveyor,
    &industrial_park::gantry_crane::GantryCrane,
    // Buildings - Coastal Resort theme (landmark + secondaries + props).
    &coastal_resort::grand_hotel::GrandHotel,
    &coastal_resort::resort_pier::ResortPier,
    &coastal_resort::beach_house::BeachHouse,
    &coastal_resort::boardwalk_shops::BoardwalkShops,
    &coastal_resort::parasol_bar::ParasolBar,
    &coastal_resort::lifeguard_tower::LifeguardTower,
    &coastal_resort::beach_umbrella::BeachUmbrella,
    &coastal_resort::deck_chair::DeckChair,
    &coastal_resort::dinghy::Dinghy,
    &coastal_resort::buoy::Buoy,
    &coastal_resort::clifftop_lighthouse::ClifftopLighthouse,
    &street::StreetEntry(&coastal_resort::street_house::SPEC),
    &street::StreetEntry(&coastal_resort::street_block::SPEC),
    &street::StreetEntry(&coastal_resort::street_low::SPEC),
    &street::StreetEntry(&coastal_resort::street_detached::SPEC),
    &street::StreetEntry(&coastal_resort::street_hall::SPEC),
    // Buildings - Coastal Resort poor (fishing-hamlet) variants, prosperity Poor.
    &coastal_resort::fishing_shack::FishingShack,
    &coastal_resort::bait_stand::BaitStand,
    &coastal_resort::crab_traps::CrabTraps,
    // Coastal Resort, placed from the Catalogue alone (#1940): a ride whose
    // horses slide on their poles.
    &coastal_resort::carousel::Carousel,
    // Buildings - Roadside / Highway theme (landmark + secondaries + props).
    &roadside::gas_station::GasStation,
    &roadside::roadside_diner::RoadsideDiner,
    &roadside::motel::Motel,
    &roadside::overlook_tower::OverlookTower,
    &roadside::billboard::Billboard,
    &roadside::fuel_pump::FuelPump,
    &roadside::road_sign::RoadSign,
    &roadside::traffic_cone::TrafficCone,
    &roadside::vending_machine::VendingMachine,
    &roadside::guardrail::Guardrail,
    &street::StreetEntry(&roadside::street_house::SPEC),
    &street::StreetEntry(&roadside::street_block::SPEC),
    &street::StreetEntry(&roadside::street_low::SPEC),
    &street::StreetEntry(&roadside::street_detached::SPEC),
    &street::StreetEntry(&roadside::street_hall::SPEC),
    // Buildings - Roadside poor (busted-shoulder) variants, prosperity Poor.
    &roadside::produce_stand::ProduceStand,
    &roadside::boarded_shack::BoardedShack,
    &roadside::oil_drums::OilDrums,
    // Buildings - Civic / Campus theme (landmark + secondaries + props).
    &civic_campus::town_hall::TownHall,
    &civic_campus::library::Library,
    &civic_campus::lecture_hall::LectureHall,
    &civic_campus::dormitory::Dormitory,
    &civic_campus::owl_bookshop::OwlBookshop,
    &civic_campus::clock_tower::ClockTower,
    &civic_campus::hilltop_observatory::HilltopObservatory,
    &civic_campus::flagpole::Flagpole,
    &civic_campus::bike_rack::BikeRack,
    &civic_campus::notice_board::NoticeBoard,
    &civic_campus::campus_lamp::CampusLamp,
    &street::StreetEntry(&civic_campus::street_house::SPEC),
    &street::StreetEntry(&civic_campus::street_block::SPEC),
    &street::StreetEntry(&civic_campus::street_low::SPEC),
    &street::StreetEntry(&civic_campus::street_detached::SPEC),
    &street::StreetEntry(&civic_campus::street_hall::SPEC),
    // Buildings - Civic / Campus poor (underfunded) variants, prosperity Poor.
    &civic_campus::portable_classroom::PortableClassroom,
    &civic_campus::bus_shelter::BusShelter,
    &civic_campus::recycling_bins::RecyclingBins,
    // Buildings - Sports / Recreation theme (landmark + secondaries + props).
    &sports_rec::stadium::Stadium,
    &sports_rec::gym::Gym,
    &sports_rec::bleachers::Bleachers,
    &sports_rec::ticket_booth::TicketBooth,
    &sports_rec::clubhouse::Clubhouse,
    &sports_rec::club_room::ClubRoom,
    &sports_rec::rowing_boathouse::RowingBoathouse,
    &sports_rec::goalpost::Goalpost,
    &sports_rec::floodlight_mast::FloodlightMast,
    &sports_rec::scoreboard::Scoreboard,
    &sports_rec::players_bench::PlayersBench,
    &sports_rec::pelican_bicycle::PelicanBicycle,
    &street::StreetEntry(&sports_rec::street_house::SPEC),
    &street::StreetEntry(&sports_rec::street_block::SPEC),
    &street::StreetEntry(&sports_rec::street_low::SPEC),
    &street::StreetEntry(&sports_rec::street_detached::SPEC),
    &street::StreetEntry(&sports_rec::street_hall::SPEC),
    // Buildings - Sports / Recreation poor (rec-ground) variants, prosperity Poor.
    &sports_rec::rec_court::RecCourt,
    &sports_rec::backstop::Backstop,
    &sports_rec::tire_stack::TireStack,
    // Buildings - Steampunk theme (landmark + secondaries + props).
    &steampunk::cog_tower::CogTower,
    &steampunk::airship_dock::AirshipDock,
    &steampunk::foundry::Foundry,
    &steampunk::pump_house::PumpHouse,
    &steampunk::pipework::Pipework,
    &steampunk::pressure_tank::PressureTank,
    &steampunk::gear_pile::GearPile,
    &steampunk::gas_lamp::GasLamp,
    &steampunk::coal_hopper::CoalHopper,
    &steampunk::brass_observatory::BrassObservatory,
    &steampunk::orrery_tearoom::OrreryTearoom,
    &street::StreetEntry(&steampunk::street_house::SPEC),
    &street::StreetEntry(&steampunk::street_block::SPEC),
    &street::StreetEntry(&steampunk::street_low::SPEC),
    &street::StreetEntry(&steampunk::street_detached::SPEC),
    &street::StreetEntry(&steampunk::street_hall::SPEC),
    // Buildings - Steampunk poor (soot-yard) variants, prosperity Poor.
    &steampunk::tinkerers_shack::TinkerersShack,
    &steampunk::scrap_boiler::ScrapBoiler,
    &steampunk::cog_scrap::CogScrap,
    // Buildings - Solarpunk theme (landmark + secondaries + props).
    &solarpunk::biodome::Biodome,
    &solarpunk::green_pavilion::GreenPavilion,
    &solarpunk::wind_turbine::WindTurbine,
    &solarpunk::vertical_farm::VerticalFarm,
    &solarpunk::solar_panel::SolarPanel,
    &solarpunk::veggie_planter::VeggiePlanter,
    &solarpunk::garden_kitchen::GardenKitchen,
    &solarpunk::water_channel::WaterChannel,
    &solarpunk::solar_lamp::SolarLamp,
    &solarpunk::beehive::Beehive,
    &solarpunk::tidal_station::TidalStation,
    &street::StreetEntry(&solarpunk::street_house::SPEC),
    &street::StreetEntry(&solarpunk::street_block::SPEC),
    &street::StreetEntry(&solarpunk::street_low::SPEC),
    &street::StreetEntry(&solarpunk::street_detached::SPEC),
    &street::StreetEntry(&solarpunk::street_hall::SPEC),
    // Buildings - Solarpunk poor (grassroots) variants, prosperity Poor.
    &solarpunk::cob_roundhouse::CobRoundhouse,
    &solarpunk::poly_tunnel::PolyTunnel,
    &solarpunk::compost_heap::CompostHeap,
    // Buildings - Space Outpost theme (landmark + secondaries + props).
    &space_outpost::habitat_dome::HabitatDome,
    &space_outpost::solar_array::SolarArray,
    &space_outpost::comms_dish::CommsDish,
    &space_outpost::landing_pad::LandingPad,
    &space_outpost::hydroponics::Hydroponics,
    &space_outpost::rover::Rover,
    &space_outpost::cargo_crate::CargoCrate,
    &space_outpost::galley_module::GalleyModule,
    &space_outpost::beacon::Beacon,
    &space_outpost::airlock::Airlock,
    &space_outpost::desalination_plant::DesalinationPlant,
    &street::StreetEntry(&space_outpost::street_house::SPEC),
    &street::StreetEntry(&space_outpost::street_block::SPEC),
    &street::StreetEntry(&space_outpost::street_low::SPEC),
    &street::StreetEntry(&space_outpost::street_detached::SPEC),
    &street::StreetEntry(&space_outpost::street_hall::SPEC),
    // Buildings - Space Outpost poor (wreck) variants, prosperity Poor.
    &space_outpost::crash_shelter::CrashShelter,
    &space_outpost::solar_wreck::SolarWreck,
    &space_outpost::scrap_canister::ScrapCanister,
    // Buildings - High Fantasy theme (landmark + secondaries + props).
    &fantasy::wizard_tower::WizardTower,
    &fantasy::toadstool_inn::ToadstoolInn,
    &fantasy::enchanted_library::EnchantedLibrary,
    &fantasy::fae_lake_palace::FaeLakePalace,
    &fantasy::fae_ring::FaeRing,
    &fantasy::crystal_shrine::CrystalShrine,
    &fantasy::runestone::Runestone,
    &fantasy::glow_mushroom::GlowMushroom,
    &fantasy::spell_circle::SpellCircle,
    &fantasy::mana_font::ManaFont,
    &fantasy::crystal_cluster::CrystalCluster,
    &fantasy::magic_flame::MagicFlame,
    &street::StreetEntry(&fantasy::street_house::SPEC),
    &street::StreetEntry(&fantasy::street_block::SPEC),
    &street::StreetEntry(&fantasy::street_low::SPEC),
    &street::StreetEntry(&fantasy::street_detached::SPEC),
    &street::StreetEntry(&fantasy::street_hall::SPEC),
    // Buildings - High Fantasy poor (hedge-magic) variants, prosperity Poor.
    &fantasy::hedge_hut::HedgeHut,
    &fantasy::standing_stone::StandingStone,
    &fantasy::toadstool_ring::ToadstoolRing,
    // Buildings - Gothic Horror theme (landmark + secondaries + props).
    &gothic_horror::cathedral::Cathedral,
    &gothic_horror::mausoleum::Mausoleum,
    &gothic_horror::cemetery::Cemetery,
    &gothic_horror::bell_tower::BellTower,
    &gothic_horror::drowned_abbey::DrownedAbbey,
    &gothic_horror::raven_inn::RavenInn,
    &gothic_horror::gravestone::Gravestone,
    &gothic_horror::gargoyle::Gargoyle,
    &gothic_horror::dead_tree::DeadTree,
    &gothic_horror::iron_fence::IronFence,
    &gothic_horror::stone_cross::StoneCross,
    &street::StreetEntry(&gothic_horror::street_house::SPEC),
    &street::StreetEntry(&gothic_horror::street_block::SPEC),
    &street::StreetEntry(&gothic_horror::street_low::SPEC),
    &street::StreetEntry(&gothic_horror::street_detached::SPEC),
    &street::StreetEntry(&gothic_horror::street_hall::SPEC),
    // Buildings - Gothic Horror poor (forsaken) variants, prosperity Poor.
    &gothic_horror::ruined_chapel::RuinedChapel,
    &gothic_horror::pauper_graves::PauperGraves,
    &gothic_horror::bone_pile::BonePile,
    // Buildings - Alien Organic theme (landmark + secondaries + props).
    &alien_organic::chitinous_hive::ChitinousHive,
    &alien_organic::pod_cluster::PodCluster,
    &alien_organic::fleshy_spire::FleshySpire,
    &alien_organic::membrane_wall::MembraneWall,
    &alien_organic::egg_sac::EggSac,
    &alien_organic::biolume_stalk::BiolumeStalk,
    &alien_organic::tendril::Tendril,
    &alien_organic::spore_vent::SporeVent,
    &alien_organic::creep_patch::CreepPatch,
    &alien_organic::spawning_pools::SpawningPools,
    &alien_organic::nectar_parlour::NectarParlour,
    &street::StreetEntry(&alien_organic::street_house::SPEC),
    &street::StreetEntry(&alien_organic::street_block::SPEC),
    &street::StreetEntry(&alien_organic::street_low::SPEC),
    &street::StreetEntry(&alien_organic::street_detached::SPEC),
    &street::StreetEntry(&alien_organic::street_hall::SPEC),
    // Buildings - Alien Organic poor (necrotic) variants, prosperity Poor.
    &alien_organic::withered_hive::WitheredHive,
    &alien_organic::husk_pods::HuskPods,
    &alien_organic::rot_patch::RotPatch,
    // Buildings - Alien Monolithic theme (landmark + secondaries + props).
    &alien_monolithic::black_monolith::BlackMonolith,
    &alien_monolithic::levitating_platform::LevitatingPlatform,
    &alien_monolithic::light_pylon::LightPylon,
    &alien_monolithic::glyph_arch::GlyphArch,
    &alien_monolithic::floating_cube::FloatingCube,
    &alien_monolithic::glyph_stone::GlyphStone,
    &alien_monolithic::energy_node::EnergyNode,
    &alien_monolithic::monolith_shard::MonolithShard,
    &alien_monolithic::light_disc::LightDisc,
    &alien_monolithic::obelisk_ring::ObeliskRing,
    &alien_monolithic::still_chamber::StillChamber,
    &street::StreetEntry(&alien_monolithic::street_house::SPEC),
    &street::StreetEntry(&alien_monolithic::street_block::SPEC),
    &street::StreetEntry(&alien_monolithic::street_low::SPEC),
    &street::StreetEntry(&alien_monolithic::street_detached::SPEC),
    &street::StreetEntry(&alien_monolithic::street_hall::SPEC),
    // Buildings - Alien Monolithic poor (dormant) variants, prosperity Poor.
    &alien_monolithic::broken_monolith::BrokenMonolith,
    &alien_monolithic::dead_pylon::DeadPylon,
    &alien_monolithic::glyph_rubble::GlyphRubble,
    // Buildings - Post-apocalyptic theme (landmark + secondaries + props).
    &post_apoc::fortified_ruin::FortifiedRuin,
    &post_apoc::salvage_shack::SalvageShack,
    &post_apoc::wreck_bar::WreckBar,
    &post_apoc::radio_mast::RadioMast,
    &post_apoc::fuel_depot::FuelDepot,
    &post_apoc::beached_hulk::BeachedHulk,
    &post_apoc::wrecked_car::WreckedCar,
    &post_apoc::burning_wreck::BurningWreck,
    &post_apoc::scrap_wall::ScrapWall,
    &post_apoc::fuel_barrels::FuelBarrels,
    &post_apoc::tire_wall::TireWall,
    &post_apoc::signal_fire::SignalFire,
    &street::StreetEntry(&post_apoc::street_house::SPEC),
    &street::StreetEntry(&post_apoc::street_block::SPEC),
    &street::StreetEntry(&post_apoc::street_low::SPEC),
    &street::StreetEntry(&post_apoc::street_detached::SPEC),
    &street::StreetEntry(&post_apoc::street_hall::SPEC),
    // Buildings - Post-apocalyptic poor (drifter) variants, prosperity Poor.
    &post_apoc::survivor_lean_to::SurvivorLeanTo,
    &post_apoc::rubble_barricade::RubbleBarricade,
    &post_apoc::ash_pit::AshPit,
    // Buildings - Wild West theme (landmark + secondaries + props).
    &wild_west::saloon::Saloon,
    &wild_west::water_tower::WaterTower,
    &wild_west::river_landing::RiverLanding,
    &wild_west::church::Church,
    &wild_west::jail::Jail,
    &wild_west::general_store::GeneralStore,
    &wild_west::hitching_post::HitchingPost,
    &wild_west::wagon::Wagon,
    &wild_west::frontier_fence::FrontierFence,
    &wild_west::wind_pump::WindPump,
    &street::StreetEntry(&wild_west::street_house::SPEC),
    &street::StreetEntry(&wild_west::street_block::SPEC),
    &street::StreetEntry(&wild_west::street_low::SPEC),
    &street::StreetEntry(&wild_west::street_detached::SPEC),
    &street::StreetEntry(&wild_west::street_hall::SPEC),
    // Buildings - Wild West poor (bust) variants, prosperity Poor.
    &wild_west::prospector_shack::ProspectorShack,
    &wild_west::boot_hill::BootHill,
    &wild_west::tumbleweed::Tumbleweed,
    // Buildings - Pirate theme (landmark + secondaries + props).
    &pirate::harbour_battery::HarbourBattery,
    &pirate::headland_redoubt::HeadlandRedoubt,
    &pirate::harbour_tavern::HarbourTavern,
    &pirate::prize_warehouse::PrizeWarehouse,
    &pirate::careening_slip::CareeningSlip,
    &pirate::quay_capstan::QuayCapstan,
    &pirate::signal_mast::SignalMast,
    &pirate::powder_magazine::PowderMagazine,
    &pirate::rum_tuns::RumTuns,
    &pirate::longboat::Longboat,
    &pirate::rotting_hulk::RottingHulk,
    &pirate::gibbet_cage::GibbetCage,
    &pirate::tideline_bones::TidelineBones,
    &street::StreetEntry(&pirate::street_house::SPEC),
    &street::StreetEntry(&pirate::street_block::SPEC),
    &street::StreetEntry(&pirate::street_low::SPEC),
    &street::StreetEntry(&pirate::street_detached::SPEC),
    &street::StreetEntry(&pirate::street_hall::SPEC),
    // Buildings - cross-theme socio-political props (Prop role, tagged
    // with every theme but gated to a prosperity / escalation tier band;
    // see crate::items::civic).
    &civic::shanty::Shanty,
    &civic::scrap_pile::ScrapPile,
    &civic::laundry_line::LaundryLine,
    &civic::barrel_fire::BarrelFire,
    &civic::fountain::Fountain,
    &civic::statue::Statue,
    &civic::banner::Banner,
    &civic::planter::Planter,
    &civic::barricade::Barricade,
    &civic::sandbag_wall::SandbagWall,
    &civic::watch_post::WatchPost,
    &civic::wreckage::Wreckage,
    &civic::bench::Bench,
    &civic::garden_bed::GardenBed,
    &civic::lantern::Lantern,
    &civic::market_stall::MarketStall,
    // Buildings - a city's yards (#2162, see crate::items::civic::yards).
    &civic::yards::sandpit::YardSandpit,
    &civic::yards::climber::YardClimber,
    &civic::yards::swing::YardSwing,
    &civic::yards::spring_bear::YardSpringBear,
    &civic::yards::table_tennis::YardTableTennis,
    &civic::yards::washing_green::YardWashingGreen,
    &civic::yards::carpet_bar::YardCarpetBar,
    &civic::yards::bin_house::YardBinHouse,
    &civic::yards::garden_hut::YardGardenHut,
    &civic::yards::vegetables::YardVegetables,
    &civic::yards::hedge::YardHedge,
    // Buildings - a city's squares and streets (#2162, see
    // crate::items::civic::squares).
    &civic::squares::paving::Paving,
    &civic::squares::tree_bench::TreeBench,
    &civic::squares::pump::Pump,
    &civic::squares::advertising_column::AdvertisingColumn,
    &civic::squares::cafe_table::CafeTable,
    &civic::squares::kiosk::Kiosk,
    &civic::squares::chess_table::ChessTable,
    &civic::squares::bicycle::Bicycle,
    &civic::squares::bicycles::Bicycles,
    &civic::squares::flower_tub::FlowerTub,
    &civic::squares::playing_stones::PlayingStones,
    // Plants - L-system tree entries.
    &plants::lsys_monopodial_tree::MonopodialTree,
    &plants::lsys_sympodial_tree::SympodialTree,
    &plants::lsys_weeping_willow::WeepingWillow,
    &plants::lsys_linden::Linden,
    &plants::lsys_maple::Maple,
    &plants::lsys_robinia::Robinia,
    &plants::lsys_wood_fern::WoodFern,
    // Plants - biome-specific species (epic #458 biome overhaul).
    &plants::lsys_cactus::Cactus,
    &plants::lsys_dead_shrub::DeadShrub,
    &plants::lsys_palm::Palm,
    &plants::lsys_mangrove::Mangrove,
    &plants::lsys_acacia::Acacia,
    &plants::lsys_bamboo::Bamboo,
    &plants::lsys_birch::Birch,
    &plants::lsys_bush::Bush,
    &plants::lsys_fern::Fern,
    &plants::lsys_flowering_tree::FloweringTree,
    // Plants - Ashmere's species (#1496), from the agent Reeve's region.
    &plants::lsys_oak::Oak,
    &plants::lsys_oak::YoungOak,
    &plants::lsys_apple::AppleTree,
    &plants::lsys_hazel::Hazel,
    &plants::lsys_gorse::Gorse,
    &plants::lsys_yew::Yew,
    // Plants - civic planting species (#972), nested by the planter and bed.
    &plants::lsys_topiary_standard::TopiaryStandard,
    &plants::lsys_trailing_ivy::TrailingIvy,
    &plants::lsys_coneflower::Coneflower,
    // Plants - Berlin's street poplars (#1713), the columnar broadleaf.
    &plants::lsys_poplar::Poplar,
    // Plants - more of the jungle, the desert and the savanna (#2158).
    &plants::lsys_banana::Banana,
    &plants::lsys_kapok::Kapok,
    &plants::lsys_agave::Agave,
    &plants::lsys_prickly_pear::PricklyPear,
    &plants::lsys_baobab::Baobab,
    // Plants - invented growths for the enchanted and the alien themes (#2158).
    &plants::lsys_lantern_tree::LanternTree,
    &plants::lsys_fiddlehead::Fiddlehead,
    &plants::lsys_siphon_lily::SiphonLily,
    &plants::lsys_nerve_fan::NerveFan,
    &plants::lsys_glass_reed::GlassReed,
    // The garden's plants by themselves (#2157), as the props grow them.
    &plants::garden::FERN,
    &plants::garden::TREE_FERN,
    &plants::garden::LEMON_TREE,
    &plants::garden::DWARF_APPLE,
    &plants::garden::HOLLYHOCK,
    &plants::garden::SUNFLOWER,
    &plants::garden::LAVENDER,
    &plants::garden::ROSE,
    &plants::garden::WISTERIA,
    &plants::garden::NASTURTIUM,
    &plants::garden::IVY,
    &plants::garden::MEADOW_TUFT,
    &plants::garden::REED_MACE,
    &plants::garden::WATER_LILY,
    &plants::garden::RUNNER_BEANS,
    &plants::garden::TOMATO,
    &plants::garden::CHARD,
    &plants::garden::LETTUCE,
    &plants::garden::PUMPKIN_VINE,
    &plants::garden::PUMPKIN,
    &plants::garden::MAIZE,
    &plants::garden::WHEAT,
    // Ground-cover tier (#911) - turned cards, crossed cards and cushions,
    // placed by the hundred, so each is one to four parts rather than a
    // grammar.
    &plants::groundcover::GrassTuft,
    &plants::groundcover::DryGrassTuft,
    &plants::groundcover::Wildflower,
    &plants::groundcover::FernClump,
    &plants::groundcover::ReedClump,
    &plants::groundcover::ShoreGrass,
    &plants::groundcover::LilyPad,
    &plants::groundcover::DwarfShrub,
    &plants::groundcover::MossPatch,
    &plants::groundcover::LichenPatch,
    // A burrow to walk into (#2103): of no theme, so no seeded world draws it.
    &burrow::Burrow,
    // A cabin to walk through (#2099), of no theme either.
    &airlock_cabin::AirlockCabin,
    // Patterns - abstract L-system / ABOP demos.
    &patterns::lsys_branching::BranchingPattern,
    &patterns::lsys_koch_island::QuadraticKochIsland,
    &patterns::lsys_sierpinski::SierpinskiGasket,
    // Tools - utility items personalised at build time.
    &tools::my_teleporter::MyTeleporter,
    // Gateways - one bespoke per-theme social gateway (#749-772). Each is
    // tagged with its `ThemeArchetype`, so the seeded wiring's
    // `entries_for(theme, Gateway)` picks the matching gate; `civic_gateway`
    // carries no theme and is the cross-theme fallback (`by_slug`),
    // replacing the retired neutral placeholder.
    &alien_monolithic::gateway::AlienMonolithicGateway,
    &alien_monolithic::monument::AlienMonolithicMonument,
    &alien_organic::gateway::AlienOrganicGateway,
    &alien_organic::monument::AlienOrganicMonument,
    &ancient::gateway::AncientGateway,
    &ancient::monument::AncientMonument,
    &civic::gateway::CivicGateway,
    &civic::monument::CivicMonument,
    // Family monuments (#1796): themeless, each reached from the kindred
    // tables of the themes it reads right in.
    &family_monuments::market_cross::MarketCrossMonument,
    &family_monuments::figurehead::FigureheadMonument,
    &family_monuments::stone_lantern::StoneLanternMonument,
    &family_monuments::serpent_altar::SerpentAltarMonument,
    &family_monuments::holo_pillar::HoloPillarMonument,
    &family_monuments::works_plaque::WorksPlaqueMonument,
    &family_monuments::trophy::TrophyMonument,
    &family_monuments::living_frame::LivingFrameMonument,
    &civic::world_banner::WorldBanner,
    // Pieces with words on them (#2084), their owner's to write.
    &civic::signpost::Signpost,
    &civic::message_board::MessageBoard,
    &civic::note::PaperNote,
    &civic_campus::gateway::CivicCampusGateway,
    &civic_campus::monument::CivicCampusMonument,
    &coastal_resort::gateway::CoastalResortGateway,
    &coastal_resort::monument::CoastalResortMonument,
    &cyberpunk::gateway::CyberpunkGateway,
    &cyberpunk::monument::CyberpunkMonument,
    &fantasy::gateway::FantasyGateway,
    &fantasy::monument::FantasyMonument,
    &feudal_japan::gateway::FeudalJapanGateway,
    &feudal_japan::monument::FeudalJapanMonument,
    &gothic_horror::gateway::GothicHorrorGateway,
    &gothic_horror::monument::GothicHorrorMonument,
    &industrial_park::gateway::IndustrialParkGateway,
    &industrial_park::monument::IndustrialParkMonument,
    &medieval::gateway::MedievalGateway,
    &medieval::monument::MedievalMonument,
    &mesoamerican::gateway::MesoamericanGateway,
    &mesoamerican::monument::MesoamericanMonument,
    &modern_city::gateway::ModernCityGateway,
    &modern_city::monument::ModernCityMonument,
    &nordic::gateway::NordicGateway,
    &nordic::monument::NordicMonument,
    &pirate::gateway::PirateGateway,
    &pirate::monument::PirateMonument,
    &post_apoc::gateway::PostApocGateway,
    &post_apoc::monument::PostApocMonument,
    &roadside::gateway::RoadsideGateway,
    &roadside::monument::RoadsideMonument,
    &rural_farmland::gateway::RuralFarmlandGateway,
    &rural_farmland::monument::RuralFarmlandMonument,
    &solarpunk::gateway::SolarpunkGateway,
    &solarpunk::monument::SolarpunkMonument,
    &space_outpost::gateway::SpaceOutpostGateway,
    &space_outpost::monument::SpaceOutpostMonument,
    &sports_rec::gateway::SportsRecGateway,
    &sports_rec::monument::SportsRecMonument,
    &steampunk::gateway::SteampunkGateway,
    &steampunk::monument::SteampunkMonument,
    &suburban::gateway::SuburbanGateway,
    &suburban::monument::SuburbanMonument,
    &wild_west::gateway::WildWestGateway,
    &wild_west::monument::WildWestMonument,
    // Family gates (#1796) - themeless gates a few kindred themes share,
    // reached through `overlands_worlds::room::gateway::kindred_gates`.
    &family_gates::harbour::HarbourGateway,
    &family_gates::palisade::PalisadeGateway,
    &family_gates::yakuimon::YakuimonGateway,
    &family_gates::corbel_arch::CorbelArchGateway,
    &family_gates::light_ring::LightRingGateway,
    &family_gates::garden_arch::GardenArchGateway,
    &family_gates::bone_arch::BoneArchGateway,
    &family_gates::works::WorksGateway,
    // Places for the crafts a visitor arrives in (#1782) - a seeded world
    // sites them near its arrival by slug.
    &crafts::jetty::Jetty,
    &crafts::helipad::Helipad,
    &crafts::mooring_mast::MooringMast,
    &crafts::windsock::Windsock,
    &crafts::tyre_stack::TyreStack,
    // Attachments - wearable items (#1086); also placeable like any entry.
    &attachments::banner::Sashimono,
    &attachments::circlet::Circlet,
    &attachments::collar::Collar,
    &attachments::ear_bow::EarBow,
    &attachments::headlamp_helmet::HeadlampHelmet,
    &attachments::lantern::Lantern,
    &attachments::leg_band::LegBand,
    &attachments::saddle_pad::SaddlePad,
    &attachments::satchel::Satchel,
    // Those who live in a world (#2160), and what makes a seat of anything.
    &dwellers::PEOPLE,
    &dwellers::COWS,
    &dwellers::SHEEP,
    &dwellers::GOATS,
    &dwellers::PIGS,
    &dwellers::HORSES,
    &dwellers::DONKEY,
    &dwellers::HENS,
    &dwellers::ROOSTER,
    &dwellers::GEESE,
    &dwellers::PEACOCKS,
    &dwellers::DOG,
    &dwellers::CORGI,
    &dwellers::CAT,
    &dwellers::DUCKS,
    &dwellers::SWANS,
    &dwellers::FLAMINGOS,
    &dwellers::PENGUINS,
    &dwellers::SONGBIRDS,
    &dwellers::RAVENS,
    &dwellers::PARROTS,
    &dwellers::DEER,
    &dwellers::RABBITS,
    &dwellers::SQUIRRELS,
    &dwellers::FOX,
    &dwellers::WOLVES,
    &dwellers::BEAR,
    &dwellers::ELEPHANTS,
    &dwellers::ZEBRAS,
    &dwellers::GIRAFFES,
    &dwellers::CAMELS,
    &dwellers::UNICORNS,
    &dwellers::BUTTERFLIES,
    &dwellers::DRAGON,
    &dwellers::TRICERATOPS,
    &dwellers::BRACHIOSAURS,
    &dwellers::TYRANNOSAUR,
    &dwellers::Seat,
    &dwellers::Bed,
    // The play kit's ready pieces (#1991) - course zones, hunt tokens and
    // the pieces a game names (#2021), themeless Tools no seeded world draws. Kept last, in this order, by
    // `play::tests`.
    &play::start_arch::StartArch,
    &play::gate_arch::GateArch,
    &play::gate_ring::GateRing,
    &play::finish_arch::FinishArch,
    &play::lap_arch::LapArch,
    &play::coin::Coin,
    &play::seed::Seed,
    &play::gem::Gem,
    // The pieces a game names one by one (#2021).
    &play::pressure_plate::PressurePlate,
    &play::shrine::Shrine,
    &play::flame::Flame,
    &play::beacon::Beacon,
];

/// Resolve a slug to its entry. Returns `None` if the slug doesn't
/// match any current entry - the drop handler treats that as a
/// silently-dropped stale drag (renaming a slug between sessions, or
/// a record referencing a removed entry, both land here).
pub fn by_slug(slug: &str) -> Option<&'static dyn CatalogueEntry> {
    ENTRIES.iter().copied().find(|e| e.slug() == slug)
}

#[cfg(test)]
mod tests {

    /// #1039: every shape-grammar building must stand at grade. `footing`
    /// returns a root already sunk by half its buried plinth, so hanging
    /// the grammar on it with a bare child push inherits that offset and
    /// drops the building 1.6–2.9 m into its own foundation; `util::attach`
    /// rebases out of the root frame. All six shape entries shipped that
    /// way until this guard existed. (Phrased without the literal call so
    /// `no_entry_pushes_onto_an_assembled_root` does not flag this file.)
    #[test]
    fn shape_grammars_stand_at_grade() {
        let mut checked = 0;
        let mut sunk = Vec::new();
        for e in ENTRIES {
            let built = e.build("");
            if !has_shape_node(&built) {
                continue;
            }
            checked += 1;
            let depths = super::shape_grammar_test::sunk_shape_nodes(&built);
            sunk.extend(depths.into_iter().map(|y| (e.slug(), y)));
        }
        assert!(
            sunk.is_empty(),
            "grammars sunk into their foundation - hang them with util::attach, not \
             root.children.push: {sunk:?}"
        );
        assert!(
            checked >= 6,
            "expected the shape entries to be covered, saw {checked}"
        );
    }

    /// True when the tree contains a `GeneratorKind::Shape` anywhere.
    fn has_shape_node(node: &crate::pds::Generator) -> bool {
        matches!(node.kind, crate::pds::GeneratorKind::Shape { .. })
            || node.children.iter().any(has_shape_node)
    }
    use super::*;

    /// No entry pushes a child straight onto an assembled root (#1010).
    ///
    /// [`util::assemble`] and [`util::nest`] rebase the pieces handed to
    /// them out of the prop's ground frame; a child pushed onto the
    /// finished root afterwards is read in the root's *local* frame and
    /// never rebased, so it silently lands one root-height out. This
    /// shipped 65 times across 54 entries before it was caught - an
    /// emitter as much as 2.5 m off - because the offending line reads
    /// perfectly and nothing about the result looks broken in isolation.
    ///
    /// Since intent lives in the author's head rather than the built
    /// tree, this reads the sources: the call is simply banned in files
    /// that assemble their root, and [`util::attach`] is the way to add
    /// one more piece.
    #[test]
    fn no_entry_pushes_onto_an_assembled_root() {
        fn rs_files(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
            for e in std::fs::read_dir(dir)
                .expect("catalogue items dir")
                .flatten()
            {
                let p = e.path();
                if p.is_dir() {
                    rs_files(&p, out);
                } else if p.extension().is_some_and(|x| x == "rs") {
                    out.push(p);
                }
            }
        }
        let root_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/items");
        let mut files = Vec::new();
        rs_files(&root_dir, &mut files);
        assert!(files.len() > 100, "only found {} sources", files.len());

        let mut offenders = Vec::new();
        for path in files {
            // `util/` defines the idiom, and shows the wrong call in
            // `attach`'s docs precisely so authors recognise it.
            if path
                .parent()
                .and_then(|d| d.file_name())
                .is_some_and(|n| n == "util")
            {
                continue;
            }
            let src = std::fs::read_to_string(&path).expect("read source");
            if !src.contains("= assemble(") && !src.contains("= nest(") {
                continue;
            }
            // Whitespace-insensitive: rustfmt splits the call across lines.
            let flat: String = src.split_whitespace().collect::<Vec<_>>().join(" ");
            // Assembled from parts so this file does not match itself.
            let banned = ["root.children", ".push("].concat();
            let banned_split = ["root.children", " .push("].concat();
            if flat.contains(&banned) || flat.contains(&banned_split) {
                offenders.push(
                    path.strip_prefix(&root_dir)
                        .unwrap_or(&path)
                        .display()
                        .to_string(),
                );
            }
        }
        assert!(
            offenders.is_empty(),
            "{} entr(y/ies) push onto an assembled root instead of using \
             `util::attach`, so the child is never rebased out of the \
             ground frame:\n  {}",
            offenders.len(),
            offenders.join("\n  ")
        );
    }

    #[test]
    fn slugs_are_unique() {
        let mut slugs: Vec<&str> = ENTRIES.iter().map(|e| e.slug()).collect();
        slugs.sort();
        let len_before = slugs.len();
        slugs.dedup();
        assert_eq!(
            len_before,
            slugs.len(),
            "duplicate slug in catalogue ENTRIES - slugs must be unique"
        );
    }

    /// #940: `LogEnd` is an alpha card whose mask keeps one round slice and
    /// discards everything outside it, so it only works on a quad it fills
    /// edge to edge. Wrapped around a solid it deletes the solid - wood_pile
    /// shipped 19 cylinders rendering as floating slivers because of this.
    ///
    /// Deliberately narrower than "no cards on solids": the other cards mask
    /// their *interior* (window panes, chain-link gaps) and leave a frame, so
    /// they wrap boxy geometry on purpose - the ~70 window slabs across the
    /// catalogue depend on it. Only the border-masking card has a hard
    /// geometric requirement.
    #[test]
    fn log_end_cards_only_ever_land_on_planes() {
        use crate::pds::material_finish::node_materials_mut;
        use crate::pds::{Generator, GeneratorKind, SovereignTextureConfig};

        // Walks mutably purely to reuse `node_materials_mut`, the single
        // list of which kinds carry a material - a second immutable copy of
        // that match would be one more place to forget a new prim kind.
        fn walk(g: &mut Generator, slug: &str, bad: &mut Vec<String>) {
            let tag = g.kind.kind_tag();
            if !matches!(g.kind, GeneratorKind::Plane { .. })
                && node_materials_mut(&mut g.kind)
                    .into_iter()
                    .any(|m| matches!(m.texture, SovereignTextureConfig::LogEnd(_)))
            {
                bad.push(format!("{slug}: LogEnd on {tag}"));
            }
            for c in &mut g.children {
                walk(c, slug, bad);
            }
        }

        let mut bad = Vec::new();
        for e in ENTRIES {
            walk(&mut e.build(""), e.slug(), &mut bad);
        }
        assert!(
            bad.is_empty(),
            "LogEnd is a border-masking card and must sit on a Plane \
             (see `nordic::coats::Coat::LogEnd`); found: {bad:?}"
        );
    }

    /// #1604: which catalogue entries turn, and how - each turning part's
    /// term and its axis in the entry's own frame (a cog stood to face -Z
    /// turns about -Z whatever frame its blank was authored in). Pinned
    /// whole, so a rotor that stops turning in an edit, or a part that
    /// starts, is a decision someone took rather than an accident. (A part
    /// turns about its own origin, so each of these is a hub, an axle or a
    /// cog blank standing on its rotor's centre - which the renders checked,
    /// not this.)
    #[test]
    fn the_catalogue_turns_exactly_these_parts() {
        use crate::items::util::placed;
        use crate::pds::SpinTerm;
        let mut got: Vec<String> = Vec::new();
        for e in ENTRIES {
            let built = e.build("");
            for p in placed(&built) {
                let Some(spin) = &p.node.spin else {
                    continue;
                };
                // A bar drawn from place to place turns about itself, not
                // about the foot of its piece (`util::centred`).
                if let crate::pds::GeneratorKind::Spine { points, .. } = &p.node.kind {
                    let about = bevy::prelude::Vec3::from_array(spin.axis.0).normalize();
                    let at = |p: &crate::pds::generator::SpinePoint| {
                        bevy::prelude::Vec3::from_array(p.position.0)
                    };
                    let middle =
                        points.iter().map(at).sum::<bevy::prelude::Vec3>() / points.len() as f32;
                    let off = middle.reject_from_normalized(about).length();
                    assert!(
                        off < 0.25,
                        "{} turns about a place {off:.2} m off",
                        e.slug()
                    );
                }
                let axis = (p.world.rotation * bevy::prelude::Vec3::from_array(spin.axis.0))
                    .normalize()
                    .to_array()
                    .map(|c| c.round() as i32);
                let world = |v: [f32; 3]| {
                    (p.world.rotation * bevy::prelude::Vec3::from_array(v))
                        .normalize()
                        .to_array()
                        .map(|c| c.round() as i32)
                };
                let terms: Vec<String> = spin
                    .terms
                    .iter()
                    .map(|t| match t {
                        SpinTerm::Constant { rate } => format!("steady {}", rate.0.round()),
                        SpinTerm::Swing {
                            amplitude, period, ..
                        } => format!("sway {}/{}s", amplitude.0, period.0),
                        SpinTerm::Wobble { amplitude, period } => {
                            format!("wobble {}/{}s", amplitude.0, period.0)
                        }
                        SpinTerm::Wind { amplitude } => format!("wind {}", amplitude.0),
                        SpinTerm::Lean { gain, period } => {
                            format!("lean {}/{}s", gain.0, period.0)
                        }
                        SpinTerm::Vane { facing } => format!("vane {:?}", world(facing.0)),
                        SpinTerm::Opens { turn, near } => {
                            format!("opens {}/{}m", turn.0, near.0)
                        }
                        other => other.label().to_string(),
                    })
                    .collect();
                got.push(format!("{} {axis:?} {}", e.slug(), terms.join(" + ")));
            }
        }
        got.sort();
        let want = [
            "airship_dock [0, 1, 0] vane [1, 0, 0]",
            "airship_dock [1, 0, 0] steady 60",
            "alehouse [0, 0, 1] wind 9",
            "alehouse [0, 1, 0] opens -98/2.3m",
            "aqueduct [1, 0, 0] wind 16",
            "aqueduct [1, 0, 0] wind 18",
            "aqueduct [1, 0, 0] wind 20",
            "aqueduct [1, 0, 0] wind 22",
            "banner [1, 0, 0] wind 6",
            "banner_pole [0, 1, 0] vane [0, 0, 1]",
            "banner_pole [1, 0, 0] wind 6",
            "barn [0, 1, 0] vane [1, 0, 0]",
            "beached_hulk [0, 0, 1] steady 40",
            "bell_tower [0, 0, 1] wind 9",
            "biolume_stalk [0, 0, 1] sway 5/4.4s",
            "biolume_stalk [0, 0, 1] sway 5/4.4s",
            "biolume_stalk [0, 0, 1] sway 5/4.4s",
            "biolume_stalk [0, 0, 1] sway 5/4.4s",
            "biolume_stalk [0, 0, 1] sway 5/4.4s",
            "black_monolith [0, 1, 0] steady 5",
            "blacksmith [0, 0, 1] wind 9",
            "boathouse [0, 1, 0] vane [1, 0, 0]",
            "brass_observatory [0, 1, 0] steady -15",
            "brass_observatory [0, 1, 0] steady 10",
            "brass_observatory [0, 1, 0] steady 15",
            "brass_observatory [0, 1, 0] steady 24",
            "brass_observatory [0, 1, 0] steady 4",
            "brass_observatory [0, 1, 0] steady 4",
            "brass_observatory [0, 1, 0] steady 6",
            "brass_observatory [0, 1, 0] steady 75",
            "brass_observatory [0, 1, 0] wobble 16/110s",
            "campus_lamp [1, 0, 0] wind 5",
            "carousel [0, 1, 0] steady 24",
            "chitinous_hive [0, 0, 1] sway 5/5s",
            "chitinous_hive [0, 0, 1] sway 5/5s",
            "chitinous_hive [0, 0, 1] sway 5/5s",
            "church [1, 0, 0] wobble 9/3.6s",
            "cider_house [0, 1, 0] opens -98/2.3m",
            "cider_house [1, 0, 0] wind 8",
            "clifftop_lighthouse [0, 1, 0] steady 18",
            "club_room [0, 1, 0] opens -98/2.3m",
            "club_room [0, 1, 0] vane [-1, 0, 0]",
            "club_room [0, 1, 0] vane [1, 0, 0]",
            "club_room [0, 1, 0] vane [1, 0, 0]",
            "clubhouse [0, 1, 0] vane [-1, 0, 0]",
            "clubhouse [0, 1, 0] vane [-1, 0, 0]",
            "clubhouse [0, 1, 0] vane [-1, 0, 0]",
            "clubhouse [0, 1, 0] vane [1, 0, 0]",
            "clubhouse [0, 1, 0] vane [1, 0, 0]",
            "cog_tower [-1, 0, 0] steady 1",
            "cog_tower [-1, 0, 0] steady 6",
            "cog_tower [0, 0, -1] steady 1",
            "cog_tower [0, 0, -1] steady 6",
            "cog_tower [0, 0, 1] steady -12",
            "cog_tower [0, 0, 1] steady -15",
            "cog_tower [0, 0, 1] steady -40",
            "cog_tower [0, 0, 1] steady 1",
            "cog_tower [0, 0, 1] steady 30",
            "cog_tower [0, 0, 1] steady 5",
            "cog_tower [0, 0, 1] steady 6",
            "cog_tower [0, 0, 1] sway 7/4s",
            "cog_tower [0, 1, 0] vane [-1, 0, 0]",
            "cog_tower [1, 0, 0] steady 1",
            "cog_tower [1, 0, 0] steady 6",
            "comms_dish [0, 1, 0] wobble 9/40s",
            "community_center [1, 0, 0] wind 24",
            "community_center [1, 0, 0] wind 24",
            "community_center [1, 0, 0] wind 24",
            "corner_cafe [0, 1, 0] opens -98/2.3m",
            "corner_cafe [0, 1, 0] opens 98/2.3m",
            "craftsman_bungalow [1, 0, 0] wobble 4/4.1s",
            "crate_conveyor [0, 0, -1] steady 597",
            "crate_conveyor [0, 0, -1] steady 597",
            "crate_conveyor [0, 0, -1] steady 597",
            "crate_conveyor [0, 0, -1] steady 597",
            "crate_conveyor [0, 0, -1] steady 597",
            "crate_conveyor [0, 0, -1] steady 597",
            "crate_conveyor [0, 0, -1] steady 597",
            "crate_conveyor [0, 0, -1] steady 597",
            "crate_conveyor [0, 0, -1] steady 597",
            "crate_conveyor [0, 0, -1] steady 597",
            "crate_conveyor [0, 0, 1] steady 180",
            "dojo [1, 0, 0] wind 9",
            "dojo [1, 0, 0] wind 9",
            "dormitory [1, 0, 0] wind 7",
            "drone_perch [0, 1, 0] steady -900",
            "drone_perch [0, 1, 0] steady -900",
            "drone_perch [0, 1, 0] steady 900",
            "drone_perch [0, 1, 0] steady 900",
            "drone_perch [0, 1, 0] wobble 8/7s",
            "drying_rack [1, 0, 0] wind 7",
            "dumpling_house [1, 0, 0] wind 6",
            "dumpling_house [1, 0, 0] wind 7",
            "enchanted_library [0, 0, 1] sway -16/1.8s",
            "enchanted_library [0, 0, 1] sway -16/1.8s",
            "enchanted_library [0, 0, 1] sway -16/1.8s",
            "enchanted_library [0, 0, 1] sway 16/1.8s",
            "enchanted_library [0, 0, 1] sway 16/1.8s",
            "enchanted_library [0, 0, 1] sway 16/1.8s",
            "enchanted_library [0, 1, 0] steady 9",
            "energy_node [1, 0, 0] steady 24",
            "energy_node [1, 1, 0] steady -18",
            "farmhouse [0, 1, 0] vane [1, 0, 0]",
            "farmhouse [1, 0, 0] wind 9",
            "farmhouse [1, 0, 0] wind 9",
            "farmhouse [1, 0, 0] wind 9",
            "flagpole [0, 1, 0] vane [1, 0, 0]",
            "floating_cube [0, 1, 0] steady 9",
            "fortified_ruin [0, 0, 1] steady 60",
            "fortified_ruin [1, 0, 0] wind 9",
            "foundry [-1, 0, 0] steady -68",
            "foundry [-1, 0, 0] steady 23",
            "foundry [-1, 0, 0] steady 23",
            "foundry [0, 0, 1] wobble 24/5s",
            "foundry [1, 0, 0] sway 5.6/4s",
            "galley_module [0, 0, 1] steady 3",
            "gantry_crane [-1, 0, 0] Roll",
            "gantry_crane [-1, 0, 0] Roll",
            "gantry_crane [-1, 0, 0] Roll",
            "gantry_crane [-1, 0, 0] Roll",
            "garden_kitchen [0, 1, 0] opens -98/2.3m",
            "gas_station [0, 1, 0] steady 12",
            "general_store [0, 1, 0] opens -98/2.3m",
            "gibbet_cage [0, 0, 1] wind 5",
            "gym [0, 1, 0] vane [1, 0, 0]",
            "gym [0, 1, 0] vane [1, 0, 0]",
            "habitat_dome [0, 1, 0] steady 10",
            "harbour_battery [0, 1, 0] vane [1, 0, 0]",
            "harbour_tavern [0, 1, 0] opens -98/2.3m",
            "harbour_tavern [0, 1, 0] opens 98/2.3m",
            "harbour_tavern [0, 1, 0] vane [1, 0, 0]",
            "harbour_tavern [1, 0, 0] wind 12",
            "headland_redoubt [0, 1, 0] vane [1, 0, 0]",
            "hearth_hall [0, 1, 0] opens -98/2.3m",
            "hearth_hall [1, 0, 0] wind 8",
            "holo_billboard [0, 1, 0] wobble 4/11s",
            "homestead_shack [1, 0, 0] wind 9",
            "homestead_shack [1, 0, 0] wind 9",
            "homestead_shack [1, 0, 0] wind 9",
            "jail [1, 0, 0] wobble 4/2.9s",
            "lake_castle [0, 1, 0] vane [0, 0, 1]",
            "landing_pad [0, 1, 0] vane [1, 0, 0]",
            "laundry_line [1, 0, 0] wind 13",
            "laundry_line [1, 0, 0] wind 14",
            "laundry_line [1, 0, 0] wind 18",
            "laundry_line [1, 0, 0] wind 9",
            "light_pylon [1, 0, 0] steady 24",
            "lighthouse [0, 1, 0] steady 20",
            "longship [0, 1, 0] vane [1, 0, 0]",
            "machiya_row [1, 0, 0] wind 7",
            "machiya_row [1, 0, 0] wind 7",
            "machiya_row [1, 0, 0] wind 7",
            "market_stall [1, 0, 0] wind 10",
            "market_stall [1, 0, 0] wind 10",
            "market_stall [1, 0, 0] wind 3",
            "mead_hall [0, 1, 0] vane [1, 0, 0]",
            "mead_hall [0, 1, 0] wind 12",
            "mead_hall [0, 1, 0] wind 12",
            "medieval_castle [0, 1, 0] vane [0, 0, 1]",
            "medieval_castle [0, 1, 0] vane [0, 0, 1]",
            "medieval_hill_fort [0, 1, 0] vane [0, 0, 1]",
            "minka [1, 0, 0] wind 7",
            "nectar_parlour [0, 0, 1] opens -97/2.3m",
            "nectar_parlour [0, 0, 1] opens -97/2.3m",
            "nectar_parlour [0, 0, 1] opens 97/2.3m",
            "nectar_parlour [0, 0, 1] opens 97/2.3m",
            "nectar_parlour [0, 0, 1] opens 97/2.3m",
            "nectar_parlour [0, 0, 1] opens 97/2.3m",
            "nordic_ring_fort [0, 1, 0] vane [1, 0, 0]",
            "nordic_ring_fort [0, 1, 0] wind 13",
            "nordic_ring_fort [0, 1, 0] wind 15",
            "obelisk_ring [0, 1, 0] steady 8",
            "observatory [0, 1, 0] steady 9",
            "office_block [0, 1, 0] vane [1, 0, 0]",
            "orrery_tearoom [0, -1, 0] steady -6",
            "orrery_tearoom [0, -1, 0] steady 3",
            "orrery_tearoom [0, 0, -1] wobble 24/5s",
            "orrery_tearoom [0, 0, 1] opens -57.29578/2.3546495m",
            "orrery_tearoom [0, 0, 1] opens 57.29578/2.3546495m",
            "orrery_tearoom [0, 0, 1] steady 1",
            "orrery_tearoom [0, 0, 1] steady 6",
            "orrery_tearoom [0, 1, 0] steady -90",
            "orrery_tearoom [0, 1, 0] steady 10",
            "orrery_tearoom [0, 1, 0] steady 14",
            "orrery_tearoom [0, 1, 0] steady 15",
            "orrery_tearoom [0, 1, 0] steady 2",
            "orrery_tearoom [0, 1, 0] steady 3",
            "orrery_tearoom [0, 1, 0] steady 39",
            "orrery_tearoom [0, 1, 0] steady 5",
            "orrery_tearoom [0, 1, 0] steady 7",
            "owl_bookshop [0, 0, 1] wind 7",
            "owl_bookshop [0, 1, 0] opens 98/2.3m",
            "palisade_gateway [0, 1, 0] wind 15",
            "palisade_gateway [0, 1, 0] wind 17",
            "parasol_bar [0, 1, 0] opens -98/2.3m",
            "parasol_bar [0, 1, 0] opens 98/2.3m",
            "parasol_bar [0, 1, 0] steady -11",
            "parasol_bar [0, 1, 0] steady 15",
            "parking_garage [0, 1, 0] vane [1, 0, 0]",
            "pipework [-1, 0, 0] steady -15",
            "pipework [-1, 0, 0] steady 8",
            "pipework [-1, 0, 0] steady 8",
            "pipework [0, 0, 1] wobble 24/5s",
            "post_apoc_gateway [1, 0, 0] wind 9",
            "powder_magazine [0, 1, 0] vane [1, 0, 0]",
            "pressure_tank [0, 0, 1] wobble 24/5s",
            "prize_warehouse [0, 1, 0] vane [1, 0, 0]",
            "pump_house [0, 0, 1] steady 45",
            "pump_house [0, 0, 1] sway -14/8s",
            "pump_house [0, 0, 1] sway -14/8s + sway 12.452257/8s",
            "pump_house [0, 0, 1] sway 14/8s",
            "pump_house [0, 0, 1] wobble 24/5s",
            "pump_house [0, 1, 0] steady 180",
            "radio_mast [1, 0, 0] wind 9",
            "raven_inn [0, 0, 1] steady -18",
            "raven_inn [0, 0, 1] steady -2",
            "raven_inn [0, 0, 1] sway 7/2s",
            "raven_inn [0, 0, 1] wind 9",
            "raven_inn [0, 1, 0] opens -64/2.1m",
            "raven_inn [0, 1, 0] opens -98/2.3m",
            "raven_inn [0, 1, 0] opens 98/2.3m",
            "river_landing [0, 1, 0] vane [0, 0, 1]",
            "river_landing [1, 0, 0] wind 5",
            "roadside_diner [0, 1, 0] opens -98/2.3m",
            "rotting_hulk [1, 0, 0] wind 7",
            "rowing_boathouse [0, 1, 0] vane [1, 0, 0]",
            "rubble_barricade [1, 0, 0] wind 9",
            "rural_farmland_gateway [0, 1, 0] vane [1, 0, 0]",
            "saloon [0, 0, 1] wind 9",
            "saloon [0, 1, 0] opens -84/1.9m + wobble 4/2.6s",
            "saloon [0, 1, 0] opens 84/1.9m + wobble 4/2.6s",
            "salvage_shack [0, 0, 1] steady 40",
            "scarecrow [1, 0, 0] wind 16",
            "scarecrow [1, 0, 0] wind 16",
            "scrap_boiler [0, 0, 1] wobble 24/5s",
            "scrap_boiler [0, 0, 1] wobble 24/5s",
            "scrap_boiler [1, 0, 0] wind 14",
            "scrap_boiler [1, 0, 0] wind 16",
            "scrap_boiler [1, 0, 0] wind 18",
            "scrap_canister [0, 0, 1] steady 45",
            "scrap_wall [0, 0, 1] steady 40",
            "ships_lantern [1, 0, 0] lean 2.5/0.8s",
            "signal_beacon [0, 1, 0] wind 16",
            "signal_mast [0, 1, 0] vane [1, 0, 0]",
            "solar_panel [0, 1, 0] wobble 9/26s",
            "solarpunk_gateway [0, 1, 0] wobble 9/5s",
            "solarpunk_gateway [0, 1, 0] wobble 9/7s",
            "space_outpost_gateway [0, 1, 0] steady 8",
            "spell_circle [0, 1, 0] steady 9",
            "sports_rec_gateway [0, 1, 0] vane [1, 0, 0]",
            "sports_rec_gateway [0, 1, 0] vane [1, 0, 0]",
            "square_bicycle [0, 0, 1] wobble 11/3.4s",
            "square_cafe_table [1, 0, 0] wind 2.5",
            "square_flower_tub [0, 1, 0] steady 50",
            "square_kiosk [0, 0, 1] steady 70",
            "square_pump [0, 1, 0] wobble 38/9s",
            "stadium [0, 1, 0] vane [1, 0, 0]",
            "stadium [0, 1, 0] vane [1, 0, 0]",
            "standing_stone [1, 0, 0] wind 22",
            "standing_stone [1, 0, 0] wind 22",
            "standing_stone [1, 0, 0] wind 22",
            "standing_stone [1, 0, 0] wind 22",
            "standing_stone [1, 0, 0] wind 22",
            "stave_church [0, 1, 0] vane [1, 0, 0]",
            "steampunk_gateway [0, 0, 1] steady -8",
            "steampunk_gateway [0, 0, 1] steady -8",
            "steampunk_gateway [0, 0, 1] steady 1",
            "steampunk_gateway [0, 0, 1] steady 3",
            "steampunk_gateway [0, 0, 1] steady 4",
            "steampunk_gateway [0, 0, 1] steady 4",
            "steampunk_gateway [0, 0, 1] steady 6",
            "steampunk_monument [0, 0, 1] steady -8",
            "steampunk_monument [0, 0, 1] steady -8",
            "steampunk_monument [0, 0, 1] steady 1",
            "steampunk_monument [0, 0, 1] steady 3",
            "steampunk_monument [0, 0, 1] steady 4",
            "steampunk_monument [0, 0, 1] steady 4",
            "steampunk_monument [0, 0, 1] steady 6",
            "still_chamber [0, 1, 0] steady 5",
            "sunday_home [0, 1, 0] opens -98/2.3m",
            "survivor_lean_to [0, 0, 1] steady 40",
            "swing_set [1, 0, 0] wobble 13/3.4s",
            "swing_set [1, 0, 0] wobble 8/2.9s",
            "tenement [0, 1, 0] steady -26",
            "tenement [1, 0, 0] wind 20",
            "tenement [1, 0, 0] wind 20",
            "tenement [1, 0, 0] wind 20",
            "tenement [1, 0, 0] wind 20",
            "tenement [1, 0, 0] wind 20",
            "tenement [1, 0, 0] wind 20",
            "thermopolium [0, 1, 0] opens -172/2.3m",
            "thermopolium [0, 1, 0] opens -88/2.3m",
            "thermopolium [0, 1, 0] opens 172/2.3m",
            "thermopolium [0, 1, 0] opens 88/2.3m",
            "thermopolium [1, 0, 0] wind 6",
            "ticket_booth [0, 1, 0] vane [-1, 0, 0]",
            "tidal_station [0, 0, 1] steady -26",
            "tidal_station [0, 0, 1] steady 28",
            "tidal_station [0, 0, 1] steady 28",
            "tidal_station [0, 0, 1] steady 28",
            "tidal_station [1, 0, 0] wobble 3.5/5.7s",
            "tidal_station [1, 0, 0] wobble 3.5/5s",
            "tidal_station [1, 0, 0] wobble 3.5/6.4s",
            "tidal_station [1, 0, 0] wobble 3.5/7.1s",
            "tinkerers_shack [0, 0, 1] steady 1",
            "tinkerers_shack [0, 0, 1] steady 6",
            "tinkerers_shack [0, 0, 1] sway 9/3.2s",
            "tinkerers_shack [0, 0, 1] sway 9/3.2s",
            "tinkerers_shack [1, 0, 0] steady -20",
            "tinkerers_shack [1, 0, 0] steady -20",
            "tinkerers_shack [1, 0, 0] steady 10",
            "tinkerers_shack [1, 0, 0] steady 25",
            "toadstool_inn [0, 1, 0] opens -98/2.3m",
            "toadstool_inn [0, 1, 0] opens 98/2.3m",
            "toadstool_inn [1, 0, 0] wind 8",
            "tumbleweed [0, 0, 1] wobble 7/3.1s",
            "turf_house [1, 0, 0] wind 7",
            "turf_house [1, 0, 0] wind 8",
            "turf_house [1, 0, 0] wind 9",
            "watchtower [0, 1, 0] vane [0, 0, 1]",
            "water_tower [0, 1, 0] vane [0, 0, 1]",
            "waterfront_concert_hall [0, 1, 0] vane [1, 0, 0]",
            "waterfront_concert_hall [0, 1, 0] vane [1, 0, 0]",
            "waterfront_concert_hall [0, 1, 0] vane [1, 0, 0]",
            "watermill [0, 0, 1] steady -12",
            "watermill [0, 1, 0] vane [1, 0, 0]",
            "wind_pump [0, 0, 1] steady -55",
            "wind_pump [0, 1, 0] vane [0, 0, 1]",
            "wind_turbine [0, 0, 1] wind 7",
            "wind_turbine [0, 0, 1] wind 7",
            "wind_turbine [0, 1, 0] steady 34",
            "windmill [0, 0, 1] steady -20",
            "windmill [0, 1, 0] vane [0, 0, 1]",
            "windsock [0, 1, 0] vane [1, 0, 0]",
            "works_canteen [0, 0, 1] steady -6",
            "works_canteen [0, 0, 1] steady 6",
            "works_gateway [0, 0, 1] steady -20",
            "works_gateway [0, 0, 1] steady -20",
            "works_gateway [0, 0, 1] steady 6",
            "works_plaque_monument [0, 0, 1] steady -20",
            "works_plaque_monument [0, 0, 1] steady 5",
            "world_banner [1, 0, 0] wind 3.5",
            "wreck_bar [0, 0, 1] steady 26",
            "yard_carpet_bar [1, 0, 0] wind 12",
            "yard_spring_bear [1, 0, 0] wobble 3.5/2.6s",
            "yard_swing [1, 0, 0] wind 9",
            "yard_washing_green [1, 0, 0] wind 11",
            "yard_washing_green [1, 0, 0] wind 7",
        ];
        assert_eq!(got, want);
    }

    /// #1940: which catalogue entries slide and swell, and how - each part's
    /// terms and its axis (a slide's) in the entry's own frame, pinned whole
    /// as the turns are, so a horse that stops riding or a part that starts
    /// sliding is a decision someone took. The motions' fit - the horses'
    /// phases round the ring, the press on the crates' beat, the cable on the
    /// hook - is each entry's own guard's to hold.
    #[test]
    fn the_catalogue_slides_and_swells_exactly_these_parts() {
        use crate::items::util::placed;
        use crate::pds::{SlideTerm, SwellTerm};
        let mut got: Vec<String> = Vec::new();
        for e in ENTRIES {
            let built = e.build("");
            for p in placed(&built) {
                if let Some(slide) = &p.node.slide {
                    let axis = (p.world.rotation * bevy::prelude::Vec3::from_array(slide.axis.0))
                        .normalize()
                        .to_array()
                        .map(|c| c.round() as i32);
                    let terms: Vec<String> = slide
                        .terms
                        .iter()
                        .map(|t| match t {
                            SlideTerm::Swing {
                                amplitude,
                                period,
                                phase,
                            } => format!("swing {}/{}s at {}", amplitude.0, period.0, phase.0),
                            SlideTerm::Bounce {
                                height,
                                period,
                                phase,
                            } => format!("bounce {}/{}s at {}", height.0, period.0, phase.0),
                            SlideTerm::Belt {
                                speed,
                                length,
                                start,
                            } => format!("belt {}/{} from {}", speed.0, length.0, start.0),
                            SlideTerm::Opens { by, near } => {
                                format!("opens {}/{}m", by.0, near.0)
                            }
                            other => other.label().to_string(),
                        })
                        .collect();
                    got.push(format!("{} slide {axis:?} {}", e.slug(), terms.join(" + ")));
                }
                if let Some(swell) = &p.node.swell {
                    let terms: Vec<String> = swell
                        .terms
                        .iter()
                        .map(|t| match t {
                            SwellTerm::Swing {
                                amount,
                                period,
                                phase,
                            } => format!("swing {}/{}s at {}", amount.0, period.0, phase.0),
                            other => other.label().to_string(),
                        })
                        .collect();
                    got.push(format!(
                        "{} swell {:?} {}",
                        e.slug(),
                        swell.weights.0,
                        terms.join(" + ")
                    ));
                }
            }
        }
        got.sort();
        let want = [
            "alien_organic_monument swell [1.0, 1.0, 1.0] swing 0.03/4.5s at 100",
            "alien_organic_monument swell [1.0, 1.0, 1.0] swing 0.03/4.5s at 270",
            "alien_organic_monument swell [1.0, 1.0, 1.0] swing 0.03/4.5s at 50",
            "barn slide [1, 0, 0] opens -1.83/2.3m",
            "buoy slide [0, 1, 0] Waves",
            "cacao_house slide [1, 0, 0] opens -0.76/2.3m",
            "cacao_house slide [1, 0, 0] opens 0.76/2.3m",
            "carousel slide [0, 1, 0] swing 0.3/3s at 0",
            "carousel slide [0, 1, 0] swing 0.3/3s at 135",
            "carousel slide [0, 1, 0] swing 0.3/3s at 180",
            "carousel slide [0, 1, 0] swing 0.3/3s at 225",
            "carousel slide [0, 1, 0] swing 0.3/3s at 270",
            "carousel slide [0, 1, 0] swing 0.3/3s at 315",
            "carousel slide [0, 1, 0] swing 0.3/3s at 45",
            "carousel slide [0, 1, 0] swing 0.3/3s at 90",
            "chitinous_hive swell [1.0, 1.0, 1.0] swing 0.025/4.8s at 0",
            "chitinous_hive swell [1.0, 1.0, 1.0] swing 0.025/4.8s at 120",
            "chitinous_hive swell [1.0, 1.0, 1.0] swing 0.025/4.8s at 180",
            "chitinous_hive swell [1.0, 1.0, 1.0] swing 0.025/4.8s at 240",
            "chitinous_hive swell [1.0, 1.0, 1.0] swing 0.025/4.8s at 300",
            "chitinous_hive swell [1.0, 1.0, 1.0] swing 0.025/4.8s at 60",
            "chitinous_hive swell [1.0, 1.0, 1.0] swing 0.05/4.5s at 0",
            "chitinous_hive swell [1.0, 1.0, 1.0] swing 0.12/4s at 0",
            "chitinous_hive swell [1.0, 1.0, 1.0] swing 0.12/4s at 180",
            "chitinous_hive swell [1.0, 1.0, 1.0] swing 0.12/4s at 270",
            "chitinous_hive swell [1.0, 1.0, 1.0] swing 0.12/4s at 90",
            "crate_conveyor slide [0, 1, 0] bounce 0.42/2s at 0",
            "crate_conveyor slide [1, 0, 0] belt 0.625/7.5 from 0",
            "crate_conveyor slide [1, 0, 0] belt 0.625/7.5 from 1.25",
            "crate_conveyor slide [1, 0, 0] belt 0.625/7.5 from 2.5",
            "crate_conveyor slide [1, 0, 0] belt 0.625/7.5 from 3.75",
            "crate_conveyor slide [1, 0, 0] belt 0.625/7.5 from 5",
            "crate_conveyor slide [1, 0, 0] belt 0.625/7.5 from 6.25",
            "dojo slide [1, 0, 0] opens -0.96/2.3m",
            "dojo slide [1, 0, 0] opens 0.96/2.3m",
            "dumpling_house slide [1, 0, 0] opens -0.77/2.3m",
            "dumpling_house slide [1, 0, 0] opens -0.83/2.3m",
            "dumpling_house slide [1, 0, 0] opens 0.77/2.3m",
            "dumpling_house slide [1, 0, 0] opens 0.83/2.3m",
            "egg_sac swell [1.0, 1.0, 1.0] swing 0.025/4.5s at 0",
            "egg_sac swell [1.0, 1.0, 1.0] swing 0.03/3.6s at 140",
            "egg_sac swell [1.0, 1.0, 1.0] swing 0.03/3.6s at 216",
            "egg_sac swell [1.0, 1.0, 1.0] swing 0.03/3.6s at 60",
            "enchanted_library slide [0, 1, 0] swing 0.105000004/5.2s at 90",
            "enchanted_library slide [0, 1, 0] swing 0.119/5.2s at 180",
            "enchanted_library slide [0, 1, 0] swing 0.133/5.2s at 0",
            "fleshy_spire swell [1.0, 1.0, 1.0] swing 0.06/5s at 0",
            "floating_cube slide [0, 1, 0] swing 0.05/8s at 0",
            "galley_module slide [1, 0, 0] opens -1.28/2.3m",
            "gantry_crane slide [0, -1, 0] swing 2/13s at 0",
            "gantry_crane slide [0, 0, 1] swing 3/30s at 0",
            "gantry_crane slide [1, 0, 0] swing 4/17s at 0",
            "gantry_crane swell [0.0, 1.0, 0.0] swing 0.5/13s at 0",
            "gas_station slide [0, 0, -1] swing 0.05/1.5s at 210 + swing 0.025/0.75s at 330",
            "gas_station slide [0, 0, -1] swing 0.05/1.5s at 330 + swing 0.025/0.75s at 210",
            "gas_station slide [0, 0, -1] swing 0.05/1.5s at 90 + swing 0.025/0.75s at 90",
            "glyph_arch slide [0, 1, 0] swing 0.04/14s at 60",
            "glyph_arch slide [0, 1, 0] swing 0.04/14s at 60",
            "glyph_arch slide [0, 1, 0] swing 0.04/14s at 60",
            "glyph_arch slide [0, 1, 0] swing 0.05/14s at 0",
            "light_disc slide [0, 1, 0] swing 0.05/6s at 0",
            "light_disc slide [0, 1, 0] swing 0.05/6s at 240",
            "light_disc slide [0, 1, 0] swing 0.05/6s at 300",
            "motel slide [0, 0, -1] swing 0.05/3.6s at 210 + swing 0.025/1.8s at 330",
            "motel slide [0, 0, -1] swing 0.05/3.6s at 330 + swing 0.025/1.8s at 210",
            "motel slide [0, 0, -1] swing 0.05/3.6s at 90 + swing 0.025/1.8s at 90",
            "motel slide [0, 0, 1] swing 0.05/3.6s at 210 + swing 0.025/1.8s at 330",
            "motel slide [0, 0, 1] swing 0.05/3.6s at 330 + swing 0.025/1.8s at 210",
            "motel slide [0, 0, 1] swing 0.05/3.6s at 90 + swing 0.025/1.8s at 90",
            "nectar_parlour swell [1.0, 0.0, 1.0] swing 0.014/7s at 0",
            "nectar_parlour swell [1.0, 1.0, 1.0] swing 0.025/4.8s at 0",
            "nectar_parlour swell [1.0, 1.0, 1.0] swing 0.025/4.8s at 140",
            "nectar_parlour swell [1.0, 1.0, 1.0] swing 0.025/4.8s at 70",
            "nectar_parlour swell [1.0, 1.0, 1.0] swing 0.05/7s at 180",
            "noodle_bar slide [1, 0, 0] belt 0.14/0.46 from 0",
            "noodle_bar slide [1, 0, 0] opens -0.73/2.3m",
            "noodle_bar slide [1, 0, 0] opens 0.73/2.3m",
            "noodle_bar slide [1, 0, 0] swing 1.1/46s at 0",
            "orrery_tearoom slide [1, 0, 0] opens -0.6/2.3m",
            "orrery_tearoom slide [1, 0, 0] opens 0.6/2.3m",
            "overlook_tower slide [0, 0, -1] swing 0.05/1.5s at 210 + swing 0.025/0.75s at 330",
            "overlook_tower slide [0, 0, -1] swing 0.05/1.5s at 330 + swing 0.025/0.75s at 210",
            "overlook_tower slide [0, 0, -1] swing 0.05/1.5s at 90 + swing 0.025/0.75s at 90",
            "pod_cluster swell [1.0, 1.0, 1.0] swing 0.025/4.8s at 0",
            "pod_cluster swell [1.0, 1.0, 1.0] swing 0.025/4.8s at 144",
            "pod_cluster swell [1.0, 1.0, 1.0] swing 0.025/4.8s at 216",
            "pod_cluster swell [1.0, 1.0, 1.0] swing 0.025/4.8s at 288",
            "pod_cluster swell [1.0, 1.0, 1.0] swing 0.025/4.8s at 72",
            "pod_cluster swell [1.0, 1.0, 1.0] swing 0.05/4s at 0",
            "roadside_diner slide [0, 0, -1] swing 0.05/2.4s at 270",
            "roadside_diner slide [0, 0, -1] swing 0.05/2.4s at 90",
            "roadside_diner slide [0, 0, 1] swing 0.05/2.4s at 270",
            "roadside_diner slide [0, 0, 1] swing 0.05/2.4s at 90",
            "roadside_monument slide [0, 0, -1] swing 0.05/1.5s at 210 + swing 0.025/0.75s at 330",
            "roadside_monument slide [0, 0, -1] swing 0.05/1.5s at 330 + swing 0.025/0.75s at 210",
            "roadside_monument slide [0, 0, -1] swing 0.05/1.5s at 90 + swing 0.025/0.75s at 90",
            "runestone slide [0, 1, 0] swing 0.035/6s at 0",
            "runestone slide [0, 1, 0] swing 0.035/6s at 120",
            "spawning_pools swell [1.0, 0.0, 1.0] swing 0.035/6s at 0",
            "spore_vent swell [1.0, 1.0, 1.0] swing 0.1/3s at 0",
            "still_chamber slide [1, 0, 0] opens -1.56/2.3m",
            "works_canteen slide [0, 1, 0] opens 0.78/2.3m",
            "works_canteen slide [0, 1, 0] opens 1.53/2.3m",
            "works_canteen slide [0, 1, 0] opens 2.28/2.3m",
            "wreck_bar slide [1, 0, 0] opens -0.6/2.3m",
            "wreck_bar slide [1, 0, 0] opens 0.6/2.3m",
        ];
        assert_eq!(got, want);
    }

    #[test]
    fn by_slug_resolves_every_entry() {
        for entry in ENTRIES {
            let resolved = by_slug(entry.slug());
            assert!(resolved.is_some(), "by_slug failed for {}", entry.slug());
        }
        assert!(by_slug("not-a-real-entry").is_none());
    }

    #[test]
    fn settlement_structures_are_themed() {
        use crate::StructureRole::{Landmark, Prop, Secondary};
        for e in ENTRIES {
            if matches!(e.role(), Landmark | Secondary | Prop) {
                assert!(
                    !e.themes().is_empty(),
                    "entry {} has a settlement role but no themes() - the deriver \
                     would never place it",
                    e.slug()
                );
            }
        }
    }

    /// #1794: no building's window glows at noon. Every Window-textured glass
    /// of a landmark, a secondary, a gate or a monument that glows - a room
    /// lit behind it - glows from dusk to dawn only (`util::from_dusk`; the
    /// owner's decision of 2026-10-26: a room's light, a window's, while a
    /// lamp's or a lantern's glass keeps its glow at every hour, and no
    /// building's lamp is a Window card). A room's own light behind the glass
    /// is each entry's to mark (`street::lit_from_dusk`), and no test can
    /// tell it from a lamp: the count of every light marked so is held at
    /// [`DUSK_LIGHTS`] at the least, so one put back to every hour is seen.
    ///
    /// Glass lit at every hour: glazing lit by grow lights, as a lamp is.
    #[test]
    fn no_buildings_window_glows_at_noon() {
        const AT_EVERY_HOUR: [&str; 1] = ["greenhouse"];
        use crate::StructureRole::{Gateway, Landmark, Monument, Secondary};
        use crate::pds::{Generator, SovereignTextureConfig};
        /// The Window glass under `node` that glows at every hour; `found`
        /// counts the glass that glows at all, `dusk` every light from dusk
        /// to dawn.
        fn walk(node: &mut Generator, found: &mut usize, dusk: &mut usize) -> Vec<String> {
            let mut lit = Vec::new();
            for m in crate::pds::material_finish::node_materials_mut(&mut node.kind) {
                *dusk += usize::from(m.dusk_to_dawn && m.emission_strength.0 > 0.0);
                if matches!(m.texture, SovereignTextureConfig::Window(_))
                    && m.emission_strength.0 > 0.0
                {
                    *found += 1;
                    if !m.dusk_to_dawn {
                        lit.push(format!("{:?} at {}", m.base_color.0, m.emission_strength.0));
                    }
                }
            }
            for child in &mut node.children {
                lit.extend(walk(child, found, dusk));
            }
            lit
        }
        let (mut found, mut dusk) = (0, 0);
        let mut wrong = Vec::new();
        for entry in ENTRIES {
            if !matches!(entry.role(), Landmark | Secondary | Gateway | Monument) {
                continue;
            }
            let lit = walk(&mut entry.build("did:plc:noon"), &mut found, &mut dusk);
            match (AT_EVERY_HOUR.contains(&entry.slug()), lit.is_empty()) {
                (true, true) => {
                    wrong.push(format!("{} has no glass lit at every hour", entry.slug()))
                }
                (false, false) => {
                    wrong.push(format!("{}'s windows glow at noon: {lit:?}", entry.slug()))
                }
                _ => {}
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
        // The guard reads the windows it means to, and every light that
        // keeps the hour.
        // Redrawn sets build their sashes and light a plain pane behind them,
        // which `dusk` counts.
        assert!(found > 1, "only {found} glowing windows found");
        assert!(dusk >= DUSK_LIGHTS, "only {dusk} lights from dusk to dawn");
    }

    /// How many lights the catalogue's buildings, gates and monuments light
    /// from dusk to dawn at the least (#1794): their windows' glass and the
    /// rooms behind it ([`no_buildings_window_glows_at_noon`]) - as many as
    /// when the pass marked them, so a light put back to every hour is seen.
    const DUSK_LIGHTS: usize = 228;

    /// Wearability and the Attachment role travel together: `wear_socket()`
    /// is what the Wear button keys on, `role()` is what the section and
    /// the by-role browser key on - an entry with one but not the other
    /// would be a wearable nobody can find, or a section row nobody can
    /// wear.
    #[test]
    fn wearability_and_the_attachment_role_travel_together() {
        use crate::StructureRole;
        for e in ENTRIES {
            assert_eq!(
                e.wear_socket().is_some(),
                e.role() == StructureRole::Attachment,
                "entry {}: wear_socket() and StructureRole::Attachment must agree",
                e.slug()
            );
            // A fit declaration only means anything on a wearable (#1089):
            // the fit is applied in the Wear path's dress-time placement,
            // which an entry without a socket never reaches.
            assert!(
                e.wear_fit().is_none() || e.wear_socket().is_some(),
                "entry {}: wear_fit() without wear_socket() is dead metadata",
                e.slug()
            );
        }
    }

    #[test]
    fn category_is_the_role_derived_section_for_every_entry() {
        use crate::CatalogueCategory;
        // category() must stay a pure view of role(): every shipped entry sits
        // in the section its role maps to, so the catalogue UI grouping and the
        // settlement taxonomy can't drift. Checked against the registry itself
        // rather than a hand-summed per-theme building total that every
        // catalogue addition had to re-tally.
        for e in ENTRIES {
            assert_eq!(
                e.category(),
                e.role().category(),
                "entry {} reports a section that isn't its role's - category() \
                 has drifted from role()",
                e.slug()
            );
        }
        // The four sections partition the registry with no empties: a section
        // that lost all its content would be a silent regression a per-entry
        // check alone can't catch.
        for section in CatalogueCategory::ALL {
            assert!(
                ENTRIES.iter().any(|e| e.category() == section),
                "section {section:?} is empty"
            );
        }
    }
}
