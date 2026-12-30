//! What a person has chosen of a new avatar, line by line, and what a roll and
//! a change make of it.

use symbios_avatar::animal::species::Family;

use crate::pds::avatar::looks::{Look, Offers};
use crate::seeded::avatar::breed::{Breed, capital};
use crate::seeded::avatar::recipe::PLAIN;
use crate::seeded::{
    AvatarHolds, AvatarKind, AvatarLine, AvatarPart, AvatarRecipe, ChassisFamily, CraftType,
    FinishRegister, Hold, ThemeArchetype,
};
use crate::ui::rolling::Dice;
use crate::ui::rolling::lines::{Choice, Lock};

/// The word for a person's style while none was chosen: it shows in nothing.
pub(super) const ANY_STYLE: &str = "Any";

/// One thing a line can be.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Pick {
    Kind(AvatarKind),
    /// Some boat, some airplane.
    AnyOf(ChassisFamily),
    /// `None`: a person's clothes go by no style.
    Style(Option<ThemeArchetype>),
    Finish(FinishRegister),
    Look(AvatarPart, Look),
}

/// The lines of a `kind`, from the top. What stands with a slider is
/// [`sliders`]'.
pub(super) fn lines(kind: AvatarKind) -> Vec<AvatarLine> {
    let mut lines = vec![AvatarLine::Kind, AvatarLine::Style];
    lines.extend(
        AvatarPart::of(kind)
            .iter()
            .map(|&part| AvatarLine::Part(part)),
    );
    lines.push(AvatarLine::Finish);
    lines.retain(|line| line.shows_on(kind));
    lines
}

pub(super) fn sliders(kind: AvatarKind) -> Vec<AvatarLine> {
    let mut lines = vec![
        AvatarLine::Ornateness,
        AvatarLine::Wear,
        AvatarLine::Strange,
        AvatarLine::Cartoon,
    ];
    lines.retain(|line| line.shows_on(kind));
    lines
}

/// The name of a line, short enough for its column.
pub(super) fn name(line: AvatarLine, kind: AvatarKind) -> &'static str {
    match line {
        AvatarLine::Kind => "Kind",
        AvatarLine::Style => "Style",
        AvatarLine::Finish => "Finish",
        AvatarLine::Ornateness => "Plain to ornate",
        AvatarLine::Wear => "New to worn",
        AvatarLine::Strange => "Everyday to strange",
        AvatarLine::Cartoon => "Realistic to cartoon",
        AvatarLine::Part(part) => part.label(kind),
    }
}

/// What a kind of body is called where many are listed.
fn family_name(chassis: ChassisFamily) -> &'static str {
    match chassis {
        ChassisFamily::Humanoid => "People",
        ChassisFamily::Beast => "Animals",
        ChassisFamily::Winged => "Birds and bats",
        ChassisFamily::Dinosaur => "Dinosaurs",
        ChassisFamily::Bug => "Insects and spiders",
        ChassisFamily::Boat => "Boats",
        ChassisFamily::Skiff => "On wheels",
        ChassisFamily::Helicopter => "Helicopters",
        ChassisFamily::Airplane => "Airplanes",
        ChassisFamily::Airship => "Airships",
    }
}

/// `any boat`: some avatar of `chassis`.
pub(super) fn any_of(chassis: ChassisFamily) -> &'static str {
    match chassis {
        ChassisFamily::Humanoid => "any person",
        ChassisFamily::Beast => "any animal",
        ChassisFamily::Winged => "any bird or bat",
        ChassisFamily::Dinosaur => "any dinosaur",
        ChassisFamily::Bug => "any insect or spider",
        ChassisFamily::Boat => "any boat",
        ChassisFamily::Skiff => "anything on wheels",
        ChassisFamily::Helicopter => "any helicopter",
        ChassisFamily::Airplane => "any airplane",
        ChassisFamily::Airship => "any airship",
    }
}

/// A slider's place, `0..1`, for the value of its line and back. The living are
/// drawn from the middle on: under it nothing would change, so the slider is
/// all of what does.
pub(super) fn shown(line: AvatarLine, recipe: &AvatarRecipe) -> f32 {
    match line {
        AvatarLine::Ornateness => recipe.ornateness,
        AvatarLine::Wear => recipe.wear,
        AvatarLine::Strange => above(recipe.strange),
        AvatarLine::Cartoon => above(recipe.cartoon),
        _ => 0.0,
    }
}

fn above(value: f32) -> f32 {
    ((value - PLAIN) / (1.0 - PLAIN)).clamp(0.0, 1.0)
}

pub(super) fn set(line: AvatarLine, recipe: &AvatarRecipe, to: f32) -> AvatarRecipe {
    let mut recipe = *recipe;
    let to = to.clamp(0.0, 1.0);
    // In hundredths, as a recipe says it.
    let hundredths = |value: f32| (value * 100.0).round() / 100.0;
    let from_plain = hundredths(PLAIN + to * (1.0 - PLAIN));
    match line {
        AvatarLine::Ornateness => recipe.ornateness = hundredths(to),
        AvatarLine::Wear => recipe.wear = hundredths(to),
        AvatarLine::Strange => recipe.strange = from_plain,
        AvatarLine::Cartoon => recipe.cartoon = from_plain,
        _ => {}
    }
    recipe
}

/// Whether the style of `recipe` was chosen: a person wears whatever they are
/// rolled in until one is.
pub(super) fn has_style(recipe: &AvatarRecipe, holds: &AvatarHolds) -> bool {
    recipe.kind != AvatarKind::Person
        || holds.style
        || recipe.style != AvatarRecipe::for_seed(recipe.seed).style
}

/// What a roll keeps.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Picks {
    pub holds: AvatarHolds,
}

impl Picks {
    /// Whether `line` is locked, whatever is picked.
    fn holds(&self, line: AvatarLine) -> bool {
        match line {
            AvatarLine::Kind => self.holds.kind != Hold::Roll,
            AvatarLine::Style => self.holds.style,
            AvatarLine::Ornateness => self.holds.ornateness,
            AvatarLine::Wear => self.holds.wear,
            AvatarLine::Finish => self.holds.finish,
            AvatarLine::Strange => self.holds.strange,
            AvatarLine::Cartoon => self.holds.cartoon,
            AvatarLine::Part(part) => self.holds.parts[part as usize],
        }
    }

    pub fn lock(&self, line: AvatarLine) -> Lock {
        match line {
            AvatarLine::Kind => self.holds.kind.into(),
            _ if self.holds(line) => Lock::Exact,
            _ => Lock::Open,
        }
    }

    pub fn set_lock(&mut self, line: AvatarLine, lock: Lock) {
        match line {
            AvatarLine::Kind => self.holds.kind = lock.into(),
            _ => self.holds = self.holds.with(line, lock != Lock::Open),
        }
    }

    /// A line that was chosen stays from then on.
    pub fn keep(&mut self, line: AvatarLine) {
        if !self.holds(line) {
            self.set_lock(line, Lock::Exact);
        }
    }

    pub fn anything_locked(&self) -> bool {
        self.holds != AvatarHolds::default()
    }

    pub fn unlock_all(&mut self) {
        self.holds = AvatarHolds::default();
    }

    /// The locks that are to be seen on `made`: one that is not, a person's hair
    /// while a boat is picked, holds nothing.
    fn seen_on(&self, made: &AvatarRecipe) -> AvatarHolds {
        let mut holds = self.holds;
        for line in every_line() {
            if !line.shows_on(made.kind) {
                holds = holds.with(line, false);
            }
        }
        holds
    }

    /// The first locked line that belongs to one kind of body alone: while it is
    /// locked, a roll keeps the kind.
    pub fn keeps_kind(&self, made: &AvatarRecipe) -> Option<AvatarLine> {
        let holds = self.seen_on(made);
        let mut parts = AvatarPart::ALL.into_iter();
        parts
            .find(|&part| holds.parts[part as usize])
            .map(AvatarLine::Part)
    }

    /// Whether a roll from `made` would show the same again.
    pub fn nothing_to_roll(&self, made: &AvatarRecipe) -> bool {
        let mut all = lines(made.kind).into_iter().chain(sliders(made.kind));
        self.holds.kind == Hold::Exact && all.all(|line| self.holds(line))
    }

    /// `count` new avatars: `made` with what is locked, and with `alike` all
    /// that is seen of it from afar.
    pub fn roll(
        &self,
        made: &AvatarRecipe,
        alike: bool,
        count: usize,
        dice: &mut Dice,
    ) -> Vec<AvatarRecipe> {
        self.more(made, alike, &[], count, dice)
    }

    /// [`Self::roll`], beside those that are `there` already.
    ///
    /// Whatever is locked is on every one of them, so with a lock on hair all
    /// are people. Else they are drawn apart: of a few draws the one of whose
    /// family there are the fewest, so that people, animals and every sort of
    /// craft are on each page; up to three of them people, of whom no two are
    /// alike.
    pub fn more(
        &self,
        made: &AvatarRecipe,
        alike: bool,
        there: &[AvatarRecipe],
        count: usize,
        dice: &mut Dice,
    ) -> Vec<AvatarRecipe> {
        let mut holds = self.seen_on(made);
        if self.keeps_kind(made).is_some() {
            holds.kind = Hold::Exact;
        }
        if alike {
            let mut like = made.like_this();
            let held = |part: AvatarPart| holds.parts[part as usize];
            if held(AvatarPart::Hair) && held(AvatarPart::Clothes) {
                // All in the same clothes and hair would be one many times:
                // the body in them is what is left to differ.
                like.parts[AvatarPart::Frame as usize] = false;
                like.parts[AvatarPart::Age as usize] = false;
            }
            let either = AvatarPart::ALL.map(|part| {
                let part = part as usize;
                like.parts[part] || holds.parts[part]
            });
            holds = AvatarHolds {
                parts: either,
                finish: holds.finish,
                style: has_style(made, &self.holds),
                ..like
            };
        }
        let mut rolled = there.to_vec();
        while rolled.len() < there.len() + count {
            let mut best: Option<((usize, usize), u64)> = None;
            // A seed says its own kind for next to nothing.
            for _ in 0..200 {
                let seed = dice.next();
                if holds.kind != Hold::Roll {
                    best = Some(((0, 0), seed));
                    break;
                }
                let kind = AvatarRecipe::for_seed(seed).kind;
                if !shows_all(&holds, kind) {
                    continue;
                }
                let family = kind.chassis();
                let of_it = rolled.iter().filter(|one| one.kind.chassis() == family);
                let there = match kind {
                    AvatarKind::Person => (of_it.count().saturating_sub(2), 0),
                    _ => (
                        of_it.count(),
                        rolled.iter().filter(|one| one.kind == kind).count(),
                    ),
                };
                if best.is_none_or(|(had, _)| there < had) {
                    best = Some((there, seed));
                }
                if there == (0, 0) {
                    break;
                }
            }
            rolled.push(match best {
                Some((_, seed)) => made.rolled(seed, &holds),
                // Nothing else shows what is locked.
                None => {
                    let holds = AvatarHolds {
                        kind: Hold::Kind,
                        ..holds
                    };
                    made.rolled(dice.next(), &holds)
                }
            });
        }
        rolled.split_off(there.len())
    }

    /// `made` with `line` alone rolled, so that something is seen of it; `looks`
    /// reads a part off a recipe.
    pub fn reroll(
        &self,
        line: AvatarLine,
        made: &AvatarRecipe,
        looks: impl Fn(&AvatarRecipe, AvatarPart) -> Vec<Look>,
        dice: &mut Dice,
    ) -> AvatarRecipe {
        match line {
            AvatarLine::Kind => self.other_kind(made, dice),
            AvatarLine::Style if made.kind == AvatarKind::Person => loop {
                let all = ThemeArchetype::ALL;
                let style = all[(dice.next() % all.len() as u64) as usize];
                if style != made.style {
                    return made.restyled(style);
                }
            },
            AvatarLine::Finish => {
                let mut made = *made;
                made.finish = match made.finish {
                    FinishRegister::Bold => FinishRegister::Naturalistic,
                    FinishRegister::Naturalistic => FinishRegister::Bold,
                };
                made
            }
            AvatarLine::Part(part) => {
                let before = looks(made, part);
                // Thirteen in fourteen have no extras, and nine in ten no hat: it
                // is asked for some.
                let tries = match part {
                    AvatarPart::Extras | AvatarPart::Hat => 120,
                    _ => 4,
                };
                let mut next = *made;
                for _ in 0..tries {
                    next = self.redrawn(part, made, dice);
                    let now = looks(&next, part);
                    if now.is_empty() || now != before {
                        break;
                    }
                }
                next
            }
            _ => {
                let mut next = *made;
                for _ in 0..60 {
                    next = made.redrawn(line, dice.next());
                    if next != *made {
                        break;
                    }
                }
                next
            }
        }
    }

    /// `part` of `made` from another number. The clothes of a person without a
    /// style are not bound to the one their seed has.
    fn redrawn(&self, part: AvatarPart, made: &AvatarRecipe, dice: &mut Dice) -> AvatarRecipe {
        let line = AvatarLine::Part(part);
        if part != AvatarPart::Clothes || has_style(made, &self.holds) {
            return made.redrawn(line, dice.next());
        }
        let holds = AvatarHolds::ALL
            .with(line, false)
            .with(AvatarLine::Style, false);
        let rolled = made.rolled(dice.next(), &holds);
        made.with_root(part, rolled.root(part))
    }

    /// Another kind of `made`: of its family where that is locked, and one that
    /// has every locked line.
    fn other_kind(&self, made: &AvatarRecipe, dice: &mut Dice) -> AvatarRecipe {
        let mut holds = AvatarHolds::ALL;
        holds.kind = match self.holds.kind {
            Hold::Kind => Hold::Kind,
            _ => Hold::Roll,
        };
        let seen = self.seen_on(made);
        let mut next = *made;
        for _ in 0..300 {
            let seed = dice.next();
            let rolled = made.rolled(seed, &holds).kind;
            if rolled != made.kind && shows_all(&seen, rolled) {
                next = self.of_kind(rolled, made, dice);
                break;
            }
        }
        next
    }

    /// `made` as a `kind`: a craft in a style that builds it, where the style is
    /// free.
    fn of_kind(&self, kind: AvatarKind, made: &AvatarRecipe, dice: &mut Dice) -> AvatarRecipe {
        let mut next = *made;
        next.kind = kind;
        if next.fits() || self.holds.style {
            return next;
        }
        // Drawn as rolls draw it: from the styles that build it.
        next.redrawn(AvatarLine::Style, dice.next())
    }

    /// `made` with `pick`. A look is not here: its number is searched for.
    pub fn choose(&mut self, pick: Pick, made: &AvatarRecipe, dice: &mut Dice) -> AvatarRecipe {
        match pick {
            Pick::Kind(kind) => {
                self.holds.kind = Hold::Exact;
                self.of_kind(kind, made, dice)
            }
            Pick::AnyOf(chassis) => {
                self.holds.kind = Hold::Kind;
                if made.kind.chassis() == chassis {
                    return *made;
                }
                let mut of_it = *made;
                of_it.kind = AvatarKind::all_of(chassis)[0];
                let holds = AvatarHolds {
                    kind: Hold::Kind,
                    ..AvatarHolds::ALL
                };
                let kind = of_it.rolled(dice.next(), &holds).kind;
                self.of_kind(kind, made, dice)
            }
            Pick::Style(Some(style)) => {
                self.holds.style = true;
                let hat = AvatarPart::Hat;
                let next = made.restyled(style);
                if self.holds.parts[hat as usize] {
                    // The hat of the new clothes stays on its hook.
                    next.with_root(hat, made.root(hat))
                } else {
                    next
                }
            }
            Pick::Style(None) => {
                self.holds.style = false;
                let mut next = *made;
                next.style = AvatarRecipe::for_seed(made.seed).style;
                next
            }
            Pick::Finish(finish) => {
                self.holds.finish = true;
                let mut made = *made;
                made.finish = finish;
                made
            }
            Pick::Look(..) => *made,
        }
    }

    /// What `line` of `made` can be. `now` is what is seen of a part.
    pub fn options(
        &self,
        line: AvatarLine,
        made: &AvatarRecipe,
        now: &[Look],
        offers: Option<&Offers>,
    ) -> Vec<(Pick, Choice)> {
        match line {
            AvatarLine::Kind => self.kinds(made),
            AvatarLine::Style => styles(made, has_style(made, &self.holds)),
            AvatarLine::Finish => [FinishRegister::Bold, FinishRegister::Naturalistic]
                .into_iter()
                .map(|finish| {
                    let mut choice = Choice::plain(finish_name(finish));
                    choice.is_it = finish == made.finish;
                    (Pick::Finish(finish), choice)
                })
                .collect(),
            AvatarLine::Part(part) => {
                let looks = offers.map_or_else(Vec::new, |offers| offers.for_part(part));
                let several = looks.iter().any(|look| look.of != looks[0].of);
                let alone = looks.len() == 1;
                let mut under = "";
                let options = looks.into_iter().map(|look| {
                    let mut choice = Choice::plain(look.name);
                    choice.is_it = now.contains(&look);
                    if several && look.of != under {
                        under = look.of;
                        choice.heading = Some(look.of.to_owned());
                    }
                    if alone {
                        // A hearse is black.
                        choice.note = Some("The only one it comes in".into());
                    }
                    if look.is_no_extras() && self.holds.strange && made.strange > PLAIN {
                        choice.blocked = true;
                        choice.note = Some("Not with strange locked".into());
                    }
                    (Pick::Look(part, look), choice)
                });
                options.collect()
            }
            _ => vec![],
        }
    }

    fn kinds(&self, made: &AvatarRecipe) -> Vec<(Pick, Choice)> {
        let mine = made.kind.chassis();
        let holds = self.seen_on(made);
        let mut options = Vec::new();
        for chassis in [
            ChassisFamily::Humanoid,
            ChassisFamily::Beast,
            ChassisFamily::Winged,
            ChassisFamily::Dinosaur,
            ChassisFamily::Bug,
            ChassisFamily::Boat,
            ChassisFamily::Skiff,
            ChassisFamily::Helicopter,
            ChassisFamily::Airplane,
            ChassisFamily::Airship,
        ] {
            let mut picks: Vec<(Pick, Choice)> = Vec::new();
            let groups = kinds_of(chassis, made.kind);
            let usual = groups.iter().find_map(|(_, kinds)| kinds.first().copied());
            if groups.iter().map(|(_, kinds)| kinds.len()).sum::<usize>() > 1 {
                let mut any = Choice::plain(capital(any_of(chassis)));
                any.is_it = chassis == mine && self.holds.kind == Hold::Kind;
                picks.push((Pick::AnyOf(chassis), any));
            }
            for (fold, kinds) in groups {
                for kind in kinds {
                    let mut choice = Choice::plain(kind.label());
                    choice.is_it =
                        kind.label() == made.kind.label() && self.holds.kind != Hold::Kind;
                    choice.fold.clone_from(&fold);
                    picks.push((Pick::Kind(kind), choice));
                }
            }
            for (pick, choice) in &mut picks {
                let kind = match pick {
                    Pick::Kind(kind) => Some(*kind),
                    // Of any the first speaks for all, and among its own a roll
                    // finds one that has them.
                    _ if chassis == mine => None,
                    _ => usual,
                };
                let gone: Vec<&str> = every_line()
                    .filter(|&line| self.held_in(&holds, line))
                    .filter(|line| kind.is_some_and(|kind| !line.shows_on(kind)))
                    .map(|line| name(line, made.kind))
                    .collect();
                if !gone.is_empty() {
                    let what = gone.join(", ");
                    let are = crate::text::plural(gone.len(), "is", "are");
                    choice.blocked = true;
                    choice.note = Some(format!("Has no {what}, which {are} locked"));
                }
            }
            if let Some((_, first)) = picks.first_mut() {
                let lines = usual
                    .filter(|_| chassis != mine)
                    .and_then(|usual| lines_of_its_own(usual, made.kind));
                first.heading = Some(match lines {
                    Some(lines) => format!("{} - with {lines}", family_name(chassis)),
                    None => family_name(chassis).to_owned(),
                });
            }
            options.extend(picks);
        }
        options
    }

    fn held_in(&self, holds: &AvatarHolds, line: AvatarLine) -> bool {
        line != AvatarLine::Kind && Self { holds: *holds }.holds(line)
    }
}

/// The lines a kind has in place of the ones there are now, where they are
/// others: that a person's hair goes with the person is said before it goes.
fn lines_of_its_own(kind: AvatarKind, instead_of: AvatarKind) -> Option<String> {
    let of = |kind| -> Vec<&'static str> {
        let lines = lines(kind).into_iter();
        lines
            .filter(|line| *line != AvatarLine::Kind)
            .map(|line| name(line, kind))
            .collect()
    };
    let (its, now) = (of(kind), of(instead_of));
    if its == now {
        return None;
    }
    let said: Vec<String> = its.iter().map(|name| name.to_lowercase()).collect();
    Some(match said.as_slice() {
        [first @ .., last] if first.len() < 5 => format!("{} and {last}", first.join(", ")),
        _ => "face, hair, clothes and more".to_owned(),
    })
}

/// Every line there is, but the kind.
fn every_line() -> impl Iterator<Item = AvatarLine> {
    [
        AvatarLine::Style,
        AvatarLine::Ornateness,
        AvatarLine::Wear,
        AvatarLine::Finish,
        AvatarLine::Strange,
        AvatarLine::Cartoon,
    ]
    .into_iter()
    .chain(AvatarPart::ALL.into_iter().map(AvatarLine::Part))
}

/// Whether a `kind` has every line that is held. A part is one body's own: a coat
/// is no skin.
fn shows_all(holds: &AvatarHolds, kind: AvatarKind) -> bool {
    let held = Picks { holds: *holds };
    every_line().all(|line| !held.holds(line) || line.shows_on(kind))
}

/// What a list offers of `chassis`, in groups, some folded away under a name:
/// each kind, the animals by their families, and of the animal that is `made`
/// its crosses with the others of its family. Each cross of every two would be
/// a list nobody reads.
fn kinds_of(chassis: ChassisFamily, made: AvatarKind) -> Vec<(Option<String>, Vec<AvatarKind>)> {
    if !chassis.is_animal() {
        return vec![(None, AvatarKind::all_of(chassis))];
    }
    let mut groups: Vec<(Option<String>, Vec<AvatarKind>)> = Vec::new();
    for family in Family::all() {
        let its = family.species().map(Breed::pure);
        let its = its.filter(|breed| breed.chassis() == chassis);
        let its: Vec<_> = its.map(AvatarKind::Animal).collect();
        if its.is_empty() {
            continue;
        }
        groups.push((Some(capital(family.name())), its));
    }
    if let AvatarKind::Animal(breed) = made
        && breed.chassis() == chassis
    {
        let own = breed.species;
        let crosses = own
            .family
            .species()
            .map(|with| Breed::cross(own, with, 0.5));
        let crosses = crosses.filter(|breed| breed.crossed().is_some());
        groups.push((
            Some(format!("{} crossed with another", capital(own.name))),
            crosses.map(AvatarKind::Animal).collect(),
        ));
    }
    groups
}

/// The styles for `made`: for a craft those that build it first.
fn styles(made: &AvatarRecipe, chosen: bool) -> Vec<(Pick, Choice)> {
    let mut all = ThemeArchetype::ALL.to_vec();
    all.sort_by_key(|style| (!made.kind.fits(*style), style.label()));
    let mut options: Vec<(Pick, Choice)> = Vec::new();
    if made.kind == AvatarKind::Person {
        let mut any = Choice::plain(ANY_STYLE);
        any.is_it = !chosen;
        any.note = Some("Clothes from anywhere".into());
        options.push((Pick::Style(None), any));
    }
    options.extend(all.into_iter().map(|style| {
        let mut choice = Choice::plain(style.label());
        choice.is_it = chosen && style == made.style;
        if let AvatarKind::Craft(craft) = made.kind
            && !made.kind.fits(style)
        {
            choice.note = Some(unusual(craft));
        }
        (Pick::Style(Some(style)), choice)
    }));
    options
}

fn unusual(craft: CraftType) -> String {
    format!("Unusual for a {}", craft.label().to_lowercase())
}

pub(super) fn finish_name(finish: FinishRegister) -> &'static str {
    match finish {
        FinishRegister::Bold => "Bold",
        FinishRegister::Naturalistic => "Natural",
    }
}
