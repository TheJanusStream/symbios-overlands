//! What a person can turn about a street building that stands in a world
//! (#2084): how many floors it has, whether there is a shop downstairs, and
//! which of its looks it wears.
//!
//! A building in a world is a grammar and nothing says whose. It is known
//! here by its rules, letter for letter - so a house whose rules somebody
//! has edited has no dials, for nobody has tried what they would do to it.
//! Every value offered is one that has been: the steps its kind is built at
//! ([`StreetKind::storeys`], [`StreetKind::trades`]) in its own look and in
//! every one of [`LOOKS`], less the ones that came out wrong ([`FAULTY`],
//! `tests::every_dial_draws_a_whole_house`).

use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::OnceLock;

use super::{StreetKind, StreetSpec};
use crate::catalogue::ENTRIES;
use crate::pds::{Fp, Generator, GeneratorKind, GrammarParams};

/// The grammar seeds "Another one like it" goes through.
pub(crate) const LOOKS: [u64; 8] = [1, 2, 3, 4, 5, 6, 7, 8];

/// The look a building has where its placement names none.
const OWN: u64 = 0;
const ALL: &[u64] = &[OWN, 1, 2, 3, 4, 5, 6, 7, 8];

/// What the checks find wrong on the Catalogue's own lots: a part that
/// touches nothing, two faces in one place, a leaf over the neighbour's
/// ground. A building, its floors, whether it trades, and in which looks.
/// Never offered, though from the street most of them look well enough. The
/// sweep below holds this list to the grammars both ways, so a grammar put
/// right takes its line out.
#[rustfmt::skip]
const FAULTY: &[(&str, u8, bool, &[u64])] = &[
    ("alien_organic_street_hall", 1, false, ALL),
    ("alien_organic_street_hall", 1, true, ALL),
    ("alien_organic_street_hall", 2, false, ALL),
    ("alien_organic_street_hall", 2, true, ALL),
    ("civic_campus_street_house", 6, false, &[6]),
    ("civic_campus_street_house", 7, true, &[6]),
    ("coastal_resort_street_house", 3, false, &[2, 5, 7]),
    ("coastal_resort_street_house", 3, true, &[2, 5, 7]),
    ("coastal_resort_street_house", 4, false, &[OWN, 1, 3, 4, 6, 8]),
    ("coastal_resort_street_house", 4, true, &[OWN, 1, 3, 4, 6, 8]),
    ("coastal_resort_street_house", 6, false, &[2, 5, 7]),
    ("coastal_resort_street_house", 6, true, &[2, 5, 7]),
    ("coastal_resort_street_house", 7, false, &[OWN, 1, 3, 4, 6, 8]),
    ("coastal_resort_street_house", 7, true, &[OWN, 1, 3, 4, 6, 8]),
    ("industrial_park_street_house", 3, false, &[1, 2]),
    ("industrial_park_street_house", 4, true, &[OWN, 3, 4, 5, 6, 7, 8]),
    ("industrial_park_street_house", 5, false, &[OWN, 3, 4, 5, 6, 7, 8]),
    ("industrial_park_street_house", 5, true, &[1, 2]),
    ("industrial_park_street_house", 6, false, &[1, 2]),
    ("industrial_park_street_house", 7, true, &[OWN, 3, 4, 5, 6, 7, 8]),
    ("post_apoc_street_house", 3, false, ALL),
    ("post_apoc_street_house", 3, true, ALL),
    ("post_apoc_street_house", 6, false, ALL),
    ("post_apoc_street_house", 6, true, ALL),
    ("steampunk_street_hall", 1, false, ALL),
    ("steampunk_street_hall", 1, true, ALL),
    ("suburban_street_detached", 1, false, &[1]),
    ("suburban_street_detached", 3, false, &[OWN, 2]),
    ("suburban_street_hall", 1, true, &[7]),
    ("suburban_street_low", 1, true, &[1, 7]),
    ("wild_west_street_detached", 1, false, ALL),
    ("wild_west_street_detached", 3, false, ALL),
];

const STOREYS: &str = "Storeys";
const TRADE: &str = "Trade";

/// A street building found in an item: whose rules it has, and what its
/// grammar declares, which a placement's own values take the place of.
#[derive(Clone, Copy)]
pub(crate) struct House {
    spec: &'static StreetSpec,
    storeys: u8,
    trade: bool,
}

impl House {
    /// The street building `item` is, if it is one as the catalogue draws it.
    pub fn in_item(item: &Generator) -> Option<Self> {
        let own = match &item.kind {
            GeneratorKind::Shape { grammar_source, .. } => Self::of_grammar(grammar_source),
            _ => None,
        };
        own.or_else(|| item.children.iter().find_map(Self::in_item))
    }

    fn of_grammar(source: &str) -> Option<Self> {
        let (declared, rules) = split(source)?;
        let spec = *specs_by_rules().get(&print_of(rules))?;
        let value = |name: &str| {
            declared
                .lines()
                .find_map(|line| line.strip_prefix(&format!("const {name} = ")))
                .and_then(|value| value.trim().parse::<u8>().ok())
        };
        Some(Self {
            spec,
            storeys: value(STOREYS)?,
            trade: value(TRADE)? != 0,
        })
    }

    pub fn kind(self) -> StreetKind {
        self.spec.kind
    }

    /// Whether it is known to come out right with these floors, with or
    /// without a shop, in the look `seed` draws. In a look nobody has tried,
    /// only where every tried one does.
    fn holds(self, storeys: u8, trade: bool, seed: Option<u64>) -> bool {
        if seed.is_none() && storeys == self.storeys && trade == self.trade {
            // As the Catalogue has it: there is always a way back.
            return true;
        }
        let look = seed.unwrap_or(OWN);
        !FAULTY.iter().any(|(slug, floors, trades, looks)| {
            *slug == self.spec.slug
                && *floors == storeys
                && *trades == trade
                && (looks.contains(&look) || !ALL.contains(&look))
        })
    }

    /// The numbers of floors to offer beside the one it has, that one
    /// included.
    pub fn floors(self, values: &GrammarParams, seed: Option<u64>) -> Vec<u8> {
        let (now, trade) = (self.storeys(values), self.trades(values));
        self.kind()
            .storeys()
            .iter()
            .copied()
            .filter(|&storeys| storeys == now || self.holds(storeys, trade, seed))
            .collect()
    }

    /// Whether its ground floor can become a shop, or stop being one.
    pub fn may_turn_trade(self, values: &GrammarParams, seed: Option<u64>) -> bool {
        self.kind().trades() && self.holds(self.storeys(values), !self.trades(values), seed)
    }

    /// The look after the one `seed` draws, if there is another.
    pub fn next_look(self, values: &GrammarParams, seed: Option<u64>) -> Option<u64> {
        let (storeys, trade) = (self.storeys(values), self.trades(values));
        let after = seed
            .and_then(|seed| LOOKS.iter().position(|look| *look == seed))
            .map_or(0, |at| at + 1);
        (0..LOOKS.len())
            .map(|step| LOOKS[(after + step) % LOOKS.len()])
            .find(|&look| Some(look) != seed && self.holds(storeys, trade, Some(look)))
    }

    /// How many floors it stands with under a placement's `values`.
    pub fn storeys(self, values: &GrammarParams) -> u8 {
        values
            .0
            .get(STOREYS)
            .map_or(self.storeys, |value| value.0.round() as u8)
    }

    /// Whether its ground floor trades under a placement's `values`.
    pub fn trades(self, values: &GrammarParams) -> bool {
        values
            .0
            .get(TRADE)
            .map_or(self.trade, |value| value.0 != 0.0)
    }

    pub fn set_storeys(self, values: &mut GrammarParams, storeys: u8) {
        set(values, STOREYS, storeys, self.storeys);
    }

    pub fn set_trades(self, values: &mut GrammarParams, trades: bool) {
        set(values, TRADE, trades.into(), self.trade.into());
    }
}

/// Give `values` the value `to` under `name`, or none where the grammar says
/// as much itself.
fn set(values: &mut GrammarParams, name: &str, to: u8, declared: u8) {
    if to == declared {
        values.0.remove(name);
    } else {
        values.0.insert(name.to_owned(), Fp(f32::from(to)));
    }
}

/// A street grammar as what its fit declares and the rules that read it.
fn split(source: &str) -> Option<(&str, &str)> {
    if !source.starts_with("const Storeys = ") {
        return None;
    }
    let last = source.find("\nconst FloorH = ")? + 1;
    let end = last + source[last..].find('\n')?;
    Some((&source[..end], &source[end + 1..]))
}

fn print_of(rules: &str) -> u64 {
    let mut hasher = DefaultHasher::new();
    rules.hash(&mut hasher);
    hasher.finish()
}

/// The building each street grammar in the catalogue draws, by its rules - in both the ways one is built, on a lot of its own and on one
/// sized by its values. Made when a grammar is first asked about.
fn specs_by_rules() -> &'static HashMap<u64, &'static StreetSpec> {
    static SPECS: OnceLock<HashMap<u64, &'static StreetSpec>> = OnceLock::new();
    SPECS.get_or_init(|| {
        let specs = ENTRIES.iter().filter_map(|entry| entry.street());
        specs
            .flat_map(|spec: &'static StreetSpec| {
                [false, true].map(|by_values| {
                    let source = spec.source(spec.kind.default_fit(), spec.rules, by_values);
                    split(&source).map(|(_, rules)| (print_of(rules), spec))
                })
            })
            .flatten()
            .collect()
    })
}

#[cfg(test)]
mod tests {
    use super::super::check::{conventions, whole};
    use super::super::{StreetFit, StreetSpec};
    use super::*;

    fn specs() -> impl Iterator<Item = &'static StreetSpec> {
        ENTRIES.iter().filter_map(|entry| entry.street())
    }

    /// Every street building of the catalogue is known again once it stands
    /// in a world, however it was built, with what it was built with.
    #[test]
    fn a_street_building_in_a_world_is_known() {
        for spec in specs() {
            let fit = spec.kind.default_fit();
            for mut item in [spec.build(fit), spec.generator()] {
                crate::pds::sanitize_generator(&mut item);
                let house = House::in_item(&item).unwrap_or_else(|| panic!("{}", spec.slug));
                let none = GrammarParams::default();
                assert_eq!(house.spec.slug, spec.slug, "{}", spec.slug);
                assert_eq!(house.storeys(&none), fit.storeys, "{}", spec.slug);
                assert_eq!(house.trades(&none), fit.trade, "{}", spec.slug);
            }
        }
    }

    /// Somebody's own rules have no dials, and neither has anything else.
    #[test]
    fn an_edited_house_has_no_dials() {
        let spec = specs().next().expect("a street building");
        let mut item = spec.generator();
        let GeneratorKind::Shape { grammar_source, .. } = &mut item.children[0].kind else {
            panic!("a Shape body");
        };
        grammar_source.push_str("\nMine --> I(\"Wall\")");
        assert!(House::in_item(&item).is_none());
        let bench = crate::catalogue::by_slug("bench").expect("bench").build("");
        assert!(House::in_item(&bench).is_none());
    }

    /// A dial turned back leaves the placement as it was found.
    #[test]
    fn a_dial_turned_back_leaves_nothing_behind() {
        let spec = specs()
            .find(|spec| spec.kind == StreetKind::House)
            .expect("a street house");
        let house = House::in_item(&spec.generator()).expect("known");
        let mut values = GrammarParams::default();
        house.set_storeys(&mut values, 7);
        house.set_trades(&mut values, !house.trades(&GrammarParams::default()));
        assert_eq!(house.storeys(&values), 7);
        assert_eq!(values.0.len(), 2);
        house.set_storeys(&mut values, spec.kind.default_fit().storeys);
        house.set_trades(&mut values, spec.kind.default_fit().trade);
        assert!(values.is_empty());
    }

    fn house(slug: &str) -> House {
        let spec = specs().find(|spec| spec.slug == slug).expect(slug);
        House::in_item(&spec.generator()).expect("known")
    }

    #[test]
    fn another_one_goes_through_every_look_and_begins_again() {
        let (house, values) = (house("medieval_street_house"), GrammarParams::default());
        let mut seed = Some(0xDEAD);
        let mut seen = Vec::new();
        for _ in LOOKS {
            seed = house.next_look(&values, seed);
            seen.extend(seed);
        }
        assert_eq!(seen, LOOKS);
        assert_eq!(house.next_look(&values, seed), Some(LOOKS[0]));
    }

    /// Turning any dial from anywhere never ends in a house known to come
    /// out wrong, but for the one the Catalogue itself has.
    #[test]
    fn no_dial_leads_to_a_faulty_house() {
        for (slug, ..) in FAULTY {
            let house = house(slug);
            for seed in [None].into_iter().chain(LOOKS.map(Some)) {
                for &storeys in house.kind().storeys() {
                    for trade in [false, true] {
                        let mut values = GrammarParams::default();
                        house.set_storeys(&mut values, storeys);
                        house.set_trades(&mut values, trade);
                        for floors in house.floors(&values, seed) {
                            assert!(floors == storeys || house.holds(floors, trade, seed));
                        }
                        if let Some(look) = house.next_look(&values, seed) {
                            assert!(house.holds(storeys, trade, Some(look)), "{slug} {look}");
                            assert_ne!(Some(look), seed);
                        }
                    }
                }
            }
        }
        // A trim of a resort house of three floors touches nothing in look 2,
        // and in a look nobody tried nobody knows.
        let resort = house("coastal_resort_street_house");
        let values = GrammarParams::default();
        assert!(!resort.floors(&values, Some(2)).contains(&3));
        assert!(resort.floors(&values, Some(1)).contains(&3));
        assert_eq!(resort.floors(&values, Some(0xDEAD)), [5]);
        // And one with nothing to choose from has no such button.
        let organic = house("alien_organic_street_hall");
        assert_eq!(organic.next_look(&values, None), None);
        assert_eq!(organic.floors(&values, None), [1]);
        assert!(!organic.may_turn_trade(&values, None));
    }

    /// A fault somebody could see: not a patch of two faces smaller than a
    /// hand and a half, of which the shipped houses have some.
    fn can_be_seen(problem: &str) -> bool {
        problem
            .strip_prefix("faces drawn in one place: ")
            .and_then(|rest| rest.split_once(" m2"))
            .and_then(|(area, _)| area.parse::<f32>().ok())
            .is_none_or(|area| area >= 0.05)
    }

    /// Every dial of every street building in every look, on the lot the
    /// catalogue builds it on: the conventions kept, nothing floating and no
    /// two faces in one place, but where [`FAULTY`] says so. Fired by hand,
    /// as the other sweeps are.
    #[test]
    #[ignore = "a sweep of every dial: fire by hand after a street grammar changes"]
    fn every_dial_draws_a_whole_house() {
        let mut faults = Vec::new();
        let mut tried = 0;
        for spec in specs() {
            let lot = spec.kind.default_fit();
            for &storeys in spec.kind.storeys() {
                for trade in [false, true] {
                    if trade && !spec.kind.trades() {
                        continue;
                    }
                    let fit = StreetFit::new(lot.frontage, lot.depth, storeys, trade);
                    for &look in ALL {
                        tried += 1;
                        let seed = (look != OWN).then_some(look);
                        let mut problems = conventions(spec, spec.rules, fit, seed);
                        problems.extend(whole(spec, spec.rules, fit, seed));
                        problems.retain(|problem| can_be_seen(problem));
                        let listed = FAULTY.iter().any(|(slug, floors, trades, looks)| {
                            (*slug, *floors, *trades) == (spec.slug, storeys, trade)
                                && looks.contains(&look)
                        });
                        if listed && problems.is_empty() {
                            faults.push(format!(
                                "{} at {fit:?}, look {look}: listed as faulty, and is not",
                                spec.slug
                            ));
                        }
                        if !listed && !problems.is_empty() {
                            faults.push(format!(
                                "{} at {fit:?}, look {look}:\n  {}",
                                spec.slug,
                                problems.join("\n  ")
                            ));
                        }
                    }
                }
            }
        }
        println!("{tried} houses tried");
        assert!(
            faults.is_empty(),
            "{} of {tried} fail:\n{}",
            faults.len(),
            faults.join("\n")
        );
    }
}
