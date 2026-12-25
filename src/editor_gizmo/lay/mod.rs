//! Laying things along a line (#2084): click points on the ground, see the
//! fence, the hedge, the trees, the lamps or the path run through them, and
//! finish with a double click or Enter. What comes out is one thing, whose
//! points can be moved afterwards by the dots drawn on them.
//!
//! [`Laying`] is the tool's state. [`lay_clicks`] turns clicks into points
//! and, at the end, into the record ([`rows`]); [`show_plan`] draws what
//! would stand there, see-through, through the point under the pointer;
//! [`lay_ui`] is the panel, and the dots of a line that is held. Nothing is
//! written until the line is finished, and nothing while a dot is dragged,
//! so a whole line, and a whole move of a point, is one step of the undo
//! list.

pub(crate) mod rows;

use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use bevy_egui::{EguiContexts, egui};

use crate::pds::line::{self, LaidLine, LineStyle};
use crate::pds::{Fp, Fp2, Generator, Placement, RoomRecord};
use crate::state::LiveRoomRecord;
use crate::ui::inventory::carry::{Ghost, Surfaces, draw_ghost};
use crate::ui::room::RoomEditorState;
use crate::world_builder::PlacementMarker;

use super::hold;
use rows::{Group, PIECES, Row};

/// How soon a second click is the second half of a double click (s), and
/// how far it may stray (logical px): the scene's own ([`hold`]).
const DOUBLE_CLICK_S: f64 = 0.4;
const CLICK_SLOP_PX: f32 = 6.0;

/// The most things shown see-through at once: past these the line on the
/// ground says where the rest go.
const MAX_GHOSTS: usize = 60;
/// How many of them are built in a frame.
const GHOSTS_PER_FRAME: usize = 3;

/// Past this a dot is not drawn: it would be nobody's to grab (m).
const DOTS_SEEN_M: f32 = 400.0;

/// What is being laid.
#[derive(Clone, Debug, Default, PartialEq)]
enum What {
    /// Paint on the ground.
    #[default]
    Path,
    /// One of [`PIECES`].
    Piece(usize),
    /// More of an item that stands in the world already, this wide (m).
    Thing { name: String, wide: f32 },
}

/// A line being drawn.
#[derive(Default)]
struct Drawing {
    points: Vec<Vec2>,
    /// The ground under the pointer.
    at: Option<Vec2>,
    /// Where the button went down.
    pressed: Option<Vec2>,
    /// The last click that made a point: when, and where on the screen.
    last: Option<(f64, Vec2)>,
    /// The panel's Done, or Enter, or a double click.
    done: bool,
}

/// A dot in somebody's hand.
struct Grab {
    /// The line with that dot where the pointer is.
    points: Vec<Vec2>,
    which: usize,
}

/// What [`show_plan`] draws.
#[derive(Default)]
struct Plan {
    /// The item, and the name it is drawn for: a new name builds it anew.
    item: Option<(String, std::sync::Arc<Generator>)>,
    stands: Vec<Transform>,
    line: Vec<Vec2>,
    /// The line is a path this wide, and is drawn as one.
    width: Option<f32>,
    /// The placement whose new line this is: not drawn meanwhile.
    hides: Option<usize>,
}

/// The tool: see the module docs.
#[derive(Resource, Default)]
pub(crate) struct Laying {
    drawing: Option<Drawing>,
    /// This frame's Enter finished the line, which is no longer being drawn
    /// when the shortcuts ask.
    took_enter: bool,
    what: What,
    /// The row of `what`, built once.
    row: Option<(What, Row)>,
    /// A painted path taken hold of, among the terrain's. It has no
    /// placement, so the room editor's selection cannot say it.
    path: Option<usize>,
    grab: Option<Grab>,
    plan: Plan,
    ghosts: Vec<Entity>,
    /// What `ghosts` are drawn for.
    drawn: Option<String>,
    hidden: Option<usize>,
}

impl Laying {
    /// Begin a line of whatever was laid last, a path at first. What a
    /// button anywhere calls; only the world's owner can lay anything.
    pub(crate) fn begin(&mut self) {
        self.drawing = Some(Drawing::default());
        self.path = None;
        self.grab = None;
    }

    /// [`Self::begin`] with its first point at `at` (world XZ).
    pub(crate) fn begin_at(&mut self, at: Vec2) {
        self.begin();
        if let Some(drawing) = &mut self.drawing {
            drawing.points.push(at);
        }
    }

    /// Begin a row of the item `name`, `wide` metres across.
    pub(crate) fn begin_with(&mut self, name: &str, wide: f32) {
        self.what = What::Thing {
            name: name.to_string(),
            wide,
        };
        self.row = None;
        self.begin();
    }

    /// Whether clicks in the world make points.
    pub(crate) fn is_drawing(&self) -> bool {
        self.drawing.is_some()
    }

    /// Whether Enter is this tool's: it finishes a line, and must not open
    /// the chat as well, whichever of the two hears of it first.
    pub(crate) fn takes_enter(&self) -> bool {
        self.is_drawing() || self.took_enter
    }

    /// Whether Esc has something to put away here.
    pub(crate) fn is_up(&self) -> bool {
        self.drawing.is_some() || self.path.is_some()
    }

    /// Put away the line being drawn, or let go of the path.
    pub(crate) fn put_away(&mut self) {
        self.drawing = None;
        self.path = None;
        self.grab = None;
    }

    /// Take hold of the painted path `index`.
    pub(super) fn take_path(&mut self, index: Option<usize>) {
        self.path = index;
        self.grab = None;
    }
}

/// Where the ray of the pointer meets the ground.
#[derive(bevy::ecs::system::SystemParam)]
pub(super) struct Pointer<'w, 's> {
    windows: Query<'w, 's, &'static Window, With<PrimaryWindow>>,
    cameras:
        Query<'w, 's, (&'static Camera, &'static GlobalTransform), crate::camera::IsWorldCamera>,
    surfaces: Surfaces<'w, 's>,
}

impl Pointer<'_, '_> {
    fn screen(&self) -> Option<Vec2> {
        self.windows.single().ok()?.cursor_position()
    }

    fn ground(&self) -> Option<Vec2> {
        let (camera, eye) = self.cameras.single().ok()?;
        let ray = camera.viewport_to_world(eye, self.screen()?).ok()?;
        self.surfaces.ground(ray).map(|at| at.xz())
    }
}

/// The things `line` lays, stood in the world: its points are the world's.
fn stands(line: &LaidLine, ground: Option<&crate::terrain::FinishedHeightMap>) -> Vec<Transform> {
    line.copies()
        .iter()
        .map(|copy| {
            let [x, y, z] = copy.position();
            let under = ground.map_or(0.0, |ground| ground.world_height_at(x, z));
            Transform {
                translation: Vec3::new(x, under + y, z),
                rotation: copy.rotation(),
                scale: Vec3::splat(copy.scale()),
            }
        })
        .collect()
}

fn line_through(points: &[Vec2], every: f32, style: LineStyle) -> LaidLine {
    LaidLine {
        points: points.iter().map(|p| Fp2(p.to_array())).collect(),
        every: Fp(every),
        style,
    }
}

/// Clicks into points, and a finished line into the record.
#[allow(clippy::too_many_arguments)]
pub(super) fn lay_clicks(
    mut contexts: EguiContexts,
    mouse: Res<ButtonInput<MouseButton>>,
    keyboard: Res<ButtonInput<KeyCode>>,
    pointer: Pointer,
    mut laying: ResMut<Laying>,
    record: Option<ResMut<LiveRoomRecord>>,
    mut room: ResMut<RoomEditorState>,
    session: Option<Res<bevy_symbios_multiuser::auth::AtprotoSession>>,
    room_did: Option<Res<crate::state::CurrentRoomDid>>,
    heightmap: Option<Res<crate::terrain::FinishedHeightMap>>,
    mut undo_labels: ResMut<crate::ui::undo::PendingUndoLabels>,
    mut toasts: ResMut<crate::notify::Toasts>,
    time: Res<Time>,
) {
    let laying = laying.bypass_change_detection();
    laying.took_enter = false;
    // A path taken hold of is let go when something else is.
    if laying.path.is_some() && room.has_selection() {
        laying.path = None;
        laying.grab = None;
    }
    if laying.grab.is_none() {
        laying.plan = Plan::default();
    }
    if laying.drawing.is_none() {
        return;
    }
    let owns = crate::ui::toolbar::owns_current_room(session.as_deref(), room_did.as_deref());
    let (true, Some(mut record), Some(session), Ok(ctx)) =
        (owns, record, session.as_deref(), contexts.ctx_mut())
    else {
        laying.put_away();
        return;
    };
    let now = time.elapsed_secs_f64();
    let over_window = crate::editor_gizmo::hold::pointer_on_interface(ctx);
    let typing = ctx.egui_wants_keyboard_input();
    let screen = pointer.screen();
    let Some(drawing) = laying.drawing.as_mut() else {
        return;
    };
    drawing.at = (!over_window).then(|| pointer.ground()).flatten();
    if mouse.just_pressed(MouseButton::Left) {
        drawing.pressed = screen.filter(|_| !over_window);
    }
    if mouse.just_released(MouseButton::Left)
        && let Some((from, to)) = drawing.pressed.take().zip(screen)
        && from.distance(to) <= CLICK_SLOP_PX
        && !over_window
    {
        let again = drawing.last.is_some_and(|(at, was)| {
            now - at <= DOUBLE_CLICK_S && was.distance(to) <= CLICK_SLOP_PX
        });
        if again {
            drawing.done = true;
        } else if let Some(at) = drawing.at {
            if drawing.points.len() < line::MAX_LINE_POINTS {
                drawing.points.push(at);
                drawing.last = Some((now, to));
            }
        } else {
            toasts.info("Click on the ground", now);
        }
    }
    if !typing {
        if keyboard.just_pressed(KeyCode::Enter) || keyboard.just_pressed(KeyCode::NumpadEnter) {
            drawing.done = true;
            laying.took_enter = true;
        }
        if keyboard.just_pressed(KeyCode::Backspace) {
            drawing.points.pop();
            drawing.last = None;
        }
    }
    let done = std::mem::take(&mut drawing.done);
    let points = drawing.points.clone();
    let next = drawing
        .at
        .filter(|_| drawing.last.is_none_or(|(at, _)| now - at > DOUBLE_CLICK_S));

    // The row of what is chosen, built when it is chosen.
    if laying.what == What::Path {
        laying.row = None;
    } else if laying
        .row
        .as_ref()
        .is_none_or(|(what, _)| *what != laying.what)
    {
        let row = match &laying.what {
            What::Path => None,
            What::Piece(n) => PIECES
                .get(*n)
                .and_then(|piece| Row::of(piece, &session.did)),
            What::Thing { name, wide } => record
                .0
                .generators
                .contains_key(name)
                .then(|| Row::of_item(name, None, *wide)),
        };
        match row {
            Some(row) => laying.row = Some((laying.what.clone(), row)),
            None => {
                laying.what = What::Path;
                laying.row = None;
            }
        }
    }

    if done {
        if points.len() < 2 {
            toasts.info("Click at least two points first", now);
            return;
        }
        let written = &mut record.bypass_change_detection().0;
        let laid = match &laying.row {
            Some((_, row)) => rows::add_row(written, row, &points)
                .map(|index| (Some(index), None, hold::item_name(&row.name))),
            None => rows::add_path(written, &points)
                .map(|index| (None, Some(index), String::from("a path"))),
        };
        match laid {
            Ok((row, path, name)) => {
                undo_labels.set_room(format!("laying of {name}"));
                crate::ui::room::settle_edit(written);
                record.set_changed();
                laying.drawing = None;
                match row {
                    Some(index) => room.take_whole(index),
                    None => {
                        room.clear_selection();
                        laying.path = path;
                    }
                }
            }
            // The points stay: a line too long for the world can be
            // shortened.
            Err(why) => toasts.warn(why, now),
        }
        return;
    }

    let through: Vec<Vec2> = points.into_iter().chain(next).collect();
    let ground = heightmap.as_deref();
    laying.plan = match &laying.row {
        None => Plan {
            width: Some(rows::paths(&record.0).map_or(2.5, |paths| paths.width.0)),
            line: through,
            ..default()
        },
        Some((_, row)) => {
            let line = line_through(&through, row.every, row.style);
            let item = row
                .item
                .as_ref()
                .or_else(|| record.0.generators.get(&row.name));
            Plan {
                item: item_for(&laying.plan, laying.drawn.as_deref(), &row.name, item),
                // One alone shows what is chosen before the line has a
                // length.
                stands: if through.len() == 1 {
                    let at = through[0];
                    let under = ground.map_or(0.0, |ground| ground.world_height_at(at.x, at.y));
                    vec![Transform::from_xyz(at.x, under, at.y)]
                } else {
                    stands(&line, ground)
                },
                line: through,
                ..default()
            }
        }
    };
}

/// The item a plan shows, cloned only when it is not drawn already.
fn item_for(
    before: &Plan,
    drawn: Option<&str>,
    name: &str,
    item: Option<&Generator>,
) -> Option<(String, std::sync::Arc<Generator>)> {
    match &before.item {
        Some((held, item)) if held == name && drawn == Some(name) => {
            Some((held.clone(), item.clone()))
        }
        _ => item.map(|item| (name.to_string(), std::sync::Arc::new(item.clone()))),
    }
}

/// The painted path as it would lie.
#[derive(Component)]
pub(super) struct Ribbon(Vec<Vec2>);

/// Draw the plan: its things see-through, its path as paint.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(super) fn show_plan(
    mut commands: Commands,
    mut laying: ResMut<Laying>,
    mut gizmos: Gizmos,
    heightmap: Option<Res<crate::terrain::FinishedHeightMap>>,
    mut stood: Query<(&mut Transform, &mut Visibility), (With<Ghost>, Without<PlacementMarker>)>,
    mut anchors: Query<(&PlacementMarker, &mut Visibility), Without<Ghost>>,
    ribbons: Query<(Entity, &Ribbon)>,
    (mut meshes, mut materials, mut images): (
        ResMut<Assets<Mesh>>,
        ResMut<Assets<StandardMaterial>>,
        ResMut<Assets<Image>>,
    ),
    mut deps: crate::player::visuals::AvatarSpawnDeps,
) {
    let laying = laying.bypass_change_detection();
    let Laying {
        plan,
        ghosts,
        drawn,
        hidden,
        ..
    } = laying;
    // The thing whose line is being changed is seen where it will be.
    if *hidden != plan.hides {
        for (marker, mut seen) in &mut anchors {
            if Some(marker.0) == *hidden {
                *seen = Visibility::Inherited;
            }
            if Some(marker.0) == plan.hides {
                *seen = Visibility::Hidden;
            }
        }
        *hidden = plan.hides;
    }
    let name = plan.item.as_ref().map(|(name, _)| name);
    if drawn.as_ref() != name {
        for ghost in ghosts.drain(..) {
            commands.entity(ghost).try_despawn();
        }
        *drawn = name.cloned();
    }
    if let Some((_, item)) = &plan.item {
        for _ in 0..GHOSTS_PER_FRAME {
            if ghosts.len() >= plan.stands.len().min(MAX_GHOSTS) {
                break;
            }
            let ghost = commands
                .spawn((Ghost, plan.stands[ghosts.len()], Visibility::Inherited))
                .id();
            draw_ghost(
                &mut commands,
                ghost,
                item,
                &mut meshes,
                &mut materials,
                &mut images,
                &mut deps,
            );
            ghosts.push(ghost);
        }
    }
    for (n, ghost) in ghosts.iter().enumerate() {
        let Ok((mut at, mut seen)) = stood.get_mut(*ghost) else {
            continue;
        };
        match plan.stands.get(n) {
            Some(stands) => {
                at.set_if_neq(*stands);
                seen.set_if_neq(Visibility::Inherited);
            }
            None => {
                seen.set_if_neq(Visibility::Hidden);
            }
        }
    }

    let ground = heightmap.as_deref();
    let drape = |at: Vec2, lift: f32| {
        Vec3::new(
            at.x,
            ground.map_or(0.0, |ground| ground.world_height_at(at.x, at.y)) + lift,
            at.y,
        )
    };
    if plan.width.is_none() && plan.line.len() > 1 {
        for run in plan.line.windows(2) {
            let steps = (run[0].distance(run[1]).ceil() as usize).clamp(1, 400);
            gizmos.linestrip(
                (0..=steps).map(|n| drape(run[0].lerp(run[1], n as f32 / steps as f32), 0.08)),
                Color::srgba(1.0, 0.85, 0.3, 0.9),
            );
        }
    }
    let wanted = plan.width.filter(|_| plan.line.len() > 1);
    for (entity, ribbon) in &ribbons {
        if wanted.is_none() || ribbon.0 != plan.line {
            commands.entity(entity).try_despawn();
        }
    }
    if let Some(width) = wanted
        && !ribbons.iter().any(|(_, ribbon)| ribbon.0 == plan.line)
    {
        commands.spawn((
            Ribbon(plan.line.clone()),
            Mesh3d(meshes.add(ribbon(&plan.line, width, &drape))),
            MeshMaterial3d(materials.add(StandardMaterial {
                base_color: Color::srgba(0.62, 0.47, 0.3, 0.75),
                alpha_mode: AlphaMode::Blend,
                perceptual_roughness: 1.0,
                double_sided: true,
                cull_mode: None,
                depth_bias: 200.0,
                ..default()
            })),
            Transform::default(),
            bevy::light::NotShadowCaster,
        ));
    }
}

/// A strip `width` metres wide along `line`, lying on the ground.
fn ribbon(line: &[Vec2], width: f32, drape: &dyn Fn(Vec2, f32) -> Vec3) -> Mesh {
    const ACROSS: usize = 4;
    let mut positions: Vec<[f32; 3]> = Vec::new();
    let mut normals: Vec<[f32; 3]> = Vec::new();
    let mut indices: Vec<u32> = Vec::new();
    for run in line.windows(2) {
        let way = (run[1] - run[0]).normalize_or_zero();
        let side = way.perp() * width / 2.0;
        // Each stretch runs a little past its corner, so none shows a notch.
        let (from, to) = (run[0] - way * width * 0.25, run[1] + way * width * 0.25);
        let steps = ((from.distance(to) / 0.75).ceil() as usize).clamp(1, 600);
        let first = positions.len() as u32;
        for n in 0..=steps {
            let at = from.lerp(to, n as f32 / steps as f32);
            for k in 0..=ACROSS {
                let out = k as f32 / ACROSS as f32 * 2.0 - 1.0;
                positions.push(drape(at + side * out, 0.06).to_array());
                normals.push([0.0, 1.0, 0.0]);
            }
        }
        let row = ACROSS as u32 + 1;
        for n in 0..steps as u32 {
            for k in 0..ACROSS as u32 {
                let a = first + n * row + k;
                indices.extend([a, a + 1, a + row, a + 1, a + row + 1, a + row]);
            }
        }
    }
    Mesh::new(
        bevy::mesh::PrimitiveTopology::TriangleList,
        bevy::asset::RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_indices(bevy::mesh::Indices::U32(indices))
}

/// What was asked of a held line.
enum Ask {
    Points(Vec<Vec2>, &'static str),
    RemovePath,
    /// Paint the world's paths with another of its ground's four layers.
    Paint(u8),
    LetGo,
}

/// The panel of a line being drawn, and the dots of one that is held.
#[allow(clippy::too_many_arguments)]
pub(super) fn lay_ui(
    mut contexts: EguiContexts,
    mut laying: ResMut<Laying>,
    record: Option<ResMut<LiveRoomRecord>>,
    room: Res<RoomEditorState>,
    panels: Res<crate::ui::toolbar::UiPanels>,
    carrying: Res<crate::ui::inventory::PendingGeneratorDrop>,
    pointer: Pointer,
    gizmo: Query<&transform_gizmo_bevy::GizmoTarget>,
    (session, room_did): (
        Option<Res<bevy_symbios_multiuser::auth::AtprotoSession>>,
        Option<Res<crate::state::CurrentRoomDid>>,
    ),
    heightmap: Option<Res<crate::terrain::FinishedHeightMap>>,
    free: Res<crate::ui::layout::PanelFreeRect>,
    mut undo_labels: ResMut<crate::ui::undo::PendingUndoLabels>,
    mut toasts: ResMut<crate::notify::Toasts>,
    time: Res<Time>,
) {
    let laying = laying.bypass_change_detection();
    let (Some(mut record), Ok(ctx)) = (record, contexts.ctx_mut()) else {
        return;
    };
    let screen = free.0.unwrap_or_else(|| ctx.content_rect()).shrink(8.0);
    if laying.drawing.is_some() {
        panel(ctx, screen, laying);
        let Some(drawing) = &laying.drawing else {
            return;
        };
        let painter = ctx.layer_painter(egui::LayerId::background());
        for point in &drawing.points {
            if let Some(at) = seen(ctx, &pointer, heightmap.as_deref(), *point) {
                painter.circle(
                    at,
                    6.0,
                    egui::Color32::from_rgb(255, 214, 90),
                    egui::Stroke::new(2.0, egui::Color32::from_black_alpha(180)),
                );
            }
        }
        return;
    }

    let owns = crate::ui::toolbar::owns_current_room(session.as_deref(), room_did.as_deref());
    let row = room.selected_placement.filter(|_| {
        room.holds_whole()
            && room.extra_placements.is_empty()
            && room.picked_copy().is_none()
            && hold::may_hold(panels.world_editor, owns, &room)
    });
    let line = match (laying.path, row) {
        (Some(path), _) if owns => {
            rows::path_points(&record.0, path).map(|points| (points, true, path))
        }
        (_, Some(row)) => rows::row_points(&record.0, row).map(|points| (points, false, row)),
        _ => None,
    };
    let Some((points, is_path, index)) = line else {
        laying.path = None;
        laying.grab = None;
        return;
    };
    if carrying.generator_name.is_some()
        || crate::ui::confirm::modal_is_open(ctx)
        || gizmo.iter().any(|target| target.is_active())
    {
        return;
    }
    let ground = heightmap.as_deref();
    let mut ask = dots(ctx, laying, &points, &pointer, ground);
    if is_path {
        let layer = rows::paths(&record.0).map_or(1, |paths| paths.layer);
        ask = path_bar(ctx, screen, &points, layer, &pointer, ground).or(ask);
    }
    // What the dot in hand would make of it.
    if let Some(grab) = &laying.grab {
        laying.plan = if is_path {
            Plan {
                width: Some(rows::paths(&record.0).map_or(2.5, |paths| paths.width.0)),
                line: grab.points.clone(),
                ..default()
            }
        } else {
            plan_of_row(
                &record.0,
                index,
                grab,
                &laying.plan,
                laying.drawn.as_deref(),
                ground,
            )
        };
    }
    let Some(ask) = ask else {
        return;
    };
    let written = &mut record.bypass_change_detection().0;
    let name = if is_path {
        String::from("a path")
    } else {
        hold::name_of(written, index)
    };
    let done = match ask {
        Ask::LetGo => {
            laying.put_away();
            return;
        }
        Ask::RemovePath => rows::remove_path(written, index).map(|()| {
            laying.path = None;
            toasts.info(
                "Removed the path - Ctrl+Z brings it back",
                time.elapsed_secs_f64(),
            );
            format!("removal of {name}")
        }),
        Ask::Paint(layer) => {
            rows::paint_paths(written, layer).map(|()| String::from("look of the paths"))
        }
        Ask::Points(points, verb) => if is_path {
            rows::set_path(written, index, &points)
        } else {
            rows::set_row(written, index, Some(&points), None)
        }
        .map(|()| format!("{verb} {name}")),
    };
    match done {
        Ok(label) => {
            undo_labels.set_room(label);
            crate::ui::room::settle_edit(written);
            record.set_changed();
        }
        Err(why) => toasts.warn(why, time.elapsed_secs_f64()),
    }
}

/// The row `index` as it would stand with the dot where it is.
fn plan_of_row(
    record: &RoomRecord,
    index: usize,
    grab: &Grab,
    before: &Plan,
    drawn: Option<&str>,
    ground: Option<&crate::terrain::FinishedHeightMap>,
) -> Plan {
    let Some(Placement::Instances {
        generator_ref,
        line: Some(line),
        ..
    }) = record.placements.get(index)
    else {
        return Plan::default();
    };
    Plan {
        item: item_for(
            before,
            drawn,
            generator_ref,
            record.generators.get(generator_ref),
        ),
        stands: stands(
            &line_through(&grab.points, line.every.0, line.style),
            ground,
        ),
        line: grab.points.clone(),
        width: None,
        hides: Some(index),
    }
}

/// Where the ground at `point` is on the screen, if it is before the camera
/// and not too far off.
fn seen(
    ctx: &egui::Context,
    pointer: &Pointer,
    ground: Option<&crate::terrain::FinishedHeightMap>,
    point: Vec2,
) -> Option<egui::Pos2> {
    let (camera, eye) = pointer.cameras.single().ok()?;
    let height = ground.map_or(0.0, |ground| ground.world_height_at(point.x, point.y));
    let at = Vec3::new(point.x, height + 0.15, point.y);
    if eye.translation().distance(at) > DOTS_SEEN_M {
        return None;
    }
    let at = camera.world_to_viewport(eye, at).ok()?;
    Some(crate::ui::theme::window_to_egui(ctx, at)).filter(|at| ctx.content_rect().contains(*at))
}

/// The dots of a held line: one on each point, to be dragged, and a small
/// one between each two, which adds a point there. A double click on a dot
/// takes it out.
fn dots(
    ctx: &egui::Context,
    laying: &mut Laying,
    points: &[Vec2],
    pointer: &Pointer,
    ground: Option<&crate::terrain::FinishedHeightMap>,
) -> Option<Ask> {
    let mut ask = None;
    let shown = laying
        .grab
        .as_ref()
        .map_or_else(|| points.to_vec(), |grab| grab.points.clone());
    let which = laying.grab.as_ref().map(|grab| grab.which);
    // The dot in hand keeps its place among the rest, so the drag stays its
    // own while the line it is on changes under it.
    let mut spots: Vec<(usize, bool, Vec2)> = Vec::new();
    for (i, point) in shown.iter().enumerate() {
        spots.push((i, false, *point));
        if which.is_none()
            && let Some(next) = shown.get(i + 1)
            && shown.len() < line::MAX_LINE_POINTS
        {
            spots.push((i + 1, true, (*point + *next) / 2.0));
        }
    }
    for (i, between, point) in spots {
        let Some(at) = seen(ctx, pointer, ground, point) else {
            continue;
        };
        let radius = if between { 6.0 } else { 9.0 };
        // Held, a dot between is a point: the same dot under the hand.
        let id = egui::Id::new("line_dot")
            .with(i)
            .with(between && which.is_none());
        let id = match (&laying.grab, which) {
            (Some(_), Some(held)) if held == i => laying_id(ctx).unwrap_or(id),
            _ => id,
        };
        let response = egui::Area::new(id)
            .order(super::bar::OVER_THE_WORLD)
            .fixed_pos(at - egui::Vec2::splat(radius + 3.0))
            .constrain(false)
            .show(ctx, |ui| {
                let (rect, response) = ui.allocate_exact_size(
                    egui::Vec2::splat((radius + 3.0) * 2.0),
                    egui::Sense::click_and_drag(),
                );
                let hot = response.hovered() || response.dragged();
                let fill = if between {
                    egui::Color32::from_rgba_unmultiplied(
                        255,
                        255,
                        255,
                        if hot { 255 } else { 170 },
                    )
                } else if hot {
                    egui::Color32::from_rgb(255, 240, 180)
                } else {
                    egui::Color32::from_rgb(255, 214, 90)
                };
                ui.painter().circle(
                    rect.center(),
                    if hot { radius + 1.5 } else { radius },
                    fill,
                    egui::Stroke::new(2.0, egui::Color32::from_black_alpha(190)),
                );
                response
            })
            .inner;
        if response.drag_started() {
            let mut held = points.to_vec();
            if between {
                held.insert(i, point);
            }
            keep_laying_id(ctx, id);
            laying.grab = Some(Grab {
                points: held,
                which: i,
            });
        }
        if response.dragged()
            && let Some(grab) = laying.grab.as_mut()
            && let Some(to) = pointer.ground()
            && let Some(point) = grab.points.get_mut(grab.which)
        {
            *point = to;
        }
        if response.drag_stopped()
            && let Some(grab) = laying.grab.take()
        {
            let verb = if grab.points.len() > points.len() {
                "new point in"
            } else {
                "move of a point of"
            };
            ask = Some(Ask::Points(grab.points, verb));
        } else if between && response.clicked() {
            let mut more = points.to_vec();
            more.insert(i, point);
            ask = Some(Ask::Points(more, "new point in"));
        } else if !between && response.double_clicked() && points.len() > 2 {
            let mut fewer = points.to_vec();
            fewer.remove(i);
            ask = Some(Ask::Points(fewer, "removal of a point of"));
        }
        response.on_hover_text(if between {
            "Drag to bend the line here"
        } else if points.len() > 2 {
            "Drag to move this point. Double click takes it out."
        } else {
            "Drag to move this point"
        });
    }
    // A hand let go of outside the window, or a dot gone behind the camera.
    if laying.grab.is_some() && !ctx.input(|input| input.pointer.any_down()) && ask.is_none() {
        laying.grab = None;
    }
    ask
}

/// The id of the dot a drag began on, kept while it is in hand.
fn laying_id(ctx: &egui::Context) -> Option<egui::Id> {
    ctx.data(|data| data.get_temp(egui::Id::new("line_dot_in_hand")))
}

fn keep_laying_id(ctx: &egui::Context, id: egui::Id) {
    ctx.data_mut(|data| data.insert_temp(egui::Id::new("line_dot_in_hand"), id));
}

/// The ground's four layers as a person would call them, in their order.
const PAINTS: [&str; 4] = ["Grass", "Earth", "Stone", "Snow"];

/// The small bar of a painted path: it has no placement, so the bar beside
/// a placed thing does not know it.
fn path_bar(
    ctx: &egui::Context,
    screen: egui::Rect,
    points: &[Vec2],
    layer: u8,
    pointer: &Pointer,
    ground: Option<&crate::terrain::FinishedHeightMap>,
) -> Option<Ask> {
    // Over the highest dot on the screen.
    let foot = points
        .iter()
        .filter_map(|point| seen(ctx, pointer, ground, *point))
        .min_by(|a, b| a.y.total_cmp(&b.y))?;
    let id = egui::Id::new("held_path_bar");
    let size = ctx
        .memory(|memory| memory.area_rect(id))
        .map_or(egui::vec2(260.0, 60.0), |rect| rect.size());
    let mut ask = None;
    let long: Vec<[f32; 2]> = points.iter().map(|p| p.to_array()).collect();
    egui::Area::new(id)
        .order(super::bar::OVER_THE_WORLD)
        .fixed_pos(super::bar::keep_in(
            screen,
            foot - egui::vec2(0.0, 24.0),
            size,
        ))
        .constrain(false)
        .show(ctx, |ui| {
            egui::Frame::popup(ui.style()).show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.strong("Path");
                    ui.weak(format!(
                        "{:.0} m. Drag a dot to move it.",
                        line::length(&long)
                    ));
                });
                ui.horizontal(|ui| {
                    // One paint for all the paths: the record has one, and
                    // earth on an earthen ground is a path nobody sees.
                    let mut now = layer.min(3);
                    egui::ComboBox::from_id_salt("path_paint")
                        .width(70.0)
                        .selected_text(PAINTS[usize::from(now)])
                        .show_ui(ui, |ui| {
                            for (k, name) in (0u8..).zip(PAINTS) {
                                ui.selectable_value(&mut now, k, name);
                            }
                        })
                        .response
                        .on_hover_text(
                            "What it is made of, out of this world's own ground. \
                             All its paths look alike.",
                        );
                    if now != layer.min(3) {
                        ask = Some(Ask::Paint(now));
                    }
                    ui.separator();
                    if ui
                        .button("Remove")
                        .on_hover_text("Take it off the ground. Ctrl+Z brings it back.")
                        .clicked()
                    {
                        ask = Some(Ask::RemovePath);
                    }
                    if ui.button("Done").clicked() {
                        ask = Some(Ask::LetGo);
                    }
                });
                // The four are this world's own ground, and the one a path
                // is made of may be the one it crosses.
                ui.weak("Hard to see here? Pick another look.");
            });
        });
    ask
}

/// The panel of a line being drawn: what it lays, how far apart, and what
/// to do next.
fn panel(ctx: &egui::Context, screen: egui::Rect, laying: &mut Laying) {
    let id = egui::Id::new("laying_panel");
    let size = ctx
        .memory(|memory| memory.area_rect(id))
        .map_or(egui::vec2(420.0, 110.0), |rect| rect.size());
    let at = egui::pos2(
        (screen.center().x - size.x / 2.0).max(screen.left()),
        (screen.bottom() - size.y - 12.0).max(screen.top()),
    );
    let before = laying.what.clone();
    let mut what = before.clone();
    let mut cancel = false;
    egui::Area::new(id)
        .order(super::bar::OVER_THE_WORLD)
        .fixed_pos(at)
        .constrain(false)
        .show(ctx, |ui| {
            egui::Frame::popup(ui.style()).show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.strong("Lay along a line:");
                    ui.selectable_value(&mut what, What::Path, "Path");
                    for group in Group::ALL {
                        let on = matches!(&what, What::Piece(n) if PIECES[*n].group == group);
                        if ui.selectable_label(on, group.word()).clicked() && !on {
                            what = What::Piece(rows::first_of(group));
                        }
                    }
                    if let What::Thing { name, .. } = &before {
                        let on = matches!(what, What::Thing { .. });
                        if ui.selectable_label(on, hold::item_name(name)).clicked() {
                            what = before.clone();
                        }
                    }
                });
                ui.horizontal(|ui| {
                    if let What::Piece(n) = &mut what {
                        let group = PIECES[*n].group;
                        egui::ComboBox::from_id_salt("laying_piece")
                            .selected_text(PIECES[*n].name)
                            .show_ui(ui, |ui| {
                                for (k, piece) in PIECES.iter().enumerate() {
                                    if piece.group == group {
                                        ui.selectable_value(n, k, piece.name);
                                    }
                                }
                            });
                    }
                    if let Some((_, row)) = laying.row.as_mut().filter(|(of, _)| *of == what)
                        && row.style != LineStyle::Joined
                    {
                        ui.label("one every");
                        ui.add(
                            crate::ui::num::drag(&mut row.every)
                                .range(line::LINE_EVERY)
                                .speed(0.1)
                                .max_decimals(1)
                                .suffix(" m"),
                        )
                        .on_hover_text("Drag this, or click and type a number");
                    }
                    if what == What::Path {
                        ui.weak("painted on the ground, where no grass grows");
                    }
                });
                let Some(drawing) = laying.drawing.as_mut() else {
                    return;
                };
                ui.label(match drawing.points.len() {
                    0 => "Click on the ground where it begins.",
                    1 => "Click where it goes next.",
                    _ => "Go on clicking. A double click or Enter finishes it.",
                });
                ui.horizontal(|ui| {
                    if ui
                        .add_enabled(drawing.points.len() > 1, egui::Button::new("Done"))
                        .on_disabled_hover_text("A line needs two points")
                        .clicked()
                    {
                        drawing.done = true;
                    }
                    if ui
                        .add_enabled(
                            !drawing.points.is_empty(),
                            egui::Button::new("Take back a point"),
                        )
                        .on_hover_text("Backspace does the same")
                        .on_disabled_hover_text("There is no point to take back yet")
                        .clicked()
                    {
                        drawing.points.pop();
                        drawing.last = None;
                    }
                    cancel = ui
                        .button("Cancel")
                        .on_hover_text("Esc does the same. Nothing is laid.")
                        .clicked();
                });
            });
        });
    if cancel {
        laying.put_away();
    }
    laying.what = what;
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Esc has one thing to put away at a time, and nothing afterwards.
    #[test]
    fn putting_it_away_leaves_nothing_up() {
        let mut laying = Laying::default();
        assert!(!laying.is_up());
        laying.begin_with("bench", 1.8);
        assert!(laying.is_drawing() && laying.is_up());
        laying.put_away();
        assert!(!laying.is_up());
        laying.take_path(Some(3));
        assert!(laying.is_up() && !laying.is_drawing());
        laying.begin();
        assert_eq!(laying.path, None, "a new line lets go of the path");
    }

    /// The Enter that finishes a line is the line's still when the shortcuts
    /// ask after it: the drawing is over by then, and the chat stays shut.
    #[test]
    fn the_enter_that_ends_a_line_is_the_line_s() {
        let mut laying = Laying::default();
        assert!(!laying.takes_enter());
        laying.begin();
        assert!(laying.takes_enter());
        laying.drawing = None;
        laying.took_enter = true;
        assert!(laying.takes_enter());
    }

    /// The ribbon lies flat on what it is draped over, as wide as asked.
    #[test]
    fn the_ribbon_is_as_wide_as_the_path() {
        let drape = |at: Vec2, lift: f32| Vec3::new(at.x, 3.0 + lift, at.y);
        let mesh = ribbon(&[Vec2::ZERO, Vec2::new(10.0, 0.0)], 2.5, &drape);
        let at = mesh
            .attribute(Mesh::ATTRIBUTE_POSITION)
            .and_then(|a| a.as_float3())
            .expect("positions");
        let wide = at.iter().map(|p| p[2]).fold(f32::MIN, f32::max);
        assert!((wide - 1.25).abs() < 1e-4);
        assert!(at.iter().all(|p| (p[1] - 3.06).abs() < 1e-4));
    }
}
