//! Water surface `MaterialExtension` for the animated water shader.
//!
//! Extends Bevy's `StandardMaterial` with a custom WESL fragment shader
//! (`assets/shaders/water.wesl`) that computes Gerstner-wave displacement,
//! Fresnel-driven alpha and the sky's reflection (#1672), scrolling detail
//! normals, foam, sun-glitter and rain rings (#1683). Every knob that drives
//! the shader flows through the `WaterUniforms` block on this extension - a
//! mix of per-volume parameters (authored on [`crate::pds::WaterSurface`])
//! and room-wide ones: the sun, the sky, the glitter and the rain, from the
//! room's [`crate::pds::Environment`] as drawn at its hour and under its
//! weather (`crate::drawn_environment`).

use bevy::{
    math::{Vec2, Vec4},
    pbr::{ExtendedMaterial, MaterialExtension},
    prelude::*,
    render::render_resource::{AsBindGroup, ShaderType},
    shader::ShaderRef,
};

pub mod bodies;

const WATER_SHADER_PATH: &str = "shaders/water.wesl";

/// Maximum number of live perturbations a single water plane renders
/// per frame. Each occupies one slot across the two `wake_samples_*`
/// arrays. The fragment shader iterates `0..wake_active_count` and
/// sums a per-kind displacement.
///
/// Sized at 32 so a busy multiplayer lake still shows a rich trail;
/// beyond that the consumer keeps the newest 32 per plane (see
/// `crate::interaction::perturbation::pack_plane`). Total cost: 2 × 512
/// bytes per water material - negligible against a 64 KB uniform block.
pub const WAKE_SAMPLES_MAX: usize = 32;

/// GPU uniform block shared with `water.wesl`. Field ordering is chosen so
/// `Vec4`s lead (16-byte aligned), `Vec2` sits where 8-byte alignment is
/// cheapest, and scalars bring up the rear - the `ShaderType` derive still
/// inserts any padding needed to round the struct up to 16 bytes.
///
/// `scatter_color` is stored as a `Vec4` rather than `Vec3` to avoid the
/// 12-vs-16-byte alignment pitfall that otherwise requires explicit padding
/// members; its alpha channel carries the far air (#2091).
#[derive(Debug, Clone, Default, ShaderType)]
pub struct WaterUniforms {
    /// Per-volume: sRGBA tint at head-on view (low alpha = transparent).
    pub shallow_color: Vec4,
    /// Per-volume: sRGBA tint at grazing view (high alpha = opaque).
    pub deep_color: Vec4,
    /// Global: subsurface-scatter tint added to wave crests (rgb). In `w`
    /// from where on, in metres from the eye, the far air lies on this water
    /// (#2091, `terrain::far`): 0, nowhere, but on a sea that runs on past
    /// the world's edge.
    pub scatter_color: Vec4,
    /// Global: unit vector *toward* the sun (xyz used, w=0), for the
    /// specular sun-glitter lobe. Initialised from the room's
    /// `Environment::sun_position` at spawn and CPU-patched by
    /// `world_builder::compile::apply_environment_state` on every
    /// environment change. A zero vector makes the shader fall back to its
    /// legacy up-biased approximation.
    pub sun_dir: Vec4,
    /// Global: the sky the water reflects (#1672) - the sky shader's own
    /// uniforms, [`crate::sky::SkyUniforms`]: the colour overhead, linear
    /// RGB, and in `w` a lightning flash's light (#1684), as the sky's...
    pub sky_zenith: Vec4,
    /// ...and the haze's depth, the moon's and the stars' shares and the
    /// horizon's distance. Set with `sun_dir`, at spawn and on every
    /// environment change.
    pub sky_look: Vec4,
    /// Per-volume: prevailing wave direction in world XZ.
    pub wave_direction: Vec2,
    /// Per-volume: global amplitude multiplier on the Gerstner waves.
    pub wave_scale: f32,
    /// Per-volume: time multiplier. `0` freezes the surface.
    pub wave_speed: f32,
    /// Per-volume: Gerstner steepness in `[0, 1]`.
    pub wave_choppiness: f32,
    /// Per-volume: PBR perceptual roughness override.
    pub roughness: f32,
    /// Per-volume: PBR metallic override.
    pub metallic: f32,
    /// Per-volume: Schlick F0 reflectance at head-on view.
    pub reflectance: f32,
    /// Per-volume: strength of the procedural foam on wave crests.
    pub foam_amount: f32,
    /// Global: close-distance detail normal tiling (1/world-m).
    pub normal_scale_near: f32,
    /// Global: far-distance detail normal tiling (1/world-m).
    pub normal_scale_far: f32,
    /// Global: specular sun-glitter intensity.
    pub sun_glitter: f32,
    /// Global: shoreline foam band width (m). `0` disables; consumed
    /// by `water.wesl` via the opaque depth prepass.
    pub shore_foam_width: f32,
    /// Per-volume: flow-map blend in `[0, 1]`. Mirrors
    /// [`crate::pds::WaterSurface::flow_amount`]. `0` = full Gerstner
    /// standing-wave look; `1` = pure flow-map (scrolling detail normals
    /// along the surface's downhill tangent, suppressed standing waves).
    pub flow_amount: f32,

    // ---------------------------------------------------------------------
    // Avatar-wake perturbation channel (Phase 1, revised - see
    // `crate::interaction::perturbation`).
    //
    // Per-frame data fed by `crate::interaction::water_channel` from the
    // CPU perturbation pool. Each live perturbation occupies one slot
    // across two parallel arrays (std140 needs each `array<vec4>`
    // 16-aligned, so two arrays of `vec4` is cheaper than one array of
    // a struct):
    //
    // - `wake_samples_a[i]` = `(pos.x, pos.z, dir.x, dir.z)` - world-XZ
    //   spawn position and the frozen heading (used by
    //   DirectionalWake).
    // - `wake_samples_b[i]` = `(age_norm, amplitude, kind, speed)` -
    //   `age_norm` in `[0,1]` drives the lifetime envelope; `kind` is
    //   `0` RadialRipple / `1` DirectionalWake / `2` SplashRing.
    //
    // `wake_active_count` is the number of valid slots. Tunables mirror
    // the per-volume fields on `pds::WaterSurface`; `wake_strength = 0`
    // (default) makes the shader skip the loop entirely so existing
    // scenes render pixel-identical.
    // ---------------------------------------------------------------------
    /// Per-frame: `(pos.x, pos.z, dir.x, dir.z)` per live perturbation.
    pub wake_samples_a: [Vec4; WAKE_SAMPLES_MAX],
    /// Per-frame: `(age_norm, amplitude, kind, speed)` per perturbation.
    pub wake_samples_b: [Vec4; WAKE_SAMPLES_MAX],
    /// Per-frame: number of valid entries in the `wake_samples_*` arrays.
    pub wake_active_count: u32,
    /// Per-volume: overall amplitude multiplier on the wake effect.
    /// `0.0` disables the effect (default).
    pub wake_strength: f32,
    /// Per-volume: distance between ripple peaks, world metres.
    pub wake_ripple_wavelength: f32,
    /// Per-volume: radial distance at which a single perturbation's
    /// contribution falls to ~37% (1/e). Larger = broader wakes.
    pub wake_decay_radius: f32,
    /// Global: how hard it rains on the water (#1683), 0 to 1: as many
    /// drops ring it. `0` (no weather) leaves it exactly as it was.
    pub rain: f32,
}

/// [`MaterialExtension`] that drives `water.wesl`.
///
/// Bind-group slots (group `MATERIAL_BIND_GROUP`, 100 +):
/// - 100 [`WaterUniforms`] uniform
///
/// Prepass is disabled - water is transparent so it must not write depth in
/// the prepass pass, otherwise a shoreline would occlude every fragment the
/// main pass would try to blend underneath it.
#[derive(Asset, TypePath, AsBindGroup, Clone, Default, Debug)]
pub struct WaterExtension {
    #[uniform(100)]
    pub uniforms: WaterUniforms,
    /// Water of the region seen through an opening (#2102): this world's sun
    /// and sky are not laid on it. No binding.
    pub elsewhere: bool,
}

impl MaterialExtension for WaterExtension {
    fn fragment_shader() -> ShaderRef {
        WATER_SHADER_PATH.into()
    }

    fn enable_prepass() -> bool {
        false
    }

    fn enable_shadows() -> bool {
        false
    }
}

/// Convenience alias for the full extended-material type used by the water volume.
pub type WaterMaterial = ExtendedMaterial<StandardMaterial, WaterExtension>;

/// Marker carrying the water plane's index into
/// [`WaterSurfaces::planes`]. Attached to the rendered water-volume
/// entity by `spawn_water_volume`. Used by the
/// `crate::interaction::water_channel` consumer to route avatar contact
/// samples (which reference planes by index) to the right material
/// asset for per-frame uniform updates.
#[derive(Component, Debug, Clone, Copy)]
pub struct WaterPlaneIndex(pub usize);

/// Runtime registry of every water plane currently in the scene. Populated
/// by `world_builder::compile_room_record` as it spawns each `WaterVolume`,
/// and consumed by physics (`apply_buoyancy_forces`, humanoid water-state
/// classifier) and the scatter biome filter so multiple water generators in
/// a room all participate in the same lookup.
///
/// Cleared and rebuilt on full compile passes; incremental rebuilds
/// drop and re-add only the planes whose owning placement changed (see
/// [`WaterPlane::owner`]). A world's games withhold the planes of the pieces
/// they hide ([`Self::withhold`], #2023). Nothing else mutates it.
#[derive(Resource, Default, Debug, Clone)]
pub struct WaterSurfaces {
    pub planes: Vec<WaterPlane>,
}

/// One water plane spawned by the world builder. The `world_from_local`
/// transform is the final spawn transform - the water-level offset is
/// already folded into `translation.y`, the rotation is the cumulative
/// transform-chain rotation, and the scale is the cumulative scale.
///
/// The plane lies at local-Y = 0 in this frame; `local_half_extents` are
/// the half-extents of the underlying `Plane3d` mesh **before** the
/// transform's scale is applied. The world-space rectangle is therefore
/// `local_half_extents * world_from_local.scale.{x, z}`.
///
/// `flow_strength` mirrors [`crate::pds::WaterSurface::flow_strength`] -
/// the force-per-metre-submerged applied to floating bodies along the
/// surface's downhill tangent. Always zero on flat water (the tangent of
/// gravity on a horizontal plane is the zero vector).
///
/// A body of water at its own level - a lake (#1760) or one of Berlin's
/// (#1724) - carries its `cells` too: the plane is water only over them, so
/// a lake on a plateau is no water over the valley below it, which its
/// rectangle reaches (#1726).
///
/// Water inside a built piece carries a `depth` (#1949): it is water only
/// that far under its surface, so a pool on a roof is no water to the hall
/// under it, which its rectangle covers. The sea and the lakes have none -
/// the ground is their bottom.
#[derive(Debug, Clone)]
pub struct WaterPlane {
    pub world_from_local: Transform,
    pub local_half_extents: Vec2,
    pub flow_strength: f32,
    /// Index of the `RoomRecord` placement whose compile pass spawned
    /// this plane, or [`WaterPlane::NO_OWNER`] for planes outside the
    /// placement system (avatar visuals, tests). The incremental
    /// compiler uses this to drop exactly the planes belonging to a
    /// rebuilt placement instead of clearing the whole registry.
    pub owner: usize,
    /// Where a body's plane is water: its cells. `None` for the sea and for
    /// water in built pieces, which are water across their rectangle.
    pub cells: Option<std::sync::Arc<bodies::BodyCells>>,
    /// How far under its surface the plane holds water (world metres,
    /// #1949), measured straight down from the surface AT THE POINT ASKED
    /// ([`Self::level_at`]), so a tilted channel's bottom follows its
    /// surface down the slope: the depth of water inside a built piece -
    /// its record's `depth`, or what its holder's floor gives
    /// (`world_builder::compile::water::water_depth`). `None` for the sea,
    /// the lakes and Berlin's bodies: water all the way down, as every plane
    /// was before there were bottoms.
    pub depth: Option<f32>,
    /// Whether a game hides the piece whose water this is (#2023): nobody
    /// swims or floats in it while it is not drawn. Written by
    /// [`WaterSurfaces::withhold`] alone; a plane is spawned holding water.
    pub withheld: bool,
}

impl WaterPlane {
    /// `owner` sentinel for planes that no placement owns. Never matches
    /// a placement index, so such planes survive incremental rebuilds
    /// and are only dropped by a full-pass registry clear.
    pub const NO_OWNER: usize = usize::MAX;

    /// Whether world `(x, z)` lies where the plane is water: inside a
    /// body's cells, where it has them (#1726), and nowhere while a game
    /// hides it (#2023).
    fn holds(&self, x: f32, z: f32) -> bool {
        !self.withheld && self.cells.as_ref().is_none_or(|cells| cells.holds(x, z))
    }

    /// Whether a game hiding the pieces placed by `owners` hides this water
    /// (#2023): the water of one of them, drawn under its anchor. A lake, or
    /// one of Berlin's bodies, stands in the world's own frame apart from
    /// its anchor (`world_builder::material::spawn_water_body`), so it stays
    /// drawn, and stays water, whatever is hidden.
    fn hidden_with(&self, owners: &std::collections::HashSet<usize>) -> bool {
        self.cells.is_none() && owners.contains(&self.owner)
    }

    /// Whether world `(x, z)` lies where the plane's level is the water's:
    /// a body's reach, its bank as well as its cells (#1727), where it has
    /// them.
    fn reaches(&self, x: f32, z: f32) -> bool {
        self.cells.as_ref().is_none_or(|cells| cells.reaches(x, z))
    }

    /// The plane's surface height over world `(x, z)`: the plane equation
    /// `(p - t) . n = 0` solved for `p.y`. For a yaw-only plane `n.y` is 1
    /// and it is `t.y`; for a tilted one, the height at that very point.
    /// Past a near-vertical tilt (`n.y` under [`YAW_ONLY_EPS`]) the plane is
    /// no graph over XZ, and it falls back to `t.y`.
    pub fn level_at(&self, x: f32, z: f32) -> f32 {
        let normal = (self.world_from_local.rotation * Vec3::Y).normalize_or(Vec3::Y);
        let t = self.world_from_local.translation;
        if normal.y.abs() < YAW_ONLY_EPS {
            t.y
        } else {
            t.y - ((x - t.x) * normal.x + (z - t.z) * normal.z) / normal.y
        }
    }

    /// Whether world point `p` is no lower than the plane's bottom (#1949):
    /// [`Self::depth`] under its surface straight over `p`
    /// ([`Self::level_at`]). Always, for a plane with no depth - but in a
    /// tunnel that runs under a lake (#2122), which is dry.
    fn above_bottom(&self, p: Vec3) -> bool {
        self.depth
            .is_none_or(|depth| p.y >= self.level_at(p.x, p.z) - depth)
            && self.cells.as_ref().is_none_or(|cells| !cells.dry(p))
    }
}

/// The water a scatter's samples are judged against (#1727). The planes
/// that are water across their rectangles - the sea, a built piece's pool,
/// where the ground at the centre is no lower than its bottom (#1949) -
/// give one level, the highest over the scatter's centre, which every sample
/// reads wherever it falls, as every sample read before there were lakes:
/// a sample past the sea's rectangle, at the world's edge, is judged against
/// the sea as it always was. Over it, at each sample, the highest body whose
/// reach takes the sample in: a reed band round a lake measures from the
/// lake. Placements that come before the water's spawn find none, and their
/// filters accept as they did in the monolithic pass.
#[derive(Clone, Debug, Default)]
pub struct ScatterWater {
    centre: Option<f32>,
    bodies: WaterSurfaces,
}

impl bodies::WaterAt for ScatterWater {
    fn water_at(&self, x: f32, z: f32) -> Option<f32> {
        let body = self.bodies.level_near(Vec2::new(x, z)).map(|(_, y)| y);
        match (self.centre, body) {
            (Some(centre), Some(body)) => Some(centre.max(body)),
            (centre, body) => centre.or(body),
        }
    }
}

/// Result of a 3D water-volume query. Returned by [`WaterSurfaces::query`]
/// when the queried point falls inside a water surface's projection AND is
/// below that surface (along its world-space normal). Buoyancy and flow
/// forces in `apply_buoyancy_forces` read every field.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WaterQuery {
    /// Index into [`WaterSurfaces::planes`] - the surface the query hit.
    pub surface_idx: usize,
    /// World-space surface normal (`world_from_local.rotation * Y`),
    /// snapped to `Vec3::Y` when the rotation is within [`YAW_ONLY_EPS`]
    /// of horizontal so accidental small tilts don't drive flow physics.
    pub normal: Vec3,
    /// Signed distance from the queried point to the plane along the
    /// surface normal, sign-flipped so positive means submerged. A point
    /// at the surface returns depth = 0; deeper means more positive.
    pub depth: f32,
    /// Unit downhill tangent on the surface (gravity projected onto the
    /// plane, normalised). [`Vec3::ZERO`] when the surface is flat -
    /// gravity has no tangent component on a horizontal plane.
    pub flow_dir: Vec3,
    /// Per-volume `flow_strength` copied from the source `WaterPlane`.
    pub flow_strength: f32,
}

/// Threshold for the yaw-only guard. A surface whose world normal has a
/// Y component above `1 - YAW_ONLY_EPS` is treated as flat - its normal
/// is snapped to `Vec3::Y` and `flow_dir` collapses to zero. cos(5°) ≈
/// 0.9962 so this catches authoring jitter while still letting a 5°+
/// deliberate tilt drive flow physics.
const YAW_ONLY_EPS: f32 = 1.0 - 0.9962;

impl WaterSurfaces {
    /// Withhold the water of the pieces the placements `owners` place, and
    /// give back all other water (#2023). Written only where it differs, so
    /// the registry is left unstamped by a call that changes nothing.
    pub(crate) fn withhold(surfaces: &mut ResMut<Self>, owners: &std::collections::HashSet<usize>) {
        if surfaces
            .planes
            .iter()
            .all(|plane| plane.withheld == plane.hidden_with(owners))
        {
            return;
        }
        for plane in &mut surfaces.planes {
            plane.withheld = plane.hidden_with(owners);
        }
    }

    /// Returns the highest water surface whose XZ rectangle (in its own
    /// local frame) contains the projection of the given world XZ point,
    /// along with that surface's world-space Y at the projection. Stacked
    /// surfaces win by highest Y so an elevated pond above the home sea
    /// is preferred when the avatar's column intersects both.
    ///
    /// For tilted surfaces the returned Y is the plane's height *at the
    /// queried XZ*, computed by solving the plane equation. Yaw-only
    /// rotation collapses to a constant Y.
    ///
    /// A plane with a depth (#1949) answers only a point no lower than its
    /// bottom - [`WaterPlane::depth`] under its surface over the point's XZ
    /// ([`WaterPlane::level_at`]), so a tilted channel holds water all down
    /// its slope: `world_p`'s height is the body's own - its feet, its eye,
    /// the ground it is asked for - and a body on the floor under a raised
    /// pool is in none of it, while one standing in the pool is. A plane
    /// with no depth - the sea, a lake - answers at every height, as every
    /// plane did before (the highest such plane, whatever `world_p.y` is).
    ///
    /// Used by the humanoid water-state classifier (column-vs-surface
    /// comparison), and by whatever swims or floats: it answers where the
    /// water is drawn. The scatter's filters read [`Self::for_scatter`].
    pub fn surface_at(&self, world_p: Vec3) -> Option<(usize, f32)> {
        self.highest_where(world_p.xz(), |plane, x, z| {
            plane.holds(x, z) && plane.above_bottom(world_p)
        })
    }

    /// [`Self::surface_at`] up a body's bank too (#1727): the level a place
    /// stands over, the lake's where its reach takes the place in. Asked of
    /// a place with no height, it ignores every plane's
    /// [`WaterPlane::depth`] and reads its level however far under it the
    /// place lies. Its one reader in the game is [`ScatterWater`], which asks
    /// it of the bodies alone (planes with cells, which never carry a
    /// depth), so there it loses nothing. `impl WaterAt for WaterSurfaces`
    /// (`bodies.rs`) reads it too and so ignores depths as well; nothing in
    /// the game calls that impl (#1949).
    pub fn level_near(&self, world_xz: Vec2) -> Option<(usize, f32)> {
        self.highest_where(world_xz, WaterPlane::reaches)
    }

    /// The water a scatter centred at `centre` judges its samples against
    /// ([`ScatterWater`]): read at unit start, as the registry stands then.
    /// `ground` is the ground's height at the centre, where it is known: a
    /// built piece's pool over it counts only where that ground is no lower
    /// than the pool's bottom (#1949) - a scatter on the floor under a
    /// raised pool is not under its water. Unknown, it counts. A pool a game
    /// hides counts as it does shown (#2023): what grows where is the
    /// record's, the same for every visitor whatever their game has done.
    pub fn for_scatter(&self, centre: Vec2, ground: Option<f32>) -> ScatterWater {
        ScatterWater {
            centre: self
                .highest_where(centre, |plane, _, _| {
                    plane.cells.is_none()
                        && ground
                            .is_none_or(|y| plane.above_bottom(Vec3::new(centre.x, y, centre.y)))
                })
                .map(|(_, y)| y),
            bodies: WaterSurfaces {
                planes: self
                    .planes
                    .iter()
                    .filter(|plane| plane.cells.is_some())
                    .cloned()
                    .collect(),
            },
        }
    }

    /// The highest plane whose rectangle holds `world_xz`'s projection and
    /// that `held` takes the point in, with its world Y there.
    fn highest_where(
        &self,
        world_xz: Vec2,
        held: impl Fn(&WaterPlane, f32, f32) -> bool,
    ) -> Option<(usize, f32)> {
        let mut best: Option<(usize, f32)> = None;
        for (i, plane) in self.planes.iter().enumerate() {
            let surface_y = plane.level_at(world_xz.x, world_xz.y);
            let world_p = Vec3::new(world_xz.x, surface_y, world_xz.y);
            let local = plane
                .world_from_local
                .compute_affine()
                .inverse()
                .transform_point3(world_p);
            if local.x.abs() <= plane.local_half_extents.x
                && local.z.abs() <= plane.local_half_extents.y
                && held(plane, world_xz.x, world_xz.y)
                && best.is_none_or(|(_, by)| surface_y > by)
            {
                best = Some((i, surface_y));
            }
        }
        best
    }

    /// Full 3D water-volume query for buoyancy and flow physics. Returns
    /// the *closest above* surface - the one with the smallest positive
    /// `depth`. That's the surface a submerged object would emerge through
    /// if pushed straight up along the normal: if an avatar is below both
    /// a sea (y=0) and an elevated pond (y=5) at a given XZ, they should
    /// float toward the sea, not the pond.
    ///
    /// `world_p` must be a world-space point. The function:
    /// 1. Inverse-transforms `p` into each plane's local frame and rejects
    ///    the plane if the point's local XZ falls outside the half-extents.
    /// 2. Computes signed distance along the plane normal - points above
    ///    the surface (`depth <= 0`) are skipped.
    /// 3. Among submerged surfaces, picks the one with the smallest depth.
    ///
    /// A point under a plane's bottom (#1949) is not in that plane at all:
    /// its depth measured straight down from the surface over the point, as
    /// [`Self::surface_at`] measures it, not along the normal.
    pub fn query(&self, world_p: Vec3) -> Option<WaterQuery> {
        let mut best: Option<WaterQuery> = None;
        for (i, plane) in self.planes.iter().enumerate() {
            let Some(q) = self.signed_query_against(plane, i, world_p) else {
                continue;
            };
            if q.depth <= 0.0 {
                continue;
            }
            if best.is_none_or(|prev| q.depth < prev.depth) {
                best = Some(q);
            }
        }
        best
    }

    /// Like [`Self::query`], but does not cull points above the visible
    /// surface - `depth` may be negative (point above surface) or
    /// positive (submerged). Picks the surface with the smallest absolute
    /// depth (closest plane along the normal). Used by the HoverBoat
    /// buoyancy computation, which intentionally rests `water_rest_length`
    /// *above* the visible water and needs continuous signed feedback to
    /// keep its rest position stable. Without this, `query` returning
    /// `None` for the hovering position produced a step-function lift
    /// the moment the chassis pierced the surface, slamming the boat
    /// into the water instead of letting it settle.
    pub fn query_signed(&self, world_p: Vec3) -> Option<WaterQuery> {
        let mut best: Option<WaterQuery> = None;
        for (i, plane) in self.planes.iter().enumerate() {
            let Some(q) = self.signed_query_against(plane, i, world_p) else {
                continue;
            };
            if best.is_none_or(|prev: WaterQuery| q.depth.abs() < prev.depth.abs()) {
                best = Some(q);
            }
        }
        best
    }

    /// Shared XZ-bounds + signed-distance computation used by both
    /// [`Self::query`] and [`Self::query_signed`]. Returns `None` when
    /// the point's projection falls outside the plane's local rectangle, or
    /// the point is under the plane's bottom (#1949); the caller decides
    /// whether to honour the sign of `depth`.
    fn signed_query_against(
        &self,
        plane: &WaterPlane,
        idx: usize,
        world_p: Vec3,
    ) -> Option<WaterQuery> {
        let local = plane
            .world_from_local
            .compute_affine()
            .inverse()
            .transform_point3(world_p);
        if local.x.abs() > plane.local_half_extents.x
            || local.z.abs() > plane.local_half_extents.y
            || !plane.holds(world_p.x, world_p.z)
            || !plane.above_bottom(world_p)
        {
            return None;
        }
        let raw_normal = (plane.world_from_local.rotation * Vec3::Y).normalize_or(Vec3::Y);
        // Yaw-only guard: an effectively-flat surface (whether
        // intentionally or via authoring jitter) gets flat-water
        // physics - vertical lift, no tangent flow - instead of
        // microscopically tilted forces that compound over time.
        let (normal, flow_dir) = if raw_normal.y > 1.0 - YAW_ONLY_EPS {
            (Vec3::Y, Vec3::ZERO)
        } else {
            let g = Vec3::NEG_Y;
            let tangent = g - raw_normal * g.dot(raw_normal);
            (raw_normal, tangent.normalize_or_zero())
        };
        let signed = (world_p - plane.world_from_local.translation).dot(normal);
        Some(WaterQuery {
            surface_idx: idx,
            normal,
            depth: -signed,
            flow_dir,
            flow_strength: plane.flow_strength,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// WebGL2 rejects a uniform block that is not a multiple of 16 bytes, and
    /// only a browser would otherwise say so - after the sky's two `Vec4`s
    /// joined the block (#1672) as after any field to come.
    #[test]
    fn the_uniform_block_is_16_byte_aligned() {
        let size = WaterUniforms::min_size().get();
        assert_eq!(
            size % 16,
            0,
            "WaterUniforms is {size} bytes - WebGL2 needs a multiple of 16"
        );
    }

    /// The Rust and WGSL declarations of the block are two hand-written
    /// copies of one layout, and nothing in the build compiles the shader:
    /// a field added to one and not the other (as the sky's were, #1672)
    /// reads every later field at the wrong offset, and the water draws
    /// wrongly or not at all with no error anywhere. The list is
    /// [`WaterUniforms`]'s fields in order.
    #[test]
    fn the_wgsl_block_mirrors_the_rust_one() {
        let src = std::fs::read_to_string(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/shaders/water.wesl"
        ))
        .expect("water.wesl is a tracked asset");
        let head = "struct WaterUniforms {";
        let start = src.find(head).expect("struct not found in water.wesl") + head.len();
        let body = &src[start..start + src[start..].find("};").expect("unterminated struct")];
        let fields: Vec<(String, String)> = body
            .lines()
            .map(|l| l.split("//").next().unwrap_or("").trim())
            .filter(|l| l.contains(':'))
            .map(|l| {
                let (name, ty) = l.split_once(':').expect("filtered on ':'");
                (
                    name.trim().to_string(),
                    ty.trim().trim_end_matches(',').to_string(),
                )
            })
            .collect();
        let expected = [
            ("shallow_color", "vec4<f32>"),
            ("deep_color", "vec4<f32>"),
            ("scatter_color", "vec4<f32>"),
            ("sun_dir", "vec4<f32>"),
            ("sky_zenith", "vec4<f32>"),
            ("sky_look", "vec4<f32>"),
            ("wave_direction", "vec2<f32>"),
            ("wave_scale", "f32"),
            ("wave_speed", "f32"),
            ("wave_choppiness", "f32"),
            ("roughness", "f32"),
            ("metallic", "f32"),
            ("reflectance", "f32"),
            ("foam_amount", "f32"),
            ("normal_scale_near", "f32"),
            ("normal_scale_far", "f32"),
            ("sun_glitter", "f32"),
            ("shore_foam_width", "f32"),
            ("flow_amount", "f32"),
            ("wake_samples_a", "array<vec4<f32>, WAKE_SAMPLES_MAX>"),
            ("wake_samples_b", "array<vec4<f32>, WAKE_SAMPLES_MAX>"),
            ("wake_active_count", "u32"),
            ("wake_strength", "f32"),
            ("wake_ripple_wavelength", "f32"),
            ("wake_decay_radius", "f32"),
            ("rain", "f32"),
        ];
        let got: Vec<(&str, &str)> = fields
            .iter()
            .map(|(n, t)| (n.as_str(), t.as_str()))
            .collect();
        assert_eq!(
            got, expected,
            "water.wesl's WaterUniforms drifted from the Rust block"
        );
    }

    fn flat_plane(y: f32, half: Vec2) -> WaterPlane {
        WaterPlane {
            world_from_local: Transform::from_xyz(0.0, y, 0.0),
            local_half_extents: half,
            flow_strength: 0.0,
            owner: WaterPlane::NO_OWNER,
            cells: None,
            depth: None,
            withheld: false,
        }
    }

    /// #1727: a scatter reads the sea once, at its centre, as every sample
    /// read it before there were lakes - a sample past the sea's rectangle,
    /// at the world's edge, is judged against the sea all the same - and a
    /// lake at each sample its reach takes in, where it stands over the sea.
    /// A scatter centred off the sea's rectangle reads no sea, as before.
    #[test]
    fn a_scatter_reads_the_sea_at_its_centre_and_a_lake_where_it_reaches() {
        use bodies::WaterAt;
        // Ground at 10 m with a dip to 4 m round (20, 0), on 61 x 61 cells.
        let mut hm = bevy_symbios_ground::HeightMap::new(61, 61, 1.0);
        for z in 0..61 {
            for x in 0..61 {
                let (wx, wz) = (x as f32 - 30.0, z as f32 - 30.0);
                let dip = ((wx - 20.0).powi(2) + wz.powi(2)).sqrt();
                hm.set(x, z, if dip < 6.0 { 4.0 } else { 10.0 });
            }
        }
        let lake = bodies::lake(&hm, &Transform::from_xyz(20.0, 6.0, 0.0)).expect("a lake");
        let lake_plane = WaterPlane {
            world_from_local: Transform::from_xyz(0.0, 6.0, 0.0),
            local_half_extents: Vec2::splat(30.5),
            flow_strength: 0.0,
            owner: WaterPlane::NO_OWNER,
            cells: Some(lake.cells.clone()),
            depth: None,
            withheld: false,
        };
        let surfaces = WaterSurfaces {
            planes: vec![flat_plane(2.0, Vec2::splat(30.0)), lake_plane],
        };
        let water = surfaces.for_scatter(Vec2::ZERO, None);
        assert_eq!(water.water_at(0.0, 0.0), Some(2.0));
        assert_eq!(
            water.water_at(500.0, 0.0),
            Some(2.0),
            "past the sea's rectangle"
        );
        assert_eq!(water.water_at(20.0, 0.0), Some(6.0), "in the lake");
        assert_eq!(water.water_at(-20.0, 0.0), Some(2.0), "beside it");
        let off = surfaces.for_scatter(Vec2::new(500.0, 0.0), None);
        assert_eq!(
            off.water_at(500.0, 0.0),
            None,
            "a centre off the sea reads none"
        );
        assert_eq!(
            off.water_at(20.0, 0.0),
            Some(6.0),
            "but a lake where it reaches"
        );
    }

    /// #1949: a raised pool - level 54.42 over a 13 x 23 m rectangle, 1.5 m
    /// deep, its bottom at 52.92 - over a sea at 0.3: a body on the floor
    /// 54 m under the pool is in the sea's column and not the pool's, one
    /// standing in the pool is in the pool, and the 3D queries agree.
    #[test]
    fn a_pool_with_a_bottom_is_no_water_under_it() {
        let mut pool = flat_plane(54.42, Vec2::new(6.5, 11.5));
        pool.world_from_local.translation.z = 74.0;
        pool.depth = Some(1.5);
        let surfaces = WaterSurfaces {
            planes: vec![flat_plane(0.3, Vec2::splat(500.0)), pool],
        };
        let at = |y: f32| surfaces.surface_at(Vec3::new(0.0, y, 75.6));
        assert_eq!(at(0.4), Some((0, 0.3)), "the avenue under it: the sea's");
        assert_eq!(at(-3.0), Some((0, 0.3)), "under the sea, still the sea's");
        assert_eq!(at(52.9), Some((0, 0.3)), "just under its bottom");
        assert_eq!(at(52.93), Some((1, 54.42)), "on its bottom");
        assert_eq!(at(53.5), Some((1, 54.42)), "standing in it");
        assert_eq!(at(300.0), Some((1, 54.42)), "high over it");
        assert!(surfaces.query(Vec3::new(0.0, 0.4, 75.6)).is_none());
        let under_sea = surfaces
            .query(Vec3::new(0.0, -1.0, 75.6))
            .expect("in the sea");
        assert_eq!(under_sea.surface_idx, 0);
        let in_pool = surfaces.query(Vec3::new(0.0, 53.5, 75.6)).expect("in it");
        assert_eq!(in_pool.surface_idx, 1);
        assert!((in_pool.depth - 0.92).abs() < 1e-4);
        assert_eq!(
            surfaces
                .query_signed(Vec3::new(0.0, 20.0, 75.6))
                .map(|q| q.surface_idx),
            Some(0),
            "the hull over the sea, under the pool, rides the sea"
        );
    }

    /// #1949: the sea and a lake have no bottom and answer as they always
    /// did at every height a body can be.
    #[test]
    fn bottomless_water_answers_at_every_height() {
        let surfaces = WaterSurfaces {
            planes: vec![
                flat_plane(0.0, Vec2::splat(100.0)),
                flat_plane(7.5, Vec2::splat(5.0)),
            ],
        };
        for y in [-1.0e4, -20.0, 0.0, 3.0, 7.5, 40.0, 1.0e4] {
            assert_eq!(surfaces.surface_at(Vec3::new(2.0, y, 2.0)), Some((1, 7.5)));
            assert_eq!(
                surfaces.surface_at(Vec3::new(50.0, y, 50.0)),
                Some((0, 0.0))
            );
        }
    }

    /// #1949: a scatter centred on ground under a raised pool's bottom reads
    /// the sea under it; one on ground in the pool, or with no ground to
    /// read, reads the pool.
    #[test]
    fn a_scatter_under_a_raised_pool_reads_the_sea() {
        use bodies::WaterAt;
        let mut pool = flat_plane(20.0, Vec2::splat(10.0));
        pool.depth = Some(2.0);
        let surfaces = WaterSurfaces {
            planes: vec![flat_plane(1.0, Vec2::splat(100.0)), pool],
        };
        let at = |ground| surfaces.for_scatter(Vec2::ZERO, ground).water_at(0.0, 0.0);
        assert_eq!(at(Some(4.0)), Some(1.0), "the floor under it");
        assert_eq!(at(Some(18.5)), Some(20.0), "its own floor");
        assert_eq!(at(None), Some(20.0), "no ground to read");
    }

    /// #1949: a channel's bottom follows its surface down its slope. A 50 m
    /// channel tilted 5 degrees, 0.5 m deep: at its low end, 2.1 m under
    /// its centre's level, a point 0.3 m under its surface there is in it -
    /// to the column query, the 3D one and the signed one alike - and a
    /// point 0.7 m under is in none of them. A bottom level with the
    /// centre's surface left the low end's water all under it.
    #[test]
    fn a_tilted_channels_bottom_follows_its_surface() {
        let mut channel = tilted_plane(10.0, 5f32.to_radians(), Vec2::new(4.0, 25.0), 3.0);
        channel.depth = Some(0.5);
        let surfaces = WaterSurfaces {
            planes: vec![channel],
        };
        let (x, z) = (0.0, 24.0);
        let level = surfaces.planes[0].level_at(x, z);
        assert!(level < 10.0 - 2.0, "the low end: {level}");
        let in_it = Vec3::new(x, level - 0.3, z);
        assert_eq!(surfaces.surface_at(in_it).map(|(i, _)| i), Some(0));
        let q = surfaces.query(in_it).expect("in it");
        assert!(q.flow_dir.length() > 0.9, "and it flows there");
        assert!(surfaces.query_signed(in_it).is_some());
        let under = Vec3::new(x, level - 0.7, z);
        assert_eq!(surfaces.surface_at(under), None);
        assert!(surfaces.query(under).is_none());
        assert!(surfaces.query_signed(under).is_none());
        // The high end the same.
        let high = surfaces.planes[0].level_at(x, -z);
        assert!(surfaces.surface_at(Vec3::new(x, high - 0.3, -z)).is_some());
        assert!(surfaces.surface_at(Vec3::new(x, high - 0.7, -z)).is_none());
    }

    #[test]
    fn surface_at_inside_returns_y() {
        let surfaces = WaterSurfaces {
            planes: vec![flat_plane(5.0, Vec2::splat(10.0))],
        };
        let q = surfaces.surface_at(Vec3::new(3.0, 0.0, -4.0)).unwrap();
        assert_eq!(q.0, 0);
        assert!((q.1 - 5.0).abs() < 1e-5);
    }

    #[test]
    fn surface_at_outside_returns_none() {
        let surfaces = WaterSurfaces {
            planes: vec![flat_plane(0.0, Vec2::splat(10.0))],
        };
        assert!(surfaces.surface_at(Vec3::new(11.0, 0.0, 0.0)).is_none());
        assert!(surfaces.surface_at(Vec3::new(0.0, 0.0, -11.0)).is_none());
    }

    #[test]
    fn surface_at_stacked_picks_highest() {
        let surfaces = WaterSurfaces {
            planes: vec![
                flat_plane(0.0, Vec2::splat(100.0)),
                flat_plane(7.5, Vec2::splat(5.0)),
            ],
        };
        // Inside both - should pick the elevated pond.
        let q = surfaces.surface_at(Vec3::new(2.0, 0.0, 2.0)).unwrap();
        assert_eq!(q.0, 1);
        assert!((q.1 - 7.5).abs() < 1e-5);
        // Inside the sea but outside the pond - should pick the sea.
        let q = surfaces.surface_at(Vec3::new(50.0, 0.0, 50.0)).unwrap();
        assert_eq!(q.0, 0);
        assert!((q.1 - 0.0).abs() < 1e-5);
    }

    #[test]
    fn surface_at_respects_translated_origin() {
        let mut p = flat_plane(2.0, Vec2::splat(3.0));
        p.world_from_local.translation.x = 100.0;
        p.world_from_local.translation.z = 100.0;
        let surfaces = WaterSurfaces { planes: vec![p] };
        // Centred at (100, 100) with extent 3 → only points near 100 hit.
        assert!(surfaces.surface_at(Vec3::new(100.0, 0.0, 100.0)).is_some());
        assert!(surfaces.surface_at(Vec3::new(0.0, 0.0, 0.0)).is_none());
        assert!(surfaces.surface_at(Vec3::new(102.0, 0.0, 99.0)).is_some());
    }

    #[test]
    fn surface_at_respects_scale() {
        // Mesh half-extent 10, scaled by 0.1 → world half-extent = 1.
        let plane = WaterPlane {
            world_from_local: Transform::from_xyz(0.0, 4.0, 0.0)
                .with_scale(Vec3::new(0.1, 1.0, 0.1)),
            local_half_extents: Vec2::splat(10.0),
            flow_strength: 0.0,
            owner: WaterPlane::NO_OWNER,
            cells: None,
            depth: None,
            withheld: false,
        };
        let surfaces = WaterSurfaces {
            planes: vec![plane],
        };
        assert!(surfaces.surface_at(Vec3::new(0.5, 0.0, 0.5)).is_some());
        assert!(surfaces.surface_at(Vec3::new(1.5, 0.0, 0.0)).is_none());
    }

    #[test]
    fn surface_at_respects_yaw() {
        // 45° yaw rotates a (5, 10) rectangle so its corners point along the
        // diagonals of world axes.
        let plane = WaterPlane {
            world_from_local: Transform::from_xyz(0.0, 0.0, 0.0)
                .with_rotation(Quat::from_rotation_y(std::f32::consts::FRAC_PI_4)),
            local_half_extents: Vec2::new(5.0, 10.0),
            flow_strength: 0.0,
            owner: WaterPlane::NO_OWNER,
            cells: None,
            depth: None,
            withheld: false,
        };
        let surfaces = WaterSurfaces {
            planes: vec![plane],
        };
        // World point (0, 0, 7) - rotates back into local as roughly
        // (-7/√2, 0, 7/√2) ≈ (-4.95, 0, 4.95): x in [-5, 5] ✓, z in [-10, 10] ✓.
        assert!(surfaces.surface_at(Vec3::new(0.0, 0.0, 7.0)).is_some());
        // World point (7, 0, 0) - rotates back to (4.95, 0, -4.95): inside.
        assert!(surfaces.surface_at(Vec3::new(7.0, 0.0, 0.0)).is_some());
        // World point (8, 0, 0) - rotates back to (~5.66, 0, -5.66): x exceeds 5.
        assert!(surfaces.surface_at(Vec3::new(8.0, 0.0, 0.0)).is_none());
    }

    fn tilted_plane(y: f32, tilt_radians: f32, half: Vec2, flow: f32) -> WaterPlane {
        WaterPlane {
            world_from_local: Transform::from_xyz(0.0, y, 0.0)
                .with_rotation(Quat::from_rotation_x(tilt_radians)),
            local_half_extents: half,
            flow_strength: flow,
            owner: WaterPlane::NO_OWNER,
            cells: None,
            depth: None,
            withheld: false,
        }
    }

    #[test]
    fn surface_at_returns_plane_y_on_tilted_surface() {
        // 30° pitch around X axis. The plane equation is `y - 0 = -tan(30°)·z`
        // so at z = +1 the surface should sit ~ -tan(30°) ≈ -0.577 above
        // origin - i.e. lower on the +Z side.
        let plane = tilted_plane(0.0, 30f32.to_radians(), Vec2::splat(20.0), 0.0);
        let surfaces = WaterSurfaces {
            planes: vec![plane],
        };
        let (_, y_at_pos_z) = surfaces.surface_at(Vec3::new(0.0, 0.0, 1.0)).unwrap();
        let (_, y_at_neg_z) = surfaces.surface_at(Vec3::new(0.0, 0.0, -1.0)).unwrap();
        // The +Z side dips below origin; the -Z side rises above. The two
        // values must be exactly opposite (flat origin, symmetric tilt).
        assert!((y_at_pos_z + y_at_neg_z).abs() < 1e-4);
        assert!(y_at_pos_z < 0.0 && y_at_neg_z > 0.0);
    }

    #[test]
    fn query_flat_water_yields_world_y_normal_zero_flow() {
        let surfaces = WaterSurfaces {
            planes: vec![flat_plane(0.0, Vec2::splat(50.0))],
        };
        // Submerged at depth 1.5 - feet of an avatar swimming below origin.
        let q = surfaces.query(Vec3::new(0.0, -1.5, 0.0)).unwrap();
        assert_eq!(q.surface_idx, 0);
        assert!((q.normal - Vec3::Y).length() < 1e-5);
        assert!((q.depth - 1.5).abs() < 1e-5);
        assert_eq!(q.flow_dir, Vec3::ZERO);
    }

    #[test]
    fn query_above_surface_returns_none() {
        let surfaces = WaterSurfaces {
            planes: vec![flat_plane(0.0, Vec2::splat(50.0))],
        };
        assert!(surfaces.query(Vec3::new(0.0, 0.5, 0.0)).is_none());
    }

    #[test]
    fn query_outside_extents_returns_none() {
        let surfaces = WaterSurfaces {
            planes: vec![flat_plane(0.0, Vec2::splat(2.0))],
        };
        // Submerged but XZ outside the rectangle.
        assert!(surfaces.query(Vec3::new(10.0, -1.0, 0.0)).is_none());
    }

    #[test]
    fn query_tilted_normal_and_flow_dir_are_consistent() {
        // 30° tilt about X axis: surface normal tips toward -Z, downhill
        // tangent points along +Z (water flows toward +Z down the slope).
        let surfaces = WaterSurfaces {
            planes: vec![tilted_plane(
                0.0,
                30f32.to_radians(),
                Vec2::splat(20.0),
                5.0,
            )],
        };
        // Sample a point that's submerged below the tilted plane. At
        // (0, -1, 0) the plane passes through origin so the point is below
        // the surface along its normal; signed distance is negative on the
        // surface side, depth (= -signed) is positive.
        let q = surfaces.query(Vec3::new(0.0, -1.0, 0.0)).unwrap();
        // Normal: rotation_x(30°) * Y = (0, cos30°, sin30°). cos(30°)≈0.866.
        assert!((q.normal.x).abs() < 1e-5);
        assert!((q.normal.y - 30f32.to_radians().cos()).abs() < 1e-5);
        assert!((q.normal.z - 30f32.to_radians().sin()).abs() < 1e-5);
        // Depth must be positive (submerged).
        assert!(q.depth > 0.0);
        // flow_dir is gravity (0, -1, 0) projected onto the plane and
        // normalised. Gravity·normal = -cos30°. Projected = (0,-1,0) -
        // (-cos30°)·(0, cos30°, sin30°) = (0, -1+cos²30°, cos30°·sin30°).
        // Normalised: should have positive z (downhill = +Z) and negative y
        // (still pointing roughly down).
        assert!(q.flow_dir.z > 0.0);
        assert!(q.flow_dir.y < 0.0);
        assert!((q.flow_dir.length() - 1.0).abs() < 1e-4);
        assert_eq!(q.flow_strength, 5.0);
    }

    #[test]
    fn query_yaw_only_guard_collapses_to_flat() {
        // Pure yaw rotation around Y produces normal = Y; the guard should
        // snap normal exactly to Vec3::Y and flow_dir to ZERO.
        let plane = WaterPlane {
            world_from_local: Transform::from_xyz(0.0, 2.0, 0.0)
                .with_rotation(Quat::from_rotation_y(0.7)),
            local_half_extents: Vec2::splat(10.0),
            flow_strength: 5.0,
            owner: WaterPlane::NO_OWNER,
            cells: None,
            depth: None,
            withheld: false,
        };
        let surfaces = WaterSurfaces {
            planes: vec![plane],
        };
        let q = surfaces.query(Vec3::new(0.0, 0.0, 0.0)).unwrap();
        assert_eq!(q.normal, Vec3::Y);
        assert_eq!(q.flow_dir, Vec3::ZERO);
        assert!((q.depth - 2.0).abs() < 1e-5);
    }

    #[test]
    fn query_signed_returns_negative_depth_above_surface() {
        // A point above the surface returns `Some` with negative depth,
        // unlike `query` which culls above-water hits. This is the
        // hoverboat-rest-position case: the chassis sits above the
        // visible water but still needs continuous lift feedback.
        let surfaces = WaterSurfaces {
            planes: vec![flat_plane(0.0, Vec2::splat(50.0))],
        };
        let q = surfaces.query_signed(Vec3::new(0.0, 0.5, 0.0)).unwrap();
        assert_eq!(q.surface_idx, 0);
        assert!((q.depth + 0.5).abs() < 1e-5);
    }

    #[test]
    fn query_signed_returns_none_outside_extents() {
        let surfaces = WaterSurfaces {
            planes: vec![flat_plane(0.0, Vec2::splat(2.0))],
        };
        // Outside XZ rectangle returns None even with the more
        // permissive signed query.
        assert!(surfaces.query_signed(Vec3::new(10.0, 0.5, 0.0)).is_none());
    }

    #[test]
    fn query_signed_picks_closest_by_absolute_depth() {
        // Stacked sea (y=0) + elevated pond (y=10). A hoverboat corner at
        // y = 0.5 (resting above the sea) is 0.5m above sea, 9.5m below
        // pond - closest by absolute distance is the sea.
        let surfaces = WaterSurfaces {
            planes: vec![
                flat_plane(0.0, Vec2::splat(100.0)),
                WaterPlane {
                    world_from_local: Transform::from_xyz(0.0, 10.0, 0.0),
                    local_half_extents: Vec2::splat(100.0),
                    flow_strength: 0.0,
                    owner: WaterPlane::NO_OWNER,
                    cells: None,
                    depth: None,
                    withheld: false,
                },
            ],
        };
        let q = surfaces.query_signed(Vec3::new(0.0, 0.5, 0.0)).unwrap();
        assert_eq!(q.surface_idx, 0);
        assert!((q.depth + 0.5).abs() < 1e-5);
    }

    #[test]
    fn query_picks_smallest_depth_for_stacked_submersion() {
        // Sea at y=0 (large XZ) + elevated pond at y=5 (small XZ). An
        // avatar at (0, 4, 0) is above the sea (depth -4 → skipped) and
        // below the pond (depth 1). Pond wins.
        let surfaces = WaterSurfaces {
            planes: vec![
                flat_plane(0.0, Vec2::splat(100.0)),
                WaterPlane {
                    world_from_local: Transform::from_xyz(0.0, 5.0, 0.0),
                    local_half_extents: Vec2::splat(2.0),
                    flow_strength: 0.0,
                    owner: WaterPlane::NO_OWNER,
                    cells: None,
                    depth: None,
                    withheld: false,
                },
            ],
        };
        let q = surfaces.query(Vec3::new(0.0, 4.0, 0.0)).unwrap();
        assert_eq!(q.surface_idx, 1);
        assert!((q.depth - 1.0).abs() < 1e-5);

        // An avatar at (0, -3, 0) is below both surfaces (sea depth 3, pond
        // depth 8). The smaller one (sea) is the correct float target.
        let q = surfaces.query(Vec3::new(0.0, -3.0, 0.0)).unwrap();
        assert_eq!(q.surface_idx, 0);
        assert!((q.depth - 3.0).abs() < 1e-5);
    }
}
