//! What stands on a piece of ground that somebody shapes goes with it.
//!
//! Most things follow the ground by themselves: they are placed on it, and
//! wherever it is they stand on it. A thing placed at a height of its own
//! does not - a bench somebody nudged onto a terrace, a row of columns - and
//! a hill raised under it would swallow it. So, unless whoever shapes says
//! otherwise, each of those that stands on the ground where it moved is
//! lifted or lowered by as much as the ground under its middle.
//!
//! How much that is nobody knows before the new ground is built, a moment
//! after the edit. So the edit only says that it is owed ([`TakeAlong::owe`],
//! with the ground as it was), and the landing settles it
//! ([`carry_what_stands`]): part of the same step to undo.

use bevy::prelude::*;
use bevy_symbios_ground::HeightMap;

use super::{FinishedHeightMap, HeightMapSource, ground_height, terrain_source_key};
use crate::pds::{Fp3, Generator, GeneratorKind, Placement, RoomRecord, TransformData};
use crate::state::{LiveRoomRecord, RoomWriteSignals};

/// How far over the ground the foot of a thing may be that still stands on
/// it, and how far its head may be under it (m). What floats higher is meant
/// to, and what is deeper is out of sight.
const STANDS: f32 = 1.5;

/// Things owed the ride of an edit whose ground has not landed yet.
#[derive(Resource, Default)]
pub(crate) struct TakeAlong(Option<Owed>);

struct Owed {
    before: HeightMap,
    /// The ground they ride to, as [`HeightMapSource`] will name it.
    to: Option<String>,
}

impl TakeAlong {
    /// Say that what stands on `ground` rides to the one `after` builds,
    /// which was `before` until this edit. Edits that follow one another
    /// before any of them lands ride once, from where they set out.
    pub(crate) fn owe(&mut self, ground: &HeightMap, before: &RoomRecord, after: &RoomRecord) {
        let to = terrain_source_key(after);
        match &mut self.0 {
            Some(owed) if owed.to == terrain_source_key(before) => owed.to = to,
            _ => {
                self.0 = Some(Owed {
                    before: ground.clone(),
                    to,
                })
            }
        }
    }
}

/// Settle what is owed when the ground it was owed for lands. An edit taken
/// back or followed by another ground's meanwhile owes nothing.
pub(super) fn carry_what_stands(
    mut owed: ResMut<TakeAlong>,
    heightmap: Option<Res<FinishedHeightMap>>,
    source: Option<Res<HeightMapSource>>,
    mut record: ResMut<LiveRoomRecord>,
    mut signals: ResMut<RoomWriteSignals>,
) {
    let (Some(waiting), Some(ground)) = (&owed.0, heightmap) else {
        return;
    };
    if record.is_changed() && terrain_source_key(&record.0) != waiting.to {
        owed.0 = None;
        return;
    }
    if !ground.is_changed() || source.is_none_or(|source| source.0 != waiting.to) {
        return;
    }
    let Some(Owed { before, .. }) = owed.0.take() else {
        return;
    };
    let mut next = record.0.clone();
    if ride(&mut next, &before, &ground.0) > 0 {
        // Part of the shaping it belongs to: no step to undo of its own.
        signals.derived = true;
        record.0 = next;
    }
}

/// Lift or lower everything of `record` that stands on `before` at a height
/// of its own to `after`. How many things that were.
fn ride(record: &mut RoomRecord, before: &HeightMap, after: &HeightMap) -> usize {
    let generators = &record.generators;
    let mut moved = 0;
    for placement in &mut record.placements {
        let Some((transform, item, size)) = own_height(placement, generators) else {
            continue;
        };
        let [x, y, z] = transform.translation.0;
        let was = ground_height(before, x, z);
        let by = ground_height(after, x, z) - was;
        if by.abs() < 0.005 || !stands(item, transform, size, y - was) {
            continue;
        }
        transform.translation = Fp3([x, y + by, z]).on_wire();
        moved += 1;
    }
    moved
}

/// The place, the item and the size of a placement that keeps a height of
/// its own. None for what is ground or water, nor for a seeded jetty, whose
/// height is the water's.
fn own_height<'a>(
    placement: &'a mut Placement,
    generators: &'a std::collections::HashMap<String, Generator>,
) -> Option<(&'a mut TransformData, &'a Generator, f32)> {
    let (generator_ref, transform, size) = match placement {
        Placement::Absolute {
            generator_ref,
            transform,
            snap_to_terrain: false,
            size,
            ..
        } => (generator_ref, transform, size.0),
        Placement::Grid {
            generator_ref,
            transform,
            snap_to_terrain: false,
            ..
        }
        | Placement::Instances {
            generator_ref,
            transform,
            snap_to_terrain: false,
            ..
        } => (generator_ref, transform, 1.0),
        _ => return None,
    };
    let item = generators.get(generator_ref.as_str())?;
    let ground = matches!(
        item.kind,
        GeneratorKind::Terrain(_) | GeneratorKind::Water { .. } | GeneratorKind::RoadNetwork(_)
    );
    let jetty = generator_ref == crate::world_builder::compile::scatter::JETTY;
    (!ground && !jetty).then_some((transform, item, size))
}

/// Whether `item`, `over` the ground (m), stands on it. What cannot be
/// measured - a grown tree - is taken to stand on its own origin.
fn stands(item: &Generator, transform: &TransformData, size: f32, over: f32) -> bool {
    let tall = size * transform.scale.0[1].abs().max(0.01);
    let (foot, head) = crate::catalogue::items::measure::tree_bounds(item)
        .map_or((0.0, 0.0), |bounds| {
            (bounds.min.y * tall, bounds.max.y * tall)
        });
    over + foot <= STANDS && over + head >= -STANDS
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pds::PlacementSize;

    fn thing(name: &str, at: [f32; 3], snap: bool) -> Placement {
        Placement::Absolute {
            generator_ref: name.into(),
            transform: TransformData {
                translation: Fp3(at),
                ..Default::default()
            },
            snap_to_terrain: snap,
            avoid_water: false,
            avoid_water_clearance: crate::pds::Fp(0.0),
            size: PlacementSize(1.0),
            seed: None,
            params: Default::default(),
        }
    }

    fn height_of(placement: &Placement) -> f32 {
        match placement {
            Placement::Absolute { transform, .. } => transform.translation.0[1],
            _ => unreachable!(),
        }
    }

    /// A world of flat ground 3 m up, and one with a hill of 10 m on its
    /// east side.
    fn grounds() -> (HeightMap, HeightMap) {
        let mut before = HeightMap::new(65, 65, 2.0);
        before.data_mut().fill(3.0);
        let mut after = before.clone();
        for z in 0..65 {
            for x in 40..65 {
                after.set(x, z, 13.0);
            }
        }
        (before, after)
    }

    #[test]
    fn what_stands_there_at_its_own_height_rides_and_nothing_else_does() {
        let mut record = RoomRecord::default_for_did("did:plc:along");
        record.placements.clear();
        record
            .generators
            .insert("block".into(), Generator::default_cuboid());
        record.placements = vec![
            thing("block", [40.0, 3.5, 0.0], false),
            thing("block", [40.0, 0.2, 0.0], true),
            thing("block", [40.0, 30.0, 0.0], false),
            thing("block", [-40.0, 3.5, 0.0], false),
            thing("nothing", [40.0, 3.5, 0.0], false),
        ];
        let (before, after) = grounds();
        assert_eq!(ride(&mut record, &before, &after), 1);
        let heights: Vec<f32> = record.placements.iter().map(height_of).collect();
        assert_eq!(heights, [13.5, 0.2, 30.0, 3.5, 3.5]);
    }

    /// The edit says what is owed, the landing of its ground settles it once;
    /// an edit taken back before that owes nothing.
    #[test]
    fn the_ride_waits_for_its_ground_and_is_part_of_the_edit() {
        use crate::pds::{LandShapeKind, ShapedPiece};
        let mut plain = RoomRecord::default_for_did("did:plc:along");
        plain
            .generators
            .insert("block".into(), Generator::default_cuboid());
        plain
            .placements
            .push(thing("block", [40.0, 3.5, 0.0], false));
        let last = plain.placements.len() - 1;
        let mut shaped = plain.clone();
        crate::editor_gizmo::shaping::shapes::add(
            &mut shaped,
            ShapedPiece::new(LandShapeKind::Hill, [[40.0, 0.0]]),
        )
        .expect("a hill");
        let (before, after) = grounds();

        let run = |back: bool| {
            let mut app = App::new();
            let mut owed = TakeAlong::default();
            owed.owe(&before, &plain, &shaped);
            app.insert_resource(owed)
                .init_resource::<RoomWriteSignals>()
                .insert_resource(LiveRoomRecord(shaped.clone()))
                .insert_resource(FinishedHeightMap(before.clone(), None))
                .insert_resource(HeightMapSource(terrain_source_key(&plain)))
                .add_systems(Update, carry_what_stands);
            app.update();
            let height =
                |app: &App| height_of(&app.world().resource::<LiveRoomRecord>().0.placements[last]);
            assert_eq!(height(&app), 3.5, "the new ground is not here yet");
            if back {
                app.world_mut().resource_mut::<LiveRoomRecord>().0 = plain.clone();
                app.update();
                app.world_mut().resource_mut::<LiveRoomRecord>().0 = shaped.clone();
            }
            app.insert_resource(FinishedHeightMap(after.clone(), None))
                .insert_resource(HeightMapSource(terrain_source_key(&shaped)));
            app.update();
            app.update();
            let derived = app.world().resource::<RoomWriteSignals>().derived;
            (height(&app), derived)
        };
        assert_eq!(run(false), (13.5, true));
        assert_eq!(run(true), (3.5, false), "taken back: nothing is owed");
    }
}
