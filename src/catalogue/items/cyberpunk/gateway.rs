//! Neon Transit Gate - the Cyberpunk bespoke social gateway (#755), redrawn
//! as the gate of a night market (#972): two piers of petrol enamel behind
//! red columns, a tiled roof whose corners sweep up, lanterns under its
//! eaves and a neon koi leaping up either side. Two cats keep it. The one
//! functional element is the single [`GeneratorKind::Gateway`] zone centred
//! in the opening - walking into it opens the destination picker.

use std::f32::consts::PI;

use crate::catalogue::items::gateway_fit::EMBED;
use crate::catalogue::items::util::{
    carried, drum, firm, footing, id_quat, nest, prim, quat_y, slab,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::{Fp3, Generator, GeneratorKind};
use crate::seeded_defaults::ThemeArchetype;

use super::coats::Coat;
use super::fx;
use super::market::{bar, cooler, duct, great_cat, lantern, pagoda, plant, string};
use super::pack::packed;
use super::tubes::{FAN, KOI, LOTUS, Sketch};

pub struct CyberpunkGateway;

impl CatalogueEntry for CyberpunkGateway {
    fn slug(&self) -> &'static str {
        "cyberpunk_gateway"
    }
    fn name(&self) -> &'static str {
        "Neon Transit Gate"
    }
    fn description(&self) -> &'static str {
        "The night market's gate: red columns under a sweeping tiled roof, two neon koi, two cats."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Gateway
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Cyberpunk]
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

/// Half the walk-through's width, its floor and its lintel's underside.
const HALF: f32 = 1.35;
const FLOOR: f32 = 0.30;
const LINTEL: f32 = 4.30;

fn build_tree() -> Generator {
    let root = firm(slab(
        [5.4, FLOOR, 2.3],
        [0.0, FLOOR / 2.0, 0.0],
        Coat::Stone,
    ));
    let mut frame = Vec::new();
    let mut parts = Vec::new();
    // The frame the veil hangs in.
    for sx in [-1.0, 1.0] {
        let x = sx * (HALF + 0.29);
        let mut pier = firm(slab(
            [0.58, LINTEL + 0.40, 1.02],
            [x, FLOOR - 0.03 + (LINTEL + 0.40) / 2.0, 0.0],
            Coat::Petrol,
        ));
        if sx < 0.0 {
            pier.audio = fx::neon_buzz();
        }
        frame.push(pier);
        for z in [-0.72, 0.72] {
            parts.push(firm(drum(0.17, 4.75, 16, [x, FLOOR + 2.37, z], Coat::Red)));
        }
    }
    frame.push(firm(slab(
        [4.10, 0.62, 1.00],
        [0.0, LINTEL + 0.31, 0.0],
        Coat::Enamel,
    )));
    for sx in [-1.0, 1.0] {
        parts.extend(side(sx));
    }
    parts.extend(crown());
    parts.push(lights());

    // The functional heart: a translucent portal zone filling the channel.
    frame.push(prim(
        GeneratorKind::Gateway {
            size: Fp3([2.0 * (HALF + EMBED), LINTEL - FLOOR + 2.0 * EMBED, 0.9]),
        },
        [0.0, (LINTEL + FLOOR) / 2.0, 0.0],
        id_quat(),
    ));
    parts.push(fx::steam_vent([-2.36, 0.34, 0.62], 0x6A7E_0001));
    frame.extend(packed(parts, &[(Coat::Dark, Coat::Iron)]));
    frame.push(footing(5.2, 2.1, [0.0, 0.0], 3.5));
    nest(root, frame)
}

/// One pier's dress: the columns' feet and collars, a cooler and a duct on
/// its outer face, a plinth before it with its cat.
fn side(sx: f32) -> Vec<Generator> {
    let x = sx * (HALF + 0.29);
    let mut parts = Vec::new();
    for z in [-0.72, 0.72] {
        parts.push(drum(0.24, 0.20, 16, [x, FLOOR + 0.10, z], Coat::Stone));
        parts.push(drum(0.205, 0.07, 16, [x, FLOOR + 0.235, z], Coat::Yellow));
        for y in [3.62, 4.02] {
            parts.push(drum(0.19, 0.06, 16, [x, y, z], Coat::Yellow));
        }
    }
    parts.push(slab([0.64, 0.22, 1.08], [x, FLOOR + 0.11, 0.0], Coat::Iron));
    // Outside: a duct up from the ground and over the roof's edge.
    let out = sx * (HALF + 0.29 + 0.42);
    parts.extend(duct(
        &[[out, 0.28, 0.36], [out, 4.62, 0.36]],
        0.105,
        Coat::Zinc,
    ));
    parts.extend(duct(
        &[[out - sx * 0.03, 0.28, 0.08], [out - sx * 0.03, 3.4, 0.08]],
        0.065,
        Coat::Red,
    ));
    parts.extend(carried(
        cooler([0.0; 3], Coat::Cream),
        [x, 2.55, 0.62],
        quat_y(PI),
        0.60,
    ));
    // The keeper on its plinth.
    let plinth = sx * 2.34;
    parts.push(firm(slab(
        [0.56, 0.52, 0.62],
        [plinth, FLOOR + 0.26, -0.70],
        Coat::Stone,
    )));
    parts.push(slab(
        [0.62, 0.08, 0.68],
        [plinth, FLOOR + 0.53, -0.70],
        Coat::Red,
    ));
    let fur = if sx < 0.0 { Coat::Yellow } else { Coat::Cream };
    parts.extend(great_cat(
        [plinth, FLOOR + 0.565, -0.66],
        0.92,
        sx * -0.22,
        fur,
    ));
    parts.extend(plant(
        [sx * 2.40, FLOOR, 0.10],
        0.70,
        Coat::Red,
        if sx < 0.0 { 3 } else { 8 },
    ));
    parts
}

/// What the columns carry: two red beams, brackets, a frieze, the roof.
fn crown() -> Vec<Generator> {
    let mut parts = Vec::new();
    for z in [-0.72, 0.72] {
        parts.push(slab([4.9, 0.26, 0.20], [0.0, 4.78, z], Coat::Red));
        parts.push(slab([5.3, 0.14, 0.24], [0.0, 5.06, z], Coat::Yellow));
        for k in 0..9 {
            let x = -2.2 + 0.55 * k as f32;
            parts.push(slab([0.14, 0.13, 0.42], [x, 4.972, z * 1.10], Coat::Enamel));
        }
    }
    parts.push(firm(slab([4.6, 0.36, 1.30], [0.0, 5.08, 0.0], Coat::Plum)));
    parts.extend(pagoda(
        [0.0, 5.26, 0.0],
        [6.0, 1.10, 2.7],
        12,
        Coat::Enamel,
        Coat::Mint,
    ));
    // An iron on the ridge for the lotus.
    for x in [-0.42, 0.42] {
        parts.push(bar([x, 6.25, 0.0], [x, 7.02, 0.0], 0.024, Coat::Iron));
    }
    for (y, half) in [(6.636, 0.50), (6.965, 0.66)] {
        parts.push(bar([half, y, 0.0], [-half, y, 0.0], 0.016, Coat::Iron));
    }
    parts
}

fn lights() -> Generator {
    let mut lit = Sketch::default();
    // A koi up each side, on irons from the column.
    for sx in [-1.0, 1.0] {
        let at = [sx * 2.36, 3.20, -0.80];
        lit.picture(
            &KOI,
            at,
            1.45 * -sx,
            0.026,
            [
                if sx < 0.0 {
                    Coat::Magenta
                } else {
                    Coat::Lantern
                },
                Coat::Cyan,
                Coat::Acid,
            ],
        );
        for y in [2.88, 3.62] {
            lit.rod(
                Coat::Iron,
                [sx * 1.72, y, -0.76],
                [sx * 2.50, y, -0.775],
                0.018,
            );
        }
        // Lanterns big and small under the eaves' ends.
        for (z, r) in [(-0.98, 0.21), (1.02, 0.19)] {
            lit.rod(
                Coat::Iron,
                [sx * 2.62, 5.66, z],
                [sx * 2.62, 4.94, z],
                0.010,
            );
            lantern(&mut lit, [sx * 2.62, 4.96, z], r, Coat::Lantern);
        }
    }
    lit.picture(
        &LOTUS,
        [0.0, 7.10, 0.0],
        1.35,
        0.026,
        [Coat::Magenta, Coat::Cyan, Coat::Acid],
    );
    // Over the way in: the fan before the lintel, and one to the back.
    let board = 4.60;
    for z in [-0.510, 0.510] {
        lit.picture(
            &FAN,
            [0.0, board + 0.03, z],
            if z < 0.0 { 0.62 } else { -0.62 },
            0.012,
            [Coat::Acid, Coat::Magenta, Coat::Lantern],
        );
        for sx in [-1.0, 1.0] {
            let wave: Vec<[f32; 3]> = (0..=8)
                .map(|i| [sx * (0.45 + 0.09 * i as f32), board + [0.0, 0.05][i % 2], z])
                .collect();
            lit.line(Coat::Cyan, &wave, 0.011);
        }
    }
    for x in [-2.62, 2.62] {
        lit.rod(Coat::Iron, [x, 5.35, -1.18], [x, 5.61, -1.18], 0.012);
    }
    string(
        &mut lit,
        [2.62, 5.36, -1.18],
        [-2.62, 5.36, -1.18],
        0.16,
        7,
        0.095,
        &[Coat::Bulb, Coat::Lantern],
    );
    lit.at([0.0; 3])
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The functional zone must survive assembly - a gateway without its
    /// `GeneratorKind::Gateway` child is furniture, not a gate.
    #[test]
    fn build_carries_exactly_one_gateway_zone() {
        fn count_zones(node: &Generator) -> usize {
            let own = matches!(node.kind, GeneratorKind::Gateway { .. }) as usize;
            own + node.children.iter().map(count_zones).sum::<usize>()
        }
        assert_eq!(count_zones(&CyberpunkGateway.build("")), 1);
    }
}
