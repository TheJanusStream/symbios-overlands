//! The cyclecar: a three-wheeled teardrop pod with its cabin in its own
//! shell, the light machine of the neon themes and the campus (#1376).
//!
//! A TADPOLE: two wheels in front on swept stub axles, and the pod tapering
//! aft onto ONE wheel on the centreline under a spat, carried by a trailing
//! fork - the Morgan's layout, and the one that makes her wheel count
//! legible from the chase camera, which looks at the single spatted wheel
//! with the pair out wide at the far end. She is one machine on all four of
//! her themes: the finish speaks for the theme, lighting her rims and her
//! accent strip on a luminous kit.
//!
//! [`pod`] draws the hull and its decks, the canopy, what is under it and the
//! lamps; [`running_gear`] the stub axles, the fork, the spat and the wheels;
//! [`dressing`] the ladder of secondary masses by ornateness and wear, and
//! what each theme's [`Dress`] works into her skin; and [`stowage`] what she
//! carries on her [`Errand`](errand::Errand).
//!
//! # The plan idiom, for a pod
//!
//! The family's [`BodyPlan`] fits her with no new field. She is ONE full
//! barrel swept over the plan's own stations, so crown and sill are the
//! pod's own top and bottom, and by the plan's coupling of depth to width
//! the pod narrows AND drops aft - the teardrop for free. The pod IS the
//! cabin, so its crown stands at the blueprint's HEIGHT (the roadster's
//! screen top), not its beltline: the blueprint is copied with the beltline
//! raised to the height, and the DATUM - the pod's widest section, where its
//! flank is upright - falls out of the plan as `height - depth` over the
//! ground. The root is a hidden hub on the datum, buried in the barrel (the
//! roadster's idiom). Two [`Axle`] rows, the rear one `paired: false`: the
//! first built type with a single wheel, which [`BodyPlan::wheels`] has
//! always emitted on the centreline.
//!
//! # A canopy one can see into
//!
//! She was a closed barrel with sectors of light laid on it for windows, and
//! read as a pill. The upper half of the barrel now stops at either end of
//! the well ([`CANOPY`]) and a frame of bows and rails goes on over the same
//! stations, with the seat, the dash and whatever rides in the back window
//! under it. Glass does not come into it: a pane is a streak of sky.
//!
mod dressing;
pub(super) mod errand;
mod pod;
mod running_gear;
mod stowage;

use std::f32::consts::FRAC_PI_2;

use bevy::math::{Quat, Vec3};

use crate::pds::avatar::livery::{CyclecarColours, cyclecar_colours};
use crate::pds::avatar::parts::PartCtx;
use crate::pds::generator::Generator;
use crate::seeded_defaults::{
    AvatarCharacter, OrnatenessTier, ParticleAura, SkiffBlueprint, ThemeArchetype, WearTier,
};

use super::super::Propulsion;
use super::super::common::{cuboid, id_quat, prim, quat_x};
use super::super::craftwork::machine_loads::TAN;
use super::super::craftwork::planked::Skin;
use super::super::craftwork::{Coat, Work, stock, thrift};
use super::plan::{Axle, BodyPlan};
// The family's shape vocabulary, imported here so each part's
// `use super::{line, ..}` resolves.
use super::shape::{FAIRING_CLEAR, FAIRING_DROP, fairing, solid};
use super::{SkiffCraft, SkiffFeel, SkiffIdle, dim};

/// The pod's depth per unit half-width - see [`BodyPlan::section`]. A little
/// taller than it is wide: the pod carries the cabin.
const SECTION: f32 = 1.12;

/// The pod's half-width over the blueprint's body half-width: a cyclecar is
/// narrow, but her pod is her cabin too.
const POD_W: f32 = 1.06;

/// The wheels' radius over the blueprint's, and the front pair's track over
/// the blueprint's. At the blueprint's own they were small wheels under a big
/// pod and the far front wheel hid behind it from the chase quarter.
const WHEEL: f32 = 1.15;
const TRACK: f32 = 1.12;

/// A tyre's half-width over its radius, on every wheel.
const TYRE_W: f32 = 0.26;

/// How far what turns in a tyre stands out from the hub at the most, over the
/// tyre's half-width: a wire wheel's winged nut.
const RIM_REACH: f32 = 1.45;

/// The pod's plan form, `(z fraction of the length, half-width fraction)`,
/// tail to nose: a teardrop widest ahead of the middle, its nose rounded and
/// its tail drawn out to a point over the single wheel.
const POD: &[(f32, f32)] = &[
    (-0.500, 0.08),
    (-0.450, 0.30),
    (-0.350, 0.56),
    (-0.210, 0.80),
    (-0.050, 0.95),
    (0.110, 1.00),
    (0.250, 0.95),
    (0.360, 0.82),
    (0.440, 0.60),
    (0.480, 0.38),
    (0.500, 0.12),
];

/// The tadpole: a pair in front, one wheel on the centreline behind, both at
/// the plan's own radius.
const AXLES: &[Axle] = &[
    Axle {
        at: 1.0,
        paired: true,
        radius: 1.0,
    },
    Axle {
        at: -1.0,
        paired: false,
        radius: 1.0,
    },
];

/// The open well between the two decks, under the canopy (fractions of the
/// length, aft and fore).
const CANOPY: [f32; 2] = [-0.190, 0.230];

/// The side the chase camera's usual quarter shows: a worn cyclecar's odd
/// rim is on it.
const NEAR: f32 = 1.0;

/// Which side of the centreline `x` is on - `+0.0`, the single wheel's, the
/// right, as the twin has it.
fn side(x: f32) -> f32 {
    if x < 0.0 { -1.0 } else { 1.0 }
}

/// The turn that shows a wheel's outer face outboard, on either side - and on
/// the centreline, the single wheel, laid as the right-hand side's.
fn outboard(x: f32) -> Quat {
    Quat::from_rotation_y(side(x) * FRAC_PI_2)
}

/// A turned part laid with its axis along +z, facing ahead.
fn along_z() -> [f32; 4] {
    quat_x(FRAC_PI_2)
}

/// One axle of the cyclecar: its station, its wheels' centre over the datum,
/// their radius and their tyres' half-width (m).
#[derive(Clone, Copy, Debug)]
struct AxleLine {
    z: f32,
    y: f32,
    r: f32,
    w: f32,
}

/// The cyclecar's plan: the family's [`BodyPlan`] over her own blueprint
/// copy. It derefs to the plan, so every shared read looks the same as on a
/// car, and it adds the reads her pod and her dressing share.
#[derive(Clone, Copy, Debug)]
pub(super) struct CyclecarPlan {
    plan: BodyPlan,
}

impl std::ops::Deref for CyclecarPlan {
    type Target = BodyPlan;
    fn deref(&self) -> &BodyPlan {
        &self.plan
    }
}

impl CyclecarPlan {
    /// A station along the machine (m), from a fraction of the length.
    fn at(&self, fraction: f32) -> f32 {
        fraction * self.length
    }

    /// The pod's own stations between two `z`, each radius `proud` times the
    /// pod's - a sweep path over the pod, or a sector standing proud of it.
    /// Never negative before the floor: that is a bug, not a small part (the
    /// tug's hidden one, #1370).
    fn over_pod(&self, from: f32, to: f32, proud: f32) -> Vec<([f32; 3], f32)> {
        self.run(from, to)
            .into_iter()
            .map(|(p, r)| {
                debug_assert!(r > 0.0, "the pod's half-width at {} is {r}", p[2]);
                (p, dim(r * proud))
            })
            .collect()
    }

    /// The front pair's axle, or the single rear wheel's.
    fn axle(&self, paired: bool) -> AxleLine {
        let (at, r) = self
            .wheels()
            .into_iter()
            .find(|(at, _)| (at[2] > 0.0) == paired)
            .expect("a cyclecar has a front pair and a rear wheel");
        AxleLine {
            z: at[2],
            y: at[1],
            r,
            w: r * TYRE_W,
        }
    }
}

/// The cyclecar's plan for a blueprint: the blueprint's pod half-width,
/// wheels and track scaled to her, and its beltline raised to its height -
/// the pod's crown is her roof.
pub(super) fn plan_of(bp: &SkiffBlueprint) -> CyclecarPlan {
    let bp = SkiffBlueprint {
        body_w: bp.body_w * POD_W,
        wheel_r: bp.wheel_r * WHEEL,
        track: bp.track * TRACK,
        beltline: bp.height,
        ..*bp
    };
    CyclecarPlan {
        plan: BodyPlan::new(&bp, SECTION, POD, AXLES),
    }
}

/// A plan the family built, as a cyclecar's - the [`SkiffCraft`] seam
/// carries only the shared [`BodyPlan`].
fn with_plan(plan: BodyPlan) -> CyclecarPlan {
    CyclecarPlan { plan }
}

pub(super) struct Cyclecar;

impl SkiffCraft for Cyclecar {
    fn plan(&self, bp: &SkiffBlueprint, _seed: u64) -> BodyPlan {
        plan_of(bp).plan
    }

    fn build(&self, ctx: &PartCtx, plan: &BodyPlan) -> Generator {
        build_dressed(ctx, &with_plan(*plan), CyclecarKit::for_seed(ctx.seed))
    }

    fn feel(&self) -> SkiffFeel {
        // #1381's sweep, agreed by the owner on 2026-09-20. Her straight
        // line was right and is untouched: 51.9 km/h, the fastest land craft
        // in the fleet. What moved is the turn - a tiny light buzzbox on a
        // short wheelbase should be the most AGILE thing on land and not
        // merely the fastest, and at 50.3 deg/s she cornered like everything
        // else. turn_accel 2.8 -> 4.0 and angular_damping 4.0 -> 3.2 give
        // 89.5 deg/s and a circle of 16.6 m = 6.1 of her own lengths, the
        // tightest of any skiff.
        SkiffFeel {
            mass_factor: 0.60,
            drive_accel: 11.5,
            turn_accel: 4.0,
            linear_damping: 0.8,
            angular_damping: 3.2,
        }
    }

    fn idle(&self) -> SkiffIdle {
        // `Propulsion::Electric`: there is no engine to idle, so she sits
        // STILL. Until #1381 she trembled at 9 Hz from one she has never
        // had.
        //
        // 8 degrees, the deepest lean in the fleet: the tippiest box
        // measured (a width-to-height ratio of 1.56 against the roadster's
        // 2.32), on a short wheelbase, carving the tightest skiff circle at
        // the highest yaw rate. She leans IN, and her mass band is the
        // lightest but one, so she is nowhere near the blend.
        SkiffIdle {
            shiver: None,
            bank_degrees: 8.0,
        }
    }

    fn overall_width(&self, plan: &BodyPlan, _seed: u64) -> f32 {
        // The front pair's outboard faces, and the rims standing proud of
        // them; the pod is far narrower than her track.
        plan.track + 2.0 * with_plan(*plan).axle(true).w * RIM_REACH
    }

    fn fx_mount(&self, aura: ParticleAura, plan: &BodyPlan, _seed: u64) -> [f32; 3] {
        let plan = with_plan(*plan);
        match aura {
            // She is electric, so `fx::drawn_aura` drops both of these and
            // neither is ever drawn; answered anyway, at the tail tip.
            ParticleAura::Exhaust | ParticleAura::Steam => {
                let tail = plan.tail_z();
                [
                    0.0,
                    plan.crown_at(tail) + plan.at(0.010),
                    tail - plan.at(0.010),
                ]
            }
            // A flourish hovers just over the roof at the canopy's
            // middle - over the cabin, never inside it (the roadster
            // hardtop's lesson, #1367).
            _ => {
                let z = plan.at((CANOPY[0] + CANOPY[1]) * 0.5);
                [0.0, plan.crown_at(z) + plan.at(0.040), z]
            }
        }
    }

    fn propulsion(&self) -> Propulsion {
        Propulsion::Electric
    }
}

/// What a theme makes of the same streamliner: how her canopy is framed, what
/// is worked into her skin and what she wears on her nose.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Dress {
    /// Riveted, caged and wire-wheeled, with a propeller: the campus.
    Aeroplane,
    /// Ribbed and veined, with sun cells: the solar towns.
    Leaf,
    /// Eyes, gills, scales and a smile: the neon city.
    Fish,
    /// Ribbed from end to end, feelers out, sprouting: the monoliths.
    Seed,
}

impl Dress {
    #[cfg(test)]
    pub(super) const ALL: [Self; 4] = [Self::Aeroplane, Self::Leaf, Self::Fish, Self::Seed];

    fn of(style: ThemeArchetype) -> Self {
        use ThemeArchetype::*;
        match style {
            Solarpunk | Fantasy | CoastalResort | RuralFarmland => Self::Leaf,
            Cyberpunk | ModernCity | Pirate => Self::Fish,
            AlienMonolithic | AlienOrganic | SpaceOutpost => Self::Seed,
            _ => Self::Aeroplane,
        }
    }
}

/// What her owner's theme and her seed put aboard her. A named value, so that
/// a guard can build any of them without finding a seed that rolls it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct CyclecarKit {
    pub(super) dress: Dress,
    pub(super) errand: errand::Errand,
}

impl CyclecarKit {
    fn for_seed(seed: u64) -> Self {
        let style = AvatarCharacter::for_seed(seed).style;
        Self {
            dress: Dress::of(style),
            errand: errand::Errand::for_style(style, seed),
        }
    }
}

/// The coats of her drawings, off her livery.
struct Paints {
    body: Coat,
    /// A two-tone's second colour, or the first again.
    lower: Coat,
    /// Identity: the strip's coat, and the rims'.
    trim: Coat,
    rim: Coat,
    odd_rim: Coat,
    /// Fittings: polished alloy, or brass on an aeroplane's cousin.
    bright: Coat,
    /// The canopy's bars.
    frame: Coat,
    leather: Coat,
    piping: Coat,
    carpet: Coat,
    dash: Coat,
    wood: Coat,
    glass: Coat,
    primer: Coat,
}

const ALLOY: Coat = Coat::metal([0.66, 0.68, 0.70], 0.32, 0.55);
const VARNISH: Coat = Coat::new([0.40, 0.165, 0.055], 0.32);

impl Paints {
    fn new(c: &CyclecarColours, dress: Dress) -> Self {
        let body = Coat::like(&c.body);
        let trim = Coat::like(&c.trim);
        let bright = match dress {
            Dress::Aeroplane => stock::BRASS,
            _ => ALLOY,
        };
        let (frame, leather, dash) = match dress {
            Dress::Aeroplane => (ALLOY, TAN, VARNISH),
            Dress::Leaf => (
                Coat::new([0.70, 0.56, 0.32], 0.55),
                Coat::new([0.30, 0.38, 0.16], 0.85),
                Coat::new([0.55, 0.38, 0.19], 0.50),
            ),
            Dress::Fish => (trim, Coat::new([0.52, 0.09, 0.12], 0.60), stock::SHADE),
            Dress::Seed => (
                body.shade(1.5).clear_of(body, ALLOY),
                Coat::new([0.20, 0.13, 0.34], 0.70),
                body.shade(0.6),
            ),
        };
        Self {
            body,
            lower: c.lower.as_ref().map_or(body, Coat::like),
            trim,
            rim: Coat::like(&c.rim),
            odd_rim: Coat::like(&c.odd_rim),
            bright,
            frame,
            leather,
            piping: leather.shade(1.6),
            carpet: leather.shade(0.35),
            dash,
            wood: VARNISH,
            glass: Coat::like(&c.glass),
            primer: Coat::like(&c.primer),
        }
    }
}

/// The car the hand's measures in this folder were drawn on (m).
const DRAWN_AT: f32 = 2.7;

/// One cyclecar as every part of her reads her.
struct Fit<'a> {
    plan: &'a CyclecarPlan,
    c: &'a CyclecarColours,
    p: &'a Paints,
    skin: Skin,
    /// Her size over [`DRAWN_AT`].
    k: f32,
    kit: CyclecarKit,
    ornateness: OrnatenessTier,
    wear: WearTier,
}

impl Fit<'_> {
    /// The point of the pod's skin at the station `z`, `a` radians from its
    /// crown toward +X, `off` proud of it, and the way the skin looks there.
    fn on(&self, z: f32, a: f32, off: f32) -> (Vec3, Vec3) {
        let side = if a < 0.0 { -1.0 } else { 1.0 };
        let at = self.skin.at(z, a.abs() - FRAC_PI_2, side, 1.0);
        let d = 0.01 * self.plan.length;
        let slope = (self.plan.half_width_at(z + d) - self.plan.half_width_at(z - d)) / (2.0 * d);
        let out = Vec3::new(a.sin(), a.cos() / SECTION, -slope).normalize_or(Vec3::Y);
        (at + out * off, out)
    }
}

/// How many coats all of her drawings may bring: a coat is a draw.
const MOST_COATS: usize = 12;

/// The cyclecar under a named kit, dressed for the tiers `ctx` carries - what
/// [`Cyclecar::build`] draws with the seed's own, and what the guards sweep
/// every tier through.
pub(super) fn build_dressed(ctx: &PartCtx, plan: &CyclecarPlan, kit: CyclecarKit) -> Generator {
    let c = cyclecar_colours(ctx);
    let p = Paints::new(&c, kit.dress);
    let f = Fit {
        plan,
        c: &c,
        p: &p,
        skin: Skin::new(&plan.run(plan.tail_z(), plan.nose_z()), SECTION),
        k: plan.length / DRAWN_AT,
        kit,
        ornateness: ctx.ornateness,
        wear: ctx.wear,
    };
    // Root: a hidden hub on the datum, under the seat - the roadster's idiom.
    let hub = dim(plan.length * 0.008);
    let mut root = prim(cuboid([hub; 3], c.arm.clone()), [0.0; 3], id_quat());
    let kids = &mut root.children;
    let [mut iron, mut shell, mut inside, mut dress, mut goods] =
        std::array::from_fn(|_| Work::new());
    pod::pod(kids, &f);
    pod::strip(kids, &f);
    pod::canopy(&mut shell, &f);
    pod::inside(&mut inside, &f);
    pod::lamps(kids, &mut shell, &f);
    running_gear::stub_axles(&mut iron, &f);
    running_gear::fork(&mut iron, &f);
    running_gear::spat(kids, &f);
    running_gear::wheels(kids, &f);
    dressing::dress(kids, &mut dress, &f);
    stowage::stow(&mut goods, &f);
    // The hub is in the open well: a post joins it to the hull's floor.
    let sill = plan.sill_at(0.0);
    iron.block(
        stock::IRON,
        [hub * 0.8, -sill, hub * 0.8],
        [0.0, sill / 2.0, 0.0],
    );
    kids.extend(thrift(&[iron, shell, inside, dress, goods], MOST_COATS));
    root
}

/// Where the spat's cut plane stands over the datum (m): [`FAIRING_DROP`] of
/// the wheel's radius under the single wheel's axle - so the tyre's lower
/// part stands out under it on the ground.
pub(super) fn spat_cut_y(plan: &CyclecarPlan) -> f32 {
    let a = plan.axle(false);
    a.y - FAIRING_DROP * a.r
}
