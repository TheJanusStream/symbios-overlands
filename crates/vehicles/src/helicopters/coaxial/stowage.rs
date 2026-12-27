//! What she is out with: in her hold, on the boards along her skids, and, for
//! music, hung under her.

use std::f32::consts::{FRAC_PI_2, PI};

use bevy::math::{Quat, Vec3};

use super::super::super::craftwork::air_loads::{
    BLOOMS, GAY, bicycle, courier_box, flowers, loudspeaker, mirror_ball, ringed_world, seed_tray,
    snare, suitcase, teddy, telescope,
};
use super::super::super::craftwork::{Work, along, load, stock};
use super::super::sortie::Sortie;
use super::Fit;
use super::hold::{hold, on_seat};
use super::skids::{BOARD_Y, board_x};

/// How far a load is let into what it stands on (m).
const BEDDED: f32 = 0.004;

pub(super) fn stow(w: &mut Work, f: &Fit) {
    let (plan, k, room) = (f.plan, f.k, f.room);
    let board = |side: f32, z: f32| f.v(side * board_x(plan), BOARD_Y, z) - Vec3::Y * BEDDED;
    let turned = Quat::from_rotation_y;
    let out = |side: f32| turned(side * FRAC_PI_2);
    match f.out.sortie {
        Sortie::Stars => {
            w.put(
                &telescope(stock::LIME, f.p.dark, 0.340).scaled(room),
                hold(f, -0.055, -0.040),
                turned(-0.7),
            )
            .put(
                &ringed_world(stock::BRASS, 0.062).scaled(room),
                hold(f, 0.110, 0.060),
                turned(0.4),
            );
            // Charts in their tubes on either board, capped.
            for side in [1.0f32, -1.0] {
                for (i, (x, up)) in [(-0.034f32, 0.028f32), (0.034, 0.028), (0.0, 0.082)]
                    .into_iter()
                    .enumerate()
                {
                    let coat = [f.p.accent, stock::LIME, GAY[1]][i];
                    let at = board(side, 0.45) + Vec3::new(x, up, 0.0) * k;
                    let long = [0.400f32, 0.440, 0.360][i];
                    w.drum(
                        coat,
                        [0.032 * k, long * k],
                        at.to_array(),
                        along(Vec3::Z),
                        0.0,
                    );
                    for e in [-1.0f32, 1.0] {
                        w.drum(
                            f.p.dark,
                            [0.035 * k, 0.026 * k],
                            (at + Vec3::Z * e * long / 2.0 * k).to_array(),
                            along(Vec3::Z),
                            0.0,
                        );
                    }
                }
                w.block(
                    f.p.dark,
                    [0.144 * k, 0.070 * k, 0.016 * k],
                    (board(side, 0.45) + Vec3::Y * 0.032 * k).to_array(),
                );
            }
        }
        Sortie::Seedlings => {
            for side in [1.0f32, -1.0] {
                for z in [0.300f32, 0.590] {
                    let tray = seed_tray(stock::CORK, f.p.glint, [0.250, 0.130]);
                    w.put(&tray.scaled(k), board(side, z), out(side));
                }
            }
            w.put(
                &load::lemon_tree(0.310, stock::CORK).scaled(room),
                hold(f, -0.080, 0.020),
                turned(0.3),
            )
            .put(
                &load::herbs(0.150).scaled(1.2 * room),
                hold(f, 0.090, 0.060),
                turned(0.0),
            )
            .put(
                &flowers(f.p.metal, BLOOMS[2], 0.100).scaled(1.2 * room),
                on_seat(f, -1.0) - Vec3::Y * BEDDED,
                turned(0.0),
            );
        }
        Sortie::Courier => {
            for (side, boxes) in [
                (1.0f32, [(0.260f32, 0usize), (0.435, 2), (0.610, 3)]),
                (-1.0, [(0.260, 3), (0.435, 0), (0.610, 1)]),
            ] {
                for (z, paint) in boxes {
                    w.put(
                        &courier_box(GAY[paint], f.p.dark, 0.138).scaled(k),
                        board(side, z),
                        turned(0.05 * paint as f32),
                    );
                }
            }
            for (x, z, up, paint, s) in [
                (-0.080f32, -0.070f32, 0.0f32, 2usize, 0.150f32),
                (0.085, -0.060, 0.0, 0, 0.150),
                (0.000, 0.085, 0.0, 1, 0.140),
                (-0.075, -0.070, 0.139, 3, 0.120),
            ] {
                w.put(
                    &courier_box(GAY[paint], f.p.dark, s).scaled(room),
                    hold(f, x, z) + Vec3::Y * up * room,
                    turned(0.2 * paint as f32 - 0.3),
                );
            }
        }
        Sortie::Music => {
            for side in [1.0f32, -1.0] {
                for (z, high) in [(0.265f32, 0.160f32), (0.420, 0.160), (0.580, 0.160)] {
                    w.put(
                        &loudspeaker(f.p.dark, f.p.accent, high * k).scaled(1.0),
                        board(side, z),
                        out(side),
                    );
                }
            }
            w.put(
                &mirror_ball(f.p.metal.shade(1.5), stock::LIME, 0.072, 0.012).scaled(k),
                f.v(0.0, plan.sill(1.02) + 0.006, 1.020),
                Quat::IDENTITY,
            )
            .put(
                &snare(GAY[2], 0.082).scaled(room),
                hold(f, -0.060, 0.050),
                Quat::IDENTITY,
            )
            .put(
                &snare(GAY[1], 0.062).scaled(room),
                hold(f, 0.110, 0.070),
                Quat::IDENTITY,
            )
            .put(
                &loudspeaker(f.p.dark, GAY[0], 0.230).scaled(room),
                hold(f, 0.030, -0.130),
                Quat::IDENTITY,
            );
        }
        // Home for the week's end: her bicycle, a cat, and somebody's bear at
        // the second stick.
        _ => {
            w.put(
                &bicycle(f.p.accent, f.p.dark, f.p.metal, 0.500).scaled(k),
                board(-1.0, 0.440),
                Quat::IDENTITY,
            )
            .put(
                &suitcase(GAY[1], stock::CORK, stock::BRASS).scaled(0.95 * k),
                board(1.0, 0.300),
                out(1.0),
            )
            .put(
                &flowers(f.p.metal, BLOOMS[1], 0.090).scaled(1.3 * k),
                board(1.0, 0.540),
                turned(0.0),
            )
            .put(
                &teddy(stock::SHADE).scaled(1.50 * room),
                on_seat(f, -1.0) - Vec3::Y * BEDDED,
                Quat::IDENTITY,
            );
            w.block(
                GAY[0],
                [0.150 * room, 0.050 * room, 0.150 * room],
                (hold(f, -0.075, 0.050) + Vec3::Y * 0.025 * room).to_array(),
            )
            .put(
                &load::cat().scaled(1.4 * room),
                hold(f, -0.075, 0.050) + Vec3::Y * 0.048 * room,
                turned(PI * 0.7),
            );
        }
    }
}
