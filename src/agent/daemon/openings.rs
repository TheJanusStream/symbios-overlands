//! The openings of a world for the agent (#2101): each half's name, where it
//! leads, whether the other side answers, and where it stands - and what
//! openings another world has, for joining one to them.
//!
//! The command only reads. `through` (#2113) goes through one of them, and
//! asks here first whether that can come to anything ([`to_go_through`]).

use bevy::prelude::*;
use serde_json::{Value, json};

use super::{hundredths, hundredths3};
use crate::crossing::Opening;
use crate::crossing::door::{Gate, Verdict, Why, fits, why_not};
use crate::crossing::frame::{Frame, Reach};
use crate::crossing::over_there::OverThere;
use crate::pds::{PlacedHalf, half_named, halves_of};
use crate::state::{CurrentRoomDid, LiveRoomRecord};
use avian3d::prelude::ColliderDisabled;

/// Answer `openings`: of the world the agent is in, or of the world `of`.
///
/// What another world has is asked of it, so the first answer may say
/// `asking`: the same command a moment later has it.
pub(super) fn answer(world: &mut World, of: Option<String>) -> Result<Value, String> {
    let here = world
        .get_resource::<CurrentRoomDid>()
        .ok_or("the agent is in no world yet")?
        .0
        .clone();
    let there = world
        .get_resource::<OverThere>()
        .cloned()
        .ok_or("the agent is in no world yet")?;
    match of.filter(|did| *did != here) {
        Some(did) => Ok(elsewhere(&there, &did)),
        None => here_and_now(world, &here, &there),
    }
}

/// The openings of the world `did`, off its saved record.
fn elsewhere(there: &OverThere, did: &str) -> Value {
    match there.look(did) {
        None => json!({ "world": did, "asking": true }),
        Some(Err(why)) => json!({ "world": did, "asking": false, "why": why.words() }),
        Some(Ok(halves)) => json!({
            "world": did,
            "asking": false,
            "openings": halves.iter().enumerate().map(|(at, placed)| json!({
                "name": placed.half.name,
                "counts": counts(&halves, at),
                "leads_to": leads_to(&placed.target_did, &placed.half.to),
                "shut": placed.half.shut,
                "position": hundredths3(Vec3::from_array(placed.at)),
                "size": placed.size.map(hundredths),
            })).collect::<Vec<_>>(),
        }),
    }
}

/// Whether people arrive at the half `at` of `halves`: it has a name, and is
/// the first that has it.
fn counts(halves: &[PlacedHalf], at: usize) -> bool {
    let name = &halves[at].half.name;
    !name.is_empty()
        && halves
            .iter()
            .position(|placed| placed.half.name == *name)
            .is_some_and(|first| first == at)
}

fn leads_to(did: &str, to: &str) -> Value {
    if did.is_empty() {
        return Value::Null;
    }
    // No opening named: one way, onto a spot.
    json!({ "world": did, "opening": (!to.is_empty()).then_some(to) })
}

fn here_and_now(world: &mut World, here: &str, there: &OverThere) -> Result<Value, String> {
    let record = &world
        .get_resource::<LiveRoomRecord>()
        .ok_or("the agent is in no world yet")?
        .0;
    let halves = halves_of(record);
    let items: Vec<Option<String>> = record
        .placements
        .iter()
        .map(|placement| placement.generator_ref().map(str::to_owned))
        .collect();
    let mut asking = false;
    let mut standing: Vec<(&Opening, &Gate, &GlobalTransform, bool)> = Vec::new();
    let mut query = world.query::<(&Opening, &Gate, &GlobalTransform, Has<ColliderDisabled>)>();
    standing.extend(query.iter(world));
    standing.sort_by(|(a, ..), (b, ..)| a.key.cmp(&b.key));
    let openings: Vec<Value> = standing
        .into_iter()
        .map(|(opening, gate, at, hidden)| {
            let half = &opening.half;
            let far = far_word(opening, here, &halves, there);
            asking |= far.is_none();
            // The body's own reasons - it is too wide, there is unsaved work -
            // where the two sides have none.
            let why = far.flatten().or(match gate.verdict {
                Verdict::Shut(why) => Some(why),
                _ => None,
            });
            let frame = Frame::of(at, opening.size);
            json!({
                "name": half.name,
                "item": items.get(opening.key.0).cloned().flatten(),
                "placement": opening.key.0,
                "path": opening.key.1,
                "counts": opening.arrives && halves.iter().position(|placed| {
                    (placed.placement, &placed.path) == (opening.key.0, &opening.key.1)
                }).is_some_and(|at| counts(&halves, at)),
                "leads_to": leads_to(&opening.target_did, &half.to),
                // Null while the other side is being asked.
                "open": far.map(|_| {
                    why.is_none() && !hidden && !opening.target_did.is_empty()
                }),
                // A game's rule hides it: nobody goes in till one shows it.
                "hidden": hidden,
                "why": why.map(Why::words),
                "position": hundredths3(at.translation()),
                "size": frame.as_ref().map(|frame| hundredths3(frame.size)),
                // Into the open air before it: one goes in from there and
                // comes out to there.
                "front": frame.as_ref().map(|frame| hundredths3(frame.out())),
            })
        })
        .collect();
    Ok(json!({ "world": here, "asking": asking, "openings": openings }))
}

/// An opening the agent is to go through.
pub(super) struct ToGoThrough {
    pub(super) opening: Opening,
    pub(super) frame: Frame,
    /// A rule hides it until its ride has begun.
    pub(super) hidden: bool,
    pub(super) leads_to: Value,
}

/// The opening called `name` of the world the agent is in, for `body` to go
/// through - or why that would come to nothing, as far as is known by now: the
/// other side may not have answered yet.
pub(super) fn to_go_through(
    world: &mut World,
    name: &str,
    body: Reach,
) -> Result<ToGoThrough, String> {
    const NO_WORLD: &str = "the agent is in no world yet";
    let here = world
        .get_resource::<CurrentRoomDid>()
        .ok_or(NO_WORLD)?
        .0
        .clone();
    let there = world.get_resource::<OverThere>().cloned().ok_or(NO_WORLD)?;
    let halves = halves_of(&world.get_resource::<LiveRoomRecord>().ok_or(NO_WORLD)?.0);
    let mut query = world.query::<(&Opening, &Gate, &GlobalTransform, Has<ColliderDisabled>)>();
    let mut standing: Vec<_> = query.iter(world).collect();
    standing.sort_by(|(a, ..), (b, ..)| a.key.cmp(&b.key));
    let Some((opening, gate, at, hidden)) = standing
        .iter()
        .find(|(opening, ..)| opening.half.name == name)
    else {
        let names: Vec<&str> = standing
            .iter()
            .map(|(opening, ..)| opening.half.name.as_str())
            .filter(|name| !name.is_empty())
            .collect();
        return Err(if names.is_empty() {
            "this world has no openings".to_owned()
        } else {
            format!(
                "no opening here is called {name:?}; there are {}",
                names.join(", ")
            )
        });
    };
    let refuse = |why: &str| Err(format!("{name}: {why}"));
    let half = &opening.half;
    let Some(frame) = Frame::of(at, opening.size) else {
        return refuse("it is drawn flat, with no room to go in");
    };
    if opening.target_did.is_empty() && half.to.is_empty() {
        return refuse("it leads nowhere: one only arrives there");
    }
    let said = far_word(opening, &here, &halves, &there).flatten();
    if let Some(why) = said {
        return refuse(why.words());
    }
    if *hidden && !frame.is_space() {
        return refuse("a rule of this world hides it now, so it leads nowhere");
    }
    if !frame.stands() {
        return refuse("it lies in the ground: walk-to its middle, and fall in");
    }
    let far = if opening.target_did == here {
        half_named(&halves, &half.to).cloned()
    } else {
        let known = there.known(&opening.target_did).and_then(Result::ok);
        known.and_then(|known| half_named(&known, &half.to).cloned())
    };
    let sizes: Vec<Vec3> = std::iter::once(frame.size)
        .chain(far.map(|far| Vec3::from_array(far.size)))
        .collect();
    if let Err(why) = fits(body, &sizes) {
        return refuse(&too_large(why, body, &sizes));
    }
    // What only the body before it is told: unsaved work.
    if let Verdict::Shut(why) = gate.verdict {
        return refuse(why.words());
    }
    Ok(ToGoThrough {
        opening: (*opening).clone(),
        frame,
        hidden: *hidden,
        leads_to: leads_to(&opening.target_did, &half.to),
    })
}

/// By how much a body does not fit through openings of these sizes.
fn too_large(why: Why, body: Reach, sizes: &[Vec3]) -> String {
    let least = sizes.iter().copied().fold(Vec3::INFINITY, Vec3::min);
    let (what, is, room) = match why {
        Why::TooWide => ("wide", body.side * 2.0, least.x),
        _ => ("high", body.feet + body.top, least.y),
    };
    format!(
        "the agent's body is {is:.2} m {what} and the way through {room:.2} m: {:.2} m too {what}",
        is - room
    )
}

/// What the two sides say of an opening, whoever stands before it: `None`
/// while the other one is being asked, else why nobody goes in, if so.
fn far_word(
    opening: &Opening,
    here: &str,
    halves: &[PlacedHalf],
    there: &OverThere,
) -> Option<Option<Why>> {
    let half = &opening.half;
    if opening.target_did.is_empty() {
        return Some((!half.to.is_empty()).then_some(Why::NowhereYet));
    }
    if half.shut {
        return Some(Some(Why::OwnLatch));
    }
    if opening.target_did == here {
        return Some(if half.to.is_empty() {
            None
        } else if half.to == half.name {
            Some(Why::Itself)
        } else {
            why_not(halves, &half.to, here, &half.name)
        });
    }
    Some(match there.look(&opening.target_did)? {
        Err(why) => Some(why),
        Ok(_) if half.to.is_empty() => None,
        Ok(far) => why_not(&far, &half.to, here, &half.name),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pds::Half;

    const HERE: &str = "did:plc:here";
    const BOB: &str = "did:plc:bob";

    fn opening(name: &str, did: &str, to: &str, order: usize) -> impl Bundle {
        let at = Transform::from_xyz(order as f32 * 10.0, 0.0, 0.0);
        (
            Opening {
                half: Half {
                    name: name.into(),
                    to: to.into(),
                    ..default()
                },
                target_did: did.into(),
                target_pos: Vec3::ZERO,
                size: Vec3::new(3.0, 3.0, 0.0),
                key: (order, Vec::new()),
                arrives: true,
            },
            Gate::default(),
            GlobalTransform::from(at),
        )
    }

    fn far(name: &str, to: &str) -> PlacedHalf {
        PlacedHalf {
            half: Half {
                name: name.into(),
                to: to.into(),
                ..default()
            },
            target_did: HERE.into(),
            placement: 0,
            path: Vec::new(),
            at: [1.0, 2.0, 3.0],
            size: [3.0, 3.0, 0.0],
        }
    }

    fn standing(there: OverThere) -> World {
        let mut world = World::new();
        world.insert_resource(CurrentRoomDid(HERE.into()));
        world.insert_resource(LiveRoomRecord(crate::seeded_defaults::build_room_for_did(
            HERE,
        )));
        world.insert_resource(there);
        world.spawn(opening("door", BOB, "cellar", 0));
        world.spawn(opening("gate", BOB, "attic", 1));
        world
    }

    /// Asked at the command and not before; the answer says of each opening
    /// whether the other side leads back.
    #[test]
    fn the_other_side_is_asked_and_its_answer_told() {
        let there = OverThere::default();
        let mut world = standing(there.clone());
        assert!(there.asked().is_empty());
        let first = answer(&mut world, None).expect("in a world");
        assert_eq!(first["asking"], json!(true));
        assert!(first["openings"][0]["open"].is_null());
        assert_eq!(there.asked(), [BOB]);

        let there = OverThere::told(BOB, Ok(vec![far("cellar", "door"), far("attic", "roof")]));
        let told = answer(&mut standing(there.clone()), None).expect("in a world");
        assert_eq!(told["asking"], json!(false));
        assert_eq!(told["openings"][0]["open"], json!(true));
        assert_eq!(told["openings"][1]["open"], json!(false));
        assert_eq!(
            told["openings"][1]["why"],
            json!(Why::LeadsElsewhere.words())
        );
        let theirs = answer(&mut standing(there), Some(BOB.into())).expect("in a world");
        assert_eq!(theirs["openings"][1]["name"], json!("attic"));
        assert_eq!(
            theirs["openings"][0]["leads_to"],
            json!({ "world": HERE, "opening": "door" })
        );
    }

    /// One that a game hides leads nowhere for now, whatever the two sides say.
    #[test]
    fn a_hidden_opening_is_told_as_hidden() {
        let mut world = standing(OverThere::told(BOB, Ok(vec![far("cellar", "door")])));
        let hide: Vec<Entity> = world
            .query_filtered::<Entity, With<Opening>>()
            .iter(&world)
            .collect();
        world.entity_mut(hide[0]).insert(ColliderDisabled);
        let told = answer(&mut world, None).expect("in a world");
        assert_eq!(told["openings"][0]["hidden"], json!(true));
        assert_eq!(told["openings"][0]["open"], json!(false));
        assert!(told["openings"][0]["why"].is_null());
        assert_eq!(told["openings"][1]["hidden"], json!(false));
    }

    #[test]
    fn a_world_out_of_reach_says_so() {
        let there = OverThere::told(BOB, Err(Why::OutOfReach));
        let told = answer(&mut standing(there), None).expect("in a world");
        assert_eq!(told["openings"][0]["why"], json!(Why::OutOfReach.words()));
    }
}
