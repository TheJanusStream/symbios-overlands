//! Traffic Cone - a Roadside prop. A tall sunset-orange cone with cream
//! bands and an amber lamp on its tip, and beside it the one that a truck
//! has been over.

use std::f32::consts::FRAC_PI_2;

use crate::catalogue::items::util::{
    bind, carried, cut_round, firm, id_quat, nest, quat_mul, quat_y, quat_z, slab, worn,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::coats::Coat;
use super::desert;
use super::signs::Pen;

pub struct TrafficCone;

impl CatalogueEntry for TrafficCone {
    fn slug(&self) -> &'static str {
        "traffic_cone"
    }
    fn name(&self) -> &'static str {
        "Traffic Cone"
    }
    fn description(&self) -> &'static str {
        "Tall orange cone with cream bands and an amber lamp on its tip, a flattened one lying beside it."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Prop
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Roadside]
    }
    fn prosperity_band(&self) -> ProsperityBand {
        super::ROADSIDE_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 0.5,
            min_spawn_dist: 18.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

fn build_tree() -> Generator {
    let foot = firm(worn(
        [0.46, 0.05, 0.46],
        0.05,
        [-0.08, 0.025, 0.06],
        Coat::Rubber,
    ));
    let mut parts = desert::set_down(cone(true), [-0.08, 0.05, 0.06]);
    parts.push(lamp([-0.08, 0.80, 0.06]));
    // The other one, on its side and out of round.
    let mut fallen = cone(false);
    fallen.push(slab([0.36, 0.035, 0.36], [0.0, -0.012, 0.0], Coat::Rubber));
    let lie = quat_mul(quat_y(-0.55), quat_z(-FRAC_PI_2 + 0.10));
    parts.extend(carried(fallen, [0.02, 0.17, -0.27], lie, 0.72));
    parts.push(desert::drift([0.34, 0.055, 0.20], [-0.14, 0.0, -0.06], 0.3));
    nest(foot, bind(parts))
}

/// A cone 0.78 m tall on the origin.
fn cone(upright: bool) -> Vec<Generator> {
    let r = |y: f32| 0.165 - 0.165 * y / 0.92;
    let band = |low: f32, high: f32, more: f32, coat: Coat| {
        cut_round(
            &[
                (0.0, low),
                (r(low) + more, low),
                (r(high) + more, high),
                (0.0, high),
            ],
            20,
            [0.0; 3],
            coat,
        )
    };
    let body = band(0.0, 0.78, 0.0, Coat::Sunset);
    vec![
        if upright { firm(body) } else { body },
        band(0.0, 0.035, 0.012, Coat::Sunset),
        band(0.26, 0.40, 0.004, Coat::Cream),
        band(0.52, 0.62, 0.004, Coat::Cream),
    ]
}

/// The night watchman's lamp, clipped on the tip.
fn lamp(at: [f32; 3]) -> Generator {
    let mut pen = Pen::new();
    let up = |y: f32| [0.0, y, 0.0];
    pen.rod(Coat::Iron, up(-0.03), up(0.05), 0.052, 0.0);
    pen.rod(Coat::Gold, up(0.05), up(0.13), 0.058, 0.0);
    pen.rod(Coat::Gold, up(0.13), up(0.165), 0.058, 0.55);
    for turn in [0.0_f32, FRAC_PI_2] {
        let [x, z] = [0.066 * turn.cos(), 0.066 * turn.sin()];
        pen.rod(Coat::Iron, [x, 0.03, z], [x, 0.17, z], 0.007, 0.0);
        pen.rod(Coat::Iron, [-x, 0.03, -z], [-x, 0.17, -z], 0.007, 0.0);
        pen.rod(
            Coat::Iron,
            [x, 0.17 + 0.004 * turn, z],
            [-x, 0.17 + 0.004 * turn, -z],
            0.007,
            0.0,
        );
    }
    pen.part(at, id_quat())
}
