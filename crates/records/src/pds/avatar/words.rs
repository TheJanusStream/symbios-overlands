//! What an avatar is called and what is said of it in a list of rolls (#2121):
//! a short name, one sentence, and how it gets about.
//!
//! All three are read off the finished avatar, never off the wish for one: a
//! person asked to be strange who came out with ears is told by the ears.

use symbios_avatar::anim::Flier;
use symbios_avatar::hair::ScalpStyle;
use symbios_avatar::{AnimalParams, Archetype, Extra};

use super::gait::GaitParams;
use super::locomotion::LocomotionConfig;
use super::looks::{is_a_cub, off_its_kind};
use super::wardrobe::EngineAvatarRecord;
use crate::seeded::avatar::breed::{Breed, capital, clad_in};
use crate::seeded::avatar::recipe::AvatarRecipe;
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
            Archetype::Animal(params) => of_animal(params, &body.extras),
            _ => (of_person(body), seen_on(body)),
        };
        Self {
            name,
            says: sentence(&says),
            moves: gait_in_words(body, gait, drive),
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
            h if h > 0.80 => "white",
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
        h if h < 1.05 => match (high, pale) {
            (v, true) if v > 0.75 => "cream",
            (v, true) if v > 0.55 => "sand",
            (v, false) if v > 0.45 && h > 0.62 && v < 0.75 => "mustard",
            // A strong one is rust long before it is bright.
            (v, _) if v < 0.66 && (v < 0.5 || spread < 0.65 * v) => "brown",
            _ if h > 0.55 => "yellow",
            _ => "orange",
        },
        h if h < 1.5 => {
            if dark {
                "olive"
            } else if h < 1.3 && !pale {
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
        h if h < 4.2 => {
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
    // A hat that says it all.
    match hat_seen(body) {
        Some("wizard") => return "Wizard".to_string(),
        Some("helm") => return "Knight".to_string(),
        Some("kabuto") => return "Kabuto".to_string(),
        Some("tricorne") => return "Tricorne".to_string(),
        Some("tophat") => return "Top hat".to_string(),
        _ => {}
    }
    match body.outfit.over.style.as_str() {
        "robe" => return "Robe".to_string(),
        "breastplate" | "mail" | "plate" => return "Knight".to_string(),
        "toga" => return "Toga".to_string(),
        "suit" => return "Space suit".to_string(),
        "cloak" => return "Cloak".to_string(),
        "kimono" => return "Kimono".to_string(),
        "gi" => return "Judo suit".to_string(),
        "sari" => return "Sari".to_string(),
        "poncho" => return "Poncho".to_string(),
        "tailcoat" => return "Tailcoat".to_string(),
        "corset" => return "Corset".to_string(),
        _ => {}
    }
    match body.outfit.top.style.as_str() {
        "gown" => return "Ball gown".to_string(),
        "pirate" => return "Pirate".to_string(),
        "hanbok" => return "Hanbok".to_string(),
        "cheongsam" => return "Cheongsam".to_string(),
        "caftan" => return "Caftan".to_string(),
        _ => {}
    }
    match body.outfit.trousers.style.as_str() {
        "kilt" => return "Kilt".to_string(),
        "hakama" => return "Hakama".to_string(),
        "tutu" => return "Tutu".to_string(),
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
    let [top, over, legs, ..] = body.outfit.slots();
    let whole = matches!(
        top.style.as_str(),
        "dress" | "sundress" | "gown" | "hanbok" | "cheongsam" | "caftan"
    );
    let worn = if whole {
        top
    } else if over.style != symbios_avatar::dress::NONE {
        over
    } else if legs.style == "jumpsuit" {
        // It goes over the top, and that is all one sees.
        legs
    } else {
        top
    };
    let name = match worn.style.as_str() {
        "tee" => "T-shirt",
        "top" if worn.length > 0.9 => "long-sleeved top",
        "sweater" => "jumper",
        "tank" => "tank top",
        "suit" => "space suit",
        "polo" => "polo shirt",
        "gown" => "ball gown",
        "pirate" => "pirate shirt",
        "biker" => "leather jacket",
        "denim" => "denim jacket",
        "trench" => "trench coat",
        "puffer" => "puffer jacket",
        "mail" => "mail shirt",
        "gi" => "judo jacket",
        "bomber" => "bomber jacket",
        "labcoat" => "lab coat",
        "plate" => "plate armour",
        other => other,
    };
    (name, worn.colour)
}

/// The style of the hat somebody is seen in: of the outfit's one that is not
/// kept off by a crown or by a head that burns.
pub(super) fn hat_seen(body: &EngineAvatarRecord) -> Option<&str> {
    let hat = body.outfit.head.style.as_str();
    let kept_off = |piece: &Extra| matches!(piece.kind.as_str(), "crown" | "flames");
    (hat != symbios_avatar::dress::NONE && !body.extras.iter().any(kept_off)).then_some(hat)
}

/// What a hat is called.
pub(super) fn hat_name(style: &str) -> &str {
    match style {
        "bucket" => "bucket hat",
        "straw" => "straw hat",
        "felt" => "felt hat",
        "furhat" => "fur hat",
        "tophat" => "top hat",
        "sedge" => "sedge hat",
        "wizard" => "wizard's hat",
        "helm" => "helmet",
        other => other,
    }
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
    let hat = hat_seen(body);
    if seen.is_empty() {
        // Nothing is seen of the hair under a headscarf.
        seen.push(match hat {
            Some("headscarf") => "a headscarf".to_string(),
            Some(hat) => format!("{} under a {}", hair(body), hat_name(hat)),
            None => hair(body),
        });
    } else if let Some(hat) = hat {
        return format!(
            "{}, {} and a {}",
            listed(&seen),
            garment(body),
            hat_name(hat)
        );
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

/// What a piece out of a fable makes an animal, by the one that says most:
/// `Winged`, as in a winged fox.
pub(super) fn fabled(extras: &[Extra]) -> Option<&'static str> {
    let has = |kind: &str| {
        let mut worn = extras.iter().filter(|piece| piece.kind == kind);
        worn.next().map(|piece| piece.style.as_str())
    };
    let named = match has("wings") {
        Some(symbios_avatar::extras::NONE) | None => match (has("spines"), has("horns")) {
            (Some("crystals"), _) => "Crystal",
            _ if has("unicorn").is_some() => "One-horned",
            _ if has("antlers").is_some() => "Antlered",
            (_, Some(style)) if style != symbios_avatar::extras::NONE => "Horned",
            _ => return None,
        },
        Some("butterfly" | "morpho" | "moth" | "fairy" | "dragonfly") => "Fairy",
        Some("dragon" | "bat" | "demon") => "Dragon",
        Some(_) => "Winged",
    };
    Some(named)
}

/// How many letters a name may have on a card.
const LONGEST_NAME: usize = 24;

fn of_animal(params: &AnimalParams, extras: &[Extra]) -> (String, String) {
    let plain = Breed::of(params).label();
    let with = |word: &str, name: &str| format!("{word} {}", name.to_lowercase());
    let fabled = fabled(extras).map(|word| with(word, &plain));
    let young = is_a_cub(params);
    // The most of it that a card has room for: the fable says more than the age.
    let name = [
        fabled
            .as_ref()
            .filter(|_| young)
            .map(|own| with("Young", own)),
        fabled.clone(),
        young.then(|| with("Young", &plain)),
    ]
    .into_iter()
    .flatten()
    .find(|name| name.chars().count() <= LONGEST_NAME)
    .unwrap_or(plain);
    let mut says = off_its_kind(params.traits.size, ["small, ", "", "large, "]).to_string();
    says += params.dressed().name;
    let covering = params.kind().covering();
    says += " ";
    says += clad_in(covering);
    if covering.has_fur() {
        says += off_its_kind(params.traits.fur, [", short fur", "", ", long fur"]);
    }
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

fn gait_in_words(body: &EngineAvatarRecord, gait: &GaitParams, drive: &LocomotionConfig) -> String {
    let speed = match drive {
        LocomotionConfig::Humanoid(on_foot) => on_foot.walk_speed.0,
        _ => 0.0,
    };
    let pace = pace_on_foot(speed);
    if !matches!(body.archetype, Archetype::Animal(_)) {
        let bounce = gait.step_bounce_amplitude.0;
        let verb = body.flier().map_or("Walks", |_| "Walks and flies");
        return format!("{verb}: {pace}, {}", spring(bounce));
    }
    let verb = match body.flier() {
        Some(Flier::Bird) => "Walks and flies",
        Some(Flier::Glider) => "Runs and glides",
        Some(_) => "Runs and flies",
        None => "Runs",
    };
    format!("{verb}: {pace}")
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
    use super::colour;

    /// The cloths of the engine's wardrobe, as a person would call them.
    #[test]
    fn a_colour_is_called_what_people_call_it() {
        for (rgb, name) in [
            ([0.84, 0.82, 0.77], "white"),
            ([0.74, 0.75, 0.77], "grey"),
            ([0.80, 0.77, 0.70], "cream"),
            ([0.60, 0.45, 0.29], "brown"),
            ([0.44, 0.27, 0.17], "brown"),
            ([0.64, 0.33, 0.14], "orange"),
            ([0.80, 0.63, 0.28], "yellow"),
            ([0.62, 0.66, 0.52], "green"),
            ([0.33, 0.36, 0.19], "olive"),
            ([0.13, 0.16, 0.25], "navy"),
            ([0.60, 0.70, 0.79], "pale blue"),
            ([0.58, 0.54, 0.68], "purple"),
            ([0.09, 0.09, 0.10], "black"),
        ] {
            assert_eq!(colour(rgb), name, "{rgb:?}");
        }
    }
}
