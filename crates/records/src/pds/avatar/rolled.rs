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

use symbios_avatar::dress::{NONE, OutfitParams};
use symbios_avatar::extras::Slider;
use symbios_avatar::plan::{Blended, Category, CompositePriors, Kin, Lineage, Rolls};
use symbios_avatar::{Archetype, Composites, Extra, LockSet, QuadrupedParams, WingedParams};

use super::wardrobe::{EngineAvatarRecord, engine_default_for_seed, engine_winged_for_seed};
use crate::seeded::ThemeArchetype;
use crate::seeded::avatar::breed::Breed;
use crate::seeded::avatar::recipe::{AvatarKind, AvatarPart, AvatarRecipe, PLAIN};

/// The engine body `recipe` says, `None` for a craft.
pub fn body(recipe: &AvatarRecipe) -> Option<EngineAvatarRecord> {
    let roots = AvatarPart::of(recipe.kind.chassis()).iter();
    let own = roots.clone().all(|&part| {
        part == AvatarPart::Walk || recipe.root(part) == recipe.root(AvatarPart::Build)
    });
    let mut body = if own {
        donor(recipe.kind, recipe.root(AvatarPart::Build))?
    } else {
        put_together(recipe)?
    };
    let (strange, cartoon) = (above(recipe.strange), above(recipe.cartoon));
    if strange > 0.0 && recipe.kind == AvatarKind::Person {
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
        AvatarKind::Beast(kin) => Some(of_kin(beast_of_old(root), root, |body| {
            let Archetype::Quadruped(params) = body else {
                return false;
            };
            if same_kin(params.lineage(), kin) {
                return false;
            }
            *params = QuadrupedParams::default();
            params.set_kind(kin.family, kin.hybrid, kin.blend);
            true
        })),
        AvatarKind::Winged(kin) => Some(of_kin(engine_winged_for_seed(root), root, |body| {
            let Archetype::Winged(params) = body else {
                return false;
            };
            if same_kin(params.lineage(), kin) {
                return false;
            }
            *params = WingedParams::default();
            params.set_kind(kin.family, kin.hybrid, kin.blend);
            true
        })),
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

/// The four-legged body `root` rolled before there were species.
///
/// **Its size is held to the engine's accepted range**, on the reasoning of
/// [`engine_default_for_seed`]: the rare wildcard reaches a 20 cm cat or a horse
/// 2.3 m at the back, and this is the body an identity is given before they
/// have ever opened an editor.
fn beast_of_old(root: u64) -> EngineAvatarRecord {
    let plan = Archetype::Quadruped(QuadrupedParams::default());
    let mut body = EngineAvatarRecord::rolled("Wanderer", plan, root as i64);
    let (low, high) = symbios_avatar::plan::quadruped_height_range();
    if let Archetype::Quadruped(params) = &mut body.archetype {
        params.height = params.height.clamp(low, high);
    }
    // Re-quantised for the reason its person's is.
    body.sanitize();
    body
}

/// Whether two lineages are one: a record keeps a blend in thousandths.
fn same_kin<K: Kin>(a: Lineage<K>, b: Lineage<K>) -> bool {
    a.family == b.family
        && a.crossed() == b.crossed()
        && (a.crossed().is_none() || (a.blend - b.blend).abs() < 6e-4)
}

/// `body`, or where `change` makes another kind of it, `root`'s roll of that
/// kind: every axis is centred on the kind, so it is drawn again around it.
fn of_kin(
    mut body: EngineAvatarRecord,
    root: u64,
    change: impl FnOnce(&mut Archetype) -> bool,
) -> EngineAvatarRecord {
    if !change(&mut body.archetype) {
        return body;
    }
    let rolls = Rolls::new(root as i64);
    // The kind is under the frame's lock; what else the frame holds is drawn
    // here, the length of the body.
    let priors = body.archetype.composite_priors();
    body.composites.reroll(Category::Frame, &rolls, &priors);
    body.archetype
        .reroll(Category::Frame, &rolls, &body.composites);
    body.locks = LockSet::NONE.with(Category::Frame);
    body.reroll(root as i64);
    body.locks = LockSet::NONE;
    let height = match &mut body.archetype {
        Archetype::Quadruped(params) => Some((
            &mut params.height,
            symbios_avatar::plan::quadruped_height_range(),
        )),
        Archetype::Winged(params) => {
            Some((&mut params.size, symbios_avatar::plan::winged_size_range()))
        }
        _ => None,
    };
    if let Some((height, (low, high))) = height {
        *height = height.clamp(low, high);
    }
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
            if let Archetype::Animal(fur) = from(AvatarPart::Hair)?.archetype {
                mine.traits.fur = fur.traits.fur;
            }
        }
        (Archetype::Quadruped(mine), Archetype::Quadruped(head), Archetype::Quadruped(paint)) => {
            mine.head_size = head.head_size;
            mine.muzzle_length = head.muzzle_length;
            mine.muzzle_breadth = head.muzzle_breadth;
            mine.stop = head.stop;
            mine.eye_set = head.eye_set;
            mine.pupil = head.pupil;
            mine.ear_size = head.ear_size;
            mine.ear_point = head.ear_point;
            mine.ear_carriage = head.ear_carriage;
            mine.nose = head.nose;
            mine.whiskers = head.whiskers;
            mine.ornaments = head.ornaments;
            mine.coat = paint.coat;
            let fur = from(AvatarPart::Hair)?;
            // And every hair of a coat from there.
            body.seed = fur.seed;
            if let Archetype::Quadruped(fur) = fur.archetype {
                mine.fur = fur.fur;
            }
        }
        (Archetype::Winged(mine), Archetype::Winged(head), Archetype::Winged(coat)) => {
            mine.head_size = head.head_size;
            mine.beak_length = head.beak_length;
            mine.beak_hook = head.beak_hook;
            mine.facial_disc = head.facial_disc;
            mine.plumage = coat.plumage;
            mine.coat = coat.coat;
            body.seed = paint.seed;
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
/// and on this stream: asked before a body is rolled for it.
pub(super) fn has_extras(root: u64) -> bool {
    Rolls::new(root as i64).chance("extras.any", 1.0 / 14.0)
}

/// No cloak and no hood lies on a back that is taken: the engine dresses a
/// person so, and here wings may have come to clothes of another number.
pub(super) fn clear_the_back(body: &mut EngineAvatarRecord) {
    let taken = body
        .extras
        .iter()
        .any(|piece| place_of(&piece.kind) == Place::Back);
    if taken && matches!(body.outfit.over.style.as_str(), "cloak" | "hoodie") {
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
        "wings" | "cape" | "spines" | "machines" => Place::Back,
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
/// of them grow. Whoever has extras already keeps every one.
pub(super) fn make_strange(body: &mut EngineAvatarRecord, root: u64, t: f32) {
    let mut others = (1..=STRANGE_TRIES)
        .map(|k| nth(root, k))
        .filter(|&root| has_extras(root));
    let (mut pieces, own) = if body.extras.is_empty() {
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
        Archetype::Quadruped(params) => {
            params.appeal += 1.6 * t;
            params.head_size += 1.0 * t;
            params.leg_length -= 0.5 * t;
        }
        Archetype::Winged(params) => {
            params.appeal += 1.6 * t;
            params.head_size += 0.8 * t;
        }
        Archetype::Unknown { .. } => {}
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
enum Dressed {
    Everyday,
    /// A tunic, armour, a cloak; a robe.
    Fabled,
    /// A suit with lights on it.
    Distant,
}

impl Dressed {
    /// As what `root` dresses somebody, on the engine's own streams: a robe is
    /// rare, and rolling a body for each number to find one would take
    /// milliseconds.
    fn of(root: u64) -> Self {
        let rolls = Rolls::new(root as i64);
        if !rolls.chance("outfit.look", if has_extras(root) { 0.62 } else { 0.045 }) {
            return Self::Everyday;
        }
        match rolls.pick("outfit.fabulous", &[44.0, 26.0, 30.0]) {
            2 => Self::Distant,
            _ => Self::Fabled,
        }
    }

    /// As what people of `style` go.
    fn in_style(style: ThemeArchetype) -> Self {
        use ThemeArchetype::*;
        match style {
            AncientClassical | Medieval | Nordic | FeudalJapan | Mesoamerican | Fantasy
            | GothicHorror => Self::Fabled,
            Cyberpunk | SpaceOutpost | AlienOrganic | AlienMonolithic | Solarpunk => Self::Distant,
            _ => Self::Everyday,
        }
    }
}

/// Whether everyday clothes are what somebody of `style` would put on. The two
/// other kinds go by [`Dressed`] alone.
fn suits(outfit: &OutfitParams, style: ThemeArchetype) -> bool {
    use ThemeArchetype::*;
    let [top, over, legs, shoes] = outfit.slots().map(|worn| worn.style.as_str());
    let bare = over == NONE;
    let boots = matches!(shoes, "boots" | "tallboots");
    match style {
        ModernCity | CivicCampus => matches!(over, "jacket" | "coat" | "overcoat" | "waistcoat"),
        Suburban => matches!(over, "hoodie" | "shirt") || (bare && top == "sweater"),
        RuralFarmland => boots && (over == "shirt" || legs == "longskirt" || legs == "cargo"),
        IndustrialPark => boots && matches!(legs, "cargo" | "jeans") && over != "coat",
        CoastalResort => {
            bare && (matches!(top, "tank" | "dress")
                || shoes == "sandals"
                || outfit.trousers.length < 0.5)
        }
        Roadside => over == "jacket" && legs == "jeans",
        SportsRec => {
            shoes == "sneakers" && (over == "hoodie" || (bare && matches!(top, "tank" | "tee")))
        }
        Steampunk => matches!(over, "waistcoat" | "overcoat" | "coat") && boots,
        PostApoc => boots && legs == "cargo",
        WildWest => boots && matches!(over, "waistcoat" | "shirt" | "overcoat"),
        Pirate => boots && matches!(over, "waistcoat" | "coat" | "overcoat"),
        _ => true,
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
    let kind = Dressed::in_style(style);
    (0..CLOTHES_TRIES)
        .map(|k| nth(root, k))
        .filter(|&root| Dressed::of(root) == kind && beside.misfit(root) == 0.0)
        .take(CLOTHES_LOOKED_AT)
        .find(|&root| {
            kind != Dressed::Everyday || suits(&engine_default_for_seed(root).outfit, style)
        })
        .unwrap_or(root)
}
