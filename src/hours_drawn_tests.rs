//! The hours of a day as the sky draws them: `time_of_day` says how each hour is lit, `sky` and `sky_light` what is
//! drawn of it.

use bevy::prelude::*;

use crate::pds::room::sun_position_at;
use crate::pds::{Environment, Fp3};
use crate::time_of_day::{environment_at, noon_toward, sun_toward};

/// A room whose noon sun stands at `altitude` degrees.
fn room(altitude: f32) -> Environment {
    Environment {
        sun_position: Fp3(sun_position_at(altitude, 30.0, 75.0)),
        ..Environment::default()
    }
}

fn altitude(v: Vec3) -> f32 {
    v.y.asin().to_degrees()
}

/// By night the sky is dark enough for the stars, and by day it is not.
#[test]
fn the_stars_stand_in_a_midnight_sky() {
    let env = room(50.0);
    let sky = crate::sky::sky_uniforms(&environment_at(&env, 0.0).env);
    assert!(sky.look.z > 0.5, "the stars: {}", sky.look.z);
    let noon = crate::sky::sky_uniforms(&environment_at(&env, 12.0).env);
    assert!(noon.look.z < 0.1, "{}", noon.look);
}

/// No hour leaves the shade black (#2089): what stands in it - a wall, a
/// path, a face, as a dark matte surface that sends back an eighth of the
/// light - is drawn above these levels of 255, through the tone curve, by the
/// sky's light alone, lifted as `sky_light::shade_fill` lifts it. Before, a
/// wall at three in the afternoon drew at about 40 and a night's at 15.
#[test]
fn no_hour_leaves_the_shade_black() {
    use crate::basis::light::BEVY_AMBIENT_DIFFUSE;
    let env = room(55.0);
    for quarter in 0..96 {
        let hour = quarter as f32 / 4.0;
        let at = environment_at(&env, hour);
        let drawn = crate::drawn_environment::DrawnEnvironment {
            env: at.env,
            hour: Some(hour),
            moon: Some(at.moon),
            ..Default::default()
        };
        let light = drawn.env.ambient_brightness.0
            * crate::sky_light::shade_fill(&drawn)
            * bevy::camera::Exposure::default().exposure()
            * BEVY_AMBIENT_DIFFUSE;
        // The tone curve the cameras draw through, for a grey.
        let drawn = 0.97 * (1.0 - (-light / 8.0).exp());
        let level = Color::linear_rgb(drawn, drawn, drawn).to_srgba().red * 255.0;
        let up = altitude(sun_toward(noon_toward(&env), hour));
        let floor = if up > 25.0 { 48.0 } else { 35.0 };
        assert!(
            level > floor,
            "{hour}: {level:.0} of 255, the sun at {up:.0}"
        );
    }
}
