//! Pirate monument - the owner's transom. The stern board of a prize set up
//! on the quay with the room owner's picture where the great cabin's window
//! was, in a gilded frame: two mermaids carry its cornice, the sun looks
//! out of its crown between two lanterns.

use std::f32::consts::PI;

use crate::catalogue::items::util::{
    attach, carried, firm, footing, limb, nest, pfp_panel, quat_y, slab, worn,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::coats::{BLUE, CREAM, Coat, Hue, RED, YELLOW};
use super::figures::{AT_REST, Mark, RAISED, mermaid, parrot, scroll};
use super::fx;
use super::port::{compass, quay};
use super::rig::{bound, coil, rod, ship_lantern};
use super::stern::{PROUD, crown};

pub struct PirateMonument;

impl CatalogueEntry for PirateMonument {
    fn slug(&self) -> &'static str {
        "pirate_monument"
    }
    fn name(&self) -> &'static str {
        "Owner's Transom"
    }
    fn description(&self) -> &'static str {
        "A prize's gilded stern board with the owner's picture in it, two mermaids and two lanterns."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Monument
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Pirate]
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

const QUAY: f32 = 0.40;
/// The picture: its side, its middle's height, its face.
const SIDE: f32 = 1.50;
const MIDDLE: f32 = 2.10;
const FACE: f32 = -0.30;
/// The cornice the mermaids carry.
const CORNICE: f32 = 3.02;

fn build_tree(did: &str) -> Generator {
    let (root, paving) = quay([3.5, 1.7], QUAY);
    let half = 1.06;
    let mut parts = vec![
        paving,
        // The stern's own planks, and the coral plinth under them.
        firm(slab(
            [2.0 * half, CORNICE - QUAY + 0.05, 0.40],
            [0.0, (CORNICE + QUAY) / 2.0, 0.02],
            Coat::Lying(Hue::Blue, 0.17),
        )),
        firm(worn(
            [2.0 * half + 0.24, 0.58, 0.86],
            0.05,
            [0.0, QUAY + 0.27, -0.02],
            Coat::White,
        )),
        slab(
            [2.0 * half + 0.30, 0.10, 0.94],
            [0.0, QUAY + 0.60, -0.02],
            Coat::Plain(Hue::Pink),
        ),
        slab(
            [2.0 * half + 0.02, 0.24, 0.10],
            [0.0, QUAY + 0.80, -0.20],
            Coat::RedScrolls,
        ),
        // The dark behind the picture.
        slab(
            [SIDE + 0.10, SIDE + 0.10, 0.09],
            [0.0, MIDDLE, FACE + 0.055],
            Coat::Dark,
        ),
    ];
    // Its frame: gilt, a red one inside, a knot of scrolls at each corner.
    let r = SIDE / 2.0;
    for e in [-1.0, 1.0] {
        for (off, wide, deep, coat) in [(0.115, 0.15, 0.24, Coat::Gold), (0.030, 0.055, 0.27, RED)]
        {
            parts.push(slab(
                [2.0 * (r + off) + wide, wide, deep],
                [0.0, MIDDLE + e * (r + off), FACE + 0.055],
                coat,
            ));
            parts.push(slab(
                [wide, 2.0 * (r + off) - wide, deep - 0.012],
                [e * (r + off), MIDDLE, FACE + 0.055],
                coat,
            ));
        }
        // The mermaids on their coral stools.
        let x = e * 1.38;
        parts.push(firm(worn(
            [0.56, 0.52, 0.62],
            0.05,
            [x, QUAY + 0.24, -0.18],
            Coat::Coral,
        )));
        let arms = if e > 0.0 {
            [RAISED, AT_REST]
        } else {
            [AT_REST, RAISED]
        };
        parts.extend(mermaid(
            Mark::yawed([x, QUAY + 0.48, -0.18], -0.10 * e, 1.02),
            arms,
            if e > 0.0 { RED } else { YELLOW },
        ));
        // Ribs and a knee behind.
        parts.push(limb(
            &[
                [e * 0.72, QUAY, 0.62, 0.085],
                [e * 0.72, 1.60, 0.40, 0.085],
                [e * 0.72, CORNICE, 0.28, 0.075],
            ],
            [8, 3],
            Coat::Plain(Hue::Oak),
        ));
        parts.extend(ship_lantern(
            [e * 1.48, CORNICE + 0.36, -0.12],
            0.86,
            Some(3.6),
        ));
    }
    parts.push(firm(slab(
        [3.24, 0.30, 0.62],
        [0.0, CORNICE + 0.16, -0.06],
        BLUE,
    )));
    parts.push(slab(
        [3.10, 0.19, 0.05],
        [0.0, CORNICE + 0.155, -0.375],
        Coat::RedScrolls,
    ));
    for (y, over) in [(0.02, 0.03), (0.32, 0.09)] {
        parts.push(slab(
            [3.24 + over, 0.09, 0.66 + over],
            [0.0, CORNICE + y, -0.06],
            Coat::Gold,
        ));
    }
    parts.extend(crown([0.0, CORNICE + 0.35, -0.30], [1.20, 0.98], &PROUD));
    // The parrot that knows whose picture it is.
    parts.extend(parrot(
        Mark::yawed([0.0, CORNICE + 1.40, -0.18], 0.35, 0.95),
        false,
    ));
    // A scroll to each side closes the cornice down to the planks.
    for e in [-1.0, 1.0] {
        parts.push(scroll(
            [e * 1.02, QUAY + 0.36, -0.48],
            [0.17, 0.045],
            if e > 0.0 { PI } else { 0.0 },
            e * 1.3,
            Coat::Gold,
        ));
    }
    // From behind: a compass rose on the planks between their frames.
    parts.extend(carried(
        compass([0.0; 3], 0.56),
        [0.0, 2.05, 0.24],
        quat_y(PI),
        1.0,
    ));
    parts.push(rod([-1.05, 1.18, 0.27], [1.05, 1.18, 0.27], 0.045, CREAM));
    parts.push(rod([-1.05, 2.86, 0.27], [1.05, 2.86, 0.27], 0.045, CREAM));
    parts.extend(coil([1.30, QUAY, 0.48], 0.24, 3));
    let mut parts = bound(parts);
    parts.push(pfp_panel(did, SIDE, [0.0, MIDDLE, FACE]));
    let mut root = nest(root, parts);
    attach(&mut root, footing(3.2, 1.45, [0.0, 0.0], 2.6));
    root.audio = fx::harbour_swell();
    root
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalogue::items::util::assert_owner_panel;

    /// One square picture of the owner, at eye height, nothing before it.
    #[test]
    fn carries_exactly_one_square_owner_panel() {
        assert_owner_panel(&PirateMonument, "did:plc:test");
    }
}
