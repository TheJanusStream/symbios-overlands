//! Fuel depot - a Post-Apocalypse secondary: a filling station that sells
//! sunflower oil (#972). The round-edged canopy, the two pumps with their
//! glass globes and the sign on its mast are the old road's; the sunflowers
//! stand on the canopy, where nothing eats them, and on the sign. The
//! lorry's tank beside it has become a whale: turquoise back, pale belly,
//! flukes of sheet metal, and a spout where its hatch was.

use std::f32::consts::{FRAC_PI_2, PI};

use crate::catalogue::items::fx::light::{Lamp, lit};
use crate::catalogue::items::util::{
    boss, carried, cushion, drum, firm, footing, hoop, id_quat, jitter, limb, plus, quat_mul,
    quat_x, quat_y, quat_z, slab, tipped, with_cut, worn,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::bodies::{ALL, Shell};
use super::coats::{BONE, CORAL, Coat, DENIM, Hue, SUN, TURQUOISE};
use super::garden::{bush, creeper, flowers, grass, lettuce, sunflower};
use super::salvage::{bound, bulb, lights, oil_drum, quilt, rod, stamped, tyre};
use super::stencils::{Sign, arrow, cut, dot, sign, star, sun};
use super::yard::{G, door, stood, window, yard};

pub struct FuelDepot;

impl CatalogueEntry for FuelDepot {
    fn slug(&self) -> &'static str {
        "fuel_depot"
    }
    fn name(&self) -> &'static str {
        "Fuel Depot"
    }
    fn description(&self) -> &'static str {
        "Filling station that presses sunflower oil: a field on its canopy, its tank painted as a whale."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    /// Leads a settlement of its theme as its landmark (#1783).
    fn leads(&self) -> bool {
        true
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::PostApoc]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::POSTAPOC_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 6.0,
            min_spawn_dist: 36.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The forecourt's top, and the canopy over it.
const F: f32 = G + 0.12;
const CANOPY: Shell = Shell {
    half: [3.15, 0.24, 1.95],
    at: [1.55, F + 3.62, -0.95],
    rise: 0.25,
    plan: 0.36,
};
/// The canopy's two columns.
const COLUMNS: [[f32; 2]; 2] = [[-0.45, -0.55], [3.55, -0.55]];

fn build_tree() -> Generator {
    let mut whole = vec![firm(worn(
        [6.7, 0.40, 6.6],
        0.05,
        [1.55, F - 0.20, 0.30],
        Coat::Concrete,
    ))];
    whole.extend(canopy());
    whole.extend(kiosk());
    whole.extend(whale());
    stood(
        yard([5.95, 4.7]),
        footing(9.4, 7.4, [0.0, 0.0], 6.0),
        whole,
        vec![
            pump(2.45, CORAL, SUN),
            pump(0.65, TURQUOISE, BONE),
            mast(),
            barrels(),
            planting(),
        ],
    )
}

fn canopy() -> Vec<Generator> {
    let [x, y, z] = CANOPY.at;
    let band = |low: f32, high: f32, grow: f32, coat: Coat| {
        let heights = [low, high].map(|h| CANOPY.share_at(y + h));
        CANOPY.skin(grow, heights, ALL, [4, 48], coat)
    };
    let mut parts = vec![
        CANOPY.body([10, 48], Coat::Worn(Hue::Bone)),
        band(-0.13, -0.02, 0.022, CORAL),
        band(0.02, 0.09, 0.018, TURQUOISE),
        // Earth in it, held by its own rim.
        cushion(
            [2.95, 0.10, 1.76],
            [0.3, 0.36],
            [6, 40],
            [x, y + 0.20, z],
            Coat::Soil,
        ),
    ];
    for [cx, cz] in COLUMNS {
        parts.push(firm(drum(
            0.15,
            3.50,
            18,
            [cx, F + 1.70, cz],
            Coat::Worn(Hue::Bone),
        )));
        parts.push(drum(0.165, 0.34, 18, [cx, F + 0.95, cz], CORAL));
        parts.push(drum(0.168, 0.12, 18, [cx, F + 1.30, cz], TURQUOISE));
        parts.push(drum(0.24, 0.10, 18, [cx, F + 0.04, cz], Coat::Steel));
        parts.push(drum(0.30, 0.08, 18, [cx, y - 0.25, cz], Coat::Steel));
    }
    // The lamp in its ceiling: the light of the forecourt.
    let ceiling = y - CANOPY.half[1];
    parts.push(drum(0.34, 0.07, 22, [x, ceiling - 0.01, z], Coat::Chrome));
    parts.push(lit(
        drum(0.27, 0.05, 20, [x, ceiling - 0.045, z], Coat::Lamp),
        Lamp::Street { over: 3.3 },
    ));
    // The field on top.
    let top = y + 0.28;
    for i in 0..9 {
        let across = i as f32 - 4.0;
        let row = (i % 2) as f32;
        let at = [
            x + 0.66 * across,
            top,
            z - 1.18 + 1.05 * row + 0.12 * jitter(i, 2),
        ];
        let high = 1.12 + 0.30 * row + 0.16 * jitter(i, 3);
        parts.extend(sunflower(
            at,
            high,
            0.25 + 0.03 * jitter(i, 4),
            0.22 * jitter(i, 5),
        ));
    }
    for i in 0..14 {
        let at = [
            x + 0.80 * ((i % 7) as f32 - 3.0) + if i < 7 { 0.0 } else { 0.38 },
            top - 0.03,
            z + if (i % 2 == 0) == (i < 7) { -0.78 } else { 0.95 },
        ];
        if i % 7 == 6 && i > 7 {
            continue;
        }
        if i < 7 {
            parts.extend(bush(at, 0.36, 0.44, 7, i % 2));
        } else {
            parts.extend(lettuce(at, 0.30, i % 2));
        }
    }
    parts.extend(creeper(
        &[[2.55, 0.10], [2.70, -0.44]],
        0.32,
        [x - 4.35, y, z - CANOPY.half[2] + 0.02],
        id_quat(),
        4,
    ));
    parts
}

/// A pump of the old road at `x` on its island: rounded shoulders, a dial, a
/// sunflower on its breast and a globe that lights from dusk.
fn pump(x: f32, coat: Coat, breast: Coat) -> Vec<Generator> {
    let at = [x, F, -0.95];
    let on = |dx: f32, y: f32, dz: f32| plus(at, [dx, y, dz]);
    let mut parts = vec![
        firm(worn(
            [1.10, 0.20, 0.78],
            0.10,
            on(0.0, 0.08, 0.0),
            Coat::Concrete,
        )),
        firm(cushion(
            [0.31, 0.66, 0.23],
            [0.28, 0.34],
            [14, 24],
            on(0.0, 0.82, 0.0),
            coat,
        )),
        worn([0.70, 0.14, 0.54], 0.05, on(0.0, 0.24, 0.0), Coat::Rubber),
        slab([0.44, 0.48, 0.04], on(0.0, 0.62, -0.222), breast),
        dot(0.17, 0.05, on(0.0, 1.14, -0.222), Coat::Chrome),
        dot(0.145, 0.05, on(0.0, 1.14, -0.232), BONE),
        dot(0.17, 0.05, on(0.0, 1.14, 0.222), Coat::Chrome),
        dot(0.145, 0.05, on(0.0, 1.14, 0.232), BONE),
        slab([0.018, 0.12, 0.02], on(0.020, 1.17, -0.260), Coat::Dark),
        cut(
            &star(9, 0.6),
            [0.34; 2],
            on(0.0, 0.62, -0.254),
            id_quat(),
            if breast == SUN { CORAL } else { SUN },
        ),
        dot(0.075, 0.02, on(0.0, 0.62, -0.262), Coat::Seeds),
        drum(0.10, 0.10, 14, on(0.0, 1.51, 0.0), Coat::Chrome),
        boss([0.20, 0.20, 0.13], [12, 20], on(0.0, 1.73, 0.0), Coat::Bulb),
        // The nozzle in its hook, and its hose.
        rod(
            on(-0.33, 0.96, -0.05),
            on(-0.38, 1.16, -0.10),
            0.026,
            Coat::Steel,
        ),
        slab([0.10, 0.10, 0.10], on(-0.31, 0.98, -0.03), Coat::Dark),
    ];
    let hose = [
        [-0.35, 0.98, -0.05],
        [-0.46, 0.62, -0.12],
        [-0.42, 0.36, -0.10],
        [-0.34, 0.50, -0.02],
        [-0.28, 0.74, 0.02],
    ];
    parts.push(limb(
        &hose.map(|[dx, y, dz]| {
            let [x, y, z] = on(dx, y, dz);
            [x, y, z, 0.021]
        }),
        [6, 4],
        Coat::Rubber,
    ));
    parts
}

/// The hut behind the pumps: quilted walls, and the oil in its window.
fn kiosk() -> Vec<Generator> {
    let at = [1.75, F, 2.15];
    let [w, h, d] = [3.9, 2.55, 2.0];
    let front = at[2] - d / 2.0;
    let mut parts = vec![firm(slab(
        [w, h, d],
        plus(at, [0.0, h / 2.0 - 0.02, 0.0]),
        Coat::Ribbed(Hue::Turquoise),
    ))];
    let quilted = [BONE, SUN, TURQUOISE, CORAL, BONE, DENIM];
    parts.extend(stamped(
        quilt([w - 0.10, 0.82], [6, 2], &quilted, 4),
        [at[0], F + 0.45, front - 0.030],
        id_quat(),
    ));
    // The shop window, bottles of oil on its shelf.
    let shop = [at[0] + 0.72, F + 1.55, front - 0.012];
    parts.extend(window([1.90, 1.10], shop, id_quat(), BONE, Coat::Room));
    parts.push(slab(
        [2.06, 0.05, 0.30],
        plus(shop, [0.0, -0.57, -0.10]),
        Coat::Wood,
    ));
    for i in 0..9 {
        let x = 0.86 - 0.215 * i as f32;
        let tall = 0.26 + 0.05 * (i % 3) as f32;
        let coat = [Coat::Amber, Coat::Honey, Coat::Bottle][i % 3];
        let foot = plus(shop, [x, -0.545, -0.135]);
        parts.push(bulb(plus(foot, [0.0, tall / 2.0, 0.0]), [0.10, tall], coat));
        parts.push(drum(
            0.022,
            0.10,
            8,
            plus(foot, [0.0, tall + 0.04, 0.0]),
            Coat::Wood,
        ));
    }
    parts.extend(door(
        [0.80, 1.96],
        [at[0] - 1.18, F, front - 0.012],
        id_quat(),
        [CORAL, BONE],
        Coat::Room,
    ));
    // A flat roof of sheet that falls to the back.
    let tilt = quat_x(0.10);
    parts.push(tipped(
        firm(slab(
            [w + 0.50, 0.09, d + 0.60],
            plus(at, [0.0, h + 0.04, 0.05]),
            Coat::Ribbed(Hue::Coral),
        )),
        tilt,
    ));
    parts.push(slab(
        [w + 0.10, 0.22, 0.05],
        [at[0], F + h - 0.09, front - 0.022],
        SUN,
    ));
    for (e, points) in [(-1.0, 1.0), (0.0, 1.0), (1.0, 1.0)] {
        let place = [at[0] + e * 1.2, F + h - 0.09, front - 0.056];
        parts.push(arrow(0.34, place, quat_z(points * FRAC_PI_2), Coat::Dark));
    }
    // Its back and its sides, which the yard sees.
    let back = at[2] + d / 2.0;
    parts.extend(stamped(
        quilt(
            [w - 0.40, 1.50],
            [5, 3],
            &[TURQUOISE, BONE, SUN, DENIM, CORAL, BONE, TURQUOISE],
            8,
        ),
        [at[0], F + 1.05, back + 0.030],
        quat_y(PI),
    ));
    // A sun for the whale to look at.
    parts.extend(carried(
        sun(0.70, [0.0; 3], SUN, CORAL),
        [at[0] - w / 2.0 - 0.012, F + 1.36, at[2]],
        quat_y(FRAC_PI_2),
        1.0,
    ));
    parts.extend(creeper(
        &[
            [-0.98, 0.0],
            [-0.70, 0.75],
            [-0.90, 1.45],
            [-0.45, 2.10],
            [0.30, 2.30],
        ],
        0.38,
        [at[0] + w / 2.0, F, at[2]],
        quat_y(-FRAC_PI_2),
        1,
    ));
    parts
}

/// The lorry's tank that is a whale: along X, its nose to the pumps.
fn whale() -> Vec<Generator> {
    let at = [-3.28, G + 1.42, 0.10];
    let half = [0.98, 2.05, 0.98];
    let lie = quat_z(FRAC_PI_2);
    let tank = |grow: f32, path: [f32; 2], along: [f32; 2], mesh: [u32; 2], coat: Coat| {
        let part = cushion(half.map(|v| v + grow), [0.55, 1.0], mesh, at, coat);
        let mut part = tipped(part, lie);
        if path != ALL || along != ALL {
            part.kind = with_cut(part.kind, path, along, 0.95);
        }
        part
    };
    let on = |x: f32, y: f32, z: f32| plus(at, [x, y, z]);
    let mut parts = vec![
        firm(tank(0.0, ALL, ALL, [20, 32], Coat::Worn(Hue::Turquoise))),
        // The pale belly, up to its mouth.
        tank(0.014, [0.295, 0.705], [0.05, 0.95], [18, 14], BONE),
    ];
    // The straps that held it to the lorry, on two saddles of concrete.
    for x in [-1.05, 1.05] {
        parts.push(tipped(
            hoop([0.985, 0.030], [6, 32], on(x, 0.0, 0.0), Coat::Iron),
            lie,
        ));
        parts.push(firm(slab(
            [0.42, 0.78, 1.72],
            [at[0] + x, G + 0.28, at[2]],
            Coat::Concrete,
        )));
        parts.push(slab(
            [0.48, 0.14, 1.52],
            [at[0] + x, G + 0.66, at[2]],
            Coat::Rubber,
        ));
    }
    for side in [-1.0, 1.0] {
        // An eye, and the line of its mouth round the nose.
        let face = if side < 0.0 { id_quat() } else { quat_y(PI) };
        let eye = on(1.38, 0.10, side * 0.900);
        let look = quat_mul(face, quat_y(side * -0.28));
        let disc = |r: f32, out: f32, coat: Coat| {
            let mut spot = dot(
                r,
                0.05,
                plus(eye, [0.03 * out, 0.0, side * 0.034 * out]),
                coat,
            );
            spot.transform.rotation = quat_mul(look, quat_x(FRAC_PI_2));
            spot
        };
        parts.push(disc(0.135, 0.0, BONE));
        parts.push(disc(0.090, 0.5, Coat::Dark));
        parts.push(disc(0.030, 1.0, BONE));
        // A flipper cut from a bonnet.
        const FLIPPER: [[f32; 2]; 7] = [
            [0.0, 0.70],
            [0.20, 1.0],
            [0.46, 0.92],
            [0.86, 0.40],
            [1.0, 0.0],
            [0.70, 0.12],
            [0.30, 0.42],
        ];
        let lean = quat_mul(face, quat_x(0.55));
        let mut fin = cut(
            &FLIPPER,
            [1.05, 0.72],
            on(0.36, -0.72, side * 0.98),
            lean,
            TURQUOISE,
        );
        if side > 0.0 {
            // The same fin seen from the other flank.
            fin = cut(
                &FLIPPER.map(|[x, y]| [1.0 - x, y]),
                [1.05, 0.72],
                on(0.36, -0.72, side * 0.98),
                lean,
                TURQUOISE,
            );
        }
        parts.push(fin);
    }
    // The tail: a tapering pipe that lifts, and its flukes.
    let run = [
        [-1.78, -0.02, 0.62],
        [-2.10, 0.14, 0.42],
        [-2.32, 0.52, 0.25],
        [-2.36, 0.98, 0.17],
    ];
    parts.push(limb(
        &run.map(|[x, y, r]| {
            let [x, y, z] = on(x, y, 0.0);
            [x, y, z, r]
        }),
        [18, 5],
        Coat::Worn(Hue::Turquoise),
    ));
    const FLUKE: [[f32; 2]; 11] = [
        [0.44, 0.0],
        [0.56, 0.0],
        [0.68, 0.30],
        [0.90, 0.46],
        [1.0, 0.92],
        [0.78, 0.86],
        [0.5, 0.60],
        [0.22, 0.86],
        [0.0, 0.92],
        [0.10, 0.46],
        [0.32, 0.30],
    ];
    let lift = quat_mul(quat_y(0.42), quat_x(-0.16));
    parts.push(cut(
        &FLUKE,
        [1.75, 1.02],
        on(-2.37, 1.40, 0.0),
        lift,
        TURQUOISE,
    ));
    parts.push(cut(
        &FLUKE.map(|[x, y]| [0.5 + (x - 0.5) * 0.86, 0.04 + y * 0.86]),
        [1.75, 1.02],
        on(-2.355, 1.40, -0.032),
        lift,
        Coat::Paint(Hue::Bone),
    ));
    // The hatch, and the breath out of it: a pipe that waters the yard.
    parts.push(drum(0.30, 0.16, 20, on(0.48, 1.00, 0.0), Coat::Steel));
    parts.push(drum(0.34, 0.05, 20, on(0.48, 1.09, 0.0), Coat::Iron));
    parts.push(rod(
        on(0.48, 1.05, 0.0),
        on(0.48, 1.70, 0.0),
        0.040,
        Coat::Chrome,
    ));
    for i in 0..5 {
        let turn = 1.2566 * i as f32 + 0.4;
        let out = |r: f32, y: f32| {
            let [x, y, z] = on(0.48 + r * turn.cos(), y, r * turn.sin());
            [x, y, z, 0.022]
        };
        parts.push(limb(
            &[
                out(0.0, 1.62),
                out(0.10, 2.02),
                out(0.32, 2.16),
                out(0.52, 1.96),
                out(0.56, 1.72),
            ],
            [6, 3],
            Coat::Clear,
        ));
    }
    // The pipe to the pumps, and its valve.
    parts.push(rod(
        on(1.10, -0.92, -0.30),
        on(1.10, -1.24, -0.30),
        0.055,
        Coat::Iron,
    ));
    parts.push(rod(
        on(1.10, -1.20, -0.30),
        on(2.30, -1.20, -0.30),
        0.050,
        Coat::Iron,
    ));
    parts.push(tipped(
        hoop([0.11, 0.016], [6, 16], on(1.10, -1.06, -0.40), CORAL),
        quat_x(FRAC_PI_2),
    ));
    parts.push(rod(
        on(1.10, -1.06, -0.41),
        on(1.10, -1.06, -0.30),
        0.018,
        Coat::Iron,
    ));
    // A ladder up to the hatch, behind.
    for x in [0.28, 0.68] {
        parts.push(rod(
            [at[0] + x, G - 0.05, at[2] + 1.12],
            on(x, 0.86, 0.62),
            0.024,
            Coat::Steel,
        ));
    }
    for k in 0..5 {
        let t = 0.14 + 0.18 * k as f32;
        let y = (G - 0.05) + t * (0.86 + at[1] - G + 0.05);
        let z = at[2] + 1.12 - 0.50 * t;
        parts.push(rod(
            [at[0] + 0.26, y, z],
            [at[0] + 0.70, y, z],
            0.018,
            Coat::Steel,
        ));
    }
    parts
}

/// The sign on its mast: a sunflower two metres across over an arrow, seen
/// from both sides.
fn mast() -> Vec<Generator> {
    let [x, z] = [5.02, -2.55];
    let head = G + 5.35;
    let mut parts = vec![
        firm(drum(
            0.085,
            5.1,
            14,
            [x, G + 2.45, z],
            Coat::Worn(Hue::Bone),
        )),
        drum(0.30, 0.22, 16, [x, G + 0.06, z], Coat::Concrete),
        drum(0.70, 0.11, 24, [x, head, z], Coat::Iron),
        drum(0.50, 0.16, 24, [x, head, z], Coat::Seeds),
        drum(0.26, 0.20, 20, [x, head, z], Coat::Wood),
    ];
    for part in parts.iter_mut().skip(2) {
        part.transform.rotation = quat_x(FRAC_PI_2);
    }
    let ring = star(13, 0.62);
    for (e, face) in [(-1.0, id_quat()), (1.0, quat_y(PI))] {
        parts.push(cut(&ring, [2.10; 2], [x, head, z + 0.030 * e], face, SUN));
        parts.push(cut(
            &ring,
            [1.80; 2],
            [x, head, z + 0.056 * e],
            quat_mul(face, quat_z(0.24)),
            Coat::Lemon,
        ));
        let board = [x, G + 3.72, z + 0.115 * e];
        parts.push(slab([1.30, 0.56, 0.05], board, CORAL));
        parts.push(slab(
            [1.16, 0.44, 0.02],
            plus(board, [0.0, 0.0, 0.026 * e]),
            BONE,
        ));
        let points = if e < 0.0 { -FRAC_PI_2 } else { FRAC_PI_2 };
        parts.push(arrow(
            0.78,
            plus(board, [0.0, 0.0, 0.048 * e]),
            quat_mul(face, quat_z(points)),
            CORAL,
        ));
    }
    parts.extend(lights(
        [x - 0.05, G + 4.42, z],
        [
            CANOPY.at[0] + 2.85,
            CANOPY.at[1] + 0.10,
            CANOPY.at[2] - 1.75,
        ],
        0.18,
        4,
    ));
    parts
}

fn barrels() -> Vec<Generator> {
    let mut parts = Vec::new();
    for (i, (x, z, coat, band)) in [
        (-1.62, -1.72, Hue::Coral, BONE),
        (-2.30, -1.98, Hue::Sun, DENIM),
        (-1.86, -2.42, Hue::Denim, SUN),
    ]
    .into_iter()
    .enumerate()
    {
        let mut drums = oil_drum([x, G - 0.01, z], Coat::Worn(coat), band, i == 1).into_iter();
        parts.extend(drums.next().map(firm));
        parts.extend(drums);
        if i == 1 {
            // One is full of heads waiting for the press.
            parts.push(drum(0.27, 0.06, 18, [x, G + 0.78, z], Coat::Seeds));
            for k in 0..4 {
                let turn = 1.57 * k as f32;
                let at = [
                    x + 0.12 * turn.cos(),
                    G + 0.86 + 0.02 * k as f32,
                    z + 0.12 * turn.sin(),
                ];
                let lie = quat_mul(quat_y(turn), quat_x(FRAC_PI_2 - 0.3));
                parts.push(cut(&star(11, 0.6), [0.30; 2], at, lie, SUN));
                parts.push(tipped(
                    drum(0.075, 0.03, 12, at, Coat::Seeds),
                    quat_mul(lie, quat_x(FRAC_PI_2)),
                ));
            }
        }
    }
    bound(parts)
}

fn planting() -> Vec<Generator> {
    let mut parts = Vec::new();
    for (i, (x, z, coat)) in [
        (4.35, -3.05, SUN),
        (-0.98, -3.10, TURQUOISE),
        (-4.70, -1.62, CORAL),
    ]
    .into_iter()
    .enumerate()
    {
        let y = G;
        parts.push(tyre(0.42, 0.25, [x, y + 0.12, z], id_quat(), coat));
        parts.push(drum(0.27, 0.10, 16, [x, y + 0.17, z], Coat::Soil));
        let bed = [x, y + 0.22, z];
        match i {
            0 => parts.extend(flowers(bed, 0.28, 0.44, 9, [CORAL, BONE], 1)),
            1 => {
                parts.extend(lettuce(bed, 0.27, 1));
                parts.extend(flowers(bed, 0.24, 0.36, 5, [SUN, CORAL], 3));
            }
            _ => {
                parts.extend(bush(bed, 0.30, 0.46, 9, 1));
                parts.extend(flowers(bed, 0.24, 0.52, 5, [SUN, BONE], 2));
            }
        }
    }
    parts.push(rod(
        [-4.95, G - 0.10, -2.55],
        [-4.95, G + 1.96, -2.55],
        0.034,
        Coat::Steel,
    ));
    parts.extend(sign(
        Sign::Bend,
        0.66,
        [-4.95, G + 1.66, -2.60],
        quat_y(-0.12),
    ));
    for (i, [x, z]) in [
        [-4.95, -2.50],
        [-3.30, -1.30],
        [-2.10, 1.15],
        [-4.60, 1.30],
        [-5.05, 0.30],
        [5.10, -2.20],
        [5.05, 1.40],
        [5.00, 3.10],
        [-0.40, 3.75],
        [-1.75, 2.60],
        [0.40, -3.35],
        [2.80, -3.40],
    ]
    .into_iter()
    .enumerate()
    {
        parts.extend(grass([x, G, z], 0.32 + 0.07 * (i % 2) as f32, i % 3));
    }
    parts
}
