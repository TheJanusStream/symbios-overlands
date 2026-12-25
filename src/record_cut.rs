//! A record cut into named lines, and put together again (#2082).
//!
//! A draft of a large world is megabytes, and turning that into text in one
//! go is a frame somebody feels - in a browser there is no second thread to
//! do it on. So a record is cut a piece at a time ([`Cutter::step`]): each
//! generator, each placed thing, each setting is one line of the draft, and
//! whoever drives the cutter stops when the frame's share is spent.
//!
//! The pieces answer the second question too: how many things are changed.
//! Two cuts are compared piece by piece ([`Pieces::changes_since`]), so the
//! Save button counts what a person did - three things placed, one painted -
//! and undoing it all brings the count back to nothing.

use std::collections::{BTreeMap, HashMap};
use std::hash::{Hash, Hasher};

use serde_json::{Map, Value};

use crate::diagnostics::event::RecordKind;
use crate::pds::avatar::ResolvedRig;
use crate::pds::avatar::body::ResolvedAttachment;
use crate::pds::generator::Generator;
use crate::pds::inventory::world::WorldItem;
use crate::pds::{AvatarRecord, InventoryRecord, Placement, RoomRecord};

/// One of the three records, by value.
#[derive(Clone, Debug)]
pub(crate) enum Copy {
    Room(Box<RoomRecord>),
    Avatar(Box<AvatarRecord>),
    Inventory(Box<InventoryRecord>),
}

impl Copy {
    #[cfg(test)]
    pub fn kind(&self) -> RecordKind {
        match self {
            Self::Room(_) => RecordKind::Room,
            Self::Avatar(_) => RecordKind::Avatar,
            Self::Inventory(_) => RecordKind::Inventory,
        }
    }
}

/// What a piece is, for the count and for putting the record together.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) enum Group {
    /// A top-level setting of the record.
    Field,
    /// A thing of the world, by name.
    Generator,
    /// One placed thing. They have no names: the line's order is theirs.
    Placed,
    /// The body an avatar wears, which its record only refers to.
    Body,
    /// One worn thing, likewise.
    Worn,
    /// One item of the inventory.
    Item,
}

impl Group {
    const ALL: [(Self, char); 6] = [
        (Self::Field, 'f'),
        (Self::Generator, 'g'),
        (Self::Placed, 'p'),
        (Self::Body, 'b'),
        (Self::Worn, 'w'),
        (Self::Item, 'i'),
    ];

    fn letter(self) -> char {
        Self::ALL
            .iter()
            .find(|(group, _)| *group == self)
            .map_or('?', |(_, letter)| *letter)
    }

    fn of(letter: &str) -> Option<Self> {
        Self::ALL
            .iter()
            .find(|(_, known)| letter.chars().eq([*known]))
            .map(|(group, _)| *group)
    }
}

/// The fingerprints of a record's pieces: enough to say whether two copies
/// are the same and how far apart they are, at sixteen bytes a piece.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Pieces {
    named: BTreeMap<(Group, String), u64>,
    /// Placed things by content, with how often each stands there.
    placed: HashMap<u64, usize>,
}

impl Pieces {
    fn note(&mut self, group: Group, name: &str, print: u64) {
        if group == Group::Placed {
            *self.placed.entry(print).or_default() += 1;
        } else {
            self.named.insert((group, name.to_owned()), print);
        }
    }

    /// How many things a person changed to get from `base` to this.
    ///
    /// A thing brought in from the catalogue is a generator and a place it
    /// stands, and a thing moved is one place gone and one come: both count
    /// once, because a person did one thing.
    pub fn changes_since(&self, base: &Self) -> usize {
        let (mut brought, mut dropped, mut altered) = (0usize, 0usize, 0usize);
        for (key, print) in &self.named {
            match base.named.get(key) {
                None if key.0 == Group::Generator => brought += 1,
                Some(was) if was == print => {}
                _ => altered += 1,
            }
        }
        for key in base.named.keys() {
            if !self.named.contains_key(key) {
                match key.0 {
                    Group::Generator => dropped += 1,
                    _ => altered += 1,
                }
            }
        }
        let beyond = |a: &HashMap<u64, usize>, b: &HashMap<u64, usize>| -> usize {
            a.iter()
                .map(|(print, n)| n.saturating_sub(b.get(print).copied().unwrap_or(0)))
                .sum()
        };
        let come = beyond(&self.placed, &base.placed);
        let gone = beyond(&base.placed, &self.placed);
        let moved = come.min(gone);
        altered + moved + (come - moved).max(brought) + (gone - moved).max(dropped)
    }

    /// The inventory items `theirs` holds otherwise than `base` and `self`
    /// both do: what keeping this copy would replace.
    pub fn contested_items(&self, base: &Self, theirs: &Self) -> Vec<String> {
        theirs
            .named
            .iter()
            .filter(|((group, _), _)| *group == Group::Item)
            .filter(|(key, print)| {
                base.named.get(*key) != Some(print)
                    && self.named.get(*key) != Some(print)
                    && self.named.get(*key) != base.named.get(*key)
            })
            .map(|((_, name), _)| name.clone())
            .collect()
    }

    /// What to make of `theirs` where the copy this one was made on is not
    /// known: the items both have and that differ, to be named as lost, and
    /// the ones only the other has, to be taken over. Nothing of either is
    /// dropped unsaid.
    pub fn without_a_base(&self, theirs: &Self) -> (Vec<String>, Vec<String>) {
        let (mut lost, mut adopt) = (Vec::new(), Vec::new());
        for (key, print) in &theirs.named {
            if key.0 != Group::Item {
                continue;
            }
            match self.named.get(key) {
                None => adopt.push(key.1.clone()),
                Some(mine) if mine != print => lost.push(key.1.clone()),
                Some(_) => {}
            }
        }
        (lost, adopt)
    }

    /// The inventory items that only the other copy changed: the ones to
    /// take over from it, whatever becomes of the rest.
    pub fn changed_only_there(&self, base: &Self, theirs: &Self) -> Vec<String> {
        let mut names: Vec<&(Group, String)> =
            theirs.named.keys().chain(base.named.keys()).collect();
        names.sort();
        names.dedup();
        names
            .into_iter()
            .filter(|key| key.0 == Group::Item)
            .filter(|key| {
                self.named.get(*key) == base.named.get(*key)
                    && theirs.named.get(*key) != base.named.get(*key)
            })
            .map(|(_, name)| name.clone())
            .collect()
    }
}

/// A piece still to be written out.
enum Piece {
    Field(String, Value),
    Generator(String, Box<Generator>),
    Placed(Vec<Placement>),
    Body(Box<crate::pds::EngineAvatarRecord>),
    Worn(Box<ResolvedAttachment>),
    Item(String, Box<Item>),
}

/// An inventory item with everything kept beside it.
struct Item {
    generator: Option<Generator>,
    wear: Option<crate::pds::inventory::WearMeta>,
    avatar: Option<crate::pds::inventory::avatar::AvatarItem>,
    world: Option<WorldItem>,
}

/// Placed things written out in one step. One is a hundred bytes or so, but
/// a set of ten thousand blades of grass is one placement and a step alone.
const PLACED_A_STEP: usize = 16;

/// Cuts one record, a step at a time.
pub(crate) struct Cutter {
    /// The pieces in reverse, so the next is popped off the end.
    left: Vec<Piece>,
    lines: Vec<String>,
    pieces: Pieces,
    /// Every line so far, for [`Cut::print`].
    all: std::collections::hash_map::DefaultHasher,
}

/// A finished cut.
pub(crate) struct Cut {
    pub lines: Vec<String>,
    pub pieces: Pieces,
    /// The fingerprint of the whole.
    pub print: u64,
}

impl Cutter {
    /// Take `copy` apart. Cheap: the pieces are moved, not written yet.
    /// `Err` when even the settings cannot be written by this build.
    pub fn new(copy: Copy) -> Result<Self, String> {
        let mut left = Vec::new();
        match copy {
            Copy::Room(mut room) => {
                let mut generators: Vec<_> =
                    std::mem::take(&mut room.generators).into_iter().collect();
                generators.sort_by(|a, b| a.0.cmp(&b.0));
                let mut placements = std::mem::take(&mut room.placements).into_iter().peekable();
                left.extend(fields(&*room, &["generators", "placements"])?);
                left.extend(
                    generators
                        .into_iter()
                        .map(|(name, generator)| Piece::Generator(name, Box::new(generator))),
                );
                while placements.peek().is_some() {
                    left.push(Piece::Placed(
                        placements.by_ref().take(PLACED_A_STEP).collect(),
                    ));
                }
            }
            Copy::Avatar(mut avatar) => {
                let resolved = avatar.body.rigged_mut().and_then(|rig| rig.resolved.take());
                left.extend(fields(&*avatar, &[])?);
                if let Some(ResolvedRig { body, attachments }) = resolved {
                    left.push(Piece::Body(Box::new(body)));
                    left.extend(
                        attachments
                            .into_iter()
                            .map(|worn| Piece::Worn(Box::new(worn))),
                    );
                }
            }
            Copy::Inventory(mut stash) => {
                let mut names: Vec<String> = stash.names().cloned().collect();
                names.sort();
                for name in names {
                    let item = Item {
                        generator: stash.generators.remove(&name),
                        wear: stash.wear.remove(&name),
                        avatar: stash.avatars.remove(&name),
                        world: stash.worlds.remove(&name),
                    };
                    left.push(Piece::Item(name, Box::new(item)));
                }
            }
        }
        left.reverse();
        Ok(Self {
            left,
            lines: Vec::new(),
            pieces: Pieces::default(),
            all: Default::default(),
        })
    }

    /// Write the next piece out; `false` when there is none left. A piece
    /// this build cannot write fails the whole cut: a draft that quietly
    /// lacks a thing would lose it on the way back.
    pub fn step(&mut self) -> Result<bool, String> {
        let Some(piece) = self.left.pop() else {
            return Ok(false);
        };
        match piece {
            Piece::Field(name, value) => self.put(Group::Field, &name, &value, None)?,
            Piece::Generator(name, generator) => {
                let value = value_of(&*generator)?;
                self.put(Group::Generator, &name, &value, None)?;
            }
            Piece::Placed(placements) => {
                for placement in &placements {
                    let value = value_of(placement)?;
                    self.put(Group::Placed, "", &value, None)?;
                }
            }
            Piece::Body(body) => {
                let value = value_of(&*body)?;
                self.put(Group::Body, "", &value, None)?;
            }
            Piece::Worn(worn) => {
                let value = value_of(&worn.record)?;
                self.put(Group::Worn, &worn.rkey, &value, None)?;
            }
            Piece::Item(name, item) => {
                let mut value = Map::new();
                if let Some(generator) = &item.generator {
                    value.insert("generator".into(), value_of(generator)?);
                }
                if let Some(wear) = &item.wear {
                    value.insert("wear".into(), value_of(wear)?);
                }
                if let Some(avatar) = &item.avatar {
                    value.insert("avatar".into(), value_of(avatar)?);
                }
                if let Some(world) = &item.world {
                    value.insert("world".into(), value_of(world)?);
                }
                // A whole world not saved yet lives in this session's memory
                // alone, so its text goes into the draft - and stays out of
                // the fingerprint, which its head already names it by.
                let parts = item
                    .world
                    .as_ref()
                    .and_then(|world| world.slices())
                    .map(|slices| value_of(&slices[..]))
                    .transpose()?;
                self.put(Group::Item, &name, &Value::Object(value), parts)?;
            }
        }
        Ok(true)
    }

    fn put(
        &mut self,
        group: Group,
        name: &str,
        value: &Value,
        beside: Option<Value>,
    ) -> Result<(), String> {
        // Through `Value`, whose maps are in key order: a `HashMap` writes
        // itself in an order of its own, and the same material would read
        // as changed.
        let json = value.to_string();
        let print = print(&json);
        self.pieces.note(group, name, print);
        (name, print).hash(&mut self.all);
        let mut line = String::with_capacity(json.len() + name.len() + 8);
        line.push(group.letter());
        line.push('\t');
        line.push_str(&Value::from(name).to_string());
        line.push('\t');
        line.push_str(&json);
        if let Some(beside) = beside {
            line.push('\t');
            line.push_str(&beside.to_string());
        }
        self.lines.push(line);
        Ok(())
    }

    /// The finished cut.
    pub fn done(self) -> Cut {
        Cut {
            lines: self.lines,
            pieces: self.pieces,
            print: self.all.finish(),
        }
    }

    /// Cut `copy` in one go.
    #[cfg(test)]
    pub fn whole(copy: Copy) -> Result<Cut, String> {
        let mut cutter = Self::new(copy)?;
        while cutter.step()? {}
        Ok(cutter.done())
    }
}

fn value_of<T: serde::Serialize + ?Sized>(what: &T) -> Result<Value, String> {
    serde_json::to_value(what).map_err(|e| e.to_string())
}

/// The top-level settings of a record, without `apart`.
fn fields<T: serde::Serialize>(record: &T, apart: &[&str]) -> Result<Vec<Piece>, String> {
    let Value::Object(map) = value_of(record)? else {
        return Err("the record is not an object".into());
    };
    Ok(map
        .into_iter()
        .filter(|(name, _)| !apart.contains(&name.as_str()))
        .map(|(name, value)| Piece::Field(name, value))
        .collect())
}

/// A piece's fingerprint. Compared within one run of the program only, so
/// the standard hasher does.
fn print(json: &str) -> u64 {
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    json.hash(&mut hasher);
    hasher.finish()
}

/// Puts a record together from the lines of a cut, a line at a time for the
/// same reason it is cut so. An unreadable line fails the whole: half a world
/// offered as the person's own would be worse than none.
#[derive(Default)]
pub(crate) struct Mender {
    fields: Map<String, Value>,
    generators: HashMap<String, Generator>,
    placements: Vec<Placement>,
    body: Option<crate::pds::EngineAvatarRecord>,
    worn: Vec<ResolvedAttachment>,
    stash: InventoryRecord,
}

impl Mender {
    /// Take the next line.
    pub fn line(&mut self, line: &str) -> Result<(), String> {
        let mut parts = line.split('\t');
        let (Some(letter), Some(name), Some(json)) = (parts.next(), parts.next(), parts.next())
        else {
            return Err("a line is cut short".into());
        };
        let name: String = read(name)?;
        match Group::of(letter).ok_or("a line of an unknown kind")? {
            Group::Field => {
                self.fields.insert(name, read(json)?);
            }
            Group::Generator => {
                self.generators.insert(name, read(json)?);
            }
            Group::Placed => self.placements.push(read(json)?),
            Group::Body => self.body = Some(read(json)?),
            Group::Worn => self.worn.push(ResolvedAttachment {
                rkey: name,
                record: read(json)?,
            }),
            Group::Item => {
                let stash = &mut self.stash;
                let mut item: Map<String, Value> = read(json)?;
                let mut take = |key: &str| item.remove(key);
                let wear = take("wear").map(from_value).transpose()?;
                if let Some(generator) = take("generator") {
                    stash
                        .generators
                        .insert(name.clone(), from_value(generator)?);
                }
                if let Some(wear) = wear {
                    stash.wear.insert(name.clone(), wear);
                }
                if let Some(avatar) = take("avatar") {
                    stash.avatars.insert(name.clone(), from_value(avatar)?);
                }
                if let Some(world) = take("world") {
                    let mut world: WorldItem = from_value(world)?;
                    if let Some(slices) = parts.next() {
                        world = world.with_slices(read(slices)?);
                    }
                    stash.worlds.insert(name, world);
                }
            }
        }
        Ok(())
    }

    /// The record `kind` the lines were of.
    pub fn done(self, kind: RecordKind) -> Result<Copy, String> {
        let Self {
            mut fields,
            generators,
            placements,
            body,
            worn,
            stash,
        } = self;
        match kind {
            RecordKind::Room => {
                fields.insert("generators".into(), Value::Object(Map::new()));
                fields.insert("placements".into(), Value::Array(Vec::new()));
                let mut room: RoomRecord = from_value(Value::Object(fields))?;
                room.generators = generators;
                room.placements = placements;
                Ok(Copy::Room(Box::new(room)))
            }
            RecordKind::Avatar => {
                let mut avatar: AvatarRecord = from_value(Value::Object(fields))?;
                if let (Some(rig), Some(body)) = (avatar.body.rigged_mut(), body) {
                    rig.resolved = Some(ResolvedRig {
                        body,
                        attachments: worn,
                    });
                }
                Ok(Copy::Avatar(Box::new(avatar)))
            }
            RecordKind::Inventory => Ok(Copy::Inventory(Box::new(stash))),
        }
    }
}

/// Put a record together in one go.
#[cfg(test)]
pub(crate) fn mend<'a>(
    kind: RecordKind,
    lines: impl Iterator<Item = &'a str>,
) -> Result<Copy, String> {
    let mut mender = Mender::default();
    for line in lines {
        mender.line(line)?;
    }
    mender.done(kind)
}

fn read<T: serde::de::DeserializeOwned>(json: &str) -> Result<T, String> {
    serde_json::from_str(json).map_err(|e| e.to_string())
}

fn from_value<T: serde::de::DeserializeOwned>(value: Value) -> Result<T, String> {
    serde_json::from_value(value).map_err(|e| e.to_string())
}
