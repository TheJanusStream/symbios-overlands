//! What an avatar is called and what is said of it in a list of rolls (#2121):
//! a short name, one sentence, and how it gets about.
//!
//! All three are read off the finished avatar, never off the wish for one: a
//! person asked to be strange who came out with ears is told by the ears.

use symbios_avatar::hair::ScalpStyle;
use symbios_avatar::plan::{
    Agouti, Coat, CoatChannel, Family, Pattern, Pigment, Plumage, White, WingedFamily,
};
use symbios_avatar::texture::coat_colour;
use symbios_avatar::{AnimalParams, Archetype, Extra, QuadrupedParams, WingedParams};

use super::gait::GaitParams;
use super::locomotion::LocomotionConfig;
use super::looks::{is_a_cub, off_its_kind};
use super::wardrobe::EngineAvatarRecord;
use crate::seeded::avatar::breed::{Breed, capital};
use crate::seeded::avatar::recipe::{AvatarKind, AvatarRecipe};
use crate::seeded::{CraftType, OrnatenessTier, WearTier};

/// An avatar in words.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AvatarWords {
    /// One word or two: `Fox`, `Granny`, `Old tug`.
    pub name: String,
    /// What is seen, in one sentence: `Ears and a tail, blue jumper.`
    pub says: String,
    /// How it gets about: `Walks: easy, a little springy`.
    pub moves: String,
}

impl AvatarWords {
    /// Of an engine body, a person's or an animal's.
    pub fn of_body(body: &EngineAvatarRecord, gait: &GaitParams, drive: &LocomotionConfig) -> Self {
        let (name, says) = match &body.archetype {
            Archetype::Animal(params) => of_animal(params),
            Archetype::Quadruped(params) => (of_beast(params), of_coat(params)),
            Archetype::Winged(params) => of_winged(params),
            _ => (of_person(body), seen_on(body)),
        };
        Self {
            name,
            says: sentence(&says),
            moves: gait_in_words(&body.archetype, gait, drive),
        }
    }

    /// Of a craft in the scheme called `livery`.
    pub fn of_craft(
        recipe: &AvatarRecipe,
        craft: CraftType,
        livery: Option<&str>,
        drive: &LocomotionConfig,
    ) -> Self {
        let character = recipe.vehicle().character;
        let (wear, dressed) = (character.wear_tier(), character.ornateness_tier());
        let short = short_name(craft);
        let name = match (wear, dressed) {
            (WearTier::Battered, _) => format!("Old {short}"),
            (_, OrnatenessTier::Ornate) => format!("Grand {short}"),
            (WearTier::Pristine, _) => format!("New {short}"),
            _ => capital(short),
        };
        let mut says = craft.label().to_string();
        if let Some(livery) = livery {
            says += &format!(", {}", livery.to_lowercase());
        }
        says += match dressed {
            OrnatenessTier::Plain => ", plain",
            OrnatenessTier::Adorned => "",
            OrnatenessTier::Ornate => ", richly fitted out",
        };
        says += match wear {
            WearTier::Pristine => ", like new",
            WearTier::Worn => ", used",
            WearTier::Battered => ", worn",
        };
        Self {
            name,
            says: sentence(&says),
            moves: drive_in_words(craft, drive),
        }
    }
}

/// The word a craft goes by among others: `tug` for a steam tug.
fn short_name(craft: CraftType) -> &'static str {
    use crate::seeded::{AirplaneType as P, AirshipType as Z, BoatType as B};
    use crate::seeded::{HelicopterType as H, SkiffType as S};
    match craft {
        CraftType::Boat(B::Sloop) => "sloop",
        CraftType::Boat(B::Longship) => "longship",
        CraftType::Boat(B::SteamTug) => "tug",
        CraftType::Boat(B::Junk) => "junk",
        CraftType::Boat(B::Runabout) => "motorboat",
        CraftType::Boat(B::Scow) => "barge",
        CraftType::Skiff(S::Roadster) => "roadster",
        CraftType::Skiff(S::DuneBuggy) => "buggy",
        CraftType::Skiff(S::ArmouredCar) => "armoured car",
        CraftType::Skiff(S::Cyclecar) => "cyclecar",
        CraftType::Skiff(S::Wagon) => "wagon",
        CraftType::Skiff(S::Rover) => "rover",
        CraftType::Helicopter(H::Utility) => "helicopter",
        CraftType::Helicopter(H::Trainer) => "bubble copter",
        CraftType::Helicopter(H::Autogyro) => "autogyro",
        CraftType::Helicopter(H::Coaxial) => "twin-rotor",
        CraftType::Helicopter(H::Tandem) => "heavy lifter",
        CraftType::Airplane(P::HighWing) => "light plane",
        CraftType::Airplane(P::Biplane) => "biplane",
        CraftType::Airplane(P::Twin) => "airliner",
        CraftType::Airplane(P::Racer) => "racer",
        CraftType::Airship(Z::Zeppelin) => "zeppelin",
        CraftType::Airship(Z::Blimp) => "blimp",
        CraftType::Airship(Z::SteamDirigible) => "steam airship",
        CraftType::Airship(Z::SkyGalleon) => "sky galleon",
        CraftType::Airship(Z::HotAirBalloon) => "balloon",
        CraftType::Airship(Z::Hybrid) => "airship",
        CraftType::Airship(Z::Floater) => "sky jelly",
    }
}

fn sentence(words: &str) -> String {
    format!("{}.", capital(words))
}

/// `a, b and c`.
fn listed(words: &[String]) -> String {
    match words {
        [] => String::new(),
        [one] => one.clone(),
        [first @ .., last] => format!("{} and {last}", first.join(", ")),
    }
}

/// An sRGB colour in one word or two.
pub(super) fn colour(rgb: [f32; 3]) -> &'static str {
    let [r, g, b] = rgb;
    let (high, low) = (r.max(g).max(b), r.min(g).min(b));
    let spread = high - low;
    if high < 0.17 {
        return "black";
    }
    if spread < 0.10 * high.max(0.5) {
        return match high {
            h if h > 0.84 => "white",
            h if h > 0.30 => "grey",
            _ => "dark grey",
        };
    }
    // Round the wheel in sixths, red at nought.
    let hue = if high == r {
        ((g - b) / spread).rem_euclid(6.0)
    } else if high == g {
        (b - r) / spread + 2.0
    } else {
        (r - g) / spread + 4.0
    };
    let (dark, pale) = (high < 0.45, spread < 0.35 * high);
    match hue {
        h if !(0.30..5.6).contains(&h) => match (dark, pale) {
            (true, _) => "dark red",
            (_, true) => "pink",
            _ if high > 0.7 && spread < 0.55 * high => "pink",
            _ => "red",
        },
        h if h < 1.15 => match (high, pale) {
            (v, true) if v > 0.75 => "cream",
            (v, true) if v > 0.55 => "sand",
            (v, false) if v > 0.45 && h > 0.62 && v < 0.75 => "mustard",
            (v, _) if v < 0.66 => "brown",
            _ if h > 0.55 => "yellow",
            _ => "orange",
        },
        h if h < 1.5 => {
            if dark {
                "olive"
            } else if h < 1.3 {
                "yellow"
            } else {
                "green"
            }
        }
        h if h < 2.75 => {
            if dark {
                "dark green"
            } else {
                "green"
            }
        }
        h if h < 3.35 => "teal",
        h if h < 4.35 => {
            if dark {
                "navy"
            } else if pale && high > 0.6 {
                "pale blue"
            } else {
                "blue"
            }
        }
        h if h < 5.1 => "purple",
        _ if dark => "plum",
        _ => "pink",
    }
}

/// What the pieces somebody wears make them: those told first in the sentence,
/// or else all of them.
pub(super) fn kin_name(body: &EngineAvatarRecord) -> Option<&'static str> {
    let pieces = &body.extras;
    kin_of(&pieces[..pieces.len().min(TOLD)]).or_else(|| kin_of(pieces))
}

/// How many pieces a sentence tells of.
const TOLD: usize = 3;

/// A kin by the piece that says most.
fn kin_of(pieces: &[Extra]) -> Option<&'static str> {
    let has = |kind: &str| {
        pieces
            .iter()
            .find(|piece| piece.kind == kind)
            .map(|piece| piece.style.as_str())
    };
    let named = match (has("ears"), has("tail"), has("wings")) {
        (_, Some("dragon"), _) | (_, _, Some("dragon")) => "Dragon",
        (Some("cat"), ..) => "Cat ears",
        (Some("fox"), ..) => "Fox",
        (Some("wolf"), ..) => "Wolf",
        (Some("deer"), ..) => "Faun",
        (Some("fin"), ..) => "Sea folk",
        (_, _, Some("angel")) => "Angel",
        (_, _, Some("raven")) => "Raven",
        (_, _, Some("fairy" | "butterfly" | "morpho" | "dragonfly")) => "Fairy",
        (_, _, Some("bat")) => "Vampire",
        (Some("goblin"), ..) if has("teeth").is_none() => "Goblin",
        (_, Some("devil"), _) => "Imp",
        _ => match (has("horns"), has("teeth"), has("tech"), has("skin")) {
            (_, _, _, Some("stone" | "jade")) => "Statue",
            (_, _, _, Some("spirit")) => "Spirit",
            (_, _, Some(_), _) => "Robot",
            (Some("dragon" | "ram"), ..) if has("scales").is_some() => "Dragon",
            (Some(_), ..) => "Imp",
            (_, Some("tusks" | "boar"), ..) => "Orc",
            (_, Some("fangs"), ..) => "Vampire",
            _ if has("ears") == Some("elf") => "Elf",
            _ if has("antlers").is_some() => "Faun",
            _ if has("tattoo").is_some() => "Tattoos",
            _ if has("facepaint").is_some() => "Face paint",
            _ => return None,
        },
    };
    Some(named)
}

fn of_person(body: &EngineAvatarRecord) -> String {
    if let Some(kin) = kin_name(body) {
        return kin.to_string();
    }
    match body.outfit.over.style.as_str() {
        "robe" => return "Robe".to_string(),
        "breastplate" => return "Knight".to_string(),
        "suit" => return "Space suit".to_string(),
        "cloak" => return "Cloak".to_string(),
        _ => {}
    }
    if body.composites.age >= 62 {
        return match body.composites.femininity {
            f if f > 0.25 => "Granny",
            f if f < -0.25 => "Grandpa",
            _ => "Elder",
        }
        .to_string();
    }
    match body.hair.scalp.style {
        ScalpStyle::Crest { .. } => return "Punk".to_string(),
        ScalpStyle::Afro { .. } => return "Afro".to_string(),
        ScalpStyle::Braids { .. } => return "Braids".to_string(),
        ScalpStyle::Locs => return "Locs".to_string(),
        ScalpStyle::Curly { .. } => return "Curls".to_string(),
        ScalpStyle::TopKnot => return "Topknot".to_string(),
        ScalpStyle::None => return "Bald".to_string(),
        _ => {}
    }
    let hair = colour(body.hair.scalp.roots);
    if matches!(hair, "blue" | "green" | "teal" | "purple" | "pink" | "red") {
        return format!("{} hair", capital(hair));
    }
    capital(&garment(body))
}

/// The garment that is seen first, with its colour: `blue jumper`.
fn garment(body: &EngineAvatarRecord) -> String {
    let (name, dye) = garment_seen(body);
    format!("{} {name}", colour(dye))
}

/// The name of the garment that is seen first, and what it is dyed.
pub(super) fn garment_seen(body: &EngineAvatarRecord) -> (&str, [f32; 3]) {
    let [top, over, ..] = body.outfit.slots();
    let worn = if over.style == symbios_avatar::dress::NONE || top.style == "dress" {
        top
    } else {
        over
    };
    let name = match worn.style.as_str() {
        "tee" => "T-shirt",
        "top" if worn.length > 0.9 => "long-sleeved top",
        "sweater" => "jumper",
        "tank" => "tank top",
        "suit" => "space suit",
        other => other,
    };
    (name, worn.colour)
}

/// What is seen on a person: what nobody is born with or else the hair, and
/// the clothes.
fn seen_on(body: &EngineAvatarRecord) -> String {
    let mut seen: Vec<String> = Vec::new();
    for piece in &body.extras {
        let said = match piece.kind.as_str() {
            "ears" if piece.style == "elf" => "pointed ears",
            "ears" => "ears",
            "tail" => "a tail",
            "horns" | "unicorn" => "horns",
            "antlers" => "antlers",
            "antennae" => "feelers",
            "wings" => "wings",
            "halo" => "a halo",
            "crown" => "a crown",
            "scales" => "scales",
            "skin" if piece.style == "tinted" => {
                seen.push(format!("{} skin", piece.colour.map_or("odd", colour)));
                continue;
            }
            "skin" if matches!(piece.style.as_str(), "stone" | "jade") => "skin of stone",
            "skin" if piece.style == "undead" => "pale skin",
            "skin" => "see-through skin",
            "tattoo" => "tattoos",
            "facepaint" => "face paint",
            "mask" => "a mask",
            "tech" => "machine parts",
            "machines" => "a machine on the back",
            "cape" => "a cape",
            "teeth" => "fangs",
            "feet" => "paws or hooves",
            "aura" | "flames" | "spell" => "a glow",
            "familiar" => "a companion",
            "fins" => "fins",
            "spines" => "spines",
            "crystals" => "crystals",
            "cracks" => "glowing cracks",
            _ => continue,
        };
        // A foot is told by what it is.
        let said = match (piece.kind.as_str(), piece.style.as_str()) {
            ("feet", "cloven" | "fiend") => "hooves",
            ("feet", "cat" | "wolf") => "paws",
            ("feet", "bird" | "dragon") => "claws",
            ("feet", _) => "machine feet",
            ("teeth", "tusks" | "boar") => "tusks",
            _ => said,
        };
        if !seen.iter().any(|had| had == said) && seen.len() < TOLD {
            seen.push(said.to_string());
        }
    }
    if seen.is_empty() {
        seen.push(hair(body));
    }
    format!("{}, {}", listed(&seen), garment(body))
}

fn hair(body: &EngineAvatarRecord) -> String {
    let scalp = &body.hair.scalp;
    // By the names one chooses it by.
    let shade = super::looks::hair_colour(scalp.roots).to_lowercase();
    match scalp.style {
        ScalpStyle::None => "a bald head".to_string(),
        ScalpStyle::Curly { .. } | ScalpStyle::Coily => format!("{shade} curls"),
        ScalpStyle::Afro { .. } => format!("a {shade} afro"),
        ScalpStyle::Braids { .. } => format!("{shade} braids"),
        ScalpStyle::Locs => format!("{shade} locs"),
        ScalpStyle::Crest { .. } => format!("a {shade} crest of hair"),
        ScalpStyle::Bun { .. } | ScalpStyle::TopKnot => format!("{shade} hair in a knot"),
        ScalpStyle::TiedBack { .. } => format!("{shade} hair tied back"),
        ScalpStyle::Long { .. } | ScalpStyle::Fringe | ScalpStyle::Tucked => {
            format!("long {shade} hair")
        }
        ScalpStyle::Bob { .. } | ScalpStyle::Bell { .. } => format!("a {shade} bob"),
        _ => format!("short {shade} hair"),
    }
}

fn of_animal(params: &AnimalParams) -> (String, String) {
    let name = Breed::of(params).label();
    let name = if is_a_cub(params) {
        format!("Young {}", name.to_lowercase())
    } else {
        name
    };
    let mut says = off_its_kind(params.traits.size, ["small, ", "", "large, "]).to_string();
    says += params.dressed().name;
    says += " coat";
    says += off_its_kind(params.traits.fur, [", short fur", "", ", long fur"]);
    let own = params.kind();
    for (count, its, what) in [
        (params.heads, own.heads, "heads"),
        (params.tails, own.tails, "tails"),
    ] {
        // As many as its species has is what its name says.
        if count > 0 && count != its {
            says += &format!(", {count} {}", if count == 1 { &what[..4] } else { what });
        }
    }
    (name, says)
}

fn of_beast(params: &QuadrupedParams) -> String {
    let grown = &params.ornaments;
    if grown.horn.is_some() && params.family == Family::Horse {
        return "Unicorn".to_string();
    }
    let name = AvatarKind::Beast(symbios_avatar::plan::Blended::lineage(params)).label();
    if grown.antlers.is_some() {
        return format!("Antlered {}", name.to_lowercase());
    }
    name
}

/// The colour a coat is seen as from the side, and its darker one: what the
/// engine paints a flank with, its patches and grizzles in one.
pub(super) fn coat_colours(coat: &Coat) -> ([f32; 3], [f32; 3]) {
    let of = |channel| coat_colour(coat, channel);
    let mixed = |from: [f32; 3], to: [f32; 3], share: f32| {
        std::array::from_fn(|i| from[i] + (to[i] - from[i]) * share)
    };
    let (dark, light, white) = (
        of(CoatChannel::Dark),
        of(CoatChannel::Light),
        of(CoatChannel::White),
    );
    // The own colour of a red coat is its light, of every other its dark.
    let own = match coat.pigment {
        Pigment::Red => light,
        Pigment::Black | Pigment::Liver => dark,
    };
    let seen = match coat.agouti {
        _ if coat.white == White::Extreme => white,
        _ if coat.points => match coat.colours.light {
            Some(light) => light,
            None => mixed(white, light, 0.3),
        },
        _ if coat.dun => light,
        Agouti::Solid if coat.pattern == Pattern::Brindle => light,
        Agouti::Solid | Agouti::TanPoints => own,
        Agouti::Wild => mixed(light, dark, 0.42),
        Agouti::Sable | Agouti::Bay => light,
    };
    let picked = coat.colours.dark.is_some() || coat.colours.light.is_some();
    let greyed = coat.merle || (coat.pattern == Pattern::Dapple && !picked);
    let grey = [0.5, 0.5, 0.52];
    (if greyed { mixed(seen, grey, 0.6) } else { seen }, dark)
}

/// The name of a fur's colour: what is orange on a jumper is ginger on a cat.
pub(super) fn fur(rgb: [f32; 3]) -> &'static str {
    let high = rgb.into_iter().fold(0.0, f32::max);
    let spread = high - rgb.into_iter().fold(1.0, f32::min);
    match colour(rgb) {
        "blue" | "pale blue" if spread < 0.2 * high => "blue-grey",
        "brown" if high > 0.45 && spread > 0.7 * high => "ginger",
        "orange" => "ginger",
        "yellow" | "mustard" => "golden",
        "sand" => "fawn",
        named => named,
    }
}

fn of_coat(params: &QuadrupedParams) -> String {
    let coat = &params.coat;
    let (seen, dark) = coat_colours(coat);
    // Dark on a coat that is dark all over: nothing to see.
    let lost = seen.iter().zip(dark).all(|(a, b)| (a - b).abs() < 0.1);
    let (seen, dark) = (fur(seen), fur(dark));
    let marked = |marks: &str| {
        // A mark in the colour it lies on is a shade of it.
        let shade = if dark == seen { "darker" } else { dark };
        format!("{shade} {marks}")
    };
    let mut marks = Vec::new();
    match coat.pattern {
        Pattern::Dapple => marks.push("pale dapples".to_string()),
        _ if lost || coat.white == White::Extreme => {}
        Pattern::Mackerel | Pattern::Blotched | Pattern::Brindle => marks.push(marked("stripes")),
        Pattern::Spotted | Pattern::Rosettes => marks.push(marked("spots")),
        Pattern::None | Pattern::Ticked => {}
    }
    if coat.points && !lost {
        marks.push(marked("face and feet"));
    }
    match coat.white {
        _ if seen == "white" => {}
        White::Socks => marks.push("white feet".to_string()),
        White::Irish => marks.push("a white chest".to_string()),
        White::Piebald => marks.push("white patches".to_string()),
        White::None | White::Extreme => {}
    }
    let size = match params.height {
        h if h < 0.4 => "small, ",
        h if h > 1.1 => "tall, ",
        _ => "",
    };
    if marks.is_empty() {
        format!("{size}{seen}")
    } else {
        format!("{size}{seen} with {}", listed(&marks))
    }
}

/// The bird a head makes, told by the feathers the engine offers it.
pub(super) fn bird(params: &WingedParams) -> &'static str {
    match params.plumage_for_head() {
        kind if kind == Plumage::OWL => "Owl",
        kind if kind == Plumage::PARROT => "Parrot",
        kind if kind == Plumage::CROW => "Crow",
        kind if kind == Plumage::SONGBIRD => "Songbird",
        _ => "Bird",
    }
}

fn of_winged(params: &WingedParams) -> (String, String) {
    let kin = symbios_avatar::plan::Blended::lineage(params);
    let name = if kin.crossed().is_none() && kin.family == WingedFamily::Bird {
        bird(params).to_string()
    } else {
        AvatarKind::Winged(kin).label()
    };
    let says = if kin.leading() == WingedFamily::Bird {
        let of = &params.plumage;
        let (head, upper, under) = (colour(of.head), colour(of.upper), colour(of.under));
        if head != upper {
            format!("{upper} feathers, {head} head")
        } else if upper == under {
            format!("{upper} feathers")
        } else {
            format!("{upper} feathers, {under} underneath")
        }
    } else {
        let coat = params.coat.unwrap_or_else(|| kin.leading().default_coat());
        format!("{} fur, wings of skin", fur(coat_colours(&coat).0))
    };
    (name, says)
}

fn gait_in_words(body: &Archetype, gait: &GaitParams, drive: &LocomotionConfig) -> String {
    let speed = match drive {
        LocomotionConfig::Humanoid(on_foot) => on_foot.walk_speed.0,
        _ => 0.0,
    };
    let pace = pace_on_foot(speed);
    let person = !matches!(
        body,
        Archetype::Animal(_) | Archetype::Quadruped(_) | Archetype::Winged(_)
    );
    let verb = match body {
        Archetype::Winged(_) => "Walks and flies",
        Archetype::Animal(_) | Archetype::Quadruped(_) => "Runs",
        _ => "Walks",
    };
    let bounce = gait.step_bounce_amplitude.0;
    match person {
        true => format!("{verb}: {pace}, {}", spring(bounce)),
        false => format!("{verb}: {pace}"),
    }
}

/// How fast somebody walks at `speed` (m/s).
pub(super) fn pace_on_foot(speed: f32) -> &'static str {
    match speed {
        s if s < 4.5 => "slow",
        s if s < 5.4 => "easy",
        s if s < 7.0 => "brisk",
        _ => "fast",
    }
}

/// How somebody's step looks that lifts them by `bounce` (m).
pub(super) fn spring(bounce: f32) -> &'static str {
    match bounce {
        b if b < 0.022 => "smooth",
        b if b < 0.038 => "a little springy",
        _ => "springy",
    }
}

fn drive_in_words(craft: CraftType, drive: &LocomotionConfig) -> String {
    // Where the push and the drag balance (m/s).
    let top = |force: f32, mass: f32, damping: f32| force / mass.max(1.0) / damping.max(0.05);
    let speed = match drive {
        LocomotionConfig::HoverBoat(p) => top(p.drive_force.0, p.mass.0, p.linear_damping.0),
        LocomotionConfig::Car(p) => top(p.drive_force.0, p.mass.0, p.linear_damping.0),
        LocomotionConfig::Helicopter(p) => top(p.cyclic_force.0, p.mass.0, p.linear_damping.0),
        LocomotionConfig::Airplane(p) => p.cruise_speed.0,
        _ => 0.0,
    };
    let verb = match craft {
        CraftType::Boat(_) => "Sails",
        CraftType::Skiff(_) => "Drives",
        CraftType::Airship(_) => "Floats",
        CraftType::Helicopter(_) | CraftType::Airplane(_) => "Flies",
    };
    let pace = match speed {
        s if s < 4.5 => "slow and steady",
        s if s < 7.5 => "easy",
        s if s < 12.0 => "brisk",
        _ => "fast",
    };
    format!("{verb}: {pace}")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A coat is called by what is painted: a colour somebody picked, and the
    /// side the light and the dark lie on.
    #[test]
    fn a_coat_is_called_what_it_is_seen_as() {
        let says = |change: &dyn Fn(&mut Coat)| {
            let mut coat = Coat {
                pigment: Pigment::Black,
                ..Coat::default()
            };
            change(&mut coat);
            let params = QuadrupedParams {
                coat,
                height: 0.8,
                ..QuadrupedParams::default()
            };
            of_coat(&params)
        };
        assert_eq!(says(&|_| {}), "black");
        assert_eq!(says(&|coat| coat.pigment = Pigment::Red), "ginger");
        // A bay is ginger with black legs, not a black horse.
        let bay = says(&|coat| {
            coat.agouti = Agouti::Bay;
            coat.white = White::Socks;
        });
        assert_eq!(bay, "ginger with white feet");
        let picked = says(&|coat| {
            coat.colours.dark = Some([0.10, 0.36, 0.42]);
            coat.colours.light = Some([0.40, 0.72, 0.74]);
            coat.agouti = Agouti::Bay;
            coat.pattern = Pattern::Mackerel;
        });
        assert_eq!(picked, "teal with darker stripes");
        // Stripes nobody can see are not told of.
        assert_eq!(says(&|coat| coat.pattern = Pattern::Mackerel), "black");
    }
}
