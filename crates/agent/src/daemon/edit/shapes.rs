//! `shape`: the ground of the agent's own world, shaped by hand as a person
//! does it with the World Editor's tools ([`crate::editor_gizmo::shaping`]),
//! through the same functions.

use bevy::prelude::*;
use serde_json::{Value, json};

use super::super::hundredths;
use crate::control::protocol::{ShapeNumbers, ShapeRequest};
use crate::editor_gizmo::shaping::shapes;
use crate::pds::{Fp, LandShape, LandShapeKind, RoomRecord, ShapedPiece};
use crate::state::LiveRoomRecord;
use crate::terrain::{FinishedHeightMap, TakeAlong};

/// Answer one `shape` command.
pub(super) fn answer(world: &mut World, request: ShapeRequest) -> Result<Value, String> {
    match request {
        ShapeRequest::List => list(world),
        ShapeRequest::Add {
            kind,
            points,
            numbers,
            leave,
        } => {
            let kind = LandShapeKind::of_word(&kind).ok_or_else(|| {
                let words: Vec<_> = LandShapeKind::ALL.map(LandShapeKind::word).into();
                format!("no shape is called {kind:?}: one of {}", words.join(", "))
            })?;
            let mut piece = ShapedPiece::new(kind, points);
            write_numbers(&mut piece, &numbers)?;
            let mut record = super::room_for_edit(world)?;
            let index = shapes::add(&mut record, piece)?;
            let label = named(&record, index, "adding");
            write(world, record, label, leave)?;
            Ok(json!({ "shape": one(&live(world).0, index) }))
        }
        ShapeRequest::Move {
            index,
            to,
            points,
            numbers,
            leave,
        } => {
            if to.is_none() && points.is_none() && numbers == ShapeNumbers::default() {
                return Err("say what to change: --to, --points or one of its numbers".to_owned());
            }
            let mut record = super::room_for_edit(world)?;
            let mut read = Ok(());
            shapes::change(&mut record, index, |piece| {
                if let Some(to) = to {
                    let from = piece.middle();
                    piece.move_by([to[0] - from[0], to[1] - from[1]]);
                }
                if let Some(points) = points {
                    // Its crags stay where they were while its line is drawn
                    // elsewhere, as they do under a hand.
                    piece.go_through(&points);
                }
                read = write_numbers(piece, &numbers);
            })?;
            read?;
            let label = named(&record, index, "changing");
            write(world, record, label, leave)?;
            Ok(json!({ "shape": one(&live(world).0, index) }))
        }
        ShapeRequest::Remove { index, leave } => {
            let mut record = super::room_for_edit(world)?;
            let label = named(&record, index, "removal");
            shapes::remove(&mut record, index)?;
            write(world, record, label, leave)?;
            Ok(json!({ "removed": index, "shapes": shapes::shapes(&live(world).0).len() }))
        }
    }
}

fn live(world: &World) -> &LiveRoomRecord {
    world.resource::<LiveRoomRecord>()
}

/// What the undo history calls doing `what` to the shape `index`.
fn named(record: &RoomRecord, index: usize, what: &str) -> String {
    let name = shapes::piece(record, index).map_or("a shape", shapes::name);
    format!("{what} of {}", name.to_lowercase())
}

fn write_numbers(piece: &mut ShapedPiece, numbers: &ShapeNumbers) -> Result<(), String> {
    for (field, number) in [
        (&mut piece.width, numbers.width),
        (&mut piece.sides, numbers.sides),
        (&mut piece.height, numbers.height),
        (&mut piece.weathered, numbers.weathered),
    ] {
        if let Some(number) = number {
            if !number.is_finite() {
                return Err("a number is not one".to_owned());
            }
            *field = Fp(number);
        }
    }
    if let Some(seed) = numbers.seed {
        piece.seed = seed;
    }
    Ok(())
}

/// Write the shaped world, and have what stands there ride along unless it
/// is to be left.
fn write(world: &mut World, record: RoomRecord, label: String, leave: bool) -> Result<(), String> {
    let before = live(world).0.clone();
    if !super::write_room(world, record, label)? || leave {
        return Ok(());
    }
    let after = live(world).0.clone();
    world.try_resource_scope(|world, mut along: Mut<TakeAlong>| {
        if let Some(ground) = world.get_resource::<FinishedHeightMap>() {
            along.owe(&ground.0, &before, &after);
        }
    });
    Ok(())
}

fn list(world: &World) -> Result<Value, String> {
    let record = super::room_for_edit(world)?;
    let rows: Vec<Value> = (0..shapes::shapes(&record).len())
        .map(|index| one(&record, index))
        .collect();
    Ok(json!({ "shapes": rows }))
}

fn one(record: &RoomRecord, index: usize) -> Value {
    match shapes::shapes(record).get(index) {
        Some(LandShape::Piece(piece)) => {
            let round = |p: [f32; 2]| p.map(hundredths);
            let points: Vec<_> = piece.points.iter().map(|p| round(p.0)).collect();
            json!({
                "index": index,
                "kind": piece.kind.word(),
                "middle": round(piece.middle()),
                "points": points,
                "width_m": hundredths(piece.width.0),
                "sides_m": hundredths(piece.sides.0),
                "height_m": (piece.kind != LandShapeKind::Ramp)
                    .then(|| hundredths(piece.height.0)),
                "weathered": hundredths(piece.weathered.0),
                "seed": piece.seed,
            })
        }
        Some(LandShape::Newer(value)) => json!({
            "index": index,
            "kind": value.get("kind"),
            "note": "from a newer version of the game: kept, and not drawn here",
        }),
        None => Value::Null,
    }
}

#[cfg(test)]
mod tests {
    use super::super::harness;
    use super::*;

    fn written(app: &App) -> Value {
        serde_json::to_value(&live(app.world()).0).expect("a record is written")
    }

    fn add(app: &mut App, kind: &str, points: Vec<[f32; 2]>) -> Result<Value, String> {
        answer(
            app.world_mut(),
            ShapeRequest::Add {
                kind: kind.into(),
                points,
                numbers: ShapeNumbers {
                    height: Some(12.0),
                    ..Default::default()
                },
                leave: false,
            },
        )
    }

    /// Added, listed, moved and removed, each one step to undo, and the
    /// record as it was at the end.
    #[test]
    fn an_agent_shapes_its_ground() {
        let (mut app, _) = harness::app_in(harness::AGENT);
        app.update();
        let before = written(&app);
        let hill = add(&mut app, "hill", vec![[40.0, -10.0], [60.0, -10.0]]).expect("a ridge");
        // After the seeded land's own.
        let index = shapes::shapes(&live(app.world()).0).len() - 1;
        assert_eq!(hill["shape"]["index"], index);
        assert_eq!(hill["shape"]["height_m"], 12.0);
        app.update();
        answer(
            app.world_mut(),
            ShapeRequest::Move {
                index,
                to: Some([0.0, 0.0]),
                points: None,
                numbers: ShapeNumbers {
                    weathered: Some(0.25),
                    ..Default::default()
                },
                leave: true,
            },
        )
        .expect("moved");
        app.update();
        let rows = answer(app.world_mut(), ShapeRequest::List).expect("listed");
        assert_eq!(
            rows["shapes"][index]["points"],
            json!([[-10.0, 0.0], [10.0, 0.0]])
        );
        assert_eq!(rows["shapes"][index]["weathered"], 0.25);
        let undone = super::super::answer(
            app.world_mut(),
            crate::control::protocol::EditRequest::Undo(crate::control::protocol::EditRecord::Room),
        );
        assert!(undone.is_ok(), "{undone:?}");
        app.update();
        let rows = answer(app.world_mut(), ShapeRequest::List).expect("listed");
        assert_eq!(rows["shapes"][index]["middle"], json!([50.0, -10.0]));
        answer(
            app.world_mut(),
            ShapeRequest::Remove {
                index,
                leave: false,
            },
        )
        .expect("removed");
        assert_eq!(written(&app), before);
    }

    #[test]
    fn what_is_no_shape_is_refused_in_words() {
        let (mut app, _) = harness::app_in(harness::AGENT);
        app.update();
        let before = written(&app);
        let why = add(&mut app, "volcano", vec![[0.0, 0.0]]).unwrap_err();
        assert!(why.contains("hill, level, river"), "{why}");
        assert!(add(&mut app, "river", vec![[0.0, 0.0]]).is_err());
        let nothing = ShapeRequest::Move {
            index: 0,
            to: None,
            points: None,
            numbers: ShapeNumbers::default(),
            leave: false,
        };
        assert!(answer(app.world_mut(), nothing).is_err());
        assert_eq!(written(&app), before);
    }
}
