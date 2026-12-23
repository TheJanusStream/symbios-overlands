//! The rover's equipment deck: ONE plate, the band round its edge that
//! carries her identity, and what is bolted, wrapped and clipped on it.
//!
//! **A deck is a PLATE.** A deck's whole job is to be flat, and #1375's
//! finding decides the vocabulary before the shape is drawn: a Spine pushes
//! a radial ring normal at every station whatever its resolution, so a swept
//! deck shades as a barrel. The res-4 sweep over this same plan form was
//! drawn beside it and rejected for exactly that, and its rounded crown also
//! floated the antenna whip off into a second component.
//!
//! So she is one [`tapered_plate`] with a FLAT chamfer (one bevel segment),
//! cut to the section the plan publishes, with a `taper_bottom` that draws
//! her underside in - a machined plate rather than a slab.

use bevy::math::{Quat, Vec3};

use crate::pds::avatar::livery::RoverColours;
use crate::pds::generator::Generator;
use crate::seeded_defaults::{OrnatenessTier, RoverVariant, WearTier};

use super::super::super::craftwork::land_loads::{BLUE, RED, YOLK, cut};
use super::super::super::craftwork::{Coat, UPRIGHT, Work, faced, fp4, stock};
use super::{Fit, NO_TURN, RoverPlan, plate, tapered_plate};

/// Gold film, and the same in its folds.
pub(super) const FILM: Coat = Coat::metal([0.86, 0.56, 0.14], 0.30, 0.6);
const DUST: Coat = Coat::new([0.52, 0.31, 0.19], 1.0);

/// How far the deck's underside is drawn in, per axis `[x, z]`.
const DECK_TAPER_BOTTOM: [f32; 2] = [0.12, 0.06];

/// The chamfer the deck's vertical edges are cut at, as a fraction of its
/// smaller footprint axis. The monolith's is nearly square: her whole idiom
/// is the hard edge, and a 0.10 chamfer on the deck under a slab reads as a
/// rounded tray.
const DECK_CHAMFER: f32 = 0.10;
const MONOLITH_CHAMFER: f32 = 0.03;

/// The deck and, on every variant but the carapace, the band round it.
///
/// The carapace has no band: her shell overhangs the deck's edge, so a band
/// there would be invisible, and her identity is the lit DORSAL RIDGE along
/// the shell's crown instead ([`super::instruments`]). Her deck is drawn in
/// the dark running-deck colour rather than the scheme, because the scheme
/// is on the shell.
pub(super) fn plate_and_band(kids: &mut Vec<Generator>, plan: &RoverPlan, c: &RoverColours) {
    let carapace = plan.variant == RoverVariant::Carapace;
    let (_, _, zc, run) = plan.deck_run();
    kids.push(tapered_plate(
        [plan.half_w() * 2.0, plan.depth() * 2.0, run],
        if carapace { &c.under } else { &c.body },
        [0.0, 0.0, zc],
        NO_TURN,
        if plan.variant == RoverVariant::Monolith {
            MONOLITH_CHAMFER
        } else {
            DECK_CHAMFER
        },
        [0.0; 2],
        DECK_TAPER_BOTTOM,
    ));
    if !carapace {
        band(kids, plan, c);
    }
}

/// **Identity.** A band right round the deck's edge, a hair proud of it and
/// a hair over the datum - the one trim line every variant but the carapace
/// wears, and lit on every seed she has.
///
/// It is what says "livery" on a machine whose largest surface is a solar
/// panel. Lit alone, without the rims, half the machine dies; the rims lit
/// alone leave her body unclaimed. Both were drawn (#1378 Q-H).
fn band(kids: &mut Vec<Generator>, plan: &RoverPlan, c: &RoverColours) {
    let (_, _, zc, run) = plan.deck_run();
    let proud = plan.at(0.012);
    kids.push(plate(
        [
            plan.half_w() * 2.0 + proud,
            plan.depth() * 0.36,
            run + proud,
        ],
        &c.strip,
        [0.0, plan.depth() * 0.42, zc],
        NO_TURN,
        0.10,
    ));
}

/// What is on the plate: her instruments' box hung under it, wrapped in gold
/// film on a surveyor, the mission's stripes on her flanks, cables from box
/// to mast in their clips, and the dust of the road.
pub(super) fn fittings(w: &mut Work, fit: &Fit) {
    let (plan, p) = (fit.plan, fit.p);
    let l = plan.length;
    let (hw, depth) = (plan.half_w(), plan.depth());
    let (z0, z1, zc, run) = plan.deck_run();
    // The box of her insides, hung under the deck.
    let (bw, bh, bz) = (hw * 1.40, 0.052 * l, run * 0.62);
    let by = -depth - bh / 2.0 + 0.008 * l;
    let film = plan.variant == RoverVariant::Surveyor;
    w.block(
        if film { FILM.shade(0.72) } else { p.under },
        [bw, bh, bz],
        [0.0, by, zc],
    );
    if film {
        // The film never lies flat: tilted to and fro along both sides and
        // across her stern and her bow.
        let n = 8;
        let step = bz / n as f32;
        for s in [-1.0f32, 1.0] {
            for i in 0..n {
                let lean = if i % 2 == 0 { 0.16 } else { -0.13 };
                w.block_turned(
                    [FILM, FILM.shade(0.84), FILM.shade(1.12)][i % 3],
                    [0.010 * l, bh * 1.04, step * 1.05],
                    [
                        s * (bw / 2.0 + 0.001 * l),
                        by - 0.002 * l * (i % 2) as f32,
                        zc + (i as f32 + 0.5 - n as f32 / 2.0) * step,
                    ],
                    fp4(Quat::from_rotation_y(s * lean) * Quat::from_rotation_z(-s * lean * 0.7)),
                );
            }
            for i in 0..5 {
                let lean = if i % 2 == 0 { 0.15 } else { -0.15 };
                w.block_turned(
                    [FILM.shade(1.12), FILM, FILM.shade(0.84)][i % 3],
                    [bw / 5.0 * 1.05, bh * 1.04, 0.010 * l],
                    [
                        (i as f32 - 2.0) * bw / 5.0,
                        by,
                        zc + s * (bz / 2.0 + 0.001 * l),
                    ],
                    fp4(Quat::from_rotation_y(lean)),
                );
            }
        }
    }
    // The flanks are drawn in to the underside; a drawing on them stands
    // proud of the band only over and under it.
    if plan.variant != RoverVariant::Carapace && fit.o != OrnatenessTier::Plain {
        let lean = DECK_TAPER_BOTTOM[0] * hw;
        for s in [-1.0f32, 1.0] {
            let up = Vec3::new(s * lean, depth, 0.0);
            let out = Vec3::new(s * up.y, -up.x.abs(), 0.0).normalize();
            let mut stripes = Work::new();
            let d = -s;
            let (lo, hi) = (0.06 * depth, 0.98 * depth);
            for (i, coat) in [RED, stock::LIME, YOLK].into_iter().enumerate() {
                let x = d * (0.055 - 0.024 * i as f32) * l;
                let (u, v) = (0.0095 * l, d * 0.030 * l);
                cut(
                    &mut stripes,
                    coat,
                    &[[x - u, lo], [x + u, lo], [x + u + v, hi], [x - u + v, hi]],
                    0.0025,
                );
            }
            w.set(
                &stripes,
                [s * (hw - lean), -depth, z1 - 0.150 * l],
                faced(up, out),
            );
        }
    }
    // Rails for a hand along both edges of the after deck, and two hatches
    // on the foredeck under their bolts.
    for s in [-1.0f32, 1.0] {
        let x = s * hw * 0.90;
        let (a, b) = (z0 + 0.030 * l, z0 + 0.150 * l);
        let up = 0.026 * l;
        w.line(
            p.frame,
            &[
                Vec3::new(x, depth - 0.004 * l, a),
                Vec3::new(x, depth + up, a + 0.010 * l),
                Vec3::new(x, depth + up, b - 0.010 * l),
                Vec3::new(x, depth - 0.004 * l, b),
            ],
            0.0050 * l,
        );
    }
    if plan.variant != RoverVariant::Carapace {
        let mut hatch = Work::new();
        let (a, b) = (hw * 0.62, 0.090 * l);
        hatch.block(p.under, [a, 0.008 * l, b], [0.0; 3]).block(
            p.frame,
            [a * 0.30, 0.014 * l, 0.010 * l],
            [0.0, 0.0, b * 0.24],
        );
        for (i, j) in [(-1.0f32, -1.0f32), (-1.0, 1.0), (1.0, -1.0), (1.0, 1.0)] {
            hatch.block(
                p.frame,
                [0.010 * l, 0.012 * l, 0.010 * l],
                [i * a * 0.42, 0.0, j * b * 0.40],
            );
        }
        w.set(&hatch, [0.0, depth + 0.001 * l, z1 - 0.060 * l], UPRIGHT);
    }
    cables(w, fit);
    if fit.wear != WearTier::Pristine {
        dust(w, fit);
    }
}

/// Three cables from the mast's foot aft along the near edge of the deck, in
/// clips, and down over it.
fn cables(w: &mut Work, fit: &Fit) {
    let (plan, p) = (fit.plan, fit.p);
    let l = plan.length;
    let (hw, y) = (plan.half_w(), plan.top());
    if plan.variant == RoverVariant::Carapace {
        return;
    }
    for (i, coat) in [RED, YOLK, BLUE.shade(1.6)].into_iter().enumerate() {
        let x = hw * 0.80 + (i as f32 - 1.0) * 0.011 * l;
        let off = 0.004 * l;
        w.line(
            coat,
            &[
                Vec3::new(hw * 0.60, y + off, 0.215 * l - 0.006 * l * i as f32),
                Vec3::new(x, y + off, 0.180 * l - 0.008 * l * i as f32),
                Vec3::new(x, y + off, -0.180 * l),
                Vec3::new(x - 0.030 * l, y - 0.004 * l, -0.225 * l),
            ],
            0.0044 * l,
        );
    }
    for z in [0.130f32, 0.030, -0.070, -0.160] {
        w.block(
            p.frame,
            [0.044 * l, 0.013 * l, 0.011 * l],
            [hw * 0.80, y + 0.003 * l, z * l],
        );
    }
}

/// Red dust, thrown up over the lower half of her flanks and lying in the
/// corners of her deck.
fn dust(w: &mut Work, fit: &Fit) {
    let plan = fit.plan;
    let (hw, depth) = (plan.half_w(), plan.depth());
    let (_, _, zc, run) = plan.deck_run();
    let lean = DECK_TAPER_BOTTOM[0] * hw;
    let n = 10;
    for s in [-1.0f32, 1.0] {
        let up = Vec3::new(s * lean, depth, 0.0);
        let out = Vec3::new(s * up.y, -up.x.abs(), 0.0).normalize();
        let mut rim: Vec<[f32; 2]> = (0..=n)
            .map(|i| {
                let t = i as f32 / n as f32 - 0.5;
                let hop = (i as f32 * 0.618 + 0.17).fract();
                [t * run * 0.90, depth * (0.20 + 0.42 * hop)]
            })
            .collect();
        rim.push([run * 0.45, 0.02 * depth]);
        rim.push([-run * 0.45, 0.02 * depth]);
        let mut band = Work::new();
        cut(&mut band, DUST, &rim, 0.0045);
        w.set(&band, [s * (hw - lean), -depth, zc], faced(up, out));
    }
}
