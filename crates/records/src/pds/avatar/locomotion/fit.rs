//! The on-foot preset sized from the body it carries (#1802, owner decisions
//! D2 and D4; #1875 for winged bodies): [`fit_on_foot`].
//!
//! A person is sized by their stature, as seeded defaults have been since
//! #1060 - the rule moved here unchanged, to the bit, so a seeded person's
//! record is the one it always was. A four-legged beast is sized from its
//! own trunk, read off the engine's rig of its skeleton with no mesh built:
//! a capsule lying along the trunk from girdle to girdle, at a radius of half
//! the trunk's depth, and the run, the mass and the jump that body's size
//! gives it. A winged body is sized by its sort's posture - a bat or a glider
//! as a beast is, a bird standing upright in a capsule as tall as it is - and
//! given the `flight` section its body flies by, its wingbeat
//! the engine's own. An insect, a spider or a scorpion lies in a capsule along
//! its body as well, cut from what of it is no leg, feeler or wing, and one with
//! wings flies by them.

use symbios_avatar::anim::Flier;
use symbios_avatar::anim::crawl::Crawl;
use symbios_avatar::anim::winged::flight::RATE_EXPONENT;
use symbios_avatar::plan::Zone;
use symbios_avatar::{Archetype, Rig, Speed, WingedFamily};

use super::flight::REFERENCE_HEIGHT_M;
use super::{FlightParams, HumanoidParams, LocomotionPreset, OnFootShape};
use crate::pds::avatar::{EngineAvatarRecord, RiggedKind};
use crate::pds::types::Fp;

/// The stature a body plan this build cannot read is sized at (m): the canon
/// figure the preset's own default collider was cut for, which is also the
/// person the engine draws for it.
const UNKNOWN_STATURE: f32 = 1.7;

/// The Froude number a beast runs at - Shift, the record's `walk_speed` - on
/// its own hip height (#1802, owner decision D4): the default person's own run,
/// the preset's 5.0 m/s on that body's 0.71 m leg, so the run key asks every
/// body for the same dimensionless speed and a cat and a horse each get
/// their own metres a second of it. A canter on four legs, between the
/// engine's trot-to-canter change at 2.5 and its gallop at 4.0. Pinned to
/// that derivation by `the_beasts_run_is_the_default_persons`. A winged body
/// runs at it too, on its own legs (#1875).
pub(crate) const RUN_FROUDE: f32 = 3.586;

/// How much each sort can flap (#1875, research-11 section 8.4): a bird
/// fully, a bat about 0.7, a glider not at all (the owner's decision on #1859:
/// a glider only glides, off a strong leap); a griffin as a bird, and so the
/// dragon that swims through the air, which beats with its whole body (#2132),
/// and a person with wings, whichever they are and however small.
/// An insect fully as well.
fn flap_power(by: Flier) -> f32 {
    match by {
        Flier::Bat => WEAKEST_PUSH,
        _ if !by.flaps() => 0.0,
        _ => 1.0,
    }
}

/// The least that one flying at full power is pushed by its beats (m/s, a
/// second), about an eagle's own (#2132). By its size alone a dragon was pushed
/// 4.2 and climbed 0.4 m/s with the flap key held, a pegasus half a metre: a
/// weary sight, where an owl makes 1.2.
const LEAST_PUSH: f32 = 6.0;

/// The least a winged body that flaps pushes each beat by, as a share of a
/// full-power beat (#1877): a bat's power. The flap key pushes `beat_speed`
/// times the power, and a cross a glider shares half of flaps at 0.35 to
/// 0.51 - pushed by that alone, it beat along at its stall and came down,
/// spending stamina: a bird-led one climbing -0.02 m/s at 1.3 against a
/// 3.2 m/s stall, a bat-led one 0.2 at 1.8 against 2.0. So a weaker flapper's
/// `beat_speed` is raised to push as a bat's power does, and its power still
/// spends its stamina sooner: a bird, a bat and every cross at or over a
/// bat's power are fitted as they were.
const WEAKEST_PUSH: f32 = 0.7;

/// How much harder than a flapper of its stand a winged body that cannot
/// flap takes off (#1877, the owner's decision on #1859: "the glider
/// glide-only with a strong leap"), on top of the prototype's own glider's
/// leap (`flight::GLIDER_LEAP`). With a flapper's take-off a glider leapt
/// 0.35 m from level ground and was down 0.61 s later, never gliding; twice
/// it, it leaps about 1.35 m and glides about 3.7 m.
const GLIDER_TAKEOFF: f32 = 2.0;

/// How slowly an insect flies beside a bird as tall: the speed it goes at and the
/// one a bird of its size would stall at, as shares of that bird's. It hovers
/// (`flight::hover`), and circles a flower where a crow would fall.
const INSECT_SPEEDS: [f32; 2] = [0.9, 0.5];

/// For how long an insect can climb before it has to rest its wings, in
/// seconds. A stamina is counted in beats, and a bee makes eleven a second: a
/// bird's two dozen would have it down after two.
const INSECT_BEATS_FOR: f32 = 25.0;

/// How many beats an insect's stamina holds at `rate` beats a second.
fn insect_beats(rate: Fp) -> Fp {
    Fp(rate.0 * INSECT_BEATS_FOR).on_wire()
}

/// What `body` stands on when it goes on foot: `base` with the collider and
/// everything sized by the body refitted, and every other tuning - the
/// dampings, the controller's rates, the water speeds - kept.
///
/// * **A person** (and a body plan this build cannot read) gets the capsule
///   the stature rule gives - upright, a tenth of the stature and a little
///   more for its radius - and nothing else of `base` moves, but that one who
///   wears wings gets the `flight` section they fly by.
/// * **A four-legged beast** gets a capsule lying along its trunk
///   ([`OnFootShape::Lying`]): its length the span from the hind girdle to
///   the fore, its radius half the trunk's depth between them, its middle
///   the girdles' midpoint, and the shape's height the top of the trunk
///   over the feet, which its water depths are shares of. The run is
///   `RUN_FROUDE` on its hip height; the mass is the default person's mass for
///   the default person's capsule, scaled by the volume of this one; the
///   jump impulse keeps the default person's change of speed on that mass
///   as the record's clamps hold it, so every body jumps as high as they
///   let it. Each is
///   quantised onto the wire's grid as it is fitted, so the record a peer
///   decodes is the one this client stands on. One that flies, on the wings
///   its species has or its owner gave it, gets a `flight` section as a winged
///   body does (#2132). A beast whose skeleton does not rig keeps `base`. A dinosaur
///   that goes on its hind legs is one too: its trunk lies as level over them.
/// * **An insect, a spider or a scorpion** gets a capsule lying along its body
///   from the end of its hind part to its head, as thick as its trunk, and is
///   sized from it as a beast is, its run by how far its legs reach.
/// * **A winged body** (#1875) is fitted by its sort's posture. A bat or a
///   glider goes on four legs and is fitted as a beast is. A bird stands
///   upright in a capsule of its own: as tall as the bird stands to the top of
///   its head, its radius half its trunk's width, and the run, the mass and the
///   jump sized as a beast's are. Not by the
///   stature rule, whose clamps would stand a 0.3 m bird in a 0.76 m
///   capsule; the record's own floors hold it instead, so a body under about
///   0.2 m is the one thing taller than the capsule it stands in. Either way
///   it is given the `flight` section its body flies by ([`winged_flight`]),
///   keeping the handling of one `base` already carries
///   ([`FlightParams::keep_handling`]). A winged body whose skeleton does not
///   rig keeps `base`.
///
/// Sized from the rig the engine roots its skeleton in, without a mesh:
/// meshing a body to measure one costs about a second, and this runs on
/// every edit of the body (D3).
pub fn fit_on_foot(body: &EngineAvatarRecord, base: &HumanoidParams) -> HumanoidParams {
    match (RiggedKind::of_record(body), &body.archetype) {
        (RiggedKind::Beast, _) => beast(body, base).unwrap_or_else(|| base.clone()),
        (RiggedKind::Bug, _) => bug(body, base).unwrap_or_else(|| base.clone()),
        (RiggedKind::Winged(sort), _) => winged(body, sort, base).unwrap_or_else(|| base.clone()),
        (_, Archetype::Humanoid(params)) => flying(body, person(params.height, base), base),
        _ => person(UNKNOWN_STATURE, base),
    }
}

/// The stature rule (#1060), as `vehicles::humanoid_locomotion` wrote
/// it: a person is roughly a tenth of their height across the shoulders, and
/// the clamp keeps a rolled extreme inside collider sanity.
fn person(stature: f32, base: &HumanoidParams) -> HumanoidParams {
    let mut p = base.clone();
    p.capsule_radius = Fp((stature * 0.11).clamp(0.18, 0.34));
    p.capsule_length = Fp((stature - 2.0 * p.capsule_radius.0).max(0.4));
    p.shape = OnFootShape::Upright;
    p
}

/// A beast's fit, or `None` for a skeleton the engine cannot rig or one with
/// no girdle for a fore or a hind leg.
fn beast(body: &EngineAvatarRecord, base: &HumanoidParams) -> Option<HumanoidParams> {
    let rig = Rig::from_skeleton(&body.skeleton()).ok()?;
    Some(flying(body, lying(&rig, base)?, base))
}

/// The capsule lying along `rig`'s trunk, and what its size gives it: a
/// beast's fit, and a bat's or a glider's.
fn lying(rig: &Rig, base: &HumanoidParams) -> Option<HumanoidParams> {
    let trunk = Trunk::of(rig)?;
    let mut p = base.clone();
    trunk.lies_in(&mut p);
    let run = Speed::from_froude(RUN_FROUDE).metres_per_second(rig);
    sized(&mut p, run, trunk.radius, trunk.span);
    Some(p)
}

/// An insect's, a spider's or a scorpion's fit, or `None` for a body that is none
/// or does not rig.
fn bug(body: &EngineAvatarRecord, base: &HumanoidParams) -> Option<HumanoidParams> {
    let crawl = body.crawl()?;
    let trunk = Trunk::of_a_bug(&crawl)?;
    let mut p = base.clone();
    trunk.lies_in(&mut p);
    // The engine paces its steps by how far its feet stand out from their hips,
    // which it reads off the crawl: a skeleton alone does not say it.
    let mut rig = Rig::from_skeleton(&body.skeleton()).ok()?;
    rig.crawl = Some(crawl);
    let run = Speed::from_froude(RUN_FROUDE).metres_per_second(&rig);
    sized(&mut p, run, trunk.radius, trunk.span);
    if body.flier().is_none() {
        // A section was sized for the wings of what it was before.
        p.flight = None;
    }
    Some(flying(body, p, base))
}

/// `p`'s run, mass and jump sized by a body that runs `run` metres a second,
/// whose collider is a capsule of `radius` and `length`: the mass is the default
/// person's for the default person's capsule, scaled by this one's volume; the
/// jump the default person's change of speed on the mass as the record holds it.
fn sized(p: &mut HumanoidParams, run: f32, radius: f32, length: f32) {
    let person = HumanoidParams::default();
    let mass = person.mass.0 * capsule_volume(radius, length)
        / capsule_volume(person.capsule_radius.0, person.capsule_length.0);
    p.mass = Fp(mass).on_wire();
    p.walk_speed = Fp(run).on_wire();
    // Clamped as the record is, and the shape quantised with it, so the fit
    // round-trips the wire unchanged.
    p.sanitize();
    // The jump from the mass as the record holds it: a body lighter than
    // its floor weighs the floor, and one cut from the mass it would have
    // had left the ground at a fraction of the speed. Clamped in its turn,
    // which on the heaviest bodies is the most the record allows.
    p.jump_impulse = Fp(p.mass.0 * person.jump_impulse.0 / person.mass.0).on_wire();
    p.sanitize();
}

/// A winged body's fit (#1875), or `None` for a skeleton the engine cannot
/// rig: by its sort's posture, with the flight section its body flies by
/// ([`flying`]).
fn winged(
    body: &EngineAvatarRecord,
    sort: WingedFamily,
    base: &HumanoidParams,
) -> Option<HumanoidParams> {
    let rig = Rig::from_skeleton(&body.skeleton()).ok()?;
    let p = match sort {
        WingedFamily::Bird => upright(&rig, base)?,
        WingedFamily::Bat | WingedFamily::Glider => lying(&rig, base)?,
    };
    Some(flying(body, p, base))
}

/// `p` with the flight section `body` flies by, where it flies: the numbers it
/// sizes afresh, and the handling of a section `base` already carries kept
/// ([`FlightParams::keep_handling`]).
fn flying(
    body: &EngineAvatarRecord,
    mut p: HumanoidParams,
    base: &HumanoidParams,
) -> HumanoidParams {
    let Some(by) = body.flier() else {
        return p;
    };
    let mut flight = winged_flight(by, body.wingbeat(), p.stand_height());
    if let Some(owned) = &base.flight {
        let its_own = flight.stamina_beats;
        flight.keep_handling(owned);
        // A stamina nobody tuned is the body's: a crow's two dozen beats would
        // have the bee it is made down again at once, and a bee's three hundred
        // carry a crow for minutes.
        let untouched = [
            FlightParams::default().stamina_beats,
            insect_beats(owned.wingbeat_rate),
        ];
        if untouched.contains(&owned.stamina_beats) {
            flight.stamina_beats = its_own;
        }
    }
    p.flight = Some(flight);
    p.sanitize();
    p
}

/// The upright capsule a bird stands in (#1875), and what its size
/// gives it: as tall as the body stands, to the top of its head, and as wide
/// as its trunk. `None` for a rig with no trunk.
fn upright(rig: &Rig, base: &HumanoidParams) -> Option<HumanoidParams> {
    let is_trunk = |zone: Zone| matches!(zone, Zone::Pelvis | Zone::Abdomen | Zone::Chest);
    let drawn = rig.joints.iter().filter(|joint| !joint.marker);
    // A joint's reach up is its radius times its section's `y`, as a beast's
    // trunk depth is read ([`Trunk::of`]); across, its section's `x`.
    let top = drawn
        .clone()
        .map(|joint| joint.position.y + joint.radius * joint.scale.y)
        .fold(f32::MIN, f32::max);
    let half_width = drawn
        .filter(|joint| is_trunk(joint.zone))
        .map(|joint| joint.position.x.abs() + joint.radius * joint.scale.x)
        .fold(f32::MIN, f32::max);
    if !(top > 0.0 && half_width > 0.0) {
        return None;
    }
    let radius = half_width.min(top * 0.5);
    let length = top - 2.0 * radius;
    let mut p = base.clone();
    p.capsule_radius = Fp(radius).on_wire();
    p.capsule_length = Fp(length).on_wire();
    p.shape = OnFootShape::Upright;
    let run = Speed::from_froude(RUN_FROUDE).metres_per_second(rig);
    sized(&mut p, run, radius, length);
    Some(p)
}

/// The flight section a body flies by (#1875), standing `stand_height` m tall:
/// [`FlightParams::for_height`]'s speeds, its flap power by its sort
/// ([`flap_power`]), and its wingbeat `rate` the engine's own
/// ([`EngineAvatarRecord::wingbeat`]). The two wingbeat laws differ -
/// `for_height` keys the beat on how tall the collider stands, the engine on
/// the trunk's length - and left unfitted the flap key's beat ran about 1.7
/// times the one the wings are drawn at.
///
/// **A beat's push keeps the push a second `for_height` gives** (#1877): the
/// flap key beats `beat_speed` at `wingbeat_rate`, so a slower beat pushes
/// that much harder each time. Set to the engine's beat alone, a bat's
/// (2.6 a second against the 8.6 `for_height` gives a body standing 0.21 m)
/// pushed a third as hard: its take-off fell back before the stall speed
/// and it flapped along the ground, never flying. Kept, a bat climbs about
/// 1.7 m/s and glides at its trim; an owl 1.05 against 0.78, near the
/// stand-in's metre a second the prototype was accepted at.
///
/// **A bird is as large as its trunk says, not as it stands** (#2131): the
/// half of a flamingo is legs, and taken by its 1.4 m it flapped along the
/// ground under its stall. The engine's beat is that measure, so a bird's
/// speeds are read off it.
///
/// **A weak flapper pushes as a bat's power does** ([`WEAKEST_PUSH`]), **a
/// heavy one as a middling bird** ([`LEAST_PUSH`]), and **a body that cannot flap
/// leaps** ([`GLIDER_TAKEOFF`]).
fn winged_flight(by: Flier, rate: Option<f32>, stand_height: f32) -> FlightParams {
    let rate = rate.filter(|rate| *rate > 0.0);
    let height = match (by, rate) {
        (Flier::Bird, Some(rate)) => {
            let own = FlightParams::for_height(REFERENCE_HEIGHT_M).wingbeat_rate.0;
            REFERENCE_HEIGHT_M * (rate / own).powf(1.0 / RATE_EXPONENT)
        }
        _ => stand_height,
    };
    let mut flight = FlightParams::for_height(height);
    flight.flight_power = Fp(flap_power(by));
    if let Some(rate) = rate {
        flight.beat_speed = Fp(flight.beat_speed.0 * flight.wingbeat_rate.0 / rate);
        flight.wingbeat_rate = Fp(rate);
    }
    if flight.can_flap() {
        flight.beat_speed =
            Fp(flight.beat_speed.0 * (WEAKEST_PUSH / flight.flight_power.0).max(1.0));
        if by == Flier::Insect {
            let [trim, stall] = INSECT_SPEEDS;
            flight.trim_speed = Fp(flight.trim_speed.0 * trim);
            flight.stall_speed = Fp(flight.stall_speed.0 * stall);
            flight.stamina_beats = insect_beats(flight.wingbeat_rate);
        }
        if by != Flier::Bat {
            let least = LEAST_PUSH / flight.wingbeat_rate.0;
            flight.beat_speed = Fp(flight.beat_speed.0.max(least));
        }
    } else {
        flight.takeoff_speed = Fp(flight.takeoff_speed.0 * GLIDER_TAKEOFF);
    }
    flight.sanitize();
    flight
}

/// A beast's trunk, as its collider is cut from it (m).
#[derive(Clone, Copy, Debug, PartialEq)]
struct Trunk {
    /// The span from the hind girdle to the fore, along the body.
    span: f32,
    /// Half the trunk's depth between them: its back's top to its belly.
    radius: f32,
    /// The top of the trunk over the feet.
    top: f32,
    /// The girdles' midpoint along the body, ahead of the rig's origin: the
    /// capsule's middle.
    middle: f32,
}

impl Trunk {
    /// `p`'s collider, lying along it.
    fn lies_in(&self, p: &mut HumanoidParams) {
        p.capsule_radius = Fp(self.radius).on_wire();
        p.capsule_length = Fp(self.span).on_wire();
        p.shape = OnFootShape::Lying {
            height: Fp(self.top),
            ahead: Fp(self.middle),
        };
    }

    /// An insect's or a spider's, by the engine's own measure of it: from the end
    /// of its hind part to the front of its head, no leg, feeler, wing or
    /// scorpion's tail counted, and as thick as it is from its back to its belly,
    /// or for a flat one, a scorpion, to the half of its breadth.
    fn of_a_bug(crawl: &Crawl) -> Option<Self> {
        let [back, front] = crawl.ends;
        let long = front - back;
        let deep = crawl.tall * (1.0 - crawl.down);
        let radius = (0.5 * deep).max(0.5 * crawl.wide).min(0.5 * long);
        (radius > 0.0).then_some(Self {
            span: long - 2.0 * radius,
            radius,
            top: crawl.tall,
            middle: (back + front) * 0.5,
        })
    }

    /// Read off `rig`: the girdles are the trunk joints its legs hang from,
    /// and the depth is the reach of every trunk ring between them, up and
    /// down, through its own section (a ring's vertical reach is its radius
    /// times its section's `y`, [`symbios_avatar::rig::Joint::scale`]).
    fn of(rig: &Rig) -> Option<Self> {
        let is_trunk = |zone: Zone| matches!(zone, Zone::Pelvis | Zone::Abdomen | Zone::Chest);
        let girdle = |fore: bool| {
            rig.joints
                .iter()
                .find_map(|joint| match (joint.zone, joint.parent) {
                    (Zone::UpperLimb(limb), Some(parent))
                        if limb.is_fore() == fore && is_trunk(rig.joints[parent].zone) =>
                    {
                        Some(rig.joints[parent].position.z)
                    }
                    _ => None,
                })
        };
        let (hind, fore) = (girdle(false)?, girdle(true)?);
        let (back, front) = (hind.min(fore), hind.max(fore));
        let (mut top, mut bottom) = (f32::MIN, f32::MAX);
        for joint in &rig.joints {
            let z = joint.position.z;
            if is_trunk(joint.zone) && !joint.marker && (back..=front).contains(&z) {
                let reach = joint.radius * joint.scale.y;
                top = top.max(joint.position.y + reach);
                bottom = bottom.min(joint.position.y - reach);
            }
        }
        (top > bottom).then_some(Self {
            span: front - back,
            radius: (top - bottom) * 0.5,
            top,
            middle: (back + front) * 0.5,
        })
    }
}

/// A beast's lying capsule in its rig's frame (#1833): the collider
/// [`fit_on_foot`] cuts from this same rig, its axis level along the body's
/// `z` from girdle to girdle at its own radius over the rig's floor, so its
/// underside is the floor at `y = 0`.
///
/// What a body with no collider of its own is asked about as though it had
/// one - a peer, whose chassis is played out rather than simulated, and the
/// render tool's walker: what that capsule would rest on, and where.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LyingCapsule {
    /// The capsule's radius, and its axis' height over the floor.
    pub radius: f32,
    /// Where its axis starts and ends along the rig's `z`: the girdles.
    pub from: f32,
    pub to: f32,
}

impl LyingCapsule {
    /// `rig`'s, or `None` for a rig with no trunk to lie along.
    pub fn of(rig: &Rig) -> Option<Self> {
        let trunk = match &rig.crawl {
            Some(crawl) => Trunk::of_a_bug(crawl)?,
            None => Trunk::of(rig)?,
        };
        let half = trunk.span * 0.5;
        Some(Self {
            radius: trunk.radius,
            from: trunk.middle - half,
            to: trunk.middle + half,
        })
    }

    /// The capsule as a collider in the rig's frame, its underside on the
    /// floor.
    pub fn collider(&self) -> avian3d::prelude::Collider {
        let axis = |z: f32| bevy::math::Vec3::new(0.0, self.radius, z);
        avian3d::prelude::Collider::capsule_endpoints(self.radius, axis(self.from), axis(self.to))
    }
}

/// A capsule's volume (m³): its cylinder and the sphere its two ends make.
fn capsule_volume(radius: f32, length: f32) -> f32 {
    std::f32::consts::PI * radius * radius * (length + radius * 4.0 / 3.0)
}

/// Whether the on-foot preset `p` carries a four-legged beast under `body`
/// (#1803, #1804): a four-legged body always, a person never, an insect or a
/// spider never, which has its own words ([`bug_on_foot`]), a winged body
/// never - a bat or a glider goes on four legs and lies on a beast's capsule,
/// but is framed as a winged body (#1875), told a winged body's words (#1878,
/// `crate::player::emote::WingedEmote`) and dressed at a winged body's
/// sockets (#1879, `crate::pds::avatar::WINGED_SOCKETS`) - and otherwise - a
/// body this build cannot read, or none resolved yet - whether the preset
/// lies. The BODY's kind, not the preset's
/// shape: a person under a lying preset someone else saved is a person.
pub fn carries_beast(body: Option<&EngineAvatarRecord>, p: &HumanoidParams) -> bool {
    match body.map(RiggedKind::of_record) {
        Some(RiggedKind::Beast) => true,
        Some(RiggedKind::Person | RiggedKind::Bug | RiggedKind::Winged(_)) => false,
        Some(RiggedKind::Unknown) | None => p.is_lying(),
    }
}

/// The body `record` wears, when it is a rigged one and resolved.
fn worn_body(record: &crate::pds::AvatarRecord) -> Option<&EngineAvatarRecord> {
    record
        .body
        .rigged_ref()
        .and_then(|rig| rig.resolved.as_ref())
        .map(|resolved| &resolved.body)
}

/// The on-foot preset of `record` when it carries a four-legged beast
/// ([`carries_beast`], over the body the record resolves), and `None` for a
/// person, a winged body, a vehicle and a preset this build cannot read
/// (#1804): what the camera asks before it frames a body as a beast's.
pub fn beast_on_foot(record: &crate::pds::AvatarRecord) -> Option<&HumanoidParams> {
    let super::LocomotionConfig::Humanoid(p) = &record.locomotion else {
        return None;
    };
    carries_beast(worn_body(record), p).then_some(&**p)
}

/// The on-foot preset of `record` when the body it resolves is a winged one
/// (#1875), and `None` for any other body, a vehicle and a body not resolved
/// yet: what the agent's status and the chat's gesture hint ask.
pub fn winged_on_foot(record: &crate::pds::AvatarRecord) -> Option<&HumanoidParams> {
    let super::LocomotionConfig::Humanoid(p) = &record.locomotion else {
        return None;
    };
    worn_body(record)
        .is_some_and(|body| RiggedKind::of_record(body).is_winged())
        .then_some(&**p)
}

/// The on-foot preset of `record` when the body it resolves is an insect, a spider
/// or a scorpion, whether or not it has wings; `None` for any other body, a
/// vehicle and a body not resolved yet.
pub fn bug_on_foot(record: &crate::pds::AvatarRecord) -> Option<&HumanoidParams> {
    let super::LocomotionConfig::Humanoid(p) = &record.locomotion else {
        return None;
    };
    worn_body(record)
        .is_some_and(|body| RiggedKind::of_record(body) == RiggedKind::Bug)
        .then_some(&**p)
}

/// Whether `body` flies by what it is or was given: a bird, a bat, a glider, a
/// griffin, a wolf or a person with wings (#2132). One without any may carry a
/// flight section all the same (#1861).
pub fn flies_by_itself(body: &EngineAvatarRecord) -> bool {
    body.flier().is_some()
}

/// How the body `record` wears flies, if it does ([`flies_by_itself`]).
pub fn worn_flier(record: &crate::pds::AvatarRecord) -> Option<Flier> {
    worn_body(record).and_then(EngineAvatarRecord::flier)
}

/// How far a collider may be off the one its body takes and still be its own:
/// this share of how tall the body stands, and this much more (m), which is the
/// wire's grid and an engine's last touch on a species.
const OWN_COLLIDER: (f32, f32) = (0.02, 0.005);

/// How far a run or a jump carried over from another body may be off the new
/// body's own and still be taken for it.
const OWN_PACE: f32 = 0.2;

/// Whether `p` stands on the collider of another body than the one `fit` was
/// cut for.
fn is_of_another_body(p: &HumanoidParams, fit: &HumanoidParams) -> bool {
    let off = OWN_COLLIDER.0 * fit.stand_height() + OWN_COLLIDER.1;
    let far = |own: Fp, other: Fp| (own.0 - other.0).abs() > off;
    let shape = match (&p.shape, &fit.shape) {
        (
            OnFootShape::Lying { height, ahead },
            OnFootShape::Lying {
                height: tall,
                ahead: before,
            },
        ) => far(*height, *tall) || far(*ahead, *before),
        _ => p.is_lying() != fit.is_lying(),
    };
    shape || far(p.capsule_radius, fit.capsule_radius) || far(p.capsule_length, fit.capsule_length)
}

/// `fit` for a body that takes the place of the one `p` was cut for: it runs as
/// fast for its size as that one did and jumps as high. Within [`OWN_PACE`] of
/// what the new body does by itself that is what it does: nobody had tuned it.
fn carried_over(p: &HumanoidParams, mut fit: HumanoidParams) -> HumanoidParams {
    let own = |carried: f32, own: Fp| {
        if (carried - own.0).abs() <= OWN_PACE * own.0 || !carried.is_finite() {
            own
        } else {
            Fp(carried).on_wire()
        }
    };
    let taller = fit.stand_height() / p.stand_height().max(f32::EPSILON);
    fit.walk_speed = own(p.walk_speed.0 * taller.sqrt(), fit.walk_speed);
    let heavier = fit.mass.0 / p.mass.0.max(f32::EPSILON);
    fit.jump_impulse = own(p.jump_impulse.0 * heavier, fit.jump_impulse);
    fit.sanitize();
    fit
}

/// Stand an on-foot record back on the shape its body takes (#1802, #1803):
/// the defence against a preset and a body written apart.
///
/// * **A four-legged beast whose preset is not lying** - a client older
///   than the shape reads a lying record, drops the key it does not know
///   and writes it back upright, leaving the beast hung from a person's
///   upright capsule as tall as its trunk is long, 2.28 m on a horse - is
///   refitted to its body ([`fit_on_foot`]).
/// * **A person whose preset lies** - a wardrobe entry re-saved as a person
///   by another app or the standalone viewer, under a record still carrying
///   the beast's collider - is stood up by [`follow`]'s person rule: the
///   stature rule's capsule, and the default person's mass, jump and run,
///   which the beast's fit had replaced. A flight section, which a person
///   may wear (#1861), is kept.
/// * **A winged body** (#1875) whose preset lies or stands against its
///   sort's posture - a client older than the shape dropped a bat's - is
///   refitted to its body. One whose collider is its own but whose flight
///   section is gone - a client older than the section
///   dropped the key it did not know (#1861) - gets back the section its body
///   flies by ([`fit_on_foot`]'s), and nothing else of its preset moves. So does
///   a person standing in wings, who was saved before they carried anybody. A
///   winged body's kind can be read off its record, so its section can be
///   given back; a generator body's visuals are no sound witness of wings,
///   and nothing gives one a section it was not given.
/// * **A beast or a winged body on another body's collider** (#2131): saved
///   before there were species, its body is read as the nearest one, and an owl
///   that stood 2.7 m is an eagle owl of 1.2 m now. It walked, swam and was
///   filmed as the larger bird until its body was next edited. It is refitted,
///   and runs and jumps as it did for its size ([`carried_over`]).
///
/// Says whether it refitted. A person standing without wings, a beast and a winged
/// body on a collider of their own, a body this build cannot read, a vehicle and a
/// body not resolved yet are left as they are.
///
/// **Everybody runs it on every record they read**
/// ([`crate::pds::fetch_avatar_record`]), and the owner's client where its own
/// is installed. The collider says how far below its chassis a body hangs: were
/// it the owner's client alone that put it right, who joined them later and
/// read what is published would see the owl sunk 0.7 m into the ground. Every
/// fit is deterministic, so all arrive at the same one, and a record refitted
/// twice is refitted to the same bytes.
pub fn restore_body_shape(record: &mut crate::pds::AvatarRecord) -> bool {
    let Some(body) = worn_body(record) else {
        return false;
    };
    let super::LocomotionConfig::Humanoid(p) = &record.locomotion else {
        return false;
    };
    let kind = RiggedKind::of_record(body);
    let fit = match kind {
        RiggedKind::Person if p.is_lying() => follow(body, None, p, &mut None),
        // Their collider is theirs, and their wings are not looked at again.
        RiggedKind::Person if !p.flies() && flies_by_itself(body) => {
            Some(flying(body, (**p).clone(), p))
        }
        RiggedKind::Beast | RiggedKind::Bug | RiggedKind::Winged(_) => {
            let level = kind.lies_level();
            let fit = fit_on_foot(body, p);
            if p.is_lying() != level {
                Some(fit).filter(|fit| fit.is_lying() == level)
            } else if is_of_another_body(p, &fit) {
                Some(carried_over(p, fit))
            } else if !p.flies() && flies_by_itself(body) {
                fit.flight.map(|flight| HumanoidParams {
                    flight: Some(flight),
                    ..(**p).clone()
                })
            } else {
                None
            }
        }
        _ => None,
    };
    let Some(fit) = fit else {
        return false;
    };
    record.locomotion = fit.into_config();
    true
}

/// A tuned beast's run as it is carried across a run of edits of its body
/// (#1803): the run its owner left, the run the body they left it on
/// derives, and the run the carry last wrote.
///
/// The editor holds one across frames, so a drag of a body slider scales
/// the owner's run from where they left it on every frame rather than from
/// the frame before. Scaling from the frame before compounded one rounding
/// onto the wire's grid per frame: thirty steps out and thirty back on a
/// beast's height returned its tuned run 8.486 m/s as 8.4859. From the
/// anchor the run is a function of the body alone, so a body brought back
/// derives the anchor's own run, bit for bit, and gets the owner's back.
/// It is held only while the record still runs at what the carry wrote:
/// a run the owner set since, or an undo, starts a new one.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RunAnchor {
    /// The run the owner left.
    run: Fp,
    /// What the body they left it on derives.
    derived: Fp,
    /// The run the carry last wrote.
    written: Fp,
}

impl RunAnchor {
    /// The anchor a record running at `run` is carried from: `held` while
    /// the record still runs at what it wrote, else a new one from the body
    /// before the edit, which derives `was` - `None` when that body does
    /// not rig, and so says nothing about whether `run` was tuned.
    fn read(held: Option<Self>, run: Fp, was: Option<Fp>) -> Option<Self> {
        held.filter(|anchor| anchor.written == run).or_else(|| {
            was.map(|derived| Self {
                run,
                derived,
                written: run,
            })
        })
    }

    /// The run a record running at `run` gets on a body that derives `now`,
    /// carried from `held`; with no anchor to carry it from - the body
    /// before the edit did not rig - the owner's run as it is, since
    /// nothing says it was the old body's own rather than tuned.
    fn run_on(held: Option<Self>, run: Fp, now: Fp) -> Fp {
        held.map_or(run, |held| held.carry(now))
    }

    /// The run on a body that derives `now`: the body's own when the owner
    /// never moved theirs off what their body derived, theirs exactly on a
    /// body that derives what theirs did, and theirs scaled by the change
    /// otherwise.
    fn carry(self, now: Fp) -> Fp {
        if self.run == self.derived {
            now
        } else if now == self.derived || self.derived.0 <= 0.0 {
            self.run
        } else {
            Fp(self.run.0 * now.0 / self.derived.0).on_wire()
        }
    }
}

/// The on-foot preset `p` refitted to the body it carries after an edit of
/// that body (#1803, owner decision D3), or `None` when nothing it holds
/// would change. `before` is the body as it was before the edit, `None` when
/// there was none to compare with; `anchor` is what a tuned beast's run is
/// carried from ([`RunAnchor`]), held by the caller across a run of edits.
///
/// * **A beast** gets [`fit_on_foot`]: its collider, its mass and its jump
///   follow the body on every edit. The run follows it too, but as the
///   owner left it: a run the owner never moved off what their body
///   derived is the new body's own, and one they did move keeps its
///   distance from it - their run scaled by the new body's derived run over
///   the one they left it on, so a tuned dog that grows keeps the same
///   canter on longer legs. A run left on a body that does not rig is kept
///   as it is, since nothing says whether it was tuned. A body becoming a
///   beast takes the beast's own run (D4), whatever the person ran at.
/// * **A winged body** (#1875) is followed as a beast is - its collider by
///   its sort's posture, its mass, its jump and the flight numbers
///   its body sizes from the body on every edit, and its run as its owner
///   left it - across a change of sort too, a bird made a bat. The flight
///   section's handling - stamina, recovery, glide ratio, bank, roll and
///   pitch - is its owner's, kept through every edit
///   ([`FlightParams::keep_handling`]). A body becoming winged takes its own
///   run, and its own flight but for the handling of a section it already
///   carried.
/// * **A person whose capsule lies** - a beast that became a person, or a
///   fresh body worn over a beast's preset - stands up on the stature rule,
///   and takes the default person's mass, jump and run: the fit keeps its
///   base's, which were the beast's. **So does a person who was a winged
///   body before the edit** (#1875), section or not: a bird stands in a
///   capsule of its own, which the stature rule replaces. Told by `before`'s
///   kind, never by the preset's section - a person or a beast may fly
///   (#1861), and keeps its section through every edit of its body that leaves
///   it without wings - and only a section sized for wings is dropped: a winged
///   body made a person or a beast flies no more, nor does a wolf or a person
///   whose wings are taken off, whatever they flew by before they were given them.
/// * **A person standing up** keeps their capsule, which is whatever its
///   owner set, through every edit of their body, and their mass, their jump and
///   their run. Their flight section follows their wings: put on, it comes;
///   it is sized afresh with the body, its handling kept, as a beast's is; and
///   taken off, it goes. One who has it without wings (#1861) keeps it.
/// * **A body this build cannot read** is never refitted either, lying or
///   not: its preset is a newer client's, preserved as written.
///
/// A beast or a winged body whose skeleton does not rig keeps what it has,
/// and the anchor with it.
pub fn follow(
    body: &EngineAvatarRecord,
    before: Option<&EngineAvatarRecord>,
    p: &HumanoidParams,
    anchor: &mut Option<RunAnchor>,
) -> Option<HumanoidParams> {
    // Whether the preset was a winged body's: told by the body before the
    // edit, never by the preset's section, which any on-foot body may wear
    // (#1861) - a person or a beast that flies was never winged.
    let flew = before.is_some_and(flies_by_itself);
    let kind = RiggedKind::of_record(body);
    let fit = match kind {
        RiggedKind::Beast | RiggedKind::Bug | RiggedKind::Winged(_) => {
            let derive = |body: &EngineAvatarRecord| match RiggedKind::of_record(body) {
                RiggedKind::Beast => beast(body, p).map(|mut fit| {
                    // A section was sized for the wings it had: without any
                    // it does not fly by it.
                    if flew && !flies_by_itself(body) {
                        fit.flight = None;
                    }
                    fit
                }),
                RiggedKind::Winged(sort) => winged(body, sort, p),
                RiggedKind::Bug => bug(body, p),
                _ => None,
            };
            let mut fit = derive(body)?;
            // The body before the edit, when the preset was fitted to its
            // kind: a lying beast's, a flying winged body's.
            let was = before.filter(|before| match (kind, RiggedKind::of_record(before)) {
                (RiggedKind::Beast, RiggedKind::Beast) | (RiggedKind::Bug, RiggedKind::Bug) => {
                    p.is_lying()
                }
                (RiggedKind::Winged(_), RiggedKind::Winged(_)) => p.flies(),
                _ => false,
            });
            *anchor = match was {
                Some(before) => {
                    let was = derive(before).map(|fit| fit.walk_speed);
                    let held = RunAnchor::read(*anchor, p.walk_speed, was);
                    fit.walk_speed = RunAnchor::run_on(held, p.walk_speed, fit.walk_speed);
                    fit.sanitize();
                    held.map(|held| RunAnchor {
                        written: fit.walk_speed,
                        ..held
                    })
                }
                None => None,
            };
            fit
        }
        RiggedKind::Person
            if p.is_lying()
                || before.is_some_and(|before| {
                    flew && RiggedKind::of_record(before) != RiggedKind::Person
                }) =>
        {
            *anchor = None;
            let person = HumanoidParams::default();
            let base = HumanoidParams {
                mass: person.mass,
                jump_impulse: person.jump_impulse,
                walk_speed: person.walk_speed,
                flight: p.flight.clone().filter(|_| !flew),
                ..p.clone()
            };
            fit_on_foot(body, &base)
        }
        RiggedKind::Person if flies_by_itself(body) => {
            *anchor = None;
            flying(body, p.clone(), p)
        }
        RiggedKind::Person if flew => {
            *anchor = None;
            HumanoidParams {
                flight: None,
                ..p.clone()
            }
        }
        _ => {
            *anchor = None;
            return None;
        }
    };
    (fit != *p).then_some(fit)
}

/// [`follow`] over a whole record: refit its on-foot preset to the body it
/// resolves, and say whether anything moved. A vehicle preset, an
/// unresolved body and a generator body are left as they are - a vehicle is
/// not sized by who rides it.
///
/// The avatar editor calls it in the same frame as the body edit it
/// follows, before the change is flushed, so the edit and the refit land on
/// one change tick and one undo step restores both.
pub fn follow_body(
    record: &mut crate::pds::AvatarRecord,
    before: Option<&EngineAvatarRecord>,
    anchor: &mut Option<RunAnchor>,
) -> bool {
    let Some(body) = worn_body(record) else {
        return false;
    };
    let super::LocomotionConfig::Humanoid(p) = &record.locomotion else {
        return false;
    };
    let Some(fit) = follow(body, before, p, anchor) else {
        return false;
    };
    record.locomotion = fit.into_config();
    true
}

/// An animal the tests stand, walk and swim (#2128): a house dog, a house cat
/// and a horse, one as large as a dog gets and one long and low, one with
/// several heads and one with several tails, the heaviest, and one that stands
/// on talons under wings.
#[cfg(any(test, feature = "test-kit"))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Beast {
    Dog,
    Cat,
    Horse,
    Wolf,
    Corgi,
    NineTailedFox,
    ThreeHeadedHound,
    Bear,
    Griffin,
}

#[cfg(any(test, feature = "test-kit"))]
impl Beast {
    pub const ALL: [Self; 9] = [
        Self::Dog,
        Self::Cat,
        Self::Horse,
        Self::Wolf,
        Self::Corgi,
        Self::NineTailedFox,
        Self::ThreeHeadedHound,
        Self::Bear,
        Self::Griffin,
    ];
    /// Of each build one, for a test that runs long.
    pub const BUILDS: [Self; 4] = [Self::Dog, Self::Horse, Self::Wolf, Self::Corgi];
}

/// The default body of `beast`, as the editor's list of kinds makes one.
#[cfg(any(test, feature = "test-kit"))]
pub fn default_beast(beast: Beast) -> EngineAvatarRecord {
    use symbios_avatar::animal::species;
    let species = match beast {
        Beast::Dog => &species::RETRIEVER,
        Beast::Cat => &species::HOUSE_CAT,
        Beast::Horse => &species::HORSE,
        Beast::Wolf => &species::GREY_WOLF,
        Beast::Corgi => &species::CORGI,
        Beast::NineTailedFox => &species::NINE_TAILS,
        Beast::ThreeHeadedHound => &species::THREE_HEADS,
        Beast::Bear => &species::BROWN_BEAR,
        Beast::Griffin => &species::GRIFFIN,
    };
    EngineAvatarRecord {
        archetype: Archetype::Animal(symbios_avatar::AnimalParams::of(species)),
        ..EngineAvatarRecord::default()
    }
}

/// A plain animal of the species `name`.
#[cfg(any(test, feature = "test-kit"))]
pub fn default_animal(name: &str) -> EngineAvatarRecord {
    let species = symbios_avatar::animal::species::named(name).expect("a species");
    EngineAvatarRecord {
        archetype: Archetype::Animal(symbios_avatar::AnimalParams::of(species)),
        ..EngineAvatarRecord::default()
    }
}

/// A plain one of each sort that flies (#1875): an eagle owl, a fruit bat and a
/// sugar glider.
#[cfg(any(test, feature = "test-kit"))]
pub fn default_winged(family: WingedFamily) -> EngineAvatarRecord {
    let name = match family {
        WingedFamily::Bird => "eagle owl",
        WingedFamily::Bat => "fruit bat",
        WingedFamily::Glider => "sugar glider",
    };
    default_animal(name)
}

/// `body`, an animal, with its slider for the size at `size`, `-1..=1`.
#[cfg(any(test, feature = "test-kit"))]
pub fn at_size(mut body: EngineAvatarRecord, size: f32) -> EngineAvatarRecord {
    let Archetype::Animal(params) = &mut body.archetype else {
        unreachable!("an animal");
    };
    params.traits.size = size;
    body
}

/// A plain one of every species that flies, under its name: the birds, the bats
/// and the glider, the griffins and the dragons, a wolf and a glider that were given
/// wings, and people with wings, a grown one and a child.
#[cfg(any(test, feature = "test-kit"))]
pub fn every_flier() -> Vec<(&'static str, EngineAvatarRecord)> {
    use symbios_avatar::animal::species;
    let body = |species| EngineAvatarRecord {
        archetype: Archetype::Animal(symbios_avatar::AnimalParams::of(species)),
        ..EngineAvatarRecord::default()
    };
    let mut fliers: Vec<_> = species::ALL
        .iter()
        .map(|species| (species.name, body(species)))
        .filter(|(_, body)| flies_by_itself(body))
        .collect();
    let winged = |mut body: EngineAvatarRecord, style| {
        body.extras
            .push(symbios_avatar::extras::Extra::new("wings", style));
        body
    };
    let named = |name| body(species::named(name).expect("a species"));
    fliers.push(("wolf with wings", winged(named("wolf"), "raven")));
    let glider = winged(named("sugar glider"), "angel");
    fliers.push(("sugar glider with wings", glider));
    fliers.push(("person with wings", winged_person("angel", 1.75)));
    fliers.push(("child with wings", winged_person("fairy", 1.1)));
    fliers
}

/// A person `tall` metres high who wears a pair of wings of `style`.
#[cfg(any(test, feature = "test-kit"))]
pub fn winged_person(style: &str, tall: f32) -> EngineAvatarRecord {
    let mut body = EngineAvatarRecord::default();
    if let Archetype::Humanoid(params) = &mut body.archetype {
        params.height = tall;
    }
    body.extras = vec![symbios_avatar::extras::Extra::new("wings", style)];
    body.sanitize();
    body
}

/// A record wearing `body`, resolved, on foot with its locomotion fitted to
/// it - what the editor's refit leaves on a winged body (#1875). Resolved,
/// because a winged body is told by its body: an unresolved one is told by
/// its preset's shape alone, and a bat's lies as a beast's does.
#[cfg(any(test, feature = "test-kit"))]
pub fn fitted_record(body: EngineAvatarRecord) -> crate::pds::AvatarRecord {
    let mut record = crate::pds::AvatarRecord::wearing("3jzfcijpj2z2a");
    record.locomotion = fit_on_foot(&body, &HumanoidParams::default()).into_config();
    if let Some(rig) = record.body.rigged_mut() {
        rig.resolved = Some(crate::pds::avatar::ResolvedRig {
            body,
            attachments: Vec::new(),
        });
    }
    record
}

#[cfg(test)]
mod tests {
    use super::*;
    use symbios_avatar::anim::driver::{Driver, Inputs, level_ground};
    use symbios_avatar::anim::{Flight, FlightMode};
    fn beast_of(beast: Beast) -> EngineAvatarRecord {
        default_beast(beast)
    }

    /// **The camera asks the body's kind, not the preset's shape** (#1804):
    /// a person under a beast's lying preset is a person and a beast under
    /// an upright one a beast. Only a body not resolved yet goes by the shape,
    /// and a vehicle is framed as a vehicle whoever rides it.
    #[test]
    fn a_beast_on_foot_is_told_by_its_body() {
        let wearing = |body: Option<EngineAvatarRecord>, lying: bool| {
            let mut record = crate::pds::AvatarRecord::wearing("3jzfcijpj2z2a");
            if let Some(rig) = record.body.rigged_mut() {
                rig.resolved = body.map(|body| crate::pds::avatar::ResolvedRig {
                    body,
                    attachments: Vec::new(),
                });
            }
            if lying {
                record.locomotion =
                    fit_on_foot(&default_beast(Beast::Dog), &HumanoidParams::default())
                        .into_config();
            } else {
                record.locomotion = HumanoidParams::default().into_config();
            }
            record
        };
        let person = || EngineAvatarRecord::default();
        let dog = || Some(default_beast(Beast::Dog));
        assert!(beast_on_foot(&wearing(dog(), true)).is_some());
        assert!(beast_on_foot(&wearing(dog(), false)).is_some());
        assert!(beast_on_foot(&wearing(Some(person()), true)).is_none());
        assert!(beast_on_foot(&wearing(Some(person()), false)).is_none());
        assert!(beast_on_foot(&wearing(None, true)).is_some());
        assert!(beast_on_foot(&wearing(None, false)).is_none());
        let mut riding = wearing(dog(), true);
        riding.locomotion = crate::pds::LocomotionConfig::Car(Box::default());
        assert!(beast_on_foot(&riding).is_none());
    }

    /// **A beast's collider lies along its trunk, girdle to girdle** (#1802,
    /// D2): longer than it is tall; its length the span from the joint its
    /// hind legs hang from - the pelvis, the rig's root - to the one its
    /// neck does, the withers; its depth the trunk's, every trunk ring
    /// between them inside it from the top of the back down; and its head
    /// and its tail beyond its ends.
    #[test]
    fn a_beasts_collider_lies_along_its_trunk() {
        for family in Beast::ALL {
            let body = beast_of(family);
            let fit = fit_on_foot(&body, &HumanoidParams::default());
            let rig = Rig::from_skeleton(&body.skeleton()).expect("a beast rigs");
            let OnFootShape::Lying { height, ahead } = fit.shape else {
                panic!("a {family:?} is not lying on its capsule: {:?}", fit.shape);
            };
            let (r, span) = (fit.capsule_radius.0, fit.capsule_length.0);
            let (long, tall) = (span + 2.0 * r, fit.total_height());
            assert!(
                long > tall * 1.5,
                "a {family:?}'s collider is {long:.3} m long and {tall:.3} m tall"
            );
            assert_eq!(tall, 2.0 * r, "a lying capsule is its diameter tall");
            assert_eq!(fit.stand_height(), height.0);
            let withers = rig
                .joints
                .iter()
                .find(|j| j.zone == Zone::Neck)
                .and_then(|j| j.parent)
                .map(|parent| rig.joints[parent].position.z)
                .expect("a neck");
            let pelvis = rig.joints[0].position.z;
            assert!(
                (span - (withers - pelvis)).abs() < 1e-4,
                "a {family:?}'s capsule is {span:.4} m between its girdles, which are {:.4} \
                 m apart",
                withers - pelvis
            );
            // Its middle is theirs, so its ends are at the girdles.
            assert!(
                (ahead.0 - (withers + pelvis) * 0.5).abs() < 1e-4,
                "a {family:?}'s capsule is centred {:.4} m ahead of its origin, its girdles \
                 {:.4}",
                ahead.0,
                (withers + pelvis) * 0.5
            );
            for joint in rig.joints.iter().filter(|j| {
                matches!(j.zone, Zone::Pelvis | Zone::Abdomen | Zone::Chest) && !j.marker
            }) {
                let reach = joint.radius * joint.scale.y;
                assert!(
                    joint.position.y + reach <= height.0 + 1e-4
                        && joint.position.y - reach >= height.0 - tall - 1e-4,
                    "a {family:?}'s trunk ring at {:?} reaches outside its {tall:.3} m depth",
                    joint.position
                );
            }
            // Its head and its tail reach beyond its ends.
            let reach = |zone: Zone, ahead: f32| {
                rig.joints
                    .iter()
                    .filter(|j| j.zone == zone)
                    .map(|j| (j.position.z + ahead * j.radius) * ahead)
                    .fold(f32::MIN, f32::max)
            };
            assert!(
                reach(Zone::Head, 1.0) > ahead.0 + long * 0.5,
                "a {family:?}'s head"
            );
            assert!(
                reach(Zone::Tail, -1.0) > -ahead.0 + long * 0.5,
                "a {family:?}'s tail"
            );
            // Every fitted value is on the wire's grid.
            let read_back: HumanoidParams =
                serde_json::from_value(serde_json::to_value(&fit).expect("writes")).expect("reads");
            assert_eq!(
                read_back, fit,
                "a {family:?}'s fit is not on the wire's grid"
            );
        }
    }

    /// **A person's fit is the stature rule, to the bit** (#1802): what the
    /// seeded records were sized by since #1060, over 2000 rolled people -
    /// upright, and every other field of the base untouched.
    #[test]
    fn a_persons_fit_is_the_stature_rule() {
        let base = HumanoidParams {
            walk_speed: Fp(4.25),
            mass: Fp(91.0),
            ..HumanoidParams::default()
        };
        for seed in 0u64..2000 {
            let body = crate::pds::avatar::wardrobe::engine_default_for_seed(seed);
            let Archetype::Humanoid(params) = &body.archetype else {
                panic!("seed {seed} rolled no person");
            };
            let stature = params.height;
            let mut want = base.clone();
            want.capsule_radius = Fp((stature * 0.11).clamp(0.18, 0.34));
            want.capsule_length = Fp((stature - 2.0 * want.capsule_radius.0).max(0.4));
            let mut fit = fit_on_foot(&body, &base);
            // Some are born with wings.
            assert_eq!(fit.flight.take().is_some(), flies_by_itself(&body));
            assert_eq!(
                (
                    fit.capsule_radius.0.to_bits(),
                    fit.capsule_length.0.to_bits()
                ),
                (
                    want.capsule_radius.0.to_bits(),
                    want.capsule_length.0.to_bits()
                ),
                "seed {seed}"
            );
            assert_eq!(fit, want, "seed {seed}");
        }
    }

    /// The beast's run is the default person's, as a Froude number (D4).
    #[test]
    fn the_beasts_run_is_the_default_persons() {
        let person = Rig::from_skeleton(&EngineAvatarRecord::default().skeleton()).expect("rigs");
        let run = Speed::new(&person, HumanoidParams::default().walk_speed.0).froude();
        assert!(
            (run - RUN_FROUDE).abs() < 1e-3,
            "the default person runs at Froude {run}, not {RUN_FROUDE}"
        );
    }

    /// `beast`'s default body, shrunk or grown to the end of every size
    /// axis the engine has: the smallest beast it rolls, or the largest.
    fn extreme_beast(beast: Beast, largest: bool) -> EngineAvatarRecord {
        let mut body = beast_of(beast);
        let way = if largest { 1.0 } else { -1.0 };
        match &mut body.archetype {
            Archetype::Animal(params) => {
                params.traits.size = way;
                params.traits.long = way;
                params.traits.legs = -way;
                params.traits.heft = way;
            }
            _ => unreachable!("a beast"),
        }
        body
    }

    /// **The smallest and the largest beasts jump as fast as the record's
    /// clamps let them** (#1802, D4): the jump is cut from the mass as the
    /// record holds it, so a body lighter than the mass's floor, which
    /// weighs the floor, still leaves the ground at the default person's
    /// speed - cut from the mass it would have had, it left at next to
    /// nothing - and the heaviest leave at the most the impulse's ceiling
    /// gives their mass, never more.
    #[test]
    fn a_beasts_jump_keeps_its_speed_at_both_ends() {
        let person = HumanoidParams::default();
        let leaves = person.jump_impulse.0 / person.mass.0;
        let mut on_the_floor = 0;
        for family in Beast::ALL {
            let small = fit_on_foot(&extreme_beast(family, false), &person);
            assert!(small.is_lying(), "the smallest {family:?} lies");
            on_the_floor += usize::from(small.mass.0 == 0.1);
            let off = small.jump_impulse.0 / small.mass.0 - leaves;
            assert!(
                off.abs() < 1e-3,
                "the smallest {family:?} leaves the ground {off:+} m/s off"
            );
            let large = fit_on_foot(&extreme_beast(family, true), &person);
            assert!(large.is_lying(), "the largest {family:?} lies");
            let most = leaves.min(50_000.0 / large.mass.0);
            let off = large.jump_impulse.0 / large.mass.0 - most;
            assert!(
                off.abs() < 1e-3,
                "the largest {family:?}, {:.0} kg, leaves the ground {off:+} m/s off the {most:.3} \
                 m/s its clamps allow",
                large.mass.0
            );
        }
        assert!(on_the_floor > 0, "the premise: the mass's floor holds one");
    }

    /// Mass scales with the body and the jump keeps its change of speed (D4):
    /// a horse outweighs a dog, which outweighs a cat, and every one of them
    /// leaves the ground at the default person's speed.
    #[test]
    fn a_beasts_mass_scales_with_it_and_its_jump_keeps_its_speed() {
        let person = HumanoidParams::default();
        let fit = |family| fit_on_foot(&beast_of(family), &person);
        let (cat, dog, horse) = (fit(Beast::Cat), fit(Beast::Dog), fit(Beast::Horse));
        assert!(cat.mass.0 < dog.mass.0 && dog.mass.0 < horse.mass.0);
        let leaves = person.jump_impulse.0 / person.mass.0;
        for body in [cat, dog, horse] {
            let off = body.jump_impulse.0 / body.mass.0 - leaves;
            assert!(
                off.abs() < 1e-3,
                "{body:?} leaves the ground {off:+} m/s off"
            );
        }
    }

    /// **A beast's tuned run is carried across an edit of its body, an
    /// untuned one is the new body's** (#1803, D3 and D4): every other
    /// fitted value is the new body's either way. A run the owner never
    /// moved is exactly what the new body derives; one they set half as
    /// fast again stays half as fast again over the new body's own.
    #[test]
    fn a_beasts_run_follows_its_body_as_its_owner_left_it() {
        let before = beast_of(Beast::Dog);
        let mut after = before.clone();
        let Archetype::Animal(params) = &mut after.archetype else {
            unreachable!("a beast");
        };
        params.traits.size = 0.6;
        let untuned = fit_on_foot(&before, &HumanoidParams::default());
        let grown = fit_on_foot(&after, &untuned);
        assert_ne!(grown.walk_speed, untuned.walk_speed, "the premise");
        assert_eq!(
            follow(&after, Some(&before), &untuned, &mut None),
            Some(grown.clone())
        );
        let tuned = HumanoidParams {
            walk_speed: Fp(untuned.walk_speed.0 * 1.5).on_wire(),
            ..untuned.clone()
        };
        let followed = follow(&after, Some(&before), &tuned, &mut None).expect("refitted");
        let ratio = followed.walk_speed.0 / grown.walk_speed.0;
        assert!(
            (ratio - 1.5).abs() < 1e-3,
            "the tuned run is {ratio} of the body's"
        );
        assert_eq!(
            HumanoidParams {
                walk_speed: grown.walk_speed,
                ..followed.clone()
            },
            grown,
            "only the run is the owner's"
        );
        // An edit that sizes nothing - a colour - moves nothing, the tuned
        // run included.
        assert_eq!(follow(&before, Some(&before), &tuned, &mut None), None);
    }

    /// **A person standing up is never refitted, and a person becoming a
    /// beast runs as the beast does** (#1803): the person's run, mass and
    /// jump are theirs until they are a beast, and then the beast's own
    /// (D4) - not the person's tuned run carried over as if it were one.
    #[test]
    fn a_person_is_never_refitted_and_becomes_a_beast_whole() {
        let person = crate::pds::avatar::wardrobe::engine_default_for_did("did:plc:follow");
        let tuned = HumanoidParams {
            capsule_radius: Fp(0.33),
            walk_speed: Fp(7.5),
            mass: Fp(95.0),
            ..HumanoidParams::default()
        };
        let mut taller = person.clone();
        if let Archetype::Humanoid(p) = &mut taller.archetype {
            p.height += 0.2;
        }
        assert_eq!(follow(&taller, Some(&person), &tuned, &mut None), None);
        assert_eq!(follow(&taller, None, &tuned, &mut None), None);
        let dog = beast_of(Beast::Dog);
        assert_eq!(
            follow(&dog, Some(&person), &tuned, &mut None),
            Some(fit_on_foot(&dog, &tuned)),
            "a person becoming a beast"
        );
    }

    /// **A body this build cannot read is never refitted** (#1803): its
    /// on-foot preset is a newer client's, preserved as written - lying,
    /// upright, tuned or not - so a keystroke in its name moves none of it.
    /// Read as a person, a lying preset would have stood up on the canon
    /// figure's capsule with the default person's mass and run.
    #[test]
    fn a_body_this_build_cannot_read_is_never_refitted() {
        let mut body = crate::pds::avatar::wardrobe::engine_default_for_did("did:plc:unknown");
        body.archetype = Archetype::Unknown {
            type_name: String::from("network.symbios.avatar.archetype#bird"),
            fields: serde_json::Map::new(),
        };
        let lying = HumanoidParams {
            capsule_radius: Fp(0.2),
            capsule_length: Fp(0.7),
            mass: Fp(33.0),
            walk_speed: Fp(7.7),
            shape: OnFootShape::Lying {
                height: Fp(0.9),
                ahead: Fp(0.1),
            },
            ..HumanoidParams::default()
        };
        let mut renamed = body.clone();
        renamed.name = String::from("Renamed");
        for p in [lying, HumanoidParams::default()] {
            assert_eq!(follow(&renamed, Some(&body), &p, &mut None), None, "{p:?}");
            assert_eq!(follow(&renamed, None, &p, &mut None), None, "{p:?}");
        }
    }

    /// **A tuned run comes back exactly from an edit that goes out and
    /// back** (#1803): thirty steps of a beast's height up and thirty down,
    /// each refitted from the frame before as a drag refits it, carried from
    /// one [`RunAnchor`] - the owner's run, never the frame before's
    /// rounding of it - come back to the record they left, on every family
    /// and step tried. Carried frame to frame, with no anchor held, the
    /// ratio and its rounding onto the wire's grid compound, and some of
    /// the same drags bring the 1.5x run back a step of that grid off: the
    /// premise, checked here, that this test can fail.
    #[test]
    fn a_tuned_run_comes_back_from_an_edit_out_and_back() {
        let mut beasts: Vec<EngineAvatarRecord> = Beast::ALL.into_iter().map(beast_of).collect();
        let mut rolled = EngineAvatarRecord::rolled(
            "Beast",
            Archetype::Animal(symbios_avatar::AnimalParams::default()),
            11,
        );
        rolled.sanitize();
        beasts.push(rolled);
        let mut drifted = 0;
        for start in &beasts {
            let untuned = fit_on_foot(start, &HumanoidParams::default());
            let tuned = HumanoidParams {
                walk_speed: Fp(untuned.walk_speed.0 * 1.5).on_wire(),
                ..untuned
            };
            for stride in [0.003f32, 0.007, 0.01] {
                let sized = |step: i32| {
                    let mut body = start.clone();
                    let grown = stride * step as f32;
                    match &mut body.archetype {
                        Archetype::Animal(animal) => animal.traits.size += grown,
                        _ => unreachable!("a beast"),
                    }
                    body
                };
                // `held` keeps the anchor across the drag, as the editor
                // does; without it every frame reads a new one.
                let drag = |held: bool| {
                    let (mut anchor, mut p, mut before) = (None, tuned.clone(), start.clone());
                    let mut moved = false;
                    for step in (1..=30).chain((0..30).rev()) {
                        let body = sized(step);
                        if !held {
                            anchor = None;
                        }
                        if let Some(fit) = follow(&body, Some(&before), &p, &mut anchor) {
                            p = fit;
                        }
                        moved |= p.walk_speed != tuned.walk_speed;
                        before = body;
                    }
                    assert!(moved, "the premise: the run moved on the way");
                    p
                };
                assert_eq!(drag(true), tuned, "a stride of {stride} did not come back");
                drifted += usize::from(drag(false) != tuned);
            }
        }
        assert!(
            drifted > 0,
            "the premise: carried frame to frame, no drag drifts"
        );
    }

    /// **A run left on a body that does not rig is kept, not read as
    /// untuned** (#1803): nothing says what that body derives, so nothing
    /// says the owner's run was its own - kept as it is, it is not traded
    /// for the new body's. An anchor already held carries on through it.
    #[test]
    fn a_run_left_on_a_body_that_does_not_rig_is_kept() {
        let (run, now) = (Fp(8.486), Fp(6.0));
        assert_eq!(RunAnchor::read(None, run, None), None);
        assert_eq!(
            RunAnchor::run_on(RunAnchor::read(None, run, None), run, now),
            run,
            "a run left on a body that does not rig was traded for the new body's"
        );
        let held = RunAnchor::read(None, run, Some(Fp(5.6573))).expect("read");
        assert_eq!(RunAnchor::read(Some(held), run, None), Some(held));
        assert_eq!(held.carry(Fp(5.6573)), run);
        assert_ne!(held.carry(now), now, "a tuned run read as untuned");
        let untuned = RunAnchor::read(None, Fp(5.6573), Some(Fp(5.6573))).expect("read");
        assert_eq!(untuned.carry(now), now);
    }

    /// Every winged body the fit is asked of: one of each species that flies on
    /// its own wings, and has no other four legs.
    fn winged_bodies() -> impl Iterator<Item = (WingedFamily, &'static str, EngineAvatarRecord)> {
        every_flier()
            .into_iter()
            .filter_map(|(name, body)| match RiggedKind::of_record(&body) {
                RiggedKind::Winged(sort) if body.flier() == Some(Flier::of(sort)) => {
                    Some((sort, name, body))
                }
                _ => None,
            })
    }

    /// Every beast that flies: the griffins, the dragons and what was given
    /// wings.
    fn flying_beasts() -> Vec<(&'static str, EngineAvatarRecord)> {
        let mut own = every_flier();
        own.retain(|(_, body)| RiggedKind::of_record(body) == RiggedKind::Beast);
        own
    }

    /// `body` with nothing on its back, whatever its species is born with.
    fn without_wings(body: &EngineAvatarRecord) -> EngineAvatarRecord {
        use symbios_avatar::extras::{Extra, NONE};
        let mut body = body.clone();
        body.extras.retain(|extra| extra.kind != "wings");
        body.extras.push(Extra::new("wings", NONE));
        body
    }

    /// **A beast that flies is fitted as a beast and flies as itself** (#2132):
    /// a griffin lies in a beast's collider and runs a beast's run, and has a
    /// flight section on top, at the full power of a bird and beating as its
    /// own wings do. A plain wolf has none.
    #[test]
    fn a_beast_that_flies_is_fitted_a_flight() {
        let fliers = flying_beasts();
        let names: Vec<&str> = fliers.iter().map(|(name, _)| *name).collect();
        for name in [
            "griffin",
            "hippogriff",
            "pegasus",
            "dragon",
            "eastern dragon",
        ] {
            assert!(names.contains(&name), "{name} flies: {names:?}");
        }
        for (name, body) in &fliers {
            let fit = fit_on_foot(body, &HumanoidParams::default());
            assert!(fit.is_lying(), "{name} lies in its collider");
            let flight = fit.flight.as_ref().expect("a flight section");
            assert!(flight.can_flap(), "{name}");
            assert_eq!(flight.flight_power.0, 1.0, "{name}");
            let engine = body.wingbeat().expect("an engine beat");
            assert!(
                (flight.wingbeat_rate.0 / engine - 1.0).abs() < 0.05,
                "{name}: the key beats {:.2} a second, the wings {engine:.2}",
                flight.wingbeat_rate.0
            );
            assert_eq!(fit_on_foot(body, &fit), fit, "{name}: a refit moved it");
        }
        let wolf = beast_of(Beast::Wolf);
        assert!(!fit_on_foot(&wolf, &HumanoidParams::default()).flies());
    }

    /// **A beast's flight comes and goes with its wings** (#2132): given a
    /// pair it flies, on the collider and the run it had; without them it goes
    /// on foot again, a griffin too; and one on foot whose owner had set it to
    /// fly keeps that through an edit, since no wings brought it.
    #[test]
    fn a_beasts_flight_comes_and_goes_with_its_wings() {
        for (name, winged) in flying_beasts() {
            let plain = without_wings(&winged);
            if flies_by_itself(&plain) {
                // An eastern dragon swims through the air without any, and a
                // pteranodon's are its arms.
                assert!(["eastern dragon", "pteranodon"].contains(&name), "{name}");
                continue;
            }
            let on_foot = fit_on_foot(&plain, &HumanoidParams::default());
            assert!(!on_foot.flies(), "{name} without its wings");
            let up = follow(&winged, Some(&plain), &on_foot, &mut None).expect("refitted");
            assert!(up.flies(), "{name} was given wings");
            let on_the_ground = HumanoidParams {
                flight: None,
                ..up.clone()
            };
            assert_eq!(on_the_ground, on_foot, "{name}: on foot it is as it was");
            let down = follow(&plain, Some(&winged), &up, &mut None).expect("refitted");
            assert_eq!(down, on_foot, "{name} lost its wings");

            let set = HumanoidParams {
                flight: Some(FlightParams::default()),
                ..on_foot.clone()
            };
            let mut renamed = plain.clone();
            renamed.name = String::from("Renamed");
            assert_eq!(follow(&renamed, Some(&plain), &set, &mut None), None);
        }
    }

    /// **Who wears wings flies**: a person with any pair, as small and as large as they
    /// come, has a flight that carries them, at the beat their wings are drawn at. It
    /// comes and goes with the wings and moves nothing else, whatever the owner tuned;
    /// it grows with the body and keeps its owner's handling; and somebody saved in
    /// wings before those carried anybody flies as soon as their record is read.
    #[test]
    fn a_persons_flight_comes_and_goes_with_their_wings() {
        use symbios_avatar::extras::{self, Extra, Slider};
        let bare = |tall: f32| without_wings(&winged_person("angel", tall));
        let tuned = HumanoidParams {
            flight: None,
            ..flying_person()
        };
        let styles = extras::kinds()
            .find(|kind| kind.name == "wings")
            .expect("wings are an extra")
            .styles;
        assert!(styles.len() >= 15, "only {}", styles.len());
        for (style, tall, size) in styles.iter().flat_map(|style| {
            [(1.0, -3.0), (1.75, 0.0), (2.3, 3.0)].map(|(tall, size)| (style.name, tall, size))
        }) {
            let name = format!("{style} of {size} on {tall} m");
            let mut winged = winged_person(style, tall);
            *winged.extras[0].at_mut(Slider::Size) = size;
            let flight = fit_on_foot(&winged, &HumanoidParams::default())
                .flight
                .unwrap_or_else(|| panic!("{name} carries nobody"));
            assert!(flight.can_flap(), "{name}");
            let beat = winged.wingbeat().expect("they beat");
            assert!((flight.wingbeat_rate.0 - beat).abs() < 1e-3, "{name}");
            // Holding the flap key it has more than its weight to climb by.
            let push = flight.beat_speed.0 * flight.wingbeat_rate.0;
            assert!(push >= LEAST_PUSH - 0.01, "{name}: {push}");

            let up = follow(&winged, Some(&bare(tall)), &tuned, &mut None).expect("refitted");
            assert!(up.flies(), "{name}");
            let on_the_ground = |p: &HumanoidParams| HumanoidParams {
                flight: None,
                ..p.clone()
            };
            assert_eq!(on_the_ground(&up), tuned, "{name}: only the flight moves");
            assert_eq!(follow(&winged, Some(&winged), &up, &mut None), None);
            let down = follow(&bare(tall), Some(&winged), &up, &mut None);
            assert_eq!(down, Some(tuned.clone()), "{name}: the wings are off");

            // Saved before wings carried a person.
            let mut record = fitted_record(winged);
            record.locomotion = tuned.clone().into_config();
            assert!(restore_body_shape(&mut record), "{name}");
            assert_eq!(record.locomotion, up.clone().into_config(), "{name}");
            assert!(!restore_body_shape(&mut record), "{name}: twice");
        }
        // A pair that is not drawn carries nobody.
        let mut none = winged_person("angel", 1.75);
        none.extras = vec![Extra::new("wings", extras::NONE)];
        assert!(!fit_on_foot(&none, &HumanoidParams::default()).flies());

        // A child who grows up beats slower and flies faster, as their owner tuned it.
        let [child, grown] = [1.1, 1.75].map(|tall| winged_person("angel", tall));
        let mut p = fit_on_foot(&child, &HumanoidParams::default());
        p.flight.as_mut().expect("they fly").stamina_beats = Fp(77.0);
        let was = p.flight.clone().expect("they fly");
        let now = follow(&grown, Some(&child), &p, &mut None).expect("refitted");
        let now = now.flight.expect("they fly");
        assert!(now.wingbeat_rate.0 < 0.8 * was.wingbeat_rate.0);
        assert_eq!(now.stamina_beats, Fp(77.0));

        // And across kinds: an owl made a person with wings stands in a person's
        // capsule and flies, and a person with wings made a wolf walks.
        let owl = default_winged(WingedFamily::Bird);
        let on_owl = fit_on_foot(&owl, &HumanoidParams::default());
        let person = follow(&grown, Some(&owl), &on_owl, &mut None).expect("refitted");
        assert!(person.flies() && (person.total_height() - 1.75).abs() < 0.01);
        let wolf = follow(&beast_of(Beast::Wolf), Some(&grown), &person, &mut None);
        assert!(wolf.is_some_and(|wolf| !wolf.flies() && wolf.is_lying()));
    }

    /// **A winged body is fitted by its sort's posture** (#1875, the owner's
    /// decision on #1859): a bat or a glider exactly as a beast of its trunk is,
    /// lying girdle to girdle; a bird upright, as tall as it stands to the top of
    /// its head and as wide as its trunk. Every one is given a flight section,
    /// and a bird's mass and run are its size's as a beast's are.
    #[test]
    fn a_winged_body_gets_the_shape_of_its_sort() {
        let base = HumanoidParams::default();
        for (sort, name, body) in winged_bodies() {
            let fit = fit_on_foot(&body, &base);
            let rig = Rig::from_skeleton(&body.skeleton()).expect("a winged body rigs");
            assert!(fit.flies(), "{name}: no flight section");
            if let Some(flight) = &fit.flight {
                println!(
                    "{name}: {} r {:.4} length {:.4} stands {:.4} m, {:.2} kg, run {:.3} m/s, \
                     jump {:.1}; flight power {:.2}, beat {:.3}/s, trim {:.3}, stall {:.3}, \
                     take-off {:.3}",
                    if fit.is_lying() { "lying" } else { "upright" },
                    fit.capsule_radius.0,
                    fit.capsule_length.0,
                    fit.stand_height(),
                    fit.mass.0,
                    fit.walk_speed.0,
                    fit.jump_impulse.0,
                    flight.flight_power.0,
                    flight.wingbeat_rate.0,
                    flight.trim_speed.0,
                    flight.stall_speed.0,
                    flight.takeoff_speed.0
                );
            }
            let mut flightless = fit.clone();
            flightless.flight = None;
            match sort {
                WingedFamily::Bird => {
                    assert_eq!(fit.shape, OnFootShape::Upright, "{name}");
                    let top = rig
                        .joints
                        .iter()
                        .filter(|joint| !joint.marker)
                        .map(|joint| joint.position.y + joint.radius * joint.scale.y)
                        .fold(f32::MIN, f32::max);
                    assert!(
                        (fit.total_height() - top).abs() < 2e-4,
                        "{name}: a {:.3} m capsule on a bird {top:.3} m tall",
                        fit.total_height()
                    );
                    assert!(
                        fit.capsule_radius.0 < fit.total_height() * 0.5,
                        "{name}: a ball"
                    );
                    // A person's, times the volume: a thunderbird is as tall as
                    // a child of ten and broader.
                    let share = 0.5 * (fit.total_height() / 0.9).powi(3).max(1.0);
                    assert!(
                        fit.mass.0 < base.mass.0 * share.min(0.8),
                        "{name}: {} kg",
                        fit.mass.0
                    );
                    let run = Speed::from_froude(RUN_FROUDE).metres_per_second(&rig);
                    assert_eq!(fit.walk_speed, Fp(run).on_wire(), "{name}");
                }
                WingedFamily::Bat | WingedFamily::Glider => {
                    assert!(fit.is_lying(), "{name}: {:?}", fit.shape);
                    assert_eq!(
                        Some(flightless),
                        lying(&rig, &base),
                        "{name}: not a beast's fit of its trunk"
                    );
                }
            }
        }
    }

    /// **A bird's capsule is the bird's, not a person's** (#1875): the
    /// smallest of every kind of bird - and every size up from it - stands in
    /// a capsule no taller than itself and two centimetres more, where the
    /// stature rule's clamps would have stood a 0.39 m owl in a 0.76 m one.
    /// The record's own floors hold under about 0.2 m, which no roll reaches.
    #[test]
    fn a_small_birds_capsule_is_no_taller_than_it_stands() {
        let birds = winged_bodies().filter(|(sort, ..)| *sort == WingedFamily::Bird);
        let mut least = f32::MAX;
        for (_, name, body) in birds {
            for size in [-1.0, -0.5, 0.0, 0.5, 1.0] {
                let body = at_size(body.clone(), size);
                let fit = fit_on_foot(&body, &HumanoidParams::default());
                let rig = Rig::from_skeleton(&body.skeleton()).expect("rigs");
                let top = rig
                    .joints
                    .iter()
                    .filter(|joint| !joint.marker)
                    .map(|joint| joint.position.y + joint.radius * joint.scale.y)
                    .fold(f32::MIN, f32::max);
                assert!(
                    fit.stand_height() <= top + 0.02,
                    "a {name} {top:.3} m tall stands in a {:.3} m capsule",
                    fit.stand_height()
                );
                least = least.min(top);
            }
        }
        let person = person(least, &HumanoidParams::default());
        assert!(
            person.total_height() > least + 0.3,
            "the premise: the stature rule stands one of {least:.3} m in {:.3} m",
            person.total_height()
        );
    }

    /// **A winged fit is on the wire's grid, and refitting it moves nothing**
    /// (#1875): every species that flies, the flight section included, read
    /// back from its JSON as a peer reads it and fitted again over itself.
    #[test]
    fn a_winged_fit_is_idempotent_on_the_wire_grid() {
        for (_, name, body) in winged_bodies() {
            let fit = fit_on_foot(&body, &HumanoidParams::default());
            let read_back: HumanoidParams =
                serde_json::from_value(serde_json::to_value(&fit).expect("writes")).expect("reads");
            assert_eq!(read_back, fit, "{name}: off the wire's grid");
            assert_eq!(fit_on_foot(&body, &fit), fit, "{name}: a refit moved it");
            let mut sanitized = fit.clone();
            sanitized.sanitize();
            assert_eq!(sanitized, fit, "{name}: the sanitiser moved it");
        }
    }

    /// The beat the engine itself draws a built `body` flapping at: built
    /// whole, wings grown, and flown a few frames by its own driver.
    fn drawn_wingbeat(body: &EngineAvatarRecord) -> f32 {
        let avatar = symbios_avatar::Avatar::build_with(
            body,
            &symbios_avatar::AvatarConfig {
                atlas: 16,
                ..Default::default()
            },
        )
        .expect("a winged body builds");
        assert!(avatar.rig.flier().is_some(), "the premise: grown wings");
        let mut driver = Driver::seeded(9);
        for _ in 0..10 {
            let inputs = Inputs {
                delta: 1.0 / 60.0,
                flight: Some(Flight::new(FlightMode::Flap)),
                ..Default::default()
            };
            driver.drive(&avatar.rig, &inputs, level_ground);
        }
        driver.flight(&avatar.rig).expect("flying").rate
    }

    /// **The flap key beats at the rate the wings are drawn at** (#1875):
    /// within 5 % of the engine's own beat for the built body, whatever flies.
    /// Unfitted, the section's rate keyed on how tall the collider stands,
    /// which on a bat lying 0.2 m tall beat three times too fast: the premise,
    /// checked, that this can fail.
    #[test]
    fn a_winged_bodys_wingbeat_is_the_engines() {
        let mut worst_unfitted = 0.0f32;
        for (name, body) in every_flier() {
            let fit = fit_on_foot(&body, &HumanoidParams::default());
            let flight = fit.flight.as_ref().expect("a flight section");
            // A glider has no beat.
            if !flight.can_flap() {
                continue;
            }
            let drawn = drawn_wingbeat(&body);
            let off = flight.wingbeat_rate.0 / drawn - 1.0;
            assert!(
                off.abs() < 0.05,
                "{name}: the key beats {:.3} a second, the wings {drawn:.3}",
                flight.wingbeat_rate.0
            );
            let unfitted = FlightParams::for_height(fit.stand_height()).wingbeat_rate.0;
            worst_unfitted = worst_unfitted.max((unfitted / drawn - 1.0).abs());
        }
        assert!(
            worst_unfitted > 0.5,
            "the premise: the height law was within {worst_unfitted:.2} of the engine's"
        );
    }

    /// **The smallest winged body beats at the rate its wings are drawn at,
    /// and pushes as hard a second** (#1885): every species that flies, small
    /// and large, is fitted the engine's own wingbeat to within 5 % - the flap
    /// key beats as the wings do - and a beat's push times the wingbeat is the
    /// push a second [`FlightParams::for_height`] gives it (by
    /// [`WEAKEST_PUSH`] for a weak flapper). Held to 12 by the sanitiser, a tiny
    /// body's key beat half as fast as its wings, and since its push a beat had
    /// been cut to keep the push a second, it climbed on half its push.
    #[test]
    fn the_smallest_winged_body_beats_at_its_engine_rate() {
        let mut fastest = 0.0f32;
        for (sort, name, body) in winged_bodies() {
            for size in [-1.0, 0.0, 1.0] {
                let body = at_size(body.clone(), size);
                let fit = fit_on_foot(&body, &HumanoidParams::default());
                let flight = fit.flight.as_ref().expect("a flight section");
                if !flight.can_flap() {
                    continue;
                }
                let engine = body.wingbeat().expect("an engine beat");
                fastest = fastest.max(engine);
                let label = format!("{name} at size {size:.3}");
                assert!(
                    (flight.wingbeat_rate.0 / engine - 1.0).abs() < 0.05,
                    "{label}: the key beats {:.2} a second, the wings {engine:.2}",
                    flight.wingbeat_rate.0
                );
                // A bird's speeds are its beat's own; a bat's are its stand's.
                if sort == WingedFamily::Bird {
                    continue;
                }
                let unfitted = FlightParams::for_height(fit.stand_height());
                let weak = (WEAKEST_PUSH / flight.flight_power.0).max(1.0);
                let want = unfitted.beat_speed.0 * unfitted.wingbeat_rate.0 * weak;
                let pushed = flight.beat_speed.0 * flight.wingbeat_rate.0;
                assert!(
                    (pushed / want - 1.0).abs() < 0.05,
                    "{label}: pushed {pushed:.2} m/s a second, {want:.2} wanted"
                );
            }
        }
        println!("the fastest engine beat: {fastest:.2} a second");
    }

    /// **A glider only glides; a bird flaps fully, a bat at 0.7** (#1875, the
    /// owner's decision on #1859): a glider has no flap power, so its take-off is
    /// the strong leap.
    #[test]
    fn a_winged_bodys_flap_power_is_its_sorts() {
        for (sort, name, body) in winged_bodies() {
            let fit = fit_on_foot(&body, &HumanoidParams::default());
            let flight = fit.flight.expect("a flight section");
            let power = match sort {
                WingedFamily::Bird => 1.0,
                WingedFamily::Bat => 0.7,
                WingedFamily::Glider => 0.0,
            };
            assert_eq!(flight.flight_power.0, power, "{name}");
            assert_eq!(flight.can_flap(), sort != WingedFamily::Glider, "{name}");
        }
    }

    /// **A winged body follows its edits as a beast does, across a change of
    /// sort too** (#1875): its collider, mass, flight section and untuned
    /// run are the new body's own, a bird made a bat lies down and a bat made
    /// a bird stands up; and a tuned run keeps its distance from the body's.
    #[test]
    fn a_winged_body_follows_its_body_across_a_change_of_sort() {
        use WingedFamily::{Bat, Bird};
        let (owl, bat) = (default_winged(Bird), default_winged(Bat));
        let on_owl = fit_on_foot(&owl, &HumanoidParams::default());
        assert_eq!(
            follow(&bat, Some(&owl), &on_owl, &mut None),
            Some(fit_on_foot(&bat, &on_owl)),
            "a bird made a bat"
        );
        let on_bat = fit_on_foot(&bat, &HumanoidParams::default());
        assert!(on_bat.is_lying() && !on_owl.is_lying(), "the premise");
        assert_eq!(
            follow(&owl, Some(&bat), &on_bat, &mut None),
            Some(fit_on_foot(&owl, &on_bat)),
            "a bat made a bird"
        );
        // An edit that sizes nothing moves nothing.
        assert_eq!(follow(&owl, Some(&owl), &on_owl, &mut None), None);
        // A grown bird runs further, and a tuned run keeps its share of it.
        let grown = at_size(default_winged(Bird), 1.0);
        let tuned = HumanoidParams {
            walk_speed: Fp(on_owl.walk_speed.0 * 1.5).on_wire(),
            ..on_owl.clone()
        };
        let followed = follow(&grown, Some(&owl), &tuned, &mut None).expect("refitted");
        let own = fit_on_foot(&grown, &on_owl);
        assert_ne!(own.walk_speed, on_owl.walk_speed, "the premise");
        let ratio = followed.walk_speed.0 / own.walk_speed.0;
        assert!(
            (ratio - 1.5).abs() < 1e-3,
            "the tuned run is {ratio} of the body's"
        );
    }

    /// **Into and out of a winged body, both ways** (#1875): a person or a
    /// beast made winged takes the winged body's own fit, flight and run; a
    /// winged body made a person stands up on the stature rule with the
    /// default person's mass, jump and run, and a winged body made a beast
    /// lies on the beast's fit - and neither flies any more.
    #[test]
    fn a_body_into_and_out_of_winged_is_refitted_both_ways() {
        let person = crate::pds::avatar::wardrobe::engine_default_for_did("did:plc:follow");
        let dog = beast_of(Beast::Dog);
        let tuned_person = HumanoidParams {
            walk_speed: Fp(7.5),
            ..HumanoidParams::default()
        };
        for family in [WingedFamily::Bird, WingedFamily::Bat, WingedFamily::Glider] {
            let winged = default_winged(family);
            let own = fit_on_foot(&winged, &tuned_person);
            assert_eq!(
                follow(&winged, Some(&person), &tuned_person, &mut None),
                Some(own.clone()),
                "a person made a {family:?}"
            );
            let on_dog = fit_on_foot(&dog, &HumanoidParams::default());
            assert_eq!(
                follow(&winged, Some(&dog), &on_dog, &mut None),
                Some(fit_on_foot(&winged, &on_dog)),
                "a beast made a {family:?}"
            );

            let stood = follow(&person, Some(&winged), &own, &mut None).expect("stood up");
            let default = HumanoidParams::default();
            assert!(!stood.flies(), "a {family:?} made a person still flies");
            assert!(!stood.is_lying());
            assert_eq!(
                (stood.mass, stood.jump_impulse, stood.walk_speed),
                (default.mass, default.jump_impulse, default.walk_speed),
                "a {family:?} made a person"
            );
            assert_eq!(
                stood,
                fit_on_foot(
                    &person,
                    &HumanoidParams {
                        flight: None,
                        ..stood.clone()
                    }
                )
            );
            let laid = follow(&dog, Some(&winged), &own, &mut None).expect("laid down");
            assert!(!laid.flies(), "a {family:?} made a beast still flies");
            let mut want = fit_on_foot(&dog, &own);
            want.flight = None;
            assert_eq!(laid, want, "a {family:?} made a beast");
        }
    }

    /// **A winged record on its owner's client gets back what an older
    /// client dropped** (#1875): its flight section as its body flies, the
    /// rest of its preset untouched; and a bat's lying shape, refitted to its
    /// body. A winged body standing as it should, with its section, is left
    /// exactly as it is.
    #[test]
    fn a_winged_record_gets_back_what_an_older_client_dropped() {
        for family in [WingedFamily::Bird, WingedFamily::Bat, WingedFamily::Glider] {
            let fitted = fitted_record(default_winged(family));
            let mut again = fitted.clone();
            assert!(
                !restore_body_shape(&mut again),
                "{family:?}: refitted a fit"
            );
            assert_eq!(again, fitted);

            let mut dropped = fitted.clone();
            let super::super::LocomotionConfig::Humanoid(p) = &mut dropped.locomotion else {
                unreachable!("on foot");
            };
            p.flight = None;
            p.walk_speed = Fp(6.5);
            assert!(restore_body_shape(&mut dropped), "{family:?}: not restored");
            let super::super::LocomotionConfig::Humanoid(p) = &dropped.locomotion else {
                unreachable!("on foot");
            };
            let super::super::LocomotionConfig::Humanoid(want) = &fitted.locomotion else {
                unreachable!("on foot");
            };
            assert_eq!(p.flight, want.flight, "{family:?}: the section");
            assert_eq!(p.walk_speed, Fp(6.5), "{family:?}: the owner's run moved");

            if family != WingedFamily::Bird {
                // An older client wrote the bat back upright.
                let mut stood = fitted.clone();
                let super::super::LocomotionConfig::Humanoid(p) = &mut stood.locomotion else {
                    unreachable!("on foot");
                };
                p.shape = OnFootShape::Upright;
                p.flight = None;
                assert!(restore_body_shape(&mut stood), "{family:?}: left upright");
                assert_eq!(stood, fitted, "{family:?}: refitted to another fit");
            }
        }
    }

    /// **A body on another body's collider is refitted, and goes as it went for
    /// its size** (#2131): an old owl of 2.7 m is read as an eagle owl of 1.2 m,
    /// and stood in the capsule, weighed and flew as the larger one. A run or a
    /// jump its owner had tuned keeps its distance from the body's own. A
    /// collider a hair off its own is its own.
    #[test]
    fn a_body_on_another_bodys_collider_is_refitted() {
        let bodies = [WingedFamily::Bird, WingedFamily::Bat, WingedFamily::Glider]
            .map(|family| (format!("{family:?}"), default_winged(family)))
            .into_iter()
            .chain([Beast::Dog, Beast::Cat].map(|beast| (format!("{beast:?}"), beast_of(beast))));
        for (name, body) in bodies {
            let (small, large) = (at_size(body.clone(), -0.8), at_size(body, 0.8));
            let own = fitted_record(small.clone());
            let on_foot = |record: &crate::pds::AvatarRecord| {
                let super::super::LocomotionConfig::Humanoid(p) = &record.locomotion else {
                    unreachable!("on foot");
                };
                (**p).clone()
            };
            let was = fit_on_foot(&large, &HumanoidParams::default());
            let want = on_foot(&own);
            assert!(is_of_another_body(&was, &want), "the premise: {name}");

            let mut stale = own.clone();
            stale.locomotion = was.clone().into_config();
            assert!(restore_body_shape(&mut stale), "{name}: left as it was");
            assert_eq!(on_foot(&stale), want, "{name}");
            assert!(!restore_body_shape(&mut stale), "{name}: refitted twice");

            // Half as fast again as that body runs, and a jump as much higher.
            let mut tuned = was;
            tuned.walk_speed = Fp(tuned.walk_speed.0 * 1.5);
            tuned.jump_impulse = Fp(tuned.jump_impulse.0 * 1.5);
            stale.locomotion = tuned.into_config();
            assert!(restore_body_shape(&mut stale), "{name}: the tuned one");
            let kept = on_foot(&stale);
            let ran = kept.walk_speed.0 / want.walk_speed.0;
            assert!(
                (1.3..=1.7).contains(&ran),
                "{name}: runs {ran} times its own"
            );
            let jumped = kept.jump_impulse.0 / want.jump_impulse.0;
            assert!(
                (1.3..=1.7).contains(&jumped),
                "{name}: jumps {jumped} times its own"
            );

            let mut near = own.clone();
            let super::super::LocomotionConfig::Humanoid(p) = &mut near.locomotion else {
                unreachable!("on foot");
            };
            p.capsule_length = Fp(p.capsule_length.0 + 0.003);
            assert!(!restore_body_shape(&mut near), "{name}: a hair off");
        }
    }

    /// A person whose owner tuned the fields a refit could move, wearing
    /// the prototype's flight section (#1861).
    fn flying_person() -> HumanoidParams {
        HumanoidParams {
            capsule_radius: Fp(0.31),
            capsule_length: Fp(1.07),
            mass: Fp(71.0),
            walk_speed: Fp(6.2),
            jump_impulse: Fp(520.0),
            flight: Some(FlightParams::default()),
            ..HumanoidParams::default()
        }
    }

    /// **A person who flies keeps their section and their tuning through an
    /// edit of their body** (#1875's critic, #1861): an on-foot body of any
    /// kind may carry one, and only a body that WAS winged has a winged
    /// body's section to drop. A rename or a taller stature leaves a standing
    /// person exactly as they were, through [`follow`] and [`follow_body`].
    #[test]
    fn a_flying_person_keeps_their_section_through_an_edit() {
        let person = crate::pds::avatar::wardrobe::engine_default_for_did("did:plc:follow");
        let tuned = flying_person();
        let mut renamed = person.clone();
        renamed.name = String::from("Renamed");
        let mut taller = person.clone();
        if let Archetype::Humanoid(params) = &mut taller.archetype {
            params.height += 0.2;
        }
        for (edit, body) in [("renamed", &renamed), ("taller", &taller)] {
            assert_eq!(
                follow(body, Some(&person), &tuned, &mut None),
                None,
                "a flying person {edit}"
            );
            assert_eq!(follow(body, None, &tuned, &mut None), None, "{edit}");
        }
        let mut record = fitted_record(person.clone());
        record.locomotion = tuned.clone().into_config();
        let kept = record.clone();
        if let Some(rig) = record.body.rigged_mut()
            && let Some(resolved) = rig.resolved.as_mut()
        {
            resolved.body = renamed.clone();
        }
        assert!(
            !follow_body(&mut record, Some(&person), &mut None),
            "a rename refitted a flying person"
        );
        assert_eq!(record.locomotion, kept.locomotion);
    }

    /// **A beast that flies keeps its section through an edit of its body**
    /// (#1875's critic, #1861): a rename moves nothing, and the section
    /// rides a refit of its collider.
    #[test]
    fn a_flying_beast_keeps_its_section_through_an_edit() {
        let dog = beast_of(Beast::Dog);
        let mut on_dog = fit_on_foot(&dog, &HumanoidParams::default());
        on_dog.flight = Some(FlightParams::default());
        let mut named = dog.clone();
        named.name = String::from("Renamed");
        assert_eq!(
            follow(&named, Some(&dog), &on_dog, &mut None),
            None,
            "a flying beast renamed"
        );
        let mut grown = dog.clone();
        if let Archetype::Animal(params) = &mut grown.archetype {
            params.traits.size = 0.5;
        }
        let refit = follow(&grown, Some(&dog), &on_dog, &mut None).expect("refitted");
        assert_ne!(refit.capsule_length, on_dog.capsule_length, "the premise");
        assert_eq!(
            refit.flight, on_dog.flight,
            "a grown beast lost its section"
        );
    }

    /// **The owner's install stands a person under a lying preset up with
    /// their flight section on** (#1875's critic, #1803): the beast's
    /// collider, mass, jump and run go, and the section, which a person may
    /// wear, stays.
    #[test]
    fn a_person_stood_up_on_install_keeps_their_section() {
        let person = crate::pds::avatar::wardrobe::engine_default_for_did("did:plc:follow");
        let mut on_dog = fit_on_foot(&beast_of(Beast::Dog), &HumanoidParams::default());
        on_dog.flight = Some(FlightParams::default());
        let mut lying = fitted_record(person.clone());
        lying.locomotion = HumanoidParams {
            flight: Some(FlightParams::default()),
            ..on_dog.clone()
        }
        .into_config();
        assert!(restore_body_shape(&mut lying), "a person left lying");
        let super::super::LocomotionConfig::Humanoid(stood) = &lying.locomotion else {
            unreachable!("on foot");
        };
        assert!(!stood.is_lying());
        assert_eq!(
            stood.flight,
            Some(FlightParams::default()),
            "a person stood up lost its section"
        );
    }

    /// **A person over a winged body's fit stands up as a person, section or
    /// not** (#1875's critic): the body before the edit says the preset was a
    /// winged body's, so a bird whose section an agent cleared, made a
    /// person, is not left in the bird's capsule at the bird's mass.
    #[test]
    fn a_person_over_a_winged_fit_without_its_section_stands_up_as_a_person() {
        let person = crate::pds::avatar::wardrobe::engine_default_for_did("did:plc:follow");
        for family in [WingedFamily::Bird, WingedFamily::Bat, WingedFamily::Glider] {
            let winged = default_winged(family);
            let own = fit_on_foot(&winged, &HumanoidParams::default());
            let bare = HumanoidParams {
                flight: None,
                ..own.clone()
            };
            let with = follow(&person, Some(&winged), &own, &mut None).expect("stood up");
            let without = follow(&person, Some(&winged), &bare, &mut None)
                .unwrap_or_else(|| panic!("a {family:?} with no section left as it was"));
            assert_eq!(without, with, "a {family:?} with no section");
            let default = HumanoidParams::default();
            assert_eq!(
                (without.mass, without.walk_speed),
                (default.mass, default.walk_speed)
            );
        }
    }

    /// **A winged body's handling is its owner's, and its size refits**
    /// (#1875's critic): through a rename, or a body grown, the flight
    /// numbers the body sizes - its flap power, trim, stall, beat, wingbeat
    /// and take-off - are the new body's, and the ones it does not - its
    /// stamina, recovery, glide ratio, bank, roll and pitch - are the owner's.
    #[test]
    fn a_winged_bodys_handling_is_kept_and_its_size_refits() {
        for family in [WingedFamily::Bird, WingedFamily::Bat, WingedFamily::Glider] {
            let winged = default_winged(family);
            let own = fit_on_foot(&winged, &HumanoidParams::default());
            let mut tuned = own.clone();
            let flight = tuned.flight.as_mut().expect("a winged fit flies");
            flight.flight_power = Fp(0.5);
            flight.trim_speed = Fp(9.0);
            flight.stall_speed = Fp(2.0);
            flight.beat_speed = Fp(4.5);
            flight.wingbeat_rate = Fp(7.0);
            flight.takeoff_speed = Fp(6.0);
            flight.stamina_beats = Fp(48.0);
            flight.stamina_recovery = Fp(20.0);
            flight.glide_ratio = Fp(9.0);
            flight.max_bank = Fp(30.0);
            flight.roll_rate = Fp(300.0);
            flight.pitch_rate = Fp(150.0);
            flight.sanitize();
            let handling = |p: &HumanoidParams| {
                let f = p.flight.as_ref().expect("flies");
                [
                    f.stamina_beats,
                    f.stamina_recovery,
                    f.glide_ratio,
                    f.max_bank,
                    f.roll_rate,
                    f.pitch_rate,
                ]
            };
            let sized = |p: &HumanoidParams| {
                let f = p.flight.as_ref().expect("flies");
                [
                    f.flight_power,
                    f.trim_speed,
                    f.stall_speed,
                    f.beat_speed,
                    f.wingbeat_rate,
                    f.takeoff_speed,
                ]
            };
            assert!(
                sized(&tuned)
                    .iter()
                    .zip(sized(&own))
                    .all(|(tuned, own)| *tuned != own),
                "{family:?}: the premise, every sized number tuned off"
            );
            let mut renamed = winged.clone();
            renamed.name = String::from("Renamed");
            let grown = at_size(default_winged(family), 1.0);
            for (edit, body) in [("renamed", &renamed), ("grown", &grown)] {
                let refit = follow(body, Some(&winged), &tuned, &mut None).expect("refitted");
                assert_eq!(
                    handling(&refit),
                    handling(&tuned),
                    "{family:?} {edit}: the owner's handling"
                );
                assert_eq!(
                    sized(&refit),
                    sized(&fit_on_foot(body, &HumanoidParams::default())),
                    "{family:?} {edit}: the body's size"
                );
            }
        }
    }
}
