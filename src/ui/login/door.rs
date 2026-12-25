//! The front door's own look (#2077): the worlds to visit as a grid of
//! pictures, the one line of news, and the ring round the item the keyboard
//! has chosen.
//!
//! The door leads with the worlds, because somebody who has never seen the
//! app came to see one; signing in stands under them, small. Everything on
//! the screen is one column that scrolls when it does not fit (`login_ui`),
//! so nothing is left out on a small screen and nothing lies on anything.

use bevy::asset::io::Reader;
use bevy::asset::{AssetLoader, LoadContext};
use bevy::ecs::system::SystemParam;
use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use bevy_egui::egui;

use super::worlds::{DoorList, ShownWorld};
use crate::config::ui::login as cfg;
use crate::ui::theme::Theme;

/// A picture of a world on the door's list, decoded for egui.
#[derive(Asset, TypePath, Debug)]
pub struct DoorPicture(egui::ColorImage);

/// Reads a [`DoorPicture`]: one of the small JPEGs in `assets/door/`. Its own
/// loader and not Bevy's image one, which this app builds without JPEG.
#[derive(Default, TypePath)]
pub struct DoorPictureLoader;

/// Why a door picture did not load.
#[derive(Debug)]
pub struct DoorPictureError(String);

impl std::fmt::Display for DoorPictureError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for DoorPictureError {}

fn decode(bytes: &[u8]) -> Result<DoorPicture, DoorPictureError> {
    let picture = image::load_from_memory_with_format(bytes, image::ImageFormat::Jpeg)
        .map_err(|e| DoorPictureError(e.to_string()))?
        .to_rgb8();
    let size = [picture.width() as usize, picture.height() as usize];
    Ok(DoorPicture(egui::ColorImage::from_rgb(
        size,
        picture.as_raw(),
    )))
}

impl AssetLoader for DoorPictureLoader {
    type Asset = DoorPicture;
    type Settings = ();
    type Error = DoorPictureError;

    async fn load(
        &self,
        reader: &mut dyn Reader,
        _: &(),
        _: &mut LoadContext<'_>,
    ) -> Result<DoorPicture, DoorPictureError> {
        let mut bytes = Vec::new();
        reader
            .read_to_end(&mut bytes)
            .await
            .map_err(|e| DoorPictureError(e.to_string()))?;
        decode(&bytes)
    }

    fn extensions(&self) -> &[&str] {
        &["jpg"]
    }
}

/// Where one picture stands.
enum Picture {
    Loading(Handle<DoorPicture>),
    Ready(egui::TextureHandle),
}

/// The pictures this showing of the door has asked for, by file name. Asked
/// for when their world is first drawn, so somebody who never sees the list
/// downloads none; dropped once the visit's world is loaded, whose loading
/// page shows its own ([`forget_pictures`]).
#[derive(Resource, Default)]
pub struct DoorPictures(HashMap<&'static str, Picture>);

/// What drawing a picture needs. The parts are optional so a harness without
/// an asset server draws the door too, with its pictures' places empty.
#[derive(SystemParam)]
pub struct Pictures<'w> {
    kept: Option<ResMut<'w, DoorPictures>>,
    loaded: Option<ResMut<'w, Assets<DoorPicture>>>,
    server: Option<Res<'w, AssetServer>>,
}

impl Pictures<'_> {
    /// The picture in `file`, asked for on the first call; `None` until it is
    /// here.
    pub(crate) fn get(
        &mut self,
        ctx: &egui::Context,
        file: &'static str,
    ) -> Option<egui::TextureId> {
        let kept = self.kept.as_deref_mut()?;
        let picture = match kept.0.entry(file) {
            bevy::platform::collections::hash_map::Entry::Occupied(e) => e.into_mut(),
            bevy::platform::collections::hash_map::Entry::Vacant(e) => {
                let server = self.server.as_deref()?;
                e.insert(Picture::Loading(server.load(format!("door/{file}"))))
            }
        };
        if let Picture::Loading(handle) = picture
            && let Some(assets) = self.loaded.as_deref_mut()
            && let Some(image) = assets.remove(&*handle)
        {
            let texture = ctx.load_texture(file, image.0, egui::TextureOptions::LINEAR);
            *picture = Picture::Ready(texture);
        }
        match picture {
            Picture::Ready(texture) => Some(texture.id()),
            Picture::Loading(_) => None,
        }
    }
}

/// `OnExit(Loading)` and `OnExit(InGame)`: the pictures go with the last
/// screen that shows them.
pub fn forget_pictures(mut pictures: ResMut<DoorPictures>) {
    pictures.0.clear();
}

/// The door's pictures: the asset, its loader and the ones kept.
pub fn register(app: &mut App) {
    app.init_asset::<DoorPicture>()
        .init_asset_loader::<DoorPictureLoader>()
        .init_resource::<DoorPictures>()
        .add_systems(OnExit(crate::state::AppState::Loading), forget_pictures)
        .add_systems(OnExit(crate::state::AppState::InGame), forget_pictures);
}

/// How many tiles stand side by side in `width` for `count` worlds, and how
/// wide each is. As many as fit, evened out over the rows: seven in a width
/// for five stand four and three, not five and two. Pure.
pub fn grid(width: f32, count: usize) -> (usize, f32) {
    let gap = cfg::TILE_GAP;
    let fit = (((width + gap) / (cfg::TILE_MIN_WIDTH + gap)).floor() as usize).max(1);
    let count = count.max(1);
    let rows = count.div_ceil(fit);
    let across = count.div_ceil(rows);
    let each = (width - gap * (across - 1) as f32) / across as f32;
    (across, each.min(cfg::TILE_MAX_WIDTH).floor())
}

/// One world's words, laid out for a tile `width` wide.
struct Words {
    name: std::sync::Arc<egui::Galley>,
    by: std::sync::Arc<egui::Galley>,
    line: std::sync::Arc<egui::Galley>,
}

impl Words {
    fn lay_out(ui: &egui::Ui, world: &ShownWorld, width: f32, theme: &Theme) -> Self {
        let small = egui::TextStyle::Small.resolve(ui.style());
        let name = egui::FontId::proportional(cfg::TILE_NAME_SIZE);
        let painter = ui.painter();
        Self {
            name: painter.layout(world.name.to_owned(), name, theme.text_strong, width),
            by: painter.layout(world.by_line(), small.clone(), theme.text_weak, width),
            line: painter.layout(
                world.line.to_owned(),
                small,
                ui.visuals().text_color(),
                width,
            ),
        }
    }

    fn height(&self) -> f32 {
        self.name.size().y + self.by.size().y + self.line.size().y + cfg::TILE_WORD_GAP
    }
}

/// The door's worlds to visit (#1984, #2077): the heading, the line saying
/// who built them, and a tile per world - its picture, its name, "by
/// @handle" and its line - each one press from being inside. While the
/// owners' settings are still being read the tiles' places stand empty, so
/// their arrival moves nothing below them; when they could not be read, a
/// line says so with a button to ask again. Every tile greyed, with `greyed`
/// on its hover, while that is `Some`.
pub fn worlds_grid(
    ui: &mut egui::Ui,
    list: DoorList<'_>,
    pictures: &mut Pictures<'_>,
    greyed: Option<&'static str>,
    theme: &Theme,
) -> GridPress {
    if matches!(list, DoorList::Shown([])) {
        return GridPress::None;
    }
    ui.horizontal_wrapped(|ui| {
        ui.label(
            egui::RichText::new(super::worlds::HEADING)
                .size(cfg::WORLDS_HEADING_SIZE)
                .strong(),
        );
        ui.label(
            egui::RichText::new(super::worlds::AGENT_LINE)
                .small()
                .color(theme.text_weak),
        );
    });
    ui.add_space(6.0);
    let mut press = GridPress::None;
    match list {
        DoorList::Failed => {
            ui.horizontal_wrapped(|ui| {
                ui.label("The worlds could not be fetched just now.");
                if ui.button("Try again").clicked() {
                    press = GridPress::Again;
                }
            });
        }
        DoorList::Pending => {
            let (across, width) = grid(ui.available_width(), super::worlds::ROSTER.len());
            let height = width / picture_aspect(ui.ctx()) + cfg::TILE_WORDS_GUESS;
            rows(ui, super::worlds::ROSTER.len(), across, |ui, _| {
                let (rect, _) =
                    ui.allocate_exact_size(egui::vec2(width, height), egui::Sense::hover());
                let picture = picture_rect(rect, picture_aspect(ui.ctx()));
                ui.painter()
                    .rect_filled(picture, cfg::TILE_RADIUS, theme.chart_fill);
            });
        }
        DoorList::Shown(shown) => {
            let (across, width) = grid(ui.available_width(), shown.len());
            let words: Vec<Words> = shown
                .iter()
                .map(|world| Words::lay_out(ui, world, width - 2.0 * cfg::TILE_PAD, theme))
                .collect();
            // One height for all, so the rows line up.
            let tallest = words.iter().map(Words::height).fold(0.0, f32::max);
            let size = egui::vec2(width, width / picture_aspect(ui.ctx()) + tallest);
            rows(ui, shown.len(), across, |ui, index| {
                let world = &shown[index];
                let texture = pictures.get(ui.ctx(), world.picture);
                let clicked = ui
                    .push_id(("door-world", world.did), |ui| {
                        ui.add_enabled_ui(greyed.is_none(), |ui| {
                            tile(ui, world, &words[index], size, texture, theme)
                        })
                        .inner
                        .on_disabled_hover_text(greyed.unwrap_or_default())
                        .clicked()
                    })
                    .inner;
                if clicked {
                    press = GridPress::World(world.did);
                }
            });
        }
    }
    press
}

/// What was pressed in the grid.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GridPress {
    None,
    /// The world of this account.
    World(&'static str),
    /// "Try again", after the list could not be read.
    Again,
}

/// `count` items, `across` to a row.
fn rows(
    ui: &mut egui::Ui,
    count: usize,
    across: usize,
    mut item: impl FnMut(&mut egui::Ui, usize),
) {
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing = egui::Vec2::splat(cfg::TILE_GAP);
        for first in (0..count).step_by(across) {
            ui.horizontal_top(|ui| {
                for index in first..(first + across).min(count) {
                    item(ui, index);
                }
            });
        }
    });
}

/// The shape a tile's picture has in this window, wide over high.
fn picture_aspect(ctx: &egui::Context) -> f32 {
    if ctx.content_rect().height() < cfg::LOW_WINDOW {
        cfg::TILE_PICTURE_ASPECT_LOW
    } else {
        cfg::TILE_PICTURE_ASPECT
    }
}

/// The part of a picture that fills a place of the shape `aspect` without
/// being squeezed: the whole width, and the middle of its height.
fn picture_uv(aspect: f32) -> egui::Rect {
    let shown = (cfg::TILE_PICTURE_ASPECT / aspect).min(1.0);
    let cut = (1.0 - shown) / 2.0;
    egui::Rect::from_min_max(egui::pos2(0.0, cut), egui::pos2(1.0, 1.0 - cut))
}

/// The picture's part of a tile at `rect`: its top, the whole width.
fn picture_rect(rect: egui::Rect, aspect: f32) -> egui::Rect {
    egui::Rect::from_min_size(rect.min, egui::vec2(rect.width(), rect.width() / aspect))
}

/// One world of the list: a button that is its picture with the words under
/// it. A screen reader hears the words as the button's name.
fn tile(
    ui: &mut egui::Ui,
    world: &ShownWorld,
    words: &Words,
    size: egui::Vec2,
    texture: Option<egui::TextureId>,
    theme: &Theme,
) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click());
    let enabled = ui.is_enabled();
    response.widget_info(|| {
        egui::WidgetInfo::labeled(
            egui::WidgetType::Button,
            enabled,
            format!("{} {}. {}", world.name, world.by_line(), world.line),
        )
    });
    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        let lit = enabled && (response.hovered() || response.has_focus());
        let fill = if lit {
            ui.visuals().widgets.hovered.weak_bg_fill
        } else {
            theme.chart_fill
        };
        painter.rect_filled(rect, cfg::TILE_RADIUS, fill);
        let aspect = picture_aspect(ui.ctx());
        let picture = picture_rect(rect, aspect);
        if let Some(texture) = texture {
            let corners = egui::CornerRadius {
                nw: cfg::TILE_RADIUS,
                ne: cfg::TILE_RADIUS,
                sw: 0,
                se: 0,
            };
            painter.add(
                egui::epaint::RectShape::filled(picture, corners, egui::Color32::WHITE)
                    .with_texture(texture, picture_uv(aspect)),
            );
        }
        let mut at = picture.left_bottom() + egui::vec2(cfg::TILE_PAD, cfg::TILE_PAD);
        for galley in [&words.name, &words.by, &words.line] {
            // On the lighter ground of the chosen tile the small grey print
            // is hard to read, so there all of it is in the full colour.
            if lit {
                painter.galley_with_override_text_color(
                    at,
                    galley.clone(),
                    ui.visuals().strong_text_color(),
                );
            } else {
                painter.galley(at, galley.clone(), ui.visuals().text_color());
            }
            at.y += galley.size().y;
        }
    }
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// Whether the keyboard, and not the mouse or a finger, was used last: what
/// decides if the chosen item wears its ring, as a browser's `:focus-visible`
/// does. Kept in the context, read from this frame's events.
fn keyboard_leads(ctx: &egui::Context) -> bool {
    let id = egui::Id::new("keyboard-leads");
    let before = ctx.data(|d| d.get_temp(id)).unwrap_or(false);
    let now = ctx.input(|i| {
        i.events.iter().fold(before, |leads, event| match event {
            egui::Event::Key { pressed: true, .. } => true,
            egui::Event::PointerButton { pressed: true, .. } | egui::Event::Touch { .. } => false,
            _ => leads,
        })
    });
    if now != before {
        ctx.data_mut(|d| d.insert_temp(id, now));
    }
    now
}

/// A clear ring round the item the keyboard has chosen (#2077): on buttons
/// and headings egui marks it only with slightly brighter text, which nobody
/// can follow through a screen. Drawn over the item's own layer, a little
/// outside it so the ring stands on the card and not on the item's own
/// colour, in the theme's accent - and only while the keyboard leads
/// ([`keyboard_leads`]), so a mouse click leaves none. A newly chosen item is
/// scrolled into view.
pub fn focus_ring(ui: &mut egui::Ui, theme: &Theme) {
    let ctx = ui.ctx().clone();
    let leads = keyboard_leads(&ctx);
    let chosen = ctx.memory(|m| m.focused());
    let last = egui::Id::new("focus-ring-last");
    let before: Option<egui::Id> = ctx.data(|d| d.get_temp(last)).flatten();
    if chosen != before {
        ctx.data_mut(|d| d.insert_temp(last, chosen));
    }
    let Some(item) = chosen
        .filter(|_| leads)
        .and_then(|id| ctx.read_response(id))
    else {
        return;
    };
    if chosen != before {
        ui.scroll_to_rect(item.rect.expand(cfg::EDGE_PAD), None);
    }
    ctx.layer_painter(item.layer_id).rect_stroke(
        item.rect.expand(cfg::FOCUS_RING_GAP),
        cfg::TILE_RADIUS,
        egui::Stroke::new(cfg::FOCUS_RING_WIDTH, theme.accent),
        egui::StrokeKind::Outside,
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::headless::Headless as _;

    /// The rows are even and fill the width: seven worlds stand in one row
    /// on a laptop, four and three on a small window, in pairs on a phone.
    #[test]
    fn the_grid_evens_its_rows() {
        let across = |width| grid(width, 7).0;
        assert_eq!(across(1240.0), 7);
        assert_eq!(across(930.0), 4);
        assert_eq!(across(330.0), 2);
        assert_eq!(across(100.0), 1);
        for width in [326.0, 500.0, 780.0, 930.0, 1240.0] {
            let (across, each) = grid(width, 7);
            let used = each * across as f32 + cfg::TILE_GAP * (across - 1) as f32;
            assert!(used <= width, "{width}: {across} of {each}");
        }
    }

    /// Every world on the list has its picture in `assets/door`, small enough
    /// to be nothing beside the app's own download, and it decodes to the
    /// shape the tile gives it.
    #[test]
    fn every_world_has_its_small_picture() {
        let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/door");
        for world in super::super::worlds::ROSTER {
            let path = folder.join(world.picture);
            let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
            assert!(
                bytes.len() <= 40 * 1024,
                "{}: {} bytes",
                world.picture,
                bytes.len()
            );
            let size = decode(&bytes).expect("a JPEG").0.size;
            let aspect = size[0] as f32 / size[1] as f32;
            assert!(
                (aspect - cfg::TILE_PICTURE_ASPECT).abs() < 0.02,
                "{}: {size:?}",
                world.picture
            );
        }
    }

    /// The ring is the keyboard's: Tab shows it round the chosen button, and
    /// a press of the mouse takes it away though the button keeps the focus.
    #[test]
    fn the_ring_shows_for_the_keyboard_and_not_after_a_click() {
        for theme in [Theme::dark(), Theme::light(), Theme::high_contrast()] {
            let ctx = egui::Context::default();
            let ring = |events: Vec<egui::Event>| {
                let input = egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(400.0, 300.0),
                    )),
                    events,
                    ..Default::default()
                };
                let output = ctx.run_headless(input, |ui| {
                    ui.button("One").request_focus();
                    focus_ring(ui, &theme);
                });
                output.shapes.iter().any(|s| {
                    matches!(&s.shape, egui::Shape::Rect(r)
                        if r.stroke == egui::Stroke::new(cfg::FOCUS_RING_WIDTH, theme.accent))
                })
            };
            assert!(!ring(Vec::new()), "a ring before any key");
            assert!(!ring(Vec::new()));
            assert!(ring(vec![egui::Event::Key {
                key: egui::Key::ArrowDown,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            }]));
            assert!(!ring(vec![egui::Event::PointerButton {
                pos: egui::pos2(10.0, 10.0),
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: egui::Modifiers::NONE,
            }]));
        }
    }
}
