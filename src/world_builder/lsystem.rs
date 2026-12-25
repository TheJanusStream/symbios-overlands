//! L-system generator pipeline: geometry + material caches, stable content
//! hashes that invalidate them, the `build_lsystem_geometry` worker, and the
//! `spawn_lsystem_entity` dispatcher used by the room compiler.

use std::collections::HashMap;
use std::sync::Arc;

use bevy::prelude::*;
use bevy_symbios::LSystemMeshBuilder;
use symbios::System;
use symbios_turtle_3d::{Skeleton, TurtleConfig, TurtleInterpreter};

use crate::pds::{Fp, Fp3, GeneratorKind, PropMeshType, SovereignTextureConfig};

use super::RoomEntity;
use super::compile::{SpawnCtx, budget_exceeded};
use super::generator_cache::{GeneratorCache, GeometryHasher, part_material_fingerprint};
use super::grammar_budget::{Account, Cost, Paid, Reduced, STAND_IN_UNITS, SYMBOLS_PER_UNIT};
use super::material::spawn_procedural_material;
use crate::weathered::{WeatheredMaterial, weathered};

/// Persistent cross-compile cache for L-system material handles.
///
/// Without this, every `RoomRecord` change rebuilds every generator's
/// material - enqueuing fresh foliage texture tasks for configs that haven't
/// moved. Keyed by `(generator_ref, slot_id)` and invalidated by
/// [`part_material_fingerprint`], so a record edit that touches *only* (say) the
/// scatter count re-uses last pass's baked textures instead of re-baking
/// them. GC + logout semantics come with [`GeneratorCache`].
pub type LSystemMaterialCache = GeneratorCache<(String, u16), Handle<WeatheredMaterial>>;

/// Cached geometry build for a single L-system generator: the shared
/// per-material mesh handles. Every prop (leaf / fruit / …) is baked into the
/// mesh bucket for its material id at build time (#812), so a spawned tree is
/// just its parent entity plus one child per bucket - no per-prop entities.
/// The handle slice is an `Arc` so a cache HIT is an O(1) refcount bump per
/// scatter sample / grid cell instead of deep-cloning the Vec (#636).
#[derive(Clone)]
pub struct LSystemGeometry {
    pub mesh_buckets: Arc<[(u16, Handle<Mesh>)]>,
    /// What it cost and how it was made to fit its budget (#2069).
    pub(crate) paid: Arc<Paid>,
    /// Why it draws nothing, where it does not: remembered like the meshes
    /// are, or every copy of a scatter would derive it again to fail again.
    pub(crate) failure: Option<Arc<str>>,
}

/// Persistent cross-compile cache for L-system mesh geometry.
///
/// A `Placement::Scatter` with `count = 100_000` referencing an LSystem
/// generator would otherwise re-parse the grammar, re-derive the state,
/// re-interpret the turtle and re-upload a fresh `Handle<Mesh>` per scatter
/// point on the main thread. Because all scattered instances of the same
/// generator share identical geometry (only the parent transform varies),
/// we derive, interpret and mesh **once** per `(generator_ref, geometry_hash)`
/// pair and reuse the resulting `Handle<Mesh>` across every spawn.
///
/// Keyed by `generator_ref` and invalidated by
/// [`lsystem_geometry_fingerprint`] over the geometry-relevant fields.
/// Material settings are orthogonal - those live in `LSystemMaterialCache`
/// so a pure colour edit re-uses the cached mesh handles as-is.
pub type LSystemMeshCache = GeneratorCache<String, LSystemGeometry>;

/// Stable content hash of the geometry-affecting fields of a `GeneratorKind::LSystem`.
/// Material settings are deliberately excluded because those are applied
/// per-spawn on top of a shared mesh (see `LSystemMaterialCache`). Prop mapping
/// and prop scale, by contrast, *are* included: since #812 props are baked into
/// the mesh buckets at build time, so a change to either alters the cached
/// geometry. Each `Fp` field is hashed via its fixed-point wire form so
/// NaN/denormal floats can't destabilise the key across compile passes.
#[allow(clippy::too_many_arguments)]
pub(super) fn lsystem_geometry_fingerprint(
    source_code: &str,
    finalization_code: &str,
    iterations: u32,
    seed: u64,
    angle: Fp,
    step: Fp,
    width: Fp,
    elasticity: Fp,
    tropism: Option<Fp3>,
    mesh_resolution: u32,
    prop_mappings: &HashMap<u16, PropMeshType>,
    prop_scale: Fp,
) -> u64 {
    let mut h = GeometryHasher::new();
    h.field(source_code);
    h.field(finalization_code);
    h.field(iterations);
    h.field(seed);
    h.fp(angle.0);
    h.fp(step.0);
    h.fp(width.0);
    h.fp(elasticity.0);
    match tropism {
        Some(t) => {
            h.field(1u8);
            h.fp(t.0[0]);
            h.fp(t.0[1]);
            h.fp(t.0[2]);
        }
        None => h.field(0u8),
    }
    h.field(mesh_resolution);
    // Prop mappings feed the baked geometry now. `HashMap` iteration order is
    // unstable, so hash the entries sorted by key - otherwise two identical
    // generators could produce different keys across compile passes.
    let mut mappings: Vec<(u16, PropMeshType)> =
        prop_mappings.iter().map(|(&k, &v)| (k, v)).collect();
    mappings.sort_unstable_by_key(|(k, _)| *k);
    h.field(&mappings);
    h.fp(prop_scale.0);
    h.finish()
}

/// Raw mesh buckets keyed by material id - the cacheable output of an L-system
/// build pass. Since #812 the skeleton's props are baked straight into these
/// buckets, so there is no separate prop list to carry.
type LSystemGeometryBuild = Vec<(u16, Mesh)>;

/// Fold one prop's primitive mesh (its [`PropMeshType`], posed by `transform`)
/// into `bucket`. The prop mesh is given a neutral white vertex colour so it
/// carries the `ATTRIBUTE_COLOR` the turtle mesher writes on every branch
/// bucket - [`Mesh::merge`] requires the source to cover every attribute the
/// destination has, and drops attributes the destination lacks. White is a
/// no-op multiply, so the prop renders with its material's albedo exactly as
/// the old per-prop entity did. `bucket` must already have had its tangents
/// stripped (some prop primitives carry none); the caller regenerates them
/// once after every prop is folded in.
fn bake_prop_into_bucket(bucket: &mut Mesh, mesh_type: PropMeshType, transform: Transform) {
    let mut prop = super::prop_mesh_geometry(mesh_type);
    let vertex_count = prop.count_vertices();
    prop.insert_attribute(
        Mesh::ATTRIBUTE_COLOR,
        vec![[1.0f32, 1.0, 1.0, 1.0]; vertex_count],
    );
    prop.transform_by(transform);
    // Both are triangle lists sharing POSITION/NORMAL/COLOR/UV_0. An error
    // would mean a mesh-attribute mismatch bug - assert in debug, but in
    // release a rejected prop is just a missing decoration, never a crash.
    if let Err(e) = bucket.merge(&prop) {
        debug_assert!(false, "prop incompatible with L-system mesh bucket: {e:?}");
    }
}

/// Parse, derive and turtle-walk an L-system generator to its raw
/// [`Skeleton`] - the pure expansion (no ECS, no meshes) shared by the
/// mesher below and the seeded-room per-tree entity clamp
/// ([`lsystem_entity_estimate`], consumed by `pds::room`'s tree-scatter
/// derivation, #810). `Err` carries the grammar error (line-numbered
/// where the parser knows one, without the generator name) so the spawn
/// path can surface it in the editor (#829); every error is also
/// `warn!`-logged here, keeping the pure callers' log behaviour.
#[allow(clippy::too_many_arguments)]
pub(crate) fn expand_lsystem_skeleton(
    source_code: &str,
    finalization_code: &str,
    iterations: u32,
    seed: u64,
    angle: Fp,
    step: Fp,
    width: Fp,
    elasticity: Fp,
    tropism: Option<Fp3>,
    generator_ref: &str,
) -> Result<Skeleton, String> {
    let growth = grow(
        source_code,
        finalization_code,
        iterations,
        seed,
        angle,
        step,
        width,
        elasticity,
        tropism,
        generator_ref,
        GrowthCap {
            state: MAX_LSYSTEM_STATE_LEN,
            written: u64::MAX,
        },
    );
    match growth.end {
        Grown::Whole(skeleton) => Ok(skeleton),
        Grown::Broken(message) => Err(message),
        Grown::TooLong { .. } => {
            let msg = format!(
                "state exceeded {MAX_LSYSTEM_STATE_LEN} symbols - aborting derivation (lower \
                 the iterations)"
            );
            warn!("L-system `{}` {}", generator_ref, msg);
            Err(msg)
        }
    }
}

/// The most symbols a derivation may hold, whatever its budget: 2^20 is well
/// past the largest legitimate L-system our shipping presets produce, and
/// without a cap a productive grammar (an axiom expanding more than tenfold a
/// step) is a multi-gigabyte buffer that locks the main thread inside the
/// turtle interpreter.
const MAX_LSYSTEM_STATE_LEN: usize = 1 << 20;

/// How a derivation ended.
enum Grown {
    Whole(Skeleton),
    /// The next step would have passed the cap; so many steps stayed under
    /// it.
    TooLong {
        steps: u32,
    },
    /// The grammar's own error.
    Broken(String),
}

/// A derivation, and how many symbols it wrote to get there.
struct Growth {
    end: Grown,
    symbols: u64,
}

/// How much a derivation may write before it is stopped.
#[derive(Clone, Copy)]
struct GrowthCap {
    /// The most symbols of any one state.
    state: usize,
    /// The most symbols of all its states together: a grammar that stands
    /// still at a million symbols writes them again at every step.
    written: u64,
}

/// [`expand_lsystem_skeleton`] with no more written than `cap` allows.
#[allow(clippy::too_many_arguments)]
fn grow(
    source_code: &str,
    finalization_code: &str,
    iterations: u32,
    seed: u64,
    angle: Fp,
    step: Fp,
    width: Fp,
    elasticity: Fp,
    tropism: Option<Fp3>,
    generator_ref: &str,
    cap: GrowthCap,
) -> Growth {
    let mut symbols = 0;
    let end = grow_counting(
        source_code,
        finalization_code,
        iterations,
        seed,
        angle,
        step,
        width,
        elasticity,
        tropism,
        generator_ref,
        cap,
        &mut symbols,
    )
    .unwrap_or_else(Grown::Broken);
    Growth { end, symbols }
}

/// Whether a derivation stopped because the next state would not fit.
fn over_capacity(error: &symbios::system::SystemError) -> bool {
    matches!(
        error,
        symbios::system::SystemError::State(symbios::core::SymbiosError::CapacityOverflow)
    )
}

#[allow(clippy::too_many_arguments)]
fn grow_counting(
    source_code: &str,
    finalization_code: &str,
    iterations: u32,
    seed: u64,
    angle: Fp,
    step: Fp,
    width: Fp,
    elasticity: Fp,
    tropism: Option<Fp3>,
    generator_ref: &str,
    cap: GrowthCap,
    symbols: &mut u64,
) -> Result<Grown, String> {
    let mut sys = System::new();
    sys.set_seed(seed);

    for (i, line) in source_code.lines().enumerate() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with("//") {
            continue;
        }
        if trimmed.starts_with('#') {
            if let Err(e) = sys.add_directive(trimmed) {
                let msg = format!("line {}: {}", i + 1, e);
                warn!("L-system `{}` {}", generator_ref, msg);
                return Err(msg);
            }
            continue;
        }
        if let Some(axiom) = trimmed.strip_prefix("omega:") {
            if let Err(e) = sys.set_axiom(axiom.trim()) {
                let msg = format!("axiom error: {}", e);
                warn!("L-system `{}` {}", generator_ref, msg);
                return Err(msg);
            }
            continue;
        }
        if let Err(e) = sys.add_rule(trimmed) {
            let msg = format!("rule error: {}", e);
            warn!("L-system `{}` {}", generator_ref, msg);
            return Err(msg);
        }
    }

    // Force the hard cap into symbios's own back-buffer so the derivation
    // engine returns `CapacityOverflow` before the single-step expansion
    // can allocate past our budget. Without this, a rule like
    // `A -> [16 KB of junk]` applied to a 1M-symbol state could try to
    // allocate tens of billions of symbols inside a single `derive(1)`
    // call - the post-derive length check fires too late to prevent the
    // OOM that allocation triggers.
    sys.max_capacity = cap.state;
    for steps in 0..iterations {
        if let Err(e) = sys.derive(1) {
            if over_capacity(&e) {
                return Ok(Grown::TooLong { steps });
            }
            let msg = format!("derivation error: {}", e);
            warn!("L-system `{}` {}", generator_ref, msg);
            return Err(msg);
        }
        // Advance the state clock one tick per derivation step so the `age`
        // builtin means something. `age` is `current_time - birth_time`; with
        // the clock frozen it evaluated to 0.0 in every rule expression, so
        // age-guarded rules silently never fired. NOTE: `derive` stamps every
        // rewritten module with the current time, so `age` measures steps
        // since a module was LAST REWRITTEN, not since germination - it is
        // useful for dormant modules (bud break, flowering onset) that match
        // no rule until their guard opens. For whole-plant age, carry an
        // explicit counter parameter (`A(l,w,n) -> ... A(l*r,w*wr,n+1)`).
        if let Err(e) = sys.state.advance_time(1.0) {
            let msg = format!("clock error: {}", e);
            warn!("L-system `{}` {}", generator_ref, msg);
            return Err(msg);
        }
        *symbols += sys.state.len() as u64;
        if sys.state.len() > cap.state || *symbols > cap.written {
            return Ok(Grown::TooLong { steps });
        }
    }

    if !finalization_code.trim().is_empty() {
        sys.rules.clear();
        sys.ignored_symbols.clear();
        for (i, line) in finalization_code.lines().enumerate() {
            let trimmed = line.trim();
            if trimmed.is_empty() || trimmed.starts_with("//") || trimmed.starts_with("omega:") {
                continue;
            }
            if trimmed.starts_with('#') {
                if let Err(e) = sys.add_directive(trimmed) {
                    let msg = format!("finalization line {}: {}", i + 1, e);
                    warn!("L-system `{}` {}", generator_ref, msg);
                    return Err(msg);
                }
                continue;
            }
            if let Err(e) = sys.add_rule(trimmed) {
                let msg = format!("finalization rule error: {}", e);
                warn!("L-system `{}` {}", generator_ref, msg);
                return Err(msg);
            }
        }
        if let Err(e) = sys.derive(1) {
            if over_capacity(&e) {
                return Ok(Grown::TooLong {
                    steps: iterations.saturating_sub(1),
                });
            }
            let msg = format!("finalization derivation error: {}", e);
            warn!("L-system `{}` {}", generator_ref, msg);
            return Err(msg);
        }
        *symbols += sys.state.len() as u64;
        if sys.state.len() > cap.state || *symbols > cap.written {
            return Ok(Grown::TooLong {
                steps: iterations.saturating_sub(1),
            });
        }
    }

    if sys.state.is_empty() {
        let msg = "derivation produced an empty state - nothing to draw".to_string();
        warn!("L-system `{}` {}", generator_ref, msg);
        return Err(msg);
    }

    let turtle_config = TurtleConfig {
        default_step: step.0.max(0.001),
        default_angle: angle.0.to_radians(),
        initial_width: width.0.max(0.001),
        tropism: tropism.as_ref().map(|t| Vec3::from_array(t.0)),
        elasticity: elasticity.0,
        max_stack_depth: 1024,
    };
    let mut interpreter = TurtleInterpreter::new(turtle_config);
    interpreter.populate_standard_symbols(&sys.interner);
    Ok(Grown::Whole(interpreter.build_skeleton(&sys.state)))
}

/// Parse, derive, interpret and mesh an L-system generator, baking every prop
/// into the mesh bucket for its material id. Returns the raw mesh buckets keyed
/// by material id. `Err` on grammar errors or empty state so the caller can
/// skip the spawn and surface the message.
///
/// Split out of `spawn_lsystem_entity` so `LSystemMeshCache` can invoke the
/// expensive pipeline at most once per `(generator_ref, geometry_hash)` pair.
/// Props (leaves / fruit - the term that exploded entity counts, #810) become
/// merged triangles rather than one entity each, killing the per-frame
/// `BinnedRenderPhase` churn that ratcheted wasm memory to the 4 GiB wall
/// (#811). `Err` carries the grammar error for the editor status line
/// (#829).
#[allow(clippy::too_many_arguments)]
// `pub(crate)` (not `pub(super)`): the render tool's `--room-census` (#810)
// expands seeded rooms' L-systems analytically to count the entities a
// compile would spawn - this builder is pure (no ECS), so it doubles as that
// counter's ground truth. The world itself counts first (`fit_lsystem`), so
// the render tool, which is not on the web, is what is left to call it.
#[cfg(any(test, not(target_arch = "wasm32")))]
pub(crate) fn build_lsystem_geometry(
    source_code: &str,
    finalization_code: &str,
    iterations: u32,
    seed: u64,
    angle: Fp,
    step: Fp,
    width: Fp,
    elasticity: Fp,
    tropism: Option<Fp3>,
    mesh_resolution: u32,
    prop_mappings: &HashMap<u16, PropMeshType>,
    prop_scale: Fp,
    generator_ref: &str,
) -> Result<LSystemGeometryBuild, String> {
    let skeleton = expand_lsystem_skeleton(
        source_code,
        finalization_code,
        iterations,
        seed,
        angle,
        step,
        width,
        elasticity,
        tropism,
        generator_ref,
    )?;
    Ok(mesh_skeleton(
        &skeleton,
        mesh_resolution,
        prop_mappings,
        prop_scale,
    ))
}

/// The meshes `skeleton` is drawn as: its strands as tubes of `resolution`
/// sides, its props baked into the bucket of their material.
fn mesh_skeleton(
    skeleton: &Skeleton,
    mesh_resolution: u32,
    prop_mappings: &HashMap<u16, PropMeshType>,
    prop_scale: Fp,
) -> LSystemGeometryBuild {
    // Each material ID produces a separate mesh bucket.
    let mut mesh_buckets: Vec<(u16, Mesh)> = LSystemMeshBuilder::new()
        .with_resolution(mesh_resolution.max(3))
        .build(skeleton)
        .into_iter()
        .collect();

    // Strip branch-bucket tangents up front: some prop primitives carry no
    // tangent attribute, and `Mesh::merge` needs the source to cover every
    // destination attribute. Tangents are regenerated once below, over the
    // combined branch + prop geometry (matching the turtle mesher, which
    // tangents every bucket).
    for (_, mesh) in mesh_buckets.iter_mut() {
        mesh.remove_attribute(Mesh::ATTRIBUTE_TANGENT);
    }

    // Bake each prop into the bucket for its material id, creating a
    // prop-only bucket when the material has no branch geometry. A prop
    // whose `prop_id` has no mapping falls back to `PropMeshType::Leaf`
    // (mirrors the old per-prop spawn path). `prop_scale <= 0` collapses
    // every prop, so skip the fold entirely - a zero scale would also trip
    // `transform_by`'s non-degenerate-scale assertion.
    let ps = prop_scale.0.max(0.0);
    if ps > 0.0 {
        for prop in &skeleton.props {
            let mesh_type = prop_mappings
                .get(&prop.prop_id)
                .copied()
                .unwrap_or(PropMeshType::Leaf);
            let transform = Transform {
                translation: prop.position,
                rotation: prop.rotation,
                scale: prop.scale * ps,
            };
            let key = prop.material_id as u16;
            let idx = match mesh_buckets.iter().position(|(id, _)| *id == key) {
                Some(i) => i,
                None => {
                    mesh_buckets.push((key, super::empty_bucket_mesh()));
                    mesh_buckets.len() - 1
                }
            };
            bake_prop_into_bucket(&mut mesh_buckets[idx].1, mesh_type, transform);
        }
    }

    // Regenerate tangents now that props are folded in. A bucket missing UVs
    // simply goes untangented rather than aborting the build.
    for (_, mesh) in mesh_buckets.iter_mut() {
        super::tangents::generate(mesh);
    }

    mesh_buckets
}

/// How many pieces of tube `skeleton` is drawn as: the steps of each strand
/// that go anywhere, as the mesher takes them.
fn tube_pieces(skeleton: &Skeleton) -> u64 {
    skeleton
        .strands
        .iter()
        .filter_map(|strand| strand.split_first())
        .map(|(first, rest)| {
            let mut last = first.position;
            rest.iter()
                .filter(|point| {
                    let moved = last.distance_squared(point.position) > 0.000_001;
                    if moved {
                        last = point.position;
                    }
                    moved
                })
                .count() as u64
        })
        .sum()
}

/// How many triangles a prop of `kind` is ([`super::prop_mesh_geometry`]).
fn prop_triangles(kind: PropMeshType) -> u64 {
    match kind {
        PropMeshType::Leaf | PropMeshType::Twig | PropMeshType::Unknown => 2,
        PropMeshType::Sphere => 180,
        PropMeshType::Cone => 14,
        PropMeshType::Cylinder => 28,
        PropMeshType::Cube => 12,
    }
}

/// An L-system as its budget lets it be drawn.
struct Fitted {
    /// What to mesh, and with how many sides; `None` for the plain box.
    skeleton: Option<(Skeleton, u32)>,
    paid: Paid,
}

/// Derive an L-system and count what it would draw, and where that is more
/// than `allowed` find the plainest change that fits: fewer sides, then fewer
/// steps, then a box (see [`super::grammar_budget`]). `Err` is the grammar's
/// own error, with what finding it cost.
#[allow(clippy::too_many_arguments)]
fn fit_lsystem(
    source_code: &str,
    finalization_code: &str,
    iterations: u32,
    seed: u64,
    angle: Fp,
    step: Fp,
    width: Fp,
    elasticity: Fp,
    tropism: Option<Fp3>,
    mesh_resolution: u32,
    prop_mappings: &HashMap<u16, PropMeshType>,
    prop_scale: Fp,
    generator_ref: &str,
    allowed: Cost,
) -> Result<Fitted, (String, Cost)> {
    // What was written on the way to a stand-in was not free, and is paid
    // for: or a body of a thousand such nodes would derive every one of them.
    let stand_in = |written: u64| Fitted {
        skeleton: None,
        paid: Paid {
            cost: (written / SYMBOLS_PER_UNIT)
                .max(STAND_IN_UNITS)
                .min(allowed),
            given: allowed,
            reduced: Some(Reduced::StandIn),
        },
    };
    // The mesher's own bounds.
    let of_sides = mesh_resolution.clamp(3, 128);
    let most_written = allowed.saturating_mul(SYMBOLS_PER_UNIT);
    let cap = GrowthCap {
        state: usize::try_from(most_written)
            .unwrap_or(usize::MAX)
            .min(MAX_LSYSTEM_STATE_LEN),
        written: most_written,
    };
    if cap.state == 0 {
        return Ok(stand_in(0));
    }
    let mut steps = iterations;
    let mut written = 0;
    loop {
        let growth = grow(
            source_code,
            finalization_code,
            steps,
            seed,
            angle,
            step,
            width,
            elasticity,
            tropism,
            generator_ref,
            cap,
        );
        written += growth.symbols;
        let grown = (written / SYMBOLS_PER_UNIT).min(allowed);
        let skeleton = match growth.end {
            Grown::Broken(message) => return Err((message, grown)),
            // Always fewer than were asked for, so this ends - and soon, for
            // a grammar that shrinks too slowly to be worth trying on.
            Grown::TooLong { steps: fit } if steps > 0 && written < 2 * most_written => {
                steps = fit;
                continue;
            }
            Grown::TooLong { .. } => return Ok(stand_in(written)),
            Grown::Whole(skeleton) => skeleton,
        };
        let props: Cost = if prop_scale.0 > 0.0 {
            skeleton
                .props
                .iter()
                .map(|prop| {
                    prop_triangles(
                        prop_mappings
                            .get(&prop.prop_id)
                            .copied()
                            .unwrap_or_default(),
                    )
                })
                .sum()
        } else {
            0
        };
        let pieces = tube_pieces(&skeleton);
        // Growing it was cheap beside drawing it, so it is not paid twice:
        // whichever is dearer is what it cost.
        let cost = |sides: u32| (pieces * 2 * u64::from(sides) + props).max(grown);
        let sides = if cost(of_sides) <= allowed {
            of_sides
        } else if cost(3) <= allowed {
            // The most sides that fit.
            let room = allowed.saturating_sub(props) / (pieces * 2).max(1);
            u32::try_from(room).unwrap_or(of_sides).clamp(3, of_sides)
        } else if steps > 0 && written < 2 * most_written {
            steps -= 1;
            continue;
        } else {
            return Ok(stand_in(written));
        };
        let reduced = if steps < iterations {
            Some(Reduced::Steps {
                steps,
                of: iterations,
                sides,
            })
        } else {
            (sides < of_sides).then_some(Reduced::Sides {
                sides,
                of: of_sides,
            })
        };
        return Ok(Fitted {
            paid: Paid {
                cost: cost(sides),
                given: allowed,
                reduced,
            },
            skeleton: Some((skeleton, sides)),
        });
    }
}

/// What an L-system costs drawn as it is written; `None` where it draws
/// nothing.
#[cfg(test)]
pub(super) fn whole_cost(kind: &GeneratorKind) -> Option<Cost> {
    let GeneratorKind::LSystem {
        source_code,
        finalization_code,
        iterations,
        seed,
        angle,
        step,
        width,
        elasticity,
        tropism,
        prop_mappings,
        prop_scale,
        mesh_resolution,
        ..
    } = kind
    else {
        return None;
    };
    let fitted = fit_lsystem(
        source_code,
        finalization_code,
        *iterations,
        *seed,
        *angle,
        *step,
        *width,
        *elasticity,
        *tropism,
        *mesh_resolution,
        prop_mappings,
        *prop_scale,
        "whole",
        Cost::MAX,
    )
    .ok()?;
    // Too long for any budget is no cost anyone can name.
    fitted.skeleton.map(|_| fitted.paid.cost)
}

/// The plain box an L-system is drawn as when nothing of it fits: about as
/// tall as a few of its steps, and in the material of its first slot.
fn stand_in_box(step: Fp, width: Fp) -> LSystemGeometryBuild {
    let height = (step.0.abs() * 4.0).clamp(0.2, 4.0);
    let across = (width.0.abs() * 2.0).clamp(0.1, 1.0);
    let mut bucket = super::empty_bucket_mesh();
    let mut stand_in: Mesh = Cuboid::new(across, height, across).into();
    let vertices = stand_in.count_vertices();
    stand_in.insert_attribute(Mesh::ATTRIBUTE_COLOR, vec![[1.0f32; 4]; vertices]);
    stand_in.transform_by(Transform::from_xyz(0.0, height / 2.0, 0.0));
    if let Err(e) = bucket.merge(&stand_in) {
        debug_assert!(false, "stand-in incompatible with the bucket mesh: {e:?}");
    }
    super::tangents::generate(&mut bucket);
    vec![(0, bucket)]
}

/// Entity count one spawned instance of this L-system produces: `1` root +
/// one mesh-bucket entity per distinct material id. Since #812 props (leaves /
/// flowers) are baked into the bucket for their material id rather than spawned
/// as one entity each, so a prop only adds to the count when its material id
/// has no branch geometry (a fresh prop-only bucket). The distinct-material
/// union below is therefore exactly the bucket set `build_lsystem_geometry`
/// produces - the parity `entity_estimate_matches_built_geometry` guards. The
/// seeded-room deriver steps a tree's `iterations` down until this fits the
/// per-tree budget, and scales scatter counts against the room budget. `None`
/// mirrors [`expand_lsystem_skeleton`]'s grammar-error case (the spawn path
/// skips those generators, so they cost nothing).
#[allow(clippy::too_many_arguments)]
pub(crate) fn lsystem_entity_estimate(
    source_code: &str,
    finalization_code: &str,
    iterations: u32,
    seed: u64,
    angle: Fp,
    step: Fp,
    width: Fp,
    elasticity: Fp,
    tropism: Option<Fp3>,
    generator_ref: &str,
) -> Option<u64> {
    let skeleton = expand_lsystem_skeleton(
        source_code,
        finalization_code,
        iterations,
        seed,
        angle,
        step,
        width,
        elasticity,
        tropism,
        generator_ref,
    )
    .ok()?;
    let mut materials: Vec<u8> = skeleton
        .strands
        .iter()
        .flatten()
        .map(|p| p.material_id)
        .collect();
    // Props merge into the bucket for their material id, adding a bucket only
    // when that material had no branch geometry - union the two id sets.
    materials.extend(skeleton.props.iter().map(|p| p.material_id));
    materials.sort_unstable();
    materials.dedup();
    Some(1 + materials.len() as u64)
}

pub(super) fn spawn_lsystem_entity(
    ctx: &mut SpawnCtx<'_, '_, '_, '_, '_>,
    kind: &GeneratorKind,
    generator_ref: &str,
    // This node's path under its root, so its grammar status files under
    // the node rather than the tree (#1250 f84).
    path: &[usize],
    transform: Transform,
) -> Option<Entity> {
    let GeneratorKind::LSystem {
        source_code,
        finalization_code,
        iterations,
        seed,
        angle,
        step,
        width,
        elasticity,
        tropism,
        materials: lsys_materials,
        prop_mappings,
        prop_scale,
        mesh_resolution,
        ..
    } = kind
    else {
        return None;
    };

    // Reuse cached geometry when the geometry-affecting settings are
    // unchanged. A scatter placement with count=100_000 would otherwise
    // re-derive the grammar, re-walk the turtle and re-upload 100_000
    // `Handle<Mesh>` entries per scatter point on the main thread.
    ctx.lsystem_mesh_touched.insert(generator_ref.to_string());
    let geometry_hash = lsystem_geometry_fingerprint(
        source_code,
        finalization_code,
        *iterations,
        *seed,
        *angle,
        *step,
        *width,
        *elasticity,
        *tropism,
        *mesh_resolution,
        prop_mappings,
        *prop_scale,
    );
    // What it may cost, and what it did (#2069): one drawn before is drawn as
    // it was, unless what is left for it has changed enough to draw another.
    let account = Account::of(ctx, generator_ref, path.len(), 0);
    let allowed = account.allowance(ctx);
    let geometry = ctx
        .lsystem_mesh_cache
        .get_if(generator_ref, geometry_hash)
        .filter(|drawn| drawn.failure.is_some() || drawn.paid.still_holds(allowed));

    // A cached geometry is this exact grammar compiled earlier in the
    // session: what it says of itself is still recorded, so that a
    // fixed-then-unchanged grammar doesn't leave a stale error in the editor
    // (#829).
    let geometry = match geometry {
        Some(drawn) => drawn,
        None => {
            let fitted = fit_lsystem(
                source_code,
                finalization_code,
                *iterations,
                *seed,
                *angle,
                *step,
                *width,
                *elasticity,
                *tropism,
                *mesh_resolution,
                prop_mappings,
                *prop_scale,
                generator_ref,
                allowed,
            );
            // These buckets stay MAIN_WORLD, unlike the terrain mesh (#1134).
            //
            // Two facts decide it. First, the win would be small: this cache
            // keys on `generator_ref`, so a scatter of 100_000 trees shares
            // ONE set of bucket meshes - the retained vertex data scales with
            // the number of distinct grammars in a room (single digits), not
            // with the plant count, which is what makes it look large.
            // Second, the cost would be real and there is no cheap way back:
            // a plant is click- and right-click-selectable through the
            // `PrimMarker` on the parent this returns, found by walking up
            // from whichever bucket the mesh ray hit. Terrain could give that
            // up because it already has a heightfield collider standing in
            // for its triangles; a plant carries no collider at all, and
            // spawning proxy colliders to restore the pick would cost more
            // memory per scatter instance than the shared vertex copies this
            // would have saved.
            let built = match fitted {
                Ok(Fitted { skeleton, paid }) => {
                    let meshes = match skeleton {
                        Some((skeleton, sides)) => {
                            mesh_skeleton(&skeleton, sides, prop_mappings, *prop_scale)
                        }
                        None => stand_in_box(*step, *width),
                    };
                    LSystemGeometry {
                        mesh_buckets: meshes
                            .into_iter()
                            .map(|(mat_id, mesh)| (mat_id, ctx.meshes.add(mesh)))
                            .collect(),
                        paid: Arc::new(paid),
                        failure: None,
                    }
                }
                // Grammar rejected or empty state: remembered in place of
                // what was drawn before, under the hash it failed at, so an
                // edit that fixes it is derived afresh.
                Err((message, cost)) => LSystemGeometry {
                    mesh_buckets: Arc::new([]),
                    paid: Arc::new(Paid {
                        cost,
                        given: allowed,
                        reduced: None,
                    }),
                    failure: Some(message.into()),
                },
            };
            ctx.lsystem_mesh_cache
                .insert(generator_ref.to_string(), geometry_hash, built.clone());
            built
        }
    };
    ctx.shape_mesh_cache
        .grammars
        .charge(&account, geometry.paid.cost);
    if let Some(message) = geometry.failure {
        // Surfaced in the editor's grammar forge (#829).
        ctx.record_grammar_status(generator_ref, path, Some(message.to_string()));
        return None;
    }
    ctx.record_grammar_drawn(
        &account,
        generator_ref,
        path,
        geometry.paid.reduced.as_ref(),
    );
    let mesh_bucket_handles = geometry.mesh_buckets;

    // Parent every mesh under a single transform so the placement's
    // rotation/position anchors the whole plant/shape as a unit. Avatar
    // mode skips the `RoomEntity` tag - the chassis owns the parent
    // entity and despawns it directly through the Bevy hierarchy.
    let parent = if ctx.avatar_mode {
        ctx.commands.spawn((transform, Visibility::default())).id()
    } else {
        ctx.commands
            .spawn((
                transform,
                Visibility::default(),
                RoomEntity,
                super::PlacementUnit(ctx.placement_index),
            ))
            .id()
    };

    // Build material handles per slot. For foliage slots (Leaf/Twig/Bark)
    // we *also* spawn a texture-generation task so the handle receives its
    // procedural albedo/normal/ORM maps on a later frame. The palette path
    // still wins when `bevy_symbios::materials::sync_*` has already
    // resolved a shared palette slot for us - in that case we skip the
    // task, because the palette owns texture sync.
    let mut slot_handles: HashMap<u16, Handle<WeatheredMaterial>> = HashMap::new();
    // Slots whose material is foliage rather than bark (#916). Read off the
    // authored settings, not off the resolved handle, so the decision is the
    // same on the palette path - a palette supplies the *handle*, not the
    // texture config that says what the slot depicts.
    let mut swaying_slots: std::collections::HashSet<u16> = std::collections::HashSet::new();
    for (&slot, settings) in lsys_materials.iter() {
        if crate::wind::sways(&settings.texture) {
            swaying_slots.insert(slot);
        }
    }
    for (&slot, settings) in lsys_materials.iter() {
        let handle = if let Some(palette) = ctx.palette
            && let Some(h) = palette.materials.get(&slot)
        {
            // A palette's materials are plain: its slot's is drawn as a
            // part, cached as the slot's own would be.
            let key = (generator_ref.to_string(), slot);
            ctx.lsystem_cache_touched.insert(key.clone());
            match ctx
                .lsystem_material_cache
                .get_if(&key, PALETTE_SENTINEL_HASH)
            {
                Some(handle) => handle,
                None => {
                    let base = ctx.std_materials.get(h).cloned().unwrap_or_default();
                    let handle = ctx.materials.add(weathered(base, ctx.weathers));
                    ctx.lsystem_material_cache
                        .insert(key, PALETTE_SENTINEL_HASH, handle.clone());
                    handle
                }
            }
        } else {
            let key = (generator_ref.to_string(), slot);
            let hash = part_material_fingerprint(settings, ctx.weathers);
            ctx.lsystem_cache_touched.insert(key.clone());
            match ctx.lsystem_material_cache.get_if(&key, hash) {
                Some(handle) => handle,
                None => {
                    let handle = spawn_procedural_material(ctx, settings);
                    ctx.lsystem_material_cache.insert(key, hash, handle.clone());
                    handle
                }
            }
        };
        slot_handles.insert(slot, handle);
    }

    // Backfill a shared fallback for any material id produced by the geometry
    // (branch buckets or baked-in prop buckets) that the generator's
    // `materials` map doesn't define. Without this, the per-use
    // `materials.add(..)` fallback below would allocate a fresh
    // material for every scatter instance - attacker-crafted
    // geometry with unmapped ids + a scatter of 100k would otherwise push
    // millions of unique materials into the asset registry in a single frame.
    // We route through `lsystem_material_cache` so every scatter instance of
    // this generator shares one handle. `FALLBACK_SENTINEL_HASH` is
    // intentionally a value `part_material_fingerprint` cannot return, so a later
    // record edit that *adds* a real `SovereignMaterialSettings` for the slot
    // triggers a rebuild instead of reusing the bare default.
    const FALLBACK_SENTINEL_HASH: u64 = u64::MAX;
    // A palette slot's (above): another value the fingerprint cannot be.
    const PALETTE_SENTINEL_HASH: u64 = u64::MAX - 1;
    let referenced_ids: std::collections::HashSet<u16> =
        mesh_bucket_handles.iter().map(|(id, _)| *id).collect();
    for id in referenced_ids {
        if slot_handles.contains_key(&id) {
            continue;
        }
        let key = (generator_ref.to_string(), id);
        ctx.lsystem_cache_touched.insert(key.clone());
        let handle = match ctx
            .lsystem_material_cache
            .get_if(&key, FALLBACK_SENTINEL_HASH)
        {
            Some(handle) => handle,
            None => {
                let h = ctx
                    .materials
                    .add(weathered(StandardMaterial::default(), ctx.weathers));
                ctx.lsystem_material_cache
                    .insert(key, FALLBACK_SENTINEL_HASH, h.clone());
                h
            }
        };
        slot_handles.insert(id, handle);
    }

    // Each mesh bucket is a real ECS entity, so it contributes to the
    // room-wide spawn budget. Props are baked into these buckets at build
    // time (#812), so the count is now just `1 + bucket count` per tree -
    // the term that used to explode (one entity per leaf) is gone, and with
    // it the per-frame `BinnedRenderPhase` churn (#811). The budget guard
    // stays as belt-and-braces against a pathological material count.
    //
    // A room's plants are pictured for the distance (#2090): what each part
    // is painted with goes on it, and the parts on their parent. Not an
    // avatar's, which is never far enough to matter.
    let pictured = !ctx.avatar_mode || ctx.weathers;
    let mut parts = Vec::new();
    for (material_id, mesh_handle) in mesh_bucket_handles.iter() {
        if budget_exceeded(*ctx.entities_spawned, ctx.budget_warned) {
            break;
        }
        let material = slot_handles.get(material_id).cloned().unwrap_or_else(|| {
            ctx.materials
                .add(weathered(StandardMaterial::default(), ctx.weathers))
        });

        // NB: no `RoomEntity` marker on child meshes. The parent below
        // carries it, and Bevy 0.18's recursive `despawn` tears down
        // children automatically. Marking children with `RoomEntity` too
        // causes the logout / room-rebuild cleanup queries to yield both
        // parent and child, and whichever lands first cascades the
        // despawn, leaving the other as an "entity despawned" warning.
        let painted = pictured.then(|| {
            ctx.copy
                .painted(&material, || match lsys_materials.get(material_id) {
                    // A palette's slot and a picture from the web have no
                    // recipe to draw from.
                    Some(_) if ctx.palette.is_some() => None,
                    Some(settings) => match &settings.texture {
                        SovereignTextureConfig::Referenced { .. } => None,
                        texture => Some(texture.to_texture_config()),
                    },
                    None => Some(bevy_symbios_texture::TextureConfig::None),
                })
        });
        let mut child_cmd = ctx.commands.spawn((
            Mesh3d(mesh_handle.clone()),
            MeshMaterial3d(material),
            Transform::IDENTITY,
        ));
        // Foliage buckets sway; bark and everything else stays rigid (#916).
        // The marker is all this path does - `wind::attach_wind_materials`
        // swaps in the extended material once the source material exists,
        // which it cannot do here because a procedural material's textures
        // are still baking at spawn time.
        //
        // The bucket is spawned at `Transform::IDENTITY` under a parent
        // anchored at the plant's base, so the shader's "height above the
        // entity origin" is height above the ground - which is exactly what
        // `WindSway::Branch` expects.
        if swaying_slots.contains(material_id) {
            child_cmd.insert(crate::wind::WindSway::Branch);
        }
        if let Some(painted) = painted {
            child_cmd.insert(painted);
        }
        let child = child_cmd.id();
        parts.push(child);
        ctx.commands.entity(parent).add_child(child);
        // A scattered plant's bucket takes its copy's draw distance (#1480).
        ctx.note_part(child, mesh_handle, &Transform::IDENTITY);
        *ctx.entities_spawned = ctx.entities_spawned.saturating_add(1);
    }

    if pictured && !parts.is_empty() {
        ctx.commands
            .entity(parent)
            .insert(super::far_tree::Grown { look: None, parts });
    }

    // Trait application is now owned by `dispatch_top_level` in compile.rs
    // so a Construct containing an L-system doesn't accidentally double-
    // attach traits (they belong to the Construct, not its internal nodes).
    let _ = ctx.heightmap;
    Some(parent)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A real seeded tree species' L-system fields, exactly as the room
    /// deriver builds them - grammar fields plus the prop mapping and prop
    /// scale that now feed the baked geometry (#812).
    #[allow(clippy::type_complexity)]
    fn ternary_props(
        iterations_override: Option<u32>,
    ) -> (
        String,
        String,
        u32,
        u64,
        Fp,
        Fp,
        Fp,
        Fp,
        Option<Fp3>,
        HashMap<u16, PropMeshType>,
        Fp,
    ) {
        let entry =
            crate::catalogue::by_slug("lsys_ternary_props").expect("seeded species in catalogue");
        let generator = entry.build("did:test:estimate");
        let GeneratorKind::LSystem {
            source_code,
            finalization_code,
            iterations,
            seed,
            angle,
            step,
            width,
            elasticity,
            tropism,
            prop_mappings,
            prop_scale,
            ..
        } = generator.kind
        else {
            panic!("lsys_ternary_props is an L-system");
        };
        (
            source_code,
            finalization_code,
            iterations_override.unwrap_or(iterations),
            seed,
            angle,
            step,
            width,
            elasticity,
            tropism,
            prop_mappings,
            prop_scale,
        )
    }

    /// #829: grammar failures surface as `Err` with the same line-numbered
    /// message the log carries, so the editor forge can render them; a
    /// clean grammar still expands.
    #[test]
    fn grammar_errors_surface_as_line_numbered_results() {
        // A malformed directive on line 2 (line 1 is a comment).
        let broken = "// a comment\n#thisisnotadirective";
        let err = expand_lsystem_skeleton(
            broken,
            "",
            0,
            1,
            Fp(25.0),
            Fp(1.0),
            Fp(0.1),
            Fp(0.0),
            None,
            "test_gen",
        )
        .expect_err("malformed directive must be rejected");
        assert!(err.contains("line 2"), "error names the line: {err}");

        // An axiom-only grammar with zero iterations expands cleanly.
        let ok = expand_lsystem_skeleton(
            "omega: F",
            "",
            0,
            1,
            Fp(25.0),
            Fp(1.0),
            Fp(0.1),
            Fp(0.0),
            None,
            "test_gen",
        );
        assert!(ok.is_ok(), "trivial grammar expands: {ok:?}");

        // No axiom at all -> empty state, reported rather than silent.
        let empty = expand_lsystem_skeleton(
            "// nothing",
            "",
            0,
            1,
            Fp(25.0),
            Fp(1.0),
            Fp(0.1),
            Fp(0.0),
            None,
            "test_gen",
        )
        .expect_err("empty state must be reported");
        assert!(empty.contains("empty state"), "{empty}");
    }

    /// The estimator must count exactly what the geometry builder produces:
    /// one root + one bucket entity per distinct material mesh (props are
    /// baked into those buckets, #812). This is the parity that lets the
    /// seeded-room clamp (#810) and the `--room-census` agree with the real
    /// compile.
    #[test]
    fn entity_estimate_matches_built_geometry() {
        let (src, fin, iters, seed, angle, step, width, elasticity, tropism, mappings, scale) =
            ternary_props(None);
        let buckets = build_lsystem_geometry(
            &src, &fin, iters, seed, angle, step, width, elasticity, tropism, 4, &mappings, scale,
            "test",
        )
        .expect("species grammar builds");
        let estimate = lsystem_entity_estimate(
            &src, &fin, iters, seed, angle, step, width, elasticity, tropism, "test",
        )
        .expect("species grammar estimates");
        assert_eq!(estimate, 1 + buckets.len() as u64);
    }

    /// Props are merged into their material bucket's mesh rather than spawned
    /// as one entity each (#812): folding them in must add vertices, and no
    /// prop escapes the bucket set.
    #[test]
    fn props_are_baked_into_material_buckets() {
        let (src, fin, iters, seed, angle, step, width, elasticity, tropism, mappings, scale) =
            ternary_props(None);
        let verts = |b: &[(u16, Mesh)]| b.iter().map(|(_, m)| m.count_vertices()).sum::<usize>();

        // `prop_scale = 0` collapses every prop, so this is the branch-only
        // geometry; the real scale bakes the props in on top of it.
        let trunk_only = build_lsystem_geometry(
            &src,
            &fin,
            iters,
            seed,
            angle,
            step,
            width,
            elasticity,
            tropism,
            4,
            &mappings,
            Fp(0.0),
            "test",
        )
        .expect("trunk geometry builds");
        let merged = build_lsystem_geometry(
            &src, &fin, iters, seed, angle, step, width, elasticity, tropism, 4, &mappings, scale,
            "test",
        )
        .expect("merged geometry builds");

        assert!(
            verts(&merged) > verts(&trunk_only),
            "baking props should add vertices (trunk={}, merged={})",
            verts(&trunk_only),
            verts(&merged),
        );
        // Every bucket the trunk produced is still present; props may add
        // more (a prop material with no branch geometry), never fewer.
        assert!(merged.len() >= trunk_only.len());
    }

    /// Stepping iterations down must never *increase* the estimate - the
    /// monotonicity the per-tree budget loop in `pds::room` relies on to make
    /// progress. Before #812 props dominated the count and it shrank sharply
    /// with iterations; now props bake into buckets, so the count is bound by
    /// the (near iteration-invariant) distinct-material set and the budget
    /// rarely binds - but the loop still needs "fewer iterations ⇒ no more
    /// entities" to hold.
    #[test]
    fn entity_estimate_does_not_grow_when_iterations_drop() {
        let (src, fin, iters, seed, angle, step, width, elasticity, tropism, _mappings, _scale) =
            ternary_props(None);
        let hi = lsystem_entity_estimate(
            &src, &fin, iters, seed, angle, step, width, elasticity, tropism, "test",
        )
        .expect("estimates at shipped iterations");
        let lo = lsystem_entity_estimate(
            &src,
            &fin,
            iters.saturating_sub(2).max(2),
            seed,
            angle,
            step,
            width,
            elasticity,
            tropism,
            "test",
        )
        .expect("estimates at reduced iterations");
        assert!(
            lo <= hi,
            "reducing iterations must not increase the estimate (lo={lo}, hi={hi})"
        );
    }

    /// The grammar of the review (#2069): 285 bytes as a record, inside every
    /// limit of the sanitiser, that draws millions of triangles.
    const HOSTILE: &str = "omega: A\na1: A -> + F A A A";

    #[allow(clippy::type_complexity)]
    fn fitted(source: &str, iterations: u32, sides: u32, allowed: Cost) -> Fitted {
        fit_lsystem(
            source,
            "",
            iterations,
            1,
            Fp(20.0),
            Fp(0.01),
            Fp(0.01),
            Fp(0.0),
            None,
            sides,
            &HashMap::new(),
            Fp(0.1),
            "test",
            allowed,
        )
        .expect("a sound grammar")
    }

    fn triangles(meshes: &[(u16, Mesh)]) -> u64 {
        meshes
            .iter()
            .map(|(_, mesh)| mesh.indices().map_or(0, |i| i.len() as u64 / 3))
            .sum()
    }

    /// What is counted before meshing is what the mesher makes: every
    /// L-system of the Catalogue, props and all (#2069).
    #[test]
    fn what_is_counted_is_what_is_meshed() {
        let (mut counted, mut exact) = (0, 0);
        for entry in crate::catalogue::ENTRIES {
            let kind = entry.build("did:test:count").kind;
            let GeneratorKind::LSystem {
                source_code,
                finalization_code,
                iterations,
                seed,
                angle,
                step,
                width,
                elasticity,
                tropism,
                prop_mappings,
                prop_scale,
                mesh_resolution,
                ..
            } = &kind
            else {
                continue;
            };
            let built = build_lsystem_geometry(
                source_code,
                finalization_code,
                *iterations,
                *seed,
                *angle,
                *step,
                *width,
                *elasticity,
                *tropism,
                *mesh_resolution,
                prop_mappings,
                *prop_scale,
                entry.slug(),
            )
            .expect("builds");
            // A plant that is all branching and hardly any wood costs what
            // growing it does, which is more than its triangles.
            let cost = whole_cost(&kind).expect("builds");
            let drawn = triangles(&built);
            assert!(cost >= drawn, "{}: {cost} for {drawn}", entry.slug());
            counted += 1;
            exact += usize::from(cost == drawn);
        }
        assert!(counted >= 5, "the premise: L-systems in the Catalogue");
        assert!(2 * exact > counted, "{exact} of {counted} to the triangle");
    }

    /// Fewer sides first, then fewer steps of growth, and last a plain box;
    /// what comes out always fits (#2069).
    #[test]
    fn a_grammar_too_heavy_loses_sides_then_steps_and_is_a_box_at_last() {
        // Seven steps, 32 sides: 1,093 pieces or so.
        let whole = fitted(HOSTILE, 7, 32, Cost::MAX);
        let cost = whole.paid.cost;
        assert_eq!(whole.paid.reduced, None);

        assert_eq!(fitted(HOSTILE, 7, 32, cost).paid.reduced, None, "it fits");

        let sides = fitted(HOSTILE, 7, 32, cost / 2);
        assert!(
            matches!(
                sides.paid.reduced,
                Some(Reduced::Sides {
                    sides: 15..=16,
                    of: 32
                })
            ),
            "{:?}",
            sides.paid
        );
        let steps = fitted(HOSTILE, 7, 32, cost / 40);
        assert!(
            matches!(
                steps.paid.reduced,
                Some(Reduced::Steps {
                    steps: 3..=6,
                    of: 7,
                    ..
                })
            ),
            "{:?}",
            steps.paid
        );
        // Never less than one long branch.
        let long = format!("omega: {}", "F ".repeat(500));
        let boxed = fitted(&long, 0, 32, 1000);
        assert_eq!(boxed.paid.reduced, Some(Reduced::StandIn));
        assert!(boxed.skeleton.is_none());
        for made in [&sides, &steps, &boxed] {
            assert!(made.paid.cost <= made.paid.given, "{:?}", made.paid);
        }
        let (skeleton, with) = steps.skeleton.as_ref().expect("a plant");
        let drawn = mesh_skeleton(skeleton, *with, &HashMap::new(), Fp(0.1));
        assert!(triangles(&drawn) <= cost / 40);
        assert_eq!(triangles(&stand_in_box(Fp(0.01), Fp(0.01))), STAND_IN_UNITS);
    }

    /// The record that stopped a client for over a minute costs a body no
    /// more than its budget, at any number of steps the sanitiser lets by -
    /// and so does one that grows without drawing anything (#2069).
    #[test]
    fn no_grammar_costs_more_than_it_may() {
        let budget = crate::world_builder::grammar_budget::BODY_BUDGET;
        for source in [
            HOSTILE,
            "omega: A\na1: A -> A A A A A A A A",
            "omega: F\na1: F -> F F F F F F F F F F F F F F F F",
        ] {
            for iterations in [9, 11, 12] {
                let made = fitted(source, iterations, 32, budget);
                assert!(made.paid.cost <= budget, "{source}: {:?}", made.paid);
                assert!(made.paid.reduced.is_some(), "{source}: {:?}", made.paid);
                if let Some((skeleton, sides)) = &made.skeleton {
                    let drawn = tube_pieces(skeleton) * 2 * u64::from(*sides);
                    assert!(drawn <= budget, "{source}: {drawn} triangles");
                }
            }
        }
    }

    /// What a triangle and a symbol take, which the budgets are weighed by.
    #[test]
    #[ignore = "a measurement, not a check"]
    fn what_growing_and_meshing_take() {
        let clock = std::time::Instant::now;
        for (name, source, iterations) in [
            ("branching", HOSTILE, 9),
            ("grows only", "omega: A\na1: A -> A A A A", 9),
        ] {
            let start = clock();
            let made = fitted(source, iterations, 32, Cost::MAX);
            let grown = start.elapsed();
            let Some((skeleton, sides)) = made.skeleton else {
                panic!("whole");
            };
            let start = clock();
            let drawn = triangles(&mesh_skeleton(&skeleton, sides, &HashMap::new(), Fp(0.1)));
            println!(
                "{name}: grown in {grown:?}, {drawn} triangles meshed in {:?}, {:?}",
                start.elapsed(),
                made.paid
            );
        }
        for iterations in [11, 12] {
            let budget = crate::world_builder::grammar_budget::BODY_BUDGET;
            let start = clock();
            let made = fitted(HOSTILE, iterations, 32, budget);
            let fit = start.elapsed();
            if let Some((skeleton, sides)) = &made.skeleton {
                mesh_skeleton(skeleton, *sides, &HashMap::new(), Fp(0.1));
            }
            println!(
                "{iterations} steps within {budget}: fitted in {fit:?}, all in {:?}, {:?}",
                start.elapsed(),
                made.paid
            );
        }
    }
}
