//! What receives a visitor: the gate, the owner's monument beside it, the
//! world's banner, and where they land before them.

use super::World;
use crate::catalogue::CatalogueEntry;
use crate::foundation::MEMBER_SINK;
use crate::pds::generator::Placement;
use crate::pds::room::DefaultLanding;
use crate::pds::types::{Fp, Fp2, Fp3, Fp4, TransformData};
use crate::room::gateway::gateway_entry;
use crate::room::layout::{Court, Layout};
use crate::room::monument::monument_entry;
use crate::room::viewpoint::Viewpoint;
use crate::seeded::names::{BANNER, GATEWAY, MONUMENT};
use crate::{GatewaySpot, MonumentSpot};

type Entry = &'static dyn CatalogueEntry;

/// How far the arrival camera looks down on a square of Berlin (rad): so far
/// that the roofs round it stand under some sky.
const ON_A_SQUARE: f32 = 0.13;

/// How far back from the square's middle they land (m), so that they look
/// across it.
const BACK: f32 = 9.0;

/// Who stands at a world's arrival, and where (#747, #975, #1783).
///
/// Every seeded world gets one gate, its theme's own; the owner's monument
/// with their picture beside it, turned toward the landing, so that the first
/// thing an arrival sees is whose world they are in; and on its own ground
/// the world's banner on its standard. All three are given their theme's
/// finish and none is ever a ruin: a collapsed gate that still teleports
/// reads as a bug, and an owner's face on a smashed plinth as an insult.
pub(super) struct Arrival {
    /// How far the arrival camera looks down (rad).
    pitch: f32,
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
            pitch: viewpoint.pitch,
            gate: gateway_entry(self.scene.theme, pool)
                .map(|entry| (entry, GatewaySpot::at_viewpoint(&viewpoint))),
            monument: monument_entry(self.scene.theme, pool)
                .map(|entry| (entry, MonumentSpot::at_viewpoint(&viewpoint))),
            banner: crate::catalogue::by_slug("world_banner")
                .map(|entry| (entry, MonumentSpot::banner_at_viewpoint(&viewpoint))),
        }
    }

    /// The arrival on a square of Berlin: the visitor before its middle,
    /// looking along `way` across it at the city, level, the gate on the right of the view
    /// where `right` and the monument and the banner across from it (#2123).
    /// With the gate in the midst of the picture and the camera at its rest,
    /// they saw its threshold and the grass round it, and no city.
    pub(super) fn arrival_at_centre(&self, way: [f32; 2], right: bool) -> Arrival {
        let theme = self.scene.theme;
        let (gate, monument) = (gateway_entry(theme, None), monument_entry(theme, None));
        let banner = crate::catalogue::by_slug("world_banner");
        let clear = |entry: Option<Entry>| entry.map_or(0.0, |entry| entry.footprint().clearance);
        let court = Court {
            gate: clear(gate),
            monument: clear(monument),
            banner: clear(banner),
        };
        let landing = way.map(|k| -k * BACK);
        let stands = Layout::Forecourt.stands(landing, way, right, &court);
        let beside = |entry, (at, _)| (entry, MonumentSpot::before_landing(landing, at));
        Arrival {
            pitch: ON_A_SQUARE,
            gate: gate.map(|entry| {
                let spot = GatewaySpot::beside_view(landing, way, stands.gate.0);
                (entry, spot)
            }),
            monument: monument.map(|entry| beside(entry, stands.monument)),
            banner: banner.map(|entry| beside(entry, stands.banner)),
        }
    }

    /// Stands what receives a visitor, and says where they land.
    pub(super) fn stand_arrival(&mut self, arrival: Arrival) -> Option<DefaultLanding> {
        let (gate, spot) = arrival.gate?;
        self.stand_at_arrival(GATEWAY, gate, spot.offset, spot.yaw_rad);
        if let Some((entry, spot)) = arrival.monument {
            self.stand_at_arrival(MONUMENT, entry, spot.offset, spot.yaw_rad);
        }
        if let Some((entry, spot)) = arrival.banner {
            self.stand_at_arrival(BANNER, entry, spot.offset, spot.yaw_rad);
        }
        // A viewpoint's landing carries the pitch its landmark fits the
        // first frame at, and walks off water and steep ground the probe
        // missed, as its gate and monument do (#1777) - and turns to its
        // landmark where either was walked (`compile::landing_on`). A
        // square of Berlin's steps to where it sees over the ground there,
        // and has no tree before it (#2148).
        Some(DefaultLanding {
            pos: Fp2(spot.landing),
            y: None,
            yaw_deg: Fp(spot.landing_yaw_deg),
            pitch_deg: Some(Fp(arrival.pitch.to_degrees())),
            avoid_water: true,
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
