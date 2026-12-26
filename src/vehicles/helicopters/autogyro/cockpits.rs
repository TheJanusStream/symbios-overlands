//! Her two open cockpits: what is let into each - a floor, a seat, a stick
//! and a panel - the leather round its rim, its windscreen, and the cap that
//! hangs in the after one, where whoever flies her sits.

use std::f32::consts::FRAC_PI_2;

use bevy::math::{Quat, Vec3};

use super::super::super::craftwork::Coat;
use super::super::super::craftwork::Work;
use super::super::super::craftwork::air_loads::{
    flying_cap, panel, seat, steps, stick, windscreen,
};
use super::Fit;
use super::fuselage::{COCKPITS, RIM};

/// The cockpit floor's height (prototype frame).
fn floor(f: &Fit) -> f32 {
    let (y, _, h) = f.plan.pod_at(0.60);
    y - 0.60 * h
}

/// The station a cockpit's seat stands at, aft of its middle.
fn seat_z(cockpit: usize) -> f32 {
    let (aft, fore) = COCKPITS[cockpit];
    (aft + fore) / 2.0 - 0.035
}

/// Where one sits in the front cockpit.
pub(super) fn on_seat(f: &Fit) -> Vec3 {
    f.v(0.0, floor(f), seat_z(0)) + Vec3::Y * 0.080 * f.room
}

/// What is in them, drawn level.
pub(super) fn inside(w: &mut Work, f: &Fit) {
    let room = f.room;
    let c = &f.p.cabin;
    f.boards(w, &[0.250, 0.400, 0.600, 0.800, 0.950], floor(f));
    for (i, &(_, fore)) in COCKPITS.iter().enumerate() {
        let at = |z: f32| f.v(0.0, floor(f), z) - Vec3::Y * 0.004;
        w.put(&seat(c).scaled(0.94 * room), at(seat_z(i)), Quat::IDENTITY)
            .put(
                &stick(c, 0.150 * room),
                at(seat_z(i) + 0.115),
                Quat::IDENTITY,
            )
            .put(
                &panel(c, 0.185, 0.330).scaled(room),
                at(fore - 0.010),
                Quat::IDENTITY,
            );
    }
    // The cap hangs on the head rest of the after seat.
    let head = f.v(0.0, floor(f), seat_z(1)) + Vec3::new(0.0, 0.320, -0.106) * room;
    let cap = flying_cap(Coat::like(&f.c.leather), f.p.glint, f.p.metal);
    w.put(&cap.scaled(0.98 * room), head, Quat::from_rotation_x(-0.12));
}

/// The leather round their rims, on her skin as she stands.
pub(super) fn rims(w: &mut Work, f: &Fit) {
    let hide = Coat::like(&f.c.leather);
    let size = [0.022 * f.k, 0.020 * f.k];
    for (aft, fore) in COCKPITS {
        let [a, b] = [aft, fore].map(|z| super::stance::station(f.plan, z));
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

/// The two windscreens, drawn level.
pub(super) fn screens(w: &mut Work, f: &Fit) {
    for (_, fore) in COCKPITS {
        let z = fore + 0.022;
        let one = windscreen(f.p.metal, f.p.glint, [0.200, 0.078]).scaled(f.room);
        w.put(&one, f.v(0.0, f.plan.crown(z) - 0.004, z), Quat::IDENTITY);
    }
}
