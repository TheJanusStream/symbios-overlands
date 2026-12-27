//! What whoever lives aboard a scow lives by. It stands where the chase
//! camera looks: on the roof, on the starboard side of the steering deck, and
//! along the eaves; and on the fore deck for who meets her.

use bevy::math::{Quat, Vec3};
use rand_chacha::ChaCha8Rng;
use rand_chacha::rand_core::{RngCore, SeedableRng};

use crate::seeded::{AvatarSeed, OrnatenessTier};

use super::super::super::craftwork::{Coat, Work, boat_loads, load, stock};
use super::Fit;

/// Sub-stream salt of the draw - distinct from every sibling deriver's.
const TRADE_SALT: u64 = 0x5C0B_7ADE_2B0A_7F1D;

/// What whoever lives aboard lives by.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in super::super) enum Trade {
    /// Moves other people's houses: a piano under a cloth, an armchair.
    Moving,
    /// Mends pots, and hangs them out along the eaves.
    Tinker,
    /// Grows cabbages on the roof, watched over by a scarecrow.
    Garden,
    /// Nothing much: a deck chair, a rod, and a cat that waits.
    Angling,
}

impl Trade {
    pub(in super::super) const ALL: [Self; 4] =
        [Self::Moving, Self::Tinker, Self::Garden, Self::Angling];

    /// The trade of a seed: its own salted stream, so that no older draw
    /// moves with it.
    pub(super) fn for_seed(seed: AvatarSeed) -> Self {
        let mut rng = ChaCha8Rng::seed_from_u64(seed.shape() ^ TRADE_SALT);
        Self::ALL[(rng.next_u32() >> 16) as usize % Self::ALL.len()]
    }

    /// What flowers in the window boxes.
    pub(super) fn flowers(self) -> [Coat; 2] {
        match self {
            Self::Moving => boat_loads::BLOSSOM,
            Self::Tinker | Self::Garden => boat_loads::MARIGOLD,
            Self::Angling => [boat_loads::GERANIUM, stock::LIME],
        }
    }
}

/// The place on her steering deck, across in metres at the size she was drawn
/// and forward of the transom, likewise.
const QUARTER: [f32; 2] = [0.275, 0.165];

pub(super) fn ply(w: &mut Work, f: &Fit) {
    let (hull, h, k, l) = (f.hull, f.house, f.k, f.hull.loa);
    let kit = f.kit();
    let grand = f.ornateness != OrnatenessTier::Plain;
    let quarter = f.deck(QUARTER[0] * k, hull.transom_z() + QUARTER[1] * k) - Vec3::Y * 0.007 * k;
    let bow = |x: f32, zf: f32| f.deck(x * k, zf * l) - Vec3::Y * 0.007 * k;
    // A place on the roof, `x` over its radius and `t` along it, and the turn
    // that lays a thing on its curve.
    let roof = |x: f32, t: f32| {
        let r = h.roof_r;
        let at = Vec3::new(x * r, h.roof_y(x * r) - 0.004 * k, h.za + h.ln * t);
        let slope = (h.roof_y((x + 0.02) * r) - h.roof_y((x - 0.02) * r)) / (0.04 * r);
        (at, Quat::from_rotation_z(slope.atan()))
    };
    let mut put = |what: Work, at: Vec3, turn: Quat| {
        // The fore deck has room to spare, and is further off.
        let by = if at.z > 0.0 { 1.22 } else { 1.0 };
        w.put(&what.scaled(k * by), at, turn);
    };
    let about = Quat::from_rotation_y;
    match f.kind.trade {
        Trade::Moving => {
            put(
                boat_loads::armchair(f.p.door, f.p.cream, kit.dark),
                quarter,
                about(2.6),
            );
            let (at, lie) = roof(0.42, 0.50);
            put(
                boat_loads::carpets([f.p.drums[1], f.p.blade, f.p.cream]),
                at,
                lie * about(std::f32::consts::FRAC_PI_2),
            );
            put(
                boat_loads::piano(kit.dark, f.p.tarp, f.p.cream),
                bow(-0.20, 0.375),
                about(0.25),
            );
            if grand {
                put(
                    boat_loads::clock(kit.wood, f.p.cream, stock::BRASS),
                    bow(0.21, 0.400),
                    about(-0.3),
                );
            }
        }
        Trade::Tinker => {
            // Along the eaves of the near side, a rail with her wares on it.
            let y = h.top - 0.020 * k;
            let x = h.hw + 0.052 * k;
            let rail = boat_loads::pots([stock::BRASS, f.p.iron, f.p.sheet], f.p.wood, 0.50);
            put(
                rail,
                Vec3::new(x, y, h.zm),
                about(std::f32::consts::FRAC_PI_2),
            );
            put(
                boat_loads::grindstone(kit.wood, f.p.sheet, f.p.iron),
                quarter,
                about(0.5),
            );
            let (at, lie) = roof(0.40, 0.42);
            put(
                boat_loads::kettles([stock::BRASS, f.p.sheet, f.p.iron]),
                at,
                lie,
            );
            put(load::chest(&kit), bow(-0.17, 0.380), about(0.3));
            if grand {
                put(
                    boat_loads::kettles([f.p.iron, stock::BRASS, f.p.sheet]),
                    bow(0.19, 0.395),
                    about(1.2),
                );
            }
        }
        Trade::Garden => {
            put(
                boat_loads::scarecrow([f.p.blade, f.p.hay[0], f.p.wood]),
                quarter,
                about(3.4),
            );
            for (i, t) in [0.24f32, 0.74].into_iter().enumerate() {
                let (at, lie) = roof(0.42, t);
                put(boat_loads::bed(f.p.wood, i), at, lie);
            }
            put(boat_loads::bed(f.p.wood, 0), bow(-0.20, 0.385), about(0.1));
            if grand {
                put(boat_loads::beans(f.p.pale), bow(0.20, 0.385), about(0.4));
                let (at, lie) = roof(-0.30, 0.22);
                put(boat_loads::hen(f.p.cream), at, lie * about(2.0));
            }
        }
        Trade::Angling => {
            put(
                boat_loads::deck_chair(kit.wood, [f.p.blade, f.p.cream], f.p.hay[0]),
                quarter + Vec3::Z * 0.02 * k,
                about(2.75),
            );
            // The whole of its foot on the deck, on the narrowest of them too.
            // The deck ends square to its own rise there, so its last hand's
            // breadth lies as low as its edge and not on the crown.
            let z = hull.transom_z() + 0.05 * k;
            let x = (0.36 * k).min(hull.half_beam_at(z) * 0.985 - 0.050 * k);
            let end = hull.sheer_z(hull.transom_z() + 0.004 * hull.loa) - 0.002 * hull.loa;
            let rod = Vec3::new(x, end + 0.004 * k, z);
            put(
                boat_loads::rod(f.p.wood, f.p.drums[1], hull.sheer_z(hull.transom_z()) / k),
                rod,
                about(std::f32::consts::PI - 0.25),
            );
            let (at, lie) = roof(0.36, 0.40);
            put(load::cat(), at, lie * about(0.8));
            put(load::fish(), bow(-0.17, 0.390), about(0.4));
            if grand {
                let (at, lie) = roof(0.10, 0.62);
                put(boat_loads::skiff(f.p.door, f.p.wood), at, lie * about(0.05));
            }
        }
    }
}
