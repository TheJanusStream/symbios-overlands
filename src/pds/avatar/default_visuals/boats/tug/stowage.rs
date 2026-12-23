//! What a tug has on her after deck: the goods of her errand, and the coal
//! she burns herself.
//!
//! The working deck lies under the chase camera from the casing to the
//! counter, crossed by the towing arches or by the derrick's boom. The errand
//! has its starboard half; an Ornate tug's hawser has the port one, or a
//! second load where no hawser lies. On a tender the crate hangs over the
//! middle, so all of it stands further forward.

use bevy::math::{Quat, Vec3};

use crate::seeded_defaults::OrnatenessTier;

use super::super::super::craftwork::machine_loads::{self as goods, BLUE, RED, TAN, YELLOW};
use super::super::super::craftwork::{Coat, Work, ropework, stock};
use super::Fit;
use super::errand::Errand;
use super::hull::deck_y;

/// How far what is stowed is let into the deck (m).
const BEDDED: f32 = 0.006;

const SAILCLOTH: Coat = Coat::new([0.60, 0.53, 0.38], 0.95);
const KRAFT: Coat = Coat::new([0.52, 0.36, 0.20], 0.92);

pub(super) fn stow(w: &mut Work, f: &Fit) {
    bunker(w, f);
    let (hull, k, p) = (f.hull, f.k, f.p);
    let l = hull.loa;
    let tows = f.variant.tows();
    let coiled = tows && f.ornateness == OrnatenessTier::Ornate;
    // A spot on the deck, in fractions of the length.
    let on = |xf: f32, zf: f32| {
        let (x, z) = (xf * l, zf * l);
        Vec3::new(x, deck_y(hull, z, x) - BEDDED * k, z)
    };
    let mut put = |what: Work, at: Vec3, turn: f32| {
        w.put(&what.scaled(k), at, Quat::from_rotation_y(turn));
    };
    let up = |y: f32| Vec3::Y * y * k;
    let (star, port) = (on(0.052, -0.335), on(-0.066, -0.335));
    match f.kit.errand {
        Errand::Ready => {
            put(ropework::coil(0.115, 1.6), star - up(0.014), 0.4);
            put(ropework::coil(0.080, 1.3), star + up(0.043), 1.1);
            if !coiled {
                put(goods::bucket_and_mop([p.wood, stock::IRON]), port, 0.5);
            }
        }
        Errand::Mail => {
            put(
                goods::sack(SAILCLOTH, BLUE, 1.0),
                star + Vec3::X * 0.045 * k,
                0.3,
            );
            put(
                goods::sack(SAILCLOTH, RED, 0.9),
                star - Vec3::X * 0.075 * k,
                1.9,
            );
            put(
                goods::sack(SAILCLOTH, BLUE, 0.92),
                star + Vec3::new(-0.010, 0.0, 0.115) * k,
                -0.8,
            );
            if !coiled {
                put(goods::post_box([RED, stock::SHADE], YELLOW), port, 0.25);
            }
        }
        Errand::Coal => {
            put(
                goods::coal_sack(TAN.shade(0.55)),
                star + Vec3::X * 0.050 * k,
                0.2,
            );
            put(
                goods::coal_sack(TAN.shade(0.55)),
                star - Vec3::X * 0.090 * k,
                1.2,
            );
            put(
                goods::coal_sack(TAN.shade(0.55)).scaled(0.92),
                star + Vec3::new(-0.015, 0.0, 0.130) * k,
                -0.6,
            );
            if !coiled {
                put(goods::coal_heap(0.13), port, 0.0);
            }
        }
        Errand::Parcel => {
            let x = if coiled { 0.040 } else { 0.0 };
            let at = on(x, if tows { -0.335 } else { -0.322 }) - up(0.004);
            let s = if coiled { 0.86 } else { 1.0 };
            put(
                goods::great_parcel([0.27, 0.215, 0.23], KRAFT, RED).scaled(s),
                at,
                0.16,
            );
        }
        Errand::Band => {
            let at = if coiled { star } else { port };
            put(goods::bass_drum([stock::LIME, RED, p.brass]), at, 0.32);
            let by = if coiled {
                star + Vec3::new(0.040, 0.0, 0.180) * k
            } else {
                star
            };
            let by = Vec3::new(by.x, deck_y(hull, by.z, by.x) - BEDDED * k, by.z);
            put(goods::tuba([p.brass, stock::SHADE]), by, -0.35);
        }
    }
}

/// Her bunker, against the casing's after end on the port side: a boarded
/// box, heaped, with the shovel stood in it.
fn bunker(w: &mut Work, f: &Fit) {
    let (o, p, k) = (&f.works, f.p, f.k);
    let l = f.hull.loa;
    let [wide, high, deep] = [0.066 * l, 0.036 * l, 0.042 * l];
    let x = -(o.hw - wide * 0.52);
    let z = o.za - deep * 0.52;
    let y = deck_y(f.hull, z, x.abs() + wide * 0.3) - BEDDED * k;
    let v = Vec3::new;
    let board = 0.012 * k;
    for e in [-1.0f32, 1.0] {
        for (row, by) in [(0.25f32, 1.0f32), (0.75, 1.5)] {
            let up = y + high * row;
            w.block(
                p.wood.shade(by),
                [wide, high * 0.48, board],
                [x, up, z + e * deep / 2.0],
            )
            .block(
                p.wood.shade(by),
                [board, high * 0.48, deep - board],
                [x + e * wide / 2.0, up, z],
            );
        }
        w.block(
            stock::IRON,
            [0.014 * k, high * 1.02, 0.018 * k],
            [
                x + e * wide * 0.36,
                y + high * 0.5,
                z - deep / 2.0 - 0.003 * k,
            ],
        );
    }
    w.block(
        stock::SHADE,
        [wide - board, high * 0.86, deep - board],
        [x, y + high * 0.42, z],
    );
    goods::lumps(
        w,
        stock::SHADE,
        v(x, y + high * 0.92, z),
        [wide * 0.40, 0.020 * l, deep * 0.36],
        0.030 * k,
        13,
    );
    w.put(
        &goods::shovel(p.wood.shade(1.5)).scaled(k * 1.1),
        v(x + wide * 0.10, y + high * 0.80, z),
        Quat::from_rotation_y(0.4) * Quat::from_rotation_x(0.30),
    );
}
