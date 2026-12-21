//! The play kit's zone volumes in the World Editor's overlay (#1990, Group
//! 30 slice D).
//!
//! While the World Editor is open on the owner's own world, every zone node
//! of the room draws its volume as translucent lines, with its role and
//! gate order written over it, in front of the scene like the selection
//! boxes. What to draw - the lines, the words, the colour - is the play
//! kit's own and pure ([`crate::play::outline`]); this system only places
//! it by each node's `GlobalTransform` and decides when, behind the same
//! edit gate as [`super::highlight`]'s boxes. It lives here and not in the
//! play kit because that gate is the ui layer's (`RoomEditAccess`), which
//! only the editor's own surfaces may read in code.
//!
//! The same gate boxes every piece a game's rules hide (#2021) and writes
//! which game hides it over the box: [`draw_hidden_pieces`].

use bevy::prelude::*;

use crate::pds::ZoneShape;
use crate::play::outline::{ZoneOutline, outline_label, outline_lines, outline_rgb};

/// The edges' and the rings' opacity.
const EDGE_ALPHA: f32 = 0.7;
const RING_ALPHA: f32 = 0.25;

/// The label's letter height (m): a quarter of the zone's height, within
/// these bounds.
const LABEL_MIN_M: f32 = 0.5;
const LABEL_MAX_M: f32 = 2.5;

/// Draw every zone's volume and label while the World Editor is open on the
/// owner's own world (the gate the selection boxes use). Runs after
/// transform propagation, in the editor's `PostUpdate`.
pub(super) fn draw_zone_volumes(
    mut gizmos: Gizmos<super::EditorOverlayGizmos>,
    access: crate::ui::toolbar::RoomEditAccess,
    zones: Query<(&ZoneOutline, &GlobalTransform)>,
    camera: Query<&GlobalTransform, crate::camera::IsWorldCamera>,
) {
    if !access.can_edit_room() {
        return;
    }
    let eye = camera.iter().next().map(GlobalTransform::translation);
    for (outline, transform) in &zones {
        let world = transform.affine();
        let [r, g, b] = outline_rgb(outline);
        for (from, to, faint) in outline_lines(&outline.volume) {
            let alpha = if faint { RING_ALPHA } else { EDGE_ALPHA };
            gizmos.line(
                world.transform_point3(from),
                world.transform_point3(to),
                Color::srgba(r, g, b, alpha),
            );
        }
        if outline.volume.shape == ZoneShape::Unknown {
            continue;
        }
        // Over the volume's top, along the node's up, facing the camera.
        let height = world.matrix3.mul_vec3(Vec3::Y).length() * outline.volume.size.y;
        let letters = (height * 0.25).clamp(LABEL_MIN_M, LABEL_MAX_M);
        let above =
            world.transform_point3(Vec3::Y * outline.volume.size.y) + Vec3::Y * (letters * 0.8);
        let Some(eye) = eye else { continue };
        // `looking_to` turns -Z along the view, so +Z - the side the stroke
        // text is written on - faces the camera, kept upright.
        let away = above - eye;
        let facing = Transform::from_translation(above).looking_to(
            Vec3::new(away.x, 0.0, away.z).normalize_or(Vec3::NEG_Z),
            Vec3::Y,
        );
        gizmos.text(
            Isometry3d::new(above, facing.rotation),
            &outline_label(outline),
            letters,
            Vec2::ZERO,
            Color::srgba(r, g, b, 0.95),
        );
    }
}

/// The hidden piece's box opacity: fainter than a selection box, which
/// draws over it when the piece is selected.
const HIDDEN_BOX_ALPHA: f32 = 0.55;

/// The hidden piece's label height (m).
const HIDDEN_LABEL_M: f32 = 0.6;

/// Box every piece a game hides and write over it which game hides it
/// (#2021), while the World Editor is open on the owner's own world: how
/// the piece itself is drawn meanwhile is the play kit's one decision
/// ([`crate::play::rules::EDITOR_SIGHT`]); this only marks it. The box is a
/// selection box's bounds of the anchor's tree, world-aligned.
pub(super) fn draw_hidden_pieces(
    mut gizmos: Gizmos<super::EditorOverlayGizmos>,
    access: crate::ui::toolbar::RoomEditAccess,
    hidden: Option<Res<crate::play::rules::HiddenPieces>>,
    anchors: Query<(Entity, &crate::play::PlacedPiece)>,
    children: Query<&Children>,
    bounds_query: Query<(&bevy::camera::primitives::Aabb, &GlobalTransform)>,
    camera: Query<&GlobalTransform, crate::camera::IsWorldCamera>,
) {
    let Some(hidden) = hidden else { return };
    if hidden.is_empty() || !access.can_edit_room() {
        return;
    }
    let [r, g, b] = crate::play::outline::HIDDEN_RGB;
    let eye = camera.iter().next().map(GlobalTransform::translation);
    for (anchor, piece) in &anchors {
        let Some(game) = hidden.hidden_by(&piece.0) else {
            continue;
        };
        let Some((min, max)) =
            super::highlight::subtree_world_bounds(anchor, None, &children, &bounds_query)
        else {
            continue;
        };
        let center = (min + max) * 0.5;
        gizmos.cube(
            Transform {
                translation: center,
                rotation: Quat::IDENTITY,
                scale: (max - min).max(Vec3::splat(0.05)),
            },
            Color::srgba(r, g, b, HIDDEN_BOX_ALPHA),
        );
        let Some(eye) = eye else { continue };
        let above = Vec3::new(center.x, max.y + HIDDEN_LABEL_M, center.z);
        let away = above - eye;
        let facing = Transform::from_translation(above).looking_to(
            Vec3::new(away.x, 0.0, away.z).normalize_or(Vec3::NEG_Z),
            Vec3::Y,
        );
        gizmos.text(
            Isometry3d::new(above, facing.rotation),
            &crate::play::outline::hidden_label(game),
            HIDDEN_LABEL_M,
            Vec2::ZERO,
            Color::srgba(r, g, b, 0.95),
        );
    }
}
