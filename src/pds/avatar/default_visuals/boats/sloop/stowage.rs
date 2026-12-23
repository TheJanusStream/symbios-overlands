//! What a sloop has aboard: the goods of her errand, and where each is
//! stowed. The after deck and the fore deck are what the chase camera sees
//! into from behind, so the two pieces that tell the errand stand there; a
//! canoe stern has no quarters to stand them on, and hers go on the benches.

use std::f32::consts::FRAC_PI_2;

use bevy::math::{Quat, Vec3};

use crate::seeded_defaults::avatar::errand::Errand;

use super::super::super::craftwork::{Work, load, ropework, stock};
use super::Fit;
use super::cockpit::Well;
use super::hull::on_deck;
use super::rig::Rig;

/// The station of what stands on the after deck, over the overall length.
const QUARTER: f32 = -0.437;

/// How far what is stowed is let into what it stands on (m).
const BEDDED: f32 = 0.004;

pub(super) fn stow(w: &mut Work, f: &Fit, well: &Well) {
    let (hull, k, loa) = (f.hull, f.k, f.hull.loa);
    let kit = load::Kit {
        wood: f.p.goods,
        pale: f.p.pale,
        dark: stock::SHADE,
        cloth: stock::LIME,
    };
    let mut put = |what: Work, at: Vec3, turn: f32| {
        w.put(
            &what.scaled(k),
            at - Vec3::Y * BEDDED * k,
            Quat::from_rotation_y(turn),
        );
    };
    let z = QUARTER * loa;
    let wide = hull.half_beam_at(z) > 0.25 * k;
    let quarter = |x: f32| {
        if wide {
            on_deck(hull, x * k, z)
        } else {
            well.bench(x.signum(), -0.365)
        }
    };
    let bench = |side: f32, zf: f32| well.bench(side, zf);
    let fore = |x: f32, zf: f32| on_deck(hull, x * k, zf * loa);
    match f.kit.errand {
        Errand::Fishing => {
            put(load::fish(), quarter(0.19), 0.4);
            put(load::pot(&kit), quarter(-0.17), 0.2);
            put(load::net(), fore(-0.12, 0.275), 0.5);
            // Swags of net and floats along the rail by the cockpit.
            let rail: Vec<Vec3> = (0..4)
                .map(|i| {
                    let z = (-0.40 + 0.085 * i as f32) * loa;
                    let half = hull.half_beam_at(z) + 0.020 * k;
                    Vec3::new(half, hull.sheer_z(z) + 0.010 * k, z)
                })
                .collect();
            let swags = ropework::floats(&rail, 0.075 * k, k);
            w.put(&swags, Vec3::ZERO, Quat::IDENTITY);
        }
        Errand::Market => {
            put(load::crate_of_fruit(&kit), quarter(0.17), 1.4);
            put(load::goose(), quarter(-0.19), -2.4);
            put(load::crate_of_fruit(&kit), bench(1.0, -0.26), FRAC_PI_2);
            put(load::barrel(&kit), fore(0.13, 0.345), 0.0);
        }
        Errand::Travelling => {
            put(load::chest(&kit), quarter(0.17), 1.35);
            put(load::hand_lamp(f.p.glass), quarter(-0.17), 0.3);
            put(load::blanket(&kit), bench(1.0, -0.21), FRAC_PI_2);
            put(load::cat(), f.house.roof(-0.13 * k, 0.34), 0.0);
        }
        Errand::Washing => {
            put(load::linen(), quarter(0.17), 0.0);
            // From the aftermost shroud to the topping lift, over the boom.
            let foot = Rig::shrouds(hull, -1.0)[2];
            let top = f.rig.shroud_head(-1.0, k);
            let from = foot.lerp(top, 0.50 * k / (top.y - foot.y));
            let [end, head] = f.rig.lift(k);
            let line = load::washing(from, end.lerp(head, 0.17), -1.0, k);
            w.put(&line, Vec3::ZERO, Quat::IDENTITY);
        }
        Errand::Garden => {
            put(load::lemon_tree(0.40, stock::SHADE), quarter(0.17), 0.0);
            put(load::herbs(0.10), quarter(-0.18), 0.0);
            put(load::herbs(0.08), bench(1.0, -0.18), 1.0);
            put(load::herbs(0.12), bench(1.0, -0.245), 2.0);
            put(load::herbs(0.09), fore(0.13, 0.345), 0.6);
        }
    }
}
