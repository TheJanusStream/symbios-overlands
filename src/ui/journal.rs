//! The travel journal's window (#2175): two sides, as a book lies open. On the left the
//! worlds one has been to, the one written on last at the top; on the right the page of
//! the one picked: its photos, the places found there, whom one met, what one won. And a
//! second part with every kind of animal there is, where who has not been met yet stands
//! as a shade.

use std::collections::HashMap;

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use bevy_egui::{EguiContexts, egui};
use symbios_avatar::animal::species;

use crate::guest::GuestVisit;
use crate::journal::{Called, Journal, Met, Page};
use crate::play::best::{BestTimes, Board};
use crate::prefs::{PrefsOwner, PrefsStore};
use crate::state::{CurrentRoomDid, LiveRoomRecord, TravelingTo};
use crate::text::plural;
use crate::ui::confirm::ConfirmState;
use crate::ui::shelf_pictures::{Pictures, Tile};
use crate::ui::theme::Theme;
use crate::ui::toolbar::UiPanels;
use crate::ui::travel::WorldNames;
use crate::ui::unsaved_guard::{GuardedAction, TravelVia, UnsavedGuard};
use crate::ui::world_title::given_name;

/// A world's line on the left: how high, and its picture's size (points).
const LINE: f32 = 58.0;
const SMALL: egui::Vec2 = egui::vec2(76.0, 50.0);

/// How wide a photo is shown on a page at most, how many stand beside one another, and a
/// tile with an animal there and in the part
/// that has them all (points).
const PHOTO: f32 = 340.0;
const PHOTOS_IN_A_ROW: usize = 3;
const TILE_ON_PAGE: f32 = 72.0;
const TILE: f32 = 92.0;

/// What a tile has under its picture (points).
const NAME: f32 = 30.0;

const NOTHING_YET: &str = "Nothing is written here yet. Walk about: the worlds you visit, the \
     places you find, the animals you meet and the games you win write themselves in.";
const KEPT_HERE: &str = "Kept on this computer, for this account.";
const KEPT_WHILE_VISITING: &str =
    "A guest's journal lasts as long as the visit. Sign in to keep it.";
const TEAR_OUT: &str = "Tear out this page...";

/// Which part is open.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Part {
    #[default]
    Worlds,
    Animals,
}

/// The photos on the pages shown, unpacked: `None` for one that is not there any more.
type Album = HashMap<u32, Option<egui::TextureHandle>>;

/// What is open in the window.
#[derive(Resource, Default)]
pub struct JournalView {
    part: Part,
    /// The world whose page is open; else the one written on last.
    world: Option<String>,
    /// A page to be torn out, until that is answered.
    tears: ConfirmState<String>,
    album: Album,
}

/// What the window reads besides the journal.
#[derive(SystemParam)]
pub struct Around<'w> {
    store: Res<'w, PrefsStore>,
    owner: Res<'w, PrefsOwner>,
    visit: Option<Res<'w, GuestVisit>>,
    bests: Option<Res<'w, BestTimes>>,
    room: Option<Res<'w, CurrentRoomDid>>,
    traveling: Option<Res<'w, TravelingTo>>,
}

/// What a person did in it.
enum Act {
    Open(String),
    Travel(String, Option<String>),
    TearOut(String),
}

/// Copies what the world one is in is called into [`Called`], for the journal's notes.
/// `PreUpdate`; guarded (#879).
pub fn mirror_called(
    room: Option<Res<CurrentRoomDid>>,
    record: Option<Res<LiveRoomRecord>>,
    names: Option<Res<WorldNames>>,
    mut called: ResMut<Called>,
) {
    let next = room.map_or_else(Called::default, |room| {
        let carried = record
            .as_ref()
            .and_then(|record| record.0.identity.as_ref())
            .map(|own| own.name.as_str());
        let handle = names.as_ref().and_then(|names| names.get(&room.0));
        Called {
            name: given_name(carried, &room.0).unwrap_or_default().to_owned(),
            handle: handle.unwrap_or_default().to_owned(),
            world: room.0.clone(),
        }
    });
    if *called != next {
        *called = next;
    }
}

/// "2 January 2027" for `2027-01-02`; what is no day as it stands.
fn day_said(day: &str) -> String {
    match chrono::NaiveDate::parse_from_str(day, "%Y-%m-%d") {
        Ok(date) => date.format("%-d %B %Y").to_string(),
        Err(_) => day.to_owned(),
    }
}

/// What the page's world is called: its own name, else whose it is.
fn title(page: &Page, is_own: bool) -> String {
    match (page.name.as_str(), page.handle.as_str()) {
        ("", _) if is_own => "Your world".to_owned(),
        ("", "") => "A world without a name".to_owned(),
        ("", handle) => format!("@{handle}'s world"),
        (name, _) => name.to_owned(),
    }
}

/// Whose it is, where the title does not say so.
fn whose(page: &Page, is_own: bool) -> Option<String> {
    match (page.name.is_empty(), is_own, page.handle.is_empty()) {
        (true, ..) | (_, false, true) => None,
        (_, true, _) => Some("Your world".to_owned()),
        _ => Some(format!("@{}'s world", page.handle)),
    }
}

/// "3 places, 5 animals, 1 game": what a page holds, in a line beside its photo.
fn counts(page: &Page) -> String {
    let said = [
        (page.places.len(), "place", "places"),
        (page.met.len(), "animal", "animals"),
        (page.won.len(), "game", "games"),
    ];
    let said = said.into_iter().filter(|(count, ..)| *count > 0);
    let said: Vec<String> = said
        .map(|(count, one, many)| format!("{count} {}", plural(count, one, many)))
        .collect();
    said.join(", ")
}

/// When one was there, and how often.
fn when(page: &Page) -> String {
    let first = day_said(&page.first);
    match (page.visits, page.first == page.last) {
        (0 | 1, _) | (_, true) if page.visits < 2 => first,
        (visits, true) => format!("{first}, {visits} visits"),
        (visits, false) => format!(
            "First on {first}, last on {}, {visits} visits",
            day_said(&page.last)
        ),
    }
}

/// A colour of its own for a world without a photo.
fn plate(world: &str) -> egui::Color32 {
    let sum = world.bytes().fold(7_u32, |sum, byte| {
        sum.wrapping_mul(31).wrapping_add(byte.into())
    });
    egui::ecolor::Hsva::new((sum % 360) as f32 / 360.0, 0.45, 0.42, 1.0).into()
}

/// The photo `number` of `did`, unpacked at the first call for it.
fn photo<'a>(
    album: &'a mut Album,
    ctx: &egui::Context,
    store: &PrefsStore,
    did: Option<&str>,
    number: u32,
) -> Option<&'a egui::TextureHandle> {
    let unpacked = album.entry(number).or_insert_with(|| {
        let bytes = store.photo(did?, number)?;
        let picture = image::load_from_memory(&bytes).ok()?.into_rgb8();
        let size = [picture.width() as usize, picture.height() as usize];
        let picture = egui::ColorImage::from_rgb(size, picture.as_raw());
        let name = format!("journal-{number}");
        Some(ctx.load_texture(name, picture, egui::TextureOptions::LINEAR))
    });
    unpacked.as_ref()
}

/// The part of a picture `size` large that fills a frame as wide and high as `frame`,
/// its middle.
fn cut(size: egui::Vec2, frame: egui::Vec2) -> egui::Rect {
    let scale = (frame.x / size.x).max(frame.y / size.y);
    let seen = frame / (size * scale);
    egui::Rect::from_center_size(egui::pos2(0.5, 0.5), seen)
}

/// Writes `text` into `area`, in as many rows as fit and no more than `rows`.
fn words(
    ui: &egui::Ui,
    area: egui::Rect,
    text: &str,
    style: egui::TextStyle,
    color: egui::Color32,
    rows: usize,
    align: egui::Align,
) -> f32 {
    let mut job = egui::text::LayoutJob::simple(
        text.to_owned(),
        style.resolve(ui.style()),
        color,
        area.width(),
    );
    job.wrap.max_rows = rows;
    job.halign = align;
    let galley = ui.fonts_mut(|fonts| fonts.layout_job(job));
    let at = match align {
        egui::Align::Center => area.center_top(),
        _ => area.min,
    };
    let high = galley.size().y;
    ui.painter().galley(at, galley, color);
    high
}

/// One world's line on the left.
fn world_line(
    ui: &mut egui::Ui,
    page: &Page,
    is_own: bool,
    is_open: bool,
    picture: impl FnOnce(&egui::Context) -> Option<egui::TextureHandle>,
    theme: &Theme,
) -> bool {
    let size = egui::vec2(ui.available_width(), LINE);
    let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click());
    let name = title(page, is_own);
    response
        .widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Button, true, is_open, &name));
    if !ui.is_rect_visible(rect) {
        return response.clicked();
    }
    let visuals = ui.style().interact_selectable(&response, is_open);
    if is_open || response.hovered() || response.has_focus() {
        ui.painter().rect(
            rect,
            6.0,
            visuals.weak_bg_fill,
            visuals.bg_stroke,
            egui::StrokeKind::Inside,
        );
    }
    let frame = egui::Rect::from_min_size(rect.min + egui::vec2(4.0, 4.0), SMALL);
    // Unpacked only for a line one sees.
    match picture(ui.ctx()) {
        Some(texture) => {
            let part = cut(texture.size_vec2(), SMALL);
            ui.painter()
                .image(texture.id(), frame, part, egui::Color32::WHITE);
        }
        None => {
            ui.painter().rect_filled(frame, 4.0, plate(&page.world));
            ui.painter().text(
                frame.center(),
                egui::Align2::CENTER_CENTER,
                name.trim_start_matches('@').chars().next().unwrap_or('?'),
                egui::FontId::proportional(24.0),
                egui::Color32::from_white_alpha(210),
            );
        }
    }
    let area = egui::Rect::from_min_max(
        egui::pos2(frame.right() + 8.0, rect.top() + 5.0),
        rect.max - egui::vec2(4.0, 2.0),
    );
    let strong = if is_open {
        visuals.text_color()
    } else {
        theme.text_strong
    };
    let weak = if is_open {
        visuals.text_color()
    } else {
        theme.text_weak
    };
    let (body, small) = (egui::TextStyle::Body, egui::TextStyle::Small);
    let left = egui::Align::Min;
    let mut down = words(ui, area, &name, body, strong, 1, left);
    let lines = [day_said(&page.last), counts(page)];
    for text in lines.into_iter().filter(|line| !line.is_empty()) {
        let area = area.with_min_y(area.top() + down + 1.0);
        down += 1.0 + words(ui, area, &text, small.clone(), weak, 1, left);
    }
    response.clicked()
}

/// An animal's tile: its picture, or its shade, and its name under it.
fn animal_tile(
    ui: &mut egui::Ui,
    pictures: &mut Pictures,
    who: &str,
    met: Option<&Met>,
    side: f32,
    theme: &Theme,
) -> egui::Response {
    let size = egui::vec2(side, side + NAME);
    let (rect, response) = ui.allocate_exact_size(size, egui::Sense::hover());
    let name = if met.is_some() { who } else { "not met yet" };
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Label, true, name));
    if !ui.is_rect_visible(rect) {
        return response;
    }
    let frame = egui::Rect::from_min_size(rect.min, egui::vec2(side, side));
    match pictures.animal(ui.ctx(), who, met.is_none()) {
        Tile::Picture(texture, part) => {
            ui.painter().add(
                egui::epaint::RectShape::filled(frame, 6.0, egui::Color32::WHITE)
                    .with_texture(texture, part),
            );
        }
        Tile::Coming | Tile::Nameless => {
            ui.painter()
                .rect_filled(frame, 6.0, ui.visuals().faint_bg_color);
        }
    }
    let under = egui::Rect::from_min_max(egui::pos2(rect.left(), frame.bottom() + 2.0), rect.max);
    let (said, color) = match met {
        Some(_) => (who, theme.text_strong),
        None => ("?", theme.text_weak),
    };
    let small = egui::TextStyle::Small;
    words(ui, under, said, small, color, 2, egui::Align::Center);
    response
}

/// What is known of somebody one has met.
fn about(met: &Met, journal: &Journal) -> String {
    let at = journal
        .page(&met.world)
        .map(|page| title(page, false))
        .map_or(String::new(), |world| format!(" in {world}"));
    let kind = match (met.stroked, met.fed) {
        (true, true) => " You have stroked one, and fed one.",
        (true, false) => " You have stroked one.",
        (false, true) => " You have fed one.",
        (false, false) => "",
    };
    format!("First met on {}{at}.{kind}", day_said(&met.day))
}

/// A small heading on a page.
fn heading(ui: &mut egui::Ui, text: &str) {
    ui.add_space(10.0);
    ui.strong(text);
}

/// The page on the right.
#[allow(clippy::too_many_arguments)]
fn page_body(
    ui: &mut egui::Ui,
    page: &Page,
    journal: &Journal,
    around: &Around,
    album: &mut Album,
    pictures: &mut Pictures,
    theme: &Theme,
    act: &mut Option<Act>,
) {
    let did = around.owner.0.as_deref();
    let is_own = did == Some(page.world.as_str());
    let name = title(page, is_own);
    ui.label(egui::RichText::new(&name).size(22.0).strong());
    // A page torn out while one is there begins again without a day.
    let when = Some(when(page)).filter(|when| !when.is_empty());
    for text in whose(page, is_own).into_iter().chain(when) {
        ui.label(egui::RichText::new(text).color(theme.text_weak));
    }
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        let is_here = around
            .room
            .as_ref()
            .is_some_and(|room| room.0 == page.world);
        let refused = match (is_here, around.traveling.is_some()) {
            (true, _) => Some("You are here."),
            (_, true) => Some("You are on your way already."),
            _ => None,
        };
        let travel = ui.add_enabled(refused.is_none(), egui::Button::new("Travel there"));
        let travel = match refused {
            Some(why) => travel.on_disabled_hover_text(why),
            None => travel,
        };
        if travel.clicked() {
            *act = Some(Act::Travel(page.world.clone(), Some(name.clone())));
        }
        if ui.button(TEAR_OUT).clicked() {
            *act = Some(Act::TearOut(page.world.clone()));
        }
    });
    // The newest on top; what is written stands under them, and the others after it.
    let photos: Vec<u32> = page.photos.iter().rev().copied().collect();
    let (first, others) = photos.split_at(photos.len().min(PHOTOS_IN_A_ROW));
    if !first.is_empty() {
        ui.add_space(10.0);
        photo_row(ui, first, album, &around.store, did);
    }
    if !page.places.is_empty() || page.left > 0 {
        heading(ui, "Places found");
        for place in &page.places {
            ui.label(format!("{} {place}", crate::ui::affordances::CHECK));
        }
        if page.left > 0 {
            let more = if page.places.is_empty() { "" } else { "more " };
            let places = plural(page.left as usize, "place", "places");
            let text = format!("{} {more}{places} still to be found here", page.left);
            ui.label(egui::RichText::new(text).color(theme.text_weak));
        }
    }
    if !page.won.is_empty() {
        heading(ui, "Games won");
        for game in &page.won {
            let best = around.bests.as_ref().and_then(|bests| {
                [Board::Course, Board::Hunt]
                    .into_iter()
                    .find_map(|board| bests.best(board, &page.world, game))
            });
            let time = best.map(crate::play::hud::format_clock);
            let time = time.map_or(String::new(), |time| format!("  -  best time {time}"));
            ui.label(format!("{} {game}{time}", crate::ui::affordances::CHECK));
        }
    }
    if !page.met.is_empty() {
        heading(ui, "Animals met");
        ui.horizontal_wrapped(|ui| {
            for who in &page.met {
                let Some(met) = journal.knows(who) else {
                    continue;
                };
                let tile = animal_tile(ui, pictures, who, Some(met), TILE_ON_PAGE, theme);
                tile.on_hover_text(about(met, journal));
            }
        });
    }
    if !others.is_empty() {
        heading(ui, "More photos");
        for numbers in others.chunks(PHOTOS_IN_A_ROW) {
            photo_row(ui, numbers, album, &around.store, did);
        }
    }
}

/// A row of photos, as wide together as there is room, no more than
/// [`PHOTOS_IN_A_ROW`] of them.
fn photo_row(
    ui: &mut egui::Ui,
    numbers: &[u32],
    album: &mut Album,
    store: &PrefsStore,
    did: Option<&str>,
) {
    let gap = ui.spacing().item_spacing.x;
    let count = numbers.len() as f32;
    let wide = ((ui.available_width() - gap * (count - 1.0)) / count).min(PHOTO);
    ui.horizontal_top(|ui| {
        for number in numbers {
            let Some(texture) = photo(album, ui.ctx(), store, did, *number) else {
                continue;
            };
            let size = texture.size_vec2();
            let shown = egui::vec2(wide, wide * size.y / size.x.max(1.0));
            ui.image((texture.id(), shown));
        }
    });
}

/// The families of animals in rows of no more than `across` tiles, in the order they
/// have, small ones beside one another.
fn family_rows(across: usize) -> Vec<Vec<species::Family>> {
    let mut rows: Vec<Vec<species::Family>> = Vec::new();
    let mut taken = usize::MAX;
    for family in species::Family::all() {
        let count = family.species().count();
        match rows.last_mut() {
            Some(row) if taken.saturating_add(count) <= across => {
                row.push(family);
                taken += count;
            }
            _ => {
                rows.push(vec![family]);
                taken = count;
            }
        }
    }
    rows
}

/// The part with every kind of animal.
fn animals_body(ui: &mut egui::Ui, journal: &Journal, pictures: &mut Pictures, theme: &Theme) {
    let gap = ui.spacing().item_spacing.x;
    let across = ((ui.available_width() + gap) / (TILE + gap))
        .floor()
        .max(1.0);
    for row in family_rows(across as usize) {
        ui.add_space(8.0);
        ui.horizontal_top(|ui| {
            for family in row {
                let count = family.species().count().min(across as usize) as f32;
                ui.vertical(|ui| {
                    ui.set_width(count * (TILE + gap) - gap);
                    family_body(ui, family, journal, pictures, theme);
                });
            }
        });
    }
}

/// One family of animals: its name, how many of it one has met, and all of it.
fn family_body(
    ui: &mut egui::Ui,
    family: species::Family,
    journal: &Journal,
    pictures: &mut Pictures,
    theme: &Theme,
) {
    let kinds: Vec<&species::Species> = family.species().collect();
    let known = kinds
        .iter()
        .filter(|kind| journal.knows(kind.name).is_some());
    let known = known.count();
    let name = family.name();
    let first = name.chars().next().into_iter().flat_map(char::to_uppercase);
    let name: String = first.chain(name.chars().skip(1)).collect();
    ui.horizontal(|ui| {
        ui.strong(name);
        let text = format!("{known} of {}", kinds.len());
        ui.label(egui::RichText::new(text).small().color(theme.text_weak));
    });
    ui.horizontal_wrapped(|ui| {
        for kind in kinds {
            let met = journal.knows(kind.name);
            let tile = animal_tile(ui, pictures, kind.name, met, TILE, theme);
            tile.on_hover_text(match met {
                Some(met) => about(met, journal),
                None => "Not met yet.".to_owned(),
            });
        }
    });
}

/// The window.
#[allow(clippy::too_many_arguments)]
pub fn journal_ui(
    mut contexts: EguiContexts,
    mut panels: ResMut<UiPanels>,
    mut chrome: crate::ui::layout::WindowChrome,
    mut journal: ResMut<Journal>,
    mut view: ResMut<JournalView>,
    around: Around,
    mut pictures: Pictures,
    mut commands: Commands,
) {
    let view = view.bypass_change_detection();
    if !panels.journal {
        // Unpacked again when it is opened the next time.
        view.album.clear();
        return;
    }
    let Ok(ctx) = contexts.ctx_mut() else {
        return;
    };
    let theme = crate::ui::theme::current(ctx);
    let own = around.owner.0.as_deref();
    // Guarded-dirty (#879): a local copy, written back only on close.
    let mut open = panels.journal;
    let mut act = None;
    pictures.begin_frame();
    let (pos, size) = chrome.place(crate::ui::layout::UiWindow::Journal, ctx);
    let response = egui::Window::new("Journal")
        .open(&mut open)
        .default_pos(pos)
        .default_size(size)
        .constrain_to(chrome.available_rect(ctx))
        .resizable(true)
        .collapsible(true)
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                let worlds = format!("Worlds ({})", journal.pages.len());
                ui.selectable_value(&mut view.part, Part::Worlds, worlds);
                let all = species::ALL.len();
                let animals = format!("Animals ({} of {all})", journal.met.len());
                ui.selectable_value(&mut view.part, Part::Animals, animals);
            });
            ui.separator();
            crate::ui::layout::footer(ui, "journal_footer", |ui| {
                let is_guest = around.visit.is_some();
                let kept = if is_guest {
                    KEPT_WHILE_VISITING
                } else {
                    KEPT_HERE
                };
                ui.label(egui::RichText::new(kept).small().color(theme.text_weak));
            });
            crate::ui::layout::fill_above(ui, |ui| {
                if view.part == Part::Animals {
                    egui::ScrollArea::vertical()
                        .id_salt("journal_animals")
                        .auto_shrink([false, false])
                        .show(ui, |ui| animals_body(ui, &journal, &mut pictures, &theme));
                    return;
                }
                let asked = view.world.as_deref().and_then(|world| journal.page(world));
                let Some(page) = asked.or(journal.pages.last()) else {
                    ui.add_space(8.0);
                    ui.add(egui::Label::new(NOTHING_YET).wrap());
                    return;
                };
                let album = &mut view.album;
                crate::ui::layout::list_panel(ui, "journal_worlds").show(ui, |ui| {
                    egui::ScrollArea::vertical()
                        .id_salt("journal_worlds_scroll")
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            for one in journal.pages.iter().rev() {
                                let newest = one.photos.last().copied();
                                let picture = |ctx: &egui::Context| {
                                    photo(album, ctx, &around.store, own, newest?).cloned()
                                };
                                let is_own = own == Some(one.world.as_str());
                                let is_open = one.world == page.world;
                                if world_line(ui, one, is_own, is_open, picture, &theme) {
                                    act = Some(Act::Open(one.world.clone()));
                                }
                            }
                        });
                });
                egui::CentralPanel::default().show(ui, |ui| {
                    egui::ScrollArea::vertical()
                        // Each page begins at its top.
                        .id_salt(("journal_page", &page.world))
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            page_body(
                                ui,
                                page,
                                &journal,
                                &around,
                                album,
                                &mut pictures,
                                &theme,
                                &mut act,
                            );
                        });
                });
            });
        });
    if let Some(response) = &response {
        chrome.remember(crate::ui::layout::UiWindow::Journal, response.response.rect);
    }
    match act {
        Some(Act::Open(world)) => view.world = Some(world),
        Some(Act::Travel(target_did, target_label)) => {
            commands.insert_resource(UnsavedGuard::new(GuardedAction::PortalTravel {
                via: TravelVia::Visit,
                target_did,
                target_label,
                target_pos: None,
            }));
        }
        Some(Act::TearOut(world)) => {
            let name = journal.page(&world).map(|page| title(page, false));
            view.tears.request(
                "Tear out this page?",
                format!(
                    "All that is written about {} goes, with its photos in the journal. \
                     Photos you saved stay where they are, and the animals stay known.",
                    name.unwrap_or_default()
                ),
                "Tear out",
                world,
            );
        }
        None => {}
    }
    if let Some(world) = view.tears.show(ctx, "journal") {
        // The copies themselves go where the journal is saved.
        for number in journal.forget(&world) {
            view.album.remove(&number);
        }
        view.world = None;
    }
    if panels.journal && !open {
        panels.journal = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_page_says_when_and_whose() {
        let mut page = Page {
            world: "did:plc:a".into(),
            first: "2027-01-02".into(),
            last: "2027-01-02".into(),
            visits: 1,
            ..Page::default()
        };
        assert_eq!(title(&page, false), "A world without a name");
        assert_eq!(title(&page, true), "Your world");
        assert_eq!(when(&page), "2 January 2027");
        page.visits = 3;
        assert_eq!(when(&page), "2 January 2027, 3 visits");
        page.last = "2027-02-11".into();
        assert_eq!(
            when(&page),
            "First on 2 January 2027, last on 11 February 2027, 3 visits"
        );
        page.handle = "crow.example".into();
        assert_eq!(title(&page, false), "@crow.example's world");
        assert_eq!(title(&page, true), "Your world");
        assert_eq!(whose(&page, false), None);
        page.name = "Crow Harbour".into();
        assert_eq!(title(&page, true), "Crow Harbour");
        assert_eq!(whose(&page, true).as_deref(), Some("Your world"));
        assert_eq!(
            whose(&page, false).as_deref(),
            Some("@crow.example's world")
        );
        assert_eq!(counts(&page), "");
        page.places = vec!["a".into()];
        page.met = vec!["cow".into(), "goat".into()];
        assert_eq!(counts(&page), "1 place, 2 animals");
    }

    /// No family is left out, and none stands in two rows that fits into one.
    #[test]
    fn small_families_stand_beside_one_another() {
        for across in [1, 4, 8, 40] {
            let rows = family_rows(across);
            let all: Vec<_> = rows.iter().flatten().copied().collect();
            assert!(all == species::Family::all());
            for row in &rows {
                let tiles: usize = row.iter().map(|family| family.species().count()).sum();
                assert!(tiles <= across || row.len() == 1, "{tiles} in {across}");
            }
        }
        assert!(family_rows(8).len() < species::Family::all().len());
    }

    /// A photo fills its frame, cut at the sides it is too long for.
    #[test]
    fn a_photo_fills_its_frame() {
        let part = cut(egui::vec2(200.0, 100.0), egui::vec2(50.0, 50.0));
        assert_eq!((part.width(), part.height()), (0.5, 1.0));
        let part = cut(egui::vec2(100.0, 200.0), egui::vec2(100.0, 50.0));
        assert_eq!((part.width(), part.height()), (1.0, 0.25));
    }
}
