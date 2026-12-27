//! `--walk-path` and `--game-camera` (#2109): the lead walker on a way with
//! corners, over floors and steps, filmed through the game's own camera - the
//! orbit at its rest behind the body, off the ground as the player's is, and
//! inside with it under a roof - or through the camera as it was, for a
//! before and after. What decides where it stands is the game's code
//! ([`crate::camera::UnderARoof`]) over the world's own colliders; the tool
//! only walks the body and turns the look after it.
//!
//! The clip's clock is the camera's: at `--fps 60` it does what it does in the
//! game at 60 frames a second.

use std::io::Write;
use std::time::Instant;

use bevy::camera::visibility::RenderLayers;
use bevy::prelude::*;
use bevy_symbios_avatar::Drive;

use crate::camera::{Sight, Solids, UnderARoof, head_and_rise};
use crate::config::camera as cfg;
use crate::pds::LocomotionConfig;
use crate::state::LocalSettings;
use crate::terrain::FinishedHeightMap;

use super::headless::{Clock, TileCam};
use super::world::Walker;

/// How high a body steps up, and how fast it rises and sinks over steps
/// (m, m/s): the game's walk (`player::footing`).
const STEP_UP_M: f32 = 0.45;
const RISES_M_S: f32 = 1.6;
const SINKS_M_S: f32 = 1.7;
/// How fast a body turns into a corner (1/s).
const TURNS_RATE: f32 = 8.0;

/// One piece of a `--walk-path`.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Leg {
    /// Walk on to here.
    To(Vec2),
    /// Stand this long (s).
    Stand(f32),
    /// Be set down here.
    SetDown(Vec2),
}

fn parse_way(way: &str) -> Result<Vec<Leg>, String> {
    let bad = |word: &str| format!("--walk-path {word:?}: expected x,z or @seconds or !x,z");
    let point = |word: &str, at: &str| -> Result<Vec2, String> {
        let (x, z) = at.split_once(',').ok_or_else(|| bad(word))?;
        match (x.parse(), z.parse()) {
            (Ok(x), Ok(z)) => Ok(Vec2::new(x, z)),
            _ => Err(bad(word)),
        }
    };
    let legs = way
        .split_whitespace()
        .map(|word| match word.split_at(1) {
            ("@", secs) => secs.parse().map(Leg::Stand).map_err(|_| bad(word)),
            ("!", at) => point(word, at).map(Leg::SetDown),
            _ => point(word, word).map(Leg::To),
        })
        .collect::<Result<Vec<_>, _>>()?;
    if !matches!(legs.first(), Some(Leg::To(_) | Leg::SetDown(_))) {
        return Err("--walk-path: begins with a point, x,z".to_owned());
    }
    Ok(legs)
}

/// Where a body `walked` seconds on its way at `pace` is, which way it goes
/// there, whether it is moving, and how many times it has been set down.
fn on_the_way(legs: &[Leg], walked: f32, pace: f32) -> (Vec2, Vec2, bool, usize) {
    let mut at = Vec2::ZERO;
    let mut toward = Vec2::NEG_Y;
    let mut left = walked;
    let mut set_down = 0;
    // The way it will go first, for a body that has not set off.
    let mut faced = false;
    for (i, leg) in legs.iter().enumerate() {
        match *leg {
            Leg::SetDown(to) => {
                if left < 0.0 {
                    break;
                }
                at = to;
                set_down += 1;
                faced = false;
            }
            Leg::To(to) if i == 0 => at = to,
            Leg::To(to) => {
                let way = to - at;
                if left > 0.0 || !faced {
                    toward = way.normalize_or(toward);
                    faced = true;
                }
                let takes = way.length() / pace;
                if left < takes {
                    let moving = left > 0.0;
                    return (at + way * (left.max(0.0) / takes), toward, moving, set_down);
                }
                left -= takes;
                at = to;
            }
            Leg::Stand(secs) => {
                if left < secs {
                    return (at, toward, false, set_down);
                }
                left -= secs;
            }
        }
    }
    (at, toward, false, set_down)
}

/// `--walk-path`, and `--game-camera` where it is filmed through that.
#[derive(Resource)]
pub(super) struct GameCamera {
    way: Vec<Leg>,
    /// Whether the camera is the game's, and whether it comes inside.
    films: Option<bool>,
    turns: f32,
    log: Option<std::fs::File>,
    /// Where the feet are, and how often it has been set down.
    feet: Option<(Vec3, usize)>,
    yaw: Option<f32>,
    roof: UnderARoof,
    /// The body stands on a way no body could have come: through a wall.
    walled: bool,
    hidden: bool,
    pose: Option<Transform>,
}

impl GameCamera {
    pub(super) fn new(
        way: &str,
        films: Option<&str>,
        turns: f32,
        log: Option<&std::path::Path>,
    ) -> Result<Self, String> {
        let films = match films {
            None => None,
            Some("inside") => Some(true),
            Some("outside") => Some(false),
            Some(other) => return Err(format!("--game-camera {other:?}: inside or outside")),
        };
        let mut log = log
            .map(|path| std::fs::File::create(path).map_err(|e| format!("{path:?}: {e}")))
            .transpose()?;
        if let Some(log) = &mut log {
            writeln!(
                log,
                "t,x,y,z,inside,ways,distance,open_air,cam_x,cam_y,cam_z,hides,walled,micros"
            )
            .map_err(|e| e.to_string())?;
        }
        Ok(Self {
            way: parse_way(way)?,
            films,
            turns,
            log,
            feet: None,
            yaw: None,
            roof: UnderARoof::default(),
            walled: false,
            hidden: false,
            pose: None,
        })
    }
}

/// Put the lead on its way, after `super::world::step_walkers` has put it on
/// its line.
pub(super) fn walk(
    clock: Res<Clock>,
    heightmap: Option<Res<FinishedHeightMap>>,
    solids: Option<Solids>,
    mut camera: ResMut<GameCamera>,
    mut walkers: Query<(&Walker, &mut Transform)>,
    mut drives: Query<&mut Drive>,
) {
    let (Some(heightmap), Some(solids)) = (heightmap, solids) else {
        return;
    };
    let Some((walker, mut transform)) = walkers.iter_mut().find(|(walker, _)| walker.is_lead())
    else {
        return;
    };
    let camera = camera.as_mut();
    let dt = if clock.stepped { clock.step } else { 0.0 };
    let (root, pace, start) = walker.errand();
    let (at, toward, moving, set_down) = on_the_way(&camera.way, clock.elapsed - start, pace);
    let was = camera
        .feet
        .filter(|(_, was)| *was == set_down)
        .map(|(feet, _)| feet);
    let ground = was.map_or_else(
        || heightmap.world_height_at(at.x, at.y),
        |feet| heightmap.floor_for(feet, at.x, at.y),
    );
    let from = was.map_or(ground, |feet| feet.y);
    let here = Vec3::new(at.x, from, at.y);
    let floor = solids
        .floor_under(here + Vec3::Y * (STEP_UP_M + cfg::ROOF_LENS_BALL_M), 4.0)
        .unwrap_or(ground)
        .max(ground);
    let y = match was {
        Some(feet) => floor.clamp(feet.y - SINKS_M_S * dt, feet.y + RISES_M_S * dt),
        None => floor,
    };
    let feet = here.with_y(y);
    if let Some(was) = was
        && let Ok(way) = Dir3::new(feet - was)
    {
        // At the chest, over whatever it steps on.
        let far = was.distance(feet);
        camera.walled = solids.clear(was + Vec3::Y * 1.1, way, far) < far;
    }
    camera.feet = Some((feet, set_down));
    let facing = Vec3::new(toward.x, 0.0, toward.y);
    let turned = Transform::from_translation(feet).looking_to(facing, Vec3::Y);
    let rotation = if was.is_some() {
        transform
            .rotation
            .slerp(turned.rotation, 1.0 - (-TURNS_RATE * dt).exp())
    } else {
        turned.rotation
    };
    // `step_walkers` turns it to its line every frame: kept beside it.
    let rotation = match camera.pose.filter(|_| was.is_some()) {
        Some(kept) => kept
            .rotation
            .slerp(turned.rotation, 1.0 - (-TURNS_RATE * dt).exp()),
        None => rotation,
    };
    *transform = Transform {
        translation: feet,
        rotation,
        ..*transform
    };
    camera.pose = Some(*transform);
    if let Ok(mut drive) = drives.get_mut(root) {
        let forward = transform.forward();
        drive.velocity = if moving { facing * pace } else { Vec3::ZERO };
        drive.at = feet;
        drive.facing = forward.x.atan2(forward.z);
        drive.heading = None;
        drive.ground = None;
    }
}

/// Stand the camera where the game's would stand, after `super::headless::drive`
/// has put it where the rig has it.
#[allow(clippy::too_many_arguments)]
pub(super) fn look(
    mut commands: Commands,
    clock: Res<Clock>,
    settings: Res<LocalSettings>,
    heightmap: Option<Res<FinishedHeightMap>>,
    solids: Option<Solids>,
    mut camera: ResMut<GameCamera>,
    walkers: Query<(Entity, &Walker, &Transform), Without<TileCam>>,
    mut cameras: Query<&mut Transform, With<TileCam>>,
) {
    let (Some(heightmap), Some(solids)) = (heightmap, solids) else {
        return;
    };
    let Some((body, _, chassis)) = walkers.iter().find(|(_, walker, _)| walker.is_lead()) else {
        return;
    };
    let camera = camera.as_mut();
    let (Some(comes_in), Some((feet, _))) = (camera.films, camera.feet) else {
        return;
    };
    let dt = if clock.stepped { clock.step } else { 0.0 };
    let person = LocomotionConfig::Humanoid(Box::default());
    let half = crate::interaction::locomotion::locomotion_total_height(&person) / 2.0;
    let forward = chassis.forward();
    let behind = (-forward.x).atan2(-forward.z);
    let yaw = match camera.yaw {
        Some(yaw) if camera.turns > 0.0 => {
            let short = (behind - yaw + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU)
                - std::f32::consts::PI;
            yaw + short * (1.0 - (-dt / camera.turns).exp())
        }
        Some(yaw) => yaw,
        None => behind,
    };
    camera.yaw = Some(yaw);
    let rotation =
        Quat::from_rotation_y(yaw) * Quat::from_rotation_x(-crate::basis::view::ORBIT_PITCH);
    let focus = feet + Vec3::Y * half;
    let whole =
        Transform::from_translation(focus + rotation * Vec3::Z * crate::basis::view::ORBIT_RADIUS)
            .with_rotation(rotation);
    let open =
        crate::camera::clear_of_terrain(focus, whole.translation, &settings, &heightmap, None);
    let (head, rise) = head_and_rise(Some(&person), false);
    let sight = Sight {
        focus,
        back: whole.back(),
        chosen: crate::basis::view::ORBIT_RADIUS,
        open_air: open.distance(focus),
        head,
        rise,
    };
    if clock.stepped {
        let began = Instant::now();
        camera.roof.step(&sight, comes_in, &solids, dt);
        let took = began.elapsed().as_secs_f32() * 1e6;
        let middle = chassis.with_translation(focus);
        camera.roof.hide_the_body(&sight, &person, &middle);
        let at = camera.roof.stands().unwrap_or(open);
        let line = format!(
            "{:.3},{:.2},{:.2},{:.2},{},{},{:.3},{:.3},{:.3},{:.3},{:.3},{},{},{took:.1}",
            clock.elapsed,
            feet.x,
            feet.y,
            feet.z,
            u8::from(camera.roof.inside()),
            camera.roof.felt(),
            camera.roof.distance().unwrap_or(sight.open_air),
            sight.open_air,
            at.x,
            at.y,
            at.z,
            u8::from(camera.roof.hides_body()),
            u8::from(camera.walled),
        );
        if let Some(log) = &mut camera.log
            && let Err(e) = writeln!(log, "{line}")
        {
            error!("--game-camera-log: {e}");
        }
    }
    for mut transform in &mut cameras {
        *transform = Transform {
            translation: camera.roof.stands().unwrap_or(open),
            rotation,
            ..default()
        };
    }
    // Out of its own view, its shadow kept, as in the game.
    let hides = camera.roof.hides_body();
    if hides != camera.hidden {
        camera.hidden = hides;
        if hides {
            commands
                .entity(body)
                .insert(bevy::app::Propagate(RenderLayers::layer(
                    cfg::FIRST_PERSON_BODY_LAYER,
                )));
        } else {
            commands
                .entity(body)
                .remove::<bevy::app::Propagate<RenderLayers>>();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A way is walked at its pace round its corners, stood on where it says
    /// so, and left for another where it says that.
    #[test]
    fn a_way_is_walked_stood_on_and_set_down_on() {
        let way = parse_way("0,0 4,0 @1 4,2 !50,50 50,40").expect("a way");
        let at = |t: f32| on_the_way(&way, t, 2.0);
        assert_eq!(at(-1.0), (Vec2::ZERO, Vec2::X, false, 0));
        assert_eq!(at(1.0), (Vec2::new(2.0, 0.0), Vec2::X, true, 0));
        assert_eq!(at(2.5), (Vec2::new(4.0, 0.0), Vec2::X, false, 0));
        assert_eq!(at(3.5), (Vec2::new(4.0, 1.0), Vec2::Y, true, 0));
        assert_eq!(at(5.0), (Vec2::new(50.0, 48.0), Vec2::NEG_Y, true, 1));
        assert_eq!(at(99.0).0, Vec2::new(50.0, 40.0));
        assert!(parse_way("@1 0,0").is_err() && parse_way("1;2").is_err());
    }
}
