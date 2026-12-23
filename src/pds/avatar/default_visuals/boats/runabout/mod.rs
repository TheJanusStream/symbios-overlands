//! The runabout: a planing launch, the boat family's first craft under power
//! (#1372).
//!
//! Three variants over one idiom, picked by theme ([`RunaboutVariant`]): the
//! varnished coastal launch, the neon skimmer and the SportsRec power
//! catamaran. Each is a [`Launch`]: its own plan form, its planing
//! proportions over the shared blueprint, its cockpit stations and its build.
//! Every one is swept from ONE [`HullProfile`], built by
//! [`HullProfile::finless`]: a sheer that FALLS aft to a wide flat transom,
//! and a draft derived from the hull (she has no fin keel, and her hover is
//! a quarter of it). See [`hull`] for the polygon section that makes her
//! chines.
//!
//! On that hull she is fitted out as whoever keeps her would have her
//! ([`RunaboutKit`]): the launch in planked mahogany with pale caulking,
//! chrome and pleated hide; the skimmer in panels, smoked glass and lines of
//! light, with a shark's face, a deep-sea creature's or a rocket's paint
//! ([`Dress`]); the catamaran in non-skid with a trampoline between her bows
//! and paw prints up her deck. That trim is drawn with the pen of
//! [`craftwork`](super::super::craftwork), and her errand ([`errand`]) says
//! what is stowed aboard.
//!
//! The shape was agreed by render before any of this was written (#1359
//! rules 1, 12 and 14): `target/dump/vehicles2026-09/runabout/runabout.py`
//! is the python twin this module was ported from, node for node.

mod catamaran;
mod coastal;
mod dressing;
pub(super) mod errand;
mod hull;
mod skimmer;
mod stowage;
mod trim;

use crate::pds::avatar::parts::PartCtx;
use crate::pds::generator::Generator;
use crate::seeded_defaults::avatar::mood::Mood;
use crate::seeded_defaults::scene::ThemeArchetype;
use crate::seeded_defaults::{AvatarCharacter, BoatBlueprint, ParticleAura, RunaboutVariant};

use super::super::craftwork::{Coat, Work, stock, thrift};
use super::profile::{FinlessForm, HullProfile, SheerLaw};
use super::{BoatCraft, BoatFeel, BoatIdle, Propulsion, RunaboutColours, runabout_colours};
use errand::Errand;
use hull::{HULL_HOLLOW, line, sole_depth};

/// The boat the hand's measures in this folder were drawn on (m).
const DRAWN_AT: f32 = 2.8;

/// Whose face a skimmer wears.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Dress {
    /// Eyes, teeth, gills and a fin on her back.
    Shark,
    /// Something from very deep down: slit eyes, rows of lit spots, a whip
    /// of a tail with a lamp on it.
    Deep,
    /// A chequered band and two stripes, for a boat that has seen a launch
    /// pad.
    Rocket,
}

impl Dress {
    #[cfg(test)]
    pub(super) const ALL: [Self; 3] = [Self::Shark, Self::Deep, Self::Rocket];

    fn for_style(style: ThemeArchetype) -> Self {
        match style {
            ThemeArchetype::AlienOrganic | ThemeArchetype::AlienMonolithic => Self::Deep,
            ThemeArchetype::SpaceOutpost => Self::Rocket,
            _ => Self::Shark,
        }
    }
}

/// What her owner's theme and her seed put aboard her beyond the variant. A
/// named value, so that a guard can build any of them without finding a seed
/// that rolls it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct RunaboutKit {
    pub(super) mood: Mood,
    pub(super) dress: Dress,
    pub(super) errand: Errand,
}

impl RunaboutKit {
    pub(super) fn for_seed(seed: u64) -> Self {
        let style = AvatarCharacter::for_seed(seed).style;
        Self {
            mood: Mood::of(style),
            dress: Dress::for_style(style),
            errand: Errand::for_style(style, seed),
        }
    }
}

/// The coats of her drawings, off her livery.
struct Paints {
    hull: Coat,
    deck: Coat,
    /// Her benches' hide, and the one it goes in turn with.
    hide: Coat,
    cream: Coat,
    bright: Coat,
    /// Identity: her lines' accent, as paint and as light.
    accent: Coat,
    glow: Coat,
    wood: Coat,
    canvas: Coat,
}

impl Paints {
    fn new(c: &RunaboutColours) -> Self {
        let hide = Coat::like(&c.upholstery);
        let cream = Coat::new([0.80, 0.74, 0.60], 0.62);
        Self {
            hull: Coat::like(&c.topsides),
            deck: Coat::like(&c.deck),
            hide,
            cream: cream.clear_of(hide, hide.shade(0.45)),
            bright: Coat::like(&c.chrome),
            accent: Coat::like(&c.boot),
            glow: Coat::like(&c.glow),
            wood: Coat::like(&c.wheel),
            canvas: Coat::like(&c.canvas).clear_of(stock::LIME, Coat::like(&c.boot)),
        }
    }
}

/// One runabout as every part of her reads her.
struct Fit<'a> {
    hull: &'a HullProfile,
    c: &'a RunaboutColours,
    p: &'a Paints,
    ctx: &'a PartCtx,
    /// Her size over [`DRAWN_AT`].
    k: f32,
    kit: RunaboutKit,
}

/// Her drawings, by what is painted alike.
struct Pens {
    /// What is laid on her skin: the planks of a deck, or what a skimmer is
    /// got up as. A book of its own: with the fittings it would be a longer
    /// grammar than a record keeps of one.
    skin: Work,
    /// Chrome, seams and lines: what is fixed to the hull.
    trim: Work,
    /// Benches, dash and floor.
    cabin: Work,
    /// What she carries.
    goods: Work,
}

/// Every runabout's deck line: lowest at the transom, the rise gathering
/// forward as `(zf + 0.5)^1.6`, as a runabout's foredeck sweeps up to her
/// stem (#1372).
const FALLING: SheerLaw = SheerLaw::Falling { pow: 1.6 };

/// What makes a runabout variant: its plan form, its planing proportions,
/// and where its cockpit runs.
pub(super) struct LaunchForm {
    /// `(z fraction of LOA, half-beam fraction)` transom to stem.
    plan: &'static [(f32, f32)],
    planing: FinlessForm,
    /// The dash - the cockpit's forward end - as a fraction of the length.
    screen: f32,
    /// The cockpit's after end, likewise.
    cockpit_aft: f32,
}

impl LaunchForm {
    /// The cockpit's after and forward ends (m).
    fn cockpit(&self, hull: &HullProfile) -> (f32, f32) {
        (self.cockpit_aft * hull.loa, self.screen * hull.loa)
    }
}

/// One runabout variant.
trait Launch {
    fn form(&self) -> &'static LaunchForm;

    /// Draw her into the root's children, in true metres, bow `+Z`.
    /// Her drawings go through the pens, and are bound when she is whole.
    fn build(&self, kids: &mut Vec<Generator>, w: &mut Pens, f: &Fit);

    /// Her overall beam (m) - what her collider is as wide as.
    fn overall_beam(&self, hull: &HullProfile) -> f32 {
        2.0 * hull.half_beam
    }

    /// The structural root. `apply_travel_pose` OVERWRITES the root's
    /// translation, so whatever the root is sits at the waterline centre -
    /// which on a bored monohull is the void under her sole. So the root is a
    /// SPINE, whose points are its own: here an engine bed from the shell's
    /// inner bottom up to the sole, honestly touching both.
    fn root(&self, hull: &HullProfile, c: &RunaboutColours) -> Generator {
        let l = hull.loa;
        let (za, zf) = self.form().cockpit(hull);
        let zm = (za + zf) * 0.5;
        let sole = hull.sheer_z(zm) - sole_depth(hull);
        let bottom = hull.sheer_z(zm) - hull.half_beam_at(zm) * hull.section * HULL_HOLLOW;
        line(
            &[
                ([0.0, bottom - l * 0.006, zm], l * 0.02),
                ([0.0, sole, zm], l * 0.02),
            ],
            6,
            &c.interior,
        )
    }
}

/// The builder for a variant.
fn launch(v: RunaboutVariant) -> &'static dyn Launch {
    match v {
        RunaboutVariant::Coastal => &coastal::Coastal,
        RunaboutVariant::Skimmer => &skimmer::Skimmer,
        RunaboutVariant::Catamaran => &catamaran::Catamaran,
    }
}

pub(super) struct Runabout;

impl BoatCraft for Runabout {
    fn profile(&self, bp: &BoatBlueprint, seed: u64) -> HullProfile {
        profile_of(bp, RunaboutVariant::for_seed(seed))
    }

    fn build(&self, ctx: &PartCtx, hull: &HullProfile) -> Generator {
        build_variant(
            ctx,
            hull,
            RunaboutVariant::for_seed(ctx.seed),
            RunaboutKit::for_seed(ctx.seed),
        )
    }

    fn feel(&self) -> BoatFeel {
        // #1381's sweep, agreed by the owner on 2026-09-20. Her straight
        // line was right and is untouched: 46.9 km/h, the fastest thing on
        // the water here, 90% of it in 2.31 s. What moved is the turn. At
        // 160.1 deg/s a planing mahogany runabout was spinning on the spot -
        // a full revolution every 2.2 seconds at thirteen metres a second -
        // and a planing hull CARVES. turn_accel 10.0 -> 7.0 and
        // angular_damping 4.0 -> 4.5 give 99.8 deg/s and a circle of 15.0 m
        // = 4.8 of her own 3.14 m, the widest arc of any boat.
        BoatFeel {
            mass_factor: 2.4,
            drive_accel: 13.0,
            turn_accel: 7.0,
            linear_damping: 1.0,
            angular_damping: 4.5,
        }
    }

    fn idle(&self) -> BoatIdle {
        // Light and lively, but a planing hull sits FLAT: her list is barely
        // over the sloop's while her heave is under it. 14-68 mm of heave,
        // 1.1-5.5 degrees of list.
        BoatIdle {
            heave: 0.9,
            list: 1.1,
        }
    }

    fn fx_mount(&self, aura: ParticleAura, hull: &HullProfile, _seed: u64) -> [f32; 3] {
        match aura {
            // Wake and steam leave the after end of the wetted length just
            // under the surface - which on a planing hull is the transom
            // itself, immersed, and on the catamaran the tunnel between her
            // transoms.
            ParticleAura::Steam | ParticleAura::Wake => {
                [0.0, -hull.draft * 0.12, hull.waterline().0]
            }
            // A flourish rises over the cockpit.
            _ => {
                let [x, y, z] = hull.deck_at(-0.08);
                [x, y + hull.freeboard * 1.2, z]
            }
        }
    }

    fn propulsion(&self) -> Propulsion {
        // A launch under power: the family's engine note (#1383).
        Propulsion::Engine
    }

    fn overall_beam(&self, hull: &HullProfile, seed: u64) -> f32 {
        launch(RunaboutVariant::for_seed(seed)).overall_beam(hull)
    }
}

/// The runabout's hull for a blueprint on a named variant.
pub(super) fn profile_of(bp: &BoatBlueprint, v: RunaboutVariant) -> HullProfile {
    let form = launch(v).form();
    HullProfile::finless(bp, &form.planing, form.plan)
}

/// How many coats all of her drawings may bring: a coat is a draw.
const MOST_COATS: usize = 12;

/// The runabout on a named variant, dressed for the tiers `ctx` carries -
/// what [`Runabout::build`] draws with the seed's own variant, and what the
/// guards sweep every variant through.
pub(super) fn build_variant(
    ctx: &PartCtx,
    hull: &HullProfile,
    v: RunaboutVariant,
    kit: RunaboutKit,
) -> Generator {
    let c = runabout_colours(ctx, v);
    let p = Paints::new(&c);
    let l = launch(v);
    let mut root = l.root(hull, &c);
    let [skin, trim, cabin, goods] = std::array::from_fn(|_| Work::new());
    let mut pens = Pens {
        skin,
        trim,
        cabin,
        goods,
    };
    let f = Fit {
        hull,
        c: &c,
        p: &p,
        ctx,
        k: hull.loa / DRAWN_AT,
        kit,
    };
    l.build(&mut root.children, &mut pens, &f);
    let drawn = [pens.skin, pens.trim, pens.cabin, pens.goods];
    root.children.extend(thrift(&drawn, MOST_COATS));
    root
}

#[cfg(test)]
pub(super) fn overall_beam_of(hull: &HullProfile, v: RunaboutVariant) -> f32 {
    launch(v).overall_beam(hull)
}

/// Half-width of a single hull's OUTER skin at `depth` under the sheer at
/// `z` - what nothing inside her may stand out past (#1655).
#[cfg(test)]
pub(super) fn skin_half_width(hull: &HullProfile, z: f32, depth: f32) -> f32 {
    hull::inner_half_width(hull, z, depth, 1.0)
}
