//! What she is out with: on the middle of her upper wing, which is the first
//! thing anybody behind her sees, in her front cockpit, between her struts
//! and behind her tail.

use std::f32::consts::PI;

use bevy::math::{Quat, Vec3};

use crate::pds::generator::Generator;

use super::super::super::craftwork::air_loads::{
    BLOOMS, GAY, bunting, flowers, hamper, open_parasol, sack, suitcase, teddy,
};
use super::super::super::craftwork::boat_loads::{self, RAVEN};
use super::super::super::craftwork::plane_loads::{cushion, hopper, tins, top_hat, wing_walker};
use super::super::super::craftwork::{Coat, UPRIGHT, Work, flag, fp4, load, ropework, stock};
use super::super::fit::HIDE;
use super::super::flight::Flight;
use super::super::trim;
use super::cockpits::{head_rest, on_seat};
use super::fittings::Foils;
use super::{CHORD, Fit, tail, wings};

/// How far a load is let into what it stands on (m).
const BEDDED: f32 = 0.004;

const WHITE: Coat = Coat::new([0.88, 0.86, 0.82], 0.85);

/// Where the middle of her upper wing's top is, `x` across and `z` ahead of
/// its mid-chord (prototype lengths).
fn on_wing(f: &Fit, foils: &Foils, x: f32, z: f32) -> Vec3 {
    foils.upper.at([x * f.k, z / (CHORD / 2.0)], 1.0, -BEDDED)
}

/// The same on the lower one.
fn on_lower(f: &Fit, foils: &Foils, x: f32, z: f32) -> Vec3 {
    foils.lower.at([x * f.k, z / (CHORD / 2.0)], 1.0, -BEDDED)
}

/// The point behind her tail anything is tied to.
fn stern(f: &Fit) -> Vec3 {
    let (_, z) = tail::fin_top(f.plan);
    f.v(0.0, f.plan.crown(-1.36) + 0.014, z - 0.06)
}

/// What flies in the wind: each a part of its own, that swings.
pub(super) fn flies(kids: &mut Vec<Generator>, f: &Fit, foils: &Foils) {
    let k = f.k;
    let scarf = |coat: Coat, long: f32| flag::streaming(coat, [long, 0.060], 0.85, 6).scaled(k);
    let gay = f.p.accent.clear_of(f.p.body, GAY[2]);
    match f.out.flight {
        Flight::Stunt => {
            let neck = walker(f, foils) + Vec3::new(0.0, 0.186, -0.040) * WALKER * k;
            kids.extend(boat_loads::flying(&scarf(GAY[2], 0.52), neck));
        }
        Flight::Wedding => {
            let veil = flag::streaming(WHITE, [0.420, 0.150], 1.25, 5).scaled(k);
            // She sits aft, or it would blow through his hat.
            let head = on_seat(f, 1) + Vec3::new(0.0, 0.262, -0.060) * f.room;
            kids.extend(boat_loads::flying(&veil, head));
            let cans = tins(stock::LIME.shade(0.80), [GAY[2], GAY[0], GAY[3]], 5);
            kids.extend(boat_loads::flying(&cans.scaled(1.15 * k), stern(f)));
        }
        Flight::Festival => {
            for (i, side) in [1.0f32, -1.0].into_iter().enumerate() {
                let [_, _, _, top] = wings::post_ends(f.plan, side).map(Vec3::from);
                let coat = [GAY[2], GAY[1]][i];
                let fish = boat_loads::carp(coat, 0.62).scaled(k);
                // From a cord's length under the wing's after spar.
                kids.extend(boat_loads::flying(&fish, top - Vec3::Y * 0.030 * k));
            }
        }
        _ => {}
    }
    // Her pilot's own scarf, but where nobody sits or a bride does, and where
    // two carps fly already.
    if matches!(f.out.flight, Flight::Stunt | Flight::Kept) {
        let neck = head_rest(f) + Vec3::new(0.0, 0.022, -0.034) * f.room;
        let own = flag::streaming(gay, [0.56, 0.095], 0.85, 6).scaled(k);
        kids.extend(boat_loads::flying(&own, neck));
    }
}

/// How large the bear is, and where he stands.
const WALKER: f32 = 1.55;

fn walker(f: &Fit, foils: &Foils) -> Vec3 {
    on_wing(f, foils, 0.0, -0.020)
}

pub(super) fn stow(w: &mut Work, f: &Fit, foils: &Foils) {
    let (k, room) = (f.k, f.room);
    let turned = Quat::from_rotation_y;
    let on = |x: f32, z: f32| on_wing(f, foils, x, z);
    let seat = |i: usize| on_seat(f, i) - Vec3::Y * BEDDED;
    let boost = |w: &mut Work, i: usize| {
        w.block(
            stock::CORK,
            [0.110 * room, 0.056 * room, 0.110 * room],
            (seat(i) + Vec3::Y * 0.026 * room).to_array(),
        );
    };
    match f.out.flight {
        Flight::Stunt => {
            // He faces whoever comes behind, and is strapped to a post.
            let foot = walker(f, foils);
            w.put(
                &wing_walker(f.p.dark, f.p.glint, GAY[2]).scaled(WALKER * k),
                foot,
                turned(PI - 0.35),
            );
            let post = foot + Vec3::new(0.0, 0.0, 0.092) * k;
            let belt = foot + Vec3::new(0.0, 0.235, 0.060) * k;
            for e in [-1.0f32, 1.0] {
                let low = on(e * 0.150, 0.150);
                w.rod(
                    f.p.metal,
                    low.to_array(),
                    (post + Vec3::Y * 0.236 * k).to_array(),
                    0.007 * k,
                    0.0,
                );
            }
            w.rod(
                f.p.metal,
                on(0.0, 0.092).to_array(),
                (post + Vec3::Y * 0.250 * k).to_array(),
                0.009 * k,
                0.0,
            )
            .rod(
                f.p.metal,
                (post + Vec3::Y * 0.236 * k).to_array(),
                belt.to_array(),
                0.009 * k,
                0.0,
            );
            // Flags from her upper tips to her fin.
            let (top, z) = tail::fin_top(f.plan);
            let fin = f.v(0.0, top - 0.020, z);
            let coats = [GAY[2], stock::LIME, GAY[0]];
            for side in [1.0f32, -1.0] {
                let from = foils.upper.at([side * 0.98 * k, -0.90], 1.0, 0.0);
                let path = ropework::slack(from, fin, 0.10 * k, 9);
                w.put(
                    &bunting(&coats, &path, 0.082 * k),
                    Vec3::ZERO,
                    Quat::IDENTITY,
                );
            }
        }
        Flight::Sowing => {
            w.put(
                &hopper(
                    f.p.second.clear_of(f.p.body, stock::LIME),
                    f.p.metal,
                    BLOOMS[0].shade(0.72),
                )
                .scaled(1.05 * room),
                seat(0) + Vec3::Y * 0.090 * room,
                Quat::IDENTITY,
            )
            .block(
                f.p.dark,
                [0.080 * room, 0.100 * room, 0.080 * room],
                (seat(0) + Vec3::Y * 0.046 * room).to_array(),
            )
            .put(
                &boat_loads::scarecrow([GAY[2], Coat::new([0.72, 0.56, 0.24], 0.95), HIDE])
                    .scaled(1.02 * room),
                seat(1) - Vec3::Y * 0.050 * room,
                turned(0.0),
            );
            // Two ravens, who are not afraid of him at all.
            for (x, z, turn, spread) in [
                (-0.260f32, -0.080f32, 2.7f32, false),
                (0.180, 0.0, -2.3, false),
            ] {
                w.put(
                    &boat_loads::bird(RAVEN, spread).scaled(1.05 * k),
                    on(x, z),
                    turned(turn),
                );
            }
            // A boom behind either lower wing, with what it sows through.
            for side in [1.0f32, -1.0] {
                let p = |x: f32| {
                    foils.lower.at([side * x * k, -0.97], -1.0, 0.0)
                        + Vec3::new(0.0, -0.030, -0.060) * k
                };
                w.rod(
                    f.p.metal,
                    p(0.30).to_array(),
                    p(1.62).to_array(),
                    0.012 * k,
                    0.0,
                );
                for x in [0.46f32, 1.04, 1.54] {
                    let root = foils.lower.at([side * x * k, -0.60], -1.0, -0.006);
                    w.rod(f.p.metal, root.to_array(), p(x).to_array(), 0.006 * k, 0.0);
                }
                for i in 0..7 {
                    let at = p(0.36 + 0.20 * i as f32);
                    w.block(
                        GAY[0],
                        [0.026 * k, 0.040 * k, 0.026 * k],
                        (at - Vec3::Y * 0.022 * k).to_array(),
                    );
                }
                for (x, i) in [(0.42f32, 0usize), (0.60, 1)] {
                    w.put(
                        &sack([stock::CORK, stock::HEMP][i], GAY[3]).scaled(1.15 * k),
                        on_lower(f, foils, side * x, -0.030),
                        turned(i as f32),
                    );
                }
            }
        }
        Flight::Wedding => {
            for i in [0usize, 1] {
                boost(w, i);
                w.put(
                    &teddy(stock::SHADE).scaled(1.75 * room),
                    seat(i) + Vec3::Y * 0.050 * room,
                    Quat::IDENTITY,
                );
            }
            let head = |i: usize| seat(i) + Vec3::Y * 0.262 * room;
            w.put(
                &top_hat(stock::SHADE, WHITE).scaled(0.95 * room),
                head(0) + Vec3::Y * 0.016 * room,
                Quat::from_rotation_z(0.14),
            );
            for i in 0..7 {
                let a = PI * 2.0 * i as f32 / 7.0;
                let at = head(1) + Vec3::new(a.sin(), 0.25, a.cos()) * 0.046 * room;
                w.drum(
                    [BLOOMS[3], BLOOMS[1]][i % 2],
                    [0.018 * room, 0.018 * room],
                    at.to_array(),
                    UPRIGHT,
                    0.3,
                );
            }
            // Garlands from her struts to the middle, and a bow on it all.
            let middle = foils.upper.at([0.0, -0.95], 1.0, 0.0);
            for side in [1.0f32, -1.0] {
                let far = foils.upper.at([side * 1.02 * k, -0.95], 1.0, 0.0);
                w.put(
                    &boat_loads::garland(middle, far, 0.150 * k, 9, 1.35 * k),
                    Vec3::ZERO,
                    Quat::IDENTITY,
                );
            }
            w.put(
                &trim::bow(WHITE, BLOOMS[1]).scaled(k),
                on(0.0, 0.010) - Vec3::Y * 0.010 * k,
                Quat::IDENTITY,
            );
        }
        Flight::Festival => {
            boost(w, 0);
            w.put(
                &teddy(stock::SHADE).scaled(1.75 * room),
                seat(0) + Vec3::Y * 0.050 * room,
                Quat::IDENTITY,
            );
            // Paper lanterns along her after edge, unlit by day.
            let lanterns = [GAY[2], stock::LIME, GAY[0]].map(|coat| {
                let mut one = Work::new();
                one.rod(f.p.dark, [0.0, 0.088, 0.0], [0.0, 0.040, 0.0], 0.004, 0.0)
                    .drum(coat, [0.052, 0.040], [0.0; 3], UPRIGHT, 0.0);
                for (e, turn) in [(1.0f32, 0.0f32), (-1.0, PI)] {
                    let over = fp4(Quat::from_rotation_x(turn));
                    one.drum(coat, [0.052, 0.026], [0.0, e * 0.032, 0.0], over, 0.36)
                        .drum(
                            f.p.dark,
                            [0.026, 0.014],
                            [0.0, e * 0.048, 0.0],
                            UPRIGHT,
                            0.0,
                        );
                }
                one.scaled(k)
            });
            for side in [1.0f32, -1.0] {
                for (one, x) in lanterns.iter().zip([0.20f32, 0.52, 0.84]) {
                    let edge = foils.upper.at([side * x * k, -0.94], 1.0, -0.004);
                    w.put(one, edge - Vec3::Y * 0.088 * k, Quat::IDENTITY);
                }
            }
            w.put(
                &open_parasol([GAY[2], stock::LIME], stock::CORK, 0.270, 0.330).scaled(k),
                on(0.0, -0.020),
                Quat::from_rotation_x(0.16) * Quat::from_rotation_z(0.10),
            )
            .put(
                &load::cat().scaled(1.30 * k),
                on(0.040, -0.060),
                turned(2.4),
            );
        }
        _ => {
            boost(w, 0);
            w.put(
                &teddy(stock::SHADE).scaled(1.75 * room),
                seat(0) + Vec3::Y * 0.050 * room,
                Quat::IDENTITY,
            )
            .put(
                &cushion(f.p.accent, stock::BRASS, [0.230, 0.200]).scaled(k),
                on(0.0, 0.0),
                turned(0.12),
            )
            .put(
                &load::cat().scaled(1.55 * k),
                on(0.0, 0.0) + Vec3::Y * 0.034 * k,
                turned(2.5),
            )
            .put(
                &hamper(GAY[2]).scaled(1.25 * k),
                on(-0.330, 0.0),
                turned(0.30),
            )
            .put(
                &flowers(f.p.metal, BLOOMS[1], 0.110).scaled(1.45 * k),
                on(0.300, -0.010),
                turned(0.0),
            );
            // Two cases strapped to her decking.
            let z = -0.110;
            let at = f.v(0.0, f.plan.crown(z) - 0.014, z);
            w.put(
                &suitcase(HIDE, f.p.dark, stock::BRASS).scaled(1.05 * k),
                at,
                Quat::from_rotation_x(-0.06) * turned(PI / 2.0),
            )
            .put(
                &suitcase(GAY[3], stock::CORK, stock::BRASS).scaled(0.88 * k),
                at + Vec3::Y * 0.068 * k,
                Quat::from_rotation_x(-0.06) * turned(PI / 2.0 - 0.12),
            );
        }
    }
}
