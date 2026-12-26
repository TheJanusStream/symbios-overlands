//! What a runabout has aboard for her errand.
//!
//! Every variant says where she can stow things ([`Berths`]): a flat place
//! aft under the chase camera, two seats or corners, a place for the dog, and
//! a bed for what is long. The goods are the same on all three.

use bevy::math::{Quat, Vec3};

use super::super::super::craftwork::load::{self, Kit};
use super::super::super::craftwork::machine_loads::{self as goods, BLUE, RED, STRAP, TAN, YELLOW};
use super::super::super::craftwork::{Coat, Work, stock};
use super::Fit;
use super::errand::Errand;
use super::trim::lying;

/// How far what is stowed is let into what it lies on (m).
const BEDDED: f32 = 0.006;

const SAND: Coat = Coat::new([0.72, 0.60, 0.40], 0.92);
const TEAL: Coat = Coat::new([0.05, 0.34, 0.36], 0.55);

/// Where she takes a load, each the top of what it stands on.
pub(super) struct Berths {
    /// The flat place aft, to either side of its middle.
    pub(super) pad: [Vec3; 2],
    /// Two places in the cockpit.
    pub(super) seats: [Vec3; 2],
    /// Where the dog rides, or the gull if no board is aboard.
    pub(super) mate: Vec3,
    /// What a long thing lies on: its after rest and its forward one.
    pub(super) long: [Vec3; 2],
}

pub(super) fn stow(w: &mut Work, f: &Fit, b: &Berths) {
    let (k, p) = (f.k, f.p);
    let mut put = |what: Work, at: Vec3, turn: f32| {
        let at = at - Vec3::Y * BEDDED * k;
        w.put(&what.scaled(k), at, Quat::from_rotation_y(turn));
    };
    let kit = Kit {
        wood: p.wood,
        pale: SAND,
        dark: STRAP,
        cloth: p.canvas,
    };
    let [port, star] = b.pad;
    let [near, far] = b.seats;
    match f.kit.errand {
        Errand::WellKept => {
            put(
                goods::cushion([p.hide, p.cream], [0.150, 0.056, 0.150]),
                port,
                0.35,
            );
            put(
                goods::cushion([p.cream, p.hide], [0.150, 0.056, 0.150]),
                port + Vec3::new(0.030, 0.050, 0.020) * k,
                -0.25,
            );
            put(goods::wash_pail(p.bright, SAND), star, 0.4);
            put(load::blanket(&kit), near, 0.1);
            put(goods::ball_of_waste(stock::LIME), far, 0.5);
        }
        Errand::Picnic => {
            put(goods::hamper(), port, 0.20);
            put(goods::gramophone(p.wood, stock::BRASS), star, 0.35);
            put(goods::dog([SAND, TAN, RED], stock::BRASS), b.mate, -0.15);
            put(load::blanket(&kit), near, 0.0);
        }
        Errand::Skis => {
            put(goods::tow_line(RED), port, 0.5);
            put(
                goods::cushion([p.cream, p.hide], [0.150, 0.056, 0.150]),
                near,
                0.3,
            );
            put(goods::beach_ball([BLUE, stock::LIME], 0.075), far, 0.0);
        }
        Errand::Dive => {
            put(goods::helmet(stock::BRASS, stock::SHADE), port, 0.25);
            put(goods::flippers(TEAL), star, 2.6);
            put(goods::air_bottle(YELLOW, p.bright), near, 0.0);
        }
        Errand::Surf => {
            put(
                goods::cushion([p.hide, p.cream], [0.150, 0.056, 0.150]),
                port,
                0.3,
            );
            put(load::blanket(&kit), near, 0.0);
            put(goods::beach_ball([RED, stock::LIME], 0.075), far, 0.6);
        }
        Errand::Ice => {
            put(goods::ice_box([RED, stock::LIME]), port, 0.15);
            put(goods::melon(), star, 0.7);
            put(goods::gull(), b.mate, -0.4);
        }
    }
    let [a, z] = b.long;
    let way = (z - a).normalize_or(Vec3::Z);
    let turn = lying(way);
    // It lies on both rests and stands out past them alike.
    let middle = (a + z) / 2.0;
    match f.kit.errand {
        Errand::Surf => {
            let long = 0.92;
            let board = goods::surf_board([p.cream, p.accent], [long, 0.205]);
            let at = middle - Vec3::Y * 0.012 * k;
            w.put(&board.scaled(k), at, turn);
            let on = at + turn * Vec3::new(0.0, 0.026, 0.25) * k;
            w.put(&goods::gull().scaled(k), on, Quat::from_rotation_y(0.25));
        }
        Errand::Skis => {
            let skis = goods::water_skis([p.accent, p.cream], 0.84);
            w.put(&skis.scaled(k), middle - Vec3::Y * 0.014 * k, turn);
        }
        _ => {}
    }
}
