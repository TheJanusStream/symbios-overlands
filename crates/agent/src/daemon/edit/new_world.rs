//! `agent world roll` and `agent world use` (#2119): the window for new
//! worlds in words, through the window's own rolls and its own way in
//! ([`crate::ui::new_world`]).
//!
//! A roll changes nothing. A world used is made beside the frames and lands
//! some moments after the answer, as one step of the world's undo history,
//! unsaved until `agent save`; how it ended arrives as the `world_loaded` or
//! `world_load_failed` event a load ends with, by the world's name.

use bevy::prelude::*;
use serde_json::{Value, json};

use crate::seeded::Blueprint;
use crate::state::CurrentRoomDid;
use crate::ui::new_world::{NewWorld, typed};
use crate::worlds::Sketch;

use super::super::observe::EventSink;

fn read(recipe: &str) -> Result<Blueprint, String> {
    Blueprint::read(recipe).map_err(|why| {
        format!("{recipe:?} is no recipe of a world: {why}; `agent world roll` gives some")
    })
}

fn describe(blueprint: &Blueprint, sketch: &Sketch) -> Value {
    json!({
        "recipe": blueprint.line(),
        "name": sketch.name,
        "what": sketch.words,
        "holds": sketch.holds,
    })
}

/// `agent world roll [--like <recipe>] [--keep land-kind,style]`.
pub(super) fn roll(
    world: &mut World,
    like: Option<&str>,
    keep: &[String],
) -> Result<Value, String> {
    let live = super::room_for_edit(world)?;
    let like = like.map(read).transpose()?;
    let did = world.resource::<CurrentRoomDid>().0.clone();
    let now = world.resource::<Time>().elapsed_secs_f64();
    let rolled = typed::rolled(like, &live, &did, keep, now)?;
    let worlds: Vec<Value> = rolled
        .iter()
        .map(|(blueprint, sketch)| describe(blueprint, sketch))
        .collect();
    Ok(json!({ "worlds": worlds, "next": "agent world use <recipe>" }))
}

/// `agent world use <recipe> [--leave-mine]`.
pub(super) fn have(world: &mut World, recipe: &str, keeps_own: bool) -> Result<Value, String> {
    super::own_room(world)?;
    let blueprint = read(recipe)?;
    if super::stash::loading(world) || world.resource::<NewWorld>().is_making() {
        return Err("a world is on its way already - wait for it to land".to_owned());
    }
    let sketch = typed::said(blueprint);
    let mut answer = describe(&blueprint, &sketch);
    let seq = world.resource::<EventSink>().0.last_seq();
    if let Some(answer) = answer.as_object_mut() {
        answer.insert("loading".into(), json!(sketch.name));
        answer.insert("events_seq".into(), json!(seq));
        answer.insert("unsaved_until".into(), json!("agent save"));
    }
    let mut state = world.resource_mut::<NewWorld>();
    state.have(blueprint, sketch.name, keeps_own);
    Ok(answer)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_no_recipe_says_where_to_get_one() {
        let why = read("land=nowhere").expect_err("no such land");
        assert!(why.contains("agent world roll"), "{why}");
        assert_eq!(read("7").map(|one| one.seed()), Ok(7));
    }
}
