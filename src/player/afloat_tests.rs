//! Birds on the water (engine #587), through the systems the game runs over
//! avian ([`FlightBench`]): off their feet where the water carries them and back
//! on them where the ground comes up, up again from a dive, and down onto the
//! water and off it on their wings. What is drawn of it is `rigged`'s.

use bevy::prelude::*;
use bevy_symbios_avatar::AvatarBody;
use symbios_avatar::{Archetype, Avatar, AvatarConfig, AvatarRecord as EngineAvatarRecord};

use super::flight::{Flight, FlightMode};
use super::humanoid::{HumanoidWater, WaterColumn, WaterState};
use super::rigged::RiggedRoot;
use super::sim::{BENCH_HZ, FlightBench};
use crate::pds::avatar::locomotion::fitted_record;
use crate::pds::{AvatarRecord, HumanoidParams, LocomotionConfig};
use crate::water::{WaterPlane, WaterSurfaces};

/// Low and high on the leg, light and heavy, at home on the water and not.
const BIRDS: [&str; 6] = [
    "duck",
    "swan",
    "penguin",
    "golden eagle",
    "flamingo",
    "songbird",
];

pub(super) fn on_foot(record: &AvatarRecord) -> &HumanoidParams {
    match &record.locomotion {
        LocomotionConfig::Humanoid(p) => p,
        other => panic!("not on foot: {other:?}"),
    }
}

/// The body of `name`, a species.
pub(super) fn bird(name: &str) -> EngineAvatarRecord {
    let kind = symbios_avatar::animal::species::named(name).expect("a species");
    EngineAvatarRecord::new(
        name,
        Archetype::Animal(symbios_avatar::AnimalParams::of(kind)),
    )
}

/// A bird on the bench, in a lake whose surface is at `level`.
pub(super) struct Lake {
    pub(super) bench: FlightBench,
    pub(super) column: WaterColumn,
    level: f32,
}

impl Lake {
    /// `name` at `at`, its feet `over` the lake's surface.
    pub(super) fn new(
        name: &str,
        at: Vec2,
        over: f32,
        level: f32,
        ground: impl Fn(Vec2) -> f32,
    ) -> Self {
        let body = bird(name);
        let avatar = Avatar::build_with(
            &body,
            &AvatarConfig {
                atlas: 64,
                ..Default::default()
            },
        )
        .expect("a bird builds");
        let record = fitted_record(body);
        let p = on_foot(&record);
        let column = WaterColumn::of(p).floating(Some(&avatar.rig));
        assert!(column.floats.is_some(), "a {name} floats");
        let mut bench =
            FlightBench::new(&record, Vec3::new(at.x, level + over + column.drop, at.y));
        bench.terrain(ground);
        let world = bench.world_mut();
        world.insert_resource(WaterSurfaces {
            planes: vec![WaterPlane {
                world_from_local: Transform::from_xyz(0.0, level, 0.0),
                local_half_extents: Vec2::splat(1_000.0),
                flow_strength: 0.0,
                owner: WaterPlane::NO_OWNER,
                cells: None,
                depth: None,
                withheld: false,
            }],
            ..Default::default()
        });
        let chassis = world
            .query_filtered::<Entity, With<super::LocalPlayer>>()
            .single(world)
            .expect("one body");
        let avatar = avatar.into();
        world.spawn((RiggedRoot, AvatarBody { avatar }, ChildOf(chassis)));
        Self {
            bench,
            column,
            level,
        }
    }

    fn line(&self) -> f32 {
        self.column.floats.expect("it floats")
    }

    /// How far its feet are under the surface.
    fn deep(&self) -> f32 {
        self.level - (self.bench.position().y - self.column.drop)
    }

    fn state(&mut self) -> WaterState {
        let world = self.bench.world_mut();
        world
            .query::<&HumanoidWater>()
            .single(world)
            .expect("a memory")
            .0
    }

    fn swims(&mut self) -> bool {
        matches!(self.state(), WaterState::Swimming { .. })
    }

    /// Runs with `keys` held, until the water has been `last` to it
    /// for two seconds; what the water was to it, each change once.
    fn until(&mut self, keys: &[KeyCode], last: &str) -> Vec<&'static str> {
        self.bench.hold(keys);
        let mut said: Vec<&'static str> = Vec::new();
        let mut since = 0;
        while self.bench.elapsed() < 240.0 && since < 2 * BENCH_HZ as usize {
            self.bench.step();
            let now = match self.state() {
                WaterState::Dry => "dry",
                WaterState::Wading { .. } => "wades",
                WaterState::Swimming { .. } => "swims",
            };
            since = if now == last { since + 1 } else { 0 };
            if said.last() != Some(&now) {
                said.push(now);
            }
        }
        said
    }

    fn run(&mut self, keys: &[KeyCode], seconds: f64) {
        self.bench.hold(keys);
        for _ in 0..(seconds * BENCH_HZ) as usize {
            self.bench.step();
        }
    }
}

/// Off a beach of 15 degrees into the lake and back onto it: every bird leaves its
/// feet once, where the water is as deep as it floats, lies at its line on the way
/// out, and is on its feet again once.
#[test]
fn a_bird_floats_off_its_feet_and_stands_again_without_a_flicker() {
    let mut wrong = Vec::new();
    for name in BIRDS {
        // It faces -Z, where the ground goes down from the shore at z = 0.
        let slope = 15.0_f32.to_radians().tan();
        let mut lake = Lake::new(name, Vec2::new(0.0, 1.0), 0.4, 0.0, move |at| {
            (at.y * slope).clamp(-6.0, 2.0)
        });
        lake.run(&[], 1.0);
        let out = lake.until(&[KeyCode::KeyW], "swims");
        let line = lake.line();
        let off = lake.deep() - line;
        if out != ["dry", "wades", "swims"] {
            wrong.push(format!("{name} going in: {out:?}"));
        }
        if off.abs() > 0.01 {
            wrong.push(format!(
                "{name} swims {:.1} mm under its line",
                off * 1000.0
            ));
        }
        let back = lake.until(&[KeyCode::KeyS], "dry");
        if back != ["swims", "wades", "dry"] {
            wrong.push(format!("{name} coming out: {back:?}"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Shift takes it down; let go, it comes up by itself, past its line by no more
/// than a dip, and lies there.
#[test]
fn a_bird_that_dived_comes_up_again() {
    let mut wrong = Vec::new();
    for name in BIRDS {
        let mut lake = Lake::new(name, Vec2::ZERO, 0.0, 8.0, |_| 0.0);
        lake.run(&[], 3.0);
        let line = lake.line();
        let still = lake.deep() - line;
        lake.run(&[KeyCode::ShiftLeft], 1.5);
        let down = lake.deep() - line;
        lake.bench.hold(&[]);
        let mut highest = f32::MAX;
        for _ in 0..(4.0 * BENCH_HZ) as usize {
            lake.bench.step();
            highest = highest.min(lake.deep() - line);
            if !lake.swims() {
                wrong.push(format!("{name} stopped swimming on its way up"));
                break;
            }
        }
        let up = lake.deep() - line;
        println!("{name}: {still:+.3} still, {down:+.3} dived, {highest:+.3} at most, {up:+.3} up");
        if still.abs() > 0.01 || down < 1.0 || highest < -0.03 || up.abs() > 0.01 {
            wrong.push(format!(
                "{name}: {still:+.3} m still, {down:+.3} dived, {highest:+.3} at most, {up:+.3} up"
            ));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Gliding down to the lake it flares, comes to lie at its line, its wings its own
/// again, and Space takes it off from there.
#[test]
fn a_bird_comes_down_on_the_water_and_takes_off_from_it() {
    let mut wrong = Vec::new();
    for name in ["duck", "swan", "golden eagle", "flamingo", "songbird"] {
        let mut lake = Lake::new(name, Vec2::ZERO, 4.0, 8.0, |_| 0.0);
        let mut gliding = Flight::default();
        gliding.set_mode_for_tests(FlightMode::Glide);
        lake.bench.set_flight(gliding);
        lake.bench.set_velocity(Vec3::new(0.0, -1.0, -6.0));
        lake.bench.hold(&[]);
        let (mut flared, mut deepest, mut down) = (false, f32::MIN, None);
        for step in 0..(20.0 * BENCH_HZ) as usize {
            lake.bench.step();
            let mode = lake.bench.flight().mode();
            flared |= mode == FlightMode::Flare;
            if !mode.airborne() {
                deepest = deepest.max(lake.deep() - lake.line());
                down = down.or(Some(step));
            }
            if down.is_some_and(|since| step > since + 3 * BENCH_HZ as usize) {
                break;
            }
        }
        let off = lake.deep() - lake.line();
        let lies = lake.swims() && !lake.bench.flight().mode().airborne();
        println!("{name}: flared {flared}, {deepest:+.3} m at the deepest, {off:+.3} m lying");
        if !flared || !lies || off.abs() > 0.01 || deepest > 0.6 {
            wrong.push(format!(
                "{name}: flared {flared}, lies {lies}, {deepest:+.3} m deep, {off:+.3} m off"
            ));
        }
        lake.bench.tap();
        lake.bench.hold(&[KeyCode::Space]);
        for _ in 0..(1.5 * BENCH_HZ) as usize {
            lake.bench.step();
        }
        if !lake.bench.flight().mode().airborne() || lake.deep() > 0.0 {
            wrong.push(format!(
                "{name} took off to {:.2} m over the water",
                -lake.deep()
            ));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
