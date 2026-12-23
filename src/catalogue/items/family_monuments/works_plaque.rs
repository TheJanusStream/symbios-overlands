//! Owner Works Plaque - a family monument for worlds of mills and engines
//! (#1796): Industrial Park and Steampunk (#972).
//!
//! A gable of buff brick, banded in white, on an oxblood plinth, and on its
//! face the sign of both towns, a cogwheel: the room owner's portrait is its
//! boss, in a riveted frame that stands still while the wheel's teeth go
//! round it, driven by a pinion with a handwheel. A lily on an iron stem
//! lights it.
//!
//! See [`civic::monument`](crate::catalogue::items::civic::monument) for the
//! rules this family shares.

use std::f32::consts::{FRAC_PI_2, PI};

use crate::catalogue::items::fx::light::Lamp;
use crate::catalogue::items::steampunk::coats::Coat;
use crate::catalogue::items::steampunk::fittings::handwheel;
use crate::catalogue::items::steampunk::flora::{curl, leaves, lily};
use crate::catalogue::items::steampunk::gears::{Run, Wheel};
use crate::catalogue::items::steampunk::wrought::{P, Wrought, arc};
use crate::catalogue::items::util::{
    bind, block, firm, footing, id_quat, limb, nest, pfp_panel, quat_x, quat_y, slab,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

const PANEL: f32 = 1.5;
const PANEL_Y: f32 = 2.8;
/// The wall: its half width, its shoulder, how thick it is, and its face.
const HALF: f32 = 1.42;
const SHOULDER: f32 = 4.10;
const THICK: f32 = 0.84;
const FACE: f32 = -0.34;
const CLEARANCE: f32 = 2.6;

pub struct WorksPlaqueMonument;

impl CatalogueEntry for WorksPlaqueMonument {
    fn slug(&self) -> &'static str {
        "works_plaque_monument"
    }
    fn name(&self) -> &'static str {
        "Owner Works Plaque"
    }
    fn description(&self) -> &'static str {
        "The owner's portrait at the heart of a turning cogwheel, on a gable of banded brick."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Monument
    }
    // themes() stays empty: a family monument joins its themes' pools
    // through the kindred tables, never as a theme's own.
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[]
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: CLEARANCE,
            min_spawn_dist: 8.0,
        }
    }
    fn build(&self, local_did: &str) -> Generator {
        build_tree(local_did)
    }
}

fn build_tree(did: &str) -> Generator {
    let middle = FACE + THICK / 2.0;
    let mut parts = vec![
        footing(3.7, 2.2, [0.0; 2], CLEARANCE),
        firm(block(
            [2.0 * HALF, SHOULDER - 0.2, THICK],
            [0.0, (SHOULDER + 0.2) / 2.0, middle],
            Coat::Buff,
        )),
    ];
    for (y, high, coat, more) in [
        (0.56, 0.68, Coat::Oxblood, 0.09),
        (0.94, 0.09, Coat::Milk, 0.13),
        (1.72, 0.16, Coat::Milk, 0.030),
        (3.90, 0.16, Coat::Milk, 0.035),
        (SHOULDER, 0.12, Coat::Garnet, 0.10),
        (SHOULDER + 0.10, 0.10, Coat::Milk, 0.15),
    ] {
        parts.push(slab(
            [2.0 * (HALF + more), high, THICK + 2.0 * more],
            [0.0, y, middle],
            coat,
        ));
    }
    let mut iron = Wrought::new();
    // The gable's head: a round pediment of brick in a white hood.
    let top = SHOULDER + 0.14;
    let head = arc([0.0, top - 0.35], 1.12, [0.32, PI - 0.32], 13);
    let mut lunette = Wrought::new();
    lunette.sheet(Coat::Buff, &head, 0.0);
    for z in [FACE + 0.10, FACE + THICK - 0.10] {
        iron.set(&lunette, [0.0, 0.0, z], id_quat());
    }
    iron.strap(
        Coat::Buff,
        &arc([0.0, top - 0.35], 1.10, [0.32, PI - 0.32], 13),
        [0.10; 2],
        THICK - 0.16,
        middle,
    );
    iron.strap(
        Coat::Milk,
        &arc([0.0, top - 0.35], 1.20, [0.27, PI - 0.27], 13),
        [0.13; 2],
        THICK + 0.10,
        middle,
    );
    iron.strap(
        Coat::Blueblack,
        &arc([0.0, top - 0.35], 1.29, [0.25, PI - 0.25], 13),
        [0.06; 2],
        THICK + 0.22,
        middle,
    );
    let cog = Wheel {
        thick: 0.10,
        arms: 5,
        coats: [Coat::Blueblack, Coat::Brass, Coat::Garnet],
    };
    let small = cog.drawn(16, 0.036);
    iron.set(&small, [0.0, top + 0.28, FACE + 0.04], id_quat());
    iron.set(&small, [0.0, top + 0.28, FACE + THICK - 0.04], id_quat());

    // The wheel round the portrait, and the pinion under its shoulder.
    let great = Run::new([0.0, PANEL_Y], 48, 0.052, 5.0);
    let plane = FACE - 0.13;
    parts.push(
        Wheel {
            thick: 0.12,
            arms: 0,
            coats: [Coat::Brass, Coat::Blueblack, Coat::Garnet],
        }
        .on(&great, plane),
    );
    let pinion = great.meshed(12, -0.98);
    parts.push(
        Wheel {
            thick: 0.13,
            arms: 0,
            coats: [Coat::Copper, Coat::Brass, Coat::Steel],
        }
        .on(&pinion, plane),
    );
    let [px, py] = pinion.at;
    iron.drum(
        Coat::Steel,
        [0.045, 0.62],
        [px, py, FACE - 0.18],
        quat_x(FRAC_PI_2),
        0.0,
    );
    iron.set(
        &handwheel(Coat::Garnet, 0.19),
        [px, py, FACE - 0.44],
        id_quat(),
    );

    // The frame that stands still before it: blue-black, riveted in brass.
    parts.push(block(
        [PANEL + 0.34, PANEL + 0.34, 0.10],
        [0.0, PANEL_Y, FACE - 0.28],
        Coat::Blueblack,
    ));
    parts.push(pfp_panel(did, PANEL, [0.0, PANEL_Y, FACE - 0.375]));
    let edge = PANEL / 2.0 + 0.085;
    let ring: [P; 4] = [[-edge, -edge], [edge, -edge], [edge, edge], [-edge, edge]];
    let mut frame = Wrought::new();
    frame.ring(Coat::Blueblack, &ring, 0.17, 0.11, 0.0);
    let inner = edge - 0.075;
    let bead: [P; 4] = [
        [-inner, -inner],
        [inner, -inner],
        [inner, inner],
        [-inner, inner],
    ];
    frame.ring(Coat::Brass, &bead, 0.035, 0.14, 0.0);
    for k in 0..5 {
        let t = (k as f32 - 2.0) / 2.0 * edge;
        for s in [-edge, edge] {
            frame.coin(Coat::Brass, [0.032, 0.17], [s, t, 0.0]);
            if k % 4 != 0 {
                frame.coin(Coat::Brass, [0.032, 0.17], [t, s, 0.0]);
            }
        }
    }
    iron.set(&frame, [0.0, PANEL_Y, FACE - 0.355], id_quat());
    // What carries the frame past the wheel, and the name band under it.
    iron.coin(Coat::Steel, [0.30, 0.40], [0.0, PANEL_Y, FACE - 0.12]);
    iron.block(Coat::Brass, [1.30, 0.24, 0.07], [-0.32, 1.34, FACE - 0.03]);
    iron.block(
        Coat::Blueblack,
        [1.20, 0.15, 0.09],
        [-0.32, 1.34, FACE - 0.03],
    );
    let tendril = curl(Coat::Blueblack, 0.50, 0.034);
    iron.set(&tendril, [HALF - 0.40, SHOULDER + 0.15, middle], id_quat());
    iron.set(
        &tendril,
        [-HALF + 0.40, SHOULDER + 0.15, middle],
        quat_y(PI),
    );
    // The back: the same sign, large and still.
    iron.set(
        &cog.drawn(32, 0.052),
        [0.0, PANEL_Y, FACE + THICK + 0.05],
        id_quat(),
    );
    parts.push(iron.here());

    // The lamp's stem, up the wall's left side and over.
    let foot = [-HALF - 0.28, 0.28, FACE + 0.10];
    let out = |x: f32, y: f32, z: f32, thick: f32| [foot[0] + x, y, foot[2] + z, thick];
    parts.push(limb(
        &[
            out(0.0, 0.24, 0.0, 0.080),
            out(-0.02, 1.5, 0.0, 0.058),
            out(-0.06, 3.2, 0.0, 0.048),
            out(-0.02, 4.5, -0.04, 0.042),
            out(0.22, 5.18, -0.24, 0.036),
            out(0.60, 5.32, -0.55, 0.031),
            out(0.80, 5.10, -0.72, 0.027),
            out(0.81, 4.92, -0.73, 0.024),
        ],
        [8, 3],
        Coat::Blueblack,
    ));
    parts.push(leaves(Coat::Brass, 0.085, 0.42, 6, 0.0).part(foot, id_quat()));
    let [x, y, z, _] = out(0.81, 4.94, -0.73, 0.0);
    parts.extend(lily(
        [x, y, z],
        0.46,
        Coat::Amber,
        Some(Lamp::Bulb { over: 4.4 }),
    ));

    let base = firm(slab([3.8, 0.28, 2.3], [0.0, 0.14, 0.0], Coat::Stone));
    nest(base, bind(parts))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalogue::items::util::assert_owner_panel;

    #[test]
    fn the_portrait_is_the_owners() {
        assert_owner_panel(&WorksPlaqueMonument, "did:plc:owner");
    }
}
