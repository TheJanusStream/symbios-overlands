//! Seeded gateway spot (#747, #1777, #2123) - where a room's social
//! gateway stands and where its forecourt landing pose lies.
//!
//! Every seeded room gets exactly one gateway: it is the room's
//! connective tissue, not settlement dressing. It stands beside what a
//! visitor sees from the landing, turned to them, and never in the midst
//! of it: in the view is the place they came for.
//!
//! Facing convention: yaw follows the spawn path's
//! `Quat::from_rotation_y(deg)`, whose forward vector is
//! `(-sin, 0, -cos)` - so a pose facing world-direction `(dx, dz)` has
//! `yaw = atan2(-dx, -dz)`. The World Editor's `PlayerPose::from_transform`
//! (Environment tab) is the empirically-verified inverse.

/// The gate a world of `theme` stands (#747): one of its
/// [pool](gateway_pool) drawn by `seed` (#1783) - its own two times in
/// three, a kindred theme's the rest - or, with no seed, its own: a Berlin
/// square's. The one the build places, and
/// the one the settlement keeps its forecourt clear for (#1774).
pub fn gateway_entry(
    theme: crate::seeded::ThemeArchetype,
    seed: Option<u64>,
) -> Option<&'static dyn crate::catalogue::CatalogueEntry> {
    draw_from_pool(&gateway_pool(theme), seed, GATE_POOL_SALT)
}

const GATE_POOL_SALT: u64 = 0x1783_6A7E_1783_6A7E;

/// The gates a world of `theme` may stand (#1783): the theme's own first,
/// else the cross-theme `civic_gateway`, then those of kindred themes that
/// read right in it ([`kindred_gates`]).
pub fn gateway_pool(
    theme: crate::seeded::ThemeArchetype,
) -> Vec<&'static dyn crate::catalogue::CatalogueEntry> {
    let own = crate::catalogue::entries_for(theme, crate::catalogue::StructureRole::Gateway)
        .next()
        .or_else(|| crate::catalogue::by_slug("civic_gateway"));
    own.into_iter()
        .chain(
            kindred_gates(theme)
                .iter()
                .filter_map(|slug| crate::catalogue::by_slug(slug)),
        )
        .collect()
}

/// The gates of kindred themes a world of `theme` may stand besides its own
/// (#1783), by slug, chosen from a sheet of every gate for reading right
/// there: a castle gatehouse in a gothic or a fantasy world and a lych gate
/// in a medieval one, a ranch gate on a farm or by a roadside, the civic
/// portico in a classical, a campus or a city world, the campus gate at a
/// sports ground, a steel gantry in a ruined, a neon or a steam-age one.
/// Every theme has kin since #1796, whose family gates - themeless, as the
/// civic portico is (`catalogue::items::family_gates`) - each serve a few
/// themes: a stone quay arch on a pirate or a resort coast, a timber
/// palisade in a Norse or a medieval world, a roofed yakuimon in feudal
/// Japan, a corbel arch in Mesoamerica, a ring of light at an outpost, a
/// monolith field or a neon city, a rose-dressed garden arch in a suburb or
/// a solarpunk town, an arch of bones in an alien hive or a gothic one, and
/// a works yard's gate in an industrial or a steam-age one.
fn kindred_gates(theme: crate::seeded::ThemeArchetype) -> &'static [&'static str] {
    use crate::seeded::ThemeArchetype::*;
    match theme {
        Medieval => &["gothic_horror_gateway", "palisade_gateway"],
        GothicHorror => &["medieval_gateway", "bone_arch_gateway"],
        Fantasy => &["medieval_gateway"],
        WildWest => &["rural_farmland_gateway"],
        RuralFarmland | Roadside => &["wild_west_gateway"],
        AncientClassical | CivicCampus | ModernCity => &["civic_gateway"],
        PostApoc => &["industrial_park_gateway"],
        Cyberpunk => &["industrial_park_gateway", "light_ring_gateway"],
        Nordic => &["palisade_gateway"],
        FeudalJapan => &["yakuimon_gateway"],
        Mesoamerican => &["corbel_arch_gateway"],
        Suburban | Solarpunk => &["garden_arch_gateway"],
        IndustrialPark => &["works_gateway"],
        Steampunk => &["industrial_park_gateway", "works_gateway"],
        CoastalResort | Pirate => &["harbour_gateway"],
        SportsRec => &["civic_campus_gateway"],
        SpaceOutpost | AlienMonolithic => &["light_ring_gateway"],
        AlienOrganic => &["bone_arch_gateway"],
    }
}

/// One of `pool` drawn by `seed` under `salt`: its first two times in three,
/// each other one of the rest; its first, with no seed.
pub(super) fn draw_from_pool(
    pool: &[&'static dyn crate::catalogue::CatalogueEntry],
    seed: Option<u64>,
    salt: u64,
) -> Option<&'static dyn crate::catalogue::CatalogueEntry> {
    use rand_chacha::rand_core::SeedableRng;
    let first = *pool.first()?;
    let Some(seed) = seed else {
        return Some(first);
    };
    let mut rng = rand_chacha::ChaCha8Rng::seed_from_u64(seed ^ salt);
    let kin = (pool.len() - 1) as u32;
    let indices: Vec<usize> = (0..pool.len()).collect();
    crate::seeded::scene::pick_weighted(
        &indices,
        |i| if i == 0 { 2 * kin.max(1) } else { 1 },
        &mut rng,
    )
    .map(|i| pool[i])
}

/// The yaw (rad) of what stands at `offset` and faces the landing at
/// `landing`: to face a direction `d` it is `atan2(-d.x, -d.z)`.
pub(super) fn turned_to(landing: [f32; 2], offset: [f32; 2]) -> f32 {
    libm::atan2f(offset[0] - landing[0], offset[1] - landing[1])
}

/// Derived gateway placement for one room.
#[derive(Clone, Copy, Debug)]
pub struct GatewaySpot {
    /// World XZ of the gate structure's origin.
    pub offset: [f32; 2],
    /// Structure yaw (radians around Y), facing the landing - the same
    /// convention as the settlement landmark.
    pub yaw_rad: f32,
    /// World XZ of the default landing on the gate's forecourt.
    pub landing: [f32; 2],
    /// Landing facing in degrees (spawn `from_rotation_y` convention):
    /// what the visitor looks at, the gate beside it.
    pub landing_yaw_deg: f32,
}

impl GatewaySpot {
    /// The gate at a seeded world's viewpoint (#1777): where its layout
    /// stands it (#2092, [`super::layout`]), outside the view down to the
    /// landmark, turned to face the landing. The landing looks along the
    /// viewpoint's own facing.
    pub fn at_viewpoint(viewpoint: &super::Viewpoint) -> Self {
        let landing = viewpoint.landing;
        let (offset, _) = viewpoint.stands.gate;
        Self {
            offset,
            yaw_rad: turned_to(landing, offset),
            landing,
            landing_yaw_deg: viewpoint.yaw_deg(),
        }
    }

    /// The gate at `offset`, turned to a landing at `landing` that looks
    /// along `way`: on a square of Berlin (#1589, #2123), where the city is
    /// the settlement and nothing stands to be looked at but it.
    pub fn beside_view(landing: [f32; 2], way: [f32; 2], offset: [f32; 2]) -> Self {
        Self {
            offset,
            yaw_rad: turned_to(landing, offset),
            landing,
            landing_yaw_deg: libm::atan2f(-way[0], -way[1]).to_degrees(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The spawn path applies `Quat::from_rotation_y(yaw_deg)`, whose
    /// forward is `(-sin, -cos)`. The gate's front must point at the landing,
    /// and the landing look along its way, or arrivals face the wrong way
    /// (the #747 mirror bug).
    #[test]
    fn a_gate_beside_the_view_faces_the_landing_which_looks_past_it() {
        let forward = |yaw: f32| [-yaw.sin(), -yaw.cos()];
        let (landing, way, gate) = ([3.0, -2.0], [0.6, 0.8], [1.0, 9.0]);
        let spot = GatewaySpot::beside_view(landing, way, gate);
        assert_eq!((spot.offset, spot.landing), (gate, landing));
        let to_landing = [landing[0] - gate[0], landing[1] - gate[1]];
        let far = to_landing[0].hypot(to_landing[1]);
        let faces = forward(spot.yaw_rad);
        let dot = (faces[0] * to_landing[0] + faces[1] * to_landing[1]) / far;
        assert!(dot > 0.999, "the gate faces the landing (dot {dot})");
        let looks = forward(spot.landing_yaw_deg.to_radians());
        let dot = looks[0] * way[0] + looks[1] * way[1];
        assert!(dot > 0.999, "the landing looks along its way (dot {dot})");
    }

    /// Every gate and monument a pool names is one of its kind (#1783), and
    /// each theme's pool starts with its own.
    #[test]
    fn every_pool_holds_entries_of_its_kind() {
        use crate::catalogue::StructureRole;
        use crate::seeded::ThemeArchetype;
        for theme in ThemeArchetype::ALL {
            for (pool, role, named) in [
                (
                    gateway_pool(theme),
                    StructureRole::Gateway,
                    kindred_gates(theme),
                ),
                (
                    super::super::monument::monument_pool(theme),
                    StructureRole::Monument,
                    super::super::monument::kindred_monuments(theme),
                ),
            ] {
                let own = crate::catalogue::entries_for(theme, role).next();
                assert_eq!(
                    pool.first().map(|e| e.slug()),
                    own.map(|e| e.slug()),
                    "{theme:?}"
                );
                assert!(pool.iter().all(|e| e.role() == role), "{theme:?}");
                // Every slug it names is an entry: none is dropped unseen.
                assert_eq!(pool.len(), 1 + named.len(), "{theme:?}: {named:?}");
                let mut slugs: Vec<&str> = pool.iter().map(|e| e.slug()).collect();
                slugs.dedup();
                assert_eq!(slugs.len(), pool.len(), "{theme:?}: twice in one pool");
            }
        }
    }

    /// A world draws its own gate two times in three and a kindred one the
    /// rest, from its seed; with none - a Berlin square - its own.
    #[test]
    fn a_pool_draws_its_own_most_often() {
        use crate::seeded::ThemeArchetype;
        let pool = gateway_pool(ThemeArchetype::Medieval);
        assert_eq!(pool.len(), 3);
        let own = pool[0].slug();
        assert_eq!(
            gateway_entry(ThemeArchetype::Medieval, None).map(|e| e.slug()),
            Some(own)
        );
        let drawn = (0..3_000u64)
            .filter(|&seed| {
                gateway_entry(ThemeArchetype::Medieval, Some(seed)).map(|e| e.slug()) == Some(own)
            })
            .count();
        assert!((1_850..2_150).contains(&drawn), "{drawn} of 3000");
        // The same seed draws the same gate.
        for seed in 0..50 {
            assert_eq!(
                gateway_entry(ThemeArchetype::Medieval, Some(seed)).map(|e| e.slug()),
                gateway_entry(ThemeArchetype::Medieval, Some(seed)).map(|e| e.slug())
            );
        }
        // A pool of one - every theme has kin since #1796 - draws its one
        // whatever the seed.
        let nordic = gateway_pool(ThemeArchetype::Nordic)[0];
        assert!((0..50).all(|seed| {
            draw_from_pool(&[nordic], Some(seed), GATE_POOL_SALT).map(|e| e.slug())
                == Some(nordic.slug())
        }));
    }

    /// Every theme stands a kindred gate besides its own (#1796), and each
    /// family gate - themeless, so no theme's own - serves the themes it
    /// was made for.
    #[test]
    fn every_theme_has_a_kindred_gate() {
        use crate::seeded::ThemeArchetype::{self, *};
        for theme in ThemeArchetype::ALL {
            assert!(gateway_pool(theme).len() >= 2, "{theme:?} has no kin");
        }
        // Each list in the order of `ThemeArchetype::ALL`.
        for (slug, themes) in [
            ("harbour_gateway", &[CoastalResort, Pirate][..]),
            ("palisade_gateway", &[Medieval, Nordic]),
            ("yakuimon_gateway", &[FeudalJapan]),
            ("corbel_arch_gateway", &[Mesoamerican]),
            (
                "light_ring_gateway",
                &[Cyberpunk, SpaceOutpost, AlienMonolithic],
            ),
            ("garden_arch_gateway", &[Suburban, Solarpunk]),
            ("bone_arch_gateway", &[GothicHorror, AlienOrganic]),
            ("works_gateway", &[IndustrialPark, Steampunk]),
        ] {
            let gate = crate::catalogue::by_slug(slug).expect(slug);
            assert!(gate.themes().is_empty(), "{slug} is themed");
            let serving: Vec<ThemeArchetype> = ThemeArchetype::ALL
                .into_iter()
                .filter(|&t| gateway_pool(t).iter().any(|e| e.slug() == slug))
                .collect();
            assert_eq!(serving, themes, "{slug}");
        }
    }
}
