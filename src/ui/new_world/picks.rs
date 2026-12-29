//! What a person has chosen of a new world, line by line, and what a roll
//! and a change make of it.

use geodata::berlin::Borough;

use crate::seeded::{
    Aspect, BiomeArchetype, Blueprint, Game, Hold, Holds, LandKind, PlaceKind, Quarter, Recipe,
    ThemeArchetype, scene::theme_biomes,
};
use crate::ui::rolling::Dice;
use crate::ui::rolling::lines::{Choice, Lock};
use crate::worlds::{Light, light};

/// How many worlds have one square of Berlin among them, where one may be.
const A_DOZEN: usize = 12;

/// A line of the window, but for the sliders.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Part {
    Ground,
    Borough,
    Land,
    Place,
    Style,
    Climate,
    Sky,
    Life,
    Game,
}

impl Part {
    /// Whether a lock can keep its kind and have it laid out anew.
    pub fn has_kinds(self) -> bool {
        matches!(
            self,
            Self::Borough | Self::Land | Self::Place | Self::Climate | Self::Game
        )
    }

    /// The lines of a world on its own ground, and of one in Berlin.
    pub const OWN: [Self; 8] = [
        Self::Ground,
        Self::Land,
        Self::Place,
        Self::Style,
        Self::Climate,
        Self::Sky,
        Self::Life,
        Self::Game,
    ];
    pub const BERLIN: [Self; 3] = [Self::Ground, Self::Borough, Self::Style];

    pub fn name(self) -> &'static str {
        match self {
            Self::Ground => "Ground",
            Self::Borough => "Borough",
            Self::Land => "Land",
            Self::Place => "Place",
            Self::Style => "Style",
            Self::Climate => "Climate",
            Self::Sky => "Sky",
            Self::Life => "Life",
            Self::Game => "Game",
        }
    }
}

/// One thing a line can be.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Pick {
    Own,
    Berlin,
    Borough(Borough),
    Land(LandKind),
    Place(PlaceKind),
    Style(ThemeArchetype),
    Climate(BiomeArchetype),
    Sky(Light),
    Game(Game),
}

/// What a roll keeps, and what the window goes back to when the ground is
/// changed over and back.
#[derive(Clone, Debug)]
pub(super) struct Picks {
    /// Whether a roll keeps to the ground there is, own or Berlin's.
    pub ground: bool,
    /// The lines of an own ground; the style is Berlin's as well.
    pub holds: Holds,
    pub borough: Hold,
    /// The last world on its own ground that was picked, and the last one in
    /// Berlin.
    own: Recipe,
    quarter: Quarter,
}

impl From<Hold> for Lock {
    fn from(hold: Hold) -> Self {
        match hold {
            Hold::Roll => Self::Open,
            Hold::Kind => Self::Kind,
            Hold::Exact => Self::Exact,
        }
    }
}

impl From<Lock> for Hold {
    fn from(lock: Lock) -> Self {
        match lock {
            Lock::Open => Self::Roll,
            Lock::Kind => Self::Kind,
            Lock::Exact => Self::Exact,
        }
    }
}

const ALL_HELD: Holds = Holds {
    land: Hold::Exact,
    place: Hold::Exact,
    climate: Hold::Exact,
    theme: true,
    sky: true,
    life: true,
    game: Hold::Exact,
    sliders: [true; 5],
};

impl Picks {
    pub fn new(made: &Blueprint) -> Self {
        let seed = made.seed();
        let mut picks = Self {
            ground: false,
            holds: Holds::default(),
            borough: Hold::Roll,
            own: Recipe::for_seed(seed),
            quarter: Quarter::drawn(seed, None),
        };
        picks.look_at(made);
        picks
    }

    /// `made` is picked: it is what rolls and changes go out from.
    pub fn look_at(&mut self, made: &Blueprint) {
        match made {
            Blueprint::Own(recipe) => self.own = *recipe,
            Blueprint::Berlin(quarter) => self.quarter = *quarter,
        }
    }

    pub fn lock(&self, part: Part) -> Lock {
        let two = |held: bool| if held { Lock::Exact } else { Lock::Open };
        match part {
            Part::Ground => two(self.ground),
            Part::Borough => self.borough.into(),
            Part::Land => self.holds.land.into(),
            Part::Place => self.holds.place.into(),
            Part::Climate => self.holds.climate.into(),
            Part::Style => two(self.holds.theme),
            Part::Sky => two(self.holds.sky),
            Part::Life => two(self.holds.life),
            Part::Game => self.holds.game.into(),
        }
    }

    pub fn set_lock(&mut self, part: Part, lock: Lock) {
        let held = lock != Lock::Open;
        match part {
            Part::Ground => self.ground = held,
            Part::Borough => self.borough = lock.into(),
            Part::Land => self.holds.land = lock.into(),
            Part::Place => self.holds.place = lock.into(),
            Part::Climate => self.holds.climate = lock.into(),
            Part::Style => self.holds.theme = held,
            Part::Sky => self.holds.sky = held,
            Part::Life => self.holds.life = held,
            Part::Game => self.holds.game = lock.into(),
        }
    }

    /// A line that was chosen stays from then on: its kind, where a lock can
    /// keep that.
    fn keep(&mut self, part: Part) {
        if self.lock(part) == Lock::Open {
            self.set_lock(
                part,
                if part.has_kinds() {
                    Lock::Kind
                } else {
                    Lock::Exact
                },
            );
        }
    }

    pub fn anything_locked(&self) -> bool {
        self.ground || self.borough != Hold::Roll || self.holds != Holds::default()
    }

    pub fn unlock_all(&mut self) {
        self.ground = false;
        self.borough = Hold::Roll;
        self.holds = Holds::default();
    }

    /// Whether a line of an own ground alone is locked.
    fn own_is_locked(&self) -> bool {
        let of_both = Holds {
            theme: self.holds.theme,
            ..Holds::default()
        };
        self.holds != of_both
    }

    /// Whether a roll from `made` would show the same again.
    pub fn nothing_to_roll(&self, made: &Blueprint) -> bool {
        match made {
            Blueprint::Own(_) => self.holds == ALL_HELD,
            Blueprint::Berlin(_) => {
                (self.ground || self.borough != Hold::Roll)
                    && self.borough == Hold::Exact
                    && self.holds.theme
            }
        }
    }

    /// `count` new worlds: `made` with what is locked, and with `alike` all
    /// that can be said of it in words.
    pub fn roll(
        &self,
        made: &Blueprint,
        alike: bool,
        count: usize,
        dice: &mut Dice,
    ) -> Vec<Blueprint> {
        self.more(made, alike, &[], count, dice)
    }

    /// [`Self::roll`], beside those that are `there` already.
    ///
    /// With the ground open one in a dozen may be a square of Berlin, as one
    /// unsaved world in four is; more would be so many maps of one city. The
    /// others are drawn apart: of a few draws the one that shares the least
    /// with those before it.
    pub fn more(
        &self,
        made: &Blueprint,
        alike: bool,
        there: &[Blueprint],
        count: usize,
        dice: &mut Dice,
    ) -> Vec<Blueprint> {
        let mut holds = self.holds;
        let mut borough = self.borough;
        if alike {
            let kind = |hold: Hold| {
                if hold == Hold::Exact {
                    hold
                } else {
                    Hold::Kind
                }
            };
            holds = Holds {
                land: kind(holds.land),
                place: kind(holds.place),
                climate: kind(holds.climate),
                game: kind(holds.game),
                sky: holds.sky,
                life: holds.life,
                ..Holds::KINDS
            };
            borough = kind(borough);
        }
        let in_berlin = made.berlin().is_some();
        let keeps_ground = self.ground || alike;
        let all_berlin = in_berlin && (keeps_ground || borough != Hold::Roll);
        let no_berlin = !in_berlin && keeps_ground || self.own_is_locked();
        let mut rolled = there.to_vec();
        while rolled.len() < there.len() + count {
            let seed = dice.next();
            let met = rolled.iter().filter(|one| one.berlin().is_some()).count();
            let may = !no_berlin && met <= rolled.len() / A_DOZEN;
            let berlin = all_berlin || may && Blueprint::for_seed(seed).berlin().is_some();
            rolled.push(if berlin {
                Blueprint::Berlin(self.quarter_from(seed, borough, holds.theme))
            } else {
                let mut draws = (0..10).map(|n| {
                    self.own
                        .rolled(if n == 0 { seed } else { dice.next() }, &holds)
                });
                let shared = |recipe: &Recipe| -> usize {
                    let own = rolled.iter().filter_map(|one| match one {
                        Blueprint::Own(other) => Some(other),
                        Blueprint::Berlin(_) => None,
                    });
                    own.map(|other| {
                        usize::from(other.land == recipe.land)
                            + usize::from(other.theme == recipe.theme)
                            + usize::from(other.place == recipe.place)
                    })
                    .sum()
                };
                let mut best = draws.next().expect("ten draws");
                for draw in draws {
                    if shared(&best) == 0 {
                        break;
                    }
                    if shared(&draw) < shared(&best) {
                        best = draw;
                    }
                }
                Blueprint::Own(best)
            });
        }
        rolled.split_off(there.len())
    }

    /// The quarter there is, drawn from `seed` but for what is kept of it.
    fn quarter_from(&self, seed: u64, borough: Hold, theme: bool) -> Quarter {
        let square = self.quarter.square;
        let quarter = match borough {
            Hold::Exact => Quarter { seed, square },
            Hold::Kind => Quarter::drawn(seed, self.quarter.borough()),
            Hold::Roll => Quarter::drawn(seed, None),
        };
        if theme {
            quarter.dressed(self.quarter.scene().theme)
        } else {
            quarter
        }
    }

    /// `made` with `part` alone rolled: another kind of it that goes with
    /// the rest, or the same kind laid out anew where that is locked.
    pub fn reroll(&self, part: Part, made: &Blueprint, dice: &mut Dice) -> Blueprint {
        let seed = dice.next();
        match (made, part) {
            (Blueprint::Berlin(quarter), Part::Borough) => {
                let within = quarter.borough().filter(|_| self.borough == Hold::Kind);
                let mut next = Quarter::drawn(seed, within);
                next.seed = quarter.seed;
                Blueprint::Berlin(next)
            }
            (Blueprint::Berlin(quarter), Part::Style) => {
                let mut next = *quarter;
                while next.scene().theme == quarter.scene().theme {
                    next.seed = dice.next();
                }
                Blueprint::Berlin(next)
            }
            (Blueprint::Own(recipe), _) => Blueprint::Own(self.reroll_own(part, recipe, dice)),
            _ => *made,
        }
    }

    fn reroll_own(&self, part: Part, recipe: &Recipe, dice: &mut Dice) -> Recipe {
        let seed = dice.next();
        let aspect = match part {
            Part::Land => Aspect::Land,
            Part::Place => Aspect::Place,
            Part::Climate => Aspect::Climate,
            Part::Sky => return other_light(recipe, seed, dice),
            Part::Life => return recipe.redrawn(Aspect::Life, seed),
            Part::Game => Aspect::Game,
            Part::Style => return self.another(recipe, |draw| Pick::Style(draw.theme), dice),
            Part::Ground | Part::Borough => return *recipe,
        };
        let kind_kept = self.lock(part) == Lock::Kind;
        let next = match part {
            _ if kind_kept => *recipe,
            Part::Land => self.another(recipe, |draw| Pick::Land(draw.land), dice),
            Part::Place => self.another(recipe, |draw| Pick::Place(draw.place), dice),
            Part::Game => self.another(recipe, |draw| Pick::Game(draw.game), dice),
            _ => self.another(recipe, |draw| Pick::Climate(draw.biome), dice),
        };
        next.redrawn(aspect, seed)
    }

    /// `recipe` with another of what `kind` reads from a fresh draw, one that
    /// needs nothing else of it to change - or as it is, where there is none.
    fn another(&self, recipe: &Recipe, kind: impl Fn(&Recipe) -> Pick, dice: &mut Dice) -> Recipe {
        for _ in 0..400 {
            let changed = put(recipe, kind(&Recipe::for_seed(dice.next())));
            if changed != *recipe && clash(&changed).is_empty() {
                return changed;
            }
        }
        *recipe
    }

    /// What `part` of `made` can be, what goes with the rest first.
    pub fn options(&self, part: Part, made: &Blueprint) -> Vec<(Pick, Choice)> {
        let recipe = match (made, part) {
            (_, Part::Ground) => {
                return vec![
                    (Pick::Own, Choice::plain(OWN_GROUND)),
                    (Pick::Berlin, Choice::plain(BERLIN_GROUND)),
                ];
            }
            (_, Part::Borough) => {
                let all = Borough::ALL.into_iter();
                return all
                    .map(|borough| (Pick::Borough(borough), Choice::plain(borough.name())))
                    .collect();
            }
            (Blueprint::Berlin(_), _) => {
                return by_name(ThemeArchetype::ALL.map(Pick::Style).to_vec());
            }
            (Blueprint::Own(recipe), _) => recipe,
        };
        let picks = match part {
            Part::Land => LandKind::ALL.map(Pick::Land).to_vec(),
            Part::Place => PlaceKind::ALL.map(Pick::Place).to_vec(),
            Part::Style => ThemeArchetype::ALL.map(Pick::Style).to_vec(),
            Part::Climate => BiomeArchetype::ALL.map(Pick::Climate).to_vec(),
            Part::Sky => return light_choices(),
            Part::Game => return game_choices(),
            Part::Life | Part::Ground | Part::Borough => vec![],
        };
        let mut options = by_name(picks);
        for (pick, choice) in &mut options {
            self.say_what_changes(recipe, part, *pick, choice);
        }
        // What can be had for nothing, what costs another line, what cannot.
        options.sort_by_key(|(_, choice)| (choice.blocked, choice.note.is_some()));
        options
    }

    /// Say in `choice` what choosing `pick` would do to the other lines, and
    /// where one of those is locked that it cannot be had.
    fn say_what_changes(&self, recipe: &Recipe, part: Part, pick: Pick, choice: &mut Choice) {
        let changed = put(recipe, pick);
        let direct = clash(&changed);
        if direct.is_empty() {
            if let Pick::Climate(biome) = pick
                && !theme_biomes(recipe.theme).contains(&biome)
            {
                choice.note = Some(format!("Strange for {}", recipe.theme.label()));
            }
            return;
        }
        let free = |other: &Part| self.lock(*other) == Lock::Open;
        let others: Vec<Part> = direct.into_iter().filter(|other| *other != part).collect();
        let fitted = self.fitted(changed, part);
        if let Some(fitted) = fitted.filter(|_| others.iter().any(free)) {
            let moved = [
                (Part::Land, fitted.land != recipe.land),
                (Part::Place, fitted.place != recipe.place),
                (Part::Style, fitted.theme != recipe.theme),
                (Part::Climate, fitted.biome != recipe.biome),
            ];
            let moved: Vec<&str> = moved
                .iter()
                .filter(|(other, moved)| *moved && *other != part)
                .map(|(other, _)| other.name())
                .collect();
            choice.note = Some(format!(
                "Changes {} too",
                moved.join(" and ").to_lowercase()
            ));
        } else {
            choice.blocked = true;
            choice.note = Some(why_not(&changed, part));
        }
    }

    /// `changed`, whose `part` was just chosen, with the open lines that do
    /// not go with it drawn anew; `None` if only locked ones could give way.
    fn fitted(&self, changed: Recipe, part: Part) -> Option<Recipe> {
        let mut gives = Vec::new();
        let mut fitted = changed;
        loop {
            let clashing = clash(&fitted);
            if clashing.is_empty() {
                return Some(fitted);
            }
            let next = clashing
                .into_iter()
                .chain([Part::Place, Part::Climate, Part::Land, Part::Style])
                .find(|other| {
                    *other != part && !gives.contains(other) && self.lock(*other) == Lock::Open
                })?;
            gives.push(next);
            let gives = |other: Part| gives.contains(&other);
            let hold = |other: Part| {
                if gives(other) {
                    Hold::Roll
                } else {
                    Hold::Exact
                }
            };
            let holds = Holds {
                land: hold(Part::Land),
                place: hold(Part::Place),
                climate: hold(Part::Climate),
                theme: !gives(Part::Style),
                ..ALL_HELD
            };
            fitted = changed.rolled(changed.seed, &holds);
        }
    }

    /// `made` with `pick` chosen, and its line locked from then on.
    pub fn choose(&mut self, pick: Pick, made: &Blueprint, dice: &mut Dice) -> Blueprint {
        let (part, next) = match (pick, made) {
            // The style is a line of both, and stays.
            (Pick::Own, _) => {
                let styled = put(&self.own, Pick::Style(made.scene().theme));
                let styled = self.fitted(styled, Part::Style).unwrap_or(styled);
                let own = if self.holds.theme { styled } else { self.own };
                (Part::Ground, Blueprint::Own(own))
            }
            (Pick::Berlin, Blueprint::Own(recipe)) => {
                let dressed = self.quarter.dressed(recipe.theme);
                (Part::Ground, Blueprint::Berlin(dressed))
            }
            (Pick::Borough(borough), Blueprint::Berlin(quarter)) => {
                let mut next = Quarter::drawn(dice.next(), Some(borough));
                next.seed = quarter.seed;
                (Part::Borough, Blueprint::Berlin(next))
            }
            (Pick::Style(theme), Blueprint::Berlin(quarter)) => {
                (Part::Style, Blueprint::Berlin(quarter.dressed(theme)))
            }
            (Pick::Sky(wanted), Blueprint::Own(recipe)) => {
                let met = (0..1_000)
                    .map(|_| recipe.redrawn(Aspect::Sky, dice.next()))
                    .find(|recipe| light(recipe) == wanted);
                (Part::Sky, Blueprint::Own(met.unwrap_or(*recipe)))
            }
            (_, Blueprint::Own(recipe)) => {
                let part = match pick {
                    Pick::Land(_) => Part::Land,
                    Pick::Place(_) => Part::Place,
                    Pick::Style(_) => Part::Style,
                    Pick::Game(_) => Part::Game,
                    _ => Part::Climate,
                };
                let changed = put(recipe, pick);
                let fitted = self.fitted(changed, part).unwrap_or(changed);
                (part, Blueprint::Own(fitted))
            }
            _ => return *made,
        };
        self.keep(part);
        next
    }
}

pub(super) const OWN_GROUND: &str = "Its own land";
pub(super) const BERLIN_GROUND: &str = "Real Berlin";

/// What `part` of `made` is, as its line reads.
pub(super) fn value(part: Part, made: &Blueprint) -> &'static str {
    match (part, made) {
        (Part::Ground, Blueprint::Own(_)) => OWN_GROUND,
        (Part::Ground, Blueprint::Berlin(_)) => BERLIN_GROUND,
        (Part::Borough, Blueprint::Berlin(quarter)) => {
            quarter.borough().map_or("At its edge", Borough::name)
        }
        (Part::Style, _) => made.scene().theme.label(),
        (Part::Land, Blueprint::Own(recipe)) => recipe.land.label(),
        (Part::Place, Blueprint::Own(recipe)) => recipe.place.label(),
        (Part::Climate, Blueprint::Own(recipe)) => recipe.biome.label(),
        (Part::Sky, Blueprint::Own(recipe)) => light(recipe).label(),
        (Part::Life, Blueprint::Own(_)) => "Sounds and motion",
        (Part::Game, Blueprint::Own(recipe)) => recipe.game.label(),
        _ => "",
    }
}

/// Which of the picks `part` of `made` is.
pub(super) fn is_picked(pick: Pick, made: &Blueprint) -> bool {
    match (pick, made) {
        (Pick::Own, Blueprint::Own(_)) | (Pick::Berlin, Blueprint::Berlin(_)) => true,
        (Pick::Borough(borough), Blueprint::Berlin(quarter)) => quarter.borough() == Some(borough),
        (Pick::Style(theme), _) => made.scene().theme == theme,
        (Pick::Land(land), Blueprint::Own(recipe)) => recipe.land == land,
        (Pick::Place(place), Blueprint::Own(recipe)) => recipe.place == place,
        (Pick::Climate(biome), Blueprint::Own(recipe)) => recipe.biome == biome,
        (Pick::Sky(wanted), Blueprint::Own(recipe)) => light(recipe) == wanted,
        (Pick::Game(game), Blueprint::Own(recipe)) => recipe.game == game,
        _ => false,
    }
}

fn by_name(picks: Vec<Pick>) -> Vec<(Pick, Choice)> {
    let label = |pick: Pick| match pick {
        Pick::Land(land) => land.label(),
        Pick::Place(place) => place.label(),
        Pick::Style(theme) => theme.label(),
        Pick::Climate(biome) => biome.label(),
        _ => "",
    };
    let mut choices: Vec<_> = picks
        .into_iter()
        .map(|pick| (pick, Choice::plain(label(pick))))
        .collect();
    choices.sort_by(|a, b| a.1.label.cmp(&b.1.label));
    choices
}

/// `recipe` with another sky, in another light than it had: a die that shows
/// what lay there before looks like one that did nothing.
fn other_light(recipe: &Recipe, seed: u64, dice: &mut Dice) -> Recipe {
    let mut next = recipe.redrawn(Aspect::Sky, seed);
    for _ in 0..40 {
        if light(&next) != light(recipe) {
            break;
        }
        next = recipe.redrawn(Aspect::Sky, dice.next());
    }
    next
}

fn light_choices() -> Vec<(Pick, Choice)> {
    let all = Light::ALL.into_iter();
    all.map(|light| (Pick::Sky(light), Choice::plain(light.label())))
        .collect()
}

/// Every game there is, none first.
fn game_choices() -> Vec<(Pick, Choice)> {
    let all = Game::ALL.into_iter();
    all.map(|game| (Pick::Game(game), Choice::plain(game.label())))
        .collect()
}

/// `recipe` with `pick` in it and nothing else changed.
fn put(recipe: &Recipe, pick: Pick) -> Recipe {
    let mut recipe = *recipe;
    match pick {
        Pick::Land(land) => recipe.land = land,
        Pick::Place(place) => recipe.place = place,
        Pick::Style(theme) => recipe.theme = theme,
        Pick::Climate(biome) => recipe.biome = biome,
        Pick::Game(game) => recipe.game = game,
        Pick::Own | Pick::Berlin | Pick::Borough(_) | Pick::Sky(_) => {}
    }
    recipe
}

/// The place finds no ground on this land, whoever builds it.
fn no_ground(recipe: &Recipe) -> bool {
    let mut themes = ThemeArchetype::ALL.into_iter();
    themes.all(|theme| recipe.place.suits(theme, recipe.land) == 0)
}

/// The lines of `recipe` that cannot be together; none where all can.
fn clash(recipe: &Recipe) -> Vec<Part> {
    let mut parts = Vec::new();
    if recipe.place.suits(recipe.theme, recipe.land) == 0 {
        let other = if no_ground(recipe) {
            Part::Land
        } else {
            Part::Style
        };
        parts.extend([Part::Place, other]);
    }
    if !recipe.land.knows(recipe.biome) {
        parts.extend([Part::Climate, Part::Land]);
    }
    parts.dedup();
    parts
}

/// Why `part` of `recipe` cannot be what it is while the rest is locked.
fn why_not(recipe: &Recipe, part: Part) -> String {
    let (land, place) = (recipe.land.label(), recipe.place.label());
    let (style, climate) = (recipe.theme.label(), recipe.biome.label());
    let place_clashes = recipe.place.suits(recipe.theme, recipe.land) == 0;
    let locked = match part {
        Part::Land if place_clashes => place,
        Part::Land => climate,
        Part::Place if no_ground(recipe) => land,
        Part::Place => style,
        Part::Style => place,
        _ => land,
    };
    format!("Not with {locked}, which is locked")
}

#[cfg(test)]
mod tests {
    use super::super::TILES;
    use super::*;

    fn own(blueprint: &Blueprint) -> Recipe {
        match blueprint {
            Blueprint::Own(recipe) => *recipe,
            Blueprint::Berlin(_) => panic!("a world on its own ground"),
        }
    }

    fn some_recipes() -> impl Iterator<Item = Recipe> {
        (0..60).map(Recipe::for_seed)
    }

    /// What every drop-down offers can be had: choosing it gives a world
    /// whose lines go together, with the pick in it, what is locked as it
    /// was, and no line changed that its note does not name.
    #[test]
    fn whatever_is_offered_can_be_chosen() {
        let mut dice = Dice::shaken(1.0, 7);
        let parts = [Part::Land, Part::Place, Part::Style, Part::Climate];
        for recipe in some_recipes() {
            let made = Blueprint::Own(recipe);
            for part in parts {
                for locked in [
                    None,
                    Some(Part::Place),
                    Some(Part::Land),
                    Some(Part::Climate),
                ] {
                    let mut picks = Picks::new(&made);
                    if let Some(locked) = locked.filter(|locked| *locked != part) {
                        picks.set_lock(locked, Lock::Kind);
                    }
                    let options = picks.options(part, &made);
                    assert!(options.iter().any(|(_, choice)| !choice.blocked));
                    for (pick, choice) in options {
                        assert!(!choice.blocked || choice.note.is_some());
                        if choice.blocked {
                            assert!(locked.is_some(), "{recipe:?} {pick:?}");
                            continue;
                        }
                        let next = own(&picks.clone().choose(pick, &made, &mut dice));
                        assert!(is_picked(pick, &Blueprint::Own(next)), "{pick:?}");
                        assert!(clash(&next).is_empty(), "{recipe:?} {pick:?} {next:?}");
                        let note = choice.note.unwrap_or_default();
                        for (other, moved) in [
                            (Part::Land, next.land != recipe.land),
                            (Part::Place, next.place != recipe.place),
                            (Part::Style, next.theme != recipe.theme),
                            (Part::Climate, next.biome != recipe.biome),
                        ] {
                            if other == part || !moved {
                                continue;
                            }
                            assert_ne!(Some(other), locked, "{recipe:?} {pick:?}");
                            assert!(note.contains(&other.name().to_lowercase()), "{note}");
                        }
                        assert_eq!(next.sliders, recipe.sliders);
                    }
                }
            }
        }
    }

    /// A line that is chosen is kept by the next roll, and each die changes
    /// its own line and no other.
    #[test]
    fn a_choice_locks_and_a_die_rolls_one_line() {
        let mut dice = Dice::shaken(2.0, 7);
        for recipe in some_recipes().take(20) {
            let made = Blueprint::Own(recipe);
            let mut picks = Picks::new(&made);
            let harbour = picks.choose(Pick::Land(LandKind::Harbour), &made, &mut dice);
            picks.look_at(&harbour);
            assert_eq!(picks.lock(Part::Land), Lock::Kind);
            for rolled in picks.roll(&harbour, false, TILES, &mut dice) {
                assert_eq!(own(&rolled).land, LandKind::Harbour);
            }
            let picks = Picks::new(&made);
            let place = own(&picks.reroll(Part::Place, &made, &mut dice));
            assert_ne!(place.line(), recipe.line());
            assert_eq!((place.land, place.theme), (recipe.land, recipe.theme));
            assert_eq!(place.root(Aspect::Land), recipe.root(Aspect::Land));
            let sky = own(&picks.reroll(Part::Sky, &made, &mut dice));
            assert_eq!(sky, recipe.redrawn(Aspect::Sky, sky.root(Aspect::Sky)));
            assert_ne!(light(&sky), light(&recipe));
        }
    }

    /// Every game can be asked for and stays then, none as well; its die
    /// rolls another one, or with its kind locked the same laid out anew.
    #[test]
    fn a_game_is_a_line_like_the_others() {
        let mut dice = Dice::shaken(6.0, 7);
        let made = Blueprint::Own(Recipe::for_seed(151));
        for (pick, _) in Picks::new(&made).options(Part::Game, &made) {
            let mut picks = Picks::new(&made);
            let next = picks.choose(pick, &made, &mut dice);
            assert!(is_picked(pick, &next), "{pick:?}");
            assert_eq!(picks.lock(Part::Game), Lock::Kind);
            picks.look_at(&next);
            for rolled in picks.roll(&next, false, TILES, &mut dice) {
                assert!(is_picked(pick, &rolled), "{pick:?}");
            }
            let anew = own(&picks.reroll(Part::Game, &next, &mut dice));
            assert_eq!(anew.game, own(&next).game);
            assert_ne!(anew.root(Aspect::Game), own(&next).root(Aspect::Game));
            picks.set_lock(Part::Game, Lock::Open);
            let other = own(&picks.reroll(Part::Game, &next, &mut dice));
            assert_ne!(other.game, own(&next).game, "{pick:?}");
            assert_eq!(other.root(Aspect::Land), own(&next).root(Aspect::Land));
        }
    }

    /// Every light can be asked for.
    #[test]
    fn a_light_is_had_by_its_name() {
        let mut dice = Dice::shaken(3.0, 7);
        let made = Blueprint::Own(Recipe::for_seed(151));
        for wanted in Light::ALL {
            let mut picks = Picks::new(&made);
            let next = own(&picks.choose(Pick::Sky(wanted), &made, &mut dice));
            assert_eq!(light(&next), wanted);
            assert!(picks.holds.sky);
        }
    }

    /// With nothing locked a roll is six worlds apart from each other, at
    /// most one of them Berlin; with a borough or an own line locked all of
    /// them have it.
    #[test]
    fn a_roll_is_six_different_worlds() {
        let mut dice = Dice::shaken(4.0, 7);
        let mut berlins = 0;
        let mut alike = 0;
        for seed in 0..100 {
            let made = Blueprint::for_seed(seed);
            let picks = Picks::new(&made);
            let rolled = picks.roll(&made, false, TILES, &mut dice);
            assert_eq!(rolled.len(), TILES);
            let of_berlin = rolled.iter().filter(|one| one.berlin().is_some()).count();
            assert!(of_berlin <= 1);
            berlins += of_berlin;
            for (at, one) in rolled.iter().enumerate() {
                alike += rolled[..at]
                    .iter()
                    .filter(|other| other.scene().theme == one.scene().theme)
                    .count();
            }
            for more in picks.roll(&made, true, TILES, &mut dice) {
                assert_eq!(more.berlin().is_some(), made.berlin().is_some());
                assert_eq!(more.scene().theme, made.scene().theme);
            }
        }
        assert!(
            (40..100).contains(&berlins),
            "{berlins} rolls of 100 have Berlin"
        );
        assert!(alike < 40, "{alike} pairs of one style in 100 rolls");
    }

    /// However many are shown, a roll has them all and they stay apart from
    /// each other, and more of them are apart from those there were.
    #[test]
    fn many_worlds_are_of_many_kinds() {
        let mut dice = Dice::shaken(6.0, 7);
        for seed in 0..20 {
            let made = Blueprint::for_seed(seed);
            let picks = Picks::new(&made);
            let mut rolled = picks.roll(&made, false, 9, &mut dice);
            rolled.extend(picks.more(&made, false, &rolled, 15, &mut dice));
            assert_eq!(rolled.len(), 24);
            assert!(rolled.iter().filter(|one| one.berlin().is_some()).count() <= 2);
            let mut themes: Vec<_> = rolled.iter().map(|one| one.scene().theme).collect();
            themes.sort_unstable_by_key(|theme| *theme as usize);
            themes.dedup();
            assert!(themes.len() >= 12, "{} styles in 24", themes.len());
        }
    }

    /// In Berlin the borough and the style are kept like any line, and the
    /// own ground is there again when it is asked for.
    #[test]
    fn berlin_has_lines_too() {
        let mut dice = Dice::shaken(5.0, 7);
        let made = Blueprint::Own(Recipe::for_seed(151));
        let mut picks = Picks::new(&made);
        let berlin = picks.choose(Pick::Berlin, &made, &mut dice);
        assert!(berlin.berlin().is_some() && picks.ground);
        assert_eq!(berlin.scene().theme, made.scene().theme);
        let spandau = picks.choose(Pick::Borough(Borough::Spandau), &berlin, &mut dice);
        let style = Pick::Style(ThemeArchetype::Medieval);
        let dressed = picks.choose(style, &spandau, &mut dice);
        picks.look_at(&dressed);
        let rolled = picks.roll(&dressed, false, TILES, &mut dice);
        for one in &rolled {
            assert!(is_picked(Pick::Borough(Borough::Spandau), one));
            assert!(is_picked(style, one));
        }
        assert_ne!(
            rolled[0].berlin(),
            rolled[1].berlin(),
            "each another square"
        );
        let part = picks.reroll(Part::Style, &dressed, &mut dice);
        assert_eq!(part.berlin(), dressed.berlin());
        let own_again = picks.choose(Pick::Own, &dressed, &mut dice);
        assert_eq!(own_again.scene().theme, ThemeArchetype::Medieval);
        picks.set_lock(Part::Style, Lock::Open);
        assert_eq!(picks.choose(Pick::Own, &dressed, &mut dice), made);
        picks.set_lock(Part::Style, Lock::Exact);
        picks.set_lock(Part::Borough, Lock::Exact);
        assert!(picks.nothing_to_roll(&dressed));
        assert!(!picks.nothing_to_roll(&made));
        picks.unlock_all();
        assert!(!picks.anything_locked());
    }
}
