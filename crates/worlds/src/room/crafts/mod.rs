//! The place for a boat (#1782): a world seeded on its own ground sites, near
//! its arrival, a jetty on its water with a boat or two moored at it. Walking
//! has the streets, and nothing else that moves gets a place of its own: the
//! pad, the mast and the airstrip for what flies and the oval track for a car
//! stood strange beside a village of any age, and went (owner, 2026-12-27,
//! #2117). The Catalogue keeps their parts, and a saved world its own.
//!
//! It is sited on the probe its place was, after the place and its signature
//! feature - clear of both and of the view down to the landmark - and nearest
//! the landing of the ground that takes it. A world goes without where no
//! water lies near, or where its place stands one of its own already (a
//! boathouse, a harbour: [`crate::catalogue::CatalogueEntry::serves`]).
//!
//! The jetty stands at the water, not on the ground: placed at its deck's
//! height over the sea, its boats afloat beside its head.
//!
//! The probe under-reads relief (#1773) and reads poorly near the sea
//! (#1777), so the bank must be flatter and higher than a building asks. What
//! it still misreads the compile settles on the ground it draws
//! (`world_builder::compile::pad::place_stands`): a jetty with no shore along
//! it or too little water at its head is not drawn.
//!
//! [`Ground`], [`Kept`] and [`Siting`] are the shared part: the fields and the
//! woods are sited by them too.

mod jetty;

use super::paths::{distance2, segments_apart};
use super::siting::TerrainProbe;
use super::viewpoint::Viewpoint;
use crate::catalogue::Craft;
use crate::seeded::ThemeArchetype;

pub use jetty::Jetty;

/// How near the landing a place stands at the least, and the most (m).
const NEAREST: f32 = 30.0;
const FARTHEST: f32 = 170.0;

/// How far a place keeps off the ground of what stands round it (m).
pub(super) const MARGIN: f32 = 6.0;

/// How much freeboard a place's ground keeps over the water, on the probe
/// (m): the probe misses hollows the sea floods on the full map and reads
/// the shore by metres off (#1777, #1782's critic found airstrips in
/// ponds at 0.75).
const FREEBOARD: f32 = 2.0;

/// Ground a place keeps clear, or keeps clear of: every point within `r`
/// of the segment `a`-`b` - a disc where the two are one point.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ground {
    pub a: [f32; 2],
    pub b: [f32; 2],
    pub r: f32,
}

impl Ground {
    /// A disc `r` round `at`.
    pub fn disc(at: [f32; 2], r: f32) -> Self {
        Self { a: at, b: at, r }
    }

    /// How far apart this and `other` stand, edge to edge: under nought
    /// where they overlap.
    pub fn apart(&self, other: &Ground) -> f32 {
        segments_apart([self.a, self.b], [other.a, other.b]) - self.r - other.r
    }

    /// Whether this and `other` stand more than `margin` apart for certain,
    /// by their bounds alone: along one axis the gap between them is that
    /// much and a metre over, which no rounding makes up. Said only where
    /// one of the two is a disc; two strips are left to [`Self::apart`],
    /// whose crossing test is its own.
    fn far_from(&self, other: &Ground, margin: f32) -> bool {
        let needed = self.r + other.r + margin + 1.0;
        (self.a == self.b || other.a == other.b)
            && (0..2).any(|axis| {
                let (from, to) = (self.a[axis], self.b[axis]);
                let (other_from, other_to) = (other.a[axis], other.b[axis]);
                from.min(to) - other_from.max(other_to) > needed
                    || other_from.min(other_to) - from.max(to) > needed
            })
    }
}

/// What a world's places keep clear of, growing as each is sited.
pub struct Kept(pub Vec<Ground>);

impl Kept {
    /// Whether `ground` keeps `margin` off all that is kept.
    pub fn clear(&self, ground: &Ground, margin: f32) -> bool {
        self.0
            .iter()
            .all(|kept| kept.far_from(ground, margin) || kept.apart(ground) >= margin)
    }
}

/// Where a world's places are sited: its probe, its arrival, what they keep
/// clear of, and its theme.
pub struct Siting<'a> {
    pub probe: &'a TerrainProbe,
    pub view: &'a Viewpoint,
    pub kept: Kept,
    pub theme: ThemeArchetype,
}

impl Siting<'_> {
    /// The points a probe cell apart - `stride` cells - between
    /// [`NEAREST`] and `farthest` of the landing and `edge` inside the
    /// probe's ground, each with its distance from the landing: nearest
    /// first, and in rows among equals, so the first that takes a place is
    /// every peer's.
    pub(super) fn lattice(&self, stride: f32, farthest: f32, edge: f32) -> Vec<([f32; 2], f32)> {
        let landing = self.view.landing;
        let step = self.probe.cell_size() * stride;
        let steps = (farthest / step).ceil() as i32;
        let bound = self.probe.half_extent() - edge;
        let mut points = Vec::new();
        for j in -steps..=steps {
            for i in -steps..=steps {
                let at = [landing[0] + i as f32 * step, landing[1] + j as f32 * step];
                let far = distance2(at, landing).sqrt();
                if (NEAREST..=farthest).contains(&far)
                    && at[0].abs() <= bound
                    && at[1].abs() <= bound
                {
                    points.push((at, far));
                }
            }
        }
        points.sort_by(|a, b| a.1.total_cmp(&b.1));
        points
    }

    /// How far `at`'s bearing from the landing stands off the view's
    /// heading, as the cosine of the angle: 1 straight ahead.
    pub(super) fn off_the_view(&self, at: [f32; 2]) -> f32 {
        let landing = self.view.landing;
        let (dx, dz) = (at[0] - landing[0], at[1] - landing[1]);
        let far = (dx * dx + dz * dz).sqrt();
        if far <= 0.0 {
            return 1.0;
        }
        (dx * self.view.toward[0] + dz * self.view.toward[1]) / far
    }

    /// Whether the probe reads `at` as dry ground with [`FREEBOARD`] over
    /// the water.
    pub(super) fn dry(&self, at: [f32; 2]) -> bool {
        self.probe.height_between(at) >= self.probe.water_y() + FREEBOARD
    }
}

/// The jetty of a world whose place `served` crafts already have a place at;
/// what `siting` keeps grows by it, for what is sited after (`super::fields`).
pub fn site(siting: &mut Siting, served: &[Craft]) -> Option<Jetty> {
    if served.contains(&Craft::Boat) {
        return None;
    }
    let jetty = Jetty::site(siting)?;
    siting.kept.0.push(jetty.ground());
    Some(jetty)
}

/// The yaw that turns a part's front (its catalogue -Z) to face `toward`,
/// a direction on the ground - libm's (#1132), as the settlement's.
fn facing(toward: [f32; 2]) -> f32 {
    libm::atan2f(-toward[0], -toward[1])
}

/// `v` scaled to unit length, or none for no direction.
fn unit(v: [f32; 2]) -> Option<[f32; 2]> {
    let length = (v[0] * v[0] + v[1] * v[1]).sqrt();
    (length > 1e-6).then(|| [v[0] / length, v[1] / length])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pds::Placement;

    /// A coast: the sea west of x = 0, its floor shelving 8 cm a metre; a
    /// bank rising 6 cm a metre to 3 m east of it, and flat land beyond.
    fn coast() -> TerrainProbe {
        const GRID: usize = 96;
        const CELL: f32 = 10.0;
        let half = (GRID - 1) as f32 * CELL * 0.5;
        let height = |x: f32| {
            if x < 0.0 {
                x * 0.08
            } else {
                (x * 0.06).min(3.0)
            }
        };
        let data = (0..GRID * GRID)
            .map(|i| height((i % GRID) as f32 * CELL - half))
            .collect();
        let map = gen_jobs::HeightmapData {
            width: GRID as u32,
            height: GRID as u32,
            scale: CELL,
            data,
        };
        TerrainProbe::new(&map, 0.0)
    }

    /// An arrival 120 m in from the coast, looking inland.
    fn view() -> Viewpoint {
        Viewpoint::looking([120.0, 0.0], [1.0, 0.0], 0.2)
    }

    fn siting<'a>(probe: &'a TerrainProbe, view: &'a Viewpoint) -> Siting<'a> {
        Siting {
            probe,
            view,
            kept: Kept(vec![Ground::disc(view.landing, 12.0)]),
            theme: ThemeArchetype::Medieval,
        }
    }

    /// On a coast a boat gets its place: a jetty off a bank near the water
    /// line straight out to sea, clear of the arrival.
    #[test]
    fn a_coast_takes_a_jetty() {
        let probe = coast();
        let view = view();
        let jetty = site(&mut siting(&probe, &view), &[]).expect("a jetty");
        assert!(jetty.out[0] < -0.95, "out to sea, west: {:?}", jetty.out);
        let bank = probe.height_between(jetty.land);
        assert!((-1.0..=3.0).contains(&bank), "near the water line: {bank}");
        let arrival = Ground::disc(view.landing, 12.0);
        assert!(jetty.ground().apart(&arrival) >= 0.0);
    }

    /// A place that serves boats already gets no second.
    #[test]
    fn a_served_craft_gets_no_second() {
        let (probe, view) = (coast(), view());
        assert!(site(&mut siting(&probe, &view), &[Craft::Boat]).is_none());
    }

    /// The jetty stands under the name the compile keeps the scatters off
    /// (`compile::scatter::KEPT_BY_NAME`), at its deck's height over the
    /// water, its boats part of it.
    #[test]
    fn the_jetty_is_wired_at_its_decks_height() {
        let (probe, view) = (coast(), view());
        let jetty = site(&mut siting(&probe, &view), &[]).expect("a jetty");
        let (tree, placement) = jetty.wire(0.0, 7);
        assert!(!tree.children.is_empty());
        let Placement::Absolute {
            generator_ref,
            transform,
            snap_to_terrain,
            avoid_water,
            ..
        } = placement
        else {
            panic!("an absolute placement");
        };
        assert_eq!(generator_ref, crate::seeded::names::JETTY);
        assert!(!snap_to_terrain && !avoid_water);
        let y = transform.translation.0[1];
        assert!((y - crate::catalogue::jetty::FREEBOARD).abs() < 1e-6, "{y}");
    }
}
