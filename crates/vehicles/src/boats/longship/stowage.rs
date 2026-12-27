//! What a longship is out for, and where its goods stand: in the hold abaft
//! her mast, which the chase camera looks straight into, and forward of it,
//! where they are seen from the bows.

use crate::seeded::AvatarSeed;
use std::f32::consts::{FRAC_PI_2, PI};

use bevy::math::{Quat, Vec3};
use rand_chacha::ChaCha8Rng;
use rand_chacha::rand_core::SeedableRng;

use crate::seeded::scene::pick_weighted;

use super::super::super::craftwork::{Work, boat_loads, load, ropework, stock};
use super::hull::on_floor;
use super::rig::Rig;
use super::{Fit, Folk};

/// The hold's two ends, over the length: no bench crosses it.
pub(super) const HOLD: [f32; 2] = [-0.185, -0.015];

/// Sub-stream salt of the draw - distinct from every sibling deriver's.
const VOYAGE_SALT: u64 = 0x10A6_5817_B0A7_E44D;

/// What a longship is out for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in super::super) enum Voyage {
    /// Furs, amber and soapstone; on a galley oil and wine.
    Trading,
    /// A boar on the spit, a laid board, garlands to her masthead.
    Feast,
    /// A new home over the sea: a goat, a loom, a cradle.
    Settling,
    /// Nothing today, and all of it in its place: oars laid up, a game half
    /// played, the dog asleep.
    Homeward,
}

impl Voyage {
    pub(in super::super) const ALL: [Self; 4] =
        [Self::Trading, Self::Feast, Self::Settling, Self::Homeward];

    /// Whether a ship of this folk would be sent on this voyage first.
    fn at_home(self, folk: Folk) -> bool {
        match self {
            Self::Trading => matches!(folk, Folk::Norse | Folk::Classical),
            Self::Feast => matches!(folk, Folk::Fey | Folk::Knightly | Folk::Classical),
            Self::Settling => matches!(folk, Folk::Norse | Folk::Knightly),
            Self::Homeward => folk == Folk::Fey,
        }
    }

    /// The voyage of a seed, for a ship of `folk`: its own salted stream, so
    /// that no older draw moves with it.
    pub(super) fn for_folk(folk: Folk, seed: AvatarSeed) -> Self {
        let mut rng = ChaCha8Rng::seed_from_u64(seed.shape() ^ VOYAGE_SALT);
        let weight = |v: Self| if v.at_home(folk) { 10 } else { 4 };
        pick_weighted(&Self::ALL, weight, &mut rng).unwrap_or(Self::Homeward)
    }
}

/// How far what is stowed is let into what it stands on (m).
const BEDDED: f32 = 0.007;

pub(super) fn stow(w: &mut Work, f: &Fit, r: &Rig) {
    let (hull, k, l) = (f.hull, f.k, f.hull.loa);
    let kit = load::Kit {
        wood: f.p.oak,
        pale: f.p.pale,
        dark: f.p.dark,
        cloth: stock::LIME,
    };
    let mut put = |what: Work, x: f32, zf: f32, turn: f32| {
        let at = on_floor(hull, x * k, zf * l) - Vec3::Y * BEDDED * k;
        w.put(&what.scaled(k), at, Quat::from_rotation_y(turn));
    };
    match f.kind.voyage {
        Voyage::Trading if f.kind.folk == Folk::Classical => {
            put(boat_loads::amphorae(&kit, f.p.shield, 3), 0.0, -0.060, 0.0);
            put(boat_loads::amphorae(&kit, f.p.shield, 3), 0.0, -0.125, 0.0);
            put(load::linen(), 0.0, 0.135, 0.4);
            put(load::chest(&kit), 0.0, 0.220, 0.0);
        }
        Voyage::Trading => {
            put(
                boat_loads::stretched(f.p.oak, boat_loads::FOX),
                0.0,
                -0.040,
                PI,
            );
            put(boat_loads::furs(stock::HEMP), -0.035, -0.115, 0.25);
            put(boat_loads::amber(&kit), 0.075, -0.168, 0.0);
            put(boat_loads::bowls(), -0.075, -0.176, 0.0);
            put(boat_loads::furs(stock::HEMP), 0.0, 0.150, -0.2);
            put(load::barrel(&kit), 0.0, 0.235, 0.0);
        }
        Voyage::Feast => {
            put(boat_loads::roast(), 0.055, -0.100, PI);
            put(
                boat_loads::table(&kit, stock::BRASS),
                -0.10,
                -0.095,
                FRAC_PI_2,
            );
            put(load::barrel(&kit), 0.0, 0.130, 0.0);
            put(load::crate_of_fruit(&kit), 0.0, 0.205, 0.2);
            // Garlands from her stern post to the masthead and from there to
            // the stem, and one round the foot of the mast.
            let top = r.hounds() - Vec3::Y * 0.02 * k;
            for way in [-1.0f32, 1.0] {
                let z = way * 0.488 * l;
                let end = Vec3::new(0.0, hull.sheer_z(z) + 0.05 * k, z);
                let one = boat_loads::garland(end, top, 0.055 * k, 9, k);
                w.put(&one, Vec3::ZERO, Quat::IDENTITY);
            }
        }
        Voyage::Settling => {
            // The goat has her forefeet on the bench to see where they go.
            put(
                boat_loads::goat(stock::LIME, boat_loads::PELT, true),
                0.075,
                -0.150,
                0.0,
            );
            let bands = [f.p.shield, stock::LIME, f.p.stripe];
            put(boat_loads::loom(f.p.oak, bands), -0.02, -0.030, PI);
            put(boat_loads::cradle(&kit, f.p.shield), -0.080, -0.125, 0.2);
            put(load::chest(&kit), 0.0, 0.135, 0.0);
            put(load::goose(), 0.0, 0.215, 0.5);
        }
        Voyage::Homeward => {
            put(boat_loads::game(&kit, f.p.shield), -0.065, -0.080, 0.35);
            put(
                boat_loads::dog(boat_loads::FOX, stock::LIME),
                0.070,
                -0.110,
                2.6,
            );
            put(ropework::coil(0.070, 1.0), -0.060, -0.165, 0.0);
            let long = 0.27 * l / k;
            put(
                boat_loads::sweeps(f.p.oak, f.p.pale, f.p.dark, long, 5),
                0.0,
                0.190,
                0.0,
            );
        }
    }
}
