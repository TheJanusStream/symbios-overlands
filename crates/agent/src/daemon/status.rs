//! `agent status` (#1416): who, where and with whom the agent is, as one
//! JSON object.
//!
//! Directions are given in the agent's own frame - so many metres ahead, so
//! many to the right - rather than as angles, which would need a convention
//! explained before they meant anything. Positions are world coordinates,
//! for the commands that take a point.
//!
//! Besides the people in the world, `nearby` names the placed things around
//! the agent - buildings, plants, signs, and the gateways and portals that
//! lead elsewhere - where they are drawn, which is not always where the
//! record puts them (a placement kept out of the water is moved to dry land).
//! A walk into one of them ends `stuck`; this is how the agent sees it coming.
//! A thing's name is its world owner's words, so it says whose (`named_by`).
//! A course's start, gate or finish (`course_zone`) and a hunt's token
//! (`collectible`) are listed too, with their course or hunt (#1990); `play`
//! says how the agent's own run and hunts stand.
//!
//! `editing` says whether the world the agent stands in is its own to edit,
//! whether it may save at all, which of its records hold unsaved edits or a
//! save under way, and what an undo or a redo would step (#1422). `gifts`
//! names the admin's offer waiting for an answer, if one is, and the
//! agent's own offers still waiting for theirs (#1423).

use avian3d::prelude::CollidingEntities;
use bevy::prelude::*;
use bevy_symbios_multiuser::auth::AtprotoSession;
use serde_json::{Value, json};

use crate::config::{NEARBY_MAX, NEARBY_RADIUS_M};
use crate::network::{LinkPhase, PeerResolve};
use crate::pds::{
    CollectibleToken, Generator, GeneratorKind, LocomotionConfig, Placement, ZoneRole, ZoneVehicles,
};
use crate::play::PlayRoster;
use crate::state::{
    AppState, CurrentRoomDid, LiveAvatarRecord, LiveRoomRecord, LocalPlayer, RemotePeer,
    TravelingTo,
};
use crate::ui::gateway::{GatewayDismissed, GatewayPicker};
use crate::world_builder::{GatewayMarker, PlacementMarker, PlacementUnit, PortalMarker};

use super::super::admin::Admin;
use super::{hundredths, hundredths3};

/// Where the agent's body is and which way it faces on the ground.
pub(super) struct Pose {
    pub(super) position: Vec3,
    /// Unit, horizontal.
    pub(super) forward: Vec3,
}

impl Pose {
    /// `point` in the agent's own frame: metres ahead and metres to the
    /// right (negative is behind, and to the left).
    pub(super) fn frame_of(&self, point: Vec3) -> (f32, f32) {
        let offset = point - self.position;
        let right = self.forward.cross(Vec3::Y);
        (offset.dot(self.forward), offset.dot(right))
    }
}

/// Where a journey is taking the agent: a journey's destination only. A
/// world rebuilt where the agent stands (#1976) is held behind the same
/// marker but is no journey - it names the world the agent is already in,
/// which `room_did` reports - so it reads as no travel at all.
fn travelling_to(world: &World) -> Option<String> {
    world
        .get_resource::<TravelingTo>()
        .filter(|t| t.phase != crate::state::TravelPhase::Rebuilding)
        .map(|t| t.target_did.clone())
}

/// The whole status object.
pub(super) fn snapshot(world: &mut World) -> Value {
    let pose = local_pose(world);
    let admin = world.get_resource::<Admin>().cloned();
    json!({
        "state": state_word(world.resource::<State<AppState>>().get()),
        "account": world.get_resource::<AtprotoSession>().map(|s| json!({
            "did": s.did,
            "handle": s.handle,
        })),
        "admin": admin.as_ref().map(Admin::to_json),
        "chat": chat_heard(admin.as_ref()),
        "room_did": world.get_resource::<CurrentRoomDid>().map(|room| room.0.clone()),
        "travelling_to": travelling_to(world),
        "link": world.get_resource::<crate::network::LinkState>().map(|l| link_word(l.phase())),
        "locomotion": world
            .get_resource::<LiveAvatarRecord>()
            .map(|live| locomotion_word(&live.0)),
        "flight": flight(world),
        "position": pose.as_ref().map(|p| hundredths3(p.position)),
        "height_m": super::movement::height(world).map(hundredths),
        "facing": pose.as_ref().map(|p| [hundredths(p.forward.x), hundredths(p.forward.z)]),
        "heading_deg": pose.as_ref().map(|p| heading_deg(p.forward)),
        "movement": super::movement::describe(world),
        "peers": peers(world, pose.as_ref(), admin.as_ref()),
        "nearby": nearby(world, pose.as_ref()),
        "living": living(world, pose.as_ref()),
        "can_do": super::company::can_do(world),
        "seats": seats(world, pose.as_ref()),
        "seated": is_seated(world),
        "zone": zone(world),
        "play": play(world),
        "editing": super::edit::describe(world),
        "gifts": super::gifts::describe(world),
        "interface": super::ui::describe(world),
    })
}

/// Which way `forward` points on the ground as a compass bearing, degrees
/// clockwise from north (-Z), to the hundredth and in `[0, 360)` - what
/// `facing`'s hundredths of a unit vector give only to about a degree, and
/// a run lined up at a ramp needs finer (#1527). A bearing a hair west of
/// north rounds up to 360, which is north: 0.
pub(super) fn heading_deg(forward: Vec3) -> f64 {
    let bearing = hundredths(forward.x.atan2(-forward.z).to_degrees().rem_euclid(360.0));
    if bearing >= 360.0 { 0.0 } else { bearing }
}

/// Whose chat the agent hears (#1427), and when it is nobody's, why.
fn chat_heard(admin: Option<&Admin>) -> Value {
    match admin {
        Some(_) => json!({ "hears": "admin_only" }),
        None => json!({
            "hears": "nobody",
            "why": "the agent was started without --admin",
        }),
    }
}

pub(super) fn local_pose(world: &mut World) -> Option<Pose> {
    let transform = *world
        .query_filtered::<&GlobalTransform, With<LocalPlayer>>()
        .iter(world)
        .next()?;
    Some(Pose {
        position: transform.translation(),
        forward: flat_forward(&transform),
    })
}

/// The way a body faces on the ground: its forward, level and unit.
fn flat_forward(transform: &GlobalTransform) -> Vec3 {
    let forward = transform.forward().as_vec3();
    Vec3::new(forward.x, 0.0, forward.z).normalize_or(Vec3::NEG_Z)
}

/// The players in the world whose identity is known, nearest first, each
/// where they are and which way they face - the world direction, as the
/// agent's own `facing` is given (#1437: building around a player meant
/// guessing it from a picture, and the guess was wrong). One whose body has
/// not been placed yet - no movement has reached the agent from them, as
/// from a browser tab asleep since they arrived - is listed with neither,
/// rather than at the spot it waits at, the map's centre ten metres up; and
/// one gone quiet says so.
fn peers(world: &mut World, pose: Option<&Pose>, admin: Option<&Admin>) -> Vec<Value> {
    let mut query = world.query::<(&RemotePeer, &GlobalTransform, Option<&PeerResolve>)>();
    let mut peers: Vec<(f32, Value)> = query
        .iter(world)
        .filter_map(|(peer, transform, resolve)| {
            let did = peer.did.as_ref()?;
            let position = transform.translation();
            let placed = resolve.is_some_and(|r| r.placed);
            let mut entry = json!({
                "did": did,
                "handle": peer.handle,
                "admin": admin.is_some_and(|admin| &admin.did == did),
                "muted": peer.muted,
                "placed": placed,
                "quiet": resolve.is_some_and(|r| r.quiet),
                "position": placed.then(|| hundredths3(position)),
                "facing": placed.then(|| {
                    let facing = flat_forward(transform);
                    [hundredths(facing.x), hundredths(facing.z)]
                }),
            });
            if !placed {
                return Some((f32::INFINITY, entry));
            }
            let distance = pose.map_or(f32::INFINITY, |pose| {
                let (ahead, right) = pose.frame_of(position);
                entry["distance_m"] = json!(hundredths(position.distance(pose.position)));
                entry["ahead_m"] = json!(hundredths(ahead));
                entry["right_m"] = json!(hundredths(right));
                position.distance(pose.position)
            });
            Some((distance, entry))
        })
        .collect();
    peers.sort_by(|a, b| a.0.total_cmp(&b.0));
    peers.into_iter().map(|(_, entry)| entry).collect()
}

/// The placed things within [`NEARBY_RADIUS_M`] of the agent, nearest first
/// and at most [`NEARBY_MAX`] of them, each by the name its world gives it.
///
/// A name is whatever the world's owner typed - in a stranger's world, up
/// to a few hundred characters of anything at all - so each one is marked
/// with whose it is (`named_by`, the world owner's DID) for the agent to
/// weigh against its own DID and its admin's (#1427). A thing a game's
/// rules hide says `hidden: true` (#2021).
fn nearby(world: &mut World, pose: Option<&Pose>) -> Vec<Value> {
    let Some(pose) = pose else {
        return Vec::new();
    };
    let named_by = world
        .get_resource::<CurrentRoomDid>()
        .map(|room| room.0.clone());
    // The pieces a game hides (#2021), each entry of which says so.
    let hidden: std::collections::BTreeSet<String> = world
        .get_resource::<crate::play::rules::HiddenPieces>()
        .map(|hidden| hidden.names().cloned().collect())
        .unwrap_or_default();
    let Some(record) = world.get_resource::<LiveRoomRecord>() else {
        return Vec::new();
    };
    // Which play pieces this build runs, as the world was compiled (#1990).
    let roster = PlayRoster::of(&record.0);
    // Named by placement index, which is what a drawn placement is tagged
    // with; `None` for what is not a thing to walk into.
    type Named = (String, &'static str, Option<serde_json::Map<String, Value>>);
    let named: Vec<Option<Named>> = record
        .0
        .placements
        .iter()
        .enumerate()
        .map(|(index, placement)| match placement {
            Placement::Absolute { generator_ref, .. } => {
                let generator = record.0.generators.get(generator_ref)?;
                let kind = thing_kind(generator)?;
                Some((
                    generator_ref.clone(),
                    kind,
                    play_fields(generator, &roster, index),
                ))
            }
            _ => None,
        })
        .collect();
    // Not a picked copy's stand-in, which carries its set's marker (#1644).
    let mut query = world.query_filtered::<(&PlacementMarker, &GlobalTransform), Without<
        crate::editor_gizmo::copy::InstanceCopyProxy,
    >>();
    let mut things: Vec<(f32, Value)> = query
        .iter(world)
        .filter_map(|(marker, transform)| {
            let (name, kind, play) = named.get(marker.0)?.as_ref()?;
            let position = transform.translation();
            let distance = position.distance(pose.position);
            if distance > NEARBY_RADIUS_M {
                return None;
            }
            let (ahead, right) = pose.frame_of(position);
            let mut thing = json!({
                "name": name,
                "named_by": named_by,
                "kind": kind,
                "position": hundredths3(position),
                "distance_m": hundredths(distance),
                "ahead_m": hundredths(ahead),
                "right_m": hundredths(right),
            });
            for (key, value) in play.iter().flatten() {
                thing[key] = value.clone();
            }
            if hidden.contains(name) {
                thing["hidden"] = json!(true);
            }
            Some((distance, thing))
        })
        .collect();
    things.sort_by(|a, b| a.0.total_cmp(&b.0));
    things.truncate(NEARBY_MAX);
    things.into_iter().map(|(_, thing)| thing).collect()
}

/// Those who live here and are about within [`NEARBY_RADIUS_M`] (#2160), home by home
/// and the nearest first. They are the world's, not players: nobody hears a word, and
/// the shy ones make off when the agent walks up to them.
fn living(world: &mut World, pose: Option<&Pose>) -> Vec<Value> {
    let Some(pose) = pose else {
        return Vec::new();
    };
    crate::life::neighbours(world, pose.position, NEARBY_RADIUS_M)
        .into_iter()
        .take(NEARBY_MAX)
        .map(|own| {
            let (ahead, right) = pose.frame_of(own.at);
            json!({
                "who": own.who,
                "count": own.count,
                "doing": own.doing,
                "position": hundredths3(own.at),
                "distance_m": hundredths(own.at.distance(pose.position)),
                "ahead_m": hundredths(ahead),
                "right_m": hundredths(right),
            })
        })
        .collect()
}

/// How far off a place to sit is still told of (m), and how many are.
const SEATS_RADIUS_M: f32 = 30.0;
const SEATS_MAX: usize = 4;

/// The nearest places to sit or lie (#2160): where to walk to, and which way to face
/// there. A person who stands still on one, its back to the seat, sits down by itself.
fn seats(world: &World, pose: Option<&Pose>) -> Vec<Value> {
    let (Some(pose), Some(seats)) = (pose, world.get_resource::<crate::life::seats::Seats>())
    else {
        return Vec::new();
    };
    let here = Vec2::new(pose.position.x, pose.position.z);
    let mut near: Vec<_> = seats
        .all()
        .iter()
        .map(|place| (place.before.distance(here), place))
        .filter(|(far, _)| *far < SEATS_RADIUS_M)
        .collect();
    near.sort_by(|a, b| a.0.total_cmp(&b.0));
    near.into_iter()
        .take(SEATS_MAX)
        .map(|(far, place)| {
            let looks = Vec3::new(place.looks.x, 0.0, place.looks.y);
            json!({
                "stand_at": [hundredths(place.before.x), hundredths(place.before.y)],
                "face_deg": heading_deg(looks),
                "to": if place.lies.is_some() { "lie" } else { "sit" },
                "distance_m": hundredths(far),
            })
        })
        .collect()
}

/// Whether the agent's own body is on a seat, or on its way down to it.
fn is_seated(world: &mut World) -> bool {
    let mut seated = world.query::<(&crate::life::seats::Seated, &ChildOf)>();
    let mut own = world.query_filtered::<Entity, With<LocalPlayer>>();
    let Ok(own) = own.single(world) else {
        return false;
    };
    seated
        .iter(world)
        .any(|(seated, of)| of.parent() == own && seated.is_down())
}

/// The way out the agent's body stands in, if it stands in one (#1452): a
/// gateway's walk-in zone, a portal's or an opening's (#2101), found among what the body touches -
/// the contacts the game's own zone watchers read - or a gateway it stands in
/// front of, where walking on opens it (#2074), and named by the placement it
/// belongs to. For a gateway, `picker` says what the game made
/// of it: `open` (its list of destinations is up, which the agent never
/// reads), `dismissed` (closed while the body still stands in it), or
/// `not_open`. Walking into a gateway the agent built and reading `open`
/// here is how it knows the gateway works.
fn zone(world: &mut World) -> Value {
    let mut touching: Vec<Entity> = world
        .query_filtered::<&CollidingEntities, With<LocalPlayer>>()
        .iter(world)
        .flat_map(|touching| touching.iter().copied())
        .collect();
    let body = world
        .query_filtered::<&GlobalTransform, With<LocalPlayer>>()
        .iter(world)
        .next()
        .map(GlobalTransform::translation);
    if let Some(body) = body {
        touching.extend(
            world
                .query::<(Entity, &GatewayMarker, &GlobalTransform)>()
                .iter(world)
                .filter(|(_, gateway, at)| gateway.seen_from(at, body).in_front())
                .map(|(entity, ..)| entity),
        );
    }
    let mut zones = world.query::<(
        Has<GatewayMarker>,
        Has<PortalMarker>,
        Option<(&crate::crossing::Opening, &crate::crossing::door::Gate)>,
        Option<&PlacementUnit>,
    )>();
    let found = touching.iter().find_map(|&entity| {
        let (gateway, portal, opening, unit) = zones.get(world, entity).ok()?;
        let kind = match (gateway, opening.is_some(), portal) {
            (true, ..) => "gateway",
            (false, true, _) => "opening",
            (false, false, true) => "portal",
            _ => return None,
        };
        let opening = opening.map(|(opening, gate)| {
            use crate::crossing::door::{Verdict, Why};
            let why = match gate.verdict {
                Verdict::Shut(why) => Some(Why::words(why)),
                _ => None,
            };
            (
                opening.half.name.clone(),
                gate.verdict == Verdict::Open,
                why,
            )
        });
        Some((kind, opening, unit.map(|unit| unit.0)))
    });
    let Some((kind, opening, index)) = found else {
        return Value::Null;
    };
    let name = index.and_then(|index| {
        let record = &world.get_resource::<LiveRoomRecord>()?.0;
        record
            .placements
            .get(index)?
            .generator_ref()
            .map(str::to_owned)
    });
    let mut zone = json!({ "kind": kind, "name": name });
    if let Some((called, open, why)) = opening {
        zone["opening"] = json!(called);
        zone["open"] = json!(open);
        if let Some(why) = why {
            zone["why"] = json!(why);
        }
    }
    if kind == "gateway" {
        zone["picker"] = json!(if world.contains_resource::<GatewayPicker>() {
            "open"
        } else if world.contains_resource::<GatewayDismissed>() {
            "dismissed"
        } else {
            "not_open"
        });
    }
    zone
}

/// What a placed generator tree is to someone walking about - or `None` for
/// the ground, the water, the roads and the weather, which are not in the
/// way.
///
/// A way out is looked for through the whole tree, not just its root: the
/// seeded social gateway is a structure whose gateway zone is one of its
/// nodes, and a catalogue building can carry a portal the same way. So are
/// the play kit's pieces (#1990), after the ways out: an arch built round a
/// course's gate is a `course_zone`, a plate built round an area (#2019) an
/// `area`, a pedestal carrying a hunt's token a `collectible`. The word is not `zone`, which `status.zone` already holds
/// for the gateway or portal the agent stands in.
pub(super) fn thing_kind(generator: &Generator) -> Option<&'static str> {
    match &generator.kind {
        GeneratorKind::Terrain(_)
        | GeneratorKind::Water { .. }
        | GeneratorKind::RoadNetwork(_)
        | GeneratorKind::ParticleSystem(_)
        // A game's rules (#2019) stand nowhere: nothing is built for one.
        | GeneratorKind::Rules(_)
        // A home draws nothing: who lives there is in `status.living` (#2160).
        | GeneratorKind::Inhabitants(_)
        // Nor does a place to sit by itself: `status.seats`.
        | GeneratorKind::Seat(_) => return None,
        _ => {}
    }
    if holds(generator, &|kind| {
        matches!(kind, GeneratorKind::Gateway { .. })
    }) {
        return Some("gateway");
    }
    if holds(
        generator,
        &|kind| matches!(kind, GeneratorKind::Portal { half, .. } if half.opening().is_none()),
    ) {
        return Some("portal");
    }
    // One walks through it rather than touching it (#2101).
    if holds(generator, &|kind| {
        matches!(kind, GeneratorKind::Portal { .. })
    }) {
        return Some("opening");
    }
    if holds(
        generator,
        &|kind| matches!(kind, GeneratorKind::Zone(zone) if !zone.is_area()),
    ) {
        return Some("course_zone");
    }
    // An area (#2019) belongs to no course: it is an area.
    if holds(
        generator,
        &|kind| matches!(kind, GeneratorKind::Zone(zone) if zone.is_area()),
    ) {
        return Some("area");
    }
    if holds(generator, &|kind| {
        matches!(kind, GeneratorKind::Collectible(_))
    }) {
        return Some("collectible");
    }
    Some(match generator.kind {
        GeneratorKind::Sign { .. } => "sign",
        GeneratorKind::LSystem { .. } => "plant",
        _ => "structure",
    })
}

/// The play pieces of a tree placed by placement `index`, for its `nearby`
/// entry (#1990), or `None` when it holds none. The first piece met (depth
/// first, as the world's roster meets them) is told in fields of its own -
/// a course zone's `role`, `course`, `order` (a gate's only) and `vehicles`
/// (when not every body), an area's `role` alone (#2019), a collectible's
/// `hunt` and `token` - with `runs`, whether this build runs it (it does
/// not without a name, past the world's 8 courses, 120 collectibles or 64
/// areas, or holding what this build does not know); `more_pieces` counts
/// the tree's others, when it has others.
fn play_fields(
    generator: &Generator,
    roster: &PlayRoster,
    index: usize,
) -> Option<serde_json::Map<String, Value>> {
    fn walk<'a>(
        node: &'a Generator,
        path: &mut Vec<usize>,
        out: &mut Vec<(Vec<usize>, &'a GeneratorKind)>,
    ) {
        if matches!(
            node.kind,
            GeneratorKind::Zone(_) | GeneratorKind::Collectible(_)
        ) {
            out.push((path.clone(), &node.kind));
        }
        for (i, child) in node.children.iter().enumerate() {
            path.push(i);
            walk(child, path, out);
            path.pop();
        }
    }
    let mut pieces = Vec::new();
    walk(generator, &mut Vec::new(), &mut pieces);
    let (path, kind) = pieces.first()?;
    let mut fields = serde_json::Map::new();
    match kind {
        GeneratorKind::Zone(params) => {
            fields.insert("role".into(), json!(role_word(params.role)));
            // An area (#2019) belongs to no course, and ignores the fields
            // that place a zone in one: it is told by its role alone.
            if !params.is_area() {
                fields.insert("course".into(), json!(params.course));
                if params.role == ZoneRole::Gate {
                    fields.insert("order".into(), json!(params.order));
                }
                if params.vehicles != ZoneVehicles::Any {
                    fields.insert("vehicles".into(), json!(vehicles_word(params.vehicles)));
                }
            }
        }
        GeneratorKind::Collectible(params) => {
            fields.insert("hunt".into(), json!(params.hunt));
            fields.insert("token".into(), json!(token_word(params.token)));
        }
        _ => {}
    }
    fields.insert("runs".into(), json!(roster.is_active(index, path)));
    if pieces.len() > 1 {
        fields.insert("more_pieces".into(), json!(pieces.len() - 1));
    }
    Some(fields)
}

/// A zone's role, as the record spells it.
fn role_word(role: ZoneRole) -> &'static str {
    match role {
        ZoneRole::Start => "start",
        ZoneRole::Gate => "gate",
        ZoneRole::Finish => "finish",
        ZoneRole::Area => "area",
        ZoneRole::Unknown => "unknown",
    }
}

/// The bodies a zone admits, as the record spells them.
fn vehicles_word(vehicles: ZoneVehicles) -> &'static str {
    match vehicles {
        ZoneVehicles::Any => "any",
        ZoneVehicles::Foot => "foot",
        ZoneVehicles::Car => "car",
        ZoneVehicles::Boat => "boat",
        ZoneVehicles::Air => "air",
        ZoneVehicles::Unknown => "unknown",
    }
}

/// A collectible's token, as the record spells it.
fn token_word(token: CollectibleToken) -> &'static str {
    match token {
        CollectibleToken::Coin => "coin",
        CollectibleToken::Seed => "seed",
        CollectibleToken::Gem => "gem",
        CollectibleToken::Unknown => "unknown",
    }
}

/// The agent's own course run and hunts in this world (#1990), as the run
/// panel shows them, or `null` outside a world: `run`, the course being run
/// (`course`, `passed` gates of `gates`, `next_gate` - the order to pass
/// next, `null` once the finish is next - and `seconds` on the clock) or
/// `null`; `hunts`, each hunt standing in the world with `found` of its
/// `pieces`, its `seconds` from the first find and whether it is
/// `complete`; and `finished`, the last run finished in this world, kept
/// until the next finish or a new world (after the panel has stopped
/// showing it), with `new_best` (`null` where no best is kept); `timers`
/// (#2021), each timer of the world's games running, by `timer`, with its
/// `seconds_left`; and `hidden`, each `piece` a game's rules hide, with the
/// `game` hiding it. A run's
/// clock counts the physics' own steps, so a stutter neither costs nor
/// gains it.
fn play(world: &World) -> Value {
    let Some(progress) = world.get_resource::<crate::play::PlayProgress>() else {
        return Value::Null;
    };
    let finished = world
        .get_resource::<crate::play::hud::PanelHold>()
        .and_then(|hold| hold.finish.as_ref())
        .map(|held| {
            json!({
                "course": held.name,
                "seconds": f64::from(held.ms) / 1000.0,
                "new_best": held.outcome.map(crate::play::best::BestOutcome::is_new_best),
            })
        });
    json!({
        "run": progress.run.as_ref().map(|run| json!({
            "course": run.course,
            "passed": run.passed,
            "gates": run.gates,
            "next_gate": run.next_gate,
            "seconds": hundredths(run.seconds as f32),
        })),
        "hunts": progress.hunts.iter().map(|hunt| json!({
            "hunt": hunt.hunt,
            "found": hunt.found,
            "pieces": hunt.pieces,
            "seconds": hundredths(hunt.seconds as f32),
            "complete": hunt.complete,
        })).collect::<Vec<_>>(),
        "finished": finished,
        // The world's games (#2021): each timer running with the seconds
        // left on it, as the panel shows them, and each piece a game hides
        // with the game hiding it.
        "timers": progress.timers.iter().map(|timer| json!({
            "timer": timer.timer,
            "seconds_left": hundredths(timer.seconds_left as f32),
        })).collect::<Vec<_>>(),
        "hidden": world
            .get_resource::<crate::play::rules::HiddenPieces>()
            .map(|hidden| {
                hidden
                    .iter()
                    .map(|(piece, game)| json!({ "piece": piece, "game": game }))
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default(),
    })
}

/// Does `generator`, or any node under it, have a kind `is` accepts?
fn holds(generator: &Generator, is: &dyn Fn(&GeneratorKind) -> bool) -> bool {
    is(&generator.kind) || generator.children.iter().any(|child| holds(child, is))
}

/// How the agent's body moves, which decides what `walk-to` can do with it.
///
/// A beast walks as a person does, under a person's preset, and is named for
/// what it is all the same (#1809): its collider and what it can wear are not a
/// person's. So is a winged body (#1875), `winged`, whichever family leads it
/// - a bat on four legs too: what it can do is a winged body's, not a beast's.
///
/// A dinosaur that goes on its hind legs is `two_legged`, and an insect, a spider
/// and a scorpion are `many_legged`, with wings or without.
pub(super) fn locomotion_word(record: &crate::pds::AvatarRecord) -> &'static str {
    match &record.locomotion {
        LocomotionConfig::Humanoid(_)
            if crate::pds::avatar::locomotion::winged_on_foot(record).is_some() =>
        {
            "winged"
        }
        LocomotionConfig::Humanoid(_)
            if crate::pds::avatar::locomotion::bug_on_foot(record).is_some() =>
        {
            "many_legged"
        }
        LocomotionConfig::Humanoid(_)
            if crate::pds::avatar::locomotion::beast_on_foot(record).is_some() =>
        {
            if on_its_hind_legs(record) {
                "two_legged"
            } else {
                "four_legged"
            }
        }
        LocomotionConfig::Humanoid(_) => "humanoid",
        LocomotionConfig::Car(_) => "car",
        LocomotionConfig::HoverBoat(_) => "hover_boat",
        LocomotionConfig::Airplane(_) => "airplane",
        LocomotionConfig::Helicopter(_) => "helicopter",
        LocomotionConfig::Unknown => "unknown",
    }
}

/// Whether the beast `record` wears goes on its hind legs, as a tyrannosaurus does.
fn on_its_hind_legs(record: &crate::pds::AvatarRecord) -> bool {
    let body = record
        .body
        .rigged_ref()
        .and_then(|rig| rig.resolved.as_ref());
    body.and_then(|body| symbios_avatar::Rig::from_skeleton(&body.body.skeleton()).ok())
        .is_some_and(|rig| rig.ground_contacts().len() == 2)
}

/// A winged body's flight (#1861), or `null` for a body that does not fly:
/// what it is doing - `ground`, `takeoff`, `flap`, `glide`, `dive`, `flare`
/// or `land` - what is left of its stamina, 0 to 1, whether its wings have
/// stalled, its nose and bank, and whether it can flap at all.
fn flight(world: &mut World) -> Value {
    let Some(params) =
        world
            .get_resource::<LiveAvatarRecord>()
            .and_then(|live| match &live.0.locomotion {
                LocomotionConfig::Humanoid(p) => p.flight.clone(),
                _ => None,
            })
    else {
        return Value::Null;
    };
    let flight = world
        .query_filtered::<&crate::player::Flight, With<LocalPlayer>>()
        .iter(world)
        .next()
        .copied()
        .unwrap_or_default();
    let (_, pitch, bank) = flight.attitude();
    json!({
        "mode": flight.mode().word(),
        "stamina": hundredths(flight.stamina()),
        "stalled": flight.stalled(),
        "beats": flight.beats(),
        "pitch_deg": hundredths(pitch.to_degrees()),
        "bank_deg": hundredths(bank.to_degrees()),
        "flight_power": hundredths(params.flight_power.0),
        "can_flap": params.can_flap(),
    })
}

fn state_word(state: &AppState) -> &'static str {
    match state {
        AppState::Login => "signing_in",
        AppState::Loading => "loading",
        AppState::InGame => "in_world",
    }
}

fn link_word(phase: LinkPhase) -> &'static str {
    match phase {
        LinkPhase::Down => "offline",
        LinkPhase::Connecting => "connecting",
        LinkPhase::Connected => "connected",
    }
}

#[cfg(test)]
mod tests {
    /// #1976: a world rebuilt where the agent stands is not reported as a
    /// journey to the world it is in; a journey still is.
    #[test]
    fn a_rebuild_in_place_is_not_travelling() {
        use crate::state::{TravelPhase, TravelingTo};
        use bevy::prelude::*;
        let mut world = World::new();
        assert_eq!(super::travelling_to(&world), None);
        let mut marker = TravelingTo {
            target_did: "did:plc:home".into(),
            target_pos: None,
            target_label: None,
            phase: TravelPhase::Rebuilding,
        };
        world.insert_resource(marker.clone());
        assert_eq!(super::travelling_to(&world), None);
        marker.phase = TravelPhase::Fetching;
        marker.target_did = "did:plc:bob".into();
        world.insert_resource(marker);
        assert_eq!(super::travelling_to(&world).as_deref(), Some("did:plc:bob"));
    }

    /// #1861: `status.flight` names a winged body's mode and stamina, and is
    /// null for a body that does not fly.
    #[test]
    fn a_winged_body_reports_its_flight() {
        use bevy::prelude::*;
        let mut world = World::new();
        let person = crate::vehicles::avatar_for_did("did:plc:status-test");
        world.insert_resource(crate::state::LiveAvatarRecord(person));
        assert_eq!(super::flight(&mut world), serde_json::Value::Null);
        let bird = crate::for_tests::bird();
        world.insert_resource(crate::state::LiveAvatarRecord(bird));
        let mut gliding = crate::player::Flight::default();
        gliding.set_mode_for_tests(crate::player::FlightMode::Glide);
        world.spawn((crate::state::LocalPlayer, gliding));
        let flight = super::flight(&mut world);
        assert_eq!(flight["mode"], "glide", "{flight}");
        assert_eq!(flight["stamina"], 1.0, "{flight}");
        assert_eq!(flight["can_flap"], true, "{flight}");
        assert_eq!(flight["flight_power"], 1.0, "{flight}");
    }

    /// #1809: what `status` calls a body, on foot on two legs or on four, for
    /// every family, and a vehicle whoever is in it.
    #[test]
    fn a_beast_is_named_for_its_legs() {
        use crate::pds::avatar::locomotion::LocomotionPreset as _;
        use crate::vehicles::beast_record;
        for family in crate::pds::avatar::locomotion::Beast::ALL {
            assert_eq!(super::locomotion_word(&beast_record(family)), "four_legged");
        }
        use crate::pds::avatar::locomotion::{default_animal, fitted_record};
        for (name, word) in [
            ("triceratops", "four_legged"),
            ("tyrannosaurus", "two_legged"),
            ("tarantula", "many_legged"),
            ("honeybee", "many_legged"),
        ] {
            let record = fitted_record(default_animal(name));
            assert_eq!(super::locomotion_word(&record), word, "{name}");
        }
        let mut person = crate::vehicles::avatar_for_did("did:plc:status-test");
        person.locomotion = crate::pds::HumanoidParams::default().into_config();
        assert_eq!(super::locomotion_word(&person), "humanoid");
        person.locomotion = crate::pds::LocomotionConfig::Unknown;
        assert_eq!(super::locomotion_word(&person), "unknown");
    }

    /// #1875: a winged body is `winged` on foot, a bird on two legs and a bat
    /// and a glider lying on four alike - never `humanoid` nor
    /// `four_legged` - and a vehicle whoever is in it.
    #[test]
    fn a_winged_body_is_named_winged() {
        use crate::pds::avatar::locomotion::{default_winged, fitted_record};
        use symbios_avatar::WingedFamily;
        for family in [WingedFamily::Bird, WingedFamily::Bat, WingedFamily::Glider] {
            let mut record = fitted_record(default_winged(family));
            assert_eq!(super::locomotion_word(&record), "winged", "{family:?}");
            record.locomotion = crate::pds::LocomotionConfig::Car(Box::default());
            assert_eq!(super::locomotion_word(&record), "car", "{family:?}");
        }
    }

    /// #1527: a heading is a compass bearing - north 0, east 90, south 180,
    /// west 270, clockwise - read to the hundredth.
    #[test]
    fn a_heading_is_a_compass_bearing_clockwise_from_north() {
        for (forward, bearing) in [
            (Vec3::NEG_Z, 0.0),
            (Vec3::X, 90.0),
            (Vec3::Z, 180.0),
            (Vec3::NEG_X, 270.0),
            (Vec3::new(-1.0, 0.0, -1.0).normalize(), 315.0),
            (Vec3::new(-1.0e-4, 0.0, -1.0).normalize(), 359.99),
            // A hair west of north rounds up to 360.00, which is north.
            (Vec3::new(-1.0e-6, 0.0, -1.0).normalize(), 0.0),
        ] {
            assert_eq!(super::heading_deg(forward), bearing, "{forward:?}");
        }
    }

    use super::*;

    /// Bevy looks down -Z by default; a body turned to face +Z has -X on its
    /// right. Pinned because the whole point of the frame is that an agent
    /// can act on "to the right" without knowing any of that.
    #[test]
    fn right_is_the_bodys_right() {
        let facing_z = Pose {
            position: Vec3::ZERO,
            forward: Vec3::Z,
        };
        assert_eq!(facing_z.frame_of(Vec3::new(0.0, 0.0, 5.0)), (5.0, 0.0));
        assert_eq!(facing_z.frame_of(Vec3::new(-3.0, 0.0, 0.0)), (0.0, 3.0));

        let facing_default = Pose {
            position: Vec3::new(10.0, 0.0, 10.0),
            forward: Vec3::NEG_Z,
        };
        assert_eq!(
            facing_default.frame_of(Vec3::new(12.0, 7.0, 10.0)),
            (0.0, 2.0),
            "Bevy's own right, +X, for a body looking down -Z; height ignored"
        );
    }

    fn peer(did: Option<&str>) -> RemotePeer {
        RemotePeer {
            peer_id: serde_json::from_str("\"00000000-0000-0000-0000-000000000001\"")
                .expect("a uuid"),
            did: did.map(str::to_owned),
            handle: Some("bob.test".into()),
            muted: false,
            avatar: None,
            build: None,
            connected_at: 0.0,
        }
    }

    /// The snapshot a signed-in agent standing in a world gets: its pose, and
    /// each peer whose identity is known, nearest first, in its own frame.
    #[test]
    fn a_snapshot_places_the_peers_around_the_agent() {
        let mut world = World::new();
        world.insert_resource(State::new(AppState::InGame));
        world.insert_resource(CurrentRoomDid("did:plc:home".into()));
        world.spawn((
            LocalPlayer,
            GlobalTransform::from(Transform::from_xyz(0.0, 1.0, 0.0).looking_to(Vec3::Z, Vec3::Y)),
        ));
        let placed = || PeerResolve {
            placed: true,
            ..default()
        };
        world.spawn((
            peer(Some("did:plc:far")),
            placed(),
            GlobalTransform::from(Transform::from_xyz(0.0, 1.0, 20.0)),
        ));
        world.spawn((
            peer(Some("did:plc:near")),
            placed(),
            GlobalTransform::from(Transform::from_xyz(-4.0, 1.0, 0.0)),
        ));
        world.spawn((
            peer(None),
            GlobalTransform::from(Transform::from_xyz(1.0, 1.0, 1.0)),
        ));
        world.insert_resource(Admin {
            did: "did:plc:far".into(),
            handle: Some("far.test".into()),
        });

        let status = snapshot(&mut world);

        assert_eq!(status["state"], "in_world");
        assert_eq!(status["room_did"], "did:plc:home");
        assert_eq!(status["position"], json!([0.0, 1.0, 0.0]));
        assert_eq!(status["facing"], json!([0.0, 1.0]));
        assert_eq!(status["heading_deg"], 180.0, "facing +Z is facing south");
        let peers = status["peers"].as_array().expect("peers");
        assert_eq!(peers.len(), 2, "a peer with no DID yet is not listed");
        assert_eq!(peers[0]["did"], "did:plc:near", "nearest first");
        assert_eq!(peers[0]["right_m"], 4.0);
        assert_eq!(peers[1]["ahead_m"], 20.0);
        assert_eq!(peers[1]["distance_m"], 20.0);
        assert_eq!(
            (&peers[0]["admin"], &peers[1]["admin"]),
            (&json!(false), &json!(true)),
            "the admin is picked out by DID"
        );
        assert_eq!(
            status["admin"],
            json!({ "did": "did:plc:far", "handle": "far.test" })
        );
        assert_eq!(status["chat"], json!({ "hears": "admin_only" }));
    }

    /// THE CASE THAT ASKED FOR THIS (#1421): a player whose browser tab slept
    /// through their arrival was listed at the map's centre ten metres up -
    /// their spawn stand-in - as if they stood there. Unplaced, they are
    /// listed with no position, after everyone who has one.
    #[test]
    fn a_player_not_yet_placed_has_no_position() {
        let mut world = World::new();
        world.insert_resource(State::new(AppState::InGame));
        world.spawn((
            LocalPlayer,
            GlobalTransform::from(Transform::from_xyz(0.0, 1.0, 0.0)),
        ));
        world.spawn((
            peer(Some("did:plc:asleep")),
            PeerResolve::default(),
            GlobalTransform::from(Transform::from_xyz(0.0, 10.0, 0.0)),
        ));
        world.spawn((
            peer(Some("did:plc:here")),
            PeerResolve {
                placed: true,
                ..default()
            },
            GlobalTransform::from(Transform::from_xyz(30.0, 1.0, 0.0)),
        ));

        let status = snapshot(&mut world);

        let peers = status["peers"].as_array().expect("peers");
        assert_eq!(peers[0]["did"], "did:plc:here", "the placed one first");
        assert_eq!(peers[1]["did"], "did:plc:asleep");
        assert_eq!(peers[1]["placed"], false);
        assert!(peers[1]["position"].is_null(), "{}", peers[1]);
        assert!(peers[1]["distance_m"].is_null(), "{}", peers[1]);
    }

    /// Each placed player says which way they face, as the agent's own
    /// `facing` does (#1437); one not yet placed has no facing to give.
    #[test]
    fn a_snapshot_says_which_way_each_placed_player_faces() {
        let mut world = World::new();
        world.insert_resource(State::new(AppState::InGame));
        world.spawn((
            LocalPlayer,
            GlobalTransform::from(Transform::from_xyz(0.0, 1.0, 0.0)),
        ));
        world.spawn((
            peer(Some("did:plc:east")),
            PeerResolve {
                placed: true,
                ..default()
            },
            GlobalTransform::from(
                Transform::from_xyz(5.0, 1.0, 0.0).looking_to(Vec3::new(1.0, -0.3, 1.0), Vec3::Y),
            ),
        ));
        world.spawn((
            peer(Some("did:plc:asleep")),
            PeerResolve::default(),
            GlobalTransform::from(Transform::from_xyz(0.0, 10.0, 0.0)),
        ));

        let status = snapshot(&mut world);

        let peers = status["peers"].as_array().expect("peers");
        assert_eq!(peers[0]["did"], "did:plc:east");
        assert_eq!(
            peers[0]["facing"],
            json!([0.71, 0.71]),
            "level and unit, pitch dropped"
        );
        assert!(peers[1]["facing"].is_null(), "{}", peers[1]);
    }

    /// Before the world is loaded there is no body: the snapshot says so with
    /// nulls rather than inventing a pose.
    #[test]
    fn a_snapshot_before_the_world_has_no_pose() {
        let mut world = World::new();
        world.insert_resource(State::new(AppState::Loading));

        let status = snapshot(&mut world);

        assert_eq!(status["state"], "loading");
        assert!(status["position"].is_null());
        assert!(status["account"].is_null());
        assert_eq!(status["peers"], json!([]));
    }

    /// No admin: `status` says the agent hears nobody, and why, so an agent
    /// that expected chat knows it was never going to come.
    #[test]
    fn a_snapshot_without_an_admin_says_chat_is_off_and_why() {
        let mut world = World::new();
        world.insert_resource(State::new(AppState::InGame));

        let status = snapshot(&mut world);

        assert!(status["admin"].is_null());
        assert_eq!(status["chat"]["hears"], "nobody");
        assert!(
            status["chat"]["why"]
                .as_str()
                .is_some_and(|why| why.contains("--admin")),
            "{}",
            status["chat"]
        );
    }

    /// THE CASE THAT ASKED FOR THIS: an agent walked straight into its own
    /// world's gateway and could only report `stuck`. With the seeded world
    /// the agent actually has, `nearby` names the gateway and the monument
    /// where they are drawn, nearest first, and leaves the ground out.
    #[test]
    fn nearby_names_what_is_in_the_way_and_leaves_the_ground_out() {
        let record = crate::worlds::build_room_for_did("did:plc:nearby");
        let index_of = |name: &str| {
            record
                .placements
                .iter()
                .position(|p| {
                    matches!(p, Placement::Absolute { generator_ref, .. } if generator_ref == name)
                })
                .unwrap_or_else(|| panic!("a seeded {name}"))
        };
        let (gateway, monument, terrain) = (
            index_of("social_gateway"),
            index_of("owner_monument"),
            index_of("base_terrain"),
        );
        let mut world = World::new();
        world.insert_resource(State::new(AppState::InGame));
        world.insert_resource(LiveRoomRecord(record));
        world.insert_resource(CurrentRoomDid("did:plc:nearby".into()));
        world.spawn((
            LocalPlayer,
            GlobalTransform::from(Transform::from_xyz(0.0, 0.0, 0.0).looking_to(Vec3::Z, Vec3::Y)),
        ));
        let at = |x: f32, z: f32| GlobalTransform::from(Transform::from_xyz(x, 0.0, z));
        world.spawn((PlacementMarker(gateway), at(0.0, 10.0)));
        world.spawn((PlacementMarker(monument), at(3.0, 0.0)));
        world.spawn((PlacementMarker(terrain), at(0.0, 0.0)));
        world.spawn((PlacementMarker(gateway), at(0.0, NEARBY_RADIUS_M + 1.0)));

        let status = snapshot(&mut world);

        let nearby = status["nearby"].as_array().expect("nearby");
        let names: Vec<&str> = nearby.iter().filter_map(|t| t["name"].as_str()).collect();
        assert_eq!(names, ["owner_monument", "social_gateway"], "{nearby:?}");
        assert_eq!(
            nearby[0]["right_m"], -3.0,
            "to the left of a body facing +Z"
        );
        assert_eq!(nearby[1]["kind"], "gateway");
        assert_eq!(nearby[1]["ahead_m"], 10.0);
        assert!(
            nearby.iter().all(|t| t["named_by"] == "did:plc:nearby"),
            "every name says whose it is: {nearby:?}"
        );
    }

    /// An agent is told where it can sit down, how to stand there, and whether it does.
    #[test]
    fn a_seat_is_told_with_the_way_to_sit_on_it() {
        use crate::life::seats::{Place, Seats};
        let mut world = World::new();
        world.insert_resource(State::new(AppState::InGame));
        world.spawn((
            LocalPlayer,
            GlobalTransform::from(Transform::from_xyz(0.0, 1.0, 0.0).looking_to(Vec3::Z, Vec3::Y)),
        ));
        let bench = |z: f32| Place {
            at: Vec3::new(0.0, 0.45, z),
            looks: Vec2::X,
            before: Vec2::new(0.46, z),
            lies: None,
            in_a_row: false,
        };
        world.insert_resource(Seats::with(vec![bench(8.0), bench(3.0), bench(60.0)]));
        let status = snapshot(&mut world);
        let seats = status["seats"].as_array().expect("seats");
        assert_eq!(seats.len(), 2, "the far one is not told of: {seats:?}");
        assert_eq!(seats[0]["stand_at"], json!([0.46, 3.0]));
        assert_eq!(seats[0]["face_deg"], 90.0, "east is +X");
        assert_eq!(seats[0]["to"], "sit");
        assert_eq!(status["seated"], false);
        assert_eq!(status["living"], json!([]));
    }

    /// #1990, from the slice A critic: the play kit's pieces are listed under
    /// words of their own - never `zone`, which `status.zone` holds - with
    /// their course or hunt, found anywhere in a placed tree, and whether
    /// this build runs them.
    #[test]
    fn nearby_names_course_zones_and_collectibles_with_their_course_and_hunt() {
        use crate::for_tests::{absolute, record, token};
        use crate::pds::{CollectibleParams, ZoneParams};
        let gate = Generator::from_kind(GeneratorKind::Zone(ZoneParams {
            course: "ridge".into(),
            role: ZoneRole::Gate,
            order: 3,
            vehicles: ZoneVehicles::Car,
            ..Default::default()
        }));
        // An arch round a start, two pieces deep, and a pedestal with two
        // tokens.
        let mut arch = Generator::default_cuboid();
        let mut post = Generator::default_cuboid();
        post.children
            .push(Generator::from_kind(GeneratorKind::Zone(ZoneParams {
                course: "ridge".into(),
                role: ZoneRole::Start,
                ..Default::default()
            })));
        arch.children.push(post);
        let mut pedestal = Generator::default_cuboid();
        pedestal.children.push(token("gold"));
        pedestal
            .children
            .push(Generator::from_kind(GeneratorKind::Collectible(
                CollectibleParams {
                    hunt: "gold".into(),
                    token: CollectibleToken::Gem,
                    ..Default::default()
                },
            )));
        let unnamed = token("");
        let record = record(
            vec![
                ("gate", gate),
                ("arch", arch),
                ("pedestal", pedestal),
                ("unnamed", unnamed),
            ],
            vec![
                absolute("gate"),
                absolute("arch"),
                absolute("pedestal"),
                absolute("unnamed"),
            ],
        );
        let mut world = World::new();
        world.insert_resource(State::new(AppState::InGame));
        world.insert_resource(LiveRoomRecord(record));
        // #2021: the pedestal is hidden by a game; nothing else is.
        world.insert_resource(crate::play::rules::HiddenPieces::of(&[(
            "pedestal", "Escape",
        )]));
        world.spawn((
            LocalPlayer,
            GlobalTransform::from(Transform::from_xyz(0.0, 0.0, 0.0).looking_to(Vec3::Z, Vec3::Y)),
        ));
        for index in 0..4 {
            world.spawn((
                PlacementMarker(index),
                GlobalTransform::from(Transform::from_xyz(0.0, 0.0, 5.0 + index as f32)),
            ));
        }

        let nearby = snapshot(&mut world)["nearby"].clone();

        assert_eq!(
            nearby[0],
            json!({
                "name": "gate", "named_by": null, "kind": "course_zone",
                "role": "gate", "course": "ridge", "order": 3, "vehicles": "car", "runs": true,
                "position": [0.0, 0.0, 5.0], "distance_m": 5.0, "ahead_m": 5.0, "right_m": 0.0,
            })
        );
        assert_eq!(nearby[1]["kind"], "course_zone", "found two parts deep");
        assert_eq!(nearby[1]["role"], "start");
        assert!(
            nearby[1]["order"].is_null(),
            "a start has no order: {}",
            nearby[1]
        );
        assert!(nearby[1]["vehicles"].is_null(), "any body is left out");
        assert_eq!(nearby[2]["kind"], "collectible");
        assert_eq!(nearby[2]["hunt"], "gold");
        assert_eq!(nearby[2]["token"], "coin");
        assert_eq!(nearby[2]["more_pieces"], 1);
        assert_eq!(nearby[2]["hidden"], true, "a piece a game hides says so");
        assert!(nearby[3].get("hidden").is_none(), "{}", nearby[3]);
        assert_eq!(nearby[3]["kind"], "collectible");
        assert_eq!(nearby[3]["runs"], false, "a piece of no hunt runs nothing");
    }

    /// #1990: `status.play` reads the run panel's own state - the run going,
    /// the hunts, the last finish while it is held - and is `null` outside a
    /// world.
    #[test]
    fn play_reports_the_run_the_hunts_and_the_last_finish() {
        use crate::play::hud::{Held, PanelHold};
        use crate::play::{HuntProgress, PlayProgress, RunProgress};
        let mut world = World::new();
        world.insert_resource(State::new(AppState::InGame));
        assert!(snapshot(&mut world)["play"].is_null());
        world.insert_resource(PlayProgress {
            run: Some(RunProgress {
                course: "ridge".into(),
                passed: 2,
                gates: 4,
                next_gate: Some(3),
                seconds: 12.345,
            }),
            hunts: vec![HuntProgress {
                hunt: "gold".into(),
                found: 4,
                pieces: 12,
                seconds: 30.0,
                complete: false,
            }],
            timers: Vec::new(),
        });
        world.insert_resource(PanelHold {
            finish: Some(Held {
                name: "dash".into(),
                ms: 41_230,
                outcome: Some(crate::play::best::BestOutcome::NotBetter { best: 40_000 }),
                until: 0.0,
            }),
            hunts: Vec::new(),
        });
        assert_eq!(
            snapshot(&mut world)["play"],
            json!({
                "run": {"course": "ridge", "passed": 2, "gates": 4, "next_gate": 3,
                        "seconds": 12.35},
                "hunts": [{"hunt": "gold", "found": 4, "pieces": 12, "seconds": 30.0,
                           "complete": false}],
                "finished": {"course": "dash", "seconds": 41.23, "new_best": false},
                "timers": [], "hidden": [],
            })
        );

        // #2021: the timers of the world's games running, and the pieces
        // they hide, each with its game.
        world.resource_mut::<PlayProgress>().timers = vec![crate::play::TimerProgress {
            timer: "fuse".into(),
            seconds_left: 7.25,
        }];
        world.insert_resource(crate::play::rules::HiddenPieces::of(&[
            ("door", "Escape"),
            ("key", "Garden"),
        ]));
        let play = snapshot(&mut world)["play"].clone();
        assert_eq!(
            play["timers"],
            json!([{"timer": "fuse", "seconds_left": 7.25}])
        );
        assert_eq!(
            play["hidden"],
            json!([{"piece": "door", "game": "Escape"}, {"piece": "key", "game": "Garden"}])
        );
    }

    /// A world with the seeded social gateway at `gateway`'s index, and the
    /// agent's body touching `touching`.
    fn standing_in(touching: impl FnOnce(&mut World, usize) -> Vec<Entity>) -> World {
        let record = crate::worlds::build_room_for_did("did:plc:zones");
        let gateway = record
            .placements
            .iter()
            .position(|p| {
                matches!(p, Placement::Absolute { generator_ref, .. } if generator_ref == "social_gateway")
            })
            .expect("a seeded gateway");
        let mut world = World::new();
        world.insert_resource(State::new(AppState::InGame));
        world.insert_resource(LiveRoomRecord(record));
        let touched = touching(&mut world, gateway);
        world.spawn((
            LocalPlayer,
            GlobalTransform::default(),
            CollidingEntities(touched.into_iter().collect()),
        ));
        world
    }

    /// THE CASE THAT ASKED FOR THIS (#1452): the admin found the agent's own
    /// gateway did nothing, and the agent, landed in its zone, could tell
    /// neither whether it stood in it nor whether the game had made anything
    /// of it. It names the gateway it stands in, and what became of its list
    /// of destinations.
    #[test]
    fn a_body_in_a_gateway_names_it_and_whether_its_picker_is_up() {
        let mut world = standing_in(|world, gateway| {
            let ground = world.spawn(PlacementUnit(0)).id();
            let marker = GatewayMarker {
                size: Vec3::new(2.0, 3.0, 0.2),
            };
            let zone = world.spawn((marker, PlacementUnit(gateway))).id();
            vec![ground, zone]
        });

        assert_eq!(
            snapshot(&mut world)["zone"],
            json!({ "kind": "gateway", "name": "social_gateway", "picker": "not_open" })
        );
        world.insert_resource(GatewayPicker::default());
        assert_eq!(snapshot(&mut world)["zone"]["picker"], "open");
        world.remove_resource::<GatewayPicker>();
        world.insert_resource(GatewayDismissed);
        assert_eq!(snapshot(&mut world)["zone"]["picker"], "dismissed");
    }

    /// Standing in front of a gateway counts, a body's length from its pane
    /// (#2074), and standing behind it does not.
    #[test]
    fn a_body_in_front_of_a_gateway_is_at_it() {
        for (ahead, at_it) in [(1.5, true), (-1.5, false), (4.5, false)] {
            let mut world = standing_in(|world, gateway| {
                let marker = GatewayMarker {
                    size: Vec3::new(2.0, 3.0, 0.2),
                };
                // Its front is its -Z, so the body at the origin is `ahead`.
                let at = GlobalTransform::from_xyz(0.0, 0.6, ahead);
                world.spawn((marker, at, PlacementUnit(gateway)));
                Vec::new()
            });
            let zone = snapshot(&mut world)["zone"].clone();
            assert_eq!(zone["kind"] == "gateway", at_it, "{ahead}: {zone}");
        }
    }

    /// A portal is a way out too, with no picker: it takes the body away.
    #[test]
    fn a_body_in_a_portal_names_it() {
        let mut world = standing_in(|world, _| {
            let portal = PortalMarker {
                target_did: "did:plc:elsewhere".into(),
                target_pos: Vec3::ZERO,
            };
            vec![
                world
                    .spawn((portal, PlacementUnit(PlacementUnit::NONE)))
                    .id(),
            ]
        });

        assert_eq!(
            snapshot(&mut world)["zone"],
            json!({ "kind": "portal", "name": null })
        );
    }

    /// Touching the ground and a wall is standing in no way out at all.
    #[test]
    fn a_body_touching_only_solid_things_stands_in_no_zone() {
        let mut world = standing_in(|world, _| vec![world.spawn(PlacementUnit(0)).id()]);

        assert!(snapshot(&mut world)["zone"].is_null());
    }
}
