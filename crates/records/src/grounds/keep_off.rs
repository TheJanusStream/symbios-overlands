//! The ground a world's scatters keep off (#1776): no tree, boulder or tuft
//! grows through a building, on a path, in a field, on the spot a visitor
//! arrives at or across their first view.
//!
//! The compile asks it of the drawn ground, and the seeder's own sounds ask
//! it before there is any (`overlands_worlds::room::heard`), of the record alone: one rule,
//! two answers to where a thing stands ([`Stood`]).

use bevy::math::{Vec2, Vec3};
use bevy::prelude::Transform;

use super::craft_room::CraftRooms;
use crate::pds::{
    DefaultLanding, Fp2, Placement, RoomRecord, SovereignField, SovereignPathsConfig, TransformData,
};
use crate::seeded::names::{LANDMARK, ORCHARD, ORCHARD_CROWN, is_kept_by_name};

/// The room an arrival stands in at a world's landing (m), and the reach of
/// the clear ground behind it the arrival camera looks from: no scatter
/// grows there, so no visitor lands inside a tree nor first sees the world
/// through one (#1776).
pub const LANDING_KEEP: f32 = 4.0;

/// [`LANDING_KEEP`] for a seeded landing that looks past its landmark
/// (#2092, m): out to the reach of a wide crown, whose branches hung before
/// the camera.
pub const TURNED_KEEP: f32 = 8.0;

/// How many discs of [`LANDING_KEEP`] a seeded landing on a square of Berlin
/// keeps clear before it (#2148): past its gate, its monument and its banner.
const SQUARE_STEPS: usize = 6;

/// How many discs, past the landing's own, keep the ground clear back to
/// where the arrival camera rests (#1776): its rest radius over the ground
/// in steps a little shorter than [`LANDING_KEEP`], so they overlap.
pub const ARRIVAL_STEPS: usize = 3;

/// A thing a record places on its own, as [`Stood`] is asked where it stands.
pub struct Placed<'a> {
    pub generator_ref: &'a str,
    pub transform: &'a TransformData,
    pub snapped: bool,
    pub avoids_water: bool,
    /// Its clear ground at its size (m).
    pub clearance: f32,
}

/// Where the things of a record stand: the ground decides it where there is
/// one (`world_builder::compile::scatter`), and the record alone before
/// ([`AsWritten`]).
pub trait Stood {
    /// Where `placed` stands, or `None` where the ground does not take it.
    fn stands(&self, placed: &Placed<'_>) -> Option<Vec3>;
    /// The landing of `record`, as a body is set down there.
    fn landing(&self, record: &RoomRecord) -> Option<DefaultLanding>;
    /// The paths and tracks that are drawn: each a line and its width.
    fn ways(&self, paths: &SovereignPathsConfig) -> Vec<(Vec<Vec2>, f32)>;
    /// The fields that are drawn.
    fn fields<'p>(&self, paths: &'p SovereignPathsConfig) -> Vec<&'p SovereignField>;
}

/// Everything where its record put it: what a seed can know of its own world
/// before there is any ground, and every peer alike.
pub struct AsWritten;

impl Stood for AsWritten {
    fn stands(&self, placed: &Placed<'_>) -> Option<Vec3> {
        Some(Vec3::from_array(placed.transform.translation.0))
    }

    fn landing(&self, record: &RoomRecord) -> Option<DefaultLanding> {
        record.default_landing
    }

    fn ways(&self, paths: &SovereignPathsConfig) -> Vec<(Vec<Vec2>, f32)> {
        let points = |line: &[Fp2]| line.iter().map(|p| Vec2::from_array(p.0)).collect();
        paths
            .ways()
            .map(|(line, width)| (points(line), width))
            .collect()
    }

    fn fields<'p>(&self, paths: &'p SovereignPathsConfig) -> Vec<&'p SovereignField> {
        paths.fields.iter().collect()
    }
}

/// `(centre_x, centre_z, radius²)` of the ground every scatter keeps off
/// (#1776): each seeded structure's footprint where the compile stands it -
/// walked as `pad::snapped_absolute_anchor` walks it, a place for
/// a craft with its craft's room round it ([`super::craft_room`]) - the world's
/// landing as a body is set down there (`water::landing_on`) with
/// the ground behind it the arrival camera looks from (#1785), and a seeded
/// viewpoint's view down to its landmark (#1777). So no tree,
/// boulder or tuft grows through a seeded building, its gate or its
/// monument, on the spot a visitor arrives at, nor across their first view.
/// A copy the sampler accepts there is suppressed, not drawn again: it
/// spends its count slot and its jitter draws as if grown and grows nothing,
/// so every other copy keeps its place and its pose - a saved world loses
/// only what grew in the way. A seeded structure is a snapped `Absolute`
/// placement opting into Avoid Water, the seeded pipeline's marker (see
/// `pad`), so an editor's own placements are never ground a scatter avoids -
/// and the world's signature feature ([`FEATURE`](crate::seeded::names::FEATURE)) and its crafts' places
/// ([`is_kept_by_name`]), whose giant tree or
/// sea stack avoids no water and keeps its ground all the same (#1781). A
/// place for a helicopter or an airship is kept off however it was placed
/// (#1905), an editor's own too: a helipad dropped from the Catalogue keeps
/// its ground and its rotor's room, as its owner placed it for.
/// `stood` says where each thing stands: where its record put it
/// ([`AsWritten`]) before there is any ground. Its paths,
/// fields and orchard are kept off too, and its hamlet's houses, each where
/// its copy stands ([`super::hamlet::hamlet_grounds`], #1797).
pub fn kept_ground(record: &RoomRecord, stood: &impl Stood) -> Vec<(f32, f32, f32)> {
    let mut keep: Vec<(f32, f32, f32)> = Vec::new();
    // The settlement's landmark, where it stands, and its ground's radius.
    let mut landmark = None;
    let mut rooms = CraftRooms::new(record);
    for placement in &record.placements {
        let Placement::Absolute {
            generator_ref,
            transform,
            snap_to_terrain,
            avoid_water,
            avoid_water_clearance,
            size,
            ..
        } = placement
        else {
            continue;
        };
        // A place for a craft keeps its ground and its craft's room however
        // it was placed (#1905): the room is the craft's, not its siting's.
        let craft = rooms.of(generator_ref);
        if !(is_kept_by_name(generator_ref) || *snap_to_terrain && *avoid_water || craft.is_some())
        {
            continue;
        }
        // A craft's place with its craft's room round it (#1798).
        let clearance = craft.map_or(avoid_water_clearance.0, |craft| {
            craft.clearance(avoid_water_clearance.0)
        }) * size.0;
        let ground_radius = clearance * transform.scale.0[0].max(0.0);
        let radius = ground_radius + craft.map_or(0.0, |craft| craft.room);
        let Some(stands) = stood.stands(&Placed {
            generator_ref,
            transform,
            snapped: *snap_to_terrain,
            avoids_water: *avoid_water,
            clearance: avoid_water_clearance.0 * size.0,
        }) else {
            continue;
        };
        if radius > 0.0 {
            keep.push((stands.x, stands.z, radius * radius));
        }
        // The first, as the landing turns to it (`water::seeded_landmark`),
        // with its own ground and no craft's room: the view down to a
        // landmark that is its settlement's airship dock runs out to where
        // it always did (#1910), its last discs inside the dock's room.
        if generator_ref == LANDMARK && landmark.is_none() {
            landmark = Some((stands.x, stands.z, ground_radius));
        }
    }
    let landing = stood.landing(record);
    if let Some(landing) = &landing {
        let [x, z] = landing.pos.0;
        // Behind a body facing the landing's yaw - its forward is (-sin,
        // -cos) - out to where the camera rests over the ground, at the
        // landing's own pitch (#1777) or the rest. libm (#1132): these discs
        // decide which copies grow, on every peer.
        let yaw = landing.yaw_deg.0.to_radians();
        let behind = [libm::sinf(yaw), libm::cosf(yaw)];
        let pitch = landing
            .pitch_deg
            .map_or(crate::basis::view::ORBIT_PITCH, |pitch| {
                pitch.0.to_radians()
            });
        let reach = crate::basis::view::ORBIT_RADIUS * libm::cosf(pitch);
        // A seeded landing that looks past its landmark (#2092) keeps more:
        // no world saved before it has one, so none loses a tree.
        let turned = landmark
            .filter(|_| landing.avoid_water)
            .and_then(|(lx, lz, _)| looks_aside(landing, [lx, lz]))
            .is_some_and(|turn| turn != 0.0);
        // On a square of Berlin as well (#2148), whose seeder knows of no
        // landmark: there it keeps the first of its view, too.
        let square = landing.avoid_water && record.geo_source.is_some();
        let room = if turned || square {
            TURNED_KEEP
        } else {
            LANDING_KEEP
        };
        for step in 0..=ARRIVAL_STEPS {
            let back = reach * step as f32 / ARRIVAL_STEPS as f32;
            keep.push((x + behind[0] * back, z + behind[1] * back, room * room));
        }
        if square {
            for step in 1..=SQUARE_STEPS {
                let out = LANDING_KEEP * step as f32;
                let at = [x - behind[0] * out, z - behind[1] * out];
                keep.push((at[0], at[1], LANDING_KEEP * LANDING_KEEP));
            }
        }
        // The view down to the landmark (#1777): a seeded viewpoint's
        // landing - one that avoids water, looking at its landmark - looks
        // at it across ground no copy grows on, discs [`LANDING_KEEP`] round
        // from the landing out to the landmark's own ground. An owner's own
        // landing, or one they turned, may look anywhere, and keeps its trees.
        if let Some((lx, lz, radius)) = landmark
            .filter(|&(lx, lz, _)| landing.avoid_water && looks_aside(landing, [lx, lz]).is_some())
        {
            let (dx, dz) = (lx - x, lz - z);
            let length = (dx * dx + dz * dz).sqrt();
            let run = length - radius;
            if run > 0.0 {
                let steps = (run / LANDING_KEEP).ceil() as usize;
                for step in 1..=steps {
                    let t = run * step as f32 / steps as f32 / length;
                    keep.push((x + dx * t, z + dz * t, LANDING_KEEP * LANDING_KEEP));
                }
            }
        }
    }
    // The world's paths (#1779) and tracks (#1782): discs a little wider
    // than each way, each stretch's no further apart than their radius, so
    // they overlap.
    if let Some(paths) = crate::pds::find_terrain_config(record).map(|cfg| &cfg.paths) {
        for (line, width) in stood.ways(paths) {
            let radius = width * 0.5 + PATH_KEEP;
            for pair in line.windows(2) {
                let (a, b) = (pair[0], pair[1]);
                let steps = ((b - a).length() / radius).ceil().max(1.0) as usize;
                for step in 0..=steps {
                    let at = a + (b - a) * (step as f32 / steps as f32);
                    keep.push((at.x, at.y, radius * radius));
                }
            }
        }
        // Its fields (#1791) the ground draws.
        for field in stood.fields(paths) {
            keep_off_rectangle(
                &mut keep,
                Vec2::from_array(field.center.0),
                Vec2::from_array(field.along()),
                [field.size.0[0] * 0.5, field.size.0[1] * 0.5],
            );
        }
    }
    // A seeded orchard's trees (#1791) and the ground between them.
    for (middle, along, half) in orchard_grounds(record) {
        keep_off_rectangle(&mut keep, middle, along, half);
    }
    // A seeded town's quay (#2117): the stones along its water.
    for (middle, along, half) in super::hamlet::quay_grounds(record) {
        keep_off_rectangle(&mut keep, middle, along, half);
    }
    // A seeded hamlet's houses (#1797), each its reach round its lot.
    for (x, z, reach) in super::hamlet::hamlet_grounds(record) {
        keep.push((x, z, reach * reach));
    }
    keep
}

/// Discs keeping the scatters off the rectangle round `middle` (#1791) -
/// its length along the unit direction `along`, `half` its half length and
/// half depth - pushed onto `keep`: one at the middle of each cell of a
/// grid over it, cells no wider than [`RECT_KEEP`] (wider on a rectangle so
/// big that more than [`RECT_CELLS`] a side would be needed), each reaching
/// its cell's corners and [`PATH_KEEP`] past. Every point of the rectangle
/// is inside one, and none reaches past its edge by more than about a fifth
/// of a cell and that.
fn keep_off_rectangle(keep: &mut Vec<(f32, f32, f32)>, middle: Vec2, along: Vec2, half: [f32; 2]) {
    let across = Vec2::new(-along.y, along.x);
    let size = half.map(|half| 2.0 * half.max(0.0));
    let cells = size.map(|side| ((side / RECT_KEEP).ceil() as usize).clamp(1, RECT_CELLS));
    let cell = [size[0] / cells[0] as f32, size[1] / cells[1] as f32];
    let radius = 0.5 * (cell[0] * cell[0] + cell[1] * cell[1]).sqrt() + PATH_KEEP;
    for j in 0..cells[1] {
        for i in 0..cells[0] {
            let u = cell[0] * (i as f32 + 0.5) - size[0] * 0.5;
            let v = cell[1] * (j as f32 + 0.5) - size[1] * 0.5;
            let at = middle + along * u + across * v;
            keep.push((at.x, at.y, radius * radius));
        }
    }
}

/// The ground of each seeded orchard (#1791, [`ORCHARD`]), the first
/// [`MAX_KEPT_ORCHARDS`]: the rectangle its grid stands its trees in, as
/// the compile stands a grid's cells (`executor::step_unit`), reaching
/// [`ORCHARD_CROWN`] past its outer trees - its middle, the unit direction
/// its rows run along (the grid's X, turned) and its half length and half
/// depth.
pub fn orchard_grounds(record: &RoomRecord) -> Vec<(Vec2, Vec2, [f32; 2])> {
    record
        .placements
        .iter()
        .filter_map(|placement| match placement {
            Placement::Grid {
                generator_ref,
                transform,
                counts: [cx, _, cz],
                gaps,
                ..
            } if generator_ref == ORCHARD => {
                let anchor = Transform::from(transform);
                let row = anchor.rotation * Vec3::X;
                let along = Vec2::new(row.x, row.z).try_normalize().unwrap_or(Vec2::X);
                let [gx, _, gz] = gaps.0;
                let half = [
                    cx.saturating_sub(1) as f32 * gx * 0.5 + ORCHARD_CROWN,
                    cz.saturating_sub(1) as f32 * gz * 0.5 + ORCHARD_CROWN,
                ];
                let middle = Vec2::new(anchor.translation.x, anchor.translation.z);
                Some((middle, along, half))
            }
            _ => None,
        })
        .take(MAX_KEPT_ORCHARDS)
        .collect()
}

/// How wide a cell of the discs keeping the scatters off a field or an
/// orchard is at the most (m, #1791), and how many cells a side at the most:
/// a field 250 m long is kept off by cells 16 m wide.
const RECT_KEEP: f32 = 6.0;

const RECT_CELLS: usize = 16;

/// How many seeded orchards the scatters keep off at the most (#1791): a
/// seeded world stands one.
const MAX_KEPT_ORCHARDS: usize = 4;

/// How far past a path's edge a scatter keeps off it (m, #1779): a tree's
/// trunk or a boulder stands beside a path, not on its edge.
const PATH_KEEP: f32 = 0.5;

/// How far a landing's facing may stand off the bearing to its landmark and
/// still look at it (degrees, #1777): wide of the record's own rounding,
/// narrow of any turn an owner gives it.
const LOOKS_AT_DEG: f32 = 1.0;

/// How far to one side of the landmark a layout that turns its look aside
/// looks (degrees): the landmark stands at a third of the frame rather than
/// in the middle. The record does not say which layout a world has, and the
/// compile knows this exact angle for the seeder's own turn, as against one
/// an owner gave (`overlands_worlds::room::keep_off::looks_aside`): a saved
/// world depends on it, so it does not change.
pub const LOOK_ASIDE_DEG: f32 = 11.0;

/// How near [`LOOK_ASIDE_DEG`]
/// off the bearing to its landmark a landing's facing is for the turn to be
/// the seeder's own (degrees, #2092): wide of the record's rounding, and so
/// narrow that an owner who turned theirs by hand does not come to it.
const SEEDERS_TURN_DEG: f32 = 0.02;

/// How far past the point `at` `landing` looks, in degrees to add to the
/// bearing's yaw, where it looks at it: 0 within [`LOOKS_AT_DEG`] of the
/// bearing (#1777), or the turn a seeded arrival takes to one side or the
/// other (#2092). `None` for one its owner turned, which keeps its own
/// facing and its trees.
pub fn looks_aside(landing: &DefaultLanding, at: [f32; 2]) -> Option<f32> {
    let [x, z] = landing.pos.0;
    let (dx, dz) = (at[0] - x, at[1] - z);
    if dx * dx + dz * dz < 1.0 {
        return None;
    }
    let off = (landing.yaw_deg.0 - libm::atan2f(-dx, -dz).to_degrees()).rem_euclid(360.0);
    let off = if off > 180.0 { off - 360.0 } else { off };
    let turn = LOOK_ASIDE_DEG;
    if off.abs() <= LOOKS_AT_DEG {
        Some(0.0)
    } else if (off.abs() - turn).abs() <= SEEDERS_TURN_DEG {
        Some(turn.copysign(off))
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn inside_any(discs: &[(f32, f32, f32)], x: f32, z: f32) -> bool {
        let covers = |&(cx, cz, r2): &(f32, f32, f32)| (x - cx).powi(2) + (z - cz).powi(2) < r2;
        discs.iter().any(covers)
    }

    /// #1791: a field's or an orchard's rectangle is kept off whole by its
    /// discs, which reach past its edge by no more than their cells allow,
    /// and one as big as a record allows costs no more than its cap of them.
    #[test]
    fn a_rectangle_is_kept_off_whole_and_no_further() {
        use bevy::math::Vec2;
        let middle = Vec2::new(30.0, -40.0);
        for (half, along) in [
            ([20.0, 15.0], Vec2::X),
            ([125.0, 2.0], Vec2::new(0.6, -0.8)),
            ([3.0, 3.0], Vec2::new(-0.8, -0.6)),
            ([125.0, 125.0], Vec2::new(0.0, 1.0)),
        ] {
            let mut keep = Vec::new();
            keep_off_rectangle(&mut keep, middle, along, half);
            assert!(keep.len() <= RECT_CELLS * RECT_CELLS, "{}", keep.len());
            let across = Vec2::new(-along.y, along.x);
            let at = |u: f32, v: f32| middle + along * u + across * v;
            for i in 0..=40 {
                for j in 0..=40 {
                    let p = at(
                        half[0] * (i as f32 / 20.0 - 1.0),
                        half[1] * (j as f32 / 20.0 - 1.0),
                    );
                    assert!(inside_any(&keep, p.x, p.y), "{half:?}: {p}");
                }
            }
            // The cells the discs stand in, and the most any reaches past
            // the edge: its radius less half its narrower side.
            let cell = half.map(|half| {
                let cells = ((2.0 * half / RECT_KEEP).ceil() as usize).clamp(1, RECT_CELLS);
                2.0 * half / cells as f32
            });
            let reach = 0.5 * cell[0].hypot(cell[1]) + PATH_KEEP - 0.5 * cell[0].min(cell[1]);
            let out = reach + 0.05;
            for k in 0..=40 {
                let t = k as f32 / 20.0 - 1.0;
                for p in [
                    at(half[0] * t, half[1] + out),
                    at(half[0] * t, -half[1] - out),
                    at(half[0] + out, half[1] * t),
                    at(-half[0] - out, half[1] * t),
                ] {
                    assert!(!inside_any(&keep, p.x, p.y), "{half:?}: {p} past {out}");
                }
            }
        }
    }
}
