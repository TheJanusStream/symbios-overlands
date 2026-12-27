//! The scene a world on its own ground drew from 2026-10-24 (#1772) until
//! worlds were composed (#2116): land and climate evenly, then a theme that
//! suits them three times in four.
//!
//! No world is made by it any more. What a saved world grows again from its
//! seed alone still reads it: a street network of layout revision 3 with the
//! buildings on its lots ([`crate::pds::generator::RoadConfig::layout_revision`]),
//! and the air, the sounds and the names offered to a world of those days. So
//! nothing here may change, nor the tables it draws with
//! ([`super::scene::theme_biomes`], [`super::scene::pick_weighted`]).

use rand_chacha::ChaCha8Rng;
use rand_chacha::rand_core::{RngCore, SeedableRng};

use super::hash::fnv1a_64;
use super::scene::{
    BiomeArchetype, LandformArchetype, SceneCharacter, ThemeArchetype, pick, pick_weighted,
    signed_unit_f32, theme_biomes, unit_f32,
};

/// The share of worlds on their own terrain whose theme does not suit their
/// land (#1772, owner 2026-10-24): about one in four stays surreal - a
/// sports park on a volcano - the rest suit it.
const SURREAL_SHARE: f32 = 0.25;

/// How well `theme` suits a world of `landform` and `biome`, as a weight:
/// 0 where its settlement does not belong in the biome; otherwise 4, more
/// on the landform its kind of place seeks - a harbour or a resort an
/// archipelago's water, a farm, a suburb, a campus or a playing field
/// gentle ground, a mountain town or a castle's crag rough ground, a
/// frontier or an outpost the mesas.
fn theme_affinity(
    theme: ThemeArchetype,
    landform: LandformArchetype,
    biome: BiomeArchetype,
) -> u32 {
    use LandformArchetype as L;
    use ThemeArchetype as T;
    if !theme_biomes(theme).contains(&biome) {
        return 0;
    }
    let seeks = match theme {
        T::CoastalResort | T::Pirate => (landform == L::Archipelago).then_some(4),
        T::RuralFarmland | T::Suburban | T::CivicCampus | T::SportsRec => {
            matches!(landform, L::Rolling | L::Valleys).then_some(2)
        }
        T::Nordic | T::Medieval | T::Steampunk | T::GothicHorror | T::FeudalJapan => {
            (landform == L::Craggy).then_some(2)
        }
        T::WildWest | T::Roadside | T::SpaceOutpost | T::AlienMonolithic | T::PostApoc => {
            (landform == L::Mesa).then_some(2)
        }
        _ => None,
    };
    4 + seeks.unwrap_or(0)
}

/// The theme of a world on its own terrain of `landform` and `biome`
/// (#1772): most often one that suits its land, drawn by
/// [`theme_affinity`]; [`SURREAL_SHARE`] of the time one that does not,
/// drawn evenly among those. A land every theme suits, or none, draws among
/// them all.
fn theme_for_land(
    landform: LandformArchetype,
    biome: BiomeArchetype,
    rng: &mut impl RngCore,
) -> ThemeArchetype {
    let surreal = unit_f32(rng) < SURREAL_SHARE;
    let suits = |theme: ThemeArchetype| theme_affinity(theme, landform, biome);
    let drawn = if surreal {
        pick_weighted(&ThemeArchetype::ALL, |t| u32::from(suits(t) == 0), rng)
    } else {
        pick_weighted(&ThemeArchetype::ALL, suits, rng)
    };
    drawn.unwrap_or_else(|| pick(&ThemeArchetype::ALL, rng))
}

impl SceneCharacter {
    /// The scene `seed` drew while a theme was suited to an evenly drawn land
    /// (see the module's docs): a Berlin square's is [`Self::even`]'s.
    pub fn suited(seed: u64) -> Self {
        if crate::seeded::RegionSource::for_seed(seed).kind == crate::seeded::SourceKind::Berlin {
            Self::even(seed)
        } else {
            Self::suited_ground(seed)
        }
    }

    /// [`Self::suited`] of `seed`'s world on its own ground, whether or not the
    /// seed draws a square of Berlin.
    pub fn suited_ground(seed: u64) -> Self {
        let mut rng = ChaCha8Rng::seed_from_u64(seed);
        let base_hue_deg = unit_f32(&mut rng) * 360.0;
        let temperature = signed_unit_f32(&mut rng);
        let time_of_day_bias = signed_unit_f32(&mut rng);
        let landform = pick(&LandformArchetype::ALL, &mut rng);
        let biome = pick(&BiomeArchetype::ALL, &mut rng);
        let theme = theme_for_land(landform, biome, &mut rng);
        let prosperity = unit_f32(&mut rng);
        let escalation = unit_f32(&mut rng);
        Self {
            base_hue_deg,
            temperature,
            time_of_day_bias,
            landform,
            biome,
            theme,
            prosperity,
            escalation,
        }
    }

    /// [`Self::suited`] for a room-owner DID.
    pub fn suited_for_did(did: &str) -> Self {
        Self::suited(fnv1a_64(did))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What the program of 2026-12-27 before the composed worlds said of the
    /// first two dozen seeds. A saved city's streets and houses are grown from
    /// this on every load.
    #[test]
    fn a_saved_city_keeps_its_scene() {
        use BiomeArchetype as B;
        use LandformArchetype as L;
        use ThemeArchetype as T;
        for (seed, landform, biome, theme, prosperity, escalation) in [
            (
                0,
                L::Mesa,
                B::TemperateForest,
                T::IndustrialPark,
                0.06,
                0.20,
            ),
            (1, L::Rolling, B::Alpine, T::SportsRec, 0.22, 0.83),
            (2, L::Mesa, B::Lush, T::Mesoamerican, 0.86, 0.18),
            (5, L::Archipelago, B::Jungle, T::CoastalResort, 0.87, 0.83),
            (6, L::Mesa, B::Alpine, T::FeudalJapan, 0.77, 0.29),
            (7, L::Rolling, B::Volcanic, T::AncientClassical, 0.73, 0.07),
            (8, L::Archipelago, B::Meadow, T::ModernCity, 0.56, 0.03),
            (9, L::Archipelago, B::Glacial, T::SpaceOutpost, 0.17, 0.86),
            (10, L::Rolling, B::Volcanic, T::SpaceOutpost, 0.86, 0.42),
            (11, L::Rolling, B::TemperateForest, T::Fantasy, 0.55, 0.51),
            (13, L::Rolling, B::Volcanic, T::AlienMonolithic, 0.26, 0.18),
            (14, L::Craggy, B::Alpine, T::PostApoc, 0.95, 0.73),
            (15, L::Rolling, B::Wetland, T::IndustrialPark, 0.00, 0.08),
            (16, L::Archipelago, B::Savanna, T::GothicHorror, 0.15, 0.92),
            (18, L::Craggy, B::Arid, T::CivicCampus, 0.16, 0.15),
            (20, L::Mesa, B::Arid, T::SpaceOutpost, 0.87, 0.35),
            (23, L::Craggy, B::Wetland, T::Medieval, 0.86, 0.65),
        ] {
            let scene = SceneCharacter::suited(seed);
            assert_eq!(
                (scene.landform, scene.biome, scene.theme),
                (landform, biome, theme),
                "seed {seed}"
            );
            assert!((scene.prosperity - prosperity).abs() < 0.006, "seed {seed}");
            assert!((scene.escalation - escalation).abs() < 0.006, "seed {seed}");
        }
        let [berlin, even] = [SceneCharacter::suited(3), SceneCharacter::even(3)];
        assert_eq!(format!("{berlin:?}"), format!("{even:?}"));
    }
}
