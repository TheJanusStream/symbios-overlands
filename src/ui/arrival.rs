//! The first minute in a world (#2075): one small line at a time, at the
//! bottom of the screen, instead of a table of keys in its middle.
//!
//! The world and its name stand alone for some seconds ([`QUIET_SECS`]).
//! Then the lines come, each gone the moment it is done, and none covers
//! more than a strip over the ground at the visitor's feet:
//!
//! - how to move,
//! - how to look around,
//! - that the world has sound, which starts silent (#378), with a button that
//!   turns it on,
//! - where the gateway is.
//!
//! A line that is not taken up leaves by itself after [`SHOW_SECS`] and is
//! not said again in this run, but for the first: somebody who has not moved
//! [`AGAIN_SECS`] after it went is told once more how to. What somebody has
//! done is remembered on this device ([`LearntHints`],
//! `prefs::MachinePrefs`), so a line is never shown to a person who has done
//! it before - whether or not the line was what taught them.
//!
//! Everything else there is to know stands in the Controls sheet, one press
//! away in the bar or on `?` ([`help_key`]).

use bevy::input::ButtonState;
use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::input::mouse::AccumulatedMouseMotion;
use bevy::input::touch::Touches;
use bevy::prelude::*;
use bevy_egui::{EguiContexts, egui};

use crate::audio_mute::AudioMuted;
use crate::pds::audio::SovereignAudioConfig;
use crate::player::{AirplanePreset, CarPreset, HelicopterPreset, HoverBoatPreset, HumanoidPreset};
use crate::state::{CurrentRoomDid, LiveRoomRecord, LocalPlayer, TravelingTo};
use crate::ui::gateway::{GatewayDismissed, GatewayPicker};
use crate::ui::toolbar::UiPanels;
use crate::ui::travel::nearest_portal_did;
use crate::world_builder::{GatewayMarker, PortalMarker};

/// How long a world stands with its name alone before the first line (s):
/// the arrival title's time (`ui::world_title`) and a breath.
const QUIET_SECS: f32 = 7.0;

/// How long a line stands that nobody takes up (s).
const SHOW_SECS: f32 = 14.0;

/// The pause between two lines (s): a line that is done leaves, and the next
/// does not jump into its place.
const PAUSE_SECS: f32 = 1.5;

/// How long after the first line left unused it is said again (s).
const AGAIN_SECS: f32 = 20.0;

/// How long a line takes to come up (s).
const FADE_IN_SECS: f32 = 0.4;

/// How far a body must have gone under its own keys to have been walked (m).
const WALKED_M: f32 = 1.0;

/// How far the pointer must have been dragged to have looked round (points).
const LOOKED_PX: f32 = 80.0;

/// The line's distance over the screen's bottom edge (points).
const LIFT: f32 = 28.0;

/// The line's text size (points).
const TEXT_SIZE: f32 = 17.0;

/// And in a window narrower than [`NARROW`], where the longest line would run
/// out at both sides.
const NARROW_TEXT_SIZE: f32 = 14.0;

/// One thing a visitor is told on arrival, in the order they are told.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Hint {
    Move,
    Look,
    Sound,
    Gateway,
}

impl Hint {
    pub const ALL: [Hint; 4] = [Hint::Move, Hint::Look, Hint::Sound, Hint::Gateway];
}

/// What the person at this device has done before, and so is not told again
/// (#2075). The device's and not an account's: a guest has no account, and
/// somebody who learnt to walk as a guest can walk when they sign in.
#[derive(
    Resource, Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize,
)]
#[serde(default)]
pub struct LearntHints {
    pub moved: bool,
    pub looked: bool,
    pub heard: bool,
    pub traveled: bool,
}

impl LearntHints {
    pub fn has(&self, hint: Hint) -> bool {
        match hint {
            Hint::Move => self.moved,
            Hint::Look => self.looked,
            Hint::Sound => self.heard,
            Hint::Gateway => self.traveled,
        }
    }

    fn learn(&mut self, hint: Hint) {
        *match hint {
            Hint::Move => &mut self.moved,
            Hint::Look => &mut self.looked,
            Hint::Sound => &mut self.heard,
            Hint::Gateway => &mut self.traveled,
        } = true;
    }
}

/// Which line stands, and which have been said: the arrival's own clock,
/// which runs only while the lines could be seen - not under a journey's
/// veil, a photo or an open Controls sheet.
#[derive(Resource, Clone, Debug, Default, PartialEq)]
pub struct ArrivalLines {
    /// The world this is the arrival in.
    world: Option<String>,
    /// Seconds until the next line may come.
    wait: f32,
    /// The line standing, and for how long it has stood.
    showing: Option<(Hint, f32)>,
    /// The lines said in this run and left alone.
    said: Vec<Hint>,
    /// How long ago the first line left unused.
    unmoved: f32,
    /// Whether the first line has had its second time: somebody who is away
    /// from the screen is not told a third.
    again: bool,
}

impl ArrivalLines {
    /// Let `dt` seconds of the arrival in `world` pass, and say which line
    /// stands now and for how long it has. `can` is whether a line is true
    /// here - a world may have no sound, or no gateway.
    fn step(
        &mut self,
        world: &str,
        dt: f32,
        learnt: &LearntHints,
        can: impl Fn(Hint) -> bool,
    ) -> Option<(Hint, f32)> {
        if self.world.as_deref() != Some(world) {
            self.world = Some(world.to_owned());
            self.wait = QUIET_SECS;
            self.showing = None;
        }
        if self.said.contains(&Hint::Move) {
            self.unmoved += dt;
            if self.unmoved >= AGAIN_SECS && self.showing.is_none() && !self.again {
                self.again = true;
                self.said.retain(|hint| *hint != Hint::Move);
                self.unmoved = 0.0;
            }
        }
        if let Some((hint, stood)) = &mut self.showing {
            *stood += dt;
            if learnt.has(*hint) || !can(*hint) {
                self.showing = None;
                self.wait = PAUSE_SECS;
            } else if *stood >= SHOW_SECS {
                self.said.push(*hint);
                if *hint == Hint::Move {
                    self.unmoved = 0.0;
                }
                self.showing = None;
                self.wait = PAUSE_SECS;
            }
        }
        if self.showing.is_none() {
            self.wait -= dt;
            if self.wait <= 0.0 {
                self.showing = Hint::ALL
                    .into_iter()
                    .find(|hint| !learnt.has(*hint) && !self.said.contains(hint) && can(*hint))
                    .map(|hint| (hint, 0.0));
            }
        }
        self.showing
    }
}

/// How the local body is moved, for the words of the first line.
type Body = (
    &'static GlobalTransform,
    Has<HumanoidPreset>,
    Has<HoverBoatPreset>,
    Has<CarPreset>,
    Has<HelicopterPreset>,
    Has<AirplanePreset>,
);

/// The first line's words for the body in hand; `None` for a body that
/// nothing moves, which has a banner of its own (`ui::modes`).
fn move_line(walks: bool, drives: bool, hovers: bool, flies: bool) -> Option<&'static str> {
    if walks {
        Some("W A S D or the arrow keys to walk")
    } else if drives {
        Some("W A S D or the arrow keys to drive")
    } else if hovers {
        Some("Space to rise, W A S D to fly")
    } else if flies {
        Some("Space to speed up, W A S D to steer")
    } else {
        None
    }
}

/// Where something lies from somebody who looks along `forward`, in words:
/// its distance and its side.
fn whereabouts(from: Vec3, forward: Vec3, to: Vec3) -> String {
    let way = Vec2::new(to.x - from.x, to.z - from.z);
    let metres = way.length();
    let ahead = Vec2::new(forward.x, forward.z).normalize_or(Vec2::NEG_Y);
    let along = way.normalize_or(ahead).dot(ahead);
    // Seen from above with +x right and +z down the page, the right hand of
    // somebody looking along `ahead` is `ahead` turned clockwise.
    let right = way.dot(Vec2::new(-ahead.y, ahead.x));
    let side = if along > 0.8 {
        "straight ahead"
    } else if along < -0.7 {
        "behind you"
    } else if right > 0.0 {
        "to your right"
    } else {
        "to your left"
    };
    format!("{metres:.0} m, {side}")
}

/// Notice what the visitor has done (#2075), with or without a line to tell
/// them: walked a step, dragged the view round, turned the sound on, met a
/// gateway. Writes [`LearntHints`] only when something is learnt, as the
/// prefs watch it.
#[allow(clippy::too_many_arguments)]
pub fn notice_what_is_done(
    keyboard: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    motion: Res<AccumulatedMouseMotion>,
    touches: Option<Res<Touches>>,
    bodies: Query<&GlobalTransform, With<LocalPlayer>>,
    muted: Res<AudioMuted>,
    picker: Option<Res<GatewayPicker>>,
    traveling: Option<Res<TravelingTo>>,
    mut learnt: ResMut<LearntHints>,
    mut was_at: Local<Option<Vec3>>,
    mut walked: Local<f32>,
    mut looked: Local<f32>,
) {
    let mut done = Vec::new();
    let at = bodies.single().ok().map(|body| body.translation());
    if let (Some(at), Some(was)) = (at, *was_at)
        && keyboard.any_pressed([
            KeyCode::KeyW,
            KeyCode::KeyA,
            KeyCode::KeyS,
            KeyCode::KeyD,
            KeyCode::ArrowUp,
            KeyCode::ArrowDown,
            KeyCode::ArrowLeft,
            KeyCode::ArrowRight,
            KeyCode::Space,
        ])
    {
        // A step of a frame, not the leap of a travel or a respawn.
        let step = Vec2::new(at.x - was.x, at.z - was.z).length();
        if step < WALKED_M {
            *walked += step;
        }
        if *walked >= WALKED_M {
            done.push(Hint::Move);
        }
    }
    *was_at = at;
    if mouse.pressed(MouseButton::Right) {
        *looked += motion.delta.length();
    }
    if let Some(touches) = touches {
        *looked += touches
            .iter()
            .map(|touch| touch.delta().length())
            .sum::<f32>();
    }
    if *looked >= LOOKED_PX {
        done.push(Hint::Look);
    }
    if !muted.0 {
        done.push(Hint::Sound);
    }
    if picker.is_some() || traveling.is_some() {
        done.push(Hint::Gateway);
    }
    for hint in done {
        if !learnt.has(hint) {
            learnt.learn(hint);
        }
    }
}

/// What keeps the arrival's line away while it is there: a journey, a
/// gateway's list, open or just put away, and a portal so near that the
/// screen says where it leads (`ui::travel::portal_prompt_ui`), in the same
/// place at the bottom.
type Busy<'w, 's> = (
    Option<Res<'w, TravelingTo>>,
    Option<Res<'w, GatewayPicker>>,
    Option<Res<'w, GatewayDismissed>>,
    Query<
        'w,
        's,
        (&'static PortalMarker, &'static GlobalTransform),
        Without<avian3d::prelude::ColliderDisabled>,
    >,
);

/// The window's width under which the gateway's line is two lines, and every
/// line in the smaller size (points).
const NARROW: f32 = 480.0;

/// Draw the arrival's line (see the module docs). In the in-game interface's
/// set, so a photo hides it, and its clock stands still meanwhile.
#[allow(clippy::too_many_arguments)]
pub fn arrival_line_ui(
    mut contexts: EguiContexts,
    room: Option<Res<CurrentRoomDid>>,
    record: Option<Res<LiveRoomRecord>>,
    bodies: Query<Body, With<LocalPlayer>>,
    cameras: Query<&GlobalTransform, crate::camera::IsWorldCamera>,
    gateways: Query<&GlobalTransform, With<GatewayMarker>>,
    learnt: Res<LearntHints>,
    panels: Res<UiPanels>,
    busy: Busy,
    touches: Option<Res<Touches>>,
    mut touched: Local<bool>,
    time: Res<Time>,
    mut muted: ResMut<AudioMuted>,
    mut lines: ResMut<ArrivalLines>,
    company: crate::life::deeds::Company,
) {
    let (Some(room), Ok((body, walks, boat, car, hovers, flies))) = (room, bodies.single()) else {
        return;
    };
    // A finger on the screen: no keys and no right button to speak of.
    *touched |= touches.is_some_and(|touches| touches.iter().next().is_some());
    let from = body.translation();
    let covered = busy.0.is_some()
        || busy.1.is_some()
        || busy.2.is_some()
        || panels.controls
        || nearest_portal_did(&busy.3, Some(&*room), from).is_some();
    if covered {
        return;
    }
    let gateway = gateways
        .iter()
        .map(GlobalTransform::translation)
        .min_by(|a, b| {
            a.distance_squared(from)
                .total_cmp(&b.distance_squared(from))
        });
    let to_move = move_line(walks, boat || car, hovers, flies).filter(|_| !*touched);
    let sounds = record.as_deref().is_some_and(|record| {
        !matches!(
            record.0.environment.ambient_audio,
            SovereignAudioConfig::None
        )
    }) || company.is_heard();
    let standing = lines.bypass_change_detection().step(
        &room.0,
        time.delta_secs(),
        &learnt,
        |hint| match hint {
            Hint::Move => to_move.is_some(),
            Hint::Look => true,
            Hint::Sound => sounds,
            Hint::Gateway => gateway.is_some() && !*touched,
        },
    );
    let Some((hint, stood)) = standing else {
        return;
    };
    let Ok(ctx) = contexts.ctx_mut() else {
        return;
    };
    let forward = cameras
        .iter()
        .next()
        .map_or(Vec3::NEG_Z, |camera| camera.forward().as_vec3());
    let theme = crate::ui::theme::current(ctx);
    let narrow = ctx.content_rect().width() < NARROW;
    let size = if narrow { NARROW_TEXT_SIZE } else { TEXT_SIZE };
    egui::Area::new(egui::Id::new("arrival-line"))
        .anchor(egui::Align2::CENTER_BOTTOM, egui::vec2(0.0, -LIFT))
        // Under every window: somebody who opens one has found their way. The
        // line with a button is on the windows' own order: egui does not
        // count the lowest as its own, and a press there also lands on
        // whatever of the world is behind it.
        .order(if hint == Hint::Sound {
            egui::Order::Middle
        } else {
            egui::Order::Background
        })
        .interactable(hint == Hint::Sound)
        .show(ctx, |ui| {
            ui.set_opacity((stood / FADE_IN_SECS).min(1.0));
            egui::Frame::popup(ui.style())
                .inner_margin(egui::Margin::symmetric(14, 8))
                .show(ui, |ui| {
                    let say = |ui: &mut egui::Ui, text: &str| {
                        ui.add(
                            egui::Label::new(
                                egui::RichText::new(text)
                                    .size(size)
                                    .color(theme.text_strong),
                            )
                            // One line, whatever the area made of it.
                            .wrap_mode(egui::TextWrapMode::Extend)
                            .selectable(false),
                        );
                    };
                    match hint {
                        Hint::Move => say(ui, to_move.unwrap_or_default()),
                        Hint::Look if *touched => say(ui, "Drag with one finger to look around"),
                        Hint::Look => say(ui, "Drag with the right mouse button to look around"),
                        Hint::Sound => {
                            ui.horizontal(|ui| {
                                say(ui, "This world has sound");
                                let on = egui::RichText::new("Turn it on").size(size);
                                if ui.button(on).clicked() {
                                    muted.0 = false;
                                }
                            });
                        }
                        Hint::Gateway => {
                            let line = |ui: &mut egui::Ui| {
                                say(ui, "Walk to the gateway to see other worlds");
                                if let Some(gateway) = gateway {
                                    ui.label(
                                        egui::RichText::new(whereabouts(from, forward, gateway))
                                            .size(size)
                                            .color(theme.text_weak),
                                    );
                                }
                            };
                            // Under each other where a phone held upright
                            // has no room for both on one line.
                            if narrow {
                                ui.vertical(line);
                            } else {
                                ui.horizontal(line);
                            }
                        }
                    }
                });
        });
    // The clock on the line is what brings the next one, and a page that
    // draws on input alone would stand still under it.
    ctx.request_repaint();
}

/// `?` opens the Controls sheet, and shuts it (#2075). The character and not
/// a key: which key carries it depends on the keyboard. Read from the
/// messages, since a "?" whose Shift is let go first never reads as released.
pub fn help_key(
    mut keys: MessageReader<KeyboardInput>,
    mut contexts: EguiContexts,
    photo: Option<Res<crate::ui::photo::PhotoMode>>,
    mut panels: ResMut<UiPanels>,
) {
    let asked = keys.read().any(|key| {
        key.state == ButtonState::Pressed
            && !key.repeat
            && matches!(&key.logical_key, Key::Character(c) if c.as_str() == "?")
    });
    if !asked || crate::ui::photo::photo_mode_hides_ui(photo.as_deref()) {
        return;
    }
    let Ok(ctx) = contexts.ctx_mut() else {
        return;
    };
    if ctx.egui_wants_keyboard_input() || crate::ui::confirm::modal_is_open(ctx) {
        return;
    }
    if panels.controls {
        panels.controls = false;
        return;
    }
    panels.controls = true;
}

/// Tell the World Editor's hour that the light on screen is not it yet
/// ([`light_note`]).
pub fn mirror_visit_light(
    mut contexts: EguiContexts,
    light: Option<Res<crate::visit_light::VisitLight>>,
) {
    if let Ok(ctx) = contexts.ctx_mut() {
        let own = light.is_some_and(|light| light.is_its_own());
        ctx.data_mut(|data| data.insert_temp(egui::Id::new("visit-light"), own));
    }
}

/// Beside the hour in the World Editor: why the light on screen is another
/// (`visit_light`). Nothing where it is not.
pub fn light_note(ui: &mut egui::Ui) {
    let own = ui.data(|data| data.get_temp::<bool>(egui::Id::new("visit-light")));
    if own == Some(true) {
        ui.small(
            "Your first look began in the morning, and the day runs on to this hour. \
             Move the hour, and the light follows at once.",
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HERE: &str = "did:plc:here";

    /// Run `secs` of the arrival, a tenth at a time, and list each line the
    /// moment it comes, with the second it came at.
    fn run(
        lines: &mut ArrivalLines,
        learnt: &mut LearntHints,
        secs: f32,
        can: impl Fn(Hint) -> bool,
        mut act: impl FnMut(f32, &mut LearntHints),
    ) -> Vec<(Hint, f32)> {
        let mut came = Vec::new();
        let mut before = None;
        for tick in 0..(secs * 10.0) as u32 {
            let at = tick as f32 / 10.0;
            act(at, learnt);
            let now = lines.step(HERE, 0.1, learnt, &can).map(|(hint, _)| hint);
            if now != before
                && let Some(hint) = now
            {
                came.push((hint, at));
            }
            before = now;
        }
        came
    }

    /// The world stands alone first, then the lines come one at a time in
    /// their order, each leaving by itself; and somebody who never moves is
    /// told once more how to: not before twenty seconds, and as soon after as
    /// the line then standing is gone.
    #[test]
    fn the_lines_come_one_at_a_time_and_the_first_comes_again() {
        let mut lines = ArrivalLines::default();
        let came = run(
            &mut lines,
            &mut LearntHints::default(),
            200.0,
            |_| true,
            |_, _| {},
        );
        let order: Vec<Hint> = came.iter().map(|(hint, _)| *hint).collect();
        assert_eq!(order[0], Hint::Move);
        assert!(came[0].1 >= QUIET_SECS - 0.2, "{came:?}");
        let moves: Vec<f32> = came
            .iter()
            .filter(|(hint, _)| *hint == Hint::Move)
            .map(|(_, at)| *at)
            .collect();
        assert_eq!(moves.len(), 2, "{came:?}");
        let since = moves[1] - (moves[0] + SHOW_SECS);
        assert!(since >= AGAIN_SECS - 0.2, "{came:?}");
        assert!(
            since <= AGAIN_SECS + SHOW_SECS + 2.0 * PAUSE_SECS,
            "{came:?}"
        );
        for other in [Hint::Look, Hint::Sound, Hint::Gateway] {
            assert_eq!(
                order.iter().filter(|hint| **hint == other).count(),
                1,
                "{came:?}"
            );
        }
    }

    /// A line goes the moment it is done and does not come back; the next
    /// waits a breath.
    #[test]
    fn a_line_is_gone_as_soon_as_it_is_done() {
        let mut lines = ArrivalLines::default();
        let mut learnt = LearntHints::default();
        let came = run(
            &mut lines,
            &mut learnt,
            60.0,
            |_| true,
            |at, learnt| {
                if at >= 9.0 {
                    learnt.moved = true;
                }
            },
        );
        assert_eq!(came[1].0, Hint::Look);
        assert!((came[1].1 - (9.0 + PAUSE_SECS)).abs() < 0.3, "{came:?}");
        assert_eq!(
            came.iter().filter(|(hint, _)| *hint == Hint::Move).count(),
            1
        );
    }

    /// Somebody who has done all of it before sees nothing, and a world
    /// without a sound or a gateway does not speak of one.
    #[test]
    fn nothing_is_said_that_is_known_or_not_so() {
        let mut knows = LearntHints {
            moved: true,
            looked: true,
            heard: true,
            traveled: true,
        };
        assert!(
            run(
                &mut ArrivalLines::default(),
                &mut knows,
                60.0,
                |_| true,
                |_, _| {}
            )
            .is_empty()
        );
        let came = run(
            &mut ArrivalLines::default(),
            &mut LearntHints::default(),
            60.0,
            |hint| matches!(hint, Hint::Move | Hint::Look),
            |_, _| {},
        );
        assert!(
            came.iter()
                .all(|(hint, _)| matches!(hint, Hint::Move | Hint::Look))
        );
    }

    /// Another world is another arrival: its name stands alone first.
    #[test]
    fn a_journey_gives_the_next_world_its_quiet_seconds() {
        let mut lines = ArrivalLines::default();
        let learnt = LearntHints::default();
        for _ in 0..100 {
            lines.step(HERE, 0.1, &learnt, |_| true);
        }
        assert!(lines.showing.is_some());
        assert_eq!(lines.step("did:plc:there", 0.1, &learnt, |_| true), None);
    }

    /// The gateway's side is the side it is seen on.
    #[test]
    fn the_gateway_is_where_the_words_say() {
        let north = Vec3::NEG_Z;
        let at = |x: f32, z: f32| whereabouts(Vec3::ZERO, north, Vec3::new(x, 0.0, z));
        assert_eq!(at(0.0, -20.0), "20 m, straight ahead");
        assert_eq!(at(12.0, 0.0), "12 m, to your right");
        assert_eq!(at(-12.0, 0.0), "12 m, to your left");
        assert_eq!(at(0.0, 9.0), "9 m, behind you");
        // Looking south, the east is on the left hand.
        assert_eq!(
            whereabouts(Vec3::ZERO, Vec3::Z, Vec3::new(5.0, 0.0, 0.0)),
            "5 m, to your left"
        );
    }

    /// Every body that can be moved is told how, and the words name keys the
    /// Controls sheet names too.
    #[test]
    fn every_moving_body_is_told_how() {
        assert!(move_line(true, false, false, false).is_some());
        assert!(move_line(false, true, false, false).is_some());
        assert!(move_line(false, false, true, false).is_some());
        assert!(move_line(false, false, false, true).is_some());
        assert_eq!(move_line(false, false, false, false), None);
    }
}
