//! From a world picked to a world walked through, and back.
//!
//! The world is built beside the frames, with what its owner placed
//! themselves laid into it, and then replaces theirs by the path a world
//! loaded from the inventory takes: one undo step, unsaved. Once its ground
//! stands they are set down where it is entered. Undo brings the world there
//! was before the first walk back whole, and them to where they stood.

use bevy::prelude::*;
use bevy::tasks::{AsyncComputeTaskPool, Task};

use super::NewWorld;
use crate::pds::{Kept, RoomRecord};
use crate::player::{PlayerMove, PlayerMoveRequest};
use crate::seeded::Blueprint;
use crate::state::{CurrentRoomDid, LiveRoomRecord, LocalPlayer};
use crate::terrain::{FinishedHeightMap, HeightMapSource, heightmap_is_current};
use crate::ui::room::RoomEditorState;
use crate::ui::undo::PendingUndoLabels;

/// What the window or its bar asked for.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Ask {
    /// Make this world the one they stand in: to look round in, or for good.
    Walk {
        blueprint: Blueprint,
        name: String,
        for_good: bool,
    },
    /// Have the world back that was there before.
    Undo,
}

/// A world being made.
struct Making {
    task: Task<(RoomRecord, (usize, usize))>,
    did: String,
    blueprint: Blueprint,
    name: String,
    for_good: bool,
    /// What there was before, to go back to.
    before: Before,
}

/// The world there was, and where its owner stood in it.
#[derive(Clone)]
struct Before {
    record: Box<RoomRecord>,
    stood: Option<Transform>,
    /// What of it was theirs, if it came along.
    kept: Option<Kept>,
}

/// The world that is walked through.
struct Trying {
    blueprint: Blueprint,
    name: String,
    before: Before,
}

#[derive(Default)]
pub(super) struct Walking {
    making: Option<Making>,
    trying: Option<Trying>,
    /// Where the visitor is set down once the ground is the world's.
    to: Option<PlayerMove>,
}

impl Walking {
    /// The name of the world being made, while one is.
    pub fn making(&self) -> Option<&str> {
        self.making.as_ref().map(|making| making.name.as_str())
    }

    /// The name of the world that is walked through.
    pub fn trying(&self) -> Option<&str> {
        self.trying.as_ref().map(|trying| trying.name.as_str())
    }

    /// It is theirs from now on: there is no way back but the editor's undo.
    pub fn keep(&mut self) {
        self.trying = None;
    }
}

/// Follow the world its owner stands in: what it was made from and what in
/// it is theirs, for the window; and forget the walk once it is not the world
/// walked through any more - an undo in the editor, or a journey.
pub fn follow_new_world(
    mut state: ResMut<NewWorld>,
    live: Option<Res<LiveRoomRecord>>,
    room_did: Option<Res<CurrentRoomDid>>,
    panels: Option<Res<crate::ui::toolbar::UiPanels>>,
    mut read: Local<Option<bevy::ecs::change_detection::Tick>>,
) {
    let wanted = panels.is_some_and(|panels| panels.new_world) || state.walk.trying.is_some();
    let Some(live) = live.filter(|_| wanted) else {
        return;
    };
    let moved = room_did.as_ref().is_some_and(|did| did.is_changed());
    if *read == Some(live.last_changed()) && !moved {
        return;
    }
    *read = Some(live.last_changed());
    let did = room_did.as_deref().map_or("", |did| did.0.as_str());
    let here = super::Here::of(&live.0, did);
    let blueprint = here.blueprint;
    state.here = here;
    let walked = state.walk.trying.as_ref().map(|trying| trying.blueprint);
    if walked.is_some() && walked != blueprint {
        state.walk.trying = None;
        state.walk.to = None;
    }
}

/// Begin what was asked for, land what is made, and set its owner down in it
/// once the ground is there.
#[allow(clippy::too_many_arguments)]
pub fn land_new_world(
    mut commands: Commands,
    mut state: ResMut<NewWorld>,
    session: Option<Res<bevy_symbios_multiuser::auth::AtprotoSession>>,
    room_did: Option<Res<CurrentRoomDid>>,
    mut live: Option<ResMut<LiveRoomRecord>>,
    mut editor: Option<ResMut<RoomEditorState>>,
    mut undo_labels: ResMut<PendingUndoLabels>,
    mut toasts: ResMut<crate::notify::Toasts>,
    mut ended: Option<ResMut<crate::ui::inventory::WorldLoadsEnded>>,
    mut moves: ResMut<PlayerMoveRequest>,
    (ground, ground_of): (Option<Res<FinishedHeightMap>>, Option<Res<HeightMapSource>>),
    bodies: Query<&Transform, With<LocalPlayer>>,
    time: Res<Time>,
) {
    let at_rest = state.asked.is_none() && state.walk.making.is_none() && state.walk.to.is_none();
    // Read first: a `&mut` taken with nothing to do still stamps (#1338).
    if at_rest {
        return;
    }
    let now = time.elapsed_secs_f64();
    let state = &mut *state;
    let here = room_did.as_deref().map(|did| did.0.as_str());
    let own_did = session.as_deref().map(|session| session.did.as_str());

    match state.asked.take() {
        Some(Ask::Walk {
            blueprint,
            name,
            for_good,
        }) if state.walk.making.is_none() => {
            if let (Some(did), true, Some(live)) = (own_did, own_did == here, live.as_deref()) {
                let current = heightmap_is_current(&live.0, ground_of.as_deref());
                let ground = ground.as_deref().filter(|_| current);
                let body = bodies.iter().next();
                let before = before(&mut state.walk, &live.0, ground, body, state.keeps_own);
                let task = begin(blueprint, did.to_owned(), before.kept.clone());
                state.walk.making = Some(Making {
                    task,
                    did: did.to_owned(),
                    blueprint,
                    name,
                    for_good,
                    before,
                });
            }
        }
        Some(Ask::Undo) => {
            if let Some(trying) = state.walk.trying.take() {
                let landed = crate::ui::inventory::world::land_loaded_world(
                    "the world from before",
                    own_did.unwrap_or_default(),
                    Ok(*trying.before.record),
                    here,
                    live.as_mut().map(|live| live.reborrow()),
                    editor.as_mut().map(|editor| editor.reborrow()),
                    &mut undo_labels,
                );
                state.walk.to = trying.before.stood.map(|stood| PlayerMove::StandAgain {
                    at: stood.translation,
                    turned: stood.rotation,
                });
                match landed {
                    Ok(()) => toasts.info("Your world from before is back.", now),
                    Err(why) => toasts.error(format!("Couldn't bring it back - {why}."), now),
                }
            }
        }
        _ => {}
    }

    let made = state.walk.making.as_mut().and_then(|making| {
        futures_lite::future::block_on(futures_lite::future::poll_once(&mut making.task))
    });
    if let Some((world, left_out)) = made
        && let Some(making) = state.walk.making.take()
    {
        let landed = crate::ui::inventory::world::land_loaded_world(
            &making.name,
            &making.did,
            Ok(world),
            here,
            live.as_mut().map(|live| live.reborrow()),
            editor.as_mut().map(|editor| editor.reborrow()),
            &mut undo_labels,
        );
        if let Some(ended) = &mut ended {
            ended.0.push((making.name.clone(), landed.clone()));
        }
        match landed {
            Ok(()) => {
                if left_out != (0, 0) {
                    toasts.warn(no_room_for(left_out), now);
                }
                commands.insert_resource(crate::world_builder::RebuildAnnounce {
                    what: if making.for_good {
                        format!("{} is yours now, not saved yet", making.name)
                    } else {
                        making.name.clone()
                    },
                    since_secs: now,
                });
                state.walk.to = Some(PlayerMove::Arrive);
                state.walk.trying = (!making.for_good).then_some(Trying {
                    blueprint: making.blueprint,
                    name: making.name,
                    before: making.before,
                });
            }
            Err(why) => toasts.error(format!("Couldn't make that world - {why}."), now),
        }
        return;
    }

    // The ground of the world follows its record some frames behind.
    let stands = live.as_deref().is_some_and(|live| {
        ground.is_some() && heightmap_is_current(&live.0, ground_of.as_deref())
    });
    if own_did != here {
        state.walk.to = None;
    } else if stands && let Some(to) = state.walk.to.take() {
        moves.request(to);
    }
}

/// The world to go back to: the one that is there, or on a walk from one
/// world into the next the one there was before the first. What is its
/// owner's comes along from walk to walk, with what they placed on the way.
fn before(
    walk: &mut Walking,
    live: &RoomRecord,
    ground: Option<&FinishedHeightMap>,
    body: Option<&Transform>,
    keeps_own: bool,
) -> Before {
    let high = |[x, z]: [f32; 2]| match ground {
        Some(ground) => ground.world_height_at(x, z),
        None => crate::worlds::heights(live, &[[x, z]])[0],
    };
    let Some(trying) = &walk.trying else {
        return Before {
            record: Box::new(live.clone()),
            stood: body.copied(),
            kept: keeps_own.then(|| Kept::of(live, high)),
        };
    };
    let mut before = trying.before.clone();
    // What came along is in the world they are in; what did not is in the
    // first one still.
    let along = before.kept.is_some();
    before.kept = keeps_own.then(|| {
        let newer = Kept::of(live, high);
        if along {
            newer
        } else {
            let first = &before.record;
            let over = |at: [f32; 2]| crate::worlds::heights(first, &[at])[0];
            Kept::of(first, over).and(newer)
        }
    });
    before
}

fn begin(
    blueprint: Blueprint,
    did: String,
    kept: Option<Kept>,
) -> Task<(RoomRecord, (usize, usize))> {
    AsyncComputeTaskPool::get().spawn(async move {
        let mut pace = crate::pace::Pace::gently(&Default::default()).with(crate::offload::offload);
        let mut world = crate::worlds::build_in_steps(blueprint, &did, &mut pace).await;
        pace.rest().await;
        let left_out = kept.map_or((0, 0), |kept| kept.lay(&mut world, crate::worlds::heights));
        pace.rest().await;
        // Held as every peer holds it, off the frame, as a loaded one is.
        crate::ui::room::settle_edit(&mut world);
        (world, left_out)
    })
}

/// What of the owner's did not fit into the world made.
fn no_room_for((things, shapes): (usize, usize)) -> String {
    format!(
        "There was no room for {} of yours - Undo brings them back.",
        said(things, shapes)
    )
}

/// `3 things and 1 shape`: what of a world is its owner's.
pub(super) fn said(things: usize, shapes: usize) -> String {
    let count = |n: usize, one: &str, many: &str| {
        (n > 0).then(|| format!("{n} {}", crate::text::plural(n, one, many)))
    };
    let parts = [
        count(things, "thing", "things"),
        count(shapes, "shape of the ground", "shapes of the ground"),
    ];
    parts
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(" and ")
}
