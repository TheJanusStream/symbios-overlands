//! The home that came on two wheels and stayed: a caravan of riveted
//! aluminium polished until it shows the street, a turquoise line round it,
//! a striped awning, a deck of pallets with an armchair, tomatoes and
//! geraniums in painted tyres, lamps on a string, and more flamingos than
//! anybody needs.
//!
//! The front is at `-Z`, with the door and the deck.

use std::f32::consts::{FRAC_PI_2, PI};

use crate::catalogue::items::fx::light::{Lamp, lit};
use crate::catalogue::items::util::{
    attach, bind, boss, cushion, drum, firm, footing, hoop, jitter, limb, nest, pad, prim, quat_x,
    quat_z, slab, tipped, with_cut, worn,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::coats::Coat;
use super::garden::{Neck, flamingo, stood};
use super::house::{REAR, aerial, can, door, doorstep, window_at};

pub struct TrailerHome;

impl CatalogueEntry for TrailerHome {
    fn slug(&self) -> &'static str {
        "trailer_home"
    }
    fn name(&self) -> &'static str {
        "Trailer Home"
    }
    fn description(&self) -> &'static str {
        "Silver riveted caravan with a striped awning, a deck of pallets, lamps on a string and its flamingos."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Landmark
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Suburban]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::SUB_POOR
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 9.0,
            min_spawn_dist: 40.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The caravan's body: half its height, its length and its depth, and its
/// middle's height.
const HALF: [f32; 3] = [1.18, 3.75, 1.22];
const MIDDLE: f32 = 1.72;
/// Its roundness end to end, and round its girth.
const ENDS: f32 = 0.42;
const GIRTH: f32 = 0.50;
/// The deck before it.
const DECK: f32 = 0.42;

fn build_tree() -> Generator {
    let sill = firm(slab([7.6, 0.22, 6.4], [0.0, 0.05, -0.9], Coat::Terrazzo));
    let mut root = nest(sill, vec![caravan()]);
    let mut parts = gear();
    parts.extend(awning());
    parts.extend(deck());
    parts.extend(garden());
    for part in bind(parts) {
        attach(&mut root, part);
    }
    attach(&mut root, footing(7.3, 6.0, [0.0, -0.9], 9.0));
    root
}

/// A band of the body, `grow` larger: `along` its length and `round` its
/// girth, as shares.
fn skin(grow: f32, along: [f32; 2], round: [f32; 2], mesh: [u32; 2], coat: Coat) -> Generator {
    let kind = pad(
        HALF.map(|side| side + grow),
        [ENDS, GIRTH],
        mesh,
        coat.into(),
    );
    // The body is drawn upright and laid down along X.
    prim(
        with_cut(kind, round, along, 0.0),
        [0.0, MIDDLE, 0.0],
        quat_z(FRAC_PI_2),
    )
}

/// The share of the length that lies left of `x`.
fn share_at(x: f32) -> f32 {
    // Laid down by a quarter turn, the drawn top looks to -X.
    let k = (-x / HALF[1]).clamp(-1.0, 1.0);
    0.5 + k.signum() * k.abs().powf(1.0 / ENDS).asin() / PI
}

/// The body with its seams, its line, its windows and its door.
fn caravan() -> Generator {
    let all = [0.0, 1.0];
    // The frame carries it all: the body itself lies on its side.
    let frame = firm(slab([6.4, 0.14, 1.5], [0.0, 0.62, 0.0], Coat::Iron));
    let mut parts = vec![firm(skin(0.0, all, all, [28, 36], Coat::Tin))];
    // Seams where the sheets overlap, bright with rivets.
    for x in [-3.0_f32, -1.8, -0.6, 0.6, 1.8, 3.0] {
        let [a, b] = [share_at(x + 0.035), share_at(x - 0.035)];
        parts.push(skin(
            0.010,
            [a.min(b), a.max(b)],
            all,
            [4, 36],
            Coat::Chrome,
        ));
    }
    // The line round its waist: turquoise over white, on both flanks.
    let girth = |y: f32| {
        let k = ((y - MIDDLE) / HALF[0]).clamp(-1.0, 1.0);
        (k.signum() * k.abs().powf(1.0 / GIRTH)).acos() / (2.0 * PI)
    };
    for (low, high, coat, grow) in [
        (0.95, 1.22, Coat::Turquoise, 0.014),
        (1.22, 1.29, Coat::White, 0.017),
    ] {
        let [a, b] = [girth(high), girth(low)];
        for round in [[a, b], [1.0 - b, 1.0 - a]] {
            parts.push(skin(grow, [0.10, 0.90], round, [24, 4], coat));
        }
    }
    let z = -HALF[2];
    parts.extend(window_at(
        [-2.0, 2.02, z - 0.01],
        0.0,
        [1.35, 0.72],
        2,
        Some(Coat::Coral),
    ));
    parts.extend(window_at(
        [2.25, 2.02, z - 0.01],
        0.0,
        [1.15, 0.72],
        2,
        Some(Coat::Coral),
    ));
    for x in [-2.1, 0.0, 2.1] {
        parts.extend(window_at(
            [x, 2.02, HALF[2] + 0.01],
            REAR,
            [1.2, 0.66],
            2,
            Some(Coat::Butter),
        ));
    }
    parts.extend(stood(door(Coat::Tangerine), [0.45, 0.62, z - 0.03], 0.0));
    // The bow window at the tow end, and the hatch and the stove's pipe.
    parts.push(cushion(
        [0.05, 0.36, 0.62],
        [0.4, 0.4],
        [8, 16],
        [-3.70, 2.02, 0.0],
        Coat::Pane,
    ));
    parts.push(firm(worn(
        [0.95, 0.14, 0.75],
        0.04,
        [0.9, 2.94, 0.0],
        Coat::White,
    )));
    parts.push(drum(0.07, 0.55, 10, [-1.3, 3.10, 0.45], Coat::Iron));
    parts.push(drum(0.12, 0.05, 10, [-1.3, 3.40, 0.45], Coat::Iron));
    parts.extend(aerial(1.5, [2.6, 2.75, 0.4]));
    nest(frame, bind(parts))
}

/// Wheels, jacks, the hitch and its two gas bottles.
fn gear() -> Vec<Generator> {
    let mut parts = Vec::new();
    for s in [-1.0, 1.0] {
        for x in [-0.42, 0.42] {
            let tyre = drum(0.37, 0.22, 22, [x + 0.35, 0.53, s * 1.08], Coat::Rubber);
            parts.push(firm(tipped(tyre, quat_x(FRAC_PI_2))));
            let hub = drum(0.20, 0.03, 16, [x + 0.35, 0.53, s * 1.20], Coat::White);
            parts.push(tipped(hub, quat_x(FRAC_PI_2)));
        }
        for x in [-2.9, 2.9] {
            parts.push(firm(slab(
                [0.34, 0.42, 0.30],
                [x, 0.36, s * 0.75],
                Coat::Stone,
            )));
        }
        parts.push(limb(
            &[[-3.2, 0.62, s * 0.7, 0.05], [-4.55, 0.56, 0.0, 0.045]],
            [6, 2],
            Coat::Iron,
        ));
        parts.extend(can(
            0.17,
            0.62,
            [-3.95, 0.60, s * 0.19],
            [Coat::Lemon, Coat::Coral][usize::from(s > 0.0)],
        ));
    }
    parts.push(limb(
        &[[-4.4, 0.58, 0.0, 0.04], [-4.4, 0.10, 0.0, 0.04]],
        [8, 2],
        Coat::Iron,
    ));
    parts.push(boss(
        [0.09, 0.07, 0.09],
        [6, 10],
        [-4.58, 0.62, 0.0],
        Coat::Chrome,
    ));
    parts
}

/// The awning: stripes from the flank down to a scalloped edge on two poles.
fn awning() -> Vec<Generator> {
    let [top, low] = [2.88_f32, 2.36];
    let [near, far] = [-1.02_f32, -3.45];
    let fall = quat_x(-(top - low).atan2(near - far));
    let long = (top - low).hypot(near - far);
    let mut parts = Vec::new();
    const WIDE: f32 = 0.42;
    for i in 0..11 {
        let x = -2.10 + WIDE * i as f32;
        let coat = [Coat::Tangerine, Coat::White][i % 2];
        parts.push(tipped(
            slab(
                [WIDE - 0.004, 0.025, long],
                [x, (top + low) / 2.0, (near + far) / 2.0],
                coat,
            ),
            fall,
        ));
        parts.push(slab(
            [WIDE - 0.004, 0.17, 0.022],
            [x, low - 0.08, far],
            coat,
        ));
        let lobe = drum(WIDE / 2.0 - 0.004, 0.012, 14, [x, low - 0.16, far], coat);
        parts.push(tipped(lobe, quat_x(FRAC_PI_2)));
    }
    for x in [-2.25, 2.25] {
        parts.push(firm(drum(
            0.035,
            low,
            10,
            [x, low / 2.0, far + 0.06],
            Coat::White,
        )));
        parts.push(limb(
            &[
                [x, low - 0.02, far + 0.06, 0.018],
                [x, top - 0.1, near, 0.018],
            ],
            [6, 2],
            Coat::White,
        ));
    }
    parts.push(slab([4.6, 0.05, 0.05], [0.0, low, far + 0.06], Coat::White));
    parts
}

/// The deck of pallets: the armchair, the wireless, the table that was a
/// cable drum.
fn deck() -> Vec<Generator> {
    let mut parts = vec![firm(slab(
        [4.7, DECK - 0.14, 2.02],
        [0.0, (DECK + 0.14) / 2.0, -2.32],
        Coat::Wood,
    ))];
    for i in 0..9 {
        let z = -3.27 + 0.235 * i as f32;
        parts.push(slab(
            [4.8, 0.035, 0.20],
            [0.0, DECK + 0.005 + 0.004 * (i % 2) as f32, z],
            Coat::Paint([0.42, 0.20, 0.09]),
        ));
    }
    parts.push(firm(slab(
        [1.2, 0.27, 0.42],
        [0.45, 0.135 + 0.14, -3.60],
        Coat::White,
    )));
    parts.extend(stood(doorstep(), [0.45, DECK + 0.02, -1.45], 0.0));
    parts.push(firm(slab(
        [1.05, 0.20, 0.34],
        [0.45, DECK + 0.10, -1.42],
        Coat::Stone,
    )));
    // The armchair had a house once.
    let chair = vec![
        firm(worn(
            [0.86, 0.34, 0.80],
            0.08,
            [0.0, 0.21, 0.0],
            Coat::Coral,
        )),
        firm(tipped(
            worn([0.80, 0.78, 0.22], 0.09, [0.0, 0.66, 0.34], Coat::Coral),
            quat_x(0.16),
        )),
        firm(worn(
            [0.20, 0.30, 0.78],
            0.07,
            [-0.42, 0.50, 0.0],
            Coat::Coral,
        )),
        firm(worn(
            [0.20, 0.30, 0.78],
            0.07,
            [0.42, 0.50, 0.0],
            Coat::Coral,
        )),
        worn([0.40, 0.36, 0.14], 0.06, [0.05, 0.62, 0.14], Coat::Lemon),
    ];
    parts.extend(stood(chair, [-1.45, DECK, -2.35], 0.35));
    let reel = vec![
        firm(drum(0.36, 0.05, 18, [0.0, 0.50, 0.0], Coat::Wood)),
        drum(0.17, 0.44, 12, [0.0, 0.25, 0.0], Coat::Wood),
        drum(0.36, 0.05, 18, [0.0, 0.04, 0.0], Coat::Wood),
        worn(
            [0.34, 0.20, 0.15],
            0.04,
            [-0.05, 0.63, 0.05],
            Coat::Turquoise,
        ),
        drum(0.045, 0.02, 10, [0.05, 0.64, -0.03], Coat::Lemon),
        drum(0.04, 0.11, 10, [0.20, 0.58, -0.12], Coat::White),
    ];
    parts.extend(stood(reel, [-0.55, DECK, -2.75], 0.3));
    parts
}

/// The lamps on their string, the tyres, the picket, the birds.
fn garden() -> Vec<Generator> {
    let mut parts = Vec::new();
    // Two poles; the string goes from the awning over both.
    let posts = [[4.15, 2.7, -3.85], [3.95, 2.6, 0.2]];
    for [x, y, z] in posts {
        parts.push(firm(drum(0.045, y, 8, [x, y / 2.0, z], Coat::Wood)));
        parts.push(boss([0.07; 3], [6, 10], [x, y + 0.03, z], Coat::Lemon));
    }
    let anchors = [[2.25, 2.36, -3.39], posts[0], posts[1]];
    let mut count = 0;
    for pair in anchors.windows(2) {
        let at = |t: f32| {
            let along = |k: usize| pair[0][k] + (pair[1][k] - pair[0][k]) * t;
            [along(0), along(1) - 1.1 * t * (1.0 - t), along(2)]
        };
        let line: Vec<[f32; 4]> = (0..6)
            .map(|i| {
                let [x, y, z] = at(i as f32 / 5.0);
                [x, y, z, 0.010]
            })
            .collect();
        parts.push(limb(&line, [4, 2], Coat::Iron));
        for i in 1..6 {
            let [x, y, z] = at(i as f32 / 6.0);
            let globe = |coat: Coat| boss([0.055, 0.07, 0.055], [6, 10], [x, y - 0.07, z], coat);
            parts.push(match count {
                2 | 7 => lit(globe(Coat::Lamp), Lamp::Bulb { over: 2.0 }),
                n if n % 2 == 0 => globe(Coat::Lamp),
                _ => globe(Coat::Neon),
            });
            count += 1;
        }
    }
    // Tyres: geraniums, geraniums, tomatoes.
    for (i, [x, z]) in [[-3.35, -2.35], [3.15, -2.6], [-2.85, -3.55]]
        .into_iter()
        .enumerate()
    {
        let coat = [Coat::White, Coat::Lemon, Coat::Turquoise][i];
        for k in 0..(2 - i % 2) {
            parts.push(firm(hoop(
                [0.32, 0.13],
                [8, 20],
                [x, 0.26 + 0.22 * k as f32, z],
                coat,
            )));
        }
        let top = 0.36 + 0.22 * (1 - i % 2) as f32;
        parts.push(boss([0.34, 0.20, 0.34], [6, 12], [x, top, z], Coat::Box));
        for k in 0..7 {
            let turn = 0.9 * k as f32 + jitter(k, i);
            let out = 0.21 + 0.05 * jitter(k, i + 5);
            let at = [
                x + out * turn.cos(),
                top + 0.17 + 0.04 * jitter(k, i + 7),
                z + out * turn.sin(),
            ];
            let bloom = [Coat::Flamingo, Coat::Tangerine, Coat::Coral][i];
            parts.push(boss([0.06, 0.05, 0.06], [5, 8], at, bloom));
        }
    }
    // A length of picket fence, not quite straight.
    for i in 0..9 {
        let x = 1.55 + 0.26 * i as f32;
        let high = 0.72 + 0.04 * jitter(i, 2);
        let lean = quat_z(0.05 * jitter(i, 4));
        parts.push(tipped(
            slab(
                [0.10, high, 0.03],
                [x, 0.10 + high / 2.0, -4.02],
                Coat::White,
            ),
            lean,
        ));
    }
    parts.push(firm(slab(
        [2.35, 0.07, 0.04],
        [2.6, 0.55, -3.985],
        Coat::White,
    )));
    parts.extend(flamingo(Neck::High, [-3.95, 0.0, -3.35], 0.5, 1.0));
    parts.extend(flamingo(Neck::Feeding, [-4.15, 0.0, -2.6], 2.4, 1.0));
    parts.extend(flamingo(Neck::High, [2.55, 0.0, -4.35], 2.9, 1.0));
    // Behind: a line of washing.
    parts.extend(washing());
    parts
}

fn washing() -> Vec<Generator> {
    let z = 2.35;
    let y = 1.95;
    let mut parts = vec![limb(
        &[
            [-2.6, y, z, 0.010],
            [0.0, y - 0.12, z, 0.010],
            [2.6, y, z, 0.010],
        ],
        [4, 3],
        Coat::White,
    )];
    for x in [-2.6, 2.6] {
        parts.push(firm(drum(0.05, 2.05, 8, [x, 1.02, z], Coat::Wood)));
    }
    let shirt = [
        [0.24, 0.0],
        [0.76, 0.0],
        [0.76, 0.62],
        [0.92, 0.50],
        [1.0, 0.72],
        [0.74, 1.0],
        [0.60, 0.95],
        [0.40, 0.95],
        [0.26, 1.0],
        [0.0, 0.72],
        [0.08, 0.50],
        [0.24, 0.62],
    ];
    for (i, [x, w, h]) in [
        [-1.7, 0.72, 0.72],
        [-0.7, 0.60, 0.85],
        [0.35, 0.72, 0.72],
        [1.45, 0.9, 1.0],
    ]
    .into_iter()
    .enumerate()
    {
        let coat = [Coat::Coral, Coat::White, Coat::Lemon, Coat::Turquoise][i];
        let at = [x, y - 0.10 - h / 2.0 + 0.03, z];
        parts.push(if i % 2 == 0 {
            super::garden::cutout(&shirt, [w, h], at, quat_x(0.05), coat)
        } else {
            tipped(slab([w, h, 0.02], at, coat), quat_x(-0.05))
        });
    }
    parts
}
