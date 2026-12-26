//! The hour a visit starts at (#2075): a first look at a world is a look in
//! good light.
//!
//! A turning day's hour is read off the clock ([`crate::time_of_day::hour_at`]), so the
//! hour a visitor lands at is luck, and about half of all arrivals fell into
//! the dark. Everybody who can meet others keeps that common hour: the
//! promise of [`crate::time_of_day`] is about people who stand in the same world
//! together. Two kinds of visit meet nobody, and start in good light:
//!
//! * **A guest's.** A guest is alone in their copy of the world. In a world
//!   whose day turns, the day starts at mid-morning ([`GOOD_HOUR`]) when they
//!   arrive and runs on from there at the world's own pace.
//! * **A visit to a land nobody has saved yet** - its owner's first look at
//!   it, or a guest's. Its hour stands, and was drawn by its seed and not
//!   chosen by a person: where that hour is dark, the visit starts at
//!   mid-morning and the day runs on ([`RUN_ON_DAY_MINUTES`]) until it
//!   reaches the land's own hour, and stands there.
//!
//! An hour somebody set is never touched: a saved world that stands at night
//! is night for everybody. And the moment another person comes in, the light
//! goes over to the common hour ([`REJOIN_SECS`]) and stays with it.
//!
//! Nothing here is written to a record. [`VisitLight`] lies between the
//! room's hour and the drawing of it (`crate::drawn_environment`), and ends
//! when the owner sets the hour in the World Editor.
//!
//! The world behind the sign-in card is lit as a guest's visit to it (#2076),
//! and its morning waits there for the visitor: the visit takes the light over
//! as it is, and only then does the day run on.

use bevy::prelude::*;
use bevy_symbios_multiuser::auth::AtprotoSession;

use crate::attract::ahead::BuiltAhead;
use crate::diagnostics::event::FetchStatus;
use crate::drawn_environment::{DrawEnvironmentSet, unix_now};
use crate::guest::GuestVisit;
use crate::loading::fetch::RecordFetchOutcomes;
use crate::pds::{Environment, TimeOfDay};
use crate::state::{CurrentRoomDid, LiveRoomRecord, RemotePeer};

/// The hour a visit starts at where the world's own would be luck, or dark:
/// mid-morning, the sun well up and still to one side, so that things have a
/// lit face and a shaded one.
pub const GOOD_HOUR: f32 = 10.5;

/// The lowest a standing hour's sun may stand for its light to be good
/// (degrees): under the golden hour's lowest, 7
/// (`seeded_defaults::room::hour`), so every golden hour is a good one.
const GOOD_SUN_DEG: f32 = 4.0;

/// How long a day takes while the light of an unsaved land runs on to the
/// land's own hour (real minutes): dusk comes after about twenty of them,
/// inside a first session and after everything has been seen by day.
const RUN_ON_DAY_MINUTES: f64 = 60.0;

/// How far the light behind the sign-in card may run on from [`GOOD_HOUR`]
/// before it is set back (hours): too little to be seen.
const CARD_DRIFT: f32 = 0.05;

/// How long the light takes to go over to the common hour when somebody
/// else comes in (s).
const REJOIN_SECS: f64 = 10.0;

/// What a visit's light does to the room's own hour.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Course {
    /// So many hours ahead of the common hour, all the visit long.
    Ahead(f32),
    /// From [`GOOD_HOUR`] at this second (since 1970) on to the room's own
    /// hour, and then standing there.
    RunOn(f64),
    /// Back to the common hour, from so many hours off it at this second.
    Rejoin(f32, f64),
}

/// The light of this visit, while it is not the common hour's.
#[derive(Resource, Clone, Debug, Default, PartialEq)]
pub struct VisitLight {
    /// The world the light was chosen for, and the time of day its record
    /// had then: another world chooses again, and an hour the owner sets
    /// ends it.
    chosen: Option<(String, Option<TimeOfDay>)>,
    course: Option<Course>,
}

impl VisitLight {
    /// The light a visit to another region, with the air `env`, would start in
    /// now: that region is seen through an opening (#2102) as whoever goes
    /// through finds it.
    pub(crate) fn on_arrival(env: &Environment, guest: bool) -> Self {
        Self {
            chosen: None,
            course: course_for(env, guest, false, unix_now()),
        }
    }

    /// The hour the room is drawn at, whose own hour is `own` at `now`
    /// (seconds since 1970).
    pub fn hour(&self, own: f32, now: f64) -> f32 {
        match self.course {
            None => own,
            Some(Course::Ahead(hours)) => (own + hours).rem_euclid(24.0),
            Some(Course::RunOn(since)) => {
                let run = ((now - since).max(0.0) / (RUN_ON_DAY_MINUTES * 60.0) * 24.0) as f32;
                let way = (own - GOOD_HOUR).rem_euclid(24.0);
                (GOOD_HOUR + run.min(way)).rem_euclid(24.0)
            }
            Some(Course::Rejoin(off, since)) => {
                let t = ((now - since) / REJOIN_SECS).clamp(0.0, 1.0) as f32;
                let left = 1.0 - t * t * (3.0 - 2.0 * t);
                (own + off * left).rem_euclid(24.0)
            }
        }
    }

    /// Whether the light on screen is another than the room's own hour, for
    /// the World Editor to say so beside the hour it sets.
    pub fn is_its_own(&self) -> bool {
        self.course.is_some()
    }
}

/// The light a visit starts in: `unsaved` for a land nobody has saved, whose
/// hour no person chose. `None` keeps the common hour.
fn course_for(env: &Environment, guest: bool, unsaved: bool, now: f64) -> Option<Course> {
    let time = env.time_of_day.as_ref()?;
    if time.day_minutes.0 > 0.0 {
        return guest.then(|| {
            Course::Ahead((GOOD_HOUR - crate::time_of_day::hour_at(time, now)).rem_euclid(24.0))
        });
    }
    let sun = crate::time_of_day::sun_toward(crate::time_of_day::noon_toward(env), time.hour.0);
    let dark = sun.y.clamp(-1.0, 1.0).asin().to_degrees() < GOOD_SUN_DEG;
    (unsaved && dark).then_some(Course::RunOn(now))
}

/// The signed way from hour `from` to hour `to`, the shorter way round.
fn way_between(from: f32, to: f32) -> f32 {
    (to - from + 12.0).rem_euclid(24.0) - 12.0
}

/// Choose the light of each visit as its world comes in, and give it up when
/// somebody else is there or the owner sets the hour (see the module docs).
#[allow(clippy::too_many_arguments)]
fn follow_the_visit(
    room: Option<Res<CurrentRoomDid>>,
    record: Option<Res<LiveRoomRecord>>,
    guest: Option<Res<GuestVisit>>,
    session: Option<Res<AtprotoSession>>,
    outcomes: Option<Res<RecordFetchOutcomes>>,
    // The first world of a session is the one the loading page fetched: what
    // the fetch found is known for that one alone.
    traveled: Option<Res<crate::state::TravelingTo>>,
    ahead: Option<Res<BuiltAhead>>,
    peers: Query<(), With<RemotePeer>>,
    mut light: ResMut<VisitLight>,
) {
    // The world the sign-in card leads to is lit as its visitor will see it.
    let ahead = ahead.filter(|_| session.is_none());
    let at_the_card = ahead.is_some() && guest.is_none();
    // Nobody is in a world: the backdrop behind the front door is none.
    if guest.is_none() && session.is_none() && ahead.is_none() {
        if light.chosen.is_some() {
            *light = VisitLight::default();
        }
        return;
    }
    let (Some(room), Some(record)) = (room, record) else {
        return;
    };
    let env = &record.0.environment;
    let now = unix_now();
    let same_world = light.chosen.as_ref().is_some_and(|(did, _)| *did == room.0);
    if !same_world {
        // The world's name goes over a moment before its record does on a
        // journey: the light is chosen on the record that goes with it.
        if !record.is_changed() {
            return;
        }
        let found = match &ahead {
            Some(ahead) => Some(ahead.status),
            None => outcomes.and_then(|outcomes| outcomes.room),
        };
        let unsaved = traveled.is_none()
            && matches!(
                found,
                Some(FetchStatus::NotFound | FetchStatus::NotBuiltYet)
            );
        let guest = guest.is_some() || ahead.is_some();
        *light = VisitLight {
            chosen: Some((room.0.clone(), env.time_of_day)),
            course: course_for(env, guest, unsaved, now),
        };
        return;
    }
    let Some(course) = light.course else {
        return;
    };
    let set_since = light
        .chosen
        .as_ref()
        .is_some_and(|(_, then)| *then != env.time_of_day);
    let Some(time) = env.time_of_day.filter(|_| !set_since) else {
        light.course = None;
        return;
    };
    let own = crate::time_of_day::hour_at(&time, now);
    if at_the_card && crate::time_of_day::hours_apart(light.hour(own, now), GOOD_HOUR) > CARD_DRIFT
    {
        light.course = match course {
            Course::Ahead(_) => Some(Course::Ahead((GOOD_HOUR - own).rem_euclid(24.0))),
            Course::RunOn(_) => Some(Course::RunOn(now)),
            Course::Rejoin(..) => light.course,
        };
        return;
    }
    match course {
        Course::Rejoin(_, since) if now - since >= REJOIN_SECS => light.course = None,
        Course::RunOn(_) if crate::time_of_day::hours_apart(light.hour(own, now), own) < 1.0e-3 => {
            light.course = None;
        }
        Course::Rejoin(..) => {}
        _ if !peers.is_empty() => {
            let off = way_between(own, light.hour(own, now));
            light.course = Some(Course::Rejoin(off, now));
        }
        _ => {}
    }
}

/// Register the visit's light, before the room is drawn at its hour.
pub(crate) fn register(app: &mut App) {
    app.init_resource::<VisitLight>()
        .add_systems(Update, follow_the_visit.before(DrawEnvironmentSet));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pds::{Fp, RoomRecord};

    const NOW: f64 = 1_797_000_123.0;

    /// What is seen through an opening (#2102) is lit as whoever goes through
    /// finds it: by day for a guest where the day turns, else at its own hour.
    #[test]
    fn a_region_ahead_is_lit_as_on_arrival() {
        let hour =
            |env: &Environment, guest| VisitLight::on_arrival(env, guest).hour(23.0, unix_now());
        let turning = VisitLight::on_arrival(&env(23.0, 60.0), true);
        let Some(Course::Ahead(_)) = turning.course else {
            panic!("a guest arrives by day");
        };
        assert_eq!(hour(&env(23.0, 60.0), false), 23.0);
        assert_eq!(hour(&env(23.0, 0.0), true), 23.0, "somebody set it");
    }

    fn env(hour: f32, day_minutes: f32) -> Environment {
        let mut env = crate::seeded_defaults::build_room_for_did("").environment;
        env.time_of_day = Some(TimeOfDay {
            hour: Fp(hour),
            day_minutes: Fp(day_minutes),
        });
        env
    }

    fn light(course: Option<Course>) -> VisitLight {
        VisitLight {
            chosen: None,
            course,
        }
    }

    /// A guest's day in a turning world starts at mid-morning whatever the
    /// clock says, and runs on at the world's own pace.
    #[test]
    fn a_guests_day_starts_at_mid_morning_and_runs_on() {
        for start in [NOW, NOW + 1_800.0, NOW + 5_000.0] {
            let env = env(3.0, 120.0);
            let time = env.time_of_day.unwrap();
            let light = light(course_for(&env, true, false, start));
            let at = |now: f64| light.hour(crate::time_of_day::hour_at(&time, now), now);
            assert!((at(start) - GOOD_HOUR).abs() < 1.0e-2, "{}", at(start));
            // Half an hour of a day of two is six hours on.
            let later = at(start + 1_800.0);
            assert!((later - (GOOD_HOUR + 6.0)).abs() < 1.0e-2, "{later}");
        }
    }

    /// Whoever can meet others sees the common hour in a turning world.
    #[test]
    fn an_account_keeps_the_common_hour() {
        assert_eq!(course_for(&env(3.0, 120.0), false, false, NOW), None);
        assert_eq!(course_for(&env(3.0, 120.0), false, true, NOW), None);
    }

    /// A world that stands at night because somebody saved it so is night
    /// for a guest too; a room with no time of day has no hour to move.
    #[test]
    fn a_night_somebody_set_stays_night() {
        assert_eq!(course_for(&env(22.0, 0.0), true, false, NOW), None);
        assert_eq!(course_for(&env(22.0, 0.0), false, false, NOW), None);
        let mut none = env(22.0, 0.0);
        none.time_of_day = None;
        assert_eq!(course_for(&none, true, true, NOW), None);
    }

    /// An unsaved land that would stand in the dark starts at mid-morning,
    /// runs on through the day to its own hour, and stands there; one whose
    /// own hour is lit keeps it.
    #[test]
    fn an_unsaved_dark_land_runs_on_to_its_own_hour() {
        for guest in [true, false] {
            assert_eq!(course_for(&env(15.0, 0.0), guest, true, NOW), None);
            let light = light(course_for(&env(22.0, 0.0), guest, true, NOW));
            assert_eq!(light.hour(22.0, NOW), GOOD_HOUR);
            let mut last = GOOD_HOUR;
            for minute in 1..=28 {
                let hour = light.hour(22.0, NOW + f64::from(minute) * 60.0);
                assert!(hour > last && hour < 22.0, "{minute}: {hour} after {last}");
                last = hour;
            }
            assert_eq!(light.hour(22.0, NOW + 3_600.0), 22.0);
            // Past midnight and on to the small hours, never backwards.
            assert_eq!(light.hour(3.0, NOW + 3_600.0), 3.0);
        }
    }

    /// The way back to the common hour is the shorter way round and ends on
    /// it.
    #[test]
    fn rejoining_goes_the_shorter_way_and_ends_on_the_common_hour() {
        assert!((way_between(23.0, 1.0) - 2.0).abs() < 1.0e-4);
        assert!((way_between(1.0, 23.0) + 2.0).abs() < 1.0e-4);
        let light = light(Some(Course::Rejoin(-2.0, NOW)));
        assert_eq!(light.hour(1.0, NOW), 23.0);
        assert_eq!(light.hour(1.0, NOW + REJOIN_SECS), 1.0);
    }

    fn visit_app(guest: bool, record: RoomRecord, found: FetchStatus) -> App {
        let mut app = App::new();
        app.insert_resource(CurrentRoomDid("did:plc:host".into()))
            .insert_resource(LiveRoomRecord(record))
            .insert_resource(RecordFetchOutcomes {
                room: Some(found),
                ..default()
            });
        if guest {
            app.insert_resource(GuestVisit::new(crate::guest::guest_did(7)));
        } else {
            app.insert_resource(
                crate::oauth::stand_in::stand_in_session("did:plc:host", "me")
                    .expect("a stand-in session builds offline"),
            );
        }
        register(&mut app);
        crate::drawn_environment::register(&mut app);
        app.update();
        app
    }

    fn company() -> RemotePeer {
        RemotePeer {
            peer_id: serde_json::from_value(serde_json::Value::String(
                "00000000-0000-0000-0000-000000000001".into(),
            ))
            .expect("a peer's identifier reads from its text"),
            did: None,
            handle: None,
            muted: false,
            avatar: None,
            build: None,
            connected_at: 0.0,
        }
    }

    fn drawn_hour(app: &App) -> f32 {
        app.world()
            .resource::<crate::drawn_environment::DrawnEnvironment>()
            .hour
            .expect("a room with a time of day")
    }

    /// The world behind the sign-in card is in a guest's light before there
    /// is a guest (#2076), and the visit takes that light over; with neither
    /// it is the common hour again.
    #[test]
    fn the_light_behind_the_card_is_the_visits() {
        const DARK: Option<f32> = Some(23.0);
        for (hour, day_minutes) in [(23.0, 0.0), (3.0, 120.0)] {
            let mut app = App::new();
            app.insert_resource(CurrentRoomDid("did:plc:host".into()))
                .insert_resource(LiveRoomRecord(RoomRecord {
                    environment: env(hour, day_minutes),
                    ..crate::seeded_defaults::build_room_for_did("")
                }))
                .insert_resource(BuiltAhead::unsaved("did:plc:host"));
            register(&mut app);
            crate::drawn_environment::register(&mut app);
            app.update();
            assert!((drawn_hour(&app) - GOOD_HOUR).abs() < 0.06, "at the card");
            app.insert_resource(GuestVisit::new(crate::guest::guest_did(7)));
            app.update();
            app.world_mut().remove_resource::<BuiltAhead>();
            app.update();
            assert!((drawn_hour(&app) - GOOD_HOUR).abs() < 0.06, "in the visit");
            app.world_mut().remove_resource::<GuestVisit>();
            app.update();
            app.update();
            if day_minutes == 0.0 {
                assert_eq!(Some(drawn_hour(&app)), DARK);
            }
        }
    }

    /// Through the real systems: the room is drawn at mid-morning on its
    /// first frame, another person coming in starts the way back, and an hour
    /// the owner sets ends it at once.
    #[test]
    fn the_first_frame_is_lit_and_company_or_an_edit_ends_it() {
        let record = RoomRecord {
            environment: env(23.0, 0.0),
            ..crate::seeded_defaults::build_room_for_did("")
        };
        let mut app = visit_app(false, record.clone(), FetchStatus::NotFound);
        assert!((drawn_hour(&app) - GOOD_HOUR).abs() < 0.05);
        app.world_mut().spawn(company());
        app.update();
        assert!(matches!(
            app.world().resource::<VisitLight>().course,
            Some(Course::Rejoin(..))
        ));

        let mut app = visit_app(false, record.clone(), FetchStatus::NotFound);
        app.world_mut()
            .resource_mut::<LiveRoomRecord>()
            .0
            .environment
            .time_of_day = Some(TimeOfDay {
            hour: Fp(20.0),
            day_minutes: Fp(0.0),
        });
        app.update();
        assert!(!app.world().resource::<VisitLight>().is_its_own());
        assert_eq!(drawn_hour(&app), 20.0);

        // Saved so by its owner: night, for a guest as for the owner.
        for guest in [true, false] {
            let app = visit_app(guest, record.clone(), FetchStatus::Ok);
            assert_eq!(drawn_hour(&app), 23.0);
        }
    }
}
