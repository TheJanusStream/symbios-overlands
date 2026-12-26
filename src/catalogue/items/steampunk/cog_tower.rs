//! Cog tower - the lit hero of the Steampunk kit (#972): a clock whose works
//! are its walls. On a tiled storey with four arches stand four iron stems,
//! and between them the train runs in the open: a great wheel at the winding
//! drum, and pinion by pinion up to the shaft that turns the hands. The
//! clock's head opens over it as a flower does, a dial to every side, under a
//! dome of green copper.
//!
//! The train is one, and real. Its arbors run through to the back, so the
//! wheels seen there are those of the front from behind; every pair is
//! [`Run::meshed`].

use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, PI, TAU};

use crate::catalogue::items::util::{
    bind_walls, block, cushion, drum, firm, footing, hoop, id_quat, limb, nest, plus, quat_mul,
    quat_x, quat_y, quat_z, round, slab, thrown, turned, vane,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::making::light::Lamp;
use crate::pds::{Generator, Spin, SpinTerm};
use crate::seeded::ThemeArchetype;

use super::coats::Coat;
use super::fittings::{dial, dome, window};
use super::flora::{bud, crest, curl, fan, leaves, lily};
use super::fx;
use super::gears::{Run, Wheel, on_shaft, shaft};
use super::masonry::{door, marquise, moulding, quoins, steps};
use crate::catalogue::items::steampunk::coats::Wrought;
use crate::making::wrought::whip;

pub struct CogTower;

impl CatalogueEntry for CogTower {
    fn slug(&self) -> &'static str {
        "cog_tower"
    }
    fn name(&self) -> &'static str {
        "Cog Tower"
    }
    fn description(&self) -> &'static str {
        "Clock tower whose brass train runs in the open between iron stems, four lit dials above."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Landmark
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
            min_spawn_dist: 50.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The terrace: its side and its top.
const TERRACE: f32 = 8.6;
const FLOOR: f32 = 0.62;
/// The tiled storey: its side, and where its walls end.
const HALL: f32 = 5.6;
const HALL_TOP: f32 = 4.7;
/// The works: their floor and their ceiling, and half the room between the
/// posts.
const WORKS: [f32; 2] = [5.20, 11.00];
const POST: f32 = 2.36;
/// The clock's head: its middle and its half.
const HEAD: f32 = 12.95;
const HALF: f32 = 2.55;
const HEAD_TOP: f32 = 14.75;

/// The turns of the four sides, the front first.
fn sides() -> [f32; 4] {
    [0.0, FRAC_PI_2, PI, -FRAC_PI_2]
}

fn build_tree() -> Generator {
    let mut parts = hall();
    parts.extend(stems());
    parts.extend(works());
    parts.extend(head());
    let mut walls = vec![firm(block(
        [HALL, HALL_TOP - FLOOR, HALL],
        [0.0, (HALL_TOP + FLOOR) / 2.0, 0.0],
        Coat::Cream,
    ))];
    walls.extend(moulding(
        [0.0; 2],
        [HALL, HALL],
        FLOOR,
        &[(0.62, 0.16, Coat::Oxblood), (0.09, 0.21, Coat::Ivory)],
    ));
    walls.extend(moulding(
        [0.0; 2],
        [HALL, HALL],
        HALL_TOP - 0.62,
        &[
            (0.40, 0.05, Coat::Diaper(0.20)),
            (0.12, 0.13, Coat::Ivory),
            (0.22, 0.30, Coat::Garnet),
            (0.10, 0.40, Coat::Ivory),
        ],
    ));
    parts.extend(bind_walls(walls));
    // What stands leans a little over its plinth in a worn world, and the
    // floor with it, so the plinth ends a hand under the floor.
    parts.push(firm(slab(
        [TERRACE - 0.01, 0.28, TERRACE - 0.01],
        [0.0, FLOOR - 0.14, 0.0],
        Coat::Stone,
    )));
    let floor = firm(slab(
        [TERRACE, FLOOR - 0.15, TERRACE],
        [0.0, (FLOOR - 0.15) / 2.0, 0.0],
        Coat::Stone,
    ));
    let mut root = nest(floor, crate::catalogue::items::util::bind(parts));
    root.audio = fx::engine_chug();
    root
}

/// The tiled storey's openings, its corners and what leads up to it.
fn hall() -> Vec<Generator> {
    let half = HALL / 2.0;
    let mut parts = vec![footing(TERRACE - 0.1, TERRACE - 0.1, [0.0; 2], 9.0)];
    parts.extend(steps(0.0, 3.4, -TERRACE / 2.0, FLOOR, 2, 0.42, Coat::Stone));
    parts.push(firm(slab(
        [TERRACE - 0.5, 0.05, TERRACE - 0.5],
        [0.0, FLOOR + 0.02, 0.0],
        Coat::Floor,
    )));
    parts.push(quoins(
        [HALL, HALL],
        [FLOOR + 0.72, HALL_TOP - 0.64],
        6,
        Coat::Garnet,
    ));
    parts.push(door(1.7, 2.05, Coat::Garnet).part([0.0, FLOOR + 0.04, -half - 0.03], id_quat()));
    parts.extend(marquise(
        [0.0, FLOOR + 3.18, -half - 0.12],
        2.05,
        2.3,
        id_quat(),
    ));
    let light = window(1.7, 1.35, 3, [Coat::Garnet, Coat::Ivory], 0.13);
    for turn in &sides()[1..] {
        let turn = quat_y(*turn);
        parts.push(light.part(turned(turn, [0.0, FLOOR + 1.02, -half - 0.03]), turn));
    }
    parts
}

/// The four stems: they leave the terrace as roots, close about the works,
/// and part again under the clock, each with a lily at its end.
fn stems() -> Vec<Generator> {
    let mut parts = Vec::new();
    for (i, side) in sides().into_iter().enumerate() {
        let turn = quat_y(side + FRAC_PI_4);
        // Along +X of a frame that looks at a corner.
        let at = |out: f32, y: f32, thick: f32| {
            let [x, y, z] = turned(turn, [out, y, 0.0]);
            [x, y, z, thick]
        };
        parts.push(limb(
            &[
                at(5.55, FLOOR - 0.05, 0.24),
                at(5.05, 1.6, 0.20),
                at(4.62, 3.6, 0.185),
                at(4.35, 5.2, 0.175),
                at(3.72, 7.4, 0.165),
                at(3.56, 9.4, 0.155),
                at(3.86, 11.0, 0.145),
                at(4.55, 12.35, 0.120),
                at(5.10, 13.0, 0.095),
                at(5.52, 13.0, 0.075),
                at(5.66, 12.72, 0.060),
            ],
            [9, 3],
            Coat::Iron,
        ));
        let mut iron = Wrought::new();
        iron.drum(
            Coat::Iron,
            [0.40, 0.16],
            [5.55, FLOOR + 0.10, 0.0],
            id_quat(),
            0.25,
        );
        iron.drum(
            Coat::Brass,
            [0.27, 0.14],
            [4.62, 3.6, 0.0],
            quat_z(0.15),
            0.0,
        );
        iron.drum(
            Coat::Brass,
            [0.23, 0.12],
            [3.64, 8.6, 0.0],
            quat_z(0.04),
            0.0,
        );
        let back = whip([3.86, 11.0], 1.0, 2.3, [0.1, 5.6, 2.3], 11);
        iron.strap(Coat::Iron, &back, [0.13, 0.06], 0.11, 0.0);
        let low = whip([4.72, 3.0], 1.35, 1.7, [-0.4, -6.0, 2.3], 11);
        iron.strap(Coat::Iron, &low, [0.12, 0.055], 0.10, 0.0);
        parts.push(iron.part([0.0; 3], turn));
        parts.push(
            leaves(Coat::Iron, 0.21, 0.85, 5, 0.2)
                .part(turned(turn, [5.50, FLOOR + 0.10, 0.0]), turn),
        );
        let neck = turned(turn, [5.66, 12.70, 0.0]);
        // The front pair gives light; the others only glow.
        let lamp = (i == 0 || i == 3).then_some(Lamp::Bulb { over: 11.0 });
        parts.extend(lily(neck, 0.95, Coat::Amber, lamp));
    }
    parts
}

/// The train between the posts.
fn works() -> Vec<Generator> {
    let [low, high] = WORKS;
    let mut parts = Vec::new();
    let mut frame = Vec::new();
    for (x, z) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
        frame.push(firm(block(
            [0.22, high - low + 1.0, 0.22],
            [x * POST, (low + high) / 2.0, z * POST],
            Coat::Iron,
        )));
    }
    // The floor of the works over the hall, and the bridge under the head.
    frame.push(firm(slab(
        [5.5, 0.50, 5.5],
        [0.0, low - 0.25, 0.0],
        Coat::Garnet,
    )));
    frame.push(firm(slab(
        [5.2, 0.30, 5.2],
        [0.0, high + 0.13, 0.0],
        Coat::Garnet,
    )));
    // The plates the arbors run in.
    for z in [-0.95, 0.95] {
        for x in [-1.05, 1.27] {
            frame.push(block(
                [0.16, high - low, 0.12],
                [x, (low + high) / 2.0, z],
                Coat::Walnut,
            ));
        }
        frame.push(block([4.6, 0.16, 0.10], [0.0, 7.98, z], Coat::Walnut));
        frame.push(block([4.6, 0.18, 0.11], [0.0, 9.18, z], Coat::Walnut));
    }
    parts.extend(bind_walls(frame));

    let brass = [Coat::Brass, Coat::Garnet, Coat::Steel];
    let copper = [Coat::Copper, Coat::Iron, Coat::Brass];
    let great = Run::new([-0.42, 7.04], 48, 0.070, 5.0);
    let second = great.meshed(16, 0.62);
    let third = second.shaft(40, 0.050);
    let fourth = third.meshed(20, 2.20);
    let fifth = fourth.shaft(32, 0.050);
    let last = fifth.meshed(24, 3.20);
    let drive = great.meshed(20, -0.62);
    let wheel = |thick: f32, arms: usize, coats| Wheel { thick, arms, coats };
    // What sits on one shaft is one part; the great train shows from the back
    // as well as from the front.
    let big = wheel(0.20, 6, brass);
    let driven = wheel(0.22, 4, copper);
    let slow = wheel(0.14, 5, copper);
    let top = wheel(0.13, 4, copper);
    for on_one in [
        &[(great, -1.42, big), (great, 1.42, big)][..],
        &[
            (second, -1.42, wheel(0.24, 0, copper)),
            (third, -1.70, slow),
            (third, 1.62, slow),
        ],
        &[
            (fourth, -1.70, wheel(0.16, 0, brass)),
            (fifth, -1.94, wheel(0.12, 5, brass)),
        ],
        &[(last, -1.94, top), (last, 1.62, top)],
        &[(drive, -1.42, driven), (drive, 1.42, driven)],
    ] {
        parts.push(on_shaft(on_one));
    }
    let mut arbors = Wrought::new();
    for (run, ends) in [
        (great, [-1.66, 1.66]),
        (second, [-1.92, 1.84]),
        (fourth, [-2.14, 1.10]),
        (last, [-2.14, 1.84]),
        (drive, [-1.66, 1.66]),
    ] {
        let [x, y] = run.at;
        arbors.set(
            &shaft(
                [x, y, ends[0]],
                [x, y, ends[1]],
                0.065,
                [Coat::Steel, Coat::Brass],
            ),
            [0.0; 3],
            id_quat(),
        );
    }
    // The rope runs off its drum on the drive's shaft, over a sheave, to the
    // weight.
    let [x, y] = drive.at;
    let ahead = quat_x(FRAC_PI_2);
    arbors.drum(Coat::Walnut, [0.34, 1.30], [x, y, 0.0], ahead, 0.0);
    for i in 0..6 {
        let z = -0.45 + 0.18 * i as f32;
        arbors.drum(Coat::Rope, [0.365, 0.07], [x, y, z], ahead, 0.0);
    }
    arbors.rod(
        Coat::Rope,
        [x + 0.35, y, 0.0],
        [x + 0.35, 11.04, 0.0],
        0.022,
        0.0,
    );
    arbors.rod(
        Coat::Rope,
        [-0.05, 8.4, 0.0],
        [-0.05, 11.04, 0.0],
        0.022,
        0.0,
    );
    // The cock the pendulum swings from.
    arbors.block(Coat::Brass, [0.20, 0.52, 0.16], [0.35, 10.78, 0.45]);
    // The shaft from the last wheel up to the hands.
    let [x, y] = last.at;
    arbors.rod(Coat::Brass, [x, y, 0.0], [x, 11.0, 0.0], 0.06, 0.0);
    parts.push(arbors.here());
    parts.push(thrown(
        &[
            (0.0, 0.0),
            (0.20, 0.05),
            (0.25, 0.20),
            (0.25, 1.05),
            (0.17, 1.22),
            (0.05, 1.32),
            (0.0, 1.36),
        ],
        12,
        [-0.05, 7.1, 0.0],
        Coat::Brass,
    ));
    parts.push(pendulum());
    // Glazing bars and a fan in the head of every side, and a low railing.
    let mut side = Wrought::new();
    let wide = 2.0 * POST;
    for x in [-1.50, -0.50, 0.50, 1.50] {
        side.block(
            Coat::Iron,
            [0.045, high - low, 0.045],
            [x, (low + high) / 2.0, 0.0],
        );
    }
    let corner = curl(Coat::Iron, 1.15, 0.055);
    side.pair(&corner, [-POST + 0.16, low + 0.05, 0.01]);
    let drop = quat_z(PI);
    side.set(&corner, [POST - 0.16, high - 0.05, 0.01], drop);
    side.set(
        &corner,
        [-POST + 0.16, high - 0.05, 0.01],
        quat_mul(quat_y(PI), drop),
    );
    side.block(Coat::Iron, [wide, 0.12, 0.10], [0.0, low + 0.06, 0.0]);
    for turn in sides() {
        let turn = quat_y(turn);
        parts.push(side.part(turned(turn, [0.0, 0.0, -POST - 0.02]), turn));
    }
    parts
}

/// The pendulum hangs behind the front train, in the open middle.
fn pendulum() -> Generator {
    let mut w = Wrought::new();
    let long = 3.9;
    w.block(Coat::Walnut, [0.10, long, 0.06], [0.0, -long / 2.0, 0.0]);
    w.coin(Coat::Brass, [0.62, 0.16], [0.0, -long, 0.0]);
    w.coin(Coat::Copper, [0.44, 0.22], [0.0, -long, 0.0]);
    w.coin(Coat::Brass, [0.18, 0.28], [0.0, -long, 0.0]);
    let mut swings = w.part([0.35, 10.6, 0.45], id_quat());
    swings.spin = Some(Spin::about(
        [0.0, 0.0, 1.0],
        SpinTerm::Swing {
            amplitude: crate::pds::Fp(7.0),
            period: crate::pds::Fp(4.0),
            phase: crate::pds::Fp(0.0),
        },
    ));
    swings
}

/// The clock itself, its dome and its lantern.
fn head() -> Vec<Generator> {
    let mut parts = vec![firm(cushion(
        [HALF, 1.72, HALF],
        [0.34, 0.34],
        [12, 28],
        [0.0, HEAD, 0.0],
        Coat::Garnet,
    ))];
    let mut iron = Wrought::new();
    // The leaves it opens from.
    let mut leaf = Wrought::new();
    leaf.petal(
        Coat::Iron,
        &[
            [2.35, 10.72, 0.62],
            [2.58, 11.00, 0.56],
            [2.86, 11.14, 0.30],
            [3.10, 11.06, 0.0],
        ],
    );
    leaf.petal(
        Coat::Brass,
        &[[2.42, 10.76, 0.22], [2.63, 11.02, 0.20], [2.88, 11.16, 0.0]],
    );
    let eyebrow: Vec<[f32; 2]> =
        crate::making::wrought::arc([0.0, 0.0], 1.86, [-0.12, PI + 0.12], 13);
    let mut brow = Wrought::new();
    brow.strap(Coat::Ivory, &eyebrow, [0.24; 2], 0.62, 0.10);
    brow.strap(Coat::Iron, &eyebrow, [0.10; 2], 0.76, 0.10);
    brow.set(&fan(0.62, 5, 1.15, 0.0), [0.0, 1.92, -0.10], id_quat());
    let scroll = curl(Coat::Iron, 0.80, 0.055);
    brow.pair(&scroll, [1.62, 0.95, -0.16]);
    for side in sides() {
        let turn = quat_y(side);
        iron.set(&leaf, [0.0; 3], quat_mul(turn, quat_y(FRAC_PI_2)));
        iron.set(&brow, turned(turn, [0.0, HEAD - 0.05, -HALF - 0.02]), turn);
        parts.extend(dial(
            turned(turn, [0.0, HEAD - 0.05, -HALF + 0.05]),
            1.52,
            turn,
            None,
        ));
    }
    parts.push(iron.here());
    parts.push(firm(drum(
        2.62,
        0.34,
        24,
        [0.0, HEAD_TOP, 0.0],
        Coat::Ivory,
    )));
    parts.push(hoop(
        [2.66, 0.10],
        [6, 28],
        [0.0, HEAD_TOP + 0.17, 0.0],
        Coat::Brass,
    ));
    parts.extend(dome(
        [0.0, HEAD_TOP + 0.15, 0.0],
        [2.50, 2.35],
        28,
        8,
        Coat::Scales,
    ));
    for i in 0..4 {
        let at = round(FRAC_PI_4 + i as f32 * FRAC_PI_2, 2.95, HEAD + 1.30);
        parts.extend(bud(at, 1.15, Coat::Brass));
    }
    // The lantern: amber between slim canes, a cap of its own and a vane.
    let foot = HEAD_TOP + 2.42;
    parts.push(drum(0.44, 0.80, 12, [0.0, foot + 0.40, 0.0], Coat::Amber));
    let mut cage = Wrought::new();
    cage.drum(
        Coat::Brass,
        [0.60, 0.12],
        [0.0, foot + 0.02, 0.0],
        id_quat(),
        0.0,
    );
    cage.drum(
        Coat::Brass,
        [0.62, 0.10],
        [0.0, foot + 0.82, 0.0],
        id_quat(),
        0.0,
    );
    let mut cane = Wrought::new();
    cane.rod(
        Coat::Iron,
        [0.50, foot, 0.0],
        [0.50, foot + 0.82, 0.0],
        0.035,
        0.0,
    );
    cage.round(&cane, 8, 0.0);
    parts.push(cage.here());
    parts.extend(dome(
        [0.0, foot + 0.86, 0.0],
        [0.64, 0.62],
        16,
        8,
        Coat::Patina,
    ));
    let spike = foot + 1.45;
    parts.push(limb(
        &[[0.0, spike, 0.0, 0.05], [0.0, spike + 1.35, 0.0, 0.022]],
        [6, 2],
        Coat::Brass,
    ));
    let mut arrow = Wrought::new();
    arrow.set(&crest(0.9, 0.34), [0.12, -0.02, 0.0], id_quat());
    arrow.strap(
        Coat::Brass,
        &[[-0.95, 0.0], [0.62, 0.0]],
        [0.045; 2],
        0.04,
        0.0,
    );
    arrow.sheet(
        Coat::Brass,
        &[[-1.20, 0.0], [-0.90, 0.14], [-0.90, -0.14]],
        0.0,
    );
    let mut arrow = arrow.part(plus([0.0; 3], [0.0, spike + 0.85, 0.0]), id_quat());
    arrow.spin = Some(Spin::about([0.0, 1.0, 0.0], vane([-1.0, 0.0, 0.0])));
    parts.push(arrow);
    parts.push(fx::steam_vent(
        round(FRAC_PI_4 + TAU * 0.25, 2.3, HEAD_TOP + 0.4),
        0x57EA_C061,
    ));
    parts
}
