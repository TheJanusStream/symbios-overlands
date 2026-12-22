//! Berlin's long block in the hive's dress (#1598, redrawn #972): one long
//! ribbed beast lying along the street.
//!
//! - **Ribs from the ground to the ground**: three to every eighteen metres,
//!   up the front, over the roof and down the back, each rooted in a knuckle
//!   of flesh. A mouth stands in the middle of every eighteen metres,
//!   between two of them.
//! - **Teal shell**, where the houses are violet, pocked with bare pods, and
//!   an apron of wing cases under every third storey.
//! - **A crest** of upright cases runs down its back over a line of light.
//!
//! What it shares with the hive's other four is in
//! [`street_grown`].

use std::collections::HashMap;

use crate::catalogue::items::street::{StreetKind, StreetSpec};
use crate::pds::SovereignMaterialSettings;
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::street_grown::{self, ROUND, SOLID, hive_rules, pod_rim};

/// The hive block (see the module docs); its rules are `street_block.cga`.
pub const SPEC: StreetSpec = StreetSpec {
    slug: "alien_organic_street_block",
    name: "Hive Block",
    description: "One long ribbed beast along the street: ivory ribs from the ground over its \
                  back, rows of round pods in teal shell, a toothed mouth to each section and a \
                  crest of upright wing cases over a line of light.",
    themes: &[ThemeArchetype::AlienOrganic],
    kind: StreetKind::Block,
    band: ProsperityBand::ANY,
    // The foot storey, then the low brood storeys.
    storey_m: (3.6, 3.0),
    rules: hive_rules!("street_block.cga"),
    seed: 0x005E_EDA1_7BB3_0002,
    materials,
    round_meshes: ROUND,
    solid_meshes: SOLID,
};

/// The hive's street palette, its pods rimmed in the block's own teal: they
/// have no ring of flesh round them to set them off.
fn materials() -> HashMap<String, SovereignMaterialSettings> {
    let mut m = street_grown::materials();
    m.insert(
        "Glass".to_string(),
        pod_rim([0.040, 0.105, 0.145], 0.08, 0.42),
    );
    m
}
