//! The rover's ladder: masses that read at play distance, never trinkets
//! (#1359 F6), and wear where the chase camera looks. Cumulatively:
//!
//! * **Adorned**: the STERN PALLET, a sample box each side bolted across the
//!   deck's after face, with their catches and a handle each; and the
//!   mission's stripes on her flanks, drawn with the deck.
//! * **Ornate**: the variant's own SECOND MASS - a wing panel folded out
//!   beside the first, a head plate lapped under the shell's fore end, or a
//!   second stele on the slab's far quarter - and the ANTENNA WHIP with its
//!   red beacon, the tallest thing she carries.
//! * **Worn**: the near-REAR rim in bare steel, drawn with the wheels, and
//!   red dust up to the rims and along the deck.
//! * **Battered**: DEAD CELLS in the surveyor's panel, or a panel patched in
//!   primer on the monolith's roof or the carapace's shell.
//!
//! # Her masses go on the stern, and that is a render result
//!
//! The pallet was first drawn on the open foredeck, where the solar panel
//! hid both boxes completely at 12 m. The deck's AFTER FACE is the face a
//! camera at yaw 315 looks straight at, and it is also the one placement all
//! three variants share, because every one of them leaves her stern clear.

use bevy::math::{Quat, Vec3};

use crate::pds::generator::Generator;
use crate::seeded_defaults::{OrnatenessTier, RoverVariant, WearTier};

use super::super::super::craftwork::{UPRIGHT, Work, along, fp4, stock};
use super::instruments::{Panel, SLAB_W, Shell, cells, slab_top};
use super::{Fit, NEAR, NO_TURN, id_quat, plate, prim, superellipsoid, tapered_plate};

/// What the tiers add, cumulatively.
pub(super) fn dress(kids: &mut Vec<Generator>, w: &mut Work, fit: &Fit) {
    if fit.o != OrnatenessTier::Plain {
        pallet(w, fit);
    }
    if fit.o == OrnatenessTier::Ornate {
        match fit.plan.variant {
            RoverVariant::Surveyor => wing_panel(w, fit),
            RoverVariant::Carapace => head_plate(kids, fit),
            RoverVariant::Monolith => stele(kids, fit),
        }
        whip(w, fit);
    }
    if fit.wear == WearTier::Battered {
        patch(w, fit);
    }
}

/// Adorned: the STERN PALLET - a sample box each side bolted across the
/// deck's after face, the taller one on the near side so the two read as a
/// pallet rather than as a pair.
///
/// Both reach INSIDE the deck's after plane and under its top: a plate
/// deck's stern is a PLANE, not a swept form's ball, so anything laid on it
/// has to reach in (the armoured car's stern rails, #1375). On a surveyor
/// they stop under her panel.
fn pallet(w: &mut Work, fit: &Fit) {
    let (plan, p) = (fit.plan, fit.p);
    let l = plan.length;
    let z = plan.tail_z() - 0.040 * l;
    for (s, hf) in [(NEAR, 0.115f32), (-NEAR, 0.086)] {
        let (wide, deep) = (plan.half_w() * 0.86, 0.105 * l);
        let mut top = plan.top() + 0.58 * hf * l;
        if plan.variant == RoverVariant::Surveyor {
            top = top.min(plan.top() + 0.036 * l);
        }
        let foot = plan.top() - 0.42 * hf * l - hf * l * 0.5;
        let h = top - foot;
        let at = Vec3::new(s * plan.half_w() * 0.48, foot + h / 2.0, z);
        let mut one = Work::new();
        one.block(p.boxes, [wide, h, deep], [0.0; 3])
            .block(
                p.boxes,
                [wide * 1.05, h * 0.13, deep * 1.06],
                [0.0, h * 0.34, 0.0],
            )
            .block(
                p.strip,
                [wide * 0.98, h * 0.07, deep * 1.02],
                [0.0, h * 0.12, 0.0],
            );
        for e in [-1.0f32, 1.0] {
            // Ribs up the corners and a catch by each.
            one.block(
                p.arm,
                [0.012 * l, h * 1.01, deep * 1.05],
                [e * wide * 0.44, 0.0, 0.0],
            )
            .block(
                p.arm,
                [0.016 * l, 0.022 * l, 0.012 * l],
                [e * wide * 0.24, h * 0.27, -deep * 0.54],
            );
        }
        let y = -h * 0.06;
        one.line(
            p.arm,
            &[
                Vec3::new(-wide * 0.17, y, -deep * 0.49),
                Vec3::new(-wide * 0.17, y - 0.004 * l, -deep * 0.68),
                Vec3::new(wide * 0.17, y - 0.004 * l, -deep * 0.68),
                Vec3::new(wide * 0.17, y, -deep * 0.49),
            ],
            0.0050 * l,
        );
        w.put(&one, at, Quat::IDENTITY);
    }
}

/// Ornate: an ANTENNA WHIP off the deck's far quarter, with a red beacon cap
/// at its tip.
///
/// **The cap counts, not the tip.** The whip's tip is clamped a cap's
/// half-height under rule 6's line so the highest DRAWN point lands under
/// it: clamping the tip alone left the beacon standing above the cap, at
/// 2.766 m over the ground at the 3.60 m corner against 2.740 m now. The
/// margin is 6 cm, so a planted fault smaller than that proves nothing
/// (#1374).
///
/// On a carapace it rises off the SHELL'S CROWN rather than off the deck,
/// which the shell overhangs.
fn whip(w: &mut Work, fit: &Fit) {
    let (plan, p) = (fit.plan, fit.p);
    let l = plan.length;
    let (x, z) = (-NEAR * plan.half_w() * 0.82, -0.300 * l);
    let base = if plan.variant == RoverVariant::Carapace {
        Shell::of(plan).crown(z) - plan.at(0.030)
    } else {
        plan.top()
    };
    let tip = (base + 0.400 * l).min(plan.cap_y() - plan.at(0.012));
    let run = [
        [x, base - plan.at(0.012), z, plan.at(0.0085)],
        [x, (base + tip) * 0.5, z - plan.at(0.012), plan.at(0.0060)],
        [x, tip, z - plan.at(0.040), plan.at(0.0045)],
    ];
    w.cane(p.arm, &run).drum(
        p.frame,
        [0.0085 * l, 0.012 * l],
        [run[1][0], run[1][1], run[1][2]],
        UPRIGHT,
        0.0,
    );
    // The coil at its foot, and the beacon.
    for i in 0..4 {
        w.drum(
            p.frame,
            [0.014 * l, 0.007 * l],
            [
                x,
                base + (0.034 + 0.013 * i as f32) * l,
                z - 0.001 * l * i as f32,
            ],
            UPRIGHT,
            0.0,
        );
    }
    w.drum(
        p.tip,
        [0.012 * l, 0.016 * l],
        [x, tip, z - 0.040 * l],
        UPRIGHT,
        0.3,
    );
}

/// Ornate, the surveyor's: a SECOND panel, a wing folded out on the far side
/// of the first at the same tilt - read in the first panel's own frame, so
/// it lies flush with it whatever the seed - on two hinges.
fn wing_panel(w: &mut Work, fit: &Fit) {
    let (plan, p) = (fit.plan, fit.p);
    let panel = Panel::of(plan);
    let wide = panel.half_w * 0.80;
    let dx = -NEAR * (panel.half_w + wide * 0.5 - plan.at(0.004));
    let turn = Quat::from_array(panel.rot());
    let run = panel.run * 0.72;
    w.put(
        &cells(fit, [wide, run, panel.thick], [2, 4], None),
        Vec3::from(panel.on(dx, 0.0, -panel.run * 0.10)),
        turn,
    );
    for t in [-0.34f32, 0.34] {
        let at = panel.on(
            -NEAR * panel.half_w,
            0.006 * plan.length,
            -panel.run * 0.10 + t * run,
        );
        w.block_turned(
            p.arm,
            [
                0.040 * plan.length,
                0.016 * plan.length,
                0.022 * plan.length,
            ],
            at,
            fp4(turn),
        );
    }
}

/// Ornate, the carapace's: a HEAD PLATE lapped under the shell's fore end,
/// the way a beetle's pronotum laps its wing cases.
fn head_plate(kids: &mut Vec<Generator>, fit: &Fit) {
    let (plan, c) = (fit.plan, fit.c);
    let s = Shell::of(plan);
    kids.push(prim(
        superellipsoid(
            [s.half[0] * 0.70, s.half[1] * 0.74, s.half[2] * 0.34],
            1.0,
            1.0,
            12,
            20,
            c.shell.clone(),
        ),
        [0.0, s.at[1] - plan.at(0.012), s.at[2] + s.half[2] * 0.86],
        id_quat(),
    ));
}

/// Ornate, the monolith's: a second, lower STELE on the slab's far quarter,
/// a lit band round it - and held under rule 6's cap by construction, as the
/// slab it stands beside is.
fn stele(kids: &mut Vec<Generator>, fit: &Fit) {
    let (plan, c) = (fit.plan, fit.c);
    let l = plan.length;
    let (x, z) = (-NEAR * plan.half_w() * SLAB_W * 0.50, -0.200 * l);
    let h = (0.170 * l).min(plan.cap_y() - slab_top(plan));
    let y0 = slab_top(plan) - plan.at(0.008);
    kids.push(tapered_plate(
        [plan.at(0.070), h, plan.at(0.050)],
        &c.body,
        [x, y0 + h * 0.5, z],
        NO_TURN,
        0.05,
        [0.30, 0.30],
        [0.0; 2],
    ));
    kids.push(plate(
        [plan.at(0.074), plan.at(0.014), plan.at(0.054)],
        &c.strip,
        [x, y0 + h * 0.62, z],
        NO_TURN,
        0.05,
    ));
}

/// Battered, where the camera looks: a panel patched in primer on the
/// monolith's roof, or a cross of sticking plaster on the carapace's shell.
/// The surveyor's wear is in her cells, drawn with them.
fn patch(w: &mut Work, fit: &Fit) {
    let (plan, p) = (fit.plan, fit.p);
    let l = plan.length;
    match plan.variant {
        RoverVariant::Monolith => {
            let at = [
                NEAR * plan.half_w() * SLAB_W * 0.36,
                slab_top(plan) - 0.002 * l,
                -0.190 * l,
            ];
            let wide = plan.half_w() * SLAB_W * 0.56;
            w.block(p.primer, [wide, 0.012 * l, 0.110 * l], at);
            for (i, j) in [(-1.0f32, -1.0f32), (-1.0, 1.0), (1.0, -1.0), (1.0, 1.0)] {
                w.block(
                    p.arm,
                    [0.010 * l, 0.018 * l, 0.010 * l],
                    [at[0] + i * wide * 0.40, at[1], at[2] + j * 0.044 * l],
                );
            }
        }
        RoverVariant::Carapace => {
            let (at, out) = Shell::of(plan).on(NEAR * 0.62, -0.50, 0.002 * l);
            let lie = Quat::from_array(along(out).0);
            for turn in [0.75f32, -0.75] {
                w.block_turned(
                    stock::LIME,
                    [0.030 * l, 0.008 * l, 0.110 * l],
                    (at + out * 0.0006 * l * turn).to_array(),
                    fp4(lie * Quat::from_rotation_y(turn)),
                );
            }
        }
        RoverVariant::Surveyor => {}
    }
}
