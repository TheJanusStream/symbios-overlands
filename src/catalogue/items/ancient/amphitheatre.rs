//! Amphitheatre - an AncientClassical secondary, and what a settlement may
//! gather round. A theatre looking out over the land: seats in seven wedges
//! round a chequered floor, a tiled gallery over the topmost row, and before
//! them a painted stage, open in the middle, with the laughing mask on one
//! side and the weeping one on the other.
//!
//! It opens to the front (-Z), and all of it can be walked: up the stage's
//! steps, across the floor and from seat to seat.

use std::f32::consts::PI;

use crate::catalogue::items::fx::light::Lamp;
use crate::catalogue::items::util::{
    attach, cushion, drum, firm, footing, footing_disc, hoop, id_quat, nest, plus, quat_mul,
    quat_x, quat_y, slab, tipped, turned, worn,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::coats::Coat;
use super::fx;
use super::garden::{dove, garland, tripod, wreath};
use super::order::{Entablature, Gable, Head, Order, arch, bowl};
use super::relief::{Band, Relief, cover_tiles};
use crate::catalogue::items::util::bind_walls;

pub struct Amphitheatre;

impl CatalogueEntry for Amphitheatre {
    fn slug(&self) -> &'static str {
        "amphitheatre"
    }
    fn name(&self) -> &'static str {
        "Amphitheatre"
    }
    fn description(&self) -> &'static str {
        "Theatre: seven wedges of seats under a tiled gallery, a painted stage with giant masks, an altar between."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    /// Leads a settlement of its theme as its landmark (#1783).
    fn leads(&self) -> bool {
        true
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::AncientClassical]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::ANCIENT_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 9.0,
            min_spawn_dist: 38.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The floor, its radius, and where its middle lies on Z.
const FLOOR: f32 = 0.24;
const RADIUS: f32 = 2.95;
const MID: f32 = -0.60;
/// The seats: rows, a row's rise and its depth.
const ROWS: usize = 6;
const RISE: f32 = 0.42;
const TREAD: f32 = 0.74;
/// The wedges over the half circle.
const WEDGES: usize = 7;

/// The gallery's floor, and its inner and outer edges.
const HIGH: f32 = FLOOR + RISE * (ROWS as f32 + 1.0);
const NEAR: f32 = RADIUS + TREAD * ROWS as f32;
const FAR: f32 = NEAR + 1.50;

/// The turn of the wedge `i`, the middle one straight to the back.
fn wedge(i: f32) -> f32 {
    PI + (i - (WEDGES as f32 - 1.0) / 2.0) * PI / WEDGES as f32
}

/// A point `out` from the floor's middle along `turn`, `x` aside of it.
fn on(turn: f32, x: f32, y: f32, out: f32) -> [f32; 3] {
    plus(turned(quat_y(turn), [x, y, -out]), [0.0, 0.0, MID])
}

/// How wide a wedge is `out` from the middle.
fn chord(out: f32) -> f32 {
    2.0 * out * (PI / WEDGES as f32 / 2.0).tan()
}

/// The seats of one wedge, and the stair between it and the next.
fn seats(i: usize) -> Vec<Generator> {
    let turn = wedge(i as f32);
    let facing = quat_y(turn);
    let mut parts = Vec::new();
    for row in 0..ROWS {
        let from = RADIUS + TREAD * row as f32;
        let deep = TREAD + 0.12;
        let top = FLOOR + RISE * (row as f32 + 1.0) - 0.004 * (i % 2) as f32;
        // No two neighbours end in the ground at one height.
        let low = 0.02 * (row % 2) as f32 + 0.01 * (i % 2) as f32;
        parts.push(firm(tipped(
            slab(
                [chord(from + deep), top + low, deep],
                on(turn, 0.0, (top - low) / 2.0, from + deep / 2.0),
                [Coat::Marble, Coat::Stone][row % 2],
            ),
            facing,
        )));
    }
    // A stair up the seam: half steps, a red line on each edge.
    let seam = wedge(i as f32 + 0.5);
    let mut stair = Relief::new(1.0);
    if i + 1 < WEDGES {
        for row in 0..ROWS {
            let out = RADIUS / 0.975 + 1.025 * TREAD * row as f32;
            let y = FLOOR + RISE * (row as f32 + 0.5);
            stair = stair
                .bar(
                    Coat::Cream,
                    [0.0, y - 0.11, -out + 0.02],
                    [0.72, 0.22, 0.42],
                    0.0,
                )
                .bar(
                    Coat::Red,
                    [0.0, y - 0.035, -out + 0.235],
                    [0.70, 0.05, 0.03],
                    0.0,
                );
        }
        parts.push(stair.at(on(seam, 0.0, 0.0, 0.0), quat_y(seam)));
    }
    parts
}

/// The gallery over one wedge: its floor, a red wall behind, the beam with
/// its frieze and the tiles.
fn gallery(i: usize) -> Vec<Generator> {
    let turn = wedge(i as f32);
    let facing = quat_y(turn);
    let inward = quat_y(turn + PI);
    let odd = (i % 2) as f32;
    let tall = 2.15;
    let roof = HIGH + tall;
    let mut parts = vec![
        firm(tipped(
            slab(
                [chord(FAR), HIGH + 0.04 + 0.010 * odd, FAR - NEAR + 0.1],
                on(
                    turn,
                    0.0,
                    HIGH / 2.0 - 0.02 - 0.008 * odd,
                    (FAR + NEAR) / 2.0,
                ),
                Coat::Stone,
            ),
            facing,
        )),
        firm(tipped(
            slab(
                [
                    chord(FAR - 0.14),
                    tall + 0.1 + 0.01 * odd,
                    0.24 + 0.01 * odd,
                ],
                on(turn, 0.0, HIGH + tall / 2.0, FAR - 0.18),
                Coat::RedWall,
            ),
            facing,
        )),
        firm(tipped(
            slab(
                [chord(NEAR + 0.36) + 0.10, 0.20, 0.34 + 0.01 * odd],
                on(turn, 0.0, roof + 0.09, NEAR + 0.30),
                Coat::Marble,
            ),
            facing,
        )),
        Band::Lotus(Coat::Cream, Coat::Blue).run(
            [chord(NEAR + 0.10), 0.26, 0.10],
            on(turn, 0.0, roof + 0.31, NEAR + 0.17),
            inward,
        ),
        firm(tipped(
            slab(
                [chord(FAR) - 0.05, 0.42 + 0.01 * odd, 0.20 + 0.01 * odd],
                on(turn, 0.0, roof + 0.40, NEAR + 0.32),
                Coat::Marble,
            ),
            facing,
        )),
        // A gold line on the wall, a dark foot.
        tipped(
            slab(
                [chord(FAR - 0.3), 0.07, 0.05],
                on(turn, 0.0, HIGH + 1.62, FAR - 0.31),
                Coat::Gold,
            ),
            facing,
        ),
        tipped(
            slab(
                [chord(FAR - 0.3), 0.36, 0.06],
                on(turn, 0.0, HIGH + 0.18, FAR - 0.31),
                Coat::Black,
            ),
            facing,
        ),
    ];
    // The outside: a blind arch between flat piers, a key where the floor of
    // the gallery lies.
    let face = quat_y(turn);
    parts.push(Band::Meander(Coat::Gold, Coat::Blue).run(
        [chord(FAR) - 0.10, 0.34, 0.08],
        on(turn, 0.0, HIGH + 0.02, FAR + 0.02),
        face,
    ));
    let mut blind = Relief::new(1.0)
        .oval(Coat::Dark, [0.0, 1.50, 0.0], [0.86, 0.86], 0.05, 0.0)
        .bar(Coat::Dark, [0.0, 0.72, 0.006], [1.72, 1.56, 0.05], 0.0)
        .bar(Coat::Bark, [0.0, 0.72, -0.02], [1.60, 1.42, 0.05], 0.0)
        .bar(Coat::Cream, [0.0, 1.50, -0.036], [2.30, 0.12, 0.12], 0.0);
    for e in [-1.0, 1.0] {
        blind = blind
            .bar(
                Coat::Cream,
                [e * 0.99, 0.72, -0.02],
                [0.24, 1.48, 0.14],
                0.0,
            )
            .bar(Coat::Gold, [e * 0.30, 0.78, -0.03], [0.44, 1.05, 0.05], 0.0)
            .bar(Coat::Bark, [e * 0.30, 0.78, -0.04], [0.36, 0.97, 0.05], 0.0);
    }
    parts.push(blind.at(on(turn, 0.0, 0.0, FAR + 0.01), face));
    parts.push(arch(
        0.87,
        [0.24, 0.14],
        9,
        Coat::Red,
        on(turn, 0.0, 1.50, FAR + 0.02),
        turn,
    ));
    parts.push(tipped(
        slab(
            [0.36, HIGH + tall + 1.00, 0.18],
            on(
                turn,
                chord(FAR) / 2.0 - 0.02,
                (HIGH + tall) / 2.0 + 0.42,
                FAR + 0.01,
            ),
            Coat::Marble,
        ),
        face,
    ));
    // (The piers go on past the wall, and the roof lies on them.)
    // Shields on both sides of the arch.
    let shield = Relief::new(1.0)
        .oval(Coat::Gold, [0.0; 3], [0.34, 0.34], 0.10, 0.0)
        .oval(Coat::Red, [0.0, 0.0, -0.02], [0.27, 0.27], 0.12, 0.0)
        .oval(Coat::Cream, [0.0, 0.0, -0.04], [0.045, 0.24], 0.12, 0.7)
        .oval(Coat::Cream, [0.0, 0.0, -0.05], [0.045, 0.24], 0.12, -0.7)
        .oval(Coat::Gold, [0.0, 0.0, -0.07], [0.09, 0.09], 0.12, 0.0);
    for e in [-1.0, 1.0] {
        parts.push(shield.at(on(turn, e * 1.46, 2.05, FAR + 0.02), face));
    }
    // The gallery's wall: painted fields under a frieze.
    let wall = FAR - 0.055;
    parts.push(Band::Lotus(Coat::Cream, Coat::Blue).run(
        [chord(FAR) - 0.30, 0.34, 0.08],
        on(turn, 0.0, HIGH + tall - 0.32, wall),
        face,
    ));
    let mut fields = Relief::new(1.0);
    for (x, wide, coat) in [
        (-1.16, 0.84, Coat::Ochre),
        (0.0, 1.16, Coat::Blue),
        (1.16, 0.84, Coat::Ochre),
    ] {
        fields = fields
            .bar(Coat::Gold, [x, 0.0, 0.0], [wide + 0.10, 1.12, 0.05], 0.0)
            .bar(coat, [x, 0.0, -0.02], [wide, 1.02, 0.05], 0.0)
            .oval(Coat::Cream, [x, 0.0, -0.04], [0.26, 0.26], 0.05, 0.0)
            .oval(Coat::Red, [x, 0.0, -0.06], [0.17, 0.17], 0.05, 0.0)
            .oval(Coat::Gold, [x, 0.0, -0.08], [0.07, 0.07], 0.05, 0.0);
    }
    parts.push(fields.at(on(turn, 0.0, HIGH + 1.02, wall), face));
    // The roof rises outward from the seats to the wall.
    let rise = 0.52_f32;
    let run = FAR - NEAR + 0.42;
    let slope = rise.atan2(run);
    let lean = quat_mul(inward, quat_x(-slope));
    let mid = on(
        turn,
        0.0,
        roof + 0.50 + rise / 2.0,
        (FAR + NEAR) / 2.0 + 0.04,
    );
    let long = run.hypot(rise);
    // The tiles stop where the next wedge's begin, at the roof's middle.
    parts.push(firm(tipped(
        slab(
            [chord((FAR + NEAR) / 2.0) + 0.30, 0.10 + 0.006 * odd, long],
            mid,
            Coat::Tiles,
        ),
        lean,
    )));
    let wide = chord(NEAR) - 0.10;
    parts.push(cover_tiles(
        [wide, 0.055, long],
        0.42,
        3,
        on(turn, 0.0, roof + 0.55, NEAR - 0.17),
        lean,
    ));
    parts.push(Band::Antefixes.run(
        [wide + 0.06, 0.28, 0.08],
        on(turn, 0.0, roof + 0.62, NEAR - 0.18),
        inward,
    ));
    parts
}

/// A player's mask, 1 m high and facing the front: gold and red for the one
/// that laughs, blue for the one that weeps.
fn mask(laughs: bool) -> Relief {
    let [skin, hair] = if laughs {
        [Coat::Ochre, Coat::Red]
    } else {
        [Coat::Cream, Coat::Blue]
    };
    let e = if laughs { 1.0 } else { -1.0 };
    let mut mask = Relief::new(1.0)
        .oval(hair, [0.0, 0.16, 0.0], [0.45, 0.42], 0.16, 0.0)
        .oval(skin, [0.0, 0.0, -0.03], [0.34, 0.46], 0.20, 0.0)
        .oval(skin, [0.0, -0.02, -0.12], [0.055, 0.13], 0.10, 0.0)
        .oval(Coat::Black, [0.0, -0.24, -0.075], [0.19, 0.115], 0.14, 0.0)
        .oval(
            skin,
            [0.0, -0.24 + e * 0.075, -0.085],
            [0.19, 0.090],
            0.14,
            0.0,
        );
    for x in [-1.0, 1.0] {
        mask = mask
            .oval(
                Coat::Black,
                [x * 0.145, 0.10, -0.08],
                [0.082, 0.052],
                0.13,
                -x * e * 0.35,
            )
            .bar(
                hair,
                [x * 0.150, 0.215, -0.10],
                [0.20, 0.045, 0.14],
                -x * e * 0.38,
            )
            .oval(
                Coat::Red,
                [x * 0.215, -0.08, -0.072],
                [0.055, 0.055],
                0.13,
                0.0,
            );
        for (up, out) in [(0.34, 0.24), (0.18, 0.37), (0.0, 0.40), (-0.18, 0.385)] {
            mask = mask.oval(hair, [x * out, up, -0.04], [0.095, 0.095], 0.20, 0.0);
        }
    }
    mask.oval(hair, [0.0, 0.44, -0.04], [0.13, 0.095], 0.20, 0.0)
        .oval(Coat::Gold, [0.0, 0.34, -0.10], [0.055, 0.055], 0.14, 0.0)
}

/// The stage: a floor with steps to the front and to the back, a painted
/// screen of columns at each side, and a gable over the way through.
fn stage() -> Vec<Generator> {
    let top = 0.98;
    let mid = -5.55;
    let deep = 2.1;
    let mut parts = vec![firm(worn(
        [11.4, top + 0.2, deep],
        0.03,
        [0.0, top / 2.0 - 0.10, mid],
        Coat::Marble,
    ))];
    parts.push(firm(slab(
        [2.5, 0.04, deep - 0.1],
        [0.0, top + 0.005, mid],
        Coat::Chequer(0.17),
    )));
    for e in [-1.0, 1.0] {
        for i in 0..2 {
            let high = top - 0.36 * (i as f32 + 1.0) + 0.02;
            let out = deep / 2.0 + 0.36 * (i as f32 + 0.5) - 0.05;
            // To the back the floor is higher by a step.
            parts.push(firm(worn(
                [2.9 + 0.4 * i as f32, high, 0.46],
                0.03,
                [0.0, high / 2.0, mid + e * out],
                Coat::Marble,
            )));
        }
    }
    parts.push(Band::Rosettes(Coat::Gold, Coat::Red).round_box(
        [11.4, deep],
        [0.26, 0.05],
        0.0,
        [0.0, top - 0.32, mid],
    ));
    let order = Order {
        radius: 0.185,
        height: 2.75,
        head: Head::Ionic,
        dressed: true,
    };
    let row = mid - 0.45;
    let xs = [-5.2, -3.45, -1.62, 1.62, 3.45, 5.2];
    parts.extend(order.stand(top, &xs.map(|x| [x, row]), 0.0));
    for e in [-1.0, 1.0] {
        let x = e * 3.41;
        // The painted screen behind the columns.
        parts.push(firm(slab(
            [3.96, 2.78, 0.24],
            [x, top + 1.37, mid + 0.28],
            Coat::RedWall,
        )));
        for (y, high, coat) in [(0.24, 0.48, Coat::Black), (0.51, 0.06, Coat::Gold)] {
            parts.push(slab([3.98, high, 0.30], [x, top + y, mid + 0.28], coat));
        }
        for (i, dx) in [-0.88, 0.90].into_iter().enumerate() {
            // A blue field with a mask in the inner bay, a garland outside.
            let inner = (i == 0) == (e > 0.0);
            let at = [x + dx, top + 1.62, mid + 0.15];
            parts.push(
                Relief::new(1.0)
                    .bar(Coat::Gold, [0.0; 3], [1.24, 1.62, 0.04], 0.0)
                    .bar(
                        if inner { Coat::Blue } else { Coat::Ochre },
                        [0.0, 0.0, -0.012],
                        [1.14, 1.52, 0.04],
                        0.0,
                    )
                    .at(at, id_quat()),
            );
            if inner {
                parts.push(mask(e < 0.0).at(plus(at, [0.0, 0.0, -0.10]), id_quat()));
            } else {
                parts.extend(garland(
                    plus(at, [-0.48, 0.52, -0.07]),
                    plus(at, [0.48, 0.52, -0.07]),
                    0.34,
                    0.075,
                ));
            }
            // The same fields to the seats' side.
            parts.push(
                Relief::new(1.0)
                    .bar(Coat::Gold, [0.0; 3], [1.24, 1.62, 0.04], 0.0)
                    .bar(
                        [Coat::Blue, Coat::Ochre][i],
                        [0.0, 0.0, -0.012],
                        [1.14, 1.52, 0.04],
                        0.0,
                    )
                    .at([x + dx, top + 1.62, mid + 0.41], quat_y(PI)),
            );
        }
        let beam = Entablature {
            plan: [4.02, 0.98],
            at: [x, top + 2.74, mid - 0.08],
            height: 0.58,
            frieze: Band::Lotus(Coat::Cream, Coat::Blue),
            reach: 0.15,
        };
        parts.extend(beam.build());
    }
    // The gable over the middle, higher than the screens.
    let over = top + 2.75 + 0.52;
    parts.push(firm(worn(
        [3.80, 0.34, 1.06],
        0.03,
        [0.0, over + 0.10, mid - 0.08],
        Coat::Marble,
    )));
    parts.extend(
        Gable {
            size: [4.02, 0.82, 1.24],
            at: [0.0, over + 0.24, mid - 0.08],
            turn: 0.0,
            field: Coat::Blue,
            courses: 4,
            crown: 0.42,
        }
        .build(),
    );
    // In the gable a gold wreath, and grapes on both sides of it: this is
    // the wine god's house.
    let field = [0.0, over + 0.24 + 0.27, mid - 0.615];
    parts.extend(wreath(field, 0.19, id_quat()));
    let mut grapes = Relief::new(1.0);
    for e in [-1.0, 1.0] {
        for (k, [x, y]) in [
            [0.0, 0.0],
            [0.09, 0.01],
            [0.18, 0.02],
            [0.05, -0.075],
            [0.14, -0.065],
            [0.10, -0.14],
        ]
        .into_iter()
        .enumerate()
        {
            let at = [e * (0.44 + x), y - 0.02, 0.006 * (k % 3) as f32];
            grapes = grapes.oval(Coat::Purple, at, [0.052; 2], 0.09, 0.0);
        }
        grapes = grapes
            .oval(
                Coat::Gold,
                [e * 0.52, 0.09, 0.0],
                [0.13, 0.05],
                0.07,
                e * 0.5,
            )
            .oval(
                Coat::Gold,
                [e * 0.80, -0.06, 0.0],
                [0.13, 0.045],
                0.07,
                e * -0.3,
            );
    }
    parts.push(grapes.at(field, id_quat()));
    parts
}

fn build_tree() -> Generator {
    let floor = firm(drum(
        RADIUS + 0.25,
        0.60,
        48,
        [0.0, FLOOR - 0.30, MID],
        Coat::Paving,
    ));
    let mut parts = vec![
        firm(drum(
            RADIUS - 0.55,
            0.05,
            48,
            [0.0, FLOOR + 0.005, MID],
            Coat::Lozenge(0.24),
        )),
        hoop(
            [RADIUS - 0.55, 0.045],
            [5, 48],
            [0.0, FLOOR, MID],
            Coat::Blue,
        ),
    ];
    for i in 0..WEDGES {
        parts.extend(seats(i));
        parts.extend(gallery(i));
    }
    // The gallery's columns, two to a wedge and one at the end.
    let order = Order {
        radius: 0.135,
        height: 2.16,
        head: Head::Doric,
        dressed: false,
    };
    let spots: Vec<[f32; 2]> = (0..=2 * WEDGES)
        .map(|i| {
            let k = i as f32 / 2.0 - 0.5;
            let turn = wedge(k);
            // Those at the seams stand further out, for the beam bends there.
            let out = NEAR + 0.30;
            let out = if i % 2 == 0 { out / 0.975 } else { out };
            let [x, _, z] = on(turn, 0.0, 0.0, out);
            [x, z]
        })
        .collect();
    parts.extend(order.stand(HIGH - 0.01, &spots, 0.0));
    parts.extend(stage());
    // The altar in the middle, a swag round it.
    parts.push(firm(drum(
        0.46,
        0.78,
        28,
        [0.0, FLOOR + 0.38, MID],
        Coat::Marble,
    )));
    parts.push(hoop(
        [0.47, 0.055],
        [7, 28],
        [0.0, FLOOR + 0.08, MID],
        Coat::Red,
    ));
    parts.push(hoop(
        [0.48, 0.060],
        [7, 28],
        [0.0, FLOOR + 0.74, MID],
        Coat::Gold,
    ));
    parts.push(hoop(
        [0.49, 0.060],
        [7, 28],
        [0.0, FLOOR + 0.50, MID],
        Coat::Laurel,
    ));
    parts.push(bowl(0.26, [0.0, FLOOR + 0.76, MID], Coat::Bronze));
    // Cushions where people were sitting, a dove on the stage's roof.
    for (k, (at, row, coat)) in [
        (0.8, 0, Coat::Red),
        (2.2, 1, Coat::Blue),
        (2.9, 0, Coat::Purple),
        (3.3, 2, Coat::Ochre),
        (4.2, 0, Coat::Red),
        (4.8, 1, Coat::Purple),
        (5.3, 3, Coat::Blue),
    ]
    .into_iter()
    .enumerate()
    {
        let turn = wedge(at);
        let out = RADIUS + TREAD * (row as f32 + 0.45) + 0.06;
        let y = FLOOR + RISE * (row as f32 + 1.0) + 0.05;
        parts.push(tipped(
            cushion(
                [0.30, 0.065, 0.24],
                [0.6, 0.4],
                [7, 14],
                on(turn, 0.0, y, out),
                coat,
            ),
            quat_y(turn + 0.05 * k as f32),
        ));
    }
    parts.extend(dove([2.4, 4.30, -5.6], 0.5, Coat::Cream));
    let mut fires = Vec::new();
    for e in [-1.0, 1.0] {
        let foot = [e * 2.35, 0.97, -6.30];
        parts.extend(tripod(foot, 0.92, Some(Lamp::Flame { over: 1.6 })));
        fires.push([foot[0], foot[1] + 0.89, foot[2]]);
    }
    // The paved round it all stands on: a forecourt before the stage, the
    // ways in between stage and seats.
    parts.push(firm(drum(
        FAR - 0.45,
        0.40,
        40,
        [0.0, -0.11, MID],
        Coat::Paving,
    )));
    let mut theatre = nest(floor, bind_walls(parts));
    attach(&mut theatre, {
        let mut disc = footing_disc(FAR - 0.6, 9.0);
        // It lies wholly under the paving.
        disc.transform.translation.0[1] -= 0.25;
        disc.transform.translation.0[2] += MID;
        disc
    });
    attach(&mut theatre, footing(11.2, 3.2, [0.0, -5.55], 9.0));
    for (i, fire) in fires.into_iter().enumerate() {
        attach(&mut theatre, fx::brazier_flame(fire, 0x7EA7 + i as u64));
    }
    theatre
}
