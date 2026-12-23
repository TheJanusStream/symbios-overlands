//! Garden bed - a small bed with a stone kerb, planted as a gardener plants:
//! the tall at the back, the scented where the hand passes (#972). An
//! escalation-Calm scatter prop: ground that nobody has trampled.
//!
//! Hollyhocks stand behind roses and a fern, lavender runs along the front,
//! daisies seed themselves between. The gardener has only just gone:
//! the spade is still in the earth, and a robin has taken its handle.
//!
//! The earth is the plants' own slab: everything that grows is one garden,
//! a child of it, so the bed is dragged with its planting.

use crate::catalogue::items::solarpunk::plants::{Garden, Plant};
use crate::catalogue::items::util::{
    bind_walls, boss, carried, cushion, firm, limb, nest, plus, quat_mul, quat_x, quat_z, slab,
    soil, turned, worn,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::{EscalationBand, EscalationTier, ThemeArchetype};

use super::coats::{Coat, Wood};
use super::life::{self, Bird};

/// Half the bed, from the middle of one kerb to the other.
const HALF: [f32; 2] = [0.70, 0.48];
/// The kerb's width, its top, and the earth's.
const KERB: f32 = 0.125;
const TOP: f32 = 0.320;
const EARTH: f32 = 0.255;
/// Where the spade goes into the earth.
const SPADE: [f32; 3] = [0.40, EARTH, -0.09];

pub struct GardenBed;

impl CatalogueEntry for GardenBed {
    fn slug(&self) -> &'static str {
        "garden_bed"
    }
    fn name(&self) -> &'static str {
        "Garden Bed"
    }
    fn description(&self) -> &'static str {
        "Hollyhocks, roses and lavender in a stone kerb. A robin has the spade."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Prop
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        super::all_themes()
    }
    fn escalation_band(&self) -> EscalationBand {
        EscalationBand::only(EscalationTier::Calm)
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 1.3,
            min_spawn_dist: 20.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// What grows here: each plant's place from the middle of the bed, on the
/// earth.
fn planting() -> Garden {
    let y = 0.0;
    Garden::new(11).sides(5).all([
        (Plant::Hollyhock(1.45), [-0.47, y, 0.27], 10.0),
        (Plant::Hollyhock(1.20), [-0.14, y, 0.31], 200.0),
        (Plant::Hollyhock(1.02), [0.47, y, 0.30], 90.0),
        (Plant::Fern(0.55), [0.16, y, 0.20], 30.0),
        (Plant::Rose(1.35), [-0.40, y, 0.02], 0.0),
        (Plant::Rose(1.15), [-0.10, y, 0.04], 130.0),
        (Plant::Lavender(0.72), [-0.52, y, -0.25], 0.0),
        (Plant::Lavender(0.80), [-0.27, y, -0.24], 70.0),
        (Plant::Lavender(0.70), [-0.02, y, -0.27], 140.0),
        (Plant::Tuft(0.26), [0.55, y, -0.02], 40.0),
        (Plant::Tuft(0.33), [0.24, y, -0.29], 250.0),
        (Plant::Lavender(0.74), [0.55, y, -0.28], 210.0),
        (Plant::Rose(1.00), [0.22, y, -0.13], 60.0),
    ])
}

/// The spade, drawn with its edge at the origin, then set down leaning.
fn spade() -> Vec<Generator> {
    let lean = quat_mul(quat_z(-0.10), quat_x(0.13));
    let grip = 0.885;
    let mut parts = carried(
        vec![
            limb(
                &[
                    [0.0, -0.14, 0.012, 0.012],
                    [0.0, 0.03, 0.0, 0.017],
                    [0.0, 0.20, -0.002, 0.021],
                ],
                [6, 2],
                Coat::Iron,
            ),
            cushion(
                [0.088, 0.115, 0.010],
                [0.35, 0.5],
                [6, 10],
                [0.0, -0.01, 0.0],
                Coat::Iron,
            ),
            limb(
                &[
                    [0.0, 0.17, 0.0, 0.017],
                    [0.0, 0.50, 0.004, 0.016],
                    [0.0, grip - 0.10, 0.0, 0.018],
                ],
                [7, 2],
                Coat::Plain(Wood::Oak),
            ),
            // The grip: a loop of ash with a bar across.
            limb(
                &[
                    [-0.058, grip, 0.0, 0.013],
                    [-0.050, grip - 0.065, 0.0, 0.013],
                    [0.0, grip - 0.110, 0.0, 0.016],
                    [0.050, grip - 0.065, 0.0, 0.013],
                    [0.058, grip, 0.0, 0.013],
                ],
                [6, 2],
                Coat::Plain(Wood::Oak),
            ),
            limb(
                &[[-0.072, grip, 0.0, 0.015], [0.072, grip, 0.0, 0.015]],
                [7, 2],
                Coat::Plain(Wood::New),
            ),
        ],
        SPADE,
        lean,
        1.0,
    );
    let perch = plus(SPADE, turned(lean, [0.006, grip + 0.012, 0.0]));
    parts.extend(life::bird(perch, 0.55, 0.155, Bird::ROBIN));
    parts
}

/// The earth with everything that grows in it, the garden its child.
fn planted_earth(parts: Vec<Generator>) -> Generator {
    let [x, z] = HALF;
    let earth = slab([x * 2.0, 0.44, z * 2.0], [0.0, EARTH - 0.22, 0.0], soil());
    let mut garden = planting().grown();
    garden.transform.translation.0 = [0.0, EARTH, 0.0];
    let mut on_it = vec![garden];
    on_it.extend(parts);
    nest(earth, on_it)
}

/// The kerb, each side in stones of its own length, no two quite of a
/// height: three along the front and the back, two along the ends.
fn kerb() -> Vec<Generator> {
    let [x, z] = HALF;
    let stones: [(f32, f32); 5] = [
        (-0.445, 0.400),
        (0.020, 0.510),
        (0.475, 0.380),
        (-0.200, 0.450),
        (0.225, 0.385),
    ];
    let mut all = Vec::new();
    for (i, side) in [-1.0_f32, 1.0].into_iter().enumerate() {
        for (k, (at, long)) in stones.into_iter().enumerate() {
            let low = 0.007 * ((i + 2 * k) % 3) as f32;
            let high = TOP - low + 0.30;
            let (size, [along, out]) = if k < 3 {
                ([long, high, KERB + low], [side * at, side * z])
            } else {
                ([KERB + low, high, long], [side * x, side * at])
            };
            let stone = slab(size, [along, high / 2.0 - 0.30, out], Coat::Stone);
            all.push(firm(stone));
        }
    }
    all
}

fn build_tree() -> Generator {
    let [x, z] = HALF;
    let mut parts = vec![boss(
        [x * 0.92, 0.060, z * 0.92],
        [5, 16],
        [0.0, EARTH - 0.012, 0.0],
        soil(),
    )];
    parts.extend(bind_walls(kerb()));
    // A post with a worn head at every corner.
    for cx in [-x, x] {
        for cz in [-z, z] {
            parts.push(firm(worn(
                [0.165, 0.58, 0.165],
                0.022,
                [cx, TOP - 0.235, cz],
                Coat::Stone,
            )));
            parts.push(boss(
                [0.066, 0.052, 0.066],
                [6, 12],
                [cx, TOP + 0.070, cz],
                Coat::PlainStone,
            ));
        }
    }
    parts.extend(spade());

    planted_earth(parts)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalogue::items::util::{
        assert_plants_clear_solids, assert_plants_stand_on_their_parent,
        assert_soil_sits_under_its_rim, nested_plants,
    };

    /// The planting stands on the earth, the earth lies under the kerb, and
    /// no stem runs through a stone - read before the stones are bound into
    /// one part, where each is still a box of its own.
    #[test]
    fn the_planting_keeps_to_its_bed() {
        let bed = planted_earth(kerb());
        let gardens = assert_plants_stand_on_their_parent(&bed, "garden_bed", 0.05);
        assert_eq!(gardens, 1, "the bed grows as one garden");
        assert_soil_sits_under_its_rim(&bed, "garden_bed", 0.02);
        assert_plants_clear_solids(&bed, "garden_bed", 0.03);
        let top = nested_plants(&bed)
            .iter()
            .flat_map(|plant| plant.points())
            .map(|point| point[1])
            .fold(0.0, f32::max);
        assert!(
            top > TOP + 0.9,
            "the hollyhocks look over the kerb, at {top}"
        );
    }
}
