//! Her stem and stern posts: the two that carry on where her planking ends
//! and say from whose shore she comes.
//!
//! Every longship has them, for a double-ender without her posts is a bowl.
//! A Plain one's run up into a carved spiral at both ends. From Adorned on the
//! stem bears the head of a beast - a serpent on a Norse ship, a swan on a
//! fae one, a ram on a knight's - and the stern its tail. A galley has a
//! volute before and a fan of curved planks, the aphlaston, over her helm.

use std::f32::consts::TAU;

use bevy::math::{Quat, Vec3};

use crate::pds::generator::Generator;
use crate::pds::texture::SovereignMaterialSettings;
use crate::pds::types::Fp3;
use crate::seeded_defaults::OrnatenessTier;

use super::super::super::common::{id_quat, prim, sweep};
use super::super::super::craftwork::{Coat, UPRIGHT, Work, along, fp4, stock};
use super::super::dim;
use super::super::profile::HullProfile;
use super::{Fit, Folk};

/// How much narrower a post is than it is deep.
const NARROW: f32 = 0.60;

/// A station of a post past the end of her: how far out from it, how high
/// over it, and half its depth.
type Reach = [f32; 3];

/// The end of her on `way` (+1 the stem, -1 the stern): where the posts leave
/// her planking.
fn end(hull: &HullProfile, way: f32) -> Vec3 {
    Vec3::new(0.0, hull.sheer_at(0.5), way * hull.loa * 0.5)
}

/// A post on `way`: up her end from under water, then through `reach`.
fn post(
    hull: &HullProfile,
    way: f32,
    reach: &[Reach],
    k: f32,
    m: &SovereignMaterialSettings,
) -> Generator {
    let at = end(hull, way);
    let mut path: Vec<([f32; 3], f32)> = [(0.365f32, 0.017f32), (0.43, 0.022), (0.478, 0.030)]
        .into_iter()
        .map(|(zf, r)| {
            let z = way * zf * hull.loa;
            ([0.0, hull.keel_at(z) - 0.004 * k, z], r * k)
        })
        .collect();
    path.extend(
        reach
            .iter()
            .map(|&[out, up, r]| ([0.0, at.y + up, at.z + way * out], r)),
    );
    // The smallest of her would taper below what the sanitiser leaves alone.
    for (_, r) in &mut path {
        *r = dim(*r);
    }
    let mut node = prim(sweep(&path, 9, 3, m.clone()), [0.0; 3], id_quat());
    node.transform.scale = Fp3([NARROW, 1.0, 1.0]);
    node
}

/// The stations of a carved spiral of `size`, and its eye.
fn spiral(size: f32) -> (Vec<Reach>, [f32; 2]) {
    let mut run = vec![
        [0.030, 0.040, 0.036],
        [0.074, 0.150, 0.036],
        [0.098, 0.260, 0.034],
    ];
    let (eye, wide) = ([0.010, 0.350], 0.092);
    run.extend((0..9).map(|i| {
        let a = -0.05 + i as f32 * 0.80;
        let r = wide * (1.0 - 0.105 * i as f32);
        [
            eye[0] + r * a.cos(),
            eye[1] + r * a.sin(),
            0.033 - 0.0022 * i as f32,
        ]
    }));
    let run = run.into_iter().map(|p| p.map(|v| v * size)).collect();
    (run, eye.map(|v| v * size))
}

/// A boss on both cheeks of a post at `eye` past the end of her on `way`.
fn boss(w: &mut Work, hull: &HullProfile, way: f32, eye: [f32; 2], coat: Coat, k: f32) {
    let at = end(hull, way) + Vec3::new(0.0, eye[1], way * eye[0]);
    let across = along(Vec3::X);
    w.drum(coat, [0.026 * k, 0.046 * k], at.to_array(), across, 0.0)
        .drum(
            stock::SHADE,
            [0.011 * k, 0.054 * k],
            at.to_array(),
            across,
            0.0,
        );
}

/// Both her posts.
pub(super) fn posts(kids: &mut Vec<Generator>, w: &mut Work, f: &Fit) {
    let (hull, k) = (f.hull, f.k);
    let beast = f.ornateness != OrnatenessTier::Plain;
    let carved = |size: f32| spiral(size * k);
    let timber = &f.c.rail;
    match f.kind.folk {
        Folk::Classical => {
            let (run, eye) = carved(1.0);
            kids.push(post(hull, 1.0, &run, k, timber));
            boss(w, hull, 1.0, eye, f.p.gilt, k);
            aphlaston(kids, w, f);
        }
        Folk::Norse if beast => serpent(kids, w, f),
        Folk::Fey if beast => swan(kids, w, f),
        Folk::Knightly if beast => {
            ram(kids, w, f);
            let (run, eye) = carved(0.85);
            kids.push(post(hull, -1.0, &run, k, &f.p.carved));
            boss(w, hull, -1.0, eye, f.p.gilt, k);
        }
        _ => {
            for (way, size) in [(1.0f32, 1.0f32), (-1.0, 0.85)] {
                let (run, eye) = carved(size);
                kids.push(post(hull, way, &run, k, timber));
                boss(w, hull, way, eye, f.p.gilt, k);
            }
        }
    }
}

/// How large her beast's head is drawn: a head's own unit over the length.
fn unit(hull: &HullProfile) -> f32 {
    hull.loa * 0.170
}

fn grown(run: &[Reach], u: f32) -> Vec<Reach> {
    run.iter().map(|p| p.map(|v| v * u)).collect()
}

/// Upright spikes down the outer side of a neck, from station to station of
/// `run`: a mane, a crest, the plates of a dragon.
fn crest(w: &mut Work, at: Vec3, way: f32, run: &[Reach], coat: Coat, u: f32) {
    for pair in run.windows(2) {
        let [a, b] = [pair[0], pair[1]];
        let go = Vec3::new(0.0, b[1] - a[1], way * (b[0] - a[0]));
        // The back of the neck is on her side of it.
        let back = go.cross(Vec3::X * way).normalize_or(Vec3::Y);
        for t in [0.25f32, 0.75] {
            let mid = Vec3::new(0.0, a[1] + go.y * t, way * a[0] + go.z * t);
            let r = a[2] + (b[2] - a[2]) * t;
            let foot = at + mid + back * (r + 0.030 * u);
            w.stump(
                coat,
                [0.040 * u, 0.110 * u, 0.115 * u],
                foot.to_array(),
                along_flat(back),
                0.85,
            );
        }
    }
}

/// The turn that stands a piece's Y along `up`, a way in the plane of her
/// keel, with its X still athwart her.
fn along_flat(up: Vec3) -> crate::pds::types::Fp4 {
    fp4(Quat::from_rotation_x(up.z.atan2(up.y)))
}

/// The serpent: a neck that rears and arches, jaws agape, a tail in a coil.
fn serpent(kids: &mut Vec<Generator>, w: &mut Work, f: &Fit) {
    let (hull, k) = (f.hull, f.k);
    let u = unit(hull);
    let at = end(hull, 1.0);
    let neck: [Reach; 11] = [
        [0.075, 0.09, 0.080],
        [0.200, 0.30, 0.092],
        [0.240, 0.56, 0.088],
        [0.180, 0.82, 0.080],
        [0.160, 1.02, 0.078],
        [0.270, 1.19, 0.090],
        [0.460, 1.22, 0.108],
        [0.640, 1.13, 0.092],
        [0.820, 1.06, 0.064],
        [0.960, 1.08, 0.048],
        [1.030, 1.16, 0.026],
    ];
    let scale = &f.c.scale;
    kids.push(post(hull, 1.0, &grown(&neck, u), k, scale));
    let p = |out: f32, up: f32| at + Vec3::new(0.0, up, out) * u;
    let jaw: Vec<([f32; 3], f32)> = [
        [0.36f32, 1.12, 0.050],
        [0.56, 0.97, 0.052],
        [0.74, 0.88, 0.040],
        [0.92, 0.90, 0.022],
    ]
    .iter()
    .map(|&[z, y, r]| (p(z, y).to_array(), (r * u).max(0.011)))
    .collect();
    let mut node = prim(sweep(&jaw, 8, 3, scale.clone()), [0.0; 3], id_quat());
    node.transform.scale = Fp3([0.70, 1.0, 1.0]);
    kids.push(node);
    // The tongue, forked, and the teeth of either jaw.
    let red = Coat::new([0.62, 0.06, 0.05], 0.6);
    w.line(
        red,
        &[p(0.56, 1.02), p(0.84, 0.98), p(1.02, 1.03)],
        0.016 * u,
    );
    for side in [-1.0f32, 1.0] {
        let tip = p(1.16, 1.00) + Vec3::X * side * 0.05 * u;
        w.line(red, &[p(1.01, 1.03), tip], 0.011 * u);
        for i in 0..4 {
            let out = 0.66 + 0.085 * i as f32;
            let x = Vec3::X * side * 0.030 * u;
            let down = Quat::from_rotation_x(std::f32::consts::PI);
            let fang = [0.022 * u, 0.075 * u, 0.026 * u];
            w.stump(
                stock::LIME,
                fang,
                (p(out, 1.005) + x).to_array(),
                fp4(down),
                0.8,
            );
            if i > 0 {
                let y = 0.915 - 0.010 * i as f32;
                let low = (p(out, y) + x * (0.80 - 0.15 * i as f32)).to_array();
                w.stump(stock::LIME, fang, low, UPRIGHT, 0.8);
            }
        }
        // Brow, eye and horn.
        let eye = p(0.56, 1.235) + Vec3::X * side * 0.052 * u;
        let across = along(Vec3::X * side);
        w.drum(
            f.p.gilt,
            [0.046 * u, 0.030 * u],
            eye.to_array(),
            across,
            0.0,
        )
        .drum(f.p.eye, [0.034 * u, 0.044 * u], eye.to_array(), across, 0.3)
        .drum(
            stock::SHADE,
            [0.015 * u, 0.056 * u],
            eye.to_array(),
            across,
            0.0,
        );
        let horn = [
            [0.40f32, 1.30, 0.045, 0.034],
            [0.26, 1.42, 0.075, 0.028],
            [0.06, 1.47, 0.100, 0.018],
            [-0.10, 1.41, 0.120, 0.007],
        ]
        .map(|[z, y, x, r]| {
            let q = p(z, y) + Vec3::X * side * x * u;
            [q.x, q.y, q.z, r * u]
        });
        w.cane(f.p.horn, &horn);
    }
    crest(w, at, 1.0, &grown(&neck[..6], u), f.p.gilt, u);
    // The tail: a coil that ends in a barb.
    let (run, eye) = spiral(1.0 * k);
    kids.push(post(hull, -1.0, &run, k, scale));
    crest(w, end(hull, -1.0), -1.0, &run[..6], f.p.gilt, u * 0.8);
    boss(w, hull, -1.0, eye, f.p.gilt, k);
}

/// The swan: a long white neck, a crown, wings half raised along her bows and
/// a fan of a tail.
fn swan(kids: &mut Vec<Generator>, w: &mut Work, f: &Fit) {
    let (hull, k) = (f.hull, f.k);
    let u = unit(hull);
    let white = &f.p.feather;
    let feather = Coat::like(white);
    let at = end(hull, 1.0);
    let neck: [Reach; 11] = [
        [0.070, 0.09, 0.085],
        [0.215, 0.26, 0.108],
        [0.285, 0.48, 0.104],
        [0.215, 0.71, 0.074],
        [0.075, 0.92, 0.054],
        [0.010, 1.13, 0.048],
        [0.070, 1.32, 0.050],
        [0.220, 1.39, 0.066],
        [0.360, 1.33, 0.064],
        [0.450, 1.25, 0.044],
        [0.505, 1.20, 0.026],
    ];
    kids.push(post(hull, 1.0, &grown(&neck, u), k, white));
    let p = |out: f32, up: f32| at + Vec3::new(0.0, up, out) * u;
    let bill = Coat::new([0.80, 0.33, 0.06], 0.55);
    let [a, b] = [p(0.41, 1.275), p(0.68, 1.09)];
    w.rod(bill, a.to_array(), b.to_array(), 0.040 * u, 0.55)
        .rod(
            stock::SHADE,
            p(0.36, 1.31).to_array(),
            a.to_array(),
            0.047 * u,
            0.0,
        );
    // A crown for a queen of birds.
    let tilt = Quat::from_rotation_x(0.35);
    let mut crown = Work::new();
    crown.drum(f.p.gilt, [0.058 * u, 0.045 * u], [0.0; 3], UPRIGHT, 0.0);
    let mut spike = Work::new();
    let at_rim = [0.050 * u, 0.055 * u, 0.0];
    spike.stump(
        f.p.gilt,
        [0.016 * u, 0.095 * u, 0.030 * u],
        at_rim,
        UPRIGHT,
        0.7,
    );
    crown.round(&spike, 6, 0.0);
    w.put(&crown, p(0.215, 1.475), tilt);
    let long = |n: usize| [1.0f32, 0.98, 0.92, 0.82, 0.68, 0.52][n];
    for side in [-1.0f32, 1.0] {
        let eye = p(0.335, 1.36) + Vec3::X * side * 0.036 * u;
        let across = along(Vec3::X * side);
        w.drum(
            stock::SHADE,
            [0.017 * u, 0.022 * u],
            eye.to_array(),
            across,
            0.0,
        );
        // Her wing: feathers fanned from the bow, lying on the gunwale.
        for i in 0..6 {
            let z = (0.452 - 0.021 * i as f32) * hull.loa;
            let x = hull.half_beam_at(z) + (0.012 + 0.0025 * i as f32) * k;
            let foot = Vec3::new(side * x, hull.sheer_z(z) - 0.030 * k, z);
            let lift = 0.86 - 0.115 * i as f32;
            let way = Vec3::new(side * 0.16, lift, -1.0).normalize();
            let size = [0.38 * k * long(i), 0.060 * k];
            plume(w, feather, foot, way, Vec3::X * side, size);
        }
    }
    // The tail, short and cocked.
    let run = grown(
        &[
            [0.10, 0.10, 0.075],
            [0.23, 0.24, 0.052],
            [0.33, 0.37, 0.026],
        ],
        u,
    );
    kids.push(post(hull, -1.0, &run, k, white));
    let root = end(hull, -1.0) + Vec3::new(0.0, 0.26 * u, -0.22 * u);
    for i in -2i32..=2 {
        let a = i as f32 * 0.34;
        let way = Vec3::new(a.sin(), 0.95 * a.cos(), -0.75 * a.cos()).normalize();
        let face = Vec3::new(0.0, 0.62, 0.78);
        let size = [0.250 * k - 0.024 * k * i.abs() as f32, 0.062 * k];
        plume(w, feather, root, way, face, size);
    }
}

/// One feather of `[long, wide]` from `foot` along `way`, its flat to `face`,
/// with a quill.
fn plume(w: &mut Work, coat: Coat, foot: Vec3, way: Vec3, face: Vec3, [long, wide]: [f32; 2]) {
    let h = wide / 2.0;
    let outline = [
        [-h * 0.55, 0.0],
        [h * 0.55, 0.0],
        [h, long * 0.55],
        [h * 0.72, long * 0.90],
        [0.0, long],
        [-h * 0.85, long * 0.86],
        [-h, long * 0.50],
    ];
    let turn = super::super::super::craftwork::faced(way, face);
    w.sheet_turned(coat, &outline, foot.to_array(), turn);
    let tip = foot + way * long * 0.93;
    w.strip(coat, [foot, tip], [0.010, 0.007], face);
}

/// The ram: a strong neck, a bowed head and two great horns.
fn ram(kids: &mut Vec<Generator>, w: &mut Work, f: &Fit) {
    let (hull, k) = (f.hull, f.k);
    let u = unit(hull);
    let at = end(hull, 1.0);
    let neck: [Reach; 9] = [
        [0.075, 0.09, 0.090],
        [0.190, 0.29, 0.110],
        [0.215, 0.52, 0.118],
        [0.205, 0.75, 0.120],
        [0.290, 0.94, 0.128],
        [0.440, 0.98, 0.122],
        [0.580, 0.88, 0.098],
        [0.685, 0.76, 0.076],
        [0.735, 0.68, 0.050],
    ];
    kids.push(post(hull, 1.0, &grown(&neck, u), k, &f.p.carved));
    let p = |out: f32, up: f32, x: f32| at + Vec3::new(x, up, out) * u;
    for side in [-1.0f32, 1.0] {
        // Out of his brow, up, round behind the ear and forward again.
        let brow = p(0.300, 1.020, side * 0.040);
        let root = [brow.x, brow.y, brow.z, 0.062 * u];
        let horn: Vec<[f32; 4]> = std::iter::once(root)
            .chain((0..11).map(|i| {
                let t = i as f32;
                let a = 1.75 + t * 0.62;
                let r = 0.200 * (1.0 - 0.052 * t);
                let x = side * (0.060 + 0.017 * t);
                let q = p(0.285 + r * a.cos(), 0.955 + r * a.sin(), x);
                [q.x, q.y, q.z, (0.066 - 0.0052 * t) * u]
            }))
            .collect();
        w.cane(f.p.gilt, &horn);
        let eye = p(0.525, 0.965, side * 0.064);
        let across = along(Vec3::X * side);
        w.drum(f.p.eye, [0.026 * u, 0.026 * u], eye.to_array(), across, 0.0)
            .drum(
                stock::SHADE,
                [0.012 * u, 0.034 * u],
                eye.to_array(),
                across,
                0.0,
            );
        let nose = p(0.722, 0.735, side * 0.030);
        w.drum(
            stock::SHADE,
            [0.014 * u, 0.030 * u],
            nose.to_array(),
            across,
            0.0,
        );
    }
    // A collar with a ring, for he is a tame one.
    let round = along(Vec3::new(0.0, 1.0, 0.05));
    let collar = p(0.213, 0.60, 0.0);
    w.drum(
        f.p.shield,
        [0.128 * u, 0.050 * u],
        collar.to_array(),
        round,
        0.0,
    );
}

/// A galley's stern: planks that spring from the post and curl forward over
/// the helm, with a boss where they part.
fn aphlaston(kids: &mut Vec<Generator>, w: &mut Work, f: &Fit) {
    let (hull, k) = (f.hull, f.k);
    let run: Vec<Reach> = [
        [0.040f32, 0.050, 0.036],
        [0.095, 0.150, 0.036],
        [0.120, 0.260, 0.030],
        [0.100, 0.350, 0.022],
    ]
    .iter()
    .map(|p| p.map(|v| v * k))
    .collect();
    kids.push(post(hull, -1.0, &run, k, &f.c.rail));
    let at = end(hull, -1.0);
    for i in 0..5 {
        let t = i as f32;
        // Each springs higher and curls less far than the one before it.
        let (from, r) = (0.215 + 0.022 * t, 0.150 + 0.030 * t);
        let path: Vec<Vec3> = (0..6)
            .map(|j| {
                let s = j as f32 / 5.0;
                let a = -0.10 + (2.15 - 0.17 * t) * s;
                let out = 0.105 - r + r * a.cos() + 0.060 * s * s * (4.0 - t);
                let up = from + r * 1.12 * a.sin();
                at + Vec3::new((t - 2.0) * 0.007, up, -out) * k
            })
            .collect();
        let coat = if i % 2 == 0 { f.p.gilt } else { f.p.shield };
        for (j, pair) in path.windows(2).enumerate() {
            let way = pair[1] - pair[0];
            let wide = (0.036 - 0.004 * j as f32) * k;
            let thick = 0.016 * k - 0.002 * (j % 2) as f32;
            w.strip(
                coat,
                [pair[0], pair[1] + way * 0.10],
                [wide, thick],
                way.cross(Vec3::X),
            );
        }
    }
    let eye = [0.108 * k, 0.215 * k];
    boss(w, hull, -1.0, eye, f.p.gilt, k * 1.35);
}

/// The great eye painted on either bow of a galley, by which she finds her
/// way.
pub(super) fn bow_eyes(w: &mut Work, f: &Fit) {
    let (hull, k) = (f.hull, f.k);
    let z = 0.405 * hull.loa;
    let deep = super::hull::depth_at(hull, z);
    let ring = |r: f32, wide: f32, n: usize| -> Vec<[f32; 2]> {
        (0..n)
            .map(|i| {
                let a = TAU * i as f32 / n as f32;
                [r * wide * a.cos(), r * a.sin()]
            })
            .collect()
    };
    let r = (0.040 * k).min(deep * 0.34);
    for side in [-1.0f32, 1.0] {
        let theta = 0.50;
        let out = super::hull::outward(&f.skin, z, theta, side);
        let at = super::hull::outside(&f.skin, z, theta, side);
        let up = (Vec3::Y - out * out.y).normalize_or(Vec3::Y);
        let turn = super::super::super::craftwork::faced(up, out);
        for (i, (size, wide, coat)) in [
            (1.0, 1.65, stock::SHADE),
            (0.80, 1.65, stock::LIME),
            (0.55, 1.0, f.p.shield),
            (0.28, 1.0, stock::SHADE),
        ]
        .into_iter()
        .enumerate()
        {
            let at = at + out * (0.004 + 0.003 * i as f32);
            w.sheet_turned(coat, &ring(r * size, wide, 12), at.to_array(), turn);
        }
    }
}
