//! The longship: a wide, shallow, keel-less DOUBLE-ENDER under one square
//! sail, with a row of shields along her gunwale - the boat of the Norse,
//! medieval, fae and classical themes (#1369), and the last craft type in
//! either family to be built.
//!
//! Two variants by THEME ([`LongshipVariant`]): the LONGSHIP everywhere but
//! AncientClassical, and the GALLEY there - the same hull with a bronze beak
//! at her forefoot and a bank of oars shipped along her gunwale, which is
//! what makes a galley read as one at 12 m.
//!
//! Her hull is swept from ONE [`HullProfile`], built by
//! [`HullProfile::finless`] on her own [`SheerLaw::Crescent`] - the fifth
//! law, and the first whose low point is amidships, because a double-ender's
//! two ends rise EQUALLY and no pair of factors on two independently
//! jittered blueprint sheers can hold that.
//!
//! - [`hull`]: her clinker planking, her open inside and the shield row.
//! - [`posts`]: the carved stem and stern, by whose shore she is from.
//! - [`rig`]: the mast the air-draft cap holds by construction, the great
//!   square sail with what is painted on it, and the vane.
//! - [`dressing`]: the steering oar that IS her draft, the crew's tent, the
//!   galley's ram and oars.
//! - [`stowage`]: what she carries on her voyage.
//!
//! What is swept - planking, posts, spars, sail - is a prim each; all the
//! rest is drawn with the pen of [`craftwork`](super::super::craftwork) and
//! bound into a few parts by what shares its coats.

mod dressing;
mod hull;
mod posts;
mod rig;
mod stowage;

use crate::pds::avatar::parts::PartCtx;
use crate::pds::generator::Generator;
use crate::pds::texture::SovereignMaterialSettings;
use crate::seeded_defaults::avatar::character::AvatarCharacter;
use crate::seeded_defaults::scene::ThemeArchetype;
use crate::seeded_defaults::{
    BoatBlueprint, LongshipVariant, OrnatenessTier, ParticleAura, WearTier,
};

use super::super::craftwork::planked::Skin;
use super::super::craftwork::{Coat, Grain, Work, stock, thrift};
use super::profile::{FinlessForm, HullProfile, SheerLaw};
use super::{BoatCraft, BoatFeel, BoatIdle, LongshipColours, Propulsion, longship_colours};
pub(super) use stowage::Voyage;

/// Her plan form, `(z fraction of LOA, half-beam fraction)` stern post to
/// stem. SYMMETRIC, and fine at BOTH ends: a double-ender has no transom at
/// all, and the plan is what says so before the sheer does.
const PLAN: &[(f32, f32)] = &[
    (-0.500, 0.060),
    (-0.445, 0.330),
    (-0.370, 0.620),
    (-0.255, 0.860),
    (-0.120, 0.985),
    (0.000, 1.000),
    (0.120, 0.985),
    (0.255, 0.860),
    (0.370, 0.620),
    (0.445, 0.330),
    (0.500, 0.060),
];

/// Her proportions over the shared blueprint: narrow (an L:B of 4.6 to 5.4
/// against the blueprint's 3.2 to 3.8), LOW in the waist - her freeboard
/// amidships is about 0.04 L, against the junk's 0.08, which is what a
/// longship's is - a shallow round bilge, and her two ends rising equally on
/// [`SheerLaw::Crescent`].
///
/// `stern_rise` is the same 2.0 as `bow_rise` and is never read: Crescent
/// takes one rise from `bow_rise` and lays it at both ends. See
/// [`FinlessForm::stern_rise`].
///
/// Her allowance is the STEERING OAR, whose blade foot is her draft.
const FORM: FinlessForm = FinlessForm {
    beam: 0.700,
    freeboard: 0.375,
    bow_rise: 2.00,
    stern_rise: 2.00,
    section: 0.800,
    allowance: 0.018,
    sheer: SheerLaw::Crescent,
};

pub(super) struct Longship;

impl BoatCraft for Longship {
    fn profile(&self, bp: &BoatBlueprint, _seed: u64) -> HullProfile {
        profile_of(bp)
    }

    fn build(&self, ctx: &PartCtx, hull: &HullProfile) -> Generator {
        build_tiered(ctx, hull, LongshipKind::for_seed(ctx.seed))
    }

    fn feel(&self) -> BoatFeel {
        // #1381's sweep, agreed by the owner on 2026-09-20. The straight
        // line is the placeholder's and was right: she is the fastest hull
        // in the fleet under oar or sail, 25.3 km/h to the sloop's 21.7,
        // reached in 1.66 s. What moved is the TURN - a long shallow
        // keel-less hull skids, and at 133 deg/s she was out-turning a
        // keelboat. turn_accel 7.5 -> 5.0 and angular_damping 5.5 -> 6.5
        // give 75.2 deg/s and a circle of 10.7 m = 4.1 of her own lengths,
        // against the sloop's 2.4: she out-runs a yacht and loses to her in
        // a turn, which is the whole of what the hull says.
        BoatFeel {
            mass_factor: 3.6,
            drive_accel: 9.8,
            turn_accel: 5.0,
            linear_damping: 1.4,
            angular_damping: 6.5,
        }
    }

    fn idle(&self) -> BoatIdle {
        // Long, shallow and keel-less: she rolls freely, and she is the only
        // hull in the fleet that both heaves and lists MORE than the sloop.
        // 18-90 mm of heave, 1.4-7.0 degrees of list.
        BoatIdle {
            heave: 1.2,
            list: 1.4,
        }
    }

    fn fx_mount(&self, aura: ParticleAura, hull: &HullProfile, _seed: u64) -> [f32; 3] {
        match aura {
            // The sloop's rule, and 59 of her 75 seeds carry it: the after
            // end of the wetted length, just under the surface.
            ParticleAura::Wake => [0.0, -hull.draft * 0.22, hull.waterline().0],
            // A flourish needs a mount and may never be inside a volume
            // (#1367). On an OPEN boat under a square sail the one place
            // that is neither inside her shell nor under her cloth is over
            // her masthead, so it rises there. Nothing the tiers move is
            // read, so this mount reads no seed.
            _ => {
                let r = rig::Rig::new(hull);
                [0.0, r.top + hull.loa * 0.030, r.step_z]
            }
        }
    }

    fn propulsion(&self) -> Propulsion {
        // She SAILS (#1369 Q-J). Not a drive of her own: on 59 of her 75
        // seeds her oars are not drawn at all, so a rowing beat would be a
        // drive nobody can see - and `propulsion` is per CRAFT, not per
        // variant, so the galley's bank cannot buy a rowed voice for the
        // longship. The junk earned `Battened` because her battens are drawn
        // on every junk.
        Propulsion::Sail
    }

    fn overall_beam(&self, hull: &HullProfile, seed: u64) -> f32 {
        overall_beam_of(hull, LongshipVariant::for_seed(seed))
    }
}

/// Whose ship she is: the four themes she is at home on, each of which cuts
/// her posts, paints her shields and her sail and loads her its own way.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Folk {
    /// Nordic: a serpent on the stem, a wyrm on the sail.
    Norse,
    /// Fantasy: a crowned swan, a stag's head.
    Fey,
    /// Medieval: a ram, three gables.
    Knightly,
    /// AncientClassical: the galley, with a volute, an aphlaston and a sun.
    Classical,
}

impl Folk {
    #[cfg(test)]
    pub(super) const ALL: [Self; 4] = [Self::Norse, Self::Fey, Self::Knightly, Self::Classical];

    /// Total over every theme, as [`LongshipVariant::for_style`] is; from a
    /// longship seed only her four are reached.
    fn of(style: ThemeArchetype) -> Self {
        match style {
            ThemeArchetype::AncientClassical => Self::Classical,
            ThemeArchetype::Fantasy => Self::Fey,
            ThemeArchetype::Nordic => Self::Norse,
            _ => Self::Knightly,
        }
    }

    /// The variant this folk builds: the classical one the galley.
    pub(super) fn variant(self) -> LongshipVariant {
        match self {
            Self::Classical => LongshipVariant::Galley,
            _ => LongshipVariant::Longship,
        }
    }
}

/// What a longship's SEED decides about her, as against what her tiers dress
/// her in: whose she is, and the voyage she is on.
///
/// Carried as a value so that the guards can build any of them without
/// finding a seed that rolls it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct LongshipKind {
    pub(super) folk: Folk,
    pub(super) voyage: Voyage,
}

impl LongshipKind {
    pub(super) fn for_seed(seed: u64) -> Self {
        let folk = Folk::of(AvatarCharacter::for_seed(seed).style);
        Self {
            folk,
            voyage: Voyage::for_folk(folk, seed),
        }
    }

    /// A label for a guard's failure message.
    #[cfg(test)]
    pub(super) fn label(self) -> String {
        format!(
            "{} {:?}, {:?}",
            self.folk.variant().label(),
            self.folk,
            self.voyage
        )
    }
}

/// The longship's hull for a blueprint.
pub(super) fn profile_of(bp: &BoatBlueprint) -> HullProfile {
    HullProfile::finless(bp, &FORM, PLAN)
}

/// What stands outboard of her sheer (m), which her collider is as wide as.
///
/// The SHIELDS hang on the gunwale and stand a shield's thickness proud on
/// every longship; a galley's SHIPPED oar stands its blade well outboard of
/// that, and is the wider answer wherever she carries them.
pub(super) fn overall_beam_of(hull: &HullProfile, v: LongshipVariant) -> f32 {
    let l = hull.loa;
    let out = (hull.half_beam + l * 0.010).max(match v {
        LongshipVariant::Galley => hull.half_beam + l * 0.115,
        LongshipVariant::Longship => hull.half_beam,
    });
    2.0 * out
}

/// Her lowest point (m, under her waterline): the steering oar's blade foot.
#[cfg(test)]
pub(super) fn blade_foot(hull: &HullProfile) -> f32 {
    dressing::blade_foot(hull)
}

/// The height her rig is resolved to (m, over her waterline).
#[cfg(test)]
pub(super) fn top_of_rig(hull: &HullProfile) -> f32 {
    rig::top_of_rig(hull)
}

/// Whether the air-draft cap clamped this hull's mast.
#[cfg(test)]
pub(super) fn mast_is_capped(hull: &HullProfile) -> bool {
    rig::mast_is_capped(hull)
}

/// The coats of her drawings, off her livery.
struct Paints {
    /// Her timbers: spars and oars, scrubbed boards, dark fittings.
    oak: Coat,
    pale: Coat,
    dark: Coat,
    /// Standing rigging, tarred, what runs through her blocks, and her nails
    /// and bosses.
    tar: Coat,
    rope: Coat,
    iron: Coat,
    /// A shield's first colour, the one that goes with it, and bare timber.
    shield: Coat,
    other: Coat,
    bare: Coat,
    /// Carving picked out: gold leaf on the grandest, ochre on the rest.
    gilt: Coat,
    bronze: Coat,
    horn: Coat,
    eye: Coat,
    /// The tent's wool and its stripes, the sail's figure and its patches.
    tent: Coat,
    stripe: Coat,
    mark: Coat,
    patches: [Coat; 2],
    fur: Coat,
    /// What a ram's head and a swan's neck are carved of.
    carved: SovereignMaterialSettings,
    feather: SovereignMaterialSettings,
}

impl Paints {
    fn new(c: &LongshipColours, ornateness: OrnatenessTier) -> Self {
        let oak = Coat::like(&c.oar);
        let dark = Coat::new([0.115, 0.075, 0.045], 0.85);
        let shield = Coat::like(&c.shield);
        // A patch is cut from another cloth, not from paper: some of the
        // sail's own colour is in it.
        let sail = Coat::like(&c.sail);
        let mended = |m: &SovereignMaterialSettings, by: f32| {
            let of = Coat::like(m).rgb();
            Coat::new(
                std::array::from_fn(|i| sail.rgb()[i] * (1.0 - by) * 0.86 + of[i] * by),
                0.95,
            )
        };
        Self {
            oak,
            pale: oak.shade(1.45),
            dark,
            tar: Coat::new([0.075, 0.060, 0.050], 0.95),
            rope: Coat::like(&c.rope),
            iron: Coat::like(&c.iron),
            shield,
            other: stock::LIME.clear_of(shield, dark),
            bare: Coat::like(&c.bare),
            gilt: if ornateness == OrnatenessTier::Ornate {
                stock::BRASS
            } else {
                Coat::new([0.66, 0.41, 0.10], 0.75)
            },
            bronze: Coat::metal([0.62, 0.36, 0.15], 0.38, 0.6),
            horn: Coat::like(&c.horn),
            eye: Coat::like(&c.eye),
            tent: Coat::like(&c.tent),
            stripe: Coat::like(&c.stripe),
            mark: Coat::like(&c.stripe),
            patches: [mended(&c.patch, 0.45), mended(&c.stripe, 0.35)],
            fur: Coat::new([0.30, 0.17, 0.085], 0.95),
            carved: Grain::Wood.over(oak.shade(1.25).into(), 9.0, 90.0),
            feather: Coat::new([0.86, 0.85, 0.81], 0.75).into(),
        }
    }
}

/// The boat all the sizes in this folder were drawn on (m), as the sloop's.
const DRAWN_AT: f32 = 2.9;

/// One longship as every part of her reads her.
struct Fit<'a> {
    hull: &'a HullProfile,
    skin: Skin,
    c: &'a LongshipColours,
    p: &'a Paints,
    /// Her size over [`DRAWN_AT`].
    k: f32,
    kind: LongshipKind,
    ornateness: OrnatenessTier,
    wear: WearTier,
    seed: u64,
}

/// The longship dressed for the tiers `ctx` carries, as `kind` says - what
/// [`Longship::build`] draws with the seed's own, and what the guards sweep
/// every tier and every folk through.
pub(super) fn build_tiered(ctx: &PartCtx, hull: &HullProfile, kind: LongshipKind) -> Generator {
    let c = longship_colours(ctx);
    let p = Paints::new(&c, ctx.ornateness);
    let f = Fit {
        hull,
        skin: hull::skin(hull),
        c: &c,
        p: &p,
        k: hull.loa / DRAWN_AT,
        kind,
        ornateness: ctx.ornateness,
        wear: ctx.wear,
        seed: ctx.seed,
    };
    let r = rig::Rig::new(hull);
    let mut root = hull::root(hull, &c);
    let kids = &mut root.children;
    hull::shell(kids, &f);
    let (mut fittings, mut aloft) = (Work::new(), Work::new());
    let (mut row, mut goods) = (Work::new(), Work::new());

    posts::posts(kids, &mut fittings, &f);
    let cloth = rig::rig(kids, &mut aloft, &f, &r);
    rig::figure(&mut aloft, &f, &cloth);
    rig::patches(&mut aloft, &f, &cloth);
    dressing::steering_oar(kids, &mut fittings, &f);
    if kind.folk.variant() == LongshipVariant::Galley {
        dressing::ram(kids, &mut fittings, &f);
        dressing::oars(&mut row, &f);
        posts::bow_eyes(&mut row, &f);
    }
    hull::shields(&mut row, &f);
    hull::rivets(&mut row, &f);
    let tented = ctx.ornateness != OrnatenessTier::Plain;
    let mut taken = vec![stowage::HOLD, [-0.01, 0.05]];
    if tented {
        taken.push(dressing::TENT);
    }
    hull::frames(&mut goods, &f, &taken);
    dressing::tent(&mut goods, &f);
    stowage::stow(&mut goods, &f, &r);
    kids.extend(thrift(&[aloft, fittings], 13));
    kids.extend(thrift(&[row, goods], 14));
    root
}
