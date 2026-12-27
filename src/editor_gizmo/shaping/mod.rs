//! Shaping the ground by hand: a hill, a level place, a river, a ramp or a
//! bay, laid over the land the world was generated with, and a tunnel dug
//! through it.
//!
//! [`LandTool`] is the tool's state, and it is part of the line tool's
//! ([`super::lay::Laying`]): one of the two is up at a time, and whatever
//! waits for a line to be finished waits for a hill too. [`land_ui`] is all
//! of it that is touched - the panel, the clicks that lay a shape, the dots
//! and the slider that change one - and [`show_net`] draws the land as it
//! would be, as a net over the scene. [`section`] is its place in the World
//! Editor.
//!
//! The ground is built when the hand lets go: until then nothing is written,
//! so a whole pull is one step to undo. The net is a [`Sketch`], coarse and
//! without the rain, and it stays up until the ground it promised is there.

pub mod shapes;

use bevy::prelude::*;
use bevy_egui::{EguiContexts, egui};

use crate::pds::{
    Fp, LandShape, LandShapeKind, RoomRecord, ShapedPiece, SovereignTerrainConfig, TunnelEnd,
    TunnelMade, find_terrain_config, limits,
};
use crate::state::LiveRoomRecord;
use crate::terrain::tunnels::{self, Sketched, Why};
use crate::terrain::{GroundArea, Sketch};
use crate::ui::room::RoomEditorState;

use super::context_menu::MenuChoice;
use super::on_ground::{self, Clicks, Dot, Grab, Pointer};

/// The kinds with a button, in its order, and what each is for. A crater is
/// a hollow nobody asks for by name; an agent can lay one.
const KINDS: [(LandShapeKind, &str, &str); 6] = [
    (
        LandShapeKind::Hill,
        "Hill",
        "A hill, or a ridge if you click more than once. Pull its top down and it is a hollow.",
    ),
    (
        LandShapeKind::Level,
        "Level place",
        "Flat ground to build on.",
    ),
    (
        LandShapeKind::River,
        "River",
        "A river bed from where you click first to where you click last. It always runs downhill.",
    ),
    (
        LandShapeKind::Ramp,
        "Ramp",
        "An even way up or down from one place to another, to walk or drive.",
    ),
    (
        LandShapeKind::Bay,
        "Bay",
        "Lets the water in: the land sinks below it here.",
    ),
    (
        LandShapeKind::Tunnel,
        "Tunnel",
        "A way through a hill, or a cave inside it, to walk and drive in.",
    ),
];

/// What a tunnel can be made of, and what each is called.
const MADE: [(TunnelMade, &str, &str); 5] = [
    (
        TunnelMade::Rock,
        "Rock",
        "Hewn into the hill and left as it is",
    ),
    (
        TunnelMade::Stone,
        "Stone arch",
        "A stone arch at every mouth",
    ),
    (
        TunnelMade::Timber,
        "Timber",
        "Wooden props all the way, as in a mine",
    ),
    (
        TunnelMade::Concrete,
        "Concrete",
        "Smooth concrete, as on a road",
    ),
    (TunnelMade::Metal, "Steel", "A steel pipe with ribs"),
];

/// The longest the net waits for its ground (s): one that failed to come
/// leaves no net behind.
const NET_WAITS_S: f64 = 20.0;

/// How far over its point the dot hangs that lifts a shape (points).
const LIFT_PX: f32 = 46.0;

/// A handle of a held shape in somebody's hand.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Pull {
    /// Its height: where the pointer took it, on the pole through the shape
    /// or, for an eye right above, on the screen; and how high it was.
    Lift { from: f32, was: f32, above: bool },
    /// How wide its middle is.
    Width,
    /// How far its sides run.
    Sides,
}

/// The land as it would be.
#[derive(Default)]
struct Net {
    /// What it is drawn for: the shape, and which of the record's it stands
    /// in for.
    of: Option<(Option<usize>, ShapedPiece)>,
    sketch: Option<Sketch>,
    lines: Vec<Vec<(Vec3, Color)>>,
    /// A tunnel's way through the hill, or why it has none.
    tunnel: Option<Result<Sketched, Why>>,
}

/// The tool: see the [module docs](self).
#[derive(Default)]
pub(crate) struct LandTool {
    drawing: Option<(LandShapeKind, Clicks)>,
    /// The shape that has its dots out, by its place in the record's list.
    held: Option<usize>,
    /// It, or the one being drawn, as the hand has it.
    hand: Option<ShapedPiece>,
    grab: Option<Grab>,
    pull: Option<Pull>,
    /// The ground `hand` was written for has not landed yet: its key, and
    /// since when.
    waits: Option<(Option<String>, f64)>,
    /// What stands there is left where it is.
    leave: bool,
    net: Net,
}

impl LandTool {
    /// Begin a shape of `kind`, its first point at `at` where one is known.
    pub(super) fn begin(&mut self, kind: LandShapeKind, at: Option<Vec2>) {
        self.put_away();
        self.drawing = Some((kind, at.map_or_else(Clicks::default, Clicks::from)));
    }

    /// Take hold of the record's shape `index`.
    pub(super) fn hold(&mut self, index: usize) {
        self.put_away();
        self.held = Some(index);
    }

    pub(super) fn held(&self) -> Option<usize> {
        self.held
    }

    pub(super) fn is_drawing(&self) -> bool {
        self.drawing.is_some()
    }

    pub(super) fn is_up(&self) -> bool {
        self.drawing.is_some() || self.held.is_some()
    }

    /// Put it away. A net that waits for its ground still does.
    pub(super) fn put_away(&mut self) {
        self.drawing = None;
        self.held = None;
        self.grab = None;
        self.pull = None;
        if self.waits.is_none() {
            self.hand = None;
        }
    }
}

/// What a button of the World Editor asks the tool for. Its panels know the
/// terrain's record and no tool, so it is left in egui's own memory.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Wish {
    Begin(LandShapeKind),
    Hold(usize),
    Remove(usize),
}

fn wish_id() -> egui::Id {
    egui::Id::new("land_tool_wish")
}

/// The World Editor's own part of the tool: a button for each kind, and the
/// shapes that lie on this ground.
pub(crate) fn section(ui: &mut egui::Ui, terrain: &SovereignTerrainConfig) {
    let weak = crate::ui::theme::current(ui.ctx()).text_weak;
    let mut wish = None;
    ui.horizontal_wrapped(|ui| {
        for (kind, name, blurb) in KINDS {
            if ui.button(name).on_hover_text(blurb).clicked() {
                wish = Some(Wish::Begin(kind));
            }
        }
    });
    if terrain.shapes.is_empty() {
        ui.label(
            egui::RichText::new(
                "Choose one, then click on the ground. The land around it stays as it is, and \
                 you can change or remove it at any time.",
            )
            .small()
            .color(weak),
        );
    } else {
        egui::ScrollArea::vertical()
            .id_salt("land_shapes")
            .max_height(170.0)
            .show(ui, |ui| {
                egui::Grid::new("land_shapes").striped(true).show(ui, |ui| {
                    for (n, shape) in terrain.shapes.iter().enumerate() {
                        match shape {
                            LandShape::Piece(piece) => {
                                ui.label(format!("{}. {}", n + 1, shapes::name(piece)));
                                ui.weak(shapes::how_high(piece));
                            }
                            LandShape::Newer(_) => {
                                ui.label(format!("{}. Something newer", n + 1))
                                    .on_hover_text(
                                        "It was made with a newer version of this program, which \
                                     shows it. It stays as it is.",
                                    );
                                ui.label("");
                            }
                        }
                        if ui
                            .add_enabled(shape.piece().is_some(), egui::Button::new("Change"))
                            .on_disabled_hover_text("Only a newer version can change it")
                            .clicked()
                        {
                            wish = Some(Wish::Hold(n));
                        }
                        if ui
                            .button("Remove")
                            .on_hover_text("The land is as it was before. Ctrl+Z brings it back.")
                            .clicked()
                        {
                            wish = Some(Wish::Remove(n));
                        }
                        ui.end_row();
                    }
                });
            });
    }
    if let Some(wish) = wish {
        ui.ctx().data_mut(|data| data.insert_temp(wish_id(), wish));
    }
}

/// The tool's lines in the menu of a right click on the ground at `at`.
pub(super) fn menu(ui: &mut egui::Ui, record: Option<&RoomRecord>, at: Vec2) -> Option<MenuChoice> {
    let record = record?;
    let mut chosen = None;
    if let Some(index) = shapes::at(record, at)
        && let Some(piece) = shapes::piece(record, index)
        && ui
            .button(format!(
                "Change this {}…",
                shapes::name(piece).to_lowercase()
            ))
            .on_hover_text("Move it, lift it, make it wider or take it away")
            .clicked()
    {
        chosen = Some(MenuChoice::ChangeShape(index));
    }
    ui.menu_button("Shape the ground here…", |ui| {
        for (kind, name, blurb) in KINDS {
            let wet = kind != LandShapeKind::Bay || crate::terrain::sea(record).is_some();
            if ui
                .add_enabled(wet, egui::Button::new(name))
                .on_hover_text(blurb)
                .on_disabled_hover_text(shapes::NO_WATER)
                .clicked()
            {
                chosen = Some(MenuChoice::Shape(kind));
                ui.close();
            }
        }
    });
    chosen
}

/// What a held or a finished shape is asked to become.
enum Ask {
    Change(ShapedPiece, &'static str),
    Remove(usize),
    LetGo,
}

/// The panel, the clicks and the dots.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(super) fn land_ui(
    mut contexts: EguiContexts,
    mut laying: ResMut<super::lay::Laying>,
    record: Option<ResMut<LiveRoomRecord>>,
    room: Res<RoomEditorState>,
    carrying: Res<crate::ui::inventory::PendingGeneratorDrop>,
    keyboard: Res<ButtonInput<KeyCode>>,
    pointer: Pointer,
    gizmo: Query<&transform_gizmo_bevy::GizmoTarget>,
    (session, room_did): (
        Option<Res<bevy_symbios_multiuser::auth::AtprotoSession>>,
        Option<Res<crate::state::CurrentRoomDid>>,
    ),
    (heightmap, generated, source, water): (
        Option<Res<crate::terrain::FinishedHeightMap>>,
        Option<Res<crate::terrain::GeneratedLand>>,
        Option<Res<crate::terrain::HeightMapSource>>,
        Option<Res<crate::water::WaterSurfaces>>,
    ),
    mut along: ResMut<crate::terrain::TakeAlong>,
    free: Res<crate::ui::layout::PanelFreeRect>,
    mut undo_labels: ResMut<crate::ui::undo::PendingUndoLabels>,
    mut toasts: ResMut<crate::notify::Toasts>,
    time: Res<Time>,
) {
    let laying = laying.bypass_change_detection();
    let Ok(ctx) = contexts.ctx_mut() else {
        return;
    };
    let wish = ctx.data_mut(|data| {
        let wish = data.get_temp::<Wish>(wish_id());
        data.remove::<Wish>(wish_id());
        wish
    });
    if wish.is_none() && !laying.land.is_up() && laying.land.hand.is_none() {
        return;
    }
    let owns = crate::ui::toolbar::owns_current_room(session.as_deref(), room_did.as_deref());
    let (true, Some(mut record)) = (owns, record) else {
        laying.land = LandTool::default();
        return;
    };
    // A Berlin square is built whole again for its hill: what is held stays
    // held over the moment without a ground.
    let Some(ground) = heightmap else {
        return;
    };
    let now = time.elapsed_secs_f64();
    let mut ask = None;
    match wish {
        Some(Wish::Begin(kind)) => laying.turn_to_land().begin(kind, None),
        Some(Wish::Hold(index)) => laying.turn_to_land().hold(index),
        Some(Wish::Remove(index)) => ask = Some(Ask::Remove(index)),
        None => {}
    }
    let tool = &mut laying.land;

    // The ground a net was up for has landed, or never will.
    if let Some((key, since)) = &tool.waits
        && (source.is_none_or(|source| source.0 == *key)
            || now - since > NET_WAITS_S
            || (record.is_changed() && crate::terrain::terrain_source_key(&record.0) != *key))
    {
        tool.waits = None;
        tool.hand = None;
    }
    // Something else was taken hold of.
    if tool.held.is_some() && room.selected_placement.is_some() {
        tool.put_away();
    }

    let screen = free.0.unwrap_or_else(|| ctx.content_rect()).shrink(8.0);
    let busy = carrying.generator_name.is_some()
        || crate::ui::confirm::modal_is_open(ctx)
        || gizmo.iter().any(|target| target.is_active());
    if tool.drawing.is_some() {
        if let Some(missed) = draw(
            ctx, screen, tool, &pointer, &keyboard, &record.0, &ground, now,
        ) {
            toasts.info(missed, now);
        }
        // The Enter that ends a shape must not open the chat as well.
        laying.took_enter = tool
            .drawing
            .as_ref()
            .is_some_and(|(_, clicks)| clicks.entered);
        if let Some((_, clicks)) = &mut tool.drawing
            && std::mem::take(&mut clicks.done)
        {
            let least = tool
                .drawing
                .as_ref()
                .map_or(1, |(kind, _)| kind.least_points());
            let finished = tool.drawing.as_ref().and_then(|(kind, clicks)| {
                (clicks.points.len() >= least)
                    .then(|| ShapedPiece::new(*kind, clicks.points.iter().map(|p| p.to_array())))
            });
            match finished {
                Some(piece) => ask = Some(Ask::Change(piece, "shaping of")),
                None if least > 1 => toasts.info("Click at least two points first", now),
                None => toasts.info("Click on the ground first", now),
            }
        }
    } else if let Some(index) = tool.held
        && !busy
    {
        match shapes::piece(&record.0, index) {
            Some(piece) => {
                let asked = change(ctx, screen, tool, piece, &pointer, &ground);
                ask = asked.or(ask);
            }
            None => tool.put_away(),
        }
    }
    let Some(ask) = ask else {
        // What the net is of: the shape in the hand, over the land without
        // it. One just let go of keeps the net it has. A tunnel held is in the
        // hill, where nobody sees it: its net stays.
        let held = tool
            .held
            .and_then(|index| shapes::piece(&record.0, index))
            .filter(|piece| piece.kind == LandShapeKind::Tunnel);
        match tool.hand.as_ref().or(held) {
            None => tool.net = Net::default(),
            Some(hand) => {
                let drawn = tool.net.of.as_ref();
                if drawn.is_none_or(|(of, piece)| *of != tool.held || piece != hand) {
                    let land = crate::terrain::generated_land(&ground, generated.as_deref());
                    tool.net = if hand.kind == LandShapeKind::Tunnel {
                        let water = water.as_deref();
                        let mut net = tunnel_net(&record.0, &ground.0, water, tool.held, hand);
                        if let Some(why) = ground.tunnels().and_then(|all| all.left_out(hand)) {
                            net.tunnel = Some(Err(why));
                        }
                        net
                    } else {
                        net(&record.0, &land.0, tool.held, hand)
                    };
                }
            }
        }
        return;
    };
    // What cannot be dug is not written, and it is said why.
    if let Ask::Change(piece, _) = &ask
        && piece.kind == LandShapeKind::Tunnel
        && let Err(why) = tunnels::sketch(
            &ground.0,
            piece,
            crate::terrain::sea(&record.0),
            water.as_deref(),
        )
    {
        if tool.drawing.is_none() {
            tool.hand = None;
        }
        toasts.warn(why.words(), now);
        return;
    }
    let before = (!tool.leave).then(|| record.0.clone());
    let written = &mut record.bypass_change_detection().0;
    let called = |piece: &ShapedPiece| {
        let name = shapes::name(piece).to_lowercase();
        format!("a {name}")
    };
    let done = match ask {
        Ask::LetGo => {
            tool.put_away();
            return;
        }
        Ask::Remove(index) => {
            let name = shapes::piece(written, index).map_or("something newer".into(), called);
            shapes::remove(written, index).map(|()| {
                tool.put_away();
                toasts.info(format!("Removed {name} - Ctrl+Z brings it back"), now);
                (format!("removal of {name}"), None)
            })
        }
        Ask::Change(piece, verb) => {
            let label = format!("{verb} {}", called(&piece));
            match tool.held {
                Some(index) => shapes::change(written, index, |held| *held = piece).map(|()| index),
                None => shapes::add(written, piece),
            }
            .map(|index| (label, Some(index)))
        }
    };
    match done {
        Ok((label, index)) => {
            undo_labels.set_room(label);
            crate::ui::room::settle_edit(written);
            if let Some(before) = before {
                along.owe(&ground.0, &before, written);
            }
            if let Some(index) = index {
                // The net stays, as the record has it, until the ground is
                // there.
                tool.drawing = None;
                tool.held = Some(index);
                tool.hand = shapes::piece(written, index).cloned();
                tool.waits = Some((crate::terrain::terrain_source_key(written), now));
            }
            record.set_changed();
        }
        Err(why) => {
            // The points stay: a shape the world cannot have may be another.
            if tool.drawing.is_none() {
                tool.hand = None;
            }
            toasts.warn(why, now);
        }
    }
}

/// A shape being drawn: its panel, its clicks and its points. What to tell
/// whoever clicked past the ground.
#[allow(clippy::too_many_arguments)]
fn draw(
    ctx: &egui::Context,
    screen: egui::Rect,
    tool: &mut LandTool,
    pointer: &Pointer,
    keyboard: &ButtonInput<KeyCode>,
    record: &RoomRecord,
    ground: &crate::terrain::FinishedHeightMap,
    now: f64,
) -> Option<&'static str> {
    let (kind, clicks) = tool.drawing.as_mut()?;
    let missed = clicks.read(ctx, pointer, keyboard, limits::MAX_LAND_SHAPE_POINTS, now);
    let mut cancel = false;
    on_ground::panel_at_foot(ctx, screen, "land_panel", egui::vec2(420.0, 110.0), |ui| {
        ui.horizontal_wrapped(|ui| {
            ui.strong("Shape the ground:");
            for (other, name, blurb) in KINDS {
                let wet = other != LandShapeKind::Bay || crate::terrain::sea(record).is_some();
                if ui
                    .add_enabled(wet, egui::Button::selectable(*kind == other, name))
                    .on_hover_text(blurb)
                    .on_disabled_hover_text(shapes::NO_WATER)
                    .clicked()
                {
                    *kind = other;
                }
            }
        });
        ui.label(match (*kind, clicks.points.len()) {
            (LandShapeKind::River, 0) => "Click where the river comes from.",
            (LandShapeKind::Ramp, 0) => "Click where the ramp begins.",
            (LandShapeKind::River | LandShapeKind::Ramp, 1) => "Click where it goes next.",
            (LandShapeKind::River | LandShapeKind::Ramp, _) => "Go on clicking, or press Done.",
            (LandShapeKind::Tunnel, 0) => "Click at the foot of a hill, where it goes in.",
            (LandShapeKind::Tunnel, 1) => {
                "Click where it comes out on the other side - or on the hill, for a cave."
            }
            (LandShapeKind::Tunnel, _) => "Press Done, or click on to lead it round a bend.",
            (_, 0) => "Click on the ground where you want it.",
            (LandShapeKind::Hill, 1) => "Press Done, or click on to make it a long ridge.",
            _ => "Press Done, or click on to make it longer.",
        });
        if *kind == LandShapeKind::Tunnel
            && let Some(tunnel) = &tool.net.tunnel
        {
            ui.weak(match tunnel {
                Ok(way) => becomes(way),
                Err(why) => why.words().to_owned(),
            });
        }
        cancel = clicks.buttons(ui, kind.least_points(), "The ground stays as it is.");
    });
    if cancel {
        tool.put_away();
        return missed;
    }
    on_ground::mark_points(ctx, pointer, &clicks.points, &|at| {
        ground.world_height_at(at.x, at.y)
    });
    let through: Vec<[f32; 2]> = clicks
        .points
        .iter()
        .copied()
        .chain(clicks.next(now))
        .map(|p| p.to_array())
        .collect();
    let piece = ShapedPiece::new(*kind, through);
    tool.waits = None;
    tool.hand = (piece.points.len() >= kind.least_points()).then_some(piece);
    missed
}

/// Where a shape's handles are: its middle, and the way across it that goes
/// to the right of the screen.
fn handles_at(piece: &ShapedPiece, right: Vec2) -> (Vec2, Vec2) {
    let points: Vec<Vec2> = piece.points.iter().map(|p| Vec2::from(p.0)).collect();
    if points.len() < 2 {
        return (points.first().copied().unwrap_or_default(), right);
    }
    let run = points.len() / 2;
    let way = points[run] - points[run - 1];
    let across = way.perp().normalize_or(right);
    (
        (points[run] + points[run - 1]) / 2.0,
        if across.dot(right) < 0.0 {
            -across
        } else {
            across
        },
    )
}

/// The dots and the panel of the held shape.
fn change(
    ctx: &egui::Context,
    screen: egui::Rect,
    tool: &mut LandTool,
    piece: &ShapedPiece,
    pointer: &Pointer,
    ground: &crate::terrain::FinishedHeightMap,
) -> Option<Ask> {
    let mut ask = None;
    let mut slides = false;
    let shown = tool.hand.clone().unwrap_or_else(|| piece.clone());
    let sketch = tool.net.sketch.as_ref().filter(|_| tool.hand.is_some());
    let height = |at: Vec2| {
        sketch.map_or_else(
            || ground.world_height_at(at.x, at.y),
            |sketch| sketch.heights(at)[1],
        )
    };
    let low = |at: Vec2| Vec3::new(at.x, height(at), at.y);
    let (middle, across) = handles_at(&shown, pointer.right());
    let tunnel = piece.kind == LandShapeKind::Tunnel;
    let way = tunnel
        .then(|| tunnels::sketch(&ground.0, &shown, None, None).ok())
        .flatten()
        .map(|way| way.told);
    let cave = way.as_ref().filter(|way| way.cave).map(|way| way.end.xz());
    let mut hand = None;

    // Its height, on a stalk over its middle.
    let foot = pointer.seen(ctx, low(middle));
    if piece.kind != LandShapeKind::Ramp
        && let Some(foot) = foot
    {
        let at = foot - egui::vec2(0.0, LIFT_PX);
        ctx.layer_painter(egui::LayerId::background()).line_segment(
            [foot, at],
            egui::Stroke::new(2.0, egui::Color32::from_white_alpha(200)),
        );
        let dot = Dot {
            id: egui::Id::new("land_lift"),
            at,
            radius: 9.0,
            fill: [GREEN, egui::Color32::from_rgb(200, 255, 205)],
            name: "Height",
        }
        .show(ctx);
        if dot.drag_started() {
            let upright = pointer.height_on_pole(middle);
            tool.pull = upright
                .or_else(|| pointer.height_from_above(low(middle)))
                .map(|from| Pull::Lift {
                    from,
                    was: piece.height.0,
                    above: upright.is_none(),
                });
        }
        if dot.dragged()
            && let Some(Pull::Lift { from, was, above }) = tool.pull
        {
            let to = if above {
                pointer.height_from_above(low(middle))
            } else {
                pointer.height_on_pole(middle)
            };
            hand = Some(ShapedPiece {
                height: Fp(lifted(piece.kind, was, to.unwrap_or(from) - from)),
                ..piece.clone()
            });
        }
        if dot.drag_stopped() && matches!(tool.pull.take(), Some(Pull::Lift { .. })) {
            ask = tool.hand.take().map(|hand| Ask::Change(hand, "height of"));
        }
        if !dot.dragged() {
            dot.on_hover_text(match piece.kind {
                LandShapeKind::Hill => "Pull it up, or down for a hollow",
                LandShapeKind::Level => "Pull the whole place up or down",
                LandShapeKind::Tunnel => "Pull it up for more room overhead",
                _ => "Pull it down to make it deeper",
            });
        }
    }

    // How wide it is: a dot at the edge of its middle, and one at its foot.
    let inner = shown.width.0 / 2.0;
    let line: Vec<[f32; 2]> = piece.points.iter().map(|p| p.0).collect();
    let mut last = foot;
    for (which, id, out, name, hint) in [
        (
            Pull::Width,
            "land_width",
            inner,
            "Width",
            "Pull this to make its middle wider or narrower",
        ),
        (
            Pull::Sides,
            "land_sides",
            inner + shown.sides.0,
            "Slopes",
            if tunnel {
                "Pull this to make the cave at its end wider or narrower"
            } else {
                "Pull this to make its slopes long and gentle, or short and steep"
            },
        ),
    ] {
        let held = tool.pull == Some(which);
        // A way through has no sides; a cave has them round its chamber.
        let centre = match (which, cave) {
            (Pull::Sides, None) if tunnel && !held => continue,
            (Pull::Sides, Some(chamber)) => chamber,
            _ => middle,
        };
        let Some(at) = pointer.seen(ctx, low(centre + across * out)) else {
            continue;
        };
        // A narrow middle seen from afar would hide the point under it.
        if !held && last.is_some_and(|last| last.distance(at) < 16.0) {
            continue;
        }
        last = Some(at);
        let dot = Dot {
            id: egui::Id::new(id),
            at,
            radius: 7.0,
            fill: [BLUE, egui::Color32::from_rgb(205, 230, 255)],
            name,
        }
        .show(ctx);
        if dot.drag_started() {
            tool.pull = Some(which);
        }
        if dot.dragged()
            && held
            && let Some(to) = pointer.ground()
        {
            let far = match which {
                Pull::Sides if tunnel => to.distance(centre),
                _ => shapes::off_line(&line, to),
            };
            let mut next = piece.clone();
            match which {
                Pull::Width => {
                    let (least, most) = if tunnel {
                        limits::TUNNEL_WIDTH
                    } else {
                        (1.0, limits::MAX_LAND_SHAPE_WIDTH)
                    };
                    next.width = Fp((far * 2.0).round().clamp(least, most));
                }
                _ => {
                    let sides = far - next.width.0 / 2.0;
                    let most = if tunnel {
                        limits::MAX_TUNNEL_CHAMBER
                    } else {
                        limits::MAX_LAND_SHAPE_SIDES
                    };
                    next.sides = Fp(sides.clamp(1.0, most).round());
                }
            }
            hand = Some(next);
        }
        if dot.drag_stopped() && tool.pull.take() == Some(which) {
            let verb = if which == Pull::Width {
                "width of"
            } else if tunnel {
                "size of"
            } else {
                "slopes of"
            };
            ask = tool.hand.take().map(|hand| Ask::Change(hand, verb));
        }
        if !dot.dragged() {
            dot.on_hover_text(hint);
        }
    }

    // Its points.
    let points: Vec<Vec2> = piece.points.iter().map(|p| Vec2::from(p.0)).collect();
    let pulled = on_ground::dots(
        ctx,
        &mut tool.grab,
        &points,
        (piece.kind.least_points(), limits::MAX_LAND_SHAPE_POINTS),
        pointer,
        &height,
    );
    let through = |points: &[Vec2]| {
        let mut next = piece.clone();
        let points: Vec<[f32; 2]> = points.iter().map(|p| p.to_array()).collect();
        next.go_through(&points);
        next
    };
    if let Some(grab) = &tool.grab {
        hand = Some(through(&grab.points));
    }
    if let Some((points, pulled)) = pulled {
        ask = Some(Ask::Change(through(&points), pulled.verb()));
    }

    on_ground::panel_at_foot(ctx, screen, "land_panel", egui::vec2(420.0, 110.0), |ui| {
        ui.horizontal(|ui| {
            if tunnel {
                ui.strong(if cave.is_some() { "Cave" } else { "Tunnel" });
                let high = shapes::how_high(&shown);
                ui.label(match &way {
                    Some(way) => format!(
                        "{:.0} m long, {:.0} m wide, {high}",
                        way.long, shown.width.0
                    ),
                    None => format!("{:.0} m wide, {high}", shown.width.0),
                });
                return;
            }
            ui.strong(shapes::name(&shown));
            let across = shown.width.0 + 2.0 * shown.sides.0;
            let high = shapes::how_high(&shown);
            let comma = if high.is_empty() { "" } else { ", " };
            ui.label(format!("{high}{comma}{across:.0} m across"));
        });
        ui.label(if foot.is_none() {
            "It is out of sight: turn or walk towards it."
        } else if piece.kind == LandShapeKind::Ramp {
            "Pull a dot: yellow moves it, blue widens it."
        } else if tunnel {
            "Pull a dot: yellow moves it, green gives it headroom, blue widens it."
        } else {
            "Pull a dot: yellow moves it, green lifts it, blue widens it."
        });
        if tunnel {
            if let Some(chosen) = tunnel_choices(ui, &shown, cave.is_some()) {
                ask = Some(chosen);
            }
            if !matches!(shown.made, TunnelMade::Rock | TunnelMade::Timber) {
                buttons(ui, tool.held, &mut ask);
                return;
            }
        }
        ui.horizontal(|ui| {
            ui.label(if tunnel { "Rough" } else { "Weathered" });
            let mut worn = shown.weathered.0 * 100.0;
            let slider = ui
                .add(
                    crate::ui::num::slider(&mut worn, 0.0..=100.0)
                        .step_by(1.0)
                        .fixed_decimals(0)
                        .suffix(" %"),
                )
                .on_hover_text(if tunnel {
                    "How roughly the rock is hewn: smooth on the left, jagged on the right."
                } else {
                    "How much wind and rain have had of it: smooth as you drew it on the left, \
                     with gullies and crags on the right."
                });
            let next = ShapedPiece {
                weathered: Fp(worn / 100.0),
                ..shown.clone()
            };
            if slider.dragged() {
                slides = true;
                hand = Some(next);
            } else if slider.changed() {
                ask = Some(Ask::Change(next, "weather on"));
            } else if slider.drag_stopped() {
                ask = tool.hand.take().map(|hand| Ask::Change(hand, "weather on"));
            }
        });
        if tunnel {
            // It moves no land, so nothing stands on another height.
            buttons(ui, tool.held, &mut ask);
            return;
        }
        let mut take = !tool.leave;
        ui.checkbox(&mut take, "Take along what stands here")
            .on_hover_text(
                "Things standing here go up and down with the ground. Without it they stay at \
                 the height they have, and may end up in the hill or in the air.",
            );
        tool.leave = !take;
        buttons(ui, tool.held, &mut ask);
    });

    // The height or the width in words, where the hand is.
    if tool.pull.is_some()
        && let Some(foot) = foot
        && let Some(words) = hand.as_ref().map(|hand| match tool.pull {
            Some(Pull::Width) => format!("{:.0} m wide", hand.width.0),
            Some(Pull::Sides) if tunnel => {
                format!("a cave {:.0} m wide", hand.width.0 + 2.0 * hand.sides.0)
            }
            Some(Pull::Sides) => format!("slopes of {:.0} m", hand.sides.0),
            _ => shapes::how_high(hand),
        })
    {
        let painter = ctx.layer_painter(egui::LayerId::background());
        let at = foot - egui::vec2(0.0, LIFT_PX + 26.0);
        let text = painter.layout_no_wrap(
            words,
            egui::FontId::proportional(16.0),
            egui::Color32::WHITE,
        );
        let rect = egui::Align2::CENTER_CENTER.anchor_size(at, text.size());
        painter.rect_filled(rect.expand(5.0), 5.0, egui::Color32::from_black_alpha(190));
        painter.galley(rect.min, text, egui::Color32::WHITE);
    }

    let in_hand = tool.grab.is_some() || tool.pull.is_some() || slides;
    if in_hand && !slides && !ctx.input(|input| input.pointer.any_down()) && ask.is_none() {
        // A hand let go of outside the window.
        tool.grab = None;
        tool.pull = None;
        tool.hand = None;
    } else if hand.is_some() {
        tool.waits = None;
        tool.hand = hand;
    } else if !in_hand && tool.waits.is_none() {
        tool.hand = None;
    }
    ask
}

/// The last line of a held shape's panel.
fn buttons(ui: &mut egui::Ui, held: Option<usize>, ask: &mut Option<Ask>) {
    ui.horizontal(|ui| {
        // Where the Done was that laid it: the second half of a double
        // click there must not take it away again.
        if ui
            .button("Done")
            .on_hover_text("Esc does the same. It can be changed again later.")
            .clicked()
        {
            *ask = Some(Ask::LetGo);
        }
        if ui
            .button("Remove")
            .on_hover_text("The land is as it was before. Ctrl+Z brings it back.")
            .clicked()
        {
            *ask = held.map(Ask::Remove);
        }
    });
}

/// What a tunnel is made of, and whether it comes out: what was chosen.
fn tunnel_choices(ui: &mut egui::Ui, piece: &ShapedPiece, cave: bool) -> Option<Ask> {
    let mut ask = None;
    ui.horizontal_wrapped(|ui| {
        for (made, name, blurb) in MADE {
            if ui
                .selectable_label(piece.made == made, name)
                .on_hover_text(blurb)
                .clicked()
                && piece.made != made
            {
                let next = ShapedPiece {
                    made,
                    ..piece.clone()
                };
                ask = Some(Ask::Change(next, "look of"));
            }
        }
    });
    ui.horizontal(|ui| {
        for (end, name, blurb) in [
            (
                TunnelEnd::Through,
                "Goes through",
                "It comes out on the other side",
            ),
            (TunnelEnd::Cave, "Cave", "It ends in a hall inside the hill"),
        ] {
            if ui
                .selectable_label(cave == (end == TunnelEnd::Cave), name)
                .on_hover_text(blurb)
                .clicked()
                && piece.end != end
            {
                let next = ShapedPiece {
                    end,
                    ..piece.clone()
                };
                ask = Some(Ask::Change(next, "way of"));
            }
        }
    });
    ask
}

/// What a tunnel somebody draws will be.
fn becomes(way: &Sketched) -> String {
    let way = &way.told;
    let long = way.long;
    if way.cave {
        format!("It will be a cave, {long:.0} m deep.")
    } else if way.steep > 0.2 {
        format!("It will go through, {long:.0} m long, and steep.")
    } else {
        format!("It will go through, {long:.0} m long.")
    }
}

/// A tunnel seen through its hill: its rings and what runs along them, the
/// colour of light where it comes out and of the deep where it does not.
/// `ground` is the land as it stands, which is what it is dug through.
fn tunnel_net(
    record: &RoomRecord,
    ground: &bevy_symbios_ground::HeightMap,
    water: Option<&crate::water::WaterSurfaces>,
    index: Option<usize>,
    piece: &ShapedPiece,
) -> Net {
    let mut net = Net {
        of: Some((index, piece.clone())),
        ..default()
    };
    let sketched = tunnels::sketch(ground, piece, crate::terrain::sea(record), water);
    let height = |at: Vec2| crate::terrain::ground_height(ground, at.x, at.y) + 0.15;
    match &sketched {
        Ok(way) => {
            let colour = if way.told.cave {
                Color::srgba(0.45, 0.78, 1.0, 0.9)
            } else {
                Color::srgba(1.0, 0.85, 0.3, 0.9)
            };
            let faint = colour.with_alpha(0.45);
            let every = way.rings.len().div_ceil(60).max(1);
            let last = way.rings.len().saturating_sub(1);
            for (n, ring) in way.rings.iter().enumerate() {
                if n % every == 0 || n == last {
                    let colour = if n == 0 || n == last { colour } else { faint };
                    let round = ring.iter().chain(ring.first());
                    net.lines.push(round.map(|at| (*at, colour)).collect());
                }
            }
            // Its two feet and its crown, all the way.
            let places = way.rings.first().map_or(0, Vec::len);
            for k in [0, places / 2, places.saturating_sub(1)] {
                let along = way.rings.iter().filter_map(|ring| ring.get(k));
                net.lines.push(along.map(|at| (*at, colour)).collect());
            }
        }
        // None: only where it was drawn, on the land.
        Err(_) => {
            let red = Color::srgba(1.0, 0.45, 0.35, 0.9);
            let line = piece.line();
            let line = line.iter().map(|p| Vec2::from(*p));
            net.lines.push(
                line.map(|at| (Vec3::new(at.x, height(at), at.y), red))
                    .collect(),
            );
        }
    }
    net.lines.retain(|line| line.len() > 1);
    net.tunnel = Some(sketched);
    net
}

const GREEN: egui::Color32 = egui::Color32::from_rgb(120, 225, 130);
const BLUE: egui::Color32 = egui::Color32::from_rgb(110, 180, 255);

/// The height of a shape of `kind`, `was` before a hand pulled its dot up by
/// `by`. What only goes down grows deeper the lower it is pulled.
fn lifted(kind: LandShapeKind, was: f32, by: f32) -> f32 {
    let most = limits::MAX_LAND_SHAPE_HEIGHT;
    let to = match kind {
        LandShapeKind::River | LandShapeKind::Bay | LandShapeKind::Crater => {
            (was.abs() - by).clamp(0.5, most)
        }
        LandShapeKind::Tunnel => {
            (was + by).clamp(limits::TUNNEL_HEADROOM.0, limits::TUNNEL_HEADROOM.1)
        }
        _ => (was + by).clamp(-most, most),
    };
    // Half metres: what a hand can mean from fifty metres off.
    (to * 2.0).round() / 2.0
}

/// How many points the net has from side to side at most, and every which
/// of its rows is drawn.
const NET_POINTS: f32 = 72.0;
const NET_ROW: usize = 3;

/// The net of `piece` in the place of the record's shape `index`, or after
/// all of them.
fn net(
    record: &RoomRecord,
    land: &bevy_symbios_ground::HeightMap,
    index: Option<usize>,
    piece: &ShapedPiece,
) -> Net {
    let mut net = Net {
        of: Some((index, piece.clone())),
        ..default()
    };
    let Some(mut terrain) = find_terrain_config(record).cloned() else {
        return net;
    };
    match index.and_then(|index| terrain.shapes.get_mut(index)) {
        Some(shape) => *shape = piece.clone().into(),
        None => terrain.shapes.push(piece.clone().into()),
    }
    // The curve it runs along, no finer than a net shows.
    let mut line = piece.line();
    let every = line.len().div_ceil(64).max(1);
    if every > 1 {
        let last = line.last().copied();
        line = line.into_iter().step_by(every).chain(last).collect();
    }
    if line.is_empty() {
        return net;
    }
    let inner = piece.width.0 / 2.0;
    let foot = inner + piece.sides.0.max(1.0);
    let (lo, hi) = line.iter().fold(
        (Vec2::splat(f32::MAX), Vec2::splat(f32::MIN)),
        |(lo, hi), p| (lo.min(Vec2::from(*p)), hi.max(Vec2::from(*p))),
    );
    let half = (land.width().saturating_sub(1)) as f32 * land.scale() / 2.0;
    let area = GroundArea {
        lo: lo - foot,
        hi: hi + foot,
    };
    net.sketch = Sketch::of(
        land,
        &terrain.engine_shapes(),
        crate::terrain::sea(record),
        area,
    );
    let Some(sketch) = &net.sketch else {
        return net;
    };

    let (lo, hi) = (
        area.lo.max(Vec2::splat(-half)),
        area.hi.min(Vec2::splat(half)),
    );
    let step = ((hi - lo).max_element() / NET_POINTS).max(0.5);
    let count = ((hi - lo) / step).ceil().max(Vec2::ZERO).as_uvec2() + 1;
    let (wide, deep) = (count.x as usize, count.y as usize);
    let knots: Vec<Knot> = (0..wide * deep)
        .map(|n| {
            let at = (lo + Vec2::new((n % wide) as f32, (n / wide) as f32) * step).min(hi);
            let [before, after] = sketch.heights(at);
            Knot {
                at: Vec3::new(at.x, after + 0.1, at.y),
                off: shapes::off_line(&line, at),
                up: after - before,
            }
        })
        .collect();
    for z in (0..deep).step_by(NET_ROW) {
        strands(
            &mut net.lines,
            (0..wide).map(|x| &knots[z * wide + x]),
            foot,
        );
    }
    for x in (0..wide).step_by(NET_ROW) {
        strands(
            &mut net.lines,
            (0..deep).map(|z| &knots[z * wide + x]),
            foot,
        );
    }
    for (off, strong) in [(foot, 0.95), (inner, 0.6)] {
        outline(&mut net.lines, &knots, wide, off, strong);
    }
    net
}

/// One crossing of the net.
struct Knot {
    at: Vec3,
    /// How far from the shape's own line (m).
    off: f32,
    /// How much higher than the land under it (m).
    up: f32,
}

/// Raised ground is the colour of the sun on it, sunk ground of water.
fn colour(up: f32, strong: f32) -> Color {
    let up = (up * 0.5 + 0.5).clamp(0.0, 1.0);
    Color::srgba(0.35 + 0.65 * up, 0.72 + 0.12 * up, 1.0 - 0.7 * up, strong)
}

/// The runs of one row of knots that lie on the shape.
fn strands<'a>(
    lines: &mut Vec<Vec<(Vec3, Color)>>,
    row: impl Iterator<Item = &'a Knot>,
    foot: f32,
) {
    let mut run = Vec::new();
    for knot in row {
        if knot.off < foot {
            run.push((knot.at, colour(knot.up, 0.5)));
        } else if !run.is_empty() {
            lines.push(std::mem::take(&mut run));
        }
    }
    lines.push(run);
    lines.retain(|line| line.len() > 1);
}

/// The line `off` metres from the shape's own, across every square of knots
/// it runs through.
fn outline(
    lines: &mut Vec<Vec<(Vec3, Color)>>,
    knots: &[Knot],
    wide: usize,
    off: f32,
    strong: f32,
) {
    let deep = knots.len() / wide.max(1);
    for z in 1..deep {
        for x in 1..wide {
            let corners = [
                (z - 1) * wide + x - 1,
                (z - 1) * wide + x,
                z * wide + x,
                z * wide + x - 1,
            ]
            .map(|n| &knots[n]);
            let mut cuts = (0..4).filter_map(|n| {
                let (a, b) = (corners[n], corners[(n + 1) % 4]);
                ((a.off < off) != (b.off < off)).then(|| {
                    let t = (off - a.off) / (b.off - a.off);
                    (a.at.lerp(b.at, t), a.up + (b.up - a.up) * t)
                })
            });
            // Where two corners across from each other are in, the pairs are
            // a guess, and either is right.
            while let (Some(a), Some(b)) = (cuts.next(), cuts.next()) {
                lines.push(vec![(a.0, colour(a.1, strong)), (b.0, colour(b.1, strong))]);
            }
        }
    }
}

/// Draw the net, in front of the scene: a hollow is under the ground that
/// still stands there.
pub(super) fn show_net(
    laying: Res<super::lay::Laying>,
    mut gizmos: Gizmos<super::EditorOverlayGizmos>,
) {
    if laying.land.hand.is_none() {
        return;
    }
    for line in &laying.land.net.lines {
        gizmos.linestrip_gradient(line.iter().copied());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// One of the two tools is up at a time, and either is what the clicks
    /// and Esc are for.
    #[test]
    fn the_ground_has_one_tool_at_a_time() {
        let mut laying = super::super::lay::Laying::default();
        laying
            .turn_to_land()
            .begin(LandShapeKind::Hill, Some(Vec2::ONE));
        assert!(laying.is_drawing() && laying.is_up());
        laying.begin();
        assert!(!laying.land.is_up(), "a line puts the hill away");
        laying.turn_to_land().hold(2);
        assert!(laying.is_up() && !laying.is_drawing());
        assert_eq!(laying.land.held(), Some(2));
        laying.put_away();
        assert!(!laying.is_up());
    }

    /// Up is up for a hill and shallower for a river, and neither passes
    /// what a record keeps.
    #[test]
    fn a_dot_pulled_up_lifts_what_can_be_lifted() {
        assert_eq!(lifted(LandShapeKind::Hill, 18.0, 4.2), 22.0);
        assert_eq!(lifted(LandShapeKind::Hill, 18.0, -30.0), -12.0);
        assert_eq!(lifted(LandShapeKind::River, 2.0, -1.5), 3.5);
        assert_eq!(lifted(LandShapeKind::River, 2.0, 9.0), 0.5);
        assert_eq!(
            lifted(LandShapeKind::Level, 0.0, 1e9),
            limits::MAX_LAND_SHAPE_HEIGHT
        );
    }

    /// The handles stand beside the shape, on the side somebody sees.
    #[test]
    fn the_handles_stand_to_the_right() {
        let hill = ShapedPiece::new(LandShapeKind::Hill, [[3.0, 4.0]]);
        assert_eq!(handles_at(&hill, Vec2::X), (Vec2::new(3.0, 4.0), Vec2::X));
        let ridge = ShapedPiece::new(LandShapeKind::Hill, [[0.0, 0.0], [0.0, 60.0]]);
        for right in [Vec2::X, Vec2::NEG_X] {
            let (middle, across) = handles_at(&ridge, right);
            assert_eq!(middle, Vec2::new(0.0, 30.0));
            assert!((across - right).length() < 1e-5);
        }
    }

    /// The net rises where the hill will, ends at its foot and is no more
    /// lines than a frame can draw.
    #[test]
    fn the_net_is_the_hill_that_would_be() {
        let mut record = crate::worlds::build_room_for_did("did:plc:net");
        // On a plain: a seeded world has hills of its own there.
        for generator in record.generators.values_mut() {
            if let crate::pds::GeneratorKind::Terrain(terrain) = &mut generator.kind {
                terrain.shapes.clear();
            }
        }
        let mut land = bevy_symbios_ground::HeightMap::new(257, 257, 2.0);
        land.data_mut().fill(5.0);
        let hill = ShapedPiece::new(LandShapeKind::Hill, [[20.0, -30.0]]);
        let drawn = net(&record, &land, None, &hill);
        let knots = || drawn.lines.iter().flatten().map(|(at, _)| *at);
        let top = knots().map(|at| at.y).fold(f32::MIN, f32::max);
        assert!((18.0..30.0).contains(&top), "{top}");
        let foot = hill.width.0 / 2.0 + hill.sides.0;
        let centre = Vec2::new(20.0, -30.0);
        assert!(knots().all(|at| at.xz().distance(centre) < foot + 0.5));
        assert!(
            knots().any(|at| at.xz().distance(centre) > foot - 1.0),
            "its outline"
        );
        assert!(drawn.lines.len() < 2_000, "{}", drawn.lines.len());

        // A changed one is drawn in its own place, not on top of itself.
        let index = shapes::add(&mut record, hill.clone()).unwrap();
        let again = net(&record, &land, Some(index), &hill);
        let high = again
            .lines
            .iter()
            .flatten()
            .map(|(at, _)| at.y)
            .fold(f32::MIN, f32::max);
        assert!((high - top).abs() < 1.0);

        // The longest line there can be, on a map it runs out of.
        let long = (0..64).map(|n| [n as f32 * 40.0 - 1_200.0, (n % 2) as f32 * 90.0]);
        let ridge = ShapedPiece::new(LandShapeKind::Hill, long);
        assert!(net(&record, &land, None, &ridge).lines.len() < 20_000);
    }

    /// A tunnel is seen through its hill, from the one mouth to the other;
    /// where there is no hill it is a red line on the land, with the reason.
    #[test]
    fn the_net_of_a_tunnel_runs_from_mouth_to_mouth() {
        let record = crate::worlds::build_room_for_did("did:plc:net");
        let mut land = bevy_symbios_ground::HeightMap::new(129, 129, 2.0);
        for z in 0..129 {
            for x in 0..129 {
                let across = (x as f32 * 2.0 - 128.0) / 24.0;
                land.set(x, z, 200.0 + 30.0 * (-across * across).exp());
            }
        }
        let way = ShapedPiece::new(LandShapeKind::Tunnel, [[-52.0, 0.0], [52.0, 0.0]]);
        let drawn = tunnel_net(&record, &land, None, None, &way);
        let told = &drawn
            .tunnel
            .as_ref()
            .expect("a tunnel")
            .as_ref()
            .expect("dug")
            .told;
        assert_eq!(told.mouths.len(), 2);
        let knots = || drawn.lines.iter().flatten().map(|(at, _)| *at);
        for mouth in &told.mouths {
            assert!(knots().any(|at| at.distance(*mouth) < 4.0), "{mouth}");
        }
        assert!(knots().all(|at| at.y < 212.0), "inside the hill, not on it");
        assert!(drawn.lines.len() < 200, "{}", drawn.lines.len());

        let flat = ShapedPiece::new(LandShapeKind::Tunnel, [[90.0, -50.0], [90.0, 50.0]]);
        let drawn = tunnel_net(&record, &land, None, None, &flat);
        assert!(matches!(drawn.tunnel, Some(Err(tunnels::Why::NoHill))));
        assert_eq!(drawn.lines.len(), 1);
    }
}
