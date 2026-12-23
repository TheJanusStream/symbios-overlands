//! Harbour Gateway - a family gate for the coast (#1796), stood by pirate
//! and resort worlds beside their own. A white coral arch over the quay,
//! banded with sea blue: waves curl along its beam, a scallop opens in its
//! gable, and two dolphins leap to either side of the ship's lantern that
//! lights the way in. A ship's bell hangs from one pier, old guns are its
//! bollards.
//!
//! `themes()` stays empty, as `civic_gateway`'s does: the gate reaches the
//! pirate and coastal resort pools through `kindred_gates`.

use std::f32::consts::PI;

use crate::catalogue::items::pirate::coats::{BLUE, CREAM, Coat, Hue, OAK, TEAL};
use crate::catalogue::items::pirate::figures::{Mark, dolphin, scallop, scroll, starfish};
use crate::catalogue::items::pirate::port::{bollard, quay};
use crate::catalogue::items::pirate::rig::{
    bound, bracket, coil, ring, rod, ship_lantern, turned_up,
};
use crate::catalogue::items::util::{
    attach, cut_round, cylinder_tapered, firm, footing, id_quat, nest, prim, prim_scaled, quat_mul,
    quat_x, quat_y, quat_z, slab, with_cut,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::{Fp3, Generator, GeneratorKind};

pub struct HarbourGateway;

impl CatalogueEntry for HarbourGateway {
    fn slug(&self) -> &'static str {
        "harbour_gateway"
    }
    fn name(&self) -> &'static str {
        "Harbour Gateway"
    }
    fn description(&self) -> &'static str {
        "A white coral arch banded with blue, two dolphins leaping over it round a ship's lantern."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Gateway
    }
    fn footprint(&self) -> Footprint {
        super::gate_footprint()
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// Half the opening between the piers' inner faces (m).
const HALF: f32 = 1.45;
/// The top of the quay they stand on.
const SILL: f32 = 0.36;
/// The underside of the beam, the head of the opening.
const BEAM: f32 = 3.5;
/// A pier's width and depth.
const PIER: [f32; 2] = [0.96, 1.10];
/// The beam's top.
const TOP: f32 = BEAM + 0.80;

/// The pier at the side `e`: white, banded, on a pink foot.
fn pier(e: f32) -> Vec<Generator> {
    let x = e * (HALF + PIER[0] / 2.0);
    let tall = BEAM - SILL + 0.08;
    let mut parts = vec![firm(slab(
        [PIER[0], tall, PIER[1]],
        [x, SILL - 0.03 + tall / 2.0, 0.0],
        Coat::White,
    ))];
    // Trim stands proud of every face but the one toward the way.
    let mut trim = |y: f32, high: f32, proud: f32, coat: Coat| {
        parts.push(slab(
            [PIER[0], high, PIER[1] + 2.0 * proud],
            [x + e * (proud + 0.012), y, 0.0],
            coat,
        ));
    };
    trim(SILL + 0.20, 0.44, 0.07, Coat::Plain(Hue::Pink));
    for y in [1.35, 2.05, 2.75] {
        trim(y, 0.30, 0.030, BLUE);
    }
    trim(BEAM - 0.10, 0.22, 0.09, CREAM);
    parts
}

/// The beam with its waves, the gable with its shell.
fn over() -> Vec<Generator> {
    let wide = 2.0 * (HALF + PIER[0]);
    let mut parts = vec![
        firm(slab(
            [wide - 0.03, TOP - BEAM, PIER[1] - 0.03],
            [0.0, (TOP + BEAM) / 2.0, 0.0],
            Coat::White,
        )),
        slab(
            [wide + 0.22, 0.13, PIER[1] + 0.22],
            [0.0, TOP + 0.02, 0.0],
            CREAM,
        ),
    ];
    for f in [-1.0, 1.0] {
        let z = f * (PIER[1] / 2.0);
        parts.push(slab([wide - 0.25, 0.42, 0.06], [0.0, BEAM + 0.42, z], BLUE));
        parts.push(slab([wide - 0.15, 0.07, 0.10], [0.0, BEAM + 0.20, z], TEAL));
        parts.push(slab(
            [wide - 0.15, 0.07, 0.10],
            [0.0, BEAM + 0.64, z],
            CREAM,
        ));
    }
    for i in 0..6 {
        let x = -1.98 + 0.792 * i as f32;
        parts.push(scroll(
            [x, BEAM + 0.42, -PIER[1] / 2.0 - 0.035],
            [0.165, 0.044],
            3.6,
            1.1,
            CREAM,
        ));
    }
    // The gable: a half round, rimmed, a scallop open in it.
    let half = |r: f32, deep: f32, coat: Coat| {
        prim_scaled(
            with_cut(
                cylinder_tapered(1.0, deep, 28, 0.0, coat.into()),
                [0.5, 1.0],
                [0.0, 1.0],
                0.0,
            ),
            [0.0, TOP + 0.06, 0.0],
            quat_x(PI / 2.0),
            [r, 1.0, r],
        )
    };
    parts.push(half(1.12, 0.62, CREAM));
    parts.push(firm(half(0.98, 0.70, BLUE)));
    for f in [-1.0, 1.0] {
        parts.extend(scallop([0.0, TOP + 0.10, f * 0.38], 0.82, 11));
    }
    parts
}

fn build_tree() -> Generator {
    let (root, paving) = quay([6.4, 2.6], SILL);
    let mut parts = vec![paving];
    for e in [-1.0, 1.0] {
        parts.extend(pier(e));
        // A dolphin leaps in toward the light from either side, out of a
        // curl of water.
        let turn = if e > 0.0 { quat_y(PI) } else { id_quat() };
        parts.extend(dolphin(
            Mark {
                at: [e * 1.56, TOP + 0.66, 0.0],
                turn: quat_mul(turn, quat_z(0.42)),
                size: 0.98,
            },
            Coat::Plain(Hue::Sky),
            CREAM,
        ));
        parts.push(scroll(
            [e * 2.12, TOP + 0.20, -0.02],
            [0.21, 0.085],
            if e > 0.0 { PI } else { 0.0 },
            e * 1.2,
            TEAL,
        ));
        parts.push(bollard([e * 2.78, SILL - 0.02, -0.92], 0.60));
    }
    parts.extend(over());
    parts.extend(ship_lantern([0.0, TOP + 1.14, 0.0], 0.95, Some(4.9)));
    // The harbour bell, on an iron arm out of the left pier's face.
    let (iron, end) = bracket([-1.94, 2.42, -PIER[1] / 2.0 - 0.02], 0.42);
    parts.extend(iron);
    parts.push(cut_round(
        &[
            (0.0, -0.05),
            (0.05, -0.06),
            (0.10, -0.14),
            (0.12, -0.28),
            (0.175, -0.40),
            (0.15, -0.40),
            (0.0, -0.30),
        ],
        14,
        end,
        Coat::Brass,
    ));
    parts.push(rod(
        [end[0], end[1] - 0.28, end[2]],
        [end[0], end[1] - 0.72, end[2]],
        0.012,
        Coat::Rope,
    ));
    parts.push(rod(
        [end[0], end[1] + 0.02, end[2]],
        [end[0], end[1] - 0.08, end[2]],
        0.02,
        Coat::Iron,
    ));
    // A mooring post painted like a buoy, a coil, a star.
    let post = [2.72, SILL - 0.05, 0.88];
    parts.push(firm(ring(
        [post[0], post[1] + 0.52, post[2]],
        0.105,
        1.05,
        CREAM,
    )));
    parts.push(ring([post[0], post[1] + 0.55, post[2]], 0.114, 0.26, BLUE));
    parts.extend(turned_up(
        [post[0], post[1] + 1.03, post[2]],
        &[(0.13, 0.0), (0.13, 0.05), (0.05, 0.14)],
        OAK,
    ));
    parts.extend(coil([-2.70, SILL, 0.80], 0.26, 3));
    parts.extend(starfish([1.95, SILL + 0.01, -1.02], 0.15, 0.5));
    let high = BEAM - SILL + 0.09;
    let mut parts = bound(parts);
    // The veil: its edges lie bedded in the piers, the beam and the quay.
    parts.push(prim(
        GeneratorKind::Gateway {
            size: Fp3([2.0 * HALF + 0.10, high, 0.55]),
        },
        [0.0, SILL - 0.045 + high / 2.0, 0.0],
        id_quat(),
    ));
    let mut gate = nest(root, parts);
    attach(&mut gate, footing(6.0, 2.3, [0.0, 0.0], 3.5));
    gate
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_is_a_family_gate() {
        super::super::assert_family_gate(&HarbourGateway);
    }
}
