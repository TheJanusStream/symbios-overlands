//! What every piece of the games keeps, checked over the whole kit at once.
//! The pelican on its bicycle has tests of its own.

use super::*;
use crate::CatalogueEntry;
use crate::items::family_monuments::trophy::TrophyMonument;
use crate::items::overhaul::{RedrawnSet, redrawn_set_tests};
use crate::items::util::has_emissive;
use crate::measure;
use crate::pds::GeneratorKind;

const SET: RedrawnSet = RedrawnSet {
    pieces: &[
        &stadium::Stadium,
        &rec_court::RecCourt,
        &clubhouse::Clubhouse,
        &club_room::ClubRoom,
        &gym::Gym,
        &bleachers::Bleachers,
        &ticket_booth::TicketBooth,
        &rowing_boathouse::RowingBoathouse,
        &backstop::Backstop,
        &goalpost::Goalpost,
        &players_bench::PlayersBench,
        &scoreboard::Scoreboard,
        &floodlight_mast::FloodlightMast,
        &tire_stack::TireStack,
        &gateway::SportsRecGateway,
        &monument::SportsRecMonument,
        &TrophyMonument,
    ],
    // The foot of its slipway, under the ground there.
    reaching: &[("rowing_boathouse", 0.2)],
    floating: &[],
};
redrawn_set_tests!(SET);

/// The stadium is the kit's lit hero, and the boathouse, the halls and the
/// masts shine by night too: each keeps its glow, so a ruin's pass has
/// something to put out.
#[test]
fn the_lights_burn() {
    for piece in [
        &stadium::Stadium as &dyn CatalogueEntry,
        &rowing_boathouse::RowingBoathouse,
        &clubhouse::Clubhouse,
        &gym::Gym,
        &floodlight_mast::FloodlightMast,
    ] {
        assert!(has_emissive(&piece.build("")), "{}", piece.slug());
    }
}

/// One can walk into the stadium: from the step before the way in to the
/// middle of the grass nothing solid stands higher than a stair.
#[test]
fn the_way_into_the_stadium_is_open() {
    for piece in measure::solids(&stadium::Stadium.build("")) {
        let [low, high] = [piece.bounds.min, piece.bounds.max];
        let beside = low.x > 1.2 || high.x < -1.2 || low.z > -0.5 || high.z < -15.0;
        assert!(
            beside || high.y < 0.62 || low.y > 3.0,
            "something solid stands in the way in, from {low} to {high}"
        );
    }
}

/// A gate without its one zone is furniture.
#[test]
fn the_gate_opens_once() {
    fn zones(node: &crate::pds::Generator) -> usize {
        let own = matches!(node.kind, GeneratorKind::Gateway { .. }) as usize;
        own + node.children.iter().map(zones).sum::<usize>()
    }
    assert_eq!(zones(&gateway::SportsRecGateway.build("")), 1);
}
