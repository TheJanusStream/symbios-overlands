//! What every piece of the colony keeps, checked over the whole kit at once.

use super::*;
use crate::catalogue::CatalogueEntry;
use crate::catalogue::items::family_gates::light_ring::LightRingGateway;
use crate::catalogue::items::family_monuments::holo_pillar::HoloPillarMonument;
use crate::catalogue::items::measure;
use crate::catalogue::items::overhaul::{RedrawnSet, redrawn_set_tests};
use crate::catalogue::items::util::{assert_owner_panel, glows};
use crate::pds::GeneratorKind;

const SET: RedrawnSet = RedrawnSet {
    pieces: &[
        &habitat_dome::HabitatDome,
        &crash_shelter::CrashShelter,
        &comms_dish::CommsDish,
        &hydroponics::Hydroponics,
        &landing_pad::LandingPad,
        &solar_array::SolarArray,
        &solar_wreck::SolarWreck,
        &desalination_plant::DesalinationPlant,
        &airlock::Airlock,
        &beacon::Beacon,
        &cargo_crate::CargoCrate,
        &rover::Rover,
        &scrap_canister::ScrapCanister,
        &gateway::SpaceOutpostGateway,
        &monument::SpaceOutpostMonument,
        &LightRingGateway,
        &HoloPillarMonument,
    ],
    // The slope up to the deck.
    reaching: &[("landing_pad", 0.8)],
    floating: &[],
};
redrawn_set_tests!(SET);

/// The dome is the kit's lit hero, and the plant is seen from over the
/// water: each keeps its glow, so a ruin's pass has something to put out.
#[test]
fn the_rooms_are_lit() {
    for piece in [
        &habitat_dome::HabitatDome as &dyn CatalogueEntry,
        &desalination_plant::DesalinationPlant,
        &crash_shelter::CrashShelter,
    ] {
        assert!(glows(&piece.build("")), "{}", piece.slug());
    }
}

/// A craft comes down on the deck: nothing higher than the lamps on its curb
/// stands within its six metres.
#[test]
fn the_deck_is_clear() {
    for piece in measure::solids(&landing_pad::LandingPad.build("")) {
        let [low, high] = [piece.bounds.min, piece.bounds.max];
        if high.y < 1.15 {
            continue;
        }
        let [x, z] = [(low.x, high.x), (low.z, high.z)].map(|(a, b)| 0.0_f32.clamp(a, b));
        assert!(
            x.hypot(z) > 6.0,
            "a solid part stands on the deck, from {low} to {high}"
        );
    }
}

/// The plant's stem is a mark for ships: its solid part tops 22 m.
#[test]
fn the_plants_stem_stands_tall() {
    let solids = measure::solids(&desalination_plant::DesalinationPlant.build(""));
    let top = solids.iter().map(|s| s.bounds.max.y).fold(0.0, f32::max);
    assert!(top > 22.0, "its tallest solid part tops {top} m");
}

/// A gate without its one zone is furniture.
#[test]
fn the_gate_opens_once() {
    fn zones(node: &crate::pds::Generator) -> usize {
        let own = matches!(node.kind, GeneratorKind::Gateway { .. }) as usize;
        own + node.children.iter().map(zones).sum::<usize>()
    }
    assert_eq!(zones(&gateway::SpaceOutpostGateway.build("")), 1);
}

#[test]
fn the_monument_shows_the_owner() {
    assert_owner_panel(&monument::SpaceOutpostMonument, "did:plc:test");
}
