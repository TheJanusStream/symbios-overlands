//! The studio: small pictures of avatars nobody wears yet, and a large one that turns (#2121).
//!
//! Somebody who looks for a new avatar sees eight of them side by side and one of them large. Each is what the game
//! would stand in the world - a person built, hung, dressed and posed by the player's own path, a craft spawned node by
//! node by the same - and none of it is a player: no physics, no marker any world system finds a body by.
//!
//! ```ignore
//! // In a window's drawing, each frame it is open:
//! let ticket = studio.ask(&recipe.into());
//! if let Some(figure) = studio.figure(ticket) {
//!     // `figure.words` first, `figure.picture` as soon as it is drawn.
//! }
//! studio.stand(&chosen.into(), Look { turned, near });
//! ```
//!
//! ## One after another, beside the game
//!
//! A sitter is a recipe. Its record is made and its body built off the frame ([`orders`]), a few at a time; then it
//! stands up on a stage high over the world ([`sitting`]), a few milliseconds of it a frame, is dressed, measured,
//! lit, and drawn into a texture of its own until nothing in the picture was missing: every surface baked, every
//! graphics program compiled. The texture stays and all else goes: figure, camera and lamps. So eight figures cost one
//! figure's room, and a picture that is shown costs what any picture does.
//!
//! The large one stays on a second stage for as long as it is asked for, and its camera draws only when it was turned.
//!
//! ## Asked for by asking
//!
//! There is nothing to open or to close. A window asks for what it shows with every frame it draws; what has not been
//! asked for in a while is not begun, the large figure goes the same way, and with nothing left to do the studio is one
//! comparison a frame, with no camera and no lamp in the world. The pictures stay, the last [`KEPT`], so that an earlier
//! roll is there at once.

use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use bevy::mesh::skinning::SkinnedMesh;
use bevy::prelude::*;
use bevy::render::render_resource::PipelineCache;
use bevy::render::{Render, RenderApp, RenderSystems};
use bevy_egui::{EguiTextureHandle, EguiUserTextures, egui};
use bevy_symbios_avatar::{AvatarBody as BuiltBody, AvatarJoints, AvatarSystems};
use bevy_symbios_texture::PatchMaterialTextures;
use bevy_symbios_texture::async_gen::PendingTexture;

use crate::pds::avatar::words::AvatarWords;
use crate::pds::{AvatarRecord, GaitParams};
use crate::player::visuals::draft_atlas;
use crate::seeded::{AvatarRecipe, fnv1a_64};
use crate::state::AppState;
use crate::weathered::WeatheredMaterial;
use crate::world_builder::PendingSurfaceBakes;

mod framing;
mod orders;
mod sitting;
#[cfg(test)]
mod tests;

use orders::{Hands, Made, Order, Since};
use sitting::{Kit, Sitting};

/// The render layer of the studio: apart from the item preview's
/// ([`crate::item_preview::PREVIEW_LAYER`]) and the first person's body.
pub const FIGURE_LAYER: usize = 3;

/// A small picture, in pixels: about twice what the window shows, for sharp edges on a fine screen.
pub const SMALL: (u32, u32) = (288, 384);
/// The large one.
pub const LARGE: (u32, u32) = (640, 720);
/// How many small pictures are kept: seven rolls of nine or two of twenty-four, and 28 MB of the graphics card.
pub const KEPT: usize = 64;

/// Where the two stages are: too high for their crafts to be heard, and too far apart for one's lamps to reach the other.
const SMALL_SITE: Vec3 = Vec3::new(0.0, 2_400.0, 0.0);
const LARGE_SITE: Vec3 = Vec3::new(600.0, 2_400.0, 0.0);
/// The skin of the large figure: twice as wide as a small one's, which for a person is still half a player's. It could
/// not show the finest.
fn large_atlas(body: &symbios_avatar::AvatarRecord) -> u32 {
    draft_atlas(body) * 2
}
/// The studio's own frames after which what nobody asked for again is let go.
const A_WHILE: u64 = 20;

/// The number a figure goes by. The same avatar has the same one, always.
pub type Ticket = u64;

/// Whose picture is asked for.
#[derive(Clone)]
pub struct Sitter {
    ticket: Ticket,
    who: Who,
}

#[derive(Clone)]
enum Who {
    Rolled(Box<AvatarRecipe>),
    Saved(Arc<AvatarRecord>),
}

impl From<&AvatarRecipe> for Sitter {
    fn from(recipe: &AvatarRecipe) -> Self {
        Self {
            ticket: recipe.key(),
            who: Who::Rolled(Box::new(*recipe)),
        }
    }
}

impl Sitter {
    /// The number its figure goes by, without asking for it.
    pub fn ticket(&self) -> Ticket {
        self.ticket
    }

    /// An avatar that has a record, such as the one somebody wears: what is said of it is read off its body, and of a
    /// craft, whose record does not say which she is, nothing. Keep the sitter, it is not free to make: its number is
    /// read off the whole record.
    pub fn saved(record: Arc<AvatarRecord>) -> Self {
        let text = serde_json::to_string(&*record).unwrap_or_default();
        Self {
            ticket: fnv1a_64(&text),
            who: Who::Saved(record),
        }
    }

    fn make(self) -> Made {
        match self.who {
            Who::Rolled(recipe) => {
                let record = crate::vehicles::avatar_for_recipe(&recipe);
                let words = crate::vehicles::words_for(&recipe, &record);
                Made {
                    record: Arc::new(record),
                    words,
                }
            }
            Who::Saved(record) => {
                let rigged = record.body.rigged_ref();
                let body = rigged.and_then(|rigged| rigged.resolved.as_ref());
                let words = body.map_or_else(AvatarWords::default, |resolved| {
                    let of_its_number = || GaitParams::for_seed(resolved.body.seed as u64);
                    let gait = record.gait.clone().unwrap_or_else(of_its_number);
                    AvatarWords::of_body(&resolved.body, &gait, &record.locomotion)
                });
                Made { record, words }
            }
        }
    }
}

/// What there is of a figure so far.
#[derive(Clone, Debug, Default)]
pub struct Figure {
    /// Its name and what is said of it: there long before the picture.
    pub words: Option<AvatarWords>,
    pub picture: Option<Picture>,
    /// It cannot be built. Rare, and for good: show another.
    pub failed: bool,
}

/// A finished picture.
#[derive(Clone, Debug)]
pub struct Picture {
    /// For `egui::Image`.
    pub texture: egui::TextureId,
    /// The same as Bevy knows it.
    pub image: Handle<Image>,
}

/// How the large figure is looked at.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Look {
    /// How far it has been turned, in radians; dragging to the right counts up.
    pub turned: f32,
    /// From the whole figure, 0, to the face, 1.
    pub near: f32,
}

/// A small picture on its way or done.
struct Entry {
    sitter: Sitter,
    figure: Figure,
    /// `None` once it is on the stage or done.
    order: Option<Order>,
    /// The studio's frame it was asked for last.
    asked: u64,
    since: Since,
}

/// The large figure.
struct Large {
    sitter: Sitter,
    look: Look,
    asked: u64,
    order: Option<Order>,
    failed: bool,
    since: Since,
    /// On the stage: the one asked for, or the one before it for as long as the new one is built.
    sitting: Option<(Ticket, Sitting, Look)>,
    /// The picture to show, and whose it is.
    shown: Option<(Ticket, Picture)>,
}

/// Pictures of avatars, for whoever asks. See the module.
#[derive(Resource, Default)]
pub struct FigureStudio {
    entries: HashMap<Ticket, Entry>,
    /// The small ones not done yet, in the order they were asked for.
    queue: Vec<Ticket>,
    sitting: Option<(Ticket, Sitting)>,
    large: Option<Large>,
    /// Counts while there is something to do.
    frame: u64,
}

impl FigureStudio {
    /// Ask for a small picture. Ask again with every frame it is shown in: that is what keeps it.
    pub fn ask(&mut self, sitter: &Sitter) -> Ticket {
        let ticket = sitter.ticket;
        let frame = self.frame;
        let entry = self.entries.entry(ticket).or_insert_with(|| Entry {
            sitter: sitter.clone(),
            figure: Figure::default(),
            order: Some(Order::Waiting),
            asked: frame,
            since: Since::now(),
        });
        entry.asked = frame;
        if entry.order.is_some() && !self.queue.contains(&ticket) {
            entry.since = Since::now();
            self.queue.push(ticket);
        }
        ticket
    }

    /// What there is of the figure `ticket` was given for. `None` once it is forgotten.
    pub fn figure(&self, ticket: Ticket) -> Option<&Figure> {
        self.entries.get(&ticket).map(|entry| &entry.figure)
    }

    /// Ask for the large figure and say how it is looked at. With every frame, as [`Self::ask`]; another sitter takes
    /// the place of the one before.
    pub fn stand(&mut self, sitter: &Sitter, look: Look) -> Ticket {
        let frame = self.frame;
        let large = self.large.get_or_insert_with(|| Large {
            sitter: sitter.clone(),
            look,
            asked: frame,
            order: Some(Order::Waiting),
            failed: false,
            since: Since::now(),
            sitting: None,
            shown: None,
        });
        large.asked = frame;
        large.look = look;
        if large.sitter.ticket != sitter.ticket {
            large.sitter = sitter.clone();
            large.failed = false;
            large.since = Since::now();
            // Back to the one that still stands: nothing to build.
            let stands = large
                .sitting
                .as_ref()
                .is_some_and(|(ticket, ..)| *ticket == sitter.ticket);
            large.order = (!stands).then_some(Order::Waiting);
        }
        sitter.ticket
    }

    /// The large picture and whose it is: for a moment still the one before, whose place the small picture of the new one
    /// can take.
    pub fn large(&self) -> Option<(Ticket, &Picture)> {
        let (ticket, picture) = self.large.as_ref()?.shown.as_ref()?;
        Some((*ticket, picture))
    }

    /// Whether there is anything to do.
    fn busy(&self) -> bool {
        self.large.is_some() || self.sitting.is_some() || !self.queue.is_empty()
    }

    /// How many figures are standing, small or large: none when nobody asks.
    pub fn standing(&self) -> usize {
        usize::from(self.sitting.is_some())
            + usize::from(self.large.as_ref().is_some_and(|l| l.sitting.is_some()))
    }

    /// Take a step with every order a hand is free for, the large figure first: it is the one that is looked at.
    fn go_on_with_orders(&mut self) {
        let mut hands = Hands::free();
        let Self {
            entries,
            queue,
            large,
            ..
        } = self;
        if let Some(order) = large.as_ref().and_then(|large| large.order.as_ref()) {
            order.takes(&mut hands);
        }
        for ticket in queue.iter() {
            if let Some(order) = entries.get(ticket).and_then(|entry| entry.order.as_ref()) {
                order.takes(&mut hands);
            }
        }
        if let Some(large) = large
            && let Some(order) = &mut large.order
        {
            order.go_on(&large.sitter, large_atlas, &mut hands);
            if matches!(order, Order::Failed) {
                large.order = None;
                large.failed = true;
            }
        }
        queue.retain(|ticket| {
            let Some(entry) = entries.get_mut(ticket) else {
                return false;
            };
            let Some(order) = &mut entry.order else {
                return false;
            };
            if let Some(words) = order.go_on(&entry.sitter, draft_atlas, &mut hands) {
                entry.figure.words = Some(words);
            }
            if matches!(order, Order::Failed) {
                entry.order = None;
                entry.figure.failed = true;
                return false;
            }
            true
        });
    }

    /// Let go of what nobody has asked for in a while and has not begun to stand, and of the pictures over the limit.
    fn forget(&mut self, textures: &mut EguiUserTextures) {
        let frame = self.frame;
        let (entries, sitting) = (&mut self.entries, &self.sitting);
        self.queue.retain(|ticket| {
            let wanted = entries
                .get(ticket)
                .is_some_and(|entry| entry.asked + A_WHILE >= frame);
            if !wanted {
                entries.remove(ticket);
            }
            wanted
        });
        while entries.len() > KEPT {
            let on_stage = sitting.as_ref().map(|(ticket, _)| *ticket);
            // The longest unasked; two of one age by their number, so that no map's order decides. What is on show stays,
            // however many a window shows.
            let oldest = entries
                .iter()
                .filter(|(ticket, entry)| {
                    entry.order.is_none()
                        && Some(**ticket) != on_stage
                        && entry.asked + A_WHILE < frame
                })
                .min_by_key(|(ticket, entry)| (entry.asked, **ticket))
                .map(|(ticket, _)| *ticket);
            let Some(entry) = oldest.and_then(|ticket| entries.remove(&ticket)) else {
                break;
            };
            if let Some(picture) = entry.figure.picture {
                textures.remove_image(&picture.image);
            }
        }
    }
}

/// The graphics programs still being compiled after the last frame: what waits for one is not in that frame's picture.
/// Written by the renderer, read by the studio.
#[derive(Resource, Clone, Default)]
struct StillCompiling(Arc<AtomicUsize>);

fn count_compiling(programs: Res<PipelineCache>, still: Res<StillCompiling>) {
    still
        .0
        .store(programs.waiting_pipelines().count(), Ordering::Relaxed);
}

/// The studio, in the game and in the drawing tool alike.
pub struct FigureStudioPlugin;

impl Plugin for FigureStudioPlugin {
    fn build(&self, app: &mut App) {
        crate::camera::register_render_layer_propagation(app);
        let still = StillCompiling::default();
        if let Some(render) = app.get_sub_app_mut(RenderApp) {
            render
                .insert_resource(still.clone())
                .add_systems(Render, count_compiling.in_set(RenderSystems::Cleanup));
        }
        app.insert_resource(still)
            .init_resource::<FigureStudio>()
            .add_systems(
                Update,
                // A body spawned here is posed in the same frame.
                work.before(AvatarSystems::Apply).run_if(is_busy),
            )
            .add_systems(
                PostUpdate,
                measure
                    .after(bevy::transform::TransformSystems::Propagate)
                    .run_if(is_busy),
            )
            // The way out leads to the front door, where nobody looks for an avatar.
            .add_systems(OnExit(AppState::InGame), close);
    }
}

fn is_busy(studio: Option<Res<FigureStudio>>) -> bool {
    studio.is_some_and(|studio| studio.busy())
}

fn shown(textures: &mut EguiUserTextures, image: &Handle<Image>) -> Picture {
    Picture {
        texture: textures.add_image(EguiTextureHandle::Strong(image.clone())),
        image: image.clone(),
    }
}

/// The studio's frame: orders, then the small stage, then the large one.
#[allow(clippy::too_many_arguments)] // Each is a thing it reads or puts on the stage.
fn work(
    mut kit: Kit,
    mut studio: ResMut<FigureStudio>,
    mut textures: ResMut<EguiUserTextures>,
    bodies: Query<(&BuiltBody, &AvatarJoints)>,
    mut cameras: Query<&mut Camera>,
    baking: Query<&PatchMaterialTextures<WeatheredMaterial>, With<PendingTexture>>,
    bakes: Option<Res<PendingSurfaceBakes>>,
    still: Res<StillCompiling>,
) {
    let began = Since::now();
    let studio = &mut *studio;
    studio.frame += 1;
    studio.forget(&mut textures);
    studio.go_on_with_orders();
    // A figure waits for its own surfaces and not for the world's, which may be painting its houses for a minute yet.
    // Whose graphics program is still on its way nobody can tell, and it is never long.
    let compiling = still.0.load(Ordering::Relaxed) > 0;
    let lacks = |sitting: &Sitting| {
        compiling
            || sitting.surfaces().iter().any(|&surface| {
                baking.iter().any(|bake| bake.target.id() == surface)
                    || bakes
                        .as_ref()
                        .is_some_and(|bakes| bakes.is_awaited_by(surface))
            })
    };

    // One figure stands up at a time: the two stages would share a frame.
    let mut free = true;

    if let Some(large) = &mut studio.large {
        if let Some((ticket, sitting, seen)) = &mut large.sitting {
            let was_drawn = sitting.is_drawn();
            let lacking = lacks(sitting);
            sitting.go_on(&mut kit, &bodies, lacking);
            if sitting.is_drawn() {
                if !was_drawn {
                    if let Some((_, before)) = large.shown.take() {
                        textures.remove_image(&before.image);
                    }
                    large.shown = Some((*ticket, shown(&mut textures, &sitting.picture)));
                    debug!("a large figure after {} ms", large.since.millis());
                }
                // Drawn for as long as it is being turned, and in the frame that shows where it came to rest: its place
                // is set by a command, which the camera sees a frame later.
                let turned = *seen != large.look;
                if turned {
                    sitting.look(&mut kit.commands, large.look);
                    *seen = large.look;
                }
                sitting.draw(&mut cameras, turned || large.order.is_some());
            } else {
                free = false;
            }
        }
        if large.asked + A_WHILE < studio.frame {
            // Nobody looks any more.
            if let Some((_, sitting, _)) = &large.sitting {
                sitting.clear(&mut kit);
            }
            if let Some((_, picture)) = &large.shown {
                textures.remove_image(&picture.image);
            }
            studio.large = None;
        } else if studio.sitting.is_none()
            && let Some((record, ready)) = large.order.as_mut().and_then(Order::take)
        {
            large.order = None;
            if let Some((_, sitting, _)) = large.sitting.take() {
                // Its picture stays up until the new one's is drawn.
                sitting.clear(&mut kit);
            }
            let sitting = Sitting::begin(&mut kit, &record, ready, LARGE_SITE, LARGE, true);
            large.sitting = Some((large.sitter.ticket, sitting, large.look));
            free = false;
        }
    }

    if let Some((ticket, sitting)) = &mut studio.sitting {
        let lacking = lacks(sitting);
        sitting.go_on(&mut kit, &bodies, lacking);
        if !sitting.is_drawn() {
            return;
        }
        sitting.clear(&mut kit);
        if let Some(entry) = studio.entries.get_mut(ticket) {
            entry.figure.picture = Some(shown(&mut textures, &sitting.picture));
            debug!("a small figure after {} ms", entry.since.millis());
        }
        studio.sitting = None;
    }
    if !free {
        return;
    }
    // The first that is ready, not the first in the row: a craft need not wait for a person to be built.
    let next = studio.queue.iter().enumerate().find_map(|(at, ticket)| {
        let entry = studio.entries.get_mut(ticket)?;
        let ready = entry.order.as_mut()?.take()?;
        entry.order = None;
        Some((at, *ticket, ready))
    });
    if let Some((at, ticket, (record, ready))) = next {
        studio.queue.remove(at);
        let sitting = Sitting::begin(&mut kit, &record, ready, SMALL_SITE, SMALL, false);
        studio.sitting = Some((ticket, sitting));
        debug!(
            "figure {ticket} begins to stand: {} ms of a frame",
            began.millis()
        );
    }
}

/// Take the measure of a figure that has come to stand, once its parts have theirs.
fn measure(
    mut kit: Kit,
    mut studio: ResMut<FigureStudio>,
    parts: Query<sitting::Part, Without<SkinnedMesh>>,
) {
    let studio = &mut *studio;
    if let Some((_, sitting)) = &mut studio.sitting
        && sitting.is_unmeasured()
    {
        sitting.measure(&mut kit, &parts, Look::default());
    }
    if let Some(large) = &mut studio.large
        && let Some((_, sitting, seen)) = &mut large.sitting
        && sitting.is_unmeasured()
    {
        sitting.measure(&mut kit, &parts, large.look);
        *seen = large.look;
    }
}

/// Everything goes, the pictures too.
fn close(mut kit: Kit, mut studio: ResMut<FigureStudio>, mut textures: ResMut<EguiUserTextures>) {
    let studio = std::mem::take(&mut *studio);
    if let Some((_, sitting)) = &studio.sitting {
        sitting.clear(&mut kit);
    }
    if let Some(large) = &studio.large {
        if let Some((_, sitting, _)) = &large.sitting {
            sitting.clear(&mut kit);
        }
        if let Some((_, picture)) = &large.shown {
            textures.remove_image(&picture.image);
        }
    }
    for entry in studio.entries.values() {
        if let Some(picture) = &entry.figure.picture {
            textures.remove_image(&picture.image);
        }
    }
}
