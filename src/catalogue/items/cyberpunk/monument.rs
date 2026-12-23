//! Cyberpunk monument - a street shrine to the room's owner (#973, redrawn
//! in #972): their picture before a great open fan of lacquer, its rim and
//! ribs in neon; an altar below it with incense and oranges, a lantern at
//! each hand.

use crate::catalogue::items::util::{
    boss, drum, firm, footing, limb, nest, pfp_panel, quat_z, slab, tipped,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::coats::Coat;
use super::market::{bar, cat, long_lantern, plant};
use super::pack::packed;
use super::tubes::{CRANE, Sketch};

/// The picture's side, and the height of its middle.
const PANEL: f32 = 1.8;
const PANEL_Y: f32 = 2.95;

pub struct CyberpunkMonument;

impl CatalogueEntry for CyberpunkMonument {
    fn slug(&self) -> &'static str {
        "cyberpunk_monument"
    }
    fn name(&self) -> &'static str {
        "Owner Holo-Pylon"
    }
    fn description(&self) -> &'static str {
        "A street shrine: the owner's picture before a great lacquer fan edged in neon."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Monument
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Cyberpunk]
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 2.5,
            min_spawn_dist: 8.0,
        }
    }
    fn build(&self, local_did: &str) -> Generator {
        build_tree(local_did)
    }
}

/// The fan's pivot, how far out its blades run, and how wide it opens.
const PIVOT: [f32; 3] = [0.0, 1.95, 0.20];
const REACH: f32 = 2.72;
const OPEN: f32 = 1.36;
const BLADES: usize = 15;

fn build_tree(did: &str) -> Generator {
    let root = firm(slab([3.6, 0.30, 2.2], [0.0, 0.15, 0.0], Coat::Stone));
    let mut walls = vec![
        firm(slab([2.7, 0.30, 1.5], [0.0, 0.43, 0.10], Coat::Red)),
        firm(slab([1.9, 1.34, 0.62], [0.0, 1.22, 0.22], Coat::Petrol)),
        slab([2.06, 0.12, 0.78], [0.0, 1.90, 0.22], Coat::Red),
        slab([2.00, 0.10, 0.72], [0.0, 0.64, 0.22], Coat::Iron),
    ];
    // The picture's frame: red lacquer, brass at its corners.
    let (z, half) = (-0.13, PANEL / 2.0);
    for s in [-1.0, 1.0] {
        let off = s * (half + 0.08);
        walls.push(slab(
            [PANEL + 0.42, 0.15, 0.20],
            [0.0, PANEL_Y + off, z + 0.055],
            Coat::Red,
        ));
        walls.push(slab(
            [0.15, PANEL + 0.02, 0.19],
            [off, PANEL_Y, z + 0.055],
            Coat::Red,
        ));
        for t in [-1.0, 1.0] {
            walls.push(slab(
                [0.24, 0.24, 0.22],
                [off, PANEL_Y + t * (half + 0.08), z + 0.052],
                Coat::Yellow,
            ));
        }
    }
    let mut parts = vec![pfp_panel(did, PANEL, [0.0, PANEL_Y, z])];
    parts.extend(fan());
    parts.extend(altar());
    parts.push(lights());
    parts.extend(walls);
    const PAINT: [(Coat, Coat); 2] = [(Coat::Plum, Coat::Iron), (Coat::Wood, Coat::Red)];
    let mut parts = packed(parts, &PAINT);
    // The slab behind the picture and the ball on the fan's crown stay parts
    // of their own: a monument is told by its parts, not by what is bound.
    parts.push(slab(
        [PANEL + 0.34, PANEL + 0.34, 0.14],
        [0.0, PANEL_Y, z + 0.09],
        Coat::Black,
    ));
    parts.push(boss(
        [0.11, 0.12, 0.11],
        [8, 14],
        along(0.0, REACH + 0.13, 0.04),
        Coat::Yellow,
    ));
    parts.push(footing(3.4, 2.0, [0.0, 0.0], 2.5));
    nest(root, parts)
}

/// Where a point `out` along the blade at `turn` lies, `z` behind or before
/// the fan.
fn along(turn: f32, out: f32, z: f32) -> [f32; 3] {
    [
        PIVOT[0] + out * turn.sin(),
        PIVOT[1] + out * turn.cos(),
        PIVOT[2] + z,
    ]
}

/// Blades of red and black lacquer over each other, a brass tip on each.
fn fan() -> Vec<Generator> {
    let mut parts = Vec::new();
    for i in 0..BLADES {
        let t = i as f32 / (BLADES - 1) as f32;
        let turn = OPEN * (2.0 * t - 1.0);
        let z = 0.045 * (i % 2) as f32 + 0.012 * (i % 3) as f32;
        let coat = [Coat::Red, Coat::Plum][i % 2];
        let spin = quat_z(-turn);
        // Narrow at the pivot, wide at the rim: three steps.
        for (k, (from, to, wide)) in [(0.05, 1.0, 0.16), (0.95, 1.9, 0.33), (1.85, REACH, 0.50)]
            .into_iter()
            .enumerate()
        {
            let size = [wide, to - from, 0.030 - 0.004 * k as f32];
            parts.push(tipped(
                slab(size, along(turn, (from + to) / 2.0, z), coat),
                spin,
            ));
        }
        parts.push(tipped(
            slab(
                [0.36, 0.13, 0.05],
                along(turn, REACH - 0.02, z),
                Coat::Yellow,
            ),
            spin,
        ));
    }
    parts.push(boss([0.17, 0.17, 0.14], [8, 14], PIVOT, Coat::Yellow));
    // Two stays from the plinth hold it.
    for x in [-0.75, 0.75] {
        parts.push(bar(
            [x, 1.5, 0.46],
            [x * 1.25, 3.05, 0.31],
            0.035,
            Coat::Iron,
        ));
    }
    parts
}

/// Before the plinth: a table with incense and oranges, the pots, the cat.
fn altar() -> Vec<Generator> {
    let mut parts = vec![
        firm(slab([1.5, 0.10, 0.44], [0.0, 1.10, -0.36], Coat::Red)),
        slab([1.36, 0.10, 0.36], [0.0, 1.01, -0.35], Coat::Yellow),
        drum(0.10, 0.13, 14, [0.0, 1.215, -0.40], Coat::Yellow),
        drum(0.11, 0.025, 14, [0.0, 1.285, -0.40], Coat::Iron),
    ];
    for x in [-0.62, 0.62] {
        parts.push(slab([0.09, 0.54, 0.34], [x, 0.80, -0.35], Coat::Red));
        for (dx, dy, dz) in [
            (-0.075, 0.0, 0.0),
            (0.075, 0.0, 0.0),
            (0.0, 0.0, -0.10),
            (0.0, 0.10, -0.04),
        ] {
            let at = [x * 0.72 + dx, 1.255 + dy, -0.36 + dz];
            parts.push(boss([0.062; 3], [6, 10], at, Coat::Yellow));
        }
        parts.push(limb(
            &[[x * 0.72, 1.14, -0.38, 0.09], [x * 0.72, 1.21, -0.38, 0.17]],
            [14, 2],
            Coat::Yellow,
        ));
        parts.extend(plant(
            [x * 2.35, 0.30, -0.66],
            0.62,
            Coat::Plum,
            if x < 0.0 { 6 } else { 13 },
        ));
        // A lantern's crook on each side.
        let post = x * 2.42;
        parts.push(bar(
            [post, 0.30, 0.30],
            [post, 2.52, 0.30],
            0.045,
            Coat::Iron,
        ));
        parts.push(bar(
            [post, 2.50, 0.32],
            [post, 2.62, -0.52],
            0.030,
            Coat::Iron,
        ));
    }
    parts.extend(cat([-0.98, 0.575, -0.46], 0.46, -0.3, Coat::Iron));
    parts
}

fn lights() -> Generator {
    let mut lit = Sketch::default();
    // The rim of the fan, front and back, and every third rib.
    let rim = |out: f32, z: f32| -> Vec<[f32; 3]> {
        (0..=16)
            .map(|i| along(OPEN * 1.05 * (i as f32 / 8.0 - 1.0), out, z))
            .collect()
    };
    lit.line(Coat::Magenta, &rim(REACH + 0.10, 0.04), 0.030);
    lit.line(Coat::Acid, &rim(2.18, -0.05), 0.017);
    lit.line(Coat::Cyan, &rim(2.18, 0.145), 0.020);
    for i in 0..5 {
        let turn = OPEN * (i as f32 / 2.0 - 1.0);
        lit.rod(
            Coat::Cyan,
            along(turn, 1.30, -0.05),
            along(turn, REACH, -0.05),
            0.016,
        );
        lit.rod(
            Coat::Magenta,
            along(turn, 0.35, 0.145),
            along(turn, REACH, 0.145),
            0.016,
        );
    }
    for x in [-1.50, 1.50] {
        long_lantern(&mut lit, [x, 2.58, -0.50], 0.17, Coat::Lantern);
    }
    for (dx, up) in [(-0.05, 0.27), (0.0, 0.32), (0.05, 0.25)] {
        lit.rod(
            Coat::Wood,
            [dx * 0.4, 1.26, -0.40],
            [dx, 1.26 + up, -0.40],
            0.006,
        );
        lit.bar(Coat::Lantern, [dx, 1.27 + up, -0.40], [0.02, 0.02, 0.02]);
    }
    // The plinth's back: a crane, for whoever comes from there.
    lit.picture(
        &CRANE,
        [0.0, 1.26, 0.56],
        -1.0,
        0.018,
        [Coat::Cyan, Coat::Magenta, Coat::Acid],
    );
    lit.at([0.0; 3])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalogue::items::util::assert_owner_panel;

    #[test]
    fn carries_exactly_one_square_owner_panel() {
        assert_owner_panel(&CyberpunkMonument, "did:plc:test");
    }
}
