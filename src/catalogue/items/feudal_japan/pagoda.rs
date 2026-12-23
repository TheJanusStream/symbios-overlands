//! Pagoda - the Feudal-Japan landmark (#972). Five storeys that draw in as
//! they climb, vermilion on white, brackets under every eave, a railing
//! round every storey, bells at every corner, and a slender bronze finial
//! with nine rings.

use std::f32::consts::TAU;

use crate::catalogue::items::fx::light::{Lamp, lit};
use crate::catalogue::items::util::{
    attach, bind, blade, boss, cut_round, drum, firm, footing, hoop, nest, plus, slab, thrown,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::{Fp3, Generator};
use crate::seeded_defaults::ThemeArchetype;

use super::coats::Coat;
use super::fx;
use super::garden::{Tree, rock};
use super::joinery::{SIDES, bracket, column, lattice, onion, set};
use super::roofs::{Crest, Ends, Roof, Skin, bar};

pub struct Pagoda;

impl CatalogueEntry for Pagoda {
    fn slug(&self) -> &'static str {
        "pagoda"
    }
    fn name(&self) -> &'static str {
        "Pagoda"
    }
    fn description(&self) -> &'static str {
        "Five vermilion storeys under lifted indigo roofs, bells at each corner, a finial of nine rings."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Landmark
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::FeudalJapan]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::FEUDAL_BAND
    }
    fn site(&self) -> crate::catalogue::SitePreference {
        crate::catalogue::SitePreference::Crest
    }

    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 14.0,
            min_spawn_dist: 55.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// Each storey: half its walls' side, how high its walls are, half its
/// eaves' side.
const STOREYS: [[f32; 3]; 5] = [
    [2.90, 3.05, 4.80],
    [2.45, 1.84, 4.34],
    [2.14, 1.76, 3.98],
    [1.86, 1.70, 3.64],
    [1.60, 1.66, 3.34],
];
/// The podium's top.
const PODIUM: f32 = 0.95;
/// How much lower than its walls' head a storey's brackets stand.
const BRACKET: f32 = 0.62;

/// One side of a storey, its wall's foot on the origin's height, `half` from
/// the middle: posts, a door between two green lattices, brackets with their
/// purlin, and on an upper storey its railing.
fn side(k: usize) -> Vec<Generator> {
    let [half, high, _] = STOREYS[k];
    let first = k == 0;
    let red = Coat::Vermilion;
    let size = if first { 0.70 } else { 0.68 };
    let head = high - BRACKET;
    let thick = if first { 0.24 } else { 0.17 };
    let z = -half;
    let mut parts = Vec::new();
    // The corner post on the left stands for both sides.
    for (x, wide) in [
        (-half, thick * 1.2),
        (-half / 3.0, thick),
        (half / 3.0, thick),
    ] {
        parts.push(slab([wide, high, wide], [x, high / 2.0, z], red));
    }
    let rails: &[[f32; 2]] = if first {
        &[[0.10, 0.21], [2.02, 0.17], [2.40, 0.22]]
    } else {
        &[[0.08, 0.15], [head - 0.06, 0.18]]
    };
    for &[y, tall] in rails {
        let out = half + thick * 0.55;
        parts.push(bar(
            [-out, y, z - 0.01],
            [out, y, z - 0.01],
            [thick * 1.05, tall],
            red,
        ));
    }
    // The door, black with gilt studs, and green bars over the dark.
    let bay = 2.0 * half / 3.0 - thick;
    let [sill, top] = if first {
        [0.20, 1.94]
    } else {
        [0.16, head - 0.15]
    };
    let tall = top - sill;
    parts.push(slab(
        [bay, tall, 0.05],
        [0.0, sill + tall / 2.0, z - 0.03],
        Coat::DeepRed,
    ));
    parts.push(slab(
        [0.05, tall - 0.012, 0.09],
        [0.0, sill + tall / 2.0, z - 0.03],
        Coat::Black,
    ));
    for e in [-1.0, 1.0] {
        let x = e * bay * 0.25;
        for r in 0..if first { 4 } else { 2 } {
            let y = sill + tall * (0.16 + if first { 0.225 } else { 0.62 } * r as f32);
            parts.push(slab(
                [bay * 0.40, 0.055, 0.085],
                [x, y, z - 0.03],
                Coat::Gold,
            ));
        }
        let x = e * 2.0 * half / 3.0;
        parts.push(slab(
            [bay, tall, 0.03],
            [x, sill + tall / 2.0, z - 0.012],
            Coat::Dark,
        ));
        let bars = lattice(
            [bay - 0.04, tall],
            if first { 0.115 } else { 0.14 },
            Coat::Lattice,
        );
        parts.extend(set(bars, [x, sill, z - 0.05], 0.0));
    }
    // Brackets, the corner's in the diagonal's place.
    let one = bind(bracket(size, red, Coat::White));
    for x in [-half, -half / 3.0, half / 3.0] {
        parts.extend(set(one.clone(), [x, head + 0.02, z], 0.0));
    }
    let corner = set(one, [-half, head + 0.026, z], TAU / 8.0);
    parts.extend(corner);
    let out = 0.62 * size;
    let y = head + 0.02 + 0.79 * size;
    parts.push(bar(
        [-half - out - 0.2, y, z - out],
        [half + out + 0.2, y, z - out],
        [0.112, 0.10],
        red,
    ));
    if !first {
        parts.extend(balcony(half));
    }
    parts
}

/// One side of the railing round an upper storey, at its walls' feet.
fn balcony(half: f32) -> Vec<Generator> {
    let w = half + 0.62;
    let red = Coat::Vermilion;
    let mut parts = vec![
        slab([2.0 * w + 0.16, 0.13, 0.75], [0.0, 0.01, -w + 0.30], red),
        slab(
            [2.0 * w + 0.18, 0.035, 0.03],
            [0.0, -0.02, -w - 0.078],
            Coat::White,
        ),
    ];
    for (y, thick) in [(0.16, 0.075), (0.33, 0.045), (0.52, 0.075)] {
        parts.push(bar(
            [-w - 0.20, y, -w],
            [w + 0.20, y, -w],
            [thick, thick],
            red,
        ));
    }
    parts.push(bar(
        [-w - 0.18, 0.525, -w],
        [-w - 0.36, 0.60, -w],
        [0.068, 0.066],
        red,
    ));
    parts.push(bar(
        [w + 0.18, 0.525, -w],
        [w + 0.36, 0.60, -w],
        [0.068, 0.066],
        red,
    ));
    let count = 6;
    for i in 0..count {
        let x = w * (2.0 * i as f32 / count as f32 - 1.0);
        let corner = i == 0;
        let (thick, high) = if corner { (0.115, 0.66) } else { (0.06, 0.50) };
        parts.push(slab([thick, high, thick], [x, high / 2.0 + 0.02, -w], red));
        if corner {
            parts.push(slab([0.14, 0.05, 0.14], [x, 0.66, -w], Coat::Gold));
            parts.push(slab([0.085, 0.10, 0.085], [x, 0.72, -w], Coat::Gold));
        }
    }
    parts
}

/// A wind bell under a corner's tip.
fn wind_bell(at: [f32; 3]) -> Vec<Generator> {
    vec![
        slab([0.02, 0.24, 0.02], plus(at, [0.0, -0.04, 0.0]), Coat::Cord),
        slab(
            [0.12, 0.05, 0.12],
            plus(at, [0.0, -0.14, 0.0]),
            Coat::Verdigris,
        ),
        slab(
            [0.15, 0.16, 0.15],
            plus(at, [0.0, -0.24, 0.0]),
            Coat::Verdigris,
        ),
        slab([0.13, 0.13, 0.015], plus(at, [0.0, -0.42, 0.0]), Coat::Gold),
        slab(
            [0.012, 0.10, 0.012],
            plus(at, [0.0, -0.35, 0.0]),
            Coat::Cord,
        ),
    ]
}

/// The finial from the roof's point at `y`: a basin, a bowl and a lotus, nine
/// rings on a mast, four gilt flames, two jewels.
fn finial(y: f32) -> Generator {
    let bronze = Coat::Verdigris;
    let root = slab([0.96, 0.42, 0.96], [0.0, y + 0.10, 0.0], bronze);
    let mut parts = vec![
        slab([1.10, 0.07, 1.10], [0.0, y + 0.33, 0.0], Coat::Gold),
        thrown(
            &[
                (0.0, 0.34),
                (0.40, 0.35),
                (0.36, 0.56),
                (0.16, 0.68),
                (0.0, 0.68),
            ],
            18,
            [0.0, y, 0.0],
            bronze,
        ),
        thrown(
            &[
                (0.0, 0.62),
                (0.14, 0.64),
                (0.40, 0.84),
                (0.44, 0.92),
                (0.18, 0.84),
                (0.0, 0.84),
            ],
            16,
            [0.0, y, 0.0],
            Coat::Gold,
        ),
        cut_round(
            &[(0.0, 0.7), (0.085, 0.7), (0.040, 5.30), (0.0, 5.30)],
            10,
            [0.0, y, 0.0],
            bronze,
        ),
    ];
    for k in 0..9 {
        let up = y + 1.18 + 0.315 * k as f32;
        let r = 0.45 - 0.026 * k as f32;
        parts.push(hoop([r, 0.034], [6, 22], [0.0, up, 0.0], Coat::Gold));
        let hair = 0.002 * k as f32;
        parts.push(cut_round(
            &[
                (0.0, -0.03),
                (0.11, -0.03),
                (0.13, 0.0),
                (0.11, 0.03),
                (0.0, 0.03),
            ],
            10,
            [0.0, up + hair, 0.0],
            bronze,
        ));
    }
    let mut spokes = Vec::new();
    for k in 0..9 {
        let up = y + 1.18 + 0.315 * k as f32;
        let r = 0.45 - 0.026 * k as f32;
        spokes.push(slab([2.0 * r, 0.022, 0.034], [0.0, up, 0.0], bronze));
        spokes.push(slab([0.034, 0.024, 2.0 * r], [0.0, up, 0.0], bronze));
    }
    parts.extend(bind(spokes));
    for k in 0..4 {
        let turn = TAU * (k as f32 + 0.5) / 4.0;
        let run = [
            [0.03, 0.0, 0.03],
            [0.26, 0.16, 0.07],
            [0.20, 0.40, 0.06],
            [0.30, 0.62, 0.035],
            [0.14, 0.88, 0.003],
        ];
        let mut flame = blade(turn, &run, 0.45, [6, 3], Coat::Gold.into());
        flame.transform.translation = Fp3([0.0, y + 3.98, 0.0]);
        parts.push(flame);
    }
    parts.push(boss(
        [0.12, 0.11, 0.12],
        [8, 12],
        [0.0, y + 5.02, 0.0],
        Coat::Gold,
    ));
    parts.push(onion([0.0, y + 5.16, 0.0], 0.115, Coat::Gold));
    nest(root, parts)
}

/// The bell in its frame, beside the steps, its foot at `at`.
fn bell(at: [f32; 3]) -> Vec<Generator> {
    let mut plain = Vec::new();
    for e in [-1.0, 1.0] {
        plain.push(bar(
            plus(at, [e * 0.86, 0.0, 0.0]),
            plus(at, [e * 0.70, 2.30, 0.0]),
            [0.17, 0.17],
            Coat::Vermilion,
        ));
        plain.push(slab(
            [0.42, 0.14, 0.62],
            plus(at, [e * 0.86, 0.05, 0.0]),
            Coat::Stone,
        ));
    }
    plain.push(slab(
        [1.95, 0.15, 0.14],
        plus(at, [0.0, 2.02, 0.0]),
        Coat::Vermilion,
    ));
    plain.push(slab(
        [2.10, 0.20, 0.22],
        plus(at, [0.0, 2.36, 0.0]),
        Coat::Vermilion,
    ));
    plain.push(slab(
        [2.44, 0.07, 0.42],
        plus(at, [0.0, 2.49, 0.0]),
        Coat::Tile,
    ));
    plain.push(slab(
        [2.36, 0.06, 0.20],
        plus(at, [0.0, 2.55, 0.0]),
        Coat::Rib,
    ));
    plain.push(slab(
        [0.09, 0.26, 0.09],
        plus(at, [0.0, 1.85, 0.0]),
        Coat::Black,
    ));
    let mut parts = bind(plain);
    let mut cast = cut_round(
        &[
            (0.0, 0.86),
            (0.40, 0.80),
            (0.42, 0.88),
            (0.385, 0.95),
            (0.375, 1.22),
            (0.39, 1.24),
            (0.39, 1.29),
            (0.365, 1.31),
            (0.34, 1.52),
            (0.355, 1.54),
            (0.345, 1.60),
            (0.27, 1.70),
            (0.0, 1.76),
        ],
        20,
        at,
        Coat::Verdigris,
    );
    cast.audio = fx::temple_bell_ring();
    parts.push(cast);
    parts
}

fn build_tree() -> Generator {
    let wide = 4.30;
    let root = firm(slab(
        [2.0 * wide, PODIUM, 2.0 * wide],
        [0.0, PODIUM / 2.0 - 0.05, 0.0],
        Coat::Blocks,
    ));
    let mut parts = vec![
        footing(2.0 * wide - 0.1, 2.0 * wide - 0.1, [0.0, 0.0], 14.0),
        firm(slab(
            [2.0 * wide + 0.24, 0.13, 2.0 * wide + 0.24],
            [0.0, PODIUM - 0.065, 0.0],
            Coat::Granite,
        )),
    ];
    // Steps to the door.
    for k in 0..3 {
        let top = 0.24 * (k + 1) as f32;
        let z = -wide - 0.12 - 0.36 * (3 - k) as f32;
        parts.push(firm(slab(
            [2.5 - 0.04 * k as f32, top + 0.3, 0.38 + 0.02 * k as f32],
            [0.0, (top - 0.3) / 2.0, z + 0.18],
            Coat::Granite,
        )));
    }
    for e in [-1.0, 1.0] {
        parts.push(firm(slab(
            [0.30, 0.62, 1.24],
            [e * 1.42, 0.18, -wide - 0.70],
            Coat::Stone,
        )));
        let at = [e * 1.42, 0.49, -wide - 1.14];
        parts.push(column([at[0], at[2]], [0.3, 1.30], 0.10, Coat::Vermilion));
        parts.push(onion([at[0], 1.29, at[2]], 0.125, Coat::Gold));
    }
    // The storeys. Each side is one motif, set down four times.
    let mut y = PODIUM;
    for (k, &[half, high, eave]) in STOREYS.iter().enumerate() {
        let next = STOREYS.get(k + 1).map(|s| s[0]);
        parts.push(firm(slab(
            [2.0 * half, high + 0.1, 2.0 * half],
            [0.0, y + high / 2.0 + 0.02, 0.0],
            Coat::White,
        )));
        let one = bind(side(k));
        let mut trim: Vec<Generator> = SIDES
            .iter()
            .enumerate()
            // Two sides lie a hair higher, where they cross the others.
            .flat_map(|(i, &(turn, _))| {
                set(one.clone(), [0.0, y + 0.004 * (i % 2) as f32, 0.0], turn)
            })
            .collect();
        let rise = if next.is_some() { 1.22 } else { 2.15 };
        let roof = Roof {
            run: next.map_or(eave, |next| eave - next + 0.08),
            straight: if next.is_some() { 0.62 } else { 0.50 },
            lift: 0.50 + 0.03 * eave,
            reach: eave * 0.72,
            skin: Skin::Tiles(0.40),
            frame: Coat::Vermilion,
            tips: Coat::White,
            crest: Crest::None,
            ..Roof::tiled([eave, eave], rise, Ends::Hip, eave - half)
        };
        let eaves = roof.eaves(y + high);
        for (x, z) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            let out = eave - 0.10;
            trim.extend(wind_bell([x * out, eaves + roof.lift - 0.26, z * out]));
        }
        parts.extend(bind(trim));
        parts.push(roof.on([0.0, y + high, 0.0]));
        y = eaves + rise + if next.is_some() { 0.14 } else { 0.0 };
    }
    parts.push(finial(y - 0.12));
    // Two lanterns of bronze hang by the door.
    for e in [-1.0, 1.0] {
        let at = [e * 1.50, PODIUM + 1.78, -STOREYS[0][0] - 0.62];
        parts.push(lit(
            drum(0.115, 0.26, 6, at, Coat::Lantern),
            Lamp::Flame { over: 1.8 },
        ));
        parts.push(cut_round(
            &[
                (0.0, 0.13),
                (0.22, 0.13),
                (0.23, 0.16),
                (0.08, 0.26),
                (0.03, 0.34),
                (0.0, 0.34),
            ],
            6,
            at,
            Coat::Verdigris,
        ));
        parts.push(cut_round(
            &[(0.0, -0.19), (0.09, -0.19), (0.16, -0.12), (0.0, -0.12)],
            6,
            at,
            Coat::Verdigris,
        ));
        parts.extend(bind(vec![
            bar(
                plus(at, [0.0, 0.3, 0.0]),
                plus(at, [0.0, 0.62, 0.0]),
                [0.02, 0.02],
                Coat::Cord,
            ),
            bar(
                plus(at, [0.0, 0.62, -0.05]),
                plus(at, [0.0, 0.62, 0.62]),
                [0.07, 0.07],
                Coat::Vermilion,
            ),
        ]));
    }
    parts.extend(bell([4.9, 0.0, -6.1]));
    // A cherry beside it, moss and stones round its foot.
    parts.extend(Tree::Cherry.planted([-6.0, 0.0, -5.3], 1.0, 1.55, 9));
    parts.push(rock(
        [-5.2, 0.05, -6.0],
        [0.55, 0.32, 0.42],
        0.3,
        Coat::Granite,
    ));
    parts.push(rock(
        [-6.7, 0.02, -6.1],
        [0.70, 0.18, 0.55],
        1.4,
        Coat::Moss,
    ));
    let mut root = nest(root, bind(parts));
    attach(
        &mut root,
        fx::falling_petals([-5.6, 5.2, -4.9], 0x9A60_DA11),
    );
    root
}
