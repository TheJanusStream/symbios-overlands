//! The cyclecar's pod: a hull and two decks over the plan's stations, a
//! canopy frame standing open between the decks, what she is sat in under it,
//! the accent strip along each flank and the lamps.
//!
//! Every part here is read off the pod's own skin ([`Fit::on`]), so nothing
//! can float off it or sink into it at any size.

use std::f32::consts::{FRAC_PI_2, PI};

use bevy::math::{Quat, Vec3};

use crate::pds::generator::Generator;
use crate::pds::texture::SovereignMaterialSettings;
use crate::pds::types::Fp3;

use super::super::super::common::{prim, sweep, with_cut};
use super::super::super::craftwork::machine_loads::{
    STRAP, ball, band, dial, dimmed, glazed, pleated_seat, skinned,
};
use super::super::super::craftwork::{Coat, UPRIGHT, Work, along, stock};
use super::{CANOPY, Dress, Fit, SECTION, along_z, solid};
use crate::pds::avatar::default_visuals::lights;

/// How much of the hull is bored out: the well is the inside of the hull and
/// the cut rim is the coaming.
const HOLLOW: f32 = 0.86;

/// How far the canopy's bars stand off the pod's own line (m, on the car of
/// [`DRAWN_AT`](super::DRAWN_AT)).
const FRAME_OFF: f32 = 0.004;

/// The sky in a pane of the canopy: a few streaks are what shows that the
/// frame is glazed.
const GLINT: Coat = Coat::new([0.62, 0.80, 0.90], 0.12);

fn run(f: &Fit, [from, to]: [f32; 2], cut: [f32; 2], m: &SovereignMaterialSettings) -> Generator {
    let path = f.plan.over_pod(f.plan.at(from), f.plan.at(to), 1.0);
    let hollow = if cut[0] > 0.0 { HOLLOW } else { 0.0 };
    let mut node = prim(
        with_cut(sweep(&path, 20, 3, m.clone()), cut, [0.0, 1.0], hollow),
        [0.0; 3],
        UPRIGHT,
    );
    node.transform.scale = Fp3([1.0, SECTION, 1.0]);
    node
}

/// The hull under the widest line, bored, and a deck fore and aft of the
/// canopy over the same stations, so they meet its rim flush. On a two-tone
/// the hull is in the second colour.
pub(super) fn pod(kids: &mut Vec<Generator>, f: &Fit) {
    let c = f.c;
    let lower = c.lower.as_ref().unwrap_or(&c.body);
    kids.push(run(f, [-0.5, 0.5], [0.5, 1.0], lower));
    kids.push(run(f, [CANOPY[1], 0.5], [0.0, 0.5], &c.body));
    kids.push(run(f, [-0.5, CANOPY[0]], [0.0, 0.5], &c.body));
}

/// The accent strip's angle under the widest line (rad), its radius (of the
/// length) and its run along the pod (fractions of the length).
const STRIP_ANG: f32 = 0.10;
const STRIP_R: f32 = 0.0070;
const STRIP_RUN: [f32; 6] = [-0.440, -0.300, -0.100, 0.110, 0.300, 0.440];

/// The accent strip, one line a side ON the pod's skin a little under its
/// widest line: the identity trim, lit on a luminous kit.
pub(super) fn strip(kids: &mut Vec<Generator>, f: &Fit) {
    let r = f.plan.at(STRIP_R);
    for s in [-1.0f32, 1.0] {
        let pts: Vec<([f32; 3], f32)> = STRIP_RUN
            .iter()
            .map(|&zf| (f.on(f.plan.at(zf), s * (FRAC_PI_2 + STRIP_ANG), 0.0).0, r))
            .map(|(p, r)| (p.to_array(), r))
            .collect();
        kids.push(prim(sweep(&pts, 6, 3, f.c.trim.clone()), [0.0; 3], UPRIGHT));
    }
}

/// The canopy: bows over the well, rails along it, and streaks of sky in the
/// panes between them. Each dress has its own: an aeroplane's cage, a leaf's
/// rib and veins, a fish's raked bones, a seed's few long ribs.
pub(super) fn canopy(w: &mut Work, f: &Fit) {
    let (plan, p, k) = (f.plan, f.p, f.k);
    let [aft, fore] = CANOPY;
    // How many bows, how far each one's foot is ahead of its crown (of the
    // length), where the rails run (from the crown), and how thick it is.
    let (bows, rake, rails, r): (usize, f32, &[f32], f32) = match f.kit.dress {
        Dress::Aeroplane => (5, 0.0, &[-1.05, -0.52, 0.0, 0.52, 1.05], 0.0075),
        Dress::Leaf => (5, 0.050, &[0.0], 0.0085),
        Dress::Fish => (4, -0.055, &[-0.62, 0.62], 0.0085),
        Dress::Seed => (3, 0.0, &[-1.10, -0.66, -0.22, 0.22, 0.66, 1.10], 0.0075),
    };
    let at = |zf: f32, a: f32| f.on(plan.at(zf.clamp(aft, fore)), a, FRAME_OFF * k).0;
    for i in 0..bows {
        let crown = aft + (fore - aft) * i as f32 / (bows - 1) as f32;
        // The first and the last lie on the edges of the decks.
        let rake = if i == 0 || i + 1 == bows { 0.0 } else { rake };
        let bow: Vec<Vec3> = (0..=8)
            .map(|j| {
                let a = (j as f32 / 4.0 - 1.0) * FRAC_PI_2;
                at(crown + rake * a.sin().powi(2), a)
            })
            .collect();
        w.line(p.frame, &bow, if rake == 0.0 { r * 1.25 } else { r } * k);
    }
    for &a in rails {
        let rail: Vec<Vec3> = (0..=5)
            .map(|j| at(aft + (fore - aft) * j as f32 / 5.0, a))
            .collect();
        w.line(p.frame, &rail, r * k);
    }
    for s in [-1.0f32, 1.0] {
        let coaming: Vec<Vec3> = (0..=5)
            .map(|j| at(aft + (fore - aft) * j as f32 / 5.0, s * FRAC_PI_2))
            .collect();
        w.line(p.lower.shade(0.75), &coaming, 0.013 * k);
    }
    // The streaks, two to a side and one on the screen, in a cage
    // from rail to rail: a pane of light is held by the bars it shines between.
    let inside = Vec3::new(0.0, 0.0, plan.at((aft + fore) * 0.5));
    let caged = f.kit.dress == Dress::Aeroplane;
    let [low, high] = if caged {
        [0.50f32, 1.08f32]
    } else {
        [0.62, 1.02]
    };
    let lap = if caged { 0.0 } else { 0.02 };
    for (from, to, a, b) in [
        (0.135f32, 0.165f32, low, high),
        (0.095, 0.110, low.min(0.60), high - lap),
        (0.195, 0.215, -0.30, 0.10),
        (0.060, 0.085, lap - high, -low),
    ] {
        let streak = skinned(
            |u, v| {
                f.on(
                    plan.at(from + (to - from) * u + 0.030 * v),
                    a + (b - a) * v,
                    0.0,
                )
                .0
            },
            inside,
        );
        glazed(w, GLINT, &streak, [1, 2], 0.001);
        // A leaf's bows stand wide and raked: there the light runs out in a
        // thread along the pane, from bow to bow.
        if f.kit.dress == Dress::Leaf {
            let (z, a) = ((from + to) * 0.5 + 0.015, (a + b) * 0.5);
            let end = |z: f32| f.on(plan.at(z.clamp(aft, fore)), a, FRAME_OFF * k).0;
            let [p, q] = [end(z - 0.075), end(z + 0.075)];
            w.bar(GLINT, p.to_array(), q.to_array(), 0.005 * k);
        }
    }
}

/// The floor of the well over the datum (m), as a share of the pod's depth.
const FLOOR: f32 = -0.62;

/// The floor of the well at the station `z` (m over the datum).
fn floor(f: &Fit, z: f32) -> f32 {
    f.plan.crown_at(z) * FLOOR
}

/// Where her seat's cushion stands along the pod (of the length), and where
/// the shelf behind it is.
const SEAT: f32 = 0.010;
const SHELF: f32 = -0.143;

/// How high the shelf's top is over the datum (m).
fn shelf_top(f: &Fit) -> f32 {
    f.plan.crown_at(f.plan.at(SHELF)) * 0.10
}

/// The middle of the shelf under the back window, and of the cushion.
pub(super) fn on_shelf(f: &Fit) -> Vec3 {
    Vec3::new(0.0, shelf_top(f), f.plan.at(SHELF))
}

/// The floor, a pleated seat, the shelf behind it, a dash with its dials and
/// the wheel before it.
pub(super) fn inside(w: &mut Work, f: &Fit) {
    let (plan, p, k) = (f.plan, f.p, f.k);
    let l = plan.length;
    let v = Vec3::new;
    let [aft, fore] = CANOPY.map(|z| plan.at(z));
    // The floor, in three boards as wide as the well is there.
    let long = (fore - aft) / 3.0;
    for i in 0..3 {
        let z = aft + long * (i as f32 + 0.5);
        let y = floor(f, z);
        let wide = plan.side_at(z, y) * 2.0 * 0.90;
        w.block(p.carpet, [wide, 0.012 * k, long + 0.004], [0.0, y, z]);
    }
    // The seat on its plinth.
    let z = plan.at(SEAT);
    let hw = plan.half_width_at(z);
    let y = floor(f, z);
    let cushion = y + 0.050 * l;
    let seat = pleated_seat(
        [p.leather, p.piping],
        hw * 1.20,
        l * 0.125,
        l * 0.150,
        0.32,
        6,
    );
    w.put(&seat, v(0.0, cushion, z), Quat::IDENTITY).block(
        stock::SHADE,
        [hw * 0.8, cushion - y + 0.010 * l, l * 0.095],
        [0.0, (cushion + y) / 2.0 + 0.002 * l, z],
    );
    // The shelf, its upholstered front, and the bulkhead abaft it.
    let (sz, top) = (plan.at(SHELF), shelf_top(f));
    let wide = plan.half_width_at(aft) * 1.90;
    w.block(
        p.leather,
        [wide, 0.016 * k, l * 0.096],
        [0.0, top - 0.008 * k, sz],
    )
    .block(
        p.leather.shade(0.7),
        [wide * 0.92, top - y, 0.012 * k],
        [0.0, (top + y) / 2.0 - 0.004 * k, sz + l * 0.040],
    );
    half_round(w, p.leather.shade(0.8), f, aft, 0.004 * k, 0.94);
    // The dash: a plate on the end of the fore deck, its dials and a lamp.
    half_round(w, p.dash, f, fore, -0.006 * k, 0.95);
    let up = plan.crown_at(fore);
    for (x, y, r) in [
        (0.0f32, 0.52f32, 0.030f32),
        (-0.27, 0.40, 0.021),
        (0.27, 0.40, 0.021),
        (-0.13, 0.24, 0.015),
        (0.13, 0.24, 0.015),
    ] {
        let at = v(x * plan.half_width_at(fore), y * up, fore - 0.014 * k);
        w.put(
            &dial(p.bright, r * k, x * 5.0 - 0.6),
            at,
            Quat::from_rotation_y(PI),
        );
    }
    w.coin(
        dimmed(p.glass, 0.6),
        [0.012 * k, 0.010],
        [0.0, up * 0.78, fore - 0.012 * k],
    );
    // The wheel on its column.
    let hub = v(0.0, cushion + 0.105 * l, z + 0.100 * l);
    let turn = Quat::from_rotation_x(0.55);
    let r = 0.052 * l;
    let mut wheel = Work::new();
    wheel
        .annulus(p.leather, [r, 0.015 * k, 0.015 * k], 14, 0.0)
        .coin(p.bright, [0.018 * k, 0.018 * k], [0.0; 3]);
    let mut spoke = Work::new();
    spoke.bar(p.bright, [0.0; 3], [0.0, -r, 0.0], 0.009 * k);
    wheel.dialled(&spoke, 3);
    w.put(&wheel, hub, turn).rod(
        p.bright,
        hub.to_array(),
        [0.0, plan.crown_at(fore) * 0.12, fore + 0.004],
        0.009 * k,
        0.0,
    );
    // A lever, at her right hand.
    let foot = v(hw * 0.62, y, z + 0.060 * l);
    let knob = foot + v(0.0, 0.085 * l, -0.012 * l);
    w.rod(p.bright, foot.to_array(), knob.to_array(), 0.006 * k, 0.0);
    ball(w, stock::SHADE, 0.016 * k, knob);
}

/// A plate that closes the upper half of the pod at the station `z`, `share`
/// of its size and `off` along Z of it.
fn half_round(w: &mut Work, coat: Coat, f: &Fit, z: f32, off: f32, share: f32) {
    let outline: Vec<[f32; 2]> = (0..=10)
        .map(|i| {
            let p = f.on(z, (i as f32 / 5.0 - 1.0) * FRAC_PI_2, 0.0).0 * share;
            [p.x, p.y]
        })
        .collect();
    w.sheet(coat, &outline, z + off);
}

/// Two turned headlamps faired into the nose, lit with the tertiary's light
/// as the roadster's are; and a tail light bar wrapped over the tail, facing
/// the chase camera. A fish's lamps are her eyes.
pub(super) fn lamps(kids: &mut Vec<Generator>, w: &mut Work, f: &Fit) {
    let (plan, c, p) = (f.plan, f.c, f.p);
    let l = plan.length;
    let k = l / 2.7
        * if f.kit.dress == Dress::Fish {
            0.92
        } else {
            0.76
        };
    let zl = plan.at(0.440);
    let shell = [
        (0.0, -0.110 * k),
        (0.045 * k, -0.090 * k),
        (0.080 * k, -0.035 * k),
        (0.090 * k, 0.020 * k),
        (0.090 * k, 0.045 * k),
        (0.080 * k, 0.052 * k),
    ];
    let lens = [(0.0, 0.0), (0.077 * k, 0.0), (0.077 * k, 0.010 * k)];
    // A beam from each lens (#1925).
    let ground = -plan.datum_height();
    for s in [-1.0f32, 1.0] {
        let (on, _) = f.on(zl, s * (FRAC_PI_2 - 0.25), 0.0);
        let at = [on.x * 0.92, on.y, zl + 0.030 * k];
        kids.push(solid(&shell, 14, true, &c.body, at, along_z()));
        let face = [at[0], at[1], at[2] + 0.052 * k];
        let glass = solid(&lens, 14, false, &c.lamp, face, along_z());
        kids.push(lights::headlights(glass, ground));
        let mut ring = Work::new();
        ring.annulus(p.bright, [0.086 * k, 0.018 * k, 0.012], 14, 0.0);
        w.put(&ring, Vec3::from(face), Quat::IDENTITY);
        if f.kit.dress == Dress::Fish {
            // A pupil, looking a little inward and down, and a lid over it.
            let z = face[2] + 0.012 * k;
            w.coin(
                stock::SHADE,
                [0.030 * k, 0.008],
                [face[0] - s * 0.016 * k, face[1] - 0.010 * k, z],
            );
            let lid: Vec<(Vec3, Vec3)> = (0..=7)
                .map(|i| {
                    let a = 0.10 + (PI - 0.2) * i as f32 / 7.0;
                    let out = Vec3::new(a.cos(), a.sin(), 0.0);
                    (
                        Vec3::new(face[0], face[1], face[2] + 0.002) + out * 0.098 * k,
                        out,
                    )
                })
                .collect();
            band(w, p.body, &lid, [0.050 * k, 0.014 * k]);
        }
    }
    // A cap on the tail's very end, where the hull is bored through.
    let end = plan.tail_z();
    w.drum(
        p.bright,
        [plan.half_width_at(end) * 1.25, 0.024 * k],
        [0.0, 0.0, end],
        along(Vec3::NEG_Z),
        0.45,
    );
    let zt = plan.at(-0.420);
    let bar: Vec<([f32; 3], f32)> = [-1.27f32, -0.62, 0.0, 0.62, 1.27]
        .into_iter()
        .map(|a| (f.on(zt, a, 0.0).0.to_array(), plan.at(0.011)))
        .collect();
    // The bar's red glow from its middle, over the tail (#1924).
    kids.push(lights::running_at(
        prim(sweep(&bar, 6, 3, c.tail_lamp.clone()), [0.0; 3], UPRIGHT),
        bar[2].0,
    ));
}

/// A strap over the tail at the station `z`, `to` radians down either side:
/// what the panniers hang from.
pub(super) fn over_the_tail(w: &mut Work, f: &Fit, z: f32, to: f32) {
    let strap: Vec<(Vec3, Vec3)> = (0..=8)
        .map(|i| f.on(z, (i as f32 / 4.0 - 1.0) * to, 0.002 * f.k))
        .collect();
    band(w, STRAP, &strap, [0.026 * f.k, 0.007 * f.k]);
}

/// A stud on the skin: a rivet, a boss. Its shank goes in deeper than its
/// head stands out, for the drawn skin lies within the one the plan says.
pub(super) fn stud(w: &mut Work, coat: Coat, [r, high]: [f32; 2], (at, out): (Vec3, Vec3)) {
    let shank = 0.012;
    let at = at - out * shank / 2.0;
    w.drum(coat, [r, high + shank], at.to_array(), along(out), 0.15);
}
