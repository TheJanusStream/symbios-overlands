//! Watch post - a roofed platform on four stilts, a ladder to its open
//! front (#972). An escalation-Conflict scatter prop: somebody sits up so
//! that the rest can sleep.
//!
//! Round poles, lashed and not nailed, and a roof of old boards with two new
//! ones in it. Whoever has the night has hung a lamp under the eave and
//! thrown a blanket over the rail. On one leg, out of the cats' reach, they
//! have put up a nesting box, and it is taken.
//!
//! The -Z front is the open side: the lookout's view, the lamp and the
//! ladder are there.

use std::f32::consts::FRAC_PI_4;

use crate::catalogue::items::fx::light::{Lamp, lit};
use crate::catalogue::items::util::{
    bind, bind_walls, carried, cone, cushion, cut_round, disc, drum, firm, hoop, id_quat, limb,
    prim, quat_mul, quat_x, quat_y, quat_z, slab, strut, thrown, tipped, upright,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::{EscalationBand, EscalationTier, ThemeArchetype};

use super::coats::{Coat, Dye, Wood};
use super::craft::{bud, held, hung, lashing};
use super::life::{self, Bird};

/// Where the legs stand on the ground and where they meet the deck.
const FOOT: f32 = 0.80;
const HEAD: f32 = 0.66;
/// The deck's top, half its width, and the eave.
const DECK: f32 = 2.05;
const DECK_HALF: f32 = 0.80;
const EAVE: f32 = 3.32;
/// The ladder's foot on the ground and its head on the deck's edge.
const LADDER_X: f32 = 0.30;
const LADDER: [[f32; 2]; 2] = [[0.0, -1.40], [DECK + 0.32, -0.80]];

pub struct WatchPost;

impl CatalogueEntry for WatchPost {
    fn slug(&self) -> &'static str {
        "watch_post"
    }
    fn name(&self) -> &'static str {
        "Watch Post"
    }
    fn description(&self) -> &'static str {
        "Roofed lookout on stilts, with a lamp, a blanket and a nesting box on one leg."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Prop
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        super::all_themes()
    }
    fn escalation_band(&self) -> EscalationBand {
        EscalationBand::only(EscalationTier::Conflict)
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 1.4,
            min_spawn_dist: 20.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The four corners, front left first, going round.
const CORNERS: [[f32; 2]; 4] = [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]];

/// How far out a leg's middle is at height `y`.
fn leg(y: f32) -> f32 {
    FOOT + (HEAD - FOOT) * y / DECK
}

fn frame() -> Vec<Generator> {
    let mut parts = Vec::new();
    for (i, [x, z]) in CORNERS.into_iter().enumerate() {
        // One pole from the ground to the eave, bent a little at the deck.
        let coat = Coat::Plain([Wood::Grey, Wood::Oak][usize::from(i == 1)]);
        let at = |y: f32, thick: f32| [x * leg(y), y, z * leg(y), thick];
        parts.push(firm(limb(
            &[
                at(-0.28, 0.078),
                at(0.9, 0.070),
                at(DECK - 0.1, 0.062),
                [x * 0.665, DECK + 0.70, z * 0.665, 0.050],
                [x * 0.690, EAVE + 0.03, z * 0.690, 0.045],
            ],
            [8, 2],
            coat,
        )));
        let [nx, nz] = CORNERS[(i + 1) % 4];
        // A brace from low on this leg to high on the next.
        let (low, high) = (0.45, 1.62);
        parts.push(limb(
            &[
                [x * leg(low) * 1.06, low, z * leg(low) * 1.06, 0.034],
                [nx * leg(high) * 1.06, high, nz * leg(high) * 1.06, 0.028],
            ],
            [6, 2],
            Coat::Plain(Wood::Grey),
        ));
        parts.push(lashing(
            [nx * leg(high), high, nz * leg(high)],
            [0.0, 1.0, 0.0],
            [0.082, 0.11],
            3.0,
        ));
    }
    parts
}

fn deck() -> Vec<Generator> {
    let mut boards = Vec::new();
    // Bearers under the boards, out past the legs.
    for z in [-0.60, 0.60] {
        boards.push(firm(slab(
            [1.76, 0.095, 0.085],
            [0.0, DECK - 0.088, z],
            Coat::Boards(Wood::Oak, 0.10),
        )));
    }
    for i in 0..7 {
        let x = (i as f32 - 3.0) * 0.232;
        let long = DECK_HALF * 2.0 + [0.02, -0.05, 0.04, 0.0, -0.03, 0.05, -0.02][i];
        let wood = if i == 4 { Wood::New } else { Wood::Grey };
        boards.push(firm(slab(
            [0.214, 0.042, long],
            [x, DECK - 0.021 - 0.002 * (i % 2) as f32, 0.0],
            Coat::Staves(wood, 0.11),
        )));
    }
    bind_walls(boards)
}

/// Rails round the back and the sides; the front stays open.
fn rails() -> Vec<Generator> {
    let mut parts = Vec::new();
    for (y, thick) in [(DECK + 0.60, 0.034), (DECK + 0.30, 0.026)] {
        for side in [-1.0_f32, 1.0] {
            parts.push(firm(limb(
                &[
                    [side * 0.675, y - 0.01, -0.74, thick],
                    [side * 0.670, y + 0.01, 0.0, thick * 0.95],
                    [side * 0.675, y, 0.75, thick * 0.85],
                ],
                [6, 2],
                Coat::Plain(Wood::Oak),
            )));
        }
        parts.push(firm(limb(
            &[
                [-0.76, y + 0.055, 0.675, thick],
                [0.0, y + 0.040, 0.690, thick * 0.95],
                [0.77, y + 0.050, 0.675, thick * 0.85],
            ],
            [6, 2],
            Coat::Plain(Wood::Oak),
        )));
    }
    // The blanket over the left rail: outside long, inside short.
    let folds = [0.010, -0.016, 0.014, 0.018, -0.014, 0.012, -0.010];
    let y = DECK + 0.655;
    for (out, long, thick) in [(-0.722, 0.62, 0.016), (-0.628, 0.30, 0.016)] {
        let cloth = |wide: f32, long: f32, drop: f32, thick: f32, dye: Dye| {
            hung(
                [wide, long, thick],
                &folds,
                [0.0, 0.7],
                [0.0, -drop, 0.0],
                Coat::Washed(dye),
            )
        };
        let sheets = vec![
            cloth(0.70, long, 0.0, thick, Dye::Madder),
            cloth(0.703, 0.055, long - 0.15, thick * 1.55, Dye::Linen),
            cloth(0.703, 0.028, long - 0.235, thick * 1.55, Dye::Ochre),
        ];
        parts.extend(carried(
            sheets,
            [out, y, 0.03],
            quat_y(std::f32::consts::FRAC_PI_2),
            1.0,
        ));
    }
    parts.push(limb(
        &[
            [-0.674, DECK + 0.640, -0.322, 0.050],
            [-0.674, DECK + 0.650, 0.382, 0.050],
        ],
        [8, 2],
        Coat::Washed(Dye::Madder),
    ));
    parts
}

fn roof() -> Vec<Generator> {
    let mut parts = Vec::new();
    for side in [-0.70, 0.70] {
        parts.push(strut(
            [side, EAVE, -0.98],
            [side, EAVE, 0.98],
            0.042,
            7,
            Coat::Plain(Wood::Oak).into(),
        ));
        parts.push(strut(
            [-0.98, EAVE + 0.06, side],
            [0.98, EAVE + 0.06, side],
            0.040,
            7,
            Coat::Plain(Wood::Oak).into(),
        ));
    }
    // Four slopes of boards: a cone of four sides, a corner over each pole.
    let (reach, high) = (1.52, 0.66);
    let base = EAVE + 0.05;
    let boards = Coat::Staves(Wood::Grey, 0.13);
    parts.push(prim(
        cone(reach, high, 4, boards.into()),
        [0.0, base + high / 2.0, 0.0],
        quat_y(FRAC_PI_4),
    ));
    // The slope's fall, and boards let into it: two new, one old one that
    // has slipped.
    let fall = (high / (reach * std::f32::consts::FRAC_1_SQRT_2)).atan();
    let on_slope = |along: f32, up: f32, size: [f32; 2], coat: Coat, turn: f32| {
        let run = reach * std::f32::consts::FRAC_1_SQRT_2 * (1.0 - up);
        let board = tipped(
            slab(
                [size[0], 0.022, size[1]],
                [along, base + high * up, -run],
                coat,
            ),
            quat_mul(quat_x(-fall), quat_y(turn)),
        );
        carried(vec![board], [0.0; 3], id_quat(), 1.0)
    };
    parts.extend(on_slope(
        -0.30,
        0.31,
        [0.135, 0.74],
        Coat::Plain(Wood::New),
        0.0,
    ));
    parts.extend(on_slope(
        0.36,
        0.24,
        [0.130, 0.62],
        Coat::Plain(Wood::Oak),
        0.06,
    ));
    parts.extend(carried(
        on_slope(0.18, 0.28, [0.135, 0.68], Coat::Plain(Wood::New), 0.0),
        [0.0; 3],
        quat_y(std::f32::consts::FRAC_PI_2),
        1.0,
    ));
    // Poles laid on the four hips hold it down.
    for [x, z] in CORNERS {
        let out = reach * std::f32::consts::FRAC_1_SQRT_2;
        parts.push(limb(
            &[
                [x * (out + 0.045), base - 0.015, z * (out + 0.045), 0.034],
                [x * 0.030, base + high - 0.005, z * 0.030, 0.026],
            ],
            [6, 2],
            Coat::Plain(Wood::Oak),
        ));
    }
    parts.push(bud(
        [0.0, base + high - 0.045, 0.0],
        0.24,
        Coat::Plain(Wood::Oak),
    ));
    parts
}

fn ladder() -> Vec<Generator> {
    let [[y0, z0], [y1, z1]] = LADDER;
    let at = |t: f32| [y0 + (y1 - y0) * t, z0 + (z1 - z0) * t];
    let mut parts = Vec::new();
    for side in [-0.17, 0.17] {
        let [[ya, za], [yb, zb]] = [at(-0.09), at(1.0)];
        parts.push(firm(limb(
            &[
                [LADDER_X + side, ya, za, 0.034],
                [LADDER_X + side * 0.92, yb, zb, 0.027],
            ],
            [7, 2],
            Coat::Plain(Wood::Oak),
        )));
    }
    let rungs = (0..7)
        .map(|i| {
            let [y, z] = at(0.10 + 0.125 * i as f32);
            let coat = if i == 3 { Wood::New } else { Wood::Grey };
            let half = 0.205 - 0.004 * i as f32;
            strut(
                [LADDER_X - half, y, z - 0.012],
                [LADDER_X + half, y + 0.008, z - 0.012],
                0.019,
                6,
                Coat::Plain(coat).into(),
            )
        })
        .collect();
    parts.extend(bind(rungs));
    parts
}

/// The night's lamp on a hook under the front eave.
fn lamp() -> Vec<Generator> {
    let (x, y, z) = (-0.24, EAVE - 0.40, -0.80);
    let glass = thrown(
        &[
            (0.0, 0.0),
            (0.050, 0.0),
            (0.074, 0.045),
            (0.074, 0.105),
            (0.045, 0.160),
            (0.0, 0.160),
        ],
        12,
        [x, y, z],
        Coat::Lamp,
    );
    let ring = |r: f32, at: f32| hoop([r, 0.010], [5, 12], [x, at, z], Coat::Iron);
    vec![
        lit(glass, Lamp::Flame { over: y + 0.08 }),
        cut_round(
            &[
                (0.0, 0.0),
                (0.075, 0.0),
                (0.080, 0.045),
                (0.055, 0.060),
                (0.0, 0.060),
            ],
            12,
            [x, y - 0.055, z],
            Coat::Tin,
        ),
        thrown(
            &[
                (0.0, 0.0),
                (0.062, 0.0),
                (0.070, 0.012),
                (0.030, 0.055),
                (0.0, 0.060),
            ],
            12,
            [x, y + 0.150, z],
            Coat::Tin,
        ),
        ring(0.080, y + 0.075),
        limb(
            &[
                [x, y + 0.195, z, 0.010],
                [x + 0.012, y + 0.300, z, 0.010],
                [x, EAVE + 0.055, z + 0.085, 0.010],
            ],
            [5, 2],
            Coat::Iron,
        ),
    ]
}

/// The nesting box on the front left leg, and who has moved in.
fn nesting_box() -> Vec<Generator> {
    let y = 1.36;
    let at = [-leg(y), y, -leg(y) - 0.145];
    let mut parts = bind(vec![
        slab([0.150, 0.200, 0.130], [0.0; 3], Coat::Plain(Wood::New)),
        slab(
            [0.060, 0.300, 0.022],
            [0.0, -0.010, 0.073],
            Coat::Plain(Wood::Oak),
        ),
        strut(
            [0.0, -0.045, -0.050],
            [0.0, -0.045, -0.125],
            0.010,
            5,
            Coat::Plain(Wood::Oak).into(),
        ),
    ]);
    for side in [-1.0_f32, 1.0] {
        parts.push(tipped(
            slab(
                [0.128, 0.017, 0.185],
                [side * 0.052, 0.128, -0.008],
                Coat::Paint([0.270, 0.520, 0.490]),
            ),
            quat_z(-side * 0.62),
        ));
    }
    parts.push(disc(0.024, 0.012, 12, [0.0, 0.020, -0.066], Coat::Dark));
    let tit = Bird {
        back: [0.095, 0.205, 0.330],
        breast: [0.80, 0.60, 0.11],
        bow: 0.0,
    };
    parts.extend(life::bird([0.0, -0.036, -0.108], 0.95, 0.125, tit));
    carried(parts, at, id_quat(), 1.0)
}

fn build_tree() -> Generator {
    // A flat stone under the ladder's foot: the piece's own foot.
    let mut parts = vec![firm(cut_round(
        &[
            (0.0, -0.26),
            (0.235, -0.26),
            (0.250, 0.010),
            (0.225, 0.030),
            (0.0, 0.030),
        ],
        9,
        [LADDER_X, 0.0, -1.41],
        Coat::DarkStone,
    ))];
    parts.extend(frame());
    parts.extend(deck());
    parts.extend(rails());
    parts.extend(roof());
    parts.extend(ladder());
    parts.extend(lamp());
    parts.extend(nesting_box());
    // A stool up there, and what is left of supper on it.
    parts.push(drum(
        0.130,
        0.300,
        9,
        [0.26, DECK + 0.15, 0.28],
        Coat::Plain(Wood::Grey),
    ));
    parts.push(cushion(
        [0.115, 0.026, 0.110],
        [0.5, 0.8],
        [5, 12],
        [0.26, DECK + 0.317, 0.28],
        Coat::Washed(Dye::Indigo),
    ));
    parts.push(tipped(
        hoop(
            [0.115, 0.016],
            [5, 14],
            [0.690, DECK + 0.42, -0.20],
            Coat::Rope,
        ),
        quat_mul(quat_y(std::f32::consts::FRAC_PI_2), upright()),
    ));
    let root = parts.remove(0);
    // Under the back right leg.
    held(root, [0.30, 0.30], [leg(0.0), leg(0.0)], parts)
}
