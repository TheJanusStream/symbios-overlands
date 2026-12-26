//! Foundry - a Steampunk secondary (#972): the bell founders. A great bottle
//! furnace of cream tiles, belted in brass, opens at its top like a flower;
//! beside it a glass barrel stands on iron stems with the peacock's fan for
//! its gables, and under the glass the trip hammer works: a turbine drives a
//! pinion, the pinion a wheel, and four cams on the wheel's shaft press down
//! the hammer's tail.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use crate::catalogue::items::util::{
    bind, bind_walls, block, boss, cut_round, disc, firm, footing, hoop, id_quat, nest, plus,
    quat_x, quat_y, quat_z, round_x, slab, thrown, turned, turning,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::making::light::{Lamp, lit};
use crate::pds::{Fp, Generator, Spin, SpinTerm};
use crate::seeded::ThemeArchetype;

use super::coats::Coat;
use super::fittings::{gauge, handwheel, pipe};
use super::flora::{bracket, bud, crest, fan, lily};
use super::fx;
use super::gears::{Run, Wheel, shaft, sideways};
use crate::catalogue::items::steampunk::coats::Wrought;
use crate::making::wrought::{P, arc};

pub struct Foundry;

impl CatalogueEntry for Foundry {
    fn slug(&self) -> &'static str {
        "foundry"
    }
    fn name(&self) -> &'static str {
        "Foundry"
    }
    fn description(&self) -> &'static str {
        "Bell foundry: a tiled bottle furnace, and a trip hammer driven by gears under glass."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    /// Leads a settlement of its theme as its landmark (#1783).
    fn leads(&self) -> bool {
        true
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Steampunk]
    }
    fn prosperity_band(&self) -> crate::seeded::ProsperityBand {
        super::STEAM_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 9.0,
            min_spawn_dist: 42.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

const FLOOR: f32 = 0.32;
/// The furnace's middle, and its outline over the yard.
const BOTTLE: [f32; 2] = [-2.75, 0.75];
const OUTLINE: [(f32, f32); 11] = [
    (2.95, 0.45),
    (3.08, 1.55),
    (3.04, 2.75),
    (2.72, 4.10),
    (2.10, 5.55),
    (1.48, 7.00),
    (1.10, 8.40),
    (0.98, 9.50),
    (1.06, 10.10),
    (1.34, 10.60),
    (1.50, 10.75),
];

/// The furnace's radius at `y` over the yard.
fn wide(y: f32) -> f32 {
    let on = OUTLINE.windows(2).find(|w| y <= w[1].1);
    let [(a, low), (b, high)] = on.map_or([OUTLINE[9], OUTLINE[10]], |w| [w[0], w[1]]);
    a + (b - a) * (y - low) / (high - low)
}

/// The glasshouse: its middle, half its width, where its vault springs, and
/// its two ends.
const HOUSE: f32 = 4.00;
const SPAN: f32 = 2.75;
const SPRING: f32 = FLOOR + 3.05;
const ENDS: [f32; 2] = [-3.7, 3.7];

/// The hammer's pin, the reach of its two arms, and the anvil's top.
const PIN: [f32; 3] = [3.55, FLOOR + 1.42, 0.10];
const HEAD: f32 = 2.15;
const TAIL: f32 = 1.25;
/// Four cams to a turn, one stroke to a cam.
const STROKE: f32 = 4.0;

fn build_tree() -> Generator {
    let mut parts = furnace();
    parts.extend(glasshouse());
    parts.extend(hammer());
    parts.extend(yard());
    let floor = firm(slab(
        [14.2, FLOOR, 10.6],
        [0.2, FLOOR / 2.0, 0.1],
        Coat::Setts,
    ));
    let mut root = nest(floor, bind(parts));
    crate::catalogue::items::util::attach(&mut root, footing(14.1, 10.5, [0.2, 0.1], 9.0));
    root.audio = fx::boiler_hiss();
    root
}

fn furnace() -> Vec<Generator> {
    let [x, z] = BOTTLE;
    let foot = [x, FLOOR, z];
    let mut skin = OUTLINE.to_vec();
    skin.extend([(1.34, 10.74), (0.92, 10.1), (0.80, 9.0), (0.0, 8.9)]);
    skin.insert(0, (2.95, 0.0));
    let mut parts = vec![
        firm(thrown(&skin, 32, foot, Coat::Cream)),
        firm(cut_round(
            &[(3.22, 0.0), (3.22, 0.42), (3.12, 0.52), (0.0, 0.52)],
            32,
            foot,
            Coat::Oxblood,
        )),
    ];
    for (low, high) in [(2.62, 3.30), (6.30, 6.95)] {
        let band: Vec<(f32, f32)> = [low, (low + high) / 2.0, high]
            .map(|y| (wide(y) + 0.035, y))
            .to_vec();
        parts.push(thrown(&band, 32, foot, Coat::Garnet));
        for y in [low, high] {
            parts.push(hoop(
                [wide(y) + 0.035, 0.060],
                [6, 32],
                [x, FLOOR + y, z],
                Coat::Brass,
            ));
        }
    }
    parts.push(hoop(
        [wide(9.5) + 0.05, 0.09],
        [6, 24],
        [x, FLOOR + 9.5, z],
        Coat::Brass,
    ));
    // Ribs that end as petals round the mouth.
    let mut rib = Wrought::new();
    let run: Vec<[f32; 4]> = [2.95, 4.10, 5.55, 7.0, 8.4, 9.5, 10.1, 10.6]
        .iter()
        .map(|&y| [wide(y) + 0.05, y, 0.0, 0.085 - 0.004 * y])
        .collect();
    rib.cane(Coat::Iron, &run);
    rib.petal(
        Coat::Iron,
        &[
            [wide(9.5) + 0.07, 9.55, 0.24],
            [wide(10.1) + 0.12, 10.15, 0.36],
            [1.62, 10.75, 0.30],
            [2.00, 11.10, 0.14],
            [2.18, 11.12, 0.0],
        ],
    );
    let mut ribs = Wrought::new();
    ribs.round(&rib, 8, PI / 8.0);
    let mut petal = Wrought::new();
    petal.petal(
        Coat::Brass,
        &[[1.30, 10.45, 0.30], [1.60, 10.95, 0.24], [1.72, 11.35, 0.0]],
    );
    ribs.round(&petal, 8, 0.0);
    parts.push(ribs.part(foot, id_quat()));
    // Three fire mouths, each in a hood of its own.
    for (i, turn) in [0.0, 1.02, -1.02].into_iter().enumerate() {
        let about = quat_y(turn);
        let at = plus(foot, turned(about, [0.0, 0.0, -wide(1.2) - 0.02]));
        let mut mouth = Wrought::new();
        let half = 0.62;
        let mut cut: Vec<P> = arc([0.0, 0.95], half, [0.0, PI], 11);
        cut.push([-half, 0.30]);
        cut.push([half, 0.30]);
        mouth.sheet(Coat::Fire, &cut, -0.12);
        let mut frame: Vec<P> = vec![[half + 0.10, 0.0], [half + 0.10, 0.95]];
        frame.extend(
            arc([0.0, 0.95], half + 0.10, [0.0, PI], 11)
                .into_iter()
                .skip(1),
        );
        frame.push([-half - 0.10, 0.0]);
        mouth.strap(Coat::Garnet, &frame, [0.30; 2], 0.85, -0.10);
        mouth.strap(Coat::Brass, &frame, [0.09; 2], 0.95, -0.10);
        mouth.block(Coat::Iron, [1.36, 0.30, 0.50], [0.0, 0.15, -0.10]);
        for k in 0..5 {
            let x = -0.44 + 0.22 * k as f32;
            mouth.block(Coat::Iron, [0.045, 1.25, 0.05], [x, 0.90, -0.24]);
        }
        mouth.block(Coat::Iron, [1.24, 0.06, 0.09], [0.0, 0.82, -0.25]);
        mouth.set(&fan(0.62, 5, 1.2, 0.0), [0.0, 1.78, -0.36], id_quat());
        parts.push(mouth.part(at, about));
        if i == 0 {
            parts.push(lit(
                disc(0.34, 0.10, 14, plus(at, [0.0, 0.62, -0.16]), Coat::Fire),
                Lamp::Fire { over: 1.2 },
            ));
        }
    }
    parts.push(fx::furnace_smoke([x, FLOOR + 10.9, z], 0xF05A_0C01));
    parts
}

/// The glass barrel on its stems.
fn glasshouse() -> Vec<Generator> {
    let mut parts = Vec::new();
    let long = ENDS[1] - ENDS[0];
    let middle = (ENDS[0] + ENDS[1]) / 2.0;
    let bays = 4;
    let mut posts = Vec::new();
    let mut iron = Wrought::new();
    let mut knee = Wrought::new();
    knee.set(
        &bracket(Coat::Iron, 0.85, 1.05, 0.060),
        [0.05, 0.0, 0.0],
        id_quat(),
    );
    knee.drum(Coat::Brass, [0.15, 0.10], [0.0, -1.10, 0.0], id_quat(), 0.0);
    knee.drum(Coat::Iron, [0.17, 0.30], [0.0, -2.88, 0.0], id_quat(), 0.35);
    for i in 0..=bays {
        let z = ENDS[0] + long * i as f32 / bays as f32;
        for side in [-1.0, 1.0] {
            // The furnace stands where one of them would.
            if side < 0.0 && (1..bays).contains(&i) && i != 1 {
                continue;
            }
            let x = HOUSE + side * SPAN;
            posts.push(firm(block(
                [0.15, SPRING - FLOOR, 0.15],
                [x, (SPRING + FLOOR) / 2.0, z],
                Coat::Iron,
            )));
            let turn = if side < 0.0 { id_quat() } else { quat_y(PI) };
            iron.set(&knee, [x, SPRING - 0.05, z], turn);
        }
    }
    for side in [-1.0, 1.0] {
        let x = HOUSE + side * SPAN;
        posts.push(firm(block(
            [0.22, 0.24, long + 0.3],
            [x, SPRING + 0.05, middle],
            Coat::Iron,
        )));
        posts.push(block(
            [0.28, 0.07, long + 0.36],
            [x, SPRING + 0.20, middle],
            Coat::Brass,
        ));
    }
    parts.extend(bind_walls(posts));
    // The vault: facets of glass between ribs.
    const FACETS: usize = 9;
    let rim = arc([0.0, SPRING + 0.12], SPAN, [0.0, PI], FACETS + 1);
    for (i, pair) in rim.windows(2).enumerate() {
        let coat = match i {
            0 | 8 => Coat::Blue,
            1 | 7 => Coat::Sea,
            _ => Coat::Room,
        };
        let [a, b] = [pair[0], pair[1]];
        let run = [b[0] - a[0], b[1] - a[1]];
        iron.block_turned(
            coat,
            [0.035, run[0].hypot(run[1]) + 0.01, long - 0.02],
            [HOUSE + (a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0, middle],
            quat_z(-run[0].atan2(run[1])),
        );
    }
    let mut hoop = Wrought::new();
    hoop.strap(Coat::Iron, &rim, [0.13; 2], 0.10, 0.0);
    for i in 0..=2 * bays {
        let z = ENDS[0] + long * i as f32 / (2 * bays) as f32;
        iron.set(&hoop, [HOUSE, 0.0, z], id_quat());
    }
    let gable = fan(SPAN - 0.06, 9, FRAC_PI_2, 0.0);
    for (z, turn) in [(ENDS[0] - 0.02, 0.0), (ENDS[1] + 0.02, PI)] {
        iron.set(&gable, [HOUSE, SPRING + 0.14, z], quat_y(turn));
        iron.block(
            Coat::Iron,
            [2.0 * SPAN + 0.3, 0.20, 0.16],
            [HOUSE, SPRING + 0.04, z],
        );
    }
    iron.set(
        &crest(long, 0.55),
        [HOUSE, SPRING + 0.12 + SPAN + 0.03, middle],
        quat_y(FRAC_PI_2),
    );
    parts.push(iron.here());
    for z in [ENDS[0], ENDS[1]] {
        parts.extend(bud([HOUSE, SPRING + 0.10 + SPAN, z], 0.95, Coat::Brass));
    }
    parts.extend(lily(
        [HOUSE - 1.0, SPRING + 0.30, -2.7],
        0.60,
        Coat::Amber,
        Some(Lamp::Bulb { over: 2.6 }),
    ));
    let mut hang = Wrought::new();
    hang.rod(
        Coat::Brass,
        [HOUSE - 1.0, SPRING + 0.28, -2.7],
        [HOUSE - 1.0, SPRING + 2.55, -2.7],
        0.022,
        0.0,
    );
    parts.push(hang.here());
    parts
}

/// The trip hammer and its drive.
fn hammer() -> Vec<Generator> {
    let [x, y, z] = PIN;
    let anvil = z - HEAD;
    let mut parts = vec![
        firm(block(
            [0.95, 0.50, 0.95],
            [x, FLOOR + 0.25, anvil],
            Coat::Walnut,
        )),
        firm(block(
            [0.62, 0.40, 0.52],
            [x, FLOOR + 0.68, anvil],
            Coat::Steel,
        )),
        block([0.80, 0.10, 0.60], [x, FLOOR + 0.90, anvil], Coat::Steel),
        // What is on it.
        block(
            [0.52, 0.11, 0.15],
            [x + 0.04, FLOOR + 1.00, anvil],
            Coat::Fire,
        ),
    ];
    let mut frame = Wrought::new();
    for side in [-0.34, 0.34] {
        frame.block(
            Coat::Walnut,
            [0.20, 1.72, 0.34],
            [x + side, FLOOR + 0.86, z],
        );
        frame.coin(Coat::Brass, [0.10, 0.36], [x + side, FLOOR + 1.60, z]);
        frame.block(Coat::Walnut, [0.22, 0.24, 1.3], [x + side, FLOOR + 0.12, z]);
        frame.drum(Coat::Brass, [0.12, 0.26], [x + side, y, z], round_x(), 0.0);
    }
    frame.block(Coat::Iron, [1.0, 0.16, 0.42], [x, FLOOR + 1.80, z]);
    // The tongs that hold the work.
    frame.rod(
        Coat::Iron,
        [x + 0.30, FLOOR + 1.0, anvil],
        [x + 1.25, FLOOR + 1.12, anvil - 0.5],
        0.022,
        0.0,
    );
    frame.rod(
        Coat::Iron,
        [x + 0.30, FLOOR + 1.02, anvil + 0.05],
        [x + 1.30, FLOOR + 1.06, anvil - 0.4],
        0.022,
        0.0,
    );

    let mut helve = Wrought::new();
    let level = [0.0, 0.0, (TAIL - HEAD) / 2.0];
    helve.block(Coat::Walnut, [0.26, 0.28, HEAD + TAIL], level);
    for at in [-HEAD * 0.80, -HEAD * 0.42, TAIL * 0.55] {
        helve.block(Coat::Brass, [0.29, 0.31, 0.09], [0.0, 0.0, at]);
    }
    helve.block(Coat::Steel, [0.36, 0.52, 0.42], [0.0, -0.10, -HEAD]);
    helve.block(Coat::Brass, [0.39, 0.08, 0.45], [0.0, 0.06, -HEAD]);
    helve.block(Coat::Steel, [0.30, 0.10, 0.32], [0.0, 0.17, TAIL - 0.14]);
    let helve = helve.part([x, y, z], id_quat());
    let swing = SpinTerm::Swing {
        amplitude: Fp(5.6),
        period: Fp(STROKE),
        phase: Fp(0.0),
    };
    parts.push(turning(helve, [1.0, 0.0, 0.0], swing, Vec::new()));

    // The cams' shaft: a quarter turn to a stroke, down on the tail's side.
    let axle = [z + TAIL + 0.62, y + 0.10];
    let great = Run::new(axle, 48, 0.046, 360.0 / 4.0 / STROKE);
    let pinion = great.meshed(16, 1.15);
    let place = |run: &Run, x: f32| [x, run.at[1], run.at[0]];
    let mut cams = Wrought::new();
    cams.drum(Coat::Steel, [0.10, 2.5], [0.62, 0.0, 0.0], round_x(), 0.0);
    cams.drum(Coat::Walnut, [0.34, 0.34], [0.0; 3], round_x(), 0.0);
    for side in [-0.15, 0.15] {
        cams.drum(Coat::Brass, [0.36, 0.05], [side, 0.0, 0.0], round_x(), 0.0);
    }
    let mut cam = Wrought::new();
    cam.block(Coat::Steel, [0.22, 0.40, 0.15], [0.0, 0.45, 0.0]);
    for i in 0..4 {
        cams.set(&cam, [0.0; 3], quat_x(FRAC_PI_2 * i as f32));
    }
    let mut cams = cams.part(place(&great, x), id_quat());
    cams.spin = Some(Spin::about(
        [-1.0, 0.0, 0.0],
        crate::catalogue::items::util::steady(great.rate),
    ));
    parts.push(cams);
    let what = |arms: usize, coats: [Coat; 3]| Wheel {
        thick: 0.18,
        arms,
        coats,
    };
    parts.push(what(6, [Coat::Brass, Coat::Garnet, Coat::Steel]).turned_on(
        &great,
        place(&great, x + 1.30),
        sideways(),
    ));
    parts.push(what(0, [Coat::Copper, Coat::Iron, Coat::Brass]).turned_on(
        &pinion,
        place(&pinion, x + 1.30),
        sideways(),
    ));
    // The turbine, a copper snail on the pinion's shaft.
    let snail = place(&pinion, x + 1.92);
    let shell: Vec<[f32; 4]> = (0..=8)
        .map(|i| {
            let a = 0.4 + TAU * 0.92 * i as f32 / 8.0;
            let r = 0.30 + 0.022 * i as f32;
            [
                snail[0],
                snail[1] + r * a.sin(),
                snail[2] + r * a.cos(),
                0.13 + 0.010 * i as f32,
            ]
        })
        .collect();
    parts.push(crate::catalogue::items::util::limb(
        &shell,
        [9, 3],
        Coat::Copper,
    ));
    let mut stand = shaft(
        place(&pinion, x + 1.05),
        plus(snail, [0.30, 0.0, 0.0]),
        0.055,
        [Coat::Steel, Coat::Brass],
    );
    stand.drum(Coat::Brass, [0.30, 0.16], snail, round_x(), 0.0);
    stand.block(
        Coat::Iron,
        [0.16, snail[1] - FLOOR - 0.35, 0.40],
        [snail[0], (snail[1] + FLOOR - 0.35) / 2.0, snail[2]],
    );
    stand.block(
        Coat::Walnut,
        [0.20, axle[1] - FLOOR, 0.30],
        [x + 1.72, (axle[1] + FLOOR) / 2.0 - 0.06, axle[0]],
    );
    stand.block(
        Coat::Walnut,
        [0.20, axle[1] - FLOOR, 0.30],
        [x - 0.52, (axle[1] + FLOOR) / 2.0 - 0.06, axle[0]],
    );
    parts.push(stand.here());
    // Its steam comes from the furnace's shoulder.
    let [bx, bz] = BOTTLE;
    parts.extend(pipe(
        &[
            [bx + 2.10, FLOOR + 5.0, bz + 1.0],
            [bx + 3.0, FLOOR + 5.35, bz + 1.6],
            [0.95, FLOOR + 5.0, 3.9],
            [1.05, FLOOR + 3.9, 4.35],
            [2.4, FLOOR + 3.35, 4.40],
            [snail[0] - 0.5, FLOOR + 3.3, 4.36],
            [snail[0] - 0.02, FLOOR + 3.1, 4.10],
            [snail[0], snail[1] + 0.75, snail[2] + 0.30],
            [snail[0], snail[1] + 0.32, snail[2] + 0.12],
        ],
        0.13,
        [Coat::Copper, Coat::Brass],
    ));
    parts.push(fx::wisp(plus(snail, [0.0, 0.55, 0.0]), 0x5e04));
    parts
}

/// What stands about: two bells fresh from the pit, and the panel.
fn yard() -> Vec<Generator> {
    let bell = |foot: [f32; 3], s: f32, coat: Coat| {
        let outline = [
            (0.50, 0.0),
            (0.52, 0.03),
            (0.40, 0.17),
            (0.325, 0.38),
            (0.30, 0.62),
            (0.25, 0.76),
            (0.12, 0.83),
            (0.0, 0.84),
        ]
        .map(|(r, y)| (r * s, y * s));
        let mut parts = vec![
            firm(thrown(&outline, 20, foot, coat)),
            hoop(
                [0.418 * s, 0.018 * s],
                [5, 20],
                plus(foot, [0.0, 0.15 * s, 0.0]),
                Coat::Garnet,
            ),
            hoop(
                [0.320 * s, 0.016 * s],
                [5, 20],
                plus(foot, [0.0, 0.58 * s, 0.0]),
                Coat::Garnet,
            ),
        ];
        let mut crown = Wrought::new();
        let ring: Vec<[f32; 4]> = arc([0.0, 0.84 * s], 0.11 * s, [0.0, PI], 6)
            .into_iter()
            .map(|[x, y]| [x, y, 0.0, 0.026 * s])
            .collect();
        crown.cane(coat, &ring);
        for z in [-0.30, 0.30] {
            crown.block(Coat::Walnut, [1.25 * s, 0.14, 0.18], [0.0, -0.07, z * s]);
        }
        parts.push(crown.part(foot, quat_y(0.3)));
        parts
    };
    let mut parts = bell([-0.15, FLOOR + 0.14, -4.05], 1.65, Coat::Brass);
    parts.extend(bell([-5.95, FLOOR + 0.14, -3.75], 1.10, Coat::OldBrass));
    parts.extend(gauge([-1.02, FLOOR + 2.02, -2.12], 0.21, quat_y(-0.46)));
    let mut stand = Wrought::new();
    stand.rod(
        Coat::Brass,
        [-1.02, FLOOR, -2.08],
        [-1.02, FLOOR + 1.85, -2.08],
        0.035,
        0.0,
    );
    stand.rod(
        Coat::Brass,
        [-1.02, FLOOR + 1.15, -2.06],
        [-1.02, FLOOR + 1.15, -2.24],
        0.022,
        0.0,
    );
    stand.set(
        &handwheel(Coat::Garnet, 0.19),
        [-1.02, FLOOR + 1.15, -2.22],
        quat_y(-0.46),
    );
    parts.push(stand.here());
    // Coal for the mouths.
    parts.push(boss(
        [0.95, 0.52, 0.70],
        [8, 14],
        [-5.9, FLOOR, 3.9],
        Coat::Coal,
    ));
    parts
}
