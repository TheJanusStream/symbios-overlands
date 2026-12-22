//! Owner Scrying Frame - the Fantasy identity monument (#975). A magic
//! mirror that shows whoever owns the land: the likeness on night blue in a
//! frame of gold that curls at its corners, between two trees that bow
//! together over it and hold up a moon and its star. Candles stand before
//! it, and lanterns hang from the boughs.
//!
//! See [`civic::monument`](crate::catalogue::items::civic::monument) for the
//! rules this family shares.

use std::f32::consts::{FRAC_PI_2, PI};

use crate::catalogue::items::fx::light::Lamp;
use crate::catalogue::items::util::{
    attach, battered, carried, cushion, firm, footing, limb, nest, pfp_panel, plus, quat_y, quat_z,
    slab, worn,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::{Fp3, Generator};
use crate::seeded_defaults::ThemeArchetype;

use super::coats::Coat;
use super::growth::{owl, root, tuft, wisteria};
use super::ornament::{book, candle, crescent, glint, lantern, moon_window, rune, star, tendril};

pub struct FantasyMonument;

impl CatalogueEntry for FantasyMonument {
    fn slug(&self) -> &'static str {
        "fantasy_monument"
    }
    fn name(&self) -> &'static str {
        "Owner Scrying Frame"
    }
    fn description(&self) -> &'static str {
        "Magic mirror showing the room owner in curling gold, two blossoming trees bowed over it with a moon."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Monument
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Fantasy]
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 2.8,
            min_spawn_dist: 8.0,
        }
    }

    fn build(&self, local_did: &str) -> Generator {
        build_tree(local_did)
    }
}

/// The likeness: its side, and its middle.
const PANEL: f32 = 1.8;
const PANEL_AT: [f32; 3] = [0.0, 2.56, -0.38];

/// The mirror: a stone behind it, a gold frame, night blue, the likeness,
/// and the gilding that curls off the frame.
fn mirror(did: &str) -> Vec<Generator> {
    let [_, y, front] = PANEL_AT;
    let mut parts = vec![
        firm(battered(
            [2.70, 3.05, 0.56],
            [0.0, 0.80, 0.06],
            [0.05, 0.15],
            0.12,
            Coat::Stone,
        )),
        cushion(
            [1.24, 0.78, 0.235],
            [1.2, 0.3],
            [12, 16],
            [0.0, 3.80, 0.06],
            Coat::Smooth,
        ),
        worn(
            [PANEL + 0.44, PANEL + 0.44, 0.20],
            0.05,
            [0.0, y, front + 0.155],
            Coat::Gold,
        ),
        slab(
            [PANEL + 0.18, PANEL + 0.18, 0.12],
            [0.0, y, front + 0.075],
            Coat::IndigoPaint,
        ),
        pfp_panel(did, PANEL, PANEL_AT),
        worn([2.5, 0.20, 0.72], 0.06, [0.0, 1.28, -0.10], Coat::Smooth),
    ];
    let edge = PANEL / 2.0 + 0.22;
    for e in [-1.0_f32, 1.0] {
        // From the frame's shoulders the gold climbs and rolls in; at its
        // foot it rolls out.
        parts.push(tendril(
            [e * 0.96, y + edge - 0.04, front + 0.10],
            -e,
            0.72,
            Coat::Gold,
        ));
        parts.extend(carried(
            vec![tendril([0.0; 3], e, 0.46, Coat::Gold)],
            [e * (edge - 0.02), y - 0.30, front + 0.12],
            quat_z(0.0),
            1.0,
        ));
        parts.extend(carried(
            vec![tendril([0.0; 3], -e, 0.40, Coat::Gold)],
            [e * (edge - 0.02), y - 0.45, front + 0.12],
            quat_z(PI),
            1.0,
        ));
        for up in [-1.0, 1.0] {
            parts.push(glint(
                [
                    e * (PANEL / 2.0 + 0.13),
                    y + up * (PANEL / 2.0 + 0.13),
                    front + 0.045,
                ],
                0.17,
                Coat::Gold,
            ));
        }
    }
    for i in 0..5 {
        let x = 0.42 * (i as f32 - 2.0);
        parts.extend(rune(i, [x, 1.00, -0.224], 0.24, Coat::Mana));
    }
    parts
}

/// The tree on the side `e`, bowed over the mirror.
fn tree(e: f32) -> Vec<Generator> {
    let on = |x: f32, y: f32, z: f32, thick: f32| [e * x, y, z, thick];
    let trunk = [
        on(1.66, 0.10, 0.05, 0.34),
        on(1.62, 0.85, 0.02, 0.22),
        on(1.78, 1.70, -0.04, 0.185),
        on(1.66, 2.60, 0.04, 0.165),
        on(1.80, 3.40, 0.02, 0.145),
        on(1.62, 4.10, 0.0, 0.125),
        on(1.12, 4.62, -0.02, 0.100),
        on(0.55, 4.82, 0.0, 0.080),
        on(0.10, 4.72, 0.04, 0.060),
        on(-0.30, 4.86, 0.06, 0.025),
    ];
    let mut parts = vec![limb(&trunk, [9, 3], Coat::Bark)];
    parts.push(limb(
        &[
            on(1.72, 3.30, 0.0, 0.085),
            on(2.02, 3.62, -0.30, 0.065),
            on(2.10, 3.72, -0.62, 0.045),
            on(2.02, 3.60, -0.88, 0.022),
        ],
        [7, 3],
        Coat::Bark,
    ));
    let side = if e > 0.0 { 0.0 } else { PI };
    for (i, by) in [-0.85, 0.75, 0.0].into_iter().enumerate() {
        let mut leg = root(
            side + e * by,
            [0.10, 0.75],
            [0.80, 0.70, 0.55][i],
            0.14,
            i + 5,
        );
        leg.transform.translation = Fp3(plus(leg.transform.translation.0, [e * 1.64, 0.42, 0.02]));
        parts.push(leg);
    }
    for (i, ([x, y, z], half, coat)) in [
        ([1.58, 4.30, 0.04], [0.56, 0.42, 0.46], Coat::Blossom),
        ([0.92, 4.82, 0.10], [0.42, 0.26, 0.36], Coat::Blossom),
        ([1.94, 3.62, 0.22], [0.40, 0.30, 0.38], Coat::Leaf),
        ([1.98, 3.86, -0.50], [0.38, 0.24, 0.36], Coat::Blossom),
        ([1.86, 2.00, 0.10], [0.24, 0.20, 0.24], Coat::Leaf),
    ]
    .into_iter()
    .enumerate()
    {
        parts.push(tuft([e * x, y, z], half, 11, i + 6, coat));
    }
    for (x, y, z, long) in [
        (2.06, 3.60, 0.12, 0.72),
        (1.56, 4.02, -0.10, 0.48),
        (2.16, 3.72, -0.22, 0.58),
    ] {
        parts.push(wisteria([e * x, y, z], long, 0.11));
    }
    let hook = [e * 2.03, 3.42, -0.86];
    parts.push(limb(
        &[
            [hook[0], 3.62, hook[2], 0.012],
            [hook[0], 3.38, hook[2], 0.012],
        ],
        [5, 2],
        Coat::Wood,
    ));
    parts.extend(lantern(hook, 0.56, Some(Lamp::Flame { over: 2.4 })));
    parts
}

fn build_tree(did: &str) -> Generator {
    let step = firm(worn(
        [4.4, 0.62, 2.7],
        0.40,
        [0.0, 0.13, -0.05],
        Coat::Stone,
    ));
    let mut parts = vec![firm(worn(
        [3.2, 0.40, 1.55],
        0.25,
        [0.0, 0.63, -0.05],
        Coat::Smooth,
    ))];
    parts.extend(mirror(did));
    for e in [-1.0, 1.0] {
        parts.extend(tree(e));
        for (x, z, tall) in [
            (1.30, -1.08, 0.30),
            (1.08, -1.16, 0.18),
            (1.50, -1.18, 0.14),
        ] {
            parts.extend(candle([e * x, 0.44, z], tall, None));
        }
    }
    parts.push(crescent(
        [0.0, 5.42, 0.04],
        0.56,
        0.135,
        FRAC_PI_2,
        Coat::Gold,
    ));
    parts.extend(star([0.0, 5.52, 0.04], 0.26, Coat::Gold));
    parts.push(limb(
        &[
            [0.0, 4.72, 0.04, 0.03],
            [0.0, 5.10, 0.04, 0.022],
            [0.0, 5.42, 0.04, 0.018],
        ],
        [6, 2],
        Coat::Gold,
    ));
    parts.extend(book(
        [0.18, 0.44, -1.10],
        [0.36, 0.10, 0.46],
        quat_y(0.35),
        Coat::VioletPaint,
    ));
    parts.extend(book(
        [0.20, 0.54, -1.10],
        [0.30, 0.08, 0.38],
        quat_y(0.0),
        Coat::IndigoPaint,
    ));
    // Whoever comes from behind finds the moon there, among gilded stars.
    parts.extend(moon_window([0.0, 2.50, 0.33], 0.74, quat_y(PI)));
    for (x, y, r) in [
        (-0.82, 3.25, 0.15),
        (0.84, 3.32, 0.11),
        (0.86, 1.72, 0.14),
        (-0.88, 1.66, 0.10),
    ] {
        parts.push(glint([x, y, 0.315], r, Coat::Gold));
    }
    parts.extend(owl([-0.62, 4.36, 0.02], -0.25, 0.42));
    let mut monument = nest(step, parts);
    attach(&mut monument, footing(4.2, 2.5, [0.0, -0.05], 2.8));
    monument
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalogue::items::util::assert_owner_panel;

    #[test]
    fn carries_exactly_one_square_owner_panel() {
        assert_owner_panel(&FantasyMonument, "did:plc:test");
    }
}
