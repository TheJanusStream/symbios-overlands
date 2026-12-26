//! Owner Daguerreotype - the Steampunk kit's monument (#972): the room
//! owner's portrait in a travelling case of walnut, its doors open on red
//! velvet and brass tendrils, the peacock's fan for its crest. It stands on a
//! tiled pedestal with a clock going behind a round window, wound by its own
//! wheels, and a lily hangs over it for the evening.
//!
//! See [`civic::monument`](crate::catalogue::items::civic::monument) for the
//! rules every monument shares.

use std::f32::consts::{FRAC_PI_2, PI};

use crate::catalogue::items::util::{
    bind, block, firm, footing, id_quat, limb, nest, pfp_panel, plus, quat_mul, quat_y, slab,
    turned,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::making::light::Lamp;
use crate::pds::Generator;
use crate::seeded::ThemeArchetype;

use super::coats::Coat;
use super::fittings::movement;
use super::flora::{bud, curl, fan, leaves, lily};
use crate::catalogue::items::steampunk::coats::Wrought;
use crate::making::wrought::{P, arc};

/// The portrait's side and the height of its middle.
const PANEL: f32 = 1.7;
const PANEL_Y: f32 = 3.15;
/// The case: its half width, its foot and its head, and its face.
const HALF: f32 = 1.16;
const CASE: [f32; 2] = [2.02, 4.28];
const FACE: f32 = -0.30;

pub struct SteampunkMonument;

impl CatalogueEntry for SteampunkMonument {
    fn slug(&self) -> &'static str {
        "steampunk_monument"
    }
    fn name(&self) -> &'static str {
        "Owner Daguerreotype"
    }
    fn description(&self) -> &'static str {
        "The owner's portrait in an open walnut case lined with velvet, a clock in its pedestal."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Monument
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Steampunk]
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

fn build_tree(did: &str) -> Generator {
    let mut parts = vec![footing(4.0, 2.5, [0.0; 2], 2.6)];
    // The pedestal.
    parts.push(firm(slab([3.4, 0.22, 2.0], [0.0, 0.31, 0.0], Coat::Garnet)));
    parts.push(firm(block(
        [2.76, 1.42, 1.24],
        [0.0, 1.10, 0.0],
        Coat::Cream,
    )));
    for (y, high, coat, more) in [
        (0.55, 0.26, Coat::Oxblood, 0.06),
        (0.71, 0.06, Coat::Ivory, 0.09),
        (1.70, 0.18, Coat::Diaper(0.09), 0.025),
        (1.84, 0.08, Coat::Garnet, 0.08),
        (1.93, 0.12, Coat::Ivory, 0.14),
    ] {
        parts.push(slab(
            [2.76 + 2.0 * more, high, 1.24 + 2.0 * more],
            [0.0, y, 0.0],
            coat,
        ));
    }
    // The clock in its front, and the drums of its two weights.
    let (works, far) = movement([0.0, 1.22, -0.72], 0.0205, None);
    parts.extend(works);
    let mut trim = Wrought::new();
    trim.block(
        Coat::Walnut,
        [2.0 * far + 0.78, 0.72, 0.05],
        [0.0, 1.22, -0.625],
    );
    trim.block(
        Coat::Brass,
        [2.0 * far + 0.84, 0.05, 0.12],
        [0.0, 1.58, -0.64],
    );
    trim.block(
        Coat::Brass,
        [2.0 * far + 0.84, 0.05, 0.12],
        [0.0, 0.86, -0.64],
    );
    // Three sides of tiles would be bare: the fan on the back and the sides.
    let sign = fan(0.62, 5, 1.35, 0.0);
    for (turn, z) in [(FRAC_PI_2, -1.40), (-FRAC_PI_2, -1.40), (PI, -0.64)] {
        let turn = quat_y(turn);
        trim.set(&sign, turned(turn, [0.0, 0.88, z]), turn);
    }

    // The case, and in it the portrait on its mat.
    let middle = (CASE[0] + CASE[1]) / 2.0;
    let high = CASE[1] - CASE[0];
    parts.push(firm(block(
        [2.0 * HALF, high, 0.44],
        [0.0, middle, FACE + 0.24],
        Coat::Walnut,
    )));
    for (size, y, z, coat) in [
        (
            [2.0 * HALF - 0.16, high - 0.16, 0.05],
            middle,
            FACE - 0.005,
            Coat::Velvet,
        ),
        (
            [PANEL + 0.30, PANEL + 0.30, 0.06],
            PANEL_Y,
            FACE - 0.030,
            Coat::Brass,
        ),
        (
            [PANEL + 0.14, PANEL + 0.14, 0.06],
            PANEL_Y,
            FACE - 0.045,
            Coat::OldBrass,
        ),
    ] {
        parts.push(block(size, [0.0, y, z], coat));
    }
    parts.push(pfp_panel(did, PANEL, [0.0, PANEL_Y, FACE - 0.115]));
    // A bead round the mat, its corners curled.
    let edge = PANEL / 2.0 + 0.045;
    let ring: [P; 4] = [[-edge, -edge], [edge, -edge], [edge, edge], [-edge, edge]];
    let mut bead = Wrought::new();
    bead.ring(Coat::Brass, &ring, 0.075, 0.09, 0.0);
    for p in ring {
        bead.coin(Coat::Garnet, [0.075, 0.13], [p[0], p[1], 0.0]);
    }
    trim.set(&bead, [0.0, PANEL_Y, FACE - 0.105], id_quat());
    // Its back is inlaid: the fan between tendrils, a brass line round them.
    let mut inlay = Wrought::new();
    let [across, up] = [HALF - 0.14, high / 2.0 - 0.14];
    inlay.ring(
        Coat::Brass,
        &[[-across, -up], [across, -up], [across, up], [-across, up]],
        0.045,
        0.05,
        0.0,
    );
    inlay.set(&fan(0.80, 7, 1.30, 0.0), [0.0, -0.34, -0.02], id_quat());
    let tendril = curl(Coat::Brass, 0.66, 0.034);
    inlay.pair(&tendril, [0.22, -0.98, -0.01]);
    inlay.pair(&tendril, [0.50, 0.42, -0.01]);
    trim.set(&inlay, [0.0, middle, FACE + 0.47], quat_y(PI));
    // Two doors, open: velvet and tendrils on their inner sides.
    let wide = HALF - 0.04;
    let mut door = Wrought::new();
    door.block(Coat::Walnut, [wide, high, 0.10], [wide / 2.0, 0.0, 0.0]);
    door.block(
        Coat::Velvet,
        [wide - 0.16, high - 0.16, 0.13],
        [wide / 2.0, 0.0, 0.0],
    );
    let brass = curl(Coat::Brass, 0.86, 0.040);
    for z in [-0.075, 0.075] {
        door.set(&brass, [wide * 0.40, -0.96, z], id_quat());
        door.set(
            &brass,
            [wide * 0.60, 0.96, z],
            crate::catalogue::items::util::quat_z(PI),
        );
    }
    for y in [-0.7, 0.7] {
        door.rod(
            Coat::Brass,
            [0.0, y - 0.13, 0.0],
            [0.0, y + 0.13, 0.0],
            0.045,
            0.0,
        );
    }
    for (side, open) in [(1.0, 0.62), (-1.0, PI - 0.62)] {
        trim.set(
            &door,
            [side * (HALF + 0.02), middle, FACE + 0.02],
            quat_y(open),
        );
    }
    // The crest: the fan, over a cornice.
    parts.push(firm(slab(
        [2.62, 0.12, 0.74],
        [0.0, CASE[1] + 0.04, FACE + 0.24],
        Coat::Walnut,
    )));
    parts.push(slab(
        [2.74, 0.06, 0.84],
        [0.0, CASE[1] + 0.12, FACE + 0.24],
        Coat::Brass,
    ));
    let top = CASE[1] + 0.15;
    trim.set(
        &fan(0.98, 9, FRAC_PI_2, 0.0),
        [0.0, top, FACE + 0.22],
        id_quat(),
    );
    trim.pair(&curl(Coat::Iron, 0.52, 0.036), [0.98, top, FACE + 0.23]);
    for x in [-1.22, 1.22] {
        parts.extend(bud([x, top, FACE + 0.24], 0.56, Coat::Brass));
    }
    parts.push(trim.here());
    // The stem behind, and its lily over the portrait's shoulder.
    let foot = [1.62, 0.42, 0.62];
    let back = quat_y(2.78);
    let at = |x: f32, y: f32, thick: f32| {
        let [x, y, z] = plus(foot, turned(back, [x, y, 0.0]));
        [x, y, z, thick]
    };
    parts.push(limb(
        &[
            at(-0.02, -0.04, 0.085),
            at(-0.08, 1.4, 0.062),
            at(-0.16, 3.0, 0.050),
            at(-0.06, 4.5, 0.042),
            at(0.36, 5.32, 0.036),
            at(0.92, 5.42, 0.031),
            at(1.22, 5.14, 0.027),
            at(1.25, 4.98, 0.024),
        ],
        [8, 3],
        Coat::Iron,
    ));
    parts.push(leaves(Coat::Brass, 0.09, 0.45, 6, 0.0).part(foot, id_quat()));
    let mut shoot = Wrought::new();
    shoot.set(
        &curl(Coat::Iron, 0.62, 0.032),
        [-0.04, 4.45, 0.0],
        quat_y(PI),
    );
    shoot.strap(
        Coat::Iron,
        &arc([0.42, 4.78], 0.44, [2.4, 0.6], 6),
        [0.030, 0.018],
        0.028,
        0.0,
    );
    parts.push(shoot.part(foot, quat_mul(back, id_quat())));
    let [x, y, z, _] = at(1.25, 5.0, 0.0);
    parts.extend(lily(
        [x, y, z],
        0.50,
        Coat::Amber,
        Some(Lamp::Bulb { over: 4.6 }),
    ));

    let base = firm(slab([4.1, 0.24, 2.6], [0.0, 0.12, 0.0], Coat::Stone));
    nest(base, bind(parts))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalogue::items::util::assert_owner_panel;

    #[test]
    fn the_portrait_is_the_owners() {
        assert_owner_panel(&SteampunkMonument, "did:plc:owner");
    }
}
