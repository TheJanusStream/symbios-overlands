//! The hardtop: a body-coloured cabin over the cockpit, glazed with lit panes
//! in bright frames - never a glass box (#1359 rule 4, #1367) - and drawn as
//! part of the body it closes rather than as a box set on it (#1652).
//!
//! [`RoadsterPlan::canopy_seat`] was published in #1364 with nothing reading it,
//! so that a canopy could never again choose its own height and hover over a
//! body it does not fit. This was its first reader: the cabin is bedded on that
//! plane, over the cockpit it closes, and as wide as the body is.
//!
//! # Why a Superellipsoid
//!
//! The phase-1 prototype tried the family's own idiom first - an upper
//! half-pipe swept over the cockpit's stations, sprung out of the scuttle and
//! dying into the tail deck - and it failed twice by render, for one reason: a
//! swept dome has no upright side. From the chase camera's 22.9 degree pitch a
//! window band low on it read as a glowing ring round a pod, and one high on it
//! as a hatch rim. A boxy Superellipsoid - the "pressed panel" the redesign's
//! rules allow - has a flat roof on near-upright sides, and a band on those
//! sides reads as the glazing of a closed car.
//!
//! # Why laid along the body (#1652)
//!
//! Stood upright it was a box ON the body: a near-upright screen and back, a
//! flat roof, and one width from end to end - so over a boat-tail, which
//! narrows from 0.99 to 0.76 of its beam along the cockpit, it stood out past
//! the tail's flanks. Laid along the body instead, its north-south axis
//! running aft ([`Cabin`]), the torture that tapers toward that axis's end
//! narrows it with the body's plan and lowers its roof onto the tail deck -
//! the FASTBACK the owner chose over a flatter coupe - a shear holds its floor
//! level on the coaming, and the axis is tilted nose-up so the front end, the
//! screen, rakes back out of the scuttle. Its cross-section is still the boxy
//! one, a flat roof on upright sides, so the panes have sides to lie on.
//!
//! Its glazing was a second superellipsoid, a slice of the cabin scaled a
//! little larger, with two pillars across it. It is a pane to an opening now
//! ([`Cabin::panes`]), each laid in flats on the skin where the skin is asked
//! for it, and the glass of the sides follows the fall of the roof.
//!
//! The connectedness guard resolves a Superellipsoid as its box; the drawn
//! cabin is inside that box everywhere, so there the guard can over-count
//! contact but never under-count it.

use std::cell::RefCell;
use std::collections::HashMap;
use std::f32::consts::FRAC_PI_2;

use bevy::math::Vec3;

use crate::pds::generator::Generator;

use super::super::super::common::{prim, quat_x, quat_xyzw, superellipsoid, with_shape};
use super::super::super::craftwork::machine_loads::{
    Piece, Skin, band, dimmed, glazed, rim_of, skinned,
};
use super::super::super::craftwork::{Work, stock};
use super::super::SkiffColours;
use super::cockpit::GLINT;
use super::{Fit, RoadsterPlan};

/// The cabin's profile along its length - the superellipsoid's north-south
/// exponent, laid aft: blunt ends, rounded off.
const CABIN_NS: f32 = 0.45;
/// Its cross-section: a flat roof on near-upright sides, rounded at the eaves.
const CABIN_EW: f32 = 0.55;
/// How far its axis falls aft of level (degrees) - which is how far its nose,
/// the screen, rakes back.
const CABIN_TILT_DEG: f32 = 18.0;
/// How far it is bedded into the coaming, as a fraction of the length.
const CABIN_BED: f32 = 0.010;
/// Its half-width over the body's at its nose - a hand inside the flank, so
/// the body's shoulder shows under it.
const CABIN_WIDTH: f32 = 0.94;
/// How far its axis reaches ahead of the cockpit's lip, as a fraction of the
/// length, so the nose is buried in the scuttle. Aft it ends at the cockpit's
/// after end, where the tail deck takes over.
const CABIN_REACH: f32 = 0.01;
/// Latitudes (along the cabin) and longitudes (round it) it is drawn with.
const CABIN_LATITUDES: u32 = 24;
const CABIN_LONGITUDES: u32 = 24;
/// The cabin as drawn: a Barr superellipsoid laid along the body - its
/// north-south axis aft and tilted [`CABIN_TILT_DEG`] nose-up - and tortured
/// toward its tail, so in its own frame (x across, y aft along the axis, z
/// up off it) a section `t` of the way from the nose (0) to the tail (1) is
/// narrowed by `taper[0] t`, lowered by `taper[1] t` and slid `shear t` up
/// its own height axis.
///
/// Everything is solved off the plan ([`Cabin::of`]), and everything a part
/// is seated on - a pane's corners, the gutter, the roof under a rack - is
/// read back off the same surface, from the mesher's own parametrisation.
#[derive(Clone, Copy, Debug)]
struct Cabin {
    /// Half-width before the taper narrows it, half-length along the axis,
    /// half-height (m).
    half: [f32; 3],
    /// The axis's middle (m): height over the datum and station.
    y: f32,
    z: f32,
    /// The tail's taper `[across, height]`.
    taper: [f32; 2],
    /// The tail's slide up the section's height axis (m) - what holds the
    /// floor level under the tilt and the taper.
    shear: f32,
    /// The floor's height (m over the datum): the bed, under the canopy
    /// seat's plane.
    floor: f32,
}

/// One pane as the skin it lies on.
type Glazing<'a> = Box<dyn Skin + 'a>;

/// What of [`Cabin::holds`] a point's height and station say: how much of
/// its own width the cabin keeps there, and the two terms that are not `x`'s.
struct Slice {
    keeps: f32,
    up: f32,
    along: f32,
}

/// One flank of the cabin ([`Cabin::flank`]), and where it goes over into
/// the roof at each share along it that was asked for: finding that is most
/// of the work, and a pane asks for many heights over one spot.
struct Flank<'a> {
    cabin: &'a Cabin,
    plan: &'a RoadsterPlan,
    side: f32,
    shoulders: RefCell<HashMap<u32, f32>>,
}

impl Flank<'_> {
    /// The point `u` of the way aft from the nose: at `v = 0` it is at the
    /// foot of the glass, and at `v = 1` where the side begins to go over
    /// into the roof, so that glass laid between the two follows the fall of
    /// the roof.
    fn spot(&self, u: f32, v: f32) -> Vec3 {
        let (cabin, plan) = (self.cabin, self.plan);
        let z = cabin.z + cabin.half[1] * (1.0 - 2.0 * u);
        let foot = cabin.up(plan, GLASS_FOOT);
        let out = |y: f32| cabin.exit(Vec3::new(0.0, y, z), Vec3::X * self.side);
        let known = self.shoulders.borrow().get(&u.to_bits()).copied();
        let shoulder = known.unwrap_or_else(|| {
            let beam = out(foot).x.abs();
            let (mut lo, mut hi) = (foot, plan.screen_top());
            for _ in 0..24 {
                let mid = (lo + hi) * 0.5;
                if mid <= lo || mid >= hi {
                    break;
                }
                if cabin.holds(Vec3::new(beam * SHOULDER, mid, z)) {
                    lo = mid;
                } else {
                    hi = mid;
                }
            }
            self.shoulders.borrow_mut().insert(u.to_bits(), lo);
            lo
        });
        out(foot + (shoulder - foot) * v)
    }
}

impl Cabin {
    /// The cabin over this plan's cockpit.
    ///
    /// Its axis runs from [`CABIN_REACH`] ahead of the cockpit's lip to its
    /// after end. Its width is [`CABIN_WIDTH`] of the body's at the nose and
    /// tapers to the same share of it at the tail - inside the plan between,
    /// which is fuller than the line between its two ends. Its roof falls to
    /// the tail deck's crown at the tail, its floor stays on the bed, and it
    /// stands as tall as it must for its DRAWN peak to meet the screen top
    /// the blueprint sets: a rounded nose and a falling roof both keep the
    /// roof under its half-height, so the half-height is solved for.
    fn of(plan: &RoadsterPlan) -> Self {
        let l = plan.length;
        let (aft, fwd) = plan.cockpit_z();
        let nose = fwd + CABIN_REACH * l;
        let half_len = (nose - aft) * 0.5;
        let floor = plan.canopy_seat()[1] - CABIN_BED * l;
        let (ax, across) = (
            CABIN_WIDTH * plan.half_width_at(nose),
            (1.0 - plan.half_width_at(aft) / plan.half_width_at(nose)).max(0.0),
        );
        let deck = plan.crown_at(aft);
        let build = |az: f32| {
            let (sa, ca) = tilt();
            let lower = (1.0 - (deck - floor) / (2.0 * az * ca)).max(0.0);
            Self {
                half: [ax, half_len, az],
                y: floor + az * ca - half_len * sa,
                z: (nose + aft) * 0.5,
                taper: [across, lower],
                // The axis falls aft by the tilt, so the section's bottom
                // climbs it at the same rate - and the taper lifts it too.
                shear: 2.0 * half_len * sa / ca - az * lower,
                floor,
            }
        };
        // The peak rises with the half-height at every station, so bisect.
        let top = plan.screen_top();
        let (mut lo, mut hi) = ((top - floor) * 0.5, top - floor);
        for _ in 0..48 {
            let mid = (lo + hi) * 0.5;
            if build(mid).peak() < top {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        build((lo + hi) * 0.5)
    }

    /// The share of the full section a station `t` keeps - the
    /// superellipsoid's rounding toward its poles.
    fn keeps(t: f32) -> f32 {
        let s = (2.0 * t - 1.0).abs();
        (1.0 - s.powf(2.0 / CABIN_NS)).max(0.0).powf(CABIN_NS * 0.5)
    }

    /// Where the cabin's own frame puts `(y, z)` (along, up), in the plan's.
    fn placed(&self, y: f32, z: f32) -> (f32, f32) {
        let (sa, ca) = tilt();
        (self.y - y * sa + z * ca, self.z - y * ca - z * sa)
    }

    /// The highest point of section `t`: its roof (m over the datum).
    fn roof(&self, t: f32) -> f32 {
        let [_, ay, az] = self.half;
        let z = az * Self::keeps(t) * (1.0 - self.taper[1] * t) + self.shear * t;
        self.placed(ay * (2.0 * t - 1.0), z).0
    }

    /// The roof's highest point, anywhere along the cabin.
    fn peak(&self) -> f32 {
        (0..=256)
            .map(|i| self.roof(i as f32 / 256.0))
            .fold(f32::MIN, f32::max)
    }

    /// Where section `t` stands at height `h`: its half-width there and its
    /// station, or `None` where the section does not reach that high.
    fn at(&self, h: f32, t: f32) -> Option<(f32, f32)> {
        let [ax, ay, az] = self.half;
        let (sa, ca) = tilt();
        let y = ay * (2.0 * t - 1.0);
        // The height axis of the section's own (tilted) plane at `h`.
        let up = (h - self.y + y * sa) / ca;
        let z = (up - self.shear * t) / (1.0 - self.taper[1] * t).max(1e-6);
        let b = az * Self::keeps(t);
        if b <= 0.0 || z.abs() >= b {
            return None;
        }
        let x =
            ax * Self::keeps(t) * (1.0 - (z / b).abs().powf(2.0 / CABIN_EW)).powf(CABIN_EW * 0.5);
        Some((x * (1.0 - self.taper[0] * t), self.placed(y, up).1))
    }

    /// Whether the drawn cabin holds `p` (the plan's frame): the torture
    /// undone at the point's own station, then Barr's inside-outside test.
    fn holds(&self, p: Vec3) -> bool {
        self.holds_in(&self.slice(p), p.x)
    }

    fn slice(&self, p: Vec3) -> Slice {
        let [_, ay, az] = self.half;
        let (sa, ca) = tilt();
        let (dy, dz) = (p.y - self.y, p.z - self.z);
        let (y, up) = (-sa * dy - ca * dz, ca * dy - sa * dz);
        let t = ((y + ay) / (2.0 * ay)).clamp(0.0, 1.0);
        let z = (up - self.shear * t) / (1.0 - self.taper[1] * t).max(1e-6);
        Slice {
            keeps: (1.0 - self.taper[0] * t).max(1e-6),
            up: (z / az).abs().powf(2.0 / CABIN_EW),
            along: (y / ay).abs().powf(2.0 / CABIN_NS),
        }
    }

    /// Whether it holds the point `x` out in `slice`.
    fn holds_in(&self, slice: &Slice, x: f32) -> bool {
        let x = x / slice.keeps;
        let section = (x / self.half[0]).abs().powf(2.0 / CABIN_EW) + slice.up;
        section.powf(CABIN_EW / CABIN_NS) + slice.along <= 1.0
    }

    /// The point where a ray from `from` along `dir` leaves the cabin - by
    /// bisection, so it is on the drawn surface to a hundredth of a
    /// millimetre. `from` must be inside.
    fn exit(&self, from: Vec3, dir: Vec3) -> Vec3 {
        let (mut lo, mut hi) = (0.0f32, 2.0 * (self.half[0] + self.half[1]));
        // Straight out to the side it stays in one slice.
        let slice = (dir.y == 0.0 && dir.z == 0.0).then(|| self.slice(from));
        for _ in 0..40 {
            let mid = (lo + hi) * 0.5;
            // As near as the two can come.
            if mid <= lo || mid >= hi {
                break;
            }
            let p = from + dir * mid;
            let held = match &slice {
                Some(slice) => self.holds_in(slice, p.x),
                None => self.holds(p),
            };
            if held {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        from + dir * lo
    }

    /// How far over the datum the share `t` of the way from the bed to the
    /// screen's top is (m).
    fn up(&self, plan: &RoadsterPlan, t: f32) -> f32 {
        self.floor + (plan.screen_top() - self.floor) * t
    }

    /// The point of the skin `deg` round from dead ahead toward +X, at the
    /// height `t` of the way up.
    fn round(&self, plan: &RoadsterPlan, deg: f32, t: f32) -> Vec3 {
        let (s, c) = deg.to_radians().sin_cos();
        self.exit(
            Vec3::new(0.0, self.up(plan, t), self.z),
            Vec3::new(s, 0.0, c),
        )
    }

    /// The flank on `side`.
    fn flank<'a>(&'a self, plan: &'a RoadsterPlan, side: f32) -> Flank<'a> {
        Flank {
            cabin: self,
            plan,
            side,
            shoulders: RefCell::default(),
        }
    }

    /// Her panes on one side, half of the screen and of the rear light among
    /// them: each as its own skin, and the flats it is laid in.
    fn panes<'a>(&'a self, plan: &'a RoadsterPlan, side: f32) -> [(Glazing<'a>, [usize; 2]); 4] {
        let inside = Vec3::new(0.0, self.up(plan, GLASS_FOOT), self.z);
        let polar = move |[a, b]: [f32; 2], [lo, hi]: [f32; 2]| -> Glazing<'a> {
            Box::new(skinned(
                move |u, v| self.round(plan, side * (a + (b - a) * u), lo + (hi - lo) * v),
                inside,
            ))
        };
        let along = move |[a, b]: [f32; 2]| -> Glazing<'a> {
            let flank = self.flank(plan, side);
            Box::new(skinned(move |u, v| flank.spot(a + (b - a) * u, v), inside))
        };
        [
            (polar([1.5, 33.0], [GLASS_FOOT, 0.80]), [4, 1]),
            (along([0.21, 0.51]), [3, 2]),
            (along([0.555, 0.77]), [2, 2]),
            (polar([177.0, 156.0], [0.45, 0.66]), [3, 2]),
        ]
    }

    /// The node: laid along the body and tilted, tapered and slid.
    fn node(&self, c: &SkiffColours) -> Generator {
        prim(
            with_shape(
                superellipsoid(
                    self.half,
                    CABIN_NS,
                    CABIN_EW,
                    CABIN_LATITUDES,
                    CABIN_LONGITUDES,
                    c.paint.clone(),
                ),
                self.taper,
                [0.0; 3],
                [0.0, self.shear],
            ),
            [0.0, self.y, self.z],
            quat_xyzw(quat_x(-FRAC_PI_2 - CABIN_TILT_DEG.to_radians())),
        )
    }
}

/// The cabin's tilt as `(sin, cos)`.
fn tilt() -> (f32, f32) {
    CABIN_TILT_DEG.to_radians().sin_cos()
}

/// The top of the cabin's roof (m above the datum) - where a decorative aura
/// hovers over a closed car rather than inside it.
pub(super) fn roof_y(plan: &RoadsterPlan) -> f32 {
    Cabin::of(plan).peak()
}

/// The foot of the glass, over the height from the cabin's bed to its roof.
const GLASS_FOOT: f32 = 0.48;
/// Where a side is taken to go over into the roof: as far in as this share of
/// its beam at the foot of the glass.
const SHOULDER: f32 = 0.86;
/// How bright a pane is over a lamp: the cabin is lit, it is not a lantern.
const PANE_GLOW: f32 = 0.16;

/// The cabin, its panes in their frames, and a gutter over the doors.
pub(super) fn build(kids: &mut Vec<Generator>, w: &mut Work, f: &Fit) {
    let (plan, p, k) = (f.plan, f.p, f.k);
    let cabin = Cabin::of(plan);
    kids.push(cabin.node(f.c));
    let glass = dimmed(p.glass, PANE_GLOW);
    for side in [-1.0f32, 1.0] {
        for (i, (at, cells)) in cabin.panes(plan, side).into_iter().enumerate() {
            glazed(w, glass, &*at, cells, 0.003 * k);
            let rim = rim_of(&*at, [3, 2], 0.006 * k);
            band(w, p.bright, &rim, [0.013 * k, 0.018 * k]);
            // A streak of sky on the door's window and on the screen.
            if i < 2 {
                let streak = Piece {
                    of: &*at,
                    to: |u: f32, v: f32| [0.18 + 0.12 * u + 0.22 * v, 0.10 + 0.80 * v],
                };
                glazed(w, GLINT, &streak, [1, 2], 0.009 * k);
            }
        }
        let flank = cabin.flank(plan, side);
        let flank = skinned(
            |u, v| flank.spot(u, v),
            Vec3::new(0.0, cabin.up(plan, GLASS_FOOT), cabin.z),
        );
        // The gutter over the door, and the door's own shut line and handle.
        let laid = |u: f32, v: f32, off: f32| {
            let (p, out) = flank.at(u, v);
            (p + out * off, out)
        };
        let gutter: Vec<(Vec3, Vec3)> = (0..=6)
            .map(|i| laid(0.17 + 0.105 * i as f32, 1.12, 0.003 * k))
            .collect();
        band(w, p.bright, &gutter, [0.009 * k, 0.012 * k]);
        for u in [0.18f32, 0.533] {
            let shut: Vec<(Vec3, Vec3)> = [-0.95f32, -0.5, -0.06]
                .iter()
                .map(|&v| laid(u, v, 0.001))
                .collect();
            band(w, stock::SHADE, &shut, [0.006 * k, 0.006]);
        }
        let handle = [laid(0.50, -0.28, 0.005 * k), laid(0.43, -0.28, 0.005 * k)];
        band(w, p.bright, &handle, [0.012 * k, 0.024 * k]);
    }
}

/// The place on the roof where it is highest, and its half-width there: what
/// a rack would stand on.
pub(super) fn roof(plan: &RoadsterPlan) -> Vec3 {
    let cabin = Cabin::of(plan);
    let best = (0..=64)
        .map(|i| i as f32 / 64.0)
        .max_by(|a, b| cabin.roof(*a).total_cmp(&cabin.roof(*b)))
        .unwrap_or(0.5);
    let y = cabin.roof(best);
    let z = cabin.at(y - 0.004, best).map_or(cabin.z, |(_, z)| z);
    Vec3::new(0.0, y, z)
}

#[cfg(test)]
mod tests {
    use bevy::math::{Affine3A, Vec3};

    use super::super::super::super::craftwork::machine_loads::flats;
    use super::super::guard::{placed, plans, vertices};
    use super::*;
    use crate::pds::avatar::livery::skiff_colours;
    use crate::pds::avatar::parts::PartCtx;

    /// Every closed car's cabin as drawn: its vertices in the plan's frame.
    fn cabins() -> Vec<(RoadsterPlan, String, Vec<Vec3>)> {
        let c = skiff_colours(&PartCtx::for_seed(0));
        plans()
            .into_iter()
            .map(|(plan, what)| {
                let node = Cabin::of(&plan).node(&c);
                let drawn = vertices(&node, placed(&node, Affine3A::IDENTITY));
                (plan, what, drawn)
            })
            .collect()
    }

    /// The cabin keeps the body's shoulder all along it (#1652): no vertex of
    /// it over the coaming stands further out than [`CABIN_WIDTH`] of the
    /// body's half-width at that vertex's own station. Stood upright at one
    /// width from end to end, it reached 0.99 of a boat-tail's half-width over
    /// the narrowing tail - a box standing on the flanks, not a cabin inside
    /// the shoulders - where laid along the body it stays under 0.92 on every
    /// body and blueprint.
    #[test]
    fn the_cabin_keeps_the_bodys_shoulder_all_along_it() {
        for (plan, what, cabin) in cabins() {
            for v in cabin.iter().filter(|v| v.y >= 0.0) {
                let share = v.x.abs() / plan.half_width_at(v.z);
                assert!(
                    share <= CABIN_WIDTH,
                    "{what}: the cabin draws {v} at {share:.3} of the body's half-width \
                     there, past {CABIN_WIDTH}"
                );
            }
        }
    }

    /// The fastback's solve, read off what it draws (#1652): the roof's
    /// peak meets the screen top the blueprint sets and never passes it, and
    /// the floor stands level on the bed - as low ahead of the cabin's middle
    /// as behind it, and nowhere under the bed.
    #[test]
    fn the_cabins_roof_meets_the_screen_top_and_its_floor_stays_on_the_bed() {
        for (plan, what, cabin) in cabins() {
            let (top, floor) = (
                plan.screen_top(),
                plan.canopy_seat()[1] - CABIN_BED * plan.length,
            );
            let highest = cabin.iter().map(|v| v.y).fold(f32::MIN, f32::max);
            assert!(
                highest <= top + 1e-4 && top - highest < 0.003 * plan.length,
                "{what}: the roof peaks at {highest}, the screen top is {top}"
            );
            let middle = cabin.iter().map(|v| v.z).sum::<f32>() / cabin.len() as f32;
            for (half, ahead) in [("fore", true), ("aft", false)] {
                let lowest = cabin
                    .iter()
                    .filter(|v| (v.z > middle) == ahead)
                    .map(|v| v.y)
                    .fold(f32::MAX, f32::min);
                assert!(
                    lowest >= floor - 1e-4 && lowest - floor < 0.0015 * plan.length,
                    "{what}: the floor's {half} half stands at {lowest}, the bed at {floor}"
                );
            }
        }
    }

    /// The cabin's own inside-outside test - what the panes are
    /// laid by - agrees with the surface the mesher draws (#1652): every
    /// vertex of the drawn cabin, drawn a fiftieth of the way in toward the
    /// cabin's middle, is held, and the same distance out is not. It is the
    /// mesher's torture run backwards by hand, so this is what ties the
    /// glazing to the skin it lies on.
    #[test]
    fn the_panes_are_laid_on_the_cabin_the_mesher_draws() {
        let c = skiff_colours(&PartCtx::for_seed(0));
        for (plan, what) in plans() {
            let cabin = Cabin::of(&plan);
            let node = cabin.node(&c);
            let middle = Vec3::new(0.0, cabin.y, cabin.z);
            for v in vertices(&node, placed(&node, Affine3A::IDENTITY)) {
                let out = v - middle;
                assert!(
                    cabin.holds(middle + out * 0.98) && !cabin.holds(middle + out * 1.02),
                    "{what}: the drawn vertex {v} is not where the cabin's own test puts its skin"
                );
            }
        }
    }

    /// Every pane is outside the skin all over and close to it: laid flat on
    /// a round cabin, the skin bulges through a pane that does not stand
    /// proud by more than the bulge, and a pane laid too coarsely stands far
    /// off the skin at its corners.
    #[test]
    fn no_pane_sinks_into_the_cabin_and_none_hovers_off_it() {
        for (plan, what) in plans() {
            let cabin = Cabin::of(&plan);
            let k = plan.length / super::super::DRAWN_AT;
            for (n, (at, cells)) in cabin.panes(&plan, 1.0).into_iter().enumerate() {
                for ([a, b, c, d], out, bulge) in flats(&*at, cells) {
                    assert!(
                        bulge < 0.016 * k,
                        "{what}: a flat of pane {n} stands {bulge} m off its corners"
                    );
                    for (u, v) in [(0.5, 0.5), (0.2, 0.5), (0.8, 0.5), (0.5, 0.2), (0.5, 0.8)] {
                        let on = a.lerp(b, u).lerp(d.lerp(c, u), v);
                        assert!(
                            !cabin.holds(on + out * (bulge + 0.003 * k)),
                            "{what}: the skin comes through pane {n} at ({u}, {v})"
                        );
                    }
                }
            }
        }
    }
}
