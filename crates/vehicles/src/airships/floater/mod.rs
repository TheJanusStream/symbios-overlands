//! The organic floater: a living gasbag of the alien worlds - a jellyfish
//! bell wider than it is tall, glowing radial canals and spots on it, a
//! scalloped margin, and long tentacles that ripple round the ring and trail
//! when she sets off; four oral arms from the adorned tier, a crown of
//! glowing nodules and beaded tentacle tips on the ornate (#1663, epic
//! #1656).
//!
//! Prototyped beside the Zeppelin (`target/dump/airships-1656/floater.py`)
//! and ported number for number, the fan-out's six in one pass. Her hull plan
//! stands on end, as the balloon's does: share `x` runs from her crown down
//! to her margin. Her glow - canals, spots, arms and nodules - is the seeded
//! accent's own light, where the prototype gave each sketch a fixed one: a
//! living thing wears its owner's colour as its light. Her tentacles' tips
//! are beads the colour of her margin, where the prototype lit them: a lamp
//! at a swinging tip would light the ground in a sweep its bead hardly shows.
//!
//! # How she moves
//!
//! She swims as a jellyfish does (#1944, epic #1940): every [`PULSE_S`] her
//! bell draws in round its rim and she heaves up, then it opens out again
//! as she sinks back. Her visuals root is the gait's to move, so the pulse
//! is carried by two hidden nodes under it ([`pulse_body`], [`pulse_bell`]):
//!
//! * a **body** at her origin, which slides her whole up and down
//!   ([`HEAVE`] of her length's scale either way);
//! * under it, a **bell** node on her axis that swells across it alone -
//!   weights `[1, 0, 1]`, no kept volume - by [`CONTRACT`] either way, in
//!   phase with the heave and against it, so she is narrowest at the top of
//!   her rise. The bell, its canals and spots, her margin and everything that
//!   hangs from her subumbrella (her oral arms) are its children, and take
//!   its scale: they stay on its surface.
//! * Her tentacles' hubs hang from the body, not the bell, where a swelling
//!   parent would thin them as it narrows. Each hub slides along its own
//!   bearing out from her axis by the bell's amount times its radius, on the
//!   same clock, so it rides the rim exactly: across the bell's axis a point
//!   at radius `r` moves `r` times the amount, and so does the hub.
//!
//! Each tentacle still swings a few degrees about +X from its hub, an eighth
//! of a period behind its neighbour at the pulse's own period, so one ripple
//! runs round the ring; and leans against her acceleration, so the tentacles
//! trail when she sets off and swing forward when she stops - and, since a
//! lean reads a part's travel as drawn, lean a degree or so with her pulse.
//! From the adorned tier a light under her bell, on an oral arm, breathes at
//! the pulse's period; a plain floater draws nothing glowing under her bell
//! for a light to stand on, and carries none. Her box holds everything her
//! clock terms draw at every moment of the pulse, the tentacles' swing
//! included ([`super::swept_bounds`]); a lean follows her travel and is left
//! out of it, so a tentacle's tip may stand a few centimetres past the box
//! while she pulses or sets off - a drawn overhang, nothing that collides.
//!
//! # What lives with her
//!
//! The pattern of her bell, the frill under her margin and the company she
//! keeps are drawn ([`life`]): dress, no part of her box. What is fast to
//! her bell hangs from its node and pulses with it; her calves and the
//! little fish hang from her origin and hold their place in the current,
//! [`DRIFT_DEG`] either way about her axis, while she heaves over them.

mod life;

use bevy::math::Vec3;

use crate::lights;
use crate::parts::PartCtx;
use crate::pds::generator::Generator;
use crate::pds::types::Fp3;
use crate::pds::{Fp, Slide, SlideTerm, Spin, SpinTerm, Swell, SwellTerm};
use crate::seeded::{AirshipBlueprint, OrnatenessTier, ParticleAura};

use super::super::Propulsion;
use super::super::common::{
    cuboid, id_quat, prim, quat_xyzw, quat_y, sphere, superellipsoid, sweep, with_cut,
};
use super::super::craftwork::{Work, bound, thrift};
use super::kit::SkyKit;
use super::{
    AirshipCraft, AirshipFeel, FloaterColours, HullPlan, HullProfile, MIN_DIM, dim,
    floater_colours, strip_res,
};

/// Her bell, crown down: a rounded dome to her widest at the margin - a
/// quarter of the blueprint's length tall, at an eighth of its fineness.
pub(super) const PROFILE: HullProfile = HullProfile {
    nose: 0.86,
    parallel: 0.14,
    nose_power: 1.7,
    tail_power: 2.0,
    stations: &[
        0.0, 0.02, 0.06, 0.12, 0.20, 0.30, 0.42, 0.55, 0.68, 0.80, 0.90, 0.98,
    ],
    len_scale: 0.26,
    fine_scale: 0.125,
};

/// Her margin, as a share of her height from the crown.
pub(super) const MARGIN_X: f32 = 0.98;
const BELL_RES: u32 = 32;
const BELL_SAMPLES: u32 = 6;
/// Her radial canals: how many, and each one's width (turns).
const CANALS: usize = 8;
const CANAL_W: f32 = 0.018;
/// Where the glowing spots between her canals are (share of her height).
const SPOT_X: f32 = 0.45;
/// Her tentacles: how many, how long, and their swing and lean (degrees;
/// seconds; degrees for each m/s^2).
const TENTACLES: usize = 8;
const TENT_LEN: f32 = 1.15;
const SWING_DEG: f32 = 7.0;
const SWING_S: f32 = 2.6;
const LEAN_GAIN: f32 = 2.0;
const LEAN_S: f32 = 2.4;
/// Her pulse (s): one contraction and one relaxing of her bell, one heave up
/// and back - the tentacles' own ripple, so the whole animal beats as one.
const PULSE_S: f32 = SWING_S;
/// How far her bell draws in across its axis at the top of her rise, and
/// opens out at the bottom of her sink, as a share of its drawn width.
const CONTRACT: f32 = 0.11;
/// How far she heaves up and sinks back either side of where she is drawn,
/// authored in the prototype's metres ([`HullPlan::len`]) so every size of
/// floater pulses in proportion.
const HEAVE: f32 = 0.06;
/// How far her company drifts either way about her axis (degrees), and how
/// long it takes there and back (s): three of her pulses.
const DRIFT_DEG: f32 = 16.0;
const DRIFT_S: f32 = 3.0 * PULSE_S;

pub(super) struct Floater;

impl AirshipCraft for Floater {
    fn plan(&self, bp: &AirshipBlueprint) -> HullPlan {
        HullPlan::new(bp, PROFILE)
    }

    fn build(&self, ctx: &PartCtx, kit: &SkyKit, plan: &HullPlan) -> Generator {
        let c = floater_colours(ctx);
        let mut root = hidden(plan, &c);
        let mut bell_node = pulse_bell(plan, &c);
        bell(&mut bell_node.children, plan, &c);
        dress(&mut bell_node.children, plan, &c, ctx.ornateness);
        let marks = life::pattern(plan, &c, life::Skin::of(ctx.seed), ctx.wear);
        let [fast, free] = life::company(plan, &c, kit.errand);
        let worn = [marks, life::frill(plan, &c), fast];
        bell_node.children.extend(thrift(&worn, 7));
        let mut body = pulse_body(plan, &c);
        body.children.push(bell_node);
        tentacles(&mut body.children, plan, &c, ctx.ornateness);
        root.children.push(body);
        root.children.extend(swimmers(plan, &c, free));
        root
    }

    fn feel(&self) -> AirshipFeel {
        // She pulses along: 5 of drive over 0.7 tops out at 7.1 m/s, light,
        // and lazy in a turn.
        AirshipFeel {
            mass_factor: 0.7,
            drive_accel: 5.0,
            yaw_accel: 4.0,
            linear_damping: 0.7,
            angular_damping: 3.5,
        }
    }

    fn fx_mount(&self, _aura: ParticleAura, plan: &HullPlan) -> [f32; 3] {
        // Everything drifts from under her bell, among her tentacles.
        [0.0, plan.z(MARGIN_X) - plan.len(0.10), 0.0]
    }

    fn propulsion(&self) -> Propulsion {
        Propulsion::Sail
    }
}

/// A hidden node at her origin: a dark cube a fiftieth of her length
/// across, inside her bell - her root, and the two that carry her pulse.
fn hidden(plan: &HullPlan, c: &FloaterColours) -> Generator {
    let side = dim(plan.len(0.02));
    prim(cuboid([side; 3], c.dark.clone()), [0.0; 3], id_quat())
}

/// One swing of her pulse, `amount` either side: the heave's metres, the
/// bell's share or a hub's metres - all on one clock, with one phase.
fn beat(amount: f32) -> (Fp, Fp, Fp) {
    (Fp(amount), Fp(PULSE_S), Fp::ZERO)
}

/// Her body: a hidden node that heaves her up and down, [`HEAVE`] either
/// way, at the top of the swing as her bell is at its narrowest.
fn pulse_body(plan: &HullPlan, c: &FloaterColours) -> Generator {
    let (amplitude, period, phase) = beat(plan.len(HEAVE));
    let mut body = hidden(plan, c);
    body.slide = Some(Slide::along(
        [0.0, 1.0, 0.0],
        SlideTerm::Swing {
            amplitude,
            period,
            phase,
        },
    ));
    body
}

/// Her bell's node: hidden on her axis, it swells across it alone and
/// against her heave - [`CONTRACT`] narrower as she rises, as much wider as
/// she sinks - taking everything on and under the bell with it.
fn pulse_bell(plan: &HullPlan, c: &FloaterColours) -> Generator {
    let (amount, period, phase) = beat(-CONTRACT);
    let mut node = hidden(plan, c);
    node.swell = Some(Swell {
        weights: Fp3([1.0, 0.0, 1.0]),
        keep_volume: false,
        terms: vec![SwellTerm::Swing {
            amount,
            period,
            phase,
        }],
    });
    node
}

/// What swims under her, on a hidden hub at her origin that drifts to and
/// fro about her axis.
fn swimmers(plan: &HullPlan, c: &FloaterColours, free: Work) -> Option<Generator> {
    if free.is_empty() {
        return None;
    }
    let mut hub = hidden(plan, c);
    hub.children = bound(&[free]);
    hub.spin = Some(Spin {
        axis: Fp3([0.0, 1.0, 0.0]),
        terms: vec![SpinTerm::Swing {
            amplitude: Fp(DRIFT_DEG),
            period: Fp(DRIFT_S),
            phase: Fp::ZERO,
        }],
    });
    Some(hub)
}

fn bell(kids: &mut Vec<Generator>, plan: &HullPlan, c: &FloaterColours) {
    kids.push(prim(
        sweep(&plan.upright(0.0), BELL_RES, BELL_SAMPLES, c.bell.clone()),
        [0.0; 3],
        id_quat(),
    ));
    // Her radial canals, glowing faintly down the bell.
    for k in 0..CANALS {
        let a = k as f32 / CANALS as f32;
        kids.push(prim(
            with_cut(
                sweep(
                    &plan.upright(plan.len(0.003)),
                    strip_res(BELL_RES, [a, a + CANAL_W]),
                    BELL_SAMPLES,
                    c.canal.clone(),
                ),
                [a, a + CANAL_W],
                [0.08, 1.0],
                0.0,
            ),
            [0.0; 3],
            id_quat(),
        ));
    }
    let ym = plan.z(MARGIN_X);
    let rm = plan.radius(MARGIN_X);
    // The subumbrella: a darker disc just inside the margin.
    kids.push(prim(
        superellipsoid(
            [rm * 0.94, plan.len(0.03), rm * 0.94],
            1.0,
            1.0,
            8,
            32,
            c.under.clone(),
        ),
        [0.0, ym - plan.len(0.012), 0.0],
        id_quat(),
    ));
    // The scalloped margin: a lobe between each pair of canals.
    for k in 0..CANALS * 2 {
        let a = (k as f32 + 0.5) / (CANALS * 2) as f32 * std::f32::consts::TAU;
        kids.push(prim(
            superellipsoid(
                [plan.len(0.10), plan.len(0.035), plan.len(0.05)],
                0.9,
                0.9,
                8,
                12,
                c.margin.clone(),
            ),
            [
                a.cos() * rm * 0.97,
                ym - plan.len(0.02),
                a.sin() * rm * 0.97,
            ],
            quat_xyzw(quat_y(-a)),
        ));
    }
    // Glowing spots on the bell, one between each pair of canals.
    let (ys, rs) = (plan.z(SPOT_X), plan.radius(SPOT_X) - plan.len(0.012));
    for k in 0..CANALS {
        let a = (k as f32 + 0.5) / CANALS as f32 * std::f32::consts::TAU;
        kids.push(prim(
            sphere(plan.len(0.03), 3, c.glow.clone()),
            [a.cos() * rs, ys, a.sin() * rs],
            id_quat(),
        ));
    }
}

/// The bearing of the tentacle `k` about her axis (radians).
fn tentacle_bearing(k: usize) -> f32 {
    (k as f32 + 0.25) / TENTACLES as f32 * std::f32::consts::TAU
}

/// Where the tentacle `k` hangs from.
fn tentacle_root(plan: &HullPlan, k: usize) -> [f32; 3] {
    let (a, rm) = (tentacle_bearing(k), plan.radius(MARGIN_X));
    [
        a.cos() * rm * 0.80,
        plan.z(MARGIN_X) - plan.len(0.01),
        a.sin() * rm * 0.80,
    ]
}

/// The middle of the tentacle `k` at its first bend or its second, at rest,
/// and how thick it is there (radius).
fn tentacle_bend(plan: &HullPlan, k: usize, second: bool) -> (Vec3, f32) {
    let (down, aft, r) = if second {
        (0.55, 0.02, 0.020)
    } else {
        (0.25, -0.05, 0.026)
    };
    let off = Vec3::new(0.0, -plan.len(TENT_LEN) * down, plan.len(aft));
    (Vec3::from(tentacle_root(plan, k)) + off, plan.len(r))
}

fn tentacles(kids: &mut Vec<Generator>, plan: &HullPlan, c: &FloaterColours, tier: OrnatenessTier) {
    let rm = plan.radius(MARGIN_X);
    let l = plan.len(TENT_LEN);
    for k in 0..TENTACLES {
        let a = tentacle_bearing(k);
        let at = tentacle_root(plan, k);
        let mut parts = vec![prim(
            sweep(
                &[
                    ([0.0, plan.len(0.03), 0.0], plan.len(0.030)),
                    ([0.0, -l * 0.25, -plan.len(0.05)], plan.len(0.026)),
                    ([0.0, -l * 0.55, plan.len(0.02)], plan.len(0.020)),
                    ([0.0, -l * 0.80, -plan.len(0.06)], plan.len(0.015)),
                    ([0.0, -l, -plan.len(0.10)], MIN_DIM),
                ],
                10,
                4,
                c.tentacles.clone(),
            ),
            [0.0; 3],
            id_quat(),
        )];
        if tier == OrnatenessTier::Ornate {
            // A bead at the tip, the margin's colour rather than a glow (see
            // the module docs).
            parts.push(prim(
                sphere(plan.len(0.018), 3, c.margin.clone()),
                [0.0, -l, -plan.len(0.10)],
                id_quat(),
            ));
        }
        let mut hub = hidden(plan, c);
        hub.transform.translation = Fp3(at);
        hub.children = parts;
        // Out along her bearing as her bell opens, in as it draws in: the
        // bell's own amount times the hub's radius, so it rides the rim.
        let (amplitude, period, phase) = beat(-CONTRACT * rm * 0.80);
        hub.slide = Some(Slide::along(
            [a.cos(), 0.0, a.sin()],
            SlideTerm::Swing {
                amplitude,
                period,
                phase,
            },
        ));
        hub.spin = Some(Spin {
            axis: Fp3([1.0, 0.0, 0.0]),
            terms: vec![
                SpinTerm::Swing {
                    amplitude: Fp(SWING_DEG),
                    period: Fp(SWING_S),
                    phase: Fp(45.0 * k as f32),
                },
                SpinTerm::Lean {
                    gain: Fp(LEAN_GAIN),
                    period: Fp(LEAN_S),
                },
            ],
        });
        kids.push(hub);
    }
}

fn dress(kids: &mut Vec<Generator>, plan: &HullPlan, c: &FloaterColours, tier: OrnatenessTier) {
    if tier == OrnatenessTier::Plain {
        return;
    }
    let ym = plan.z(MARGIN_X);
    // Four oral arms from the bell's middle, frilled and glowing.
    let l = plan.len(0.70);
    for k in 0..4 {
        let a = (k as f32 + 0.5) / 4.0 * std::f32::consts::TAU;
        let (ox, oz) = (a.cos() * plan.len(0.10), a.sin() * plan.len(0.10));
        let elbow = [ox * 1.3, ym - l * 0.35, oz * 1.3];
        let arm = prim(
            sweep(
                &[
                    ([ox, ym + plan.len(0.02), oz], plan.len(0.055)),
                    (elbow, plan.len(0.045)),
                    ([ox * 0.9, ym - l * 0.70, oz * 0.9], plan.len(0.032)),
                    ([ox * 1.2, ym - l, oz * 1.2], plan.len(0.016)),
                ],
                12,
                4,
                c.canal.clone(),
            ),
            [0.0; 3],
            id_quat(),
        );
        // One light under her bell, on the first arm where its sweep passes
        // through its second station: it breathes at her pulse's period.
        kids.push(if k == 0 {
            lights::breath(arm, elbow, PULSE_S)
        } else {
            arm
        });
    }
    if tier == OrnatenessTier::Ornate {
        // A crown of glowing nodules round the bell's top.
        let (yc, rc) = (plan.z(0.14), plan.radius(0.14) - plan.len(0.01));
        for k in 0..5 {
            let a = k as f32 / 5.0 * std::f32::consts::TAU;
            kids.push(prim(
                sphere(plan.len(0.035), 3, c.glow.clone()),
                [a.cos() * rc, yc + plan.len(0.01), a.sin() * rc],
                id_quat(),
            ));
        }
    }
}

#[cfg(any(test, feature = "test-kit"))]
pub mod drawn {
    //! Her as the game's tests ask for her: they turn her by its own spinners (`craft_tests::floater`).

    use super::super::swept_bounds;
    use super::*;
    use crate::measure::Bounds;

    pub const TENTACLES: usize = super::TENTACLES;
    pub const PULSE_S: f32 = super::PULSE_S;
    pub const CONTRACT: f32 = super::CONTRACT;

    /// One floater as she is drawn, and the numbers of her plan her pulse is held against (m, her own frame).
    pub struct Drawn {
        pub root: Generator,
        /// How far she heaves up and sinks back.
        pub heave: f32,
        /// Where her bell's margin stands on her axis, and how far out it is.
        pub margin_y: f32,
        pub margin_radius: f32,
    }

    /// `seed`'s floater at `bp` on `tier`, whatever the seed itself would roll.
    pub fn built(seed: u64, bp: &AirshipBlueprint, tier: OrnatenessTier) -> Drawn {
        let mut ctx = PartCtx::for_seed(seed);
        ctx.ornateness = tier;
        let plan = Floater.plan(bp);
        Drawn {
            root: Floater.build(&ctx, &SkyKit::for_seed(ctx.seed), &plan),
            heave: plan.len(HEAVE),
            margin_y: plan.z(MARGIN_X),
            margin_radius: plan.radius(MARGIN_X),
        }
    }

    /// The box she is held in, through every pose of hers.
    pub fn box_of(root: &Generator) -> Bounds {
        swept_bounds(root)
    }

    /// The tier `seed` is dressed on.
    pub fn tier_of(seed: u64) -> OrnatenessTier {
        PartCtx::for_seed(seed).ornateness
    }
}
