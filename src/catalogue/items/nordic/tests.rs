//! What every piece of the Nordic set keeps, checked over the whole set at once.

use super::*;
use crate::catalogue::CatalogueEntry;
use crate::catalogue::items::family_gates::palisade::PalisadeGateway;
use crate::catalogue::items::family_monuments::figurehead::FigureheadMonument;
use crate::catalogue::items::overhaul::{RedrawnSet, redrawn_set_tests};
use crate::catalogue::items::util::glows;

const SET: RedrawnSet = RedrawnSet {
    pieces: &[
        &mead_hall::MeadHall,
        &turf_house::TurfHouse,
        &stave_church::StaveChurch,
        &boathouse::Boathouse,
        &nordic_ring_fort::RingFort,
        &rune_stones::RuneStones,
        &signal_beacon::SignalBeacon,
        &sod_shelter::SodShelter,
        &longship::Longship,
        &shield_rack::ShieldRack,
        &totem_pole::TotemPole,
        &drying_rack::DryingRack,
        &wood_pile::WoodPile,
        &gateway::NordicGateway,
        &monument::NordicMonument,
        &PalisadeGateway,
        &FigureheadMonument,
    ],
    reaching: &[],
    floating: &[],
};
redrawn_set_tests!(SET);

/// Fire is the steading's light, and its runes are cut and painted: they
/// never glow, so a stone and a god pole have nothing to put out.
#[test]
fn only_fire_glows() {
    assert!(glows(&signal_beacon::SignalBeacon.build("")));
    assert!(glows(&mead_hall::MeadHall.build("")));
    assert!(!glows(&rune_stones::RuneStones.build("")));
    assert!(!glows(&totem_pole::TotemPole.build("")));
}
