//! What the machines of the fleet carry and what they are fitted with: the
//! goods of the roadster, the cyclecar, the tug and the runabout, their
//! wheels, their seats and their dials.
//!
//! As in [`load`](super::load), each of the goods stands on `y = 0` about its
//! own middle, its front to +Z, at the size it has on a craft about three
//! metres long, and keeps to a few coats that it shares with the others of
//! its errand.

use crate::seeded::AvatarSeed;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

use bevy::math::{Quat, Vec3};
use rand_chacha::ChaCha8Rng;
use rand_chacha::rand_core::SeedableRng;

use crate::pds::generator::{Generator, GeneratorKind};
use crate::pds::texture::SovereignMaterialSettings;
use crate::pds::types::Fp3;
use crate::seeded::avatar::mood::Mood;
use crate::seeded::scene::{ThemeArchetype, pick_weighted};

use super::super::common::torus;
use super::{Coat, UPRIGHT, Work, along, faced, fp4, stock};

/// The hide of straps and handles, and three more that cases are made of.
pub(crate) const STRAP: Coat = Coat::new([0.115, 0.060, 0.030], 0.70);
pub(crate) const TAN: Coat = Coat::new([0.50, 0.28, 0.12], 0.62);
pub(crate) const OXBLOOD: Coat = Coat::new([0.30, 0.055, 0.045], 0.55);
/// Wicker, straw and crust, and what they are in the shade.
pub(crate) const WICKER: Coat = Coat::new([0.62, 0.46, 0.20], 0.95);
pub(crate) const LEAF: Coat = Coat::new([0.10, 0.22, 0.045], 0.85);
pub(crate) const RED: Coat = Coat::new([0.62, 0.07, 0.05], 0.80);
pub(crate) const YELLOW: Coat = Coat::new([0.90, 0.62, 0.07], 0.70);
pub(crate) const BLUE: Coat = Coat::new([0.09, 0.22, 0.48], 0.80);
pub(crate) const PINK: Coat = Coat::new([0.86, 0.32, 0.42], 0.80);
const GREEN_GLASS: Coat = Coat::new([0.045, 0.13, 0.06], 0.12);

/// A share from 0 to 1 that hops about with `i`.
pub(crate) fn hop(i: usize) -> f32 {
    (i as f32 * 0.618_034 + 0.31).fract()
}

/// What a seed's own salted stream picks out of `all` for a craft of `style`:
/// each at the floor every theme has, and those `at_home` in its mood far
/// likelier. The one draw every errand of the machines is made with.
pub(crate) fn errand_of<E: Copy>(
    all: &[E],
    at_home: impl Fn(E, Mood) -> bool,
    salt: u64,
    style: ThemeArchetype,
    seed: AvatarSeed,
) -> E {
    let mood = Mood::of(style);
    let mut rng = ChaCha8Rng::seed_from_u64(seed.shape() ^ salt);
    let weight = |e: E| if at_home(e, mood) { 7 } else { 2 };
    pick_weighted(all, weight, &mut rng).unwrap_or(all[0])
}

/// A coat with only the share `by` of its glow: a window pane is lit from
/// behind, and at a lamp's own strength a band of them is all one sees.
pub(crate) fn dimmed(coat: Coat, by: f32) -> Coat {
    Coat {
        glow: coat.glow * by,
        ..coat
    }
}

/// The flat piece with these corners, `off` out of their plane toward `out`:
/// a pane, a panel, a patch laid on a skin that is nearly flat there.
pub(crate) fn pane(w: &mut Work, coat: Coat, corners: &[Vec3], out: Vec3, off: f32) {
    let middle = corners.iter().sum::<Vec3>() / corners.len() as f32;
    let out = out.normalize_or(Vec3::Y);
    let up = (corners[corners.len() - 1] - corners[0]).reject_from(out);
    let up = up.normalize_or(Vec3::Y);
    let across = up.cross(out);
    let outline: Vec<[f32; 2]> = corners
        .iter()
        .map(|c| [(*c - middle).dot(across), (*c - middle).dot(up)])
        .collect();
    w.sheet_turned(
        coat,
        &outline,
        (middle + out * off).to_array(),
        faced(up, out),
    );
}

/// A round skin asked for by two shares.
pub(crate) trait Skin {
    /// The spot at the shares `u` and `v`.
    fn spot(&self, u: f32, v: f32) -> Vec3;

    /// The spot, and the way the skin looks there: five spots' work.
    fn at(&self, u: f32, v: f32) -> (Vec3, Vec3);
}

/// The skin whose spots `at(u, v)` tells, about a point `inside` it.
pub(crate) fn skinned<F: Fn(f32, f32) -> Vec3>(at: F, inside: Vec3) -> Skinned<F> {
    Skinned { at, inside }
}

pub(crate) struct Skinned<F> {
    at: F,
    inside: Vec3,
}

impl<F: Fn(f32, f32) -> Vec3> Skin for Skinned<F> {
    fn spot(&self, u: f32, v: f32) -> Vec3 {
        (self.at)(u, v)
    }

    fn at(&self, u: f32, v: f32) -> (Vec3, Vec3) {
        let Self { at, inside } = self;
        let here = at(u, v);
        let e = 0.02;
        let out = (at(u + e, v) - at(u - e, v)).cross(at(u, v + e) - at(u, v - e));
        let out = if out.dot(here - *inside) < 0.0 {
            -out
        } else {
            out
        };
        (here, out.normalize_or(Vec3::Y))
    }
}

/// A piece of a skin: the shares of it that `to` makes of its own.
pub(crate) struct Piece<'a, F> {
    pub(crate) of: &'a dyn Skin,
    pub(crate) to: F,
}

impl<F: Fn(f32, f32) -> [f32; 2]> Skin for Piece<'_, F> {
    fn spot(&self, u: f32, v: f32) -> Vec3 {
        let [u, v] = (self.to)(u, v);
        self.of.spot(u, v)
    }

    fn at(&self, u: f32, v: f32) -> (Vec3, Vec3) {
        let [u, v] = (self.to)(u, v);
        self.of.at(u, v)
    }
}

/// The flats that cover the whole of a round skin's `at(0..1, 0..1)` in
/// `cells`, each with its corners, the way it looks, and how far it has to
/// stand out so that the skin nowhere bulges through it.
pub(crate) fn flats(skin: &dyn Skin, [n, m]: [usize; 2]) -> Vec<([Vec3; 4], Vec3, f32)> {
    let mut out = Vec::new();
    for i in 0..n * m {
        let (u, v) = ((i % n) as f32, (i / n) as f32);
        let on = |du: f32, dv: f32| skin.spot((u + du) / n as f32, (v + dv) / m as f32);
        let corners = [on(0.0, 0.0), on(1.0, 0.0), on(1.0, 1.0), on(0.0, 1.0)];
        let looks = (corners[2] - corners[0])
            .cross(corners[3] - corners[1])
            .normalize_or(Vec3::Y);
        let seen = skin.at((u + 0.5) / n as f32, (v + 0.5) / m as f32).1;
        let looks = if looks.dot(seen) < 0.0 { -looks } else { looks };
        let middle = corners.iter().sum::<Vec3>() / 4.0;
        let bulge = (0..25)
            .map(|j| on((j % 5) as f32 * 0.25, (j / 5) as f32 * 0.25))
            .map(|p| (p - middle).dot(looks))
            .fold(0.0f32, f32::max);
        out.push((corners, looks, bulge));
    }
    out
}

/// Glass over a round skin, in flats, `off` clear of it at its highest.
pub(crate) fn glazed(w: &mut Work, coat: Coat, skin: &dyn Skin, cells: [usize; 2], off: f32) {
    // One height for all of a pane, or its flats would step at every joint -
    // and each a little large, or the skin would show between them.
    let laid = flats(skin, cells);
    let bulge = laid.iter().map(|f| f.2).fold(0.0f32, f32::max);
    for (corners, looks, _) in laid {
        let middle = corners.iter().sum::<Vec3>() / 4.0;
        let corners = corners.map(|c| c + (c - middle) * 0.04);
        pane(w, coat, &corners, looks, bulge + off);
    }
}

/// The way round the edge of a round skin's `at(0..1, 0..1)`, `[n, m]`
/// stretches a side, `off` proud of it: what a frame is laid along.
pub(crate) fn rim_of(skin: &dyn Skin, [n, m]: [usize; 2], off: f32) -> Vec<(Vec3, Vec3)> {
    let share = |i: usize, n: usize| i as f32 / n as f32;
    let mut way: Vec<[f32; 2]> = (0..n).map(|i| [share(i, n), 0.0]).collect();
    way.extend((0..m).map(|i| [1.0, share(i, m)]));
    way.extend((0..n).map(|i| [1.0 - share(i, n), 1.0]));
    way.extend((0..=m).map(|i| [0.0, 1.0 - share(i, m)]));
    way.into_iter()
        .map(|[u, v]| {
            let (p, out) = skin.at(u, v);
            (p + out * off, out)
        })
        .collect()
}

/// A band `[wide, thick]` along `path`, its flat side to what `out` says at
/// each stretch: a strap over a bonnet, a seam round a body. Every other
/// stretch is a hair thinner, or their faces would flicker where they lap.
pub(crate) fn band(w: &mut Work, coat: Coat, path: &[(Vec3, Vec3)], [wide, thick]: [f32; 2]) {
    for (i, pair) in path.windows(2).enumerate() {
        let [(a, oa), (b, ob)] = [pair[0], pair[1]];
        let lap = (b - a).normalize_or_zero() * thick * 0.4;
        let thick = thick - 0.002 * (i % 2) as f32;
        w.strip(coat, [a - lap, b + lap], [wide, thick.max(0.003)], oa + ob);
    }
}

/// A line too thin for its roundness to be seen: `w.line`, in square bars,
/// at less than half the triangles.
pub(crate) fn wire(w: &mut Work, coat: Coat, path: &[Vec3], radius: f32) {
    for pair in path.windows(2) {
        // As deep into the next stretch as it is thick, or a bend gapes.
        let lap = (pair[1] - pair[0]).normalize_or_zero() * radius * 0.6;
        w.bar(
            coat,
            pair[0].to_array(),
            (pair[1] + lap).to_array(),
            radius * 1.8,
        );
    }
}

// ---------------------------------------------------------------------------
// Goods
// ---------------------------------------------------------------------------

/// A case of hide `[wide, high, deep]` lying on its broad side, strapped
/// twice, its corners capped and its handle to the front.
pub(crate) fn suitcase([hide, metal]: [Coat; 2], [w, h, d]: [f32; 3]) -> Work {
    let mut c = Work::new();
    c.block(hide, [w, h, d], [0.0, h / 2.0, 0.0]).block(
        STRAP,
        [w + 0.004, 0.006, d + 0.004],
        [0.0, h * 0.62, 0.0],
    );
    for x in [-0.27f32, 0.27] {
        c.block(STRAP, [0.022, h + 0.008, d + 0.008], [x * w, h / 2.0, 0.0])
            .block(
                metal,
                [0.030, 0.026, 0.008],
                [x * w, h * 0.60, d / 2.0 + 0.004],
            );
    }
    for a in [-1.0f32, 1.0] {
        for b in [-1.0f32, 1.0] {
            c.block(
                metal,
                [0.022, 0.022, 0.022],
                [a * (w / 2.0 - 0.008), h - 0.008, b * (d / 2.0 - 0.008)],
            );
        }
    }
    c.block(
        STRAP,
        [0.076, 0.014, 0.012],
        [0.0, h * 0.60, d / 2.0 + 0.016],
    );
    for e in [-1.0f32, 1.0] {
        c.block(
            STRAP,
            [0.012, 0.014, 0.020],
            [e * 0.036, h * 0.60, d / 2.0 + 0.008],
        );
    }
    c
}

/// A round hat box with a ribbon and its bow.
pub(crate) fn hat_box(card: Coat, ribbon: Coat, r: f32) -> Work {
    let h = r * 1.05;
    let mut w = Work::new();
    w.drum(card, [r, h], [0.0, h / 2.0, 0.0], UPRIGHT, 0.0)
        .drum(
            card,
            [r * 1.05, h * 0.28],
            [0.0, h * 0.90, 0.0],
            UPRIGHT,
            0.0,
        )
        .drum(
            ribbon,
            [r * 1.02, h * 0.14],
            [0.0, h * 0.42, 0.0],
            UPRIGHT,
            0.0,
        )
        .block(ribbon, [2.12 * r, 0.006, r * 0.22], [0.0, h * 1.045, 0.0]);
    for e in [-1.0f32, 1.0] {
        let turn = Quat::from_rotation_y(e * 0.35) * Quat::from_rotation_z(e * 0.45);
        w.stump(
            ribbon,
            [r * 0.60, 0.012, r * 0.42],
            [e * r * 0.30, h * 1.12, 0.0],
            fp4(turn),
            0.0,
        );
    }
    w
}

/// A picnic hamper, its lid propped open on bread and a bottle.
pub(crate) fn hamper() -> Work {
    let [w, h, d] = [0.27f32, 0.115f32, 0.18f32];
    let dark = WICKER.shade(0.62);
    let mut c = Work::new();
    c.stump(
        WICKER,
        [w, h, d],
        [0.0, h / 2.0, 0.0],
        fp4(Quat::from_rotation_x(PI)),
        0.08,
    );
    // The weave: withies round it, stakes down it.
    for (y, by) in [(0.24f32, 0.945f32), (0.52, 0.97), (0.80, 0.99)] {
        c.block(
            dark,
            [w * by + 0.005, 0.010, d * by + 0.005],
            [0.0, y * h, 0.0],
        );
    }
    for x in [-0.36f32, -0.12, 0.12, 0.36] {
        c.block(WICKER, [0.010, h * 0.92, d + 0.012], [x * w, h * 0.50, 0.0]);
    }
    c.block(WICKER, [w + 0.014, 0.016, d + 0.014], [0.0, h, 0.0])
        .block(
            stock::SHADE,
            [w - 0.020, 0.008, d - 0.020],
            [0.0, h + 0.006, 0.0],
        );
    // The lid, hinged along its back and laid open.
    let lid = Quat::from_rotation_x(-1.05);
    let hinge = Vec3::new(0.0, h + 0.004, -d / 2.0);
    let at = |up: f32, off: f32| (hinge + lid * Vec3::new(0.0, off, up)).to_array();
    c.block_turned(WICKER, [w, 0.016, d], at(d / 2.0, 0.0), fp4(lid));
    for t in [0.2f32, 0.5, 0.8] {
        c.block_turned(dark, [w + 0.004, 0.022, 0.010], at(d * t, 0.0), fp4(lid));
    }
    // A checked cloth that hangs over the front, two loaves and a bottle.
    c.block(RED, [0.13, 0.010, 0.10], [-0.045, h + 0.014, 0.050])
        .block(
            RED,
            [0.13, 0.075, 0.008],
            [-0.045, h - 0.022, d / 2.0 + 0.012],
        );
    for x in [-0.085f32, -0.045, -0.005] {
        c.block(
            stock::LIME,
            [0.013, 0.078, 0.011],
            [x, h - 0.022, d / 2.0 + 0.012],
        );
    }
    for (x, lean) in [(-0.055f32, 0.20f32), (-0.010, -0.10)] {
        let way = Vec3::new(lean, 0.42, 0.62).normalize();
        c.drum(TAN, [0.019, 0.20], [x, h + 0.040, 0.010], along(way), 0.25);
    }
    let neck = Quat::from_rotation_z(-0.35);
    c.drum(
        GREEN_GLASS,
        [0.023, 0.10],
        [0.080, h + 0.020, 0.030],
        fp4(neck),
        0.10,
    )
    .stump(
        GREEN_GLASS,
        [0.018, 0.060, 0.018],
        [0.105, h + 0.088, 0.030],
        fp4(neck),
        0.0,
    );
    c
}

/// Four mallets in a rack and the balls they are for.
pub(crate) fn croquet(wood: Coat) -> Work {
    let mut w = Work::new();
    w.block(wood, [0.20, 0.016, 0.11], [0.0, 0.008, 0.0]).block(
        wood,
        [0.20, 0.014, 0.020],
        [0.0, 0.205, -0.030],
    );
    for e in [-1.0f32, 1.0] {
        w.block(wood, [0.014, 0.21, 0.020], [e * 0.092, 0.105, -0.030]);
    }
    for (i, coat) in [RED, YELLOW, stock::SHADE, stock::LIME]
        .into_iter()
        .enumerate()
    {
        let x = 0.047 * (i as f32 - 1.5);
        w.stump(
            wood,
            [0.0144, 0.28, 0.0144],
            [x, 0.155, -0.030],
            UPRIGHT,
            0.0,
        )
        .drum(
            wood,
            [0.021, 0.082],
            [x, 0.306, -0.030],
            along(Vec3::Z),
            0.0,
        )
        .drum(
            coat,
            [0.0225, 0.020],
            [x, 0.306, -0.030],
            along(Vec3::Z),
            0.0,
        )
        .stump(
            coat,
            [0.018, 0.030, 0.018],
            [x, 0.250, -0.030],
            UPRIGHT,
            0.0,
        );
        ball(&mut w, coat, 0.022, Vec3::new(x, 0.036, 0.022));
    }
    w
}

/// A ball of two caps.
pub(crate) fn ball(w: &mut Work, coat: Coat, r: f32, at: Vec3) {
    for (turn, e) in [(0.0f32, 1.0f32), (PI, -1.0)] {
        w.drum(
            coat,
            [r, r * 0.95],
            (at + Vec3::Y * e * r * 0.46).to_array(),
            fp4(Quat::from_rotation_x(turn)),
            0.45,
        );
    }
}

/// A dog who has been here before: sitting up, goggled, in a scarf that
/// flies aft. `fur` is the coat, `patch` the ears and the saddle.
pub(crate) fn dog([fur, patch, scarf]: [Coat; 3], bright: Coat) -> Work {
    let mut w = Work::new();
    let v = Vec3::new;
    // Haunches, back and chest.
    w.drum(fur, [0.062, 0.085], [0.0, 0.040, -0.040], UPRIGHT, 0.12)
        .rod(fur, [0.0, 0.045, -0.040], [0.0, 0.185, 0.014], 0.060, 0.22)
        .rod(
            patch,
            [0.0, 0.070, -0.056],
            [0.0, 0.165, -0.018],
            0.054,
            0.25,
        );
    for e in [-1.0f32, 1.0] {
        w.rod(
            fur,
            [e * 0.028, 0.0, 0.046],
            [e * 0.026, 0.120, 0.022],
            0.015,
            0.0,
        )
        .block(fur, [0.028, 0.016, 0.040], [e * 0.028, 0.008, 0.054])
        .drum(
            fur,
            [0.034, 0.024],
            [e * 0.050, 0.034, -0.024],
            along(Vec3::X),
            0.0,
        );
    }
    // The neck in its scarf, and two ends of it that stream aft.
    w.rod(fur, [0.0, 0.170, 0.012], [0.0, 0.225, 0.026], 0.036, 0.0)
        .drum(
            scarf,
            [0.045, 0.030],
            [0.0, 0.196, 0.018],
            fp4(Quat::from_rotation_x(0.25)),
            0.15,
        );
    for (e, long) in [(-1.0f32, 0.17f32), (1.0, 0.12)] {
        let tail = super::flag::streaming(scarf, [long, 0.034], 1.25, 4);
        w.put(
            &tail,
            v(e * 0.012, 0.200, -0.020),
            Quat::from_rotation_z(e * 0.35),
        );
    }
    // The head: skull, muzzle, nose, a tongue, ears blown back.
    let head = v(0.0, 0.252, 0.040);
    let fore = along(Vec3::Z);
    w.drum(fur, [0.046, 0.080], head.to_array(), fore, 0.20)
        .rod(
            fur,
            (head + v(0.0, -0.010, 0.030)).to_array(),
            (head + v(0.0, -0.016, 0.092)).to_array(),
            0.028,
            0.22,
        )
        .block(
            stock::SHADE,
            [0.022, 0.016, 0.014],
            (head + v(0.0, 0.0, 0.092)).to_array(),
        )
        .block_turned(
            scarf,
            [0.018, 0.006, 0.034],
            (head + v(0.006, -0.036, 0.084)).to_array(),
            fp4(Quat::from_rotation_x(0.6)),
        );
    for e in [-1.0f32, 1.0] {
        let ear = Quat::from_rotation_z(e * -0.55) * Quat::from_rotation_x(-0.75);
        w.stump(
            patch,
            [0.034, 0.066, 0.012],
            (head + v(e * 0.040, 0.022, -0.034)).to_array(),
            fp4(ear),
            0.35,
        );
        let eye = head + v(e * 0.020, 0.018, 0.034);
        let look = along(v(e * 0.35, 0.25, 1.0));
        w.drum(bright, [0.0185, 0.018], eye.to_array(), look, 0.0)
            .drum(stock::SHADE, [0.0135, 0.022], eye.to_array(), look, 0.0);
    }
    w.drum(
        STRAP,
        [0.0475, 0.014],
        (head + v(0.0, 0.0, -0.004)).to_array(),
        fore,
        0.0,
    );
    w
}

/// Her basket: a cushion, a ball and a bone.
pub(crate) fn dog_basket(cushion: Coat) -> Work {
    let mut w = Work::new();
    let down = fp4(Quat::from_rotation_x(PI));
    w.drum(WICKER, [0.115, 0.066], [0.0, 0.033, 0.0], down, 0.14)
        .drum(
            WICKER.shade(0.62),
            [0.1125, 0.012],
            [0.0, 0.032, 0.0],
            UPRIGHT,
            0.0,
        )
        .drum(WICKER, [0.121, 0.018], [0.0, 0.066, 0.0], UPRIGHT, 0.0)
        .drum(cushion, [0.104, 0.024], [0.0, 0.072, 0.0], UPRIGHT, 0.25);
    ball(&mut w, YELLOW, 0.027, Vec3::new(0.050, 0.104, -0.025));
    let turn = Quat::from_rotation_y(0.7);
    let at =
        |x: f32, z: f32| (turn * Vec3::new(x, 0.092, z) + Vec3::new(-0.025, 0.0, 0.020)).to_array();
    w.bar(stock::LIME, at(-0.040, 0.0), at(0.040, 0.0), 0.0162);
    for x in [-0.044f32, 0.044] {
        for z in [-0.010f32, 0.010] {
            w.drum(stock::LIME, [0.0135, 0.018], at(x, z), UPRIGHT, 0.2);
        }
    }
    w
}

/// Blooms of `coats` over a bed of leaves: `spots` of `[x, y, z, r]`, each a
/// ring of petals round an eye, looking up and out.
fn blooms(w: &mut Work, coats: &[Coat], spots: &[[f32; 4]], eye: Coat) {
    for (i, &[x, y, z, r]) in spots.iter().enumerate() {
        let coat = coats[i % coats.len()];
        let out = Vec3::new(x * 3.0, 0.5, z * 3.0);
        w.drum(coat, [r, r * 0.7], [x, y, z], along(-out), 0.55);
        let at = Vec3::new(x, y, z) + out.normalize() * r * 0.32;
        let eyed = [r * 0.66, r * 0.24, r * 0.66];
        w.stump(eye, eyed, at.to_array(), along(out), 0.0);
    }
}

/// A leaf that stands from the ground, `tall`.
fn blade(tall: f32, wide: f32) -> Work {
    let mut leaf = Work::new();
    let half = wide / 2.0;
    leaf.sheet(
        LEAF,
        &[
            [-half * 0.4, 0.0],
            [half * 0.4, 0.0],
            [half, tall * 0.55],
            [0.0, tall],
            [-half, tall * 0.55],
        ],
        0.0,
    );
    leaf
}

/// A crate brimming with flowers.
pub(crate) fn flower_crate(wood: Coat) -> Work {
    let [w, h, d] = [0.27f32, 0.075f32, 0.17f32];
    let mut c = Work::new();
    for y in [0.24f32, 0.72] {
        for e in [-1.0f32, 1.0] {
            c.block(wood, [w, h * 0.40, 0.010], [0.0, y * h, e * d / 2.0])
                .block(wood, [0.010, h * 0.40, d], [e * w / 2.0, y * h, 0.0]);
        }
    }
    c.block(LEAF, [w - 0.008, h * 0.80, d - 0.008], [0.0, h * 0.44, 0.0]);
    let leaf = blade(0.085, 0.040);
    for i in 0..14 {
        let a = i as f32 * 2.4;
        let [x, z] = [0.095 * a.cos(), 0.052 * a.sin()];
        let turn =
            Quat::from_rotation_y(FRAC_PI_2 - a) * Quat::from_rotation_x(0.35 + 0.4 * hop(i));
        c.put(&leaf, Vec3::new(x, h * 0.7, z), turn);
    }
    let spots: Vec<[f32; 4]> = (0..15)
        .map(|i| {
            let row = i / 5;
            let x = 0.052 * ((i % 5) as f32 - 2.0) + 0.013 * (row % 2) as f32;
            let z = 0.050 * (row as f32 - 1.0);
            let y = h + 0.026 + 0.032 * hop(i) - 0.10 * (x * x + z * z).sqrt();
            [x, y, z, 0.026 + 0.006 * hop(i + 3)]
        })
        .collect();
    // Every bloom on a stalk of its own.
    for &[x, y, z, _] in &spots {
        c.block(
            LEAF,
            [0.008, y - h * 0.6, 0.008],
            [x, (y + h * 0.6) / 2.0, z],
        );
    }
    blooms(&mut c, &[PINK, stock::LIME, YELLOW, PINK], &spots, YELLOW);
    c
}

/// A bunch in a paper cone, tied, lying back against what is behind it.
pub(crate) fn bouquet(paper: Coat, bloom: Coat) -> Work {
    let mut w = Work::new();
    let down = fp4(Quat::from_rotation_x(PI));
    w.drum(paper, [0.070, 0.17], [0.0, 0.085, 0.0], down, 0.78)
        .drum(RED, [0.030, 0.014], [0.0, 0.052, 0.0], UPRIGHT, 0.0)
        .drum(LEAF, [0.074, 0.030], [0.0, 0.178, 0.0], UPRIGHT, 0.2);
    let spots: Vec<[f32; 4]> = (0..7)
        .map(|i| {
            let a = i as f32 * TAU / 6.0;
            if i == 6 {
                [0.0, 0.216, 0.0, 0.032]
            } else {
                [0.046 * a.cos(), 0.202, 0.046 * a.sin(), 0.029]
            }
        })
        .collect();
    blooms(&mut w, &[bloom], &spots, YELLOW);
    w
}

/// A wreath `r` across half, upright, facing +Z.
pub(crate) fn wreath(r: f32) -> Work {
    let mut one = Work::new();
    let step = TAU / 10.0;
    one.block_turned(
        LEAF,
        [r * 0.30, 2.0 * r * (step / 2.0).sin() * 1.15, r * 0.26],
        [r, 0.0, 0.0],
        fp4(Quat::from_rotation_z(0.18)),
    );
    let mut w = Work::new();
    w.dialled(&one, 10);
    for i in 0..5 {
        let a = i as f32 * TAU / 5.0 + 0.5;
        let at = [r * a.cos(), r * a.sin(), r * 0.18];
        let coat = [PINK, stock::LIME][i % 2];
        w.drum(coat, [r * 0.22, r * 0.14], at, along(Vec3::Z), 0.3)
            .drum(YELLOW, [r * 0.09, r * 0.20], at, along(Vec3::Z), 0.0);
    }
    w
}

/// A zinc pail with a sponge in it and a leather over its rim: she has just
/// been washed.
pub(crate) fn wash_pail(zinc: Coat, leather: Coat) -> Work {
    let mut w = Work::new();
    let down = fp4(Quat::from_rotation_x(PI));
    w.drum(zinc, [0.070, 0.115], [0.0, 0.0575, 0.0], down, 0.24)
        .drum(zinc, [0.074, 0.010], [0.0, 0.113, 0.0], UPRIGHT, 0.0)
        .drum(stock::LIME, [0.064, 0.012], [0.0, 0.116, 0.0], UPRIGHT, 0.0)
        .block_turned(
            YELLOW,
            [0.070, 0.044, 0.050],
            [0.014, 0.134, -0.012],
            fp4(Quat::from_rotation_y(0.5) * Quat::from_rotation_z(0.25)),
        )
        .block(leather, [0.060, 0.008, 0.050], [-0.020, 0.122, 0.054])
        .block_turned(
            leather,
            [0.060, 0.080, 0.008],
            [-0.020, 0.084, 0.074],
            fp4(Quat::from_rotation_x(-0.12)),
        );
    let hoop: Vec<Vec3> = (0..=5)
        .map(|i| {
            let a = PI * i as f32 / 5.0;
            Vec3::new(0.072 * a.cos(), 0.112 + 0.030 * a.sin(), -0.055 * a.sin())
        })
        .collect();
    wire(&mut w, stock::IRON, &hoop, 0.004);
    w
}

// ---------------------------------------------------------------------------
// Fittings
// ---------------------------------------------------------------------------

/// Which wheel is drawn inside a tyre.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Web {
    /// Two rows of thin spokes, crossed, to a hub with a winged nut.
    Wire,
    /// A pressed disc with a ring of holes and a cap.
    Disc,
    /// Ten stout spokes of wood or steel in a felloe.
    Spoked,
}

/// The wheel inside a tyre: its axis Z, its outer face to +Z, `lip` the
/// tyre's inner radius and `half` half the tyre's width. In `paint` for what
/// turns, `bright` for hub and cap; `far` says how many wires a side.
pub(crate) fn web(
    web: Web,
    [paint, bright]: [Coat; 2],
    [lip, half]: [f32; 2],
    wires: usize,
) -> Work {
    let mut w = Work::new();
    let out = along(Vec3::Z);
    let p = |r: f32, a: f32, z: f32| [r * a.cos(), r * a.sin(), z];
    let hub = lip * 0.17;
    match web {
        Web::Wire => {
            w.annulus(bright, [lip * 0.965, lip * 0.085, half * 1.30], 16, 0.0);
            // One wire of either row and the one that crosses it.
            let step = TAU / wires as f32;
            let mut pair = Work::new();
            for (face, dish) in [(half * 0.80, half * 0.10), (-half * 0.55, -half * 0.05)] {
                for e in [-1.0f32, 1.0] {
                    let turn = if face > 0.0 { 0.0 } else { step * 0.5 };
                    pair.bar(
                        paint,
                        p(hub * 0.9, turn + e * 1.05, face),
                        p(lip * 0.95, turn + e * step * 0.22, dish),
                        (lip * 0.021).clamp(0.004, 0.006),
                    );
                }
            }
            w.dialled(&pair, wires);
            w.drum(bright, [hub, half * 1.8], [0.0, 0.0, half * 0.10], out, 0.0)
                .drum(
                    bright,
                    [hub * 1.25, 0.008],
                    [0.0, 0.0, half * 0.80],
                    out,
                    0.0,
                )
                .drum(
                    bright,
                    [hub * 0.78, half * 0.45],
                    [0.0, 0.0, half * 1.18],
                    out,
                    0.5,
                )
                .block_turned(
                    bright,
                    [hub * 2.9, hub * 0.42, 0.010],
                    [0.0, 0.0, half * 1.12],
                    fp4(Quat::from_rotation_z(0.5)),
                );
        }
        Web::Disc => {
            w.drum(paint, [lip * 1.02, half * 1.30], [0.0; 3], out, 0.0)
                .drum(
                    bright,
                    [lip * 0.93, 0.010],
                    [0.0, 0.0, half * 0.65],
                    out,
                    0.0,
                )
                .drum(
                    paint,
                    [lip * 0.88, half * 0.36],
                    [0.0, 0.0, half * 0.74],
                    out,
                    0.30,
                )
                .drum(
                    bright,
                    [lip * 0.30, half * 0.40],
                    [0.0, 0.0, half * 1.06],
                    out,
                    0.35,
                )
                .drum(
                    bright,
                    [lip * 0.11, half * 0.24],
                    [0.0, 0.0, half * 1.32],
                    out,
                    0.3,
                );
            let mut hole = Work::new();
            hole.drum(
                stock::SHADE,
                [lip * 0.085, half * 0.10],
                [lip * 0.745, 0.0, half * 0.76],
                along(Vec3::new(0.18, 0.0, 1.0)),
                0.0,
            );
            w.dialled(&hole, 10);
        }
        Web::Spoked => {
            w.annulus(paint, [lip * 0.93, lip * 0.17, half * 1.10], 16, 0.0);
            let mut spoke = Work::new();
            spoke.stump(
                paint,
                [lip * 0.15, lip * 0.78, half * 0.46],
                [0.0, lip * 0.50, half * 0.10],
                UPRIGHT,
                0.30,
            );
            w.dialled(&spoke, 10);
            w.drum(
                paint,
                [lip * 0.30, half * 1.0],
                [0.0, 0.0, half * 0.10],
                out,
                0.0,
            )
            .drum(
                bright,
                [lip * 0.25, half * 0.36],
                [0.0, 0.0, half * 0.72],
                out,
                0.12,
            )
            .drum(
                bright,
                [lip * 0.16, half * 0.60],
                [0.0, 0.0, half * 1.05],
                out,
                0.35,
            );
            let mut bolt = Work::new();
            bolt.drum(
                bright,
                [lip * 0.034, half * 0.30],
                [lip * 0.265, 0.0, half * 0.56],
                out,
                0.0,
            );
            w.dialled(&bolt, 5);
        }
    }
    w
}

/// A tyre's tube bent into a ring, in as few facets as a round thing of its
/// size needs: a car has up to six of them.
pub(crate) fn ring(tube: f32, ring: f32, rubber: SovereignMaterialSettings) -> GeneratorKind {
    let mut kind = torus(tube, ring, rubber);
    if let GeneratorKind::Torus {
        minor_resolution, ..
    } = &mut kind
    {
        *minor_resolution = 8;
    }
    kind
}

/// The brake's drum behind a [`web`], with nothing lit in it.
pub(crate) fn brake([lip, half]: [f32; 2]) -> Work {
    let mut w = Work::new();
    w.drum(
        stock::IRON,
        [lip * 0.56, half * 0.50],
        [0.0, 0.0, -half * 0.62],
        along(Vec3::Z),
        0.0,
    );
    w
}

/// `works` bound together and mounted at `at`, turned by `turn`: what a wheel
/// hangs on its hub.
pub(crate) fn mounted(works: &[Work], at: Vec3, turn: Quat) -> Vec<Generator> {
    let mut parts = super::bound(works);
    for part in &mut parts {
        let from = Vec3::from(part.transform.translation.0);
        part.transform.translation = Fp3((at + turn * from).to_array());
        let own = Quat::from_array(part.transform.rotation.0);
        part.transform.rotation = fp4(turn * own);
    }
    parts
}

/// A white band on a tyre's outer flank, on the same axis as its [`web`].
pub(crate) fn whitewall(at_r: f32, wide: f32, z: f32) -> Work {
    let mut w = Work::new();
    w.annulus(stock::LIME, [at_r, wide, 0.008], 16, z);
    w
}

/// The radius of one roll of a [`pleated_seat`].
fn roll(wide: f32, rolls: usize) -> f32 {
    wide * 0.86 / rolls as f32 * 0.60
}

/// How high over its foot one sits on a [`pleated_seat`]: a little into its
/// rolls.
pub(crate) fn sitting(wide: f32, rolls: usize) -> f32 {
    roll(wide, rolls) * 2.2
}

/// A seat of rolls `wide` across, its cushion `deep` and its back `high`,
/// leaning back by `lean`: the middle of its cushion's foot at the origin,
/// the back at -Z.
pub(crate) fn pleated_seat(
    [hide, piping]: [Coat; 2],
    wide: f32,
    deep: f32,
    high: f32,
    lean: f32,
    rolls: usize,
) -> Work {
    let mut w = Work::new();
    let r = roll(wide, rolls);
    let step = r / 0.60;
    let base = r * 1.1;
    let back = Quat::from_rotation_x(-lean);
    let foot = Vec3::new(0.0, base * 0.8, -deep / 2.0);
    let on_back = |x: f32, up: f32, off: f32| foot + back * Vec3::new(x, up, off);
    // Shells under the rolls, and the bolsters that hold one in.
    w.block(
        hide,
        [wide * 0.94, base * 1.3, deep],
        [0.0, base * 0.62, 0.0],
    )
    .block_turned(
        hide,
        [wide * 0.94, high, r * 1.3],
        on_back(0.0, high / 2.0, -r * 0.7).to_array(),
        fp4(back),
    );
    for i in 0..rolls {
        let x = step * (i as f32 - (rolls as f32 - 1.0) / 2.0);
        w.rod(
            hide,
            [x, base * 1.25, -deep * 0.46],
            [x, base * 1.25, deep * 0.5],
            r,
            0.0,
        )
        .rod(
            hide,
            on_back(x, 0.0, 0.0).to_array(),
            on_back(x, high * 0.97, 0.0).to_array(),
            r,
            0.0,
        );
    }
    let top = on_back(0.0, high * 0.985, -r * 0.3);
    w.drum(
        hide,
        [r * 1.15, wide * 0.90],
        top.to_array(),
        along(Vec3::X),
        0.0,
    )
    .drum(
        piping,
        [r * 0.42, wide * 0.91],
        (top + back * Vec3::new(0.0, r * 0.55, r * 0.95)).to_array(),
        along(Vec3::X),
        0.0,
    );
    for e in [-1.0f32, 1.0] {
        w.rod(
            hide,
            on_back(e * wide * 0.46, high * 0.05, r * 0.6).to_array(),
            on_back(e * wide * 0.45, high * 0.93, r * 0.2).to_array(),
            r * 1.25,
            0.2,
        );
    }
    w
}

/// A dial in its bezel, its face to +Z, its hand at `turn`.
pub(crate) fn dial(bezel: Coat, r: f32, turn: f32) -> Work {
    let mut w = Work::new();
    w.coin(bezel, [r, 0.012], [0.0; 3])
        .coin(stock::LIME, [r * 0.80, 0.016], [0.0; 3])
        .block_turned(
            stock::SHADE,
            [(r * 0.16).max(0.003), r * 0.95, 0.004],
            [-r * 0.25 * turn.sin(), r * 0.25 * turn.cos(), 0.009],
            fp4(Quat::from_rotation_z(turn)),
        );
    w
}

/// A ball of cotton waste on a folded cloth, for the brightwork.
pub(crate) fn ball_of_waste(cotton: Coat) -> Work {
    let mut w = Work::new();
    w.block(RED, [0.13, 0.014, 0.10], [0.0, 0.007, 0.0])
        .block_turned(
            RED,
            [0.10, 0.014, 0.085],
            [0.006, 0.018, 0.004],
            fp4(Quat::from_rotation_y(0.2)),
        );
    ball(&mut w, cotton, 0.030, Vec3::new(0.0, 0.046, 0.0));
    for i in 0..5 {
        let a = i as f32 * 1.3;
        let at = Vec3::new(0.024 * a.cos(), 0.044 + 0.012 * hop(i), 0.024 * a.sin());
        ball(&mut w, cotton, 0.015, at);
    }
    w
}

/// A parcel `[wide, high, deep]` in paper, tied both ways and knotted.
pub(crate) fn parcel([w, h, d]: [f32; 3], paper: Coat, string: Coat) -> Work {
    let mut c = Work::new();
    c.block(paper, [w, h, d], [0.0, h / 2.0, 0.0])
        .block(
            string,
            [0.012, h + 0.005, d + 0.005],
            [w * 0.12, h / 2.0, 0.0],
        )
        .block(
            string,
            [w + 0.005, h + 0.0035, 0.012],
            [0.0, h / 2.0, d * 0.08],
        );
    for e in [-1.0f32, 1.0] {
        c.bar(
            string,
            [w * 0.12, h + 0.003, d * 0.08],
            [w * 0.12 + e * 0.026, h + 0.013, d * 0.08 + e * 0.012],
            0.009,
        );
    }
    c
}

/// Four bottles of milk in a crate.
pub(crate) fn bottles(wood: Coat) -> Work {
    let mut c = Work::new();
    let [w, h, d] = [0.17f32, 0.070f32, 0.13f32];
    c.block(
        wood.shade(0.55),
        [w - 0.01, 0.010, d - 0.01],
        [0.0, 0.006, 0.0],
    );
    for y in [0.018f32, 0.052] {
        for e in [-1.0f32, 1.0] {
            c.block(wood, [w, 0.022, 0.010], [0.0, y, e * d / 2.0])
                .block(wood, [0.010, 0.022, d - 0.012], [e * w / 2.0, y, 0.0]);
        }
    }
    for x in [-0.050f32, 0.0, 0.050] {
        for z in [-0.030f32, 0.030] {
            c.drum(stock::LIME, [0.022, 0.085], [x, 0.050, z], UPRIGHT, 0.0)
                .drum(stock::LIME, [0.021, 0.034], [x, 0.108, z], UPRIGHT, 0.5)
                .drum(RED, [0.012, 0.010], [x, 0.129, z], UPRIGHT, 0.0);
        }
    }
    // The posts its slats are nailed to.
    for x in [-1.0f32, 1.0] {
        for z in [-1.0f32, 1.0] {
            let at = [x * (w / 2.0 - 0.008), h * 0.46, z * (d / 2.0 - 0.008)];
            c.block(wood.shade(0.55), [0.012, h * 0.86, 0.012], at);
        }
    }
    c
}

/// A kite of two colours in quarters, set up on its foot and leaning
/// forward against the wind, with a tail of bows that streams aft (-Z).
pub(crate) fn kite(cloth: [Coat; 2], bows: Coat) -> Work {
    let mut c = Work::new();
    let lean = Quat::from_rotation_x(0.42);
    let [half, low, high] = [0.200f32, 0.270f32, 0.150f32];
    let mid = Vec3::Y * (low + 0.012);
    let at = |x: f32, y: f32| lean * (mid + Vec3::new(x, y, 0.0));
    let out = lean * Vec3::Z;
    for (i, (x, y)) in [(-half, high), (half, high), (half, -low), (-half, -low)]
        .into_iter()
        .enumerate()
    {
        let quarter = [[0.0, 0.0], [x, 0.0], [0.0, y]];
        let quarter = if x * y > 0.0 {
            quarter.to_vec()
        } else {
            vec![quarter[0], quarter[2], quarter[1]]
        };
        c.sheet_turned(cloth[i % 2], &quarter, at(0.0, 0.0).to_array(), fp4(lean));
    }
    c.bar(
        STRAP,
        (at(0.0, high) - out * 0.006).to_array(),
        (at(0.0, -low - 0.012) - out * 0.006).to_array(),
        0.009,
    )
    .bar(
        STRAP,
        (at(-half, 0.0) - out * 0.007).to_array(),
        (at(half, 0.0) - out * 0.007).to_array(),
        0.008,
    );
    // The block its foot is stepped in.
    c.block(STRAP, [0.120, 0.016, 0.034], [0.0, 0.007, 0.0]);
    // The tail: from the foot, aft and rising on the wind.
    let p = |t: f32| {
        Vec3::new(
            0.040 * (t * 7.0).sin(),
            0.030 + 0.055 * t + 0.030 * (t * 5.0).sin(),
            0.010 - 0.62 * t,
        )
    };
    let way: Vec<Vec3> = (0..=9).map(|i| p(i as f32 / 9.0)).collect();
    c.line(stock::HEMP, &way, 0.0040);
    for i in 1..6 {
        let t = i as f32 / 5.5;
        for e in [-1.0f32, 1.0] {
            let wing = [[0.0, -0.004], [0.034, -0.018], [0.034, 0.018], [0.0, 0.004]];
            c.sheet_turned(
                if i % 2 == 0 { bows } else { cloth[1] },
                &wing,
                p(t).to_array(),
                fp4(Quat::from_rotation_x(-0.5)
                    * Quat::from_rotation_z(if e > 0.0 { 0.25 } else { PI - 0.25 })),
            );
        }
    }
    c
}

/// A cat that sits up and looks to +Z, her tail over the edge.
pub(crate) fn sitting_cat([fur, bib]: [Coat; 2], collar: Coat) -> Work {
    let mut w = Work::new();
    let v = Vec3::new;
    w.drum(fur, [0.052, 0.075], [0.0, 0.036, -0.022], UPRIGHT, 0.18)
        .rod(fur, [0.0, 0.040, -0.020], [0.0, 0.142, 0.010], 0.050, 0.34)
        .rod(bib, [0.0, 0.050, 0.014], [0.0, 0.132, 0.026], 0.028, 0.20)
        .drum(
            collar,
            [0.034, 0.012],
            [0.0, 0.146, 0.012],
            fp4(Quat::from_rotation_x(0.2)),
            0.0,
        );
    for e in [-1.0f32, 1.0] {
        w.rod(
            fur,
            [e * 0.020, 0.0, 0.040],
            [e * 0.018, 0.090, 0.022],
            0.0125,
            0.0,
        )
        .block(bib, [0.022, 0.013, 0.030], [e * 0.020, 0.0065, 0.048]);
    }
    let head = v(0.0, 0.180, 0.018);
    let fore = along(Vec3::Z);
    w.drum(fur, [0.040, 0.058], head.to_array(), fore, 0.18)
        .drum(
            bib,
            [0.017, 0.016],
            (head + v(0.0, -0.011, 0.032)).to_array(),
            fore,
            0.3,
        )
        .block(
            PINK,
            [0.009, 0.006, 0.006],
            (head + v(0.0, -0.004, 0.041)).to_array(),
        );
    for e in [-1.0f32, 1.0] {
        w.stump(
            fur,
            [0.024, 0.034, 0.012],
            (head + v(e * 0.024, 0.044, -0.004)).to_array(),
            fp4(Quat::from_rotation_z(-e * 0.22)),
            0.75,
        )
        .block(
            LEAF.shade(3.0),
            [0.012, 0.010, 0.005],
            (head + v(e * 0.015, 0.008, 0.029)).to_array(),
        )
        .block(
            stock::SHADE,
            [0.0035, 0.010, 0.006],
            (head + v(e * 0.015, 0.008, 0.0295)).to_array(),
        );
        for up in [-0.010f32, -0.004] {
            w.bar(
                bib,
                (head + v(e * 0.012, -0.010, 0.036)).to_array(),
                (head + v(e * 0.052, up - 0.004, 0.034)).to_array(),
                0.0025,
            );
        }
    }
    // Stripes on her back, where the driver behind does not see her face.
    for i in 0..3 {
        let y = 0.070 + 0.024 * i as f32;
        w.drum(
            fur.shade(0.5),
            [0.0485 - 0.0045 * i as f32, 0.008],
            [0.0, y, -0.012 + 0.008 * i as f32],
            fp4(Quat::from_rotation_x(0.28)),
            0.0,
        );
    }
    wire(
        &mut w,
        fur,
        &[
            v(0.030, 0.016, -0.050),
            v(0.068, 0.014, -0.030),
            v(0.078, 0.012, 0.016),
            v(0.056, 0.014, 0.050),
            v(0.030, 0.018, 0.064),
        ],
        0.0105,
    );
    w
}

/// A hat with a hard round crown.
pub(crate) fn bowler(felt: Coat) -> Work {
    let mut w = Work::new();
    w.drum(felt, [0.078, 0.008], [0.0, 0.006, 0.0], UPRIGHT, 0.0)
        .drum(STRAP, [0.0535, 0.018], [0.0, 0.017, 0.0], UPRIGHT, 0.0)
        .drum(felt, [0.052, 0.046], [0.0, 0.031, 0.0], UPRIGHT, 0.10)
        .drum(felt, [0.047, 0.020], [0.0, 0.062, 0.0], UPRIGHT, 0.45);
    w
}

/// An umbrella, furled, standing on its point.
pub(crate) fn umbrella(cloth: Coat, wood: Coat) -> Work {
    let mut w = Work::new();
    let turn = Quat::from_rotation_z(-0.16);
    let at = |y: f32| (turn * Vec3::Y * y).to_array();
    w.rod(cloth, at(0.27), at(0.02), 0.026, 0.65)
        .bar(wood, at(0.0), at(0.33), 0.0108)
        .rod(cloth, at(0.262), at(0.290), 0.026, 0.55);
    let crook: Vec<Vec3> = (0..=5)
        .map(|i| {
            let a = PI * i as f32 / 5.0;
            turn * Vec3::new(0.022 - 0.022 * a.cos(), 0.33 + 0.022 * a.sin(), 0.0)
        })
        .collect();
    wire(&mut w, wood, &crook, 0.0065);
    w
}

/// A basket slung by its back (-Z): `[0.17, 0.125, 0.10]` and open.
pub(crate) fn pannier(weave: Coat) -> Work {
    let mut w = Work::new();
    w.stump(
        weave,
        [0.17, 0.115, 0.10],
        [0.0, 0.058, 0.050],
        fp4(Quat::from_rotation_z(PI)),
        0.18,
    )
    .block(stock::SHADE, [0.150, 0.006, 0.080], [0.0, 0.1165, 0.050]);
    for e in [-1.0f32, 1.0] {
        w.block(
            weave.shade(0.75),
            [0.186, 0.018, 0.013],
            [0.0, 0.117, 0.050 + e * 0.050],
        )
        .block(
            weave.shade(0.75),
            [0.013, 0.018, 0.100],
            [e * 0.0865, 0.117, 0.050],
        )
        .block(STRAP, [0.016, 0.110, 0.108], [e * 0.045, 0.063, 0.050]);
    }
    w.block(
        weave.shade(0.82),
        [0.160, 0.010, 0.104],
        [0.0, 0.040, 0.050],
    )
    .block(
        weave.shade(0.82),
        [0.166, 0.010, 0.106],
        [0.0, 0.080, 0.050],
    );
    w
}

/// Three long loaves standing in a [`pannier`].
pub(crate) fn loaves() -> Work {
    const CRUST: Coat = Coat::new([0.66, 0.38, 0.12], 0.85);
    let mut w = Work::new();
    for (x, z, tall, lean) in [
        (-0.045f32, 0.040f32, 0.330f32, 0.14f32),
        (0.004, 0.062, 0.370, -0.03),
        (0.050, 0.042, 0.300, -0.20),
    ] {
        let turn = Quat::from_rotation_z(lean);
        let at = |y: f32| Vec3::new(x, 0.05, z) + turn * Vec3::Y * y;
        w.rod(
            CRUST,
            at(0.0).to_array(),
            at(tall - 0.05).to_array(),
            0.025,
            0.0,
        )
        .rod(
            CRUST,
            at(tall - 0.054).to_array(),
            at(tall).to_array(),
            0.025,
            0.55,
        );
        for i in 0..4 {
            let y = 0.105 + 0.052 * i as f32;
            if y > tall - 0.06 {
                break;
            }
            w.drum(
                stock::LIME.shade(0.85),
                [0.0265, 0.009],
                at(y).to_array(),
                fp4(turn * Quat::from_rotation_z(0.45)),
                0.0,
            );
        }
    }
    w
}

/// Newspapers rolled up in a [`pannier`], a band about each.
pub(crate) fn papers() -> Work {
    let mut w = Work::new();
    for (i, (x, z)) in [
        (-0.052f32, 0.034f32),
        (0.0, 0.040),
        (0.052, 0.034),
        (-0.026, 0.070),
        (0.028, 0.070),
    ]
    .into_iter()
    .enumerate()
    {
        let turn = Quat::from_rotation_z(-x * 2.2) * Quat::from_rotation_x(0.20 * (hop(i) - 0.3));
        let at = |y: f32| (Vec3::new(x, 0.03, z) + turn * Vec3::Y * y).to_array();
        let tall = 0.165 + 0.045 * hop(i + 3);
        w.rod(stock::LIME, at(0.0), at(tall), 0.0215, 0.0)
            .rod(RED, at(tall * 0.78), at(tall * 0.78 + 0.010), 0.0225, 0.0)
            .rod(
                stock::SHADE,
                at(tall - 0.002),
                at(tall + 0.0012),
                0.013,
                0.0,
            );
    }
    w
}

/// A postman's bag slung by its back (-Z), its flap buckled down.
pub(crate) fn mail_bag(cloth: Coat, badge: Coat) -> Work {
    let mut w = Work::new();
    w.stump(
        cloth,
        [0.19, 0.150, 0.085],
        [0.0, 0.050, 0.042],
        UPRIGHT,
        0.12,
    )
    .block(
        cloth.shade(0.72),
        [0.176, 0.075, 0.012],
        [0.0, 0.094, 0.083],
    )
    .block(
        cloth.shade(0.72),
        [0.176, 0.012, 0.092],
        [0.0, 0.128, 0.040],
    );
    for e in [-1.0f32, 1.0] {
        w.block(STRAP, [0.016, 0.110, 0.007], [e * 0.052, 0.074, 0.091])
            .block(badge, [0.024, 0.018, 0.010], [e * 0.052, 0.052, 0.092]);
    }
    w.block(stock::LIME, [0.046, 0.030, 0.006], [0.0, 0.094, 0.0905]);
    w
}

/// A kettle in enamel, its spout to +X.
pub(crate) fn kettle(enamel: Coat) -> Work {
    let mut w = Work::new();
    w.drum(enamel, [0.046, 0.060], [0.0, 0.030, 0.0], UPRIGHT, 0.28)
        .drum(enamel, [0.026, 0.018], [0.0, 0.059, 0.0], UPRIGHT, 0.2)
        .stump(
            stock::BRASS,
            [0.0126, 0.012, 0.0126],
            [0.0, 0.072, 0.0],
            UPRIGHT,
            0.0,
        )
        .rod(enamel, [0.034, 0.026, 0.0], [0.074, 0.062, 0.0], 0.011, 0.4);
    let arc: Vec<Vec3> = (0..=5)
        .map(|i| {
            let a = 0.15 + (PI - 0.3) * i as f32 / 5.0;
            Vec3::new(0.031 * a.cos(), 0.044 + 0.052 * a.sin(), 0.0)
        })
        .collect();
    for pair in arc.windows(2) {
        w.bar(stock::IRON, pair[0].to_array(), pair[1].to_array(), 0.0065);
    }
    w
}

/// A mug with tea in it, its handle to +X.
pub(crate) fn mug(enamel: Coat) -> Work {
    let mut w = Work::new();
    w.drum(enamel, [0.021, 0.040], [0.0, 0.020, 0.0], UPRIGHT, 0.0)
        .drum(BLUE, [0.0215, 0.005], [0.0, 0.039, 0.0], UPRIGHT, 0.0)
        .drum(
            TAN.shade(0.6),
            [0.017, 0.004],
            [0.0, 0.0405, 0.0],
            UPRIGHT,
            0.0,
        )
        .block(enamel, [0.016, 0.006, 0.007], [0.026, 0.031, 0.0])
        .block(enamel, [0.016, 0.006, 0.007], [0.026, 0.011, 0.0])
        .block(enamel, [0.006, 0.026, 0.007], [0.034, 0.021, 0.0]);
    w
}

/// A ship's wheel `r` to its rim, its axis Z, with a handle to every spoke.
pub(crate) fn ships_wheel([wood, brass]: [Coat; 2], r: f32) -> Work {
    let mut w = Work::new();
    w.annulus(wood, [r, r * 0.20, r * 0.17], 12, 0.0);
    let mut spoke = Work::new();
    spoke
        .bar(wood, [0.0, 0.0, 0.0], [0.0, r * 1.02, 0.0], r * 0.105)
        .rod(
            wood,
            [0.0, r * 1.02, 0.0],
            [0.0, r * 1.42, 0.0],
            r * 0.085,
            0.2,
        );
    w.dialled(&spoke, 8);
    w.coin(brass, [r * 0.24, r * 0.30], [0.0; 3]);
    w
}

/// A full sack tied at the neck, a tag on it; 0.20 high times `fat`.
pub(crate) fn sack(cloth: Coat, tie: Coat, fat: f32) -> Work {
    let mut w = Work::new();
    let v = Vec3::new;
    w.drum(
        cloth,
        [0.066, 0.060],
        [0.0, 0.028, 0.0],
        fp4(Quat::from_rotation_x(PI)),
        0.14,
    )
    .drum(cloth, [0.066, 0.085], [0.0, 0.099, 0.0], UPRIGHT, 0.52)
    .drum(tie, [0.027, 0.012], [0.0, 0.144, 0.0], UPRIGHT, 0.0)
    .drum(
        cloth,
        [0.043, 0.034],
        [0.002, 0.164, 0.0],
        fp4(Quat::from_rotation_x(PI)),
        0.45,
    );
    // Two creases, and the tag on its string.
    for a in [0.6f32, 2.4, 4.3] {
        let out = v(a.cos(), 0.0, a.sin());
        w.strip(
            cloth.shade(0.72),
            [out * 0.063 + Vec3::Y * 0.050, out * 0.036 + Vec3::Y * 0.136],
            [0.007, 0.008],
            out,
        );
    }
    w.block_turned(
        stock::LIME,
        [0.030, 0.044, 0.004],
        [0.020, 0.112, 0.036],
        fp4(Quat::from_rotation_x(-0.45)),
    );
    w.scaled(fat)
}

/// Lumps of something black heaped about `at` within `half` of it, each about
/// `big` across.
pub(crate) fn lumps(w: &mut Work, coat: Coat, at: Vec3, half: [f32; 3], big: f32, n: usize) {
    for i in 0..n {
        let a = i as f32 * 2.399_963;
        let r = ((i as f32 + 0.5) / n as f32).sqrt();
        let size = big * (0.75 + 0.55 * hop(i));
        let p = at
            + Vec3::new(
                half[0] * r * a.cos(),
                half[1] * (1.0 - r * r) - size * 0.12,
                half[2] * r * a.sin(),
            );
        w.block_turned(
            [coat, coat.shade(1.9)][i % 2],
            [size, size * 0.80, size * 0.92],
            p.to_array(),
            fp4(Quat::from_rotation_y(a) * Quat::from_rotation_x(0.6 * hop(i + 2))),
        );
    }
}

/// An open sack of coal.
pub(crate) fn coal_sack(cloth: Coat) -> Work {
    let mut w = Work::new();
    w.drum(cloth, [0.072, 0.110], [0.0, 0.053, 0.0], UPRIGHT, 0.12)
        .drum(
            cloth.shade(0.72),
            [0.070, 0.022],
            [0.0, 0.114, 0.0],
            UPRIGHT,
            0.0,
        )
        .drum(
            stock::SHADE,
            [0.061, 0.008],
            [0.0, 0.123, 0.0],
            UPRIGHT,
            0.0,
        );
    lumps(
        &mut w,
        stock::SHADE,
        Vec3::Y * 0.124,
        [0.042, 0.020, 0.042],
        0.034,
        6,
    );
    w
}

/// A heap of coal `r` across half, on a board.
pub(crate) fn coal_heap(r: f32) -> Work {
    let mut w = Work::new();
    w.drum(
        stock::SHADE,
        [r * 0.86, r * 0.50],
        [0.0, r * 0.25, 0.0],
        UPRIGHT,
        0.62,
    );
    lumps(
        &mut w,
        stock::SHADE,
        Vec3::Y * r * 0.10,
        [r * 0.80, r * 0.48, r * 0.80],
        r * 0.34,
        16,
    );
    w
}

/// A shovel standing on its blade.
pub(crate) fn shovel(wood: Coat) -> Work {
    let mut w = Work::new();
    let blade = [
        [-0.034, 0.075],
        [-0.036, 0.018],
        [0.0, -0.012],
        [0.036, 0.018],
        [0.034, 0.075],
    ];
    w.sheet(stock::IRON, &blade, 0.0)
        .bar(stock::IRON, [0.0, 0.060, 0.0], [0.0, 0.105, 0.0], 0.018)
        .bar(wood, [0.0, 0.095, 0.0], [0.0, 0.265, 0.0], 0.0144)
        .bar(wood, [-0.026, 0.268, 0.0], [0.026, 0.268, 0.0], 0.013);
    w
}

/// A mop in its pail.
pub(crate) fn bucket_and_mop([wood, iron]: [Coat; 2]) -> Work {
    let mut w = Work::new();
    let down = fp4(Quat::from_rotation_x(PI));
    w.drum(wood, [0.062, 0.090], [0.0, 0.045, 0.0], down, 0.20);
    for (y, r) in [(0.022f32, 0.0535f32), (0.070, 0.0595)] {
        w.drum(iron, [r, 0.010], [0.0, y, 0.0], UPRIGHT, 0.0);
    }
    w.drum(stock::LIME, [0.054, 0.006], [0.0, 0.088, 0.0], UPRIGHT, 0.0);
    let lean = Quat::from_rotation_z(-0.42);
    let foot = Vec3::new(-0.030, 0.080, 0.0);
    let at = |y: f32| foot + lean * Vec3::Y * y;
    w.bar(TAN, at(-0.02).to_array(), at(0.34).to_array(), 0.0135)
        .rod(
            stock::LIME,
            at(0.33).to_array(),
            at(0.39).to_array(),
            0.030,
            0.45,
        );
    for i in 0..7 {
        let a = TAU * i as f32 / 7.0;
        let out = lean * Vec3::new(0.030 * a.cos(), 0.0, 0.030 * a.sin());
        w.bar(
            stock::LIME,
            (at(0.35) + out * 0.7).to_array(),
            (at(0.29) + out * 1.4 - Vec3::Y * 0.018).to_array(),
            0.012,
        );
    }
    w
}

/// A post box on a foot, its slot to -Z, with a yellow horn on it.
pub(crate) fn post_box([paint, dark]: [Coat; 2], horn: Coat) -> Work {
    let mut w = Work::new();
    w.block(paint, [0.130, 0.150, 0.095], [0.0, 0.088, 0.0])
        .block(dark, [0.144, 0.014, 0.108], [0.0, 0.166, 0.0])
        .block(dark, [0.140, 0.016, 0.104], [0.0, 0.008, 0.0])
        .block(dark, [0.082, 0.012, 0.006], [0.0, 0.136, -0.047])
        .block(
            paint.shade(1.5),
            [0.092, 0.006, 0.012],
            [0.0, 0.146, -0.050],
        );
    // A post horn: a bell, a loop, a mouthpiece.
    let mut h = Work::new();
    h.annulus(horn, [0.017, 0.006, 0.006], 8, 0.0)
        .bar(horn, [-0.034, 0.017, 0.0], [0.010, 0.017, 0.0], 0.006)
        .rod(horn, [0.036, 0.017, 0.0], [0.006, 0.017, 0.0], 0.011, 0.6);
    w.put(&h, Vec3::new(0.0, 0.082, -0.050), Quat::from_rotation_y(PI));
    w
}

/// A parcel of the largest size, tied with ribbon to a bow on top.
pub(crate) fn great_parcel(size: [f32; 3], paper: Coat, ribbon: Coat) -> Work {
    let [w, h, d] = size;
    let mut c = Work::new();
    let wide = w * 0.105;
    c.block(paper, size, [0.0, h / 2.0, 0.0])
        .block(ribbon, [wide, h + 0.007, d + 0.007], [0.0, h / 2.0, 0.0])
        .block(ribbon, [w + 0.007, h + 0.005, wide], [0.0, h / 2.0, 0.0])
        // The paper's fold, and a label.
        .block(
            paper.shade(0.70),
            [w * 0.30, 0.004, d + 0.004],
            [-w * 0.30, h * 0.985, 0.0],
        )
        .block_turned(
            stock::LIME,
            [w * 0.24, 0.005, d * 0.20],
            [w * 0.27, h + 0.001, -d * 0.26],
            fp4(Quat::from_rotation_y(0.12)),
        );
    let top = Vec3::Y * (h + 0.004);
    let loop_ = [
        [0.0, 0.0],
        [0.030, 0.034],
        [0.078, 0.046],
        [0.094, 0.018],
        [0.074, -0.008],
        [0.030, -0.006],
    ];
    let end = [
        [0.0, 0.006],
        [0.0, -0.014],
        [0.082, -0.030],
        [0.070, -0.010],
        [0.088, 0.004],
    ];
    for (a, up) in [
        (0.35f32, 0.55f32),
        (0.35 + PI, 0.55),
        (1.9, 0.40),
        (1.9 + PI, 0.40),
    ] {
        let mut one = Work::new();
        for z in [-0.011f32, 0.011] {
            one.sheet(ribbon, &loop_, z);
        }
        c.put(
            &one.scaled(w / 0.27),
            top,
            Quat::from_rotation_y(a) * Quat::from_rotation_z(up - 0.35),
        );
    }
    for a in [1.1f32, 1.1 + PI] {
        let mut one = Work::new();
        one.sheet_turned(ribbon, &end, [0.0; 3], faced(Vec3::Z, Vec3::Y));
        c.put(
            &one.scaled(w / 0.27),
            top + Vec3::Y * 0.006,
            Quat::from_rotation_y(a),
        );
    }
    ball(&mut c, ribbon, 0.017 * w / 0.27, top + Vec3::Y * 0.012);
    c
}

/// A bass drum on its feet, its skins fore and aft, its lacing in zigzags,
/// two sticks on top.
pub(crate) fn bass_drum([skin, shell, hoop]: [Coat; 3]) -> Work {
    let [r, deep] = [0.120f32, 0.105f32];
    let mut w = Work::new();
    let fore = along(Vec3::Z);
    let at = |z: f32| [0.0, r + 0.012, z];
    w.drum(shell, [r * 0.965, deep], at(0.0), fore, 0.0).drum(
        skin,
        [r * 0.93, deep + 0.010],
        at(0.0),
        fore,
        0.0,
    );
    for e in [-1.0f32, 1.0] {
        let mut ring = Work::new();
        ring.annulus(hoop, [r * 0.99, r * 0.11, 0.018], 14, 0.0);
        w.put(&ring, Vec3::from(at(e * deep * 0.47)), Quat::IDENTITY)
            .block(
                STRAP,
                [0.030, 0.026, deep * 1.05],
                [e * r * 0.55, 0.012, 0.0],
            );
    }
    for i in 0..10 {
        let [a, b] = [i as f32, i as f32 + 0.5].map(|t| t * TAU / 10.0);
        let on = |a: f32, z: f32| {
            Vec3::new(a.cos() * r * 1.0, r + 0.012 + a.sin() * r * 1.0, z).to_array()
        };
        w.bar(stock::LIME, on(a, -deep * 0.42), on(b, deep * 0.42), 0.005)
            .bar(
                stock::LIME,
                on(b, deep * 0.42),
                on(b + TAU / 20.0, -deep * 0.42),
                0.005,
            );
    }
    let top = 2.0 * r + 0.020;
    for (x, e) in [(-0.020f32, 0.25f32), (0.022, -0.18)] {
        // Each end lies on a hoop.
        let end = Vec3::new(x + e * 0.12, top - 0.003, 0.052);
        w.bar(TAN, [x, top - 0.003, -0.050], end.to_array(), 0.009);
        ball(&mut w, stock::LIME, 0.019, end);
    }
    w
}

/// A tuba stood on its bow, its bell up and a little to -Z.
pub(crate) fn tuba([brass, dark]: [Coat; 2]) -> Work {
    let mut w = Work::new();
    let v = Vec3::new;
    let lean = Quat::from_rotation_x(-0.12);
    let p = |x: f32, y: f32, z: f32| lean * v(x, y, z);
    // The bell on its throat.
    w.rod(
        brass,
        p(0.030, 0.345, 0.0).to_array(),
        p(0.030, 0.270, 0.0).to_array(),
        0.092,
        0.48,
    )
    .rod(
        brass,
        p(0.030, 0.275, 0.0).to_array(),
        p(0.034, 0.090, 0.0).to_array(),
        0.049,
        0.42,
    )
    .rod(
        brass,
        p(0.030, 0.340, 0.0).to_array(),
        p(0.030, 0.351, 0.0).to_array(),
        0.097,
        0.0,
    )
    .rod(
        dark,
        p(0.030, 0.3505, 0.0).to_array(),
        p(0.030, 0.3535, 0.0).to_array(),
        0.074,
        0.0,
    );
    // The great bow, round the foot and up the other side.
    let bow: Vec<Vec3> = (0..=6)
        .map(|i| {
            let a = PI * i as f32 / 6.0;
            p(-0.014 + 0.048 * a.cos(), 0.094 - 0.066 * a.sin(), 0.0)
        })
        .collect();
    w.line(brass, &bow, 0.027);
    let up = [
        p(-0.062, 0.090, 0.0),
        p(-0.062, 0.230, 0.0),
        p(-0.044, 0.262, 0.0),
        p(-0.020, 0.262, 0.0),
    ];
    w.line(brass, &up, 0.019);
    // The valves on the stay that joins them to the bell, their caps, the
    // pipe to the mouthpiece.
    w.bar(
        brass,
        p(-0.046, 0.160, 0.032).to_array(),
        p(0.034, 0.160, 0.016).to_array(),
        0.010,
    );
    for i in 0..3 {
        let x = -0.040 + 0.026 * i as f32;
        w.rod(
            brass,
            p(x, 0.120, 0.034).to_array(),
            p(x, 0.200, 0.034).to_array(),
            0.0115,
            0.0,
        )
        .bar(
            stock::LIME,
            p(x, 0.206, 0.034).to_array(),
            p(x, 0.212, 0.034).to_array(),
            0.0171,
        )
        .bar(
            brass,
            p(x, 0.198, 0.034).to_array(),
            p(x, 0.208, 0.034).to_array(),
            0.0081,
        );
    }
    let pipe = [
        p(-0.056, 0.140, 0.020),
        p(-0.090, 0.200, 0.040),
        p(-0.086, 0.256, 0.066),
    ];
    wire(&mut w, brass, &pipe, 0.0075);
    w.rod(
        brass,
        pipe[2].to_array(),
        p(-0.084, 0.268, 0.078).to_array(),
        0.013,
        0.0,
    );
    w
}

// ---------------------------------------------------------------------------
// The runabout's goods
// ---------------------------------------------------------------------------

/// A gramophone with its record on and its crank out, the horn to +Z.
pub(crate) fn gramophone(wood: Coat, horn: Coat) -> Work {
    let mut w = Work::new();
    let v = Vec3::new;
    w.block(wood, [0.150, 0.062, 0.150], [0.0, 0.035, 0.0])
        .block(wood.shade(0.6), [0.166, 0.010, 0.166], [0.0, 0.006, 0.0])
        .block(wood.shade(1.3), [0.160, 0.008, 0.160], [0.0, 0.069, 0.0])
        .drum(
            stock::SHADE,
            [0.060, 0.008],
            [0.0, 0.077, 0.010],
            UPRIGHT,
            0.0,
        )
        .drum(RED, [0.020, 0.010], [0.0, 0.078, 0.010], UPRIGHT, 0.0)
        .bar(
            stock::BRASS,
            [0.075, 0.036, 0.0],
            [0.104, 0.036, 0.0],
            0.009,
        )
        .bar(
            stock::BRASS,
            [0.102, 0.036, 0.0],
            [0.102, 0.066, 0.012],
            0.009,
        );
    // The horn: a neck that rises aft, and a flare that opens forward.
    let neck = [
        v(0.0, 0.082, 0.004),
        v(0.0, 0.120, -0.066),
        v(0.0, 0.176, -0.060),
    ];
    wire(&mut w, stock::BRASS, &neck, 0.008);
    let way = v(0.0, 0.50, 0.86).normalize();
    let mut at = neck[2];
    for (long, wide, narrow) in [(0.050f32, 0.026f32, 0.55f32), (0.042, 0.056, 0.50)] {
        // A drum narrows to its top, so it stands on its mouth.
        w.drum(
            horn,
            [wide, long],
            (at + way * long * 0.5).to_array(),
            along(-way),
            narrow,
        );
        at += way * long * 0.96;
    }
    w.drum(
        horn,
        [0.086, 0.030],
        (at + way * 0.012).to_array(),
        along(-way),
        0.32,
    )
    .drum(
        stock::SHADE,
        [0.074, 0.006],
        (at + way * 0.0265).to_array(),
        along(way),
        0.0,
    )
    .drum(
        stock::BRASS,
        [0.020, 0.010],
        (at + way * 0.027).to_array(),
        along(way),
        0.4,
    );
    w
}

/// A board's outline along Z, `long` and `wide`, sharper forward.
fn board_outline(long: f32, wide: f32) -> Vec<[f32; 2]> {
    let half = |t: f32| wide / 2.0 * (PI * t.powf(0.80)).sin().max(0.0).powf(0.58);
    let ts = [0.03f32, 0.14, 0.32, 0.55, 0.78, 0.93];
    let mut out = vec![[0.0, long / 2.0]];
    out.extend(ts.iter().map(|&t| [half(t), (0.5 - t) * long]));
    out.push([0.0, -long / 2.0]);
    out.extend(ts.iter().rev().map(|&t| [-half(t), (0.5 - t) * long]));
    out
}

/// A surf board lying on its fins' side up: `long` along Z, its nose to +Z,
/// a stripe down it and its fin aft.
pub(crate) fn surf_board([foam, stripe]: [Coat; 2], [long, wide]: [f32; 2]) -> Work {
    let mut w = Work::new();
    // A sheet has no thickness: three of them, a hand's breadth of foam.
    let up = faced(Vec3::Z, Vec3::Y);
    let shape = board_outline(long, wide);
    for (y, by, coat) in [
        (0.006f32, 0.94f32, stripe),
        (0.013, 0.985, foam.shade(0.80)),
        (0.020, 1.0, foam.shade(0.80)),
        (0.027, 0.985, foam),
    ] {
        let cut: Vec<[f32; 2]> = shape.iter().map(|p| p.map(|v| v * by)).collect();
        w.sheet_turned(coat, &cut, [0.0, y, 0.0], up);
    }
    w.block(
        foam.shade(0.80),
        [wide * 0.72, 0.018, long * 0.62],
        [0.0, 0.015, -0.02 * long],
    )
    .block(
        foam.shade(0.80),
        [wide * 0.40, 0.016, long * 0.86],
        [0.0, 0.015, 0.0],
    );
    w.block(
        stripe,
        [wide * 0.10, 0.004, long * 0.955],
        [0.0, 0.0285, 0.0],
    );
    for e in [-1.0f32, 1.0] {
        w.block_turned(
            stripe,
            [wide * 0.10, 0.004, long * 0.30],
            [e * wide * 0.20, 0.0283, long * 0.21],
            fp4(Quat::from_rotation_y(e * 0.10)),
        );
    }
    let fin: [[f32; 2]; 4] = [[0.0, 0.0], [0.075, 0.0], [0.010, 0.078], [-0.012, 0.070]];
    for x in [-0.003f32, 0.003] {
        w.sheet_turned(
            stripe,
            &fin,
            [x, 0.027, -long * 0.36],
            faced(Vec3::Y, Vec3::X),
        );
    }
    w
}

/// Two water skis side by side along Z, their tips to +Z turned up.
pub(crate) fn water_skis([wood, stripe]: [Coat; 2], long: f32) -> Work {
    let mut one = Work::new();
    let h = long / 2.0;
    one.block(
        wood,
        [0.072, 0.012, long * 0.84],
        [0.0, 0.010, -long * 0.08],
    )
    .block(
        stripe,
        [0.014, 0.004, long * 0.80],
        [0.0, 0.0175, -long * 0.08],
    );
    let tip = [
        Vec3::new(0.0, 0.010, h - long * 0.165),
        Vec3::new(0.0, 0.022, h - long * 0.085),
        Vec3::new(0.0, 0.052, h),
    ];
    for (i, pair) in tip.windows(2).enumerate() {
        w_strip(&mut one, wood, pair, [0.072 - 0.018 * i as f32, 0.012]);
    }
    one.block(stripe, [0.074, 0.016, 0.030], [0.0, 0.012, -h + 0.05]);
    // The shoe.
    one.block(stock::SHADE, [0.060, 0.010, 0.150], [0.0, 0.021, -0.040])
        .rod(
            stock::SHADE,
            [-0.034, 0.018, 0.020],
            [0.034, 0.018, 0.020],
            0.026,
            0.0,
        )
        .block(stock::SHADE, [0.058, 0.050, 0.020], [0.0, 0.040, -0.106]);
    let mut w = Work::new();
    w.put(
        &one,
        Vec3::new(-0.046, 0.0, 0.0),
        Quat::from_rotation_y(0.03),
    )
    .put(
        &one,
        Vec3::new(0.046, 0.0, -0.035),
        Quat::from_rotation_y(-0.02),
    );
    w
}

fn w_strip(w: &mut Work, coat: Coat, pair: &[Vec3], size: [f32; 2]) {
    let lap = (pair[1] - pair[0]).normalize_or_zero() * 0.004;
    w.strip(coat, [pair[0] - lap, pair[1] + lap], size, Vec3::Y);
}

/// The tow line of a pair of skis, coiled, its handle laid on it.
pub(crate) fn tow_line(grip: Coat) -> Work {
    let mut w = super::ropework::coil(0.085, 1.35);
    w.rod(
        grip,
        [-0.075, 0.066, 0.030],
        [0.075, 0.066, 0.030],
        0.013,
        0.0,
    )
    .bar(
        stock::HEMP,
        [-0.066, 0.066, 0.030],
        [0.0, 0.050, -0.060],
        0.0108,
    )
    .bar(
        stock::HEMP,
        [0.066, 0.066, 0.030],
        [0.0, 0.050, -0.060],
        0.0108,
    );
    w
}

/// A diver's helmet: a brass globe on its collar, three ports in it, the
/// front one to +Z.
pub(crate) fn helmet(brass: Coat, glass: Coat) -> Work {
    let mut w = Work::new();
    let v = Vec3::new;
    let c = v(0.0, 0.128, 0.0);
    w.drum(
        brass.shade(0.75),
        [0.112, 0.026],
        [0.0, 0.013, 0.0],
        UPRIGHT,
        0.12,
    )
    .drum(brass, [0.094, 0.026], [0.0, 0.038, 0.0], UPRIGHT, 0.22);
    // The globe, in four rings.
    let down = fp4(Quat::from_rotation_x(PI));
    w.drum(brass, [0.088, 0.036], [0.0, 0.066, 0.0], down, 0.16)
        .drum(brass, [0.088, 0.068], [0.0, 0.118, 0.0], UPRIGHT, 0.0)
        .drum(brass, [0.088, 0.034], [0.0, 0.169, 0.0], UPRIGHT, 0.26)
        .drum(brass, [0.066, 0.022], [0.0, 0.196, 0.0], UPRIGHT, 0.50)
        .drum(
            brass.shade(0.75),
            [0.014, 0.020],
            [0.0, 0.212, 0.0],
            UPRIGHT,
            0.0,
        );
    for turn in [0.0f32, 1.25, -1.25] {
        let q = Quat::from_rotation_y(turn);
        let mut port = Work::new();
        port.coin(brass.shade(1.25), [0.046, 0.030], [0.0, 0.0, 0.086])
            .coin(glass, [0.034, 0.034], [0.0, 0.0, 0.086]);
        for x in [-0.013f32, 0.013] {
            port.block(brass.shade(0.75), [0.005, 0.064, 0.005], [x, 0.0, 0.105]);
        }
        w.put(&port, c, q);
    }
    for i in 0..6 {
        let a = TAU * i as f32 / 6.0 + 0.3;
        w.stump(
            brass.shade(1.25),
            [0.0162, 0.014, 0.0162],
            [0.098 * a.cos(), 0.030, 0.098 * a.sin()],
            UPRIGHT,
            0.0,
        );
    }
    w
}

/// A pair of flippers laid one on the other, their blades to +Z.
pub(crate) fn flippers(rubber: Coat) -> Work {
    let mut one = Work::new();
    let blade: [[f32; 2]; 6] = [
        [-0.030, 0.0],
        [0.030, 0.0],
        [0.056, 0.150],
        [0.020, 0.138],
        [-0.020, 0.138],
        [-0.056, 0.150],
    ];
    one.sheet_turned(rubber, &blade, [0.0, 0.012, 0.0], faced(Vec3::Z, Vec3::Y));
    for x in [-0.026f32, 0.0, 0.026] {
        one.bar(
            rubber.shade(0.6),
            [x, 0.012, 0.0],
            [x * 1.7, 0.012, 0.132],
            0.007,
        );
    }
    one.block(
        rubber.shade(0.6),
        [0.060, 0.044, 0.075],
        [0.0, 0.012, -0.034],
    );
    let mut w = Work::new();
    w.put(
        &one,
        Vec3::new(-0.030, 0.0, 0.0),
        Quat::from_rotation_y(0.22),
    )
    .put(
        &one,
        Vec3::new(0.034, 0.010, 0.0),
        Quat::from_rotation_y(-0.30),
    );
    w
}

/// A bottle of air in its harness, lying along X.
pub(crate) fn air_bottle(paint: Coat, metal: Coat) -> Work {
    let mut w = Work::new();
    let r = 0.044;
    w.drum(paint, [r, 0.200], [0.0, r, 0.0], along(Vec3::X), 0.0)
        .drum(paint, [r, 0.030], [0.114, r, 0.0], along(Vec3::X), 0.45)
        .drum(metal, [0.014, 0.034], [0.142, r, 0.0], along(Vec3::X), 0.0)
        .drum(metal, [0.012, 0.050], [0.146, r, 0.0], along(Vec3::Z), 0.0);
    for x in [-0.060f32, 0.050] {
        w.drum(
            stock::SHADE,
            [r + 0.004, 0.018],
            [x, r, 0.0],
            along(Vec3::X),
            0.0,
        );
    }
    w
}

/// An ice box, its lid off: bottles and lemons in the ice.
pub(crate) fn ice_box([paint, lining]: [Coat; 2]) -> Work {
    let [w, h, d] = [0.230f32, 0.120f32, 0.150f32];
    let mut c = Work::new();
    c.block(paint, [w, h, d], [0.0, h / 2.0, 0.0])
        .block(lining, [w + 0.010, 0.014, d + 0.010], [0.0, h, 0.0])
        .block(
            Coat::new([0.72, 0.86, 0.92], 0.25),
            [w - 0.030, 0.010, d - 0.030],
            [0.0, h + 0.004, 0.0],
        )
        .block(
            stock::SHADE,
            [w * 0.40, 0.014, d + 0.014],
            [0.0, h * 0.62, 0.0],
        );
    for i in 0..5 {
        let x = -0.080 + 0.040 * i as f32;
        let z = 0.026 * if i % 2 == 0 { 1.0 } else { -1.0 };
        let lean = Quat::from_rotation_z((hop(i) - 0.5) * 0.7);
        let mut one = Work::new();
        one.rod(
            GREEN_GLASS,
            [0.0, -0.02, 0.0],
            [0.0, 0.040, 0.0],
            0.014,
            0.0,
        )
        .rod(
            GREEN_GLASS,
            [0.0, 0.040, 0.0],
            [0.0, 0.070, 0.0],
            0.013,
            0.55,
        )
        .bar(RED, [0.0, 0.066, 0.0], [0.0, 0.076, 0.0], 0.0144);
        c.put(&one, Vec3::new(x, h, z), lean);
    }
    for (x, z) in [(-0.055f32, -0.030f32), (0.058, 0.034)] {
        ball(&mut c, YELLOW, 0.016, Vec3::new(x, h + 0.016, z));
    }
    c
}

/// Half a melon and the slice off it.
pub(crate) fn melon() -> Work {
    let rind = LEAF.shade(1.3);
    let mut w = Work::new();
    let down = fp4(Quat::from_rotation_x(PI));
    w.drum(rind, [0.076, 0.040], [0.0, 0.050, 0.0], down, 0.12)
        .drum(rind, [0.066, 0.032], [0.0, 0.016, 0.0], down, 0.45)
        .drum(stock::LIME, [0.077, 0.006], [0.0, 0.071, 0.0], UPRIGHT, 0.0)
        .drum(RED, [0.069, 0.008], [0.0, 0.072, 0.0], UPRIGHT, 0.0);
    for i in 0..7 {
        let (a, r) = (i as f32 * 2.4, 0.018 + 0.036 * hop(i));
        w.block(
            stock::SHADE,
            [0.006, 0.004, 0.010],
            [r * a.cos(), 0.0765, r * a.sin()],
        );
    }
    w
}

/// A gull stood on one spot, its beak to +Z: it came with the fish.
pub(crate) fn gull() -> Work {
    let mut w = Work::new();
    let v = Vec3::new;
    let white = stock::LIME.shade(1.12);
    let grey = Coat::new([0.34, 0.37, 0.41], 0.85);
    for e in [-1.0f32, 1.0] {
        w.bar(
            YELLOW,
            [e * 0.014, 0.0, 0.0],
            [e * 0.014, 0.048, 0.0],
            0.006,
        )
        .block(YELLOW, [0.022, 0.004, 0.030], [e * 0.014, 0.003, 0.008]);
        // Wings folded, their tips crossed over the tail.
        w.rod(
            grey,
            [e * 0.030, 0.082, 0.028],
            [e * 0.006, 0.078, -0.094],
            0.026,
            0.65,
        );
        w.block(
            stock::SHADE,
            [0.008, 0.006, 0.030],
            [e * 0.006, 0.081, -0.098],
        );
    }
    w.rod(white, [0.0, 0.070, -0.050], [0.0, 0.080, 0.030], 0.036, 0.0)
        .rod(white, [0.0, 0.080, 0.026], [0.0, 0.094, 0.062], 0.036, 0.50)
        .rod(white, [0.0, 0.090, 0.040], [0.0, 0.136, 0.054], 0.022, 0.20);
    let head = v(0.0, 0.146, 0.060);
    ball(&mut w, white, 0.027, head);
    w.bar(
        YELLOW,
        (head + v(0.0, -0.002, 0.018)).to_array(),
        (head + v(0.0, -0.010, 0.056)).to_array(),
        0.0162,
    );
    for e in [-1.0f32, 1.0] {
        w.coin(
            stock::SHADE,
            [0.0045, 0.050],
            [e * 0.020, head.y + 0.006, head.z + 0.004],
        );
    }
    w
}

/// A fishing rod stood on its butt, reel and all, a float at its tip; it
/// leans as it is put.
pub(crate) fn fishing_rod(cane: Coat, metal: Coat, long: f32) -> Work {
    let mut w = Work::new();
    w.bar(stock::CORK, [0.0; 3], [0.0, 0.120, 0.0], 0.018)
        .bar(cane, [0.0, 0.110, 0.0], [0.0, long * 0.60, 0.0], 0.0108)
        .bar(cane, [0.0, long * 0.59, 0.0], [0.0, long, 0.0], 0.0081)
        .drum(
            metal,
            [0.021, 0.024],
            [0.0, 0.136, 0.024],
            along(Vec3::X),
            0.0,
        )
        .block(metal, [0.030, 0.005, 0.005], [0.022, 0.136, 0.036]);
    w.bar(
        stock::LIME,
        [0.0, long * 0.99, 0.0],
        [0.0, long * 0.80, 0.026],
        0.0036,
    );
    ball(&mut w, RED, 0.012, Vec3::new(0.0, long * 0.80, 0.026));
    w
}

/// A cushion `[wide, high, deep]`, buttoned, with its piping.
pub(crate) fn cushion([cloth, piping]: [Coat; 2], [w, h, d]: [f32; 3]) -> Work {
    let mut c = Work::new();
    c.block(cloth, [w, h * 0.70, d], [0.0, h * 0.42, 0.0])
        .block(cloth, [w * 0.84, h, d * 0.82], [0.0, h / 2.0, 0.0])
        .block(
            piping,
            [w * 1.012, h * 0.12, d * 1.015],
            [0.0, h * 0.42, 0.0],
        )
        .block(piping, [w * 0.07, h * 0.08, w * 0.07], [0.0, h, 0.0]);
    c
}

/// A beach ball in six gores of two colours.
pub(crate) fn beach_ball([one, other]: [Coat; 2], r: f32) -> Work {
    let mut w = Work::new();
    let at = |a: f32, t: f32| Vec3::new(t.cos() * a.cos(), 1.0 + t.sin(), t.cos() * a.sin()) * r;
    let ts = [-0.5f32, -0.25, 0.0, 0.25, 0.5].map(|t| t * PI * 0.94);
    for i in 0..12 {
        let [a, b] = [i, i + 1].map(|j| TAU * j as f32 / 12.0);
        let coat = if (i / 2) % 2 == 0 { one } else { other };
        for t in ts.windows(2) {
            let c = [at(a, t[0]), at(b, t[0]), at(b, t[1]), at(a, t[1])];
            let out = c.iter().sum::<Vec3>() / 4.0 - Vec3::Y * r;
            pane(&mut w, coat, &c, out, 0.0);
        }
    }
    w.drum(one, [r * 0.12, 0.004], [0.0, r * 1.995, 0.0], UPRIGHT, 0.0);
    w
}
