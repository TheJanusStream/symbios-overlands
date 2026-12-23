//! Welcome Arch - the Roadside gate. One drives out through a sunset: twin
//! streamlined pylons with fins, between them over the opening half a sun
//! behind the mesas, its rays set with bulbs, and on each pylon a cactus in
//! neon. The veil fills the opening from jamb to jamb.
//!
//! What frames the veil - jambs, lintel and sill - are plain solids; all
//! that is drawn stands on the two faces, clear of the opening. It reads
//! from both sides.

use std::f32::consts::PI;

use crate::catalogue::items::util::{
    bind, boss, cut_round, firm, footing, id_quat, nest, planted, prim, quat_y, slab, worn,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::{Fp3, Generator, GeneratorKind};
use crate::seeded_defaults::ThemeArchetype;

use super::coats::Coat;
use super::signs::{self, Pen, back, front};
use super::{desert, fx};

pub struct RoadsideGateway;

impl CatalogueEntry for RoadsideGateway {
    fn slug(&self) -> &'static str {
        "roadside_gateway"
    }
    fn name(&self) -> &'static str {
        "Welcome Arch"
    }
    fn description(&self) -> &'static str {
        "Two streamlined pylons with neon cacti, and over the opening a rising sun set with bulbs."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Gateway
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Roadside]
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 3.5,
            min_spawn_dist: 8.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// Half the opening between the jambs, the sill's top and the lintel's foot.
const HALF: f32 = 1.45;
const SILL: f32 = 0.24;
const LINTEL: f32 = 4.70;
/// The head of lintel and pylons: the sun rises from it.
const HEAD: f32 = 5.50;
/// Half the depth of the pylons.
const DEEP: f32 = 0.46;

fn build_tree() -> Generator {
    let sill = firm(worn(
        [6.2, 0.34, 3.0],
        0.5,
        [0.0, SILL - 0.17, 0.0],
        Coat::Asphalt,
    ));
    let mut parts = Vec::new();
    for side in [1.0_f32, -1.0] {
        parts.extend(pylon(side));
    }
    parts.push(firm(slab(
        [2.0 * HALF + 0.5, HEAD - LINTEL, 0.60],
        [0.0, (HEAD + LINTEL) / 2.0, 0.0],
        Coat::Cherry,
    )));
    let face = sunrise();
    let mut both = Pen::new();
    both.set(&face, [0.0, 0.0, 0.30], id_quat());
    both.set(&face, [0.0, 0.0, -0.30], front());
    // The rim of the sun's box joins its two faces.
    both.strap(Coat::Cream, &half_round(R + 0.03, 24), [0.09; 2], 0.66, 0.0);
    // One lamp at the top of the arch, on a stem of chrome.
    let crown = FOOT + R;
    both.rod(
        Coat::Chrome,
        [0.0, crown - 0.02, 0.0],
        [0.0, crown + 0.20, 0.0],
        0.05,
        0.4,
    );
    parts.push(boss(
        [0.12; 3],
        [8, 12],
        [0.0, crown + 0.27, 0.0],
        Coat::Bulb,
    ));
    let mut glow = both.part([0.0; 3], back());
    glow.audio = fx::neon_buzz();
    parts.extend(bind(planting()));
    let mut gate = nest(sill, bind(parts));
    crate::catalogue::items::util::attach(&mut gate, glow);
    crate::catalogue::items::util::attach(&mut gate, footing(5.9, 2.7, [0.0, 0.0], 3.5));
    // Its edges are bedded in the jambs, the lintel and the sill.
    let veil = GeneratorKind::Gateway {
        size: Fp3([2.0 * HALF + 0.16, LINTEL - SILL + 0.16, 0.50]),
    };
    let at = [0.0, (LINTEL + SILL) / 2.0, 0.0];
    crate::catalogue::items::util::attach(&mut gate, prim(veil, at, id_quat()));
    gate
}

/// One pylon: a round-nosed slab in cherry and cream bands, a stepped crown
/// of three fins, a neon cactus on both faces.
fn pylon(side: f32) -> Vec<Generator> {
    let x = side * (HALF + 0.50);
    let top = HEAD;
    let mut parts = vec![
        // The jamb is a plain solid; the nose rounds it off outside.
        firm(slab(
            [1.0, top - 0.1, 2.0 * DEEP],
            [x, top / 2.0, 0.0],
            Coat::Cream,
        )),
        firm(cut_round(
            &[
                (0.0, 0.0),
                (DEEP + 0.02, 0.0),
                (DEEP + 0.02, top - 0.12),
                (DEEP - 0.10, top),
                (0.0, top),
            ],
            24,
            [x + side * 0.50, 0.0, 0.0],
            Coat::Cherry,
        )),
        firm(worn(
            [1.62, 0.52, 1.30],
            0.28,
            [x + side * 0.12, 0.34, 0.0],
            Coat::Concrete,
        )),
    ];
    let mut pen = Pen::new();
    for i in 0..3 {
        // Chrome bands run round the nose, from the jamb's middle out.
        let y = 0.95 + 0.17 * i as f32;
        pen.block(Coat::Chrome, [0.98, 0.07, 2.0 * DEEP + 0.03], [x, y, 0.0]);
        pen.rod(
            Coat::Chrome,
            [x + side * 0.50, y - 0.035, 0.0],
            [x + side * 0.50, y + 0.035, 0.0],
            DEEP + 0.045,
            0.0,
        );
    }
    for (i, coat) in [Coat::Cherry, Coat::Sunset, Coat::Amber]
        .into_iter()
        .enumerate()
    {
        let y = 4.76 + 0.22 * i as f32;
        pen.block(coat, [0.96, 0.12, 2.0 * DEEP + 0.028], [x, y, 0.0]);
        pen.rod(
            coat,
            [x + side * 0.50, y - 0.06, 0.0],
            [x + side * 0.50, y + 0.06, 0.0],
            DEEP + 0.034,
            0.0,
        );
    }
    pen.block(
        Coat::Chrome,
        [0.94, 0.09, 2.0 * DEEP - 0.03],
        [x, top - 0.02, 0.0],
    );
    // The crown: three fins that climb outward, clear of the sun.
    for i in 0..3 {
        let high = 0.55 + 0.42 * i as f32;
        let at = [
            x + side * (0.18 + 0.31 * i as f32),
            top + high / 2.0 - 0.12,
            0.0,
        ];
        pen.block(
            [Coat::Mint, Coat::Cream, Coat::Mint][i],
            [0.13, high, 0.62 - 0.02 * i as f32],
            at,
        );
        pen.rod(
            Coat::Chrome,
            [at[0], top + high - 0.13, -0.325],
            [at[0], top + high - 0.13, 0.325],
            0.085,
            0.0,
        );
    }
    let mut cactus = Pen::new();
    let frame = signs::plate(0.92, 2.9, 0.42);
    signs::board(
        &mut cactus,
        &frame,
        0.09,
        [Coat::Dusk, Coat::Dusk, Coat::Mint],
    );
    let picture = signs::saguaro();
    picture.draw(&mut cactus, 0.98, [0.0, -0.35], 0.019);
    let star = signs::sized(&signs::star(4, [1.0, 0.22]), 0.22, [0.0, 0.85]);
    cactus.sheet(Coat::Cream, &star, 0.005);
    signs::tube(&mut cactus, Coat::Gold, &signs::closed(&star), 0.014);
    pen.set(&cactus, [x + side * 0.10, 3.10, -DEEP - 0.05], front());
    pen.set(&cactus, [x + side * 0.10, 3.10, DEEP + 0.05], back());
    parts.push(pen.here());
    parts
}

/// Where the sun rises from, and how far its sky reaches.
const FOOT: f32 = HEAD + 0.02;
const R: f32 = 1.98;

/// The upper half of a circle about the sun's middle, from left to right.
fn half_round(r: f32, n: usize) -> Vec<[f32; 2]> {
    (0..=n)
        .map(|i| {
            let (up, along) = (PI * i as f32 / n as f32).sin_cos();
            [-r * along, FOOT + r * up]
        })
        .collect()
}

/// Half a sun over the mesas with its rays, as one stands before it.
fn sunrise() -> Pen {
    let mut pen = Pen::new();
    pen.sheet(Coat::Dusk, &half_round(R, 24), 0.0);
    // Rays, orange and rose by turns, with the dusk between them.
    for i in 0..9 {
        let at = |share: f32, r: f32| {
            let (up, along) = (PI * (i as f32 + share) / 9.0).sin_cos();
            [-r * along, FOOT + r * up]
        };
        let ray = [
            at(0.32, 0.80),
            at(0.20, 1.86),
            at(0.80, 1.86),
            at(0.68, 0.80),
        ];
        pen.sheet([Coat::Sunset, Coat::Rose][i % 2], &ray, 0.006);
        let run = [1.16, 1.40, 1.64].map(|r| at(0.5, r));
        signs::bulbs(&mut pen, Coat::Bulb, &run, 0.052, 0.05);
    }
    pen.sheet(Coat::Amber, &half_round(0.94, 16), 0.012);
    signs::tube(&mut pen, Coat::Gold, &half_round(0.95, 14), 0.026);
    signs::tube(&mut pen, Coat::Pink, &half_round(1.90, 20), 0.026);
    // The mesas, dark against it.
    let mesas = [
        [-1.88, 0.0],
        [-1.80, 0.34],
        [-1.46, 0.36],
        [-1.36, 0.14],
        [-0.76, 0.11],
        [-0.64, 0.46],
        [-0.24, 0.48],
        [-0.14, 0.17],
        [0.56, 0.12],
        [0.90, 0.22],
        [1.00, 0.38],
        [1.54, 0.37],
        [1.78, 0.08],
        [1.88, 0.0],
    ]
    .map(|[x, y]| [x, FOOT + y]);
    pen.sheet(Coat::Paint([0.24, 0.035, 0.085]), &mesas, 0.018);
    signs::tube(&mut pen, Coat::Green, &mesas, 0.018);
    pen.block(Coat::Chrome, [4.0, 0.08, 0.08], [0.0, FOOT - 0.04, 0.02]);
    // The lintel: a wave of enamel under a row of bulbs.
    let row: Vec<[f32; 2]> = (0..13)
        .map(|i| [-1.32 + 0.22 * i as f32, FOOT - 0.21])
        .collect();
    signs::bulbs(&mut pen, Coat::Bulb, &row, 0.045, 0.06);
    for (y, coat) in [
        (5.12, Coat::Cream),
        (4.98, Coat::Amber),
        (4.84, Coat::Sunset),
    ] {
        pen.block(coat, [2.86, 0.07, 0.022], [0.0, y, 0.004]);
    }
    pen
}

/// Agaves and dust at the pylons' feet, clear of the way through.
fn planting() -> Vec<Generator> {
    let mut parts = Vec::new();
    for (side, z, turn) in [
        (1.0, -0.98, 0.2),
        (-1.0, -0.95, 1.1),
        (1.0, 0.98, 0.8),
        (-1.0, 1.0, 0.4),
    ] {
        let x = side * 2.30;
        parts.push(desert::drift(
            [0.62, 0.13, 0.36],
            [x, SILL - 0.04, z],
            turn * 0.4,
        ));
        parts.push(planted(
            desert::agave(0.42),
            [x, SILL + 0.05, z],
            quat_y(turn),
        ));
    }
    parts
}
