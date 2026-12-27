//! The commands that talk to a running agent (#1416-#1422): each sends one
//! request over the control socket and prints the answer; `walk-to --wait`,
//! `travel --wait`, `save --wait` and `load --wait` then follow the event
//! log to the end of what they started.

use std::process::ExitCode;

use crate::config;

use super::cli::{
    AvatarAction, AvatarArgs, CatalogueArgs, DetachArgs, DriveArgs, EventsArgs, FaceArgs,
    FollowArgs, GiftAction, GiftArgs, JsonAction, LayArgs, LoadArgs, LookArgs, MoveArgs,
    OpeningsArgs, PlaceArgs, PlacementsArgs, PlayAction, PlayArgs, RecordJsonArgs, RemoveArgs,
    RenewFireArgs, SaveArgs, ShapeAction, ShapeArgs, ShapeNumberArgs, ThroughArgs, TravelArgs,
    UiAction, UiArgs, WalkToArgs, WorldAction, WorldArgs,
};
use super::control::protocol::{
    DriveSegment, LookSpec, Request, Response, SaveAnswer, ShapeNumbers, ShapeRequest, UnsavedEdits,
};
use super::{control, find_session, print_json, resolve_name, session_file};

pub(super) fn watch_events(args: EventsArgs) -> Result<ExitCode, String> {
    ask(
        args.account.name.as_deref(),
        Request::Events {
            since: args.since,
            wait_secs: args.wait,
        },
    )
}

/// Send `request` to the running agent and print its answer. A refused
/// request exits non-zero, with the reason in the printed answer.
pub(super) fn ask(account: Option<&str>, request: Request) -> Result<ExitCode, String> {
    let response = control::client::call(&socket_for(account)?, &request)?;
    print_response(&response)
}

/// The control socket of the agent `account` names.
///
/// With no saved session at all, the one agent that can be running is the
/// offline one, so that is who is meant; an offline agent standing in as
/// another identity is named by its DID.
fn socket_for(account: Option<&str>) -> Result<std::path::PathBuf, String> {
    control::socket_path(&agent_did(account)?)
}

/// The DID of the agent `account` names - see [`socket_for`].
fn agent_did(account: Option<&str>) -> Result<String, String> {
    match find_session(account) {
        Ok((_, session)) => Ok(session.did),
        Err(_) if account.is_none() && !has_saved_sessions() => Ok(config::OFFLINE_DID.to_owned()),
        Err(_) if account.is_some_and(|name| name.trim().starts_with("did:")) => {
            Ok(account.unwrap_or_default().trim().to_owned())
        }
        Err(e) => Err(e),
    }
}

fn has_saved_sessions() -> bool {
    session_file::SessionStore::platform()
        .and_then(|store| store.list())
        .is_ok_and(|listing| !listing.sessions.is_empty() || !listing.problems.is_empty())
}

fn print_response(response: &Response) -> Result<ExitCode, String> {
    let json = serde_json::to_value(response).map_err(|e| format!("encoding: {e}"))?;
    print_json(&json)?;
    Ok(if response.ok {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    })
}

/// Start a walk; with `--wait`, follow the event log from the moment it
/// started until this walk's `movement_ended` arrives, and print that. A
/// player for a target walks to them instead (#1456).
pub(super) fn walk_to(args: WalkToArgs) -> Result<ExitCode, String> {
    let account = args.account.name.as_deref();
    match args.target.as_slice() {
        [x, z] => {
            let request = Request::WalkTo {
                x: metres(x)?,
                z: metres(z)?,
                run: args.run,
                low: args.low,
            };
            move_and_wait(account, &request, args.wait)
        }
        [player] => walk_to_player(account, player, &args),
        _ => Err("walk-to takes a point's x and z, or a player".to_owned()),
    }
}

/// Go through an opening (#2113). The other side is asked first: a world that
/// lets nobody in, or an opening there that is too small, is then said before
/// the agent has taken a step.
pub(super) fn through(args: ThroughArgs) -> Result<ExitCode, String> {
    let account = args.account.name.as_deref();
    let socket = socket_for(account)?;
    let until = std::time::Instant::now() + config::OPENING_ASK_WAIT;
    while std::time::Instant::now() < until {
        let told = control::client::call(&socket, &Request::Openings { of: None })?;
        let asking = told.result.as_ref().is_some_and(|told| {
            told["openings"].as_array().is_some_and(|openings| {
                openings.iter().any(|opening| {
                    opening["name"] == args.name.as_str() && opening["open"].is_null()
                })
            })
        });
        if !asking {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(500));
    }
    let request = Request::Through {
        name: args.name,
        run: args.run,
    };
    move_and_wait(account, &request, args.wait)
}

/// Start a drive (#1527): each `KEYS@SECONDS` segment held in turn; with
/// `--wait`, follow the event log to its `movement_ended`, which carries the
/// run's report, and print that.
pub(super) fn drive(args: DriveArgs) -> Result<ExitCode, String> {
    let segments = args
        .segments
        .iter()
        .map(|raw| drive_segment(raw))
        .collect::<Result<Vec<_>, _>>()?;
    move_and_wait(
        args.account.name.as_deref(),
        &Request::Drive { segments },
        args.wait,
    )
}

/// One `KEYS@SECONDS` segment: keys joined by `+`, `none` (any case) or
/// nothing for none. The names and the time are the daemon's to check.
fn drive_segment(raw: &str) -> Result<DriveSegment, String> {
    let (keys, secs) = raw
        .rsplit_once('@')
        .ok_or_else(|| format!("{raw:?} is not KEYS@SECONDS (W@2, W+D@0.5, none@1)"))?;
    let secs = secs
        .trim()
        .parse::<f32>()
        .map_err(|_| format!("{raw:?}: {secs:?} is not a number of seconds"))?;
    let keys = keys.trim();
    let keys = if keys.is_empty() || keys.eq_ignore_ascii_case("none") {
        Vec::new()
    } else {
        keys.split('+').map(|key| key.trim().to_owned()).collect()
    };
    Ok(DriveSegment { keys, secs })
}

fn metres(raw: &str) -> Result<f32, String> {
    raw.trim()
        .parse::<f32>()
        .map_err(|_| format!("{raw:?} is not a number of metres"))
}

/// "Come here" (#1456): walk to `distance` short of where `player` stands,
/// on the line from the agent, then turn to face them - waiting for both,
/// since the turn can only follow the walk. Already that close, it only
/// turns; a walk halted or cut short by another command turns no further.
fn walk_to_player(
    account: Option<&str>,
    player: &str,
    args: &WalkToArgs,
) -> Result<ExitCode, String> {
    let WalkToArgs {
        distance, run, low, ..
    } = *args;
    let (did, _) = resolve_name(player)?;
    let socket = socket_for(account)?;
    let answered = control::client::call(&socket, &Request::Status)?;
    let status = match answered.result.clone() {
        Some(status) if answered.ok => status,
        _ => return print_response(&answered),
    };
    let me = xz(&status["position"]).ok_or("the agent is not standing in a world yet")?;
    let peer = status["peers"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|peer| peer["did"] == did.as_str())
        .ok_or_else(|| format!("{player} is not in this world"))?;
    let them = xz(&peer["position"]).ok_or_else(|| {
        format!(
            "{player} has not been placed yet - no movement has reached the agent from them, \
             as from a browser tab asleep since they arrived; `agent follow` waits for them"
        )
    })?;
    let mut answer = serde_json::json!({ "to": { "did": did, "handle": peer["handle"] } });
    if let Some([x, z]) = stand_off(me, them, distance) {
        let walked = match run_movement(&socket, &Request::WalkTo { x, z, run, low })? {
            Ok(walked) => walked,
            Err(refused) => return print_response(&refused),
        };
        let cut_short = walked["outcome"] == "halted" || walked["outcome"] == "replaced";
        answer["walk"] = walked;
        if cut_short {
            return print_response(&Response::success(answer));
        }
    }
    let turn = Request::Face {
        did: Some(did),
        at: None,
    };
    answer["face"] = match run_movement(&socket, &turn)? {
        Ok(faced) => faced,
        Err(refused) => return print_response(&refused),
    };
    print_response(&Response::success(answer))
}

/// A position's ground-plane `[x, z]`, if it has one.
fn xz(position: &serde_json::Value) -> Option<[f32; 2]> {
    Some([
        position.get(0)?.as_f64()? as f32,
        position.get(2)?.as_f64()? as f32,
    ])
}

/// Where to stand to be `distance` short of `them` on the line from `me` -
/// or `None` when `me` is already that close.
fn stand_off(me: [f32; 2], them: [f32; 2], distance: f32) -> Option<[f32; 2]> {
    let (dx, dz) = (them[0] - me[0], them[1] - me[1]);
    let gap = dx.hypot(dz);
    if gap <= distance {
        return None;
    }
    let k = (gap - distance) / gap;
    Some([me[0] + dx * k, me[1] + dz * k])
}

/// Follow a player - by DID, or a handle looked up here - and with `--wait`,
/// wait for the follow to end.
pub(super) fn follow(args: FollowArgs) -> Result<ExitCode, String> {
    let (did, _) = resolve_name(&args.peer)?;
    let request = Request::Follow {
        did,
        distance: Some(args.distance),
        run: args.run,
        standing: args.standing,
    };
    move_and_wait(args.account.name.as_deref(), &request, args.wait)
}

/// Turn toward a point (two numbers) or a player (anything else).
pub(super) fn face(args: FaceArgs) -> Result<ExitCode, String> {
    let request = match args.target.as_slice() {
        [x, z] => Request::Face {
            did: None,
            at: Some([metres(x)?, metres(z)?]),
        },
        [player] => Request::Face {
            did: Some(resolve_name(player)?.0),
            at: None,
        },
        _ => return Err("face takes a player, or a point's x and z".to_owned()),
    };
    move_and_wait(args.account.name.as_deref(), &request, args.wait)
}

/// Start a movement; with `wait`, follow the event log from the moment it
/// started until its `movement_ended` arrives, and print that instead. A
/// movement that had nothing to do (a turn already facing) has no goal to
/// wait for, and its answer is printed as it is.
fn move_and_wait(account: Option<&str>, request: &Request, wait: bool) -> Result<ExitCode, String> {
    let socket = socket_for(account)?;
    if !wait {
        return print_response(&control::client::call(&socket, request)?);
    }
    match run_movement(&socket, request)? {
        Ok(ended) => print_response(&Response::success(ended)),
        Err(refused) => print_response(&refused),
    }
}

/// Start a movement and follow the event log until its `movement_ended`,
/// which it returns - or the start's own answer, for a movement that had
/// nothing to do (a turn already facing) and so no goal to wait for. A
/// refused start comes back as `Err`, to be printed as it is.
fn run_movement(
    socket: &std::path::Path,
    request: &Request,
) -> Result<Result<serde_json::Value, Response>, String> {
    let started = control::client::call(socket, request)?;
    let result = match started.result.clone() {
        Some(result) if started.ok => result,
        _ => return Ok(Err(started)),
    };
    let Some(goal_id) = result["goal_id"].as_u64() else {
        return Ok(Ok(result));
    };
    let since = result["events_seq"]
        .as_u64()
        .ok_or("the movement has no events_seq")?;
    wait_for_event(socket, since, config::WALK_WAIT, |event| {
        event["kind"] == "movement_ended" && event["goal_id"].as_u64() == Some(goal_id)
    })
    .map(Ok)
    .map_err(|waited| {
        format!(
            "the movement had not ended after {} minutes; it goes on, and `agent halt` \
             stops it",
            waited.as_secs() / 60
        )
    })
}

/// Follow the event log from `since` until an event `ends` accepts, and
/// return it - or the wait, if `patience` runs out first.
fn wait_for_event(
    socket: &std::path::Path,
    mut since: u64,
    patience: std::time::Duration,
    ends: impl Fn(&serde_json::Value) -> bool,
) -> Result<serde_json::Value, std::time::Duration> {
    let deadline = std::time::Instant::now() + patience;
    while std::time::Instant::now() < deadline {
        let asked = Request::Events {
            since,
            wait_secs: config::MAX_EVENT_WAIT.as_secs(),
        };
        let Ok(response) = control::client::call(socket, &asked) else {
            break;
        };
        let Some(batch) = response.result else {
            break;
        };
        if batch["restarted"] == true {
            break;
        }
        let found = batch["events"]
            .as_array()
            .into_iter()
            .flatten()
            .find(|e| ends(e));
        if let Some(found) = found {
            return Ok(found.clone());
        }
        since = batch["next"].as_u64().unwrap_or(since);
    }
    Err(patience)
}

/// Start a trip - to `home`, a DID or a handle - and with `--wait`, follow it
/// to its arrival or failure.
pub(super) fn travel(args: TravelArgs) -> Result<ExitCode, String> {
    let account = args.account.name.as_deref();
    let socket = socket_for(account)?;
    let (room_did, label) = destination(account, &args.to)?;
    let unsaved = if args.discard_edits {
        UnsavedEdits::Discard
    } else if args.save_edits {
        UnsavedEdits::Save
    } else {
        UnsavedEdits::Refuse
    };
    let started = control::client::call(
        &socket,
        &Request::Travel {
            room_did: room_did.clone(),
            label,
            unsaved,
        },
    )?;
    let Some(result) = started.result.as_ref().filter(|_| args.wait && started.ok) else {
        return print_response(&started);
    };
    let since = result["events_seq"]
        .as_u64()
        .ok_or("the trip has no events_seq")?;
    let ended = wait_for_event(&socket, since, config::TRAVEL_WAIT, |event| {
        (event["kind"] == "entered_world" && event["room_did"] == room_did.as_str())
            || (event["kind"] == "travel_failed" && event["to_did"] == room_did.as_str())
    })
    .map_err(|waited| {
        format!(
            "the trip had not ended after {} minutes",
            waited.as_secs() / 60
        )
    })?;
    print_response(&Response::success(ended))
}

/// Take a picture. `--out` is made absolute here, against this command's own
/// directory: the daemon that writes the file was started from another.
pub(super) fn look(args: LookArgs) -> Result<ExitCode, String> {
    let out = args
        .out
        .map(|path| {
            std::path::absolute(&path).map_err(|e| format!("--out {}: {e}", path.display()))
        })
        .transpose()?;
    let at = args.at.as_deref().map(|at| [at[0], at[1]]);
    ask(
        args.account.name.as_deref(),
        Request::Look(LookSpec {
            view: args.view,
            heading_deg: args.heading,
            at,
            out,
        }),
    )
}

/// Whose world `to` names, as a DID, and what the operator called it.
fn destination(account: Option<&str>, to: &str) -> Result<(String, Option<String>), String> {
    let to = to.trim();
    if to.eq_ignore_ascii_case("home") {
        return Ok((agent_did(account)?, Some("home".to_owned())));
    }
    let (did, handle) = resolve_name(to)?;
    Ok((did, handle.map(|handle| format!("@{handle}"))))
}

/// The placements in the agent's world.
pub(super) fn placements(args: PlacementsArgs) -> Result<ExitCode, String> {
    ask(
        args.account.name.as_deref(),
        Request::Placements {
            within_m: args.within,
        },
    )
}

/// The catalogue, or the entries matching a search.
pub(super) fn catalogue(args: CatalogueArgs) -> Result<ExitCode, String> {
    ask(
        args.account.name.as_deref(),
        Request::Catalogue {
            search: args.search,
        },
    )
}

pub(super) fn place(args: PlaceArgs) -> Result<ExitCode, String> {
    ask(
        args.account.name.as_deref(),
        Request::Place {
            slug: args.slug,
            at: args.at.as_deref().map(|at| [at[0], at[1]]),
            yaw_deg: args.yaw,
            inventory: args.inventory,
        },
    )
}

pub(super) fn lay(args: LayArgs) -> Result<ExitCode, String> {
    ask(
        args.account.name.as_deref(),
        Request::Lay {
            what: args.what,
            again: args.again,
            points: args
                .points
                .as_deref()
                .map(|text| line_points(text, 2))
                .transpose()?,
            every: args.every,
        },
    )
}

pub(super) fn shape(args: ShapeArgs) -> Result<ExitCode, String> {
    let numbers = |numbers: &ShapeNumberArgs| ShapeNumbers {
        width: numbers.width,
        sides: numbers.sides,
        height: numbers.height,
        weathered: numbers.weathered,
        seed: numbers.seed,
        made: numbers.made.clone(),
        end: numbers.end.clone(),
    };
    let (account, action) = match args.action {
        ShapeAction::List(account) => (account, ShapeRequest::List),
        ShapeAction::Add(add) => (
            add.account,
            ShapeRequest::Add {
                kind: add.kind,
                points: line_points(&add.points, 1)?,
                numbers: numbers(&add.numbers),
                leave: add.numbers.leave,
            },
        ),
        ShapeAction::Move(change) => (
            change.account,
            ShapeRequest::Move {
                index: change.index,
                to: change.to.as_deref().map(|to| [to[0], to[1]]),
                points: change
                    .points
                    .as_deref()
                    .map(|text| line_points(text, 1))
                    .transpose()?,
                numbers: numbers(&change.numbers),
                leave: change.numbers.leave,
            },
        ),
        ShapeAction::Remove(remove) => (
            remove.account,
            ShapeRequest::Remove {
                index: remove.index,
                leave: remove.leave,
            },
        ),
    };
    ask(account.name.as_deref(), Request::Shape { action })
}

/// The points of a line as they are written, `least` of them at least:
/// "0,0 12,0 12,-8".
fn line_points(text: &str, least: usize) -> Result<Vec<[f32; 2]>, String> {
    text.split_whitespace()
        .map(|point| {
            let (x, z) = point.split_once(',')?;
            Some([x.parse().ok()?, z.parse().ok()?])
        })
        .collect::<Option<Vec<_>>>()
        .filter(|points| points.len() >= least)
        .ok_or_else(|| {
            let many = if least > 1 { "two" } else { "one" };
            format!("--points takes {many} or more points, as x,z in metres: \"0,0 12,0 12,-8\"")
        })
}

pub(super) fn move_placement(args: MoveArgs) -> Result<ExitCode, String> {
    let index = args.index.index;
    let (x, z, yaw_deg) = (args.x, args.z, args.yaw);
    ask(
        args.account.name.as_deref(),
        match args.index.copy {
            None => Request::Move {
                index,
                x,
                z,
                yaw_deg,
            },
            Some(copy) => Request::MoveCopy {
                index,
                copy,
                x,
                z,
                yaw_deg,
            },
        },
    )
}

pub(super) fn remove(args: RemoveArgs) -> Result<ExitCode, String> {
    let index = args.index.index;
    ask(
        args.account.name.as_deref(),
        match args.index.copy {
            None => Request::Remove { index },
            Some(copy) => Request::RemoveCopy { index, copy },
        },
    )
}

pub(super) fn detach(args: DetachArgs) -> Result<ExitCode, String> {
    let copy = args
        .copy
        .copy
        .ok_or_else(|| "detach takes a copy, as N.c: copy c of the set at N".to_owned())?;
    ask(
        args.account.name.as_deref(),
        Request::Detach {
            index: args.copy.index,
            copy,
        },
    )
}

pub(super) fn renew_fire(args: RenewFireArgs) -> Result<ExitCode, String> {
    ask(
        args.account.name.as_deref(),
        Request::RenewFire { index: args.index },
    )
}

/// The records with JSON commands.
#[derive(Clone, Copy, Debug)]
pub(super) enum JsonRecord {
    Room,
    Avatar,
}

/// `room get|set` and `avatar get|set`. A value is JSON - given on the
/// command line, or read from a file here - and goes to the agent as JSON,
/// so a value that is not JSON never leaves this command.
pub(super) fn record_json(record: JsonRecord, args: RecordJsonArgs) -> Result<ExitCode, String> {
    match args.action {
        JsonAction::Get(get) => {
            let pointer = get.pointer.unwrap_or_default();
            let request = match record {
                JsonRecord::Room => Request::RoomGet { pointer },
                JsonRecord::Avatar => Request::AvatarGet { pointer },
            };
            ask(get.account.name.as_deref(), request)
        }
        JsonAction::Set(set) => {
            let text = match (set.value, set.file) {
                (Some(value), _) => value,
                (None, Some(path)) => std::fs::read_to_string(&path)
                    .map_err(|e| format!("{}: {e}", path.display()))?,
                (None, None) => return Err("set takes a value, or --file".to_owned()),
            };
            let value: serde_json::Value = serde_json::from_str(&text).map_err(|e| {
                format!("the value is not JSON ({e}); a string needs its quotes, as in '\"text\"'")
            })?;
            let pointer = set.pointer;
            let request = match record {
                JsonRecord::Room => Request::RoomSet { pointer, value },
                JsonRecord::Avatar => Request::AvatarSet { pointer, value },
            };
            ask(set.account.name.as_deref(), request)
        }
    }
}

/// Start a save; with `--wait`, follow the event log from the moment it
/// started until it lands or fails, and print that.
pub(super) fn save(args: SaveArgs) -> Result<ExitCode, String> {
    let record = args.record.record;
    let socket = socket_for(args.record.account.name.as_deref())?;
    let answer = match (args.keep_mine, args.take_theirs) {
        (true, _) => Some(SaveAnswer::KeepMine),
        (_, true) => Some(SaveAnswer::TakeTheirs),
        _ => None,
    };
    let request = match answer {
        Some(answer) => Request::AnswerSave { record, answer },
        None => Request::Save { record },
    };
    let started = control::client::call(&socket, &request)?;
    // Taking the other copy saves nothing, so there is nothing to wait for.
    let waits = args.wait && started.ok && answer != Some(SaveAnswer::TakeTheirs);
    let Some(result) = started.result.as_ref().filter(|_| waits) else {
        return print_response(&started);
    };
    let since = result["events_seq"]
        .as_u64()
        .ok_or("the save has no events_seq")?;
    let ended = wait_for_event(&socket, since, save_patience(result), |event| {
        (event["kind"] == "saved" || event["kind"] == "save_failed")
            && event["record"] == record.word()
    })
    .map_err(|waited| {
        format!(
            "the save had not landed after {} s; it may yet, and `agent status` says",
            waited.as_secs()
        )
    })?;
    print_response(&save_ended(ended))
}

/// How long `save --wait` follows a save that answered `started` (#1845):
/// as long as the game waits for it - the answer's `gives_up_after_secs`,
/// more than a minute for an inventory save, which reads the saved
/// inventory and may write a world - and
/// [`config::SAVE_WAIT_MARGIN`]; [`config::SAVE_WAIT`] when the
/// answer names no deadline (a daemon from before it did).
fn save_patience(started: &serde_json::Value) -> std::time::Duration {
    started["gives_up_after_secs"]
        .as_u64()
        .map_or(config::SAVE_WAIT, |secs| {
            std::time::Duration::from_secs(secs) + config::SAVE_WAIT_MARGIN
        })
}

/// What `save --wait` prints once the save has ended, wrapped as every
/// other `--wait` wraps its ending (#1442): a `saved` event as the result;
/// a `save_failed` one as a refusal, its reason the error - and the event
/// still the result, so `result.kind` reads the same either way. A refusal
/// exits non-zero, as a failed save always has.
fn save_ended(event: serde_json::Value) -> Response {
    ended(event, "save_failed", "the save did not land")
}

/// `load` (#1843): one world over the agent's own. A catalogue world lands
/// at once and the answer says so; an inventory world is fetched and lands
/// later, and with `--wait` its `world_loaded` or `world_load_failed` event
/// is printed as `save --wait` prints a save's ending.
pub(super) fn load(args: LoadArgs) -> Result<ExitCode, String> {
    let socket = socket_for(args.account.name.as_deref())?;
    let started = control::client::call(&socket, &Request::Load { name: args.item })?;
    until_it_stands(&socket, &started, args.wait)
}

/// `avatar roll` and `avatar use` (#2121) beside the avatar as JSON.
pub(super) fn avatar(args: AvatarArgs) -> Result<ExitCode, String> {
    let json = |action| record_json(JsonRecord::Avatar, RecordJsonArgs { action });
    match args.action {
        AvatarAction::Get(get) => json(JsonAction::Get(get)),
        AvatarAction::Set(set) => json(JsonAction::Set(set)),
        AvatarAction::Roll(args) => ask(
            args.account.name.as_deref(),
            Request::AvatarRoll {
                like: args.like,
                keep: args.keep,
            },
        ),
        AvatarAction::Use(args) => ask(
            args.account.name.as_deref(),
            Request::AvatarUse {
                recipe: args.recipe,
                leave_mine: args.leave_mine,
            },
        ),
    }
}

/// `world roll` and `world use` (#2119): six new worlds in words, and the
/// one of a recipe over the agent's own, which lands as a load does.
pub(super) fn new_world(args: WorldArgs) -> Result<ExitCode, String> {
    match args.action {
        WorldAction::Roll(args) => ask(
            args.account.name.as_deref(),
            Request::WorldRoll {
                like: args.like,
                keep: args.keep,
            },
        ),
        WorldAction::Use(args) => {
            let socket = socket_for(args.account.name.as_deref())?;
            let request = Request::WorldUse {
                recipe: args.recipe,
                leave_mine: args.leave_mine,
            };
            let started = control::client::call(&socket, &request)?;
            until_it_stands(&socket, &started, args.wait)
        }
    }
}

/// Print what a load answered - or, with `wait`, how it ended.
fn until_it_stands(
    socket: &std::path::Path,
    started: &Response,
    wait: bool,
) -> Result<ExitCode, String> {
    let Some(result) = started.result.as_ref().filter(|_| wait && started.ok) else {
        return print_response(started);
    };
    // Landed already: a catalogue world is built and loaded in the frame.
    let (Some(name), Some(since)) = (result["loading"].as_str(), result["events_seq"].as_u64())
    else {
        return print_response(started);
    };
    let landed = wait_for_event(socket, since, config::LOAD_WAIT, |event| {
        (event["kind"] == "world_loaded" || event["kind"] == "world_load_failed")
            && event["name"] == name
    })
    .map_err(|waited| {
        format!(
            "the world had not landed after {} s; it may yet, and `agent events` says",
            waited.as_secs()
        )
    })?;
    print_response(&load_ended(landed))
}

/// What `load --wait` prints once the load has ended - see [`save_ended`].
fn load_ended(event: serde_json::Value) -> Response {
    ended(event, "world_load_failed", "the world did not load")
}

/// What `gift accept --wait` prints once a given world has landed or not
/// (#1844) - see [`save_ended`].
fn gift_world_ended(event: serde_json::Value) -> Response {
    ended(event, "gift_world_not_landed", "the world did not land")
}

/// A waited-for ending as the answer: the event as the result, and - when
/// its kind is `failed` - a refusal too, its reason the error.
fn ended(event: serde_json::Value, failed: &str, fallback: &str) -> Response {
    if event["kind"] != failed {
        return Response::success(event);
    }
    let reason = event["reason"].as_str().unwrap_or(fallback).to_owned();
    Response {
        ok: false,
        result: Some(event),
        error: Some(reason),
    }
}

/// `gift give|accept|decline`. A gift goes to a player named by DID or by
/// handle, looked up here; with `--wait` its answer is followed on the event
/// log - a lapsed offer answers too, so the wait ends, and a world given is
/// answered once it has landed with them. An accepted world lands after its
/// answer (`fetching`), and `accept --wait` follows it to its landing.
pub(super) fn gift(args: GiftArgs) -> Result<ExitCode, String> {
    match args.action {
        GiftAction::Give(give) => {
            let (to_did, _) = resolve_name(&give.player)?;
            let socket = socket_for(give.account.name.as_deref())?;
            let started = control::client::call(
                &socket,
                &Request::GiftGive {
                    to_did,
                    item: give.item,
                },
            )?;
            let Some(result) = started.result.as_ref().filter(|_| give.wait && started.ok) else {
                return print_response(&started);
            };
            let (Some(offer_id), Some(since)) =
                (result["offered"].as_u64(), result["events_seq"].as_u64())
            else {
                return print_response(&started);
            };
            let answered = wait_for_event(&socket, since, config::GIFT_WAIT, |event| {
                event["kind"] == "gift_answered" && event["offer_id"].as_u64() == Some(offer_id)
            })
            .map_err(|waited| {
                format!(
                    "no answer to the gift after {} s; `agent events` says when it comes",
                    waited.as_secs()
                )
            })?;
            print_response(&Response::success(answered))
        }
        GiftAction::Accept(accept) => {
            let socket = socket_for(accept.offer.account.name.as_deref())?;
            let offer_id = accept.offer.offer_id;
            let started = control::client::call(&socket, &Request::GiftAccept { offer_id })?;
            let Some(result) = started
                .result
                .as_ref()
                .filter(|_| accept.wait && started.ok)
            else {
                return print_response(&started);
            };
            // Landed already: anything but a world lands with the answer.
            let (Some(_), Some(since)) =
                (result["fetching"].as_str(), result["events_seq"].as_u64())
            else {
                return print_response(&started);
            };
            let landed = wait_for_event(&socket, since, config::GIFT_WAIT, |event| {
                ends_given_world(event, offer_id, result)
            })
            .map_err(|waited| {
                format!(
                    "the world had not landed after {} s; it may yet, and `agent events` says",
                    waited.as_secs()
                )
            })?;
            print_response(&gift_world_ended(landed))
        }
        GiftAction::Decline(offer) => ask(
            offer.account.name.as_deref(),
            Request::GiftDecline {
                offer_id: offer.offer_id,
            },
        ),
    }
}

/// Whether `event` ends the wait for the world `gift accept` of `offer_id`
/// answered `accepted` for: its landing or its failure, for that offer -
/// by id, and by when it arrived (#1845). An admin who signs in again
/// counts their offer ids from 0 again, so a first world still fetching
/// and a second offered since can share an id; only the arrival tells
/// their landings apart. An answer naming no arrival - a daemon from
/// before it did - matches by id alone.
fn ends_given_world(
    event: &serde_json::Value,
    offer_id: u64,
    accepted: &serde_json::Value,
) -> bool {
    let arrived = accepted["offer_arrived_epoch"].as_i64();
    (event["kind"] == "gift_world_landed" || event["kind"] == "gift_world_not_landed")
        && event["offer_id"].as_u64() == Some(offer_id)
        && arrived.is_none_or(|arrived| event["offer_arrived_epoch"].as_i64() == Some(arrived))
}

/// `ui` and its verbs (#1424): each one request, answered once the
/// interface has done it.
pub(super) fn ui(args: UiArgs) -> Result<ExitCode, String> {
    let request = match args.action {
        None => Request::Ui {
            picture: args.picture,
        },
        Some(_) if args.picture => {
            return Err(
                "--picture goes with `agent ui` alone, or `agent ui show <window> --picture`"
                    .to_owned(),
            );
        }
        Some(UiAction::Show { window, picture }) => Request::UiShow { window, picture },
        Some(UiAction::Open { window }) => Request::UiOpen { window },
        Some(UiAction::Close { window }) => Request::UiClose { window },
        Some(UiAction::Click { path }) => Request::UiClick { path },
        Some(UiAction::Type { path, text, enter }) => Request::UiType { path, text, enter },
        Some(UiAction::Set { path, value }) => Request::UiSet { path, value },
        Some(UiAction::Choose { path, option }) => Request::UiChoose { path, option },
        Some(UiAction::Scroll { window, points }) => Request::UiScroll { window, points },
        Some(UiAction::Expand { path }) => Request::UiExpand { path },
        Some(UiAction::Collapse { path }) => Request::UiCollapse { path },
    };
    ask(args.account.as_deref(), request)
}

/// `openings [world]` (#2101): of the world the agent is in, or of somebody
/// else's.
pub(super) fn openings(args: OpeningsArgs) -> Result<ExitCode, String> {
    let of = args
        .world
        .as_deref()
        .map(|name| super::resolve_name(name).map(|(did, _)| did))
        .transpose()?;
    ask(args.account.name.as_deref(), Request::Openings { of })
}

/// `play check|start|reset` (#2012, #2013): each one request. What a run
/// or a hunt then does arrives on the event log.
pub(super) fn play(args: PlayArgs) -> Result<ExitCode, String> {
    match args.action {
        PlayAction::Check(account) => ask(account.name.as_deref(), Request::PlayCheck),
        PlayAction::Start(start) => ask(
            start.account.name.as_deref(),
            Request::PlayStart {
                course: start.course,
            },
        ),
        PlayAction::Reset(reset) => ask(
            reset.account.name.as_deref(),
            Request::PlayReset { name: reset.name },
        ),
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::{
        drive_segment, ends_given_world, gift_world_ended, load_ended, save_ended, save_patience,
        stand_off, xz,
    };

    /// #1527: `KEYS@SECONDS`, keys joined by `+`, `none` for none; the keys'
    /// names are the daemon's to check, the shape is this side's.
    #[test]
    fn a_drive_segment_is_keys_at_seconds() {
        let held = drive_segment("W+d@0.5").expect("two keys");
        assert_eq!(
            (held.keys, held.secs),
            (vec!["W".to_owned(), "d".to_owned()], 0.5)
        );
        let coast = drive_segment("none@2").expect("no keys");
        assert!(coast.keys.is_empty() && coast.secs == 2.0);
        // Any case, as the key names are.
        let shouted = drive_segment("NONE@1").expect("no keys, shouted");
        assert!(shouted.keys.is_empty(), "{:?}", shouted.keys);
        for bad in ["W2", "W@", "W@two", "@"] {
            assert!(drive_segment(bad).is_err(), "{bad:?} accepted");
        }
    }

    /// #1456: "come here" stops `distance` short of the player on the line
    /// from the agent - not on them, and not past them - and does not move
    /// at all when the agent is already that close.
    #[test]
    fn coming_to_a_player_stops_short_of_them_on_the_way() {
        let [x, z] = stand_off([0.0, 0.0], [30.0, 40.0], 3.0).expect("50 m away");
        assert!(
            (x - 28.2).abs() < 1e-4 && (z - 37.6).abs() < 1e-4,
            "({x}, {z})"
        );
        assert_eq!(stand_off([10.0, 10.0], [12.0, 10.0], 3.0), None, "2 m away");
        assert_eq!(
            xz(&json!([1.5, 9.0, -2.5])),
            Some([1.5, -2.5]),
            "height dropped"
        );
        assert_eq!(xz(&json!(null)), None, "a player not yet placed");
    }

    /// `save --wait` prints its ending as `walk-to --wait` and the rest do
    /// (#1442), where it used to print the bare event: an agent reading
    /// `result` met a missing key on this one command alone.
    #[test]
    fn a_saves_ending_is_wrapped_like_every_other_wait() {
        let saved = json!({ "kind": "saved", "record": "avatar", "seq": 6, "at": 1 });
        let failed = json!({
            "kind": "save_failed",
            "record": "room",
            "reason": "the record is past its ceiling",
            "terminal": false,
            "seq": 7,
            "at": 2,
        });

        let landed = serde_json::to_value(save_ended(saved.clone())).unwrap();
        let refused = serde_json::to_value(save_ended(failed.clone())).unwrap();

        assert_eq!(landed, json!({ "ok": true, "result": saved }));
        assert_eq!(
            refused,
            json!({
                "ok": false,
                "result": failed,
                "error": "the record is past its ceiling",
            })
        );
    }

    /// `save --wait` follows a save as long as the game waits for it, and a
    /// margin (#1845): an inventory save is given far longer than a minute
    /// (a world save longest), and the fixed 90 s reported it not landed
    /// while the game still rightly waited. An answer naming no deadline - a daemon
    /// from before it did - is waited the fixed 90 s.
    #[test]
    fn a_save_is_waited_for_as_long_as_the_game_waits() {
        use crate::config::{SAVE_WAIT, SAVE_WAIT_MARGIN};
        use std::time::Duration;
        let world_save =
            json!({ "saving": "inventory", "events_seq": 3, "gives_up_after_secs": 1770 });
        assert_eq!(
            save_patience(&world_save),
            Duration::from_secs(1770) + SAVE_WAIT_MARGIN
        );
        assert!(save_patience(&world_save) > SAVE_WAIT);
        let room_save = json!({ "saving": "room", "events_seq": 3, "gives_up_after_secs": 60 });
        assert_eq!(
            save_patience(&room_save),
            Duration::from_secs(60) + SAVE_WAIT_MARGIN
        );
        assert_eq!(
            save_patience(&json!({ "saving": "room", "events_seq": 3 })),
            SAVE_WAIT
        );
    }

    /// `gift accept --wait` ends on ITS world's landing (#1845): an admin who
    /// signed in again counts offer ids from 0 again, so the landing of an
    /// earlier world with the same id - offered before, still fetching -
    /// must not end the wait for the one just accepted. Told apart by when
    /// each offer arrived; an answer naming no arrival (an older daemon)
    /// matches by id, as before.
    #[test]
    fn a_given_worlds_wait_ends_on_its_own_offers_landing() {
        let accepted = json!({ "accepted": 0, "fetching": "Second", "offer_arrived_epoch": 2_000 });
        let landing = |arrived: i64, kind: &str| {
            json!({
                "kind": kind,
                "offer_id": 0,
                "from_did": "did:plc:admin",
                "offer_arrived_epoch": arrived,
                "item": "First",
            })
        };
        assert!(
            !ends_given_world(&landing(1_900, "gift_world_landed"), 0, &accepted),
            "the first world's landing, same id"
        );
        assert!(!ends_given_world(
            &landing(1_900, "gift_world_not_landed"),
            0,
            &accepted
        ));
        assert!(ends_given_world(
            &landing(2_000, "gift_world_landed"),
            0,
            &accepted
        ));
        assert!(ends_given_world(
            &landing(2_000, "gift_world_not_landed"),
            0,
            &accepted
        ));
        assert!(!ends_given_world(
            &landing(2_000, "gift_world_landed"),
            1,
            &accepted
        ));
        assert!(!ends_given_world(
            &landing(2_000, "gift_answered"),
            0,
            &accepted
        ));
        let older = json!({ "accepted": 0, "fetching": "Second" });
        assert!(ends_given_world(
            &landing(1_900, "gift_world_landed"),
            0,
            &older
        ));
    }

    /// `load --wait` (#1843) ends as `save --wait` does: a landed world is
    /// the result, a failed one a refusal with the game's reason.
    #[test]
    fn a_loads_ending_is_wrapped_like_a_saves() {
        let loaded = json!({ "kind": "world_loaded", "name": "Harbour", "seq": 3, "at": 1 });
        let failed = json!({
            "kind": "world_load_failed",
            "name": "Harbour",
            "reason": "you are no longer in your own world, so nothing was loaded",
            "seq": 4,
            "at": 2,
        });

        assert_eq!(
            serde_json::to_value(load_ended(loaded.clone())).unwrap(),
            json!({ "ok": true, "result": loaded })
        );
        assert_eq!(
            serde_json::to_value(load_ended(failed.clone())).unwrap(),
            json!({
                "ok": false,
                "result": failed,
                "error": "you are no longer in your own world, so nothing was loaded",
            })
        );
    }

    /// `gift accept --wait` (#1844) ends as `load --wait` does: a world that
    /// landed is the result, one that did not a refusal with its reason - so
    /// the command exits non-zero when the gift was lost.
    #[test]
    fn a_given_worlds_ending_is_wrapped_like_a_loads() {
        let landed = json!({
            "kind": "gift_world_landed",
            "offer_id": 0,
            "from_did": "did:plc:admin",
            "item": "Harbour",
            "as": "Harbour",
            "saving": true,
            "seq": 5,
            "at": 3,
        });
        let not_landed = json!({
            "kind": "gift_world_not_landed",
            "offer_id": 0,
            "from_did": "did:plc:admin",
            "item": "Harbour",
            "reason": "the inventory filled up while it was fetched",
            "seq": 6,
            "at": 4,
        });

        assert_eq!(
            serde_json::to_value(gift_world_ended(landed.clone())).unwrap(),
            json!({ "ok": true, "result": landed })
        );
        assert_eq!(
            serde_json::to_value(gift_world_ended(not_landed.clone())).unwrap(),
            json!({
                "ok": false,
                "result": not_landed,
                "error": "the inventory filled up while it was fetched",
            })
        );
    }
}
