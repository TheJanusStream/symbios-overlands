//! The glow and the dim (#1989, Group 30 slice C): during a run, the
//! running course's frames show the visitor where to go - for this visitor
//! only, as everything of a run is.
//!
//! - A gate already passed dims.
//! - The gate or gates of the next order glow (several zones of one order
//!   are alternatives, so all of them light).
//! - Once every gate is passed, the finish glows.
//! - Every other frame - a start, a gate further on, any zone of another
//!   course, every frame while no run goes - is as built.
//!
//! [`zone_shade`] decides it, a pure function of the run
//! ([`RunProgress::next_gate`]) and the zone. [`shade_zones`] carries it out
//! by swapping the material on each frame part the looks spawned
//! ([`FramePaint`] keeps the part's built paint to swap from), using the
//! shared variants [`LookAssets`] makes on first use, and only on a zone
//! whose shade changed ([`ZoneShaded`] remembers the last one painted), so
//! a run touches a handful of materials at each gate and none in between.
//!
//! An inert zone has no [`PlayZone`] and no frame, and is never touched; a
//! zone drawn with `look: none` has no parts to re-paint. The variants are
//! plain `StandardMaterial`s that take no weather, like the built paints
//! (slice B's rule).

use bevy::prelude::*;

use crate::pds::ZoneRole;

use super::looks::{FramePaint, LookAssets};
use super::{PlayProgress, PlayZone, RunProgress};

/// How a zone's frame is painted.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Shade {
    /// As the looks built it.
    #[default]
    AsBuilt,
    /// Dimmed: a gate already passed.
    Dim,
    /// Glowing: the gate or finish to make for.
    Glow,
}

/// The shade a zone's frame was last painted in: on every running zone's
/// node, from its spawn ([`PlayZone`] requires it).
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ZoneShaded(pub Shade);

/// The shade `zone` takes while `run` goes (or none does): see the module
/// docs.
pub fn zone_shade(run: Option<&RunProgress>, zone: &PlayZone) -> Shade {
    let Some(run) = run.filter(|run| run.course == zone.course) else {
        return Shade::AsBuilt;
    };
    match (zone.role, run.next_gate) {
        (ZoneRole::Gate, Some(next)) if zone.order < next => Shade::Dim,
        (ZoneRole::Gate, Some(next)) if zone.order == next => Shade::Glow,
        (ZoneRole::Gate, None) => Shade::Dim,
        (ZoneRole::Finish, None) => Shade::Glow,
        _ => Shade::AsBuilt,
    }
}

/// Re-paint the frame of each running zone whose shade changed: see the
/// module docs. Looks only when the progress changed or a zone arrived.
pub(crate) fn shade_zones(
    progress: Option<Res<PlayProgress>>,
    looks: Option<ResMut<LookAssets>>,
    materials: Option<ResMut<Assets<StandardMaterial>>>,
    arrived: Query<(), Added<PlayZone>>,
    mut zones: Query<(&PlayZone, &mut ZoneShaded, Option<&Children>)>,
    mut parts: Query<(&FramePaint, &mut MeshMaterial3d<StandardMaterial>)>,
) {
    let (Some(mut looks), Some(mut materials)) = (looks, materials) else {
        return;
    };
    let changed = progress
        .as_ref()
        .is_some_and(|progress| progress.is_changed());
    if !changed && arrived.is_empty() {
        return;
    }
    let run = progress
        .as_deref()
        .and_then(|progress| progress.run.as_ref());
    for (zone, mut shaded, children) in &mut zones {
        let shade = zone_shade(run, zone);
        if shaded.0 == shade {
            continue;
        }
        shaded.0 = shade;
        for child in children.into_iter().flatten() {
            if let Ok((paint, mut material)) = parts.get_mut(*child) {
                material.0 = looks.shaded(paint.0, shade, &mut materials);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pds::{ZoneShape, ZoneVehicles};
    use crate::play::geometry::ZoneVolume;

    fn zone(course: &str, role: ZoneRole, order: u32) -> PlayZone {
        PlayZone {
            course: course.into(),
            role,
            order,
            vehicles: ZoneVehicles::Any,
            volume: ZoneVolume {
                shape: ZoneShape::Box,
                size: Vec3::ONE,
            },
        }
    }

    fn run(next_gate: Option<u32>) -> RunProgress {
        RunProgress {
            course: "loop".into(),
            passed: 0,
            gates: 3,
            next_gate,
            seconds: 0.0,
        }
    }

    #[test]
    fn passed_gates_dim_the_next_glow_and_then_the_finish() {
        let at_gate_2 = run(Some(2));
        let shade = |role, order| zone_shade(Some(&at_gate_2), &zone("loop", role, order));
        assert_eq!(shade(ZoneRole::Gate, 1), Shade::Dim);
        assert_eq!(shade(ZoneRole::Gate, 2), Shade::Glow);
        assert_eq!(shade(ZoneRole::Gate, 5), Shade::AsBuilt, "further on");
        assert_eq!(shade(ZoneRole::Finish, 0), Shade::AsBuilt);
        assert_eq!(shade(ZoneRole::Start, 0), Shade::AsBuilt);
        let home = run(None);
        let shade = |role, order| zone_shade(Some(&home), &zone("loop", role, order));
        assert_eq!(shade(ZoneRole::Gate, 1), Shade::Dim);
        assert_eq!(shade(ZoneRole::Gate, 5), Shade::Dim);
        assert_eq!(shade(ZoneRole::Finish, 0), Shade::Glow);
        assert_eq!(shade(ZoneRole::Start, 0), Shade::AsBuilt);
    }

    #[test]
    fn with_no_run_or_on_another_course_every_frame_is_as_built() {
        for role in [ZoneRole::Start, ZoneRole::Gate, ZoneRole::Finish] {
            assert_eq!(zone_shade(None, &zone("loop", role, 1)), Shade::AsBuilt);
            assert_eq!(
                zone_shade(Some(&run(None)), &zone("dash", role, 1)),
                Shade::AsBuilt
            );
            assert_eq!(
                zone_shade(Some(&run(Some(1))), &zone("dash", role, 1)),
                Shade::AsBuilt
            );
        }
        assert_eq!(
            zone_shade(Some(&run(None)), &zone("loop", ZoneRole::Unknown, 1)),
            Shade::AsBuilt
        );
    }

    /// Each shaded variant differs from the built paint, and a dimmed
    /// paint is darker than it.
    #[test]
    fn the_variants_differ_from_the_built_paint() {
        use super::super::looks::Paint;
        for paint in [
            Paint::Start,
            Paint::Gate,
            Paint::Post,
            Paint::FinishLight,
            Paint::FinishDark,
            Paint::Chequer,
        ] {
            let built = paint.shaded_material(Shade::AsBuilt);
            let dim = paint.shaded_material(Shade::Dim);
            let glow = paint.shaded_material(Shade::Glow);
            let luma = |c: Color| {
                let c = c.to_linear();
                c.red + c.green + c.blue
            };
            assert!(
                luma(dim.base_color) <= luma(built.base_color),
                "{paint:?} dims"
            );
            assert!(
                glow.emissive.red + glow.emissive.green > 1.0,
                "{paint:?} glows: {:?}",
                glow.emissive
            );
            assert_eq!(glow.base_color, built.base_color, "{paint:?}");
        }
    }
}
