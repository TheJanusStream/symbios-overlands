//! An airplane's three wheels, as her record lays them out (#1617): where each
//! stands and what it carries, and how far each must reach to stand her at a
//! given stance. The physics springs them (`player::airplane`); the seeded
//! airplane's builder fits them to the wheels it draws.

use bevy::prelude::*;

use super::AirplaneParams;

/// How much of its reach a wheel's spring sinks under the load it is sized
/// for, which `player::airplane` cuts her springs to. It was 0.35 (#1615)
/// until a drawn airplane stood on it (#1617): her drawn wheels hang where
/// they stand loaded, and the physics' wheel meets the ground its sag sooner -
/// at 0.35, 26 cm before the drawn one on a touchdown.
pub(crate) const GEAR_SAG: f32 = 0.15;

/// One of her three wheels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Wheel {
    /// Where its leg meets the box's floor, in her own frame (nose at -Z).
    pub(crate) at: Vec3,
    /// How far it reaches under that, unloaded (m).
    pub(crate) reach: f32,
    /// The share of her weight its spring is sized for: what it carries
    /// standing level.
    pub(crate) share: f32,
    /// A main, which grips sideways and brakes - or the castering tail
    /// wheel, which does neither.
    pub(crate) main: bool,
}

/// Her wheels, from the record's layout (#1617): two mains `gear_track` of
/// the half-width out and `gear_ahead` of the half-length ahead of the box's
/// middle, and a tail wheel `tail_wheel_aft` behind it reaching
/// `tail_gear_share` of the mains' reach. What each is sized to carry is its
/// lever about her centre of mass along her - the tail wheel the mains' arm
/// over both - so standing level each spring sinks the same [`GEAR_SAG`] of
/// its own reach; standing pitched, her legs swing under her and the
/// shares move ([`reach_for_stance`]).
pub(crate) fn wheels(p: &AirplaneParams) -> [Wheel; 3] {
    let [hx, hy, hz] = p.chassis_half_extents.0;
    let ahead = p.gear_ahead.0 * hz;
    let aft = p.tail_wheel_aft.0 * hz;
    let mass_ahead = p.center_of_mass_ahead.0 * hz;
    // A wheel on her centre of mass would carry everything; held a twentieth
    // of the half-length off it, none is left carrying nothing.
    let to_mains = (ahead - mass_ahead).max(0.05 * hz);
    let to_tail = (aft + mass_ahead).max(0.05 * hz);
    let tail = to_mains / (to_mains + to_tail);
    let main = (1.0 - tail) * 0.5;
    let x = p.gear_track.0 * hx;
    let reach = p.gear_height.0;
    [
        Wheel {
            at: Vec3::new(-x, -hy, -ahead),
            reach,
            share: main,
            main: true,
        },
        Wheel {
            at: Vec3::new(x, -hy, -ahead),
            reach,
            share: main,
            main: true,
        },
        Wheel {
            at: Vec3::new(0.0, -hy, aft),
            reach: reach * p.tail_gear_share.0,
            share: tail,
            main: false,
        },
    ]
}

/// Her wheels' reaches, `(gear_height, tail_gear_share)`, to stand her
/// `pitch` nose-up (radians) on level ground with her box's floor `mains`
/// metres over it above her mains and `tail` above her tail wheel, plumb:
/// what a drawn airplane's record carries so that the wheels she draws
/// stand on the ground (#1617). Her layout and centre of mass are read,
/// never moved.
///
/// Her rays fall plumb whatever her pitch, so the heights are plumb ones.
/// Each spring sinks [`GEAR_SAG`] of its reach under the share of her
/// weight it is sized for ([`wheels`]: its lever about her centre of mass,
/// along her) and in proportion under what it carries - and standing
/// pitched, the two differ. Her legs meet her box's floor, under her centre
/// of mass, so a nose-up stance swings them forward under her and moves
/// weight off her mains onto her tail wheel. Reached in her own frame, the
/// seeded airplane's mains stood a centimetre over the ground at ten
/// degrees (the #1617 review).
pub(crate) fn reach_for_stance(
    p: &AirplaneParams,
    pitch: f32,
    mains: f32,
    tail: f32,
) -> (f32, f32) {
    let [main, _, tail_wheel] = wheels(p);
    let centre = Vec3::new(
        0.0,
        0.0,
        -p.center_of_mass_ahead.0 * p.chassis_half_extents.0[2],
    );
    // Nose-up turns her nose, -Z, toward +Y: a turn about +X.
    let standing = Quat::from_rotation_x(pitch);
    // How far ahead of her centre of mass a leg's top stands, along the
    // ground.
    let ahead = |wheel: &Wheel| -(standing * (wheel.at - centre)).z;
    let (to_mains, to_tail) = (ahead(&main), -ahead(&tail_wheel));
    let on_tail = (to_mains / (to_mains + to_tail)).clamp(0.0, 1.0);
    // What a spring leaves of its reach carrying `carried` of her weight,
    // sized for `share` of it - never under a tenth, whatever the layout.
    let leaves = |carried: f32, share: f32| (1.0 - GEAR_SAG * carried / share).max(0.1);
    let main_reach = mains / leaves(1.0 - on_tail, 2.0 * main.share);
    let tail_reach = tail / leaves(on_tail, tail_wheel.share);
    (main_reach, tail_reach / main_reach)
}
