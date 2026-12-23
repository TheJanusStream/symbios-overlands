//! Lighthouse - the Pharos, as Alexandria had it. A square storey that leans
//! in as it rises, tritons blowing their shells on its corners; on that one
//! of eight sides, and a round one; then the fire between red columns, a
//! bronze mirror going round it, and a gilded god over the sea. The keeper's
//! house leans on its foot, his boat drawn up beside it.
//!
//! The fire is a landmark by night and carries the beacon's light.

use std::f32::consts::{FRAC_PI_2, PI};

use crate::catalogue::items::fx::light::{Lamp, lit};
use crate::catalogue::items::util::{
    attach, battered, boss, carried, disc, drum, firm, footing, hoop, id_quat, limb, nest, plus,
    quat_mul, quat_x, quat_y, quat_z, slab, steady, thrown, tipped, turned, turning, worn,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::{ProsperityBand, ProsperityTier, ThemeArchetype};

use super::coats::Coat;
use super::figures::bronze_god;
use super::fx;
use super::garden::{jar, ring};
use super::house::{RIGHT, cap, door, octagon, side, window};
use super::order::{Gable, steps};
use super::relief::{Band, Relief};
use crate::catalogue::items::util::bind;

pub struct Lighthouse;

impl CatalogueEntry for Lighthouse {
    fn slug(&self) -> &'static str {
        "lighthouse"
    }
    fn name(&self) -> &'static str {
        "Lighthouse"
    }
    fn description(&self) -> &'static str {
        "The Pharos: a square storey, one of eight sides, a round one, then the fire and a gilded god over the sea."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Landmark
    }
    fn prosperity_band(&self) -> ProsperityBand {
        ProsperityBand::range(ProsperityTier::Modest, ProsperityTier::Rich)
    }

    fn themes(&self) -> &'static [ThemeArchetype] {
        &[
            ThemeArchetype::AncientClassical,
            ThemeArchetype::CoastalResort,
        ]
    }
    fn site(&self) -> crate::catalogue::SitePreference {
        crate::catalogue::SitePreference::Shore
    }

    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 7.5,
            min_spawn_dist: 45.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// How far the beacon's fire lights down over its own lantern (m): its
/// gallery and the top of the tower, not the ground some seventeen metres
/// under it, which no light reaches (#1923).
const BEACON_LIGHT_M: f32 = 4.0;

/// The quay, and the storeys' feet from there up.
const QUAY: f32 = 0.60;
const EIGHT: f32 = 7.70;
const ROUND: f32 = 11.75;
const FIRE: f32 = 13.35;
const ROOF: f32 = 15.35;

/// The square storey: its side at its foot, and how much of that it loses.
const BASE: f32 = 5.0;
const LEAN: f32 = 0.16;

/// Half the square storey's side at height `y`.
fn half_at(y: f32) -> f32 {
    BASE / 2.0 * (1.0 - LEAN * (y - QUAY) / (EIGHT - QUAY))
}

/// A sea-god's son on a corner: a man to the waist, a coiled tail, a shell
/// at his lips. He faces outward along -Z.
fn triton() -> Vec<Generator> {
    let coat = Coat::Verdigris;
    vec![
        limb(
            &[
                [0.0, 1.14, -0.01, 0.062],
                [0.0, 0.98, 0.0, 0.105],
                [0.0, 0.80, 0.0, 0.165],
                [0.0, 0.52, 0.02, 0.135],
                [0.02, 0.26, 0.02, 0.165],
                [0.16, 0.12, 0.10, 0.150],
                [0.30, 0.12, -0.08, 0.125],
                [0.16, 0.14, -0.27, 0.105],
                [-0.10, 0.16, -0.26, 0.085],
                [-0.27, 0.24, -0.06, 0.060],
                [-0.30, 0.46, 0.06, 0.035],
            ],
            [10, 4],
            coat,
        ),
        boss([0.095, 0.125, 0.105], [9, 14], [0.0, 1.20, -0.02], coat),
        boss([0.12, 0.075, 0.12], [7, 12], [0.0, 1.28, 0.02], Coat::Gold),
        // The arm that lifts the shell, and the shell.
        limb(
            &[
                [-0.15, 0.92, 0.0, 0.052],
                [-0.27, 0.96, -0.16, 0.044],
                [-0.10, 1.12, -0.29, 0.034],
            ],
            [8, 3],
            coat,
        ),
        limb(
            &[
                [0.0, 1.16, -0.12, 0.018],
                [-0.02, 1.18, -0.24, 0.045],
                [-0.04, 1.23, -0.38, 0.075],
                [-0.05, 1.31, -0.50, 0.110],
                [-0.05, 1.34, -0.545, 0.085],
            ],
            [10, 3],
            Coat::Gold,
        ),
        limb(
            &[
                [0.15, 0.92, 0.0, 0.052],
                [0.29, 0.74, -0.06, 0.044],
                [0.24, 0.52, -0.18, 0.034],
            ],
            [8, 3],
            coat,
        ),
        // The tail's fin.
        Relief::new(1.0)
            .leaf(coat, [-0.38, 0.55, 0.06], [0.07, 0.016, 0.16], quat_z(0.7))
            .leaf(coat, [-0.24, 0.60, 0.07], [0.07, 0.016, 0.16], quat_z(-0.4))
            .at([0.0; 3], id_quat()),
    ]
}

/// The square storey: bands of paint, a door over the steps, rows of small
/// windows, a parapet and the tritons on it.
fn square() -> Vec<Generator> {
    let tall = EIGHT - QUAY;
    let mut parts = vec![
        firm(battered(
            [BASE, tall + 0.1, BASE],
            [0.0, QUAY - 0.1, 0.0],
            [LEAN; 2],
            0.03,
            Coat::Stone,
        )),
        firm(battered(
            [BASE + 0.36, 0.62, BASE + 0.36],
            [0.0, QUAY - 0.05, 0.0],
            [0.03; 2],
            0.03,
            Coat::Marble,
        )),
    ];
    // Belts, each a hand out from the wall where it runs.
    for (y, high, out, coat) in [
        (QUAY + 0.60, 0.08, 0.07, Coat::Red),
        (3.30, 0.34, 0.035, Coat::Blue),
        (3.10, 0.07, 0.06, Coat::Gold),
        (3.52, 0.07, 0.06, Coat::Gold),
        (EIGHT - 0.86, 0.09, 0.06, Coat::Gold),
    ] {
        let wide = 2.0 * (half_at(y) + out);
        parts.push(slab([wide, high, wide], [0.0, y, 0.0], coat));
    }
    let at = half_at(3.30) * 2.0 + 0.07;
    parts.push(Band::Rosettes(Coat::Gold, Coat::Red).round_box(
        [at, at],
        [0.22, 0.05],
        0.0,
        [0.0, 3.30, 0.0],
    ));
    let at = half_at(EIGHT - 0.52) * 2.0 + 0.05;
    parts.push(Band::Lotus(Coat::Cream, Coat::Blue).round_box(
        [at, at],
        [0.56, 0.12],
        0.0,
        [0.0, EIGHT - 0.53, 0.0],
    ));
    let top = 2.0 * half_at(EIGHT);
    for (y, high, out, coat) in [
        (EIGHT - 0.13, 0.26, 0.30, Coat::Marble),
        (EIGHT + 0.20, 0.44, 0.14, Coat::Stone),
        (EIGHT + 0.46, 0.12, 0.22, Coat::Marble),
    ] {
        parts.push(firm(worn(
            [top + 2.0 * out, high, top + 2.0 * out],
            0.03,
            [0.0, y, 0.0],
            coat,
        )));
    }
    for i in 0..4 {
        let turn = i as f32 * FRAC_PI_2;
        for (y, xs) in [(4.55, 0.92), (6.05, 0.78), (2.35, 1.20)] {
            for x in [-xs, xs] {
                let out = turned(quat_y(turn), [x, 0.0, -half_at(y) - 0.005]);
                parts.push(window(
                    [0.36, 0.60],
                    [out[0], y, out[2]],
                    turn,
                    [Coat::Cream, Coat::Bronze],
                ));
            }
        }
        let corner = quat_y(turn + FRAC_PI_2 / 2.0);
        let foot = turned(corner, [0.0, 0.0, -(half_at(EIGHT) + 0.02) * 1.414]);
        parts.extend(carried(
            triton(),
            plus(foot, [0.0, EIGHT + 0.50, 0.0]),
            corner,
            1.05,
        ));
    }
    parts.extend(door(
        [1.10, 2.0],
        [0.0, QUAY + 0.42, -half_at(QUAY + 1.4) - 0.10],
        0.0,
        [Coat::Blue, Coat::Cream],
    ));
    parts
}

/// The storeys of eight sides and of none.
fn upper() -> Vec<Generator> {
    let wide = 1.42;
    let foot = EIGHT + 0.40;
    let mut parts = octagon(wide, ROUND - foot, [0.0, foot, 0.0], Coat::Marble);
    for (out, high, y, coat) in [
        (0.12, 0.40, foot + 0.05, Coat::Marble),
        (0.06, 0.08, foot + 0.43, Coat::Red),
        (0.22, 0.17, ROUND - 0.10, Coat::Marble),
    ] {
        parts.extend(octagon(wide + out, high, [0.0, y, 0.0], coat));
    }
    let face = 2.0 * wide * 0.414_213_6;
    for i in 0..8 {
        let (turn, at) = side(i, 8, wide + 0.02, ROUND - 0.38);
        parts.push(Band::Meander(Coat::Gold, Coat::Blue).run(
            [face + 0.02, 0.36, 0.08],
            at,
            quat_y(turn),
        ));
        // Panels of red between slim gold lines, a window in every other.
        let (_, at) = side(i, 8, wide + 0.005, foot + 1.95);
        let panel = Relief::new(1.0)
            .bar(Coat::Gold, [0.0; 3], [face * 0.74, 2.36, 0.05], 0.0)
            .bar(
                [Coat::Red, Coat::Blue][i % 2],
                [0.0, 0.0, -0.010],
                [face * 0.67, 2.28, 0.05],
                0.0,
            );
        parts.push(panel.at(at, quat_y(turn)));
        if i % 2 == 0 {
            let (_, at) = side(i, 8, wide + 0.04, foot + 2.15);
            parts.push(window([0.34, 0.66], at, turn, [Coat::Cream, Coat::Bronze]));
        }
    }
    // The round storey, a garland of gold round it, and the fire's floor.
    let r = 1.02;
    parts.push(firm(drum(
        r,
        FIRE - ROUND + 0.1,
        36,
        [0.0, (FIRE + ROUND) / 2.0 - 0.05, 0.0],
        Coat::Fluted(r * 0.86),
    )));
    if let Some(common) = parts.last_mut().and_then(|part| part.kind.common_mut()) {
        common.uv_mapping = Some(crate::pds::generator::UvMapping::Cylindrical);
    }
    for (radius, thick, y, coat) in [
        (r + 0.02, 0.09, ROUND + 0.12, Coat::Marble),
        (r + 0.02, 0.05, ROUND + 0.30, Coat::Gold),
        (r + 0.02, 0.06, FIRE - 0.34, Coat::Red),
        (r + 0.03, 0.045, FIRE - 0.22, Coat::Gold),
    ] {
        parts.push(hoop([radius, thick], [8, 36], [0.0, y, 0.0], coat));
    }
    parts.push(firm(drum(
        1.34,
        0.20,
        36,
        [0.0, FIRE - 0.08, 0.0],
        Coat::Marble,
    )));
    parts
}

/// The fire between its columns, the mirror that goes round it, and the
/// roof with the god.
fn lantern() -> Vec<Generator> {
    let tall = ROOF - FIRE;
    let mut heads = Relief::new(1.0);
    let mut parts = Vec::new();
    for (_, [x, _, z]) in ring(8, 1.08, 0.0) {
        parts.push(firm(drum(
            0.085,
            tall,
            12,
            [x, FIRE + tall / 2.0, z],
            Coat::Red,
        )));
        heads = heads
            .tube(
                Coat::Gold,
                [x, tall - 0.24, z],
                [x, tall - 0.02, z],
                [0.095, 0.17],
            )
            .tube(Coat::Gold, [x, -0.01, z], [x, 0.10, z], [0.15, 0.11]);
    }
    parts.push(heads.at([0.0, FIRE, 0.0], id_quat()));
    // The basin, the fire in it.
    parts.push(firm(thrown(
        &[
            (0.0, 0.0),
            (0.34, 0.0),
            (0.20, 0.16),
            (0.22, 0.30),
            (0.60, 0.52),
            (0.72, 0.66),
            (0.62, 0.66),
            (0.0, 0.56),
        ],
        26,
        [0.0, FIRE, 0.0],
        Coat::Bronze,
    )));
    let mut fire = lit(
        boss(
            [0.62, 0.34, 0.62],
            [10, 22],
            [0.0, FIRE + 0.68, 0.0],
            Coat::Coals,
        ),
        Lamp::Fire {
            over: BEACON_LIGHT_M,
        },
    );
    fire.audio = fx::fire_crackle();
    parts.push(fire);
    // The mirror on its arm, going round the fire.
    let hub = [0.0, FIRE + 0.06, 0.0];
    let face = [0.0, FIRE + 1.12, 0.84];
    parts.push(turning(
        drum(0.40, 0.05, 20, hub, Coat::Bronze),
        [0.0, 1.0, 0.0],
        steady(20.0),
        vec![
            limb(
                &[
                    [0.0, FIRE + 0.07, 0.30, 0.030],
                    [0.0, FIRE + 0.10, 0.74, 0.030],
                    [0.0, FIRE + 0.40, 0.88, 0.026],
                    [0.0, FIRE + 0.98, 0.868, 0.024],
                ],
                [7, 3],
                Coat::Bronze,
            ),
            tipped(
                disc(0.44, 0.05, 28, face, Coat::Gold),
                quat_x(-FRAC_PI_2 + 0.12),
            ),
        ],
    ));
    // The roof: a cornice, tiles, a pedestal, the god.
    parts.push(firm(drum(
        1.32,
        0.20,
        36,
        [0.0, ROOF + 0.08, 0.0],
        Coat::Marble,
    )));
    parts.push(hoop(
        [1.30, 0.05],
        [7, 36],
        [0.0, ROOF + 0.20, 0.0],
        Coat::Blue,
    ));
    parts.extend(cap(
        1.34,
        0.66,
        16,
        [0.0, ROOF + 0.17, 0.0],
        [Coat::Verdigris, Coat::Gold],
    ));
    parts.push(firm(drum(
        0.36,
        0.44,
        24,
        [0.0, ROOF + 0.80, 0.0],
        Coat::Marble,
    )));
    parts.push(hoop(
        [0.36, 0.035],
        [6, 24],
        [0.0, ROOF + 0.98, 0.0],
        Coat::Gold,
    ));
    parts.extend(bronze_god([0.0, ROOF + 1.00, 0.0], 1.42, Coat::Gold));
    parts
}

/// The keeper's house on the tower's side, his boat and his jars.
fn keeper() -> Vec<Generator> {
    let mid = [3.55, 0.0, 0.55];
    let [wide, deep, top] = [2.3, 3.4, 2.75];
    let mut parts = vec![
        firm(slab(
            [wide, top - QUAY + 0.1, deep],
            [mid[0], (top + QUAY) / 2.0 - 0.05, mid[2]],
            Coat::Whitewash,
        )),
        firm(slab(
            [wide + 0.06, 0.74, deep + 0.06],
            [mid[0], QUAY + 0.32, mid[2]],
            Coat::RedWall,
        )),
    ];
    parts.extend(
        Gable {
            size: [wide + 0.62, 0.72, deep + 0.42],
            at: [mid[0], top - 0.02, mid[2]],
            turn: 0.0,
            field: Coat::Whitewash,
            courses: 3,
            crown: 0.0,
        }
        .build(),
    );
    let front = mid[2] - deep / 2.0;
    parts.extend(door(
        [0.80, 1.70],
        [mid[0] - 0.10, QUAY, front - 0.02],
        0.0,
        [Coat::Blue, Coat::Cream],
    ));
    parts.push(window(
        [0.60, 0.60],
        [mid[0] + wide / 2.0 + 0.005, QUAY + 1.30, mid[2]],
        RIGHT,
        [Coat::Blue, Coat::Bark],
    ));
    parts.push(window(
        [0.60, 0.60],
        [mid[0], QUAY + 1.30, mid[2] + deep / 2.0 + 0.005],
        PI,
        [Coat::Blue, Coat::Bark],
    ));
    // The boat, keel on the quay: a hull of planks, an eye at the bow.
    let hull = |t: f32| (PI * (0.04 + 0.92 * t)).sin();
    let at = |t: f32, out: f32, up: f32| {
        let along = 3.5 * (t - 0.5);
        [
            along,
            up + 0.42 * (2.0 * t - 1.0).powi(2),
            out * 0.52 * hull(t),
        ]
    };
    let mut boat = Vec::new();
    for (row, (out, up)) in [(0.10, 0.08), (0.55, 0.17), (0.86, 0.32), (1.0, 0.50)]
        .into_iter()
        .enumerate()
    {
        for e in [-1.0, 1.0] {
            let line: Vec<[f32; 4]> = (0..=8)
                .map(|i| {
                    let [x, y, z] = at(i as f32 / 8.0, e * out, up);
                    [x, y, z, [0.13, 0.12, 0.105, 0.060][row]]
                })
                .collect();
            boat.push(limb(
                &line,
                [7, 2],
                [Coat::Bark, Coat::Blue, Coat::Cream, Coat::Red][row],
            ));
        }
    }
    for t in [0.34, 0.62] {
        let [x, y, _] = at(t, 0.0, 0.42);
        boat.push(slab([0.22, 0.05, 0.98 * hull(t)], [x, y, 0.0], Coat::Straw));
    }
    let mut trim = Relief::new(1.0);
    for e in [-1.0, 1.0] {
        let [x, y, z] = at(0.10, e * 0.92, 0.36);
        let turn = quat_y(if e < 0.0 { 0.55 } else { PI - 0.55 });
        let out = e * 0.10;
        trim = trim
            .leaf(Coat::Cream, [x, y, z + out], [0.10, 0.02, 0.07], turn)
            .leaf(
                Coat::Black,
                [x, y, z + out * 1.12],
                [0.04, 0.025, 0.04],
                turn,
            );
    }
    boat.push(trim.at([0.0; 3], id_quat()));
    parts.extend(carried(
        boat,
        [-3.45, QUAY + 0.05, -0.35],
        quat_mul(quat_y(FRAC_PI_2 + 0.10), quat_x(0.16)),
        1.0,
    ));
    for (x, z, lean) in [(-2.95, 2.3, 0.10), (-3.35, 2.45, -0.12), (-3.1, 2.75, 0.16)] {
        parts.extend(jar(
            [x, QUAY - 0.08, z],
            0.88,
            quat_mul(quat_y(x * 5.0), quat_z(lean)),
            [Coat::Clay, Coat::PaleClay][usize::from(lean < 0.0)],
        ));
    }
    parts
}

fn build_tree() -> Generator {
    let mut treads = steps([10.2, 8.8], [0.0; 3], 2, [QUAY / 2.0, 0.42], Coat::Paving);
    let quay = treads.remove(0);
    let mut parts = treads;
    // Two steps up to the door.
    for (i, deep) in [1.30, 0.86].into_iter().enumerate() {
        let y = QUAY + 0.21 * (i as f32 + 1.0);
        parts.push(firm(worn(
            [2.4 - 0.4 * i as f32, 0.40, deep],
            0.03,
            [0.0, y - 0.20, -half_at(QUAY) - deep / 2.0 + 0.10],
            Coat::Marble,
        )));
    }
    parts.extend(square());
    parts.extend(upper());
    parts.extend(lantern());
    parts.extend(keeper());
    // Bronze bollards along the quay's edge.
    let mut bollards = Relief::new(1.0);
    for i in 0..6 {
        let x = -4.1 + 1.64 * i as f32;
        if x.abs() < 1.3 {
            continue;
        }
        bollards = bollards
            .tube(Coat::Bronze, [x, -0.05, 0.0], [x, 0.42, 0.0], [0.13, 0.10])
            .tube(Coat::Bronze, [x, 0.40, 0.0], [x, 0.52, 0.0], [0.17, 0.15]);
    }
    parts.push(bollards.at([0.0, QUAY, -3.55], id_quat()));
    let mut tower = nest(quay, bind(parts));
    attach(&mut tower, footing(10.0, 8.6, [0.0, 0.0], 7.5));
    attach(&mut tower, fx::flame([0.0, FIRE + 0.85, 0.0], 2.0, 0xFA05));
    attach(
        &mut tower,
        fx::brazier_embers([0.0, FIRE + 1.2, 0.0], 0xFA06),
    );
    tower
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Its fire glows and carries the beacon's light.
    #[test]
    fn has_emissive_beacon() {
        fn lit_glow(g: &Generator) -> bool {
            let own = g.light.is_some()
                && g.kind
                    .material()
                    .is_some_and(|m| m.emission_strength.0 >= 1.0);
            own || g.children.iter().any(lit_glow)
        }
        assert!(
            lit_glow(&Lighthouse.build("")),
            "lighthouse lost its glowing beacon"
        );
    }
}
