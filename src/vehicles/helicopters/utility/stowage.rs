//! What she is out with: on the boards along her skids, where the chase
//! camera looks down on it, on her back seat, and slung under her.

use std::f32::consts::{FRAC_PI_2, PI};

use bevy::math::{Quat, Vec3};

use super::super::super::craftwork::air_loads::{
    BLOOMS, GAY, bale, bucket, camera_ball, case, film_camera, film_can, flowers, hoist, litter,
    sheep, shown, slate, surfboard, tea, teddy,
};
use super::super::super::craftwork::{Coat, Work, along, load, stock};
use super::super::sortie::Sortie;
use super::Fit;
use super::cabin::{back_seat, front_seat};
use super::skids::{BOARD_Y, board_x};

/// How far a load is let into what it stands on (m).
const BEDDED: f32 = 0.004;

/// What a fire engine's bottles are painted: not red, for half the machines
/// that fly them are blue and white.
const FIRE: Coat = GAY[0];

pub(super) fn stow(w: &mut Work, f: &Fit) {
    let (plan, k) = (f.plan, f.k);
    let c = &f.p.cabin;
    let board = |side: f32, z: f32| f.v(side * board_x(plan), BOARD_Y, z) - Vec3::Y * BEDDED;
    let turned = Quat::from_rotation_y;
    let under = |z: f32| f.v(0.0, plan.sill(z), z);
    let coats = [f.p.metal, f.p.dark, f.p.glint];
    match f.out.sortie {
        Sortie::Rescue => {
            w.put(&litter(c).scaled(k), board(1.0, 0.09), turned(0.0));
            let at = [f.z(0.15), 0.98];
            w.put(
                &hoist([f.p.metal, f.p.dark], 0.200, 0.150).scaled(k),
                f.shell.at(at, -1.0, 0.0) + Vec3::Y * 0.006,
                turned(PI),
            )
            .put(
                &case(stock::LIME, stock::CORK, f.p.dark).scaled(k),
                board(-1.0, 0.18),
                turned(FRAC_PI_2),
            )
            .put(
                &case(stock::CORK, stock::LIME, f.p.dark).scaled(1.1 * f.room),
                back_seat(f, 0.10) - Vec3::Y * BEDDED,
                turned(0.1),
            );
        }
        Sortie::Fire => {
            let hook = under(0.10) + Vec3::Y * 0.012;
            w.put(
                &bucket(f.p.dark, 0.050, 0.094).scaled(k),
                hook,
                Quat::IDENTITY,
            );
            for side in [1.0f32, -1.0] {
                // Two bottles a side, strapped down, their valves aft.
                for i in 0..2 {
                    let at =
                        board(side, 0.09) + Vec3::new((i as f32 - 0.5) * 0.074 * k, 0.034 * k, 0.0);
                    let ends = |z: f32| (at + Vec3::Z * z * k).to_array();
                    w.drum(FIRE, [0.035 * k, 0.300 * k], ends(0.0), along(Vec3::Z), 0.0)
                        .drum(
                            FIRE,
                            [0.035 * k, 0.034 * k],
                            ends(0.166),
                            along(Vec3::Z),
                            0.45,
                        )
                        .drum(
                            FIRE,
                            [0.035 * k, 0.034 * k],
                            ends(-0.166),
                            along(Vec3::NEG_Z),
                            0.45,
                        )
                        .drum(
                            f.p.metal,
                            [0.011 * k, 0.040 * k],
                            ends(-0.196),
                            along(Vec3::Z),
                            0.0,
                        );
                }
                for z in [-0.090f32, 0.090] {
                    let at = board(side, 0.09) + Vec3::new(0.0, 0.036, z) * k;
                    w.block(f.p.dark, [0.156 * k, 0.076 * k, 0.016 * k], at.to_array());
                }
            }
        }
        Sortie::Vet => {
            w.put(
                &sheep(stock::SHADE).scaled(1.25 * f.room),
                back_seat(f, 0.095) - Vec3::Y * BEDDED,
                turned(0.75),
            )
            .put(
                &case(f.p.cabin.hide, stock::LIME, f.p.dark).scaled(f.room),
                back_seat(f, -0.10) - Vec3::Y * BEDDED,
                turned(-0.2),
            );
            for (side, z) in [(1.0f32, -0.02f32), (1.0, 0.20), (-1.0, 0.16)] {
                w.put(&bale(f.p.dark).scaled(k), board(side, z), turned(FRAC_PI_2));
            }
        }
        Sortie::Film => {
            w.put(
                &camera_ball([f.p.metal, f.p.accent, stock::SHADE], 0.076).scaled(k),
                under(0.93) + Vec3::Y * 0.010,
                Quat::IDENTITY,
            )
            .put(
                &film_camera(coats, 0.150).scaled(f.room),
                back_seat(f, 0.105) - Vec3::Y * BEDDED,
                turned(FRAC_PI_2 * 0.92),
            );
            // Cans of film to port, and the slate to starboard.
            for (at, up, turn) in [
                (-0.06f32, 0.0f32, 0.0f32),
                (-0.05, 0.026, 0.4),
                (0.12, 0.0, 0.9),
            ] {
                let place = board(1.0, at) + Vec3::Y * up * k;
                let coat = if up > 0.0 { stock::BRASS } else { stock::LIME };
                w.put(
                    &film_can(coat, f.p.dark, 0.068).scaled(k),
                    place,
                    turned(turn),
                );
            }
            let lean = shown(Vec3::new(-1.0, 0.30, 0.0));
            let shut = slate(f.p.dark).scaled(1.7 * k);
            w.put(&shut, board(-1.0, 0.10) + Vec3::Y * 0.002, lean);
        }
        // Nothing today: a friend in the other seat, a board, tea and flowers.
        _ => {
            w.put(
                &teddy(stock::SHADE).scaled(1.55 * f.room),
                front_seat(f, -1.0) - Vec3::new(0.0, BEDDED, 0.030 * f.room),
                Quat::IDENTITY,
            )
            .put(
                &tea(stock::LIME, f.p.metal).scaled(1.45 * k),
                board(1.0, 0.02),
                turned(0.3),
            )
            .put(
                &flowers(f.p.metal, BLOOMS[0], 0.085).scaled(1.38 * k),
                board(1.0, 0.22) - Vec3::X * 0.020 * k,
                turned(0.0),
            );
            w.put(
                &surfboard(f.p.accent, f.p.dark, 0.88).scaled(k),
                board(-1.0, 0.09),
                turned(PI),
            );
            let kit = load::Kit {
                wood: f.p.dark,
                pale: f.p.metal,
                dark: f.p.dark,
                cloth: stock::LIME,
            };
            w.put(
                &load::blanket(&kit).scaled(1.2 * f.room),
                back_seat(f, 0.0) - Vec3::Y * BEDDED,
                turned(0.0),
            );
        }
    }
}
