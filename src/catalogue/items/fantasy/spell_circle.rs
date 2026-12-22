//! Spell circle - a High-Fantasy prop. A low round dais with a star of
//! seven lines cut into it and alight, a candle at every point; over its
//! middle a golden sphere of rings turns about a violet spark. Somebody
//! left the book open on the step.

use std::f32::consts::TAU;

use crate::catalogue::items::fx::light::{Lamp, lit};
use crate::catalogue::items::util::{
    carried, cushion, cut_round, firm, hoop, limb, nest, quat_y, quat_z, round, slab, tipped,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::coats::Coat;
use super::fx;
use super::ornament::{armillary, book, candle};

pub struct SpellCircle;

impl CatalogueEntry for SpellCircle {
    fn slug(&self) -> &'static str {
        "spell_circle"
    }
    fn name(&self) -> &'static str {
        "Spell Circle"
    }
    fn description(&self) -> &'static str {
        "Seven-pointed star alight in a stone dais, a candle at each point, golden rings turning over its middle."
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
            clearance: 1.5,
            min_spawn_dist: 18.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The dais's top, and the radius the star's points lie at.
const TOP: f32 = 0.42;
const STAR: f32 = 1.02;
const POINTS: usize = 7;

/// An open book on the step, as it was left.
fn open_book() -> Vec<Generator> {
    let mut parts = vec![slab(
        [0.50, 0.025, 0.36],
        [0.0, 0.013, 0.0],
        Coat::VioletPaint,
    )];
    for e in [-1.0_f32, 1.0] {
        let leaf = cushion(
            [0.125, 0.032, 0.165],
            [0.7, 0.2],
            [6, 12],
            [e * 0.118, 0.038, 0.0],
            Coat::Paper,
        );
        parts.push(tipped(leaf, quat_z(e * 0.08)));
        parts.push(tipped(
            slab(
                [0.13, 0.010, 0.10],
                [e * 0.12, 0.069, 0.01],
                Coat::IndigoPaint,
            ),
            quat_z(e * 0.03),
        ));
    }
    parts
}

fn build_tree() -> Generator {
    let step = [(1.52, -0.30), (1.52, 0.17), (1.47, 0.22), (0.0, 0.22)];
    let dais = [
        (1.24, 0.10),
        (1.24, 0.34),
        (1.28, 0.36),
        (1.28, TOP - 0.03),
        (1.25, TOP),
        (0.0, TOP),
    ];
    let mut parts = vec![firm(cut_round(&dais, 28, [0.0; 3], Coat::Smooth))];
    for r in [1.13, 0.40] {
        parts.push(hoop([r, 0.022], [5, 36], [0.0, TOP, 0.0], Coat::Gold));
    }
    let point = |i: usize, out: f32| round(TAU * i as f32 / POINTS as f32 - TAU / 4.0, out, TOP);
    for i in 0..POINTS {
        let [from, to] = [point(i, STAR), point(i + 3, STAR)];
        // The lines cross each a hair over the last.
        let up = 0.003 * i as f32;
        parts.push(limb(
            &[
                [from[0], from[1] + up, from[2], 0.017],
                [to[0], to[1] + up, to[2], 0.017],
            ],
            [6, 2],
            Coat::Mana,
        ));
        let tall = [0.20, 0.30, 0.15, 0.26][i % 4];
        parts.extend(candle(point(i, STAR + 0.02), tall, None));
    }
    // The stem that holds the rings: a golden root with three tines.
    parts.push(cut_round(
        &[
            (0.26, TOP - 0.02),
            (0.24, TOP + 0.05),
            (0.09, TOP + 0.12),
            (0.055, TOP + 0.30),
            (0.075, TOP + 0.42),
            (0.035, TOP + 0.50),
            (0.0, TOP + 0.62),
        ],
        14,
        [0.0; 3],
        Coat::Gold,
    ));
    for i in 0..3 {
        let turn = TAU * i as f32 / 3.0 + 0.5;
        let on = |out: f32, up: f32, thick: f32| {
            let [x, y, z] = round(turn, out, TOP + up);
            [x, y, z, thick]
        };
        parts.push(limb(
            &[
                on(0.03, 0.40, 0.030),
                on(0.17, 0.42, 0.028),
                on(0.30, 0.54, 0.024),
                on(0.36, 0.70, 0.018),
                on(0.31, 0.80, 0.012),
            ],
            [6, 3],
            Coat::Gold,
        ));
    }
    let sphere = armillary([0.0, TOP + 1.02, 0.0], 0.44, Coat::Violetlight);
    parts.push(lit(sphere, Lamp::Bulb { over: 1.0 }));
    parts.extend(carried(
        open_book(),
        [0.42, 0.22, -1.36],
        quat_y(-0.35),
        0.8,
    ));
    parts.extend(book(
        [-0.72, 0.22, -1.18],
        [0.24, 0.07, 0.32],
        quat_y(0.9),
        Coat::IndigoPaint,
    ));
    parts.extend(book(
        [-0.72, 0.29, -1.18],
        [0.20, 0.06, 0.27],
        quat_y(0.4),
        Coat::Cap,
    ));
    let mut circle = nest(firm(cut_round(&step, 30, [0.0; 3], Coat::Stone)), parts);
    circle.audio = fx::arcane_hum();
    circle
}
