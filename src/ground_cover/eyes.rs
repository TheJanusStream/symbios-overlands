//! An eye gets used to the dark of a room (#2174): under a roof the picture
//! is opened up by what its daylight lacks there ([`super::daylight`]), and
//! closed down again in the open. A room is dim from the street, one sees
//! one's way in it all the same, its fire and its lamps light it, and the day
//! in its windows is as bright as it is from indoors.
//!
//! By night nothing is opened: an eye that comes in from the dark is used to
//! it.

use bevy::prelude::*;
use bevy::render::view::ColorGrading;

use super::GroundCover;
use super::daylight::{CLOSED, DaylightJob};
use crate::camera::IsWorldCamera;
use crate::config::terrain::daylight as cfg;
use crate::config::terrain::ground_cover::SHELTER_CLEARANCE;
use crate::crossing::see_through::Elsewhere;
use crate::drawn_environment::DrawnEnvironment;

/// A step no walk makes in a frame (m): the picture is another one.
const ELSEWHERE_M: f32 = 4.0;

/// What the eye is used to.
#[derive(Default)]
pub(super) struct Eyes {
    at: Vec3,
    /// How far the picture is opened up, and is to be (stops).
    stops: f32,
    wanted: f32,
}

impl Eyes {
    /// The next frame, `dt` seconds on, for an eye at `at` that has `light` of
    /// the daylight - `None` where there is nothing to tell - when the sun is
    /// up by `day`. `at_once` where there was no frame before it.
    fn step(&mut self, at: Vec3, light: Option<f32>, day: f32, dt: f32, at_once: bool) -> f32 {
        if let Some(light) = light {
            self.wanted = cfg::EYE_STOPS * (1.0 - light.clamp(0.0, 1.0)) * day.clamp(0.0, 1.0);
        }
        let jumped = at.distance_squared(self.at) > ELSEWHERE_M * ELSEWHERE_M;
        self.at = at;
        // It takes longer to open than to shut.
        let takes = if self.wanted > self.stops {
            cfg::EYE_OPENS_S
        } else {
            cfg::EYE_SHUTS_S
        };
        let left = (-dt / takes).exp();
        self.stops = self.wanted + (self.stops - self.wanted) * left;
        if jumped || at_once || (self.stops - self.wanted).abs() < 0.005 {
            self.stops = self.wanted;
        }
        self.stops
    }
}

/// The daylight `at` a place: all of it under the open sky, `None` in a wall.
pub(super) fn daylight_at(cover: &GroundCover, at: Vec3) -> Option<f32> {
    let map = &cover.shelter_map;
    if map.part_top_at(at.xz()) < at.y + SHELTER_CLEARANCE {
        return Some(1.0);
    }
    let texel = ((at.xz() - map.origin()) / map.texel()).floor();
    let size = map.size();
    if texel.min_element() < 0.0 || texel.max_element() >= size as f32 {
        return Some(1.0);
    }
    let light = cover
        .daylight
        .get(texel.y as usize * size + texel.x as usize)?;
    (*light != CLOSED).then_some(*light)
}

/// Open the picture up, or close it down. What is drawn for that picture to
/// show - another region behind an opening, the sky in the water - comes into
/// it as it is and is opened up with the rest.
pub(super) fn get_used_to_the_light(
    cover: Option<Res<GroundCover>>,
    job: Res<DaylightJob>,
    drawn: Option<Res<DrawnEnvironment>>,
    time: Res<Time>,
    eye: Query<&GlobalTransform, IsWorldCamera>,
    mut pictures: Query<&mut ColorGrading, (With<DistanceFog>, Without<Elsewhere>)>,
    mut eyes: Local<Eyes>,
) {
    let Some(eye) = eye.iter().next().map(GlobalTransform::translation) else {
        return;
    };
    let light = cover.map_or(Some(1.0), |cover| daylight_at(&cover, eye));
    let day = drawn.map_or(0.0, |drawn| 1.0 - drawn.lights());
    // At once until the map has told of this place at all: who arrives in a
    // room is used to it.
    let stops = eyes.step(eye, light, day, time.delta_secs(), !job.tells());
    for mut picture in &mut pictures {
        if picture.global.exposure != stops {
            picture.global.exposure = stops;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ROOM: Vec3 = Vec3::new(3.0, 1.6, 0.0);

    fn after(eyes: &mut Eyes, light: Option<f32>, seconds: f32) -> f32 {
        for _ in 0..(seconds * 60.0) as usize {
            eyes.step(ROOM, light, 1.0, 1.0 / 60.0, false);
        }
        eyes.stops
    }

    /// Coming in from the street it opens up within some seconds, and going
    /// out it shuts faster.
    #[test]
    fn an_eye_gets_used_to_a_room_and_to_the_street_again() {
        let mut eyes = Eyes::default();
        eyes.step(ROOM, Some(1.0), 1.0, 0.016, true);
        assert_eq!(eyes.stops, 0.0);
        let soon = after(&mut eyes, Some(0.4), 0.3);
        let later = after(&mut eyes, Some(0.4), 6.0);
        assert!(soon > 0.0 && soon < 0.5 * later, "{soon} {later}");
        assert!((later - cfg::EYE_STOPS * 0.6).abs() < 0.01);
        // In a wall there is nothing to tell.
        assert!((after(&mut eyes, None, 2.0) - later).abs() < 0.01);
        let out = after(&mut eyes, Some(1.0), 0.3);
        assert!(out < 0.5 * later, "{out}");
        assert_eq!(after(&mut eyes, Some(1.0), 6.0), 0.0);
    }

    /// Set down somewhere else the eye is used to it already, and by night it
    /// is used to the dark everywhere.
    #[test]
    fn an_eye_set_down_in_a_room_is_used_to_it() {
        let mut eyes = Eyes::default();
        let stops = eyes.step(ROOM * 9.0, Some(0.0), 1.0, 0.016, false);
        assert_eq!(stops, cfg::EYE_STOPS);
        assert_eq!(eyes.step(ROOM, Some(0.0), 0.0, 0.016, false), 0.0);
    }
}
