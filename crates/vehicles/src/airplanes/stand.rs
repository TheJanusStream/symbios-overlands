//! How a seeded airplane stands on her wheels, for the tests here and for the game's, which set her down on its own
//! physics.

use crate::seeded::AvatarSeed;
use bevy::math::Vec3;

use super::*;
use crate::pds::SpinTerm;

/// The attitude each type stands at on her three wheels (degrees): the
/// high-wing's ten (#1616 recommendation 3), the biplane's twelve, the
/// twin's eleven and the racer's ten.
pub fn ground_deg(t: AirplaneType) -> f32 {
    match t {
        AirplaneType::HighWing | AirplaneType::Racer => 10.0,
        AirplaneType::Biplane => 12.0,
        AirplaneType::Twin => 11.0,
    }
}

/// Every node in `root` that turns, with its translation summed down from
/// the root - where it stands in the drawn frame.
pub fn spinning(root: &Generator) -> Vec<(&Generator, Vec3)> {
    fn walk<'a>(g: &'a Generator, at: Vec3, out: &mut Vec<(&'a Generator, Vec3)>) {
        let here = at + Vec3::from(g.transform.translation.0);
        if g.spin.is_some() {
            out.push((g, here));
        }
        for c in &g.children {
            walk(c, here, out);
        }
    }
    let mut out = Vec::new();
    for c in &root.children {
        walk(c, Vec3::ZERO, &mut out);
    }
    out
}

/// Her rolling wheels in the drawn frame - each hub, and its tyre's radius -
/// the mains first.
pub fn rolling_wheels(built: &Generator) -> Vec<(Vec3, f32)> {
    let mut wheels: Vec<(Vec3, f32)> = spinning(built)
        .into_iter()
        .filter_map(
            |(g, at)| match g.spin.as_ref().map(|s| s.terms[0].clone()) {
                Some(SpinTerm::Roll { radius }) => Some((at, radius.0)),
                _ => None,
            },
        )
        .collect();
    wheels.sort_by(|a, b| b.0.z.total_cmp(&a.0.z));
    wheels
}

/// The tyres of `seed`'s airplane as she is drawn; none for a seed that is no airplane.
pub fn wheels_of(seed: impl Into<AvatarSeed>) -> Vec<(Vec3, f32)> {
    let seed = seed.into();
    let Some((craft, plan)) = body_for(seed) else {
        return Vec::new();
    };
    rolling_wheels(&craft.build(&PartCtx::for_seed(seed), &plan))
}
