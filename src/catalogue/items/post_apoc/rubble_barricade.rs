//! Rubble barricade - a Post-Apocalypse secondary of its poor end: the road
//! block at the edge of a camp that has nothing worth taking and is glad of
//! visitors (#972). Two concrete barriers of the old motorway carry the
//! hands of everybody who lives behind them; between them the bar of a
//! level crossing lifts; the rubble at either end has been given earth and
//! is in flower. A bedstead and a bathtub do the rest.

use std::f32::consts::{FRAC_PI_2, PI};

use crate::catalogue::items::util::{
    battered, boss, cone, cushion, drum, firm, footing, id_quat, jitter, plus, prim, quat_mul,
    quat_x, quat_y, quat_z, slab, tipped, turned,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::coats::{BONE, CORAL, Coat, DENIM, Hue, SUN, TURQUOISE};
use super::garden::{bush, flowers, grass, lettuce, sunflower, tomato};
use super::salvage::{bathtub, car_door, chimes, pot, rod, rubble, stamped, tyre};
use super::stencils::{Sign, hand, sign};
use super::yard::{G, stood, yard};

pub struct RubbleBarricade;

impl CatalogueEntry for RubbleBarricade {
    fn slug(&self) -> &'static str {
        "rubble_barricade"
    }
    fn name(&self) -> &'static str {
        "Rubble Barricade"
    }
    fn description(&self) -> &'static str {
        "Road block of painted concrete barriers and rubble in flower, with a striped bar that lifts for friends."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::PostApoc]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::POSTAPOC_POOR
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 4.0,
            min_spawn_dist: 26.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

fn build_tree() -> Generator {
    let mut whole = Vec::new();
    whole.extend(barrier(
        [1.80, G, -0.20],
        0.10,
        &[(0.72, CORAL), (0.08, SUN), (-0.56, DENIM)],
    ));
    whole.extend(barrier(
        [-1.92, G, 0.06],
        -0.12,
        &[(0.60, TURQUOISE), (-0.10, CORAL), (-0.70, SUN)],
    ));
    whole.extend(heap([3.05, G, 0.25], 1));
    whole.extend(heap([-3.15, G, 0.35], 2));
    stood(
        yard([4.0, 2.1]),
        footing(6.4, 3.3, [0.0, 0.0], 4.0),
        whole,
        vec![bar(), bedstead(), tub(), post(), edge()],
    )
}

/// A motorway's barrier two metres long: a broad foot, a narrow head, and
/// hands on its face, each at its place along it.
fn barrier(at: [f32; 3], yaw: f32, hands: &[(f32, Coat)]) -> Vec<Generator> {
    let turn = quat_y(yaw);
    let on = |x: f32, y: f32, z: f32| plus(at, turned(turn, [x, y, z]));
    let stand = |part: Generator| firm(tipped(part, turn));
    let mut parts = vec![
        stand(slab([2.10, 0.30, 0.66], on(0.0, 0.08, 0.0), Coat::Concrete)),
        stand(battered(
            [2.08, 0.24, 0.64],
            on(0.0, 0.21, 0.0),
            [0.0, 0.46],
            0.02,
            Coat::Concrete,
        )),
        stand(battered(
            [2.06, 0.62, 0.35],
            on(0.0, 0.42, 0.0),
            [0.0, 0.30],
            0.02,
            Coat::Concrete,
        )),
    ];
    // A stripe of paint along its foot, yellow and black by turns.
    for i in 0..8 {
        let coat = if i % 2 == 0 { SUN } else { Coat::Dark };
        let x = 0.92 - 0.262 * i as f32;
        parts.push(tipped(
            slab([0.255, 0.13, 0.02], on(x, 0.10, -0.333), coat),
            turn,
        ));
    }
    for (i, (x, coat)) in hands.iter().enumerate() {
        // The face leans back as it rises.
        let lean = quat_mul(turn, quat_mul(quat_x(0.085), quat_z(0.35 * jitter(i, 3))));
        let place = on(*x, 0.71 + 0.03 * jitter(i, 1), -0.168);
        parts.push(hand(0.40, place, lean, *coat));
    }
    parts
}

/// Rubble with rods sticking out of it, earth between and flowers on top.
fn heap([x, y, z]: [f32; 3], salt: usize) -> Vec<Generator> {
    let mut parts = vec![firm(cushion(
        [0.98, 0.62, 0.86],
        [0.95, 0.85],
        [10, 20],
        [x, y - 0.02, z],
        Coat::Ground,
    ))];
    // Broken slabs lean on it all round.
    for i in 0..9 {
        let turn = 0.70 * i as f32 + salt as f32;
        let out = 0.84 + 0.10 * jitter(i, salt);
        let size = [
            0.62 + 0.16 * jitter(i, salt + 1),
            0.17 + 0.03 * jitter(i, salt + 2),
            0.46 + 0.10 * jitter(i, salt + 3),
        ];
        let at = [
            x + out * turn.cos(),
            y + 0.27 + 0.09 * jitter(i, salt + 4),
            z + 0.9 * out * turn.sin(),
        ];
        let lean = quat_mul(quat_y(-turn), quat_z(-0.72 + 0.12 * jitter(i, salt + 5)));
        parts.push(tipped(
            slab(
                size,
                at,
                [BONE, Coat::Paint(Hue::Rust), Coat::Broken, TURQUOISE, BONE][i % 5],
            ),
            lean,
        ));
    }
    for i in 0..4 {
        let turn = 1.7 * i as f32 + 0.6;
        let foot = [x + 0.30 * turn.cos(), y + 0.35, z + 0.30 * turn.sin()];
        let tip = plus(
            foot,
            [
                0.22 * turn.cos(),
                0.72 + 0.10 * jitter(i, 7),
                0.22 * turn.sin(),
            ],
        );
        parts.push(rod(foot, tip, 0.014, Coat::Paint(Hue::Rust)));
    }
    let top = [x, y + 0.56, z];
    parts.extend(flowers(
        plus(top, [0.10, -0.03, -0.18]),
        0.40,
        0.36,
        12,
        [CORAL, SUN],
        salt,
    ));
    parts.extend(bush(plus(top, [-0.20, -0.04, 0.12]), 0.30, 0.46, 9, salt));
    parts.extend(sunflower(
        plus(top, [0.20 - 0.16 * salt as f32, -0.05, 0.20]),
        1.05,
        0.22,
        0.3 - 0.2 * salt as f32,
    ));
    parts.extend(rubble([x, y, z - 0.30], [0.95, 0.75], 0.26, 8, salt + 3));
    parts
}

/// The bar of a level crossing between the barriers, half lifted, its
/// weight a gas bottle.
fn bar() -> Vec<Generator> {
    let pivot = [0.62, G + 1.02, -0.42];
    let lift = 0.20;
    let along = |t: f32| plus(pivot, [-t * f32::cos(lift), t * f32::sin(lift), 0.0]);
    let turn = quat_z(-lift);
    let mut parts = vec![
        firm(slab(
            [0.24, 1.16, 0.22],
            [pivot[0], G + 0.56, -0.24],
            Coat::Worn(Hue::Turquoise),
        )),
        slab(
            [0.34, 0.10, 0.34],
            [pivot[0], G + 0.05, -0.24],
            Coat::Concrete,
        ),
        tipped(
            drum(0.085, 0.24, 14, plus(pivot, [0.0, 0.0, 0.04]), Coat::Steel),
            quat_x(FRAC_PI_2),
        ),
    ];
    for i in 0..8 {
        let t = -0.42 + 0.30 * i as f32;
        let coat = if i % 2 == 0 { BONE } else { CORAL };
        let thick = 0.105 - 0.003 * i as f32;
        parts.push(tipped(
            slab([0.302, thick, 0.05], along(t + 0.15), coat),
            turn,
        ));
    }
    // The gas bottle on its short end.
    let weight = plus(along(-0.40), [0.0, -0.20, 0.0]);
    parts.push(drum(0.125, 0.30, 16, weight, SUN));
    parts.push(boss(
        [0.124, 0.07, 0.124],
        [6, 14],
        plus(weight, [0.0, 0.15, 0.0]),
        SUN,
    ));
    parts.push(rod(
        plus(weight, [0.0, 0.18, 0.0]),
        along(-0.40),
        0.020,
        Coat::Iron,
    ));
    // A bell to ring, and a lamp's red glass at the tip.
    let tip = along(1.94);
    parts.push(rod(tip, plus(tip, [0.0, -0.16, 0.0]), 0.010, Coat::Dark));
    parts.push(prim(
        cone(0.075, 0.13, 14, Coat::Chrome.into()),
        plus(tip, [0.0, -0.20, 0.0]),
        id_quat(),
    ));
    parts
}

/// An iron bedstead for a gate leaf, beans up its bars.
fn bedstead() -> Vec<Generator> {
    let [x, z] = [-0.72, 0.52];
    let mut parts = Vec::new();
    for e in [-0.62, 0.62] {
        parts.push(rod([x + e, G - 0.10, z], [x + e, G + 1.12, z], 0.032, SUN));
        parts.push(boss(
            [0.055; 3],
            [8, 12],
            [x + e, G + 1.15, z],
            Coat::Chrome,
        ));
    }
    for y in [0.36, 0.98] {
        parts.push(rod([x - 0.62, G + y, z], [x + 0.62, G + y, z], 0.022, SUN));
    }
    for i in 0..6 {
        let dx = -0.50 + 0.20 * i as f32;
        parts.push(rod(
            [x + dx, G + 0.36, z],
            [x + dx, G + 0.98, z],
            0.012,
            SUN,
        ));
    }
    parts.extend(tomato([x - 0.30, G, z + 0.10], 1.05, 6, 2));
    parts.extend(tomato([x + 0.30, G, z + 0.12], 0.95, 6, 5));
    parts
}

fn tub() -> Vec<Generator> {
    let at = [1.55, G, -1.12];
    let mut parts = crate::catalogue::items::util::carried(
        bathtub(TURQUOISE, Coat::Soil),
        at,
        quat_y(0.16),
        0.92,
    );
    let bed = plus(at, [0.0, 0.60, 0.0]);
    parts.extend(lettuce(plus(bed, [-0.42, 0.0, 0.04]), 0.20, 1));
    parts.extend(lettuce(plus(bed, [0.0, 0.0, -0.04]), 0.22, 3));
    parts.extend(flowers(
        plus(bed, [0.40, 0.0, 0.0]),
        0.20,
        0.34,
        7,
        [Coat::Paint(Hue::Rose), BONE],
        2,
    ));
    // The door of a car against the other barrier: somebody's bench back.
    parts.extend(stamped(
        car_door(Coat::Worn(Hue::Denim), None),
        [-2.85, G + 0.50, -0.86],
        quat_mul(quat_y(-0.20), quat_x(0.24)),
    ));
    parts.push(firm(tyre(
        0.33,
        0.21,
        [-1.05, G + 0.10, -0.98],
        id_quat(),
        CORAL,
    )));
    parts.push(firm(tyre(
        0.32,
        0.20,
        [-1.02, G + 0.30, -0.96],
        quat_y(0.4),
        Coat::Rubber,
    )));
    parts.push(cushion(
        [0.27, 0.06, 0.27],
        [0.5, 1.0],
        [6, 18],
        [-1.02, G + 0.41, -0.96],
        Coat::Cloth(Hue::Sun),
    ));
    parts
}

/// The signpost, its chimes, and what it asks: a hand, and the way on.
fn post() -> Vec<Generator> {
    let [x, z] = [-0.98, 0.10];
    let mut parts = vec![
        rod([x, G - 0.20, z], [x, G + 2.72, z], 0.042, Coat::Steel),
        rod(
            [x, G + 2.62, z],
            [x + 0.62, G + 2.62, z],
            0.024,
            Coat::Steel,
        ),
        rod(
            [x + 0.54, G + 2.62, z],
            [x + 0.54, G + 2.46, z],
            0.010,
            Coat::Dark,
        ),
        chimes([x + 0.54, G + 2.46, z], 6),
    ];
    parts.extend(sign(
        Sign::Halt,
        0.70,
        [x, G + 2.16, z - 0.060],
        quat_z(-0.06),
    ));
    parts.extend(sign(
        Sign::Way(-FRAC_PI_2),
        0.50,
        [x, G + 1.52, z - 0.058],
        id_quat(),
    ));
    parts.extend(sign(Sign::Ring, 0.50, [x, G + 2.10, z + 0.062], quat_y(PI)));
    parts
}

fn edge() -> Vec<Generator> {
    let mut parts = Vec::new();
    let tin = [0.34, G, -0.86];
    parts.extend(pot(0.13, 0.26, tin, SUN));
    parts.extend(flowers(
        plus(tin, [0.0, 0.26, 0.0]),
        0.11,
        0.30,
        6,
        [CORAL, BONE],
        1,
    ));
    for (i, [x, z]) in [
        [0.80, -0.62],
        [2.86, -0.72],
        [2.40, 0.62],
        [-0.20, 0.72],
        [-1.60, 0.64],
        [-2.10, -0.46],
        [-3.70, -0.50],
        [3.75, -0.40],
        [1.10, 0.40],
    ]
    .into_iter()
    .enumerate()
    {
        parts.extend(grass([x, G, z], 0.28 + 0.06 * (i % 2) as f32, i % 3));
    }
    parts
}
