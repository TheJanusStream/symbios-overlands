//! Owner Site Board - the Industrial-Park identity monument (#975): the room
//! owner's portrait at the hub of a great blue cogwheel, two small ones of
//! copper and steel in mesh with it, on a plinth of buff brick with round
//! ends. A green enamel lamp leans over the wheel from behind.
//!
//! See [`civic::monument`](crate::catalogue::items::civic::monument) for the
//! rules this family shares.

use crate::catalogue::items::fx::light::Lamp;
use crate::catalogue::items::util::{
    bind, cut_round, firm, footing, id_quat, limb, nest, pfp_panel, quat_z, slab,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::coats::Coat;
use super::fittings::{cog, collar, rod, shade};

/// The portrait's side, and the hub of the wheel it stands in.
const PANEL: f32 = 1.9;
const HUB: [f32; 3] = [0.0, 3.0, 0.0];
/// The great wheel: to its teeth's tips, and half its depth.
const WHEEL: f32 = 1.78;
const DEEP: f32 = 0.17;
/// The top of the plinth.
const PLINTH: f32 = 1.42;

pub struct IndustrialParkMonument;

impl CatalogueEntry for IndustrialParkMonument {
    fn slug(&self) -> &'static str {
        "industrial_park_monument"
    }
    fn name(&self) -> &'static str {
        "Owner Site Board"
    }
    fn description(&self) -> &'static str {
        "The room owner's portrait at the hub of a great blue cogwheel, on a brick plinth under a green lamp."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Monument
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::IndustrialPark]
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 2.7,
            min_spawn_dist: 8.0,
        }
    }
    fn build(&self, local_did: &str) -> Generator {
        build_tree(local_did)
    }
}

/// The plinth: brick between two round ends, a blue stripe, a white cap.
fn plinth() -> Vec<Generator> {
    let mut out = Vec::new();
    let half = 1.25;
    for (from, to, r, coat) in [
        (0.20, PLINTH - 0.14, 0.52, Coat::Buff),
        (0.20, 0.36, 0.58, Coat::Oxblood),
        (0.86, 1.02, 0.545, Coat::Blue),
        (PLINTH - 0.14, PLINTH, 0.60, Coat::White),
    ] {
        let high = to - from;
        let part = slab(
            [2.0 * half, high, 2.0 * r],
            [0.0, (from + to) / 2.0, 0.0],
            coat,
        );
        out.push(firm(part));
        for x in [-half, half] {
            // Its round ends stand a hair over the brick between them.
            let end = cut_round(
                &[
                    (0.0, -0.005),
                    (r, -0.005),
                    (r, high + 0.005),
                    (0.0, high + 0.005),
                ],
                20,
                [x, from, 0.0],
                coat,
            );
            out.push(firm(end));
        }
    }
    out
}

fn build_tree(did: &str) -> Generator {
    let pad = firm(slab([3.8, 0.22, 1.7], [0.0, 0.11, 0.0], Coat::Setts));
    let mut parts = vec![footing(3.7, 1.6, [0.0, 0.0], 2.7)];
    parts.extend(plinth());

    // The wheel, a white ring on it to both sides, and the dark board the
    // portrait is framed on.
    let [x, y, z] = HUB;
    let axis = [0.0, 0.0, 1.0];
    parts.push(cog(HUB, [WHEEL, 2.0 * DEEP], 16, id_quat(), Coat::Blue));
    parts.push(collar(HUB, axis, [1.46, 2.0 * DEEP + 0.06], Coat::White));
    parts.push(collar(HUB, axis, [1.38, 2.0 * DEEP + 0.10], Coat::Steel));
    let face = z - DEEP - 0.05;
    parts.push(firm(slab(
        [PANEL + 0.10, PANEL + 0.10, 0.10],
        [x, y, face - 0.02],
        Coat::Steel,
    )));
    for side in [-1.0, 1.0] {
        let edge = PANEL / 2.0 + 0.045;
        parts.push(slab(
            [0.09, PANEL + 0.20, 0.16],
            [x + side * edge, y, face - 0.03],
            Coat::Yellow,
        ));
        parts.push(slab(
            [PANEL + 0.02, 0.09, 0.15],
            [x, y + side * edge, face - 0.03],
            Coat::Yellow,
        ));
    }
    // Its back: a hub cap and eight bolts in a ring.
    let back = z + DEEP + 0.05;
    parts.push(collar(
        [x, y, back + 0.05],
        axis,
        [0.52, 0.14],
        Coat::Bright,
    ));
    parts.push(collar([x, y, back + 0.09], axis, [0.30, 0.16], Coat::Red));
    for i in 0..8 {
        let a = std::f32::consts::FRAC_PI_4 * (i as f32 + 0.5);
        let at = [x + 0.95 * a.cos(), y + 0.95 * a.sin(), back + 0.03];
        parts.push(collar(at, axis, [0.10, 0.10], Coat::Yellow));
    }
    // Two small wheels in mesh with it, on the plinth.
    for (side, coat) in [(-1.0, Coat::Copper), (1.0, Coat::Bright)] {
        let hub = [side * 1.36, y - 1.52, z];
        parts.push(cog(hub, [0.44, 0.215], 7, quat_z(side * 0.13), coat));
        parts.push(collar(hub, axis, [0.17, 0.34], Coat::Steel));
        parts.push(collar(hub, axis, [0.08, 0.42], Coat::Yellow));
    }

    // The lamp: a mast behind the wheel, bent over it.
    let head = [0.0, 5.02, -0.62];
    parts.push(limb(
        &[
            [0.0, PLINTH - 0.1, 0.40, 0.055],
            [0.0, 3.2, 0.40, 0.050],
            [0.0, 4.9, 0.38, 0.045],
            [0.0, 5.45, 0.12, 0.040],
            [0.0, 5.62, -0.28, 0.036],
            [0.0, 5.48, -0.58, 0.034],
            [0.0, 5.34, -0.62, 0.034],
        ],
        [8, 3],
        Coat::Steel,
    ));
    parts.push(rod([0.0, 4.2, 0.40], [0.0, 4.2, 0.1], 0.04, Coat::Steel));
    parts.extend(shade(
        head,
        0.36,
        Some(Lamp::Street {
            over: head[1] - 0.2,
        }),
    ));

    let mut parts = bind(parts);
    parts.push(pfp_panel(did, PANEL, [x, y, face - 0.08]));
    nest(pad, parts)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalogue::items::util::assert_owner_panel;

    #[test]
    fn carries_exactly_one_square_owner_panel() {
        assert_owner_panel(&IndustrialParkMonument, "did:plc:test");
    }
}
