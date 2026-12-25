//! The Catalogue's shelves as a grid of pictures (#2081): what stands where,
//! and drawing the part of it that is in view.
//!
//! A shelf holds up to four hundred things, so the grid is laid out in numbers
//! ([`Grid::lines`]) and only the lines in view are drawn - which is also what
//! asks for their pictures ([`crate::ui::shelf_pictures`]).

use std::ops::Range;

use bevy_egui::egui;

use crate::catalogue::shelves::Shelf;
use crate::catalogue::{Thing, search_all};
use crate::ui::shelf_pictures::{Pictures, Tile, size_words};

/// The narrowest a tile is drawn, in points; tiles share what is left over.
const TILE_MIN: f32 = 92.0;
/// Between two tiles.
const GAP: f32 = 6.0;
/// Under a picture: two short lines of its name.
const NAME_HEIGHT: f32 = 30.0;
/// A heading and the air above it.
const HEADING_HEIGHT: f32 = 28.0;

/// What a grid shows: one shelf, or what was typed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Showing {
    Shelf(Shelf),
    Search(String),
}

/// The things of a grid in the order they are shown, and the headings among
/// them.
pub(crate) struct Grid {
    pub(crate) showing: Showing,
    pub(crate) things: Vec<(Thing, Shelf)>,
    sections: Vec<(Option<&'static str>, Range<usize>)>,
}

/// One line of a grid at a given width.
#[derive(Clone, Debug, PartialEq)]
enum Line {
    Heading(&'static str),
    Tiles(Range<usize>),
}

impl Grid {
    pub(crate) fn new(showing: Showing) -> Self {
        let mut things = Vec::new();
        let mut sections = Vec::new();
        match &showing {
            Showing::Shelf(shelf) => {
                for (heading, found) in shelf.sections() {
                    let start = things.len();
                    things.extend(found.into_iter().map(|thing| (thing, *shelf)));
                    sections.push((Some(heading), start..things.len()));
                }
            }
            Showing::Search(words) => {
                things.extend(
                    search_all(words)
                        .into_iter()
                        .map(|thing| (thing, Shelf::of(thing))),
                );
                sections.push((None, 0..things.len()));
            }
        }
        Self {
            showing,
            things,
            sections,
        }
    }

    /// Every line with its top edge and its height, for `columns` tiles of
    /// `tile_height` side by side; the second number is where the last ends.
    fn lines(&self, columns: usize, tile_height: f32) -> (Vec<(f32, f32, Line)>, f32) {
        let columns = columns.max(1);
        let mut lines = Vec::new();
        let mut y = 0.0;
        for (heading, range) in &self.sections {
            if let Some(heading) = heading {
                lines.push((y, HEADING_HEIGHT, Line::Heading(heading)));
                y += HEADING_HEIGHT;
            }
            for start in range.clone().step_by(columns) {
                let end = (start + columns).min(range.end);
                lines.push((y, tile_height, Line::Tiles(start..end)));
                y += tile_height + GAP;
            }
        }
        (lines, y)
    }
}

/// How many tiles stand side by side in `width`, and how wide each is.
fn columns(width: f32) -> (usize, f32) {
    let count = (((width + GAP) / (TILE_MIN + GAP)).floor() as usize).max(1);
    let wide = (width - GAP * (count as f32 - 1.0)) / count as f32;
    // On a wide window a picture is not drawn larger than it was made.
    (count, wide.min(128.0))
}

/// What a person did to a tile.
pub(crate) enum GridAct {
    Pick(&'static str),
    /// Pulled out of the window, to be dropped in the world or on a person.
    Drag(&'static str),
}

/// Draw the grid in the space there is. With `drags` a tile can be pulled out;
/// without it a pull scrolls, as a finger expects.
pub(crate) fn draw(
    ui: &mut egui::Ui,
    grid: &Grid,
    pictures: &mut Pictures<'_>,
    selected: Option<&str>,
    drags: bool,
) -> Option<GridAct> {
    let mut act = None;
    egui::ScrollArea::vertical()
        // Each shelf keeps its own place; what is typed starts at the top.
        .id_salt(("catalogue_grid", format!("{:?}", grid.showing)))
        .auto_shrink([false, false])
        .show_viewport(ui, |ui, viewport| {
            let (count, wide) = columns(ui.available_width());
            let tile = egui::vec2(wide, wide + NAME_HEIGHT);
            let (lines, end) = grid.lines(count, tile.y);
            ui.set_height(end);
            let origin = ui.min_rect().min;
            for (top, high, line) in &lines {
                if top + high < viewport.top() || *top > viewport.bottom() {
                    continue;
                }
                match line {
                    Line::Heading(heading) => heading_line(ui, origin, *top, heading),
                    Line::Tiles(range) => {
                        for (at, index) in range.clone().enumerate() {
                            let corner = origin + egui::vec2(at as f32 * (wide + GAP), *top);
                            let (thing, shelf) = grid.things[index];
                            let rect = egui::Rect::from_min_size(corner, tile);
                            let is_selected = selected == Some(thing.slug());
                            let done =
                                draw_tile(ui, rect, thing, shelf, pictures, is_selected, drags);
                            act = done.or(act.take());
                        }
                    }
                }
            }
        });
    act
}

fn heading_line(ui: &egui::Ui, origin: egui::Pos2, top: f32, heading: &str) {
    ui.painter().text(
        origin + egui::vec2(0.0, top + HEADING_HEIGHT - 5.0),
        egui::Align2::LEFT_BOTTOM,
        heading,
        egui::TextStyle::Body.resolve(ui.style()),
        crate::ui::theme::current(ui.ctx()).text_strong,
    );
}

fn draw_tile(
    ui: &mut egui::Ui,
    rect: egui::Rect,
    thing: Thing,
    shelf: Shelf,
    pictures: &mut Pictures<'_>,
    selected: bool,
    drags: bool,
) -> Option<GridAct> {
    let slug = thing.slug();
    let sense = if drags {
        egui::Sense::click_and_drag()
    } else {
        egui::Sense::click()
    };
    let response = ui.interact(rect, ui.id().with(("tile", slug)), sense);
    response.widget_info(|| {
        egui::WidgetInfo::selected(egui::WidgetType::Button, true, selected, thing.name())
    });
    let theme = crate::ui::theme::current(ui.ctx());
    let side = rect.width();
    let picture = egui::Rect::from_min_size(rect.min, egui::vec2(side, side));
    let tile = pictures.tile(ui.ctx(), shelf, slug);
    let name_in = |ui: &egui::Ui, area: egui::Rect, rows: usize, color| {
        let mut job = egui::text::LayoutJob::simple(
            thing.name().to_owned(),
            egui::TextStyle::Small.resolve(ui.style()),
            color,
            area.width(),
        );
        job.wrap.max_rows = rows;
        job.halign = egui::Align::Center;
        let galley = ui.fonts_mut(|fonts| fonts.layout_job(job));
        let down = if rows > 2 {
            (area.height() - galley.size().y) / 2.0
        } else {
            0.0
        };
        ui.painter()
            .galley(area.center_top() + egui::vec2(0.0, down), galley, color);
    };
    let painter = ui.painter();
    match tile {
        Tile::Picture(texture, uv) => {
            painter.add(
                egui::epaint::RectShape::filled(picture, 6.0, egui::Color32::WHITE)
                    .with_texture(texture, uv),
            );
        }
        Tile::Coming | Tile::Nameless => {
            painter.rect_filled(picture, 6.0, theme.chart_fill);
        }
    }
    if matches!(tile, Tile::Nameless) {
        // No picture: the name stands where it would be, once.
        name_in(ui, picture.shrink(6.0), 4, theme.text_strong);
    } else {
        let under = egui::Rect::from_min_max(
            egui::pos2(rect.left() + 2.0, picture.bottom() + 2.0),
            rect.max,
        );
        name_in(ui, under, 2, theme.text_strong);
    }
    let edge = if selected {
        Some((2.0, theme.accent))
    } else if response.hovered() || response.has_focus() {
        Some((1.0, theme.text_weak))
    } else {
        None
    };
    if let Some((width, color)) = edge {
        ui.painter().rect_stroke(
            picture,
            6.0,
            egui::Stroke::new(width, color),
            egui::StrokeKind::Inside,
        );
    }
    let size = pictures.size_cm(shelf, slug);
    let response = response.on_hover_ui(|ui| {
        ui.set_max_width(260.0);
        ui.strong(thing.name());
        if let Some(size) = size {
            ui.label(size_words(size));
        }
    });
    if response.drag_started() {
        Some(GridAct::Drag(slug))
    } else if response.clicked() {
        Some(GridAct::Pick(slug))
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// At every width each thing stands in one line, in order, and no line
    /// lies on another.
    #[test]
    fn a_grid_holds_everything_once_at_any_width() {
        for showing in Shelf::ALL
            .into_iter()
            .map(Showing::Shelf)
            .chain([Showing::Search("tree".into())])
        {
            let grid = Grid::new(showing);
            assert!(!grid.things.is_empty());
            for count in [1, 2, 5, 13] {
                let (lines, end) = grid.lines(count, 120.0);
                let mut next = 0;
                let mut bottom = 0.0;
                for (top, high, line) in lines {
                    assert!(top >= bottom, "{line:?} lies on the line before it");
                    bottom = top + high;
                    if let Line::Tiles(range) = line {
                        assert_eq!(range.start, next);
                        assert!(range.len() <= count);
                        next = range.end;
                    }
                }
                assert_eq!(next, grid.things.len());
                assert!(end >= bottom);
            }
        }
    }

    #[test]
    fn tiles_fill_the_width_and_are_never_too_small() {
        for width in [60.0_f32, 92.0, 190.0, 320.0, 700.0, 1900.0] {
            let (count, wide) = columns(width);
            assert!(count >= 1);
            assert!(count as f32 * wide + GAP * (count as f32 - 1.0) <= width + 0.5);
            assert!(wide >= TILE_MIN.min(width) - 0.5, "{wide} of {width}");
        }
    }
}
