//! Coastal Resort monument - the owner's picture as the pearl of a great
//! scallop (#972). The shell stands upright out of a round basin with foam on
//! its water; before it, on a white pedestal with a band of waves, the
//! picture in a frame set with pearls, and a sea-horse on a rock to either
//! side that looks up at it.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use crate::catalogue::items::fx::light::{Lamp, lit};
use crate::catalogue::items::util::{
    attach, boss, cut_round, firm, footing_disc, id_quat, nest, pfp_panel, quat_x, quat_y, slab,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::coats::{CORAL, Coat, Hue, TURQUOISE, WHITE};
use super::domes::finial;
use super::figures::sea_horse;
use super::fx;
use super::icing::{Icing, bound, knob, row, scallops, shell, starfish, waves};

pub struct CoastalResortMonument;

impl CatalogueEntry for CoastalResortMonument {
    fn slug(&self) -> &'static str {
        "coastal_resort_monument"
    }
    fn name(&self) -> &'static str {
        "Owner Scallop"
    }
    fn description(&self) -> &'static str {
        "A great pink scallop out of a basin, the owner's picture its pearl, two sea-horses beside it."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Monument
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::CoastalResort]
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 2.6,
            min_spawn_dist: 8.0,
        }
    }

    fn build(&self, local_did: &str) -> Generator {
        build_tree(local_did)
    }
}

/// The picture: how big, how high its middle, and where its face is.
const SIDE: f32 = 1.70;
const MIDDLE: f32 = 2.30;
const FACE: f32 = -0.62;
/// The basin: to its rim's outside, the rim's top, the water in it.
const BASIN: [f32; 3] = [2.34, 0.50, 0.37];
/// The great shell: its hinge's height and depth, its reach, its ribs.
const HINGE: [f32; 2] = [0.92, -0.02];
const REACH: f32 = 3.16;
const RIBS: usize = 13;

/// The frame about the picture, its middle the origin, its face the front.
fn frame() -> Icing {
    let r = SIDE / 2.0;
    let mut w = Icing::new();
    let mut side = Icing::new();
    // One side of it, along X, below the middle.
    side.block(WHITE, [2.0 * r + 0.413, 0.21, 0.16], [0.0, -r - 0.105, 0.0]);
    side.block(
        TURQUOISE,
        [2.0 * r + 0.06, 0.035, 0.18],
        [0.0, -r - 0.016, 0.0],
    );
    side.block(
        Coat::Gold,
        [2.0 * r + 0.46, 0.04, 0.12],
        [0.0, -r - 0.215, 0.012],
    );
    let pearl = knob(Coat::Bulb, 0.040);
    side.set(&row(&pearl, 9, 0.205), [0.0, -r - 0.115, -0.085], id_quat());
    // A little shell on its corner.
    side.set(
        &shell(0.27, 7, [CORAL, Coat::Paint(Hue::Shell)], Coat::Gold),
        [r + 0.03, -r - 0.03, -0.10],
        crate::catalogue::items::util::quat_z(-PI * 0.75),
    );
    // Two of them a hair back: they meet at the corners.
    for i in 0..4 {
        let turn = crate::catalogue::items::util::quat_z(FRAC_PI_2 * i as f32);
        w.set(&side, [0.0, 0.0, 0.003 * (i % 2) as f32], turn);
    }
    w
}

fn build_tree(did: &str) -> Generator {
    let [rim, top, water] = BASIN;
    // The basin, turned in one: a step, the wall, the rim, its hollow.
    let root = firm(cut_round(
        &[
            (0.0, -0.35),
            (rim + 0.22, -0.35),
            (rim + 0.22, 0.14),
            (rim - 0.10, 0.16),
            (rim - 0.10, top - 0.13),
            (rim, top - 0.10),
            (rim, top),
            (rim - 0.26, top),
            (rim - 0.26, water - 0.03),
            (0.0, water - 0.03),
        ],
        40,
        [0.0; 3],
        WHITE,
    ));
    let mut parts = vec![cut_round(
        &[
            (0.0, 0.0),
            (rim - 0.25, 0.0),
            (rim - 0.25, 0.03),
            (0.0, 0.03),
        ],
        40,
        [0.0, water - 0.028, 0.0],
        Coat::Water,
    )];
    // Tongues round the basin, foam on its water.
    let n = 32;
    let near = (rim - 0.075) * (PI / n as f32).cos();
    let mut one = Icing::new();
    one.set(
        &scallops(2.0 * near * (PI / n as f32).tan(), 0.17, 1, [TURQUOISE; 2]),
        [0.0, top - 0.115, -near],
        id_quat(),
    );
    let mut round = Icing::new();
    round.round(&one, n, 0.0);
    let mut crest = Icing::new();
    crest.set(
        &waves(Coat::Foam, 0.62, 0.17, 2),
        [0.0, water + 0.07, -rim + 0.42],
        quat_x(-0.35),
    );
    round.round(&crest, 14, 0.1);
    parts.push(round.here());

    // The pedestal.
    let deep = 0.94;
    let mid = FACE + 0.10 + deep / 2.0;
    let foot = MIDDLE - SIDE / 2.0 - 0.24;
    parts.push(firm(slab(
        [2.10, foot - 0.30, deep],
        [0.0, 0.30 + (foot - 0.30) / 2.0, mid],
        Coat::Stucco(Hue::Cream),
    )));
    for (y, high, more) in [(0.44, 0.16, 0.20), (foot - 0.045, 0.10, 0.22)] {
        parts.push(slab([2.10 + more, high, deep + more], [0.0, y, mid], WHITE));
    }
    let mut bands = Icing::new();
    let band = waves(TURQUOISE, 1.98, 0.27, 6);
    for (f, turn) in [(-1.0, 0.0), (1.0, PI)] {
        bands.set(&band, [0.0, 0.76, f * (deep / 2.0 + 0.008)], quat_y(turn));
    }
    let short = waves(TURQUOISE, 0.80, 0.27, 2);
    for e in [-1.0, 1.0] {
        bands.set(&short, [e * 1.058, 0.76, 0.0], quat_y(-e * FRAC_PI_2));
    }
    parts.push(bands.part([0.0, 0.0, mid], id_quat()));

    // The great shell, and a bulb at the end of every rib.
    let [hy, hz] = HINGE;
    let mut great = Icing::new();
    great.set(
        &shell(REACH, RIBS, [WHITE, Coat::Paint(Hue::Shell)], Coat::Gold),
        [0.0, hy, hz],
        id_quat(),
    );
    for i in 0..RIBS {
        let a = -1.28 + 2.56 * (i as f32 + 0.5) / RIBS as f32;
        let far = REACH * (1.0 - 0.20 * (a / 1.28).powi(2)) + 0.06;
        great.set(
            &knob(Coat::Bulb, 0.075),
            [far * a.sin(), hy + far * a.cos(), hz],
            id_quat(),
        );
    }
    parts.push(great.here());
    // A solid heart behind it, and a buttress of two scrolls at its back.
    parts.push(firm(slab(
        [1.5, 1.6, 0.20],
        [0.0, foot + 0.80, hz + 0.04],
        WHITE,
    )));
    parts.push(starfish(0.62, Coat::Gold).part([0.0, 2.10, hz + 0.18], quat_y(PI)));
    parts.push(finial([0.0, hy + REACH + 0.02, hz], 0.62));

    // The picture's back and its frame.
    parts.push(firm(slab(
        [SIDE + 0.30, SIDE + 0.30, 0.13],
        [0.0, MIDDLE, FACE + 0.085],
        Coat::Dark,
    )));
    parts.push(frame().part([0.0, MIDDLE, FACE + 0.02], id_quat()));

    for e in [-1.0, 1.0] {
        // A rock in the water, a sea-horse on it.
        let at = [e * 1.56, water - 0.02, -0.62];
        parts.push(firm(boss(
            [0.36, 0.30, 0.34],
            [6, 12],
            at,
            Coat::Stucco(Hue::Cream),
        )));
        let yaw = if e < 0.0 { 0.35 } else { PI - 0.35 };
        parts.extend(sea_horse(
            [at[0], at[1] + 0.27, at[2]],
            yaw,
            1.42,
            Hue::Turquoise,
            Coat::Gold,
        ));
    }
    // The pearl: a globe of milk glass in an open shell at the picture's foot.
    let pearl = [0.0, water + 0.26, -1.42];
    let mut cup = Icing::new();
    cup.round(
        &{
            let mut leaf = Icing::new();
            leaf.stump(
                Coat::Paint(Hue::Shell),
                [0.24, 0.36, 0.05],
                [0.0, 0.03, -0.27],
                crate::catalogue::items::util::quat_mul(quat_x(-0.85), quat_x(PI)),
                0.7,
            );
            leaf
        },
        9,
        TAU / 18.0,
    );
    cup.stump(WHITE, [0.24, 0.16, 0.24], [0.0, 0.03, 0.0], id_quat(), 0.4);
    parts.push(cup.part([pearl[0], water, pearl[2]], id_quat()));
    parts.push(lit(
        boss([0.20; 3], [8, 12], pearl, Coat::Globe),
        Lamp::Bulb { over: 0.6 },
    ));

    let mut parts = bound(parts);
    parts.push(pfp_panel(did, SIDE, [0.0, MIDDLE, FACE]));
    let mut root = nest(root, parts);
    attach(&mut root, footing_disc(2.3, 2.6));
    root.audio = fx::sea_breeze();
    root
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalogue::items::util::assert_owner_panel;

    /// One square picture of the owner, at eye height, nothing before it.
    #[test]
    fn carries_exactly_one_square_owner_panel() {
        assert_owner_panel(&CoastalResortMonument, "did:plc:test");
    }
}
