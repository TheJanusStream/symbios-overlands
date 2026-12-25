//! Blacksmith - a Medieval secondary building. A smithy open to the street
//! under a long sagging roof of red tiles: a hooded forge with its bellows, an
//! anvil on its block, tongs and shoes along the wall, and a gilded horseshoe
//! hung out on its iron.
//!
//! The forge smokes, sparks and crackles; its fire is the kit's lit hero.

use std::f32::consts::{FRAC_PI_2, PI};

use crate::catalogue::items::fx::light::{Lamp, lit};
use crate::catalogue::items::util::{
    battered, boss, carried, cushion, drum, firm, footing, glow, id_quat, jitter, limb, nest, plus,
    prim, quat_mul, quat_x, quat_y, quat_z, slab, tipped, torus, turning, turns, windblown,
    with_cut, worn,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::carpentry::{Framing, Roof, beam, bracket, corners, finial, framed, knee};
use super::coats::{Coat, FLAME};
use super::fx;
use super::heraldry::{Charge, shield};
use super::stores::{cask, wheel};

/// The floor, the room's half width and depth, and its walls' top.
const FLOOR: f32 = 0.24;
const HALF: [f32; 2] = [2.80, 2.10];
const TOP: f32 = 3.02;
/// The forge's middle, and its hearth's top.
const FORGE: [f32; 3] = [1.55, FLOOR, 1.05];
const HEARTH: f32 = 0.86;

pub struct Blacksmith;

impl CatalogueEntry for Blacksmith {
    fn slug(&self) -> &'static str {
        "blacksmith"
    }
    fn name(&self) -> &'static str {
        "Blacksmith"
    }
    fn description(&self) -> &'static str {
        "An open smithy under sagging red tiles: hooded forge, bellows, anvil and a gilded horseshoe sign."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Medieval]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::MEDIEVAL_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 5.0,
            min_spawn_dist: 30.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// A horseshoe standing in the plane of the front, its heels down.
fn horseshoe(at: [f32; 3], size: f32, coat: Coat) -> Generator {
    let bent = with_cut(
        torus(size * 0.16, size * 0.42, coat.into()),
        [0.36, 1.0],
        [0.0, 1.0],
        0.0,
    );
    let mut part = prim(bent, at, quat_mul(quat_z(-0.44), quat_x(FRAC_PI_2)));
    part.transform.scale = crate::pds::Fp3([1.0, 0.45, 1.0]);
    part
}

/// The forge: a hearth of field stone with its fire, a daub hood on oak, and
/// the chimney that carries it out by the roof.
fn forge() -> Vec<Generator> {
    let [x, y, z] = FORGE;
    let mut parts = vec![
        firm(worn(
            [1.70, HEARTH, 1.45],
            0.06,
            [x, y + HEARTH / 2.0 - 0.02, z],
            Coat::FieldStone,
        )),
        firm(slab([1.80, 0.12, 1.55], [x, y + HEARTH, z], Coat::Dressing)),
        slab(
            [0.62, 0.42, 0.05],
            [x - 0.30, y + 0.32, z - 0.72],
            Coat::Dark,
        ),
    ];
    // Coals in a ring, the hottest in the middle.
    let bed = [x, y + HEARTH + 0.10, z - 0.12];
    let mut fire = lit(
        boss([0.40, 0.17, 0.34], [9, 16], bed, glow(FLAME, 4.0)),
        Lamp::Fire { over: 1.1 },
    );
    fire.audio = fx::fire_crackle();
    parts.push(fire);
    for (i, turn) in turns(16) {
        let out = [0.46 + 0.05 * jitter(i, 1), 0.39 + 0.05 * jitter(i, 2)];
        let at = plus(bed, [out[0] * turn.cos(), -0.02, out[1] * turn.sin()]);
        let size = 0.085 + 0.02 * jitter(i, 3);
        parts.push(tipped(
            cushion(
                [size, size * 0.7, size * 0.9],
                [0.6; 2],
                [5, 8],
                at,
                Coat::Dark,
            ),
            quat_y(turn * 3.0),
        ));
    }
    for i in 0..5 {
        let at = plus(bed, [0.18 * jitter(i, 5), 0.13, 0.16 * jitter(i, 6)]);
        parts.push(cushion(
            [0.075, 0.05, 0.07],
            [0.6; 2],
            [5, 8],
            at,
            Coat::Dark,
        ));
    }
    // The hood gathers the smoke under the chimney.
    let from = y + 2.02;
    parts.push(firm(battered(
        [1.75, 1.35, 1.50],
        [x, from, z],
        [0.52, 0.45],
        0.05,
        Coat::Cream,
    )));
    parts.push(slab([1.90, 0.16, 0.14], [x, from, z - 0.74], Coat::Oak));
    for e in [-1.0, 1.0] {
        parts.push(slab(
            [0.14, 0.15, 1.45],
            [x + e * 0.87, from + 0.01, z],
            Coat::Oak,
        ));
        parts.push(beam(
            [x + e * 0.80, y + HEARTH, z - 0.70],
            [x + e * 0.86, from, z - 0.73],
            [0.11, 0.11],
            Coat::Oak,
        ));
    }
    // The chimney leans a little, as they all do.
    parts.push(firm(worn(
        [0.86, 2.9, 0.82],
        0.05,
        [x, y + 4.45, z + 0.10],
        Coat::FieldStone,
    )));
    parts.push(firm(slab(
        [1.04, 0.14, 1.00],
        [x, y + 5.86, z + 0.10],
        Coat::Dressing,
    )));
    for (px, turn) in [(-0.20, 0.3), (0.20, 1.1)] {
        parts.push(tipped(
            firm(drum(
                0.15,
                0.50,
                10,
                [x + px, y + 6.12, z + 0.10],
                Coat::Tile,
            )),
            quat_y(turn),
        ));
    }
    parts
}

/// The bellows: two boards and a leather lung between them, on a trestle,
/// their nozzle in the hearth.
fn bellows() -> Vec<Generator> {
    let mut parts = Vec::new();
    for (e, coat) in [(-1.0_f32, Coat::Oak), (1.0, Coat::Boards(0.2))] {
        parts.push(tipped(
            cushion(
                [0.58, 0.028, 0.36],
                [0.4, 0.95],
                [6, 18],
                [-0.10, e * 0.15, 0.0],
                coat,
            ),
            quat_z(-e * 0.20),
        ));
    }
    for i in 0..4 {
        let t = i as f32 / 3.0;
        parts.push(cushion(
            [0.55 - 0.03 * t, 0.045, 0.33 + 0.02 * (i % 2) as f32],
            [0.7, 0.95],
            [6, 18],
            [-0.13, -0.10 + 0.066 * i as f32, 0.0],
            Coat::Leather,
        ));
    }
    parts.push(limb(
        &[
            [0.40, 0.0, 0.0, 0.075],
            [0.78, 0.0, 0.0, 0.040],
            [0.98, -0.03, 0.0, 0.032],
        ],
        [8, 2],
        Coat::Iron,
    ));
    for x in [-0.45, 0.20] {
        for e in [-1.0, 1.0] {
            parts.push(beam(
                [x, -0.92, e * 0.34],
                [x, -0.10, e * 0.22],
                [0.07, 0.07],
                Coat::Oak,
            ));
        }
        parts.push(slab([0.06, 0.08, 0.565], [x, -0.17, 0.0], Coat::Oak));
    }
    parts
}

/// An anvil on a banded block, a hammer and a glowing shoe on it, standing
/// on the origin.
fn anvil() -> Vec<Generator> {
    vec![
        firm(drum(0.27, 0.55, 12, [0.0, 0.275, 0.0], Coat::Withy)),
        drum(0.285, 0.05, 12, [0.0, 0.42, 0.0], Coat::Iron),
        worn([0.36, 0.09, 0.27], 0.03, [0.0, 0.58, 0.0], Coat::Iron),
        worn([0.20, 0.13, 0.15], 0.03, [0.0, 0.67, 0.0], Coat::Iron),
        worn([0.48, 0.12, 0.19], 0.02, [0.04, 0.78, 0.0], Coat::Iron),
        slab([0.44, 0.014, 0.17], [0.04, 0.845, 0.0], Coat::Steel),
        limb(
            &[
                [-0.18, 0.79, 0.0, 0.075],
                [-0.36, 0.805, 0.0, 0.050],
                [-0.50, 0.825, 0.0, 0.012],
            ],
            [10, 3],
            Coat::Iron,
        ),
        tipped(
            slab([0.18, 0.075, 0.075], [0.12, 0.889, 0.01], Coat::Iron),
            quat_y(0.8),
        ),
        limb(
            &[[0.12, 0.89, 0.01, 0.017], [0.37, 0.90, 0.26, 0.019]],
            [6, 2],
            Coat::Withy,
        ),
    ]
}

fn build_tree() -> Generator {
    let [x, z] = HALF;
    let floor = firm(worn(
        [2.0 * x + 0.8, FLOOR + 0.05, 2.0 * z + 0.8],
        0.05,
        [0.0, (FLOOR - 0.05) / 2.0, 0.0],
        Coat::Paving,
    ));
    let mut parts = vec![footing(2.0 * x + 0.8, 2.0 * z + 0.8, [0.0, 0.0], 5.0)];
    let tall = TOP - FLOOR;

    // Three daub walls in oak; the front is open between its posts.
    let m = 0.17;
    let back = Framing {
        wide: 2.0 * x,
        tall,
        member: m,
        posts: &[-1.45, 0.0, 1.45],
        rails: &[tall * 0.52],
        knees: &[
            ([-2.72, 0.08], [1.0, 1.0], 1.05),
            ([2.72, 0.08], [-1.0, 1.0], 1.05),
        ],
    };
    parts.extend(carried(
        framed(&back, Coat::Ochre, Coat::Oak),
        [0.0, FLOOR, z],
        quat_y(PI),
        1.0,
    ));
    // The same wall seen from the room, so that it is not bare inside.
    parts.push(slab(
        [2.0 * x - 0.2, 0.13, 0.08],
        [0.0, FLOOR + tall * 0.52, z - 0.22],
        Coat::Oak,
    ));
    let side = Framing {
        wide: 2.0 * z - 0.10,
        tall,
        member: m,
        posts: &[0.0],
        rails: &[tall * 0.52],
        knees: &[
            ([-1.95, tall - 0.08], [1.0, -1.0], 0.95),
            ([1.95, tall - 0.08], [-1.0, -1.0], 0.95),
        ],
    };
    for e in [-1.0, 1.0] {
        parts.extend(carried(
            framed(&side, Coat::Ochre, Coat::Oak),
            [e * x, FLOOR, 0.0],
            quat_y(-e * FRAC_PI_2),
            1.0,
        ));
    }
    parts.extend(corners([0.0, FLOOR, 0.0], [x, z], tall, 0.24, Coat::Oak));
    // The street side: a post in the middle, a great beam, curved knees.
    let mid = -0.55;
    parts.push(firm(slab(
        [0.20, tall, 0.20],
        [mid, FLOOR + tall / 2.0, -z],
        Coat::Oak,
    )));
    parts.push(firm(slab(
        [2.0 * x + 0.5, 0.27, 0.24],
        [0.0, TOP - 0.125, -z - 0.01],
        Coat::Oak,
    )));
    for (px, open, r) in [
        (-x + 0.10, 1.0, 0.72),
        (mid - 0.08, -1.0, 0.72),
        (mid + 0.08, 1.0, 0.72),
        (x - 0.10, -1.0, 0.72),
    ] {
        parts.push(knee(
            [px, TOP - 0.22, -z],
            [open, -1.0],
            r,
            [0.15, 0.14],
            Coat::Oak,
        ));
    }

    // The roof, sagging, with its gables.
    let roof = Roof {
        at: [0.0; 3],
        long: 2.0 * x + 1.0,
        run: 2.72,
        rise: 2.35,
        sag: 0.20,
        thick: 0.13,
    }
    .on_walls(z, TOP);
    parts.extend(roof.slopes(Coat::Tile, false));
    parts.push(roof.ridge(0.11, Coat::Tile));
    parts.extend(roof.barges(Coat::Oak));
    for e in [-1.0, 1.0] {
        parts.extend(roof.gable_end(e, 0.40, [z, TOP - 0.02], Coat::Ochre, Coat::Oak));
        let end = e * (roof.long / 2.0 + 0.03);
        parts.push(finial(
            [end, roof.ridge_at(end) + 0.10, 0.0],
            0.5,
            Coat::Tile,
        ));
    }

    parts.extend(forge());
    parts.extend(carried(
        bellows(),
        [-0.12, FLOOR + 0.94, 1.02],
        id_quat(),
        1.0,
    ));
    parts.extend(carried(
        anvil(),
        [0.55, FLOOR - 0.01, -0.62],
        quat_y(0.35),
        1.0,
    ));

    // A trough to quench in, a cask of shafts, and a wheel to be tyred.
    let trough = [2.18, FLOOR, -0.92];
    parts.push(firm(worn(
        [0.62, 0.46, 1.10],
        0.05,
        plus(trough, [0.0, 0.22, 0.0]),
        Coat::Dressing,
    )));
    parts.push(slab(
        [0.44, 0.03, 0.92],
        plus(trough, [0.0, 0.445, 0.0]),
        Coat::Water,
    ));
    parts.extend(carried(
        cask(0.30, 0.80),
        [-2.25, FLOOR, -1.35],
        quat_y(0.4),
        1.0,
    ));
    for i in 0..5 {
        let lean = [0.13 * jitter(i, 1), 0.13 * jitter(i, 2)];
        let foot = [-2.25 + lean[0], FLOOR + 0.70, -1.35 + lean[1]];
        parts.push(limb(
            &[
                [foot[0], foot[1], foot[2], 0.018],
                [
                    foot[0] + lean[0],
                    foot[1] + 0.85 + 0.12 * jitter(i, 3),
                    foot[2] + lean[1],
                    0.016,
                ],
            ],
            [6, 2],
            if i % 2 == 0 { Coat::Iron } else { Coat::Withy },
        ));
    }
    parts.extend(carried(
        wheel([0.0; 3], 0.55, 10),
        [-x - 0.20, FLOOR + 0.52, -0.95],
        quat_z(0.16),
        1.0,
    ));

    // Shoes and tongs along the back wall's rail.
    let rail = [0.0, FLOOR + tall * 0.52, z - 0.27];
    for i in 0..5 {
        let at = plus(rail, [-2.35 + 0.36 * i as f32, 0.30, 0.02]);
        parts.push(horseshoe(at, 0.26, Coat::Iron));
        parts.push(tipped(
            drum(0.012, 0.12, 5, plus(at, [0.0, 0.10, 0.03]), Coat::Steel),
            quat_x(FRAC_PI_2),
        ));
    }
    for i in 0..5 {
        let hook = plus(rail, [-2.30 + 0.30 * i as f32, 0.0, -0.02]);
        for e in [-1.0, 1.0] {
            parts.push(limb(
                &[
                    [hook[0] + e * 0.05, hook[1] + 0.02, hook[2], 0.012],
                    [hook[0] + e * 0.03, hook[1] - 0.34, hook[2], 0.012],
                    [hook[0] - e * 0.035, hook[1] - 0.50, hook[2], 0.013],
                    [
                        hook[0] - e * 0.004,
                        hook[1] - 0.62 - 0.04 * (i % 2) as f32,
                        hook[2],
                        0.012,
                    ],
                ],
                [5, 2],
                Coat::Iron,
            ));
        }
    }

    // The sign: a gilded shoe swinging from its iron over the street.
    let arm = [-x, TOP - 0.42, -z - 0.10];
    let tip = plus(arm, [0.0, 0.0, -1.05]);
    parts.extend(bracket(arm, tip));
    let pin = plus(arm, [0.0, -0.05, -0.66]);
    let hub = cushion([0.045; 3], [0.4; 2], [6, 8], pin, Coat::Iron);
    let mut sign: Vec<Generator> = [-0.09, 0.09]
        .map(|dz| drum(0.010, 0.16, 5, plus(pin, [0.0, -0.08, dz]), Coat::Iron))
        .to_vec();
    sign.push(slab(
        [0.03, 0.03, 0.24],
        plus(pin, [0.0, -0.03, 0.0]),
        Coat::Iron,
    ));
    let shoe = horseshoe([0.0, -0.36, 0.0], 0.52, Coat::Gold);
    sign.extend(carried(vec![shoe], pin, quat_y(FRAC_PI_2), 1.0));
    parts.push(turning(hub, [0.0, 0.0, 1.0], windblown(9.0), sign));
    parts.extend(shield(
        [mid, TOP - 0.86, -z - 0.10],
        0.62,
        Coat::Vermilion,
        (Charge::Chevron, Coat::Gold),
    ));

    let [fx_x, fx_y, fx_z] = FORGE;
    parts.push(fx::forge_smoke([fx_x, fx_y + 6.5, fx_z + 0.1], 0x510E_DA11));
    parts.push(fx::forge_flame(
        [fx_x, fx_y + HEARTH + 0.24, fx_z - 0.12],
        0xF1A3_0E12,
    ));
    parts.push(fx::forge_sparks([0.55, FLOOR + 0.92, -0.62], 0x0E3B_E012));
    nest(floor, parts)
}
