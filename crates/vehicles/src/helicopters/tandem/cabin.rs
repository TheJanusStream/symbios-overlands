//! The cabin and the nose (#1630 Q-A): the cabin one rounded box, the nose's
//! last section carried aft to her ramp; the nose a sweep from its tip into
//! the cabin's front; and down each of the cabin's flanks the cheat line.
//!
//! Since the redraw both are cut open. The cabin is its own box in three
//! pieces - the tub under her windows, the roof over them, and the whole
//! section behind her cockpit - with a band between the first two that
//! [`super::fittings`] fills with her windows, and her tail end open over the
//! ramp ([`super::hold`]). The nose is open where its windscreen was laid on
//! it. Every place on either is read off [`skin`] or the nose's
//! `air_loads::Shell`, so what lies on her neither sinks nor floats.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use bevy::math::Vec3;

use crate::pds::generator::Generator;

use super::super::super::common::{
    cuboid, id_quat, prim, quat_x, quat_xyzw, superellipsoid, with_cut,
};
use super::super::super::craftwork::air_loads::Shell;
use super::super::{PodPlan, TandemColours, dim};
use super::{CABIN_FRONT, CABIN_REAR, at_drawn, cabin_section};

/// The cabin's two exponents - its profile along her and its section across
/// her, both boxy.
const CABIN_NS: f32 = 0.22;
const CABIN_EW: f32 = 0.30;

/// The facets round the nose's section.
const NOSE_RES: u32 = 28;

/// Her windows' band over the cabin's centreline, and the stations it ends
/// at: fore at the whole section behind her cockpit, aft where her ramp is
/// hinged (prototype frame).
pub(super) const BAND: [f32; 2] = [0.0, 0.125];
pub(super) const SLICE: f32 = 0.74;
pub(super) const RAMP_Z: f32 = -0.93;

/// Where her roof ends over the ramp: just short of her box's rear face, so
/// that one sees in under it.
pub(super) const ROOF_END: f32 = -1.222;

/// The windscreen's two ends (stations, prototype frame) and its lower edge
/// (radians over the nose's flank).
pub(super) const SCREEN: [f32; 2] = [1.19, 1.545];
pub(super) const BROW: f32 = 0.16;

/// The cabin's middle station and half its length, stretched.
fn run(plan: &PodPlan) -> (f32, f32) {
    let rear = plan.stretch(CABIN_REAR);
    ((CABIN_FRONT + rear) * 0.5, (CABIN_FRONT - rear) * 0.5)
}

/// The share of the cabin's latitudes, ramp to nose, at the station `z`.
fn latitude(plan: &PodPlan, z: f32) -> f32 {
    let (mid, half) = run(plan);
    let u = ((plan.stretch(z) - mid) / half).clamp(-1.0, 1.0);
    0.5 + u.signum() * u.abs().powf(1.0 / CABIN_NS).asin() / PI
}

/// One piece of the cabin: the longitudes `round`, a quarter at the keel and
/// three at the crown, between the shares `along` of its latitudes.
fn piece(
    plan: &PodPlan,
    c: &TandemColours,
    round: [f32; 2],
    along: [f32; 2],
    facets: [u32; 2],
) -> Generator {
    let (cy, w, h) = cabin_section(plan);
    let (mid, half) = run(plan);
    // A quarter turn about +X lays the superellipsoid's north-south axis
    // along her, nose ahead, and its section across her, upright.
    let kind = superellipsoid(
        [plan.len(w), plan.len(half), plan.len(h)],
        CABIN_NS,
        CABIN_EW,
        facets[0],
        facets[1],
        c.body.clone(),
    );
    prim(
        with_cut(kind, round, along, 0.95),
        at_drawn(plan, 0.0, cy, mid),
        quat_xyzw(quat_x(FRAC_PI_2)),
    )
}

/// The cabin's tub: her belly and her flanks up to the windows, from the
/// ramp to the section behind her cockpit. The root's hub hides over it.
pub(super) fn tub(kids: &mut Vec<Generator>, plan: &PodPlan, c: &TandemColours) {
    let along = [latitude(plan, RAMP_Z), latitude(plan, SLICE - 0.01)];
    kids.push(piece(plan, c, [0.0, 0.5], along, [6, 20]));
}

/// Her roof, down behind her to over the ramp, and the whole section behind
/// her cockpit.
pub(super) fn roof(kids: &mut Vec<Generator>, plan: &PodPlan, c: &TandemColours) {
    let (_, _, h) = cabin_section(plan);
    let eave = (BAND[1] / h).powf(1.0 / CABIN_EW).asin() / TAU;
    let slice = latitude(plan, SLICE);
    let over = [0.5 + eave, 1.0 - eave];
    kids.push(piece(
        plan,
        c,
        over,
        [latitude(plan, ROOF_END), slice],
        [12, 20],
    ));
    kids.push(piece(plan, c, [0.0, 1.0], [slice, 1.0], [8, 32]));
}

/// The cabin's drawn section at station `z` (prototype frame): its
/// centreline height, its half-width and half-height, and how much of
/// either its superellipsoid keeps there - 1 amidships, falling toward her
/// ends, 0 past them. The superellipsoid's own axes, as the quarter turn
/// lays them: north and south along her, the section across her and
/// upright.
fn drawn_section(plan: &PodPlan, z: f32) -> (f32, f32, f32, f32) {
    let (cy, w, h) = cabin_section(plan);
    let (mid, half) = run(plan);
    let along = 1.0 - term((plan.stretch(z) - mid) / half, CABIN_NS);
    (cy, w, h, along.max(0.0).powf(CABIN_NS / CABIN_EW))
}

/// A superellipsoid's implicit term: `v`, a share of its half-extent, raised
/// to `2 / e`.
fn term(v: f32, e: f32) -> f32 {
    v.abs().powf(2.0 / e)
}

/// How far out from her centreline the cabin is drawn at height `y` and
/// station `z` (prototype frame), its own superellipsoid solved for its
/// half-width there: under the section's `w` wherever it rounds in, toward
/// her belly and her ends - where a part set off `w` stood clear of it
/// (#1577). 0 where the cabin does not reach.
pub(super) fn cabin_flank(plan: &PodPlan, y: f32, z: f32) -> f32 {
    let (cy, w, h, kept) = drawn_section(plan, z);
    w * (kept - term((y - cy) / h, CABIN_EW))
        .max(0.0)
        .powf(CABIN_EW * 0.5)
}

/// How high the cabin is drawn at `x` out from her centreline and station
/// `z` (prototype frame), its own superellipsoid solved for its top there:
/// under the section's roof wherever it rounds in, toward her flanks and
/// her ends (#1577). Her centreline height where the cabin does not reach.
pub(super) fn cabin_roof(plan: &PodPlan, x: f32, z: f32) -> f32 {
    let (cy, w, h, kept) = drawn_section(plan, z);
    cy + h * (kept - term(x / w, CABIN_EW)).max(0.0).powf(CABIN_EW * 0.5)
}

/// The point of the cabin's flank on `side` at the station and height
/// `[z, y]` (prototype frame), drawn, and the way it looks.
pub(super) fn skin(plan: &PodPlan, [z, y]: [f32; 2], side: f32) -> (Vec3, Vec3) {
    let on = |z: f32, y: f32| Vec3::from(plan.at(side * cabin_flank(plan, y, z), y, z));
    let fore = on(z + 0.006, y) - on(z - 0.006, y);
    let over = on(z, y + 0.006) - on(z, y - 0.006);
    let out = over.cross(fore) * side;
    (on(z, y), out.normalize_or(Vec3::X * side))
}

/// The nose's skin in the drawn frame.
pub(super) fn shell(plan: &PodPlan) -> Shell {
    Shell::new(&plan.pod_sweep(0.0), plan.section(), NOSE_RES)
}

/// The nose, open where it is glazed: its tip first, then what lies under the
/// windscreen and what behind it, to inside the cabin's front.
pub(super) fn nose(kids: &mut Vec<Generator>, plan: &PodPlan, c: &TandemColours) {
    let shell = shell(plan);
    let lap = 0.008;
    let all = [-FRAC_PI_2, FRAC_PI_2];
    for (aft, fore, up) in [
        (SCREEN[1], 3.0, all),
        (-3.0, SCREEN[1] + lap, [-FRAC_PI_2, BROW]),
        (-3.0, SCREEN[0], [BROW, FRAC_PI_2]),
    ] {
        let run = [aft, fore].map(|z| plan.at(0.0, 0.0, z)[2]);
        kids.push(shell.cut(run, up, 0.0, c.body.clone()));
    }
}

/// The cheat line (prototype frame): its thickness and height, how far
/// outside the flank its middle stands and how far under the cabin's
/// centreline, and how far short of the cabin's front and of its rear it
/// stops - the rear's RIGID off the stretched rear.
const STRIPE_THICK: f32 = 0.012;
const STRIPE_H: f32 = 0.032;
const STRIPE_OUT: f32 = 0.002;
const STRIPE_DROP: f32 = 0.07;
const STRIPE_FORE: f32 = 0.06;
const STRIPE_AFT: f32 = 0.12;

/// The cheat line down each flank, under the windows, the cabin's front to
/// its ramp - the seed's accent, the fleet's identity slot - port first.
pub(super) fn cheat_line(kids: &mut Vec<Generator>, plan: &PodPlan, c: &TandemColours) {
    let (cy, w, _) = cabin_section(plan);
    let (fore, aft) = (
        CABIN_FRONT - STRIPE_FORE,
        plan.stretch(CABIN_REAR) + STRIPE_AFT,
    );
    for side in [1.0f32, -1.0] {
        kids.push(prim(
            cuboid(
                [
                    dim(plan.len(STRIPE_THICK)),
                    plan.len(STRIPE_H),
                    plan.len(fore - aft),
                ],
                c.stripe.clone(),
            ),
            at_drawn(
                plan,
                side * (w + STRIPE_OUT),
                cy - STRIPE_DROP,
                (fore + aft) * 0.5,
            ),
            id_quat(),
        ));
    }
}
