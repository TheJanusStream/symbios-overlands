//! Supertall tower (#972), the theme's landmark: two towers out of one market
//! hall, 142 m and 113 m high, each a pile of blocks that other people built
//! at another time - flats with balconies, hung capsules, black glass,
//! verandas - and pushed a little out of line with the one below. Under every
//! block a floor is left open for a garden; bridges with swept roofs tie the
//! two, and ducts climb their backs. On the taller, four chrome horns hold a
//! paper lantern nine metres high, which is what it is known by.
//!
//! All but the signs - a koi thirteen metres long, a dancer on the back, a
//! fan and a bowl of noodles - and the transformer at its foot is one
//! grammar, `neon_megatower.cga`, over the shapes the night market's streets
//! are made of: see [`towers`](super::towers).

use crate::catalogue::items::util::slab;
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::coats::Coat;
use super::fx;
use super::pack::packed;
use super::street_market::market_rules;
use super::towers::{Tower, sign};
use super::tubes::{BOWL, DANCER, FAN, KOI, Sketch};

pub struct NeonMegatower;

impl CatalogueEntry for NeonMegatower {
    fn slug(&self) -> &'static str {
        "neon_megatower"
    }
    fn name(&self) -> &'static str {
        "Supertall Tower"
    }
    fn description(&self) -> &'static str {
        "Two towers piled block on block with gardens between, bridges, a great koi, a paper lantern 160 m up."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Landmark
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Cyberpunk]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::CYBER_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: CLEARANCE,
            min_spawn_dist: 70.0,
        }
    }
    fn lot_half_width(&self) -> f32 {
        LOT_HALF
    }
    fn ground_radius(&self) -> Option<f32> {
        Some(GROUND_R)
    }
    fn ruin_max_lean(&self) -> Option<f32> {
        Some(RUIN_SWAY_M / TIP)
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// How far other buildings keep away, as a circle (m): it keeps every prop
/// of a settlement clear of the walls (#1559).
const CLEARANCE: f32 = 23.0;
/// How far the footing's corners reach (m).
const GROUND_R: f32 = 13.1;
/// Half the lot it wants (m).
const LOT_HALF: f32 = 9.3;
/// How deep its footing reaches (m). The catalogue's rule stops at 6 m, and
/// the landmark is drawn up to 1.45 times as large on whatever ground its
/// room gives it: that left daylight under a corner. On level ground nobody
/// sees it, on a slope it is the wall of the tower's terrace.
const FOOTING_DEPTH: f32 = 10.0;
/// How far a ruin's lean, and as far again its knock on the footing that
/// carries the building, may sway the top (m).
const RUIN_SWAY_M: f32 = 0.5;
/// Its highest point, the mast over its lantern (m).
pub(super) const TIP: f32 = 161.1;

const TOWERS: Tower = Tower {
    rules: market_rules!("street_market_roof.cga", "towers.cga", "neon_megatower.cga"),
    lot: [18.4, 18.4],
    fit: [2, 14, 13],
    storey_m: [4.6, 3.1],
    plinth: [18.4, 0.6, 18.4],
    founded: FOOTING_DEPTH,
};

fn build_tree() -> Generator {
    let mut neon = Sketch::default();
    let mut hang = |picture, at, size: f32, back| {
        let cord = 0.02 + size.abs() * 0.0095;
        sign(&mut neon, picture, TOWERS.place(at), size, cord, back);
    };
    // On the black glass of the taller tower, front and back - there it
    // hangs clear of the ducts - and on the lower one's front.
    hang(&KOI, [5.3, 77.2, -4.95], 13.0, 0.95);
    hang(&DANCER, [5.9, 77.2, -17.75], -12.0, 1.75);
    hang(&FAN, [14.85, 48.4, -1.95], 4.8, 0.95);
    hang(&BOWL, [14.7, 13.4, -1.85], 4.6, 0.95);
    // The carp's eye lies between two rails of its rack.
    let [x, y, z] = TOWERS.place([5.3, 82.01, -5.11]);
    neon.rod(Coat::Iron, [x - 3.5, y, z], [x + 3.5, y, z], 0.045);
    let signs = packed(vec![neon.at([0.0; 3])], &[]);
    let mut humming = slab(
        [0.36, 1.7, 1.3],
        TOWERS.place([18.2, 0.85, -12.0]),
        Coat::Yellow,
    );
    humming.audio = fx::transformer_hum();
    TOWERS.built(signs, vec![humming])
}
