//! Lantern - a glass lamp hung from a bronze crook on a turned post, with a
//! stone foot (#972). An escalation-Calm scatter prop: a lamp that nobody
//! has broken.
//!
//! The post stands on the piece's own axis, so along a street it is the
//! post one walks into. The crook leans to the -Z render front and hangs
//! the lamp there, clear of the post: that hook is what tells this lamp from
//! any theme's own at fifteen metres. A moth sits on the glass.

use crate::catalogue::items::fx::light::{Lamp, lit};
use crate::catalogue::items::util::{
    assemble, boss, cut_round, firm, hoop, limb, thrown, tipped, turns, upright,
};
use crate::catalogue::{CatalogueEntry, Footprint, Lining, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::{EscalationBand, EscalationTier, ThemeArchetype};

use super::coats::Coat;
use super::craft::{bud, curl};
use super::life;

/// Where the lamp hangs, before the post, and the height of its glass.
const HANG_Z: f32 = -0.470;
const GLASS_Y: f32 = 2.402;

pub struct Lantern;

impl CatalogueEntry for Lantern {
    fn slug(&self) -> &'static str {
        "lantern"
    }
    fn name(&self) -> &'static str {
        "Lantern"
    }
    fn description(&self) -> &'static str {
        "Glass lamp on a bronze crook over a stone foot. A moth has found it."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Prop
    }
    fn lines_paths(&self) -> Option<Lining> {
        Some(Lining::Post {
            stride: 16.0,
            face: 0.0,
        })
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        super::all_themes()
    }
    fn escalation_band(&self) -> EscalationBand {
        EscalationBand::only(EscalationTier::Calm)
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 0.9,
            min_spawn_dist: 20.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The crook and the smaller scroll within it, in the plane of the post.
fn crook() -> Vec<Generator> {
    let bar = |path: Vec<[f32; 2]>, thick: [f32; 2]| {
        let last = (path.len() - 1) as f32;
        let stations: Vec<[f32; 4]> = path
            .iter()
            .enumerate()
            .map(|(i, [z, y])| {
                let t = i as f32 / last;
                [0.0, *y, *z, thick[0] + (thick[1] - thick[0]) * t]
            })
            .collect();
        limb(&stations, [6, 2], Coat::Patina)
    };
    let mut hook = vec![[0.0, 2.40], [0.0, 2.62]];
    hook.extend(curl([-0.205, 2.84], [0.205, 0.215], [0.0, 3.10], 7));
    hook.extend([
        [-0.425, 2.735],
        [-0.470, 2.690],
        [-0.515, 2.710],
        [-0.510, 2.755],
        [-0.480, 2.755],
    ]);
    let mut inner = vec![[0.0, 2.52], [-0.045, 2.635]];
    inner.extend(curl([-0.170, 2.835], [0.150, 0.030], [-1.15, -7.2], 11));
    vec![bar(hook, [0.026, 0.013]), bar(inner, [0.014, 0.010])]
}

/// The lamp, hanging: cap, glass, four ribs and the drop below.
fn lamp() -> Vec<Generator> {
    let foot = |y: f32| [0.0, y, HANG_Z];
    let glass = thrown(
        &[
            (0.0, 0.0),
            (0.058, 0.0),
            (0.104, 0.14),
            (0.088, 0.25),
            (0.0, 0.25),
        ],
        10,
        foot(GLASS_Y - 0.125),
        Coat::Lamp,
    );
    let mut parts = vec![
        lit(glass, Lamp::Bulb { over: GLASS_Y }),
        cut_round(
            &[
                (0.0, 0.0),
                (0.115, 0.0),
                (0.142, 0.006),
                (0.128, 0.028),
                (0.074, 0.062),
                (0.046, 0.105),
                (0.052, 0.120),
                (0.030, 0.145),
                (0.0, 0.150),
            ],
            14,
            foot(GLASS_Y + 0.115),
            Coat::Patina,
        ),
        cut_round(
            &[
                (0.0, 0.0),
                (0.016, 0.006),
                (0.024, 0.030),
                (0.014, 0.048),
                (0.050, 0.070),
                (0.074, 0.092),
                (0.060, 0.104),
                (0.0, 0.104),
            ],
            12,
            foot(GLASS_Y - 0.220),
            Coat::Patina,
        ),
        tipped(
            hoop([0.026, 0.010], [5, 10], foot(GLASS_Y + 0.284), Coat::Patina),
            upright(),
        ),
    ];
    for (_, turn) in turns(4) {
        let (s, c) = (turn + 0.785).sin_cos();
        let rib = [
            (0.074, -0.125),
            (0.106, -0.03),
            (0.112, 0.05),
            (0.100, 0.125),
        ]
        .map(|(r, y)| [r * c, GLASS_Y + y, HANG_Z + r * s, 0.010]);
        parts.push(limb(&rib, [4, 2], Coat::Patina));
    }
    parts
}

fn build_tree() -> Generator {
    let foot = cut_round(
        &[
            (0.0, -0.30),
            (0.215, -0.30),
            (0.215, 0.10),
            (0.195, 0.125),
            (0.170, 0.130),
            (0.150, 0.170),
            (0.158, 0.205),
            (0.145, 0.235),
            (0.0, 0.235),
        ],
        16,
        [0.0; 3],
        Coat::Stone,
    );
    // The shaft with its base, its knop at a hand's height, and its collar.
    let post = cut_round(
        &[
            (0.0, 0.225),
            (0.098, 0.225),
            (0.104, 0.250),
            (0.074, 0.285),
            (0.055, 0.350),
            (0.047, 0.480),
            (0.039, 1.020),
            (0.055, 1.045),
            (0.062, 1.075),
            (0.055, 1.105),
            (0.036, 1.130),
            (0.026, 2.260),
            (0.042, 2.285),
            (0.047, 2.310),
            (0.036, 2.345),
            (0.0, 2.420),
        ],
        12,
        [0.0; 3],
        Coat::Patina,
    );
    let mut parts = vec![firm(foot), firm(post)];
    parts.extend(crook());
    parts.push(bud([0.0, 3.030, -0.205], 0.135, Coat::Patina));
    parts.push(boss([0.032; 3], [6, 8], [0.0, 2.60, -0.018], Coat::Patina));
    parts.extend(lamp());
    parts.extend(life::moth(
        [-0.030, GLASS_Y + 0.02, HANG_Z - 0.106],
        0.28,
        0.105,
    ));
    assemble(parts)
}
