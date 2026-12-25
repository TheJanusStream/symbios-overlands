//! What the gateway's window lists (#2074): the people this world's owner is
//! close to, those who really have a world first, and below them the worlds
//! the front door shows, so that the list is never empty.
//!
//! **Who has a world** is asked of the account itself: one `describeRepo`
//! names the collections it keeps, and a world's record is one of them. Only
//! for rows somebody can see, a few at a time, and remembered for the session.
//! An account that cannot be asked keeps its row as it was: a list is no
//! place for a server's bad day.
//!
//! **The front door's worlds** come from the door's own list ([`ROSTER`]) and,
//! for a guest, from its own reading of whom a guest may be shown
//! ([`DoorWorlds`]), which the guest's Places menu shares.

use std::collections::HashMap;

use bevy::prelude::*;
use bevy::tasks::{IoTaskPool, Task};
use bevy_egui::egui;
use futures_lite::future;

use crate::social::MutualEntry;
use crate::ui::login::worlds::{DoorList, DoorWorld, DoorWorlds, ROSTER};

/// How many accounts are asked at once.
const MAX_ASKING: usize = 4;

/// How many accounts one opening of the window asks. A row that turns out to
/// have no world moves down and brings another into view, so without an end a
/// long list would be asked through to its last row.
const MAX_ASKED_PER_OPENING: usize = 80;

/// How many answers are kept: two owners' longest lists.
const MAX_KNOWN: usize = 2_000;

/// How long an account that could not be asked is left alone (s).
const ASK_AGAIN_SECS: f64 = 60.0;

/// The most of a `describeRepo` answer that is read. It is a list of
/// collection names and the account's identity document.
const MAX_ANSWER_BYTES: usize = 256 * 1024;

/// Whether an account has a world of its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum HasWorld {
    Yes,
    /// Not asked, being asked, or could not be.
    Unknown,
    No,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Answer {
    Asking,
    Said(bool),
    Failed { at: f64 },
}

/// What is known of who has a world (#2074). Kept for the session.
#[derive(Resource, Default)]
pub struct KnownWorlds {
    answers: HashMap<String, Answer>,
    /// The visible rows nobody has asked about yet, from the last drawn
    /// frame.
    wanted: Vec<String>,
    asked: usize,
}

impl KnownWorlds {
    /// The window opens: it may ask again.
    pub(crate) fn opened(&mut self) {
        self.asked = 0;
    }

    pub(crate) fn has_world(&self, did: &str) -> HasWorld {
        match self.answers.get(did) {
            Some(Answer::Said(true)) => HasWorld::Yes,
            Some(Answer::Said(false)) => HasWorld::No,
            _ => HasWorld::Unknown,
        }
    }

    /// Whether `did` is to be asked at `now`.
    fn open_question(&self, did: &str, now: f64) -> bool {
        match self.answers.get(did) {
            None => true,
            Some(Answer::Failed { at }) => now - at > ASK_AGAIN_SECS,
            Some(_) => false,
        }
    }

    /// The rows on screen this frame, in the list's order.
    pub(crate) fn want(&mut self, seen: Vec<String>) {
        self.wanted = seen;
    }

    /// The accounts to ask now, marked as asked: the visible rows' own order,
    /// no more than fit beside the `asking` under way.
    fn begin(&mut self, asking: usize, now: f64) -> Vec<String> {
        let wanted = std::mem::take(&mut self.wanted);
        let mut begun = Vec::new();
        for did in wanted {
            if asking + begun.len() >= MAX_ASKING || self.asked >= MAX_ASKED_PER_OPENING {
                break;
            }
            if !self.open_question(&did, now) {
                continue;
            }
            if self.answers.len() >= MAX_KNOWN {
                self.answers
                    .retain(|_, answer| matches!(answer, Answer::Asking));
            }
            self.answers.insert(did.clone(), Answer::Asking);
            self.asked += 1;
            begun.push(did);
        }
        begun
    }

    fn answered(&mut self, did: String, has: Option<bool>, now: f64) {
        self.answers
            .insert(did, has.map_or(Answer::Failed { at: now }, Answer::Said));
    }

    #[cfg(test)]
    pub(crate) fn said(&mut self, did: &str, has: Option<bool>) {
        self.answered(did.to_owned(), has, 0.0);
    }
}

/// The front door's worlds this viewer may be shown: all of them, or for a
/// `guest` those whose owners did not ask otherwise - none until that is
/// known, which this asks for.
pub(crate) fn door_worlds(guest: bool, worlds: Option<Mut<DoorWorlds>>) -> Vec<&'static DoorWorld> {
    if !guest {
        return ROSTER.iter().collect();
    }
    let Some(mut worlds) = worlds else {
        return Vec::new();
    };
    if !worlds.wanted() {
        worlds.want();
    }
    match worlds.list() {
        DoorList::Shown(shown) => ROSTER
            .iter()
            .filter(|world| shown.iter().any(|open| open.did == world.did))
            .collect(),
        DoorList::Pending | DoorList::Failed => Vec::new(),
    }
}

/// One question on its way: whose, and the answer - `None` for one that could
/// not be had.
#[derive(Component)]
pub struct HasWorldTask {
    did: String,
    task: Task<Option<bool>>,
}

/// Whether the account `did` keeps a world of its own (#2074), by the
/// collections its repository names; `None` when it could not be asked. A
/// visit to an account without one finds the world its name grows.
async fn keeps_a_world(did: &str) -> Option<bool> {
    let client = crate::config::http::default_client();
    let pds = crate::pds::resolve_pds(&client, did).await?;
    let resp = client
        .get(format!("{pds}/xrpc/com.atproto.repo.describeRepo"))
        .query(&[("repo", did)])
        .send()
        .await
        .ok()?;
    if !resp.status().is_success() {
        return None;
    }
    names_a_world(&crate::pds::xrpc::read_capped_body(resp, MAX_ANSWER_BYTES).await?)
}

/// What a `describeRepo` answer says of a world; `None` when it does not read.
fn names_a_world(answer: &[u8]) -> Option<bool> {
    #[derive(serde::Deserialize)]
    struct Described {
        collections: Vec<String>,
    }
    let described: Described = serde_json::from_slice(answer).ok()?;
    Some(
        described
            .collections
            .iter()
            .any(|name| name == crate::pds::COLLECTION),
    )
}

/// Ask about the rows on screen.
pub fn ask_who_has_a_world(
    mut commands: Commands,
    mut known: ResMut<KnownWorlds>,
    asking: Query<(), With<HasWorldTask>>,
    time: Res<Time>,
) {
    let known = known.bypass_change_detection();
    if !known.wanted.is_empty() {
        for did in known.begin(asking.iter().count(), time.elapsed_secs_f64()) {
            let of = did.clone();
            let task = IoTaskPool::get()
                .spawn(async move { crate::config::http::run_or(keeps_a_world(&of), None).await });
            commands.spawn(HasWorldTask { did, task });
        }
    }
}

/// Take in the answers.
pub fn hear_who_has_a_world(
    mut commands: Commands,
    mut known: ResMut<KnownWorlds>,
    mut asked: Query<(Entity, &mut HasWorldTask)>,
    time: Res<Time>,
) {
    let known = known.bypass_change_detection();
    for (entity, mut question) in &mut asked {
        if let Some(has) = future::block_on(future::poll_once(&mut question.task)) {
            commands.entity(entity).despawn();
            known.answered(
                std::mem::take(&mut question.did),
                has,
                time.elapsed_secs_f64(),
            );
        }
    }
}

/// The order the rows are shown in, held still while the pointer is on the
/// window: an answer that comes in must not pull a row from under a finger.
#[derive(Default)]
pub(crate) struct Settled(HashMap<String, HasWorld>);

impl Settled {
    /// Take on what is `known` of `rows` now, unless somebody is `pointing`.
    pub(crate) fn settle(&mut self, known: &KnownWorlds, rows: &[&MutualEntry], pointing: bool) {
        if pointing {
            return;
        }
        for row in rows {
            let has = known.has_world(&row.did);
            if self.of(&row.did) != has {
                self.0.insert(row.did.clone(), has);
            }
        }
    }

    fn of(&self, did: &str) -> HasWorld {
        self.0.get(did).copied().unwrap_or(HasWorld::Unknown)
    }
}

/// The window's list, from the top.
pub(crate) struct Arranged<'a> {
    /// The people around this world's owner: those with a world, then those
    /// not known of, each in the list's own order.
    pub people: Vec<&'a MutualEntry>,
    /// The front door's worlds.
    pub door: Vec<&'static DoorWorld>,
    /// The people with no world yet.
    pub without: Vec<&'a MutualEntry>,
}

/// Arrange the filtered `rows` and the front door's worlds, without the
/// worlds in `not` (the one stood in, the viewer's own) and without a world
/// that is among the people already. `query` narrows the door's worlds as it
/// has narrowed the rows.
pub(crate) fn arrange<'a>(
    rows: Vec<&'a MutualEntry>,
    settled: &Settled,
    door: Vec<&'static DoorWorld>,
    not: &[&str],
    query: &str,
) -> Arranged<'a> {
    let (without, mut people): (Vec<_>, Vec<_>) = rows
        .into_iter()
        .partition(|row| settled.of(&row.did) == HasWorld::No);
    people.sort_by_key(|row| settled.of(&row.did));
    let query = query.to_lowercase();
    let door = door
        .into_iter()
        .filter(|world| {
            !not.contains(&world.did)
                && !people.iter().any(|row| row.did == world.did)
                && (world.name.to_lowercase().contains(&query)
                    || world.line.to_lowercase().contains(&query))
        })
        .collect();
    Arranged {
        people,
        door,
        without,
    }
}

/// One of the front door's worlds in the window: its name, what it is, and
/// whether its button was pressed.
pub(crate) fn door_row(ui: &mut egui::Ui, world: &DoorWorld) -> bool {
    ui.horizontal(|ui| {
        // The button first, from the right, so that the line beside it wraps
        // in what is left.
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let pressed = ui.button("Go").clicked();
            ui.with_layout(egui::Layout::top_down(egui::Align::Min), |ui| {
                ui.label(egui::RichText::new(world.name).strong());
                ui.add(egui::Label::new(egui::RichText::new(world.line).small()).wrap());
            });
            pressed
        })
        .inner
    })
    .inner
}

#[cfg(test)]
mod tests {
    use super::*;

    fn person(name: &str) -> MutualEntry {
        MutualEntry {
            did: format!("did:plc:{name}"),
            handle: format!("{name}.example"),
            display_name: None,
            opted_out: false,
        }
    }

    fn names(rows: &[&MutualEntry]) -> Vec<String> {
        rows.iter()
            .map(|row| row.did.trim_start_matches("did:plc:").to_owned())
            .collect()
    }

    fn known(answers: &[(&str, Option<bool>)]) -> KnownWorlds {
        let mut known = KnownWorlds::default();
        for (name, has) in answers {
            known.said(&format!("did:plc:{name}"), *has);
        }
        known
    }

    /// #2074: who has a world comes first, who could not be asked stays where
    /// they were, and who has none goes below the front door's worlds.
    #[test]
    fn people_with_a_world_come_first_and_nobody_is_lost() {
        let list: Vec<_> = ["amy", "bob", "cat", "dan", "eve"].map(person).into();
        let rows: Vec<_> = list.iter().collect();
        let known = known(&[
            ("amy", Some(false)),
            ("bob", None),
            ("dan", Some(true)),
            ("eve", Some(true)),
        ]);
        let mut settled = Settled::default();
        settled.settle(&known, &rows, false);
        let all = arrange(rows, &settled, ROSTER.iter().collect(), &[], "");
        assert_eq!(names(&all.people), ["dan", "eve", "bob", "cat"]);
        assert_eq!(names(&all.without), ["amy"]);
        assert_eq!(all.door.len(), ROSTER.len());
    }

    /// The list is never empty: an owner who knows nobody, or nobody with a
    /// world, still has the front door's worlds in it.
    #[test]
    fn an_owner_who_knows_nobody_still_offers_somewhere_to_go() {
        let settled = Settled::default();
        let none = arrange(Vec::new(), &settled, ROSTER.iter().collect(), &[], "");
        assert_eq!(none.door.len(), ROSTER.len());
        // Not the world stood in, nor one that is a person's row already.
        let agent = MutualEntry {
            did: ROSTER[1].did.into(),
            ..person("agent")
        };
        let some = arrange(
            vec![&agent],
            &settled,
            ROSTER.iter().collect(),
            &[ROSTER[0].did],
            "",
        );
        assert_eq!(some.door.len(), ROSTER.len() - 2);
        assert!(
            some.door
                .iter()
                .all(|w| w.did != agent.did && w.did != ROSTER[0].did)
        );
        let found = arrange(Vec::new(), &settled, ROSTER.iter().collect(), &[], "strata");
        assert_eq!(found.door.len(), 1);
    }

    /// An answer that comes in while somebody points at the window waits.
    #[test]
    fn rows_do_not_move_under_the_pointer() {
        let list: Vec<_> = ["amy", "bob"].map(person).into();
        let rows: Vec<_> = list.iter().collect();
        let known = known(&[("bob", Some(true))]);
        let mut settled = Settled::default();
        settled.settle(&known, &rows, true);
        let held = arrange(rows.clone(), &settled, Vec::new(), &[], "");
        assert_eq!(names(&held.people), ["amy", "bob"]);
        settled.settle(&known, &rows, false);
        let moved = arrange(rows, &settled, Vec::new(), &[], "");
        assert_eq!(names(&moved.people), ["bob", "amy"]);
    }

    /// A few at a time, each account once, only what is on screen, and a
    /// failure is asked again later and not at once.
    #[test]
    fn accounts_are_asked_a_few_at_a_time_and_remembered() {
        let dids = |n: usize| (0..n).map(|i| format!("did:plc:{i}")).collect::<Vec<_>>();
        let mut known = KnownWorlds::default();
        known.want(dids(10));
        assert_eq!(known.begin(0, 0.0), dids(4));
        known.want(dids(10));
        assert!(known.begin(4, 0.0).is_empty(), "four are under way");
        known.answered("did:plc:0".into(), Some(true), 1.0);
        known.answered("did:plc:1".into(), None, 1.0);
        known.want(dids(10));
        assert_eq!(known.begin(2, 1.0), ["did:plc:4", "did:plc:5"]);
        known.want(dids(2));
        assert!(known.begin(0, 2.0).is_empty(), "answered, and just failed");
        known.want(dids(2));
        assert_eq!(known.begin(0, 100.0), ["did:plc:1"]);
        // One opening asks so many and no more; the next may ask on.
        let mut long = KnownWorlds::default();
        let mut total = 0;
        for _ in 0..200 {
            long.want(dids(500));
            total += long.begin(0, 0.0).len();
        }
        assert_eq!(total, MAX_ASKED_PER_OPENING);
        long.opened();
        long.want(dids(500));
        assert_eq!(long.begin(0, 0.0).len(), MAX_ASKING);
    }

    /// What an account's own server says, and what does not read.
    #[test]
    fn a_world_is_one_of_the_collections_an_account_names() {
        let says = |collections: &str| {
            names_a_world(
                format!(r#"{{"handle":"a.example","collections":{collections}}}"#).as_bytes(),
            )
        };
        assert_eq!(
            says(r#"["app.bsky.feed.post","network.symbios.overlands.room"]"#),
            Some(true)
        );
        assert_eq!(says(r#"["network.symbios.overlands.avatar"]"#), Some(false));
        assert_eq!(says("[]"), Some(false));
        assert_eq!(names_a_world(b"<html>busy</html>"), None);
    }

    /// A guest is shown none of the front door's worlds before their owners'
    /// wishes are read, and those the door itself would show after (#1984).
    #[test]
    fn a_guest_is_shown_the_doors_worlds_by_the_doors_own_rule() {
        let mut world = World::new();
        world.init_resource::<DoorWorlds>();
        let shown =
            |world: &mut World, guest: bool| door_worlds(guest, world.get_resource_mut()).len();
        assert_eq!(shown(&mut world, false), ROSTER.len());
        let asked = |world: &World| world.resource::<DoorWorlds>().wanted();
        assert!(!asked(&world), "a signed-in window asks nothing");
        assert_eq!(shown(&mut world, true), 0);
        assert!(asked(&world));
        let open = crate::ui::login::worlds::judge(&ROSTER[..0], None);
        world.insert_resource(DoorWorlds::settled(open));
        assert_eq!(shown(&mut world, true), 0, "it fails closed");
    }
}
