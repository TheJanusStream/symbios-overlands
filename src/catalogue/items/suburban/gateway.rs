//! The way into the subdivision (#771): two pylons of split sandstone, a
//! butterfly roof balanced on them, and over it the star of the decade. A
//! screen of breeze blocks and a ball of box stand at either hand; one
//! flamingo is on duty.
//!
//! The functional element is the single [`GeneratorKind::Gateway`] zone in
//! the opening: walking into it opens the list of places its owner's mutual
//! follows keep. The front is at `-Z`.

use crate::catalogue::items::util::{
    attach, bind, drum, firm, footing, id_quat, nest, prim, quat_z, slab, tipped,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::{Fp3, Generator, GeneratorKind};
use crate::seeded_defaults::ThemeArchetype;

use super::coats::Coat;
use super::fx;
use super::garden::{Neck, ball, flamingo, screen, starburst, stood};
use super::house::{FRONT, REAR, porch_lamp, tray};

pub struct SuburbanGateway;

impl CatalogueEntry for SuburbanGateway {
    fn slug(&self) -> &'static str {
        "suburban_gateway"
    }
    fn name(&self) -> &'static str {
        "Neighborhood Arch"
    }
    fn description(&self) -> &'static str {
        "Sandstone pylons under a butterfly roof and a great star, breeze screens beside them: the way to other places."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Gateway
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Suburban]
    }
    // No prosperity_band(): the gateway is the theme's per-theme fallback
    // matched by role, so it must place in a suburban room of any prosperity -
    // even the trailer-lot end gets its neighborhood arch near spawn.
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

/// The apron's top, the pylons' middles, their width, and the lintel's
/// underside.
const FLOOR: f32 = 0.36;
const PYLON: f32 = 1.86;
const WIDE: f32 = 0.82;
const HEAD: f32 = 3.58;

fn build_tree() -> Generator {
    let apron = firm(slab(
        [6.4, FLOOR - 0.02, 2.9],
        [0.0, FLOOR / 2.0 - 0.01, 0.0],
        Coat::Terrazzo,
    ));
    let mut root = nest(apron, vec![roof()]);
    let mut parts = vec![firm(slab(
        [2.96, 0.20, 1.5],
        [0.0, FLOOR - 0.10, 0.0],
        Coat::Stone,
    ))];
    for s in [-1.0, 1.0] {
        let high = HEAD + 0.52;
        let x = s * PYLON;
        parts.push(firm(slab(
            [WIDE, high - 0.3, 1.0],
            [x, 0.3 + (high - 0.3) / 2.0, 0.0],
            Coat::Sandstone,
        )));
        parts.push(slab(
            [WIDE + 0.12, 0.16, 1.12],
            [x, FLOOR + 0.06, 0.0],
            Coat::White,
        ));
        parts.extend(stood(porch_lamp(2.2), [x, 2.35, -0.50], FRONT));
        // Tiles let into the stone, front and back.
        for (i, coat) in [Coat::Turquoise, Coat::Lemon, Coat::Tangerine]
            .into_iter()
            .enumerate()
        {
            let y = 1.72 - 0.34 * i as f32;
            let tile = slab([0.24, 0.24, 1.05], [x, y, 0.0], coat);
            parts.push(tile);
        }
        parts.extend(stood(
            starburst(0.30, [0.0, 2.45, 0.0], Coat::White, Coat::Tangerine),
            [x, 0.0, 0.53],
            REAR,
        ));
        parts.extend(stood(
            screen(0.72, 1.45),
            [s * 2.66, FLOOR - 0.06, 0.18],
            0.0,
        ));
        parts.push(ball(0.30, [s * 2.66, FLOOR - 0.03, -0.62]));
    }
    parts.extend(flamingo(Neck::High, [1.62, FLOOR - 0.02, -1.02], 2.6, 0.9));
    for part in bind(parts) {
        attach(&mut root, part);
    }
    // Fitted to the opening (#1006): the veil's edges lie in pylons, lintel
    // and threshold.
    let zone = GeneratorKind::Gateway {
        size: Fp3([2.98, 3.34, 0.80]),
    };
    attach(&mut root, prim(zone, [0.0, 1.97, 0.0], id_quat()));
    attach(&mut root, footing(6.1, 2.6, [0.0, 0.0], 3.5));
    root.audio = fx::birdsong();
    root
}

/// The lintel with the butterfly on it and the star.
fn roof() -> Generator {
    let lintel = firm(slab(
        [4.75, 0.50, 1.10],
        [0.0, HEAD + 0.25, 0.0],
        Coat::White,
    ));
    let top = HEAD + 0.50;
    let deep = [-1.25, 1.10];
    let mut parts = tray([-3.25, top + 0.98], [0.05, top + 0.02], deep, Coat::Shakes);
    let deep = [deep[0] - 0.012, deep[1] + 0.012];
    parts.extend(tray(
        [-0.05, top + 0.02],
        [3.25, top + 0.98],
        deep,
        Coat::Shakes,
    ));
    for s in [-1.0, 1.0] {
        // What carries the wings, and three spots of colour on the beam.
        for z in [-0.42, 0.42] {
            parts.push(firm(slab(
                [0.16, 0.66, 0.16],
                [s * 2.12, top + 0.31, z],
                Coat::White,
            )));
        }
        for (i, coat) in [Coat::Tangerine, Coat::Turquoise, Coat::Lemon]
            .into_iter()
            .enumerate()
        {
            let x = s * (0.42 + 0.42 * i as f32);
            for z in [-0.56, 0.56] {
                let spot = slab([0.19, 0.19, 0.05], [x, HEAD + 0.25, z], coat);
                parts.push(tipped(spot, quat_z(std::f32::consts::FRAC_PI_4)));
            }
        }
    }
    let star = [0.0, top + 1.55, -0.12];
    parts.push(firm(drum(
        0.045,
        1.5,
        10,
        [0.0, top + 0.75, 0.0],
        Coat::White,
    )));
    parts.extend(starburst(1.02, star, Coat::Lemon, Coat::Tangerine));
    parts.extend(stood(
        starburst(0.98, [0.0; 3], Coat::Turquoise, Coat::Lemon),
        [0.0, star[1], 0.10],
        REAR,
    ));
    nest(lintel, bind(parts))
}
