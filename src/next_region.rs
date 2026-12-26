//! The region behind the door, made ready while one still walks up to it
//! (#2100).
//!
//! Going through a door used to begin everything at the step through it:
//! ask for the region's record, build its ground, build what stands on it -
//! seconds behind a curtain in a browser. All of that can begin a few steps
//! earlier. [`NextRegion`] is the one place that holds what is ready, and the
//! one that decides for which region and for how long.
//!
//! # Which region, and when it is let go
//!
//! One at a time. The nearest door whose region is known and which the
//! person is going towards - or stands before - is the one, once that has
//! held for [`DWELL_SECS`] ([`wanted_door`], [`Choice`]). A hall of seven
//! doors walked past therefore asks for the doors one heads for, not for
//! seven: another region is asked for only when its door has been the
//! nearer choice for [`SWITCH_SECS`], and never within [`ASK_GAP_SECS`] of
//! the last. What is held goes when its door is well out of reach, when the
//! person arrives somewhere else, when a journey to it comes to nothing, and
//! with the session. Memory running short takes the ground and leaves the
//! record.
//!
//! A gateway's picker leads to whoever is chosen in it, so there is no
//! region to ask for before the choice, and none is guessed.
//!
//! # What it asks of whom
//!
//! For a door within reach (12 m on foot), the record of its region, from
//! the server that keeps it - the request the step through the door makes,
//! made a few seconds sooner, and for a guest behind the same check whether
//! the owner is open to guests. The sign at the door asks for the owner's
//! name from 7 m on as it is. Nothing of a region that refuses is kept.
//! Nothing of the next region sounds, runs, loads a linked picture or tells
//! anybody that somebody is at the door.
//!
//! # What is old
//!
//! An answer is good for [`ANSWER_KEEPS_SECS`], and the owner's server is
//! asked once more right after the arrival: where the owner has saved since,
//! the newer copy takes its place ([`crate::network::room_refresh`]). A guest
//! goes in on an owner's yes of [`YES_KEEPS_SECS`] at the most. All of
//! it goes by the clock on the wall, which runs on in a tab nobody looks at.

use avian3d::prelude::LinearVelocity;
use bevy::prelude::*;
use bevy::tasks::Task;
use bevy_symbios_texture::TextureCache;

use crate::crossing::Opening;
use crate::crossing::door::Why;
use crate::crossing::frame::Frame;
use crate::crossing::over_there::unread;
use crate::diagnostics::{MetricsRegistry, SessionLog, names};
use crate::geodata::GeoFetcher;
use crate::guest::GuestVisit;
use crate::network::room_refresh::RoomRefresh;
use crate::pace::{Hurry, Pace};
use crate::pds::{PlacedHalf, RoomRecord, SovereignTextureConfig, halves_of};
use crate::player::TravelOutcome;
use crate::seeded_defaults::room::build::build_room_for_did_in_steps;
use crate::state::{AppState, CurrentRoomDid, LocalPlayer, StoredRoomRecord, TravelingTo};
use crate::terrain::{GroundAhead, GroundToShow, HeightMapSource, LayersAhead, WornLayers};
use crate::world_builder::{PendingSurfaceBakes, PortalMarker, TexturesAhead};

/// How near a door has to be on foot (m): about seven seconds of walking.
const REACH_M: f32 = 12.0;
/// A faster body has as many seconds, not as many metres - up to a limit, so
/// that somebody flying over a town does not ask for what they fly over.
const REACH_SECS: f32 = 5.0;
const MAX_REACH_M: f32 = 40.0;
/// Further for an opening (#2101): whoever flies at one runs into it while it
/// has not been asked about.
const MAX_REACH_OF_AN_OPENING_M: f32 = 120.0;
/// Somebody who is through an opening in fewer seconds than this gets it asked
/// about at once, and again after no more than [`SOON_GAP_SECS`].
const SOON_SECS: f32 = 4.0;
const SOON_GAP_SECS: f64 = 1.0;
/// Within this a person standing still counts too: they are reading the sign,
/// which has asked for the owner's name already.
const AT_THE_DOOR_M: f32 = 7.0;
/// An opening is looked into (#2102) from as far as it is walked up to.
const BEFORE_AN_OPENING_M: f32 = REACH_M;
/// Slower than this is standing (m/s).
const STANDING_MPS: f32 = 0.3;
/// The least share of one's speed that has to go towards the door: within
/// about 50 degrees of it.
const HEADING_COS: f32 = 0.64;
/// How much further than the reach what is held is kept.
const LET_GO_FACTOR: f32 = 1.5;

/// How long a door has to be the choice before its region is asked for.
const DWELL_SECS: f64 = 0.6;
/// The same while another region is held.
const SWITCH_SECS: f64 = 2.0;
/// The least time between asking for one region and for another.
const ASK_GAP_SECS: f64 = 5.0;

/// How long an answer that was asked for ahead may still be entered on.
const ANSWER_KEEPS_SECS: f64 = 120.0;
/// How long a region that could not be reached is let be, where somebody waits
/// before its opening.
const OUT_OF_REACH_KEEPS_SECS: f64 = 10.0;
/// How long an owner's yes may stand, to guests or to a way through an opening
/// of theirs (#2101). After that the step through the door asks again, and only the ground that was built - and
/// a generated world that was made - is kept.
const YES_KEEPS_SECS: f64 = 15.0;
/// An answer younger than this needs no second look after the arrival.
const JUST_ASKED_SECS: f64 = 3.0;

/// Above these a machine is asked for nothing but the record: a picture under
/// twelve frames a second, or a web page's memory well on its way to what a
/// browser grants it.
const SLOW_FRAME_MS: f64 = 80.0;
const SHORT_OF_MEMORY_BYTES: f64 = 1.5 * 1024.0 * 1024.0 * 1024.0;

/// What is ready of the region behind the nearest door. See the module docs.
#[derive(Resource)]
pub struct NextRegion {
    /// How a region is asked for: [`crate::player::ask_for_region`], as a
    /// journey asks. A field so that no test reaches for the network.
    ask_with: fn(String, bool) -> Task<TravelOutcome>,
    choice: Choice,
    held: Option<Held>,
    journey: Option<Journey>,
    /// A region entered on an answer asked for a while ago, to be looked at
    /// once more after this many frames - the swap has to be over, since it
    /// drops every request made before it.
    look_again: Option<(String, u8)>,
    /// The region one came from and the halves that stand there, off its record
    /// as saved: whoever turns round finds the way back open, and nobody comes
    /// out into a pane that waits for an answer one has had. Until that region
    /// has been asked again.
    left: Option<(String, Result<Vec<PlacedHalf>, Why>)>,
}

impl Default for NextRegion {
    fn default() -> Self {
        Self {
            ask_with: crate::player::ask_for_region,
            choice: Choice::default(),
            held: None,
            journey: None,
            look_again: None,
            left: None,
        }
    }
}

/// One region, and as much of it as there is.
struct Held {
    did: String,
    asked_at: f64,
    /// The question under way, exactly as a journey asks it.
    ask: Option<Task<TravelOutcome>>,
    answer: Option<Answer>,
    /// The halves of crossings that stand there (#2101), or why nobody knows:
    /// what an opening that leads there is shut or open by. Kept while the
    /// region is asked once more, and through a journey.
    halves: Option<Result<Vec<PlacedHalf>, Why>>,
    ground: Option<GroundAhead>,
    /// Its ground has been begun, or needs none: begun once and no more,
    /// whether it came to anything, was taken, or was let go for memory.
    ground_begun: bool,
    /// What the ground wears, and then what stands on it, each once the one
    /// before is done.
    layers: Option<LayersAhead>,
    textures: Option<TexturesAhead>,
    /// What its ground wears, from the world it is seen in through its
    /// opening (#2102).
    worn: Option<WornLayers>,
    /// It is being built to be seen (#2102), and bakes what it wears itself.
    shown: bool,
}

/// What a region is shown with, before anybody goes there (#2102).
pub(crate) struct ToShow {
    pub(crate) record: RoomRecord,
    /// `None` where it stands on the very ground of the region one is in.
    pub(crate) ground: Option<GroundToShow>,
    pub(crate) layers: Option<LayersAhead>,
}

/// What the region's owner has.
enum Answer {
    Saved(Box<RoomRecord>),
    /// No saved world: the one everybody sees then, once it is made.
    Unsaved {
        making: Option<Task<RoomRecord>>,
        made: Option<Box<RoomRecord>>,
    },
}

impl Answer {
    fn record(&self) -> Option<&RoomRecord> {
        match self {
            Answer::Saved(record) => Some(record),
            Answer::Unsaved { made, .. } => made.as_deref(),
        }
    }
}

/// A journey under way, for the line that says how long it took.
struct Journey {
    did: String,
    began: f64,
    had: &'static str,
}

/// What a journey begins with, where its region was asked for ahead.
pub(crate) struct Entry {
    pub(crate) outcome: EntryOutcome,
    /// The generated world of an owner without a saved one, made already.
    pub(crate) made: Option<Box<RoomRecord>>,
}

/// The answer, or the question still under way.
pub(crate) enum EntryOutcome {
    Here(Box<TravelOutcome>),
    OnItsWay(Task<TravelOutcome>),
    /// Too old an answer: to be asked again.
    AskAgain,
}

impl NextRegion {
    /// Somebody sets out for `did`: hand over what is known of it. `None`
    /// where nothing is, or it is too old, and the journey asks as ever.
    ///
    /// The ground stays here until the terrain asks for it
    /// ([`take_ground`](Self::take_ground)).
    pub(crate) fn enter(&mut self, did: &str, on_a_yes: bool, now: f64) -> Option<Entry> {
        let entry = self
            .held
            .as_mut()
            .filter(|held| held.did == did)
            .and_then(|held| held.enter(on_a_yes, now));
        self.look_again = match (&entry, &self.held) {
            (
                Some(Entry {
                    outcome: EntryOutcome::Here(outcome),
                    ..
                }),
                Some(held),
            ) if matches!(**outcome, Ok(Ok(_))) && now - held.asked_at > JUST_ASKED_SECS => {
                Some((did.to_owned(), 0))
            }
            _ => None,
        };
        let ground = self
            .held
            .as_ref()
            .filter(|held| held.did == did)
            .and_then(|held| held.ground.as_ref());
        self.journey = Some(Journey {
            did: did.to_owned(),
            began: now,
            had: match (&entry, ground.map(GroundAhead::is_ready)) {
                (None, _) => "nothing ready",
                (Some(_), Some(true)) => "record and ground ready",
                (Some(_), Some(false)) => "record ready, ground on its way",
                (Some(_), None) => "record ready",
            },
        });
        entry
    }

    /// One that has asked `did` and was told `halves`.
    #[cfg(test)]
    pub(crate) fn told(did: &str, halves: Result<Vec<PlacedHalf>, Why>) -> Self {
        // A journey goes on from this question, and asks no server.
        let never = bevy::tasks::IoTaskPool::get_or_init(Default::default)
            .spawn(std::future::pending::<TravelOutcome>());
        Self {
            held: Some(Held {
                did: did.to_owned(),
                asked_at: 0.0,
                ask: Some(never),
                answer: None,
                halves: Some(halves),
                ground: None,
                ground_begun: false,
                layers: None,
                textures: None,
                worn: None,
                shown: false,
            }),
            ..Self::default()
        }
    }

    /// What is known of the halves that stand in the region `did`: `None` while
    /// nobody has asked or answered.
    pub(crate) fn over_there(&self, did: &str) -> Option<&Result<Vec<PlacedHalf>, Why>> {
        self.held
            .as_ref()
            .filter(|held| held.did == did)
            .and_then(|held| held.halves.as_ref())
            .or_else(|| {
                let (left, halves) = self.left.as_ref()?;
                (left == did).then_some(halves)
            })
    }

    /// Setting out from `room`, whose saved record is `stored`.
    fn leave(&mut self, room: &str, stored: Option<&RoomRecord>) {
        if self.left.as_ref().is_none_or(|(left, _)| left != room) {
            self.left = stored.map(|stored| (room.to_owned(), Ok(halves_of(stored))));
        }
    }

    /// The ground of the terrain `source` names, if it is this region's.
    pub(crate) fn take_ground(&mut self, source: Option<&String>) -> Option<GroundAhead> {
        let held = self.held.as_mut()?;
        if held.ground.as_ref()?.is_for(source) {
            held.ground.take()
        } else {
            None
        }
    }

    /// Let go of everything held.
    fn let_go(&mut self, fetcher: Option<&mut GeoFetcher>) {
        if let Some(ground) = self.held.take().and_then(|held| held.ground) {
            ground.abandon(fetcher);
        }
    }

    /// Ask for `did`, dropping what is held of another region.
    fn ask(&mut self, did: String, guest: bool, now: f64, fetcher: Option<&mut GeoFetcher>) {
        let ask = Some((self.ask_with)(did.clone(), guest));
        match self.held.as_mut().filter(|held| held.did == did) {
            // An old answer: the ground stays, and is good if the new one
            // builds the same.
            Some(held) => {
                held.asked_at = now;
                held.ask = ask;
                held.answer = None;
            }
            None => {
                self.let_go(fetcher);
                self.held = Some(Held {
                    did,
                    asked_at: now,
                    ask,
                    answer: None,
                    halves: None,
                    ground: None,
                    ground_begun: false,
                    layers: None,
                    textures: None,
                    worn: None,
                    shown: false,
                });
            }
        }
    }

    /// The bake of the ground's layer `at`, if it is this region's.
    pub(crate) fn take_layer(
        &mut self,
        at: usize,
        layer: &SovereignTextureConfig,
        size: u32,
    ) -> Option<Task<crate::offload::GenResult>> {
        self.held.as_mut()?.layers.as_mut()?.take(at, layer, size)
    }

    /// What `did` is shown with through an opening that leads there (#2102),
    /// once it is known and its ground is built. What is to be used again on
    /// the way in stays here.
    pub(crate) fn show(&mut self, did: &str, meshes: &mut Assets<Mesh>) -> Option<ToShow> {
        let held = self.held.as_mut().filter(|held| held.did == did)?;
        let record = held.answer.as_ref()?.record()?;
        // A piece of real Berlin is a town of its own weight: not shown.
        if !held.ground_begun || record.geo_source.is_some() {
            return None;
        }
        let ground = match held.ground.as_mut() {
            Some(ground) => Some(ground.show(meshes)?),
            None => None,
        };
        held.shown = true;
        Some(ToShow {
            record: record.clone(),
            ground,
            layers: Some(
                held.layers
                    .take()
                    .unwrap_or_else(|| LayersAhead::of(record)),
            ),
        })
    }

    /// The region is seen, or nobody is going to see it after all (`worn` is
    /// `None`): what its ground wears is there for the way in, and what the view
    /// left out may be baked.
    pub(crate) fn is_shown(&mut self, did: &str, worn: Option<WornLayers>) {
        if let Some(held) = self.held.as_mut().filter(|held| held.did == did) {
            // What was left out of the view is not what the ground wears.
            let material = held.answer.as_ref().and_then(Answer::record).map(|record| {
                crate::pds::find_terrain_config(record)
                    .map(|terrain| terrain.material.clone())
                    .unwrap_or_default()
            });
            held.worn =
                worn.filter(|worn| material.is_some_and(|material| worn.are_for(&material)));
            held.shown = false;
        }
    }

    /// Whether `did` is still the region held.
    pub(crate) fn holds(&self, did: &str) -> bool {
        self.held.as_ref().is_some_and(|held| held.did == did)
    }

    /// What a ground of `material` wears, if it has been laid already.
    pub(crate) fn take_worn(
        &mut self,
        material: &crate::pds::SovereignMaterialConfig,
    ) -> Option<WornLayers> {
        let worn = &mut self.held.as_mut()?.worn;
        if !worn.as_ref()?.are_for(material) {
            return None;
        }
        worn.take()
    }
}

impl Held {
    /// `on_a_yes`: only on the owner's yes, to a guest or to a way through an
    /// opening of theirs (#2101).
    fn enter(&mut self, on_a_yes: bool, now: f64) -> Option<Entry> {
        if let Some(ask) = self.ask.take() {
            return Some(Entry {
                outcome: EntryOutcome::OnItsWay(ask),
                made: None,
            });
        }
        if self.is_old(now) {
            return None;
        }
        let old_yes = on_a_yes && now - self.asked_at > YES_KEEPS_SECS;
        let (record, made) = match self.answer.take()? {
            Answer::Saved(_) if old_yes => {
                return Some(Entry {
                    outcome: EntryOutcome::AskAgain,
                    made: None,
                });
            }
            Answer::Unsaved { made, .. } if old_yes => {
                return Some(Entry {
                    outcome: EntryOutcome::AskAgain,
                    made,
                });
            }
            Answer::Saved(record) => (Some(*record), None),
            Answer::Unsaved { made, .. } => (None, made),
        };
        Some(Entry {
            outcome: EntryOutcome::Here(Box::new(Ok(Ok(record)))),
            made,
        })
    }

    /// Whether the region is to be asked for anew - one that refused as
    /// well, so that somebody who stands at its door asks no oftener.
    fn is_old(&self, now: f64) -> bool {
        let keeps = match self.halves {
            Some(Err(Why::OutOfReach)) => OUT_OF_REACH_KEEPS_SECS,
            _ => ANSWER_KEEPS_SECS,
        };
        now - self.asked_at > keeps
    }

    fn record(&self) -> Option<&RoomRecord> {
        self.answer.as_ref()?.record()
    }

    /// Bake what the region wears, once its ground is there: see
    /// [`TexturesAhead`]. `busy` is whether the workers have something of the
    /// region one is in to do.
    fn dress(
        &mut self,
        pending: &mut PendingSurfaceBakes,
        cache: &TextureCache,
        busy: bool,
        now: f64,
        log: &mut SessionLog,
    ) {
        let Some(record) = self.answer.as_ref().and_then(Answer::record) else {
            return;
        };
        let built = self.ground.as_ref().is_none_or(GroundAhead::is_ready);
        if !self.ground_begun || !built || self.shown {
            return;
        }
        if self.worn.is_none() {
            let layers = self.layers.get_or_insert_with(|| LayersAhead::of(record));
            if !layers.go_on(busy) {
                return;
            }
        }
        self.textures
            .get_or_insert_with(|| TexturesAhead::of(record))
            .go_on(record, pending, cache, busy, now, Some(log));
    }

    /// Take in whatever has come: the owner's answer, or the generated world.
    fn hear(&mut self, fetcher: Option<&mut GeoFetcher>) {
        let known = self.record().is_some();
        self.take_in();
        // A second answer may build another ground than the first did.
        if !known
            && let Some(source) = self.record().map(crate::terrain::terrain_source_key)
            && self
                .ground
                .as_ref()
                .is_some_and(|ground| !ground.is_for(source.as_ref()))
        {
            if let Some(ground) = self.ground.take() {
                ground.abandon(fetcher);
            }
            self.ground_begun = false;
        }
    }

    fn take_in(&mut self) {
        if let Some(outcome) = self.ask.as_mut().and_then(finished) {
            self.ask = None;
            self.halves = Some(match &outcome {
                // Below, once the record is cleaned.
                Ok(Ok(_)) => Ok(Vec::new()),
                Ok(Err(failure)) => Err(unread(failure)),
                Err(refusal) => Err(Why::Guests(*refusal)),
            });
            self.answer = match outcome {
                Ok(Ok(Some(mut record))) => {
                    record.sanitize();
                    self.halves = Some(Ok(halves_of(&record)));
                    Some(Answer::Saved(Box::new(record)))
                }
                Ok(Ok(None)) => {
                    let did = self.did.clone();
                    let making = bevy::tasks::AsyncComputeTaskPool::get().spawn(async move {
                        // Nobody ever waits for it: a journey that comes
                        // before it is done makes its own.
                        let mut pace = Pace::gently(&Hurry::default());
                        let mut record = build_room_for_did_in_steps(&did, &mut pace).await;
                        pace.rest().await;
                        record.sanitize();
                        record
                    });
                    Some(Answer::Unsaved {
                        making: Some(making),
                        made: None,
                    })
                }
                // Refused, unreadable or out of reach: nothing is kept, and
                // the step through the door asks for itself and says why.
                Ok(Err(_)) | Err(_) => None,
            };
        }
        if let Some(Answer::Unsaved { making, made }) = self.answer.as_mut()
            && let Some(record) = making.as_mut().and_then(finished)
        {
            *making = None;
            *made = Some(Box::new(record));
        }
    }

    /// Begin its ground, unless it is the one that stands.
    fn begin_ground(
        &mut self,
        standing: Option<&HeightMapSource>,
        now: f64,
        fetcher: Option<&mut GeoFetcher>,
    ) {
        if self.ground_begun {
            return;
        }
        let Some(record) = self.record() else {
            return;
        };
        self.ground = if standing.is_some_and(|s| s.0 == crate::terrain::terrain_source_key(record))
        {
            None
        } else {
            GroundAhead::begin(record, fetcher, now)
        };
        self.ground_begun = true;
    }

    /// Go on with the ground under way.
    fn go_on(&mut self, fetcher: Option<&mut GeoFetcher>) {
        if let Some(ground) = self.ground.as_mut()
            && !ground.advance(fetcher)
        {
            self.ground = None;
        }
    }
}

/// The answer of a task that has one.
fn finished<T>(task: &mut Task<T>) -> Option<T> {
    futures_lite::future::block_on(futures_lite::future::poll_once(task))
}

/// The doors, and which of them are openings.
type Portals<'w, 's> = Query<
    'w,
    's,
    (
        &'static PortalMarker,
        &'static GlobalTransform,
        Option<&'static Opening>,
    ),
>;

/// Where the body is and where it is going.
#[derive(Clone, Copy, Debug)]
struct Walker {
    at: Vec3,
    velocity: Vec3,
}

impl Walker {
    fn reach(self, opening: bool) -> f32 {
        let most = if opening {
            MAX_REACH_OF_AN_OPENING_M
        } else {
            MAX_REACH_M
        };
        (self.velocity.length() * REACH_SECS).clamp(REACH_M, most)
    }

    /// Whether they go towards `door`, or stand before it.
    fn means(self, door: Door) -> bool {
        let way = (door.at - self.at) * Vec3::new(1.0, 0.0, 1.0);
        let going = self.velocity * Vec3::new(1.0, 0.0, 1.0);
        if going.length() < STANDING_MPS {
            let near = if door.opening {
                BEFORE_AN_OPENING_M
            } else {
                AT_THE_DOOR_M
            };
            return door.at.distance(self.at) <= near;
        }
        going.dot(way) >= HEADING_COS * going.length() * way.length()
    }
}

/// The region of the nearest door in reach that `walker` means to go
/// through. `doors` are those that lead somewhere else.
fn wanted_door<'a>(walker: Walker, doors: impl Iterator<Item = Door<'a>>) -> Option<Wanted<'a>> {
    doors
        .map(|door| (door, door.at.distance(walker.at)))
        .filter(|&(door, distance)| distance <= walker.reach(door.opening) && walker.means(door))
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(door, distance)| Wanted {
            did: door.did,
            soon: door.opening && distance < SOON_SECS * walker.velocity.length(),
        })
}

/// A door that leads somewhere else, at its point nearest to the walker.
#[derive(Clone, Copy, Debug)]
struct Door<'a> {
    did: &'a str,
    at: Vec3,
    /// One goes through it without stopping (#2101), so it is shut to who
    /// comes before the answer does.
    opening: bool,
}

/// The region behind the door one means to go through, and whether one is
/// there too soon to make up one's mind about it.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Wanted<'a> {
    did: &'a str,
    soon: bool,
}

/// Which door is being made up one's mind about.
#[derive(Default, Debug)]
struct Choice {
    /// The door that is the nearest choice, and since when.
    wanted: Option<(String, f64)>,
    asked_at: Option<f64>,
}

impl Choice {
    /// What the frame at `now` makes of it, with `held` the region held:
    /// whether to ask for `wanted` now.
    fn settle(&mut self, now: f64, wanted: Option<Wanted>, held: Option<&str>) -> bool {
        let Some(Wanted { did: wanted, soon }) = wanted.filter(|wanted| Some(wanted.did) != held)
        else {
            self.wanted = None;
            return false;
        };
        let since = match &self.wanted {
            Some((did, since)) if did == wanted => *since,
            _ => {
                self.wanted = Some((wanted.to_owned(), now));
                now
            }
        };
        let (dwell, gap) = match (soon, held) {
            (true, _) => (0.0, SOON_GAP_SECS),
            (false, Some(_)) => (SWITCH_SECS, ASK_GAP_SECS),
            (false, None) => (DWELL_SECS, ASK_GAP_SECS),
        };
        let gap_over = self.asked_at.is_none_or(|at| now - at >= gap);
        if now - since < dwell || !gap_over {
            return false;
        }
        self.wanted = None;
        self.asked_at = Some(now);
        true
    }
}

/// Whether this machine has room for more than the next region's record, by
/// the figures the session log takes once a second.
fn has_room(metrics: Option<&MetricsRegistry>) -> bool {
    let slow = last(metrics, names::RUNTIME_FRAME_TIME_MS).is_some_and(|ms| ms > SLOW_FRAME_MS);
    !slow && !short_of_memory(metrics)
}

/// Whether what is ready is to be let go again. A slow second is no reason:
/// what stands ready costs no time, and making it anew behind the curtain
/// does.
pub(crate) fn short_of_memory(metrics: Option<&MetricsRegistry>) -> bool {
    last(metrics, names::RUNTIME_MEMORY_WASM_BYTES).is_some_and(|b| b > SHORT_OF_MEMORY_BYTES)
}

fn last(metrics: Option<&MetricsRegistry>, name: &str) -> Option<f64> {
    metrics.and_then(|m| m.gauge(name)).map(|g| g.last())
}

/// Choose the region, ask for it, build its ground, and let it go: every
/// frame somebody is in the world.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn make_the_next_region_ready(
    mut next: ResMut<NextRegion>,
    players: Query<(&GlobalTransform, Option<&LinearVelocity>), With<LocalPlayer>>,
    portals: Portals,
    (room, traveling, guest): (
        Option<Res<CurrentRoomDid>>,
        Option<Res<TravelingTo>>,
        Option<Res<GuestVisit>>,
    ),
    (standing, stored): (Option<Res<HeightMapSource>>, Option<Res<StoredRoomRecord>>),
    metrics: Option<Res<MetricsRegistry>>,
    mut fetcher: Option<ResMut<GeoFetcher>>,
    mut refresh: Option<ResMut<RoomRefresh>>,
    // The game's own clock counts a long frame short and stands still in a
    // tab nobody looks at: ages and the journey's time go by the real one.
    (clock, time): (Res<Time<Real>>, Res<Time>),
) {
    let Some(room) = room else {
        return;
    };
    let now = clock.elapsed_secs_f64();
    let game_now = time.elapsed_secs_f64();
    let next = &mut *next;
    next.look_once_more(
        traveling.as_deref().map(|t| t.target_did.as_str()),
        &room.0,
        game_now,
        refresh.as_deref_mut(),
    );

    if let Some(traveling) = traveling.as_deref() {
        if traveling.target_did != room.0 {
            next.leave(&room.0, stored.as_deref().map(|stored| &stored.0));
        }
        // Only the region one is on the way to is of use now.
        if next
            .held
            .as_ref()
            .is_some_and(|held| held.did != traveling.target_did)
        {
            next.let_go(fetcher.as_deref_mut());
        }
    } else {
        if let Some(journey) = next.journey.take() {
            if journey.did == room.0 {
                info!(
                    "Through the door in {:.2} s ({})",
                    now - journey.began,
                    journey.had
                );
            }
            // Arrived, or stopped on the way: either way it has been handed
            // over, and what was not taken is of no use.
            next.let_go(fetcher.as_deref_mut());
        }
        next.choose(
            players.single().ok(),
            &portals,
            &room.0,
            guest.is_some(),
            now,
            fetcher.as_deref_mut(),
        );
    }

    let Some(held) = next.held.as_mut() else {
        return;
    };
    held.hear(fetcher.as_deref_mut());
    // Asked again, what it answers now is what counts.
    if held.halves.is_some()
        && next
            .left
            .as_ref()
            .is_some_and(|(left, _)| *left == held.did)
    {
        next.left = None;
    }
    // On the way the region builds what it lacks itself.
    if traveling.is_none() {
        if has_room(metrics.as_deref()) {
            held.begin_ground(standing.as_deref(), game_now, fetcher.as_deref_mut());
        } else if short_of_memory(metrics.as_deref())
            && let Some(ground) = held.ground.take()
        {
            ground.abandon(fetcher.as_deref_mut());
        }
    }
    held.go_on(fetcher.as_deref_mut());
}

/// Bake what the next region wears, in what time the workers have over.
fn dress_the_next_region(
    mut next: ResMut<NextRegion>,
    traveling: Option<Res<TravelingTo>>,
    mut pending: ResMut<PendingSurfaceBakes>,
    cache: Res<TextureCache>,
    metrics: Option<Res<MetricsRegistry>>,
    mut log: ResMut<SessionLog>,
    time: Res<Time>,
) {
    if traveling.is_some() || next.held.is_none() || !has_room(metrics.as_deref()) {
        return;
    }
    let under_way = crate::offload::census::Census::global()
        .pending_snapshot()
        .len();
    let busy = under_way > pending.unasked();
    if let Some(held) = next.held.as_mut() {
        held.dress(
            &mut pending,
            &cache,
            busy,
            time.elapsed_secs_f64(),
            &mut log,
        );
    }
}

impl NextRegion {
    /// Once the region entered with a record asked for a while ago is the
    /// one stood in, look at that record once more.
    fn look_once_more(
        &mut self,
        target: Option<&str>,
        room: &str,
        now: f64,
        refresh: Option<&mut RoomRefresh>,
    ) {
        /// The frame the room changes in, and the one after, in which
        /// `note_room_swaps` drops what was asked before the change.
        const AFTER_THE_SWAP: u8 = 3;
        let Some((did, frames)) = self.look_again.as_mut() else {
            return;
        };
        if did != room {
            // Not there yet - or never to be, the journey having ended.
            if target != Some(did.as_str()) {
                self.look_again = None;
            }
            return;
        }
        *frames += 1;
        if *frames >= AFTER_THE_SWAP {
            if let Some(refresh) = refresh {
                refresh.look_again(room, now);
            }
            self.look_again = None;
        }
    }

    /// Nobody is on the way anywhere: which door it is.
    fn choose(
        &mut self,
        player: Option<(&GlobalTransform, Option<&LinearVelocity>)>,
        portals: &Portals,
        room: &str,
        guest: bool,
        now: f64,
        mut fetcher: Option<&mut GeoFetcher>,
    ) {
        let Some((at, velocity)) = player else {
            return;
        };
        let walker = Walker {
            at: at.translation(),
            velocity: velocity.map_or(Vec3::ZERO, |v| v.0),
        };
        let doors = || {
            portals
                .iter()
                .filter(|(door, ..)| door.target_did != room && !door.target_did.is_empty())
                .map(|(door, at, opening)| Door {
                    did: door.target_did.as_str(),
                    at: opening
                        .and_then(|opening| Frame::of(at, opening.size))
                        .map_or(at.translation(), |frame| frame.nearest(walker.at)),
                    opening: opening.is_some(),
                })
        };
        if let Some(held) = &self.held {
            let in_reach = doors().filter(|door| door.did == held.did).any(|door| {
                door.at.distance(walker.at) <= LET_GO_FACTOR * walker.reach(door.opening)
            });
            if !in_reach {
                self.let_go(fetcher.as_deref_mut());
            }
        }
        let wanted = wanted_door(walker, doors());
        // An old answer is no answer, for somebody who still means to go.
        let held = self
            .held
            .as_ref()
            .filter(|held| held.ask.is_some() || !held.is_old(now))
            .map(|held| held.did.clone());
        if self.choice.settle(now, wanted, held.as_deref())
            && let Some(wanted) = wanted
        {
            self.ask(wanted.did.to_owned(), guest, now, fetcher);
        }
    }
}

/// Nothing made ready outlives the session it was made ready in.
fn forget_the_next_region(mut next: ResMut<NextRegion>, mut fetcher: Option<ResMut<GeoFetcher>>) {
    next.let_go(fetcher.as_deref_mut());
    *next = NextRegion::default();
}

pub struct NextRegionPlugin;

impl Plugin for NextRegionPlugin {
    fn build(&self, app: &mut App) {
        // Before `Update`, where the swap runs: what the poll of a journey
        // changes this frame is seen here in the next one, whole.
        app.init_resource::<NextRegion>()
            .add_systems(
                PreUpdate,
                (make_the_next_region_ready, dress_the_next_region)
                    .chain()
                    .run_if(in_state(AppState::InGame)),
            )
            .add_systems(OnExit(AppState::InGame), forget_the_next_region);
    }
}

/// Not in a browser's build, where nobody is told of a region but by its owner.
#[cfg(not(target_arch = "wasm32"))]
impl NextRegion {
    /// The region `did` with `record` for its owner's answer, and no ground
    /// built: what the drawing tool sees through an opening (#2102).
    pub(crate) fn beyond(did: &str, record: RoomRecord) -> Self {
        let mut next = Self::holding(did, record, 0.0);
        if let Some(held) = next.held.as_mut() {
            held.ground_begun = true;
        }
        next
    }

    /// `did` asked for at `asked_at`, with `record` its owner's answer.
    pub(crate) fn holding(did: &str, record: RoomRecord, asked_at: f64) -> Self {
        Self {
            held: Some(Held {
                did: did.to_owned(),
                asked_at,
                ask: None,
                halves: Some(Ok(halves_of(&record))),
                answer: Some(Answer::Saved(Box::new(record))),
                ground: None,
                ground_begun: false,
                layers: None,
                textures: None,
                worn: None,
                shown: false,
            }),
            ..Self::default()
        }
    }
}

#[cfg(test)]
impl NextRegion {
    pub(crate) fn with_this_ground(record: RoomRecord, ground: GroundAhead) -> Self {
        let mut next = Self::holding("did:plc:bob", record, 0.0);
        if let Some(held) = next.held.as_mut() {
            held.ground = Some(ground);
            held.ground_begun = true;
        }
        next
    }

    pub(crate) fn is_without_ground(&self) -> bool {
        self.held.as_ref().is_none_or(|held| held.ground.is_none())
    }

    /// The same with its ground begun.
    pub(crate) fn with_ground(mut self) -> Self {
        let held = self.held.as_mut().expect("a region is held");
        held.begin_ground(None, 0.0, None);
        assert!(held.ground.is_some(), "no ground was begun");
        self
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicU32, Ordering};

    use super::*;
    use crate::guest::GuestRefusal;
    use crate::pds::FetchError;

    const BOB: &str = "did:plc:bob";

    fn walking(at: [f32; 2], velocity: [f32; 2]) -> Walker {
        Walker {
            at: Vec3::new(at[0], 0.0, at[1]),
            velocity: Vec3::new(velocity[0], 0.0, velocity[1]),
        }
    }

    fn wanted(walker: Walker, doors: &[(&'static str, [f32; 2])]) -> Option<&'static str> {
        wanted_door(
            walker,
            doors.iter().map(|&(did, at)| ahead_door(did, at, false)),
        )
        .map(|wanted| wanted.did)
    }

    fn ahead_door(did: &str, at: [f32; 2], opening: bool) -> Door<'_> {
        Door {
            did,
            at: Vec3::new(at[0], 1.5, at[1]),
            opening,
        }
    }

    /// Whoever comes at an opening too fast to make up one's mind about them
    /// is asked about from farther off and at once: it is shut to them till
    /// the answer is there.
    #[test]
    fn an_opening_is_asked_about_in_time_for_who_flies_at_it() {
        let flying = walking([0.0, 0.0], [0.0, -30.0]);
        let ahead = |distance: f32, opening: bool| {
            wanted_door(
                flying,
                [ahead_door("ring", [0.0, -distance], opening)].into_iter(),
            )
            .map(|wanted| wanted.soon)
        };
        assert_eq!(ahead(90.0, false), None);
        assert_eq!(ahead(119.0, true), Some(true));
        assert_eq!(ahead(125.0, true), None);
        assert_eq!(ahead(39.0, false), Some(false), "a portal can wait");
        let walks = walking([0.0, 0.0], [0.0, -1.6]);
        let near = wanted_door(walks, [ahead_door("arch", [0.0, -9.0], true)].into_iter());
        assert_eq!(near.map(|wanted| wanted.soon), Some(false));

        // Whoever stands before one looks into it (#2102); a portal they read.
        let stands = walking([0.0, 0.0], [0.0, 0.0]);
        let before = |opening| {
            wanted_door(
                stands,
                [ahead_door("arch", [0.0, -9.0], opening)].into_iter(),
            )
        };
        assert!(before(true).is_some());
        assert_eq!(before(false), None);

        let soon = Some(Wanted {
            did: "ring",
            soon: true,
        });
        let mut choice = Choice::default();
        assert!(choice.settle(0.0, soon, Some("held")), "at once");
        assert!(!choice.settle(0.5, soon, None), "but not every frame");
        assert!(choice.settle(1.1, soon, None));
    }

    /// The door is the nearest one walked towards, within reach; one passed
    /// by, behind, or too far is none. Standing still counts only at the
    /// door itself, and a faster body sees as many seconds ahead, no more
    /// than so many metres.
    #[test]
    fn the_door_is_the_one_gone_towards() {
        let doors = [("near", [0.0, -8.0]), ("far", [0.0, -11.0])];
        assert_eq!(
            wanted(walking([0.0, 0.0], [0.0, -1.6]), &doors),
            Some("near")
        );
        assert_eq!(
            wanted(walking([0.0, 0.0], [0.0, 1.6]), &doors),
            None,
            "away"
        );
        assert_eq!(
            wanted(walking([0.0, 0.0], [1.6, 0.0]), &doors),
            None,
            "past"
        );
        assert_eq!(
            wanted(walking([0.0, 0.0], [0.0, 0.0]), &doors),
            None,
            "idle"
        );
        assert_eq!(
            wanted(walking([0.0, -3.0], [0.0, 0.0]), &doors),
            Some("near"),
            "reading its sign"
        );
        let distant = [("distant", [0.0, -35.0]), ("beyond", [0.0, -45.0])];
        assert_eq!(wanted(walking([0.0, 0.0], [0.0, -1.6]), &distant), None);
        assert_eq!(
            wanted(walking([0.0, 0.0], [0.0, -10.0]), &distant),
            Some("distant")
        );
        assert_eq!(
            wanted(walking([0.0, 0.0], [0.0, -60.0]), &distant[1..]),
            None
        );
    }

    /// A door has to stay the choice for a moment, a second region for
    /// longer, and two questions are never close together.
    #[test]
    fn nobody_is_asked_about_at_a_glance() {
        let door = |did| Some(Wanted { did, soon: false });
        let mut choice = Choice::default();
        assert!(!choice.settle(0.0, door("a"), None));
        assert!(!choice.settle(0.5, door("a"), None));
        assert!(!choice.settle(0.55, None, None), "looked away");
        assert!(!choice.settle(0.7, door("a"), None), "begins anew");
        assert!(choice.settle(1.4, door("a"), None));
        assert!(!choice.settle(1.5, door("a"), Some("a")), "held already");
        assert!(!choice.settle(1.6, door("b"), Some("a")));
        assert!(
            !choice.settle(4.0, door("b"), Some("a")),
            "too soon after a"
        );
        assert!(choice.settle(6.5, door("b"), Some("a")));
    }

    fn answered(outcome: TravelOutcome) -> Task<TravelOutcome> {
        let task =
            bevy::tasks::IoTaskPool::get_or_init(Default::default).spawn(async move { outcome });
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(60);
        while !task.is_finished() {
            assert!(std::time::Instant::now() < deadline, "no answer");
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
        task
    }

    fn app() -> App {
        bevy::tasks::AsyncComputeTaskPool::get_or_init(Default::default);
        let mut app = App::new();
        app.init_resource::<Time>()
            .init_resource::<Time<Real>>()
            .init_resource::<RoomRefresh>()
            .insert_resource(CurrentRoomDid("did:plc:home".into()))
            .add_systems(PreUpdate, make_the_next_region_ready);
        // Slow, so that no test here waits for a ground.
        let mut metrics = MetricsRegistry::default();
        metrics.observe_gauge(names::RUNTIME_FRAME_TIME_MS, 200.0);
        app.insert_resource(metrics);
        app
    }

    fn door(app: &mut App, did: &str, at: Vec3) {
        app.world_mut().spawn((
            PortalMarker {
                target_did: did.into(),
                target_pos: Vec3::ZERO,
            },
            GlobalTransform::from_translation(at),
        ));
    }

    fn step(app: &mut App, secs: f32) {
        app.world_mut()
            .resource_mut::<Time<Real>>()
            .advance_by(std::time::Duration::from_secs_f32(secs));
        app.update();
    }

    /// THE HALL: seven doors, each to another region, three metres apart
    /// along the wall, and somebody walks past all of them. A few are asked
    /// about, one is held at any time, and once well past none is.
    #[test]
    fn a_hall_walked_past_does_not_ask_for_seven_regions() {
        static ASKED: AtomicU32 = AtomicU32::new(0);
        let mut app = app();
        app.insert_resource(NextRegion {
            ask_with: |did, _| {
                ASKED.fetch_add(1, Ordering::Relaxed);
                answered(Ok(Ok(Some(crate::seeded_defaults::build_room_for_did(
                    &did,
                )))))
            },
            ..NextRegion::default()
        });
        for n in 0..7 {
            door(
                &mut app,
                &format!("did:plc:door{n}"),
                Vec3::new(3.0, 1.0, -3.0 * n as f32),
            );
        }
        let body = app
            .world_mut()
            .spawn((
                LocalPlayer,
                GlobalTransform::IDENTITY,
                LinearVelocity(Vec3::new(0.0, 0.0, -1.6)),
            ))
            .id();
        let mut z = 12.0;
        while z > -45.0 {
            z -= 1.6 * 0.1;
            *app.world_mut().get_mut::<GlobalTransform>(body).unwrap() =
                GlobalTransform::from_xyz(0.0, 1.0, z);
            step(&mut app, 0.1);
        }
        let asked = ASKED.load(Ordering::Relaxed);
        assert!((1..=4).contains(&asked), "asked about {asked} of 7 regions");
        assert!(app.world().resource::<NextRegion>().held.is_none());
    }

    /// A game may hide the way through until its doors are shut (#2101): the
    /// region behind it is asked for all the same, while one waits in it.
    #[test]
    fn a_hidden_opening_is_still_a_door_one_waits_at() {
        for walks in [0.0, -1.5] {
            let mut app = app();
            app.insert_resource(NextRegion {
                ask_with: |did, _| {
                    answered(Ok(Ok(Some(crate::seeded_defaults::build_room_for_did(
                        &did,
                    )))))
                },
                ..NextRegion::default()
            });
            app.world_mut().spawn((
                PortalMarker {
                    target_did: BOB.into(),
                    target_pos: Vec3::ZERO,
                },
                Opening {
                    half: crate::pds::Half::default(),
                    target_did: BOB.into(),
                    target_pos: Vec3::ZERO,
                    size: Vec3::new(5.6, 5.0, 10.4),
                    key: (0, Vec::new()),
                    arrives: true,
                },
                avian3d::prelude::ColliderDisabled,
                GlobalTransform::IDENTITY,
            ));
            app.world_mut().spawn((
                LocalPlayer,
                GlobalTransform::from_xyz(1.0, 0.9, 2.0),
                LinearVelocity(Vec3::new(0.0, 0.0, walks)),
            ));
            for _ in 0..12 {
                step(&mut app, 0.1);
            }
            let next = app.world().resource::<NextRegion>();
            assert!(next.over_there(BOB).is_some(), "at {walks} m/s");
        }
    }

    /// What came is handed to the journey that goes there, and only while it
    /// is fresh; the arrival then looks at the record once more.
    #[test]
    fn a_journey_takes_what_is_ready_while_it_is_fresh() {
        let record = crate::seeded_defaults::build_room_for_did(BOB);
        let ready = |asked_at| NextRegion::holding(BOB, record.clone(), asked_at);

        let entry = ready(10.0).enter(BOB, false, 20.0).expect("it is ready");
        assert!(
            matches!(entry.outcome, EntryOutcome::Here(outcome) if matches!(*outcome, Ok(Ok(Some(_)))))
        );
        assert!(
            ready(10.0).enter("did:plc:eve", false, 20.0).is_none(),
            "another's"
        );
        assert!(
            ready(10.0).enter(BOB, false, 131.0).is_none(),
            "two minutes old"
        );

        let guests = |now| ready(10.0).enter(BOB, true, now).expect("ready").outcome;
        assert!(matches!(guests(20.0), EntryOutcome::Here(_)));
        assert!(
            matches!(guests(30.0), EntryOutcome::AskAgain),
            "a guest went in on a yes of twenty seconds ago"
        );

        let mut next = ready(10.0);
        next.enter(BOB, false, 20.0);
        let mut refresh = RoomRefresh::default();
        next.look_once_more(Some(BOB), "did:plc:home", 20.0, Some(&mut refresh));
        assert!(!refresh.waiting(), "not there yet");
        for _ in 0..4 {
            next.look_once_more(Some(BOB), BOB, 21.0, Some(&mut refresh));
        }
        assert!(refresh.waiting(), "never looked again");

        let mut next = ready(10.0);
        next.enter(BOB, false, 11.0);
        assert!(next.look_again.is_none(), "asked a second ago");
    }

    /// The same through the system: the journey ends somewhere else after
    /// all, and nothing is asked again nor kept.
    #[test]
    fn a_journey_that_comes_to_nothing_leaves_nothing() {
        let mut app = app();
        app.insert_resource(NextRegion::holding(
            BOB,
            crate::seeded_defaults::build_room_for_did(BOB),
            0.0,
        ));
        app.world_mut()
            .resource_mut::<NextRegion>()
            .enter(BOB, false, 10.0);
        app.insert_resource(TravelingTo {
            target_did: BOB.into(),
            target_pos: None,
            target_label: None,
            phase: crate::state::TravelPhase::Fetching,
        });
        step(&mut app, 0.1);
        assert!(app.world().resource::<NextRegion>().held.is_some());
        app.world_mut().remove_resource::<TravelingTo>();
        step(&mut app, 0.1);
        let next = app.world().resource::<NextRegion>();
        assert!(next.held.is_none() && next.journey.is_none());
        step(&mut app, 0.1);
        assert!(app.world().resource::<NextRegion>().look_again.is_none());
        assert!(!app.world().resource::<RoomRefresh>().waiting());
    }

    /// Whoever turns round behind an opening finds it open: what stands in the
    /// region they left is known from having been there, until that region is
    /// asked again.
    #[test]
    fn the_region_one_came_from_is_known() {
        const HOME: &str = "did:plc:home";
        let mut app = app();
        app.insert_resource(NextRegion::holding(
            BOB,
            crate::seeded_defaults::build_room_for_did(BOB),
            0.0,
        ))
        .insert_resource(StoredRoomRecord(
            crate::seeded_defaults::build_room_for_did(HOME),
        ))
        .insert_resource(TravelingTo {
            target_did: BOB.into(),
            target_pos: None,
            target_label: None,
            phase: crate::state::TravelPhase::Fetching,
        });
        step(&mut app, 0.1);
        app.insert_resource(CurrentRoomDid(BOB.into()));
        app.world_mut().remove_resource::<TravelingTo>();
        step(&mut app, 0.1);
        let mut next = app.world_mut().resource_mut::<NextRegion>();
        assert_eq!(next.over_there(HOME), Some(&Ok(Vec::new())));
        let mut again =
            NextRegion::holding(HOME, crate::seeded_defaults::build_room_for_did(HOME), 0.0);
        again.left = next.left.take();
        again.held.as_mut().expect("held").halves = Some(Err(Why::OutOfReach));
        *next = again;
        step(&mut app, 0.1);
        let next = app.world().resource::<NextRegion>();
        assert!(next.left.is_none(), "what it answers now counts");
    }

    /// Nothing of a region that refuses is kept, and it is not asked again
    /// while one stands there; the step through the door asks for itself and
    /// says why. A region without a saved world is made ready as the
    /// generated one.
    #[test]
    fn a_refusal_leaves_nothing_and_no_saved_world_is_the_generated_one() {
        bevy::tasks::AsyncComputeTaskPool::get_or_init(Default::default);
        let asked = |outcome| Held {
            did: BOB.into(),
            asked_at: 0.0,
            ask: Some(answered(outcome)),
            answer: None,
            halves: None,
            ground: None,
            ground_begun: false,
            layers: None,
            textures: None,
            worn: None,
            shown: false,
        };
        // One that was only out of reach is asked again sooner (#2101): an
        // opening that leads there is shut till it answers.
        for (refused, keeps) in [
            (Err(GuestRefusal::OptedOut), 30.0),
            (Ok(Err(FetchError::Decode("no".into()))), 30.0),
            (Ok(Err(FetchError::Network("no".into()))), 5.0),
        ] {
            let mut held = asked(refused);
            held.hear(None);
            assert!(held.answer.is_none() && held.ask.is_none());
            assert!(!held.is_old(keeps), "asked again at once");
            assert!(
                held.enter(false, keeps).is_none(),
                "the journey asks for itself"
            );
        }

        let mut held = asked(Ok(Ok(None)));
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(60);
        while held.record().is_none() {
            assert!(std::time::Instant::now() < deadline, "never made");
            held.hear(None);
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
        let again = held.enter(true, 30.0).expect("ready");
        assert!(
            matches!(again.outcome, EntryOutcome::AskAgain),
            "half a minute old"
        );
        held.answer = Some(Answer::Unsaved {
            making: None,
            made: again.made,
        });
        let made = held.enter(false, 30.0).expect("ready").made.expect("made");
        let mut own = crate::seeded_defaults::build_room_for_did(BOB);
        own.sanitize();
        assert!(!crate::pds::records_differ(&*made, &own));
    }

    /// The ground is given to its own terrain and to no other, once.
    #[test]
    fn the_ground_goes_to_its_own_terrain_alone() {
        bevy::tasks::AsyncComputeTaskPool::get_or_init(Default::default);
        // Bob's own land is a square of Berlin, which has to be fetched.
        let mut record = crate::seeded_defaults::build_room_for_did(BOB);
        record.geo_source = None;
        let source = crate::terrain::terrain_source_key(&record);
        let mut next = NextRegion::holding(BOB, record, 0.0).with_ground();
        assert!(next.take_ground(Some(&"another".to_owned())).is_none());
        assert!(next.take_ground(source.as_ref()).is_some());
        assert!(next.take_ground(source.as_ref()).is_none());
        let held = next.held.as_mut().expect("still held");
        held.begin_ground(None, 1.0, None);
        assert!(held.ground.is_none(), "begun a second time");
    }

    /// A slow machine, and one short of memory, is asked for the record only.
    #[test]
    fn a_weak_machine_makes_no_ground_ahead() {
        assert!(has_room(None));
        let gauge = |name, value| {
            let mut metrics = MetricsRegistry::default();
            metrics.observe_gauge(name, value);
            (has_room(Some(&metrics)), short_of_memory(Some(&metrics)))
        };
        assert_eq!(gauge(names::RUNTIME_FRAME_TIME_MS, 33.0), (true, false));
        // What is ready stays ready through a slow second.
        assert_eq!(gauge(names::RUNTIME_FRAME_TIME_MS, 120.0), (false, false));
        assert_eq!(gauge(names::RUNTIME_MEMORY_WASM_BYTES, 5e8), (true, false));
        assert_eq!(gauge(names::RUNTIME_MEMORY_WASM_BYTES, 2e9), (false, true));
    }
}
