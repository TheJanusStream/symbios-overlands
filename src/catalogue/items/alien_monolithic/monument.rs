//! Owner Glyph Slab - the Alien-Monolithic identity monument (#975).
//!
//! A slab of black glass with a perfect square pushed clean out of it toward
//! whoever comes: the block carries the room owner's likeness, a hair line of
//! light in the gap round it, and from behind one looks into the hole it
//! left, the site's sign at its bottom. The slab's head is cut on the slant
//! and the corner hangs a hand above the cut, light between the two. Writing
//! runs under the likeness, and two claws each hold a star before it.
//!
//! See [`civic::monument`](crate::catalogue::items::civic::monument) for the
//! rules this family shares.

use crate::catalogue::items::fx::light::{Lamp, lit_at};
use crate::catalogue::items::util::{
    attach, bind, cuboid_tapered, footing, glow, id_quat, limb, nest, pfp_panel, prim, quat_mul,
    quat_y, quat_z, solid, wedge,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::GLYPH_CYAN;
use super::cuts::{Ink, cut_block, inks, mirror, plate, satin, seam, star};
use super::relic::{polished, pool};

pub struct AlienMonolithicMonument;

impl CatalogueEntry for AlienMonolithicMonument {
    fn slug(&self) -> &'static str {
        "alien_monolithic_monument"
    }
    fn name(&self) -> &'static str {
        "Owner Glyph Slab"
    }
    fn description(&self) -> &'static str {
        "A black slab with one square block pushed out of its face to carry the room owner's likeness, its corner cut and lifted."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Monument
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::AlienMonolithic]
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 2.6,
            min_spawn_dist: 8.0,
        }
    }
    fn build(&self, local_did: &str) -> Generator {
        build_tree(local_did)
    }
}

const PANEL: f32 = 1.70;
/// The square: its middle, half its side, and half the hole's.
const SQUARE_Y: f32 = 2.98;
const SQUARE: f32 = 0.975;
const HOLE: f32 = 1.0;
/// The slab: half its width and depth, its foot, the lower end of its
/// slanting cut and how high that climbs.
const WIDE: f32 = 1.28;
const DEEP: f32 = 0.33;
const FOOT: f32 = 0.42;
const CUT: f32 = 4.34;
const SLANT: f32 = 1.10;
/// How far the corner hangs over the cut, and how far the square stands out.
const LIFT: f32 = 0.09;
const OUT: f32 = 0.36;

/// Half the slab's head, cut from one side up to the other.
/// The other half is the same piece turned over.
fn corner(up: bool) -> Generator {
    let turn = quat_y(std::f32::consts::FRAC_PI_2);
    let (turn, y) = if up {
        let over = quat_mul(quat_z(std::f32::consts::PI), turn);
        (over, CUT + SLANT * 0.5 + LIFT)
    } else {
        (turn, CUT + SLANT * 0.5)
    };
    prim(
        solid(wedge([DEEP * 2.0, SLANT, WIDE * 2.0], mirror())),
        [0.0, y, 0.0],
        turn,
    )
}

fn build_tree(did: &str) -> Generator {
    let root = cut_block([-1.75, 0.0, -1.10], [1.75, 0.23, 1.00], 0.10, satin());
    let mut parts = vec![
        cut_block([-1.50, 0.22, -0.72], [1.50, FOOT, 0.62], 0.08, polished()),
        // The slab, whole round the hole: its foot, two posts and the head.
        cut_block(
            [-WIDE, FOOT - 0.02, -DEEP],
            [WIDE, SQUARE_Y - HOLE, DEEP],
            0.03,
            mirror(),
        ),
        cut_block(
            [-WIDE, SQUARE_Y + HOLE, -DEEP],
            [WIDE, CUT, DEEP],
            0.03,
            mirror(),
        ),
        corner(false),
        corner(true),
    ];
    for x in [-1.0, 1.0] {
        let ends = [x * WIDE, x * HOLE];
        parts.push(cut_block(
            [ends[0].min(ends[1]), SQUARE_Y - HOLE, -DEEP],
            [ends[0].max(ends[1]), SQUARE_Y + HOLE, DEEP],
            0.03,
            mirror(),
        ));
    }
    // The square pushed out of it, the light round it and the likeness.
    let front = -DEEP - OUT;
    let deep = OUT + DEEP - 0.06;
    parts.push(prim(
        solid(cuboid_tapered(
            [SQUARE * 2.0, SQUARE * 2.0, deep],
            0.0,
            satin(),
        )),
        [0.0, SQUARE_Y, front + deep * 0.5],
        id_quat(),
    ));
    parts.push(prim(
        cuboid_tapered([HOLE * 2.0 + 0.02, HOLE * 2.0 + 0.02, 0.05], 0.0, seam()),
        [0.0, SQUARE_Y, -0.045],
        id_quat(),
    ));
    parts.push(pfp_panel(did, PANEL, [0.0, SQUARE_Y, front - 0.03]));
    // The bottom of the hole, seen from behind, with the sign.
    parts.push(prim(
        cuboid_tapered(
            [HOLE * 2.0 + 0.02, HOLE * 2.0 + 0.02, 0.06],
            0.0,
            polished(),
        ),
        [0.0, SQUARE_Y, 0.008],
        id_quat(),
    ));
    parts.extend(plate(0.80, [0.0, SQUARE_Y, 0.038], false, inks(), pool()));
    // The light the corner hangs on: a sheet along the slant.
    let slope = SLANT.atan2(WIDE * 2.0);
    let mut sheet = prim(
        cuboid_tapered(
            [
                (SLANT * SLANT + 4.0 * WIDE * WIDE).sqrt() - 0.34,
                LIFT * slope.cos() + 0.01,
                DEEP * 2.0 - 0.36,
            ],
            0.0,
            seam(),
        ),
        [0.0, CUT + (SLANT + LIFT) * 0.5, 0.0],
        id_quat(),
    );
    sheet.transform.rotation = quat_z(-slope);
    parts.push(sheet);
    let mut writing = Ink::default();
    writing.lines([0.0, 1.78, -DEEP], [-1.0, 0.0], 7, 2.1, |_| 1.05);
    parts.push(writing.dry(inks()));
    for side in [-1.0, 1.0] {
        let claw = [
            [side * 1.56, 0.15, -0.86, 0.12],
            [side * 1.78, 0.62, -1.02, 0.105],
            [side * 1.84, 1.10, -1.06, 0.075],
            [side * 1.70, 1.50, -0.98, 0.012],
        ];
        parts.push(limb(&claw, [8, 5], polished()));
        let vein = [claw[1], claw[2]]
            .map(|[x, y, z, thick]| [x - side * thick * 0.66, y, z + thick * 0.66, 0.015]);
        parts.push(limb(&vein, [6, 5], glow(GLYPH_CYAN, 2.4)));
    }
    let mut root = nest(root, bind(parts));
    for side in [-1.0, 1.0] {
        let at = [side * 1.60, 1.70, -0.92];
        attach(
            &mut root,
            lit_at(star(0.075, at), Lamp::Bulb { over: 1.7 }, at),
        );
    }
    // Buried footing under the dais, so a terrain-snapped monument shows
    // plinth instead of daylight under its downhill edge.
    attach(&mut root, footing(3.4, 2.0, [0.0, -0.05], 2.6));
    root
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalogue::items::util::assert_owner_panel;

    #[test]
    fn carries_exactly_one_square_owner_panel() {
        assert_owner_panel(&AlienMonolithicMonument, "did:plc:test");
    }
}
