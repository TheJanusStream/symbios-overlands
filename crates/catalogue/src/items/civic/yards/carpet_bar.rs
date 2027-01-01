//! Carpet bar - the iron bar on two posts that every old yard of the city
//! has for beating carpets on, and that its children have always used for
//! everything else (#2162).
//!
//! A carpet hangs over it, front and back, with its beater leaning at the
//! post. The bar is bright where hands hold it. On the free end a rope with a
//! stick in it is tied, and swings.
//!
//! On the carpet sits the one who came for it: a moth.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use crate::items::util::{
    assemble, drum, firm, id_quat, limb, quat_x, quat_y, quat_z, turning, windblown,
};
use crate::pds::Generator;
use crate::{CatalogueEntry, Footprint, StructureRole};

use super::coats::{Coat, Dye, GREEN, ROPE, STEEL, paint, washed};
use super::kit::{Drawing, built};

/// Half the way from post to post, and the bar's height and thickness.
const HALF: f32 = 1.16;
const BAR: f32 = 1.72;
const THICK: f32 = 0.027;
/// The carpet: its middle, its width, and the height of its two hems.
const CARPET: f32 = -0.36;
const WIDE: f32 = 1.16;
const FRONT: f32 = 0.56;
const BACK: f32 = 0.98;
/// How far before the bar its front hangs.
const FACE: f32 = THICK + 0.010;

const MADDER: Coat = Coat::Carpet;
const INDIGO: Coat = washed(Dye::Indigo);
const OCHRE: Coat = washed(Dye::Ochre);
const LINEN: Coat = washed(Dye::Linen);
const MOTH: Coat = paint([0.20, 0.13, 0.075]);

pub struct YardCarpetBar;

impl CatalogueEntry for YardCarpetBar {
    fn slug(&self) -> &'static str {
        "yard_carpet_bar"
    }
    fn name(&self) -> &'static str {
        "Carpet Bar"
    }
    fn description(&self) -> &'static str {
        "The iron bar for beating carpets, a carpet over it, and the children's rope."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Yard
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 1.4,
            min_spawn_dist: 20.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The frame: bar, knees, struts in the ground.
fn frame() -> Drawing {
    let mut it = Drawing::new();
    it.rod(
        GREEN,
        [-HALF - 0.10, BAR, 0.0],
        [HALF + 0.10, BAR, 0.0],
        THICK,
        0.0,
    );
    // Where it is held.
    it.rod(
        STEEL,
        [0.36, BAR, 0.0],
        [0.98, BAR, 0.0],
        THICK + 0.004,
        0.0,
    );
    for side in [-1.0, 1.0] {
        let x = side * HALF;
        it.rod(
            GREEN,
            [side * (HALF + 0.095), BAR, 0.0],
            [side * (HALF + 0.125), BAR, 0.0],
            THICK + 0.010,
            0.3,
        );
        it.drum(GREEN, [0.050, 0.075], [x, BAR, 0.0], id_quat(), 0.0);
        it.rod(
            GREEN,
            [x, BAR - 0.26, 0.0],
            [x - side * 0.24, BAR - 0.01, 0.0],
            0.014,
            0.0,
        );
        // A strut behind, for whoever beats in earnest.
        it.rod(GREEN, [x, -0.20, 0.50], [x, 0.78, 0.02], 0.018, 0.0);
        it.drum(GREEN, [0.062, 0.030], [x, 0.012, 0.0], id_quat(), 0.4);
    }
    // The low bar the smaller ones turn over.
    it.rod(GREEN, [0.44, 0.98, 0.0], [HALF, 0.98, 0.0], 0.019, 0.0);
    it.rod(GREEN, [0.44, 0.98, 0.0], [0.44, BAR, 0.0], 0.019, 0.0);
    it
}

/// The carpet over the bar. Its run is drawn across and up, and turned.
fn carpet() -> Drawing {
    let mut it = Drawing::new();
    let over = THICK + 0.008;
    let mut path: Vec<[f32; 2]> = vec![[0.045, BACK], [0.034, 1.32]];
    path.extend((0..6).map(|i| {
        let a = PI * i as f32 / 5.0;
        [over * a.cos(), BAR + over * a.sin()]
    }));
    path.push([-over, FRONT]);
    let mut run = Drawing::new();
    run.strap(MADDER, &path, [0.014; 2], WIDE, 0.0);
    it.set(&run, [CARPET, 0.0, 0.0], quat_y(-FRAC_PI_2));

    // The pattern, woven on the front: a border, and three stars in a field.
    let mut woven = Drawing::new();
    let (low, high) = (FRONT + 0.16, 1.665);
    let middle = (low + high) / 2.0;
    for (coat, inset, wide) in [(INDIGO, 0.075, 0.060), (OCHRE, 0.135, 0.018)] {
        let half = WIDE / 2.0 - inset;
        for x in [-half, half] {
            woven.block(coat, [wide, high - low + 0.02, 0.006], [x, middle, 0.0]);
        }
    }
    for i in 0..3 {
        let y = low + 0.175 + 0.30 * i as f32;
        for x in [-0.25, 0.0, 0.25] {
            woven.set(&star(), [x, y, -0.004], id_quat());
        }
    }
    // Small knots up both borders.
    for side in [-1.0, 1.0] {
        for i in 0..8 {
            let y = low + 0.06 + 0.115 * i as f32;
            let at = [side * (WIDE / 2.0 - 0.075), y, -0.003];
            woven.block_turned(OCHRE, [0.022, 0.022, 0.006], at, quat_z(PI / 4.0));
        }
    }
    it.set(&woven, [CARPET, 0.0, -FACE - 0.0045], id_quat());
    // Bands before the hem, and the fringe.
    for (up, high, coat) in [(0.090, 0.060, INDIGO), (0.145, 0.018, OCHRE)] {
        for (hem, z) in [(FRONT, -FACE - 0.0055), (BACK, 0.0)] {
            // The back falls a little outward.
            let (z, lean) = if z == 0.0 {
                (0.0508 - up * 0.032, -0.032)
            } else {
                (z, 0.0)
            };
            it.block_turned(
                coat,
                [WIDE - 0.09, high, 0.006],
                [CARPET, hem + up, z],
                quat_x(lean),
            );
        }
    }
    let mut tassel = Drawing::new();
    tassel.stump(
        LINEN,
        [0.022, 0.060, 0.010],
        [0.0, -0.022, 0.0],
        id_quat(),
        0.5,
    );
    for i in 0..22 {
        let x = CARPET + WIDE * ((i as f32 + 0.5) / 22.0 - 0.5);
        it.set(
            &tassel,
            [x, FRONT, -over],
            quat_z(0.10 * (i % 3) as f32 - 0.1),
        );
        if i % 2 == 0 {
            it.set(&tassel, [x, BACK, 0.045], id_quat());
        }
    }
    it
}

/// A star of the carpet's field.
fn star() -> Drawing {
    let mut it = Drawing::new();
    it.sheet(
        INDIGO,
        &[[0.0, -0.135], [0.095, 0.0], [0.0, 0.135], [-0.095, 0.0]],
        0.0,
    );
    it.sheet(
        OCHRE,
        &[[0.0, -0.090], [0.063, 0.0], [0.0, 0.090], [-0.063, 0.0]],
        -0.0015,
    );
    it.sheet(
        MADDER,
        &[[0.0, -0.042], [0.030, 0.0], [0.0, 0.042], [-0.030, 0.0]],
        -0.003,
    );
    it
}

/// The moth, 5 cm across, its wings spread flat.
fn moth() -> Drawing {
    let mut it = Drawing::new();
    for side in [-1.0, 1.0] {
        let wing = |points: &[[f32; 2]]| -> Vec<[f32; 2]> {
            points.iter().map(|[x, y]| [x * side, *y]).collect()
        };
        it.sheet(
            MOTH,
            &wing(&[
                [0.002, 0.008],
                [0.022, 0.014],
                [0.027, 0.006],
                [0.018, -0.004],
                [0.002, -0.004],
            ]),
            -0.003,
        );
        it.sheet(
            LINEN,
            &wing(&[
                [0.002, -0.002],
                [0.017, -0.004],
                [0.018, -0.014],
                [0.008, -0.018],
            ]),
            -0.0015,
        );
        it.block(LINEN, [0.004, 0.004, 0.002], [side * 0.017, 0.007, -0.0045]);
    }
    it.block(MOTH, [0.005, 0.026, 0.005], [0.0, -0.002, -0.0045]);
    it
}

/// The beater, leaning at the left post: a knot of cane on a long handle.
fn beater() -> Vec<Generator> {
    // Its flat side looks to the front; its foot stands on the ground.
    let foot = [-HALF - 0.035, 0.0, -0.10];
    let lean = 0.045;
    let set = |x: f32, y: f32, z: f32, thick: f32| [foot[0] + x, y, foot[2] + y * lean + z, thick];
    let handle = limb(
        &[
            set(0.0, 0.0, 0.0, 0.015),
            set(0.0, 0.10, 0.0, 0.015),
            set(0.004, 0.30, 0.0, 0.011),
            set(0.0, 0.52, 0.0, 0.010),
        ],
        [7, 2],
        ROPE,
    );
    // Three loops out of one cane, passing over and under itself.
    let knot: Vec<[f32; 4]> = (0..16)
        .map(|i| {
            let a = TAU * i as f32 / 15.0;
            let r = 0.088 + 0.062 * (3.0 * a).cos();
            let (s, c) = (a - FRAC_PI_2 + 2.0 * PI / 3.0).sin_cos();
            set(
                r * c * 1.05,
                0.645 + r * s * 1.05,
                0.010 * (3.0 * a).sin(),
                0.0100,
            )
        })
        .collect();
    vec![handle, limb(&knot, [6, 3], ROPE)]
}

/// The rope the children tied, with its stick, swinging from the bar.
fn rope() -> Generator {
    let x = 0.74;
    let mut it = Drawing::new();
    it.rod(
        ROPE,
        [x - 0.030, BAR, 0.0],
        [x + 0.030, BAR, 0.0],
        THICK + 0.014,
        0.0,
    );
    it.rod(ROPE, [x, BAR, -0.030], [x, 0.56, 0.0], 0.013, 0.0);
    for y in [1.25, 0.92, 0.57] {
        it.drum(ROPE, [0.028, 0.040], [x, y, 0.0], id_quat(), 0.3);
    }
    it.rod(
        MOTH,
        [x - 0.17, 0.535, 0.01],
        [x + 0.17, 0.545, -0.01],
        0.018,
        0.1,
    );
    // The loose end.
    it.rod(ROPE, [x, 0.55, 0.0], [x + 0.025, 0.40, 0.012], 0.012, 0.3);
    let hub = drum(0.010, 0.010, 6, [x, BAR, 0.0], ROPE);
    turning(hub, [1.0, 0.0, 0.0], windblown(12.0), vec![it.here()])
}

fn build_tree() -> Generator {
    let posts = [-HALF, HALF]
        .map(|x| {
            firm(drum(
                0.034,
                BAR + 0.30,
                10,
                [x, (BAR - 0.30) / 2.0, 0.0],
                GREEN,
            ))
        })
        .to_vec();
    let mut drawn = frame();
    drawn.set(&carpet(), [0.0; 3], id_quat()).set(
        &moth(),
        [CARPET + 0.335, 1.33, -FACE - 0.0055],
        quat_z(0.5),
    );
    let mut all = built(posts, &drawn);
    all.extend(beater());
    all.push(rope());
    assemble(all)
}
