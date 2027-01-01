//! The land of a seeded world on its own ground, composed (#2116).
//!
//! A land is a quiet ground - low noise, washed by a little rain - with
//! shapes laid over it (`crate::pds::land_shapes`): the ridges, the
//! river, the bay, the hill the great house stands on, and the level ground
//! the place is built on. Each [`LandKind`] composes its own in a file of its
//! own, in a [`Frame`] - "to the right", "ahead" - that the seed turns and
//! mirrors in the world, so that no two valleys lie alike.
//!
//! **What stands decides what is levelled.** A land is told what will stand
//! on it ([`Needs`]) before it is made: how large the place is, how wide the
//! landmark's ground. It makes a [`Seat`] for the place and a [`Perch`] for
//! each single building that wants one, and hands both on with the shapes.
//! What is sited later - paths, crafts, woods, houses - reads the ground off a
//! probe with the shapes on it, so it stands on what is drawn.
//!
//! Whoever writes a land:
//!
//! * works in the frame: `x` to the right, `z` towards the visitor, `-z`
//!   ahead, the place near the middle, everything within [`REACH`];
//! * draws every number from the [`Roll`] it is given, all of them always, so
//!   one more tree moves no hill;
//! * calls `sinf`, `cosf`, `atan2f` of `libm` only, and nothing else that a
//!   browser rounds another way (#1132): every peer works out this same land.

mod crater;
mod gorge;
mod harbour;
mod headland;
mod hill;
mod islands;
mod peak;
#[cfg(test)]
pub mod proof;
#[cfg(test)]
mod seaside_tests;
mod shore;
mod tables;
mod terraces;
mod valley;
mod winding;

use rand_chacha::ChaCha8Rng;
use rand_chacha::rand_core::{RngCore, SeedableRng};

use crate::pds::types::{Fp, Fp2};
use crate::pds::{LandShapeKind, ShapedPiece};
use crate::seeded::{Aspect, LandKind, PlaceKind, Recipe, Sliders, unit_f32};
pub use shore::{FALL, Hamlet, Mole, MoleFor, Shore};

/// How far from its middle a land may put anything (m): the world's edge lies
/// some 480 m off, and what ends there is cut.
pub const REACH: f32 = 470.0;

/// How steeply a land goes into its sea at least (m a metre, #2165): a beach
/// one walks down. Its quiet ground is almost level, and may lie a hand's
/// breadth over the water for hundreds of metres.
const SHORE_SLOPE: f32 = 0.09;

/// The dice of one part of a world.
#[derive(Clone)]
pub struct Roll(ChaCha8Rng);

impl Roll {
    pub fn new(seed: u64) -> Self {
        Self(ChaCha8Rng::seed_from_u64(seed))
    }

    /// `0..1`.
    pub fn unit(&mut self) -> f32 {
        unit_f32(&mut self.0)
    }

    pub fn between(&mut self, lo: f32, hi: f32) -> f32 {
        lo + self.unit() * (hi - lo)
    }

    /// Up to `spread` either side of `middle`.
    pub fn near(&mut self, middle: f32, spread: f32) -> f32 {
        self.between(middle - spread, middle + spread)
    }

    /// Whether something with this chance happens.
    pub fn chance(&mut self, chance: f32) -> bool {
        self.unit() < chance
    }

    /// `1` or `-1`.
    pub fn side(&mut self) -> f32 {
        if self.unit() < 0.5 { -1.0 } else { 1.0 }
    }

    pub fn pick<T: Copy>(&mut self, items: &[T]) -> T {
        crate::seeded::pick(items, &mut self.0)
    }

    /// One of `items`, by its weight; `None` where all weigh nothing.
    pub fn weighted<T: Copy>(&mut self, items: &[T], weight: impl Fn(T) -> u32) -> Option<T> {
        crate::seeded::pick_weighted(items, weight, &mut self.0)
    }

    /// A whole number in `lo..=hi`.
    pub fn count(&mut self, lo: usize, hi: usize) -> usize {
        (lo + (self.unit() * (hi - lo + 1) as f32) as usize).min(hi)
    }

    pub fn seed(&mut self) -> u64 {
        self.0.next_u64()
    }

    pub fn seed32(&mut self) -> u32 {
        self.0.next_u32()
    }
}

/// Where something lies and which way it looks: a point of the world, "ahead"
/// from it, and whether its right hand is its left.
///
/// In a frame `x` runs to the right and `z` back towards the one who looks:
/// `-z` is ahead, as it is in a building's own numbers.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Frame {
    /// Its middle, world XZ.
    pub at: [f32; 2],
    /// The way it looks, world XZ, a unit vector.
    pub ahead: [f32; 2],
    /// `1`, or `-1` where it is mirrored.
    pub hand: f32,
}

impl Frame {
    /// At `at`, looking along `ahead`, which need not be a unit vector.
    pub fn new(at: [f32; 2], ahead: [f32; 2]) -> Self {
        Self {
            at,
            ahead: unit(ahead),
            hand: 1.0,
        }
    }

    /// A land's own: about the world's middle, turned any way, half of them
    /// mirrored.
    fn rolled(roll: &mut Roll) -> Self {
        let turn = roll.between(0.0, std::f32::consts::TAU);
        let at = [roll.near(0.0, 18.0), roll.near(0.0, 18.0)];
        Self {
            at,
            ahead: [libm::sinf(turn), -libm::cosf(turn)],
            hand: roll.side(),
        }
    }

    /// Its right, world XZ.
    pub fn right(&self) -> [f32; 2] {
        [-self.ahead[1] * self.hand, self.ahead[0] * self.hand]
    }

    /// The way `[x, z]` of the frame, in the world.
    pub fn way(&self, [x, z]: [f32; 2]) -> [f32; 2] {
        let [rx, rz] = self.right();
        [rx * x - self.ahead[0] * z, rz * x - self.ahead[1] * z]
    }

    /// The point `[x, z]` of the frame, in the world.
    pub fn out(&self, p: [f32; 2]) -> [f32; 2] {
        let [x, z] = self.way(p);
        [self.at[0] + x, self.at[1] + z]
    }

    /// The world's point `p` in the frame.
    pub fn own(&self, p: [f32; 2]) -> [f32; 2] {
        let (dx, dz) = (p[0] - self.at[0], p[1] - self.at[1]);
        let [rx, rz] = self.right();
        [
            dx * rx + dz * rz,
            -(dx * self.ahead[0] + dz * self.ahead[1]),
        ]
    }

    /// A frame at `at` of this one, looking along `ahead` of it, with the
    /// same hand.
    pub fn sub(&self, at: [f32; 2], ahead: [f32; 2]) -> Self {
        Self {
            at: self.out(at),
            ahead: unit(self.way(ahead)),
            hand: self.hand,
        }
    }

    /// The yaw a building stands at whose front (-Z) looks ahead.
    pub fn yaw(&self) -> f32 {
        super::settlement::facing(self.ahead)
    }
}

/// `line` through more points, as the engine's curve goes: a way is painted
/// where its ramp was dug.
fn rounded(line: &[[f32; 2]]) -> Vec<[f32; 2]> {
    let last = line.len() - 1;
    let mut round = Vec::new();
    for i in 0..last {
        let (a, b) = (line[i.saturating_sub(1)], line[i]);
        let (c, d) = (line[i + 1], line[(i + 2).min(last)]);
        for k in 0..5 {
            let t = k as f32 / 5.0;
            round.push([0, 1].map(|j: usize| {
                0.5 * (2.0 * b[j]
                    + (c[j] - a[j]) * t
                    + (2.0 * a[j] - 5.0 * b[j] + 4.0 * c[j] - d[j]) * t * t
                    + (3.0 * b[j] - a[j] - 3.0 * c[j] + d[j]) * t * t * t)
            }));
        }
    }
    round.push(line[last]);
    round
}

/// `v` made one long; ahead where it is nothing.
pub fn unit(v: [f32; 2]) -> [f32; 2] {
    let length = (v[0] * v[0] + v[1] * v[1]).sqrt();
    if length > 1e-6 {
        [v[0] / length, v[1] / length]
    } else {
        [0.0, -1.0]
    }
}

/// How far `a` lies from `b` (m).
pub fn apart(a: [f32; 2], b: [f32; 2]) -> f32 {
    super::paths::distance2(a, b).sqrt()
}

/// The generated ground under the shapes.
#[derive(Clone, Copy, Debug)]
pub struct Quiet {
    /// From its lowest to its highest ground (m).
    pub height: f32,
    /// How many swells it has from edge to edge.
    pub swells: f32,
    /// How high the sea stands over its lowest ground (m); under nought no
    /// sea is met but where a shape reaches down to it.
    pub sea: f32,
}

/// Level ground a place is built on.
#[derive(Clone, Copy, Debug)]
pub struct Seat {
    /// Its middle, and the way the land would have a visitor look over it.
    pub frame: Frame,
    /// How far it is level from its middle: to either side, and ahead and
    /// back (m).
    pub half: [f32; 2],
}

/// Level ground for one building that is to be seen from afar.
#[derive(Clone, Debug)]
pub struct Perch {
    /// Its middle, and the way a building on it looks.
    pub frame: Frame,
    /// The radius of its level ground (m).
    pub room: f32,
    /// The way up to it, from its foot to its edge, world XZ.
    pub way: Vec<[f32; 2]>,
}

/// Level ground along a line, one of several over each other: room for a
/// street and a row of houses behind it, looking out over the step below.
#[derive(Clone, Debug)]
pub struct Step {
    /// Where its street runs, world XZ, from its left end to its right.
    pub line: Vec<[f32; 2]>,
    /// How far it is level behind the street and before it (m).
    pub behind: f32,
    pub before: f32,
    /// Whether the place's square goes on it.
    pub main: bool,
    /// The way from its street up to the next one's, or to the head of them
    /// all, world XZ; its foot first.
    pub stair: Vec<[f32; 2]>,
}

/// A land composed.
#[derive(Clone, Debug)]
pub struct Land {
    pub kind: LandKind,
    pub frame: Frame,
    pub quiet: Quiet,
    /// How high its highest ground stands over the quiet ground's lowest (m),
    /// about: what its rock and its snow are read over.
    pub relief: f32,
    pub shapes: Vec<ShapedPiece>,
    /// Where the place goes; never none, the main one first.
    pub seats: Vec<Seat>,
    /// Where single buildings go, the best first.
    pub perches: Vec<Perch>,
    /// Ways the land asks for beside the place's own - over a bridge, up a
    /// terrace - world XZ.
    pub ways: Vec<Vec<[f32; 2]>>,
    /// The water's edge its first seat lies along, where the place asked for
    /// one ([`Draft::waterfront`]).
    pub shore: Option<Shore>,
    /// Ground for a handful of houses each, away from the place: on another
    /// island, across the water.
    pub hamlets: Vec<Hamlet>,
    /// Those of its ways, or parts of them, that it widened for houses down
    /// both sides: [`super::town`] stands rows there once the place is laid
    /// out. World XZ, and how wide the ground is (m).
    pub lined: Vec<(Vec<[f32; 2]>, f32)>,
    /// The steps of a slope that is built on, the lowest first; none on a
    /// land that has none, or whose place stands on one of them alone.
    pub steps: Vec<Step>,
}

/// What will stand on a land.
#[derive(Clone, Copy, Debug)]
pub struct Needs {
    /// How far the place reaches from its middle, to either side, and ahead
    /// and back (m).
    pub place: [f32; 2],
    /// The radius of the ground the landmark stands on (m).
    pub landmark: f32,
    /// Whether the landmark goes on a perch over the place.
    pub perched: bool,
}

/// What a land is written with: its frame, its dice, and what it has so far.
struct Draft {
    frame: Frame,
    roll: Roll,
    sliders: Sliders,
    needs: Needs,
    /// Whether the place is built along the water's edge.
    at_water: bool,
    /// The place that will stand on it.
    place: PlaceKind,
    shapes: Vec<ShapedPiece>,
    shore: Option<Shore>,
    hamlets: Vec<Hamlet>,
}

impl Draft {
    /// How dramatic the land is, as a number between `lo` and `hi`.
    fn drama(&self, lo: f32, hi: f32) -> f32 {
        lo + (hi - lo) * self.sliders.dramatic
    }

    /// A shape of `kind` through `points` of the frame.
    fn lay(
        &mut self,
        kind: LandShapeKind,
        points: &[[f32; 2]],
        width: f32,
        sides: f32,
        height: f32,
    ) -> &mut ShapedPiece {
        let mut piece = ShapedPiece::new(kind, points.iter().map(|&p| self.frame.out(p)));
        // What is all bank has no width, whatever a land's sum leaves it.
        piece.width = Fp(width.max(0.0));
        piece.sides = Fp(sides.max(0.0));
        piece.height = Fp(height);
        piece.seed = self.roll.seed32() >> 8;
        piece.seeded = true;
        self.shapes.push(piece);
        self.shapes.last_mut().expect("just laid")
    }

    /// Mountains, a ridge, one hill.
    fn hill(&mut self, points: &[[f32; 2]], width: f32, sides: f32, height: f32) {
        self.lay(LandShapeKind::Hill, points, width, sides, height);
    }

    /// Ground levelled to its own average, `height` over it.
    fn level(&mut self, points: &[[f32; 2]], width: f32, sides: f32, height: f32) {
        self.lay(LandShapeKind::Level, points, width, sides, height);
    }

    /// Land sunk `deep` under the sea.
    fn bay(&mut self, points: &[[f32; 2]], width: f32, sides: f32, deep: f32) {
        self.lay(LandShapeKind::Bay, points, width, sides, deep);
    }

    /// Water running through `points`, `width` wide, between banks `banks`
    /// wide: land sunk under the sea along a line, so that it is full
    /// wherever it runs. (A shape of the river's kind falls along its line,
    /// and is a dry bed above the sea.)
    fn stream(&mut self, points: &[[f32; 2]], width: f32, banks: f32) {
        let deep = self.roll.between(3.0, 4.5);
        self.bay(points, width, banks, deep);
    }

    /// Up to `n` low hills about the land, none nearer the middle than
    /// `clear` to their feet: what makes a plain a country.
    fn rolling(&mut self, n: usize, clear: f32) {
        for _ in 0..n {
            let up = self.drama(7.0, 20.0) * self.roll.between(0.6, 1.4);
            let sides = up * self.roll.between(4.5, 7.5) + 20.0;
            let long = self.roll.between(0.0, 90.0);
            let turn = self.roll.between(0.0, std::f32::consts::TAU);
            let lie = self.roll.between(0.0, std::f32::consts::TAU);
            let far = self.roll.between(0.0, 1.0);
            let near = clear + sides;
            let out = near + (REACH * 0.96 - near).max(0.0) * far;
            let at = [out * libm::sinf(turn), out * libm::cosf(turn)];
            let run = [long * libm::sinf(lie), long * libm::cosf(lie)];
            let line = [at, [at[0] + run[0], at[1] + run[1]]];
            if near < REACH * 0.96 {
                self.hill(&line, 16.0, sides, up);
            }
        }
    }

    /// `n` ranges of hills round the land's edges, so that no side of it lies
    /// empty: longer and higher than [`Self::rolling`]'s, each somewhere on
    /// its own part of the round, some of them missing.
    fn ranges(&mut self, n: usize, chance: f32) {
        let first = self.roll.between(0.0, std::f32::consts::TAU);
        for k in 0..n {
            let turn =
                first + (k as f32 + self.roll.near(0.0, 0.3)) / n as f32 * std::f32::consts::TAU;
            let (out, bend) = (self.roll.between(385.0, 440.0), self.roll.near(0.0, 0.3));
            let long = self.roll.between(0.12, 0.34);
            let up = self.drama(16.0, 44.0) * self.roll.between(0.7, 1.35);
            let wide = up * self.roll.between(1.5, 2.2) + 34.0;
            let there = self.roll.chance(chance);
            let at = |turn: f32, out: f32| [out * libm::sinf(turn), out * libm::cosf(turn)];
            let line = [
                at(turn - long, out * (1.0 - bend * 0.5)),
                at(turn, out),
                at(turn + long, out * (1.0 + bend * 0.3)),
            ];
            self.part(|d| {
                if there {
                    d.hill(&line, 16.0, wide, up);
                }
            });
        }
    }

    /// Ground levelled `over` metres above the sea, whatever lay there: a
    /// level goes by the average of the ground it finds, so that is made
    /// known first - sunk to the sea, all of it under what is then level.
    fn platform(&mut self, points: &[[f32; 2]], width: f32, sides: f32, over: f32) {
        self.bay(points, width * 0.9, width * 0.05, 1.0);
        self.level(points, width, sides, over + 0.25);
    }

    /// [`Self::shelf`] where water may lie: a level goes by the average of
    /// what it finds, and a lake's bed would sink it.
    fn pier(&mut self, points: &[[f32; 2]], width: f32, sides: f32, over: f32, worn: f32) {
        self.lay(
            LandShapeKind::Level,
            points,
            width * 0.9,
            width * 0.04,
            40.0,
        )
        .weathered = Fp(0.0);
        self.shelf(points, width, sides, over, worn);
    }

    /// [`Self::platform`] with an edge: level `width` metres across and no
    /// more, its wall `sides` wide, `worn` by the weather.
    fn shelf(&mut self, points: &[[f32; 2]], width: f32, sides: f32, over: f32, worn: f32) {
        self.bay(points, width * 0.9, width * 0.05, 1.0);
        self.lay(LandShapeKind::Level, points, width, sides, over + 0.25)
            .weathered = Fp(worn);
    }

    /// What `part` lays, with dice of its own: however many it takes, and
    /// whether it is there at all, what comes after it stays as it was.
    fn part<T>(&mut self, part: impl FnOnce(&mut Self) -> T) -> T {
        let own = Roll::new(self.roll.seed());
        let kept = std::mem::replace(&mut self.roll, own);
        let laid = part(self);
        self.roll = kept;
        laid
    }

    /// A way from `from` to `to`, `up` metres higher, no steeper than a cart
    /// gets up: where the straight one is, it swings out to `side`. The line
    /// it runs along, in the frame.
    fn climb(&mut self, from: [f32; 2], to: [f32; 2], up: f32, side: f32) -> Vec<[f32; 2]> {
        const GRADE: f32 = 0.225;
        let long = apart(from, to).max(1.0);
        let need = up.abs() / GRADE;
        let run = unit([to[0] - from[0], to[1] - from[1]]);
        let line = if need > long {
            // Two legs of a triangle, their corner rounded by the curve.
            let out = ((need * need - long * long).max(0.0)).sqrt() * 0.5;
            let at = |along: f32, off: f32| {
                [
                    from[0] + run[0] * long * along - run[1] * off * side,
                    from[1] + run[1] * long * along + run[0] * off * side,
                ]
            };
            rounded(&[
                from,
                at(0.27, out * 0.62),
                at(0.5, out),
                at(0.73, out * 0.62),
                to,
            ])
        } else {
            vec![from, to]
        };
        let sides = (up.abs() * 0.45).clamp(5.0, 16.0);
        self.lay(LandShapeKind::Ramp, &line, 8.0, sides, 0.0)
            .weathered = Fp(0.1);
        line
    }

    /// `line` of the frame, in the world.
    fn out(&self, line: &[[f32; 2]]) -> Vec<[f32; 2]> {
        line.iter().map(|&p| self.frame.out(p)).collect()
    }

    /// How much further back than it says a place needs level ground (m).
    fn head(&self) -> f32 {
        if self.needs.perched {
            0.0
        } else {
            self.needs.landmark * 0.8
        }
    }

    /// A seat with an edge: level as far as it is asked to be, and
    /// down to the land within `sides`.
    ///
    /// Where the place stands its landmark itself, at its head, it is level
    /// that much further back.
    fn oblong(&mut self, at: [f32; 2], half: [f32; 2], sides: f32, over: f32) -> Seat {
        let more = self.head();
        let middle = [at[0], at[1] - more * 0.5];
        let [hx, hz] = [half[0], half[1] + more * 0.5];
        let (short, long) = (hx.min(hz), hx.max(hz));
        let run = long - short;
        let ends = if hx >= hz {
            [[middle[0] - run, middle[1]], [middle[0] + run, middle[1]]]
        } else {
            [[middle[0], middle[1] - run], [middle[0], middle[1] + run]]
        };
        self.pier(&ends, 2.0 * short + 28.0, sides, over, 0.25);
        Seat {
            frame: self.frame.sub(at, [0.0, -1.0]),
            half,
        }
    }

    fn done(
        self,
        kind: LandKind,
        quiet: Quiet,
        relief: f32,
        seats: Vec<Seat>,
        perches: Vec<Perch>,
    ) -> Land {
        Land {
            kind,
            frame: self.frame,
            quiet,
            relief,
            shapes: self.shapes,
            seats,
            perches,
            ways: Vec::new(),
            shore: self.shore,
            hamlets: self.hamlets,
            lined: Vec::new(),
            steps: Vec::new(),
        }
    }
}

/// The land `recipe` says, made for what will stand on it.
pub fn compose(recipe: &Recipe, needs: Needs) -> Land {
    let mut roll = Roll::new(recipe.seed_of(Aspect::Land));
    let draft = Draft {
        frame: Frame::rolled(&mut roll),
        roll,
        sliders: recipe.sliders,
        needs,
        at_water: recipe.place == PlaceKind::HarbourFront,
        place: recipe.place,
        shapes: Vec::new(),
        shore: None,
        hamlets: Vec::new(),
    };
    let mut land = match recipe.land {
        LandKind::Valley => valley::compose(draft),
        LandKind::Terraces => terraces::compose(draft),
        LandKind::Tables => tables::compose(draft),
        LandKind::Harbour => harbour::compose(draft),
        LandKind::Crater => crater::compose(draft),
        LandKind::Peak => peak::compose(draft),
        LandKind::Gorge => gorge::compose(draft),
        LandKind::Hill => hill::compose(draft),
        LandKind::Islands => islands::compose(draft),
        LandKind::Headland => headland::compose(draft),
    };
    land.kind = recipe.land;
    land
}

impl Land {
    /// Writes the land into a terrain: the quiet ground's numbers, the
    /// shapes, and what the bands are read over.
    pub fn write(&self, terrain: &mut crate::pds::SovereignTerrainConfig) {
        use crate::pds::SovereignGeneratorKind;
        terrain.generator_kind = SovereignGeneratorKind::FbmNoise;
        terrain.octaves = 5;
        terrain.persistence = Fp(0.45);
        terrain.lacunarity = Fp(2.0);
        terrain.base_frequency = Fp(self.quiet.swells);
        terrain.height_scale = Fp(self.quiet.height);
        terrain.cell_scale = Fp(1.9);
        terrain.erosion_enabled = true;
        // A low ground needs little rain, and rain is what loading waits for.
        terrain.erosion_drops = 14_000;
        terrain.thermal_enabled = true;
        terrain.thermal_iterations = 12;
        terrain.thermal_talus_angle = Fp(0.08);
        terrain.band_height = Some(Fp(self.relief));
        terrain.shapes = self.shapes.iter().cloned().map(Into::into).collect();
        terrain.shore_slope = Fp(SHORE_SLOPE);
    }

    /// Its perches' and its own ways, world XZ.
    pub fn all_ways(&self) -> impl Iterator<Item = &Vec<[f32; 2]>> {
        self.perches
            .iter()
            .map(|perch| &perch.way)
            .chain(&self.ways)
            .filter(|way| way.len() > 1)
    }
}

/// The points of a line as a record's.
pub fn points(line: &[[f32; 2]]) -> Vec<Fp2> {
    line.iter().copied().map(Fp2).collect()
}

#[cfg(test)]
pub mod trial;

#[cfg(test)]
mod tests {
    use super::*;

    /// A frame's points come back out of the world as they went in, turned
    /// and mirrored alike, and its ahead is its -z.
    #[test]
    fn a_frame_goes_out_and_comes_back() {
        let mut roll = Roll::new(5);
        for _ in 0..50 {
            let frame = Frame::rolled(&mut roll);
            let p = [roll.near(0.0, 300.0), roll.near(0.0, 300.0)];
            let back = frame.own(frame.out(p));
            assert!(apart(p, back) < 1e-3, "{p:?} came back as {back:?}");
            let ahead = frame.way([0.0, -1.0]);
            assert!(apart(ahead, frame.ahead) < 1e-6);
        }
    }
}
