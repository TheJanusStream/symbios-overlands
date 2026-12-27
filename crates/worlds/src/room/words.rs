//! A world that is laid out and not built, in a few words (#2119): what a
//! person reads beside its small picture ([`super::model`]).

use super::build::Outline;
use super::hour::Mood;
use crate::pds::room::WeatherKind;
use crate::seeded::{BiomeArchetype, LandKind, PlaceKind, ThemeArchetype};

/// What a world is, in three short lines.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Words {
    /// "A medieval village round its square".
    pub place: String,
    /// "in a mountain valley, among pines".
    pub land: String,
    /// "Late in the day, with rain now and then".
    pub sky: String,
    /// "With a pirate quarter and violet leaves", of a strange one.
    pub strange: Option<String>,
}

/// `outline` in words.
pub fn words(outline: &Outline) -> Words {
    let recipe = &outline.recipe;
    Words {
        place: place(recipe.place, recipe.theme),
        land: format!("{}, {}", on(recipe.land), growing(recipe.biome)),
        sky: format!("{}, {}", at(outline.hour.mood), under(outline)),
        strange: outline.style.strange.words(&outline.town),
    }
}

/// A theme as it stands before a noun, with its article: "a medieval".
pub(super) fn of(theme: ThemeArchetype) -> &'static str {
    use ThemeArchetype as T;
    match theme {
        T::ModernCity => "a modern",
        T::IndustrialPark => "an industrial",
        T::Suburban => "a suburban",
        T::RuralFarmland => "a country",
        T::CoastalResort => "a seaside",
        T::CivicCampus => "a campus",
        T::SportsRec => "a sports",
        T::Roadside => "a roadside",
        T::Medieval => "a medieval",
        T::Fantasy => "an enchanted",
        T::Nordic => "a Norse",
        T::FeudalJapan => "a Japanese",
        T::AncientClassical => "an ancient",
        T::Mesoamerican => "a Mesoamerican",
        T::WildWest => "a Wild West",
        T::Pirate => "a pirate",
        T::GothicHorror => "a gothic",
        T::Steampunk => "a steampunk",
        T::Solarpunk => "a solarpunk",
        T::Cyberpunk => "a cyberpunk",
        T::PostApoc => "a scavengers'",
        T::SpaceOutpost => "a spacefarers'",
        T::AlienMonolithic => "a monolithic alien",
        T::AlienOrganic => "a grown alien",
    }
}

fn place(place: PlaceKind, theme: ThemeArchetype) -> String {
    let what = match place {
        PlaceKind::Village => "village round its square",
        PlaceKind::MainStreet => "town on one main street",
        PlaceKind::Steps => "town in terraces",
        PlaceKind::HarbourFront => "harbour town",
        PlaceKind::Castle => "stronghold and the town at its foot",
        PlaceKind::Crossroads => "market where two roads cross",
        PlaceKind::Compound => "compound behind one gate",
        PlaceKind::Camp => "camp round its fire",
        PlaceKind::Farm => "farm among its fields",
        PlaceKind::Ruins => "town in ruins",
    };
    let mut said = format!("{} {what}", of(theme));
    if let Some(first) = said.get_mut(0..1) {
        first.make_ascii_uppercase();
    }
    said
}

fn on(land: LandKind) -> &'static str {
    match land {
        LandKind::Valley => "in a mountain valley",
        LandKind::Terraces => "on a terraced slope",
        LandKind::Tables => "among table mountains",
        LandKind::Harbour => "in a bay between hills",
        LandKind::Crater => "on a crater island",
        LandKind::Peak => "under a lone mountain",
        LandKind::Gorge => "in a gorge",
        LandKind::Hill => "on a hill in open land",
        LandKind::Islands => "on one of several islands",
        LandKind::Headland => "on a headland between two bays",
    }
}

fn growing(biome: BiomeArchetype) -> &'static str {
    use BiomeArchetype::*;
    match biome {
        Lush => "green all round",
        Jungle => "deep in the jungle",
        TemperateForest => "among broad-leaved trees",
        Boreal => "among dark firs",
        Alpine => "above the last trees",
        Tundra => "in the tundra",
        Glacial => "in the ice",
        Arid => "in the desert",
        Badlands => "in the badlands",
        Savanna => "in the savanna",
        Coastal => "with sand and sea wind",
        Wetland => "between reeds and pools",
        Meadow => "in flowering meadows",
        Volcanic => "on black lava",
    }
}

fn at(mood: Mood) -> &'static str {
    match mood {
        Mood::Day => "By day",
        Mood::Low => "Late in the day",
        Mood::Golden => "In the golden hour",
        Mood::Blue => "At nightfall",
        Mood::Night => "By moonlight",
    }
}

fn under(outline: &Outline) -> String {
    let what = match outline.climate.kind {
        WeatherKind::Overcast => "a grey sky",
        WeatherKind::Rain => "rain",
        WeatherKind::Storm => "storms",
        WeatherKind::Snow => "snow",
        WeatherKind::Fog => "fog",
        WeatherKind::Dust => "dust storms",
        WeatherKind::Unknown => return "with a clear sky".into(),
    };
    // No seeded world's sky is foul for more than a third of the time.
    let often = if outline.climate.share < 0.16 {
        "now and then"
    } else {
        "every so often"
    };
    format!("with {what} {often}")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every kind of world reads as a sentence, begins with a capital and
    /// says no word of the code's.
    #[test]
    fn every_world_reads_as_a_sentence() {
        for theme in ThemeArchetype::ALL {
            for kind in PlaceKind::ALL {
                let said = place(kind, theme);
                assert!(said.starts_with("A ") || said.starts_with("An "), "{said}");
                let next = said.split(' ').nth(1).expect("a word");
                let vowel = next.starts_with(['a', 'e', 'i', 'o', 'u']);
                assert_eq!(said.starts_with("An "), vowel, "{said}");
            }
        }
    }
}
