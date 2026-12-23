//! Obelisk ring - an Alien-Monolithic secondary that leads a crest site.
//! Eight blades of black glass, 10.5 to 16 m high, stand in a ring, and one
//! great sphere has been cut out of all of them at once: their inner edges
//! are its meridians, each drawn in a hair line of light, and the tallest
//! bend in over the middle as far as the sphere does. The sphere itself is
//! empty air, eighteen metres across. A small star hangs at its exact
//! middle, two rings and four shards turning round it, over a low stand with
//! the site's sign; a ring of light lies where the sphere met the ground.
//!
//! Each blade is a sub-tree rooted on the round foot it stands in, which is
//! never turned itself, so a ruined site knocks each blade as one.

use std::f32::consts::{PI, TAU};

use crate::catalogue::items::fx::light::{Lamp, lit_at};
use crate::catalogue::items::util::{
    attach, cylinder_tapered, footing_disc, glow, id_quat, limb, nest, prim, quat_mul, quat_x,
    quat_y, quat_z, solid, steady, turning,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::cuts::{Ink, inks, mirror, satin, seam, shaft, stand, star, thread, written_pool};
use super::relic::{WHOLE, polished, ring, round, turned};
use super::{GLYPH_CYAN, fx};

/// Spacing circle the settlement keeps round the ring.
const CLEARANCE: f32 = 12.5;
/// Radius of the paved crest the ring stands on.
const PAVE_R: f32 = 11.2;
/// Top of the paving (the footing's reveal).
const GRADE: f32 = 0.15;
/// The sphere that is missing: its radius and how high its middle hangs.
const SPHERE: f32 = 9.0;
const MIDDLE: f32 = 7.6;
/// Each blade's height, from the back (+Z) round by +X; the tallest stands
/// at the back, over the star as the front of the ring sees it.
const HEIGHTS: [f32; 8] = [16.0, 12.5, 14.0, 11.0, 13.0, 10.5, 14.5, 12.0];
/// A blade's outer face, from its foot up to the sphere's middle.
const OUTER: [f32; 2] = [10.34, 10.24];
/// The most one length of a blade bends round the sphere (rad).
const BEND: f32 = 0.405;
/// The stand at the centre.
const DAIS_R: f32 = 4.5;
const DAIS_H: f32 = 0.45;

pub struct ObeliskRing;

impl CatalogueEntry for ObeliskRing {
    fn slug(&self) -> &'static str {
        "obelisk_ring"
    }
    fn name(&self) -> &'static str {
        "Obelisk Ring"
    }
    fn description(&self) -> &'static str {
        "Eight curved blades of black glass standing round a ball of empty air, one small star at its very middle."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    /// Leads a settlement of its theme as its landmark (#1783).
    fn leads(&self) -> bool {
        true
    }
    /// A ring of standing stones is raised where it is seen from below.
    fn site(&self) -> crate::catalogue::SitePreference {
        crate::catalogue::SitePreference::Crest
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::AlienMonolithic]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::MONOLITH_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: CLEARANCE,
            min_spawn_dist: 50.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// How wide a blade `h` tall is at height `y`.
fn breadth(y: f32, h: f32) -> f32 {
    0.08 + 1.25 * (1.0 - y / h).max(0.0).powf(0.6)
}

/// The lengths of a blade `h` tall: at each station how high it is, how far
/// out its inner edge and its outer face stand, and how wide it is.
fn stations(h: f32) -> Vec<[f32; 4]> {
    let turn = |y: f32| ((y - MIDDLE) / SPHERE).asin();
    // Every blade has a joint at the height of the sphere's middle, where its
    // outer face turns inward, and so shares those below it.
    let below = turn(GRADE - 0.05);
    let above = turn(h);
    let [low, high] = [-below, above].map(|arc| (arc / BEND).ceil());
    let lower = (0..low as usize).map(|k| below * (1.0 - k as f32 / low));
    let upper = (0..=high as usize).map(|k| above * k as f32 / high);
    lower
        .chain(upper)
        .map(|angle| {
            let (up, out) = angle.sin_cos();
            let y = MIDDLE + SPHERE * up;
            let near = SPHERE * out;
            let far = if y < MIDDLE {
                OUTER[0] + (OUTER[1] - OUTER[0]) * y / MIDDLE
            } else {
                near + 0.04 + 1.2 * ((h - y).max(0.0) / (h - MIDDLE)).powf(0.8)
            };
            [y, near, far, breadth(y, h)]
        })
        .collect()
}

/// The blade at `angle` round the ring (0 at +Z, a quarter turn at +X), `h`
/// tall. It is drawn with its outer face to the front, then turned.
fn blade(angle: f32, h: f32) -> Generator {
    let run = stations(h);
    let level = |[y, near, far, wide]: [f32; 4]| [0.0, y, -(near + far) * 0.5, wide, far - near];
    let mut parts: Vec<Generator> = run
        .windows(2)
        .map(|pair| shaft(level(pair[0]), level(pair[1]), 0.04, mirror()))
        .collect();
    // The line up its inner edge, three steps to a length: a limb is drawn
    // in a curve through its stations, and the edge is straight between two.
    let mut edge: Vec<[f32; 4]> = run[1..]
        .windows(2)
        .flat_map(|pair| {
            (0..3).map(move |k| {
                let along = |i: usize| pair[0][i] + (pair[1][i] - pair[0][i]) * k as f32 / 3.0;
                [0.0, along(0), 0.004 - along(1), 0.026]
            })
        })
        .collect();
    let tip = run[run.len() - 1];
    edge.push([0.0, tip[0], 0.004 - tip[1], 0.012]);
    parts.push(limb(&edge, [5, 2], glow(GLYPH_CYAN, 2.4)));
    let foot = [run[0], run[1]].map(|[y, near, ..]| [0.0, y, 0.004 - near, 0.026]);
    parts.push(limb(&foot, [5, 2], glow(GLYPH_CYAN, 2.4)));
    let mut writing = Ink::default();
    let lean = (OUTER[0] - OUTER[1]) / MIDDLE;
    let top = 6.6;
    writing.lines(
        [0.0, top, lean * top - OUTER[0]],
        [-1.0, lean],
        14,
        3.2,
        |y| (breadth(y, h) * 0.5 - 0.05).min(0.44),
    );
    parts.push(writing.dry(inks()));
    let at = [8.1 * angle.sin(), GRADE + 0.13, 8.1 * angle.cos()];
    let foot = prim(
        solid(cylinder_tapered(1.25, 0.32, 24, 0.06, satin())),
        at,
        id_quat(),
    );
    nest(foot, turned(parts, quat_y(angle + PI), [0.0; 3]))
}

/// What hangs at the sphere's middle: the star, its rings and its shards.
fn core() -> Generator {
    let at = [0.0, MIDDLE, 0.0];
    let mut parts = vec![
        ring(1.05, 0.030, WHOLE, at, seam()),
        ring(1.42, 0.026, WHOLE, at, glow(GLYPH_CYAN, 2.4)),
    ];
    parts[0].transform.rotation = quat_x(1.15);
    parts[1].transform.rotation = quat_mul(quat_y(0.8), quat_z(-0.75));
    for k in 0..4 {
        let [x, _, z] = round(2.45, k as f32 / 4.0 + 0.125, 0.0);
        let shard = [(-0.95, 0.01), (0.10, 0.19), (0.95, 0.01)]
            .map(|(up, thick)| [x, MIDDLE + up, z, thick]);
        parts.push(limb(&shard, [4, 2], polished()));
    }
    // Its light hangs lower than the star itself, to reach the ground.
    let star = lit_at(star(0.42, at), Lamp::Bulb { over: 4.5 }, [0.0, 4.9, 0.0]);
    turning(star, [0.0, 1.0, 0.0], steady(8.0), parts)
}

fn build_tree() -> Generator {
    // The footing is the paved crest itself, the whole ring standing on it.
    let mut root = footing_disc(PAVE_R, CLEARANCE);
    root.audio = fx::monolith_hum();
    let mut dais = stand(DAIS_R, DAIS_H, satin());
    dais.transform.translation.0[1] = GRADE - 0.03;
    let top = GRADE - 0.03 + DAIS_H;
    let mut lit = written_pool(2.9, 0.014, [0.0, top + 0.03, 0.0]);
    lit.push(thread(
        DAIS_R * 0.9 + 0.005,
        0.022,
        48,
        [0.0, GRADE + 0.24, 0.0],
    ));
    attach(&mut root, nest(dais, lit));
    attach(&mut root, core());
    let ground = (SPHERE * SPHERE - (MIDDLE - GRADE) * (MIDDLE - GRADE)).sqrt();
    attach(
        &mut root,
        thread(ground, 0.03, 96, [0.0, GRADE + 0.004, 0.0]),
    );
    for (k, &h) in HEIGHTS.iter().enumerate() {
        let angle = k as f32 * TAU / HEIGHTS.len() as f32;
        attach(&mut root, blade(angle, h));
    }
    attach(&mut root, fx::energy_motes([0.0, 1.0, 0.0], 0x0B1C_0B15));
    root
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalogue::items::util::has_emissive;

    #[test]
    fn keeps_its_light() {
        assert!(has_emissive(&ObeliskRing.build("")));
    }

    /// The sphere is cut from every blade alike, up to its own height.
    #[test]
    fn every_blade_stands_on_the_sphere() {
        for h in HEIGHTS {
            let run = stations(h);
            for [y, near, far, _] in &run {
                let out = near.hypot(y - MIDDLE);
                assert!((out - SPHERE).abs() < 1e-3 && far > near);
            }
            assert!((run[run.len() - 1][0] - h).abs() < 1e-3);
        }
    }

    #[test]
    fn the_record_stays_light() {
        let bytes = serde_json::to_vec(&ObeliskRing.build("")).unwrap().len();
        eprintln!("obelisk_ring record: {bytes} B");
        assert!(bytes < 60_000, "{bytes} B");
    }
}
