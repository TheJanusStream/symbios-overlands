//! Berlin's long block in the haunted parish's dress (#1598, redrawn #972): an
//! asylum drawn like the side of a cathedral.
//!
//! - **Ribs** run from the ground storey to the eaves, windows stacked
//!   between them, so that it is all height.
//! - **A column of bays** stands out of every section's middle over its door,
//!   and a great gable stepped like a crow's stair closes it, a rose in it.
//! - **Dormers** with an amber lancet stand to each side of the gable, iron
//!   cresting on the ridge behind them.
//! - **A round turret** under a witch's hat on both corners.
//! - **Two walls**: brick with pale quoins over an ashlar foot, or ashlar.
//!
//! What it shares with the parish's other four is in
//! [`street_parish`](super::street_parish).

use crate::catalogue::items::street::{StreetKind, StreetSpec};
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::street_parish::{ROUND, SOLID_ROUND, materials, parish_rules};

/// The long block (see the module docs); its rules are `street_block.cga`.
pub const SPEC: StreetSpec = StreetSpec {
    slug: "gothic_horror_street_block",
    name: "Asylum Block",
    description: "Too tall and too thin: windows between ribs from pavement to eaves, a \
                  stepped gable to every section.",
    themes: &[ThemeArchetype::GothicHorror],
    kind: StreetKind::Block,
    band: ProsperityBand::ANY,
    storey_m: (4.2, 3.2),
    rules: parish_rules!("street_turret.cga", "street_block.cga"),
    seed: 0x005E_EDA1_7BB2_0002,
    materials,
    round_meshes: ROUND,
    solid_meshes: SOLID_ROUND,
};
