//! Cargo crates - a Space-Outpost prop. Freight for people, not for
//! machines: rounded boxes in the colony's white and orange, each with the
//! picture of what is in it. One stands open and is full of oranges, one
//! carries a tray of seedlings that want the sun.

use crate::catalogue::items::util::{
    bind, cushion, firm, hoop, id_quat, jitter, limb, nest, plus, quat_x, quat_y, slab, tipped,
    turned,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::coats::Coat;
use super::garden::Garden;
use super::pictures::Picture;

pub struct CargoCrate;

impl CatalogueEntry for CargoCrate {
    fn slug(&self) -> &'static str {
        "cargo_crate"
    }
    fn name(&self) -> &'static str {
        "Cargo Crate"
    }
    fn description(&self) -> &'static str {
        "Rounded freight boxes with painted pictures on them, one full of oranges, one a tray of seedlings."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Prop
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::SpaceOutpost]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::OUTPOST_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 1.2,
            min_spawn_dist: 18.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// A closed box of `size` on `sole`, turned by `turn` round the upright: a
/// rounded skin, a raised rib round each end, straps, two skids, a handle.
fn case(sole: [f32; 3], size: [f32; 3], turn: f32, [skin, rib]: [Coat; 2]) -> Vec<Generator> {
    let [w, h, d] = size;
    let way = quat_y(turn);
    let on = |v: [f32; 3]| plus(sole, turned(way, v));
    let lift = 0.09;
    let body = h - lift;
    let mid = lift + body / 2.0;
    let put = |part: Generator| tipped(part, way);
    let mut parts = vec![put(firm(cushion(
        [w / 2.0, body / 2.0, d / 2.0],
        [0.22; 2],
        [12, 28],
        on([0.0, mid, 0.0]),
        skin,
    )))];
    for e in [-1.0, 1.0] {
        // The ribs that take the knocks.
        parts.push(put(cushion(
            [0.055, body / 2.0 + 0.022, d / 2.0 + 0.022],
            [0.22; 2],
            [10, 24],
            on([e * (w / 2.0 - 0.13), mid, 0.0]),
            rib,
        )));
        parts.push(put(firm(slab(
            [w - 0.20, lift + 0.05, 0.12],
            on([0.0, (lift + 0.05) / 2.0, e * (d / 2.0 - 0.16)]),
            Coat::Navy,
        ))));
        let grip = [
            [e * (w / 2.0 - 0.01), mid + 0.02, -0.13],
            [e * (w / 2.0 + 0.055), mid + 0.02, -0.10],
            [e * (w / 2.0 + 0.055), mid + 0.02, 0.10],
            [e * (w / 2.0 - 0.01), mid + 0.02, 0.13],
        ]
        .map(|v| {
            let [x, y, z] = on(v);
            [x, y, z, 0.018]
        });
        parts.push(limb(&grip, [6, 3], Coat::Silver));
    }
    // The lid's seam, and two latches over it.
    parts.push(put(slab(
        [w - 0.36, 0.022, d + 0.012],
        on([0.0, lift + 0.74 * body, 0.0]),
        Coat::Navy,
    )));
    for e in [-1.0, 1.0] {
        for (f, x) in [(-1.0, 0.24), (1.0, 0.25)] {
            parts.push(put(slab(
                [0.075, 0.13, 0.030],
                on([e * x * w, lift + 0.74 * body, f * (d / 2.0 + 0.010)]),
                Coat::Gold,
            )));
        }
    }
    parts
}

/// The open box of oranges on its own lid.
fn oranges(sole: [f32; 3], turn: f32) -> Vec<Generator> {
    const W: f32 = 0.72;
    const D: f32 = 0.54;
    const H: f32 = 0.34;
    let way = quat_y(turn);
    let on = |v: [f32; 3]| plus(sole, turned(way, v));
    let put = |size: [f32; 3], at: [f32; 3], coat: Coat| tipped(slab(size, on(at), coat), way);
    let mut parts = vec![firm(put(
        [W, H - 0.10, D],
        [0.0, (H - 0.10) / 2.0, 0.0],
        Coat::Shade,
    ))];
    for e in [-1.0, 1.0] {
        for (i, up) in [0.06, 0.18, 0.30].into_iter().enumerate() {
            let more = 0.002 * i as f32;
            parts.push(put(
                [W + 0.06 + more, 0.095, 0.028],
                [0.0, up, e * (D / 2.0 + 0.014)],
                Coat::White,
            ));
            parts.push(put(
                [0.028, 0.092, D + 0.002 + more],
                [e * (W / 2.0 + 0.014), up, 0.0],
                Coat::White,
            ));
        }
        for f in [-1.0, 1.0] {
            parts.push(put(
                [0.055, H + 0.045, 0.055],
                [
                    e * (W / 2.0 - 0.02),
                    (H + 0.045) / 2.0,
                    f * (D / 2.0 - 0.02),
                ],
                Coat::Orange,
            ));
        }
    }
    let mut heap = Garden::new(5);
    const R: f32 = 0.066;
    let mut n = 0;
    for (layer, [nx, nz]) in [[5, 4], [4, 3], [2, 2]].into_iter().enumerate() {
        for i in 0..nx {
            for k in 0..nz {
                let along = |i: usize, n: usize, salt: usize| {
                    (i as f32 - (n as f32 - 1.0) / 2.0) * 2.02 * R + 0.012 * jitter(n * 7 + i, salt)
                };
                let up = H - 0.055 + 1.45 * R * layer as f32 + 0.010 * jitter(n, 3);
                heap.fruit(
                    on([along(i, nx, 1 + k), up, along(k, nz, 9 + i)]),
                    R * (1.0 + 0.07 * jitter(n, 4)),
                    if n % 6 == 4 { Coat::Amber } else { Coat::Fruit },
                );
                n += 1;
            }
        }
    }
    heap.rosette(on([0.20, H + 0.06, -0.12]), 0.17, [Coat::Leaf, Coat::Fresh]);
    heap.rosette(on([-0.17, H + 0.09, 0.05]), 0.15, [Coat::Fresh, Coat::Leaf]);
    parts.extend(heap.grown());
    parts.push(Picture::Orange.at(on([0.0, 0.18, -D / 2.0 - 0.031]), way, 0.29));
    parts
}

/// The tray of seedlings under its hoops.
fn seedlings(sole: [f32; 3], turn: f32) -> Vec<Generator> {
    let way = quat_y(turn);
    let on = |v: [f32; 3]| plus(sole, turned(way, v));
    let mut parts = vec![
        firm(tipped(
            slab([0.70, 0.13, 0.50], on([0.0, 0.055, 0.0]), Coat::Clay),
            way,
        )),
        tipped(
            slab([0.63, 0.03, 0.43], on([0.0, 0.118, 0.0]), Coat::Earth),
            way,
        ),
    ];
    let mut bed = Garden::new(21);
    for i in 0..4 {
        for k in 0..3 {
            let at = [-0.235 + 0.157 * i as f32, 0.125, -0.145 + 0.145 * k as f32];
            let coats = if (i + k) % 3 == 0 {
                [Coat::Fresh, Coat::Fresh]
            } else {
                [Coat::Leaf, Coat::Fresh]
            };
            bed.rosette(on(at), 0.15 + 0.03 * jitter(i * 3 + k, 2), coats);
        }
    }
    parts.extend(bed.grown());
    parts
}

fn build_tree() -> Generator {
    let mut big = case(
        [-0.28, 0.0, 0.06],
        [1.42, 0.98, 1.02],
        0.0,
        [Coat::Shell, Coat::Orange],
    );
    let root = big.remove(0);
    let mut parts = big;
    parts.extend(Picture::Planet.plate([-0.28, 0.47, -0.445], id_quat(), 0.52, Coat::Navy));
    parts.extend(Picture::Rocket.plate(
        [-0.28, 0.47, 0.565],
        quat_y(std::f32::consts::PI),
        0.52,
        Coat::Sky,
    ));
    parts.extend(case(
        [0.94, 0.0, -0.10],
        [0.78, 0.74, 0.86],
        -0.12,
        [Coat::Orange, Coat::White],
    ));
    parts.extend(Picture::Leaf.plate(
        [0.94 - 0.427 * 0.12, 0.40, -0.10 - 0.420],
        quat_y(-0.12),
        0.40,
        Coat::White,
    ));
    parts.extend(oranges([-0.42, 0.965, 0.02], 0.16));
    parts.extend(seedlings([0.94, 0.735, -0.10], -0.06));
    // A coil of rope hung over the corner.
    for (r, x, z) in [(0.15, 0.16, 0.18), (0.165, 0.175, 0.19)] {
        parts.push(tipped(
            hoop(
                [r, 0.020],
                [6, 20],
                [x, 1.0 + 0.4 * (r - 0.15), z],
                Coat::Amber,
            ),
            // One lies on the edge of the other.
            quat_x(6.0 * (r - 0.15)),
        ));
    }
    nest(root, bind(parts))
}
