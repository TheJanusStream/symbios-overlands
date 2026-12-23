//! The armoured car: a stepped plate hull under an octagonal turret, on four
//! wheels behind boxy arches. The machine of the modern martial themes -
//! PostApoc, IndustrialPark and ModernCity (#1375).
//!
//! She is an avatar, not a weapon, and carries **no gun anywhere**: the
//! review complaint the epic opened on was that everything read as a gun. The
//! mass, the hatch and the commander's cupola are what say "armoured car"
//! from the chase camera, which looks DOWN at 22.9 degrees and so sees her
//! roof before anything else.
//!
//! Two variants by theme ([`ArmouredVariant`]): the **works** machine on
//! IndustrialPark and ModernCity, and the PostApoc **raider**, who bolts two
//! applique slabs on her driver's plate, one on her near flank and a pile of
//! scavenged kit on her rear deck. Without it a PostApoc armoured car is a
//! municipal wagon in sand paint; and the applique the prototype first drew
//! on her glacis did not register from the stern quarter at all.
//!
//! There is peace, and she has found other work: a library, a baker's round,
//! flowers, bees ([`errand`]). The sign on her flanks says which.
//!
//! [`hull`] draws the plates, the glacis, the vision slits, the lamps and what
//! is painted and riveted on her; [`turret`] the drum, the hatch, the cupola
//! and the band round its base; [`running_gear`] the arches, the axle beams,
//! the wheels, the spare and the exhaust; [`dressing`] the ladder of secondary
//! masses by ornateness and wear; [`paint`] her errand's pattern on her largest
//! plain faces; and [`stowage`] what she carries.
//!
//! # She is plate, and that is a finding rather than a taste
//!
//! **A swept or turned shape cannot be faceted.** A Spine pushes a RADIAL
//! ring normal at every station and a Lathe a radial revolve normal at every
//! profile point, whatever the resolution - so a res-6 hull has a hexagonal
//! silhouette and smooth barrel SHADING, and a res-8 turret is a dome with
//! eight edges. At 12 m the shading is what reads, and it read as a van with
//! a bump on it. So she is the first type in this epic to leave the
//! swept-and-turned vocabulary: her hull, her turret, her arches and her
//! plates are [`plate`]s and one [`ramp`], whose faces are planar and whose
//! edges are hard.
//!
//! A Bevel with ONE bevel segment is an octagonal prism, and `taper` /
//! `taper_bottom` turn it into a frustum. So one node is an armoured hull
//! plate with sloped flanks, and one node is an octagonal turret.
//!
//! # The plan idiom, for a box
//!
//! The family's [`BodyPlan`] fits her with no new field, and her plan form is
//! a box's: ONE half-width from the tail to the nose, because a box is a box
//! and the spare wheel bolted to her stern plate fills the rest of her
//! length. The DATUM is mid-hull, so [`BodyPlan::depth`] is half the hull's
//! height and the collider comes out LOW AND WIDE - the #804 shape by a wide
//! margin.
//!
//! **The section is DERIVED, not typed**: the roof stands at [`ROOF`] of the
//! blueprint's height and the floor at [`BELLY`] of the wheel radius, and the
//! section that puts them both there falls out of the two. That one
//! arithmetic is what holds her ground clearance and her turret's height at
//! every blueprint corner; with a constant section the clearance swings 3.4x
//! across the six.
//!
//! Every plate reproduces the section the plan publishes exactly -
//! `taper_bottom` 0.5 under the datum and `taper` 0.5 over it draw the same
//! hexagon a res-6 sweep of the same plan would - so every mount reads ONE
//! function, [`ArmouredPlan::flank_x`], and is bedded against the drawn flank
//! at its own height. Four arches floated at the first render because they
//! were cut to the widest line, and above the chine the section has already
//! drawn in.
//!
//! Her proportions were prototyped in generator JSON and agreed by the owner
//! on its renders (#1375, #1359 rules 1, 12 and 14). What is on the plates is
//! drawn with the craft's pen ([`craftwork`](super::super::craftwork)) since
//! 2026-12-23, and the plates stay what they are: planar, with hard edges.

mod dressing;
pub(super) mod errand;
mod hull;
mod paint;
mod running_gear;
mod stowage;
mod turret;

use std::f32::consts::FRAC_PI_2;

use crate::pds::avatar::livery::{ArmouredColours, armoured_colours};
use crate::pds::avatar::parts::PartCtx;
use crate::pds::generator::Generator;
use crate::seeded_defaults::{
    ArmouredVariant, AvatarCharacter, OrnatenessTier, ParticleAura, SkiffBlueprint, ThemeArchetype,
    WearTier,
};

use super::super::Propulsion;
use super::super::common::{cuboid, id_quat, prim, quat_x, quat_z};
use super::super::craftwork::{Coat, Work, stock, thrift};
use super::plan::{Axle, BodyPlan};
// The family's shape vocabulary, imported here so each part's
// `use super::{plate, ..}` resolves.
use super::shape::{plate, ramp, rim_profile, solid, tapered_plate, tyre_profile};
use super::{Shiver, SkiffCraft, SkiffFeel, SkiffIdle, dim};
use errand::ArmouredErrand;

/// Her hull's half-width over the blueprint's body half-width: an armoured
/// car is wide for her length, and the arches stand outboard of that again.
const HULL_W: f32 = 1.36;

/// The hull's roof over the blueprint's HEIGHT, and its floor over the wheel
/// radius - the two numbers the section is derived from (see the module
/// docs). The turret and the cupola on it reach the blueprint's height.
const ROOF: f32 = 0.66;
const BELLY: f32 = 0.72;

/// The wheels' radius over the blueprint's, and her track over the
/// blueprint's.
///
/// 0.82 rather than the blueprint's own is the whole proportion of her: at
/// 1.10 the wheels were 67 % of the machine's height and she read as a
/// go-kart under panels. At 0.82 a wheel is 0.19 of her length in diameter,
/// which is the real proportion, and the hull, the arches and the turret fall
/// into place around them.
const WHEEL: f32 = 0.82;
const TRACK: f32 = 1.00;

/// A tyre's half-width over its radius, on every wheel.
const TYRE_W: f32 = 0.30;

/// How far an arch reaches outboard, over the tyre's half-width: the boxy
/// arches stand outboard of the tyres, and they are what she is widest at.
const ARCH_OUT: f32 = 1.30;

/// The hull's plan form, `(z fraction of the length, half-width fraction)`,
/// tail to nose.
///
/// Parallel-sided, because a box is a box: every plate holds one half-width
/// over its whole run, and so every mount reads the same number the plates
/// are cut to. The tail stops short of the machine's own length - the SPARE
/// WHEEL bolted to the stern plate fills the last 0.06 of it, so she is
/// exactly her blueprint's length including it.
const BOX: &[(f32, f32)] = &[(-0.440, 1.00), (0.500, 1.00)];

/// Four wheels on two paired axles. Six is the ROVER's one identity (#1378),
/// and two types that differed only in their wheel count would be the
/// arrangement problem this epic replaced.
const AXLES: &[Axle] = &[
    Axle {
        at: 1.0,
        paired: true,
        radius: 1.0,
    },
    Axle {
        at: -1.0,
        paired: true,
        radius: 1.0,
    },
];

/// The glacis wedge's run along the machine (of the length), how much of that
/// run is buried in the hull's nose, and its height over the upper hull's.
///
/// **The glacis is the LOWER nose only.** A wedge as tall as the hull can
/// only meet its front face at mid-height, which leaves the ramp's lower half
/// hanging out in front as a wide thin tongue at shin height: a snowplough.
/// It stands on the belly tub's roof - the datum - with the driver's plate
/// above it and the tub's own vertical bow plate under it.
const GLACIS_RUN: f32 = 0.100;
const GLACIS_BED: f32 = 0.25;
const GLACIS_H: f32 = 0.62;

/// The turret's station (of the length), its base radius over the hull's
/// half-width, how far its base is sunk into the roof (of the length), its
/// top radius over its base, and the share of its height the cupola stands
/// above its roof.
const TURRET_Z: f32 = -0.070;
const TURRET_R: f32 = 0.62;
const TURRET_BED: f32 = 0.045;
const TURRET_TAPER: f32 = 0.80;
const CUPOLA_SHARE: f32 = 0.24;

/// The side the chase camera's usual quarter shows: her bedroll, her
/// jerrycans, her exhaust, the raider's flank slab and a worn machine's odd
/// rim are all on it.
const NEAR: f32 = 1.0;

/// No rotation at all - the authoring frame's own. A plate cut square to the
/// machine, and a Wedge placed nose-forward, which IS a glacis untouched.
const NO_TURN: [f32; 4] = [0.0, 0.0, 0.0, 1.0];

/// Which side of the centreline `x` is on.
fn side(x: f32) -> f32 {
    if x < 0.0 { -1.0 } else { 1.0 }
}

/// A turned part laid with its axis outboard along x, on either side.
fn outboard(x: f32) -> [f32; 4] {
    quat_z(-side(x) * FRAC_PI_2)
}

/// A turned part laid with its axis along `+z`, facing ahead.
fn along_z() -> [f32; 4] {
    quat_x(FRAC_PI_2)
}

/// One axle of the armoured car: its station, its wheels' centre over the
/// datum, their radius and their tyres' half-width (m).
#[derive(Clone, Copy, Debug)]
struct AxleLine {
    z: f32,
    y: f32,
    r: f32,
    w: f32,
}

/// The armoured car's plan: the family's [`BodyPlan`] over her own blueprint
/// copy, and the variant drawn on it. It derefs to the plan, so every shared
/// read looks the same as on a car, and it adds the reads her plates and her
/// dressing share - so the dressing is bedded against the numbers the plates
/// are cut to.
#[derive(Clone, Copy, Debug)]
pub(super) struct ArmouredPlan {
    plan: BodyPlan,
    variant: ArmouredVariant,
}

impl std::ops::Deref for ArmouredPlan {
    type Target = BodyPlan;
    fn deref(&self) -> &BodyPlan {
        &self.plan
    }
}

impl ArmouredPlan {
    /// A station along the machine (m), from a fraction of the length.
    fn at(&self, fraction: f32) -> f32 {
        fraction * self.length
    }

    /// A point on the UPPER flank facet at `z`, `t` from the chine (0) to the
    /// roof's edge (1): `(x, y)` with x positive.
    ///
    /// The hexagon's top run is half its widest, so the facet runs from
    /// `(hw, 0)` to `(hw/2, crown)` - and anything laid on the flank is
    /// placed here and turned to lie on the facet.
    fn flank(&self, z: f32, t: f32) -> (f32, f32) {
        (
            self.half_width_at(z) * (1.0 - 0.5 * t),
            self.crown_at(z) * t,
        )
    }

    /// The hexagon's own x at station `z` and height `y` (m) - where the
    /// DRAWN flank stands.
    ///
    /// The connectedness guard reads the sweep as this same hexagon (#1393),
    /// so anything bedded against it is bedded against the solid the guard
    /// checks. Bed against it at
    /// the part's OWN height: above the chine the section has already drawn
    /// in, and an arch or a bin cut to the widest line hangs in the air.
    fn flank_x(&self, z: f32, y: f32) -> f32 {
        let crown = self.crown_at(z);
        let t = (y.abs() / crown.max(1e-6)).min(1.0);
        self.half_width_at(z) * (1.0 - 0.5 * t)
    }

    /// The hull's own front face - the DRIVER'S PLATE. The glacis stands
    /// ahead of it and carries the machine out to [`BodyPlan::nose_z`].
    fn nose(&self) -> f32 {
        self.nose_z() - self.at(GLACIS_RUN) * (1.0 - GLACIS_BED)
    }

    /// The front axle, or the rear one.
    fn axle(&self, front: bool) -> AxleLine {
        let (at, r) = self
            .wheels()
            .into_iter()
            .find(|(at, _)| (at[2] > 0.0) == front)
            .expect("an armoured car has a front and a rear axle");
        AxleLine {
            z: at[2],
            y: at[1],
            r,
            w: r * TYRE_W,
        }
    }
}

/// The armoured car's plan for a blueprint, as `variant`: her hull
/// half-width, her wheels and her track over the blueprint's, with the
/// section derived from the roof and the floor she is to stand between.
pub(super) fn plan_of(bp: &SkiffBlueprint, variant: ArmouredVariant) -> ArmouredPlan {
    let wheel_r = bp.wheel_r * WHEEL;
    let roof = bp.height * ROOF;
    let floor = wheel_r * BELLY;
    let half_w = bp.body_w * HULL_W * 0.5;
    let bp = SkiffBlueprint {
        body_w: bp.body_w * HULL_W,
        wheel_r,
        track: bp.track * TRACK,
        // The datum is mid-hull, so the beltline IS the roof.
        beltline: roof,
        ..*bp
    };
    with_variant(
        BodyPlan::new(&bp, (roof - floor) * 0.5 / half_w, BOX, AXLES),
        variant,
    )
}

/// A plan the family built, with its variant laid back on it - the
/// [`SkiffCraft`] seam carries only the shared [`BodyPlan`].
pub(super) fn with_variant(plan: BodyPlan, variant: ArmouredVariant) -> ArmouredPlan {
    ArmouredPlan { plan, variant }
}

/// Where the exhaust pipe's mouth is (root-local, m): what every aura she
/// trails leaves from.
pub(super) fn pipe_mouth(plan: &ArmouredPlan) -> [f32; 3] {
    running_gear::pipe_mouth(plan)
}

pub(super) struct Armoured;

impl SkiffCraft for Armoured {
    fn plan(&self, bp: &SkiffBlueprint, seed: u64) -> BodyPlan {
        plan_of(bp, ArmouredVariant::for_seed(seed)).plan
    }

    fn build(&self, ctx: &PartCtx, plan: &BodyPlan) -> Generator {
        build_dressed(
            ctx,
            &with_variant(*plan, ArmouredVariant::for_seed(ctx.seed)),
            ArmouredKit::for_seed(ctx.seed),
        )
    }

    fn feel(&self) -> SkiffFeel {
        // #1381's sweep, agreed by the owner on 2026-09-20. She is the first
        // craft in the fleet to be PONDEROUS rather than merely slow, and
        // that is what the new linear_damping buys: before the sweep every
        // skiff shared 0.8, so she reached 90% of her speed in the same
        // 2.89 s as a dune buggy however heavy she was. Measured now:
        // 24.9 km/h, 90% of it in 4.20 s against everyone else's 2.89, and
        // 4.17 s to shed it again - heavy, slow to gather way and slower to
        // lose it. Her steering is untouched at 1.7; angular_damping 4.0 ->
        // 5.0 settles the turn, and she is the first skiff to come OFF the
        // 17.2 degree bank clamp, at 11.0.
        //
        // The mass factor is untouched, and it is not a feel knob (see
        // `SkiffFeel::mass_factor`). She is still the first type to reach
        // the family's 1500 kg ceiling, with twelve of the 65 seeds under
        // 3000 clamped at it, so a factor much over this stops moving the
        // long half of her population at all.
        SkiffFeel {
            mass_factor: 1.55,
            drive_accel: 3.8,
            turn_accel: 1.7,
            linear_damping: 0.55,
            angular_damping: 5.0,
        }
    }

    fn idle(&self) -> SkiffIdle {
        // `Propulsion::Diesel`: a big slow lump lopes at 2.5 Hz, the slowest
        // pace in the family, and shakes the whole box doing it - the
        // largest tremble in the family.
        //
        // 2 degrees, and she ROLLS OUT of a corner rather than into it. A
        // tall armoured box leaning into its turn was the reading that most
        // needed fixing, and the direction is not written here: it comes
        // from her MASS, through `player::gait::skiff_bank_sign`, because
        // mass is the only thing about her a peer receives. Her band is the
        // heaviest in the family, which is what puts her on the far side of
        // the blend.
        SkiffIdle {
            shiver: Some(Shiver {
                amplitude: 1.8,
                hz: 2.5,
            }),
            bank_degrees: 2.0,
        }
    }

    fn overall_width(&self, plan: &BodyPlan, seed: u64) -> f32 {
        // The boxy arches, which stand outboard of the tyres.
        let plan = with_variant(*plan, ArmouredVariant::for_seed(seed));
        plan.track + 2.0 * plan.axle(true).w * ARCH_OUT
    }

    fn fx_mount(&self, _aura: ParticleAura, plan: &BodyPlan, seed: u64) -> [f32; 3] {
        // Every aura she can pick leaves the pipe's mouth, and there is no
        // fold in `fx::drawn_aura` for her: a diesel has a radiator, so
        // unlike the buggy's air-cooled flat four there is nothing to justify
        // folding an IndustrialPark seed's steam away - a white plume off a
        // heavy diesel's pipe is what that theme's steam already looks like -
        // and a raider's straight pipe throwing a PostApoc theme's embers is
        // a gift.
        pipe_mouth(&with_variant(*plan, ArmouredVariant::for_seed(seed)))
    }

    fn propulsion(&self) -> Propulsion {
        Propulsion::Diesel
    }
}

/// What her owner's theme and her seed put on her beyond her variant: the
/// world she is painted for and her errand. A named value, so that a guard
/// can build any of them without a seed that rolls it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct ArmouredKit {
    pub(super) style: ThemeArchetype,
    pub(super) errand: ArmouredErrand,
}

impl ArmouredKit {
    pub(super) fn for_seed(seed: u64) -> Self {
        let style = AvatarCharacter::for_seed(seed).style;
        Self {
            style,
            errand: ArmouredErrand::for_style(style, seed),
        }
    }
}

/// The coats of her drawings, off her livery.
struct Paints {
    /// What is riveted on her plates, a shade lighter than they are.
    hull: Coat,
    hatch: Coat,
    flash: Coat,
    rim: Coat,
    tyre: Coat,
    /// The bars of a tread, a shade over their carcass, or no eye would find
    /// them.
    lug: Coat,
    arm: Coat,
    cable: Coat,
    glass: Coat,
    bin: Coat,
    roll: Coat,
    can: Coat,
    plate: Coat,
    primer: Coat,
    rust: Coat,
}

impl Paints {
    fn new(c: &ArmouredColours) -> Self {
        let hull = Coat::like(&c.hull);
        let tyre = Coat::like(&c.tyre);
        Self {
            hull: hull.shade(1.22),
            hatch: Coat::like(&c.hatch),
            flash: Coat::like(&c.flash),
            rim: Coat::like(&c.rim),
            tyre,
            lug: tyre.shade(1.7),
            arm: Coat::like(&c.arm),
            cable: stock::IRON.shade(2.8),
            glass: Coat::like(&c.glass),
            bin: Coat::like(&c.bin),
            roll: Coat::like(&c.roll),
            can: Coat::like(&c.can),
            plate: Coat::like(&c.plate),
            primer: Coat::like(&c.primer),
            rust: Coat::new([0.34, 0.14, 0.06], 0.95),
        }
    }
}

/// The armoured car that a hand's measures were drawn on (m).
const DRAWN_AT: f32 = 3.0;

/// How many coats her drawings share at most: each one is a draw in every
/// part it is in, and an errand brings a new one with every jug.
const MOST_COATS: usize = 14;

/// One armoured car as every part of her reads her.
struct Fit<'a> {
    plan: &'a ArmouredPlan,
    c: &'a ArmouredColours,
    p: &'a Paints,
    /// Her length over [`DRAWN_AT`].
    k: f32,
    kit: ArmouredKit,
    o: OrnatenessTier,
    wear: WearTier,
}

/// Everything on her flank `s` that has its mirror on the other: what is
/// riveted and painted on it, the sign and the stowage bin.
fn flank(w: &mut Work, fit: &Fit, s: f32) {
    hull::flank(w, fit, s);
    stowage::sign(w, fit, s);
    if fit.o != OrnatenessTier::Plain {
        dressing::bin(w, fit, s);
    }
}

/// Hands `then` the armoured car as `plan`'s variant in `kit`, with the tiers
/// `ctx` carries, as every part of her reads her.
fn fitted<T>(
    ctx: &PartCtx,
    plan: &ArmouredPlan,
    kit: ArmouredKit,
    then: impl FnOnce(&Fit) -> T,
) -> T {
    let c = &armoured_colours(ctx);
    then(&Fit {
        plan,
        c,
        p: &Paints::new(c),
        k: plan.length / DRAWN_AT,
        kit,
        o: ctx.ornateness,
        wear: ctx.wear,
    })
}

/// Her two flanks by themselves, near and far, for the guard that holds the
/// one to the mirror image of the other.
#[cfg(test)]
pub(super) fn flanks(ctx: &PartCtx, plan: &ArmouredPlan, kit: ArmouredKit) -> [Generator; 2] {
    fitted(ctx, plan, kit, |fit| {
        [NEAR, -NEAR].map(|s| {
            let mut w = Work::new();
            flank(&mut w, fit, s);
            w.here()
        })
    })
}

/// The armoured car as `plan`'s variant in `kit`, dressed for the tiers `ctx`
/// carries: what [`Armoured::build`] draws with the seed's own, and what the
/// guards sweep every variant through.
pub(super) fn build_dressed(ctx: &PartCtx, plan: &ArmouredPlan, kit: ArmouredKit) -> Generator {
    fitted(ctx, plan, kit, |fit| {
        // Root: a hidden hub on the datum, buried in the plate - the
        // roadster's idiom.
        let c = fit.c;
        let hub = dim(plan.length * 0.008);
        let mut root = prim(cuboid([hub; 3], c.arm.clone()), [0.0; 3], id_quat());
        let kids = &mut root.children;
        hull::plates(kids, plan, c);
        hull::glacis(kids, plan, c);
        turret::plates(kids, plan, c);
        running_gear::arches(kids, plan, c);
        running_gear::wheels(kids, fit);
        let [mut on, mut under, mut dress, mut goods] = [(); 4].map(|()| Work::new());
        for s in [-1.0f32, 1.0] {
            flank(&mut on, fit, s);
        }
        hull::bow(&mut on, fit);
        hull::stern(&mut on, fit);
        hull::lamps(kids, &mut on, fit);
        turret::fittings(&mut on, fit);
        running_gear::axle_beams(&mut under, fit);
        running_gear::spare(&mut under, fit);
        running_gear::exhaust(&mut under, fit);
        dressing::dress(&mut dress, fit);
        dressing::raven(&mut dress, fit);
        paint::wear(&mut goods, fit);
        stowage::load(&mut goods, fit);
        kids.extend(thrift(&[on, under, dress, goods], MOST_COATS));
        root
    })
}
