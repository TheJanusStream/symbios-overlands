//! Shield rack - a Nordic prop. The crew's shields on a carved rail between
//! two beasts, no two painted alike, with their spears behind, an axe with a
//! silver-inlaid blade and a spectacled helmet on a post.

use crate::catalogue::items::util::{
    boss, carried, cushion, cut_round, firm, hoop, id_quat, limb, nest, quat_mul, quat_x, quat_y,
    quat_z, slab, worn,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::arms::{shields, spears};
use super::beasts::{BACK, HONEYED, dragon};
use super::carving::{Braid, Carving};
use super::coats::Coat;
use super::roofs::post;

pub struct ShieldRack;

impl CatalogueEntry for ShieldRack {
    fn slug(&self) -> &'static str {
        "shield_rack"
    }
    fn name(&self) -> &'static str {
        "Shield Rack"
    }
    fn description(&self) -> &'static str {
        "Painted shields, spears, an axe and a helmet on a carved rail between two beasts' heads."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Prop
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Nordic]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::NORDIC_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 1.6,
            min_spawn_dist: 20.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The posts' middle on X, and the rail's.
const POST: f32 = 1.42;
const RAIL: f32 = 1.95;

/// The posts, the beasts that grow out of them, and the carved rail.
fn frame() -> Vec<Generator> {
    let mut parts = Vec::new();
    for e in [-1.0, 1.0] {
        parts.extend(post([e * POST, 0.10, 0.0], 2.0, 0.105, Coat::Tarred));
        parts.extend(dragon(
            [e * POST, 2.12, 0.0],
            if e > 0.0 { 0.0 } else { BACK },
            0.72,
            HONEYED,
            true,
        ));
    }
    parts.push(firm(slab(
        [2.0 * POST, 0.26, 0.10],
        [0.0, RAIL, 0.0],
        Coat::Red,
    )));
    for e in [-1.0, 1.0] {
        parts.push(slab(
            [2.0 * POST, 0.035, 0.14],
            [0.0, RAIL + e * 0.135, 0.0],
            Coat::Yellow,
        ));
        for f in [-1.0, 1.0] {
            parts.extend(
                Braid {
                    from: [e * 0.03, RAIL, f * 0.05],
                    to: [e * 1.30, RAIL, f * 0.05],
                    face: [0.0, 0.0, f],
                    swing: 0.075,
                    cord: 0.024,
                    waves: 3.0,
                }
                .of(&[Coat::Chalk, Coat::Honey]),
            );
        }
    }
    // The lower rail the shields' rims rest against.
    parts.push(firm(slab(
        [2.0 * POST, 0.12, 0.10],
        [0.0, 0.62, 0.0],
        Coat::Tarred,
    )));
    parts
}

/// The axe: an ash haft and a bearded blade inlaid with silver.
fn axe() -> Carving {
    let mut c = Carving::new();
    c.bar(
        Coat::Honey,
        [0.0, 0.0, 0.0],
        [0.0, 1.25, 0.0],
        [0.045, 0.035],
    );
    c.bar(
        Coat::Red,
        [0.0, 0.10, 0.0],
        [0.0, 0.34, 0.0],
        [0.054, 0.044],
    );
    c.bar(
        Coat::Iron,
        [0.05, 1.13, 0.0],
        [-0.09, 1.13, 0.0],
        [0.11, 0.060],
    );
    c.stroke(
        Coat::Iron,
        [-0.31, 1.09, 0.0],
        [-0.03, 1.13, 0.0],
        [0.38, 0.026],
        0.72,
    );
    c.stroke(
        Coat::Steel,
        [-0.345, 1.085, 0.0],
        [-0.29, 1.092, 0.0],
        [0.40, 0.012],
        0.06,
    );
    for (x, y) in [(-0.13, 1.12), (-0.19, 1.16), (-0.19, 1.06), (-0.25, 1.11)] {
        c.plate(Coat::Steel, [x, y, 0.0], [0.016, 0.016], 0.036);
    }
    c
}

/// A helmet with a spectacled brow, on a stake with a mail curtain.
fn helmet() -> Vec<Generator> {
    let dome = [
        (0.0, 0.0),
        (0.165, 0.0),
        (0.170, 0.07),
        (0.145, 0.17),
        (0.080, 0.245),
        (0.0, 0.27),
    ];
    let mut parts = vec![
        cut_round(&dome, 18, [0.0, 0.0, 0.0], Coat::Steel),
        hoop([0.172, 0.018], [6, 16], [0.0, 0.017, 0.0], Coat::Gilt),
        limb(
            &[
                [0.0, 0.05, -0.172, 0.018],
                [0.0, 0.17, -0.150, 0.018],
                [0.0, 0.27, -0.05, 0.020],
                [0.0, 0.275, 0.05, 0.020],
                [0.0, 0.17, 0.150, 0.018],
                [0.0, 0.03, 0.172, 0.018],
            ],
            [6, 3],
            Coat::Gilt,
        ),
        limb(
            &[[0.0, 0.05, -0.178, 0.018], [0.0, -0.11, -0.185, 0.020]],
            [6, 2],
            Coat::Gilt,
        ),
        // What it sits on, and the mail that hangs from its rim behind.
        boss(
            [0.125, 0.15, 0.125],
            [8, 12],
            [0.0, -0.06, 0.0],
            Coat::Honey,
        ),
        cushion(
            [0.165, 0.12, 0.10],
            [0.5; 2],
            [6, 14],
            [0.0, -0.10, 0.075],
            Coat::Iron,
        ),
    ];
    for e in [-1.0, 1.0] {
        let mut eye = hoop(
            [0.055, 0.014],
            [6, 12],
            [e * 0.062, -0.035, -0.165],
            Coat::Gilt,
        );
        eye.transform.rotation = quat_x(std::f32::consts::FRAC_PI_2);
        parts.push(eye);
    }
    parts
}

fn build_tree() -> Generator {
    let sill = firm(worn(
        [3.35, 0.20, 0.42],
        0.05,
        [0.0, 0.08, 0.0],
        Coat::Tarred,
    ));
    let mut parts = frame();
    let hung: Vec<_> = (0..4)
        .map(|i| {
            let x = -0.99 + 0.66 * i as f32;
            // Each overlaps the next, like a ship's row.
            let turn = quat_mul(quat_y(-0.10), quat_x(0.10));
            let turn = quat_mul(turn, quat_z(0.3 * i as f32));
            ([x, 1.24, -0.135 - 0.007 * i as f32], turn)
        })
        .collect();
    parts.extend(shields(0.47, &hung, 0));
    let behind: Vec<_> = (0..2)
        .map(|i| {
            let x = -0.62 + 1.1 * i as f32;
            (
                [x, 1.22, 0.125],
                quat_mul(quat_y(std::f32::consts::PI), quat_x(0.10)),
            )
        })
        .collect();
    parts.extend(shields(0.47, &behind, 4));
    parts.push(spears(&[
        ([-1.20, 0.12, 0.16], [-1.05, 3.05, 0.06]),
        ([-0.86, 0.12, 0.17], [-0.92, 2.88, 0.06]),
        ([1.02, 0.12, 0.17], [0.84, 3.00, 0.06]),
    ]));
    parts.push(axe().at([1.17, 0.40, -0.10], quat_mul(quat_x(0.02), quat_z(-0.05))));
    // The helmet hangs on the rail's middle.
    parts.push(limb(
        &[[0.0, 2.05, 0.0, 0.035], [0.0, 2.34, 0.0, 0.030]],
        [8, 2],
        Coat::Honey,
    ));
    parts.extend(carried(helmet(), [0.0, 2.42, 0.0], id_quat(), 1.15));
    nest(sill, parts)
}
