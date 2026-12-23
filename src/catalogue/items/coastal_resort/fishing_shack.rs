//! Fishing shack - the fishing hamlet's landmark (#972), long after the
//! season. A driftwood cottage on stilts under a sagging roof of shakes, its
//! shutters the blue of better years; and on its ridge, a little askew,
//! stands the tiled dome of a kiosk that a storm took off the pier and the
//! sea brought here. It has a lamp in it now, for the boats.
//!
//! About it is the work: nets on crooked poles, fish on a line, creels,
//! floats in colours the sun has eaten. It looks to the water.

use std::f32::consts::{FRAC_PI_2, PI};

use crate::catalogue::items::fx::light::{Lamp, lit};
use crate::catalogue::items::pirate::hull::Hull;
use crate::catalogue::items::util::{
    boss, carried, cut_round, firm, footing, hoop, id_quat, limb, nest, plus, quat_mul, quat_x,
    quat_y, quat_z, slab,
};
use crate::catalogue::{CatalogueEntry, Footprint, SitePreference, StructureRole};
use crate::pds::{Fp3, Generator};
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::RESORT_POOR;
use super::beach::{heap, oleander, palm, strung};
use super::coats::{Coat, Hue};
use super::crab_traps::{creel, fish_box};
use super::domes::{Swell, dome};
use super::drift::{boarding, catch, crooked, floats, jar, ladder, net, oars, washing};
use super::figures::{crab, gull, lifebelt};
use super::icing::{Awning, Head, Icing, bound, scallops, shell, slope, starfish, steps, window};

pub struct FishingShack;

impl CatalogueEntry for FishingShack {
    fn slug(&self) -> &'static str {
        "fishing_shack"
    }
    fn name(&self) -> &'static str {
        "Fishing Shack"
    }
    fn description(&self) -> &'static str {
        "A driftwood cottage on stilts with blue shutters, the dome of a lost kiosk on its ridge."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Landmark
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::CoastalResort]
    }
    fn prosperity_band(&self) -> ProsperityBand {
        RESORT_POOR
    }
    fn site(&self) -> SitePreference {
        SitePreference::Shore
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: CLEARANCE,
            min_spawn_dist: 36.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

const CLEARANCE: f32 = 8.0;
/// The deck's top, its half width, and its front and back edges.
const DECK: f32 = 0.72;
const SIDE: f32 = 4.4;
const EDGE: [f32; 2] = [-3.4, 4.0];
/// The cottage: its middle on X, half its width, its front and back walls,
/// the height of its walls and of its ridge over the deck.
const MID: f32 = -0.6;
const HALF: f32 = 2.6;
const WALL: [f32; 2] = [-0.8, 3.4];
const EAVES: f32 = 2.45;
const RIDGE: f32 = 5.15;

const BLUE: Coat = Coat::Paint(Hue::OldBlue);
const PALE: Coat = Coat::Paint(Hue::OldWhite);
const WOOD: Coat = Coat::Paint(Hue::Drift);

/// How far the roof has sunk at the depth `z`.
fn sunk(z: f32) -> f32 {
    let t = (z - WALL[0]) / (WALL[1] - WALL[0]);
    0.20 * (PI * t.clamp(0.0, 1.0)).sin()
}

/// The roof's height over the deck at `x` from its ridge.
fn pitch(x: f32) -> f32 {
    EAVES + (RIDGE - EAVES) * (1.0 - x.abs() / HALF)
}

fn deck() -> Vec<Generator> {
    let depth = EDGE[1] - EDGE[0];
    let mid = (EDGE[0] + EDGE[1]) / 2.0;
    let mut parts = vec![
        firm(slab(
            [2.0 * SIDE, 0.10, depth],
            [0.0, DECK - 0.075, mid],
            Coat::Lying(Hue::Drift, 0.16),
        )),
        footing(2.0 * SIDE - 1.2, depth - 1.2, [0.0, mid], CLEARANCE),
    ];
    // Its boards run to the front, no two of a length.
    let mut boards = Icing::new();
    let n = 30;
    let step = 2.0 * SIDE / n as f32;
    for i in 0..n {
        let x = -SIDE + step * (i as f32 + 0.5);
        let more = 0.07 * ((i * 7 % 5) as f32 - 1.0);
        let hue = [Hue::Drift, Hue::OldWhite, Hue::Drift, Hue::Deck, Hue::Drift][i * 3 % 5];
        boards.block(
            Coat::Paint(hue),
            [step * 0.93, 0.045, depth + 0.10 + more],
            [x, DECK - 0.0225 - 0.004 * (i % 2) as f32, mid],
        );
    }
    parts.push(boards.here());
    for (i, x) in [-4.15_f32, -1.4, 1.4, 4.15].into_iter().enumerate() {
        for (k, z) in [EDGE[0] + 0.25, 0.3, EDGE[1] - 0.25]
            .into_iter()
            .enumerate()
        {
            let bow = 0.05 * ((i + k) % 3) as f32 - 0.05;
            parts.push(firm(limb(
                &[
                    [x + 1.5 * bow, -1.4, z, 0.135],
                    [x + 1.9 * bow, -0.5, z + 0.03, 0.120],
                    [x, DECK - 0.10, z, 0.105],
                ],
                [8, 3],
                WOOD,
            )));
        }
    }
    parts.extend(steps(
        [MID, DECK, EDGE[0]],
        0.0,
        1.9,
        2,
        0.36,
        [Coat::Lying(Hue::Drift, 0.12), Coat::Paint(Hue::Deck)],
    ));
    parts
}

fn cottage() -> Vec<Generator> {
    let depth = WALL[1] - WALL[0];
    let mid = (WALL[0] + WALL[1]) / 2.0;
    let mut parts = vec![firm(slab(
        [2.0 * HALF - 0.10, EAVES + 0.1, depth - 0.10],
        [MID, DECK + EAVES / 2.0 - 0.05, mid],
        Coat::Dark,
    ))];
    let hues = [
        Hue::OldWhite,
        Hue::Drift,
        Hue::OldBlue,
        Hue::OldPink,
        Hue::OldWhite,
        Hue::Drift,
    ];
    let gable = |salt: usize| {
        boarding(
            2.0 * HALF,
            22,
            |x| pitch(x) - 0.10 - 0.08 * x.abs() / HALF,
            &hues,
            salt,
        )
    };
    let side = |salt: usize| boarding(depth, 18, |_| EAVES + 0.12, &hues, salt);
    parts.push(gable(3).part([MID, DECK, WALL[0] - 0.015], id_quat()));
    parts.push(gable(11).part([MID, DECK, WALL[1] + 0.015], quat_y(PI)));
    parts.push(side(21).part([MID - HALF - 0.021, DECK, mid], quat_y(FRAC_PI_2)));
    parts.push(side(31).part([MID + HALF + 0.021, DECK, mid], quat_y(-FRAC_PI_2)));
    // The roof in five lengths, each sunk its own way.
    let [front, back] = [WALL[0] - 0.75, WALL[1] + 0.45];
    let n = 5;
    let step = (back - front) / n as f32;
    let mut cap = Icing::new();
    for i in 0..n {
        let z = front + step * (i as f32 + 0.5);
        let low = sunk(z);
        let lift = 0.022 * (i % 2) as f32;
        let top = DECK + RIDGE + 0.13 - low + lift;
        for e in [-1.0, 1.0] {
            let out = HALF + 0.48 + 0.07 * ((i * 3 + (e > 0.0) as usize) % 3) as f32;
            let foot = DECK + pitch(out) + 0.13 - 0.6 * low + lift;
            parts.push(firm(slope(
                [MID + e * out, foot, z],
                [MID, top, z],
                [step + 0.10 + 0.008 * e, 0.10],
                Coat::Shakes,
            )));
        }
        let next = z + step;
        cap.block_turned(
            WOOD,
            [0.30, 0.055, step + 0.12],
            [MID, top + 0.005, z],
            quat_mul(
                quat_x(if i + 1 < n { sunk(next) - low } else { 0.02 } / step),
                quat_z(0.05 * (i as f32 - 2.0)),
            ),
        );
        for e in [-1.0, 1.0] {
            cap.block_turned(
                WOOD,
                [0.30, 0.040, step + 0.06],
                [MID + e * 0.13, top - 0.085, z],
                quat_z(-e * 0.80),
            );
        }
    }
    parts.push(cap.here());
    // The verge keeps the season's scallops, front and back.
    let run = HALF + 0.42;
    let rise = (RIDGE - EAVES) / HALF;
    let long = run * (1.0 + rise * rise).sqrt();
    let verge = scallops(long, 0.17, 13, [BLUE, PALE]);
    for (z, yaw) in [(front - 0.075, 0.0), (back + 0.075, PI)] {
        let mut both = Icing::new();
        for e in [-1.0, 1.0] {
            let middle = [e * run / 2.0, pitch(run / 2.0) + 0.115, 0.004 * e];
            both.set(&verge, middle, quat_z(-e * rise.atan()));
            let turn = quat_z(-e * rise.atan());
            both.block_turned(
                BLUE,
                [long, 0.10, 0.045],
                plus(middle, [0.0, 0.035, 0.009]),
                turn,
            );
        }
        parts.push(both.part([MID, DECK, z], quat_y(yaw)));
    }
    parts
}

/// The dome off the lost kiosk, on a box of boards astride the ridge.
fn lantern() -> Vec<Generator> {
    let r = 0.80;
    let mut walls = Icing::new();
    let mut side = Icing::new();
    side.set(
        &boarding(
            1.24,
            7,
            |_| 1.16,
            &[Hue::OldWhite, Hue::OldBlue, Hue::Drift],
            5,
        ),
        [0.0, 0.0, -0.60],
        id_quat(),
    );
    side.set(
        &window([0.52, 0.42], Head::Round, 2, None),
        [0.0, 0.28, -0.645],
        id_quat(),
    );
    walls.round(&side, 4, 0.0);
    let mut parts = vec![
        firm(slab([1.18, 1.12, 1.18], [0.0, 0.58, 0.0], Coat::Dark)),
        walls.here(),
    ];
    parts.push(cut_round(
        &[
            (0.0, 0.0),
            (0.86, 0.0),
            (0.98, 0.09),
            (0.98, 0.17),
            (0.0, 0.17),
        ],
        20,
        [0.0, 1.13, 0.0],
        PALE,
    ));
    parts.push(super::domes::fringe(
        [0.0, 1.22, 0.0],
        0.985,
        0.19,
        20,
        [PALE, BLUE],
    ));
    parts.extend(dome(
        [0.0, 1.29, 0.0],
        [r, 1.12],
        Swell::Onion,
        24,
        8,
        Hue::Turquoise,
    ));
    // Where tiles are gone a plank and a rag of net keep the rain out.
    let mut patch = Icing::new();
    patch.block_turned(WOOD, [0.46, 0.09, 0.03], [0.05, 0.0, 0.0], quat_z(0.25));
    patch.block_turned(PALE, [0.40, 0.09, 0.03], [0.0, 0.10, 0.008], quat_z(0.12));
    parts.push(patch.part([-0.42, 1.55, -0.78], quat_mul(quat_y(0.5), quat_x(-0.08))));
    let z = 0.55;
    let at = [MID, DECK + RIDGE - 0.62 - sunk(z), z];
    carried(parts, at, quat_mul(quat_z(-0.075), quat_x(-0.03)), 1.0)
}

/// Door and windows, the awning over them, what hangs on the front.
fn front() -> Vec<Generator> {
    let face = WALL[0] - 0.045;
    let mut parts = Vec::new();
    // A door in two halves, its upper one open inward on the lamplight.
    let mut door = Icing::new();
    door.block(Coat::Room, [0.94, 1.02, 0.02], [0.0, 1.50, -0.010]);
    door.block(BLUE, [0.98, 0.98, 0.07], [0.0, 0.50, -0.025]);
    for x in [-0.30, 0.0, 0.30] {
        door.block(
            Coat::Paint(Hue::Aqua),
            [0.23, 0.80, 0.02],
            [x, 0.50, -0.062],
        );
    }
    door.block_turned(BLUE, [0.98, 0.10, 0.024], [0.0, 0.50, -0.080], quat_z(0.66));
    door.block(PALE, [1.10, 0.06, 0.20], [0.0, 1.01, -0.06]);
    for e in [-1.0, 1.0] {
        door.block(PALE, [0.13, 2.10, 0.13], [e * 0.555, 1.03, -0.035]);
    }
    door.block(PALE, [1.36, 0.15, 0.15], [0.0, 2.11, -0.035]);
    door.block(Coat::Rope, [0.80, 0.03, 0.46], [0.0, 0.018, -0.42]);
    parts.push(door.part([MID, DECK, face], id_quat()));
    let glazed = window([0.86, 0.98], Head::Flat, 2, Some(BLUE));
    for (x, slack) in [(-2.62, 0.0), (1.42, 0.02)] {
        parts.push(glazed.part([x, DECK + 0.86, face + 0.015], quat_z(slack)));
        parts.push(fish_box(0.92, Hue::OldPink).part([x, DECK + 0.60, face - 0.30], id_quat()));
        parts.push(
            oleander(0.30, 0.45, Coat::Bloom, 9).part([x, DECK + 0.618, face - 0.30], id_quat()),
        );
        let mut feet = Icing::new();
        for e in [-1.0, 1.0] {
            feet.bar(WOOD, [e * 0.34, 0.0, -0.44], [e * 0.34, -0.34, -0.02], 0.05);
        }
        parts.push(feet.part([x, DECK + 0.60, face], id_quat()));
    }
    // The town's shell in the gable, crossed oars behind it.
    let badge = [MID, DECK + 3.12, face];
    parts.push(oars(1.75, Hue::OldBlue).part(plus(badge, [0.0, 0.36, -0.02]), id_quat()));
    parts.push(
        shell(0.62, 9, [Coat::Paint(Hue::OldPink), PALE], PALE)
            .part(plus(badge, [0.0, 0.0, -0.13]), id_quat()),
    );
    for (e, hue) in [(-1.0, Hue::Lemon), (1.0, Hue::Coral)] {
        parts.push(
            starfish(0.15, Coat::Paint(hue))
                .part(plus(badge, [e * 1.02, -0.02, -0.03]), quat_z(0.3 * e)),
        );
    }
    // The awning, more patch than cloth, on two posts from the beach.
    let awning = Awning {
        wide: 5.5,
        out: 1.95,
        fall: 0.52,
        skirt: 0.24,
        stripes: 11,
        coats: [Coat::Cloth(Hue::OldPink), Coat::Cloth(Hue::OldWhite)],
    };
    let hung = [MID, DECK + 2.58, WALL[0] - 0.05];
    let mut cloth = Icing::new();
    cloth.set(&awning.draw(), [0.0; 3], id_quat());
    for (x, z, hue, turn) in [
        (-1.72, -0.55, Hue::Aqua, 0.12),
        (0.66, -0.62, Hue::Lemon, -0.10),
        (1.95, -1.45, Hue::OldBlue, 0.08),
        (-0.52, -1.40, Hue::OldWhite, -0.06),
    ] {
        // It lies on the cloth's slope at that place.
        let half = awning.out / 2.0;
        let (y, fall) = if -z < half {
            (awning.fall * 0.62 * z / half, 0.62)
        } else {
            (-awning.fall * (0.62 + 0.38 * (-z - half) / half), 0.38)
        };
        let pitch = (awning.fall * fall / half).atan();
        cloth.block_turned(
            Coat::Cloth(hue),
            [0.42, 0.014, 0.36],
            [x, y + 0.010, z],
            quat_mul(quat_x(-pitch), quat_y(turn)),
        );
    }
    parts.push(cloth.part(hung, quat_z(0.012)));
    for (e, lean) in [(-1.0, 0.10), (1.0, -0.06)] {
        let x = MID + e * 2.62;
        parts.push(firm(crooked(
            [x + lean, DECK - 0.02, hung[2] - 1.93],
            [x, DECK + 2.04, hung[2] - 1.90],
            0.075,
            [0.05 * e, 0.02],
        )));
    }
    // A lantern by the door.
    let lamp = [MID + 0.86, DECK + 1.72, face - 0.24];
    let mut iron = Icing::new();
    iron.bar(Coat::Iron, [0.0, 0.32, 0.25], [0.0, 0.34, -0.02], 0.026);
    iron.bar(Coat::Iron, [0.0, 0.34, 0.0], [0.0, 0.20, 0.0], 0.016);
    iron.stump(
        Coat::Iron,
        [0.20, 0.09, 0.20],
        [0.0, 0.155, 0.0],
        id_quat(),
        0.7,
    );
    iron.block(Coat::Iron, [0.17, 0.035, 0.17], [0.0, -0.135, 0.0]);
    let mut wire = Icing::new();
    wire.block(Coat::Iron, [0.014, 0.25, 0.014], [0.082, -0.005, 0.0]);
    iron.round(&wire, 4, 0.785);
    parts.push(iron.part(lamp, id_quat()));
    parts.push(lit(
        boss([0.070, 0.105, 0.070], [8, 12], lamp, Coat::Globe),
        Lamp::Bulb { over: 1.7 },
    ));
    parts
}

/// The work: nets and fish on crooked poles, creels, floats.
fn work() -> Vec<Generator> {
    let x = SIDE - 0.28;
    let poles = [
        (
            [x, 0.0, EDGE[0] + 0.30],
            [x + 0.10, DECK + 2.95, EDGE[0] + 0.25],
        ),
        ([x, 0.0, 0.10], [x - 0.05, DECK + 2.72, 0.12]),
        ([x, 0.0, 3.30], [x + 0.06, DECK + 2.90, 3.35]),
    ];
    let mut parts = Vec::new();
    for (i, (foot, head)) in poles.into_iter().enumerate() {
        parts.push(firm(crooked(
            foot,
            head,
            0.080,
            [0.05 - 0.05 * i as f32, 0.04],
        )));
    }
    let heads = poles.map(|(_, head)| plus(head, [0.0, -0.10, 0.0]));
    let mut lines = Icing::new();
    for (i, pair) in heads.windows(2).enumerate() {
        let mid = [0, 1, 2].map(|k| (pair[0][k] + pair[1][k]) / 2.0);
        let wide = (pair[1][2] - pair[0][2]) * 0.92;
        lines.set(
            &net(wide, [1.75, 1.35][i], [7, 4]),
            plus(mid, [0.0, -0.10, 0.0]),
            quat_y(-FRAC_PI_2),
        );
        lines.set(
            &strung(pair[0], pair[1], 0.12, 6, &floats(0.075)),
            [0.0, -0.02, 0.0],
            id_quat(),
        );
    }
    parts.push(lines.here());
    // Fish drying over the deck's front corner.
    let inner = [2.55, DECK + 2.30, EDGE[0] + 0.42];
    parts.push(firm(crooked(
        [2.62, 0.0, EDGE[0] + 0.40],
        plus(inner, [0.0, 0.14, 0.0]),
        0.070,
        [-0.04, 0.03],
    )));
    let outer = [heads[0][0], DECK + 2.26, heads[0][2]];
    let mut rack = Icing::new();
    rack.bar(WOOD, inner, outer, 0.055);
    rack.set(&catch(inner, outer, 5, 0.62), [0.0, -0.05, 0.0], id_quat());
    parts.push(rack.here());
    // Creels under the nets, a jar, a coil of floats.
    let one = creel();
    for (at, yaw) in [
        ([3.42, DECK, 0.95], 1.45),
        ([3.46, DECK, 1.86], 1.62),
        ([3.44, DECK + 0.33, 1.38], 1.52),
    ] {
        parts.push(one.part(at, quat_y(yaw)));
    }
    parts.push(firm(slab(
        [0.44, 0.50, 1.60],
        [3.44, DECK + 0.29, 1.40],
        Coat::Net,
    )));
    parts.extend(jar([2.52, DECK, 0.05], 0.72, Hue::OldBlue));
    parts.extend(jar([2.46, DECK, -0.60], 0.50, Hue::Aqua));
    parts.push(fish_box(0.62, Hue::OldBlue).part([3.40, DECK, -1.30], quat_y(0.3)));
    let mut heaped = Icing::new();
    for (i, [x, y, z]) in [
        [-0.14, 0.12, 0.05],
        [0.06, 0.13, -0.06],
        [0.17, 0.12, 0.08],
        [0.0, 0.26, 0.02],
    ]
    .into_iter()
    .enumerate()
    {
        heaped.set(&floats(0.10)[i], [x, y, z], quat_z(0.5 * i as f32 - 0.6));
    }
    parts.push(heaped.part([3.40, DECK, -1.30], quat_y(0.3)));
    parts
}

/// The side toward the land: a store under a lean-to, the loft's hatch with
/// its ladder, washing on a line.
fn behind() -> Vec<Generator> {
    let face = WALL[1] + 0.045;
    let mut parts = Vec::new();
    // The store against the cottage's left side.
    let [x0, x1] = [-SIDE + 0.06, MID - HALF - 0.05];
    let [z0, z1] = [0.70, 3.10];
    let mid = [(x0 + x1) / 2.0, DECK, (z0 + z1) / 2.0];
    parts.push(firm(slab(
        [x1 - x0 - 0.06, 1.86, z1 - z0 - 0.06],
        plus(mid, [0.0, 0.91, 0.0]),
        Coat::Dark,
    )));
    let pink = [Hue::OldPink, Hue::Drift, Hue::OldPink, Hue::OldWhite];
    let slant = |x: f32| 2.03 + 0.42 * x / (x1 - x0);
    parts.push(boarding(x1 - x0, 6, slant, &pink, 41).part([mid[0], DECK, z0], id_quat()));
    parts.push(boarding(x1 - x0, 6, |x| slant(-x), &pink, 45).part([mid[0], DECK, z1], quat_y(PI)));
    parts.push(
        boarding(z1 - z0, 11, |_| 1.84, &pink, 51).part([x0, DECK, mid[2]], quat_y(FRAC_PI_2)),
    );
    parts.push(slope(
        [x0 - 0.22, DECK + 1.80, mid[2]],
        [x1 + 0.06, DECK + 2.42, mid[2]],
        [z1 - z0 + 0.40, 0.09],
        Coat::Shakes,
    ));
    let mut hatch = Icing::new();
    hatch.block(BLUE, [0.70, 1.52, 0.05], [0.0, 0.80, 0.0]);
    for y in [0.32, 1.28] {
        hatch.block(PALE, [0.72, 0.11, 0.03], [0.0, y, -0.035]);
    }
    hatch.set(&starfish(0.13, PALE), [0.0, 0.82, -0.045], id_quat());
    parts.push(hatch.part([x0 - 0.035, DECK, mid[2]], quat_y(FRAC_PI_2)));
    // The back wall: a window, and the loft's hatch over it.
    parts.push(
        window([0.86, 0.90], Head::Flat, 2, Some(BLUE))
            .part([MID + 0.95, DECK + 0.95, face - 0.015], quat_y(PI)),
    );
    let mut loft = Icing::new();
    loft.block(BLUE, [0.95, 1.05, 0.05], [0.0, 0.52, 0.0]);
    loft.block_turned(PALE, [1.20, 0.10, 0.03], [0.0, 0.52, -0.035], quat_z(0.80));
    for e in [-1.0, 1.0] {
        loft.block(PALE, [0.10, 1.15, 0.09], [e * 0.52, 0.52, 0.0]);
    }
    loft.block(PALE, [1.30, 0.11, 0.12], [0.0, 1.12, 0.0]);
    loft.bar(WOOD, [0.0, 1.42, 0.10], [0.0, 1.48, -0.85], 0.09);
    loft.bar(Coat::Rope, [0.0, 1.44, -0.78], [0.0, -1.60, -0.80], 0.018);
    loft.block(Coat::Iron, [0.05, 0.12, 0.05], [0.0, -1.62, -0.80]);
    parts.push(loft.part([MID, DECK + 2.60, face], quat_y(PI)));
    parts.push(ladder(2.75).part([MID - 1.10, DECK, face + 0.70], id_quat()));
    parts.extend(lifebelt(
        [MID + 2.10, DECK + 2.02, face + 0.09],
        0.26,
        Coat::Paint(Hue::OldPink),
    ));
    // The stove's pipe has been mended twice.
    let pipe = [MID + 1.45, WALL[1] - 0.85];
    let from = DECK + pitch(1.45) - 0.2;
    parts.push(limb(
        &[
            [pipe[0], from, pipe[1], 0.115],
            [pipe[0], from + 0.80, pipe[1], 0.115],
            [pipe[0] + 0.10, from + 1.05, pipe[1], 0.115],
            [pipe[0] + 0.12, from + 1.75, pipe[1] + 0.03, 0.110],
        ],
        [10, 2],
        Coat::Rust,
    ));
    let mut cowl = Icing::new();
    cowl.stump(
        Coat::Iron,
        [0.42, 0.18, 0.42],
        [0.0, 0.22, 0.0],
        id_quat(),
        0.85,
    );
    for e in [-1.0, 1.0] {
        cowl.block(Coat::Iron, [0.03, 0.22, 0.05], [e * 0.10, 0.06, 0.0]);
    }
    parts.push(cowl.part([pipe[0] + 0.12, from + 1.72, pipe[1] + 0.03], id_quat()));
    // Washing between two poles in the sand.
    let line = [[-3.7, 2.42, 5.55], [2.9, 2.30, 5.75]];
    for (i, [x, y, z]) in line.into_iter().enumerate() {
        parts.push(crooked(
            [x, -0.35, z],
            [x, y + 0.14, z],
            0.062,
            [0.05 - 0.09 * i as f32, 0.0],
        ));
    }
    parts.push(washing(line[0], line[1], 7).here());
    parts
}

/// A skiff drawn up beside the steps, and the beach about it.
fn beach() -> Vec<Generator> {
    const SKIFF: Hull = Hull {
        fore: 1.55,
        aft: 1.30,
        beam: 0.66,
        depth: 0.56,
        sheer: [0.30, 0.12],
        rocker: [0.18, 0.05],
        rake: 0.12,
        transom: 0.70,
        bilge: 1.38,
        strakes: 5,
        over: false,
    };
    let mut skiff = SKIFF.planks(&[PALE, PALE, PALE, BLUE, BLUE], [-1.0, 0.995]);
    skiff.extend(SKIFF.wale(1.0, 0.030, [-1.01, 0.99], Coat::Paint(Hue::OldPink)));
    skiff.push(SKIFF.keelson(0.045, 0.14, WOOD));
    skiff.extend(SKIFF.board(0.05, &[PALE, PALE, BLUE, BLUE, BLUE]));
    skiff.push(firm(slab(
        [1.9, 0.10, 0.62],
        [0.0, 0.16, 0.0],
        Coat::Lying(Hue::Drift, 0.1),
    )));
    for t in [-0.45_f32, 0.35] {
        let [x, y, z] = SKIFF.skin(t, 1.0, 1.0);
        skiff.push(slab([0.22, 0.04, 1.84 * z], [x, y - 0.12, 0.0], WOOD));
    }
    skiff.push(net(1.1, 0.42, [5, 2]).part([0.05, 0.60, -0.70], quat_mul(quat_x(0.10), id_quat())));
    // It lies on its bilge as boats do.
    let turn = quat_mul(quat_y(-1.15), quat_x(-0.20));
    let mut parts = carried(skiff, [-3.6, 0.10, -5.1], turn, 1.0);
    let mut sand = heap([1.5, 1.5], 0.16);
    sand.transform.translation = Fp3([-3.6, 0.0, -5.1]);
    parts.push(sand);
    parts.extend(palm([-4.95, -0.10, 3.70], 6.9, 2.05, [0.85, -0.55]));
    parts.extend(gull([MID, DECK + RIDGE + 0.165 - sunk(3.3), 3.30], 0.7));
    parts.extend(gull([SIDE - 0.28 + 0.10, DECK + 2.94, EDGE[0] + 0.25], 2.5));
    parts.extend(crab([1.15, 0.0, -4.45], -0.4, 1.3));
    // A rope along the deck's front, its posts short of one.
    let mut fence = Icing::new();
    for x in [-4.15_f32, -1.95, 0.75, 2.10] {
        fence.stump(
            WOOD,
            [0.13, 0.78, 0.13],
            [x, DECK + 0.36, EDGE[0] + 0.12],
            quat_z(0.05 * (3.0 * x).sin()),
            0.15,
        );
    }
    let y = DECK + 0.64;
    let z = EDGE[0] + 0.12;
    fence.set(
        &strung([-4.15, y, z], [-1.95, y, z], 0.20, 5, &floats(0.070)),
        [0.0; 3],
        id_quat(),
    );
    fence.set(
        &strung([0.75, y, z], [2.10, y, z], 0.14, 3, &floats(0.070)),
        [0.0; 3],
        id_quat(),
    );
    parts.push(fence.here());
    parts.push(hoop(
        [0.16, 0.028],
        [6, 18],
        [1.55, DECK + 0.03, -2.70],
        Coat::Rope,
    ));
    parts.push(hoop(
        [0.13, 0.027],
        [6, 18],
        [1.56, DECK + 0.075, -2.69],
        Coat::Rope,
    ));
    parts
}

fn build_tree() -> Generator {
    let mut parts = deck();
    parts.extend(cottage());
    parts.extend(lantern());
    parts.extend(front());
    parts.extend(work());
    parts.extend(behind());
    parts.extend(beach());
    let root = parts.remove(0);
    let mut root = nest(root, bound(parts));
    root.audio = super::fx::sea_breeze();
    root
}
