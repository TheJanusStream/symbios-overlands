//! Weather (#1678): what each kind of weather brings at its intensity
//! and how it lays over a room's light (`crate::weather`).

/// What a kind of weather brings: each amount 0 to 1, given at
/// intensity 0 and at intensity 1, straight between.
pub struct Amounts {
    pub overcast: (f32, f32),
    pub rain: (f32, f32),
    pub snow: (f32, f32),
    pub fog: (f32, f32),
    pub storm: (f32, f32),
    pub dust: (f32, f32),
}

const NONE: (f32, f32) = (0.0, 0.0);

/// A grey sky.
pub const OVERCAST: Amounts = Amounts {
    overcast: (0.0, 1.0),
    rain: NONE,
    snow: NONE,
    fog: NONE,
    storm: NONE,
    dust: NONE,
};
/// Rain, under a sky already mostly grey, the air hazing with it.
pub const RAIN: Amounts = Amounts {
    overcast: (0.6, 1.0),
    rain: (0.0, 1.0),
    snow: NONE,
    fog: (0.0, 0.3),
    storm: NONE,
    dust: NONE,
};
/// A storm: heavy rain under a whole, dark overcast.
pub const STORM: Amounts = Amounts {
    overcast: (0.9, 1.0),
    rain: (0.5, 1.0),
    snow: NONE,
    fog: (0.1, 0.3),
    storm: (0.3, 1.0),
    dust: NONE,
};
/// Snow from a pale grey sky, the air thick with it.
pub const SNOW: Amounts = Amounts {
    overcast: (0.5, 0.9),
    rain: NONE,
    snow: (0.0, 1.0),
    fog: (0.0, 0.4),
    storm: NONE,
    dust: NONE,
};
/// Fog, under a sky it greys a little.
pub const FOG: Amounts = Amounts {
    overcast: (0.0, 0.3),
    rain: NONE,
    snow: NONE,
    fog: (0.0, 1.0),
    storm: NONE,
    dust: NONE,
};
/// A dust storm (#1735): the dust on a storm's raised wind, from a
/// light haze of it to a wall, and no cloud: the dust is the sky.
pub const DUST: Amounts = Amounts {
    overcast: NONE,
    rain: NONE,
    snow: NONE,
    fog: NONE,
    storm: NONE,
    dust: (0.15, 1.0),
};

/// A weather that comes and goes, by how far into its weather the
/// clock stands (its severity, 0 clear to 1 the kind at its
/// intensity): the clouds gather over the first pair, from none to
/// all, and anything falls over the second - the clouds first.
pub const CLOUDS_GATHER: (f32, f32) = (0.25, 0.6);
pub const FALLS: (f32, f32) = (0.5, 0.9);

/// The cloud deck under a whole overcast: at least this dense.
pub const OVERCAST_DENSITY: f32 = 0.9;
/// The sun's direct light left under a whole overcast, and the share
/// of that a full storm leaves; and the sky's light (the ambient
/// level) under a whole overcast. The cloud takes the sun and gives
/// its light back from the whole sky: shadows all but go, the sky's
/// light grows a little, and the world is dimmer for it. (Seeding's
/// partly clouded rooms keep more sun: `sun_illuminance` falls 45%
/// from clear to their overcast.)
pub const OVERCAST_SUN: f32 = 0.07;
pub const STORM_SUN: f32 = 0.5;
pub const OVERCAST_AMBIENT: f32 = 1.15;
/// How far a whole overcast greys the sky overhead and at the
/// horizon, toward a grey of the same brightness.
pub const SKY_GREY: f32 = 0.85;
pub const HORIZON_GREY: f32 = 0.7;
/// The share of the sky's light - its colour, the clouds' and the
/// ambient level - full rain and a full storm take away, and the
/// share full snow adds to the sky's and the clouds' colour.
pub const RAIN_DARK: f32 = 0.3;
pub const STORM_DARK: f32 = 0.5;
pub const SNOW_LIGHT: f32 = 0.2;
/// Snow (#1683): how much further full snowfall greys the sky and
/// the horizon toward neutral - a snowy sky has no colour of its
/// own - and the share of the sky's light settled snow adds, the
/// light the snow and the cloud send back and forth.
pub const SNOW_GREY: f32 = 0.3;
pub const SNOW_GLARE: f32 = 0.35;
/// The visibility (m) full fog, rain, snow and dust close the air to.
pub const FOG_VISIBILITY: f32 = 60.0;
pub const RAIN_VISIBILITY: f32 = 220.0;
pub const SNOW_VISIBILITY: f32 = 140.0;
pub const DUST_VISIBILITY: f32 = 130.0;
/// A dust storm (#1735). The dust's colour (sRGB), a warm red-brown:
/// what the sky, the horizon and the clouds turn toward at their own
/// brightness, so a dusty night stays a night - the horizon, the
/// wall itself, the whole way, the sky overhead and the clouds this
/// share of it.
pub const DUST_COLOR: [f32; 3] = [0.64, 0.5, 0.37];
pub const DUST_SKY: f32 = 0.8;
/// The share of the way toward the dust over which a colour first
/// loses its own hue, before the dust's comes in (`weather::dusted`).
pub const DUST_GREYS: f32 = 0.25;
/// The sun's direct light left under full dust, and the colour the
/// dust leaves it (sRGB, a filter: its blue scattered away first);
/// and the share of the sky's light full dust takes.
pub const DUST_SUN: f32 = 0.2;
pub const DUST_SUN_TINT: [f32; 3] = [1.0, 0.72, 0.46];
pub const DUST_DARK: f32 = 0.3;
/// How far a weather that comes and goes moves before the room is
/// drawn anew: the most any of its amounts has changed.
pub const WEATHER_STEP: f32 = 0.01;

/// The ground under a weather (#1683): soaked at this much rain and
/// snowed over at this much snow, easing in from none; and after a
/// weather that comes and goes, drying and melting over this many
/// of its spells (to a third: an exponential's time constant).
pub const WET_FULL: f32 = 0.5;
pub const COVER_FULL: f32 = 0.6;
pub const DRY_SPELLS: f32 = 0.7;
pub const MELT_SPELLS: f32 = 1.5;
/// How far back a weather that comes and goes reads its ground's
/// past: this many instants an eighth of a spell apart - nearly six
/// spells, by when melting snow has all but gone (2%); and the
/// wetness or cover under which the ground holds nothing.
pub const HISTORY_SAMPLES: u32 = 48;
pub const HISTORY_STEP_SPELLS: f64 = 0.125;
pub const GROUND_TRACE: f32 = 0.005;
/// The snow line's edge (`terrain::splat::ground_weather`): this
/// share of the ground's rise plus this many metres; and the cover
/// at which settled snow shows whole, easing in from none.
pub const SNOW_FEATHER_SHARE: f32 = 0.12;
pub const SNOW_FEATHER_M: f32 = 1.5;
pub const SNOW_SHOWS: f32 = 0.15;

/// Storms (#1684): the wind, the lightning and the thunder
/// (`crate::weather::lightning`; the gust fronts are
/// `storm_common.wesl`'s).
pub mod storm {
    /// How much a full storm adds to the wind (`cloud_speed`), as a
    /// share of its own: the clouds, the grass, the foliage and the
    /// rain all follow it.
    pub const WIND_GAIN: f32 = 1.5;
    /// Lightning: the clock is cut into slots this long (s); a slot
    /// strikes by a chance of this share of the storm, at an
    /// instant no later than this before the slot ends - so two
    /// strikes stand at least that far apart.
    pub const SLOT_SECS: f64 = 4.0;
    pub const STRIKE_SHARE: f32 = 0.6;
    pub const SLOT_TAIL_SECS: f64 = 1.5;
    /// A strike's flash: a pulse fading over this long (s, to 37%:
    /// an exponential's time constant), and for this share of
    /// strikes a second, dimmer pulse
    /// this long after the first (s) at this share of its light.
    /// Two pulses a strike and strikes 1.5 s apart: never more than
    /// two flashes in any second, under the three a second at which
    /// flashing light can set off a seizure.
    pub const PULSE_FADE: f64 = 0.07;
    pub const SECOND_SHARE: f32 = 0.6;
    pub const SECOND_AFTER: (f64, f64) = (0.15, 0.3);
    pub const SECOND_LIGHT: (f32, f32) = (0.4, 0.7);
    /// How far a strike falls from the room's middle (m): the nearer,
    /// the rarer, and the brighter - a strike at the far end gives
    /// this share of a near one's flash.
    pub const DISTANCE: (f32, f32) = (300.0, 3_000.0);
    pub const FAR_FLASH: f32 = 0.3;
    /// The flash at its brightest - lightning adds light, so a flash
    /// is the same light by day and by night, and the night's is
    /// the more dazzling: the light it adds to the sky (linear, a
    /// cold white, as the sky is drawn), and the light (lux) it adds
    /// to the key light's, which opens the camera's exposure by as
    /// much as it multiplies the light - at most this many stops,
    /// against a key light of at least this many lux.
    pub const FLASH_SKY: [f32; 3] = [0.5, 0.52, 0.62];
    pub const FLASH_LUX: f32 = 6_000.0;
    pub const FLASH_MAX_STOPS: f32 = 4.0;
    pub const FLASH_FLOOR_LUX: f32 = 50.0;
    /// The share of a flash drawn under the Effects setting's
    /// Reduced (#1687): of the light it adds and of the stops it
    /// opens the exposure by, so a night's four stops (sixteen
    /// times the light) become one and a third (two and a half):
    /// the storm still lights up, no longer a white-out. Off draws
    /// none; the thunder sounds either way.
    pub const REDUCED_FLASH: f32 = 1.0 / 3.0;
    /// Thunder: how fast sound crosses the air (m/s); its volume from
    /// the nearest strike to the farthest; and nearer than this (m)
    /// it cracks before it rumbles.
    pub const SOUND_SPEED: f32 = 343.0;
    pub const THUNDER_VOLUME: (f32, f32) = (0.9, 0.25);
    pub const CRACK_WITHIN: f32 = 1_000.0;
}

/// What falls (`crate::weather::precipitation`); the look of a
/// streak and a flake is `precipitation.wesl`'s.
pub mod precipitation {
    /// Quads in the volume round the camera: all of them fall in the
    /// heaviest rain or snow, a share of them in lighter.
    pub const DROPS: u32 = 12_000;
}

/// The weather's own sound (`crate::weather::sound`, #1771).
pub mod sound {
    /// The rate its loops are synthesised at (Hz): the ambient
    /// bed's, so a rain's hiss keeps the top it has.
    pub const RATE: u32 = 22_050;
    /// How long each loop runs before it repeats (s): long enough
    /// that the ear does not catch the repeat in its texture.
    pub const LOOP_SECS: f32 = 7.0;
    /// The tail folded into the loop's start, so the repeat has no
    /// seam (s).
    pub const CROSSFADE_SECS: f32 = 0.6;
    /// Each loop's volume at its weather's heaviest: the rain's
    /// hiss, and the wind's roar under a storm or a dust storm.
    /// Measured against seeded beds (RMS about 0.05; the loops,
    /// normalised, 0.18 and 0.21): a downpour about 1.4 times the
    /// bed - which sinks under it - and a middling rain about the
    /// bed's own level, all well under the thunder (0.25 to 0.9).
    pub const RAIN_VOLUME: f32 = 0.4;
    pub const WIND_VOLUME: f32 = 0.35;
    /// Seconds a loop takes to fade from silence to its weather's
    /// level, or back: a spell's change is slower than this, so
    /// the sound follows it; a cut - a gateway into a downpour -
    /// swells in rather than slams.
    pub const FADE_SECS: f32 = 2.0;
    /// Under this a loop is silent, and its player goes.
    pub const SILENT: f32 = 0.002;
    /// How far the ambient bed sinks under the heaviest rain and
    /// the heaviest snow: the rain masks it, the snow muffles it.
    pub const BED_UNDER_RAIN: f32 = 0.45;
    pub const BED_UNDER_SNOW: f32 = 0.3;
}
