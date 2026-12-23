//! Carousel - a resort ride (#1941), one of the three showpieces of a part's
//! slide (#1940), redrawn with its set (#972): six painted horses and two
//! hippocamps ride twisted brass poles up and down while the whole top turns.
//!
//! The top is the season's cake: gores of shell pink and white under a tiled
//! cupola, rounding boards with a shell or a mirror in each, bulbs along
//! their edge, a drum of mirrors in the middle, and two chariots, each half
//! a scallop, for those who would rather sit.
//!
//! A static round base stands on its footing - a step and a deck - and
//! carries the ride's only solid parts. Everything above it turns about +Y on
//! the rotor, the turning platform, at a real carousel's pace
//! ([`ROTOR_DEG_S`]). Each horse is its own slide: its body, the root of the
//! horse, swings [`RISE`] metres either side of its rest along +Y once every
//! [`RISE_PERIOD`] seconds, and the horse at bearing `45k` degrees starts
//! `45k` degrees into its swing, so they rise one after another round the
//! ring. The pole passes through the saddle, as on a real carousel, and stays
//! where it is while the horse rides it.
//!
//! Every client turns and slides the parts for itself (`pds::spin`,
//! `pds::slide`), so nothing that turns has a collider. A still floor hidden
//! inside the turning platform ([`FLOOR_TOP`]) carries a visitor who steps
//! on at the height of the platform they see. Four of the twelve globes are
//! lights, short ones, and turn with the canopy.

use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, PI, TAU};

use crate::catalogue::items::fx::light::{Lamp, lit};
use crate::catalogue::items::steampunk::wrought::arc;
use crate::catalogue::items::util::{
    boss, cut_round, firm, footing_disc, id_quat, limb, nest, plus, quat_mul, quat_x, quat_y,
    quat_z, steady, tight, turning,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::{Fp, Fp3, Generator, SlideTerm};
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::RESORT_BAND;
use super::beach::pennant;
use super::coats::{CORAL, Coat, Hue, LEMON, TURQUOISE, WHITE};
use super::domes::{Swell, dome, fringe, ring};
use super::icing::{Head, Icing, bound, head_line, knob, scallops, shaft, shell, starfish, waves};

/// The step's radius and top, the deck's radius and top (m).
const STEP_R: f32 = 4.95;
const STEP_TOP: f32 = 0.22;
const DECK_R: f32 = 4.6;
const DECK_TOP: f32 = 0.45;
/// The turning platform's radius, its underside (sunk into the deck) and
/// its top.
const PLATFORM_R: f32 = 4.4;
const PLATFORM_BOTTOM: f32 = 0.43;
pub(super) const PLATFORM_TOP: f32 = 0.58;
/// A still, solid floor hidden inside the turning platform, a little
/// narrower and its top 5 mm under the platform's. The platform turns, so it
/// has no collider (#1940): without this floor a visitor stepping on would
/// sink through the floor they see to the deck's top, 13 cm lower.
const FLOOR_R: f32 = PLATFORM_R - 0.05;
const FLOOR_TOP: f32 = PLATFORM_TOP - 0.005;
/// The canopy's ceiling: the underside the poles meet.
pub(super) const CEILING_Y: f32 = 3.86;
/// The rounding boards: how near the middle of one is, how many go round,
/// their foot and their head.
const BOARDS_R: f32 = 4.60;
const BOARDS: usize = 16;
const BOARDS_Y: [f32; 2] = [3.56, 4.16];
/// The roof's eave radius and height, and its rise to the cupola.
const ROOF_R: f32 = 4.72;
const ROOF_EAVE: f32 = 4.10;
const ROOF_RISE: f32 = 1.75;
/// The drum of mirrors in the middle.
const DRUM_R: f32 = 0.92;
/// The radius the poles and horses stand at.
const RING_R: f32 = 3.5;
/// How many horses ride the ring.
pub(super) const HORSES: usize = 8;
/// A horse's body centre at rest, over the ground (m).
pub(super) const HORSE_REST_Y: f32 = 1.65;
/// How far a horse rides either side of its rest (m), and how long one
/// rise and fall takes (s).
pub(super) const RISE: f32 = 0.3;
pub(super) const RISE_PERIOD: f32 = 3.0;
/// How fast the top turns (degrees a second): a turn every fifteen seconds,
/// four turns a minute, as a boardwalk carousel runs.
pub(super) const ROTOR_DEG_S: f32 = 24.0;
/// How many globes hang under the ceiling, and every how many of them is a
/// light.
const BULBS: usize = 12;
const LIGHT_EVERY: usize = 3;
/// Spacing circle round the ride: the step's rim with room to walk round it.
pub(super) const CLEARANCE: f32 = 5.2;

/// How each of the eight is painted, round the ring.
struct Steed {
    skin: Hue,
    mane: Coat,
    cloth: Hue,
    trim: Coat,
    /// Whether it is a hippocamp: half a horse, half a fish.
    sea: bool,
}

const fn steed(skin: Hue, mane: Coat, cloth: Hue, trim: Coat, sea: bool) -> Steed {
    Steed {
        skin,
        mane,
        cloth,
        trim,
        sea,
    }
}

const STABLE: [Steed; HORSES] = [
    steed(Hue::White, Coat::Gold, Hue::Coral, TURQUOISE, false),
    steed(Hue::Sky, WHITE, Hue::Rose, LEMON, false),
    steed(Hue::White, TURQUOISE, Hue::Lemon, CORAL, true),
    steed(Hue::Shell, WHITE, Hue::Turquoise, LEMON, false),
    steed(Hue::White, Coat::Gold, Hue::Turquoise, CORAL, false),
    steed(Hue::Lemon, WHITE, Hue::Coral, TURQUOISE, false),
    steed(Hue::Shell, CORAL, Hue::Sky, LEMON, true),
    steed(Hue::Pistachio, WHITE, Hue::Rose, LEMON, false),
];

pub struct Carousel;

impl CatalogueEntry for Carousel {
    fn slug(&self) -> &'static str {
        "carousel"
    }
    fn name(&self) -> &'static str {
        "Carousel"
    }
    fn description(&self) -> &'static str {
        "Painted horses and hippocamps rise and fall on brass poles under a pink and white \
         canopy that turns, ringed with warm bulbs."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::CoastalResort]
    }
    fn prosperity_band(&self) -> ProsperityBand {
        RESORT_BAND
    }
    /// Placed from the Catalogue alone (#1940): a showpiece of motion, it
    /// changes no seeded world.
    fn seeds_worlds(&self) -> bool {
        false
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: CLEARANCE,
            min_spawn_dist: 20.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// A steed in its own frame, its body's centre at the origin and its nose
/// along +X. Its body is its root, which carries its slide.
fn horse(of: &Steed, phase_deg: f32) -> Generator {
    let skin = Coat::Paint(of.skin);
    // From the croup over the barrel and the chest up an arched neck.
    let front = [
        [0.02, -0.005, 0.0, 0.168],
        [0.20, -0.010, 0.0, 0.182],
        [0.35, 0.035, 0.0, 0.172],
        [0.455, 0.160, 0.0, 0.132],
        [0.505, 0.300, 0.0, 0.104],
        [0.530, 0.430, 0.0, 0.086],
        [0.570, 0.540, 0.0, 0.076],
        [0.620, 0.580, 0.0, 0.058],
    ];
    let croup = [
        [-0.545, 0.010, 0.0, 0.070],
        [-0.490, 0.045, 0.0, 0.140],
        [-0.360, 0.055, 0.0, 0.180],
        [-0.180, 0.025, 0.0, 0.170],
    ];
    let mut line = if of.sea { vec![] } else { croup.to_vec() };
    line.extend(front);
    let mut body = limb(&line, [12, 3], skin);
    body.slide = Some(crate::pds::Slide::along(
        [0.0, 1.0, 0.0],
        SlideTerm::Swing {
            amplitude: Fp(RISE),
            period: Fp(RISE_PERIOD),
            phase: Fp(phase_deg),
        },
    ));
    // The head, tucked in.
    let mut parts = vec![limb(
        &[
            [0.560, 0.570, 0.0, 0.052],
            [0.630, 0.560, 0.0, 0.076],
            [0.705, 0.490, 0.0, 0.064],
            [0.765, 0.410, 0.0, 0.047],
            [0.805, 0.350, 0.0, 0.049],
            [0.822, 0.322, 0.0, 0.032],
        ],
        [10, 3],
        skin,
    )];
    // Forelegs: one pawing the air, one flung forward.
    let fore = [
        [
            [0.30, -0.02, 0.095, 0.095],
            [0.41, -0.170, 0.105, 0.066],
            [0.595, -0.210, 0.105, 0.045],
            [0.560, -0.390, 0.105, 0.031],
            [0.605, -0.470, 0.105, 0.036],
        ],
        [
            [0.30, -0.02, -0.095, 0.095],
            [0.42, -0.200, -0.105, 0.064],
            [0.555, -0.330, -0.105, 0.044],
            [0.700, -0.420, -0.105, 0.031],
            [0.760, -0.450, -0.105, 0.036],
        ],
    ];
    let hind = [
        [
            [-0.38, 0.00, 0.080, 0.140],
            [-0.355, -0.170, 0.105, 0.094],
            [-0.560, -0.270, 0.105, 0.050],
            [-0.660, -0.430, 0.105, 0.033],
            [-0.725, -0.485, 0.105, 0.037],
        ],
        [
            [-0.38, 0.00, -0.080, 0.140],
            [-0.300, -0.190, -0.105, 0.092],
            [-0.480, -0.330, -0.105, 0.049],
            [-0.515, -0.480, -0.105, 0.033],
            [-0.570, -0.535, -0.105, 0.037],
        ],
    ];
    let legs = if of.sea {
        fore.to_vec()
    } else {
        [fore, hind].concat()
    };
    for leg in &legs {
        parts.push(limb(leg, [8, 3], skin));
    }
    if of.sea {
        parts.push(limb(
            &[
                [0.10, -0.005, 0.0, 0.176],
                [-0.10, -0.010, 0.0, 0.176],
                [-0.32, -0.055, 0.0, 0.150],
                [-0.52, -0.170, 0.0, 0.112],
                [-0.68, -0.265, 0.0, 0.082],
                [-0.84, -0.235, 0.0, 0.060],
                [-0.905, -0.085, 0.0, 0.044],
                [-0.850, 0.050, 0.0, 0.032],
            ],
            [12, 3],
            Coat::Scales(Hue::Turquoise),
        ));
    }
    parts.push(tight(finery(of, &legs).here()));
    nest(body, parts)
}

/// Mane, tail, saddle, bridle, plume and hooves in one drawing.
fn finery(of: &Steed, legs: &[[[f32; 4]; 5]]) -> Icing {
    let skin = Coat::Paint(of.skin);
    let cloth = Coat::Paint(of.cloth);
    let gold = Coat::Gold;
    let mut w = Icing::new();
    // The mane: locks that fall to one side of the crest and blow back.
    for i in 0..6 {
        let t = i as f32 / 5.0;
        let at = [
            0.505 - 0.125 * (1.0 - t).powi(2) + 0.035 * t,
            0.185 + 0.44 * t,
            0.0,
        ];
        let long = 0.25 - 0.05 * t;
        w.stump(
            of.mane,
            [0.115, long, 0.075],
            plus(at, [-0.090, -0.035, 0.030]),
            quat_mul(quat_z(-0.75 + 0.45 * t), quat_x(PI)),
            0.55,
        );
        w.stump(
            of.mane,
            [0.09, 0.8 * long, 0.060],
            plus(at, [-0.065, -0.055, -0.035]),
            quat_mul(quat_z(-0.55 + 0.45 * t), quat_x(PI)),
            0.55,
        );
    }
    // The forelock and the ears.
    w.stump(
        of.mane,
        [0.06, 0.13, 0.06],
        [0.665, 0.590, 0.0],
        quat_z(-2.2),
        0.6,
    );
    for e in [-1.0, 1.0] {
        w.stump(
            skin,
            [0.040, 0.110, 0.030],
            [0.575, 0.665, e * 0.042],
            quat_mul(quat_z(0.10), quat_x(e * 0.18)),
            0.75,
        );
        w.block_turned(
            WHITE,
            [0.034, 0.024, 0.012],
            [0.672, 0.560, e * 0.069],
            quat_z(-0.7),
        );
        w.block_turned(
            Coat::Iron,
            [0.022, 0.024, 0.014],
            [0.676, 0.557, e * 0.071],
            quat_z(-0.7),
        );
        w.block(
            Coat::Paint(Hue::Rose),
            [0.020, 0.014, 0.012],
            [0.814, 0.340, e * 0.042],
        );
    }
    if of.sea {
        // A fluke at the tail's end, a fin along the back, fins at the knees.
        w.set(
            &shell(0.21, 5, [TURQUOISE, of.trim], of.trim),
            [-0.855, 0.030, 0.0],
            quat_z(-0.55),
        );
        for i in 0..4 {
            let t = i as f32 / 3.0;
            w.stump(
                of.trim,
                [0.10, 0.13 - 0.02 * i as f32, 0.022],
                [-0.30 - 0.36 * t, 0.115 - 0.27 * t, 0.0],
                quat_z(0.65),
                0.7,
            );
        }
    } else {
        // The tail streams.
        for (i, (at, turn)) in [
            ([-0.595, 0.055, 0.0], 1.15),
            ([-0.735, 0.035, 0.0], 1.65),
            ([-0.860, -0.045, 0.0], 2.25),
        ]
        .into_iter()
        .enumerate()
        {
            let wide = [0.10, 0.125, 0.105][i];
            w.stump(
                of.mane,
                [wide, 0.20, [0.070, 0.078, 0.064][i]],
                at,
                quat_z(turn),
                [0.0, 0.0, 0.8][i],
            );
        }
    }
    // Hooves.
    for leg in legs {
        let [x, y, z, _] = leg[4];
        let [px, py, _, _] = leg[3];
        let lean = (x - px).atan2(-(y - py));
        w.stump(gold, [0.090, 0.075, 0.080], [x, y, z], quat_z(lean), 0.25);
    }
    // The cloth over its back, tongues at its hem, a gilt braid.
    let around = quat_y(FRAC_PI_2);
    let over = |w: &mut Icing, coat: Coat, r: f32, span: f32, thick: f32, deep: f32, x: f32| {
        let mut one = Icing::new();
        one.strap(
            coat,
            &arc([0.0; 2], r, [FRAC_PI_2 - span, FRAC_PI_2 + span], 7),
            [thick; 2],
            deep,
            0.0,
        );
        w.set(&one, [x, -0.004, 0.0], around);
    };
    over(&mut w, cloth, 0.190, 1.45, 0.014, 0.40, 0.02);
    over(&mut w, gold, 0.195, 1.44, 0.014, 0.030, 0.209);
    over(&mut w, gold, 0.195, 1.44, 0.014, 0.030, -0.172);
    over(&mut w, of.trim, 0.186, PI * 0.96, 0.012, 0.050, 0.08);
    for (e, yaw) in [(-1.0, 0.0), (1.0, PI)] {
        w.set(
            &scallops(0.40, 0.085, 5, [of.trim, WHITE]),
            [0.02, 0.028, e * 0.200],
            quat_y(yaw),
        );
        // A gilt star on either flank.
        w.set(
            &starfish(0.075, gold),
            [0.02, 0.095, e * 0.196],
            quat_y(yaw),
        );
        // The rein.
        w.bar(
            of.trim,
            [0.775, 0.375, e * 0.052],
            [0.44, 0.330, e * 0.115],
            0.012,
        );
        w.bar(
            of.trim,
            [0.44, 0.330, e * 0.115],
            [0.150, 0.250, e * 0.030],
            0.012,
        );
        // Straps along the cheek.
        w.bar(
            of.trim,
            [0.775, 0.390, e * 0.053],
            [0.612, 0.605, e * 0.070],
            0.013,
        );
    }
    w.stump(
        of.trim,
        [0.26, 0.055, 0.21],
        [0.01, 0.205, 0.0],
        id_quat(),
        0.2,
    );
    w.stump(
        gold,
        [0.045, 0.120, 0.20],
        [-0.125, 0.245, 0.0],
        quat_z(0.30),
        0.35,
    );
    w.stump(
        gold,
        [0.040, 0.100, 0.12],
        [0.140, 0.240, 0.0],
        quat_z(-0.25),
        0.4,
    );
    // Noseband and browband.
    for (r, at, lean) in [
        (0.062, [0.768, 0.405, 0.0], -0.90),
        (0.086, [0.632, 0.560, 0.0], -0.55),
    ] {
        w.set(&shaft(of.trim, r, 0.022, 0.0), at, quat_z(lean - FRAC_PI_2));
    }
    // A garland of roses across the chest.
    for i in 0..7 {
        let a = PI * (i as f32 / 6.0 - 0.5);
        let at = [
            0.505 - 0.10 * (a.sin()).powi(2),
            0.075 - 0.075 * a.cos() + 0.06,
            0.185 * a.sin(),
        ];
        let rose = [CORAL, Coat::Paint(Hue::Rose), LEMON][i % 3];
        w.set(&knob(rose, 0.040), at, quat_y(a));
    }
    // The plume.
    for (i, lean) in [0.55, 0.15, -0.20].into_iter().enumerate() {
        let coat = [cloth, WHITE, of.trim][i];
        let long = 0.22;
        let mut feather = Icing::new();
        feather.sheet(
            coat,
            &[
                [0.0, 0.0],
                [0.040, 0.35 * long],
                [0.052, 0.70 * long],
                [0.020, long],
                [-0.035, 0.92 * long],
                [-0.032, 0.45 * long],
            ],
            0.0,
        );
        for turn in [0.0, FRAC_PI_2] {
            // One before the other where they cross.
            let by = 0.004 * i as f32;
            w.set(
                &feather,
                [0.605 + by, 0.630, by],
                quat_mul(quat_z(lean), quat_y(turn)),
            );
        }
    }
    w
}

/// The bearing of horse `k` round the ring, and how far into its swing it
/// starts (both radians): the same, so they rise one after another.
pub(super) fn bearing(k: usize) -> f32 {
    k as f32 * 2.0 * PI / HORSES as f32
}

/// The canopy from its ceiling to its spike.
fn canopy() -> Vec<Generator> {
    let mut parts = vec![cut_round(
        &[(0.0, 0.0), (4.56, 0.0), (4.56, 0.10), (0.0, 0.14)],
        32,
        [0.0, CEILING_Y, 0.0],
        WHITE,
    )];
    // Gores by turns in shell pink and white, swept like a tent.
    const GORES: usize = 24;
    let half = (PI / GORES as f32).tan() * 1.002;
    let sweep = [
        [0.62, ROOF_RISE],
        [1.15, 1.26],
        [2.10, 0.74],
        [3.35, 0.29],
        [ROOF_R, 0.0],
    ];
    let run = sweep.map(|[x, y]| [x, y, x * half]);
    let mut pair = Icing::new();
    for (i, coat) in [Coat::Paint(Hue::Shell), WHITE].into_iter().enumerate() {
        let mut gore = Icing::new();
        gore.petal(coat, &run);
        pair.set(&gore, [0.0; 3], quat_y(TAU * i as f32 / GORES as f32));
    }
    // A gilt rib over every other seam.
    let mut rib = Icing::new();
    for seam in sweep.windows(2) {
        let [[x0, y0], [x1, y1]] = [seam[0], seam[1]];
        rib.bar(
            Coat::Gold,
            [x0, y0 + 0.012, 0.0],
            [x1, y1 + 0.012, 0.0],
            0.040,
        );
    }
    pair.set(&rib, [0.0; 3], quat_y(TAU * 0.5 / GORES as f32));
    let mut roof = Icing::new();
    roof.round(&pair, GORES / 2, 0.0);
    parts.push(roof.part([0.0, ROOF_EAVE, 0.0], id_quat()));
    // The cupola.
    let top = ROOF_EAVE + ROOF_RISE;
    parts.push(cut_round(
        &[(0.0, 0.0), (0.60, 0.0), (0.60, 0.55), (0.0, 0.55)],
        24,
        [0.0, top - 0.05, 0.0],
        WHITE,
    ));
    let mut mirrors = Icing::new();
    let mut one = Icing::new();
    let mut pane = head_line(Head::Round, 0.26, 0.18, 0.0);
    pane.push([-0.13, 0.0]);
    pane.push([0.13, 0.0]);
    one.sheet(Coat::Bulb, &pane, 0.0);
    let mut frame = head_line(Head::Round, 0.26, 0.18, 0.014);
    frame.insert(0, [0.144, 0.0]);
    frame.push([-0.144, 0.0]);
    one.strap(Coat::Gold, &frame, [0.034; 2], 0.05, 0.0);
    let mut set = Icing::new();
    set.set(&one, [0.0, 0.06, -0.612], id_quat());
    mirrors.round(&set, 8, 0.0);
    parts.push(mirrors.part([0.0, top, 0.0], id_quat()));
    parts.push(ring([0.0, top + 0.46, 0.0], 0.60, [0.17, 0.16], 24));
    parts.push(fringe(
        [0.0, top + 0.50, 0.0],
        0.755,
        0.15,
        24,
        [CORAL, WHITE],
    ));
    parts.extend(dome(
        [0.0, top + 0.60, 0.0],
        [0.62, 0.92],
        Swell::Onion,
        24,
        8,
        Hue::Turquoise,
    ));
    parts
}

/// The rounding boards: a shell or a mirror in each, bulbs along its foot.
fn boards() -> Generator {
    let [foot, head] = BOARDS_Y;
    let [high, mid] = [head - foot, (foot + head) / 2.0];
    let wide = 2.0 * BOARDS_R * (PI / BOARDS as f32).tan();
    let board = |mirror: bool| {
        let mut w = Icing::new();
        w.block(WHITE, [wide * 1.004, high, 0.060], [0.0, mid, 0.0]);
        let hue = [Hue::Shell, Hue::Turquoise][mirror as usize];
        w.block(
            Coat::Paint(hue),
            [wide - 0.34, high - 0.22, 0.02],
            [0.0, mid + 0.01, -0.030],
        );
        for y in [foot + 0.030, head - 0.030] {
            w.block(Coat::Gold, [wide, 0.055, 0.03], [0.0, y, -0.034]);
        }
        // Its crest stands over the eaves.
        let mut crest = head_line(Head::Foils(5), 1.0, 0.0, 0.0);
        crest.push([-0.5, -0.05]);
        crest.push([0.5, -0.05]);
        let mut crested = Icing::new();
        for z in [-0.028, 0.024] {
            crested.sheet(WHITE, &crest, z);
        }
        crested.strap(
            Coat::Gold,
            &head_line(Head::Foils(5), 1.0, 0.0, 0.010),
            [0.034; 2],
            0.075,
            0.0,
        );
        crested.set(
            &shell(
                0.34,
                7,
                [Coat::Paint([Hue::Rose, Hue::Lemon][mirror as usize]), WHITE],
                Coat::Gold,
            ),
            [0.0, 0.06, -0.045],
            id_quat(),
        );
        w.set(&crested, [0.0, head, 0.0], id_quat());
        let mut lifted = Icing::new();
        if mirror {
            lifted.block_turned(Coat::Gold, [0.40, 0.40, 0.020], [0.0; 3], quat_z(FRAC_PI_4));
            lifted.block_turned(
                Coat::Mirror,
                [0.33, 0.33, 0.030],
                [0.0; 3],
                quat_z(FRAC_PI_4),
            );
            for e in [-1.0, 1.0] {
                lifted.block_turned(
                    Coat::Gold,
                    [0.17, 0.17, 0.02],
                    [e * 0.42, 0.0, 0.0],
                    quat_z(FRAC_PI_4),
                );
            }
        } else {
            lifted.set(
                &waves(WHITE, wide - 0.38, high - 0.30, 5),
                [0.0, 0.0, -0.006],
                id_quat(),
            );
        }
        w.set(&lifted, [0.0, mid + 0.01, -0.040], id_quat());
        for i in 0..6 {
            let x = (i as f32 - 2.5) * wide / 6.0;
            w.set(
                &knob(Coat::Bulb, 0.044),
                [x, foot + 0.030, -0.075],
                id_quat(),
            );
        }
        w.set(
            &scallops(wide, 0.17, 6, [Coat::Paint(hue), WHITE]),
            [0.0, foot + 0.01, -0.012],
            id_quat(),
        );
        w
    };
    let mut pair = Icing::new();
    for i in 0..2 {
        let turn = quat_y(TAU * i as f32 / BOARDS as f32);
        let mut one = Icing::new();
        one.set(&board(i == 1), [0.0, 0.0, -BOARDS_R], id_quat());
        pair.set(&one, [0.0; 3], turn);
    }
    let mut all = Icing::new();
    all.round(&pair, BOARDS / 2, 0.0);
    all.here()
}

/// The drum in the middle, all mirrors, and the ribs of the ceiling.
fn drum() -> Vec<Generator> {
    const SIDES: usize = 8;
    let foot = PLATFORM_TOP - 0.01;
    let high = CEILING_Y + 0.03 - foot;
    let near = DRUM_R * (PI / SIDES as f32).cos();
    let wide = 2.0 * DRUM_R * (PI / SIDES as f32).sin();
    let mut core = cut_round(
        &[(0.0, 0.0), (DRUM_R, 0.0), (DRUM_R, high), (0.0, high)],
        SIDES as u32,
        [0.0, foot, 0.0],
        Coat::Paint(Hue::Shell),
    );
    core.transform.rotation = quat_y(PI / SIDES as f32);
    let mut side = Icing::new();
    let face = -near - 0.012;
    side.block(WHITE, [wide, 0.34, 0.06], [0.0, 0.17, face]);
    side.set(
        &waves(TURQUOISE, wide - 0.04, 0.22, 3),
        [0.0, 0.18, face - 0.038],
        id_quat(),
    );
    let mut glass = head_line(Head::Foils(3), 0.44, 1.75, 0.0);
    glass.push([-0.22, 0.52]);
    glass.push([0.22, 0.52]);
    side.sheet(Coat::Mirror, &glass, face - 0.004);
    let mut frame = head_line(Head::Foils(3), 0.44, 1.75, 0.018);
    frame.insert(0, [0.238, 0.50]);
    frame.push([-0.238, 0.50]);
    side.strap(Coat::Gold, &frame, [0.045; 2], 0.06, face);
    side.block(Coat::Gold, [0.54, 0.055, 0.09], [0.0, 0.50, face]);
    side.set(
        &shell(0.20, 7, [CORAL, WHITE], Coat::Gold),
        [0.0, 2.24, face - 0.02],
        id_quat(),
    );
    side.block(WHITE, [wide, 0.24, 0.09], [0.0, 2.80, face]);
    side.set(
        &scallops(wide, 0.13, 4, [WHITE; 2]),
        [0.0, 2.70, face - 0.054],
        id_quat(),
    );
    let mut post = Icing::new();
    post.set(
        &shaft(WHITE, 0.050, high, 0.0),
        [0.0, 0.0, -DRUM_R],
        id_quat(),
    );
    // A rib of the ceiling from every corner, bulbs along it.
    post.block(
        Coat::Gold,
        [0.075, 0.06, 3.55],
        [0.0, high - 0.055, -DRUM_R - 1.80],
    );
    for i in 0..5 {
        let z = -DRUM_R - 0.62 - 0.62 * i as f32;
        post.set(&knob(Coat::Bulb, 0.036), [0.0, high - 0.11, z], id_quat());
    }
    let mut all = Icing::new();
    all.round(&side, SIDES, 0.0);
    all.round(&post, SIDES, PI / SIDES as f32);
    vec![core, all.part([0.0, foot, 0.0], id_quat())]
}

/// Half a scallop to sit in, drawn round the origin, looking along +X.
fn chariot(coats: [Coat; 2]) -> Icing {
    let mut w = Icing::new();
    let look = quat_y(-FRAC_PI_2);
    w.set(
        &shell(0.86, 11, coats, Coat::Gold),
        [-0.34, 0.20, 0.0],
        quat_mul(look, quat_x(0.30)),
    );
    w.block(coats[0], [0.52, 0.30, 0.86], [-0.05, 0.25, 0.0]);
    w.stump(
        CORAL,
        [0.50, 0.10, 0.84],
        [-0.05, 0.44, 0.0],
        id_quat(),
        0.12,
    );
    w.block(WHITE, [1.05, 0.10, 0.92], [0.12, 0.06, 0.0]);
    // Its prow curls over like a wave.
    let curl = [
        [0.10, 0.10],
        [0.45, 0.12],
        [0.62, 0.32],
        [0.60, 0.56],
        [0.44, 0.64],
        [0.34, 0.54],
        [0.42, 0.46],
    ];
    for e in [-1.0, 1.0] {
        let mut side = Icing::new();
        side.strap(Coat::Gold, &curl, [0.10, 0.045], 0.05, 0.0);
        side.sheet(
            coats[1],
            &[
                [-0.30, 0.08],
                [0.46, 0.10],
                [0.56, 0.34],
                [0.20, 0.44],
                [-0.30, 0.52],
            ],
            0.0,
        );
        w.set(&side, [0.0, 0.0, e * 0.44], id_quat());
    }
    w
}

fn build_tree() -> Generator {
    // ---- what turns: the platform carries everything above the deck.
    let platform = cut_round(
        &[
            (0.0, 0.0),
            (PLATFORM_R, 0.0),
            (PLATFORM_R, PLATFORM_TOP - PLATFORM_BOTTOM),
            (0.0, PLATFORM_TOP - PLATFORM_BOTTOM),
        ],
        32,
        [0.0, PLATFORM_BOTTOM, 0.0],
        Coat::Lying(Hue::Deck, 0.16),
    );
    let mut top = canopy();
    top.push(boards());
    top.extend(drum());
    // The poles, twisted brass, sunk a centimetre into the platform and two
    // into the ceiling.
    let mut pole = Icing::new();
    let bottom = PLATFORM_TOP - 0.01;
    let high = CEILING_Y + 0.02 - bottom;
    let mut one = Icing::new();
    let turns = 14;
    for i in 0..turns {
        let step = high / turns as f32;
        one.block_turned(
            Coat::Brass,
            [0.052, step + 0.002, 0.052],
            [0.0, step * (i as f32 + 0.5), 0.0],
            quat_y(0.35 * i as f32),
        );
    }
    one.set(&knob(Coat::Gold, 0.060), [0.0, 0.05, 0.0], id_quat());
    one.set(&knob(Coat::Gold, 0.055), [0.0, high - 0.06, 0.0], id_quat());
    pole.set(&one, [0.0, 0.0, -RING_R], id_quat());
    let mut poles = Icing::new();
    poles.round(&pole, HORSES, 0.0);
    top.push(poles.part([0.0, bottom, 0.0], id_quat()));
    for (k, coats) in [
        [WHITE, Coat::Paint(Hue::Shell)],
        [Coat::Paint(Hue::Aqua), WHITE],
    ]
    .into_iter()
    .enumerate()
    {
        let a = FRAC_PI_2 * (2.0 * k as f32 + 0.75);
        let at = [2.0 * a.sin(), PLATFORM_TOP - 0.005, 2.0 * a.cos()];
        top.push(chariot(coats).part(at, quat_y(a)));
    }
    // The globes under the ceiling, every third a short light: enough to
    // warm the horses passing under it, and few enough for the browser.
    let mut sockets = Icing::new();
    let mut socket = Icing::new();
    socket.stump(
        Coat::Gold,
        [0.13, 0.07, 0.13],
        [0.0, CEILING_Y - 0.03, -4.12],
        quat_x(PI),
        0.4,
    );
    sockets.round(&socket, BULBS, PI / BULBS as f32);
    top.push(sockets.here());
    for k in 0..BULBS {
        let a = (k as f32 + 0.5) * 2.0 * PI / BULBS as f32;
        let at = [4.12 * a.sin(), CEILING_Y - 0.13, 4.12 * a.cos()];
        top.push(if k.is_multiple_of(LIGHT_EVERY) {
            let globe = boss([0.085; 3], [6, 10], at, Coat::Globe);
            lit(globe, Lamp::Bulb { over: 2.0 })
        } else {
            knob(Coat::Globe, 0.090).part(at, id_quat())
        });
    }
    // Pennants on the crests stream behind the turn.
    let mut flags = Icing::new();
    let mut staff = Icing::new();
    staff.bar(
        Coat::Gold,
        [0.0, 4.55, -BOARDS_R],
        [0.0, 5.18, -BOARDS_R],
        0.022,
    );
    staff.set(
        &pennant(CORAL, 0.20, 0.42),
        [0.0, 5.06, -BOARDS_R],
        quat_z(-FRAC_PI_2),
    );
    flags.round(&staff, 8, 0.0);
    top.push(flags.here());
    let mut top = bound(top);
    for (k, of) in STABLE.iter().enumerate() {
        let a = bearing(k);
        // Nose along +X turned by `a` about +Y points along (cos a, 0,
        // -sin a): the way a turn about +Y carries a horse standing at
        // (sin a, 0, cos a) round the ring.
        let mut rider = horse(of, a.to_degrees().round());
        rider.transform.translation = Fp3([RING_R * a.sin(), HORSE_REST_Y, RING_R * a.cos()]);
        rider.transform.rotation = quat_y(a);
        top.push(rider);
    }
    let rotor = turning(platform, [0.0, 1.0, 0.0], steady(ROTOR_DEG_S), top);

    // ---- what stands: the footing, the step and the deck the rotor turns
    // on, the only parts with colliders.
    let round = |r: f32, foot: f32, top: f32, coat: Coat| {
        firm(cut_round(
            &[(0.0, 0.0), (r, 0.0), (r, top - foot), (0.0, top - foot)],
            32,
            [0.0, foot, 0.0],
            coat,
        ))
    };
    let mut edges = Icing::new();
    let mut edge = Icing::new();
    let n = 32.0;
    let wide = |r: f32| 2.0 * r * (PI / n).tan();
    let y = (STEP_TOP + DECK_TOP) / 2.0;
    edge.set(
        &waves(WHITE, wide(DECK_R), 0.17, 3),
        [0.0, y, -DECK_R - 0.008],
        id_quat(),
    );
    edge.block(
        Coat::Gold,
        [wide(DECK_R), 0.030, 0.05],
        [0.0, DECK_TOP - 0.006, -DECK_R + 0.005],
    );
    edges.round(&edge, 32, PI / n);
    nest(
        round(STEP_R, -0.05, STEP_TOP, Coat::Stucco(Hue::White)),
        vec![
            footing_disc(STEP_R, CLEARANCE),
            round(DECK_R, STEP_TOP - 0.02, DECK_TOP, TURQUOISE),
            tight(edges.here()),
            // The floor visitors stand on, still and hidden inside the
            // platform that turns over it; its foot a centimetre into the
            // deck, so no face of it lies on the deck's.
            round(FLOOR_R, DECK_TOP - 0.01, FLOOR_TOP, TURQUOISE),
            rotor,
        ],
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalogue::items::measure::Bounds;
    use crate::catalogue::items::util::{motion_reach, placed, placed_at};
    use crate::pds::{SpinTerm, sanitize_generator};

    fn built() -> Generator {
        Carousel.build("")
    }

    /// The tree as a peer draws it: sanitised and through the wire.
    fn on_the_wire() -> Generator {
        let mut tree = built();
        sanitize_generator(&mut tree);
        serde_json::from_str(&serde_json::to_string(&tree).expect("writes")).expect("reads")
    }

    /// Each horse: its node path, its slide's phase (degrees) and its
    /// bearing round the rotor (degrees, from its place on the ring).
    fn horses(tree: &Generator) -> Vec<(Vec<usize>, f32, f32)> {
        placed(tree)
            .into_iter()
            .filter_map(|p| {
                let slide = p.node.slide.as_ref()?;
                let SlideTerm::Swing { phase, .. } = slide.terms[0] else {
                    panic!("a horse rides a swing");
                };
                let at = p.world.translation;
                let bearing = at.x.atan2(at.z).to_degrees().rem_euclid(360.0);
                Some((p.path, phase.0, bearing))
            })
            .collect()
    }

    /// The drawn bounds of everything under `path` at `now`.
    fn bounds_under(tree: &Generator, path: &[usize], now: f64, calm: f32) -> Bounds {
        placed_at(tree, now, calm)
            .into_iter()
            .filter(|p| p.path.starts_with(path))
            .filter_map(|p| p.drawn)
            .reduce(|a, b| Bounds {
                min: a.min.min(b.min),
                max: a.max.max(b.max),
            })
            .expect("a horse draws")
    }

    /// The floor a visitor stands on is the one they see: the turning
    /// platform has no collider, so a still, solid floor inside it carries
    /// them a few millimetres under its top - not 13 cm lower on the deck.
    #[test]
    fn the_floor_you_stand_on_is_the_floor_you_see() {
        let tree = built();
        let floor = placed(&tree)
            .into_iter()
            .filter(|p| p.node.kind.common().is_some_and(|c| c.solid))
            .filter_map(|p| p.drawn)
            .filter(|b| b.max.x >= PLATFORM_R - 0.1)
            .map(|b| b.max.y)
            .fold(f32::MIN, f32::max);
        assert!(
            (PLATFORM_TOP - 0.01..=PLATFORM_TOP).contains(&floor),
            "the solid floor's top is {floor} m, the platform drawn over it {PLATFORM_TOP} m"
        );
    }

    /// The top turns about +Y at a carousel's pace, and is the only part
    /// that turns; the eight horses are the only parts that slide.
    #[test]
    fn the_top_turns_and_the_horses_ride() {
        let tree = on_the_wire();
        let turning: Vec<_> = placed(&tree)
            .into_iter()
            .filter_map(|p| p.node.spin.clone())
            .collect();
        assert_eq!(turning.len(), 1, "one rotor");
        assert_eq!(
            turning[0].terms,
            vec![SpinTerm::Constant {
                rate: Fp(ROTOR_DEG_S)
            }]
        );
        assert_eq!(turning[0].axis.0, [0.0, 1.0, 0.0]);
        assert_eq!(horses(&tree).len(), HORSES);
        assert!(placed(&tree).iter().all(|p| p.node.swell.is_none()));
    }

    /// The eight horses' swings start 45 degrees apart round the ring, each
    /// as far into its swing as it stands round the rotor, so they rise
    /// one after another - and drawn, each stands at its own height in
    /// that order.
    #[test]
    fn the_horses_rise_one_after_another_round_the_ring() {
        let tree = on_the_wire();
        let mut found = horses(&tree);
        found.sort_by(|a, b| a.1.total_cmp(&b.1));
        for (k, (_, phase, bearing)) in found.iter().enumerate() {
            let want = k as f32 * 360.0 / HORSES as f32;
            assert_eq!(*phase, want, "horse {k}'s phase");
            assert!(
                (bearing - want).abs() < 1e-3,
                "horse {k} stands at {bearing} degrees, rides at phase {phase}"
            );
        }
        // Drawn: each horse's rise is the swing at its phase, its bearing
        // round the rotor whatever the rotor's turn.
        for now in [0.4, 7.25, 1.8e9 + 2.0] {
            let drawn = placed_at(&tree, now, 1.0);
            for (path, phase, _) in &found {
                let horse = drawn.iter().find(|p| &p.path == path).expect("drawn");
                let rise = horse.world.translation.y - HORSE_REST_Y;
                let cycle = (now / f64::from(RISE_PERIOD)).rem_euclid(1.0);
                let want = RISE as f64
                    * (std::f64::consts::TAU * cycle + f64::from(phase.to_radians())).sin();
                assert!(
                    (f64::from(rise) - want).abs() < 1e-4,
                    "at {now} s the horse at phase {phase} rises {rise}, not {want}"
                );
            }
        }
    }

    /// Over its whole ride a horse stays clear of the platform at the
    /// bottom of its swing and of the canopy at the top - at both extremes,
    /// for every horse, read off the drawn skin.
    #[test]
    fn every_horse_clears_the_platform_and_the_canopy_at_both_extremes() {
        let tree = on_the_wire();
        let mut seen = 0;
        for (path, phase, _) in horses(&tree) {
            // The swing is at its top a quarter period in, less its phase,
            // and at its bottom half a period later.
            let quarter = f64::from(RISE_PERIOD) * (0.25 - f64::from(phase) / 360.0);
            for (now, top) in [
                (quarter, true),
                (quarter + f64::from(RISE_PERIOD) * 0.5, false),
            ] {
                let b = bounds_under(&tree, &path, now, 1.0);
                let centre = placed_at(&tree, now, 1.0)
                    .into_iter()
                    .find(|p| p.path == path)
                    .expect("drawn")
                    .world
                    .translation
                    .y;
                let want = HORSE_REST_Y + if top { RISE } else { -RISE };
                assert!(
                    (centre - want).abs() < 1e-4,
                    "{centre} at {now}, not {want}"
                );
                if top {
                    assert!(
                        b.max.y < CEILING_Y - 0.9,
                        "at its top the horse at phase {phase} reaches {}",
                        b.max.y
                    );
                } else {
                    assert!(
                        b.min.y > PLATFORM_TOP + 0.15,
                        "at its bottom the horse at phase {phase} reaches down to {}",
                        b.min.y
                    );
                }
                seen += 1;
            }
        }
        assert_eq!(seen, 2 * HORSES);
    }

    /// Everything the ride draws, over a whole turn of the rotor and every
    /// horse's swing, stays inside its footprint.
    #[test]
    fn the_footprint_covers_the_ride_as_it_turns() {
        let times: Vec<f64> = (0..30).map(|k| f64::from(k) * 0.5).collect();
        let reach = motion_reach(&on_the_wire(), &times);
        assert!(reach <= CLEARANCE, "the ride reaches {reach} m");
        assert!(reach > STEP_R - 0.01, "the reach reads the step: {reach}");
    }
}
