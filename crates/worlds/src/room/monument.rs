//! Seeded owner-monument spot (#975) - where a room's identity monument
//! stands relative to its social gateway.
//!
//! Every seeded room gets exactly one, for the same reason it gets exactly one
//! gateway: it is the room's identity, not settlement dressing. The monument
//! carries the owner's profile picture on a square panel, so it wants to be
//! *seen on arrival* rather than discovered later - which fixes its placement
//! to the one spot the engine already knows a visitor will be standing in and
//! looking from.
//!
//! It stands **across the view from the gate and turned toward the
//! landing**, where the arrival's layout has it ([`super::layout`]): what one
//! came to see lies between the two, and the monument presents its face to
//! the person who just materialised there. Which of them is on the right is
//! the seed's word ([`gate_side`]), so a street of rooms does not read as a
//! template - but it is *stable* for a given room, because a monument that
//! moved between sessions would be a bug, not variety.
//!
//! Facing convention matches [`GatewaySpot`](super::gateway::GatewaySpot): a
//! pose facing world-direction `(dx, dz)` has `yaw = atan2(-dx, -dz)`.

use super::gateway::turned_to;

/// The monument a world of `theme` stands (#975): one of its
/// [pool](monument_pool) drawn by `seed` (#1783), or its own with none -
/// selected exactly like its gate
/// ([`gateway_entry`](super::gateway::gateway_entry)), from a stream of
/// its own.
pub fn monument_entry(
    theme: crate::seeded::ThemeArchetype,
    seed: Option<u64>,
) -> Option<&'static dyn crate::catalogue::CatalogueEntry> {
    super::gateway::draw_from_pool(&monument_pool(theme), seed, MONUMENT_POOL_SALT)
}

const MONUMENT_POOL_SALT: u64 = 0x1783_3070_1783_3070;

/// The monuments a world of `theme` may stand (#1783): the theme's own
/// first, else the cross-theme `civic_monument`, then those of kindred
/// themes that read right in it ([`kindred_monuments`]).
pub fn monument_pool(
    theme: crate::seeded::ThemeArchetype,
) -> Vec<&'static dyn crate::catalogue::CatalogueEntry> {
    let own = crate::catalogue::entries_for(theme, crate::catalogue::StructureRole::Monument)
        .next()
        .or_else(|| crate::catalogue::by_slug("civic_monument"));
    own.into_iter()
        .chain(
            kindred_monuments(theme)
                .iter()
                .filter_map(|slug| crate::catalogue::by_slug(slug)),
        )
        .collect()
}

/// The monuments of kindred themes a world of `theme` may stand besides its
/// own (#1783), by slug, chosen from a sheet of every monument for reading
/// right there: the civic stele in a classical, a campus or a city world,
/// the city's own among the campus and the neon blocks, timber frames among
/// the farm, the frontier and the roadside, the industrial frame among
/// ruins and engines and the engines' among the works, a garden planter in
/// a suburb, the gallows banner in a gothic or a fantasy world and the
/// gothic one in a medieval, the campus's among the sports grounds. Every
/// theme has at least one, and the themes that had none take a cross-theme
/// family monument (#1796, `catalogue::items::family_monuments`): the
/// market cross in a medieval world, the figurehead by the sea (Nordic,
/// Pirate, Coastal Resort), the stone lantern in Feudal Japan, the serpent
/// altar in Mesoamerica, the holo-pillar among machines and stars (Space
/// Outpost, Cyberpunk, Alien Monolithic), the works plaque in the
/// industrial park and the steampunk works, the trophy at the sports
/// ground, and the living frame where things grow (Solarpunk, Alien
/// Organic).
pub(super) fn kindred_monuments(theme: crate::seeded::ThemeArchetype) -> &'static [&'static str] {
    use crate::seeded::ThemeArchetype::*;
    match theme {
        AncientClassical | ModernCity => &["civic_monument"],
        CivicCampus => &["civic_monument", "modern_city_monument"],
        WildWest => &["rural_farmland_monument"],
        RuralFarmland | Roadside => &["wild_west_monument"],
        PostApoc => &["industrial_park_monument"],
        Suburban => &["solarpunk_monument"],
        GothicHorror | Fantasy => &["medieval_monument"],
        Medieval => &["market_cross_monument", "gothic_horror_monument"],
        Nordic | Pirate | CoastalResort => &["figurehead_monument"],
        FeudalJapan => &["stone_lantern_monument"],
        Mesoamerican => &["serpent_altar_monument"],
        SpaceOutpost | AlienMonolithic => &["holo_pillar_monument"],
        Cyberpunk => &["holo_pillar_monument", "modern_city_monument"],
        IndustrialPark => &["works_plaque_monument", "steampunk_monument"],
        Steampunk => &["works_plaque_monument", "industrial_park_monument"],
        SportsRec => &["trophy_monument", "civic_campus_monument"],
        Solarpunk | AlienOrganic => &["living_frame_monument"],
    }
}

/// Derived monument placement for one room.
#[derive(Clone, Copy, Debug)]
pub struct MonumentSpot {
    /// World XZ of the monument's origin.
    pub offset: [f32; 2],
    /// Structure yaw (radians around Y), facing the gateway's landing.
    pub yaw_rad: f32,
}

impl MonumentSpot {
    /// The monument at a seeded world's viewpoint (#1777): where its layout
    /// stands it (#2092, [`super::layout`]), turned to face the landing.
    pub fn at_viewpoint(viewpoint: &super::Viewpoint) -> Self {
        Self::facing_landing(viewpoint, viewpoint.stands.monument.0)
    }

    /// The world's banner at a seeded world's viewpoint (#1783), likewise.
    pub fn banner_at_viewpoint(viewpoint: &super::Viewpoint) -> Self {
        Self::facing_landing(viewpoint, viewpoint.stands.banner.0)
    }

    fn facing_landing(viewpoint: &super::Viewpoint, offset: [f32; 2]) -> Self {
        Self::before_landing(viewpoint.landing, offset)
    }

    /// At `offset`, turned to a landing at `landing`.
    pub fn before_landing(landing: [f32; 2], offset: [f32; 2]) -> Self {
        Self {
            offset,
            yaw_rad: turned_to(landing, offset),
        }
    }
}

/// Which side of the view from its landing the world of `room_seed` stands
/// its gate on, where either will do (#1777, #2092): the right where `true`.
/// A bit from the high half of the seed, which is the [`fnv1a_64`] of an
/// owner's DID: the low bits of FNV-1a barely move between DIDs sharing a
/// `did:plc:` prefix.
///
/// [`fnv1a_64`]: crate::seeded::hash::fnv1a_64
pub fn gate_side(room_seed: u64) -> bool {
    (room_seed >> 33) & 1 == 0
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The side is stable for a DID and varies between DIDs. Stability is the
    /// important half: a monument that changed sides between sessions would
    /// read as a bug.
    #[test]
    fn the_side_is_stable_per_did_and_varies_across_dids() {
        let side = |did: &str| gate_side(crate::seeded::hash::fnv1a_64(did));
        assert_eq!(side("did:plc:abcdef"), side("did:plc:abcdef"));
        let dids = [
            "did:plc:aaa",
            "did:plc:fff",
            "did:web:a.example",
            "did:web:b.example",
        ];
        let right = dids.iter().filter(|did| side(did)).count();
        assert!(
            (1..dids.len()).contains(&right),
            "{right} of {}",
            dids.len()
        );
    }
}
