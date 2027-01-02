//! Wreck bar - a Post-Apocalypse secondary one walks into (#2174): a bar in
//! the tail half of an airliner that came down here and stayed. Where it was
//! cut off stands a wall of whatever sheet was at hand, with a window in it;
//! its wing is the roof of a terrace, and one of its engines turns as a
//! flower of blades over the door. On the fin is painted what is to be had.
//!
//! Within, the cabin is a cabin still, ribs and a row of round-cornered
//! windows; under its ceiling hang strings of odd lamps. The counter is three
//! car doors, the booth is two rows of the plane's own seats, the cockpit's
//! panel is the radio, and the fire burns in a drum under a hood.

use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, PI, TAU};

use crate::items::fx::chimney_smoke;
use crate::items::fx::fire::{Blaze, Fire};
use crate::items::indoors::{OVER, Opening, Wall, burning, keeper, massed, pane, row, slid, stoop};
use crate::items::util::{
    attach, boss, carried, drum, finish, firm, footing, glow, id_quat, jitter, limb, plus,
    quat_mul, quat_x, quat_y, quat_z, seat, slab, steady, tipped, turning, window_card,
};
use crate::making::bind_tight;
use crate::making::light::{Lamp, lit};
use crate::making::wrought::{P, Wrought};
use crate::pds::{Generator, SovereignMaterialSettings};
use crate::seeded::ThemeArchetype;
use crate::{CatalogueEntry, Footprint, StructureRole};

use super::coats::{BONE, CORAL, Coat, DENIM, Hue, SUN, TURQUOISE};
use super::garden::{bush, creeper, grass, sunflower};
use super::salvage::tyre;

/// The floor over the ground, half the cabin's length, and its axis over the
/// floor: it lies in the earth to above its belly.
const FLOOR: f32 = 0.36;
const HALF: f32 = 4.00;
const AXIS: f32 = 1.08;
/// From the axis to the flat of a stave within, how thick the hull is, and
/// by how much each of its sixteen staves is turned on from the last.
const R: f32 = 2.50;
const SKIN: f32 = 0.16;
const STEP: f32 = TAU / 16.0;
/// The stave with the windows, a little taller than its flat.
const BELT: f32 = 1.05;
/// The cabin's windows: how wide and high, and where they are to either side.
const WIN: [f32; 2] = [0.66, 0.80];
const WINDOWS: [f32; 3] = [1.75, 2.65, 3.55];
/// The front of the doorway, half its width, its height.
const FACE: f32 = -2.86;
const DOOR: f32 = 0.62;
const HEAD: f32 = 2.16;
/// The front edge of the deck.
const DECK: f32 = -4.40;

pub struct WreckBar;

impl CatalogueEntry for WreckBar {
    fn slug(&self) -> &'static str {
        "wreck_bar"
    }
    fn name(&self) -> &'static str {
        "Wreck Bar"
    }
    fn description(&self) -> &'static str {
        "Bar one walks into, in the tail of an airliner that stayed where it came down: an engine turns like a flower over the door, strings of odd lamps, a counter of car doors, a terrace under the wing."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::PostApoc]
    }
    fn prosperity_band(&self) -> crate::seeded::ProsperityBand {
        super::POSTAPOC_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 6.3,
            min_spawn_dist: 30.0,
        }
    }
    fn walk_in(&self) -> Option<f32> {
        Some(FLOOR - OVER)
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

// ---------------------------------------------------------------------------
// What it is put together from
// ---------------------------------------------------------------------------

/// What small things are drawn in: the theme's coats, and the glass of lamps
/// that burn by day as well, for a cabin is dim at noon.
#[derive(Clone, Copy, PartialEq)]
enum Of {
    C(Coat),
    Warm,
    Red,
    Sea,
    Gold,
    Cream,
}

impl From<Of> for SovereignMaterialSettings {
    fn from(of: Of) -> Self {
        match of {
            Of::C(coat) => coat.into(),
            Of::Warm => glow([1.0, 0.60, 0.24], 1.9),
            Of::Red => glow([1.0, 0.13, 0.07], 1.6),
            Of::Sea => glow([0.08, 0.72, 0.60], 1.3),
            Of::Gold => glow([1.0, 0.36, 0.05], 1.6),
            Of::Cream => ceiling(),
        }
    }
}

use Of::C;
type Tin = Wrought<Of>;

/// The lining overhead does not shine.
fn ceiling() -> SovereignMaterialSettings {
    finish([0.800, 0.690, 0.500], 0.95, 0.0)
}

const STEEL: Of = C(Coat::Steel);
const CHROME: Of = C(Coat::Chrome);
const DARK: Of = C(Coat::Dark);
const IRON: Of = C(Coat::Iron);

fn on(x: f32, up: f32, z: f32) -> [f32; 3] {
    [x, FLOOR + up, z]
}

/// What looks at the front is turned to look down the cabin, from the tail.
fn astern() -> crate::pds::Fp4 {
    quat_y(-FRAC_PI_2)
}

/// A bottle `tall` to its shoulder.
fn bottle(coat: Of, tall: f32) -> Tin {
    let mut w = Tin::new();
    w.drum(coat, [0.042, tall], [0.0, tall / 2.0, 0.0], id_quat(), 0.0);
    w.drum(
        coat,
        [0.040, 0.13],
        [0.0, tall + 0.062, 0.0],
        id_quat(),
        0.62,
    );
    w
}

/// A tin with something green in it, and flowers of `coat`.
fn planted(tin: Of, coat: Of) -> Tin {
    let mut w = Tin::new();
    w.drum(tin, [0.095, 0.17], [0.0, 0.085, 0.0], id_quat(), 0.0);
    w.drum(STEEL, [0.100, 0.015], [0.0, 0.165, 0.0], id_quat(), 0.0);
    let mut leaf = Tin::new();
    leaf.petal(
        C(Coat::Leaf),
        &[[0.01, 0.16, 0.02], [0.10, 0.30, 0.050], [0.19, 0.31, 0.0]],
    );
    w.round(&leaf, 6, 0.2);
    let mut stalk = Tin::new();
    stalk.petal(
        C(Coat::Shoot),
        &[[0.0, 0.16, 0.016], [0.045, 0.38, 0.030], [0.07, 0.47, 0.0]],
    );
    stalk.drum(coat, [0.042, 0.04], [0.075, 0.44, 0.0], quat_z(-0.5), 0.5);
    w.round(&stalk, 3, 0.7);
    w
}

// ---------------------------------------------------------------------------
// The hull
// ---------------------------------------------------------------------------

/// The middle of stave `k`, `r` from the axis: the first looks to the front,
/// the next ones go up and over to the back.
fn about(k: i32, r: f32, x: f32) -> [f32; 3] {
    let (s, c) = (k as f32 * STEP).sin_cos();
    on(x, AXIS + r * s, -r * c)
}

/// One stave of the hull from `x0` to `x1`, its skin and its lining.
fn stave(
    k: i32,
    [x0, x1]: [f32; 2],
    outside: Coat,
    inside: impl Into<SovereignMaterialSettings>,
) -> [Generator; 2] {
    let turn = quat_x(k as f32 * STEP);
    let wide = |r: f32| 2.0 * r * (STEP / 2.0).tan();
    // Every other one ends a hair sooner, for they lap at their edges.
    let (long, x) = (x1 - x0 - 0.008 * (k & 1) as f32, (x0 + x1) / 2.0);
    [
        tipped(
            firm(slab(
                [long, wide(R + SKIN), 0.085],
                about(k, R + SKIN - 0.0425, x),
                outside,
            )),
            turn,
        ),
        tipped(
            firm(slab(
                [long - 0.02, wide(R + 0.085), 0.085],
                about(k, R + 0.0425, x),
                inside,
            )),
            turn,
        ),
    ]
}

/// A window's frame through the hull, its corners cut off.
fn frame() -> Tin {
    let [w, h] = WIN.map(|v| v / 2.0);
    const CUT: f32 = 0.17;
    let mut frame = Tin::new();
    let path: Vec<P> = [
        [w, CUT - h],
        [w, h - CUT],
        [w - CUT, h],
        [CUT - w, h],
        [-w, h - CUT],
        [-w, CUT - h],
        [CUT - w, -h],
        [w - CUT, -h],
    ]
    .to_vec();
    frame.ring(C(CORAL), &path, 0.10, SKIN + 0.07, 0.0);
    for (x, y) in [(1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)] {
        frame.block_turned(
            C(BONE),
            [0.11, 0.25, SKIN + 0.02],
            [x * (w - 0.018), y * (h - 0.018), 0.0],
            quat_z(x * y * FRAC_PI_4),
        );
    }
    frame
}

fn hull() -> Vec<Generator> {
    let mut parts = Vec::new();
    let roof = Coat::Worn(Hue::Turquoise);
    for k in -1..=9_i32 {
        let outside = match k {
            -1 | 9 => Coat::Worn(Hue::Rust),
            _ => roof,
        };
        let inside: SovereignMaterialSettings = match k {
            -1 | 9 => Coat::PaintedBoards(Hue::Denim, 0.14).into(),
            1 | 7 => TURQUOISE.into(),
            _ => ceiling(),
        };
        match k {
            0 | 8 => {}
            -1 | 1 => {
                for run in [[-HALF, -DOOR - 0.07], [DOOR + 0.07, HALF]] {
                    parts.extend(stave(k, run, outside, inside.clone()));
                }
            }
            _ => parts.extend(stave(k, [-HALF, HALF], outside, inside)),
        }
    }
    // The belt of windows, in front and behind.
    let [wide, high] = WIN;
    let hole = |x: f32| Opening::window(x, wide, [(BELT - high) / 2.0, (BELT + high) / 2.0]);
    let [a, b, c] = WINDOWS;
    let front = [
        hole(-c),
        hole(-b),
        hole(-a),
        Opening::door(0.0, 2.0 * DOOR + 0.14, BELT),
        hole(a),
        hole(b),
        hole(c),
    ];
    let back = [hole(a), hole(b), hole(c)];
    let mut w = Tin::new();
    let frame = frame();
    let sides: [(&[Opening], f32, crate::pds::Fp4); 2] =
        [(&front, -1.0, id_quat()), (&back, 1.0, quat_y(PI))];
    for (openings, side, turn) in sides {
        let belt = Wall {
            wide: 2.0 * HALF,
            tall: BELT,
            thick: SKIN,
            openings,
        };
        parts.extend(carried(
            belt.lined(Coat::Worn(Hue::Bone), BONE),
            on(0.0, AXIS - BELT / 2.0, side * (R + SKIN)),
            turn,
            1.0,
        ));
        for hole in openings.iter().filter(|hole| hole.sill > 0.0) {
            w.set(
                &frame,
                on(-side * hole.x, AXIS, side * (R + SKIN / 2.0)),
                turn,
            );
        }
    }
    // One card behind each three of them; between them it is in the wall.
    for (x, side) in [(-b, -1.0), (b, -1.0), (-b, 1.0)] {
        parts.push(pane(
            on(x, AXIS, side * (R + SKIN / 2.0)),
            [c - a + wide, high],
            window_card([0.30, 0.34, 0.32], 1, 1, 0.10, 0.01),
        ));
    }
    // Two stripes along the belt, and the hoops the staves are riveted to,
    // within and without.
    for y in [-0.47, 0.47] {
        for e in [-1.0, 1.0] {
            let long = HALF - DOOR - 0.15;
            w.block(
                C(CORAL),
                [long, 0.055, 0.02],
                on(e * (HALF - long / 2.0), AXIS + y, -(R + SKIN + 0.004)),
            );
        }
        w.block(
            C(CORAL),
            [2.0 * HALF, 0.055, 0.02],
            on(0.0, AXIS + y, R + SKIN + 0.004),
        );
    }
    let round = quat_mul(quat_y(FRAC_PI_2), quat_z(STEP / 2.0));
    let far = (STEP / 2.0).cos();
    let mut rib = Tin::new();
    rib.annulus(C(SUN), [(R - 0.03) / far, 0.09, 0.09], 16, 0.0);
    for x in [1.05, 2.20, 3.10] {
        for e in [-1.0, 1.0] {
            w.set(&rib, on(e * x, AXIS, 0.0), round);
        }
    }
    let mut band = Tin::new();
    band.annulus(C(BONE), [(R + SKIN) / far, 0.05, 0.10], 16, 0.0);
    for x in [-3.10, -1.34, 1.34, 3.10] {
        w.set(&band, on(x, AXIS, 0.0), round);
    }
    let mut hoop = Tin::new();
    hoop.annulus(C(CORAL), [(R + SKIN + 0.02) / far, 0.14, 0.30], 16, 0.0);
    w.set(&hoop, on(-HALF, AXIS, 0.0), round);
    parts.push(w.part([0.0; 3], id_quat()));
    // Where the skin was holed there is another sheet over it.
    for (k, x, size, coat) in [
        (2, -2.55, [1.25, 0.86], Coat::Ribbed(Hue::Sun)),
        (3, -1.20, [0.95, 0.74], Coat::Worn(Hue::Coral)),
        (1, -3.50, [0.75, 0.70], Coat::Worn(Hue::Denim)),
        (7, 2.30, [1.50, 0.88], Coat::Ribbed(Hue::Coral)),
        (8, 2.75, [1.15, 0.84], Coat::Ribbed(Hue::Sun)),
        (8, 1.30, [1.00, 0.70], Coat::Worn(Hue::Denim)),
        (6, -1.90, [1.30, 0.76], Coat::Worn(Hue::Bone)),
    ] {
        parts.push(tipped(
            firm(slab(
                [size[0], size[1], 0.04],
                about(k, R + SKIN + 0.008, x),
                coat,
            )),
            quat_mul(
                quat_x(k as f32 * STEP),
                quat_z(0.05 * jitter(k as usize, 3)),
            ),
        ));
    }
    parts
}

/// The tail behind the cabin, its fin with the sign, the planes at its foot.
fn tail() -> Vec<Generator> {
    let roof = Coat::Worn(Hue::Turquoise);
    let mid = FLOOR + AXIS;
    let mut parts = vec![
        firm(limb(
            &[
                // Straight on at first, or its end would lean into the cabin.
                [-HALF - 0.02, mid, 0.0, 2.66],
                [-HALF - 0.45, mid + 0.02, 0.0, 2.56],
                [-5.00, mid + 0.20, 0.0, 2.10],
                [-5.56, mid + 0.55, 0.0, 1.38],
                [-6.05, mid + 0.95, 0.0, 0.66],
            ],
            [20, 3],
            roof,
        )),
        // The bulkhead between it and the cabin.
        tipped(
            firm(drum(
                2.56,
                0.08,
                16,
                on(-HALF + 0.065, AXIS, 0.0),
                TURQUOISE,
            )),
            quat_z(FRAC_PI_2),
        ),
    ];
    let mut w = Tin::new();
    let lean = quat_z(0.27);
    w.stump(
        C(CORAL),
        [1.90, 3.30, 0.20],
        [-5.32, mid + 3.25, 0.0],
        lean,
        0.42,
    );
    w.stump(
        C(BONE),
        [1.20, 0.34, 0.16],
        [-5.79, mid + 4.95, 0.0],
        lean,
        0.10,
    );
    // The rudder's own line.
    w.block_turned(
        DARK,
        [0.03, 2.60, 0.22],
        [-5.86, mid + 3.20, 0.0],
        quat_z(0.13),
    );
    let mut sign = Tin::new();
    sign.coin(C(BONE), [0.66, 0.05], [0.0; 3]);
    sign.sheet(
        C(TURQUOISE),
        &[[-0.35, 0.25], [0.0, -0.12], [0.35, 0.25]],
        -0.032,
    );
    sign.sheet(
        C(CORAL),
        &[[-0.27, 0.19], [0.0, -0.10], [0.27, 0.19]],
        -0.038,
    );
    sign.block(C(TURQUOISE), [0.045, 0.28, 0.02], [0.0, -0.24, -0.028]);
    sign.block(C(TURQUOISE), [0.34, 0.050, 0.02], [0.0, -0.39, -0.028]);
    let sun: Vec<P> = (0..20_u32)
        .map(|i| {
            let (s, c) = (TAU * i as f32 / 20.0).sin_cos();
            let r = if i.is_multiple_of(2) { 0.20 } else { 0.13 };
            [r * s, r * c]
        })
        .collect();
    sign.sheet_turned(C(SUN), &sun, [0.30, 0.30, -0.046], id_quat());
    let mut bulb = Tin::new();
    bulb.coin(C(Coat::Bulb), [0.045, 0.08], [0.0, 0.66, -0.02]);
    sign.dialled(&bulb, 12);
    for (z, turn) in [(-0.10, id_quat()), (0.10, quat_y(PI))] {
        w.set(&sign.scaled(0.80), [-5.27, mid + 3.15, z], turn);
    }
    parts.push(w.part([0.0; 3], id_quat()));
    for e in [-1.0, 1.0] {
        parts.push(firm(slab(
            [1.00, 0.10, 1.60],
            [-5.05, mid + 0.50, e * 1.85],
            Coat::Worn(Hue::Bone),
        )));
    }
    let mut w = Tin::new();
    for (i, x) in [-5.35, -5.02, -4.72].into_iter().enumerate() {
        let coats = [
            (C(SUN), C(CORAL)),
            (C(DENIM), C(SUN)),
            (C(BONE), Of::C(Coat::Paint(Hue::Rose))),
        ];
        w.set(
            &planted(coats[i].0, coats[i].1),
            [x, mid + 0.55, -2.38 + 0.10 * (i % 2) as f32],
            quat_y(i as f32),
        );
    }
    parts.push(w.part([0.0; 3], id_quat()));
    parts
}

/// The wall where the plane was cut off: wider than the plane, and of what
/// there was; its window looks along the street.
fn gable() -> Vec<Generator> {
    const LOW: f32 = -0.34;
    const TALL: f32 = 3.01;
    const WIDE: f32 = 2.10;
    const HOLE: [f32; 2] = [0.82, 2.02];
    // Its own X is the world's Z.
    let out = quat_y(-FRAC_PI_2);
    let window = [Opening::window(0.0, WIDE, HOLE.map(|y| y - LOW))];
    let wall = Wall {
        wide: 5.56,
        tall: TALL,
        thick: 0.14,
        openings: &window,
    };
    let x = HALF + 0.11;
    let mut parts = carried(
        wall.lined(Coat::Ribbed(Hue::Sun), BONE),
        on(x, LOW, 0.0),
        out,
        1.0,
    );
    parts.push(firm(slab(
        [0.13, 1.36, 3.90],
        on(x - 0.07, LOW + TALL + 0.65, 0.0),
        Coat::Ribbed(Hue::Turquoise),
    )));
    // Its foot is in a sill of concrete.
    parts.push(firm(slab(
        [0.34, 0.66, 5.74],
        on(x - 0.07, -0.57, 0.0),
        Coat::Concrete,
    )));
    let middle = (HOLE[0] + HOLE[1]) / 2.0;
    parts.push(tipped(
        pane(
            on(x - 0.07, middle, 0.0),
            [WIDE, HOLE[1] - HOLE[0]],
            window_card([0.45, 0.10, 0.04], 5, 3, 0.10, 0.02),
        ),
        quat_mul(out, quat_x(-FRAC_PI_2)),
    ));
    let mut w = Tin::new();
    let [a, b] = HOLE;
    w.ring(
        C(CORAL),
        &[
            [-WIDE / 2.0, a],
            [WIDE / 2.0, a],
            [WIDE / 2.0, b],
            [-WIDE / 2.0, b],
        ],
        0.11,
        0.24,
        0.07,
    );
    for x in [-0.35, 0.35] {
        w.block(C(CORAL), [0.05, b - a, 0.07], [x, middle, 0.07]);
    }
    // Sheets over its joints, and a gutter along the top of each half.
    for (coat, size, at, turn) in [
        (C(DENIM), [1.10, 0.80], [-1.98, 1.72], 0.03),
        (C(CORAL), [1.20, 0.70], [1.96, 0.42], -0.04),
        (C(BONE), [0.95, 0.90], [1.02, 3.28], 0.05),
        (C(SUN), [0.90, 0.60], [-0.95, 3.36], -0.03),
        (C(TURQUOISE), [1.30, 0.55], [-1.60, 0.22], 0.02),
    ] {
        w.block_turned(
            coat,
            [size[0], size[1], 0.03],
            [at[0], at[1], -0.012],
            quat_z(turn),
        );
    }
    w.block(
        C(Coat::Wood),
        [5.70, 0.10, 0.22],
        [0.0, LOW + TALL + 0.03, 0.05],
    );
    w.block(
        C(Coat::Wood),
        [4.04, 0.10, 0.22],
        [0.0, LOW + TALL + 1.34, 0.05],
    );
    parts.push(w.part(on(x, 0.0, 0.0), out));
    parts
}

/// The doorway that stands out of the hull, its two leaves and their rail;
/// the lamp beside it, and the engine over it.
fn door() -> Vec<Generator> {
    const LEAF: f32 = DOOR + 0.03;
    const BY: f32 = 0.60;
    const DEEP: f32 = 0.80;
    let z = FACE + DEEP / 2.0;
    let yellow = Coat::Worn(Hue::Sun);
    let mut parts = vec![
        firm(slab(
            [2.0 * DOOR, 0.42, DEEP - 0.01],
            on(0.0, HEAD + 0.21, z),
            yellow,
        )),
        firm(slab(
            [2.0 * DOOR + 0.26, 0.16, DEEP + 0.02],
            on(0.0, -0.085, z),
            Coat::Wood,
        )),
    ];
    for e in [-1.0, 1.0] {
        parts.push(firm(slab(
            [0.13, HEAD + 0.43, DEEP],
            on(e * (DOOR + 0.065), (HEAD + 0.43) / 2.0, z),
            yellow,
        )));
    }
    let z = FACE - 0.050;
    for e in [-1.0_f32, 1.0] {
        let panel = slab(
            [LEAF - 0.006, HEAD - 0.04, 0.05],
            on(e * LEAF / 2.0, HEAD / 2.0, z),
            DENIM,
        );
        let mut w = Tin::new();
        for side in [-1.0, 1.0] {
            let z = 0.030 * side;
            let x = e * LEAF / 2.0;
            // Ribs pressed into the sheet, a round light, a grip.
            for i in 0..4 {
                w.block(
                    C(TURQUOISE),
                    [LEAF - 0.14, 0.07, 0.024],
                    [x, 0.26 + 0.17 * i as f32, z],
                );
            }
            w.block(CHROME, [LEAF - 0.03, 0.10, 0.018], [x, 0.09, z]);
            w.coin(CHROME, [0.235, 0.022], [x, 1.46, z]);
            w.coin(Of::Gold, [0.185, 0.030], [x, 1.46, z]);
            w.block(C(SUN), [0.045, 0.34, 0.06], [e * 0.10, 1.03, z * 1.5]);
        }
        for i in 0..2 {
            w.block_turned(
                CHROME,
                [0.030, 0.40, 0.096 + 0.006 * i as f32],
                [e * LEAF / 2.0, 1.46, 0.0],
                quat_z(FRAC_PI_2 * i as f32 + FRAC_PI_4),
            );
        }
        for x in [0.14, LEAF - 0.14] {
            w.coin(CHROME, [0.060, 0.030], [e * x, HEAD + 0.055, -0.035]);
            w.block(STEEL, [0.05, 0.16, 0.016], [e * x, HEAD - 0.02, -0.030]);
        }
        parts.push(slid(
            panel,
            e * BY,
            vec![w.part(on(0.0, 0.0, z), id_quat())],
        ));
    }
    let mut w = Tin::new();
    w.block(
        STEEL,
        [2.62, 0.05, 0.05],
        on(0.0, HEAD + 0.015, FACE - 0.022),
    );
    w.block(STEEL, [2.62, 0.022, 0.05], on(0.0, 0.010, FACE - 0.050));
    for x in [-1.28, 1.28] {
        w.block(STEEL, [0.05, 0.10, 0.34], on(x, HEAD + 0.015, FACE + 0.14));
    }
    // A headlamp on an arm.
    let lamp = on(-0.98, HEAD + 0.24, FACE - 0.34);
    w.rod(
        STEEL,
        on(-0.68, HEAD + 0.34, FACE + 0.05),
        plus(lamp, [0.0, 0.10, 0.06]),
        0.022,
        0.0,
    );
    w.drum(
        C(CORAL),
        [0.17, 0.16],
        plus(lamp, [0.0, 0.05, 0.0]),
        id_quat(),
        0.55,
    );
    parts.push(lit(
        boss(
            [0.11, 0.075, 0.11],
            [6, 10],
            plus(lamp, [0.0, -0.03, 0.0]),
            Coat::Lamp,
        ),
        Lamp::Bulb { over: 2.2 },
    ));
    // The engine.
    let hub = on(0.0, HEAD + 0.43 + 0.86, FACE + 0.33);
    let mut pod = Tin::new();
    pod.annulus(C(BONE), [0.86, 0.10, 0.76], 16, 0.0);
    pod.annulus(CHROME, [0.87, 0.17, 0.09], 16, -0.40);
    pod.annulus(C(CORAL), [0.875, 0.10, 0.14], 16, -0.14);
    pod.coin(DARK, [0.84, 0.04], [0.0, 0.0, 0.34]);
    pod.coin(C(Coat::Bulb), [0.60, 0.04], [0.0, 0.0, 0.02]);
    pod.rod(DARK, [0.0, 0.0, 0.34], [0.0, 0.0, -0.10], 0.08, 0.0);
    for x in [-0.5, 0.5] {
        pod.rod(STEEL, [x, 0.62, 0.30], [x, 0.30, 1.30], 0.04, 0.0);
    }
    w.set(&pod, hub, id_quat());
    let mut blades = Tin::new();
    let mut two = Tin::new();
    for (i, coat) in [C(TURQUOISE), C(SUN)].into_iter().enumerate() {
        let turn = quat_mul(quat_z(PI / 8.0 * i as f32), quat_y(0.60));
        two.block_turned(
            coat,
            [0.235, 0.62, 0.022],
            crate::making::turned(quat_z(PI / 8.0 * i as f32), [0.0, 0.45, -0.20]),
            turn,
        );
    }
    blades.dialled(&two, 8);
    blades.drum(
        C(CORAL),
        [0.18, 0.24],
        [0.0, 0.0, -0.36],
        quat_x(-FRAC_PI_2),
        0.75,
    );
    parts.push(turning(
        boss(
            [0.17, 0.17, 0.10],
            [6, 12],
            plus(hub, [0.0, 0.0, -0.22]),
            CORAL,
        ),
        [0.0, 0.0, 1.0],
        steady(26.0),
        vec![blades.part(hub, id_quat())],
    ));
    parts.push(w.part([0.0; 3], id_quat()));
    parts
}

// ---------------------------------------------------------------------------
// The cabin
// ---------------------------------------------------------------------------

/// A string of six odd lamps between two ribs, `SPAN` long, from the origin
/// along +X.
const SPAN: f32 = 2.10;
fn string() -> Tin {
    let mut w = Tin::new();
    let low = |t: f32| -0.30 * 4.0 * t * (1.0 - t);
    let run: Vec<[f32; 4]> = (0..=6)
        .map(|i| {
            let t = i as f32 / 6.0;
            [SPAN * t, low(t), 0.0, 0.010]
        })
        .collect();
    w.cane(DARK, &run);
    for i in 0..6 {
        let t = (i as f32 + 0.5) / 6.0;
        let at = [SPAN * t, low(t) - 0.03, 0.0];
        let under = |y: f32| plus(at, [0.0, y, 0.0]);
        w.drum(IRON, [0.030, 0.05], under(0.0), id_quat(), 0.3);
        match i {
            // Jars, a tin with its bottom out, a bottle, a colander.
            0 => w.drum(Of::Warm, [0.060, 0.13], under(-0.085), id_quat(), 0.0),
            1 => {
                w.drum(C(CORAL), [0.085, 0.12], under(-0.065), id_quat(), 0.45);
                w.drum(Of::Warm, [0.055, 0.05], under(-0.135), quat_x(PI), 0.4)
            }
            2 => {
                w.drum(Of::Sea, [0.050, 0.13], under(-0.155), id_quat(), 0.0);
                w.drum(Of::Sea, [0.048, 0.07], under(-0.055), id_quat(), 0.6)
            }
            3 => {
                w.drum(Of::Red, [0.070, 0.06], under(-0.055), id_quat(), 0.35);
                w.drum(Of::Red, [0.070, 0.06], under(-0.115), quat_x(PI), 0.35)
            }
            4 => {
                w.drum(STEEL, [0.110, 0.08], under(-0.055), id_quat(), 0.5);
                w.drum(Of::Warm, [0.060, 0.05], under(-0.105), quat_x(PI), 0.4)
            }
            _ => w.drum(Of::Gold, [0.055, 0.15], under(-0.095), id_quat(), 0.25),
        };
    }
    w
}

/// Two of the plane's seats, side by side, looking at -Z.
fn seats() -> Vec<Generator> {
    vec![
        firm(slab([1.24, 0.35, 0.44], [0.0, 0.185, 0.04], Coat::Iron)),
        firm(slab([1.24, 0.70, 0.07], [0.0, 0.72, 0.33], BONE)),
        seat([0.0, 0.47, -0.03], 2),
    ]
}

fn cushions(coat: Of) -> Tin {
    let mut w = Tin::new();
    let mut one = Tin::new();
    one.block(coat, [0.54, 0.13, 0.50], [0.0, 0.405, 0.0]);
    one.block_turned(coat, [0.53, 0.66, 0.11], [0.0, 0.78, 0.26], quat_x(0.08));
    one.block_turned(
        C(BONE),
        [0.36, 0.17, 0.03],
        [0.0, 1.03, 0.210],
        quat_x(0.08),
    );
    for x in [-0.30, 0.30] {
        w.set(&one, [x, 0.0, 0.0], id_quat());
    }
    for x in [-0.60, 0.0, 0.60] {
        w.block(STEEL, [0.05, 0.045, 0.40], [x, 0.63, 0.06]);
        w.block(IRON, [0.04, 0.24, 0.05], [x, 0.50, -0.06]);
    }
    w
}

/// A chair of a school, and one cut from an oil drum; each looks at -Z.
fn school(coat: Of) -> Tin {
    let mut w = Tin::new();
    w.block(coat, [0.42, 0.035, 0.40], [0.0, 0.445, 0.0]);
    w.block_turned(coat, [0.40, 0.24, 0.025], [0.0, 0.79, 0.215], quat_x(0.12));
    for x in [-0.18, 0.18] {
        w.cane(
            STEEL,
            &[
                [x, 0.0, -0.20, 0.014],
                [x, 0.42, -0.15, 0.014],
                [x, 0.42, 0.17, 0.014],
                [x, 0.88, 0.235, 0.014],
            ],
        );
        w.rod(STEEL, [x, 0.0, 0.22], [x, 0.42, 0.10], 0.014, 0.0);
    }
    w
}
fn barrel(coat: Of) -> Tin {
    let mut w = Tin::new();
    w.drum(coat, [0.27, 0.40], [0.0, 0.20, 0.0], id_quat(), 0.0);
    w.drum(C(BONE), [0.285, 0.03], [0.0, 0.20, 0.0], id_quat(), 0.0);
    w.drum(C(CORAL), [0.25, 0.08], [0.0, 0.42, 0.0], id_quat(), 0.1);
    for i in 0..5 {
        let (s, c) = (-0.9 + 0.45 * i as f32).sin_cos();
        w.block_turned(
            coat,
            [0.135, 0.46, 0.025],
            [0.265 * s, 0.60, 0.265 * c],
            quat_y(-0.9 + 0.45 * i as f32),
        );
    }
    w
}

/// Somebody's place on a chair at `at`: what holds them up, and the seat.
fn sat(at: [f32; 3], turn: crate::pds::Fp4) -> [Generator; 2] {
    [
        firm(drum(
            0.17,
            0.35,
            10,
            plus(at, [0.0, 0.187, 0.0]),
            Coat::Iron,
        )),
        tipped(seat(plus(at, [0.0, 0.47, 0.0]), 1), turn),
    ]
}

/// The counter of car doors, what stands on it, and the bottles behind.
fn bar() -> Vec<Generator> {
    const X: f32 = 2.14;
    const Z: f32 = 0.98;
    const TOP: f32 = 1.07;
    let mut parts = vec![
        firm(slab(
            [3.20, TOP - 0.06, 0.34],
            on(X, (TOP - 0.06) / 2.0 + 0.005, Z),
            Coat::Boards(0.16),
        )),
        firm(slab(
            [3.42, 0.06, 0.60],
            on(X, TOP - 0.03, Z - 0.04),
            Coat::PaintedBoards(Hue::Bone, 0.15),
        )),
    ];
    let mut w = Tin::new();
    for (i, x) in row(3, 1.06).enumerate() {
        let coat = [C(CORAL), C(SUN), C(TURQUOISE)][i];
        let mut door = Tin::new();
        door.block(coat, [0.99, 0.56, 0.07], [0.0, 0.34, 0.0]);
        door.block(C(BONE), [0.97, 0.06, 0.025], [0.0, 0.20, -0.036]);
        door.block(CHROME, [0.96, 0.022, 0.03], [0.0, 0.50, -0.036]);
        door.block(CHROME, [0.17, 0.035, 0.05], [0.33, 0.57, -0.045]);
        door.sheet(
            Of::Gold,
            &[[-0.44, 0.63], [0.45, 0.63], [0.45, 0.94], [-0.24, 0.94]],
            -0.006,
        );
        door.strap(
            coat,
            &[[-0.48, 0.60], [-0.27, 0.96], [0.475, 0.96], [0.475, 0.60]],
            [0.050; 2],
            0.05,
            0.0,
        );
        // Who leans here winds the window down.
        door.coin(CHROME, [0.045, 0.03], [-0.28, 0.42, -0.045]);
        w.set(&door, on(X + x, 0.02, Z - 0.215), id_quat());
    }
    // Stools of tractor's seats on old springs.
    let mut stool = Tin::new();
    stool.drum(C(SUN), [0.20, 0.05], [0.0, 0.715, 0.0], quat_x(PI), 0.25);
    for y in 0..4 {
        stool.drum(
            STEEL,
            [0.065, 0.035],
            [0.0, 0.46 + 0.065 * y as f32, 0.0],
            id_quat(),
            0.0,
        );
    }
    stool.drum(IRON, [0.20, 0.03], [0.0, 0.016, 0.0], id_quat(), 0.3);
    for x in row(4, 0.84) {
        let at = on(X + x, 0.0, 0.30);
        w.set(&stool, at, id_quat());
        parts.push(firm(drum(
            0.035,
            0.66,
            8,
            plus(at, [0.0, 0.35, 0.0]),
            Coat::Iron,
        )));
        parts.push(tipped(seat(plus(at, [0.0, 0.74, 0.0]), 1), quat_y(PI)));
    }
    // The throttles are its taps: pull one.
    let mut taps = Tin::new();
    taps.block(C(DENIM), [0.54, 0.16, 0.20], [0.0, 0.08, 0.0]);
    taps.block(CHROME, [0.58, 0.02, 0.24], [0.0, 0.165, 0.0]);
    for (i, x) in row(4, 0.12).enumerate() {
        let coat = [C(CORAL), C(SUN), C(TURQUOISE), C(BONE)][i];
        let tilt = 0.10 * (i % 3) as f32 - 0.08;
        taps.rod(STEEL, [x, 0.17, 0.0], [x, 0.42, tilt], 0.011, 0.0);
        taps.drum(coat, [0.030, 0.07], [x, 0.44, tilt], id_quat(), 0.0);
        taps.rod(CHROME, [x, 0.10, -0.08], [x, 0.07, -0.17], 0.013, 0.0);
    }
    w.set(&taps, on(X - 0.35, TOP, Z + 0.02), id_quat());
    // Glasses, jars, tins with something green.
    let mut glass = Tin::new();
    glass.drum(
        C(Coat::Clear),
        [0.036, 0.11],
        [0.0, 0.055, 0.0],
        quat_x(PI),
        0.2,
    );
    for (i, x) in [0.28, 0.40, 0.52, 1.22].into_iter().enumerate() {
        w.set(&glass, on(X + x, TOP, Z + 0.07 * jitter(i, 4)), id_quat());
    }
    let pots = [
        planted(C(TURQUOISE), C(SUN)),
        planted(C(CORAL), C(Coat::Paint(Hue::Rose))),
    ];
    w.set(&pots[0], on(X - 1.42, TOP, Z), quat_y(0.4));
    w.set(&pots[1], on(X + 0.92, TOP, Z + 0.08), quat_y(1.4));
    // Shelves along the hull, a strip of light under each.
    let mut few = Tin::new();
    for (i, (coat, tall)) in [
        (C(Coat::Bottle), 0.17),
        (C(Coat::Amber), 0.14),
        (C(Coat::Clear), 0.19),
        (C(CORAL), 0.13),
        (C(Coat::Bottle), 0.15),
        (Of::Sea, 0.16),
    ]
    .into_iter()
    .enumerate()
    {
        few.set(
            &bottle(coat, tall),
            [0.15 * i as f32, 0.0, 0.03 * jitter(i, 6)],
            id_quat(),
        );
    }
    for (y, z, shift) in [(0.86, 2.37, 0.0), (1.24, 2.375, 0.30), (1.62, 2.34, 0.0)] {
        w.block(C(Coat::Wood), [3.10, 0.04, 0.24], on(X, y, z));
        w.block(Of::Warm, [3.00, 0.022, 0.03], on(X, y - 0.030, z - 0.07));
        for i in 0..3 {
            let x = X - 1.45 + 1.02 * i as f32 + shift;
            if i == 2 && shift > 0.0 {
                w.set(&pots[1], on(X + 1.0, y + 0.02, z), quat_y(2.0));
            } else {
                w.set(&few, on(x, y + 0.02, z), id_quat());
            }
        }
    }
    // A traffic light says whether there is any left.
    let at = on(X - 1.72, 1.72, 2.24);
    w.block(DARK, [0.24, 0.66, 0.26], at);
    for (i, coat) in [Of::Red, Of::Gold, Of::Sea].into_iter().enumerate() {
        w.coin(
            coat,
            [0.080, 0.04],
            plus(at, [0.0, 0.20 - 0.20 * i as f32, -0.13]),
        );
    }
    parts.push(w.part([0.0; 3], id_quat()));
    parts.push(keeper(
        on(X, 0.0, 1.74),
        1.0,
        ThemeArchetype::PostApoc,
        0x3EC4,
    ));
    parts
}

/// The cockpit's panel, now the radio, against the bulkhead: it looks at -Z.
fn radio() -> (Generator, Tin) {
    let mut w = Tin::new();
    w.block(C(BONE), [1.58, 0.06, 0.44], [0.0, 0.82, 0.0]);
    w.block_turned(DARK, [1.50, 0.60, 0.10], [0.0, 1.16, 0.08], quat_x(0.14));
    w.ring(
        C(CORAL),
        &[[-0.76, 0.87], [0.76, 0.87], [0.62, 1.48], [-0.62, 1.48]],
        0.06,
        0.16,
        0.10,
    );
    for i in 0..10 {
        let [x, y] = [0.25 * ((i % 5) as f32 - 2.0), 1.03 + 0.24 * (i / 5) as f32];
        let z = 0.045 + 0.14 * (y - 1.16);
        w.coin(CHROME, [0.098, 0.05], [x, y, z]);
        w.coin(
            [Of::Gold, Of::Cream, Of::Sea, Of::Warm][i % 4],
            [0.080, 0.064],
            [x, y, z],
        );
        w.block_turned(
            DARK,
            [0.012, 0.075, 0.072],
            [x, y + 0.02, z],
            quat_z(1.9 * jitter(i, 9)),
        );
    }
    // Its wheels steer the tune.
    let mut yoke = Tin::new();
    yoke.rod(IRON, [0.0, 0.84, 0.05], [0.0, 0.98, -0.20], 0.022, 0.0);
    yoke.strap(
        IRON,
        &[[-0.13, 1.09], [-0.12, 0.98], [0.12, 0.98], [0.13, 1.09]],
        [0.032; 2],
        0.03,
        -0.21,
    );
    for x in [-0.40, 0.40] {
        w.set(&yoke, [x, 0.0, 0.0], id_quat());
    }
    // Two horns off a lorry.
    for x in [-0.55, 0.55] {
        w.drum(
            C(SUN),
            [0.20, 0.42],
            [x, 1.74, 0.02],
            quat_x(FRAC_PI_2),
            0.78,
        );
        w.coin(DARK, [0.17, 0.02], [x, 1.74, -0.186]);
    }
    let core = firm(slab([1.50, 0.80, 0.34], [0.0, 0.40, 0.03], DENIM));
    (core, w)
}

/// The lockers over the seats, some left open with what was in them; and the
/// signs somebody brought home from the road.
fn overhead(w: &mut Tin) {
    // One locker, a metre long, drawn on a stave that looks at -Z, to whom
    // the cabin is behind it.
    let mut shut = Tin::new();
    shut.block(C(BONE), [0.96, 0.46, 0.34], [0.0, 0.0, 0.17]);
    shut.block(C(CORAL), [0.97, 0.05, 0.35], [0.0, -0.13, 0.17]);
    shut.block(CHROME, [0.20, 0.04, 0.04], [0.0, -0.03, 0.35]);
    let mut open = Tin::new();
    open.block(DARK, [0.92, 0.40, 0.05], [0.0, 0.0, 0.03]);
    open.block(C(BONE), [0.96, 0.04, 0.34], [0.0, -0.21, 0.17]);
    open.block(C(BONE), [0.96, 0.04, 0.34], [0.0, 0.21, 0.17]);
    for x in [-0.455, 0.455] {
        open.block(C(BONE), [0.04, 0.44, 0.33], [x, 0.0, 0.17]);
    }
    for (x, wide, tall, coat) in [
        (-0.27, 0.30, 0.30, C(CORAL)),
        (0.03, 0.24, 0.25, C(SUN)),
        (0.29, 0.22, 0.33, C(DENIM)),
    ] {
        let y = tall / 2.0 - 0.19;
        open.block(coat, [wide, tall, 0.26], [x, y, 0.20]);
        open.block(
            C(Coat::Wood),
            [0.035, tall + 0.01, 0.27],
            [x - 0.07, y, 0.20],
        );
        open.block(DARK, [0.09, 0.03, 0.03], [x + 0.02, y, 0.345]);
    }
    for (k, x, full) in [
        (2, -2.65, false),
        (2, -1.62, true),
        (2, 1.62, true),
        (2, 2.65, false),
        (6, -2.65, true),
        (6, -1.62, false),
    ] {
        w.set(
            if full { &open } else { &shut },
            about(k, R + 0.01, x),
            quat_x(k as f32 * STEP),
        );
    }
    // A way, a bend, a wheel and a hand, each on its own tin; they look at -Z.
    let disc = |rim: Of, face: Of| {
        let mut w = Tin::new();
        w.coin(rim, [0.27, 0.024], [0.0; 3]);
        w.coin(face, [0.235, 0.034], [0.0; 3]);
        w
    };
    let mut way = disc(C(BONE), C(Coat::Paint(Hue::Way)));
    way.sheet(
        C(BONE),
        &[
            [-0.035, -0.16],
            [0.035, -0.16],
            [0.035, 0.03],
            [0.11, 0.03],
            [0.0, 0.17],
            [-0.11, 0.03],
            [-0.035, 0.03],
        ],
        -0.020,
    );
    let mut stop = disc(C(CORAL), C(BONE));
    stop.block_turned(
        C(CORAL),
        [0.44, 0.05, 0.02],
        [0.0, 0.0, -0.014],
        quat_z(-FRAC_PI_4),
    );
    let mut bend = Tin::new();
    bend.block_turned(DARK, [0.46, 0.46, 0.020], [0.0; 3], quat_z(FRAC_PI_4));
    bend.block_turned(C(SUN), [0.42, 0.42, 0.028], [0.0; 3], quat_z(FRAC_PI_4));
    bend.strap(
        DARK,
        &[[-0.08, -0.17], [-0.08, -0.02], [0.08, 0.06], [0.08, 0.17]],
        [0.05; 2],
        0.012,
        -0.016,
    );
    // On the wall of sheets, to either side of its window.
    let wall = quat_y(FRAC_PI_2);
    for (what, y, z) in [
        (&way, 2.36, -1.34),
        (&bend, 1.55, -1.62),
        (&stop, 2.52, 0.10),
        (&way, 2.40, 1.30),
    ] {
        w.set(what, on(HALF - 0.045, y, z), wall);
    }
}

/// The drum the fire is in, its hood and its pipe.
fn hearth(foot: [f32; 3]) -> Vec<Generator> {
    let mut w = Tin::new();
    w.drum(C(CORAL), [0.315, 0.05], [0.0, 0.43, 0.0], id_quat(), 0.0);
    w.drum(C(BONE), [0.308, 0.05], [0.0, 0.20, 0.0], id_quat(), 0.0);
    w.drum(
        C(Coat::Ember),
        [0.265, 0.02],
        [0.0, 0.452, 0.0],
        id_quat(),
        0.0,
    );
    w.drum(
        C(TURQUOISE),
        [0.40, 0.40],
        [0.0, 1.34, 0.0],
        id_quat(),
        0.72,
    );
    w.drum(CHROME, [0.41, 0.04], [0.0, 1.14, 0.0], id_quat(), 0.0);
    w.rod(IRON, [0.0, 1.50, 0.0], [0.0, 4.05, 0.0], 0.085, 0.0);
    w.drum(C(CORAL), [0.20, 0.14], [0.0, 4.13, 0.0], id_quat(), 0.8);
    let mut leg = Tin::new();
    leg.rod(IRON, [0.29, 0.40, 0.0], [0.36, 1.16, 0.0], 0.014, 0.0);
    w.round(&leg, 3, 0.5);
    vec![
        firm(drum(
            0.30,
            0.44,
            16,
            plus(foot, [0.0, 0.22, 0.0]),
            Coat::Worn(Hue::Denim),
        )),
        w.part(foot, id_quat()),
        Fire::of(Blaze::Campfire, 0.36)
            .smokeless()
            .lit(Lamp::Fire { over: 1.8 })
            .at(plus(foot, [0.0, 0.47, 0.0]), 0x3EC5),
        chimney_smoke(plus(foot, [0.0, 4.25, 0.0]), 0x3EC6),
    ]
}

/// What hangs over a table: a hub cap with a lamp under it, on its wire.
fn pendant(at: [f32; 3], coat: Coat) -> [Generator; 2] {
    let mut w = Tin::new();
    w.rod(DARK, [0.0, 0.05, 0.0], [0.0, 1.20, 0.0], 0.010, 0.0);
    w.drum(C(coat), [0.27, 0.16], [0.0, 0.03, 0.0], id_quat(), 0.70);
    w.drum(CHROME, [0.28, 0.025], [0.0, -0.05, 0.0], id_quat(), 0.0);
    [
        w.part(at, id_quat()),
        lit(
            boss([0.085; 3], [8, 12], plus(at, [0.0, -0.08, 0.0]), Of::Warm),
            Lamp::Bulb { over: 2.2 },
        ),
    ]
}

fn cabin() -> Vec<Generator> {
    let mut parts = vec![firm(slab(
        [2.0 * HALF - 0.06, 0.12, 4.60],
        on(0.0, -0.06, 0.0),
        Coat::Boards(0.18),
    ))];
    parts.extend(bar());
    parts.extend(hearth(on(-3.46, 0.0, -1.42)));
    let (core, panel) = radio();
    let wall = on(-HALF + 0.30, 0.0, -0.10);
    parts.extend(carried(vec![core], wall, astern(), 1.0));
    let mut w = Tin::new();
    w.set(&panel, wall, astern());
    overhead(&mut w);
    // The strings, each hooked on to the next at a rib.
    let string = string();
    for (k, z) in [-1.15, 0.0, 1.15].into_iter().enumerate() {
        for i in 0..3 {
            let x = SPAN * (i as f32 - 1.5);
            let y = if k == 1 { 3.46 } else { 3.235 };
            if (i + k) % 2 == 0 {
                w.set(&string, on(x, y, z), id_quat());
            } else {
                w.set(&string, on(x + SPAN, y, z), quat_y(PI));
            }
        }
    }
    // A carpet of road signs' tin and rugs: an oval on the boards.
    for (x, z, coat, [long, deep]) in [
        (-0.55, -0.35, C(CORAL), [1.90, 1.25]),
        (-0.55, -0.35, C(BONE), [1.66, 1.01]),
        (-0.55, -0.35, C(TURQUOISE), [1.54, 0.89]),
    ] {
        let up = 0.004 + 0.004 * (1.9 - long) * 4.0;
        w.block(coat, [long, 0.012, deep], on(x, up, z));
    }
    // The booth of the plane's own seats, under the back windows; its table
    // ends short of them, for whoever goes to a place by the wall.
    let booth = on(-2.40, 0.0, 1.46);
    for (e, coat) in [(1.0, C(DENIM)), (-1.0, C(CORAL))] {
        let turn = if e > 0.0 { astern() } else { quat_y(FRAC_PI_2) };
        let at = plus(booth, [-0.80 * e, 0.0, 0.0]);
        parts.extend(carried(seats(), at, turn, 1.0));
        w.set(&cushions(coat), at, turn);
    }
    parts.push(firm(slab(
        [0.60, 0.05, 0.92],
        plus(booth, [0.0, 0.715, 0.22]),
        Coat::Worn(Hue::Sun),
    )));
    parts.push(firm(drum(
        0.15,
        0.70,
        12,
        plus(booth, [0.0, 0.35, 0.20]),
        Coat::Steel,
    )));
    let mut glass = Tin::new();
    glass.drum(
        C(Coat::Clear),
        [0.036, 0.11],
        [0.0, 0.055, 0.0],
        quat_x(PI),
        0.2,
    );
    let top = plus(booth, [0.0, 0.74, 0.0]);
    w.set(
        &planted(C(BONE), C(CORAL)),
        plus(top, [0.02, 0.0, 0.42]),
        quat_y(0.3),
    );
    w.set(
        &bottle(C(Coat::Amber), 0.16),
        plus(top, [-0.05, 0.0, 0.12]),
        id_quat(),
    );
    for at in [[-0.17, 0.0, -0.13], [0.16, 0.0, -0.08], [-0.14, 0.0, 0.28]] {
        w.set(&glass, plus(top, at), id_quat());
    }
    // The back seat of a car under the front windows, a wheel for a table.
    let sofa = on(2.60, 0.0, -1.78);
    parts.extend(carried(seats(), sofa, quat_y(PI), 1.0));
    w.set(&cushions(C(SUN)), sofa, quat_y(PI));
    let round = on(2.60, 0.0, -0.90);
    for y in [0.11, 0.33] {
        w.drum(
            C(Coat::Rubber),
            [0.34, 0.20],
            plus(round, [0.0, y, 0.0]),
            id_quat(),
            0.0,
        );
        w.drum(
            DARK,
            [0.30, 0.03],
            plus(round, [0.0, y + 0.11, 0.0]),
            id_quat(),
            0.0,
        );
    }
    parts.push(firm(drum(
        0.35,
        0.03,
        18,
        plus(round, [0.0, 0.47, 0.0]),
        Coat::Chrome,
    )));
    parts.push(firm(drum(
        0.28,
        0.45,
        12,
        plus(round, [0.0, 0.23, 0.0]),
        Coat::Dark,
    )));
    w.set(
        &bottle(C(Coat::Bottle), 0.16),
        plus(round, [0.10, 0.485, 0.05]),
        id_quat(),
    );
    w.set(&glass, plus(round, [-0.12, 0.485, -0.06]), id_quat());
    w.set(&glass, plus(round, [-0.02, 0.485, 0.16]), id_quat());
    // By the fire a spool off a cable, and two chairs that never met before.
    let spool = on(-2.02, 0.0, -1.30);
    table(&mut w, &mut parts, spool);
    for (e, chair) in [(-1.0, barrel(C(TURQUOISE))), (1.0, school(C(CORAL)))] {
        let at = plus(spool, [0.74 * e, 0.0, 0.0]);
        let turn = quat_y(FRAC_PI_2 * e);
        w.set(&chair, at, turn);
        parts.extend(sat(at, turn));
    }
    parts.push(w.part([0.0; 3], id_quat()));
    parts.extend(pendant(on(-2.20, 2.42, 0.05), CORAL));
    parts.extend(pendant(on(2.10, 2.42, 0.10), TURQUOISE));
    burning(parts)
}

/// A cable's spool on its end for a table, with something on it.
fn table(w: &mut Tin, parts: &mut Vec<Generator>, foot: [f32; 3]) {
    parts.push(firm(drum(
        0.38,
        0.05,
        16,
        plus(foot, [0.0, 0.715, 0.0]),
        Coat::Wood,
    )));
    parts.push(firm(drum(
        0.16,
        0.66,
        12,
        plus(foot, [0.0, 0.36, 0.0]),
        Coat::Wood,
    )));
    w.drum(
        C(Coat::Wood),
        [0.33, 0.05],
        plus(foot, [0.0, 0.03, 0.0]),
        id_quat(),
        0.0,
    );
    w.drum(
        C(SUN),
        [0.175, 0.20],
        plus(foot, [0.0, 0.40, 0.0]),
        id_quat(),
        0.0,
    );
    let top = plus(foot, [0.0, 0.74, 0.0]);
    w.set(
        &planted(C(DENIM), C(SUN)),
        plus(top, [0.05, 0.0, 0.16]),
        id_quat(),
    );
    let mut glass = Tin::new();
    glass.drum(
        C(Coat::Clear),
        [0.036, 0.11],
        [0.0, 0.055, 0.0],
        quat_x(PI),
        0.2,
    );
    w.set(&glass, plus(top, [-0.18, 0.0, -0.06]), id_quat());
    w.set(&glass, plus(top, [0.20, 0.0, -0.10]), id_quat());
}

// ---------------------------------------------------------------------------
// Before it and behind it
// ---------------------------------------------------------------------------

/// The deck, the wing over it on its two posts, the strings under the wing,
/// a table; the bed of sunflowers before the tail.
fn terrace() -> Vec<Generator> {
    let middle = (DECK - 2.20) / 2.0;
    let deep = -2.20 - DECK;
    let mut parts = vec![
        firm(slab(
            [5.66, 0.10, deep],
            on(1.40, -0.062, middle),
            Coat::Boards(0.20),
        )),
        firm(slab(
            [5.54, 0.72, deep - 0.06],
            on(1.40, -0.09 - 0.36, middle),
            Coat::Worn(Hue::Rust),
        )),
    ];
    // The wing.
    let rise = 0.10_f32;
    let under = |z: f32| 2.80 - (z + 1.85) * rise;
    parts.push(tipped(
        firm(slab(
            [2.44, 0.15, 2.72],
            on(2.62, under(-3.20) + 0.09, -3.20),
            Coat::Worn(Hue::Bone),
        )),
        quat_x(rise),
    ));
    let mut w = Tin::new();
    for x in [1.40, 3.84] {
        w.rod(
            C(CORAL),
            on(x, under(-1.90) + 0.09, -1.90),
            on(x, under(-4.55) + 0.09, -4.55),
            0.10,
            0.0,
        );
    }
    w.block_turned(
        C(CORAL),
        [2.48, 0.17, 0.30],
        on(2.62, under(-4.30) + 0.09, -4.30),
        quat_x(rise),
    );
    for x in [1.50, 3.74] {
        let top = under(-4.22);
        parts.push(firm(drum(
            0.045,
            top,
            10,
            on(x, top / 2.0, -4.22),
            Coat::Steel,
        )));
        w.drum(C(SUN), [0.056, 0.30], on(x, 1.10, -4.22), id_quat(), 0.0);
        w.drum(STEEL, [0.12, 0.03], on(x, 0.020, -4.22), id_quat(), 0.0);
    }
    let string = string();
    w.set(&string, on(1.57, 2.90, -4.20), id_quat());
    w.set(&string, on(3.67, 2.90, -2.90), quat_y(PI));
    // A rail of pipe on two sides, tins hung on it.
    for y in [0.45, 0.88] {
        w.rod(
            C(TURQUOISE),
            on(4.14, y, -4.28),
            on(4.14, y, -2.50),
            0.026,
            0.0,
        );
        w.rod(
            C(TURQUOISE),
            on(3.74, y, -4.28),
            on(1.50, y, -4.28),
            0.026,
            0.0,
        );
    }
    for (x, z) in [
        (4.14, -4.28),
        (4.14, -2.50),
        (4.14, -3.40),
        (3.74, -4.28),
        (2.62, -4.28),
    ] {
        w.rod(C(TURQUOISE), on(x, 0.0, z), on(x, 0.90, z), 0.030, 0.0);
    }
    let pots = [
        planted(C(SUN), C(CORAL)),
        planted(C(BONE), C(Coat::Paint(Hue::Rose))),
    ];
    for (i, x) in [1.85, 2.24, 3.00, 3.40].into_iter().enumerate() {
        w.set(&pots[i % 2], on(x, 0.76, -4.40), quat_y(i as f32));
    }
    let foot = on(2.62, 0.0, -3.34);
    table(&mut w, &mut parts, foot);
    for (e, chair) in [(-1.0, school(C(SUN))), (1.0, barrel(C(DENIM)))] {
        let at = plus(foot, [0.76 * e, 0.0, 0.0]);
        let turn = quat_y(FRAC_PI_2 * e);
        w.set(&chair, at, turn);
        parts.extend(sat(at, turn));
    }
    parts.push(w.part([0.0; 3], id_quat()));
    parts.push(firm(slab(
        [3.00, 0.40, 2.22],
        [-2.92, 0.0, -3.24],
        Coat::Ground,
    )));
    // The bed before the tail: two tyres, and sunflowers that look over them.
    for (x, z, coat) in [(-2.10, -3.35, SUN), (-3.35, -3.05, CORAL)] {
        parts.push(firm(tyre(0.46, 0.26, [x, 0.24, z], id_quat(), coat)));
        parts.extend(bush([x, 0.28, z], 0.36, 0.48, 7, 2));
    }
    for (x, z, high, yaw) in [
        (-4.10, -2.95, 2.0, 0.3),
        (-2.72, -3.00, 1.5, -0.1),
        (-4.60, -2.60, 1.6, 0.5),
    ] {
        parts.extend(sunflower([x, 0.12, z], high, 0.21, yaw));
    }
    parts
}

/// Behind it: two barrels for the rain, what the sun is caught with.
fn behind() -> Vec<Generator> {
    let mut parts = Vec::new();
    for (x, coat) in [(0.55, Hue::Turquoise), (1.25, Hue::Coral)] {
        parts.push(firm(drum(
            0.31,
            0.94,
            16,
            [x, 0.45, 3.02],
            Coat::Worn(coat),
        )));
    }
    let mut w = Tin::new();
    let mut panel = Tin::new();
    panel.block(C(BONE), [1.70, 1.00, 0.05], [0.0; 3]);
    for x in row(4, 0.41) {
        for y in [-0.235, 0.235] {
            panel.block(C(Coat::Glass), [0.38, 0.44, 0.02], [x, y, -0.026]);
        }
    }
    let k = 6;
    w.set(
        &panel,
        about(k, R + SKIN + 0.05, 1.10),
        quat_x(k as f32 * STEP),
    );
    for x in [0.55, 1.25] {
        w.drum(C(BONE), [0.322, 0.05], [x, 0.62, 3.02], id_quat(), 0.0);
        w.drum(
            C(Coat::Glass),
            [0.28, 0.02],
            [x, 0.925, 3.02],
            id_quat(),
            0.0,
        );
    }
    w.cane(
        STEEL,
        &[
            [0.55, FLOOR + 2.60, 2.34, 0.035],
            [0.55, 1.30, 2.92, 0.035],
            [0.55, 0.95, 3.00, 0.035],
        ],
    );
    parts.push(w.part([0.0; 3], id_quat()));
    // What grows over it: up the wall of sheets, and over the hull's shoulder.
    parts.extend(creeper(
        &[
            [2.55, 0.0],
            [2.35, 0.9],
            [2.45, 1.8],
            [1.9, 2.5],
            [1.2, 2.75],
        ],
        0.42,
        [HALF + 0.19, 0.05, 0.0],
        quat_y(-FRAC_PI_2),
        6,
    ));
    parts.extend(creeper(
        &[[0.1, 0.1], [0.0, 1.0], [0.35, 1.7], [1.2, 1.9]],
        0.40,
        [-0.55, 0.05, R + SKIN + 0.10],
        quat_y(PI),
        5,
    ));
    for (i, x) in [-3.2, 2.0, 3.6].into_iter().enumerate() {
        parts.extend(grass([x, 0.0, 2.62], 0.40, 2 * i + 1));
    }
    parts
}

fn build_tree() -> Generator {
    let mut root = footing(8.1, 6.5, [0.0, -1.07], 6.3);
    let mut parts = vec![firm(slab(
        [8.20, 0.80, 4.46],
        on(0.0, -0.11 - 0.40, 0.0),
        Coat::Concrete,
    ))];
    parts.extend(carried(
        stoop(FLOOR, 2.0, Coat::Concrete),
        [0.0, 0.0, DECK],
        id_quat(),
        1.0,
    ));
    parts.extend(hull());
    parts.extend(tail());
    parts.extend(gable());
    parts.extend(door());
    parts.extend(cabin());
    parts.extend(terrace());
    parts.extend(behind());
    for part in bind_tight(massed(parts)) {
        attach(&mut root, part);
    }
    root
}
