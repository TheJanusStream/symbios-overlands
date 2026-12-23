//! Laundry line - a day's washing between two forked posts (#972). A
//! prosperity-Poor scatter prop: little to hang up, and all of it clean.
//!
//! Every cloth is one [`hung`] sheet of folds, pegged to the line, and sways
//! by its own weight in the wind: the sheet slowly, the socks at every
//! breath. The sheet has been mended with a patch that somebody liked too
//! much to hide.

use crate::catalogue::items::util::{
    assemble, boss, carried, cushion, firm, hoop, limb, quat_mul, quat_y, quat_z, slab, strut,
    thrown, tipped, turning, windblown,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::{ProsperityBand, ProsperityTier, ThemeArchetype};

use super::coats::{Coat, Dye, Wood};
use super::craft::hung;

/// The posts stand here on either side, and the line leaves them this high.
const POST_X: f32 = 1.30;
const HIGH: f32 = 1.93;
/// How far the line sags in the middle.
const SAG: f32 = 0.16;

pub struct LaundryLine;

impl CatalogueEntry for LaundryLine {
    fn slug(&self) -> &'static str {
        "laundry_line"
    }
    fn name(&self) -> &'static str {
        "Laundry Line"
    }
    fn description(&self) -> &'static str {
        "A day's washing between two forked posts, its best sheet proudly patched."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Prop
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        super::all_themes()
    }
    fn prosperity_band(&self) -> ProsperityBand {
        ProsperityBand::only(ProsperityTier::Poor)
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 1.6,
            min_spawn_dist: 20.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The line's height over `x`.
fn line(x: f32) -> f32 {
    HIGH - SAG * (1.0 - (x / POST_X).powi(2))
}

/// A post cut where a branch forked, the line in its fork.
fn post(side: f32) -> Vec<Generator> {
    let x = side * POST_X;
    let trunk = limb(
        &[
            [x, -0.30, 0.0, 0.060],
            [x + side * 0.012, 0.60, 0.010, 0.050],
            [x - side * 0.010, 1.25, -0.008, 0.045],
            [x, 1.80, 0.0, 0.042],
        ],
        [8, 2],
        Coat::Plain(Wood::Grey),
    );
    let tine = |z: f32, high: f32| {
        limb(
            &[
                [x, 1.76, 0.0, 0.034],
                [x, 1.86, z * 0.7, 0.028],
                [x + side * 0.01, high, z, 0.020],
            ],
            [7, 2],
            Coat::Plain(Wood::Grey),
        )
    };
    vec![
        firm(trunk),
        tine(-0.075, 2.04),
        tine(0.085, 1.99),
        // The line's tail, down to a peg.
        strut(
            [x, HIGH, 0.0],
            [side * 1.62, 0.02, 0.02],
            0.010,
            5,
            Coat::Rope.into(),
        ),
        strut(
            [side * 1.60, 0.12, 0.02],
            [side * 1.62, -0.10, 0.02],
            0.018,
            6,
            Coat::Plain(Wood::New).into(),
        ),
    ]
}

/// What hangs below the pegs at `x`, swaying together by `deg`.
fn pegged(xs: &[f32], deg: f32, cloths: Vec<Generator>) -> Generator {
    let peg = |x: f32| {
        slab(
            [0.016, 0.075, 0.034],
            [x, line(x) - 0.012, 0.0],
            Coat::Plain(Wood::New),
        )
    };
    let mut parts: Vec<Generator> = xs[1..].iter().map(|x| peg(*x)).collect();
    parts.extend(cloths);
    turning(peg(xs[0]), [1.0, 0.0, 0.0], windblown(deg), parts)
}

fn sheet() -> Generator {
    let (x, [wide, long], flat) = (-0.60, [0.98, 1.06], 0.75);
    let top = line(x) - 0.004;
    let folds = [
        0.020, -0.032, 0.012, 0.040, -0.020, -0.038, 0.030, 0.034, -0.030, -0.012, 0.036, -0.026,
        0.014,
    ];
    let mut cloths = vec![hung(
        [wide, long, 0.010],
        &folds,
        [0.0, flat],
        [x, top, 0.0],
        Coat::Washed(Dye::Linen),
    )];
    // The patch lies in the sheet's own folds, a thread's breadth before
    // them, with a smaller one sewn on it.
    let step = wide / (folds.len() - 1) as f32;
    let sewn = |part: std::ops::Range<usize>, [up, down]: [f32; 2], proud: f32, dye: Dye| {
        // How far the folds have opened at this height, of the hem's.
        let [upper, lower] = [up, down].map(|y| 1.0 - flat * (1.0 - y / long));
        let waves: Vec<f32> = folds[part.clone()].iter().map(|z| z * lower).collect();
        let middle = (part.start + part.end - 1) as f32 / 2.0 * step - wide / 2.0;
        hung(
            [step * (part.len() - 1) as f32, down - up, 0.012],
            &waves,
            [0.0, 1.0 - upper / lower],
            [x + middle, top - up, -proud],
            Coat::Washed(dye),
        )
    };
    cloths.push(sewn(6..11, [0.50, 0.80], 0.005, Dye::Ochre));
    cloths.push(sewn(7..10, [0.555, 0.745], 0.011, Dye::Madder));
    pegged(&[x - 0.44, x, x + 0.44], 9.0, cloths)
}

/// A shirt pegged by its shoulders, its sleeves hanging out to the sides.
fn shirt() -> Generator {
    let x = 0.235;
    let top = line(x) - 0.004;
    let dye = Coat::Washed(Dye::Indigo);
    let mut cloths = vec![hung(
        [0.44, 0.60, 0.010],
        &[0.018, -0.030, 0.024, 0.030, -0.030, -0.020, 0.028, -0.012],
        [0.20, 0.55],
        [x, top, 0.0],
        dye,
    )];
    for side in [-1.0_f32, 1.0] {
        let sleeve = hung(
            [0.130, 0.44, 0.012],
            &[0.016, -0.022, 0.014],
            [0.05, 0.2],
            [0.0; 3],
            dye,
        );
        cloths.extend(carried(
            vec![sleeve],
            [x + side * 0.145, top - 0.025, 0.004],
            quat_z(side * 0.42),
            1.0,
        ));
    }
    cloths.push(boss(
        [0.062, 0.030, 0.016],
        [5, 9],
        [x, top - 0.014, -0.010],
        Coat::Washed(Dye::Linen),
    ));
    pegged(&[x - 0.14, x + 0.14], 13.0, cloths)
}

/// Socks: two that belong together, and a small one.
fn socks() -> Generator {
    let sock = |x: f32, size: f32, coat: Coat, toe: Coat| {
        let top = line(x) - 0.002;
        let y = |v: f32| top - v * size;
        [
            limb(
                &[
                    [x, y(0.0), 0.0, 0.055 * size],
                    [x, y(0.55), 0.004, 0.058 * size],
                    [x, y(0.95), 0.0, 0.066 * size],
                    [x + 0.13 * size, y(1.12), 0.0, 0.066 * size],
                    [x + 0.25 * size, y(1.16), 0.0, 0.060 * size],
                ],
                [6, 2],
                coat,
            ),
            boss(
                [0.085 * size, 0.068 * size, 0.066 * size],
                [5, 7],
                [x + 0.275 * size, y(1.165), 0.0],
                toe,
            ),
        ]
    };
    let red = Coat::Washed(Dye::Madder);
    let pale = Coat::Washed(Dye::Linen);
    let mut all = Vec::new();
    all.extend(sock(0.60, 0.29, red, pale));
    all.extend(sock(0.73, 0.29, red, red));
    all.extend(sock(0.85, 0.16, Coat::Washed(Dye::Ochre), pale));
    pegged(&[0.60, 0.73, 0.85], 18.0, all)
}

fn towel() -> Generator {
    let x = 1.055;
    let top = line(x) - 0.004;
    pegged(
        &[x - 0.11, x + 0.11],
        14.0,
        vec![hung(
            [0.29, 0.52, 0.012],
            &[0.014, -0.022, 0.020, -0.016, 0.018],
            [0.04, 0.6],
            [x, top, 0.0],
            Coat::Washed(Dye::Sage),
        )],
    )
}

/// The basket the washing came in, with what is still to be hung.
fn basket(at: [f32; 3]) -> Vec<Generator> {
    let mut parts = vec![
        thrown(
            &[
                (0.0, 0.0),
                (0.165, 0.0),
                (0.200, 0.10),
                (0.225, 0.22),
                (0.212, 0.225),
                (0.190, 0.14),
                (0.0, 0.13),
            ],
            16,
            [0.0; 3],
            Coat::Burlap(1.0),
        ),
        hoop([0.219, 0.013], [5, 18], [0.0, 0.222, 0.0], Coat::Rope),
        hoop([0.188, 0.010], [4, 16], [0.0, 0.055, 0.0], Coat::Rope),
        cushion(
            [0.150, 0.060, 0.105],
            [0.8, 0.7],
            [6, 12],
            [-0.02, 0.200, 0.015],
            Coat::Washed(Dye::Linen),
        ),
        tipped(
            cushion(
                [0.090, 0.040, 0.075],
                [0.8, 0.7],
                [6, 10],
                [0.075, 0.235, -0.045],
                Coat::Washed(Dye::Ochre),
            ),
            quat_mul(quat_y(0.5), quat_z(0.2)),
        ),
    ];
    for side in [-1.0_f32, 1.0] {
        parts.push(limb(
            &[
                [side * 0.216, 0.200, -0.060, 0.012],
                [side * 0.250, 0.285, -0.030, 0.012],
                [side * 0.250, 0.285, 0.030, 0.012],
                [side * 0.216, 0.200, 0.060, 0.012],
            ],
            [5, 2],
            Coat::Rope,
        ));
    }
    carried(parts, at, quat_y(0.4), 1.0)
}

fn build_tree() -> Generator {
    let mut parts = post(-1.0);
    parts.extend(post(1.0));
    let cord: Vec<[f32; 4]> = (0..9)
        .map(|i| {
            let x = POST_X * (i as f32 / 4.0 - 1.0);
            [x, line(x), 0.0, 0.010]
        })
        .collect();
    parts.push(limb(&cord, [5, 2], Coat::Rope));
    parts.extend([sheet(), shirt(), socks(), towel()]);
    parts.extend(basket([0.62, 0.0, -0.34]));
    assemble(parts)
}
