//! Rail fence - a Rural/Farmland prop (#972). Three split chestnut rails
//! pushed through hewn posts, one bay of a run that goes round a whole
//! paddock: the bays meet end to end, half a span past their outer posts. On
//! the middle post somebody has set a bird house, a red barn a hand high.

use crate::catalogue::items::solarpunk::plants::{Garden, Plant};
use crate::catalogue::items::util::{
    bind, carried, firm, jitter, nest, quat_y, quat_z, slab, tipped,
};
use crate::catalogue::{CatalogueEntry, Footprint, Lining, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::carpentry::{brace, rod};
use super::coats::Coat;
use super::quilts::{Figure, cutout};
use super::yard::{hewn_post, split_rail};

pub struct RailFence;

impl CatalogueEntry for RailFence {
    fn slug(&self) -> &'static str {
        "rail_fence"
    }
    fn name(&self) -> &'static str {
        "Rail Fence"
    }
    fn description(&self) -> &'static str {
        "Split chestnut rails through hewn posts, a bird house like a small red barn on the middle one."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Prop
    }
    fn lines_paths(&self) -> Option<Lining> {
        // The rails' span.
        Some(Lining::Run { length: SPAN })
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::RuralFarmland]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::FARM_BAND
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

/// The rails' span, and how far apart the posts stand.
const SPAN: f32 = 4.5;
const BAY: f32 = SPAN / 3.0;

/// The bird house on the origin: a barn a hand high, a hole under its gable,
/// a perch, a heart.
fn bird_house() -> Vec<Generator> {
    let gable = [
        [-0.13, 0.0],
        [0.13, 0.0],
        [0.13, 0.17],
        [0.085, 0.27],
        [0.0, 0.33],
        [-0.085, 0.27],
        [-0.13, 0.17],
    ];
    let mut parts = vec![
        slab([0.36, 0.035, 0.36], [0.0, 0.015, 0.0], Coat::Milk),
        slab([0.255, 0.19, 0.245], [0.0, 0.10, 0.0], Coat::Red),
        slab([0.170, 0.12, 0.240], [0.0, 0.20, 0.0], Coat::Red),
        cutout(&gable, [0.0, 0.01, -0.130], Coat::Red),
        cutout(&gable, [0.0, 0.01, 0.130], Coat::Red),
        rod(
            [0.0, 0.155, -0.12],
            [0.0, 0.155, -0.136],
            [0.036; 2],
            Coat::Dark,
        ),
        rod(
            [0.0, 0.085, -0.12],
            [0.0, 0.085, -0.205],
            [0.010; 2],
            Coat::Milk,
        ),
        Figure::Heart.cut([0.065, 0.065], [0.0, 0.215, -0.137], Coat::Milk),
    ];
    for e in [-1.0f32, 1.0] {
        for f in [-1.0, 1.0] {
            parts.push(slab(
                [0.022, 0.18, 0.022],
                [e * 0.128, 0.10, f * 0.124],
                Coat::Milk,
            ));
        }
        parts.push(tipped(
            slab([0.125, 0.022, 0.34], [e * 0.116, 0.235, 0.0], Coat::Indigo),
            quat_z(-e * 1.15),
        ));
        parts.push(tipped(
            slab([0.115, 0.024, 0.335], [e * 0.046, 0.319, 0.0], Coat::Indigo),
            quat_z(-e * 0.60),
        ));
    }
    parts
}

fn build_tree() -> Generator {
    let tall = 1.34;
    let mut middle = hewn_post([0.0, 0.0, 0.0], tall, 2);
    // The post that carries the rest stands plumb.
    let mut root = middle.remove(0);
    root.transform.rotation = crate::catalogue::items::util::id_quat();
    let mut parts = middle;
    for (i, e) in [(1, -1.0f32), (3, 1.0)] {
        parts.extend(hewn_post([e * BAY, 0.0, 0.0], tall - 0.04, i));
    }
    for (row, y) in [0.36, 0.72, 1.08].into_iter().enumerate() {
        // Where the next bay's rails meet these, they lie at one height.
        let at = |k: usize| {
            let sag = if k == 0 || k == 4 {
                0.0
            } else {
                0.035 * jitter(k, row)
            };
            let x = [-SPAN / 2.0, -BAY - 0.10, 0.10, BAY + 0.10, SPAN / 2.0][k];
            [x, y + sag, 0.0]
        };
        for k in 0..4 {
            // Rails lap in the posts, one over the other.
            let lap = if k % 2 == 0 { 0.035 } else { -0.035 };
            let [mut a, mut b] = [at(k), at(k + 1)];
            let past = 0.09;
            if k > 0 {
                a[0] -= past + 0.10;
            }
            if k < 3 {
                b[0] += past - 0.05;
            }
            a[2] += if k == 0 { 0.0 } else { lap };
            b[2] += if k == 3 { 0.0 } else { lap };
            parts.push(firm(split_rail(a, b, row * 5 + k)));
        }
    }
    parts.extend(carried(
        bird_house(),
        [0.0, tall - 0.02, 0.0],
        quat_y(0.10),
        1.0,
    ));
    // A rail that has come down leans where it fell.
    parts.push(brace(
        [-2.05, 0.05, -0.16],
        [-0.35, 0.62, -0.13],
        [0.085, 0.07],
        Coat::Grey,
    ));
    let mut whole = bind(parts);
    let bed = Garden::new(0xFE4C).all([
        (Plant::Tuft(0.62), [-1.62, 0.0, -0.14], 0.0),
        (Plant::Tuft(0.52), [-0.18, 0.0, -0.16], 40.0),
        (Plant::Tuft(0.58), [0.24, 0.0, 0.14], 80.0),
        (Plant::Tuft(0.60), [1.40, 0.0, -0.15], 120.0),
        (Plant::Tuft(0.50), [1.70, 0.0, 0.12], 10.0),
        (Plant::Tuft(0.48), [-0.95, 0.0, 0.10], 200.0),
        (Plant::Wheat(0.72), [0.80, 0.0, 0.10], 0.0),
        (Plant::Sunflower(1.75), [1.24, 0.0, 0.24], 8.0),
        (Plant::Sunflower(1.45), [1.78, 0.0, 0.26], -14.0),
        (Plant::Hollyhock(1.30), [-0.42, 0.0, 0.26], 0.0),
        (Plant::Lavender(0.80), [0.36, 0.0, -0.22], 0.0),
        (Plant::Lavender(0.70), [-0.34, 0.0, -0.24], 50.0),
        (Plant::Gourd(0.30), [1.34, 0.0, -0.24], 30.0),
        (Plant::Gourd(0.22), [1.60, 0.0, -0.30], 90.0),
        (Plant::Wheat(0.64), [-1.30, 0.0, 0.14], 50.0),
    ]);
    whole.push(bed.grown());
    nest(root, bind(whole))
}
