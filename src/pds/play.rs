//! The play kit's record pieces (#1987, Group 30): the bodies of
//! [`GeneratorKind::Zone`] and
//! [`GeneratorKind::Collectible`].
//!
//! A **zone** is a volume with a role in a course: its start, one of its
//! gates (in order), or its finish - or an **area** (#2019), which belongs
//! to no course and sets a game's rules off ([`super::rules`]). A
//! **collectible** is a small token that
//! belongs to a hunt. A course and a hunt are not records of their own: they
//! are the zones that share one `course` name, and the collectibles that
//! share one `hunt` name, in the same world. What a client does with them
//! (detection, runs, the clock, the count, the default looks) is
//! [`crate::play`]'s (#1988); this module is only the record.
//!
//! **Only a placement of its own runs.** A piece runs when its tree is
//! placed by an `Absolute` placement (`play::roster`); a scattered, gridded
//! or instanced copy is inert. A set drawn merged (an instance set) goes
//! further and drops every nested play piece from its tree, as it drops
//! portals and gateways, and resets a root piece's params to their default
//! (`world_builder::instances::strip_for_distance`).
//!
//! **Field enums are plain lower-case strings on the wire**
//! (`"role":"gate"`), as `WaterRelation` and `PropMeshType` are strings
//! (#1119), not the `$type`-tagged objects the unions with payloads use:
//! none of these carries a payload, an agent writes them by hand, and a
//! world may hold a hundred and twenty collectibles. They are open all the
//! same: each has an `Unknown` arm marked `#[serde(other, skip_serializing)]`,
//! so a value a newer client adds (a new role, a new token) decodes here as
//! `Unknown` instead of failing the whole record. Like every `Unknown`
//! (#1111) it cannot be written back: a record carrying one refuses this
//! build's save and broadcast rather than having the newer value replaced.
//! Each enum says what this build does with the piece meanwhile: never a
//! guess at the newer meaning - the piece is inert ([`ZoneParams::is_inert`],
//! [`CollectibleParams::is_inert`]), or for a look only, draws no frame.
//!
//! **A field this build does not know refuses the write too.** Elsewhere
//! in the record an unknown optional field is dropped when an older client
//! saves (the reason these are kinds and not fields): here each piece keeps
//! the names of the fields it did not know in [`UnknownFields`], and a
//! piece holding any cannot be serialised, so a newer client's `laps` on a
//! zone, or a field a newer client added to every generator and set on
//! this piece, stops this build's save and broadcast instead of vanishing.
//! A misspelt field (`"corse"`) is caught the same way. So a field added
//! here later, like every field, must stay off the wire while it holds its
//! default (#695): an older build then refuses only the records that use
//! it.
//!
//! Defaults stay off the wire (#695): a zone writes its `size` and only the
//! fields that differ from [`ZoneParams::default`], a collectible only the
//! fields that differ from [`CollectibleParams::default`]. The sanitiser
//! ([`crate::pds::sanitize`], `play.rs`) holds every field to its bounds and
//! onto the wire's grid, so a sanitised piece is its own read-back.

use std::fmt;

use super::generator::{Generator, GeneratorKind};
use super::types::Fp3;
use serde::de::{IgnoredAny, MapAccess, Visitor};
use serde::ser::SerializeMap;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// What a set of [`UnknownFields`] belongs to: the words its refusal names
/// the piece by.
pub trait FieldsOf {
    /// The piece, as the refusal names it: "the {NOUN} field `x` cannot be
    /// serialized".
    const NOUN: &'static str;
}

/// A course zone or a collectible: the owner of the [`UnknownFields`] in
/// [`ZoneParams`] and [`CollectibleParams`], the default.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PlayPiece;

impl FieldsOf for PlayPiece {
    const NOUN: &'static str = "course zone or collectible";
}

/// The fields a play piece carried that this build does not know, by name
/// (sorted, each once). Their values are not kept: a piece holding any
/// cannot be written back at all (the refusal of #1111), so nothing would
/// ever read them.
///
/// Flattened into [`ZoneParams`] and [`CollectibleParams`], it reads every
/// member of the piece's object that neither the piece nor its
/// [`Generator`] knows. Empty, it writes
/// nothing; otherwise serialising fails with a sentence that names the
/// fields and says "cannot be serialized", which the save path
/// ([`unserializable_reason`](super::record_size::unserializable_reason))
/// turns into its newer-version refusal. `W` names the piece in that
/// sentence: a game's rules (#2019) keep theirs as
/// `UnknownFields<`[`RulesPiece`](super::rules::RulesPiece)`>`, at each of
/// their levels.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct UnknownFields<W = PlayPiece>(Vec<String>, std::marker::PhantomData<W>);

impl<W> UnknownFields<W> {
    /// The most field names the refusal lists; the rest are counted.
    const NAMED: usize = 8;

    /// Whether the piece carried no field this build does not know.
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// The unknown fields' names, sorted.
    pub fn names(&self) -> &[String] {
        &self.0
    }
}

impl<W: FieldsOf> Serialize for UnknownFields<W> {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        if self.0.is_empty() {
            return s.serialize_map(Some(0))?.end();
        }
        let mut list = self.0[..self.0.len().min(Self::NAMED)]
            .iter()
            .map(|name| format!("`{name}`"))
            .collect::<Vec<_>>()
            .join(", ");
        if self.0.len() > Self::NAMED {
            list.push_str(&format!(" and {} more", self.0.len() - Self::NAMED));
        }
        let fields = if self.0.len() == 1 { "field" } else { "fields" };
        Err(serde::ser::Error::custom(format!(
            "the {} {fields} {list} cannot be serialized: this build does not know them \
             (misspelt, or written by a newer version of Overlands), and writing the piece back \
             would drop them",
            W::NOUN
        )))
    }
}

impl<'de, W> Deserialize<'de> for UnknownFields<W> {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        struct Names<W>(std::marker::PhantomData<W>);
        impl<'de, W> Visitor<'de> for Names<W> {
            type Value = UnknownFields<W>;

            fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
                f.write_str("the members of a play piece")
            }

            fn visit_map<A: MapAccess<'de>>(
                self,
                mut map: A,
            ) -> Result<UnknownFields<W>, A::Error> {
                let mut names = Vec::new();
                while let Some((name, IgnoredAny)) = map.next_entry::<String, IgnoredAny>()? {
                    names.push(name);
                }
                names.sort_unstable();
                names.dedup();
                Ok(UnknownFields(names, std::marker::PhantomData))
            }
        }
        d.deserialize_map(Names(std::marker::PhantomData))
    }
}

/// The volume a [`ZoneParams`] encloses, in the node's own frame (it is
/// placed and turned like any generator).
///
/// An `Unknown` shape (one a newer client added) has no volume this build
/// can test, so the zone is inert: it starts, counts and ends nothing. Its
/// children still draw.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
#[serde(rename_all = "snake_case")]
pub enum ZoneShape {
    /// A box `size` metres across (X wide, Y tall, Z deep), standing on the
    /// node's origin: from it up to its height, centred across X and Z, so
    /// a zone placed on the ground stands on it.
    #[default]
    Box,
    /// An upright cylinder (along the node's Y), standing on the node's
    /// origin as a box does: `size[0]` is its diameter and `size[1]` its
    /// height. `size[2]` is held equal to `size[0]` by
    /// the sanitiser, so a cylinder has one spelling on the wire.
    Cylinder,
    #[serde(other, skip_serializing)]
    Unknown,
}

impl ZoneShape {
    /// Wire elision predicate: the default shape stays off the wire.
    pub fn is_default(&self) -> bool {
        *self == Self::default()
    }
}

/// What a [`ZoneParams`] does in its course.
///
/// An `Unknown` role (one a newer client added, say a lap marker) is
/// ignored by this build: the zone is inert, and the course runs on the
/// pieces this build knows.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
#[serde(rename_all = "snake_case")]
pub enum ZoneRole {
    /// Entering it starts a run of the course.
    Start,
    /// One of the course's gates, passed in [`ZoneParams::order`]. The
    /// default: a course has one start and one finish but up to
    /// [`MAX_GATE_ORDER`](crate::pds::sanitize::limits::MAX_GATE_ORDER)
    /// gates, so the common role is the one left off the wire.
    #[default]
    Gate,
    /// Entering it after the last gate ends the run with a time.
    Finish,
    /// An area (#2019): a zone that belongs to no course and only sets a
    /// game's rules off ([`RulesParams`](super::rules::RulesParams)) - a
    /// plate, a shrine, a lava pool, a tour marker - named by its piece's
    /// name in the World Editor's list. It needs no course name and never
    /// joins a course. Its `course`, `order` and `vehicles` are ignored and
    /// kept, so a build that gives one a meaning reads it back (the check
    /// warns where one is set). A build from before it reads `"area"` as
    /// [`ZoneRole::Unknown`] and refuses to save the world (#1111).
    Area,
    #[serde(other, skip_serializing)]
    Unknown,
}

impl ZoneRole {
    /// Wire elision predicate: the default role stays off the wire.
    pub fn is_default(&self) -> bool {
        *self == Self::default()
    }
}

/// Which bodies may run a course. One choice, not a set: a course is made
/// for a kind of travel.
///
/// The five locomotions map onto these as: `Humanoid` (people, beasts,
/// winged bodies) is `Foot`; `Car` (the car and the skiff) is `Car`;
/// `HoverBoat` is `Boat`; `Helicopter` and `Airplane` (and the airship,
/// a helicopter) are `Air`.
///
/// An `Unknown` choice (a body class a newer client added) is not widened
/// to `Any`, which would let a body the author left out run the course:
/// the zone is inert, so a course whose start carries one cannot be
/// started by this build.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
#[serde(rename_all = "snake_case")]
pub enum ZoneVehicles {
    /// Every body. The default.
    #[default]
    Any,
    /// On foot (the humanoid locomotion), without wings: a body whose
    /// record flies counts as air (#1993).
    Foot,
    /// Wheels: the car and the skiff.
    Car,
    /// The hover boat.
    Boat,
    /// Flight: the helicopter, the airship, the aeroplane, and a winged
    /// body on foot, which can take to the air at will (#1993).
    Air,
    #[serde(other, skip_serializing)]
    Unknown,
}

impl ZoneVehicles {
    /// Wire elision predicate: the default (any body) stays off the wire.
    pub fn is_default(&self) -> bool {
        *self == Self::default()
    }
}

/// How a [`ZoneParams`] looks beyond its own children.
///
/// An `Unknown` look (a style a newer client added) draws nothing of its
/// own, as [`ZoneLook::None`] does; the zone itself still works, since how
/// it looks does not change what it does. A build from before
/// [`ZoneLook::Ring`] (#1991) reads `"ring"` so.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
#[serde(rename_all = "snake_case")]
pub enum ZoneLook {
    /// A default frame drawn to the zone's size, standing on posts: an
    /// arch with a green beam for a start, an amber arch for a gate, an
    /// arch with a chequered beam for a finish; a cylinder's is a hoop at
    /// its top on posts. The default.
    #[default]
    Frame,
    /// Nothing but the node's own children (the zone is invisible if it
    /// has none).
    None,
    /// A hoop inside the volume, for flying or driving through (#1991): a
    /// box's stands upright across its width and height, through the
    /// middle of its depth, as wide as the smaller of the two; a
    /// cylinder's lies level round its rim at half its height. Green for
    /// a start, amber for a gate, light and dark segments for a finish.
    Ring,
    #[serde(other, skip_serializing)]
    Unknown,
}

impl ZoneLook {
    /// Wire elision predicate: the default look stays off the wire.
    pub fn is_default(&self) -> bool {
        *self == Self::default()
    }

    /// Whether this build draws a look of its own for the zone: a frame or
    /// a ring, not `None` or a look it does not know.
    pub fn draws_look(&self) -> bool {
        matches!(self, Self::Frame | Self::Ring)
    }
}

/// The built-in token a [`CollectibleParams`] shows.
///
/// An `Unknown` token (one a newer client added) is inert in this build:
/// no token is drawn for it and it is left out of its hunt's count. Its
/// children still draw.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
#[serde(rename_all = "snake_case")]
pub enum CollectibleToken {
    /// A spinning coin. The default.
    #[default]
    Coin,
    /// A glowing seed.
    Seed,
    /// A gem.
    Gem,
    #[serde(other, skip_serializing)]
    Unknown,
}

impl CollectibleToken {
    /// Wire elision predicate: the default token stays off the wire.
    pub fn is_default(&self) -> bool {
        *self == Self::default()
    }
}

/// The zone's default extent (m): a gate a car passes without scraping
/// (6 m wide, 4 m tall) and 2 m deep, so a fast body cannot cross it
/// between two physics steps.
pub const DEFAULT_ZONE_SIZE: [f32; 3] = [6.0, 4.0, 2.0];

/// The default tint of a collectible: white, so the token shows its own
/// colours untouched.
pub const DEFAULT_COLLECTIBLE_TINT: [f32; 3] = [1.0, 1.0, 1.0];

fn default_zone_size() -> Fp3 {
    Fp3(DEFAULT_ZONE_SIZE)
}

fn default_gate_order() -> u32 {
    1
}

fn is_first_gate(order: &u32) -> bool {
    *order == 1
}

/// A gate order read wide, then saturating (the rule of #1119): an order a
/// `u32` cannot hold (negative, or past four billion) arrives as 0 or
/// `u32::MAX` for the sanitiser to clamp into 1 to
/// [`MAX_GATE_ORDER`](crate::pds::sanitize::limits::MAX_GATE_ORDER), never
/// a parse failure that throws the whole world away.
fn order_wide<'de, D: Deserializer<'de>>(d: D) -> Result<u32, D::Error> {
    let wide = i64::deserialize(d)?;
    Ok(u32::try_from(wide.max(0)).unwrap_or(u32::MAX))
}

fn default_collectible_tint() -> Fp3 {
    Fp3(DEFAULT_COLLECTIBLE_TINT)
}

/// Compared on the wire's grid, as the writer would write it (#1565): a
/// tint a hair off white writes the same integers as white, so it is left
/// off as white is, and reads back as white.
fn is_default_tint(tint: &Fp3) -> bool {
    tint.wire() == default_collectible_tint().wire()
}

/// The body of a [`GeneratorKind::Zone`]:
/// a volume with a role in one course. Every member reads leniently (a
/// missing one takes its default), so hand-written JSON never fails the
/// whole record for a field left out; a member this build does not know is
/// kept by name in [`ZoneParams::unknown`] and stops the write-back.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct ZoneParams {
    /// Box or upright cylinder. Default box, left off the wire.
    #[serde(default, skip_serializing_if = "ZoneShape::is_default")]
    pub shape: ZoneShape,
    /// Extent in metres on the 1/10 000 grid: a box's width, height and
    /// depth, or a cylinder's diameter, height and diameter again (see
    /// [`ZoneShape::Cylinder`]). Always written, as a gateway's is.
    #[serde(default = "default_zone_size")]
    pub size: Fp3,
    /// Start, gate or finish. Default gate, left off the wire.
    #[serde(default, skip_serializing_if = "ZoneRole::is_default")]
    pub role: ZoneRole,
    /// The gate's place in its course, 1 to
    /// [`MAX_GATE_ORDER`](crate::pds::sanitize::limits::MAX_GATE_ORDER).
    /// Held in that range whatever the role, so a zone turned from a gate
    /// into a start and back keeps its place; a start or a finish ignores
    /// it. Default 1, left off the wire. Read wide, so an order out of a
    /// `u32`'s range is the sanitiser's to clamp, not a failed record.
    #[serde(
        default = "default_gate_order",
        deserialize_with = "order_wide",
        skip_serializing_if = "is_first_gate"
    )]
    pub order: u32,
    /// The course this zone belongs to: a short name its start, gates and
    /// finish share, at most
    /// [`MAX_PLAY_NAME_CHARS`](crate::pds::sanitize::limits::MAX_PLAY_NAME_CHARS)
    /// characters. Empty (the default, left off the wire) means no course:
    /// the zone is inert - unless it is an [`ZoneRole::Area`], which
    /// belongs to no course and ignores this.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub course: String,
    /// Which bodies may run the course. Default any, left off the wire.
    #[serde(default, skip_serializing_if = "ZoneVehicles::is_default")]
    pub vehicles: ZoneVehicles,
    /// The default frame, a ring, or nothing. Default frame, left off the
    /// wire.
    #[serde(default, skip_serializing_if = "ZoneLook::is_default")]
    pub look: ZoneLook,
    /// Fields this build does not know: empty unless a newer client (or a
    /// typo) wrote one, and then the piece refuses to be written back.
    #[serde(flatten)]
    pub unknown: UnknownFields,
}

impl Default for ZoneParams {
    fn default() -> Self {
        Self {
            shape: ZoneShape::default(),
            size: default_zone_size(),
            role: ZoneRole::default(),
            order: default_gate_order(),
            course: String::new(),
            vehicles: ZoneVehicles::default(),
            look: ZoneLook::default(),
            unknown: UnknownFields::default(),
        }
    }
}

impl ZoneParams {
    /// Whether this build ignores the zone: it is not an area and belongs
    /// to no course, or a newer client gave it a shape, role or body class
    /// this build cannot read, or a field it does not know (which may
    /// change what the zone does: never a guess at the newer meaning). An
    /// inert zone starts, counts and ends nothing (its children still
    /// draw). An unknown look alone leaves the zone working.
    pub fn is_inert(&self) -> bool {
        (self.course.is_empty() && !self.is_area())
            || self.shape == ZoneShape::Unknown
            || self.role == ZoneRole::Unknown
            || self.vehicles == ZoneVehicles::Unknown
            || !self.unknown.is_empty()
    }

    /// Whether the zone is an area ([`ZoneRole::Area`]), which belongs to
    /// no course.
    pub fn is_area(&self) -> bool {
        self.role == ZoneRole::Area
    }

    /// Whether the zone takes its place in its course: it is not inert and
    /// not an area. What the roster, the run and the course check count.
    pub fn joins_a_course(&self) -> bool {
        !self.is_inert() && !self.is_area()
    }
}

/// The body of a
/// [`GeneratorKind::Collectible`]:
/// a token that belongs to one hunt, floating a metre above the node's
/// origin (so a piece placed on the ground floats at a walker's chest).
/// Every member reads leniently, as a zone's do.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct CollectibleParams {
    /// The hunt this piece belongs to: a short name its pieces share, at
    /// most
    /// [`MAX_PLAY_NAME_CHARS`](crate::pds::sanitize::limits::MAX_PLAY_NAME_CHARS)
    /// characters. Empty (the default, left off the wire) means no hunt:
    /// the piece is inert.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub hunt: String,
    /// Coin, seed or gem. Default coin, left off the wire.
    #[serde(default, skip_serializing_if = "CollectibleToken::is_default")]
    pub token: CollectibleToken,
    /// The token's tint, sRGB, each channel 0 to 1, as a material's or a
    /// light's colour is written. Default white (the token's own colours),
    /// left off the wire.
    #[serde(
        default = "default_collectible_tint",
        skip_serializing_if = "is_default_tint"
    )]
    pub tint: Fp3,
    /// Fields this build does not know, as a zone's
    /// [`unknown`](ZoneParams::unknown) are.
    #[serde(flatten)]
    pub unknown: UnknownFields,
}

impl Default for CollectibleParams {
    fn default() -> Self {
        Self {
            hunt: String::new(),
            token: CollectibleToken::default(),
            tint: default_collectible_tint(),
            unknown: UnknownFields::default(),
        }
    }
}

impl CollectibleParams {
    /// Whether this build ignores the piece: it belongs to no hunt, or a
    /// newer client gave it a token this build cannot draw or a field it
    /// does not know. An inert piece is neither drawn as a token nor
    /// counted (its children still draw).
    pub fn is_inert(&self) -> bool {
        self.hunt.is_empty() || self.token == CollectibleToken::Unknown || !self.unknown.is_empty()
    }
}

/// Whether `node`'s tree holds a zone of the role Area (#2019): what a
/// rule's area name must name. Such a tree is keyed an item of its own by
/// each drop and `place` (#2021,
/// `crate::catalogue::items::play::keeps_its_own_item`), so a rule names
/// each plate apart.
pub fn holds_area(node: &Generator) -> bool {
    matches!(&node.kind, GeneratorKind::Zone(zone) if zone.is_area())
        || node.children.iter().any(holds_area)
}

/// Whether `generator`'s tree holds a course gate: a zone of the role Gate
/// at its root or anywhere under it (#1991). Such a tree is never shared
/// between placements by a drop or by the agent's `place`, because a gate's
/// order is its generator's (see `play::check::renumber_gates`).
pub fn holds_a_course_gate(generator: &Generator) -> bool {
    matches!(&generator.kind, GeneratorKind::Zone(zone) if zone.role == ZoneRole::Gate)
        || generator.children.iter().any(holds_a_course_gate)
}
