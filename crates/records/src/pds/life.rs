//! Who lives in a world, and what one may sit on (#2160): the bodies of
//! [`GeneratorKind::Inhabitants`](super::GeneratorKind::Inhabitants) and
//! [`GeneratorKind::Seat`](super::GeneratorKind::Seat).
//!
//! **Inhabitants** are a herd of one kind of animal, or some people, who have
//! their home where the piece stands and go about their day around it. The
//! record says who, how many and how far they roam, and no more: where each of
//! them is and what it does follows from the piece, the ground and the clock, so
//! that every visitor sees the same day with nothing sent (`life` in the game).
//!
//! A **seat** is a place to sit or lie down: the middle of a bench's board, a
//! bed. It draws nothing. A catalogue bench has one in its tree; an owner puts one
//! on whatever they have built. Inhabitants who are people use it as visitors do.
//!
//! Both are kinds and not fields of other pieces for the reason the play kit's are
//! ([`super::play`]): a build before them reads the piece as `Unknown` and refuses
//! to write the record back (#1111), where it would drop a field it does not know
//! and with it the owner's herd. And both keep the names of fields a newer build
//! added in [`UnknownFields`], to the same end.

use serde::{Deserialize, Serialize};

use super::play::{FieldsOf, UnknownFields};
use super::types::Fp;
use super::types::u64_as_string;

/// What [`InhabitantsParams::who`] says for people: everything else is the name of
/// one of the avatar engine's animals.
pub const PEOPLE: &str = "people";

/// Inhabitants or a seat: the owner of their [`UnknownFields`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LifePiece;

impl FieldsOf for LifePiece {
    const NOUN: &'static str = "inhabitants or seat";
}

/// How they take somebody who comes near.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
#[serde(rename_all = "snake_case")]
pub enum Temper {
    /// As their kind does: a deer runs, a cow looks up, a dog comes. The default,
    /// and what this build takes a temper for that it does not know.
    #[default]
    Own,
    /// They let anybody come, and go on with what they do.
    Tame,
    /// They look up, and step aside for whoever comes close.
    Wary,
    /// They run while one is still far off.
    Shy,
    #[serde(other, skip_serializing)]
    Unknown,
}

impl Temper {
    /// Wire elision predicate: the default stays off the wire.
    pub fn is_default(&self) -> bool {
        *self == Self::default()
    }
}

/// The body of a [`GeneratorKind::Inhabitants`](super::GeneratorKind::Inhabitants).
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct InhabitantsParams {
    /// The name of one of the engine's animals, "sheep", or [`PEOPLE`]. A name
    /// this build does not know is nobody, and kept.
    pub who: String,
    /// How many, 1 to [`MAX_INHABITANTS`](super::limits::MAX_INHABITANTS).
    #[serde(default = "one", skip_serializing_if = "is_one")]
    pub count: u32,
    /// How far from home they go, in metres.
    #[serde(default = "default_roam", skip_serializing_if = "is_default_roam")]
    pub roam: Fp,
    #[serde(default, skip_serializing_if = "Temper::is_default")]
    pub temper: Temper,
    /// What their looks are rolled from, and their day.
    #[serde(default, with = "u64_as_string", skip_serializing_if = "is_nought")]
    pub seed: u64,
    /// The style people are dressed in, a theme's name as the World Editor's list
    /// has it. Empty: each as they please.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub dress: String,
    #[serde(flatten)]
    pub unknown: UnknownFields<LifePiece>,
}

/// How far from home they go unless the record says otherwise (m).
pub const DEFAULT_ROAM: f32 = 18.0;

fn one() -> u32 {
    1
}

fn is_one(count: &u32) -> bool {
    *count == 1
}

fn is_nought(seed: &u64) -> bool {
    *seed == 0
}

fn default_roam() -> Fp {
    Fp(DEFAULT_ROAM)
}

fn is_default_roam(roam: &Fp) -> bool {
    roam.0 == DEFAULT_ROAM
}

impl Default for InhabitantsParams {
    /// A small flock of sheep: what the World Editor puts down.
    fn default() -> Self {
        Self::of("sheep", 4, 1)
    }
}

impl InhabitantsParams {
    /// `count` of `who`, looking as `seed` has them.
    pub fn of(who: &str, count: u32, seed: u64) -> Self {
        Self {
            who: who.to_owned(),
            count,
            roam: default_roam(),
            temper: Temper::Own,
            seed,
            dress: String::new(),
            unknown: UnknownFields::default(),
        }
    }

    /// Whether they are people.
    pub fn is_people(&self) -> bool {
        self.who == PEOPLE
    }

    /// Whether this build leaves the piece alone: a newer one gave it a field this
    /// one does not know.
    pub fn is_inert(&self) -> bool {
        !self.unknown.is_empty()
    }
}

/// How one uses a [`SeatParams`].
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
#[serde(rename_all = "snake_case")]
pub enum SeatPose {
    /// Sits on it, facing the way the piece does. The default.
    #[default]
    Sit,
    /// Lies on it, the head away from where the piece faces.
    Lie,
    #[serde(other, skip_serializing)]
    Unknown,
}

impl SeatPose {
    /// Wire elision predicate: the default stays off the wire.
    pub fn is_default(&self) -> bool {
        *self == Self::default()
    }
}

/// The body of a [`GeneratorKind::Seat`](super::GeneratorKind::Seat): places side by
/// side along the piece's X, at the height one sits at, the middle of them at its
/// origin. One looks along its -Z, as a catalogue piece's front does.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct SeatParams {
    /// How many sit there, 1 to [`MAX_SEAT_PLACES`](super::limits::MAX_SEAT_PLACES).
    #[serde(default = "one", skip_serializing_if = "is_one")]
    pub places: u32,
    #[serde(default, skip_serializing_if = "SeatPose::is_default")]
    pub pose: SeatPose,
    #[serde(flatten)]
    pub unknown: UnknownFields<LifePiece>,
}

impl Default for SeatParams {
    fn default() -> Self {
        Self::sit(1)
    }
}

/// How far apart two who sit side by side are (m).
pub const SEAT_WIDTH: f32 = 0.6;

impl SeatParams {
    /// A seat for `places` side by side.
    pub fn sit(places: u32) -> Self {
        Self {
            places,
            pose: SeatPose::Sit,
            unknown: UnknownFields::default(),
        }
    }

    /// A bed for one.
    pub fn lie() -> Self {
        Self {
            pose: SeatPose::Lie,
            ..Self::sit(1)
        }
    }

    /// Whether this build leaves the piece alone, as [`InhabitantsParams::is_inert`].
    pub fn is_inert(&self) -> bool {
        self.pose == SeatPose::Unknown || !self.unknown.is_empty()
    }

    /// How far along the piece's X each place lies (m).
    pub fn along(&self) -> impl Iterator<Item = f32> + use<> {
        let middle = (self.places.max(1) - 1) as f32 * 0.5;
        (0..self.places.max(1)).map(move |place| (place as f32 - middle) * SEAT_WIDTH)
    }
}
