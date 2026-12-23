//! Well house - a Medieval secondary building. A round kerb of field stones
//! under a little red roof: oak posts with curved knees, a windlass with its
//! rope and bucket over the dark water, a gilded star at the gable.

use std::f32::consts::{FRAC_PI_2, TAU};

use crate::catalogue::items::fx::WaterDrip;
use crate::catalogue::items::util::{
    boss, carried, cut_round, disc, drum, firm, footing_disc, hoop, id_quat, limb, nest, plus,
    quat_y, quat_z, slab, tipped,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::carpentry::{Roof, beam, finial, knee};
use super::coats::Coat;
use super::heraldry::Charge;
use super::stores::{band, bucket};

/// The paving's top, the kerb's outer and inner radius, and its top.
const FLOOR: f32 = 0.22;
const KERB: [f32; 2] = [1.02, 0.74];
const RIM: f32 = 1.04;
/// The posts' half span, and the height of the plates they bear.
const SPAN: f32 = 1.20;
const PLATE: f32 = 2.55;
/// The windlass's height.
const AXLE: f32 = 1.72;

pub struct WellHouse;

impl CatalogueEntry for WellHouse {
    fn slug(&self) -> &'static str {
        "well_house"
    }
    fn name(&self) -> &'static str {
        "Well House"
    }
    fn description(&self) -> &'static str {
        "A draw-well of field stones under a little red-tiled roof, with windlass, bucket and gilded star."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Medieval]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::MEDIEVAL_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 3.0,
            min_spawn_dist: 24.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The windlass: a roller between the posts, its rope wound on it, a crank
/// at one end and the bucket hanging at the kerb's middle.
fn windlass() -> Vec<Generator> {
    let mut parts = vec![tipped(
        drum(0.095, 2.0 * SPAN + 0.30, 12, [0.0, AXLE, 0.0], Coat::Withy),
        quat_z(FRAC_PI_2),
    )];
    for i in 0..7 {
        let x = (i as f32 - 3.0) * 0.052;
        parts.push(tipped(
            hoop([0.108, 0.027], [6, 14], [x, AXLE, 0.0], Coat::Rope),
            quat_z(FRAC_PI_2),
        ));
    }
    let end = SPAN + 0.17;
    parts.push(beam(
        [end, AXLE, 0.0],
        [end, AXLE - 0.34, -0.12],
        [0.05, 0.05],
        Coat::Iron,
    ));
    parts.push(tipped(
        drum(
            0.030,
            0.26,
            8,
            [end + 0.12, AXLE - 0.33, -0.115],
            Coat::Withy,
        ),
        quat_z(FRAC_PI_2),
    ));
    parts.push(drum(0.018, 0.44, 6, [0.0, AXLE - 0.31, -0.11], Coat::Rope));
    parts.extend(carried(
        bucket([0.0; 3], 0.17, Coat::Water),
        [0.0, AXLE - 0.97, -0.11],
        quat_y(0.35),
        1.0,
    ));
    parts
}

fn build_tree() -> Generator {
    let paving = firm(cut_round(
        &[
            (0.0, 0.0),
            (1.72, 0.0),
            (1.72, FLOOR - 0.03),
            (1.68, FLOOR),
            (0.0, FLOOR),
        ],
        16,
        [0.0; 3],
        Coat::Paving,
    ));
    let [out, inside] = KERB;
    let mut parts = vec![footing_disc(1.72, 3.0)];
    // The kerb, open to the water; its cope overlaps it in and out.
    let ring = |out: f32, inside: f32, from: f32, to: f32, coat: Coat| {
        let middle = [0.0, (from + to) / 2.0, 0.0];
        firm(band([out, inside], to - from, 24, middle, coat))
    };
    parts.push(ring(
        out,
        inside,
        FLOOR - 0.02,
        RIM - 0.08,
        Coat::FieldStone,
    ));
    parts.push(ring(
        out + 0.07,
        inside - 0.05,
        RIM - 0.10,
        RIM + 0.03,
        Coat::Dressing,
    ));
    let mut water = drum(inside + 0.05, 0.06, 20, [0.0, RIM - 0.42, 0.0], Coat::Water);
    water.audio = WaterDrip {
        pitch_hz: 1250.0,
        per_sec: 3,
        echo: 0.85,
    }
    .patch();
    parts.push(water);

    // Two posts with a knee to each side bear the plates.
    for e in [-1.0_f32, 1.0] {
        let x = e * SPAN;
        parts.push(firm(slab(
            [0.30, 0.16, 0.34],
            [x, FLOOR + 0.07, 0.0],
            Coat::Dressing,
        )));
        parts.push(firm(slab(
            [0.17, PLATE, 0.19],
            [x, FLOOR + PLATE / 2.0, 0.0],
            Coat::Oak,
        )));
        let mut side = Vec::new();
        for f in [-1.0, 1.0] {
            side.push(knee(
                [f * 0.07, -0.06, 0.0],
                [f, -1.0],
                0.56,
                [0.12, 0.10],
                Coat::Oak,
            ));
        }
        side.push(slab([1.80, 0.16, 0.15], [0.0, 0.0, 0.0], Coat::Oak));
        parts.extend(carried(side, [x, PLATE, 0.0], quat_y(FRAC_PI_2), 1.0));
        // An ivy climbs one post.
        if e < 0.0 {
            parts.push(limb(
                &(0..12)
                    .map(|i| {
                        let t = i as f32 / 11.0;
                        let a = t * 1.6 * TAU;
                        [x + 0.13 * a.cos(), FLOOR + 1.95 * t, 0.14 * a.sin(), 0.018]
                    })
                    .collect::<Vec<_>>(),
                [5, 3],
                Coat::Withy,
            ));
            for i in 0..22 {
                let t = (i as f32 + 0.5) / 22.0;
                let a = t * 1.6 * TAU;
                let r = 0.19 - 0.04 * t;
                let at = [x + r * a.cos(), FLOOR + 1.98 * t, r * a.sin()];
                let size = 0.095 - 0.035 * t;
                parts.push(boss([size, size * 0.8, size], [5, 7], at, Coat::Leaf));
            }
        }
    }
    for z in [-0.72, 0.72] {
        parts.push(slab(
            [2.0 * SPAN + 0.56, 0.13, 0.13],
            [0.0, PLATE + 0.12, z],
            Coat::Oak,
        ));
    }
    parts.extend(windlass());

    // The roof, and the gables under its ends.
    let roof = Roof {
        at: [0.0; 3],
        long: 3.10,
        run: 1.18,
        rise: 1.35,
        sag: 0.09,
        thick: 0.10,
    }
    .on_walls(0.72, PLATE + 0.17);
    parts.extend(roof.slopes(Coat::Tile, false));
    parts.push(roof.ridge(0.075, Coat::Tile));
    parts.extend(roof.barges(Coat::Oak));
    for end in [-1.0, 1.0] {
        parts.extend(roof.gable_end(end, 0.14, [0.76, PLATE + 0.16], Coat::Cream, Coat::Oak));
        let x = end * (roof.long / 2.0 + 0.02);
        parts.push(finial([x, roof.ridge_at(x) + 0.08, 0.0], 0.46, Coat::Gold));
        // A gilded star on a blue round, where the king post meets the collar.
        let mut star = vec![disc(0.27, 0.05, 20, [0.0; 3], Coat::Lapis)];
        star.extend(carried(
            Charge::Star.of(Coat::Gold),
            [0.0, 0.0, -0.035],
            id_quat(),
            0.46,
        ));
        let face = end * (roof.long / 2.0 - 0.04);
        parts.extend(carried(
            star,
            [face, PLATE + 0.70, 0.0],
            quat_y(-end * FRAC_PI_2),
            1.0,
        ));
    }
    // A stone step to stand on, and a second bucket waiting.
    parts.push(firm(slab(
        [0.80, 0.14, 0.40],
        [0.0, FLOOR + 0.06, -1.20],
        Coat::Dressing,
    )));
    parts.extend(bucket(
        plus([1.05, FLOOR, 0.0], [0.0, 0.0, -0.92]),
        0.17,
        Coat::Dark,
    ));
    nest(paving, parts)
}
