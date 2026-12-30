//! The window for new avatars, and the bar it folds to.

use bevy::platform::time::Instant;
use bevy::prelude::*;
use bevy_egui::{EguiContexts, egui};

use super::picks::{self, Pick, Picks};
use super::wear::{Ask, Mine, Wearing};
use super::{Candidate, Exploring, NewAvatar, Pictures, Searching, Viewed};
use crate::figure_studio::{Figure, FigureStudio, LARGE, Look as LookFrom, SMALL, Sitter, Ticket};
use crate::pds::avatar::looks::{self, Look, Offers, Search};
use crate::seeded::avatar::breed::capital;
use crate::seeded::{AvatarKind, AvatarLine, AvatarPart, AvatarRecipe, ChassisFamily};
use crate::ui::layout::UiWindow;
use crate::ui::new_world::step_button;
use crate::ui::rolling::bar::{Bar, BarAct, bar};
use crate::ui::rolling::columns::{self, Part};
use crate::ui::rolling::count;
use crate::ui::rolling::grid::{self, GridAct, Tile};
use crate::ui::rolling::lines::{self, Choice, Die, Line, LineAct, Lock, LockWords, SliderAct};
use crate::ui::{layout, theme};

pub(crate) const TITLE: &str = "New avatar";

/// How high a small figure is for its width, and the large one.
const UPRIGHT: f32 = SMALL.1 as f32 / SMALL.0 as f32;
const LARGE_SHAPE: f32 = LARGE.1 as f32 / LARGE.0 as f32;

/// How wide a small figure is at least on a narrow screen (points).
const LEAST_TILE: f32 = 100.0;

/// How much of a frame goes into finding what was chosen, and into gathering
/// what there is to choose (ms).
const FOR_A_CHOICE: f32 = 6.0;
const FOR_THE_LISTS: f32 = 2.5;

/// How many kinds' lists are kept.
const LISTS_KEPT: usize = 6;

/// What a person did in the window this frame.
enum Act {
    Pick(usize),
    Open(usize),
    Line(AvatarLine, LineAct),
    Choose(AvatarLine, Pick),
    Slider(AvatarLine, SliderAct),
    UnlockAll,
    KeepOwn(bool),
    Text(AvatarRecipe),
    Roll,
    MoreLikeThis,
    Back,
    Forward,
    Page(usize),
    Show(usize),
    Wear { for_good: bool },
    Undo,
    Leave,
}

#[allow(clippy::too_many_arguments)]
pub fn new_avatar_ui(
    mut contexts: EguiContexts,
    mut panels: ResMut<crate::ui::toolbar::UiPanels>,
    mut chrome: layout::WindowChrome,
    mut state: ResMut<NewAvatar>,
    studio: Option<ResMut<FigureStudio>>,
    session: Option<Res<bevy_symbios_multiuser::auth::AtprotoSession>>,
    live: Option<Res<crate::state::LiveAvatarRecord>>,
    mut settings: Option<ResMut<crate::state::LocalSettings>>,
    clipboard: Res<crate::boot_params::ClipboardQueue>,
    mut toasts: ResMut<crate::notify::Toasts>,
    time: Res<Time>,
    mut was_open: Local<bool>,
) {
    let Ok(ctx) = contexts.ctx_mut() else {
        return;
    };
    let is_open = panels.new_avatar;
    let (Some(session), Some(live), Some(mut studio)) = (session, live, studio) else {
        if is_open {
            panels.new_avatar = false;
        }
        *was_open = false;
        return;
    };
    let now = time.elapsed_secs_f64();
    if !is_open {
        // Closed by its cross or by Esc: whoever came from the Avatar editor is
        // back in it, unless they are trying something on.
        let trying = state.wear.trying().is_some() || state.wear.making().is_some();
        if *was_open && !trying {
            back_to_the_editor(state.bypass_change_detection(), &mut panels);
        }
        *was_open = false;
        if trying {
            let state = state.bypass_change_detection();
            let free = chrome.available_rect(ctx);
            trying_bar(ctx, free, state, &mut panels, &mut toasts, now);
        }
        return;
    }
    // Nothing reads this resource's change tick; its widgets write it every
    // frame they are drawn.
    let state = state.bypass_change_detection();
    if !*was_open {
        state.opened = true;
        state.pictures.open_for = 0;
        // From then on [`super::follow_new_avatar`] keeps it.
        let salt = crate::seeded::fnv1a_64(&session.did);
        if let Some(settings) = &settings {
            state.worn.remember(settings);
            state.count = count::nearest(settings.new_avatars_shown);
        }
        state.worn.read(&live.0, salt);
        state.explore(&session.did, now);
        state.fill();
    }
    *was_open = true;
    go_on(state, time.delta_secs());

    let mut acts = Vec::new();
    let mut open = true;
    let free = chrome.available_rect(ctx);
    let (pos, size) = placed(chrome.place(UiWindow::NewAvatar, ctx), free);
    let response = egui::Window::new(TITLE)
        .open(&mut open)
        .default_pos(pos)
        .default_size(size)
        .min_size(egui::vec2(660.0, 380.0).min(size))
        .max_size(free.size())
        .constrain_to(free)
        .resizable(true)
        .collapsible(false)
        .show(ctx, |ui| {
            draw(ui, state, &mut studio, &clipboard, &mut acts)
        });
    if let Some(response) = &response {
        chrome.remember(UiWindow::NewAvatar, response.response.rect);
    }
    for act in acts {
        if let (Act::Show(count), Some(settings)) = (&act, &mut settings) {
            settings.new_avatars_shown = *count as u8;
        }
        done(state, act, now, &studio, &mut panels, &mut toasts);
    }
    if panels.new_avatar && !open {
        panels.new_avatar = false;
    }
    if !panels.new_avatar && open {
        // Folded to the bar, or done: it closed itself.
        *was_open = false;
    }
}

/// Where the window opens and how large: as it was left, and the first time in
/// the middle, as large as the screen has room for up to a size that is still
/// read at a glance.
fn placed((pos, size): (egui::Pos2, egui::Vec2), free: egui::Rect) -> (egui::Pos2, egui::Vec2) {
    let room = free.size() - egui::vec2(20.0, 20.0);
    let slot = egui::Vec2::from(UiWindow::NewAvatar.slot().size);
    if size != slot {
        return (pos, size.min(room));
    }
    let size = (free.size() * 0.88).clamp(slot, egui::vec2(1500.0, 940.0));
    let size = size.min(room);
    (free.center() - size * 0.5, size)
}

fn back_to_the_editor(state: &mut NewAvatar, panels: &mut ResMut<crate::ui::toolbar::UiPanels>) {
    if state.from_editor {
        state.from_editor = false;
        panels.avatar = true;
    }
}

/// The bar while the avatar picked is made and tried on.
fn trying_bar(
    ctx: &egui::Context,
    free: egui::Rect,
    state: &mut NewAvatar,
    panels: &mut ResMut<crate::ui::toolbar::UiPanels>,
    toasts: &mut crate::notify::Toasts,
    now: f64,
) {
    let making = state.wear.making();
    let Some(name) = making.or(state.wear.trying()) else {
        return;
    };
    // A name alone would read as a word for the thing beside it.
    let trying = match making {
        Some(_) => name.to_owned(),
        None => format!("Trying on: {name}"),
    };
    let shown = Bar {
        name: &trying,
        busy: making.map(|_| "is being made"),
        take: [
            "Use this avatar",
            "Keep it on. It is saved when you save it in the Avatar window.",
        ],
        choose: [
            "Back to choosing",
            "Open the window with the other avatars again",
        ],
        undo: ["Undo", "Be who you were before"],
    };
    match bar(ctx, egui::Id::new("new avatar bar"), free, &shown) {
        Some(BarAct::Take) => taken(state, panels, toasts, now),
        Some(BarAct::Choose) => panels.new_avatar = true,
        Some(BarAct::Undo) => {
            state.asked = Some(Ask::Undo);
            back_to_the_editor(state, panels);
        }
        None => {}
    }
}

/// The avatar they try on is theirs now.
fn taken(
    state: &mut NewAvatar,
    panels: &mut ResMut<crate::ui::toolbar::UiPanels>,
    toasts: &mut crate::notify::Toasts,
    now: f64,
) {
    let name = state.wear.trying().unwrap_or("This");
    let kept = format!("{name} is your avatar now. Save it in the Avatar window to keep it.");
    toasts.success(kept, now);
    state.wear.keep();
    back_to_the_editor(state, panels);
}

/// Whether `began` is longer ago than `ms`.
fn is_over(began: Instant, ms: f32) -> bool {
    began.elapsed().as_secs_f32() * 1000.0 >= ms
}

/// What goes on from frame to frame: finding what was chosen, gathering what
/// there is to choose, and the large figure coming closer.
fn go_on(state: &mut NewAvatar, seconds: f32) {
    let began = Instant::now();
    while let Some(searching) = &mut state.searching {
        if let Some(made) = searching.search.go_on() {
            found(state, made);
        } else if is_over(began, FOR_A_CHOICE) {
            break;
        }
    }
    let Viewed { near, to, .. } = &mut state.viewed;
    *near += (*to - *near) * (1.0 - (-seconds * 9.0).exp());
    if (*near - *to).abs() < 0.002 {
        *near = *to;
    }
    let Some(exploring) = &state.exploring else {
        return;
    };
    let recipe = exploring.recipe();
    let at = match state.offers.iter().position(|one| one.are_for(&recipe)) {
        Some(at) => at,
        None => {
            if state.offers.len() >= LISTS_KEPT {
                state.offers.remove(0);
            }
            state
                .offers
                .push(Offers::new(&recipe, crate::vehicles::asks()));
            state.offers.len() - 1
        }
    };
    if state.searching.is_none() {
        let began = Instant::now();
        while state.offers[at].go_on() && !is_over(began, FOR_THE_LISTS) {}
    }
}

/// What was looked for is there: the picked one has it.
fn found(state: &mut NewAvatar, made: AvatarRecipe) {
    state.searching = None;
    if let Some(exploring) = &mut state.exploring {
        exploring.rolls.change(Candidate::Rolled(made));
        exploring.look_at_picked();
    }
}

/// What is seen of the parts of `recipe`, read off its body.
struct Seen {
    recipe: AvatarRecipe,
    body: Option<crate::pds::avatar::EngineAvatarRecord>,
}

impl Seen {
    fn of(recipe: &AvatarRecipe) -> Self {
        Self {
            recipe: *recipe,
            body: crate::pds::avatar::rolled::body(recipe),
        }
    }

    fn looks(&self, part: AvatarPart) -> Vec<Look> {
        looks::of(
            &self.recipe,
            self.body.as_ref(),
            part,
            crate::vehicles::asks(),
        )
    }
}

fn draw(
    ui: &mut egui::Ui,
    state: &mut NewAvatar,
    studio: &mut FigureStudio,
    clipboard: &crate::boot_params::ClipboardQueue,
    acts: &mut Vec<Act>,
) {
    let Some(exploring) = &state.exploring else {
        return;
    };
    let grid = ui.id().with("avatars");
    let page = exploring.rolls.open();
    let sitters = ask(studio, &mut state.pictures, exploring);
    let worn = state.worn.candidate.as_ref();
    let is_worn = worn == Some(page.made());
    layout::footer(ui, "ways", |ui| {
        ui.add_space(4.0);
        footer(
            ui,
            exploring,
            state.count,
            studio,
            is_worn,
            &state.wear,
            acts,
        );
    });
    let busy = state.wear.making().is_some();
    let mine = state.mine_for(page.made()).clone();
    let offers = {
        let recipe = exploring.recipe();
        state.offers.iter().find(|one| one.are_for(&recipe))
    };
    layout::fill_above(ui, |ui| {
        let room = ui.available_size();
        let narrow = columns::is_narrow(ui);
        let high = if narrow {
            // The first tiles are to be seen under it.
            room.y * 0.5
        } else {
            (room.y - UNDER_THE_FIGURE).max(120.0)
        };
        let mut part = |ui: &mut egui::Ui, part: Part| match part {
            Part::Tiles => {
                let had = &state.pictures.had;
                tiles(ui, grid, exploring, studio, &sitters, had, worn, busy, acts);
            }
            Part::Lines => {
                // The edge of the first line's frame.
                ui.add_space(2.0);
                ui.spacing_mut().item_spacing.y = 4.0;
                match page.made() {
                    Candidate::Rolled(made) => {
                        let coming = state.searching.as_ref();
                        recipe(ui, made, &exploring.picks, offers, coming, acts);
                    }
                    Candidate::Own(_) => by_hand(ui),
                }
                own(ui, state.keeps_own, &mine, page.made(), acts);
                if let Candidate::Rolled(made) = page.made() {
                    text(ui, &mut state.text, made, clipboard, acts);
                }
            }
            Part::Picked => {
                let sitter = &sitters[page.picked];
                let before = state.pictures.had[page.picked];
                let viewed = &mut state.viewed;
                let begun = state.pictures.may_begin();
                picked(ui, page.made(), sitter, before, studio, viewed, begun, high);
            }
        };
        if narrow {
            let tiles = |wide| grid::height_of(page.tiles.len(), UPRIGHT, wide, LEAST_TILE);
            return columns::below(ui, tiles, &mut part);
        }
        let left = if room.x < 960.0 { 244.0 } else { 284.0 };
        // Two fifths are the picked one's, who is looked at the longest, and
        // what the tiles cannot fill for the height of the window as well, as
        // far as the picture leaves room for its words.
        let beside = room.x - left - 2.0 * columns::GAP;
        let least = (beside * 0.4).max(200.0);
        let for_tiles = egui::vec2(beside - least, room.y - 8.0);
        let tiles_take = grid::breadth_of(page.tiles.len(), UPRIGHT, for_tiles);
        let right = (beside - tiles_take)
            .min(high / LARGE_SHAPE + 8.0)
            .max(least);
        columns::beside(ui, [left, right], &mut part);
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
        let made = exploring.rolls.open().made().recipe();
        let can_roll = !exploring.picks.nothing_to_roll(&exploring.recipe());
        if input.key_pressed(egui::Key::R) && can_roll {
            acts.push(Act::Roll);
        } else if input.key_pressed(egui::Key::M) && made.is_some() {
            acts.push(Act::MoreLikeThis);
        } else if input.key_pressed(egui::Key::Backspace) {
            acts.push(Act::Back);
        }
        acts.extend(grid::by_number(input).map(Act::Pick));
    });
}

/// Ask the studio for the figures on show, the picked one first, and for those
/// of the rolls near the open one in the strip. Who sits at each tile.
fn ask(studio: &mut FigureStudio, pictures: &mut Pictures, exploring: &Exploring) -> Vec<Sitter> {
    let page = exploring.rolls.open();
    let is_there = |studio: &FigureStudio, sitter: &Sitter| {
        let figure = studio.figure(sitter.ticket());
        figure.is_some_and(|figure| figure.picture.is_some() || figure.failed)
    };
    // Under a moving slider one step after another is drawn, each to its end.
    let step = match (&pictures.step, exploring.rolls.is_moving()) {
        (Some(step), true) if !is_there(studio, &step.sitter()) => step.clone(),
        _ => page.made().clone(),
    };
    let sitters: Vec<Sitter> = page
        .tiles
        .iter()
        .enumerate()
        .map(|(at, made)| match at == page.picked {
            true => step.sitter(),
            false => made.sitter(),
        })
        .collect();
    pictures.step = Some(step);
    if !pictures.may_begin() {
        pictures.open_for += 1;
        return sitters;
    }
    studio.ask(&sitters[page.picked]);
    for (at, sitter) in sitters.iter().enumerate() {
        studio.ask(sitter);
        if is_there(studio, sitter) {
            pictures.had[at] = Some(sitter.ticket());
        }
    }
    for (_, page, _) in near_in_strip(exploring) {
        studio.ask(&page.made().sitter());
    }
    sitters
}

type OfStrip<'a> = (
    usize,
    &'a crate::ui::rolling::history::Page<Candidate>,
    bool,
);

/// The rolls of the strip whose picture is asked for: those near the open one.
fn near_in_strip(exploring: &Exploring) -> Vec<OfStrip<'_>> {
    let strip = exploring.rolls.strip();
    if strip.len() < 2 {
        return vec![];
    }
    let at = strip.iter().position(|(.., open)| *open).unwrap_or(0);
    let near = strip.into_iter().enumerate();
    near.filter(|(roll, _)| roll.abs_diff(at) <= 12)
        .map(|(_, of)| of)
        .collect()
}

/// What a figure is called.
fn name_of<'a>(figure: Option<&'a Figure>, made: &Candidate) -> Option<&'a str> {
    if figure.is_some_and(|figure| figure.failed) {
        return Some("Did not work out");
    }
    let name = figure?.words.as_ref()?.name.as_str();
    match (name, made) {
        ("", Candidate::Own(_)) => Some("Your own"),
        ("", _) => None,
        (name, _) => Some(name),
    }
}

#[allow(clippy::too_many_arguments)]
fn tiles(
    ui: &mut egui::Ui,
    id: egui::Id,
    exploring: &Exploring,
    studio: &FigureStudio,
    sitters: &[Sitter],
    had: &[Option<Ticket>],
    worn: Option<&Candidate>,
    busy: bool,
    acts: &mut Vec<Act>,
) {
    let page = exploring.rolls.open();
    let shown: Vec<Tile<'_, egui::TextureId>> = page
        .tiles
        .iter()
        .zip(sitters)
        .enumerate()
        .map(|(at, (made, sitter))| {
            let figure = studio.figure(sitter.ticket());
            let texture = |of: Ticket| Some(&studio.figure(of)?.picture.as_ref()?.texture);
            let is_failed = figure.is_some_and(|figure| figure.failed);
            let picture = texture(sitter.ticket());
            // Until the changed one is there, the one it was made from.
            let before = had[at].filter(|_| !is_failed).and_then(texture);
            Tile {
                name: name_of(figure, made),
                picture: picture.or(before),
                old: picture.is_none(),
                mark: (worn == Some(made)).then_some("You, now"),
            }
        })
        .collect();
    let hint = "Click to look at it, twice to try it on";
    match grid::tiles_of(ui, id, UPRIGHT, &shown, page.picked, hint) {
        Some(GridAct::Pick(tile)) => acts.push(Act::Pick(tile)),
        Some(GridAct::Open(tile)) if !busy => acts.push(Act::Open(tile)),
        // An open drop-down takes the press for itself.
        Some(GridAct::Leave) if !crate::ui::confirm::popup_is_open(ui.ctx()) => {
            acts.push(Act::Leave);
        }
        _ => {}
    }
}

/// What stands under the large figure: its buttons and its words (points).
const UNDER_THE_FIGURE: f32 = 150.0;

/// The picked avatar, large: it turns under the mouse and comes closer, and
/// under it what it is called, what is seen of it and how it gets about.
#[allow(clippy::too_many_arguments)]
fn picked(
    ui: &mut egui::Ui,
    made: &Candidate,
    sitter: &Sitter,
    before: Option<Ticket>,
    studio: &mut FigureStudio,
    viewed: &mut Viewed,
    begun: bool,
    high: f32,
) {
    let has_a_face = made.has_a_face();
    if !has_a_face {
        viewed.to = 0.0;
        viewed.near = 0.0;
    }
    let wide = ui.available_width().min(high / LARGE_SHAPE).max(100.0);
    let look = LookFrom {
        turned: viewed.turned,
        near: viewed.near,
    };
    let ticket = match begun {
        true => studio.stand(sitter, look),
        false => sitter.ticket(),
    };
    let figure = studio.figure(ticket).cloned();
    ui.vertical(|ui| {
        let size = egui::vec2(wide, wide * LARGE_SHAPE);
        let (rect, response) = ui.allocate_exact_size(size, egui::Sense::drag());
        response.widget_info(|| {
            egui::WidgetInfo::labeled(egui::WidgetType::Image, true, "The figure, large")
        });
        let is_failed = figure.as_ref().is_some_and(|figure| figure.failed);
        // Its large picture once that is drawn, its small one until then, and
        // until that is there those of the one it was made from.
        let of = [Some(ticket), before.filter(|_| !is_failed)];
        let of = of.into_iter().flatten().find_map(|of| {
            let large = studio.large().filter(|(whose, _)| *whose == of);
            let small = || studio.figure(of)?.picture.as_ref();
            match large {
                Some((_, picture)) => Some((of, picture, ALL)),
                None => Some((of, small()?, middle_of(LARGE_SHAPE))),
            }
        });
        if let Some((of, picture, part)) = of {
            grid::part_of_picture(ui, rect, part, Some(&picture.texture), of != ticket);
        } else {
            grid::picture::<egui::TextureId>(ui, rect, None, false);
            if !is_failed {
                grid::coming(ui, rect);
            }
        }
        if response.dragged() {
            viewed.turned += response.drag_delta().x * 0.012;
        }
        if response.hovered() {
            // The wheel is the picture's, not the column's under it.
            let wheel = ui.input_mut(|input| std::mem::take(&mut input.smooth_scroll_delta.y));
            if has_a_face && wheel != 0.0 {
                viewed.to = (viewed.to + wheel * 0.004).clamp(0.0, 1.0);
            }
        }
        let response = response.on_hover_cursor(egui::CursorIcon::Grab);
        let hint = if has_a_face {
            "Drag to turn. Scroll to come closer."
        } else {
            "Drag to turn."
        };
        response.on_hover_text(hint);
        ui.add_space(2.0);
        if has_a_face {
            ui.horizontal(|ui| {
                let ways = [("Whole", 0.0), ("Face", 1.0)];
                ui.add_space(((wide - 112.0) * 0.5).max(0.0));
                for (name, to) in ways {
                    let is_there = (viewed.to - to).abs() < 0.02;
                    let button = egui::Button::selectable(is_there, name);
                    if ui.add_sized([52.0, 22.0], button).clicked() {
                        viewed.to = to;
                    }
                }
            });
        }
    });
    ui.add_space(4.0);
    let theme = theme::current(ui.ctx());
    let Some(figure) = &figure else {
        return;
    };
    if figure.failed {
        ui.label("This one did not work out. Roll again.");
        return;
    }
    let Some(name) = name_of(Some(figure), made) else {
        return;
    };
    let name = egui::RichText::new(name).heading().color(theme.text_strong);
    ui.add(egui::Label::new(name).wrap());
    if let Some(words) = &figure.words {
        for (line, color) in [
            (&words.says, ui.visuals().text_color()),
            (&words.moves, theme.text_weak),
        ] {
            if !line.is_empty() {
                let line = egui::RichText::new(line).color(color);
                ui.add(egui::Label::new(line).wrap());
            }
        }
    }
}

/// All of a picture.
const ALL: egui::Rect = egui::Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1.0, 1.0));

/// The middle of a small figure's picture, `shape` high for its width.
fn middle_of(shape: f32) -> egui::Rect {
    let high = (shape / UPRIGHT).min(1.0);
    let top = (1.0 - high) * 0.5;
    egui::Rect::from_min_max(egui::pos2(0.0, top), egui::pos2(1.0, top + high))
}

/// What an avatar without a recipe has in place of its lines.
fn by_hand(ui: &mut egui::Ui) {
    let theme = theme::current(ui.ctx());
    let what = "This is you, as you made yourself or as you were saved. Nothing says any more what \
                it was rolled from, so there are no lines to change.";
    ui.add(egui::Label::new(what).wrap());
    ui.add_space(4.0);
    let on = "Pick another one, or roll again. You stay the first of this row, and nothing \
              changes until you try one on.";
    ui.add(egui::Label::new(egui::RichText::new(on).color(theme.text_weak)).wrap());
}

/// What the picked avatar is made of.
fn recipe(
    ui: &mut egui::Ui,
    made: &AvatarRecipe,
    picks: &Picks,
    offers: Option<&Offers>,
    coming: Option<&Searching>,
    acts: &mut Vec<Act>,
) {
    let seen = Seen::of(made);
    for line in picks::lines(made.kind) {
        let coming = coming.filter(|one| AvatarLine::Part(one.part) == line);
        a_line(ui, line, made, &seen, picks, offers, coming, acts);
    }
    ui.add_space(4.0);
    for line in picks::sliders(made.kind) {
        let (ends, about) = match line {
            AvatarLine::Ornateness => (["Plain", "Ornate"], "How much there is on it"),
            AvatarLine::Wear => (["New", "Worn"], "What the years did to it"),
            AvatarLine::Strange => (
                ["Everyday", "Strange"],
                "Ears, tails, horns, wings, an odd skin: how much of it",
            ),
            _ => (
                ["Realistic", "Cartoon"],
                "How large the head, the eyes, the hands and the feet are drawn",
            ),
        };
        let locked = picks.lock(line) != Lock::Open;
        let at = picks::shown(line, made);
        if let Some(act) = lines::slider(ui, ends, about, at, locked) {
            acts.push(Act::Slider(line, act));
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

#[allow(clippy::too_many_arguments)]
fn a_line(
    ui: &mut egui::Ui,
    line: AvatarLine,
    made: &AvatarRecipe,
    seen: &Seen,
    picks: &Picks,
    offers: Option<&Offers>,
    coming: Option<&Searching>,
    acts: &mut Vec<Act>,
) {
    let chassis = made.kind.chassis();
    let name = picks::name(line, made.kind);
    let lower = name.to_lowercase();
    let lock = picks.lock(line);
    let now = match line {
        AvatarLine::Part(part) => seen.looks(part),
        _ => vec![],
    };
    let value = match line {
        AvatarLine::Kind => made.kind.label(),
        AvatarLine::Style if !picks::has_style(made, &picks.holds) => picks::ANY_STYLE.to_owned(),
        AvatarLine::Style => made.style.label().to_owned(),
        AvatarLine::Finish => picks::finish_name(made.finish).to_owned(),
        // Being looked for: what was chosen is said at once.
        AvatarLine::Part(_) if coming.is_some() => {
            coming.map_or_else(String::new, |one| one.look.name.to_owned())
        }
        // Told by nothing but the picture.
        AvatarLine::Part(_) if now.is_empty() => "As you see it".to_owned(),
        _ => looks::said(&now),
    };
    let keeps_kind = picks.keeps_kind(made).filter(|_| line == AvatarLine::Kind);
    let keeps_kind = keeps_kind.map(|by| {
        let by = picks::name(by, made.kind);
        format!("It stays while {by} is locked: another kind has none like it.")
    });
    let words = match line {
        AvatarLine::Kind => kind_words(made, keeps_kind.as_deref()),
        _ => LockWords {
            open: format!("A roll draws another {lower}."),
            kind: None,
            exact: format!("Every roll keeps this {lower}."),
        },
    };
    let rolls = match (line, lock) {
        (AvatarLine::Kind, Lock::Kind) => format!("Roll {}, all else stays", another(chassis)),
        _ => format!("Roll another {lower}, all else stays"),
    };
    let die = match (lock, keeps_kind.as_deref()) {
        (Lock::Exact, _) => Die::Stuck("It is locked. Open its lock to roll it."),
        (_, Some(why)) => Die::Stuck(why),
        // Nothing but a person is a person.
        (Lock::Kind, _) if chassis == ChassisFamily::Humanoid => {
            Die::Stuck("It is locked. Open its lock to roll it.")
        }
        _ => Die::Rolls(&rolls),
    };
    let options = std::cell::OnceCell::new();
    let choices = || -> Vec<Choice> {
        let options = options.get_or_init(|| picks.options(line, made, &now, offers));
        options.iter().map(|(_, choice)| choice.clone()).collect()
    };
    let has_choices = match line {
        AvatarLine::Part(part) => {
            !now.is_empty() || offers.is_some_and(|offers| !offers.for_part(part).is_empty())
        }
        _ => true,
    };
    let shown = Line {
        name,
        about: about(line, chassis),
        value: &value,
        die,
        lock,
        words,
    };
    let choices: Option<&dyn Fn() -> Vec<Choice>> = if has_choices { Some(&choices) } else { None };
    match lines::line(ui, &shown, choices) {
        Some(LineAct::Choose(at)) => {
            if let Some((pick, choice)) = options.get().and_then(|options| options.get(at))
                && !choice.is_it
            {
                acts.push(Act::Choose(line, *pick));
            }
        }
        Some(act) => acts.push(Act::Line(line, act)),
        None => {}
    }
}

/// `another boat`.
fn another(chassis: ChassisFamily) -> String {
    let any = picks::any_of(chassis);
    match any.strip_prefix("any ") {
        Some(what) => format!("another {what}"),
        None => format!("another one {}", any.trim_start_matches("anything ")),
    }
}

fn kind_words(made: &AvatarRecipe, keeps: Option<&str>) -> LockWords {
    let open = keeps.unwrap_or("A roll may be anything: a person, an animal, a craft.");
    let what = made.kind.label().to_lowercase();
    if made.kind == AvatarKind::Person {
        return LockWords {
            open: open.to_owned(),
            kind: None,
            exact: "Every roll is a person.".to_owned(),
        };
    }
    LockWords {
        open: open.to_owned(),
        kind: Some(format!(
            "Every roll is {}.",
            picks::any_of(made.kind.chassis())
        )),
        exact: format!("Every roll is this kind ({what})."),
    }
}

/// What a line is, in one sentence.
fn about(line: AvatarLine, chassis: ChassisFamily) -> &'static str {
    let is_person = chassis == ChassisFamily::Humanoid;
    match line {
        AvatarLine::Kind => "What you are: a person, an animal, or something to travel in",
        AvatarLine::Style if is_person => "Where the clothes could be from",
        AvatarLine::Style => "Who built it",
        AvatarLine::Finish => "Whether the paint is clean and strong, or as weather leaves it",
        AvatarLine::Part(part) => match part {
            AvatarPart::Frame => "Feminine or masculine, and how tall",
            AvatarPart::Age => "How old somebody looks",
            AvatarPart::Build if is_person => "How much of somebody there is",
            AvatarPart::Build => "How large it is and how it is built",
            AvatarPart::Face if is_person => "The face and the eyes",
            AvatarPart::Face => "The head and what grows on it",
            AvatarPart::Colouring if is_person => "How light or dark the skin is",
            AvatarPart::Colouring => "The colours, and the marks on them",
            AvatarPart::Hair if is_person => "The hair, its colour, and a beard",
            AvatarPart::Hair => "How long the fur is",
            AvatarPart::Clothes => "What is worn, and in which colour",
            AvatarPart::Hat => "What is on the head, and in which colour",
            AvatarPart::Extras => "What nobody is born with: ears, tails, horns, wings, marks",
            AvatarPart::Walk => "How somebody walks",
        },
        _ => "",
    }
}

/// The lock on what the owner made themselves, and how much that is.
fn own(ui: &mut egui::Ui, keeps: bool, mine: &Mine, made: &Candidate, acts: &mut Vec<Act>) {
    ui.add_space(2.0);
    ui.separator();
    let weak = theme::current(ui.ctx()).text_weak;
    let small = |ui: &mut egui::Ui, text: String| {
        ui.add(egui::Label::new(egui::RichText::new(text).small().color(weak)).wrap());
    };
    let to_a_craft = !made.has_a_face();
    let count = match mine {
        Mine::Unknown => {
            return small(
                ui,
                "Nothing says which parts of the avatar you wear now you added yourself: they stay \
                 behind when you try another on. Undo brings them back."
                    .into(),
            );
        }
        Mine::Held(0) => {
            return small(
                ui,
                "What you hold and wear can come along to a new avatar. There is nothing yet."
                    .into(),
            );
        }
        Mine::Parts {
            added: 0,
            changed: false,
        } => {
            return small(
                ui,
                "Parts you add to a craft yourself can come along to the next. There are none yet."
                    .into(),
            );
        }
        Mine::Parts { added: 0, .. } => {
            return small(
                ui,
                "What you changed on this craft stays behind with it. Undo brings it back.".into(),
            );
        }
        Mine::Held(things) => {
            let things_word = crate::text::plural(*things, "thing", "things");
            format!("{things} {things_word} you wear or hold")
        }
        Mine::Parts { added, .. } => {
            let parts = crate::text::plural(*added, "part", "parts");
            format!("{added} {parts} you added")
        }
    };
    let mut on = keeps;
    let tick = ui.checkbox(&mut on, "Keep what I made myself");
    let hover = match mine {
        Mine::Held(_) => "What you hold and wear goes on the new body, where it was.",
        _ => "The parts you added stand on the new craft where they stood.",
    };
    if tick.on_hover_text(hover).changed() {
        acts.push(Act::KeepOwn(on));
    }
    let fits = match mine {
        Mine::Held(_) => !to_a_craft,
        _ => to_a_craft,
    };
    let note = match (keeps, fits) {
        (_, false) if to_a_craft => {
            format!("A craft wears nothing: {count} would stay behind. Undo brings it back.")
        }
        (_, false) => {
            format!(
                "{count} would stay behind: they go on another craft only. Undo brings them back."
            )
        }
        (true, true) => format!("Keeps {count}."),
        (false, true) => format!("Leaves {count} behind. Undo brings them back."),
    };
    small(ui, capital(&note));
}

/// The recipe as a line of text, for those who like it.
fn text(
    ui: &mut egui::Ui,
    text: &mut Option<(String, Option<String>)>,
    made: &AvatarRecipe,
    clipboard: &crate::boot_params::ClipboardQueue,
    acts: &mut Vec<Act>,
) {
    let line = made.line();
    let Some((typed, wrong)) = text else {
        let show = ui.small_button("Recipe as text");
        if show
            .on_hover_text("A line that says all of this avatar, to keep or to pass on")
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
        match AvatarRecipe::read(typed) {
            Ok(made) => acts.push(Act::Text(made)),
            Err(why) => *wrong = Some(why),
        }
    }
    if let Some(why) = wrong {
        let color = theme::current(ui.ctx()).status.error;
        let why = egui::RichText::new(format!("That is no recipe: {why}"));
        ui.add(egui::Label::new(why.small().color(color)).wrap());
    } else if is_new && !field.has_focus() && !asked {
        // Another avatar was picked meanwhile: the line is that one's.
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
    studio: &FigureStudio,
    is_worn: bool,
    wear: &Wearing,
    acts: &mut Vec<Act>,
) {
    let busy = wear.making().is_some();
    let trying = wear.trying().is_some();
    let has_recipe = exploring.rolls.open().made().recipe().is_some();
    let stuck = exploring.picks.nothing_to_roll(&exploring.recipe());
    let brief = ui.available_width() < 900.0;
    let narrow = columns::is_narrow(ui);
    let ways = |ui: &mut egui::Ui, acts: &mut Vec<Act>| {
        let theme = theme::current(ui.ctx());
        let to_use = !busy && (!is_worn || trying);
        let label = egui::RichText::new("Use this avatar");
        let button = if to_use {
            egui::Button::new(label.color(theme.accent_fill_text)).fill(theme.accent_fill)
        } else {
            egui::Button::new(label)
        };
        let used = ui
            .add_enabled(to_use, button)
            .on_hover_text("Be this one. It is saved when you save it in the Avatar window.")
            .on_disabled_hover_text("You are this one already");
        if used.clicked() {
            acts.push(Act::Wear { for_good: true });
        }
        let tried = ui
            .add_enabled(!busy && !is_worn, egui::Button::new("Try it on"))
            .on_hover_text("Walk about in it. You can go on choosing after. (Enter)")
            .on_disabled_hover_text("You have it on now");
        if tried.clicked() {
            acts.push(Act::Wear { for_good: false });
        }
        if trying {
            let undo = ui.button("Undo");
            if undo.on_hover_text("Be who you were before").clicked() {
                acts.push(Act::Undo);
            }
        }
        if !narrow {
            ui.separator();
        }
        let more = ui
            .add_enabled(has_recipe, egui::Button::new("More like this"))
            .on_hover_text("Others that look like this from afar, each its own (M)")
            .on_disabled_hover_text("Nothing says what this one is made of. Pick another one.");
        if more.clicked() {
            acts.push(Act::MoreLikeThis);
        }
        let again = ui
            .add_enabled(!stuck, egui::Button::new("Roll again"))
            .on_hover_text("New avatars with what you locked (R)")
            .on_disabled_hover_text("Everything is locked. Open a lock to roll something new.");
        if again.clicked() {
            acts.push(Act::Roll);
        }
    };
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
            if !narrow {
                ways(ui, acts);
            }
            acts.extend(count::chooser(ui, count, "avatars", brief).map(Act::Show));
            ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                strip(ui, exploring, studio, row, acts);
            });
        });
    });
    if narrow {
        columns::ways(ui, |ui| ways(ui, acts));
        ui.add_space(4.0);
    }
}

/// The earlier rolls, each by the head of the one that was picked.
fn strip(
    ui: &mut egui::Ui,
    exploring: &Exploring,
    studio: &FigureStudio,
    row: egui::Rangef,
    acts: &mut Vec<Act>,
) {
    let strip = near_in_strip(exploring);
    if strip.is_empty() {
        return;
    }
    let figures: Vec<Option<&Figure>> = strip
        .iter()
        .map(|(_, page, _)| studio.figure(page.made().sitter().ticket()))
        .collect();
    let shown: Vec<_> = strip
        .iter()
        .zip(&figures)
        .map(|((_, page, open), figure)| {
            let picture = figure.and_then(|figure| figure.picture.as_ref());
            let name = name_of(*figure, page.made());
            (picture.map(|picture| &picture.texture), name, *open)
        })
        .collect();
    let part = |at: usize| match strip[at].1.made() {
        Candidate::Rolled(recipe) if recipe.kind == AvatarKind::Person => HEAD,
        _ => middle_of(row.span() / STRIP_WIDE),
    };
    // All the height of the row, which a layout of buttons keeps to itself.
    let room = ui.available_rect_before_wrap().x_range();
    let room = egui::Rect::from_x_y_ranges(room, row);
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(room)
            .layout(egui::Layout::top_down(egui::Align::Min)),
    );
    let size = egui::vec2(STRIP_WIDE, row.span());
    if let Some(roll) = grid::strip_of(&mut child, size, part, &shown) {
        acts.push(Act::Page(strip[roll].0));
    }
}

/// How wide a roll of the strip is (points), and where a person's head and
/// shoulders are in a small figure's picture.
const STRIP_WIDE: f32 = 36.0;
const HEAD: egui::Rect = egui::Rect::from_min_max(egui::pos2(0.27, 0.03), egui::pos2(0.73, 0.413));

/// Do what a person asked for.
fn done(
    state: &mut NewAvatar,
    act: Act,
    now: f64,
    studio: &FigureStudio,
    panels: &mut ResMut<crate::ui::toolbar::UiPanels>,
    toasts: &mut crate::notify::Toasts,
) {
    // A choice still on its way comes first: what follows goes out from it.
    if let Some(Searching { search, .. }) = state.searching.take() {
        found(state, search.found());
    }
    let Some(exploring) = &mut state.exploring else {
        return;
    };
    let made = exploring.recipe();
    let is_rolled = exploring.rolls.open().made().recipe().is_some();
    let Exploring {
        rolls, picks, dice, ..
    } = exploring;
    if matches!(
        act,
        Act::Roll | Act::MoreLikeThis | Act::Back | Act::Forward | Act::Page(_)
    ) {
        // Others stand there now: nobody's picture stands in for theirs.
        state.pictures = Pictures {
            open_for: state.pictures.open_for,
            ..default()
        };
        state.viewed.turned = 0.0;
    }
    match act {
        Act::Pick(tile) => {
            if tile < rolls.open().tiles.len() && tile != rolls.open().picked {
                rolls.pick(tile);
                // Another one is met from the front.
                state.viewed.turned = 0.0;
            }
        }
        Act::Open(tile) => {
            rolls.pick(tile);
            exploring.look_at_picked();
            return wear(state, false, studio, panels, toasts, now);
        }
        Act::Line(line, LineAct::Roll) if is_rolled => {
            let looks = |recipe: &AvatarRecipe, part| Seen::of(recipe).looks(part);
            let next = picks.reroll(line, &made, looks, dice);
            rolls.change(Candidate::Rolled(next));
        }
        Act::Line(line, LineAct::Lock(lock)) => picks.set_lock(line, lock),
        Act::Line(..) => {}
        Act::Choose(line, Pick::Look(part, look)) => {
            let offers = state.offers.iter().find(|one| one.are_for(&made));
            if let Some(offers) = offers.filter(|_| is_rolled) {
                let search = Search::new(&made, part, look, offers, dice.next());
                picks.keep(line);
                state.searching = Some(Searching { search, part, look });
            }
        }
        Act::Choose(_, pick) if is_rolled => {
            let next = picks.choose(pick, &made, dice);
            rolls.change(Candidate::Rolled(next));
        }
        Act::Choose(..) => {}
        Act::Slider(line, SliderAct::Lock(lock)) => picks.set_lock(line, lock),
        Act::Slider(line, SliderAct::Moves(to) | SliderAct::Stands(to)) => {
            if is_rolled {
                picks.keep(line);
                let next = Candidate::Rolled(picks::set(line, &made, to));
                rolls.change_on(picks::name(line, made.kind), next);
            }
            if matches!(act, Act::Slider(_, SliderAct::Stands(_))) {
                rolls.settle();
            }
        }
        Act::UnlockAll => picks.unlock_all(),
        Act::KeepOwn(on) => state.keeps_own = on,
        Act::Text(made) => rolls.change(Candidate::Rolled(made)),
        Act::Roll | Act::MoreLikeThis => {
            let alike = matches!(act, Act::MoreLikeThis);
            let rolled = picks.roll(&made, alike, state.count, dice);
            let rolled = rolled.into_iter().map(Candidate::Rolled).collect();
            rolls.roll(rolled, alike);
        }
        Act::Back => rolls.back(),
        Act::Forward => rolls.forward(),
        Act::Page(page) => rolls.go(page),
        Act::Show(count) => state.count = count,
        Act::Wear { for_good } => return wear(state, for_good, studio, panels, toasts, now),
        Act::Undo => {
            state.asked = Some(Ask::Undo);
            return;
        }
        Act::Leave => {
            panels.new_avatar = false;
            return;
        }
    }
    exploring.look_at_picked();
    state.fill();
}

/// Put the picked one on: to try it, or for good.
fn wear(
    state: &mut NewAvatar,
    for_good: bool,
    studio: &FigureStudio,
    panels: &mut ResMut<crate::ui::toolbar::UiPanels>,
    toasts: &mut crate::notify::Toasts,
    now: f64,
) {
    let Some(exploring) = &state.exploring else {
        return;
    };
    let candidate = exploring.rolls.open().made().clone();
    if state.worn.candidate.as_ref() == Some(&candidate) {
        if state.wear.trying().is_some() || !for_good {
            panels.new_avatar = false;
        }
        if for_good && state.wear.trying().is_some() {
            taken(state, panels, toasts, now);
        }
        return;
    }
    panels.new_avatar = false;
    let figure = studio.figure(candidate.sitter().ticket());
    let name = name_of(figure, &candidate).unwrap_or("Your new avatar");
    if for_good {
        let name = name.to_owned();
        toasts.success(
            format!("{name} is your avatar now. Save it in the Avatar window to keep it."),
            now,
        );
    }
    state.asked = Some(Ask::Wear {
        name: name.to_owned(),
        candidate,
        for_good,
    });
    if for_good {
        back_to_the_editor(state, panels);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::LocalSettings;
    use crate::ui::headless::Headless;
    use crate::ui::toolbar::UiPanels;

    const DID: &str = "did:plc:me";

    fn opened(count: usize) -> NewAvatar {
        let mut state = NewAvatar { count, ..default() };
        state.explore(DID, 1.0);
        state.fill();
        state
    }

    /// Whatever number of them somebody likes to see, all are there, clear of
    /// the footer, in a small window as in a large one.
    #[test]
    fn every_number_of_figures_has_its_room() {
        for size in [[660.0, 380.0], [1000.0, 640.0], [1500.0, 940.0]] {
            let size = egui::Vec2::from(size);
            for count in count::COUNTS {
                let mut state = opened(count);
                let ctx = egui::Context::default();
                let mut studio = FigureStudio::default();
                let mut grid = egui::Id::NULL;
                // The footer has its height after a few frames.
                for _ in 0..5 {
                    let input = egui::RawInput {
                        screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, size)),
                        ..Default::default()
                    };
                    let _ = ctx.run_headless(input, |ui| {
                        grid = ui.id().with("avatars");
                        let clipboard = Default::default();
                        draw(ui, &mut state, &mut studio, &clipboard, &mut Vec::new());
                    });
                }
                let tile = |at| Some(ctx.read_response(grid::tile_id(grid, at))?.rect);
                let tiles: Vec<egui::Rect> = (0..count::MOST).map_while(tile).collect();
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
            }
        }
    }

    /// On a phone and in a narrow window the parts stand one below the other,
    /// each in its own place (#2142). The lines once lay under the picture,
    /// and the tiles had no room at all.
    #[test]
    fn on_a_narrow_screen_each_part_has_its_place() {
        for size in [
            [300.0, 460.0],
            [356.0, 690.0],
            [480.0, 380.0],
            [630.0, 900.0],
        ] {
            for count in [4, 9, 24] {
                let mut state = opened(count);
                let mut studio = FigureStudio::default();
                columns::each_in_its_place(size, count, &mut |ui| {
                    let clipboard = Default::default();
                    draw(ui, &mut state, &mut studio, &clipboard, &mut Vec::new());
                });
            }
        }
    }

    /// Fewer keep the one that is picked, more bring back what was there, and
    /// a roll has as many; what somebody wears that no recipe says stays the
    /// first.
    #[test]
    fn as_many_figures_as_one_likes() {
        use bevy::ecs::system::RunSystemOnce;
        let mut world = World::new();
        world.init_resource::<UiPanels>();
        let ran = world.run_system_once(likes_another_number);
        ran.expect("it runs");
    }

    fn likes_another_number(mut panels: ResMut<UiPanels>) {
        let mut toasts = crate::notify::Toasts::default();
        let studio = FigureStudio::default();
        assert_eq!(
            count::nearest(LocalSettings::NEW_AVATARS_SHOWN),
            super::super::FIGURES
        );
        let mut state = opened(16);
        let mut act = |state: &mut NewAvatar, act: Act| {
            done(state, act, 1.0, &studio, &mut panels, &mut toasts);
            state
                .exploring
                .as_ref()
                .expect("there")
                .rolls
                .open()
                .clone()
        };
        let all = act(&mut state, Act::Pick(15));
        assert_eq!((all.tiles.len(), all.picked), (16, 15));
        let few = act(&mut state, Act::Show(6));
        assert_eq!(few.tiles.len(), 6);
        assert!(few.made() == all.made());
        let again = act(&mut state, Act::Show(16));
        assert!(all.tiles.iter().all(|one| again.tiles.contains(one)));
        let more = act(&mut state, Act::Show(24));
        assert!(more.tiles[..16] == again.tiles && more.tiles.len() == 24);
        let kinds = |tiles: &[Candidate]| {
            let mut kinds: Vec<_> = tiles
                .iter()
                .filter_map(|one| Some(one.recipe()?.kind.chassis() as u8))
                .collect();
            kinds.sort_unstable();
            kinds.dedup();
            kinds.len()
        };
        assert!(kinds(&more.tiles) >= 6, "{}", kinds(&more.tiles));
        assert_eq!(act(&mut state, Act::Roll).tiles.len(), 24);
        act(&mut state, Act::Show(4));
        assert_eq!(act(&mut state, Act::Back).tiles.len(), 4);
    }
}
