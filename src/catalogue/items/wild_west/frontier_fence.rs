//! Frontier fence - a Wild West prop. A run of split rails gone silver,
//! slotted through four posts, no two alike. Whoever rode by left an old
//! boot upside down on one post and a longhorn's skull on another; a prickly
//! pear blooms at its foot, and a crow has seen it all.

use crate::catalogue::items::util::{
    bind, bind_walls, carried, firm, id_quat, jitter, nest, plus, quat_mul, quat_x, quat_y, quat_z,
    slab, tipped,
};
use crate::catalogue::{CatalogueEntry, Footprint, Lining, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::coats::Coat;
use super::desert::{crow, longhorn, prickly_pear, sandstone, stone, tuft};
use super::joinery::{lasso, rod, rods};

pub struct FrontierFence;

impl CatalogueEntry for FrontierFence {
    fn slug(&self) -> &'static str {
        "frontier_fence"
    }
    fn name(&self) -> &'static str {
        "Frontier Fence"
    }
    fn description(&self) -> &'static str {
        "Run of silvered split rails with an old boot on one post and a longhorn skull on another."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Prop
    }
    fn lines_paths(&self) -> Option<Lining> {
        // From the rails' far end to the end of the brace.
        Some(Lining::Run { length: 5.0 })
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::WildWest]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::FRONTIER_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 2.0,
            min_spawn_dist: 18.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The posts: where they stand on X and how tall they are.
const POSTS: [(f32, f32); 4] = [(-2.1, 1.42), (-0.7, 1.22), (0.7, 1.50), (2.1, 1.24)];

/// A hewn post, its head sawn aslant. The first carries the rest of the
/// fence, so it stands plumb.
fn post(i: usize) -> Vec<Generator> {
    let (x, tall) = POSTS[i];
    let lean = quat_z(if i == 0 { 0.0 } else { 0.02 * jitter(i, 3) });
    vec![
        firm(tipped(
            slab(
                [0.17, tall, 0.17],
                [x, tall / 2.0 - 0.02, 0.0],
                Coat::Silver,
            ),
            lean,
        )),
        tipped(
            slab([0.19, 0.03, 0.19], [x, tall - 0.015, 0.0], Coat::Raw),
            quat_mul(lean, quat_x(-0.06)),
        ),
    ]
}

/// Three split rails to a bay, thicker at one end, lapped at the posts.
fn rails() -> Vec<Generator> {
    let mut parts = Vec::new();
    for bay in 0..3 {
        let [a, b] = [POSTS[bay].0, POSTS[bay + 1].0];
        for (row, y) in [0.30, 0.64, 0.98].into_iter().enumerate() {
            let k = bay * 3 + row;
            let side = if (bay + row) % 2 == 0 { -0.115 } else { 0.115 };
            let slope = 0.022 * jitter(k, 8);
            let coat = if k % 4 == 1 { Coat::Raw } else { Coat::Silver };
            parts.push(firm(tipped(
                slab(
                    [b - a + 0.34, 0.12 + 0.02 * jitter(k, 4), 0.085],
                    [(a + b) / 2.0, y + 0.03 * jitter(k, 6), side],
                    coat,
                ),
                quat_mul(quat_z(slope), quat_x(0.25 * jitter(k, 9))),
            )));
        }
    }
    // The brace at the run's end.
    parts.push(tipped(
        slab([0.11, 1.18, 0.10], [2.38, 0.50, 0.0], Coat::Silver),
        quat_z(0.46),
    ));
    parts
}

/// A cowhand's boot upside down on the post at `at`, its toe to the front.
fn boot(at: [f32; 3]) -> Vec<Generator> {
    let on = |x: f32, y: f32, z: f32, thick: f32| {
        let [a, b, c] = plus(at, [x, y, z]);
        [a, b, c, thick]
    };
    let mut parts = rods(
        &[
            on(0.0, -0.20, 0.0, 0.125),
            on(0.0, 0.06, 0.0, 0.090),
            on(0.0, 0.13, -0.02, 0.086),
        ],
        Coat::Saddle,
    );
    parts.extend(rods(
        &[
            on(0.0, 0.115, 0.03, 0.082),
            on(0.0, 0.135, -0.13, 0.070),
            on(0.0, 0.160, -0.25, 0.038),
        ],
        Coat::Leather,
    ));
    // Its sole and heel to the sky, its stitching, two pull straps.
    parts.push(tipped(
        slab(
            [0.125, 0.018, 0.30],
            plus(at, [0.0, 0.205, -0.10]),
            Coat::Dark,
        ),
        quat_x(0.10),
    ));
    parts.push(slab(
        [0.105, 0.075, 0.085],
        plus(at, [0.0, 0.235, 0.045]),
        Coat::Dark,
    ));
    for (y, out) in [(-0.17, 0.126), (-0.05, 0.110)] {
        parts.push(rod(
            plus(at, [0.0, y, 0.0]),
            plus(at, [0.0, y + 0.018, 0.0]),
            [out + 0.004; 2],
            Coat::Mustard,
        ));
    }
    parts
}

fn build_tree() -> Generator {
    let mut walls = rails();
    for i in 1..4 {
        walls.extend(post(i));
    }
    let mut small = post(0);
    let root = small.remove(0);
    small.extend(boot([POSTS[0].0, POSTS[0].1 + 0.10, 0.0]));
    small.extend(carried(
        longhorn(0.78),
        [POSTS[2].0, POSTS[2].1 - 0.16, -0.13],
        quat_x(-0.10),
        1.0,
    ));
    small.extend(carried(
        lasso([0.0; 3], 0.17),
        [POSTS[3].0, 1.10, -0.09],
        id_quat(),
        1.0,
    ));
    for (x, z, salt) in [
        (-1.95, 0.16, 1),
        (-0.50, -0.14, 2),
        (1.02, 0.15, 5),
        (1.98, -0.18, 9),
    ] {
        small.extend(carried(tuft(0.30, salt), [x, 0.0, z], id_quat(), 1.0));
    }
    small.extend(crow([POSTS[1].0, POSTS[1].1 + 0.012, 0.0], 0.7));
    small.extend(carried(
        prickly_pear(0.78, Coat::Pink),
        [0.05, -0.02, -0.34],
        quat_y(0.2),
        1.0,
    ));
    small.extend(sandstone(
        [0.46, 0.22, 0.34],
        [0.52, -0.02, -0.40],
        0.5,
        false,
    ));
    small.push(stone(
        [0.22, 0.13, 0.18],
        [-0.36, 0.045, -0.46],
        0.4,
        Coat::PaleRock,
    ));
    let mut parts = bind(small);
    parts.extend(bind_walls(walls));
    nest(root, parts)
}
