//! The openings of a world in the World Editor's overlay (#2101).
//!
//! An opening has no look of its own: its owner builds the door round it. So
//! while the World Editor is open on the owner's own world, each is drawn as
//! the size it has, with an arrow to its front - the side one goes in from and
//! comes out to - and its name over it: green while it is open, amber while it
//! is shut, grey while it is being asked about or a game hides it. Behind the gate the zone volumes are ([`super::zones`]).

use bevy::prelude::*;

use crate::crossing::Opening;
use crate::crossing::door::{Gate, Verdict};

/// The label's letter height (m) and how far the arrow reaches (m).
const LABEL_M: f32 = 0.5;
const ARROW_M: f32 = 1.5;

pub(super) fn draw_openings(
    mut gizmos: Gizmos<super::EditorOverlayGizmos>,
    access: crate::ui::toolbar::RoomEditAccess,
    openings: Query<(&Opening, &Gate, &GlobalTransform)>,
    camera: Query<&GlobalTransform, crate::camera::IsWorldCamera>,
) {
    if openings.is_empty() || !access.can_edit_room() {
        return;
    }
    let eye = camera.iter().next().map(GlobalTransform::translation);
    for (opening, gate, transform) in &openings {
        let world = transform.affine();
        let color = match gate.verdict {
            Verdict::Open | Verdict::ArriveOnly => Color::srgba(0.35, 0.95, 0.45, 0.85),
            Verdict::Asking | Verdict::Hidden => Color::srgba(0.75, 0.8, 0.85, 0.85),
            Verdict::Shut(_) => Color::srgba(1.0, 0.7, 0.2, 0.85),
        };
        for (from, to) in lines(opening.size) {
            gizmos.line(
                world.transform_point3(from),
                world.transform_point3(to),
                color,
            );
        }
        let front = Vec3::new(0.0, 0.05, -0.5 * opening.size.z);
        gizmos.arrow(
            world.transform_point3(front),
            world.transform_point3(front + Vec3::NEG_Z * ARROW_M),
            color,
        );
        let Some(eye) = eye else { continue };
        let above = world.transform_point3(Vec3::Y * opening.size.y) + Vec3::Y * (LABEL_M * 0.8);
        let away = above - eye;
        let facing = Transform::from_translation(above).looking_to(
            Vec3::new(away.x, 0.0, away.z).normalize_or(Vec3::NEG_Z),
            Vec3::Y,
        );
        gizmos.text(
            Isometry3d::new(above, facing.rotation),
            label(opening),
            LABEL_M,
            Vec2::ZERO,
            color.with_alpha(0.95),
        );
    }
}

fn label(opening: &Opening) -> &str {
    if opening.half.name.is_empty() {
        "Opening"
    } else {
        &opening.half.name
    }
}

/// The edges of an opening `size` wide, high and deep, on the middle of its
/// floor: four where it is a line to cross, twelve where it is a space.
fn lines(size: Vec3) -> Vec<(Vec3, Vec3)> {
    let (x, y, z) = (0.5 * size.x, size.y, 0.5 * size.z);
    let frame = |z: f32| {
        let [a, b, c, d] = [(-x, 0.0), (x, 0.0), (x, y), (-x, y)].map(|(x, y)| Vec3::new(x, y, z));
        [(a, b), (b, c), (c, d), (d, a)]
    };
    let mut out = frame(-z).to_vec();
    if size.z > 0.0 {
        out.extend(frame(z));
        for (x, y) in [(-x, 0.0), (x, 0.0), (x, y), (-x, y)] {
            out.push((Vec3::new(x, y, -z), Vec3::new(x, y, z)));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_has_four_edges_and_a_space_twelve() {
        let flat = lines(Vec3::new(3.0, 2.0, 0.0));
        assert_eq!(flat.len(), 4);
        assert!(flat.iter().all(|(a, b)| a.y >= 0.0 && b.y <= 2.0));
        assert_eq!(lines(Vec3::new(3.0, 2.0, 1.0)).len(), 12);
    }
}
