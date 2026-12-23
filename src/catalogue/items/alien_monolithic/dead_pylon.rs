//! Dead pylon - an Alien-Monolithic *poor* secondary: the
//! [`light_pylon`](super::light_pylon) after its fall. One half of the needle
//! still stands to the middle of its eye, curving round nothing; the other
//! has snapped off low and lies across the ground like a bow.
//! A tip stands in the dust where it fell, and the star has rolled under the
//! bow, a cold grey ball with its ring over it.
//! Nothing on it glows.

use crate::catalogue::items::util::{
    attach, bind, footing_disc, id_quat, nest, prim, quat_mul, quat_x, quat_y, quat_z, solid,
    sphere, superellipsoid, wedge,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::cuts::{Ink, dull, faded, shaft};
use super::light_pylon::{HALF, foot, half};
use super::relic::{WHOLE, dead_glass, plain, ring, turned};

pub struct DeadPylon;

impl CatalogueEntry for DeadPylon {
    fn slug(&self) -> &'static str {
        "dead_pylon"
    }
    fn name(&self) -> &'static str {
        "Dead Pylon"
    }
    fn description(&self) -> &'static str {
        "A split needle snapped in two: one half still curves round an eye that is gone, the other lies across the dust."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::AlienMonolithic]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::MONOLITH_POOR
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 4.0,
            min_spawn_dist: 26.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The dust of the fall.
const DUST: [f32; 3] = [0.27, 0.265, 0.29];

/// A half of the needle, broken off `tall` metres up along a slant `rise`
/// high, standing on the origin.
fn stub(side: f32, tall: f32, rise: f32) -> Vec<Generator> {
    let level = |[y, near, far, deep]: [f32; 4]| {
        let up = y - HALF[0][0];
        [side * (near + far) * 0.5, up, 0.0, far - near, deep]
    };
    let whole = HALF.partition_point(|station| station[0] - HALF[0][0] < tall);
    let [low, high] = [HALF[whole - 1], HALF[whole]];
    let t = (tall + HALF[0][0] - low[0]) / (high[0] - low[0]);
    let end = [0, 1, 2, 3].map(|k| low[k] + (high[k] - low[k]) * t);
    let mut stations = HALF[..whole].to_vec();
    stations.push(end);
    let [x, y, z, wide, deep] = level(end);
    let turn = if side > 0.0 {
        0.0
    } else {
        std::f32::consts::PI
    };
    let mut parts: Vec<Generator> = stations
        .windows(2)
        .map(|pair| shaft(level(pair[0]), level(pair[1]), 0.02, dull()))
        .collect();
    parts.push(prim(
        solid(wedge([wide, rise, deep], dull())),
        [x, y + rise * 0.5, z],
        quat_y(turn),
    ));
    parts
}

fn build_tree() -> Generator {
    let [root, step] = foot([dull(), dead_glass()]);
    let mut parts = vec![step];
    let base = 0.54;
    // Sprung apart, each its own way, and their writing with them.
    for (side, tall, rise, lean, rows) in [(-1.0, 9.0, 1.05, 0.0, 20), (1.0, 2.3, 0.8, -0.13, 11)] {
        let mut stood = stub(side, tall, rise);
        let mut pale = Ink::default();
        let shrink = (HALF[0][3] - HALF[1][3]) * 0.5 / (HALF[1][0] - HALF[0][0]);
        let top = tall.min(5.6) - 0.25;
        let deep = HALF[0][3] * 0.5 - shrink * top;
        pale.lines([0.0, top, -deep], [-1.0, shrink], rows, 2.3, |_| 0.36);
        stood.push(pale.half(side).dry(faded()));
        let mut stood = turned(
            stood,
            quat_mul(quat_z(lean), quat_x(lean * 0.5)),
            [side * 0.02, base, 0.0],
        );
        // What stands upright is one part: a war leans it as a whole.
        if lean == 0.0 {
            let foot = stood.remove(0);
            stood = vec![nest(foot, stood)];
        }
        parts.extend(stood);
    }
    // One arc of the eye lies across the ground before it like a bow, its
    // middle in the air, and the star has rolled under it with its ring.
    let laid = |side: f32, span: [usize; 2]| -> Vec<Generator> {
        let y = (HALF[span[0]][0] + HALF[span[1]][0]) * 0.5;
        let mut arc = half(side, span, &dull());
        for part in &mut arc {
            part.transform.translation.0[1] -= y;
        }
        arc
    };
    let down = quat_z(std::f32::consts::FRAC_PI_2);
    parts.extend(turned(
        laid(1.0, [1, 6]),
        quat_mul(quat_y(0.20), down),
        [0.35, 0.02, -2.25],
    ));
    // The tip stands in the ground where it fell, and a length of the other
    // arc leans on the stand.
    parts.extend(turned(
        laid(1.0, [6, 8]),
        quat_mul(quat_y(0.9), quat_z(-0.62)),
        [2.35, 0.95, 0.75],
    ));
    parts.extend(turned(
        laid(-1.0, [6, 8]),
        quat_mul(quat_y(2.6), quat_mul(quat_z(1.15), quat_y(0.4))),
        [-1.75, 0.42, 0.95],
    ));
    for (at, half) in [
        ([0.55, -0.02, -2.25], [0.80, 0.14, 0.65]),
        ([1.75, -0.02, 0.35], [0.65, 0.20, 0.55]),
    ] {
        parts.push(prim(
            solid(superellipsoid(half, 1.0, 1.0, plain(DUST, 0.95))),
            at,
            id_quat(),
        ));
    }
    let rolled = [0.45, 0.29, -2.24];
    parts.push(prim(
        sphere(0.20, 4, plain([0.36, 0.40, 0.46], 0.55)),
        rolled,
        id_quat(),
    ));
    let halo = ring(
        0.345,
        0.014,
        WHOLE,
        [0.0; 3],
        plain([0.30, 0.33, 0.42], 0.6),
    );
    parts.extend(turned(
        vec![halo],
        quat_mul(quat_z(0.40), quat_x(0.35)),
        rolled,
    ));
    let mut root = nest(root, bind(parts));
    attach(&mut root, footing_disc(1.45, 4.0));
    root
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalogue::items::util::glows;

    /// The light has gone out of it.
    #[test]
    fn nothing_on_it_glows() {
        assert!(!glows(&DeadPylon.build("")));
    }
}
