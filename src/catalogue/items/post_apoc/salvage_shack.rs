//! Salvage shack - a Post-Apocalypse secondary: a school bus somebody lives
//! on (#972). The bus is a bus still, yellow, its nose, its row of windows
//! and its black rails; patches of turquoise mend its flank. On its roof stands a small house with a roof of
//! road signs, and beside the house a deck: tomatoes in tyres, a chair
//! under an umbrella, bunting. A stair goes up behind.

use std::f32::consts::{FRAC_PI_2, PI};

use crate::catalogue::items::util::{
    boss, cushion, drum, firm, footing, hoop, id_quat, limb, plus, quat_mul, quat_x, quat_y,
    quat_z, slab, tipped,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::bodies::Shell;
use super::coats::{BONE, CORAL, Coat, DENIM, Hue, SUN, TURQUOISE};
use super::garden::{bush, creeper, flowers, grass, lettuce, row, sunflower, tomato};
use super::salvage::{
    SIGNS, bathtub, bunting, hub_cap, jar, lights, quilt, rim, rod, stamped, tyre, umbrella,
    windmill,
};
use super::stencils::{Sign, sign};
use super::yard::{G, door, gable_roof, gables, stair, stood, window, yard};

pub struct SalvageShack;

impl CatalogueEntry for SalvageShack {
    fn slug(&self) -> &'static str {
        "salvage_shack"
    }
    fn name(&self) -> &'static str {
        "Salvage Shack"
    }
    fn description(&self) -> &'static str {
        "Yellow school bus with a small house on its roof, shingled with road signs, a garden deck beside it."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::PostApoc]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::POSTAPOC_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 5.0,
            min_spawn_dist: 32.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The bus's long body, and its nose. It looks to +X.
const BUS: Shell = Shell {
    half: [3.35, 1.10, 1.22],
    at: [-0.55, G + 1.86, 0.0],
    rise: 0.34,
    plan: 0.20,
};
const NOSE: Shell = Shell {
    half: [1.15, 0.56, 1.00],
    at: [3.30, G + 1.18, 0.0],
    rise: 0.42,
    plan: 0.34,
};
const TYRE: [f32; 2] = [0.50, 0.30];
/// The deck's top on the roof, and the house on it: its middle, its walls'
/// size.
const DECK: f32 = G + 3.06;
const HOUSE: [f32; 2] = [-2.20, 0.10];
const WALLS: [f32; 3] = [2.70, 1.90, 2.10];

fn build_tree() -> Generator {
    let mut whole = bus();
    whole.extend(house());
    whole.extend(deck());
    whole.extend(stair(
        [2.62, G, 1.74],
        quat_y(FRAC_PI_2),
        8,
        [0.3805, 0.38, 0.78],
        [Coat::Wood, SUN],
    ));
    stood(
        yard([5.1, 3.2]),
        footing(8.1, 5.0, [0.0, 0.0], 5.0),
        whole,
        vec![awning(), rooftop(), mill(), garden()],
    )
}

fn bus() -> Vec<Generator> {
    let paint = Coat::Worn(Hue::Sun);
    let mut parts = vec![
        BUS.body([20, 44], paint),
        NOSE.body([16, 32], paint),
        // The frame under it.
        slab([7.6, 0.24, 1.9], [0.45, G + 0.70, 0.0], Coat::Dark),
    ];
    for side in [-1.0, 1.0] {
        let flank = |x: f32, y: f32| side * BUS.half_width(x, y);
        // Black rails along the flank, and the band under the windows.
        for (k, y) in [1.06, 1.40, 1.74].into_iter().enumerate() {
            let y = G + y;
            parts.push(slab(
                [5.86 - 0.02 * k as f32, 0.055, 0.05],
                [-0.55, y, flank(-0.5, y) + side * 0.008],
                Coat::Rubber,
            ));
        }
        let outward = if side < 0.0 { id_quat() } else { quat_y(PI) };
        for i in 0..8 {
            let x = 2.14 - 0.735 * i as f32;
            if side < 0.0 && i == 1 {
                continue;
            }
            let glass = match (i + (side > 0.0) as usize) % 4 {
                0 | 2 => Coat::Room,
                1 => Coat::Glass,
                _ => Coat::Honey,
            };
            parts.extend(stamped(
                window([0.58, 0.56], [0.0; 3], id_quat(), BONE, glass),
                [x, G + 2.22, flank(x, G + 2.22) - side * 0.012],
                outward,
            ));
        }
        for x in [3.36, -2.55] {
            let at = [x, G + TYRE[0] - 0.03, side * 1.02];
            let out = quat_x(side * FRAC_PI_2);
            parts.push(firm(tyre(TYRE[0], TYRE[1], at, out, Coat::Rubber)));
            parts.extend(rim(
                TYRE[0],
                plus(at, [0.0, 0.0, side * 0.08]),
                out,
                if x > 0.0 { CORAL } else { BONE },
            ));
            // The arch over it.
            let mut wing = hoop(
                [0.60, 0.075],
                [8, 24],
                plus(at, [0.0, 0.04, side * 0.06]),
                paint,
            );
            wing.kind =
                crate::catalogue::items::util::with_cut(wing.kind, [0.5, 1.0], [0.0, 1.0], 0.0);
            parts.push(tipped(wing, quat_x(FRAC_PI_2)));
            parts.push(tipped(
                drum(
                    0.56,
                    0.12,
                    22,
                    plus(at, [0.0, 0.05, -side * 0.02]),
                    Coat::Dark,
                ),
                quat_x(FRAC_PI_2),
            ));
        }
        // Lamps: round ones in the nose, small ones over the windscreen.
        let z = side * 0.70;
        parts.push(tipped(
            drum(0.150, 0.10, 20, [4.40, G + 1.24, z], Coat::Chrome),
            quat_z(FRAC_PI_2),
        ));
        parts.push(boss(
            [0.05, 0.125, 0.125],
            [8, 16],
            [4.445, G + 1.24, z],
            Coat::Clear,
        ));
        parts.push(boss(
            [0.07, 0.07, 0.09],
            [6, 12],
            [2.62, G + 2.80, side * 0.80],
            Coat::Tomato,
        ));
        parts.push(boss(
            [0.07, 0.07, 0.09],
            [6, 12],
            [-3.76, G + 2.72, side * 0.80],
            Coat::Tomato,
        ));
        // Its mirrors on their arms.
        parts.push(rod(
            [2.70, G + 2.05, side * 1.10],
            [3.02, G + 2.22, side * 1.36],
            0.016,
            Coat::Dark,
        ));
        parts.push(cushion(
            [0.03, 0.15, 0.09],
            [0.4; 2],
            [6, 12],
            [3.02, G + 2.24, side * 1.36],
            Coat::Chrome,
        ));
    }
    // The windscreen in two panes, and the face under it.
    let screen = BUS.at[0] + BUS.half_length(0.0, G + 2.25);
    for z in [-0.52, 0.52] {
        parts.extend(stamped(
            window([0.86, 0.72], [0.0; 3], id_quat(), Coat::Dark, Coat::Glass),
            [screen - 0.012, G + 2.24, z],
            quat_y(-FRAC_PI_2),
        ));
    }
    let front = NOSE.at[0] + NOSE.half_length(0.0, G + 1.15);
    parts.push(cushion(
        [0.05, 0.30, 0.44],
        [0.5; 2],
        [6, 20],
        [front, G + 1.18, 0.0],
        Coat::Dark,
    ));
    for k in 0..5 {
        parts.push(slab(
            [0.05, 0.030, 0.80],
            [front + 0.040, G + 0.98 + 0.10 * k as f32, 0.0],
            Coat::Chrome,
        ));
    }
    let bar = [
        [3.90, 0.90],
        [4.12, 1.08],
        [4.42, 0.98],
        [4.55, 0.0],
        [4.42, -0.98],
        [4.12, -1.08],
        [3.90, -0.90],
    ];
    parts.push(limb(
        &bar.map(|[x, z]| [x, G + 0.72, z, 0.085]),
        [8, 4],
        Coat::Steel,
    ));
    // The back door of the bus, with its own round window.
    let back = BUS.at[0] - BUS.half_length(0.0, G + 1.7);
    parts.extend(door(
        [0.92, 1.70],
        [back + 0.012, G + 0.92, 0.0],
        quat_y(FRAC_PI_2),
        [Coat::Paint(Hue::Leaf), BONE],
        Coat::Honey,
    ));

    // What it has been mended with, and the door that was a house's.
    let flank = -BUS.half_width(-0.5, G + 1.3);
    let quilted = [TURQUOISE, BONE, DENIM, TURQUOISE, CORAL];
    parts.extend(stamped(
        quilt([1.62, 0.74], [3, 2], &quilted, 9),
        [-0.92, G + 1.22, flank - 0.040],
        id_quat(),
    ));
    parts.extend(door(
        [0.74, 1.78],
        [1.405, G + 0.82, flank - 0.020],
        id_quat(),
        [CORAL, BONE],
        Coat::Room,
    ));
    for k in 0..2 {
        let k = k as f32;
        parts.push(firm(slab(
            [1.0 - 0.04 * k, 0.36, 0.36],
            [1.405, G + 0.18 + 0.36 * k, -1.86 + 0.36 * k],
            if k == 0.0 { Coat::Wood } else { TURQUOISE },
        )));
    }
    parts.push(hub_cap(0.16, [2.42, G + 1.28, -1.225], quat_x(-FRAC_PI_2)));
    parts
}

fn house() -> Vec<Generator> {
    let [x, z] = HOUSE;
    let [w, h, d] = WALLS;
    let front = z - d / 2.0;
    let mut parts = vec![firm(plate_box([w, h, d], [x, DECK + h / 2.0 - 0.02, z]))];
    for (sx, sz) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
        parts.push(slab(
            [0.13, h, 0.13],
            [
                x + sx * (w / 2.0 - 0.02),
                DECK + h / 2.0 - 0.01,
                z + sz * (d / 2.0 - 0.02),
            ],
            BONE,
        ));
    }
    let eaves = DECK + h - 0.06;
    let [run, fall] = [d / 2.0 + 0.36, 0.98];
    let ridge = [x, eaves + fall * (d / 2.0) / run + 0.07, z];
    parts.extend(gables(
        [x, eaves - 0.06, z],
        w + 0.012,
        [d / 2.0 + 0.03, ridge[1] - eaves + 0.02],
        Coat::PaintedBoards(Hue::Turquoise, 0.14),
    ));
    parts.extend(gable_roof(ridge, w + 0.62, [run, fall], SIGNS, 4));

    // A wide window with shutters that were road signs, a box of flowers.
    let window_at = [x + 0.10, DECK + 1.12, front - 0.012];
    parts.extend(window([1.06, 0.84], window_at, id_quat(), BONE, Coat::Room));
    for (e, coat) in [(-1.0, SUN), (1.0, SUN)] {
        let at = plus(window_at, [e * 0.80, 0.0, -0.02]);
        parts.push(slab([0.40, 0.92, 0.045], at, coat));
        parts.push(super::stencils::arrow(
            0.52,
            plus(at, [0.0, 0.0, -0.034]),
            id_quat(),
            Coat::Dark,
        ));
    }
    let sill = plus(window_at, [0.0, -0.60, -0.16]);
    parts.push(slab([1.24, 0.20, 0.26], sill, CORAL));
    parts.push(slab(
        [1.16, 0.03, 0.20],
        plus(sill, [0.0, 0.095, 0.0]),
        Coat::Soil,
    ));
    parts.extend(row(plus(sill, [0.0, 0.11, 0.0]), 1.10, 0.24, 1));
    // The door to the deck, and bottles in the gable over it.
    let gable = x + w / 2.0;
    parts.extend(door(
        [0.72, 1.66],
        [gable - 0.006, DECK, z + 0.12],
        quat_y(-FRAC_PI_2),
        [CORAL, SUN],
        Coat::Room,
    ));
    parts.extend(window(
        [0.62, 0.62],
        [x - 0.35, DECK + 1.15, z + d / 2.0 + 0.010],
        quat_y(PI),
        SUN,
        Coat::Room,
    ));
    let end = x - w / 2.0;
    parts.push(super::salvage::bottles(
        [0.81, 0.81],
        [end - 0.061, DECK + 1.05, z],
        quat_y(FRAC_PI_2),
        3,
    ));
    parts.push(slab(
        [0.08, 0.96, 0.96],
        [end - 0.005, DECK + 1.05, z],
        Coat::Concrete,
    ));
    // The stove's pipe under a hub cap.
    let pipe = [x - 0.72, z + 0.30];
    parts.push(rod(
        [pipe[0], DECK + 1.9, pipe[1]],
        [pipe[0], DECK + 3.42, pipe[1]],
        0.085,
        Coat::Iron,
    ));
    parts.push(hub_cap(0.21, [pipe[0], DECK + 3.44, pipe[1]], id_quat()));
    // Ivy up the corner by the road.
    parts.extend(creeper(
        &[[-1.30, 0.05], [-1.16, 0.70], [-1.24, 1.30], [-0.95, 1.74]],
        0.34,
        [x, DECK, front],
        id_quat(),
        2,
    ));
    parts
}

fn plate_box(size: [f32; 3], at: [f32; 3]) -> Generator {
    slab(size, at, Coat::PaintedBoards(Hue::Turquoise, 0.14))
}

/// The deck over the bus's roof and its rails.
fn deck() -> Vec<Generator> {
    let mut parts = vec![firm(slab(
        [6.42, 0.14, 2.62],
        [-0.55, DECK - 0.07, 0.10],
        Coat::Boards(0.16),
    ))];
    for x in [-3.2, -1.4, 0.4, 2.2] {
        parts.push(slab([0.14, 0.16, 2.44], [x, DECK - 0.20, 0.10], Coat::Wood));
    }
    let [near, far] = [-1.14, 1.34];
    let post = |x: f32, z: f32| rod([x, DECK - 0.04, z], [x, DECK + 0.95, z], 0.030, Coat::Steel);
    for x in [-0.62, 0.42, 1.46, 2.54] {
        parts.push(post(x, near));
    }
    for (x, z) in [(2.54, 0.10), (2.54, far), (0.30, far), (1.42, far)] {
        parts.push(post(x, z));
    }
    for y in [0.50, 0.94] {
        let y = DECK + y;
        parts.push(rod([-0.66, y, near], [2.58, y, near], 0.024, SUN));
        parts.push(rod(
            [2.54, y, near - 0.04],
            [2.54, y, far + 0.04],
            0.024,
            SUN,
        ));
        parts.push(rod([0.26, y, far], [2.58, y, far], 0.024, SUN));
    }
    parts
}

/// What stands about on the deck.
fn rooftop() -> Vec<Generator> {
    let mut parts = bunting(
        [2.52, DECK + 0.92, -1.17],
        [-0.60, DECK + 0.92, -1.17],
        0.16,
        12,
    );
    for (i, (x, z, coat)) in [
        (2.06, -0.62, TURQUOISE),
        (2.08, 0.92, CORAL),
        (0.02, -0.70, BONE),
    ]
    .into_iter()
    .enumerate()
    {
        let at = [x, DECK, z];
        parts.push(tyre(
            0.33,
            0.21,
            plus(at, [0.0, 0.105, 0.0]),
            id_quat(),
            coat,
        ));
        parts.push(drum(0.21, 0.10, 16, plus(at, [0.0, 0.13, 0.0]), Coat::Soil));
        let bed = plus(at, [0.0, 0.18, 0.0]);
        match i {
            0 => parts.extend(tomato(bed, 0.85, 6, 2)),
            1 => parts.extend(sunflower(bed, 1.20, 0.22, 0.5)),
            _ => {
                parts.extend(bush(bed, 0.24, 0.36, 8, 2));
                parts.extend(flowers(bed, 0.18, 0.40, 5, [CORAL, SUN], 2));
            }
        }
    }
    // A chair cut from the car's own seat, under a red and white umbrella.
    let seat = [1.02, DECK, 0.42];
    let turn = quat_y(0.35);
    parts.push(tipped(
        cushion(
            [0.28, 0.09, 0.27],
            [0.35; 2],
            [8, 18],
            plus(seat, [0.0, 0.34, 0.0]),
            DENIM,
        ),
        turn,
    ));
    parts.push(tipped(
        cushion(
            [0.27, 0.34, 0.07],
            [0.35; 2],
            [8, 18],
            plus(seat, [-0.07, 0.68, 0.24]),
            DENIM,
        ),
        quat_mul(turn, quat_x(0.30)),
    ));
    parts.push(drum(
        0.20,
        0.27,
        12,
        plus(seat, [0.0, 0.13, 0.0]),
        Coat::Wood,
    ));
    parts.extend(stamped(
        umbrella(1.05, [CORAL, BONE], 2.1),
        [1.52, DECK + 2.08, 0.62],
        quat_z(-0.08),
    ));
    parts
}

/// The windmill on its mast behind the house.
fn mill() -> Vec<Generator> {
    let [x, z] = [-3.46, 1.30];
    let top = DECK + 3.55;
    vec![
        rod([x, DECK - 0.10, z], [x, top + 0.10, z], 0.048, Coat::Steel),
        slab([0.12, 0.12, 0.30], [x, top, z - 0.10], Coat::Iron),
        windmill(0.92, [x, top, z - 0.30], [CORAL, BONE], 40.0),
    ]
}

/// The sail over the door: two poles, a cloth in stripes, lamps under it.
fn awning() -> Vec<Generator> {
    let mut parts = Vec::new();
    let [near, far] = [-1.24, -2.95];
    let [high, low] = [G + 2.86, G + 2.30];
    let slope = (high - low).atan2(near - far);
    let long = (near - far).hypot(high - low);
    for i in 0..7 {
        let coat = if i % 2 == 0 { BONE } else { TURQUOISE };
        let x = 2.44 - 0.36 * i as f32;
        let size = [0.362, 0.030 + 0.004 * (i % 2) as f32, long];
        parts.push(tipped(
            slab(size, [x, (high + low) / 2.0, (near + far) / 2.0], coat),
            quat_x(-slope),
        ));
        parts.push(slab(
            [0.340, 0.20 + 0.03 * (i % 2) as f32, 0.026],
            [x, low - 0.09, far - 0.010 - 0.004 * (i % 2) as f32],
            coat,
        ));
    }
    for x in [2.55, 0.36] {
        parts.push(rod(
            [x, G - 0.05, far + 0.04],
            [x, low + 0.10, far + 0.04],
            0.036,
            Coat::Steel,
        ));
    }
    parts.extend(lights(
        [2.55, low - 0.05, far + 0.10],
        [0.36, low - 0.05, far + 0.10],
        0.22,
        7,
    ));
    parts.extend(jar([1.90, high - 0.20, near - 0.30], Coat::Bulb));
    parts.push(rod(
        [1.90, high - 0.20, near - 0.30],
        [1.90, high - 0.04, near - 0.30],
        0.010,
        Coat::Dark,
    ));
    parts
}

/// The beds along the road.
fn garden() -> Vec<Generator> {
    let mut parts = Vec::new();
    let tub = [-1.95, G, -2.20];
    parts.extend(crate::catalogue::items::util::carried(
        bathtub(BONE, Coat::Soil),
        tub,
        quat_y(0.12),
        1.0,
    ));
    let bed = plus(tub, [0.0, 0.66, 0.0]);
    parts.extend(tomato(plus(bed, [-0.42, 0.0, 0.05]), 0.80, 6, 1));
    parts.extend(lettuce(plus(bed, [0.02, 0.0, -0.06]), 0.20, 2));
    parts.extend(tomato(plus(bed, [0.40, 0.0, 0.02]), 0.70, 6, 3));
    parts.extend(sunflower([-3.55, G, -1.72], 2.05, 0.27, 0.1));
    parts.extend(sunflower([-3.05, G, -1.86], 1.62, 0.23, -0.3));
    parts.extend(sunflower([-3.95, G, -1.60], 1.45, 0.22, 0.4));
    parts.extend(sign(
        Sign::Way(-FRAC_PI_2),
        0.62,
        [3.62, G + 1.86, -1.90],
        quat_y(0.14),
    ));
    parts.push(rod(
        [3.62, G - 0.10, -1.84],
        [3.62, G + 2.16, -1.84],
        0.034,
        Coat::Steel,
    ));
    for (i, [x, z]) in [
        [3.62, -1.90],
        [2.75, -1.35],
        [-0.55, -1.40],
        [-1.10, -2.70],
        [-2.85, -2.62],
        [4.40, -1.10],
        [4.55, 0.95],
        [-4.05, -0.90],
        [-4.10, 1.25],
        [-1.60, 1.55],
    ]
    .into_iter()
    .enumerate()
    {
        parts.extend(grass([x, G, z], 0.30 + 0.06 * (i % 2) as f32, i % 3));
    }
    parts
}
