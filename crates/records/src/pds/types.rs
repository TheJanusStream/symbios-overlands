//! Shared primitives used across every PDS submodule: fixed-point wire
//! wrappers ([`Fp`], [`Fp2`], [`Fp3`], [`Fp4`], [`Fp64`]), common record
//! primitives ([`TransformData`], [`WaterRelation`], [`BiomeFilter`],
//! [`ScatterBounds`]), and the string-keyed serde helpers used by
//! [`crate::pds::Generator`] for `u64` seeds and `HashMap<u8|u16, _>` fields.

use bevy::prelude::*;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// DAG-CBOR float scale. Every `f32` goes to the wire as `i32` scaled by this.
pub const FP_SCALE: f32 = 10_000.0;

/// 1677.7216, where a value's product with [`FP_SCALE`] reaches 2^24: under
/// it [`from_wire`] reads every integer exactly, from it up only the
/// integers an `f32` holds.
const EXACT_PRODUCT_BELOW: f32 = 16_777_216.0 / FP_SCALE;

/// The integer the wire holds for `value` (#1705). Under 1677.7216 it is
/// `value` times [`FP_SCALE`] worked out exactly in `f64` and rounded once:
/// the `f32` product is rounded twice, and from 512 up its own rounding
/// could carry a value read from a record past a half step, so a record
/// saved unchanged wrote back an integer it never read (a seeded track's
/// 756.0842 Hz came back 756.0843). From 1677.7216 up the `f32` product
/// stays: there [`from_wire`] reads only the integers an `f32` holds, the
/// `f32` product is always one of them, and an exact product could write
/// one the reader rounds to its neighbour. Saturating, as an `as` cast is:
/// a non-finite or out-of-range value is bad data for the sanitiser to
/// bound, never a write that fails.
pub fn to_wire(value: f32) -> i32 {
    if value.abs() < EXACT_PRODUCT_BELOW {
        (f64::from(value) * f64::from(FP_SCALE)).round() as i32
    } else {
        (value * FP_SCALE).round() as i32
    }
}

/// The `f32` a wire integer `n` reads as: `n` over [`FP_SCALE`], as every
/// release has read it. It stays so (#1705): a reader that read an integer
/// differently would draw one stored record two ways, one per client
/// version. With [`to_wire`], measured over every `i32`: a value read under
/// 1024 writes its own integer back, and a value of any size reads back the
/// same after one write and read (from 1024 up an `f32` cannot hold four
/// decimals, so not every integer there is one of its own).
pub(crate) fn from_wire(n: i64) -> f32 {
    n as f32 / FP_SCALE
}

/// Read one wire scalar the way the whole fixed-point layer must read them:
/// **wide, then saturating** (#1119).
///
/// Our own writer emits `i32`, so reading `i32` looks sufficient. It is not,
/// and the reason is the failure it causes rather than the values it
/// rejects. `Fp` sits inside every room, avatar and inventory record; a
/// narrow read turns one out-of-range integer anywhere in the tree into a
/// *parse* failure, and a parse failure discards the entire record before
/// [`Sanitize`](crate::pds::sanitize::Sanitize) - whose job is precisely to
/// bound values like this - ever runs. `fetch.rs` then substitutes the
/// DID-seeded default and shows the recovery banner, so the owner's world
/// is replaced by a stranger's on every login while their real record sits
/// intact on the PDS. Out-of-range data is bad *data*; making it a bad
/// parse is what loses the world.
///
/// Reading `i64` - the widest integer the AT Protocol data model has - and
/// saturating on the `as f32` cast means such a value arrives as a finite
/// number for `sanitize` to clamp. This matches the rule `symbios-avatar`
/// documents for its `scaled` module in the same PDS repo; the two
/// fixed-point layers now at least agree on how to read.
///
/// The grid does not move: every value an `i32` writer can emit round-trips
/// through `i64` bit-for-bit, so no stored record decodes differently than
/// it did before.
fn unscale_wide<'de, D: Deserializer<'de>>(d: D) -> Result<f32, D::Error> {
    Ok(from_wire(i64::deserialize(d)?))
}

/// [`unscale_wide`] for a fixed-length array of wire scalars.
///
/// The `where` clause is serde's, not ours: it still implements
/// `Deserialize` for arrays through a per-length macro rather than over
/// const generics, so the bound has to be spelled out at each call.
fn unscale_wide_array<'de, D: Deserializer<'de>, const N: usize>(d: D) -> Result<[f32; N], D::Error>
where
    [i64; N]: Deserialize<'de>,
{
    let ints = <[i64; N]>::deserialize(d)?;
    Ok(ints.map(from_wire))
}

/// Serialize a `u64` as a JSON **string** rather than a number.
///
/// JSON has no native integer type - most parsers (including the ones in
/// front of ATProto PDSes) decode all numbers as IEEE-754 `f64`, which can
/// only represent integers exactly up to `2^53` (≈ 9.0e15). Our 64-bit FNV
/// seeds routinely run above that, and when the PDS rounds them through
/// `f64` its DAG-CBOR encoder either loses precision and rejects the
/// record or crashes outright with `500 InternalServerError`. Encoding as
/// a string side-steps the float hop entirely; the wire form is just a
/// decimal literal in quotes.
pub mod u64_as_string {
    use serde::{Deserialize, Deserializer, Serializer};

    pub fn serialize<S: Serializer>(value: &u64, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&value.to_string())
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<u64, D::Error> {
        let s = String::deserialize(d)?;
        s.parse::<u64>().map_err(serde::de::Error::custom)
    }
}

/// [`u64_as_string`] for an optional seed: `Some` is the same quoted decimal,
/// and `None` is meant to be left off the wire altogether - pair it with
/// `#[serde(default, skip_serializing_if = "Option::is_none")]`, so a record
/// that never set the field keeps the bytes it had before the field existed
/// (#1505). A `null` read back is `None`.
pub mod option_u64_as_string {
    use serde::{Deserialize, Deserializer, Serializer};

    pub fn serialize<S: Serializer>(value: &Option<u64>, s: S) -> Result<S::Ok, S::Error> {
        match value {
            Some(value) => super::u64_as_string::serialize(value, s),
            None => s.serialize_none(),
        }
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Option<u64>, D::Error> {
        Option::<String>::deserialize(d)?
            .map(|s| s.parse::<u64>().map_err(serde::de::Error::custom))
            .transpose()
    }
}

/// Fixed-point `f32` wrapper - (de)serialises as `i32` scaled by 10_000.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Fp(pub f32);

impl Fp {
    pub const ZERO: Fp = Fp(0.0);
    pub const ONE: Fp = Fp(1.0);

    /// Exactly zero - the `skip_serializing_if` predicate for optional
    /// scalar knobs whose "off" state is `0.0`.
    pub fn is_zero(&self) -> bool {
        self.0 == 0.0
    }

    /// Whether `self` is written as zero: the skip predicate for an optional
    /// scalar, compared as the wire holds it (#1565), so a value a hair off
    /// zero is left out as zero is rather than written out as a zero.
    pub(crate) fn is_wire_zero(&self) -> bool {
        to_wire(self.0) == 0
    }

    /// `self` as a peer reads it back: rounded onto the wire's 1/10 000
    /// grid as it is written, and read back as it is read. A value every
    /// peer must agree on to the bit - a turning day's length (#1677) - is
    /// kept as this. A value read from a record comes back unchanged, at
    /// any size (#1705).
    pub fn on_wire(self) -> Fp {
        Fp(from_wire(i64::from(to_wire(self.0))))
    }

    /// `self` clamped into `[lo, hi]`, with any non-finite value collapsed
    /// to `lo`. `f32::clamp` propagates NaN, so a hostile record could
    /// otherwise carry a NaN straight through a sanitiser into a transform.
    pub(crate) fn clamped(self, lo: f32, hi: f32) -> Fp {
        if self.0.is_finite() {
            Fp(self.0.clamp(lo, hi))
        } else {
            Fp(lo)
        }
    }
}

impl From<f32> for Fp {
    fn from(v: f32) -> Self {
        Fp(v)
    }
}

impl From<Fp> for f32 {
    fn from(v: Fp) -> f32 {
        v.0
    }
}

impl Serialize for Fp {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_i32(to_wire(self.0))
    }
}

impl<'de> Deserialize<'de> for Fp {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        Ok(Fp(unscale_wide(d)?))
    }
}

/// Fixed-point `[f32; 2]` wrapper.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Fp2(pub [f32; 2]);

impl From<[f32; 2]> for Fp2 {
    fn from(v: [f32; 2]) -> Self {
        Fp2(v)
    }
}

impl Serialize for Fp2 {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        self.0.map(to_wire).serialize(s)
    }
}

impl<'de> Deserialize<'de> for Fp2 {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        Ok(Fp2(unscale_wide_array(d)?))
    }
}

/// Fixed-point `[f32; 3]` wrapper.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Fp3(pub [f32; 3]);

impl Fp2 {
    /// `self` as a peer reads it back: each component rounded onto the
    /// wire's 1/10 000 grid, as [`Fp::on_wire`] rounds one.
    pub fn on_wire(self) -> Fp2 {
        Fp2(self.0.map(|v| Fp(v).on_wire().0))
    }
}

impl From<[f32; 3]> for Fp3 {
    fn from(v: [f32; 3]) -> Self {
        Fp3(v)
    }
}

impl Fp3 {
    /// The integers the wire holds for this: each component scaled by
    /// [`FP_SCALE`] and rounded, as it is written.
    pub fn wire(&self) -> [i32; 3] {
        self.0.map(to_wire)
    }

    /// `self` as a peer reads it back: each component rounded onto the
    /// wire's 1/10 000 grid, as [`Fp::on_wire`] rounds one.
    pub fn on_wire(self) -> Fp3 {
        Fp3(self.0.map(|v| Fp(v).on_wire().0))
    }
}

impl Serialize for Fp3 {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        self.wire().serialize(s)
    }
}

impl<'de> Deserialize<'de> for Fp3 {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        Ok(Fp3(unscale_wide_array(d)?))
    }
}

/// Fixed-point `[f32; 4]` wrapper (quaternions, RGBA colours).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Fp4(pub [f32; 4]);

impl From<[f32; 4]> for Fp4 {
    fn from(v: [f32; 4]) -> Self {
        Fp4(v)
    }
}

impl Fp4 {
    /// The integers the wire holds for this: each component scaled by
    /// [`FP_SCALE`] and rounded, as it is written.
    pub fn wire(&self) -> [i32; 4] {
        self.0.map(to_wire)
    }
}

impl Serialize for Fp4 {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        self.wire().serialize(s)
    }
}

impl<'de> Deserialize<'de> for Fp4 {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        Ok(Fp4(unscale_wide_array(d)?))
    }
}

/// `f64` fixed-point wrapper - same scaling rules as [`Fp`]. Used for
/// noise frequency/scale fields in `bevy_symbios_texture` which operate
/// in double precision.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Fp64(pub f64);

impl From<f64> for Fp64 {
    fn from(v: f64) -> Self {
        Fp64(v)
    }
}

impl Fp64 {
    /// `self` as a peer reads it back: rounded onto the wire's 1/10 000
    /// grid, as [`Fp::on_wire`] rounds an `Fp`.
    pub fn on_wire(self) -> Fp64 {
        Fp64((self.0 * f64::from(FP_SCALE)).round() / f64::from(FP_SCALE))
    }
}

impl Serialize for Fp64 {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_i32((self.0 * FP_SCALE as f64).round() as i32)
    }
}

impl<'de> Deserialize<'de> for Fp64 {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        // Wide for the same reason as [`Fp`] - and `f64` holds every `i64`
        // to within its own precision, so nothing saturates here at all.
        Ok(Fp64(i64::deserialize(d)? as f64 / FP_SCALE as f64))
    }
}

/// `value` as a peer reads it back (#1704): written as the wire writes it
/// and read back, so every fixed-point field in it sits on the 1/10 000
/// grid exactly where [`Fp::on_wire`] puts one. What a deriver hands on,
/// so the world its owner draws is the one every peer draws from the
/// published record: a hair's difference in a terrain's floats is a
/// different shoreline once erosion has run. `None` where `value` cannot
/// be written (a variant this build only carries opaquely, #1111). Through
/// the written bytes, not a JSON value tree, so a seeded world's few hundred
/// kilobytes cost about their own size at the peak - wasm's memory never
/// gives back what it once grew to.
pub fn read_back<T: Serialize + serde::de::DeserializeOwned>(value: &T) -> Option<T> {
    serde_json::from_slice(&serde_json::to_vec(value).ok()?).ok()
}

/// How big a placement draws its item, as a factor (#2080): 1 is the item's
/// own size, which is what an absent key reads as and is not written. On the
/// wire a fixed-point number like every other.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlacementSize(pub f32);

impl PlacementSize {
    /// The smallest and the largest a thing may be drawn. Wide enough for a
    /// doll's house and a giant's chair; short of a size at which a thing
    /// can no longer be found again, or swallows the world.
    pub const RANGE: std::ops::RangeInclusive<f32> = 0.05..=20.0;

    /// Whether this is written as 1 - the skip predicate, compared as the
    /// wire holds it (#1565), so a size a hair off 1 out of a drag is left
    /// out as 1 is.
    pub fn is_one(&self) -> bool {
        to_wire(self.0) == to_wire(1.0)
    }

    /// `factor` times this size, kept within [`Self::RANGE`].
    pub fn times(self, factor: f32) -> Self {
        Self(self.0 * factor).bounded()
    }

    /// Within [`Self::RANGE`]; a number that is none is the item's own size.
    pub fn bounded(self) -> Self {
        if self.0.is_finite() {
            Self(self.0.clamp(*Self::RANGE.start(), *Self::RANGE.end()))
        } else {
            Self::default()
        }
    }
}

impl Default for PlacementSize {
    fn default() -> Self {
        Self(1.0)
    }
}

impl Serialize for PlacementSize {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        Fp(self.0).serialize(s)
    }
}

impl<'de> Deserialize<'de> for PlacementSize {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        Ok(Self(Fp::deserialize(d)?.0))
    }
}

/// Rigid-body transform encoded as fixed-point arrays on the wire.
///
/// Default-eliding wire format (#695): identity components (zero
/// translation, unit rotation, unit scale) are omitted on write and filled
/// back in by the container `#[serde(default)]`, so the identity transform
/// every child prim starts from serializes as `{}` - and callers holding a
/// fully-identity transform skip the field via [`TransformData::is_identity`].
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct TransformData {
    pub translation: Fp3,
    /// Quaternion in `[x, y, z, w]` order.
    pub rotation: Fp4,
    pub scale: Fp3,
}

// Elided by their wire form (#1565): a pose computed in memory is often a
// hair off a default - a scale of 0.99999994 out of a matrix, a yaw of 1e-7 -
// and is written as the default's integers, so a reload reads the default
// back and would leave out what the first save wrote.
crate::pds::serde_util::impl_default_eliding_serialize!(TransformData {
    translation (wire),
    rotation (wire),
    scale (wire),
});

impl TransformData {
    /// `true` when the whole transform is the identity default as the wire
    /// holds it - the skip predicate for `transform` fields (#695). Compared
    /// on the wire (#1565): a transform a hair off the identity is written
    /// as the identity, so it is skipped as one, or a reload - which reads
    /// the identity back - would save it differently.
    pub fn is_identity(&self) -> bool {
        let identity = Self::default();
        self.translation.wire() == identity.translation.wire()
            && self.rotation.wire() == identity.rotation.wire()
            && self.scale.wire() == identity.scale.wire()
    }
}

impl Default for TransformData {
    fn default() -> Self {
        Self {
            translation: Fp3([0.0; 3]),
            rotation: Fp4([0.0, 0.0, 0.0, 1.0]),
            scale: Fp3([1.0; 3]),
        }
    }
}

/// The Bevy transform a stored one stands for, its rotation normalised
/// (#1565): the sanitiser keeps a stored rotation as the wire holds it, up to
/// `sanitize::common::UNIT_QUAT_TOLERANCE` off unit length, and a Bevy
/// rotation should be unit. A zero rotation - one no sanitiser has seen -
/// stands for none.
impl From<&TransformData> for Transform {
    fn from(t: &TransformData) -> Self {
        Transform {
            translation: Vec3::from_array(t.translation.0),
            rotation: Vec4::from_array(t.rotation.0)
                .try_normalize()
                .map_or(Quat::IDENTITY, Quat::from_vec4),
            scale: Vec3::from_array(t.scale.0),
        }
    }
}

/// The rotation to store for a part now posed at `posed` whose record holds
/// `stored` (#1565): `stored` itself while `posed` is still the rotation it
/// stands for - after a drag that only moved the part - and `posed`
/// otherwise. A Bevy rotation made from a stored one is normalised
/// (`From<&TransformData> for Transform`), and writing it back unchanged
/// would round a kept rotation onto the grid again: one in sixty would move
/// a step. A pose read back through the scene's matrices can be a few units
/// in the last place off, and can come back negated, which is the same
/// rotation.
pub fn rotation_after(stored: Fp4, posed: Quat) -> Fp4 {
    let standing = Vec4::from_array(stored.0)
        .try_normalize()
        .unwrap_or(Vec4::W);
    let posed_v = Vec4::from(posed);
    let off = (standing - posed_v)
        .abs()
        .max_element()
        .min((standing + posed_v).abs().max_element());
    if off <= 1e-5 {
        stored
    } else {
        Fp4(posed.to_array())
    }
}

impl From<Transform> for TransformData {
    fn from(t: Transform) -> Self {
        Self {
            translation: Fp3(t.translation.to_array()),
            rotation: Fp4(t.rotation.to_array()),
            scale: Fp3(t.scale.to_array()),
        }
    }
}

pub(crate) fn default_true() -> bool {
    true
}

/// Wire-format skip predicate for `#[serde(default = "default_true")]`
/// bool fields (#695): a still-true value is elided and restored on read.
pub(crate) fn is_true(b: &bool) -> bool {
    *b
}

/// Wire-format skip predicate for plain `#[serde(default)]` bool fields
/// (#695): a still-false value is elided and restored on read.
pub(crate) fn is_false(b: &bool) -> bool {
    !*b
}

/// Whether a sampled point should be accepted above, below, or regardless of
/// the world's water surface. `Both` is the no-op default.
///
/// Open union (#1119) even though it is a bare string on the wire rather
/// than a `$type` tag: it rides inside `BiomeFilter` on every Scatter
/// placement, so it is in the *manifest*. Without the fallback arm, one
/// relation this build has never heard of - a future `Shoreline`, say -
/// failed the whole `room/self` decode, and the recovery banner that
/// followed offers to wipe the room. A filter is the wrong place to lose a
/// world over.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum WaterRelation {
    /// No water constraint - keep points on either side of the surface.
    #[default]
    Both,
    /// Keep only points with world Y ≥ water surface.
    Above,
    /// Keep only points with world Y < water surface.
    Below,
    /// A relation from a newer engine. Filters like [`Both`](Self::Both) -
    /// showing every sample is the honest degradation, because this build
    /// cannot know which half the newer client meant to hide - and refuses
    /// to serialize, so opening such a room and saving it cannot rewrite
    /// the owner's constraint as `Both` for real.
    #[serde(other, skip_serializing)]
    Unknown,
}

/// Combined biome + water filter applied to each scatter sample. An empty
/// `biomes` list is "any biome"; `water = Both` is "any side". The
/// all-defaults filter is a no-op and accepts every sample.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct BiomeFilter {
    /// Allowed dominant splat layers, any-of. Empty = every biome passes.
    /// `0 = Grass, 1 = Dirt, 2 = Rock, 3 = Snow`.
    #[serde(default)]
    pub biomes: Vec<u8>,
    /// Water-surface relation. `Both` imposes no constraint.
    #[serde(default)]
    pub water: WaterRelation,
}

impl BiomeFilter {
    /// `true` when neither the biome allow-list nor the water relation
    /// imposes any constraint. Lets the caller skip expensive per-sample
    /// work when the filter is a no-op.
    ///
    /// [`WaterRelation::Unknown`] counts as no constraint for the same
    /// reason [`accepts`](Self::accepts) lets it through: this build has no
    /// idea which side a future relation excludes, and the fast path must
    /// agree with the slow one or the two disagree about the same record.
    pub fn is_noop(&self) -> bool {
        self.biomes.is_empty() && matches!(self.water, WaterRelation::Both | WaterRelation::Unknown)
    }

    /// Accept / reject a sample. `water_level` is `None` when the record has
    /// no water generator - in that case `Above` collapses to accept (all
    /// ground on a dry-land record *is* above water, so a land-targeted
    /// filter keeps behaving sensibly) while `Below` fails closed (#914):
    /// there is no below-water ground to stand on, and silently placing an
    /// aquatic species across dry land would be #335 all over again.
    ///
    /// `Above` demands a freeboard margin, not just `y >= wl`: a sample
    /// exactly at the waterline puts a tree trunk in the surf (and the
    /// water shader's wave displacement floods anything marginal), so
    /// "above water" means "far enough above to read as land".
    pub fn accepts(&self, biome: u8, y: f32, water_level: Option<f32>) -> bool {
        /// Required terrain clearance (m) over the water line for
        /// [`WaterRelation::Above`] - covers visual wave amplitude plus
        /// a believable dry bank.
        const ABOVE_FREEBOARD: f32 = 0.5;

        if !self.biomes.is_empty() && !self.biomes.contains(&biome) {
            return false;
        }
        // The catch-all covers `Both`, a water-relative filter on a record
        // with no water, and `Unknown` - a relation from a newer engine,
        // which accepts everything rather than guessing at a half to hide.
        match (self.water, water_level) {
            (WaterRelation::Above, Some(wl)) => y >= wl + ABOVE_FREEBOARD,
            (WaterRelation::Below, Some(wl)) => y < wl,
            (WaterRelation::Below, None) => false,
            _ => true,
        }
    }
}

/// Clamp a `[min, max]` band into `[lo, hi]` and swap the ends if they are
/// inverted. A `None` band is left alone - that is "no constraint", which is
/// different from an empty one.
fn sanitize_band(band: &mut Option<Fp2>, lo: f32, hi: f32) {
    if let Some(Fp2([a, b])) = band {
        let (mut x, mut y) = (
            if a.is_finite() { a.clamp(lo, hi) } else { lo },
            if b.is_finite() { b.clamp(lo, hi) } else { hi },
        );
        if x > y {
            std::mem::swap(&mut x, &mut y);
        }
        *a = x;
        *b = y;
    }
}

/// Scatter region shape for `Placement::Scatter`.
#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(tag = "type")]
pub enum ScatterBounds {
    #[serde(rename = "circle")]
    Circle { center: Fp2, radius: Fp },
    #[serde(rename = "rect")]
    Rect {
        center: Fp2,
        extents: Fp2,
        #[serde(default)]
        rotation: Fp,
    },
}

impl Default for ScatterBounds {
    fn default() -> Self {
        ScatterBounds::Circle {
            center: Fp2([0.0, 0.0]),
            radius: Fp(64.0),
        }
    }
}

/// Placement-naturalness knobs for `Placement::Scatter` (#912) - the dials
/// that turn a flat uniform sprinkle into something that reads as *grown*.
/// All-zero / `None` is the historical behaviour and is elided on the wire,
/// so records written before this struct existed decode unchanged.
///
/// The knobs are grouped into one sub-struct rather than added as five
/// sibling fields on the variant deliberately: an enum struct-variant has no
/// functional-update syntax, so every construction site must spell out every
/// field. One field means one line per site now, and WS5's microbiome dials
/// extend the struct without touching them again.
///
/// **Determinism.** Two of these (`clumping`, `edge_falloff`) are pure
/// remappings of an already-drawn sample and two (`scale_jitter`,
/// `tilt_jitter`) are drawn from a side stream keyed off the scatter's
/// `local_seed`; `max_slope_deg` only *rejects*, `ground_tilt` reads the
/// ground under a copy and `individuals` counts the copies, and neither draws
/// anything. None of them consumes a draw from
/// the placement RNG, so changing any knob leaves every surviving
/// instance's position exactly where it was. The discipline that buys that
/// is documented in the `world_builder::compile::scatter` module (a private
/// module, so this is deliberately not a link).
#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq)]
pub struct ScatterNaturalness {
    /// How hard each sample is pulled toward its nearest cluster seed,
    /// `0` (flat uniform - the historical distribution) to `1` (every
    /// sample collapses onto a seed). Cluster seeds are themselves derived
    /// from `local_seed`, so a stand grows in patches rather than at an
    /// even density. `0.5` roughly halves each patch's radius, which reads
    /// as thickets with clearings between them.
    #[serde(default, skip_serializing_if = "Fp::is_zero")]
    pub clumping: Fp,
    /// Density falloff toward the bounds edge, as an exponent on the
    /// normalised radius. `0` is flat; `1` thins the rim noticeably; `2`+
    /// concentrates hard on the middle. Gives a stand a soft boundary
    /// instead of a mown circular edge.
    #[serde(default, skip_serializing_if = "Fp::is_zero")]
    pub edge_falloff: Fp,
    /// Per-instance uniform scale spread, as a half-width in log space:
    /// the scale factor lands in `[e^-j, e^+j]`. `0.18` gives roughly
    /// 0.84× to 1.20×, which is what kills the pixel-identical-clone read
    /// without any instance looking mis-sized.
    #[serde(default, skip_serializing_if = "Fp::is_zero")]
    pub scale_jitter: Fp,
    /// Per-instance lean off vertical, in radians, applied in a random
    /// azimuth. `0.12` ≈ 7°, about right for grass and shrubs; trees want
    /// less (a visibly leaning trunk reads as damaged, not natural).
    #[serde(default, skip_serializing_if = "Fp::is_zero")]
    pub tilt_jitter: Fp,
    /// How far each copy tilts with the slope of the ground under it
    /// (#1765), `0` to `1`. `0` - the default, and every scatter saved
    /// before this field existed - stands it upright; `1` turns its up to
    /// the ground's normal, so it lies on the ground as a mat or a rock
    /// does; between, it leans part way. Trees and reeds grow upright
    /// whatever the slope, moss, heather and rocks lie on it, and grass
    /// tufts sit between. The random lean of `tilt_jitter` rides on top, and
    /// a copy floating on water stays level.
    #[serde(default, skip_serializing_if = "Fp::is_zero")]
    pub ground_tilt: Fp,
    /// Reject samples on ground steeper than this, in **degrees** from
    /// horizontal. `None` (the default) imposes no slope limit, which is
    /// what every scatter did before this field existed - slope reached
    /// placement only indirectly, through whichever splat layer the
    /// terrain config's height+slope bands made dominant.
    ///
    /// Requires a heightmap and a terrain generator to evaluate; without
    /// them a scatter that sets this places nothing, matching how the
    /// biome allow-list fails closed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_slope_deg: Option<Fp>,
    /// Accept only samples whose ground sits within this band **above the
    /// room's water line**, as `[min, max]` metres (#913).
    ///
    /// This is the moisture proxy, and it is deliberately a *height* band
    /// rather than a horizontal distance to water. On any shoreline that
    /// is not a cliff the two agree closely, a height band costs nothing
    /// (the sampler already knows the ground height and the water level),
    /// and the horizontal version would need a per-room distance field
    /// that has to be built, stored and freed. Where they disagree - a
    /// cliff edge - the answer a height band gives is the one you want
    /// anyway, since nothing riparian grows on a cliff.
    ///
    /// `[0, 6]` is a riparian band: reed beds and damp-loving cover that
    /// hug the shore. A high `min` gives the opposite - dry ridge species
    /// that should stay well clear of standing water.
    ///
    /// Supersedes what `BiomeFilter::water` can express: that is a
    /// half-space test (above / below), so before this there was no way to
    /// say "within N metres of the waterline" and reeds could only be
    /// scattered across all dry land (noted as a gap when the ground-cover
    /// tier landed).
    ///
    /// Requires a heightmap **and** a water line; on a record with no
    /// water generator a scatter that sets this places nothing, matching
    /// how the other terrain filters fail closed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub above_water_band: Option<Fp2>,
    /// Accept only samples whose ground height falls in this world-Y band,
    /// as `[min, max]` metres (#913).
    ///
    /// Altitude zonation: the treeline that keeps conifers off the peaks,
    /// the alpine cushion plants that only appear above one, the valley
    /// species that stop partway up. Unlike [`Self::above_water_band`]
    /// this needs no water line - only the heightmap.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub altitude_band: Option<Fp2>,
    /// How many individuals of its plant the scatter mixes (#2156), so that
    /// a wood is not one tree over and over. Copy by copy in turn, an L-system
    /// in the scatter's generator is grown from its own seed, the seed after
    /// it, and so on: which is how one of them is looked at by itself. `0`
    /// and `1` - the default, and every scatter saved before this field
    /// existed - are one individual. Each is derived and meshed once, and a
    /// generator without an L-system has nothing to vary.
    #[serde(default, skip_serializing_if = "u32_is_zero")]
    pub individuals: u32,
}

/// The most individuals a scatter mixes ([`ScatterNaturalness::individuals`]):
/// each is a set of meshes of its own, and nobody tells a seventh from the
/// first six.
pub const MAX_SCATTER_INDIVIDUALS: u32 = 6;

fn u32_is_zero(value: &u32) -> bool {
    *value == 0
}

impl ScatterNaturalness {
    /// Which individual the scatter's copy number `copy` is, from 0.
    pub fn individual(&self, copy: u32) -> u32 {
        copy % self.individuals.max(1)
    }

    /// `true` when every knob is at its historical default, so the sampler
    /// can take the plain uniform path and the field is elided on the wire.
    pub fn is_noop(&self) -> bool {
        *self == Self::default()
    }

    /// Clamp every knob into its supported range. `clumping` stops short of
    /// `1.0` because a full collapse stacks every instance on a handful of
    /// points; the rest are generous bounds that only exist to keep a
    /// hostile record from producing NaN or absurd transforms.
    pub fn sanitize(&mut self) {
        self.clumping = self.clumping.clamped(0.0, 0.95);
        self.edge_falloff = self.edge_falloff.clamped(0.0, 8.0);
        self.scale_jitter = self.scale_jitter.clamped(0.0, 1.5);
        self.tilt_jitter = self.tilt_jitter.clamped(0.0, std::f32::consts::FRAC_PI_3);
        self.ground_tilt = self.ground_tilt.clamped(0.0, 1.0);
        self.individuals = self.individuals.min(MAX_SCATTER_INDIVIDUALS);
        if let Some(deg) = &mut self.max_slope_deg {
            *deg = deg.clamped(0.0, 90.0);
        }
        // Bands are ordered and finite. An inverted band would accept
        // nothing, which is a silent "this scatter vanished" rather than an
        // error, so normalise instead of rejecting.
        sanitize_band(&mut self.above_water_band, -1_000.0, 10_000.0);
        sanitize_band(&mut self.altitude_band, -10_000.0, 10_000.0);
    }
}

/// Trim `s` to at most `max_bytes`, walking back to the previous UTF-8
/// boundary so `String::truncate`'s boundary-panic can't be triggered by a
/// multi-byte character straddling the cap.
pub(crate) fn truncate_on_char_boundary(s: &mut String, max_bytes: usize) {
    if s.len() <= max_bytes {
        return;
    }
    let mut end = max_bytes;
    while end > 0 && !s.is_char_boundary(end) {
        end -= 1;
    }
    s.truncate(end);
}

/// Serde helper for `HashMap<u8, V>` - JSON object keys must be strings.
///
/// Emits entries in ascending key order. See [`map_u16_as_string`] for why
/// that ordering is load-bearing rather than cosmetic.
pub mod map_u8_as_string {
    use serde::{Deserialize, Deserializer, Serializer};
    use std::collections::HashMap;

    pub fn serialize<S, V>(map: &HashMap<u8, V>, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
        V: serde::Serialize,
    {
        use serde::ser::SerializeMap;
        let mut keys: Vec<&u8> = map.keys().collect();
        keys.sort_unstable();
        let mut map_ser = serializer.serialize_map(Some(map.len()))?;
        for k in keys {
            map_ser.serialize_entry(&k.to_string(), &map[k])?;
        }
        map_ser.end()
    }

    pub fn deserialize<'de, D, V>(deserializer: D) -> Result<HashMap<u8, V>, D::Error>
    where
        D: Deserializer<'de>,
        V: serde::Deserialize<'de>,
    {
        let string_map = HashMap::<String, V>::deserialize(deserializer)?;
        let mut map = HashMap::new();
        for (k, v) in string_map {
            if let Ok(key) = k.parse::<u8>() {
                map.insert(key, v);
            }
        }
        Ok(map)
    }
}

/// Serde helper for `HashMap<u16, V>` - JSON object keys must be strings.
///
/// Emits entries in ascending key order (#1118). A `HashMap` iterates in an
/// order that `RandomState` re-seeds per map and per process, so an
/// unsorted writer would give the same content different bytes on every
/// decode - and the child-generator rkey is a hash *of those bytes*. Sorting
/// here is what makes [`child_rkey`](crate::pds::room::child_rkey) an
/// address of the content rather than of this process's hash seed.
pub mod map_u16_as_string {
    use serde::{Deserialize, Deserializer, Serializer};
    use std::collections::HashMap;

    pub fn serialize<S, V>(map: &HashMap<u16, V>, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
        V: serde::Serialize,
    {
        use serde::ser::SerializeMap;
        let mut keys: Vec<&u16> = map.keys().collect();
        keys.sort_unstable();
        let mut map_ser = serializer.serialize_map(Some(map.len()))?;
        for k in keys {
            map_ser.serialize_entry(&k.to_string(), &map[k])?;
        }
        map_ser.end()
    }

    pub fn deserialize<'de, D, V>(deserializer: D) -> Result<HashMap<u16, V>, D::Error>
    where
        D: Deserializer<'de>,
        V: serde::Deserialize<'de>,
    {
        let string_map = HashMap::<String, V>::deserialize(deserializer)?;
        let mut map = HashMap::new();
        for (k, v) in string_map {
            if let Ok(key) = k.parse::<u16>() {
                map.insert(key, v);
            }
        }
        Ok(map)
    }
}

/// Serialize a `HashMap<String, V>` with its keys in sorted order (#1118).
///
/// Use as `#[serde(serialize_with = "sorted_string_map")]` on any map that
/// reaches the wire. Deserialization needs no partner helper - serde reads a
/// JSON object into a `HashMap` regardless of the order it arrives in - so
/// this is deliberately a bare `serialize_with` rather than a `with` module:
/// the asymmetry is the point. What must be canonical is the bytes we
/// *write*, because those bytes are what gets hashed into a record key and
/// what a peer diffs against.
pub fn sorted_string_map<S, V>(
    map: &std::collections::HashMap<String, V>,
    serializer: S,
) -> Result<S::Ok, S::Error>
where
    S: serde::Serializer,
    V: serde::Serialize,
{
    use serde::ser::SerializeMap;
    let mut keys: Vec<&String> = map.keys().collect();
    keys.sort_unstable();
    let mut map_ser = serializer.serialize_map(Some(map.len()))?;
    for k in keys {
        map_ser.serialize_entry(k, &map[k])?;
    }
    map_ser.end()
}

#[cfg(test)]
mod transform_conversion_tests {
    use super::*;

    /// #1565: a stored rotation is kept as the wire holds it, a little off
    /// unit length; the Bevy rotation made from it is unit.
    #[test]
    fn a_stored_rotation_becomes_a_unit_bevy_rotation() {
        let kept = TransformData {
            rotation: Fp4([0.5001, 0.5001, 0.5, 0.5]),
            ..Default::default()
        };
        let rotation = Transform::from(&kept).rotation;
        assert!(
            (rotation.length_squared() - 1.0).abs() < 1e-6,
            "{rotation:?} is not unit"
        );
        let none = TransformData {
            rotation: Fp4([0.0; 4]),
            ..Default::default()
        };
        assert_eq!(Transform::from(&none).rotation, Quat::IDENTITY);
    }

    /// #1565: a transform a hair off the identity - as a pose computed in
    /// memory is - is written as the identity and skipped as one, as its
    /// reload is; a whole grid step off is written.
    #[test]
    fn a_transform_a_hair_off_the_identity_is_written_as_the_identity() {
        let hair = TransformData {
            translation: Fp3([1e-5, -2e-5, 4e-5]),
            rotation: Fp4([0.0, 1.75e-7, 0.0, 1.0]),
            scale: Fp3([0.99999994; 3]),
        };
        assert!(hair.is_identity());
        assert_eq!(serde_json::to_string(&hair).expect("serialise"), "{}");
        let step = TransformData {
            translation: Fp3([1e-4, 0.0, 0.0]),
            ..Default::default()
        };
        assert!(!step.is_identity());
        assert_eq!(
            serde_json::to_string(&step).expect("serialise"),
            r#"{"translation":[1,0,0]}"#
        );
    }

    /// A rotation the wire holds, a hair off unit length, whose normalised
    /// form rounds a whole step away: `w` goes from -8734 to -8735.
    const KEPT: Fp4 = Fp4([0.2135, 0.373, -0.2287, -0.8734]);

    /// #1565: a part a drag only moved keeps the rotation its record holds,
    /// though the scene carries it normalised; a turned one takes the turn.
    #[test]
    fn a_rotation_a_drag_did_not_turn_is_kept() {
        let posed = Transform::from(&TransformData {
            rotation: KEPT,
            ..Default::default()
        })
        .rotation;
        assert_ne!(
            Fp4(posed.to_array()).wire(),
            KEPT.wire(),
            "fixture: writing the scene's rotation back would move it"
        );
        assert_eq!(rotation_after(KEPT, posed), KEPT);
        assert_eq!(rotation_after(KEPT, -posed), KEPT, "the same rotation");
        let turned = Quat::from_rotation_y(1f32.to_radians()) * posed;
        assert_eq!(rotation_after(KEPT, turned), Fp4(turned.to_array()));
    }
}

#[cfg(test)]
mod fp_wire_tests {
    //! #1119: the fixed-point decode reads wide and saturates, and the wire
    //! grid does not move while it does.
    use super::*;

    /// The regression this closes. `Fp*` read through `i32`, so one integer
    /// past `2_147_483_647` anywhere in a room, avatar or inventory record
    /// failed the whole `serde_json` decode *before* `Sanitize` - whose
    /// entire job is bounding values like this - could run. The loader then
    /// substituted the DID-seeded default and raised the recovery banner, so
    /// the owner saw a stranger's world on every login while their real
    /// record sat intact on their PDS.
    ///
    /// The sequence that produced it: another symbios client (or a hand-edit)
    /// widens one axis past `i32`; this build fetches the record; decode
    /// fails; `fetch.rs` falls back to the seeded default.
    #[test]
    fn an_out_of_range_scalar_is_data_to_clamp_not_a_lost_record() {
        // One past i32::MAX, and its negative twin.
        let big: Fp = serde_json::from_str("2147483648").expect("must decode, not fail");
        assert!(big.0.is_finite());
        let small: Fp = serde_json::from_str("-2147483649").expect("must decode, not fail");
        assert!(small.0.is_finite());
        // And the widest the AT Protocol data model can carry at all.
        let widest: Fp = serde_json::from_str(&i64::MAX.to_string()).expect("must decode");
        assert!(widest.0.is_finite(), "saturates to a finite float");
    }

    /// The array wrappers read wide too - a transform's translation is three
    /// of them, and one bad component must not cost the record either.
    #[test]
    fn the_array_wrappers_read_wide_as_well() {
        let t: Fp3 = serde_json::from_str("[2147483648, 0, -2147483649]").expect("must decode");
        assert!(t.0.iter().all(|v| v.is_finite()));
        let q: Fp4 = serde_json::from_str("[0, 0, 0, 9999999999]").expect("must decode");
        assert!(q.0.iter().all(|v| v.is_finite()));
        let p: Fp2 = serde_json::from_str("[9999999999, 0]").expect("must decode");
        assert!(p.0.iter().all(|v| v.is_finite()));
        let d: Fp64 = serde_json::from_str("9999999999").expect("must decode");
        assert!(d.0.is_finite());
    }

    /// What a record already holds must not move (#211/#212, #1705): every
    /// integer the wire can carry reads back as it always did, the value
    /// read writes back the very integer it was read from below 1024, and at
    /// any size it reads back as itself after one more write and read - so
    /// a record saved unchanged is byte-stable from its second save on and
    /// its values are stable from the first. The old `f32` product wrote
    /// 7 560 843 for the 7 560 842 it read, and so did one integer in eleven
    /// between 512 and 838.8608; an exact product at every size would have
    /// left one integer in fifty-seven between 1677.7216 and 8192 never settling,
    /// as it wrote odd integers the reader rounds to an even neighbour. The
    /// sweep and the band round 2^24, where the writer changes rule, cover
    /// both.
    #[test]
    fn values_on_the_grid_do_not_move() {
        let mut ints: Vec<i64> = vec![
            0,
            1,
            -1,
            9_999,
            -371_250,
            5_119_999,
            5_120_000,
            7_560_842,
            10_239_999,
            10_240_000,
            16_777_215,
            16_777_216,
            16_777_217,
            -999_999_999,
            i64::from(i32::MAX),
            i64::from(i32::MIN),
        ];
        ints.extend(
            (0..i64::from(i32::MAX))
                .step_by(7_919)
                .flat_map(|n| [n, -n]),
        );
        ints.extend((16_727_216..16_827_216).flat_map(|n| [n, -n]));
        for n in ints {
            let read = from_wire(n);
            assert_eq!(
                read.to_bits(),
                (n as f32 / FP_SCALE).to_bits(),
                "{n} reads as it always did"
            );
            let wrote = to_wire(read);
            if read.abs() < 1024.0 {
                assert_eq!(i64::from(wrote), n, "{n} read and written moved");
            }
            let again = from_wire(i64::from(wrote));
            assert_eq!(again.to_bits(), read.to_bits(), "{n} did not settle");
            assert_eq!(Fp(read).on_wire().0.to_bits(), read.to_bits());
        }
        // The same through the serialisers themselves.
        for n in [7_560_842_i64, 16_777_217, -999_999_999] {
            let read: Fp = serde_json::from_str(&n.to_string()).expect("reads");
            let wire = serde_json::to_string(&read).expect("writes");
            let back: Fp = serde_json::from_str(&wire).expect("reads again");
            assert_eq!(back, read, "{n} moved through serde");
        }
    }

    /// A value worked out afresh under 1677.7216 writes the integer nearest
    /// its exact product (#1705): the `f32` nearest 0.00005 lies just under
    /// half a tick, so it writes 0 where the old `f32` product rounded it up
    /// to 1. From 1677.7216 up it writes the `f32` product, as it always
    /// did: 2000 and one `f32` step is 20 000 001.22 ticks, and it writes
    /// 20 000 002 rather than the 20 000 001 the reader would round down to
    /// 2000. Past the `i32` range a value saturates rather than failing.
    #[test]
    fn a_fresh_value_writes_its_nearest_integer_under_the_cut() {
        assert_eq!(serde_json::to_string(&Fp(0.000_05)).expect("writes"), "0");
        assert_eq!(serde_json::to_string(&Fp(2.5)).expect("writes"), "25000");
        assert_eq!(
            serde_json::to_string(&Fp(-37.125)).expect("writes"),
            "-371250"
        );
        let past_the_cut = 2000.0_f32 + 1.0 / 8192.0;
        assert_eq!(to_wire(past_the_cut), 20_000_002);
        assert_eq!(to_wire(-past_the_cut), -20_000_002);
        assert_eq!(from_wire(20_000_001), 2000.0);
        assert_eq!(to_wire(f32::MAX), i32::MAX);
        assert_eq!(to_wire(f32::MIN), i32::MIN);
        assert_eq!(to_wire(f32::INFINITY), i32::MAX);
        assert_eq!(to_wire(f32::NAN), 0);
        assert!(from_wire(i64::MAX).is_finite() && from_wire(i64::MIN).is_finite());
    }

    /// The grid is shared by the array wrappers, and a wrapper that read its
    /// components in the wrong order would pass the scalar test above.
    #[test]
    fn array_wrappers_keep_component_order_and_grid() {
        // Values chosen to be exactly representable in `f32` so the
        // assertion is about component order and scale, not about the
        // rounding `f32` was always going to do (1234.5678 * 10_000 lands
        // on 12345677, and always did).
        let t = Fp3([1.5, -2.25, 1234.5]);
        let wire = serde_json::to_string(&t).expect("writes");
        assert_eq!(wire, "[15000,-22500,12345000]");
        let back: Fp3 = serde_json::from_str(&wire).expect("reads");
        assert_eq!(back.0, [1.5, -2.25, 1234.5]);
    }
}
