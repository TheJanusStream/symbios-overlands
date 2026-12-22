//! Owner Serpent Altar - a family monument for Mesoamerican worlds (#1796,
//! redrawn #972). The vision serpent: called up by the copal that burns on
//! its altar, it lies in two coils on a low terrace, rears up behind them,
//! and holds the room owner's likeness in its open jaws. Its ruff is a wheel
//! of quetzal feathers; before it stand a fire at either side, two jars and
//! three cobs of maize.
//!
//! See [`civic::monument`](crate::catalogue::items::civic::monument) for the
//! rules this family shares.

use std::f32::consts::TAU;

use crate::catalogue::items::fx::light::Lamp;
use crate::catalogue::items::mesoamerican::coats::{Coat, maize};
use crate::catalogue::items::mesoamerican::figures::{Crest, JAR, Jar, cob};
use crate::catalogue::items::mesoamerican::masonry::{
    battered, blaze, boss, brazier, cushion, hoop, limb, slab, tipped, tooth, upright, worn,
};
use crate::catalogue::items::util::{
    attach, blob_ellipsoid, blob_group, cone, firm, footing, id_quat, nest, pfp_panel, prim,
    quat_mul, quat_x, quat_y,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

/// The likeness: its side, and its middle.
const PANEL: f32 = 1.6;
const PANEL_Y: f32 = 3.05;
const PANEL_Z: f32 = -0.42;
/// The terrace's top.
const DECK: f32 = 0.82;
/// The middle of the upper jaw and of the lower one.
const UPPER: f32 = PANEL_Y + 1.18;
const LOWER: f32 = PANEL_Y - 1.16;
const CLEARANCE: f32 = 2.9;

pub struct SerpentAltarMonument;

impl CatalogueEntry for SerpentAltarMonument {
    fn slug(&self) -> &'static str {
        "serpent_altar_monument"
    }
    fn name(&self) -> &'static str {
        "Owner Serpent Altar"
    }
    fn description(&self) -> &'static str {
        "Great feathered serpent coiled on its altar between two fires, the owner's portrait in its open jaws."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Monument
    }
    // themes() stays empty: a family monument joins its themes' pools
    // through the kindred tables, never as a theme's own.
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[]
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: CLEARANCE,
            min_spawn_dist: 8.0,
        }
    }
    fn build(&self, local_did: &str) -> Generator {
        build_tree(local_did)
    }
}

/// One winding of the body, seen from above an oval round the terrace's
/// middle. Turns are counted from the front, toward +X.
struct Winding {
    /// Half the oval on X and on Z.
    oval: [f32; 2],
    /// The turns it begins and ends at, and how high and how thick it is at
    /// either.
    turns: [f32; 2],
    high: [f32; 2],
    thick: [f32; 2],
}

/// The upper one, whose front lies under the lower jaw.
const UPPER_COIL: Winding = Winding {
    oval: [1.63, 1.13],
    turns: [0.70, 1.50],
    high: [DECK + 0.355, DECK + 1.0],
    thick: [0.357, 0.44],
};

impl Winding {
    /// The station at the share `t` of its way.
    fn at(&self, t: f32) -> [f32; 4] {
        let on = |[from, to]: [f32; 2]| from + (to - from) * t;
        let angle = on(self.turns) * TAU;
        [
            self.oval[0] * angle.sin(),
            on(self.high),
            0.15 - self.oval[1] * angle.cos(),
            on(self.thick),
        ]
    }

    fn stations(&self, n: usize) -> impl Iterator<Item = [f32; 4]> {
        (0..n).map(move |i| self.at(i as f32 / (n - 1) as f32))
    }

    /// A painted band round it at `turn`.
    fn band(&self, turn: f32, coat: Coat) -> Generator {
        let [from, to] = self.turns;
        let [x, y, z, thick] = self.at((turn - from) / (to - from));
        let angle = turn * TAU;
        let along = (self.oval[0] * angle.cos()).atan2(self.oval[1] * angle.sin());
        tipped(
            hoop([thick + 0.012, 0.05], [6, 22], [x, y, z], coat),
            quat_mul(quat_y(along), upright()),
        )
    }
}

/// The body: a tail that ends beside the altar's front, two windings, and
/// the neck that climbs behind them into the head's back.
fn body() -> Vec<Generator> {
    let lower = Winding {
        oval: [1.66, 1.16],
        turns: [-0.75 / TAU, 0.74],
        high: [DECK + 0.20, DECK + 0.36],
        thick: [0.15, 0.36],
    };
    let mut tail = vec![
        [-1.05, DECK + 0.34, -1.42, 0.02],
        [-1.30, DECK + 0.16, -1.30, 0.09],
    ];
    tail.extend(lower.stations(14));
    let mut neck: Vec<[f32; 4]> = UPPER_COIL.stations(13).collect();
    neck.extend([
        [0.0, DECK + 1.38, 1.16, 0.47],
        [0.0, DECK + 1.85, 0.92, 0.46],
        [0.0, DECK + 2.3, 0.48, 0.30],
    ]);
    let mut parts = vec![
        firm(limb(&tail, [14, 5], Coat::Green)),
        firm(limb(&neck, [14, 5], Coat::Green)),
    ];
    for (turn, coat) in [
        (-0.62, Coat::OchrePaint),
        (-0.42, Coat::RedPaint),
        (0.42, Coat::RedPaint),
        (0.62, Coat::OchrePaint),
    ] {
        parts.push(UPPER_COIL.band(1.0 + turn / TAU, coat));
    }
    for (up, z, radius, coat) in [
        (1.52, 1.10, 0.478, Coat::OchrePaint),
        (1.70, 1.005, 0.474, Coat::RedPaint),
        (1.88, 0.90, 0.466, Coat::OchrePaint),
    ] {
        let band = hoop([radius, 0.05], [6, 22], [0.0, DECK + up, z], coat);
        parts.push(tipped(band, quat_x(-0.47)));
    }
    parts
}

/// The head without its ruff: the throat behind the likeness, the two jaws
/// over and under it, and what is on them.
fn head() -> Vec<Generator> {
    let z = PANEL_Z;
    let upper = vec![
        blob_ellipsoid([0.0, 0.10, 0.15], [1.12, 0.52, 0.80], 0.12),
        blob_ellipsoid([0.0, 0.02, -0.62], [0.86, 0.30, 0.52], 0.14),
        blob_ellipsoid([0.0, 0.22, -1.02], [0.46, 0.24, 0.24], 0.10),
        blob_ellipsoid([0.74, 0.42, -0.10], [0.34, 0.26, 0.46], 0.08),
        blob_ellipsoid([-0.74, 0.42, -0.10], [0.34, 0.26, 0.46], 0.08),
    ];
    let lower = vec![
        blob_ellipsoid([0.0, -0.02, -0.10], [1.02, 0.30, 0.78], 0.12),
        blob_ellipsoid([0.0, 0.0, -0.66], [0.74, 0.20, 0.46], 0.12),
    ];
    let jaw = |skin, cells, y: f32| {
        let kind = blob_group(skin, cells, Coat::Green.into());
        prim(kind, [0.0, y, z + 0.35], id_quat())
    };
    let mut parts = vec![
        firm(cushion(
            [1.16, 1.22, 0.40],
            [0.45; 2],
            [12, 24],
            [0.0, PANEL_Y, z + 0.52],
            Coat::Red,
        )),
        firm(cushion(
            [1.24, 1.36, 0.52],
            [0.75; 2],
            [14, 26],
            [0.0, PANEL_Y + 0.05, z + 0.80],
            Coat::Green,
        )),
        firm(jaw(upper, 30, UPPER)),
        firm(jaw(lower, 24, LOWER)),
    ];
    for e in [-1.0, 1.0] {
        parts.extend(cheek(e));
    }
    let tongue = [
        [0.0, LOWER + 0.16, z - 0.30, 0.16],
        [0.0, LOWER + 0.17, z - 0.70, 0.13],
        [0.0, LOWER - 0.02, z - 0.98, 0.10],
        [0.0, LOWER - 0.32, z - 1.04, 0.07],
    ];
    parts.push(limb(&tongue, [10, 4], Coat::Scarlet));
    for e in [-1.0, 1.0] {
        let tip = [
            [0.0, LOWER - 0.28, z - 1.04, 0.06],
            [e * 0.10, LOWER - 0.46, z - 1.06, 0.05],
            [e * 0.24, LOWER - 0.58, z - 1.14, 0.012],
        ];
        parts.push(limb(&tip, [7, 4], Coat::Scarlet));
    }
    parts
}

/// The side `e` of the head: the corner of the mouth, the eye under its
/// brow, the nostril, the fang and the teeth.
fn cheek(e: f32) -> Vec<Generator> {
    let z = PANEL_Z;
    let corner = [
        [0.95, UPPER + 0.10, 0.55, 0.26],
        [1.20, PANEL_Y + 0.72, 0.50, 0.25],
        [1.30, PANEL_Y, 0.52, 0.23],
        [1.20, PANEL_Y - 0.72, 0.48, 0.24],
        [0.92, LOWER, 0.50, 0.25],
    ];
    let lip = [
        [0.90, UPPER - 0.02, 0.12, 0.09],
        [1.02, PANEL_Y + 0.66, 0.20, 0.10],
        [1.07, PANEL_Y, 0.24, 0.10],
        [1.02, PANEL_Y - 0.66, 0.20, 0.10],
        [0.88, LOWER + 0.08, 0.12, 0.09],
    ];
    let brow = [
        [0.32, UPPER + 0.50, -0.24, 0.05],
        [0.56, UPPER + 0.66, -0.20, 0.10],
        [0.88, UPPER + 0.65, -0.06, 0.10],
        [1.10, UPPER + 0.46, 0.12, 0.05],
    ];
    let nostril = [
        [0.12, UPPER + 0.36, -0.86, 0.08],
        [0.22, UPPER + 0.52, -0.92, 0.09],
        [0.38, UPPER + 0.50, -0.86, 0.07],
        [0.36, UPPER + 0.36, -0.80, 0.04],
    ];
    let fang = [
        [0.84, UPPER + 0.02, 0.02, 0.09],
        [0.97, UPPER - 0.24, -0.17, 0.09],
        [1.0, UPPER - 0.50, -0.23, 0.065],
        [0.98, UPPER - 0.74, -0.19, 0.012],
    ];
    // Stations on this side of the head, their Z from the likeness.
    let side = |stations: &[[f32; 4]]| -> Vec<[f32; 4]> {
        let place = |&[x, y, deep, thick]: &[f32; 4]| [e * x, y, z + deep, thick];
        stations.iter().map(place).collect()
    };
    let turn = quat_y(-e * 0.5);
    let eye = |x: f32, deep: f32| [e * x, UPPER + 0.42, z - deep];
    let mut parts = vec![
        limb(&side(&corner), [12, 4], Coat::Green),
        limb(&side(&lip), [8, 4], Coat::RedPaint),
        limb(&side(&brow), [8, 4], Coat::BluePaint),
        limb(&side(&nostril), [8, 4], Coat::Green),
        limb(&side(&fang), [8, 4], Coat::Bone),
        tipped(
            boss(
                [0.22, 0.20, 0.12],
                [8, 16],
                eye(0.72, 0.18),
                Coat::OchrePaint,
            ),
            turn,
        ),
        tipped(
            boss(
                [0.11, 0.13, 0.09],
                [8, 12],
                eye(0.755, 0.275),
                Coat::Obsidian,
            ),
            turn,
        ),
    ];
    for (x, deep) in [(0.22, 0.70), (0.48, 0.60)] {
        let at = [e * x, UPPER - 0.25, z - deep];
        parts.push(tooth(0.055, 0.15, 8, at, Coat::Bone));
    }
    for (x, up, deep) in [(0.20, 0.24, 0.64), (0.46, 0.24, 0.54), (0.70, 0.20, 0.16)] {
        let kind = cone(0.055, 0.18, 8, Coat::Bone.into());
        parts.push(prim(kind, [e * x, LOWER + up, z - deep], id_quat()));
    }
    parts
}

/// The likeness before the dark of the throat, in a frame of gold with a
/// boss of jade at each corner.
fn likeness(did: &str) -> Vec<Generator> {
    let [y, z] = [PANEL_Y, PANEL_Z];
    let out = PANEL / 2.0 + 0.08;
    let mut parts = vec![
        firm(slab(
            [PANEL + 0.10, PANEL + 0.10, 0.30],
            [0.0, y, z + 0.21],
            Coat::Dark,
        )),
        pfp_panel(did, PANEL, [0.0, y, z]),
    ];
    for e in [-1.0, 1.0] {
        parts.push(worn(
            [PANEL + 0.32, 0.16, 0.16],
            0.03,
            [0.0, y + e * out, z + 0.06],
            Coat::Gold,
        ));
        parts.push(worn(
            [0.16, PANEL + 0.02, 0.15],
            0.03,
            [e * out, y, z + 0.06],
            Coat::Gold,
        ));
        for up in [-1.0, 1.0] {
            parts.push(boss(
                [0.12, 0.12, 0.07],
                [8, 12],
                [e * out, y + up * out, z - 0.03],
                Coat::Jade,
            ));
        }
    }
    parts
}

/// The wheel of feathers behind the head: a long rank and a short one.
fn ruff() -> Vec<Generator> {
    let long = Crest {
        at: [0.0, PANEL_Y + 0.15, PANEL_Z + 0.95],
        hub: 1.05,
        feathers: 15,
        long: 1.55,
        half: 0.20,
        spread: 1.95,
        bend: 0.10,
    };
    let short = Crest {
        at: [0.0, PANEL_Y + 0.15, PANEL_Z + 0.86],
        feathers: 12,
        long: 1.0,
        half: 0.15,
        spread: 1.80,
        bend: 0.06,
        ..long
    };
    let mut parts = long.of(&[Coat::Green, Coat::Teal, Coat::Green]);
    parts.extend(short.of(&[Coat::Scarlet, Coat::OchrePaint]));
    parts
}

/// What is given to it: a fire at either side, two jars and three cobs of
/// maize.
fn gifts() -> Vec<Generator> {
    let mut parts = Vec::new();
    for (e, seed) in [(-1.0, 0x5E2_BE27), (1.0, 0x5E2_BE28)] {
        let foot = [e * 1.86, DECK - 0.02, -1.36];
        parts.extend(brazier(foot, 0.72, Some(Lamp::Flame { over: 1.5 })));
        parts.extend(blaze(foot, 0.72, seed));
    }
    let belted = Jar {
        foot: [0.52, DECK, -1.42],
        radius: 0.17,
        height: 0.30,
        ..JAR
    };
    parts.extend(belted.of(Coat::Clay, &[(0.36, 0.52, Coat::LimePaint.into())]));
    let blue = Jar {
        foot: [-0.50, DECK, -1.45],
        radius: 0.14,
        height: 0.24,
        ..JAR
    };
    parts.extend(blue.of(Coat::Blue, &[]));
    for i in 0..3 {
        let along = i as f32;
        parts.push(cob(
            [
                -0.12 + 0.13 * along,
                DECK + 0.045,
                -1.50 + 0.03 * (i % 2) as f32,
            ],
            1.2 + 0.35 * along,
            0.0,
            1.1,
            maize(i),
        ));
    }
    parts
}

fn build_tree(did: &str) -> Generator {
    let base = firm(battered(
        [4.64, 0.42, 3.46],
        [0.0, -0.05, -0.10],
        [0.03; 2],
        0.07,
        Coat::Stone,
    ));
    let mut parts = vec![
        firm(battered(
            [4.3, 0.34, 3.1],
            [0.0, 0.35, -0.08],
            [0.02; 2],
            0.04,
            Coat::CarvedRed,
        )),
        firm(worn(
            [4.5, 0.14, 3.3],
            0.04,
            [0.0, DECK - 0.07, -0.08],
            Coat::Lime,
        )),
    ];
    parts.extend(body());
    parts.extend(head());
    parts.extend(likeness(did));
    parts.extend(ruff());
    parts.extend(gifts());
    let mut altar = nest(base, parts);
    attach(&mut altar, footing(4.5, 3.3, [0.0, -0.10], CLEARANCE));
    altar
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalogue::items::overhaul::{assert_no_z_fighting, assert_nothing_floats};
    use crate::catalogue::items::util::{assert_owner_panel, assert_sanitize_stable};

    #[test]
    fn build_round_trips_through_sanitize() {
        assert_sanitize_stable(
            &SerpentAltarMonument.build("did:plc:test"),
            "serpent_altar_monument",
        );
    }

    #[test]
    fn carries_exactly_one_square_owner_panel() {
        assert_owner_panel(&SerpentAltarMonument, "did:plc:test");
    }

    #[test]
    fn nothing_z_fights_or_floats() {
        let built = SerpentAltarMonument.build("did:plc:test");
        assert_no_z_fighting(&built, "serpent_altar_monument");
        assert_nothing_floats(&built, "serpent_altar_monument");
    }
}
