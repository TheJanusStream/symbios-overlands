//! Who is in a room stands in its light (#2174): every body is told how much of
//! the sky's light gets to where it is ([`super::daylight`]), and its skin, its
//! hair and its clothes take that much of it ([`bevy_symbios_avatar::daylight`]).
//! The walls and the floor read the map for themselves, each point of them; a
//! body has one light all over, its chest's.

use bevy::prelude::*;
use bevy_symbios_avatar::{AvatarJoints, BodyDaylight};

use super::GroundCover;
use super::daylight::DaylightJob;
use super::eyes::daylight_at;
use crate::config::terrain::daylight as cfg;
use crate::weathered::WorldWeather;

/// What is left of the sky's light by `light` of the daylight where a place with
/// none lacks `dims` of it, as the parts have it (`weathered.wesl`).
fn left(light: f32, dims: f32) -> f32 {
    1.0 - dims * (1.0 - light.clamp(0.0, 1.0))
}

/// Tell every body its light: it follows over a moment, as a body comes through a
/// door bit by bit and the map is a texel a metre. Who is set down somewhere
/// stands in the light of that place at once.
pub(super) fn light_the_bodies(
    mut commands: Commands,
    cover: Res<GroundCover>,
    job: Res<DaylightJob>,
    weather: Option<Res<WorldWeather>>,
    time: Res<Time>,
    mut bodies: Query<(Entity, &GlobalTransform, Option<&mut BodyDaylight>), With<AvatarJoints>>,
) {
    // Without weather nothing has said how dark a room is.
    let dims = weather.map_or(0.0, |weather| weather.uniforms.dims);
    let gone = 1.0 - (-time.delta_secs() / cfg::BODY_TAKES_S).exp();
    for (body, at, had) in &mut bodies {
        let chest = at.translation() + Vec3::Y * cfg::CHEST_M;
        // In a wall there is nothing to tell.
        let Some(light) = daylight_at(&cover, chest) else {
            continue;
        };
        let wanted = left(light, dims);
        let Some(mut had) = had else {
            commands.entity(body).try_insert(BodyDaylight(wanted));
            continue;
        };
        let off = wanted - had.0;
        if off == 0.0 {
            continue;
        }
        had.0 = if !job.tells() || off.abs() < 0.004 {
            wanted
        } else {
            had.0 + off * gone
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ground_cover::{CoverMask, GroundFrame, ShelterMap};

    /// A game with a roof 3 m up over a square of 8 m in the middle of its land,
    /// where `light` of the daylight gets in.
    fn a_room(light: f32) -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<DaylightJob>()
            .init_resource::<WorldWeather>()
            .add_systems(Update, light_the_bodies);
        let frame = GroundFrame::of(&bevy_symbios_ground::HeightMap::new(33, 33, 1.0));
        let (texels, texel) = (frame.cover_texels as usize, frame.cover_texel());
        let origin = Vec2::splat(-frame.half);
        let mut shelter_map = ShelterMap::open(texels, texel, origin);
        let roof = [[-4.0, -4.0], [4.0, -4.0], [4.0, 4.0], [-4.0, 4.0]].map(Vec2::from);
        shelter_map.raise(&roof, &|_| 3.0, 2.8, false);
        app.insert_resource(GroundCover {
            frame,
            height: Handle::default(),
            weights: None,
            maxima: None,
            cover: Handle::default(),
            mask: CoverMask::open(texels, texel, origin),
            built: CoverMask::open(texels, texel, origin),
            shelter: Handle::default(),
            daylight: vec![light; texels * texels],
            shelter_map,
            weight_layer: None,
            lakes: None,
            revision: 0,
        });
        app.world_mut().resource_mut::<WorldWeather>().uniforms.dims = cfg::DIMS;
        app
    }

    fn stand(app: &mut App, at: [f32; 3]) -> Entity {
        app.world_mut()
            .spawn((
                AvatarJoints(Vec::new()),
                GlobalTransform::from_translation(Vec3::from(at)),
            ))
            .id()
    }

    fn light_of(app: &App, body: Entity) -> Option<f32> {
        app.world().get::<BodyDaylight>(body).map(|light| light.0)
    }

    #[test]
    fn who_is_in_a_room_stands_in_its_light() {
        let mut app = a_room(0.25);
        let inside = stand(&mut app, [0.5, 0.0, 0.5]);
        let street = stand(&mut app, [9.0, 0.0, 0.5]);
        let roof = stand(&mut app, [0.5, 3.0, 0.5]);
        app.update();
        let room = 1.0 - cfg::DIMS * 0.75;
        assert!((light_of(&app, inside).expect("told") - room).abs() < 1e-6);
        assert_eq!(light_of(&app, street), Some(1.0));
        assert_eq!(light_of(&app, roof), Some(1.0));

        // Out into the street, and a region that is indoors dims nobody.
        let out = GlobalTransform::from_translation(Vec3::new(9.0, 0.0, 0.5));
        app.world_mut().entity_mut(inside).insert(out);
        app.update();
        assert_eq!(light_of(&app, inside), Some(1.0));
        let other = stand(&mut app, [0.5, 0.0, 0.5]);
        app.world_mut().resource_mut::<WorldWeather>().uniforms.dims = 0.0;
        app.update();
        assert_eq!(light_of(&app, other), Some(1.0));
    }

    #[test]
    fn in_a_wall_a_body_keeps_the_light_it_had() {
        let mut app = a_room(super::super::daylight::CLOSED);
        let body = stand(&mut app, [0.5, 0.0, 0.5]);
        app.update();
        assert_eq!(light_of(&app, body), None);
        app.world_mut().entity_mut(body).insert(BodyDaylight(0.4));
        app.update();
        assert_eq!(light_of(&app, body), Some(0.4));
    }
}
