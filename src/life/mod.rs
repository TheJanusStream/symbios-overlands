//! Those who live in a world (#2160): herds on the meadows, a cat on the wall, people
//! in the streets.
//!
//! A record says who lives where and how many ([`crate::pds::life`]). Everything else
//! is worked out here, on each visitor's machine: the ground they can go about on is
//! read off the world as it stands ([`ways`]), where each of them is at any moment
//! follows from that, the piece and the clock ([`round`]), and they walk there on
//! their own feet ([`mover`]). Nothing is sent and nothing is stored, and still two
//! visitors stand before the same cow.
//!
//! A herd is a few bodies built and many drawn (`bevy_symbios_avatar::copy_avatar`),
//! and far away each is one light mesh ([`symbios_avatar::far`]).

mod bodies;
pub mod deeds;
mod doing;
mod footing;
mod hands;
mod kinds;
pub mod meeting;
mod mover;
mod round;
pub mod seats;
mod voices;
mod ways;
mod wings;

use std::sync::Arc;
use std::sync::atomic::{AtomicI32, Ordering};

use bevy::platform::collections::HashSet;
use bevy::prelude::*;
use bevy_symbios_avatar::{AvatarBody, AvatarDriver, AvatarPose, AvatarSystems, BodyReach};
use symbios_avatar::anim::ground::Ground;

use crate::drawn_environment::DrawnEnvironment;
use crate::pds::avatar::RiggedKind;
use crate::pds::life::{InhabitantsParams, Temper};
use crate::pds::sanitize::limits;
use crate::pds::{Generator, GeneratorKind, RoomRecord};
use crate::state::{CurrentRoomDid, LiveRoomRecord, LocalPlayer, RemotePeer};
use crate::world_builder::compile::{CompileJob, SpawnCtx};
use crate::world_builder::doors::Comes;
use crate::world_builder::instances::InstanceBuilds;
use crate::world_builder::spin::SpinClock;
use crate::world_builder::{PlacementUnit, WorldCompiled, WorldRebuilds};

use deeds::Asks;

use doing::Doing;
use footing::{Footing, Girth};
use gen_jobs::voice::Say;
use kinds::Habit;
use mover::{Mover, Visitor};
use round::{Act, Goal, Round, Turn, draw};
use ways::{Survey, Ways};
use wings::Wings;

/// How many cells of ground are read in a frame, over all homes.
const CELLS_A_FRAME: usize = if cfg!(target_arch = "wasm32") {
    60
} else {
    200
};

/// How many are told in a frame what they do next: each may look for several ways, and
/// at nightfall all of them are due at once.
const TURNS_A_FRAME: i32 = if cfg!(target_arch = "wasm32") { 1 } else { 4 };

/// Frames the world has stood finished before its ground is read: its colliders are
/// in by then.
const STANDS: u32 = 8;

/// Frames after which it is read all the same, whatever the physics knows.
const STANDS_ANYHOW: u32 = 600;

/// Farther than this from who looks, nobody is drawn (m, for each metre they are
/// tall, over a least).
const SEEN: f32 = 110.0;
const SEEN_EACH: f32 = 60.0;

/// How long somebody whose piece is gone waits for it to come back changed (s): an
/// owner moves a herd, and it walks.
const ORPHANED: f32 = 1.5;

/// How long an animal is not shy that was stroked or fed (s), and how near one may come
/// then (m).
const TRUSTS: f32 = 25.0;
const TRUSTED: f32 = 0.5;

/// How dark it is when they go to sleep.
const DARK: f32 = 0.6;

/// A piece of inhabitants that stands in the world.
#[derive(Component)]
pub(crate) struct Dwelling {
    params: InhabitantsParams,
    /// Which of the copies of one piece this is, and how many of them the world has
    /// room for; none until all are known.
    enrolled: Option<Enrolled>,
    survey: Option<Survey>,
    /// Their home, once its ground is known.
    home: Option<Arc<Home>>,
    bodies: bodies::Bodies,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Enrolled {
    seed: u64,
    count: usize,
}

/// Where a piece of them lives, shared by all of them.
struct Home {
    at: Vec3,
    /// How large they are drawn against what they are.
    scale: f32,
    ways: Ways,
    round: Round,
    /// The places they sit down at, and how high each board is over the floor (m).
    seats: Vec<(seats::Place, seats::Board)>,
    /// The top of the highest thing about there, for those who fly over it (m).
    top: f32,
}

/// One of them.
#[derive(Component)]
struct Dweller {
    of: Entity,
    home: Arc<Home>,
    who: Arc<str>,
    /// What their clothes were chosen from.
    dress: Arc<str>,
    /// The seed of their piece in the record, and their own copy's of it.
    piece: u64,
    seed: u64,
    member: usize,
    kind: RiggedKind,
    /// How tall they stand (m), and their body's scale.
    tall: f32,
    scale: f32,
    furred: bool,
    turn: Option<Turn>,
    mover: Option<Mover>,
    doing: Doing,
    seated: seats::Seated,
    wings: Wings,
    /// Time that has gone by since their body was moved (s).
    owed: f32,
    asked: Option<&'static str>,
    height: f32,
    orphaned: f32,
    /// Which of the voices people have is theirs, what has just happened to them that
    /// they say something to, and what they are saying.
    speaker: u8,
    news: Option<Say>,
    says: Option<voices::Says>,
    /// Whether they stand and talk with one another.
    talks: bool,
    /// The last thing done to them that they have answered, and for how long they are
    /// not shy after it (s).
    heeds: u32,
    trusts: f32,
    /// Whom they are with because of it, for as long as they are.
    called: Option<Entity>,
    /// How long until they say again that it tastes (s).
    tastes: f32,
}

impl Dweller {
    /// Whether nobody sees them, as they are at home.
    fn is_away(&self) -> bool {
        self.turn.as_ref().is_some_and(|turn| turn.act == Act::Away)
    }

    /// Where they are, also while nobody sees them; at home before their first frame.
    fn stands(&self) -> Vec3 {
        self.mover
            .as_ref()
            .filter(|_| !self.height.is_nan())
            .map_or(self.home.at, |mover| {
                Vec3::new(mover.at.x, self.height, mover.at.y)
            })
    }

    /// Whether there is anybody to do something to: not one who sleeps, has gone home or
    /// flies.
    fn is_about(&self) -> bool {
        let act = self.turn.as_ref().map(|turn| turn.act);
        !matches!(act, Some(Act::Away | Act::Sleep)) && !self.wings.is_up()
    }
}

/// Which build of the world the homes were read from.
#[derive(Resource, Debug, Default)]
pub struct Living {
    read: Option<u64>,
    stands: u32,
    /// Whose world it is, and whether that has changed since its homes were read: who
    /// lived in the last one does not wait for an heir in this one.
    room: Option<String>,
    elsewhere: bool,
    /// Whether the ground about every home is read.
    surveyed: bool,
    /// Whether everybody who will be seen is there.
    settled: bool,
    /// Give everybody a body, however far from who looks: a picture's camera comes
    /// when the world is ready for it.
    pub everybody: bool,
    /// Seconds added to the clock they live by: a picture of another moment.
    pub moment: f64,
}

impl Living {
    /// Whether everybody who lives here and can be seen has a body: what a picture
    /// of a world waits for.
    pub fn is_settled(&self) -> bool {
        self.settled
    }

    /// Whether the world stands finished, its colliders with it.
    fn world_stands(&self) -> bool {
        self.stands >= STANDS
    }
}

/// Everything that has them live: in the game's world builder and in the render
/// tool's, which draw them alike.
pub fn register(app: &mut App) {
    app.init_resource::<Living>()
        .init_resource::<seats::Seats>()
        .init_resource::<deeds::Deeds>()
        .init_resource::<voices::Voices>()
        .add_message::<deeds::Did>()
        .add_message::<meeting::Known>()
        .add_systems(
            Update,
            (
                clear_out,
                enrol,
                seats::gather,
                survey,
                // Before anybody is given a body: whoever is there keeps the one they
                // have.
                adopt,
                bodies::ask,
                bodies::land,
            )
                .chain()
                .in_set(AvatarSystems::Build),
        );
    app.add_systems(
        Update,
        (
            (
                deeds::gather,
                live,
                (voices::speak, deeds::throw, meeting::get_to_know),
            )
                .chain(),
            (seats::sit_visitors, hands::lay_hands)
                .chain()
                .after(bevy_symbios_avatar::drive_avatar_bodies),
        )
            .in_set(AvatarSystems::Animate),
    );
}

/// Puts a piece of inhabitants into the world: a node, and what [`enrol`] finds.
pub(crate) fn spawn_inhabitants(
    ctx: &mut SpawnCtx<'_, '_, '_, '_, '_>,
    params: &InhabitantsParams,
    transform: Transform,
) -> Entity {
    let node = crate::play::looks::spawn_node(ctx, transform);
    if !ctx.avatar_mode && !params.is_inert() && kinds::habit_of(&params.who).is_some() {
        ctx.commands.entity(node).insert(Dwelling {
            params: params.clone(),
            enrolled: None,
            survey: None,
            home: None,
            bodies: bodies::Bodies::default(),
        });
    }
    node
}

/// Once the world stands: how many of each piece there is room for, the same for every
/// visitor, and a survey of the ground about each.
#[allow(clippy::too_many_arguments)]
fn enrol(
    mut living: ResMut<Living>,
    compiled: Option<Res<WorldCompiled>>,
    job: Option<Res<CompileJob>>,
    rebuilds: Option<Res<WorldRebuilds>>,
    sets: Option<Res<InstanceBuilds>>,
    room: Option<Res<CurrentRoomDid>>,
    mut dwellings: Query<(Entity, &mut Dwelling, &PlacementUnit, &GlobalTransform)>,
    mut deeds: Option<ResMut<deeds::Deeds>>,
) {
    let build = rebuilds.map_or(0, |rebuilds| rebuilds.count());
    let room = room.as_deref().map(|room| room.0.as_str());
    if room != living.room.as_deref() {
        living.room = room.map(String::from);
        living.elsewhere = true;
        if let Some(deeds) = &mut deeds {
            deeds.end();
        }
    }
    // The houses of a town and its trees are drawn as sets, after the rest: until they
    // stand one would walk through them.
    let drawing = sets.is_some_and(|sets| !sets.is_idle());
    if compiled.is_none() || drawing || job.is_some_and(|job| job.is_running()) {
        if compiled.is_none() || drawing {
            living.read = None;
        }
        living.stands = 0;
        living.settled = false;
        living.surveyed = false;
        return;
    }
    living.stands = living.stands.saturating_add(1);
    if living.stands < STANDS || living.read == Some(build) {
        return;
    }
    living.read = Some(build);
    living.settled = false;
    living.surveyed = false;
    let mut all: Vec<_> = dwellings
        .iter()
        .map(|(entity, dwelling, unit, at)| {
            let at = at.translation();
            // To the centimetre, which every machine has alike.
            let place = [at.x, at.z].map(|v| (v * 100.0).round() as i64);
            (unit.0, dwelling.params.seed, place, entity)
        })
        .collect();
    all.sort_unstable_by_key(|(unit, seed, place, _)| (*unit, *seed, *place));
    let mut room = limits::MAX_INHABITANTS_PER_WORLD;
    // How many of one seed there were before: a herd set down twice is two herds.
    let mut copies = bevy::platform::collections::HashMap::<u64, u64>::new();
    for (_, seed, _, entity) in all {
        let next = copies.entry(seed).or_default();
        let copy = *next;
        *next += 1;
        let Ok((_, mut dwelling, _, at)) = dwellings.get_mut(entity) else {
            continue;
        };
        let count = (dwelling.params.count as usize).min(room);
        room -= count;
        dwelling.enrolled = Some(Enrolled {
            // The first is what its owner chose; the others differ.
            seed: if copy == 0 {
                seed
            } else {
                draw(seed, [9, copy, 0])
            },
            count,
        });
        let roam = dwelling.params.roam.0;
        dwelling.survey = (count > 0).then(|| Survey::begin(at.translation().xz(), roam));
    }
}

/// Reads the ground about the homes, some cells a frame, and works out the day of
/// those whose ground is known.
fn survey(
    footing: Footing,
    seats: Res<seats::Seats>,
    record: Option<Res<LiveRoomRecord>>,
    mut streets: Local<Option<(u64, footing::Streets)>>,
    mut living: ResMut<Living>,
    mut dwellings: Query<(&mut Dwelling, &GlobalTransform)>,
) {
    if dwellings
        .iter()
        .all(|(dwelling, _)| dwelling.survey.is_none())
    {
        if living.read.is_some() && living.stands >= STANDS {
            living.surveyed = true;
            living.elsewhere = false;
        }
        return;
    }
    let ready = living.stands > STANDS_ANYHOW
        || dwellings
            .iter()
            .filter(|(dwelling, _)| dwelling.survey.is_some())
            .any(|(_, at)| footing.is_ready(at.translation()));
    if footing.land.is_none() || !ready {
        return;
    }
    let build = living.read.unwrap_or_default();
    let streets = match &mut *streets {
        Some((of, streets)) if *of == build => streets,
        old => {
            let drawn = record
                .zip(footing.land.as_ref())
                .map(|(record, land)| footing::Streets::of(&record.0, land));
            &mut old.insert((build, drawn.unwrap_or_default())).1
        }
    };
    let mut left = CELLS_A_FRAME;
    let mut open = false;
    // Whose seat is whose: the people of two houses do not want the same one.
    let people: Vec<(Vec2, f32, u64)> = dwellings
        .iter()
        .filter(|(dwelling, _)| dwelling.params.is_people())
        .filter_map(|(dwelling, at)| {
            // Those there is no room for want none.
            let enrolled = dwelling.enrolled.filter(|enrolled| enrolled.count > 0)?;
            let home = at.translation().xz();
            Some((home, dwelling.params.roam.0, enrolled.seed))
        })
        .collect();
    let whose = |place: &seats::Place| {
        people
            .iter()
            .filter(|(home, roam, _)| home.distance(place.before) < *roam)
            .map(|(_, _, seed)| *seed)
            .max_by_key(|seed| {
                let at = place
                    .at
                    .xz()
                    .to_array()
                    .map(|v| (v * 50.0).round() as i64 as u64);
                (draw(*seed, [12, at[0], at[1]]), *seed)
            })
    };
    // First those who have no home yet: a piece that was changed, whose herd stands there
    // and waits for it.
    let is_new = |dwelling: &Dwelling| dwelling.survey.is_some() && dwelling.home.is_none();
    let new = dwellings.iter().any(|(dwelling, _)| is_new(dwelling));
    for (mut dwelling, at) in &mut dwellings {
        let due = left > 0 && (!new || is_new(&dwelling));
        let Some(mut survey) = dwelling.bypass_change_detection().survey.take_if(|_| due) else {
            open |= dwelling.survey.is_some();
            continue;
        };
        let Some(habit) = kinds::habit_of(&dwelling.params.who).map(|habit| {
            let mut habit = habit;
            temper(&mut habit, dwelling.params.temper);
            habit
        }) else {
            continue;
        };
        let at = at.compute_transform();
        let scale = at.scale.y.abs().clamp(0.05, 20.0) * habit.size;
        let tall = kinds::height_of(&dwelling.params.who) * scale;
        let girth = Girth {
            radius: if dwelling.params.is_people() {
                0.17 * tall
            } else {
                (0.32 * tall).clamp(0.12, 0.9)
            },
            height: 1.15 * tall,
            swims: habit.swims,
        };
        let done = survey.go_on(left, |place| {
            footing.stand(streets, place, at.translation.y, girth)
        });
        left = left.saturating_sub(CELLS_A_FRAME);
        if !done {
            dwelling.survey = Some(survey);
            open = true;
            continue;
        }
        let Some(enrolled) = dwelling.enrolled else {
            continue;
        };
        let roam = dwelling.params.roam.0;
        dwelling.home = survey.done().map(|ways| {
            let own: Vec<(seats::Place, seats::Board)> = if habit.sits > 0.0 {
                seats
                    .all()
                    .iter()
                    .filter(|place| {
                        place.before.distance(at.translation.xz()) < roam
                            && whose(place) == Some(enrolled.seed)
                    })
                    .filter_map(|place| {
                        // Right before a bench nobody walks about: its floor is that
                        // of the nearest place somebody does.
                        let by = round::before(&ways, place.before, place.looks)?;
                        let height = place.at.y - ways.floor_at(by)?;
                        (0.2..0.9)
                            .contains(&height)
                            .then(|| place.stood_before(place.at.y - height))
                    })
                    .collect()
            } else {
                Vec::new()
            };
            let round = Round::new(
                habit,
                enrolled.seed,
                enrolled.count,
                dwelling.params.roam.0,
                &ways,
                own.iter()
                    .map(|(place, _)| round::SeatAt {
                        before: place.before,
                        looks: place.looks,
                    })
                    .collect(),
            );
            Arc::new(Home {
                at: at.translation,
                scale,
                top: habit.flies.map_or(at.translation.y, |flies| {
                    footing.top_about(at.translation, flies.wide)
                }),
                ways,
                round,
                seats: own,
            })
        });
    }
    if !open && living.read.is_some() && living.stands >= STANDS {
        living.surveyed = true;
        living.elsewhere = false;
    }
}

/// How a record's temper changes what their kind does.
fn temper(habit: &mut Habit, temper: Temper) {
    match temper {
        Temper::Own | Temper::Unknown => {}
        Temper::Tame => {
            habit.wary = 0.0;
            // Whoever has fur, feathers or a shell and was brought up by hand.
            habit.gentle |= habit.talks <= 0.0;
        }
        Temper::Wary => {
            habit.wary = 3.0;
            habit.greets = false;
        }
        Temper::Shy => {
            habit.wary = habit.wary.max(12.0);
            habit.greets = false;
        }
    }
}

/// What [`clear_out`] reads off a record.
#[derive(Default)]
struct Named {
    /// Its pieces of inhabitants: the seed of each, and who they are.
    pieces: HashSet<(u64, Arc<str>)>,
    /// What it was rolled from, if it was.
    recipe: Option<String>,
}

impl Named {
    fn of(record: &RoomRecord) -> Self {
        fn gather(node: &Generator, found: &mut HashSet<(u64, Arc<str>)>) {
            if let GeneratorKind::Inhabitants(params) = &node.kind {
                found.insert((params.seed, params.who.as_str().into()));
            }
            for child in &node.children {
                gather(child, found);
            }
        }
        let mut pieces = HashSet::default();
        for generator in record.generators.values() {
            gather(generator, &mut pieces);
        }
        let recipe = record.grown.as_ref().map(|grown| grown.recipe.clone());
        Self { pieces, recipe }
    }
}

/// Whose piece the record has dropped goes at once, and when a world is rolled anew
/// everybody does (#2166): there is no heir for them to wait for, and while the world
/// is built nobody of the last one walks about in the air. Their houses stand until
/// their turn comes and ask for nobody any more.
fn clear_out(
    mut commands: Commands,
    mut living: ResMut<Living>,
    record: Option<Res<LiveRoomRecord>>,
    mut named: Local<Named>,
    mut dwellings: Query<&mut Dwelling>,
    dwellers: Query<(Entity, &Dweller)>,
    deeds: Option<ResMut<deeds::Deeds>>,
) {
    let Some(record) = record.filter(|record| record.is_changed()) else {
        return;
    };
    let now = Named::of(&record.0);
    let rolled = now.recipe != named.recipe;
    let old = std::mem::replace(&mut *named, now);
    let is_gone = |seed: u64, who: &str| {
        let piece = (seed, Arc::from(who));
        rolled || (old.pieces.contains(&piece) && !named.pieces.contains(&piece))
    };
    for mut dwelling in &mut dwellings {
        if is_gone(dwelling.params.seed, &dwelling.params.who) {
            dwelling.enrolled = None;
            dwelling.survey = None;
            dwelling.home = None;
            dwelling.bodies = bodies::Bodies::default();
        }
    }
    for (entity, dweller) in &dwellers {
        if is_gone(dweller.piece, &dweller.who) {
            commands.entity(entity).despawn();
        }
    }
    if rolled {
        // Whoever stays is counted again, once the new world stands.
        living.read = None;
        living.stands = 0;
        living.surveyed = false;
        living.settled = false;
        if let Some(mut deeds) = deeds {
            deeds.end();
        }
    }
}

/// Those whose piece is gone go to the one that came in its place, or go too; and
/// whoever's home was read again has the new one.
fn adopt(
    mut commands: Commands,
    time: Res<Time>,
    living: Res<Living>,
    dwellings: Query<(Entity, &Dwelling)>,
    mut dwellers: Query<(Entity, &mut Dweller, &mut BodyReach)>,
) {
    // Until every home of a changed world is read there may be one for them.
    let waited = living.surveyed || living.elsewhere;
    for (entity, mut dweller, mut reach) in &mut dwellers {
        if let Ok((_, dwelling)) = dwellings.get(dweller.of) {
            let stays = dwelling
                .enrolled
                .is_none_or(|enrolled| dweller.member < enrolled.count);
            if !stays {
                commands.entity(entity).despawn();
            } else if let Some(home) = &dwelling.home
                && !Arc::ptr_eq(home, &dweller.home)
            {
                // Its owner may have made them larger.
                let grown = home.scale / dweller.home.scale;
                if (grown - 1.0).abs() > 1e-4 {
                    dweller.scale *= grown;
                    dweller.tall *= grown;
                    reach.0 = bodies::reach_of(dweller.tall, dweller.furred);
                }
                dweller.home = home.clone();
                dweller.turn = None;
            }
            continue;
        }
        let heir = dwellings.iter().find(|(_, dwelling)| {
            dwelling.home.is_some()
                && *dwelling.params.who == *dweller.who
                && dwelling.enrolled.is_some_and(|enrolled| {
                    enrolled.seed == dweller.seed && dweller.member < enrolled.count
                })
        });
        if waited {
            dweller.orphaned += time.delta_secs();
        }
        if let Some((heir, dwelling)) = heir {
            if *dwelling.params.dress != *dweller.dress {
                // Somebody dressed otherwise comes in their place.
                commands.entity(entity).despawn();
                continue;
            }
            dweller.of = heir;
            dweller.orphaned = 0.0;
        } else if dweller.orphaned > ORPHANED {
            commands.entity(entity).despawn();
        }
    }
}

/// What the day asks of a body, for those who look.
type Lives = (
    Entity,
    &'static mut Dweller,
    &'static mut AvatarDriver,
    &'static AvatarBody,
    &'static mut AvatarPose,
    &'static mut Transform,
    &'static mut Visibility,
);

/// Somebody who visits without being a player: whom a drawing has walk about.
#[derive(Component)]
#[require(Comes)]
pub struct Visits;

/// Whoever visits: the player and everybody else who is here.
type Visiting = Or<(With<LocalPlayer>, With<RemotePeer>, With<Visits>)>;

/// Every camera that looks at the world: the player's own, an agent's, a drawing's.
/// Not the ones that look at an item of the Catalogue on its own.
type Onlookers = (With<Camera3d>, Without<crate::item_preview::PreviewCamera>);

pub use bodies::looks;

/// How many times as large as the engine makes them those called `who` are out here.
pub fn size_of(who: &str) -> f32 {
    kinds::habit_of(who).map_or(1.0, |habit| habit.size)
}

/// Whom somebody at `here` minds out of `visitors`, each with the place and the speed:
/// the one who `called` them, and otherwise the nearest who is about as high as they.
fn minded(
    visitors: &[(Entity, Vec3, f32)],
    called: Option<Entity>,
    here: Vec2,
    height: f32,
) -> Option<Visitor> {
    let seen = |(_, place, speed): &(Entity, Vec3, f32)| Visitor {
        at: place.xz(),
        far: place.xz().distance(here),
        speed: *speed,
    };
    let caller = called.and_then(|by| visitors.iter().find(|(entity, ..)| *entity == by));
    caller.map(seen).or_else(|| {
        visitors
            .iter()
            .filter(|(_, place, _)| (place.y - height).abs() < 7.0)
            .map(seen)
            .min_by(|a, b| a.far.total_cmp(&b.far))
    })
}

/// Has everybody live for one more frame.
#[allow(clippy::too_many_arguments)]
fn live(
    time: Res<Time>,
    real: Res<Time<Real>>,
    living: Res<Living>,
    clock: Option<ResMut<SpinClock>>,
    drawn: Option<Res<DrawnEnvironment>>,
    land: Option<Res<crate::terrain::FinishedHeightMap>>,
    water: Option<Res<crate::water::WaterSurfaces>>,
    deeds: Res<deeds::Deeds>,
    cameras: Query<(&Camera, &GlobalTransform), Onlookers>,
    visits: Query<(Entity, &GlobalTransform), Visiting>,
    mut were: Local<bevy::platform::collections::HashMap<Entity, Vec3>>,
    mut dwellers: Query<Lives>,
    mut frame: Local<u32>,
) {
    let dt = time.delta_secs().min(0.1);
    let (Some(mut clock), Some(land)) = (clock, land) else {
        return;
    };
    let now = clock.now(&time, &real) + living.moment;
    *frame = frame.wrapping_add(1);
    if dwellers.is_empty() {
        were.clear();
        return;
    }
    let dark = drawn.is_some_and(|drawn| drawn.lights() > DARK);
    let eyes: Vec<Vec3> = cameras
        .iter()
        .filter(|(camera, _)| camera.is_active)
        .map(|(_, at)| at.translation())
        .collect();
    let visitors: Vec<(Entity, Vec3, f32)> = visits
        .iter()
        .map(|(entity, at)| {
            let at = at.translation();
            let speed = were
                .insert(entity, at)
                .filter(|_| dt > 0.0)
                .map_or(0.0, |was| was.distance(at) / dt);
            (entity, at, speed)
        })
        .collect();
    let (land, frame) = (&*land, *frame);
    // A picture has them all where they are at that moment.
    let turns = AtomicI32::new(if living.everybody {
        i32::MAX
    } else {
        TURNS_A_FRAME
    });
    dwellers.par_iter_mut().for_each(
        |(entity, mut dweller, mut driver, body, mut pose, mut at, mut seen)| {
            let dweller = &mut *dweller;
            let home = dweller.home.clone();
            let kind = home.round.habit();
            let mut habit = *kind;
            let last = dweller.turn.take();
            let key = home.round.key(dweller.member, now, dark);
            let turn = match last {
                Some(last) if last.key == key => last,
                last if turns.fetch_sub(1, Ordering::Relaxed) > 0 => {
                    home.round.turn(&home.ways, dweller.member, now, dark, last)
                }
                // Not yet: they stay at what they were at.
                Some(last) => last,
                None => return,
            };
            let mut goal = turn.goal(now, habit.pace);
            let flies = habit.flies.is_some() && body.avatar.rig.flier().is_some();
            // By air it is there before one on foot would be.
            if flies && goal.act.is_none() {
                goal = turn.end().unwrap_or(goal);
            }
            let away = turn.act == Act::Away;
            let rests = away || turn.act == Act::Sleep;
            dweller.turn = Some(turn);
            let asks = (!rests && !deeds.is_quiet())
                .then(|| {
                    let who = (dweller.seed, dweller.member);
                    deeds.of(entity, who, dweller.stands(), deeds::likes_of(kind))
                })
                .flatten();
            let mover = dweller
                .mover
                .get_or_insert_with(|| Mover::at(&goal, share_of(dweller.seed, dweller.member)));
            let was = (mover.meets(), mover.flees(), dweller.wings.is_up());
            let mut gesture = None;
            dweller.trusts -= dt;
            match asks {
                Some(Asks::Eats { at, middle }) => {
                    let place = if home.ways.holds(at) {
                        at
                    } else {
                        home.ways.near(at).unwrap_or(at)
                    };
                    goal = Goal {
                        at: place,
                        looks: Some(middle - place),
                        act: Some(Act::Graze),
                    };
                    habit.pace = (2.4 * habit.pace).min(habit.run);
                    dweller.trusts = TRUSTS;
                    if mover.at.distance(place) < 0.5 {
                        dweller.doing.relishes();
                        dweller.tastes -= dt;
                        if dweller.tastes < 0.0 {
                            let own =
                                round::share(dweller.seed, [44, dweller.member as u64, now as u64]);
                            dweller.tastes = 3.0 + 9.0 * own;
                            dweller.news = Some(Say::Pleased);
                        }
                    }
                }
                Some(Asks::Greets { number, by }) if number > dweller.heeds => {
                    dweller.heeds = number;
                    dweller.called = Some(by);
                    dweller.news = Some(Say::Hello);
                    if kind.talks > 0.0 {
                        gesture = Some("Greeting");
                    }
                    if !dweller.seated.is_down() {
                        mover.turns_to(if kind.greets { 16.0 } else { 3.6 }, 32.0, None);
                    }
                }
                Some(Asks::Stroked { number, by }) => {
                    dweller.called = Some(by);
                    if number > dweller.heeds {
                        dweller.heeds = number;
                        dweller.news = Some(Say::Pleased);
                        gesture = doing::pleased(dweller.kind, &dweller.who);
                    }
                    dweller.trusts = TRUSTS;
                    mover.turns_to(0.8, 6.0, Some(deeds::comes_to(dweller.tall)));
                }
                _ => {}
            }
            if dweller.trusts > 0.0 {
                habit.wary = habit.wary.min(TRUSTED);
            }
            let habit = &habit;

            dweller.called = dweller.called.filter(|_| mover.meets());
            let visitor = minded(&visitors, dweller.called, mover.at, dweller.height);
            // Where somebody sits already they do not sit down too.
            if let Some(Act::Seat(_)) = goal.act
                && !dweller.seated.is_down()
                && visitors
                    .iter()
                    .any(|(_, place, _)| place.xz().distance(goal.at) < 0.45)
            {
                goal.at += goal.looks.unwrap_or(Vec2::X) * 1.4;
                goal.act = Some(Act::Stand);
            }
            // On the land where that is what they stand on, and otherwise on what the
            // survey found there.
            let floor = |place: Vec2| {
                let ground = land.world_height_at(place.x, place.y);
                let of_the_land = |at: Vec2| land.world_height_at(at.x, at.y);
                home.ways.built_at(place, of_the_land).unwrap_or(ground)
            };
            // One who floats lies as deep in the water as they do, and wades where it
            // is no deeper.
            let scale = dweller.scale;
            let deep = body.avatar.rig.waterline().map(|deep| deep * scale);
            let afloat = |place: Vec2| {
                let floats = home.ways.water_at(place)? - deep?;
                (floats > land.world_height_at(place.x, place.y)).then_some(floats)
            };
            let bears = |place: Vec2| afloat(place).unwrap_or_else(|| floor(place));

            let air = flies.then(|| {
                let (seed, member) = (dweller.seed, dweller.member as u64);
                let near: Vec<Visitor> = visitors
                    .iter()
                    .filter(|(_, place, _)| (place.y - home.at.y).abs() < 9.0)
                    .map(|(_, place, speed)| Visitor {
                        at: place.xz(),
                        far: place.xz().distance(mover.at),
                        speed: *speed,
                    })
                    .collect();
                let now = wings::Now {
                    dt,
                    goal: &goal,
                    habit,
                    ways: &home.ways,
                    sky: wings::Sky {
                        middle: home.at,
                        top: home.top,
                        scale: home.scale / habit.size,
                    },
                    visitors: &near,
                    share: &|of| round::share(seed, [20, of, member]),
                    floor: &bears,
                };
                dweller.wings.go_on(&now, mover)
            });
            let air = air.flatten();
            let frightened = !was.2 && dweller.wings.is_up() && {
                let near = 2.0 * habit.wary;
                visitors
                    .iter()
                    .any(|(_, place, _)| place.xz().distance(mover.at) < near)
            };
            let act = if air.is_some() {
                None
            } else {
                let goal = Wings::stays(goal, habit, mover);
                mover.step(dt, &goal, (habit, dweller.tall), &home.ways, visitor)
            };
            let seat = act.and_then(|act| match act {
                Act::Seat(seat) => home.seats.get(seat).copied(),
                _ => None,
            });
            dweller.seated.go_on(dt, seat, mover.velocity.length());
            if frightened || (habit.wary > 0.0 && !was.1 && mover.flees()) {
                dweller.news = Some(Say::Alarm);
            } else if !was.0 && mover.meets() && dweller.news.is_none() {
                dweller.news = Some(Say::Hello);
            }
            dweller.talks = act == Some(Act::Talk) && !mover.meets();
            let open = dweller.says.as_mut().and_then(|says| says.go_on(dt));
            if open.is_none() {
                dweller.says = None;
            }
            // Nobody calls with their mouth in the grass.
            let act = act.map(|act| match act {
                Act::Graze if open.is_some() => Act::Stand,
                act => act,
            });

            let up = air.and_then(|air| air.height);
            let floats = up.is_none() && afloat(mover.at).is_some();
            let height = up.unwrap_or_else(|| bears(mover.at));
            if up.is_some() || dweller.height.is_nan() || (height - dweller.height).abs() > 1.5 {
                dweller.height = height;
            }
            dweller.height += (height - dweller.height) * (1.0 - (-12.0 * dt).exp());
            let mut place = Vec3::new(mover.at.x, dweller.height, mover.at.y);
            // The waves lift and tip one who floats (#2161).
            let rides = water
                .as_ref()
                .filter(|_| floats)
                .and_then(|water| water.ride(place, dweller.tall));
            place.y += rides.map_or(0.0, |(lift, _)| lift);
            let far = eyes
                .iter()
                .map(|eye| eye.distance(place))
                .fold(f32::MAX, f32::min);
            let hidden = far > SEEN + SEEN_EACH * dweller.tall || (away && act.is_some());
            // Every joint hangs on it: written where there is something to see.
            if !hidden {
                at.set_if_neq(Transform {
                    translation: place,
                    rotation: air.map_or_else(
                        || {
                            let tips = rides.map_or(Quat::IDENTITY, |(_, tips)| tips);
                            tips * Quat::from_rotation_y(mover.facing)
                        },
                        |air| Quat::from_euler(EulerRot::YXZ, mover.facing, -air.nose, -air.bank),
                    ),
                    scale: Vec3::splat(dweller.scale),
                });
            }
            seen.set_if_neq(if hidden {
                Visibility::Hidden
            } else {
                Visibility::Inherited
            });
            let asked = dweller.doing.go_on(dt, act, (dweller.kind, &dweller.who));
            dweller.asked = gesture
                .or(asked)
                .or(dweller.asked.take())
                .filter(|_| air.is_none());
            dweller.owed += dt;
            // The farther, the fewer frames it is posed in.
            let every = match far / (0.6 + 0.4 * dweller.tall) {
                ..25.0 => 1,
                ..55.0 => 2,
                ..110.0 => 4,
                _ => 8,
            };
            if hidden || !(frame.wrapping_add(entity.index_u32())).is_multiple_of(every) {
                return;
            }
            let round = Quat::from_rotation_y(mover.facing);
            let ground = |point: Vec3| {
                let there = place + round * (point * scale);
                let up = land.normal_at(there.x, there.z);
                Some(Ground {
                    position: Vec3::new(point.x, (floor(there.xz()) - place.y) / scale, point.z),
                    normal: round.inverse() * up,
                })
            };
            let (doing, seated) = (&dweller.doing, &dweller.seated);
            let lay = |rig: &symbios_avatar::Rig, pose: &mut symbios_avatar::anim::Pose| {
                doing.lay(rig, pose);
                seated.lay(rig, pose, scale);
                voices::open_mouth(rig, pose, open.unwrap_or(0.0));
            };
            let inputs = symbios_avatar::anim::Inputs {
                delta: std::mem::take(&mut dweller.owed),
                velocity: Vec3::new(
                    mover.velocity.x,
                    air.map_or(0.0, |air| air.climbs),
                    mover.velocity.y,
                ) / scale,
                at: place / scale,
                facing: mover.facing,
                turn: mover.turn,
                swimming: floats,
                flight: air.map(|air| air.flight),
                gesture: dweller.asked.take(),
                lids: (doing.lids > 0.05 && open.is_none()).then_some(doing.lids),
                over_settled: Some(&lay),
                ..Default::default()
            };
            if let Some(driven) = driver.drive(&body.avatar.rig, &inputs, ground) {
                pose.0 = driven.pose;
            }
        },
    );
}

/// Who is where in `world` and what they do there, for the render tool's log and its
/// camera.
pub fn who_is_where(world: &mut World) -> Vec<(String, Vec3)> {
    let mut dwellers = world.query::<&Dweller>();
    let mut all: Vec<_> = dwellers
        .iter(world)
        .map(|dweller| {
            let act = dweller.turn.as_ref().map(|turn| {
                let up = if dweller.wings.is_up() { " aloft" } else { "" };
                format!("{:?}{up}", turn.act)
            });
            let who = format!("{} {}", dweller.who, act.unwrap_or_default());
            (who, dweller.member, dweller.stands())
        })
        .collect();
    all.sort_by(|a, b| (&a.0, a.1).cmp(&(&b.0, b.1)));
    all.into_iter().map(|(who, _, at)| (who, at)).collect()
}

/// Those of one home who are about.
#[derive(Clone, Debug, PartialEq)]
pub struct Neighbours {
    /// The animal they are, or people.
    pub who: String,
    pub count: usize,
    /// What most of them do.
    pub doing: &'static str,
    /// Where the nearest of them is.
    pub at: Vec3,
}

/// Who lives within `far` metres of `from` and is about, home by home, the nearest
/// first: what an agent is told of them.
pub fn neighbours(world: &mut World, from: Vec3, far: f32) -> Vec<Neighbours> {
    /// How far off one is, where, what they do and who they are.
    type One = (f32, Vec3, &'static str, Arc<str>);
    let mut homes = std::collections::BTreeMap::<Entity, Vec<One>>::new();
    let mut dwellers = world.query::<&Dweller>();
    for dweller in dwellers.iter(world) {
        let act = dweller.turn.as_ref().map(|turn| turn.act);
        let at = dweller.stands();
        let off = at.distance(from);
        if act == Some(Act::Away) || off > far {
            continue;
        }
        let doing = match (dweller.wings.is_up(), act) {
            (true, _) => "flying",
            (_, Some(act)) => act.word(),
            _ => "standing",
        };
        homes
            .entry(dweller.of)
            .or_default()
            .push((off, at, doing, dweller.who.clone()));
    }
    let mut all: Vec<(f32, Neighbours)> = homes
        .into_values()
        .filter_map(|mut own| {
            own.sort_by(|a, b| a.0.total_cmp(&b.0));
            let (off, at, _, who) = own.first()?.clone();
            let times = |what: &str| own.iter().filter(|(_, _, doing, _)| *doing == what).count();
            let doing = own.iter().map(|(_, _, doing, _)| *doing);
            let doing = doing.max_by_key(|doing| (times(doing), *doing))?;
            Some((
                off,
                Neighbours {
                    who: who.to_string(),
                    count: own.len(),
                    doing,
                    at,
                },
            ))
        })
        .collect();
    all.sort_by(|a, b| a.0.total_cmp(&b.0));
    all.into_iter().map(|(_, own)| own).collect()
}

/// Some way to look, for one the day does not say.
fn share_of(seed: u64, member: usize) -> f32 {
    round::share(seed, [8, member as u64, 0]) * std::f32::consts::TAU
}

#[cfg(test)]
mod tests {
    use super::ways::On;
    use super::*;

    pub(super) fn home(seed: u64, count: usize, scale: f32) -> Arc<Home> {
        let mut survey = Survey::begin(Vec2::ZERO, 12.0);
        while !survey.go_on(5000, |_| Some((0.0, On::Land))) {}
        let ways = survey.done().expect("open");
        let habit = kinds::habit_of("cow").expect("known");
        let round = Round::new(habit, seed, count, 12.0, &ways, Vec::new());
        Arc::new(Home {
            at: Vec3::ZERO,
            scale,
            ways,
            round,
            seats: Vec::new(),
            top: 0.0,
        })
    }

    fn dwelling(seed: u64, count: usize, home: Option<Arc<Home>>) -> Dwelling {
        Dwelling {
            params: InhabitantsParams {
                who: "cow".into(),
                count: count as u32,
                seed,
                ..Default::default()
            },
            enrolled: Some(Enrolled { seed, count }),
            survey: None,
            home,
            bodies: bodies::Bodies::default(),
        }
    }

    pub(super) fn cow(
        of: Entity,
        home: Arc<Home>,
        seed: u64,
        member: usize,
    ) -> (Dweller, BodyReach) {
        let own = Dweller {
            of,
            scale: home.scale,
            home,
            who: "cow".into(),
            dress: "".into(),
            piece: seed,
            seed,
            member,
            kind: RiggedKind::Person,
            tall: 1.6,
            furred: false,
            turn: None,
            mover: None,
            doing: Doing::new(seed, None),
            seated: seats::Seated::default(),
            wings: Wings::default(),
            owed: 0.0,
            asked: None,
            height: 0.0,
            orphaned: 0.0,
            speaker: 0,
            news: None,
            says: None,
            talks: false,
            heeds: 0,
            trusts: 0.0,
            called: None,
            tastes: 0.0,
        };
        (own, BodyReach(1.0))
    }

    pub(super) fn pass(app: &mut App, seconds: f32) {
        for _ in 0..(seconds * 10.0) as usize {
            app.world_mut()
                .resource_mut::<Time>()
                .advance_by(std::time::Duration::from_millis(100));
            app.update();
        }
    }

    /// A dog minds whoever calls it, though somebody else stands nearer, and the nearest
    /// again when the one who called has gone.
    #[test]
    fn a_dog_minds_whoever_calls_it() {
        let [one, other, gone] = [1, 2, 3].map(|k| Entity::from_raw_u32(k).unwrap());
        let visitors = [
            (one, Vec3::new(2.0, 0.0, 0.0), 0.0),
            (other, Vec3::new(9.0, 0.0, 0.0), 1.0),
        ];
        let far = |called| minded(&visitors, called, Vec2::ZERO, 0.0).map(|who| who.far);
        assert_eq!(far(None), Some(2.0));
        assert_eq!(far(Some(other)), Some(9.0));
        assert_eq!(far(Some(gone)), Some(2.0));
    }

    /// A hand goes out to an animal once it is near enough, and comes back when one
    /// walks away from it.
    #[test]
    fn a_hand_waits_for_the_cow() {
        use deeds::{Deed, Deeds, Did, STROKES};
        let mut app = App::new();
        app.init_resource::<Time>()
            .init_resource::<Deeds>()
            .add_message::<Did>()
            .add_systems(Update, deeds::gather);
        let world = app.world_mut();
        let home = home(7, 1, 1.0);
        let cow = world.spawn(cow(Entity::PLACEHOLDER, home, 7, 0)).id();
        let by = world.spawn(GlobalTransform::from_xyz(2.6, 0.0, 0.0)).id();
        world.write_message(Did {
            deed: Deed::Stroke,
            by,
            at: Vec3::ZERO,
        });
        let stands = |app: &mut App, x: f32| {
            app.world_mut()
                .entity_mut(by)
                .insert(GlobalTransform::from_xyz(x, 0.0, 0.0));
        };
        let at = |app: &App| {
            let made = app.world().resource::<Deeds>().of_hands(by);
            made.map(|made| (made.to, made.age))
        };
        pass(&mut app, 1.0);
        assert_eq!(at(&app), Some((Some(cow), 0.0)));
        stands(&mut app, 1.5);
        pass(&mut app, 1.0);
        let (_, age) = at(&app).expect("still at it");
        assert!((0.5..1.5).contains(&age), "{age}");
        stands(&mut app, 4.0);
        pass(&mut app, 0.1);
        let (_, age) = at(&app).expect("the hand on its way back");
        assert!((0.78 * STROKES..STROKES).contains(&age), "{age}");
        pass(&mut app, 1.0);
        assert_eq!(at(&app), None);
    }

    /// A herd whose piece its owner changes waits while the ground about its new home
    /// is read, however long that takes, and goes on there, as large as it is now; one
    /// whose piece is gone goes too, and so does one whose world has been left.
    #[test]
    fn a_herd_waits_for_its_changed_piece() {
        let mut app = App::new();
        app.init_resource::<Time>()
            .init_resource::<Living>()
            .add_systems(Update, adopt);
        let world = app.world_mut();
        let old = world.spawn(dwelling(7, 2, None)).id();
        let all: Vec<Entity> = (0..2)
            .map(|member| world.spawn(cow(old, home(7, 2, 1.0), 7, member)).id())
            .collect();
        world.despawn(old);
        let new = world.spawn(dwelling(7, 2, None)).id();
        pass(&mut app, 8.0);
        assert!(app.world().get_entity(all[0]).is_ok(), "gone too soon");

        app.world_mut().get_mut::<Dwelling>(new).unwrap().home = Some(home(7, 2, 2.0));
        app.world_mut().resource_mut::<Living>().surveyed = true;
        pass(&mut app, 3.0);
        for one in &all {
            let one = app.world().entity(*one);
            let dweller = one.get::<Dweller>().unwrap();
            assert_eq!((dweller.of, dweller.scale, dweller.tall), (new, 2.0, 3.2));
            assert_eq!(one.get::<BodyReach>().unwrap().0, 2.0);
        }

        app.world_mut().despawn(new);
        pass(&mut app, 1.0);
        assert!(app.world().get_entity(all[0]).is_ok());
        pass(&mut app, 1.0);
        assert!(app.world().get_entity(all[0]).is_err(), "still there");

        let left = app.world_mut().spawn(cow(new, home(7, 2, 1.0), 7, 0)).id();
        let mut living = app.world_mut().resource_mut::<Living>();
        (living.surveyed, living.elsewhere) = (false, true);
        pass(&mut app, 2.0);
        assert!(app.world().get_entity(left).is_err(), "in the next world");
    }

    /// #2166: in a world rolled anew nobody of the last one waits for an heir, however
    /// long it takes to stand, and a house that is left of it asks for nobody. After
    /// an edit who is still named waits, every copy of a herd alike.
    #[test]
    fn nobody_of_a_rolled_over_world_walks_on_in_the_air() {
        use crate::state::EditableRecord;

        let herd = |seed: u64| {
            let mut record = RoomRecord::default_for_did("did:plc:rolled");
            let piece = Generator::from_kind(GeneratorKind::Inhabitants(InhabitantsParams {
                who: "cow".into(),
                count: 1,
                seed,
                ..Default::default()
            }));
            let mut house = Generator::default_cuboid();
            house.children.push(piece);
            record.generators.insert("house".into(), house);
            record
        };
        let mut app = App::new();
        app.init_resource::<Time>()
            .init_resource::<Living>()
            .insert_resource(LiveRoomRecord(herd(7)))
            .add_systems(Update, (clear_out, adopt).chain());
        // A record is read before anybody lives in its world.
        app.update();
        let gone = app.world_mut().spawn_empty().id();
        app.world_mut().despawn(gone);
        let both = |app: &mut App| {
            let (one, mut copy) = (
                cow(gone, home(7, 1, 1.0), 7, 0),
                cow(gone, home(7, 1, 1.0), 7, 0),
            );
            copy.0.seed = draw(7, [9, 1, 0]);
            [
                app.world_mut().spawn(one).id(),
                app.world_mut().spawn(copy).id(),
            ]
        };
        let is_there = |app: &App, who: [Entity; 2]| who.map(|e| app.world().get_entity(e).is_ok());

        let herds = both(&mut app);
        let mut edited = herd(7);
        edited
            .generators
            .insert("another".into(), Generator::default_cuboid());
        app.world_mut().resource_mut::<LiveRoomRecord>().0 = edited;
        pass(&mut app, 8.0);
        assert_eq!(is_there(&app, herds), [true; 2], "their piece is named");

        // The same dice in another dress name them again, but not for these.
        let old = dwelling(7, 1, Some(home(7, 1, 1.0)));
        let old = app.world_mut().spawn(old).id();
        let mut dressed = herd(7);
        dressed.grown = Some(crate::pds::GrownFrom {
            recipe: "another".into(),
            ..Default::default()
        });
        app.world_mut().resource_mut::<LiveRoomRecord>().0 = dressed.clone();
        app.update();
        assert_eq!(is_there(&app, herds), [false; 2], "still there");
        let old = app.world().get::<Dwelling>(old).expect("it stands");
        assert!(old.home.is_none() && old.enrolled.is_none());

        // A piece that is taken out of a world takes its herd with it.
        let herds = both(&mut app);
        app.update();
        assert_eq!(is_there(&app, herds), [true; 2], "of the world as it is");
        dressed.generators.remove("house");
        app.world_mut().resource_mut::<LiveRoomRecord>().0 = dressed;
        app.update();
        assert_eq!(is_there(&app, herds), [false; 2], "nobody names them");
    }
}
