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
use symbios_avatar::hair::{ChinStyle, FlankStyle, MoustacheStyle, ScalpStyle};
use symbios_avatar::plan::{Agouti, Blended, Category, Fur, Pattern, White, WingedFamily};
use symbios_avatar::{
    AnimalParams, Archetype, HumanoidParams, LockSet, QuadrupedParams, WingedParams,
};

use super::rolled::{self, Beside};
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
const EXTRAS: &str = "Extras";
const PACE: &str = "Pace";
const STEP: &str = "Step";
const SIZE: &str = "Size";
const EARS: &str = "Ears";
const MUZZLE: &str = "Muzzle";
const COAT: &str = "Coat";
const FUR: &str = "Fur";
const CROWN: &str = "On the head";
const MARKS: &str = "Markings";
const MANE: &str = "Mane";
const TAIL: &str = "Tail";
const BIRD: &str = "Head";
const CREST: &str = "Colour of the head";
const BREAST: &str = "Colour of the breast";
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
            "Shorts",
            "Skirt",
            "Long skirt",
        ],
    ),
    (EXTRAS, KINS),
    (PACE, &["Slow", "Easy", "Brisk", "Fast"]),
    (STEP, &["Smooth", "A little springy", "Springy"]),
    (SIZE, &["Small", "Of average size", "Large"]),
    (
        EARS,
        &[
            "Small ears",
            "Usual ears",
            "Large ears",
            "Upright ears",
            "Drooping ears",
        ],
    ),
    (MUZZLE, &["Short muzzle", "Usual muzzle", "Long muzzle"]),
    (COAT, &[]),
    (FUR, &["Short fur", "Usual fur", "Long fur"]),
    (CROWN, &["Nothing on the head", "Antlers", "Horns"]),
    (
        MARKS,
        &[
            "No markings",
            "Stripes",
            "Spots",
            "Dapples",
            "Dark face and feet",
            "White feet",
            "White chest",
            "White patches",
        ],
    ),
    (MANE, &["No mane", "Short mane", "Long mane"]),
    (TAIL, &["Smooth tail", "Bushy tail"]),
    (BIRD, &["Songbird", "Crow", "Parrot", "Owl"]),
    (CREST, &[]),
    (BREAST, &[]),
];

const GARMENTS: &[&str] = &[
    "T-shirt",
    "Long-sleeved top",
    "Top",
    "Tank top",
    "Jumper",
    "Shirt",
    "Hoodie",
    "Jacket",
    "Coat",
    "Overcoat",
    "Waistcoat",
    "Dress",
    "Tunic",
    "Cloak",
    "Robe",
    "Breastplate",
    "Space suit",
];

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

/// What is so ordinary that a line does not tell it beside something else.
const PLAIN_LOOKS: &[&str] = &[
    "Of average height",
    "Of average size",
    "No freckles",
    "No beard",
    "Nothing on the head",
    "No markings",
    "No mane",
    "Smooth tail",
    "Oval",
    "Grown",
    "Usual ears",
    "Usual muzzle",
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
        self.of == EXTRAS && self.name == NO_EXTRAS
    }

    /// Its place in the list of `part`.
    fn place(self, part: AvatarPart) -> (usize, usize, &'static str) {
        // Clothes are chosen by the garment first, then by its colour.
        let of = match self.of {
            COLOUR if part == AvatarPart::Clothes => ORDER.len(),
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
        Archetype::Animal(params) => on_animal(params, part),
        Archetype::Quadruped(params) => on_beast(params, part),
        Archetype::Winged(params) => on_winged(params, part),
        Archetype::Unknown { .. } => vec![],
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
                "longskirt" => Some("Long skirt"),
                "jeans" | "slims" | "cargo" if legs.length < 0.5 => Some("Shorts"),
                "jeans" => Some("Jeans"),
                "slims" => Some("Slim trousers"),
                "cargo" => Some("Work trousers"),
                _ => None,
            };
            Look::listed(GARMENT, garment)
                .into_iter()
                .chain([Look::new(COLOUR, dyed(dye))])
                // Under a robe or a dress nobody sees them.
                .chain(
                    legs.filter(|_| !matches!(garment, "robe" | "dress"))
                        .map(|legs| Look::new(LEGS, legs)),
                )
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

/// How a length stands to its kind's own.
fn size(length: f32, own: f32) -> Look {
    let name = match length / own.max(0.01) {
        r if r < 0.88 => "Small",
        r if r > 1.12 => "Large",
        _ => "Of average size",
    };
    Look::new(SIZE, name)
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

fn on_animal(params: &AnimalParams, part: AvatarPart) -> Vec<Look> {
    let traits = &params.traits;
    match part {
        AvatarPart::Build => {
            let size = off_its_kind(traits.size, ["Small", "Of average size", "Large"]);
            let age = if is_a_cub(params) { "Young" } else { "Grown" };
            vec![Look::new(AGE, age), Look::new(SIZE, size)]
        }
        AvatarPart::Face => {
            let ears = ["Small ears", "Usual ears", "Large ears"];
            let muzzle = ["Short muzzle", "Usual muzzle", "Long muzzle"];
            vec![
                Look::new(MUZZLE, off_its_kind(traits.muzzle, muzzle)),
                Look::new(EARS, off_its_kind(traits.ears, ears)),
            ]
        }
        AvatarPart::Colouring => vec![Look::new(COAT, coat_of(params))],
        AvatarPart::Hair => {
            let long = ["Short fur", "Usual fur", "Long fur"];
            vec![Look::new(FUR, off_its_kind(traits.fur, long))]
        }
        _ => vec![],
    }
}

fn on_beast(params: &QuadrupedParams, part: AvatarPart) -> Vec<Look> {
    match part {
        AvatarPart::Build => {
            let mut own = QuadrupedParams::default();
            own.set_kind(params.family, params.hybrid, params.blend);
            vec![size(params.height, own.height)]
        }
        AvatarPart::Face => {
            let ears = if params.ear_carriage < 0.0 {
                "Drooping ears"
            } else {
                "Upright ears"
            };
            let grown = &params.ornaments;
            let crown = if grown.antlers.is_some() {
                "Antlers"
            } else if grown.horn.is_some() || grown.paired_horns.is_some() {
                "Horns"
            } else {
                "Nothing on the head"
            };
            vec![Look::new(EARS, ears), Look::new(CROWN, crown)]
        }
        AvatarPart::Colouring => {
            let coat = &params.coat;
            let (seen, dark) = words::coat_colours(coat);
            let lost = seen.iter().zip(dark).all(|(a, b)| (a - b).abs() < 0.1);
            let colour = large(words::fur(seen));
            let marks = match (coat.pattern, coat.white) {
                (_, White::Extreme) => "No markings",
                (Pattern::Mackerel | Pattern::Blotched | Pattern::Brindle, _) if !lost => "Stripes",
                (Pattern::Spotted | Pattern::Rosettes, _) if !lost => "Spots",
                (Pattern::Dapple, _) => "Dapples",
                _ if coat.points && !lost => "Dark face and feet",
                _ if colour == "White" => "No markings",
                (_, White::Socks) => "White feet",
                (_, White::Irish) => "White chest",
                (_, White::Piebald) => "White patches",
                _ if coat.agouti == Agouti::Bay && !lost => "Dark face and feet",
                _ => "No markings",
            };
            vec![Look::new(COLOUR, colour), Look::new(MARKS, marks)]
        }
        AvatarPart::Hair => {
            let Fur {
                mane, ruff, tail, ..
            } = params.fur;
            let mane = match mane.max(ruff) {
                l if l < 0.05 => "No mane",
                l if l < 0.65 => "Short mane",
                _ => "Long mane",
            };
            let tail = if tail < 0.05 {
                "Smooth tail"
            } else {
                "Bushy tail"
            };
            vec![Look::new(MANE, mane), Look::new(TAIL, tail)]
        }
        _ => vec![],
    }
}

fn on_winged(params: &WingedParams, part: AvatarPart) -> Vec<Look> {
    let kin = params.lineage();
    match part {
        AvatarPart::Build => {
            let mut own = WingedParams::default();
            own.set_kind(params.family, params.hybrid, params.blend);
            vec![size(params.size, own.size)]
        }
        // Only a bird's own head has a beak to go by.
        AvatarPart::Face if kin.crossed().is_none() && kin.family == WingedFamily::Bird => {
            Look::listed(BIRD, words::bird(params))
                .into_iter()
                .collect()
        }
        AvatarPart::Colouring => {
            if kin.leading() == WingedFamily::Bird {
                // What a bird shows who stands before one.
                let feathers = &params.plumage;
                return vec![
                    Look::new(CREST, dyed(feathers.head)),
                    Look::new(BREAST, dyed(feathers.under)),
                ];
            }
            let coat = params.coat.unwrap_or_else(|| kin.leading().default_coat());
            let colour = large(words::fur(words::coat_colours(&coat).0));
            vec![Look::new(COLOUR, colour)]
        }
        _ => vec![],
    }
}

/// How many numbers are drawn to see what there is: what one in a hundred has
/// is met with near certainty.
const GATHERED: u64 = 560;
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
}

impl Offers {
    pub fn new(of: &AvatarRecipe, asks: Asks) -> Self {
        Self {
            of: *of,
            asks,
            next: 0,
            met: vec![],
        }
    }

    /// Whether they are for `recipe` too: the same is offered to every avatar
    /// of its kind, and to a craft of its style.
    pub fn are_for(&self, recipe: &AvatarRecipe) -> bool {
        let craft = matches!(recipe.kind, AvatarKind::Craft(_));
        self.of.kind == recipe.kind && (!craft || self.of.style == recipe.style)
    }

    pub fn is_done(&self) -> bool {
        let enough = match self.of.kind {
            AvatarKind::Animal(_) => GATHERED_OF_ANIMALS,
            _ => GATHERED,
        };
        self.next >= enough
    }

    /// Look at one more number. Whether there are more to look at.
    pub fn go_on(&mut self) -> bool {
        if self.is_done() {
            return false;
        }
        let root = rolled::nth(GATHER_FROM, self.next);
        self.next += 1;
        let chassis = self.of.kind.chassis();
        let body = rolled::donor(self.of.kind, root);
        for &part in AvatarPart::of(chassis) {
            let one = self.of.with_root(part, root);
            for look in of(&one, body.as_ref(), part, self.asks) {
                if !self.met.iter().any(|met| (met.0, met.1) == (part, look)) {
                    self.met.push((part, look, root));
                }
            }
        }
        // One in fourteen has extras, of nineteen kins: that many bodies are
        // not worth it, where the number itself says who has any.
        if chassis == crate::seeded::ChassisFamily::Humanoid
            && let Some(body) = &body
        {
            for root in (0..14).map(|k| rolled::nth(!root, k)) {
                if rolled::has_extras(root) {
                    let mut body = body.clone();
                    body.extras = rolled::extras_of(&body, root);
                    for look in on(&body, AvatarPart::Extras) {
                        let part = AvatarPart::Extras;
                        if !self.met.iter().any(|met| (met.0, met.1) == (part, look)) {
                            self.met.push((part, look, root));
                        }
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

/// How many numbers a search tries, and how many of them that have what was
/// asked for it compares.
const TRIES: u64 = 4000;
const COMPARED: u32 = 40;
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
    next: u64,
    met: u32,
    /// How much of the rest is kept, how ill it goes, and the number.
    best: Option<(u32, f32, u64)>,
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
        AvatarPart::Clothes => &[Frame, Age, Colouring, Hair, Outfit, Extras],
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
            .filter(|look| look.of != wanted.of)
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
            next: 0,
            met: 0,
            best: offers.root(part, wanted).map(|root| (0, f32::MAX, root)),
        }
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
        let root = rolled::nth(self.from, self.next);
        self.next += 1;
        if self.part == AvatarPart::Extras && rolled::has_extras(root) == self.wanted.is_no_extras()
        {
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
        let ill = self
            .beside
            .as_ref()
            .map_or(0.0, |beside| beside.misfit(root));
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
        for chassis in [ChassisFamily::Beast, ChassisFamily::Winged] {
            let kinds = AvatarKind::all_of(chassis).into_iter();
            from.extend(kinds.map(|kind| {
                let mut recipe = AvatarRecipe::for_seed(9);
                recipe.kind = kind;
                recipe
            }));
        }
        for recipe in from {
            let offers = gathered(&recipe);
            for &part in AvatarPart::of(recipe.kind.chassis()) {
                for look in offers.for_part(part) {
                    let search = Search::new(&recipe, part, look, &offers, 77);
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
            AvatarRecipe::for_seed(3).with("kind=beast/dog"),
            AvatarRecipe::for_seed(3).with("kind=winged/bat"),
        ] {
            let begun = Instant::now();
            let offers = gathered(&recipe);
            println!("{}: gathered in {:?}", recipe.line(), begun.elapsed());
            for &part in AvatarPart::of(recipe.kind.chassis()) {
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
