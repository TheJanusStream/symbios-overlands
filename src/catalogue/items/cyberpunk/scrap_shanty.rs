//! Scrap shanty - a tower of cabins (#972): a freight container that is a
//! shop now, a cabin of petrol enamel shoved half over its edge, a mint one
//! turned the other way, and a tin-roofed one on top, each on its own
//! stilts and reached by ladders. Every ledge is lived on: a garden, a line
//! of washing, a dish; and the neon fan at its side has lost half its light.

use crate::catalogue::items::util::{
    carried, cushion, drum, firm, footing, nest, plus, quat_x, quat_y, slab, tipped,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::coats::Coat;
use super::fx;
use super::market::{
    awning, bar, canopy, cooler, dish, duct, flowers, ladder, lantern, plant, rail, string, tank,
    washing, window,
};
use super::pack::packed;
use super::tubes::{FAN, Sketch};

pub struct ScrapShanty;

impl CatalogueEntry for ScrapShanty {
    fn slug(&self) -> &'static str {
        "scrap_shanty"
    }
    fn name(&self) -> &'static str {
        "Scrap Shanty"
    }
    fn description(&self) -> &'static str {
        "Four cabins stacked askew on stilts, with ladders, washing, a garden and a red tank."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Landmark
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Cyberpunk]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::CYBER_POOR
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 9.0,
            min_spawn_dist: 45.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The steel of the containers and the paint of the cabins over them.
const CLAY: Coat = Coat::Ribbed([0.50, 0.155, 0.085], 0.55);
const SEA: Coat = Coat::Ribbed([0.055, 0.27, 0.26], 0.45);
const MILK: Coat = Coat::Ribbed([0.44, 0.58, 0.48], 0.45);
const TIN: Coat = Coat::Ribbed([0.46, 0.44, 0.43], 0.65);

/// A cabin on its sole at the origin, `size` wide, high and deep: ribbed
/// walls in a frame of iron, a floor and a lid that stand out a little.
fn cabin([w, h, d]: [f32; 3], wall: Coat, frame: Coat) -> Vec<Generator> {
    let mut parts = vec![firm(slab([w, h, d], [0.0, h / 2.0, 0.0], wall))];
    for y in [0.07, h - 0.05] {
        for z in [-d / 2.0, d / 2.0] {
            parts.push(slab([w + 0.12, 0.13, 0.12], [0.0, y, z], frame));
        }
        for x in [-w / 2.0, w / 2.0] {
            parts.push(slab([0.115, 0.125, d], [x, y, 0.0], frame));
        }
    }
    for x in [-w / 2.0, w / 2.0] {
        for z in [-d / 2.0, d / 2.0] {
            parts.push(slab([0.14, h - 0.02, 0.14], [x, h / 2.0, z], frame));
        }
    }
    parts
}

/// A window in a cabin's wall: `side` 0 the front, 1 the left as one stands
/// before it (+X), 2 the back, 3 the right; `x` along that wall.
fn opening(
    size: [f32; 3],
    side: usize,
    x: f32,
    y: f32,
    glass: [f32; 2],
    pane: Coat,
    frame: Coat,
) -> Vec<Generator> {
    let out = if side.is_multiple_of(2) {
        size[2]
    } else {
        size[0]
    } / 2.0;
    let turn = quat_y(-std::f32::consts::FRAC_PI_2 * side as f32);
    carried(
        window([x, y, -out], glass, pane, frame),
        [0.0; 3],
        turn,
        1.0,
    )
}

fn build_tree() -> Generator {
    const SHOP: [f32; 3] = [4.2, 2.5, 2.5];
    const HOME: [f32; 3] = [3.7, 2.35, 2.4];
    const LOFT: [f32; 3] = [3.0, 2.25, 2.2];
    const NEST: [f32; 3] = [2.2, 1.9, 1.9];

    let mut root = firm(slab([5.0, 0.24, 4.0], [0.0, 0.12, -0.35], Coat::Stone));
    root.audio = fx::neon_buzz();
    let mut parts = Vec::new();

    // The shop: its shutter is up, its goods on a counter, its awning out.
    let mut shop = cabin(SHOP, CLAY, Coat::Iron);
    let face = -SHOP[2] / 2.0;
    let mut lit = Sketch::default();
    lit.bar(Coat::Bulb, [0.50, 1.40, face - 0.012], [1.9, 1.10, 0.03]);
    lit.bar(Coat::Room, [-1.35, 1.08, face - 0.010], [0.80, 1.90, 0.03]);
    for x in [-1.79, -0.91] {
        shop.push(slab([0.09, 2.06, 0.14], [x, 1.06, face - 0.05], Coat::Red));
    }
    shop.push(slab(
        [0.98, 0.10, 0.16],
        [-1.35, 2.10, face - 0.055],
        Coat::Red,
    ));
    for (k, x) in [-1.62, -1.42, -1.22].into_iter().enumerate() {
        let long = [1.25, 1.12, 1.32][k];
        shop.push(slab(
            [0.17, long, 0.02],
            [x, 2.02 - long / 2.0, face - 0.07],
            Coat::Plum,
        ));
    }
    shop.push(firm(slab(
        [2.1, 0.80, 0.50],
        [0.50, 0.42, face - 0.24],
        Coat::Enamel,
    )));
    shop.push(slab(
        [2.2, 0.06, 0.60],
        [0.50, 0.85, face - 0.27],
        Coat::Wood,
    ));
    for (x, w) in [(-0.50, 0.08), (1.50, 0.08)] {
        shop.push(slab([w, 1.26, 0.12], [x, 1.46, face - 0.05], Coat::Iron));
    }
    for (k, (x, y)) in [(0.02, 1.16), (0.02, 1.52), (1.00, 1.16), (1.00, 1.52)]
        .into_iter()
        .enumerate()
    {
        shop.push(slab([0.86, 0.03, 0.10], [x, y, face - 0.05], Coat::Iron));
        for i in 0..4 {
            let h = 0.12 + 0.05 * (i * 3 % 4) as f32;
            let coat = [Coat::Red, Coat::Mint, Coat::Yellow, Coat::Cream, Coat::Pink][(i + k) % 5];
            shop.push(slab(
                [0.12, h, 0.09],
                [
                    x - 0.30 + 0.20 * i as f32,
                    y + 0.015 + h / 2.0,
                    face - 0.055,
                ],
                coat,
            ));
        }
    }
    for (i, x) in [-0.30, 0.02, 0.36, 0.74, 1.10, 1.40]
        .into_iter()
        .enumerate()
    {
        let coat = [Coat::Yellow, Coat::Red, Coat::Frond, Coat::Blossom][i % 4];
        shop.push(slab([0.26, 0.12, 0.36], [x, 0.93, face - 0.30], Coat::Wood));
        shop.push(cushion(
            [0.115, 0.075, 0.16],
            [0.8, 0.8],
            [6, 10],
            [x, 0.99, face - 0.30],
            coat,
        ));
    }
    shop.push(lit.at([0.0; 3]));
    let stripes = [
        Coat::Red,
        Coat::Cream,
        Coat::Red,
        Coat::Cream,
        Coat::Red,
        Coat::Cream,
        Coat::Red,
    ];
    shop.extend(awning(
        [0.50, 2.36, face - 0.06],
        [0.50, 1.98, face - 1.05],
        2.35,
        &stripes,
    ));
    shop.extend(opening(
        SHOP,
        2,
        0.8,
        1.45,
        [0.9, 0.6],
        Coat::Room,
        Coat::Iron,
    ));
    shop.extend(opening(
        SHOP,
        1,
        0.3,
        1.50,
        [0.7, 0.6],
        Coat::Room,
        Coat::Iron,
    ));
    parts.extend(carried(shop, [0.0, 0.20, 0.18], quat_y(0.0), 1.0));

    // The home over it, out over the street on two stilts.
    let mut home = cabin(HOME, SEA, Coat::Iron);
    home.extend(opening(
        HOME,
        0,
        0.95,
        1.30,
        [0.95, 0.95],
        Coat::Room,
        Coat::Red,
    ));
    home.extend(opening(
        HOME,
        0,
        -0.35,
        1.05,
        [0.70, 1.70],
        Coat::Room,
        Coat::Cream,
    ));
    home.extend(opening(
        HOME,
        2,
        -0.7,
        1.35,
        [1.1, 0.8],
        Coat::Room,
        Coat::Cream,
    ));
    home.extend(opening(
        HOME,
        1,
        0.1,
        1.35,
        [0.8, 0.8],
        Coat::Room,
        Coat::Cream,
    ));
    home.extend(opening(
        HOME,
        3,
        -0.4,
        1.35,
        [0.7, 0.8],
        Coat::Room,
        Coat::Cream,
    ));
    home.extend(flowers([0.95, 0.80, -1.33], 1.1, 3));
    // Its balcony, with a rail and what stands there.
    home.push(firm(slab(
        [3.5, 0.10, 0.95],
        [0.0, 0.02, -1.62],
        Coat::Deck,
    )));
    home.extend(rail(
        [-1.70, 0.06, -2.05],
        [1.70, 0.06, -2.05],
        0.95,
        Coat::Iron,
    ));
    home.extend(rail(
        [1.70, 0.06, -2.05],
        [1.70, 0.06, -1.25],
        0.95,
        Coat::Iron,
    ));
    home.extend(rail(
        [-1.70, 0.06, -2.05],
        [-1.70, 0.06, -1.25],
        0.95,
        Coat::Iron,
    ));
    home.extend(plant([-1.38, 0.07, -1.72], 0.95, Coat::Red, 1));
    home.extend(plant([1.45, 0.07, -1.50], 0.60, Coat::Cream, 4));
    home.extend(cooler([-1.30, 1.72, -1.38], Coat::Cream));
    for x in [-1.55, 1.55] {
        home.push(bar([x, 0.0, -1.98], [x, -2.52, -1.98], 0.055, Coat::Iron));
        home.push(bar([x, -0.75, -1.98], [x, -0.06, -1.30], 0.035, Coat::Iron));
    }
    parts.extend(carried(home, [0.42, 2.76, 0.10], quat_y(0.0), 1.0));

    // The loft, turned across it.
    let mut loft = cabin(LOFT, MILK, Coat::Wood);
    loft.extend(opening(
        LOFT,
        0,
        0.55,
        1.20,
        [0.85, 0.95],
        Coat::Room,
        Coat::Wood,
    ));
    loft.extend(opening(
        LOFT,
        0,
        -0.70,
        1.20,
        [0.75, 0.95],
        Coat::Dark,
        Coat::Wood,
    ));
    loft.extend(opening(
        LOFT,
        2,
        -0.55,
        1.25,
        [0.9, 0.7],
        Coat::Room,
        Coat::Wood,
    ));
    loft.extend(opening(
        LOFT,
        3,
        0.2,
        1.20,
        [0.8, 0.8],
        Coat::Room,
        Coat::Wood,
    ));
    loft.extend(flowers([0.55, 0.66, -1.24], 1.0, 6));
    loft.extend(flowers([-0.70, 0.66, -1.24], 0.9, 8));
    loft.extend(
        cooler([1.02, 1.80, 1.28], Coat::Zinc)
            .into_iter()
            .map(|mut part| {
                part.transform.translation.0[0] -= 2.04;
                part
            }),
    );
    // A shelf of planks for its garden, and its stays.
    loft.push(firm(slab(
        [1.25, 0.09, 1.9],
        [1.98, 0.04, 0.05],
        Coat::Deck,
    )));
    loft.extend(rail(
        [2.52, 0.08, -0.85],
        [2.52, 0.08, 0.95],
        0.85,
        Coat::Wood,
    ));
    loft.push(bar(
        [2.45, 0.0, -0.7],
        [1.40, -1.10, -0.7],
        0.035,
        Coat::Iron,
    ));
    loft.push(bar(
        [2.45, 0.0, 0.75],
        [1.40, -1.10, 0.75],
        0.035,
        Coat::Iron,
    ));
    for (k, z) in [-0.62, -0.10, 0.45].into_iter().enumerate() {
        loft.extend(plant(
            [2.22, 0.08, z],
            0.72 + 0.14 * (k % 2) as f32,
            [Coat::Red, Coat::Cream, Coat::Yellow][k],
            11 + k,
        ));
    }
    parts.extend(carried(loft, [-0.20, 5.16, 0.16], quat_y(0.16), 1.0));

    // The nest on top, its tin roof held down with a tyre.
    let mut nest_room = cabin(NEST, TIN, Coat::Red);
    nest_room.extend(opening(
        NEST,
        0,
        0.35,
        1.10,
        [0.80, 0.75],
        Coat::Room,
        Coat::Yellow,
    ));
    nest_room.extend(opening(
        NEST,
        1,
        0.0,
        1.10,
        [0.7, 0.7],
        Coat::Room,
        Coat::Yellow,
    ));
    nest_room.extend(opening(
        NEST,
        2,
        0.1,
        1.10,
        [0.7, 0.6],
        Coat::Room,
        Coat::Yellow,
    ));
    nest_room.push(tipped(
        firm(slab([2.75, 0.09, 2.55], [0.0, 2.03, -0.02], CLAY)),
        quat_x(-0.13),
    ));
    nest_room.push(tipped(
        drum(0.27, 0.13, 14, [-0.62, 2.18, 0.30], Coat::Rubber),
        quat_x(-0.13),
    ));
    nest_room.push(tipped(
        drum(0.15, 0.14, 12, [-0.62, 2.19, 0.30], Coat::Dark),
        quat_x(-0.13),
    ));
    parts.extend(carried(nest_room, [0.34, 7.46, 0.20], quat_y(-0.13), 1.0));

    parts.extend(yards());
    parts.push(lights());
    parts.push(fx::steam_vent([1.55, 11.15, 0.95], 0x5CA0_57A1));
    parts.push(fx::spark_burst([-2.55, 5.55, -1.10], 0x5A17_5A17));

    const PAINT: [(Coat, Coat); 9] = [
        (Coat::Blue, Coat::Mint),
        (TIN, Coat::Zinc),
        (Coat::Dark, Coat::Iron),
        (Coat::Rubber, Coat::Iron),
        (Coat::Pink, Coat::Red),
        (Coat::Plum, Coat::Red),
        (Coat::Blossom, Coat::Yellow),
        (Coat::Enamel, Coat::Mint),
        (Coat::Deck, Coat::Wood),
    ];
    let mut parts = packed(parts, &PAINT);
    parts.push(footing(4.8, 3.8, [0.0, -0.35], 9.0));
    nest(root, parts)
}

/// What stands on the lids and hangs between the cabins: the ladders, the
/// terrace with its patched sail, the red tank, the flue, the mast.
fn yards() -> Vec<Generator> {
    let mut parts = Vec::new();
    // Up the right side, floor by floor.
    parts.extend(ladder(
        [-2.42, 0.22, 0.55],
        [-2.18, 2.78, 0.55],
        [0.0, 0.0, 0.22],
        Coat::Yellow,
    ));
    parts.extend(ladder(
        [-1.86, 2.76, 0.60],
        [-1.72, 5.20, 0.60],
        [0.0, 0.0, 0.22],
        Coat::Yellow,
    ));
    parts.extend(ladder(
        [-1.55, 7.40, 0.70],
        [-1.02, 9.40, 0.62],
        [0.0, 0.0, 0.20],
        Coat::Yellow,
    ));
    // The home's lid beyond the loft is a terrace.
    parts.extend(rail(
        [2.20, 5.14, -1.02],
        [1.35, 5.14, -1.02],
        0.8,
        Coat::Iron,
    ));
    parts.extend(canopy(
        [-2.55, -0.72],
        [-1.65, 1.15],
        [3, 4],
        0.016,
        |x, z| 9.05 + 0.10 * (x + 1.6) * (z + 0.3) - 0.16 * (1.0 - (x + 1.63).powi(2)),
        |i, k| {
            if (i * 2 + k) % 5 == 0 {
                Coat::Yellow
            } else {
                Coat::Blue
            }
        },
    ));
    for (x, z) in [(-2.42, -1.52), (-2.42, 1.02)] {
        parts.push(bar(
            [x + 0.70, 7.38, z * 0.72],
            [x, 9.12, z],
            0.030,
            Coat::Wood,
        ));
    }
    parts.push(bar(
        [-2.42, 9.10, -1.52],
        [-0.72, 9.02, -0.72],
        0.012,
        Coat::Cream,
    ));
    // Washing from the sail's pole to the nest's corner.
    parts.extend(washing([-2.19, 8.55, -1.38], [-0.60, 8.60, -0.87], 4, 4));
    // The tank on the nest, its pipe, the dish and the mast.
    parts.extend(tank([1.02, 9.62, 0.42], 0.52, 0.95, 0.30, Coat::Cream));
    parts.extend(duct(
        &[
            [1.72, 2.4, 1.35],
            [1.72, 7.1, 1.35],
            [1.50, 7.9, 1.20],
            [1.50, 10.9, 1.05],
        ],
        0.12,
        Coat::Zinc,
    ));
    parts.push(drum(0.19, 0.10, 12, [1.50, 11.06, 1.05], Coat::Iron));
    parts.push(bar(
        [-0.30, 9.3, 0.55],
        [-0.36, 12.2, 0.55],
        0.040,
        Coat::Iron,
    ));
    for (y, w) in [(11.0, 0.55), (11.35, 0.42), (11.70, 0.30)] {
        parts.push(bar(
            [-0.34 - w, y, 0.55],
            [-0.34 + w, y, 0.55],
            0.013,
            Coat::Zinc,
        ));
    }
    parts.extend(dish([-0.10, 9.42, -0.35], 0.42, 0.6));
    parts.extend(dish([2.05, 5.10, 0.75], 0.36, -2.4));
    // Washing between the home and a pole in the yard.
    parts.push(bar(
        [-2.30, 0.2, -2.12],
        [-2.36, 5.05, -2.12],
        0.050,
        Coat::Wood,
    ));
    parts.extend(washing([-2.34, 4.75, -2.10], [-1.32, 4.80, -1.96], 3, 2));
    parts.push(slab([0.62, 0.50, 0.52], [-1.95, 0.48, -1.72], Coat::Wood));
    parts.push(slab([0.44, 0.36, 0.40], [-2.00, 0.91, -1.70], Coat::Mint));
    parts.extend(plant([2.12, 0.24, -1.85], 0.90, Coat::Yellow, 21));
    parts
}

/// The fan with half its light, lanterns from the mast to the yard.
fn lights() -> Generator {
    let mut sketch = Sketch::default();
    // On two irons from the home's wall, over the ladder.
    for y in [5.05, 6.35] {
        sketch.rod(Coat::Iron, [-1.60, y, -1.02], [-2.62, y, -1.10], 0.030);
    }
    sketch.picture(
        &FAN,
        [-2.42, 5.80, -1.14],
        1.75,
        0.030,
        [Coat::Magenta, Coat::Zinc, Coat::Acid],
    );
    string(
        &mut sketch,
        [-0.35, 11.9, 0.55],
        [-2.34, 5.02, -2.10],
        0.75,
        5,
        0.17,
        &[Coat::Lantern, Coat::Bulb],
    );
    string(
        &mut sketch,
        [2.18, 5.00, -1.95],
        [-2.34, 4.92, -2.10],
        0.42,
        5,
        0.15,
        &[Coat::Lantern, Coat::Lantern, Coat::Bulb],
    );
    lantern(&mut sketch, [-1.35, 2.44, -1.42], 0.14, Coat::Lantern);
    sketch.rod(
        Coat::Iron,
        [-1.35, 2.42, -1.42],
        [-1.35, 2.52, -1.06],
        0.014,
    );
    sketch.drum(
        Coat::Lantern,
        plus([-0.36, 12.18, 0.55], [0.0; 3]),
        0.06,
        0.12,
        0.2,
    );
    sketch.at([0.0; 3])
}
