//! What every tool that works with points on the ground has in common: the
//! line somebody lays things along ([`super::lay`]) and the shapes they give
//! the land ([`super::shaping`]). Where the pointer meets the ground, clicks
//! made into points ([`Clicks`]), and the dots a finished one is changed by
//! ([`dots`]).
//!
//! A finger does what the mouse does. It is asked for first, because a
//! browser moves no cursor for it and presses no button.

use bevy::input::touch::Touches;
use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use bevy_egui::egui;

use crate::ui::inventory::carry::Surfaces;

use super::hold;

/// How soon a second click is the second half of a double click (s), and
/// how far it may stray (logical px): the scene's own ([`hold`]).
const DOUBLE_CLICK_S: f64 = 0.4;
const CLICK_SLOP_PX: f32 = 6.0;
/// The same for a finger, which is no needle.
const TAP_SLOP_PX: f32 = 24.0;

/// Past this a dot is not drawn: it would be nobody's to grab (m).
const DOTS_SEEN_M: f32 = 400.0;

/// Where the pointer is and what it does, on the screen and on the ground.
#[derive(bevy::ecs::system::SystemParam)]
pub(super) struct Pointer<'w, 's> {
    windows: Query<'w, 's, &'static Window, With<PrimaryWindow>>,
    cameras:
        Query<'w, 's, (&'static Camera, &'static GlobalTransform), crate::camera::IsWorldCamera>,
    surfaces: Surfaces<'w, 's>,
    mouse: Res<'w, ButtonInput<MouseButton>>,
    touches: Option<Res<'w, Touches>>,
}

/// One frame of a hand: a mouse button's, or a finger's.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Hand {
    down: bool,
    up: bool,
    /// Where, on the screen.
    at: Option<Vec2>,
    finger: bool,
    /// More than one finger: they turn or zoom the view, and tap nothing.
    many: bool,
}

impl Pointer<'_, '_> {
    fn finger(&self) -> Option<Vec2> {
        let touches = self.touches.as_deref()?;
        touches
            .iter()
            .next()
            .or_else(|| touches.iter_just_released().next())
            .map(|touch| touch.position())
    }

    fn screen(&self) -> Option<Vec2> {
        self.finger()
            .or_else(|| self.windows.single().ok()?.cursor_position())
    }

    fn ray(&self) -> Option<Ray3d> {
        let (camera, eye) = self.cameras.single().ok()?;
        camera.viewport_to_world(eye, self.screen()?).ok()
    }

    /// Where the ray of the pointer meets the ground, in the world's X and Z.
    pub(super) fn ground(&self) -> Option<Vec2> {
        self.surfaces.ground(self.ray()?).map(|at| at.xz())
    }

    /// How high the pointer is on a pole standing at `at`. `None` for an eye
    /// that looks straight down on it, to which a pole has no length.
    pub(super) fn height_on_pole(&self, at: Vec2) -> Option<f32> {
        height_on_pole(self.ray()?, at)
    }

    /// The same for an eye right above `at`, where up the screen is up: how
    /// many metres there as far away as `at` is.
    pub(super) fn height_from_above(&self, at: Vec3) -> Option<f32> {
        let (camera, eye) = self.cameras.single().ok()?;
        let tall = camera.logical_viewport_size()?.y.max(1.0);
        Some(-self.screen()?.y / tall * eye.translation().distance(at))
    }

    /// The way across the ground that is to the right on the screen.
    pub(super) fn right(&self) -> Vec2 {
        self.cameras
            .single()
            .map_or(Vec2::X, |(_, eye)| eye.right().xz().normalize_or(Vec2::X))
    }

    fn hand(&self) -> Hand {
        if let Some(at) = self.finger() {
            let touches = self.touches.as_deref();
            return Hand {
                down: touches.is_some_and(Touches::any_just_pressed),
                up: touches.is_some_and(Touches::any_just_released),
                at: Some(at),
                finger: true,
                many: touches.is_some_and(|touches| touches.iter().count() > 1),
            };
        }
        Hand {
            down: self.mouse.just_pressed(MouseButton::Left),
            up: self.mouse.just_released(MouseButton::Left),
            at: self.screen(),
            ..default()
        }
    }

    /// Where `at` is on the screen, if it is before the camera and not too
    /// far off.
    pub(super) fn seen(&self, ctx: &egui::Context, at: Vec3) -> Option<egui::Pos2> {
        let (camera, eye) = self.cameras.single().ok()?;
        if eye.translation().distance(at) > DOTS_SEEN_M {
            return None;
        }
        let at = camera.world_to_viewport(eye, at).ok()?;
        Some(crate::ui::theme::window_to_egui(ctx, at))
            .filter(|at| ctx.content_rect().contains(*at))
    }
}

/// See [`Pointer::height_on_pole`]: on the upright plane through the pole
/// that faces the eye.
fn height_on_pole(ray: Ray3d, at: Vec2) -> Option<f32> {
    let facing = (ray.origin.xz() - at).normalize_or_zero();
    let toward = ray.direction.xz().dot(facing);
    if toward > -0.05 {
        return None;
    }
    let along = (at - ray.origin.xz()).dot(facing) / toward;
    (along > 0.0).then(|| ray.origin.y + ray.direction.y * along)
}

/// Points being clicked on the ground.
#[derive(Default)]
pub(super) struct Clicks {
    pub(super) points: Vec<Vec2>,
    /// The ground under the pointer.
    at: Option<Vec2>,
    /// Where the button went down.
    pressed: Option<Vec2>,
    /// The last click that made a point: when, and where on the screen.
    last: Option<(f64, Vec2)>,
    /// The panel's Done, or Enter, or a double click.
    pub(super) done: bool,
    /// Enter was what finished it, this frame.
    pub(super) entered: bool,
}

impl Clicks {
    /// With its first point at `at` (world XZ).
    pub(super) fn from(at: Vec2) -> Self {
        Self {
            points: vec![at],
            ..default()
        }
    }

    /// Read this frame's clicks and keys, for a line of `most` points. What
    /// to tell a person whose click hit no ground.
    pub(super) fn read(
        &mut self,
        ctx: &egui::Context,
        pointer: &Pointer,
        keyboard: &ButtonInput<KeyCode>,
        most: usize,
        now: f64,
    ) -> Option<&'static str> {
        self.entered = false;
        let hand = pointer.hand();
        // A finger arrives with its press: egui has not seen it anywhere yet.
        let over_window = match hand.at.filter(|_| hand.finger) {
            Some(at) => hold::interface_at(ctx, crate::ui::theme::window_to_egui(ctx, at)),
            None => hold::pointer_on_interface(ctx),
        };
        let missed = self.take(
            hand,
            over_window,
            (!over_window).then(|| pointer.ground()).flatten(),
            most,
            now,
        );
        if !ctx.egui_wants_keyboard_input() {
            if keyboard.just_pressed(KeyCode::Enter) || keyboard.just_pressed(KeyCode::NumpadEnter)
            {
                self.done = true;
                self.entered = true;
            }
            if keyboard.just_pressed(KeyCode::Backspace) {
                self.take_back();
            }
        }
        missed.then_some("Click on the ground")
    }

    /// One frame of `hand` over `ground`. Whether its click hit nothing.
    fn take(
        &mut self,
        hand: Hand,
        over_window: bool,
        ground: Option<Vec2>,
        most: usize,
        now: f64,
    ) -> bool {
        self.at = ground;
        if hand.down {
            self.pressed = hand.at.filter(|_| !over_window);
        }
        if hand.many {
            self.pressed = None;
        }
        let slop = if hand.finger {
            TAP_SLOP_PX
        } else {
            CLICK_SLOP_PX
        };
        if hand.up
            && let Some((from, to)) = self.pressed.take().zip(hand.at)
            && from.distance(to) <= slop
            && !over_window
        {
            let again = self
                .last
                .is_some_and(|(at, was)| now - at <= DOUBLE_CLICK_S && was.distance(to) <= slop);
            if again {
                self.done = true;
            } else if let Some(at) = ground {
                if self.points.len() < most {
                    self.points.push(at);
                    self.last = Some((now, to));
                }
            } else {
                return true;
            }
        }
        false
    }

    /// Take the last point back.
    pub(super) fn take_back(&mut self) {
        self.points.pop();
        self.last = None;
    }

    /// Where the next point would go: the ground under the pointer, but not
    /// while the last click may still turn into a double one.
    pub(super) fn next(&self, now: f64) -> Option<Vec2> {
        self.at
            .filter(|_| self.last.is_none_or(|(at, _)| now - at > DOUBLE_CLICK_S))
    }

    /// Done, "Take back a point" and Cancel, under what a panel says.
    /// Whether it is to be put away.
    pub(super) fn buttons(&mut self, ui: &mut egui::Ui, least: usize, nothing: &str) -> bool {
        ui.horizontal(|ui| {
            if ui
                .add_enabled(self.points.len() >= least, egui::Button::new("Done"))
                .on_disabled_hover_text(if least > 1 {
                    "It needs two points"
                } else {
                    "Click on the ground first"
                })
                .clicked()
            {
                self.done = true;
            }
            if ui
                .add_enabled(
                    !self.points.is_empty(),
                    egui::Button::new("Take back a point"),
                )
                .on_hover_text("Backspace does the same")
                .on_disabled_hover_text("There is no point to take back yet")
                .clicked()
            {
                self.take_back();
            }
            ui.button("Cancel")
                .on_hover_text(format!("Esc does the same. {nothing}"))
                .clicked()
        })
        .inner
    }
}

/// Show a tool's panel at the foot of the `screen`, in the middle.
pub(super) fn panel_at_foot(
    ctx: &egui::Context,
    screen: egui::Rect,
    id: &'static str,
    first_size: egui::Vec2,
    body: impl FnOnce(&mut egui::Ui),
) {
    let id = egui::Id::new(id);
    let size = ctx
        .memory(|memory| memory.area_rect(id))
        .map_or(first_size, |rect| rect.size());
    let at = egui::pos2(
        (screen.center().x - size.x / 2.0).max(screen.left()),
        (screen.bottom() - size.y - 12.0).max(screen.top()),
    );
    egui::Area::new(id)
        .order(super::bar::OVER_THE_WORLD)
        .fixed_pos(at)
        .constrain(false)
        .show(ctx, |ui| {
            egui::Frame::popup(ui.style()).show(ui, |ui| {
                // As wide as its longest line, on a phone as wide as that.
                ui.set_max_width((screen.width() - 14.0).min(480.0));
                body(ui);
            });
        });
}

/// Mark the points clicked so far.
pub(super) fn mark_points(
    ctx: &egui::Context,
    pointer: &Pointer,
    points: &[Vec2],
    height: &dyn Fn(Vec2) -> f32,
) {
    let painter = ctx.layer_painter(egui::LayerId::background());
    for point in points {
        if let Some(at) = pointer.seen(ctx, on(*point, height)) {
            painter.circle(
                at,
                6.0,
                YELLOW,
                egui::Stroke::new(2.0, egui::Color32::from_black_alpha(180)),
            );
        }
    }
}

/// `point` a little over the ground.
fn on(point: Vec2, height: &dyn Fn(Vec2) -> f32) -> Vec3 {
    Vec3::new(point.x, height(point) + 0.15, point.y)
}

pub(super) const YELLOW: egui::Color32 = egui::Color32::from_rgb(255, 214, 90);

/// One dot over the world, to be dragged.
pub(super) struct Dot<'a> {
    pub(super) id: egui::Id,
    pub(super) at: egui::Pos2,
    pub(super) radius: f32,
    /// Its colour, and the one it has under the pointer.
    pub(super) fill: [egui::Color32; 2],
    /// What it is, for whoever hears the screen instead of seeing it.
    pub(super) name: &'a str,
}

/// The panels at the foot of the screen, by the names their tools give them.
const PANELS: [&str; 2] = ["laying_panel", "land_panel"];

/// Whether one of the panels lies over `at`.
fn under_panel(ctx: &egui::Context, at: egui::Pos2) -> bool {
    PANELS.into_iter().map(egui::Id::new).any(|id| {
        let layer = egui::LayerId::new(super::bar::OVER_THE_WORLD, id);
        ctx.memory(|memory| {
            memory.areas().visible_last_frame(&layer)
                && memory.area_rect(id).is_some_and(|rect| rect.contains(at))
        })
    })
}

impl Dot<'_> {
    pub(super) fn show(self, ctx: &egui::Context) -> egui::Response {
        // What a fingertip covers is more than what a cursor points at.
        let rim = if ctx.input(egui::InputState::has_touch_screen) {
            12.0
        } else {
            3.0
        };
        let Self {
            id,
            at,
            radius,
            fill,
            name,
        } = self;
        // It hangs wherever the ground is, and must not lie on a button.
        let order = if under_panel(ctx, at) {
            egui::Order::Background
        } else {
            super::bar::OVER_THE_WORLD
        };
        egui::Area::new(id)
            .order(order)
            .fixed_pos(at - egui::Vec2::splat(radius + rim))
            .constrain(false)
            .show(ctx, |ui| {
                let (rect, response) = ui.allocate_exact_size(
                    egui::Vec2::splat((radius + rim) * 2.0),
                    egui::Sense::click_and_drag(),
                );
                let hot = response.hovered() || response.dragged();
                ui.painter().circle(
                    rect.center(),
                    if hot { radius + 1.5 } else { radius },
                    fill[usize::from(hot)],
                    egui::Stroke::new(2.0, egui::Color32::from_black_alpha(190)),
                );
                response.widget_info(|| {
                    egui::WidgetInfo::labeled(egui::WidgetType::Button, true, name)
                });
                response
            })
            .inner
    }
}

/// A dot of a line in somebody's hand.
pub(super) struct Grab {
    /// The line with that dot where the pointer is.
    pub(super) points: Vec<Vec2>,
    which: usize,
    /// The dot the drag began on, which keeps its name while it is in hand.
    dot: egui::Id,
}

/// What the dots made of a line.
pub(super) enum Pulled {
    /// One of its points went elsewhere.
    Moved,
    Added,
    TakenOut,
}

impl Pulled {
    /// For the list of steps to undo: "move of a point of a fence".
    pub(super) fn verb(&self) -> &'static str {
        match self {
            Self::Moved => "move of a point of",
            Self::Added => "new point in",
            Self::TakenOut => "removal of a point of",
        }
    }
}

/// The dots of a held line of `least..=most` points: one on each, to be
/// dragged, and a small one between each two, which adds a point there. A
/// double click on a dot takes it out.
pub(super) fn dots(
    ctx: &egui::Context,
    grab: &mut Option<Grab>,
    points: &[Vec2],
    (least, most): (usize, usize),
    pointer: &Pointer,
    height: &dyn Fn(Vec2) -> f32,
) -> Option<(Vec<Vec2>, Pulled)> {
    let mut made = None;
    let shown = grab
        .as_ref()
        .map_or_else(|| points.to_vec(), |grab| grab.points.clone());
    let which = grab.as_ref().map(|grab| grab.which);
    // The dot in hand keeps its place among the rest, so the drag stays its
    // own while the line it is on changes under it.
    let mut spots: Vec<(usize, bool, Vec2)> = Vec::new();
    for (i, point) in shown.iter().enumerate() {
        spots.push((i, false, *point));
        if which.is_none()
            && let Some(next) = shown.get(i + 1)
            && shown.len() < most
        {
            spots.push((i + 1, true, (*point + *next) / 2.0));
        }
    }
    for (i, between, point) in spots {
        let Some(at) = pointer.seen(ctx, on(point, height)) else {
            continue;
        };
        // Held, a dot between is a point: the same dot under the hand.
        let id = match grab.as_ref() {
            Some(held) if held.which == i => held.dot,
            _ => egui::Id::new("line_dot").with(i).with(between),
        };
        let response = Dot {
            id,
            at,
            radius: if between { 6.0 } else { 9.0 },
            fill: if between {
                [
                    egui::Color32::from_rgba_unmultiplied(255, 255, 255, 170),
                    egui::Color32::WHITE,
                ]
            } else {
                [YELLOW, egui::Color32::from_rgb(255, 240, 180)]
            },
            name: &if between {
                format!("New point before {}", i + 1)
            } else {
                format!("Point {}", i + 1)
            },
        }
        .show(ctx);
        if response.drag_started() {
            let mut held = points.to_vec();
            if between {
                held.insert(i, point);
            }
            *grab = Some(Grab {
                points: held,
                which: i,
                dot: id,
            });
        }
        if response.dragged()
            && let Some(grab) = grab.as_mut()
            && let Some(to) = pointer.ground()
            && let Some(point) = grab.points.get_mut(grab.which)
        {
            *point = to;
        }
        if response.drag_stopped()
            && let Some(grab) = grab.take()
        {
            let pulled = if grab.points.len() > points.len() {
                Pulled::Added
            } else {
                Pulled::Moved
            };
            made = Some((grab.points, pulled));
        } else if between && response.clicked() {
            let mut more = points.to_vec();
            more.insert(i, point);
            made = Some((more, Pulled::Added));
        } else if !between && response.double_clicked() && points.len() > least {
            let mut fewer = points.to_vec();
            fewer.remove(i);
            made = Some((fewer, Pulled::TakenOut));
        }
        response.on_hover_text(if between {
            "Drag to bend the line here"
        } else if points.len() > least {
            "Drag to move this point. Double click takes it out."
        } else {
            "Drag to move this point"
        });
    }
    // A hand let go of outside the window, or a dot gone behind the camera.
    if grab.is_some() && !ctx.input(|input| input.pointer.any_down()) && made.is_none() {
        *grab = None;
    }
    made
}

#[cfg(test)]
mod tests {
    use super::*;

    const HERE: Vec2 = Vec2::new(100.0, 100.0);

    fn press(at: Vec2, finger: bool) -> [Hand; 2] {
        let hand = Hand {
            at: Some(at),
            finger,
            ..default()
        };
        [Hand { down: true, ..hand }, Hand { up: true, ..hand }]
    }

    /// A click makes a point, the second half of a double click ends the
    /// line without one, and a press that wanders off is the view's.
    #[test]
    fn clicks_make_points_and_a_double_one_ends_them() {
        let mut clicks = Clicks::default();
        let mut now = 0.0;
        let mut click = |clicks: &mut Clicks, hands: [Hand; 2], over: bool, ground| {
            hands.map(|hand| {
                now += 0.05;
                clicks.take(hand, over, ground, 3, now)
            })[1]
        };
        let ground = Some(Vec2::new(5.0, 6.0));
        assert!(!click(&mut clicks, press(HERE, false), false, ground));
        assert_eq!(clicks.points, [Vec2::new(5.0, 6.0)]);
        assert_eq!(clicks.next(0.2), None, "it may be a double click yet");
        assert_eq!(clicks.next(9.0), ground);
        assert!(!click(&mut clicks, press(HERE, false), false, ground));
        assert!(clicks.done && clicks.points.len() == 1);

        clicks = Clicks::default();
        assert!(!click(&mut clicks, press(HERE, false), true, ground));
        assert!(clicks.points.is_empty(), "a click on a window");
        assert!(
            click(&mut clicks, press(HERE, false), false, None),
            "missed"
        );
        let [down, mut up] = press(HERE, false);
        up.at = Some(HERE + 40.0);
        click(&mut clicks, [down, up], false, ground);
        assert!(clicks.points.is_empty(), "a drag");
    }

    /// A fingertip is allowed to roll, and two of them are no tap.
    #[test]
    fn a_finger_taps_like_a_click() {
        let mut clicks = Clicks::default();
        let ground = Some(Vec2::ONE);
        let [down, mut up] = press(HERE, true);
        up.at = Some(HERE + Vec2::new(12.0, 5.0));
        for (n, hand) in [down, up].into_iter().enumerate() {
            clicks.take(hand, false, ground, 9, n as f64);
        }
        assert_eq!(clicks.points.len(), 1);
        let two = Hand { many: true, ..down };
        for (n, hand) in [down, two, up].into_iter().enumerate() {
            clicks.take(hand, false, ground, 9, 5.0 + n as f64);
        }
        assert_eq!(clicks.points.len(), 1);
    }

    #[test]
    fn a_pole_is_read_where_the_pointer_crosses_it() {
        let ray = |from: Vec3, to: Vec3| Ray3d::new(from, Dir3::new(to - from).unwrap());
        let pole = Vec2::new(10.0, -4.0);
        let eye = Vec3::new(60.0, 40.0, 30.0);
        let up = height_on_pole(ray(eye, Vec3::new(10.0, 17.0, -4.0)), pole).unwrap();
        assert!((up - 17.0).abs() < 1e-3);
        assert_eq!(
            height_on_pole(
                ray(Vec3::new(10.0, 90.0, -4.0), Vec3::new(10.0, 0.0, -4.0)),
                pole
            ),
            None
        );
    }
}
