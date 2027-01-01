//! Longboat - a pirate prop. The ship's boat drawn up on two chocks: white
//! below, sea blue above a gilt wale, a red gunwale. Her striped lugsail
//! hangs loose to dry, her oars lie on the thwarts, and somebody has left a
//! chest in her that the parrot on her stem is watching.
//!
//! [`afloat`] is the same boat at her mooring, for the jetties of seeded
//! worlds.

use std::f32::consts::{FRAC_PI_2, PI};

use crate::items::util::{
    blade, cushion, firm, footing, hoop, id_quat, limb, nest, on_the_waves, planted, slab, worn,
};
use crate::pds::Generator;
use crate::seeded::{ProsperityBand, ThemeArchetype};
use crate::{CatalogueEntry, Footprint, StructureRole};

use super::cargo::{cask, strongbox};
use super::coats::{BLUE, CREAM, Coat, Hue, OAK, RED};
use super::figures::{Mark, parrot};
use super::hull::{Hull, moved};
use super::port::quay;
use super::rig::{bound, coil, rope, sag, spar};
use super::{PORT_BAND, fx};

pub struct Longboat;

impl CatalogueEntry for Longboat {
    fn slug(&self) -> &'static str {
        "longboat"
    }
    fn name(&self) -> &'static str {
        "Longboat"
    }
    fn description(&self) -> &'static str {
        "The ship's boat on her chocks, blue over white, her striped sail drying over a chest of gold."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Prop
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Pirate]
    }
    fn prosperity_band(&self) -> ProsperityBand {
        PORT_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 4.4,
            min_spawn_dist: 15.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// Her lines.
const HULL: Hull = Hull {
    fore: 2.85,
    aft: 2.45,
    beam: 0.98,
    depth: 0.92,
    sheer: [0.62, 0.26],
    rocker: [0.34, 0.10],
    rake: 0.16,
    transom: 0.66,
    bilge: 1.42,
    strakes: 6,
    over: false,
};

/// How deep she floats afloat (m): her keel this far under the water.
pub(crate) const DRAUGHT: f32 = 0.3;

/// Her keel's thickness, and how high her floor lies over it.
const KEEL: f32 = 0.07;
/// How much of the water she lies on (m).
const LONG: f32 = 5.0;
const FLOOR: f32 = 0.42;

/// The boat alone, her keel on y = 0: hull, floor, thwarts and oars. The
/// first part is her middle thwart, level and unscaled.
fn boat() -> Vec<Generator> {
    let at = |t: f32| HULL.skin(t, 1.0, 1.0);
    let mut parts = Vec::new();
    for (i, t) in [-0.02_f32, 0.46, -0.52].into_iter().enumerate() {
        let [x, y, z] = at(t);
        let slim = 0.84 - 0.10 * t.max(0.0);
        parts.push(firm(worn(
            [0.27, 0.06, 2.0 * z * slim],
            0.02,
            [x, y - 0.24, 0.0],
            Coat::Plain(if i == 0 { Hue::Sun } else { Hue::Oak }),
        )));
    }
    parts.push(firm(cushion(
        [2.05, 0.14, 0.66],
        [0.35, 0.95],
        [8, 24],
        [0.0, FLOOR - 0.14, 0.0],
        Coat::Lying(Hue::Sun, 0.14),
    )));
    parts.extend(HULL.planks(&[CREAM, CREAM, CREAM, BLUE, BLUE, BLUE], [-1.0, 0.995]));
    parts.extend(HULL.wale(0.55, 0.030, [-1.0, 0.985], Coat::Gold));
    parts.extend(HULL.wale(1.0, 0.050, [-1.01, 0.99], RED));
    parts.push(HULL.keelson(KEEL, 0.30, RED));
    parts.extend(HULL.board(0.075, &[CREAM, CREAM, BLUE, BLUE, RED]));
    parts.extend(HULL.quarters(0.048, RED));
    parts.extend(HULL.ribs(&[-0.75, -0.28, 0.22, 0.66], 0.026, OAK));
    // Four oars laid fore and aft over the thwarts.
    for i in 0..4 {
        let z = [-0.40, -0.27, 0.27, 0.40][i];
        let e = if i % 2 == 0 { 1.0 } else { -1.0 };
        let x = |u: f32| 0.12 + e * u;
        let y = |u: f32| 0.735 + 0.05 * (e * u).max(0.0);
        parts.push(limb(
            &[[x(-1.55), y(-1.55), z, 0.022], [x(0.80), y(0.80), z, 0.027]],
            [7, 2],
            Coat::Plain(Hue::Sun),
        ));
        let mut leaf = worn(
            [0.66, 0.022, 0.135],
            0.01,
            [x(1.08), y(1.08) - 0.002, z],
            if i % 3 == 0 { RED } else { CREAM },
        );
        leaf.transform.rotation = id_quat();
        parts.push(leaf);
    }
    parts
}

/// The boat alone, afloat (#1782): her keel at the origin and her stem
/// toward +X, moored at a seeded world's jetty with her keel [`DRAUGHT`]
/// under the water. No chocks, no sail, no painter ashore.
pub(crate) fn afloat() -> Generator {
    let mut parts = moved(boat(), [0.0, KEEL, 0.0]);
    let thwart = parts.remove(0);
    on_the_waves(nest(thwart, bound(parts)), LONG)
}

/// Her sail on its yard, slack: cloths of two colours in soft folds.
fn sail(foot: [f32; 3]) -> Vec<Generator> {
    const CLOTHS: usize = 6;
    const THICK: f32 = 0.022;
    let [mx, my, _] = foot;
    let head = my + 3.35;
    // The yard hangs aslant on the mast, its peak aft.
    let yard = |u: f32| [mx - 0.10 - 1.12 * u, head - 0.32 + 0.52 * u, -0.10];
    let mut parts = vec![
        spar(foot, [mx, head, 0.0], [0.062, 0.040], OAK),
        spar(yard(-0.62), yard(1.12), [0.045, 0.028], OAK),
        hoop(
            [0.070, 0.022],
            [6, 12],
            [mx, head - 0.28, -0.03],
            Coat::Rope,
        ),
    ];
    let wide = 1.62 * 1.12 / CLOTHS as f32;
    for i in 0..CLOTHS {
        let u = -0.55 + 1.60 * (i as f32 + 0.5) / CLOTHS as f32;
        let at = yard(u);
        let long = 1.62 + 0.36 * u;
        let run: Vec<[f32; 3]> = (0..8)
            .map(|k| {
                let v = k as f32 / 7.0;
                let fold = 0.10 * (PI * v).sin() + 0.05 * (i as f32 * 1.7 + 2.2 * v).sin() * v;
                [0.05 + fold, 0.02 - long * v, THICK]
            })
            .collect();
        parts.push(planted(
            blade(
                -FRAC_PI_2,
                &run,
                wide * 0.59 / THICK,
                [8, 3],
                [Coat::Dyed(Hue::Red), Coat::Canvas][i % 2].into(),
            ),
            at,
            id_quat(),
        ));
    }
    // Her sheet, and the stays.
    let [ax, ay, az] = yard(0.98);
    parts.push(sag(
        [ax, ay - 1.96, az - 0.10],
        [-1.9, my + 0.32, -0.1],
        0.12,
        0.016,
    ));
    for e in [-1.0, 1.0] {
        let t = 0.04;
        let [x, y, z] = HULL.skin(t, 1.0, e);
        parts.push(rope(
            [mx, head - 0.10, 0.0],
            [x, y + my - 0.02 - FLOOR, z],
            0.014,
        ));
    }
    parts
}

/// How high the quay stands, and the chocks on it.
const QUAY: f32 = 0.42;
const CHOCK: f32 = 0.30;

fn build_tree() -> Generator {
    let (root, paving) = quay([7.2, 3.4], QUAY);
    let keel = QUAY + CHOCK;
    let mut parts = vec![paving];
    for t in [-0.50, 0.42] {
        let [x, _, _] = HULL.skin(t, 0.0, 1.0);
        parts.push(firm(worn(
            [0.30, CHOCK + 0.06, 1.25],
            0.03,
            [x, QUAY + CHOCK / 2.0, 0.0],
            Coat::Lying(Hue::Oak, 0.12),
        )));
        for e in [-1.0, 1.0] {
            // The bilge's own props.
            let [_, y, z] = HULL.skin(t, 0.42, e);
            parts.push(slab(
                [0.24, y + CHOCK, 0.14],
                [x, QUAY + (y + CHOCK) / 2.0 - 0.02, z],
                OAK,
            ));
        }
    }
    parts.extend(moved(boat(), [0.0, keel + 0.03, 0.0]));
    parts.extend(moved(sail([0.55, FLOOR, 0.0]), [0.0, keel, 0.0]));
    parts.extend(strongbox([-1.55, keel + FLOOR + 0.03, 0.04], PI, 0.72));
    let [x, y, _] = HULL.skin(1.0, 1.0, 1.0);
    parts.extend(parrot(
        Mark::yawed([x + 0.10, keel + y + 0.33, 0.0], 0.6, 0.80),
        false,
    ));
    // Her painter to a ring in the paving, a water cask, a coil.
    let ring = [3.30, QUAY + 0.04, -0.75];
    parts.push(sag([x + 0.06, keel + y - 0.06, 0.0], ring, 0.22, 0.022));
    parts.push(hoop([0.10, 0.022], [6, 14], ring, Coat::Iron));
    parts.extend(coil([2.55, QUAY, -1.18], 0.26, 3));
    parts.extend(cask(
        [-3.02, QUAY - 0.01, -1.02],
        [0.27, 0.66],
        Hue::Blue,
        Coat::Brass,
    ));
    let mut root = nest(root, bound(parts));
    crate::items::util::attach(&mut root, footing(6.8, 3.0, [0.0, 0.0], 4.4));
    root.audio = fx::rigging_creak();
    root
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::measure;

    /// A boat moored at a jetty lies with her keel on the origin.
    #[test]
    fn the_boat_afloat_has_her_keel_on_the_origin() {
        let bounds = measure::tree_bounds(&afloat()).expect("she draws");
        assert!(bounds.min.y.abs() < 0.03, "keel at {}", bounds.min.y);
        assert!(bounds.max.x - bounds.min.x > 5.0);
    }
}
