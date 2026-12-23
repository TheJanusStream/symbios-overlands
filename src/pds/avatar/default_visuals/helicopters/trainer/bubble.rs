//! The bubble: one sweep that is nearly all pane, the tub under it, the
//! frames and the light in them, the door hoop, and the painted bulkhead
//! that closes it at the back.
//!
//! What is metal is cut from the bubble's own sweep (`air_loads::Shell`):
//! the chin, which is the cabin's tub; and what is glass is what is left
//! open over it - but for two pieces that are tinted, the sun shade over the
//! seats and the round vent in her nose. The door hoop is a ring of the same
//! sweep a few millimetres proud.

use std::f32::consts::FRAC_PI_2;

use crate::pds::generator::Generator;
use crate::pds::texture::SovereignMaterialSettings;
use crate::pds::types::Fp3;

use super::super::super::common::{id_quat, prim, sweep};
use super::super::super::craftwork::Work;
use super::super::super::craftwork::air_loads::{Shell, handle, shown, steps};
use super::super::{PodPlan, TrainerColours, dim};
use super::Fit;

/// The facets round the bubble's section.
const BUBBLE_RES: u32 = 30;

/// The bubble's rear, the cabin's back wall (prototype frame).
pub(super) const BULKHEAD_Z: f32 = 0.935;

/// The door hoop's stations, and where the vent in her nose begins.
const HOOP: [f32; 2] = [1.300, 1.335];
const VENT: f32 = 1.590;

/// How far up her flank the painted chin reaches, in radians over its widest,
/// and how far down the tinted shade comes.
const CHIN: f32 = -0.88;
const SHADE: f32 = 1.06;

/// The bubble's skin in the drawn frame.
pub(super) fn shell(plan: &PodPlan) -> Shell {
    Shell::new(&plan.pod_sweep(0.0), plan.section(), BUBBLE_RES)
}

/// What there is of the bubble: the tinted shade over the seats, the vent in
/// her nose, the painted chin and the hoop.
pub(super) fn bubble(kids: &mut Vec<Generator>, f: &Fit) {
    let (shell, c) = (f.shell, f.c);
    let tip = f.z(2.0);
    let all = [-FRAC_PI_2, FRAC_PI_2];
    for (run, up, proud, material) in [
        (
            [BULKHEAD_Z, HOOP[0] + 0.01],
            [SHADE, FRAC_PI_2],
            0.0,
            &c.glass,
        ),
        ([VENT, 2.0], all, 0.0, &c.glass),
        (
            [BULKHEAD_Z, VENT + 0.01],
            [-FRAC_PI_2, CHIN],
            0.004,
            &c.body,
        ),
    ] {
        let run = run.map(|z| f.z(z).min(tip));
        kids.push(shell.cut(run, up, f.plan.len(proud), material.clone()));
    }
    // The door hoop, all the way round where the doors hang: her identity.
    kids.push(shell.ring(HOOP.map(|z| f.z(z)), f.plan.len(0.009), c.stripe.clone()));
}

/// The frames of her panes, the light in them, and what is on her tub.
pub(super) fn frames(w: &mut Work, f: &Fit) {
    let k = f.k;
    let z = |v: f32| f.z(v);
    let frame = f.p.frame;
    let size = [0.016 * k, 0.010 * k];
    let hoop = |at: f32, from: f32, n: usize| steps([z(at), from], [z(at), FRAC_PI_2], n);
    f.shell
        .lines(w, frame, &hoop(BULKHEAD_Z + 0.012, CHIN, 6), size, 0.0);
    f.shell
        .lines(w, frame, &hoop(VENT, CHIN, 3), [0.012 * k, 0.010 * k], 0.0);
    let sill = steps([z(BULKHEAD_Z), CHIN], [z(VENT), CHIN], 6);
    f.shell
        .lines(w, frame, &sill, [0.018 * k, 0.012 * k], 0.003);
    // The two halves of the bubble meet amid the windscreen.
    let post = steps([z(HOOP[1]), FRAC_PI_2], [z(VENT), FRAC_PI_2], 4);
    f.shell
        .line(w, frame, &post, 1.0, [0.010 * k, 0.008 * k], 0.0);
    // The shade's edge, and light in the panes.
    let edge = steps([z(BULKHEAD_Z), SHADE], [z(HOOP[0]), SHADE], 3);
    f.shell.lines(w, frame, &edge, [0.010 * k, 0.008 * k], 0.0);
    for side in [1.0f32, -1.0] {
        for (from, to, wide) in [
            ([1.350, 1.15], [1.515, CHIN], 0.050f32),
            ([1.420, 1.00], [1.550, CHIN], 0.018),
            ([1.020, 0.90], [1.140, CHIN], 0.040),
            ([1.085, 0.80], [1.200, CHIN], 0.014),
        ] {
            let run = [[z(from[0]), from[1]], [z(to[0]), to[1]]];
            f.shell.glint(w, f.p.glint, run, side, wide * k, 2);
        }
        // The door's handle and its two hinges on the hoop, and a handle to
        // climb in by behind it.
        let run = [[z(0.985), CHIN + 0.04], [z(1.030), CHIN + 0.04]];
        f.shell
            .line(w, f.p.metal, &run, side, [0.014 * k, 0.014 * k], 0.004);
        for up in [-0.45f32, 0.40] {
            let run = [[z(1.275), up], [z(1.345), up]];
            f.shell
                .line(w, f.p.dark, &run, side, [0.026 * k, 0.012 * k], 0.013 * k);
        }
        let at = [z(BULKHEAD_Z + 0.012), 0.20];
        w.put(
            &handle(f.p.metal, 0.090 * k),
            f.shell.at(at, side, 0.004),
            shown(f.shell.out(at, side)),
        );
        // Seams of the tub, and the strakes one stands on to climb in.
        for at in [1.10f32, 1.40] {
            let seam = steps([z(at), CHIN], [z(at), -FRAC_PI_2], 3);
            f.shell
                .line(w, f.p.dark, &seam, side, [0.004, 0.004], 0.005 * k);
        }
        let strake = steps([z(1.02), CHIN - 0.16], [z(1.26), CHIN - 0.16], 3);
        f.shell.line(
            w,
            f.p.second,
            &strake,
            side,
            [0.022 * k, 0.012 * k],
            0.006 * k,
        );
    }
}

/// How far ahead of its first station the bubble is DRAWN (m, prototype
/// frame), read off the mesher's own vertices of the very piece [`bubble`]
/// draws there, without building its mesh (`primitive_outline`) - the blunt
/// nose's bulge, which her box's nose takes on
/// ([`PodPlan::with_nose_reach`]). The girth raises each station by half its
/// own growth, so the centreline climbs off the small first station and the
/// rings it tilts lean forward: 3.7 cm on her slimmest bubble, 7.5 on her
/// fullest. The node's section scale stretches `y` alone, so the reach is
/// the mesh's own.
pub(super) fn nose_reach(plan: &PodPlan) -> f32 {
    let tip = [VENT, 2.0].map(|z| plan.at(0.0, 0.0, z)[2]);
    let all = [-FRAC_PI_2, FRAC_PI_2];
    let g = shell(plan).cut(tip, all, 0.0, SovereignMaterialSettings::default());
    let front = crate::world_builder::primitive_outline(&g.kind)
        .into_iter()
        .map(|p| p.z)
        .fold(f32::MIN, f32::max);
    let nose = plan.at(0.0, 0.0, plan.nose())[2];
    (front - nose) / plan.len(1.0)
}

/// The bulkhead: a painted disc closing the bubble at the back, drawn its
/// section times taller than wide as the bubble is - a short sweep along her
/// length under the bubble's own node scale, where the prototype turned a
/// cylinder under a non-uniform scale (a turn under one is no similarity,
/// and `touch` cannot read it).
pub(super) fn bulkhead(kids: &mut Vec<Generator>, plan: &PodPlan, c: &TrainerColours) {
    let (y, r, _) = plan.pod_at(BULKHEAD_Z);
    let section = plan.section();
    let disc = |z: f32| {
        let [x, y, z] = plan.at(0.0, y, z);
        ([x, y / section, z], dim(plan.len(r * 0.98)))
    };
    let mut g = prim(
        sweep(
            &[disc(BULKHEAD_Z - 0.002), disc(BULKHEAD_Z - 0.022)],
            24,
            2,
            c.body.clone(),
        ),
        [0.0; 3],
        id_quat(),
    );
    g.transform.scale = Fp3([1.0, section, 1.0]);
    kids.push(g);
}
