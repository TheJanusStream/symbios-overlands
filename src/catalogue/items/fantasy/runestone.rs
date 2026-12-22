//! Runestone - a High-Fantasy prop. A menhir that broke in three long ago
//! and has not fallen: its pieces hang one over another on a thread of
//! amethyst light, gold in their edges and the runes on them awake.

use crate::catalogue::items::fx::light::{Lamp, lit};
use crate::catalogue::items::util::{
    attach, battered, boss, carried, cushion, firm, limb, nest, quat_mul, quat_x, quat_y, quat_z,
    round, tipped,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::{Fp, Fp4, Generator, Slide, SlideTerm};
use crate::seeded_defaults::ThemeArchetype;

use super::coats::Coat;
use super::fx;
use super::growth::tuft;
use super::ornament::{crystal, rune};

pub struct Runestone;

impl CatalogueEntry for Runestone {
    fn slug(&self) -> &'static str {
        "runestone"
    }
    fn name(&self) -> &'static str {
        "Runestone"
    }
    fn description(&self) -> &'static str {
        "Menhir broken in three, its pieces hanging one over another on a thread of violet light, runes awake."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Prop
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Fantasy]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::FANTASY_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 1.0,
            min_spawn_dist: 18.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// A piece of the stone drawn round its own foot: a block with a band of
/// gold where it broke, at `band`, and runes one over another on its face.
fn piece(
    size: [f32; 3],
    lean: [f32; 2],
    band: Option<f32>,
    runes: &[(usize, f32, f32)],
) -> Vec<Generator> {
    let [w, h, d] = size;
    let at = |y: f32| [w, d].map(|side| side * (1.0 - lean[0] * y / h));
    let mut parts = vec![firm(battered(size, [0.0; 3], lean, 0.09, Coat::Rock))];
    if let Some(band) = band {
        let [bw, bd] = at(band);
        parts.push(battered(
            [bw + 0.016, 0.045, bd + 0.016],
            [0.0, band, 0.0],
            lean.map(|side| side * 0.045 / h),
            0.09,
            Coat::Gold,
        ));
    }
    for &(kind, y, tall) in runes {
        // The face leans back as the stone narrows.
        let z = -at(y)[1] / 2.0 - 0.006;
        parts.extend(rune(kind, [0.0, y, z], tall, Coat::Mana));
    }
    parts
}

/// `parts` hovering: the first carries the rest, and rises and falls.
fn hovering(parts: Vec<Generator>, to: [f32; 3], turn: Fp4, phase: f32) -> Generator {
    let hub = boss([0.04; 3], [6, 8], to, Coat::Violetlight);
    let loose = carried(parts, to, turn, 1.0).into_iter().map(|mut part| {
        if let Some(common) = part.kind.common_mut() {
            common.solid = false;
        }
        part
    });
    let mut piece = nest(hub, loose.collect());
    piece.slide = Some(Slide::along(
        [0.0, 1.0, 0.0],
        SlideTerm::Swing {
            amplitude: Fp(0.035),
            period: Fp(6.0),
            phase: Fp(phase),
        },
    ));
    piece
}

fn build_tree() -> Generator {
    let ground = cushion(
        [0.88, 0.14, 0.80],
        [0.8, 1.0],
        [8, 20],
        [0.0; 3],
        Coat::Moss,
    );
    let mut parts = carried(
        piece([0.98, 0.56, 0.52], [0.05; 2], None, &[(3, 0.30, 0.34)]),
        [0.0, 0.0, 0.0],
        quat_mul(quat_y(0.12), quat_z(0.05)),
        1.0,
    );
    parts.push(hovering(
        piece(
            [0.94, 0.92, 0.48],
            [0.10; 2],
            Some(-0.02),
            &[(0, 0.48, 0.60)],
        ),
        [0.03, 0.82, 0.0],
        quat_mul(quat_y(-0.10), quat_z(-0.07)),
        0.0,
    ));
    parts.push(hovering(
        piece(
            [0.80, 0.72, 0.42],
            [0.78, 0.60],
            Some(-0.02),
            &[(2, 0.27, 0.32)],
        ),
        [-0.02, 1.98, 0.02],
        quat_mul(quat_y(0.16), quat_z(0.10)),
        120.0,
    ));
    // The thread they hang on, brightest where the stone is broken.
    let thread = limb(
        &[
            [0.0, 0.40, 0.0, 0.10],
            [0.0, 0.70, 0.0, 0.085],
            [0.03, 1.20, 0.0, 0.10],
            [0.0, 1.86, 0.0, 0.085],
            [-0.02, 2.20, 0.02, 0.09],
        ],
        [8, 3],
        Coat::Violetlight,
    );
    parts.push(lit(thread, Lamp::Bulb { over: 1.2 }));
    // Splinters round it, and what lies at its foot.
    for i in 0..6 {
        let turn = 0.5 + 1.05 * i as f32;
        let lean = quat_mul(quat_y(-turn), quat_z(-0.55));
        let tall = 0.20 + 0.05 * (i % 3) as f32;
        parts.extend(crystal(
            round(turn, 0.56, 0.06),
            0.045,
            tall,
            lean,
            Coat::AmethystGem,
        ));
    }
    for (at, half, turn) in [
        ([-0.60, 0.10, -0.34], [0.17, 0.12, 0.13], 0.5),
        ([0.62, 0.09, 0.30], [0.20, 0.13, 0.14], 1.2),
    ] {
        let stone = cushion(half, [0.6, 0.5], [6, 12], at, Coat::Rock);
        parts.push(tipped(stone, quat_mul(quat_y(turn), quat_x(0.2))));
    }
    parts.push(tuft(
        [0.44, 0.13, -0.34],
        [0.20, 0.10, 0.16],
        6,
        8,
        Coat::Leaf,
    ));
    parts.push(tuft(
        [-0.30, 0.55, 0.05],
        [0.20, 0.07, 0.18],
        5,
        9,
        Coat::Moss,
    ));
    let mut stone = nest(firm(ground), parts);
    attach(
        &mut stone,
        fx::arcane_sparkle([0.0, 1.75, 0.0], 0x0A5C_2E11),
    );
    stone
}
