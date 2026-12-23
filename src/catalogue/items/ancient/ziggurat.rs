//! Ziggurat - the kit's oldest neighbour, from between the two rivers.
//! Three terraces of brick, their crowns glazed blue with gold flowers and
//! stepped battlements, lions walking beside the stair; palms and vines on
//! the terraces, as people told of Babylon; and at the top, up one long
//! stair, a blue shrine with horns of gold and a light in its door.
//!
//! It stands in the Mesoamerican worlds as well, among other stepped
//! temples.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use crate::catalogue::items::fx::light::{Lamp, lit};
use crate::catalogue::items::util::{
    attach, battered, boss, carried, firm, footing, id_quat, jitter, limb, nest, plus, quat_mul,
    quat_x, quat_y, quat_z, slab, turned, worn,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::{ProsperityBand, ProsperityTier, ThemeArchetype};

use super::coats::Coat;
use super::fx;
use super::garden::{ivy, laurel, pot, pot_top, tripod};
use super::order::arch;
use super::relief::{Band, Relief, Run};
use crate::catalogue::items::util::bind_walls;

pub struct Ziggurat;

impl CatalogueEntry for Ziggurat {
    fn slug(&self) -> &'static str {
        "ziggurat"
    }
    fn name(&self) -> &'static str {
        "Ziggurat"
    }
    fn description(&self) -> &'static str {
        "Babylon's stepped temple: glazed blue walls, golden lions, palms on its terraces, a stair up to a lit shrine."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Landmark
    }
    fn prosperity_band(&self) -> ProsperityBand {
        ProsperityBand::range(ProsperityTier::Modest, ProsperityTier::Rich)
    }

    fn themes(&self) -> &'static [ThemeArchetype] {
        &[
            ThemeArchetype::AncientClassical,
            ThemeArchetype::Mesoamerican,
        ]
    }
    fn site(&self) -> crate::catalogue::SitePreference {
        crate::catalogue::SitePreference::Crest
    }

    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 18.0,
            min_spawn_dist: 60.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// A terrace: its plan, its middle on Z, its foot and its top.
struct Terrace {
    plan: [f32; 2],
    mid: f32,
    foot: f32,
    top: f32,
}

const FIRST: Terrace = Terrace {
    plan: [17.0, 15.6],
    mid: 0.7,
    foot: 0.0,
    top: 2.8,
};
const SECOND: Terrace = Terrace {
    plan: [11.8, 10.6],
    mid: 1.0,
    foot: 2.8,
    top: 5.2,
};
const THIRD: Terrace = Terrace {
    plan: [7.6, 6.6],
    mid: 1.4,
    foot: 5.2,
    top: 7.2,
};

/// How much a terrace leans in as it rises, and a stair's riser and tread.
const LEAN: f32 = 0.05;
const RISE: f32 = 0.4;
const TREAD: f32 = 0.40;
/// The stair's half width.
const STAIR: f32 = 1.45;

impl Terrace {
    fn front(&self) -> f32 {
        self.mid - self.plan[1] / 2.0
    }

    /// The body with piers up its sides, a red foot, the blue crown with its
    /// flowers between two gold lines, and battlements.
    fn build(&self) -> Vec<Generator> {
        let [w, d] = self.plan;
        let tall = self.top - self.foot;
        let crown = 0.62;
        let mut parts = vec![firm(battered(
            [w, tall - crown + 0.2, d],
            [0.0, self.foot - 0.1, self.mid],
            [LEAN * 0.8; 2],
            0.02,
            Coat::Brick,
        ))];
        let top = [w, d].map(|side| side * (1.0 - LEAN));
        parts.push(firm(slab(
            [top[0] + 0.10, crown, top[1] + 0.10],
            [0.0, self.top - crown / 2.0, self.mid],
            Coat::GlazedBlue,
        )));
        for (y, high, out) in [
            (self.top - crown, 0.10, 0.10),
            (self.top - 0.03, 0.10, 0.13),
        ] {
            parts.push(slab(
                [top[0] + 0.10 + out, high, top[1] + 0.10 + out],
                [0.0, y, self.mid],
                Coat::Gold,
            ));
        }
        // The floor within the battlements, a planted bed along each edge.
        parts.push(firm(slab(
            [top[0] - 0.44, 0.10, top[1] - 0.44],
            [0.0, self.top - 0.005, self.mid],
            Coat::Paving,
        )));
        let rim = [top[0] + 0.10, top[1] + 0.10];
        parts.push(Band::Rosettes(Coat::Cream, Coat::Gold).round_box(
            rim,
            [0.36, 0.07],
            0.01,
            [0.0, self.top - crown / 2.0, self.mid],
        ));
        // Battlements on three sides, and on the front to either side of the
        // stair, which comes up between them.
        let mut runs: Vec<Run> = (1..4)
            .map(|side| Run::beside(rim, 0.26, -0.14, side))
            .collect();
        let front = Run::beside(rim, 0.26, -0.14, 0);
        let gap = STAIR + 0.55;
        let long = front.long / 2.0 - gap;
        for hand in [-1.0, 1.0] {
            let at = plus(front.at, [hand * (gap + long / 2.0), 0.0, 0.0]);
            runs.push(Run { at, long, ..front });
        }
        parts.push(Band::Merlons(Coat::GlazedBlue).runs(
            &runs,
            [0.46, 0.26],
            [0.0, self.top + 0.23, self.mid],
        ));
        // The piers stand on the slope's foot and end under the crown.
        parts.push(Band::Piers(Coat::Brick, 1.18).round_box(
            [w * (1.0 - LEAN * 0.4), d * (1.0 - LEAN * 0.4)],
            [tall - crown + 0.05, 0.34],
            0.02,
            [0.0, self.foot + (tall - crown) / 2.0, self.mid],
        ));
        parts
    }
}

/// One flight up to `terrace`, solid step by step, and its two cheeks.
fn flight(terrace: &Terrace, half: f32) -> Vec<Generator> {
    let tall = terrace.top - terrace.foot;
    let n = (tall / RISE).round() as usize;
    let head = terrace.front() + 0.12;
    let mut parts = Vec::new();
    for i in 0..n {
        // The highest step lies at the wall, level with the terrace.
        let up = tall - RISE * i as f32;
        let z = head - TREAD * (i as f32 + 0.5) + 0.1;
        parts.push(firm(slab(
            [2.0 * half + 0.02 * (i % 2) as f32, up + 0.12, TREAD + 0.2],
            [0.0, terrace.foot + up / 2.0 - 0.06, z],
            [Coat::Stone, Coat::Paving][i % 2],
        )));
    }
    let run = TREAD * n as f32;
    for e in [-1.0, 1.0] {
        let x = e * (half + 0.24);
        // Cheeks in three steps, each with a gold lip.
        for k in 0..3 {
            let share = (k as f32 + 1.0) / 3.0;
            let high = tall * (1.0 - k as f32 / 3.0) + 0.16;
            let z = head - run * (share - 1.0 / 6.0) + 0.05;
            parts.push(firm(slab(
                [0.46 + 0.02 * (k % 2) as f32, high + 0.1, run / 3.0 + 0.04],
                [x, terrace.foot + high / 2.0 - 0.05, z],
                Coat::GlazedBlue,
            )));
            parts.push(slab(
                [0.54, 0.09, run / 3.0 + 0.10],
                [x, terrace.foot + high, z],
                Coat::Gold,
            ));
        }
    }
    parts
}

/// A lion on a wall that faces the front, about 1.7 m long, walking to +X
/// for an `e` of 1 and to -X for one of -1.
fn lion(e: f32) -> Relief {
    let [coat, mane] = [Coat::Cream, Coat::Gold];
    let mut lion = Relief::mirrored(1.0, e)
        .oval(coat, [-0.12, 0.05, 0.0], [0.54, 0.215], 0.16, 0.0)
        .oval(coat, [-0.50, 0.03, -0.01], [0.23, 0.245], 0.17, 0.0)
        .oval(mane, [0.34, 0.12, -0.02], [0.31, 0.31], 0.19, 0.0)
        .oval(Coat::Ochre, [0.50, 0.20, -0.03], [0.185, 0.185], 0.21, 0.0)
        .oval(coat, [0.58, 0.20, -0.045], [0.135, 0.125], 0.22, 0.0)
        .oval(coat, [0.70, 0.13, -0.056], [0.095, 0.075], 0.21, 0.0)
        .oval(Coat::Red, [0.735, 0.085, -0.058], [0.060, 0.022], 0.21, 0.0)
        .oval(
            Coat::Black,
            [0.62, 0.235, -0.062],
            [0.022, 0.022],
            0.21,
            0.0,
        )
        .oval(mane, [0.50, 0.345, -0.05], [0.050, 0.060], 0.19, 0.0);
    for (hip, knee, foot) in [
        ([0.36, -0.08], [0.50, -0.32], [0.56, -0.55]),
        ([0.22, -0.08], [0.20, -0.32], [0.12, -0.55]),
        ([-0.40, -0.06], [-0.34, -0.30], [-0.22, -0.55]),
        ([-0.58, -0.06], [-0.70, -0.30], [-0.70, -0.55]),
    ] {
        let at = |[x, y]: [f32; 2]| [x, y, -0.02];
        lion = lion
            .tube(coat, at(hip), at(knee), [0.115, 0.070])
            .tube(coat, at(knee), at(foot), [0.066, 0.050])
            .oval(
                mane,
                [foot[0] + 0.05, foot[1], -0.03],
                [0.095, 0.045],
                0.13,
                0.0,
            );
    }
    for (a, b) in [
        ([-0.68, 0.10], [-0.88, 0.02]),
        ([-0.88, 0.02], [-0.96, 0.20]),
        ([-0.96, 0.20], [-0.86, 0.36]),
    ] {
        lion = lion.tube(
            coat,
            [a[0], a[1], -0.01],
            [b[0], b[1], -0.01],
            [0.036, 0.030],
        );
    }
    lion.oval(mane, [-0.84, 0.40, -0.02], [0.070, 0.055], 0.10, 0.0)
}

/// A palm's frond, growing out along +X from the origin: a rib that climbs
/// to `up` and droops, `long` in all, and leaflets hanging from it by pairs.
fn frond(up: f32, long: f32, coat: Coat) -> Relief {
    let rib = |t: f32| {
        let drop = (0.45 + 0.3 * up) * t.powi(3);
        [long * t, up * (PI * t.min(0.9) / 1.1).sin() - drop, 0.0]
    };
    let mut frond = Relief::new(1.0);
    for i in 0..5 {
        let [a, b] = [i, i + 1].map(|i| rib(i as f32 / 5.0));
        let run = [b[0] - a[0], b[1] - a[1]];
        let middle = [0, 1, 2].map(|k| (a[k] + b[k]) / 2.0);
        // Along the run, its flat side up.
        let along = quat_mul(
            quat_z(run[1].atan2(run[0])),
            quat_mul(quat_y(FRAC_PI_2), quat_x(FRAC_PI_2)),
        );
        let wide = 0.058 - 0.008 * i as f32;
        frond = frond.blade(
            coat,
            middle,
            [wide, run[0].hypot(run[1]) + 0.02, 0.026],
            along,
        );
    }
    for i in 0..8 {
        let t = 0.16 + 0.105 * i as f32;
        let leaf = 0.46 * (1.15 - t);
        for e in [-1.0, 1.0] {
            // Out to its side, forward and down.
            let turn = quat_mul(quat_y(FRAC_PI_2 - e * 0.95), quat_x(FRAC_PI_2 + 0.42));
            let toward = turned(turn, [0.0, 1.0, 0.0]);
            let at = plus(rib(t), toward.map(|v| v * leaf * 0.48));
            frond = frond.blade(coat, at, [0.075, leaf, 0.012], turn);
        }
    }
    frond
}

/// A date palm: a ringed trunk that leans, a crown of fronds that arch.
fn palm(foot: [f32; 3], tall: f32, salt: usize) -> Vec<Generator> {
    let lean = [jitter(salt, 1) * 0.35, jitter(salt, 2) * 0.35];
    let trunk: Vec<[f32; 4]> = (0..=9)
        .map(|i| {
            let t = i as f32 / 9.0;
            let [x, y, z] = plus(foot, [lean[0] * t * t, tall * t - 0.05, lean[1] * t * t]);
            [x, y, z, [0.165, 0.135][i % 2] * (1.0 - 0.25 * t)]
        })
        .collect();
    let top = plus(foot, [lean[0], tall - 0.05, lean[1]]);
    let mut parts = vec![firm(limb(&trunk, [9, 2], Coat::Bark))];
    let fronds = [
        frond(0.62, 1.75, Coat::Laurel),
        frond(0.40, 1.95, Coat::Cypress),
        frond(0.16, 1.80, Coat::Laurel),
    ];
    for i in 0..11 {
        let turn = i as f32 * 2.4 + 0.4 * jitter(i, salt);
        parts.push(fronds[i % 3].at(top, quat_y(turn)));
    }
    let mut dates = Relief::new(1.0);
    for i in 0..3 {
        let turn = i as f32 * TAU / 3.0 + 0.5;
        dates = dates.tube(
            Coat::Ochre,
            [0.12 * turn.cos(), 0.0, 0.12 * turn.sin()],
            [0.30 * turn.cos(), -0.42, 0.30 * turn.sin()],
            [0.05, 0.11],
        );
    }
    parts.push(dates.at(top, id_quat()));
    parts
}

/// The shrine: blue glaze over a red foot, a gold arch round a lit door,
/// battlements, and a pair of horns on its roof.
fn shrine() -> Vec<Generator> {
    let foot = THIRD.top;
    let [w, d, tall] = [4.1, 3.5, 2.75];
    let mid = THIRD.mid + 0.45;
    let front = mid - d / 2.0;
    let mut parts = vec![
        firm(slab(
            [w, tall + 0.1, d],
            [0.0, foot + tall / 2.0 - 0.05, mid],
            Coat::GlazedBlue,
        )),
        firm(slab(
            [w + 0.12, 0.46, d + 0.12],
            [0.0, foot + 0.18, mid],
            Coat::RedWall,
        )),
        slab(
            [w + 0.17, 0.07, d + 0.17],
            [0.0, foot + 0.42, mid],
            Coat::Gold,
        ),
        slab(
            [w + 0.10, 0.08, d + 0.10],
            [0.0, foot + tall - 0.62, mid],
            Coat::Gold,
        ),
        firm(worn(
            [w + 0.30, 0.16, d + 0.30],
            0.03,
            [0.0, foot + tall - 0.02, mid],
            Coat::Gold,
        )),
    ];
    parts.push(Band::Rosettes(Coat::Cream, Coat::Gold).round_box(
        [w, d],
        [0.36, 0.07],
        0.01,
        [0.0, foot + tall - 0.34, mid],
    ));
    parts.push(Band::Merlons(Coat::GlazedBlue).round_box(
        [w + 0.2, d + 0.2],
        [0.46, 0.26],
        -0.13,
        [0.0, foot + tall + 0.27, mid],
    ));
    // Piers at the corners and by the door.
    for x in [-w / 2.0 + 0.16, w / 2.0 - 0.16, -1.02, 1.02] {
        parts.push(firm(slab(
            [0.40, tall - 0.6, 0.30],
            [x, foot + tall / 2.0 - 0.32, front],
            Coat::GlazedBlue,
        )));
    }
    // The door: dark, and a light deep in it.
    parts.push(lit(
        slab(
            [0.86, 1.52, 0.10],
            [0.0, foot + 0.76, front - 0.015],
            Coat::Flame,
        ),
        Lamp::Flame { over: 1.2 },
    ));
    parts.push(
        Relief::new(1.0)
            .oval(Coat::Flame, [0.0, 1.52, 0.012], [0.43, 0.43], 0.10, 0.0)
            .bar(Coat::Gold, [-0.51, 0.76, -0.05], [0.17, 1.54, 0.24], 0.0)
            .bar(Coat::Gold, [0.51, 0.76, -0.05], [0.17, 1.54, 0.24], 0.0)
            // A curtain drawn half aside.
            .bar(
                Coat::Purple,
                [-0.33, 0.95, -0.075],
                [0.20, 1.90, 0.05],
                0.02,
            )
            .bar(Coat::Red, [-0.20, 1.00, -0.070], [0.11, 1.84, 0.05], 0.04)
            .bar(
                Coat::Purple,
                [0.37, 0.95, -0.075],
                [0.13, 1.90, 0.05],
                -0.02,
            )
            .at([0.0, foot, front - 0.015], id_quat()),
    );
    parts.push(arch(
        0.43,
        [0.19, 0.24],
        11,
        Coat::Blue,
        [0.0, foot + 1.52, front - 0.06],
        0.0,
    ));
    // The horns.
    for e in [-1.0, 1.0] {
        let y = foot + tall + 0.05;
        parts.push(limb(
            &[
                [e * 0.42, y, mid, 0.20],
                [e * 0.86, y + 0.36, mid, 0.185],
                [e * 1.14, y + 0.86, mid, 0.145],
                [e * 1.12, y + 1.36, mid, 0.090],
                [e * 0.90, y + 1.74, mid, 0.022],
            ],
            [12, 4],
            Coat::Gold,
        ));
    }
    parts.push(firm(worn(
        [1.5, 0.34, 0.9],
        0.05,
        [0.0, foot + tall + 0.14, mid],
        Coat::GlazedBlue,
    )));
    parts.push(boss(
        [0.34, 0.34, 0.10],
        [10, 20],
        [0.0, foot + tall + 0.66, mid],
        Coat::Gold,
    ));
    parts
}

fn build_tree() -> Generator {
    let sole = firm(worn(
        [18.4, 0.60, 17.0],
        0.05,
        [0.0, -0.08, FIRST.mid],
        Coat::Paving,
    ));
    let mut parts = Vec::new();
    for (terrace, half) in [(&FIRST, STAIR), (&SECOND, STAIR), (&THIRD, STAIR - 0.1)] {
        parts.extend(terrace.build());
        parts.extend(flight(terrace, half));
    }
    parts.extend(shrine());
    // Lions beside the stair, walking toward it, on fields of blue.
    for (terrace, far) in [(&FIRST, 4.55), (&SECOND, 3.75)] {
        let y = terrace.foot + 1.02;
        let face = terrace.front() + terrace.plan[1] * LEAN * 0.4 * 0.42 - 0.06;
        for e in [-1.0, 1.0] {
            parts.push(slab(
                [2.36, 1.48, 0.34],
                [e * far, y, face],
                Coat::GlazedBlue,
            ));
            let frame = Relief::new(1.0)
                .bar(Coat::Gold, [0.0, 0.76, 0.0], [2.46, 0.08, 0.36], 0.0)
                .bar(Coat::Gold, [0.0, -0.76, 0.0], [2.46, 0.08, 0.36], 0.0);
            parts.push(frame.at([e * far, y, face - 0.01], id_quat()));
            parts.push(lion(-e).at([e * far, y, face - 0.17], id_quat()));
        }
    }
    // The gardens: palms at the corners, shrubs in pots, vines over the
    // edges.
    let top = FIRST.top;
    parts.extend(palm([-7.0, top, -5.4], 3.7, 3));
    parts.extend(palm([7.1, top, -5.2], 3.3, 8));
    parts.extend(palm([6.9, top, 6.9], 3.9, 12));
    parts.extend(palm([-6.9, top, 7.0], 3.1, 17));
    for ([x, z], y, salt) in [
        ([-4.9, -5.6], top, 1),
        ([5.0, -5.7], top, 2),
        ([-4.6, -2.95], SECOND.top, 4),
        ([4.6, -2.95], SECOND.top, 5),
        ([-7.2, 0.9], top, 6),
        ([7.2, 1.1], top, 7),
    ] {
        parts.extend(pot(0.32, [x, y - 0.01, z], Coat::Blue));
        parts.extend(laurel(
            [x, y + pot_top(0.32), z],
            1.35 + 0.15 * jitter(salt, 3),
            0.44,
            salt,
        ));
    }
    // Beds of green along the terraces' sides and backs.
    for terrace in [&FIRST, &SECOND] {
        let [w, d] = terrace.plan.map(|side| side * (1.0 - LEAN) - 1.35);
        let y = terrace.top + 0.14;
        for (size, x, z) in [
            ([0.62, d - 1.4], -w / 2.0, terrace.mid),
            ([0.62, d - 1.4], w / 2.0, terrace.mid),
            ([w - 1.4, 0.62], 0.0, terrace.mid + d / 2.0),
        ] {
            let [wide, deep] = size;
            parts.push(firm(worn(
                [wide, 0.42, deep],
                0.14,
                [x, y, z],
                Coat::Laurel,
            )));
        }
    }
    for (terrace, turn, xs) in [
        (&FIRST, 0.0, vec![-7.2, 7.0]),
        (&SECOND, 0.0, vec![-5.2, 5.1]),
        (&FIRST, FRAC_PI_2, vec![-4.0, 3.2]),
        (&FIRST, -FRAC_PI_2, vec![-3.0, 4.2]),
        (&FIRST, PI, vec![-5.0, 1.0, 6.0]),
        (&SECOND, PI, vec![-3.0, 2.6]),
    ] {
        let half = if turn.sin().abs() > 0.5 {
            terrace.plan[0] / 2.0
        } else {
            terrace.plan[1] / 2.0
        };
        for (k, x) in xs.into_iter().enumerate() {
            let at = |dx: f32, y: f32, out: f32| [x + dx, y, -half * (1.0 - LEAN) - out];
            let y = terrace.top;
            let vine = ivy(
                &[
                    at(0.0, y + 0.10, -0.10),
                    at(0.05, y + 0.26, 0.10),
                    at(0.10, y - 0.25, 0.26),
                    at(-0.08, y - 0.95, 0.36),
                    at(0.06, y - 1.65, 0.42),
                ],
                26,
                k + 20,
            );
            parts.extend(carried(vine, [0.0, 0.0, terrace.mid], quat_y(turn), 1.0));
        }
    }
    // Two fires at the stair's foot.
    let mut fires = Vec::new();
    for e in [-1.0, 1.0] {
        let foot = [e * 2.55, 0.20, FIRST.front() - 0.55];
        parts.extend(tripod(foot, 1.15, Some(Lamp::Flame { over: 1.4 })));
        fires.push([foot[0], foot[1] + 1.10, foot[2]]);
    }
    let mut temple = nest(sole, bind_walls(parts));
    attach(&mut temple, footing(18.2, 16.8, [0.0, FIRST.mid], 18.0));
    let run = TREAD * 7.0;
    attach(
        &mut temple,
        footing(4.2, run + 0.8, [0.0, FIRST.front() - run / 2.0], 18.0),
    );
    for (i, fire) in fires.into_iter().enumerate() {
        attach(&mut temple, fx::brazier_flame(fire, 0x216 + i as u64));
    }
    temple
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pds::PrimCommon;

    #[test]
    fn shrine_doorway_glows() {
        fn any_emissive(g: &Generator) -> bool {
            let own = match &g.kind {
                crate::pds::GeneratorKind::Cuboid {
                    common: PrimCommon { material, .. },
                    ..
                } => material.emission_strength.0 > 1.0,
                _ => false,
            };
            own || g.children.iter().any(any_emissive)
        }
        assert!(any_emissive(&Ziggurat.build("")));
    }
}
