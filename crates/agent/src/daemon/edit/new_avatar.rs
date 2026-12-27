//! `agent avatar roll` and `agent avatar use` (#2121): the window for new
//! avatars in words, through the window's own rolls and its own way of putting
//! one on ([`crate::ui::new_avatar`]).
//!
//! A roll changes nothing. An avatar used is worn when the answer comes, as
//! one step of the avatar's undo history, unsaved until `agent save avatar`.
//! Both work in any world: the avatar is the agent's own wherever it is.

use bevy::prelude::*;
use serde_json::{Value, json};

use crate::pds::AvatarRecord;
use crate::seeded::AvatarRecipe;
use crate::state::LiveAvatarRecord;
use crate::ui::new_avatar::{NewAvatar, typed};

fn read(recipe: &str) -> Result<AvatarRecipe, String> {
    AvatarRecipe::read(recipe).map_err(|why| {
        format!("{recipe:?} is no recipe of an avatar: {why}; `agent avatar roll` gives some")
    })
}

fn describe(recipe: &AvatarRecipe) -> Value {
    let words = typed::said(recipe);
    json!({
        "recipe": recipe.line(),
        "name": words.name,
        "what": words.says,
        "moves": words.moves,
    })
}

/// What the agent wears, and whose it is.
fn worn(world: &World) -> Result<(AvatarRecord, String), String> {
    super::in_world(world)?;
    let live = world.get_resource::<LiveAvatarRecord>();
    let session = world.get_resource::<super::AtprotoSession>();
    match (live, session) {
        (Some(live), Some(session)) => Ok((live.0.clone(), session.did.clone())),
        _ => Err("the agent has no avatar yet".to_owned()),
    }
}

/// `agent avatar roll [--like <recipe>] [--keep kind,hair]`.
pub(super) fn roll(
    world: &mut World,
    like: Option<&str>,
    keep: &[String],
) -> Result<Value, String> {
    let (live, did) = worn(world)?;
    let like = like.map(read).transpose()?;
    let now = world.resource::<Time>().elapsed_secs_f64();
    let mut state = world.resource_mut::<NewAvatar>();
    let rolled = state.rolled(like, &live, &did, keep, now)?;
    let avatars: Vec<Value> = rolled.iter().map(describe).collect();
    Ok(json!({ "avatars": avatars, "next": "agent avatar use <recipe>" }))
}

/// `agent avatar use <recipe> [--leave-mine]`.
pub(super) fn have(world: &mut World, recipe: &str, keeps_own: bool) -> Result<Value, String> {
    let (live, did) = worn(world)?;
    let recipe = read(recipe)?;
    let mut state = world.resource_mut::<NewAvatar>();
    let mut own = state.own_things(&live, &did);
    let record = state.dressed(recipe, &live, &did, keeps_own);
    // A craft wears nothing, and a person has no place for a craft's parts.
    if record.body.visuals().is_some() != live.body.visuals().is_some() || !keeps_own {
        own = 0;
    }
    let mut answer = describe(&recipe);
    let label = format!("wear {}", answer["name"].as_str().unwrap_or("another"));
    let changed = super::write_avatar(world, record, label)?;
    if let Some(answer) = answer.as_object_mut() {
        answer.insert("changed".into(), json!(changed));
        answer.insert("own_things_kept".into(), json!(own));
        answer.insert("unsaved_until".into(), json!("agent save avatar"));
    }
    Ok(answer)
}

#[cfg(test)]
mod tests {
    use super::super::harness::{AGENT, app_in};
    use super::super::{EditRequest, answer};
    use super::*;

    /// A roll tells of nine and changes nothing; one of them used is worn when
    /// the answer comes, and what the agent wears is where the next roll goes
    /// out from.
    #[test]
    fn one_of_a_roll_is_worn_when_the_answer_comes() {
        let (mut app, _) = app_in(AGENT);
        app.init_resource::<NewAvatar>().init_resource::<Time>();
        let worn = |app: &App| app.world().resource::<LiveAvatarRecord>().0.clone();
        let before = worn(&app);
        let roll = |keep: &[&str]| EditRequest::AvatarRoll {
            like: None,
            keep: keep.iter().map(|word| (*word).to_owned()).collect(),
        };
        let told = answer(app.world_mut(), roll(&[])).expect("it rolls");
        let told = told["avatars"].as_array().expect("a list").clone();
        assert_eq!(told.len(), 9);
        assert_eq!(worn(&app), before);
        let recipe = told[0]["recipe"].as_str().expect("a recipe").to_owned();
        let used = EditRequest::AvatarUse {
            recipe: recipe.clone(),
            leave_mine: false,
        };
        let used = answer(app.world_mut(), used).expect("it is worn");
        assert_eq!(used["name"], told[0]["name"]);
        let made = AvatarRecipe::read(&recipe).expect("its own recipe");
        assert_eq!(worn(&app), crate::vehicles::avatar_for_recipe(&made));
        let kept = answer(app.world_mut(), roll(&["kind"])).expect("it rolls again");
        for one in kept["avatars"].as_array().expect("a list") {
            let recipe = one["recipe"].as_str().expect("a recipe");
            let recipe = AvatarRecipe::read(recipe).expect("a recipe");
            assert_eq!(recipe.kind, made.kind);
        }
        let odd = answer(app.world_mut(), roll(&["moustache"])).expect_err("no such line");
        assert!(odd.contains("kind"), "{odd}");
    }

    #[test]
    fn what_is_no_recipe_says_where_to_get_one() {
        let why = read("kind=person").expect_err("no seed");
        assert!(why.contains("agent avatar roll"), "{why}");
        assert_eq!(read("7").map(|one| one.seed), Ok(7));
    }
}
