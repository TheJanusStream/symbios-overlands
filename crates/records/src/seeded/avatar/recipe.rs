//! What an avatar is made of (#2121): what it is, how it is made up, and a
//! number for each of its parts.
//!
//! A seed says one [`AvatarRecipe`], and that is exactly the avatar the seed
//! always drew. Any other is said by its lines: each part is drawn from a
//! number of its own ([`AvatarPart`]), so one of them is drawn anew while the
//! others stay as they are ([`AvatarRecipe::redrawn`]), and whatever is held
//! ([`AvatarHolds`]) has another avatar at once. Until then an owner's wish was
//! hunted for among the seeds, and three wishes together were often not found.
//!
//! **A part is the same whatever stands beside it.** A person's hair is the hair
//! its number draws, on whichever body; that is what makes a held part hold. So
//! that parts of two numbers still go together - a beard and a frame, a skin and
//! the eyes in it - it is the NUMBER that is chosen: the first of a few made
//! from the seed whose person is near enough to what is held
//! ([`rolled::root_beside`]).
//!
//! It is written as one line of text and read back the same
//! ([`AvatarRecipe::line`], [`AvatarRecipe::read`]), as a world's
//! [`Recipe`](crate::seeded::Recipe) is.

use rand_chacha::ChaCha8Rng;
use rand_chacha::rand_core::SeedableRng;
use symbios_avatar::animal::species;
use symbios_avatar::plan::{Family, Kin, Lineage, Rolls, WingedFamily};

use super::breed::Breed;
use super::character::{AvatarCharacter, AvatarSeed, FinishRegister};
use super::chassis::ChassisFamily;
use super::craft::CraftType;
use crate::pds::avatar::rolled;
use crate::seeded::hash::fnv1a_64;
use crate::seeded::recipe::{Hold, plain, word};
use crate::seeded::scene::{ThemeArchetype, pick_weighted, unit_f32};

/// The stream that draws what a seed's own avatar does not say.
const FIT_SALT: u64 = 0x2121_0F17_2121_0F17;

/// Where the two dials of a person rest: up to here somebody is as a plain
/// seed draws a passer-by.
pub const PLAIN: f32 = 0.5;

/// The longest a recipe's line gets, every one of its lines said.
pub const MAX_AVATAR_LINE: usize = 640;

/// What an avatar is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum AvatarKind {
    Person,
    /// An animal of a species, or a cross of two.
    Animal(Breed),
    /// A cat or a horse as they were drawn before there were species, or a
    /// cross of them: until they have some of their own.
    Beast(Lineage<Family>),
    /// A body with wings, of one family or a cross of two.
    Winged(Lineage<WingedFamily>),
    Craft(CraftType),
}

impl AvatarKind {
    /// Everything an avatar of `chassis` can be, crosses left out: what a list
    /// offers under it.
    pub fn all_of(chassis: ChassisFamily) -> Vec<Self> {
        let crafts = |all: &[CraftType]| all.iter().copied().map(Self::Craft).collect();
        match chassis {
            ChassisFamily::Humanoid => vec![Self::Person],
            ChassisFamily::Beast => {
                let animals = species::ALL
                    .iter()
                    .map(|own| Self::Animal(Breed::pure(own)));
                let others = [Family::Cat, Family::Horse].map(|f| Self::Beast(Lineage::pure(f)));
                animals.chain(others).collect()
            }
            ChassisFamily::Winged => WingedFamily::ALL
                .map(|f| Self::Winged(Lineage::pure(f)))
                .to_vec(),
            ChassisFamily::Boat => crafts(&CraftType::BOATS),
            ChassisFamily::Skiff => crafts(&CraftType::SKIFFS),
            ChassisFamily::Helicopter => crafts(&CraftType::HELICOPTERS),
            ChassisFamily::Airplane => crafts(&CraftType::AIRPLANES),
            ChassisFamily::Airship => crafts(&CraftType::AIRSHIPS),
        }
    }

    /// What `seed` makes of a body of `character`'s chassis in its style.
    fn drawn(character: &AvatarCharacter, seed: u64) -> Self {
        use symbios_avatar::{Archetype, WingedParams, plan::Blended};
        let rolls = Rolls::new(seed as i64);
        match character.chassis {
            ChassisFamily::Humanoid => Self::Person,
            ChassisFamily::Beast => Self::beast(seed),
            ChassisFamily::Winged => {
                let mut body = Archetype::Winged(WingedParams::default());
                body.reroll_kind(&rolls);
                match body {
                    Archetype::Winged(params) => Self::Winged(on_the_grid(params.lineage())),
                    _ => Self::Winged(Lineage::pure(WingedFamily::Bird)),
                }
            }
            _ => CraftType::for_character(&AvatarCharacter { seed, ..*character })
                .map_or(Self::Person, Self::Craft),
        }
    }

    /// What goes on four legs of `seed`.
    ///
    /// A third of them each are dogs, cats and horses, as the engine dealt them
    /// before it had species. Whatever a dog leads is one of the dogs' species
    /// now, and a cat or a horse is no longer crossed with one.
    pub fn beast(seed: u64) -> Self {
        use symbios_avatar::{Archetype, QuadrupedParams, plan::Blended};
        let rolls = Rolls::new(seed as i64);
        let mut body = Archetype::Quadruped(QuadrupedParams::default());
        body.reroll_kind(&rolls);
        let kin = match body {
            Archetype::Quadruped(params) => on_the_grid(params.lineage()),
            _ => Lineage::pure(Family::Dog),
        };
        match (kin.leading(), kin.family, kin.crossed()) {
            (Family::Dog, ..) => Self::Animal(Breed::drawn(Some(species::Family::Dogs), &rolls)),
            (own, Family::Dog, _) | (own, _, Some(Family::Dog)) => Self::Beast(Lineage::pure(own)),
            _ => Self::Beast(kin),
        }
    }

    pub fn chassis(self) -> ChassisFamily {
        match self {
            Self::Person => ChassisFamily::Humanoid,
            Self::Animal(_) | Self::Beast(_) => ChassisFamily::Beast,
            Self::Winged(_) => ChassisFamily::Winged,
            Self::Craft(craft) => craft.family(),
        }
    }

    /// What a line written before there were species says: its dog is the first
    /// house dog there is.
    fn of_old(kin: Lineage<Family>) -> Self {
        match kin.leading() {
            Family::Dog => Self::Animal(Breed::pure(&species::RETRIEVER)),
            _ => Self::Beast(kin),
        }
    }

    pub fn craft(self) -> Option<CraftType> {
        match self {
            Self::Craft(craft) => Some(craft),
            _ => None,
        }
    }

    /// Its name, as a person reads it: `Wolf`, `Wolf and fox`, `Steam tug`.
    pub fn label(self) -> String {
        fn kin<K: Kin>(of: Lineage<K>, name: impl Fn(K) -> &'static str) -> String {
            match of.crossed() {
                Some(other) => format!("{} and {}", name(of.family), name(other).to_lowercase()),
                None => name(of.family).to_string(),
            }
        }
        match self {
            Self::Person => "Person".to_string(),
            Self::Animal(breed) => breed.label(),
            Self::Beast(of) => kin(of, |family| match family {
                Family::Dog => "Dog",
                Family::Cat => "Cat",
                Family::Horse => "Horse",
            }),
            Self::Winged(of) => kin(of, |family| match family {
                WingedFamily::Bird => "Bird",
                WingedFamily::Bat => "Bat",
                WingedFamily::Glider => "Sugar glider",
            }),
            Self::Craft(craft) => craft.label().to_string(),
        }
    }

    /// Whether some seed draws it in `style`. A body that is no craft goes with
    /// every one; a craft that does not is drawn all the same.
    pub fn fits(self, style: ThemeArchetype) -> bool {
        self.craft().is_none_or(|craft| craft.weight(style) > 0)
    }

    /// How a line of text has it: `person`, `beast/wolf`, `beast/wolf+fox/0.4`,
    /// `boat/longship`.
    fn written(self) -> String {
        fn kin<K: Kin>(of: Lineage<K>) -> String {
            match of.hybrid {
                Some(other) => format!("{}+{}/{}", of.family.name(), other.name(), of.blend),
                None => of.family.name().to_string(),
            }
        }
        let chassis = chassis_word(self.chassis());
        match self {
            Self::Person => chassis.to_string(),
            Self::Animal(breed) => format!("{chassis}/{}", breed.written()),
            Self::Beast(of) => format!("{chassis}/{}", kin(of)),
            Self::Winged(of) => format!("{chassis}/{}", kin(of)),
            Self::Craft(craft) => format!("{chassis}/{}", craft.slug()),
        }
    }

    /// What `text` says it is, `None` where not even its first word is known.
    /// Where only that is, `own` says the rest: `boat` is a boat as `own`'s
    /// number and style draw one.
    fn read(text: &str, own: &AvatarCharacter) -> Option<Self> {
        fn kin<K: Kin>(kind: &str, blend: Option<&str>) -> Option<Lineage<K>> {
            let find = |name: &str| {
                K::ALL
                    .iter()
                    .copied()
                    .find(|k| plain(k.name()) == plain(name))
            };
            let Some((family, other)) = kind.split_once('+') else {
                return find(kind).map(Lineage::pure);
            };
            let family = find(family)?;
            let blend = blend
                .and_then(|blend| blend.trim().parse::<f32>().ok())
                .filter(|blend| (0.0..=1.0).contains(blend))
                .unwrap_or(0.5);
            Some(find(other).map_or(Lineage::pure(family), |other| {
                Lineage::cross(family, other, blend)
            }))
        }
        let mut words = text.split('/').map(str::trim);
        let first = plain(words.next()?);
        let chassis = ChassisFamily::ALL
            .into_iter()
            .find(|&chassis| chassis_word(chassis) == first)?;
        let (kind, blend) = (words.next().unwrap_or(""), words.next());
        let said = match chassis {
            ChassisFamily::Humanoid => Some(Self::Person),
            ChassisFamily::Beast => Breed::read(kind, blend)
                .map(Self::Animal)
                .or_else(|| kin(kind, blend).map(Self::of_old)),
            ChassisFamily::Winged => kin(kind, blend).map(Self::Winged),
            craft => CraftType::all_of(craft)
                .iter()
                .copied()
                .find(|craft| plain(craft.slug()) == plain(kind))
                .map(Self::Craft),
        };
        Some(said.unwrap_or_else(|| Self::drawn(&AvatarCharacter { chassis, ..*own }, own.seed)))
    }
}

/// A lineage as a record keeps it: a blend in thousandths, and none without a
/// second family.
fn on_the_grid<K: Kin>(kin: Lineage<K>) -> Lineage<K> {
    match kin.crossed() {
        Some(other) => Lineage::cross(kin.family, other, (kin.blend * 1000.0).round() / 1000.0),
        None => Lineage::pure(kin.family),
    }
}

/// How a line of text names a body of `chassis`.
fn chassis_word(chassis: ChassisFamily) -> &'static str {
    match chassis {
        ChassisFamily::Humanoid => "person",
        ChassisFamily::Beast => "beast",
        ChassisFamily::Winged => "winged",
        ChassisFamily::Boat => "boat",
        ChassisFamily::Skiff => "skiff",
        ChassisFamily::Helicopter => "helicopter",
        ChassisFamily::Airplane => "airplane",
        ChassisFamily::Airship => "airship",
    }
}

/// The parts of an avatar that are drawn each from a number of its own. What
/// each is of a body that is no person is said by [`Self::label`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AvatarPart {
    /// The frame, feminine to masculine, its shoulders and hips, and how tall.
    Frame,
    Age,
    /// How much of it there is and where, and how long its limbs are; of a
    /// craft all of her shape, her fittings and how she idles.
    Build,
    /// The head, the face and the eyes.
    Face,
    /// The skin; a coat or plumage; a craft's paint.
    Colouring,
    /// The hair and the beard; a beast's fur.
    Hair,
    Clothes,
    /// What nobody is born with: ears, tails, horns, wings, marks.
    Extras,
    /// How somebody walks and stands.
    Walk,
}

impl AvatarPart {
    pub const ALL: [Self; 9] = [
        Self::Frame,
        Self::Age,
        Self::Build,
        Self::Face,
        Self::Colouring,
        Self::Hair,
        Self::Clothes,
        Self::Extras,
        Self::Walk,
    ];

    /// The parts an avatar of `chassis` has, in the order a list shows them.
    pub fn of(chassis: ChassisFamily) -> &'static [Self] {
        match chassis {
            ChassisFamily::Humanoid => &Self::ALL,
            ChassisFamily::Beast => &[Self::Build, Self::Face, Self::Colouring, Self::Hair],
            ChassisFamily::Winged => &[Self::Build, Self::Face, Self::Colouring],
            _ => &[Self::Build, Self::Colouring],
        }
    }

    /// Its name on an avatar of `chassis`, as a person reads it.
    pub fn label(self, chassis: ChassisFamily) -> &'static str {
        match (self, chassis) {
            (Self::Colouring, ChassisFamily::Humanoid) => "Skin",
            (Self::Colouring, ChassisFamily::Beast) => "Coat",
            (Self::Colouring, ChassisFamily::Winged) => "Feathers and fur",
            (Self::Colouring, _) => "Colours",
            (Self::Hair, ChassisFamily::Beast) => "Fur",
            (Self::Frame, _) => "Frame",
            (Self::Age, _) => "Age",
            (Self::Build, ChassisFamily::Humanoid) => "Build",
            (Self::Build, _) => "Shape",
            (Self::Face, ChassisFamily::Humanoid) => "Face",
            (Self::Face, _) => "Head",
            (Self::Hair, _) => "Hair",
            (Self::Clothes, _) => "Clothes",
            (Self::Extras, _) => "Extras",
            (Self::Walk, _) => "Walk",
        }
    }

    /// The name its number has in a recipe's line.
    fn seed_name(self) -> &'static str {
        match self {
            Self::Frame => "frame-seed",
            Self::Age => "age-seed",
            Self::Build => "build-seed",
            Self::Face => "face-seed",
            Self::Colouring => "colour-seed",
            Self::Hair => "hair-seed",
            Self::Clothes => "clothes-seed",
            Self::Extras => "extras-seed",
            Self::Walk => "walk-seed",
        }
    }
}

/// One line of a recipe: what is drawn anew by itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AvatarLine {
    Kind,
    Style,
    Ornateness,
    Wear,
    Finish,
    Strange,
    Cartoon,
    Part(AvatarPart),
}

impl AvatarLine {
    /// Whether an avatar of `chassis` shows this line at all: a person has no
    /// livery, a boat no hair, and only people come strange.
    pub fn shows_on(self, chassis: ChassisFamily) -> bool {
        match self {
            Self::Kind => true,
            Self::Style => !matches!(chassis, ChassisFamily::Beast | ChassisFamily::Winged),
            Self::Ornateness | Self::Wear | Self::Finish => !chassis.is_rigged(),
            Self::Strange => chassis == ChassisFamily::Humanoid,
            Self::Cartoon => chassis.is_rigged(),
            Self::Part(part) => AvatarPart::of(chassis).contains(&part),
        }
    }
}

/// What a roll keeps of a recipe, line by line.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AvatarHolds {
    /// [`Hold::Kind`] keeps that it is a boat, [`Hold::Exact`] that it is a
    /// longship.
    pub kind: Hold,
    pub style: bool,
    pub ornateness: bool,
    pub wear: bool,
    pub finish: bool,
    pub strange: bool,
    pub cartoon: bool,
    /// By [`AvatarPart::ALL`].
    pub parts: [bool; AvatarPart::ALL.len()],
}

impl AvatarHolds {
    /// Everything.
    pub const ALL: Self = Self {
        kind: Hold::Exact,
        style: true,
        ornateness: true,
        wear: true,
        finish: true,
        strange: true,
        cartoon: true,
        parts: [true; AvatarPart::ALL.len()],
    };

    /// These and `line`, or these without it.
    pub fn with(mut self, line: AvatarLine, held: bool) -> Self {
        match line {
            AvatarLine::Kind => self.kind = if held { Hold::Exact } else { Hold::Roll },
            AvatarLine::Style => self.style = held,
            AvatarLine::Ornateness => self.ornateness = held,
            AvatarLine::Wear => self.wear = held,
            AvatarLine::Finish => self.finish = held,
            AvatarLine::Strange => self.strange = held,
            AvatarLine::Cartoon => self.cartoon = held,
            AvatarLine::Part(part) => self.parts[part as usize] = held,
        }
        self
    }
}

/// What an avatar is made of.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AvatarRecipe {
    pub seed: u64,
    pub kind: AvatarKind,
    /// The theme a craft is built for. A person's shows in the clothes, once it
    /// is chosen ([`Self::restyled`]).
    pub style: ThemeArchetype,
    /// Plain to ornate, `0..1`: how much a craft carries.
    pub ornateness: f32,
    /// New to worn, `0..1`.
    pub wear: f32,
    pub finish: FinishRegister,
    /// Everyday to strange, `0..1`: whether a person has ears, a tail, horns,
    /// wings or an odd skin, and how much of it. Up to [`PLAIN`] as a plain
    /// seed has them, one person in fourteen.
    pub strange: f32,
    /// Realistic to cartoon, `0..1`: how large head, eyes, hands and feet are
    /// drawn. Up to [`PLAIN`] as a plain seed draws them.
    pub cartoon: f32,
    /// The number each [`AvatarPart`] is drawn from, by [`AvatarPart::ALL`].
    roots: [u64; AvatarPart::ALL.len()],
}

impl AvatarRecipe {
    /// The recipe `seed` says: exactly the avatar it always drew.
    pub fn for_seed(seed: u64) -> Self {
        let own = AvatarCharacter::for_seed(seed);
        Self {
            seed,
            kind: AvatarKind::drawn(&own, seed),
            style: own.style,
            ornateness: own.ornateness,
            wear: own.wear,
            finish: own.finish,
            strange: PLAIN,
            cartoon: PLAIN,
            roots: [seed; AvatarPart::ALL.len()],
        }
    }

    /// Another recipe, drawn from `seed` but for what `holds` keeps of this
    /// one. There always is one, whatever is held. What is drawn is chosen to
    /// go with what is kept: a craft her style builds, a skin the kept eyes
    /// belong to, clothes that suit a kept style.
    ///
    /// The two dials are a half of the time where a plain seed has them and
    /// otherwise anywhere above, so that a page of rolls has a fox and a robot
    /// among its people.
    pub fn rolled(&self, seed: u64, holds: &AvatarHolds) -> Self {
        let mut next = Self::for_seed(seed);
        let mut dice = ChaCha8Rng::seed_from_u64(seed ^ FIT_SALT);
        let mut dial = || {
            let (plain, above) = (unit_f32(&mut dice) < 0.5, unit_f32(&mut dice));
            // In hundredths, which is what a slider shows and a line says.
            if plain {
                PLAIN
            } else {
                (55.0 + 45.0 * above).round() / 100.0
            }
        };
        let (strange, cartoon) = (dial(), dial());

        let chassis = match holds.kind {
            Hold::Roll => next.kind.chassis(),
            Hold::Kind | Hold::Exact => self.kind.chassis(),
        };
        if holds.style {
            next.style = self.style;
        } else if let (Hold::Exact, AvatarKind::Craft(craft)) = (holds.kind, self.kind) {
            let weight = |style| craft.weight(style);
            next.style =
                pick_weighted(&ThemeArchetype::ALL, weight, &mut dice).unwrap_or(next.style);
        }
        next.kind = if holds.kind == Hold::Exact {
            self.kind
        } else {
            let own = AvatarCharacter {
                chassis,
                ..next.character()
            };
            AvatarKind::drawn(&own, seed)
        };
        next.strange = strange;
        next.cartoon = cartoon;
        for (held, mine, kept) in [
            (holds.ornateness, &mut next.ornateness, self.ornateness),
            (holds.wear, &mut next.wear, self.wear),
            (holds.strange, &mut next.strange, self.strange),
            (holds.cartoon, &mut next.cartoon, self.cartoon),
        ] {
            if held {
                *mine = kept;
            }
        }
        if holds.finish {
            next.finish = self.finish;
        }

        let held = |part: AvatarPart| holds.parts[part as usize].then(|| self.root(part));
        let root = if next.kind == AvatarKind::Person {
            rolled::root_beside(seed, &held)
        } else {
            seed
        };
        for part in AvatarPart::ALL {
            next.roots[part as usize] = held(part).unwrap_or(root);
        }
        if holds.style && held(AvatarPart::Clothes).is_none() {
            next.dress(root);
        }
        next
    }

    /// This recipe with one line drawn anew from `seed`, and every other as it
    /// is.
    pub fn redrawn(&self, line: AvatarLine, seed: u64) -> Self {
        Self {
            seed: self.seed,
            ..self.rolled(seed, &AvatarHolds::ALL.with(line, false))
        }
    }

    /// What "more like this" holds: all that is seen at once from afar - what
    /// it is, its style, its dials, of a person the frame, the age, the walk
    /// and what is strange about them. The rest is drawn anew.
    pub fn like_this(&self) -> AvatarHolds {
        let mut holds = AvatarHolds::ALL;
        for part in [
            AvatarPart::Build,
            AvatarPart::Face,
            AvatarPart::Colouring,
            AvatarPart::Hair,
            AvatarPart::Clothes,
        ] {
            holds.parts[part as usize] = false;
        }
        holds
    }

    /// This recipe in another style: a person changes for it, a craft is built
    /// for it.
    pub fn restyled(mut self, style: ThemeArchetype) -> Self {
        self.style = style;
        self.dress(self.root(AvatarPart::Clothes));
        self
    }

    /// This recipe with `part` drawn from `root` and every other as it is: how a
    /// look that was chosen is put on ([`crate::pds::avatar::looks`]).
    pub fn with_root(mut self, part: AvatarPart, root: u64) -> Self {
        self.roots[part as usize] = root;
        self
    }

    /// Clothes a person of its style would wear, the first found from `root`
    /// on that go with the rest of them.
    fn dress(&mut self, root: u64) {
        if self.kind == AvatarKind::Person {
            let beside = |part: AvatarPart| {
                (part != AvatarPart::Clothes).then_some(self.roots[part as usize])
            };
            self.roots[AvatarPart::Clothes as usize] =
                rolled::clothes_for(self.style, root, &beside);
        }
    }

    /// Whether some seed could draw its craft in its style. One that does not
    /// is drawn all the same.
    pub fn fits(&self) -> bool {
        self.kind.fits(self.style)
    }

    /// Whether this is a plain seed's own avatar, nothing about it chosen.
    pub fn is_plain(&self) -> bool {
        *self == Self::for_seed(self.seed)
    }

    /// The number `part` is drawn from.
    pub fn root(&self, part: AvatarPart) -> u64 {
        self.roots[part as usize]
    }

    /// The number the whole avatar's own key is made of, in the wardrobe: a
    /// plain seed's is the seed, as it always was, and no two recipes share
    /// one.
    pub fn key(&self) -> u64 {
        if self.is_plain() {
            self.seed
        } else {
            fnv1a_64(&self.line())
        }
    }

    /// The anchor its colours and its finishes are drawn for.
    fn character(&self) -> AvatarCharacter {
        let paint = self.root(AvatarPart::Colouring);
        AvatarCharacter {
            seed: self.root(AvatarPart::Build),
            paint,
            chassis: self.kind.chassis(),
            style: self.style,
            ornateness: self.ornateness,
            wear: self.wear,
            finish: self.finish,
            // The hue and its temperature are the paint's.
            ..AvatarCharacter::for_seed(paint)
        }
    }

    /// What the builders of the craft draw it from; of a rigged body only its
    /// walk is read. Only a person has a walk apart from the shape.
    pub fn vehicle(&self) -> AvatarSeed {
        AvatarSeed {
            character: self.character(),
            craft: self.kind.craft(),
            walk: self.root(match self.kind {
                AvatarKind::Person => AvatarPart::Walk,
                _ => AvatarPart::Build,
            }),
        }
    }

    /// The recipe as one line of text, which [`Self::read`] reads back the
    /// same: `151`, or `151:kind=boat/longship,wear=0.8`.
    pub fn line(&self) -> String {
        self.said(false)
    }

    /// [`Self::line`] with every line said, its seed's own as well: for a
    /// release whose seeds draw something else.
    pub fn line_in_full(&self) -> String {
        self.said(true)
    }

    fn said(&self, in_full: bool) -> String {
        use std::fmt::Write;
        let own = Self::for_seed(self.seed);
        let mut line = self.seed.to_string();
        let mut say = |name: &str, value: &dyn std::fmt::Display| {
            let mark = if line.contains(':') { ',' } else { ':' };
            let _ = write!(line, "{mark}{name}={value}");
        };
        if in_full || self.kind != own.kind {
            say("kind", &self.kind.written());
        }
        let restyled = self.style != own.style;
        if in_full || restyled {
            say("style", &word(self.style));
        }
        for (name, mine, own) in [
            ("ornate", self.ornateness, own.ornateness),
            ("wear", self.wear, own.wear),
            ("strange", self.strange, own.strange),
            ("cartoon", self.cartoon, own.cartoon),
        ] {
            if in_full || mine != own {
                say(name, &mine);
            }
        }
        if in_full || self.finish != own.finish {
            say("finish", &word(self.finish));
        }
        for (part, root) in AvatarPart::ALL.into_iter().zip(self.roots) {
            // A style alone chooses clothes ([`Self::with`]), so these are said.
            let worn = part == AvatarPart::Clothes && (in_full || restyled);
            if root != self.seed || worn {
                say(part.seed_name(), &root);
            }
        }
        line
    }

    /// The recipe a line of text says ([`Self::line`]). Only the seed has to
    /// be there; what this release does not know is passed over.
    pub fn read(line: &str) -> Result<Self, String> {
        let (seed, lines) = line.split_once(':').unwrap_or((line, ""));
        let seed = seed.trim();
        let seed = seed
            .parse()
            .map_err(|_| format!("{seed:?} is no seed, a whole number"))?;
        Ok(Self::for_seed(seed).with(lines))
    }

    /// This recipe with some of its lines said: `kind=boat,wear=0.8`. Names and
    /// kinds are read large or small, with or without their hyphens. A style
    /// said without a word about clothes chooses some that suit it.
    ///
    /// What is said need not fit what is not, and a name or a value this
    /// release does not know leaves the line as it was: somebody else's recipe
    /// gives the avatar next to theirs, not a refusal.
    pub fn with(mut self, lines: &str) -> Self {
        let lines: Vec<(String, &str)> = lines
            .split(',')
            .filter_map(|line| line.split_once('='))
            .map(|(name, value)| (plain(name.trim()), value.trim()))
            .collect();
        let said = |name: &str| {
            let name = plain(name);
            let line = lines.iter().rev().find(|(said, _)| *said == name);
            line.map(|&(_, value)| value)
        };
        let dial = |name: &str| {
            let value = said(name)?.parse::<f32>().ok()?;
            value.is_finite().then(|| value.clamp(0.0, 1.0))
        };
        for part in AvatarPart::ALL {
            if let Some(root) = said(part.seed_name()).and_then(|root| root.parse().ok()) {
                self.roots[part as usize] = root;
            }
        }
        for (name, mine) in [
            ("ornate", &mut self.ornateness),
            ("wear", &mut self.wear),
            ("strange", &mut self.strange),
            ("cartoon", &mut self.cartoon),
        ] {
            if let Some(value) = dial(name) {
                *mine = value;
            }
        }
        for finish in [FinishRegister::Bold, FinishRegister::Naturalistic] {
            if said("finish").is_some_and(|said| plain(said) == word(finish)) {
                self.finish = finish;
            }
        }
        let style = said("style").and_then(|said| {
            ThemeArchetype::ALL
                .into_iter()
                .find(|&style| word(style) == plain(said))
        });
        self.style = style.unwrap_or(self.style);
        // Last but for the clothes: a craft said by her family alone is drawn
        // in the style and the shape that were said.
        if let Some(kind) = said("kind").and_then(|said| AvatarKind::read(said, &self.character()))
        {
            self.kind = kind;
        }
        if style.is_some() && said(AvatarPart::Clothes.seed_name()).is_none() {
            self.dress(self.root(AvatarPart::Clothes));
        }
        self
    }
}
