//! What a world was made from, and which of its things its maker placed
//! (#2118).
//!
//! A world made by a roll remembers its [`Blueprint`], so the window for new
//! worlds opens with it again, and a mark for each thing the roll set down.
//! From the marks another roll tells what the owner added since, which it
//! keeps ([`GrownFrom::added`], and [`GrownFrom::more_copies`] of a set), from
//! what it replaces. The marks say nothing else: a thing the owner moved,
//! turned or painted is still the roll's.
//!
//! A seeding may move the arrival of a roll: on real Berlin to a square of
//! the city's (#2162). Where it all stood is kept with the marks
//! ([`MovedArrival`]), so that the next seeding starts from the roll again,
//! and a world that leaves Berlin has its arrival back.

use serde::{Deserialize, Serialize};

use super::geo_source::is_seeded_generator;
use super::sanitize::Sanitize;
use super::types::{Fp2, ScatterBounds, to_wire};
use super::{DefaultLanding, Placement, TransformData};
use crate::seeded::recipe::MAX_LINE;
use crate::seeded::{Blueprint, fnv1a_64, fnv1a_64_continue};

/// How many characters one thing's mark takes: four for whose it is a copy
/// of, four for where it stands. A set of copies says in two of those how many
/// there are.
const MARK: usize = 8;

/// The most marks a record holds: as many as it holds placements.
const MOST_MARKS: usize = super::sanitize::limits::MAX_PLACEMENTS;

const LETTERS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";

/// Where a rolled world came from.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct GrownFrom {
    /// Its [`Blueprint::line`].
    pub recipe: String,
    /// The marks of the things the roll set down, [`MARK`] letters each, in
    /// the order they stood in.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub things: String,
    /// What a seeding moved, while it is elsewhere.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub arrival: Option<Box<MovedArrival>>,
}

/// An arrival that a seeding has moved (#2162).
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct MovedArrival {
    /// The middle of the square it went to.
    pub square: Fp2,
    /// Where the roll has a visitor land, and where the seeding does.
    pub landing: DefaultLanding,
    pub to: DefaultLanding,
    /// What went with the landing, as the roll stood it.
    pub things: Vec<MovedThing>,
}

/// One thing of a [`MovedArrival`]: what it is a copy of, and where the roll
/// stood it.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct MovedThing {
    pub of: String,
    pub at: TransformData,
}

/// The most things an arrival has: a gate, a monument, a banner, and those
/// who live about it.
const MOST_MOVED: usize = 32;

/// The longest name of theirs, in bytes: many times a roll's own.
const LONGEST_NAME: usize = 256;

impl MovedArrival {
    /// Put back within what a landing and a placement may hold. Whether it
    /// may stay.
    fn sanitize(&mut self) -> bool {
        for along in &mut self.square.0 {
            *along = if along.is_finite() {
                along.clamp(-10_000.0, 10_000.0)
            } else {
                0.0
            };
        }
        self.landing.sanitize();
        self.to.sanitize();
        for thing in &mut self.things {
            thing.at.sanitize();
        }
        self.things.len() <= MOST_MOVED
            && self
                .things
                .iter()
                .all(|thing| thing.of.len() <= LONGEST_NAME)
    }
}

/// A thing's mark: the name of what it is a copy of, and where it stands.
#[derive(Clone, Copy, PartialEq, Eq)]
struct Mark {
    of: [u8; 4],
    at: [u8; 4],
}

/// A thing as it stands now, to hold against the marks.
struct Thing {
    index: usize,
    /// None for one this build cannot read, which no roll of it set down.
    mark: Option<Mark>,
    /// Of a set, how many copies.
    copies: Option<usize>,
}

/// The most copies a set's mark can say. A roll's sets have some dozens.
const MOST_COPIES: usize = (1 << 12) - 1;

/// The low 24 bits of `hash`, in four letters.
fn letters(hash: u64) -> [u8; 4] {
    [18, 12, 6, 0].map(|shift| LETTERS[(hash >> shift & 63) as usize])
}

/// `count` in two letters.
fn counted(count: usize) -> [u8; 2] {
    let count = count.min(MOST_COPIES);
    [count >> 6, count & 63].map(|n| LETTERS[n])
}

impl Mark {
    /// Whether a thing with the mark `now` stands where this one says. A set
    /// does with however many copies.
    fn stands(&self, now: &Self, set: bool) -> bool {
        let from = if set { 2 } else { 0 };
        self.of == now.of && self.at[from..] == now.at[from..]
    }

    /// How many copies a set had.
    fn copies(&self) -> usize {
        let of = |letter: u8| LETTERS.iter().position(|&one| one == letter).unwrap_or(0);
        of(self.at[0]) << 6 | of(self.at[1])
    }

    /// `placement`'s; none for one this build cannot read.
    fn of(placement: &Placement) -> Option<Self> {
        let place = |transform: &TransformData| transform.translation.0.map(to_wire).to_vec();
        let (kind, generator_ref, at) = match placement {
            Placement::Absolute {
                generator_ref,
                transform,
                ..
            } => ("one", generator_ref, place(transform)),
            Placement::Scatter {
                generator_ref,
                bounds,
                ..
            } => {
                let (ScatterBounds::Circle { center, .. } | ScatterBounds::Rect { center, .. }) =
                    bounds;
                ("strewn", generator_ref, center.0.map(to_wire).to_vec())
            }
            Placement::Grid {
                generator_ref,
                transform,
                ..
            } => ("grid", generator_ref, place(transform)),
            Placement::Instances {
                generator_ref,
                transform,
                ..
            } => ("set", generator_ref, place(transform)),
            Placement::Unknown => return None,
        };
        let at = at.iter().fold(fnv1a_64(kind), |hash, n| {
            fnv1a_64_continue(hash, &format!("|{n}"))
        });
        let mut at = letters(at);
        if let Placement::Instances { copies, .. } = placement {
            at[..2].copy_from_slice(&counted(copies.len()));
        }
        Some(Self {
            of: letters(fnv1a_64(generator_ref)),
            at,
        })
    }
}

impl GrownFrom {
    /// The mark of a world `blueprint` has just made, `placements` in it.
    pub fn new(blueprint: &Blueprint, placements: &[Placement]) -> Self {
        let mut grown = Self {
            recipe: blueprint.line(),
            things: String::with_capacity(MARK * placements.len()),
            arrival: None,
        };
        for placement in placements {
            grown.mark(placement);
        }
        grown
    }

    /// Mark one thing more as not its owner's: a new sound a seed gave it.
    pub fn mark(&mut self, placement: &Placement) {
        if let Some(mark) = Mark::of(placement)
            && self.things.len() < MARK * MOST_MARKS
        {
            let letters = mark.of.iter().chain(&mark.at);
            self.things.extend(letters.map(|&letter| letter as char));
        }
    }

    /// Whether `placement` stands where the roll set it down.
    pub fn stands(&self, placement: &Placement) -> bool {
        Mark::of(placement).is_some_and(|mark| self.marks().any(|one| one == mark))
    }

    /// Take one thing's mark away with the thing: a sound that makes room
    /// for a new one.
    pub fn unmark(&mut self, placement: &Placement) {
        let Some(mark) = Mark::of(placement) else {
            return;
        };
        let at = self.marks().position(|one| one == mark);
        if let Some(at) = at {
            self.things.replace_range(MARK * at..MARK * (at + 1), "");
        }
    }

    /// `was`, one of the roll's things, now stands as `is`: marked there, in
    /// its old mark's place, so that one moved there and back leaves no trace.
    pub fn remark(&mut self, was: &Placement, is: &Placement) {
        let (Some(was), Some(is)) = (Mark::of(was), Mark::of(is)) else {
            return;
        };
        let at = self.marks().position(|one| one == was);
        if let Some(at) = at {
            let letters = is.of.iter().chain(&is.at);
            let letters: String = letters.map(|&letter| letter as char).collect();
            self.things
                .replace_range(MARK * at..MARK * (at + 1), &letters);
        }
    }

    /// The marks, as they were set. Letters alone once it is sanitised.
    fn marks(&self) -> impl Iterator<Item = Mark> {
        let marks = self.things.as_bytes().as_chunks::<MARK>().0;
        marks.iter().map(|&[a, b, c, d, e, f, g, h]| Mark {
            of: [a, b, c, d],
            at: [e, f, g, h],
        })
    }

    /// What it was made from, as this build reads it.
    pub fn blueprint(&self) -> Option<Blueprint> {
        Blueprint::read(&self.recipe).ok()
    }

    /// The places in `placements` of what was added since the roll.
    ///
    /// A thing at the place the roll set it down is the roll's. So is one that
    /// stands elsewhere, as long as the roll set down more of its kind than
    /// still stand at their places: it was moved. So is what a square of
    /// Berlin was seeded with. What is over is the owner's.
    pub fn added(&self, placements: &[Placement]) -> Vec<usize> {
        self.held_against(placements)
            .into_iter()
            .filter_map(|(thing, mark)| mark.is_none().then_some(thing.index))
            .collect()
    }

    /// The sets of the roll that have more copies than it gave them: the place
    /// of each in `placements`, and how many of its last copies are over. A
    /// new copy goes to the end, and one that was moved keeps its place.
    pub fn more_copies(&self, placements: &[Placement]) -> Vec<(usize, usize)> {
        self.held_against(placements)
            .into_iter()
            .filter_map(|(thing, mark)| {
                let more = thing.copies?.checked_sub(mark?.copies())?;
                (more > 0).then_some((thing.index, more))
            })
            .collect()
    }

    /// Each of `placements` with the mark it goes by, none for the owner's.
    fn held_against(&self, placements: &[Placement]) -> Vec<(Thing, Option<Mark>)> {
        // On its own ground no roll writes a thing named as a square's are.
        let own_ground = matches!(self.blueprint(), Some(Blueprint::Own(_)));
        let mut left: Vec<Mark> = self.marks().collect();
        let mut take = |found: &dyn Fn(&Mark) -> bool| {
            let at = left.iter().position(found);
            at.map(|at| left.swap_remove(at))
        };
        let mut things: Vec<(Thing, Option<Mark>)> = placements
            .iter()
            .enumerate()
            .filter(|(_, placement)| {
                own_ground || !placement.generator_ref().is_some_and(is_seeded_generator)
            })
            .map(|(index, placement)| {
                let copies = match placement {
                    Placement::Instances { copies, .. } => Some(copies.len()),
                    _ => None,
                };
                let mark = Mark::of(placement);
                let thing = Thing {
                    index,
                    mark,
                    copies,
                };
                let by = mark.and_then(|now| take(&|one| one.stands(&now, copies.is_some())));
                (thing, by)
            })
            .collect();
        for (thing, by) in things.iter_mut().filter(|(_, by)| by.is_none()) {
            *by = thing.mark.and_then(|now| take(&|one| one.of == now.of));
        }
        things
    }

    /// Whether it may stay in a record: its line one a blueprint can be, its
    /// marks whole ones and no more than a world has things.
    pub fn sanitize(&mut self) -> bool {
        let marks = self.things.as_bytes();
        if !marks.len().is_multiple_of(MARK)
            || marks.len() / MARK > MOST_MARKS
            || !marks.iter().all(|letter| LETTERS.contains(letter))
        {
            self.things = String::new();
        }
        if !self.arrival.as_mut().is_none_or(|moved| moved.sanitize()) {
            self.arrival = None;
        }
        !self.recipe.is_empty() && self.recipe.len() <= MAX_LINE && self.recipe.is_ascii()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pds::{Fp3, InstanceCopy, read_back};

    fn at(name: &str, x: f32, z: f32) -> Placement {
        Placement::Absolute {
            generator_ref: name.into(),
            transform: TransformData {
                translation: Fp3([x, 0.0, z]),
                ..Default::default()
            },
            snap_to_terrain: true,
            avoid_water: false,
            avoid_water_clearance: Default::default(),
            seed: None,
            params: Default::default(),
            size: Default::default(),
        }
    }

    fn rolled() -> (GrownFrom, Vec<Placement>) {
        let things = vec![
            at("gate", 1.234_56, -7.0),
            at("stall", 10.0, 3.0),
            at("stall", 14.0, 3.0),
            at("lamp", 511.999_97, 0.000_04),
        ];
        (GrownFrom::new(&Blueprint::for_seed(151), &things), things)
    }

    #[test]
    fn a_rolled_world_knows_what_was_added() {
        let (grown, mut things) = rolled();
        assert_eq!(grown.blueprint(), Some(Blueprint::for_seed(151)));
        assert!(grown.added(&things).is_empty(), "nothing yet");
        // The gate moved, a stall gone, a lamp more, and a bench of theirs.
        things[0] = at("gate", 30.0, 0.0);
        things.remove(1);
        things.push(at("lamp", 5.0, 5.0));
        things.insert(0, at("bench", 0.0, 0.0));
        assert_eq!(grown.added(&things), vec![0, 4]);
    }

    /// A thing a seeding moves is the roll's where it stands then, and one
    /// moved back leaves the marks as they were. Where it stood is kept
    /// within bounds, and a list no roll wrote is not.
    #[test]
    fn a_moved_arrival_keeps_its_marks_and_its_bounds() {
        let (grown, things) = rolled();
        let (gate, there) = (&things[0], at("gate", 90.0, 4.0));
        let mut moved = grown.clone();
        moved.remark(gate, &there);
        assert!(moved.stands(&there) && !moved.stands(gate));
        moved.remark(&there, gate);
        assert_eq!(moved, grown);

        let thing = MovedThing {
            of: "gate".into(),
            at: TransformData {
                translation: Fp3([1e9, f32::NAN, 2.0]),
                ..Default::default()
            },
        };
        moved.arrival = Some(Box::new(MovedArrival {
            square: Fp2([f32::INFINITY, -1e9]),
            things: vec![thing; MOST_MOVED],
            ..Default::default()
        }));
        assert!(moved.sanitize());
        let kept = moved.arrival.as_ref().expect("kept");
        assert_eq!(kept.square, Fp2([0.0, -10_000.0]));
        assert_eq!(kept.things[0].at.translation, Fp3([10_000.0, 0.0, 2.0]));
        let more = moved.arrival.as_mut().unwrap();
        more.things.push(MovedThing::default());
        assert!(moved.sanitize());
        assert_eq!(moved.arrival, None);
    }

    /// A house more in a street, and one less: the street is the roll's, the
    /// house its owner put there is not.
    #[test]
    fn a_copy_more_in_a_set_is_its_owners() {
        let set = |copies: usize, x: f32| Placement::Instances {
            generator_ref: "houses".into(),
            transform: TransformData {
                translation: Fp3([x, 0.0, 0.0]),
                ..Default::default()
            },
            copies: (0..copies)
                .map(|n| InstanceCopy::at(n as f32 * 9.0, 0.0, 0.0))
                .collect(),
            line: Default::default(),
            variants: Vec::new(),
            solid: Default::default(),
            snap_to_terrain: true,
        };
        let mut things = vec![at("gate", 1.0, 1.0), set(70, 0.0)];
        let grown = GrownFrom::new(&Blueprint::for_seed(151), &things);
        assert!(grown.more_copies(&things).is_empty());
        for (copies, x, more) in [
            (69, 0.0, vec![]),
            (72, 0.0, vec![(1, 2)]),
            (71, 40.0, vec![(1, 1)]),
        ] {
            things[1] = set(copies, x);
            assert_eq!(grown.more_copies(&things), more, "{copies} at {x}");
            assert!(grown.added(&things).is_empty(), "{copies} at {x}");
        }
        things.push(set(3, 9.0));
        assert_eq!(grown.added(&things), vec![2]);
    }

    /// What this build cannot read no roll of it made, and a name like those
    /// of a Berlin square means nothing on other ground.
    #[test]
    fn what_no_roll_makes_is_its_owners() {
        let (grown, mut things) = rolled();
        things.push(Placement::Unknown);
        things.push(at("kiez_tree", 2.0, 2.0));
        assert_eq!(grown.added(&things), vec![4, 5]);
        let square = (0..60)
            .map(Blueprint::for_seed)
            .find(|one| one.berlin().is_some());
        let square = GrownFrom::new(&square.expect("a square"), &things[..4]);
        assert_eq!(square.added(&things), vec![4]);
    }

    /// One thing out and another in its place, as new sounds come.
    #[test]
    fn a_mark_goes_with_its_thing() {
        let (mut grown, mut things) = rolled();
        let marks = grown.things.len();
        grown.unmark(&things[1]);
        grown.unmark(&at("bench", 0.0, 0.0));
        assert_eq!(grown.things.len(), marks - MARK);
        things[1] = at("fountain", 2.0, 2.0);
        assert_eq!(grown.added(&things), vec![1]);
        grown.mark(&things[1]);
        assert!(grown.added(&things).is_empty());
    }

    /// Saved and read back, a thing has the mark it was made with.
    #[test]
    fn marks_outlive_the_wire() {
        let (grown, things) = rolled();
        let things: Vec<Placement> = things
            .iter()
            .map(|thing| read_back(thing).expect("written"))
            .collect();
        assert!(grown.added(&things).is_empty());
        let mut again: GrownFrom = read_back(&grown).expect("written");
        assert!(again.sanitize());
        assert_eq!(again, grown);
    }

    #[test]
    fn what_is_no_mark_is_dropped() {
        let (grown, things) = rolled();
        for wrong in ["AAAAAAA", "AAAA AAA", "\u{e4}AAAAAA"] {
            let mut bad = GrownFrom {
                things: wrong.into(),
                ..grown.clone()
            };
            assert!(bad.sanitize());
            assert_eq!(bad.things, "");
            assert_eq!(bad.added(&things).len(), things.len());
        }
        for wrong in ["", "\u{e4}", &"1".repeat(MAX_LINE + 1)] {
            let mut bad = GrownFrom {
                recipe: wrong.into(),
                ..grown.clone()
            };
            assert!(!bad.sanitize(), "{wrong:?}");
        }
    }
}
