//! Fae lake palace - a Fantasy leader for the shore. A palace of the fair
//! folk at the water's edge: three pale terraces step down toward the lake
//! (-Z), blossom over their edges and shining water falling from bowl to
//! bowl. On the highest stands a round hall under a roof like a bellflower
//! turned down, slender towers sway about it in curling hats, and at the
//! head of the water stair is a round moon gate.
//!
//! Each terrace carries what stands on it (its stair, its balustrade, its
//! towers), so a fought-over palace loses a terrace whole rather than
//! leaving its railings in the air.

use std::f32::consts::{FRAC_PI_2, TAU};

use crate::catalogue::items::fx::light::{Lamp, lit};
use crate::catalogue::items::util::{
    attach, boss, cushion, cut_round, drum, firm, footing, hoop, limb, nest, plus, quat_mul,
    quat_x, quat_y, round, slab, tipped, upright, worn,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::{Fp4, Generator};
use crate::seeded_defaults::ThemeArchetype;

use super::building::Hat;
use super::coats::{Coat, glass};
use super::fx;
use super::growth::{tuft, wisteria};
use super::ornament::{Lancet, arch, bracket, crescent, glint, lantern, star};

/// Spacing circle: the footing's half diagonal.
const CLEARANCE: f32 = 18.0;

pub struct FaeLakePalace;

impl CatalogueEntry for FaeLakePalace {
    fn slug(&self) -> &'static str {
        "fae_lake_palace"
    }
    fn name(&self) -> &'static str {
        "Fae Lake Palace"
    }
    fn description(&self) -> &'static str {
        "Pale terraces stepping to the water, a bellflower-roofed hall, swaying towers and a round moon gate."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    /// Leads a settlement of its theme as its landmark (#1796).
    fn leads(&self) -> bool {
        true
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Fantasy]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::FANTASY_BAND
    }
    fn site(&self) -> crate::catalogue::SitePreference {
        crate::catalogue::SitePreference::Shore
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: CLEARANCE,
            min_spawn_dist: 40.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// One terrace: its half width, front and back (z), and top.
struct Terrace {
    half_x: f32,
    front: f32,
    back: f32,
    top: f32,
}

const T1: Terrace = Terrace {
    half_x: 12.0,
    front: -11.6,
    back: 12.4,
    top: 1.2,
};
const T2: Terrace = Terrace {
    half_x: 10.0,
    front: -6.5,
    back: 12.2,
    top: 3.2,
};
const T3: Terrace = Terrace {
    half_x: 7.2,
    front: -1.5,
    back: 12.0,
    top: 5.2,
};

fn looking(turn: f32) -> Fp4 {
    quat_y(-turn - FRAC_PI_2)
}

/// A flight of `n` steps across `width`, climbing from `y_lo` at `z_front`
/// to the terrace top `y_hi` whose face is at `z_back`. Each step is its own
/// tread's run deep, so no two steps share a face.
fn stairs(width: f32, z_front: f32, z_back: f32, y_lo: f32, y_hi: f32, n: usize) -> Vec<Generator> {
    let run = (z_back - z_front) / n as f32;
    let rise = (y_hi - y_lo) / (n as f32 + 1.0);
    (0..n)
        .map(|k| {
            let top = y_lo + rise * (k as f32 + 1.0);
            let z0 = z_front + run * k as f32;
            let size = [width, top - y_lo, run];
            firm(slab(
                size,
                [0.0, (y_lo + top) * 0.5, z0 + run * 0.5],
                Coat::Pale,
            ))
        })
        .collect()
}

/// A rail from `from` to `to` along X: a low kerb, posts with gold buds, and
/// one gold line that swings from post to post.
fn rail(from: f32, to: f32, y: f32, z: f32) -> Vec<Generator> {
    const BAYS: usize = 2;
    let [mid, long] = [(from + to) / 2.0, (to - from).abs()];
    let mut parts = vec![firm(worn(
        [long, 0.34, 0.34],
        0.08,
        [mid, y + 0.15, z],
        Coat::Smooth,
    ))];
    let at = |t: f32| from + (to - from) * t;
    let swing: Vec<[f32; 4]> = (0..=4 * BAYS)
        .map(|i| {
            let sag = [0.95, 0.72, 0.62, 0.72][i % 4];
            [at(i as f32 / (4 * BAYS) as f32), y + sag, z, 0.045]
        })
        .collect();
    parts.push(firm(limb(&swing, [7, 2], Coat::Gold)));
    for i in 0..=BAYS {
        let x = at(i as f32 / BAYS as f32);
        parts.push(drum(0.10, 0.92, 8, [x, y + 0.62, z], Coat::Pale));
        if i == 0 {
            parts.push(boss(
                [0.17, 0.20, 0.17],
                [6, 10],
                [x, y + 1.18, z],
                Coat::Gold,
            ));
        }
    }
    parts
}

/// Water from a bowl at the edge of a terrace's top into one at its foot.
fn cascade(x: f32, z: f32, top: f32, foot: f32) -> Vec<Generator> {
    let bowl = |at: [f32; 3], r: f32| {
        let line = [
            (0.0, -0.42),
            (r * 0.35, -0.40),
            (r * 0.85, -0.10),
            (r, 0.14),
            (r * 0.93, 0.16),
            (r * 0.86, 0.06),
            (0.0, 0.05),
        ];
        [
            firm(cut_round(&line, 20, at, Coat::Pale)),
            cut_round(
                &[(0.0, 0.0), (r * 0.89, 0.0), (r * 0.87, 0.10), (0.0, 0.10)],
                20,
                at,
                Coat::Water,
            ),
        ]
    };
    let mut parts = Vec::from(bowl([x, top + 0.30, z - 0.10], 0.78));
    parts.extend(bowl([x, foot + 0.32, z - 0.72], 1.05));
    let fall = top + 0.30 - foot - 0.30;
    parts.push(tipped(
        cushion(
            [0.40, fall / 2.0 + 0.10, 0.05],
            [0.5, 0.4],
            [8, 12],
            [x, foot + 0.38 + fall / 2.0, z - 0.90],
            Coat::Water,
        ),
        quat_x(-0.05),
    ));
    parts
}

/// A terrace slab and what it carries: a stair up to it from `y_from`, a
/// balustrade along its front either side of a `gap` wide opening, blossom
/// over its edge, and `extra` parts standing on it.
fn terrace(t: &Terrace, y_from: f32, gap: f32, stair_n: usize, extra: Vec<Generator>) -> Generator {
    let deep = t.back - t.front;
    let mid = (t.front + t.back) * 0.5;
    let high = t.top - y_from;
    let slab = firm(worn(
        [t.half_x * 2.0, high, deep],
        0.70,
        [0.0, (y_from + t.top) * 0.5, mid],
        Coat::Stone,
    ));
    // A pale coping round the top, over a thread of gold.
    let mut parts = vec![
        firm(worn(
            [t.half_x * 2.0 + 0.24, 0.20, deep + 0.24],
            0.78,
            [0.0, t.top - 0.08, mid],
            Coat::Stone,
        )),
        worn(
            [t.half_x * 2.0 + 0.10, 0.07, deep + 0.10],
            0.74,
            [0.0, t.top - 0.27, mid],
            Coat::Gold,
        ),
    ];
    let run = 0.4 * stair_n as f32;
    let [front, face] = [t.front - run, t.front - 0.08];
    parts.extend(stairs(gap - 0.3, front, face, y_from, t.top, stair_n));
    for e in [-1.0_f32, 1.0] {
        let [from, to] = [e * (gap * 0.5 + 0.25), e * (t.half_x - 0.75)];
        parts.extend(rail(from, to, t.top, t.front + 0.35));
        for i in 0..if t.top > 5.0 { 1 } else { 2 } {
            let x = from + (to - from) * [0.45, 0.90][i];
            let seed = i + (t.half_x as usize) + 5 * (e > 0.0) as usize;
            let coat = [Coat::Blossom, Coat::Leaf][(i + (e > 0.0) as usize) % 2];
            let half = [1.15 - 0.15 * i as f32, 0.32, 0.55];
            parts.push(tuft([x, t.top + 0.04, t.front - 0.10], half, 6, seed, coat));
            let long = (high * 0.62).min(1.15);
            parts.push(wisteria(
                [x + e * 0.32, t.top - 0.02, t.front - 0.34],
                long,
                0.17,
            ));
        }
    }
    parts.extend(extra);
    nest(slab, parts)
}

/// A slender tower, `h` high to its chamber, that sways toward `sway` as it
/// climbs, under a hat of its own.
fn tower(foot: [f32; 3], r: f32, h: f32, sway: [f32; 2], slates: Coat) -> Vec<Generator> {
    let on = |t: f32, out: f32, thick: f32| {
        let [x, y, z] = plus(foot, [sway[0] * out, h * t, sway[1] * out]);
        [x, y, z, r * thick]
    };
    let top = {
        let [x, y, z, _] = on(1.0, 0.75, 1.0);
        [x, y, z]
    };
    let mut parts = vec![firm(limb(
        &[
            on(-0.01, 0.0, 1.55),
            on(0.05, 0.0, 1.20),
            on(0.25, 0.35, 0.92),
            on(0.50, 1.0, 0.78),
            on(0.78, 1.0, 0.74),
            on(0.93, 0.80, 0.86),
            on(1.0, 0.75, 1.22),
        ],
        [16, 3],
        Coat::Smooth,
    ))];

    let tall = r * 2.5;
    let wall = [
        (r * 1.18, -0.04),
        (r * 1.42, 0.10),
        (r * 1.42, 0.24),
        (r * 1.25, 0.34),
        (r * 1.25, tall),
        (0.0, tall),
    ];
    parts.push(firm(cut_round(&wall, 18, top, Coat::Smooth)));
    parts.push(hoop(
        [r * 1.43, 0.045],
        [6, 20],
        plus(top, [0.0, 0.17, 0.0]),
        Coat::Gold,
    ));
    for i in 0..3 {
        let turn = -FRAC_PI_2 + TAU * i as f32 / 3.0;
        let at = plus(top, round(turn, r * 1.235, tall * 0.60));
        let pane = cushion(
            [r * 0.27, tall * 0.28, 0.06],
            [1.0, 0.3],
            [10, 10],
            at,
            glass(i),
        );
        parts.push(tipped(pane, looking(turn)));
    }
    let hat = Hat {
        eaves: plus(top, [0.0, tall - 0.02, 0.0]),
        radius: r * 2.05,
        height: r * 5.6,
        lean: [-sway[0] * 1.5, -sway[1] * 1.5],
        slates,
        trim: Coat::Gold,
    };
    parts.extend(hat.build());
    parts.push(hat.band(0.48));
    parts.push(hat.drop());
    parts
}

/// The hall on the top terrace: a round wall of tall windows, its door open
/// on the light, and the great roof with petals along its hem.
fn hall(y: f32, z: f32) -> Vec<Generator> {
    const R: f32 = 4.05;
    const TALL: f32 = 4.70;
    let foot = [0.0, y, z];
    let wall = [
        (R + 0.35, -0.02),
        (R + 0.35, 0.36),
        (R + 0.08, 0.48),
        (R, 0.60),
        (R, TALL),
        (0.0, TALL),
    ];
    let mut parts = vec![firm(cut_round(&wall, 32, foot, Coat::Smooth))];
    let window = Lancet {
        half: 0.62,
        tall: 1.95,
        rows: 2,
        glass: 0,
    };
    for (i, turn) in [-0.98_f32, 0.98, -1.95, 1.95].into_iter().enumerate() {
        let turn = turn - FRAC_PI_2;
        let at = plus(foot, round(turn, R + 0.025, 1.15));
        parts.extend(
            Lancet {
                glass: i + 1,
                ..window
            }
            .at(at, looking(turn)),
        );
    }
    for i in 0..6 {
        // Stems up the wall between the windows, opening under the eaves.
        let turn = -FRAC_PI_2 + [-0.50, 0.50, -1.46, 1.46, -2.45, 2.45][i];
        let on = |out: f32, up: f32, thick: f32| {
            let [x, y, z] = plus(foot, round(turn, out, up));
            [x, y, z, thick]
        };
        parts.push(limb(
            &[
                on(R + 0.10, 0.40, 0.15),
                on(R + 0.12, 3.6, 0.10),
                on(R + 0.62, TALL + 0.02, 0.15),
            ],
            [7, 3],
            Coat::Gold,
        ));
    }
    // The door stands open on the light.
    let front = z - R;
    let way = |x: f32, up: f32, out: f32| [x, y + up, front - out];
    parts.push(lit(
        slab([1.72, 2.55, 0.12], way(0.0, 1.68, 0.0), Coat::Room),
        Lamp::Flame { over: 3.0 },
    ));
    parts.push(cushion(
        [0.86, 1.15, 0.06],
        [1.25, 0.3],
        [12, 12],
        way(0.0, 2.95, 0.0),
        Coat::Room,
    ));
    let head: Vec<[f32; 4]> = arch(1.0, 2.55, 0.17)
        .iter()
        .map(|&[ax, ay, az, r]| {
            let [px, py, pz] = way(ax, ay + 0.42, 0.10);
            [px, py, pz + az, r]
        })
        .collect();
    parts.push(limb(&head, [8, 3], Coat::Gold));
    for e in [-1.0_f32, 1.0] {
        let leaf = worn(
            [0.80, 2.60, 0.09],
            0.02,
            way(e * 1.12, 1.70, 0.42),
            Coat::IndigoPaint,
        );
        parts.push(tipped(leaf, quat_y(e * 1.05)));
    }
    parts.push(firm(cut_round(
        &[(1.55, 0.0), (1.55, 0.20), (0.0, 0.20)],
        24,
        [0.0, y - 0.02, front - 0.2],
        Coat::Smooth,
    )));
    let roof = Hat {
        eaves: plus(foot, [0.0, TALL + 0.22, 0.0]),
        radius: 5.15,
        height: 9.4,
        lean: [0.75, 0.30],
        slates: Coat::Violet,
        trim: Coat::Gold,
    };
    parts.extend(roof.build());
    parts.push(roof.band(0.26));
    parts.push(roof.band(0.58));
    for i in 0..11 {
        let turn = -FRAC_PI_2 + TAU * i as f32 / 11.0;
        let at = plus(roof.eaves, round(turn, 5.02, -0.26));
        let petal = cushion(
            [1.22, 0.56, 0.07],
            [1.3, 0.8],
            [8, 14],
            at,
            [Coat::Wisteria, Coat::VioletPaint][i % 2],
        );
        parts.push(tipped(petal, quat_mul(looking(turn), quat_x(-0.35))));
    }
    let [x, ty, tz] = roof.tip();
    parts.extend(star([x, ty - 0.50, tz], 0.52, Coat::Gold));
    parts
}

/// The moon gate: a round stone ring standing on the lowest terrace at the
/// head of the water stair, a gold moon lying in it, a tree grown up one
/// side, and a lantern on either hand.
fn moon_gate(floor: f32, z: f32) -> Vec<Generator> {
    const R: f32 = 2.12;
    let heart = [0.0, floor + 1.74, z];
    let ring = |r: f32, thick: f32, back: f32, coat: Coat| {
        tipped(
            hoop([r, thick], [10, 40], plus(heart, [0.0, 0.0, back]), coat),
            upright(),
        )
    };
    let mut parts = vec![
        ring(R, 0.34, 0.0, Coat::Smooth),
        ring(R - 0.05, 0.07, -0.33, Coat::Gold),
        crescent(
            plus(heart, [0.0, 0.0, 0.0]),
            R + 0.52,
            0.24,
            0.55,
            Coat::Gold,
        ),
    ];
    parts.push(glint(plus(heart, [1.50, 2.35, 0.0]), 0.42, Coat::Gold));
    let trunk = [
        [2.95, 0.0, 0.25, 0.36],
        [2.75, 0.8, 0.20, 0.24],
        [2.85, 1.7, 0.10, 0.20],
        [2.45, 2.7, 0.15, 0.17],
        [2.05, 3.4, 0.10, 0.14],
        [1.20, 4.05, 0.05, 0.10],
        [0.30, 4.40, 0.05, 0.05],
    ]
    .map(|[x, up, back, r]| [x, floor + up - 0.05, z + back, r]);
    parts.push(limb(&trunk, [9, 3], Coat::Bark));
    for (i, (x, up, half)) in [
        (2.70, 2.75, [0.72, 0.46, 0.60]),
        (1.75, 3.95, [0.80, 0.42, 0.58]),
        (0.45, 4.42, [0.62, 0.30, 0.46]),
    ]
    .into_iter()
    .enumerate()
    {
        let at = [x, floor + up, z + 0.05];
        parts.push(tuft(
            at,
            half,
            13,
            i + 2,
            [Coat::Leaf, Coat::Blossom][(i > 0) as usize],
        ));
        parts.push(wisteria(
            plus(at, [0.10, -0.12, -0.30]),
            0.90 - 0.18 * i as f32,
            0.16,
        ));
    }
    for e in [-1.0_f32, 1.0] {
        let x = e * 3.42;
        parts.push(firm(limb(
            &[
                [x, floor - 0.02, z - 0.02, 0.17],
                [x, floor + 0.4, z - 0.02, 0.08],
                [x, floor + 2.5, z - 0.02, 0.06],
            ],
            [8, 3],
            Coat::Gold,
        )));
        let (arm, hook) = bracket([x, floor + 2.35, z + 0.02], 0.45);
        parts.push(arm);
        parts.extend(lantern(hook, 0.66, Some(Lamp::Flame { over: 2.2 })));
    }
    parts
}

/// A blossom tree on a terrace.
fn tree(foot: [f32; 3], e: f32, seed: usize) -> Vec<Generator> {
    let on = |[x, y, z]: [f32; 3], r: f32| {
        let [x, y, z] = plus(foot, [e * x, y, z]);
        [x, y, z, r]
    };
    let mut parts = vec![
        firm(limb(
            &[
                on([0.0, -0.1, 0.0], 0.46),
                on([0.05, 0.5, 0.0], 0.30),
                on([-0.20, 1.5, 0.05], 0.25),
                on([0.15, 2.5, -0.05], 0.20),
                on([0.70, 3.2, -0.15], 0.14),
                on([1.25, 3.6, -0.25], 0.06),
            ],
            [9, 3],
            Coat::Bark,
        )),
        limb(
            &[
                on([0.10, 2.3, 0.0], 0.15),
                on([-0.55, 3.0, 0.15], 0.11),
                on([-1.05, 3.7, 0.20], 0.05),
            ],
            [7, 3],
            Coat::Bark,
        ),
    ];
    for (i, (at, half)) in [
        ([1.05, 3.75, -0.20], [1.10, 0.62, 1.00]),
        ([-0.95, 3.90, 0.20], [1.00, 0.60, 0.95]),
    ]
    .into_iter()
    .enumerate()
    {
        let [x, y, z, _] = on(at, 0.0);
        parts.push(tuft([x, y, z], half, 14, seed + i, Coat::Blossom));
    }
    parts
}

fn build_tree() -> Generator {
    const HALL: f32 = 4.9;
    let mut high = hall(T3.top, HALL);
    for (e, r, h, back) in [
        (-1.0_f32, 0.72, 7.4, false),
        (1.0, 0.72, 8.6, false),
        (-1.0, 0.80, 10.6, true),
    ] {
        let z = if back { 10.8 } else { 0.0 };
        let slates = [Coat::Indigo, Coat::Violet][(back != (e > 0.0)) as usize];
        let sway = [e * 0.55, if back { 0.35 } else { -0.35 }];
        high.extend(tower([e * 6.0, T3.top, z], r, h, sway, slates));
    }
    let t3 = terrace(&T3, T2.top, 3.0, 6, high);

    let mut middle = Vec::new();
    for e in [-1.0_f32, 1.0] {
        middle.extend(tree([e * 8.6, T2.top, 2.2], e, 3 + (e > 0.0) as usize));
    }
    let t2 = terrace(&T2, T1.top, 4.0, 6, middle);

    let mut low = moon_gate(T1.top, T1.front + 0.55);
    for e in [-1.0_f32, 1.0] {
        low.extend(cascade(e * 5.4, T2.front, T2.top, T1.top));
    }
    // A gold ring let into the floor behind the gate.
    low.push(hoop(
        [1.75, 0.045],
        [5, 36],
        [0.0, T1.top + 0.015, -9.0],
        Coat::Gold,
    ));
    let t1 = terrace(&T1, 0.0, 6.2, 4, low);

    let mut palace = footing(24.0, 26.0, [0.0, -0.4], CLEARANCE);
    attach(&mut palace, t1);
    attach(&mut palace, t2);
    attach(&mut palace, t3);
    attach(
        &mut palace,
        fx::mana_motes([0.0, T3.top + 1.0, HALL - 6.0], 0xFAE1_A4E0),
    );
    palace.audio = fx::fae_chime();
    palace
}
