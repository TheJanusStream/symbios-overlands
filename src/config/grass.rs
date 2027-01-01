//! The GPU grass (`crate::grass`, #1675): a field of blades laid in tiles
//! around the camera, each blade stood on the ground by the vertex shader.

/// A blade's roughness on soaked ground (#1683), from its dry 0.8: wet
/// grass shines.
pub const WET_ROUGHNESS: f32 = 0.4;

/// Side of the smallest grass tile (m), and of the cells a larger one is
/// made of (#1694): the unit the field is laid and moved in.
pub const TILE_M: f32 = 8.0;
/// Blades per square metre in a near tile at the High setting.
pub const BLADES_PER_M2: f32 = 90.0;
/// The share of a near tile's blades the field is thinned to where the
/// middle and the far details begin, and so the most a tile at either
/// carries (`tiles::Detail::share`): a blade there is a pixel or two,
/// and a few of them read as many.
pub const MID_SHARE: f32 = 0.4;
pub const FAR_SHARE: f32 = 0.15;
/// The field keeps every blade out to its `full` distance, and is
/// thinned to the middle share by this many times that distance and to
/// the far share by this many; past that, as the square of the distance
/// (#1694).
pub const MID_AT: f32 = 1.6;
pub const FAR_AT: f32 = 2.5;
/// The field fades out from this share of its reach to its reach.
pub const FADE_FROM: f32 = 0.75;
/// Past [`FAR_AT`] times the full distance the field is laid in larger
/// tiles (#1694) - 16 m ones from this many times that distance, 32 m
/// ones from this many - each four or sixteen copies of an 8 m tile's
/// blades: at High about a third as many tiles, for up to a tenth more
/// vertices (a large tile holds what its nearest point needs).
pub const LARGE_AT: [f32; 2] = [1.25, 2.5];
/// Thin ground grows its grass in clumps (`ground_common.wesl`'s
/// `grass_density`, which the blades and the ground under them both
/// read, #1695): up to this many times its own density in a clump, by
/// this share of how thin the ground is - times the world's clumpiness
/// (#1702), at most all of it (`tiles::clump_share`). The tiles' CPU
/// bound of what can grow (`tiles::most_density`, #1693) reads them; a
/// test pins the shader's literals to them.
pub const CLUMP_PEAK: f32 = 2.2;
pub const CLUMP_SHARE: f32 = 0.85;
/// The tussocks' spacing (m, `grass.wesl`'s), and how far of the way to
/// its tussock's middle a blade on thin ground stands moved (#2091,
/// `ground_common.wesl`'s `tufted`): this share times the world's
/// clumpiness, at most the second. Thin grass stands in tufts.
pub const TUSSOCK_M: f32 = 1.6;
pub const GATHER: f32 = 0.42;
pub const GATHER_MOST: f32 = 0.66;
/// The ground hides a tile behind it (#1693, `grass::horizon`): never
/// one nearer than this (m), and the ground between is looked at in
/// this many places along the way.
pub const HORIZON_NEAR: f32 = 16.0;
pub const HORIZON_SAMPLES: u32 = 16;
/// A tile found seen is looked at again once the camera has moved this
/// far (m); one found hidden, every frame.
pub const HORIZON_RETEST: f32 = 1.0;
/// A tile drawing a share switches to a smaller one only once what it
/// needs falls this far under the smaller (a share it lacks, at once):
/// a tile on the line does not swap its mesh every frame.
pub const SHARE_HYSTERESIS: f32 = 0.9;

/// How much of the ground grass hides seen 45 degrees from straight
/// above, as `1 - exp(-CARPET_DEPTH)`, for blades [`crate::basis::ground::BLADE_HEIGHT`] tall
/// and [`crate::basis::ground::BLADE_WIDTH`] wide, ninety a square metre, facing every way
/// (#1695) - and for a world's grass as it grows unset, at any dry
/// share: dry grass stands taller but its blades are as much thinner. A
/// world's taller or wider blades hide as much more (#1702,
/// `grass::profile::GrassProfile::carpet_depth`).
pub const CARPET_DEPTH: f32 = 1.5;
/// How far a blade's tip leans in the room's wind at its default speed
/// (m); a stronger wind leans it further, to two and a half times this,
/// and a storm's gust front up to two and a half times that again
/// (`ground_common.wesl`'s `STORM_LEAN`, #1684).
pub const WIND_LEAN: f32 = 0.12;
/// The bodies the grass parts around, at most: the nearest to the
/// camera.
pub const MAX_BENDERS: usize = 8;
/// How far (m) from a body's middle the blades lean away, at least; a
/// body with collider bounds parts as far as its footprint's longer
/// half-side and this margin beyond it.
pub const BEND_REACH: f32 = 0.9;
pub const BEND_MARGIN: f32 = 0.4;
/// How high above its feet (m) a body without collider bounds is taken
/// to stand at most: a person's middle.
pub const BODY_DROP: f32 = 1.0;
/// A ground cover scatter of this many grass tufts makes the room's
/// grass layers as lush as they come; fewer, less so.
pub const LUSH_TUFTS: f32 = 1_500.0;
/// A flower card stands among a dozen blades or so: the share of the
/// blades that are flowers is this share of the room's ground cover
/// cards that are, and at most [`MAX_FLOWER_SHARE`] - a lush room's
/// wildflower clumps are a third of its grass cards, and a flower in
/// fifty blades is a meadow in flower.
pub const FLOWERS_PER_CARD: f32 = 0.06;
pub const MAX_FLOWER_SHARE: f32 = 0.02;
/// The flowers' colours in a world with no flower cards to take them
/// from (#1700), linear RGB: daisy white, buttercup yellow, cornflower
/// violet and clover pink. They show only once its owner sets a flower
/// share.
pub const DEFAULT_FLOWERS: [[f32; 3]; 4] = [
    [0.87, 0.87, 0.79],
    [0.87, 0.58, 0.02],
    [0.16, 0.08, 0.46],
    [0.64, 0.16, 0.31],
];

/// The flowers that are plants (`crate::grass::flowers`, #2163): the side of
/// their tiles (m), and the plants a tile has places for, a square metre -
/// what the thickest middle of a drift can hold.
pub const FLOWER_TILE_M: f32 = 3.0;
pub const FLOWERS_PER_M2: f32 = 14.0;
/// How many plants a flowering blade is worth - a plant is larger than one, so
/// fewer show as much - and the most a square metre has on average, however
/// many of a world's blades flower.
pub const PLANTS_PER_BLADE: f32 = 1.5;
pub const MOST_FLOWERS_PER_M2: f32 = 4.5;
/// How many steps the share of a tile's plants its mesh holds goes by: a mesh
/// for each step and detail, and no more vertices than a step too many.
pub const FLOWER_SHARES: usize = 16;
/// The drifts (`grass_common.wesl`'s `flower_drift`, its constants pinned to
/// these): how far from one thick place to the next (m) and to the smaller
/// patches in them, between which heights of their noise flowers go from thin
/// to thick, and how thin.
pub const DRIFT_M: f32 = 6.5;
pub const DRIFT_FINE_M: f32 = 2.3;
pub const DRIFT_FROM: f32 = 0.46;
pub const DRIFT_FULL: f32 = 0.74;
pub const DRIFT_THIN: f32 = 0.16;

/// How one quality setting draws the plants: how far they reach (m) before
/// blades with coloured tips stand for them, from where on with fewer corners
/// and with the fewest, and the share of them that grows.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FlowerField {
    pub reach: f32,
    pub middle: f32,
    pub far: f32,
    pub density: f32,
}

/// One quality setting's field: how far it reaches (m), the share of
/// [`BLADES_PER_M2`] its tiles carry, and how far (m) it keeps every
/// blade before it thins - past the player at the game camera's 12 m,
/// except at Low, which keeps five in six of them there (#1696). A
/// thinner field's blades are wider ([`Field::blade_width`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Field {
    pub reach: f32,
    pub density: f32,
    pub full: f32,
    /// Its flowers near by.
    pub flowers: FlowerField,
}
impl Field {
    /// Its blades' width at the root (m) in a world whose blades are
    /// `width` wide ([`crate::basis::ground::BLADE_WIDTH`] unset; #1702): wider by the inverse
    /// square root of the field's share (#1696), so a thinner field
    /// covers the ground as the square root of its share - as a far
    /// field's blades widen by its thinning (`grass.wesl`).
    pub fn blade_width(&self, width: f32) -> f32 {
        width / self.density.sqrt()
    }
}

pub const LOW: Field = Field {
    reach: 48.0,
    density: 0.5,
    full: 10.0,
    flowers: FlowerField {
        reach: 15.0,
        middle: 3.5,
        far: 7.0,
        density: 0.75,
    },
};
pub const MEDIUM: Field = Field {
    reach: 80.0,
    density: 0.7,
    full: 14.0,
    flowers: FlowerField {
        reach: 21.0,
        middle: 4.5,
        far: 9.0,
        density: 0.9,
    },
};
pub const HIGH: Field = Field {
    reach: 128.0,
    density: 1.0,
    full: 16.0,
    flowers: FlowerField {
        reach: 27.0,
        middle: 5.0,
        far: 11.0,
        density: 1.0,
    },
};
