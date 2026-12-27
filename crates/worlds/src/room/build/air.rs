//! What hangs over a seeded world: its light, its weather, its ambient sound
//! and what drifts through its air.

use super::World;
use crate::pds::generator::{
    AnimationFrameMode, EmitterShape, Generator, GeneratorKind, ParticleBlendMode, ParticleParams,
    Placement, SimulationSpace, TextureFilter,
};
use crate::pds::room::{DefaultLanding, Environment};
use crate::pds::types::{Fp, Fp2, Fp3, Fp4, TransformData};

impl World<'_> {
    /// Fills the air with what its climate and its mood have in it.
    pub(super) fn strew_particles(&mut self) {
        let ambient_particles = crate::AmbientParticles::under(
            &self.scene,
            self.seeds.sky,
            self.climate.map(|climate| climate.kind),
        );
        // In a quiet world the air stands still.
        let busy = 0.4 + 1.2 * self.lively;
        // Seeded ambient particles: one biome-mood emitter (fireflies /
        // snow / embers / dust / mist) centred on spawn. Spec numbers
        // are pre-clamped to the particle sanitiser budget.
        let p = &ambient_particles;
        let particle_gen =
            Generator::from_kind(GeneratorKind::ParticleSystem(Box::new(ParticleParams {
                emitter_shape: EmitterShape::Box {
                    half_extents: Fp3(p.emitter_half_extents),
                },
                rate_per_second: Fp(p.rate_per_second * busy),
                burst_count: 0,
                max_particles: p.max_particles,
                looping: true,
                duration: Fp(10.0),
                lifetime_min: Fp(p.lifetime.0),
                lifetime_max: Fp(p.lifetime.1),
                speed_min: Fp(p.speed.0),
                speed_max: Fp(p.speed.1),
                gravity_multiplier: Fp(p.gravity_multiplier),
                acceleration: Fp3(p.acceleration),
                linear_drag: Fp(p.linear_drag),
                start_size: Fp(p.start_size),
                end_size: Fp(p.end_size),
                start_color: Fp4(p.start_color),
                end_color: Fp4(p.end_color),
                blend_mode: if p.additive {
                    ParticleBlendMode::Additive
                } else {
                    ParticleBlendMode::Alpha
                },
                billboard: true,
                simulation_space: SimulationSpace::World,
                inherit_velocity: Fp(0.0),
                collide_terrain: false,
                collide_water: false,
                collide_colliders: false,
                bounce: Fp(0.0),
                friction: Fp(0.0),
                seed: p.seed,
                texture: None,
                // Atlas dims are derived at compile time from the sprite's
                // variant grid, so the record leaves this `None`.
                texture_atlas: None,
                // Every mood sprite bakes a variant atlas; draw one per particle.
                frame_mode: AnimationFrameMode::RandomFrame,
                texture_filter: TextureFilter::default(),
                procedural_texture: p.sprite_texture(),
                fire: None,
            })));
        self.generators
            .insert("ambient_particles".to_string(), particle_gen);
        self.placements.push(Placement::Absolute {
            generator_ref: "ambient_particles".to_string(),
            transform: TransformData {
                translation: Fp3([0.0, p.emitter_y, 0.0]),
                ..TransformData::default()
            },
            snap_to_terrain: true,
            avoid_water: false,
            avoid_water_clearance: Fp(0.0),
            seed: None,
            params: Default::default(),
            size: Default::default(),
        });
    }

    /// The world's light and air, seen from `landing`.
    pub(super) fn environment(&self, landing: Option<&DefaultLanding>) -> Environment {
        let mut environment = environment_from_palette(&self.palette);
        apply_atmosphere_to_environment(&self.atmosphere, &mut environment);

        // Scene accent: a light, additive nudge so the room's surroundings
        // echo its artificial theme (e.g. cyberpunk magenta haze) and its
        // socio-political axes (escalation smokes the air red + hazy;
        // prosperity brightens / dims). The biome palette stays the primary
        // driver; a neutral, calm, mid-prosperity room is a no-op.
        // Particle-mood accents are applied inside the particles deriver;
        // this handles fog / sky / cloud tint, brightness and cloud haze.
        let accent = crate::ThemeAccent::for_scene(&self.scene);
        if !accent.is_noop() {
            let fog = environment.fog_color.0;
            let fog_adj = accent.adjust_rgb([fog[0], fog[1], fog[2]]);
            environment.fog_color = Fp4([fog_adj[0], fog_adj[1], fog_adj[2], fog[3]]);
            environment.sky_color = Fp3(accent.adjust_rgb(environment.sky_color.0));
            environment.cloud_color = Fp3(accent.adjust_rgb(environment.cloud_color.0));
            environment.cloud_cover = Fp((environment.cloud_cover.0 + accent.haze).clamp(0.0, 1.0));
        }

        match (self.hour, landing) {
            // The signature hour (#1769): the world stands at its mood's hour,
            // the key light falling across the way its landing looks. A night
            // theme's dark is its hour's - the moon, a night sky - rather than
            // a dimmed noon the hour would dim again.
            (Some(hour), Some(landing)) => {
                let facing =
                    crate::pds::room::spawn_facing(landing.yaw_deg.0) * bevy::math::Vec3::NEG_Z;
                hour.compose(bevy::math::Vec2::new(facing.x, facing.z), &mut environment);
            }
            // Theme nightfall: a nocturnal theme (cyberpunk neon) drops the sun
            // to a dim moonlight key and darkens the sky / fog / cloud so its
            // self-lit kit dominates. Runs *after* the accent so the result is
            // a dark magenta-blue night rather than dark-neutral. A daylight
            // theme has luminosity 1.0 and this is a no-op.
            _ => apply_nightfall(crate::theme_luminosity(self.scene.theme), &mut environment),
        }
        if let Some(climate) = self.climate {
            climate.apply(&mut environment);
        }

        // Colour grading (#1669): the theme's camera look, seeded into the
        // record like its light, so an owner who restyles the room restyles
        // this too.
        let grade = crate::theme_grading(self.scene.theme);
        environment.grade_temperature = Fp(grade.temperature);
        environment.grade_tint = Fp(grade.tint);
        environment.grade_saturation = Fp(grade.saturation);
        // Seed the room's ambient track from the same scene anchor that
        // drives palette / terrain / atmosphere. The deriver returns a
        // native `bevy_symbios_audio::SequenceRecipe`; we mirror it
        // into the DAG-CBOR-safe SovereignSequenceRecipe (structured
        // Fp-wrapped form, per #311). Conversion is infallible - the
        // structural walk just wraps each float in `Fp`. It is only the air;
        // what one could name sounds from where it is (`heard`, below).
        let ambient = crate::AmbientRecipe::from_scene_in(
            &self.scene,
            self.seeds.life,
            self.hour.map(|hour| hour.mood),
        );
        environment.ambient_audio =
            crate::pds::audio::SovereignAudioConfig::from_sequence(&ambient.recipe);
        environment
    }
}

/// Build an [`Environment`] whose colour fields are taken from a
/// DID-seeded [`crate::RoomPalette`]; every non-colour
/// field (cloud density, fog visibility, water normal scales, ...) is
/// preserved at its constant default. Later phases (atmosphere
/// derivers) will overwrite those non-colour fields too.
fn environment_from_palette(palette: &crate::RoomPalette) -> Environment {
    Environment {
        sun_color: Fp3(palette.sun_color),
        sky_color: Fp3(palette.sky_color),
        fog_color: Fp4(palette.fog_color),
        fog_extinction: Fp3(palette.fog_extinction),
        fog_inscattering: Fp3(palette.fog_inscattering),
        fog_sun_color: Fp4(palette.fog_sun_color),
        water_scatter_color: Fp3(palette.water_scatter),
        cloud_color: Fp3(palette.cloud_sunlit),
        cloud_shadow_color: Fp3(palette.cloud_shadow),
        ..Environment::default()
    }
}

/// Project the room-global [`crate::Atmosphere`]
/// onto an [`Environment`]. Colours are already set from the palette
/// (sun_color, sky_color, fog_color, cloud_color, etc.); this pass
/// fills in everything else - sun position, illuminance, ambient,
/// fog visibility, cloud cover / softness / motion, and the global
/// water normal-map / glitter knobs.
fn apply_atmosphere_to_environment(src: &crate::Atmosphere, env: &mut Environment) {
    env.sun_position = Fp3(src.sun_position);
    env.sun_illuminance = Fp(src.sun_illuminance);
    env.ambient_brightness = Fp(src.ambient_brightness);
    env.fog_visibility = Fp(src.fog_visibility);
    env.fog_sun_exponent = Fp(src.fog_sun_exponent);
    env.water_normal_scale_near = Fp(src.water_normal_scale_near);
    env.water_normal_scale_far = Fp(src.water_normal_scale_far);
    env.water_sun_glitter = Fp(src.water_sun_glitter);
    env.water_shore_foam_width = Fp(src.shore_foam_width);
    env.cloud_cover = Fp(src.cloud_cover);
    env.cloud_density = Fp(src.cloud_density);
    env.cloud_softness = Fp(src.cloud_softness);
    env.cloud_speed = Fp(src.cloud_speed);
    env.cloud_scale = Fp(src.cloud_scale);
    env.cloud_height = Fp(src.cloud_height);
    env.cloud_wind_dir = Fp2(src.cloud_wind_dir);
}

/// Darken an [`Environment`] toward night by a theme's `luminosity`
/// (see [`crate::theme_luminosity`]). `1.0` is a perfect
/// no-op - full daylight, every non-nocturnal theme; below `1.0` it scales
/// the directional sun down hard and the ambient + sky / fog / cloud colour
/// down more gently so a self-lit theme (neon) reads as the dominant light
/// after dusk.
///
/// The directional key takes the raw multiply (a dim moonlight sun), while
/// ambient and the colour channels keep a generous floor - the look we
/// want is a deep magenta-blue night the player can still navigate, not a
/// power cut that collapses distant terrain into a black void.
pub(super) fn apply_nightfall(luminosity: f32, env: &mut Environment) {
    let l = luminosity.clamp(0.0, 1.0);
    if (l - 1.0).abs() < f32::EPSILON {
        return; // full daylight - identity for every daylight theme
    }
    // Directional sun: scaled straight down to a moonlight key.
    env.sun_illuminance = Fp(env.sun_illuminance.0 * l);
    // Ambient + colour: floored well above the raw multiply so shape and
    // distance stay readable under the dim sun (l=0.12 → ~0.38 here).
    let floor = 0.3 + 0.7 * l;
    let darken3 = |c: Fp3| Fp3([c.0[0] * floor, c.0[1] * floor, c.0[2] * floor]);
    env.ambient_brightness = Fp(env.ambient_brightness.0 * floor);
    env.sky_color = darken3(env.sky_color);
    env.cloud_color = darken3(env.cloud_color);
    env.cloud_shadow_color = darken3(env.cloud_shadow_color);
    let fog = env.fog_color.0;
    env.fog_color = Fp4([fog[0] * floor, fog[1] * floor, fog[2] * floor, fog[3]]);
}
