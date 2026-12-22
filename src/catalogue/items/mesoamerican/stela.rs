//! Stela - a Mesoamerican secondary. A ruler in relief on a carved slab,
//! wearing a jade mask, a fan of quetzal feathers and a red robe, a column
//! of glyphs down either edge; before it stands the altar where copal burns
//! among what was left for them.

use std::f32::consts::FRAC_PI_2;

use crate::catalogue::items::util::{
    attach, battered, boss, cushion, cut_round, drum, firm, footing, limb, nest, plus, quat_x, worn,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::{Generator, SovereignMaterialSettings};
use crate::seeded_defaults::ThemeArchetype;

use super::coats::{Coat, maize, render};
use super::figures::{Crest, JAR, Jar, cob, flare};
use super::fx;
use super::masonry::brazier;

/// The middle of the slab on Z, and its front, where the relief stands.
const SLAB_Z: f32 = 0.45;
const FRONT: f32 = SLAB_Z - 0.30;
/// The middle of the altar before it, and the altar's top.
const ALTAR: [f32; 3] = [0.0, 0.30, -1.25];
const ALTAR_TOP: f32 = 0.92;

pub struct Stela;

impl CatalogueEntry for Stela {
    fn slug(&self) -> &'static str {
        "stela"
    }
    fn name(&self) -> &'static str {
        "Stela"
    }
    fn description(&self) -> &'static str {
        "Carved slab with a ruler in relief, in a jade mask and quetzal feathers, copal burning on the altar before them."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Mesoamerican]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::MESO_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 4.0,
            min_spawn_dist: 28.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The slab's own stone, warmer than a wall's.
fn carving() -> SovereignMaterialSettings {
    render(
        [0.74, 0.60, 0.41],
        [0.52, 0.40, 0.26],
        [0.88, 0.7, 5.0, 1.8],
    )
}

/// `[x, y, out]` before the slab's front.
fn on([x, y, out]: [f32; 3]) -> [f32; 3] {
    [x, y, FRONT - out]
}

/// The plinth, the slab with its rounded head, and the glyphs down its
/// edges.
fn slab() -> Vec<Generator> {
    let mut parts = vec![
        firm(battered(
            [2.1, 0.42, 1.25],
            [0.0, 0.30, SLAB_Z],
            [0.03; 2],
            0.06,
            Coat::CarvedRed,
        )),
        firm(battered(
            [2.3, 0.16, 1.45],
            [0.0, 0.70, SLAB_Z],
            [0.0; 2],
            0.05,
            Coat::Lime,
        )),
        firm(battered(
            [1.62, 4.05, 0.58],
            [0.0, 0.80, SLAB_Z],
            [0.04, 0.10],
            0.09,
            carving(),
        )),
        firm(cushion(
            [0.80, 0.52, 0.27],
            [0.9, 0.8],
            [12, 20],
            [0.0, 4.82, SLAB_Z],
            carving(),
        )),
    ];
    const GLYPHS: [Coat; 4] = [
        Coat::LimePaint,
        Coat::RedPaint,
        Coat::LimePaint,
        Coat::BluePaint,
    ];
    for (side, e) in [-1.0, 1.0].into_iter().enumerate() {
        for i in 0..8 {
            let up = i as f32;
            parts.push(cushion(
                [0.115, 0.150, 0.06],
                [0.30; 2],
                [6, 12],
                on([e * 0.655, 1.12 + 0.36 * up, 0.005 - 0.005 * up]),
                GLYPHS[(i + side) % GLYPHS.len()],
            ));
        }
    }
    parts
}

/// The ruler's head: two crests, a gold band, a jade mask and gold flares.
fn head() -> Vec<Generator> {
    let tall = Crest {
        at: on([0.0, 3.62, -0.03]),
        hub: 0.16,
        feathers: 9,
        long: 1.05,
        half: 0.125,
        spread: 1.28,
        bend: -0.12,
    };
    let mut parts = tall.of(&[Coat::Green, Coat::Green, Coat::Teal]);
    let short = Crest {
        at: on([0.0, 3.55, 0.03]),
        hub: 0.10,
        feathers: 7,
        long: 0.62,
        half: 0.095,
        spread: 1.10,
        bend: -0.06,
    };
    parts.extend(short.of(&[Coat::Scarlet, Coat::OchrePaint]));
    parts.push(cushion(
        [0.43, 0.10, 0.13],
        [0.3; 2],
        [8, 16],
        on([0.0, 3.60, 0.03]),
        Coat::Gold,
    ));
    parts.push(cushion(
        [0.29, 0.34, 0.20],
        [0.8; 2],
        [14, 20],
        on([0.0, 3.24, 0.02]),
        Coat::Jade,
    ));
    for e in [-1.0, 1.0] {
        let eye = [0.070, 0.034, 0.03];
        parts.push(boss(
            eye,
            [6, 10],
            on([e * 0.115, 3.30, 0.205]),
            Coat::LimePaint,
        ));
        let pupil = [0.026, 0.030, 0.02];
        parts.push(boss(
            pupil,
            [6, 8],
            on([e * 0.115, 3.30, 0.225]),
            Coat::Obsidian,
        ));
        parts.push(flare(
            on([e * 0.36, 3.20, -0.02]),
            quat_x(-FRAC_PI_2),
            [0.125, 0.10],
            Coat::Gold,
        ));
    }
    let nose = [
        [0.0, 3.36, FRONT - 0.19, 0.030],
        [0.0, 3.22, FRONT - 0.235, 0.042],
        [0.0, 3.16, FRONT - 0.22, 0.045],
    ];
    parts.push(limb(&nose, [8, 3], Coat::Jade));
    let mouth = [0.095, 0.028, 0.03];
    parts.push(boss(mouth, [6, 10], on([0.0, 3.05, 0.19]), Coat::RedPaint));
    parts
}

/// The ruler's body: a beaded collar, the arms crossed over it, a belted
/// red robe with a carved apron, and sandals.
fn robe() -> Vec<Generator> {
    let mut parts = vec![cushion(
        [0.44, 0.13, 0.16],
        [0.8, 0.9],
        [8, 18],
        on([0.0, 2.84, 0.0]),
        Coat::BluePaint,
    )];
    for i in 0..5 {
        let x = i as f32 - 2.0;
        parts.push(boss(
            [0.05, 0.065, 0.035],
            [6, 8],
            on([0.15 * x, 2.74 + 0.03 * x.abs(), 0.155]),
            Coat::Gold,
        ));
    }
    parts.push(battered(
        [0.86, 1.20, 0.24],
        on([0.0, 1.58, 0.02]),
        [0.18, 0.05],
        0.06,
        Coat::RedPaint,
    ));
    parts.push(worn(
        [0.90, 0.12, 0.30],
        0.03,
        on([0.0, 2.42, 0.04]),
        Coat::Gold,
    ));
    let buckle = [0.17, 0.17, 0.07];
    parts.push(boss(buckle, [8, 16], on([0.0, 2.42, 0.19]), Coat::Gold));
    let stone = [0.075, 0.075, 0.05];
    parts.push(boss(stone, [6, 10], on([0.0, 2.42, 0.25]), Coat::Jade));
    parts.push(battered(
        [0.34, 1.02, 0.10],
        on([0.0, 1.36, 0.13]),
        [0.05; 2],
        0.03,
        Coat::CarvedBlue,
    ));
    for e in [-1.0, 1.0] {
        let arm = [
            [e * 0.42, 2.86, FRONT + 0.02, 0.105],
            [e * 0.56, 2.52, FRONT - 0.02, 0.095],
            [e * 0.42, 2.26, FRONT - 0.10, 0.080],
            [e * 0.16, 2.30, FRONT - 0.16, 0.070],
        ];
        parts.push(limb(&arm, [9, 3], carving()));
        parts.push(cushion(
            [0.13, 0.10, 0.20],
            [0.6; 2],
            [8, 12],
            on([e * 0.24, 1.42, 0.08]),
            Coat::OchrePaint,
        ));
    }
    parts
}

/// The round altar, copal on it, and the offerings: two beads of jade, a
/// little jar, a cob of maize.
fn altar() -> Vec<Generator> {
    let outline = [
        (0.0, 0.0),
        (0.72, 0.0),
        (0.74, 0.05),
        (0.66, 0.12),
        (0.66, 0.44),
        (0.78, 0.50),
        (0.78, 0.62),
        (0.0, 0.63),
    ];
    let mut parts = vec![
        firm(cut_round(&outline, 26, ALTAR, Coat::Lime)),
        drum(
            0.672,
            0.30,
            26,
            plus(ALTAR, [0.0, 0.28, 0.0]),
            Coat::CarvedRed,
        ),
    ];
    let hearth = [0.0, ALTAR_TOP, ALTAR[2]];
    parts.extend(brazier(hearth, 0.55, None));
    parts.push(fx::copal_smoke([0.0, 1.40, ALTAR[2]], 0.6, 0xC0A1_57E1));
    parts.push(boss(
        [0.075, 0.045, 0.05],
        [6, 10],
        [-0.42, 0.96, -1.42],
        Coat::Jade,
    ));
    parts.push(boss(
        [0.055, 0.04, 0.05],
        [6, 10],
        [-0.50, 0.955, -1.25],
        Coat::Jade,
    ));
    let jar = Jar {
        foot: [0.45, ALTAR_TOP, -1.15],
        radius: 0.12,
        height: 0.20,
        ..JAR
    };
    parts.extend(jar.of(Coat::Clay, &[(0.36, 0.46, Coat::LimePaint.into())]));
    parts.push(cob([0.40, 0.965, -1.50], 0.4, 0.0, 1.1, maize(0)));
    parts
}

fn build_tree() -> Generator {
    let step = firm(battered(
        [3.0, 0.42, 3.3],
        [0.0, -0.10, -0.55],
        [0.05; 2],
        0.08,
        Coat::Stone,
    ));
    let mut parts = slab();
    parts.extend(head());
    parts.extend(robe());
    parts.extend(altar());
    let mut stela = nest(step, parts);
    // The setting stone under the whole platform: a stela is let into the
    // ground, not laid on it.
    attach(&mut stela, footing(2.9, 3.2, [0.0, -0.55], 4.0));
    stela
}
