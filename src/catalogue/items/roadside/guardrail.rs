//! Guardrail - a Roadside prop. A length of folded steel rail on timber
//! posts with red reflectors, dust and an agave in its lee, and the
//! roadrunner that uses it as a lookout. The road is on its front (-Z).

use crate::catalogue::items::util::{bind, drum, firm, id_quat, nest, planted, quat_x, slab, worn};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::coats::Coat;
use super::signs::Pen;
use super::{desert, figures};

pub struct Guardrail;

impl CatalogueEntry for Guardrail {
    fn slug(&self) -> &'static str {
        "guardrail"
    }
    fn name(&self) -> &'static str {
        "Guardrail"
    }
    fn description(&self) -> &'static str {
        "Folded steel rail on timber posts with red reflectors, an agave at its foot, a roadrunner on top."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Prop
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Roadside]
    }
    fn prosperity_band(&self) -> ProsperityBand {
        super::ROADSIDE_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 2.2,
            min_spawn_dist: 20.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The rail's half length, and the height of its middle.
const HALF: f32 = 2.12;
const MIDDLE: f32 = 0.62;
/// The steel of the valley between its folds.
const SHADE: Coat = Coat::Paint([0.30, 0.32, 0.35]);

fn build_tree() -> Generator {
    let post = |x: f32, high: f32| {
        firm(worn(
            [0.17, high, 0.19],
            0.02,
            [x, high / 2.0, 0.10],
            Coat::Wood,
        ))
    };
    let mut parts = vec![
        post(-1.62, 0.86),
        post(1.62, 0.885),
        // What a visitor walks into: the web behind the folds.
        firm(slab(
            [2.0 * HALF, 0.10, 0.030],
            [0.0, MIDDLE, -0.045],
            SHADE,
        )),
        rail(),
        fittings(),
    ];
    for x in [HALF + 0.02, -HALF - 0.02] {
        // The ends curl back on themselves.
        parts.push(drum(0.085, 0.325, 14, [x, MIDDLE, -0.045], Coat::Cherry));
    }
    parts.push(desert::drift([1.35, 0.13, 0.34], [-0.55, 0.0, 0.16], 0.05));
    parts.push(desert::drift([0.75, 0.10, 0.28], [1.35, 0.0, -0.02], -0.15));
    parts.push(planted(desert::agave(0.42), [0.80, 0.03, 0.30], id_quat()));
    parts.extend(desert::set_down(desert::tuft(0.36, 3), [-1.05, 0.05, 0.28]));
    parts.extend(figures::roadrunner([0.02, 0.872, 0.10], 0.35, false));
    nest(post(0.0, 0.872), bind(parts))
}

/// The folded sheet: two ridges toward the road, a valley between them.
fn rail() -> Generator {
    // From lip to lip: height over the middle, and how far out.
    const FOLDS: [[f32; 2]; 8] = [
        [0.155, -0.050],
        [0.125, -0.115],
        [0.070, -0.120],
        [0.028, -0.052],
        [-0.028, -0.052],
        [-0.070, -0.120],
        [-0.125, -0.115],
        [-0.155, -0.050],
    ];
    let mut pen = Pen::new();
    for (i, pair) in FOLDS.windows(2).enumerate() {
        let [[y0, z0], [y1, z1]] = [pair[0], pair[1]];
        let long = (y1 - y0).hypot(z1 - z0) + 0.006;
        let turn = quat_x((z1 - z0).atan2(y1 - y0));
        let at = [0.0, MIDDLE + (y0 + y1) / 2.0, (z0 + z1) / 2.0];
        let wide = 2.0 * HALF - 0.004 * (i % 2) as f32;
        let coat = if (2..5).contains(&i) {
            SHADE
        } else {
            Coat::Steel
        };
        pen.block_turned(coat, [wide, long, 0.012], at, turn);
    }
    pen.here()
}

/// Blocks, bolts and reflectors, and the painted heads of the posts.
fn fittings() -> Generator {
    let mut pen = Pen::new();
    for (i, x) in [-1.62_f32, 0.0, 1.62].into_iter().enumerate() {
        let top = [0.86, 0.872, 0.885][i];
        pen.block(Coat::Board, [0.13, 0.30, 0.055], [x, MIDDLE, -0.012]);
        pen.block(Coat::Cream, [0.178, 0.10, 0.198], [x, top - 0.13, 0.10]);
        pen.coin(Coat::Iron, [0.022, 0.02], [x, MIDDLE, -0.066]);
        // One reflector to the road, one to whoever comes from behind.
        pen.coin(Coat::Chrome, [0.052, 0.014], [x, top - 0.075, -0.002]);
        pen.coin(Coat::Ruby, [0.040, 0.022], [x, top - 0.075, -0.004]);
        pen.coin(Coat::Ruby, [0.036, 0.016], [x, top - 0.13, 0.202]);
    }
    pen.here()
}
