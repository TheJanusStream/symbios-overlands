//! Mana font - a High-Fantasy prop. A golden crescent moon set upright in a
//! stone basin that twisted roots hold up; from its upper horn hangs a drop
//! of crystal, and what falls from it fills the basin with shining mana.

use std::f32::consts::TAU;

use crate::catalogue::items::fx::light::{Lamp, lit};
use crate::catalogue::items::util::{
    attach, boss, cut_round, firm, hoop, limb, nest, quat_y, round, thrown,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::{Fp3, Generator};
use crate::seeded_defaults::ThemeArchetype;

use super::coats::Coat;
use super::fx;
use super::growth::{snail, tuft};
use super::ornament::{crescent, glint};

pub struct ManaFont;

impl CatalogueEntry for ManaFont {
    fn slug(&self) -> &'static str {
        "mana_font"
    }
    fn name(&self) -> &'static str {
        "Mana Font"
    }
    fn description(&self) -> &'static str {
        "Golden crescent moon in a basin held up by roots, a crystal drop on its horn filling it with shining mana."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Prop
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Fantasy]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::FANTASY_BAND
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

/// The middle of the moon, its radius, and which way it opens.
const MOON: [f32; 3] = [0.0, 1.88, 0.14];
const MOON_R: f32 = 0.86;
const OPEN: f32 = 0.95;

/// Seven roots that rise from the step, twist together and open under the
/// basin.
fn stem() -> Vec<Generator> {
    (0..7)
        .map(|i| {
            let turn = TAU * i as f32 / 7.0;
            let on = |on: f32, out: f32, y: f32, thick: f32| {
                let [x, y, z] = round(turn + on, out, y);
                [x, y, z, thick]
            };
            limb(
                &[
                    on(-0.15, 0.80, 0.10, 0.035),
                    on(0.0, 0.52, 0.25, 0.075),
                    on(0.35, 0.24, 0.46, 0.095),
                    on(0.9, 0.17, 0.68, 0.085),
                    on(1.35, 0.32, 0.88, 0.075),
                    on(1.5, 0.60, 1.00, 0.050),
                    on(1.55, 0.72, 1.12, 0.025),
                ],
                [8, 3],
                Coat::Bark,
            )
        })
        .collect()
}

fn build_tree() -> Generator {
    let step = [(1.02, -0.30), (1.02, 0.10), (0.96, 0.17), (0.0, 0.19)];
    let basin = [
        (0.0, 0.76),
        (0.26, 0.79),
        (0.60, 0.93),
        (0.80, 1.10),
        (0.86, 1.19),
        (0.79, 1.21),
        (0.70, 1.12),
        (0.0, 1.06),
    ];
    let mut parts = stem();
    parts.push(firm(thrown(&basin, 28, [0.0; 3], Coat::Smooth)));
    let mut pool = cut_round(
        &[(0.0, 1.05), (0.735, 1.09), (0.735, 1.135), (0.0, 1.135)],
        24,
        [0.0; 3],
        Coat::Mana,
    );
    pool.audio = fx::mana_burble();
    parts.push(lit(pool, Lamp::Bulb { over: 1.1 }));
    for r in [0.20, 0.42, 0.62] {
        parts.push(hoop(
            [r, 0.013],
            [5, 24],
            [-0.05, 1.137, 0.10],
            Coat::ManaGem,
        ));
    }
    parts.push(hoop([0.835, 0.030], [6, 30], [0.0, 1.195, 0.0], Coat::Gold));
    parts.push(hoop([0.88, 0.018], [5, 36], [0.0, 0.172, 0.0], Coat::Gold));
    parts.push(crescent(MOON, MOON_R, 0.185, OPEN, Coat::Gold));
    // The drop on the upper horn, on three beads of gold.
    let [x, y, z] = [
        MOON[0] + MOON_R * (OPEN + 0.75).cos(),
        MOON[1] + MOON_R * (OPEN + 0.75).sin(),
        MOON[2],
    ];
    for (i, r) in [0.030, 0.024, 0.030].into_iter().enumerate() {
        parts.push(boss(
            [r; 3],
            [6, 8],
            [x, y - 0.045 * i as f32, z],
            Coat::Gold,
        ));
    }
    let drop = [
        (0.0, -0.48),
        (0.075, -0.43),
        (0.10, -0.35),
        (0.045, -0.20),
        (0.0, -0.10),
    ];
    parts.push(thrown(&drop, 10, [x, y, z], Coat::ManaGem));
    for i in 0..8 {
        let turn = TAU * (i as f32 + 0.5) / 8.0;
        let mut star = glint([0.0; 3], 0.10, Coat::Gold);
        star.transform.rotation = quat_y(-turn - TAU / 4.0);
        star.transform.translation = Fp3(round(turn, 0.725, 1.02));
        parts.push(star);
    }
    parts.push(tuft(
        [0.62, 0.17, 0.52],
        [0.26, 0.10, 0.22],
        6,
        5,
        Coat::Moss,
    ));
    parts.push(tuft(
        [-0.78, 0.15, -0.30],
        [0.16, 0.09, 0.24],
        6,
        6,
        Coat::Moss,
    ));
    parts.extend(snail([0.60, 0.185, -0.62], 0.7, 0.26));
    let mut font = nest(firm(cut_round(&step, 28, [0.0; 3], Coat::Stone)), parts);
    attach(&mut font, fx::mana_drip([x, y - 0.48, z], 0x3A2A_F0A7));
    font
}
