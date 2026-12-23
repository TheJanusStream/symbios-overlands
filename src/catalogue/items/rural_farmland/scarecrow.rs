//! Scarecrow - a Rural/Farmland prop, and a character (#972). A sack for a
//! head with two odd buttons and a carrot, a patched red coat, straw at every
//! cuff, a sunflower in his hat band. He scares nobody: a crow sits on his
//! arm. The tails of his scarf move in the wind.

use crate::catalogue::items::solarpunk::plants::{Garden, Plant};
use crate::catalogue::items::util::{
    bind, carried, cushion, cut_round, drum, firm, hoop, id_quat, limb, nest, quat_mul, quat_x,
    quat_z, slab, tipped, turning, turns, windblown,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::beasts::{crow, feather};
use super::carpentry::rod;
use super::coats::Coat;
use super::fx;
use super::quilts::{Block, Figure};

pub struct Scarecrow;

impl CatalogueEntry for Scarecrow {
    fn slug(&self) -> &'static str {
        "scarecrow"
    }
    fn name(&self) -> &'static str {
        "Scarecrow"
    }
    fn description(&self) -> &'static str {
        "Straw-stuffed fellow in a patched red coat and a feathered hat, on good terms with the crow."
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
            clearance: 1.0,
            min_spawn_dist: 20.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// Straw that sticks out of a cuff at `at`, along `out`.
fn stuffing(at: [f32; 3], out: [f32; 3], salt: usize) -> Vec<Generator> {
    (0..7)
        .map(|i| {
            let spread = |k: usize| 0.45 * crate::catalogue::items::util::jitter(i, salt + k);
            let long = 0.15 + 0.03 * crate::catalogue::items::util::jitter(i, salt + 7);
            let tip = [0, 1, 2].map(|k| at[k] + (out[k] + spread(k)) * long);
            rod(at, tip, [0.020, 0.010], Coat::Straw)
        })
        .collect()
}

fn build_tree() -> Generator {
    let mound = firm(cushion(
        [0.78, 0.16, 0.66],
        [1.0; 2],
        [8, 18],
        [0.0, 0.0, 0.0],
        Coat::Earth,
    ));
    let mut small = vec![
        rod(
            [0.0, 0.0, 0.06],
            [0.0, 1.62, 0.06],
            [0.050, 0.040],
            Coat::Grey,
        ),
        rod(
            [0.95, 1.40, 0.05],
            [-0.95, 1.50, 0.05],
            [0.036, 0.032],
            Coat::Grey,
        ),
    ];
    let mut parts = Vec::new();
    // His trousers, one leg longer than the other, a patch on each.
    for (e, hem) in [(-1.0f32, 0.30), (1.0, 0.24)] {
        parts.push(limb(
            &[
                [e * 0.10, 0.94, 0.0, 0.135],
                [e * 0.145, 0.62, -0.01, 0.112],
                [e * 0.165, hem, 0.0, 0.125],
            ],
            [12, 2],
            Coat::BlueCloth,
        ));
        small.extend(stuffing(
            [e * 0.165, hem + 0.02, 0.0],
            [0.1 * e, -1.0, -0.1],
            11,
        ));
    }
    small.push(tipped(
        slab([0.13, 0.14, 0.03], [-0.150, 0.62, -0.112], Coat::Gold),
        quat_z(0.16),
    ));
    small.push(tipped(
        slab([0.12, 0.12, 0.03], [0.150, 0.52, -0.112], Coat::RedCloth),
        quat_z(-0.22),
    ));
    // His coat, its skirts flared; a belt of rope.
    parts.push(limb(
        &[
            [0.0, 0.76, 0.0, 0.285],
            [0.0, 0.88, 0.0, 0.245],
            [0.0, 1.05, 0.0, 0.215],
            [0.0, 1.28, 0.0, 0.225],
            [0.0, 1.44, 0.0, 0.175],
            [0.0, 1.54, 0.0, 0.085],
        ],
        [16, 2],
        Coat::RedCloth,
    ));
    parts.push(hoop(
        [0.232, 0.022],
        [6, 20],
        [0.0, 0.95, 0.0],
        Coat::Burlap,
    ));
    small.push(rod(
        [-0.05, 0.95, -0.235],
        [-0.08, 0.76, -0.285],
        [0.020, 0.016],
        Coat::Burlap,
    ));
    for (y, z) in [(1.06, -0.222), (1.19, -0.228), (1.32, -0.222)] {
        small.push(rod(
            [0.0, y, z + 0.02],
            [0.0, y, z - 0.012],
            [0.026; 2],
            Coat::Gold,
        ));
    }
    // A quilt square mended into his coat, and a heart on the other side.
    let turn = quat_mul(crate::catalogue::items::util::quat_y(0.62), quat_z(0.10));
    let mut patch = vec![slab([0.20, 0.20, 0.02], [0.0; 3], Coat::Linen)];
    patch.extend(carried(
        Block::Pinwheel.sewn(0.09, [Coat::Indigo, Coat::Orange, Coat::Gold]),
        [0.0, 0.0, -0.010],
        id_quat(),
        1.0,
    ));
    small.extend(carried(patch, [-0.146, 1.20, -0.186], turn, 1.0));
    small.extend(carried(
        vec![Figure::Heart.cut([0.10, 0.10], [0.0; 3], Coat::Gold)],
        [0.125, 1.12, -0.198],
        crate::catalogue::items::util::quat_y(-0.55),
        1.0,
    ));
    // His sleeves along the cross bar, sagging, and what comes out of them.
    for (e, hand) in [(-1.0f32, 1.455), (1.0, 1.350)] {
        parts.push(limb(
            &[
                [e * 0.12, 1.42, 0.01, 0.115],
                [e * 0.36, 1.415, 0.02, 0.100],
                [e * 0.60, hand - 0.035, 0.04, 0.095],
                [e * 0.78, hand, 0.05, 0.110],
            ],
            [12, 2],
            Coat::RedCloth,
        ));
        small.extend(stuffing([e * 0.80, hand, 0.05], [e, -0.25, 0.0], 23));
    }
    // His head: a sack tied at the neck.
    parts.push(cushion(
        [0.168, 0.190, 0.160],
        [0.9; 2],
        [10, 16],
        [0.0, 1.735, -0.01],
        Coat::Burlap,
    ));
    parts.push(hoop(
        [0.105, 0.045],
        [8, 18],
        [0.0, 1.565, 0.0],
        Coat::GoldCloth,
    ));
    small.push(rod(
        [0.066, 1.775, -0.140],
        [0.070, 1.777, -0.172],
        [0.034; 2],
        Coat::Indigo,
    ));
    small.push(rod(
        [-0.066, 1.770, -0.140],
        [-0.070, 1.771, -0.172],
        [0.028; 2],
        Coat::Red,
    ));
    small.push(rod(
        [0.0, 1.725, -0.150],
        [0.015, 1.705, -0.290],
        [0.030, 0.010],
        Coat::Orange,
    ));
    // He smiles, in five stitches.
    for i in 0..5 {
        let t = i as f32 - 2.0;
        let [x, y] = [0.036 * t, 1.640 + 0.0085 * t * t];
        let z = -0.158 + 0.0045 * t * t;
        small.push(rod(
            [x, y - 0.017, z],
            [x + 0.004, y + 0.017, z - 0.006],
            [0.010; 2],
            Coat::Dark,
        ));
    }
    for (i, turn) in turns(12) {
        let [c, s] = [turn.cos(), turn.sin()];
        if s < -0.55 {
            continue;
        }
        let drop = 0.13 + 0.03 * crate::catalogue::items::util::jitter(i, 6);
        small.push(rod(
            [0.150 * c, 1.830, 0.145 * s],
            [0.205 * c, 1.830 - drop, 0.200 * s],
            [0.018, 0.010],
            Coat::Straw,
        ));
    }
    // The hat: a brim that has been rained on, a red band, a sunflower.
    let hat = vec![
        cut_round(
            &[
                (0.0, 0.0),
                (0.175, 0.005),
                (0.300, -0.035),
                (0.375, -0.060),
                (0.372, -0.040),
                (0.295, 0.0),
                (0.185, 0.030),
                (0.165, 0.150),
                (0.125, 0.215),
                (0.055, 0.225),
                (0.0, 0.205),
            ],
            18,
            [0.0; 3],
            Coat::Straw,
        ),
        drum(0.186, 0.055, 18, [0.0, 0.058, 0.0], Coat::Red),
        feather([-0.155, 0.05, -0.075], -0.42, Coat::Indigo),
        feather([-0.160, 0.05, -0.070], -0.66, Coat::Milk),
    ];
    parts.extend(carried(
        hat,
        [0.0, 1.865, 0.0],
        quat_mul(quat_x(-0.05), quat_z(0.11)),
        1.0,
    ));
    parts.extend(bind(small));
    // The scarf's two tails.
    for (x, long, z) in [(0.050, 0.40, -0.128), (0.120, 0.30, -0.134)] {
        let knot = [x, 1.545, z];
        let tail = |y: f32, high: f32, z: f32, coat: Coat| {
            slab(
                [0.055 + z, high, z],
                [knot[0], knot[1] - y, knot[2] - 0.012],
                coat,
            )
        };
        parts.push(turning(
            slab([0.085, 0.05, 0.05], knot, Coat::GoldCloth),
            [1.0, 0.0, 0.0],
            windblown(16.0),
            vec![
                tail(long / 2.0, long, 0.020, Coat::GoldCloth),
                tail(long - 0.055, 0.045, 0.026, Coat::Red),
            ],
        ));
    }
    parts.extend(crow([-0.64, 1.505, 0.045], 28.0));
    let bed = Garden::new(0x5CA2)
        .sides(8)
        .with(Plant::Gourd(0.36), [0.50, 0.03, -0.42], 30.0)
        .with(Plant::Gourd(0.27), [0.74, 0.0, -0.16], 200.0)
        .with(Plant::Gourd(0.30), [-0.50, 0.03, -0.44], 100.0)
        .leaning(Plant::Sunflower(0.42), [0.115, 1.73, -0.105], 15.0, 6.0)
        .with(Plant::Sunflower(1.35), [-0.56, 0.04, 0.34], 20.0)
        .with(Plant::Sunflower(1.05), [0.56, 0.04, 0.36], -25.0)
        .with(Plant::Wheat(0.55), [-0.72, 0.0, -0.08], 10.0)
        .with(Plant::Wheat(0.50), [0.12, 0.10, 0.42], 70.0)
        .with(Plant::Wheat(0.46), [-0.16, 0.10, -0.50], 0.0)
        .with(Plant::Tuft(0.45), [0.28, 0.08, -0.50], 0.0)
        .with(Plant::Tuft(0.50), [-0.30, 0.06, 0.52], 0.0);
    parts.push(bed.grown());
    let mut root = nest(mound, bind(parts));
    // Signature life: an evening of crickets round him.
    root.audio = fx::crickets();
    root
}
