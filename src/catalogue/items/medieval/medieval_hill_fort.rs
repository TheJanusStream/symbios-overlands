//! Medieval hill fort - a Medieval secondary, the oldest thing for miles: two
//! rings of grassed bank with a ditch between them, a palisade of sharpened
//! logs along the inner crest, a gate tower of oak on a white stone foot with
//! a hoarding and a red roof, and a thatched hall with the garrison's shields
//! hung along its wall.
//!
//! A wide low ring, against the slim tall [`watchtower`](super::watchtower).

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use crate::catalogue::items::nordic::{beasts::goat, carving::Carving, green::grass};
use crate::catalogue::items::util::{
    attach, bind, boss, carried, cushion, drum, firm, footing_disc, id_quat, jitter, limb, nest,
    prim, prim_scaled, quat_x, quat_y, slab, sphere, tipped, tube, with_cut, worn,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::generator::PrimCommon;
use crate::pds::{Fp, Generator, GeneratorKind};
use crate::seeded_defaults::ThemeArchetype;

use super::carpentry::{
    Framing, Roof, along, beam, casement, corners, door, framed, knee, lantern, shutters,
};
use super::coats::Coat;
use super::fx;
use super::heraldry::{Charge, Gonfalon, pennon, shield};
use super::stonework::hipped;
use super::stores::{cask, round_log, sheaf};

/// Spacing circle the settlement keeps round the fort, and the reach of its
/// outer bank.
const CLEARANCE: f32 = 18.0;

/// Each bank: its crest's radius, its half width at the foot, and the
/// flattening that sets its height (`half width * squash`). About a half
/// makes a ring read as a low broad bank, not as a tube on the ground.
const OUTER: [f32; 3] = [15.3, 2.5, 0.55];
const INNER: [f32; 3] = [9.8, 2.8, 0.55];

/// The cuts through the inner and the outer bank, and the way between the
/// gate tower's feet.
const GATE_GAP: f32 = 4.4;
const OUTER_GAP: f32 = 9.0;
const WAY: f32 = 3.0;

/// The palisade's line and the height of its logs' shoulders.
const LINE: f32 = 9.8;
const SHOULDER: f32 = 3.15;
/// The ground inside.
const FLOOR: f32 = 0.42;
/// The hall: its middle on Z, half its length and depth, and its plate.
const HALL_Z: f32 = 1.5;
const HALL: [f32; 2] = [4.4, 2.5];
const PLATE: f32 = 2.70;

pub struct HillFort;

impl CatalogueEntry for HillFort {
    fn slug(&self) -> &'static str {
        "medieval_hill_fort"
    }
    fn name(&self) -> &'static str {
        "Hill Fort"
    }
    fn description(&self) -> &'static str {
        "Sheep graze on the flowered banks round a palisade, a thatched hall and a red-roofed gate tower."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Medieval]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::MEDIEVAL_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: CLEARANCE,
            min_spawn_dist: 48.0,
        }
    }
    /// Leads a settlement of its theme as its landmark (#1783).
    fn leads(&self) -> bool {
        true
    }
    /// High ground is the whole point of an earthwork fort.
    fn site(&self) -> crate::catalogue::SitePreference {
        crate::catalogue::SitePreference::Crest
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// A ring open for `gap` metres at radius `r`: the kept part of the turn,
/// as [`with_cut`] takes it.
fn ring_cut(gap: f32, r: f32) -> [f32; 2] {
    let g = gap / (TAU * r) * 0.5;
    [g, 1.0 - g]
}

/// One bank of turf: a flattened ring open for the gate, turned so that the
/// gap faces -Z. Its crest lies on it as a paler, narrower ring `over` the
/// first, where the walk runs.
fn bank([major, minor, squash]: [f32; 3], gap: f32) -> Vec<Generator> {
    let ring = |minor: f32, squash: f32, y: f32, gap: f32, coat: Coat| {
        let kind = GeneratorKind::Torus {
            minor_radius: Fp(minor),
            major_radius: Fp(major),
            minor_resolution: 12,
            major_resolution: 72,
            common: PrimCommon::with_material(coat.into()),
        };
        prim_scaled(
            with_cut(kind, ring_cut(gap, major), [0.0, 1.0], 0.0),
            [0.0, y, 0.0],
            quat_y(FRAC_PI_2),
            [1.0, squash, 1.0],
        )
    };
    let (r, s) = (minor * 0.62, squash * 0.62);
    vec![
        ring(minor, squash, 0.0, gap, Coat::Turf),
        ring(r, s, minor * squash + 0.035 - r * s, gap + 0.1, Coat::Earth),
    ]
}

/// The banks, the ditch between them, the ground inside and the way in. Its
/// root is the ditch's floor, sunk deep enough to count as footing for the
/// ruin pass, so that a fought-over fort keeps its banks level. The root is
/// the one ring that is not turned.
fn earthworks() -> Generator {
    let deep = 1.4;
    let ditch = prim(
        tube(13.6, 11.8, deep, 72, Coat::Earth.into()),
        [0.0, 0.2 - deep * 0.5, 0.0],
        id_quat(),
    );
    let mut parts = bank(OUTER, OUTER_GAP);
    parts.extend(bank(INNER, GATE_GAP));
    parts.push(firm(drum(
        7.6,
        0.4,
        48,
        [0.0, FLOOR - 0.2, 0.0],
        Coat::Turf,
    )));
    let (out, inn) = (-(OUTER[0] + OUTER[1] + 0.3), -(INNER[0] - INNER[1]) + 0.5);
    parts.push(firm(slab(
        [3.4, 0.3, inn - out],
        [0.0, 0.12, (inn + out) / 2.0],
        Coat::Earth,
    )));
    // A trodden round before the hall.
    parts.push(drum(2.6, 0.06, 28, [0.0, FLOOR + 0.005, -4.3], Coat::Earth));
    // A dome closes each end of the outer bank at the way in.
    let end = OUTER_GAP * 0.5 / OUTER[0];
    for e in [-1.0_f32, 1.0] {
        parts.push(prim_scaled(
            sphere(OUTER[1], 6, Coat::Turf.into()),
            [e * OUTER[0] * end.sin(), 0.0, -OUTER[0] * end.cos()],
            id_quat(),
            [1.0, OUTER[2], 1.0],
        ));
    }

    parts.extend(pasture());

    // The palisade: one ring of upright logs, a sharpened point to each.
    let gap = WAY + 3.0;
    let wall = with_cut(
        tube(
            LINE + 0.15,
            (LINE + 0.15) * 0.95,
            SHOULDER - 0.9,
            96,
            Coat::Upright(0.32).into(),
        ),
        ring_cut(gap, LINE),
        [0.0, 1.0],
        0.0,
    );
    parts.push(prim(
        wall,
        [0.0, (SHOULDER + 0.9) / 2.0, 0.0],
        quat_y(FRAC_PI_2),
    ));
    // The points, one log's in one node with the places of all.
    const MIDDLE: f32 = LINE - 0.10;
    let half_gap = gap * 0.5 / LINE;
    let n = 50;
    let places: Vec<_> = (0..n)
        // Counted from -Z, the gate's side, round through +X.
        .map(|i| (i, (i as f32 + 0.5) / n as f32 * TAU))
        .filter(|(_, a)| (half_gap + 0.02..=TAU - half_gap - 0.02).contains(a))
        .map(|(i, a)| {
            let y = SHOULDER + 0.05 * ((i * 7 % 5) as f32 / 2.0 - 1.0);
            ([MIDDLE * a.sin(), y, -MIDDLE * a.cos()], quat_y(-a))
        })
        .collect();
    let mut point = Carving::new();
    point.stroke(
        Coat::Withy,
        [0.0, -0.20, 0.0],
        [0.0, 0.68, 0.0],
        [0.64, 0.42],
        0.97,
    );
    parts.push(point.each(&places));
    // A rail binds the logs; it runs through them, for no tube is thinner.
    let out = LINE + 0.23;
    let rail = with_cut(
        tube(out, out * 0.95, 0.15, 72, Coat::Oak.into()),
        ring_cut(gap, LINE),
        [0.0, 1.0],
        0.0,
    );
    parts.push(prim(rail, [0.0, SHOULDER - 0.45, 0.0], quat_y(FRAC_PI_2)));
    nest(ditch, bind(parts))
}

/// The height of a bank's turf `off` metres out from its crest's line.
fn turf_at([_, minor, squash]: [f32; 3], off: f32) -> f32 {
    squash * (minor * minor - off * off).max(0.0).sqrt()
}

/// What the banks are good for in peace: long grass with flowers on both
/// slopes of the outer bank and the outer slope of the inner one, field stones
/// at the foot, and the sheep that keep it short.
fn pasture() -> Vec<Generator> {
    // Round a ring from its gate's one side to the other, by a share of it.
    let place = |ring: [f32; 3], gap: f32, share: f32, off: f32| {
        let shy = (gap * 0.5 + 0.8) / ring[0];
        let a = shy + (TAU - 2.0 * shy) * share;
        let r = ring[0] + off;
        (a, [r * a.sin(), turf_at(ring, off), -r * a.cos()])
    };
    let mut tufts = Vec::new();
    for (ring, gap, n, off) in [
        (OUTER, OUTER_GAP, 40, 1.8),
        (OUTER, OUTER_GAP, 18, -1.8),
        (INNER, GATE_GAP, 22, 2.0),
    ] {
        for i in 0..n {
            let share = (i as f32 + 0.5 + 0.38 * jitter(i, n)) / n as f32;
            let [x, y, z] = place(ring, gap, share, off + 0.28 * jitter(i, n + 1)).1;
            // Deep enough that a stem on the low side of its tuft is rooted.
            tufts.push([x, y - 0.14, z]);
        }
    }
    let mut parts = grass(&tufts, 0.66, 31);
    for (i, share) in [0.055, 0.085, 0.31, 0.60, 0.64, 0.92]
        .into_iter()
        .enumerate()
    {
        let (a, [x, y, z]) = place(OUTER, OUTER_GAP, share, 2.15);
        let big = 0.34 + 0.12 * jitter(i, 5);
        let stone = cushion(
            [big * 1.3, big * 0.8, big],
            [1.0, 0.8],
            [8, 12],
            [0.0; 3],
            Coat::FieldStone,
        );
        parts.extend(carried(
            vec![stone],
            [x, y + big * 0.25, z],
            quat_y(-a + 0.6 * jitter(i, 6)),
            1.0,
        ));
    }
    for (share, off, turn) in [(0.965, 0.9, 0.5), (0.13, 1.0, 2.3), (0.155, 1.2, 0.4)] {
        let (_, [x, y, z]) = place(OUTER, OUTER_GAP, share, off);
        parts.extend(goat([x, y - 0.05, z], turn, true));
    }
    parts
}

/// The gate tower: two white stone feet to the sides of the way, an oak
/// chamber over it that juts out on knees, and a red roof with a pennon.
fn gatehouse() -> Generator {
    let z = -INNER[0];
    let (foot, deep) = (1.75_f32, 3.3_f32);
    let x = WAY / 2.0 + foot / 2.0;
    let (top, eave) = (3.75_f32, 6.35_f32);
    let stone = |e: f32| {
        firm(worn(
            [foot, top - 0.10, deep],
            0.06,
            [e * x, (top - 0.10) / 2.0 + 0.10, z],
            Coat::Lime,
        ))
    };
    let mut parts = vec![stone(1.0)];
    for e in [-1.0_f32, 1.0] {
        parts.push(firm(worn(
            [foot + 0.36, 0.95, deep + 0.36],
            0.08,
            [e * x, 0.55, z],
            Coat::Ashlar,
        )));
        parts.push(slab(
            [0.17, 1.0, 0.06],
            [e * x, 2.15, z - deep / 2.0 - 0.01],
            Coat::Dark,
        ));
    }
    // The chamber's floor on its beams, and knees that bear it.
    let [half, out] = [WAY / 2.0 + foot + 0.30, deep / 2.0 + 0.55];
    parts.push(firm(slab(
        [2.0 * half, 0.24, 2.0 * out],
        [0.0, top + 0.05, z],
        Coat::Boards(0.24),
    )));
    for px in [
        -half + 0.25,
        -WAY / 2.0 - 0.02,
        WAY / 2.0 + 0.02,
        half - 0.25,
    ] {
        parts.push(slab(
            [0.22, 0.26, 2.0 * out + 0.24],
            [px, top - 0.16, z],
            Coat::Oak,
        ));
        for f in [-1.0_f32, 1.0] {
            let brace = knee([0.0, 0.0, 0.0], [1.0, -1.0], 0.52, [0.15, 0.15], Coat::Oak);
            parts.extend(carried(
                vec![brace],
                [px, top - 0.24, z + f * deep / 2.0],
                quat_y(-f * FRAC_PI_2),
                1.0,
            ));
        }
    }
    let tall = eave - top - 0.10;
    let posts = along(4, 2.0 * half - 3.2);
    let front = Framing {
        wide: 2.0 * half,
        tall,
        member: 0.17,
        posts: &posts,
        rails: &[1.05],
        knees: &[
            ([-half + 0.12, tall - 0.12], [1.0, -1.0], 1.0),
            ([half - 0.12, tall - 0.12], [-1.0, -1.0], 1.0),
        ],
    };
    let side = Framing {
        wide: 2.0 * out - 0.10,
        tall,
        member: 0.17,
        posts: &[-0.7, 0.7],
        rails: &[1.05],
        knees: &[],
    };
    for f in [-1.0_f32, 1.0] {
        let mut wall = framed(&front, Coat::Upright(0.22), Coat::Oak);
        for e in [-1.0, 1.0] {
            wall.push(slab(
                [0.62, 0.62, 0.08],
                [e * 1.10, 1.58, -0.01],
                Coat::Dark,
            ));
            wall.push(tipped(
                slab([0.68, 0.62, 0.05], [e * 1.10, 1.98, -0.26], Coat::Vermilion),
                quat_x(0.95),
            ));
        }
        parts.extend(carried(
            wall,
            [0.0, top + 0.16, z + f * out],
            quat_y(if f < 0.0 { 0.0 } else { PI }),
            1.0,
        ));
        parts.extend(carried(
            framed(&side, Coat::Upright(0.22), Coat::Oak),
            [f * half, top + 0.16, z],
            quat_y(-f * FRAC_PI_2),
            1.0,
        ));
    }
    parts.extend(corners(
        [0.0, top - 0.02, z],
        [half, out],
        tall + 0.18,
        0.25,
        Coat::Oak,
    ));
    parts.extend(hipped(
        [0.0, eave - 0.02, z],
        [2.0 * half + 1.0, 2.0 * out + 1.0],
        3.3,
        2.7,
        Coat::Tile,
    ));
    parts.push(pennon(
        [0.0, eave + 3.2, z],
        [0.85, 3.0],
        [Coat::RedCloth, Coat::GoldCloth],
    ));
    // The arms over the way, and a banner beside it to each hand.
    parts.extend(shield(
        [0.0, top + 1.72, z - out - 0.08],
        1.05,
        Coat::Vermilion,
        (Charge::Lion, Coat::Gold),
    ));
    let banner = Gonfalon {
        wide: 0.80,
        tall: 2.0,
        field: Coat::RedCloth,
        border: Coat::GoldCloth,
        charge: Charge::Star,
        metal: Coat::Gold,
    };
    for e in [-1.0, 1.0] {
        parts.extend(banner.hung([e * (x + 0.10), top - 0.45, z - deep / 2.0 - 0.16]));
    }
    // The gate's leaves, swung in.
    for e in [-1.0_f32, 1.0] {
        let mut leaf = vec![
            firm(slab(
                [1.42, 2.95, 0.12],
                [0.71, 1.48, 0.0],
                Coat::Upright(0.24),
            )),
            slab([1.36, 0.12, 0.18], [0.70, 0.55, 0.0], Coat::Iron),
            slab([1.36, 0.12, 0.18], [0.70, 2.35, 0.0], Coat::Iron),
        ];
        if e > 0.0 {
            leaf = carried(leaf, [0.0; 3], quat_y(PI), 1.0);
        }
        parts.extend(carried(
            leaf,
            [e * (WAY / 2.0 - 0.03), 0.28, z + 0.4],
            quat_y(e * 1.30),
            1.0,
        ));
    }
    parts.extend(lantern([0.0, top - 0.06, z - 0.9], 0.30, 2.6));
    nest(stone(-1.0), bind(parts))
}

/// The hall: cream daub in oak under a deep thatch with crossed horns at its
/// gables, shields hung along its front.
fn great_hall() -> Generator {
    let [x, z] = HALL;
    let core = firm(slab(
        [2.0 * x + 0.5, 0.5, 2.0 * z + 0.5],
        [0.0, FLOOR - 0.04, HALL_Z],
        Coat::FieldStone,
    ));
    let base = FLOOR + 0.18;
    let front = Framing {
        wide: 2.0 * x,
        tall: PLATE,
        member: 0.18,
        posts: &[-2.6, -0.95, 0.95, 2.6],
        rails: &[0.95],
        knees: &[
            ([-x + 0.12, PLATE - 0.12], [1.0, -1.0], 1.35),
            ([x - 0.12, PLATE - 0.12], [-1.0, -1.0], 1.35),
        ],
    };
    let mut parts = Vec::new();
    let mut wall = framed(&front, Coat::Cream, Coat::Oak);
    wall.extend(door([0.0, 0.05, -0.04], [1.28, 2.15], Coat::Vermilion));
    for (i, sx) in [-3.42, 3.42].into_iter().enumerate() {
        let arms = [(Coat::Lapis, Charge::Lily), (Coat::Lapis, Charge::Star)][i];
        wall.extend(shield([sx, 1.62, 0.0], 0.85, arms.0, (arms.1, Coat::Gold)));
    }
    for sx in [-1.78, 1.78] {
        wall.extend(casement([sx, 1.66, 0.0], [0.62, 0.82], [3, 4]));
        wall.extend(shutters([sx, 1.66, 0.0], [0.44, 0.82], Coat::Green));
    }
    parts.extend(carried(wall, [0.0, base, HALL_Z - z], id_quat(), 1.0));
    let mut back = framed(&front, Coat::Cream, Coat::Oak);
    back.extend(casement([0.0, 1.66, 0.0], [0.90, 0.82], [4, 4]));
    parts.extend(carried(back, [0.0, base, HALL_Z + z], quat_y(PI), 1.0));
    let side = Framing {
        wide: 2.0 * z - 0.10,
        tall: PLATE,
        member: 0.18,
        posts: &[-0.8, 0.8],
        rails: &[0.95],
        knees: &[],
    };
    for e in [-1.0, 1.0] {
        parts.extend(carried(
            framed(&side, Coat::Cream, Coat::Oak),
            [e * x, base, HALL_Z],
            quat_y(-e * FRAC_PI_2),
            1.0,
        ));
    }
    parts.extend(corners([0.0, base, HALL_Z], [x, z], PLATE, 0.27, Coat::Oak));
    let roof = Roof {
        at: [0.0, 0.0, HALL_Z],
        long: 2.0 * x + 1.3,
        run: 3.15,
        rise: 3.45,
        sag: 0.26,
        thick: 0.36,
    }
    .on_walls(z, base + PLATE);
    parts.extend(roof.slopes(Coat::Thatch, true));
    parts.push(roof.ridge(0.22, Coat::OldThatch));
    for e in [-1.0, 1.0] {
        parts.extend(roof.gable_end(e, 0.62, [z, base + PLATE - 0.02], Coat::Cream, Coat::Oak));
        // Horns: the gable boards run on past the ridge and cross.
        let end = e * (roof.long / 2.0 + 0.05);
        let peak = roof.ridge_at(end) + 0.35;
        for f in [-1.0, 1.0] {
            let px = end + 0.03 * f;
            parts.push(limb(
                &[
                    [px, peak - 1.35, HALL_Z + f * 1.25, 0.075],
                    [px, peak + 0.05, HALL_Z - f * 0.02, 0.085],
                    [px, peak + 0.55, HALL_Z - f * 0.42, 0.080],
                    [px, peak + 0.80, HALL_Z - f * 0.78, 0.060],
                    [px, peak + 0.68, HALL_Z - f * 1.00, 0.030],
                ],
                [8, 4],
                Coat::Vermilion,
            ));
            parts.push(boss(
                [0.075; 3],
                [6, 8],
                [px, peak + 0.66, HALL_Z - f * 1.02],
                Coat::Gold,
            ));
        }
    }
    parts.push(fx::hearth_smoke(
        [1.2, roof.ridge_at(1.2) + 0.5, HALL_Z],
        0x4111_F0A7,
    ));

    // The yard: hay, casks, a log to sit on, spears in their rack.
    parts.push(boss(
        [1.05, 1.15, 1.05],
        [12, 18],
        [-5.2, FLOOR + 0.35, -2.7],
        Coat::Hay,
    ));
    parts.push(boss(
        [0.20, 0.34, 0.20],
        [8, 10],
        [-5.2, FLOOR + 1.50, -2.7],
        Coat::Hay,
    ));
    parts.push(drum(0.045, 0.6, 6, [-5.2, FLOOR + 1.9, -2.7], Coat::Withy));
    parts.extend(sheaf([-3.8, FLOOR, -3.3], 1.0, Coat::Hay, Coat::Withy));
    parts.extend(carried(
        cask(0.38, 1.0),
        [5.0, FLOOR, -1.7],
        quat_y(0.4),
        1.0,
    ));
    parts.extend(carried(
        round_log([0.0, 0.22, 0.0], [1.7, 0.22], Coat::Bark),
        [2.9, FLOOR - 0.02, -3.6],
        quat_y(-0.5),
        1.0,
    ));
    let rack = [4.6, FLOOR, -3.2];
    let mut spears = vec![
        beam(
            [-0.85, 0.0, 0.0],
            [-0.85, 1.25, 0.0],
            [0.10, 0.10],
            Coat::Oak,
        ),
        beam([0.85, 0.0, 0.0], [0.85, 1.25, 0.0], [0.10, 0.10], Coat::Oak),
        slab([1.85, 0.09, 0.09], [0.0, 1.10, 0.0], Coat::Oak),
    ];
    let mut spear = Carving::new();
    spear
        .bar(
            Coat::Withy,
            [0.0, 0.0, -0.42],
            [0.0, 1.97, 0.20],
            [0.045, 0.045],
        )
        .stroke(
            Coat::Steel,
            [0.0, 1.92, 0.185],
            [0.0, 2.32, 0.315],
            [0.13, 0.04],
            0.9,
        );
    let stood: Vec<_> = (0..4)
        .map(|i| {
            (
                [-0.60 + 0.40 * i as f32, 0.0, 0.0],
                quat_y(0.06 * jitter(i, 9)),
            )
        })
        .collect();
    spears.push(spear.each(&stood));
    parts.extend(carried(spears, rack, quat_y(-0.75), 1.0));

    nest(core, bind(parts))
}

fn build_tree() -> Generator {
    // A round footing under the banks: its rim stays inside the outer bank's
    // turf, so that no stone shows.
    let mut root = footing_disc(14.4, CLEARANCE);
    attach(&mut root, earthworks());
    attach(&mut root, gatehouse());
    attach(&mut root, great_hall());
    root
}
