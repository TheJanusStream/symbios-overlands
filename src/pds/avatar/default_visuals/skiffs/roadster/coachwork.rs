//! The coachwork: three swept runs of one plan and the trim that runs along
//! them, the radiator, the wings and the running boards that tie them to the
//! body, the lamps, the bumper and the side exhaust.
//!
//! What is swept or turned is a prim. Louvres, straps, the door, the slats of
//! the radiator, the ribs of the boards, the stays and the pipes out of the
//! bonnet are drawn, and every one of them is seated with [`Fit::on`], the
//! skin as the mesher draws it.

use std::f32::consts::FRAC_PI_2;

use bevy::math::{Quat, Vec3};

use crate::pds::generator::Generator;
use crate::pds::texture::SovereignMaterialSettings;
use crate::pds::types::Fp3;
use crate::seeded_defaults::avatar::mood::Mood;
use crate::seeded_defaults::{OrnatenessTier, RoadsterTop};

use super::super::super::common::{prim, quat_x, sweep, with_cut};
use super::super::super::craftwork::machine_loads::{STRAP, band, wire};
use super::super::super::craftwork::{UPRIGHT, Work, along, device, stock};
use super::super::dim;
use super::RoadsterPlan;
use super::{Fit, SECTION, TUB_HOLLOW, WING_ARC, WING_R, WING_SCALE_X, line, turned};
use crate::pds::avatar::default_visuals::lights;

/// The side the mismatched wing is on: the near side, the one the play view's
/// lit three-quarter looks at, where the side-mount spare also stands.
pub(super) const NEAR_SIDE: f32 = -1.0;

/// A run of the body: a sweep on the datum, squashed to the family's section.
fn run(
    points: &[([f32; 3], f32)],
    cut: [f32; 2],
    hollow: f32,
    material: SovereignMaterialSettings,
) -> Generator {
    let path: Vec<([f32; 3], f32)> = points.iter().map(|&(p, r)| (p, dim(r))).collect();
    let mut node = prim(
        with_cut(sweep(&path, 16, 3, material), cut, [0.0, 1.0], hollow),
        [0.0; 3],
        UPRIGHT,
    );
    node.transform.scale = Fp3([1.0, SECTION, 1.0]);
    node
}

/// Bonnet, tub, scuttle, tail deck, and the coachline along either flank.
pub(super) fn body(kids: &mut Vec<Generator>, f: &Fit) {
    let (plan, c) = (f.plan, f.c);
    let l = plan.length;
    let (cockpit_aft, cockpit_fwd) = plan.cockpit_z();
    // Bonnet: a full swept barrel from the cowl forward, tapering to the
    // radiator. No path cut - a bonnet is closed all round.
    kids.push(run(
        &plan.run(plan.cowl_z(), plan.nose_z()),
        [0.0, 1.0],
        0.0,
        c.paint.clone(),
    ));
    // Tub: the LOWER half-pipe, bored. The cut rim IS the coaming and the bore
    // IS the footwell, so the cockpit is a real hollow rather than a seat
    // standing on a lid.
    kids.push(run(
        &plan.run(plan.tail_z(), plan.cowl_z()),
        [0.5, 1.0],
        TUB_HOLLOW,
        c.paint.clone(),
    ));
    // Scuttle ahead of the cockpit and tail deck behind it: UPPER half-pipes
    // over the SAME stations, so the decks meet the tub's rim flush.
    kids.push(run(
        &plan.run(cockpit_fwd, plan.cowl_z()),
        [0.0, 0.5],
        0.0,
        c.paint.clone(),
    ));
    let mut tail = run(
        &plan.run(plan.tail_z(), cockpit_aft),
        [0.0, 0.5],
        0.0,
        f.tail_deck.clone(),
    );
    if f.planked() {
        tail =
            super::super::super::craftwork::thrown(tail, crate::pds::generator::UvMapping::PlanarY);
    }
    kids.push(tail);
    // The COACHLINE along each flank at the coaming line, with its centre ON
    // the skin the way a boot stripe is, because a tube tangent to what it
    // lies on stipples against it. It is where the seed's own colour lands.
    for side in [-1.0f32, 1.0] {
        let strip: Vec<([f32; 3], f32)> = [-0.400f32, -0.340, -0.270, -0.180, 0.0, 0.200, 0.400]
            .iter()
            .map(|&zf| {
                let z = zf * l;
                let at = f.on(z, side * FRAC_PI_2, 0.0).0;
                (at.to_array(), l * 0.0060)
            })
            .collect();
        kids.push(line(&strip, 6, c.coachline.clone()));
    }
}

/// What is worked into the skin: the bonnet's hinge, its joints, louvres and
/// strap, a door a side, and on a boat-tail's planks their caulked seams.
pub(super) fn trim(w: &mut Work, f: &Fit) {
    let (plan, p, k) = (f.plan, f.p, f.k);
    let l = plan.length;
    let (cowl, nose) = (plan.cowl_z(), plan.nose_z());
    let along_skin = |a: f32, from: f32, to: f32, n: usize, off: f32| -> Vec<(Vec3, Vec3)> {
        (0..=n)
            .map(|i| f.on(from + (to - from) * i as f32 / n as f32, a, off))
            .collect()
    };
    let round_skin = |z: f32, from: f32, to: f32, n: usize, off: f32| -> Vec<(Vec3, Vec3)> {
        (0..=n)
            .map(|i| f.on(z, from + (to - from) * i as f32 / n as f32, off))
            .collect()
    };
    // The hinge along the crown and the joint at the cowl.
    band(
        w,
        p.bright,
        &along_skin(0.0, cowl, nose, 5, 0.002 * k),
        [0.014 * k, 0.009 * k],
    );
    band(
        w,
        stock::SHADE,
        &round_skin(cowl, -1.5, 1.5, 9, 0.001),
        [0.007 * k, 0.005],
    );
    // Louvres: two banks a side, each a lip of the panel over its own slot.
    let rows = 9;
    for side in [-1.0f32, 1.0] {
        for i in 0..rows {
            let z = (0.112 + 0.0245 * i as f32) * l;
            let (a, b) = (
                f.on(z, side * 0.86, 0.003 * k),
                f.on(z, side * 1.32, 0.003 * k),
            );
            let out = a.1 + b.1;
            w.strip(p.body, [a.0, b.0], [0.026 * k, 0.012 * k], out);
            let back = Vec3::NEG_Z * 0.0155 * k;
            w.strip(
                stock::SHADE,
                [a.0.lerp(b.0, 0.04) + back, a.0.lerp(b.0, 0.96) + back],
                [0.010 * k, 0.008 * k],
                out,
            );
        }
        // The door: its shut lines, its hinges and its handle.
        let (aft, fwd) = (-0.236 * l, -0.082 * l);
        let deep = 0.80;
        let door = side * FRAC_PI_2;
        for z in [aft, fwd] {
            band(
                w,
                stock::SHADE,
                &round_skin(z, door + side * 0.09, door + side * deep, 2, 0.0012),
                [0.0055 * k, 0.005],
            );
        }
        band(
            w,
            stock::SHADE,
            &along_skin(door + side * deep, aft, fwd, 3, 0.0012),
            [0.0055 * k, 0.005],
        );
        for t in [0.24f32, 0.62] {
            let (at, out) = f.on(fwd, door + side * t, 0.0);
            w.strip(
                p.bright,
                [at - Vec3::Z * 0.026 * k, at + Vec3::Z * 0.020 * k],
                [0.016 * k, 0.018 * k],
                out,
            );
        }
        let (at, out) = f.on(aft + 0.036 * l, door + side * 0.26, 0.010 * k);
        w.strip(
            p.bright,
            [at - Vec3::Z * 0.034 * k, at + Vec3::Z * 0.034 * k],
            [0.012 * k, 0.010 * k],
            out,
        )
        .bar(
            p.bright,
            (at + Vec3::Z * 0.022 * k + out * 0.004 * k).to_array(),
            (at + Vec3::Z * 0.022 * k - out * 0.022 * k).to_array(),
            0.0162 * k,
        );
    }
    // A leather strap over the bonnet, buckled on the near side.
    let z = 0.352 * l;
    band(
        w,
        STRAP,
        &round_skin(z, -1.60, 1.60, 10, 0.004 * k),
        [0.030 * k, 0.010 * k],
    );
    let (at, out) = f.on(z, NEAR_SIDE * 0.62, 0.012 * k);
    let run = f.on(z, NEAR_SIDE * 0.70, 0.012 * k).0 - at;
    w.strip(
        p.bright,
        [at - run * 0.7, at + run * 0.7],
        [0.044 * k, 0.010 * k],
        out,
    );
    // The filler on the tail deck: a brass cap with its lever.
    if plan.bench_z().is_none() {
        let (at, out) = f.on(plan.cockpit_z().0 - 0.032 * l, 0.62, 0.0);
        w.drum(
            p.bright,
            [0.026 * k, 0.030 * k],
            at.to_array(),
            along(out),
            0.12,
        );
    }
}

/// The outline of a mood's radiator, its right half from the foot to the
/// crown, in a square of -1 to 1.
fn face_of(mood: Mood) -> [[f32; 2]; 6] {
    match mood {
        // A horseshoe.
        Mood::Regal | Mood::Coastal | Mood::Buccaneer => [
            [0.44, -1.0],
            [0.78, -0.72],
            [0.96, -0.26],
            [1.0, 0.24],
            [0.88, 0.68],
            [0.50, 0.95],
        ],
        // A pointed arch.
        Mood::Sepulchral | Mood::NorseFey | Mood::Martial => [
            [0.62, -1.0],
            [0.90, -0.84],
            [0.97, -0.28],
            [0.95, 0.24],
            [0.74, 0.60],
            [0.32, 0.88],
        ],
        // A plate of six sides.
        Mood::Neon | Mood::Historic => [
            [0.56, -0.94],
            [0.72, -0.84],
            [1.0, 0.0],
            [0.94, 0.22],
            [0.70, 0.84],
            [0.52, 0.92],
        ],
        // The tall square shoulders of a touring car.
        _ => [
            [0.62, -1.0],
            [0.95, -0.90],
            [1.0, -0.40],
            [1.0, 0.50],
            [0.92, 0.84],
            [0.58, 0.98],
        ],
    }
}

/// The crown of that outline, over its middle.
fn peak_of(mood: Mood) -> f32 {
    match mood {
        Mood::Sepulchral | Mood::NorseFey | Mood::Martial => 1.10,
        Mood::Neon | Mood::Historic => 0.92,
        _ => 1.0,
    }
}

/// The radiator: a plated shell in the shape of her mood round a dark core
/// behind upright slats, and on its cap the figure of her mood, cut out of
/// the plate.
pub(super) fn radiator(kids: &mut Vec<Generator>, w: &mut Work, f: &Fit) {
    let (plan, p, k) = (f.plan, f.p, f.k);
    let l = plan.length;
    let (nose, z) = (plan.nose_z(), plan.radiator_z());
    let r = l * 0.0100;
    let (hw, hh) = (
        plan.half_width_at(nose) * 0.975 - r * 0.5,
        plan.crown_at(nose) * 1.15 - r * 0.5,
    );
    // Its centre sits low enough that the shell stands proud UNDER the bonnet
    // line, which is where a radiator of this era is.
    let y = plan.crown_at(nose) - hh + l * 0.0075;
    let half = face_of(f.kit.mood);
    let mut outline: Vec<[f32; 2]> = half.to_vec();
    outline.push([0.0, peak_of(f.kit.mood)]);
    outline.extend(half.iter().rev().map(|&[x, y]| [-x, y]));
    let at = |[u, v]: [f32; 2], z: f32| Vec3::new(u * hw, y + v * hh, z);
    // The loop starts and ends amid its foot, where nobody sees the joint.
    let foot = [0.0, half[0][1]];
    let depth = 1.75;
    let ring: Vec<([f32; 3], f32)> = std::iter::once(foot)
        .chain(outline.iter().copied())
        .chain([foot])
        .map(|q| (at(q, 0.0).to_array(), dim(r)))
        .collect();
    let mut shell = prim(
        sweep(&ring, 8, 3, f.c.brightwork.clone()),
        [0.0, 0.0, z],
        UPRIGHT,
    );
    shell.transform.scale = Fp3([1.0, 1.0, depth]);
    kids.push(shell);
    // The core, a box behind it that closes the bonnet's end, and the slats.
    let core: Vec<[f32; 2]> = outline.iter().map(|&[u, v]| [u * hw, v * hh]).collect();
    w.sheet_turned(stock::SHADE, &core, [0.0, y, z + 0.002], UPRIGHT)
        .block(
            stock::SHADE,
            [hw * 1.16, hh * 1.24, z - nose + 0.012],
            [0.0, y, (z + nose) / 2.0 - 0.006],
        );
    let n = 11;
    for i in 0..n {
        let u = 1.72 * (i as f32 / (n - 1) as f32 - 0.5);
        let [lo, hi] = span(&core, u * hw);
        let middle = i == n / 2;
        let wide = if middle { 0.015 } else { 0.007 } * k;
        w.block(
            p.bright,
            [wide, hi - lo, 0.012 * k],
            [u * hw, y + (lo + hi) / 2.0, z + 0.006 * k],
        );
    }
    // Cap and mascot.
    let crown = y + peak_of(f.kit.mood) * hh + r * 0.6;
    let big = if f.ornateness == OrnatenessTier::Plain {
        0.040
    } else {
        0.052
    } * k;
    w.drum(
        p.bright,
        [0.030 * k, 0.022 * k],
        [0.0, crown + 0.008 * k, z],
        UPRIGHT,
        0.0,
    )
    .drum(
        p.bright,
        [0.018 * k, 0.026 * k],
        [0.0, crown + 0.028 * k, z],
        UPRIGHT,
        0.45,
    )
    .block(
        p.bright,
        [0.010 * k, big * 1.2, 0.008 * k],
        [0.0, crown + 0.034 * k + big * 0.5, z],
    );
    // A thin plate between its two faces, or an ear or a fin that stands off
    // the pin would hang on nothing.
    w.drum(
        p.bright,
        [big * 0.56, 0.003 * k],
        [0.0, crown + 0.038 * k + big, z],
        along(Vec3::Z),
        0.0,
    );
    let figure = device::figure(f.kit.mood, p.bright, big);
    // What does not reach the plate has a pin of its own to it; the rays of a
    // sun all do.
    if f.kit.mood != Mood::Regal {
        let pieces = std::cell::RefCell::new(Vec::new());
        device::laid(f.kit.mood, p.bright, big, |[x, y]| {
            pieces.borrow_mut().push([x, y]);
            (Vec3::ZERO, Vec3::Z)
        });
        let up = crown + 0.038 * k + big;
        for [x, y] in pieces.into_inner() {
            if x.hypot(y) > big * 0.2 {
                let thin = 0.0055 * k;
                w.bar(p.bright, [x * 0.2, up + y * 0.2, z], [x, up + y, z], thin);
            }
        }
    }
    for dz in [-0.0045f32, 0.0045] {
        w.put(
            &figure,
            Vec3::new(0.0, crown + 0.038 * k + big, z + dz * k),
            Quat::IDENTITY,
        );
    }
}

/// The lowest and the highest point of a closed `outline` at `x`.
fn span(outline: &[[f32; 2]], x: f32) -> [f32; 2] {
    let n = outline.len();
    (0..n)
        .filter_map(|i| {
            let [a, b] = [outline[i], outline[(i + 1) % n]];
            let t = (x - a[0]) / (b[0] - a[0]);
            (0.0..=1.0).contains(&t).then(|| a[1] + (b[1] - a[1]) * t)
        })
        .fold([f32::MAX, f32::MIN], |[lo, hi], y| [lo.min(y), hi.max(y)])
}

/// A running board, as [`wings`] draws it - what the side-mount spare stands
/// on and the jerrycan is roped to, so neither restates where it is.
pub(super) struct Board {
    /// The board's centre height, and the height of its top face (m).
    pub(super) y: f32,
    pub(super) top: f32,
    /// Its inboard edge - inside the body's own flank at board height - and
    /// its outboard edge, the guard's (m from the centreline).
    pub(super) inner: f32,
    pub(super) outer: f32,
    /// Its forward and after ends (m).
    pub(super) front: f32,
    pub(super) back: f32,
}

/// The running board every guard sweeps into, read off the plan.
pub(super) fn board(plan: &RoadsterPlan) -> Board {
    let l = plan.length;
    let arc = plan.wheel_r * WING_ARC;
    let y = plan.axle_y() - l * 0.0113 + WING_R * l + l * 0.0023;
    let stations = plan.axle_stations();
    let (front, rear) = (stations[0], stations[stations.len() - 1]);
    Board {
        y,
        top: y + l * 0.007,
        inner: plan.side_at(0.0, y) * 0.78,
        outer: plan.track * 0.5 + WING_R * WING_SCALE_X * l,
        front: front - arc - 0.09 * l,
        back: rear + arc + 0.09 * l,
    }
}

/// One side's guard path from its trailing end to its leading one: an arch, the
/// run along the board, and an arch, swept from the WHEEL LANDMARKS - so a
/// guard is over its own wheel by construction.
fn guard_path(plan: &RoadsterPlan, x: f32) -> Vec<([f32; 3], f32)> {
    let l = plan.length;
    let arc = plan.wheel_r * WING_ARC;
    let axle_y = plan.axle_y();
    let board_y = axle_y - l * 0.0113;
    let stations = plan.axle_stations();
    let mut pts: Vec<([f32; 3], f32)> = Vec::with_capacity(stations.len() * 7);
    for (i, &centre) in stations.iter().enumerate() {
        if i > 0 {
            let previous = stations[i - 1];
            pts.push(([x, board_y, previous - arc - 0.10 * l], WING_R * l * 0.94));
            pts.push(([x, board_y, centre + arc + 0.10 * l], WING_R * l * 0.94));
        }
        // A leading half-arc on the first guard and a trailing one on the
        // last, so the ends run out past their wheels the way a wing does,
        // narrowing to their tips; the ones between are the arch alone.
        let (first, last) = (i == 0, i + 1 == stations.len());
        let lead = if first { 196.0f32 } else { 136.0 };
        let tail = if last { -14.0f32 } else { 44.0 };
        for k in 0..5 {
            let d = lead + (tail - lead) * k as f32 / 4.0;
            let a = d.to_radians();
            let slim = match k {
                0 if first => 0.66,
                4 if last => 0.66,
                1 if first => 0.92,
                3 if last => 0.92,
                _ => 1.0,
            };
            pts.push((
                [x, axle_y + arc * a.sin(), centre - arc * a.cos()],
                WING_R * l * slim,
            ));
        }
    }
    pts.reverse();
    pts
}

/// One flattened guard: the outer half of a bored sweep, so it is a pressed
/// shell with a rolled edge, hollow over its wheel.
///
/// Which half is the outer one is the sweep's own business. Its rings are
/// framed off the world's up, or off X where the path sets out along the up -
/// and then the crown of the ring lies a quarter turn further round.
fn guard(points: &[([f32; 3], f32)], m: SovereignMaterialSettings) -> Generator {
    let path: Vec<([f32; 3], f32)> = points
        .iter()
        .map(|&([x, y, z], r)| ([x / WING_SCALE_X, y, z], dim(r)))
        .collect();
    let way = (Vec3::from(path[1].0) - Vec3::from(path[0].0)).normalize();
    let cut = if way.y.abs() < 0.9 {
        [0.0, 0.5]
    } else {
        [0.25, 0.75]
    };
    let mut node = prim(
        with_cut(sweep(&path, 10, 2, m), cut, [0.0, 1.0], 0.84),
        [0.0; 3],
        UPRIGHT,
    );
    node.transform.scale = Fp3([WING_SCALE_X, 1.0, 1.0]);
    node
}

/// One guard a side, the stays that carry it, and the board that ties it to
/// the body.
///
/// On a worn car (`primer`) the near side's FRONT WING - the leading arch and
/// its valance down to the front of the board - is a separate sweep in grey
/// primer: a replacement panel that never matched (#1367). The split shares
/// the board's first station, so the two pieces meet end to end on it.
pub(super) fn wings(kids: &mut Vec<Generator>, w: &mut Work, f: &Fit, primer: bool) {
    let (plan, c, p, k) = (f.plan, f.c, f.p, f.k);
    let l = plan.length;
    let b = board(plan);
    let axle_y = plan.axle_y();
    let arc = plan.wheel_r * WING_ARC;
    for side in [-1.0f32, 1.0] {
        let x = side * plan.track * 0.5;
        let pts = guard_path(plan, x);
        if primer && side == NEAR_SIDE {
            // Five arch points and the board's first: the wing a crash takes.
            let split = pts.len() - 6;
            kids.push(guard(&pts[..=split], c.guard.clone()));
            kids.push(guard(&pts[split..], c.primer.clone()));
        } else {
            kids.push(guard(&pts, c.guard.clone()));
        }
        // The board BRIDGES: its inboard edge is inside the body's own flank
        // at board height and its outboard edge is the guard's.
        let (wide, long) = (b.outer - b.inner, b.front - b.back);
        let at = |across: f32, up: f32| {
            [
                side * (b.inner + b.outer + across * wide) * 0.5,
                b.y + up,
                (b.front + b.back) * 0.5,
            ]
        };
        w.block(stock::IRON, [wide, l * 0.014, long], at(0.0, 0.0));
        for i in 0..4 {
            w.block(
                stock::SHADE,
                [0.022 * k, 0.008 * k, long - 0.03 * k],
                at(0.06 + 0.23 * i as f32, l * 0.007),
            );
        }
        w.block(p.bright, [0.012 * k, l * 0.018, long + 0.004], at(1.0, 0.0));
        // Stays from the body over each wheel, in under the crown.
        for centre in plan.axle_stations() {
            let crown = Vec3::new(x, axle_y + arc + WING_R * l * 0.62, centre);
            let a = (crown.y / plan.crown_at(centre)).clamp(-0.7, 0.55).acos();
            // Where the well is open her skin ends at the rim.
            let (aft, fwd) = plan.cockpit_z();
            let open = (aft..=fwd).contains(&centre);
            let a = if open { a.max(FRAC_PI_2 + 0.10) } else { a };
            let sunk = if open { -0.012 } else { -0.022 };
            let root = f.on(centre, side * a, sunk).0;
            wire(w, stock::IRON, &[root, crown], 0.008 * k);
        }
    }
}

/// Turned bullet lamp shells with a lit lens, tail lamps, a bumper and the
/// side exhaust with its pipes.
pub(super) fn lamps_and_bumper(kids: &mut Vec<Generator>, w: &mut Work, f: &Fit) {
    let (plan, c, p) = (f.plan, f.c, f.p);
    let l = plan.length;
    let k = l / 2.7;
    let shell: Vec<(f32, f32)> = [
        (0.0f32, -0.130f32),
        (0.045, -0.100),
        (0.085, -0.040),
        (0.098, 0.020),
        (0.098, 0.050),
        (0.088, 0.058),
    ]
    .iter()
    .map(|&(r, h)| (r * k, h * k))
    .collect();
    let turn = quat_x(FRAC_PI_2);
    let mounts: Vec<[f32; 3]> = [-1.0f32, 1.0]
        .iter()
        .map(|&s| lamp_mount(plan, s))
        .collect();
    // The crossbar runs lamp to lamp THROUGH the bonnet, so each shell is
    // carried rather than stuck on the side of the panel.
    w.rod(p.bright, mounts[0], mounts[1], l * 0.0055, 0.0);
    // A beam from each lens and a red glow from each tail lamp (#1925),
    // each light at its own lamp.
    let ground = -plan.datum_height();
    let tz = plan.tail_lamps_z();
    let ty = plan.crown_at(tz) * 0.10;
    for (i, &m) in mounts.iter().enumerate() {
        let side = if i == 0 { -1.0f32 } else { 1.0 };
        kids.push(turned(&shell, 16, true, c.brightwork.clone(), m, turn));
        // A bezel, and a peak over the glass.
        w.drum(
            p.bright,
            [0.103 * k, 0.016 * k],
            [m[0], m[1], m[2] + 0.050 * k],
            along(Vec3::Z),
            0.0,
        )
        .block(
            p.bright,
            [0.010 * k, 0.034 * k, 0.110 * k],
            [m[0], m[1] + 0.098 * k, m[2] - 0.004 * k],
        );
        let lens = turned(
            &[(0.0, 0.0), (0.084 * k, 0.0), (0.084 * k, 0.010 * k)],
            14,
            false,
            c.lamp.clone(),
            [m[0], m[1], m[2] + 0.058 * k],
            turn,
        );
        kids.push(lights::headlights(lens, ground));
        // Tail lamp on the quarter, seated on the body's own flank at the
        // station the BODY names (#1367 defect 3), its centre ON the flank
        // (#1393).
        let at = [side * plan.side_at(tz, ty), ty, tz - l * 0.004];
        let tail = turned(
            &[(0.0, 0.0), (0.034 * k, 0.0), (0.034 * k, 0.012 * k)],
            12,
            false,
            c.tail_lamp.clone(),
            at,
            quat_x(-FRAC_PI_2),
        );
        kids.push(lights::running(tail));
        w.drum(p.bright, [0.041 * k, 0.022 * k], at, along(Vec3::Z), 0.0);
    }
    // Bumper: a bowed bar on two short irons, ahead of the radiator and INSIDE
    // the guard line - a bar as wide as the track reads as a chrome moustache
    // at 109 px/m, whatever it is in life.
    let (bz, by) = (plan.bumper_z(), plan.sill_at(0.0) * 0.50);
    let bx = plan.half_width_at(plan.nose_z()) * 1.30;
    kids.push(line(
        &[
            ([-bx, by, bz - l * 0.022], l * 0.0078),
            ([-bx * 0.45, by, bz], l * 0.0078),
            ([bx * 0.45, by, bz], l * 0.0078),
            ([bx, by, bz - l * 0.022], l * 0.0078),
        ],
        8,
        c.brightwork.clone(),
    ));
    for side in [-1.0f32, 1.0] {
        let x = side * bx * 0.42;
        w.rod(
            p.bright,
            [x, by, bz - l * 0.0015],
            [x, by + l * 0.030, plan.radiator_z() - l * 0.010],
            l * 0.0055,
            0.0,
        );
    }
    // Side exhaust, out of the bonnet flank and along the sill, and the pipes
    // that feed it.
    let path = exhaust_path(plan);
    let pipe: Vec<([f32; 3], f32)> = path.iter().map(|&(p, _)| (p, l * 0.0125)).collect();
    kids.push(line(&pipe, 8, c.brightwork.clone()));
    let on_pipe = |z: f32| {
        let i = path
            .windows(2)
            .position(|s| z <= s[0].0[2] && z >= s[1].0[2])
            .unwrap_or(0);
        let [a, b] = [path[i].0, path[i + 1].0].map(Vec3::from);
        a.lerp(b, (a.z - z) / (a.z - b.z))
    };
    for i in 0..4 {
        let z = (0.292 - 0.050 * i as f32) * l;
        let (root, out) = f.on(z, 1.44, -0.006 * k);
        let elbow = root + out * 0.040 * k - Vec3::new(0.0, 0.012 * k, 0.010 * k);
        let foot = on_pipe(z - 0.040 * l);
        w.line(p.bright, &[root, elbow, foot], 0.0135 * k).drum(
            p.bright,
            [0.024 * k, 0.012 * k],
            (root + out * 0.010 * k).to_array(),
            along(out),
            0.0,
        );
    }
}

/// The headlamp station on `side` - standing off the bonnet's shoulder, read
/// off the flank so the shell is always against the panel.
fn lamp_mount(plan: &RoadsterPlan, side: f32) -> [f32; 3] {
    let z = 0.400 * plan.length;
    let y = plan.crown_at(z) * 0.30;
    [side * plan.side_at(z, y) * 1.12, y + plan.length * 0.017, z]
}

/// The side exhaust's stations, tail last, read off the body's OWN flank at
/// every one.
///
/// A fixed height would leave the pipe hanging in air aft, where the section
/// is a third of what it is amidships - the same mistake as a mount on a
/// guessed fraction, one part further out.
pub(super) fn exhaust_path(plan: &RoadsterPlan) -> Vec<([f32; 3], f32)> {
    let l = plan.length;
    [0.300f32, 0.180, 0.0, -0.250, -0.392]
        .iter()
        .enumerate()
        .map(|(i, &zf)| {
            let z = zf * l;
            let y = plan.sill_at(z) * if i == 0 { 0.30 } else { 0.66 };
            ([plan.side_at(z, y) + l * 0.006, y, z], l * 0.0105)
        })
        .collect()
}

/// What an open car has over a closed one along her bonnet's sides: nothing
/// but the air, so a closed car's scuttle gets two vents in its place.
pub(super) fn scuttle_vents(w: &mut Work, f: &Fit) {
    if f.top == RoadsterTop::Open {
        return;
    }
    for side in [-1.0f32, 1.0] {
        let (at, out) = f.on(0.045 * f.plan.length, side * 0.55, 0.0);
        w.drum(
            f.p.bright,
            [0.024 * f.k, 0.070 * f.k],
            (at + Vec3::Y * 0.024 * f.k).to_array(),
            UPRIGHT,
            0.0,
        )
        .drum(
            stock::SHADE,
            [0.026 * f.k, 0.020 * f.k],
            (at + Vec3::new(0.0, 0.050 * f.k, 0.016 * f.k)).to_array(),
            along(Vec3::Z + out * 0.1),
            0.0,
        );
    }
}
