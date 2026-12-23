//! The bin of the back street (#972): a slim container in the bronzes'
//! green, wider at its rim than at its foot, ribbed and on four wheels. One
//! lid is thrown back over what the day left - a lamp shade, a rolled plan,
//! a sack - and a cat sits on the other.

use std::f32::consts::{FRAC_PI_2, PI};

use crate::catalogue::items::util::{
    assemble, boss, carried, cone, cut_round, drum, firm, limb, prim, quat_mul, quat_x, quat_y,
    quat_z, slab, strut, tipped, worn,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::{Fp2, Generator};
use crate::seeded_defaults::ThemeArchetype;

use super::coats::Coat;
use super::ornament::cat;

/// The rim: half its width and depth, and its height.
const RIM: [f32; 2] = [0.92, 0.56];
const HIGH: f32 = 1.16;

pub struct Dumpster;

impl CatalogueEntry for Dumpster {
    fn slug(&self) -> &'static str {
        "dumpster"
    }
    fn name(&self) -> &'static str {
        "Dumpster"
    }
    fn description(&self) -> &'static str {
        "Green bin on wheels, one lid thrown back over a lampshade and a rolled plan, a cat on the other."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Prop
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::ModernCity]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::CITY_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 1.2,
            min_spawn_dist: 20.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        let [wide, deep] = RIM;
        let mut parts = vec![
            // The rim, its yellow line, the dark inside.
            firm(worn(
                [2.0 * wide + 0.10, 0.09, 2.0 * deep + 0.10],
                0.05,
                [0.0, HIGH, 0.0],
                Coat::Bronze,
            )),
            body(),
            slab(
                [0.86, 0.02, 2.0 * deep - 0.06],
                [0.46, HIGH + 0.045, 0.0],
                Coat::Dark,
            ),
            worn(
                [2.0 * wide - 0.02, 0.07, 2.0 * deep - 0.02],
                0.04,
                [0.0, HIGH - 0.17, 0.0],
                Coat::Taxi,
            ),
            // The lid that is shut, and the one thrown back.
            firm(worn(
                [0.94, 0.07, 1.22],
                0.05,
                [-0.47, HIGH + 0.08, 0.0],
                Coat::Green,
            )),
            tipped(
                worn([0.92, 0.06, 1.16], 0.05, [0.47, 1.78, 0.80], Coat::Green),
                quat_x(-1.25),
            ),
            tipped(
                drum(0.035, 1.9, 8, [0.0, HIGH + 0.08, 0.62], Coat::Iron),
                quat_z(FRAC_PI_2),
            ),
            // Its two handles.
            strut(
                [-0.80, 0.86, -0.60],
                [0.80, 0.86, -0.60],
                0.028,
                8,
                Coat::Steel.into(),
            ),
        ];
        for x in [-0.80, 0.80] {
            parts.push(slab([0.05, 0.08, 0.16], [x, 0.86, -0.54], Coat::Steel));
        }
        for x in [-0.62, -0.21, 0.21, 0.62] {
            for (z, lean) in [(-0.50, 0.075), (0.50, -0.075)] {
                parts.push(tipped(
                    slab([0.07, 0.66, 0.05], [x, 0.62, z], Coat::Bronze),
                    quat_x(-lean),
                ));
            }
        }
        for x in [-0.62, 0.62] {
            for z in [-0.34, 0.34] {
                parts.push(tipped(
                    drum(0.12, 0.08, 14, [x, 0.12, z], Coat::Rubber),
                    quat_z(FRAC_PI_2),
                ));
                parts.push(slab([0.05, 0.16, 0.14], [x + 0.06, 0.20, z], Coat::Steel));
            }
        }
        parts.extend(contents());
        parts.extend(cat([-0.50, HIGH + 0.115, -0.10], 0.35, Coat::Taxi));
        assemble(parts)
    }
}

/// The container: a box that widens as it rises.
fn body() -> Generator {
    let [wide, deep] = RIM;
    let mut tub = firm(slab(
        [2.0 * wide, 0.94, 2.0 * deep],
        [0.0, 0.70, 0.0],
        Coat::Bronze,
    ));
    if let Some(shape) = tub.kind.torture_mut() {
        shape.taper = Fp2([0.12, 0.16]);
    }
    tipped(tub, quat_x(PI))
}

/// What the day left in it.
fn contents() -> Vec<Generator> {
    let mut parts = vec![
        boss(
            [0.28, 0.20, 0.32],
            [8, 12],
            [0.30, HIGH + 0.05, 0.12],
            Coat::Black,
        ),
        limb(
            &[
                [0.24, HIGH + 0.20, 0.10, 0.05],
                [0.22, HIGH + 0.31, 0.08, 0.035],
                [0.27, HIGH + 0.37, 0.05, 0.05],
            ],
            [7, 2],
            Coat::Black,
        ),
        // A rolled plan that stands out over the rim.
        strut(
            [0.62, HIGH - 0.1, 0.22],
            [0.86, HIGH + 0.62, 0.02],
            0.045,
            10,
            Coat::Cream.into(),
        ),
    ];
    let shade = vec![
        cut_round(
            &[(0.24, 0.0), (0.12, 0.26), (0.10, 0.26), (0.22, 0.0)],
            16,
            [0.0; 3],
            Coat::Red,
        ),
        prim(
            cone(0.02, 0.3, 6, Coat::Brass.into()),
            [0.0, 0.12, 0.0],
            quat_x(0.0),
        ),
    ];
    parts.extend(carried(
        shade,
        [0.62, HIGH + 0.06, -0.24],
        quat_mul(quat_y(0.4), quat_z(-0.35)),
        1.0,
    ));
    parts
}
