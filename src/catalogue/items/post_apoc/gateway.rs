//! Scrap Gate - the Post-Apocalypse gate (#764, redrawn in #972): two cars
//! of the old city stood on their tails, as its people once stood stones,
//! and across them the board of a motorway, whose arrows still point all
//! the ways there are. A zebra crossing leads through. Beans and flowers
//! grow at the feet of both, and jars of light hang under the board.
//!
//! The functional element is the single [`GeneratorKind::Gateway`] zone in
//! the opening - walking into it opens the destination picker listing the
//! room owner's mutual follows. Its edges lie in plain solid parts: the
//! forecourt, a steel plate before either car's underside, and the girder
//! that carries the board. The front is `-Z`.

use std::f32::consts::{FRAC_PI_2, PI};

use crate::catalogue::items::fx::light::{Lamp, lit};
use crate::catalogue::items::util::{
    attach, boss, cushion, drum, firm, footing, id_quat, nest, plus, prim, quat_mul, quat_x,
    quat_y, quat_z, slab, worn,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::{Fp3, Generator, GeneratorKind};
use crate::seeded_defaults::ThemeArchetype;

use super::bodies::{Bonnet, Saloon};
use super::coats::{BONE, CORAL, Coat, Hue, SUN};
use super::fx;
use super::garden::{bush, creeper, flowers, grass, sunflower, tomato};
use super::salvage::{bound, chimes, hub_cap, lights, rod, rubble, tyre};
use super::stencils::{Sign, board, sign, sun};

pub struct PostApocGateway;

impl CatalogueEntry for PostApocGateway {
    fn slug(&self) -> &'static str {
        "post_apoc_gateway"
    }
    fn name(&self) -> &'static str {
        "Scrap Gate"
    }
    fn description(&self) -> &'static str {
        "Two old cars stood on end with a motorway sign laid across them, planted, strung with lamps in jars."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Gateway
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::PostApoc]
    }
    // No prosperity_band: the spawn gate serves poor drifter camps and rich
    // holdouts alike, so it stays band-agnostic and wins the
    // `entries_for(PostApoc, Gateway)` query at any prosperity.
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 3.5,
            min_spawn_dist: 8.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The forecourt's top; the plates' inner faces; the girder's underside.
const FLOOR: f32 = 0.30;
const JAMB: f32 = 1.42;
const HEAD: f32 = 4.24;

const LEFT: Saloon = Saloon {
    paint: Hue::Coral,
    roof: Hue::Bone,
    bonnet: Bonnet::Shut,
    glass: true,
    wheels: [true; 4],
    doors: [Some(Hue::Turquoise), None],
};
const RIGHT: Saloon = Saloon {
    paint: Hue::Turquoise,
    roof: Hue::Bone,
    bonnet: Bonnet::Shut,
    glass: true,
    wheels: [true; 4],
    doors: [None, Some(Hue::Sun)],
};

fn build_tree() -> Generator {
    let root = firm(worn(
        [5.9, 0.40, 2.9],
        0.06,
        [0.0, FLOOR - 0.20, 0.0],
        Coat::Concrete,
    ));
    // What holds the whole up is one part with the footing.
    let mut frame = pillars();
    frame.extend(lintel());
    // The road's crossing leads through.
    for i in 0..5 {
        let x = 1.12 - 0.56 * i as f32;
        frame.push(slab([0.30, 0.02, 2.62], [x, FLOOR + 0.003, 0.0], BONE));
    }
    let mut parts = vec![nest(footing(5.7, 2.7, [0.0, 0.0], 3.5), bound(frame))];
    parts.extend(bound(planting()));

    // The lamp under the board, in a hub cap for a shade.
    let lamp = [0.0, HEAD - 0.12, -0.56];
    parts.extend(bound(vec![
        rod(lamp, [0.0, HEAD + 0.25, -0.44], 0.014, Coat::Iron),
        hub_cap(0.21, plus(lamp, [0.0, -0.05, 0.0]), id_quat()),
    ]));
    parts.push(lit(
        boss(
            [0.10, 0.10, 0.10],
            [8, 14],
            plus(lamp, [0.0, -0.12, 0.0]),
            Coat::Lamp,
        ),
        Lamp::Bulb { over: HEAD - 0.24 },
    ));
    // The signal on top: a traffic light's red, for those far off.
    parts.push(lit(
        boss(
            [0.17, 0.19, 0.17],
            [10, 16],
            [0.0, HEAD + 2.02, -0.02],
            Coat::Signal,
        ),
        Lamp::Beacon { over: 3.0 },
    ));
    // The zone, its edges let into plates, girder and forecourt.
    parts.push(prim(
        GeneratorKind::Gateway {
            size: Fp3([2.0 * JAMB + 0.09, HEAD - FLOOR + 0.16, 0.55]),
        },
        [0.0, (HEAD + FLOOR) / 2.0 + 0.02, 0.0],
        id_quat(),
    ));
    let mut root = nest(root, parts);
    root.audio = fx::desolate_wind();
    attach(&mut root, fx::ash_drift([0.0, 0.7, -1.0], 0x0A57_6A7E));
    root
}

/// The two cars on their tails, roofs outward, each with a steel plate
/// before its underside and struts behind.
fn pillars() -> Vec<Generator> {
    let mut parts = Vec::new();
    for (e, car) in [(1.0, LEFT), (-1.0, RIGHT)] {
        let stand = quat_z(FRAC_PI_2);
        let turn = if e > 0.0 {
            quat_mul(quat_y(PI), stand)
        } else {
            stand
        };
        let at = [e * (JAMB + 0.20), FLOOR + 1.90, 0.0];
        parts.extend(crate::catalogue::items::util::carried(
            car.parts(),
            at,
            turn,
            1.0,
        ));
        parts.push(firm(slab(
            [0.20, HEAD - FLOOR + 0.30, 1.16],
            [e * (JAMB + 0.10), (HEAD + FLOOR) / 2.0 - 0.02, 0.0],
            Coat::Worn(Hue::Bone),
        )));
        // Chevrons on the plate's edges, yellow and black.
        for k in 0..9 {
            let y = FLOOR + 0.36 + 0.44 * k as f32;
            parts.push(slab(
                [0.206, 0.21, 0.03],
                [e * (JAMB + 0.10), y, -0.578],
                if k % 2 == 0 { SUN } else { Coat::Dark },
            ));
        }
        // Earth and stones they are bedded in.
        parts.push(firm(cushion(
            [0.86, 0.34, 0.98],
            [0.9, 0.7],
            [8, 20],
            [e * (JAMB + 1.02), FLOOR, 0.0],
            Coat::Soil,
        )));
        parts.push(rod(
            [e * (JAMB + 0.60), FLOOR - 0.10, 1.32],
            [e * (JAMB + 0.75), HEAD - 1.2, 0.62],
            0.05,
            Coat::Steel,
        ));
    }
    parts
}

/// The girder and the board on it, painted behind as well.
fn lintel() -> Vec<Generator> {
    let y = HEAD + 0.86;
    let mut parts = vec![
        firm(slab(
            [3.90, 0.34, 0.62],
            [0.0, HEAD + 0.17, 0.0],
            Coat::Worn(Hue::Rust),
        )),
        firm(slab(
            [5.30, 1.42, 0.10],
            [0.0, y + 0.06, -0.28],
            Coat::Steel,
        )),
        rod(
            [-1.60, HEAD + 0.30, 0.10],
            [-1.60, HEAD + 1.52, -0.20],
            0.045,
            Coat::Iron,
        ),
        rod(
            [1.60, HEAD + 0.30, 0.10],
            [1.60, HEAD + 1.52, -0.20],
            0.045,
            Coat::Iron,
        ),
        slab([5.10, 0.11, 0.10], [0.0, HEAD + 0.62, -0.19], Coat::Iron),
        slab([5.06, 0.11, 0.10], [0.0, HEAD + 1.36, -0.19], Coat::Iron),
        rod(
            [0.0, HEAD + 1.45, -0.20],
            [0.0, HEAD + 1.90, -0.02],
            0.035,
            Coat::Iron,
        ),
        drum(0.10, 0.10, 12, [0.0, HEAD + 1.86, -0.02], Coat::Iron),
    ];
    parts.extend(board(
        [5.36, 1.48],
        [0.0, y + 0.06, -0.345],
        Coat::Paint(Hue::Way),
    ));
    parts.extend(sun(0.40, [0.10, y + 0.14, -0.381], SUN, CORAL));
    // Its back: a rising sun and two arrows home.
    parts.extend(crate::catalogue::items::util::carried(
        sun(0.56, [0.0; 3], SUN, CORAL),
        [0.0, y + 0.08, -0.222],
        quat_y(PI),
        1.0,
    ));
    for e in [-1.0, 1.0] {
        parts.push(super::stencils::arrow(
            0.92,
            [e * 1.45, y + 0.08, -0.215],
            quat_mul(quat_y(PI), quat_z(-e * FRAC_PI_2)),
            BONE,
        ));
    }
    parts
}

fn planting() -> Vec<Generator> {
    let mut parts = Vec::new();
    for (e, salt) in [(1.0, 1), (-1.0, 3)] {
        let x = e * 2.42;
        let y = FLOOR + 0.26;
        parts.extend(sunflower([x + 0.30 * e, y, -0.62], 1.62, 0.25, -0.15 * e));
        parts.extend(sunflower([x - 0.42 * e, y, -0.72], 1.05, 0.21, 0.2 * e));
        parts.extend(bush([x, y, -0.60], 0.34, 0.46, 9, salt));
        parts.extend(flowers(
            [x - 0.10 * e, FLOOR - 0.01, -0.84],
            0.34,
            0.62,
            9,
            [CORAL, BONE],
            salt,
        ));
        parts.extend(tomato([x + 0.05, y, 0.74], 1.20, 7, salt));
        parts.extend(bush([x + 0.30 * e, y, 0.62], 0.30, 0.42, 8, salt + 1));
        // Up the flank to the board.
        parts.extend(creeper(
            &[
                [0.55 * e, 0.40],
                [0.35 * e, 1.30],
                [0.44 * e, 2.20],
                [0.08 * e, 3.20],
                [-0.16 * e, 4.05],
            ],
            0.42,
            [x - 0.10 * e, FLOOR, -0.70],
            id_quat(),
            salt,
        ));
    }
    parts.extend(lights(
        [JAMB + 0.02, HEAD - 0.04, -0.50],
        [-JAMB - 0.02, HEAD - 0.04, -0.50],
        0.16,
        8,
    ));
    parts.push(chimes([-2.36, HEAD + 0.02, -0.62], 6));
    parts.push(rod(
        [-2.36, HEAD + 0.02, -0.62],
        [-2.36, HEAD + 0.30, -0.33],
        0.012,
        Coat::Dark,
    ));
    // A tyre to sit on, and the way out for those behind.
    parts.push(firm(tyre(0.36, 0.22, [2.42, 0.41, -1.62], id_quat(), SUN)));
    parts.push(cushion(
        [0.30, 0.06, 0.30],
        [0.5, 1.0],
        [6, 18],
        [2.42, 0.53, -1.62],
        Coat::Cloth(Hue::Bone),
    ));
    parts.push(rod(
        [2.42, -0.10, -1.62],
        [2.42, 0.45, -1.62],
        0.10,
        Coat::Dark,
    ));
    parts.push(rod(
        [-2.62, -0.2, -1.40],
        [-2.62, 1.92, -1.40],
        0.034,
        Coat::Steel,
    ));
    parts.extend(sign(
        Sign::Way(0.0),
        0.60,
        [-2.62, 1.68, -1.455],
        quat_y(-0.12),
    ));
    parts.extend(rubble([2.2, FLOOR, 0.9], [0.5, 0.35], 0.24, 5, 2));
    for (i, [x, z]) in [
        [2.95, -1.40],
        [2.95, 0.9],
        [-2.95, -0.9],
        [-2.90, 1.2],
        [1.9, 1.5],
        [-1.9, 1.5],
    ]
    .into_iter()
    .enumerate()
    {
        parts.extend(grass([x, 0.0, z], 0.36 + 0.06 * (i % 2) as f32, i % 3));
    }
    let _ = quat_x(0.0);
    parts
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The functional zone must survive assembly - a gateway without its
    /// `GeneratorKind::Gateway` child is furniture, not a gate.
    #[test]
    fn build_carries_exactly_one_gateway_zone() {
        let g = PostApocGateway.build("");
        fn count_zones(node: &Generator) -> usize {
            let own = matches!(node.kind, GeneratorKind::Gateway { .. }) as usize;
            own + node.children.iter().map(count_zones).sum::<usize>()
        }
        assert_eq!(count_zones(&g), 1);
    }
}
