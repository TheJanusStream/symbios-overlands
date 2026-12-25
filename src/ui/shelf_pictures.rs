//! The Catalogue's small pictures on the screen (#2081): fetched a shelf at a
//! time, unpacked a strip at a time.
//!
//! **Nothing is fetched before a shelf is opened.** A shelf's file is an asset
//! like any other ([`crate::catalogue::pictures`]), asked for the first time
//! one of its things is about to be drawn, and kept from then on: packed, a
//! few hundred kilobytes each.
//!
//! **No frame waits for them.** Of the strips a frame wants and has not, one is
//! unpacked - eight pictures, a couple of milliseconds - and the others the
//! frames after; meanwhile their tiles are plain. Unpacked strips are heavy
//! (eight tenths of a megabyte each, on a web build's heap that never shrinks),
//! so past [`KEEP`] of them the ones longest out of sight are let go, to be
//! unpacked again when somebody scrolls back.

use std::collections::HashMap;

use bevy::asset::io::Reader;
use bevy::asset::{AssetLoader, LoadContext};
use bevy::prelude::*;
use bevy_egui::egui;

use crate::catalogue::pictures::{ACROSS, ShelfFile};
use crate::catalogue::shelves::Shelf;

/// Unpacked strips kept at once: what a large window shows, twice over.
const KEEP: usize = 24;

/// A shelf's file, as an asset.
#[derive(Asset, TypePath)]
pub struct ShelfAsset(ShelfFile);

/// Reads `*.shelf`.
#[derive(Default, TypePath)]
struct ShelfLoader;

impl AssetLoader for ShelfLoader {
    type Asset = ShelfAsset;
    type Settings = ();
    type Error = std::io::Error;

    async fn load(
        &self,
        reader: &mut dyn Reader,
        _settings: &(),
        _context: &mut LoadContext<'_>,
    ) -> Result<ShelfAsset, Self::Error> {
        let mut bytes = Vec::new();
        reader.read_to_end(&mut bytes).await?;
        ShelfFile::parse(bytes)
            .map(ShelfAsset)
            .map_err(std::io::Error::other)
    }

    fn extensions(&self) -> &[&str] {
        &["shelf"]
    }
}

/// Registers the pictures' files and their store.
pub struct ShelfPicturesPlugin;

impl Plugin for ShelfPicturesPlugin {
    fn build(&self, app: &mut App) {
        app.init_asset::<ShelfAsset>()
            .init_asset_loader::<ShelfLoader>()
            .init_resource::<ShelfPictures>();
    }
}

/// One unpacked strip.
struct Strip {
    /// `None` for one that could not be unpacked: not tried again.
    texture: Option<egui::TextureHandle>,
    /// The last frame that drew from it.
    seen: u64,
}

/// The shelves asked for so far, and the strips unpacked from them.
#[derive(Resource, Default)]
pub struct ShelfPictures {
    files: HashMap<Shelf, Handle<ShelfAsset>>,
    strips: HashMap<(Shelf, usize), Strip>,
    frame: u64,
    /// This frame has unpacked its strip.
    unpacked: bool,
}

/// What stands in a tile.
pub enum Tile {
    /// The picture: a texture, and the part of it.
    Picture(egui::TextureId, egui::Rect),
    /// It is on its way.
    Coming,
    /// There is none, and will be none: the name has to do.
    Nameless,
}

/// The store with what it reads, as the Catalogue's window takes it. All of it
/// optional: a test, or a tool without the plugin, shows names.
#[derive(bevy::ecs::system::SystemParam)]
pub struct Pictures<'w> {
    server: Option<Res<'w, AssetServer>>,
    files: Option<Res<'w, Assets<ShelfAsset>>>,
    store: Option<ResMut<'w, ShelfPictures>>,
}

impl Pictures<'_> {
    /// Start a frame the grid is drawn in.
    pub fn begin_frame(&mut self) {
        let Some(store) = self.store.as_mut() else {
            return;
        };
        let store = store.bypass_change_detection();
        store.frame += 1;
        store.unpacked = false;
        while store.strips.len() > KEEP {
            // Never one the last frame drew: a window larger than KEEP would
            // unpack and drop the same strips for ever.
            let oldest = store
                .strips
                .iter()
                .filter(|(_, strip)| strip.seen + 2 < store.frame)
                .min_by_key(|(_, strip)| strip.seen)
                .map(|(key, _)| *key);
            let Some(oldest) = oldest else { break };
            store.strips.remove(&oldest);
        }
    }

    /// The file of `shelf`, asked for on the first call.
    fn file(&mut self, shelf: Shelf) -> Result<&ShelfFile, Tile> {
        let (Some(server), Some(files), Some(store)) = (
            self.server.as_ref(),
            self.files.as_ref(),
            self.store.as_mut(),
        ) else {
            return Err(Tile::Nameless);
        };
        let store = store.bypass_change_detection();
        let handle = store
            .files
            .entry(shelf)
            .or_insert_with(|| server.load(format!("catalogue/{}.shelf", shelf.file_stem())));
        match files.get(&*handle) {
            Some(file) => Ok(&file.0),
            None if server.load_state(&*handle).is_failed() => Err(Tile::Nameless),
            None => Err(Tile::Coming),
        }
    }

    /// The tile of `slug`, which stands on `shelf`. Fetches the shelf's file
    /// and unpacks the strip where that has not been done, and asks for
    /// another frame while anything is on its way.
    pub fn tile(&mut self, ctx: &egui::Context, shelf: Shelf, slug: &str) -> Tile {
        let (cell, strip, picture) = {
            // Cheap to ask again: a map lookup.
            let already = |store: &ShelfPictures, strip: usize| {
                store.strips.contains_key(&(shelf, strip)) || store.unpacked
            };
            let file = match self.file(shelf) {
                Ok(file) => file,
                Err(tile) => {
                    if matches!(tile, Tile::Coming) {
                        ctx.request_repaint_after(std::time::Duration::from_millis(100));
                    }
                    return tile;
                }
            };
            let Some(cell) = file.cell_of(slug) else {
                return Tile::Nameless;
            };
            let strip = cell.index / ACROSS;
            let wanted = {
                let store = self.store.as_ref().expect("the file came from it");
                !already(store, strip)
            };
            let picture = wanted.then(|| {
                self.file(shelf)
                    .map_err(|_| String::from("the file is gone"))
                    .and_then(|file| file.unpack(strip))
            });
            (cell, strip, picture)
        };
        let store = self
            .store
            .as_mut()
            .expect("the file came from it")
            .bypass_change_detection();
        let frame = store.frame;
        if let Some(picture) = picture {
            store.unpacked = true;
            let texture = match picture {
                Ok(picture) => Some(ctx.load_texture(
                    format!("shelf-{}-{strip}", shelf.file_stem()),
                    egui::ColorImage::from_rgba_unmultiplied(
                        [picture.width() as usize, picture.height() as usize],
                        picture.as_raw(),
                    ),
                    egui::TextureOptions::LINEAR,
                )),
                Err(e) => {
                    warn!("a strip of the Catalogue's pictures cannot be read: {e}");
                    None
                }
            };
            store.strips.insert(
                (shelf, strip),
                Strip {
                    texture,
                    seen: frame,
                },
            );
        }
        match store.strips.get_mut(&(shelf, strip)) {
            Some(found) => {
                found.seen = frame;
                match &found.texture {
                    Some(texture) => Tile::Picture(texture.id(), place(cell.index)),
                    None => Tile::Nameless,
                }
            }
            None => {
                ctx.request_repaint();
                Tile::Coming
            }
        }
    }

    /// How wide, high and deep `slug` stands, in centimetres, where its
    /// shelf's file is there and says. Fetches nothing.
    pub fn size_cm(&self, shelf: Shelf, slug: &str) -> Option<[u32; 3]> {
        let handle = self.store.as_ref()?.files.get(&shelf)?;
        let size = self.files.as_ref()?.get(handle)?.0.cell_of(slug)?.size_cm;
        (size != [0; 3]).then_some(size)
    }
}

/// Where picture `index` lies in its strip.
fn place(index: usize) -> egui::Rect {
    let across = ACROSS as f32;
    let at = (index % ACROSS) as f32;
    egui::Rect::from_min_max(
        egui::pos2(at / across, 0.0),
        egui::pos2((at + 1.0) / across, 1.0),
    )
}

/// A size in words somebody can picture: "about 3 m high and 1.4 m wide".
pub fn size_words([wide, high, deep]: [u32; 3]) -> String {
    let metres = |cm: u32| {
        if cm < 100 {
            format!("{cm} cm")
        } else if cm < 1000 {
            let text = format!("{:.1}", f64::from(cm) / 100.0);
            format!("{} m", text.trim_end_matches(".0"))
        } else {
            format!("{:.0} m", f64::from(cm) / 100.0)
        }
    };
    format!(
        "About {} high, {} wide and {} deep.",
        metres(high),
        metres(wide),
        metres(deep)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_size_is_said_in_plain_metres() {
        assert_eq!(
            size_words([142, 97, 85]),
            "About 97 cm high, 1.4 m wide and 85 cm deep."
        );
        assert_eq!(
            size_words([7688, 4585, 300]),
            "About 46 m high, 77 m wide and 3 m deep."
        );
    }

    #[test]
    fn a_picture_lies_in_its_eighth_of_the_strip() {
        assert_eq!(place(0).min, egui::pos2(0.0, 0.0));
        assert_eq!(place(9).min.x, 1.0 / ACROSS as f32);
        assert_eq!(place(15).max, egui::pos2(1.0, 1.0));
    }

    /// Without the plugin - a tool, a test - the grid shows names and asks
    /// for nothing.
    #[test]
    fn without_a_store_there_are_names() {
        let mut world = World::new();
        let mut state = bevy::ecs::system::SystemState::<Pictures>::new(&mut world);
        let mut pictures = state.get_mut(&mut world).expect("valid");
        pictures.begin_frame();
        assert!(matches!(
            pictures.tile(&egui::Context::default(), Shelf::Garden, "bench"),
            Tile::Nameless
        ));
        assert_eq!(pictures.size_cm(Shelf::Garden, "bench"), None);
    }

    /// The real files through the real loader: nothing is asked for before a
    /// tile is, one strip is unpacked a frame, and what is long out of sight
    /// is let go.
    #[test]
    fn a_shelf_comes_when_it_is_opened_and_a_strip_a_frame() {
        let mut app = App::new();
        app.add_plugins((
            MinimalPlugins,
            AssetPlugin {
                file_path: concat!(env!("CARGO_MANIFEST_DIR"), "/assets").into(),
                ..default()
            },
            ShelfPicturesPlugin,
        ));
        app.update();
        assert!(
            app.world().resource::<ShelfPictures>().files.is_empty(),
            "nothing is fetched before a shelf is opened"
        );
        let slugs: Vec<&'static str> = Shelf::Houses
            .sections()
            .into_iter()
            .flat_map(|(_, things)| things)
            .map(|thing| thing.slug())
            .collect();
        let ctx = egui::Context::default();
        // A frame that draws these tiles; how many showed a picture.
        fn frame(app: &mut App, ctx: &egui::Context, slugs: &[&str]) -> usize {
            app.update();
            let world = app.world_mut();
            let mut state = bevy::ecs::system::SystemState::<Pictures>::new(world);
            let mut pictures = state.get_mut(world).expect("valid");
            pictures.begin_frame();
            slugs
                .iter()
                .filter(|slug| matches!(pictures.tile(ctx, Shelf::Houses, slug), Tile::Picture(..)))
                .count()
        }
        let mut shown = 0;
        for _ in 0..2000 {
            shown = frame(&mut app, &ctx, &slugs[..32]);
            if shown > 0 {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        assert!(
            (1..=ACROSS).contains(&shown),
            "one strip first, not {shown}"
        );
        for _ in 0..8 {
            shown = frame(&mut app, &ctx, &slugs[..32]);
        }
        assert!(shown >= 30, "then the rest: {shown} of 32");
        // Scrolled to the end and back: never many more than are kept.
        for chunk in slugs.chunks(ACROSS) {
            for _ in 0..4 {
                frame(&mut app, &ctx, chunk);
            }
        }
        let kept = app.world().resource::<ShelfPictures>().strips.len();
        assert!(kept <= KEEP + 1, "{kept} strips are kept");
        assert_eq!(
            app.world().resource::<ShelfPictures>().files.len(),
            1,
            "one shelf was opened"
        );
    }
}
