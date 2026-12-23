//! Wind turbine - a Solarpunk secondary that leads a settlement on its high
//! ground. A tulip that turns: a trunk of laminated larch wound about by ash
//! ribs that open into a calyx, and above it, on an upright axle, four petals
//! of coloured glass twisted into one bud that catches the wind from any
//! side. Two kites fly from its foot.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use crate::catalogue::items::util::{
    assemble, bind, boss, carried, cut_round, drum, firm, footing_disc, hoop, id_quat, limb, plus,
    prim, quat_mul, quat_x, quat_y, quat_z, round, steady, strut, thrown, turned, turning, turns,
    windblown,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::{Fp, Fp2, Fp3, Generator, GeneratorKind, PrimCommon, TortureParams};
use crate::seeded_defaults::ThemeArchetype;

use super::coats::{Coat, Glass, TURQUOISE};
use super::fx;
use super::joinery::{cutout, whorl};
use super::plants::{Garden, Plant, outward};

pub struct WindTurbine;

const CLEARANCE: f32 = 6.0;

impl CatalogueEntry for WindTurbine {
    fn slug(&self) -> &'static str {
        "wind_turbine"
    }
    fn name(&self) -> &'static str {
        "Wind Turbine"
    }
    fn description(&self) -> &'static str {
        "Tulip of twisted solar glass that turns on a trunk of larch, with kites at its foot."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    /// Leads a settlement of its theme as its landmark (#1783).
    fn leads(&self) -> bool {
        true
    }
    /// High ground, as its kind is built on (#1783).
    fn site(&self) -> crate::catalogue::SitePreference {
        crate::catalogue::SitePreference::Crest
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Solarpunk]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::SOLAR_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: CLEARANCE,
            min_spawn_dist: 46.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The bud: from where to where it stands, its half width before it narrows
/// to both ends, and how far it twists on the way up.
const BUD: [f32; 2] = [6.7, 14.2];
const HALF: f32 = 1.62;
const TWIST: f32 = 2.5;
const NARROWS: [f32; 2] = [0.62, 0.62];
const BULGE: f32 = 0.42;

/// How far out a petal's edge is at the share `t` of the bud's height.
fn edge(t: f32) -> f32 {
    HALF * ((1.0 - NARROWS[1] * t) * (1.0 - NARROWS[0] * (1.0 - t)) + BULGE * (PI * t).sin())
}

fn build_tree() -> Generator {
    let mut parts = vec![footing_disc(2.55, CLEARANCE)];
    // A round bed, and the trunk that rises out of it.
    parts.push(firm(cut_round(
        &[
            (0.0, 0.0),
            (2.62, 0.0),
            (2.68, 0.24),
            (2.56, 0.46),
            (2.36, 0.46),
            (2.30, 0.30),
            (0.0, 0.30),
        ],
        36,
        [0.0; 3],
        Coat::Mosaic(TURQUOISE),
    )));
    parts.push(drum(2.34, 0.10, 32, [0.0, 0.29, 0.0], Coat::Sod));
    parts.push(firm(thrown(
        &[
            (0.0, 0.2),
            (1.02, 0.2),
            (0.74, 0.9),
            (0.52, 2.0),
            (0.40, 3.6),
            (0.34, 5.2),
            (0.40, 6.0),
            (0.62, 6.45),
            (0.0, 6.45),
        ],
        22,
        [0.0; 3],
        Coat::Boards,
    )));
    // Five ribs wind up the trunk and open into the calyx.
    let trunk = |y: f32| match y {
        y if y < 0.9 => 1.02 - 0.40 * (y - 0.2),
        y if y < 2.0 => 0.74 - 0.20 * (y - 0.9),
        y if y < 3.6 => 0.52 - 0.075 * (y - 2.0),
        _ => 0.40 - 0.03 * (y - 3.6),
    };
    for (_, a) in turns(5) {
        let mut rib: Vec<[f32; 4]> = (0..=9)
            .map(|i| {
                let y = 0.25 + 5.35 * i as f32 / 9.0;
                let [x, y, z] = round(a + 0.42 * y, trunk(y) + 0.03, y);
                [x, y, z, 0.085 - 0.004 * i as f32]
            })
            .collect();
        for (y, out, thick) in [
            (6.15, 0.66, 0.050),
            (6.60, 1.12, 0.045),
            (7.10, 1.50, 0.036),
            (7.55, 1.62, 0.028),
            (7.80, 1.52, 0.020),
        ] {
            let [x, y, z] = round(a + 0.42 * 5.6 + 0.16 * (y - 5.6), out, y);
            rib.push([x, y, z, thick]);
        }
        parts.push(limb(&rib, [7, 3], Coat::Ash));
    }
    // Sepals of leaf-green glass between the ribs.
    let sepals = whorl(
        5,
        2.35 + 0.9 + PI / 5.0,
        &[
            [0.36, 0.0, 0.030],
            [0.78, 0.30, 0.048],
            [1.18, 0.72, 0.040],
            [1.52, 1.25, 0.003],
        ],
        11.0,
        &[Coat::Cells(Glass::Leaf)],
    );
    parts.extend(carried(sepals, [0.0, 6.10, 0.0], id_quat(), 1.0));
    parts.push(hoop([0.47, 0.055], [8, 24], [0.0, 2.35, 0.0], Coat::Coral));
    parts.push(hoop(
        [0.385, 0.045],
        [8, 24],
        [0.0, 4.30, 0.0],
        Coat::Turquoise,
    ));
    keeper(&mut parts);
    parts.push(bud());
    parts.extend(kites());

    let mut bed = Garden::new(31);
    for (i, a) in turns(20) {
        let turn = outward(a);
        bed = match i % 4 {
            0 => bed.with(Plant::Fern(1.05), round(a, 1.70, 0.33), turn),
            1 => bed.with(Plant::Nasturtium(7.0), round(a, 2.28, 0.40), turn),
            2 => bed.with(Plant::Lavender(1.4), round(a, 1.95, 0.33), turn),
            _ => bed.with(Plant::Tuft(1.6), round(a, 1.75, 0.33), turn),
        };
    }
    for (a, h) in [
        (0.25_f32, 2.2),
        (0.55, 1.8),
        (2.75, 2.4),
        (3.05, 2.0),
        (1.6, 2.1),
    ] {
        bed = bed.with(Plant::Sunflower(h), round(a, 1.45, 0.32), outward(a));
    }
    bed = bed.with(Plant::Butterfly(1.2), [-1.2, 1.3, -2.2], 20.0);
    parts.push(bed.grown());
    assemble(parts)
}

/// The keeper's door in the trunk's foot, and a round window over it.
fn keeper(parts: &mut Vec<Generator>) {
    let leaf = [
        [0.30, 0.0],
        [0.34, 0.75],
        [0.28, 1.15],
        [0.0, 1.62],
        [-0.28, 1.15],
        [-0.34, 0.75],
        [-0.30, 0.0],
    ];
    let lean = quat_x(-0.20);
    parts.push(cutout(&leaf, [0.0, 0.32, -0.99], lean, Coat::Turquoise));
    let on = |x: f32, y: f32, z: f32| plus([0.0, 0.32, -0.99], turned(lean, [x, y, z]));
    let frame: Vec<[f32; 4]> = leaf
        .iter()
        .map(|&[x, y]| {
            let [x, y, z] = on(1.12 * x, 1.03 * y, -0.01);
            [x, y, z, 0.05]
        })
        .collect();
    parts.push(limb(&frame, [6, 4], Coat::Ash));
    parts.push(boss(
        [0.035; 3],
        [6, 8],
        on(0.18, 0.70, -0.03),
        Coat::Copper,
    ));
    // Two steps through the bed.
    parts.push(firm(drum(0.46, 0.44, 14, [0.0, 0.16, -1.58], Coat::Lime)));
    parts.push(firm(drum(0.52, 0.30, 14, [0.05, 0.10, -2.75], Coat::Lime)));
    let mut at = |y: f32, z: f32| {
        parts.push(crate::catalogue::items::util::disc(
            0.17,
            0.10,
            14,
            [0.0, y, z],
            Coat::Ash,
        ));
        parts.push(crate::catalogue::items::util::disc(
            0.125,
            0.13,
            12,
            [0.0, y, z],
            Coat::Pane(Glass::Amber),
        ));
    };
    at(2.95, -0.44);
    at(5.05, -0.33);
}

/// The bud on its axle: two crossed sheets of glass, twisted, with a rib of
/// ash along each of their four edges. It turns about the upright.
fn bud() -> Generator {
    let tall = BUD[1] - BUD[0];
    let middle = (BUD[0] + BUD[1]) / 2.0;
    let mut petals = Vec::new();
    for (k, glass) in [Glass::Amber, Glass::Sky].into_iter().enumerate() {
        let start = FRAC_PI_2 * k as f32;
        let sheet = GeneratorKind::Cuboid {
            size: Fp3([2.0 * HALF, tall, 0.045]),
            common: PrimCommon {
                torture: TortureParams {
                    twist: Fp(TWIST),
                    taper: Fp2([NARROWS[1], 0.0]),
                    taper_bottom: Fp2([NARROWS[0], 0.0]),
                    bulge: Fp2([BULGE, 0.0]),
                    ..Default::default()
                },
                ..PrimCommon::with_material(Coat::Cells(glass).into())
            },
        };
        // A turn about Y takes X toward -Z; the twist takes it toward Z.
        petals.push(prim(sheet, [0.0, middle, 0.0], quat_y(-start)));
        for side in [0.0, PI] {
            let rim: Vec<[f32; 4]> = (0..=12)
                .map(|i| {
                    let t = i as f32 / 12.0;
                    let [x, y, z] = round(start + side + TWIST * t, edge(t), BUD[0] + tall * t);
                    [x, y, z, 0.050 - 0.018 * (2.0 * t - 1.0).abs()]
                })
                .collect();
            petals.push(limb(&rim, [6, 4], Coat::Ash));
        }
    }
    // The tip: a coral pistil and its stamens.
    petals.push(thrown(
        &[
            (0.0, 0.0),
            (0.16, 0.0),
            (0.09, 0.35),
            (0.05, 0.85),
            (0.11, 1.0),
            (0.0, 1.12),
        ],
        12,
        [0.0, BUD[1] - 0.12, 0.0],
        Coat::Coral,
    ));
    for (_, a) in turns(4) {
        petals.push(limb(
            &[
                extend(round(a, 0.10, BUD[1] - 0.1), 0.026),
                extend(round(a, 0.34, BUD[1] + 0.35), 0.020),
                extend(round(a, 0.60, BUD[1] + 0.55), 0.016),
                extend(round(a, 0.74, BUD[1] + 0.42), 0.030),
            ],
            [5, 3],
            Coat::Saffron,
        ));
    }
    let mut axle = drum(
        0.12,
        tall + 0.7,
        12,
        [0.0, middle - 0.15, 0.0],
        Coat::Copper,
    );
    axle.audio = fx::rotor_whoosh();
    turning(axle, [0.0, 1.0, 0.0], steady(34.0), petals)
}

fn extend([x, y, z]: [f32; 3], thick: f32) -> [f32; 4] {
    [x, y, z, thick]
}

/// Two kites on their strings; the wind rocks each about its peg.
fn kites() -> Vec<Generator> {
    let mut out = Vec::new();
    for (peg, up, face, coats) in [
        (
            [-3.3, 0.30, -1.6],
            [-1.3, 7.6, -1.5],
            0.35,
            [Coat::Coral, Coat::Saffron],
        ),
        (
            [3.4, 0.30, -0.6],
            [1.5, 6.0, -1.7],
            -0.4,
            [Coat::Turquoise, Coat::Lime],
        ),
    ] {
        let at = plus(peg, up);
        let turn = quat_mul(quat_y(face), quat_x(0.75));
        let on = |x: f32, y: f32| plus(at, turned(turn, [x, y, 0.0]));
        let mut kite = vec![
            strut(peg, at, 0.010, 4, Coat::Lime.into()),
            cutout(
                &[[0.0, 0.85], [-0.62, 0.15], [0.0, -0.75]],
                at,
                turn,
                coats[0],
            ),
            cutout(
                &[[0.0, 0.85], [0.62, 0.15], [0.0, -0.75]],
                at,
                turn,
                coats[1],
            ),
        ];
        kite.extend(bind(vec![
            strut(on(0.0, 0.87), on(0.0, -0.77), 0.016, 5, Coat::Honey.into()),
            strut(
                on(-0.64, 0.15),
                on(0.64, 0.15),
                0.014,
                5,
                Coat::Honey.into(),
            ),
        ]));
        // The tail, with its bows.
        let tail: Vec<[f32; 4]> = (0..=9)
            .map(|i| {
                let t = i as f32 / 9.0;
                let [x, y, z] = on(0.18 * (t * TAU * 1.2).sin(), -0.75);
                [x + 0.15 * t, y - 1.55 * t, z + 0.55 * t, 0.011]
            })
            .collect();
        for i in [2, 4, 6, 8] {
            let [x, y, z, _] = tail[i];
            kite.push(cutout(
                &[[-0.13, 0.07], [0.13, -0.07], [0.13, 0.07], [-0.13, -0.07]],
                [x, y, z],
                quat_mul(quat_y(face), quat_z(0.2)),
                coats[(i / 2) % 2],
            ));
        }
        kite.push(limb(&tail, [4, 2], Coat::Honey));
        let peg = drum(0.05, 0.62, 7, [peg[0], 0.28, peg[2]], Coat::Bog);
        out.push(turning(peg, [0.0, 0.0, 1.0], windblown(7.0), kite));
    }
    out
}
