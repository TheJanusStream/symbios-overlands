//! Hay bales - a Rural/Farmland prop (#972). Two round bales rolled up like
//! carpets beside a stack of square ones, where somebody has just had lunch:
//! a quilt over the edge, a basket of apples, a pitchfork, and the cat that
//! has the warm spot now.

use crate::catalogue::items::solarpunk::plants::{Garden, Plant};
use crate::catalogue::items::util::{bind, carried, id_quat, nest, plus, quat_y, slab, tipped};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::beasts::cat;
use super::coats::Coat;
use super::quilts::Block;
use super::yard::{bale, basket, heaped, pitchfork, round_bale};

pub struct HayBales;

impl CatalogueEntry for HayBales {
    fn slug(&self) -> &'static str {
        "hay_bales"
    }
    fn name(&self) -> &'static str {
        "Hay Bales"
    }
    fn description(&self) -> &'static str {
        "Two corded round bales and a stack of square ones, a quilt and a basket of apples left on it, a cat asleep."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Prop
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::RuralFarmland]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::FARM_BAND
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

/// A square bale's length, height and depth.
const SQUARE: [f32; 3] = [0.98, 0.46, 0.52];

fn build_tree() -> Generator {
    // The stack's own square bale stands plumb and carries the rest.
    let mut first = bale(SQUARE, [0.58, SQUARE[1] * 0.5, -0.30], 0.0);
    let root = first.remove(0);
    let mut parts = first;
    parts.extend(carried(
        round_bale(0.80, 1.35),
        [-1.05, -0.02, 0.0],
        quat_y(0.10),
        1.0,
    ));
    parts.extend(carried(
        round_bale(0.72, 1.25),
        [-2.45, -0.02, 0.42],
        quat_y(-0.42),
        1.0,
    ));
    let [_, high, deep] = SQUARE;
    let top = |layer: f32| high * (layer + 0.5) - 0.01 * layer;
    let stack = [
        ([1.60, top(0.0), -0.27], -3.0),
        ([0.62, top(0.0), 0.28], -2.0),
        ([1.63, top(0.0), 0.31], 1.0),
        ([1.10, top(1.0), -0.34], 3.0),
        ([1.18, top(1.0), 0.23], -4.0),
        ([1.02, top(2.0), 0.20], 6.0),
        ([2.52, top(0.0), -0.10], 72.0),
    ];
    for (at, yaw) in stack {
        parts.extend(bale(SQUARE, at, yaw));
    }
    // The quilt lies over the lower bale's edge, its square to the front.
    let edge = [1.10, high * 2.0 - 0.01, -0.34 - deep / 2.0];
    let mut quilt = vec![
        slab(
            [0.80, 0.030, 0.44],
            plus(edge, [0.02, 0.012, 0.205]),
            Coat::RedCloth,
        ),
        slab(
            [0.80, 0.70, 0.030],
            plus(edge, [0.02, -0.330, -0.032]),
            Coat::RedCloth,
        ),
        slab(
            [0.70, 0.60, 0.030],
            plus(edge, [0.02, -0.330, -0.038]),
            Coat::Linen,
        ),
        slab(
            [0.70, 0.030, 0.34],
            plus(edge, [0.02, 0.018, 0.205]),
            Coat::Linen,
        ),
    ];
    quilt.extend(carried(
        Block::EightStar.sewn(0.27, [Coat::Red, Coat::Indigo, Coat::Gold]),
        plus(edge, [0.02, -0.330, -0.054]),
        id_quat(),
        1.0,
    ));
    let fork = pitchfork([2.22, 0.02, -0.86], [1.96, 1.36, -0.46]);
    quilt.extend(fork);
    // Loose stalks where the bales were dragged.
    for i in 0..9 {
        let on = |salt: usize| crate::catalogue::items::util::jitter(i, salt);
        quilt.push(tipped(
            slab(
                [0.34, 0.016, 0.022],
                [0.3 + 2.0 * on(1), 0.012, -0.95 + 0.25 * on(2)],
                Coat::Straw,
            ),
            quat_y(1.5 * on(3)),
        ));
    }
    parts.extend(bind(quilt));
    let floor = high * 2.0 - 0.01;
    let fruit = [0.80, floor + 0.02, -0.30];
    parts.extend(carried(basket(0.17, 0.17, true), fruit, quat_y(0.5), 1.0));
    parts.extend(carried(
        cat(Coat::Ginger),
        [1.06, high * 3.0 - 0.03, 0.14],
        quat_y(0.35),
        1.0,
    ));
    let bed = heaped(
        Garden::new(0xBA1E).sides(8),
        plus(fruit, [0.0, 0.15, 0.0]),
        0.17,
        3,
    )
    .with(Plant::Apple(0.09), [1.34, floor + 0.03, -0.30], 0.0)
    .with(Plant::Gourd(0.34), [2.42, -0.01, -0.76], 40.0)
    .all([
        (Plant::Wheat(0.62), [-0.12, 0.0, 0.52], 20.0),
        (Plant::Wheat(0.55), [-1.80, 0.0, -0.52], 60.0),
        (Plant::Wheat(0.60), [-3.02, 0.0, -0.20], 0.0),
        (Plant::Tuft(0.50), [0.06, 0.0, -0.62], 0.0),
        (Plant::Tuft(0.45), [2.92, 0.0, 0.42], 40.0),
        (Plant::Tuft(0.45), [-0.40, 0.0, 0.86], 80.0),
    ]);
    parts.push(bed.grown());
    nest(root, bind(parts))
}
