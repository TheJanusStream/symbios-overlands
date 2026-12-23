//! Iron Fence - a Gothic Horror prop. A run of wrought iron like black lace:
//! pointed arches laid over one another between spear-headed bars, scrolls
//! under them, a bat in a ring at its middle, and a pinnacled post at either
//! end with ivy up one of them.

use crate::catalogue::items::util::{firm, id_quat, nest, quat_y, worn};
use crate::catalogue::{CatalogueEntry, Footprint, Lining, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::coats::Coat;
use super::haunts::ivy;
use super::ironwork::{bat_sign, post, railing};
use super::tracery::{Tracery, ring};

pub struct IronFence;

impl CatalogueEntry for IronFence {
    fn slug(&self) -> &'static str {
        "iron_fence"
    }
    fn name(&self) -> &'static str {
        "Iron Fence"
    }
    fn description(&self) -> &'static str {
        "Run of black wrought iron like lace: crossed pointed arches, spear heads and a bat in a ring."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Prop
    }
    fn lines_paths(&self) -> Option<Lining> {
        // Post base to post base.
        Some(Lining::Run { length: 3.84 })
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::GothicHorror]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::GOTHIC_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 2.0,
            min_spawn_dist: 18.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The middle of a post on X.
const POST: f32 = 1.80;

fn build_tree() -> Generator {
    let mut iron = Tracery::new();
    let standard = iron.motif(post(2.02));
    for e in [-1.0, 1.0] {
        iron.set(standard, [e * POST, 0.16, 0.0], id_quat());
    }
    railing(&mut iron, 2.0 * POST - 0.14, 11, [0.12, 1.02, 1.30]);
    // The bat in its ring, over the middle bar.
    iron.bars(
        Coat::Iron,
        &ring([0.0, 1.70], 0.235, 16),
        [0.032, 0.034],
        0.0,
        true,
    );
    iron.add(bat_sign(0.21), [0.0, 1.69, 0.0], id_quat());
    let shoe = |x: f32| {
        firm(worn(
            [0.24, 0.34, 0.24],
            0.03,
            [x, 0.0, 0.0],
            Coat::Lichened,
        ))
    };
    let mut parts = vec![shoe(POST), iron.at([0.0; 3])];
    for turn in [0.0, std::f32::consts::PI] {
        let climb = ivy(
            &[&[[0.02, 0.0], [-0.05, 0.6], [0.06, 1.15], [0.0, 1.55]]],
            0.095,
            0.12,
            11.0,
        );
        parts.push(climb.at_turned(
            [POST, 0.10, if turn == 0.0 { -0.075 } else { 0.075 }],
            quat_y(turn),
        ));
    }
    nest(shoe(-POST), parts)
}
