//! Berlin's street house in the haunted parish's dress (#1598, redrawn #972): a
//! row of narrow gables that lean out over the pavement.
//!
//! - **Every storey hangs out** a hand past the one below it, on a pale beam.
//! - **Bays and pairs** by turns: a two-light bay under one gable, paired
//!   lancets under hoods in the next.
//! - **A gable to every bay**, steeper than a roof need be, a rose or a
//!   lancet alight in it, an iron finial on its point.
//! - **A round turret** on one corner from the first floor up, an amber slit
//!   to every storey, under a witch's hat; an iron balcony on the first floor.
//! - **Shops or a home**: black shopfronts under pointed heads where it
//!   trades, oxblood shutters where it does not, a door between lanterns.
//!
//! What it shares with the parish's other four is in
//! [`street_parish`](super::street_parish).

use crate::catalogue::items::street::{StreetKind, StreetSpec};
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::street_parish::{ROUND, SOLID_ROUND, materials, parish_rules};

/// The house (see the module docs); its rules are `street_house.cga`.
pub const SPEC: StreetSpec = StreetSpec {
    slug: "gothic_horror_street_house",
    name: "Gothic Townhouse",
    description: "Narrow gables hanging out over the street, a rose alight in the attic, \
                  chimneys that lean.",
    themes: &[ThemeArchetype::GothicHorror],
    kind: StreetKind::House,
    band: ProsperityBand::ANY,
    storey_m: (4.0, 3.4),
    rules: parish_rules!("street_turret.cga", "street_house.cga"),
    seed: 0x005E_EDA1_7BB2_0001,
    materials,
    round_meshes: ROUND,
    solid_meshes: SOLID_ROUND,
};
