//! Berlin's hall in the Edo town's dress (#1600, redrawn #972): storehouses
//! side by side, every one with its gable to the street.
//!
//! - **A store every nine metres** (eleven in the widest hall), its roof
//!   hanging in a curve from its own ridge, a round crest and a gilt pendant
//!   in its white gable.
//! - **A storehouse** has heavy black doors bound in gold up a stone step, a
//!   tiled hood and a lantern over them, barred windows with black shutters,
//!   and a skirt of dark tiles set on the diagonal in white joints.
//! - **Where it trades** the stores open to the street under dyed cloths and
//!   one long tiled eave.
//!
//! What it shares with the town's other four is in
//! [`street_edo`](super::street_edo).

use crate::catalogue::items::street::{StreetKind, StreetSpec};
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::street_edo::{edo_rules, materials};

/// The hall (see the module docs); its rules are `street_hall.cga`.
pub const SPEC: StreetSpec = StreetSpec {
    slug: "feudal_japan_street_hall",
    name: "Kura Warehouse",
    description: "Storehouses side by side: crested white gables, black doors bound in gold, skirts of diagonal tile.",
    themes: &[ThemeArchetype::FeudalJapan],
    kind: StreetKind::Hall,
    band: ProsperityBand::ANY,
    // A storehouse's tall floor, and the loft over it.
    storey_m: (6.0, 3.6),
    rules: edo_rules!("street_hall.cga"),
    seed: 0x005E_EDA1_7BA5_0005,
    materials,
    round_meshes: &["Tube"],
    solid_meshes: &["Wall", "Door", "Pane", "Room", "Trim", "Post", "Eave"],
};
