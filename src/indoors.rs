//! A region that is indoors (#2103): one switch and one slider of its record
//! ([`crate::pds::Indoors`]), whatever its owner built it from.
//!
//! The game lights every world by a whole sky, and no wall takes any of it
//! away: only the sun is shadowed. So under a roof the shade was an even
//! grey-blue, a windowless hall at noon as bright as a meadow in the shade,
//! and clouds drew over the floor. This does not find out where the roof is.
//! Its owner says that there is one, and how much daylight comes in, from
//! none (a cellar, a cave, a mall) to plenty (a hall of glass), and
//! [`come_in`] turns the environment as it is drawn outside - at its hour,
//! under its weather - into the one inside. What reads the drawn environment
//! (`crate::drawn_environment`) then follows without knowing of it.
//!
//! Two things go two ways as daylight goes ([`Inside`]):
//!
//! * **What one sees through an opening** - the sky, the sun and its beam,
//!   the clouds, the far land - is whole from [`SEEN_FROM`] on. A window
//!   shows a bright sky however small it is, and a beam on the floor is as
//!   bright as the meadow outside: that contrast is what an inside looks
//!   like. Under it all of it goes out together, and at none a gap in the
//!   wall shows the dark. Then the sun, the clouds and the far land are not
//!   drawn at all, nor the sun's shadows.
//! * **The light that fills the room** is a little that is always there
//!   ([`DARK`]), so that nobody is lost, and a share of what the land outside
//!   gets, straight by the slider. A noon is brighter in there than a storm,
//!   and a storm than a night. It falls evenly, for walls give it back, but
//!   a little less on a wall than on the floor and never alike on two walls
//!   that meet: light alike on all of them would leave no corner to see.
//!
//! And the rest:
//!
//! * **The air** is clearer than outside, or the far wall of a hall stood in
//!   the land's haze; the slider of the fog still thickens it.
//! * **Weather** stays outside. Nothing falls or settles, no gust blows, and
//!   its fog does not come in. What is left of it is what its clouds do to
//!   the daylight, its lightning by as much, and its sound, muffled.
//! * **The wind** is a draught, for plants, flags, smoke and sails. The
//!   clouds behind the glass drift on.
//! * **Clouds** throw no shade on the floor.
//! * **A gloss and a pool** mirror the room, and of the sky only a part.
//! * **The hour** shows by as much as daylight comes in, and lights that
//!   come on at dusk are on in a room with little.
//! * **The exposure** stays: the camera has one, and lamps were made for it.
//!   A room without daylight is a night, and lamps carry it as they do one.
//!
//! [`SEEN_FROM`]: cfg::SEEN_FROM
//! [`DARK`]: cfg::DARK

use bevy::prelude::*;

use crate::config::lighting::indoors as cfg;
use crate::drawn_environment::{DrawEnvironmentSet, DrawnEnvironment};
use crate::pds::{Environment, Fp, Fp3, Fp4};
use crate::sky::SkyUniforms;
use crate::weather::{WeatherNow, filtered, smoothstep};

/// The inside of a region that is indoors, as it is drawn now.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Inside {
    /// How much daylight comes in, 0 to 1.
    pub daylight: f32,
    /// The light that fills the room, linear RGB; its luminance is a level
    /// as `ambient_brightness` counts it.
    pub(crate) light: Vec3,
    /// The stars outside, as they are seen from in here.
    stars: f32,
    /// How fast the clouds drift (m/s): the wind outside.
    drift: f32,
}

impl Inside {
    /// How much of what lies outside is seen through an opening, 0 to 1.
    fn seen(daylight: f32) -> f32 {
        smoothstep(0.0, cfg::SEEN_FROM, daylight)
    }

    /// How loud what sounds outside is in here, 0 to 1.
    pub(crate) fn heard(&self) -> f32 {
        cfg::HEARD * self.daylight
    }

    /// Whether anything at all of the outside is seen.
    fn open(&self) -> bool {
        self.daylight > 0.0
    }

    /// What a white wall of the room sends back, linear RGB as drawn.
    fn walls(&self) -> Vec3 {
        self.light * crate::sky_light::sky_on_ground(1.0)
    }

    /// The light on a matte face turned toward `normal`, where the sky alone
    /// would give it `sky` of what it gives level ground.
    pub(crate) fn on_a_face(&self, normal: Vec3, sky: f32) -> Vec3 {
        let room = 1.0 - cfg::DOWNWARD * (1.0 - normal.y)
            + cfg::CORNER * (normal.x * normal.x - normal.z * normal.z);
        self.walls() * (room + (sky - room) * cfg::SKY_SHAPE * self.daylight)
    }

    /// What a pool mirrors of the room: its ceiling, which gets the least
    /// light in it. Any more and a lake in a cave shines paler than its shore.
    fn ceiling(&self) -> Vec3 {
        self.walls() * (1.0 - 2.0 * cfg::DOWNWARD) * cfg::MIRRORED
    }

    /// What a gloss mirrors toward `toward`, the sky there being `sky`: the
    /// room, and a part of the sky.
    pub(crate) fn mirrored(&self, toward: Vec3, sky: Vec3) -> Vec3 {
        let room = self.walls() * cfg::MIRRORED * (1.0 + 0.3 * toward.y);
        room.lerp(sky, cfg::SKY_SHAPE * self.daylight)
    }
}

/// The room behind a roof that lets `daylight` in: `outside` is the region
/// as it would be drawn under the open sky, `clear_m` how far one sees there
/// without its weather.
pub(crate) fn come_in(outside: DrawnEnvironment, clear_m: Fp, daylight: f32) -> DrawnEnvironment {
    let seen = Inside::seen(daylight);
    let (sky, sun) = crate::sky_light::light_outside(&outside);
    let own = outside.sky();
    let light = Vec3::splat(cfg::DARK) + (sky * cfg::SKY_IN + sun * cfg::SUN_IN) * daylight;
    let inside = Inside {
        daylight,
        light,
        stars: own.look.z * seen,
        drift: outside.env.cloud_speed.0,
    };
    let dimmed = |[r, g, b]: [f32; 3]| filtered([r, g, b], Vec3::splat(seen));
    let env = &outside.env;
    let [r, g, b, a] = env.fog_color.0;
    let [fr, fg, fb] = dimmed([r, g, b]);
    DrawnEnvironment {
        env: Environment {
            sun_illuminance: Fp(env.sun_illuminance.0 * seen),
            sky_color: Fp3(dimmed(env.sky_color.0)),
            fog_color: Fp4([fr, fg, fb, a]),
            fog_visibility: clear_m,
            ambient_brightness: Fp(light.dot(LUMA)),
            cloud_speed: Fp(env.cloud_speed.0.min(cfg::DRAUGHT)),
            water_sun_glitter: Fp(env.water_sun_glitter.0 * daylight),
            ..outside.env.clone()
        },
        // Told, for the dimmed sky would read as a night's.
        moon: Some(outside.moonlit()),
        weather: WeatherNow::default(),
        inside: Some(inside),
        ..outside
    }
}

const LUMA: Vec3 = Vec3::new(0.2126, 0.7152, 0.0722);

/// What of the outside only an inside changes, asked of the drawn
/// environment by whoever draws it: under the open sky every one of these is
/// what it always was.
impl DrawnEnvironment {
    /// The stars as they are drawn, `own` being what the sky reads off its
    /// colours: a sky dimmed by a roof is no night.
    pub(crate) fn stars(&self, own: f32) -> f32 {
        self.inside.map_or(own, |inside| inside.stars)
    }

    /// How far one sees through the air about one (m).
    pub(crate) fn air_visibility(&self) -> f32 {
        let own = self.env.fog_visibility.0;
        match self.inside {
            Some(_) => own.max((own * cfg::CLEARER).min(cfg::CLEAREST_M)),
            None => own,
        }
    }

    /// The clouds under the sky `sky`: behind glass they drift on the wind
    /// outside, and throw no shade on the floor.
    pub(crate) fn clouds(&self, sky: &SkyUniforms) -> crate::clouds::CloudUniforms {
        let mut clouds = crate::clouds::cloud_uniforms(&self.env, sky);
        if let Some(inside) = self.inside {
            clouds.speed = inside.drift;
            clouds.shadow_strength = 0.0;
        }
        clouds
    }

    /// The sky a water mirrors, `sky` being the one drawn: in here a pool
    /// mirrors the room, and of the sky a part.
    pub(crate) fn mirrored_sky(&self, sky: SkyUniforms) -> SkyUniforms {
        let Some(inside) = self.inside else {
            return sky;
        };
        let light = inside
            .ceiling()
            .lerp(sky.zenith.truncate(), cfg::SKY_SHAPE * inside.daylight);
        let mut look = sky.look;
        // The horizon is what the haze makes of that light so far off.
        look.x *= inside.daylight;
        look.w *= inside.daylight * inside.daylight;
        SkyUniforms {
            zenith: light.extend(sky.zenith.w),
            look,
        }
    }

    /// The weather one hears: the region's, and through a roof the one
    /// outside, muffled.
    pub(crate) fn heard_weather(&self) -> WeatherNow {
        let Some(inside) = self.inside else {
            return self.weather;
        };
        let heard = inside.heard();
        WeatherNow {
            rain: self.outside.rain * heard,
            storm: self.outside.storm * heard,
            dust: self.outside.dust * heard,
            ..default()
        }
    }

    /// How much of a flash of lightning gets here, 0 to 1.
    pub(crate) fn flash_share(&self) -> f32 {
        self.inside.map_or(1.0, |inside| inside.daylight)
    }

    /// Whether anything of the outside is drawn: not in a room that no
    /// daylight comes into.
    pub(crate) fn outside_shows(&self) -> bool {
        self.inside.is_none_or(|inside| inside.open())
    }

    /// How far the lights that show from dusk to dawn are on for want of
    /// daylight, whatever the hour.
    pub(crate) fn lights_indoors(&self) -> f32 {
        let (all, none) = cfg::LIGHTS;
        self.inside
            .map_or(0.0, |inside| 1.0 - smoothstep(all, none, inside.daylight))
    }
}

/// The sun, and the land and the sea outside the region: what a room without
/// daylight does not draw. (The clouds are `crate::clouds::hide_cloud_deck`'s.)
type Outside = Or<(
    With<DirectionalLight>,
    With<crate::terrain::far::FarLand>,
    With<crate::terrain::far::FarSea>,
)>;

/// Register what an inside leaves undrawn - in the game and in the render
/// tool's world.
pub(crate) fn register(app: &mut App) {
    app.add_systems(Update, shut_the_outside_out.after(DrawEnvironmentSet));
}

/// Take the outside out of the picture where nothing of it is seen, its sun's
/// shadow maps with it, and put it back. Asked every frame, for the far land
/// comes later than its record; writes only a change.
fn shut_the_outside_out(
    drawn: Res<DrawnEnvironment>,
    mut outside: Query<
        &mut Visibility,
        (Outside, Without<crate::crossing::see_through::Elsewhere>),
    >,
) {
    let wanted = if drawn.outside_shows() {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    };
    for mut visibility in &mut outside {
        if *visibility != wanted {
            *visibility = wanted;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pds::{Indoors, RoomRecord, TimeOfDay, Weather, WeatherKind};
    use crate::state::LiveRoomRecord;

    /// The drawn environment of `record`, as the game's own system draws it.
    fn drawn(record: &RoomRecord) -> DrawnEnvironment {
        let mut app = App::new();
        app.insert_resource(LiveRoomRecord(record.clone()));
        crate::drawn_environment::register(&mut app);
        app.update();
        app.world_mut()
            .remove_resource::<DrawnEnvironment>()
            .expect("drawn")
    }

    /// A day under a clear sky at `hour`, and indoors with `daylight`.
    fn room(hour: f32, daylight: Option<f32>) -> RoomRecord {
        let mut record = crate::seeded_defaults::build_room_for_did("");
        record.environment.time_of_day = Some(TimeOfDay {
            hour: Fp(hour),
            day_minutes: Fp(0.0),
        });
        record.environment.weather = None;
        record.environment.indoors = daylight.map(|daylight| Indoors {
            daylight: Fp(daylight),
        });
        record
    }

    fn storm() -> Option<Weather> {
        Some(Weather {
            kind: WeatherKind::Storm,
            intensity: Fp(1.0),
            spell_minutes: Fp(0.0),
            ..Weather::default()
        })
    }

    fn light(record: &RoomRecord) -> f32 {
        drawn(record).inside.expect("indoors").light.dot(LUMA)
    }

    /// More daylight, more light: never as much as outside, and brighter at
    /// noon than in a storm, and in a storm than at night.
    #[test]
    fn a_room_is_as_light_as_its_daylight() {
        let steps: Vec<f32> = [0.0, 0.1, 0.4, 0.7, 1.0]
            .into_iter()
            .map(|daylight| light(&room(12.0, Some(daylight))))
            .collect();
        assert_eq!(steps[0], cfg::DARK);
        assert!(steps.windows(2).all(|w| w[1] > w[0]), "{steps:?}");
        let (sky, sun) = crate::sky_light::light_outside(&drawn(&room(12.0, None)));
        assert!(
            steps[4] < 0.6 * (sky + sun).dot(LUMA),
            "{steps:?} {sky} {sun}"
        );

        let mut stormy = room(12.0, Some(0.7));
        stormy.environment.weather = storm();
        let (noon, storm, night) = (steps[3], light(&stormy), light(&room(0.0, Some(0.7))));
        assert!(noon > storm && storm > night, "{noon} {storm} {night}");
    }

    /// Where no daylight comes in, noon, midnight and a storm are one, and
    /// nothing outside is drawn, its lights on whatever the hour.
    #[test]
    fn without_daylight_the_outside_is_nowhere() {
        let cellar = drawn(&room(12.0, Some(0.0)));
        let mut night = room(0.0, Some(0.0));
        night.environment.weather = storm();
        let night = drawn(&night);
        assert_eq!(night.inside.unwrap().light, cellar.inside.unwrap().light);
        for room in [cellar, night] {
            assert!(!room.outside_shows());
            assert_eq!(room.env.sun_illuminance.0, 0.0);
            assert_eq!(room.env.sky_color.0, [0.0; 3]);
            assert_eq!(room.sky().look.z, 0.0, "no stars in the ceiling");
            assert_eq!((room.lights(), room.flash_share()), (1.0, 0.0));
            assert_eq!(room.heard_weather(), WeatherNow::default());
        }
    }

    /// A storm over a hall of glass: nothing of it falls or blows or hangs in
    /// the air inside, its clouds dim the day, and one hears it, muffled.
    #[test]
    fn a_storm_stays_outside() {
        let mut record = room(12.0, Some(1.0));
        let clear = drawn(&record);
        record.environment.weather = storm();
        let hall = drawn(&record);
        record.environment.indoors = None;
        let open = drawn(&record);
        assert!(hall.weather.is_clear() && !open.weather.is_clear());
        assert_eq!(hall.env.fog_visibility, clear.env.fog_visibility);
        assert!(hall.env.cloud_speed.0 <= cfg::DRAUGHT);
        assert!(hall.env.sun_illuminance.0 < 0.2 * clear.env.sun_illuminance.0);
        let heard = hall.heard_weather();
        assert!(heard.rain > 0.0 && heard.rain < open.heard_weather().rain);
        // The clouds behind the glass keep their own wind and their shade
        // stays off the floor.
        let clouds = hall.clouds(&hall.sky());
        assert_eq!(clouds.speed, open.env.cloud_speed.0);
        assert!(!crate::clouds::casts_shadow(&clouds));
    }

    /// A day behind a small window is a dim day and no night: neither stars
    /// nor a moon come out in it.
    #[test]
    fn a_dim_day_shows_no_stars() {
        for daylight in [0.05, 0.1, 0.2] {
            let look = drawn(&room(12.0, Some(daylight))).sky().look;
            assert_eq!((look.y, look.z), (0.0, 0.0), "{daylight}");
        }
        // A night through a roof of glass has the ones it has outside.
        let stars = |daylight| drawn(&room(0.0, daylight)).sky().look.z;
        assert!(stars(None) > 0.0 && stars(Some(1.0)) == stars(None));
    }

    /// Under the open sky every question a drawer asks has the answer it had
    /// before there was an inside.
    #[test]
    fn the_open_sky_is_as_it_was() {
        let mut record = room(17.0, None);
        record.environment.weather = storm();
        let open = drawn(&record);
        let sky = open.sky();
        assert_eq!(open.air_visibility(), open.env.fog_visibility.0);
        assert_eq!(
            open.clouds(&sky),
            crate::clouds::cloud_uniforms(&open.env, &sky)
        );
        assert_eq!(open.mirrored_sky(sky), sky);
        assert_eq!(open.heard_weather(), open.weather);
        assert_eq!((open.flash_share(), open.lights_indoors()), (1.0, 0.0));
        assert!(open.outside_shows());
    }

    /// The floor takes more light than the walls and the walls more than the
    /// ceiling, and two walls that meet never the same: with no window either.
    #[test]
    fn a_corner_is_seen_in_any_room() {
        for daylight in [0.0, 0.4, 1.0] {
            let inside = drawn(&room(12.0, Some(daylight))).inside.unwrap();
            let on = |normal: Vec3| inside.on_a_face(normal, 1.0).dot(LUMA);
            let (floor, ceiling) = (on(Vec3::Y), on(Vec3::NEG_Y));
            let (one, other) = (on(Vec3::X), on(Vec3::Z));
            assert!(floor > one && one > ceiling, "{floor} {one} {ceiling}");
            assert!(inside.ceiling().dot(LUMA) < ceiling);
            assert!((one - other) / one > 0.08, "{one} {other}");
        }
    }

    /// The switch and the slider show at once, and a room without daylight
    /// is not drawn anew while a day turns over it.
    #[test]
    fn an_edit_shows_at_once() {
        let mut app = App::new();
        let mut record = room(12.0, None);
        app.insert_resource(LiveRoomRecord(record.clone()));
        crate::drawn_environment::register(&mut app);
        register(&mut app);
        let sun = app.world_mut().spawn(DirectionalLight::default()).id();
        app.update();
        let shown = |app: &App| *app.world().get::<Visibility>(sun).unwrap();
        assert_eq!(shown(&app), Visibility::Inherited);
        for (daylight, sun) in [
            (Some(0.0), Visibility::Hidden),
            (Some(0.5), Visibility::Inherited),
            (Some(0.0), Visibility::Hidden),
            (None, Visibility::Inherited),
        ] {
            record.environment.indoors = daylight.map(|d| Indoors { daylight: Fp(d) });
            app.insert_resource(LiveRoomRecord(record.clone()));
            app.update();
            assert_eq!(shown(&app), sun, "{daylight:?}");
        }
    }
}
