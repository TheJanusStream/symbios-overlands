//! Levitating platform - an Alien-Monolithic secondary that leads a site. A
//! low stand with a bowl cut in it, a piece of a perfect sphere; the lens
//! that came out of the bowl hangs over it flat side up, in register, light
//! between the two. Steps of glass that nothing holds lead up to it and on
//! past it, narrower each time, to nowhere. The site's sign lies across the
//! lens, four claws reach over its rim without touching it. Every light on
//! it is trim the ruin pass can darken.
//!
//! The lens and its steps stay still, so they are solid: a visitor can climb
//! as far as the steps go.

use crate::catalogue::items::fx::light::{Lamp, lit_at};
use crate::catalogue::items::util::{
    attach, footing_disc, glow, id_quat, lathe, nest, prim, solid,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::cuts::{Ink, inks, mirror, satin, seam, shaft, thread, written_pool};
use super::relic::{WHOLE, claw, polished, ring};
use super::{ENERGY_BLUE, GLYPH_CYAN, fx};

pub struct LevitatingPlatform;

impl CatalogueEntry for LevitatingPlatform {
    fn slug(&self) -> &'static str {
        "levitating_platform"
    }
    fn name(&self) -> &'static str {
        "Levitating Platform"
    }
    fn description(&self) -> &'static str {
        "A lens of black glass hanging over the bowl it was cut from, hovering steps up to it and on into the air."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    /// Leads a settlement of its theme as its landmark (#1783).
    fn leads(&self) -> bool {
        true
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::AlienMonolithic]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::MONOLITH_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 6.0,
            min_spawn_dist: 36.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The sphere the lens and its bowl are cut from, and the lens's rim.
const SPHERE: f32 = 5.2;
const LENS: f32 = 3.0;
/// The lowest points of the bowl and of the lens over the ground, and the
/// lens's flat top.
const BOWL_Y: f32 = 0.12;
const LENS_Y: f32 = 1.02;
const TOP: f32 = 2.20;
/// The foot of the stand.
const STAND: f32 = 4.35;
/// A step's rise and how far it goes forward, and how thick it is.
const RISE: f32 = 0.44;
const GO: f32 = 0.79;
const THICK: f32 = 0.17;

/// A claw of the stand: how far out, how high and how thick.
const CLAW: [(f32, f32, f32); 5] = [
    (3.62, 0.85, 0.24),
    (4.02, 1.45, 0.21),
    (4.08, 2.05, 0.155),
    (3.82, 2.62, 0.090),
    (3.38, 3.02, 0.018),
];

/// How high the sphere lies over its own lowest point, `out` from its axis.
fn rise(out: f32) -> f32 {
    SPHERE - (SPHERE * SPHERE - out * out).sqrt()
}

/// The sphere's outline from the axis out to `rim`, its lowest point at `y`.
fn arc(rim: f32, y: f32) -> impl DoubleEndedIterator<Item = (f32, f32)> {
    const RINGS: usize = 8;
    (0..=RINGS).map(move |k| {
        let out = rim * k as f32 / RINGS as f32;
        (out, y + rise(out))
    })
}

/// The stand with the bowl in it.
fn bowl() -> Generator {
    let rim = LENS + 0.04;
    let lip = BOWL_Y + rise(rim);
    let mut outline = vec![
        (0.0, 0.0),
        (STAND, 0.0),
        (STAND, 0.10),
        (STAND - 0.08, 0.17),
        (STAND - 0.42, 0.22),
        (rim + 0.42, lip - 0.10),
        (rim + 0.34, lip),
        (rim, lip),
    ];
    outline.extend(arc(rim, BOWL_Y).rev().skip(1));
    prim(
        solid(lathe(&outline, 48, false, satin())),
        [0.0; 3],
        id_quat(),
    )
}

/// The step whose top stands at `top`, `z` along the flight, `wide` across.
fn step(top: f32, z: f32, wide: f32) -> Generator {
    let deep = GO - 0.05;
    shaft(
        [0.0, top - THICK, z, wide - 0.12, deep - 0.08],
        [0.0, top, z, wide, deep],
        0.05,
        polished(),
    )
}

fn build_tree() -> Generator {
    let lip = BOWL_Y + rise(LENS);
    let mut parts = vec![
        thread(STAND - 0.40, 0.022, 48, [0.0, 0.235, 0.0]),
        ring(
            LENS - 0.35,
            0.024,
            WHOLE,
            [0.0, BOWL_Y + rise(LENS - 0.35), 0.0],
            seam(),
        ),
        ring(
            LENS + 0.20,
            0.018,
            WHOLE,
            [0.0, lip + 0.018, 0.0],
            glow(GLYPH_CYAN, 2.2),
        ),
    ];
    for k in 0..4 {
        let turn = k as f32 / 4.0 + 0.125;
        parts.push(claw(turn, &CLAW, 8, polished()));
        let vein: Vec<(f32, f32, f32)> = CLAW[1..4]
            .iter()
            .map(|&(out, y, thick)| (out - thick * 0.93, y, 0.018))
            .collect();
        parts.push(claw(turn, &vein, 6, glow(GLYPH_CYAN, 2.4)));
    }
    parts.push(lit_at(
        ring(
            1.1,
            0.03,
            WHOLE,
            [0.0, BOWL_Y + rise(1.1), 0.0],
            glow(ENERGY_BLUE, 2.4),
        ),
        Lamp::Bulb { over: 1.5 },
        [0.0, 0.95, 0.0],
    ));
    // The lens: its dome, and its flat top with the sign on it.
    let edge = LENS_Y + rise(LENS);
    let dome: Vec<(f32, f32)> = arc(LENS, 0.0).collect();
    let mut lens = vec![prim(
        solid(lathe(
            &[
                (0.0, edge - 0.06),
                (LENS - 0.05, edge - 0.02),
                (LENS + 0.02, edge + 0.02),
                (LENS + 0.02, TOP - 0.05),
                (LENS - 0.04, TOP),
                (0.0, TOP),
            ],
            64,
            false,
            mirror(),
        )),
        [0.0; 3],
        id_quat(),
    )];
    lens.push(prim(
        lathe(&dome, 48, true, polished()),
        [0.0, LENS_Y, 0.0],
        id_quat(),
    ));
    lens.push(thread(
        LENS + 0.012,
        0.016,
        64,
        [0.0, (edge + TOP) * 0.5 + 0.01, 0.0],
    ));
    lens.extend(written_pool(2.30, 0.016, [0.0, TOP + 0.028, 0.0]));
    let hub = lens.remove(0);
    parts.push(nest(hub, lens));
    // The flight up to the lens, and the flight that goes on from it.
    let mut light = Ink::default();
    let mut flight = Vec::new();
    for k in 0..11 {
        let on = k as f32;
        let (top, z, wide) = if k < 4 {
            (RISE * (on + 1.0), -LENS - GO * (3.5 - on), 2.0)
        } else {
            (
                TOP + RISE * (on - 3.0),
                0.55 + GO * (on - 4.0),
                1.90 - 0.15 * (on - 4.0),
            )
        };
        flight.push(step(top, z, wide));
        light.stroke(
            [0.0, top - THICK * 0.55, z - GO * 0.5 + 0.035],
            [wide - 0.30, 0.022, 0.03],
        );
    }
    let first = flight.remove(0);
    flight.push(light.dry(inks()));
    parts.push(nest(first, flight));
    let mut root = nest(bowl(), parts);
    root.audio = fx::monolith_hum();
    attach(&mut root, footing_disc(STAND, 6.0));
    attach(&mut root, fx::energy_motes([0.0, 1.2, 0.0], 0x0A30_9012));
    root
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every step is one a visitor can jump, all the way up.
    #[test]
    fn the_steps_can_be_climbed() {
        const { assert!(RISE <= 0.45 && GO - 0.05 >= 0.3) };
        assert!((TOP - 4.0 * RISE - RISE).abs() < 1e-3);
    }

    /// The lens hangs in register over its bowl: one gap all the way.
    #[test]
    fn the_lens_keeps_its_gap() {
        const { assert!(LENS_Y - BOWL_Y > 0.6) };
        let claw = CLAW.map(|(out, _, thick)| out - thick);
        assert!(claw.iter().all(|inner| *inner > LENS + 0.1));
    }
}
