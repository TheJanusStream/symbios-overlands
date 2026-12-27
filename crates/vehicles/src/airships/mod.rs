//! The seeded airship family: one builder per craft type, over one hull
//! profile (#1657, epic #1656).
//!
//! The last of the vehicle families to be drawn the way the boats, the
//! skiffs and the aircraft are (#1363, #1364, #1614, #1617): a craft TYPE is
//! a builder, every line and every mount is read off ONE profile - here the
//! [`HullPlan`], the hull a lighter-than-air craft is built round - and the
//! craft is authored at the size it is drawn at, with no parts, no outfit
//! and no root scale. [`craft`] is the only match over [`AirshipType`], so a
//! new type is a compile error here until it is built.
//!
//! Until #1657 the airship was the one family still assembled from a part
//! catalogue - five envelopes, three gondolas and three engine pods drawn at
//! random with no link to the avatar's theme - and the owner asked for a
//! complete overhaul: "compared to all the other vehicles they look clumsy
//! by now". The rigid Zeppelin the owner agreed on the phase-1 renders
//! (#1656) is the family's hero and universal floor; the fan-out
//! (#1658-#1663) built the rest in one pass - a blimp, a steam dirigible, a
//! sky galleon, a hot-air balloon, a modern hybrid and an organic floater -
//! each on a profile of her own, prototyped beside the hero
//! (`target/dump/airships-1656/`) and ported number for number. The balloon
//! and the floater stand their hulls on end ([`HullPlan::upright`]).
//!
//! # Where an airship sits
//!
//! In a box that holds everything she is built of - her airscrews' discs swept
//! whole, the floater's pulse at both its ends (#1944) - nose to tail, keel
//! to crown and side to side, MEASURED off the
//! drawn tree ([`swept_bounds`]) as the autogyro's and the coaxial's are
//! (#1624, #1628), so a later type's box is right without a formula of its
//! own. She is drawn centred in it fore and aft, and the travel pose drops
//! her by her box's middle, so the box is centred on her body's origin - the
//! one place a box can reach, since avian centres a collider on its body -
//! and a landed ship rests on her lowest point rather than on air under it
//! (#1612).
//!
//! # What she does at rest
//!
//! What every airship always has (#1656 decision 5): the Airship gait's
//! heave and nose wander, and the lean into her motion; her seeded gait
//! passes through untouched (`super::seeded_gait`).

mod balloon;
mod blimp;
mod canvas;
pub(crate) mod floater;
mod galleon;
mod hybrid;
mod kit;
mod plan;
mod steam;
mod zeppelin;

pub(crate) use kit::SkyKit;
pub(crate) use plan::{HullPlan, HullProfile, flank_bands, gores, strip_res};

use std::cell::Cell;

use bevy::math::{Affine3A, Quat, Vec3};

use crate::measure::Bounds;
use crate::mesher::primitive_outline;
use crate::parts::PartCtx;
use crate::pds::SpinTerm;
use crate::pds::generator::{Generator, GeneratorKind};
use crate::pds::swell::axis_factors;
use crate::pds::texture::SovereignMaterialSettings;
use crate::pds::types::Fp3;
use crate::seeded::{AirshipBlueprint, AirshipType, AvatarSeed, ParticleAura};

/// The airship family's colours, which live in the fleet's one livery home
/// (#1365) rather than beside its geometry.
pub(crate) use crate::livery::{
    AirshipColours, BalloonColours, BlimpColours, FloaterColours, GalleonColours, HybridColours,
    SteamColours, airship_colours, balloon_colours, blimp_colours, floater_colours,
    galleon_colours, hybrid_colours, steam_colours,
};

use super::Propulsion;
use super::assemble::apply_travel_pose;
use super::common::{id_quat, prim, spine, with_cut};

/// Smallest dimension anything on an airship is built at (m): a hair over
/// the sanitiser's own 0.01 m floor, as every family's is, so a part the
/// sanitiser would change is never drawn (#1359 rule 8).
pub(crate) const MIN_DIM: f32 = 0.011;

/// Floor a dimension at [`MIN_DIM`].
fn dim(v: f32) -> f32 {
    v.max(MIN_DIM)
}

/// A FLATTENED sweep: a Spine through `points` (drawn frame), squashed to
/// `s` across `axis` (0 is x, 1 is y) by its node's scale, its path
/// pre-divided by the scale so the drawn centreline lands where it is asked
/// for (a node scale moves the path as well as the profile - the sloop's
/// trap), optionally trimmed by `(path_cut, profile_cut)`.
///
/// Never rotate one: a non-uniform scale under a rotation is not a
/// similarity, which the connectivity guard asserts. Lay it out where it
/// stands instead, as the tail's four fins are.
fn flat_sweep(
    points: &[([f32; 3], f32)],
    res: u32,
    samples: u32,
    axis: usize,
    s: f32,
    material: &SovereignMaterialSettings,
    cut: Option<([f32; 2], [f32; 2])>,
) -> Generator {
    let mut scale = [1.0; 3];
    scale[axis] = s;
    let path: Vec<([f32; 3], f32)> = points
        .iter()
        .map(|&(p, r)| (std::array::from_fn(|k| p[k] / scale[k]), dim(r)))
        .collect();
    let mut kind = spine(&path, res, material.clone());
    if let GeneratorKind::Spine {
        samples_per_segment,
        ..
    } = &mut kind
    {
        *samples_per_segment = samples;
    }
    if let Some((path_cut, profile_cut)) = cut {
        kind = with_cut(kind, path_cut, profile_cut, 0.0);
    }
    let mut node = prim(kind, [0.0; 3], id_quat());
    node.transform.scale = Fp3(scale);
    node
}

/// How an airship type flies: the numbers `super::airship_locomotion` scales
/// the Helicopter preset by - the boats' and skiffs' feel, for a ship of the
/// air.
///
/// Build-time only, like theirs: what it writes is `HelicopterParams`, which
/// the record has always carried, so it costs no lexicon change, no
/// sanitiser range and no editor slice.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct AirshipFeel {
    /// Mass over the family's reference, before the size re-basing. It
    /// cancels out of everything she does under her own power - every force
    /// and torque here is per kilogram - and sets how hard she shoves.
    pub(super) mass_factor: f32,
    /// Drive acceleration (m/s^2); `cyclic_force` is this times the mass,
    /// and her top speed under it this over `linear_damping`.
    pub(super) drive_accel: f32,
    /// Yaw acceleration per kilogram on the preset's default body, scaled by
    /// her own box's inertia (`rotor_torques`), so she turns as a default
    /// body with this number would, whatever her size.
    pub(super) yaw_accel: f32,
    pub(super) linear_damping: f32,
    pub(super) angular_damping: f32,
}

/// One buildable kind of airship.
pub(super) trait AirshipCraft {
    /// This type's hull at the seeded blueprint's proportions.
    fn plan(&self, bp: &AirshipBlueprint) -> HullPlan;

    /// Draw her, nose `+Z`, in true metres, `y = 0` on her hull's axis and
    /// `z = 0` at its middle. The caller centres her in her box and owns the
    /// root pose. `kit` is what her owner's theme and her errand put aboard.
    fn build(&self, ctx: &PartCtx, kit: &SkyKit, plan: &HullPlan) -> Generator;

    /// How she flies.
    fn feel(&self) -> AirshipFeel;

    /// Where a seeded particle aura issues from, read off her hull (her
    /// own frame, as [`Self::build`] draws it).
    fn fx_mount(&self, aura: ParticleAura, plan: &HullPlan) -> [f32; 3];

    /// How she is driven, and so what she sounds like. Required, with no
    /// default - the boats' rule (#1383).
    fn propulsion(&self) -> Propulsion;

    /// Where each of her hull's lobes runs, `(x, y)` of its axis at share
    /// `x` of her length - one, on her centreline, but for the hybrid's two:
    /// what the airscrew clearance guard measures her skin from.
    #[cfg(test)]
    fn lobes(&self, _plan: &HullPlan, _x: f32) -> Vec<[f32; 2]> {
        vec![[0.0, 0.0]]
    }
}

/// The builder for an airship type - the one match over [`AirshipType`]. A
/// match over a non-empty enum needs an arm per variant, so ADDING A TYPE IS
/// A COMPILE ERROR HERE until it is built.
fn craft(t: AirshipType) -> &'static dyn AirshipCraft {
    match t {
        AirshipType::Zeppelin => &zeppelin::Zeppelin,
        AirshipType::Blimp => &blimp::Blimp,
        AirshipType::SteamDirigible => &steam::SteamDirigible,
        AirshipType::SkyGalleon => &galleon::SkyGalleon,
        AirshipType::HotAirBalloon => &balloon::HotAirBalloon,
        AirshipType::Hybrid => &hybrid::Hybrid,
        AirshipType::Floater => &floater::Floater,
    }
}

/// The builder a seed draws with - its own type's, always.
fn craft_for(seed: AvatarSeed) -> &'static dyn AirshipCraft {
    craft(AirshipType::for_seed(seed))
}

/// Every built type's feel, by name - the per-type feel guard's table half.
#[cfg(test)]
pub(super) fn every_feel() -> Vec<(&'static str, AirshipFeel)> {
    AirshipType::ALL
        .into_iter()
        .map(|t| (t.label(), craft(t).feel()))
        .collect()
}

// ---------------------------------------------------------------------------
// Where the ship sits
// ---------------------------------------------------------------------------

/// Whether a spin term turns its part all the way round - a steady turn, a
/// speed-driven one, a rolling wheel or a vane hunting the wind - rather
/// than swinging it near its drawn pose.
fn turns_all_the_way_round(term: &SpinTerm) -> bool {
    matches!(
        term,
        SpinTerm::Constant { .. }
            | SpinTerm::Speed { .. }
            | SpinTerm::Roll { .. }
            | SpinTerm::Vane { .. }
    )
}

/// How many points a turning part's every vertex is swept through, round
/// its hub's axis: a 32-gon, whose bounding box falls short of the circle's
/// by at most `1 - cos(pi / 32)` of its radius - under 0.5 %.
const SWEEP_STEPS: usize = 32;

/// How many steps a swinging part's every vertex is swept through across
/// its arc, end to end: a floater's 14-degree tentacle swing in steps under
/// half a degree, whose chords fall short of the arc by under a hundredth
/// of a millimetre a metre out.
const ARC_STEPS: usize = 32;

/// How many amounts a swell that keeps its volume is read at across its
/// range: an axis it does not weight most or least can grow and shrink
/// between the ends, so the ends alone do not bound it.
const SWELL_STEPS: usize = 32;

/// The bounds of `root` (her own frame): the mesher's own vertices
/// ([`primitive_outline`], which reads a sweep's without building its
/// mesh) through every part's transform, and everywhere the clock carries a
/// moving part: what a hub that turns all the way round carries SWEPT round
/// its axis, so her airscrews' whole discs are in it, not the blades where
/// they happen to stand; what a hub that swings carries swept across its
/// arc; what a slide carries at both ends of its travel; and what a swell
/// carries at its narrowest and its widest along each axis (#1944, the
/// floater's pulse).
///
/// What is only DRAWN on her is not in it: a drawing's pieces and whatever
/// hangs on one - the pattern on her cloth with its bands, ropes, the goods
/// in her car, a dog that looks out - are her dress, a few millimetres of
/// paint and what stands inside her outline, and no theme, errand or patch
/// may move a collider. The guard `her_dress_stays_in_her_box` holds them to
/// that.
///
/// Unlike an aircraft's box, which leaves its blades out (owner decision 3
/// of #1611: a rotor's disc is metres across), an airship's holds them: her
/// airscrews are small and hang beside and under her, and a landed ship
/// rests on her lowest point (#1612) - an ornate Zeppelin's keel engine
/// turns under her keel.
fn swept_bounds(root: &Generator) -> Bounds {
    bounds_of(swept_points(root, &|_| true))
}

/// The bounds of one `part` of `root`, read in `root`'s frame with every
/// slide, swell and swing above it: a part the floater hangs under her
/// moving body and bell is where her box sees it.
#[cfg(test)]
fn swept_bounds_of(root: &Generator, part: &Generator) -> Bounds {
    bounds_of(swept_points(root, &|g| std::ptr::eq(g, part)))
}

/// The box round `points`.
fn bounds_of(points: Vec<Vec3>) -> Bounds {
    let first = *points.first().expect("she draws something");
    points.into_iter().fold(
        Bounds {
            min: first,
            max: first,
        },
        |b, p| Bounds {
            min: b.min.min(p),
            max: b.max.max(p),
        },
    )
}

/// Every point [`swept_bounds`] reads in `root`, but only of the parts
/// `keep` names and what they carry: every part, for her box.
fn swept_points(root: &Generator, keep: &dyn Fn(&Generator) -> bool) -> Vec<Vec3> {
    /// What a primitive draws, in its own frame: the mesher's own vertices -
    /// but for an untortured, uncut superellipsoid, the eight corners of its
    /// half-extents. It lies inside them and touches every face, so they
    /// bound it exactly along its axes, where the full mesh the outline falls
    /// back to for it - tangents and all - cost two thirds of a measurement
    /// for the Zeppelin's eight gas-valve hoods.
    fn outline(kind: &GeneratorKind) -> Vec<Vec3> {
        if let GeneratorKind::Superellipsoid {
            half_extents,
            common,
            ..
        } = kind
            && common.torture == crate::pds::TortureParams::default()
        {
            let h = Vec3::from(half_extents.0);
            return (0..8)
                .map(|i| {
                    let pick = |bit: u32, v: f32| if i & bit == 0 { -v } else { v };
                    Vec3::new(pick(1, h.x), pick(2, h.y), pick(4, h.z))
                })
                .collect();
        }
        primitive_outline(kind)
    }
    /// The least and the most each of a swell's axes reaches on its
    /// authored size, at every amount its terms can reach - by
    /// [`axis_factors`], the formula the runtime draws by - or `None` for a
    /// swell that changes nothing.
    fn swell_reach(swell: &crate::pds::Swell) -> Option<(Vec3, Vec3)> {
        if !swell.moves() {
            return None;
        }
        let weights = swell.held_weights();
        let (lo, hi) = swell.amount_range();
        let steps = if swell.keep_volume { SWELL_STEPS } else { 1 };
        let amounts = (0..=steps)
            .map(|k| lo + (hi - lo) * k as f32 / steps as f32)
            .chain([0.0]);
        let factors = amounts.map(|a| Vec3::from(axis_factors(weights, swell.keep_volume, a)));
        Some(factors.fold(
            (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN)),
            |(lo, hi), f| (lo.min(f), hi.max(f)),
        ))
    }
    /// The furthest a swing's clock terms turn its part either way
    /// (degrees): its swings' and wobbles' amplitudes summed - or `None`
    /// for a spin with none. A lean, a sway in the wind and a steer follow
    /// her motion, the wind and her turning rather than the clock, and are
    /// held near the drawn pose (the floater's tentacles lean a few degrees
    /// as she sets off): they widen nothing.
    fn arc_of(spin: &crate::pds::Spin) -> Option<f32> {
        let arc: f32 = spin
            .terms
            .iter()
            .filter(|t| t.moves())
            .map(|t| match t {
                SpinTerm::Swing { amplitude, .. } | SpinTerm::Wobble { amplitude, .. } => {
                    amplitude.0.abs()
                }
                _ => 0.0,
            })
            .sum();
        (arc > 0.0 && arc.is_finite()).then_some(arc)
    }
    /// Everything `part` draws - its own primitive and every child's - into
    /// `out` through `parent`, if `kept` (an ancestor was kept) or `keep`
    /// names it. A spin turns the node about its own axis between its
    /// rotation and its scale, as the runtime poses it (`rotation * spin`,
    /// then the scale), and a swell multiplies that scale, so what it draws
    /// is gathered in its scaled frame, stretched to each corner of the
    /// swell's reach, and each point swept round that axis through its
    /// origin before the node is placed - at both ends of its slide, which
    /// moves it along its axis turned by its rotation alone.
    fn points_of(
        part: &Generator,
        parent: Affine3A,
        keep: &dyn Fn(&Generator) -> bool,
        kept: bool,
        out: &mut Vec<Vec3>,
    ) {
        // Dress, not body: see [`swept_bounds`].
        if matches!(part.kind, GeneratorKind::Shape { .. }) {
            return;
        }
        let kept = kept || keep(part);
        let t = &part.transform;
        let scaled = Affine3A::from_scale(Vec3::from(t.scale.0));
        let rotation = Quat::from_array(t.rotation.0).normalize();
        let translation = Vec3::from(t.translation.0);
        let placed = parent * Affine3A::from_rotation_translation(rotation, translation);
        let mut drawn: Vec<Vec3> = if kept {
            outline(&part.kind)
                .into_iter()
                .map(|p| scaled.transform_point3(p))
                .collect()
        } else {
            Vec::new()
        };
        for child in &part.children {
            points_of(child, scaled, keep, kept, &mut drawn);
        }
        if let Some((least, most)) = part.swell.as_ref().and_then(swell_reach) {
            drawn = drawn
                .into_iter()
                .flat_map(|p| {
                    (0..8).map(move |corner| {
                        let pick = |bit: u32, axis: usize| {
                            p[axis]
                                * if corner & bit == 0 {
                                    least[axis]
                                } else {
                                    most[axis]
                                }
                        };
                        Vec3::new(pick(1, 0), pick(2, 1), pick(4, 2))
                    })
                })
                .collect();
        }
        // A part that turns all the way round sweeps a disc; one that swings
        // on the clock sweeps its arc.
        let spin = part.spin.as_ref();
        let axis = spin
            .filter(|s| s.terms.iter().any(turns_all_the_way_round))
            .map_or(Vec3::ZERO, |s| Vec3::from(s.axis.0).normalize_or_zero());
        let arc = spin.and_then(|s| {
            let axis = Vec3::from(s.axis.0).normalize_or_zero();
            (axis != Vec3::ZERO).then_some(axis).zip(arc_of(s))
        });
        if axis != Vec3::ZERO {
            let (u, v) = axis.any_orthonormal_pair();
            drawn = drawn
                .into_iter()
                .flat_map(|p| {
                    let along = axis * p.dot(axis);
                    let r = (p - along).length();
                    (0..SWEEP_STEPS).map(move |k| {
                        let a = k as f32 * std::f32::consts::TAU / SWEEP_STEPS as f32;
                        along + (u * a.cos() + v * a.sin()) * r
                    })
                })
                .collect();
        } else if let Some((axis, arc)) = arc {
            let turns: Vec<Quat> = (0..=ARC_STEPS)
                .map(|k| {
                    let a = (-arc + 2.0 * arc * k as f32 / ARC_STEPS as f32).to_radians();
                    Quat::from_axis_angle(axis, a)
                })
                .collect();
            drawn = drawn
                .into_iter()
                .flat_map(|p| turns.iter().map(move |q| *q * p))
                .collect();
        }
        let slide = part.slide.as_ref().filter(|s| s.moves()).and_then(|s| {
            let along = Vec3::from(s.axis.0).normalize_or_zero();
            (along != Vec3::ZERO).then(|| (along, s.offset_range()))
        });
        match slide {
            None => out.extend(drawn.into_iter().map(|p| placed.transform_point3(p))),
            Some((along, (near, far))) => {
                for offset in [near, far] {
                    let moved = parent
                        * Affine3A::from_rotation_translation(
                            rotation,
                            translation + rotation * (along * offset),
                        );
                    out.extend(drawn.iter().map(|p| moved.transform_point3(*p)));
                }
            }
        }
    }
    let mut points = Vec::new();
    points_of(root, Affine3A::IDENTITY, keep, false, &mut points);
    points
}

/// The seeded ship for `seed` as her type draws her, her own frame - and
/// what she is drawn from, or `None` for a seed that is not an airship.
fn drawn_for(
    seed: AvatarSeed,
    livery: Option<usize>,
) -> Option<(&'static dyn AirshipCraft, HullPlan, Generator)> {
    let bp = crate::seeded::VehicleBlueprint::from_seed(seed).and_then(|b| b.airship().copied())?;
    let craft = craft_for(seed);
    let plan = craft.plan(&bp);
    let mut ctx = PartCtx::for_seed(seed);
    ctx.livery = livery;
    let root = craft.build(&ctx, &SkyKit::for_seed(seed), &plan);
    Some((craft, plan, root))
}

/// Half-extents (m) of the chassis collider for a ship drawn as `root`, and
/// the middle of what she draws (her own frame): everything, her airscrews'
/// discs swept whole ([`swept_bounds`]).
fn chassis_box(root: &Generator) -> ([f32; 3], Vec3) {
    let b = swept_bounds(root);
    let half = (b.max - b.min) * 0.5;
    (half.to_array(), (b.max + b.min) * 0.5)
}

/// A seed, and the hull, the half-extents and the middle of its ship.
type Measured = (AvatarSeed, HullPlan, [f32; 3], Vec3);

thread_local! {
    /// The ship that was measured last. Her record asks for her box three
    /// times over - as she is built, as she flies and where her aura is
    /// hung - and only a whole ship drawn anew could tell.
    static MEASURED: Cell<Option<Measured>> = const { Cell::new(None) };
}

/// What the seeded ship for `seed` is drawn by, and her [`chassis_box`]:
/// `None` for a seed that is not an airship.
fn measured(seed: AvatarSeed) -> Option<(&'static dyn AirshipCraft, HullPlan, [f32; 3], Vec3)> {
    if let Some((_, plan, half, mid)) = MEASURED.get().filter(|last| last.0 == seed) {
        return Some((craft_for(seed), plan, half, mid));
    }
    let (craft, plan, root) = drawn_for(seed, None)?;
    let (half, mid) = chassis_box(&root);
    MEASURED.set(Some((seed, plan, half, mid)));
    Some((craft, plan, half, mid))
}

/// Assemble the seeded airship for `seed`, posed for travel: centred fore
/// and aft in her box, and dropped by its middle.
pub(super) fn build(seed: AvatarSeed, livery: Option<usize>) -> Generator {
    let (_, plan, mut root) =
        drawn_for(seed, livery).expect("an airship seed carries an airship blueprint");
    let (half, mid) = chassis_box(&root);
    if livery.is_none() {
        MEASURED.set(Some((seed, plan, half, mid)));
    }
    for kid in &mut root.children {
        kid.transform.translation.0[2] -= mid.z;
    }
    apply_travel_pose(&mut root, mid.y);
    root
}

/// How the seeded airship for `seed` flies, the box she flies in and her
/// hull (m) - what the locomotion scales her mass by: its length and its
/// greatest radius.
pub(super) fn feel_and_box(seed: AvatarSeed) -> (AirshipFeel, [f32; 3], (f32, f32)) {
    // Defensive: an airship seed always has a blueprint. Falling back to the
    // nominal ship's own numbers keeps a locomotion query total, as the
    // helicopters' does.
    let (craft, plan, half, _) = measured(seed).unwrap_or_else(|| {
        let craft = craft(AirshipType::UNIVERSAL);
        let plan = craft.plan(&AirshipBlueprint::NOMINAL);
        let root = craft.build(&PartCtx::for_seed(seed), &SkyKit::for_seed(seed), &plan);
        let (half, mid) = chassis_box(&root);
        (craft, plan, half, mid)
    });
    (craft.feel(), half, (plan.length(), plan.girth()))
}

/// How the airship `seed` draws is driven - any seed answers, as the boats'
/// and skiffs' do: the voice asks before it knows the family.
pub(super) fn propulsion(seed: AvatarSeed) -> Propulsion {
    craft_for(seed).propulsion()
}

/// Where a seeded airship's particle aura issues from (root-local, before
/// the travel pose's yaw and drop) - read off her own hull by the type that
/// drew her, and moved as [`build`] centres her fore and aft.
pub(super) fn fx_mount(seed: AvatarSeed, aura: ParticleAura) -> Option<[f32; 3]> {
    let (craft, plan, _, mid) = measured(seed)?;
    let [x, y, z] = craft.fx_mount(aura, &plan);
    Some([x, y, z - mid.z])
}

#[cfg(test)]
mod tests;
