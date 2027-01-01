//! What a body leaves on the water: a trail behind one that moves through it,
//! and rings round one that treads it, wades, or falls in.
//!
//! A [`Trail`] is the way a body's bow has gone: points that stay where they
//! were laid and age there, each with how fast the body was and how hard it
//! pushed the water. The water's shader reads the trail as a line, and draws
//! from how far a pixel is from it and how old it is there the wave at the
//! bow, the two arms that spread from it, the waves between them, the foam
//! and the smoothed lane behind (`water.wesl`, `trail_at`). The line's newest
//! point is the body itself, so that a wake begins where its body is and not
//! at the last point laid.
//!
//! A [`Ring`] is one push at one spot: a stroke, a step, a fall.
//!
//! Each client raises its own: a wake is looked at and nothing more, and no
//! two of them need agree. [`super::water_channel`] hands them to the waters.

use std::collections::{HashMap, VecDeque};

use bevy::prelude::*;

use crate::config::terrain::water::wake as wcfg;
use crate::state::CurrentRoomDid;
use crate::water::{WAKE_PARTS_MAX, WakePart};
use crate::weather::smoothstep;

use super::contact::{AvatarContacts, ContactPhase, ContactSample, SurfaceContact, SurfaceKind};

/// A spot a bow went over.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point {
    /// In the world's plane.
    pub at: Vec2,
    /// How long ago it was there (s).
    pub age: f32,
    /// How fast it went (m/s).
    pub speed: f32,
    /// How high the wave at the bow stood (m), and how white the water behind
    /// it was, 0 to 1.
    pub height: f32,
    pub white: f32,
}

/// The way one body has gone on one water.
#[derive(Debug, Clone)]
pub struct Trail {
    pub plane_idx: usize,
    /// Whose it is; nobody's once they have stopped, or left the water.
    of: Option<Entity>,
    /// Half as wide as the body (m).
    half_width: f32,
    /// How long it is to be seen (s).
    lasts: f32,
    /// Where the bow is now.
    bow: Point,
    /// Where it was, the newest first.
    laid: VecDeque<Point>,
}

impl Trail {
    /// The line it is, the newest point first.
    fn points(&self) -> impl Iterator<Item = &Point> {
        self.of.map(|_| &self.bow).into_iter().chain(&self.laid)
    }

    /// Let `dt` seconds go by.
    fn age(&mut self, dt: f32) {
        for point in &mut self.laid {
            point.age += dt;
        }
        // The oldest is kept for as long as the line to it is to be seen.
        while self.laid.len() > 1 && self.laid[self.laid.len() - 2].age >= self.lasts {
            self.laid.pop_back();
        }
        if self.of.is_none() && self.laid.front().is_some_and(|p| p.age >= self.lasts) {
            self.laid.clear();
        }
    }

    /// Take the bow on to `bow`.
    fn go(&mut self, bow: Point) {
        self.bow = bow;
        if self.is_to_be_laid() {
            self.laid.push_front(bow);
        }
    }

    /// Whether the bow has come far enough from the last point, or turned
    /// enough off the line there, to lay another: few on a straight run, many
    /// round a bend.
    fn is_to_be_laid(&self) -> bool {
        let Some(last) = self.laid.front() else {
            return true;
        };
        let gone = self.bow.at - last.at;
        let far = gone.length();
        if far < wcfg::POINT_APART.max(self.bow.speed * wcfg::POINT_LEAST_S) {
            return false;
        }
        let turned = self.laid.get(1).is_some_and(|before| {
            let was = (last.at - before.at).normalize_or_zero();
            was.dot(gone / far) < wcfg::POINT_TURN_COS
        });
        turned || far >= self.bow.speed * wcfg::POINT_MOST_S
    }

    /// The body goes no further: what it left stays.
    fn leave(&mut self) {
        if self.of.take().is_some() {
            self.laid.push_front(self.bow);
        }
    }

    /// Whether the water is still along all of it.
    fn is_flat(&self) -> bool {
        self.points().all(|p| p.height <= FLAT && p.white <= FLAT)
    }
}

/// A wave lower than this (m), or foam thinner, is none.
const FLAT: f32 = 1.0e-3;

/// One push at one spot.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ring {
    pub plane_idx: usize,
    pub at: Vec2,
    pub age: f32,
    /// How long it is to be seen (s).
    pub lasts: f32,
    /// How wide it starts (m).
    pub from: f32,
    /// How high it stands at first (m), and how white the water in it is.
    pub height: f32,
    pub white: f32,
}

/// Every trail and ring on every water.
#[derive(Resource, Default)]
pub struct Wakes {
    pub trails: Vec<Trail>,
    pub rings: Vec<Ring>,
    /// The bodies in the water.
    bodies: HashMap<Entity, Stirs>,
}

/// How a body in the water has moved of late.
#[derive(Debug, Clone, Copy, Default)]
struct Stirs {
    /// Where it was a moment ago.
    at: Vec2,
    /// How it goes (m/s), its jolts smoothed out.
    drift: Vec2,
    /// Metres since its last step, and seconds since its last stroke.
    walked: f32,
    since: f32,
    /// Which hand or foot is next: 1 or -1.
    side: f32,
}

/// What a body does to the water it is in, by how it is in it.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Push {
    /// How much of a swimmer it is and how much of a wader, 0 to 1.
    swims: f32,
    /// How much of what it does shows at the surface, 0 to 1: a little with
    /// its feet in, all of it from the waist on, and nothing any more from
    /// well under.
    shows: f32,
    /// How large it is beside a person: what its waves' height goes by.
    size: f32,
}

impl Push {
    fn of(sample: &ContactSample, depth: f32) -> Self {
        let hull = sample.hull;
        let size = (hull.half_width / wcfg::PERSON_HALF_WIDTH)
            .max(0.1)
            .powf(0.7);
        let under = smoothstep(wcfg::UNDER_FROM, wcfg::UNDER_GONE, depth - hull.height);
        if hull.skims {
            return Self {
                swims: 0.0,
                shows: 1.0 - under,
                size,
            };
        }
        Self {
            swims: smoothstep(0.6, 0.75, sample.intensity),
            shows: smoothstep(0.02, 0.4, sample.intensity) * (1.0 - under),
            size,
        }
    }
}

/// The bow of `sample`'s body, going at `drift`.
fn bow_of(sample: &ContactSample, push: Push, drift: Vec2) -> Point {
    let speed = drift.length();
    let hull = sample.hull;
    // A person stands in the water, and lies in it to swim.
    let lies = if hull.lies_down { push.swims } else { 1.0 };
    let going = smoothstep(wcfg::GOES_FROM, wcfg::GOES_WELL, speed);
    let height = wcfg::BOW_HEIGHT * push.size * push.shows * going;
    let white = push.shows
        * if hull.skims {
            smoothstep(2.0, 8.0, speed)
        } else {
            let kicks = 0.85 * smoothstep(0.8, 2.2, speed);
            let wades = 0.5 * smoothstep(1.8, 4.5, speed);
            wades + (kicks - wades) * push.swims
        };
    let toward = drift / speed.max(0.01);
    Point {
        at: sample.world_pos.xz() + toward * hull.ahead * lies * going,
        age: 0.0,
        speed,
        height: if height > FLAT { height } else { 0.0 },
        white: if white > FLAT { white } else { 0.0 },
    }
}

impl Wakes {
    /// Let `dt` seconds go by.
    fn age(&mut self, dt: f32) {
        for trail in &mut self.trails {
            trail.age(dt);
        }
        self.trails
            .retain(|trail| trail.of.is_some() || !trail.laid.is_empty());
        for ring in &mut self.rings {
            ring.age += dt;
        }
        self.rings.retain(|ring| ring.age < ring.lasts);
    }

    /// `sample`'s body has come into the water: the wave it throws up, by how
    /// hard it fell.
    fn enter(&mut self, sample: &ContactSample, plane_idx: usize) {
        let fall = (-sample.world_vel.y).max(0.0);
        let push = Push::of(sample, 0.0);
        self.rings.push(Ring {
            plane_idx,
            at: sample.world_pos.xz(),
            age: 0.0,
            lasts: wcfg::SPLASH_LASTS,
            from: sample.hull.half_width,
            height: (0.02 + 0.018 * fall.min(6.0)) * push.size,
            white: smoothstep(1.5, 5.0, fall),
        });
        self.bodies.insert(
            sample.avatar,
            Stirs {
                at: sample.world_pos.xz(),
                drift: sample.world_vel.xz(),
                side: 1.0,
                ..default()
            },
        );
    }

    /// `sample`'s body moves about in the water.
    fn stay(&mut self, sample: &ContactSample, plane_idx: usize, depth: f32, dt: f32) {
        let at = sample.world_pos.xz();
        let stirs = self.bodies.entry(sample.avatar).or_insert(Stirs {
            at,
            side: 1.0,
            ..default()
        });
        let step = stirs.at.distance(at);
        stirs.at = at;
        if step > wcfg::TELEPORT {
            *stirs = Stirs {
                at,
                side: 1.0,
                ..default()
            };
            self.leave_trail(sample.avatar);
            return;
        }
        let ease = 1.0 - (-dt / wcfg::DRIFT_EASES_S).exp();
        stirs.drift = stirs.drift.lerp(sample.world_vel.xz(), ease);
        stirs.walked += step;
        stirs.since += dt;
        let push = Push::of(sample, depth);
        let bow = bow_of(sample, push, stirs.drift);

        if !sample.hull.skims && push.shows > 0.05 {
            let across = stirs.drift.normalize_or(Vec2::X).perp() * stirs.side;
            let (ring, height, lasts) = if push.swims < 0.5 {
                // A step, by the way gone, and so none while one stands.
                let quick = smoothstep(0.0, 2.5, bow.speed);
                (
                    (stirs.walked > wcfg::STRIDE).then_some(at + across * 0.12),
                    0.008 + 0.022 * quick * push.shows,
                    wcfg::STEP_LASTS,
                )
            } else if bow.speed < wcfg::GOES_WELL * 0.5 {
                (
                    (stirs.since > wcfg::TREADS_S).then_some(at + across * 0.2),
                    0.02,
                    wcfg::TREAD_LASTS,
                )
            } else {
                // A hand goes in before the head, to one side of it.
                (
                    (stirs.since > wcfg::STROKE_S).then_some(bow.at + across * 0.3),
                    0.014,
                    wcfg::STEP_LASTS,
                )
            };
            if let Some(ring) = ring {
                stirs.walked = 0.0;
                stirs.since = 0.0;
                stirs.side = -stirs.side;
                self.rings.push(Ring {
                    plane_idx,
                    at: ring,
                    age: 0.0,
                    lasts,
                    from: 0.08,
                    height: height * push.size * push.shows,
                    white: 0.0,
                });
            }
        }

        let mine = self
            .trails
            .iter_mut()
            .find(|trail| trail.of == Some(sample.avatar));
        match mine {
            Some(trail) if trail.plane_idx == plane_idx => {
                trail.go(bow);
                if bow.height == 0.0 {
                    trail.leave();
                }
            }
            Some(trail) => trail.leave(),
            None if bow.height > 0.0 => self.trails.push(Trail {
                plane_idx,
                of: Some(sample.avatar),
                half_width: sample.hull.half_width,
                lasts: if sample.hull.skims {
                    wcfg::HULL_LASTS
                } else {
                    wcfg::SWIM_LASTS
                },
                bow,
                laid: [Point {
                    height: 0.0,
                    white: 0.0,
                    ..bow
                }]
                .into(),
            }),
            None => {}
        }
    }

    /// `sample`'s body is out of the water.
    fn leave(&mut self, sample: &ContactSample, plane_idx: usize) {
        self.rings.push(Ring {
            plane_idx,
            at: sample.world_pos.xz(),
            age: 0.0,
            lasts: wcfg::TREAD_LASTS,
            from: sample.hull.half_width,
            height: 0.018 * Push::of(sample, 0.0).size,
            white: 0.0,
        });
        self.leave_trail(sample.avatar);
    }

    fn leave_trail(&mut self, body: Entity) {
        for trail in &mut self.trails {
            if trail.of == Some(body) {
                trail.leave();
            }
        }
    }

    /// What water `plane_idx` is to draw for an eye at `eye`, the nearest
    /// first where there is more than it has room for: its parts, and the box
    /// round them all in the world's plane (least x and z, most x and z).
    pub(crate) fn parts(&self, plane_idx: usize, eye: Vec2) -> (Vec<WakePart>, Vec4) {
        let mut out = Parts::default();
        let mut rings: Vec<&Ring> = (self.rings.iter())
            .filter(|ring| ring.plane_idx == plane_idx)
            .collect();
        let off = |at: Vec2| at.distance_squared(eye);
        rings.sort_by(|a, b| off(a.at).total_cmp(&off(b.at)));
        for ring in rings.into_iter().take(wcfg::RINGS_MOST) {
            out.ring(ring);
        }
        let mut trails: Vec<(f32, &Trail)> = (self.trails.iter())
            .filter(|trail| trail.plane_idx == plane_idx && !trail.is_flat())
            .filter_map(|trail| Some((off(trail.points().next()?.at), trail)))
            .collect();
        trails.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (_, trail) in trails {
            out.trail(trail);
        }
        (out.parts, out.around)
    }
}

/// Parts being gathered for one water.
struct Parts {
    parts: Vec<WakePart>,
    around: Vec4,
}

impl Default for Parts {
    fn default() -> Self {
        Self {
            parts: Vec::new(),
            around: Vec4::new(f32::MAX, f32::MAX, f32::MIN, f32::MIN),
        }
    }
}

impl Parts {
    /// Make the box take in what is within `reach` of `at`.
    fn take_in(&mut self, at: Vec2, reach: f32) {
        let (least, most) = (at - reach, at + reach);
        self.around = Vec4::new(
            self.around.x.min(least.x),
            self.around.y.min(least.y),
            self.around.z.max(most.x),
            self.around.w.max(most.y),
        );
    }

    fn ring(&mut self, ring: &Ring) {
        self.take_in(ring.at, ring.from + ring.lasts * wcfg::RING_RUNS + 0.8);
        self.parts.push(WakePart {
            line: ring.at.extend(ring.from).extend(0.0),
            when: Vec4::new(ring.age, 0.0, ring.lasts, WakePart::RING),
            push: Vec4::new(ring.height, 0.0, 0.0, 0.0),
            foam: Vec4::new(ring.white, 0.0, 0.0, 0.0),
        });
    }

    fn trail(&mut self, trail: &Trail) {
        let points: Vec<&Point> = trail.points().collect();
        let room = WAKE_PARTS_MAX - self.parts.len();
        let lines = (points.len().saturating_sub(1)).min(room);
        let bends = bends(&points);
        for (i, pair) in points.windows(2).take(lines).enumerate() {
            let (new, old) = (pair[0], pair[1]);
            self.take_in(new.at, trail.reach(new));
            self.take_in(old.at, trail.reach(old));
            self.parts.push(WakePart {
                line: new.at.extend(old.at.x).extend(old.at.y),
                when: Vec4::new(
                    new.age,
                    old.age,
                    trail.lasts,
                    if i + 1 == lines {
                        WakePart::LAST_LINE
                    } else {
                        WakePart::LINE
                    },
                ),
                push: Vec4::new(new.height, old.height, new.speed, old.speed),
                foam: Vec4::new(
                    new.white,
                    old.white,
                    trail.half_width,
                    0.5 * (bends[i] + bends[i + 1]),
                ),
            });
        }
    }
}

/// How sharply the line through `points` bends at each of them (1/m): to
/// which side as the turn from x to z has it, and not at all at its ends.
fn bends(points: &[&Point]) -> Vec<f32> {
    let mut out = vec![0.0; points.len()];
    for (bend, at) in out.iter_mut().skip(1).zip(points.windows(3)) {
        let (on, off) = (at[1].at - at[0].at, at[2].at - at[1].at);
        let far = 0.5 * (on.length() + off.length());
        if far > 0.05 {
            *bend = on.angle_to(off) / far;
        }
    }
    out
}

impl Trail {
    /// How far to either side what `point` raised has come (m), and a little:
    /// the shader's own reckoning.
    fn reach(&self, point: &Point) -> f32 {
        let spread = (wcfg::ARMS_SPREAD * point.speed).min(wcfg::ARMS_SPREAD_MOST);
        let out = spread * wcfg::ARMS_TIRE_S * (1.0 - (-point.age / wcfg::ARMS_TIRE_S).exp());
        self.half_width + out + wcfg::ARMS_BEYOND
    }
}

/// The world is left: its wakes are not taken along.
pub fn forget_wakes(mut wakes: ResMut<Wakes>) {
    *wakes = Wakes::default();
}

/// Raise this frame's wakes from the bodies that touch water.
pub fn leave_wakes(
    time: Res<Time>,
    contacts: Res<AvatarContacts>,
    room: Option<Res<CurrentRoomDid>>,
    mut of: Local<Option<String>>,
    mut wakes: ResMut<Wakes>,
) {
    let dt = time.delta_secs();
    let wakes = &mut *wakes;
    // Through a gateway: the water there has never seen them.
    let room = room.as_ref().map(|room| room.0.as_str());
    if of.as_deref() != room {
        *wakes = Wakes::default();
        *of = room.map(str::to_owned);
    }
    wakes.age(dt);
    let mut there: Vec<Entity> = Vec::new();
    for sample in contacts.iter_kind(SurfaceKind::Water) {
        let SurfaceContact::Water {
            plane_idx, depth, ..
        } = sample.surface
        else {
            continue;
        };
        match sample.phase {
            ContactPhase::Enter => wakes.enter(sample, plane_idx),
            ContactPhase::Dwell => wakes.stay(sample, plane_idx, depth, dt),
            ContactPhase::Exit => {
                wakes.leave(sample, plane_idx);
                continue;
            }
        }
        there.push(sample.avatar);
    }
    // Who has gone without leaving the water: out of the world, or muted.
    wakes.bodies.retain(|body, _| there.contains(body));
    for trail in &mut wakes.trails {
        if trail.of.is_some_and(|body| !there.contains(&body)) {
            trail.leave();
        }
    }
    let over = wakes.rings.len().saturating_sub(wcfg::RINGS_KEPT);
    wakes.rings.drain(..over);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::interaction::locomotion::Hull;

    const BODY: Entity = Entity::from_raw_u32(7).unwrap();
    const PERSON: Hull = Hull {
        half_width: wcfg::PERSON_HALF_WIDTH,
        ahead: 0.36,
        height: 1.8,
        lies_down: true,
        skims: false,
    };
    const BOAT: Hull = Hull {
        half_width: 0.9,
        ahead: 2.0,
        height: 1.0,
        lies_down: false,
        skims: true,
    };

    /// `hull` in the water to `intensity`, at `at` and going at `vel`.
    fn sample(hull: Hull, intensity: f32, at: Vec2, vel: Vec3) -> ContactSample {
        ContactSample {
            avatar: BODY,
            world_pos: Vec3::new(at.x, 0.0, at.y),
            world_vel: vel,
            footprint_radius: hull.half_width,
            hull,
            surface: SurfaceContact::Water {
                plane_idx: 0,
                depth: intensity * hull.height,
                surface_y: intensity * hull.height,
                flow_dir: Vec2::ZERO,
            },
            intensity,
            phase: ContactPhase::Dwell,
        }
    }

    /// Who goes along `way` at 60 frames a second, and what it leaves.
    fn go(wakes: &mut Wakes, hull: Hull, intensity: f32, way: impl Fn(f32) -> Vec2, secs: f32) {
        const DT: f32 = 1.0 / 60.0;
        for frame in 0..(secs / DT) as u32 {
            let t = frame as f32 * DT;
            let vel = (way(t + DT) - way(t)) / DT;
            wakes.age(DT);
            let body = sample(hull, intensity, way(t), vel.extend(0.0).xzy());
            wakes.stay(&body, 0, intensity * hull.height, DT);
        }
    }

    fn straight(speed: f32) -> impl Fn(f32) -> Vec2 {
        move |t| Vec2::new(speed * t, 0.0)
    }

    /// A swimmer draws one trail behind them that begins at their bow, and
    /// the line grows no longer than it is to be seen.
    #[test]
    fn a_swimmer_draws_a_line_that_ends() {
        let mut wakes = Wakes::default();
        go(&mut wakes, PERSON, 0.9, straight(2.0), 12.0);
        assert_eq!(wakes.trails.len(), 1);
        let trail = &wakes.trails[0];
        let points: Vec<_> = trail.points().collect();
        assert!((points[0].at.x - 24.0).abs() < 0.5, "{:?}", points[0]);
        assert!(points.windows(2).all(|p| p[0].age <= p[1].age));
        let oldest = points[points.len() - 1];
        assert!(oldest.age >= wcfg::SWIM_LASTS, "{oldest:?}");
        assert!(oldest.age < wcfg::SWIM_LASTS + 2.0 * wcfg::POINT_MOST_S);
        // A straight run is told in few points.
        assert!(points.len() < 14, "{}", points.len());
    }

    /// Who stops leaves the trail to fade, and then there is none.
    #[test]
    fn a_trail_goes_when_its_body_has_stopped() {
        let mut wakes = Wakes::default();
        go(&mut wakes, PERSON, 0.9, straight(2.0), 3.0);
        assert!(!wakes.parts(0, Vec2::ZERO).0.is_empty());
        go(&mut wakes, PERSON, 0.9, |_| Vec2::new(6.0, 0.0), 2.0);
        assert!(wakes.trails.iter().all(|trail| trail.of.is_none()));
        go(&mut wakes, PERSON, 0.9, |_| Vec2::new(6.0, 0.0), 8.0);
        assert!(wakes.trails.is_empty(), "{:?}", wakes.trails);
        // Who treads water still rings it.
        assert!(!wakes.rings.is_empty());
    }

    /// Nobody who is nowhere near the surface marks it, and nobody who jumps
    /// from one place to another draws a line between the two.
    #[test]
    fn a_diver_and_a_jump_leave_nothing() {
        let mut wakes = Wakes::default();
        const DT: f32 = 1.0 / 60.0;
        for frame in 0..200 {
            let at = Vec2::new(frame as f32 * 2.0 * DT, 0.0);
            let body = sample(PERSON, 1.0, at, Vec3::X * 2.0);
            wakes.stay(&body, 0, 6.0, DT);
        }
        assert!(wakes.trails.is_empty() && wakes.rings.is_empty());

        go(&mut wakes, PERSON, 0.9, straight(2.0), 2.0);
        let body = sample(PERSON, 0.9, Vec2::splat(400.0), Vec3::X * 2.0);
        wakes.stay(&body, 0, 1.6, DT);
        let longest = wakes
            .trails
            .iter()
            .flat_map(|t| t.points().zip(t.points().skip(1)))
            .map(|(a, b)| a.at.distance(b.at))
            .fold(0.0, f32::max);
        assert!(longest < 4.0, "{longest}");
    }

    /// Round a bend the line is laid in short pieces and knows which way it
    /// bends; straight on it does not bend.
    #[test]
    fn a_line_knows_its_bends() {
        let bend_of = |way: &dyn Fn(f32) -> Vec2| {
            let mut wakes = Wakes::default();
            go(&mut wakes, BOAT, 0.2, way, 5.0);
            let (parts, _) = wakes.parts(0, Vec2::ZERO);
            let lines: Vec<_> = parts.iter().filter(|p| p.when.w < WakePart::RING).collect();
            assert!(lines.len() > 3);
            let inner = &lines[1..lines.len() - 2];
            inner.iter().map(|p| p.foam.w).sum::<f32>() / inner.len() as f32
        };
        let round = |sign: f32| move |t: f32| Vec2::from_angle(sign * t * 0.5) * 8.0;
        assert!(bend_of(&straight(4.0)).abs() < 0.01);
        let (left, right) = (bend_of(&round(1.0)), bend_of(&round(-1.0)));
        assert!((left.abs() - 1.0 / 8.0).abs() < 0.03, "{left}");
        assert!((left + right).abs() < 0.02, "{left} {right}");
    }

    /// A boat that goes fast stands higher in its bow wave and leaves whiter
    /// water than a swimmer; one that lies still leaves nothing.
    #[test]
    fn a_boat_raises_more_than_a_swimmer() {
        let bow = |hull: Hull, intensity: f32, speed: f32| {
            let body = sample(hull, intensity, Vec2::ZERO, Vec3::X * speed);
            bow_of(&body, Push::of(&body, 0.2), Vec2::X * speed)
        };
        let (boat, swimmer) = (bow(BOAT, 0.2, 8.0), bow(PERSON, 0.9, 2.0));
        assert!(boat.height > 1.5 * swimmer.height, "{boat:?} {swimmer:?}");
        assert!(boat.white > swimmer.white && swimmer.white > 0.3);
        let still = bow(BOAT, 0.2, 0.0);
        assert_eq!((still.height, still.white), (0.0, 0.0));
        // The wave stands before the boat and not in the middle of it.
        assert!((boat.at.x - BOAT.ahead).abs() < 1.0e-3);
    }

    /// However many there are, a water is handed no more than it has room
    /// for, the nearest ones, and the box holds every one of them.
    #[test]
    fn the_nearest_are_handed_over_and_the_box_holds_them() {
        let mut wakes = Wakes::default();
        for body in 0..30 {
            let mut one = Wakes::default();
            go(&mut one, BOAT, 0.2, straight(4.0), 4.0);
            for mut trail in one.trails {
                for point in trail.laid.iter_mut().chain([&mut trail.bow]) {
                    point.at.y += body as f32 * 20.0;
                }
                wakes.trails.push(trail);
            }
        }
        let (parts, around) = wakes.parts(0, Vec2::new(0.0, 100.0));
        assert!(parts.len() <= WAKE_PARTS_MAX);
        assert!(parts.iter().any(|p| (p.line.y - 100.0).abs() < 1.0));
        assert!(!parts.iter().any(|p| p.line.y > 400.0));
        for part in &parts {
            for at in [part.line.xy(), part.line.zw()] {
                assert!(at.cmpge(around.xy()).all() && at.cmple(around.zw()).all());
            }
        }
        assert!(wakes.parts(1, Vec2::ZERO).0.is_empty(), "another water");
    }

    /// `water.wesl` reckons with the same numbers.
    #[test]
    fn the_shader_holds_the_same_numbers() {
        use crate::water::{WAKE_LASTS_AS_IT_DOES, WAKE_WAVES_AS_THEY_ARE};
        let src = std::fs::read_to_string(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/shaders/water.wesl"
        ))
        .expect("water.wesl is a tracked asset");
        for line in [
            format!("const WAKE_PARTS_MAX: u32 = {WAKE_PARTS_MAX}u;"),
            format!("const WAKE_LAST_LINE: f32 = {:.1};", WakePart::LAST_LINE),
            format!("const WAKE_RING: f32 = {:.1};", WakePart::RING),
            format!("const WAKE_WAVES_AS_THEY_ARE: f32 = {WAKE_WAVES_AS_THEY_ARE:.1};"),
            format!("const WAKE_LASTS_AS_IT_DOES: f32 = {WAKE_LASTS_AS_IT_DOES:.1};"),
            format!("const ARMS_SPREAD: f32 = {};", wcfg::ARMS_SPREAD),
            format!(
                "const ARMS_SPREAD_MOST: f32 = {:.1};",
                wcfg::ARMS_SPREAD_MOST
            ),
            format!("const ARMS_TIRE_S: f32 = {:.1};", wcfg::ARMS_TIRE_S),
            format!("const RING_RUNS: f32 = {};", wcfg::RING_RUNS),
        ] {
            assert!(src.contains(&line), "water.wesl does not say `{line}`");
        }
    }

    /// The water behind a gateway has never seen who comes through it.
    #[test]
    fn a_wake_stays_in_its_world() {
        let mut app = App::new();
        app.init_resource::<Time>()
            .init_resource::<AvatarContacts>()
            .init_resource::<Wakes>()
            .insert_resource(CurrentRoomDid("here".into()))
            .add_systems(Update, leave_wakes);
        app.update();
        let ring = Ring {
            plane_idx: 0,
            at: Vec2::ZERO,
            age: 0.0,
            lasts: 5.0,
            from: 0.5,
            height: 0.1,
            white: 0.0,
        };
        app.world_mut().resource_mut::<Wakes>().rings.push(ring);
        app.update();
        assert_eq!(app.world().resource::<Wakes>().rings.len(), 1);
        app.insert_resource(CurrentRoomDid("there".into()));
        app.update();
        assert!(app.world().resource::<Wakes>().rings.is_empty());
    }
}
