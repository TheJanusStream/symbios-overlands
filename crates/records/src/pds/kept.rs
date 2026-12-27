//! What somebody put into their world themselves, taken along into a new one
//! (#2119): the things that are not the roll's ([`super::GrownFrom::added`]),
//! the copies its sets got more since ([`super::GrownFrom::more_copies`]) as
//! sets of their own, both with all they need to be what they are, and the
//! shapes laid on the ground by hand.
//!
//! A thing stands in the new world where it stood, as high over the new
//! ground as it was over the old one. Things that stand at heights of their
//! own near each other - a stair to a tree house, piece by piece - are lifted
//! together, by the ground under their middle, so that none of them comes
//! apart on a slope.

use std::collections::{BTreeMap, BTreeSet};

use super::generator::GeneratorKind;
use super::geo_source::{SEEDED_PREFIX, is_seeded_generator};
use super::rules::retarget_rule_refs;
use super::types::TransformData;
use super::{Generator, LandShape, Placement, RoomRecord, find_terrain_config};
use crate::pds::sanitize::limits::{
    MAX_GENERATOR_NAME_CHARS, MAX_GENERATORS, MAX_LAND_SHAPES, MAX_PLACEMENTS,
};

/// Things at heights of their own no further from each other than this (m)
/// are lifted together.
const TOGETHER_M: f32 = 12.0;

/// How much in a world is its owner's.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Owners {
    /// Things, every copy of a set one of them; `None` where the world does
    /// not say which are.
    pub things: Option<usize>,
    /// Shapes of the ground.
    pub shapes: usize,
    /// Things this build cannot read. It cannot write them either, so they do
    /// not come along.
    pub unread: usize,
}

/// What is its owner's in a world.
#[derive(Clone, Debug, Default)]
pub struct Kept {
    things: Vec<Thing>,
    /// What the things are copies of, by name, with what their games name.
    items: BTreeMap<String, Generator>,
    traits: BTreeMap<String, Vec<String>>,
    shapes: Vec<LandShape>,
}

/// A thing that is taken along.
#[derive(Clone, Debug)]
struct Thing {
    /// It, and where it stands at a height of its own that height over the
    /// ground at `over`.
    placement: Placement,
    over: Option<[f32; 2]>,
}

/// Where a thing stands and whether it follows the ground, of those that can
/// stand at a height of their own.
fn standing(placement: &mut Placement) -> Option<(&mut TransformData, &mut bool)> {
    match placement {
        Placement::Absolute {
            transform,
            snap_to_terrain,
            ..
        }
        | Placement::Grid {
            transform,
            snap_to_terrain,
            ..
        }
        | Placement::Instances {
            transform,
            snap_to_terrain,
            ..
        } => Some((transform, snap_to_terrain)),
        Placement::Scatter { .. } | Placement::Unknown => None,
    }
}

fn root_mut(placement: &mut Placement) -> Option<&mut String> {
    match placement {
        Placement::Absolute { generator_ref, .. }
        | Placement::Scatter { generator_ref, .. }
        | Placement::Grid { generator_ref, .. }
        | Placement::Instances { generator_ref, .. } => Some(generator_ref),
        Placement::Unknown => None,
    }
}

/// The shapes on the ground of `record`, to be added to: the terrain's that
/// [`find_terrain_config`] finds.
fn shapes_mut(record: &mut RoomRecord) -> Option<&mut Vec<LandShape>> {
    let terrains = record.generators.iter_mut();
    let terrains = terrains.filter_map(|(name, item)| match &mut item.kind {
        GeneratorKind::Terrain(terrain) => Some((name, &mut terrain.shapes)),
        _ => None,
    });
    terrains
        .min_by_key(|(name, _)| *name)
        .map(|(_, shapes)| shapes)
}

/// The names of the world's pieces the games in `node` speak of.
fn named_by_games(node: &mut Generator, names: &mut BTreeSet<String>) {
    if let GeneratorKind::Rules(game) = &mut node.kind {
        game.root_names_mut(&mut |name| {
            names.insert(name.clone());
        });
    }
    for child in &mut node.children {
        named_by_games(child, names);
    }
}

/// Whether nobody's hand laid `shape`: it is the seeded land's own.
fn is_the_lands(shape: &LandShape) -> bool {
    shape.piece().is_some_and(|piece| piece.seeded)
}

/// How many things somebody sees in `placement`.
fn things_in(placement: &Placement) -> usize {
    match placement {
        Placement::Instances { copies, .. } => copies.len().max(1),
        Placement::Unknown => 0,
        _ => 1,
    }
}

/// How much in `record` is its owner's.
pub fn owners_count(record: &RoomRecord) -> Owners {
    let placements = &record.placements;
    let added = record.grown.as_ref().map(|grown| grown.added(placements));
    let more = record
        .grown
        .as_ref()
        .map(|grown| grown.more_copies(placements));
    let more: usize = more.unwrap_or_default().iter().map(|(_, more)| more).sum();
    let added_things =
        |added: &Vec<usize>| -> usize { added.iter().map(|&at| things_in(&placements[at])).sum() };
    let shapes = find_terrain_config(record).map_or(&[][..], |terrain| &terrain.shapes);
    Owners {
        things: added.as_ref().map(|added| added_things(added) + more),
        shapes: shapes.iter().filter(|shape| !is_the_lands(shape)).count(),
        unread: added.map_or(0, |added| {
            let unread = |at: &&usize| matches!(placements[**at], Placement::Unknown);
            added.iter().filter(unread).count()
        }),
    }
}

/// `name`, or it and a number, whichever is not `taken`: cut to the longest
/// name an item may have.
fn free_name(name: &str, taken: impl Fn(&str) -> bool) -> String {
    let numbered = (2..).map(|n| {
        let suffix = format!("_{n}");
        let room = MAX_GENERATOR_NAME_CHARS.saturating_sub(suffix.len());
        name.chars().take(room).chain(suffix.chars()).collect()
    });
    let mut names = std::iter::once(name.to_owned()).chain(numbered);
    names.find(|name| !taken(name)).unwrap_or_default()
}

impl Kept {
    /// What is the owner's in `record`, whose ground lies as high as `ground`
    /// says, world XZ. No thing of a world that does not say which are.
    pub fn of(record: &RoomRecord, ground: impl Fn([f32; 2]) -> f32) -> Self {
        let mut indices: BTreeSet<usize> = record
            .grown
            .as_ref()
            .map(|grown| grown.added(&record.placements))
            .unwrap_or_default()
            .into_iter()
            .filter(|&at| !matches!(record.placements[at], Placement::Unknown))
            .collect();
        let grown = record.grown.as_ref();
        let sets = grown.map(|grown| grown.more_copies(&record.placements));
        let sets = sets.unwrap_or_default();
        let mut kept = Self::default();
        let mut names: BTreeSet<String> = indices
            .iter()
            .chain(sets.iter().map(|(at, _)| at))
            .filter_map(|&at| record.placements[at].generator_ref())
            .map(str::to_owned)
            .collect();
        // What a game of theirs opens or counts comes along with it, and
        // what stands there under that name.
        while let Some(name) = names.pop_first() {
            if kept.items.contains_key(&name) {
                continue;
            }
            let Some(item) = record.generators.get(&name) else {
                continue;
            };
            // A game of theirs may name a piece of the land. That one stays.
            if matches!(item.kind, GeneratorKind::Terrain(_)) {
                continue;
            }
            let mut item = item.clone();
            let mut spoken_of = BTreeSet::new();
            named_by_games(&mut item, &mut spoken_of);
            for (at, placement) in record.placements.iter().enumerate() {
                if placement
                    .generator_ref()
                    .is_some_and(|name| spoken_of.contains(name))
                {
                    indices.insert(at);
                }
            }
            names.extend(spoken_of);
            if let Some(traits) = record.traits.get(&name) {
                kept.traits.insert(name.clone(), traits.clone());
            }
            kept.items.insert(name, item);
        }
        kept.things = indices
            .iter()
            .map(|&at| Thing {
                placement: record.placements[at].clone(),
                over: None,
            })
            .collect();
        // A set a game of theirs speaks of is there whole already.
        for (at, more) in sets.into_iter().filter(|(at, _)| !indices.contains(at)) {
            kept.split(record, &record.placements[at], more);
        }
        kept.let_go_of_the_unused();
        // A square of Berlin takes what is named as its own out again.
        let berlins = kept.items.keys().filter(|name| is_seeded_generator(name));
        for name in berlins.cloned().collect::<Vec<_>>() {
            let plain = name.strip_prefix(SEEDED_PREFIX).unwrap_or(&name);
            let free = free_name(plain, |name| kept.items.contains_key(name));
            kept.rename(&name, free);
        }
        kept.weigh(ground);
        if let Some(terrain) = find_terrain_config(record) {
            let own = terrain.shapes.iter().filter(|shape| !is_the_lands(shape));
            kept.shapes = own.cloned().collect();
        }
        kept
    }

    /// The last `more` copies of `set`, one of the roll's in `record`, as a set
    /// of their own. Its item goes by another name than the roll's: the new
    /// world has its own by that.
    fn split(&mut self, record: &RoomRecord, set: &Placement, more: usize) {
        let mut set = set.clone();
        let Placement::Instances {
            generator_ref,
            copies,
            line,
            ..
        } = &mut set
        else {
            return;
        };
        let Some(item) = self.items.get(generator_ref).cloned() else {
            return;
        };
        copies.drain(..copies.len().saturating_sub(more));
        // They were not laid along it, and an editor would lay all anew.
        *line = None;
        let taken =
            |name: &str| record.generators.contains_key(name) || self.items.contains_key(name);
        let plain = generator_ref.strip_prefix(SEEDED_PREFIX);
        let name = free_name(plain.unwrap_or(generator_ref), taken);
        if let Some(traits) = self.traits.get(generator_ref).cloned() {
            self.traits.insert(name.clone(), traits);
        }
        self.items.insert(name.clone(), item);
        *generator_ref = name;
        self.things.push(Thing {
            placement: set,
            over: None,
        });
    }

    /// Drop the items nothing stands of and no game speaks of.
    fn let_go_of_the_unused(&mut self) {
        let mut used = BTreeSet::new();
        for item in self.items.values_mut() {
            named_by_games(item, &mut used);
        }
        let stands = self.things.iter();
        used.extend(stands.filter_map(|thing| thing.placement.generator_ref().map(str::to_owned)));
        self.items.retain(|name, _| used.contains(name));
        self.traits.retain(|name, _| used.contains(name));
    }

    /// Say how high over the ground each thing stands that does not follow
    /// it, those near each other over one spot.
    fn weigh(&mut self, ground: impl Fn([f32; 2]) -> f32) {
        let spots: Vec<(usize, [f32; 2])> = self
            .things
            .iter_mut()
            .enumerate()
            .filter_map(|(at, thing)| {
                let (transform, snapped) = standing(&mut thing.placement)?;
                let [x, _, z] = transform.translation.0;
                (!*snapped).then_some((at, [x, z]))
            })
            .collect();
        let mut left = spots;
        while let Some(first) = left.pop() {
            let mut group = vec![first];
            let mut next = 0;
            while next < group.len() {
                let [x, z] = group[next].1;
                let near = |&(_, [ox, oz]): &(usize, [f32; 2])| {
                    (ox - x).powi(2) + (oz - z).powi(2) < TOGETHER_M * TOGETHER_M
                };
                let (more, others): (Vec<_>, Vec<_>) = left.into_iter().partition(near);
                group.extend(more);
                left = others;
                next += 1;
            }
            let share = 1.0 / group.len() as f32;
            let middle = [0, 1].map(|i| group.iter().map(|(_, p)| p[i]).sum::<f32>() * share);
            let floor = ground(middle);
            for (at, _) in group {
                let thing = &mut self.things[at];
                thing.over = Some(middle);
                if let Some((transform, _)) = standing(&mut thing.placement) {
                    transform.translation.0[1] -= floor;
                }
            }
        }
    }

    /// How many things and how many shapes of the ground there are.
    pub fn count(&self) -> (usize, usize) {
        let things = self.things.iter().map(|thing| things_in(&thing.placement));
        (things.sum(), self.shapes.len())
    }

    /// These, and what of `newer` came after them.
    pub fn and(mut self, mut newer: Self) -> Self {
        // Two things by one name stay two.
        for name in newer.items.keys().cloned().collect::<Vec<_>>() {
            let same = self.items.get(&name) == newer.items.get(&name)
                && self.traits.get(&name) == newer.traits.get(&name);
            if same || !self.items.contains_key(&name) {
                continue;
            }
            let taken =
                |name: &str| self.items.contains_key(name) || newer.items.contains_key(name);
            let free = free_name(&name, taken);
            newer.rename(&name, free);
        }
        for (name, item) in newer.items {
            self.items.entry(name).or_insert(item);
        }
        for (name, traits) in newer.traits {
            self.traits.entry(name).or_insert(traits);
        }
        self.things.extend(newer.things);
        self.shapes.extend(newer.shapes);
        self
    }

    /// Lay all of it into `record`, a new world, whose ground lies as high as
    /// `heights` says at each of some spots, and say how many things and
    /// shapes found no room there.
    ///
    /// An item keeps its name unless the new world has another one by it: it
    /// then goes by its name and a number, in the games that speak of it too.
    pub fn lay(
        mut self,
        record: &mut RoomRecord,
        heights: impl Fn(&RoomRecord, &[[f32; 2]]) -> Vec<f32>,
    ) -> (usize, usize) {
        let spots: Vec<[f32; 2]> = self.things.iter().filter_map(|thing| thing.over).collect();
        // Real Berlin's ground is not here yet: there they follow it.
        let follows = record.geo_source.is_some();
        let floors = if spots.is_empty() || follows {
            vec![0.0; spots.len()]
        } else {
            heights(record, &spots)
        };
        let mut floors = floors.into_iter();
        for thing in self.things.iter_mut().filter(|thing| thing.over.is_some()) {
            let floor = floors.next().unwrap_or(0.0);
            if let Some((transform, snapped)) = standing(&mut thing.placement) {
                transform.translation.0[1] += floor;
                *snapped = follows;
            }
        }
        for name in self.items.keys().cloned().collect::<Vec<_>>() {
            let theirs = record.generators.get(&name);
            if theirs.is_none() || theirs == self.items.get(&name) {
                continue;
            }
            let taken =
                |name: &str| record.generators.contains_key(name) || self.items.contains_key(name);
            let free = free_name(&name, taken);
            self.rename(&name, free);
        }
        let mut left_out = (0, 0);
        for (name, item) in self.items {
            if record.generators.len() < MAX_GENERATORS || record.generators.contains_key(&name) {
                if let Some(traits) = self.traits.remove(&name) {
                    record.traits.insert(name.clone(), traits);
                }
                record.generators.insert(name, item);
            }
        }
        for thing in self.things {
            let made = thing
                .placement
                .generator_ref()
                .is_some_and(|name| record.generators.contains_key(name));
            if made && record.placements.len() < MAX_PLACEMENTS {
                record.placements.push(thing.placement);
            } else {
                left_out.0 += things_in(&thing.placement);
            }
        }
        let room = shapes_mut(record).map(|shapes| {
            let room = MAX_LAND_SHAPES.saturating_sub(shapes.len());
            shapes.extend(self.shapes.iter().take(room).cloned());
            room
        });
        left_out.1 = self.shapes.len().saturating_sub(room.unwrap_or(0));
        left_out
    }

    fn rename(&mut self, from: &str, to: String) {
        if let Some(item) = self.items.remove(from) {
            self.items.insert(to.clone(), item);
        }
        if let Some(traits) = self.traits.remove(from) {
            self.traits.insert(to.clone(), traits);
        }
        for name in self
            .things
            .iter_mut()
            .filter_map(|t| root_mut(&mut t.placement))
        {
            if name == from {
                name.clone_from(&to);
            }
        }
        retarget_rule_refs(self.items.values_mut(), from, &to);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pds::rules::{PieceParts, Rule, RuleAction, RuleTrigger, RulesParams};
    use crate::pds::{Fp3, GrownFrom, LandShapeKind, ShapedPiece};
    use crate::seeded::Blueprint;

    /// A place with things of its roll: a lamp and the ground.
    fn rolled(seed: u64) -> RoomRecord {
        let mut record = crate::pds::room::small_room::small_room();
        record.placements.clear();
        let mut hill = ShapedPiece::new(LandShapeKind::Hill, [[0.0, 0.0]]);
        hill.seeded = true;
        shapes_mut(&mut record)
            .unwrap()
            .push(LandShape::Piece(hill));
        put(&mut record, "lamp", [seed as f32, 0.0, 0.0], true);
        record.grown = Some(GrownFrom::new(
            &Blueprint::for_seed(seed),
            &record.placements,
        ));
        record
    }

    fn put(record: &mut RoomRecord, name: &str, at: [f32; 3], snapped: bool) {
        let item = Generator::default_cuboid();
        record.generators.entry(name.into()).or_insert(item);
        record.placements.push(Placement::Absolute {
            generator_ref: name.into(),
            transform: TransformData {
                translation: Fp3(at),
                ..Default::default()
            },
            snap_to_terrain: snapped,
            avoid_water: false,
            avoid_water_clearance: Default::default(),
            seed: None,
            params: Default::default(),
            size: Default::default(),
        });
    }

    fn stands(placement: &Placement) -> [f32; 3] {
        match placement {
            Placement::Absolute { transform, .. } => transform.translation.0,
            _ => panic!("set down one by one"),
        }
    }

    /// The ground of the old world rises to the right, the new one's is flat.
    const OLD: fn([f32; 2]) -> f32 = |[x, _]| x * 0.5;
    const NEW: fn(&RoomRecord, &[[f32; 2]]) -> Vec<f32> = |_, spots| vec![7.0; spots.len()];

    #[test]
    fn what_was_added_stands_in_the_new_world() {
        let mut old = rolled(1);
        put(&mut old, "bench", [4.0, 0.2, 4.0], true);
        old.traits.insert("bench".into(), vec!["sensor".into()]);
        let shape = ShapedPiece::new(LandShapeKind::Hill, [[20.0, 20.0]]);
        shapes_mut(&mut old).unwrap().push(LandShape::Piece(shape));
        let one_each = Owners {
            things: Some(1),
            shapes: 1,
            unread: 0,
        };
        assert_eq!(owners_count(&old), one_each);
        let kept = Kept::of(&old, OLD);
        assert_eq!(kept.count(), (1, 1));

        let mut new = rolled(2);
        assert_eq!(kept.lay(&mut new, NEW), (0, 0));
        assert_eq!(new.placements.len(), 2);
        assert_eq!(stands(&new.placements[1]), [4.0, 0.2, 4.0]);
        assert_eq!(new.traits["bench"], ["sensor"]);
        assert!(new.generators.contains_key("bench"));
        assert_eq!(owners_count(&new), one_each, "and are theirs again");
    }

    /// A stair on a slope, each step at a height of its own, comes over in
    /// one piece; a lone thing by the ground it stands on.
    #[test]
    fn things_at_their_own_height_are_lifted_together() {
        let mut old = rolled(1);
        for (n, height) in [21.0, 22.0, 23.0].into_iter().enumerate() {
            put(
                &mut old,
                "step",
                [30.0 + 10.0 * n as f32, height, 0.0],
                false,
            );
        }
        put(&mut old, "kite", [200.0, 130.0, 0.0], false);
        let kept = Kept::of(&old, OLD);
        let mut new = rolled(2);
        kept.clone().lay(&mut new, NEW);
        let up: Vec<f32> = new.placements[1..].iter().map(|p| stands(p)[1]).collect();
        // The stair's middle stood on 20 m, the kite's spot on 100.
        assert_eq!(up, [8.0, 9.0, 10.0, 37.0]);

        // Where the ground is not known yet they follow it.
        let mut berlin = rolled(3);
        berlin.geo_source = Some(Default::default());
        kept.lay(&mut berlin, |_, _| panic!("nothing to read"));
        let [_, step, ..] = &berlin.placements[..] else {
            panic!("the stair is there");
        };
        assert!(matches!(
            step,
            Placement::Absolute {
                snap_to_terrain: true,
                ..
            }
        ));
        assert_eq!(stands(step)[1], 1.0);
    }

    /// Another thing by the same name in the new world stays what it is.
    #[test]
    fn a_name_that_is_taken_gets_a_number() {
        let mut old = rolled(1);
        put(&mut old, "lamp", [9.0, 0.0, 9.0], true);
        let mut new = rolled(2);
        if let Some(lamp) = new.generators.get_mut("lamp") {
            lamp.children.push(Generator::default_cuboid());
        }
        let theirs = new.generators["lamp"].clone();
        Kept::of(&old, OLD).lay(&mut new, NEW);
        assert_eq!(new.generators["lamp"], theirs);
        assert_eq!(new.placements[1].generator_ref(), Some("lamp_2"));
        assert_eq!(new.generators["lamp_2"], old.generators["lamp"]);
        // The same thing needs no second name.
        let mut same = rolled(3);
        Kept::of(&old, OLD).lay(&mut same, NEW);
        assert_eq!(same.placements[1].generator_ref(), Some("lamp"));
    }

    /// A game of theirs brings what it opens, the roll's or not.
    #[test]
    fn a_game_brings_what_it_speaks_of() {
        let mut old = rolled(1);
        put(&mut old, "game", [9.0, 0.0, 9.0], true);
        let hides = RuleAction::Hide(PieceParts {
            piece: "lamp".into(),
            ..Default::default()
        });
        let rules = RulesParams {
            rules: vec![Rule::new(
                RuleTrigger::VisitBegan(Default::default()),
                vec![hides],
            )],
            ..Default::default()
        };
        old.generators.get_mut("game").unwrap().kind = GeneratorKind::Rules(rules);
        let kept = Kept::of(&old, OLD);
        assert_eq!(kept.count(), (2, 0), "the game and the lamp");
        let mut new = rolled(2);
        new.generators
            .get_mut("lamp")
            .unwrap()
            .children
            .push(Generator::default_cuboid());
        kept.lay(&mut new, NEW);
        let mut names = BTreeSet::new();
        named_by_games(new.generators.get_mut("game").unwrap(), &mut names);
        assert_eq!(names.into_iter().collect::<Vec<_>>(), ["lamp_2"]);
    }

    fn row(name: &str, copies: usize) -> Placement {
        Placement::Instances {
            generator_ref: name.into(),
            transform: Default::default(),
            snap_to_terrain: true,
            solid: Default::default(),
            variants: Vec::new(),
            copies: (0..copies)
                .map(|n| crate::pds::InstanceCopy::at(n as f32 * 9.0, 0.0, 0.0))
                .collect(),
            line: None,
        }
    }

    /// Two houses somebody put beside the roll's five come along as two, under
    /// a name of their own, and from one world into the next.
    #[test]
    fn copies_more_in_a_set_come_along_alone() {
        let street = |copies: usize| {
            let mut world = rolled(1);
            let house = Generator::default_cuboid();
            world.generators.insert("houses".into(), house);
            world.placements.push(row("houses", 5));
            let blueprint = Blueprint::for_seed(1);
            world.grown = Some(GrownFrom::new(&blueprint, &world.placements));
            if let Some(Placement::Instances { copies: held, .. }) = world.placements.last_mut() {
                let more = (5..copies).map(|n| n as f32 * 9.0);
                held.extend(more.map(|x| crate::pds::InstanceCopy::at(x, 0.0, 0.0)));
            }
            world
        };
        let mut old = street(7);
        for _ in 0..2 {
            assert_eq!(owners_count(&old).things, Some(2));
            let kept = Kept::of(&old, OLD);
            assert_eq!(kept.count(), (2, 0));
            let mut new = street(5);
            assert_eq!(kept.lay(&mut new, NEW), (0, 0));
            let Some(Placement::Instances {
                generator_ref,
                copies,
                ..
            }) = new.placements.last()
            else {
                panic!("a set of their own");
            };
            assert_eq!(generator_ref, "houses_2");
            let across: Vec<i32> = copies.iter().map(|copy| copy.x_cm).collect();
            assert_eq!(across, [4500, 5400]);
            assert_eq!(new.placements.len(), 3, "the roll's own stay");
            old = new;
        }
    }

    /// What this build cannot read is told of and stays behind, and what is
    /// named as a square of Berlin's would not outlast one.
    #[test]
    fn odd_things_of_theirs() {
        let mut old = rolled(1);
        assert!(
            old.grown
                .as_ref()
                .unwrap()
                .blueprint()
                .unwrap()
                .berlin()
                .is_none()
        );
        old.placements.push(Placement::Unknown);
        put(&mut old, "kiez_swing", [4.0, 0.0, 4.0], true);
        let owners = owners_count(&old);
        assert_eq!((owners.things, owners.unread), (Some(1), 1));
        let mut new = rolled(2);
        assert_eq!(Kept::of(&old, OLD).lay(&mut new, NEW), (0, 0));
        assert_eq!(new.placements.len(), 2);
        assert_eq!(new.placements[1].generator_ref(), Some("swing"));
    }

    /// Two walks brought two different things by one name.
    #[test]
    fn what_came_later_does_not_take_a_name() {
        let mut first = rolled(1);
        put(&mut first, "bench", [4.0, 0.0, 4.0], true);
        let mut later = first.clone();
        let bench = later.generators.get_mut("bench").unwrap();
        bench.children.push(Generator::default_cuboid());
        let both = Kept::of(&first, OLD).and(Kept::of(&later, OLD));
        let mut new = rolled(2);
        both.lay(&mut new, NEW);
        assert_eq!(new.generators["bench"], first.generators["bench"]);
        assert_eq!(new.generators["bench_2"], later.generators["bench"]);
    }

    #[test]
    fn a_world_of_before_cannot_tell() {
        let mut old = rolled(1);
        put(&mut old, "bench", [4.0, 0.0, 4.0], true);
        old.grown = None;
        assert_eq!(owners_count(&old).things, None);
        assert_eq!(Kept::of(&old, OLD).count().0, 0);
    }

    #[test]
    fn a_full_world_says_what_it_left_out() {
        let mut old = rolled(1);
        for n in 0..3 {
            put(&mut old, "bench", [n as f32 * 3.0, 0.0, 4.0], true);
        }
        let mut new = rolled(2);
        while new.placements.len() < MAX_PLACEMENTS - 1 {
            put(&mut new, "lamp", [0.0; 3], true);
        }
        assert_eq!(Kept::of(&old, OLD).lay(&mut new, NEW), (2, 0));
        assert_eq!(new.placements.len(), MAX_PLACEMENTS);
    }
}
