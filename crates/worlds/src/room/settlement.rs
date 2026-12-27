//! What a seeded world's place is made of (#2117): its members - the
//! landmark, the halls and the smaller things that stand each for itself -
//! and how the ground under one of them has to be.
//!
//! [`super::town`] says where they stand and which way they face, and
//! [`super::build`] turns each into a generator and a placement carrying
//! its water clearance and, for a building a grammar grows, its seed. The
//! rows of houses are no members: they are instance sets of their own
//! ([`super::town::dress`]).

use super::siting::{FootprintGround, TerrainProbe};
use super::viewpoint::Viewpoint;
use crate::seeded::scene::EscalationTier;

/// One placed structure within a settlement: which catalogue entry,
/// where, and how it stands.
#[derive(Clone, Copy, Debug)]
pub struct SettlementMember {
    /// Catalogue slug (resolved through [`crate::catalogue::by_slug`]).
    pub slug: &'static str,
    /// World XZ of the structure origin.
    pub offset: [f32; 2],
    /// Yaw (radians around Y).
    pub yaw_rad: f32,
    /// Uniform scale the member is drawn at. The build puts it on the
    /// member generator's root prim, scaled about the ground point (#1454:
    /// an item is scaled by its root, not by its placement). Always 1.0 for
    /// a prop: every copy of a prop slug shares one generator, so a per-copy
    /// scale could never be drawn.
    pub scale: f32,
    /// Replacement seed for Shape-grammar entries' stochastic rules,
    /// written on the member's placement (#1514), and the seed of its ruin.
    pub grammar_seed: u64,
    /// Keep-clear radius (m) at the size the member is drawn - its
    /// [`crate::catalogue::Footprint::clearance`] times [`Self::scale`] -
    /// for the compiler's water-avoidance walk and for spacing everything
    /// placed round it (the gate, the secondaries, the props). Spaced by the
    /// unscaled radius, a 1.45x landmark stood up to 17 m over its own gate
    /// once it was drawn at its scale (#1463).
    pub clearance: f32,
}

impl SettlementMember {
    /// The ground its placement stands on, at the size it is drawn: the
    /// entry's own [`ground_radius`](crate::catalogue::CatalogueEntry::ground_radius)
    /// times its scale where it declares one (#1559), else its clearance -
    /// what the record's placement carries, and what its neighbours' paths
    /// keep off (#1779).
    pub fn ground_radius(&self) -> f32 {
        crate::catalogue::by_slug(self.slug)
            .and_then(|entry| entry.ground_radius())
            .map_or(self.clearance, |radius| radius * self.scale)
    }
}

/// One group of a place's members: the first is led by its landmark.
#[derive(Clone, Debug)]
pub struct SettlementCluster {
    pub landmark: Option<SettlementMember>,
    pub secondaries: Vec<SettlementMember>,
    pub props: Vec<SettlementMember>,
}

/// The place of a seeded world: what stands there, and where its visitor
/// arrives. A square of Berlin, whose city is its settlement, has neither.
#[derive(Clone, Debug, Default)]
pub struct SettlementPlan {
    pub clusters: Vec<SettlementCluster>,
    /// Where a visitor arrives (#1777): out at the place's edge in view of
    /// its landmark. The build stands the landing, the gate and the
    /// monument at it.
    pub viewpoint: Option<Viewpoint>,
}

impl SettlementPlan {
    /// The landmark of the place, which every place has.
    pub fn primary_landmark(&self) -> Option<&SettlementMember> {
        self.clusters.first()?.landmark.as_ref()
    }
}

/// How many times the proxy's relief under a footprint the full map is
/// taken to have there (#1773). The proxy samples the ground ten metres
/// apart and erodes its own gullies, so it reads a site flatter than it
/// is: over 72 000 random sites in 200 seeds the full map's drop was 1.1x
/// the proxy's relief at the median and 2.2x at p90. At 2.5, 97.7 % of the
/// seeded footprints in seeds 0-299 show no daylight (91.6 % before), for
/// 5 % fewer members than at 1.5. Craggy ground keeps most of the rest:
/// its fine relief lies under the proxy's cells, and no margin the proxy
/// can read sorts its sites without emptying them.
pub(super) const RELIEF_MARGIN: f32 = 2.5;

/// The steepest the ground may be at a member's middle and its rim, read on
/// the proxy as the compile's walk reads it on the full map
/// (`world_builder::compile::slope`, 0.45): a margin under the walk's
/// limit, so the walk leaves a site the plan chose where it is.
pub(super) const SITE_SLOPE: f32 = 0.35;

/// The relief a prop's footprint may have: a prop carries no plinth
/// (`foundation::is_settlement_structure`), only the sink and a little
/// more.
const PROP_REACH: f32 = 0.6;

/// The radius of the ground `entry` stands on at `scale` - its own
/// declared ground where it has one (#1559), else its clearance - as the
/// record's placement carries it ([`SettlementMember::ground_radius`]).
pub(super) fn ground_radius(entry: &dyn crate::catalogue::CatalogueEntry, scale: f32) -> f32 {
    entry
        .ground_radius()
        .unwrap_or_else(|| entry.footprint().clearance)
        * scale
}

/// How tall `entry` stands drawn at `scale` with `grammar_seed` in a world
/// at `escalation`, metres over the ground its placement stands it on
/// (#1777): its coarse top ([`crate::measure::coarse_top`]),
/// built for no one in particular - an entry's height is not its owner's -
/// and ruined as the build ruins it (`room::build`), since a fought-over
/// world can bring a stone circle down from 4.7 m to 0.6 m, a stadium from
/// 13 m to 3 m. To the decimetre: the grammar and the ruin turn their parts
/// with the platform's trigonometry, so two peers can measure a height a
/// last bit apart, which would stand their viewpoints apart (#1132);
/// rounded, they part only where it falls within a hair of a rounding step.
pub(super) fn landmark_top(
    entry: &dyn crate::catalogue::CatalogueEntry,
    scale: f32,
    grammar_seed: u64,
    escalation: EscalationTier,
) -> f32 {
    let mut built = entry.build(VIEW_DID);
    crate::pds::ruin::apply_ruin_level_at(
        &mut built,
        escalation,
        grammar_seed,
        entry.ruin_max_lean(),
    );
    let top = crate::measure::coarse_top(&built.with_shape_seed(grammar_seed))
        .unwrap_or(0.0)
        .max(0.0)
        * scale;
    (top * 10.0).round() / 10.0
}

/// The DID a landmark is built for to read its height (#1777).
const VIEW_DID: &str = "did:plc:viewpoint";

/// The relief `entry`'s footprint may have at `scale` before daylight
/// shows under it: how far below the ground it stands on its plinth
/// reaches, the sink included (#1009) - or, for a prop, which carries
/// none, [`PROP_REACH`].
fn reach(entry: &dyn crate::catalogue::CatalogueEntry, scale: f32) -> f32 {
    use crate::foundation;
    if foundation::is_settlement_structure(entry) {
        foundation::required_depth(entry.footprint().clearance) * scale + foundation::MEMBER_SINK
    } else {
        PROP_REACH
    }
}

/// Whether `entry` drawn at `scale` fits the ground at `at` (#1773): the
/// relief under its footprint, as the full map is taken to have it, within
/// its [`reach`]; the ground at its middle and rim gentle enough that the
/// compile's walk leaves it there; and dry - its lowest ground `freeboard`
/// metres over the water at least, where that asks more than the proxy's
/// own margin (#1777).
pub(super) fn member_fits(
    probe: &TerrainProbe,
    at: [f32; 2],
    entry: &dyn crate::catalogue::CatalogueEntry,
    scale: f32,
    freeboard: f32,
) -> bool {
    let reach = reach(entry, scale);
    let fits = |ground: &FootprintGround| {
        ground.relief * RELIEF_MARGIN <= reach
            && ground.steepest <= SITE_SLOPE
            && ground.is_dry()
            && ground.above_water >= freeboard
    };
    // Read no further than the first points that refuse it: the slopes, the
    // relief and the dry ground each only fail the more as the disc fills.
    probe
        .footprint_unless(at, ground_radius(entry, scale), |partial| !fits(partial))
        .is_some_and(|ground| fits(&ground))
}

/// The yaw that turns a building's front (its catalogue -Z) to face
/// `toward`, a direction on the ground - libm's (#1132), so every peer
/// writes the same bits.
pub(super) fn facing(toward: [f32; 2]) -> f32 {
    libm::atan2f(-toward[0], -toward[1])
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Probe over a synthetic heightmap defined by a closure.
    fn probe_from(
        grid: usize,
        cell: f32,
        water_y: f32,
        f: impl Fn(usize, usize) -> f32,
    ) -> TerrainProbe {
        let mut data = vec![0.0_f32; grid * grid];
        for z in 0..grid {
            for x in 0..grid {
                data[z * grid + x] = f(x, z);
            }
        }
        let map = gen_jobs::HeightmapData {
            width: grid as u32,
            height: grid as u32,
            scale: cell,
            data,
        };
        TerrainProbe::new(&map, water_y)
    }

    /// #1773: a member fits ground its plinth reaches, the proxy's margin
    /// taken - on one slope, so, drawn smaller where it does not drawn whole
    /// - and never ground the water covers.
    #[test]
    fn a_member_fits_only_ground_its_plinth_reaches() {
        let entry = *crate::catalogue::entries()
            .iter()
            .find(|e| {
                e.role() == crate::catalogue::StructureRole::Secondary
                    && e.ground_radius().is_none()
                    && (4.0..=12.0).contains(&e.footprint().clearance)
            })
            .expect("a mid-sized secondary");
        let c = entry.footprint().clearance;
        // Flat at 10 m west of x = 0 and rising at `k` east of it: a slope
        // between what the entry spans drawn whole (5 k c against its reach
        // 0.35 c + 0.4) and at half size (2.5 k c against 0.175 c + 0.375).
        let k = (0.35 * c + 0.575) / (5.0 * c);
        let probe = probe_from(64, 8.0, 0.0, |x, _| {
            10.0 + (x as f32 * 8.0 - 252.0).max(0.0) * k
        });
        assert!(member_fits(&probe, [-150.0, 0.0], entry, 1.0, 0.0));
        assert!(!member_fits(&probe, [150.0, 0.0], entry, 1.0, 0.0));
        assert!(member_fits(&probe, [150.0, 0.0], entry, 0.5, 0.0));
        let drowned = probe_from(16, 8.0, 50.0, |_, _| 10.0);
        assert!(!member_fits(&drowned, [0.0, 0.0], entry, 0.5, 0.0));
        // A landmark's freeboard (#1777): ground 10 m over water at 7 fits
        // over 3 m of it, not over 4.
        let shore = probe_from(16, 8.0, 7.0, |_, _| 10.0);
        assert!(member_fits(&shore, [0.0, 0.0], entry, 0.5, 0.0));
        assert!(!member_fits(&shore, [0.0, 0.0], entry, 0.5, 4.0));
    }
}
