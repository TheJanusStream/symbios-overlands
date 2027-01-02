//! Hearth hall - a Nordic secondary building one walks into (#2174). A low
//! house of field stone and sods with a boarded gable, its turf roof down to
//! a tall visitor's shoulders, beasts crossed over the ridge, a goat up
//! there. Its red door opens on one long fire down the middle of the floor:
//! benches with fleeces on both sides of it, a cauldron over it, the high
//! seat between its carved posts at the end, and over it all the hole in the
//! roof the smoke goes out by.

use std::f32::consts::{FRAC_PI_2, PI};

use crate::items::fx::fire::{Blaze, Fire};
use crate::items::indoors::{
    Joinery, OVER, Opening, Swing, Wall, burning, housed, hung, keeper, pane, ringed, row, stoop,
};
use crate::items::util::{
    boss, carried, cuboid_tapered_xz, drum, firm, footing, hoop, id_quat, jitter, limb, plus, prim,
    quat_x, quat_y, quat_z, seat, slab, thrown, tipped, turning, windblown, window_card, worn,
};
use crate::making::light::Lamp;
use crate::pds::{Generator, SovereignMaterialSettings};
use crate::seeded::ThemeArchetype;
use crate::{CatalogueEntry, Footprint, StructureRole};

use super::arms::{shields_of, spears, torch};
use super::beasts::{HONEYED, goat};
use super::carving::{Carving, curl};
use super::coats::Coat;
use super::fx;
use super::green::grass;
use super::roofs::Gable;

/// The floor; the faces of the front and the back wall, and how thick they
/// are; the room's half width, and where the sods beside it end.
const FLOOR: f32 = 0.30;
const FRONT: f32 = -3.90;
const BACK: f32 = 4.00;
const THICK: f32 = 0.24;
const INNER: f32 = 3.40;
const OUTER: f32 = 3.90;
/// The underside of the roof at its ridge, how much it falls to a metre,
/// and how far the turf reaches from the ridge and past the gables.
const RIDGE: f32 = 5.54;
const FALL: f32 = 0.90;
const EAVE: f32 = 4.35;
const ROOF: [f32; 2] = [-4.85, 4.50];
/// The smoke hole: from where to where along the ridge, and how far down
/// either slope.
const HOLE: [f32; 2] = [-0.05, 1.35];
const HOLE_DOWN: f32 = 0.72;
/// The long fire, from end to end, and the top of its coals.
const FIRE: [f32; 2] = [-2.10, 1.45];
const COALS: f32 = FLOOR + 0.24;
/// The posts that carry the roof, and the edge of the benches built between
/// them along the walls.
const POSTS: [f32; 3] = [-2.50, -0.40, 1.70];
const POST: f32 = 2.30;
const BENCH: f32 = 2.24;
const BENCH_HIGH: f32 = 0.42;

/// What is cut out of the front and, seen from behind, out of the back.
const DOOR: Opening = Opening::door(0.0, 1.34, 2.20);
const LIGHTS: [Opening; 2] = [
    Opening::window(-2.15, 0.90, [1.00, 1.80]),
    Opening::window(2.15, 0.90, [1.00, 1.80]),
];
const BEHIND: [Opening; 2] = [
    Opening::window(-1.72, 0.84, [1.22, 2.00]),
    Opening::window(1.72, 0.84, [1.22, 2.00]),
];

pub struct HearthHall;

impl CatalogueEntry for HearthHall {
    fn slug(&self) -> &'static str {
        "hearth_hall"
    }
    fn name(&self) -> &'static str {
        "Hearth Hall"
    }
    fn description(&self) -> &'static str {
        "Walk in: a long fire down the middle, benches with fleeces, a high seat with beasts, and smoke through the roof."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Nordic]
    }
    fn prosperity_band(&self) -> crate::seeded::ProsperityBand {
        super::NORDIC_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 6.0,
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

/// How high the roof's underside is `x` metres from the ridge.
fn under(x: f32) -> f32 {
    RIDGE - FALL * x.abs()
}

/// A board of the roof on the side `e`: `down` from where to where along the
/// slope, `along` the ridge, `off` how far over the roof's underside its two
/// faces lie.
fn sloped(
    e: f32,
    down: [f32; 2],
    along: [f32; 2],
    off: [f32; 2],
    coat: impl Into<SovereignMaterialSettings>,
) -> Generator {
    let pitch = FALL.atan();
    let (s, c) = pitch.sin_cos();
    let (run, out) = ((down[0] + down[1]) / 2.0, (off[0] + off[1]) / 2.0);
    let at = [
        e * (run * c + out * s),
        RIDGE - run * s + out * c,
        // The two sides cross at the ridge: not on one plane.
        (along[0] + along[1]) / 2.0 + if e > 0.0 { 0.004 } else { 0.0 },
    ];
    let size = [down[1] - down[0], off[1] - off[0], along[1] - along[0]];
    tipped(slab(size, at, coat), quat_z(-e * pitch))
}

/// The roof: boards one sees from the floor, rafters under them, turf over
/// them, and the hole with its own small roof.
fn roof() -> Vec<Generator> {
    let pitch = FALL.atan();
    let long = EAVE / pitch.cos();
    let mut parts = Vec::new();
    for e in [-1.0, 1.0] {
        // Below the hole from end to end, and above it on either side of it.
        let fields = [
            ([HOLE_DOWN, long], ROOF),
            ([0.0, HOLE_DOWN], [ROOF[0], HOLE[0]]),
            ([0.0, HOLE_DOWN], [HOLE[1], ROOF[1]]),
        ];
        for (k, (down, along)) in fields.into_iter().enumerate() {
            let inset = 0.10 + 0.01 * k as f32;
            let ends = [
                along[0] + if along[0] == ROOF[0] { inset } else { 0.0 },
                along[1] - if along[1] == ROOF[1] { inset } else { 0.0 },
            ];
            let foot = if k == 0 { down[1] - 0.14 } else { down[1] };
            parts.push(firm(sloped(
                e,
                [down[0], foot],
                ends,
                [0.0, 0.09],
                Coat::Pine(0.22),
            )));
            let high = 0.36 + 0.012 * k as f32;
            parts.push(firm(sloped(
                e,
                [down[0] - if k == 0 { 0.06 } else { 0.10 }, down[1]],
                [along[0] + 0.008 * k as f32, along[1] - 0.008 * k as f32],
                [0.07 - 0.005 * k as f32, high],
                Coat::Turf,
            )));
        }
        // What holds the sods at the eave.
        let eave = e * (EAVE - 0.06);
        parts.push(limb(
            &[
                [eave, under(EAVE) + 0.05, ROOF[0] + 0.05, 0.085],
                [eave, under(EAVE) + 0.03, 0.0, 0.095],
                [eave, under(EAVE) + 0.05, ROOF[1] - 0.05, 0.080],
            ],
            [7, 3],
            Coat::Birch,
        ));
        for z in [-3.30, POSTS[0], POSTS[1] - 0.06, POSTS[2], 2.95] {
            parts.push(sloped(
                e,
                [0.02, INNER / pitch.cos() + 0.1],
                [z - 0.075, z + 0.075],
                [-0.13, 0.02],
                Coat::Tarred,
            ));
        }
        // The hole's own frame, across the slope and down it.
        parts.push(sloped(
            e,
            [HOLE_DOWN - 0.03, HOLE_DOWN + 0.09],
            [HOLE[0] - 0.12, HOLE[1] + 0.12],
            [-0.07, 0.44],
            Coat::Tarred,
        ));
        for (z, f) in [(HOLE[0], -1.0), (HOLE[1], 1.0)] {
            let mid = z + f * 0.035;
            parts.push(sloped(
                e,
                [0.006, HOLE_DOWN + 0.01],
                [mid - 0.05, mid + 0.05],
                [-0.055, 0.43],
                Coat::Tarred,
            ));
        }
    }
    // The sod over the ridge, higher at the gables.
    let over = RIDGE + 0.43;
    for run in [
        [[ROOF[0] + 0.02, 0.16], [-2.4, 0.03], [HOLE[0] - 0.06, 0.02]],
        [[HOLE[1] + 0.06, 0.02], [2.9, 0.03], [ROOF[1] - 0.02, 0.13]],
    ] {
        parts.push(firm(limb(
            &run.map(|[z, up]| [0.0, over + up, z, 0.20]),
            [9, 4],
            Coat::Turf,
        )));
    }
    parts.extend(gables());
    parts.extend(smoke_roof());
    parts
}

/// The bargeboards, crossed over both ends of the ridge.
fn gables() -> Vec<Generator> {
    let roof = Gable {
        ridge: [-(ROOF[0] + ROOF[1]) / 2.0, RIDGE, 0.0],
        long: ROOF[1] - ROOF[0],
        run: EAVE,
        fall: EAVE * FALL,
        keel: 0.0,
        courses: 1,
        thick: 0.36,
        kick: 0.0,
        coat: Coat::Turf,
    };
    let mut parts = roof.barge(
        1.0,
        0.42,
        0.72,
        Coat::Red,
        &[Coat::Knots],
        Some((1.15, HONEYED)),
    );
    parts.extend(roof.barge(-1.0, 0.34, 0.45, Coat::Red, &[], None));
    carried(parts, [0.0; 3], quat_y(FRAC_PI_2), 1.0)
}

/// The small roof on four posts that keeps the rain out of the smoke hole.
fn smoke_roof() -> Vec<Generator> {
    let mid = (HOLE[0] + HOLE[1]) / 2.0;
    let cover = Gable {
        ridge: [-mid, RIDGE + 1.36, 0.0],
        long: 2.05,
        run: 0.92,
        fall: 0.80,
        keel: 0.0,
        courses: 2,
        thick: 0.05,
        kick: 0.12,
        coat: Coat::HoneyScales,
    };
    let mut parts = cover.slopes();
    parts.push(cover.beam(0.055, 0.24, 0.12, Coat::Red));
    let mut parts = carried(parts, [0.0; 3], quat_y(FRAC_PI_2), 1.0);
    for e in [-1.0, 1.0] {
        for z in [HOLE[0] - 0.02, HOLE[1] + 0.02] {
            parts.push(slab(
                [0.11, 1.10, 0.11],
                [e * 0.57, RIDGE + 0.39, z],
                Coat::Tarred,
            ));
        }
    }
    parts
}

/// A window of four panes in its [`Opening`]: a chalked frame as deep as the
/// wall and, for the street, blue shutters folded back.
fn open_window(hole: &Opening) -> Vec<Generator> {
    let [wide, tall] = hole.size();
    let at = plus(hole.middle(), [0.0, 0.0, THICK / 2.0 - 0.01]);
    let mut parts = vec![pane(
        plus(at, [0.0, 0.0, -0.03]),
        [wide - 0.06, tall - 0.06],
        window_card([0.64, 0.35, 0.125], 2, 2, 0.10, 0.06),
    )];
    for e in [-1.0, 1.0] {
        parts.push(slab(
            [0.10, tall + 0.14, THICK + 0.11],
            plus(at, [e * (wide / 2.0 + 0.005), 0.0, 0.0]),
            Coat::Chalk,
        ));
        parts.push(slab(
            [wide + 0.26, 0.10, THICK + 0.15],
            plus(at, [0.0, e * (tall / 2.0 + 0.005), 0.0]),
            Coat::Chalk,
        ));
        let x = e * (wide / 2.0 + 0.055 + 0.21);
        let out = plus(hole.middle(), [x, 0.0, -0.035]);
        parts.push(slab([0.40, tall - 0.04, 0.05], out, Coat::Blue));
        for y in [-0.24, 0.24] {
            parts.push(slab(
                [0.34, 0.05, 0.03],
                plus(out, [0.0, y, -0.03]),
                Coat::Chalk,
            ));
        }
    }
    parts
}

/// The two gables of upright boards between banks of stone and sods.
fn walls() -> Vec<Generator> {
    const TALL: f32 = 2.34;
    let foot = FLOOR - 0.03;
    let mut parts = Vec::new();
    for (at, turn, coat) in [
        (FRONT, 0.0, Coat::TarStaves(0.20)),
        (BACK, PI, Coat::TarStaves(0.24)),
    ] {
        let front = turn == 0.0;
        let openings: &[Opening] = if front {
            &[LIGHTS[0], DOOR, LIGHTS[1]]
        } else {
            &BEHIND
        };
        let mut wall = Wall {
            wide: 2.0 * INNER + 0.06,
            tall: TALL,
            thick: THICK,
            openings,
        }
        .lined(coat, Coat::Staves(0.20));
        for hole in openings.iter().filter(|hole| hole.sill > 0.0) {
            wall.extend(open_window(hole));
        }
        // The triangle over it, sunk in the roof's boards all the way up.
        let low = foot + TALL - 0.02;
        let high = RIDGE + 0.04 - low;
        let mut over = prim(
            cuboid_tapered_xz(
                [2.0 * high / FALL, high, THICK - 0.03],
                [0.985, 0.0],
                coat.into(),
            ),
            [0.0, low - foot + high / 2.0, THICK / 2.0],
            id_quat(),
        );
        over.kind = crate::items::util::with_face(
            over.kind,
            crate::pds::generator::FaceKey::SidePz,
            Coat::Staves(0.20).into(),
        );
        wall.push(firm(over));
        // A carved board across where they meet, outside and in.
        wall.push(slab(
            [2.0 * INNER + 0.02, 0.22, 0.10],
            [0.0, TALL + 0.17, -0.02],
            Coat::Knots,
        ));
        parts.extend(carried(wall, [0.0, foot, at], quat_y(turn), 1.0));
    }
    for e in [-1.0, 1.0] {
        let mid = (FRONT + BACK) / 2.0;
        let long = BACK - FRONT;
        // Boulders below, sods over them, boards toward the room.
        parts.push(firm(slab(
            [OUTER - INNER + 0.12, 1.36, long + 0.36],
            [e * (OUTER + INNER + 0.10) / 2.0, 0.48, mid],
            Coat::FieldStone,
        )));
        parts.push(firm(slab(
            [OUTER - INNER, 1.26, long + 0.24],
            [e * (OUTER + INNER) / 2.0, 1.76, mid],
            Coat::Sods,
        )));
        parts.push(slab(
            [0.05, 2.30, long - 2.0 * THICK + 0.04],
            [e * (INNER + 0.005), FLOOR + 1.13, mid],
            Coat::Staves(0.20),
        ));
        // The plate the roof lies on, and the beam from post to post.
        parts.push(slab(
            [0.16, 0.20, long - 2.0 * THICK + 0.06],
            [e * (INNER - 0.06), under(INNER) - 0.07, mid],
            Coat::Tarred,
        ));
        parts.push(slab(
            [0.20, 0.24, long - 2.0 * THICK + 0.05],
            [e * POST, under(POST) - 0.17, mid],
            Coat::Pine(0.24),
        ));
    }
    parts
}

/// The way in: carved jambs and a lintel with two coils on it, and the red
/// door in its iron.
fn entrance() -> Vec<Generator> {
    let head = FLOOR + DOOR.head;
    let mut parts = Vec::new();
    for e in [-1.0, 1.0] {
        let x = e * 0.78;
        parts.push(firm(slab(
            [0.36, DOOR.head + 0.10, 0.44],
            [x, FLOOR + DOOR.head / 2.0, FRONT + 0.10],
            Coat::Red,
        )));
        parts.push(slab(
            [0.22, DOOR.head - 0.30, 0.05],
            [x, FLOOR + DOOR.head / 2.0, FRONT - 0.13],
            Coat::Knots,
        ));
        parts.push(curl(
            [e * 0.66, head + 0.53, FRONT - 0.06],
            [0.22, 0.066],
            if e > 0.0 { -FRAC_PI_2 } else { FRAC_PI_2 },
            1.15,
            Coat::Yellow,
        ));
    }
    parts.push(firm(slab(
        [2.16, 0.32, 0.50],
        [0.0, head + 0.15, FRONT + 0.09],
        Coat::DarkKnots,
    )));
    parts.push(firm(slab(
        [1.24, 0.06, 0.62],
        [0.0, FLOOR + 0.005, FRONT + 0.10],
        Coat::Granite,
    )));

    let (wide, tall) = (1.18, DOOR.head - 0.05);
    let hinge = [-wide / 2.0, FLOOR + 0.035, FRONT + 0.20];
    let at = |x: f32, y: f32, z: f32| plus(hinge, [x, y, z]);
    let mut leaf = vec![slab(
        [wide, tall, 0.060],
        at(wide / 2.0, tall / 2.0, 0.0),
        Coat::Red,
    )];
    let mut iron = Carving::new();
    for z in [-0.037, 0.037] {
        for i in 1..5 {
            let x = wide * i as f32 / 5.0;
            iron.bar(
                Coat::Black,
                [x, 0.02, z * 0.85],
                [x, tall - 0.02, z * 0.85],
                [0.012, 0.012],
            );
        }
        for up in [0.42, 1.68] {
            iron.bar(
                Coat::Iron,
                [0.02, up, z],
                [wide * 0.86, up, z],
                [0.06, 0.022],
            );
            for (k, f) in [-1.0, 1.0].into_iter().enumerate() {
                let z = z * (1.12 + 0.08 * k as f32);
                iron.bar(
                    Coat::Iron,
                    [wide * 0.30, up, z],
                    [wide * 0.46, up + f * 0.17, z],
                    [0.045, 0.020],
                );
                iron.bar(
                    Coat::Iron,
                    [wide * 0.72, up, z],
                    [wide * 0.88, up + f * 0.15, z],
                    [0.045, 0.020],
                );
            }
        }
    }
    leaf.push(iron.at(hinge, id_quat()));
    for z in [-0.06, 0.06] {
        leaf.push(tipped(
            hoop([0.08, 0.015], [6, 14], at(wide * 0.85, 1.05, z), Coat::Iron),
            quat_x(FRAC_PI_2),
        ));
    }
    parts.push(hung(hinge, tall, 1.0, Swing::Inward, Coat::Iron, leaf));
    parts
}

/// What stands before the gable under the roof's end: two posts, the tie
/// over them, a sun wheel in the triangle, a torch, the sign and a bench.
fn porch(joinery: &Joinery) -> Vec<Generator> {
    let z = FRONT - 0.58;
    let tie = 3.12;
    let half = (RIDGE - tie) / FALL;
    let mut parts = Vec::new();
    for e in [-1.0, 1.0] {
        let x = e * 1.42;
        parts.push(firm(slab(
            [0.28, tie - FLOOR, 0.28],
            [x, (tie + FLOOR) / 2.0 - 0.02, z],
            Coat::DarkKnots,
        )));
        parts.push(firm(worn(
            [0.44, 0.26, 0.44],
            0.04,
            [x, FLOOR + 0.11, z],
            Coat::Granite,
        )));
        let (foot, head) = ([x, tie - 0.85, z], [x - e * 0.72, tie, z]);
        parts.push(super::roofs::beam(
            foot,
            head,
            [0.15, 0.14],
            [0.0, 0.0, -1.0],
            Coat::Yellow,
        ));
    }
    parts.push(slab(
        [2.0 * half + 0.1, 0.30, 0.24],
        [0.0, tie, z + 0.01],
        Coat::Red,
    ));
    parts.push(slab(
        [2.0 * half - 0.5, 0.17, 0.05],
        [0.0, tie, z - 0.125],
        Coat::DarkKnots,
    ));
    parts.push(slab(
        [0.22, RIDGE - tie, 0.18],
        [0.0, (RIDGE + tie) / 2.0, z + 0.02],
        Coat::Red,
    ));
    let mut sun = Carving::new();
    sun.plate(Coat::Yellow, [0.0; 3], [0.50, 0.50], 0.06);
    sun.plate(Coat::Red, [0.0, 0.0, -0.02], [0.43, 0.43], 0.06);
    for i in 0..8 {
        let (s, c) = (PI * i as f32 / 4.0).sin_cos();
        let z = -0.056 - 0.001 * i as f32;
        sun.stroke(
            Coat::Chalk,
            [0.08 * c, 0.08 * s, z],
            [0.41 * c, 0.41 * s, z],
            [0.13, 0.02],
            0.8,
        );
    }
    sun.knob(Coat::Gilt, [0.0, 0.0, -0.07], [0.12, 0.12], 0.10, 0.5);
    parts.push(sun.at([0.0, tie + 0.92, z - 0.11], id_quat()));
    parts.extend(torch([-1.42, 2.28, z - 0.13], id_quat(), 2.0));

    // The sign: a gilded horn with mead in it, on two cords from the tie.
    let hang = [2.05, tie - 0.14, z];
    let on = |x: f32, y: f32| plus(hang, [x, y, 0.0]);
    let mut horn = drinking_horn(on(-0.02, -0.62), 0.0, 1.75, Coat::Gilt);
    horn.push(boss(
        [0.13, 0.085, 0.13],
        [6, 12],
        on(0.345, -0.335),
        Coat::Chalk,
    ));
    for (x, long) in [(-0.16, 0.50), (0.20, 0.38)] {
        horn.push(drum(0.012, long, 5, on(x, -long / 2.0), Coat::Rope));
    }
    parts.push(turning(
        drum(0.03, 0.10, 8, hang, Coat::Iron),
        [1.0, 0.0, 0.0],
        windblown(8.0),
        horn,
    ));

    parts.extend(carried(
        joinery.bench(1.35, 2),
        [-2.55, FLOOR, FRONT - 0.36],
        id_quat(),
        1.0,
    ));
    parts.extend(barrel([2.75, FLOOR, FRONT - 0.42], 0.27, 0.72));
    parts
}

/// A horn lying on its curve, its mouth up toward +X along `yaw`, its bow's
/// lowest point at `at`; `size` 1 holds a pint.
fn drinking_horn(at: [f32; 3], yaw: f32, size: f32, coat: Coat) -> Vec<Generator> {
    let run = [
        [-0.17, 0.115, 0.0, 0.010],
        [-0.13, 0.045, 0.0, 0.017],
        [-0.04, 0.012, 0.0, 0.028],
        [0.08, 0.040, 0.0, 0.040],
        [0.19, 0.140, 0.0, 0.052],
    ];
    let mut parts = vec![limb(&run, [8, 3], coat)];
    let rim = if coat == Coat::Gilt {
        Coat::Red
    } else {
        Coat::Gilt
    };
    parts.push(limb(
        &[[0.170, 0.120, 0.0, 0.054], [0.185, 0.134, 0.0, 0.057]],
        [10, 2],
        rim,
    ));
    carried(parts, at, quat_y(yaw), size)
}

/// A barrel standing on `foot`, two hoops round it.
fn barrel(foot: [f32; 3], radius: f32, high: f32) -> Vec<Generator> {
    let r = radius;
    let cask = [(r * 0.82, 0.0), (r, high * 0.5), (r * 0.82, high)];
    let mut parts = ringed(&cask, 18, foot, Coat::Honey);
    // What one runs into is a block within.
    parts.push(firm(slab(
        [1.3 * r, high - 0.06, 1.3 * r],
        plus(foot, [0.0, high / 2.0, 0.0]),
        Coat::Honey,
    )));
    let lid = [(r * 0.72, high - 0.02), (r * 0.72, high + 0.006)];
    parts.extend(ringed(&lid, 16, foot, Coat::Bone));
    for up in [0.10, 0.26, 0.74, 0.90] {
        let girth = r * (1.0 - 0.36 * (up - 0.5f32).abs()) + 0.008;
        let hoop = [(girth, high * up - 0.018), (girth, high * up + 0.018)];
        parts.extend(ringed(&hoop, 18, foot, Coat::Iron));
    }
    parts
}

/// The fire down the middle: a bed of coals in a kerb of boulders, logs and
/// flames on it in three places, and the cauldron over the one between, on an
/// iron spit from end to end, which keeps a visitor out of the fire.
fn fire() -> Vec<Generator> {
    let mid = (FIRE[0] + FIRE[1]) / 2.0;
    let long = FIRE[1] - FIRE[0];
    let mut parts = vec![
        firm(slab(
            [1.02, 0.22, long - 0.10],
            [0.0, FLOOR + 0.10, mid],
            Coat::Stone,
        )),
        slab(
            [0.72, 0.05, long - 0.44],
            [0.0, COALS - 0.025, mid],
            Coat::Coals,
        ),
    ];
    // No two boulders alike, and none as high as its neighbour.
    let stones = (long / 0.34).round() as usize;
    for i in 0..stones {
        for e in [-1.0, 1.0] {
            let k = 2 * i + (e > 0.0) as usize;
            let z = FIRE[0] + long * (i as f32 + 0.5) / stones as f32;
            let high = 0.29 + 0.022 * jitter(k, 3);
            parts.push(tipped(
                slab(
                    [0.20, high, 0.315],
                    [
                        e * (0.45 + 0.012 * jitter(k, 5)),
                        FLOOR + high / 2.0 - 0.01,
                        z,
                    ],
                    if jitter(k, 9) > 0.35 {
                        Coat::Bone
                    } else {
                        Coat::Stone
                    },
                ),
                quat_y(0.09 * jitter(k, 7)),
            ));
        }
    }
    for (e, z) in [(-1.0, FIRE[0]), (1.0, FIRE[1])] {
        for (i, x) in row(3, 0.27).enumerate() {
            let high = 0.30 + 0.02 * jitter(i, 31);
            parts.push(slab(
                [0.25, high, 0.20],
                [
                    x,
                    FLOOR + high / 2.0 - 0.01,
                    z - e * (0.11 + 0.01 * i as f32),
                ],
                Coat::Stone,
            ));
        }
    }
    let mut logs = Carving::new();
    for (k, z) in [-1.45_f32, POSTS[1], 0.72].into_iter().enumerate() {
        for i in 0..4 {
            let turn = 0.5 + PI * i as f32 / 4.0 + 0.2 * k as f32;
            let (s, c) = turn.sin_cos();
            let up = COALS + 0.03 + 0.03 * i as f32;
            logs.rod(
                [Coat::Pitch, Coat::Tarred][i % 2],
                [-0.27 * c, up, z - 0.30 * s],
                [0.27 * c, up + 0.04, z + 0.30 * s],
                0.045,
            );
        }
        let pot = k == 1;
        let mut blaze = Fire::of(Blaze::Campfire, if pot { 0.36 } else { 0.72 })
            .smoky(0.05)
            .on(0.17);
        if !pot {
            blaze = blaze.lit(Lamp::Fire {
                over: if k == 0 { 2.3 } else { 1.9 },
            });
        }
        if k == 0 {
            blaze = blaze.crackling(fx::fire_crackle());
        }
        parts.push(blaze.at([0.0, COALS + 0.12, z], 0x4EA2 + k as u64));
    }
    parts.push(logs.at([0.0; 3], id_quat()));

    // The cauldron on its chain from the spit.
    let pot = [0.0, COALS + 0.46, POSTS[1]];
    parts.push(firm(thrown(
        &[
            (0.0, 0.0),
            (0.16, 0.01),
            (0.29, 0.13),
            (0.31, 0.25),
            (0.26, 0.37),
            (0.29, 0.41),
            (0.26, 0.41),
            (0.24, 0.34),
            (0.0, 0.33),
        ],
        20,
        pot,
        Coat::Iron,
    )));
    parts.push(drum(
        0.25,
        0.03,
        16,
        plus(pot, [0.0, 0.345, 0.0]),
        Coat::Honey,
    ));
    for (i, (x, z)) in [(-0.10, 0.06), (0.09, -0.07), (0.02, 0.13)]
        .into_iter()
        .enumerate()
    {
        parts.push(boss(
            [0.045, 0.025, 0.04],
            [5, 8],
            plus(pot, [x, 0.362, z]),
            [Coat::Red, Coat::BladeLight, Coat::Chalk][i],
        ));
    }
    let mut chain = Carving::new();
    let ring = plus(pot, [0.0, 0.78, 0.0]);
    for e in [-1.0, 1.0] {
        chain.rod(Coat::Iron, plus(pot, [e * 0.285, 0.38, 0.0]), ring, 0.012);
    }
    chain.rod(Coat::Iron, ring, [0.0, SPIT, POSTS[1]], 0.016);
    parts.push(chain.at([0.0; 3], id_quat()));

    let ends = [FIRE[0] + 0.16, FIRE[1] - 0.16];
    let mut spit = Carving::solid();
    spit.rod(
        Coat::Iron,
        [0.0, SPIT, ends[0] - 0.14],
        [0.0, SPIT, ends[1] + 0.14],
        0.022,
    );
    let mut forks = Carving::new();
    for z in ends {
        spit.rod(Coat::Iron, [0.0, FLOOR, z], [0.0, SPIT - 0.03, z], 0.026);
        for e in [-1.0, 1.0] {
            forks.rod(
                Coat::Iron,
                [0.0, SPIT - 0.07, z],
                [e * 0.075, SPIT + 0.07, z],
                0.016,
            );
        }
    }
    // Fish on hooks, off the flames' middles.
    for (i, z) in [-1.06_f32, -0.82, 0.16, 0.34, 1.05].into_iter().enumerate() {
        let long = 0.30 + 0.04 * jitter(i, 41);
        let hook = [0.0, SPIT - 0.09, z];
        forks.rod(Coat::Iron, [0.0, SPIT + 0.03, z], hook, 0.007);
        let belly = [0.0, SPIT - 0.09 - 0.55 * long, z];
        let head = [0.0, SPIT - 0.09 - long, z];
        forks.stroke(Coat::Fish, belly, hook, [0.036, 0.085], 0.72);
        forks.stroke(Coat::Fish, belly, head, [0.035, 0.084], 0.5);
    }
    parts.push(spit.at([0.0; 3], id_quat()));
    parts.push(forks.at([0.0; 3], id_quat()));
    parts
}

/// How high the spit over the long fire lies: over the cauldron, and too high
/// to step over.
const SPIT: f32 = COALS + 1.30;

/// How high the ties between the posts lie.
const TIE: f32 = FLOOR + 2.72;

/// The posts with their rings, the ties between them, and what hangs there.
fn frame() -> Vec<Generator> {
    let mut posts = Carving::solid();
    let mut rings = Carving::new();
    let mut parts = Vec::new();
    for z in POSTS {
        for e in [-1.0, 1.0] {
            let x = e * POST;
            let on = |y: f32| [x, y, z];
            posts.post(
                Coat::Honey,
                on(FLOOR - 0.02),
                on(under(POST) - 0.06),
                0.13,
                0.12,
            );
            for (up, high, wide, coat) in [
                (0.0, 0.16, 0.172, Coat::Stone),
                (1.36, 0.05, 0.142, Coat::Yellow),
                (1.41, 0.13, 0.137, Coat::Red),
                (1.54, 0.05, 0.141, Coat::Yellow),
                (2.20, 0.06, 0.140, Coat::Yellow),
            ] {
                rings.rod(coat, on(FLOOR + up), on(FLOOR + up + high), wide);
            }
            // A knee up to the tie.
            rings.bar(
                Coat::Tarred,
                [x, TIE - 0.62, z],
                [x - e * 0.60, TIE, z],
                [0.11, 0.10],
            );
        }
        parts.push(slab(
            [2.0 * POST + 0.30, 0.22, 0.17],
            [0.0, TIE, z],
            Coat::DarkKnots,
        ));
    }
    parts.push(posts.at([0.0; 3], id_quat()));
    parts.push(rings.at([0.0; 3], id_quat()));
    // Fish drying over the benches, on a rod from tie to tie.
    let mut fish = Carving::new();
    let [a, b] = [POSTS[0], POSTS[1]];
    for (x, y) in [(1.30, TIE - 0.06), (-1.30, TIE - 0.06)] {
        fish.rod(Coat::Tarred, [x, y, a], [x, y, b], 0.020);
        for i in 0..7 {
            let z = a + 0.30 + 0.25 * i as f32;
            let long = 0.36 + 0.05 * jitter(i, 6);
            // Hung by the tail: a fan over the rod, a belly, a blunt head.
            let (tail, belly) = ([x, y - 0.01, z], [x, y - 0.55 * long, z]);
            fish.stroke(Coat::Fish, [x, y + 0.06, z], tail, [0.018, 0.085], 0.7);
            fish.stroke(Coat::Fish, belly, tail, [0.040, 0.105], 0.72);
            fish.stroke(Coat::Fish, belly, [x, y - long, z], [0.039, 0.104], 0.5);
        }
    }
    parts.push(fish.at([0.0; 3], id_quat()));
    parts
}

/// A bench built along a wall on the side `e`, from `z[0]` to `z[1]`, fleeces
/// and wool on it where one sits: `places` at each of `spots`.
fn built_bench(e: f32, z: [f32; 2], spots: &[(f32, u32)]) -> Vec<Generator> {
    let (mid, long) = ((z[0] + z[1]) / 2.0, z[1] - z[0]);
    let wide = INNER - BENCH;
    let top = FLOOR + BENCH_HIGH;
    let mut parts = vec![
        firm(slab(
            [wide, BENCH_HIGH - 0.03, long],
            [
                e * (BENCH + wide / 2.0 + 0.03),
                FLOOR + BENCH_HIGH / 2.0 - 0.02,
                mid,
            ],
            Coat::TarStaves(0.20),
        )),
        firm(slab(
            [wide + 0.01, 0.06, long + 0.04],
            [e * (BENCH + wide / 2.0 - 0.01), top - 0.03, mid],
            Coat::Pine(0.24),
        )),
    ];
    for (i, &(at, places)) in spots.iter().enumerate() {
        let coat = [Coat::Fleece, Coat::Madder, Coat::Woad][(i + (e > 0.0) as usize) % 3];
        let wide = 0.62 * places as f32;
        parts.push(slab(
            [0.66, 0.05, wide],
            [e * (BENCH + 0.33), top + 0.018, at],
            coat,
        ));
        // A roll of it against the wall to lean on.
        parts.push(worn(
            [0.20, 0.26, wide - 0.14],
            0.09,
            [e * (INNER - 0.14), top + 0.12, at],
            [Coat::Woad, Coat::Linen, Coat::Madder][(i + (e > 0.0) as usize) % 3],
        ));
        parts.push(tipped(
            seat([e * (BENCH + 0.30), top + 0.043, at], places),
            quat_y(e * FRAC_PI_2),
        ));
    }
    parts
}

/// The boards on trestles before the benches, and what is eaten there.
fn tables(joinery: &Joinery) -> Vec<Generator> {
    let mut parts = Vec::new();
    for e in [-1.0, 1.0] {
        let at = [e * 1.72, FLOOR, -1.45];
        parts.extend(carried(
            joinery.table([2.00, 0.74, 0.54]),
            at,
            quat_y(e * FRAC_PI_2),
            1.0,
        ));
        let on = |x: f32, z: f32| plus(at, [x, 0.74, z]);
        for (i, z) in [-0.68, 0.02, 0.66].into_iter().enumerate() {
            // A board with bread, a bowl, cheese.
            let spot = on(e * 0.09, z + 0.05 * e);
            parts.push(slab(
                [0.24, 0.02, 0.32],
                plus(spot, [0.0, 0.008, 0.0]),
                Coat::Honey,
            ));
            match (i + (e > 0.0) as usize) % 3 {
                0 => parts.push(boss(
                    [0.085, 0.06, 0.12],
                    [6, 12],
                    plus(spot, [0.0, 0.05, 0.0]),
                    Coat::Honey,
                )),
                1 => parts.push(drum(
                    0.095,
                    0.09,
                    12,
                    plus(spot, [0.0, 0.06, 0.0]),
                    Coat::Yellow,
                )),
                _ => parts.extend(bowl(plus(spot, [0.0, 0.015, 0.0]), 0.10, Coat::Red)),
            }
            parts.push(cup(on(-e * 0.14, z + 0.20)));
        }
        parts.extend(drinking_horn(
            on(-e * 0.12, -0.36),
            1.2 + e,
            1.0,
            Coat::Bone,
        ));
    }
    parts
}

/// A turned cup of pine standing on `foot`.
fn cup(foot: [f32; 3]) -> Generator {
    drum(0.040, 0.10, 10, plus(foot, [0.0, 0.05, 0.0]), Coat::Tarred)
}

/// A bowl on `foot`, something in it.
fn bowl(foot: [f32; 3], r: f32, coat: Coat) -> Vec<Generator> {
    vec![
        drum(r * 0.6, 0.03, 12, plus(foot, [0.0, 0.015, 0.0]), coat),
        drum(r, 0.05, 14, plus(foot, [0.0, 0.050, 0.0]), coat),
        drum(
            r * 0.86,
            0.02,
            14,
            plus(foot, [0.0, 0.070, 0.0]),
            Coat::Bone,
        ),
    ]
}

/// The high seat on its step: room for two between carved posts,
/// and over it the crew's shields on crossed spears.
fn high_seat() -> Vec<Generator> {
    let back = BACK - THICK;
    let step = FLOOR + 0.20;
    let mut parts = vec![
        firm(slab(
            [2.50, 0.24, 1.48],
            [0.0, step - 0.12, back - 0.73],
            Coat::Pine(0.20),
        )),
        slab(
            [2.20, 0.014, 1.30],
            [0.0, step + 0.006, back - 0.76],
            Coat::Madder,
        ),
        firm(slab(
            [1.30, 0.40, 0.56],
            [0.0, step + 0.20, back - 0.36],
            Coat::DarkKnots,
        )),
        firm(slab(
            [1.34, 0.05, 0.62],
            [0.0, step + 0.415, back - 0.38],
            Coat::Honey,
        )),
        firm(slab(
            [1.42, 1.62, 0.09],
            [0.0, step + 0.83, back - 0.10],
            Coat::Knots,
        )),
        slab(
            [1.20, 0.05, 0.60],
            [0.0, step + 0.458, back - 0.40],
            Coat::Fleece,
        ),
        slab(
            [1.10, 0.62, 0.07],
            [0.0, step + 0.80, back - 0.165],
            Coat::Fleece,
        ),
        seat([0.0, step + 0.483, back - 0.44], 2),
    ];
    for e in [-1.0, 1.0] {
        let x = e * 0.78;
        parts.push(firm(slab(
            [0.17, 2.05, 0.17],
            [x, step + 1.02, back - 0.30],
            Coat::DarkKnots,
        )));
        parts.push(slab(
            [0.22, 0.07, 0.22],
            [x, step + 2.06, back - 0.30],
            Coat::Yellow,
        ));
        parts.push(firm(slab(
            [0.11, 0.07, 0.56],
            [x - e * 0.045, step + 0.72, back - 0.42],
            Coat::Red,
        )));
        // A gilt apple on the post, as a ship's stem has it.
        let top = [x, step + 2.09, back - 0.30];
        parts.extend(ringed(
            &[
                (0.05, 0.0),
                (0.05, 0.06),
                (0.10, 0.12),
                (0.10, 0.20),
                (0.04, 0.27),
            ],
            12,
            top,
            Coat::Yellow,
        ));
    }
    let wall = back - 0.05;
    let shield = |x: f32, y: f32| ([x, y, wall - 0.03], id_quat());
    parts.push(spears(&[
        ([-1.25, FLOOR + 2.25, wall], [0.95, FLOOR + 4.05, wall]),
        (
            [1.25, FLOOR + 2.25, wall - 0.02],
            [-0.95, FLOOR + 4.05, wall - 0.02],
        ),
    ]));
    parts.extend(shields_of(
        3,
        0.40,
        &[
            shield(0.0, FLOOR + 3.55),
            shield(-0.98, FLOOR + 2.72),
            shield(0.98, FLOOR + 2.72),
        ],
        0,
    ));
    parts
}

/// A long band of linen on both side walls with ships sailing along it.
fn woven_ships() -> Vec<Generator> {
    let mut ship = Carving::new();
    for (k, (a, b, wide)) in [
        ([-0.36, -0.075], [0.36, -0.075], 0.075),
        ([-0.34, -0.07], [-0.52, 0.06], 0.060),
        ([0.34, -0.07], [0.52, 0.06], 0.060),
        ([-0.51, 0.04], [-0.47, 0.15], 0.040),
        ([0.51, 0.04], [0.58, 0.14], 0.040),
    ]
    .into_iter()
    .enumerate()
    {
        // Where two timbers lap, one lies under the other.
        let z = 0.0025 * k as f32;
        ship.bar(
            Coat::Tarred,
            [a[0], a[1], z],
            [b[0], b[1], z],
            [wide, 0.016],
        );
    }
    ship.bar(
        Coat::Tarred,
        [0.0, -0.05, 0.0],
        [0.0, 0.235, 0.0],
        [0.022, 0.020],
    );
    for i in 0..5 {
        let x = -0.20 + 0.10 * i as f32;
        ship.bar(
            [Coat::Red, Coat::Yellow][i % 2],
            [x, 0.015, -0.006],
            [x * 1.08, 0.205, -0.006],
            [0.098, 0.012],
        );
        // The shields along her side.
        ship.plate(
            [Coat::Yellow, Coat::Blue][i % 2],
            [-0.26 + 0.13 * i as f32, -0.045, -0.012],
            [0.045, 0.045],
            0.012,
        );
    }
    for i in 0..6 {
        let x = -0.62 + 0.21 * i as f32;
        let z = -0.001 * i as f32;
        ship.bar(
            Coat::Blue,
            [x, -0.20, z],
            [x + 0.105, -0.145, z],
            [0.030, 0.014],
        );
        ship.bar(
            Coat::Blue,
            [x + 0.10, -0.145, z - 0.002],
            [x + 0.21, -0.20, z - 0.002],
            [0.030, 0.014],
        );
    }
    let y = FLOOR + 1.42;
    let mut spots = Vec::new();
    let mut parts = Vec::new();
    for (e, z0, z1, count) in [(1.0, -3.30, 2.70, 4), (-1.0, -3.30, 1.05, 3)] {
        let (mid, long) = ((z0 + z1) / 2.0, z1 - z0);
        parts.push(slab(
            [0.03, 0.58, long],
            [e * (INNER - 0.028), y, mid],
            Coat::Linen,
        ));
        for (up, coat) in [(-0.27, Coat::Red), (0.27, Coat::Red), (0.335, Coat::Tarred)] {
            let deep = if up > 0.3 { 0.06 } else { 0.036 };
            parts.push(slab(
                [deep, 0.05, long + 0.02],
                [e * (INNER - 0.034), y + up, mid],
                coat,
            ));
        }
        for i in 0..count {
            let z = z0 + long * (i as f32 + 0.5) / count as f32;
            spots.push(([e * (INNER - 0.050), y, z], quat_y(e * FRAC_PI_2)));
        }
    }
    parts.push(ship.each(&spots));
    parts
}

/// The corner where the mead is: a counter, the great cask behind it, a
/// shelf of horns and bowls, and the soapstone lamp over it all.
fn brewers_corner(joinery: &Joinery) -> Vec<Generator> {
    let at = [-1.98, FLOOR, 2.78];
    let mut parts = carried(
        joinery.counter([1.56, 1.02, 0.52]),
        at,
        quat_y(-FRAC_PI_2),
        1.0,
    );
    let on = |x: f32, z: f32| plus(at, [x, 1.02, z]);
    parts.extend(drinking_horn(on(0.06, -0.42), 1.9, 1.15, Coat::Bone));
    parts.extend(drinking_horn(on(-0.02, -0.16), 1.3, 1.05, Coat::Bone));
    for (x, z) in [(0.10, 0.12), (-0.02, 0.22), (0.12, 0.30)] {
        parts.push(cup(on(x, z)));
    }
    parts.push(thrown(
        &[
            (0.0, 0.0),
            (0.075, 0.0),
            (0.115, 0.09),
            (0.10, 0.19),
            (0.055, 0.25),
            (0.070, 0.30),
            (0.0, 0.28),
        ],
        14,
        on(-0.06, 0.56),
        Coat::Blue,
    ));
    // The cask lies on its cradle, its tap to the room.
    let back = BACK - THICK;
    let bed = [-2.86, FLOOR + 0.72, back];
    parts.extend(carried(
        barrel([0.0; 3], 0.42, 0.88),
        plus(bed, [0.0, 0.0, -0.02]),
        quat_x(-FRAC_PI_2),
        1.0,
    ));
    for z in [0.18, 0.72] {
        parts.push(slab(
            [0.84, 0.42, 0.14],
            [bed[0], FLOOR + 0.20, back - z],
            Coat::Tarred,
        ));
    }
    parts.push(tipped(
        drum(0.026, 0.15, 8, plus(bed, [0.0, -0.24, -0.95]), Coat::Yellow),
        quat_x(FRAC_PI_2),
    ));
    // The shelf on the side wall.
    let shelf = [-(INNER - 0.14), FLOOR + 1.36, 2.20];
    parts.push(slab([0.28, 0.04, 1.35], shelf, Coat::Honey));
    for z in [-0.5, 0.5] {
        parts.push(slab(
            [0.24, 0.10, 0.05],
            plus(shelf, [-0.01, -0.06, z]),
            Coat::Tarred,
        ));
    }
    for (i, z) in row(4, 0.33).enumerate() {
        let on = plus(shelf, [0.0, 0.02, z]);
        if i % 2 == 0 {
            parts.extend(bowl(on, 0.11, [Coat::Red, Coat::Yellow][i / 2]));
        } else {
            parts.push(cup(plus(on, [0.04, 0.0, 0.05])));
            parts.push(cup(plus(on, [-0.03, 0.0, -0.06])));
        }
    }
    // A dish of oil on three chains.
    let lamp = [-1.72, FLOOR + 1.96, 2.45];
    parts.push(thrown(
        &[
            (0.0, 0.0),
            (0.06, 0.005),
            (0.13, 0.06),
            (0.115, 0.065),
            (0.0, 0.03),
        ],
        14,
        lamp,
        Coat::Stone,
    ));
    let mut chains = Carving::new();
    let hook = [lamp[0], under(lamp[0]) + 0.02, lamp[2]];
    let knot = plus(lamp, [0.0, 0.42, 0.0]);
    for i in 0..3 {
        let (s, c) = (2.0 * PI * i as f32 / 3.0).sin_cos();
        chains.rod(
            Coat::Iron,
            plus(lamp, [0.12 * c, 0.06, 0.12 * s]),
            knot,
            0.006,
        );
    }
    chains.rod(Coat::Iron, knot, hook, 0.008);
    parts.push(chains.at([0.0; 3], id_quat()));
    parts.push(
        Fire::of(Blaze::Candle, 0.17)
            .lit(Lamp::Flame { over: 2.0 })
            .at(plus(lamp, [0.0, 0.045, 0.0]), 0x011A),
    );
    parts
}

/// Behind the house: firewood under the roof's end and two shields hung up
/// to dry, so that the back looks lived with too.
fn behind() -> Vec<Generator> {
    let mut logs = Carving::new();
    let z = BACK + 0.05;
    for up in 0..3 {
        for i in 0..7 - up {
            let k = 10 * up + i;
            let r = 0.088 + 0.008 * jitter(k, 2);
            let x = (i as f32 - (6 - up) as f32 / 2.0) * 0.186;
            let y = FLOOR + 0.09 + 0.157 * up as f32;
            let out = z + 0.36 + 0.02 * jitter(k, 4);
            logs.rod(
                if k % 3 == 1 {
                    Coat::Tarred
                } else {
                    Coat::Pitch
                },
                [x, y, z],
                [x, y, out],
                r,
            );
            logs.rod(Coat::Honey, [x, y, z + 0.1], [x, y, out + 0.008], r * 0.84);
        }
    }
    let mut parts = vec![logs.at([0.0; 3], id_quat())];
    let spots = [
        ([-0.62, FLOOR + 1.62, BACK + 0.09], quat_y(PI)),
        ([0.62, FLOOR + 1.62, BACK + 0.09], quat_y(PI)),
    ];
    parts.extend(shields_of(2, 0.42, &spots, 3));
    parts
}

/// Grass and flowers on the turf, and who eats them.
fn pasture() -> Vec<Generator> {
    let top = 0.46;
    let spots: Vec<[f32; 3]> = (0..24)
        .map(|i| {
            let e = if i % 2 == 0 { 1.0 } else { -1.0 };
            let x = e * (0.35 + 3.75 * ((i * 7 % 12) as f32 + 0.5) / 12.0);
            let z = ROOF[0] + 0.25 + (ROOF[1] - ROOF[0] - 0.5) * (i as f32 + 0.5) / 24.0;
            [x, under(x) + top - 0.02, z + 0.1 * jitter(i, 3)]
        })
        // Not through the small roof.
        .filter(|[x, _, z]| x.abs() > 1.05 || *z < -0.5 || *z > 1.8)
        .collect();
    let mut parts = grass(&spots, 0.36, 41);
    parts.extend(goat([0.02, RIDGE + 0.60, -2.75], FRAC_PI_2 - 0.45, false));
    parts
}

fn build_tree() -> Generator {
    let size = [8.7, 9.3];
    let mid = -0.28;
    let ground = firm(worn(
        [size[0], FLOOR + 0.05, size[1]],
        0.06,
        [0.0, (FLOOR - 0.05) / 2.0, mid],
        Coat::FieldStone,
    ));
    let joinery = Joinery {
        board: Coat::Pine(0.18).into(),
        leg: Coat::Tarred.into(),
        pad: None,
    };
    let mut parts = vec![slab(
        [2.0 * INNER, 0.03, BACK - FRONT - 2.0 * THICK + 0.02],
        [0.0, FLOOR + 0.002, (FRONT + BACK) / 2.0],
        Coat::Tar(0.24),
    )];
    parts.extend(carried(
        stoop(FLOOR, 2.3, Coat::Granite),
        [0.0, 0.0, mid - size[1] / 2.0],
        id_quat(),
        1.0,
    ));
    parts.extend(walls());
    parts.extend(roof());
    parts.extend(entrance());
    parts.extend(porch(&joinery));
    parts.extend(frame());
    parts.extend(burning(fire()));
    parts.extend(built_bench(1.0, [-3.45, 2.35], &[(-1.45, 3), (0.65, 3)]));
    parts.extend(built_bench(-1.0, [-3.45, 1.05], &[(-1.45, 3), (0.42, 2)]));
    parts.extend(tables(&joinery));
    parts.extend(high_seat());
    parts.extend(woven_ships());
    parts.extend(burning(brewers_corner(&joinery)));
    parts.push(keeper(
        [-2.78, FLOOR, 2.15],
        1.0,
        ThemeArchetype::Nordic,
        0x4EA2,
    ));
    parts.extend(behind());
    parts.extend(pasture());
    let hole = (HOLE[0] + HOLE[1]) / 2.0;
    parts.push(fx::hearth_smoke([0.0, RIDGE + 0.75, hole], 0x4EA2_0511));
    housed(ground, footing(size[0], size[1], [0.0, mid], 6.5), parts)
}
