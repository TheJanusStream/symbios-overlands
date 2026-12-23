//! Owner Marker (#972): the great city's stone for whoever a room belongs
//! to. A stele of limestone in steps, fluted bronze let into it from foot to
//! crown, their picture in a gilt frame under a risen sun, and a clipped
//! hedge and a globe at either side. From behind it is a stele too: the
//! bronze and the sun go right through.
//!
//! See [`civic::monument`](crate::catalogue::items::civic::monument) for the
//! rules this family shares.

use std::f32::consts::PI;

use crate::catalogue::items::fx::light::Lamp;
use crate::catalogue::items::util::{assemble, carried, firm, footing, pfp_panel, quat_y, slab};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::coats::Coat;
use super::ornament::{globe, sunburst};

/// The picture's side, its middle's height, and the plane it hangs in.
const PANEL: f32 = 1.9;
const PANEL_Y: f32 = 2.75;
const PANEL_Z: f32 = -0.50;

pub struct ModernCityMonument;

impl CatalogueEntry for ModernCityMonument {
    fn slug(&self) -> &'static str {
        "modern_city_monument"
    }
    fn name(&self) -> &'static str {
        "Owner Marker"
    }
    fn description(&self) -> &'static str {
        "Stepped limestone stele with the room owner's picture in a gilt frame under a bronze sunburst."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Monument
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::ModernCity]
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 2.4,
            min_spawn_dist: 8.0,
        }
    }

    fn build(&self, local_did: &str) -> Generator {
        let mut parts = vec![
            // Two steps, and the stele on them.
            firm(slab([4.4, 0.20, 2.3], [0.0, 0.10, 0.0], Coat::Flags)),
            firm(slab([3.8, 0.22, 1.7], [0.0, 0.29, 0.0], Coat::Stone)),
        ];
        parts.extend(stele());
        parts.extend(picture(local_did));
        let sun = [0.0, 4.02, -0.42];
        parts.extend(sunburst(1.12, 11, sun, Coat::Bronze));
        parts.extend(carried(
            sunburst(1.12, 11, [0.0; 3], Coat::Bronze),
            [sun[0], sun[1], -sun[2]],
            quat_y(PI),
            1.0,
        ));
        for side in [-1.0, 1.0] {
            parts.extend(beside(side));
        }
        parts.push(footing(4.4, 2.3, [0.0, 0.0], 2.4));
        assemble(parts)
    }
}

/// The stone: a middle and two shoulders on each side, each lower and
/// thinner than the last, bronze between them.
fn stele() -> Vec<Generator> {
    const FOOT: f32 = 0.38;
    let step = |x: f32, [wide, high, deep]: [f32; 3], coat: Coat| {
        firm(slab([wide, high, deep], [x, FOOT + high / 2.0, 0.0], coat))
    };
    let mut parts = vec![
        step(0.0, [2.36, 4.45, 0.76], Coat::Stone),
        step(0.0, [1.50, 4.90, 0.66], Coat::Stone),
        step(0.0, [0.70, 5.24, 0.56], Coat::Stone),
        step(0.0, [2.52, 0.50, 0.94], Coat::Limestone),
    ];
    // Bronze on each step of the head, gilding on the last.
    for (wide, high, deep, coat) in [
        (2.44, 4.45, 0.84, Coat::Bronze),
        (1.58, 4.90, 0.74, Coat::Bronze),
        (0.78, 5.24, 0.64, Coat::Gilt),
    ] {
        parts.push(slab([wide, 0.07, deep], [0.0, FOOT + high, 0.0], coat));
    }
    for side in [-1.0f32, 1.0] {
        parts.push(step(side * 1.27, [0.22, 4.05, 0.60], Coat::Fluted));
        parts.push(step(side * 1.46, [0.20, 3.55, 0.70], Coat::Stone));
        parts.push(slab(
            [0.26, 0.06, 0.76],
            [side * 1.46, FOOT + 3.55, 0.0],
            Coat::Gilt,
        ));
        parts.push(slab(
            [0.24, 0.06, 0.66],
            [side * 1.28, FOOT + 4.05, 0.0],
            Coat::Gilt,
        ));
    }
    // From behind: fluted bronze in the middle of the stone.
    parts.push(slab(
        [1.30, 2.60, 0.08],
        [0.0, FOOT + 2.05, 0.38],
        Coat::Fluted,
    ));
    for y in [0.72, 3.38] {
        parts.push(slab([1.42, 0.07, 0.12], [0.0, FOOT + y, 0.38], Coat::Gilt));
    }
    parts
}

/// The picture on its dark plate, in a gilt frame between two bronze ones.
fn picture(did: &str) -> Vec<Generator> {
    let mut parts = vec![
        slab(
            [PANEL + 0.10, PANEL + 0.10, 0.10],
            [0.0, PANEL_Y, PANEL_Z + 0.07],
            Coat::Black,
        ),
        pfp_panel(did, PANEL, [0.0, PANEL_Y, PANEL_Z]),
    ];
    for (wide, out, coat, proud) in [
        (0.09, 0.045, Coat::Gilt, 0.10),
        (0.12, 0.150, Coat::Bronze, 0.05),
    ] {
        let reach = PANEL / 2.0 + out;
        let z = PANEL_Z + 0.07 - proud / 2.0;
        let deep = 0.16 + proud;
        for side in [-1.0, 1.0] {
            parts.push(firm(slab(
                [wide, 2.0 * reach + wide, deep],
                [side * reach, PANEL_Y, z],
                coat,
            )));
            parts.push(slab(
                [2.0 * reach - wide, wide, deep],
                [0.0, PANEL_Y + side * reach, z],
                coat,
            ));
        }
    }
    parts
}

/// A stone trough with its hedge, a globe on a short post before it.
fn beside(side: f32) -> Vec<Generator> {
    let mut parts = vec![
        firm(slab(
            [0.42, 0.34, 1.40],
            [side * 1.95, 0.35, 0.10],
            Coat::Stone,
        )),
        slab([0.34, 0.42, 1.30], [side * 1.95, 0.70, 0.10], Coat::Leaf),
        firm(slab(
            [0.24, 0.92, 0.24],
            [side * 1.95, 0.64, -0.82],
            Coat::Stone,
        )),
        slab([0.30, 0.06, 0.30], [side * 1.95, 1.12, -0.82], Coat::Gilt),
    ];
    parts.extend(globe(
        0.19,
        [side * 1.95, 1.14, -0.82],
        Some(Lamp::Bulb { over: 1.3 }),
    ));
    parts
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalogue::items::util::assert_owner_panel;

    #[test]
    fn carries_exactly_one_square_owner_panel() {
        assert_owner_panel(&ModernCityMonument, "did:plc:test");
    }
}
