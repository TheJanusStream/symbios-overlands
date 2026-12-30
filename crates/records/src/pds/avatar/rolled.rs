//! The engine body of an [`AvatarRecipe`]: a person, a beast or a bird put
//! together of parts, each as the engine rolls it for the part's own number.
//!
//! The engine rolls a whole body from one seed, each axis from a stream of its
//! own name, and some of them read others: hair greys with the age and goes
//! with the skin, an outfit keeps clear of it. So a part is not drawn into the
//! body it ends up on, which would make it another part there; it is taken
//! from the whole body its number rolls, its donor. A body whose parts all have
//! one number is that number's own, and is made without this.
//!
//! What goes together is then a matter of the numbers: [`root_beside`] and
//! [`clothes_for`] try a few made from a seed, and take the first whose person
//! is near enough to those already chosen.

use symbios_avatar::dress::{GarmentParams, NONE, OutfitParams};
use symbios_avatar::extras::Slider;
use symbios_avatar::hair::ScalpStyle;
use symbios_avatar::plan::{Category, CompositePriors, Rolls};
use symbios_avatar::{Archetype, Composites, Extra, LockSet};

use super::wardrobe::{EngineAvatarRecord, engine_default_for_seed};
use crate::seeded::ThemeArchetype;
use crate::seeded::avatar::breed::Breed;
use crate::seeded::avatar::recipe::{AvatarKind, AvatarLine, AvatarPart, AvatarRecipe, PLAIN};

/// The engine body `recipe` says, `None` for a craft.
pub fn body(recipe: &AvatarRecipe) -> Option<EngineAvatarRecord> {
    let roots = AvatarPart::of(recipe.kind).iter();
    let own = roots.clone().all(|&part| {
        part == AvatarPart::Walk || recipe.root(part) == recipe.root(AvatarPart::Build)
    });
    let mut body = if own {
        donor(recipe.kind, recipe.root(AvatarPart::Build))?
    } else {
        put_together(recipe)?
    };
    let (strange, cartoon) = (above(recipe.strange), above(recipe.cartoon));
    if strange > 0.0 && AvatarLine::Strange.shows_on(recipe.kind) {
        make_strange(&mut body, recipe.root(AvatarPart::Extras), strange);
    }
    if cartoon > 0.0 {
        draw_as_cartoon(&mut body, cartoon);
    }
    // Onto the wire's grid, once more where something was set: the record is
    // compared by value with what a peer reads.
    body.sanitize();
    Some(body)
}

/// How far a dial stands above where a plain seed has it, `0..=1`.
pub(super) fn above(dial: f32) -> f32 {
    ((dial - PLAIN) / (1.0 - PLAIN)).clamp(0.0, 1.0)
}

/// The whole body `root` rolls as `kind`: of a person what a plain seed gives,
/// of a beast that of its own family, whichever the number itself would draw.
pub(super) fn donor(kind: AvatarKind, root: u64) -> Option<EngineAvatarRecord> {
    match kind {
        AvatarKind::Person => Some(engine_default_for_seed(root)),
        AvatarKind::Animal(breed) => Some(of_breed(breed, root)),
        AvatarKind::Craft(_) => None,
    }
}

/// `root`'s roll of an animal of `breed`. The breed is under the frame's lock.
fn of_breed(breed: Breed, root: u64) -> EngineAvatarRecord {
    let mut body = EngineAvatarRecord::new("Wanderer", Archetype::Animal(breed.params()));
    body.locks = LockSet::NONE.with(Category::Frame);
    body.reroll(root as i64);
    body.locks = LockSet::NONE;
    body.sanitize();
    body
}

/// The body whose parts are of several numbers.
fn put_together(recipe: &AvatarRecipe) -> Option<EngineAvatarRecord> {
    // Most parts share a number: each donor is rolled once.
    let mut donors: Vec<(u64, EngineAvatarRecord)> = Vec::new();
    let mut from = |part: AvatarPart| {
        let root = recipe.root(part);
        let at = match donors.iter().position(|(known, _)| *known == root) {
            Some(at) => at,
            None => {
                donors.push((root, donor(recipe.kind, root)?));
                donors.len() - 1
            }
        };
        Some(donors[at].1.clone())
    };
    let shape = from(AvatarPart::Build)?;
    let head = from(AvatarPart::Face)?;
    let paint = from(AvatarPart::Colouring)?;
    let mut body = shape.clone();
    body.skin = paint.skin;
    body.eyes = head.eyes;
    body.face = head.face;
    let of_the_face = head.seed;
    match (&mut body.archetype, head.archetype, paint.archetype) {
        (Archetype::Humanoid(mine), Archetype::Humanoid(head), _) => {
            mine.head_size = head.head_size;
            mine.head_breadth = head.head_breadth;
            mine.face_length = head.face_length;
            let frame = from(AvatarPart::Frame)?;
            if let Archetype::Humanoid(frame) = frame.archetype {
                mine.height = frame.height;
                mine.shoulder_width = frame.shoulder_width;
                mine.hip_width = frame.hip_width;
            }
            body.composites.femininity = frame.composites.femininity;
            body.composites.age = from(AvatarPart::Age)?.composites.age;
            body.hair = from(AvatarPart::Hair)?.hair;
            body.outfit = from(AvatarPart::Clothes)?.outfit;
            body.outfit.head = from(AvatarPart::Hat)?.outfit.head;
            body.extras = extras_of(&body, recipe.root(AvatarPart::Extras));
            clear_the_back(&mut body);
            // The engine makes a face somebody's from the record's own seed.
            body.seed = of_the_face;
        }
        (Archetype::Animal(mine), Archetype::Animal(head), Archetype::Animal(paint)) => {
            let (own, its) = (&mut mine.traits, head.traits);
            (own.head, own.muzzle, own.eyes, own.ears) = (its.head, its.muzzle, its.eyes, its.ears);
            mine.coat = paint.coat;
            mine.colours = paint.colours;
            mine.marks = paint.marks;
            // A bird has neither: how full its feathers are is of its shape.
            let has = |part| AvatarPart::of(recipe.kind).contains(&part);
            if has(AvatarPart::Hair)
                && let Archetype::Animal(fur) = from(AvatarPart::Hair)?.archetype
            {
                mine.traits.fur = fur.traits.fur;
            }
            if has(AvatarPart::Extras) {
                body.extras = extras_of(&body, recipe.root(AvatarPart::Extras));
            }
        }
        _ => return None,
    }
    Some(body)
}

/// What `root` gives `body` that nobody is born with. Fur takes the colour of
/// the hair it is given, so a cat keeps its ears through another head of hair
/// and dyes them with it.
pub(super) fn extras_of(body: &EngineAvatarRecord, root: u64) -> Vec<Extra> {
    let mut other = body.clone();
    other.locks = Category::ALL
        .into_iter()
        .filter(|&category| category != Category::Extras)
        .fold(LockSet::NONE, LockSet::with);
    other.reroll(root as i64);
    other.extras
}

/// Whether `root` gives anybody anything at all, which the engine draws first
/// and on this stream: asked before a body is rolled for it. An animal that is
/// born with horns or wings gets no others all the same.
pub(super) fn has_extras(kind: AvatarKind, root: u64) -> bool {
    let one_in = match kind {
        AvatarKind::Animal(_) => 12.0,
        _ => 14.0,
    };
    Rolls::new(root as i64).chance("extras.any", 1.0 / one_in)
}

/// No cloak and no hood lies on a back that is taken: the engine dresses a
/// person so, and here wings may have come to clothes of another number.
pub(super) fn clear_the_back(body: &mut EngineAvatarRecord) {
    let taken = body
        .extras
        .iter()
        .any(|piece| place_of(&piece.kind) == Place::Back);
    let hooded = matches!(
        body.outfit.over.style.as_str(),
        "cloak" | "hoodie" | "parka" | "raincoat"
    );
    if taken && hooded {
        body.outfit.over.style = NONE.to_owned();
    }
}

/// Where on a person a piece is, from what is met first to what is met last as
/// somebody gets stranger.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Place {
    Ears,
    Tail,
    Crown,
    Face,
    Teeth,
    Eyes,
    Feet,
    Limbs,
    Back,
    Around,
    Skin,
}

fn place_of(kind: &str) -> Place {
    match kind {
        "ears" => Place::Ears,
        "tail" => Place::Tail,
        "horns" | "unicorn" | "antlers" | "antennae" | "crown" | "crystals" | "halo" => {
            Place::Crown
        }
        "facepaint" | "mask" | "brow" | "tech" => Place::Face,
        "teeth" => Place::Teeth,
        "eyes" => Place::Eyes,
        "feet" => Place::Feet,
        "claws" | "limbs" | "shoulders" | "fins" => Place::Limbs,
        "wings" | "cape" | "spines" | "machines" | "quills" => Place::Back,
        "mane" | "beak" | "whiskers" | "trunk" | "tusks" | "nose horn" => Place::Face,
        "brush" | "tail end" => Place::Tail,
        "aura" | "flames" | "spell" | "familiar" => Place::Around,
        _ => Place::Skin,
    }
}

/// How many numbers are asked for one with extras: one in fourteen has some, so
/// one in ten million persons stays plain.
const STRANGE_TRIES: u64 = 220;

/// How many pieces of other kins the strangest person has beside their own.
const OF_OTHERS: usize = 3;

/// Makes a person strange, `t` of the way, always more with a greater `t`: up
/// to the middle the pieces of one kin come one after another, ears and tails
/// first and an odd skin last; from there on some of others join them; and all
/// of them grow. Whoever has extras already keeps every one, and an animal has
/// some if its species is born with them.
pub(super) fn make_strange(body: &mut EngineAvatarRecord, root: u64, t: f32) {
    let born = adorned(body);
    let kind = match &body.archetype {
        Archetype::Animal(params) => AvatarKind::Animal(Breed::of(params)),
        _ => AvatarKind::Person,
    };
    let mut others = (1..=STRANGE_TRIES)
        .map(|k| nth(root, k))
        .filter(|&root| has_extras(kind, root));
    let (mut pieces, own) = if !born.is_empty() && body.extras.is_empty() {
        let count = born.len();
        (born, count)
    } else if body.extras.is_empty() {
        let Some(kin) = others.next() else { return };
        (extras_of(body, kin), 1)
    } else {
        (body.extras.clone(), body.extras.len())
    };
    if own == 1 {
        pieces.sort_by_key(|piece| place_of(&piece.kind));
    }
    let of_kin = (pieces.len() as f32 * (t * 2.0).min(1.0)).ceil() as usize;
    pieces.truncate(of_kin.max(own));
    let of_others = (((t * 2.0 - 1.0).max(0.0) * OF_OTHERS as f32).round()) as usize;
    let wanted = pieces.len() + of_others;
    if of_others > 0 {
        for root in others.take(6) {
            let mut more = extras_of(body, root);
            more.sort_by_key(|piece| place_of(&piece.kind));
            for piece in more {
                let place = place_of(&piece.kind);
                if pieces.len() < wanted && pieces.iter().all(|had| place_of(&had.kind) != place) {
                    pieces.push(piece);
                }
            }
        }
    }
    for piece in &mut pieces {
        let sized = symbios_avatar::extras::kinds()
            .chain(symbios_avatar::extras::animal_kinds())
            .find(|kind| kind.name == piece.kind)
            .and_then(|kind| kind.style(&piece.style))
            .is_some_and(|style| {
                style
                    .sliders
                    .iter()
                    .any(|(slider, _)| *slider == Slider::Size)
            });
        if sized {
            piece.size += 1.2 * t;
        }
        // The engine (0.27.1) adds to which of its star charts this is as to a
        // number without a sign, and a build that checks its sums stops there.
        if piece.style == "constellation" {
            piece.detail = piece.detail.abs();
        }
    }
    body.extras = pieces;
    clear_the_back(body);
}

/// The horns, the wings and the like an animal's species is born with; its mane
/// and its whiskers are nothing strange.
fn adorned(body: &EngineAvatarRecord) -> Vec<Extra> {
    let Archetype::Animal(params) = &body.archetype else {
        return Vec::new();
    };
    let born = Breed::pure(params.kind()).born().into_iter();
    born.map(|own| own.extra()).collect()
}

/// Draws a body `t` of the way to a cartoon: a large head with large eyes, large
/// hands and feet on shorter limbs, and the face of one. On top of what the body
/// is, so that two people stay two.
fn draw_as_cartoon(body: &mut EngineAvatarRecord, t: f32) {
    body.eyes.size += 0.5 * t;
    match &mut body.archetype {
        Archetype::Humanoid(params) => {
            params.head_size += 1.6 * t;
            params.extremity_size += 1.2 * t;
            params.limb_length -= 0.7 * t;
            params.neck_length -= 0.4 * t;
            let face = &mut body.face;
            face.style += (symbios_avatar::face::STYLE_RANGE.1 - face.style) * t;
            face.likeness += 0.6 * t;
        }
        Archetype::Animal(params) => {
            // A cub's head on what it is grown into.
            let traits = &mut params.traits;
            traits.young += (1.0 - traits.young) * 0.8 * t;
            traits.eyes += 0.5 * t;
            traits.head += 0.3 * t;
        }
        // Whatever an older build saved is a species since it was read.
        _ => {}
    }
}

/// Another number, the `k`th made from `root`; the first is `root` itself.
pub(super) fn nth(root: u64, k: u64) -> u64 {
    if k == 0 {
        return root;
    }
    // splitmix: whole numbers mixed, the same everywhere.
    let mut z = root.wrapping_add(k.wrapping_mul(0x9E37_79B9_7F4A_7C15));
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// What the engine reads of a person while it draws their other parts: the
/// frame, the age, the depth of the skin.
#[derive(Clone, Copy)]
struct Look([f32; 3]);

/// How far two of each may lie apart and still go together: a beard on a frame,
/// grey hair and an age, light eyes in a skin.
const NEAR: [f32; 3] = [0.5, 14.0, 0.22];

impl Look {
    /// What `root` draws them as, without rolling the body.
    fn of(root: u64) -> Self {
        let rolls = Rolls::new(root as i64);
        let mut drawn = Composites::default();
        for category in [Category::Frame, Category::Age] {
            drawn.reroll(category, &rolls, &CompositePriors::PERSON);
        }
        let melanin = rolls.range("skin.melanin", 0.0, 1.0);
        Self([drawn.femininity, drawn.age as f32, melanin])
    }

    /// Which of the three `part` is, or was drawn for.
    fn read_by(part: AvatarPart) -> [bool; 3] {
        match part {
            AvatarPart::Frame => [true, false, false],
            AvatarPart::Age => [false, true, false],
            AvatarPart::Build => [true, true, false],
            AvatarPart::Hair => [true, true, true],
            AvatarPart::Clothes => [true, false, true],
            // A hat keeps clear of the hair ([`hat_for`]) and of nothing here.
            AvatarPart::Hat => [false; 3],
            AvatarPart::Face | AvatarPart::Colouring => [false, false, true],
            AvatarPart::Extras | AvatarPart::Walk => [false; 3],
        }
    }
}

/// The numbers of a person's parts, `None` for one still to be drawn.
pub(super) type Chosen<'a> = &'a dyn Fn(AvatarPart) -> Option<u64>;

/// How ill parts of `root` would go with those already `chosen`; nought is well.
pub(super) struct Beside {
    held: Vec<([bool; 3], Look)>,
}

impl Beside {
    pub(super) fn new(chosen: Chosen<'_>, open: impl Fn(AvatarPart) -> bool) -> Self {
        let mut asked = [false; 3];
        for part in AvatarPart::ALL.into_iter().filter(|&part| open(part)) {
            for (asked, read) in asked.iter_mut().zip(Look::read_by(part)) {
                *asked |= read;
            }
        }
        let held = AvatarPart::ALL.into_iter().filter_map(|part| {
            let root = chosen(part)?;
            let mut read = Look::read_by(part);
            for (read, asked) in read.iter_mut().zip(asked) {
                *read &= asked;
            }
            read.contains(&true).then(|| (read, Look::of(root)))
        });
        Self {
            held: held.collect(),
        }
    }

    pub(super) fn misfit(&self, root: u64) -> f32 {
        let look = Look::of(root);
        let mut ill = 0.0;
        for (read, held) in &self.held {
            for at in 0..3 {
                if read[at] {
                    ill += ((look.0[at] - held.0[at]).abs() / NEAR[at] - 1.0).max(0.0);
                }
            }
        }
        ill
    }
}

/// How many numbers a roll may try. Each costs a few draws and no body.
const TRIES: u64 = 256;

/// The number a person's parts not yet `chosen` are drawn from: `seed`, or the
/// first made from it whose person goes with what is chosen, or where that is at
/// odds with itself the one that goes best.
pub fn root_beside(seed: u64, chosen: Chosen<'_>) -> u64 {
    let beside = Beside::new(chosen, |part| chosen(part).is_none());
    let mut best = (f32::MAX, seed);
    for root in (0..TRIES).map(|k| nth(seed, k)) {
        if beside.held.is_empty() {
            break;
        }
        let ill = beside.misfit(root);
        if ill < best.0 {
            best = (ill, root);
        }
        if ill == 0.0 {
            break;
        }
    }
    best.1
}

/// What a person can be dressed as, as the engine has it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Dressed {
    Everyday,
    /// For a feast, or as people dress elsewhere: a gown, a kimono, a poncho.
    Feast,
    /// A tunic, armour, a cloak; a robe.
    Fabled,
    /// A suit with lights on it.
    Distant,
}

impl Dressed {
    /// As what `root` dresses somebody, on the engine's own streams: a robe is
    /// rare, and rolling a body for each number to find one would take
    /// milliseconds.
    pub(super) fn of(root: u64) -> Self {
        let rolls = Rolls::new(root as i64);
        if !rolls.chance(
            "outfit.look",
            if has_extras(AvatarKind::Person, root) {
                0.62
            } else {
                0.045
            },
        ) {
            return if rolls.chance("outfit.feast", 0.10) {
                Self::Feast
            } else {
                Self::Everyday
            };
        }
        match rolls.pick("outfit.fabulous", &[44.0, 26.0, 30.0]) {
            2 => Self::Distant,
            _ => Self::Fabled,
        }
    }

    /// As what people of `style` go: each of these, as often as it is rolled.
    fn in_style(style: ThemeArchetype) -> &'static [Self] {
        use ThemeArchetype::*;
        match style {
            AncientClassical | Medieval | Nordic | Fantasy => &[Self::Fabled],
            FeudalJapan | Mesoamerican | GothicHorror | Pirate => &[Self::Feast, Self::Fabled],
            Cyberpunk | SpaceOutpost | AlienOrganic | AlienMonolithic | Solarpunk => {
                &[Self::Distant]
            }
            Steampunk | WildWest => &[Self::Everyday, Self::Feast],
            _ => &[Self::Everyday],
        }
    }
}

/// Whether these clothes are what somebody of `style` would put on.
fn suits(outfit: &OutfitParams, style: ThemeArchetype) -> bool {
    use ThemeArchetype::*;
    let [top, over, legs, shoes, ..] = outfit.slots().map(|worn| worn.style.as_str());
    let bare = over == NONE;
    let boots = matches!(shoes, "boots" | "tallboots" | "cowboy" | "rainboots");
    match style {
        AncientClassical => {
            matches!(top, "tunic" | "dress") && !matches!(over, "mail" | "kimono" | "plate")
        }
        // A caftan is for somebody who knows spells.
        Medieval | Nordic => over != "kimono" && !matches!(top, "pirate" | "caftan"),
        Fantasy => over != "kimono" && top != "pirate",
        FeudalJapan => matches!(over, "kimono" | "gi") || legs == "hakama",
        Mesoamerican => over == "poncho" || (top == "tunic" && matches!(over, NONE | "cloak")),
        GothicHorror => matches!(over, "tailcoat" | "corset" | "cloak" | "robe") || top == "gown",
        Pirate => top == "pirate",
        ModernCity => matches!(
            over,
            "jacket"
                | "coat"
                | "overcoat"
                | "waistcoat"
                | "blazer"
                | "trench"
                | "biker"
                | "puffer"
                | "bomber"
                | "raincoat"
        ),
        CivicCampus => matches!(
            over,
            "jacket"
                | "coat"
                | "overcoat"
                | "waistcoat"
                | "blazer"
                | "trench"
                | "cardigan"
                | "labcoat"
        ),
        Suburban => {
            matches!(over, "hoodie" | "shirt" | "cardigan" | "denim" | "bomber")
                || (bare && matches!(top, "sweater" | "polo" | "turtleneck" | "jersey"))
        }
        RuralFarmland => {
            matches!(legs, "dungarees" | "jumpsuit")
                || over == "apron"
                || (boots && (over == "shirt" || matches!(legs, "longskirt" | "cargo")))
        }
        IndustrialPark => {
            legs == "jumpsuit"
                || (boots
                    && matches!(legs, "cargo" | "jeans" | "dungarees")
                    && !matches!(over, "coat" | "trench" | "blazer" | "cardigan" | "labcoat"))
        }
        CoastalResort => {
            bare && (matches!(top, "tank" | "dress" | "sundress")
                || shoes == "sandals"
                || outfit.trousers.length < 0.5)
        }
        Roadside => matches!(over, "jacket" | "denim" | "biker" | "bomber") && legs == "jeans",
        SportsRec => {
            matches!(shoes, "sneakers" | "hightops")
                && (matches!(over, "hoodie" | "bomber")
                    || legs == "joggers"
                    || (bare && matches!(top, "tank" | "tee" | "polo" | "jersey")))
        }
        Steampunk => {
            matches!(over, "corset" | "tailcoat")
                || (matches!(over, "waistcoat" | "overcoat" | "coat") && boots)
        }
        PostApoc => boots && matches!(legs, "cargo" | "jumpsuit"),
        WildWest => {
            over == "poncho"
                || (shoes == "cowboy" && matches!(over, NONE | "denim"))
                || (boots && matches!(over, "waistcoat" | "shirt" | "overcoat"))
        }
        _ => true,
    }
}

/// A garment that says a style at once and is seldom met by drawing numbers:
/// some of its people are given it on purpose.
struct Telling {
    /// Of a hundred people, how many are asked to wear it.
    often: u64,
    dressed: Dressed,
    /// Whether a number may draw it, on the engine's own streams: rolling a body
    /// for every number would take too long.
    may: fn(&Rolls) -> bool,
    slot: usize,
    garment: &'static str,
}

impl Telling {
    const fn new(
        often: u64,
        dressed: Dressed,
        (slot, garment): (usize, &'static str),
        may: fn(&Rolls) -> bool,
    ) -> Self {
        Self {
            often,
            dressed,
            may,
            slot,
            garment,
        }
    }

    fn of(style: ThemeArchetype) -> Option<Self> {
        use ThemeArchetype::*;
        const LEGS: usize = 2;
        let jumpsuit = |often| {
            Self::new(often, Dressed::Everyday, (LEGS, "jumpsuit"), |rolls| {
                rolls.chance("outfit.more.jumpsuit", 0.38)
            })
        };
        Some(match style {
            AncientClassical => Self::new(40, Dressed::Feast, (1, "toga"), |_| true),
            FeudalJapan => Self::new(40, Dressed::Feast, (LEGS, "hakama"), |_| true),
            Medieval => Self::new(25, Dressed::Fabled, (1, "plate"), |rolls| {
                rolls.chance("outfit.more.plate", 0.45)
            }),
            IndustrialPark => jumpsuit(35),
            SpaceOutpost => jumpsuit(25),
            RuralFarmland => Self::new(20, Dressed::Everyday, (1, "apron"), |rolls| {
                rolls.pick("outfit.more.work", &[95.0, 2.6, 2.4]) == 1
            }),
            CivicCampus => Self::new(25, Dressed::Everyday, (1, "labcoat"), |rolls| {
                rolls.pick("outfit.more.work", &[95.0, 2.6, 2.4]) == 2
            }),
            SportsRec => Self::new(35, Dressed::Everyday, (0, "jersey"), |rolls| {
                rolls.chance("outfit.more.jersey", 0.12)
            }),
            _ => return None,
        })
    }

    fn is_worn(&self, outfit: &OutfitParams) -> bool {
        outfit.slots()[self.slot].style == self.garment
    }
}

/// How many numbers are asked for clothes of a style, and how many of them may
/// have a body rolled to look at them.
const CLOTHES_TRIES: u64 = 6000;
const CLOTHES_LOOKED_AT: usize = 60;

/// The number of clothes that people of `style` would wear and that go with the
/// `chosen` parts of a person, the first from `root` on; `root` where none is
/// found.
pub fn clothes_for(style: ThemeArchetype, root: u64, chosen: Chosen<'_>) -> u64 {
    let beside = Beside::new(chosen, |part| part == AvatarPart::Clothes);
    let first = |may: &dyn Fn(u64) -> bool, is_it: &dyn Fn(&OutfitParams) -> bool| {
        (0..CLOTHES_TRIES)
            .map(|k| nth(root, k))
            .filter(|&root| may(root) && beside.misfit(root) == 0.0)
            .take(CLOTHES_LOOKED_AT)
            .find(|&root| is_it(&engine_default_for_seed(root).outfit))
    };
    let telling = Telling::of(style)
        .filter(|telling| nth(root, TELLING_FROM) % 100 < telling.often)
        .and_then(|telling| {
            let may = |root| {
                Dressed::of(root) == telling.dressed && (telling.may)(&Rolls::new(root as i64))
            };
            first(&may, &|outfit| telling.is_worn(outfit))
        });
    let kinds = Dressed::in_style(style);
    telling
        .or_else(|| {
            first(&|root| kinds.contains(&Dressed::of(root)), &|outfit| {
                suits(outfit, style)
            })
        })
        .unwrap_or(root)
}

/// Which of the numbers made from one decide whether somebody wears what tells
/// a style, and which hat.
const TELLING_FROM: u64 = 0x2151_0001;
const HAT_FROM: u64 = 0x2151_0002;

/// Numbers whose people wear each hat. The rarest is drawn by one number in a
/// thousand, too few to look for while somebody waits; a test holds each to its
/// hat, and `print_who_wears_which_hat` finds them anew after the engine drew
/// otherwise.
pub(super) const HAT_WEARERS: [(&str, [u64; 8]); 15] = [
    ("beanie", [40, 41, 88, 114, 130, 139, 159, 162]),
    ("cap", [17, 42, 84, 404, 458, 577, 579, 774]),
    ("beret", [83, 123, 184, 200, 323, 496, 553, 727]),
    ("bucket", [39, 205, 502, 1170, 1505, 1525, 1924, 2076]),
    ("straw", [79, 152, 370, 399, 475, 479, 724, 877]),
    ("felt", [51, 244, 263, 374, 524, 712, 739, 792]),
    ("furhat", [570, 729, 1381, 1562, 1573, 1706, 1711, 2035]),
    ("tophat", [57, 870, 874, 1084, 1207, 1503, 3887, 4287]),
    ("turban", [109, 118, 246, 295, 654, 1242, 1283, 1811]),
    ("headscarf", [99, 165, 290, 363, 449, 452, 456, 586]),
    ("sedge", [230, 305, 582, 689, 1105, 1133, 2234, 2328]),
    ("tricorne", [48, 67, 325, 466, 697, 849, 1031, 1312]),
    ("wizard", [332, 403, 969, 1293, 1963, 1990, 2667, 3256]),
    ("helm", [18, 316, 932, 1033, 1334, 1401, 1966, 2049]),
    ("kabuto", [1175, 1698, 3057, 3154, 4471, 5202, 5667, 6519]),
];

/// The hats people of `style` wear to these clothes, and how many of a hundred
/// wear one. A hat stays a surprise: most go without.
fn hats_of(style: ThemeArchetype, outfit: &OutfitParams) -> (u64, &'static [&'static str]) {
    use ThemeArchetype::*;
    let [_, over, legs, ..] = outfit.slots().map(|worn| worn.style.as_str());
    let armed = matches!(over, "breastplate" | "mail" | "plate");
    match style {
        AncientClassical | Medieval | Nordic | Fantasy if armed => (40, &["helm"]),
        Fantasy if over == "robe" => (45, &["wizard"]),
        Nordic if over != "robe" => (30, &["furhat"]),
        FeudalJapan if legs == "hakama" => (20, &["sedge", "kabuto"]),
        FeudalJapan => (10, &["sedge"]),
        Mesoamerican if over == "poncho" => (35, &["straw"]),
        Pirate => (25, &["tricorne"]),
        Steampunk | GothicHorror
            if matches!(over, "tailcoat" | "corset" | "waistcoat" | "overcoat") =>
        {
            (35, &["tophat"])
        }
        WildWest => (35, &["felt"]),
        RuralFarmland => (30, &["straw", "straw", "cap"]),
        CoastalResort => (25, &["straw", "bucket"]),
        IndustrialPark => (25, &["cap", "beanie"]),
        SportsRec | Roadside => (25, &["cap"]),
        PostApoc => (25, &["beanie", "cap"]),
        _ => (0, &[]),
    }
}

/// Whether a hat does a head of hair no harm: what stands high or is put up on
/// the crown is there to be seen. The engine rolls no hat on these either.
fn takes_a_hat(hair: &ScalpStyle) -> bool {
    !matches!(
        hair,
        ScalpStyle::Afro { .. }
            | ScalpStyle::Crest { .. }
            | ScalpStyle::Bun { .. }
            | ScalpStyle::TopKnot
            | ScalpStyle::Coily
    )
}

/// The number of the hat of somebody in the clothes and the hair of these two
/// numbers: that of the clothes themselves, one people of `style` wear to them
/// now and then, or none on hair that would suffer under it.
pub fn hat_for(style: Option<ThemeArchetype>, clothes: u64, hair: u64) -> u64 {
    if style.is_none() && clothes == hair {
        return clothes;
    }
    let outfit = engine_default_for_seed(clothes).outfit;
    let has_one = outfit.head.style != NONE;
    if !takes_a_hat(&engine_default_for_seed(hair).hair.scalp.style) {
        let bare = |root: &u64| engine_default_for_seed(*root).outfit.head.style == NONE;
        let mut others = (0..TRIES).map(|k| nth(clothes, k));
        return others.find(bare).unwrap_or(clothes);
    }
    let Some(style) = style.filter(|_| !has_one) else {
        return clothes;
    };
    let dice = nth(clothes, HAT_FROM);
    let (often, hats) = hats_of(style, &outfit);
    if hats.is_empty() || dice % 100 >= often {
        return clothes;
    }
    let hat = hats[(dice / 100) as usize % hats.len()];
    let wearers = HAT_WEARERS.iter().find(|(name, _)| *name == hat);
    let Some((_, wearers)) = wearers else {
        return clothes;
    };
    // Of a few the one whose colour goes best with the rest.
    let from = (dice / 1000) as usize;
    let few = (0..4).map(|k| wearers[(from + k) % wearers.len()]);
    let ill = |root: &u64| clash(&engine_default_for_seed(*root).outfit.head, &outfit);
    few.min_by(|a, b| ill(a).total_cmp(&ill(b)))
        .unwrap_or(clothes)
}

/// Another number for a hat to the `clothes` that stay: from `root` on the first
/// whose people are dressed for the same sort of day.
pub fn hat_like(clothes: u64, root: u64) -> u64 {
    let sort = Dressed::of(clothes);
    let mut roots = (0..TRIES).map(|k| nth(root, k));
    roots
        .find(|&root| Dressed::of(root) == sort)
        .unwrap_or(root)
}

/// How ill a hat's colour goes with an outfit: how far it is from the nearest
/// that is worn. A quiet one goes with everything.
pub(super) fn clash(hat: &GarmentParams, outfit: &OutfitParams) -> f32 {
    let spread = |rgb: [f32; 3]| {
        rgb.iter().copied().fold(f32::MIN, f32::max) - rgb.iter().copied().fold(f32::MAX, f32::min)
    };
    let far = |a: [f32; 3], b: [f32; 3]| {
        let sum: f32 = a.iter().zip(b).map(|(a, b)| (a - b).powi(2)).sum();
        sum.sqrt()
    };
    let [top, over, legs, shoes, ..] = outfit.slots();
    let worn = [top, over, legs, shoes].into_iter();
    let worn = worn.filter(|garment| garment.style != NONE);
    let colours = worn.flat_map(|garment| [Some(garment.colour), garment.accent]);
    let nearest = colours
        .flatten()
        .map(|own| far(hat.colour, own))
        .fold(1.0f32, f32::min);
    nearest.min(0.10 + spread(hat.colour))
}

/// Whether somebody in everyday clothes may wear a hat by `root`: the engine
/// draws that first, oftener in the cold, and on this stream.
pub(super) fn may_wear_a_hat(root: u64) -> bool {
    Dressed::of(root) != Dressed::Everyday || Rolls::new(root as i64).chance("outfit.hat", 0.26)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What is asked of the engine's streams before a body is rolled is so: no
    /// number is passed over that would have drawn it.
    #[test]
    fn nothing_is_passed_over_that_would_have_been_worn() {
        let mut met = [0; 2];
        for root in 0..6000 {
            let outfit = engine_default_for_seed(root).outfit;
            let rolls = Rolls::new(root as i64);
            if outfit.head.style != NONE {
                assert!(may_wear_a_hat(root), "{root}: {}", outfit.head.style);
                met[0] += 1;
            }
            for style in ThemeArchetype::ALL {
                if let Some(telling) = Telling::of(style)
                    && telling.is_worn(&outfit)
                {
                    assert!((telling.may)(&rolls), "{root}: {}", telling.garment);
                    assert_eq!(Dressed::of(root), telling.dressed, "{root}");
                    met[1] += 1;
                }
            }
        }
        assert!(met[0] > 300 && met[1] > 100, "{met:?}");
    }

    #[test]
    fn who_is_said_to_wear_a_hat_wears_it() {
        let hats: Vec<&str> = HAT_WEARERS.iter().map(|(hat, _)| *hat).collect();
        assert_eq!(hats, symbios_avatar::dress::HEADS[1..]);
        for (hat, wearers) in HAT_WEARERS {
            for root in wearers {
                let worn = engine_default_for_seed(root).outfit.head.style;
                assert_eq!(worn, hat, "{root}: run print_who_wears_which_hat");
            }
        }
    }

    /// PRINT-ONLY: the table of [`HAT_WEARERS`].
    /// `cargo test --profile test-release -p overlands-records --lib print_who_wears -- --ignored --nocapture`.
    #[test]
    #[ignore = "prints a table"]
    fn print_who_wears_which_hat() {
        let mut found: Vec<(&str, Vec<u64>)> = symbios_avatar::dress::HEADS[1..]
            .iter()
            .map(|hat| (*hat, vec![]))
            .collect();
        for root in 0..60_000 {
            if found.iter().all(|(_, roots)| roots.len() >= 8) {
                break;
            }
            if !may_wear_a_hat(root) {
                continue;
            }
            let hat = engine_default_for_seed(root).outfit.head;
            let own = found.iter_mut().find(|(name, _)| *name == hat.style);
            if let Some((_, roots)) = own
                && roots.len() < 8
            {
                roots.push(root);
            }
        }
        for (hat, roots) in found {
            println!("    (\"{hat}\", {roots:?}),");
        }
    }

    /// Hats are a surprise and not a uniform, in every style; and a head of hair
    /// that is there to be seen has none.
    #[test]
    fn a_style_puts_a_hat_on_a_few() {
        let mut lines = Vec::new();
        for style in ThemeArchetype::ALL {
            let mut hats = 0;
            let count = 150;
            for seed in 0..count {
                let person = AvatarRecipe::for_seed(seed * 31 + 7).with("kind=person");
                let body = body(&person.restyled(style)).expect("a person");
                if body.outfit.head.style != NONE {
                    assert!(
                        takes_a_hat(&body.hair.scalp.style),
                        "{style:?} {seed}: {} on {:?}",
                        body.outfit.head.style,
                        body.hair.scalp.style
                    );
                    hats += 1;
                }
            }
            let share = hats as f32 / count as f32;
            lines.push((share, format!("{style:?} {share:.2}")));
        }
        for (share, line) in &lines {
            println!("{line}");
            assert!(*share < 0.50, "{line}: {lines:?}");
        }
    }
}
