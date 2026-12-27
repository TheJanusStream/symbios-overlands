//! What receives a visitor: the gate, the owner's monument beside it, the
//! world's banner, and where they land before them.

use super::World;
use crate::catalogue::CatalogueEntry;
use crate::foundation::MEMBER_SINK;
use crate::pds::generator::Placement;
use crate::pds::room::DefaultLanding;
use crate::pds::types::{Fp, Fp2, Fp3, Fp4, TransformData};
use crate::room::gateway::gateway_entry;
use crate::room::monument::monument_entry;
use crate::room::viewpoint::Viewpoint;
use crate::{GatewaySpot, MonumentSpot};

type Entry = &'static dyn CatalogueEntry;

/// Who stands at a world's arrival, and where (#747, #975, #1783).
///
/// Every seeded world gets one gate, its theme's own; the owner's monument
/// with their picture beside it, turned toward the landing, so that the first
/// thing an arrival sees is whose world they are in; and on its own ground
/// the world's banner on its standard. All three are given their theme's
/// finish and none is ever a ruin: a collapsed gate that still teleports
/// reads as a bug, and an owner's face on a smashed plinth as an insult.
pub(super) struct Arrival {
    viewpoint: Option<Viewpoint>,
    gate: Option<(Entry, GatewaySpot)>,
    monument: Option<(Entry, MonumentSpot)>,
    banner: Option<(Entry, MonumentSpot)>,
}

impl World<'_> {
    /// The arrival at `viewpoint`: out at the place's edge, looking at the
    /// landmark, the gate, the monument and the banner where the place's
    /// layout stands them (#1777, #2092). Drawn from the world's seed among
    /// its theme's own and its kindred themes' (#1783).
    pub(super) fn arrival_at(&self, viewpoint: Viewpoint) -> Arrival {
        let pool = Some(self.seeds.place);
        Arrival {
            viewpoint: Some(viewpoint),
            gate: gateway_entry(self.scene.theme, pool)
                .map(|entry| (entry, GatewaySpot::at_viewpoint(&viewpoint))),
            monument: monument_entry(self.scene.theme, pool)
                .map(|entry| (entry, MonumentSpot::at_viewpoint(&viewpoint))),
            banner: crate::catalogue::by_slug("world_banner")
                .map(|entry| (entry, MonumentSpot::banner_at_viewpoint(&viewpoint))),
        }
    }

    /// The arrival on a square of Berlin: the gate near the middle, on the
    /// `bearing` a landmark would have stood on, the monument beside it. Its
    /// placements are pinned, so it has no banner standing - though it has one
    /// to fly.
    pub(super) fn arrival_at_centre(&self, bearing: [f32; 2]) -> Arrival {
        let gate = gateway_entry(self.scene.theme, None).map(|entry| {
            let spot = GatewaySpot::at_centre(bearing, entry.footprint().clearance);
            (entry, spot)
        });
        let monument = gate.as_ref().and_then(|(gate, spot)| {
            let entry = monument_entry(self.scene.theme, None)?;
            let spot = MonumentSpot::beside_gate(
                spot,
                gate.footprint().clearance,
                entry.footprint().clearance,
                self.did,
            );
            Some((entry, spot))
        });
        Arrival {
            viewpoint: None,
            gate,
            monument,
            banner: None,
        }
    }

    /// Stands what receives a visitor, and says where they land.
    pub(super) fn stand_arrival(&mut self, arrival: Arrival) -> Option<DefaultLanding> {
        let (gate, spot) = arrival.gate?;
        self.stand_at_arrival("social_gateway", gate, spot.offset, spot.yaw_rad);
        if let Some((entry, spot)) = arrival.monument {
            self.stand_at_arrival("owner_monument", entry, spot.offset, spot.yaw_rad);
        }
        if let Some((entry, spot)) = arrival.banner {
            self.stand_at_arrival("world_banner", entry, spot.offset, spot.yaw_rad);
        }
        // A viewpoint's landing carries the pitch its landmark fits the
        // first frame at, and walks off water and steep ground the probe
        // missed, as its gate and monument do (#1777) - and turns to its
        // landmark where either was walked (`compile::landing_on`).
        Some(DefaultLanding {
            pos: Fp2(spot.landing),
            y: None,
            yaw_deg: Fp(spot.landing_yaw_deg),
            pitch_deg: arrival
                .viewpoint
                .map(|viewpoint| Fp(viewpoint.pitch.to_degrees())),
            avoid_water: arrival.viewpoint.is_some(),
        })
    }

    /// `entry` as `name`, built, snapped to the ground and kept off the
    /// water: its frame in the world's finish, which leaves a sign's and a
    /// cloth's colours alone (#977).
    fn stand_at_arrival(&mut self, name: &str, entry: Entry, at: [f32; 2], yaw: f32) {
        let mut built = entry.build(self.did);
        crate::pds::material_finish::apply_socio_finish(
            &mut built,
            self.scene.prosperity,
            self.scene.escalation,
        );
        self.generators.insert(name.to_string(), built);
        // libm's (#1132): it is derived, and every peer writes it.
        let half_yaw = yaw * 0.5;
        self.placements.push(Placement::Absolute {
            generator_ref: name.to_string(),
            transform: TransformData {
                translation: Fp3([at[0], -MEMBER_SINK, at[1]]),
                rotation: Fp4([0.0, libm::sinf(half_yaw), 0.0, libm::cosf(half_yaw)]),
                scale: Fp3([1.0, 1.0, 1.0]),
            },
            snap_to_terrain: true,
            avoid_water: true,
            avoid_water_clearance: Fp(entry.footprint().clearance),
            seed: None,
            params: Default::default(),
            size: Default::default(),
        });
    }

    /// What stands at `arrival`, and how wide (m): the gate last.
    pub(super) fn stood_at(arrival: &Arrival) -> Vec<([f32; 2], f32)> {
        let beside = arrival.monument.iter().chain(&arrival.banner);
        beside
            .map(|(entry, spot)| (spot.offset, entry.footprint().clearance))
            .chain(
                arrival
                    .gate
                    .iter()
                    .map(|(entry, spot)| (spot.offset, entry.footprint().clearance)),
            )
            .collect()
    }
}
