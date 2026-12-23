//! Buoy - a resort prop (#972): the bell buoy of the bay, drawn up for a
//! new coat. A drum in coral and white stripes with a turquoise waterline, a
//! little white tower on it whose bell swings between four clappers, a green
//! lantern under a tiled cap, and a gull that has not noticed the move.

use std::f32::consts::{FRAC_PI_4, PI, TAU};

use crate::catalogue::items::fx::light::{Lamp, lit};
use crate::catalogue::items::util::{
    boss, cut_round, firm, glow, hoop, id_quat, nest, quat_x, quat_y, thrown,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::RESORT_BAND;
use super::beach::heap;
use super::coats::{CORAL, Coat, Hue, LEMON, TURQUOISE, WHITE};
use super::domes::{Swell, dome, fringe};
use super::figures::gull;
use super::icing::{Icing, bound, shell, starfish};

/// The light of a mark to be passed on her starboard hand.
const GREEN: [f32; 3] = [0.20, 0.95, 0.42];

pub struct Buoy;

impl CatalogueEntry for Buoy {
    fn slug(&self) -> &'static str {
        "buoy"
    }
    fn name(&self) -> &'static str {
        "Buoy"
    }
    fn description(&self) -> &'static str {
        "The bay's bell buoy in coral and white, a green lantern over its bell and a gull aboard."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Prop
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::CoastalResort]
    }
    fn prosperity_band(&self) -> ProsperityBand {
        RESORT_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 0.8,
            min_spawn_dist: 20.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The float's shoulder, and the platform under its lantern.
const DECK: f32 = 0.86;
const LOFT: f32 = 1.92;

fn build_tree() -> Generator {
    let mut parts = vec![firm(thrown(
        &[
            (0.0, 0.0),
            (0.22, 0.0),
            (0.42, 0.14),
            (0.565, 0.36),
            (0.600, 0.54),
            (0.585, 0.70),
            (0.50, 0.82),
            (0.40, DECK),
            (0.0, DECK),
        ],
        28,
        [0.0; 3],
        WHITE,
    ))];
    parts.push(heap([0.78, 0.76], 0.12));
    // Below its waterline it is turquoise, over it a band of coral gores.
    parts.push(cut_round(
        &[
            (0.18, -0.02),
            (0.445, 0.135),
            (0.587, 0.355),
            (0.612, 0.42),
            (0.590, 0.42),
        ],
        28,
        [0.0; 3],
        TURQUOISE,
    ));
    parts.push(hoop([0.602, 0.035], [6, 28], [0.0, 0.445, 0.0], Coat::Rope));
    let mut gores = Icing::new();
    let half = (PI / 16.0).tan();
    let mut gore = Icing::new();
    gore.petal(
        CORAL,
        &[
            [0.612, 0.46, 0.612 * half],
            [0.622, 0.54, 0.622 * half],
            [0.605, 0.70, 0.605 * half],
            [0.515, 0.832, 0.515 * half],
            [0.405, 0.872, 0.405 * half],
        ],
    );
    gores.round(&gore, 8, 0.0);
    parts.push(gores.here());
    // The tower: four legs that lean together, two rings of laths, a
    // scalloped platform.
    let mut leg = Icing::new();
    leg.bar(WHITE, [0.385, DECK - 0.02, 0.0], [0.205, LOFT, 0.0], 0.045);
    let mut brace = Icing::new();
    for y in [1.16, 1.60] {
        let out = 0.385 - 0.18 * (y - DECK) / (LOFT - DECK);
        let [a, b] = [0.0_f32, TAU / 4.0].map(|t| [out * t.cos(), y, out * t.sin()]);
        brace.bar(WHITE, a, b, 0.026);
    }
    let low = [0.385, DECK, 0.0];
    brace.bar(WHITE, low, [0.0, 1.16, 0.330], 0.020);
    brace.bar(WHITE, [0.0, DECK, 0.385], [0.330, 1.16, 0.0], 0.020);
    leg.set(&brace, [0.0; 3], id_quat());
    let mut tower = Icing::new();
    tower.round(&leg, 4, FRAC_PI_4);
    parts.push(tower.here());
    parts.push(thrown(
        &[
            (0.0, 0.29),
            (0.030, 0.285),
            (0.045, 0.25),
            (0.075, 0.23),
            (0.095, 0.16),
            (0.115, 0.07),
            (0.165, 0.0),
            (0.150, 0.0),
            (0.0, 0.10),
        ],
        18,
        [0.0, 1.24, 0.0],
        Coat::Brass,
    ));
    let mut clapper = Icing::new();
    clapper.bar(Coat::Iron, [0.245, 1.58, 0.0], [0.205, 1.30, 0.0], 0.014);
    clapper.block(TURQUOISE, [0.060, 0.060, 0.060], [0.200, 1.28, 0.0]);
    let mut clappers = Icing::new();
    clappers.round(&clapper, 4, 0.0);
    clappers.bar(Coat::Iron, [0.0, 1.50, 0.0], [0.0, 1.93, 0.0], 0.020);
    parts.push(clappers.here());
    parts.push(cut_round(
        &[
            (0.0, 0.0),
            (0.24, 0.0),
            (0.30, 0.05),
            (0.30, 0.085),
            (0.0, 0.085),
        ],
        20,
        [0.0, LOFT, 0.0],
        WHITE,
    ));
    parts.push(fringe(
        [0.0, LOFT + 0.055, 0.0],
        0.302,
        0.085,
        16,
        [CORAL, WHITE],
    ));
    // The lantern in its cage under a cap of tiles.
    let lamp = LOFT + 0.085;
    parts.push(lit(
        boss(
            [0.105, 0.150, 0.105],
            [8, 14],
            [0.0, lamp + 0.15, 0.0],
            glow(GREEN, 2.6),
        ),
        Lamp::Beacon { over: lamp + 0.15 },
    ));
    let mut bar = Icing::new();
    bar.block(WHITE, [0.018, 0.33, 0.018], [0.150, lamp + 0.155, 0.0]);
    let mut cage = Icing::new();
    cage.round(&bar, 6, 0.0);
    parts.push(cage.here());
    parts.push(hoop(
        [0.150, 0.013],
        [6, 18],
        [0.0, lamp + 0.16, 0.0],
        WHITE,
    ));
    parts.push(cut_round(
        &[(0.0, 0.0), (0.18, 0.0), (0.20, 0.03), (0.0, 0.03)],
        18,
        [0.0, lamp + 0.31, 0.0],
        WHITE,
    ));
    parts.extend(dome(
        [0.0, lamp + 0.335, 0.0],
        [0.165, 0.22],
        Swell::Onion,
        18,
        0,
        Hue::Turquoise,
    ));
    // The town's shell on the drum, front and back.
    let badge = shell(0.17, 7, [Coat::Gold, LEMON], Coat::Gold);
    for yaw in [0.0, PI] {
        let mut set = Icing::new();
        set.set(&badge, [0.0, 0.500, -0.612], id_quat());
        parts.push(set.part([0.0; 3], quat_y(yaw)));
    }
    parts.extend(gull([0.32, DECK + 0.004, -0.27], 0.9));
    parts.push(
        starfish(0.075, Coat::Paint(Hue::Rose)).part([-0.46, 0.105, -0.50], quat_x(PI / 2.0)),
    );
    let root = parts.remove(0);
    nest(root, bound(parts))
}
