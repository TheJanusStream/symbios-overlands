//! What stands in the gardens of the set (#972): flamingos, clipped box,
//! screens of breeze blocks, parasols, loungers, starbursts, kidneys of water
//! and of lawn, and the sheets cut to an outline that the glass under the
//! roofs is made of.
//!
//! Everything here is drawn round its own foot and set down by [`stood`].

use std::collections::HashMap;
use std::f32::consts::{FRAC_PI_2, TAU};

use crate::catalogue::items::util::{
    boss, carried, cut_round, drum, firm, hoop, id_quat, limb, number, numbers, plus, prim,
    quat_mul, quat_x, quat_y, slab, tipped, turned, worn,
};
use crate::pds::{Fp3, Fp4, Generator, GeneratorKind, SovereignMaterialSettings};

use super::coats::{Coat, breeze_block};

/// `parts`, drawn round the origin with their front to -Z, set down at `at`
/// and turned about Y.
pub(super) fn stood(parts: Vec<Generator>, at: [f32; 3], yaw: f32) -> Vec<Generator> {
    carried(parts, at, quat_y(yaw), 1.0)
}

/// A sheet cut to `outline`, whose corners are shares of its width and
/// height from its lower left: `w` by `h` about `at`, facing the front once
/// turned by `turn`. It is flat, and seen from both sides.
pub(super) fn cutout(
    outline: &[[f32; 2]],
    [w, h]: [f32; 2],
    at: [f32; 3],
    turn: Fp4,
    coat: impl Into<SovereignMaterialSettings>,
) -> Generator {
    let corners: Vec<String> = outline
        .iter()
        .map(|[x, y]| format!("({},{})", number(*x), number(*y)))
        .collect();
    let rules = format!(
        "Lot --> Size({}, 0) Cut\nCut --> Mat(\"A\") Polygon({}) I(\"Sheet\")",
        numbers(&[w, h]),
        corners.join(",")
    );
    let kind = GeneratorKind::Shape {
        grammar_source: rules,
        root_rule: "Lot".to_string(),
        footprint: Fp3([w, 0.0, 0.02]),
        seed: 1,
        materials: HashMap::from([("A".to_string(), coat.into())]),
        round_meshes: Vec::new(),
        // Never drawn: an empty list would say that nobody has thought about
        // what is solid here.
        solid_meshes: vec!["None".to_string()],
    };
    let corner = turned(turn, [-w / 2.0, -h / 2.0, 0.0]);
    prim(kind, plus(at, corner), turn)
}

/// A sheet of glass or of pierced stone `w` by `h` about `at`: flat, its
/// pattern once over it and seen from both sides. A `firm` one stops a
/// visitor.
pub(super) fn sheet(
    [w, h]: [f32; 2],
    at: [f32; 3],
    turn: Fp4,
    card: SovereignMaterialSettings,
    firm: bool,
) -> Generator {
    let size = numbers(&[w, h]);
    let kind = GeneratorKind::Shape {
        grammar_source: format!("Lot --> Size({size}, 0) Mat(\"A\") I(\"Pane\")"),
        root_rule: "Lot".to_string(),
        footprint: Fp3([w, 0.0, 0.02]),
        seed: 1,
        materials: HashMap::from([("A".to_string(), card)]),
        round_meshes: Vec::new(),
        solid_meshes: vec![if firm { "Pane" } else { "None" }.to_string()],
    };
    let corner = turned(turn, [-w / 2.0, -h / 2.0, 0.0]);
    prim(kind, plus(at, corner), turn)
}

/// A sheet `w` by `h` about `at` laid of breeze blocks, each with its ring.
fn blocks([w, h]: [f32; 2], at: [f32; 3], firm: bool) -> Generator {
    let size = numbers(&[w, h]);
    let rules = format!(
        "Lot --> Size({size}, 0) Repeat(Y, 0.56) {{ Row }}\n\
         Row --> Repeat(X, 0.56) {{ Block }}\n\
         Block --> Mat(\"A\") I(\"Pane\")"
    );
    let mut sheet = sheet([w, h], at, id_quat(), breeze_block(), firm);
    if let GeneratorKind::Shape { grammar_source, .. } = &mut sheet.kind {
        *grammar_source = rules;
    }
    sheet
}

/// The kidney of every lawn and pool, seen from above.
const KIDNEY: [[f32; 2]; 15] = [
    [0.02, 0.42],
    [0.08, 0.20],
    [0.21, 0.05],
    [0.37, 0.04],
    [0.50, 0.12],
    [0.63, 0.20],
    [0.77, 0.14],
    [0.90, 0.19],
    [0.99, 0.38],
    [0.98, 0.64],
    [0.86, 0.88],
    [0.66, 0.99],
    [0.44, 0.95],
    [0.24, 0.86],
    [0.08, 0.70],
];

/// How far a kidney's lawn or water lies under the crest of its rim.
const BRIM: f32 = 0.06;

/// A kidney `wide` by `deep` of `coat` in a round white rim whose crest is
/// at `crest`, on a course of stone that reaches into the ground.
pub(super) fn kidney(
    [wide, deep]: [f32; 2],
    [x, z]: [f32; 2],
    crest: f32,
    coat: Coat,
) -> Vec<Generator> {
    // A ring closes where it began, no two of them in one place.
    let ring = |r: f32, y: f32, from: usize| -> Vec<[f32; 4]> {
        let on = |[u, v]: &[f32; 2]| [x + (u - 0.5) * wide, y, z + (v - 0.5) * deep, r];
        let round = KIDNEY.iter().cycle().skip(from);
        round.take(KIDNEY.len() + 1).map(on).collect()
    };
    vec![
        limb(&ring(0.10, crest - 0.10, 0), [8, 3], Coat::White),
        limb(&ring(0.13, crest - 0.28, 7), [8, 3], Coat::Stone),
        cutout(
            &KIDNEY,
            [wide, deep],
            [x, crest - BRIM, z],
            quat_x(FRAC_PI_2),
            coat,
        ),
    ]
}

/// A clipped ball of box on `foot`.
pub(super) fn ball(r: f32, foot: [f32; 3]) -> Generator {
    let at = plus(foot, [0.0, r * 0.92, 0.0]);
    boss([r, r * 0.95, r], [8, 14], at, Coat::Box)
}

/// A ball in a sandstone tub, `r` its own radius.
pub(super) fn tub(r: f32, foot: [f32; 3]) -> Vec<Generator> {
    let [x, y, z] = foot;
    let side = r * 1.7;
    vec![
        firm(slab(
            [side, r * 1.3, side],
            [x, y + r * 0.65, z],
            Coat::Stone,
        )),
        slab(
            [side + 0.06, 0.05, side + 0.06],
            [x, y + r * 1.3, z],
            Coat::White,
        ),
        ball(r, [x, y + r * 1.2, z]),
    ]
}

/// Which way a flamingo holds its head.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Neck {
    High,
    Feeding,
}

/// A garden flamingo of pink plastic on two wires, its head toward +X.
pub(super) fn flamingo(neck: Neck, at: [f32; 3], yaw: f32, size: f32) -> Vec<Generator> {
    let mut path = vec![
        [-0.30, 0.66, 0.0, 0.015],
        [-0.20, 0.655, 0.0, 0.060],
        [-0.06, 0.63, 0.0, 0.105],
        [0.07, 0.63, 0.0, 0.085],
        [0.15, 0.66, 0.0, 0.042],
    ];
    path.extend(match neck {
        Neck::High => [
            [0.23, 0.75, 0.0, 0.030],
            [0.22, 0.87, 0.0, 0.026],
            [0.14, 0.97, 0.0, 0.025],
            [0.16, 1.08, 0.0, 0.028],
            [0.24, 1.10, 0.0, 0.038],
            [0.30, 1.07, 0.0, 0.026],
        ],
        Neck::Feeding => [
            [0.25, 0.72, 0.0, 0.030],
            [0.35, 0.66, 0.0, 0.026],
            [0.38, 0.53, 0.0, 0.025],
            [0.36, 0.40, 0.0, 0.028],
            [0.39, 0.31, 0.0, 0.038],
            [0.38, 0.25, 0.0, 0.026],
        ],
    });
    let bill = match neck {
        Neck::High => [[0.29, 1.07, 0.0, 0.022], [0.37, 1.01, 0.0, 0.011]],
        Neck::Feeding => [[0.38, 0.26, 0.0, 0.022], [0.34, 0.17, 0.0, 0.011]],
    };
    let mut parts = vec![
        limb(&path, [8, 2], Coat::Flamingo),
        limb(&bill, [6, 2], Coat::Dark),
    ];
    for s in [-1.0, 1.0] {
        parts.push(limb(
            &[
                [0.03 * s, 0.0, 0.035 * s, 0.011],
                [-0.01, 0.58, 0.02 * s, 0.011],
            ],
            [5, 2],
            Coat::Iron,
        ));
    }
    carried(parts, at, quat_y(yaw), size)
}

/// The starburst of the decade, facing the front about `at`: long rays and
/// short ones by turns, a disc at its heart, `r` from there to the longest
/// point.
pub(super) fn starburst(r: f32, at: [f32; 3], rays: Coat, heart: Coat) -> Vec<Generator> {
    let thick = (r * 0.035).max(0.011);
    let mut parts: Vec<Generator> = (0..16)
        .map(|i| {
            let turn = TAU * i as f32 / 16.0;
            let long = r * [1.0, 0.52, 0.76, 0.52][i % 4];
            let point = |far: f32| plus(at, [far * turn.sin(), far * turn.cos(), 0.0]);
            let [a, b] = [point(r * 0.08), point(long)];
            limb(
                &[[a[0], a[1], a[2], thick], [b[0], b[1], b[2], thick * 0.3]],
                [5, 2],
                rays,
            )
        })
        .collect();
    let heart = drum(r * 0.17, thick * 3.4, 12, at, heart);
    parts.push(tipped(heart, quat_x(FRAC_PI_2)));
    parts
}

/// A free-standing screen of breeze blocks `w` by `h` on its own curb: two
/// sheets of rings in a white frame, so that one sees into its depth.
pub(super) fn screen(w: f32, h: f32) -> Vec<Generator> {
    const CURB: f32 = 0.24;
    let mut parts = vec![
        firm(slab(
            [w + 0.24, CURB + 0.06, 0.26],
            [0.0, CURB / 2.0 - 0.03, 0.0],
            Coat::Stone,
        )),
        blocks([w, h], [0.0, CURB + h / 2.0, -0.05], true),
        blocks([w, h], [0.0, CURB + h / 2.0, 0.05], false),
        slab(
            [w + 0.28, 0.07, 0.22],
            [0.0, CURB + h + 0.03, 0.0],
            Coat::White,
        ),
    ];
    for s in [-1.0, 1.0] {
        parts.push(firm(slab(
            [0.10, h, 0.17],
            [s * (w / 2.0 + 0.04), CURB + h / 2.0, 0.0],
            Coat::White,
        )));
    }
    parts
}

/// A parasol over a round table with two stools, `r` its reach.
pub(super) fn parasol(r: f32, coat: Coat) -> Vec<Generator> {
    let mut parts = vec![
        firm(drum(0.28, 0.08, 14, [0.0, 0.04, 0.0], Coat::Stone)),
        drum(0.024, 2.47, 8, [0.0, 1.265, 0.0], Coat::White),
        cut_round(
            &[
                (r, 0.0),
                (r * 0.99, 0.02),
                (r * 0.52, 0.30),
                (0.03, 0.46),
                (0.0, 0.50),
            ],
            8,
            [0.0, 2.02, 0.0],
            coat,
        ),
        cut_round(
            &[
                (r * 1.02, -0.16),
                (r * 1.025, -0.15),
                (r * 1.025, 0.02),
                (r * 0.97, 0.05),
            ],
            8,
            [0.0, 2.02, 0.0],
            Coat::White,
        ),
        firm(drum(0.44, 0.045, 18, [0.0, 0.72, 0.0], Coat::White)),
    ];
    for s in [-1.0, 1.0] {
        parts.push(firm(drum(0.17, 0.07, 14, [s * 0.75, 0.45, 0.12 * s], coat)));
        parts.push(drum(0.03, 0.40, 8, [s * 0.75, 0.22, 0.12 * s], Coat::Iron));
        parts.push(drum(
            0.15,
            0.03,
            12,
            [s * 0.75, 0.015, 0.12 * s],
            Coat::Iron,
        ));
    }
    parts
}

/// A lounger with its foot toward -Z, its back raised.
pub(super) fn lounger(coat: Coat) -> Vec<Generator> {
    let back = quat_x(0.75);
    let mut parts = vec![
        firm(worn([0.62, 0.09, 1.15], 0.03, [0.0, 0.34, -0.35], coat)),
        tipped(
            worn([0.62, 0.09, 0.80], 0.03, [0.0, 0.60, 0.49], coat),
            quat_mul(back, quat_x(-1.5)),
        ),
    ];
    for [x, z] in [[-1.0, -0.75], [1.0, -0.75], [-1.0, 0.18], [1.0, 0.18]] {
        parts.push(limb(
            &[[x * 0.24, 0.31, z, 0.017], [x * 0.29, 0.0, z * 1.08, 0.013]],
            [6, 2],
            Coat::Iron,
        ));
    }
    parts
}

/// A beach ball in white and two paints, `r` in radius, lying on `foot`.
pub(super) fn beach_ball(r: f32, foot: [f32; 3], coat: Coat) -> Vec<Generator> {
    let at = plus(foot, [0.0, r, 0.0]);
    let mut parts = vec![boss([r; 3], [8, 14], at, Coat::White)];
    for turn in [0.3, 0.3 + FRAC_PI_2] {
        parts.push(tipped(
            hoop([r * 0.985, (r * 0.045).max(0.010)], [6, 18], at, coat),
            quat_mul(quat_y(turn), quat_x(FRAC_PI_2)),
        ));
    }
    parts
}
