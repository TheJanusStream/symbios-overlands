//! What every piece of the pirate set keeps, checked over the whole set at once.

use super::*;
use crate::catalogue::items::family_gates::harbour::HarbourGateway;
use crate::catalogue::items::overhaul::{RedrawnSet, redrawn_set_tests};

const SET: RedrawnSet = RedrawnSet {
    pieces: &[
        &harbour_battery::HarbourBattery,
        &harbour_tavern::HarbourTavern,
        &headland_redoubt::HeadlandRedoubt,
        &powder_magazine::PowderMagazine,
        &prize_warehouse::PrizeWarehouse,
        &careening_slip::CareeningSlip,
        &rotting_hulk::RottingHulk,
        &longboat::Longboat,
        &quay_capstan::QuayCapstan,
        &rum_tuns::RumTuns,
        &signal_mast::SignalMast,
        &gibbet_cage::GibbetCage,
        &tideline_bones::TidelineBones,
        &gateway::PirateGateway,
        &monument::PirateMonument,
        &HarbourGateway,
    ],
    reaching: &[],
    floating: &[],
};
redrawn_set_tests!(SET);
