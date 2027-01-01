//! Washing green - two iron posts with arms and four lines between them, as
//! they stand behind the city's houses, with a big family's wash (#2162).
//!
//! What hangs on a line sways with it, so there are two parts that move: the
//! sheets on the first line, the shirts on the third. The washing lines of
//! the poor ([`laundry_line`](super::super::laundry_line)) are another thing:
//! one cord between two forked sticks.
//!
//! At knee height somebody has strung a line of their own, and washed for
//! their doll.

use std::f32::consts::PI;

use crate::items::util::{
    assemble, drum, firm, id_quat, plus, quat_x, quat_y, quat_z, turned, turning, windblown,
};
use crate::pds::Generator;
use crate::{CatalogueEntry, Footprint, StructureRole};

use super::super::craft::hung;
use super::coats::{Coat, Dye, GREEN, NEW_WOOD, ROPE, WICKER, washed};
use super::kit::{Drawing, built};

/// The posts stand here on either side, the lines leave them this high, and
/// sag by so much in the middle.
const POST_X: f32 = 2.04;
const HIGH: f32 = 1.86;
const SAG: f32 = 0.075;
/// The four lines, from the front.
const LINES: [f32; 4] = [-0.60, -0.20, 0.20, 0.60];

const LINEN: Coat = washed(Dye::Linen);
const INDIGO: Coat = washed(Dye::Indigo);
const MADDER: Coat = washed(Dye::Madder);
const OCHRE: Coat = washed(Dye::Ochre);

pub struct YardWashingGreen;

impl CatalogueEntry for YardWashingGreen {
    fn slug(&self) -> &'static str {
        "yard_washing_green"
    }
    fn name(&self) -> &'static str {
        "Washing Green"
    }
    fn description(&self) -> &'static str {
        "Four lines between iron posts, a big family's wash, and a doll's."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Yard
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 2.6,
            min_spawn_dist: 20.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// A line's height over `x`.
fn line(x: f32) -> f32 {
    HIGH - SAG * (1.0 - (x / POST_X).powi(2))
}

/// A post's arm with its hooks, and the collar it turns in.
fn arms() -> Drawing {
    let mut post = Drawing::new();
    let up = HIGH;
    post.rod(
        GREEN,
        [0.0, up + 0.03, -0.72],
        [0.0, up + 0.03, 0.72],
        0.024,
        0.0,
    );
    post.drum(GREEN, [0.046, 0.11], [0.0, up + 0.01, 0.0], id_quat(), 0.0);
    post.drum(
        GREEN,
        [0.036, 0.030],
        [0.0, up + 0.085, 0.0],
        id_quat(),
        0.5,
    );
    post.drum(GREEN, [0.060, 0.030], [0.0, 0.012, 0.0], id_quat(), 0.5);
    // Two braces under the arm.
    for z in [-1.0, 1.0] {
        let (low, high) = ([0.0, up - 0.24, z * 0.02], [0.0, up + 0.02, z * 0.32]);
        post.bar(GREEN, low, high, 0.018);
    }
    for z in LINES {
        post.block(GREEN, [0.050, 0.012, 0.012], [-0.030, up + 0.008, z]);
    }
    let mut it = Drawing::new();
    it.set(&post, [POST_X + 0.02, 0.0, 0.0], id_quat());
    it.set(&post, [-POST_X - 0.02, 0.0, 0.0], quat_y(PI));
    // The lines, each in six lengths.
    let cord: Vec<[f32; 4]> = (0..7)
        .map(|i| {
            let x = POST_X * (i as f32 / 3.0 - 1.0);
            [x, line(x), 0.0, 0.0055]
        })
        .collect();
    let mut one = Drawing::new();
    one.cane(ROPE, &cord);
    for z in LINES {
        it.set(&one, [0.0, 0.0, z], id_quat());
    }
    // Pegs left on the lines that are bare.
    for (x, z) in [
        (-1.31, LINES[1]),
        (-1.22, LINES[1]),
        (0.37, LINES[1]),
        (1.20, LINES[3]),
        (-0.64, LINES[3]),
    ] {
        it.set(&peg(), [x, line(x), z], quat_z(x * 0.1));
    }
    it
}

/// A peg with the line at the origin.
fn peg() -> Drawing {
    let mut it = Drawing::new();
    it.block(NEW_WOOD, [0.013, 0.078, 0.011], [0.0, -0.012, -0.0095]);
    it.block(NEW_WOOD, [0.013, 0.078, 0.011], [0.0, -0.012, 0.0095]);
    it
}

/// Everything on the line at `z`, its pegs at `xs`, swaying together by `deg`.
fn pegged(z: f32, xs: &[f32], deg: f32, mut cloths: Vec<Generator>, more: Drawing) -> Generator {
    let mut drawn = more;
    for x in xs {
        drawn.set(&peg(), [*x, line(*x), z], id_quat());
    }
    cloths.push(drawn.here());
    let hub = drum(0.010, 0.010, 6, [0.0, line(0.0), z], ROPE);
    turning(hub, [1.0, 0.0, 0.0], windblown(deg), cloths)
}

/// The sheets and a pillow's case, and the bag the pegs come out of.
fn sheets() -> Generator {
    let z = LINES[0];
    let wide = [1.36, 1.02, 0.46];
    let at = [-0.98, 0.34, 1.20];
    let cloths = vec![
        hung(
            [wide[0], 1.42, 0.010],
            &[0.030, -0.046, 0.044, -0.044, -0.030, 0.050, 0.020],
            [0.0, 0.72],
            [at[0], line(at[0]) + 0.004, z],
            LINEN,
        ),
        hung(
            [wide[1], 1.20, 0.010],
            &[-0.030, 0.042, -0.042, 0.042, -0.020],
            [0.0, 0.66],
            [at[1], line(at[1]) + 0.004, z],
            INDIGO,
        ),
    ];
    let pegs: Vec<f32> = (0..3)
        .flat_map(|i| {
            let (x, half) = (at[i], wide[i] / 2.0 - 0.05);
            let middle = if i < 2 { Some(x + 0.04) } else { None };
            [Some(x - half), middle, Some(x + half)]
        })
        .flatten()
        .collect();
    // The pillow's case, flat and stiff; the bag on its hanger, pegs looking
    // out of it.
    let mut bag = Drawing::new();
    bag.block_turned(
        LINEN,
        [wide[2], 0.68, 0.016],
        [at[2], line(at[2]) - 0.338, z + 0.014],
        quat_x(-0.04),
    );
    let (x, y) = (1.66, line(1.66));
    bag.stump(
        MADDER,
        [0.215, 0.20, 0.070],
        [x, y - 0.185, z],
        quat_x(PI),
        0.22,
    );
    bag.bar(NEW_WOOD, [x - 0.10, y - 0.085, z], [x, y - 0.010, z], 0.010);
    bag.bar(NEW_WOOD, [x + 0.10, y - 0.085, z], [x, y - 0.010, z], 0.010);
    for (i, px) in [-0.06, -0.015, 0.045].into_iter().enumerate() {
        bag.set(
            &peg(),
            [x + px, y - 0.062, z + 0.012],
            quat_z(0.5 - 0.5 * i as f32),
        );
    }
    pegged(z, &pegs, 7.0, cloths, bag)
}

/// A shirt pegged by its shoulders: its body, and its sleeves, which
/// are flat and stiff with drying.
fn shirt(x: f32, [wide, long]: [f32; 2], coat: Coat, more: &mut Drawing) -> Generator {
    let z = LINES[2];
    let top = line(x) + 0.004;
    for side in [-1.0_f32, 1.0] {
        let turn = quat_z(side * 0.34);
        let sleeve = 0.74 * long;
        let [dx, dy, _] = turned(turn, [0.0, -0.5 * sleeve, 0.0]);
        let shoulder = [x + side * (wide * 0.47), top - 0.03, z + 0.004];
        more.block_turned(
            coat,
            [0.25 * wide, sleeve, 0.030],
            plus(shoulder, [dx, dy, 0.0]),
            turn,
        );
    }
    hung(
        [wide, long, 0.012],
        &[0.022, -0.030, 0.028, -0.026, 0.020],
        [0.10, 0.45],
        [x, top, z],
        coat,
    )
}

/// A sock, pegged by its cuff.
fn sock(coat: Coat) -> Drawing {
    let mut it = Drawing::new();
    it.rod(coat, [0.0, 0.004, 0.0], [0.0, -0.215, 0.0], 0.032, 0.0);
    it.rod(
        coat,
        [-0.010, -0.205, 0.0],
        [0.088, -0.236, 0.0],
        0.032,
        0.0,
    );
    it
}

/// Two shirts, a pair of work trousers, and the socks.
fn shirts() -> Generator {
    let z = LINES[2];
    let (mut cloths, mut pegs, mut more) = (Vec::new(), Vec::new(), Drawing::new());
    for (x, size, coat) in [(-1.40, [0.54, 0.74], OCHRE), (-0.42, [0.46, 0.62], MADDER)] {
        cloths.push(shirt(x, size, coat, &mut more));
        pegs.extend([x - size[0] * 0.36, x + size[0] * 0.36]);
    }
    // The trousers, hung by the waist.
    let (x, top) = (0.20, line(0.20));
    more.block(INDIGO, [0.37, 0.20, 0.036], [x, top - 0.092, z]);
    for side in [-1.0, 1.0] {
        more.block_turned(
            INDIGO,
            [0.172, 0.74, 0.030],
            [x + side * 0.112, top - 0.54, z],
            quat_z(side * 0.035),
        );
        pegs.push(x + side * 0.15);
    }
    // Five socks: one of them has no fellow.
    for (i, coat) in [LINEN, LINEN, LINEN, LINEN, MADDER].into_iter().enumerate() {
        let x = 0.72 + 0.155 * i as f32;
        pegs.push(x);
        more.set(&sock(coat), [x, line(x), z], id_quat());
    }
    pegged(z, &pegs, 11.0, cloths, more)
}

/// The doll's line, from the post to a stick, and the doll's clothes.
fn dolls() -> Drawing {
    let mut it = Drawing::new();
    let [from, to] = [-POST_X + 0.03, -1.12];
    let (y, z) = (0.43, -0.03);
    it.rod(
        NEW_WOOD,
        [to, -0.15, z],
        [to + 0.02, y + 0.05, z],
        0.011,
        0.2,
    );
    let sag = |t: f32| y - 0.05 * (1.0 - (2.0 * t - 1.0).powi(2));
    let cord: Vec<[f32; 4]> = (0..5)
        .map(|i| {
            let t = i as f32 / 4.0;
            [from + (to - from) * t, sag(t), z, 0.0035]
        })
        .collect();
    it.cane(ROPE, &cord);
    let at = |t: f32| [from + (to - from) * t, sag(t), z];
    let mut dress = Drawing::new();
    dress.sheet(
        MADDER,
        &[
            [-0.030, 0.0],
            [-0.064, -0.028],
            [-0.050, -0.046],
            [-0.028, -0.034],
            [-0.070, -0.155],
            [0.070, -0.155],
            [0.028, -0.034],
            [0.050, -0.046],
            [0.064, -0.028],
            [0.030, 0.0],
        ],
        0.0,
    );
    let mut trousers = Drawing::new();
    trousers.sheet(
        INDIGO,
        &[
            [-0.034, 0.0],
            [-0.042, -0.120],
            [-0.008, -0.120],
            [0.0, -0.045],
            [0.008, -0.120],
            [0.042, -0.120],
            [0.034, 0.0],
        ],
        0.0,
    );
    for (i, (t, what, wide)) in [(0.30, &dress, 0.022), (0.66, &trousers, 0.026)]
        .into_iter()
        .enumerate()
    {
        let here = at(t);
        it.set(what, here, quat_x(0.12 - 0.10 * i as f32));
        for side in [-1.0, 1.0] {
            it.block(
                NEW_WOOD,
                [0.007, 0.030, 0.012],
                [here[0] + side * wide, here[1] + 0.002, here[2]],
            );
        }
    }
    it
}

fn build_tree() -> Generator {
    let posts = [-1.0, 1.0]
        .map(|side| {
            firm(drum(
                0.036,
                HIGH + 0.36,
                10,
                [side * (POST_X + 0.02), (HIGH - 0.24) / 2.0, 0.0],
                GREEN,
            ))
        })
        .to_vec();
    let mut drawn = arms();
    drawn.set(&dolls(), [0.0; 3], id_quat());
    // The basket, what is left in it, and a sleeve that hangs out.
    let stands = [0.94, -0.02, -1.02];
    let mut handle = Drawing::new();
    handle.stump(
        WICKER,
        [0.50, 0.27, 0.50],
        [0.0, 0.135, 0.0],
        quat_x(PI),
        0.26,
    );
    handle.block(WICKER, [0.52, 0.030, 0.52], [0.0, 0.262, 0.0]);
    handle.drum(LINEN, [0.225, 0.070], [0.0, 0.300, 0.0], id_quat(), 0.5);
    for side in [-1.0, 1.0] {
        handle.cane(
            ROPE,
            &[
                [side * 0.245, 0.255, -0.075, 0.011],
                [side * 0.290, 0.325, -0.040, 0.011],
                [side * 0.290, 0.325, 0.040, 0.011],
                [side * 0.245, 0.255, 0.075, 0.011],
            ],
        );
    }
    handle.cane(
        OCHRE,
        &[
            [0.02, 0.320, -0.06, 0.036],
            [0.05, 0.300, -0.27, 0.036],
            [0.07, 0.120, -0.285, 0.036],
        ],
    );
    drawn.set(&handle, stands, quat_y(0.4));
    let mut all = built(posts, &drawn);
    all.extend([sheets(), shirts()]);
    assemble(all)
}
