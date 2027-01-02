//! Nectar Parlour - an Alien-Organic secondary building one walks into
//! (#2174). A flower that closed over a room: nine ivory ribs hold nine bays
//! of beetle shell, violet petals lie over them for a roof, and where a bay
//! is open a thin skin with veins in it is the window. Its door is six
//! petals that fold aside for who comes. Within it is pale, as the inside of
//! a shell is; nine long petals line it from the floor to the crown and
//! breathe, slowly, and out of the crown hangs the blossom that fills the
//! basin in the middle, drop by drop.
//!
//! What it pours is kept behind the bar, in a comb.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use crate::items::indoors::{OVER, Opening, Wall, burning, keeper, massed, pane, row, stoop};
use crate::items::util::{
    boss, carried, cushion, drum, footing_disc, hoop, id_quat, limb, nest, plus, quat_mul, quat_x,
    quat_y, quat_z, seat, thrown, tipped, turned, turning, window_card,
};
use crate::making::Emitter;
use crate::making::bind_tight;
use crate::making::light::{Lamp, lit_at};
use crate::making::wrought::{P, Wrought, arc};
use crate::pds::{
    EmitterShape, Fp, Fp3, Generator, ParticleBlendMode, SovereignMaterialSettings,
    SovereignSoftDiscConfig, SovereignTextureConfig, SpinTerm,
};
use crate::seeded::ThemeArchetype;
use crate::{CatalogueEntry, Footprint, StructureRole};

use super::fx;
use super::growth::{
    self, Coil, blade, breathing, egg, finish, firm, lamp, planted, round, wing_case,
};

type Draw = Wrought<Coat>;

pub struct NectarParlour;

impl CatalogueEntry for NectarParlour {
    fn slug(&self) -> &'static str {
        "nectar_parlour"
    }
    fn name(&self) -> &'static str {
        "Nectar Parlour"
    }
    fn description(&self) -> &'static str {
        "A flower closed over a room: petals for a door, walls that breathe, and nectar that drips into a basin."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::AlienOrganic]
    }
    fn prosperity_band(&self) -> crate::seeded::ProsperityBand {
        super::ORGANIC_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: CLEARANCE,
            min_spawn_dist: 24.0,
        }
    }
    fn walk_in(&self) -> Option<f32> {
        Some(FLOOR - OVER)
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

const CLEARANCE: f32 = 6.0;
/// The floor over the ground. Heights are over the floor from here on.
const FLOOR: f32 = 0.32;
/// How many bays it has, and the turn from one to the next.
const BAYS: usize = 9;
const STEP: f32 = TAU / BAYS as f32;
/// From the middle to the face of each wall, how wide each is (one that
/// fills its corner), how thick and how high.
const OUT: f32 = 3.95;
const WIDE: f32 = 2.872;
const THICK: f32 = 0.22;
const TALL: f32 = 2.90;
/// How far its ground goes round them.
const SOLE: f32 = 4.90;

const DOOR: Opening = Opening::door(0.0, 1.50, 2.56);
const EYE: Opening = Opening::window(0.0, 1.96, [0.78, 2.30]);

/// The bays with a skin for a window; the two behind the bar and the two
/// with a settee have none.
const OPEN: [usize; 4] = [1, 3, 6, 8];
const SETTEES: [usize; 2] = [2, 7];
const BAR: [usize; 2] = [4, 5];

/// What the parlour is finished in where it is not one of the colony's own
/// surfaces: enamel outside, mother-of-pearl within.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Coat {
    /// The shell of the walls, light in its seams.
    Shell,
    /// The pale inside, its darker petals, and the floor.
    Pearl,
    Lilac,
    Mauve,
    /// A cushion.
    Rose,
    /// Horn and rib.
    Ivory,
    /// Enamel: violet, deep blue, sea green.
    Violet,
    Indigo,
    Sea,
    /// What holds the nectar, and the nectar: new, ripe and old.
    Wax,
    Nectar,
    Ripe,
    Old,
    /// Living light.
    Lamp,
}

impl From<Coat> for SovereignMaterialSettings {
    fn from(coat: Coat) -> Self {
        let wet = |color: [f32; 3], glow: [f32; 3], strength: f32| SovereignMaterialSettings {
            emission_color: Fp3(glow),
            emission_strength: Fp(strength),
            ..finish(color, 0.16, 0.0)
        };
        match coat {
            Coat::Shell => growth::Veins {
                scale: 0.55,
                width: 0.07,
                power: 0.85,
                ..growth::Veins::SEAMS
            }
            .material(),
            Coat::Pearl => finish([0.80, 0.76, 0.78], 0.70, 0.0),
            Coat::Lilac => finish([0.62, 0.51, 0.70], 0.70, 0.0),
            Coat::Mauve => finish([0.30, 0.21, 0.40], 0.55, 0.0),
            Coat::Rose => finish([0.52, 0.12, 0.28], 0.70, 0.0),
            Coat::Ivory => finish([0.74, 0.64, 0.47], 0.45, 0.0),
            Coat::Violet => finish([0.27, 0.10, 0.42], 0.34, 0.25),
            Coat::Indigo => finish([0.075, 0.11, 0.33], 0.34, 0.30),
            Coat::Sea => finish([0.035, 0.25, 0.28], 0.34, 0.30),
            Coat::Wax => finish([0.62, 0.50, 0.42], 0.55, 0.0),
            Coat::Nectar => wet([0.90, 0.26, 0.42], [1.0, 0.16, 0.36], 0.55),
            Coat::Ripe => wet([0.80, 0.13, 0.30], [1.0, 0.10, 0.30], 0.42),
            Coat::Old => wet([0.48, 0.06, 0.26], [0.9, 0.06, 0.30], 0.30),
            Coat::Lamp => lamp(),
        }
    }
}

/// What is drawn before bay `k` as if it were the front one, its face at the
/// origin and the room toward +Z. The front is 0.
fn walled(k: usize, parts: Vec<Generator>) -> Vec<Generator> {
    let turn = STEP * k as f32;
    carried(
        parts,
        [-OUT * turn.sin(), 0.0, -OUT * turn.cos()],
        quat_y(turn),
        1.0,
    )
}

/// Which way bay `k` lies, as a [`blade`] counts turns.
fn way(k: f32) -> f32 {
    -FRAC_PI_2 - STEP * k
}

/// An eye's outline round its middle.
fn eye([half, tall]: [f32; 2], n: usize) -> Vec<P> {
    (0..n)
        .map(|i| {
            let (s, c) = (TAU * i as f32 / n as f32).sin_cos();
            [half * c, tall * s]
        })
        .collect()
}

/// The window of a bay: a rolled lip round an eye, the skin in it and the
/// veins that carry it.
fn skin() -> Vec<Generator> {
    let [wide, tall] = EYE.size();
    let [half, up] = [wide / 2.0, tall / 2.0];
    let at = EYE.middle();
    let mut w = Draw::new();
    // What the hole has too much at its corners.
    for e in [-1.0, 1.0] {
        for f in [-1.0, 1.0] {
            let corner = [[1.03, 1.04], [0.24, 1.04], [0.68, 0.70], [1.03, 0.20]];
            let line = corner.map(|[x, y]| [e * half * x, f * up * y]);
            // Two halves, for it is hollow; mirrored, they run the other way.
            for mut half in [[0, 1, 2], [0, 2, 3]] {
                if e * f < 0.0 {
                    half.reverse();
                }
                let piece = half.map(|i| line[i]);
                w.sheet(Coat::Indigo, &piece, -0.008);
                w.sheet(Coat::Pearl, &piece, THICK + 0.008);
            }
        }
    }
    // The lip: a ring laid up and drawn out to the eye.
    let mut lip = tipped(
        hoop([up - 0.01, 0.075], [8, 40], at, Coat::Ivory),
        quat_x(FRAC_PI_2),
    );
    lip.transform.translation.0[2] = THICK / 2.0;
    lip.transform.scale = Fp3([(half - 0.01) / (up - 0.01), 1.95, 1.0]);
    // A rib along the eye, and five pairs of veins that leave it.
    let mid: Vec<P> = (0..=8)
        .map(|i| {
            let t = i as f32 / 4.0 - 1.0;
            [half * t, 0.07 * (PI * t).sin()]
        })
        .collect();
    w.strap(Coat::Ivory, &mid, [0.050, 0.016], 0.03, THICK / 2.0);
    for i in 0..5 {
        let x = -0.70 + 0.32 * i as f32;
        let y = 0.07 * (PI * x / half).sin();
        for f in [-1.0, 1.0] {
            let end = x + 0.34;
            let rim = up * (1.0 - (end / half).powi(2)).max(0.0).sqrt();
            w.strap(
                Coat::Ivory,
                &[
                    [x, y],
                    [x + 0.10, y + f * 0.24],
                    [x + 0.20, y + f * 0.45 * (rim / up + 0.2)],
                    [end, f * rim],
                ],
                [0.030, 0.012],
                0.022,
                THICK / 2.0,
            );
        }
    }
    vec![
        w.part(at, id_quat()),
        lip,
        pane(
            plus(at, [0.0, 0.0, THICK / 2.0]),
            [wide - 0.02, tall - 0.02],
            window_card([0.10, 0.30, 0.32], 1, 1, 0.01, 0.0),
        ),
    ]
}

/// The nine walls, violet shell without and pearl within.
fn walls() -> Vec<Generator> {
    let foot = FLOOR - 0.03;
    let mut parts = Vec::new();
    for k in 0..BAYS {
        let openings: &[Opening] = match k {
            0 => &[DOOR],
            _ if OPEN.contains(&k) => &[EYE],
            _ => &[],
        };
        let mut wall = Wall {
            wide: WIDE,
            // No two that meet in a corner end in one plane.
            tall: TALL + 0.03 - 0.006 * (k % 2) as f32,
            thick: THICK,
            openings,
        }
        .of(Coat::Shell, Coat::Pearl);
        if OPEN.contains(&k) {
            wall.extend(skin());
        }
        parts.extend(walled(k, carried(wall, [0.0, foot, 0.0], id_quat(), 1.0)));
    }
    parts
}

/// A wing case that grows up from the origin with its face to the front,
/// `tall` high and `half` wide to either side of the crease down its middle.
fn case(coat: Coat, tall: f32, half: f32) -> Draw {
    const SIDE: [P; 8] = [
        [0.0, 0.0],
        [0.42, 0.06],
        [0.80, 0.24],
        [1.0, 0.46],
        [0.94, 0.66],
        [0.66, 0.84],
        [0.28, 0.96],
        [0.0, 1.0],
    ];
    let mut w = Draw::new();
    for e in [-1.0, 1.0] {
        let mut line: Vec<P> = SIDE.map(|[x, y]| [e * half * x, tall * y]).to_vec();
        if e < 0.0 {
            line.reverse();
        }
        // The crease stands out to the front.
        w.sheet_turned(coat, &line, [0.0; 3], quat_y(-e * 0.30));
    }
    w
}

/// The enamel of the `i`th of a row.
fn enamel(i: usize) -> Coat {
    [Coat::Violet, Coat::Indigo, Coat::Sea][i % 3]
}

/// The wing cases on the walls, in rows that lie over one another: each
/// hangs by its foot and lifts at its tip.
fn cases() -> Vec<Generator> {
    let mut parts = Vec::new();
    for k in 1..BAYS {
        // From how high down, how many, and whether there is a row at all
        // where there is a window.
        let mut w = Draw::new();
        for (j, (high, tall, n)) in [(1.02, 1.10, 4), (1.92, 1.22, 3), (2.78, 1.26, 4)]
            .into_iter()
            .enumerate()
        {
            if OPEN.contains(&k) && j > 0 {
                continue;
            }
            let high = if OPEN.contains(&k) { 0.72 } else { high };
            let tall = if OPEN.contains(&k) { 0.80 } else { tall };
            for (i, x) in row(n, 2.56 / n as f32).enumerate() {
                let hang = quat_mul(quat_x(0.20), quat_z(PI));
                w.set(
                    &case(enamel(i + j + k), tall, 1.42 / n as f32),
                    [x, high, -0.055 - 0.008 * (i % 2) as f32],
                    hang,
                );
            }
        }
        parts.extend(walled(k, vec![w.part([0.0, FLOOR, 0.0], id_quat())]));
    }
    parts
}

/// The ribs: each springs from the ground before a corner, follows the wall
/// and the roof, and ends in a horn over the crown.
fn ribs() -> Vec<Generator> {
    (0..BAYS)
        .map(|k| {
            let turn = way(k as f32 + 0.5);
            let g = if k % 2 == 0 { 1.0 } else { 0.93 };
            let rib = [
                (4.98, -0.35, 0.17),
                (4.86, 0.50, 0.155),
                (4.62, 1.60, 0.135),
                (4.60, 2.60, 0.125),
                (4.20, 3.38, 0.115),
                (3.10, 4.14, 0.105),
                (1.95, 4.78, 0.090),
                (1.25, 5.45, 0.070),
                (1.12 * g, 6.05 * g, 0.045),
                (1.42 * g, 6.70 * g, 0.0),
            ]
            .map(|(out, y, thick)| {
                let [x, y, z] = round(turn, out, FLOOR + y);
                [x, y, z, thick]
            });
            limb(&rib, [9, 4], Coat::Ivory)
        })
        .collect()
}

/// The roof: a shell of plum, lined with pearl, and over it the petals, a
/// great one to each bay and a narrow one under each rib.
fn roof() -> Vec<Generator> {
    let up = |outline: &[(f32, f32)]| -> Vec<(f32, f32)> {
        outline.iter().map(|&(r, y)| (r, FLOOR + y)).collect()
    };
    let mut parts = vec![
        // Each is closed over the room, or it would be capped at its rim.
        firm(thrown(
            &up(&[
                (0.0, 4.52),
                (1.0, 4.37),
                (2.0, 4.02),
                (3.0, 3.52),
                (3.74, 2.98),
                (3.96, 2.68),
                (4.52, 2.62),
                (4.55, 2.72),
                (4.25, 3.02),
                (3.40, 3.62),
                (2.30, 4.22),
                (1.30, 4.66),
                (0.70, 4.86),
                (0.0, 4.92),
            ]),
            36,
            [0.0; 3],
            Coat::Shell,
        )),
        thrown(
            &up(&[
                (0.0, 4.46),
                (1.0, 4.30),
                (2.0, 3.95),
                (3.0, 3.44),
                (3.72, 2.90),
                // Behind the walls it ends, lower than their corners see.
                (4.08, 2.48),
                (4.14, 2.50),
                (3.74, 2.93),
                (3.0, 3.47),
                (2.0, 3.98),
                (1.0, 4.33),
                (0.0, 4.49),
            ]),
            36,
            [0.0; 3],
            Coat::Lilac,
        ),
    ];
    for k in 0..BAYS {
        // The front one is lifted higher, over the door.
        let lift = if k == 0 { 0.26 } else { 0.0 };
        let great = [
            [0.72, 4.98, 0.040],
            [1.70, 4.72, 0.075],
            [2.95, 4.10, 0.095],
            [4.05, 3.34 + 0.3 * lift, 0.088],
            [4.78, 2.84 + lift, 0.060],
            [5.30, 2.86 + 1.4 * lift, 0.0],
        ]
        .map(|[out, y, thick]| [out, FLOOR + y, thick]);
        let hue = [Coat::Violet, Coat::Indigo, Coat::Violet, Coat::Sea][k % 4];
        parts.push(blade(way(k as f32), &great, 12.2, [12, 4], hue.into()));
        let narrow = [
            [0.80, 4.90, 0.030],
            [2.30, 4.36, 0.060],
            [3.70, 3.50, 0.072],
            [4.55, 2.74, 0.050],
            [4.90, 2.44, 0.0],
        ]
        .map(|[out, y, thick]| [out, FLOOR + y, thick]);
        parts.push(blade(
            way(k as f32 + 0.5),
            &narrow,
            9.0,
            [10, 3],
            wing_case(k),
        ));
    }
    // The crown: a drop of light in the ring of horns.
    let drop = thrown(
        &[
            (0.0, 0.0),
            (0.42, 0.06),
            (0.60, 0.34),
            (0.56, 0.66),
            (0.34, 1.02),
            (0.12, 1.34),
            (0.0, 1.52),
        ],
        18,
        [0.0, FLOOR + 4.78, 0.0],
        growth::Veins {
            scale: 0.5,
            ..growth::Veins::STAR
        }
        .material(),
    );
    parts.push(breathing(drop, 0.05, 7.0, 180.0));
    parts
}

/// Where a petal of the door is hung: how far from the middle, how long it
/// is, and the height of each with the way it folds, 1 up and -1 down.
const PIVOT: f32 = 1.13;
const LONG: f32 = 1.26;
const PETALS: [([f32; 2], f32); 6] = [
    ([-1.0, 0.42], 1.0),
    ([1.0, 0.58], 1.0),
    ([-1.0, 1.20], 1.0),
    ([1.0, 1.38], -1.0),
    ([-1.0, 1.98], -1.0),
    ([1.0, 2.18], -1.0),
];

/// The door: a lip round the way in, and six petals before it, three to
/// either side, each of which turns aside about its own foot.
fn door() -> Vec<Generator> {
    let side = [
        [0.87, -0.06],
        [0.90, 0.60],
        [0.90, 1.30],
        [0.82, 1.92],
        [0.54, 2.46],
    ];
    let mid = THICK / 2.0;
    let whole: Vec<[f32; 4]> = (side.iter().map(|&[x, y]| [-x, y, mid, 0.15]))
        .chain([[0.0, 2.67, mid, 0.15]])
        .chain(side.iter().rev().map(|&[x, y]| [x, y, mid, 0.15]))
        .collect();
    let mut parts = vec![limb(&whole, [10, 4], Coat::Ivory)];
    let mut w = Draw::new();
    for e in [-1.0, 1.0] {
        let mut line = vec![[e * 0.78, 2.58], [e * 0.28, 2.58], [e * 0.78, 1.90]];
        if e < 0.0 {
            line.reverse();
        }
        w.sheet(Coat::Indigo, &line, -0.008);
        w.sheet(Coat::Pearl, &line, THICK + 0.008);
    }
    parts.push(w.here());
    let mut stalks = Draw::new();
    for (i, ([e, y], fold)) in PETALS.into_iter().enumerate() {
        let z = -0.075 - 0.036 * i as f32;
        let hinge = [e * PIVOT, y, z];
        // Each on a stalk of its own, as long as it stands off the wall.
        stalks.rod(Coat::Ivory, [hinge[0], y, 0.02], hinge, 0.034, 0.0);
        let run = [
            [-0.06, 0.0, 0.010],
            [0.20, 0.010, 0.022],
            [0.62, 0.026, 0.031],
            [0.98, 0.014, 0.026],
            [LONG, 0.0, 0.0],
        ];
        let turn = if e < 0.0 { 0.0 } else { PI };
        let hue = [Coat::Violet, Coat::Sea, Coat::Indigo][i % 3];
        let petal = blade(turn, &run, 16.4, [12, 4], hue.into());
        let petal = planted(petal, hinge, quat_x(-FRAC_PI_2));
        // Its middle rib, a thread of light.
        let along = |x: f32| [hinge[0] - e * x, y, z - 0.060];
        let mut rib = Draw::new();
        rib.rod(Coat::Lamp, along(0.16), along(0.98), 0.010, 0.5);
        parts.push(turning(
            boss([0.075, 0.075, 0.05], [8, 12], hinge, Coat::Ivory),
            [0.0, 0.0, 1.0],
            SpinTerm::Opens {
                turn: Fp(-e * fold * 97.0),
                near: Fp(2.3),
            },
            vec![petal, rib.here()],
        ));
    }
    parts.push(stalks.here());
    carried(parts, [0.0, FLOOR, -OUT], id_quat(), 1.0)
}

/// What lines the room: nine petals from the floor to the crown, a thread of
/// light up each, and they breathe. What breathes is never solid.
fn lining() -> Vec<Generator> {
    let run = [
        [3.80, 0.0, 0.15],
        [3.84, 0.9, 0.12],
        [3.82, 2.0, 0.15],
        [3.62, 2.72, 0.30],
        [3.00, 3.28, 0.47],
        [2.05, 3.76, 0.44],
        [1.10, 4.08, 0.26],
        [0.40, 4.24, 0.09],
    ];
    let mut one = Draw::new();
    one.petal(Coat::Pearl, &run);
    let thread: Vec<[f32; 4]> = run
        .iter()
        .map(|&[out, y, _]| [out - 0.030, y - 0.02, 0.0, 0.014])
        .collect();
    one.cane(Coat::Lamp, &thread);
    let mut all = Draw::new();
    // Before the corners, one of which lies a half step from the front.
    all.round(&one, BAYS, FRAC_PI_2 - STEP / 2.0);
    let mut all = breathing(all.part([0.0, FLOOR, 0.0], id_quat()), 0.014, 7.0, 0.0);
    if let Some(swell) = &mut all.swell {
        swell.weights = Fp3([1.0, 0.0, 1.0]);
    }
    vec![all]
}

/// The blossom that hangs from the crown, open downward, its heart full of
/// nectar.
fn blossom() -> Vec<Generator> {
    let [x, _, z] = BASIN;
    let top = 3.30;
    let stem = [
        [0.0, 4.50, 0.0, 0.085],
        [0.10, 4.05, 0.05, 0.060],
        [x + 0.05, 3.65, z * 0.8, 0.050],
        [x, top - 0.02, z, 0.085],
    ];
    let heart = thrown(
        &[
            (0.0, -0.74),
            (0.06, -0.66),
            (0.15, -0.50),
            (0.20, -0.32),
            (0.15, -0.12),
            (0.06, 0.0),
            (0.0, 0.02),
        ],
        16,
        [x, top, z],
        SovereignMaterialSettings {
            emission_color: Fp3([1.0, 0.72, 0.56]),
            emission_strength: Fp(1.6),
            ..finish([0.98, 0.66, 0.54], 0.2, 0.0)
        },
    );
    let mut parts = vec![
        limb(&stem, [8, 4], Coat::Sea),
        lit_at(heart, Lamp::Bulb { over: 2.3 }, [x, top - 0.95, z]),
    ];
    for (ring, n, out, down, hue) in [
        (0, 5, 0.62, 0.66, Coat::Lilac),
        (1, 5, 0.94, 0.30, Coat::Violet),
    ] {
        for i in 0..n {
            let turn = TAU * (i as f32 + 0.5 * ring as f32) / n as f32 + 0.3;
            let run = [
                [0.03, 0.02, 0.020],
                [0.20, -0.06 * down, 0.034],
                [0.62 * out, -0.55 * down, 0.040],
                [0.88 * out, -0.95 * down, 0.026],
                [1.08 * out, -0.98 * down, 0.0],
            ];
            parts.push(planted(
                blade(turn, &run, 6.4, [10, 4], hue.into()),
                [x, top, z],
                id_quat(),
            ));
        }
    }
    parts
}

/// The basin: its middle on X and Z, and the height of its rim between them.
const BASIN: [f32; 3] = [0.0, 0.46, -0.40];

/// The basin the blossom drips into, a cup of petals round it and light
/// under its rim; and the drops.
fn basin() -> Vec<Generator> {
    let [x, high, z] = BASIN;
    let r = 0.74;
    let foot = [x, 0.0, z];
    let mut parts = vec![
        firm(thrown(
            &[
                (0.40, -0.02),
                (0.46, 0.10),
                (r * 0.90, high * 0.62),
                (r, high * 0.95),
                (r * 0.97, high),
                (r * 0.90, high * 0.97),
                (r * 0.82, high * 0.70),
                (0.0, high * 0.60),
            ],
            32,
            foot,
            Coat::Pearl,
        )),
        drum(r * 0.90, 0.03, 32, [x, high * 0.86, z], Coat::Old),
    ];
    // The rings a drop has left on it.
    let mut w = Draw::new();
    for (r, wide) in [(0.14, 0.035), (0.33, 0.026), (0.54, 0.018)] {
        let mut ring = Draw::new();
        ring.annulus(Coat::Nectar, [r, wide, 0.012], 24, 0.0);
        w.set(&ring, [x, high * 0.86 + 0.014, z], quat_x(FRAC_PI_2));
    }
    parts.push(w.here());
    // The cup it stands in.
    let mut w = Draw::new();
    for i in 0..10 {
        let turn = quat_y(TAU * i as f32 / 10.0);
        let size = 0.46 + 0.05 * (i % 2) as f32;
        let out = turned(turn, [0.0, 0.0, -0.44]);
        w.set(
            &case(enamel(i % 2 * 2), size, 0.24),
            out,
            quat_mul(turn, quat_x(-0.72)),
        );
    }
    parts.push(w.part(foot, id_quat()));
    parts.push(
        Emitter {
            shape: EmitterShape::Box {
                half_extents: Fp3([0.02, 0.01, 0.02]),
            },
            rate: 1.6,
            burst: 0,
            max: 6,
            life: (0.62, 0.66),
            speed: (0.0, 0.02),
            gravity: 1.0,
            accel: [0.0; 3],
            drag: 0.0,
            size: (0.055, 0.045),
            start_color: [1.0, 0.45, 0.55, 1.0],
            end_color: [1.0, 0.35, 0.50, 1.0],
            blend: ParticleBlendMode::Additive,
            sprite: SovereignTextureConfig::SoftDisc(SovereignSoftDiscConfig {
                seed: 0x0EC7,
                color_core: Fp3([1.0, 0.75, 0.78]),
                color_halo: Fp3([1.0, 0.25, 0.42]),
                ..Default::default()
            }),
        }
        .at([x, 2.52, z], 0x0EC7),
    );
    parts
}

/// A round cap on a stem, as a mushroom is: `high` to the top of a cap of
/// `radius`.
fn cap([x, z]: [f32; 2], radius: f32, high: f32, hue: Coat) -> Vec<Generator> {
    vec![
        thrown(
            &[
                (0.0, 0.0),
                (radius * 0.66, 0.0),
                (radius * 0.42, 0.05),
                (0.045, high * 0.40),
                (0.055, high * 0.78),
                (radius * 0.80, high - 0.07),
                (0.0, high - 0.05),
            ],
            14,
            [x, 0.0, z],
            Coat::Ivory,
        ),
        firm(cushion(
            [radius, 0.045, radius],
            [0.55, 1.0],
            [6, 20],
            [x, high - 0.045, z],
            hue,
        )),
    ]
}

/// A cup to drink nectar from: a bud on a stem, full.
fn cup(full: Coat) -> Draw {
    let mut w = Draw::new();
    w.drum(
        Coat::Ivory,
        [0.035, 0.010],
        [0.0, 0.005, 0.0],
        id_quat(),
        0.3,
    );
    w.drum(
        Coat::Ivory,
        [0.008, 0.07],
        [0.0, 0.045, 0.0],
        id_quat(),
        0.0,
    );
    w.drum(full, [0.040, 0.075], [0.0, 0.115, 0.0], quat_x(PI), 0.45);
    w.drum(
        Coat::Ivory,
        [0.043, 0.010],
        [0.0, 0.155, 0.0],
        id_quat(),
        0.0,
    );
    w
}

/// A settee that grew along a wall, with the table before it: drawn with the
/// wall behind it at z = 0 and the room toward -Z.
fn settee() -> Vec<Generator> {
    let mut parts = vec![firm(cushion(
        [1.12, 0.17, 0.27],
        [0.55, 0.45],
        [8, 26],
        [0.0, 0.17, -0.29],
        Coat::Indigo,
    ))];
    let mut w = Draw::new();
    for (i, x) in row(3, 0.70).enumerate() {
        let hue = [Coat::Rose, Coat::Lilac, Coat::Rose][i];
        for (r, high) in [(0.285, 0.060), (0.255, 0.090)] {
            w.drum(hue, [r, high], [x, 0.395, -0.30], id_quat(), 0.0);
        }
        // The petal one leans on.
        let run = [
            [0.10, 0.34, 0.040],
            [0.10, 0.62, 0.060],
            [0.06, 0.92, 0.052],
            [0.02, 1.14, 0.020],
            [0.07, 1.22, 0.0],
        ];
        parts.push(planted(
            blade(-FRAC_PI_2, &run, 5.6, [10, 4], hue.into()),
            [x, 0.0, 0.0],
            id_quat(),
        ));
    }
    parts.push(seat([0.0, 0.44, -0.32], 3));
    parts.extend(cap([0.0, -1.18], 0.36, 0.58, Coat::Pearl));
    w.set(&cup(Coat::Nectar), [-0.17, 0.58, -1.10], id_quat());
    w.set(&cup(Coat::Ripe), [0.15, 0.58, -1.25], id_quat());
    parts.push(w.here());
    parts
}

/// A chair like a tulip, which looks to -Z.
fn tulip(at: [f32; 2], turn: f32, hue: Coat) -> Vec<Generator> {
    let mut parts = vec![
        thrown(
            &[
                (0.0, 0.0),
                (0.20, 0.0),
                (0.10, 0.05),
                (0.06, 0.20),
                (0.24, 0.36),
                (0.0, 0.36),
            ],
            14,
            [0.0; 3],
            Coat::Ivory,
        ),
        firm(cushion(
            [0.26, 0.055, 0.25],
            [0.6, 0.7],
            [6, 18],
            [0.0, 0.385, 0.0],
            Coat::Pearl,
        )),
        seat([0.0, 0.44, -0.02], 1),
    ];
    // Five petals hold whoever sits in it.
    let mut w = Draw::new();
    for (i, off) in row(5, 0.56).enumerate() {
        let tall = [0.34, 0.50, 0.62, 0.50, 0.34][i];
        let round = quat_y(PI + off);
        w.set(
            &case(hue, tall, 0.145),
            plus([0.0, 0.34, 0.0], turned(round, [0.0, 0.0, -0.245])),
            quat_mul(round, quat_x(-0.20)),
        );
    }
    parts.push(w.here());
    carried(parts, [at[0], 0.0, at[1]], quat_y(turn), 1.0)
}

/// The bar: a long bean of pearl on a cup of petals, three stools before it
/// and the comb on the two walls behind.
fn bar() -> Vec<Generator> {
    let z = 1.92;
    let mut parts = vec![
        firm(cushion(
            [1.22, 0.50, 0.20],
            [0.35, 0.7],
            [10, 28],
            [0.0, 0.50, z],
            Coat::Indigo,
        )),
        firm(cushion(
            [1.46, 0.040, 0.34],
            [0.4, 0.85],
            [6, 36],
            [0.0, 1.03, z],
            Coat::Pearl,
        )),
    ];
    let mut w = Draw::new();
    for (i, x) in row(8, 0.31).enumerate() {
        let tall = 0.88 + 0.07 * (i % 2) as f32;
        w.set(
            &case(enamel(i % 2 * 2), tall, 0.20),
            [x, 0.0, z - 0.17],
            quat_x(-0.10),
        );
    }
    parts.push(w.here());
    for (x, hue) in [
        (-0.80, Coat::Lilac),
        (0.0, Coat::Violet),
        (0.80, Coat::Lilac),
    ] {
        parts.extend(cap([x, z - 0.66], 0.20, 0.72, hue));
        parts.push(tipped(seat([x, 0.72, z - 0.66], 1), quat_y(PI)));
    }
    let mut w = Draw::new();
    for (i, (x, dz)) in [(-1.05, 0.05), (-0.92, -0.10), (-0.80, 0.07), (0.55, -0.08)]
        .into_iter()
        .enumerate()
    {
        let full = [Coat::Nectar, Coat::Ripe, Coat::Old][i % 3];
        w.set(&cup(full), [x, 1.07, z + dz], id_quat());
    }
    parts.push(w.here());
    // The great flask it is poured from.
    parts.push(thrown(
        &[
            (0.0, 0.0),
            (0.10, 0.01),
            (0.17, 0.10),
            (0.16, 0.20),
            (0.07, 0.32),
            (0.045, 0.44),
            (0.075, 0.50),
            (0.0, 0.47),
        ],
        18,
        [1.0, 1.065, z + 0.02],
        Coat::Nectar,
    ));
    parts
}

/// The comb on a wall behind the bar, drawn with the wall at z = 0 and the
/// room toward -Z: cells of wax, most of them full.
fn comb(salt: usize) -> Vec<Generator> {
    const R: f32 = 0.165;
    let six = |r: f32| arc([0.0; 2], r, [0.0, TAU * 5.0 / 6.0], 6);
    let cell = |full: Option<Coat>| {
        let mut w = Draw::new();
        w.ring(Coat::Wax, &six(R * 0.87), 0.026, 0.13, -0.065);
        w.sheet(Coat::Wax, &six(R * 0.995), -0.012);
        w.sheet(full.unwrap_or(Coat::Mauve), &six(R * 0.86), -0.085);
        w
    };
    let mut w = Draw::new();
    let (dx, dy) = (R * 1.5, R * 3.0_f32.sqrt());
    for i in 0..7_i32 {
        let x = dx * (i - 3) as f32;
        let n = [3, 4, 5, 4, 5, 4, 3][i as usize];
        for j in 0..n {
            let y = 1.72 + dy * (j as f32 - (n - 1) as f32 / 2.0);
            let full = match (i as usize * 3 + j * 5 + salt) % 7 {
                0 | 3 | 5 => Some(Coat::Nectar),
                1 | 4 => Some(Coat::Ripe),
                2 => Some(Coat::Old),
                _ => None,
            };
            w.set(&cell(full), [x, y, 0.0], id_quat());
        }
    }
    vec![w.here()]
}

/// Stalks with a bead of light at each end, out of a cup of leaves.
fn stalks(at: [f32; 2], salt: f32, light: Option<Lamp>) -> Vec<Generator> {
    let mut w = Draw::new();
    let mut leaf = Draw::new();
    leaf.petal(
        Coat::Sea,
        &[[0.02, 0.0, 0.05], [0.14, 0.22, 0.08], [0.32, 0.34, 0.0]],
    );
    w.round(&leaf, 6, salt);
    for i in 0..5 {
        let turn = salt + 1.257 * i as f32;
        let tall = 0.75 + 0.17 * ((i * 2) % 5) as f32;
        let path = [(0.02, 0.0), (0.05, 0.5), (0.11, 0.88), (0.20, 1.0)]
            .map(|(out, up)| round(turn, out * (1.0 + 0.3 * tall), up * tall));
        for pair in path.windows(2) {
            w.rod(Coat::Sea, pair[0], pair[1], 0.012, 0.0);
        }
        let [x, y, z] = path[3];
        w.drum(Coat::Lamp, [0.045, 0.085], [x, y, z], id_quat(), 0.5);
    }
    let mut parts = vec![w.part([at[0], 0.0, at[1]], id_quat())];
    if let Some(light) = light {
        // One bud at the foot carries it for the five.
        let bud = boss(
            [0.05, 0.07, 0.05],
            [8, 10],
            [at[0], 0.14, at[1]],
            Coat::Lamp,
        );
        parts.push(lit_at(bud, light, [at[0], 1.5, at[1]]));
    }
    parts
}

fn furniture() -> Vec<Generator> {
    let mut parts = lining();
    parts = carried(parts, [0.0, -FLOOR, 0.0], id_quat(), 1.0);
    parts.extend(blossom());
    parts.extend(basin());
    parts.extend(bar());
    // Against a wall, the room toward -Z.
    let against = |k: usize, what: Vec<Generator>| {
        walled(k, carried(what, [0.0, 0.0, THICK], quat_y(PI), 1.0))
    };
    for k in SETTEES {
        parts.extend(against(k, settee()));
    }
    for (k, hue) in [(3, Coat::Violet), (6, Coat::Sea)] {
        let mut pair = tulip([-0.66, -0.62], 0.55, hue);
        pair.extend(tulip([0.66, -0.62], -0.55, hue));
        pair.extend(cap([0.0, -0.95], 0.25, 0.60, Coat::Pearl));
        pair.push(cup(Coat::Nectar).part([0.05, 0.60, -0.92], id_quat()));
        parts.extend(against(k, pair));
    }
    for k in BAR {
        parts.extend(against(k, comb(k)));
    }
    for k in [1, 8] {
        let light = (k == 1).then_some(Lamp::Bulb { over: 1.6 });
        parts.extend(against(k, stalks([0.0, -0.40], k as f32, light)));
    }
    // The floor: nine long leaves of pearl laid in it.
    let mut one = Draw::new();
    let lens: Vec<P> = eye([1.15, 0.34], 12);
    one.sheet_turned(Coat::Lilac, &lens, [2.35, 0.009, 0.0], quat_x(FRAC_PI_2));
    let mut w = Draw::new();
    w.round(&one, BAYS, FRAC_PI_2);
    parts.push(w.here());
    burning(parts)
}

/// What grows before the house: a fiddlehead with a hanging flower for a
/// lamp, eggs in their cups, stalks of light, a seat.
fn garden() -> Vec<Generator> {
    let mut parts = Vec::new();
    let coil = Coil {
        foot: [1.95, 0.0, -4.62],
        height: 2.75,
        radius: 0.30,
        rolls: 1.3,
        tight: 0.75,
        thick: [0.095, 0.026],
        turn: PI + 0.25,
        lean: 0.20,
    };
    parts.push(growth::vine(&coil.path(), [8, 3], Coat::Sea.into()));
    parts.push(growth::bell(
        [1.42, 2.62, -4.50],
        [0.24, 0.36],
        1.30,
        Coat::Violet.into(),
        Some(Lamp::Bulb { over: 2.3 }),
    ));
    for (i, (turn, out, size)) in [
        (way(-1.15), 4.55, 0.30),
        (way(-1.32), 4.72, 0.21),
        (way(3.5), 4.60, 0.32),
    ]
    .into_iter()
    .enumerate()
    {
        let foot = round(turn, out, 0.24);
        let skin = if i % 2 == 0 {
            growth::veined()
        } else {
            growth::brood()
        };
        let young = planted(egg(size, size * 2.4, 14, skin), foot, id_quat());
        parts.push(breathing(young, 0.025, 4.8, 70.0 * i as f32));
        let mut cup = Draw::new();
        for k in 0..5 {
            let round = quat_y(TAU * k as f32 / 5.0 + i as f32);
            cup.set(
                &case(
                    enamel(i + k),
                    size * (1.35 + 0.1 * (k % 2) as f32),
                    size * 0.66,
                ),
                turned(round, [0.0, 0.0, -size * 0.72]),
                quat_mul(round, quat_x(-0.34)),
            );
        }
        parts.push(cup.part(foot, id_quat()));
    }
    parts
}

fn build_tree() -> Generator {
    let sole = firm(drum(
        SOLE,
        FLOOR + 0.05,
        36,
        [0.0, (FLOOR - 0.05) / 2.0, 0.0],
        Coat::Mauve,
    ));
    let mut parts = vec![
        footing_disc(SOLE - 0.05, CLEARANCE),
        firm(tipped(
            drum(4.0, 0.02, 9, [0.0, FLOOR + 0.002, 0.0], Coat::Mauve),
            quat_y(0.0),
        )),
    ];
    parts.extend(carried(
        stoop(FLOOR, 1.7, Coat::Mauve),
        [0.0, 0.0, -SOLE + 0.04],
        id_quat(),
        1.0,
    ));
    parts.extend(walls());
    parts.extend(cases());
    parts.extend(ribs());
    parts.extend(door());
    parts.extend(roof());
    parts.extend(garden());
    parts.extend(carried(
        furniture(),
        [0.0, FLOOR + 0.012, 0.0],
        id_quat(),
        1.0,
    ));
    parts.push(keeper(
        [0.0, FLOOR, 2.85],
        1.0,
        ThemeArchetype::AlienOrganic,
        0x0EC7,
    ));
    parts.push(fx::spore_drift([0.0, FLOOR + 5.2, 0.0], 0x0EC7));
    nest(sole, bind_tight(massed(parts)))
}
