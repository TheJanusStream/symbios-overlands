//! The relocation backstop's threshold, measured (#1988): how far a step's
//! displacement differs from what the body's own velocity explains, for the
//! game's bodies on the player benches - driving, flying, walking, and
//! driven or walked into a wall.
//!
//! The measure is the one [`super::runtime::step_play`] takes: after each
//! fixed step, `|position - last position - velocity * dt|`, the velocity
//! being the one the step left. Run with `--no-capture` to see the numbers.

use bevy::prelude::*;

use super::runtime::RELOCATION_RESIDUAL_M;
use crate::pds::LocomotionConfig;
use crate::pds::avatar::AvatarRecord;
use crate::player::sim::{BENCH_HZ, DriveBench, FlightBench, WalkBench};

const DT: f32 = (1.0 / BENCH_HZ) as f32;

/// The largest residual a body may show for the threshold to hold with a
/// wide margin: a third of it.
const MARGIN_M: f32 = RELOCATION_RESIDUAL_M / 3.0;

fn wearing(locomotion: LocomotionConfig) -> AvatarRecord {
    let mut record = crate::vehicles::avatar_for_did("did:plc:relocation-bench");
    record.locomotion = locomotion;
    record
}

/// What the measure needs of a bench.
trait Bench {
    fn step(&mut self);
    fn read(&self) -> (Vec3, Vec3);
}

macro_rules! bench {
    ($($bench:ty),*) => {$(
        impl Bench for $bench {
            fn step(&mut self) {
                <$bench>::step(self);
            }
            fn read(&self) -> (Vec3, Vec3) {
                (self.position(), self.velocity())
            }
        }
    )*};
}
bench!(DriveBench, FlightBench, WalkBench);

/// The worst residual over `steps` steps of `bench`.
fn residuals(bench: &mut impl Bench, steps: usize) -> f32 {
    let (mut last, _) = bench.read();
    let mut worst: f32 = 0.0;
    for _ in 0..steps {
        bench.step();
        let (at, velocity) = bench.read();
        worst = worst.max((at - last - velocity * DT).length());
        last = at;
    }
    worst
}

/// A wall across the -Z path at `z`, 40 m wide and 8 m tall.
fn wall(z: f32) -> (Transform, Vec3) {
    (Transform::from_xyz(0.0, 4.0, z), Vec3::new(20.0, 4.0, 1.0))
}

#[test]
fn a_car_driven_and_crashed_moves_as_its_velocity_says() {
    let record = wearing(LocomotionConfig::Car(Box::default()));
    let mut bench = DriveBench::parked(&record, 0.0, 0.0);
    let (at, half) = wall(-60.0);
    bench.block(at, half);
    bench.hold(&[KeyCode::KeyW]);
    let worst = residuals(&mut bench, (10.0 * BENCH_HZ) as usize);
    let z = bench.position().z;
    assert!((-60.0..-52.0).contains(&z), "the car reached the wall: {z}");
    println!("car, full throttle into a wall: worst residual {worst:.4} m");
    assert!(worst < MARGIN_M, "{worst}");
}

#[test]
fn a_walker_run_into_a_wall_and_jumping_moves_as_its_velocity_says() {
    let record = wearing(LocomotionConfig::Humanoid(Box::default()));
    let mut bench = WalkBench::standing(&record, 0.0, 0.0);
    let (at, half) = wall(-20.0);
    bench.block(at, half);
    let mut worst: f32 = 0.0;
    for keys in [
        &[KeyCode::KeyW, KeyCode::ShiftLeft][..],
        &[KeyCode::KeyW, KeyCode::ShiftLeft, KeyCode::Space][..],
    ] {
        bench.hold(keys);
        worst = worst.max(residuals(&mut bench, (5.0 * BENCH_HZ) as usize));
    }
    let z = bench.position().z;
    assert!(
        (-20.0..-17.0).contains(&z),
        "the walker reached the wall: {z}"
    );
    println!("walker, run and jump into a wall: worst residual {worst:.4} m");
    assert!(worst < MARGIN_M, "{worst}");
}

#[test]
fn flying_bodies_move_as_their_velocity_says() {
    let airplane = wearing(LocomotionConfig::Airplane(Box::default()));
    let mut bench = FlightBench::new(&airplane, Vec3::new(0.0, 120.0, 400.0));
    bench.set_velocity(Vec3::new(0.0, 0.0, -18.0));
    bench.set_throttle(1.0);
    bench.hold(&[KeyCode::KeyW]);
    let plane = residuals(&mut bench, (20.0 * BENCH_HZ) as usize);
    let top = bench.velocity().length();
    println!(
        "airplane, full throttle: worst residual {plane:.4} m, at {top:.1} m/s ({:.3} m a step)",
        top * DT
    );

    let helicopter = wearing(LocomotionConfig::Helicopter(Box::default()));
    let mut bench = FlightBench::new(&helicopter, Vec3::new(0.0, 60.0, 0.0)).aloft();
    bench.hold(&[KeyCode::KeyW]);
    let rotor = residuals(&mut bench, (10.0 * BENCH_HZ) as usize);
    println!("helicopter, cyclic forward: worst residual {rotor:.4} m");
    assert!(plane < MARGIN_M && rotor < MARGIN_M, "{plane} {rotor}");
}
