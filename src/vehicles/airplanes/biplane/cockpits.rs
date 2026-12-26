//! Her two open cockpits: what is let into each - a floor, a seat, a stick
//! and a panel - the leather round its rim, its windscreen, and the cap that
//! hangs on the head rest of the after one, where whoever flies her sits.
//! The autogyro's (`helicopters::autogyro`), under a wing.

use std::f32::consts::FRAC_PI_2;

use bevy::math::{Quat, Vec3};

use super::super::super::craftwork::air_loads::{
    flying_cap, panel, seat, steps, stick, windscreen,
};
use super::super::super::craftwork::{Coat, Work};
use super::Fit;
use super::fuselage::{COCKPITS, RIM};

/// The cockpits' floor (prototype frame): so high that whoever sits there
/// looks out over the rim, and is seen.
fn floor(f: &Fit) -> f32 {
    let (y, _, h) = f.plan.fuse_at(0.50);
    y - 0.18 * h
}

/// The station a cockpit's seat stands at, aft of its middle.
fn seat_z(cockpit: usize) -> f32 {
    let (aft, fore) = COCKPITS[cockpit];
    (aft + fore) / 2.0 - 0.035
}

/// Where one sits in the `i`th cockpit, the front one first.
pub(super) fn on_seat(f: &Fit, i: usize) -> Vec3 {
    f.v(0.0, floor(f), seat_z(i)) + Vec3::Y * 0.076 * f.room
}

/// The top of the after seat's head rest.
pub(super) fn head_rest(f: &Fit) -> Vec3 {
    f.v(0.0, floor(f), seat_z(1)) + Vec3::new(0.0, 0.305, -0.101) * f.room
}

/// What is in them.
pub(super) fn inside(w: &mut Work, f: &Fit) {
    let room = f.room;
    let c = &f.p.cabin;
    f.boards(w, c.dark, &[0.130, 0.280, 0.460, 0.640, 0.790], floor(f));
    for (i, &(_, fore)) in COCKPITS.iter().enumerate() {
        let at = |z: f32| f.v(0.0, floor(f), z) - Vec3::Y * 0.004;
        w.put(&seat(c).scaled(0.90 * room), at(seat_z(i)), Quat::IDENTITY)
            .put(
                &stick(c, 0.140 * room),
                at(seat_z(i) + 0.110),
                Quat::IDENTITY,
            )
            .put(
                &panel(c, 0.180, 0.300).scaled(room),
                at(fore - 0.010),
                Quat::IDENTITY,
            );
    }
    let cap = flying_cap(Coat::like(&f.c.leather), f.p.glint, f.p.metal);
    w.put(
        &cap.scaled(0.94 * room),
        head_rest(f),
        Quat::from_rotation_x(-0.12),
    );
}

/// The leather round their rims.
pub(super) fn rims(w: &mut Work, f: &Fit) {
    let hide = Coat::like(&f.c.leather);
    let size = [0.024 * f.k, 0.022 * f.k];
    for (aft, fore) in COCKPITS {
        let [a, b] = [aft, fore].map(|z| f.z(z));
        f.shell
            .lines(w, hide, &steps([a, RIM], [b, RIM], 3), size, 0.002);
        for z in [a, b] {
            f.shell.lines(
                w,
                hide,
                &steps([z, RIM - 0.04], [z, FRAC_PI_2], 3),
                size,
                0.002,
            );
        }
    }
}

/// The two windscreens.
pub(super) fn screens(w: &mut Work, f: &Fit) {
    for (_, fore) in COCKPITS {
        let z = fore + 0.022;
        let one = windscreen(f.p.metal, f.p.glint, [0.190, 0.074]).scaled(f.room);
        w.put(&one, f.v(0.0, f.plan.crown(z) - 0.004, z), Quat::IDENTITY);
    }
}
