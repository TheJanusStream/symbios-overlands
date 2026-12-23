//! What a junk is out for, and where its goods stand: either side of the
//! booms on her main deck, and on the starboard side of the poop, which is
//! the part of her the chase camera sees best.

use bevy::math::{Quat, Vec3};
use rand_chacha::ChaCha8Rng;
use rand_chacha::rand_core::{RngCore, SeedableRng};

use crate::seeded_defaults::OrnatenessTier;

use super::super::super::craftwork::{Coat, Work, boat_loads, load, stock};
use super::dressing::{SHELTER, on_deck};
use super::{Fit, Shore};

/// Sub-stream salt of the draw - distinct from every sibling deriver's.
const ERRAND_SALT: u64 = 0x7E4A_0CE4_5A1D_93B7;

/// What a junk is out for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in super::super) enum Errand {
    /// Pots in straw, and one too large for any crate.
    Porcelain,
    /// A tea house afloat, under a paper parasol.
    TeaHouse,
    /// Fishing with birds, which sit wherever they please.
    Birds,
    /// Trees in pots, in flower, on their way to a garden.
    Garden,
}

impl Errand {
    pub(in super::super) const ALL: [Self; 4] =
        [Self::Porcelain, Self::TeaHouse, Self::Birds, Self::Garden];

    /// The errand of a seed: its own salted stream, so that no older draw
    /// moves with it. Every shore has its own way with each of the four.
    pub(super) fn for_seed(seed: u64) -> Self {
        let mut rng = ChaCha8Rng::seed_from_u64(seed ^ ERRAND_SALT);
        Self::ALL[(rng.next_u32() >> 16) as usize % Self::ALL.len()]
    }
}

/// How far what is stowed is let into what it stands on (m).
const BEDDED: f32 = 0.007;

/// How much larger than the longship's her goods are drawn: she has the deck
/// for it, and they stand further from who looks.
const SIZE: f32 = 1.18;

/// The places on her deck, across in metres at the size she was drawn and
/// along over the length: on the poop, and on the main deck from the shelter
/// forward, to starboard and to port of the booms.
const POOP: [f32; 2] = [0.235, -0.385];
const WAIST: [[f32; 2]; 2] = [[0.270, 0.035], [-0.270, 0.045]];
const FORE: [[f32; 2]; 2] = [[0.265, 0.205], [-0.265, 0.215]];

pub(super) fn stow(w: &mut Work, f: &Fit) {
    let (hull, k, l) = (f.hull, f.k, f.hull.loa);
    let kit = f.kit();
    let shore = f.kind.shore;
    let mut put = |what: Work, [x, zf]: [f32; 2], turn: f32| {
        let at = on_deck(hull, x * k, zf * l) - Vec3::Y * BEDDED * k;
        w.put(&what.scaled(k * SIZE), at, Quat::from_rotation_y(turn));
    };
    // Where a Plain junk has no shelter there is room for more.
    let bare = (f.ornateness == OrnatenessTier::Plain).then(|| {
        [
            [0.26, (SHELTER.0 + SHELTER.1) * 0.5],
            [-0.26, (SHELTER.0 + SHELTER.1) * 0.5],
        ]
    });
    let glaze: [Coat; 2] = match shore {
        Shore::Isles => [stock::LIME, f.p.sea],
        Shore::Gothic => [
            Coat::new([0.10, 0.085, 0.12], 0.30),
            Coat::new([0.52, 0.50, 0.55], 0.40),
        ],
        Shore::Temple => [
            Coat::new([0.56, 0.24, 0.10], 0.80),
            Coat::new([0.05, 0.30, 0.27], 0.60),
        ],
    };
    match f.kind.errand {
        Errand::Porcelain => {
            put(boat_loads::vase(glaze, 0.30), POOP, 0.3);
            put(boat_loads::packed(&kit, glaze), WAIST[0], 0.10);
            put(boat_loads::packed(&kit, glaze), WAIST[1], 3.0);
            put(boat_loads::vase(glaze, 0.19), FORE[0], 0.0);
            put(boat_loads::bales(&kit), FORE[1], 0.2);
            if let Some([a, b]) = bare {
                put(boat_loads::vase(glaze, 0.22), a, 0.5);
                put(boat_loads::packed(&kit, glaze), b, 0.1);
            }
        }
        Errand::TeaHouse => {
            put(
                boat_loads::parasol(f.p.mark, stock::LIME, f.p.dark),
                POOP,
                0.4,
            );
            put(
                boat_loads::tea(&kit, glaze, f.p.mark),
                [POOP[0] + 0.02, POOP[1] + 0.045],
                0.0,
            );
            put(boat_loads::cushions(f.p.mark, glaze[1]), WAIST[0], 0.3);
            put(boat_loads::stove(f.p.iron, glaze), WAIST[1], 0.0);
            put(boat_loads::bales(&kit), FORE[0], 0.1);
            put(load::herbs(0.12), FORE[1], 0.0);
            if let Some([a, _]) = bare {
                put(boat_loads::tea(&kit, glaze, f.p.mark), a, 0.4);
            }
        }
        Errand::Birds => {
            let feathers = match shore {
                Shore::Isles => boat_loads::CORMORANT,
                Shore::Gothic => boat_loads::RAVEN,
                Shore::Temple => boat_loads::MACAW,
            };
            let bird = |spread: bool| boat_loads::bird(feathers, spread);
            put(boat_loads::perch(&kit, feathers), POOP, 0.0);
            put(boat_loads::creel(&kit), WAIST[0], 0.4);
            put(load::net(), WAIST[1], 0.2);
            put(bird(true), FORE[0], -0.9);
            put(boat_loads::creel(&kit), FORE[1], 0.0);
            if let Some([a, b]) = bare {
                put(boat_loads::cage(f.p.batten, feathers), a, 0.2);
                put(bird(false), b, 2.4);
            }
        }
        Errand::Garden => {
            let flower = match shore {
                Shore::Isles => boat_loads::BLOSSOM,
                Shore::Gothic => boat_loads::NIGHT_ROSE,
                Shore::Temple => boat_loads::MARIGOLD,
            };
            put(boat_loads::plum(glaze, flower, 0.40), POOP, 0.0);
            put(boat_loads::plum(glaze, flower, 0.27), WAIST[0], 1.0);
            put(boat_loads::plum(glaze, flower, 0.30), WAIST[1], 2.2);
            put(boat_loads::plum(glaze, flower, 0.22), FORE[0], 3.9);
            put(load::herbs(0.10), FORE[1], 0.0);
            if let Some([a, b]) = bare {
                put(boat_loads::plum(glaze, flower, 0.25), a, 5.1);
                put(boat_loads::bales(&kit), b, 0.0);
            }
        }
    }
}
