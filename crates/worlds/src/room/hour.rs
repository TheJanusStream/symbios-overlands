//! A seeded world's signature hour (#1769): the one flattering hour a
//! procedural world holds, standing - its day turns only when its owner
//! turns it in the World Editor (owner decision, epic #1767).
//!
//! A world with a time of day takes its light fields as its noon and draws
//! its hour from them ([`crate::time_of_day`]): the sun along its arc, its
//! light dimmed and reddened by the air it crosses, the horizon's glow round
//! sunrise and sunset, the moon by night. So a procedural world's palette
//! and atmosphere are derived for noon (the build zeroes the scene's
//! daylight bias for them), and its mood is an hour rather than a sun
//! lowered by hand and tinted amber on top - which the engine would then
//! have lowered and reddened again.
//!
//! **The mood** ([`Mood`]) is drawn from its theme's table ([`weights`]):
//! a daylight theme most often stands at the golden hour or a low sun, a
//! dusk theme (its kit's lamps and windows carry it) toward the blue hour,
//! and a night theme - the old `theme_luminosity` dims under 0.5 - mostly
//! under its moon. The hour follows from the mood's sun altitude and the
//! day's noon altitude, morning or evening as drawn.
//!
//! **The land lets the light in** ([`SignatureHour::lit`]): a low sun behind
//! the mountain a town stands under leaves all of it in the shade, so the
//! light comes from the side of the view where the land is open, and where
//! no side is, the sun stands as much higher as it takes.
//!
//! **The light falls across the arrival's view** ([`SignatureHour::compose`]):
//! the noon sun's bearing is chosen so that at the hour the key light - the
//! sun, or by night the moon - stands well to one side of the way the
//! landing faces: side light that models what it falls on, never the flat
//! light of a sun at the camera's back, and only for a low sun a little
//! ahead, rimming what stands against it. The bearing is found through the
//! engine's own drawing ([`crate::time_of_day::environment_at`]), so the
//! seed and the sky cannot disagree about where the sun stands.

use std::f32::consts::PI;

use bevy::math::{Vec2, Vec3};
use rand_chacha::ChaCha8Rng;
use rand_chacha::rand_core::SeedableRng;

use crate::pds::{Environment, Fp, Fp3, TimeOfDay};
use crate::seeded::ThemeArchetype;
use crate::seeded::scene::{SceneCharacter, range_f32, unit_f32};

/// Sub-stream salt distinct from every other deriver's.
const HOUR_STREAM_SALT: u64 = 0x4F55_5253_4947_4E31;

/// The lowest and highest a seeded day's noon sun stands, degrees: from a
/// northern summer's to an autumn's, so a low sun and a moonlit night both
/// have room under it.
const NOON_ALTITUDE_DEG: (f32, f32) = (42.0, 68.0);

/// How far below its noon a day mood's sun keeps, degrees: a "day" that
/// rose to noon would be noon itself, which the fields already are.
const DAY_BELOW_NOON_DEG: f32 = 4.0;

/// How much of a place the light is to reach before the hour stays as it was
/// drawn (0 to 1).
const WELL_LIT: f32 = 0.75;

/// Where else across the view the light may fall, degrees, and how much
/// higher the sun may stand, degrees, where the land shades the place.
const ELSEWHERE_DEG: [f32; 5] = [80.0, 60.0, 105.0, 45.0, 125.0];
const HIGHER_DEG: [f32; 5] = [14.0, 19.0, 25.0, 32.0, 42.0];

/// The bearings tried for the noon sun, a degree apart.
const BEARINGS: u32 = 360;

/// A world's mood: the light it stands in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mood {
    /// A high sun's clear light, late morning or early afternoon.
    Day,
    /// A low sun's long shadows and warm light.
    Low,
    /// The golden hour: the sun a few degrees up, the horizon aglow.
    Golden,
    /// The blue hour: the sun just under the horizon, the sky deep blue over
    /// a warm horizon, lamps and windows carrying the near light.
    Blue,
    /// Night under the moon.
    Night,
}

impl Mood {
    /// Every mood, in the order the weight tables list them.
    pub const ALL: [Mood; 5] = [Mood::Day, Mood::Low, Mood::Golden, Mood::Blue, Mood::Night];

    /// The band of the sun's altitude the mood draws from, degrees - by
    /// night the sun's, under the horizon, whose opposite the moon is. Each
    /// sits where the engine's fades put the look: the golden hour inside
    /// the horizon's glow over a sun still lit, the blue hour where the sun
    /// has faded and the moon not yet risen, night past the moon's fade
    /// (`basis::hours`). Under seven degrees a hill or a
    /// tree puts the whole of the first view in its shade (#2089).
    pub fn sun_altitude_deg(self) -> (f32, f32) {
        match self {
            Mood::Day => (32.0, 50.0),
            Mood::Low => (14.0, 24.0),
            Mood::Golden => (7.0, 12.0),
            Mood::Blue => (-2.5, -0.5),
            Mood::Night => (-28.0, -16.0),
        }
    }

    /// The mood of a sun `altitude_deg` over the horizon, or under it.
    pub fn at(altitude_deg: f32) -> Self {
        match altitude_deg {
            a if a >= 28.0 => Mood::Day,
            a if a >= 13.0 => Mood::Low,
            a if a >= 3.0 => Mood::Golden,
            a if a >= -6.0 => Mood::Blue,
            _ => Mood::Night,
        }
    }

    /// The mood `env` stands in, where its day stands still.
    pub fn of(env: &Environment) -> Option<Self> {
        let time = env.time_of_day.as_ref()?;
        let noon = Vec3::from_array(env.sun_position.0).try_normalize()?;
        let noon_deg = libm::asinf(noon.y).to_degrees();
        (time.day_minutes.0 == 0.0).then(|| Self::at(altitude_at(noon_deg, time.hour.0)))
    }

    /// How far off the view's bearing the key light falls, degrees: across
    /// it, and for a low sun's warm light a little ahead as well, rimming
    /// what stands against it.
    pub fn across_deg(self) -> (f32, f32) {
        match self {
            Mood::Golden | Mood::Blue => (35.0, 110.0),
            _ => (60.0, 120.0),
        }
    }

    /// The fog's glow lobe at the mood, against noon's exponent: a low sun
    /// throws a broader glow than a high one.
    pub fn glow_widening(self) -> f32 {
        match self {
            Mood::Day => 1.0,
            Mood::Low => 0.85,
            Mood::Golden | Mood::Blue => 0.7,
            Mood::Night => 1.0,
        }
    }

    /// Whether the world stands in the dark: the blue hour's, or the
    /// night's - when its climate brings no storm (#1770).
    pub fn is_dark(self) -> bool {
        matches!(self, Mood::Blue | Mood::Night)
    }

    /// The mood's name, as the render tool prints it.
    pub fn label(self) -> &'static str {
        match self {
            Mood::Day => "day",
            Mood::Low => "low sun",
            Mood::Golden => "golden hour",
            Mood::Blue => "blue hour",
            Mood::Night => "night",
        }
    }
}

/// How often a theme's world stands in each [`Mood`], in [`Mood::ALL`]'s
/// order: by the dim its kit was staged for (`theme_luminosity`) - a
/// daylight theme's buildings read by the sun, a dusk theme's by its lamps
/// and windows as the light goes, a night theme's by their own light.
pub fn weights(theme: ThemeArchetype) -> [u32; 5] {
    let luminosity = crate::theme_luminosity(theme);
    if luminosity >= 1.0 {
        [25, 30, 40, 5, 0]
    } else if luminosity >= 0.5 {
        [10, 20, 35, 25, 10]
    } else {
        [0, 5, 15, 30, 50]
    }
}

/// A world's signature hour, before it is turned to its arrival.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SignatureHour {
    pub mood: Mood,
    /// The day's noon sun altitude, degrees.
    pub noon_altitude_deg: f32,
    /// The hour, 0 to 24.
    pub hour: f32,
    /// How far off the view the key light is to stand, degrees.
    pub across_deg: f32,
    /// Which side of the view it stands on: `1` to the left, `-1` the right.
    pub side: f32,
}

impl SignatureHour {
    /// The hour `scene`'s world stands at, from its own stream of `room_seed`.
    pub fn from_scene(scene: &SceneCharacter, room_seed: u64) -> Self {
        let mut rng = ChaCha8Rng::seed_from_u64(room_seed ^ HOUR_STREAM_SALT);
        let mood = pick_weighted(&weights(scene.theme), unit_f32(&mut rng));
        let noon_altitude_deg = range_f32(&mut rng, NOON_ALTITUDE_DEG.0, NOON_ALTITUDE_DEG.1);
        let (lo, hi) = mood.sun_altitude_deg();
        let altitude = range_f32(&mut rng, lo, hi).min(noon_altitude_deg - DAY_BELOW_NOON_DEG);
        let evening = unit_f32(&mut rng) < 0.5;
        let from_noon = hours_from_noon(noon_altitude_deg, altitude);
        let hour = if evening {
            12.0 + from_noon
        } else {
            12.0 - from_noon
        };
        let (lo, hi) = mood.across_deg();
        let across_deg = range_f32(&mut rng, lo, hi);
        let side = if unit_f32(&mut rng) < 0.5 { 1.0 } else { -1.0 };
        Self {
            mood,
            noon_altitude_deg,
            hour,
            across_deg,
            side,
        }
    }

    /// The hour with its light where the land lets it in (#2116), for an
    /// arrival looking along `view`: `share` says how much of the place the
    /// light reaches that falls from a unit way seen from above, a given
    /// number of metres up for every metre. As drawn where that is
    /// [`WELL_LIT`]; else from elsewhere across the view, on either side; else
    /// with the sun higher, a later or an earlier hour the mood follows. The
    /// moon keeps its height, and the blue hour throws no shade.
    pub fn lit(self, view: Vec2, share: impl Fn([f32; 2], f32) -> f32) -> Self {
        if self.mood == Mood::Blue {
            return self;
        }
        let view = view.try_normalize().unwrap_or(Vec2::NEG_Y);
        let drawn = altitude_at(self.noon_altitude_deg, self.hour);
        let highest = self.noon_altitude_deg - DAY_BELOW_NOON_DEG;
        let higher = HIGHER_DEG
            .into_iter()
            .filter(|&up| drawn > 0.0 && up > drawn + 1.0 && up <= highest);
        let mut best = (self, f32::MIN);
        for altitude in std::iter::once(drawn).chain(higher) {
            let risen = if altitude == drawn {
                self
            } else {
                let from_noon = hours_from_noon(self.noon_altitude_deg, altitude);
                Self {
                    mood: Mood::at(altitude),
                    hour: 12.0 + from_noon * (self.hour - 12.0).signum(),
                    ..self
                }
            };
            let rise = libm::tanf(altitude.abs().to_radians());
            let across = std::iter::once(self.across_deg).chain(ELSEWHERE_DEG);
            for (across_deg, side) in
                across.flat_map(|across| [(across, self.side), (across, -self.side)])
            {
                let off = (side * across_deg).to_radians();
                let (sin, cos) = (libm::sinf(off), libm::cosf(off));
                let toward = [view.x * cos + view.y * sin, view.y * cos - view.x * sin];
                let lit = share(toward, rise);
                let hour = Self {
                    across_deg,
                    side,
                    ..risen
                };
                if lit >= WELL_LIT {
                    return hour;
                }
                // A higher sun has to light a good deal more to be worth it.
                if lit > best.1 + 0.05 {
                    best = (hour, lit);
                }
            }
        }
        best.0
    }

    /// Turn the hour to an arrival looking along `view` (horizontal): write
    /// into `env` - the world at noon - the noon sun whose key light at the
    /// hour stands [`Self::across_deg`] off `view` on [`Self::side`], and the
    /// standing time of day; and widen the fog's glow for a low sun.
    ///
    /// The hour may be its mirror about noon - the evening's for the
    /// morning's, the same sun altitude: the engine's arc turns one way
    /// under a noon sun in the south and the other under one in the north
    /// (so it always rises in the east), and at a given hour that leaves a
    /// band of bearings no noon reaches; the mirrored hour reaches them.
    pub fn compose(&self, view: Vec2, env: &mut Environment) {
        let view = view.try_normalize().unwrap_or(Vec2::NEG_Y);
        let distance = Vec3::from_array(env.sun_position.0).length().max(1.0);
        let altitude = self.noon_altitude_deg.to_radians();
        let target = self.side * self.across_deg;
        let noon_at = |bearing: f32| {
            Vec3::new(
                libm::sinf(bearing) * libm::cosf(altitude),
                libm::sinf(altitude),
                libm::cosf(bearing) * libm::cosf(altitude),
            )
        };
        // The noon bearing and the hour whose key light lands nearest the
        // target, as the engine draws them: the noon sun turned to the hour
        // - and to the moon opposite it by night.
        let mut probe = env.clone();
        let mut miss = |hour: f32, bearing: f32| {
            probe.sun_position = Fp3((noon_at(bearing) * distance).to_array());
            let key = crate::time_of_day::environment_at(&probe, hour)
                .env
                .sun_position
                .0;
            let off = signed_angle_deg(view, Vec2::new(key[0], key[2]));
            ((off - target + 180.0).rem_euclid(360.0) - 180.0).abs()
        };
        let (hour, bearing) = [self.hour, 24.0 - self.hour]
            .into_iter()
            .flat_map(|hour| {
                (0..BEARINGS)
                    .map(move |i| (hour, i as f32 * std::f32::consts::TAU / BEARINGS as f32))
            })
            .map(|(hour, bearing)| (hour, bearing, miss(hour, bearing)))
            .min_by(|a, b| a.2.total_cmp(&b.2))
            .map_or((self.hour, 0.0), |(hour, bearing, _)| (hour, bearing));
        env.sun_position = Fp3((noon_at(bearing) * distance).to_array());
        env.time_of_day = Some(TimeOfDay {
            hour: TimeOfDay::clock_hour(hour),
            day_minutes: Fp(0.0),
        });
        env.fog_sun_exponent = Fp(env.fog_sun_exponent.0 * self.mood.glow_widening());
    }
}

/// How many hours from noon a day whose noon sun stands `noon_deg` high has
/// its sun at `altitude_deg`: the engine's equinox arc
/// ([`crate::time_of_day::sun_toward`]) has `sin(altitude) = sin(noon) *
/// cos(15 degrees an hour from noon)`. An altitude past either end of the
/// day is taken as the end.
pub fn hours_from_noon(noon_deg: f32, altitude_deg: f32) -> f32 {
    // libm's (#1132): what the land lets in is decided by it.
    let [low, noon] = [altitude_deg, noon_deg].map(|deg| libm::sinf(deg.to_radians()));
    libm::acosf((low / noon).clamp(-1.0, 1.0)) * 12.0 / PI
}

/// The altitude, degrees, of the sun at `hour` of a day whose noon sun stands
/// `noon_deg` high: [`hours_from_noon`] the other way.
fn altitude_at(noon_deg: f32, hour: f32) -> f32 {
    let turned = libm::cosf((hour - 12.0) * PI / 12.0);
    libm::asinf((libm::sinf(noon_deg.to_radians()) * turned).clamp(-1.0, 1.0)).to_degrees()
}

/// The angle from `from` to `to` seen from above, degrees, -180 to 180:
/// positive turning counter-clockwise seen from above (from -Z toward -X,
/// as the spawn path's facing turns).
fn signed_angle_deg(from: Vec2, to: Vec2) -> f32 {
    // Seen from above with +X right and +Z down the page, counter-clockwise
    // takes -Z (up the page) toward -X (left): the cross product's sign in
    // (x, z) is the other way round from the page's (x, y).
    let cross = from.x * to.y - from.y * to.x;
    libm::atan2f(-cross, from.dot(to)).to_degrees()
}

/// The mood `u` (0 to 1) falls on with `weights` laid end to end.
fn pick_weighted(weights: &[u32; 5], u: f32) -> Mood {
    let total: u32 = weights.iter().sum();
    let mut at = u.clamp(0.0, 1.0) * total as f32;
    let mut last = Mood::Day;
    for (mood, &w) in Mood::ALL.iter().zip(weights).filter(|(_, w)| **w > 0) {
        if at < w as f32 {
            return *mood;
        }
        at -= w as f32;
        last = *mood;
    }
    last
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The hour the arc puts a sun at: drawn through the engine's own arc,
    /// the hour from noon for an altitude stands the sun at that altitude.
    #[test]
    fn the_hour_from_noon_stands_the_sun_at_its_altitude() {
        for noon in [42.0f32, 55.0, 68.0] {
            let n = noon.to_radians();
            let noon_sun = Vec3::new(0.0, n.sin(), n.cos());
            for altitude in [45.0f32, 20.0, 6.0, -2.5, -22.0] {
                if altitude >= noon {
                    continue;
                }
                for evening in [false, true] {
                    let from = hours_from_noon(noon, altitude);
                    let hour = if evening { 12.0 + from } else { 12.0 - from };
                    let sun = crate::time_of_day::sun_toward(noon_sun, hour);
                    let drawn = sun.y.asin().to_degrees();
                    assert!(
                        (drawn - altitude).abs() < 1e-2,
                        "noon {noon}, altitude {altitude}, evening {evening}: drawn {drawn}"
                    );
                }
            }
        }
    }

    /// Where the land shades a place, its light comes from where it does not:
    /// the other side of the view first, then a higher sun - and the hour
    /// that is composed throws it from there. Open land keeps the drawn hour.
    #[test]
    fn the_light_comes_from_where_the_land_is_open() {
        let drawn = SignatureHour {
            mood: Mood::Golden,
            noon_altitude_deg: 55.0,
            hour: 12.0 + hours_from_noon(55.0, 9.0),
            across_deg: 80.0,
            side: 1.0,
        };
        let view = Vec2::new(0.6, -0.8);
        assert_eq!(drawn.lit(view, |_, _| 1.0), drawn, "open land");
        // A wall all along the left of the view.
        let left = Vec2::new(view.y, -view.x);
        let lit = drawn.lit(view, |toward, _| {
            f32::from(u8::from(Vec2::from_array(toward).dot(left) < 0.0))
        });
        assert_eq!(
            (lit.side, lit.mood, lit.hour),
            (-1.0, Mood::Golden, drawn.hour)
        );
        let mut env = Environment::default();
        lit.compose(view, &mut env);
        assert_eq!(Mood::of(&env), Some(Mood::Golden));
        let hour = env.time_of_day.as_ref().expect("a time of day").hour.0;
        let key = crate::time_of_day::environment_at(&env, hour)
            .env
            .sun_position
            .0;
        assert!(Vec2::new(key[0], key[2]).dot(left) < 0.0, "{key:?}");
        // Walls all round, that a sun at twenty degrees looks over.
        let over = 19.5f32.to_radians().tan();
        let lit = drawn.lit(view, |_, rise| f32::from(u8::from(rise > over)));
        assert_eq!(lit.mood, Mood::Low);
        assert!(lit.hour > 12.0 && lit.hour < drawn.hour);
        lit.compose(view, &mut env);
        assert_eq!(Mood::of(&env), Some(Mood::Low));
        // A pit no sun reaches keeps the hour it drew, and so does the blue
        // hour, which throws no shade.
        assert_eq!(drawn.lit(view, |_, _| 0.0), drawn);
        let blue = SignatureHour {
            mood: Mood::Blue,
            hour: 12.0 + hours_from_noon(55.0, -1.5),
            ..drawn
        };
        assert_eq!(blue.lit(view, |_, _| 0.0), blue);
    }

    /// Every hour drawn is in the mood its sun's height says.
    #[test]
    fn a_mood_is_known_by_its_suns_height() {
        for mood in Mood::ALL {
            let (low, high) = mood.sun_altitude_deg();
            for altitude in [low, high.min(NOON_ALTITUDE_DEG.0 - DAY_BELOW_NOON_DEG)] {
                assert_eq!(Mood::at(altitude), mood, "{altitude}");
            }
        }
    }

    /// Counter-clockwise seen from above is positive, as the spawn's facing
    /// turns: from -Z a quarter turn toward -X is +90.
    #[test]
    fn a_turn_toward_minus_x_from_minus_z_is_positive() {
        let north = Vec2::new(0.0, -1.0);
        assert!((signed_angle_deg(north, Vec2::new(-1.0, 0.0)) - 90.0).abs() < 1e-4);
        assert!((signed_angle_deg(north, Vec2::new(1.0, 0.0)) + 90.0).abs() < 1e-4);
        assert!(signed_angle_deg(north, north).abs() < 1e-4);
    }

    /// The composed key light - the sun, or by night the moon - stands the
    /// asked angle off the view, on the asked side, as the engine draws the
    /// hour; and the world's time of day is the standing hour.
    #[test]
    fn the_key_light_falls_across_the_view_as_drawn() {
        let views = [
            Vec2::new(0.0, -1.0),
            Vec2::new(0.6, 0.8),
            Vec2::new(-1.0, 0.0),
        ];
        for mood in Mood::ALL {
            for (k, view) in views.into_iter().enumerate() {
                let (lo, hi) = mood.sun_altitude_deg();
                let noon = 55.0;
                let altitude = ((lo + hi) * 0.5).min(noon - DAY_BELOW_NOON_DEG);
                let hour = if k % 2 == 0 {
                    12.0 + hours_from_noon(noon, altitude)
                } else {
                    12.0 - hours_from_noon(noon, altitude)
                };
                let side = if k == 1 { -1.0 } else { 1.0 };
                let sign = SignatureHour {
                    mood,
                    noon_altitude_deg: noon,
                    hour,
                    across_deg: 80.0,
                    side,
                };
                let mut env = Environment::default();
                sign.compose(view, &mut env);
                let time = env.time_of_day.expect("a time of day");
                assert_eq!(time.day_minutes.0, 0.0, "it stands");
                let drawn = crate::time_of_day::environment_at(&env, time.hour.0);
                let key = drawn.env.sun_position.0;
                let off = signed_angle_deg(view, Vec2::new(key[0], key[2]));
                assert!(
                    (off - side * 80.0).abs() < 1.5,
                    "{mood:?} view {view}: the key light stands {off} off it"
                );
                assert_eq!(drawn.moon >= 0.5, mood == Mood::Night, "{mood:?}");
                // The blue hour's key is the sun just under the horizon.
                let up = Vec3::from_array(key).normalize().y.asin().to_degrees();
                assert_eq!(
                    up > 0.0,
                    mood != Mood::Blue,
                    "{mood:?}: the key stands at {up}"
                );
            }
        }
    }

    /// Each theme's table is a mood for every draw, and the dimmer the kit
    /// was staged the more of its worlds stand in the dark: no daylight
    /// theme's world is ever night, every night theme's mostly is.
    #[test]
    fn a_dimmer_kit_stands_its_worlds_later_in_the_day() {
        for theme in ThemeArchetype::ALL {
            let w = weights(theme);
            assert!(w.iter().sum::<u32>() > 0, "{theme:?}");
            let luminosity = crate::theme_luminosity(theme);
            if luminosity >= 1.0 {
                assert_eq!(w[4], 0, "{theme:?} is a daylight theme");
            }
            if luminosity < 0.5 {
                assert!(w[3] + w[4] > w[0] + w[1] + w[2], "{theme:?}");
            }
        }
        for u in [0.0, 0.3, 1.0] {
            assert_eq!(pick_weighted(&[0, 0, 1, 0, 0], u), Mood::Golden);
        }
        assert_eq!(pick_weighted(&[1, 0, 0, 0, 1], 0.25), Mood::Day);
        assert_eq!(pick_weighted(&[1, 0, 0, 0, 1], 0.75), Mood::Night);
    }

    /// A seeded hour is a standing hour of the drawn mood, its sun at the
    /// mood's altitude on a noon in the seeded band, and the same world
    /// draws the same hour every time.
    #[test]
    fn a_world_draws_its_hour_from_its_mood() {
        for seed in 0..64u64 {
            let scene = SceneCharacter::for_seed(seed);
            let sign = SignatureHour::from_scene(&scene, seed);
            assert_eq!(sign, SignatureHour::from_scene(&scene, seed));
            assert!((NOON_ALTITUDE_DEG.0..NOON_ALTITUDE_DEG.1).contains(&sign.noon_altitude_deg));
            let n = sign.noon_altitude_deg.to_radians();
            let sun = crate::time_of_day::sun_toward(Vec3::new(0.0, n.sin(), n.cos()), sign.hour);
            let altitude = sun.y.asin().to_degrees();
            let (lo, hi) = sign.mood.sun_altitude_deg();
            assert!(
                altitude >= lo - 1e-2 && altitude <= hi.min(sign.noon_altitude_deg) + 1e-2,
                "seed {seed}: {:?} at {altitude}",
                sign.mood
            );
            assert!(
                weights(scene.theme)[Mood::ALL.iter().position(|m| *m == sign.mood).unwrap()] > 0
            );
        }
    }
}
