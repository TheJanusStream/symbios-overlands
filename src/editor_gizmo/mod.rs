//! Bridge between the egui editors' selection state and the in-world 3D
//! transform gizmo. The gizmo itself is driven by `transform-gizmo-bevy`
//! - this module:
//!
//! * attaches a `GizmoTarget` to whichever entity the owner is currently
//!   editing, in either editor - Room editor: a `Placement::Absolute`
//!   root, or any node inside a named generator's tree; Avatar editor:
//!   any node in the local player's `visuals` tree, or one of their worn
//!   props (#1062) - and removes it from any previously-selected entity.
//! * commits the dragged `Transform` back into the live record on mouse
//!   release - `RoomRecord` for room edits, `LiveAvatarRecord` for avatar
//!   edits - so the downstream recompile, the Publish-to-PDS button and
//!   the peer broadcast all see the final pose exactly once per drag.
//!
//! **Three target kinds, three addressing schemes.** A room prim is a
//! `(generator_ref, path)` pair, an avatar visual is a `path` into the
//! record's own tree - and a worn prop is neither: it is a `(record rkey,
//! socket)` pair naming an attachment record of its own, hung off a rig
//! joint rather than off any visuals tree. That is why [`ActiveTarget`] has
//! a third variant instead of the attachment being folded into `Avatar`,
//! and why the prop's world ⇄ local conversions go through the carrying
//! joint's *rest* frame rather than through its (animated) parent.
//!
//! **Single-active-target invariant.** The two editors implement a click-
//! site mutex (selecting a row in one editor clears the other's
//! selection). This module reads both editor states each frame and
//! dispatches gizmo plumbing to whichever has a non-empty selection. If
//! both somehow do (mid-frame race), avatar wins - the locomotion-freeze
//! gate is keyed on avatar selection, so deferring to it preserves
//! physics behaviour.
//!
//! **Proximity Gizmo (room only).** A named room generator can be
//! referenced by many placements (e.g. a scatter of 50 houses). Attaching
//! a `GizmoTarget` to every live instance of a UI-selected node would
//! make `transform-gizmo-bevy` group the selection and rotate the group
//! around its centroid. Instead, we find the instance *closest to the
//! camera* and attach the gizmo there alone. When the drag commits, the
//! record update triggers a full room recompile and every other instance
//! reappears with the updated blueprint. Avatar visuals are local-only
//! and singular, so no proximity scan is needed there.
//!
//! **World-space detach.** `transform-gizmo-bevy` reads the target
//! entity's *local* `Transform` and treats it as the world pose - it has
//! no notion of `GlobalTransform`. A child prim deep in the blueprint
//! hierarchy would therefore render its gizmo at the prim's local offset
//! rather than at its actual world position. To bridge that, we remove
//! the prim's `ChildOf` link while the gizmo is attached and bake its
//! `GlobalTransform` into its local `Transform` so the two coincide. On
//! deselect (or commit) we walk back through the stored parent's
//! `GlobalTransform` to write a valid local transform into the recipe
//! (commit) or reparent and convert back (plain deselect). The same
//! detach/reattach machinery serves both room and avatar prims.
//!
//! The commit runs in `PostUpdate` so the `Transform` we read is the
//! final value after the gizmo's `Last`-schedule update system has
//! applied the frame's drag delta.
//!
//! ## Sub-module map
//!
//! * [`sync`] - per-frame target-resolution + `GizmoTarget`
//!   attach/detach + the world-space-detach trick.
//! * [`drag`] - drag-session state machine (rising / active / falling
//!   edges), Escape abort, copy-on-drag ghost rendering.
//! * [`commit`] - drag-end writeback into [`crate::pds::RoomRecord`] /
//!   [`crate::state::LiveAvatarRecord`] (placement vs prim split,
//!   copy-on-drag clone, path-walked transform overwrite, and the
//!   rest-frame attachment offset).
//! * [`blob`] - in-scene BlobGroup element editing (#705): wireframe
//!   surface swap, red/green per-element proxies, per-element gizmo
//!   targeting and the element writeback.
//! * [`context_menu`] - the right-click scene menu (#720): select item /
//!   select placement / create new at the hit point.
//! * [`highlight`] - selection wire boxes (#822 / W5): the selected
//!   node's subtree bright, sibling scatter instances dim, so the
//!   gizmo's blast radius is visible before a drag.
//! * [`lay`] - things laid along a line of clicked points (#2084), and
//!   [`shaping`] - the ground shaped by hand; [`on_ground`] is what the two
//!   have in common: points, dots, a finger beside the mouse.
//! * [`hold`] - whole thing or part (#2080): what a click takes, when it
//!   may, and the item of its own a copy can be given.
//! * [`bar`] - the small bar beside what is held (#2080): move, turn, size,
//!   copy, remove, edit parts.
//! * [`face_pick`] - click-to-pick face selection (#961): the same scene
//!   click that selects a prim also names the face under the cursor for
//!   the Faces panel, while the panel has picking armed.
//! * [`copy`] - one copy of an instance set (#1644): picked by its collider
//!   or baked box, moved through a proxy that carries its set's marker,
//!   its drag written into the copy.
//! * [`openings`] - the openings one walks through (#2101): each one's
//!   size, its front and its name.
//! * [`zones`] - the play kit's zone volumes (#1990): each zone node's
//!   volume, role and gate order, drawn from [`crate::play::outline`]'s
//!   pure lines behind the same edit gate as the selection boxes.

mod bar;
mod blob;
mod commit;
mod context_menu;
pub mod copy;
mod drag;
mod face_pick;
mod highlight;
pub mod hold;
pub mod lay;
mod on_ground;
pub mod shaping;
/// The subtree-bounds walk behind the selection wire box, shared with the
/// peer nametag surface (#1226) - see [`highlight::subtree_world_bounds`].
pub(crate) use commit::append_sibling_at_path;
/// A placement's pose written back into its record by the drag's own rule,
/// which the agent's `move` reuses (#1422) - its only user outside this
/// module, and Unix-only like the agent.
#[cfg(unix)]
pub use commit::write_transform_into_placement;
pub(crate) use highlight::subtree_world_bounds;
mod openings;
mod sync;
mod zones;

pub use blob::BlobEditContext;
pub use face_pick::FacePick;

use avian3d::prelude::{SpatialQuery, SpatialQueryFilter};
use bevy::ecs::hierarchy::ChildOf;
use bevy::mesh::Mesh3d;
use bevy::picking::mesh_picking::ray_cast::{MeshRayCast, MeshRayCastSettings};
use bevy::prelude::*;
use bevy::transform::TransformSystems;
use bevy::window::PrimaryWindow;
use bevy_egui::{EguiContexts, EguiPrimaryContextPass, egui};
use transform_gizmo_bevy::{GizmoOrientation, GizmoTarget};

use crate::state::AppState;
// Aliased because this module already imports `transform_gizmo_bevy`'s own
// `GizmoTarget` above - the COMPONENT that marks the entity currently
// carrying the gizmo. This one is the avatar editor's aim: what the owner
// has selected for a gizmo to be attached TO. Both keep the word, since a
// grep for `GizmoTarget` should find either.
use crate::ui::avatar::{AvatarEditorState, GizmoTarget as AvatarGizmoTarget};
use crate::ui::layout::UiWindow;
use crate::ui::room::{EditorTab, RoomEditorState};
use crate::ui::shortcuts::expand_window;
use crate::world_builder::{
    AttachmentPrim, AvatarVisualPrim, PlacementMarker, PrimFaceGroup, PrimMarker,
};

/// Owner-facing toggle for how the gizmo's drag axes are oriented.
///
/// `Global` (the default and the v1 behaviour): handles align to world
/// XYZ. Translations, rotations and scales operate along world axes.
///
/// `Local`: handles align to the target entity's `Transform.rotation`.
/// Because prims are detached from their parent into world space when
/// the gizmo attaches (see [`sync`]), that rotation is the *accumulated*
/// product of every parent rotation along the path from the blueprint
/// root - exactly what the owner expects when arranging children of a
/// tilted construct.
///
/// Wraps `transform_gizmo_bevy::GizmoOrientation` so call sites don't
/// have to know about the upstream type. Also carries the snap
/// preference (#827) - same lifecycle, same two owner-facing rows, so it
/// rides the resource both editors already hold instead of costing each
/// UI system another parameter slot.
#[derive(Resource, Clone, Copy, PartialEq, Debug)]
pub struct GizmoFramePref {
    pub orientation: GizmoOrientation,
    /// Snap gizmo drags to fixed increments (#827). Off by default -
    /// free-form dragging is the common case; precision alignment opts
    /// in per session.
    pub snap: bool,
    /// Translation increment in metres while snapping.
    pub snap_distance: f32,
    /// Rotation increment in degrees while snapping (the upstream option
    /// wants radians; sync converts).
    pub snap_angle_deg: f32,
    /// Scale increment while snapping.
    pub snap_scale: f32,
}

impl Default for GizmoFramePref {
    fn default() -> Self {
        use crate::config::ui::gizmo_snap as cfg;
        Self {
            // Local by default (#871): part editing in rotated hierarchies
            // is the common case, and the frame-following selection box
            // makes the mode visible. Overridden by the persisted prefs
            // on machines that chose World.
            orientation: GizmoOrientation::Local,
            snap: false,
            snap_distance: cfg::DISTANCE_M,
            snap_angle_deg: cfg::ANGLE_DEG,
            snap_scale: cfg::SCALE,
        }
    }
}

/// Tab-bar widget shared by both editor panels: a two-state toggle
/// between World and Local gizmo orientation. Lives next to each
/// editor's tab strip so the owner can flip it without leaving the
/// panel they're editing in.
///
/// `element_editing` reflects whether a BlobGroup element is currently
/// selected for in-scene sculpting (#708): that path is pinned to the
/// element's LOCAL frame regardless of this preference (the gizmo's
/// world-frame scale is lossy for a rotated element), so the toggle is
/// shown disabled-at-Local with an explanatory hover rather than letting
/// it appear to do nothing.
/// Returns `true` when a click/edit actually changed the preference -
/// callers route the pref through `bypass_change_detection` (the borrow
/// is open every frame the tab bar draws) and `set_changed()` only on a
/// real edit, so the #871 prefs persistence isn't re-armed each frame.
#[must_use]
pub fn draw_gizmo_frame_toggle(
    ui: &mut egui::Ui,
    pref: &mut GizmoFramePref,
    element_editing: bool,
) -> bool {
    ui.label("Gizmo:");
    if element_editing {
        ui.add_enabled_ui(false, |ui| {
            let _ = ui.selectable_label(false, "World");
            let _ = ui.selectable_label(true, "Local");
        })
        .response
        // `on_disabled_hover_text`, not `on_hover_text` (#1289). This region
        // is `add_enabled_ui(false, …)`, so it is ALWAYS disabled and the
        // enabled hover could never fire - the explanation was written and
        // then shown to nobody.
        .on_disabled_hover_text(
            "Element sculpting is pinned to the element's local axes - \
             world-axis scaling of a rotated element is imprecise. The \
             World/Local toggle applies to the whole-object gizmo.",
        );
        return draw_snap_controls(ui, pref);
    }
    let mut changed = false;
    let is_global = pref.orientation == GizmoOrientation::Global;
    if ui.selectable_label(is_global, "World").clicked() {
        pref.orientation = GizmoOrientation::Global;
        changed = true;
    }
    if ui.selectable_label(!is_global, "Local").clicked() {
        pref.orientation = GizmoOrientation::Local;
        changed = true;
    }
    draw_snap_controls(ui, pref) || changed
}

/// Snap toggle + increment fields (#827), rendered beside the
/// World/Local toggle in both editors.
///
/// The three increments live in a POPUP hanging off the checkbox, not
/// inline (#1261 f156). Inline, ticking Snap appended three `DragValue`s
/// to a plain non-wrapping `ui.horizontal` that already held five tab
/// labels, two separators and the World/Local pair - so everything to
/// the right of the checkbox jumped about 190 px on the tick, and the
/// things to the right are Undo and Redo. At the room editor's 820 pt
/// default width they were pushed off the edge entirely: layout jitter
/// under the cursor, and it displaced the recovery affordance for the
/// very precision edits Snap was just switched on to make.
///
/// A popup keeps the bar's width constant whether snapping is on or
/// off, which is the property that was missing.
fn draw_snap_controls(ui: &mut egui::Ui, pref: &mut GizmoFramePref) -> bool {
    let mut changed = false;
    ui.separator();
    let snap = ui
        .checkbox(&mut pref.snap, "Snap")
        .on_hover_text("Snap gizmo drags to fixed increments");
    changed |= snap.changed();
    if !pref.snap {
        return changed;
    }
    // One fixed-width button in place of three variable fields, so the
    // bar's geometry does not move when snapping is toggled. A
    // `menu_button` and not a hand-rolled popup: it is the idiom the
    // context menu and the account chip already use, and it owns its own
    // open state.
    let steps = ui.menu_button("Steps…", |ui| {
        ui.set_min_width(180.0);
        changed |= snap_increment_row(
            ui,
            "Move",
            &mut pref.snap_distance,
            0.1,
            0.01..=100.0,
            " m",
            "Translation increment",
        );
        changed |= snap_increment_row(
            ui,
            "Turn",
            &mut pref.snap_angle_deg,
            1.0,
            1.0..=90.0,
            "°",
            "Rotation increment",
        );
        changed |= snap_increment_row(
            ui,
            "Scale",
            &mut pref.snap_scale,
            0.05,
            0.01..=2.0,
            "×",
            "Scale increment",
        );
    });
    steps
        .response
        .on_hover_text("Translation, rotation and scale increments");
    changed
}

/// One labelled increment field inside the Snap popup. Labelled, because
/// the inline row identified all three by their unit suffix alone.
fn snap_increment_row(
    ui: &mut egui::Ui,
    label: &str,
    value: &mut f32,
    speed: f32,
    range: std::ops::RangeInclusive<f32>,
    suffix: &str,
    hover: &str,
) -> bool {
    ui.horizontal(|ui| {
        ui.label(label);
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.add(
                crate::ui::num::drag(value)
                    .speed(speed)
                    .range(range)
                    .suffix(suffix),
            )
            .on_hover_text(hover)
            .changed()
        })
        .inner
    })
    .inner
}

/// Marker attached to a prim while it is serving as the gizmo target.
/// Stores the parent entity we removed it from so a plain deselect (tab
/// change, panel collapse, mutex hand-off) can reattach the prim to its
/// original place in the hierarchy without forcing a record-driven
/// rebuild.
#[derive(Component)]
pub struct GizmoDetachedPrim {
    pub(crate) original_parent: Entity,
}

/// Which editor currently owns the gizmo. Computed each frame from the
/// two editor states; not stored as a resource because both states are
/// already authoritative.
#[derive(Default, Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum ActiveTarget {
    #[default]
    None,
    Room,
    Avatar,
    /// A worn prop on the local rigged body (#1062). Its own kind rather
    /// than a flavour of `Avatar` because the two are addressed
    /// differently: an avatar visual is a path into the record's `visuals`
    /// tree, while an attachment is a `(record rkey, socket)` pair naming a
    /// record of its own - no path can reach it - and its drag frame is the
    /// carrying joint's rest frame rather than the record root's.
    Attachment,
    /// A PART of a worn prop (#1098): a node inside the attachment
    /// record's item tree, addressed by `(rkey, path)` through
    /// [`AttachmentPrim`]. Dragged
    /// and committed exactly like an avatar visual part - detach to world,
    /// reparent against the original parent - into that record's tree.
    AttachmentPart,
}

pub(crate) fn determine_active_target(
    room: &RoomEditorState,
    avatar: &AvatarEditorState,
) -> ActiveTarget {
    // Avatar takes precedence over room when both somehow have a
    // selection at the same time. The click-site mutex in each editor
    // should keep this from happening, but if it does, deferring to
    // avatar lines up with the locomotion-freeze gate (which already
    // reads avatar state) so physics behaviour is consistent.
    //
    // Within the avatar editor the three are exclusive by construction
    // (#1161): the aim is one `AvatarGizmoTarget`, so the arms below are a
    // partition, not a priority order that has to be argued about. What is
    // still a choice is avatar-over-room, above.
    match avatar.gizmo() {
        AvatarGizmoTarget::WornPart { .. } => ActiveTarget::AttachmentPart,
        AvatarGizmoTarget::WornProp { .. } => ActiveTarget::Attachment,
        AvatarGizmoTarget::VisualsNode { .. } => ActiveTarget::Avatar,
        AvatarGizmoTarget::None
            if room.selected_placement.is_some() || room.tree.selection.path.is_some() =>
        {
            ActiveTarget::Room
        }
        AvatarGizmoTarget::None => ActiveTarget::None,
    }
}

/// The target a gizmo engages: [`determine_active_target`], less a room
/// selection the user may not edit (#1237 f142 - a selection carried through
/// a gateway must not keep a live gizmo in a stranger's world).
///
/// One rule for the gizmo and for the spin hold that settles the world
/// before the gizmo attaches (#1604): `ui::room::mirror_spin_hold` freezes
/// every spinner by it, and [`sync::sync_gizmo_selection`] attaches no new
/// gizmo until that freeze has propagated. Were the two to disagree, a
/// gizmo could wait on a freeze that never comes.
pub(crate) fn engaged_target(
    room: &RoomEditorState,
    avatar: &AvatarEditorState,
    can_edit_room: bool,
) -> ActiveTarget {
    match determine_active_target(room, avatar) {
        ActiveTarget::Room if !can_edit_room => ActiveTarget::None,
        active => active,
    }
}

/// Where the thing carrying the gizmo actually is, and how big it is
/// (#1244 f148).
///
/// Published every frame so the "Go to selection" button and its key can
/// answer "where is my selection" without re-deriving the instance choice
/// `sync_gizmo_selection` already made - which is nearest the CAMERA for a
/// GUI-originated selection, and therefore not somewhere the caller could
/// guess.
#[derive(Resource, Default, Debug, Clone, Copy, PartialEq)]
pub struct GizmoFocus {
    /// Centre of the gizmo host's merged subtree bounds, world space.
    pub centre: Option<Vec3>,
    /// Half the largest bound axis - the stand-off distance the player is
    /// put down beyond.
    pub radius: f32,
    /// Half the bounds, axis by axis (#2080): where the bar beside the
    /// thing goes, and how far beside it a copy is set down.
    pub half: Vec3,
}

/// Publish [`GizmoFocus`] from whatever currently carries a `GizmoTarget`.
///
/// Guarded (#879): a per-frame `ResMut` write would mark the resource
/// changed forever.
pub(crate) fn publish_gizmo_focus(
    targets: Query<(Entity, &GlobalTransform, Option<&copy::InstanceCopyProxy>), With<GizmoTarget>>,
    children: Query<&Children>,
    bounds: Query<(&bevy::camera::primitives::Aabb, &GlobalTransform)>,
    builds: Option<Res<crate::world_builder::instances::InstanceBuilds>>,
    record: Option<Res<crate::state::LiveRoomRecord>>,
    mut focus: ResMut<GizmoFocus>,
) {
    let seen = targets.iter().next().and_then(|(entity, stands, proxy)| {
        // A copy of a set is drawn merged with the others: its proxy has no
        // mesh, and its box is its variant's (#1644).
        if let Some(proxy) = proxy {
            let Some(crate::pds::Placement::Instances { copies, .. }) =
                record.as_ref()?.0.placements.get(proxy.placement)
            else {
                return None;
            };
            let variant = copies.get(proxy.copy)?.variant as usize;
            let (lo, hi) = builds.as_ref()?.variant_bounds(proxy.placement, variant)?;
            let at = corners(lo, hi).map(|corner| stands.transform_point(corner));
            return Some((
                at.into_iter().fold(at[0], Vec3::min),
                at.into_iter().fold(at[0], Vec3::max),
            ));
        }
        subtree_world_bounds(entity, None, &children, &bounds)
    });
    let next = seen.map_or_else(GizmoFocus::default, |(min, max)| {
        let half = (max - min) * 0.5;
        GizmoFocus {
            centre: Some((min + max) * 0.5),
            radius: half.max_element().max(0.5),
            half,
        }
    });
    if *focus != next {
        *focus = next;
    }
}

/// The eight corners of the box from `lo` to `hi`.
fn corners(lo: Vec3, hi: Vec3) -> [Vec3; 8] {
    std::array::from_fn(|i| {
        let far = BVec3::new(i & 1 != 0, i & 2 != 0, i & 4 != 0);
        Vec3::select(far, hi, lo)
    })
}

/// The editor's in-scene overlay lines: the selection wire boxes, the
/// copy-drag ghost and "+", the face-pick highlight and the placement
/// visualiser (#1243 f147), and the play kit's zone volumes (#1990).
///
/// Their own group solely so they can carry a NEGATIVE depth bias. Every
/// one of them is drawn with Bevy's immediate-mode [`Gizmos`], nothing in
/// the crate ever touched `GizmoConfig`, and the default `depth_bias: 0.0`
/// occlusion-tests each line against the scene - so the indicator whose
/// entire purpose is "show the blast radius before a drag" (#822) was
/// simply not drawn for anything enclosed by other geometry, which is the
/// case where the owner most needs it. The authors already knew: the
/// face-pick highlight displaces its triangles along their normals
/// specifically so the depth-tested outline does not z-fight the face it
/// outlines.
///
/// A dedicated group rather than the default one, so world-space debug
/// gizmos do not start punching through terrain alongside them.
#[derive(Clone, Default, Reflect, bevy::gizmos::config::GizmoConfigGroup)]
#[reflect(Clone, Default)]
pub struct EditorOverlayGizmos;

/// How far in front of the depth buffer the editor overlays draw. `-1.0`
/// is "always in front" - an indicator is not part of the scene, and a
/// half-hidden one is worse than none.
const EDITOR_OVERLAY_DEPTH_BIAS: f32 = -1.0;

pub struct EditorGizmoPlugin;

impl Plugin for EditorGizmoPlugin {
    fn build(&self, app: &mut App) {
        // Both gizmo systems live in `PostUpdate`. Two reasons:
        //
        // 1. `sync_gizmo_selection`'s detach path bakes the target
        //    entity's `GlobalTransform` into its local `Transform` so
        //    the gizmo (which only reads local) renders at the actual
        //    world pose. `GlobalTransform` is updated by Bevy's
        //    `TransformSystems::Propagate` in `PostUpdate`. Running
        //    sync in `Update` means we read *last frame's* GT; for an
        //    entity that was respawned this frame (because a drag
        //    commit triggered a record-driven rebuild), GT is still
        //    the spawn-time default (Identity), and the bake puts the
        //    prim at world origin instead of where it actually lives.
        //    Running sync after `TransformSystems::Propagate` reads
        //    this frame's GT, so freshly-spawned entities get baked
        //    against their real world pose.
        //
        // 2. `manage_gizmo_drag` already runs in `PostUpdate` to read
        //    the gizmo crate's previous-frame `is_active` flag.
        //    Keeping the two together lets us order them explicitly
        //    (`sync` before `drag`) so a freshly-attached gizmo is
        //    visible to the drag system on the very same frame.
        app.init_resource::<blob::BlobEditContext>()
            .init_resource::<blob::proxy::BlobEditAssets>()
            .init_resource::<face_pick::FacePick>()
            .init_resource::<GizmoFocus>()
            .init_resource::<hold::Hold>()
            .init_resource::<crate::ui::inventory::carry::Carried>()
            // Laying along a line (#2084). Its clicks come after the
            // picker's look at them, so that the click that ends a line
            // takes nothing under it.
            .init_resource::<lay::Laying>()
            .add_systems(
                Update,
                (
                    lay::lay_clicks.after(pick_on_scene_click),
                    lay::show_plan,
                    shaping::show_net,
                )
                    .chain()
                    .run_if(in_state(AppState::InGame)),
            )
            .add_systems(
                EguiPrimaryContextPass,
                (lay::lay_ui, shaping::land_ui)
                    .chain()
                    .after(bar::placed_bar_ui)
                    .before(crate::ui::room::room_admin_ui)
                    .in_set(crate::ui::photo::InGameUi),
            )
            // The carried thing (#2083): found and drawn before the drop
            // that sets it down reads its spot.
            .add_systems(
                Update,
                (
                    hold::note_hands,
                    crate::ui::inventory::carry::carry_thing
                        .before(crate::ui::inventory::handle_generator_drop)
                        .before(crate::ui::inventory::preview_generator_drop),
                    crate::ui::inventory::carry::see_through::<StandardMaterial>,
                    crate::ui::inventory::carry::see_through::<crate::weathered::WeatheredMaterial>,
                )
                    .run_if(in_state(AppState::InGame)),
            )
            // The editor's own overlay lines draw IN FRONT of the scene
            // (#1243 f147). See `EditorOverlayGizmos`.
            .insert_gizmo_config(
                EditorOverlayGizmos,
                bevy::gizmos::config::GizmoConfig {
                    depth_bias: EDITOR_OVERLAY_DEPTH_BIAS,
                    ..default()
                },
            )
            .add_systems(
                PostUpdate,
                (
                    // Blob-edit context first: sync reads it to suppress the
                    // whole-prim gizmo while an element is selected, and the
                    // proxies must exist before sync can target one.
                    blob::resolve_blob_edit.after(TransformSystems::Propagate),
                    blob::proxy::reconcile_blob_proxies,
                    // A picked copy's proxy (#1644) must exist before sync
                    // can target it, as a blob element's must - and a pick
                    // the selection or the record left behind is gone first.
                    copy::forget_stale_copy_pick,
                    copy::sync_copy_proxy,
                    sync::sync_gizmo_selection,
                    // After the attach, so a gizmo inserted this frame is
                    // `Added`, and before transform-gizmo's `Last` update
                    // reads the press (#1396).
                    drag::withhold_the_selecting_press,
                    drag::manage_gizmo_drag,
                    copy::follow_copy_proxy,
                    highlight::draw_selection_highlight,
                    copy::draw_picked_copy,
                    face_pick::draw_face_pick_highlight,
                    blob::wireframe::swap_blob_wireframe,
                    blob::preview::blob_drag_preview,
                    // After `sync` has chosen the instance (#1244 f148).
                    publish_gizmo_focus,
                )
                    .chain()
                    .run_if(in_state(AppState::InGame)),
            )
            // The play kit's zones as volumes with their order (#1990), and
            // the pieces a game hides boxed with its name (#2021), while the
            // World Editor is open on the owner's world: after the
            // propagation, as the selection boxes. The openings (#2101) with
            // them, which have no look of their own at all.
            .add_systems(
                PostUpdate,
                (
                    zones::draw_zone_volumes,
                    zones::draw_hidden_pieces,
                    openings::draw_openings,
                )
                    .after(TransformSystems::Propagate)
                    .run_if(in_state(AppState::InGame)),
            )
            // A left-click into the open 3D scene either PICKS the object under
            // the cursor (#702 - Region Assets / Placements tab, world editor
            // open) or clears the selection when nothing selectable was hit.
            // Runs in `Update` (the egui-pointer guard reads the same frame's
            // context, exactly as `ui::inventory::drop` does) and is gated so a
            // click that lands on a gizmo handle never repicks mid-drag.
            .add_systems(
                Update,
                pick_on_scene_click.run_if(in_state(AppState::InGame)),
            )
            // Right-click scene context menu (#720): a create-and-position
            // workflow for the room owner. The detector runs in `Update`
            // (click-vs-drag tracking so it never fights the right-button orbit
            // gesture); the renderer runs in the egui pass *before*
            // `room_admin_ui` so a chosen selection/creation lands in the same
            // frame's editor draw (and the one-shot tree focus is consumed).
            .init_resource::<context_menu::SceneContextMenu>()
            .add_systems(
                Update,
                context_menu::detect_scene_right_click.run_if(in_state(AppState::InGame)),
            )
            // A face-pick arm outlives nothing (#1237 f140/f141): it is
            // dropped on the first frame the Faces panel that could honour
            // it stops drawing. Registered in EVERY state, not just
            // `InGame` - the arm must not survive a trip through Login
            // either, and the check is two branches on one bool.
            .add_systems(Update, face_pick::disarm_unbacked_face_pick)
            // In the in-game interface's set (#1972): `InGame` only, and
            // not while a photo is being framed.
            .add_systems(
                EguiPrimaryContextPass,
                context_menu::scene_context_menu_ui
                    .before(crate::ui::room::room_admin_ui)
                    .in_set(crate::ui::photo::InGameUi),
            )
            // The bar beside what is held (#2080), before the editor's
            // window as the menu is, so what it does shows there at once.
            .add_systems(
                EguiPrimaryContextPass,
                bar::placed_bar_ui
                    .before(crate::ui::room::room_admin_ui)
                    .in_set(crate::ui::photo::InGameUi),
            )
            .add_systems(
                OnExit(AppState::InGame),
                (
                    blob::cleanup_blob_edit,
                    context_menu::close_scene_context_menu,
                ),
            );
    }
}

/// Scene click-select (#702): in the signed-in user's own room, a left-click
/// into the 3D viewport raycasts the scene's meshes and selects what it
/// hits, as if the matching GUI row had been clicked.
///
/// **The whole thing first (#2080).** A click takes the placement under the
/// pointer, whichever tab is up; a second one on the same spot goes to the
/// exact sub-part, and while a part is selected - or the Faces panel is
/// aiming - every click does, as all of them did from #824 on. What has no
/// whole to take ([`hold::has_whole`]) is picked by its part at once. With
/// the World Editor closed a click takes the whole thing too, or lets go of
/// it, on the button's release and only where it came up where it went down;
/// not under mouse look, beside an open Avatar editor, or in a run of a
/// course: there a click is a player's.
///
/// With the Avatar window open, clicking the local avatar's own visual
/// parts selects the matching visuals node in the Avatar editor (#823); the
/// avatar branch outranks the room one, matching the cross-editor mutex.
/// Hitting nothing selectable (sky, terrain, water, remote peers) clears the
/// selection, which makes the gizmo vanish via [`sync`].
///
/// Mesh raycast for everything selectable: most catalogue props carry no
/// collider, so `SpatialQuery` would see through them, while `MeshRayCast`
/// hits anything rendered. The exceptions are the ground, which since
/// #1134 has no main-world vertices to hit - see [`ScenePick`] for why
/// terrain still has to be found, given that it can never be picked - and
/// an instance set's merged copies (#1644), which keep none either and are
/// picked by their colliders and boxes.
///
/// **Drag safety.** Picking is suppressed whenever any [`GizmoTarget`]
/// reports `is_focused()` (pointer hovering a handle) or `is_active()` (a
/// drag in progress). `transform-gizmo-bevy` writes both flags in its
/// `Last`-schedule update, so on the mouse-down frame they already reflect
/// the prior frame's hover - and the owner always hovers a handle before
/// pressing - so a click that *starts* a drag is caught here and leaves
/// the selection (and the drag) untouched. The converse - a pick whose
/// NEW gizmo puts a handle under the same press - is not a drag either:
/// [`drag::withhold_the_selecting_press`] keeps that press from grabbing
/// it (#1396). Under mouse look neither flag is the player's, and neither
/// counts ([`press_picks`], #1754).
///
/// **Face picking (#961).** While the Faces panel has [`FacePick`] armed,
/// the same click additionally resolves *which face* of the prim was under
/// the cursor and hands it to the panel - one click, two answers, because a
/// face is only ever picked on the prim that is being selected anyway.
/// While armed, a click that resolves nothing leaves the selection alone
/// instead of clearing it: dropping the panel the user is aiming from would
/// take the armed mode down with it.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn pick_on_scene_click(
    mut contexts: EguiContexts,
    mouse: Res<ButtonInput<MouseButton>>,
    gizmo_targets: Query<&GizmoTarget>,
    mut panels: ResMut<crate::ui::toolbar::UiPanels>,
    session: Option<Res<bevy_symbios_multiuser::auth::AtprotoSession>>,
    room_did: Option<Res<crate::state::CurrentRoomDid>>,
    mut hold: ResMut<hold::Hold>,
    mut pick: ScenePick,
    prim_markers: Query<&PrimMarker>,
    placement_markers: Query<&PlacementMarker>,
    parents: Query<&ChildOf>,
    mut room_state: ResMut<RoomEditorState>,
    mut avatar_state: ResMut<AvatarEditorState>,
    (mut blob_ctx, blob_proxies, global_tfs, avatar_prims, worn_props, part_prims, guest): (
        ResMut<blob::BlobEditContext>,
        Query<&blob::proxy::BlobElementProxy>,
        Query<&GlobalTransform>,
        Query<&AvatarVisualPrim>,
        Query<&crate::player::attachments::LocalAttachment>,
        Query<&AttachmentPrim>,
        // A guest picks nothing on its own body (#1967); rides in the tuple
        // for the parameter ceiling.
        Option<Res<crate::guest::GuestVisit>>,
    ),
    (
        mut face_pick,
        face_groups,
        meshes,
        time,
        sets,
        copy_views,
        copy_tags,
        record,
        play,
        carrying,
        mut laying,
    ): (
        ResMut<face_pick::FacePick>,
        Query<(&PrimFaceGroup, &Mesh3d)>,
        Res<Assets<Mesh>>,
        Res<Time>,
        // Instance sets' copies (#1644), drawn merged: a seeded Kiez's
        // buildings, trees and street furniture among them (#1647).
        Option<Res<crate::world_builder::instances::InstanceBuilds>>,
        Query<(
            &crate::world_builder::instances::InstanceCopyOf,
            &ViewVisibility,
        )>,
        Query<&crate::world_builder::instances::InstanceCopyOf>,
        // What the ground's item is, and whether a course is being run
        // (#2080).
        Option<Res<crate::state::LiveRoomRecord>>,
        Option<Res<crate::play::PlayProgress>>,
        Res<crate::ui::inventory::PendingGeneratorDrop>,
        ResMut<lay::Laying>,
    ),
) {
    // A click with a thing in hand sets it down (#2083), and one while a
    // line is drawn makes a point (#2084).
    if carrying.generator_name.is_some() || laying.is_drawing() {
        return;
    }
    // Left button only - the orbit/pan camera owns Right/Middle, so this
    // can never fight a camera gesture.
    let pressed = mouse.just_pressed(MouseButton::Left);
    let released = mouse.just_released(MouseButton::Left) && hold.waits();
    if !pressed && !released {
        return;
    }
    let Ok(ctx) = contexts.ctx_mut() else {
        return;
    };
    let now = time.elapsed_secs_f64();
    let pointer = pick.cursor_position();
    // The first click's own handles stand under the second (#2080).
    let second = pressed && hold.is_second(pointer, now);
    let on_gizmo = gizmo_targets
        .iter()
        .any(|t| t.is_focused() || t.is_active());
    let picks = press_picks(
        pick.framing(),
        pick.mouse_look_waiting(),
        pick.pointer_captured(),
        crate::editor_gizmo::hold::pointer_on_interface(ctx),
        on_gizmo && !second,
    );
    // Who may pick on their own body, and who in the room, is the scene
    // menu's own answer (`context_menu::scene_reach`): a guest picks neither
    // (#1967), whatever the Avatar window's saved flag says.
    let reach = context_menu::scene_reach(
        session.as_deref().map(|s| s.did.as_str()),
        room_did.as_deref().map(|r| r.0.as_str()),
        guest.is_some(),
    );
    // Taking hold with the window closed (#2080).
    let walking_about = !panels.world_editor
        && !panels.avatar
        && reach.room
        && !pick.pointer_captured()
        && play.is_none_or(|play| play.run.is_none());
    if released {
        if !hold.release(pointer) || !picks || !walking_about {
            return;
        }
    } else {
        hold.press(pointer.filter(|_| picks && walking_about && !second));
        // The release decides, what is held now included.
        if !picks || hold.waits() {
            return;
        }
    }
    let first = second.then(|| hold.take_first()).flatten();
    // Whatever this click takes, it is not the shape held before; the same
    // one clicked again is let go.
    let shape_before = laying.land.held();
    if shape_before.is_some() {
        laying.bypass_change_detection().put_away();
    }
    if second {
        hold.withhold();
    }

    // Cursor → world ray → nearest surface, cast ONCE and shared by the
    // proxy, avatar (#823), and room pick branches below. The hit triangle
    // rides along for face picking (#961).
    //
    // A terrain hit is deliberately NOT an entity here: terrain has never
    // been selectable, and the doc above says so - the ground clears the
    // selection. Since #1134 it takes a physics ray to notice the ground at
    // all, and the reason to keep noticing is occlusion: without it, a click
    // on a hillside would reach through the hill and select whatever stands
    // behind it.
    let ray = pick.cursor_ray();
    let hit = ray.and_then(|ray| pick.hit_along(ray));
    let hit_entity = match hit {
        Some(SceneHit::Mesh { entity, .. }) => Some(entity),
        Some(SceneHit::Terrain { .. }) | None => None,
    };

    // Which face the cursor landed on, resolved only while the panel asks
    // for one. The group table is per render entity - a split prim's child
    // mesh carries its own - so the hit entity is the one to ask, and the
    // ancestor walks below only decide *whose* face it is.
    let picked_face = if face_pick.is_armed() {
        hit.and_then(|hit| {
            let SceneHit::Mesh {
                entity,
                triangle_index: triangle,
                ..
            } = hit
            else {
                return None;
            };
            let (group, mesh) = face_groups.get(entity).ok()?;
            let face = face_pick::face_at(&group.faces, triangle)?;
            let outline = meshes
                .get(&mesh.0)
                .zip(global_tfs.get(entity).ok())
                .map(|(mesh, to_world)| {
                    face_pick::face_triangles(mesh, &group.faces, face, to_world)
                })
                .unwrap_or_default();
            Some((face, outline))
        })
    } else {
        None
    };

    // Blob element proxies take pick precedence (#705): while a BlobGroup
    // is under edit, clicking one of its red/green proxy meshes selects
    // that element for the gizmo - in whichever editor owns the session,
    // so this runs before the avatar branches and the room-editor gates.
    // The proxy carries its own mesh, so the raycast hit *is* the proxy
    // entity (no ancestor walk needed).
    if blob_ctx.active.is_some()
        && let Some(hit) = hit_entity
        && let Ok(proxy) = blob_proxies.get(hit)
    {
        blob_ctx.selected_element = Some(proxy.index);
        return;
    }

    // Avatar pick (#823): with the Avatar window open, clicking one of
    // the LOCAL avatar's own visual parts selects that node in the
    // Avatar editor - ancestor-expand + row focus, exactly like the room
    // pick below. `AvatarVisualPrim` is only attached to local-player
    // visuals, so remote peers can never be picked. Runs before the
    // avatar-clear (a hit IS a new avatar selection) and before the room
    // gates (avatar wins the cross-editor mutex, matching
    // `determine_active_target`); the room selection is cleared so the
    // gizmo dispatch is unambiguous.
    // Worn-prop pick (#1062): a prop hangs off a rig joint, not off the
    // record's visuals tree, so it has no `AvatarVisualPrim` path to walk
    // into - `LocalAttachment` names its record instead. Checked in the same
    // ancestor walk and before the visuals branch, because the two subtrees
    // are disjoint (`sync_rigged_attachments` spawns props with
    // `is_local = false`, so no prop carries a visuals path) and a hit on a
    // prop is unambiguous. Only the owner's props carry the component, so a
    // peer's outfit is never selectable.
    //
    // "Open" includes collapsed, so each pick expands the window it lands in
    // (#1395): the editor drops a selection on a pass its body did not run.
    if panels.avatar && reach.avatar {
        let mut cursor_entity = hit_entity;
        // A part of a worn prop (#1098) is the deepest marker on the path;
        // it wins only while that prop's PARTS editor is open - otherwise
        // a click on a worn prop still selects the whole prop (its offset
        // gizmo), which is what a player adjusting fit expects.
        let mut part_hit: Option<AttachmentPrim> = None;
        while let Some(entity) = cursor_entity {
            if part_hit.is_none()
                && let Ok(part) = part_prims.get(entity)
                && avatar_state.editing_parts() == Some(part.rkey.as_str())
            {
                part_hit = Some(part.clone());
            }
            if let Ok(worn) = worn_props.get(entity) {
                match part_hit.take() {
                    Some(part) => {
                        avatar_state.select_attachment_part_from_scene_pick(part.rkey, part.path);
                    }
                    None => avatar_state.select_attachment_from_scene_pick(worn.rkey.clone()),
                }
                expand_window(ctx, UiWindow::Avatar);
                if room_state.has_selection() {
                    room_state.clear_selection();
                }
                return;
            }
            if let Ok(marker) = avatar_prims.get(entity) {
                avatar_state.select_from_scene_pick(marker.path.clone());
                expand_window(ctx, UiWindow::Avatar);
                if room_state.has_selection() {
                    room_state.clear_selection();
                }
                if let Some((face, outline)) = picked_face {
                    face_pick.record(
                        crate::ui::room::generators::AvatarVisualsTreeSource::ROOT_NAME.to_string(),
                        marker.path.clone(),
                        face,
                        outline,
                        now,
                    );
                }
                return;
            }
            cursor_entity = parents.get(entity).ok().map(ChildOf::parent);
        }
    }

    // A scene click that did NOT land on the avatar takes the avatar
    // editor's selections away - same cross-editor mutex direction as
    // before #702, and the World editor's own click-to-deselect. One
    // helper for the visuals row, the worn prop (#1062) and the part
    // (#1098, missing here until #1103 - a miss used to leave the part
    // gizmo up); the face-pick exemption lives inside it.
    avatar_state.release_on_scene_miss(face_pick.is_armed());

    // Picking needs a room the user owns, and the editor open or the person
    // walking about in it (#2080). In every other situation, keep the old
    // clear-on-click behaviour. The active tab no longer gates the pick
    // (#824): a hit from any tab switches to the matching one, exactly like
    // the right-click menu's Select entries always did.
    if !(reach.room && (panels.world_editor || walking_about)) {
        if room_state.has_selection() && !face_pick.is_armed() {
            room_state.clear_selection();
        }
        return;
    }

    // Walk from the hit mesh up the hierarchy: the FIRST `PrimMarker` is
    // the exact (deepest) sub-part under the cursor; the `PlacementMarker`
    // sits on the anchor above it. Non-selectable scenery (terrain, water,
    // sky, avatars) carries neither and falls through to a clear. The
    // marker-carrying entity rides along (#822): its world position seeds
    // `preferred_pick` so the gizmo lands on the instance that was
    // actually clicked, not the camera-nearest one.
    let mut picked_prim: Option<(PrimMarker, Entity)> = None;
    let mut picked_placement: Option<usize> = None;
    // A copy of a set drawn whole (#1644) - a part drawn with a material
    // the bake cannot merge - keeps its meshes, so the mesh ray meets its
    // parts under the copy's own root, below the set's anchor.
    let mut hit_copy: Option<(usize, usize)> = None;
    let mut cursor_entity = hit_entity;
    while let Some(entity) = cursor_entity {
        if picked_prim.is_none()
            && let Ok(marker) = prim_markers.get(entity)
        {
            picked_prim = Some((marker.clone(), entity));
        }
        if hit_copy.is_none()
            && let Ok(copy) = copy_tags.get(entity)
        {
            hit_copy = Some((copy.placement, copy.copy));
        }
        if let Ok(marker) = placement_markers.get(entity) {
            picked_placement = Some(marker.0);
            break; // The anchor is the top of a placement's subtree.
        }
        cursor_entity = parents.get(entity).ok().map(ChildOf::parent);
    }

    // A copy of an instance set (#1644) - a seeded Kiez's building, tree or
    // street item among them (#1647) - picked whichever tab is up, for the
    // gizmo to move. A merged copy's meshes keep nothing on the CPU for the
    // mesh ray to hit, so it is found by its collider - a building's shell,
    // a prop's box, a tree's trunk - and by its baked box, which takes a
    // crown ([`merged_pick_of`] weighs the two against what the mesh ray
    // hit). Only what is on screen is picked.
    if let Some(ray) = ray {
        let scene = hit.map(|hit| {
            (
                hit.point().distance(ray.origin),
                picked_prim.is_some() || picked_placement.is_some(),
            )
        });
        let copy = sets.as_deref().and_then(|sets| {
            let on_screen: std::collections::HashSet<(usize, usize)> = copy_views
                .iter()
                .filter(|(_, view)| view.get())
                .map(|(copy, _)| (copy.placement, copy.copy))
                .collect();
            let keep = |copy: (usize, usize)| on_screen.contains(&copy);
            merged_pick_of(
                pick.copy_collider_along(ray, &keep),
                sets.pick(ray, &keep),
                scene,
            )
        });
        // A copy drawn whole is the scene's own hit, unless a merged one's
        // collider or box stands nearer.
        let copy = match (copy, hit_copy.zip(scene)) {
            (Some(merged), Some((_, (at, _)))) if merged.1 < at => Some(merged),
            (_, Some((whole, (at, _)))) => Some((whole, at)),
            (merged, None) => merged,
        };
        if let Some(((placement, copy), _)) = copy {
            let item = record
                .as_deref()
                .and_then(|record| record.0.placements.get(placement)?.generator_ref());
            // A fence is one thing (#2084): the first click takes all of
            // it, the second the panel under the pointer.
            let is_row = record
                .as_deref()
                .is_some_and(|record| lay::rows::row_points(&record.0, placement).is_some());
            if is_row
                && first != Some(placement)
                && room_state
                    .picked_copy()
                    .is_none_or(|(held, _)| held != placement)
            {
                room_state.take_whole(placement);
                hold.took(placement, pointer, now);
            } else if !is_row
                && first == Some(placement)
                && let Some(item) = item
            {
                room_state.enter_parts(item, hit.map_or(ray.origin, |hit| hit.point()));
                panels.world_editor = true;
                expand_window(ctx, UiWindow::WorldEditor);
            } else {
                room_state.pick_copy(placement, Some(copy));
                hold.took(placement, pointer, now);
            }
            return;
        }
    }

    // The thing or its part (#2080).
    let whole = picked_placement.filter(|&index| {
        record
            .as_deref()
            .is_none_or(|record| hold::has_whole(&record.0, index))
    });
    let part = match picked_prim {
        Some(_)
            if whole.is_some()
                && !(face_pick.is_armed()
                    || room_state.among_parts()
                    || (first.is_some() && first == whole)) =>
        {
            None
        }
        // A part with no whole, which only the window can show.
        Some(_) if whole.is_none() && !panels.world_editor => None,
        part => part,
    };
    if let Some((marker, marker_entity)) = part {
        // A face is only ever picked on the prim the same click selects.
        if let Some((face, outline)) = picked_face {
            face_pick.record(
                marker.generator_ref.clone(),
                marker.path.clone(),
                face,
                outline,
                now,
            );
        }
        room_state.selected_tab = EditorTab::Generators;
        select_prim_in_tree(&mut room_state, marker, marker_entity, &global_tfs);
        if !panels.world_editor {
            panels.world_editor = true;
        }
        // "Open" includes collapsed (#1395): the editor drops a part's
        // selection on a pass its body did not run. A whole thing needs no
        // body, and leaves a window put aside where it is (#2080).
        expand_window(ctx, UiWindow::WorldEditor);
    } else if let Some(index) = whole.or(picked_placement.filter(|_| panels.world_editor)) {
        room_state.take_whole(index);
        hold.took(index, pointer, now);
    } else if !face_pick.is_armed() {
        if room_state.has_selection() {
            room_state.clear_selection();
        }
        // The ground's own things to take hold of are the paths painted on
        // it (#2084).
        let path = match hit {
            Some(SceneHit::Terrain { point, .. }) => record
                .as_deref()
                .and_then(|record| lay::rows::path_at(&record.0, point.xz())),
            _ => None,
        };
        // A hill is taken hold of by its ground, but only with the window
        // open: whoever walks about their world clicks on its ground all day.
        let shape = match hit {
            Some(SceneHit::Terrain { point, .. }) if path.is_none() && panels.world_editor => {
                record
                    .as_deref()
                    .and_then(|record| shaping::shapes::at(&record.0, point.xz()))
                    .filter(|shape| Some(*shape) != shape_before)
            }
            _ => None,
        };
        let laying = laying.bypass_change_detection();
        laying.take_path(path);
        if let Some(shape) = shape {
            laying.turn_to_land().hold(shape);
        }
    }
}

/// Point the Region Assets tree at the sub-part a scene click landed on -
/// selection, gizmo instance preference, ancestor reveal, row focus.
///
/// The caller brings the Items tab forward.
fn select_prim_in_tree(
    room_state: &mut RoomEditorState,
    marker: PrimMarker,
    marker_entity: Entity,
    global_tfs: &Query<&GlobalTransform>,
) {
    room_state.selected_placement = None;
    room_state.tree.selection.root = Some(marker.generator_ref.clone());
    room_state.tree.selection.path = Some(marker.path.clone());
    // #822: the clicked instance's world position seeds `preferred_pick` so
    // the gizmo lands on the instance that was actually clicked, not the
    // camera-nearest one.
    room_state.preferred_pick =
        global_tfs
            .get(marker_entity)
            .ok()
            .map(|gt| crate::ui::room::PreferredPick {
                generator_ref: marker.generator_ref.clone(),
                path: marker.path.clone(),
                pos: gt.translation(),
            });
    // Reveal the picked row: the tree collapses by default (#719), so open
    // every ancestor along the path or the selected row stays hidden inside
    // a collapsed parent. `set_openness(true)` records an explicit
    // open-state that overrides the collapsed default for each ancestor
    // (root at depth 0 through the immediate parent at depth len-1).
    for depth in 0..marker.path.len() {
        room_state.tree.view.set_openness(
            crate::ui::room::GenNodeId::child(
                marker.generator_ref.clone(),
                marker.path[..depth].to_vec(),
            ),
            true,
        );
    }
    // Mirror a tree-row click so the GUI highlights the node, and flag the
    // tree to grab focus on its next draw so the row gets the bright
    // *focused* highlight rather than the dim unfocused one (a world-pick
    // bypasses the tree's own click-to-focus path).
    room_state
        .tree
        .view
        .set_selected(vec![crate::ui::room::GenNodeId::child(
            marker.generator_ref,
            marker.path,
        )]);
    room_state.tree.pending_focus = true;
}

/// What a click into the 3D viewport landed on.
///
/// Two surfaces, because they are reached by two different rays. Everything
/// the room draws is a rendered mesh with main-world vertices, found by
/// [`MeshRayCast`]. The terrain is not: since #1134 its mesh is
/// `RENDER_WORLD`-only, so the mesh ray is blind to it and the ground is
/// found by a physics ray against the heightfield collider instead.
#[derive(Clone, Copy)]
pub(super) enum SceneHit {
    /// A rendered mesh. `triangle_index` is what face picking (#961) reads;
    /// `point` is the world-space intersection.
    Mesh {
        entity: Entity,
        triangle_index: Option<usize>,
        point: Vec3,
    },
    /// The ground, at this world-space point.
    Terrain { point: Vec3 },
}

impl SceneHit {
    /// Where the ray met it.
    pub(super) fn point(&self) -> Vec3 {
        match self {
            SceneHit::Mesh { point, .. } | SceneHit::Terrain { point } => *point,
        }
    }
}

/// The two rays a scene click needs, bundled so both pick sites cast them the
/// same way - and so neither blows past Bevy's system-parameter ceiling.
///
/// Cast once per click and shared by every branch that wants to know what was
/// clicked: the proxy, avatar and room branches of [`pick_on_scene_click`],
/// and the context menu's ground/object split.
///
/// **Why two rays.** Terrain meshes carry no main-world vertex data (#1134 -
/// ~19 MB per re-roll that would never be returned to a wasm heap), so
/// [`MeshRayCast`] returns `None` for them and would happily report a prop
/// *behind* a hill as the nearest hit. The heightfield collider
/// `spawn_terrain_mesh` spawns, built from the same `HeightMap`, describes
/// the same surface, so a physics ray recovers exactly what the mesh ray
/// lost. The two results are then merged by distance, which restores the
/// single ordering the old one-ray version had: the nearest surface wins, and
/// terrain occludes what is behind it.
///
/// The physics ray is predicate-filtered to the terrain rather than run
/// unfiltered, because from most camera angles the nearest collider under the
/// cursor is the player chassis, a peer or a prop sensor - none of which is
/// the ground, and all of which the mesh ray already accounts for.
#[derive(bevy::ecs::system::SystemParam)]
pub(super) struct ScenePick<'w, 's> {
    windows: Query<'w, 's, &'static Window, With<PrimaryWindow>>,
    cameras:
        Query<'w, 's, (&'static Camera, &'static GlobalTransform), crate::camera::IsWorldCamera>,
    raycast: MeshRayCast<'w, 's>,
    spatial: SpatialQuery<'w, 's>,
    /// The ground, and the inside of a tunnel through it (#2122).
    #[allow(clippy::type_complexity)]
    terrain: Query<
        'w,
        's,
        Entity,
        Or<(
            With<crate::terrain::TerrainMesh>,
            With<crate::terrain::TunnelPart>,
        )>,
    >,
    /// Instance sets' copies, for the colliders that name them (#1644).
    copies: Query<'w, 's, &'static crate::world_builder::instances::InstanceCopyOf>,
    /// Whether mouse look holds the pointer (#1754).
    first_person: Option<Res<'w, crate::camera::FirstPerson>>,
    /// Whether photo mode is on (#1972, #1973), in any of its states,
    /// mirrored out of the ui layer's photo mode.
    framing: Option<Res<'w, crate::state::PhotoModeOn>>,
}

/// Whether a left press picks. A click on the toolbar or any editor window
/// (`over_egui`) is a UI interaction, not a click into the world, and leaves
/// the selection alone; so does one starting (or continuing) a gizmo
/// interaction (`on_gizmo`), so the drag can run. While mouse look holds the
/// pointer (#1754) the click is the world's, aimed at the crosshair: egui
/// hears no pointer, and a gizmo's hover is the hidden pointer's, whose press
/// [`drag::withhold_the_selecting_press`] withholds. The click that takes the
/// pointer back (`waiting`) does only that. While photo mode is on
/// (`framing`, #1972) no click picks: while framing the editors' windows are
/// hidden but their flags stand, and a pick would put a gizmo in the
/// picture; with the preview up the body is held, and nothing is edited
/// until the photo is done (#1973).
fn press_picks(
    framing: bool,
    waiting: bool,
    captured: bool,
    over_egui: bool,
    on_gizmo: bool,
) -> bool {
    !framing && !waiting && (captured || !(over_egui || on_gizmo))
}

/// Where a pick is aimed in a window of `window` logical size (#1754): at the
/// `cursor`, or at the centre while mouse look holds the pointer - where its
/// crosshair is, and where the hidden pointer is not.
fn pick_point(cursor: Option<Vec2>, window: Vec2, captured: bool) -> Option<Vec2> {
    if captured { Some(window / 2.0) } else { cursor }
}

impl ScenePick<'_, '_> {
    /// Where the pointer is in the primary window, if it is in it at all -
    /// its centre while mouse look holds the pointer ([`pick_point`]).
    pub(super) fn cursor_position(&self) -> Option<Vec2> {
        let window = self.windows.single().ok()?;
        pick_point(
            window.cursor_position(),
            window.size(),
            self.pointer_captured(),
        )
    }

    /// Whether mouse look holds the pointer (#1754).
    pub(super) fn pointer_captured(&self) -> bool {
        self.first_person
            .as_deref()
            .is_some_and(crate::camera::FirstPerson::mouse_look_captured)
    }

    /// Whether photo mode is on (#1972): the scene takes no clicks.
    pub(super) fn framing(&self) -> bool {
        self.framing.as_deref().is_some_and(|framing| framing.0)
    }

    /// Whether mouse look waits for a click on the world to take the pointer
    /// back (#1754) - a click that is nothing else.
    pub(super) fn mouse_look_waiting(&self) -> bool {
        self.first_person
            .as_deref()
            .is_some_and(crate::camera::FirstPerson::mouse_look_waiting)
    }

    /// The world ray under the cursor, or `None` when there is no cursor,
    /// no camera, or the cursor sits outside the viewport.
    pub(super) fn cursor_ray(&self) -> Option<Ray3d> {
        let cursor = self.cursor_position()?;
        let (camera, cam_tf) = self.cameras.single().ok()?;
        camera.viewport_to_world(cam_tf, cursor).ok()
    }

    /// Cast both rays along `ray` and return whichever surface is nearer.
    pub(super) fn hit_along(&mut self, ray: Ray3d) -> Option<SceneHit> {
        let mesh_hit = self
            .raycast
            .cast_ray(ray, &MeshRayCastSettings::default())
            .first()
            .map(|(entity, hit)| (*entity, hit.triangle_index, hit.point, hit.distance));
        // Predicate-filtered rather than layer-filtered because from most
        // camera angles the nearest collider under the cursor is the player
        // chassis, a peer or a prop sensor - none of them the ground, and all
        // of them already accounted for by the mesh ray.
        let filter = SpatialQueryFilter::default();
        let terrain = &self.terrain;
        let terrain_hit = self
            .spatial
            .cast_ray_predicate(
                ray.origin,
                ray.direction,
                SCENE_PICK_RANGE,
                true,
                &filter,
                &|e| terrain.get(e).is_ok(),
            )
            .map(|hit| (ray.origin + *ray.direction * hit.distance, hit.distance));

        nearer_hit(mesh_hit, terrain_hit)
    }

    /// The nearest copy of an instance set, as `(placement, copy)`, of those
    /// `keep` keeps, whose collider `ray` meets, and how far along it
    /// (#1644): what truly stands in the way, where its box only bounds it.
    pub(super) fn copy_collider_along(
        &self,
        ray: Ray3d,
        keep: &dyn Fn((usize, usize)) -> bool,
    ) -> Option<((usize, usize), f32)> {
        let copies = &self.copies;
        let hit = self.spatial.cast_ray_predicate(
            ray.origin,
            ray.direction,
            SCENE_PICK_RANGE,
            false,
            &SpatialQueryFilter::default(),
            &|e| {
                copies
                    .get(e)
                    .is_ok_and(|copy| keep((copy.placement, copy.copy)))
            },
        )?;
        let copy = copies.get(hit.entity).ok()?;
        Some(((copy.placement, copy.copy), hit.distance))
    }
}

/// Which merged copy of an instance set a scene click picks (#1644; first
/// written for #1590's Berlin items) - one whose meshes a mesh ray cannot
/// see - from the nearest whose `collider` the ray meets, the nearest whose
/// baked box it enters (`boxed`), and the `scene` the mesh and terrain rays
/// hit - how far, and whether it is the owner's own placed content (a prim
/// or a placement) - each `(copy, distance)`; with how far along the ray
/// the pick stands, so a copy drawn whole can be weighed against it.
///
/// The owner's placed content is what the editor is for: a merged thing
/// takes a click from it only where its collider truly stands in front,
/// never by a box, which a bench under a crown would lose to. Otherwise the
/// nearer of the two hits, where it is no farther than what the scene hit.
pub(super) fn merged_pick_of<T>(
    collider: Option<(T, f32)>,
    boxed: Option<(T, f32)>,
    scene: Option<(f32, bool)>,
) -> Option<(T, f32)> {
    match scene {
        Some((at, true)) => collider.filter(|(_, d)| *d < at),
        _ => {
            let nearest = match (collider, boxed) {
                (Some(c), Some(b)) => Some(if c.1 <= b.1 { c } else { b }),
                (c, b) => c.or(b),
            }?;
            scene
                .is_none_or(|(at, _)| nearest.1 <= at)
                .then_some(nearest)
        }
    }
}

/// Merge the mesh ray's answer with the terrain ray's: nearest wins.
///
/// Split out from [`ScenePick::hit_along`] so the ordering rule - the one
/// thing #1134 could silently get wrong - is testable without a window, a
/// camera or a physics world.
pub(super) fn nearer_hit(
    mesh: Option<(Entity, Option<usize>, Vec3, f32)>,
    terrain: Option<(Vec3, f32)>,
) -> Option<SceneHit> {
    match (mesh, terrain) {
        (Some((entity, triangle_index, point, mesh_d)), Some((_, terrain_d)))
            if mesh_d <= terrain_d =>
        {
            Some(SceneHit::Mesh {
                entity,
                triangle_index,
                point,
            })
        }
        (_, Some((point, _))) => Some(SceneHit::Terrain { point }),
        (Some((entity, triangle_index, point, _)), None) => Some(SceneHit::Mesh {
            entity,
            triangle_index,
            point,
        }),
        (None, None) => None,
    }
}

/// How far a scene-pick ray reaches, in metres. Matches the inventory drop
/// ray's reach; a room's terrain is a few hundred metres across, so this only
/// ever runs out over open sky.
const SCENE_PICK_RANGE: f32 = 4096.0;

/// Drag session state spanning all the frames between mouse-down and
/// mouse-release on the gizmo. Holds the identity of the entity being
/// dragged, the world-space pose it started at (so `Escape` can snap it
/// back and copy-on-drag can draw a ghost of the origin), whether the
/// drag is in copy-mode (Shift held at drag start), whether the user has
/// aborted this drag with `Escape`, and which editor owns the writeback.
#[derive(Default)]
pub(crate) struct DragState {
    pub(crate) active_entity: Option<Entity>,
    pub(crate) original_world_tf: Transform,
    pub(crate) is_copy: bool,
    pub(crate) aborted: bool,
    pub(crate) target: ActiveTarget,
    /// `Some` while the dragged entity is a blob element proxy (#705):
    /// the routing snapshot for the element writeback. Captured at the
    /// rising edge so mid-drag selection changes can't reroute it.
    pub(crate) blob: Option<blob::write::BlobDragInfo>,
}

#[cfg(test)]
mod pick_tests {
    use super::*;

    /// **Under mouse look a pick is aimed at the crosshair** (#1754): the
    /// window's centre while mouse look holds the pointer, wherever the hidden
    /// pointer sits - and with the pointer free, at the pointer, or nowhere
    /// when it is outside the window.
    #[test]
    fn under_mouse_look_a_pick_is_aimed_at_the_crosshair() {
        let window = Vec2::new(1280.0, 720.0);
        let pointer = Some(Vec2::new(40.0, 600.0));
        assert_eq!(
            pick_point(pointer, window, true),
            Some(Vec2::new(640.0, 360.0))
        );
        assert_eq!(
            pick_point(None, window, true),
            Some(Vec2::new(640.0, 360.0))
        );
        assert_eq!(pick_point(pointer, window, false), pointer);
        assert_eq!(pick_point(None, window, false), None);
    }

    /// **Under mouse look a click picks at the crosshair, and the click
    /// that takes the pointer back picks nothing** (#1754). The controls are
    /// the free pointer's rules: a click on a window or on a gizmo's handle
    /// does not pick, one into the world does.
    #[test]
    fn under_mouse_look_a_click_is_the_worlds() {
        // framing, waiting, captured, over egui, on a gizmo.
        assert!(
            press_picks(false, false, false, false, false),
            "control: the world"
        );
        assert!(
            !press_picks(false, false, false, true, false),
            "control: a window"
        );
        assert!(
            !press_picks(false, false, false, false, true),
            "control: a handle"
        );
        assert!(
            press_picks(false, false, true, true, true),
            "held: egui's last sight of the pointer and the hidden pointer's hover count for nothing"
        );
        assert!(
            !press_picks(false, true, false, false, false),
            "the click that takes the pointer back"
        );
    }

    /// **While a photo is being framed no click picks** (#1972), whatever
    /// else holds: a click straight into the world, one under mouse look,
    /// one the pointer's return would otherwise have been. The controls are
    /// the same presses with framing off.
    #[test]
    fn framing_a_photo_picks_nothing() {
        for waiting in [false, true] {
            for captured in [false, true] {
                for over_egui in [false, true] {
                    for on_gizmo in [false, true] {
                        assert!(
                            !press_picks(true, waiting, captured, over_egui, on_gizmo),
                            "framing picked: waiting {waiting}, captured {captured}, \
                             over egui {over_egui}, on a gizmo {on_gizmo}"
                        );
                    }
                }
            }
        }
        assert!(press_picks(false, false, false, false, false));
        assert!(press_picks(false, false, true, false, false));
    }

    /// #1590, #1644: the owner's own content keeps a click from every
    /// merged copy's box, and from a collider behind it; a collider truly in
    /// front takes it. Over ground, the nearer of collider and box wins,
    /// where it is nearer than the ground.
    #[test]
    fn a_merged_copy_takes_a_click_only_where_it_stands_in_front() {
        let pick_of = |collider, boxed, scene| {
            merged_pick_of::<(usize, usize)>(collider, boxed, scene).map(|(copy, _)| copy)
        };
        // A tree's copy and a house's, of two seeded sets.
        let tree = || (3, 0);
        let house = || (1, 7);
        // A bench under a crown: the crown's box is nearer, the bench wins.
        assert_eq!(pick_of(None, Some((tree(), 3.0)), Some((8.0, true))), None);
        // A shell in front of the owner's statue: the shell wins.
        assert_eq!(
            pick_of(Some((house(), 5.0)), None, Some((8.0, true))),
            Some(house())
        );
        // Behind the statue: the statue.
        assert_eq!(pick_of(Some((house(), 9.0)), None, Some((8.0, true))), None);
        // Over ground, a crown's box nearer than a trunk behind it.
        assert_eq!(
            pick_of(
                Some((house(), 12.0)),
                Some((tree(), 6.0)),
                Some((20.0, false))
            ),
            Some(tree())
        );
        // Past the ground the ray met: nothing.
        assert_eq!(
            pick_of(None, Some((tree(), 25.0)), Some((20.0, false))),
            None
        );
        // Into the sky.
        assert_eq!(pick_of(None, Some((tree(), 25.0)), None), Some(tree()));
        assert_eq!(pick_of(None, None, None), None);
    }

    fn mesh(distance: f32) -> Option<(Entity, Option<usize>, Vec3, f32)> {
        Some((
            Entity::from_raw_u32(1).expect("raw entity 1 is valid"),
            Some(7),
            Vec3::new(0.0, 0.0, -distance),
            distance,
        ))
    }

    fn ground(distance: f32) -> Option<(Vec3, f32)> {
        Some((Vec3::new(0.0, 0.0, -distance), distance))
    }

    /// The regression #1134 could have shipped silently.
    ///
    /// Sequence: the owner points at a hillside with a prop standing on the
    /// far side of the hill and left-clicks. Before #1134 the terrain mesh was
    /// in the mesh ray's list and won on distance, so the click cleared the
    /// selection. Making the terrain mesh `RENDER_WORLD`-only takes it out of
    /// that list without any error, and the mesh ray then happily reports the
    /// hidden prop as the nearest hit - the owner would select something they
    /// cannot see, through a hill. Merging the terrain ray back in by distance
    /// is what restores the old answer.
    #[test]
    fn ground_in_front_of_a_prop_wins_so_a_hill_still_hides_what_is_behind_it() {
        let hit = nearer_hit(mesh(40.0), ground(12.0));
        assert!(
            matches!(hit, Some(SceneHit::Terrain { .. })),
            "a prop 28 m behind the hillside was picked through it"
        );
    }

    /// The other half of the same ordering: a prop standing in front of the
    /// ground is still the thing that was clicked. Without this the fix would
    /// over-correct and make every click a ground click, since the terrain ray
    /// hits somewhere for nearly every ray that leaves the camera.
    #[test]
    fn a_prop_in_front_of_the_ground_still_wins() {
        let hit = nearer_hit(mesh(5.0), ground(12.0));
        match hit {
            Some(SceneHit::Mesh { triangle_index, .. }) => assert_eq!(
                triangle_index,
                Some(7),
                "the hit triangle must survive the merge - face picking reads it"
            ),
            _ => panic!("the nearer prop was not picked"),
        }
    }

    /// Sequence: the owner right-clicks bare ground to place an object. The
    /// mesh ray now returns nothing at all there, so without the terrain ray
    /// the menu reads it as empty sky and dismisses - "place here" would stop
    /// working on exactly the surface it exists for.
    #[test]
    fn bare_ground_is_a_hit_even_though_the_mesh_ray_returns_nothing() {
        let hit = nearer_hit(None, ground(30.0));
        match hit {
            Some(SceneHit::Terrain { point }) => assert_eq!(
                point,
                Vec3::new(0.0, 0.0, -30.0),
                "the placement anchor must be the terrain ray's point"
            ),
            _ => panic!("bare ground read as empty sky - the context menu would dismiss"),
        }
    }

    /// A ray that leaves the world hits neither. Both callers key their
    /// dismiss/clear behaviour off this, so it has to stay distinguishable
    /// from a ground hit rather than collapsing into one.
    #[test]
    fn open_sky_is_still_a_miss() {
        assert!(nearer_hit(None, None).is_none());
    }

    /// A tie goes to the mesh. Water planes and the road decals are drawn at
    /// or very near the ground, and the pre-#1134 single-ray ordering resolved
    /// a coincident hit in the mesh's favour because the ground was just
    /// another entry in the same sorted list.
    #[test]
    fn a_coincident_hit_resolves_to_the_mesh_as_it_did_before() {
        let hit = nearer_hit(mesh(12.0), ground(12.0));
        assert!(matches!(hit, Some(SceneHit::Mesh { .. })));
    }
}
