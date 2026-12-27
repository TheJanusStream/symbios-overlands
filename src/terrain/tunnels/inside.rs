//! What being in a tunnel does to who is in it, beside standing on its floor
//! (#2122): the sky's light does not reach them, and what falls and blows
//! outside is heard from afar.
//!
//! The walls carry their own daylight. A body and a lamp post do not: the
//! game lights everything by one whole sky, so whoever walked into the dark
//! stood there as bright as on the meadow. So the sky's share of the light
//! goes down for the eye that is in there, and comes back as it comes out.
//! The sun is left alone, for the hill shadows it.

use bevy::light::EnvironmentMapLight;
use bevy::prelude::*;

use crate::terrain::FinishedHeightMap;

/// The share of the sky's light left for an eye where no day gets.
const DARK: f32 = 0.5;
/// The share of the weather's noise heard there.
const HUSHED: f32 = 0.12;
/// How long (s) the eye takes to follow.
const FOLLOWS: f32 = 0.35;

/// How much of the day gets to where the world's camera is: 1 on the land,
/// and under it unless that is in a tunnel.
#[derive(Resource, Clone, Copy, Debug, PartialEq)]
pub(crate) struct DayAtTheEye(f32);

impl Default for DayAtTheEye {
    fn default() -> Self {
        Self(1.0)
    }
}

impl DayAtTheEye {
    /// How much of what sounds outside is heard, 0 to 1.
    pub(crate) fn heard(self) -> f32 {
        HUSHED + (1.0 - HUSHED) * self.0
    }

    fn sky(self) -> f32 {
        DARK + (1.0 - DARK) * self.0
    }
}

/// Follow the camera in and out.
fn look_at_the_day(
    time: Res<Time>,
    ground: Option<Res<FinishedHeightMap>>,
    camera: Query<&GlobalTransform, crate::camera::IsWorldCamera>,
    mut day: ResMut<DayAtTheEye>,
    mut was_at: Local<Option<Vec3>>,
) {
    let tunnels = ground
        .as_deref()
        .filter(|ground| ground.tunnels().is_some());
    let eye = camera.iter().next().map(GlobalTransform::translation);
    let light = tunnels
        .zip(eye)
        .and_then(|(ground, eye)| ground.in_tunnel(eye))
        .map_or(1.0, |inside| inside.daylight);
    // Set down somewhere else, it is there at once.
    let leapt = match (*was_at, eye) {
        (Some(was), Some(eye)) => was.distance(eye) > 12.0,
        _ => true,
    };
    *was_at = eye;
    let share = if leapt {
        1.0
    } else {
        1.0 - (-time.delta_secs() / FOLLOWS).exp()
    };
    let mut now = day.0 + (light - day.0) * share;
    if (now - light).abs() < 0.004 {
        now = light;
    }
    day.set_if_neq(DayAtTheEye(now));
}

/// Give the world's camera as much of the sky's light as gets to it.
fn dim_the_sky(
    day: Res<DayAtTheEye>,
    mut cameras: Query<
        &mut EnvironmentMapLight,
        (With<crate::sky_light::SkyLit>, crate::camera::IsWorldCamera),
    >,
) {
    let wanted = crate::sky_light::intensity() * day.sky();
    for mut light in &mut cameras {
        if (light.intensity - wanted).abs() > wanted * 1e-4 {
            light.intensity = wanted;
        }
    }
}

/// In the game and in the drawing tool alike.
pub(crate) fn register(app: &mut App) {
    app.init_resource::<DayAtTheEye>().add_systems(
        Update,
        (
            look_at_the_day,
            dim_the_sky.after(crate::sky_light::update_sky_light),
        )
            .chain(),
    );
}
