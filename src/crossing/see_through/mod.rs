//! Seeing through an opening (#2102): somebody who stands before a way into
//! another region sees that region in it - alive, in its own light, and from
//! where they stand.
//!
//! # What is looked at
//!
//! The nearest open way into another region, one at a time ([`wanted`]). It
//! is the region the game holds ready for whoever goes in
//! ([`crate::next_region`]), so nothing is asked for on the picture's account:
//! where that region is not let in, not known yet or not held, there is no
//! picture. The place only - nobody who is there, no sound of it, none of its
//! rules, nothing fetched from anywhere else.
//!
//! # How
//!
//! * [`far_world`]: the region gets a small world of its own inside the game,
//!   built a few milliseconds a frame.
//! * [`mirror`]: what is drawn of it is taken over into the game, on a layer
//!   no camera sees but the one here.
//! * [`window`]: where that camera stands and the lens it looks through, which
//!   is the opening itself.
//! * [`pane`]: what it draws is painted on a pane in the opening.
//! * [`sunlight`]: where the far sun casts no shadows, how much of it gets to
//!   the place one looks into.
//!
//! # Three levels
//!
//! The living place where the machine keeps up; a still picture of it where
//! the frames have become slow, or the graphics card does not get through them
//! (`crate::detail`, [`Level::Picture`]) - drawn once, after which
//! everything of the far region is let go; and nothing where memory is short,
//! where the picture has gone down to its leanest, and where the setting is
//! off. Each falls back to the one before of itself ([`level`]).
//!
//! # Going through
//!
//! The other region is built anew for who goes in, and that takes its second or
//! two. Where the living place stood in the opening, no curtain hangs before it:
//! what the eye was about to see is drawn once, over the whole picture, and
//! stands till the region does ([`Held`]). It gives way to the real thing, seen
//! from the same place, in a soft change.
//!
//! It is the body's middle that goes through, and its own eyes are ahead of
//! that, by a hand's breadth or by a car's bonnet. From the pane to there the
//! pane goes with the eye and fills the screen ([`Stands::Ahead`]). A camera
//! that is through before the body it looks at sees this region from behind the
//! opening, as it would without one ([`Stands::Beyond`]).
//!
//! An opening one has come out of and not left yet takes nobody in
//! ([`CameOut`]), and shows nothing: past it, this region goes on.
//!
//! # A space
//!
//! What has depth keeps its own inside, and the far region is seen behind it, in
//! the side away from the body ([`Window::of`]). For who walks round it, the next
//! side comes up as softly as the first did.
//!
//! The camera hands over light, not colours: no tone curve ([`NO_TONEMAPPING`]), so
//! the view takes the same one as everything round it, once, with it.

mod far_world;
mod mirror;
mod pane;
mod sunlight;
#[cfg(test)]
mod tests;
mod window;

use std::time::Duration;

use bevy::asset::AssetEventSystems;
use bevy::camera::visibility::{RenderLayers, VisibilitySystems};
use bevy::camera::{CameraUpdateSystems, Hdr, ImageRenderTarget, RenderTarget, Viewport};
use bevy::core_pipeline::tonemapping::{DebandDither, Tonemapping};
use bevy::light::{AmbientLight, EnvironmentMapLight, NotShadowCaster, NotShadowReceiver};
use bevy::pbr::MaterialPlugin;
use bevy::prelude::*;
use bevy::render::render_resource::TextureFormat;
use bevy::transform::TransformSystems;

use far_world::FarWorld;
use mirror::{LAYER, Mirror};
use pane::{PaneMaterial, PaneUniforms, painted_at};
use window::{Piece, Window};

use super::door::{Gate, Verdict};
use super::frame::Frame;
use super::journey::Passage;
use super::{CameOut, Key, Opening};
use crate::camera::{FirstPerson, IsWorldCamera};
use crate::detail::{Eased, Step};
use crate::next_region::NextRegion;
use crate::state::{
    AppState, CurrentRoomDid, LocalPlayer, LocalSettings, TravelPhase, TravelingTo,
};

/// A thing of the region seen through an opening. It is drawn and nothing
/// else: whatever lays this region's sun, wind or weather on things passes it
/// by.
#[derive(Component, Clone, Copy, Debug)]
pub(crate) struct Elsewhere;

/// The camera at the opening shows light as it is. A tone curve here and
/// another over the whole picture would be two. ([`crate::camera::TONEMAPPING`] is the one.)
pub(crate) const NO_TONEMAPPING: Tonemapping = Tonemapping::None;

/// The most pixels the view is drawn with. It is stretched over what of the
/// opening is on the screen, so close to it it is a little soft.
const PICTURE: UVec2 = if cfg!(target_arch = "wasm32") {
    UVec2::new(1024, 576)
} else {
    UVec2::new(1600, 912)
};
/// The view's size goes in steps of this many pixels.
const STEP: u32 = 32;

/// How long of a frame the far region is built, and taken over, while one
/// still walks.
const BUILD_SLICE: Duration = Duration::from_millis(4);
const TAKE_OVER_SLICE: Duration = Duration::from_millis(2);
/// Some of its steps cannot be cut (a meadow's ground cover, one large thing)
/// and take many times that. After each, the building rests for so many times as
/// long as it took, so that they never come one on the other.
const REST_SHARE: f32 = 1.5;
/// The same for putting it away.
const CLEAR_SLICE: Duration = Duration::from_millis(2);

/// How long the view comes up, and how long it goes (s).
const COMES_SECS: f32 = 0.7;
const GOES_SECS: f32 = 0.25;
/// How long it is waited for the last of what the far region wears.
const DRESS_WAIT_SECS: f32 = 2.5;

/// How many frames a still picture is drawn before it is the picture: what it
/// is drawn with is on its way to the graphics card for that long.
const STILL_FRAMES: u8 = 45;
/// How far beyond the opening (m) what a still picture shows is taken to
/// stand: right for that far, nearly so past it, and what is nearer slides a
/// little as one walks by.
const STILL_DEPTH_M: f32 = 9.0;
/// How much more than the opening it shows, for an eye that stands aside.
const STILL_WIDER: f32 = 1.5;

/// What is seen in an opening.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Level {
    Nothing,
    Picture,
    Living,
}

/// The opening one looks through, and what is seen in it.
#[derive(Resource, Default)]
pub struct SeeThrough {
    view: Option<View>,
    /// The region in which the living place has become too much, and a still
    /// picture is what there is (`crate::detail`).
    too_much_in: Option<String>,
    /// What stands of regions one no longer looks into, on its way out.
    leaving: Vec<Mirror>,
    /// What stands before the eyes of who has gone through.
    held: Option<Held>,
    rig: Option<Rig>,
}

/// The region behind the opening one looks through.
struct View {
    key: Key,
    did: String,
    to: String,
    /// `None` once a still picture of it is all there is.
    living: Option<(FarWorld, Mirror)>,
    still: Option<Still>,
    /// Which way the side one looks in at faces.
    side: Option<Quat>,
    /// Where the far half stands there, once it does.
    far: Option<Frame>,
    /// All of it stands. From then on it is only kept going.
    ready: bool,
    /// How much longer its building rests (s).
    rest: f32,
    /// How long it has been built (s).
    built_for: f32,
    /// How long it has stood undressed.
    waited: f32,
    /// How far the view has come up, 0 to 1.
    shown: f32,
    /// Where the body stood last outside the opening, if that is a space.
    stood: Option<Vec3>,
    /// How it was seen in the last frame.
    last: Option<Look>,
}

/// How an eye stands to the pane.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Stands {
    /// Before it, and has some of it on the screen.
    Before,
    /// Before it, looking elsewhere.
    LooksAway,
    /// Through it, a little ahead of the body it is the eye of. That goes
    /// through when its middle does, and till then the pane goes with the eye:
    /// this region is not to be seen again from there.
    Ahead,
    /// Behind it or in the space it belongs to, as the camera of a body that
    /// walks towards it is. This region goes on there.
    Beyond,
}

/// One frame's look at a pane.
#[derive(Clone, Copy)]
struct Look {
    window: Window,
    eye: Eye,
    stands: Stands,
    /// It is in the space the pane belongs to.
    within: bool,
}

/// The far region as the eye was about to see it on the way through: drawn
/// while the last things of it stand, and held before the eye while the region
/// is built.
struct Held {
    did: String,
    to: String,
    /// The opening's own plane, much wider than the opening, and so near to the
    /// eye that the ground before it is in it.
    window: Window,
    piece: Piece,
    eye: Eye,
    /// How many times more it is drawn.
    left: u8,
    shown: f32,
}

impl Held {
    /// How many frames it is drawn: once would do, had everything in it been in
    /// the opening before.
    const FRAMES: u8 = 3;
    /// How far (m) the opening's plane is taken to go on.
    const WIDE_M: f32 = 40.0;
    /// How long it takes to give way (s).
    const GOES_SECS: f32 = 0.45;

    fn of(view: &View) -> Option<Self> {
        let Look {
            window,
            eye,
            stands,
            within,
        } = view.last?;
        let window = match stands {
            // In a space one is in the far one with the next step, its walls
            // and all.
            Stands::Before if !within => Self::through(&window, &eye)?,
            // The eye that goes with the body is there already.
            Stands::Before | Stands::Ahead => window.whole(eye.at, eye.turn),
            Stands::Beyond => {
                let there = window.whole(eye.at, eye.turn);
                let (far, _) = view.living.as_ref()?;
                if !far.is_over_ground(there.eye_there(eye.at).translation) {
                    return None;
                }
                there
            }
            // It would be drawn from behind the far opening, out of the wall or
            // the rock there.
            Stands::LooksAway => return None,
        };
        Some(Self {
            did: view.did.clone(),
            to: view.to.clone(),
            piece: window.piece(&eye.clip)?,
            window,
            eye,
            left: Self::FRAMES,
            shown: 1.0,
        })
    }

    /// What `eye`, before the pane of `window`, is about to see.
    fn through(window: &Window, eye: &Eye) -> Option<Window> {
        /// From this near (m) the wide pane may leave some of the screen free,
        /// for an eye that looks along it.
        const NEAR_M: f32 = 0.5;
        // The floor goes on at the opening's own height, whatever it is widened
        // by.
        let wide = window.widened(Self::WIDE_M);
        let piece = wide.piece(&eye.clip)?;
        if piece.screen.min_element() < 0.99 && window.before(eye.at) < NEAR_M {
            return Some(window.whole(eye.at, eye.turn));
        }
        let lowest = piece.low.y - Self::WIDE_M;
        Some(
            window
                .down_to_the_floor(eye.at, lowest)
                .widened(Self::WIDE_M),
        )
    }

    /// Whether somebody is on the way through to it.
    fn is_gone_to(&self, world: &World) -> bool {
        world
            .get_resource::<Passage>()
            .is_some_and(|passage| passage.goes_to(&self.did, &self.to))
    }
}

/// A picture of the far region, drawn once.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Still {
    /// From where, in the opening's own frame, and which piece of its pane.
    from: Vec3,
    piece: Piece,
    /// How many times more it is drawn.
    left: u8,
}

impl Still {
    /// One of what is behind `window`, from the middle before it.
    fn of(window: &Window, frames: u8) -> Self {
        let size = window.near.size;
        let away = (size.x * 0.6).max(1.5);
        let spare = Vec2::new(size.x, size.y) * (STILL_WIDER - 1.0) * 0.5;
        Self {
            from: Vec3::new(0.0, (size.y * 0.5).min(1.6), -away),
            piece: Piece {
                low: Vec2::new(-size.x * 0.5, 0.0) - spare,
                high: Vec2::new(size.x * 0.5, size.y) + spare,
                screen: Vec2::ONE,
            },
            left: frames,
        }
    }

    /// How much of the texture it fills: as sharp as it can be.
    fn filled(&self) -> UVec2 {
        let size = self.piece.high - self.piece.low;
        let picture = PICTURE.as_vec2();
        let scale = (picture / size).min_element();
        (size * scale).as_uvec2().clamp(UVec2::splat(STEP), PICTURE)
    }
}

/// What draws it: made once, off while there is nothing to see.
struct Rig {
    camera: Entity,
    pane: Entity,
    material: Handle<PaneMaterial>,
    material_shows: PaneUniforms,
}

/// The way in that is to be seen through.
#[derive(Clone, Debug, PartialEq)]
struct Wanted {
    key: Key,
    did: String,
    to: String,
    near: Frame,
}

/// The eye of the game: where it is, and its clip from world.
#[derive(Clone, Copy)]
struct Eye {
    at: Vec3,
    turn: Quat,
    clip: Mat4,
    far: f32,
    screen: UVec2,
}

/// The body of who plays, as it is drawn: where its middle is, and whether the
/// eye is its own - in first person, or where a room is so narrow that the
/// camera is in its head.
#[derive(Clone, Copy)]
struct Body {
    at: Vec3,
    looks_out: bool,
}

/// The drawing tool has none.
fn body(world: &mut World) -> Option<Body> {
    let mut bodies = world.query_filtered::<&GlobalTransform, With<LocalPlayer>>();
    let at = bodies.single(world).ok()?.translation();
    let looks_out = world
        .get_resource::<FirstPerson>()
        .is_some_and(FirstPerson::is_out_of_view);
    Some(Body { at, looks_out })
}

/// The game's eye, if it sees a world just now. Looked at from above without
/// a vanishing point, an opening is no window.
fn eye(world: &mut World) -> Option<Eye> {
    let mut cameras = world.query_filtered::<(
        &GlobalTransform,
        &Projection,
        &Camera,
        Option<&RenderLayers>,
    ), IsWorldCamera>();
    let (at, lens, camera, layers) = cameras.single(world).ok()?;
    let Projection::Perspective(perspective) = lens else {
        return None;
    };
    if layers.is_some_and(|layers| *layers == RenderLayers::none()) {
        return None;
    }
    let far = perspective.far;
    Some(Eye {
        at: at.translation(),
        turn: at.rotation(),
        clip: lens.get_clip_from_view() * at.to_matrix().inverse(),
        far,
        screen: camera.physical_viewport_size()?,
    })
}

/// The way in to be seen through: the nearest that is open and leads into the
/// region held ready. The one looked through already is kept until another is
/// clearly nearer.
fn wanted(world: &mut World, eye: Vec3, now: Option<&Key>) -> Option<Wanted> {
    /// How much nearer (m) another has to be.
    const NEARER_M: f32 = 1.0;
    let here = world.get_resource::<CurrentRoomDid>()?.0.clone();
    let mut openings = world.query::<(&Opening, &Gate, &GlobalTransform)>();
    let next = world.get_resource::<NextRegion>()?;
    openings
        .iter(world)
        .filter(|(opening, gate, _)| {
            gate.verdict == Verdict::Open
                && !opening.half.to.is_empty()
                && opening.target_did != here
                && next.holds(&opening.target_did)
        })
        .filter_map(|(opening, _, at)| {
            let near = Frame::of(at, opening.size)?;
            let mut away = near.distance(eye);
            if now == Some(&opening.key) {
                away -= NEARER_M;
            }
            Some((away, opening, near))
        })
        .min_by(|(a, ..), (b, ..)| a.total_cmp(b))
        .map(|(_, opening, near)| Wanted {
            key: opening.key.clone(),
            did: opening.target_did.clone(),
            to: opening.half.to.clone(),
            near,
        })
}

/// The most that is shown in an opening here and now.
fn level(world: &World, too_much_in: Option<&str>) -> Level {
    let settings = world.get_resource::<LocalSettings>();
    if settings.is_some_and(|settings| !settings.see_through)
        || crate::next_region::short_of_memory(world.get_resource())
    {
        return Level::Nothing;
    }
    let here = world.get_resource::<CurrentRoomDid>();
    let step = world
        .get_resource::<Eased>()
        .filter(|_| settings.is_none_or(|settings| settings.ease_off))
        .map_or(Step::Full, |eased| eased.0);
    match step {
        Step::Lean => Level::Nothing,
        Step::Light => Level::Picture,
        Step::Full if here.is_some_and(|here| too_much_in == Some(here.0.as_str())) => {
            Level::Picture
        }
        Step::Full => Level::Living,
    }
}

/// Whether there is a world to look out of: not on a journey past its asking,
/// when what is seen here goes. The drawing tool has no such states.
fn stands_here(world: &World) -> bool {
    world
        .get_resource::<State<AppState>>()
        .is_none_or(|state| *state.get() == AppState::InGame)
        && world
            .get_resource::<TravelingTo>()
            .is_none_or(|travel| travel.phase == TravelPhase::Fetching)
}

fn see(world: &mut World) {
    world.resource_scope(|world, mut seeing: Mut<SeeThrough>| {
        seeing.go_on(world);
    });
}

impl SeeThrough {
    fn go_on(&mut self, world: &mut World) {
        let passed = world
            .get_resource::<Time<Real>>()
            .map_or(0.0, Time::delta_secs)
            .min(0.1);
        let level = level(world, self.too_much_in.as_deref());
        let eye = eye(world);
        let stands = stands_here(world);
        let key = self.view.as_ref().map(|view| &view.key);
        let wanted = eye
            .filter(|_| stands && level > Level::Nothing)
            .and_then(|eye| wanted(world, eye.at, key));
        if let Some(first) = self.leaving.first_mut()
            && first.clear(world, CLEAR_SLICE)
        {
            self.leaving.remove(0);
        }
        if self.hold(world, eye.as_ref(), passed) {
            return;
        }
        let Some(eye) = eye.filter(|_| stands) else {
            self.put_away(world);
            return;
        };
        self.choose(world, wanted.as_ref(), passed);
        let Some(view) = self.view.as_mut() else {
            rest(&mut self.rig, world);
            return;
        };
        let near = wanted
            .as_ref()
            .filter(|wanted| wanted.key == view.key)
            .map(|wanted| wanted.near)
            .or_else(|| standing(world, &view.key));
        // Who came out of it is in it, and it does not take them in till they
        // have left it (`crossing::CameOut`): it shows where they are.
        let came_out = world
            .get_resource::<CameOut>()
            .is_some_and(|out| out.0.as_ref() == Some(&view.key));
        let gone_in = world
            .get_resource::<Passage>()
            .is_some_and(|passage| passage.goes_to(&view.did, &view.to));
        let body = body(world);
        let look = near
            .zip(view.far)
            .and_then(|(near, far)| view.look(near, far, body, eye, gone_in));
        view.turn_to(look.map(|look| look.window.near.turn));
        // What the eye sees it through: the opening, or all of the screen.
        let window = look.map(|look| match look.stands {
            Stands::Ahead => look.window.whole(eye.at, eye.turn),
            _ => look.window,
        });
        let piece = look
            .zip(window)
            .filter(|(look, _)| matches!(look.stands, Stands::Before | Stands::Ahead))
            .and_then(|(_, window)| window.piece(&eye.clip));
        // What nobody looks at stands still, once it is built.
        if !view.ready || piece.is_some() || view.still.is_some() {
            view.build(world, window.as_ref(), &eye, passed);
        }
        view.look_whether_ready(world, passed);
        view.last = look.filter(|_| view.ready && !came_out);
        if came_out {
            view.shown = 0.0;
        }
        let Some((look, window)) = view.last.zip(window) else {
            rest(&mut self.rig, world);
            return;
        };
        let ahead = look.stands == Stands::Ahead;
        let rig = self.rig.get_or_insert_with(|| Rig::new(world));
        if level == Level::Picture && view.still.is_none() {
            // One that was looked at already has everything it is drawn with.
            let frames = if view.shown > 0.0 { 1 } else { STILL_FRAMES };
            info!("Seen through an opening: a picture of it from here on");
            view.still = Some(Still::of(&look.window, frames));
        }
        let Some(still) = view.still.as_mut() else {
            let (Some(piece), Some((far, _))) = (piece, view.living.as_ref()) else {
                rest(&mut self.rig, world);
                return;
            };
            rig.draw(
                world,
                far,
                &window,
                &piece,
                eye.at,
                eye.far,
                picture_of(&piece, &eye),
            );
            let shows = PaneUniforms::new(
                &window,
                &piece,
                picture_of(&piece, &eye),
                PICTURE,
                ease(view.shown),
            );
            if ahead {
                let at = pane::over_all(eye.at, eye.turn);
                rig.show(world, at, shows.over_all());
            } else {
                rig.show(world, painted_at(&window, eye.at), shows);
            }
            return;
        };
        // A picture lies on the opening's own pane, which goes along before an
        // eye that is through.
        let window = look.window;
        if look.stands == Stands::Beyond {
            rest(&mut self.rig, world);
            return;
        }
        let window = if ahead {
            window.carried_before(eye.at)
        } else {
            window
        };
        if let Some((far, _)) = view.living.as_ref()
            && still.left > 0
        {
            let from = window.near.to_world(still.from);
            rig.draw(
                world,
                far,
                &window,
                &still.piece,
                from,
                eye.far,
                still.filled(),
            );
            still.left -= 1;
        } else {
            rig.stop(world);
            // It is drawn: nothing of the region is needed any more.
            if let Some((_, mirror)) = view.living.take() {
                self.leaving.push(mirror);
            }
        }
        let shown = if view.living.is_some() && view.shown < 1.0 {
            0.0
        } else {
            ease(view.shown)
        };
        let shows = PaneUniforms::new(&window, &still.piece, still.filled(), PICTURE, shown)
            .still(still.from, STILL_DEPTH_M);
        rig.show(world, painted_at(&window, eye.at), shows);
    }

    /// Somebody has gone through the opening they looked through: hold what
    /// they were about to see before their eyes. Whether that is all there is
    /// to do.
    fn hold(&mut self, world: &mut World, eye: Option<&Eye>, passed: f32) -> bool {
        if self.held.is_none() {
            let seen = self
                .view
                .as_ref()
                .filter(|view| view.living.is_some() && view.still.is_none() && view.shown >= 0.5);
            self.held = seen
                .and_then(Held::of)
                .filter(|held| held.is_gone_to(world));
            if self.held.is_some() {
                info!("Seen through an opening: held before the eye on the way through");
            }
        }
        let Some(held) = self.held.as_mut() else {
            return false;
        };
        if !held.is_gone_to(world) {
            held.shown -= passed / Held::GOES_SECS;
        }
        if held.shown <= 0.0 {
            self.held = None;
            rest(&mut self.rig, world);
            return false;
        }
        let rig = self.rig.get_or_insert_with(|| Rig::new(world));
        let living = self.view.as_ref().and_then(|view| view.living.as_ref());
        if held.left > 0
            && let Some((far, _)) = living
        {
            let from = held.eye.at;
            rig.draw(
                world,
                far,
                &held.window,
                &held.piece,
                from,
                held.eye.far,
                PICTURE,
            );
            held.left -= 1;
        } else {
            rig.stop(world);
            // It makes room for the region itself.
            if let Some((_, mirror)) = self.view.take().and_then(|view| view.living) {
                self.leaving.push(mirror);
            }
        }
        if let Some(eye) = eye {
            // Before this eye as it was before that one.
            let stands = held
                .window
                .as_before(held.eye.at, held.eye.turn, eye.at, eye.turn);
            let shows = PaneUniforms::new(&stands, &held.piece, PICTURE, PICTURE, ease(held.shown))
                .over_all();
            rig.show(world, pane::over_all(eye.at, eye.turn), shows);
        }
        true
    }

    /// Whether what one has gone through to stands before one's eyes, so that
    /// no curtain need hang there.
    pub(crate) fn covers(&self) -> bool {
        self.held.is_some()
    }

    /// Look through what is wanted, and let the view of anything else go.
    fn choose(&mut self, world: &mut World, wanted: Option<&Wanted>, passed: f32) {
        if let Some(view) = self.view.as_mut() {
            let same = wanted.filter(|wanted| wanted.did == view.did);
            if let Some(same) = same
                && same.to == view.to
            {
                if view.key != same.key {
                    view.key = same.key.clone();
                    view.stood = None;
                    view.shown = 0.0;
                }
                if view.is_to_be_seen() {
                    view.shown = (view.shown + passed / COMES_SECS).min(1.0);
                }
                return;
            }
            view.shown -= passed / GOES_SECS;
            if view.shown > 0.0 {
                return;
            }
            self.let_go(world);
        }
        let Some(wanted) = wanted.filter(|_| self.leaving.is_empty()) else {
            return;
        };
        let show = world.resource_scope(|world, mut next: Mut<NextRegion>| {
            next.show(&wanted.did, &mut world.resource_mut::<Assets<Mesh>>())
        });
        let Some(show) = show else {
            return;
        };
        let settings = world
            .get_resource::<LocalSettings>()
            .cloned()
            .unwrap_or_default();
        let mut far = FarWorld::new(world, &wanted.did, show, settings);
        let mirror = Mirror::new(&mut far, &wanted.to, lamps_keep_to_layers(world));
        self.view = Some(View {
            key: wanted.key.clone(),
            did: wanted.did.clone(),
            to: wanted.to.clone(),
            living: Some((far, mirror)),
            still: None,
            side: None,
            far: None,
            ready: false,
            rest: 0.0,
            built_for: 0.0,
            waited: 0.0,
            shown: 0.0,
            stood: None,
            last: None,
        });
    }

    fn let_go(&mut self, world: &mut World) {
        let Some(view) = self.view.take() else {
            return;
        };
        // Nobody is going to see it: it is made ready for the way in as one
        // that is not shown.
        if !view.ready
            && let Some(mut next) = world.get_resource_mut::<NextRegion>()
        {
            next.is_shown(&view.did, None);
        }
        if let Some((_, mirror)) = view.living {
            self.leaving.push(mirror);
        }
    }

    /// The frames have become slow: show less, if there is less to show. The
    /// first thing a machine that does not keep up is spared.
    pub(crate) fn draw_less(&mut self, here: &str) -> bool {
        let lives = self
            .view
            .as_ref()
            .is_some_and(|view| view.ready && view.shown > 0.0 && view.still.is_none());
        if lives {
            self.too_much_in = Some(here.to_owned());
        }
        lives
    }

    /// Whether the frames are slow for the building of what is going to be seen:
    /// that passes, and says nothing about how much the machine can draw.
    pub(crate) fn is_building(&self) -> bool {
        /// After this long (s) it is no passing thing any more.
        const AT_MOST_SECS: f32 = 15.0;
        self.held.is_some()
            || !self.leaving.is_empty()
            || self
                .view
                .as_ref()
                .is_some_and(|view| !view.ready && view.built_for < AT_MOST_SECS)
    }

    /// Whether everything that is going to be seen is there to be seen: what
    /// the drawing tool's shutter waits for.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn is_settled(&self) -> bool {
        self.view.as_ref().is_none_or(|view| view.shown >= 1.0)
    }

    /// Nothing is seen through any more, at once: another region is coming.
    fn put_away(&mut self, world: &mut World) {
        self.let_go(world);
        rest(&mut self.rig, world);
    }
}

impl View {
    /// Whether it may come up: it stands, or a still picture of it is taken.
    fn is_to_be_seen(&self) -> bool {
        self.ready && (self.still.is_none() || self.living.is_none())
    }

    /// How `eye` stands to the pane in the opening `near`; `gone_in` where the
    /// body has just gone through it. `None` for a body that has been in this
    /// space all along.
    fn look(
        &mut self,
        near: Frame,
        far: Frame,
        body: Option<Body>,
        eye: Eye,
        gone_in: bool,
    ) -> Option<Look> {
        let stand = body.map_or(eye.at, |body| body.at);
        if !near.within(stand) {
            self.stood = Some(stand);
        }
        let window = Window::of(near, far, self.stood?)?;
        let is_its_own = body.is_some_and(|body| body.looks_out);
        let within = near.within(eye.at);
        let is_through = if gone_in {
            window.is_reached_by(eye.at)
        } else {
            window.has_let_through(stand, eye.at)
        };
        let stands = if is_its_own && is_through {
            Stands::Ahead
        } else if !window.is_before(eye.at) {
            Stands::Beyond
        } else if window.piece(&eye.clip).is_some() {
            Stands::Before
        } else if within {
            Stands::Beyond
        } else {
            Stands::LooksAway
        };
        Some(Look {
            window,
            eye,
            stands,
            within,
        })
    }

    /// Looked at from another side, the view comes up anew.
    fn turn_to(&mut self, side: Option<Quat>) {
        if let Some(side) = side
            && self.side.is_none_or(|was| was.angle_between(side) > 0.1)
        {
            if self.side.is_some() {
                self.shown = 0.0;
            }
            self.side = Some(side);
        }
    }

    fn build(&mut self, world: &mut World, window: Option<&Window>, eye: &Eye, passed: f32) {
        let Some((far, mirror)) = self.living.as_mut() else {
            return;
        };
        self.rest -= passed;
        self.built_for += passed;
        if !self.ready && self.rest > 0.0 {
            return;
        }
        // Who it is drawn for stands before the far opening, or in it as long
        // as nobody knows where that is.
        let at = window.map_or_else(Transform::default, |window| {
            Transform::from_translation(window.eye_there(eye.at).translation)
                .with_rotation(window.turned(eye.turn))
        });
        let slice = if self.ready {
            Duration::ZERO
        } else {
            BUILD_SLICE
        };
        let took = far.tick(world, at, slice);
        self.rest = took.as_secs_f32() * REST_SHARE;
        if self.ready
            && !mirror::OWN_SHADOWS
            && let Some(opening) = &self.far
        {
            mirror.sunlight.follow(far, world, opening, passed);
        }
        mirror.follow(far, world, TAKE_OVER_SLICE);
        far.turn_the_page();
        if self.far.is_none() || self.ready {
            self.far = far.opening(&self.to).or(self.far);
        }
    }

    fn look_whether_ready(&mut self, world: &mut World, passed: f32) {
        let Some((far, mirror)) = self.living.as_mut() else {
            return;
        };
        if self.ready || !far.is_built() || !mirror.is_level() || self.far.is_none() {
            return;
        }
        self.waited += passed;
        if !far.is_dressed() && self.waited < DRESS_WAIT_SECS {
            return;
        }
        self.ready = true;
        let (work, ticks, longest) = far.work();
        info!(
            "Seen through an opening: {} thing(s), {:.1} ms over {ticks} frame(s), {:.1} at most",
            mirror.count(),
            work.as_secs_f64() * 1000.0,
            longest.as_secs_f64() * 1000.0,
        );
        let worn = far.worn();
        if let Some(mut next) = world.get_resource_mut::<NextRegion>() {
            next.is_shown(&self.did, worn);
        }
    }
}

/// How many pixels the view of `piece` is drawn with: as many as it takes on
/// the screen, up to [`PICTURE`].
fn picture_of(piece: &Piece, eye: &Eye) -> UVec2 {
    let asked = (piece.screen * eye.screen.as_vec2()).ceil().as_uvec2();
    asked
        .map(|side| side.div_ceil(STEP) * STEP)
        .clamp(UVec2::splat(STEP), PICTURE)
}

/// Where the opening `key` stands in this region.
fn standing(world: &mut World, key: &Key) -> Option<Frame> {
    let mut openings = world.query::<(&Opening, &GlobalTransform)>();
    openings
        .iter(world)
        .find(|(opening, _)| opening.key == *key)
        .and_then(|(opening, at)| Frame::of(at, opening.size))
}

/// Soft at both ends.
fn ease(share: f32) -> f32 {
    let share = share.clamp(0.0, 1.0);
    share * share * (3.0 - 2.0 * share)
}

/// Whether each camera has the lamps of its own layers alone: where they are
/// sorted into the view on the processor. On the graphics card nothing asks a
/// lamp for its layer.
fn lamps_keep_to_layers(world: &World) -> bool {
    world
        .get_resource::<bevy::light::cluster::GlobalClusterSettings>()
        .is_none_or(|settings| settings.gpu_clustering.is_none())
}

/// Nothing to see: nothing is drawn.
fn rest(rig: &mut Option<Rig>, world: &mut World) {
    let Some(rig) = rig else {
        return;
    };
    rig.stop(world);
    if let Some(mut seen) = world.get_mut::<Visibility>(rig.pane) {
        seen.set_if_neq(Visibility::Hidden);
    }
}

impl Rig {
    fn new(world: &mut World) -> Self {
        let picture = world
            .resource_mut::<Assets<Image>>()
            .add(Image::new_target_texture(
                PICTURE.x,
                PICTURE.y,
                TextureFormat::Rgba16Float,
                None,
            ));
        let camera = world
            .spawn((
                Camera3d::default(),
                NO_TONEMAPPING,
                DebandDither::Disabled,
                crate::camera::direct_draws(),
                Camera {
                    // Before the world camera, which shows what it drew.
                    order: -1,
                    is_active: false,
                    ..default()
                },
                RenderTarget::Image(ImageRenderTarget::from(picture.clone())),
                // As the world camera, so that the two share their programs:
                // what is seen from here is drawn without a hitch from there.
                Hdr,
                if cfg!(webgl2) {
                    Msaa::Off
                } else {
                    Msaa::Sample4
                },
                #[cfg(not(webgl2))]
                bevy::core_pipeline::prepass::DepthPrepass,
                Projection::from(crate::camera::perspective_lens()),
                RenderLayers::layer(LAYER),
                Elsewhere,
            ))
            .id();
        let uniforms = PaneUniforms::default();
        let material = world
            .resource_mut::<Assets<PaneMaterial>>()
            .add(PaneMaterial { uniforms, picture });
        let mesh = world
            .resource_mut::<Assets<Mesh>>()
            .add(Rectangle::new(1.0, 1.0));
        let pane = world
            .spawn((
                Mesh3d(mesh),
                MeshMaterial3d(material.clone()),
                Transform::default(),
                Visibility::Hidden,
                NotShadowCaster,
                NotShadowReceiver,
            ))
            .id();
        Self {
            camera,
            pane,
            material,
            material_shows: uniforms,
        }
    }

    /// Draw `piece` of `window` into `filled` pixels, for an eye at `from`.
    #[allow(clippy::too_many_arguments)] // One look, and each is said once.
    fn draw(
        &self,
        world: &mut World,
        far: &FarWorld,
        window: &Window,
        piece: &Piece,
        from: Vec3,
        reach: f32,
        filled: UVec2,
    ) {
        let stands = window.eye_there(from);
        let lens = window.lens(from, piece, reach);
        let Ok(mut camera) = world.get_entity_mut(self.camera) else {
            return;
        };
        let backdrop = far
            .world
            .get_resource::<ClearColor>()
            .map_or(Color::BLACK, |clear| clear.0);
        if let Some(mut camera) = camera.get_mut::<Camera>() {
            camera.is_active = true;
            camera.clear_color = ClearColorConfig::Custom(backdrop);
            camera.viewport = Some(Viewport {
                physical_size: filled,
                ..default()
            });
        }
        camera.insert((
            stands,
            GlobalTransform::from(stands),
            Projection::custom(lens),
        ));
        // What the air is like there, as it lies on the eye of its world.
        let Ok(there) = far.world.get_entity(far.eye()) else {
            return;
        };
        if let Some(fog) = there.get::<DistanceFog>() {
            camera.insert(fog.clone());
        } else {
            camera.remove::<DistanceFog>();
        }
        if let Some(sky) = there.get::<EnvironmentMapLight>() {
            camera.insert(sky.clone());
        }
        if let Some(air) = there.get::<AmbientLight>() {
            camera.insert(air.clone());
        }
    }

    /// What was drawn, in the opening.
    fn show(&mut self, world: &mut World, at: Transform, shows: PaneUniforms) {
        if shows != self.material_shows
            && let Some(mut material) = world
                .resource_mut::<Assets<PaneMaterial>>()
                .get_mut(&self.material)
        {
            material.uniforms = shows;
            self.material_shows = shows;
        }
        if let Ok(mut pane) = world.get_entity_mut(self.pane) {
            pane.insert((at, GlobalTransform::from(at), Visibility::Visible));
        }
    }

    /// What was drawn stays, and nothing more is.
    fn stop(&self, world: &mut World) {
        if let Some(mut camera) = world.get_mut::<Camera>(self.camera)
            && camera.is_active
        {
            camera.is_active = false;
        }
    }
}

/// Seeing through openings, in an app that draws a world.
pub(crate) fn register(app: &mut App) {
    app.add_plugins(MaterialPlugin::<PaneMaterial>::default())
        .init_resource::<SeeThrough>()
        .add_systems(
            PostUpdate,
            see
                // Not in the region that is seen itself.
                .run_if(resource_exists::<SeeThrough>)
                // The eye is where it is going to be this frame,
                .after(TransformSystems::Propagate)
                // and what is made here is new to everything that draws.
                .before(AssetEventSystems)
                .before(CameraUpdateSystems)
                .before(VisibilitySystems::VisibilityPropagate)
                .before(VisibilitySystems::UpdateFrusta)
                .before(VisibilitySystems::CalculateBounds),
        );
}
