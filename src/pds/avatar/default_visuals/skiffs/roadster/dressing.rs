//! What a roadster carries by ornateness and by wear (#1367) - the owner's
//! ladder, agreed on the phase-1 renders:
//!
//! | tier     | adds                                                         |
//! |----------|--------------------------------------------------------------|
//! | every    | a spare wheel on the tail mount                              |
//! | Adorned  | a side-mount spare on the near-side running board, white walls, planks on a boat-tail's deck |
//! | Ornate   | a trunk on the tail mount in the spare's place, the folded hood (open cars) |
//! | Worn     | a front wing in grey primer                                  |
//! | Battered | the primer wing, and a jerrycan roped to the off-side board  |
//!
//! ORNATENESS ADDS SECONDARY MASSES, NOT TRINKETS, and WEAR IS MASSES TOO,
//! never texture noise: at 109 px a metre a finial is a pixel and a grime
//! pattern is a smear, but a trunk, a spare and a replacement wing change the
//! machine's silhouette.
//!
//! Every mass is placed off the plan - the tail mount the body publishes, the
//! running board [`coachwork::board`] reads - never off a restated fraction,
//! which is what lets the whole ladder stand on all three bodies. What she
//! carries on her errand stands beside all of it: [`super::stowage`].

use bevy::math::{Quat, Vec3};

use crate::pds::generator::Generator;
use crate::seeded_defaults::{OrnatenessTier, RoadsterTop, WearTier};

use super::super::super::craftwork::machine_loads::{STRAP, suitcase, wire};
use super::super::super::craftwork::{UPRIGHT, Work, along, stock};
use super::coachwork::{self, NEAR_SIDE};
use super::wheels::{Wheel, outboard};
use super::{Fit, RoadsterPlan, TailMount};

/// A spare's outer radius over the road wheels', on the tail and on the side.
const TAIL_SPARE: f32 = 0.52;
const SIDE_SPARE: f32 = 0.58;

/// Whether a car of this wear wears the mismatched wing - drawn by
/// [`coachwork::wings`], because it is the near side's own guard split.
pub(super) fn wears_a_primer_wing(wear: WearTier) -> bool {
    wear >= WearTier::Worn
}

/// Dress the roadster for its tiers.
pub(super) fn dress(kids: &mut Vec<Generator>, w: &mut Work, f: &Fit) {
    if f.ornateness < OrnatenessTier::Ornate {
        tail_spare(kids, w, f);
    }
    if f.ornateness >= OrnatenessTier::Adorned {
        side_spare(kids, w, f);
    }
    if f.ornateness == OrnatenessTier::Ornate {
        trunk(w, f);
        if f.top == RoadsterTop::Open {
            folded_hood(w, f);
        }
    }
    if f.wear == WearTier::Battered {
        jerrycan(w, f);
    }
}

/// Where the tail spare's centre goes and which way its outer face looks, off
/// the tail mount the body publishes (#1367 defect 4).
///
/// On a deck it leans back on the crown near the tip, as the boat-tail always
/// carried it. On a blunt back it stands nearly upright with its inboard face
/// pressed into the panel by a fraction of its own half-width - contact by
/// construction ([`TailMount::Back`]).
fn tail_spare_mount(plan: &RoadsterPlan, wheel: &Wheel) -> (Vec3, Vec3) {
    let l = plan.length;
    let facing = |lean: f32| Vec3::new(0.0, lean.sin(), -lean.cos());
    match plan.tail_mount() {
        TailMount::Deck { at, lift, lean } => {
            let z = at * l;
            (Vec3::new(0.0, plan.crown_at(z) + lift * l, z), facing(lean))
        }
        TailMount::Back { sink, lean } => (
            Vec3::new(0.0, 0.0, plan.tail_z() - wheel.half * (1.0 - sink)),
            facing(lean),
        ),
    }
}

/// The station of a tail spare's inboard face (m) - what the tail-mount guard
/// checks against the drawn end of a blunt tail.
#[cfg(test)]
pub(super) fn tail_spare_face_z(
    plan: &RoadsterPlan,
    rolls: crate::seeded_defaults::RoadsterWheels,
) -> f32 {
    let wheel = Wheel::new(rolls, plan.wheel_r * TAIL_SPARE);
    let (at, facing) = tail_spare_mount(plan, &wheel);
    at.z - facing.z * wheel.half
}

/// A spare of radius `r` at `at`, its face to `facing`, strapped down.
fn spare(kids: &mut Vec<Generator>, w: &mut Work, f: &Fit, r: f32, at: Vec3, turn: Quat) {
    let wheel = Wheel::new(f.rolls, r);
    kids.push(wheel.tyre(f, at, turn));
    w.put(&wheel.inside(f), at, turn);
    // The strap over it, from face to face round the tyre.
    let [tube, ring] = wheel.tube();
    let half = wheel.half + 0.002 * f.k;
    let far = ring + tube + 0.001 * f.k;
    let on = |radial: f32, z: f32| at + turn * Vec3::new(0.0, radial, z);
    for pair in [
        [on(ring - tube, half), on(far, half)],
        [on(far, half), on(far, -half)],
        [on(far, -half), on(ring - tube, -half)],
    ] {
        let run = pair[1] - pair[0];
        w.strip(
            STRAP,
            pair,
            [0.026 * f.k, 0.010 * f.k],
            run.cross(turn * Vec3::X),
        );
    }
}

/// The spare every roadster carries short of Ornate, on the tail mount - the
/// rear of a boat tail is otherwise a blank at play distance.
fn tail_spare(kids: &mut Vec<Generator>, w: &mut Work, f: &Fit) {
    let r = f.plan.wheel_r * TAIL_SPARE;
    let (at, facing) = tail_spare_mount(f.plan, &Wheel::new(f.rolls, r));
    // About the upright first, or the arc from dead ahead to dead astern
    // would roll it as it liked.
    let lean = facing.y.asin();
    let turn = Quat::from_rotation_y(std::f32::consts::PI) * Quat::from_rotation_x(-lean);
    spare(kids, w, f, r, at, turn);
    // The iron it is bolted to.
    let foot = at - facing * f.plan.length * 0.012;
    let down = Vec3::new(
        0.0,
        f.plan.crown_at(at.z) * 0.6 - 0.01,
        at.z.max(f.plan.tail_z() + 0.010),
    );
    w.line(stock::IRON, &[foot, down], 0.012 * f.k);
}

/// A spare standing on the near-side running board's FORWARD end, face
/// outboard, its inboard face against the body's own flank - a side-mount,
/// the touring car's mark. Sized to the board it stands on.
fn side_spare(kids: &mut Vec<Generator>, w: &mut Work, f: &Fit) {
    let plan = f.plan;
    let l = plan.length;
    let b = coachwork::board(plan);
    let r = plan.wheel_r * SIDE_SPARE;
    let half = Wheel::new(f.rolls, r).half;
    let z = b.front - r * 0.98;
    let y = b.top + r - l * 0.003;
    let x = NEAR_SIDE * (plan.side_at(z, y) + half * 0.85);
    spare(kids, w, f, r, Vec3::new(x, y, z), outboard(NEAR_SIDE));
}

/// Where the trunk of an Ornate car stands: its size and its foot's middle,
/// on a boat-tail's deck behind the cockpit, or out from a blunt back.
pub(super) fn trunk_place(plan: &RoadsterPlan) -> ([f32; 3], Vec3) {
    let l = plan.length;
    match plan.tail_mount() {
        TailMount::Deck { .. } => {
            let aft = plan.cockpit_z().0;
            let (z0, z1) = (aft - l * 0.040, aft - l * 0.128);
            let hw = plan.half_width_at(z1) * 1.05;
            (
                [hw * 2.0, l * 0.056, z0 - z1],
                Vec3::new(0.0, plan.crown_at(z0) * 0.97, (z0 + z1) * 0.5),
            )
        }
        TailMount::Back { .. } => {
            let tz = plan.tail_z();
            let depth = l * 0.075;
            let hw = plan.half_width_at(tz + l * 0.03) * 0.92;
            let h = l * 0.078;
            (
                [hw * 2.0, h, depth],
                Vec3::new(0.0, -h * 0.62, tz - depth * 0.5 - l * 0.004),
            )
        }
    }
}

/// A hide trunk on a plated luggage grid, on the TAIL MOUNT - which it takes
/// over from the spare on an Ornate car (the side-mount carries the spare
/// instead).
fn trunk(w: &mut Work, f: &Fit) {
    let (plan, p, k) = (f.plan, f.p, f.k);
    let l = plan.length;
    let (size, foot) = trunk_place(plan);
    // A case the size of a trunk, with its fittings at the size they have.
    w.put(
        &suitcase([p.hide, p.bright], size.map(|v| v / k)).scaled(k),
        foot,
        Quat::from_rotation_y(std::f32::consts::PI),
    );
    let (hx, fore, back) = (
        size[0] * 0.5 + 0.010 * k,
        foot.z + size[2] * 0.5 + l * 0.006,
        foot.z - size[2] * 0.5 - l * 0.008,
    );
    let y = foot.y - 0.003 * k;
    let v = Vec3::new;
    let ring = [
        v(-hx, y, fore),
        v(-hx, y, back),
        v(hx, y, back),
        v(hx, y, fore),
        v(-hx, y, fore),
    ];
    wire(w, p.bright, &ring, 0.008 * k);
    for i in 0..4 {
        let x = hx * (i as f32 - 1.5) * 0.5;
        w.bar(p.bright, [x, y, fore], [x, y, back], 0.010 * k);
    }
    // Its irons: into the panel of a blunt back, down to a sloping deck.
    for side in [-1.0f32, 1.0] {
        let x = side * hx * 0.55;
        match plan.tail_mount() {
            TailMount::Back { .. } => {
                // Into the tail deck, which is solid; the tub under it is a shell.
                let into = v(x, l * 0.006, plan.tail_z() + l * 0.045);
                wire(w, stock::IRON, &[v(x, y, back), into], 0.010 * k);
            }
            TailMount::Deck { .. } => {
                let z = back + l * 0.012;
                wire(
                    w,
                    p.bright,
                    &[v(x, y, z), v(x * 0.7, plan.crown_at(z) * 0.55, z)],
                    0.008 * k,
                );
            }
        }
    }
}

/// The hood, down: its canvas in three folds across the cockpit's after rim,
/// following the deck's camber, on the ends of its bows and strapped twice.
fn folded_hood(w: &mut Work, f: &Fit) {
    let (plan, p, k) = (f.plan, f.p, f.k);
    let l = plan.length;
    let z = plan.cockpit_z().0 - l * 0.004;
    for (fold, (lift, back, r)) in [
        (0.006f32, 0.000f32, 0.0145f32),
        (0.018, -0.013, 0.0130),
        (0.026, 0.004, 0.0110),
    ]
    .into_iter()
    .enumerate()
    {
        let shade = p.canvas.shade([1.0, 0.86, 1.0][fold]);
        let run: Vec<Vec3> = [-1.32f32, -0.92, -0.46, 0.0, 0.46, 0.92, 1.32]
            .iter()
            .map(|&a| f.on(z, a, (lift + r * 0.3) * l).0 + Vec3::Z * back * l)
            .collect();
        w.line(shade, &run, r * l);
    }
    for side in [-1.0f32, 1.0] {
        let (at, out) = f.on(z, side * 0.58, 0.0);
        w.strip(
            STRAP,
            [
                at + out * 0.036 * l + Vec3::Z * 0.016 * l,
                at + out * 0.031 * l - Vec3::Z * 0.026 * l,
            ],
            [0.024 * k, 0.006 * k],
            out,
        )
        .strip(
            STRAP,
            [
                at + out * 0.032 * l - Vec3::Z * 0.026 * l,
                at - Vec3::Z * 0.030 * l,
            ],
            [0.024 * k, 0.006 * k],
            Vec3::NEG_Z,
        );
        let (foot, out) = f.on(z, side * 1.38, 0.0);
        w.drum(
            p.bright,
            [0.020 * k, 0.034 * k],
            foot.to_array(),
            along(out),
            0.0,
        );
    }
}

/// A jerrycan roped to the off-side running board's AFTER end, where nothing
/// else stands, and one rope over it, board to board.
fn jerrycan(w: &mut Work, f: &Fit) {
    let (plan, p, k) = (f.plan, f.p, f.k);
    let l = plan.length;
    let b = coachwork::board(plan);
    let side = -NEAR_SIDE;
    let x = side * (b.inner + b.outer) * 0.5;
    let size = [l * 0.036, l * 0.092, l * 0.070];
    let z = b.back + size[2] * 0.5 + l * 0.010;
    let foot = b.top - l * 0.002;
    let v = Vec3::new;
    w.block(p.can, size, [x, foot + size[1] * 0.5, z]);
    // The cross pressed into its cheek, its three handles and its spout.
    for e in [-1.0f32, 1.0] {
        let cheek = |up: f32, along: f32| {
            v(
                x + e * size[0] * 0.5,
                foot + size[1] * up,
                z + size[2] * along,
            )
        };
        w.strip(
            p.can.shade(0.7),
            [cheek(0.16, -0.34), cheek(0.84, 0.34)],
            [0.012 * k, 0.008],
            Vec3::X,
        )
        .strip(
            p.can.shade(0.7),
            [cheek(0.84, -0.34), cheek(0.16, 0.34)],
            [0.012 * k, 0.006],
            Vec3::X,
        );
    }
    let top = foot + size[1];
    for dx in [-0.3f32, 0.0, 0.3] {
        w.block(
            p.can,
            [0.010 * k, 0.024 * k, size[2] * 0.52],
            [x + dx * size[0], top + 0.010 * k, z - size[2] * 0.05],
        );
    }
    w.drum(
        p.bright,
        [0.014 * k, 0.030 * k],
        [x, top + 0.006 * k, z + size[2] * 0.36],
        UPRIGHT,
        0.0,
    );
    let (half, over) = (size[0] * 0.5 + 0.006 * k, top + 0.024 * k);
    let rope = [
        v(x - half * 1.5, b.top, z),
        v(x - half, over, z),
        v(x + half, over, z),
        v(x + half * 1.5, b.top, z),
    ];
    wire(w, stock::HEMP, &rope, 0.007 * k);
}
