//! Worlds in the Catalogue (#1841, epic #1837): ready-made worlds of every
//! kind, which an owner can load into their own world or copy to their
//! Inventory as a world item.
//!
//! An entry is a **recipe**, not a stored record, as an avatar entry is
//! ([`crate::listing::avatars`]). A world on its own ground is a line of
//! [`Recipe`]: a land, a place on it, a style and a climate, with a seed for
//! everything those leave open. A world of Berlin is the first seed at or
//! after a start whose scene and source draw hold the entry's borough and
//! style ([`find_matching_seed`]), on the square
//! [`RegionSource::for_seed`] draws. Either is built for the signed-in
//! owner's DID - the world's name, banner and monument follow the owner, as
//! those of any world made for them do. Nothing here draws a world of its own.
//!
//! **Never built on selection, and never cached.** A build is the whole
//! procedural pipeline, a frame's stall and more, and a built world is up to
//! a few hundred kilobytes of record, so the detail panel's text card reads
//! the entry's own lines alone, and [`WorldEntry::build`] runs only on a
//! Load or a Copy click, once per click. A Berlin entry's start is the seed
//! its own hunt finds, so the hunt a click runs is one trial.
//!
//! **Coverage.** One entry per [`ThemeArchetype`] on ground of its own:
//! together they show every [`LandKind`], every [`PlaceKind`] and every
//! [`BiomeArchetype`], and each is a world some seed could draw
//! ([`Recipe::fits`]). And one Berlin entry per [`Borough`], on a square of
//! real Berlin in that borough, dressed in a theme a city suits.
//!
//! **Seeds may draw differently in a later version** - cross-version
//! determinism is not a constraint on the seeded builders. The test
//! `every_entry_draws_the_world_it_is_named_for` is what catches a Berlin
//! entry that drifted: each must find its seed inside [`HUNT_BUDGET`].

use geodata::berlin::Borough;

use crate::pds::RoomRecord;
use crate::seeded::recipe::{LandKind, PlaceKind, Recipe};
use crate::seeded::{
    BiomeArchetype, Blueprint, Quarter, RegionSource, SceneCharacter, SourceKind, ThemeArchetype,
    scene::find_matching_seed,
};
use crate::worlds::{build_room_of, build_room_with_source};

/// How many trials past its start a Berlin entry's hunt may take. The
/// hunt's own cap is two million trials, a safety net; an entry's
/// hunt runs on the UI thread on a click, so its start is chosen to land at
/// once, and this is the bound the drift test holds it to.
pub const HUNT_BUDGET: u64 = 4_096;

/// The Catalogue section the worlds list under.
pub const CATEGORY: &str = "Worlds";

/// The group a procedural entry lists under.
pub const PROCEDURAL_GROUP: &str = "Procedural";

/// The group a Berlin entry lists under.
pub const BERLIN_GROUP: &str = "Berlin";

/// The order the browse tree lists the groups in.
pub const GROUP_ORDER: [&str; 2] = [PROCEDURAL_GROUP, BERLIN_GROUP];

/// The ground a world entry stands on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ground {
    /// Its own terrain: this land with this place on it, in this climate.
    Procedural {
        land: LandKind,
        place: PlaceKind,
        biome: BiomeArchetype,
    },
    /// A square of real Berlin whose middle lies in this borough.
    Berlin(Borough),
}

/// One world the Catalogue offers.
pub struct WorldEntry {
    /// Stable identifier, unique across the whole Catalogue - every slug
    /// starts `worlds_`, which no item's or avatar's does.
    pub slug: &'static str,
    /// The name the Catalogue lists it under.
    pub name: &'static str,
    /// What it is, in one line.
    pub description: &'static str,
    /// The theme its settlement - or for Berlin, its buildings - is
    /// dressed in.
    pub theme: ThemeArchetype,
    /// The ground it stands on.
    pub ground: Ground,
    /// The seed of what its other lines leave open; for Berlin, where the
    /// hunt starts.
    pub start: u64,
}

impl WorldEntry {
    const fn procedural(
        slug: &'static str,
        name: &'static str,
        description: &'static str,
        theme: ThemeArchetype,
        (land, place, biome): (LandKind, PlaceKind, BiomeArchetype),
        start: u64,
    ) -> Self {
        Self {
            slug,
            name,
            description,
            theme,
            ground: Ground::Procedural { land, place, biome },
            start,
        }
    }

    const fn berlin(
        slug: &'static str,
        name: &'static str,
        description: &'static str,
        borough: Borough,
        theme: ThemeArchetype,
        start: u64,
    ) -> Self {
        Self {
            slug,
            name,
            description,
            theme,
            ground: Ground::Berlin(borough),
            start,
        }
    }

    /// The recipe of a world on its own ground; `None` for Berlin.
    pub fn recipe(&self) -> Option<Recipe> {
        let Ground::Procedural { land, place, biome } = self.ground else {
            return None;
        };
        let mut recipe = Recipe::for_seed(self.start);
        recipe.theme = self.theme;
        (recipe.land, recipe.place, recipe.biome) = (land, place, biome);
        // A style is shown as itself, and as its description has it: no other
        // people's quarter in it, and nobody indoors.
        let sliders = &mut recipe.sliders;
        sliders.strange = sliders.strange.min(0.5);
        sliders.lively = sliders.lively.max(0.5);
        Some(recipe)
    }

    /// The seed a Berlin entry builds from: the first at or after its start
    /// that draws Berlin, its borough and its style. `None` for a world on its own
    /// ground, and when the hunt fails, which the drift test forbids.
    pub fn berlin_seed(&self) -> Option<u64> {
        let borough = self.borough()?;
        find_matching_seed(self.start, |seed| {
            // The style leaves one seed in twenty-four, so it is asked first.
            let source = RegionSource::for_seed(seed);
            SceneCharacter::for_seed(seed).theme == self.theme
                && source.kind == SourceKind::Berlin
                && source.borough() == Some(borough)
        })
    }

    /// What it is made from, for the window for new worlds (#2119).
    pub fn blueprint(&self) -> Option<Blueprint> {
        if let Some(recipe) = self.recipe() {
            return Some(Blueprint::Own(recipe));
        }
        let seed = self.berlin_seed()?;
        let square = RegionSource::for_seed(seed).berlin_square()?;
        Some(Blueprint::Berlin(Quarter { seed, square }))
    }

    /// The world this entry builds for the owner `did`, with the seed it
    /// was built from. The whole procedural pipeline, so only ever on a
    /// click. `None` only when a Berlin entry's hunt fails.
    pub fn build(&self, did: &str) -> Option<(u64, RoomRecord)> {
        #[cfg(test)]
        BUILDS.with(|n| n.set(n.get() + 1));
        if let Some(recipe) = self.recipe() {
            return Some((recipe.seed, build_room_of(recipe, did)));
        }
        let seed = self.berlin_seed()?;
        let berlin = RegionSource::for_seed(seed).berlin_square();
        Some((seed, build_room_with_source(seed, did, berlin)))
    }

    /// The group the entry lists under: [`PROCEDURAL_GROUP`] or
    /// [`BERLIN_GROUP`].
    pub fn group(&self) -> &'static str {
        match self.ground {
            Ground::Procedural { .. } => PROCEDURAL_GROUP,
            Ground::Berlin(_) => BERLIN_GROUP,
        }
    }

    /// What kind of world it is, for the detail card.
    pub fn kind_label(&self) -> &'static str {
        match self.ground {
            Ground::Procedural { .. } => "A procedural world, on terrain of its own",
            Ground::Berlin(_) => "A square kilometre of real Berlin",
        }
    }

    /// The borough a Berlin entry stands in.
    pub fn borough(&self) -> Option<Borough> {
        match self.ground {
            Ground::Berlin(borough) => Some(borough),
            Ground::Procedural { .. } => None,
        }
    }

    /// Whether a search query finds this entry ([`super::finding`]): by its
    /// name, its theme, its land, its place, its climate, its borough, its group, or
    /// the word "world". A borough is found with or without its umlaut -
    /// "neukolln" finds Neuk\u{f6}lln.
    pub fn matches(&'static self, query: &str) -> bool {
        super::finding::finds(super::Thing::World(self), query)
    }
}

// How many entry builds ran on this thread, for the work count in
// `ui::catalogue`'s tests. Thread-local for the reason `item_preview`'s
// restage count is (#1147, #1189).
#[cfg(test)]
thread_local! {
    static BUILDS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// Builds counted on this thread since the last call. Test-only.
#[cfg(test)]
pub(crate) fn take_build_count() -> usize {
    BUILDS.with(|n| n.replace(0))
}

use BiomeArchetype as B;
use LandKind as L;
use PlaceKind as P;
use ThemeArchetype as T;

/// Every world the Catalogue offers, in browse order: the procedural
/// worlds in theme order, then Berlin's boroughs in code order.
pub static WORLDS: [WorldEntry; 36] = [
    // ---- On ground of their own: one per theme ----
    WorldEntry::procedural(
        "worlds_ancient_classical",
        "Ancient Classical world",
        "A market town on a headland, its temple on the hill over the sea.",
        T::AncientClassical,
        (L::Headland, P::Crossroads, B::Coastal),
        1_017,
    ),
    WorldEntry::procedural(
        "worlds_medieval",
        "Medieval world",
        "A castle on its crag and a town of red roofs at its foot.",
        T::Medieval,
        (L::Hill, P::Castle, B::TemperateForest),
        1_140,
    ),
    WorldEntry::procedural(
        "worlds_nordic",
        "Nordic world",
        "Tall wooden houses along the quay of a still bay between cliffs.",
        T::Nordic,
        (L::Harbour, P::HarbourFront, B::Boreal),
        1_257,
    ),
    WorldEntry::procedural(
        "worlds_feudal_japan",
        "Feudal Japan world",
        "Tiled roofs on green terraces above a lake, lanes climbing between them.",
        T::FeudalJapan,
        (L::Terraces, P::Steps, B::Lush),
        1_354,
    ),
    WorldEntry::procedural(
        "worlds_mesoamerican",
        "Mesoamerican world",
        "What the jungle left of a stone city in the bend of a river.",
        T::Mesoamerican,
        (L::Valley, P::Ruins, B::Jungle),
        1_455,
    ),
    WorldEntry::procedural(
        "worlds_modern_city",
        "Modern City world",
        "Tall town houses in a bow round a harbour, steep hills behind.",
        T::ModernCity,
        (L::Harbour, P::HarbourFront, B::Coastal),
        1_539,
    ),
    WorldEntry::procedural(
        "worlds_suburban",
        "Suburban world",
        "Houses, gardens and big old trees along one street in the meadows.",
        T::Suburban,
        (L::Hill, P::MainStreet, B::Meadow),
        1_617,
    ),
    WorldEntry::procedural(
        "worlds_rural_farmland",
        "Rural Farmland world",
        "A lone farm among its orchards and fields, by the river of a wide valley.",
        T::RuralFarmland,
        (L::Valley, P::Farm, B::Meadow),
        1_717,
    ),
    WorldEntry::procedural(
        "worlds_industrial_park",
        "Industrial Park world",
        "Brick works round their yards, by a marshy bay.",
        T::IndustrialPark,
        (L::Harbour, P::Compound, B::Wetland),
        1_811,
    ),
    WorldEntry::procedural(
        "worlds_coastal_resort",
        "Coastal Resort world",
        "Hotels round the harbour of a sandy island, a lighthouse on the rock above.",
        T::CoastalResort,
        (L::Islands, P::HarbourFront, B::Coastal),
        1_938,
    ),
    WorldEntry::procedural(
        "worlds_roadside",
        "Roadside world",
        "Everything a road needs, down one long street between table mountains.",
        T::Roadside,
        (L::Tables, P::MainStreet, B::Savanna),
        2_054,
    ),
    WorldEntry::procedural(
        "worlds_civic_campus",
        "Civic Campus world",
        "Brick halls and a clock tower round their greens, at the foot of a hill.",
        T::CivicCampus,
        (L::Hill, P::Compound, B::TemperateForest),
        2_125,
    ),
    WorldEntry::procedural(
        "worlds_sports_rec",
        "Sports & Rec world",
        "Halls, stands and playing fields in a snowy mountain valley.",
        T::SportsRec,
        (L::Valley, P::Compound, B::Alpine),
        2_201,
    ),
    WorldEntry::procedural(
        "worlds_cyberpunk",
        "Cyberpunk world",
        "Lit towers and neon along one street, by a dark bay.",
        T::Cyberpunk,
        (L::Harbour, P::MainStreet, B::Wetland),
        2_319,
    ),
    WorldEntry::procedural(
        "worlds_steampunk",
        "Steampunk world",
        "Brass and brick round a market, deep between two walls of rock.",
        T::Steampunk,
        (L::Gorge, P::Crossroads, B::Alpine),
        2_406,
    ),
    WorldEntry::procedural(
        "worlds_solarpunk",
        "Solarpunk world",
        "Solar roofs and gardens round a square, on green terraces.",
        T::Solarpunk,
        (L::Terraces, P::Village, B::Lush),
        2_532,
    ),
    WorldEntry::procedural(
        "worlds_space_outpost",
        "Space Outpost world",
        "Huts and antennas round a beacon among red table mountains.",
        T::SpaceOutpost,
        (L::Tables, P::Camp, B::Badlands),
        2_658,
    ),
    WorldEntry::procedural(
        "worlds_fantasy",
        "Fantasy world",
        "A village of gables and towers on a green island, a castle on the hill.",
        T::Fantasy,
        (L::Islands, P::Village, B::Lush),
        2_752,
    ),
    WorldEntry::procedural(
        "worlds_gothic_horror",
        "Gothic Horror world",
        "A cathedral on the slopes of a lone mountain, its town in the marsh below.",
        T::GothicHorror,
        (L::Peak, P::Castle, B::Wetland),
        2_820,
    ),
    WorldEntry::procedural(
        "worlds_alien_organic",
        "Alien Organic world",
        "Grown houses round a square, inside the rim of a volcano.",
        T::AlienOrganic,
        (L::Crater, P::Village, B::Volcanic),
        2_955,
    ),
    WorldEntry::procedural(
        "worlds_alien_monolithic",
        "Alien Monolithic world",
        "Black stone in a yard of its own, one mountain of ice over it.",
        T::AlienMonolithic,
        (L::Peak, P::Compound, B::Glacial),
        3_034,
    ),
    WorldEntry::procedural(
        "worlds_post_apoc",
        "Post-Apocalyptic world",
        "Scrap and canvas round a fire, under cold and bare table mountains.",
        T::PostApoc,
        (L::Tables, P::Camp, B::Tundra),
        3_133,
    ),
    WorldEntry::procedural(
        "worlds_wild_west",
        "Wild West world",
        "Dusty streets of false fronts at the bottom of a desert gorge.",
        T::WildWest,
        (L::Gorge, P::MainStreet, B::Arid),
        3_230,
    ),
    WorldEntry::procedural(
        "worlds_pirate",
        "Pirate world",
        "Taverns and storehouses along a quay, under green cliffs.",
        T::Pirate,
        (L::Headland, P::HarbourFront, B::Jungle),
        3_355,
    ),
    // ---- Berlin: one per borough, dressed as a city ----
    WorldEntry::berlin(
        "worlds_berlin_mitte",
        "Berlin: Mitte",
        "A square kilometre of real Berlin in Mitte, its buildings dressed as a modern city.",
        Borough::Mitte,
        T::ModernCity,
        1_841_422,
    ),
    WorldEntry::berlin(
        "worlds_berlin_friedrichshain_kreuzberg",
        "Berlin: Friedrichshain-Kreuzberg",
        "A square kilometre of real Berlin in Friedrichshain-Kreuzberg, dressed as a modern city.",
        Borough::FriedrichshainKreuzberg,
        T::ModernCity,
        1_847_614,
    ),
    WorldEntry::berlin(
        "worlds_berlin_pankow",
        "Berlin: Pankow",
        "A square kilometre of real Berlin in Pankow, dressed as a modern city.",
        Borough::Pankow,
        T::ModernCity,
        1_842_002,
    ),
    WorldEntry::berlin(
        "worlds_berlin_charlottenburg_wilmersdorf",
        "Berlin: Charlottenburg-Wilmersdorf",
        "A square kilometre of real Berlin in Charlottenburg-Wilmersdorf, dressed as a civic campus.",
        Borough::CharlottenburgWilmersdorf,
        T::CivicCampus,
        1_843_379,
    ),
    WorldEntry::berlin(
        "worlds_berlin_spandau",
        "Berlin: Spandau",
        "A square kilometre of real Berlin in Spandau, dressed as a suburb.",
        Borough::Spandau,
        T::Suburban,
        1_841_853,
    ),
    WorldEntry::berlin(
        "worlds_berlin_steglitz_zehlendorf",
        "Berlin: Steglitz-Zehlendorf",
        "A square kilometre of real Berlin in Steglitz-Zehlendorf, dressed as a suburb.",
        Borough::SteglitzZehlendorf,
        T::Suburban,
        1_842_361,
    ),
    WorldEntry::berlin(
        "worlds_berlin_tempelhof_schoeneberg",
        "Berlin: Tempelhof-Sch\u{f6}neberg",
        "A square kilometre of real Berlin in Tempelhof-Sch\u{f6}neberg, dressed as a modern city.",
        Borough::TempelhofSchoeneberg,
        T::ModernCity,
        1_846_424,
    ),
    WorldEntry::berlin(
        "worlds_berlin_neukoelln",
        "Berlin: Neuk\u{f6}lln",
        "A square kilometre of real Berlin in Neuk\u{f6}lln, dressed as a modern city.",
        Borough::Neukoelln,
        T::ModernCity,
        1_841_276,
    ),
    WorldEntry::berlin(
        "worlds_berlin_treptow_koepenick",
        "Berlin: Treptow-K\u{f6}penick",
        "A square kilometre of real Berlin in Treptow-K\u{f6}penick, dressed as a suburb.",
        Borough::TreptowKoepenick,
        T::Suburban,
        1_841_002,
    ),
    WorldEntry::berlin(
        "worlds_berlin_marzahn_hellersdorf",
        "Berlin: Marzahn-Hellersdorf",
        "A square kilometre of real Berlin in Marzahn-Hellersdorf, dressed as a modern city.",
        Borough::MarzahnHellersdorf,
        T::ModernCity,
        1_843_117,
    ),
    WorldEntry::berlin(
        "worlds_berlin_lichtenberg",
        "Berlin: Lichtenberg",
        "A square kilometre of real Berlin in Lichtenberg, dressed as an industrial park.",
        Borough::Lichtenberg,
        T::IndustrialPark,
        1_841_327,
    ),
    WorldEntry::berlin(
        "worlds_berlin_reinickendorf",
        "Berlin: Reinickendorf",
        "A square kilometre of real Berlin in Reinickendorf, dressed as a suburb.",
        Borough::Reinickendorf,
        T::Suburban,
        1_841_532,
    ),
];

/// The world entry with this slug.
pub fn world_by_slug(slug: &str) -> Option<&'static WorldEntry> {
    WORLDS.iter().find(|entry| entry.slug == slug)
}

/// Whether a Berlin entry may be dressed in `theme`: what suits a city.
#[cfg(test)]
fn suits_a_city(theme: ThemeArchetype) -> bool {
    matches!(
        theme,
        T::ModernCity | T::Suburban | T::IndustrialPark | T::CivicCampus
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::seeded::SceneCharacter;
    use std::collections::HashSet;

    const DID: &str = "did:plc:catalogue-worlds";

    /// The drift test (#1841): an entry on its own ground is a world some
    /// seed could draw, with the land, the place, the style and the climate
    /// it is named for; a Berlin entry finds its seed inside its budget, the
    /// seed's square stands in its borough, and the world built from it is
    /// the seed's own. Seeds may draw differently in a later version; this is
    /// what says which entry moved.
    #[test]
    fn every_entry_draws_the_world_it_is_named_for() {
        // The module's promise that a click hunts ONE trial on the UI thread
        // (critic of #1841): a drifted entry would otherwise hunt up to the
        // budget per click and this test stay green.
        let moved: Vec<(&str, u64)> = WORLDS
            .iter()
            .filter_map(|entry| Some((entry, entry.berlin_seed()?)))
            .filter(|(entry, seed)| *seed != entry.start)
            .map(|(entry, seed)| (entry.slug, seed))
            .collect();
        assert!(
            moved.is_empty(),
            "their starts no longer draw them - set each to {moved:?}"
        );
        for entry in &WORLDS {
            let slug = entry.slug;
            let (seed, world) = entry.build(DID).expect("builds");
            let Ground::Berlin(borough) = entry.ground else {
                let recipe = entry.recipe().expect("a recipe");
                assert!(recipe.fits(), "{slug}: no seed draws {}", recipe.line());
                assert_eq!(Recipe::read(&recipe.line()), Ok(recipe), "{slug}");
                assert_eq!(world.geo_source, None, "{slug}: its own terrain");
                assert_eq!(entry.name, format!("{} world", entry.theme.label()));
                assert_eq!(entry.berlin_seed(), None, "{slug}");
                continue;
            };
            assert!(
                seed.wrapping_sub(entry.start) < HUNT_BUDGET,
                "{slug}: found {seed}, {} trials past its start",
                seed.wrapping_sub(entry.start)
            );
            assert_eq!(SceneCharacter::for_seed(seed).theme, entry.theme, "{slug}");
            assert!(suits_a_city(entry.theme), "{slug}");
            assert_eq!(
                serde_json::to_value(&world).expect("serializes"),
                serde_json::to_value(crate::worlds::build_room(seed, DID)).expect("serializes"),
                "{slug}: the seed's own seeded world, on the ground the seed draws (what a \
                 re-roll with the square unlocked builds; a locked square is the re-roll's \
                 own choice and no Catalogue entry's)"
            );
            let source = RegionSource::for_seed(seed);
            assert_eq!(source.kind, crate::seeded::SourceKind::Berlin, "{slug}");
            assert_eq!(source.borough(), Some(borough), "{slug}");
            let square = world
                .geo_source
                .as_ref()
                .and_then(crate::pds::GeoSource::berlin_square)
                .unwrap_or_else(|| panic!("{slug}: a Berlin square"));
            let (e, n) = square.centre();
            assert_eq!(
                geodata::berlin::Coverage::berlin().borough_at(e, n),
                Some(borough),
                "{slug}: the square stands in its borough"
            );
            assert_eq!(entry.name, format!("Berlin: {}", borough.name()));
        }
    }

    /// Every theme is one entry on its own ground, every borough one Berlin
    /// entry; the first show every land, every place and every climate; no
    /// two entries start from one seed - thirty-six different worlds, not
    /// one world thirty-six times.
    #[test]
    fn every_kind_is_covered_and_no_two_entries_are_one_world() {
        for theme in ThemeArchetype::ALL {
            let n = WORLDS
                .iter()
                .filter(|e| e.theme == theme && e.group() == PROCEDURAL_GROUP)
                .count();
            assert_eq!(n, 1, "{} has {n} procedural entries", theme.label());
        }
        for borough in Borough::ALL {
            let n = WORLDS
                .iter()
                .filter(|e| e.borough() == Some(borough))
                .count();
            assert_eq!(n, 1, "{} has {n} entries", borough.name());
        }
        let recipes: Vec<Recipe> = WORLDS.iter().filter_map(WorldEntry::recipe).collect();
        for land in LandKind::ALL {
            assert!(recipes.iter().any(|r| r.land == land), "{}", land.label());
        }
        for place in PlaceKind::ALL {
            assert!(
                recipes.iter().any(|r| r.place == place),
                "{}",
                place.label()
            );
        }
        for biome in BiomeArchetype::ALL {
            assert!(
                recipes.iter().any(|r| r.biome == biome),
                "{}",
                biome.label()
            );
        }
        assert_eq!(WORLDS.len(), ThemeArchetype::ALL.len() + Borough::ALL.len());
        let seeds: HashSet<u64> = WORLDS.iter().map(|entry| entry.start).collect();
        assert_eq!(seeds.len(), WORLDS.len(), "two entries share a seed");
        for entry in &WORLDS {
            assert!(
                !entry.description.trim().is_empty() && entry.description.ends_with('.'),
                "{}: a one-line description",
                entry.slug
            );
        }
    }

    /// Slugs are unique across the whole Catalogue and stable: one is a
    /// selection that outlives a build, so a rename must not move it.
    #[test]
    fn every_slug_is_unique_and_stable() {
        let slugs: Vec<&str> = WORLDS.iter().map(|e| e.slug).collect();
        let unique: HashSet<&str> = slugs.iter().copied().collect();
        assert_eq!(unique.len(), slugs.len(), "a duplicate slug");
        for slug in &slugs {
            assert!(slug.starts_with("worlds_"), "{slug}");
            assert!(
                crate::catalogue::by_slug(slug).is_none(),
                "{slug} collides with an item"
            );
            assert!(
                crate::listing::avatars::avatar_by_slug(slug).is_none(),
                "{slug} collides with an avatar"
            );
            assert_eq!(world_by_slug(slug).map(|e| e.slug), Some(*slug));
        }
        assert!(
            crate::catalogue::entries()
                .iter()
                .all(|e| !e.slug().starts_with("worlds_")),
            "an item took the worlds' prefix"
        );
        assert!(
            crate::listing::avatars::AVATARS
                .iter()
                .all(|e| !e.slug.starts_with("worlds_")),
            "an avatar took the worlds' prefix"
        );
        assert_eq!(
            slugs,
            [
                "worlds_ancient_classical",
                "worlds_medieval",
                "worlds_nordic",
                "worlds_feudal_japan",
                "worlds_mesoamerican",
                "worlds_modern_city",
                "worlds_suburban",
                "worlds_rural_farmland",
                "worlds_industrial_park",
                "worlds_coastal_resort",
                "worlds_roadside",
                "worlds_civic_campus",
                "worlds_sports_rec",
                "worlds_cyberpunk",
                "worlds_steampunk",
                "worlds_solarpunk",
                "worlds_space_outpost",
                "worlds_fantasy",
                "worlds_gothic_horror",
                "worlds_alien_organic",
                "worlds_alien_monolithic",
                "worlds_post_apoc",
                "worlds_wild_west",
                "worlds_pirate",
                "worlds_berlin_mitte",
                "worlds_berlin_friedrichshain_kreuzberg",
                "worlds_berlin_pankow",
                "worlds_berlin_charlottenburg_wilmersdorf",
                "worlds_berlin_spandau",
                "worlds_berlin_steglitz_zehlendorf",
                "worlds_berlin_tempelhof_schoeneberg",
                "worlds_berlin_neukoelln",
                "worlds_berlin_treptow_koepenick",
                "worlds_berlin_marzahn_hellersdorf",
                "worlds_berlin_lichtenberg",
                "worlds_berlin_reinickendorf",
            ],
            "a slug moved"
        );
    }

    /// The drift test's own control: its checks fail for a recipe no seed
    /// draws and for a borough's seed in another borough.
    #[test]
    fn a_world_no_seed_draws_is_refused() {
        let medieval = world_by_slug("worlds_medieval").unwrap();
        let mut inland = medieval.recipe().unwrap();
        assert!(inland.fits());
        inland.place = PlaceKind::HarbourFront;
        assert!(!inland.fits(), "a harbour front on a hill");
        let mitte = world_by_slug("worlds_berlin_mitte").unwrap();
        let neukoelln = world_by_slug("worlds_berlin_neukoelln").unwrap();
        let drawn = RegionSource::for_seed(neukoelln.berlin_seed().unwrap());
        assert_ne!(drawn.borough(), mitte.borough());
        assert!(!suits_a_city(ThemeArchetype::Fantasy));
    }

    /// Search finds a world by its name, theme, land, place, climate, borough -
    /// with or without the umlaut - and its section's words.
    #[test]
    fn search_finds_a_world_by_what_it_is() {
        let neukoelln = world_by_slug("worlds_berlin_neukoelln").unwrap();
        for query in [
            "neuk\u{f6}lln",
            "neukolln",
            "neukoelln",
            "berlin",
            "modern",
            "world",
        ] {
            assert!(neukoelln.matches(query), "{query}");
        }
        let cyberpunk = world_by_slug("worlds_cyberpunk").unwrap();
        for query in [
            "cyberpunk",
            "harbour",
            "main street",
            "wetland",
            "procedural",
            "worlds",
            "",
        ] {
            assert!(cyberpunk.matches(query), "{query}");
        }
        assert!(!cyberpunk.matches("berlin"));
        assert!(!neukoelln.matches("harbour bay"), "Berlin has no land kind");
        assert!(!cyberpunk.matches("avatar"));
    }

    /// The build count counts a build, and only a build: asking for the
    /// recipe, the seed or a search builds nothing.
    #[test]
    fn only_a_build_counts() {
        let entry = world_by_slug("worlds_pirate").unwrap();
        take_build_count();
        let _ = (entry.recipe(), entry.berlin_seed(), entry.matches("pirate"));
        assert_eq!(take_build_count(), 0);
        let _ = entry.build(DID);
        assert_eq!(take_build_count(), 1);
    }
}
