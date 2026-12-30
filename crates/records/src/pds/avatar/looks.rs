//! What a part of an avatar can look like, by name, and the number that draws
//! it so (#2121).
//!
//! A part of a recipe is a number, and nobody can choose a number. This reads
//! off a finished body what is seen of a part, `Long` and `Ginger` of the hair,
//! and goes the other way: [`Offers`] gathers what there is to choose, each with
//! a number that draws it, and [`Search`] finds the number that gives what was
//! chosen, keeps what else was to be seen of that part and goes best with the
//! rest of the person.
//!
//! **There always is an answer.** What is offered was met in some number's draw,
//! and that number is what a search begins with; from there it only gets
//! better. Both go on in steps of a few numbers, so that a frame pays for as
//! many as it has time for.

use std::sync::OnceLock;

use symbios_avatar::animal::coats;
use symbios_avatar::dress::NONE;
use symbios_avatar::hair::{ChinStyle, FlankStyle, MoustacheStyle, ScalpStyle};
use symbios_avatar::plan::Category;
use symbios_avatar::{AnimalParams, Archetype, Extra, HumanoidParams, LockSet};

use super::rolled::{self, Beside, Dressed};
use super::wardrobe::EngineAvatarRecord;
use super::words;
use crate::seeded::avatar::breed::capital;
use crate::seeded::avatar::gait::AvatarGait;
use crate::seeded::avatar::recipe::{AvatarKind, AvatarPart, AvatarRecipe, PLAIN};

/// One thing that can be seen of a part, and what about it that is: `Ginger`,
/// a `Colour`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Look {
    pub of: &'static str,
    pub name: &'static str,
}

/// What only the vehicles know, asked through the game's table of them.
#[derive(Clone, Copy)]
pub struct Asks {
    /// The scheme a recipe's craft is painted in.
    pub scheme: fn(&AvatarRecipe) -> Option<&'static str>,
    /// How fast somebody walks at a cadence.
    pub speed: fn(f32) -> f32,
}

// What about a part is told, in the order it is told.
const FRAME: &str = "Frame";
const HEIGHT: &str = "Height";
const AGE: &str = "Age";
const WEIGHT: &str = "Build";
const EYES: &str = "Eyes";
const FACE: &str = "Face";
const SKIN: &str = "Skin";
const FRECKLES: &str = "Freckles";
const CUT: &str = "Hair";
const COLOUR: &str = "Colour";
const BEARD: &str = "Beard";
const GARMENT: &str = "Clothes";
const LEGS: &str = "Legs";
const HAT: &str = "Hat";
const EXTRAS: &str = "Extras";
const FABLE: &str = "Out of a fable";
const PACE: &str = "Pace";
const STEP: &str = "Step";
const SIZE: &str = "Size";
const EARS: &str = "Ears";
const MUZZLE: &str = "Muzzle";
const JAWS: &str = "Jaws";
const FEELERS: &str = "Feelers";
const COAT: &str = "Coat";
const FUR: &str = "Fur";
const BEAK: &str = "Beak";
const SCHEME: &str = "Colours";

/// Every name of a list, in the order it is offered. A colour that is not here
/// comes after, by the alphabet.
const ORDER: &[(&str, &[&str])] = &[
    (FRAME, &["Feminine", "In between", "Masculine"]),
    (HEIGHT, &["Short", "Of average height", "Tall"]),
    (AGE, &["Young", "Grown", "Middle-aged", "Old"]),
    (WEIGHT, &["Slim", "Average", "Strong", "Heavy"]),
    (EYES, &["Brown", "Hazel", "Green", "Grey", "Blue"]),
    (FACE, &["Short", "Oval", "Long"]),
    (
        SKIN,
        &["Very light", "Light", "Medium", "Dark", "Very dark"],
    ),
    (FRECKLES, &["No freckles", "Freckles"]),
    (
        CUT,
        &[
            "Bald",
            "Cropped",
            "Side part",
            "Tousled",
            "Undercut",
            "Slicked back",
            "Pixie cut",
            "Bowl cut",
            "Bob",
            "Bell cut",
            "Tucked back",
            "Long",
            "Long with a fringe",
            "Tied back",
            "Bun",
            "Topknot",
            "Short coils",
            "Curls",
            "Afro",
            "Locs",
            "Braids",
            "Crest",
        ],
    ),
    (
        COLOUR,
        &[
            "Black",
            "Dark brown",
            "Brown",
            "Chestnut",
            "Auburn",
            "Ginger",
            "Fair",
            "Grey",
            "White",
        ],
    ),
    (BEARD, &["No beard", "Moustache", "Beard"]),
    (GARMENT, GARMENTS),
    (
        LEGS,
        &[
            "Jeans",
            "Slim trousers",
            "Work trousers",
            "Wide trousers",
            "Joggers",
            "Leggings",
            "Dungarees",
            "Shorts",
            "Skirt",
            "Pleated skirt",
            "Long skirt",
            "Kilt",
            "Breeches",
            "Harem trousers",
            "Hakama",
            "Tutu",
            "Leg armour",
        ],
    ),
    (HAT, HATS),
    (EXTRAS, KINS),
    (PACE, &["Slow", "Easy", "Brisk", "Fast"]),
    (STEP, &["Smooth", "A little springy", "Springy"]),
    (SIZE, &["Small", "Of average size", "Large"]),
    (EARS, &["Small ears", "Usual ears", "Large ears"]),
    (MUZZLE, &["Short muzzle", "Usual muzzle", "Long muzzle"]),
    (JAWS, BITES),
    (FEELERS, &["Short feelers", "Usual feelers", "Long feelers"]),
    (COAT, &[]),
    (FUR, &["Short fur", "Usual fur", "Long fur"]),
    (FABLE, FABLES),
    (BEAK, &["Short beak", "Usual beak", "Long beak"]),
];

/// What an insect or a spider bites, grasps or butts with, as the engine calls it
/// ([`symbios_avatar::animal::bug::Words`]), three lengths of each.
const BITES: &[&str] = &[
    "Short jaws",
    "Usual jaws",
    "Long jaws",
    "Short fangs",
    "Usual fangs",
    "Long fangs",
    "Short horns",
    "Usual horns",
    "Long horns",
    "Short pincers",
    "Usual pincers",
    "Long pincers",
];

/// What is worn every day first, then what is for feasts, other times and
/// other places.
const GARMENTS: &[&str] = &[
    "T-shirt",
    "Long-sleeved top",
    "Top",
    "Tank top",
    "Polo shirt",
    "Jersey",
    "Blouse",
    "Jumper",
    "Turtleneck",
    "Shirt",
    "Cardigan",
    "Hoodie",
    "Jacket",
    "Denim jacket",
    "Bomber jacket",
    "Leather jacket",
    "Puffer jacket",
    "Blazer",
    "Waistcoat",
    "Coat",
    "Overcoat",
    "Trench coat",
    "Parka",
    "Raincoat",
    "Apron",
    "Lab coat",
    "Jumpsuit",
    "Dress",
    "Sundress",
    "Ball gown",
    "Tailcoat",
    "Corset",
    "Kimono",
    "Judo jacket",
    "Sari",
    "Hanbok",
    "Cheongsam",
    "Caftan",
    "Toga",
    "Poncho",
    "Pirate shirt",
    "Tunic",
    "Cloak",
    "Robe",
    "Mail shirt",
    "Breastplate",
    "Plate armour",
    "Space suit",
];

/// Nothing first, then as the engine has them, each by its
/// [`words::hat_name`].
const HATS: &[&str] = &[
    NO_HAT,
    "Beanie",
    "Cap",
    "Beret",
    "Bucket hat",
    "Straw hat",
    "Felt hat",
    "Fur hat",
    "Top hat",
    "Turban",
    "Headscarf",
    "Sedge hat",
    "Tricorne",
    "Wizard's hat",
    "Helmet",
    "Kabuto",
];
const NO_HAT: &str = "No hat";

/// Nothing first, then what [`words::kin_name`] calls people.
const KINS: &[&str] = &[
    NO_EXTRAS,
    "Elf",
    "Cat",
    "Fox",
    "Wolf",
    "Faun",
    "Dragon",
    "Imp",
    "Orc",
    "Vampire",
    "Angel",
    "Raven",
    "Fairy",
    "Sea folk",
    "Robot",
    "Statue",
    "Spirit",
    "Tattoos",
    "Face paint",
];
const NO_EXTRAS: &str = "None";

/// Nothing first, then what [`words::fabled`] calls animals.
const FABLES: &[&str] = &[
    NO_EXTRAS,
    "Winged",
    "Horned",
    "One-horned",
    "Antlered",
    "Fairy",
    "Dragon",
    "Crystal",
];

/// What is so ordinary that a line does not tell it beside something else.
const PLAIN_LOOKS: &[&str] = &[
    "Of average height",
    "Of average size",
    "No freckles",
    "No beard",
    "Oval",
    "Grown",
    "Usual ears",
    "Usual muzzle",
    "Usual beak",
    "Usual jaws",
    "Usual fangs",
    "Usual horns",
    "Usual pincers",
    "Usual feelers",
];

impl Look {
    fn new(of: &'static str, name: &'static str) -> Self {
        Self { of, name }
    }

    /// `name`, as the list of `of` has it.
    fn listed(of: &'static str, name: &str) -> Option<Self> {
        let names = ORDER.iter().find(|(known, _)| *known == of)?.1;
        let name = names
            .iter()
            .find(|known| known.eq_ignore_ascii_case(name))?;
        Some(Self { of, name })
    }

    /// Whether this takes everything odd off a person.
    pub fn is_no_extras(self) -> bool {
        matches!(self.of, EXTRAS | FABLE) && self.name == NO_EXTRAS
    }

    /// Its place in the list of `part`.
    fn place(self, part: AvatarPart) -> (usize, usize, &'static str) {
        // Clothes are chosen by the garment first, then by its colour.
        let of = match self.of {
            COLOUR if matches!(part, AvatarPart::Clothes | AvatarPart::Hat) => ORDER.len(),
            of => ORDER
                .iter()
                .position(|(known, _)| *known == of)
                .unwrap_or(usize::MAX),
        };
        let names = ORDER.iter().find(|(known, _)| *known == self.of);
        let names = names.map_or(&[][..], |(_, names)| names);
        let name = names.iter().position(|name| *name == self.name);
        let last = usize::MAX;
        (of, name.unwrap_or(last), self.name)
    }
}

/// What is seen of `part` on the avatar `recipe` says, whose engine body is
/// `body` - nothing where nothing about it has a name, as of a craft's shape.
pub fn of(
    recipe: &AvatarRecipe,
    body: Option<&EngineAvatarRecord>,
    part: AvatarPart,
    asks: Asks,
) -> Vec<Look> {
    match (recipe.kind, part) {
        (AvatarKind::Craft(_), AvatarPart::Colouring) => (asks.scheme)(recipe)
            .map(|name| Look::new(SCHEME, name))
            .into_iter()
            .collect(),
        (AvatarKind::Person, AvatarPart::Walk) => walk(recipe.root(part), asks),
        _ => body.map_or_else(Vec::new, |body| on(body, part)),
    }
}

/// The looks of a part as its line tells them: `Long, ginger`.
pub fn said(looks: &[Look]) -> String {
    let find = |of: &str| {
        looks
            .iter()
            .find(|look| look.of == of)
            .map(|look| look.name)
    };
    if let (Some(hat), Some(colour)) = (find(HAT), find(COLOUR)) {
        return format!("{colour} {}", hat.to_lowercase());
    }
    if let Some(garment) = find(GARMENT) {
        // A colour stands before what it is the colour of.
        let mut said = match find(COLOUR) {
            Some(colour) if garment == "T-shirt" => format!("{colour} {garment}"),
            Some(colour) => format!("{colour} {}", garment.to_lowercase()),
            None => garment.to_owned(),
        };
        if let Some(legs) = find(LEGS) {
            said += &format!(", {}", legs.to_lowercase());
        }
        return said;
    }
    let mut told: Vec<&str> = looks
        .iter()
        .map(|look| look.name)
        .filter(|name| !PLAIN_LOOKS.contains(name))
        .collect();
    if told.is_empty() {
        told.extend(looks.first().map(|look| look.name));
    }
    // A bird that is black all over is black once.
    told.dedup();
    let mut said = String::new();
    for name in told {
        if said.is_empty() {
            said.push_str(name);
        } else {
            said.push_str(", ");
            said.push_str(&name.to_lowercase());
        }
    }
    if find(EYES).is_some() {
        said.push_str(if find(FACE) == Some("Oval") {
            " eyes"
        } else {
            " face"
        });
    }
    said
}

fn walk(root: u64, asks: Asks) -> Vec<Look> {
    let gait = AvatarGait::for_seed(root);
    let pace = words::pace_on_foot((asks.speed)(gait.step_cadence));
    let step = words::spring(gait.step_bounce_amplitude);
    [Look::listed(PACE, pace), Look::listed(STEP, step)]
        .into_iter()
        .flatten()
        .collect()
}

/// What is seen of `part` on an engine body.
fn on(body: &EngineAvatarRecord, part: AvatarPart) -> Vec<Look> {
    match &body.archetype {
        Archetype::Humanoid(shape) => on_person(body, shape, part),
        Archetype::Animal(params) => on_animal(params, &body.extras, part),
        // Whatever an older build saved is a species since it was read.
        _ => vec![],
    }
}

fn on_person(body: &EngineAvatarRecord, shape: &HumanoidParams, part: AvatarPart) -> Vec<Look> {
    let of = &body.composites;
    match part {
        AvatarPart::Frame => {
            let frame = match of.femininity {
                f if f > 0.3 => "Feminine",
                f if f < -0.3 => "Masculine",
                _ => "In between",
            };
            let height = match shape.height {
                h if h < 1.62 => "Short",
                h if h > 1.80 => "Tall",
                _ => "Of average height",
            };
            vec![Look::new(FRAME, frame), Look::new(HEIGHT, height)]
        }
        AvatarPart::Age => {
            let age = match of.age {
                ..30 => "Young",
                30..46 => "Grown",
                46..62 => "Middle-aged",
                _ => "Old",
            };
            vec![Look::new(AGE, age)]
        }
        AvatarPart::Build => {
            // Muscle is what of the weight is not fat.
            let lean = of.mass - (of.body_fat - 0.24) * 5.0;
            let weight = match of.mass {
                m if m < -0.4 => "Slim",
                m if m > 0.35 && lean > 0.6 => "Strong",
                m if m > 0.35 => "Heavy",
                _ => "Average",
            };
            vec![Look::new(WEIGHT, weight)]
        }
        AvatarPart::Face => {
            let face = match shape.face_length {
                l if l < -0.3 => "Short",
                l if l > 0.3 => "Long",
                _ => "Oval",
            };
            vec![
                Look::new(EYES, eyes(body.eyes.inner)),
                Look::new(FACE, face),
            ]
        }
        AvatarPart::Colouring => {
            let names = ["Very light", "Light", "Medium", "Dark", "Very dark"];
            let depth = (body.skin.melanin * 5.0).clamp(0.0, 4.0) as usize;
            let freckles = if body.skin.freckles > 0.35 {
                "Freckles"
            } else {
                "No freckles"
            };
            vec![Look::new(SKIN, names[depth]), Look::new(FRECKLES, freckles)]
        }
        AvatarPart::Hair => {
            let mut looks = vec![Look::new(CUT, cut(&body.hair.scalp.style))];
            if body.hair.scalp.style != ScalpStyle::None {
                looks.push(Look::new(COLOUR, hair_colour(body.hair.scalp.roots)));
            }
            let hair = &body.hair;
            let bearded = !matches!(hair.chin.style, ChinStyle::None)
                || !matches!(
                    hair.flanks.style,
                    FlankStyle::None | FlankStyle::Sideburns { .. }
                );
            let beard = match hair.moustache.style {
                _ if bearded => "Beard",
                MoustacheStyle::None => "No beard",
                _ => "Moustache",
            };
            looks.push(Look::new(BEARD, beard));
            looks
        }
        AvatarPart::Clothes => {
            let (garment, dye) = words::garment_seen(body);
            let legs = &body.outfit.trousers;
            let legs = match legs.style.as_str() {
                "skirt" => Some("Skirt"),
                "pleated" => Some("Pleated skirt"),
                "longskirt" => Some("Long skirt"),
                "kilt" => Some("Kilt"),
                "dungarees" => Some("Dungarees"),
                "leggings" => Some("Leggings"),
                "joggers" => Some("Joggers"),
                "breeches" => Some("Breeches"),
                "harem" => Some("Harem trousers"),
                "hakama" => Some("Hakama"),
                "tutu" => Some("Tutu"),
                "cuisses" => Some("Leg armour"),
                "jeans" | "slims" | "cargo" | "wide" if legs.length < 0.5 => Some("Shorts"),
                "jeans" => Some("Jeans"),
                "slims" => Some("Slim trousers"),
                "cargo" => Some("Work trousers"),
                "wide" => Some("Wide trousers"),
                _ => None,
            };
            // Under what reaches down all round nobody sees them.
            let hidden = matches!(
                garment,
                "robe"
                    | "dress"
                    | "sundress"
                    | "ball gown"
                    | "kimono"
                    | "sari"
                    | "hanbok"
                    | "cheongsam"
                    | "caftan"
                    | "toga"
            );
            Look::listed(GARMENT, garment)
                .into_iter()
                .chain([Look::new(COLOUR, dyed(dye))])
                .chain(legs.filter(|_| !hidden).map(|legs| Look::new(LEGS, legs)))
                .collect()
        }
        AvatarPart::Hat => {
            // The one that is worn: a crown keeps it off and does not take it.
            let hat = &body.outfit.head;
            if hat.style == NONE {
                return vec![Look::new(HAT, NO_HAT)];
            }
            Look::listed(HAT, words::hat_name(&hat.style))
                .into_iter()
                .chain([Look::new(COLOUR, dyed(hat.colour))])
                .collect()
        }
        AvatarPart::Extras => {
            let kin = match words::kin_name(body) {
                Some("Cat ears") => Some("Cat"),
                Some(kin) => Some(kin),
                None if body.extras.is_empty() => Some(NO_EXTRAS),
                None => None,
            };
            kin.and_then(|kin| Look::listed(EXTRAS, kin))
                .into_iter()
                .collect()
        }
        AvatarPart::Walk => vec![],
    }
}

fn eyes(iris: [f32; 3]) -> &'static str {
    nearest(
        iris,
        &[
            // The stops of the engine's own ramp of irises.
            ("Brown", [0.15, 0.09, 0.06]),
            ("Brown", [0.30, 0.17, 0.09]),
            ("Hazel", [0.42, 0.30, 0.15]),
            ("Green", [0.29, 0.37, 0.22]),
            ("Blue", [0.24, 0.38, 0.46]),
            ("Grey", [0.50, 0.54, 0.57]),
        ],
    )
}

fn cut(style: &ScalpStyle) -> &'static str {
    match style {
        ScalpStyle::None => "Bald",
        ScalpStyle::Crop => "Cropped",
        ScalpStyle::Bob { .. } => "Bob",
        ScalpStyle::Long { .. } => "Long",
        ScalpStyle::TiedBack { .. } => "Tied back",
        ScalpStyle::Curly { .. } => "Curls",
        ScalpStyle::Cap { .. } => "Bowl cut",
        ScalpStyle::SlickBack { .. } => "Slicked back",
        ScalpStyle::Bell { .. } => "Bell cut",
        ScalpStyle::Bun { .. } => "Bun",
        ScalpStyle::Crest { .. } => "Crest",
        ScalpStyle::Afro { .. } => "Afro",
        ScalpStyle::Braids { .. } => "Braids",
        ScalpStyle::Tucked => "Tucked back",
        ScalpStyle::Tousled => "Tousled",
        ScalpStyle::SidePart => "Side part",
        ScalpStyle::Locs => "Locs",
        ScalpStyle::Pixie => "Pixie cut",
        ScalpStyle::Undercut => "Undercut",
        ScalpStyle::Coily => "Short coils",
        ScalpStyle::Fringe => "Long with a fringe",
        ScalpStyle::TopKnot => "Topknot",
    }
}

/// A head of hair by the engine's own colours and dyes, and grey between them.
pub(super) fn hair_colour(roots: [f32; 3]) -> &'static str {
    nearest(
        roots,
        &[
            ("Black", [0.125, 0.100, 0.090]),
            ("Dark brown", [0.200, 0.140, 0.110]),
            ("Brown", [0.300, 0.190, 0.130]),
            ("Chestnut", [0.400, 0.250, 0.160]),
            ("Brown", [0.440, 0.330, 0.230]),
            ("Auburn", [0.420, 0.170, 0.100]),
            ("Ginger", [0.610, 0.310, 0.140]),
            ("Fair", [0.620, 0.450, 0.260]),
            ("Fair", [0.740, 0.610, 0.420]),
            ("Grey", [0.340, 0.330, 0.320]),
            ("Grey", [0.480, 0.470, 0.460]),
            ("White", [0.700, 0.690, 0.680]),
            ("Pink", [0.560, 0.180, 0.330]),
            ("Teal", [0.080, 0.300, 0.340]),
            ("Purple", [0.270, 0.160, 0.430]),
            ("Blue", [0.090, 0.150, 0.380]),
            ("Red", [0.480, 0.060, 0.080]),
            ("White", [0.620, 0.600, 0.660]),
            ("Green", [0.260, 0.420, 0.300]),
            ("Peach", [0.760, 0.350, 0.240]),
        ],
    )
}

fn nearest(rgb: [f32; 3], names: &[(&'static str, [f32; 3])]) -> &'static str {
    let far = |to: &[f32; 3]| -> f32 { rgb.iter().zip(to).map(|(a, b)| (a - b).powi(2)).sum() };
    names
        .iter()
        .min_by(|a, b| far(&a.1).total_cmp(&far(&b.1)))
        .map_or("", |(name, _)| name)
}

/// The names a dyed thing, a fur and a feather go by, large.
const DYES: &[&str] = &[
    "Black",
    "White",
    "Grey",
    "Dark grey",
    "Blue-grey",
    "Dark red",
    "Red",
    "Pink",
    "Orange",
    "Ginger",
    "Golden",
    "Yellow",
    "Mustard",
    "Cream",
    "Sand",
    "Fawn",
    "Brown",
    "Olive",
    "Green",
    "Dark green",
    "Teal",
    "Pale blue",
    "Blue",
    "Navy",
    "Purple",
    "Plum",
];

fn large(name: &str) -> &'static str {
    let known = DYES.iter().find(|known| known.eq_ignore_ascii_case(name));
    known.copied().unwrap_or("Grey")
}

fn dyed(rgb: [f32; 3]) -> &'static str {
    large(words::colour(rgb))
}

/// How far a slider of an animal lies off its species before it is told.
const TOLD: f32 = 0.2;

/// Of three names the one for where a slider stands.
pub(super) fn off_its_kind(slider: f32, names: [&'static str; 3]) -> &'static str {
    match slider {
        at if at < -TOLD => names[0],
        at if at > TOLD => names[2],
        _ => names[1],
    }
}

/// Whether an animal is seen to be young.
pub(super) fn is_a_cub(params: &AnimalParams) -> bool {
    params.traits.young > 0.3
}

/// The name of an animal's coat, as a list has it.
fn coat_of(params: &AnimalParams) -> &'static str {
    static NAMES: OnceLock<Vec<String>> = OnceLock::new();
    let names = NAMES.get_or_init(|| coats::ALL.iter().map(|coat| capital(coat.name)).collect());
    let own = params.dressed().name;
    let its = names.iter().find(|name| name.eq_ignore_ascii_case(own));
    its.map_or("Plain", String::as_str)
}

/// What an insect or a spider bites with, and its feelers: whichever it has.
fn on_bugs_head(params: &AnimalParams) -> Vec<Look> {
    let Some(words) = params.kind().bug.map(|bug| bug.words()) else {
        return vec![];
    };
    let traits = &params.traits;
    let bites = words.muzzle.and_then(|own| {
        let mut three = BITES.as_chunks::<3>().0.iter();
        three.find(|names| names[1].ends_with(own))
    });
    let feelers = words
        .ears
        .map(|_| ["Short feelers", "Usual feelers", "Long feelers"]);
    let bites = bites.map(|names| Look::new(JAWS, off_its_kind(traits.muzzle, *names)));
    let feelers = feelers.map(|names| Look::new(FEELERS, off_its_kind(traits.ears, names)));
    bites.into_iter().chain(feelers).collect()
}

fn on_animal(params: &AnimalParams, extras: &[Extra], part: AvatarPart) -> Vec<Look> {
    let traits = &params.traits;
    match part {
        AvatarPart::Build => {
            let size = off_its_kind(traits.size, ["Small", "Of average size", "Large"]);
            let age = if is_a_cub(params) { "Young" } else { "Grown" };
            vec![Look::new(AGE, age), Look::new(SIZE, size)]
        }
        AvatarPart::Face if params.kind().family.is_bird() => {
            let beak = ["Short beak", "Usual beak", "Long beak"];
            vec![Look::new(BEAK, off_its_kind(traits.muzzle, beak))]
        }
        AvatarPart::Face if params.kind().bug.is_some() => on_bugs_head(params),
        AvatarPart::Face => {
            let ears = ["Small ears", "Usual ears", "Large ears"];
            let muzzle = ["Short muzzle", "Usual muzzle", "Long muzzle"];
            let mut looks = vec![Look::new(MUZZLE, off_its_kind(traits.muzzle, muzzle))];
            // A lizard hears without any that one could see.
            if params.kind().scaled.is_none() {
                looks.push(Look::new(EARS, off_its_kind(traits.ears, ears)));
            }
            looks
        }
        AvatarPart::Colouring => vec![Look::new(COAT, coat_of(params))],
        AvatarPart::Hair => {
            let long = ["Short fur", "Usual fur", "Long fur"];
            vec![Look::new(FUR, off_its_kind(traits.fur, long))]
        }
        AvatarPart::Extras => {
            let fabled = words::fabled(extras).unwrap_or(NO_EXTRAS);
            vec![Look::new(FABLE, fabled)]
        }
        _ => vec![],
    }
}

/// How many numbers are drawn to see what there is: what one in a hundred has
/// is met with near certainty.
const GATHERED: u64 = 560;
/// How many more are drawn, of people dressed for a feast or out of a tale, to
/// meet whatever is worn on no other day: as many as it takes, and no more than
/// this.
const DRESSED_UP: u64 = 4000;
/// As many of an animal, which wears a coat of another species one time in
/// sixteen: each of them is met, and a number costs next to nothing.
const GATHERED_OF_ANIMALS: u64 = 2400;
/// Where they begin: the same for everybody, so that a list is the same
/// tomorrow.
const GATHER_FROM: u64 = 0x2121_10C5_2121_10C5;

/// What there is to choose for the parts of one kind of avatar, gathered a few
/// numbers at a time ([`Self::go_on`]).
pub struct Offers {
    /// The recipe they are for: its kind counts, and a craft's style.
    of: AvatarRecipe,
    asks: Asks,
    next: u64,
    met: Vec<(AvatarPart, Look, u64)>,
    /// How many of [`GARMENTS`] nobody was met in so far.
    unmet: usize,
}

impl Offers {
    pub fn new(of: &AvatarRecipe, asks: Asks) -> Self {
        Self {
            of: *of,
            asks,
            next: 0,
            met: vec![],
            unmet: match of.kind {
                AvatarKind::Person => GARMENTS.len(),
                _ => 0,
            },
        }
    }

    /// Whether they are for `recipe` too: the same is offered to every avatar
    /// of its kind, and to a craft of its style.
    pub fn are_for(&self, recipe: &AvatarRecipe) -> bool {
        let craft = matches!(recipe.kind, AvatarKind::Craft(_));
        self.of.kind == recipe.kind && (!craft || self.of.style == recipe.style)
    }

    pub fn is_done(&self) -> bool {
        match self.of.kind {
            AvatarKind::Animal(_) => self.next >= GATHERED_OF_ANIMALS,
            AvatarKind::Person => {
                let known = GATHERED + known_hats().count() as u64;
                self.next >= known && (self.unmet == 0 || self.next >= known + DRESSED_UP)
            }
            _ => self.next >= GATHERED,
        }
    }

    fn meet(&mut self, part: AvatarPart, look: Look, root: u64) {
        if !self.met.iter().any(|met| (met.0, met.1) == (part, look)) {
            self.met.push((part, look, root));
            if look.of == GARMENT {
                self.unmet = self.unmet.saturating_sub(1);
            }
        }
    }

    /// One more of the people who are dressed as few are: first those known for
    /// their hats, then whoever is dressed up.
    fn go_on_dressed_up(&mut self) {
        let at = (self.next - GATHERED) as usize;
        self.next += 1;
        let known = known_hats().nth(at);
        let (root, part) = match known {
            Some(root) => (root, AvatarPart::Hat),
            None => {
                let root = rolled::nth(GATHER_FROM, self.next);
                if matches!(Dressed::of(root), Dressed::Everyday) {
                    return;
                }
                (root, AvatarPart::Clothes)
            }
        };
        let body = rolled::donor(self.of.kind, root);
        for look in body.map_or_else(Vec::new, |body| on(&body, part)) {
            self.meet(part, look, root);
        }
    }

    /// Look at one more number. Whether there are more to look at.
    pub fn go_on(&mut self) -> bool {
        if self.is_done() {
            return false;
        }
        if self.of.kind == AvatarKind::Person && self.next >= GATHERED {
            self.go_on_dressed_up();
            return !self.is_done();
        }
        let root = rolled::nth(GATHER_FROM, self.next);
        self.next += 1;
        let body = rolled::donor(self.of.kind, root);
        for &part in AvatarPart::of(self.of.kind) {
            let one = self.of.with_root(part, root);
            for look in of(&one, body.as_ref(), part, self.asks) {
                self.meet(part, look, root);
            }
        }
        // One in fourteen has extras, of nineteen kins: that many bodies are
        // not worth it, where the number itself says who has any.
        if AvatarPart::of(self.of.kind).contains(&AvatarPart::Extras)
            && let Some(body) = &body
        {
            for root in (0..14).map(|k| rolled::nth(!root, k)) {
                if rolled::has_extras(self.of.kind, root) {
                    let mut body = body.clone();
                    body.extras = rolled::extras_of(&body, root);
                    for look in on(&body, AvatarPart::Extras) {
                        self.meet(AvatarPart::Extras, look, root);
                    }
                }
            }
        }
        !self.is_done()
    }

    /// What there is to choose of `part`, in order.
    pub fn for_part(&self, part: AvatarPart) -> Vec<Look> {
        let met = self.met.iter().filter(|(of, ..)| *of == part);
        let mut looks: Vec<Look> = met.map(|(_, look, _)| *look).collect();
        looks.sort_by_key(|look| look.place(part));
        looks
    }

    /// A number that draws `look`.
    fn root(&self, part: AvatarPart, look: Look) -> Option<u64> {
        let mut met = self.met.iter();
        met.find(|(of, met, _)| *of == part && *met == look)
            .map(|(.., root)| *root)
    }
}

/// The numbers of people whose hats are known.
fn known_hats() -> impl Iterator<Item = u64> {
    let all = rolled::HAT_WEARERS.iter();
    all.flat_map(|(_, roots)| roots.iter().copied())
}

/// How many numbers a search tries, and how many of them that have what was
/// asked for it compares.
const TRIES: u64 = 4000;
const COMPARED: u32 = 40;
/// How many numbers are passed over in one step.
const PASSED_OVER: u32 = 16;
/// After so many it is content with what keeps the first of the rest.
const CONTENT: u64 = 1200;

/// The search for the number of a part that has a look: see the module.
pub struct Search {
    recipe: AvatarRecipe,
    part: AvatarPart,
    wanted: Look,
    /// What else is seen of the part, the first the most worth keeping.
    keeps: Vec<Look>,
    /// The body without the part's own: extras are put on it.
    body: Option<EngineAvatarRecord>,
    /// What need not be drawn anew to see the part.
    locks: LockSet,
    asks: Asks,
    beside: Option<Beside>,
    from: u64,
    /// How many numbers were drawn, and how many of them looked at.
    drawn: u64,
    next: u64,
    met: u32,
    /// How much of the rest is kept, how ill it goes, and the number.
    best: Option<(u32, f32, u64)>,
    /// How those are dressed who may wear what was asked for; `None` for
    /// anybody.
    dressed: Option<Dressed>,
}

/// What a number draws of a person before `part` is as it draws it: the engine
/// reads a frame, an age and a skin while it draws hair.
fn drawn_for(part: AvatarPart) -> &'static [Category] {
    use Category::*;
    match part {
        AvatarPart::Frame => &[Frame, Stature],
        AvatarPart::Age => &[Age],
        AvatarPart::Build => &[Frame, Age, Build],
        AvatarPart::Face => &[Frame, Age, Head, Colouring],
        AvatarPart::Colouring => &[Colouring],
        AvatarPart::Hair => &[Frame, Age, Colouring, Hair],
        AvatarPart::Clothes | AvatarPart::Hat => &[Frame, Age, Colouring, Hair, Outfit, Extras],
        AvatarPart::Extras | AvatarPart::Walk => &[],
    }
}

fn all_but(drawn: &[Category]) -> LockSet {
    let locked = Category::ALL.into_iter().filter(|one| !drawn.contains(one));
    locked.fold(LockSet::NONE, LockSet::with)
}

impl Search {
    /// Begin to look for `wanted`, one of `offers` for `part`, on `recipe`;
    /// `from` is where the numbers begin.
    pub fn new(
        recipe: &AvatarRecipe,
        part: AvatarPart,
        wanted: Look,
        offers: &Offers,
        from: u64,
    ) -> Self {
        let mut recipe = *recipe;
        if wanted.is_no_extras() {
            // The dial gives extras to whoever has none.
            recipe.strange = PLAIN;
        }
        let body = rolled::body(&recipe);
        let keeps = of(&recipe, body.as_ref(), part, offers.asks)
            .into_iter()
            .filter(|look| look.of != wanted.of && look.name != NO_HAT)
            // A bare head has nothing of a hat to keep.
            .filter(|_| wanted.name != NO_HAT)
            .collect();
        // Some parts say what the others are drawn beside; the rest is chosen
        // to go with those.
        let follows = matches!(
            part,
            AvatarPart::Build | AvatarPart::Face | AvatarPart::Hair | AvatarPart::Clothes
        );
        let beside = (recipe.kind == AvatarKind::Person && follows).then(|| {
            Beside::new(
                &|other| (other != part).then(|| recipe.root(other)),
                |open| open == part,
            )
        });
        let known = offers.root(part, wanted);
        // A hat or a garment is met among people dressed like the one it was
        // met on; a colour among those dressed like this one.
        let dressed = match (part, wanted.of) {
            (AvatarPart::Clothes | AvatarPart::Hat, COLOUR) => {
                Some(Dressed::of(recipe.root(AvatarPart::Clothes)))
            }
            (AvatarPart::Clothes | AvatarPart::Hat, _) => known.map(Dressed::of),
            _ => None,
        };
        Self {
            recipe,
            part,
            wanted,
            keeps,
            body,
            locks: all_but(drawn_for(part)),
            asks: offers.asks,
            beside,
            from,
            drawn: 0,
            next: 0,
            met: 0,
            best: known.map(|root| (0, f32::MAX, root)),
            dressed,
        }
    }

    /// Whether `root` may draw what was asked for, as far as next to nothing
    /// says it.
    fn may(&self, root: u64) -> bool {
        match self.part {
            AvatarPart::Extras => {
                rolled::has_extras(self.recipe.kind, root) != self.wanted.is_no_extras()
            }
            AvatarPart::Hat if self.wanted.name == NO_HAT => true,
            AvatarPart::Clothes | AvatarPart::Hat => {
                self.dressed.is_none_or(|own| own == Dressed::of(root))
                    && (self.part == AvatarPart::Clothes || rolled::may_wear_a_hat(root))
            }
            _ => true,
        }
    }

    /// How ill what `root` draws goes with the rest of the person.
    fn ill(&self, root: u64) -> f32 {
        if self.part == AvatarPart::Hat {
            let body = rolled::donor(self.recipe.kind, root);
            return match (&self.body, body) {
                (Some(own), Some(other)) => rolled::clash(&other.outfit.head, &own.outfit),
                _ => 0.0,
            };
        }
        let beside = self.beside.as_ref();
        beside.map_or(0.0, |beside| beside.misfit(root))
    }

    /// What is seen of the part when `root` draws it.
    fn seen(&self, root: u64) -> Vec<Look> {
        let one = self.recipe.with_root(self.part, root);
        match (self.recipe.kind, self.part) {
            (AvatarKind::Craft(_), _) | (_, AvatarPart::Walk) => {
                of(&one, None, self.part, self.asks)
            }
            (_, AvatarPart::Extras) => {
                let Some(mut body) = self.body.clone() else {
                    return vec![];
                };
                body.extras = rolled::extras_of(&body, root);
                let strange = rolled::above(self.recipe.strange);
                if strange > 0.0 {
                    rolled::make_strange(&mut body, root, strange);
                }
                on(&body, self.part)
            }
            (AvatarKind::Person, _) => {
                let Some(mut body) = self.body.clone() else {
                    return vec![];
                };
                body.locks = self.locks;
                body.reroll(root as i64);
                on(&body, self.part)
            }
            _ => rolled::donor(self.recipe.kind, root)
                .map_or_else(Vec::new, |body| on(&body, self.part)),
        }
    }

    /// Try the next number. The recipe with what was asked for, once there is
    /// nothing better to be had.
    pub fn go_on(&mut self) -> Option<AvatarRecipe> {
        let keeps_most = |kept: u32| kept >= (1 << self.keeps.len()) / 2;
        let is_content = self.next >= CONTENT && self.best.is_some_and(|best| keeps_most(best.0));
        if self.next >= TRIES || self.met >= COMPARED || is_content {
            let root = self.best.map(|(.., root)| root);
            let root = root.unwrap_or(self.recipe.root(self.part));
            return Some(self.recipe.with_root(self.part, root));
        }
        let mut root = rolled::nth(self.from, self.drawn);
        self.next += 1;
        self.drawn += 1;
        // What a number cannot draw is passed over: some at a time, for that
        // costs little and not nothing.
        for _ in 0..PASSED_OVER {
            if self.may(root) {
                break;
            }
            root = rolled::nth(self.from, self.drawn);
            self.drawn += 1;
        }
        if !self.may(root) {
            return None;
        }
        let looks = self.seen(root);
        if !looks.contains(&self.wanted) {
            return None;
        }
        let mut kept = 0;
        for keep in &self.keeps {
            kept = kept * 2 + u32::from(looks.contains(keep));
        }
        let all = (1 << self.keeps.len()) - 1;
        let ill = self.ill(root);
        if self
            .best
            .is_none_or(|(had, worse, _)| kept > had || (kept == had && ill < worse))
        {
            self.best = Some((kept, ill, root));
        }
        if kept == all {
            self.met += if ill == 0.0 { COMPARED } else { 1 };
        }
        None
    }

    /// All of it at once, for who has no frames to keep.
    pub fn found(mut self) -> AvatarRecipe {
        loop {
            if let Some(recipe) = self.go_on() {
                return recipe;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::seeded::ChassisFamily;

    const ASKS: Asks = Asks {
        scheme: |_| None,
        speed: |cadence| 2.3 * cadence,
    };

    fn gathered(recipe: &AvatarRecipe) -> Offers {
        let mut offers = Offers::new(recipe, ASKS);
        while offers.go_on() {}
        offers
    }

    fn seen(recipe: &AvatarRecipe, part: AvatarPart) -> Vec<Look> {
        of(recipe, rolled::body(recipe).as_ref(), part, ASKS)
    }

    /// Whatever is offered can be had, on whomever, and it is there after: on
    /// people of a few seeds, plain and strange, and on every animal.
    #[test]
    fn what_is_chosen_is_what_one_gets() {
        let mut from: Vec<AvatarRecipe> = Vec::new();
        for seed in [3, 40] {
            let person = AvatarRecipe::for_seed(seed).with("kind=person");
            from.extend([person, person.with("strange=0.9,cartoon=0.8")]);
        }
        // Of the dinosaurs and the insects every third, in turn of what covers them: one
        // is chosen as another is, and all of them would take minutes.
        for (chassis, every) in [
            (ChassisFamily::Beast, 1),
            (ChassisFamily::Winged, 1),
            (ChassisFamily::Dinosaur, 3),
            (ChassisFamily::Bug, 3),
        ] {
            let kinds = AvatarKind::all_of(chassis).into_iter().step_by(every);
            from.extend(kinds.map(|kind| {
                let mut recipe = AvatarRecipe::for_seed(9);
                recipe.kind = kind;
                recipe
            }));
        }
        // Minutes on one processor, so four at a time.
        std::thread::scope(|scope| {
            for turn in 0..4 {
                let its = from.iter().skip(turn).step_by(4);
                scope.spawn(move || its.for_each(all_that_is_offered_can_be_had));
            }
        });
    }

    fn all_that_is_offered_can_be_had(recipe: &AvatarRecipe) {
        let offers = gathered(recipe);
        for &part in AvatarPart::of(recipe.kind) {
            for look in offers.for_part(part) {
                let search = Search::new(recipe, part, look, &offers, 77);
                let made = search.found();
                let met = seen(&made, part);
                assert!(
                    met.contains(&look),
                    "{look:?} on {}: {met:?}",
                    recipe.line()
                );
                for other in AvatarPart::ALL.into_iter().filter(|other| *other != part) {
                    assert_eq!(made.root(other), recipe.root(other), "{other:?}");
                }
            }
        }
    }

    /// A person has something to choose in every line, and enough of it.
    #[test]
    fn a_person_can_be_chosen_through_and_through() {
        let person = AvatarRecipe::for_seed(3).with("kind=person");
        let offers = gathered(&person);
        for part in AvatarPart::ALL {
            let looks = offers.for_part(part);
            println!(
                "{part:?}: {:?}",
                looks.iter().map(|look| look.name).collect::<Vec<_>>()
            );
            assert!(looks.len() > 2, "{part:?} offers {looks:?}");
            assert!(!said(&seen(&person, part)).is_empty(), "{part:?}");
        }
        let extras = offers.for_part(AvatarPart::Extras);
        assert_eq!(extras.len(), KINS.len(), "a kin was not met: {extras:?}");
        let clothes = offers.for_part(AvatarPart::Clothes);
        for garment in GARMENTS {
            let met = clothes.contains(&Look::new(GARMENT, garment));
            assert!(met, "no {garment} was met: {clothes:?}");
        }
        assert!(offers.next < GATHERED + DRESSED_UP, "{}", offers.next);
        let hats = offers.for_part(AvatarPart::Hat);
        for hat in HATS {
            assert!(hats.contains(&Look::new(HAT, hat)), "no {hat}: {hats:?}");
        }
    }

    /// Whatever the engine has to wear can be asked for by a name.
    #[test]
    fn every_garment_of_the_engine_is_on_the_list() {
        use symbios_avatar::dress::{HEADS, OVERS, TOPS, TROUSERS};
        let mut body = crate::pds::avatar::wardrobe::engine_default_for_seed(3);
        let mut worn = |top: &str, over: &str, legs: &str| {
            for (garment, style) in [
                (&mut body.outfit.top, top),
                (&mut body.outfit.over, over),
                (&mut body.outfit.trousers, legs),
            ] {
                garment.style = style.to_owned();
                garment.length = 1.0;
            }
            on(&body, AvatarPart::Clothes)
        };
        let has = |looks: &[Look], of: &str| looks.iter().any(|look| look.of == of);
        for top in TOPS.into_iter().filter(|top| *top != NONE) {
            assert!(has(&worn(top, NONE, "jeans"), GARMENT), "{top}");
        }
        for over in OVERS.into_iter().filter(|over| *over != NONE) {
            assert!(has(&worn("tee", over, "jeans"), GARMENT), "{over}");
        }
        for legs in TROUSERS.into_iter().filter(|legs| *legs != NONE) {
            // One suit from the neck to the ankles is what is worn above, too.
            let of = if legs == "jumpsuit" { GARMENT } else { LEGS };
            assert!(has(&worn("tee", NONE, legs), of), "{legs}");
        }
        for (hat, name) in HEADS.into_iter().zip(HATS) {
            body.outfit.head.style = hat.to_owned();
            let looks = on(&body, AvatarPart::Hat);
            assert_eq!(looks[0], Look::new(HAT, name), "{hat}");
        }
    }

    /// A hat goes on and off, and the clothes under it stay.
    /// What an insect bites with has a name of its own for every one of them, and no
    /// insect is told to have a muzzle.
    #[test]
    fn an_insects_head_is_told_in_its_own_words() {
        let bugs = symbios_avatar::animal::species::ALL.iter();
        for kind in bugs.filter(|kind| kind.bug.is_some()) {
            let words = kind.bug.expect("a bug").words();
            let mut params = AnimalParams::of(kind);
            (params.traits.muzzle, params.traits.ears) = (1.0, -1.0);
            let looks = on_animal(&params, &[], AvatarPart::Face);
            let told: Vec<String> = looks.iter().map(|look| look.name.to_owned()).collect();
            let bites = words.muzzle.map(|own| format!("Long {own}"));
            let feelers = words.ears.map(|own| format!("Short {own}"));
            let wanted: Vec<String> = bites.into_iter().chain(feelers).collect();
            assert_eq!(told, wanted, "{}", kind.name);
            assert!(!told.is_empty(), "{} has nothing on its head", kind.name);
            for look in looks {
                assert_eq!(Look::listed(look.of, look.name), Some(look));
            }
        }
    }

    #[test]
    fn a_hat_changes_nothing_but_the_head() {
        for seed in [3, 9, 40] {
            let person = AvatarRecipe::for_seed(seed).with("kind=person");
            let offers = gathered(&person);
            let worn = |recipe: &AvatarRecipe| rolled::body(recipe).expect("a person");
            let part = AvatarPart::Hat;
            for name in ["Beret", "Top hat"] {
                let hat = Look::new(HAT, name);
                let hatted = Search::new(&person, part, hat, &offers, seed).found();
                assert_eq!(seen(&hatted, part)[0], hat);
                let mut outfit = worn(&hatted).outfit;
                outfit.head = worn(&person).outfit.head;
                assert_eq!(outfit, worn(&person).outfit, "seed {seed}");
                let off = Look::new(HAT, NO_HAT);
                let bare = Search::new(&hatted, part, off, &offers, seed).found();
                assert_eq!(seen(&bare, part), [off]);
            }
        }
    }

    /// Choosing another colour keeps the cut, as far as heads have both.
    #[test]
    fn what_was_not_asked_for_stays() {
        let mut kept = 0;
        for seed in 0..12 {
            let person = AvatarRecipe::for_seed(seed).with("kind=person");
            let offers = gathered(&person);
            let part = AvatarPart::Hair;
            let had = seen(&person, part)[0];
            let blue = Look::new(COLOUR, "Ginger");
            let made = Search::new(&person, part, blue, &offers, seed).found();
            kept += usize::from(seen(&made, part).contains(&had));
        }
        assert!(kept >= 9, "the cut stayed on {kept} of 12");
    }

    #[test]
    fn a_line_tells_what_is_not_ordinary() {
        let looks = |pairs: &[(&'static str, &'static str)]| -> Vec<Look> {
            pairs.iter().map(|(of, name)| Look::new(of, name)).collect()
        };
        let hair = looks(&[(CUT, "Long"), (COLOUR, "Ginger"), (BEARD, "No beard")]);
        assert_eq!(said(&hair), "Long, ginger");
        let clothes = looks(&[(GARMENT, "Jumper"), (COLOUR, "Blue"), (LEGS, "Jeans")]);
        assert_eq!(said(&clothes), "Blue jumper, jeans");
        let hat = looks(&[(HAT, "Wizard's hat"), (COLOUR, "Blue")]);
        assert_eq!(said(&hat), "Blue wizard's hat");
        assert_eq!(said(&looks(&[(HAT, NO_HAT)])), "No hat");
        let face = looks(&[(EYES, "Brown"), (FACE, "Oval")]);
        assert_eq!(said(&face), "Brown eyes");
        assert_eq!(
            said(&looks(&[(SIZE, "Of average size")])),
            "Of average size"
        );
    }

    /// What a choice costs. Alone:
    /// `cargo test --profile test-release -p overlands-records --lib what_a_choice_costs -- --ignored --nocapture`.
    #[test]
    #[ignore = "a measurement"]
    fn what_a_choice_costs() {
        use std::time::Instant;
        for recipe in [
            AvatarRecipe::for_seed(3).with("kind=person"),
            AvatarRecipe::for_seed(3).with("kind=person,strange=0.9"),
            AvatarRecipe::for_seed(3).with("kind=beast/wolf"),
            AvatarRecipe::for_seed(3).with("kind=winged/songbird"),
        ] {
            let begun = Instant::now();
            let offers = gathered(&recipe);
            println!("{}: gathered in {:?}", recipe.line(), begun.elapsed());
            for &part in AvatarPart::of(recipe.kind) {
                let mut worst = (std::time::Duration::ZERO, "", 0);
                let mut slowest = std::time::Duration::ZERO;
                for look in offers.for_part(part) {
                    let begun = Instant::now();
                    let mut search = Search::new(&recipe, part, look, &offers, 5);
                    loop {
                        let step = Instant::now();
                        let done = search.go_on().is_some();
                        slowest = slowest.max(step.elapsed());
                        if done {
                            break;
                        }
                    }
                    worst = worst.max((begun.elapsed(), look.name, search.next));
                }
                println!("  {part:?}: worst {worst:?}, slowest step {slowest:?}");
            }
        }
    }
}
