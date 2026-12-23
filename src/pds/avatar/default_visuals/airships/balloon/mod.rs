//! The hot-air balloon: a gored envelope stood on end - a rounded crown,
//! widest two thirds of the way up, tapering to the throat - its gores in
//! the scheme's colours round it in turn and its crown cap the owner's own,
//! a wicker basket slung under the throat on four ropes, the burner on its
//! frame over the basket and its flame lit (#1661, epic #1656).
//!
//! Prototyped beside the Zeppelin (`target/dump/airships-1656/balloon.py`)
//! and ported number for number, the fan-out's six in one pass. Her hull plan
//! stands on end ([`HullPlan::upright`]): share `x` runs from her crown down,
//! and the sweep stops at [`THROAT_X`], where she opens.
//!
//! # Where the port leaves the prototype, and why
//!
//! 1. The crown cap is the seeded accent, held clear of her first gore -
//!    the fleet's identity rule.
//! 2. An adorned balloon hangs a lantern on her basket's side and an ornate
//!    one burns a second, smaller flame beside the first, inside her
//!    burner's rim, so even she carries three lit parts.
//!
//! # What is drawn on her
//!
//! Her envelope is a picture three metres tall, and her owner's world paints
//! it ([`patterns`]): barn stars, a desert highway, a street on a Sunday, a
//! stepped fret. Her basket is woven, padded, roped and packed for an errand
//! ([`basket`]). All of it is dress: the box she flies in is her envelope's
//! and her basket's, as it was.

mod basket;
mod patterns;

use crate::pds::avatar::default_visuals::lights;
use crate::pds::avatar::parts::PartCtx;
use crate::pds::generator::Generator;
use crate::seeded_defaults::{AirshipBlueprint, OrnatenessTier, ParticleAura};

use super::super::Propulsion;
use super::super::common::{
    cuboid, cylinder, id_quat, lathe, prim, sphere, superellipsoid, sweep, torus, with_cut,
};
use super::super::craftwork::{Coat, thrift};
use super::canvas::Canvas;
use super::kit::SkyKit;
use super::{
    AirshipCraft, AirshipFeel, BalloonColours, HullPlan, HullProfile, balloon_colours, dim,
    flat_sweep,
};

/// Her envelope, crown down: an elliptical crown to her widest at 0.38 of
/// her height, then a near-straight taper to the throat - half the
/// blueprint's length tall, at a quarter of its fineness.
pub(super) const PROFILE: HullProfile = HullProfile {
    nose: 0.38,
    parallel: 0.0,
    nose_power: 2.0,
    tail_power: 1.3,
    stations: &[
        0.0, 0.012, 0.035, 0.07, 0.12, 0.19, 0.27, 0.38, 0.48, 0.58, 0.67, 0.75, 0.82, 0.88, 0.92,
    ],
    len_scale: 0.50,
    fine_scale: 0.25,
};

/// Where her envelope opens, as a share of her height from the crown.
pub(super) const THROAT_X: f32 = 0.92;
const GORES: usize = 16;
const ENVELOPE_RES: u32 = 32;
const ENVELOPE_SAMPLES: u32 = 6;
/// How finely one gore is swept across: twice as fine as the envelope under
/// it, or the round of its two facets would sink into theirs.
const GORE_RES: u32 = 4;
/// The crown cap's share of the envelope's arc length.
const CROWN: f32 = 0.09;
/// The height of the envelope her patterns were drawn on (m).
const PAINTED: f32 = 1.564;

/// The basket: its rim under the throat and its half-extents (m, prototype
/// frame).
const BASKET_DROP: f32 = 0.42;
pub(super) const BASKET_HALF: [f32; 3] = [0.23, 0.17, 0.23];
/// The burner over the basket's rim.
const BURNER_RISE: f32 = 0.20;
/// An ornate balloon's second flame: its size against her main one, and how
/// far off the burner's axis it stands - its base inside the burner's rim.
const TWIN_FLAME: f32 = 0.7;
const TWIN_FLAME_OUT: f32 = 0.035;
const FLAME: [(f32, f32); 4] = [(0.045, 0.0), (0.035, 0.05), (0.012, 0.11), (0.0, 0.15)];
/// An adorned balloon's lamp: how far off her basket's side and how far over
/// its rim it hangs (m, prototype).
const LAMP_OUT: [f32; 2] = [0.012, -0.09];
/// An ornate balloon's flagstaff, from the basket's corner to its truck,
/// about the middle of the rim (m, prototype).
const STAFF: [[f32; 3]; 2] = [[0.207, -0.02, 0.207], [0.2645, 0.28, 0.2645]];

pub(super) struct HotAirBalloon;

impl AirshipCraft for HotAirBalloon {
    fn plan(&self, bp: &AirshipBlueprint) -> HullPlan {
        HullPlan::new(bp, PROFILE)
    }

    fn build(&self, ctx: &PartCtx, kit: &SkyKit, plan: &HullPlan) -> Generator {
        let c = balloon_colours(ctx);
        let side = dim(plan.len(0.02));
        let mut root = prim(cuboid([side; 3], c.dark.clone()), [0.0; 3], id_quat());
        let kids = &mut root.children;
        envelope(kids, plan, &c);
        car(kids, plan, &c);
        dress(kids, plan, &c, ctx.ornateness);
        // What is painted, and what is drawn about the basket.
        let k = plan.length() * THROAT_X / PAINTED;
        let canvas = Canvas::new(&plan.upright(0.0), ENVELOPE_RES, ENVELOPE_SAMPLES, k);
        let gores = std::array::from_fn(|i| Coat::like(&c.gores[i]));
        let bulb = Coat::like(&c.lamp);
        let cap = Coat::like(&c.crown);
        kids.extend(patterns::paint(&canvas, k, kit, ctx.wear, gores, bulb, cap));
        let pair = patterns::pair(kit);
        let works = basket::fittings(plan, &c, kit, pair, ctx.ornateness, ctx.wear);
        for mut part in thrift(&works, 9) {
            part.transform.translation.0[1] += basket_top(plan);
            kids.push(part);
        }
        root
    }

    fn feel(&self) -> AirshipFeel {
        // A drifter: 4.5 of drive over 0.6 tops out at 7.5 m/s, slow to turn
        // and slow to settle.
        AirshipFeel {
            mass_factor: 0.8,
            drive_accel: 4.5,
            yaw_accel: 3.5,
            linear_damping: 0.6,
            angular_damping: 3.0,
        }
    }

    fn fx_mount(&self, aura: ParticleAura, plan: &HullPlan) -> [f32; 3] {
        let top = basket_top(plan);
        match aura {
            // Her burner's heat and sparks rise off its flame, into her
            // throat.
            ParticleAura::Embers | ParticleAura::Steam | ParticleAura::Exhaust => {
                [0.0, top + plan.len(BURNER_RISE + 0.20), 0.0]
            }
            _ => [
                0.0,
                top - plan.len(BASKET_HALF[1] * 2.0) - plan.len(0.05),
                0.0,
            ],
        }
    }

    fn propulsion(&self) -> Propulsion {
        Propulsion::Sail
    }
}

fn envelope(kids: &mut Vec<Generator>, plan: &HullPlan, c: &BalloonColours) {
    let skin = |proud: f32, res: u32, material: &crate::pds::texture::SovereignMaterialSettings| {
        sweep(
            &plan.upright(plan.len(proud)),
            res,
            ENVELOPE_SAMPLES,
            material.clone(),
        )
    };
    kids.push(prim(
        skin(0.0, ENVELOPE_RES, &c.gores[0]),
        [0.0; 3],
        id_quat(),
    ));
    // Her gores round her in turn, each colour a wedge laid a few
    // millimetres off the first. One in the first's own colour is not laid.
    let w = 1.0 / GORES as f32;
    for (k, gore) in c.gores.iter().enumerate().skip(1) {
        if *gore == c.gores[0] {
            continue;
        }
        for g in (k..GORES).step_by(c.gores.len()) {
            let a = g as f32 * w;
            kids.push(prim(
                with_cut(skin(0.003, GORE_RES, gore), [a, a + w], [0.0, 1.0], 0.0),
                [0.0; 3],
                id_quat(),
            ));
        }
    }
    // The crown cap, and the scoop ring round the throat.
    kids.push(prim(
        with_cut(
            skin(0.007, ENVELOPE_RES, &c.crown),
            [0.0, 1.0],
            [0.0, CROWN],
            0.0,
        ),
        [0.0; 3],
        id_quat(),
    ));
    kids.push(prim(
        torus(plan.len(0.016), plan.radius(THROAT_X), c.leather.clone()),
        [0.0, plan.z(THROAT_X), 0.0],
        id_quat(),
    ));
}

/// The height of the basket's rim.
fn basket_top(plan: &HullPlan) -> f32 {
    plan.z(THROAT_X) - plan.len(BASKET_DROP)
}

/// The basket's own body, her burner and its fire.
fn car(kids: &mut Vec<Generator>, plan: &HullPlan, c: &BalloonColours) {
    let top = basket_top(plan);
    let [hx, hy, hz] = BASKET_HALF.map(|v| plan.len(v));
    kids.push(prim(
        superellipsoid([hx, hy, hz], 0.25, 0.3, 12, 20, c.wicker.clone()),
        [0.0, top - hy, 0.0],
        id_quat(),
    ));
    let yb = top + plan.len(BURNER_RISE);
    kids.push(prim(
        cylinder(plan.len(0.07), plan.len(0.06), 14, c.metal.clone()),
        [0.0, yb, 0.0],
        id_quat(),
    ));
    // Her burner's fire lights her basket and her envelope's throat (#1924).
    kids.push(lights::own_fire(flame(
        plan,
        [0.0, yb + plan.len(0.02), 0.0],
        1.0,
        c,
    )));
}

/// A burner's flame standing at `at`, `size` times her main one.
fn flame(plan: &HullPlan, at: [f32; 3], size: f32, c: &BalloonColours) -> Generator {
    let points: Vec<(f32, f32)> = FLAME
        .iter()
        .map(|&(r, h)| (plan.len(r * size), plan.len(h * size)))
        .collect();
    prim(lathe(&points, 12, true, c.flame.clone()), at, id_quat())
}

/// The prims of her ladder: the lamp, the pennant, the second flame. What is
/// drawn with them is the basket's ([`basket`]).
fn dress(kids: &mut Vec<Generator>, plan: &HullPlan, c: &BalloonColours, tier: OrnatenessTier) {
    if tier == OrnatenessTier::Plain {
        return;
    }
    let top = basket_top(plan);
    let hx = plan.len(BASKET_HALF[0]);
    let [out, over] = LAMP_OUT.map(|v| plan.len(v));
    kids.push(lights::own_lamp(prim(
        sphere(plan.len(0.025), 3, c.lamp.clone()),
        [-(hx + out), top + over, 0.0],
        id_quat(),
    )));
    if tier == OrnatenessTier::Ornate {
        let [x, _, z] = STAFF[1].map(|v| plan.len(v));
        kids.push(flat_sweep(
            &[
                ([x, top + plan.len(0.25), z], plan.len(0.035)),
                (
                    [x, top + plan.len(0.20), z - plan.len(0.20)],
                    plan.len(0.012),
                ),
            ],
            10,
            2,
            0,
            0.08,
            &c.flag,
            None,
        ));
        kids.push(flame(
            plan,
            [
                plan.len(TWIN_FLAME_OUT),
                top + plan.len(BURNER_RISE + 0.02),
                0.0,
            ],
            TWIN_FLAME,
            c,
        ));
    }
}
