//! What lives on and about the floater: the pattern of her bell, the frill
//! under her margin, and the small company she keeps.
//!
//! She is an animal, so her "errand" is what has moved in with her
//! ([`company`]): two calves of her own kind that swim under her bell, leaf
//! parcels that somebody has tied to her, three eyes on stalks that look
//! about for her, bunches of fruit, or - when there is nothing to do - only
//! the little fish that live among her tentacles, and a snail on her bell
//! that is on its way to the top.
//!
//! Her pattern is one of four, by her seed ([`Skin`]), all in the colours
//! she already has. Nothing here glows: her light is her canals', her spots'
//! and her arms'.

use std::f32::consts::{PI, TAU};

use bevy::math::{Quat, Vec3};

use crate::seeded::{AvatarSeed, WearTier};

use super::super::super::craftwork::{Coat, UPRIGHT, Work, along, faced, fp4, ropework};
use super::super::canvas::{Brush, Canvas, ngon};
use super::super::kit::SkyErrand;
use super::super::{FloaterColours, HullPlan};
use super::{BELL_RES, BELL_SAMPLES, CANALS, MARGIN_X, SPOT_X};

const INK: Coat = Coat::new([0.025, 0.020, 0.040], 0.30);
const PEARL: Coat = Coat::new([0.82, 0.78, 0.72], 0.35);
const CORAL: Coat = Coat::new([0.86, 0.26, 0.14], 0.50);
const LIME: Coat = Coat::new([0.50, 0.72, 0.16], 0.55);
const LEAF: Coat = Coat::new([0.10, 0.34, 0.20], 0.70);
const PLUM: Coat = Coat::new([0.34, 0.05, 0.26], 0.35);
const SAND: Coat = Coat::new([0.80, 0.52, 0.22], 0.70);

/// How her bell is marked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Skin {
    /// Veins that branch out of every canal.
    Veined,
    /// An eye in every field between two canals, as a peacock's feather has.
    Eyed,
    /// Wavy bands right round her.
    Banded,
    /// Freckles, thick at her crown and thinner down her side.
    Freckled,
}

impl Skin {
    pub(super) fn of(seed: AvatarSeed) -> Self {
        [Self::Veined, Self::Eyed, Self::Banded, Self::Freckled][(seed.shape() / 7 % 4) as usize]
    }
}

/// Her bell's skin, for what is drawn on it.
fn bell(plan: &HullPlan) -> Canvas {
    Canvas::new(&plan.upright(0.0), BELL_RES, BELL_SAMPLES, plan.len(1.0))
}

/// Two tones that show on her bell, neither of them a light: the first
/// darker than it or the second lighter, whichever she has room for.
fn tones(c: &FloaterColours) -> [Coat; 2] {
    let ground = Coat::like(&c.bell);
    let margin = Coat::like(&c.margin);
    let deep = if ground.luma() > 0.10 {
        ground.shade(0.45)
    } else {
        ground.shade(2.6)
    };
    [deep, margin.clear_of(ground, PEARL)]
}

/// The pattern on her bell, in the fields between her canals.
pub(super) fn pattern(plan: &HullPlan, c: &FloaterColours, skin: Skin, wear: WearTier) -> Work {
    let canvas = bell(plan);
    let long = canvas.length();
    let [deep, light] = tones(c);
    let mut w = Work::new();
    let field = canvas.facets() / CANALS as f32;
    let spot = canvas.run_at(|p| plan.z(SPOT_X) - p.y);
    for i in 0..CANALS {
        // Her canals are cut a little past each eighth.
        let middle = (i as f32 + 0.5) * field + 0.3;
        let b = Brush {
            canvas: &canvas,
            patch: match skin {
                // Round the glowing spot, which is its pupil.
                Skin::Eyed => canvas.patch([(i as f32 + 0.5) * field, spot], Vec3::Y),
                _ => canvas.patch([middle, 0.62 * long], Vec3::Y),
            },
        };
        match skin {
            Skin::Veined => veins(&b, deep),
            Skin::Eyed => peacock(&b, [deep, light]),
            Skin::Banded => waves(&b, [deep, light]),
            Skin::Freckled => freckles(&b, [deep, light], i),
        }
    }
    // Old bites, healed over: she is no machine, and is not patched.
    let healed: &[(usize, f32)] = match wear {
        WearTier::Pristine => &[],
        WearTier::Worn => &[(1, 0.80), (5, 0.74)],
        WearTier::Battered => &[(1, 0.80), (5, 0.74), (3, 0.84), (6, 0.40), (0, 0.42)],
    };
    for &(i, x) in healed {
        let b = Brush {
            canvas: &canvas,
            patch: canvas.patch([(i as f32 + 0.5) * field + 0.3, x * long], Vec3::Y),
        };
        b.fill(light, &ngon(7, 0.034, 0.3, [0.0; 2]), TOP);
        b.fill(deep, &ngon(6, 0.018, 0.0, [0.004, 0.003]), LAST);
    }
    canvas.hang(&mut w);
    w
}

const LOW: usize = 0;
const MID: usize = 1;
const TOP: usize = 2;
const LAST: usize = 3;

/// A vein from the field's foot up, and its twigs.
fn veins(b: &Brush, coat: Coat) {
    b.ribbon(
        coat,
        &[
            [0.030, -0.300, 0.034],
            [0.004, -0.215, 0.026],
            [-0.010, -0.10, 0.020],
            [0.010, 0.05, 0.014],
            [0.0, 0.200, 0.006],
        ],
        LOW,
    );
    for (y, s, long) in [
        (-0.170f32, 1.0f32, 0.130f32),
        (-0.120, -1.0, 0.135),
        (-0.040, 1.0, 0.105),
        (0.015, -1.0, 0.085),
        (0.085, 1.0, 0.055),
    ] {
        b.ribbon(
            coat,
            &[
                [0.0, y, 0.014],
                [s * long * 0.6, y + long * 0.34, 0.010],
                [s * long, y + long * 0.85, 0.003],
            ],
            LOW,
        );
    }
}

/// An eye of three rings, a feather's barbs under it.
fn peacock(b: &Brush, [deep, light]: [Coat; 2]) {
    let egg = |r: f32, y: f32| -> Vec<[f32; 2]> {
        ngon(14, r, 0.0, [0.0, 0.0])
            .into_iter()
            .map(|[u, v]| [u, y + v * if v > 0.0 { 1.35 } else { 0.95 }])
            .collect()
    };
    b.fill(deep, &egg(0.112, -0.012), LOW);
    b.fill(light, &egg(0.082, -0.010), MID);
    b.fill(deep, &egg(0.052, -0.006), TOP);
    for i in 0..3 {
        let y = 0.168 + 0.040 * i as f32;
        let half = 0.034 - 0.009 * i as f32;
        b.ribbon(
            light,
            &[
                [-half, y + 0.018, 0.005],
                [0.0, y, 0.014],
                [half, y + 0.018, 0.005],
            ],
            LOW,
        );
    }
}

/// Three waves right across the field, one of them light.
fn waves(b: &Brush, [deep, light]: [Coat; 2]) {
    for (y, half, high, wide, coat) in [
        (-0.185f32, 0.225f32, 0.038f32, 0.030f32, deep),
        (-0.095, 0.205, 0.034, 0.018, light),
        (0.000, 0.175, 0.028, 0.026, deep),
        (0.110, 0.120, 0.018, 0.014, light),
    ] {
        let path: Vec<[f32; 3]> = (0..=8)
            .map(|i| {
                let t = i as f32 / 8.0;
                [half * (2.0 * t - 1.0), y + high * (PI * t).sin(), wide]
            })
            .collect();
        b.ribbon(coat, &path, LOW);
    }
}

/// Freckles, a different handful in every field: one is cut out of either
/// coat in three sizes and set on her wherever it comes.
fn freckles(b: &Brush, coats: [Coat; 2], field: usize) {
    let k = b.canvas.k();
    let table = Canvas::table(k);
    for j in 0..11 {
        // A sunflower's turn scatters them without any lying on another.
        let a = 2.399_96 * (j + 3 * field) as f32;
        let r = 0.034 + 0.0165 * j as f32;
        let at = [r * 0.78 * a.cos(), -0.045 + r * 1.20 * a.sin()];
        let size = 0.026 - 0.006 * (j / 4) as f32;
        let coat = coats[usize::from(j % 4 == 1)];
        Brush::at_table(&table).fill(coat, &ngon(7, size, 0.0, [0.0; 2]), LOW);
        let mut one = Work::new();
        table.hang(&mut one);
        b.sew(&one, size, at);
    }
}

/// The frill under her margin: a curtain in deep folds.
pub(super) fn frill(plan: &HullPlan, c: &FloaterColours) -> Work {
    let k = plan.len(1.0);
    let y = plan.z(MARGIN_X) - 0.030 * k;
    let r = plan.radius(MARGIN_X) * 0.93;
    let mut w = Work::new();
    let folds = 56;
    let coats = [Coat::like(&c.margin), Coat::like(&c.margin).shade(0.62)];
    for (i, coat) in coats.into_iter().enumerate() {
        let mut fold = Work::new();
        // One side of a fold: in at the one end, out at the other.
        let step = TAU / folds as f32;
        let end = |s: f32, out: f32| {
            Vec3::new(
                (r + out) * (s * step / 2.0).cos(),
                0.0,
                (r + out) * (s * step / 2.0).sin(),
            )
        };
        let s = [1.0f32, -1.0][i];
        let (a, b) = (end(-1.0, s * 0.016 * k), end(1.0, -s * 0.016 * k));
        let run = b - a;
        let out = Vec3::Y.cross(run).normalize();
        let half = run.length() / 2.0 + 0.002 * k;
        let deep = 0.105 * k;
        let hem = 0.020 * k * s;
        fold.sheet_turned(
            coat,
            &[
                [-half, -deep - hem],
                [half, -deep + hem],
                [half, 0.0],
                [-half, 0.0],
            ],
            ((a + b) / 2.0 + Vec3::Y * y).to_array(),
            fp4(Quat::from_mat3(&bevy::math::Mat3::from_cols(
                run.normalize(),
                Vec3::Y,
                -out,
            ))),
        );
        w.round(&fold, folds / 2, i as f32 * step);
    }
    w
}

/// Who lives with her: what is fast to her bell, and what swims under it.
pub(super) fn company(plan: &HullPlan, c: &FloaterColours, errand: SkyErrand) -> [Work; 2] {
    let k = plan.len(1.0);
    let y = plan.z(MARGIN_X) - 0.030 * k;
    let mut fast = Work::new();
    let mut free = Work::new();
    let about = |deg: f32, r: f32, down: f32| {
        let (s, c) = deg.to_radians().sin_cos();
        Vec3::new(r * k * c, y - down * k, r * k * s)
    };
    let coat = Coat::like(&c.margin);
    match errand {
        SkyErrand::Outing => {
            for (deg, down, size) in [(20.0f32, 0.30f32, 1.0f32), (205.0, 0.48, 0.78)] {
                // On a cord, whose other end lies hidden in her margin.
                let at = about(deg, 0.34, down);
                let root = about(deg, 0.29, -0.026);
                let crown = at + Vec3::Y * 0.050 * k * size;
                free.line(coat, &ropework::slack(root, crown, 0.0, 3), 0.008 * k);
                free.put(&calf(c).scaled(k * size), at, Quat::IDENTITY);
            }
        }
        SkyErrand::Post => {
            for (deg, down, by) in [
                (40.0f32, 0.34f32, 1.0f32),
                (150.0, 0.52, 1.2),
                (265.0, 0.40, 0.9),
            ] {
                let at = about(deg, 0.33, down);
                let root = about(deg, 0.30, -0.026);
                fast.line(coat, &ropework::slack(root, at, 0.0, 3), 0.007 * k);
                fast.put(
                    &parcel(deg as usize).scaled(k * by),
                    at,
                    Quat::from_rotation_y(-deg),
                );
            }
        }
        SkyErrand::Survey => {
            for (deg, down) in [(90.0f32, 0.30f32), (210.0, 0.42), (330.0, 0.36)] {
                let at = about(deg, 0.40, down);
                let root = about(deg, 0.26, -0.026);
                let bend = about(deg, 0.30, down * 0.72);
                fast.line(coat, &[root, bend, at], 0.012 * k);
                let (s, c) = deg.to_radians().sin_cos();
                let look = Vec3::new(c, -0.30, s).normalize();
                fast.put(
                    &eyeball().scaled(1.3 * k),
                    at,
                    Quat::from_rotation_arc(Vec3::Z, look),
                );
            }
        }
        SkyErrand::Freight => {
            for (deg, down) in [(70.0f32, 0.16f32), (190.0, 0.22), (310.0, 0.12)] {
                let root = about(deg, 0.32, -0.026);
                let at = about(deg, 0.32, down);
                fast.line(LEAF, &[root, at], 0.009 * k);
                fast.put(
                    &fruit(deg as usize).scaled(k),
                    at,
                    Quat::from_rotation_y(-deg),
                );
            }
        }
        SkyErrand::Idle => {
            let canvas = bell(plan);
            let field = canvas.facets() / CANALS as f32;
            // Astern and to starboard, where the one behind her sees it.
            let turn = canvas.facing(0.5 * canvas.length(), Vec3::new(-0.55, 0.0, -0.84));
            let turn = ((turn / field).floor() + 0.5) * field + 0.3;
            let (at, out) = canvas.at([turn, 0.44 * canvas.length()], 0.006 * k);
            let up = (Vec3::Y - out * out.y).normalize();
            fast.set(&snail().scaled(k), at.to_array(), faced(out, up));
        }
    }
    if errand != SkyErrand::Outing {
        // They come to her tentacles to feed, and drift off and back again.
        for (i, (tentacle, second, from)) in [
            (2usize, false, 1.0f32),
            (3, false, -0.7),
            (2, true, -1.2),
            (6, false, 0.8),
            (7, true, -0.9),
        ]
        .into_iter()
        .enumerate()
        {
            let (at, thick) = super::tentacle_bend(plan, tentacle, second);
            let turn = Quat::from_rotation_y(from);
            // Its mouth is 36 mm ahead of its middle, and just in her skin.
            let back = turn * Vec3::Z * (thick + 0.028 * k);
            free.put(&fish(i).scaled(k), at - back, turn);
        }
    }
    [fast, free]
}

/// A calf of her own kind, its bell's middle at the origin.
fn calf(c: &FloaterColours) -> Work {
    let mut w = Work::new();
    let bell = Coat::like(&c.bell).shade(1.25);
    let margin = Coat::like(&c.margin);
    let [_, light] = tones(c);
    // Three frustums: a dome in few faces.
    for (r, high, y, taper) in [
        (0.098f32, 0.036f32, 0.0f32, 0.16f32),
        (0.083, 0.030, 0.032, 0.36),
        (0.053, 0.016, 0.054, 0.58),
    ] {
        w.drum(bell, [r, high], [0.0, y, 0.0], UPRIGHT, taper);
    }
    w.drum(margin, [0.092, 0.014], [0.0, -0.022, 0.0], UPRIGHT, 0.0);
    let mut lobe = Work::new();
    lobe.block(margin, [0.026, 0.020, 0.040], [0.092, -0.022, 0.0]);
    w.round(&lobe, 10, 0.0);
    let mut spot = Work::new();
    spot.block_turned(
        light,
        [0.010, 0.020, 0.020],
        [0.071, 0.030, 0.0],
        fp4(Quat::from_rotation_z(0.62)),
    );
    w.round(&spot, 5, 0.3);
    let mut arm = Work::new();
    arm.line(
        margin,
        &[
            Vec3::new(0.060, -0.020, 0.0),
            Vec3::new(0.068, -0.090, 0.010),
            Vec3::new(0.052, -0.160, -0.004),
            Vec3::new(0.064, -0.215, 0.008),
        ],
        0.0065,
    );
    w.round(&arm, 6, 0.2);
    w
}

/// Something wrapped in a leaf and tied with a tendril, hung by its top.
fn parcel(i: usize) -> Work {
    let leaf = [LEAF, LIME, LEAF.shade(1.5)][i % 3];
    let mut w = Work::new();
    w.drum(leaf, [0.012, 0.018], [0.0, -0.006, 0.0], UPRIGHT, 0.0)
        .drum(leaf, [0.052, 0.034], [0.0, -0.030, 0.0], UPRIGHT, 0.62)
        .drum(leaf, [0.054, 0.040], [0.0, -0.066, 0.0], UPRIGHT, 0.0)
        .drum(
            leaf,
            [0.053, 0.026],
            [0.0, -0.098, 0.0],
            fp4(Quat::from_rotation_x(PI)),
            0.45,
        );
    let mut tie = Work::new();
    tie.block(PEARL, [0.007, 0.098, 0.007], [0.054, -0.060, 0.0]);
    w.round(&tie, 4, 0.4);
    w.drum(PEARL, [0.0560, 0.008], [0.0, -0.062, 0.0], UPRIGHT, 0.0);
    for s in [-1.0f32, 1.0] {
        w.block_turned(
            leaf.shade(0.7),
            [0.034, 0.006, 0.018],
            [s * 0.022, 0.004, 0.0],
            fp4(Quat::from_rotation_z(s * 0.5)),
        );
    }
    w
}

/// An eye that looks along `+Z`, with a lid that is nearly shut on one side.
fn eyeball() -> Work {
    let mut w = Work::new();
    let turn = along(Vec3::Z);
    w.drum(PEARL, [0.044, 0.028], [0.0; 3], turn, 0.0)
        .drum(PEARL, [0.044, 0.018], [0.0, 0.0, 0.022], turn, 0.34)
        .drum(
            PEARL,
            [0.044, 0.020],
            [0.0, 0.0, -0.023],
            along(Vec3::NEG_Z),
            0.40,
        )
        .drum(LIME, [0.022, 0.008], [0.0, 0.0, 0.031], turn, 0.0)
        .block(INK, [0.008, 0.030, 0.008], [0.0, 0.0, 0.034])
        .block_turned(
            PLUM,
            [0.074, 0.020, 0.052],
            [0.0, 0.036, 0.004],
            fp4(Quat::from_rotation_x(0.20)),
        );
    w
}

/// A bunch of round fruit under two leaves, hung by its top.
fn fruit(i: usize) -> Work {
    let mut w = Work::new();
    let ripe = [CORAL, PLUM, SAND][i / 60 % 3];
    let mut one = Work::new();
    one.drum(ripe, [0.030, 0.020], [0.0, 0.010, 0.0], UPRIGHT, 0.42)
        .drum(
            ripe,
            [0.030, 0.020],
            [0.0, -0.010, 0.0],
            fp4(Quat::from_rotation_x(PI)),
            0.42,
        )
        .drum(INK, [0.005, 0.004], [0.0, -0.021, 0.0], UPRIGHT, 0.0);
    for (n, r, y) in [
        (3usize, 0.030f32, -0.030f32),
        (3, 0.034, -0.066),
        (1, 0.0, -0.104),
    ] {
        for j in 0..n {
            let a = TAU * j as f32 / n as f32 + y * 20.0;
            w.put(&one, Vec3::new(r * a.cos(), y, r * a.sin()), Quat::IDENTITY);
        }
    }
    w.drum(LEAF, [0.007, 0.080], [0.0, -0.036, 0.0], UPRIGHT, 0.0);
    for s in [-1.0f32, 1.0] {
        w.stump(
            LEAF,
            [0.076, 0.010, 0.040],
            [s * 0.036, -0.004, 0.0],
            fp4(Quat::from_rotation_z(-s * 0.35)),
            0.5,
        );
    }
    w
}

/// A little fish that looks along `+Z`.
fn fish(i: usize) -> Work {
    let [body, band] = [[CORAL, PEARL], [SAND, INK], [PEARL, CORAL]][i % 3];
    let mut w = Work::new();
    // Two wedges, broad side out, and a tail.
    w.stump(
        body,
        [0.014, 0.034, 0.038],
        [0.0, 0.0, 0.017],
        along(Vec3::Z),
        0.55,
    )
    .stump(
        body,
        [0.014, 0.040, 0.038],
        [0.0, 0.0, -0.022],
        along(Vec3::NEG_Z),
        0.62,
    )
    .block(band, [0.0155, 0.036, 0.008], [0.0, 0.0, 0.004])
    .block(INK, [0.0145, 0.006, 0.006], [0.0, 0.006, 0.024]);
    for s in [-1.0f32, 1.0] {
        w.block_turned(
            band,
            [0.004, 0.012, 0.028],
            [0.0, s * 0.010, -0.050],
            fp4(Quat::from_rotation_x(s * 0.6)),
        );
    }
    w.block_turned(
        band,
        [0.004, 0.018, 0.022],
        [0.0, 0.020, -0.002],
        fp4(Quat::from_rotation_x(0.45)),
    );
    w
}

/// A snail that looks along `+Z` and stands on `y = 0`, its shell a whorl.
fn snail() -> Work {
    let mut w = Work::new();
    w.block(SAND, [0.030, 0.020, 0.124], [0.0, 0.0, 0.004])
        .stump(
            SAND,
            [0.026, 0.040, 0.026],
            [0.0, 0.020, 0.064],
            fp4(Quat::from_rotation_x(0.5)),
            0.2,
        );
    let side = along(Vec3::X);
    for (r, wide, y, z, coat) in [
        (0.050f32, 0.034f32, 0.046f32, -0.010f32, CORAL),
        (0.036, 0.046, 0.048, -0.007, PEARL),
        (0.023, 0.056, 0.050, -0.004, CORAL),
        (0.010, 0.064, 0.051, -0.003, PEARL),
    ] {
        w.drum(coat, [r, wide], [0.0, y, z], side, 0.0);
    }
    for s in [-1.0f32, 1.0] {
        let foot = Vec3::new(s * 0.007, 0.034, 0.074);
        let tip = Vec3::new(s * 0.017, 0.066, 0.092);
        w.rod(SAND, foot.to_array(), tip.to_array(), 0.0034, 0.0)
            .block(INK, [0.011, 0.011, 0.011], tip.to_array());
    }
    w
}
