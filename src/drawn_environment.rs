//! The room's environment as it is drawn now (#1677, #1678): its record's,
//! at the hour of its time of day (`crate::time_of_day`) and under its
//! weather (`crate::weather`), in that order - a rainy night is a night that
//! rains; and for a region that is indoors, as much of that as comes through
//! its roof (#2103, `crate::indoors`). What the sun, the sky, the fog, the clouds, the water, the sky
//! light, the ground's weather (`terrain::splat::weather_the_ground`), what
//! falls and the lightning read in place of the record's own. The sun's
//! shadow reach and the ground cover's draw distance read its fog too
//! (#1688), held against it ([`HeldFog`]) so a weather that comes and goes
//! does not retune them at every step: under a weather's fog they spend
//! their work no further than about a fifth and a grid step past what
//! anyone can see.
//!
//! Nor does a weather reach over the clouds it falls from (#2164): an eye that
//! climbs through them comes out in the sun ([`over_the_clouds`]).
//!
//! It is drawn anew when the record changes (the editor's preview lane
//! included, frame by frame through a drag), when a turning day's hour has
//! moved a minute ([`HOUR_STEP`]), when a weather that comes and goes has
//! moved ([`WEATHER_STEP`]), and when the eye has climbed through a part of
//! its clouds.
//!
//! [`HOUR_STEP`]: crate::basis::hours::HOUR_STEP
//! [`WEATHER_STEP`]: crate::config::lighting::weather::WEATHER_STEP

use bevy::prelude::*;

use crate::basis::hours as day_cfg;
use crate::config::lighting::weather as weather_cfg;
use crate::indoors::Inside;
use crate::pds::{Environment, Indoors};
use crate::state::LiveRoomRecord;
use crate::time_of_day::{environment_at, hour_at, hours_apart};
use crate::weather::{WeatherNow, environment_in, weather_now};
use crate::world_builder::compile::EnvironmentPreview;

/// The room's environment as it is drawn now: its record's, at the hour of
/// its time of day and under its weather when it has them.
#[derive(Resource, Clone, Default)]
pub struct DrawnEnvironment {
    /// The environment drawn.
    pub env: Environment,
    /// The hour it was drawn at; `None` for a room with no time of day.
    pub hour: Option<f32>,
    /// Whether the key light is the moon (1) or the sun (0): what the hour
    /// says (`crate::time_of_day::AtHour::moon`), or under a weather with
    /// no time of day, what the sky reads off the room before its weather.
    /// `None` for a room with neither, whose sky reads it off the light and
    /// the sky as drawn (`crate::sky`).
    pub moon: Option<f32>,
    /// The weather it was drawn under; clear for a room with none, and
    /// behind a roof, which it does not come through. What there is of it
    /// where the eye is: over its clouds, nothing falls.
    pub weather: WeatherNow,
    /// The weather over it: [`Self::weather`], but for a roof between, and
    /// wherever the eye is.
    pub outside: WeatherNow,
    /// How far the eye is through the clouds of that weather: 0 under them,
    /// 1 over them, and 0 wherever there is no weather to climb out of.
    pub over: f32,
    /// How it is inside, for a region that is indoors (#2103).
    pub inside: Option<Inside>,
}

impl DrawnEnvironment {
    /// The sky as it is drawn: its colours at the light of the hour (#2089),
    /// the moon and the stars as they stand.
    pub(crate) fn sky(&self) -> crate::sky::SkyUniforms {
        let mut sky = crate::sky::drawn_sky(&self.env);
        // A time of day knows which light is the key (#1677): a low sun is a
        // dim light under a darkening sky, which the sky alone reads as the
        // moon.
        if let Some(moon) = self.moon {
            sky.look.y = moon;
        }
        // A dust storm hides the stars as it thickens (#1735): it has no
        // cloud of its own to dim them, the dust being the sky.
        sky.look.z = self.stars(sky.look.z) * (1.0 - self.weather.dust);
        sky
    }

    /// The weather in the region, wherever the eye is: [`Self::weather`], but
    /// with what an eye over its clouds has left behind. What everybody has
    /// to have alike goes by it, such as the waves one's boat rides.
    pub(crate) fn down_there(&self) -> &WeatherNow {
        if self.inside.is_some() {
            &self.weather
        } else {
            &self.outside
        }
    }

    /// Whether the key light is the moon (1) or the sun (0): as told
    /// ([`Self::moon`]), or as the sky reads it off the light.
    pub(crate) fn moonlit(&self) -> f32 {
        self.moon
            .unwrap_or_else(|| crate::sky::sky_uniforms(&self.env).look.y)
    }

    /// The key light's altitude, degrees; one with no direction stands
    /// overhead.
    pub(crate) fn key_altitude(&self) -> f32 {
        let toward = Vec3::from_array(self.env.sun_position.0).normalize_or_zero();
        if toward == Vec3::ZERO {
            90.0
        } else {
            toward.y.clamp(-1.0, 1.0).asin().to_degrees()
        }
    }

    /// How far the lights that show from dusk to dawn are on (#1782), 0 by
    /// day to 1 in the dark: all on while the key light is the moon - what
    /// the hour says, or what the sky reads off the room (`crate::sky`) -
    /// and coming on through the dusk as the sun sinks
    /// ([`LIGHTS_DEG`](crate::basis::hours::LIGHTS_DEG)).
    /// A key light with no direction stands overhead.
    pub fn lights(&self) -> f32 {
        let moon = self.moonlit();
        let altitude = self.key_altitude();
        let (on, off) = day_cfg::LIGHTS_DEG;
        let t = ((altitude - on) / (off - on)).clamp(0.0, 1.0);
        // With the moon the key light, its altitude is the moon's.
        let dusk = if moon >= 1.0 {
            1.0
        } else {
            1.0 - t * t * (3.0 - 2.0 * t)
        };
        moon.max(dusk).max(self.lights_indoors()).clamp(0.0, 1.0)
    }
}

/// The system that keeps [`DrawnEnvironment`] up: what reads it runs after.
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub struct DrawEnvironmentSet;

/// Register the drawn environment and the system that keeps it - in the
/// game and in the render tool's world, which draw a room alike.
pub(crate) fn register(app: &mut App) {
    app.init_resource::<DrawnEnvironment>()
        .add_systems(Update, draw_environment.in_set(DrawEnvironmentSet));
}

/// Keep the drawn environment in step with the room (see the module docs).
fn draw_environment(
    record: Option<Res<LiveRoomRecord>>,
    preview: Option<Res<EnvironmentPreview>>,
    // The hour a visit that meets nobody starts at (#2075).
    visit: Option<Res<crate::visit_light::VisitLight>>,
    eye: Query<&GlobalTransform, crate::camera::IsWorldCamera>,
    mut drawn: ResMut<DrawnEnvironment>,
) {
    let Some(record) = record else {
        return;
    };
    let env = &record.0.environment;
    // Where no daylight comes in, neither the hour nor the weather is known,
    // and nothing is drawn anew for them.
    let daylight = env
        .indoors
        .map(|indoors| Indoors::daylight_of(indoors.daylight).0);
    let now = (daylight != Some(0.0) && (env.time_of_day.is_some() || env.weather.is_some()))
        .then(unix_now);
    let hour = env.time_of_day.as_ref().zip(now).map(|(time, now)| {
        let own = hour_at(time, now);
        visit.as_deref().map_or(own, |visit| visit.hour(own, now))
    });
    let weather = env
        .weather
        .as_ref()
        .zip(now)
        .map_or_else(WeatherNow::default, |(weather, now)| {
            weather_now(weather, now)
        });
    let edited = record.is_changed() || preview.is_some_and(|p| p.is_changed());
    let turned = match (hour, drawn.hour) {
        (Some(now), Some(then)) => hours_apart(now, then) >= day_cfg::HOUR_STEP,
        (now, then) => now.is_some() != then.is_some(),
    };
    let over = if weather.above_it(1.0) == weather || daylight.is_some() {
        0.0
    } else {
        eye.single().map_or(0.0, |eye| {
            over_the_clouds(eye.translation().y, env, drawn.over)
        })
    };
    if !edited && !turned && over == drawn.over && !weather_moved(&weather, &drawn.outside) {
        return;
    }
    let (at_hour, moon) = match hour {
        Some(hour) => {
            let at = environment_at(env, hour);
            (at.env, Some(at.moon))
        }
        None => (env.clone(), None),
    };
    // A weather does not change which light is the key, but the sky would
    // read it off the weathered light: an overcast sun is dim, and under a
    // storm's dark sky it reads as the moon (`crate::sky`). So the sky is
    // told what it reads off the room before its weather.
    let moon =
        moon.or_else(|| (!weather.is_clear()).then(|| crate::sky::sky_uniforms(&at_hour).look.y));
    let here = weather.above_it(over);
    let mut seen = environment_in(&at_hour, &here);
    if over > 0.0 {
        // The clouds are what one has come through, and stay as they are.
        let clouds = environment_in(&at_hour, &weather);
        seen.cloud_cover = clouds.cloud_cover;
        seen.cloud_density = clouds.cloud_density;
        seen.cloud_speed = clouds.cloud_speed;
    }
    let open = DrawnEnvironment {
        env: seen,
        hour,
        moon,
        weather: here,
        outside: weather,
        over,
        inside: None,
    };
    *drawn = match daylight {
        Some(daylight) => crate::indoors::come_in(open, at_hour.fog_visibility, daylight),
        None => open,
    };
}

/// How far an eye at the height `eye` is through the clouds of `env` while a
/// weather closes them: 0 up to their floor, 1 from where a grown one ends,
/// in steps, as everything is drawn anew for each: it stays at the `held` one
/// until it is well on the way to the next, or the light would flicker for an
/// eye that bobs up and down.
fn over_the_clouds(eye: f32, env: &Environment, held: f32) -> f32 {
    /// About as many as a weather takes that comes or goes.
    const CLIMB_STEPS: f32 = 24.0;
    /// So much of a step past the held one it turns to another.
    const HOLDS: f32 = 0.8;
    let deep = crate::clouds::depth(env.cloud_scale.0, 1.0, env.cloud_height.0);
    let t = ((eye - env.cloud_height.0) / deep).clamp(0.0, 1.0);
    let steps = t * t * (3.0 - 2.0 * t) * CLIMB_STEPS;
    if t > 0.0 && t < 1.0 && (steps - held * CLIMB_STEPS).abs() < HOLDS {
        held
    } else {
        steps.round() / CLIMB_STEPS
    }
}

/// Whether the weather `now` has moved from the one drawn, `then`, enough
/// to draw anew: a step ([`WEATHER_STEP`]), or its last trace coming or
/// going - what falls stops when the rain does, not a step short of it.
///
/// [`WEATHER_STEP`]: crate::config::lighting::weather::WEATHER_STEP
fn weather_moved(now: &WeatherNow, then: &WeatherNow) -> bool {
    now.gap(then) >= weather_cfg::WEATHER_STEP
        || now.is_clear() != then.is_clear()
        || now.falls() != then.falls()
}

/// Seconds since 1970 began, UTC, as this machine's clock tells it.
pub(crate) fn unix_now() -> f64 {
    chrono::Utc::now().timestamp_millis() as f64 / 1_000.0
}

/// The fog's visibility (m) as it is drawn now (#1688): the room's under
/// its hour and its weather, the record's own in an app that does not draw
/// the environment, and the config's while no room is in.
pub(crate) fn fog_now(record: Option<&LiveRoomRecord>, drawn: Option<&DrawnEnvironment>) -> f32 {
    match (record, drawn) {
        (None, _) => crate::basis::fog::VISIBILITY,
        (Some(_), Some(drawn)) => drawn.env.fog_visibility.0,
        (Some(record), None) => record.0.environment.fog_visibility.0,
    }
}

/// A fog a reach or a cut is set for, held against the drawn one (#1688):
/// on a grid of [`HOLD_STEP_M`] rounded up, so never short of what the fog
/// shows; taken at once when the fog lifts past it, so nothing ends in
/// sight; and when the fog closes in, taken only once it is [`HOLD_SHARE`]
/// nearer than the one held, so a weather that comes and goes retunes a
/// reach or a cut a few times a transition rather than at every step.
///
/// [`HOLD_STEP_M`]: crate::config::camera::fog::HOLD_STEP_M
/// [`HOLD_SHARE`]: crate::config::camera::fog::HOLD_SHARE
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct HeldFog(Option<f32>);

impl HeldFog {
    /// The fog to set for, `fog` being the one drawn now. A fog that is not
    /// a finite number passes through, holding nothing.
    pub(crate) fn follow(&mut self, fog: f32) -> f32 {
        use crate::config::camera::fog::{HOLD_SHARE, HOLD_STEP_M};
        if !fog.is_finite() {
            self.0 = None;
            return fog;
        }
        let gridded = (fog.max(HOLD_STEP_M) / HOLD_STEP_M).ceil() * HOLD_STEP_M;
        let held = match self.0 {
            Some(held) if gridded <= held && fog > held * (1.0 - HOLD_SHARE) => held,
            _ => gridded,
        };
        self.0 = Some(held);
        held
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pds::{Fp, Fp3, TimeOfDay, Weather, WeatherKind};

    /// The drawn environment is the record's for a room with neither a time
    /// of day nor a weather, the sky left to read the moon for itself; its
    /// hour's for one with a time of day, the sky told; and its weather's
    /// over that.
    #[test]
    fn the_drawn_environment_follows_the_record() {
        let mut app = App::new();
        let mut record = crate::worlds::build_room_for_did("");
        record.environment.time_of_day = None;
        record.environment.weather = None;
        app.insert_resource(LiveRoomRecord(record.clone()));
        register(&mut app);
        app.update();
        let drawn = app.world().resource::<DrawnEnvironment>();
        assert_eq!((drawn.hour, drawn.moon), (None, None));
        assert!(drawn.weather.is_clear());
        assert_eq!(
            drawn.env.sun_illuminance,
            record.environment.sun_illuminance
        );

        record.environment.time_of_day = Some(TimeOfDay {
            hour: Fp(0.0),
            day_minutes: Fp(0.0),
        });
        app.insert_resource(LiveRoomRecord(record.clone()));
        app.update();
        let drawn = app.world().resource::<DrawnEnvironment>();
        assert_eq!((drawn.hour, drawn.moon), (Some(0.0), Some(1.0)));
        assert!(drawn.env.sun_illuminance.0 <= day_cfg::MOON_LUX.1);
        let moonlit = drawn.env.sun_illuminance.0;

        record.environment.weather = Some(Weather {
            kind: WeatherKind::Rain,
            intensity: Fp(1.0),
            spell_minutes: Fp(0.0),
            ..Weather::default()
        });
        app.insert_resource(LiveRoomRecord(record));
        app.update();
        let drawn = app.world().resource::<DrawnEnvironment>();
        assert_eq!(drawn.weather.rain, 1.0);
        assert_eq!(drawn.moon, Some(1.0), "a rainy night is a night");
        assert!(
            drawn.env.sun_illuminance.0 < moonlit,
            "the moon behind cloud"
        );
        assert_eq!(drawn.env.cloud_cover.0, 1.0);
    }

    /// Whoever climbs through the clouds of a storm comes out in the sun, over
    /// the clouds as the storm has closed them, and back down in the storm
    /// (#2164).
    #[test]
    fn over_its_clouds_a_storm_is_left_behind() {
        let mut app = App::new();
        let mut record = crate::worlds::build_room_for_did("");
        record.environment.time_of_day = None;
        record.environment.weather = Some(Weather {
            kind: WeatherKind::Storm,
            intensity: Fp(1.0),
            spell_minutes: Fp(0.0),
            ..Weather::default()
        });
        let floor = record.environment.cloud_height.0;
        app.insert_resource(LiveRoomRecord(record.clone()));
        register(&mut app);
        let eye = app
            .world_mut()
            .spawn((Camera3d::default(), crate::camera::WorldCamera))
            .id();
        let mut from = |height: f32| {
            app.world_mut()
                .entity_mut(eye)
                .insert(GlobalTransform::from_xyz(0.0, height, 0.0));
            app.update();
            app.world().resource::<DrawnEnvironment>().clone()
        };
        let under = from(2.0);
        assert_eq!((under.over, under.weather.storm), (0.0, 1.0));
        let among = from(floor + 40.0);
        assert!(among.over > 0.0 && among.over < 1.0, "{}", among.over);
        let over = from(floor + 1_000.0);
        assert_eq!(
            (over.over, over.weather.storm, over.weather.rain),
            (1.0, 0.0, 0.0)
        );
        assert_eq!(over.outside, under.outside, "it still storms down there");
        assert_eq!(over.down_there().gusts(), 1.0, "for the waves as well");
        assert_eq!(over.env.cloud_cover, under.env.cloud_cover);
        assert_eq!(over.env.sun_illuminance, record.environment.sun_illuminance);
        assert_eq!(from(2.0).weather, under.weather);

        // An eye that bobs by a hand's breadth never has the light flicker.
        let mut turns = 0;
        for height in (0..120).map(|i| floor + i as f32) {
            let seen = [0.0, 0.1, 0.0, 0.1].map(|bob| from(height + bob).over);
            turns += usize::from(seen[1] != seen[2] || seen[2] != seen[3]);
        }
        assert_eq!(turns, 0);

        // Nothing is left behind where there is nothing.
        record.environment.weather = None;
        app.insert_resource(LiveRoomRecord(record));
        app.update();
        assert_eq!(app.world().resource::<DrawnEnvironment>().over, 0.0);
    }

    /// A weather does not change which light is the key: with no time of
    /// day, the sky is told what it reads off the room before its weather,
    /// where a storm's dim light under a dark sky would read as the moon.
    #[test]
    fn a_weather_keeps_the_key_light_what_it_was() {
        let mut app = App::new();
        let mut record = crate::worlds::build_room_for_did("");
        record.environment.time_of_day = None;
        record.environment.weather = Some(Weather {
            kind: WeatherKind::Storm,
            intensity: Fp(1.0),
            spell_minutes: Fp(0.0),
            ..Weather::default()
        });
        // A dim room under a dark sky: the storm takes it under the sky's
        // moon thresholds.
        record.environment.sky_color = crate::pds::Fp3([0.30, 0.34, 0.40]);
        record.environment.sun_illuminance = Fp(8_000.0);
        app.insert_resource(LiveRoomRecord(record.clone()));
        register(&mut app);
        app.update();
        let drawn = app.world().resource::<DrawnEnvironment>();
        let own = crate::sky::sky_uniforms(&record.environment).look.y;
        assert_eq!(drawn.moon, Some(own));
        assert!(own < 0.1, "a day room: {own}");
        let weathered = crate::sky::sky_uniforms(&drawn.env).look.y;
        assert!(
            weathered > 0.5,
            "told nothing, the sky reads a moon: {weathered}"
        );
    }

    /// A room whose light stands still is drawn once (#1679): with no time
    /// of day and no weather, or with a standing hour and a standing
    /// weather, the drawn environment does not change frame to frame - and
    /// so nothing that follows it (the sky, the sky light, the ground's
    /// weather, the rain, the materials the environment writes) is written
    /// again.
    #[test]
    fn a_room_whose_light_stands_still_is_drawn_once() {
        let standing = {
            let mut record = crate::worlds::build_room_for_did("");
            record.environment.time_of_day = Some(TimeOfDay {
                hour: Fp(18.0),
                day_minutes: Fp(0.0),
            });
            record.environment.weather = Some(Weather {
                kind: WeatherKind::Rain,
                intensity: Fp(0.5),
                spell_minutes: Fp(0.0),
                ..Weather::default()
            });
            record
        };
        let mut calm = crate::worlds::build_room_for_did("");
        calm.environment.time_of_day = None;
        calm.environment.weather = None;
        let tick = |app: &App| {
            app.world()
                .resource_ref::<DrawnEnvironment>()
                .last_changed()
        };
        for record in [calm, standing] {
            let mut app = App::new();
            app.insert_resource(LiveRoomRecord(record));
            register(&mut app);
            let made = tick(&app);
            app.update();
            let drawn = tick(&app);
            // The first frame draws the room: this is not watching a system
            // that never runs.
            assert_ne!(drawn, made);
            for _ in 0..5 {
                app.update();
            }
            assert_eq!(tick(&app), drawn);
        }
    }

    /// The weather is drawn anew at each step of it, and when its last trace
    /// of rain goes, however small: what falls stops with the rain.
    #[test]
    fn the_weather_redraws_when_the_rain_stops() {
        let then = WeatherNow {
            overcast: 0.5,
            rain: 0.008,
            ..WeatherNow::default()
        };
        let now = WeatherNow { rain: 0.0, ..then };
        assert!(weather_moved(&now, &then));
        let drizzle = WeatherNow {
            rain: 0.009,
            ..then
        };
        assert!(!weather_moved(&drizzle, &then), "under a step");
        let more = WeatherNow { rain: 0.02, ..then };
        assert!(weather_moved(&more, &then));
    }

    /// A held fog is never short of the drawn one, takes a lifting fog at
    /// once, and holds a thickening one until it is a fifth nearer (#1688):
    /// a weather's fog closing from 350 m to 60 m and lifting again retunes
    /// a reach or a cut a handful of times, not at every step.
    #[test]
    fn a_held_fog_is_never_short_of_the_drawn_one_and_holds_a_thickening_one() {
        let mut held = HeldFog::default();
        assert_eq!(held.follow(350.0), 350.0);
        assert_eq!(held.follow(300.0), 350.0, "a sixth nearer: held");
        assert_eq!(
            held.follow(270.0),
            275.0,
            "past a fifth: taken, on the grid"
        );
        assert_eq!(held.follow(281.0), 300.0, "lifting past it: taken at once");
        assert_eq!(held.follow(9.0), 25.0, "never under one grid step");
        assert!(held.follow(f32::NAN).is_nan(), "a fault passes through");
        assert_eq!(held.follow(60.0), 75.0, "and holds nothing after it");

        let mut held = HeldFog::default();
        let mut retunes = 0;
        let mut last = held.follow(350.0);
        let mut step = |fog: f32, retunes: &mut i32, last: &mut f32| {
            let now = held.follow(fog);
            assert!(now >= fog, "{now} short of {fog}");
            if now != *last {
                *retunes += 1;
                *last = now;
            }
        };
        for i in 0..=290 {
            step(350.0 - i as f32, &mut retunes, &mut last);
        }
        for i in 0..=290 {
            step(60.0 + i as f32, &mut retunes, &mut last);
        }
        assert!(retunes <= 20, "{retunes} retunes for 580 steps of fog");
    }

    /// The fog a reach or a cut reads is the drawn one, a weather's in it,
    /// where the environment is drawn; the record's where it is not; and
    /// the config's with no room in.
    #[test]
    fn the_fog_now_is_the_drawn_one() {
        let mut record = crate::worlds::build_room_for_did("");
        record.environment.fog_visibility = Fp(350.0);
        let record = LiveRoomRecord(record);
        let mut drawn = DrawnEnvironment::default();
        drawn.env.fog_visibility = Fp(60.0);
        assert_eq!(fog_now(Some(&record), Some(&drawn)), 60.0);
        assert_eq!(fog_now(Some(&record), None), 350.0);
        assert_eq!(fog_now(None, Some(&drawn)), crate::basis::fog::VISIBILITY);
    }

    /// A world through its day (#1782): the lights that show from dusk to
    /// dawn are out at noon and come on as the sun sinks - only ever further,
    /// through the dusk rather than at once - and are all on under the moon.
    #[test]
    fn the_lights_come_on_as_the_sun_sinks() {
        let mut env = crate::worlds::build_room_for_did("").environment;
        env.time_of_day = None;
        env.weather = None;
        let drawn_at = |hour: f32| {
            let at = crate::time_of_day::environment_at(&env, hour);
            DrawnEnvironment {
                env: at.env,
                hour: Some(hour),
                moon: Some(at.moon),
                ..Default::default()
            }
        };
        assert_eq!(drawn_at(12.0).lights(), 0.0, "noon");
        assert_eq!(drawn_at(0.0).lights(), 1.0, "midnight");
        let mut last = 0.0;
        let mut partly = false;
        for k in 0..=120 {
            let hour = 12.0 + k as f32 * 0.1;
            let lights = drawn_at(hour).lights();
            assert!(lights >= last, "{hour}: {lights} after {last}");
            partly |= lights > 0.1 && lights < 0.9;
            last = lights;
        }
        assert!(partly, "the lights come on through the dusk");
        assert_eq!(last, 1.0, "midnight again");
    }

    /// A world with no time of day keeps its lights as its sky reads its key
    /// light: out in a day room, on in a night room - a dim light under a
    /// dark sky, which the sky draws as the moon - and a key light with no
    /// direction stands overhead.
    #[test]
    fn a_world_with_no_hour_lights_up_as_its_sky_reads_the_moon() {
        let room = |sky: [f32; 3], lux: f32| {
            let mut env = crate::worlds::build_room_for_did("").environment;
            env.sky_color = Fp3(sky);
            env.sun_illuminance = Fp(lux);
            DrawnEnvironment {
                env,
                ..Default::default()
            }
        };
        // The sky's own readings (`sky::tests`): seed 3's farmland by day,
        // seed 31's cyberpunk night.
        assert_eq!(room([0.61, 0.71, 0.79], 13_495.0).lights(), 0.0);
        assert_eq!(room([0.20, 0.17, 0.23], 958.0).lights(), 1.0);
        let mut sunless = room([0.61, 0.71, 0.79], 13_495.0);
        sunless.env.sun_position = Fp3([0.0, 0.0, 0.0]);
        assert_eq!(sunless.lights(), 0.0);
    }
}
