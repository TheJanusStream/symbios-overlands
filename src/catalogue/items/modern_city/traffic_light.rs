//! The traffic light (#972), the kit's lit hero: a fluted post in the
//! bronzes' green with a scrolled arm over the crossing, and on it a yellow
//! signal that shows its three lights both ways under their hoods. A gilded
//! runner with wings at the shoulders stands on the post, as they did on the
//! avenues of 1931, and a small signal at eye height tells who is on foot.
//!
//! It hums with the low rush of traffic, and its lit lens is what a ruined
//! world puts out.

use std::f32::consts::FRAC_PI_2;

use crate::catalogue::items::util::{
    assemble, blade, boss, carried, cut_round, disc, firm, glow, hoop, id_quat, limb, planted,
    quat_y, slab, tipped, upright, worn,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::{Generator, SovereignMaterialSettings};
use crate::seeded_defaults::ThemeArchetype;

use super::coats::Coat;
use super::{SIGNAL_GREEN, fx};

/// Where the signal hangs over the road.
const HEAD: [f32; 3] = [2.4, 4.15, 0.0];
/// The top of the post.
const TOP: f32 = 4.75;

pub struct TrafficLight;

impl CatalogueEntry for TrafficLight {
    fn slug(&self) -> &'static str {
        "traffic_light"
    }
    fn name(&self) -> &'static str {
        "Traffic Light"
    }
    fn description(&self) -> &'static str {
        "Yellow signal on a scrolled arm of green bronze, a winged gilded runner on top of its post."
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
            clearance: 1.0,
            min_spawn_dist: 20.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        const TURNED: [(f32, f32); 11] = [
            (0.27, 0.0),
            (0.27, 0.22),
            (0.20, 0.34),
            (0.17, 0.80),
            (0.21, 0.90),
            (0.13, 1.02),
            (0.085, 4.30),
            (0.13, 4.42),
            (0.10, 4.52),
            (0.16, TOP),
            (0.0, TOP),
        ];
        let mut parts = vec![
            firm(cut_round(&TURNED, 16, [0.0; 3], Coat::Bronze)),
            hoop([0.205, 0.022], [6, 16], [0.0, 0.90, 0.0], Coat::Gilt),
            hoop([0.135, 0.018], [6, 14], [0.0, 4.42, 0.0], Coat::Gilt),
        ];
        parts.extend(arm());
        parts.extend(signal(HEAD));
        parts.extend(walker_signal([0.0, 2.35, 0.0]));
        parts.extend(runner([0.0, TOP + 0.02, 0.0]));
        assemble(parts)
    }
}

/// The arm: a limb that rises from the post and sinks to the signal, a
/// scroll under it.
fn arm() -> Vec<Generator> {
    let [x, y, _] = HEAD;
    vec![
        firm(limb(
            &[
                [0.0, 4.05, 0.0, 0.060],
                [0.55, 4.62, 0.0, 0.056],
                [1.35, 4.98, 0.0, 0.050],
                [2.05, 5.02, 0.0, 0.044],
                [x, y + 0.62, 0.0, 0.040],
            ],
            [8, 4],
            Coat::Bronze,
        )),
        limb(
            &[
                [0.05, 3.45, 0.0, 0.034],
                [0.62, 3.80, 0.0, 0.032],
                [0.98, 4.28, 0.0, 0.030],
                [0.84, 4.64, 0.0, 0.028],
                [0.58, 4.52, 0.0, 0.026],
                [0.64, 4.28, 0.0, 0.022],
                [0.78, 4.34, 0.0, 0.020],
            ],
            [6, 3],
            Coat::Bronze,
        ),
        boss([0.07; 3], [8, 12], [0.77, 4.35, 0.0], Coat::Gilt),
        boss([0.07; 3], [8, 12], [2.12, 5.09, 0.0], Coat::Gilt),
    ]
}

/// The signal: three lights a side, the lowest lit, each under its hood.
fn signal([x, y, z]: [f32; 3]) -> Vec<Generator> {
    let mut case = firm(worn([0.44, 1.24, 0.36], 0.08, [x, y, z], Coat::Taxi));
    case.audio = fx::traffic_hum();
    let mut parts = vec![
        case,
        worn([0.52, 0.09, 0.44], 0.08, [x, y + 0.65, z], Coat::Bronze),
        worn([0.52, 0.09, 0.44], 0.08, [x, y - 0.65, z], Coat::Bronze),
    ];
    let lenses: [(f32, SovereignMaterialSettings); 3] = [
        (0.40, Coat::Red.into()),
        (0.0, Coat::Brass.into()),
        (-0.40, glow(SIGNAL_GREEN, 1.8)),
    ];
    for side in [-1.0f32, 1.0] {
        for (up, lens) in &lenses {
            let at = [x, y + up, z + side * 0.18];
            parts.push(boss([0.135, 0.135, 0.07], [6, 16], at, lens.clone()));
            parts.push(tipped(
                hoop([0.145, 0.022], [5, 16], at, Coat::Black),
                upright(),
            ));
            // The hood: a tongue bent over the lens.
            for (dx, dy, wide, tall) in [
                (0.0, 0.155, 0.30, 0.03),
                (-0.155, 0.07, 0.03, 0.19),
                (0.155, 0.07, 0.03, 0.19),
            ] {
                parts.push(slab(
                    [wide, tall, 0.20],
                    [x + dx, y + up + dy, z + side * 0.27],
                    Coat::Black,
                ));
            }
        }
    }
    parts
}

/// The signal for who is on foot, on the post's front: one lit hand's
/// breadth of green over one dark.
fn walker_signal([x, y, z]: [f32; 3]) -> Vec<Generator> {
    let face = z - 0.30;
    vec![
        firm(worn([0.30, 0.62, 0.24], 0.05, [x, y, z - 0.20], Coat::Taxi)),
        worn(
            [0.36, 0.06, 0.32],
            0.05,
            [x, y + 0.33, z - 0.21],
            Coat::Bronze,
        ),
        disc(0.10, 0.06, 16, [x, y + 0.14, face - 0.02], Coat::Red),
        disc(
            0.10,
            0.06,
            16,
            [x, y - 0.14, face - 0.02],
            glow(SIGNAL_GREEN, 1.6),
        ),
    ]
}

/// The runner: one foot on the ball, an arm up, wings at the shoulders.
fn runner(at: [f32; 3]) -> Vec<Generator> {
    let gilt = Coat::Gilt;
    let wing = |turn: f32| {
        let run = [[0.0, 0.0, 0.030], [0.14, 0.12, 0.034], [0.26, 0.30, 0.012]];
        planted(
            blade(turn, &run, 0.35, [6, 3], gilt.into()),
            [0.0, 0.62, 0.0],
            id_quat(),
        )
    };
    let mut parts = vec![
        boss([0.11; 3], [8, 14], [0.0, 0.09, 0.0], gilt),
        // The standing leg, the trunk, the raised arm.
        limb(
            &[
                [0.0, 0.18, 0.0, 0.026],
                [0.02, 0.36, 0.0, 0.040],
                [0.0, 0.50, 0.0, 0.056],
                [0.03, 0.64, 0.0, 0.066],
                [0.05, 0.74, 0.0, 0.030],
            ],
            [8, 3],
            gilt,
        ),
        // The leg that kicks back.
        limb(
            &[
                [0.0, 0.48, 0.0, 0.044],
                [-0.10, 0.38, 0.0, 0.034],
                [-0.24, 0.42, 0.0, 0.022],
            ],
            [8, 3],
            gilt,
        ),
        limb(
            &[
                [0.03, 0.68, 0.0, 0.030],
                [0.14, 0.76, 0.0, 0.024],
                [0.20, 0.92, 0.0, 0.018],
            ],
            [6, 3],
            gilt,
        ),
        boss([0.055, 0.060, 0.055], [8, 12], [0.065, 0.80, 0.0], gilt),
    ];
    parts.push(wing(FRAC_PI_2 + 0.9));
    parts.push(wing(-FRAC_PI_2 - 0.9));
    carried(parts, at, quat_y(0.0), 1.25)
}
