//! All that is drawn about the Zeppelin's cars: the bars of her windows, a
//! box of geraniums under the bridge's, the ladders to her engine cars, the
//! lacing at her fins, and the walk under her keel from the control car
//! aft, where the goods of her errand stand in the open.
//!
//! Measures are the prototype's metres times `k`.

use std::f32::consts::{FRAC_PI_2, PI};

use bevy::math::{Mat3, Quat, Vec3};

use crate::seeded_defaults::OrnatenessTier;

use super::super::super::craftwork::{
    Coat, Work, device, faced, fp4, load, ropework, sky_loads, stock,
};
use super::super::canvas::Canvas;
use super::super::kit::{SkyErrand, SkyKit};
use super::super::{AirshipColours, HullPlan};
use super::{car, engines, livery, tail};

/// The keel walk: from inside the car's tail to well before the first
/// engine cars (shares of her length), its half breadth, how far under the
/// car's axis its floor is, and its rail's height (m, prototype frame).
const WALK: [f32; 2] = [0.205, 0.455];
const WALK_HALF: f32 = 0.078;
const WALK_DROP: f32 = 0.066;
const RAIL: f32 = 0.066;
/// How far what stands on it is let into its floor.
const BEDDED: f32 = 0.004;

const LEAF: Coat = Coat::new([0.07, 0.22, 0.05], 0.90);
const BLOOM: Coat = Coat::new([0.72, 0.05, 0.06], 0.70);

/// What her fittings are drawn from.
pub(super) struct Fit<'a> {
    pub(super) plan: &'a HullPlan,
    pub(super) kit: &'a SkyKit,
    pub(super) c: &'a AirshipColours,
    pub(super) ornateness: OrnatenessTier,
}

/// Her fittings in two drawings: what belongs to the ship, what is stowed.
pub(super) fn all(f: &Fit, hull: &Canvas) -> Vec<Work> {
    let mut ship = Work::new();
    windows(&mut ship, f, hull);
    ladders(&mut ship, f);
    lacing(&mut ship, f, hull);
    walk(&mut ship, f);
    let mut goods = Work::new();
    stow(&mut goods, f);
    vec![ship, goods]
}

/// Bars over the lit windows of the car and of the deck, the door, and the
/// flower box.
fn windows(w: &mut Work, f: &Fit, hull: &Canvas) {
    let k = f.plan.len(1.0);
    let skin = car::canvas(f.plan);
    let long = skin.length();
    let bar = Coat::like(&f.c.car).shade(0.5);
    let trim = Coat::like(&f.c.stripe);
    let wood = Coat::like(&f.c.wood);
    for side in [-1.0f32, 1.0] {
        let turn = |on: &Canvas, run: f32, deg: f32| {
            let (s, c) = deg.to_radians().sin_cos();
            on.facing(run, Vec3::new(side * c, s, 0.0))
        };
        for t in [0.115f32, 0.20, 0.30, 0.41, 0.52, 0.63, 0.74] {
            let run = t * long;
            let ends = [turn(&skin, run, 1.0), turn(&skin, run, 36.0)];
            skin.rope(w, bar, [[ends[0], run], [ends[1], run]], 3, 0.0042 * k);
        }
        for (deg, coat) in [(1.0f32, trim), (35.0, bar)] {
            let [a, b] = [0.10 * long, 0.83 * long];
            skin.rope(
                w,
                coat,
                [[turn(&skin, a, deg), a], [turn(&skin, b, deg), b]],
                9,
                0.0048 * k,
            );
        }
        // Geraniums under the saloon's window.
        let run = 0.47 * long;
        let (at, _) = skin.at([turn(&skin, run, -8.0), run], 0.008 * k);
        let turn_out = Quat::from_rotation_y((1.0 - side) * FRAC_PI_2);
        w.put(&geraniums(wood).scaled(k), at, turn_out);
        // The deck's window posts, low on her flank, and the sill under it.
        // Its band is cut by the way along her axis, not along her skin.
        let share = |x: f32| hull.run_at(|p| f.plan.z(x) - p.z);
        for i in 0..7 {
            let run = share(0.222 + 0.136 * i as f32 / 6.0);
            let ends = [turn(hull, run, -46.0), turn(hull, run, -30.0)];
            hull.rope(w, bar, [[ends[0], run], [ends[1], run]], 3, 0.0044 * k);
        }
        for deg in [-46.0f32, -30.0] {
            let [a, b] = [0.215, 0.365].map(share);
            hull.rope(
                w,
                trim,
                [[turn(hull, a, deg), a], [turn(hull, b, deg), b]],
                6,
                0.0050 * k,
            );
        }
    }
}

/// A box of geraniums that lean out to `+X`.
fn geraniums(wood: Coat) -> Work {
    let mut w = Work::new();
    w.block(wood, [0.024, 0.020, 0.120], [0.0; 3]);
    let tilt = faced(Vec3::new(0.5, 1.0, 0.0).normalize(), Vec3::Z);
    for (i, sway) in [0.004f32, -0.003, 0.005, 0.0, -0.004]
        .into_iter()
        .enumerate()
    {
        let p = Vec3::new(0.004, 0.016 + sway * 0.6, (i as f32 - 2.0) * 0.024);
        w.stump(LEAF, [0.024, 0.018, 0.024], p.to_array(), tilt, 0.4);
        let head = p + Vec3::new(0.005, 0.009, 0.003);
        let bloom = [BLOOM, stock::LIME][i % 2];
        w.drum(bloom, [0.0085, 0.010], head.to_array(), tilt, 0.35);
    }
    w
}

/// From every engine car a ladder up into her, louvres on its cheeks and a
/// pipe out of its back.
fn ladders(w: &mut Work, f: &Fit) {
    let k = f.plan.len(1.0);
    let steel = Coat::like(&f.c.metal);
    let dark = Coat::like(&f.c.dark);
    let mut louvres = Work::new();
    for i in 0..3 {
        let z = -0.075 - 0.024 * i as f32;
        louvres.block(dark, [0.008 * k, 0.026 * k, 0.010 * k], [0.0, 0.0, z * k]);
    }
    for x in engines::ENGINE_X {
        // The same ladder to either side: it stands along its own Y.
        let mut ladder = Work::new();
        for side in [1.0f32, -1.0] {
            let (zf, cx, cy) = engines::nacelle_axis(f.plan, x, side, engines::ENGINE_DEG);
            let axis = Vec3::new(cx, cy, zf);
            let z = zf - 0.115 * k;
            let foot = Vec3::new(cx, cy + engines::NACELLE_R * 0.8 * k, z);
            let a = (engines::ENGINE_DEG * 0.35).to_radians();
            let r = f.plan.radius(f.plan.x(z)) - 0.008 * k;
            let head = Vec3::new(side * r * a.cos(), r * a.sin(), z);
            if ladder.is_empty() {
                let half = Vec3::Z * 0.017 * k;
                let long = Vec3::Y * foot.distance(head);
                for s in [-1.0f32, 1.0] {
                    let run = [half * s, long + half * s].map(|p| p.to_array());
                    ladder.bar(steel, run[0], run[1], 0.0066 * k);
                }
                for i in 0..5 {
                    let p = long * (0.12 + 0.19 * i as f32);
                    let rung = [p - half, p + half].map(|p| p.to_array());
                    ladder.bar(steel, rung[0], rung[1], 0.0060 * k);
                }
            }
            let up = (head - foot).normalize();
            let stand = Mat3::from_cols(up.cross(Vec3::Z), up, Vec3::Z);
            w.put(&ladder, foot, Quat::from_mat3(&stand));
            let cheek = Vec3::new(side * engines::NACELLE_R * 0.98, 0.010, 0.0) * k;
            w.put(&louvres, axis + cheek, Quat::IDENTITY);
            let root = axis + Vec3::new(-side * 0.020, 0.030, -0.135) * k;
            let mouth = root + Vec3::new(-side * 0.006, 0.030, -0.042) * k;
            w.rod(dark, root.to_array(), mouth.to_array(), 0.0085 * k, 0.0);
        }
    }
}

/// Lacing along the root of every fin, and the mooring line in a bight from
/// her nose to the car's.
fn lacing(w: &mut Work, f: &Fit, hull: &Canvas) {
    let k = f.plan.len(1.0);
    let long = hull.length();
    let lace = Coat::like(&f.c.stripe);
    for dir in tail::FINS {
        let out = Vec3::new(dir[0], dir[1], 0.0);
        let runs = [0.80f32, 0.945]
            .map(|x| hull.run_at(|p| f.plan.z(x) - p.z))
            .map(|r| r.min(long));
        for s in [-1.0f32, 1.0] {
            let at = |run: f32| {
                let off = 0.040 * k / hull.radius(run).max(0.05 * k);
                hull.facing(run, Quat::from_rotation_z(s * off) * out)
            };
            hull.rope(
                w,
                lace,
                [[at(runs[0]), runs[0]], [at(runs[1]), runs[1]]],
                4,
                0.0052 * k,
            );
        }
    }
    let (zf, cy) = car::axis(f.plan);
    let nose = Vec3::new(0.0, -0.030 * k, f.plan.z(0.0) - 0.006 * k);
    let bow = Vec3::new(0.0, cy + 0.030 * k, zf - 0.010 * k);
    w.line(
        stock::HEMP,
        &ropework::slack(nose, bow, 0.050 * k, 6),
        0.0050 * k,
    );
}

/// The point `x` across and `t` of the way aft on the walk's floor.
fn on_walk(f: &Fit, x: f32, t: f32) -> Vec3 {
    let k = f.plan.len(1.0);
    let (_, cy) = car::axis(f.plan);
    Vec3::new(
        x * k,
        cy - WALK_DROP * k,
        f.plan.z(WALK[0] + (WALK[1] - WALK[0]) * t),
    )
}

/// Her belly over the point `x` across at `z`, a hair inside the cloth.
fn belly(f: &Fit, x: f32, z: f32) -> Vec3 {
    let r = f.plan.radius(f.plan.x(z));
    Vec3::new(
        x,
        -(r * r - x * x).max(0.0).sqrt() + 0.006 * f.plan.len(1.0),
        z,
    )
}

/// The keel walk: duckboards on two bearers, hung from her keel, a rail to
/// either side with cloth laced to it, and a lifebelt at the end.
fn walk(w: &mut Work, f: &Fit) {
    let k = f.plan.len(1.0);
    let body = Coat::like(&f.c.car);
    let dark = body.shade(0.5);
    let trim = Coat::like(&f.c.stripe);
    let pale = Coat::new([0.50, 0.35, 0.20], 0.80);
    let [strong, light] = livery::pair(f.kit.mood);
    let at = |x: f32, t: f32| on_walk(f, x, t);
    let up = Vec3::Y * RAIL * k;
    let edge = WALK_HALF - 0.006;
    let long = (at(0.0, 0.0) - at(0.0, 1.0)).z;
    for s in [-1.0f32, 1.0] {
        let bearer = at(s * (WALK_HALF - 0.005), 0.5) - Vec3::Y * 0.015 * k;
        w.block(dark, [0.012 * k, 0.018 * k, long], bearer.to_array());
    }
    const BOARDS: usize = 15;
    for i in 0..BOARDS {
        let p = at(0.0, (i as f32 + 0.5) / BOARDS as f32) - Vec3::Y * 0.005 * k;
        let deep = long / BOARDS as f32 * 0.82;
        w.block(pale, [2.0 * WALK_HALF * k, 0.010 * k, deep], p.to_array());
    }
    for s in [-1.0f32, 1.0] {
        // Every hanger is a post of the rail and goes on up into her.
        for t in [0.18f32, 0.45, 0.72, 0.985] {
            let foot = at(s * edge, t);
            let head = belly(f, s * edge * k, foot.z);
            w.line(dark, &[foot - Vec3::Y * 0.010 * k, head], 0.0048 * k);
        }
        let run = [at(s * edge, 0.10), at(s * edge, 0.985)];
        w.line(trim, &run.map(|p| p + up), 0.0066 * k);
        w.line(dark, &run.map(|p| p + up * 0.5), 0.0034 * k);
        // Cloths over the rail, a colour each.
        for (i, t) in [0.315f32, 0.585, 0.855].into_iter().enumerate() {
            let p = at(s * edge, t) + up * 0.62 + Vec3::X * s * 0.008 * k;
            w.block(
                [strong, light][i % 2],
                [0.006 * k, RAIL * 0.86 * k, long * 0.16],
                p.to_array(),
            );
        }
        // The middle one has her figure.
        let p = at(s * edge, 0.585) + up * 0.62 + Vec3::X * s * 0.0135 * k;
        w.put(
            &device::figure(f.kit.mood, strong, 0.026 * k),
            p,
            Quat::from_rotation_y(s * FRAC_PI_2),
        );
    }
    // The end rail, and the belt on it.
    let ends = [at(-edge, 0.985) + up, at(edge, 0.985) + up];
    w.line(trim, &ends, 0.0066 * k);
    if f.ornateness != OrnatenessTier::Plain {
        let p = at(0.0, 0.985) + up * 0.50 - Vec3::Z * 0.010 * k;
        w.set(
            &belt(strong).scaled(k),
            p.to_array(),
            fp4(Quat::from_rotation_y(PI)),
        );
    }
    if f.ornateness == OrnatenessTier::Ornate {
        // Flags from hanger to hanger, the same string to either side.
        let [a, b] = [0.18, 0.985].map(|t| at(0.0, t) + up * 1.75);
        let coats = [strong, light, stock::LIME];
        let flags = sky_loads::bunting(&coats, a, b, 0.016 * k, 9, Vec3::X);
        for s in [-1.0f32, 1.0] {
            w.put(&flags, Vec3::X * s * edge * k, Quat::IDENTITY);
        }
    }
}

/// A lifebelt, `strong` and white by quarters, flat to `+Z`.
fn belt(strong: Coat) -> Work {
    let mut w = Work::new();
    w.annulus(stock::LIME, [0.026, 0.012, 0.010], 12, 0.0);
    let mut band = Work::new();
    band.block(strong, [0.014, 0.012, 0.0125], [0.0, 0.026, 0.0]);
    w.dialled(&band, 4);
    w
}

/// The goods of her errand along the walk.
fn stow(w: &mut Work, f: &Fit) {
    let k = f.plan.len(1.0);
    let [strong, light] = livery::pair(f.kit.mood);
    let wood = Coat::new([0.30, 0.17, 0.08], 0.80);
    let hide = Coat::new([0.34, 0.15, 0.05], 0.60);
    let boards = load::Kit {
        wood,
        pale: Coat::new([0.50, 0.35, 0.20], 0.80),
        dark: stock::SHADE,
        cloth: stock::LIME,
    };
    let mut put = |what: Work, [x, t]: [f32; 2], turn: f32, by: f32| {
        w.put(
            &what.scaled(k * by),
            on_walk(f, x, t) - Vec3::Y * BEDDED * k,
            Quat::from_rotation_y(turn),
        );
    };
    match f.kit.errand {
        // A cruise: the trunks of those aboard, tea, and somebody's dog.
        SkyErrand::Outing => {
            put(
                sky_loads::luggage(hide, strong),
                [0.030, 0.26],
                FRAC_PI_2,
                0.62,
            );
            put(
                sky_loads::tea_table(light, stock::LIME),
                [0.004, 0.58],
                0.4,
                0.62,
            );
            put(sky_loads::dog(strong), [0.0, 0.84], PI, 0.72);
        }
        // The air mail, and the horn that says so.
        SkyErrand::Post => {
            put(sky_loads::mail_sack(strong), [-0.028, 0.24], 2.4, 0.70);
            put(sky_loads::mail_sack(light), [0.030, 0.36], 0.6, 0.66);
            put(sky_loads::parcels(strong), [0.0, 0.62], FRAC_PI_2, 0.62);
        }
        // A survey: the camera, the glass, the charts.
        SkyErrand::Survey => {
            put(sky_loads::charts(wood), [0.0, 0.24], 0.0, 0.62);
            put(sky_loads::camera(wood), [0.0, 0.52], 0.0, 0.68);
            put(sky_loads::telescope(wood), [0.0, 0.84], PI, 0.60);
        }
        // Freight for a farm where no road goes.
        SkyErrand::Freight => {
            put(load::barrel(&boards), [0.024, 0.24], 0.0, 0.56);
            put(load::crate_of_fruit(&boards), [0.0, 0.46], FRAC_PI_2, 0.56);
            put(load::herbs(0.10), [-0.034, 0.66], 0.4, 0.9);
            put(load::herbs(0.08), [0.030, 0.72], 1.6, 0.9);
            put(load::goose(), [0.0, 0.88], PI, 0.66);
        }
        // Nothing today: the crew's washing is out under the walk's rail,
        // the lines are coiled, and the cat has the sunny end.
        SkyErrand::Idle => {
            put(ropework::coil(0.036, 1.0), [0.026, 0.24], 0.0, 1.0);
            put(load::herbs(0.08), [-0.036, 0.30], 0.4, 0.8);
            put(sky_loads::cat_bed(strong), [0.0, 0.86], 0.4, 0.62);
        }
    }
    if f.kit.errand == SkyErrand::Post {
        // The horn hangs over the end rail, where the next place sees it.
        let rail = on_walk(f, 0.0, 0.985) + Vec3::new(0.0, RAIL, -0.012) * k;
        w.put(
            &sky_loads::post_horn().scaled(0.62 * k),
            rail,
            Quat::IDENTITY,
        );
    }
    if f.kit.errand == SkyErrand::Idle {
        let line = [0.45f32, 0.72].map(|t| on_walk(f, 0.0, t) + Vec3::Y * 0.128 * k);
        w.put(
            &load::washing(line[0], line[1], 0.010 * k, 0.50 * k),
            Vec3::ZERO,
            Quat::IDENTITY,
        );
        for p in line {
            w.line(stock::HEMP, &[p, belly(f, 0.0, p.z)], 0.0040 * k);
        }
    }
}
