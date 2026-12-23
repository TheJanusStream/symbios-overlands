//! Scrap canister - the poor Space-Outpost prop. Three tanks that came down
//! empty and scorched, and that somebody has put to use: the tall one wears
//! a funnel and gives rain water from a tap, the short one has been cut
//! open for flowers, the third lies on two stones and grows salad. A wheel
//! of tin on a stick turns over the flowers.

use std::f32::consts::{FRAC_PI_2, TAU};

use crate::catalogue::items::util::{
    bind, block, boss, cut_round, drum, firm, limb, nest, plus, quat_mul, quat_x, quat_y, quat_z,
    slab, steady, tipped, turned, turning, with_cut,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::coats::Coat;
use super::garden::Garden;
use super::pictures::Picture;
use super::shells::{Can, facing, rod};

pub struct ScrapCanister;

impl CatalogueEntry for ScrapCanister {
    fn slug(&self) -> &'static str {
        "scrap_canister"
    }
    fn name(&self) -> &'static str {
        "Scrap Canister"
    }
    fn description(&self) -> &'static str {
        "Three burnt-out tanks put to use: one catches rain for a tap and its bucket, two are cut open and planted."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Prop
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::SpaceOutpost]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::OUTPOST_POOR
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 1.0,
            min_spawn_dist: 18.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// A painted band round an upright tank: a ring of its own with a true round
/// edge, for a drum's few flats would dip into the skin.
fn band([x, z]: [f32; 2], r: f32, [y, high]: [f32; 2], coat: Coat) -> Generator {
    let [low, top] = [y - high / 2.0, y + high / 2.0];
    cut_round(
        &[(r - 0.05, low), (r, low), (r, top), (r - 0.05, top)],
        28,
        [x, 0.0, z],
        coat,
    )
}

/// The tall tank with its funnel, its tap and the bucket under it.
fn rain_tank([x, z]: [f32; 2]) -> Vec<Generator> {
    let tank = Can {
        r: 0.36,
        h: 1.42,
        foot: 0.12,
        shoulder: 0.26,
    };
    let mut parts = vec![firm(tank.at([x, 0.0, z], Coat::Scorched))];
    // What is left of its stripes, and the bands that hold it.
    parts.push(band([x, z], 0.374, [0.90, 0.13], Coat::Orange));
    parts.push(band([x, z], 0.375, [1.02, 0.045], Coat::Red));
    parts.push(band([x, z], 0.373, [0.20, 0.05], Coat::Rust));
    // The sun, by a child's hand, for those who come from behind.
    parts.extend(Picture::Sun.plate([x, 0.60, z + 0.345], facing(FRAC_PI_2), 0.32, Coat::Navy));
    // The funnel: a nose cone, turned over.
    parts.push(cut_round(
        &[
            (0.05, 1.38),
            (0.07, 1.50),
            (0.30, 1.70),
            (0.46, 1.78),
            (0.455, 1.80),
            (0.28, 1.725),
            (0.04, 1.54),
            (0.0, 1.54),
        ],
        18,
        [x, 0.0, z],
        Coat::Faded,
    ));
    for a in [0.6_f32, 2.7, 4.8] {
        parts.push(rod(
            [x + 0.29 * a.cos(), 1.28, z + 0.29 * a.sin()],
            [x + 0.36 * a.cos(), 1.735, z + 0.36 * a.sin()],
            0.014,
            Coat::Rust,
        ));
    }
    // The tap, its red wheel, a drop that says what it gives.
    let tap = [x, 0.46, z - 0.35];
    parts.push(limb(
        &[
            [tap[0], tap[1], tap[2] + 0.05, 0.026],
            [tap[0], tap[1], tap[2] - 0.12, 0.026],
            [tap[0], tap[1] - 0.05, tap[2] - 0.155, 0.024],
            [tap[0], tap[1] - 0.10, tap[2] - 0.155, 0.024],
        ],
        [8, 3],
        Coat::Gold,
    ));
    parts.push(drum(0.012, 0.09, 8, [x, 0.52, tap[2] - 0.07], Coat::Gold));
    parts.push(drum(0.048, 0.016, 12, [x, 0.565, tap[2] - 0.07], Coat::Red));
    parts.extend(Picture::Drop.plate([x, 0.72, z - 0.345], facing(-FRAC_PI_2), 0.25, Coat::Sky));
    // The bucket.
    let pail = [x, 0.0, z - 0.52];
    parts.push(firm(cut_round(
        &[
            (0.0, 0.0),
            (0.115, 0.0),
            (0.155, 0.27),
            (0.165, 0.27),
            (0.165, 0.29),
            (0.143, 0.29),
            (0.135, 0.22),
            (0.0, 0.22),
        ],
        16,
        pail,
        Coat::Amber,
    )));
    parts.push(drum(
        0.132,
        0.012,
        16,
        plus(pail, [0.0, 0.228, 0.0]),
        Coat::Sky,
    ));
    parts.push(limb(
        &[
            [x - 0.155, 0.28, pail[2], 0.010],
            [x - 0.13, 0.21, pail[2] - 0.12, 0.010],
            [x, 0.18, pail[2] - 0.175, 0.010],
            [x + 0.13, 0.21, pail[2] - 0.12, 0.010],
            [x + 0.155, 0.28, pail[2], 0.010],
        ],
        [5, 3],
        Coat::Silver,
    ));
    parts
}

/// The short tank, cut open and planted.
fn flower_tank([x, z]: [f32; 2]) -> Vec<Generator> {
    let mut parts = vec![firm(cut_round(
        &[
            (0.0, 0.0),
            (0.22, 0.0),
            (0.31, 0.09),
            (0.31, 0.60),
            (0.325, 0.62),
            (0.275, 0.62),
            (0.275, 0.55),
            (0.0, 0.55),
        ],
        22,
        [x, 0.0, z],
        Coat::Faded,
    ))];
    parts.push(band([x, z], 0.322, [0.20, 0.07], Coat::Orange));
    parts.push(band([x, z], 0.323, [0.27, 0.03], Coat::Red));
    parts.push(drum(0.27, 0.03, 20, [x, 0.555, z], Coat::Earth));
    let mut bed = Garden::new(31);
    for (dx, dz, high, coat) in [
        (0.00, 0.03, 0.62, Coat::Amber),
        (0.13, -0.05, 0.46, Coat::Orange),
        (-0.12, -0.08, 0.42, Coat::Red),
        (0.05, -0.15, 0.30, Coat::Blossom),
        (-0.11, 0.12, 0.52, Coat::Amber),
        (0.14, 0.12, 0.40, Coat::Blossom),
    ] {
        bed.flower([x + dx, 0.555, z + dz], high, coat);
    }
    parts.extend(bed.grown());
    parts.extend(pinwheel([x + 0.13, 0.55, z + 0.17], 0.92));
    parts
}

/// A wheel cut from tin, on a stick `high` over `foot`: the wind turns it.
fn pinwheel(foot: [f32; 3], high: f32) -> Vec<Generator> {
    let hub = plus(foot, [0.0, high - 0.03, -0.055]);
    let blades = (0..6)
        .map(|i| {
            let way = quat_mul(quat_z(TAU * i as f32 / 6.0), quat_x(0.55));
            tipped(
                slab(
                    [0.21, 0.115, 0.008],
                    plus(hub, turned(way, [0.125, 0.0, 0.0])),
                    if i % 2 == 0 {
                        Coat::Orange
                    } else {
                        Coat::White
                    },
                ),
                way,
            )
        })
        .collect();
    vec![
        rod(foot, plus(foot, [0.0, high, 0.0]), 0.014, Coat::Bark),
        rod(
            plus(foot, [0.0, high - 0.03, 0.02]),
            plus(hub, [0.0, 0.0, 0.01]),
            0.010,
            Coat::Rust,
        ),
        turning(
            boss([0.034, 0.034, 0.030], [6, 12], hub, Coat::Amber),
            [0.0, 0.0, 1.0],
            steady(45.0),
            bind(blades),
        ),
    ]
}

/// The tank on its side, half its skin cut away over the soil.
fn salad_tank(middle: [f32; 3], turn: f32) -> Vec<Generator> {
    const LONG: f32 = 1.02;
    const R: f32 = 0.29;
    let way = quat_y(turn);
    let on = |v: [f32; 3]| plus(middle, turned(way, v));
    let lying = quat_mul(way, quat_z(FRAC_PI_2));
    // The lower half of a tube, its cut edge level.
    let mut trough = cut_round(
        &[
            (0.0, -LONG / 2.0 - 0.07),
            (0.17, -LONG / 2.0 - 0.05),
            (R, -LONG / 2.0 + 0.06),
            (R, LONG / 2.0 - 0.06),
            (0.17, LONG / 2.0 + 0.05),
            (0.0, LONG / 2.0 + 0.07),
        ],
        24,
        middle,
        Coat::Scorched,
    );
    trough.kind = with_cut(trough.kind, [0.25, 0.75], [0.0, 1.0], 0.0);
    let mut parts = vec![tipped(trough, lying)];
    // The soil, which is what one bumps into.
    parts.push(firm(tipped(
        slab(
            [LONG - 0.02, 0.24, 2.0 * R - 0.16],
            on([0.0, -0.125, 0.0]),
            Coat::Clay,
        ),
        way,
    )));
    parts.push(tipped(
        slab(
            [LONG - 0.03, 0.03, 2.0 * R - 0.025],
            on([0.0, -0.025, 0.0]),
            Coat::Earth,
        ),
        way,
    ));
    for e in [-1.0, 1.0] {
        parts.push(tipped(
            slab([LONG, 0.030, 0.026], on([0.0, 0.0, e * R]), Coat::Rust),
            way,
        ));
        parts.push(firm(tipped(
            block(
                [0.24, 0.20, 0.52],
                on([e * 0.30, -0.33, 0.02 * e]),
                Coat::Clay,
            ),
            quat_y(turn + 0.2 * e),
        )));
    }
    let mut bed = Garden::new(41);
    for i in 0..5 {
        for k in 0..2 {
            let v = [-0.38 + 0.19 * i as f32, -0.012, -0.10 + 0.20 * k as f32];
            let coats = match (i + k) % 3 {
                0 => [Coat::Red, Coat::Leaf],
                1 => [Coat::Fresh, Coat::Fresh],
                _ => [Coat::Leaf, Coat::Fresh],
            };
            bed.rosette(on(v), 0.22, coats);
        }
    }
    parts.extend(bed.grown());
    parts
}

fn build_tree() -> Generator {
    let mut parts = rain_tank([-0.42, 0.30]);
    let root = parts.remove(0);
    parts.extend(flower_tank([0.42, 0.42]));
    parts.extend(salad_tank([0.42, 0.42, -0.42], 0.10));
    // Weeds that found the wet place.
    let mut weeds = Garden::new(51);
    weeds.grass([-0.72, 0.0, -0.10], 0.34);
    weeds.grass([0.02, 0.0, 0.62], 0.30);
    parts.extend(weeds.grown());
    nest(root, bind(parts))
}
