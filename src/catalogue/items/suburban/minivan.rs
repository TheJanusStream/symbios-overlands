//! The family's car at the kerb: a station wagon panelled in redwood, packed
//! for the lake, an inflatable flamingo on top. Nose toward `+X`; the
//! broadside is what reads. The car itself is [`cars::wagon`](super::cars).

use std::f32::consts::FRAC_PI_2;

use crate::catalogue::items::util::{bind, boss, hoop, limb, nest, quat_z, tipped};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::cars::{Kept, luggage, wagon};
use super::coats::Coat;

pub struct Minivan;

impl CatalogueEntry for Minivan {
    fn slug(&self) -> &'static str {
        "minivan"
    }
    fn name(&self) -> &'static str {
        "Minivan"
    }
    fn description(&self) -> &'static str {
        "Long station wagon panelled in redwood, packed for the lake, an inflatable flamingo on its roof."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Prop
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Suburban]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::SUB_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 1.6,
            min_spawn_dist: 20.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The roof's height.
const DECK: f32 = 1.55;

fn build_tree() -> Generator {
    let mut parts = wagon(&Kept {
        paint: Coat::Turquoise,
        roof: Coat::White,
        panels: Coat::Redwood,
        runs: true,
    });
    let body = parts.remove(0);
    parts.extend(luggage(DECK));
    parts.extend(float([-1.38, DECK + 0.09, 0.0]));
    nest(body, bind(parts))
}

/// The flamingo that is a swimming ring, lying on the luggage rail.
fn float(foot: [f32; 3]) -> Vec<Generator> {
    let [x, y, z] = foot;
    let ring = y + 0.12;
    vec![
        hoop([0.29, 0.12], [10, 22], [x, ring, z], Coat::Flamingo),
        limb(
            &[
                [x + 0.24, ring, z, 0.10],
                [x + 0.36, ring + 0.20, z, 0.068],
                [x + 0.31, ring + 0.40, z, 0.055],
                [x + 0.26, ring + 0.54, z, 0.058],
                [x + 0.36, ring + 0.63, z, 0.075],
                [x + 0.47, ring + 0.59, z, 0.052],
            ],
            [10, 3],
            Coat::Flamingo,
        ),
        limb(
            &[
                [x + 0.46, ring + 0.60, z, 0.045],
                [x + 0.55, ring + 0.49, z, 0.02],
            ],
            [8, 2],
            Coat::Dark,
        ),
        tipped(
            boss(
                [0.13, 0.07, 0.10],
                [8, 12],
                [x - 0.34, ring + 0.12, z],
                Coat::Flamingo,
            ),
            quat_z(-0.7),
        ),
        // The valve's cap: a ring that lies here must have been blown up.
        tipped(
            boss(
                [0.025, 0.03, 0.025],
                [6, 8],
                [x, ring + 0.11, z + 0.29],
                Coat::White,
            ),
            quat_z(FRAC_PI_2),
        ),
    ]
}
