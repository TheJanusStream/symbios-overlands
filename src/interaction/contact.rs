//! Contact data types - the wire format between the interaction producer
//! ([`super::classifier`]) and any consumer channel (shader feeders,
//! particle dispatchers, stain stampers).
//!
//! The types here intentionally carry only finished, world-space data -
//! consumers should not need to reach back into ECS to interpret a
//! sample. Adding a new surface kind is a matter of extending
//! [`SurfaceContact`] and [`SurfaceKind`] in lock-step; everything
//! downstream filters on those enums.
//!
//! [`AvatarContacts`] is rebuilt from scratch every frame - consumers
//! must read it in the same frame the producer writes it.

use bevy::prelude::*;

/// Lifecycle marker for a contact between an avatar and a surface.
///
/// The producer emits these by comparing the avatar's current surface
/// against its surface on the previous tick. A change of surface kind
/// (or, for water, surface index) emits one `Exit` sample for the old
/// surface immediately followed by one `Enter` sample for the new one;
/// staying on the same surface emits `Dwell` each frame.
///
/// Consumers typically use the phase to gate one-shot effects (a splash
/// on `Enter`, dust burst on `Exit`) versus continuous effects (wake
/// ripples on `Dwell`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ContactPhase {
    /// First frame on this surface (or first frame after switching to a
    /// new surface variant / index).
    Enter,
    /// Continuous contact - same surface as last frame.
    Dwell,
    /// First frame after leaving this surface. The sample's `surface`
    /// field describes the surface that was just left; `world_pos` is
    /// the avatar's current position (which may now be off-surface).
    Exit,
}

/// Discriminant-only enum used by the producer's internal state to
/// answer "is this still the same kind of surface?" cheaply, and by
/// consumers that want to filter samples without matching the full
/// [`SurfaceContact`] payload.
///
/// Mirrors the variants of [`SurfaceContact`] - both must grow in
/// lockstep.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SurfaceKind {
    Water,
    /// Solid ground (the splat heightmap). Phase 3 (#245).
    Terrain,
}

/// World-space description of the surface the avatar is currently
/// engaged with. Returned wrapped in `Option<_>` by the producer's
/// internal probe step - `None` means "in the air, no contact".
///
/// Consumers should pattern-match the variants they handle and ignore
/// the rest.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SurfaceContact {
    /// Avatar is inside or touching a water plane.
    ///
    /// - `plane_idx` - index into
    ///   [`crate::water::WaterSurfaces::planes`]; lets a shader feeder
    ///   route impulses to the right material asset.
    /// - `depth` - positive value: how far below the surface the
    ///   query point sits, measured along the plane normal.
    /// - `flow_dir` - world XZ projection of the surface's downhill
    ///   tangent, zero on flat water.
    /// - `surface_y` - world Y of the water surface at the query point
    ///   (#1254 f320). Carried because the classifier is the only place
    ///   that knows it: `depth` is measured from the avatar's BODY BOTTOM
    ///   (`world_pos.y − total_height/2`), and the sample keeps only the
    ///   unmodified `world_pos`, so a consumer holding a sample cannot
    ///   recover the waterline. The decal stamper anchored water contacts
    ///   at `world_pos` - chassis centre - and laid a flat quad half an
    ///   avatar above the water it was authored for.
    Water {
        plane_idx: usize,
        depth: f32,
        flow_dir: Vec2,
        surface_y: f32,
    },
    /// Avatar's body bottom is resting on the splat terrain.
    ///
    /// - `material_blend` - normalised `[Grass, Dirt, Rock, Snow]`
    ///   splat weights sampled from the heightmap at the contact XZ
    ///   (same channel order as the splat weight map / shader). Lets a
    ///   recipe key dust colour off the dominant ground material.
    /// - `normal` - world-space surface normal at the contact point
    ///   (unit, `y` up), from the heightmap's central-difference normal.
    /// - `ground_y` - world-space terrain height at the contact XZ (the
    ///   same heightmap sample the classifier decided on), so consumers
    ///   like the decal stamper can anchor to the ground without
    ///   re-sampling the terrain.
    ///
    /// Terrain has no sub-surface index (unlike water planes): there is
    /// exactly one terrain, so any two terrain contacts count as the
    /// same specific surface for phase tracking.
    Terrain {
        material_blend: [f32; 4],
        normal: Vec3,
        ground_y: f32,
    },
}

impl SurfaceContact {
    /// Cheap discriminant for "same kind of surface as before?" checks.
    pub fn kind(&self) -> SurfaceKind {
        match self {
            SurfaceContact::Water { .. } => SurfaceKind::Water,
            SurfaceContact::Terrain { .. } => SurfaceKind::Terrain,
        }
    }
}

/// Dominant splat layer - argmax over the four `material_blend` weights.
/// Shared by the footstep-audio impact picker and the ground-dust tint so
/// both consumers agree on which ground material the avatar is standing on.
pub fn dominant_layer(material_blend: [f32; 4]) -> usize {
    material_blend
        .iter()
        .enumerate()
        .fold((0_usize, f32::NEG_INFINITY), |acc, (i, &w)| {
            if w > acc.1 { (i, w) } else { acc }
        })
        .0
}

/// One avatar's contact reading for one frame. Multiple samples per
/// avatar per frame are possible (e.g. an `Exit` and an `Enter`
/// straddling a surface change).
#[derive(Debug, Clone, Copy)]
pub struct ContactSample {
    /// The avatar entity this sample describes.
    pub avatar: Entity,
    /// World-space chassis position at the time of sampling.
    pub world_pos: Vec3,
    /// World-space chassis linear velocity. Direct from `LinearVelocity`
    /// for local players; 1-frame finite-difference for remote peers
    /// (whose components do not currently carry the velocity).
    pub world_vel: Vec3,
    /// Effective radius the avatar occupies on this surface - see
    /// [`super::locomotion::LocomotionFootprint`]. Single source of
    /// truth for "scale my effect to the avatar's size".
    pub footprint_radius: f32,
    /// The body as the water meets it.
    pub hull: super::locomotion::Hull,
    /// Which surface, with surface-kind-specific payload.
    pub surface: SurfaceContact,
    /// 0..1 normalised engagement. For water: `depth / total_height`
    /// of the avatar; saturates at 1 once the avatar is fully
    /// submerged. Lets consumers fade effect strength uniformly.
    pub intensity: f32,
    /// Lifecycle marker - see [`ContactPhase`].
    pub phase: ContactPhase,
}

/// Per-frame output of the contact classifier. Cleared and refilled
/// each tick.
#[derive(Resource, Default, Debug)]
pub struct AvatarContacts {
    pub samples: Vec<ContactSample>,
}

impl AvatarContacts {
    /// Iterator over samples that match a specific surface kind. Cheap
    /// helper for consumers that only care about, say, water.
    pub fn iter_kind(&self, kind: SurfaceKind) -> impl Iterator<Item = &ContactSample> {
        self.samples
            .iter()
            .filter(move |s| s.surface.kind() == kind)
    }
}
