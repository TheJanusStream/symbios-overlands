//! Seeded atmosphere derivers: water dynamics, clouds, sun, fog.
//!
//! Sits in the slot between the palette deriver (already coloured
//! every channel) and the consumer record fields. Reads
//! [`SceneCharacter`] for archetype biases - alpine pulls the sky
//! clear, volcanic hazes the fog, archipelago/coastal make water
//! choppier - and writes its outputs into [`WaterDynamics`] (per-
//! volume) and [`Atmosphere`] (room-global) for the wiring layer to
//! drop onto the PDS record.
//!
//! Sun position is sampled in spherical coordinates: altitude is
//! pulled toward the horizon by `time_of_day_bias`, azimuth is fully
//! random. Cartesian conversion (radius × spherical → world XYZ) is
//! straight trigonometry - see [`spherical_to_world`]. A world on its own
//! terrain is derived at noon (the bias zeroed), and its signature hour
//! then sets the noon sun's height and bearing (#1769, [`super::hour`]).

use rand_chacha::ChaCha8Rng;
use rand_chacha::rand_core::SeedableRng;

use crate::seeded::scene::{BiomeArchetype, LandformArchetype, SceneCharacter, range_f32};

/// Sub-stream salt distinct from palette / terrain / textures.
const ATMOSPHERE_STREAM_SALT: u64 = 0xA1A2_A3A4_A5A6_A7A8;

/// How far one sees in a seeded world, against its biome's band (#2089): the
/// haze is drawn as bright as the sky it lies under, and at the bands' own
/// distances that light covered the middle of the first view. At twice the
/// bands a town seen from a hill, or the castle over it, was more haze than
/// town: three hundred metres off, four fifths of the picture.
const SIGHT: f32 = 4.0;

/// Per-volume water dynamics - apply to a [`crate::pds::WaterSurface`].
#[derive(Clone, Copy, Debug)]
pub struct WaterDynamics {
    pub wave_direction: [f32; 2],
    pub wave_scale: f32,
    pub wave_speed: f32,
    pub wave_choppiness: f32,
    pub foam_amount: f32,
    pub roughness: f32,
    /// Avatar-wake amplitude multiplier (`WaterSurface::wake_strength`).
    /// Sampled positive on every fresh room - earlier defaults left this
    /// at 0 (channel disabled) so a freshly-seeded pond stayed glassy
    /// when an avatar walked into it. The seeded range sits below the
    /// sanitiser's `MAX_WATER_WAKE_STRENGTH = 5.0` cap so values still
    /// pass through `sanitize_water` unchanged.
    pub wake_strength: f32,
    /// Metres between consecutive ripple peaks on a wake.
    pub wake_ripple_wavelength: f32,
    /// 1/e decay radius for one wake-sample's contribution, in metres.
    pub wake_decay_radius: f32,
}

impl WaterDynamics {
    pub fn from_scene(scene: &SceneCharacter, room_seed: u64) -> Self {
        let mut rng = ChaCha8Rng::seed_from_u64(room_seed ^ ATMOSPHERE_STREAM_SALT ^ 0xAB17);
        derive_water(scene, &mut rng)
    }
}

/// Room-global atmosphere - applies to a [`crate::pds::Environment`].
/// Per-volume water dynamics live separately on [`WaterDynamics`]; the
/// `water_normal_scale_*` and `water_sun_glitter` knobs here are
/// scene-wide, not per-puddle.
#[derive(Clone, Copy, Debug)]
pub struct Atmosphere {
    pub sun_position: [f32; 3],
    pub sun_illuminance: f32,
    pub ambient_brightness: f32,

    pub fog_visibility: f32,
    pub fog_sun_exponent: f32,

    pub water_normal_scale_near: f32,
    pub water_normal_scale_far: f32,
    pub water_sun_glitter: f32,
    /// Shore-foam width in metres (`Environment::water_shore_foam_width`).
    /// `0` reads as a calm pond with no surf band; ~8 reads as a
    /// dramatic surf line. Sampled uniformly across the slider envelope.
    pub shore_foam_width: f32,

    pub cloud_cover: f32,
    pub cloud_density: f32,
    pub cloud_softness: f32,
    pub cloud_speed: f32,
    pub cloud_scale: f32,
    pub cloud_height: f32,
    pub cloud_wind_dir: [f32; 2],
}

impl Atmosphere {
    pub fn from_scene(scene: &SceneCharacter, room_seed: u64) -> Self {
        let mut rng = ChaCha8Rng::seed_from_u64(room_seed ^ ATMOSPHERE_STREAM_SALT);
        derive_atmosphere(scene, &mut rng)
    }
}

// ---------------------------------------------------------------------------
// Water deriver
// ---------------------------------------------------------------------------

fn derive_water(scene: &SceneCharacter, rng: &mut ChaCha8Rng) -> WaterDynamics {
    // Landform decides how lively the water reads: archipelago and
    // coastal rooms get more chop / faster speed, alpine and tundra
    // calm down. Wave-scale (amplitude) is held inside 0.01..0.10
    // across every landform - anything taller reads as ocean swells
    // breaking through the surface plane on these compact rooms.
    // Landform shifts each band within the 0.01..0.10 envelope so
    // archipelago still reads choppier than mesa.
    let (chop_lo, chop_hi, speed_lo, speed_hi, scale_lo, scale_hi) = match scene.landform {
        LandformArchetype::Archipelago => (0.30, 0.55, 0.9, 1.5, 0.05, 0.10),
        LandformArchetype::Valleys => (0.20, 0.40, 0.8, 1.3, 0.02, 0.07),
        LandformArchetype::Rolling => (0.15, 0.35, 0.6, 1.1, 0.01, 0.05),
        LandformArchetype::Craggy => (0.25, 0.50, 0.8, 1.4, 0.03, 0.08),
        LandformArchetype::Mesa => (0.15, 0.35, 0.7, 1.2, 0.01, 0.05),
    };
    // Cold and wetland biomes settle the water; coasts liven it.
    let (chop_lo, chop_hi, speed_lo, speed_hi) = match scene.biome {
        BiomeArchetype::Alpine
        | BiomeArchetype::Tundra
        | BiomeArchetype::Glacial
        | BiomeArchetype::Wetland => {
            // Still ponds, glacial meltpools, peat bogs: barely a ripple.
            (chop_lo * 0.6, chop_hi * 0.7, speed_lo * 0.7, speed_hi * 0.8)
        }
        BiomeArchetype::Coastal => (
            (chop_lo + 0.05_f32).min(0.6),
            (chop_hi + 0.10_f32).min(0.6),
            speed_lo,
            (speed_hi + 0.2_f32).min(1.8),
        ),
        _ => (chop_lo, chop_hi, speed_lo, speed_hi),
    };

    let wave_dir_x = range_f32(rng, -1.0, 1.0);
    let wave_dir_z = range_f32(rng, -1.0, 1.0);
    // Avoid the zero vector - sanitise would clamp it, but skipping
    // the dead band here keeps the visible output well-distributed.
    let wave_direction = if wave_dir_x * wave_dir_x + wave_dir_z * wave_dir_z < 0.05 {
        [1.0, 0.3]
    } else {
        [wave_dir_x, wave_dir_z]
    };

    WaterDynamics {
        wave_direction,
        wave_scale: range_f32(rng, scale_lo, scale_hi),
        wave_speed: range_f32(rng, speed_lo, speed_hi),
        wave_choppiness: range_f32(rng, chop_lo, chop_hi),
        foam_amount: range_f32(rng, 0.15, 0.40),
        roughness: range_f32(rng, 0.10, 0.18),
        // Avatar-wake channel: seeded on by default so a fresh pond
        // already responds when an avatar steps in. Ranges sit
        // comfortably below `MAX_WATER_WAKE_*` so the sanitiser is a
        // pass-through.
        wake_strength: range_f32(rng, 0.2, 1.1),
        wake_ripple_wavelength: range_f32(rng, 3.0, 6.0),
        wake_decay_radius: range_f32(rng, 2.0, 7.0),
    }
}

// ---------------------------------------------------------------------------
// Atmosphere deriver
// ---------------------------------------------------------------------------

fn derive_atmosphere(scene: &SceneCharacter, rng: &mut ChaCha8Rng) -> Atmosphere {
    // -- Sun position (spherical → Cartesian) -------------------------------
    // Altitude is pulled toward the horizon by `time_of_day_bias`: at
    // `±1` we hover around 20° elevation (dawn / dusk), at `0` we're
    // near 60° (high sun). Azimuth is uniformly random.
    let tod = scene.time_of_day_bias.abs(); // proximity to horizon, 0..1
    let altitude_deg = lerp(60.0, 18.0, tod) + range_f32(rng, -8.0, 8.0);
    let azimuth_deg = range_f32(rng, 0.0, 360.0);
    let sun_position = spherical_to_world(
        altitude_deg,
        azimuth_deg,
        crate::pds::room::SEEDED_SUN_DISTANCE,
    );

    // -- Clouds -------------------------------------------------------------
    // Sampled before the illuminance block because cover feeds it: an
    // overcast room reads dimmer. Biome biases cover; tundra/alpine
    // overcast more, arid clearer.
    let (cover_lo, cover_hi) = match scene.biome {
        BiomeArchetype::Tundra | BiomeArchetype::Alpine | BiomeArchetype::Boreal => (0.45, 0.75),
        // Low cloud / fog sits over standing-water wetlands.
        BiomeArchetype::Glacial | BiomeArchetype::Wetland => (0.40, 0.70),
        BiomeArchetype::Arid | BiomeArchetype::Badlands => (0.10, 0.35),
        // Big dry sky with a few drifting clouds.
        BiomeArchetype::Savanna => (0.15, 0.45),
        BiomeArchetype::Volcanic => (0.30, 0.60),
        _ => (0.25, 0.60),
    };
    let cloud_cover = range_f32(rng, cover_lo, cover_hi);
    let cloud_density = range_f32(rng, 0.60, 0.95);
    let cloud_softness = range_f32(rng, 0.10, 0.28);
    let cloud_speed = range_f32(rng, 1.5, 8.0);
    let cloud_scale = range_f32(rng, 180.0, 460.0);
    let cloud_height = range_f32(rng, 180.0, 380.0);
    let wd_x = range_f32(rng, -1.0, 1.0);
    let wd_z = range_f32(rng, -1.0, 1.0);
    let cloud_wind_dir = if wd_x * wd_x + wd_z * wd_z < 0.05 {
        [1.0, 0.3]
    } else {
        [wd_x, wd_z]
    };

    // -- Sun illuminance + ambient -----------------------------------------
    // Time of day sets the base level; cloud cover then dims it - the
    // direct sun loses far more than the diffuse ambient does (overcast
    // light is dim but flat, not dark).
    let sun_base = lerp(20_000.0, 9_000.0, tod) + range_f32(rng, -1_500.0, 1_500.0);
    let sun_illuminance = sun_base * (1.0 - 0.45 * cloud_cover);
    let ambient_base = lerp(450.0, 250.0, tod) + range_f32(rng, -50.0, 50.0);
    let ambient_brightness = ambient_base * (1.0 - 0.15 * cloud_cover);

    // -- Fog ----------------------------------------------------------------
    // Alpine = far-seeing, volcanic = hazy, coastal = humid mid-distance:
    // the biomes against each other, all of them [`SIGHT`] times as far.
    let (vis_lo, vis_hi) = match scene.biome {
        BiomeArchetype::Alpine | BiomeArchetype::Glacial => (400.0, 600.0),
        BiomeArchetype::Tundra => (350.0, 550.0),
        BiomeArchetype::Lush | BiomeArchetype::TemperateForest | BiomeArchetype::Boreal => {
            (300.0, 450.0)
        }
        BiomeArchetype::Coastal => (250.0, 400.0),
        BiomeArchetype::Arid | BiomeArchetype::Savanna | BiomeArchetype::Badlands => (300.0, 500.0),
        // Humid haze (jungle) and standing-water fog (wetland) close in
        // the view almost as hard as volcanic smoke.
        BiomeArchetype::Jungle | BiomeArchetype::Wetland => (200.0, 360.0),
        BiomeArchetype::Volcanic => (180.0, 320.0),
        BiomeArchetype::Meadow => (350.0, 520.0),
    };
    let fog_visibility = range_f32(rng, vis_lo, vis_hi) * SIGHT;
    // A horizon-hugging sun throws a broader glow lobe than a high one:
    // lower exponent = wider glow, so scale the sampled exponent down as
    // the sun drops toward the horizon.
    let fog_sun_exponent = (range_f32(rng, 50.0, 150.0) * (1.0 - 0.3 * tod)).max(35.0);

    // -- Water-global -------------------------------------------------------
    let water_normal_scale_near = range_f32(rng, 0.55, 1.20);
    let water_normal_scale_far = range_f32(rng, 0.05, 0.14);
    let water_sun_glitter = range_f32(rng, 1.2, 2.8);
    // Shoreline foam: uniformly sampled across the slider envelope so
    // some rooms read as calm ponds (≈0) while others get a dramatic
    // surf band (≈8 m).
    let shore_foam_width = range_f32(rng, 0.0, 8.0);

    Atmosphere {
        sun_position,
        sun_illuminance,
        ambient_brightness,
        fog_visibility,
        fog_sun_exponent,
        water_normal_scale_near,
        water_normal_scale_far,
        water_sun_glitter,
        shore_foam_width,
        cloud_cover,
        cloud_density,
        cloud_softness,
        cloud_speed,
        cloud_scale,
        cloud_height,
        cloud_wind_dir,
    }
}

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t.clamp(0.0, 1.0)
}

/// Spherical → world Cartesian. `altitude_deg` is the angle above the
/// horizon (0° at horizon, 90° at zenith); `azimuth_deg` rotates
/// around the Y axis (0° → +X). Returns a point at `radius` distance
/// from the origin, suitable as the eye for a `looking_at(origin)`
/// directional light transform. The record's own convention
/// ([`crate::pds::room::sun_position_at`]), which the Environment panel's
/// sun sliders read back (#1669).
fn spherical_to_world(altitude_deg: f32, azimuth_deg: f32, radius: f32) -> [f32; 3] {
    crate::pds::room::sun_position_at(altitude_deg, azimuth_deg, radius)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deterministic() {
        let scene = SceneCharacter::for_seed(42);
        let a = Atmosphere::from_scene(&scene, 42);
        let b = Atmosphere::from_scene(&scene, 42);
        assert_eq!(a.cloud_cover, b.cloud_cover);
        assert_eq!(a.sun_position, b.sun_position);
        assert_eq!(a.fog_visibility, b.fog_visibility);
    }

    #[test]
    fn water_finite_across_landforms() {
        for landform in LandformArchetype::ALL {
            for biome in BiomeArchetype::ALL {
                for s in 0u64..3 {
                    let mut scene = SceneCharacter::for_seed(s);
                    scene.landform = landform;
                    scene.biome = biome;
                    let w = WaterDynamics::from_scene(&scene, s);
                    assert!(w.wave_scale.is_finite() && w.wave_scale > 0.0);
                    assert!(w.wave_speed.is_finite() && w.wave_speed > 0.0);
                    assert!(
                        w.wave_choppiness.is_finite() && (0.0..=1.0).contains(&w.wave_choppiness)
                    );
                    assert!(w.foam_amount.is_finite() && (0.0..=1.0).contains(&w.foam_amount));
                    assert!(w.roughness.is_finite() && (0.0..=1.0).contains(&w.roughness));
                    let mag = w.wave_direction[0].powi(2) + w.wave_direction[1].powi(2);
                    assert!(mag > 0.0, "wave_direction collapsed to zero: {w:?}");
                }
            }
        }
    }

    #[test]
    fn atmosphere_finite_across_biomes() {
        for biome in BiomeArchetype::ALL {
            for s in 0u64..3 {
                let mut scene = SceneCharacter::for_seed(s);
                scene.biome = biome;
                let a = Atmosphere::from_scene(&scene, s);
                assert!(a.sun_illuminance > 0.0);
                assert!(a.ambient_brightness > 0.0);
                assert!(a.fog_visibility > 0.0);
                assert!((35.0..=150.0).contains(&a.fog_sun_exponent));
                assert!((0.0..=1.0).contains(&a.cloud_cover));
                assert!((0.0..=1.0).contains(&a.cloud_density));
                assert!(a.cloud_height > 0.0);
                assert!(a.cloud_scale > 0.0);
                let sp = a.sun_position;
                let mag = sp[0].powi(2) + sp[1].powi(2) + sp[2].powi(2);
                assert!(mag > 1.0, "sun_position degenerate: {sp:?}");
            }
        }
    }

    /// Cloud cover feeds the illuminance: overcast biomes (tundra) read
    /// dimmer than clear ones (arid), and the direct sun loses
    /// proportionally more than the diffuse ambient - overcast light is
    /// dim but flat, not dark. Per-seed the RNG stream is identical for
    /// both biomes (cover bands change bounds, not draw count), so the
    /// difference is purely the coupling.
    #[test]
    fn overcast_dims_sun_more_than_ambient() {
        let mut arid_sun = 0.0;
        let mut arid_amb = 0.0;
        let mut tundra_sun = 0.0;
        let mut tundra_amb = 0.0;
        for s in 0u64..32 {
            let mut scene = SceneCharacter::for_seed(s);
            scene.biome = BiomeArchetype::Arid;
            let a = Atmosphere::from_scene(&scene, s);
            arid_sun += a.sun_illuminance;
            arid_amb += a.ambient_brightness;

            scene.biome = BiomeArchetype::Tundra;
            let t = Atmosphere::from_scene(&scene, s);
            tundra_sun += t.sun_illuminance;
            tundra_amb += t.ambient_brightness;
        }
        assert!(
            tundra_sun < arid_sun,
            "overcast tundra sun {tundra_sun} should be dimmer than clear arid {arid_sun}"
        );
        assert!(
            tundra_amb < arid_amb,
            "overcast tundra ambient {tundra_amb} should be dimmer than clear arid {arid_amb}"
        );
        let sun_drop = (arid_sun - tundra_sun) / arid_sun;
        let amb_drop = (arid_amb - tundra_amb) / arid_amb;
        assert!(
            sun_drop > amb_drop,
            "direct sun should dim more than ambient (sun {sun_drop} vs ambient {amb_drop})"
        );
    }

    #[test]
    fn spherical_unit_vector_check() {
        // Altitude 90° = straight up.
        let p = spherical_to_world(90.0, 0.0, 10.0);
        assert!(p[0].abs() < 1e-4);
        assert!((p[1] - 10.0).abs() < 1e-3);
        assert!(p[2].abs() < 1e-4);

        // Altitude 0°, azimuth 0° = +X horizon.
        let p = spherical_to_world(0.0, 0.0, 10.0);
        assert!((p[0] - 10.0).abs() < 1e-3);
        assert!(p[1].abs() < 1e-4);
        assert!(p[2].abs() < 1e-4);
    }
}
