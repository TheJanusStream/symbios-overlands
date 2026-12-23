//! Berlin's detached house in black glass (#1600, redrawn #972): one perfect
//! block cut into eight, twice upright and once flat, and one of the eight
//! lifted off its place.
//!
//! - **It stands in from its lot** by `Rim` on every side, and its lower
//!   four stop short of the ground: the house stands on a narrower foot.
//! - **The cuts are its windows**: tall glass at the bottom of the upright
//!   cut on each of the four faces, the door in the front one; a sheet of
//!   light lies in the flat cut and shows as a line all the way round.
//! - **The lifted one** hangs over its corner on a shaft of light, exactly
//!   over the place it came from.

use crate::catalogue::items::street::{StreetKind, StreetSpec};
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::street_blackglass::{blackglass_rules, materials};

/// The detached house (see the module docs); its rules are `street_blackglass.cga` and
/// `street_detached.cga`.
pub const SPEC: StreetSpec = StreetSpec {
    slug: "alien_monolithic_street_detached",
    name: "Monolith Dwelling",
    description: "A perfect black block cut into eight, a cross of light in every face \
                  and one of the eight hanging clear over its place.",
    themes: &[ThemeArchetype::AlienMonolithic],
    kind: StreetKind::Detached,
    band: ProsperityBand::ANY,
    // A tall ground storey for the door, and the rooms over it.
    storey_m: (3.8, 3.4),
    rules: blackglass_rules!("street_detached.cga"),
    seed: 0x005E_EDA1_7BB4_0004,
    materials,
    round_meshes: &[],
    solid_meshes: &["Wall", "Door", "Pane", "Roof", "Trim"],
};
