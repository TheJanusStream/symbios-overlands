//! Farm junk - a Rural/Farmland *poor* prop (#972). Cast-off things that
//! have found a second use: marigolds and a pumpkin vine in the tin bath, a
//! hen on her nest in half a barrel, a cartwheel for the beans to climb; and
//! the plough that broke the first field, rusting where it stopped.

use crate::catalogue::items::solarpunk::plants::{Garden, Plant};
use crate::catalogue::items::util::{
    battered, bind, carried, cushion, cut_round, drum, firm, hoop, jitter, limb, nest, quat_mul,
    quat_x, quat_y, quat_z, slab, tipped,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::beasts::hen;
use super::carpentry::{rod, rods};
use super::coats::Coat;
use super::yard::{cartwheel, churn};

pub struct FarmJunk;

impl CatalogueEntry for FarmJunk {
    fn slug(&self) -> &'static str {
        "farm_junk"
    }
    fn name(&self) -> &'static str {
        "Farm Junk"
    }
    fn description(&self) -> &'static str {
        "What the farm has given up: a plough, a wheel, a churn and a bath, and what grows and nests in them."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Prop
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::RuralFarmland]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::FARM_POOR
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 1.2,
            min_spawn_dist: 20.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// A walking plough on the origin, its nose to -X's other side: a beam, two
/// handles, the share and its mouldboard.
fn plough() -> Vec<Generator> {
    let mut parts = vec![
        limb(
            &[
                [0.95, 0.42, 0.0, 0.040],
                [0.55, 0.56, 0.0, 0.050],
                [0.10, 0.50, 0.0, 0.055],
                [-0.10, 0.22, 0.0, 0.050],
            ],
            [8, 2],
            Coat::Grey,
        ),
        // The mouldboard, that turned the sod.
        limb(
            &[
                [0.34, 0.03, 0.02, 0.020],
                [0.18, 0.13, -0.02, 0.095],
                [0.0, 0.20, -0.08, 0.120],
                [-0.20, 0.27, -0.17, 0.090],
                [-0.32, 0.32, -0.23, 0.015],
            ],
            [8, 2],
            Coat::Rust,
        ),
    ];
    for e in [-1.0f32, 1.0] {
        parts.push(limb(
            &[
                [0.06, 0.34, e * 0.03, 0.030],
                [-0.40, 0.66, e * 0.16, 0.028],
                [-0.78, 0.86, e * 0.24, 0.026],
                [-0.95, 0.86, e * 0.25, 0.028],
            ],
            [8, 2],
            Coat::Grey,
        ));
    }
    parts.extend(bind(vec![
        rod(
            [-0.36, 0.62, -0.17],
            [-0.36, 0.62, 0.17],
            [0.018; 2],
            Coat::Rust,
        ),
        rod([0.92, 0.42, 0.0], [0.92, 0.16, 0.0], [0.020; 2], Coat::Rust),
        rod(
            [0.60, 0.55, 0.0],
            [0.52, 0.06, 0.0],
            [0.026, 0.012],
            Coat::Rust,
        ),
        slab([0.44, 0.07, 0.05], [0.08, 0.055, 0.045], Coat::Rust),
        rod([0.94, 0.40, 0.0], [1.06, 0.38, 0.0], [0.035; 2], Coat::Rust),
    ]));
    let mut nose = hoop([0.14, 0.022], [6, 16], [0.92, 0.14, 0.0], Coat::Rust);
    nose.transform.rotation = quat_x(std::f32::consts::FRAC_PI_2);
    parts.push(nose);
    parts
}

fn build_tree() -> Generator {
    // The tin bath, dented, planted full.
    let mut root = firm(battered(
        [1.12, 0.42, 0.54],
        [0.0; 3],
        [-0.16, -0.20],
        0.12,
        Coat::Zinc,
    ));
    root.transform.translation.0[0] = 0.10;
    root.transform.translation.0[2] = -0.12;
    let mut parts = vec![cushion(
        [0.56, 0.05, 0.27],
        [0.8, 0.5],
        [6, 16],
        [0.10, 0.405, -0.12],
        Coat::Earth,
    )];
    let mut small = Vec::new();
    for [a, b] in [
        [[-0.55, -0.44], [0.75, -0.44]],
        [[-0.55, 0.20], [0.75, 0.20]],
        [[-0.55, -0.44], [-0.55, 0.20]],
        [[0.75, -0.44], [0.75, 0.20]],
    ] {
        small.push(rod(
            [a[0], 0.425, a[1]],
            [b[0], 0.425, b[1]],
            [0.026; 2],
            Coat::Zinc,
        ));
    }
    for i in 0..5 {
        small.push(tipped(
            slab(
                [0.16 + 0.03 * jitter(i, 1), 0.10, 0.012],
                [-0.36 + 0.24 * i as f32, 0.12 + 0.05 * jitter(i, 2), -0.345],
                Coat::Rust,
            ),
            quat_z(0.4 * jitter(i, 3)),
        ));
    }
    // A wheel without its cart against the bath, half in the ground.
    parts.extend(carried(
        cartwheel(0.62, 10, [Coat::Grey, Coat::Rust]),
        [0.78, 0.46, 0.42],
        quat_mul(quat_y(0.35), quat_x(-0.20)),
        1.0,
    ));
    // Half a barrel on its side and the hen that lives in it.
    let staves = Coat::OnEnd(super::coats::GREY, 0.09);
    let barrel = vec![
        cut_round(
            &[
                (0.0, 0.02),
                (0.24, 0.02),
                (0.27, 0.0),
                (0.315, 0.28),
                (0.30, 0.56),
                (0.275, 0.56),
                (0.285, 0.28),
                (0.245, 0.05),
                (0.0, 0.05),
            ],
            16,
            [0.0; 3],
            staves,
        ),
        drum(0.306, 0.045, 16, [0.0, 0.13, 0.0], Coat::Rust),
        drum(0.322, 0.045, 16, [0.0, 0.40, 0.0], Coat::Rust),
    ];
    // Its mouth to the front.
    let mut lying = carried(
        barrel,
        [-0.98, 0.30, 0.30],
        quat_mul(quat_y(0.42), quat_x(-std::f32::consts::FRAC_PI_2)),
        1.0,
    );
    // Rings, not lids, over an open mouth.
    lying.truncate(1);
    parts.extend(lying);
    parts.push(cushion(
        [0.25, 0.09, 0.25],
        [0.9; 2],
        [6, 14],
        [-1.05, 0.10, 0.12],
        Coat::Hay,
    ));
    parts.extend(carried(hen(false), [-1.03, 0.02, 0.02], quat_y(0.42), 0.95));
    // The churn has rusted through; the tyre keeps the daisies in.
    let mut old = carried(
        churn(Coat::Indigo, Coat::Milk),
        [1.02, 0.09, -0.42],
        quat_mul(quat_y(-0.6), quat_z(1.42)),
        0.92,
    );
    parts.append(&mut old);
    parts.push(hoop(
        [0.27, 0.105],
        [8, 20],
        [-0.52, 0.095, -0.62],
        Coat::Rubber,
    ));
    parts.push(cushion(
        [0.24, 0.07, 0.24],
        [0.9; 2],
        [6, 12],
        [-0.52, 0.09, -0.62],
        Coat::Earth,
    ));
    parts.extend(carried(plough(), [-0.10, 0.0, 0.78], quat_y(0.12), 1.0));
    small.extend(rods(
        &[
            [-1.32, 0.02, -0.40, 0.012],
            [-1.10, 0.03, -0.52, 0.012],
            [-1.18, 0.02, -0.72, 0.012],
        ],
        Coat::Rust,
    ));
    parts.extend(bind(small));
    let bed = Garden::new(0x1A2B)
        .with(Plant::Nasturtium(5.0), [-0.32, 0.42, -0.30], 10.0)
        .with(Plant::Nasturtium(4.0), [0.45, 0.42, -0.30], -30.0)
        .with(Plant::Lavender(0.62), [0.10, 0.42, -0.10], 0.0)
        .with(Plant::Sunflower(1.05), [-0.12, 0.42, 0.02], 12.0)
        .with(Plant::Sunflower(0.80), [0.40, 0.42, 0.0], -20.0)
        .with(Plant::Gourd(0.32), [0.42, 0.0, -0.66], 0.0)
        .with(Plant::Tuft(0.62), [-0.58, 0.14, -0.62], 0.0)
        .with(Plant::Tuft(0.55), [-0.44, 0.14, -0.56], 90.0)
        .with(Plant::Tuft(0.60), [1.28, 0.0, 0.30], 90.0)
        .with(Plant::Tuft(0.55), [0.50, 0.0, 0.86], 30.0)
        .with(Plant::Tuft(0.50), [-1.36, 0.0, 0.40], 60.0)
        .with(Plant::Tuft(0.55), [0.02, 0.0, 0.50], 60.0);
    parts.push(bed.grown());
    nest(root, bind(parts))
}
