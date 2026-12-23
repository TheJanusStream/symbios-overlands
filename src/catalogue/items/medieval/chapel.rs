//! Chapel - a Medieval secondary building. A parish church limed white: a
//! square tower with a tall blue spire and gilded points, a rose window over
//! its red door, a slated nave with stained lancets between its buttresses,
//! and a round apse under half a cone.

use std::f32::consts::{FRAC_PI_2, PI};

use crate::catalogue::items::util::{
    boss, carried, cut_round, disc, drum, firm, footing, hoop, id_quat, nest, plus, quat_x, quat_y,
    slab, thrown, tipped, turns, worn,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::carpentry::{Roof, bracket, gable, lantern};
use super::coats::{Coat, slates};
use super::heraldry::{Charge, leaf};
use super::stonework::{buttress, corbels, gilded_point, lancet, outward, pointed, spire};

/// The floor, the nave from its west end to its east on X, half its depth,
/// and its walls' top.
const FLOOR: f32 = 0.26;
const NAVE: [f32; 2] = [-1.75, 3.05];
const HALF: f32 = 1.95;
const EAVE: f32 = 3.75;
/// The tower's middle on X, half its width, and its top.
const TOWER: f32 = -3.05;
const WIDE: f32 = 1.42;
const TOP: f32 = 7.35;
/// The apse's radius.
const APSE: f32 = 1.62;

pub struct Chapel;

impl CatalogueEntry for Chapel {
    fn slug(&self) -> &'static str {
        "chapel"
    }
    fn name(&self) -> &'static str {
        "Chapel"
    }
    fn description(&self) -> &'static str {
        "A white parish church: blue spire with gilded points, rose window, stained lancets and a round apse."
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
            clearance: 7.5,
            min_spawn_dist: 34.0,
        }
    }
    /// Leads a settlement of its theme as its landmark (#1783).
    fn leads(&self) -> bool {
        true
    }
    /// High ground, as its kind is built on (#1783).
    fn site(&self) -> crate::catalogue::SitePreference {
        crate::catalogue::SitePreference::Crest
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// A rose window of `radius` on a wall's face: stained glass under six
/// petals of tracery.
fn rose(at: [f32; 3], radius: f32) -> Vec<Generator> {
    let r = radius;
    let ring = |r: f32, thick: f32, x: f32, y: f32, z: f32| {
        tipped(
            hoop([r, thick], [8, 24], plus(at, [x, y, z]), Coat::Dressing),
            quat_x(FRAC_PI_2),
        )
    };
    let mut parts = vec![
        disc(r, 0.08, 28, plus(at, [0.0, 0.0, -0.01]), Coat::Stained),
        ring(r, r * 0.13, 0.0, 0.0, -0.05),
        ring(r * 0.27, r * 0.060, 0.0, 0.0, -0.06),
    ];
    for (_, turn) in turns(6) {
        let [x, y] = [r * 0.62 * turn.cos(), r * 0.62 * turn.sin()];
        parts.push(ring(r * 0.31, r * 0.055, x, y, -0.068));
    }
    parts
}

/// The tower: four walls, the belfry's paired openings, its corners' points
/// and its spire.
fn tower() -> Vec<Generator> {
    let w = WIDE;
    let mid = (TOP + FLOOR) / 2.0;
    let mut parts = vec![
        firm(slab(
            [2.0 * w, TOP - FLOOR + 0.04, 2.0 * w],
            [0.0, mid, 0.0],
            Coat::Lime,
        )),
        firm(worn(
            [2.0 * w + 0.34, 0.75, 2.0 * w + 0.34],
            0.05,
            [0.0, FLOOR + 0.34, 0.0],
            Coat::Ashlar,
        )),
    ];
    for y in [3.95, 5.35] {
        parts.push(slab(
            [2.0 * w + 0.16, 0.13, 2.0 * w + 0.16],
            [0.0, y, 0.0],
            Coat::Dressing,
        ));
    }
    // Dressed corners.
    for e in [-1.0, 1.0] {
        for f in [-1.0, 1.0] {
            parts.push(slab(
                [0.36, TOP - 1.0, 0.36],
                [e * (w - 0.13), 0.98 + (TOP - 1.0) / 2.0, f * (w - 0.13)],
                Coat::Ashlar,
            ));
            let at = [e * (w + 0.02), TOP, f * (w + 0.02)];
            parts.push(slab(
                [0.40, 0.85, 0.40],
                plus(at, [0.0, 0.40, 0.0]),
                Coat::Dressing,
            ));
            parts.push(cut_round(
                &[(0.30, 0.0), (0.27, 0.05), (0.02, 1.0), (0.0, 1.0)],
                4,
                plus(at, [0.0, 0.80, 0.0]),
                slates(0.30),
            ));
            parts.push(gilded_point(plus(at, [0.0, 1.70, 0.0]), 0.50));
        }
    }
    parts.push(firm(slab(
        [2.0 * w + 0.36, 0.26, 2.0 * w + 0.36],
        [0.0, TOP, 0.0],
        Coat::Dressing,
    )));
    // The belfry: two lights to each side, dark, a bell in the front ones.
    for i in 0..4 {
        let mut face = Vec::new();
        for e in [-1.0, 1.0] {
            face.extend(lancet([e * 0.44, 5.62, -w], [0.50, 1.32], Coat::Dark));
        }
        let under = |x: f32| [x, TOP - 0.16, -w];
        for x in [-1.0, -0.5, 0.0, 0.5, 1.0] {
            face.push(boss([0.10, 0.12, 0.13], [7, 10], under(x), Coat::Dressing));
        }
        parts.extend(carried(face, [0.0; 3], quat_y(i as f32 * FRAC_PI_2), 1.0));
    }
    parts.extend(spire([0.0, TOP + 0.10, 0.0], w * 1.10, 5.3, 8));
    parts
}

fn build_tree() -> Generator {
    let [west, east] = NAVE;
    let long = east - west;
    let size = [9.7, 5.6];
    let off = 0.12;
    let floor = firm(worn(
        [size[0], FLOOR + 0.05, size[1]],
        0.06,
        [off, (FLOOR - 0.05) / 2.0, 0.0],
        Coat::Paving,
    ));
    let mut parts = vec![footing(size[0], size[1], [off, 0.0], 7.5)];

    // The nave between its buttresses.
    let mid = (west + east) / 2.0;
    let high = EAVE - FLOOR;
    parts.push(firm(slab(
        [long, high + 0.04, 2.0 * HALF],
        [mid, FLOOR + high / 2.0, 0.0],
        Coat::Lime,
    )));
    parts.push(firm(slab(
        [long + 0.1, 0.40, 2.0 * HALF + 0.20],
        [mid, FLOOR + 0.18, 0.0],
        Coat::Ashlar,
    )));
    parts.push(slab(
        [long + 0.05, 0.18, 2.0 * HALF + 0.22],
        [mid, EAVE - 0.08, 0.0],
        Coat::Dressing,
    ));
    for turn in [0.0, PI] {
        let mut flank = Vec::new();
        for i in 0..3 {
            let x = -1.52 + 1.52 * i as f32;
            flank.extend(lancet(
                [x, FLOOR + 1.05, -HALF],
                [0.66, 2.10],
                Coat::Stained,
            ));
        }
        for i in 0..4 {
            let x = -2.26 + 1.507 * i as f32;
            flank.extend(buttress([x, FLOOR, -HALF], [0.36, 2.95, 0.58]));
        }
        parts.extend(carried(flank, [mid, 0.0, 0.0], quat_y(turn), 1.0));
    }
    let roof = Roof {
        at: [mid, 0.0, 0.0],
        long: long + 0.30,
        run: 2.32,
        rise: 3.10,
        sag: 0.0,
        thick: 0.13,
    }
    .on_walls(HALF, EAVE);
    parts.extend(roof.slopes(Coat::Slate, false));
    parts.push(roof.ridge(0.085, Coat::Lead));
    // Gilded lilies along the ridge.
    let ridge = roof.ridge_at(mid);
    for i in 0..6 {
        let x = west + 0.55 + 0.80 * i as f32;
        parts.push(tipped(
            leaf(
                &[[0.0, 0.0, 0.045], [0.0, 0.14, 0.085], [0.0, 0.40, 0.004]],
                0.4,
                [6, 3],
                Coat::Gold,
            ),
            quat_y(FRAC_PI_2),
        ));
        let last = parts.len() - 1;
        parts[last].transform.translation = crate::pds::Fp3([x, ridge + 0.14, 0.0]);
    }
    // The east gable rises over the apse and bears a gilded cross.
    let peak = ridge - EAVE + 0.30;
    parts.extend(carried(
        vec![gable(
            [2.0 * HALF + 0.30, peak + 0.28, 0.26],
            [0.0; 3],
            Coat::Lime,
        )],
        [east + 0.06, EAVE - 0.02, 0.0],
        quat_y(-FRAC_PI_2),
        1.0,
    ));
    let top = [east + 0.18, EAVE + peak + 0.10, 0.0];
    parts.push(slab(
        [0.09, 0.95, 0.11],
        plus(top, [0.0, 0.45, 0.0]),
        Coat::Gold,
    ));
    parts.push(slab(
        [0.075, 0.10, 0.56],
        plus(top, [0.0, 0.60, 0.0]),
        Coat::Gold,
    ));
    parts.extend(carried(
        rose([0.0, 0.0, 0.0], 0.52),
        [east + 0.20, EAVE + 1.45, 0.0],
        quat_y(-FRAC_PI_2),
        1.0,
    ));

    // The apse, half out of the gable.
    let apse = [east + 0.05, 0.0, 0.0];
    parts.push(firm(drum(
        APSE,
        high - 0.45,
        24,
        plus(apse, [0.0, FLOOR + (high - 0.45) / 2.0, 0.0]),
        Coat::Lime,
    )));
    parts.push(firm(drum(
        APSE + 0.10,
        0.40,
        24,
        plus(apse, [0.0, FLOOR + 0.18, 0.0]),
        Coat::Ashlar,
    )));
    parts.extend(carried(
        corbels(18, APSE, EAVE - 0.46, 0.20, Coat::Dressing),
        apse,
        id_quat(),
        1.0,
    ));
    parts.push(firm(thrown(
        &[
            (APSE * 0.92, 0.0),
            (APSE + 0.26, 0.02),
            (APSE + 0.10, 0.12),
            (APSE * 0.55, 0.92),
            (0.05, 1.75),
            (0.0, 1.75),
        ],
        24,
        plus(apse, [0.0, EAVE - 0.48, 0.0]),
        Coat::Slate,
    )));
    for turn in [-0.95, 0.0, 0.95] {
        parts.extend(carried(
            lancet(
                [0.0, FLOOR + 0.95, -APSE + 0.02],
                [0.52, 1.75],
                Coat::Stained,
            ),
            apse,
            outward(turn),
            1.0,
        ));
    }

    // The tower, its red door and the rose over it.
    parts.extend(carried(tower(), [TOWER, 0.0, 0.0], id_quat(), 1.0));
    let sill = [TOWER, FLOOR, -WIDE - 0.10];
    parts.extend(lancet(
        plus(sill, [0.0, 0.10, -0.02]),
        [1.05, 2.15],
        Coat::Vermilion,
    ));
    parts.extend(pointed(
        [1.75, 2.75],
        0.20,
        plus(sill, [0.0, 0.0, 0.06]),
        Coat::Ashlar,
    ));
    for y in [0.55, 1.25] {
        parts.push(slab(
            [0.96, 0.07, 0.03],
            plus(sill, [0.0, y, -0.065]),
            Coat::Iron,
        ));
    }
    parts.push(tipped(
        hoop(
            [0.075, 0.014],
            [6, 14],
            plus(sill, [0.22, 0.95, -0.08]),
            Coat::Iron,
        ),
        quat_x(FRAC_PI_2 - 0.1),
    ));
    parts.extend(rose([TOWER, 4.62, -WIDE], 0.50));
    parts.extend(carried(
        Charge::Star.of(Coat::Gold),
        [TOWER, 3.42, -WIDE - 0.03],
        id_quat(),
        0.52,
    ));
    for (i, deep) in [(0, 0.95), (1, 0.55)] {
        let y = FLOOR - 0.10 + 0.11 * i as f32;
        parts.push(firm(slab(
            [2.1 - 0.4 * i as f32, 0.20, deep],
            [TOWER, y + 0.06, -WIDE - 0.10 - deep / 2.0],
            Coat::Dressing,
        )));
    }
    let arm = [TOWER + 1.12, 2.75, -WIDE];
    let tip = plus(arm, [0.0, 0.0, -0.52]);
    parts.extend(bracket(arm, tip));
    parts.extend(lantern(plus(tip, [0.0, 0.0, 0.04]), 0.12, 2.1));
    nest(floor, parts)
}
