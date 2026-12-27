//! What somebody shaped into the generated ground by hand: a hill, a level
//! place, a river, a ramp, a bay, a crater - and a tunnel through it.
//!
//! The terrain's record keeps them as an ordered list
//! ([`SovereignTerrainConfig::shapes`](crate::pds::SovereignTerrainConfig::shapes)),
//! a few numbers each, and `symbios_ground` lays them over whatever land the
//! terrain's own numbers made, after its rain. A height is said over the land
//! beneath, so a hill stays a hill when the land under it is made anew. No
//! height of the finished ground is kept anywhere: every visitor works out
//! the same one, to the last bit.
//!
//! A tunnel (#2122) is the one that moves no height: it is dug through the
//! finished ground (`crate::terrain::tunnels`), so it is no shape of the
//! engine's, and [`ShapedPiece::engine`] has none for it.
//!
//! **Kinds are read openly.** A shape this build cannot read - a kind of a
//! newer client's, or one whose numbers are not numbers - is
//! [`LandShape::Newer`]: nothing is drawn for it, it keeps its place in the
//! list, and it is written back exactly as it came. That differs from most
//! open unions here, whose `Unknown` refuses to be written (#1111): a hill
//! too many or too few is a small thing to see, and a world nobody can save
//! because one hill of it is newer is not.

use serde::{Deserialize, Deserializer, Serialize, Serializer};

use super::sanitize::limits;
use super::types::{Fp, Fp2};

/// The kinds of shape this build draws.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LandShapeKind {
    /// A hill of one point, a ridge of several; with a height below nothing
    /// a hollow.
    Hill,
    /// A level place to build on.
    Level,
    /// A river's bed along a line, always falling.
    River,
    /// An even way from its first point's ground to its last's.
    Ramp,
    /// A piece of land sunk under the sea.
    Bay,
    /// A bowl with a rim.
    Crater,
    /// A way through the inside of the land, from mouth to mouth, or a cave
    /// with one mouth and a chamber at its end.
    Tunnel,
}

/// What a tunnel's mouths and its inside are made of.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TunnelMade {
    /// Hewn into the land's own rock, and left so.
    #[default]
    Rock,
    /// An arch of cut stones at each mouth.
    Stone,
    /// Propped with beams, as a mine is.
    Timber,
    /// A smooth concrete lining.
    Concrete,
    /// A pipe of steel rings.
    Metal,
}

impl TunnelMade {
    /// All of them, in the order the tools show them.
    pub const ALL: [Self; 5] = [
        Self::Rock,
        Self::Stone,
        Self::Timber,
        Self::Concrete,
        Self::Metal,
    ];

    /// Its word in the record and in an agent's commands.
    pub fn word(self) -> &'static str {
        match self {
            Self::Rock => "rock",
            Self::Stone => "stone",
            Self::Timber => "timber",
            Self::Concrete => "concrete",
            Self::Metal => "metal",
        }
    }

    /// The one `word` names.
    pub fn of_word(word: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|made| made.word() == word)
    }
}

/// Whether a tunnel comes out at its other end.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TunnelEnd {
    /// As the land has it: out on the other side, or a cave where the other
    /// side is too high up to walk to.
    #[default]
    Ground,
    /// It comes out, however steep that makes it.
    Through,
    /// It ends in a chamber inside the hill.
    Cave,
}

impl TunnelEnd {
    /// All of them.
    pub const ALL: [Self; 3] = [Self::Ground, Self::Through, Self::Cave];

    /// Its word in the record and in an agent's commands.
    pub fn word(self) -> &'static str {
        match self {
            Self::Ground => "ground",
            Self::Through => "through",
            Self::Cave => "cave",
        }
    }

    /// The one `word` names.
    pub fn of_word(word: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|end| end.word() == word)
    }
}

impl LandShapeKind {
    /// Every kind, in the order the tools show them.
    pub const ALL: [Self; 7] = [
        Self::Hill,
        Self::Level,
        Self::River,
        Self::Ramp,
        Self::Bay,
        Self::Crater,
        Self::Tunnel,
    ];

    /// Its word in the record and in an agent's commands.
    pub fn word(self) -> &'static str {
        match self {
            Self::Hill => "hill",
            Self::Level => "level",
            Self::River => "river",
            Self::Ramp => "ramp",
            Self::Bay => "bay",
            Self::Crater => "crater",
            Self::Tunnel => "tunnel",
        }
    }

    /// The kind `word` names.
    pub fn of_word(word: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|kind| kind.word() == word)
    }

    /// The fewest points that make one.
    pub fn least_points(self) -> usize {
        match self {
            Self::River | Self::Ramp | Self::Tunnel => 2,
            _ => 1,
        }
    }

    /// What the engine lays on the land for it: nothing for a tunnel.
    fn engine(self) -> Option<gen_jobs::ground::ShapeKind> {
        use gen_jobs::ground::ShapeKind;
        Some(match self {
            Self::Hill => ShapeKind::Hill,
            Self::Level => ShapeKind::Level,
            Self::River => ShapeKind::River,
            Self::Ramp => ShapeKind::Ramp,
            Self::Bay => ShapeKind::Bay,
            Self::Crater => ShapeKind::Crater,
            Self::Tunnel => return None,
        })
    }
}

/// One shape this build draws.
#[derive(Clone, Debug, PartialEq)]
pub struct ShapedPiece {
    pub kind: LandShapeKind,
    /// Where it stands, in the world's X and Z (m): one point, or the line
    /// it follows.
    pub points: Vec<Fp2>,
    /// How wide its middle is (m); a tunnel's, from wall to wall.
    pub width: Fp,
    /// How far its sides run out past the middle (m); for a cave, how much
    /// further its chamber opens to each side.
    pub sides: Fp,
    /// How far it lifts or sinks the ground (m); below nothing a hill is a
    /// hollow and a level place lies deeper. A ramp has none, and a tunnel's
    /// is its headroom.
    pub height: Fp,
    /// How much wind and rain had of it, `0..1`: smooth as drawn at nothing.
    /// A tunnel's rock is hewn that roughly.
    pub weathered: Fp,
    /// Which one of all the weathered shapes of these numbers it is.
    pub seed: u32,
    /// Where its weathering is counted from, when its first point is not
    /// that place any more: a ridge keeps its crags while one end is pulled.
    pub pin: Option<Fp2>,
    /// The seeded land's own, touched by no hand since: another roll of the
    /// world brings its own in its place, and keeps what a hand laid.
    pub seeded: bool,
    /// A tunnel's alone: what it is made of, and whether it comes out.
    pub made: TunnelMade,
    pub end: TunnelEnd,
}

impl ShapedPiece {
    /// One of `kind` through `points` in the sizes it starts with.
    pub fn new(kind: LandShapeKind, points: impl IntoIterator<Item = [f32; 2]>) -> Self {
        let [width, sides, height, weathered] = match kind.engine() {
            Some(engine) => {
                let start = gen_jobs::ground::Shape::new(engine, Vec::new());
                [start.width, start.sides, start.height, start.weathered]
            }
            // Wide enough for a car and high enough for a rider.
            None => [5.0, 4.0, 4.0, 1.0],
        };
        Self {
            kind,
            points: points.into_iter().map(Fp2).collect(),
            width: Fp(width),
            sides: Fp(sides),
            height: Fp(height),
            weathered: Fp(weathered),
            seed: 0,
            pin: None,
            seeded: false,
            made: TunnelMade::default(),
            end: TunnelEnd::default(),
        }
    }

    /// Its middle: where a list or a menu says it is.
    pub fn middle(&self) -> [f32; 2] {
        let count = self.points.len().max(1) as f32;
        let sum = self
            .points
            .iter()
            .fold([0.0, 0.0], |s, p| [s[0] + p.0[0], s[1] + p.0[1]]);
        sum.map(|v| v / count)
    }

    /// Moves the whole of it, its weathering with it.
    pub fn move_by(&mut self, by: [f32; 2]) {
        for point in self.points.iter_mut().chain(&mut self.pin) {
            point.0[0] += by[0];
            point.0[1] += by[1];
        }
    }

    /// Moves one point of it. A line whose first point goes keeps its
    /// weathering where it was; what has one point only takes it along.
    pub fn move_point(&mut self, n: usize, to: [f32; 2]) {
        let alone = self.points.len() == 1;
        let Some(point) = self.points.get_mut(n) else {
            return;
        };
        let was = std::mem::replace(point, Fp2(to));
        if alone {
            if let Some(pin) = &mut self.pin {
                pin.0[0] += to[0] - was.0[0];
                pin.0[1] += to[1] - was.0[1];
            }
        } else if n == 0 && self.pin.is_none() {
            self.pin = Some(was);
        }
    }

    /// Runs it through `points` instead, as a hand pulled it: [`Self::move_point`]
    /// for whatever became of its first one.
    pub fn go_through(&mut self, points: &[[f32; 2]]) {
        if let Some(first) = points.first()
            && self.points.first().is_some_and(|was| was.0 != *first)
        {
            self.move_point(0, *first);
        }
        self.points = points.iter().copied().map(Fp2).collect();
    }

    /// Bounded as a record keeps it; `false` where it is no shape.
    fn sanitize(&mut self) -> bool {
        let start = Self::new(self.kind, []);
        let bound = |value: &mut Fp, lo: f32, hi: f32, start: Fp| {
            let read = if value.0.is_finite() { *value } else { start };
            *value = read.clamped(lo, hi);
        };
        let reach = limits::MAX_PATH_REACH;
        self.points.retain(|p| p.0.iter().all(|v| v.is_finite()));
        self.points.truncate(limits::MAX_LAND_SHAPE_POINTS);
        for point in &mut self.points {
            point.0 = point.0.map(|v| v.clamp(-reach, reach));
        }
        self.pin = self
            .pin
            .filter(|p| p.0.iter().all(|v| v.is_finite()))
            .map(|p| Fp2(p.0.map(|v| v.clamp(-reach, reach))));
        let most = limits::MAX_LAND_SHAPE_HEIGHT;
        let (width, sides, height) = if self.kind == LandShapeKind::Tunnel {
            (
                limits::TUNNEL_WIDTH,
                (0.0, limits::MAX_TUNNEL_CHAMBER),
                limits::TUNNEL_HEADROOM,
            )
        } else {
            self.made = TunnelMade::default();
            self.end = TunnelEnd::default();
            (
                (0.0, limits::MAX_LAND_SHAPE_WIDTH),
                (0.0, limits::MAX_LAND_SHAPE_SIDES),
                (-most, most),
            )
        };
        bound(&mut self.width, width.0, width.1, start.width);
        bound(&mut self.sides, sides.0, sides.1, start.sides);
        bound(&mut self.height, height.0, height.1, start.height);
        bound(&mut self.weathered, 0.0, 1.0, start.weathered);
        !self.points.is_empty()
    }

    /// The engine's own form of it, still in the world's X and Z: every
    /// number as the wire holds it (#1704), so an owner's half-stopped slider
    /// builds the ground its visitors build. The ground it is laid on moves
    /// it to its own corner (`crate::terrain::reshape`): only that knows how
    /// large it is, a Berlin square's being the square's. `None` for a
    /// tunnel, which moves no height.
    pub fn engine(&self) -> Option<gen_jobs::ground::Shape> {
        Some(self.engine_as(self.kind.engine()?))
    }

    /// The smooth line it follows through its points, in the world's X and Z.
    pub fn line(&self) -> Vec<[f32; 2]> {
        // A tunnel bends as a ramp does.
        let kind = self.kind.engine();
        self.engine_as(kind.unwrap_or(gen_jobs::ground::ShapeKind::Ramp))
            .line()
    }

    fn engine_as(&self, kind: gen_jobs::ground::ShapeKind) -> gen_jobs::ground::Shape {
        let place = |p: &Fp2| p.0.map(|v| Fp(v).on_wire().0);
        let mut shape = gen_jobs::ground::Shape::new(kind, self.points.iter().map(place).collect());
        shape.width = self.width.on_wire().0;
        shape.sides = self.sides.on_wire().0;
        shape.height = self.height.on_wire().0;
        shape.weathered = self.weathered.on_wire().0;
        shape.seed = self.seed;
        shape.pin = self.pin.as_ref().map(place);
        shape
    }
}

/// One entry of the terrain's list: see the [module docs](self).
#[derive(Clone, Debug, PartialEq)]
pub enum LandShape {
    Piece(ShapedPiece),
    /// What this build cannot read, as it came.
    Newer(serde_json::Value),
}

impl LandShape {
    /// The shape, where this build draws it.
    pub fn piece(&self) -> Option<&ShapedPiece> {
        match self {
            Self::Piece(piece) => Some(piece),
            Self::Newer(_) => None,
        }
    }

    pub fn piece_mut(&mut self) -> Option<&mut ShapedPiece> {
        match self {
            Self::Piece(piece) => Some(piece),
            Self::Newer(_) => None,
        }
    }
}

impl From<ShapedPiece> for LandShape {
    fn from(piece: ShapedPiece) -> Self {
        Self::Piece(piece)
    }
}

/// A piece as it is written: what stands at its start value is left out only
/// where that value is the same for every kind.
#[derive(Serialize, Deserialize)]
struct PieceOnWire {
    kind: LandShapeKind,
    points: Vec<Fp2>,
    #[serde(skip_serializing_if = "Option::is_none")]
    width: Option<Fp>,
    #[serde(skip_serializing_if = "Option::is_none")]
    sides: Option<Fp>,
    #[serde(skip_serializing_if = "Option::is_none")]
    height: Option<Fp>,
    #[serde(skip_serializing_if = "Option::is_none")]
    weathered: Option<Fp>,
    #[serde(default, skip_serializing_if = "is_zero")]
    seed: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pin: Option<Fp2>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    seeded: bool,
    #[serde(default, skip_serializing_if = "is_start")]
    made: TunnelMade,
    #[serde(default, skip_serializing_if = "is_start")]
    end: TunnelEnd,
}

fn is_start<T: Default + PartialEq>(value: &T) -> bool {
    *value == T::default()
}

fn is_zero(seed: &u32) -> bool {
    *seed == 0
}

impl Serialize for LandShape {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Piece(piece) => PieceOnWire {
                kind: piece.kind,
                points: piece.points.clone(),
                width: Some(piece.width),
                sides: Some(piece.sides),
                height: (piece.kind != LandShapeKind::Ramp).then_some(piece.height),
                weathered: (piece.weathered.on_wire() != Fp::ONE).then_some(piece.weathered),
                seed: piece.seed,
                pin: piece.pin,
                seeded: piece.seeded,
                made: piece.made,
                end: piece.end,
            }
            .serialize(s),
            Self::Newer(value) => value.serialize(s),
        }
    }
}

impl<'de> Deserialize<'de> for LandShape {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = serde_json::Value::deserialize(d)?;
        let Ok(read) = PieceOnWire::deserialize(&value) else {
            return Ok(Self::Newer(value));
        };
        let start = ShapedPiece::new(read.kind, []);
        Ok(Self::Piece(ShapedPiece {
            kind: read.kind,
            points: read.points,
            width: read.width.unwrap_or(start.width),
            sides: read.sides.unwrap_or(start.sides),
            height: read.height.unwrap_or(start.height),
            weathered: read.weathered.unwrap_or(start.weathered),
            seed: read.seed,
            pin: read.pin,
            seeded: read.seeded,
            made: read.made,
            end: read.end,
        }))
    }
}

/// How large one entry this build cannot read may be, and how deep: far more
/// than a shape of numbers needs, and too little to hide a world in.
const NEWER_BYTES: usize = 8 * 1_024;
const NEWER_DEPTH: usize = 8;

/// Whether `value` is one a record can hold: no fraction, which its format
/// has none of, and nothing nested without end.
fn keeps(value: &serde_json::Value, depth: usize) -> bool {
    use serde_json::Value;
    depth > 0
        && match value {
            Value::Number(n) => !n.is_f64(),
            Value::Array(items) => items.iter().all(|v| keeps(v, depth - 1)),
            Value::Object(fields) => fields.values().all(|v| keeps(v, depth - 1)),
            Value::Null | Value::Bool(_) | Value::String(_) => true,
        }
}

/// Bounds a terrain's shapes as its record keeps them.
pub(crate) fn sanitize(shapes: &mut Vec<LandShape>) {
    shapes.retain_mut(|shape| match shape {
        LandShape::Piece(piece) => piece.sanitize(),
        LandShape::Newer(value) => {
            value.is_object()
                && keeps(value, NEWER_DEPTH)
                && serde_json::to_vec(value).is_ok_and(|bytes| bytes.len() <= NEWER_BYTES)
        }
    });
    let mut tunnels = 0;
    shapes.retain(|shape| {
        let tunnel = shape
            .piece()
            .is_some_and(|piece| piece.kind == LandShapeKind::Tunnel);
        tunnels += usize::from(tunnel);
        !tunnel || tunnels <= limits::MAX_TUNNELS
    });
    shapes.truncate(limits::MAX_LAND_SHAPES);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pds::SovereignTerrainConfig;
    use crate::pds::sanitize::Sanitize as _;
    use serde_json::json;

    fn read(terrain: serde_json::Value) -> SovereignTerrainConfig {
        serde_json::from_value(terrain).expect("a terrain reads")
    }

    /// A terrain nobody shaped says nothing of shapes: an old world's record
    /// is what it was.
    #[test]
    fn a_terrain_without_shapes_does_not_mention_them() {
        let written = serde_json::to_value(SovereignTerrainConfig::default()).unwrap();
        assert!(written.get("shapes").is_none(), "{written}");
    }

    /// Every kind comes back as it was written, and in its place.
    #[test]
    fn shapes_come_back_as_they_were_written() {
        let mut terrain = SovereignTerrainConfig::default();
        for (n, kind) in LandShapeKind::ALL.into_iter().enumerate() {
            let mut piece = ShapedPiece::new(kind, [[1.5, -2.25], [40.0, 8.0]]);
            piece.seed = n as u32;
            piece.weathered = Fp(n as f32 / 5.0);
            piece.seeded = n % 2 == 0;
            terrain.shapes.push(piece.into());
            assert_eq!(LandShapeKind::of_word(kind.word()), Some(kind));
            assert_eq!(json!(kind), json!(kind.word()), "one word everywhere");
        }
        terrain.sanitize();
        let back = read(serde_json::to_value(&terrain).unwrap());
        assert_eq!(back.shapes, terrain.shapes);
    }

    /// A tunnel is kept with what it is made of and where it ends, says
    /// neither where nobody chose, is bounded as a thing one walks through,
    /// and lays nothing on the land.
    #[test]
    fn a_tunnel_is_kept_and_moves_no_height() {
        let plain = ShapedPiece::new(LandShapeKind::Tunnel, [[0.0, 0.0], [60.0, 0.0]]);
        let written = serde_json::to_value(LandShape::from(plain.clone())).unwrap();
        assert!(written.get("made").is_none() && written.get("end").is_none());
        let mut chosen = plain.clone();
        chosen.made = TunnelMade::Timber;
        chosen.end = TunnelEnd::Cave;
        chosen.width = Fp(900.0);
        chosen.height = Fp(-3.0);
        let mut terrain = SovereignTerrainConfig {
            shapes: vec![plain.into(); 40],
            ..Default::default()
        };
        terrain.shapes.insert(0, chosen.into());
        terrain.sanitize();
        assert_eq!(terrain.shapes.len(), limits::MAX_TUNNELS);
        assert!(terrain.engine_shapes().is_empty());
        let back = read(serde_json::to_value(&terrain).unwrap());
        assert_eq!(back.shapes, terrain.shapes);
        let piece = back.shapes[0].piece().unwrap();
        assert_eq!(
            (piece.made, piece.end),
            (TunnelMade::Timber, TunnelEnd::Cave)
        );
        assert_eq!(piece.width.0, limits::TUNNEL_WIDTH.1);
        assert_eq!(piece.height.0, limits::TUNNEL_HEADROOM.0);
        for made in TunnelMade::ALL {
            assert_eq!(json!(made), json!(made.word()));
            assert_eq!(TunnelMade::of_word(made.word()), Some(made));
        }
        for end in TunnelEnd::ALL {
            assert_eq!(json!(end), json!(end.word()));
            assert_eq!(TunnelEnd::of_word(end.word()), Some(end));
        }
    }

    /// A kind of a newer client's, or numbers this build cannot read: kept,
    /// written back exactly, not drawn, and no reason not to save.
    #[test]
    fn what_a_newer_client_shaped_is_kept_and_written_back() {
        let written = json!({ "shapes": [
            { "kind": "hill", "points": [[0, 0]] },
            { "kind": "volcano", "points": [[10_000, 0]], "lava": { "hot": true } },
            { "kind": "river", "points": "round the back" },
        ]});
        let mut terrain = read(written.clone());
        terrain.sanitize();
        assert_eq!(terrain.shapes.len(), 3);
        assert_eq!(terrain.engine_shapes().len(), 1, "only the hill is drawn");
        let back = serde_json::to_value(&terrain).expect("it can be saved");
        assert_eq!(back["shapes"][1], written["shapes"][1]);
        assert_eq!(back["shapes"][2], written["shapes"][2]);
        assert!(crate::pds::read_back(&terrain).is_some());
    }

    /// A hostile list is bounded, and what is no shape at all goes.
    #[test]
    fn a_hostile_list_is_bounded() {
        let mut wild = ShapedPiece::new(LandShapeKind::Hill, vec![[f32::NAN, 0.0]; 3]);
        assert!(!wild.clone().sanitize(), "no point left");
        wild.points = vec![Fp2([1e30, -1e30]); 1_000];
        wild.width = Fp(f32::INFINITY);
        wild.height = Fp(-1e9);
        wild.pin = Some(Fp2([f32::NAN; 2]));
        let mut terrain = SovereignTerrainConfig {
            shapes: vec![wild.into(); 1_000],
            ..Default::default()
        };
        terrain
            .shapes
            .insert(0, LandShape::Newer(json!({ "kind": "x", "at": 0.5 })));
        terrain.shapes.insert(
            0,
            LandShape::Newer(json!({ "kind": "y", "text": "z".repeat(NEWER_BYTES) })),
        );
        terrain.shapes.insert(0, LandShape::Newer(json!("hill")));
        terrain.sanitize();
        assert_eq!(terrain.shapes.len(), limits::MAX_LAND_SHAPES);
        let piece = terrain.shapes[0].piece().expect("the wild ones are left");
        assert_eq!(piece.points.len(), limits::MAX_LAND_SHAPE_POINTS);
        assert_eq!(piece.height, Fp(-limits::MAX_LAND_SHAPE_HEIGHT));
        assert_eq!(piece.width, ShapedPiece::new(LandShapeKind::Hill, []).width);
        assert_eq!(piece.pin, None);
    }

    /// The keys of the ground: a shape changes the ground's and leaves the
    /// generated land's, which the streets and lots go by, alone.
    #[test]
    fn a_shape_changes_the_ground_and_not_the_land_under_it() {
        let plain = SovereignTerrainConfig::default();
        let mut shaped = plain.clone();
        shaped
            .shapes
            .push(ShapedPiece::new(LandShapeKind::Hill, [[0.0, 0.0]]).into());
        assert_ne!(shaped.ground(), plain.ground());
        assert_ne!(shaped.land(), plain.land());
        assert_eq!(shaped.unshaped().ground(), plain.ground());
    }

    /// Pulled by one end a line keeps its crags; moved whole it takes them.
    #[test]
    fn a_line_pulled_by_its_first_point_is_pinned_where_it_was() {
        let mut ridge = ShapedPiece::new(LandShapeKind::Hill, [[0.0, 0.0], [50.0, 0.0]]);
        ridge.move_point(0, [-10.0, 5.0]);
        ridge.move_point(0, [-20.0, 5.0]);
        assert_eq!(ridge.pin, Some(Fp2([0.0, 0.0])));
        ridge.move_by([1.0, 2.0]);
        assert_eq!(ridge.pin, Some(Fp2([1.0, 2.0])));
        let mut bent = ShapedPiece::new(LandShapeKind::Hill, [[0.0, 0.0], [50.0, 0.0]]);
        bent.go_through(&[[0.0, 0.0], [20.0, 9.0], [50.0, 0.0]]);
        assert_eq!((bent.pin, bent.points.len()), (None, 3));
        bent.go_through(&[[20.0, 9.0], [50.0, 0.0]]);
        assert_eq!(bent.pin, Some(Fp2([0.0, 0.0])), "its first point is gone");
        let mut hill = ShapedPiece::new(LandShapeKind::Hill, [[0.0, 0.0]]);
        hill.go_through(&[[9.0, 9.0]]);
        assert_eq!(hill.pin, None, "a hill of one point goes as it is");
    }
}
