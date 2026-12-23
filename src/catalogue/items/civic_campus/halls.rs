//! What the university town's free-standing halls share (#972): a building
//! raised by the street's own rules, the flags it stands on, and the things
//! that stand about it - lamp posts, benches, bushes in tubs, piles of books
//! as high as a person, pumpkins.
//!
//! A hall is one `Shape` node in the street's palette
//! ([`street_college`](super::street_college)), so its walls, sashes and
//! domes are the streets' own, at the record cost of its rules; what a hand
//! would have made - owls, bells, figures, lanterns - is real parts round it.

use crate::catalogue::items::street::{OPENINGS, statements};
use crate::catalogue::items::util::{
    blob_ellipsoid, blob_group, boss, carried, cushion, cut_round, firm, footing, id_quat, limb,
    nest, prim, quat_y, slab, thrown, turned, turns,
};
use crate::pds::{Fp3, Generator, GeneratorKind};

use super::coats::Coat;
use super::emblems::{lantern, owl};
use super::street_college::materials;

/// The meshes the shared rules turn, and the ones a visitor walks into.
const ROUND: [&str; 2] = ["Disc", "Tube"];
const SOLID: [&str; 8] = [
    "Disc", "Door", "Pane", "Rail", "Roof", "Trim", "Tube", "Wall",
];

/// `rules` raised on a lot of `[frontage, depth]`, its middle over the
/// origin and its front to -Z. The rules start at `Lot`, whose origin is the
/// lot's corner; along a front face x runs from +X to -X.
pub(super) fn raised(rules: &str, [frontage, depth]: [f32; 2], seed: u64) -> Generator {
    let grammar_source = statements(rules)
        .into_iter()
        .chain(OPENINGS.iter().map(|rule| rule.to_string()))
        .collect::<Vec<_>>()
        .join("\n");
    let mut palette = materials();
    palette.retain(|slot, _| grammar_source.contains(&format!("Mat(\"{slot}\"")));
    let drawn = |meshes: &[&str]| {
        meshes
            .iter()
            .filter(|mesh| grammar_source.contains(&format!("I(\"{mesh}\")")))
            .map(|mesh| mesh.to_string())
            .collect()
    };
    let (round_meshes, solid_meshes) = (drawn(&ROUND), drawn(&SOLID));
    let mut building = Generator::from_kind(GeneratorKind::Shape {
        grammar_source,
        root_rule: "Lot".to_string(),
        footprint: Fp3([frontage, 0.0, depth]),
        seed,
        materials: palette,
        round_meshes,
        solid_meshes,
    });
    building.transform.translation = Fp3([-frontage / 2.0, 0.0, -depth / 2.0]);
    building
}

/// `parts` on a floor of York stone `[width, depth]` about `[x, z]`, its top
/// [`FLOOR`] over the ground, with a footing under it for a slope that falls away
/// within `clearance`.
pub(super) fn on_flags(
    [w, d]: [f32; 2],
    [x, z]: [f32; 2],
    clearance: f32,
    parts: Vec<Generator>,
) -> Generator {
    let floor = firm(slab([w, 0.24, d], [x, FLOOR - 0.12, z], Coat::Flags));
    let under = footing(w - 0.3, d - 0.3, [x, z], clearance);
    nest(floor, [vec![under], parts].concat())
}

/// The height of a floor of flags over the ground (m): over the top of the
/// footing, which would show through a lower one.
pub(super) const FLOOR: f32 = 0.18;

/// A lantern on an iron post, `high` to its foot, standing at `at` and
/// lighting the ground `over` metres below it.
pub(super) fn lamp_post(at: [f32; 3], high: f32, over: f32) -> Vec<Generator> {
    let post = firm(cut_round(
        &[
            (0.0, 0.0),
            (0.17, 0.0),
            (0.17, 0.08),
            (0.09, 0.16),
            (0.075, 0.42),
            (0.045, 0.50),
            (0.035, high - 0.14),
            (0.07, high - 0.10),
            (0.07, high - 0.05),
            (0.03, high),
            (0.0, high),
        ],
        10,
        at,
        Coat::Iron,
    ));
    let mut parts = vec![post];
    parts.extend(carried(
        lantern(Coat::Iron, Some(over)),
        [at[0], at[1] + high - 0.02, at[2]],
        id_quat(),
        1.25,
    ));
    parts
}

/// A white bench on iron feet, 1.7 m long, its front to -Z before `turn`.
pub(super) fn bench(at: [f32; 3], turn: f32) -> Vec<Generator> {
    let mut parts: Vec<Generator> = (0..3)
        .map(|i| {
            firm(slab(
                [1.7, 0.045, 0.13],
                [0.0, 0.46, -0.17 + 0.16 * i as f32],
                Coat::White,
            ))
        })
        .collect();
    for i in 0..2 {
        parts.push(slab(
            [1.7, 0.12, 0.04],
            [0.0, 0.68 + 0.18 * i as f32, 0.24 + 0.03 * i as f32],
            Coat::White,
        ));
    }
    for e in [-1.0_f32, 1.0] {
        let x = e * 0.74;
        parts.push(limb(
            &[
                [x, 0.0, -0.24, 0.022],
                [x, 0.42, -0.20, 0.022],
                [x, 0.43, 0.18, 0.022],
                [x, 0.94, 0.31, 0.018],
            ],
            [5, 3],
            Coat::Iron,
        ));
        parts.push(limb(
            &[[x, 0.0, 0.26, 0.022], [x, 0.42, 0.16, 0.022]],
            [5, 2],
            Coat::Iron,
        ));
    }
    carried(parts, at, quat_y(turn), 1.0)
}

/// What grows in a tub whose rim lies 0.55 m above `at`: a hedge clipped to a
/// cone, or in any other coat a dome of flowers of that colour over their
/// leaves.
pub(super) fn planted(at: [f32; 3], coat: Coat) -> Vec<Generator> {
    let cone = (0..7).map(|i| {
        let i = i as f32;
        let [x, _, z] = turned(quat_y(i * 2.4), [0.20, 0.0, 0.0]);
        let out = 1.0 - 0.14 * i;
        blob_ellipsoid(
            [x * out, 0.70 + 0.10 * i, z * out],
            [0.27 - 0.025 * i; 3],
            0.05,
        )
    });
    // Flowers at even angles from the crown down, as a sunflower sets its
    // seeds.
    let flowers = (0..16).map(|i| {
        let down = (i as f32 + 0.5) / 16.0;
        let [x, _, z] = turned(quat_y(i as f32 * 2.4), [0.41 * down.sqrt(), 0.0, 0.0]);
        let r = 0.108 - 0.012 * (i % 3) as f32;
        blob_ellipsoid([x, 0.92 - 0.30 * down, z], [r, 0.7 * r, r], 0.01)
    });
    let kinds = if coat == Coat::Hedge {
        vec![blob_group(cone.collect(), 20, coat.into())]
    } else {
        let leaves = blob_ellipsoid([0.0, 0.62, 0.0], [0.42, 0.26, 0.42], 0.02);
        vec![
            blob_group(vec![leaves], 14, Coat::Hedge.into()),
            blob_group(flowers.collect(), 34, coat.into()),
        ]
    };
    let parts = kinds
        .into_iter()
        .map(|kind| prim(kind, [0.0; 3], id_quat()))
        .collect();
    carried(parts, at, id_quat(), 1.0)
}

/// A stone tub at `at` and what is [`planted`] in it.
pub(super) fn tub(at: [f32; 3], coat: Coat) -> Vec<Generator> {
    let stone = firm(thrown(
        &[
            (0.0, 0.0),
            (0.22, 0.0),
            (0.24, 0.05),
            (0.20, 0.10),
            (0.33, 0.44),
            (0.37, 0.48),
            (0.37, 0.55),
            (0.29, 0.55),
            (0.0, 0.50),
        ],
        16,
        [0.0; 3],
        Coat::Stone,
    ));
    let mut parts = carried(vec![stone], at, id_quat(), 1.0);
    parts.extend(planted(at, coat));
    parts
}

/// A pile of `n` books, each as long as a child, and an owl on it.
pub(super) fn pile_of_books(at: [f32; 3], n: usize) -> Vec<Generator> {
    let covers = [
        Coat::Wine,
        Coat::Blue,
        Coat::Moss,
        Coat::Leather,
        Coat::Gilt,
    ];
    let mut parts = Vec::new();
    for i in 0..n {
        let y = 0.13 + 0.26 * i as f32;
        let [w, d] = [1.16 - 0.09 * i as f32, 0.86 - 0.05 * i as f32];
        let turn = quat_y([0.12, -0.22, 0.30, -0.10, 0.20][i % 5]);
        let cover = covers[i % 4];
        let book = vec![
            slab([w - 0.06, 0.19, d - 0.05], [0.02, 0.0, 0.0], Coat::Paper),
            firm(slab([w, 0.035, d], [0.0, 0.108, 0.0], cover)),
            firm(slab([w, 0.035, d], [0.0, -0.108, 0.0], cover)),
            // The rounded spine, and two gilt bands on it.
            cushion(
                [0.06, 0.125, d / 2.0],
                [1.0, 0.2],
                [8, 12],
                [-w / 2.0, 0.0, 0.0],
                cover,
            ),
            slab(
                [0.02, 0.17, 0.05],
                [-w / 2.0 - 0.052, 0.0, -d * 0.28],
                Coat::Gilt,
            ),
            slab(
                [0.02, 0.17, 0.05],
                [-w / 2.0 - 0.052, 0.0, d * 0.28],
                Coat::Gilt,
            ),
        ];
        parts.extend(carried(book, [0.0, y, 0.0], turn, 1.0));
    }
    parts.extend(carried(
        owl(Coat::Stone, Coat::Gilt),
        [0.0, 0.26 * n as f32 - 0.005, 0.0],
        quat_y(0.15),
        0.85,
    ));
    carried(parts, at, id_quat(), 1.0)
}

/// Pumpkins at `spots`, each a hand's breadth to two across: the last thing
/// the garden gave, set by a door.
pub(super) fn pumpkins(spots: &[([f32; 3], f32)]) -> Vec<Generator> {
    let mut parts = Vec::new();
    for &([x, y, z], r) in spots {
        let ribs = turns(7)
            .map(|(_, turn)| {
                blob_ellipsoid(
                    [0.48 * r * turn.cos(), 0.0, 0.48 * r * turn.sin()],
                    [0.55 * r, 0.74 * r, 0.55 * r],
                    0.03 * r,
                )
            })
            .collect();
        parts.push(prim(
            blob_group(ribs, 22, Coat::Pumpkin.into()),
            [x, y + 0.70 * r, z],
            id_quat(),
        ));
        parts.push(limb(
            &[
                [x, y + 1.15 * r, z, 0.14 * r],
                [x + 0.04 * r, y + 1.50 * r, z, 0.09 * r],
                [x + 0.18 * r, y + 1.66 * r, z, 0.10 * r],
            ],
            [6, 2],
            Coat::Moss,
        ));
    }
    parts
}

/// A scholar in stone, half lying on one elbow with a book: for the slope of
/// a pediment, 1.9 m long, its feet to the side `e`.
pub(super) fn scholar(at: [f32; 3], e: f32) -> Vec<Generator> {
    let line = |points: &[[f32; 4]], mesh: [u32; 2]| {
        let points: Vec<[f32; 4]> = points
            .iter()
            .map(|&[x, y, z, r]| [e * x, y, z, r])
            .collect();
        limb(&points, mesh, Coat::Stone)
    };
    let mut parts = vec![
        // The body, the drapery over two legs, the arm that rests, the arm
        // that holds the book.
        line(
            &[
                [0.18, 0.16, 0.0, 0.17],
                [0.02, 0.48, 0.0, 0.19],
                [-0.06, 0.80, 0.0, 0.17],
                [-0.04, 0.95, 0.0, 0.07],
            ],
            [10, 3],
        ),
        line(
            &[
                [0.10, 0.20, -0.06, 0.19],
                [0.62, 0.42, -0.08, 0.17],
                [1.05, 0.14, -0.06, 0.12],
                [1.45, 0.08, -0.06, 0.09],
            ],
            [10, 3],
        ),
        line(
            &[
                [-0.10, 0.82, 0.04, 0.09],
                [-0.42, 0.42, 0.02, 0.07],
                [-0.36, 0.06, -0.02, 0.06],
            ],
            [8, 3],
        ),
        line(
            &[
                [-0.02, 0.82, -0.08, 0.09],
                [0.28, 0.62, -0.20, 0.065],
                [0.50, 0.72, -0.24, 0.05],
            ],
            [8, 3],
        ),
        boss(
            [0.13, 0.155, 0.14],
            [10, 14],
            [-e * 0.03, 1.10, -0.02],
            Coat::Stone,
        ),
    ];
    parts.extend(carried(
        super::emblems::open_book(Coat::Stone, false),
        [e * 0.62, 0.74, -0.24],
        quat_y(e * 0.4),
        0.42,
    ));
    carried(parts, at, id_quat(), 1.0)
}
