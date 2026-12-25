//! Burning wreck - a Post-Apocalypse prop: the old city's saloon again, but
//! this one is on fire. Broad flames stand out of its windows and roof and from
//! under its open bonnet, and the smoke of its oil and its tyres goes up
//! black: seen from far off, and lit from below at night.
//!
//! Placed by hand alone ([`CatalogueEntry::seeds_worlds`]): this is a wreck
//! that has just happened, which is for a story to say and not for every
//! street of the theme.

use std::f32::consts::FRAC_PI_2;

use crate::catalogue::items::fx::fire::{Blaze, Fire};
use crate::catalogue::items::fx::light::Lamp;
use crate::catalogue::items::util::{
    attach, cushion, drum, firm, id_quat, jitter, nest, plus, quat_mul, quat_x, quat_z,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::bodies::{Bonnet, Saloon, TYRE, WHEEL};
use super::coats::{Coat, Hue};
use super::fx;
use super::salvage::{bound, hub_cap, rim, rubble, tyre};

pub struct BurningWreck;

impl CatalogueEntry for BurningWreck {
    fn slug(&self) -> &'static str {
        "burning_wreck"
    }
    fn name(&self) -> &'static str {
        "Burning Wreck"
    }
    fn description(&self) -> &'static str {
        "Burnt-out saloon still on fire, broad flames in its cabin and engine and thick black smoke over it."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Prop
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::PostApoc]
    }
    fn seeds_worlds(&self) -> bool {
        false
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::POSTAPOC_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 2.6,
            min_spawn_dist: 20.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// Its paint has gone to rust, its glass out of the windows, and one front
/// wheel off down the road.
const CAR: Saloon = Saloon {
    paint: Hue::Rust,
    roof: Hue::Rust,
    bonnet: Bonnet::Up,
    glass: false,
    wheels: [false, true, true, true],
    doors: [None, None],
};

/// Where it burns: what is left of the seats, and the engine.
const SEATS: [f32; 3] = [-0.22, 0.95, 0.0];
const ENGINE: [f32; 3] = [1.08, 0.90, 0.0];

fn build_tree() -> Generator {
    let mut parts = CAR.parts();
    let body = parts.remove(0);
    for (at, half) in [(SEATS, [0.80, 0.07, 0.50]), (ENGINE, [0.52, 0.06, 0.44])] {
        parts.push(cushion(
            half,
            [0.4, 0.5],
            [6, 24],
            plus(at, [0.0, -0.05, 0.0]),
            Coat::Ember,
        ));
        // Black bones of springs and hoses lie in the coals.
        for i in 0..5 {
            let along = (i as f32 - 2.0) * half[0] * 0.36;
            parts.push(drum(
                0.075 + 0.025 * jitter(i, 5),
                0.07,
                9,
                plus(at, [along, 0.0, half[2] * 0.5 * jitter(i, 8)]),
                Coat::Dark,
            ));
        }
    }

    // The bare corner stands on its brake drum and a block.
    let [x, z] = [WHEEL[0], -WHEEL[1] - 0.03];
    parts.push(drum(0.15, 0.24, 14, [x, 0.10, z], Coat::Broken));
    // The wheel that came off, burst and lying where it stopped.
    let [r, w] = TYRE;
    let lost = [1.70, 0.5 * w - 0.01, -1.42];
    parts.push(firm(tyre(r, w, lost, id_quat(), Coat::Rubber)));
    parts.extend(rim(
        r,
        plus(lost, [0.0, 0.05, 0.0]),
        quat_x(-FRAC_PI_2),
        Coat::Iron,
    ));
    parts.push(hub_cap(
        0.14,
        [0.40, 0.12, -1.02],
        quat_mul(quat_z(0.1), quat_x(-1.15)),
    ));
    parts.extend(rubble([-1.1, 0.0, 1.15], [0.55, 0.25], 0.13, 7, 5));
    parts.extend(rubble([1.75, 0.0, 0.70], [0.25, 0.40], 0.11, 6, 2));

    let mut car = nest(body, bound(parts));
    attach(
        &mut car,
        Fire::of(Blaze::Wreck, 1.9)
            .on(0.62)
            // What stands round it is lit from over the sills, 2.5 m off.
            .lit(Lamp::Fire { over: 2.5 })
            .crackling(fx::fire_crackle())
            .at(SEATS, 0x0B1A_2E01),
    );
    attach(
        &mut car,
        Fire::of(Blaze::Campfire, 0.95)
            .on(0.30)
            .smoky(0.35)
            .at(ENGINE, 0x0B1A_2E02),
    );
    car
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pds::{FireBookName, GeneratorKind};

    /// It burns, and its smoke is thick and black.
    #[test]
    fn the_wreck_burns_and_smokes_black() {
        let tree = build_tree();
        let mut nodes = vec![&tree];
        let (mut flames, mut thickest) = (0, 0.0_f32);
        while let Some(node) = nodes.pop() {
            if let GeneratorKind::ParticleSystem(params) = &node.kind
                && let Some(look) = &params.fire
            {
                flames += u32::from(look.book.stands());
                if look.book == FireBookName::Smoke {
                    thickest = thickest.max(params.start_color.0[3]);
                    assert!(params.start_color.0[0] < 0.2, "black smoke");
                }
            }
            nodes.extend(&node.children);
        }
        assert_eq!(flames, 2, "in the cabin and the engine");
        assert!(thickest > 0.4, "{thickest}");
    }
}
