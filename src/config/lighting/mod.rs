//! Lighting (lib.rs).

/// Cascade shadow: far bound of the first cascade (m), with the chase
/// camera at rest ([`crate::basis::view::ORBIT_RADIUS`]). Zoomed out, the
/// bound moves with the camera's distance to the player - see
/// [`crate::shadow_reach::reach`] (#1475).
pub const CASCADE_FIRST_FAR: f32 = 15.0;
/// Cascade shadow: maximum shadow-casting distance (m), with the chase
/// camera at rest. Zoomed out it reaches as far past the player as it
/// does here, up to the room's fog (#1475).
pub const CASCADE_MAX_DIST: f32 = 200.0;
/// Where the shadows end past the player when they are set to Near, or the
/// frames are slow (#2073): 80 m from the camera at the rest zoom. A house
/// across the street keeps its shadow, the next street's lose theirs.
pub const NEAR_SHADOWS_PAST_FOCUS: f32 = 68.0;
/// Cascade shadow: the largest share of the shadow reach the first
/// cascade may take once the zoom has pushed it out (#1475). Past half,
/// the other three cascades are squeezed into a sliver at the far end;
/// and uncapped, a camera zoomed out in thick fog would put the first
/// bound past the last. Bevy's builder does not refuse that pair: it
/// splits it backwards, falling from the first bound to the maximum, and
/// the first cascade then shades every depth out to its own bound - past
/// the fog - with the second sampled only in its blend band and the last
/// two never. The cap keeps the split rising; it is not what stops a
/// panic.
pub const CASCADE_FIRST_SHARE_MAX: f32 = 0.5;

/// Uniform scale of the sky cuboid (must exceed max view distance).
pub const SKY_SCALE: f32 = 2000.0;

/// The sky (#1671): what `sky::sky_uniforms` reads from a room's
/// environment. A room with neither a time of day nor a weather stores
/// no night, so the moon and the stars are read off what a night room
/// does store - a dim key light under a dark sky (a time of day says
/// outright which light is the moon, #1677). The bounds come from 200 seeded rooms (`render --describe
/// 0..200`, 2026-10-16): the daylight themes' suns ran 6,199 lx and up,
/// Cyberpunk's 958-1,900 and Gothic Horror's 1,686-3,891, while the
/// dusk themes straddle the moon's band; the daylight skies' linear
/// luminance ran 0.19-0.60, the dusk themes' 0.13-0.16 and the night
/// themes' 0.028-0.075. The generator can dim a daylight sun to about
/// 5,000 lx (a low sun under heavy cloud), which is why the moon also
/// asks for a dark sky.
pub mod sky {
    /// How deep the haze a ray straight up crosses, in metres of the
    /// room's own fog: the sky's colour overhead shows through
    /// `exp(-beta * HAZE_M)` of it, `beta` the fog's extinction at its
    /// visibility - 87 % at the default 350 m, 79 % in a 200 m volcanic
    /// haze - and the air mass thickens it to the horizon the fog made
    /// of the old sky's walls.
    pub const HAZE_M: f32 = 16.0;
    /// At or under this sun illuminance the disc is the moon - if the
    /// sky is dark as well.
    pub const MOON_LUX: f32 = 4_000.0;
    /// At or over this one it is the sun; between, it blends.
    pub const SUN_LUX: f32 = 6_000.0;
    /// The moon's sky: at or under this luminance (linear, overhead) a
    /// dim light is the moon; at or over the next none is.
    pub const MOON_SKY_LUMINANCE: f32 = 0.08;
    pub const NO_MOON_SKY_LUMINANCE: f32 = 0.14;
    /// At or under this sky luminance (linear, overhead) the stars
    /// are at full strength.
    pub const STARS_FULL_LUMINANCE: f32 = 0.04;
    /// At or over this one there are none.
    pub const STARS_NONE_LUMINANCE: f32 = 0.12;
    /// How much of the stars a fully clouded sky (`cloud_cover` 1)
    /// takes away: the cloud deck is blended over the sky, not in front
    /// of it as cloud would be, and a star is brighter than the deck at
    /// night - so the cover dims them all, gaps included.
    pub const STARS_CLOUD_DIMMING: f32 = 0.8;
}

/// The level of the light (#2089): how bright the sky, the haze and the
/// shade are drawn against the sunlit ground. Drawn only - no record
/// holds any of it, so every room, saved or seeded, is lit by it.
pub mod level {
    /// How much brighter than its colours a day's sky is drawn, and with
    /// it the clouds' share of its light, the haze and what the water
    /// mirrors. The colours stop at 1, sunlit ground does not: through
    /// the tone curve a white sky came out at 205 of 255 beside snow at
    /// 238, and every clear day looked overcast. The sky light
    /// (`crate::sky_light`) keeps the colours as they are, or the shade
    /// would brighten by as much and its shape be lost.
    pub const SKY_GAIN: f32 = 1.65;
    /// The gain fades in between these luminances of the sky overhead
    /// (linear): none at night, so the stars, the moon and the lamps
    /// keep their dark, part of it at dusk and under a storm.
    pub const SKY_GAIN_LUMINANCE: (f32, f32) = (0.04, 0.25);
    /// By day the horizon is at least this much brighter than the sky
    /// overhead: a clear sky is brightest at its foot, where the eye
    /// looks through the most lit air. A room's fog hides what is behind
    /// it sooner than it brings its own light in, so many a horizon came
    /// out darker than the sky - a dark band over the land's edge.
    pub const HORIZON_SHARE: f32 = 1.15;
    /// How far the haze is lifted for it at most: a room whose fog was
    /// meant dark keeps a darker one.
    pub const HORIZON_LIFT_MAX: f32 = 2.0;
    /// The most the sky's light on the land is lifted over the room's
    /// `ambient_brightness`, which is what fills the shade
    /// (`crate::sky_light::shade_fill`): all of it at dusk and at night,
    /// where nothing else lights the land. By day a room is lifted only
    /// as far as its shade needs, or its shadows go.
    pub const SHADE_FILL: f32 = 2.6;
    /// By day the shade is lifted until level ground in it has this share
    /// of the light of the ground beside it in the sun. Much past it a
    /// weak sun's shadows fade: at a third, paving in the sun and in the
    /// shade nearly merged.
    pub const SHADE_SHARE: f32 = 0.22;
    /// Or until the sky's light is as strong as an `ambient_brightness`
    /// of this, whichever comes first: there a dark wall shows its
    /// boards, and more only turns the dark parts milky.
    pub const SHADE_ENOUGH: f32 = 600.0;
    /// The day's rule passes into the whole lift as the sun sinks from
    /// the second altitude to the first (degrees).
    pub const SHADE_FULL_DEG: (f32, f32) = (2.0, 17.0);
    /// How far the lift takes the colour of all the light on open ground,
    /// sun and sky together, in place of the sky's alone: at 1 it leaves
    /// a sunlit colour's hue as it is. A blue lift paled warm sand.
    pub const SHADE_HUE: f32 = 0.85;
    /// That colour comes in over these altitudes of the sun: a dusk's
    /// shade is the sky's blue.
    pub const SHADE_HUE_DEG: (f32, f32) = (4.0, 9.0);
}

/// A region that is indoors (#2103): what is left of the light outside
/// behind its roof, by how much daylight its record lets in
/// (`crate::indoors`, whose header says why each is as it is).
pub mod indoors {
    /// What one sees through an opening - the sky, the horizon, the sun
    /// itself and its beam - is all there from this much daylight on, and
    /// goes out under it: a window shows a whole sky however little of it
    /// the room gets.
    pub const SEEN_FROM: f32 = 0.35;
    /// The room's own light with no daylight at all, as an
    /// `ambient_brightness`: enough to tell a wall from a door by, little
    /// enough that a lamp is what one sees by.
    pub const DARK: f32 = 180.0;
    /// The share of the sky's light on open ground, and of the sun's,
    /// that fills a hall of glass; less daylight, less of both.
    pub const SKY_IN: f32 = 0.5;
    pub const SUN_IN: f32 = 0.06;
    /// How a room's light falls with no window to say otherwise: a wall
    /// takes this much less of it than the floor, the ceiling twice
    /// that, and two walls that meet differ by twice the second, so
    /// that a corner is seen.
    pub const DOWNWARD: f32 = 0.32;
    pub const CORNER: f32 = 0.16;
    /// How far that turns to the sky's own way of falling, and how much
    /// of the sky a gloss mirrors, at a whole daylight.
    pub const SKY_SHAPE: f32 = 0.5;
    /// What a gloss mirrors of the room, as a share of the light in it:
    /// the walls are not white.
    pub const MIRRORED: f32 = 0.6;
    /// The air of a room is clearer than the land's: seen this many
    /// times as far, though no further than the second (m), or no haze
    /// would be left over the land outside.
    pub const CLEARER: f32 = 6.0;
    pub const CLEAREST_M: f32 = 2_500.0;
    /// The wind (m/s) that is left: a draught, no more than what blows
    /// outside.
    pub const DRAUGHT: f32 = 0.25;
    /// How loud the weather and the seeded wind are through a roof of
    /// glass; less daylight, quieter.
    pub const HEARD: f32 = 0.5;
    /// The lights that show from dusk to dawn are all on under the first
    /// daylight and left to the hour from the second.
    pub const LIGHTS: (f32, f32) = (0.15, 0.6);
}

pub mod weather;

/// Sky light (#1680): the environment map `sky_light` builds from the
/// sky every sky-lit camera carries.
pub mod sky_light {
    /// Texels on a side of each face of the diffuse map. The light a
    /// matte face receives changes slowly with its facing; 16 holds it.
    pub const DIFFUSE_SIZE: u32 = 16;
    /// Texels on a side of each face of the specular map's finest
    /// level; its mips halve down to one. The sky has no sharper edge
    /// than its haze at the horizon, which 32 holds to about 3 degrees.
    pub const SPECULAR_SIZE: u32 = 32;
    /// Directions sampled for the sky's spherical harmonics.
    pub const SH_SAMPLES: usize = 2048;
    /// The ground below the horizon, as a share of the horizon's light:
    /// what an eave or the underside of a branch is lit by.
    pub const GROUND_SHARE: f32 = 0.4;
    /// How far below the horizon (sine of the angle) the light fades
    /// from the horizon's to the ground's.
    pub const GROUND_FADE: f32 = 0.08;
    /// The air mass just above the horizon - the sky shader's own cap
    /// (`MAX_AIR_MASS` in `assets/shaders/sky_common.wesl`), so the map
    /// hazes the sky as the sky is drawn.
    pub const MAX_AIR_MASS: f32 = 1000.0;
    /// How much of the sky's hue the diffuse light keeps, `0` grey and
    /// `1` the sky's own: a saturated alien fog would otherwise flood
    /// every wall with it, as #1669 found for the ambient light.
    pub const DIFFUSE_SATURATION: f32 = 0.6;
    /// Below this luminance overhead (display units) the sky has no
    /// light to shape a room with, and the ambient level falls on every
    /// face alike.
    pub const MIN_UP_LUMINANCE: f32 = 1.0e-4;

    /// What the environment map gives the same surface of its light:
    /// what the specular lobe leaves of it (`Edss`), 0.95-0.98 for a
    /// rough dielectric (perceptual roughness 0.8 and up) and about 0.91
    /// at 0.5, where a mid-gloss face comes out a few percent under
    /// the old ambient. With the line above it is what keeps a room's
    /// `ambient_brightness` meaning what it meant - the map's diffuse
    /// would otherwise be twice as bright. Both are Bevy's formulas:
    /// re-check them when Bevy moves.
    pub const ENV_MAP_DIFFUSE: f32 = 0.97;
}

/// How far the ambient light leans from white toward the sky's own hue
/// (#1669): `0` keeps it white, `1` takes the sky's colour whole. See
/// `world_builder::compile::environment::sky_ambient_color`. Since #1680
/// it colours only the global ambient light - the item previews and the
/// render tool's tiles; a sky-lit camera takes the sky's light instead.
pub const AMBIENT_SKY_TINT: f32 = 0.4;
/// The ambient light's channels stay within these multiples of its
/// luminance, so a saturated sky tints the shade instead of flooding it
/// with one primary.
pub const AMBIENT_CHANNEL_RANGE: (f32, f32) = (0.35, 2.0);
