//! The lamp a craft hangs out: one shape for each mood group, all round a
//! lit middle of the same size.

use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, PI, TAU};

use bevy::math::{Quat, Vec3};

use crate::seeded_defaults::avatar::mood::Mood;

use super::{Coat, UPRIGHT, Work, along, fp4};

/// How wide and how high the lit middle of every lamp is (m).
pub(crate) const FLAME: [f32; 2] = [0.036, 0.052];

/// The housing of `mood`'s lamp about its lit middle at the origin, its foot
/// 0.045 under it, in what the craft has for `iron`, for `brass` and for the
/// `paper` of a shade.
pub(crate) fn housing(mood: Mood, [iron, brass, paper]: [Coat; 3]) -> Work {
    let mut w = Work::new();
    let quarter = fp4(Quat::from_rotation_y(FRAC_PI_4));
    let down = fp4(Quat::from_rotation_x(PI));
    // A foot under the glass, whatever stands on it.
    let foot = |w: &mut Work, coat: Coat, r: f32| {
        w.drum(coat, [r, 0.024], [0.0, -0.034, 0.0], UPRIGHT, 0.0);
    };
    // Four stiles round the glass.
    let cage = |w: &mut Work, coat: Coat, r: f32, n: usize| {
        for i in 0..n {
            let a = TAU * (i as f32 + 0.5) / n as f32;
            w.block(coat, [0.005, 0.066, 0.005], [r * a.cos(), 0.0, r * a.sin()]);
        }
    };
    match mood {
        // A tube between two rings.
        Mood::Neon => {
            foot(&mut w, brass, 0.018);
            for y in [-0.022, 0.022] {
                w.drum(iron, [0.034, 0.008], [0.0, y, 0.0], UPRIGHT, 0.0);
            }
            w.drum(iron, [0.018, 0.024], [0.0, 0.034, 0.0], UPRIGHT, 0.5);
        }
        // A bulkhead lamp: a guard of two hoops over a round glass.
        Mood::Steam => {
            foot(&mut w, brass, 0.034);
            for turn in [0.0, FRAC_PI_2] {
                let arch: Vec<Vec3> = (0..=6)
                    .map(|i| {
                        let a = PI * i as f32 / 6.0;
                        Quat::from_rotation_y(turn)
                            * Vec3::new(0.030 * a.cos(), -0.026 + 0.066 * a.sin(), 0.0)
                    })
                    .collect();
                for p in arch.windows(2) {
                    w.bar(brass, p[0].to_array(), p[1].to_array(), 0.005);
                }
            }
        }
        // A square lantern under a steep cap.
        Mood::Martial | Mood::Historic => {
            foot(&mut w, iron, 0.032);
            cage(&mut w, iron, 0.031, 4);
            w.stump(iron, [0.064, 0.044, 0.064], [0.0, 0.052, 0.0], quarter, 0.9);
        }
        // A fluted column's cap and a crown over the glass.
        Mood::Regal => {
            foot(&mut w, brass, 0.030);
            cage(&mut w, brass, 0.027, 6);
            w.drum(brass, [0.036, 0.012], [0.0, 0.036, 0.0], UPRIGHT, 0.0)
                .drum(brass, [0.030, 0.030], [0.0, 0.052, 0.0], UPRIGHT, 0.7)
                .drum(brass, [0.009, 0.018], [0.0, 0.072, 0.0], UPRIGHT, 0.5);
        }
        // A storm lamp with its bail.
        Mood::Grubby | Mood::Working | Mood::Agrarian => {
            foot(&mut w, iron, 0.038);
            w.drum(iron, [0.026, 0.024], [0.0, 0.036, 0.0], UPRIGHT, 0.5);
            for e in [-1.0f32, 1.0] {
                w.block(iron, [0.006, 0.084, 0.010], [e * 0.034, 0.008, 0.0]);
            }
            w.block(iron, [0.074, 0.006, 0.010], [0.0, 0.050, 0.0]);
        }
        // A round shade like a parasol.
        Mood::Coastal => {
            foot(&mut w, brass, 0.022);
            w.drum(brass, [0.012, 0.026], [0.0, 0.033, 0.0], UPRIGHT, 0.0)
                .drum(paper, [0.056, 0.030], [0.0, 0.050, 0.0], UPRIGHT, 0.72);
        }
        // A horn lantern: a cone that narrows up between three stiles.
        Mood::NorseFey => {
            foot(&mut w, iron, 0.034);
            cage(&mut w, iron, 0.028, 3);
            w.drum(brass, [0.036, 0.052], [0.0, 0.052, 0.0], UPRIGHT, 0.88);
        }
        // Paper round the flame, ribbed, between two lids.
        Mood::Sepulchral => {
            foot(&mut w, iron, 0.022);
            for y in [-0.016, 0.0, 0.016] {
                w.drum(iron, [0.0205, 0.003], [0.0, y, 0.0], UPRIGHT, 0.0);
            }
            w.drum(iron, [0.024, 0.012], [0.0, 0.030, 0.0], UPRIGHT, 0.0)
                .drum(iron, [0.005, 0.030], [0.0, 0.048, 0.0], UPRIGHT, 0.0);
        }
        // A stern lantern: six panes swelling to the shoulder, a dome, a ball.
        Mood::Buccaneer => {
            foot(&mut w, brass, 0.033);
            cage(&mut w, brass, 0.028, 6);
            w.drum(brass, [0.040, 0.014], [0.0, 0.034, 0.0], down, 0.2)
                .drum(brass, [0.036, 0.028], [0.0, 0.053, 0.0], UPRIGHT, 0.6)
                .drum(
                    brass,
                    [0.010, 0.020],
                    [0.0, 0.074, 0.0],
                    along(Vec3::Y),
                    0.4,
                );
        }
    }
    w
}
