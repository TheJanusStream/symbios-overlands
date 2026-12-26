//! How an L-system grows: its grammar derived step by step and walked by the
//! turtle to a skeleton, with no mesh and no world.
//!
//! The mesher (`world_builder::lsystem`) skins what grows here, and whoever
//! only needs to know how big a tree gets - the seeder, holding its stands to
//! a budget (#810) - asks here without drawing one.

use bevy::prelude::*;
use symbios::System;
use symbios_turtle_3d::{Skeleton, TurtleConfig, TurtleInterpreter};

use crate::pds::{Fp, Fp3};

/// Parse, derive and turtle-walk an L-system generator to its raw
/// [`Skeleton`] - the pure expansion (no ECS, no meshes) shared by the
/// mesher (`world_builder::lsystem`) and the seeded-room per-tree entity clamp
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
pub(crate) const MAX_LSYSTEM_STATE_LEN: usize = 1 << 20;

/// How a derivation ended.
pub(crate) enum Grown {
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
pub(crate) struct Growth {
    pub(crate) end: Grown,
    pub(crate) symbols: u64,
}

/// How much a derivation may write before it is stopped.
#[derive(Clone, Copy)]
pub(crate) struct GrowthCap {
    /// The most symbols of any one state.
    pub(crate) state: usize,
    /// The most symbols of all its states together: a grammar that stands
    /// still at a million symbols writes them again at every step.
    pub(crate) written: u64,
}

/// [`expand_lsystem_skeleton`] with no more written than `cap` allows.
#[allow(clippy::too_many_arguments)]
pub(crate) fn grow(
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
