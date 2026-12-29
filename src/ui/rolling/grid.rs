//! The candidates as tiles, and the strip of earlier rolls.
//!
//! One tile has the keyboard for all of them: the arrows walk over them and
//! pick, and while one is in focus the window's own keys are heard
//! ([`has_keyboard`]) - never else, as the same keys walk the visitor about.

use bevy_egui::egui;

use crate::ui::theme;

/// A picture a tile can show: one of egui's own, or one that Bevy drew.
pub(crate) trait Shown {
    fn texture(&self) -> egui::TextureId;
}

impl Shown for egui::TextureHandle {
    fn texture(&self) -> egui::TextureId {
        self.id()
    }
}

impl Shown for egui::TextureId {
    fn texture(&self) -> egui::TextureId {
        *self
    }
}

/// What a tile shows.
pub(crate) struct Tile<'a, P = egui::TextureHandle> {
    /// `None` while it is being made.
    pub name: Option<&'a str>,
    pub picture: Option<&'a P>,
    /// The picture is of a moment ago.
    pub old: bool,
    /// A word in the corner of its picture.
    pub mark: Option<&'a str>,
}

/// What a person did to the tiles.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum GridAct {
    Pick(usize),
    /// Asked for more than a look: twice clicked, or Enter on the picked one.
    Open(usize),
    /// Esc. A tile has the keyboard from the start, so that the first press
    /// has to mean the window and not the focus.
    Leave,
}

/// The room between two tiles, and the height of a name (points).
const GAP: f32 = 8.0;
const NAME: f32 = 20.0;
/// How high a picture is for its width: a world's. A window whose pictures
/// stand upright says its own ([`tiles_of`]).
pub(crate) const SHAPE: f32 = 2.0 / 3.0;

/// How many tiles stand beside each other in `room`, and how wide each is: as
/// makes them largest, but rows that all are full may be a little smaller.
fn layout(count: usize, shape: f32, room: egui::Vec2) -> (usize, f32) {
    let wide = |columns: usize| {
        let rows = count.div_ceil(columns) as f32;
        let by_width = (room.x - GAP * (columns as f32 - 1.0)) / columns as f32;
        let by_height = ((room.y - GAP * (rows - 1.0)) / rows - NAME) / shape;
        by_width.min(by_height)
    };
    (1..=count.max(1))
        .map(|columns| (columns, wide(columns)))
        .max_by(|a, b| {
            let worth = |(columns, wide): &(usize, f32)| match count.is_multiple_of(*columns) {
                true => *wide,
                false => wide * 0.85,
            };
            worth(a).total_cmp(&worth(b))
        })
        .map(|(columns, wide)| (columns, wide.max(24.0)))
        .unwrap_or((1, 24.0))
}

/// How broad `count` tiles stand in `room`.
pub(crate) fn breadth(count: usize, room: egui::Vec2) -> f32 {
    breadth_of(count, SHAPE, room)
}

/// [`breadth`] of pictures `shape` high for their width.
pub(crate) fn breadth_of(count: usize, shape: f32, room: egui::Vec2) -> f32 {
    let (columns, wide) = layout(count, shape, room);
    columns as f32 * (wide + GAP) - GAP
}

/// How high `count` tiles stand in `wide`, with as many beside each other as
/// are not narrower than `least`.
pub(crate) fn height_of(count: usize, shape: f32, wide: f32, least: f32) -> f32 {
    let columns = ((wide + GAP) / (least + GAP)) as usize;
    let columns = columns.clamp(1, count.max(1));
    let rows = count.div_ceil(columns) as f32;
    let one = (wide - GAP * (columns as f32 - 1.0)) / columns as f32;
    rows * (one * shape + NAME + GAP) - GAP
}

/// Where the arrows lead from `at`, of `count` tiles in `columns`.
fn step(at: usize, count: usize, columns: usize, right: i32, down: i32) -> usize {
    let to = at as i32 + right + down * columns as i32;
    if (0..count as i32).contains(&to) {
        to as usize
    } else {
        at
    }
}

/// The id of the tile that has the keyboard: a window gives it the focus as
/// it opens, and asks whether its own keys are meant.
pub(crate) fn tile_id(grid: egui::Id, tile: usize) -> egui::Id {
    grid.with(("tile", tile))
}

/// Whether a tile of `grid` has the keyboard.
pub(crate) fn has_keyboard(ctx: &egui::Context, grid: egui::Id, count: usize) -> bool {
    let focus = ctx.memory(|memory| memory.focused());
    focus.is_some_and(|id| (0..count).any(|tile| tile_id(grid, tile) == id))
}

/// The tile a number key was pressed for: the first nine have one.
pub(crate) fn by_number(input: &egui::InputState) -> Option<usize> {
    let numbers = [
        egui::Key::Num1,
        egui::Key::Num2,
        egui::Key::Num3,
        egui::Key::Num4,
        egui::Key::Num5,
        egui::Key::Num6,
        egui::Key::Num7,
        egui::Key::Num8,
        egui::Key::Num9,
    ];
    numbers.into_iter().position(|key| input.key_pressed(key))
}

/// Draw the tiles in all the room there is. `hint` is a tile's hover text.
pub(crate) fn tiles<P: Shown>(
    ui: &mut egui::Ui,
    grid: egui::Id,
    tiles: &[Tile<'_, P>],
    picked: usize,
    hint: &str,
) -> Option<GridAct> {
    tiles_of(ui, grid, SHAPE, tiles, picked, hint)
}

/// [`tiles`] whose pictures are `shape` high for their width.
pub(crate) fn tiles_of<P: Shown>(
    ui: &mut egui::Ui,
    grid: egui::Id,
    shape: f32,
    tiles: &[Tile<'_, P>],
    picked: usize,
    hint: &str,
) -> Option<GridAct> {
    let mut act = None;
    let room = ui.available_size();
    let (columns, wide) = layout(tiles.len(), shape, room);
    let size = egui::vec2(wide, wide * shape + NAME);
    let across = columns as f32 * (wide + GAP) - GAP;
    let origin = ui.min_rect().min + egui::vec2(((room.x - across) * 0.5).max(0.0), 0.0);
    // Read once: an arrow gives the keyboard to a tile further on in the loop,
    // which would take the same press again.
    let keyboard = ui.memory(|memory| memory.focused());
    for (at, tile) in tiles.iter().enumerate() {
        let cell = egui::vec2((at % columns) as f32, (at / columns) as f32);
        let corner = origin + cell * (size + egui::Vec2::splat(GAP));
        let rect = egui::Rect::from_min_size(corner, size);
        let response = ui.interact(rect, tile_id(grid, at), egui::Sense::click());
        response.widget_info(|| {
            let name = tile.name.unwrap_or("Coming");
            egui::WidgetInfo::selected(egui::WidgetType::Button, true, at == picked, name)
        });
        draw(ui, rect, shape, tile, at == picked, &response);
        if keyboard == Some(response.id) {
            // The arrows and Esc are the tiles' own; Tab leads out of them.
            ui.memory_mut(|memory| {
                let filter = egui::EventFilter {
                    horizontal_arrows: true,
                    vertical_arrows: true,
                    escape: true,
                    ..Default::default()
                };
                memory.set_focus_lock_filter(response.id, filter);
            });
            let pressed = |key| ui.input(|input| input.key_pressed(key));
            let way = |more, less| i32::from(pressed(more)) - i32::from(pressed(less));
            let right = way(egui::Key::ArrowRight, egui::Key::ArrowLeft);
            let down = way(egui::Key::ArrowDown, egui::Key::ArrowUp);
            let to = step(at, tiles.len(), columns, right, down);
            if to != at {
                ui.memory_mut(|memory| memory.request_focus(tile_id(grid, to)));
                act = Some(GridAct::Pick(to));
            } else if pressed(egui::Key::Enter) && at == picked {
                act = Some(GridAct::Open(at));
            } else if pressed(egui::Key::Escape) {
                act = Some(GridAct::Leave);
            }
        }
        if response.double_clicked() {
            act = Some(GridAct::Open(at));
        } else if response.clicked() && act.is_none() {
            response.request_focus();
            if at != picked {
                act = Some(GridAct::Pick(at));
            }
        }
        response.on_hover_text(hint);
    }
    ui.advance_cursor_after_rect(egui::Rect::from_min_size(ui.min_rect().min, room));
    act
}

fn draw<P: Shown>(
    ui: &egui::Ui,
    rect: egui::Rect,
    shape: f32,
    tile: &Tile<'_, P>,
    picked: bool,
    response: &egui::Response,
) {
    let theme = theme::current(ui.ctx());
    let high = rect.width() * shape;
    let frame = egui::Rect::from_min_size(rect.min, egui::vec2(rect.width(), high));
    picture(ui, frame, tile.picture, tile.old);
    if tile.picture.is_none() {
        coming(ui, frame);
    }
    if let Some(mark) = tile.mark {
        let font = egui::TextStyle::Small.resolve(ui.style());
        let color = theme.accent_fill_text;
        let text = ui.painter().layout_no_wrap(mark.to_owned(), font, color);
        let corner = frame.min + egui::vec2(6.0, 6.0);
        let behind = egui::Rect::from_min_size(corner, text.size() + egui::vec2(8.0, 4.0));
        ui.painter().rect_filled(behind, 4.0, theme.accent_fill);
        ui.painter()
            .galley(corner + egui::vec2(4.0, 2.0), text, color);
    }
    let edge = if picked {
        Some(egui::Stroke::new(2.0, theme.accent))
    } else if response.hovered() || response.has_focus() {
        Some(egui::Stroke::new(1.0, theme.text_weak))
    } else {
        None
    };
    if let Some(edge) = edge {
        ui.painter()
            .rect_stroke(frame, 6.0, edge, egui::StrokeKind::Inside);
    }
    if picked && response.has_focus() {
        // The keyboard is here: a second line round it.
        let out = frame.expand(2.5);
        let faint = egui::Stroke::new(1.0, theme.text_weak);
        ui.painter()
            .rect_stroke(out, 8.0, faint, egui::StrokeKind::Inside);
    }
    if let Some(name) = tile.name {
        let color = if tile.old {
            theme.text_weak
        } else if picked {
            theme.accent
        } else {
            theme.text_strong
        };
        let below = egui::pos2(frame.center().x, frame.bottom() + 3.0);
        elided(ui, below, rect.width(), name, color);
    }
}

/// `text` in one row under `top`, in the middle, cut where it does not fit.
fn elided(ui: &egui::Ui, top: egui::Pos2, wide: f32, text: &str, color: egui::Color32) {
    let font = egui::TextStyle::Body.resolve(ui.style());
    let mut job = egui::text::LayoutJob::simple_singleline(text.to_owned(), font, color);
    job.wrap = egui::text::TextWrapping::truncate_at_width(wide);
    let galley = ui.painter().layout_job(job);
    let left = top.x - galley.size().x * 0.5;
    ui.painter().galley(egui::pos2(left, top.y), galley, color);
}

/// All of a picture.
const ALL: egui::Rect = egui::Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1.0, 1.0));

/// `texture` filling `rect` on a plain ground, fainter while it is `old`.
pub(crate) fn picture<P: Shown>(ui: &egui::Ui, rect: egui::Rect, texture: Option<&P>, old: bool) {
    part_of_picture(ui, rect, ALL, texture, old);
}

/// [`picture`] of the `part` of `texture`, in shares of its sides.
pub(crate) fn part_of_picture<P: Shown>(
    ui: &egui::Ui,
    rect: egui::Rect,
    part: egui::Rect,
    texture: Option<&P>,
    old: bool,
) {
    let theme = theme::current(ui.ctx());
    ui.painter().rect_filled(rect, 6.0, theme.chart_fill);
    let Some(texture) = texture else { return };
    let tint = if old {
        egui::Color32::from_white_alpha(170)
    } else {
        egui::Color32::WHITE
    };
    let shown = egui::epaint::RectShape::filled(rect, 6.0, tint);
    ui.painter()
        .add(shown.with_texture(texture.texture(), part));
}

/// Three dots that come and go: something is being made here.
pub(crate) fn coming(ui: &egui::Ui, rect: egui::Rect) {
    let color = theme::current(ui.ctx()).text_weak;
    let time = ui.input(|input| input.time);
    for dot in 0..3 {
        let swell = ((time * 4.0 - f64::from(dot) * 0.9).sin() * 0.5 + 0.5) as f32;
        let at = rect.center() + egui::vec2((dot as f32 - 1.0) * 10.0, 0.0);
        ui.painter().circle_filled(
            at,
            1.5 + 1.5 * swell,
            color.gamma_multiply(0.4 + 0.6 * swell),
        );
    }
}

/// The strip of earlier rolls: a small picture for each, the open one marked
/// and kept in sight. The one that was clicked.
pub(crate) fn strip<P: Shown>(
    ui: &mut egui::Ui,
    rolls: &[(Option<&P>, Option<&str>, bool)],
    high: f32,
) -> Option<usize> {
    let size = egui::vec2(high / SHAPE, high);
    strip_of(ui, size, |_| ALL, rolls)
}

/// [`strip`] of pictures of a `size`, each of the part of its roll's picture
/// that `part` says.
pub(crate) fn strip_of<P: Shown>(
    ui: &mut egui::Ui,
    size: egui::Vec2,
    part: impl Fn(usize) -> egui::Rect,
    rolls: &[(Option<&P>, Option<&str>, bool)],
) -> Option<usize> {
    let mut clicked = None;
    egui::ScrollArea::horizontal()
        .id_salt("earlier rolls")
        .auto_shrink([false, true])
        .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 5.0;
                for (at, (texture, name, open)) in rolls.iter().enumerate() {
                    let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click());
                    let name = name.unwrap_or("An earlier roll");
                    response.widget_info(|| {
                        let kind = egui::WidgetType::Button;
                        egui::WidgetInfo::selected(kind, true, *open, format!("Roll {}", at + 1))
                    });
                    part_of_picture(ui, rect, part(at), *texture, false);
                    let theme = theme::current(ui.ctx());
                    let edge = if *open {
                        egui::Stroke::new(2.0, theme.accent)
                    } else if response.hovered() || response.has_focus() {
                        egui::Stroke::new(1.0, theme.text_strong)
                    } else {
                        egui::Stroke::new(1.0, theme.border)
                    };
                    ui.painter()
                        .rect_stroke(rect, 4.0, edge, egui::StrokeKind::Inside);
                    let seen = ui.clip_rect().x_range();
                    if *open && !(seen.contains(rect.left()) && seen.contains(rect.right())) {
                        response.scroll_to_me(None);
                    }
                    if response.clicked() {
                        clicked = Some(at);
                    }
                    response.on_hover_text(name);
                }
            });
        });
    clicked
}

#[cfg(test)]
mod tests {
    use super::*;

    /// In any room the tiles are as large as they can be and all in it.
    #[test]
    fn the_tiles_fill_the_room() {
        for (room, columns) in [
            ([620.0, 330.0], 3),
            ([300.0, 420.0], 2),
            ([200.0, 800.0], 1),
            ([1200.0, 150.0], 6),
        ] {
            let (met, wide) = layout(6, SHAPE, room.into());
            assert_eq!(met, columns, "{room:?}");
            let rows = 6usize.div_ceil(met) as f32;
            assert!(met as f32 * (wide + GAP) - GAP <= room[0] + 0.1);
            assert!(rows * (wide * SHAPE + NAME + GAP) - GAP <= room[1] + 0.1);
        }
    }

    /// Nine upright ones make a square wherever a window is about as broad as
    /// it is high.
    #[test]
    fn nine_leave_no_hole() {
        for room in [[527.0, 750.0], [551.0, 530.0], [300.0, 450.0]] {
            assert_eq!(layout(9, 4.0 / 3.0, room.into()).0, 3, "{room:?}");
        }
    }

    #[test]
    fn the_arrows_stay_on_the_tiles() {
        assert_eq!(step(0, 6, 3, 1, 0), 1);
        assert_eq!(step(1, 6, 3, 0, 1), 4);
        assert_eq!(step(5, 6, 3, 1, 0), 5);
        assert_eq!(step(4, 6, 3, 0, 1), 4);
        assert_eq!(step(0, 6, 3, 0, -1), 0);
    }

    /// What the keys do while a tile has the keyboard: egui would take Esc and
    /// the arrows for itself.
    #[test]
    fn a_tile_with_the_keyboard_is_told_of_its_keys() {
        use crate::ui::headless::Headless as _;
        let ctx = egui::Context::default();
        let grid = egui::Id::new("tiles");
        let six: [Tile<'_>; 6] = std::array::from_fn(|_| Tile {
            name: None,
            picture: None,
            old: false,
            mark: None,
        });
        let mut acts = Vec::new();
        let keys = [
            None,
            None,
            Some(egui::Key::ArrowRight),
            Some(egui::Key::Enter),
            Some(egui::Key::Escape),
        ];
        for (frame, key) in keys.into_iter().enumerate() {
            let events = key.map(|key| egui::Event::Key {
                key,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Default::default(),
            });
            let size = egui::vec2(900.0, 600.0);
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, size)),
                events: events.into_iter().collect(),
                ..Default::default()
            };
            // The arrow has picked the second one.
            let picked = usize::from(!acts.is_empty());
            ctx.run_headless(input, |ui| {
                acts.extend(tiles(ui, grid, &six, picked, "A tile"));
                if frame == 0 {
                    ui.memory_mut(|memory| memory.request_focus(tile_id(grid, 0)));
                }
            });
        }
        assert_eq!(acts, [GridAct::Pick(1), GridAct::Open(1), GridAct::Leave]);
        assert!(has_keyboard(&ctx, grid, 6));
    }
}
