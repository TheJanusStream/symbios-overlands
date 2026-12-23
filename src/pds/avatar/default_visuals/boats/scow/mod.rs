//! The working scow: a flat-bottomed punt barge, the boat family's first
//! craft poled rather than sailed or driven (#1373) - the grimy, frontier
//! and farm themes' boat.
//!
//! One hull, one deckhouse, and a load picked by theme ([`ScowLoad`]):
//! crates and casks, hay, scrap, or the freight load under a small stern
//! wheel. The loads share everything else, so they are one match in
//! [`cargo`] rather than a trait. The hull is swept from ONE [`HullProfile`],
//! built by [`HullProfile::finless`] on a [`SheerLaw::Swim`] deck line - flat
//! through the hold, sweeping up hard at both ends - over a near-constant
//! beam, so where the plan closes the flat bottom lifts out of the water and
//! each end is a small raked transom face: a punt's ends, from the station
//! radii and the sheer alone. See [`hull`] for the polygon section that makes
//! her bottom flat.
//!
//! Somebody lives aboard, and what they live by is the seed's own
//! [`Trade`]: it stands on her roof and round her steering deck, where the
//! chase camera looks (see [`trade`]).

mod cargo;
mod dressing;
mod gear;
mod house;
mod hull;
mod trade;

use crate::pds::avatar::parts::PartCtx;
use crate::pds::generator::Generator;
use crate::seeded_defaults::avatar::mood::Mood;
use crate::seeded_defaults::scene::ThemeArchetype;
use crate::seeded_defaults::{
    AvatarCharacter, BoatBlueprint, OrnatenessTier, ParticleAura, ScowLoad, WearTier,
};

use super::super::craftwork::{Coat, Work, load as loads, stock, thrift};
use super::profile::{FinlessForm, HullProfile, SheerLaw};
use super::{BoatCraft, BoatFeel, BoatIdle, Propulsion, ScowColours, scow_colours};
use cargo::Hold;
use house::House;
pub(super) use trade::Trade;

/// The scow's plan form, `(z fraction of LOA, half-beam fraction)` transom to
/// stem: parallel for the middle of her length and closing only a little to
/// a WIDE end at both ends - a scow is square-ended in plan, and the ends'
/// closing is what sweeps her bottom up out of the water.
const PLAN: &[(f32, f32)] = &[
    (-0.500, 0.90),
    (-0.460, 0.96),
    (-0.400, 0.99),
    (-0.300, 1.00),
    (0.000, 1.00),
    (0.300, 1.00),
    (0.400, 0.99),
    (0.460, 0.95),
    (0.500, 0.88),
];

/// Her proportions over the shared blueprint: beamy (L/B 2.5-3.0), low in
/// the waist, her ends swept up, and a rubbing batten's allowance under her
/// flat bottom for the draft. `section` is her depth per half-beam, so the
/// profile's keel is the drawn flat bottom (see [`hull`]).
const FORM: FinlessForm = FinlessForm {
    beam: 1.28,
    freeboard: 0.62,
    bow_rise: 0.85,
    stern_rise: 1.80,
    section: 0.66,
    allowance: 0.006,
    sheer: SheerLaw::Swim { pow: 3 },
};

/// The open hold, aft end to forward end, as fractions of the length.
const HOLD: (f32, f32) = (-0.110, 0.310);

/// The deckhouse, likewise.
const HOUSE: (f32, f32) = (-0.350, -0.130);

/// The samson post on the foredeck, and the fire drum abaft it.
const BITTS_ZF: f32 = 0.420;
const FIRE_ZF: f32 = 0.380;

/// How far a battered scow's stovepipe is knocked askew (rad about the
/// length) - it reads at 12 m, and her steam leaves it where it leans.
const BATTERED_LEAN: f32 = 0.20;

/// The hold's two ends (m).
fn hold_z(hull: &HullProfile) -> (f32, f32) {
    (HOLD.0 * hull.loa, HOLD.1 * hull.loa)
}

/// The stovepipe's lean for a wear tier.
fn lean(wear: WearTier) -> f32 {
    if wear == WearTier::Battered {
        BATTERED_LEAN
    } else {
        0.0
    }
}

pub(super) struct Scow;

impl BoatCraft for Scow {
    fn profile(&self, bp: &BoatBlueprint, _seed: u64) -> HullProfile {
        profile_of(bp)
    }

    fn build(&self, ctx: &PartCtx, hull: &HullProfile) -> Generator {
        build_load(ctx, hull, ScowKind::for_seed(ctx.seed))
    }

    fn feel(&self) -> BoatFeel {
        // #1381's sweep, agreed by the owner on 2026-09-20. A loaded scow is
        // POLED, at walking pace, and a flat punt with no keel and no rudder
        // answers a pole slowly and grudgingly. Measured: 5.4 km/h
        // (1.51 m/s - walking pace), 90% of it in 0.97 s, 13.1 deg/s, round
        // in 13.2 m = 4.9 of her own 2.69 m.
        //
        // She is the slowest craft in the fleet by a wide margin, on purpose.
        // The halfway house, if 5.4 km/h ever reads as broken rather than as
        // laden, is drive_accel 4.6.
        BoatFeel {
            mass_factor: 8.0,
            drive_accel: 3.6,
            turn_accel: 1.4,
            linear_damping: 2.4,
            angular_damping: 9.0,
        }
    }

    fn idle(&self) -> BoatIdle {
        // A raft FOLLOWS the surface and barely lists: the widest split in
        // the fleet between the two, and the reason the list could not stay
        // on the same record field as the heave. 17-83 mm of heave, 0.4-2.0
        // degrees of list.
        BoatIdle {
            heave: 1.1,
            list: 0.4,
        }
    }

    fn fx_mount(&self, aura: ParticleAura, hull: &HullProfile, seed: u64) -> [f32; 3] {
        let house = House::new(hull);
        match aura {
            // Steam leaves the stovepipe's open top - where it leans, on a
            // battered scow, which is why this mount takes the seed.
            ParticleAura::Steam => {
                house.stovepipe_top(hull, lean(AvatarCharacter::for_seed(seed).wear_tier()))
            }
            // Embers leave the fire drum's mouth, which the two Embers themes'
            // loads - scrap and the stern wheel - are exactly the ones to draw.
            ParticleAura::Embers => gear::fire_mouth(hull),
            // The wake leaves the after end of the wetted length just under
            // the surface, the sloop's rule: her after end is swept up clear
            // of the water.
            ParticleAura::Wake => [0.0, -hull.draft * 0.12, hull.waterline().0],
            // A flourish rises over the deckhouse roof.
            _ => [0.0, house.roof_y(0.0) + hull.freeboard * 0.6, house.zm],
        }
    }

    fn propulsion(&self) -> Propulsion {
        // Poled and sculled, the stern-wheel scow too: her wheel is her stern
        // gear, drawn, and she keeps the family's quiet voice.
        Propulsion::Poled
    }

    fn overall_beam(&self, hull: &HullProfile, _seed: u64) -> f32 {
        // The stern wheel sits inside her beam and the sweep trails astern.
        2.0 * hull.half_beam
    }
}

/// The scow's hull for a blueprint.
pub(super) fn profile_of(bp: &BoatBlueprint) -> HullProfile {
    HullProfile::finless(bp, &FORM, PLAN)
}

/// What a scow's SEED decides about her, as against what her tiers dress her
/// in: the load her theme gives her, the mood she is painted in, whether hers
/// is a world with tyres and bicycles in it, and the trade of who lives
/// aboard. Carried as a value so that the guards can build any of them
/// without finding a seed that rolls it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct ScowKind {
    pub(super) load: ScowLoad,
    pub(super) mood: Mood,
    pub(super) modern: bool,
    pub(super) trade: Trade,
}

impl ScowKind {
    pub(super) fn for_seed(seed: u64) -> Self {
        let style = AvatarCharacter::for_seed(seed).style;
        Self {
            load: ScowLoad::for_style(style),
            mood: Mood::of(style),
            modern: !matches!(
                style,
                ThemeArchetype::Steampunk
                    | ThemeArchetype::WildWest
                    | ThemeArchetype::RuralFarmland
            ),
            trade: Trade::for_seed(seed),
        }
    }
}

/// The coats of her drawings, off her livery.
struct Paints {
    /// Her timbers: spars, posts, new boards, dark fittings.
    wood: Coat,
    post: Coat,
    pale: Coat,
    dark: Coat,
    house: Coat,
    iron: Coat,
    /// Her identity: door and blade, and what goes with it on a painted
    /// board.
    door: Coat,
    blade: Coat,
    cream: Coat,
    /// The light paint of the boards on her bow and her stern.
    board: Coat,
    tyre: Coat,
    rust: Coat,
    car: Coat,
    cask: Coat,
    sheet: Coat,
    tarp: Coat,
    hay: [Coat; 2],
    drums: [Coat; 3],
}

impl Paints {
    fn new(c: &ScowColours) -> Self {
        let umber = Coat::new([0.40, 0.36, 0.28], 0.8);
        Self {
            wood: Coat::like(&c.oar),
            post: Coat::like(&c.post),
            pale: Coat::like(&c.crate_a),
            dark: Coat::like(&c.crate_b).shade(0.34),
            house: Coat::like(&c.house),
            iron: Coat::like(&c.iron),
            door: Coat::like(&c.door),
            blade: Coat::like(&c.blade),
            cream: stock::LIME.clear_of(Coat::like(&c.house), umber),
            board: stock::LIME.clear_of(Coat::like(&c.blade), umber),
            tyre: Coat::like(&c.tyre),
            rust: Coat::like(&c.rust),
            car: Coat::like(&c.car),
            cask: Coat::like(&c.cask),
            sheet: Coat::like(&c.sheet),
            tarp: Coat::like(&c.tarp),
            hay: [Coat::like(&c.hay_a), Coat::like(&c.hay_b)],
            drums: [
                Coat::like(&c.drums[0]),
                Coat::like(&c.drums[1]),
                Coat::like(&c.drums[2]),
            ],
        }
    }
}

/// The boat all the sizes in this folder were drawn on (m).
const DRAWN_AT: f32 = 2.7;

/// One scow as every part of her reads her.
struct Fit<'a> {
    hull: &'a HullProfile,
    c: &'a ScowColours,
    p: &'a Paints,
    house: &'a House,
    /// Her size over [`DRAWN_AT`].
    k: f32,
    kind: ScowKind,
    ornateness: OrnatenessTier,
    wear: WearTier,
}

impl Fit<'_> {
    /// Her timbers and her cloth, for what is loaded.
    fn kit(&self) -> loads::Kit {
        loads::Kit {
            wood: self.p.wood,
            pale: self.p.pale,
            dark: self.p.dark,
            cloth: stock::LIME,
        }
    }

    /// The top of the deck.
    fn deck(&self, x: f32, z: f32) -> bevy::math::Vec3 {
        bevy::math::Vec3::new(x, hull::deck_y(self.hull, z, x), z)
    }
}

/// The scow of a `kind`, dressed for the tiers `ctx` carries - what
/// [`Scow::build`] draws with the seed's own, and what the guards sweep every
/// load through.
pub(super) fn build_load(ctx: &PartCtx, hull: &HullProfile, kind: ScowKind) -> Generator {
    let c = scow_colours(ctx);
    let p = Paints::new(&c);
    let house = House::new(hull);
    let f = Fit {
        hull,
        c: &c,
        p: &p,
        house: &house,
        k: hull.loa / DRAWN_AT,
        kind,
        ornateness: ctx.ornateness,
        wear: ctx.wear,
    };
    let load = kind.load;
    let mut root = hull::root(hull, &c);
    let kids = &mut root.children;
    // A drawing is never cut in two, and past 16 KiB its end is lost: so four
    // of them, bound where they fit together.
    let [mut works, mut fittings, mut goods, mut wares] = std::array::from_fn(|_| Work::new());
    hull::skin(kids, hull, &c);
    hull::wales(&mut works, hull, p.dark);
    hull::decks(kids, hull, &c);
    let floor_y = hull::hold_floor(kids, hull, &c);
    hull::ribs(&mut works, &f, floor_y);
    hull::stern_board(&mut works, &f);
    hull::bow_board(&mut works, &f);
    house::deckhouse(kids, &mut fittings, &f);
    house::stovepipe(kids, &mut fittings, &f, lean(ctx.wear));
    gear::bitts(&mut fittings, &f);
    gear::pole(&mut fittings, &f);
    gear::fenders(&mut fittings, &f);
    if load.stern_wheel() {
        gear::paddle_wheel(kids, &mut fittings, &f);
    } else {
        gear::sweep_oar(&mut fittings, &f);
    }
    if load.fire_drum() {
        gear::brazier(kids, hull, &c);
    }
    let hold = Hold::new(hull, floor_y);
    let top = cargo::stow(&mut goods, &f, &hold);
    if ctx.wear != WearTier::Pristine {
        dressing::deck_patch(kids, hull, &c);
    }
    if ctx.wear == WearTier::Battered {
        dressing::roof_patch(kids, hull, &c, &house);
        dressing::tarp_over(kids, &mut works, &f, &hold, top);
    }
    if ctx.ornateness != OrnatenessTier::Plain {
        dressing::washing(&mut goods, &f, lean(ctx.wear));
    }
    trade::ply(&mut wares, &f);
    kids.extend(thrift(&[works, fittings], 12));
    kids.extend(thrift(&[goods, wares], 12));
    root
}

/// Whether the tiers pile a load a second course high.
fn piled(orn: OrnatenessTier) -> bool {
    orn != OrnatenessTier::Plain
}
