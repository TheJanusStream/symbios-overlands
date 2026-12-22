//! Arcane Gateway - the High-Fantasy bespoke social gate (#756). Two stone
//! posts under crooked slate hats, two old trees grown up them that meet in
//! blossom over the lintel, and on it a golden moon lying on its back with
//! its star. A lantern hangs at either side, runes run up the posts. The
//! single functional element is the [`GeneratorKind::Gateway`] zone the
//! player walks into to open the destination picker; everything else is
//! set-dressing.

use crate::catalogue::items::fx::light::Lamp;
use crate::catalogue::items::util::{
    attach, battered, firm, footing, id_quat, limb, nest, plus, prim, worn,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::{Fp3, Generator, GeneratorKind};
use crate::seeded_defaults::ThemeArchetype;

use super::building::Hat;
use super::coats::Coat;
use super::fx;
use super::growth::{owl, root, tuft, wisteria};
use super::ornament::{bracket, crescent, glint, lantern, rune, star, tendril};

pub struct FantasyGateway;

impl CatalogueEntry for FantasyGateway {
    fn slug(&self) -> &'static str {
        "fantasy_gateway"
    }
    fn name(&self) -> &'static str {
        "Arcane Gateway"
    }
    fn description(&self) -> &'static str {
        "Moon gate you step through: hatted stone posts, two trees meeting in blossom over a golden crescent."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Gateway
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Fantasy]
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

/// The top of the threshold, the inner face of a post, the underside of the
/// lintel.
const SOLE: f32 = 0.30;
const JAMB: f32 = 1.50;
const HEAD: f32 = 4.05;
/// The middle of a post, and its width and depth.
const POST: f32 = 2.02;
const WIDE: f32 = 1.04;
const DEEP: f32 = 1.10;

/// The post on the side `e`: a foot, a shaft with three runes, a cornice,
/// and over the lintel a turret in a hat.
fn post(e: f32) -> Vec<Generator> {
    let x = e * POST;
    let mut parts = vec![
        firm(worn(
            [WIDE, HEAD - SOLE + 0.45, DEEP],
            0.12,
            [x, (HEAD + SOLE) / 2.0 + 0.20, 0.0],
            Coat::Stone,
        )),
        firm(battered(
            [WIDE + 0.30, 0.50, DEEP + 0.34],
            [x + e * 0.12, SOLE - 0.02, 0.0],
            [0.10; 2],
            0.10,
            Coat::Smooth,
        )),
        worn(
            [WIDE + 0.12, 0.12, DEEP + 0.16],
            0.12,
            [x + e * 0.045, 3.05, 0.0],
            Coat::Smooth,
        ),
        firm(worn([0.98, 1.05, 0.98], 0.30, [x, 5.10, 0.0], Coat::Stone)),
        worn([1.10, 0.13, 1.10], 0.34, [x, 4.70, 0.0], Coat::Gold),
    ];
    for (i, y) in [1.30, 1.92, 2.54].into_iter().enumerate() {
        let kind = [1, 0, 2][i];
        parts.extend(rune(kind, [x, y, -DEEP / 2.0 - 0.008], 0.44, Coat::Mana));
    }
    let window = [
        crescent([x - 0.02, 5.12, -0.495], 0.155, 0.060, 0.5, Coat::Candle),
        glint([x + 0.055, 5.15, -0.50], 0.075, Coat::Candle),
    ];
    parts.extend(window);
    let hat = Hat {
        eaves: [x, 5.52, 0.0],
        radius: 0.92,
        height: 2.30,
        lean: [e * 0.55, 0.0],
        slates: [Coat::Violet, Coat::Indigo][(e > 0.0) as usize],
        trim: Coat::Gold,
    };
    parts.extend(hat.build());
    parts.push(hat.band(0.50));
    parts.push(hat.drop());
    parts
}

/// The tree on the side `e`: up the outside of its post, over the front of
/// the lintel to the other one, and what blossoms on it.
fn tree(e: f32) -> Vec<Generator> {
    let on = |x: f32, y: f32, z: f32, thick: f32| [e * x, y, z, thick];
    let trunk = [
        on(2.86, -0.20, -0.50, 0.36),
        on(2.70, 0.55, -0.48, 0.25),
        on(2.78, 1.40, -0.38, 0.21),
        on(2.66, 2.30, -0.56, 0.19),
        on(2.74, 3.10, -0.50, 0.175),
        on(2.46, 3.85, -0.66, 0.160),
        on(1.90, 4.34, -0.76, 0.140),
        on(1.20, 4.46, -0.70, 0.115),
        on(0.55, 4.72, -0.62, 0.085),
        on(0.10, 4.62, -0.66, 0.055),
        on(-0.35, 4.70, -0.62, 0.020),
    ];
    let mut parts = vec![limb(&trunk, [9, 3], Coat::Bark)];
    let turn = if e > 0.0 { 0.0 } else { std::f32::consts::PI };
    for (i, by) in [-0.75, 0.35].into_iter().enumerate() {
        let mut leg = root(turn + e * by, [0.12, 0.62], 0.85, 0.15, i + 3);
        leg.transform.translation = Fp3(plus(leg.transform.translation.0, [e * 2.78, 0.0, -0.45]));
        parts.push(leg);
    }
    for (i, ([x, y, z], half, coat)) in [
        ([2.62, 4.02, -0.74], [0.56, 0.40, 0.36], Coat::Blossom),
        ([1.72, 4.52, -0.80], [0.50, 0.26, 0.30], Coat::Blossom),
        ([1.05, 4.66, -0.70], [0.34, 0.20, 0.26], Coat::Leaf),
        ([2.86, 3.30, -0.52], [0.32, 0.26, 0.30], Coat::Leaf),
        ([2.86, 1.62, -0.42], [0.26, 0.22, 0.24], Coat::Leaf),
    ]
    .into_iter()
    .enumerate()
    {
        parts.push(tuft([e * x, y, z], half, 11, i + 2, coat));
    }
    for (x, y, long) in [
        (2.36, 3.78, 0.80),
        (2.02, 4.22, 0.62),
        (2.72, 3.74, 0.62),
        (1.68, 4.36, 0.42),
    ] {
        parts.push(wisteria([e * x, y, -0.84], long, 0.115));
    }
    parts
}

/// The lintel, and on it the moon lying on its back, its star over it.
fn head() -> Vec<Generator> {
    let mut parts = vec![
        firm(worn(
            [5.0, 0.46, 1.18],
            0.10,
            [0.0, HEAD + 0.23, 0.0],
            Coat::Smooth,
        )),
        firm(battered(
            [3.1, 0.34, 0.92],
            [0.0, HEAD + 0.44, 0.0],
            [0.20, 0.10],
            0.10,
            Coat::Stone,
        )),
        crescent(
            [0.0, 5.88, 0.0],
            0.98,
            0.23,
            std::f32::consts::FRAC_PI_2,
            Coat::Gold,
        ),
    ];
    parts.extend(star([0.0, 6.02, 0.0], 0.44, Coat::Gold));
    // The star stands in the moon's hollow on a stem.
    parts.push(limb(
        &[
            [0.0, 5.0, 0.0, 0.035],
            [0.0, 5.45, 0.0, 0.028],
            [0.0, 5.85, 0.0, 0.022],
        ],
        [6, 2],
        Coat::Gold,
    ));
    for e in [-1.0, 1.0] {
        parts.push(tendril([e * 0.42, 4.80, -0.30], e, 0.62, Coat::Gold));
    }
    parts
}

fn build_tree() -> Generator {
    let sole = firm(worn(
        [6.2, SOLE + 0.10, 3.2],
        0.45,
        [0.0, (SOLE - 0.10) / 2.0, 0.0],
        Coat::Stone,
    ));
    let mut parts = head();
    for e in [-1.0, 1.0] {
        parts.extend(post(e));
        parts.extend(tree(e));
        let (arm, hook) = bracket([e * POST - e * 0.18, 3.36, -DEEP / 2.0], 0.52);
        parts.push(arm);
        parts.extend(lantern(hook, 0.60, Some(Lamp::Flame { over: 2.5 })));
    }
    parts.extend(owl([1.28, 4.50, -0.18], 0.35, 0.44));
    // The bough has come through to the back as well.
    for (i, (x, y, half)) in [
        (-1.95, 4.42, [0.58, 0.28, 0.26]),
        (-1.10, 4.56, [0.42, 0.20, 0.22]),
        (2.25, 4.30, [0.50, 0.32, 0.26]),
        (1.45, 4.58, [0.36, 0.20, 0.22]),
    ]
    .into_iter()
    .enumerate()
    {
        let coat = [Coat::Blossom, Coat::Leaf][i % 2];
        parts.push(tuft([x, y, 0.62], half, 11, i + 9, coat));
        parts.push(wisteria(
            [x + 0.12, y - 0.10, 0.72],
            0.56 + 0.12 * (i % 3) as f32,
            0.11,
        ));
    }
    // The one functional part, fitted to the opening (#1006): its edges are
    // bedded 5 cm in the posts, the threshold and the lintel.
    parts.push(prim(
        GeneratorKind::Gateway {
            size: Fp3([2.0 * JAMB + 0.10, HEAD - SOLE + 0.10, 0.80]),
        },
        [0.0, (HEAD + SOLE) / 2.0, 0.0],
        id_quat(),
    ));
    let mut gate = nest(sole, parts);
    gate.audio = fx::arcane_hum();
    attach(&mut gate, footing(6.0, 3.0, [0.0, 0.0], 3.5));
    attach(
        &mut gate,
        fx::mana_motes([0.0, SOLE + 0.4, 0.0], 0x0756_0A17),
    );
    gate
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
        assert_eq!(count_zones(&FantasyGateway.build("")), 1);
    }
}
