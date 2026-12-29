//! The window for new worlds, and the bar it folds to.

use bevy::prelude::*;
use bevy_egui::{EguiContexts, egui};

use super::picks::{self, Part, Pick, Picks};
use super::walk::{Ask, said};
use super::{Exploring, Here, NewWorld, Said, key};
use crate::seeded::{Blueprint, Game};
use crate::ui::layout::UiWindow;
use crate::ui::rolling::bar::{Bar, BarAct, bar};
use crate::ui::rolling::count;
use crate::ui::rolling::grid::{self, GridAct, Tile};
use crate::ui::rolling::lines::{self, Die, Line, LineAct, Lock, LockWords, SliderAct};
use crate::ui::rolling::sketches::{NOWHERE, Sketched, Sketches, Wanted};
use crate::ui::{layout, theme};
use crate::worlds::{Light, Shot, View};

pub(crate) const TITLE: &str = "New world";

/// The place of the picked world's large pictures, after the tiles'.
const LARGE: usize = count::MOST;

/// How wide the pictures are made (pixels): a tile's, and the picked one's of
/// its place and the map of its land. The browser draws them on the thread of
/// the frames.
const SMALL_PX: usize = if cfg!(target_arch = "wasm32") {
    340
} else {
    480
};
const LARGE_PX: [usize; 2] = if cfg!(target_arch = "wasm32") {
    [420, 280]
} else {
    [640, 400]
};

/// What each slider goes between, and what it means.
const SLIDERS: [([&str; 2], &str); 5] = [
    (
        ["Wild", "Settled"],
        "How large the place is and how well it is kept",
    ),
    (
        ["Gentle", "Dramatic"],
        "How high and how steep the land stands",
    ),
    (["New", "Ancient"], "What the years did to the walls"),
    (
        ["Everyday", "Strange"],
        "How far things are from what one expects",
    ),
    (["Quiet", "Lively"], "How much moves and sounds"),
];

/// The slider that begins in the middle of its line: up to there a world is
/// an everyday one, and a slider that does nothing for its first half looks
/// broken.
const STRANGE: usize = 3;

/// Where slider `at` stands for `value` of its line.
fn stands(at: usize, value: f32) -> f32 {
    if at == STRANGE {
        (value * 2.0 - 1.0).max(0.0)
    } else {
        value
    }
}

/// What of its line slider `at` means, `stands` being where it stands.
fn means(at: usize, stands: f32) -> f32 {
    if at == STRANGE {
        0.5 + stands * 0.5
    } else {
        stands
    }
}

/// What a person did in the window this frame.
enum Act {
    Pick(usize),
    Open(usize),
    Line(Part, LineAct),
    Choose(Pick),
    Slider(usize, SliderAct),
    UnlockAll,
    KeepOwn(bool),
    Text(Blueprint),
    Roll,
    MoreLikeThis,
    Back,
    Forward,
    Page(usize),
    Show(usize),
    Walk { for_good: bool },
    Undo,
    Leave,
}

#[allow(clippy::too_many_arguments)]
pub fn new_world_ui(
    mut contexts: EguiContexts,
    mut panels: ResMut<crate::ui::toolbar::UiPanels>,
    mut chrome: layout::WindowChrome,
    mut state: ResMut<NewWorld>,
    session: Option<Res<bevy_symbios_multiuser::auth::AtprotoSession>>,
    room_did: Option<Res<crate::state::CurrentRoomDid>>,
    live: Option<Res<crate::state::LiveRoomRecord>>,
    clipboard: Res<crate::boot_params::ClipboardQueue>,
    mut toasts: ResMut<crate::notify::Toasts>,
    visit: Option<Res<crate::visit_light::VisitLight>>,
    mut settings: Option<ResMut<crate::state::LocalSettings>>,
    time: Res<Time>,
    mut was_open: Local<bool>,
) {
    let Ok(ctx) = contexts.ctx_mut() else {
        return;
    };
    let is_open = panels.new_world;
    let owns = crate::ui::toolbar::owns_current_room(session.as_deref(), room_did.as_deref());
    let (Some(session), true, true) = (session, owns, live.is_some()) else {
        // Not at home, or signed out: there is no world here to make anew.
        if is_open {
            panels.new_world = false;
        }
        *was_open = false;
        return;
    };
    let now = time.elapsed_secs_f64();
    if !is_open {
        // Closed by its cross or by Esc: whoever came from the World Editor
        // is back in it, unless they are out walking.
        let walking = state.walk.trying().is_some() || state.walk.making().is_some();
        if *was_open && !walking && state.from_editor {
            state.bypass_change_detection().from_editor = false;
            panels.world_editor = true;
        }
        *was_open = false;
        if walking {
            let state = state.bypass_change_detection();
            walking_bar(
                ctx,
                chrome.available_rect(ctx),
                state,
                &mut panels,
                &mut toasts,
                now,
            );
        }
        return;
    }
    // Nothing reads this resource's change tick; its widgets write it every
    // frame they are drawn.
    let state = state.bypass_change_detection();
    if !*was_open {
        let live = live.as_deref().map(|live| &live.0);
        state.opens(&session.did, now, live, settings.as_deref());
    }
    *was_open = true;
    state.by_day = visit.is_some_and(|visit| visit.is_its_own());

    let mut acts = Vec::new();
    let mut open = true;
    let free = chrome.available_rect(ctx);
    let (pos, size) = placed(chrome.place(UiWindow::NewWorld, ctx), free);
    let response = egui::Window::new(TITLE)
        .open(&mut open)
        .default_pos(pos)
        .default_size(size)
        .min_size(egui::vec2(660.0, 380.0).min(size))
        .max_size(free.size())
        .constrain_to(free)
        .resizable(true)
        .collapsible(false)
        .show(ctx, |ui| draw(ui, state, &clipboard, &mut acts));
    if let Some(response) = &response {
        chrome.remember(UiWindow::NewWorld, response.response.rect);
    }
    for act in acts {
        if let (Act::Show(count), Some(settings)) = (&act, &mut settings) {
            settings.new_worlds_shown = *count as u8;
        }
        done(state, act, now, &mut panels, &mut toasts);
    }
    if panels.new_world && !open {
        panels.new_world = false;
    }
    if !panels.new_world && open {
        // Folded to the bar, or done: it closed itself.
        *was_open = false;
    }
}

/// Where the window opens and how large: as it was left, and the first time
/// in the middle, as large as the screen has room for up to a size that is
/// still read at a glance.
fn placed((pos, size): (egui::Pos2, egui::Vec2), free: egui::Rect) -> (egui::Pos2, egui::Vec2) {
    let room = free.size() - egui::vec2(20.0, 20.0);
    let slot = egui::Vec2::from(UiWindow::NewWorld.slot().size);
    if size != slot {
        return (pos, size.min(room));
    }
    let size = (free.size() * 0.86).clamp(slot, egui::vec2(1560.0, 920.0));
    let size = size.min(room);
    (free.center() - size * 0.5, size)
}

/// The bar while the world picked is made and walked through.
fn walking_bar(
    ctx: &egui::Context,
    free: egui::Rect,
    state: &mut NewWorld,
    panels: &mut ResMut<crate::ui::toolbar::UiPanels>,
    toasts: &mut crate::notify::Toasts,
    now: f64,
) {
    let making = state.walk.making();
    let Some(name) = making.or(state.walk.trying()) else {
        return;
    };
    let shown = Bar {
        name,
        busy: making.map(|_| "is being made"),
        take: [
            "Use this world",
            "Stay in it. It is saved when you save it in the World Editor.",
        ],
        choose: [
            "Back to choosing",
            "Open the window with the other worlds again",
        ],
        undo: ["Undo", "Bring back your world as it was before"],
    };
    match bar(ctx, egui::Id::new("new world bar"), free, &shown) {
        Some(BarAct::Take) => taken(state, panels, toasts, now),
        Some(BarAct::Choose) => panels.new_world = true,
        Some(BarAct::Undo) => state.asked = Some(Ask::Undo),
        None => {}
    }
}

/// The world they walk through is theirs now.
fn taken(
    state: &mut NewWorld,
    panels: &mut ResMut<crate::ui::toolbar::UiPanels>,
    toasts: &mut crate::notify::Toasts,
    now: f64,
) {
    if let Some(name) = state.walk.trying() {
        toasts.success(
            format!("{name} is yours now. Save it in the World Editor to keep it."),
            now,
        );
    }
    state.walk.keep();
    if state.from_editor {
        state.from_editor = false;
        panels.world_editor = true;
    }
}

fn draw(
    ui: &mut egui::Ui,
    state: &mut NewWorld,
    clipboard: &crate::boot_params::ClipboardQueue,
    acts: &mut Vec<Act>,
) {
    let Some(exploring) = &state.exploring else {
        return;
    };
    let grid = ui.id().with("worlds");
    if tend(ui.ctx(), &mut state.sketches, exploring) {
        ui.ctx().request_repaint();
    }
    let sketches = &state.sketches;
    let here = state.here;
    let making = state.walk.making().is_some();
    let is_here = here.blueprint == Some(*exploring.rolls.open().made());
    let by_day = state.by_day && is_here;
    layout::footer(ui, "ways", |ui| {
        ui.add_space(4.0);
        footer(
            ui,
            exploring,
            state.count,
            sketches,
            here,
            &state.walk,
            acts,
        );
    });
    layout::fill_above(ui, |ui| {
        let room = ui.available_size();
        let narrow = room.x < 960.0;
        let left = if narrow { 236.0 } else { 268.0 };
        let gap = 12.0;
        let least = if narrow {
            (room.x * 0.31).max(210.0)
        } else {
            300.0
        };
        // What the tiles cannot fill for the height of the window is the
        // picked one's, as far as its picture leaves room for the rest of it.
        let beside = room.x - left - 2.0 * gap;
        let tiles_take = grid::breadth(
            exploring.rolls.open().tiles.len(),
            egui::vec2(beside - least, room.y),
        );
        let right = (beside - tiles_take).min(room.y * 0.78).max(least);
        let all = ui.available_rect_before_wrap();
        let split = [all.left() + left, all.right() - right];
        let column = |from: f32, to: f32| {
            egui::Rect::from_x_y_ranges(from..=to, all.top() + 3.0..=all.bottom())
        };
        let mut within = |rect: egui::Rect, draw: &mut dyn FnMut(&mut egui::Ui)| {
            let mut child = ui.new_child(
                egui::UiBuilder::new()
                    .max_rect(rect)
                    .layout(egui::Layout::top_down(egui::Align::Min)),
            );
            child.set_clip_rect(rect.expand(3.0).intersect(child.clip_rect()));
            draw(&mut child);
        };
        within(column(split[0] + gap, split[1] - gap), &mut |ui| {
            tiles(ui, grid, exploring, sketches, here, making, acts);
        });
        within(column(all.left(), split[0]), &mut |ui| {
            egui::ScrollArea::vertical()
                .id_salt("lines")
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    // Beside the bar that scrolls, not under it.
                    ui.set_width(left - 8.0);
                    // The edge of the first line's frame.
                    ui.add_space(2.0);
                    let made = key(exploring.rolls.open().made());
                    let light = sketches.get(&made).and_then(|shown| shown.said.light);
                    recipe(ui, exploring, light, acts);
                    own(ui, state.keeps_own, here, acts);
                    text(ui, &mut state.text, exploring, clipboard, acts);
                });
        });
        within(column(split[1], all.right()), &mut |ui| {
            egui::ScrollArea::vertical()
                .id_salt("picked")
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    ui.set_width(right - 8.0);
                    picked(ui, exploring, sketches, by_day);
                });
        });
        ui.advance_cursor_after_rect(all);
    });
    if state.opened {
        state.opened = false;
        let tile = grid::tile_id(grid, exploring.rolls.open().picked);
        ui.memory_mut(|memory| memory.request_focus(tile));
    }
    let nobodys = ui.memory(|memory| memory.focused().is_none());
    if grid::has_keyboard(ui.ctx(), grid, count::MOST) {
        keys(ui, exploring, acts);
    } else if nobodys && !acts.is_empty() {
        // A press on a button took it: the keys go on where they were.
        let tile = grid::tile_id(grid, exploring.rolls.open().picked);
        ui.memory_mut(|memory| memory.request_focus(tile));
    }
}

/// What is heard while a tile has the keyboard.
fn keys(ui: &egui::Ui, exploring: &Exploring, acts: &mut Vec<Act>) {
    ui.input(|input| {
        if input.modifiers.any() {
            return;
        }
        let can_roll = !exploring
            .picks
            .nothing_to_roll(exploring.rolls.open().made());
        if input.key_pressed(egui::Key::R) && can_roll {
            acts.push(Act::Roll);
        } else if input.key_pressed(egui::Key::M) {
            acts.push(Act::MoreLikeThis);
        } else if input.key_pressed(egui::Key::Backspace) {
            acts.push(Act::Back);
        }
        acts.extend(grid::by_number(input).map(Act::Pick));
    });
}

/// Say what is to be sketched, and in what order: the tiles, the picked one
/// first; its large pictures; and of earlier rolls what was let go of.
fn tend(ctx: &egui::Context, sketches: &mut Sketches<Said>, exploring: &Exploring) -> bool {
    let page = exploring.rolls.open();
    let small = |place: usize, made: &Blueprint| Wanted {
        key: key(made),
        place,
        job: (*made, false),
    };
    let mut wanted = vec![small(page.picked, page.made())];
    let others = page.tiles.iter().enumerate();
    wanted.extend(
        others
            .filter(|(tile, _)| *tile != page.picked)
            .map(|(tile, made)| small(tile, made)),
    );
    wanted.push(Wanted {
        key: large_key(page.made()),
        place: LARGE,
        job: (*page.made(), true),
    });
    let strip = exploring.rolls.strip();
    let at = strip.iter().position(|(.., open)| *open).unwrap_or(0);
    let near = strip.iter().enumerate();
    let near = near.filter(|(roll, _)| roll.abs_diff(at) <= 10);
    wanted.extend(near.map(|(_, (_, page, _))| small(NOWHERE, page.made())));
    sketches.tend(ctx, &wanted, |&(made, large)| {
        let shots = if large {
            let [place, map] = LARGE_PX;
            vec![
                Shot {
                    view: View::Place,
                    width: place,
                },
                Shot {
                    view: View::Map,
                    width: map,
                },
            ]
        } else {
            vec![Shot {
                view: View::Whole,
                width: SMALL_PX,
            }]
        };
        Box::pin(sketched(made, shots))
    })
}

fn large_key(made: &Blueprint) -> crate::ui::rolling::sketches::Key {
    format!("{} large", made.line()).into()
}

async fn sketched(made: Blueprint, shots: Vec<Shot>) -> Sketched<Said> {
    let mut pace = crate::pace::Pace::gently(&Default::default()).with(crate::offload::offload);
    let sketch = crate::worlds::sketch_in_steps(made, &shots, &mut pace).await;
    let said = Said {
        name: sketch.name,
        words: sketch.words,
        holds: sketch.holds,
        light: sketch.light,
    };
    let mut images = Vec::with_capacity(sketch.pictures.len());
    for picture in sketch.pictures {
        let size = [picture.width, picture.height];
        images.push(egui::ColorImage::from_rgba_unmultiplied(
            size,
            &picture.rgba,
        ));
        pace.rest().await;
    }
    (said, images)
}

fn tiles(
    ui: &mut egui::Ui,
    id: egui::Id,
    exploring: &Exploring,
    sketches: &Sketches<Said>,
    here: Here,
    making: bool,
    acts: &mut Vec<Act>,
) {
    let page = exploring.rolls.open();
    let shown: Vec<Tile<'_>> = page
        .tiles
        .iter()
        .enumerate()
        .map(|(at, made)| {
            let sketch = sketches.at(at, &key(made));
            Tile {
                name: sketch.map(|(shown, _)| shown.said.name.as_str()),
                picture: sketch.and_then(|(shown, _)| shown.pictures.first()),
                old: sketch.is_some_and(|(_, old)| old) && !exploring.rolls.is_moving(),
                mark: (here.blueprint == Some(*made)).then_some("You are here"),
            }
        })
        .collect();
    let hint = "Click to look at it, twice to walk through it";
    match grid::tiles(ui, id, &shown, page.picked, hint) {
        Some(GridAct::Pick(tile)) => acts.push(Act::Pick(tile)),
        Some(GridAct::Open(tile)) if !making => acts.push(Act::Open(tile)),
        // An open drop-down takes the press for itself.
        Some(GridAct::Leave) if !crate::ui::confirm::popup_is_open(ui.ctx()) => {
            acts.push(Act::Leave);
        }
        _ => {}
    }
}

/// The picked world: its place, its name and what is said of it, and a map of
/// its land. `by_day`: it is the one they stand in, and drawn there by day.
fn picked(ui: &mut egui::Ui, exploring: &Exploring, sketches: &Sketches<Said>, by_day: bool) {
    let page = exploring.rolls.open();
    let made = page.made();
    let small = sketches.at(page.picked, &key(made));
    let large = sketches.at(LARGE, &large_key(made));
    let moving = exploring.rolls.is_moving();
    let wide = ui.available_width();
    let frame = |ui: &mut egui::Ui, size: egui::Vec2, texture, old: bool| {
        let (rect, response) = ui.allocate_exact_size(size, egui::Sense::hover());
        grid::picture(ui, rect, texture, old && !moving);
        if texture.is_none() {
            grid::coming(ui, rect);
        }
        response
    };
    let large_picture = |at: usize| large.and_then(|(shown, _)| shown.pictures.get(at));
    let large_is_old = large.is_some_and(|(_, old)| old);
    // The sooner there of the two says what it is.
    let words = large
        .filter(|(_, old)| !old)
        .or(small)
        .map(|(shown, _)| &shown.said);
    let in_berlin = made.berlin().is_some();
    let place = egui::vec2(wide, wide * grid::SHAPE);
    frame(ui, place, large_picture(0), large_is_old);
    ui.add_space(4.0);
    let theme = theme::current(ui.ctx());
    if let Some(said) = words {
        let name = egui::RichText::new(&said.name)
            .heading()
            .color(theme.text_strong);
        ui.add(egui::Label::new(name).wrap());
        ui.add(egui::Label::new(sentence(&said.words)).wrap());
        // They stand in the sun and read of the moon.
        if by_day && matches!(said.light, Some(Light::Dusk | Light::Moon)) {
            let now = "You see it by day for now, as every first visit does.";
            ui.add(egui::Label::new(egui::RichText::new(now).color(theme.text_weak)).wrap());
        }
        ui.add_space(6.0);
    }
    let holds = words.map_or(&[][..], |said| &said.holds);
    let holds = |ui: &mut egui::Ui| {
        for thing in holds {
            // Beside the map a line breaks before a number, not behind it.
            let thing = thing.replace(" m high", "\u{a0}m\u{a0}high");
            let thing = egui::RichText::new(thing).color(theme.text_weak);
            ui.add(egui::Label::new(thing).wrap());
        }
    };
    if !in_berlin {
        let map = large_picture(1);
        let hover = "The land from above. The arrow is where you arrive, and where you look.";
        let under = ui.available_height();
        let square = egui::Vec2::splat;
        if under >= wide + 80.0 {
            holds(ui);
            ui.add_space(6.0);
            frame(ui, square(wide), map, large_is_old).on_hover_text(hover);
        } else {
            // On a lower window what is in it stands beside the map.
            let fits = under.clamp(wide * 0.4, wide * 0.62);
            ui.horizontal_top(|ui| {
                frame(ui, square(fits), map, large_is_old).on_hover_text(hover);
                ui.vertical(holds);
            });
        }
    } else {
        holds(ui);
    }
}

/// The lines of a sketch as sentences: a new one where a line begins one.
fn sentence(words: &[String]) -> String {
    let mut sentence = String::new();
    for words in words {
        let begins = words.chars().next().is_some_and(char::is_uppercase);
        if !sentence.is_empty() {
            sentence.push_str(if begins { ". " } else { ", " });
        }
        sentence.push_str(words);
    }
    if !sentence.is_empty() {
        sentence.push('.');
    }
    sentence
}

/// What the picked world is made of.
fn recipe(ui: &mut egui::Ui, exploring: &Exploring, light: Option<Light>, acts: &mut Vec<Act>) {
    let made = exploring.rolls.open().made();
    let picks = &exploring.picks;
    ui.spacing_mut().item_spacing.y = 4.0;
    let parts: &[Part] = match made {
        Blueprint::Own(_) => &Part::OWN,
        Blueprint::Berlin(_) => &Part::BERLIN,
    };
    for &part in parts {
        part_line(ui, part, made, light, picks, acts);
    }
    if let Blueprint::Own(recipe) = made {
        ui.add_space(4.0);
        let values = recipe.sliders.values();
        for (at, (ends, about)) in SLIDERS.into_iter().enumerate() {
            let locked = picks.holds.sliders[at];
            if let Some(act) = lines::slider(ui, ends, about, stands(at, values[at]), locked) {
                acts.push(Act::Slider(at, act));
            }
        }
    }
    ui.horizontal(|ui| {
        let weak = theme::current(ui.ctx()).text_weak;
        let note = egui::RichText::new("A locked line stays when you roll.").small();
        ui.label(note.color(weak));
        if picks.anything_locked() {
            let all = ui.small_button("Unlock all");
            if all.on_hover_text("Let a roll change every line").clicked() {
                acts.push(Act::UnlockAll);
            }
        }
    });
}

fn part_line(
    ui: &mut egui::Ui,
    part: Part,
    made: &Blueprint,
    light: Option<Light>,
    picks: &Picks,
    acts: &mut Vec<Act>,
) {
    let drawn = picks::value(part, made);
    // Deep in a gorge a low sun would never be seen: there it stands higher.
    let risen = light
        .map(Light::label)
        .filter(|light| part == Part::Sky && *light != drawn);
    let value = risen.unwrap_or(drawn);
    let lock = picks.lock(part);
    let what = value.to_lowercase();
    let (about, words) = match part {
        Part::Ground => (
            "A land made for this world, or a square of the real city",
            two_states("A roll may be either.", "Every roll keeps this ground."),
        ),
        Part::Borough => (
            "Where in Berlin the square lies",
            LockWords {
                open: "A roll goes anywhere in the city.".into(),
                kind: Some(format!("Rolls stay in {value}, each on another square.")),
                exact: "Rolls stay on exactly this square.".into(),
            },
        ),
        Part::Land => ("The shape of the land", three_states("land", &what)),
        Part::Place => ("What people built there", three_states("place", &what)),
        Part::Climate => (
            "What grows there and the colours of the ground",
            three_states("climate", &what),
        ),
        Part::Style => (
            "How its people build",
            two_states(
                "A roll draws another style.",
                "Every roll keeps this style.",
            ),
        ),
        Part::Sky => (
            "The hour, the light and the weather",
            two_states("A roll draws another sky.", "Every roll keeps this sky."),
        ),
        Part::Life => (
            "What is heard and what moves about. The die beside it rolls others.",
            two_states("A roll draws it anew.", "Every roll keeps it as it is."),
        ),
        Part::Game => (
            "What there is to play there. Where the land has no room for it, it gets another game",
            if picks::is_picked(Pick::Game(Game::None), made) {
                LockWords {
                    open: "A roll may bring one.".into(),
                    kind: Some("Every roll is a world without a game.".into()),
                    exact: "Every roll is a world without a game.".into(),
                }
            } else {
                three_states("game", &what)
            },
        ),
    };
    let rolls = match (part, lock) {
        (Part::Borough, Lock::Kind) => format!("Roll another square in {value}"),
        (_, Lock::Kind) => format!("Roll another {what}, all else stays"),
        _ => format!(
            "Roll another {}, all else stays",
            part.name().to_lowercase()
        ),
    };
    let die = match (part, lock) {
        (Part::Ground, _) => Die::None,
        (_, Lock::Exact) => Die::Stuck("It is locked. Open its lock to roll it."),
        (Part::Life, _) => Die::Rolls("Roll what moves and sounds, all else stays"),
        _ => Die::Rolls(&rolls),
    };
    let options = std::cell::OnceCell::new();
    let choices = || {
        let options = options.get_or_init(|| picks.options(part, made));
        let mut choices: Vec<_> = options.iter().map(|(_, choice)| choice.clone()).collect();
        for choice in &mut choices {
            if risen.is_some() && choice.label == drawn {
                choice.blocked = true;
                choice.note = Some("The land here hides so low a sun".into());
            }
        }
        choices
    };
    let is_picked = |pick: Pick| picks::is_picked(pick, made);
    let line = Line {
        name: part.name(),
        about,
        value,
        die,
        lock,
        words,
    };
    let choices: Option<&dyn Fn() -> Vec<lines::Choice>> = match part {
        Part::Life => None,
        _ => Some(&choices),
    };
    let act = lines::line(ui, &line, choices);
    match act {
        Some(LineAct::Choose(at)) => {
            if let Some((pick, _)) = options.get().and_then(|options| options.get(at))
                && !is_picked(*pick)
            {
                acts.push(Act::Choose(*pick));
            }
        }
        Some(act) => acts.push(Act::Line(part, act)),
        None => {}
    }
}

fn two_states(open: &str, exact: &str) -> LockWords {
    LockWords {
        open: open.into(),
        kind: None,
        exact: exact.into(),
    }
}

fn three_states(of: &str, value: &str) -> LockWords {
    LockWords {
        open: format!("A roll draws another {of}."),
        kind: Some(format!(
            "Every roll has a {of} like this ({value}), laid out anew."
        )),
        exact: format!("Every roll keeps exactly this {of}."),
    }
}

/// The lock on what the owner placed, and how much that is.
fn own(ui: &mut egui::Ui, keeps: bool, here: Here, acts: &mut Vec<Act>) {
    ui.add_space(2.0);
    ui.separator();
    let weak = theme::current(ui.ctx()).text_weak;
    let small = |ui: &mut egui::Ui, text: String| {
        ui.add(egui::Label::new(egui::RichText::new(text).small().color(weak)).wrap());
    };
    let crate::pds::Owners {
        things,
        shapes,
        unread,
    } = here.own;
    let count = said(things.unwrap_or(0), shapes);
    let unread_note = (unread > 0).then(|| {
        format!(
            "{unread} {} of yours cannot come along: a newer version of the game made {}.",
            crate::text::plural(unread, "thing", "things"),
            crate::text::plural(unread, "it", "them"),
        )
    });
    if things == Some(0) && shapes == 0 {
        small(
            ui,
            unread_note.unwrap_or_else(|| {
                "What you place yourself can come along into a new world. There is nothing yet."
                    .into()
            }),
        );
        return;
    }
    let mut on = keeps;
    let tick = ui.checkbox(&mut on, "Keep what I placed myself");
    let hover = "It comes along and stands where it stood, on the new ground. What you moved or \
                 changed of the old world's own things goes with it.";
    if tick.on_hover_text(hover).changed() {
        acts.push(Act::KeepOwn(on));
    }
    if let Some(note) = unread_note {
        small(ui, note);
    }
    let note = match (things, shapes, keeps) {
        (None, 0, _) => "This world is from before it could tell what you placed.".into(),
        (None, _, true) => format!(
            "Keeps {count} of yours. The world is from before it could tell which things are."
        ),
        (_, _, true) => format!("Keeps {count} of yours."),
        (_, _, false) => format!("Leaves {count} of yours behind. Undo brings them back."),
    };
    small(ui, note);
}

/// The recipe as a line of text, for those who like it.
fn text(
    ui: &mut egui::Ui,
    text: &mut Option<(String, Option<String>)>,
    exploring: &Exploring,
    clipboard: &crate::boot_params::ClipboardQueue,
    acts: &mut Vec<Act>,
) {
    let line = exploring.rolls.open().made().line();
    let Some((typed, wrong)) = text else {
        let show = ui.small_button("Recipe as text");
        if show
            .on_hover_text("A line that says all of this world, to keep or to pass on")
            .clicked()
        {
            *text = Some((line, None));
        }
        return;
    };
    let field = crate::ui::affordances::text_edit(
        ui,
        egui::TextEdit::singleline(typed)
            .font(egui::TextStyle::Monospace)
            .desired_width(f32::INFINITY),
    );
    let entered = field.lost_focus() && ui.input(|input| input.key_pressed(egui::Key::Enter));
    if field.changed() {
        *wrong = None;
    }
    let mut asked = entered;
    let mut hide = false;
    let is_new = typed.trim() != line;
    ui.horizontal(|ui| {
        if is_new && ui.small_button("Show it").clicked() {
            asked = true;
        }
        if !is_new && ui.small_button("Copy").clicked() {
            clipboard.copy(&line, "Copied the recipe");
        }
        hide = ui.small_button("Hide").clicked();
    });
    if asked && is_new {
        match Blueprint::read(typed) {
            Ok(made) => acts.push(Act::Text(made)),
            Err(why) => *wrong = Some(why),
        }
    }
    if let Some(why) = wrong {
        let color = theme::current(ui.ctx()).status.error;
        let why = egui::RichText::new(format!("That is no recipe: {why}"));
        ui.add(egui::Label::new(why.small().color(color)).wrap());
    } else if is_new && !field.has_focus() && !asked {
        // Another world was picked meanwhile: the line is that one's.
        *typed = line;
    }
    if hide {
        *text = None;
    }
}

fn footer(
    ui: &mut egui::Ui,
    exploring: &Exploring,
    count: usize,
    sketches: &Sketches<Said>,
    here: Here,
    walk: &super::walk::Walking,
    acts: &mut Vec<Act>,
) {
    let made = *exploring.rolls.open().made();
    let making = walk.making().is_some();
    let is_here = here.blueprint == Some(made);
    let stuck = exploring.picks.nothing_to_roll(&made);
    let brief = ui.available_width() < 900.0;
    ui.horizontal(|ui| {
        let high = 40.0;
        ui.set_height(high);
        let row = ui.max_rect().y_range();
        if step_button(ui, false, exploring.rolls.has_back()).clicked() {
            acts.push(Act::Back);
        }
        if step_button(ui, true, exploring.rolls.has_forward()).clicked() {
            acts.push(Act::Forward);
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let theme = theme::current(ui.ctx());
            let to_use = !making && (!is_here || walk.trying().is_some());
            let label = egui::RichText::new("Use this world");
            let button = if to_use {
                egui::Button::new(label.color(theme.accent_fill_text)).fill(theme.accent_fill)
            } else {
                egui::Button::new(label)
            };
            let used = ui
                .add_enabled(to_use, button)
                .on_hover_text(
                    "Make it your world. It is saved when you save it in the World Editor.",
                )
                .on_disabled_hover_text("It is your world already");
            if used.clicked() {
                acts.push(Act::Walk { for_good: true });
            }
            let walked = ui
                .add_enabled(!making && !is_here, egui::Button::new("Walk through it"))
                .on_hover_text("Look round in it. You can go on choosing after. (Enter)")
                .on_disabled_hover_text("You are in it now");
            if walked.clicked() {
                acts.push(Act::Walk { for_good: false });
            }
            if walk.trying().is_some() {
                let undo = ui.button("Undo the walk");
                if undo
                    .on_hover_text("Bring back your world as it was before")
                    .clicked()
                {
                    acts.push(Act::Undo);
                }
            }
            ui.separator();
            let more = ui.button("More like this").on_hover_text(
                "Others with this land, place, style and climate, each laid out anew (M)",
            );
            if more.clicked() {
                acts.push(Act::MoreLikeThis);
            }
            let again = ui
                .add_enabled(!stuck, egui::Button::new("Roll again"))
                .on_hover_text("New worlds with what you locked (R)")
                .on_disabled_hover_text("Everything is locked. Open a lock to roll something new.");
            if again.clicked() {
                acts.push(Act::Roll);
            }
            acts.extend(count::chooser(ui, count, "worlds", brief).map(Act::Show));
            ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                let strip = exploring.rolls.strip();
                if strip.len() < 2 {
                    return;
                }
                let shown: Vec<_> = strip
                    .iter()
                    .map(|(_, page, open)| {
                        let sketch = sketches.get(&key(page.made()));
                        let name = sketch.map(|shown| shown.said.name.as_str());
                        (sketch.and_then(|shown| shown.pictures.first()), name, *open)
                    })
                    .collect();
                // All the height of the row, which a layout of buttons keeps
                // to itself.
                let room = ui.available_rect_before_wrap().x_range();
                let room = egui::Rect::from_x_y_ranges(room, row);
                let mut child = ui.new_child(
                    egui::UiBuilder::new()
                        .max_rect(room)
                        .layout(egui::Layout::top_down(egui::Align::Min)),
                );
                if let Some(roll) = grid::strip(&mut child, &shown, high) {
                    acts.push(Act::Page(strip[roll].0));
                }
            });
        });
    });
}

/// An arrow back or forward through all that was shown. The window for new
/// avatars has the same two.
pub(crate) fn step_button(ui: &mut egui::Ui, forward: bool, enabled: bool) -> egui::Response {
    let (label, hover, why) = if forward {
        (
            "Forward",
            "Forward to what came after",
            "This is the newest",
        )
    } else {
        (
            "Back",
            "Back to what was here a moment ago (Backspace)",
            "This is where you began",
        )
    };
    let button = egui::Button::new("").min_size(egui::vec2(28.0, 26.0));
    let response = ui.add_enabled(enabled, button).on_disabled_hover_text(why);
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, enabled, label));
    let color = if enabled {
        ui.style().interact(&response).fg_stroke.color
    } else {
        theme::current(ui.ctx()).text_faint
    };
    let way = if forward { 1.0 } else { -1.0 };
    let middle = response.rect.center();
    let points = [[-3.0, -5.0], [3.0, 0.0], [-3.0, 5.0]];
    let points = points.map(|[x, y]| middle + egui::vec2(x * way, y));
    ui.painter()
        .line(points.to_vec(), egui::Stroke::new(2.0, color));
    response.on_hover_text(hover)
}

/// Do what a person asked for.
fn done(
    state: &mut NewWorld,
    act: Act,
    now: f64,
    panels: &mut ResMut<crate::ui::toolbar::UiPanels>,
    toasts: &mut crate::notify::Toasts,
) {
    let Some(exploring) = &mut state.exploring else {
        return;
    };
    let Exploring {
        rolls, picks, dice, ..
    } = exploring;
    let made = *rolls.open().made();
    match act {
        Act::Pick(tile) => {
            if tile < rolls.open().tiles.len() && tile != rolls.open().picked {
                rolls.pick(tile);
                state.sketches.clear(LARGE..LARGE + 1);
            }
        }
        Act::Open(tile) => {
            rolls.pick(tile);
            picks.look_at(rolls.open().made());
            return walk(state, false, panels, toasts, now);
        }
        Act::Line(part, LineAct::Roll) => rolls.change(picks.reroll(part, &made, dice)),
        Act::Line(part, LineAct::Lock(lock)) => picks.set_lock(part, lock),
        Act::Line(_, LineAct::Choose(_)) => {}
        Act::Choose(pick) => rolls.change(picks.choose(pick, &made, dice)),
        Act::Slider(at, SliderAct::Lock(lock)) => picks.holds.sliders[at] = lock != Lock::Open,
        Act::Slider(at, SliderAct::Moves(to) | SliderAct::Stands(to)) => {
            if let Blueprint::Own(mut recipe) = made {
                *recipe.sliders.values_mut()[at] = means(at, to);
                picks.holds.sliders[at] = true;
                rolls.change_on(crate::seeded::Sliders::NAMES[at], Blueprint::Own(recipe));
            }
            if matches!(act, Act::Slider(_, SliderAct::Stands(_))) {
                rolls.settle();
            }
        }
        Act::UnlockAll => picks.unlock_all(),
        Act::KeepOwn(on) => state.keeps_own = on,
        Act::Text(made) => rolls.change(made),
        Act::Roll | Act::MoreLikeThis => {
            let alike = matches!(act, Act::MoreLikeThis);
            rolls.roll(picks.roll(&made, alike, state.count, dice), alike);
            state.sketches.clear(0..LARGE + 1);
        }
        Act::Back | Act::Forward | Act::Page(_) => {
            match act {
                Act::Back => rolls.back(),
                Act::Forward => rolls.forward(),
                Act::Page(page) => rolls.go(page),
                _ => {}
            }
            state.sketches.clear(0..LARGE + 1);
        }
        Act::Show(count) => state.count = count,
        Act::Walk { for_good } => return walk(state, for_good, panels, toasts, now),
        Act::Undo => {
            state.asked = Some(Ask::Undo);
            return;
        }
        Act::Leave => {
            panels.new_world = false;
            return;
        }
    }
    picks.look_at(rolls.open().made());
    state.fill();
}

/// Into the picked world: to look round, or for good.
fn walk(
    state: &mut NewWorld,
    for_good: bool,
    panels: &mut ResMut<crate::ui::toolbar::UiPanels>,
    toasts: &mut crate::notify::Toasts,
    now: f64,
) {
    let Some(exploring) = &state.exploring else {
        return;
    };
    let page = exploring.rolls.open();
    let blueprint = *page.made();
    panels.new_world = false;
    if state.here.blueprint == Some(blueprint) {
        if for_good {
            taken(state, panels, toasts, now);
        }
        return;
    }
    let sketch = state.sketches.at(page.picked, &key(&blueprint));
    let name = sketch.map_or("Your new world", |(shown, _)| shown.said.name.as_str());
    state.asked = Some(Ask::Walk {
        blueprint,
        name: name.to_owned(),
        for_good,
    });
    if for_good && state.from_editor {
        state.from_editor = false;
        panels.world_editor = true;
    }
}

#[cfg(test)]
mod tests {
    use super::super::TILES;
    use super::*;
    use crate::ui::rolling::Dice;
    use crate::ui::rolling::history::Rolls;
    use bevy::tasks::AsyncComputeTaskPool;
    use std::time::Instant;

    /// How long somebody waits for the first model, for all six and for the
    /// large pictures of the one that is picked. Run it alone:
    /// `cargo test --profile test-release --lib how_long_until -- --ignored --nocapture`.
    #[test]
    #[ignore = "a measurement"]
    fn how_long_until_six_are_there() {
        AsyncComputeTaskPool::get_or_init(Default::default);
        let ctx = egui::Context::default();
        for seed in 0..8 {
            let from = Blueprint::for_seed(seed);
            let picks = Picks::new(&from);
            let mut dice = Dice::shaken(1.0, seed);
            let begun = Instant::now();
            let rolls = Rolls::new(picks.roll(&from, false, TILES, &mut dice));
            let rolled = begun.elapsed();
            let exploring = Exploring {
                did: String::new(),
                rolls,
                picks,
                dice,
            };
            let mut sketches = Sketches::default();
            let (mut first, mut six) = (None, None);
            let mut more = true;
            while more {
                more = tend(&ctx, &mut sketches, &exploring);
                let page = exploring.rolls.open();
                let there = page
                    .tiles
                    .iter()
                    .filter(|one| sketches.get(&key(one)).is_some());
                let there = there.count();
                if there > 0 {
                    first.get_or_insert(begun.elapsed());
                }
                if there == TILES {
                    six.get_or_insert(begun.elapsed());
                }
                std::thread::sleep(std::time::Duration::from_millis(8));
            }
            println!(
                "roll {rolled:?}, first {first:?}, six {six:?}, large {:?}",
                begun.elapsed()
            );
        }
    }

    /// The window's inside drawn on a screen this large, and where its tiles
    /// are.
    fn tiles_on(ctx: &egui::Context, state: &mut NewWorld, size: egui::Vec2) -> Vec<egui::Rect> {
        use crate::ui::headless::Headless;
        let mut grid = egui::Id::NULL;
        // The footer has its height after a few frames.
        for _ in 0..5 {
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, size)),
                ..Default::default()
            };
            let _ = ctx.run_headless(input, |ui| {
                grid = ui.id().with("worlds");
                draw(ui, state, &Default::default(), &mut Vec::new());
            });
        }
        (0..count::MOST)
            .map_while(|tile| Some(ctx.read_response(grid::tile_id(grid, tile))?.rect))
            .collect()
    }

    /// Whatever number of them somebody likes to see, all are there, clear of
    /// the footer, in a small window as in a large one, and the fewer the
    /// larger.
    #[test]
    fn every_number_of_worlds_has_its_room() {
        AsyncComputeTaskPool::get_or_init(Default::default);
        for size in [[660.0, 380.0], [1000.0, 640.0], [1560.0, 920.0]] {
            let size = egui::Vec2::from(size);
            let mut wide = f32::INFINITY;
            for count in count::COUNTS {
                let mut state = NewWorld {
                    count,
                    ..Default::default()
                };
                state.opens("did:plc:me", 1.0, None, None);
                let tiles = tiles_on(&egui::Context::default(), &mut state, size);
                assert_eq!(tiles.len(), count, "on {size}");
                let within =
                    egui::Rect::from_min_size(egui::Pos2::ZERO, size - egui::vec2(0.0, 40.0));
                for (at, tile) in tiles.iter().enumerate() {
                    assert!(
                        within.contains_rect(*tile),
                        "{at} of {count} on {size}: {tile}"
                    );
                    let mut before = tiles[..at].iter();
                    assert!(!before.any(|other| other.intersects(*tile)));
                }
                assert!(tiles[0].width() <= wide, "{count} on {size}");
                wide = tiles[0].width();
            }
        }
    }

    /// The number is remembered, fewer keep the one that is picked, and more
    /// bring back what was there; a roll and an earlier page have the number
    /// too.
    #[test]
    fn as_many_worlds_as_one_likes() {
        use bevy::ecs::system::RunSystemOnce;
        let mut world = World::new();
        world.init_resource::<crate::ui::toolbar::UiPanels>();
        let ran = world.run_system_once(likes_another_number);
        ran.expect("it runs");
    }

    fn likes_another_number(mut panels: ResMut<crate::ui::toolbar::UiPanels>) {
        let mut toasts = crate::notify::Toasts::default();
        let settings = crate::state::LocalSettings {
            new_worlds_shown: 12,
            ..Default::default()
        };
        let mut state = NewWorld::default();
        state.opens("did:plc:me", 1.0, None, Some(&settings));
        let mut act = |state: &mut NewWorld, act: Act| {
            done(state, act, 1.0, &mut panels, &mut toasts);
            state
                .exploring
                .as_ref()
                .expect("there")
                .rolls
                .open()
                .clone()
        };
        let all = act(&mut state, Act::Pick(11));
        assert_eq!((all.tiles.len(), all.picked), (12, 11));
        let few = act(&mut state, Act::Show(4));
        assert_eq!((few.tiles.len(), few.made()), (4, all.made()));
        let again = act(&mut state, Act::Show(12));
        assert_eq!(again.made(), all.made());
        assert!(all.tiles.iter().all(|one| again.tiles.contains(one)));
        assert_eq!(act(&mut state, Act::Roll).tiles.len(), 12);
        let alike = act(&mut state, Act::MoreLikeThis);
        let more = act(&mut state, Act::Show(24));
        assert_eq!(more.tiles.len(), 24);
        let (theme, tiles) = (alike.made().scene().theme, &more.tiles);
        assert!(tiles.iter().all(|one| one.scene().theme == theme));
        act(&mut state, Act::Back);
        assert_eq!(act(&mut state, Act::Back).tiles.len(), 24);
    }

    /// A world of the Catalogue's is the one the window opens on, though its
    /// owner stands in another.
    #[test]
    fn a_world_of_the_catalogue_is_the_picked_one() {
        let home = crate::worlds::build_room(7, "did:plc:me");
        let other = Blueprint::Own(crate::seeded::Recipe::for_seed(151));
        let mut world = World::new();
        world.init_resource::<crate::ui::toolbar::UiPanels>();
        let mut panels = world.resource_mut::<crate::ui::toolbar::UiPanels>();
        let mut state = NewWorld::default();
        let mut opened = |state: &mut NewWorld, on: Option<Blueprint>| {
            if let Some(on) = on {
                state.open_on(on, &mut panels);
            }
            state.opens("did:plc:me", 1.0, Some(&home), None);
            *state.exploring.as_ref().expect("there").rolls.open().made()
        };
        assert_eq!(opened(&mut state, Some(other)), other);
        assert_ne!(opened(&mut state, None), other, "next time it is home");
        assert_eq!(opened(&mut state, Some(other)), other);
    }

    /// Every slider has its whole length: what it is put to is where it
    /// stands, and the strange one begins where a world is an everyday one.
    #[test]
    fn a_slider_stands_where_it_is_put() {
        for (at, slider) in SLIDERS.iter().enumerate() {
            for put in [0.0, 0.25, 1.0] {
                assert_eq!(stands(at, means(at, put)), put, "{:?}", slider.0);
            }
        }
        assert_eq!(SLIDERS[STRANGE].0[1], "Strange");
        assert_eq!((stands(STRANGE, 0.2), means(STRANGE, 0.0)), (0.0, 0.5));
    }

    #[test]
    fn a_new_sentence_begins_with_a_capital() {
        let words = ["A farm".to_owned(), "by a lake".into(), "At noon".into()];
        assert_eq!(sentence(&words), "A farm, by a lake. At noon.");
    }
}
