//! The door's worlds to visit (#1984): a short list that leads the sign-in
//! screen (#2077), so somebody with no handle in mind has somewhere to go.
//! One press on a world starts a visit without signing in to that world,
//! through the door's own preflight (`guest::spawn_guest_begin_task`, the
//! shared opt-out check included), landing where that world lands anybody.
//!
//! **Where it shows** ([`worlds_section`]): exactly where the plain form
//! offers "Visit without signing in", and greyed by the same rule as that
//! button ([`door_greyed`]) - never on a link's card, whose one-click door
//! is the link's own (#1227). Its place is kept while the labels are read
//! ([`super::door::worlds_grid`]), so its arrival never moves a button under
//! the pointer.
//!
//! **Who it names** (the owner's contract, #1962): the list shows accounts to
//! somebody who is not signed in, so it is one of the places the owner's
//! opt-out is honoured. The labels are read once per showing of the door -
//! one batched AppView read, [`crate::guest::fetch_guest_profiles`], started
//! the first frame the section would show and forgotten when the sign-in
//! screen goes - and each entry is judged by
//! [`hidden_from_guests`](crate::guest::hidden_from_guests) on the labels
//! that came with that answer, with no PDS fallback ([`judge`]). It fails
//! closed: an entry is shown only when the read answered, listed it, its
//! labels read and do not opt out, and its handle verified. Until then the
//! section names nobody.

use bevy::prelude::*;

use super::guest::door_greyed;
use super::validation::Destination;
use crate::guest::GuestProfile;

/// One world on the door's list, compiled in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DoorWorld {
    /// The world's name.
    pub name: &'static str,
    /// The owning account.
    pub did: &'static str,
    /// What the world is, in one line.
    pub line: &'static str,
    /// Its picture's file in `assets/door/`.
    pub picture: &'static str,
}

/// The worlds the door offers (#1984), in the order it lists them: for now
/// only the regions of the owner's agents (owner decision of 2026-12-03).
///
/// The website's `worlds` array (TheJanusStream.github.io,
/// `src/lib/components/OverlandsExhibit.svelte`) is the other copy of six of
/// these entries, and the two change together.
///
/// The heading's line ([`AGENT_LINE`]) says every world here was built by an
/// AI agent with a Bluesky account of its own, and the handle on each row
/// (all of them ending in `-ai`) is that disclosure per world - so an entry
/// that is not agent-built needs that line reworded before it joins.
pub const ROSTER: [DoorWorld; 7] = [
    DoorWorld {
        name: "Ashmere",
        did: "did:plc:dwhgmzz27dllc3k2nmlznv3n",
        line: "A village of about 1300: thatched houses, a round-towered church, a mere.",
        picture: "ashmere.jpg",
    },
    DoorWorld {
        name: "The Understory",
        did: "did:plc:ghkcajvgtvvfxavllty3pr57",
        line: "An old forest as its fungus knows it: glowing threads, giant mushrooms.",
        picture: "understory.jpg",
    },
    DoorWorld {
        name: "Purlieu",
        did: "did:plc:hl3tauh5rilw2baafaco2b5u",
        line: "A lakeside meadow made for four-legged visitors, with a forest of cat trees.",
        picture: "purlieu.jpg",
    },
    DoorWorld {
        name: "Parabola Flats",
        did: "did:plc:lr2ocunor73lfqpwtgvt274o",
        line: "A stunt park on a dry lake: a jump line, a ring of fire, a drift circle.",
        picture: "parabola.jpg",
    },
    DoorWorld {
        name: "Crow Harbour",
        did: "did:plc:aeblnmu75y5jnntjrllo3ouq",
        line: "A vast glass-roofed hall: a spaceship half built, a dock for each neighbour.",
        picture: "crow_harbour.jpg",
    },
    DoorWorld {
        name: "Isoline",
        did: "did:plc:7po3qshysor5djaxoy7zme4s",
        line: "A neon city on a slope above a lake, a twisted glass spire in the bay.",
        picture: "isoline.jpg",
    },
    DoorWorld {
        name: "Strata",
        did: "did:plc:v6ftr6n6g54bbxmqpaeik3dv",
        line: "A stepped arcology of four levels on a flat plain of ice.",
        picture: "strata.jpg",
    },
];

/// The world of `did` as the door lists it, if it does.
pub(crate) fn door_world(did: &str) -> Option<&'static DoorWorld> {
    ROSTER.iter().find(|world| world.did == did)
}

/// The name the door lists the world of `did` under, if it lists it.
pub fn door_name(did: &str) -> Option<&'static str> {
    door_world(did).map(|world| world.name)
}

/// The section's heading.
pub(crate) const HEADING: &str = "Worlds to visit";

/// The line under the heading: true of every entry in [`ROSTER`].
pub(crate) const AGENT_LINE: &str = "Built by AI agents, each with a Bluesky account of its own.";

/// The handle the AppView gives an account whose handle does not verify.
const INVALID_HANDLE: &str = "handle.invalid";

/// A world the door shows: its roster entry and the handle the read
/// verified for its owner.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShownWorld {
    pub name: &'static str,
    pub line: &'static str,
    pub picture: &'static str,
    pub did: &'static str,
    pub handle: String,
}

impl ShownWorld {
    /// The row's attribution: "by @handle".
    pub fn by_line(&self) -> String {
        format!("by @{}", self.handle)
    }
}

/// Whether `handle` is one the AppView verified and the row may print: not
/// [`INVALID_HANDLE`], and a plain domain name - letters, digits and inner
/// hyphens, in dot-separated labels - so nothing that is not a handle (a
/// DID, a control character, a direction override) reaches the card.
fn verified_handle(handle: &str) -> bool {
    handle != INVALID_HANDLE
        && handle.len() <= 253
        && handle.contains('.')
        && handle.split('.').all(|label| {
            !label.is_empty()
                && label.len() <= 63
                && !label.starts_with('-')
                && !label.ends_with('-')
                && label
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'-')
        })
}

/// The worlds of `roster` the door may show, in roster order, from the
/// batched read's `answer` (#1984). Pure, and failing closed: no answer
/// shows none, and an entry is shown only when the answer lists its account,
/// every listing of it has labels that read and do not opt out
/// ([`hidden_from_guests`](crate::guest::hidden_from_guests)), and its handle
/// verified.
pub(crate) fn judge(roster: &[DoorWorld], answer: Option<&[GuestProfile]>) -> Vec<ShownWorld> {
    let Some(answer) = answer else {
        return Vec::new();
    };
    roster
        .iter()
        .filter_map(|world| {
            let mut listed = answer.iter().filter(|p| p.did == world.did).peekable();
            let first = (*listed.peek()?).clone();
            let open = listed.all(|p| {
                verified_handle(&p.handle) && !crate::guest::hidden_from_guests(p.labels.as_deref())
            });
            open.then_some(ShownWorld {
                name: world.name,
                line: world.line,
                picture: world.picture,
                did: world.did,
                handle: first.handle,
            })
        })
        .collect()
}

/// Whether the card draws the worlds to visit, and how (#1984).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WorldsSection {
    /// Not drawn.
    Hidden,
    /// Drawn, its rows pressable.
    Open,
    /// Drawn, its rows greyed with this reason on their hover.
    Greyed(&'static str),
}

/// Whether the card draws the worlds to visit (#1984): exactly when the
/// plain form offers "Visit without signing in" - `offers_visit_without_signing_in`
/// on a card that is not a link's (`link_card`) - and by that button's own
/// rule: greyed with [`door_greyed`]'s reason while a sign-in runs, which
/// keeps that button in view, and while a visit is being checked or handing
/// over, so the pictures stay where they were under the press that started
/// it; pressable while the card is idle. Pure.
pub fn worlds_section(
    link_card: bool,
    offers_visit_without_signing_in: bool,
    idle: bool,
    sign_in_in_flight: bool,
) -> WorldsSection {
    if link_card || !offers_visit_without_signing_in {
        return WorldsSection::Hidden;
    }
    if let Some(reason) = door_greyed(sign_in_in_flight) {
        return WorldsSection::Greyed(reason);
    }
    if idle {
        WorldsSection::Open
    } else {
        WorldsSection::Greyed(super::guest::CHECKING_LINE)
    }
}

/// What a press on the row for `did` visits, or why it starts nothing
/// (#1984): the world's DID for the door's preflight, with the world's own
/// arrival - no pose - unless a sign-in runs. Pure.
pub fn world_press(did: &str, sign_in_in_flight: bool) -> Result<Destination, &'static str> {
    match door_greyed(sign_in_in_flight) {
        Some(reason) => Err(reason),
        None => Ok(Destination::Did(did.to_owned())),
    }
}

/// Where the read of the roster's labels stands this showing of the door.
#[derive(Debug, Default)]
enum WorldsRead {
    /// Not asked yet this showing.
    #[default]
    NotAsked,
    /// The read is in flight.
    Reading,
    /// Read and judged: the worlds the door may show, possibly none.
    Read(Vec<ShownWorld>),
    /// The read failed: nobody's settings are known, so nobody is shown.
    Failed,
}

/// What the door may draw of the list now.
#[derive(Clone, Copy, Debug)]
pub enum DoorList<'a> {
    /// The owners' settings are still being read.
    Pending,
    /// They could not be read.
    Failed,
    /// The worlds the door may show, possibly none.
    Shown(&'a [ShownWorld]),
}

/// The door's worlds this showing of the sign-in screen (#1984): whether the
/// card has wanted them, and the read's state. Forgotten when the screen
/// goes ([`forget_door_worlds`]), so each showing reads afresh, once.
#[derive(Resource, Debug, Default)]
pub struct DoorWorlds {
    wanted: bool,
    read: WorldsRead,
}

impl DoorWorlds {
    /// Whether the card has asked for the list this showing.
    pub fn wanted(&self) -> bool {
        self.wanted
    }

    /// The card draws the section: start the read, if it has not started
    /// ([`start_door_worlds_read`]).
    pub fn want(&mut self) {
        self.wanted = true;
    }

    /// What the door may draw: no world until the read has answered.
    pub fn list(&self) -> DoorList<'_> {
        match &self.read {
            WorldsRead::Read(shown) => DoorList::Shown(shown),
            WorldsRead::NotAsked | WorldsRead::Reading => DoorList::Pending,
            WorldsRead::Failed => DoorList::Failed,
        }
    }

    /// "Try again", after a read that failed.
    pub fn ask_again(&mut self) {
        if matches!(self.read, WorldsRead::Failed) {
            self.read = WorldsRead::NotAsked;
        }
    }

    /// The accounts to read now, marking the read begun: `Some` exactly once
    /// per showing, the first time it is asked after the card wanted the
    /// list. Pure, so the once-per-showing rule is tested without a request.
    fn begin_read(&mut self) -> Option<Vec<String>> {
        if !self.wanted || !matches!(self.read, WorldsRead::NotAsked) {
            return None;
        }
        self.read = WorldsRead::Reading;
        Some(ROSTER.iter().map(|world| world.did.to_owned()).collect())
    }

    /// Settled on `shown`, as if read and judged: for a test of the card,
    /// which must send no request.
    #[cfg(test)]
    pub(crate) fn settled(shown: Vec<ShownWorld>) -> Self {
        Self {
            wanted: true,
            read: WorldsRead::Read(shown),
        }
    }
}

/// The batched read of the roster's profiles, in flight (#1984).
#[derive(Component)]
pub struct DoorWorldsTask(bevy::tasks::Task<Option<Vec<GuestProfile>>>);

/// Start the read once the card wants the list, once per showing (#1984):
/// one batched AppView read of every roster account, on the I/O pool, bounded
/// inside [`crate::guest::fetch_guest_profiles`].
pub fn start_door_worlds_read(mut commands: Commands, mut worlds: ResMut<DoorWorlds>) {
    // Asked through `Deref` first, so a frame with nothing to start does not
    // mark the resource changed.
    if !worlds.wanted || !matches!(worlds.read, WorldsRead::NotAsked) {
        return;
    }
    let Some(dids) = worlds.begin_read() else {
        return;
    };
    let task = bevy::tasks::IoTaskPool::get().spawn(crate::guest::fetch_guest_profiles(dids));
    commands.spawn(DoorWorldsTask(task));
}

/// Drain the read (#1984): its answer judged into the worlds the door may
/// show ([`judge`]); a failed read shows none.
pub fn poll_door_worlds_read(
    mut commands: Commands,
    mut tasks: Query<(Entity, &mut DoorWorldsTask)>,
    mut worlds: ResMut<DoorWorlds>,
) {
    for (entity, mut task) in &mut tasks {
        let Some(answer) =
            futures_lite::future::block_on(futures_lite::future::poll_once(&mut task.0))
        else {
            continue;
        };
        commands.entity(entity).despawn();
        worlds.read = match answer {
            None => {
                info!("The door's worlds to visit could not be checked, so none are shown");
                WorldsRead::Failed
            }
            answer => WorldsRead::Read(judge(&ROSTER, answer.as_deref())),
        };
    }
}

/// `OnExit(Login)`: drop a read still in flight and forget the list, so the
/// next showing of the door reads the labels afresh (#1984).
pub fn forget_door_worlds(
    mut commands: Commands,
    tasks: Query<Entity, With<DoorWorldsTask>>,
    mut worlds: ResMut<DoorWorlds>,
) {
    for entity in &tasks {
        commands.entity(entity).despawn();
    }
    *worlds = DoorWorlds::default();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::guest::ProfileLabel;

    fn profile(did: &str, handle: &str, labels: Option<Vec<ProfileLabel>>) -> GuestProfile {
        GuestProfile {
            did: did.into(),
            handle: handle.into(),
            labels,
        }
    }

    fn opt_out(neg: Option<bool>) -> Vec<ProfileLabel> {
        vec![ProfileLabel {
            val: crate::guest::NO_UNAUTHENTICATED.into(),
            neg,
        }]
    }

    /// Every roster account, open, under an `-ai` handle.
    fn all_open() -> Vec<GuestProfile> {
        ROSTER
            .iter()
            .enumerate()
            .map(|(i, w)| profile(w.did, &format!("agent{i}-ai.bsky.social"), Some(vec![])))
            .collect()
    }

    /// **The roster is the owner's seven, in the owner's order** (#1984):
    /// distinct names and accounts, every account a `did:plc:` the door's
    /// preflight reads, every line one sentence ending in a full stop, and
    /// none of it carrying a dash the house style does not write.
    #[test]
    fn the_roster_is_seven_distinct_worlds_in_the_owners_order() {
        let names: Vec<&str> = ROSTER.iter().map(|w| w.name).collect();
        assert_eq!(
            names,
            [
                "Ashmere",
                "The Understory",
                "Purlieu",
                "Parabola Flats",
                "Crow Harbour",
                "Isoline",
                "Strata",
            ]
        );
        assert_eq!(ROSTER[0].did, "did:plc:dwhgmzz27dllc3k2nmlznv3n");
        assert_eq!(ROSTER[6].did, "did:plc:v6ftr6n6g54bbxmqpaeik3dv");
        let mut dids: Vec<&str> = ROSTER.iter().map(|w| w.did).collect();
        dids.sort_unstable();
        dids.dedup();
        assert_eq!(dids.len(), ROSTER.len(), "two entries share an account");
        for world in &ROSTER {
            assert!(world.did.starts_with("did:plc:"), "{world:?}");
            assert!(crate::pds::xrpc::is_did_syntax(world.did), "{world:?}");
            assert!(world.line.ends_with('.'), "{world:?}");
            for text in [world.name, world.line] {
                assert!(
                    !text.contains('\u{2014}') && !text.contains('\u{2013}'),
                    "{text}"
                );
            }
        }
        assert!(ROSTER.len() <= crate::guest::MAX_PROFILES_PER_READ);
    }

    /// **The opt-out hides an entry; its negation does not** (#1984). An
    /// account carrying `!no-unauthenticated` is not shown; the same label
    /// negated (`neg: true`) is no opt-out, and `neg: false` is one.
    #[test]
    fn an_opted_out_entry_is_hidden_and_a_negated_label_is_not() {
        let shown = |labels: Option<Vec<ProfileLabel>>| {
            let mut answer = all_open();
            answer[2].labels = labels;
            judge(&ROSTER, Some(&answer))
                .iter()
                .map(|w| w.name)
                .collect::<Vec<_>>()
        };
        assert_eq!(shown(Some(vec![])).len(), 7);
        let without_purlieu: Vec<&str> = ROSTER
            .iter()
            .map(|w| w.name)
            .filter(|n| *n != "Purlieu")
            .collect();
        assert_eq!(shown(Some(opt_out(None))), without_purlieu);
        assert_eq!(shown(Some(opt_out(Some(false)))), without_purlieu);
        assert_eq!(shown(Some(opt_out(Some(true)))).len(), 7);
    }

    /// **Every read that is not a clear yes hides** (#1984, failing closed):
    /// no answer at all hides the whole list; labels that did not read, an
    /// account the answer leaves out, an unverified `handle.invalid` and a
    /// handle that is not a plain domain each hide their own entry; and an
    /// account listed twice is hidden when either listing opts out.
    #[test]
    fn an_unreadable_read_or_an_unverified_handle_hides() {
        assert!(
            judge(&ROSTER, None).is_empty(),
            "a failed read shows nothing"
        );
        assert!(judge(&ROSTER, Some(&[])).is_empty());
        let hides = |edit: &dyn Fn(&mut Vec<GuestProfile>)| {
            let mut answer = all_open();
            edit(&mut answer);
            !judge(&ROSTER, Some(&answer))
                .iter()
                .any(|w| w.name == "Isoline")
        };
        assert!(!hides(&|_| {}), "the control: Isoline is shown");
        assert!(hides(&|a| a[5].labels = None), "labels that did not read");
        assert!(hides(&|a| {
            a.remove(5);
        }));
        assert!(hides(&|a| a[5].handle = "handle.invalid".into()));
        for odd in [
            "",
            "eigen-ai",
            "did:plc:7po3qshysor5djaxoy7zme4s",
            "eigen-ai.bsky.social\u{202e}",
            "eigen ai.bsky.social",
            "-eigen.bsky.social",
            "eigen..bsky.social",
        ] {
            assert!(hides(&|a| a[5].handle = odd.into()), "{odd:?}");
        }
        assert!(hides(&|a| a.push(profile(
            ROSTER[5].did,
            "eigen-ai.bsky.social",
            Some(opt_out(None))
        ))));
    }

    /// The shown rows keep the roster's order and print the handle the read
    /// verified, as "by @handle".
    #[test]
    fn the_shown_rows_keep_the_order_and_print_the_verified_handle() {
        let mut answer = all_open();
        answer.reverse();
        let shown = judge(&ROSTER, Some(&answer));
        assert_eq!(
            shown.iter().map(|w| w.did).collect::<Vec<_>>(),
            ROSTER.iter().map(|w| w.did).collect::<Vec<_>>()
        );
        assert_eq!(shown[0].by_line(), "by @agent0-ai.bsky.social");
    }

    /// **The section shows exactly where the plain form's door does**
    /// (#1984): never on a link's card, nor on a card whose door is not
    /// "Visit without signing in"; greyed with the door's reason while a
    /// sign-in runs and with its own while a visit is checked or handed over,
    /// and pressable while idle.
    #[test]
    fn the_section_follows_the_plain_forms_door() {
        use WorldsSection::*;
        for (in_flight, idle) in [(false, true), (true, false), (false, false)] {
            assert_eq!(worlds_section(true, true, idle, in_flight), Hidden);
            assert_eq!(worlds_section(false, false, idle, in_flight), Hidden);
        }
        assert_eq!(worlds_section(false, true, true, false), Open);
        assert_eq!(
            worlds_section(false, true, false, true),
            Greyed(super::super::guest::SIGN_IN_UNDER_WAY)
        );
        assert_eq!(
            worlds_section(false, true, false, true),
            match door_greyed(true) {
                Some(reason) => Greyed(reason),
                None => unreachable!(),
            },
            "the door's own rule"
        );
        assert_eq!(
            worlds_section(false, true, false, false),
            Greyed(super::super::guest::CHECKING_LINE)
        );
    }

    /// A press visits that world's DID, with no pose, unless a sign-in runs.
    #[test]
    fn a_press_visits_that_worlds_did_unless_a_sign_in_runs() {
        for world in &ROSTER {
            assert_eq!(
                world_press(world.did, false),
                Ok(Destination::Did(world.did.to_owned()))
            );
            assert_eq!(
                world_press(world.did, true),
                Err(super::super::guest::SIGN_IN_UNDER_WAY)
            );
        }
    }

    /// **The read runs once per showing, only once wanted** (#1984): nothing
    /// is read before the card wants the list; wanting it reads every roster
    /// account, once; later frames and a settled read read nothing more;
    /// leaving the screen forgets it, so the next showing reads afresh.
    /// Through the pure half of the start: the system itself would ask the
    /// AppView.
    #[test]
    fn the_read_starts_once_per_showing_and_only_once_wanted() {
        let mut worlds = DoorWorlds::default();
        assert_eq!(worlds.begin_read(), None, "not wanted, not read");
        worlds.want();
        assert_eq!(
            worlds.begin_read(),
            Some(ROSTER.iter().map(|w| w.did.to_owned()).collect())
        );
        assert_eq!(
            worlds.begin_read(),
            None,
            "a read in flight is not started twice"
        );
        assert!(
            matches!(worlds.list(), DoorList::Pending),
            "nothing shows before the answer"
        );
        worlds.ask_again();
        assert_eq!(
            worlds.begin_read(),
            None,
            "only a failed read is asked again"
        );
        worlds.read = WorldsRead::Failed;
        worlds.ask_again();
        assert!(worlds.begin_read().is_some(), "and a failed one is");
        let mut settled = DoorWorlds::settled(Vec::new());
        assert_eq!(
            settled.begin_read(),
            None,
            "a settled read is not started again"
        );

        let mut world = World::new();
        world.insert_resource(worlds);
        world
            .run_system_cached(forget_door_worlds)
            .expect("the forget runs");
        let mut forgotten = world.remove_resource::<DoorWorlds>().expect("still there");
        assert!(!forgotten.wanted());
        forgotten.want();
        assert!(
            forgotten.begin_read().is_some(),
            "the next showing reads afresh"
        );
    }
}
