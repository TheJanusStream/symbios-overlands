//! Magic flame - a High-Fantasy prop. Three roots hold up a stone dish with a
//! gilded lip, a crystal stands in it, and over the crystal burns a flame of
//! mana teal that eats nothing and gives no smoke.
//!
//! Placed by hand alone ([`CatalogueEntry::seeds_worlds`]), so no seeded
//! world changes for its arrival. Its colour is a setting of its flames like
//! any other: World Editor, the flames, "Fire".

use std::f32::consts::TAU;

use crate::catalogue::items::fx::fire::{Blaze, Fire};
use crate::catalogue::items::fx::light::Lamp;
use crate::catalogue::items::util::{
    attach, cut_round, firm, hoop, id_quat, limb, nest, quat_x, quat_y, round, thrown,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::{Fp3, Generator};
use crate::seeded_defaults::ThemeArchetype;

use super::coats::{Coat, TEAL};
use super::fx;
use super::growth::tuft;
use super::ornament::{crystal, glint};

pub struct MagicFlame;

impl CatalogueEntry for MagicFlame {
    fn slug(&self) -> &'static str {
        "magic_flame"
    }
    fn name(&self) -> &'static str {
        "Magic Flame"
    }
    fn description(&self) -> &'static str {
        "Teal flame that burns without wood or smoke, over a crystal in a gilded stone dish held up by roots."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Prop
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Fantasy]
    }
    fn seeds_worlds(&self) -> bool {
        false
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::FANTASY_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 0.9,
            min_spawn_dist: 16.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// How high the dish's floor stands, and how far its lip reaches.
const FLOOR: f32 = 0.94;
const LIP: f32 = 0.44;

fn build_tree() -> Generator {
    let step = [(0.58, -0.25), (0.58, 0.08), (0.53, 0.14), (0.0, 0.15)];
    let dish = [
        (0.0, 0.78),
        (0.14, 0.80),
        (0.32, 0.90),
        (0.43, 1.03),
        (LIP, 1.08),
        (0.41, 1.085),
        (0.34, 0.99),
        (0.20, FLOOR),
        (0.0, FLOOR),
    ];
    let mut parts = vec![firm(thrown(&dish, 24, [0.0; 3], Coat::Smooth))];
    // Three roots, that twist together under the dish and open to hold it.
    for i in 0..3 {
        let turn = TAU * i as f32 / 3.0;
        let on = |on: f32, out: f32, y: f32, thick: f32| {
            let [x, y, z] = round(turn + on, out, y);
            [x, y, z, thick]
        };
        parts.push(limb(
            &[
                on(-0.2, 0.46, 0.09, 0.025),
                on(0.0, 0.30, 0.20, 0.055),
                on(0.5, 0.12, 0.42, 0.070),
                on(1.1, 0.09, 0.60, 0.065),
                on(1.6, 0.20, 0.78, 0.055),
                on(1.8, 0.37, 0.92, 0.035),
                on(1.85, 0.43, 1.01, 0.018),
            ],
            [8, 3],
            Coat::Bark,
        ));
    }
    parts.push(hoop([0.427, 0.018], [6, 28], [0.0, 1.082, 0.0], Coat::Gold));
    for i in 0..6 {
        let turn = TAU * (i as f32 + 0.5) / 6.0;
        let mut star = glint([0.0; 3], 0.055, Coat::Gold);
        star.transform.rotation = quat_y(-turn - TAU / 4.0);
        star.transform.translation = Fp3(round(turn, 0.385, 0.95));
        parts.push(star);
    }
    // The crystal it burns over, and two that have grown beside it.
    parts.extend(crystal(
        [0.0, FLOOR - 0.03, 0.0],
        0.070,
        0.27,
        id_quat(),
        Coat::ManaGem,
    ));
    for (turn, lean, high) in [(0.6, 0.35, 0.17), (3.4, -0.30, 0.14)] {
        parts.extend(crystal(
            round(turn, 0.10, FLOOR - 0.03),
            0.042,
            high,
            quat_x(lean),
            Coat::ManaGem,
        ));
    }
    parts.push(tuft(
        [0.38, 0.14, 0.28],
        [0.16, 0.07, 0.13],
        6,
        5,
        Coat::Moss,
    ));
    let mut stand = nest(firm(cut_round(&step, 24, [0.0; 3], Coat::Stone)), parts);
    attach(
        &mut stand,
        Fire::of(Blaze::Magic(TEAL), 0.95)
            .lit(Lamp::Flame { over: 1.6 })
            .crackling(fx::crystal_shimmer())
            .at([0.0, FLOOR + 0.12, 0.0], 0x03A6_1CF1),
    );
    stand
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pds::{FireBookName, GeneratorKind};

    /// It burns teal, sheds motes, and gives no smoke.
    #[test]
    fn it_burns_teal_without_smoke() {
        let tree = build_tree();
        let fire = tree
            .children
            .iter()
            .find(|node| matches!(node.kind, GeneratorKind::ParticleSystem(_)))
            .expect("a flame");
        let looks: Vec<_> = std::iter::once(fire)
            .chain(&fire.children)
            .map(|node| match &node.kind {
                GeneratorKind::ParticleSystem(params) => params.fire.clone().expect("a look"),
                other => panic!("{other:?}"),
            })
            .collect();
        assert_eq!(looks[0].body.0, TEAL);
        assert!(looks[0].book.stands());
        assert!(looks.iter().all(|look| look.book != FireBookName::Smoke));
        assert!(fire.light.is_some());
    }
}
