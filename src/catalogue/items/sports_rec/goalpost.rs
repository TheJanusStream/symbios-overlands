//! The goal of a training pitch (#972), set up for shooting practice: a white
//! frame with hoops that bow back to the ground, a net you can see through
//! hung on them, and in its mouth four rings in the festival's colours, one
//! for each corner. Somebody has just gone home and left the ball.

use crate::catalogue::items::util::{
    bind, boss, cut_round, drum, firm, hoop, limb, nest, quat_x, strut, tipped, upright,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::coats::{BANDS, Coat};
use super::kit::{ball, net, set};

pub struct Goalpost;

impl CatalogueEntry for Goalpost {
    fn slug(&self) -> &'static str {
        "goalpost"
    }
    fn name(&self) -> &'static str {
        "Goalpost"
    }
    fn description(&self) -> &'static str {
        "White goal with a hanging net, four coloured targets to aim at, a ball and a few cones."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Prop
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::SportsRec]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::SPORTS_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 4.0,
            min_spawn_dist: 22.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// Half the goal's mouth, and the bar's height.
const HALF: f32 = 3.5;
const BAR: f32 = 2.44;
/// How the net falls behind the bar: height and depth.
const FALL: [[f32; 2]; 4] = [[BAR, 0.0], [2.38, 0.80], [1.32, 1.42], [0.03, 1.75]];

fn build_tree() -> Generator {
    const POST: f32 = 0.062;
    let post = |x: f32| {
        firm(drum(
            POST,
            BAR + 0.4,
            14,
            [x, BAR / 2.0 - 0.2, 0.0],
            Coat::White,
        ))
    };
    let mut parts = vec![
        post(HALF),
        limb(
            &[[-HALF, BAR, 0.0, POST], [HALF, BAR, 0.0, POST]],
            [14, 2],
            Coat::White,
        ),
        // The bar on the ground that holds the net down.
        limb(
            &[[-HALF, 0.03, 1.75, 0.035], [HALF, 0.03, 1.75, 0.035]],
            [8, 2],
            Coat::White,
        ),
    ];
    for x in [-HALF, HALF] {
        parts.push(boss([POST * 1.02; 3], [8, 14], [x, BAR, 0.0], Coat::White));
        let hoop: Vec<[f32; 4]> = FALL.iter().map(|[y, z]| [x, *y, *z, 0.032]).collect();
        parts.push(limb(&hoop, [8, 5], Coat::White));
        parts.push(strut(
            [x, 0.03, 0.0],
            [x, 0.03, 1.75],
            0.03,
            8,
            Coat::White.into(),
        ));
        // The net at its side, cord by cord under the hoop.
        let deep = |y: f32| {
            let k = (0..3).find(|k| y >= FALL[k + 1][0]).unwrap_or(2);
            let [[y0, z0], [y1, z1]] = [FALL[k], FALL[k + 1]];
            z0 + (z1 - z0) * (y0 - y) / (y0 - y1)
        };
        for i in 1..9 {
            let y = 0.27 * i as f32;
            parts.push(strut(
                [x, y, 0.0],
                [x, y, deep(y)],
                0.008,
                4,
                Coat::Chalk.into(),
            ));
        }
        for i in 1..7 {
            let z = 0.25 * i as f32;
            let top = (0..60)
                .map(|k| BAR - 0.04 * k as f32)
                .find(|y| deep(*y) >= z);
            let top = top.unwrap_or(0.05);
            parts.push(strut(
                [x, 0.03, z],
                [x, top, z],
                0.008,
                4,
                Coat::Chalk.into(),
            ));
        }
    }
    for pair in FALL.windows(2) {
        let [[y0, z0], [y1, z1]] = [pair[0], pair[1]];
        let long = (y0 - y1).hypot(z1 - z0);
        let panel = net([2.0 * HALF, long], 0.25, 0.016, Coat::Chalk);
        parts.push(set(panel, [0.0, y1, z1], quat_x((z0 - z1).atan2(y0 - y1))));
    }
    // A ring to aim at in every corner, each on its own cord.
    for (i, coat) in BANDS.into_iter().enumerate() {
        let x = [2.75, 1.05, -0.95, -2.7][i];
        let y = [1.80, 0.75, 1.55, 0.62][i];
        const R: f32 = 0.36;
        parts.push(tipped(
            hoop([R, 0.045], [8, 24], [x, y, -0.02], coat),
            upright(),
        ));
        for side in [-0.2, 0.2] {
            parts.push(strut(
                [x + side, y + 0.32, -0.02],
                [x + side, BAR, 0.0],
                0.010,
                4,
                Coat::White.into(),
            ));
        }
    }
    parts.extend(ball(
        [1.9, 0.20, -1.15],
        0.22,
        &[
            Coat::White,
            Coat::Sky,
            Coat::White,
            Coat::Yellow,
            Coat::White,
            Coat::Leaf,
        ],
    ));
    for (i, [x, z]) in [[-1.2, -1.5], [-2.2, -1.9], [-3.1, -2.4]]
        .into_iter()
        .enumerate()
    {
        let coat = [Coat::Orange, Coat::Yellow, Coat::Orange][i];
        parts.push(cut_round(
            &[
                (0.0, -0.05),
                (0.20, -0.05),
                (0.20, 0.03),
                (0.13, 0.05),
                (0.035, 0.42),
                (0.0, 0.42),
            ],
            14,
            [x, 0.0, z],
            coat,
        ));
    }
    nest(post(-HALF), bind(parts))
}
