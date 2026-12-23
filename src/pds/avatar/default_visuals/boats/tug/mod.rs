//! The steam tug: a harbour tug with a tall raked funnel over her works
//! forward and a low towing deck aft - the boat of the themes with a boiler
//! in them, and the family's first craft under steam (#1370).
//!
//! One hull, one set of works - the engine casing, the wheelhouse and the
//! funnel, read off one [`Works`] - and what she works at, picked by theme
//! ([`TugVariant`]): the towing gear, or a harbour tender's cargo derrick
//! over the same deck. The hull is swept from ONE [`HullProfile`], built by
//! [`HullProfile::finless`] on the sloop's own [`SheerLaw::Spring`] - a low
//! working deck aft and a bow springing hard to a plumb stem - over a round
//! bilge. See [`hull`] for the bored shell whose own wall is her bulwark, and
//! for the two wedges that are her forefoot and her stem.
//!
//! The shape was agreed by render before any of this was written (#1359
//! rules 1, 12 and 14): `target/dump/vehicles2026-09/tug/tug.py` is the
//! python twin this module was ported from, node for node.

//!
//! # Drawn, since the vehicles' second round
//!
//! She was a toy: right in outline, bare everywhere. The hull, the casing,
//! the funnel and what turns or is swept are prims still; her plates and
//! rivets, the wheelhouse one can see into, the brass on her funnel, the
//! fenders woven of rope, the gear on her after deck and what lies on it are
//! drawn with the pen of [`craftwork`](super::super::craftwork). Her errand
//! ([`stowage`]) says what the deck is loaded with.

mod dressing;
pub(super) mod errand;
mod gear;
mod hull;
mod stowage;
mod works;

use crate::pds::avatar::parts::PartCtx;
use crate::pds::generator::Generator;
use crate::seeded_defaults::avatar::mood::Mood;
use crate::seeded_defaults::{
    AvatarCharacter, BoatBlueprint, OrnatenessTier, ParticleAura, TugVariant, WearTier,
};

use super::super::craftwork::planked::Skin;
use super::super::craftwork::{Coat, Work, stock, thrift};
use super::profile::{FinlessForm, HullProfile, SheerLaw};
use super::shape::{hull_path, underbody};
use super::{BoatCraft, BoatFeel, BoatIdle, Propulsion, TugColours, tug_colours};
use errand::Errand;
use works::Works;

/// The tug's plan form, `(z fraction of LOA, half-beam fraction)` transom to
/// stem: a rounded counter aft, a short parallel body, and a full bow closing
/// to a plumb stem.
const PLAN: &[(f32, f32)] = &[
    (-0.500, 0.50),
    (-0.475, 0.70),
    (-0.440, 0.82),
    (-0.380, 0.92),
    (-0.280, 0.98),
    (-0.140, 1.00),
    (0.000, 1.00),
    (0.120, 0.97),
    (0.230, 0.90),
    (0.320, 0.79),
    (0.400, 0.62),
    (0.460, 0.40),
    (0.500, 0.08),
];

/// Her proportions over the shared blueprint, on the sloop's Spring law and
/// no sheer of her own: a low working deck aft (0.07-0.08 of her length at
/// the sheer's low point) and a bow springing to about 0.17 of it, a round
/// bilge whose `section` is exactly her depth per half-beam (see [`hull`]),
/// and the keel she drags as the allowance under her canoe body.
const FORM: FinlessForm = FinlessForm {
    beam: 1.06,
    freeboard: 0.70,
    bow_rise: 1.60,
    stern_rise: 0.60,
    section: 1.00,
    allowance: 0.028,
    sheer: SheerLaw::Spring,
};

/// A tyre fender's radius and width, as fractions of the length. The tyres
/// hang outboard of the sheer, so her overall beam is theirs.
const TYRE_R: f32 = 0.028;
const TYRE_W: f32 = 0.013;

pub(super) struct Tug;

impl BoatCraft for Tug {
    fn profile(&self, bp: &BoatBlueprint, _seed: u64) -> HullProfile {
        profile_of(bp)
    }

    fn build(&self, ctx: &PartCtx, hull: &HullProfile) -> Generator {
        build_variant(
            ctx,
            hull,
            TugVariant::for_seed(ctx.seed),
            TugKit::for_seed(ctx.seed),
        )
    }

    fn feel(&self) -> BoatFeel {
        // #1381's sweep, agreed by the owner on 2026-09-20. She carried the
        // poled scow's tuple bit for bit until here, which is the thing this
        // fixes: a harbour tug has the bollard pull of a craft five times her
        // size and a screw right under her rudder, so she shoves hard and is
        // famously handy, while her hull speed caps her at about seven knots.
        // Measured: 12.8 km/h (3.56 m/s = 6.9 knots), 90% of it in 0.97 s,
        // 59.4 deg/s, round in 6.9 m = 2.4 of her own 2.88 m.
        //
        // 2.4 lengths is the SLOOP's circle, and that is deliberate - a tug
        // that turns like a barge is what was wrong. Nothing else in the
        // fleet turns in fewer.
        BoatFeel {
            mass_factor: 8.0,
            drive_accel: 8.5,
            turn_accel: 5.5,
            linear_damping: 2.4,
            angular_damping: 7.0,
        }
    }

    fn idle(&self) -> BoatIdle {
        // Heavy and stiff: the least lively hull afloat, and the one whose
        // own wash should move her less than anything else's. 9-45 mm of
        // heave, 0.5-2.5 degrees of list.
        BoatIdle {
            heave: 0.6,
            list: 0.5,
        }
    }

    fn fx_mount(&self, aura: ParticleAura, hull: &HullProfile, _seed: u64) -> [f32; 3] {
        let works = Works::new(hull);
        match aura {
            // Steam - her own, or the wake her boiler promotes (#1370) - and a
            // wood-fired stack's embers leave the funnel's mouth: the point
            // the funnel's own placement gives at its full height, rake
            // included. Nothing on her funnel moves with the tiers, so this
            // mount reads no seed.
            ParticleAura::Steam | ParticleAura::Embers => works.mouth(),
            // A wake - which a drawn tug never trails, but the mount is total
            // - leaves the after end of the wetted length just under the
            // surface, the sloop's rule.
            ParticleAura::Wake => [0.0, -hull.draft * 0.12, hull.waterline().0],
            // A flourish rises over the wheelhouse roof.
            _ => [
                0.0,
                works.wtop + hull.freeboard * 0.6,
                works.wheelhouse_zm(),
            ],
        }
    }

    fn propulsion(&self) -> Propulsion {
        Propulsion::Steam
    }

    fn overall_beam(&self, hull: &HullProfile, _seed: u64) -> f32 {
        // The tyre fenders hang outboard of the sheer.
        2.0 * (hull.half_beam + hull.loa * TYRE_W)
    }
}

/// The tug's hull for a blueprint.
pub(super) fn profile_of(bp: &BoatBlueprint) -> HullProfile {
    HullProfile::finless(bp, &FORM, PLAN)
}

/// Her funnel's mouth, where her steam or her embers leave it.
#[cfg(test)]
pub(super) fn funnel_mouth(hull: &HullProfile) -> [f32; 3] {
    Works::new(hull).mouth()
}

/// What her owner's theme and her seed put aboard her beyond the variant. A
/// named value, so that a guard can build any of them without finding a seed
/// that rolls it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct TugKit {
    pub(super) mood: Mood,
    pub(super) errand: Errand,
}

impl TugKit {
    fn for_seed(seed: u64) -> Self {
        let style = AvatarCharacter::for_seed(seed).style;
        Self {
            mood: Mood::of(style),
            errand: Errand::for_style(style, seed),
        }
    }
}

/// The coats of her drawings, off her livery.
struct Paints {
    hull: Coat,
    house: Coat,
    roof: Coat,
    /// Joinery: sills, posts, sashes, the wheel.
    wood: Coat,
    brass: Coat,
    glass: Coat,
    /// Identity: the pennant's and the funnel band's accent.
    accent: Coat,
    /// Her figure on the funnel: brass, or pale where brass would be lost.
    figure: Coat,
    tyre: Coat,
    cargo: Coat,
    derrick: Coat,
}

impl Paints {
    fn new(c: &TugColours) -> Self {
        let funnel = Coat::like(&c.funnel);
        let house = Coat::like(&c.house);
        let wood = Coat::new([0.34, 0.165, 0.070], 0.55);
        Self {
            hull: Coat::like(&c.hull),
            house,
            roof: Coat::like(&c.roof),
            wood: wood.clear_of(house, wood.shade(1.7)),
            brass: stock::BRASS,
            glass: Coat::like(&c.window),
            accent: Coat::like(&c.band),
            figure: stock::BRASS.clear_of(funnel, stock::SHADE),
            tyre: Coat::like(&c.tyre),
            cargo: Coat::like(&c.cargo),
            derrick: Coat::like(&c.derrick),
        }
    }
}

/// The boat the hand's measures in this folder were drawn on (m).
const DRAWN_AT: f32 = 2.9;

/// One tug as every part of her reads her.
struct Fit<'a> {
    hull: &'a HullProfile,
    c: &'a TugColours,
    p: &'a Paints,
    works: Works,
    /// The topsides as they are drawn.
    skin: Skin,
    /// Her size over [`DRAWN_AT`].
    k: f32,
    kit: TugKit,
    variant: TugVariant,
    ornateness: OrnatenessTier,
}

/// How many coats all of her drawings may bring: a coat is a draw.
const MOST_COATS: usize = 22;

/// The tug working as `variant` under a named kit, dressed for the tiers
/// `ctx` carries - what [`Tug::build`] draws with the seed's own, and what
/// the guards sweep every variant through.
pub(super) fn build_variant(
    ctx: &PartCtx,
    hull: &HullProfile,
    variant: TugVariant,
    kit: TugKit,
) -> Generator {
    let c = tug_colours(ctx);
    let p = Paints::new(&c);
    let f = Fit {
        hull,
        c: &c,
        p: &p,
        works: Works::new(hull),
        skin: Skin::new(&hull_path(hull, 1.0, 0.0, None), hull.section),
        k: hull.loa / DRAWN_AT,
        kit,
        variant,
        ornateness: ctx.ornateness,
    };
    let battered = ctx.wear == WearTier::Battered;
    let adorned = ctx.ornateness != OrnatenessTier::Plain;
    let mut root = hull::root(hull, &c);
    let kids = &mut root.children;
    let [mut iron, mut house, mut brass, mut deck] = std::array::from_fn(|_| Work::new());
    hull::skin(kids, hull, &c);
    hull::deck(kids, hull, &c);
    hull::keel(kids, hull, &c);
    underbody(kids, hull, &c.antifoul, &c.bronze, 0.0, true);
    hull::plating(&mut iron, &f);
    gear::bitts(&mut iron, &f);
    gear::puddings(&mut iron, &f);
    gear::tyres(&mut iron, &f, battered);
    works::casing(kids, hull, &c, &f.works);
    works::casing_trim(&mut house, &f, !adorned);
    works::wheelhouse(kids, &mut house, &f);
    works::funnel(kids, hull, &c, &f.works, ctx.wear);
    works::funnel_trim(&mut brass, &f);
    match variant {
        TugVariant::Towing => {
            gear::hook(&mut iron, &f);
            gear::arches(&mut iron, &f, battered);
        }
        TugVariant::Derrick => gear::derrick(&mut deck, &f),
    }
    if adorned {
        dressing::boat(kids, hull, &c, &f.works, battered);
        dressing::boat_trim(&mut brass, &f);
        dressing::vents(kids, hull, &c, &f.works);
        dressing::vent_mouths(&mut brass, &f);
    }
    if ctx.ornateness == OrnatenessTier::Ornate {
        dressing::signal_mast(kids, hull, &c, &f.works);
        dressing::hoist(kids, &mut brass, &f);
        if variant.tows() {
            gear::hawser(&mut deck, &f);
        }
    }
    if ctx.wear != WearTier::Pristine {
        dressing::deck_patch(kids, hull, &c);
    }
    stowage::stow(&mut deck, &f);
    kids.extend(thrift(&[iron, house, brass, deck], MOST_COATS));
    root
}
