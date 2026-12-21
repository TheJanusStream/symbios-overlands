//! The zones' volumes in the World Editor (#1990, Group 30 slice D).
//!
//! A zone is invisible to its runtime's eye - a volume entered by the
//! body's centre - and its frame, when it draws one, marks only its edges
//! (and an inert zone draws none at all). So while the World Editor is
//! open on the owner's own world, every zone node draws its volume as
//! translucent lines in the editor's overlay ([`EditorOverlayGizmos`],
//! drawn in front of the scene like the selection boxes), with its role and
//! gate order written over it: green for a start, amber for a gate, white
//! for a finish, grey for a zone that runs nothing (no course, a copy of a
//! scatter, a course past the per-world cap, a value this build does not
//! know).
//!
//! The volume stands on the node's origin, from `y = 0` up to its height
//! ([`ZoneVolume::centre_local`]), placed by the node's `GlobalTransform`
//! as the runtime places it - a scaled, turned or sheared node scales,
//! turns or shears it alike. Every zone node a room spawns carries a
//! [`ZoneOutline`] (`looks::spawn_zone`); an avatar's or an instance set's
//! template carries none.
//!
//! This module is the pure half: what an outline is and its lines, words
//! and colour. The drawing is the editor overlay's own (the `zones` system
//! of [`crate::editor_gizmo`]), behind the edit gate the selection boxes
//! use, which only the editor's surfaces may read.
//!
//! [`EditorOverlayGizmos`]: crate::editor_gizmo::EditorOverlayGizmos

use bevy::prelude::*;

use crate::pds::{ZoneRole, ZoneShape};

use super::geometry::ZoneVolume;

/// What the World Editor draws of a zone node: its volume, its role and
/// order, and whether it runs. On every zone node of a room, running or
/// not.
#[derive(Component, Clone, Debug, PartialEq)]
pub struct ZoneOutline {
    /// The volume in the node's frame. An `Unknown` shape draws nothing.
    pub volume: ZoneVolume,
    /// Start, gate or finish.
    pub role: ZoneRole,
    /// A gate's place in its course.
    pub order: u32,
    /// Whether the compile's roster runs it.
    pub runs: bool,
}

/// How many straight pieces draw a cylinder's ring.
const RING_SEGMENTS: usize = 24;

/// The outline's lines, in the node's frame: the volume's edges, and two
/// fainter rings round it at a third and two thirds of its height so it
/// reads as a volume rather than a box of wire. Each line is `(from, to,
/// faint)`. Empty for an `Unknown` shape.
pub fn outline_lines(volume: &ZoneVolume) -> Vec<(Vec3, Vec3, bool)> {
    let size = volume.size;
    let (hx, h, hz) = (size.x * 0.5, size.y, size.z * 0.5);
    let mut lines = Vec::new();
    match volume.shape {
        ZoneShape::Box => {
            let ring = |y: f32| {
                [
                    Vec3::new(-hx, y, -hz),
                    Vec3::new(hx, y, -hz),
                    Vec3::new(hx, y, hz),
                    Vec3::new(-hx, y, hz),
                ]
            };
            let (foot, top) = (ring(0.0), ring(h));
            for i in 0..4 {
                let j = (i + 1) % 4;
                lines.push((foot[i], foot[j], false));
                lines.push((top[i], top[j], false));
                lines.push((foot[i], top[i], false));
            }
            for y in [h / 3.0, h * 2.0 / 3.0] {
                let mid = ring(y);
                for i in 0..4 {
                    lines.push((mid[i], mid[(i + 1) % 4], true));
                }
            }
        }
        ZoneShape::Cylinder => {
            let r = hx;
            let point = |i: usize, y: f32| {
                let a = i as f32 * std::f32::consts::TAU / RING_SEGMENTS as f32;
                Vec3::new(r * a.cos(), y, r * a.sin())
            };
            for i in 0..RING_SEGMENTS {
                let j = (i + 1) % RING_SEGMENTS;
                lines.push((point(i, 0.0), point(j, 0.0), false));
                lines.push((point(i, h), point(j, h), false));
                for y in [h / 3.0, h * 2.0 / 3.0] {
                    lines.push((point(i, y), point(j, y), true));
                }
            }
            for i in (0..RING_SEGMENTS).step_by(RING_SEGMENTS / 4) {
                lines.push((point(i, 0.0), point(i, h), false));
            }
        }
        ZoneShape::Unknown => {}
    }
    lines
}

/// The words written over a zone: `START`, `GATE 3`, `FINISH`, `AREA`, and
/// `OFF` after them for a zone that runs nothing. The overlay's stroke font has
/// only ASCII, so a course's own name is left to the panel.
pub fn outline_label(outline: &ZoneOutline) -> String {
    let role = match outline.role {
        ZoneRole::Start => "START".to_owned(),
        ZoneRole::Gate => format!("GATE {}", outline.order),
        ZoneRole::Finish => "FINISH".to_owned(),
        ZoneRole::Area => "AREA".to_owned(),
        ZoneRole::Unknown => "?".to_owned(),
    };
    if outline.runs {
        role
    } else {
        format!("{role} (OFF)")
    }
}

/// The outline's colour (sRGB) for its role: the frames' signal colours,
/// grey for a zone that runs nothing.
pub fn outline_rgb(outline: &ZoneOutline) -> [f32; 3] {
    if !outline.runs {
        return [0.62, 0.62, 0.62];
    }
    match outline.role {
        ZoneRole::Start => [0.3, 0.92, 0.42],
        ZoneRole::Gate => [1.0, 0.72, 0.2],
        ZoneRole::Finish => [0.96, 0.96, 0.96],
        ZoneRole::Area => [0.45, 0.7, 1.0],
        ZoneRole::Unknown => [0.62, 0.62, 0.62],
    }
}

/// The words written over a piece a game hides, in the World Editor
/// (#2021): `hidden by <game>`. The overlay's stroke font has only ASCII,
/// so any other letter of the game's name is written `?`.
pub fn hidden_label(game: &str) -> String {
    let name: String = game
        .chars()
        .map(|c| {
            if c.is_ascii_graphic() || c == ' ' {
                c
            } else {
                '?'
            }
        })
        .collect();
    format!("hidden by {name}")
}

/// The colour (sRGB) of a hidden piece's box and label in the World
/// Editor: a violet no zone's role takes.
pub const HIDDEN_RGB: [f32; 3] = [0.78, 0.5, 1.0];

#[cfg(test)]
mod tests {
    use super::*;

    fn outline(shape: ZoneShape, role: ZoneRole, runs: bool) -> ZoneOutline {
        ZoneOutline {
            volume: ZoneVolume {
                shape,
                size: Vec3::new(6.0, 4.0, 2.0),
            },
            role,
            order: 3,
            runs,
        }
    }

    /// The outline stands on the node's origin, from its foot to its
    /// height, and reaches the volume's sides: drawn where the runtime
    /// tests it.
    #[test]
    fn the_outline_stands_on_the_origin_and_fills_the_volume() {
        for shape in [ZoneShape::Box, ZoneShape::Cylinder] {
            let volume = outline(shape, ZoneRole::Gate, true).volume;
            let lines = outline_lines(&volume);
            assert!(!lines.is_empty());
            let (mut lo, mut hi) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
            for (a, b, _) in &lines {
                for p in [a, b] {
                    lo = lo.min(*p);
                    hi = hi.max(*p);
                    assert!(
                        volume.contains_local(*p * 0.9999 + volume.centre_local() * 0.0001),
                        "{shape:?}: {p} is outside the volume"
                    );
                }
            }
            assert!(
                lo.y.abs() < 1e-5 && (hi.y - 4.0).abs() < 1e-5,
                "{shape:?}: {lo} {hi}"
            );
            assert!(
                (hi.x - 3.0).abs() < 1e-4 && (lo.x + 3.0).abs() < 1e-4,
                "{shape:?}"
            );
            assert!(lines.iter().any(|l| l.2), "{shape:?}: faint rings");
        }
        assert!(
            outline_lines(&outline(ZoneShape::Unknown, ZoneRole::Gate, true).volume).is_empty()
        );
    }

    #[test]
    fn the_label_names_the_role_and_the_order() {
        assert_eq!(
            outline_label(&outline(ZoneShape::Box, ZoneRole::Start, true)),
            "START"
        );
        assert_eq!(
            outline_label(&outline(ZoneShape::Box, ZoneRole::Gate, true)),
            "GATE 3"
        );
        assert_eq!(
            outline_label(&outline(ZoneShape::Box, ZoneRole::Finish, true)),
            "FINISH"
        );
        assert_eq!(
            outline_label(&outline(ZoneShape::Box, ZoneRole::Gate, false)),
            "GATE 3 (OFF)"
        );
        // An area (#2021) is labelled as one, its order left out, and an
        // inert one as an inert zone is.
        assert_eq!(
            outline_label(&outline(ZoneShape::Box, ZoneRole::Area, true)),
            "AREA"
        );
        assert_eq!(
            outline_label(&outline(ZoneShape::Cylinder, ZoneRole::Area, false)),
            "AREA (OFF)"
        );
    }

    /// A hidden piece's label names its game in the overlay's ASCII, and its
    /// colour is no zone's.
    #[test]
    fn a_hidden_piece_is_labelled_by_its_game() {
        assert_eq!(hidden_label("Tower"), "hidden by Tower");
        assert_eq!(hidden_label("Gärten"), "hidden by G?rten");
        for role in [
            ZoneRole::Start,
            ZoneRole::Gate,
            ZoneRole::Finish,
            ZoneRole::Area,
        ] {
            for runs in [true, false] {
                assert_ne!(
                    outline_rgb(&outline(ZoneShape::Box, role, runs)),
                    HIDDEN_RGB
                );
            }
        }
    }

    /// A zone that runs nothing is grey whatever its role; a running one
    /// takes its role's colour.
    #[test]
    fn a_zone_that_runs_nothing_is_grey() {
        let grey = outline_rgb(&outline(ZoneShape::Box, ZoneRole::Start, false));
        assert_eq!(
            grey,
            outline_rgb(&outline(ZoneShape::Box, ZoneRole::Finish, false))
        );
        let roles = [
            ZoneRole::Start,
            ZoneRole::Gate,
            ZoneRole::Finish,
            ZoneRole::Area,
        ]
        .map(|role| outline_rgb(&outline(ZoneShape::Box, role, true)));
        assert!(roles.iter().all(|rgb| *rgb != grey));
        // An area takes a colour of its own (#2021).
        for (i, a) in roles.iter().enumerate() {
            for b in &roles[i + 1..] {
                assert_ne!(a, b);
            }
        }
    }
}
