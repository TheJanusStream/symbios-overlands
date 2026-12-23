//! Works Gateway - the gate the Industrial Park and Steampunk share (#972):
//! buff brick piers banded in white under a riveted girder, and on the girder
//! a cogwheel, the sign of both. It turns, and works: a pinion to each side
//! of it winds the chain that holds the barred gate up under the girder.
//! Brass and a curl or two for the one town, blue-black steel for the other.

use std::f32::consts::{FRAC_PI_2, PI};

use crate::catalogue::items::fx::light::Lamp;
use crate::catalogue::items::steampunk::coats::Coat;
use crate::catalogue::items::steampunk::flora::{bracket, curl, lily};
use crate::catalogue::items::steampunk::gears::{Run, Wheel};
use crate::catalogue::items::steampunk::wrought::{Wrought, arc};
use crate::catalogue::items::util::{
    bind, block, firm, footing, id_quat, limb, nest, plus, prim, quat_x, quat_y, slab, turned,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::{Fp3, Generator, GeneratorKind};

pub struct WorksGateway;

impl CatalogueEntry for WorksGateway {
    fn slug(&self) -> &'static str {
        "works_gateway"
    }
    fn name(&self) -> &'static str {
        "Works Gateway"
    }
    fn description(&self) -> &'static str {
        "Banded brick piers under a riveted girder, a turning cogwheel winding up its barred gate."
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
/// Top of the apron.
const FLOOR: f32 = 0.25;
/// The girder, whose underside is the head of the opening.
const GIRDER: [f32; 2] = [3.70, 4.16];
/// The piers: how wide, and where their caps lie.
const WIDE: f32 = 1.10;
const PIER: f32 = 4.42;

fn build_tree() -> Generator {
    let floor = firm(slab(
        [6.8, FLOOR, 2.6],
        [0.0, FLOOR / 2.0, 0.0],
        Coat::Stone,
    ));
    let mut parts = vec![
        footing(6.7, 2.5, [0.0; 2], 3.5),
        slab([2.86, 0.05, 2.2], [0.0, FLOOR, 0.0], Coat::Setts),
        firm(block(
            [2.0 * HALF + 0.6, GIRDER[1] - GIRDER[0], 0.40],
            [0.0, (GIRDER[0] + GIRDER[1]) / 2.0, 0.0],
            Coat::Blueblack,
        )),
    ];
    let mut iron = Wrought::new();
    for y in [GIRDER[0] + 0.045, GIRDER[1] - 0.045] {
        iron.block(Coat::Blueblack, [2.0 * HALF, 0.09, 0.56], [0.0, y, 0.0]);
        for i in 0..12 {
            let x = -1.375 + 0.25 * i as f32;
            iron.coin(Coat::Brass, [0.026, 0.60], [x, y, 0.0]);
        }
    }
    for side in [-1.0, 1.0] {
        parts.extend(pier(side));
        // A curl in the corner under the girder, thin and before the veil.
        let turn = if side < 0.0 { id_quat() } else { quat_y(PI) };
        for z in [-0.34, 0.34] {
            iron.set(
                &bracket(Coat::Blueblack, 0.62, 0.72, 0.050),
                [side * (HALF - 0.01), GIRDER[0] - 0.03, z],
                turn,
            );
        }
    }

    // The sign: a wheel half over the girder, and the two it winds with.
    let plane = -0.40;
    let sign = Run::new([0.0, GIRDER[1] + 0.52], 40, 0.050, 6.0);
    let great = Wheel {
        thick: 0.15,
        arms: 5,
        coats: [Coat::Brass, Coat::Blueblack, Coat::Garnet],
    };
    parts.push(great.on(&sign, plane));
    let small = Wheel {
        thick: 0.13,
        arms: 0,
        coats: [Coat::Copper, Coat::Blueblack, Coat::Brass],
    };
    iron.rod(
        Coat::Steel,
        [0.0, sign.at[1], plane - 0.12],
        [0.0, sign.at[1], 0.42],
        0.07,
        0.0,
    );
    for toward in [-0.52, PI + 0.52] {
        let run = sign.meshed(12, toward);
        parts.push(small.on(&run, plane));
        let [x, y] = run.at;
        let ahead = quat_x(FRAC_PI_2);
        iron.rod(Coat::Steel, [x, y, plane - 0.12], [x, y, 0.30], 0.045, 0.0);
        iron.drum(Coat::Walnut, [0.13, 0.20], [x, y, plane + 0.19], ahead, 0.0);
        // The chain down to the gate.
        let outer = x + 0.10 * x.signum();
        iron.rod(
            Coat::Steel,
            [outer, y, plane + 0.19],
            [outer, GIRDER[0] - 0.25, plane + 0.19],
            0.026,
            0.0,
        );
    }
    // The cradle that carries the wheel's shaft, front and back.
    let cradle = arc([0.0, GIRDER[1] - 0.04], 1.36, [0.06, PI - 0.06], 13);
    for z in [-0.20, 0.20] {
        iron.strap(Coat::Blueblack, &cradle, [0.11; 2], 0.09, z);
        for x in [-0.42, 0.42] {
            iron.strap(
                Coat::Blueblack,
                &[[x, GIRDER[1] - 0.05], [x * 0.18, sign.at[1] + 0.04]],
                [0.085; 2],
                0.07,
                z,
            );
        }
        iron.coin(Coat::Brass, [0.16, 0.13], [0.0, sign.at[1], z]);
    }
    iron.pair(&curl(Coat::Blueblack, 0.62, 0.042), [1.30, GIRDER[1], 0.0]);
    // The gate, wound up: only its spikes hang into the opening's head, and
    // before the veil.
    let z = plane + 0.19;
    iron.block(
        Coat::Blueblack,
        [2.0 * HALF - 0.12, 0.07, 0.07],
        [0.0, GIRDER[0] - 0.05, z],
    );
    iron.block(
        Coat::Blueblack,
        [2.0 * HALF - 0.12, 0.06, 0.06],
        [0.0, GIRDER[0] - 0.26, z],
    );
    for i in 0..12 {
        let x = -1.265 + 0.23 * i as f32;
        iron.rod(
            Coat::Blueblack,
            [x, GIRDER[0], z],
            [x, GIRDER[0] - 0.33, z],
            0.022,
            0.0,
        );
        iron.rod(
            Coat::Brass,
            [x, GIRDER[0] - 0.32, z],
            [x, GIRDER[0] - 0.47, z],
            0.034,
            0.85,
        );
    }
    parts.push(iron.here());

    // The walk-in zone, its edges bedded 4 cm in the piers, the girder and
    // the apron (#1006).
    let high = GIRDER[0] - FLOOR + 0.08;
    parts.push(prim(
        GeneratorKind::Gateway {
            size: Fp3([2.0 * HALF + 0.08, high, 0.36]),
        },
        [0.0, FLOOR - 0.04 + high / 2.0, 0.0],
        id_quat(),
    ));
    nest(floor, bind(parts))
}

/// A pier of buff brick, its plinth oxblood, two white bands round it, and on
/// its cap the stem of a lamp.
fn pier(side: f32) -> Vec<Generator> {
    let x = side * (HALF + WIDE / 2.0);
    let mut parts = vec![firm(block(
        [WIDE, PIER - FLOOR, 1.0],
        [x, (PIER + FLOOR) / 2.0, 0.0],
        Coat::Buff,
    ))];
    // The trim stands proud on three sides, not into the opening.
    for (y, high, coat, more) in [
        (FLOOR + 0.35, 0.70, Coat::Oxblood, 0.07),
        (FLOOR + 0.746, 0.09, Coat::Milk, 0.10),
        (2.30, 0.24, Coat::Milk, 0.035),
        (2.72, 0.12, Coat::Milk, 0.030),
        (PIER - 0.36, 0.14, Coat::Garnet, 0.05),
        (PIER - 0.18, 0.10, Coat::Milk, 0.09),
    ] {
        parts.push(slab(
            [WIDE + more, high, 1.0 + 2.0 * more],
            [x + side * more / 2.0, y, 0.0],
            coat,
        ));
    }
    parts.push(firm(slab(
        [WIDE + 0.30, 0.18, 1.30],
        [x, PIER + 0.04, 0.0],
        Coat::Milk,
    )));
    parts.push(slab(
        [WIDE - 0.10, 0.16, 0.90],
        [x, PIER + 0.18, 0.0],
        Coat::Garnet,
    ));
    let out = quat_y(if side > 0.0 { 0.0 } else { PI });
    let foot = [x, PIER + 0.24, 0.0];
    let at = |x: f32, y: f32, thick: f32| {
        let [x, y, z] = plus(foot, turned(out, [x, y, 0.0]));
        [x, y, z, thick]
    };
    parts.push(limb(
        &[
            at(0.0, -0.04, 0.085),
            at(-0.03, 0.42, 0.058),
            at(0.05, 0.90, 0.048),
            at(0.36, 1.18, 0.042),
            at(0.68, 1.06, 0.036),
            at(0.74, 0.86, 0.032),
        ],
        [8, 3],
        Coat::Blueblack,
    ));
    let mut trim = Wrought::new();
    trim.drum(Coat::Brass, [0.20, 0.07], [0.0, 0.02, 0.0], id_quat(), 0.3);
    trim.drum(
        Coat::Brass,
        [0.085, 0.06],
        [-0.03, 0.44, 0.0],
        id_quat(),
        0.0,
    );
    trim.set(
        &curl(Coat::Blueblack, 0.42, 0.030),
        [0.06, 0.40, 0.0],
        id_quat(),
    );
    parts.push(trim.part(foot, out));
    let [lx, ly, lz, _] = at(0.74, 0.88, 0.0);
    parts.extend(lily(
        [lx, ly, lz],
        0.52,
        Coat::Amber,
        Some(Lamp::Bulb { over: 4.8 }),
    ));
    parts
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_is_a_family_gate() {
        super::super::assert_family_gate(&WorksGateway);
    }
}
