//! The street lamp (#972): a tall fluted post in the bronzes' green whose
//! top bends over like a bishop's crook, a scroll in the bend, and a bell of
//! milk glass hung from its end over the road.

use crate::catalogue::items::fx::light::{Lamp, lit};
use crate::catalogue::items::util::{assemble, boss, cut_round, firm, hoop, limb, tipped, upright};
use crate::catalogue::{CatalogueEntry, Footprint, Lining, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::coats::Coat;

/// Where the glass hangs, out over the road.
const GLASS: [f32; 3] = [2.05, 5.35, 0.0];

pub struct StreetLamp;

impl CatalogueEntry for StreetLamp {
    fn slug(&self) -> &'static str {
        "street_lamp"
    }
    fn name(&self) -> &'static str {
        "Street Lamp"
    }
    fn description(&self) -> &'static str {
        "Bishop's crook of green bronze with a scroll in its bend, a bell of warm glass hung over the road."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Prop
    }
    fn lines_paths(&self) -> Option<Lining> {
        // Its arm reaches along +X, over the path.
        Some(Lining::Post {
            stride: 16.0,
            face: std::f32::consts::FRAC_PI_2,
        })
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::ModernCity]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::CITY_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 1.0,
            min_spawn_dist: 20.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        const TURNED: [(f32, f32); 9] = [
            (0.26, 0.0),
            (0.26, 0.18),
            (0.19, 0.30),
            (0.15, 0.85),
            (0.19, 0.95),
            (0.11, 1.08),
            (0.070, 4.60),
            (0.10, 4.70),
            (0.0, 4.72),
        ];
        const BELL: [(f32, f32); 6] = [
            (0.34, 0.0),
            (0.34, 0.05),
            (0.24, 0.17),
            (0.10, 0.26),
            (0.07, 0.42),
            (0.0, 0.42),
        ];
        let [x, y, z] = GLASS;
        let bronze = Coat::Bronze;
        assemble(vec![
            firm(cut_round(&TURNED, 14, [0.0; 3], bronze)),
            hoop([0.185, 0.02], [6, 14], [0.0, 0.95, 0.0], Coat::Gilt),
            // The crook.
            firm(limb(
                &[
                    [0.0, 4.55, 0.0, 0.066],
                    [0.02, 5.40, 0.0, 0.060],
                    [0.32, 6.22, 0.0, 0.056],
                    [1.02, 6.62, 0.0, 0.052],
                    [1.72, 6.40, 0.0, 0.046],
                    [x, y + 0.40, 0.0, 0.040],
                ],
                [8, 4],
                bronze,
            )),
            // The scroll in its bend, and a leaf on its back.
            limb(
                &[
                    [0.02, 4.95, 0.0, 0.040],
                    [0.62, 5.22, 0.0, 0.036],
                    [1.06, 5.72, 0.0, 0.032],
                    [0.92, 6.18, 0.0, 0.030],
                    [0.52, 6.10, 0.0, 0.028],
                    [0.50, 5.76, 0.0, 0.024],
                    [0.72, 5.72, 0.0, 0.022],
                ],
                [6, 4],
                bronze,
            ),
            boss([0.075; 3], [8, 12], [0.72, 5.76, 0.0], Coat::Gilt),
            boss([0.085, 0.12, 0.085], [8, 12], [1.02, 6.72, 0.0], Coat::Gilt),
            cut_round(&BELL, 18, [x, y + 0.06, z], bronze),
            tipped(
                hoop([0.09, 0.018], [5, 14], [x, y + 0.52, z], Coat::Gilt),
                upright(),
            ),
            lit(
                boss([0.26, 0.24, 0.26], [10, 18], GLASS, Coat::Lamp),
                Lamp::Street { over: y },
            ),
        ])
    }
}
