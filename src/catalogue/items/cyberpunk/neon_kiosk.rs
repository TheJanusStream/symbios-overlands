//! Neon kiosk - a noodle stand (#972): a counter for two under a barrel roof
//! of red and cream, a kitchen no deeper than an arm, and on the roof the
//! picture of what it sells. Hundreds of them furnish a Berlin of this
//! theme, so nearly all of it is one node, and its back - which is what half
//! the street sees - has its own fan, its gas bottle and a poster.

use std::f32::consts::PI;

use crate::catalogue::items::util::{
    carried, drum, firm, footing, limb, nest, quat_x, quat_y, slab, tipped,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::coats::Coat;
use super::fx;
use super::market::{bar, cooler, lantern, long_lantern, stool};
use super::pack::packed;
use super::tubes::{BOWL, CAT, Sketch};

pub struct NeonKiosk;

impl CatalogueEntry for NeonKiosk {
    fn slug(&self) -> &'static str {
        "neon_kiosk"
    }
    fn name(&self) -> &'static str {
        "Neon Kiosk"
    }
    fn description(&self) -> &'static str {
        "A noodle stand with two stools, lanterns at its corners and a neon bowl on its roof."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Prop
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Cyberpunk]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::CYBER_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 1.5,
            min_spawn_dist: 20.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The roof's run from its front edge to its back one: z and y.
const BARREL: [[f32; 2]; 6] = [
    [-0.80, 2.20],
    [-0.60, 2.23],
    [-0.30, 2.45],
    [0.10, 2.53],
    [0.48, 2.42],
    [0.72, 2.22],
];

fn build_tree() -> Generator {
    let mut root = firm(slab([1.6, 0.2, 1.2], [0.0, 0.1, 0.0], Coat::Stone));
    root.audio = fx::neon_buzz();

    let mut parts = Vec::new();
    // The frame and what it carries.
    for x in [-0.72, 0.72] {
        parts.push(slab([0.06, 2.2, 0.06], [x, 1.25, -0.26], Coat::Iron));
        parts.push(slab([0.06, 2.1, 0.06], [x, 1.22, 0.53], Coat::Iron));
        parts.push(bar([x, 2.27, -0.40], [x, 2.27, 0.56], 0.025, Coat::Iron));
        parts.push(bar([x, 1.86, -0.27], [x, 2.24, -0.70], 0.018, Coat::Iron));
    }
    for (z, y) in [(-0.62, 2.18), (0.56, 2.26)] {
        parts.push(bar([-0.80, y, z], [0.80, y, z], 0.022, Coat::Iron));
    }
    parts.extend(roof());

    // The counter, a shelf before it for the bowls, and its two guests.
    parts.push(firm(slab(
        [1.38, 0.86, 0.26],
        [0.0, 0.62, -0.04],
        Coat::Enamel,
    )));
    parts.push(slab([1.52, 0.06, 0.44], [0.0, 1.07, -0.09], Coat::Wood));
    parts.push(slab([1.40, 0.07, 0.03], [0.0, 0.30, -0.175], Coat::Red));
    for x in [-0.36, 0.36] {
        parts.extend(stool([x, 0.2, -0.43], 0.56, Coat::Red));
    }
    parts.extend(kitchen());

    let mut lit = Sketch::default();
    // The bowl over the roof, on its two irons.
    for x in [-0.30, 0.30] {
        lit.rod(Coat::Iron, [x, 2.42, -0.16], [x, 2.80, -0.16], 0.016);
    }
    lit.rod(
        Coat::Iron,
        [-0.40, 2.62, -0.135],
        [0.40, 2.62, -0.135],
        0.014,
    );
    lit.picture(
        &BOWL,
        [0.0, 3.06, -0.17],
        0.98,
        0.017,
        [Coat::Magenta, Coat::Cyan, Coat::Acid],
    );
    // A wave of light along the counter's foot, a warm tube under the roof.
    let wave: Vec<[f32; 3]> = (0..=12)
        .map(|i| {
            let up = [0.0, 0.05, 0.0, -0.05][i % 4];
            [-0.60 + 0.1 * i as f32, 0.70 + up, -0.185]
        })
        .collect();
    lit.line(Coat::Cyan, &wave, 0.012);
    lit.bar(Coat::Bulb, [0.0, 2.295, 0.06], [1.43, 0.035, 0.05]);
    long_lantern(&mut lit, [0.81, 2.14, -0.62], 0.125, Coat::Lantern);
    long_lantern(&mut lit, [-0.81, 2.14, -0.62], 0.125, Coat::Lantern);
    for x in [-0.22, 0.24] {
        lit.rod(Coat::Iron, [x, 2.18, -0.62], [x, 2.05, -0.62], 0.006);
        lantern(&mut lit, [x, 2.06, -0.62], 0.075, Coat::Bulb);
    }
    parts.push(lit.at([0.0; 3]));
    // Round the back, a cat that beckons.
    let mut back = Sketch::default();
    back.picture(
        &CAT,
        [0.0, 0.0, 0.0],
        0.42,
        0.010,
        [Coat::Magenta, Coat::Cyan, Coat::Acid],
    );
    parts.push(tipped(back.at([-0.36, 1.66, 0.605]), quat_y(PI)));

    let mut parts = packed(parts, &[]);
    parts.push(footing(1.5, 1.1, [0.0, 0.0], 1.5));
    nest(root, parts)
}

/// Seven strips of cloth over the barrel, red and cream in turn, a scallop
/// at the front edge of each.
fn roof() -> Vec<Generator> {
    const STRIPS: usize = 7;
    let wide = 1.82 / STRIPS as f32;
    let mut parts = Vec::new();
    for i in 0..STRIPS {
        let x = -0.91 + wide * (i as f32 + 0.5);
        // Every second strip lies a hair over its neighbours.
        let (coat, over) = if i % 2 == 0 {
            (Coat::Red, 0.006)
        } else {
            (Coat::Cream, 0.0)
        };
        for pair in BARREL.windows(2) {
            let [[za, ya], [zb, yb]] = [pair[0], pair[1]];
            let long = (zb - za).hypot(yb - ya) + 0.02;
            let at = [x, (ya + yb) / 2.0 + over, (za + zb) / 2.0];
            let turn = quat_x((ya - yb).atan2(zb - za));
            parts.push(tipped(slab([wide + 0.006, 0.03, long], at, coat), turn));
        }
        parts.push(slab(
            [wide * 0.94, 0.15, 0.022],
            [x, 2.13 + over, -0.805],
            coat,
        ));
    }
    parts
}

/// Pots, bowls and bottles between the counter and the back wall; behind the
/// wall its cooler, its flue and the gas.
fn kitchen() -> Vec<Generator> {
    let mut parts = vec![
        firm(slab([1.38, 0.94, 0.26], [0.0, 0.66, 0.42], Coat::Zinc)),
        slab([1.42, 0.05, 0.32], [0.0, 1.15, 0.41], Coat::Iron),
        slab([1.40, 1.02, 0.05], [0.0, 1.68, 0.555], Coat::Petrol),
        slab([1.30, 0.03, 0.16], [0.0, 1.66, 0.46], Coat::Wood),
        drum(0.15, 0.22, 16, [0.38, 1.285, 0.40], Coat::Chrome),
        drum(0.16, 0.025, 16, [0.38, 1.40, 0.40], Coat::Iron),
        drum(0.12, 0.14, 14, [0.02, 1.245, 0.40], Coat::Red),
        drum(0.045, 0.62, 10, [-0.52, 2.44, 0.47], Coat::Zinc),
        drum(0.075, 0.05, 10, [-0.52, 2.79, 0.47], Coat::Iron),
        // the gas, and its hose
        drum(0.11, 0.46, 14, [0.52, 0.43, 0.50], Coat::Yellow),
        drum(0.05, 0.09, 10, [0.52, 0.70, 0.50], Coat::Iron),
    ];
    // Stacked bowls on the shelf, sauces on the counter.
    for (i, x) in [-0.50, -0.32, -0.14, 0.10].into_iter().enumerate() {
        for k in 0..3 - i % 2 {
            let y = 1.70 + 0.035 * k as f32;
            let coat = [Coat::Cream, Coat::Red][(i + k) % 2];
            parts.push(limb(
                &[[x, y, 0.45, 0.045], [x, y + 0.05, 0.45, 0.075]],
                [10, 2],
                coat,
            ));
        }
    }
    for (x, coat) in [(0.36, Coat::Red), (0.44, Coat::Yellow), (0.52, Coat::Mint)] {
        parts.push(drum(0.03, 0.15, 8, [x, 1.75, 0.45], coat));
    }
    parts.push(limb(
        &[[-0.34, 1.10, -0.16, 0.055], [-0.34, 1.18, -0.16, 0.095]],
        [12, 2],
        Coat::Cream,
    ));
    parts.push(drum(0.040, 0.12, 8, [0.60, 1.16, -0.10], Coat::Black));
    for (x, by) in [(0.585, 0.025), (0.60, -0.02), (0.615, 0.01)] {
        parts.push(bar(
            [x, 1.16, -0.10],
            [x + by, 1.33, -0.10],
            0.007,
            Coat::Wood,
        ));
    }
    // Ladles under the roof.
    for (x, long) in [(-0.10, 0.30), (0.02, 0.36), (0.13, 0.28)] {
        parts.push(bar(
            [x, 2.24, 0.50],
            [x, 2.24 - long, 0.50],
            0.008,
            Coat::Chrome,
        ));
        parts.push(drum(0.035, 0.03, 8, [x, 2.24 - long, 0.50], Coat::Chrome));
    }
    // The back: a cooler turned to the alley.
    let mut turned_round = cooler([0.0, 0.0, 0.0], Coat::Zinc);
    turned_round = carried(turned_round, [0.30, 1.86, 0.70], quat_y(PI), 0.72);
    parts.extend(turned_round);
    parts
}
