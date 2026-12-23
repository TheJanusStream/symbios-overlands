//! Billboard - a Roadside secondary. Come to the lake: a sunset painted in
//! flat boards one behind the other - sky, sun, two ranges of mesas, water -
//! and a trout as long as a car that has jumped clean out of the picture.
//! Three floodlights on the painters' catwalk wash it from below. The road
//! is on its front (-Z); behind, its timbers lean on the ground.
//!
//! In towns it stands along the streets, so it is one flat frame on two legs.

use crate::catalogue::items::fx::light::{Lamp, lit};
use crate::catalogue::items::util::{
    attach, bind, boss, firm, footing, id_quat, limb, nest, planted, quat_x, quat_y, slab, worn,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::coats::{self, Coat};
use super::desert;
use super::signs::{self, Pen, front};

pub struct Billboard;

impl CatalogueEntry for Billboard {
    fn slug(&self) -> &'static str {
        "billboard"
    }
    fn name(&self) -> &'static str {
        "Billboard"
    }
    fn description(&self) -> &'static str {
        "Painted boards of a lake at sunset, floodlit, and a giant trout leaping clean out of the picture."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Roadside]
    }
    fn prosperity_band(&self) -> ProsperityBand {
        super::ROADSIDE_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 6.0,
            min_spawn_dist: 38.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The picture: how wide and how high, the height of its foot, its plane.
const WIDE: f32 = 7.2;
const HIGH: f32 = 3.7;
const FOOT: f32 = 2.75;
const FACE: f32 = -0.30;

fn build_tree() -> Generator {
    let mut root = footing(6.2, 1.5, [0.0, 0.1], 6.0);
    let sill = firm(worn(
        [6.6, 0.36, 1.9],
        0.16,
        [0.0, 0.08, 0.15],
        Coat::Concrete,
    ));
    let mut parts = frame();
    parts.push(picture().part([0.0, FOOT, FACE], front()));
    parts.extend(trout());
    parts.extend(catwalk());
    parts.push(desert::drift([1.7, 0.22, 0.62], [-1.9, 0.20, -0.30], 0.1));
    parts.push(desert::drift([1.3, 0.16, 0.55], [2.0, 0.20, 0.45], -0.2));
    parts.push(planted(
        desert::agave(0.54),
        [-1.35, 0.33, -0.45],
        id_quat(),
    ));
    parts.push(planted(
        desert::agave(0.54),
        [2.30, 0.28, -0.30],
        quat_y(0.8),
    ));
    parts.extend(desert::set_down(desert::tuft(0.45, 2), [0.55, 0.24, -0.45]));
    attach(&mut root, nest(sill, bind(parts)));
    root
}

/// Two legs, what braces them, and the frame's own edge.
fn frame() -> Vec<Generator> {
    let mut parts = Vec::new();
    let top = FOOT + HIGH;
    for x in [-2.35, 2.35] {
        parts.push(firm(worn(
            [0.30, top - 0.35, 0.30],
            0.05,
            [x, (top - 0.35) / 2.0 + 0.1, 0.14],
            Coat::Mint,
        )));
        parts.push(limb(
            &[[x, 0.18, 1.00, 0.085], [x, FOOT + 1.75, 0.20, 0.07]],
            [8, 2],
            Coat::Mint,
        ));
    }
    let mut pen = Pen::new();
    // The back: boards on battens, and the sunset's stripes for who comes
    // from there.
    pen.block(
        Coat::Faded(coats::CREAM),
        [WIDE, HIGH, 0.10],
        [0.0, FOOT + HIGH / 2.0, FACE + 0.115],
    );
    for (i, coat) in [Coat::Cherry, Coat::Sunset, Coat::Amber]
        .into_iter()
        .enumerate()
    {
        let y = FOOT + 1.10 + 0.52 * i as f32;
        pen.block(coat, [WIDE - 0.02, 0.34, 0.012], [0.0, y, FACE + 0.169]);
    }
    for x in [-3.3, -1.1, 1.1, 3.3] {
        pen.block(
            Coat::Wood,
            [0.10, HIGH + 0.10, 0.10],
            [x, FOOT + HIGH / 2.0, FACE + 0.22],
        );
    }
    for y in [FOOT + 0.45, FOOT + 1.85, FOOT + HIGH - 0.40] {
        pen.block(Coat::Wood, [WIDE - 0.3, 0.12, 0.12], [0.0, y, FACE + 0.31]);
    }
    // The frame: steel over cream, a hair before the picture.
    for (y, high) in [(FOOT - 0.09, 0.20), (top + 0.07, 0.16)] {
        pen.block(
            Coat::Cream,
            [WIDE + 0.40, high, 0.30],
            [0.0, y, FACE + 0.03],
        );
        pen.block(
            Coat::Chrome,
            [WIDE + 0.42, 0.045, 0.32],
            [0.0, y, FACE + 0.03],
        );
    }
    for x in [-1.0, 1.0] {
        let at = [x * (WIDE / 2.0 + 0.09), FOOT + HIGH / 2.0, FACE + 0.03];
        pen.block(Coat::Cream, [0.19, HIGH + 0.02, 0.29], at);
    }
    // Lattice under it.
    for i in 0..9 {
        let x = -3.2 + 0.8 * i as f32;
        for (lean, z) in [(0.4, 0.0), (-0.4, 0.025)] {
            let (a, b) = (
                [x - lean, FOOT - 0.88, z - 0.06],
                [x + lean, FOOT - 0.16, z - 0.06],
            );
            pen.rod(Coat::Cream, a, b, 0.024, 0.0);
        }
    }
    pen.block(
        Coat::Cherry,
        [WIDE + 0.1, 0.12, 0.10],
        [0.0, FOOT - 0.92, -0.05],
    );
    // The rods that hold the legs against the wind.
    pen.rod(
        Coat::Chrome,
        [-2.35, 0.45, 0.16],
        [2.35, FOOT - 0.95, 0.16],
        0.022,
        0.0,
    );
    pen.rod(
        Coat::Chrome,
        [2.35, 0.45, 0.19],
        [-2.35, FOOT - 0.95, 0.19],
        0.022,
        0.0,
    );
    pen.rod(
        Coat::Chrome,
        [-2.35, FOOT - 0.4, 0.60],
        [2.35, FOOT - 0.4, 0.60],
        0.03,
        0.0,
    );
    parts.push(pen.here());
    parts
}

/// The lake at sunset as one stands before it, its foot at y = 0. The
/// boards stand one before the other, 2 cm and more apart.
fn picture() -> Pen {
    let mut pen = Pen::new();
    let half = WIDE / 2.0;
    let band = |low: f32, high: f32| vec![[-half, low], [half, low], [half, high], [-half, high]];
    // The sky, darkest overhead, its bands in long waves.
    let wave = |y: f32, swing: f32, phase: f32| -> Vec<[f32; 2]> {
        (0..=12)
            .map(|i| {
                let x = -half + WIDE * i as f32 / 12.0;
                [x, y + swing * (x * 0.9 + phase).sin()]
            })
            .collect()
    };
    let below = |line: Vec<[f32; 2]>| {
        let mut out = vec![[half, 0.0], [-half, 0.0]];
        out.extend(line);
        out
    };
    pen.sheet(Coat::Paint([0.10, 0.045, 0.16]), &band(0.0, HIGH), 0.002);
    let sky = [
        (3.05, 0.12, 0.0, [0.36, 0.055, 0.17]),
        (2.52, 0.11, 1.9, [0.72, 0.10, 0.12]),
        (2.06, 0.09, 3.1, coats::SUNSET),
        (1.66, 0.07, 4.6, coats::AMBER),
    ];
    for (i, (y, swing, phase, coat)) in sky.into_iter().enumerate() {
        pen.sheet(
            Coat::Paint(coat),
            &below(wave(y, swing, phase)),
            0.010 + 0.008 * i as f32,
        );
    }
    // The sun, going down in four slices.
    let sun = [0.95, 1.62];
    let disc = signs::circle(sun, 1.02, 40);
    pen.sheet(Coat::Paint([0.96, 0.80, 0.36]), &disc, 0.050);
    // Stars that are out already, and a few birds.
    for ([x, y], r) in [
        ([-2.9, 3.35], 0.13),
        ([-1.2, 3.42], 0.09),
        ([2.9, 3.30], 0.10),
        ([-3.2, 2.86], 0.07),
    ] {
        pen.sheet(
            Coat::Cream,
            &signs::sized(&signs::star(4, [1.0, 0.22]), r, [x, y]),
            0.028,
        );
    }
    // Two ranges of mesas, the far one rose, the near one dark.
    let far = [
        [half, 0.9],
        [-half, 0.9],
        [-half, 1.62],
        [-3.0, 1.66],
        [-2.86, 2.02],
        [-2.10, 2.04],
        [-1.95, 1.60],
        [-0.9, 1.50],
        [-0.2, 1.46],
        [1.6, 1.44],
        [2.1, 1.52],
        [2.25, 1.90],
        [2.9, 1.92],
        [3.05, 1.62],
        [half, 1.56],
    ];
    pen.sheet(Coat::Paint([0.52, 0.10, 0.12]), &far, 0.076);
    let near = [
        [half, 0.8],
        [-half, 0.8],
        [-half, 2.10],
        [-3.22, 2.12],
        [-3.08, 1.55],
        [-2.5, 1.40],
        [-1.6, 1.24],
        [0.2, 1.16],
        [2.2, 1.20],
        [2.75, 1.36],
        [2.9, 1.72],
        [3.3, 1.74],
        [3.42, 1.50],
        [half, 1.46],
    ];
    pen.sheet(Coat::Paint([0.20, 0.045, 0.095]), &near, 0.099);
    // The lake, the sun's road on it, and the near shore.
    pen.sheet(Coat::Paint([0.035, 0.30, 0.34]), &band(0.0, 1.14), 0.122);
    for (i, (wide, y)) in [
        (1.75, 1.02),
        (1.30, 0.86),
        (1.62, 0.69),
        (0.95, 0.52),
        (1.25, 0.34),
    ]
    .into_iter()
    .enumerate()
    {
        let shift = [0.0, 0.10, -0.08, 0.12, -0.04][i];
        let bar = signs::sized(&signs::plate(wide, 0.085, 0.040), 1.0, [sun[0] + shift, y]);
        pen.sheet(Coat::Paint([0.96, 0.62, 0.20]), &bar, 0.127);
    }
    let shore = [
        [half, 0.0],
        [-half, 0.0],
        [-half, 0.62],
        [-3.0, 0.60],
        [-2.2, 0.40],
        [-1.2, 0.30],
        [0.4, 0.16],
        [2.0, 0.20],
        [3.0, 0.42],
        [half, 0.50],
    ];
    pen.sheet(Coat::Paint([0.055, 0.020, 0.060]), &shore, 0.149);
    let mut cactus = Vec::new();
    for (_, path) in signs::saguaro().fills.into_iter().skip(1) {
        cactus = path;
    }
    pen.sheet(
        Coat::Paint([0.050, 0.018, 0.055]),
        &signs::sized(&cactus, 1.9, [-2.95, 1.35]),
        0.172,
    );
    pen.sheet(
        Coat::Paint([0.050, 0.018, 0.055]),
        &signs::sized(&cactus, 0.95, [3.05, 0.82]),
        0.170,
    );
    // What the trout threw up: cream and mint blades round where it left.
    for (i, (x, tall, lean)) in [
        (-2.25, 0.62, -0.42),
        (-1.95, 0.95, -0.24),
        (-1.62, 0.70, -0.02),
        (-1.22, 1.02, 0.20),
        (-0.86, 0.60, 0.42),
        (-1.45, 0.45, 0.10),
    ]
    .into_iter()
    .enumerate()
    {
        let blade = [
            [x - 0.13, 0.52],
            [x + 0.13, 0.52],
            [x + lean + 0.02, 0.52 + tall],
            [x + lean * 0.4 - 0.08, 0.52 + tall * 0.5],
        ];
        let coat = [Coat::Cream, Coat::Mint][i % 2];
        pen.sheet(coat, &blade, 0.174 + 0.003 * i as f32);
    }
    let ring = signs::sized(
        &signs::ellipse([0.0, 0.0], [0.98, 0.16], 18),
        1.0,
        [-1.55, 0.52],
    );
    pen.sheet(Coat::Cream, &ring, 0.168);
    pen
}

/// The trout itself, head up and over the frame: a swept body with its fins,
/// mint above and cream below.
fn trout() -> Vec<Generator> {
    // Along its back from the tail in the water to its nose, in the plane of
    // the picture: the viewer's right is -X.
    const RUN: [[f32; 3]; 9] = [
        [1.62, 3.42, 0.10],
        [1.58, 3.90, 0.17],
        [1.34, 4.55, 0.33],
        [0.90, 5.22, 0.46],
        [0.28, 5.84, 0.51],
        [-0.45, 6.32, 0.47],
        [-1.15, 6.55, 0.36],
        [-1.66, 6.56, 0.22],
        [-1.86, 6.53, 0.09],
    ];
    let z = FACE - 0.46;
    let body = |grow: f32, down: f32, out: f32| -> Vec<[f32; 4]> {
        RUN.iter()
            .map(|&[x, y, r]| [x, y - down * r, out, r * grow])
            .collect()
    };
    let mut back = limb(&body(1.0, 0.0, 0.0), [16, 3], Coat::Mint);
    let mut belly = limb(&body(0.90, 0.17, 0.0), [14, 3], Coat::Cream);
    for part in [&mut back, &mut belly] {
        part.transform.translation.0 = [0.0, 0.0, z];
        part.transform.scale.0 = [1.0, 1.0, 0.62];
    }
    belly.transform.scale.0[2] = 0.70;
    let mut parts = vec![back, belly];
    parts.push(boss(
        [0.13, 0.13, 0.05],
        [8, 14],
        [-1.18, 6.66, z - 0.185],
        Coat::Cream,
    ));
    parts.push(boss(
        [0.075, 0.075, 0.05],
        [6, 12],
        [-1.20, 6.66, z - 0.215],
        Coat::Dark,
    ));
    let mut pen = Pen::new();
    // Tail, fins and gill are cut from board; the drawing is as one sees it.
    let shape =
        |points: &[[f32; 2]]| -> Vec<[f32; 2]> { points.iter().map(|&[x, y]| [-x, y]).collect() };
    pen.sheet(
        Coat::Cherry,
        &shape(&[
            [1.58, 3.95],
            [1.95, 3.55],
            [2.42, 3.38],
            [1.95, 3.20],
            [1.62, 3.32],
            [1.22, 3.10],
            [0.92, 3.20],
            [1.25, 3.48],
        ]),
        0.0,
    );
    pen.sheet(
        Coat::Cherry,
        &shape(&[
            [0.98, 5.55],
            [1.10, 6.12],
            [0.62, 6.55],
            [-0.02, 6.68],
            [-0.22, 6.60],
        ]),
        0.004,
    );
    pen.sheet(
        Coat::Cherry,
        &shape(&[[-0.45, 5.98], [-0.30, 5.35], [0.10, 5.12], [0.12, 5.50]]),
        -0.004,
    );
    let mut side = Pen::new();
    side.sheet(
        Coat::Sunset,
        &shape(&[
            [-0.62, 6.25],
            [-0.20, 5.98],
            [0.22, 5.52],
            [-0.10, 5.55],
            [-0.55, 5.86],
        ]),
        0.0,
    );
    // The gill, the lips, spots along its flank.
    let gill = shape(&[[-0.82, 6.82], [-0.62, 6.52], [-0.72, 6.18]]);
    let gill: Vec<[f32; 4]> = gill.iter().map(|&[x, y]| [x, y, -0.015, 0.022]).collect();
    side.cane(Coat::Cherry, &gill);
    pen.set(&side, [0.0, 0.0, 0.31], id_quat());
    for (x, y, r) in [
        (0.02, 6.18, 0.075),
        (0.42, 5.98, 0.065),
        (0.72, 5.62, 0.070),
        (0.30, 6.26, 0.045),
        (0.98, 5.28, 0.055),
        (1.16, 4.92, 0.050),
        (0.62, 5.90, 0.040),
    ] {
        pen.set(&spot(r), [-x, y, 0.285 - 0.5 * (r - 0.04)], id_quat());
    }
    parts.push(pen.part([0.0, 0.0, z], front()));
    // Two brackets carry it on the frame.
    let mut arms = Pen::new();
    arms.rod(
        Coat::Iron,
        [1.30, 4.55, z + 0.05],
        [1.30, 4.55, FACE + 0.1],
        0.05,
        0.0,
    );
    arms.rod(
        Coat::Iron,
        [0.28, 5.84, z + 0.05],
        [0.28, 5.84, FACE + 0.1],
        0.05,
        0.0,
    );
    parts.push(arms.here());
    parts
}

fn spot(r: f32) -> Pen {
    let mut pen = Pen::new();
    pen.coin(Coat::Sunset, [r, 0.05], [0.0; 3]);
    pen
}

/// The painters' walk under the picture, its lamps, and a pot left on it.
fn catwalk() -> Vec<Generator> {
    let y = FOOT - 0.30;
    let z = FACE - 0.62;
    let mut parts = vec![firm(slab(
        [WIDE + 0.1, 0.05, 0.62],
        [0.0, y, z + 0.02],
        Coat::Iron,
    ))];
    let mut pen = Pen::new();
    pen.block(Coat::Chrome, [WIDE + 0.14, 0.09, 0.03], [0.0, y, z - 0.30]);
    for x in [-3.4, -1.15, 1.15, 3.4] {
        pen.rod(
            Coat::Iron,
            [x, y - 0.02, z - 0.24],
            [x, FOOT - 0.88, -0.08],
            0.03,
            0.0,
        );
    }
    pen.rod(
        Coat::Cherry,
        [2.9, y + 0.02, z - 0.1],
        [2.9, y + 0.20, z - 0.1],
        0.09,
        0.0,
    );
    pen.rod(
        Coat::Wood,
        [2.9, y + 0.12, z - 0.1],
        [3.02, y + 0.42, z - 0.05],
        0.014,
        0.0,
    );
    for x in [-2.3, 0.0, 2.3] {
        let at = [x, y + 0.17, z - 0.14];
        pen.rod(Coat::Iron, [x, y, at[2]], [x, y + 0.16, at[2]], 0.025, 0.0);
        pen.block_turned(Coat::Mint, [0.40, 0.16, 0.26], at, quat_x(0.45));
        let mut lamp = slab(
            [0.33, 0.05, 0.19],
            [x, at[1] + 0.085, at[2] + 0.041],
            Coat::Bulb,
        );
        lamp.transform.rotation = quat_x(0.45);
        parts.push(lit(
            lamp,
            Lamp::Flood {
                over: 2.0,
                aim: [0.0, 1.0, 0.34],
            },
        ));
    }
    parts.push(pen.here());
    parts
}
