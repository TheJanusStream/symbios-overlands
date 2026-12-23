//! Garden Arch Gateway - a family gate for gardened worlds (#1796), stood
//! by suburban and solarpunk worlds beside their own. A white trellis arch
//! over a brick path, the half round of its top filled like a fanlight with
//! a sunburst of slats, climbing roses up both sides and over it. A picket
//! gate's two leaves stand open before it, a lamp post and a bird house
//! beside them, and lavender grows along the path.
//!
//! `themes()` stays empty, as `civic_gateway`'s does: the gate reaches the
//! suburban and solarpunk pools through `kindred_gates`.

use std::f32::consts::{FRAC_PI_2, PI};

use crate::catalogue::items::fx::light::{Lamp, lit};
use crate::catalogue::items::solarpunk::coats::Coat;
use crate::catalogue::items::solarpunk::plants::{Garden, Plant, outward};
use crate::catalogue::items::suburban::{BRICK_TAN, PORCH_WARM, WOOD_WHITE, brick, wood};
use crate::catalogue::items::util::{
    assemble, bind, boss, cut_round, disc, drum, finish, firm, footing, glow, id_quat, limb, prim,
    quat_y, quat_z, slab, strut, thrown, tipped, worn,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::{Fp3, Generator, GeneratorKind, SovereignMaterialSettings};

pub struct GardenArchGateway;

impl CatalogueEntry for GardenArchGateway {
    fn slug(&self) -> &'static str {
        "garden_arch_gateway"
    }
    fn name(&self) -> &'static str {
        "Garden Arch Gateway"
    }
    fn description(&self) -> &'static str {
        "A white trellis arch in climbing roses with a sunburst in its top, its picket gate open."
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

/// Half the opening between the trellis posts' inner faces (m).
const HALF_OPENING: f32 = 1.44;
/// The posts' centre line out from the path's middle.
const POST_X: f32 = 1.5;
/// Top of the brick path.
const PATH_TOP: f32 = 0.2;
/// Underside of the headers, the head of the opening.
const HEADER_UNDER: f32 = 3.2;
/// Where the front and back posts stand.
const POST_Z: f32 = 0.42;
/// The half round's foot, and how much flatter than a circle it is.
const SPRING: f32 = HEADER_UNDER + 0.13;
const FLAT: f32 = 0.82;

/// White paint with no grain for the thin stuff.
fn paint() -> SovereignMaterialSettings {
    finish(WOOD_WHITE, 0.7, 0.0)
}

fn iron() -> SovereignMaterialSettings {
    finish([0.10, 0.20, 0.15], 0.5, 0.2)
}

fn build_tree() -> Generator {
    let path_z = -0.4;
    let mut parts = vec![firm(slab(
        [3.3, PATH_TOP, 3.0],
        [0.0, PATH_TOP / 2.0, path_z],
        brick(BRICK_TAN),
    ))];
    parts.push(footing(4.9, 2.9, [0.0, path_z], 3.5));
    // Beds with a kerb of brick on both sides of the path.
    for s in [-1.0_f32, 1.0] {
        parts.push(firm(worn(
            [0.86, 0.25, 3.0],
            0.04,
            [s * 2.07, 0.125, path_z + 0.003],
            finish([0.52, 0.27, 0.17], 0.9, 0.0),
        )));
        parts.push(slab(
            [0.66, 0.06, 2.8],
            [s * 2.07, 0.245, path_z],
            Coat::Soil,
        ));
        side(&mut parts, s);
    }
    top(&mut parts);
    lamp_post(&mut parts, [-2.14, PATH_TOP, -1.40]);
    bird_house(&mut parts, [2.14, PATH_TOP, -1.35]);
    parts.push(roses());

    // The walk-in zone in the plane of the centre stiles, its edges bedded
    // 4 cm in the stiles, the centre header and the path (#1006).
    let veil_h = HEADER_UNDER - PATH_TOP + 0.08;
    parts.push(prim(
        GeneratorKind::Gateway {
            size: Fp3([2.0 * HALF_OPENING + 0.08, veil_h, 0.25]),
        },
        [0.0, PATH_TOP - 0.04 + veil_h * 0.5, 0.0],
        id_quat(),
    ));
    assemble(parts)
}

/// One side of the trellis: three posts, a lattice of crossed slats, and the
/// gate's leaf that stands open before it.
fn side(parts: &mut Vec<Generator>, s: f32) {
    let x = s * POST_X;
    let tall = HEADER_UNDER + 0.07 - PATH_TOP;
    let middle = PATH_TOP - 0.02 + tall / 2.0;
    for (z, deep) in [(-POST_Z, 0.12), (0.0, 0.28), (POST_Z, 0.123)] {
        parts.push(firm(slab(
            [0.12, tall, deep],
            [x, middle, z],
            wood(WOOD_WHITE),
        )));
    }
    let mut slats = Vec::new();
    for (from, to) in [(-POST_Z, -0.12_f32), (0.12, POST_Z)] {
        for k in 0..8 {
            let y = 0.36 + 0.36 * k as f32;
            slats.push(strut(
                [x + 0.02, y, from],
                [x + 0.02, y + 0.32, to],
                0.016,
                4,
                paint(),
            ));
            slats.push(strut(
                [x - 0.02, y + 0.32, from],
                [x - 0.02, y, to],
                0.016,
                4,
                paint(),
            ));
        }
    }
    // The leaf: pickets whose heads follow a hanging line.
    let from = -POST_Z - 0.10;
    for y in [PATH_TOP + 0.26, PATH_TOP + 0.66] {
        slats.push(slab(
            [0.035, 0.07, 1.42],
            [x - s * 0.036, y, from - 0.71],
            paint(),
        ));
        slats.push(slab([0.05, 0.05, 0.20], [x, y, from + 0.03], iron()));
    }
    for k in 0..8 {
        let t = k as f32 / 7.0;
        let z = from - 0.06 - 1.30 * t;
        let tall = 1.12 - 0.34 * (PI * t).sin();
        slats.push(slab(
            [0.030, tall, 0.10],
            [x, PATH_TOP + 0.06 + tall / 2.0, z],
            paint(),
        ));
        slats.push(tipped(
            slab(
                [0.024, 0.071, 0.071],
                [x, PATH_TOP + 0.06 + tall, z],
                paint(),
            ),
            crate::catalogue::items::util::quat_x(FRAC_PI_2 / 2.0),
        ));
    }
    parts.extend(bind(slats));
    // A ball on the end of the leaf and on the outer posts.
    let end = from - 0.06 - 1.30;
    parts.push(boss(
        [0.075; 3],
        [7, 10],
        [x, PATH_TOP + 1.27, end],
        Coat::Coral,
    ));
}

/// The headers and the half round over them, with its sunburst.
fn top(parts: &mut Vec<Generator>) {
    for (z, deep) in [(-POST_Z, 0.11_f32), (0.0, 0.27), (POST_Z, 0.113)] {
        parts.push(firm(slab(
            [2.0 * POST_X + 0.36, 0.14, deep],
            [0.0, HEADER_UNDER + 0.07, z],
            wood(WOOD_WHITE),
        )));
    }
    let on = |a: f32, r: f32, z: f32| [r * a.cos(), SPRING + FLAT * r * a.sin(), z];
    for z in [-POST_Z, POST_Z] {
        let rib: Vec<[f32; 4]> = (0..=12)
            .map(|i| {
                let [x, y, z] = on(PI * i as f32 / 12.0, POST_X + 0.05, z);
                // Its feet stand in the header.
                let foot = if i % 12 == 0 { 0.03 } else { 0.0 };
                [x, y - foot, z, 0.068]
            })
            .collect();
        parts.push(limb(&rib, [7, 2], paint()));
    }
    let mut slats = Vec::new();
    // Rafters over the ribs, their ends out in front.
    for i in 1..12 {
        let a = PI * i as f32 / 12.0;
        slats.push(tipped(
            slab(
                [0.05, 0.075, 2.0 * POST_Z + 0.42],
                on(a, POST_X + 0.13, 0.0),
                paint(),
            ),
            quat_z(a),
        ));
    }
    // The sunburst in the front's half round, and the same at the back.
    for z in [-POST_Z, POST_Z] {
        for i in 0..9 {
            let a = PI * (0.07 + 0.86 * i as f32 / 8.0);
            slats.push(strut(
                on(a, 0.30, z),
                on(a, POST_X + 0.02, z),
                0.020,
                5,
                paint(),
            ));
        }
    }
    parts.extend(bind(slats));
    for z in [-1.0_f32, 1.0] {
        let sun = disc(
            0.34,
            0.07,
            20,
            [0.0, SPRING + 0.02, z * (POST_Z + 0.03)],
            Coat::Saffron,
        );
        parts.push(sun);
    }
}

/// A lamp post with a bell of a lantern on a bent arm.
fn lamp_post(parts: &mut Vec<Generator>, [x, y, z]: [f32; 3]) {
    parts.push(firm(cut_round(
        &[
            (0.0, 0.0),
            (0.13, 0.0),
            (0.12, 0.16),
            (0.06, 0.30),
            (0.045, 2.15),
            (0.0, 2.15),
        ],
        10,
        [x, y, z],
        iron(),
    )));
    parts.push(limb(
        &[
            [x, y + 2.05, z, 0.040],
            [x, y + 2.42, z, 0.036],
            [x + 0.10, y + 2.66, z, 0.032],
            [x + 0.28, y + 2.72, z, 0.028],
            [x + 0.40, y + 2.58, z, 0.026],
        ],
        [7, 3],
        iron(),
    ));
    let at = [x + 0.40, y + 2.32, z];
    parts.push(lit(
        thrown(
            &[
                (0.0, 0.17),
                (0.07, 0.16),
                (0.12, 0.0),
                (0.09, -0.15),
                (0.0, -0.18),
            ],
            12,
            at,
            glow(PORCH_WARM, 1.7),
        ),
        Lamp::Bulb { over: 2.3 },
    ));
    parts.push(cut_round(
        &[
            (0.0, 0.32),
            (0.04, 0.29),
            (0.20, 0.10),
            (0.19, 0.08),
            (0.0, 0.13),
        ],
        12,
        at,
        Coat::Coral,
    ));
}

/// A bird house on its pole.
fn bird_house(parts: &mut Vec<Generator>, [x, y, z]: [f32; 3]) {
    parts.push(firm(drum(0.045, 1.75, 8, [x, y + 0.86, z], paint())));
    let turn = quat_y(0.35);
    let mut house = vec![
        slab([0.30, 0.34, 0.28], [0.0, 0.17, 0.0], paint()),
        slab([0.40, 0.035, 0.38], [0.0, 0.0, 0.0], Coat::Turquoise),
        tipped(
            slab([0.34, 0.035, 0.42], [0.115, 0.40, 0.0], Coat::Coral),
            quat_z(-0.80),
        ),
        tipped(
            slab([0.34, 0.032, 0.42], [-0.115, 0.40, 0.0], Coat::Coral),
            quat_z(0.80),
        ),
        tipped(
            slab([0.212, 0.212, 0.27], [0.0, 0.34, 0.0], paint()),
            quat_z(PI / 4.0),
        ),
        strut(
            [0.0, 0.10, -0.12],
            [0.0, 0.10, -0.24],
            0.012,
            5,
            Coat::Honey.into(),
        ),
        strut(
            [0.0, 0.21, -0.10],
            [0.0, 0.21, -0.148],
            0.05,
            10,
            Coat::Shade.into(),
        ),
    ];
    house = crate::catalogue::items::util::carried(house, [x, y + 1.72, z], turn, 1.0);
    parts.extend(bind(house));
}

fn roses() -> Generator {
    let mut bed = Garden::new(127);
    for s in [-1.0_f32, 1.0] {
        // Up the side, thick at the foot and loose above.
        for k in 0..17 {
            let t = k as f32 / 16.0;
            let z = 0.40 * (2.4 * k as f32).sin();
            let at = [s * (POST_X + 0.05), 0.35 + 2.95 * t, z];
            let turn = 90.0 * s + 35.0 * (1.7 * k as f32).cos();
            bed = bed.leaning(Plant::Rose(1.55 - 0.25 * t), at, turn, 66.0);
        }
        for (k, z) in [-1.65_f32, -1.25, -0.85, 0.35, 0.75]
            .into_iter()
            .enumerate()
        {
            let at = [s * (2.02 + 0.09 * (k % 2) as f32), 0.26, z];
            bed = match k % 3 {
                0 => bed.with(Plant::Lavender(1.2), at, 60.0 * k as f32),
                1 => bed.with(Plant::Tuft(1.5), at, 60.0 * k as f32),
                _ => bed.with(Plant::Lavender(1.05), at, 60.0 * k as f32),
            };
        }
        bed = bed
            .with(Plant::Hollyhock(1.7), [s * 2.18, 0.26, 0.55], 90.0 * s)
            .with(Plant::Fern(0.8), [s * 2.08, 0.26, -0.15], 90.0 * s);
    }
    // Over the half round, most on its left shoulder.
    for k in 0..19 {
        let a = 0.10 + 2.95 * (k as f32 / 18.0).powf(0.85);
        let z = 0.42 * (1.9 * k as f32).sin();
        let r = POST_X + 0.14;
        let at = [r * a.cos(), SPRING + FLAT * r * a.sin(), z];
        // Each spray leans off the arch to its own side.
        let turn = if a.cos() > 0.0 { 90.0 } else { -90.0 } + 50.0 * z;
        let lean = (a - FRAC_PI_2).abs().to_degrees().min(80.0);
        bed = bed.leaning(Plant::Rose(1.6), at, turn, lean);
    }
    bed.with(Plant::Butterfly(1.1), [1.45, 2.2, -1.0], outward(-1.2))
        .grown()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_is_a_family_gate() {
        super::super::assert_family_gate(&GardenArchGateway);
    }
}
