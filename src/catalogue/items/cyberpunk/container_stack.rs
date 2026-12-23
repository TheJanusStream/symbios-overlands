//! Container stack - two freight containers somebody has made a home of
//! (#972): the lower one with a door, a round window and a bench before it,
//! the upper one slewed across it so that its end is a porch roof, and on
//! top a garden under a patched sail.

use crate::catalogue::items::util::{carried, drum, firm, footing, nest, plus, quat_y, slab};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::coats::Coat;
use super::market::{
    bar, canopy, circle, cooler, dish, duct, flowers, ladder, lantern, plant, rail, string,
    washing, window,
};
use super::pack::packed;
use super::tubes::{MOON, Sketch};

pub struct ContainerStack;

impl CatalogueEntry for ContainerStack {
    fn slug(&self) -> &'static str {
        "container_stack"
    }
    fn name(&self) -> &'static str {
        "Container Stack"
    }
    fn description(&self) -> &'static str {
        "Two freight containers made a home: a door, a round window, a garden under a sail."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Cyberpunk]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::CYBER_POOR
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 4.0,
            min_spawn_dist: 30.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

const LOWER: [f32; 3] = [3.7, 2.4, 2.2];
const UPPER: [f32; 3] = [3.9, 2.3, 2.0];
const SEA: Coat = Coat::Ribbed([0.055, 0.27, 0.26], 0.45);
const CLAY: Coat = Coat::Ribbed([0.52, 0.17, 0.085], 0.50);

/// A freight container on its sole at the origin, its doors toward +X, the
/// two leaves painted once more in `leaf`.
fn container([w, h, d]: [f32; 3], wall: Coat, leaf: Coat) -> Vec<Generator> {
    let mut parts = vec![firm(slab([w, h, d], [0.0, h / 2.0, 0.0], wall))];
    for y in [0.07, h - 0.05] {
        for z in [-d / 2.0, d / 2.0] {
            parts.push(slab([w + 0.10, 0.13, 0.11], [0.0, y, z], Coat::Iron));
        }
        for x in [-w / 2.0, w / 2.0] {
            parts.push(slab([0.11, 0.125, d], [x, y, 0.0], Coat::Iron));
        }
    }
    for x in [-w / 2.0, w / 2.0] {
        for z in [-d / 2.0, d / 2.0] {
            parts.push(slab([0.13, h - 0.02, 0.13], [x, h / 2.0, z], Coat::Iron));
        }
    }
    // Two leaves with their rods and handles.
    let x = w / 2.0;
    for side in [-1.0, 1.0] {
        let z = side * d * 0.235;
        parts.push(slab(
            [0.05, h - 0.26, d * 0.43],
            [x + 0.015, h / 2.0, z],
            leaf,
        ));
        for by in [-0.26, 0.26] {
            parts.push(bar(
                [x + 0.065, 0.14, z + by],
                [x + 0.065, h - 0.12, z + by],
                0.020,
                Coat::Zinc,
            ));
        }
        parts.push(slab(
            [0.06, 0.05, 0.34],
            [x + 0.065, h * 0.44, z],
            Coat::Zinc,
        ));
    }
    parts
}

fn build_tree() -> Generator {
    let root = firm(slab([4.3, 0.22, 3.4], [0.0, 0.11, -0.35], Coat::Stone));
    let mut parts = Vec::new();

    // Below: a door with a curtain, a round window, a bench and its cat of
    // the evening, the lantern.
    let mut home = container(LOWER, SEA, Coat::Mint);
    let face = -LOWER[2] / 2.0;
    let mut lit = Sketch::default();
    lit.bar(Coat::Room, [-0.95, 1.10, face - 0.012], [0.86, 1.92, 0.03]);
    lit.plate(Coat::Room, [0.62, 1.32, face - 0.012], 0.46, 0.03);
    circle(
        &mut lit,
        Coat::Red,
        [0.62, 1.32, face - 0.045],
        0.50,
        16,
        0.055,
    );
    lit.rod(
        Coat::Red,
        [0.62, 0.86, face - 0.040],
        [0.62, 1.78, face - 0.040],
        0.022,
    );
    lit.rod(
        Coat::Red,
        [0.16, 1.32, face - 0.040],
        [1.08, 1.32, face - 0.040],
        0.022,
    );
    lit.rod(
        Coat::Iron,
        [-0.30, 2.05, face + 0.03],
        [-0.30, 2.10, face - 0.42],
        0.015,
    );
    lantern(&mut lit, [-0.30, 2.08, face - 0.40], 0.15, Coat::Lantern);
    home.push(lit.at([0.0; 3]));
    for x in [-1.43, -0.47] {
        home.push(slab([0.10, 2.08, 0.15], [x, 1.07, face - 0.05], Coat::Red));
    }
    home.push(slab(
        [1.10, 0.11, 0.17],
        [-0.95, 2.13, face - 0.055],
        Coat::Red,
    ));
    for (k, x) in [-1.24, -1.04, -0.84].into_iter().enumerate() {
        let long = [1.55, 1.30, 1.48][k];
        home.push(slab(
            [0.185, long, 0.02],
            [x, 2.05 - long / 2.0, face - 0.075],
            Coat::Plum,
        ));
    }
    home.push(firm(slab(
        [1.45, 0.07, 0.40],
        [0.66, 0.47, face - 0.30],
        Coat::Deck,
    )));
    for x in [0.10, 1.22] {
        home.push(slab([0.09, 0.44, 0.34], [x, 0.22, face - 0.30], Coat::Iron));
    }
    home.push(slab(
        [0.40, 0.12, 0.34],
        [0.98, 0.56, face - 0.30],
        Coat::Pink,
    ));
    home.push(drum(
        0.055,
        0.12,
        10,
        [0.34, 0.56, face - 0.30],
        Coat::Cream,
    ));
    home.extend(carried(
        window(
            [0.70, 1.40, -LOWER[2] / 2.0],
            [1.0, 0.65],
            Coat::Room,
            Coat::Cream,
        ),
        [0.0; 3],
        quat_y(std::f32::consts::PI),
        1.0,
    ));
    home.extend(plant([1.62, 0.0, face - 0.32], 0.85, Coat::Red, 31));
    parts.extend(carried(home, [0.05, 0.20, 0.10], quat_y(0.0), 1.0));

    // Above: slewed, so that one end hangs out over the door.
    let turn = quat_y(0.30);
    let mut upper = container(UPPER, CLAY, Coat::Red);
    let face = -UPPER[2] / 2.0;
    upper.extend(window(
        [0.85, 1.25, face],
        [1.05, 0.85],
        Coat::Room,
        Coat::Cream,
    ));
    upper.extend(window(
        [-0.55, 1.25, face],
        [0.80, 0.85],
        Coat::Room,
        Coat::Cream,
    ));
    upper.extend(flowers([0.85, 0.70, face - 0.16], 1.15, 5));
    upper.extend(carried(
        cooler([1.35, 1.55, face - 0.18], Coat::Cream),
        [0.0; 3],
        quat_y(std::f32::consts::PI),
        1.0,
    ));
    upper.extend(carried(
        window([0.45, 1.25, face], [1.0, 0.75], Coat::Room, Coat::Cream),
        [0.0; 3],
        quat_y(std::f32::consts::PI),
        1.0,
    ));
    // The roof garden: boards, beds, a rail, a sail on four poles.
    let top = UPPER[1] + 0.02;
    upper.push(firm(slab(
        [3.7, 0.08, 1.85],
        [0.0, top + 0.03, 0.0],
        Coat::Deck,
    )));
    upper.extend(rail(
        [1.85, top + 0.07, -0.92],
        [-1.85, top + 0.07, -0.92],
        0.75,
        Coat::Iron,
    ));
    for (k, x) in [-1.35, -0.72, -0.10].into_iter().enumerate() {
        upper.push(slab([0.52, 0.30, 0.42], [x, top + 0.20, 0.62], Coat::Wood));
        upper.extend(plant(
            [x, top + 0.18, 0.62],
            0.85 + 0.12 * k as f32,
            Coat::Wood,
            40 + k,
        ));
    }
    upper.push(slab(
        [0.55, 0.36, 0.55],
        [0.35, top + 0.25, -0.15],
        Coat::Mint,
    ));
    upper.push(slab(
        [0.40, 0.24, 0.40],
        [-0.40, top + 0.19, -0.25],
        Coat::Red,
    ));
    let sail = |x: f32, z: f32| top + 1.98 + 0.24 * x * z - 0.18 * (1.0 - (x / 1.3).powi(2));
    upper.extend(canopy(
        [-1.35, 1.35],
        [-0.95, 0.95],
        [4, 3],
        0.016,
        sail,
        |i, k| match (i * 3 + k * 2) % 7 {
            0 => Coat::Yellow,
            3 => Coat::Cream,
            _ => Coat::Blue,
        },
    ));
    for [x, z] in [[-1.28, -0.88], [1.28, -0.88], [1.28, 0.88], [-1.28, 0.88]] {
        upper.push(bar(
            [x, top, z],
            [x * 1.02, sail(x, z) + 0.07, z * 1.02],
            0.028,
            Coat::Wood,
        ));
    }
    upper.extend(dish([1.62, top + 0.05, 0.62], 0.34, 0.5));
    parts.extend(carried(upper, [0.0, 2.62, -0.06], turn, 1.0));

    // The way up, the stove's pipe, the washing at the back.
    parts.extend(ladder(
        [-2.12, 0.2, 0.42],
        [-1.98, 5.35, 0.55],
        [0.0, 0.0, 0.20],
        Coat::Yellow,
    ));
    parts.extend(duct(
        &[[1.80, 1.7, 1.32], [1.80, 5.9, 1.42]],
        0.085,
        Coat::Zinc,
    ));
    parts.push(drum(0.14, 0.08, 12, [1.80, 6.02, 1.42], Coat::Iron));
    parts.extend(washing([1.75, 2.45, 1.38], [-1.70, 2.45, 1.38], 5, 1));
    parts.push(bar(
        [1.75, 2.45, 1.10],
        [1.75, 2.45, 1.42],
        0.018,
        Coat::Iron,
    ));
    parts.push(bar(
        [-1.70, 2.45, 1.10],
        [-1.70, 2.45, 1.42],
        0.018,
        Coat::Iron,
    ));

    let mut sky = Sketch::default();
    // A moon on two irons at the porch's corner.
    let spot = [-1.62, 3.88, -1.45];
    sky.rod(
        Coat::Iron,
        plus(spot, [-0.10, 0.36, 0.02]),
        plus(spot, [0.0, 0.36, 0.92]),
        0.02,
    );
    sky.rod(
        Coat::Iron,
        plus(spot, [-0.214, -0.38, 0.02]),
        plus(spot, [-0.05, -0.38, 0.92]),
        0.02,
    );
    sky.rod(
        Coat::Iron,
        plus(spot, [-0.214, -0.40, 0.02]),
        plus(spot, [-0.214, 0.27, 0.02]),
        0.014,
    );
    sky.picture(
        &MOON,
        spot,
        0.95,
        0.019,
        [Coat::Acid, Coat::Cyan, Coat::Magenta],
    );
    // Lanterns along the eave, on an arm from each corner of the upper box.
    let ends = [[1.50, 4.89, -1.56], [-2.10, 4.89, -0.46]];
    let arms = ends.map(|end| plus(end, [-0.065, 0.01, -0.23]));
    for (end, arm) in ends.into_iter().zip(arms) {
        sky.rod(Coat::Iron, end, arm, 0.02);
    }
    string(
        &mut sky,
        arms[0],
        arms[1],
        0.17,
        6,
        0.125,
        &[Coat::Lantern, Coat::Bulb],
    );
    parts.push(sky.at([0.0; 3]));

    const PAINT: [(Coat, Coat); 5] = [
        (Coat::Dark, Coat::Iron),
        (Coat::Pink, Coat::Red),
        (Coat::Plum, Coat::Red),
        (Coat::Blossom, Coat::Yellow),
        (Coat::Blue, Coat::Mint),
    ];
    let mut parts = packed(parts, &PAINT);
    parts.push(footing(4.1, 3.2, [0.0, -0.35], 4.0));
    nest(root, parts)
}
