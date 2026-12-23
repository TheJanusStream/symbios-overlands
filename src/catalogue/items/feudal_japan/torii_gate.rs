//! Torii gate - a Feudal-Japan landmark (#972). Two slender vermilion
//! pillars that lean together under a lintel swept up at its ends, a straw
//! rope with paper streamers between them, and a cherry in bloom beside.

use crate::catalogue::items::util::{
    attach, battered, bind, boss, drum, firm, footing, jitter, limb, nest, quat_z, slab, tipped,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::coats::Coat;
use super::fx;
use super::garden::{Tree, rock};
use super::joinery::{Mon, straw_rope, tassel};
use super::roofs::{bar, course};

pub struct ToriiGate;

impl CatalogueEntry for ToriiGate {
    fn slug(&self) -> &'static str {
        "torii_gate"
    }
    fn name(&self) -> &'static str {
        "Torii Gate"
    }
    fn description(&self) -> &'static str {
        "Slender vermilion gate with an upswept lintel, a straw rope, and a cherry in bloom."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::FeudalJapan]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::FEUDAL_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 6.0,
            min_spawn_dist: 30.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// Half the distance between the pillars, at the ground and under the
/// lintel, and the height of the lintel's line in the middle.
const FOOT: f32 = 2.60;
const HEAD: f32 = 2.42;
const TOP: f32 = 5.75;
/// Half the length of the lintel's red beam.
const LINTEL: f32 = 3.55;

/// Where the lintel's underside lies over a pillar, and how steeply it runs
/// there: the pillars reach up to the curve and carry it.
fn seat() -> [f32; 2] {
    let t = HEAD / LINTEL;
    let on = swept(t, LINTEL, TOP)[1] + 0.14 - 0.17;
    [on, (0.62 * 2.4 * t.powf(1.4) / LINTEL).atan()]
}
/// The paving's top.
const PAVED: f32 = 0.20;

/// The lintel's line, `t` from -1 to 1 along it.
fn swept(t: f32, half: f32, y: f32) -> [f32; 3] {
    [half * t, y + 0.62 * t.abs().powf(2.4), 0.0]
}

/// The gate itself, from its bases up.
pub(super) fn gate() -> Vec<Generator> {
    let mut parts = Vec::new();
    let mut plain = Vec::new();
    for e in [-1.0, 1.0] {
        // A round white base, a black sleeve, the leaning pillar.
        parts.push(firm(boss(
            [0.62, 0.30, 0.62],
            [8, 18],
            [e * FOOT, PAVED, 0.0],
            Coat::White,
        )));
        let at = |t: f32| e * (FOOT + (HEAD - FOOT) * t);
        let [seat, slope] = seat();
        let high = seat - 0.34;
        parts.push(limb(
            &[
                [at(0.0), 0.3, 0.0, 0.285],
                [at(0.5), 0.3 + high * 0.5, 0.0, 0.255],
                [at(1.0), seat - 0.04, 0.0, 0.225],
            ],
            [16, 2],
            Coat::Vermilion,
        ));
        parts.push(limb(
            &[[at(0.0), 0.32, 0.0, 0.320], [at(0.13), 1.05, 0.0, 0.306]],
            [16, 2],
            Coat::Black,
        ));
        // What one walks into, hidden in the pillar and leaning with it.
        parts.push(firm(tipped(
            slab(
                [0.30, high - 0.2, 0.30],
                [at(0.5), 0.3 + high * 0.5, 0.0],
                Coat::Vermilion,
            ),
            quat_z(e * ((FOOT - HEAD) / high).atan()),
        )));
        // The disc the lintel lies on, and gilt round the pillar's head.
        parts.push(tipped(
            drum(0.33, 0.12, 18, [at(1.0), seat - 0.04, 0.0], Coat::Black),
            quat_z(e * slope),
        ));
        parts.push(drum(
            0.262,
            0.07,
            18,
            [at(0.93), TOP - 0.30, 0.0],
            Coat::Gold,
        ));
        // Wedges where the tie beam goes through.
        for f in [-1.0, 1.0] {
            plain.push(slab(
                [0.10, 0.10, 0.36],
                [at(0.70) + f * 0.31, 4.44, 0.0],
                Coat::DeepRed,
            ));
        }
        plain.push(slab([0.03, 0.34, 0.24], [e * 3.32, 4.22, 0.0], Coat::Gold));
    }
    plain.push(slab([6.60, 0.36, 0.26], [0.0, 4.22, 0.0], Coat::Vermilion));
    // The lintel: a red beam, a red board over it, a black cap, each longer
    // than the one below.
    let line = |half: f32, y: f32| -> Vec<[f32; 3]> {
        (0..=12)
            .map(|k| swept(k as f32 / 6.0 - 1.0, half, y))
            .collect()
    };
    plain.extend(course(
        &line(LINTEL, TOP),
        [0.42, 0.34],
        0.14,
        Coat::Vermilion,
    ));
    plain.extend(course(
        &line(3.80, TOP),
        [0.56, 0.26],
        0.43,
        Coat::Vermilion,
    ));
    plain.extend(course(&line(3.92, TOP), [0.74, 0.13], 0.61, Coat::Black));
    plain.extend(course(&line(3.86, TOP), [0.50, 0.08], 0.70, Coat::Rib));
    for e in [-1.0, 1.0] {
        let [x, y, _] = swept(e, 3.80, TOP);
        plain.push(bar(
            [x - e * 0.05, y + 0.38, 0.0],
            [x + e * 0.07, y + 0.445, 0.0],
            [0.46, 0.18],
            Coat::Gold,
        ));
    }
    // The strut with its tablet, a wave on indigo in a gilt frame.
    plain.push(slab([0.34, 1.40, 0.24], [0.0, 5.05, 0.0], Coat::Vermilion));
    for f in [-1.0_f32, 1.0] {
        let z = f * 0.17;
        plain.push(slab([0.80, 1.02, 0.07], [0.0, 5.08, z], Coat::Gold));
        plain.push(slab([0.66, 0.88, 0.07], [0.0, 5.08, z * 1.06], Coat::Tile));
    }
    plain.extend(Mon::Wave.drawn([0.0, 5.08, -0.222], 0.28, Coat::Gold, Coat::Tile));
    parts.extend(bind(plain));
    // The rope hangs from pillar to pillar.
    parts.extend(straw_rope(
        [-2.30, 3.92, -0.20],
        [2.30, 3.92, -0.20],
        [0.42, 0.155],
        4,
    ));
    for x in [-1.05, 0.0, 1.05] {
        let y = 3.92 - 0.42 * (1.0 - (x / 2.30_f32).powi(2)) - 0.10;
        parts.push(tassel([x, y, -0.20], 0.46));
    }
    parts
}

fn build_tree() -> Generator {
    let root = firm(slab(
        [6.7, 0.36, 2.0],
        [0.0, PAVED - 0.18, 0.0],
        Coat::Blocks,
    ));
    let mut parts = gate();
    parts.push(footing(6.6, 1.9, [0.0, 0.0], 6.0));
    // Slabs through the gate, worn, no two alike.
    for i in 0..3 {
        let z = -0.68 + 0.67 * i as f32;
        parts.push(firm(battered(
            [2.4 + 0.16 * jitter(i, 2), 0.12, 0.60],
            [0.06 * jitter(i, 3), PAVED - 0.05, z],
            [0.02, 0.05],
            0.03,
            Coat::Granite,
        )));
    }
    // A cherry behind the right pillar, moss and stones at its foot.
    parts.extend(Tree::Cherry.planted([4.05, 0.0, 1.55], 0.5, 1.12, 3));
    parts.push(rock(
        [3.55, 0.05, 1.10],
        [0.42, 0.26, 0.32],
        0.4,
        Coat::Granite,
    ));
    parts.push(rock(
        [4.55, 0.02, 1.02],
        [0.50, 0.15, 0.38],
        1.2,
        Coat::Moss,
    ));
    let mut root = nest(root, parts);
    attach(&mut root, fx::falling_petals([3.6, 3.6, 1.0], 0x0CE1_1E55));
    root
}
