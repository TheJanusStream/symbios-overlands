//! Style-mood taxonomy over [`ThemeArchetype`] - the named theme groups the
//! avatar pipeline keys flavour off.
//!
//! Each of the 24 archetypes belongs to at least one broad group, so no
//! population is a "desert" with nothing tagged for it (#792). A theme may sit
//! in several (a grimy neon craft is both `NEON` and `GRUBBY`); a consumer
//! draws the group whose *read* it wants. The narrow audiences at the bottom
//! are finer than the broad groups, for flavour whose read only fits a couple
//! of themes (#793).
//!
//! It lives here beside [`ThemeArchetype`] rather than inside a consumer:
//! the craft-type affinities ([`super::craft`]) weight which real-world craft
//! a theme's avatar is likely to be (#1362). It had a second consumer until
//! #1657 - the airship's styled part catalogue, which tagged each part with
//! the groups it belonged on - and the vehicle kits and liveries still reach
//! for a named group where one fits.

use crate::seeded_defaults::scene::ThemeArchetype::{
    self, AlienMonolithic, AlienOrganic, AncientClassical, CivicCampus, CoastalResort, Cyberpunk,
    Fantasy, FeudalJapan, GothicHorror, IndustrialPark, Medieval, Mesoamerican, ModernCity, Nordic,
    Pirate, PostApoc, Roadside, RuralFarmland, Solarpunk, SpaceOutpost, SportsRec, Steampunk,
    Suburban, WildWest,
};

// The broad groups. NEON/STEAM/MARTIAL/REGAL/
// GRUBBY/HISTORIC are the originals, widened to fold the desert themes that fit
// them: FeudalJapan / Mesoamerican / GothicHorror → HISTORIC (old-world / ritual);
// AlienOrganic → NEON (bioluminescent); Roadside / RuralFarmland / Suburban →
// GRUBBY (worn, workaday, off-road ground craft). COASTAL is a new home for the
// seaside / sporting moods that fit none of the originals.
pub const NEON: &[ThemeArchetype] = &[
    Cyberpunk,
    SpaceOutpost,
    AlienMonolithic,
    Solarpunk,
    AlienOrganic,
];
pub const STEAM: &[ThemeArchetype] = &[Steampunk, IndustrialPark, ModernCity];
pub const MARTIAL: &[ThemeArchetype] = &[Medieval, Nordic, WildWest, PostApoc, Pirate];
pub const REGAL: &[ThemeArchetype] = &[Fantasy, AncientClassical, CivicCampus];
// GRUBBY = grimy / worn / workaday ground craft: industrial soot, frontier
// scrap, and the ordinary agrarian / roadside / suburban beaters (buggies,
// knobby tyres, cargo decks). Widened past the original five so the farm /
// roadside / suburban desert themes get bespoke parts without losing the
// steampunk / industrial ones (a straight fold, no re-tag regression).
pub const GRUBBY: &[ThemeArchetype] = &[
    Steampunk,
    IndustrialPark,
    WildWest,
    PostApoc,
    Cyberpunk,
    Roadside,
    RuralFarmland,
    Suburban,
];
pub const HISTORIC: &[ThemeArchetype] = &[
    Medieval,
    Nordic,
    WildWest,
    PostApoc,
    Fantasy,
    AncientClassical,
    FeudalJapan,
    Mesoamerican,
    GothicHorror,
    Pirate,
];
/// Seaside / leisure / sporting moods - resort cruisers, sport skiffs. Homes
/// CoastalResort / SportsRec, which fit none of the ground-craft groups.
pub const COASTAL: &[ThemeArchetype] = &[CoastalResort, SportsRec, Solarpunk];

// Narrow audiences (#793 mood-group depth) - finer than the broad groups
// above, for flavour whose read only fits a couple of themes.
/// Longship / dragon-prow craft - a Spine serpent figurehead's home.
pub const NORSE_FEY: &[ThemeArchetype] = &[Nordic, Fantasy];
/// Working / labouring craft - rope coils, cleats, capstans read on these.
pub const WORKING: &[ThemeArchetype] = &[
    Nordic,
    Medieval,
    WildWest,
    PostApoc,
    Steampunk,
    IndustrialPark,
    // The narrowest audience that is also the most obviously right: rope
    // coils, cleats and a capstan are not merely *allowed* on a buccaneer's
    // craft, they are what its deck is for.
    Pirate,
];
/// Funereal / temple / old-world craft - a hanging stern lantern's home.
pub const SEPULCHRAL: &[ThemeArchetype] = &[GothicHorror, FeudalJapan, Medieval];
/// Buccaneer craft - the black colours, a carved billet-head, a pierced gun
/// deck. A group of one, and deliberately: these are period dress rather than
/// a mood, and a jolly roger on a Nordic longship is a costume error. Pirate
/// also sits in MARTIAL / HISTORIC / WORKING, where the parts genuinely are
/// shared, so this narrows rather than replaces.
pub const BUCCANEER: &[ThemeArchetype] = &[Pirate];

/// Agrarian / roadside / ordinary-ground craft - the wooden buckboard read
/// (the #793 issue's "RUSTIC", folded into GRUBBY in #792 but kept as a narrow
/// audience here so the buckboard doesn't land on a cyberpunk skiff).
pub const AGRARIAN: &[ThemeArchetype] = &[RuralFarmland, Roadside, Suburban, WildWest];

/// Whether `style` belongs to the mood `group`.
///
/// The one way to read a group: the lists are small and unsorted, and a
/// linear scan over at most ten archetypes keeps them readable as prose in
/// the source rather than sorted for a binary search nobody would profit
/// from.
pub fn holds(group: &[ThemeArchetype], style: ThemeArchetype) -> bool {
    group.contains(&style)
}

/// The one mood a craft is DRESSED in: her painted figure, her lamp, the cut
/// of her ornament.
///
/// The groups above overlap on purpose - a consumer asks each for the read it
/// wants - but a craft wears one dress, so here every theme has one answer,
/// and it is always one of the groups the theme sits in.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Mood {
    Neon,
    Steam,
    Martial,
    Regal,
    Grubby,
    Historic,
    Coastal,
    NorseFey,
    Working,
    Sepulchral,
    Buccaneer,
    Agrarian,
}

impl Mood {
    pub const ALL: [Self; 12] = [
        Self::Neon,
        Self::Steam,
        Self::Martial,
        Self::Regal,
        Self::Grubby,
        Self::Historic,
        Self::Coastal,
        Self::NorseFey,
        Self::Working,
        Self::Sepulchral,
        Self::Buccaneer,
        Self::Agrarian,
    ];

    /// The mood a craft of `style` is dressed in: the narrowest group that
    /// theme is at home in, for the narrow ones say most about it.
    pub fn of(style: ThemeArchetype) -> Self {
        match style {
            Pirate => Self::Buccaneer,
            Nordic | Fantasy => Self::NorseFey,
            GothicHorror | FeudalJapan => Self::Sepulchral,
            RuralFarmland | Suburban | WildWest => Self::Agrarian,
            IndustrialPark => Self::Working,
            Medieval => Self::Martial,
            AncientClassical | CivicCampus => Self::Regal,
            Mesoamerican => Self::Historic,
            CoastalResort | SportsRec | Solarpunk => Self::Coastal,
            PostApoc | Roadside => Self::Grubby,
            Steampunk | ModernCity => Self::Steam,
            Cyberpunk | SpaceOutpost | AlienMonolithic | AlienOrganic => Self::Neon,
        }
    }

    /// The group of themes this mood is the dress of some of.
    pub fn group(self) -> &'static [ThemeArchetype] {
        match self {
            Self::Neon => NEON,
            Self::Steam => STEAM,
            Self::Martial => MARTIAL,
            Self::Regal => REGAL,
            Self::Grubby => GRUBBY,
            Self::Historic => HISTORIC,
            Self::Coastal => COASTAL,
            Self::NorseFey => NORSE_FEY,
            Self::Working => WORKING,
            Self::Sepulchral => SEPULCHRAL,
            Self::Buccaneer => BUCCANEER,
            Self::Agrarian => AGRARIAN,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A theme is dressed in a group it sits in, and no dress is one that
    /// nobody wears.
    #[test]
    fn every_theme_wears_a_mood_of_its_own_and_every_mood_is_worn() {
        for style in ThemeArchetype::ALL {
            let mood = Mood::of(style);
            assert!(
                holds(mood.group(), style),
                "{style:?} is dressed as {mood:?}, a group it does not sit in"
            );
        }
        for mood in Mood::ALL {
            assert!(
                ThemeArchetype::ALL.iter().any(|&s| Mood::of(s) == mood),
                "{mood:?} is the dress of no theme"
            );
        }
    }

    /// The promise the module docstring makes: no archetype is a desert.
    /// Every theme has to sit in at least one BROAD group, or the flavour
    /// keyed off these groups would skip that theme's whole population.
    #[test]
    fn every_theme_sits_in_a_broad_group() {
        const BROAD: [&[ThemeArchetype]; 7] =
            [NEON, STEAM, MARTIAL, REGAL, GRUBBY, HISTORIC, COASTAL];
        for style in ThemeArchetype::ALL {
            assert!(
                BROAD.iter().any(|g| holds(g, style)),
                "{style:?} belongs to no broad mood group"
            );
        }
    }

    /// A narrow audience is meant to be narrower than the broad groups it
    /// refines - if one grew past them it should have been a broad group.
    #[test]
    fn the_narrow_audiences_stay_narrow() {
        for group in [NORSE_FEY, WORKING, SEPULCHRAL, BUCCANEER, AGRARIAN] {
            assert!(
                !group.is_empty() && group.len() <= HISTORIC.len(),
                "a narrow audience of {} is no longer narrow",
                group.len()
            );
        }
    }
}
