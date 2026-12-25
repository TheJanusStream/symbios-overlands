//! The small bar beside the thing somebody holds (#2080): its name, and
//! what can be done with it in words - move, turn, smaller, bigger, copy,
//! remove, edit parts - for a person who has never seen a 3D program and
//! will not find a right-click menu or a tab. With a part selected it says
//! how many copies an edit of that part changes, and gives this one an item
//! of its own.
//!
//! Every button is an edit the World Editor or a drag could make too, goes
//! through the same functions, and is one step of the undo list under the
//! thing's name.

use bevy::ecs::hierarchy::ChildOf;
use bevy::prelude::*;
use bevy_egui::{EguiContexts, egui};
use transform_gizmo_bevy::GizmoTarget;

use crate::pds::{Placement, RoomRecord};
use crate::state::LiveRoomRecord;
use crate::ui::room::RoomEditorState;
use crate::world_builder::{PlacementMarker, PrimMarker};

use super::copy::InstanceCopyProxy;
use super::hold::{self, Handles, Hold};
use super::{ActiveTarget, GizmoDetachedPrim, GizmoFocus};

/// One press of Bigger, as a factor; Smaller is its inverse, so the two
/// undo each other.
const SIZE_STEP: f32 = 1.1;

/// Room between a thing and the copy set down beside it (m).
const COPY_GAP_M: f32 = 0.5;

/// How near the ground under it an unsnapped thing counts as standing on
/// it (m): its copy then stands on the ground too, not in the air beside a
/// slope.
const ON_THE_GROUND_M: f32 = 0.5;

/// How far above the thing's middle the handles reach (logical px): the bar
/// stays clear of them.
const HANDLES_REACH_PX: f32 = 100.0;

/// The layer of everything drawn straight over the world here. Not
/// `Background`: egui counts that as the world itself, and a press on the bar
/// would also be a click on the ground behind it, which lets go of the thing.
pub(super) const OVER_THE_WORLD: egui::Order = egui::Order::Middle;

/// What a button asks for.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Act {
    /// Pick it up to set it down somewhere else (#2083).
    Lift,
    Show(Handles),
    Size(f32),
    Copy,
    Remove,
    EditParts,
    MakeItsOwn,
    BackToWhole,
}

/// What is held, and where it stands.
#[derive(Clone)]
struct Held {
    placement: usize,
    /// The copy of a set, where one is picked (#1644).
    copy: Option<usize>,
    /// The selected part of the item, or `None` for the whole thing.
    part: Option<(String, Vec<usize>)>,
    stands: Transform,
}

/// Draw the bar and do what it is asked.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(super) fn placed_bar_ui(
    mut contexts: EguiContexts,
    mut panels: ResMut<crate::ui::toolbar::UiPanels>,
    (session, room_did): (
        Option<Res<bevy_symbios_multiuser::auth::AtprotoSession>>,
        Option<Res<crate::state::CurrentRoomDid>>,
    ),
    avatar: Res<crate::ui::avatar::AvatarEditorState>,
    mut room: ResMut<RoomEditorState>,
    mut hold: ResMut<Hold>,
    record: Option<ResMut<LiveRoomRecord>>,
    mut carrying: ResMut<crate::ui::inventory::PendingGeneratorDrop>,
    targets: Query<(
        &GlobalTransform,
        &GizmoTarget,
        Option<&PlacementMarker>,
        Option<&InstanceCopyProxy>,
        Option<(&PrimMarker, &GizmoDetachedPrim)>,
    )>,
    (anchors, parents): (Query<&PlacementMarker>, Query<&ChildOf>),
    cameras: Query<(&Camera, &GlobalTransform), crate::camera::IsWorldCamera>,
    focus: Res<GizmoFocus>,
    free: Res<crate::ui::layout::PanelFreeRect>,
    heightmap: Option<Res<crate::terrain::FinishedHeightMap>>,
    (mut undo_labels, mut toasts): (
        ResMut<crate::ui::undo::PendingUndoLabels>,
        ResMut<crate::notify::Toasts>,
    ),
    time: Res<Time>,
) {
    if carrying.is_carried_by_click() {
        if let Ok(ctx) = contexts.ctx_mut() {
            crate::ui::inventory::carry::hint(ctx, carrying.lifted.is_some());
        }
        return;
    }
    let owns = crate::ui::toolbar::owns_current_room(session.as_deref(), room_did.as_deref());
    let may_hold = hold::may_hold(panels.world_editor, owns, &room);
    if super::engaged_target(&room, &avatar, may_hold) != ActiveTarget::Room
        || !room.extra_placements.is_empty()
    {
        return;
    }
    let (Some(mut record), Ok(ctx)) = (record, contexts.ctx_mut()) else {
        return;
    };
    // A modal or a drag has the person's attention, and a dragged thing
    // would tow the bar along.
    if targets.iter().any(|(_, gizmo, ..)| gizmo.is_active())
        || crate::ui::confirm::modal_is_open(ctx)
        || carrying.generator_name.is_some()
    {
        return;
    }
    let Some(held) = targets
        .iter()
        .next()
        .and_then(|(stands, _, marker, proxy, part)| {
            let placement = match (marker, part) {
                (Some(marker), _) => marker.0,
                // A part is out of its tree while it carries the gizmo.
                (None, Some((_, detached))) => {
                    std::iter::successors(Some(detached.original_parent), |at| {
                        parents.get(*at).ok().map(ChildOf::parent)
                    })
                    .find_map(|at| anchors.get(at).ok())?
                    .0
                }
                (None, None) => return None,
            };
            Some(Held {
                placement,
                copy: proxy.map(|proxy| proxy.copy),
                part: part.map(|(marker, _)| (marker.generator_ref.clone(), marker.path.clone())),
                stands: stands.compute_transform(),
            })
        })
    else {
        return;
    };
    if held.part.is_none() && !hold::has_whole(&record.0, held.placement) {
        return;
    }
    let Ok((camera, eye)) = cameras.single() else {
        return;
    };
    let screen = free.0.unwrap_or_else(|| ctx.content_rect());
    let Some([foot, _]) = place(camera, eye, &held, &focus)
        .map(|at| at.map(|at| crate::ui::theme::window_to_egui(ctx, at)))
        .filter(|[foot, handles]| in_view(screen, *foot, *handles))
    else {
        return;
    };

    let id = egui::Id::new("placed_thing_bar");
    let size = ctx
        .memory(|memory| memory.area_rect(id))
        .map_or(egui::vec2(420.0, 64.0), |rect| rect.size());
    // Beside the editor's window where there is room, and under it where
    // there is none: the window is what somebody opened to read.
    let window = ctx.memory(|memory| {
        memory.area_rect(crate::ui::shortcuts::window_area_id(
            crate::ui::layout::UiWindow::WorldEditor,
        ))
    });
    let at = beside(
        keep_in(screen.shrink(8.0), foot, size),
        size,
        window.filter(|_| panels.world_editor),
        screen.shrink(8.0),
    );
    // Up at once, but never under a pointer that may be half way through a
    // double click: the second press would land on a button.
    let now = time.elapsed_secs_f64();
    if hold.is_fresh(now)
        && ctx.pointer_latest_pos().is_some_and(|pointer| {
            egui::Rect::from_min_size(at, size)
                .expand(12.0)
                .contains(pointer)
        })
    {
        return;
    }
    let mut asked = None;
    egui::Area::new(id)
        .order(OVER_THE_WORLD)
        .fixed_pos(at)
        .constrain(false)
        .show(ctx, |ui| {
            egui::Frame::popup(ui.style()).show(ui, |ui| {
                asked = match &held.part {
                    None => whole_row(ui, &record.0, &held, hold.handles),
                    Some((item, path)) => part_row(ui, &record.0, &held, item, path),
                };
            });
        });

    let Some(act) = asked else {
        return;
    };
    let name = held.part.as_ref().map_or_else(
        || hold::name_of(&record.0, held.placement),
        |(item, _)| hold::item_name(item),
    );
    let ground = heightmap.as_deref();
    let done: Result<Option<String>, String> = match act {
        Act::Show(handles) => {
            hold.handles = handles;
            Ok(None)
        }
        Act::Lift => {
            if let Some(item) = record.0.placements[held.placement].generator_ref() {
                carrying.lift(held.placement, item);
            }
            Ok(None)
        }
        Act::EditParts => {
            if let Some(item) = record.0.placements[held.placement].generator_ref() {
                room.enter_parts(item, held.stands.translation);
                panels.world_editor = true;
                crate::ui::shortcuts::expand_window(ctx, crate::ui::layout::UiWindow::WorldEditor);
            }
            Ok(None)
        }
        Act::BackToWhole => {
            room.take_whole(held.placement);
            Ok(None)
        }
        Act::Size(factor) => resize(
            &mut record.bypass_change_detection().0,
            &held,
            factor,
            ground,
        )
        .map(|()| Some(format!("resize of {name}"))),
        Act::Copy => {
            let aside = aside(eye, focus.half);
            copy_beside(
                &mut record.bypass_change_detection().0,
                &held,
                aside,
                ground,
            )
            .map(|(placement, copy)| {
                room.pick_copy(placement, copy);
                Some(format!("copy of {name}"))
            })
        }
        Act::Remove => remove(&mut record.bypass_change_detection().0, &held).map(|()| {
            room.clear_selection();
            toasts.info(format!("Removed {name} - Ctrl+Z brings it back"), now);
            Some(format!("removal of {name}"))
        }),
        Act::MakeItsOwn => {
            hold::make_its_own(&mut record.bypass_change_detection().0, held.placement).map(|own| {
                if let Some((_, path)) = &held.part {
                    room.move_among_parts_to(&own, path, held.stands.translation);
                }
                Some(format!("making {name} its own"))
            })
        }
    };
    match done {
        Ok(Some(label)) => {
            undo_labels.set_room(label);
            crate::ui::room::settle_edit(&mut record.bypass_change_detection().0);
            record.set_changed();
        }
        Ok(None) => {}
        Err(reason) => toasts.warn(reason, now),
    }
}

/// Where in the window the bar's foot goes - over the middle of the thing's
/// top, and clear of its handles - and where the handles are. `None` behind
/// the camera.
fn place(
    camera: &Camera,
    eye: &GlobalTransform,
    held: &Held,
    focus: &GizmoFocus,
) -> Option<[Vec2; 2]> {
    let stands = camera
        .world_to_viewport(eye, held.stands.translation)
        .ok()?;
    let top = focus
        .centre
        .and_then(|centre| {
            camera
                .world_to_viewport(eye, centre + Vec3::Y * focus.half.y)
                .ok()
        })
        .unwrap_or(stands);
    let foot = Vec2::new(stands.x, (top.y - 12.0).min(stands.y - HANDLES_REACH_PX));
    Some([foot, stands])
}

/// Whether any of the held thing between its handles and its top is on
/// `screen`. Not the top alone: a tall thing seen from near has its top far
/// above the window and still fills it, and its bar would be gone.
fn in_view(screen: egui::Rect, foot: egui::Pos2, handles: egui::Pos2) -> bool {
    egui::Rect::from_two_pos(foot, handles)
        .expand(HANDLES_REACH_PX)
        .intersects(screen)
}

/// The bar's corner: over `foot`, moved no farther than keeps it whole on
/// `screen`.
fn keep_in(screen: egui::Rect, foot: egui::Pos2, size: egui::Vec2) -> egui::Pos2 {
    let within = |at: f32, lo: f32, hi: f32| at.min(hi).max(lo);
    egui::pos2(
        within(
            foot.x - size.x / 2.0,
            screen.left(),
            screen.right() - size.x,
        ),
        within(foot.y - size.y, screen.top(), screen.bottom() - size.y),
    )
}

/// `at` moved sideways, by as little as it takes, to where a bar of `size`
/// is clear of `window`; as it is where neither side of the window has room.
fn beside(
    at: egui::Pos2,
    size: egui::Vec2,
    window: Option<egui::Rect>,
    screen: egui::Rect,
) -> egui::Pos2 {
    const GAP: f32 = 8.0;
    let Some(window) = window.filter(|window| {
        window
            .expand(GAP)
            .intersects(egui::Rect::from_min_size(at, size))
    }) else {
        return at;
    };
    [window.right() + GAP, window.left() - GAP - size.x]
        .into_iter()
        .filter(|x| *x >= screen.left() && x + size.x <= screen.right())
        .min_by(|a, b| (a - at.x).abs().total_cmp(&(b - at.x).abs()))
        .map_or(at, |x| egui::pos2(x, at.y))
}

/// Which way, and how far, a copy is set down beside a thing half as big as
/// `half`: to the right as the person sees it, clear of the first.
fn aside(eye: &GlobalTransform, half: Vec3) -> Vec3 {
    let right = eye.right();
    let right = Vec3::new(right.x, 0.0, right.z).normalize_or(Vec3::X);
    let reach = right.x.abs() * half.x + right.z.abs() * half.z;
    right * (2.0 * reach + COPY_GAP_M)
}

/// The buttons of a whole thing.
fn whole_row(ui: &mut egui::Ui, record: &RoomRecord, held: &Held, handles: Handles) -> Option<Act> {
    let placement = record.placements.get(held.placement)?;
    let mut asked = None;
    let (turns, grows, note) = match placement {
        Placement::Absolute { size, .. } => {
            let note = (!size.is_one()).then(|| format!("{:.0} % of its size", size.0 * 100.0));
            (true, true, note)
        }
        Placement::Instances { copies, .. } => {
            let note = held
                .copy
                .is_none()
                .then(|| format!("{} together", copies.len()));
            (true, held.copy.is_some(), note)
        }
        Placement::Grid { counts, .. } => (
            true,
            false,
            Some(format!("{} in rows", counts.iter().product::<u32>())),
        ),
        Placement::Scatter { count, .. } => {
            (false, false, Some(format!("up to {count}, spread out")))
        }
        Placement::Unknown => return None,
    };
    ui.horizontal(|ui| {
        ui.strong(hold::name_of(record, held.placement));
        if let Some(note) = note {
            ui.weak(note);
        }
    });
    ui.horizontal(|ui| {
        if matches!(placement, Placement::Absolute { .. })
            && ui
                .button("Move")
                .on_hover_text("Pick it up. It follows the pointer until you click.")
                .clicked()
        {
            asked = Some(Act::Lift);
        }
        let mut shows = |ui: &mut egui::Ui, which: Handles, word: &str, hover: &str| {
            if ui
                .add(egui::Button::selectable(handles == which, word).frame_when_inactive(true))
                .on_hover_text(hover)
                .clicked()
            {
                asked = Some(Act::Show(if handles == which {
                    Handles::All
                } else {
                    which
                }));
            }
        };
        // One thing is picked up; a wood or a row has only its arrows.
        let lifts = matches!(placement, Placement::Absolute { .. });
        if !lifts {
            shows(
                ui,
                Handles::Move,
                "Move",
                "Show only the arrows, and pull one",
            );
        }
        if turns {
            shows(
                ui,
                Handles::Turn,
                "Turn",
                "Show only the rings, and pull one",
            );
        }
        ui.separator();
        if grows {
            if ui
                .button("Smaller")
                .on_hover_text("Make this one a little smaller")
                .clicked()
            {
                asked = Some(Act::Size(1.0 / SIZE_STEP));
            }
            if ui
                .button("Bigger")
                .on_hover_text("Make this one a little bigger")
                .clicked()
            {
                asked = Some(Act::Size(SIZE_STEP));
            }
            ui.separator();
        }
        if ui
            .button("Copy")
            .on_hover_text("Put another one beside it")
            .clicked()
        {
            asked = Some(Act::Copy);
        }
        if ui
            .button("Remove")
            .on_hover_text("Take it out of your world. Ctrl+Z brings it back.")
            .clicked()
        {
            asked = Some(Act::Remove);
        }
        ui.separator();
        if ui
            .button("Edit parts")
            .on_hover_text("Change what it is made of. A double click on a part does the same.")
            .clicked()
        {
            asked = Some(Act::EditParts);
        }
    });
    asked
}

/// The line and the buttons of a part.
fn part_row(
    ui: &mut egui::Ui,
    record: &RoomRecord,
    held: &Held,
    item: &str,
    path: &[usize],
) -> Option<Act> {
    let mut asked = None;
    let name = hold::item_name(item);
    let copies = hold::copies_of(record, item);
    let whole = hold::has_whole(record, held.placement);
    ui.horizontal(|ui| {
        ui.strong(if path.is_empty() {
            name
        } else {
            format!("A part of {name}")
        });
        if copies > 1 {
            ui.label(format!("changes all {copies} copies"));
        }
    });
    if !whole {
        return None;
    }
    ui.horizontal(|ui| {
        if ui
            .button("Back to the whole thing")
            .on_hover_text("Move, turn or copy it as one. Clicks take whole things again.")
            .clicked()
        {
            asked = Some(Act::BackToWhole);
        }
        let shared = record
            .placements
            .iter()
            .filter(|placement| placement.generator_ref() == Some(item))
            .count()
            > 1;
        if shared {
            let (word, hover) = match record.placements.get(held.placement) {
                Some(Placement::Absolute { .. }) => (
                    "Make this one its own",
                    "Then its parts can be changed and the others stay as they are.",
                ),
                _ => (
                    "Make this group its own",
                    "Then these can be changed and the others stay as they are.",
                ),
            };
            if ui.button(word).on_hover_text(hover).clicked() {
                asked = Some(Act::MakeItsOwn);
            }
        }
    });
    asked
}

const GONE: &str = "That thing is no longer there.";

/// Make what is held `factor` times as big.
fn resize(
    record: &mut RoomRecord,
    held: &Held,
    factor: f32,
    ground: Option<&crate::terrain::FinishedHeightMap>,
) -> Result<(), String> {
    if let Some(copy) = held.copy {
        let mut grown = held.stands;
        grown.scale *= factor;
        return super::copy::commit_copy_drag(
            record,
            (held.placement, copy),
            &grown,
            &held.stands,
            ground,
            false,
        )
        .map(|_| ())
        .ok_or_else(|| GONE.to_string());
    }
    match record.placements.get_mut(held.placement) {
        Some(Placement::Absolute { size, .. }) => {
            let next = size.times(factor);
            if next == *size {
                return Err(String::from(if factor > 1.0 {
                    "It cannot get any bigger."
                } else {
                    "It cannot get any smaller."
                }));
            }
            *size = next;
            Ok(())
        }
        _ => Err(GONE.to_string()),
    }
}

/// Set another of what is held down `aside` of it. Where it was put: its
/// placement, and its number in a set.
fn copy_beside(
    record: &mut RoomRecord,
    held: &Held,
    aside: Vec3,
    ground: Option<&crate::terrain::FinishedHeightMap>,
) -> Result<(usize, Option<usize>), String> {
    let mut there = held.stands;
    there.translation += aside;
    if let Some(copy) = held.copy {
        if let Some(full) = crate::pds::instances::copy_refusal(record, held.placement) {
            return Err(full.to_string());
        }
        return super::copy::commit_copy_drag(
            record,
            (held.placement, copy),
            &there,
            &held.stands,
            ground,
            true,
        )
        .map(|copy| (held.placement, Some(copy)))
        .ok_or_else(|| GONE.to_string());
    }
    use crate::ui::room::caps::Cap;
    if Cap::Placements.is_full(record.placements.len()) {
        return Err(Cap::Placements.full_reason());
    }
    let mut another = record.placements.get(held.placement).ok_or(GONE)?.clone();
    // One standing free on the ground stands on it there too.
    if let Placement::Absolute {
        snap_to_terrain: false,
        ..
    } = &another
        && let Some(ground) = ground
    {
        let under = |at: Vec3| crate::world_builder::snapped_ground_y(&ground.0, at.x, at.z, None);
        let (here, beside) = (under(held.stands.translation), under(there.translation));
        if (held.stands.translation.y - here).abs() <= ON_THE_GROUND_M {
            there.translation.y += beside - here;
        }
    }
    if !super::commit::write_transform_into_placement(&mut another, &there, &held.stands, ground) {
        return Err(GONE.to_string());
    }
    record.placements.push(another);
    Ok((record.placements.len() - 1, None))
}

/// Take what is held out of the world: a set's copy alone, or the
/// placement. Its item stays in the Items list, as a placement deleted
/// there leaves it.
fn remove(record: &mut RoomRecord, held: &Held) -> Result<(), String> {
    let Some(copy) = held.copy else {
        if held.placement >= record.placements.len() {
            return Err(GONE.to_string());
        }
        record.placements.remove(held.placement);
        return Ok(());
    };
    match record.placements.get_mut(held.placement) {
        Some(Placement::Instances { copies, .. }) if copy < copies.len() => {
            copies.remove(copy);
            Ok(())
        }
        _ => Err(GONE.to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pds::{Fp, Fp3, Generator, PlacementSize, TransformData};

    fn bench(at: [f32; 3]) -> RoomRecord {
        let mut record = RoomRecord::default_for_did("did:plc:bar");
        record.generators.clear();
        record
            .generators
            .insert("bench".into(), Generator::default_cuboid());
        record.placements = vec![Placement::Absolute {
            generator_ref: "bench".into(),
            transform: TransformData {
                translation: Fp3(at),
                ..Default::default()
            },
            snap_to_terrain: false,
            avoid_water: false,
            avoid_water_clearance: Fp(0.0),
            seed: Some(4),
            params: Default::default(),
            size: PlacementSize(1.5),
        }];
        record
    }

    fn held(at: [f32; 3]) -> Held {
        Held {
            placement: 0,
            copy: None,
            part: None,
            stands: Transform::from_translation(at.into()),
        }
    }

    /// A press on the bar is not a click on the world behind it.
    #[test]
    fn a_press_on_the_bar_stays_on_the_bar() {
        let ctx = egui::Context::default();
        let over = |at: egui::Pos2| {
            let mut found = false;
            for _ in 0..3 {
                let input = egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(800.0, 600.0),
                    )),
                    events: vec![egui::Event::PointerMoved(at)],
                    ..Default::default()
                };
                let mut out = ctx.run_ui(input, |ui| {
                    egui::Area::new(egui::Id::new("placed_thing_bar"))
                        .order(OVER_THE_WORLD)
                        .fixed_pos(egui::pos2(100.0, 100.0))
                        .show(ui.ctx(), |ui| ui.allocate_space(egui::vec2(200.0, 60.0)));
                    found = ui.ctx().is_pointer_over_egui();
                });
                out.textures_delta.clear();
            }
            found
        };
        assert!(over(egui::pos2(150.0, 130.0)));
        assert!(
            !over(egui::pos2(500.0, 400.0)),
            "and beside it is the world"
        );
    }

    /// The bar keeps off the editor's window while there is room beside it.
    #[test]
    fn the_bar_keeps_off_the_window() {
        let screen = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(1280.0, 720.0));
        let size = egui::vec2(400.0, 60.0);
        let at = egui::pos2(500.0, 200.0);
        assert_eq!(beside(at, size, None, screen), at);
        let narrow = egui::Rect::from_min_size(egui::pos2(100.0, 40.0), egui::vec2(600.0, 600.0));
        let moved = beside(at, size, Some(narrow), screen);
        assert_eq!((moved.x, moved.y), (708.0, 200.0));
        let wide = egui::Rect::from_min_size(egui::pos2(100.0, 40.0), egui::vec2(1000.0, 600.0));
        assert_eq!(
            beside(at, size, Some(wide), screen),
            at,
            "no room: under it"
        );
        let below = egui::Rect::from_min_size(egui::pos2(100.0, 400.0), egui::vec2(1000.0, 300.0));
        assert_eq!(beside(at, size, Some(below), screen), at, "not in its way");
    }

    /// Bigger and Smaller are each other's way back, and stop at the ends.
    #[test]
    fn bigger_then_smaller_is_the_size_it_had() {
        let at = [1.0, 2.0, 3.0];
        let mut record = bench(at);
        resize(&mut record, &held(at), SIZE_STEP, None).expect("grows");
        assert!((record.placements[0].size() - 1.65).abs() < 1e-4);
        resize(&mut record, &held(at), 1.0 / SIZE_STEP, None).expect("shrinks");
        assert!((record.placements[0].size() - 1.5).abs() < 1e-4);
        let mut presses = 0;
        while resize(&mut record, &held(at), SIZE_STEP, None).is_ok() {
            presses += 1;
            assert!(presses < 100, "it never stops growing");
        }
        assert_eq!(record.placements[0].size(), *PlacementSize::RANGE.end());
    }

    /// A copy is the thing again, size and seed and all, beside it.
    #[test]
    fn a_copy_is_the_same_thing_beside_the_first() {
        let at = [1.0, 2.0, 3.0];
        let mut record = bench(at);
        let written = |placement: &Placement| serde_json::to_string(placement).expect("written");
        let first = written(&record.placements[0]);
        let (index, copy) =
            copy_beside(&mut record, &held(at), Vec3::new(4.0, 0.0, 0.0), None).expect("copied");
        assert_eq!((index, copy), (1, None));
        assert_eq!(written(&record.placements[0]), first, "the first stays");
        let Placement::Absolute {
            transform,
            size,
            seed,
            ..
        } = &record.placements[1]
        else {
            panic!("another of the same kind");
        };
        assert_eq!(transform.translation.0, [5.0, 2.0, 3.0]);
        assert_eq!((size.0, *seed), (1.5, Some(4)));
    }

    /// Removing the thing leaves its item, and a stale bar removes nothing.
    #[test]
    fn removing_takes_the_thing_and_not_its_item() {
        let mut record = bench([0.0; 3]);
        remove(&mut record, &held([0.0; 3])).expect("removed");
        assert!(record.placements.is_empty());
        assert!(record.generators.contains_key("bench"));
        assert!(remove(&mut record, &held([0.0; 3])).is_err());
    }

    /// The bar is there as long as something of the thing is: a tower whose
    /// top is far over the window keeps it, and one that is all out of view
    /// - above, below or at the side - does not.
    #[test]
    fn a_thing_taller_than_the_window_keeps_its_bar() {
        let screen = egui::Rect::from_min_size(egui::pos2(0.0, 40.0), egui::vec2(800.0, 600.0));
        let seen = |x, top, handles| in_view(screen, egui::pos2(x, top), egui::pos2(x, handles));
        assert!(seen(400.0, 200.0, 350.0), "all of it");
        assert!(seen(400.0, -900.0, 350.0), "the top far above");
        assert!(seen(400.0, -900.0, 1500.0), "both ends off the screen");
        assert!(!seen(400.0, -900.0, -300.0), "above");
        assert!(!seen(400.0, 900.0, 1500.0), "below");
        assert!(!seen(-300.0, 200.0, 350.0), "at the side");
    }

    /// The bar stays whole on the screen, over the thing where it can.
    #[test]
    fn the_bar_stays_on_the_screen() {
        let screen = egui::Rect::from_min_size(egui::pos2(0.0, 40.0), egui::vec2(800.0, 600.0));
        let size = egui::vec2(400.0, 60.0);
        assert_eq!(
            keep_in(screen, egui::pos2(400.0, 300.0), size),
            egui::pos2(200.0, 240.0)
        );
        assert_eq!(
            keep_in(screen, egui::pos2(10.0, 20.0), size),
            egui::pos2(0.0, 40.0)
        );
        assert_eq!(
            keep_in(screen, egui::pos2(790.0, 900.0), size),
            egui::pos2(400.0, 580.0)
        );
    }
}
