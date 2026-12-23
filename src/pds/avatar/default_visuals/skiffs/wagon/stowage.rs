//! What a wagon carries, and where: the goods of her errand.
//!
//! Every body has its own places - a counter behind the tailboard of a cart,
//! the flat of a buckboard, the roof of a hearse, the floor of a chariot, the
//! shafts of an ox-cart - and an errand has the same few pieces for all of
//! them, so a bookseller is a bookseller whatever he drives.

use std::f32::consts::PI;

use bevy::math::{Quat, Vec3};

use super::super::super::craftwork::land_loads::{self as goods, APPLE, BLUE, FUR, RED, YOLK};
use super::super::super::craftwork::{Coat, Work, load, stock};
use super::Fit;
use super::errand::WagonErrand;

const CLAY: Coat = Coat::new([0.55, 0.24, 0.12], 0.90);

/// How far what is stowed is let into what it stands on (m).
const BEDDED: f32 = 0.005;

/// The pieces of one errand, each looking along +Z.
pub(super) struct Goods {
    /// What tells it: some 0.42 m across and up to 0.45 m high.
    pub(super) main: Work,
    /// The two beside it, 0.2 m across.
    pub(super) by: [Work; 2],
    /// More of the same, for a bed that is open.
    pub(super) more: Work,
    /// What hangs from a rail, 0.2 m down.
    pub(super) hung: Vec<Work>,
}

pub(super) fn kit(f: &Fit) -> load::Kit {
    load::Kit {
        wood: f.p.ash,
        pale: f.p.patch,
        dark: stock::SHADE,
        cloth: stock::LIME,
    }
}

impl Goods {
    pub(super) fn of(f: &Fit) -> Self {
        let kit = kit(f);
        let cloth = f.p.wheel;
        match f.kit.errand {
            WagonErrand::Fruit => Self {
                main: goods::pumpkins(0.42),
                by: [load::crate_of_fruit(&kit), goods::sack(f.p.sack)],
                more: load::crate_of_fruit(&kit),
                hung: vec![goods::string_of(APPLE), goods::string_of(YOLK)],
            },
            WagonErrand::Books => {
                let mut owl = goods::bookpile();
                owl.put(
                    &goods::owl(&kit),
                    Vec3::new(0.0, 0.146, 0.0),
                    Quat::from_rotation_y(0.4),
                );
                Self {
                    main: goods::bookcase(&kit, 0.42, 3),
                    by: [owl, goods::bookpile()],
                    more: goods::bookcase(&kit, 0.42, 2),
                    hung: vec![goods::satchel(FUR), goods::satchel(RED)],
                }
            }
            WagonErrand::Apothecary => Self {
                main: goods::cabinet(&kit, 0.40),
                by: [goods::mortar(), load::herbs(0.11)],
                more: goods::cabinet(&kit, 0.32),
                hung: vec![goods::bunch(YOLK), goods::bunch(RED), goods::bunch(BLUE)],
            },
            WagonErrand::Puppets => Self {
                main: goods::theatre(&kit, 0.46, 0.40, [RED, stock::LIME]),
                by: [load::chest(&kit).scaled(0.9), load::hand_lamp(f.p.glass)],
                more: load::chest(&kit),
                hung: vec![goods::marionette(true), goods::marionette(false)],
            },
            WagonErrand::Wool => Self {
                main: goods::sheep().scaled(1.12),
                by: [
                    goods::bale(cloth).scaled(0.9),
                    goods::bale(cloth).scaled(0.8),
                ],
                more: goods::sack(f.p.sack).scaled(1.2),
                hung: vec![goods::skein(RED), goods::skein(YOLK), goods::skein(BLUE)],
            },
            WagonErrand::Moving => Self {
                main: moving(f, &kit),
                by: [goods::chair(&kit), load::linen()],
                more: goods::mattress(BLUE, 0.36),
                hung: vec![goods::pan(stock::IRON, 0.052), goods::kettle(stock::BRASS)],
            },
            WagonErrand::Kept => Self {
                main: goods::posy(&kit).scaled(1.35),
                by: [load::blanket(&kit), goods::bucket(&kit)],
                more: load::blanket(&kit),
                hung: vec![goods::brasses(FUR)],
            },
        }
    }
}

/// What a family will not leave behind: the clock, where there are clocks,
/// and else the best chest with the jars on it.
fn moving(f: &Fit, kit: &load::Kit) -> Work {
    use crate::seeded_defaults::ThemeArchetype::*;
    match f.kit.style {
        AncientClassical | Mesoamerican | FeudalJapan | Nordic => {
            let mut w = load::chest(kit).scaled(1.5);
            for x in [-0.085f32, 0.075] {
                let one = goods::amphora(CLAY, stock::SHADE, 0.24 - 0.4 * x.max(0.0));
                w.put(&one, Vec3::new(x, 0.214, 0.0), Quat::IDENTITY);
            }
            w
        }
        _ => goods::clock(kit, 0.46),
    }
}

/// A place something stands: where, and which way it looks.
#[derive(Clone, Copy, Debug)]
pub(super) struct Place {
    pub(super) at: Vec3,
    pub(super) turn: f32,
}

impl Place {
    /// Looking at whoever comes after.
    pub(super) fn aft(x: f32, y: f32, z: f32) -> Self {
        Self::turned(x, y, z, PI)
    }

    pub(super) fn turned(x: f32, y: f32, z: f32, turn: f32) -> Self {
        Self {
            at: Vec3::new(x, y, z),
            turn,
        }
    }
}

/// `what` set down on `place`, `by` times its size on a wagon of `k`.
pub(super) fn put(w: &mut Work, f: &Fit, what: &Work, place: Place, by: f32) {
    w.put(
        &what.scaled(by * f.k),
        place.at - Vec3::Y * BEDDED * f.k,
        Quat::from_rotation_y(place.turn),
    );
}

/// The errand's hung things in a row on a rod from `a` to `b`, `n` of them,
/// looking `out`.
pub(super) fn hang(w: &mut Work, f: &Fit, hung: &[Work], [a, b]: [Vec3; 2], n: usize, out: Vec3) {
    let k = f.k;
    w.line(stock::IRON, &[a, b], 0.007 * k);
    let turn = Quat::from_rotation_arc(Vec3::Z, out);
    let sizes: Vec<Work> = hung.iter().map(|h| h.scaled(1.15 * k)).collect();
    for i in 0..n {
        let at = a.lerp(b, (i as f32 + 0.5) / n as f32);
        w.put(&sizes[i % sizes.len()], at, turn);
    }
}

/// The dog of a wagon that is well kept, sitting at `at` and looking ahead.
pub(super) fn dog(w: &mut Work, f: &Fit, at: Vec3) {
    if f.kit.errand == WagonErrand::Kept {
        put(w, f, &goods::dog(FUR), Place { at, turn: 0.25 }, 1.25);
    }
}
