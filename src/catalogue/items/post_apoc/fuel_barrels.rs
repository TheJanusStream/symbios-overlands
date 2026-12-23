//! Fuel barrels - a Post-Apocalypse prop: what oil drums are for once the
//! oil is gone (#972). Two stand painted, a fish on one and a hand on the
//! other; one catches the rain from an upturned umbrella; and the end of a
//! fourth has been beaten into a steelpan, its sticks across it.

use std::f32::consts::PI;

use crate::catalogue::items::util::{
    boss, cushion, cut_round, drum, firm, hoop, nest, plus, quat_mul, quat_x, quat_y, quat_z, slab,
    tipped, turned, turns, worn,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::coats::{BONE, CORAL, Coat, Hue, SUN, TURQUOISE};
use super::garden::{flowers, grass};
use super::salvage::{DRUM, bound, oil_drum, rod, stamped, umbrella};
use super::stencils::{fish, hand};

pub struct FuelBarrels;

impl CatalogueEntry for FuelBarrels {
    fn slug(&self) -> &'static str {
        "fuel_barrels"
    }
    fn name(&self) -> &'static str {
        "Fuel Barrels"
    }
    fn description(&self) -> &'static str {
        "Painted oil drums: one fills with rain under an upturned umbrella, one is beaten into a steelpan."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Prop
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::PostApoc]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::POSTAPOC_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 1.2,
            min_spawn_dist: 18.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

fn build_tree() -> Generator {
    let [r, _] = DRUM;
    let mut parts = Vec::new();
    // Two that stand painted.
    let fishy = [-0.72, 0.0, 0.18];
    let handy = [-0.06, 0.0, 0.44];
    let solid = |drums: Vec<Generator>, parts: &mut Vec<Generator>| {
        let mut drums = drums.into_iter();
        parts.extend(drums.next().map(firm));
        parts.extend(drums);
    };
    solid(
        oil_drum(handy, Coat::Worn(Hue::Coral), BONE, false),
        &mut parts,
    );
    solid(
        oil_drum(fishy, Coat::Worn(Hue::Turquoise), SUN, false),
        &mut parts,
    );
    // Pictures lie on a drum in narrow strips; these are small enough flat.
    parts.push(hand(
        0.30,
        plus(handy, [0.0, 0.44, -r - 0.012]),
        quat_z(-0.1),
        CORAL,
    ));
    let look = quat_y(0.35);
    let on = turned(look, [0.0, 0.44, -r - 0.014]);
    parts.extend(fish(0.34, plus(fishy, on), look, Coat::Paint(Hue::Denim)));

    // The rain barrel, open, full to a hand under its rim.
    let rain = [0.66, 0.0, 0.26];
    solid(
        oil_drum(rain, Coat::Worn(Hue::Denim), TURQUOISE, true),
        &mut parts,
    );
    parts.push(drum(
        0.274,
        0.03,
        20,
        plus(rain, [0.0, 0.76, 0.0]),
        Coat::Clear,
    ));
    parts.push(rod(
        plus(rain, [0.0, 0.22, -r + 0.01]),
        plus(rain, [0.0, 0.22, -r - 0.10]),
        0.018,
        Coat::Chrome,
    ));
    parts.push(rod(
        plus(rain, [0.0, 0.225, -r - 0.085]),
        plus(rain, [0.0, 0.16, -r - 0.095]),
        0.016,
        Coat::Chrome,
    ));
    // Upside down over it, its stick up.
    let brolly = umbrella(0.62, [CORAL, BONE], 0.74);
    let over = quat_mul(quat_z(PI), quat_x(0.10));
    parts.extend(stamped(brolly, plus(rain, [0.0, 0.93, 0.02]), over));
    for (_, turn) in turns(3) {
        let (s, c) = (turn + 0.4).sin_cos();
        parts.push(rod(
            plus(rain, [0.29 * c, 0.84, 0.29 * s]),
            plus(rain, [0.33 * c, 1.05, 0.33 * s]),
            0.012,
            Coat::Iron,
        ));
    }

    // The steelpan on a crate, its notes beaten into the bowl.
    let pan = [0.10, 0.0, -0.52];
    let crate_top = 0.44;
    parts.push(firm(worn(
        [0.52, 0.10, 0.46],
        0.01,
        plus(pan, [0.0, crate_top - 0.05, 0.0]),
        Coat::Wood,
    )));
    for x in [-0.22, 0.22] {
        for z in [-0.19, 0.19] {
            parts.push(slab(
                [0.06, 0.40, 0.06],
                plus(pan, [x, 0.19, z]),
                Coat::Wood,
            ));
        }
    }
    for (k, y) in [0.10, 0.24].into_iter().enumerate() {
        for z in [-0.225, 0.225] {
            let coat = if k == 0 { SUN } else { Coat::Wood };
            parts.push(slab(
                [0.50 + 0.01 * k as f32, 0.10, 0.02],
                plus(pan, [0.0, y, z]),
                coat,
            ));
        }
    }
    let bowl = [
        (0.0, 0.05),
        (0.12, 0.06),
        (0.24, 0.12),
        (0.29, 0.21),
        (0.302, 0.22),
        (0.306, 0.20),
        (0.292, 0.17),
        (0.292, 0.0),
        (0.0, 0.0),
    ];
    let tipped_pan = quat_x(-0.14);
    let seat = plus(pan, [0.0, crate_top - 0.02, 0.0]);
    parts.push(tipped(cut_round(&bowl, 24, seat, Coat::Steel), tipped_pan));
    for (i, turn) in turns(6) {
        let note = [0.19 * turn.cos(), 0.098, 0.19 * turn.sin()];
        let coat = if i % 2 == 0 {
            SUN
        } else {
            Coat::Paint(Hue::Zinc)
        };
        parts.push(tipped(
            boss(
                [0.055, 0.020, 0.055],
                [6, 12],
                plus(seat, turned(tipped_pan, note)),
                coat,
            ),
            quat_mul(tipped_pan, quat_mul(quat_y(-turn), quat_z(0.42))),
        ));
    }
    parts.push(tipped(
        hoop(
            [0.303, 0.012],
            [5, 24],
            plus(seat, turned(tipped_pan, [0.0, 0.10, 0.0])),
            CORAL,
        ),
        tipped_pan,
    ));
    for (e, coat) in [(-1.0, CORAL), (1.0, TURQUOISE)] {
        let from = plus(seat, [0.30 * e, 0.222, -0.14]);
        let to = plus(seat, [-0.10 * e, 0.146, 0.12 + 0.05 * e]);
        parts.push(rod(from, to, 0.012, Coat::Wood));
        parts.push(rod(
            to,
            [0, 1, 2].map(|k| to[k] + 0.14 * (from[k] - to[k])),
            0.022,
            coat,
        ));
    }

    // A petrol can that has become a vase.
    let can = [-0.62, 0.0, -0.44];
    let turn = quat_y(0.5);
    let up = |x: f32, y: f32, z: f32| plus(can, turned(turn, [x, y, z]));
    parts.push(tipped(
        cushion(
            [0.17, 0.21, 0.085],
            [0.25; 2],
            [8, 20],
            up(0.0, 0.20, 0.0),
            SUN,
        ),
        turn,
    ));
    for lean in [-0.72, 0.72] {
        parts.push(tipped(
            slab(
                [0.36, 0.03, 0.022],
                up(0.0, 0.20, -0.082),
                Coat::Paint(Hue::Rust),
            ),
            quat_mul(turn, quat_z(lean)),
        ));
    }
    parts.push(rod(up(-0.08, 0.40, 0.0), up(0.06, 0.46, 0.0), 0.014, SUN));
    parts.push(rod(
        up(0.10, 0.38, 0.0),
        up(0.13, 0.46, 0.0),
        0.030,
        Coat::Iron,
    ));
    parts.extend(flowers(
        up(0.12, 0.44, 0.0),
        0.06,
        0.24,
        4,
        [CORAL, BONE],
        2,
    ));

    for (i, [x, z]) in [
        [-1.02, 0.10],
        [-0.36, 0.14],
        [0.98, 0.10],
        [0.34, 0.50],
        [-0.40, -0.42],
    ]
    .into_iter()
    .enumerate()
    {
        parts.extend(grass([x, 0.0, z], 0.22 + 0.04 * (i % 2) as f32, i % 3));
    }
    let root = parts.remove(0);
    nest(root, bound(parts))
}
