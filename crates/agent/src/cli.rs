//! The agent client's command line (#1413).
//!
//! Every command prints its result to stdout as one JSON object, so an agent
//! reads it the same way every time; progress meant for a person goes to
//! stderr.

use clap::error::ErrorKind;
use clap::{Arg, ArgMatches, Args, FromArgMatches, Parser, Subcommand};

use symbios_overlands::config::login::{DEFAULT_PDS, DEFAULT_RELAY_HOST};

use super::control::protocol::{EditRecord, LookView};

/// A headless Overlands client that an AI agent drives, signed in as its own
/// account.
#[derive(Parser, Debug)]
#[command(name = "agent", version)]
pub struct Cli {
    /// `--account`, declared once for every command. Each command reads it
    /// back as its own [`AccountArg`], so nothing reads this field.
    #[command(flatten)]
    _account: AccountFlag,
    #[command(subcommand)]
    pub command: Command,
}

/// The id `--account` is declared and read back under.
const ACCOUNT: &str = "account";

/// The one declaration of `--account` (#1473). It is global, so it may
/// stand anywhere on the line - before the first verb, between two, or
/// after the last - and clap hands its value to every command down the
/// line, each of which reads it as an [`AccountArg`].
///
/// It also refuses the flag where it would be ignored, wherever it stands:
/// `accounts` lists every session, and an offline agent has no account.
/// clap checks a command's conflicts only among the words after that
/// command, so a `conflicts_with` on `--offline` could not see an
/// `--account` given before `start`.
#[derive(Debug, Clone, Copy, Default)]
struct AccountFlag;

impl Args for AccountFlag {
    fn augment_args(cmd: clap::Command) -> clap::Command {
        cmd.arg(
            Arg::new(ACCOUNT)
                .long(ACCOUNT)
                .value_name("HANDLE_OR_DID")
                .global(true)
                .help(
                    "The agent's account, as a handle or DID, anywhere on the line. \
                     Needed only when more than one session is saved",
                ),
        )
    }

    fn augment_args_for_update(cmd: clap::Command) -> clap::Command {
        Self::augment_args(cmd)
    }
}

impl FromArgMatches for AccountFlag {
    fn from_arg_matches(matches: &ArgMatches) -> Result<Self, clap::Error> {
        if !matches.contains_id(ACCOUNT) {
            return Ok(Self);
        }
        let refused = |why: &str| Err(clap::Error::raw(ErrorKind::ArgumentConflict, why));
        match matches.subcommand() {
            Some(("accounts", _)) => {
                refused("`accounts` lists every saved session; it takes no '--account'\n")
            }
            Some(("start" | "run", run)) if run.get_flag("offline") => refused(
                "the argument '--offline' cannot be used with '--account <HANDLE_OR_DID>': \
                 an offline agent has no account\n",
            ),
            _ => Ok(Self),
        }
    }

    fn update_from_arg_matches(&mut self, matches: &ArgMatches) -> Result<(), clap::Error> {
        *self = Self::from_arg_matches(matches)?;
        Ok(())
    }
}

#[derive(Subcommand, Debug)]
pub enum Command {
    /// Sign the agent's own account in once, in a browser, and save its
    /// session so the agent can run with nobody at the keyboard.
    Login(LoginArgs),
    /// List the saved agent sessions.
    // All of them, so it takes no `--account`. An arg of its own under the
    // same id stops the global one reaching it - and its help - and
    // [`AccountFlag`] refuses the flag wherever it stands.
    #[command(arg(Arg::new(ACCOUNT).long(ACCOUNT).hide(true)))]
    Accounts,
    /// Start the agent in the background: resume its saved session and enter
    /// a world as a player. Returns once it takes commands.
    Start(RunArgs),
    /// Run the agent in the foreground, logging to the terminal, until it is
    /// stopped. What `start` runs in the background.
    Run(DaemonArgs),
    /// Who, where and with whom the running agent is.
    Status(AccountArg),
    /// What has happened since an event, waiting for something to if
    /// nothing has yet.
    Events(EventsArgs),
    /// Stop the running agent. Its saved session is kept.
    Stop(AccountArg),
    /// Say something in the room the agent is in.
    Say(SayArgs),
    /// Do something to those who live where the agent stands: wave at people,
    /// stroke an animal, throw grain to the geese. `status.can_do` says what
    /// there is to do there.
    Do(DoArgs),
    /// Walk - or drive - in a straight line to a point on the ground; a body
    /// that flies flies there and lands on it, `--low` over the floor and in
    /// at a gate rather than over what is in its way.
    WalkTo(WalkToArgs),
    /// Go through an opening of this world, by the name `openings` gives it,
    /// and stand in the other place: to a place before it, square to it, and
    /// straight in. A body that flies goes low; a ride (an airlock, a crane) is
    /// waited for inside.
    Through(ThroughArgs),
    /// Stop moving. A body that flies comes straight down first, and the
    /// movement ends once it is down.
    Halt(AccountArg),
    /// Drive a body on wheels by the keys, segment by segment - at a ramp,
    /// a bend, a gap - and report the run: its speed, each jump's airtime,
    /// rise and length, how it landed, how far it tipped (#1527).
    Drive(DriveArgs),
    /// Travel to another player's world - or `home`.
    Travel(TravelArgs),
    /// Take a picture of what the agent sees, write it to a PNG and print
    /// where. Nothing is drawn while nobody asks.
    Look(LookArgs),
    /// Follow another player in this world, keeping near them until halted,
    /// until they leave, or until the agent travels. A body that flies
    /// escorts them low, and lands beside them once they stand still.
    /// `--standing` starts it again whenever they are back, and after each
    /// errand, until `halt`.
    Follow(FollowArgs),
    /// Turn to face another player, or a point on the ground - on the spot,
    /// in the air or on the ground, for a body that flies.
    Face(FaceArgs),
    /// List the things placed in the agent's own world, by index, each
    /// where it is drawn.
    Placements(PlacementsArgs),
    /// List the catalogue: the things that can be placed, and the avatars
    /// and worlds that can be worn or loaded - those matching a search,
    /// when given.
    Catalogue(CatalogueArgs),
    /// Put a thing down in the agent's own world: one the world holds, an
    /// inventory thing, or a catalogue entry. Everyone there sees it at
    /// once; it stays only once saved.
    Place(PlaceArgs),
    /// Lay something along a line on the ground of the agent's own world: a
    /// path, a fence, a hedge, trees, lamps, or a row of anything `place`
    /// finds. It is one thing, whose points `lay --again` moves.
    Lay(LayArgs),
    /// Shape the ground of the agent's own world: a hill, a level place, a
    /// river, a ramp, a bay, a crater, laid over the land as it was
    /// generated. The land under them stays, and so do its streets.
    Shape(ShapeArgs),
    /// Move something placed in the agent's own world to another point,
    /// keeping its height above the ground - or one copy of an instance set,
    /// named `N.c`.
    Move(MoveArgs),
    /// Take something placed out of the agent's own world - or one copy of
    /// an instance set, named `N.c`.
    Remove(RemoveArgs),
    /// Take one copy of an instance set, named `N.c`, out of its set as a
    /// placement of its own, drawn as it was.
    Detach(DetachArgs),
    /// Exchange the old fires of something placed in the agent's own world
    /// for new ones, with moving flames - or, with `--all`, of everything.
    RenewFire(RenewFireArgs),
    /// Read or write the agent's world record as JSON, as the World
    /// Editor's Raw JSON tab does.
    Room(RecordJsonArgs),
    /// Read or write the agent's avatar as JSON, or roll a new one.
    Avatar(AvatarArgs),
    /// Undo the last edit to the world - or to the avatar.
    Undo(RecordArg),
    /// Redo the last edit undone.
    Redo(RecordArg),
    /// Throw away the unsaved edits to the world - or to the avatar - and
    /// go back to what was last saved.
    Revert(RecordArg),
    /// Save the world - or the avatar, or the inventory - to the agent's
    /// account, where everyone who visits sees it. Refused unless the agent
    /// was started with --allow-save.
    Save(SaveArgs),
    /// List what the agent's inventory holds: things, whole avatars and
    /// whole worlds.
    Inventory(AccountArg),
    /// Put something into the inventory: a thing in the agent's own world,
    /// by the name `placements` gives it, or a catalogue entry - a thing,
    /// an avatar or a world - by its slug.
    Stash(StashArgs),
    /// Copy the avatar the agent wears, unsaved edits included, into the
    /// inventory as one avatar item, as the Avatar editor's Save to
    /// Inventory does. Works in any world.
    StashAvatar(StashWholeArgs),
    /// Copy the agent's own world, unsaved edits included, into the
    /// inventory as one world item, as the World Editor's Save to Inventory
    /// does. Only in its own world.
    StashWorld(StashWholeArgs),
    /// Take an item out of the inventory.
    Unstash(ItemArgs),
    /// Put an inventory item on the avatar: a thing on its socket, or a
    /// whole avatar instead of the one worn - or a catalogue avatar, by its
    /// slug.
    Wear(ItemArgs),
    /// Load a world over the agent's own, as the Inventory's Load into my
    /// world does: an inventory world item, by its name, or a catalogue
    /// world, by its slug. It replaces everything in the world; `undo`
    /// takes it back, and it is unsaved until `save`.
    Load(LoadArgs),
    /// New worlds, as the World Editor's window for them rolls them: six at
    /// a time in words, and one of them, by its recipe, over the agent's own.
    World(WorldArgs),
    /// Take a worn item off the avatar.
    TakeOff(ItemArgs),
    /// Offer a gift to another player in the agent's world, or answer one
    /// the admin offered the agent. Anyone else's offer is declined the
    /// moment it arrives.
    Gift(GiftArgs),
    /// Read and work the game's own interface, window by window, as a
    /// person does. `agent ui` alone says what is open; `agent ui show
    /// <window>` lists a window's controls by the paths the rest take.
    Ui(UiArgs),
    /// Play the world's courses and hunts: check them all, go to a course's
    /// start, start a hunt over. What happens in a run or a hunt arrives as
    /// events (`run_started`, `gate_passed`, `run_finished`, `piece_found`,
    /// `hunt_completed` and the rest).
    Play(PlayArgs),
    /// The openings of the world one walks through into another place: each
    /// one's name, where it leads, whether the other side answers, and where
    /// it stands. With a world, the openings that one has to lead to.
    /// `asking` true: the other side has not answered yet, ask again.
    Openings(OpeningsArgs),
}

#[derive(Args, Debug)]
pub struct OpeningsArgs {
    #[command(flatten)]
    pub account: AccountArg,
    /// Another player's world, by their DID or handle. The world the agent is
    /// in when left out.
    pub world: Option<String>,
}

#[derive(Args, Debug)]
pub struct PlayArgs {
    #[command(subcommand)]
    pub action: PlayAction,
}

#[derive(Subcommand, Debug)]
pub enum PlayAction {
    /// Check every course and hunt in the world, as the World Editor checks
    /// one: whether it is ready, its problems and warnings, and where its
    /// pieces stand - a course's starts, gates in order and finishes, a
    /// hunt's tokens and which are found.
    Check(AccountArg),
    /// Stand just before a course's start, facing through it toward its
    /// first gate (or its finish), on the ground: going straight ahead
    /// begins a run. A run under way ends, as any move of the body ends it.
    Start(CourseArg),
    /// Start a hunt or a game over, by its name (both, when both use it).
    /// A hunt: the agent's finds in it are forgotten, its found tokens show
    /// again, its count and clock restart. A game: its rules start over as
    /// the visit begins, with the hunts and courses they listen to. Best
    /// times and everything else stay as they are.
    Reset(NameArg),
}

#[derive(Args, Debug)]
pub struct CourseArg {
    #[command(flatten)]
    pub account: AccountArg,
    /// The course, by its name.
    pub course: String,
}

#[derive(Args, Debug)]
pub struct NameArg {
    #[command(flatten)]
    pub account: AccountArg,
    /// The hunt or the game, by its name.
    pub name: String,
}

#[derive(Args, Debug)]
pub struct UiArgs {
    /// `--account`, wherever on the line it was given.
    #[arg(id = ACCOUNT, from_global)]
    pub account: Option<String>,
    /// With `agent ui` alone: a PNG of the whole interface as a person
    /// sees it - drawn only when asked - and where it was written.
    #[arg(long)]
    pub picture: bool,
    #[command(subcommand)]
    pub action: Option<UiAction>,
}

#[derive(Subcommand, Debug)]
pub enum UiAction {
    /// List a window's controls and words - or the dialog the agent's
    /// click raised, or `toasts` - each by its path.
    Show {
        /// The window, by its title (World Editor) or key (world_editor).
        window: String,
        /// Also a PNG of the window as a person sees it, and where it was
        /// written: what the listing cannot carry - pictures, colours,
        /// what overlaps what.
        #[arg(long)]
        picture: bool,
    },
    /// Open a window, as its toolbar button does, and list it.
    Open {
        /// The window, by its title (World Editor) or key (world_editor).
        window: String,
    },
    /// Close a window. Every open window costs its drawing every frame.
    Close {
        /// The window, by its title or key.
        window: String,
    },
    /// Click a button, a checkbox, a tab, a section's header, or a row of
    /// a list.
    Click {
        /// The control's path, as `ui show` lists it (`Avatar > Re-roll`),
        /// or enough of its end to name one control.
        path: String,
    },
    /// Type into a text field, replacing what it holds.
    Type {
        /// The field's path, as `ui show` lists it.
        path: String,
        /// What to type.
        text: String,
        /// Press Enter after, as a person does to apply a field.
        #[arg(long)]
        enter: bool,
    },
    /// Set a slider or a number field.
    Set {
        /// The control's path, as `ui show` lists it.
        path: String,
        /// The value. The control holds it to its own range.
        #[arg(allow_hyphen_values = true)]
        value: f64,
    },
    /// Pick an option from a combo box or a menu.
    Choose {
        /// The combo box's or menu button's path, as `ui show` lists it.
        path: String,
        /// The option, as the list shows it.
        option: String,
    },
    /// Scroll a window's list to read what is below the fold. A control
    /// out of view needs none: working it scrolls it into view first.
    Scroll {
        /// The window, by its title.
        window: String,
        /// How far, in points: positive goes down, negative up.
        #[arg(allow_hyphen_values = true)]
        points: f32,
    },
    /// Show the rows under a row of a tree - one `ui show` lists with
    /// `"open": false` - by its closer, as a person opens it. The selection
    /// stays as it was; the answer names the rows now shown under it, and
    /// says `more_below` when they go on past the list's fold (`ui scroll`).
    Expand {
        /// The row's path, as `ui show` lists it.
        path: String,
    },
    /// Hide the rows under a row of a tree, by its closer.
    Collapse {
        /// The row's path, as `ui show` lists it.
        path: String,
    },
}

#[derive(Args, Debug)]
pub struct StashArgs {
    #[command(flatten)]
    pub account: AccountArg,
    /// What: a thing in the agent's own world, by its name, or a catalogue
    /// entry, by its slug - or, with --from-avatar, the name to stash a
    /// part of the agent's body under.
    pub what: String,
    /// Stash a part of the agent's own body instead: the node at this JSON
    /// pointer, as `agent avatar get /record/body/visuals` shows it, with
    /// the nodes under it. Its origin becomes the item's. Works in any
    /// world, as editing the avatar does.
    #[arg(long, value_name = "POINTER")]
    pub from_avatar: Option<String>,
}

#[derive(Args, Debug)]
pub struct StashWholeArgs {
    #[command(flatten)]
    pub account: AccountArg,
    /// The name to keep it under - with a suffix if an item already has
    /// it. When absent, the game's own: the body's name or what it is, the
    /// world's name.
    pub name: Option<String>,
}

#[derive(Args, Debug)]
pub struct LoadArgs {
    #[command(flatten)]
    pub account: AccountArg,
    /// The world: an inventory world item, by the name `inventory` gives
    /// it, or a catalogue world, by its slug (`worlds_...`).
    pub item: String,
    /// Wait for an inventory world to land - its parts may be fetched from
    /// the account first - and print how it went.
    #[arg(long)]
    pub wait: bool,
}

#[derive(Args, Debug)]
pub struct AvatarArgs {
    #[command(subcommand)]
    pub action: AvatarAction,
}

#[derive(Subcommand, Debug)]
pub enum AvatarAction {
    /// Print the avatar as JSON - or the part at a JSON pointer.
    Get(JsonGetArgs),
    /// Replace the part at a JSON pointer with a JSON value. Numbers are
    /// written the way the record stores them: whole numbers, a decimal
    /// scaled by 10 000 (1.5 is 15000).
    Set(JsonSetArgs),
    /// Roll nine new avatars and say what each is, with the recipe that
    /// makes it. Changes nothing.
    Roll(AvatarRollArgs),
    /// Wear the avatar of a recipe: at once, one step of `undo avatar`,
    /// unsaved until `save avatar`. In any world.
    Use(AvatarUseArgs),
}

#[derive(Args, Debug)]
pub struct AvatarRollArgs {
    #[command(flatten)]
    pub account: AccountArg,
    /// The recipe to go out from, instead of the avatar the agent wears: a
    /// `recipe` an earlier roll gave.
    #[arg(long)]
    pub like: Option<String>,
    /// What stays: `kind`, or `family` for any of its family, `style`; of a
    /// person `frame`, `age`, `build`, `face`, `skin`, `hair`, `clothes`,
    /// `extras`, `walk`; of a craft `shape`, `colours`, `finish`; or a slider
    /// by its far end, `ornate`, `worn`, `strange`, `cartoon`. A wrong word is
    /// answered with those that go.
    #[arg(long, value_delimiter = ',')]
    pub keep: Vec<String>,
}

#[derive(Args, Debug)]
pub struct AvatarUseArgs {
    #[command(flatten)]
    pub account: AccountArg,
    /// The recipe, as `avatar roll` gives it, or a number as its seed.
    pub recipe: String,
    /// Leave what the agent wears or holds, or the parts it put on its craft,
    /// behind instead of taking them along.
    #[arg(long)]
    pub leave_mine: bool,
}

#[derive(Args, Debug)]
pub struct WorldArgs {
    #[command(subcommand)]
    pub action: WorldAction,
}

#[derive(Subcommand, Debug)]
pub enum WorldAction {
    /// Roll six new worlds and say what each is, with the recipe that makes
    /// it. Changes nothing.
    Roll(WorldRollArgs),
    /// Make the world of a recipe the agent's own: live, one step of `undo`,
    /// unsaved until `save`. Only in its own world.
    Use(WorldUseArgs),
}

#[derive(Args, Debug)]
pub struct WorldRollArgs {
    #[command(flatten)]
    pub account: AccountArg,
    /// The recipe to go out from, instead of the world the agent stands in:
    /// a `recipe` an earlier roll gave.
    #[arg(long)]
    pub like: Option<String>,
    /// What stays: `land`, `place`, `style`, `climate`, `sky`, `life`,
    /// `game`, `ground`, in Berlin `borough`; with `-kind` behind land, place,
    /// climate or borough the kind alone; or a slider by its far end,
    /// `settled`, `dramatic`, `ancient`, `strange`, `lively`.
    #[arg(long, value_delimiter = ',')]
    pub keep: Vec<String>,
}

#[derive(Args, Debug)]
pub struct WorldUseArgs {
    #[command(flatten)]
    pub account: AccountArg,
    /// The recipe, as `world roll` gives it, or a number as its seed.
    pub recipe: String,
    /// Leave what the agent placed itself behind, instead of taking it along.
    #[arg(long)]
    pub leave_mine: bool,
    /// Wait for the world to stand, and print how it went.
    #[arg(long)]
    pub wait: bool,
}

#[derive(Args, Debug)]
pub struct ItemArgs {
    #[command(flatten)]
    pub account: AccountArg,
    /// The item, by the name `inventory` gives it.
    pub item: String,
}

#[derive(Args, Debug)]
pub struct GiftArgs {
    #[command(subcommand)]
    pub action: GiftAction,
}

#[derive(Subcommand, Debug)]
pub enum GiftAction {
    /// Offer a player in the agent's world an inventory item, by its name -
    /// a thing, a whole avatar, or a whole world once the inventory holding
    /// it is saved - or a catalogue thing, by its slug. A gift is a copy:
    /// the agent keeps its own. A whole avatar or world goes only to a
    /// player whose game can take one.
    Give(GiveArgs),
    /// Accept the admin's gift offer. Saved at once when the agent may save.
    /// A world is fetched from the admin's saved copy first, and lands a
    /// moment later: `--wait` for it, or read its `gift_world_landed` event.
    Accept(AcceptArgs),
    /// Decline the admin's gift offer.
    Decline(OfferArgs),
}

#[derive(Args, Debug)]
pub struct GiveArgs {
    #[command(flatten)]
    pub account: AccountArg,
    /// Whom: a DID, or a handle (with or without its @).
    pub player: String,
    /// What: an inventory item's name, or a catalogue entry's slug.
    pub item: String,
    /// Wait for their answer - or for the offer to lapse - and print it. A
    /// world is answered once it has landed with them, or failed to.
    #[arg(long)]
    pub wait: bool,
}

#[derive(Args, Debug)]
pub struct OfferArgs {
    #[command(flatten)]
    pub account: AccountArg,
    /// The offer, by the id its `gift_offered` event gives.
    pub offer_id: u64,
}

#[derive(Args, Debug)]
pub struct AcceptArgs {
    #[command(flatten)]
    pub offer: OfferArgs,
    /// For a world: wait until it has landed in the inventory, or failed
    /// to, and print how. Anything else lands with the answer.
    #[arg(long)]
    pub wait: bool,
}

#[derive(Args, Debug)]
pub struct PlacementsArgs {
    #[command(flatten)]
    pub account: AccountArg,
    /// Only those within this many metres of the agent.
    #[arg(long, value_name = "METRES")]
    pub within: Option<f32>,
}

#[derive(Args, Debug)]
pub struct CatalogueArgs {
    #[command(flatten)]
    pub account: AccountArg,
    /// Words to look for in an entry's slug, name, section or description -
    /// an avatar's family or craft, a world's theme, ground or borough.
    pub search: Option<String>,
}

#[derive(Args, Debug)]
pub struct PlaceArgs {
    #[command(flatten)]
    pub account: AccountArg,
    /// What to place, looked for in this order: a thing the world holds,
    /// by its name (as `placements` lists them); an inventory thing, by its
    /// name (as `inventory` lists them); a catalogue entry, by its slug (as
    /// `catalogue` lists them).
    pub slug: String,
    /// Where: a point's x and z in world metres. A few metres ahead of the
    /// agent when absent.
    #[arg(
        long,
        num_args = 2,
        value_names = ["X", "Z"],
        allow_negative_numbers = true
    )]
    pub at: Option<Vec<f32>>,
    /// Which way it faces, in degrees clockwise seen from above: 0 faces
    /// -Z, 90 faces +X.
    #[arg(long, value_name = "DEGREES", allow_negative_numbers = true)]
    pub yaw: Option<f32>,
    /// Look the name up in the inventory only, as a drop from the Inventory
    /// window places it - for an inventory thing whose name the world
    /// already holds.
    #[arg(long)]
    pub inventory: bool,
}

#[derive(Args, Debug)]
pub struct LayArgs {
    #[command(flatten)]
    pub account: AccountArg,
    /// What to lay: `path`, `fence`, `hedge`, `trees` or `lamps`; one kind
    /// of these by its name (`iron_fence`, `gas_lamp`); or anything `place`
    /// takes, one beside the next.
    #[arg(required_unless_present = "again", conflicts_with = "again")]
    pub what: Option<String>,
    /// The points it goes through, x and z in world metres: "0,0 12,0 12,-8".
    #[arg(
        long,
        value_name = "X,Z X,Z ...",
        allow_hyphen_values = true,
        required_unless_present = "again"
    )]
    pub points: Option<String>,
    /// How far apart they stand, in metres. A fence's panels and a hedge's
    /// bushes always meet, and need none.
    #[arg(long, value_name = "METRES")]
    pub every: Option<f32>,
    /// Lay the row at this placement anew, through other points or with
    /// another distance, in place of laying a new one.
    #[arg(long, value_name = "INDEX")]
    pub again: Option<usize>,
}

#[derive(Args, Debug)]
pub struct ShapeArgs {
    #[command(subcommand)]
    pub action: ShapeAction,
}

#[derive(Subcommand, Debug)]
pub enum ShapeAction {
    /// List what is shaped into the ground, by index.
    List(AccountArg),
    /// Lay a new shape on the ground, over those already there.
    Add(ShapeAddArgs),
    /// Move a shape, or change its points or its numbers.
    Move(ShapeMoveArgs),
    /// Take a shape off the ground again.
    Remove(ShapeRemoveArgs),
}

#[derive(Args, Debug)]
pub struct ShapeAddArgs {
    #[command(flatten)]
    pub account: AccountArg,
    /// `hill`, `level`, `river`, `ramp`, `bay` or `crater`.
    pub kind: String,
    /// Where, x and z in world metres: one point ("40,-12"), or the line it
    /// follows ("40,-12 60,0 90,4"). A river and a ramp need two or more.
    #[arg(long, value_name = "X,Z ...", allow_hyphen_values = true)]
    pub points: String,
    #[command(flatten)]
    pub numbers: ShapeNumberArgs,
}

#[derive(Args, Debug)]
pub struct ShapeMoveArgs {
    #[command(flatten)]
    pub account: AccountArg,
    /// Which shape, by the index `shape list` gives it.
    pub index: usize,
    /// Carry the whole of it, its middle to this x and z.
    #[arg(
        long,
        num_args = 2,
        value_names = ["X", "Z"],
        allow_negative_numbers = true,
        conflicts_with = "points"
    )]
    pub to: Option<Vec<f32>>,
    /// Run it through other points.
    #[arg(long, value_name = "X,Z ...", allow_hyphen_values = true)]
    pub points: Option<String>,
    #[command(flatten)]
    pub numbers: ShapeNumberArgs,
}

#[derive(Args, Debug)]
pub struct ShapeRemoveArgs {
    #[command(flatten)]
    pub account: AccountArg,
    /// Which shape, by the index `shape list` gives it.
    pub index: usize,
    /// Leave what stands there at a height of its own where it is.
    #[arg(long)]
    pub leave: bool,
}

/// A shape's numbers: what is not given stays, or starts, as it is.
#[derive(Args, Debug)]
pub struct ShapeNumberArgs {
    /// How wide its middle is, in metres.
    #[arg(long, value_name = "METRES")]
    pub width: Option<f32>,
    /// How far its sides run out past the middle, in metres.
    #[arg(long, value_name = "METRES")]
    pub sides: Option<f32>,
    /// How far it lifts the ground, or sinks it, in metres. Below 0 a hill
    /// is a hollow and a level place lies deeper. A ramp has none.
    #[arg(long, value_name = "METRES", allow_negative_numbers = true)]
    pub height: Option<f32>,
    /// From 0, smooth as drawn, to 1, as wind and rain leave it.
    #[arg(long, value_name = "0..1")]
    pub weathered: Option<f32>,
    /// Another number, another set of crags.
    #[arg(long)]
    pub seed: Option<u32>,
    /// What a tunnel is made of: rock, stone, timber, concrete or metal.
    #[arg(long, value_name = "WHAT")]
    pub made: Option<String>,
    /// Whether a tunnel comes out: `through`, `cave`, or `ground` for as the
    /// land has it, which is what it starts as.
    #[arg(long, value_name = "HOW")]
    pub end: Option<String>,
    /// Leave what stands there at a height of its own where it is. Without
    /// it, it goes up and down with the ground.
    #[arg(long)]
    pub leave: bool,
}

/// A placement by the index `placements` gives it, or one copy of an
/// instance set as `N.c`: copy `c` of the set at index `N` (#1644).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PlacementTarget {
    pub index: usize,
    pub copy: Option<usize>,
}

impl std::str::FromStr for PlacementTarget {
    type Err = String;

    fn from_str(text: &str) -> Result<Self, String> {
        let refused =
            || format!("{text:?} names no placement: give its index, or N.c for copy c of set N");
        let (index, copy) = match text.split_once('.') {
            Some((index, copy)) => (index, Some(copy)),
            None => (text, None),
        };
        Ok(PlacementTarget {
            index: index.parse().map_err(|_| refused())?,
            copy: copy
                .map(|copy| copy.parse().map_err(|_| refused()))
                .transpose()?,
        })
    }
}

#[derive(Args, Debug)]
pub struct MoveArgs {
    #[command(flatten)]
    pub account: AccountArg,
    /// Which placement, by the index `placements` gives it - or `N.c`,
    /// copy `c` of the set at `N`, which keeps its own lift.
    pub index: PlacementTarget,
    /// The point's x, in world metres.
    #[arg(allow_negative_numbers = true)]
    pub x: f32,
    /// The point's z, in world metres.
    #[arg(allow_negative_numbers = true)]
    pub z: f32,
    /// Turn it to face this way too, in degrees clockwise seen from above:
    /// 0 faces -Z, 90 faces +X.
    #[arg(long, value_name = "DEGREES", allow_negative_numbers = true)]
    pub yaw: Option<f32>,
}

#[derive(Args, Debug)]
pub struct RemoveArgs {
    #[command(flatten)]
    pub account: AccountArg,
    /// Which placement, by the index `placements` gives it - or `N.c`,
    /// copy `c` of the set at `N`. The ones after it move down one.
    pub index: PlacementTarget,
}

#[derive(Args, Debug)]
pub struct DetachArgs {
    #[command(flatten)]
    pub account: AccountArg,
    /// Which copy, as `N.c`: copy `c` of the set at index `N`. The copies
    /// after it move down one, and the new placement is the world's last.
    pub copy: PlacementTarget,
}

#[derive(Args, Debug)]
pub struct RenewFireArgs {
    #[command(flatten)]
    pub account: AccountArg,
    /// Which placement, by the index `placements` gives it. Everything else
    /// that stands the same item changes with it.
    #[arg(required_unless_present = "all", conflicts_with = "all")]
    pub index: Option<usize>,
    /// Every old fire in the world.
    #[arg(long)]
    pub all: bool,
}

#[derive(Args, Debug)]
pub struct RecordJsonArgs {
    #[command(subcommand)]
    pub action: JsonAction,
}

#[derive(Subcommand, Debug)]
pub enum JsonAction {
    /// Print the record as JSON - or the part at a JSON pointer.
    Get(JsonGetArgs),
    /// Replace the part at a JSON pointer with a JSON value. Numbers are
    /// written the way the record stores them: whole numbers, a decimal
    /// scaled by 10 000 (1.5 is 15000).
    Set(JsonSetArgs),
}

#[derive(Args, Debug)]
pub struct JsonGetArgs {
    #[command(flatten)]
    pub account: AccountArg,
    /// A JSON pointer, such as /environment or /placements/3; the whole
    /// record when absent.
    pub pointer: Option<String>,
}

#[derive(Args, Debug)]
pub struct JsonSetArgs {
    #[command(flatten)]
    pub account: AccountArg,
    /// Where: a JSON pointer, such as /environment/fog_visibility; '' for
    /// the whole record.
    pub pointer: String,
    /// The new value, as JSON - a string needs its quotes: '"text"'.
    #[arg(required_unless_present = "file", conflicts_with = "file")]
    pub value: Option<String>,
    /// Read the new value from this file instead.
    #[arg(long, value_name = "PATH")]
    pub file: Option<std::path::PathBuf>,
}

#[derive(Args, Debug)]
pub struct RecordArg {
    #[command(flatten)]
    pub account: AccountArg,
    /// Which record: the agent's world, its avatar, or its inventory.
    #[arg(value_enum, default_value_t = EditRecord::Room)]
    pub record: EditRecord,
}

#[derive(Args, Debug)]
pub struct SaveArgs {
    #[command(flatten)]
    pub record: RecordArg,
    /// Wait for the save to land - saved or failed - and print how.
    #[arg(long)]
    pub wait: bool,
    /// Save over the copy a held-back save found: another session's, or one
    /// a newer version of the game wrote (#2068). What it holds and this
    /// does not is lost; the `save_failed` event names it.
    #[arg(long, conflicts_with = "take_theirs")]
    pub keep_mine: bool,
    /// Drop the unsaved edits and take the copy a held-back save found.
    #[arg(long)]
    pub take_theirs: bool,
}

#[derive(Args, Debug)]
pub struct FollowArgs {
    #[command(flatten)]
    pub account: AccountArg,
    /// Whom: a DID, or a handle (with or without its @).
    pub peer: String,
    /// How close to keep, in metres.
    #[arg(long, value_name = "METRES", default_value_t = crate::config::FOLLOW_DISTANCE_M)]
    pub distance: f32,
    /// Run all the way, not only to catch up.
    #[arg(long)]
    pub run: bool,
    /// A standing follow (#1852): when the follow ends - the player gone, or
    /// an errand (a walk, a turn, a drive, a trip) put in its place - start
    /// it again whenever the player is in the agent's world and nothing else
    /// is under way, until `halt` or another `follow` (even a refused one).
    /// Taken while they are away, to start when they come. A restart forgets
    /// it.
    #[arg(long)]
    pub standing: bool,
    /// Wait for the follow to end - halted, the player gone, or travel - and
    /// print how.
    #[arg(long)]
    pub wait: bool,
}

#[derive(Args, Debug)]
pub struct FaceArgs {
    #[command(flatten)]
    pub account: AccountArg,
    /// Whom or where: a player's DID or handle, or a point's x and z in
    /// world metres.
    #[arg(
        num_args = 1..=2,
        value_names = ["PLAYER_OR_X", "Z"],
        allow_negative_numbers = true,
        required = true
    )]
    pub target: Vec<String>,
    /// Wait for the turn to end and print how.
    #[arg(long)]
    pub wait: bool,
}

#[derive(Args, Debug)]
pub struct LookArgs {
    #[command(flatten)]
    pub account: AccountArg,
    /// Where the picture is taken from.
    #[arg(long, value_enum, default_value_t = LookView::Play)]
    pub view: LookView,
    /// Which way to look, in degrees clockwise from where the agent faces:
    /// 0 ahead, 90 right, 180 behind, -90 left.
    #[arg(
        long,
        value_name = "DEGREES",
        allow_negative_numbers = true,
        conflicts_with = "at"
    )]
    pub heading: Option<f32>,
    /// Look toward a point on the ground instead: its x and z, in world
    /// metres (as `status` gives positions).
    #[arg(
        long,
        num_args = 2,
        value_names = ["X", "Z"],
        allow_negative_numbers = true
    )]
    pub at: Option<Vec<f32>>,
    /// Write the picture here rather than in the agent's own directory,
    /// which keeps only the most recent ones.
    #[arg(long, value_name = "PATH")]
    pub out: Option<std::path::PathBuf>,
}

#[derive(Args, Debug)]
pub struct TravelArgs {
    #[command(flatten)]
    pub account: AccountArg,
    /// Whose world: a DID, a handle (with or without its @), or `home` for
    /// the agent's own.
    pub to: String,
    /// Wait for the trip to end - arrived or failed - and print how.
    #[arg(long)]
    pub wait: bool,
    /// Leave even though the agent's own world has unsaved edits, and lose
    /// them. Without this or --save-edits, such a trip is refused.
    #[arg(long, conflicts_with = "save_edits")]
    pub discard_edits: bool,
    /// Save the agent's own world's unsaved edits, and leave once the save
    /// has landed. Needs --allow-save at start.
    #[arg(long)]
    pub save_edits: bool,
}

#[derive(Args, Debug)]
pub struct DriveArgs {
    #[command(flatten)]
    pub account: AccountArg,
    /// Segments in order, each KEYS@SECONDS: the keys held together, joined
    /// by `+` (W, A, S, D, Q, E, SPACE, SHIFT, any case), `none` for none -
    /// `W@4 W+D@0.6 W@3 none@2` accelerates 4 s, swings right 0.6 s, runs
    /// on 3 s and coasts 2 s. At most 64 segments, 60 s each, 180 s in all.
    /// The keys change on the daemon's frames, 30 a second, so a segment is
    /// held for whole frames and one under 33 ms can be skipped.
    #[arg(required = true, value_name = "KEYS@SECONDS")]
    pub segments: Vec<String>,
    /// Wait for the drive to end and print its report, instead of returning
    /// as soon as it starts.
    #[arg(long)]
    pub wait: bool,
}

#[derive(Args, Debug)]
pub struct WalkToArgs {
    #[command(flatten)]
    pub account: AccountArg,
    /// Where: a point's x and z in world metres (as `status` gives
    /// positions), or a player's DID or handle - then the agent walks to
    /// `--distance` short of where they stand, on the line from itself, and
    /// turns to face them, and the command waits for both (#1456).
    #[arg(
        num_args = 1..=2,
        value_names = ["X_OR_PLAYER", "Z"],
        allow_negative_numbers = true,
        required = true
    )]
    pub target: Vec<String>,
    /// With a player: how far short of them to stop, in metres.
    #[arg(long, value_name = "METRES", default_value_t = crate::config::FOLLOW_DISTANCE_M)]
    pub distance: f32,
    /// Run rather than walk (hold Shift).
    #[arg(long)]
    pub run: bool,
    /// A body that flies goes there low (#2113): a hand over the floor, up and
    /// down ramps and steps, under a lintel, and `stuck` at a wall as a walker
    /// is. Nothing changes for a body on foot or on wheels.
    #[arg(long)]
    pub low: bool,
    /// Wait for the walk to end - arrived, stuck, halted or cut short - and
    /// print how, instead of returning as soon as it starts.
    #[arg(long)]
    pub wait: bool,
}

#[derive(Args, Debug)]
pub struct ThroughArgs {
    #[command(flatten)]
    pub account: AccountArg,
    /// The opening's name, as `openings` lists it.
    pub name: String,
    /// Run rather than walk (hold Shift).
    #[arg(long)]
    pub run: bool,
    /// Wait until the agent stands in the other place - or has not got there,
    /// with `why` - and print that, instead of returning as soon as it starts.
    #[arg(long)]
    pub wait: bool,
}

#[derive(Args, Debug)]
pub struct DoArgs {
    #[command(flatten)]
    pub account: AccountArg,
    /// What to do.
    #[arg(value_parser = ["wave", "stroke", "feed"])]
    pub deed: String,
}

#[derive(Args, Debug)]
pub struct SayArgs {
    #[command(flatten)]
    pub account: AccountArg,
    /// What to say: one line. Newlines become spaces, and a line longer than
    /// the chat window allows is cut.
    pub text: String,
}

/// Which agent a command is for: `--account`, wherever on the line it was
/// given. [`AccountFlag`] declares it; this only reads it back.
#[derive(Args, Debug)]
pub struct AccountArg {
    #[arg(id = ACCOUNT, from_global)]
    pub name: Option<String>,
}

#[derive(Args, Debug)]
pub struct RunArgs {
    #[command(flatten)]
    pub account: AccountArg,
    /// The world to enter, as its owner's DID. The agent's own by default.
    #[arg(long, value_name = "DID", value_parser = room_did)]
    pub room: Option<String>,
    /// Run with no account: a stand-in identity, alone in its seeded world
    /// (or the --room it names). Nobody sees it and nothing it does is
    /// saved - for trying the agent out. Its identity resolves nowhere, so
    /// once it travels away it cannot travel back `home`.
    // Refused with `--account`, which `AccountFlag` checks wherever on the
    // line that stands (#1473).
    #[arg(long)]
    pub offline: bool,
    /// Offline only: stand in as this identity instead - its seeded world
    /// and its seeded body. A DID no directory knows keeps them seeded:
    /// `did:plc:agentofflinecar22222222e` drives a car,
    /// `did:plc:agentofflineboat2222222d` a hover-boat,
    /// `did:plc:agentofflineair222222222` flies an airship,
    /// `did:plc:agentofflinebeast22222ia` walks as a wolf, and
    /// `did:plc:agentofflinewinged2222cu` is an owl. Other commands reach it
    /// with `--account <DID>`.
    #[arg(long, value_name = "DID", requires = "offline", value_parser = room_did)]
    pub stand_in: Option<String>,
    /// Testing only, offline: fly the default airplane in place of the
    /// stand-in's own locomotion, its body left as it is - no seeded body
    /// is an airplane (#1431).
    #[arg(long, requires = "offline", hide = true)]
    pub wear_airplane: bool,
    /// The one player whose chat the agent hears, as a handle or DID. Every
    /// other player's lines are dropped unread, so nobody else can talk the
    /// agent into anything; with no admin it hears no chat at all. A handle
    /// that does not resolve stops the start.
    #[arg(long, value_name = "HANDLE_OR_DID", value_parser = account_name)]
    pub admin: Option<String>,
    /// Let the agent save its world and its avatar to its account, where
    /// every visitor sees them. Without it the agent can still edit - what
    /// it changes is seen by whoever is there, and gone when it stops - but
    /// `save` is refused.
    #[arg(long)]
    pub allow_save: bool,
}

/// `run`: what `start` takes, and what `start` hands the daemon it launches.
#[derive(Args, Debug)]
pub struct DaemonArgs {
    #[command(flatten)]
    pub run: RunArgs,
    /// The handle `start` resolved `--admin` from, so `status` can show it
    /// without looking it up again. A label only: the admin is the DID.
    #[arg(long, hide = true, requires = "admin", value_name = "HANDLE")]
    pub admin_handle: Option<String>,
}

#[derive(Args, Debug)]
pub struct EventsArgs {
    #[command(flatten)]
    pub account: AccountArg,
    /// The `seq` of the last event already seen; 0 for everything the agent
    /// still keeps.
    #[arg(long, default_value_t = 0)]
    pub since: u64,
    /// Seconds to wait for something to happen when nothing has yet. The
    /// agent waits at most a minute per call.
    #[arg(long, value_name = "SECONDS", default_value_t = 0)]
    pub wait: u64,
}

#[derive(Args, Debug)]
pub struct LoginArgs {
    /// The account's PDS or sign-in server. A bare host gets https://.
    #[arg(long, default_value = DEFAULT_PDS, value_parser = pds_url)]
    pub pds: String,
    /// The relay the agent joins rooms through. A pasted URL is cut down to
    /// its host.
    #[arg(long, default_value = DEFAULT_RELAY_HOST, value_parser = relay_host)]
    pub relay: String,
    /// The agent's account, as a handle or DID. Signing in as any other
    /// account is refused, so a browser still signed in as you cannot hand
    /// the agent your identity.
    // Its own arg, under the global's id: that keeps the global off this
    // help, which says what `--account` means here, and still hands this
    // field one given before `login` (#1473).
    #[arg(id = ACCOUNT, long, value_name = "HANDLE_OR_DID")]
    pub account: Option<String>,
    /// Only print the sign-in address; do not open a browser.
    #[arg(long)]
    pub no_browser: bool,
}

/// `--pds`: an http(s) URL. A bare host is unambiguous, so it gets
/// `https://` rather than an error.
fn pds_url(raw: &str) -> Result<String, String> {
    let trimmed = raw.trim().trim_end_matches('/');
    if trimmed.is_empty() {
        return Err(format!("empty; the default is {DEFAULT_PDS}"));
    }
    if !trimmed.contains("://") {
        return Ok(format!("https://{trimmed}"));
    }
    if trimmed.starts_with("https://") || trimmed.starts_with("http://") {
        return Ok(trimmed.to_owned());
    }
    Err(format!("{trimmed:?} is not an http(s):// URL"))
}

/// `--relay`: a bare host, which the room address is built around. A pasted
/// scheme and trailing slash are dropped.
fn relay_host(raw: &str) -> Result<String, String> {
    let host = ["wss://", "ws://", "https://", "http://"]
        .iter()
        .fold(raw.trim(), |host, scheme| {
            host.strip_prefix(scheme).unwrap_or(host)
        })
        .trim_end_matches('/');
    if host.is_empty() {
        return Err(format!("empty; the default is {DEFAULT_RELAY_HOST}"));
    }
    if host.contains('/') {
        return Err(format!("{host:?} is not a bare host name"));
    }
    Ok(host.to_owned())
}

/// `--admin`: a DID, or a handle with or without its @. Handles are
/// lower-case ASCII names with a dot in them; anything else is a typo best
/// caught before a lookup is spent on it.
fn account_name(raw: &str) -> Result<String, String> {
    let name = raw.trim();
    if name.starts_with("did:") {
        return room_did(name);
    }
    let handle = name.trim_start_matches('@').to_ascii_lowercase();
    let well_formed = handle.contains('.')
        && !handle.starts_with(['.', '-'])
        && !handle.ends_with(['.', '-'])
        && handle
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-');
    if well_formed {
        Ok(handle)
    } else {
        Err(format!(
            "{name:?} is neither a handle (name.example.com) nor a DID (did:plc:...)"
        ))
    }
}

/// `--room`: a DID - `did:<method>:<id>`, both parts non-empty.
fn room_did(raw: &str) -> Result<String, String> {
    let did = raw.trim();
    let mut parts = did.splitn(3, ':');
    match (parts.next(), parts.next(), parts.next()) {
        (Some("did"), Some(method), Some(id)) if !method.is_empty() && !id.is_empty() => {
            Ok(did.to_owned())
        }
        _ => Err(format!("{did:?} is not a DID (did:plc:... or did:web:...)")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::CommandFactory as _;

    #[test]
    fn the_command_line_is_well_formed() {
        Cli::command().debug_assert();
    }

    #[test]
    fn login_defaults_to_the_apps_own_pds_and_relay() {
        let cli = Cli::try_parse_from(["agent", "login"]).expect("parses");
        let Command::Login(args) = cli.command else {
            panic!("login");
        };
        assert_eq!(args.pds, DEFAULT_PDS);
        assert_eq!(args.relay, DEFAULT_RELAY_HOST);
        assert_eq!(args.account, None);
        assert!(!args.no_browser);
    }

    /// Offline has no account to name, so naming one is a mistake worth
    /// saying rather than a choice silently ignored - wherever on the line
    /// it stands (#1473).
    #[test]
    fn offline_and_an_account_are_exclusive() {
        assert!(Cli::try_parse_from(["agent", "start", "--offline"]).is_ok());
        for verb in ["start", "run"] {
            for line in [
                ["--account", "a.test", verb, "--offline"],
                [verb, "--account", "a.test", "--offline"],
                [verb, "--offline", "--account", "a.test"],
            ] {
                let refused = parse(&line).unwrap_err();
                assert_eq!(refused.kind(), ErrorKind::ArgumentConflict, "{line:?}");
            }
        }
    }

    /// The whole line, after the program's name.
    fn parse(line: &[&str]) -> Result<Cli, clap::Error> {
        Cli::try_parse_from(std::iter::once("agent").chain(line.iter().copied()))
    }

    /// What `agent WORDS... --help` prints.
    fn help_for(words: &[&str]) -> String {
        let shown = parse(&[words, &["--help"]].concat()).unwrap_err();
        assert_eq!(shown.kind(), ErrorKind::DisplayHelp, "{words:?}");
        shown.to_string()
    }

    /// #1473: `--account` goes anywhere on a two-verb line - before the
    /// first verb, between the two, after the second, or at the very end -
    /// and names the same account wherever it stands.
    #[test]
    fn an_account_goes_anywhere_on_room_get() {
        for line in [
            ["--account", "a.test", "room", "get", "/x"],
            ["room", "--account", "a.test", "get", "/x"],
            ["room", "get", "--account", "a.test", "/x"],
            ["room", "get", "/x", "--account", "a.test"],
        ] {
            let cli = parse(&line).unwrap_or_else(|e| panic!("{line:?}: {e}"));
            let Command::Room(RecordJsonArgs {
                action: JsonAction::Get(get),
            }) = cli.command
            else {
                panic!("{line:?}: room get");
            };
            assert_eq!(
                (get.account.name.as_deref(), get.pointer.as_deref()),
                (Some("a.test"), Some("/x")),
                "{line:?}"
            );
        }
    }

    /// #1473: a one-verb command takes `--account` before its verb or
    /// after it.
    #[test]
    fn an_account_goes_anywhere_on_status() {
        for line in [
            ["--account", "did:plc:agent", "status"],
            ["status", "--account", "did:plc:agent"],
        ] {
            let cli = parse(&line).unwrap_or_else(|e| panic!("{line:?}: {e}"));
            let Command::Status(account) = cli.command else {
                panic!("{line:?}: status");
            };
            assert_eq!(account.name.as_deref(), Some("did:plc:agent"), "{line:?}");
        }
    }

    /// #1473: `gift give`, whose own words follow its verbs, takes
    /// `--account` anywhere as well.
    #[test]
    fn an_account_goes_anywhere_on_gift_give() {
        let (whom, what) = ("@friend.test", "lantern");
        for line in [
            ["--account", "a.test", "gift", "give", whom, what],
            ["gift", "--account", "a.test", "give", whom, what],
            ["gift", "give", "--account", "a.test", whom, what],
            ["gift", "give", whom, what, "--account", "a.test"],
        ] {
            let cli = parse(&line).unwrap_or_else(|e| panic!("{line:?}: {e}"));
            let Command::Gift(GiftArgs {
                action: GiftAction::Give(give),
            }) = cli.command
            else {
                panic!("{line:?}: gift give");
            };
            assert_eq!(
                (
                    give.account.name.as_deref(),
                    give.player.as_str(),
                    give.item.as_str()
                ),
                (Some("a.test"), whom, what),
                "{line:?}"
            );
        }
    }

    /// `login` keeps its own `--account` - the one account it may sign in
    /// as - and that meaning on its help, and takes it before its verb
    /// too (#1473).
    #[test]
    fn login_keeps_its_own_account() {
        for line in [
            ["login", "--account", "a.test"],
            ["--account", "a.test", "login"],
        ] {
            let cli = parse(&line).unwrap_or_else(|e| panic!("{line:?}: {e}"));
            let Command::Login(login) = cli.command else {
                panic!("{line:?}: login");
            };
            assert_eq!(login.account.as_deref(), Some("a.test"), "{line:?}");
        }
        let help = help_for(&["login"]);
        assert_eq!(help.matches("--account").count(), 1, "{help}");
        assert!(help.contains("Signing in as any other account is refused"));
    }

    /// `accounts` lists every session: an account named anywhere on its
    /// line is refused rather than ignored, and its help offers none.
    #[test]
    fn accounts_takes_no_account_anywhere() {
        assert!(parse(&["accounts"]).is_ok());
        for line in [
            ["--account", "a.test", "accounts"],
            ["accounts", "--account", "a.test"],
        ] {
            let refused = parse(&line).unwrap_err();
            assert_eq!(refused.kind(), ErrorKind::ArgumentConflict, "{line:?}");
        }
        assert!(!help_for(&["accounts"]).contains("--account"));
    }

    /// One `--account` on each help page it belongs on, the top one too.
    #[test]
    fn each_help_lists_the_account_once() {
        for words in [
            &[][..],
            &["status"],
            &["room"],
            &["room", "get"],
            &["gift", "give"],
            &["gift", "accept"],
            &["save"],
            &["ui", "show"],
        ] {
            let help = help_for(words);
            assert_eq!(help.matches("--account").count(), 1, "{words:?}: {help}");
        }
    }

    /// #1527: a drive is its segments in order, `--wait` after them.
    #[test]
    fn a_drive_takes_its_segments_and_a_wait() {
        let cli = Cli::try_parse_from(["agent", "drive", "W@2", "W+D@0.5", "none@1", "--wait"])
            .expect("parses");
        let Command::Drive(args) = cli.command else {
            panic!("drive");
        };
        assert_eq!(args.segments, ["W@2", "W+D@0.5", "none@1"]);
        assert!(args.wait);
        assert!(
            Cli::try_parse_from(["agent", "drive"]).is_err(),
            "no segment"
        );
    }

    /// A point west or south of the origin has a minus sign, which clap would
    /// otherwise read as the start of a flag.
    #[test]
    fn a_walk_takes_negative_coordinates() {
        let cli =
            Cli::try_parse_from(["agent", "walk-to", "-12.5", "-3", "--wait"]).expect("parses");
        let Command::WalkTo(args) = cli.command else {
            panic!("walk-to");
        };
        assert_eq!(args.target, ["-12.5", "-3"]);
        assert!(args.wait && !args.run);
    }

    /// #1456: `walk-to` also takes a player - "come here" in one command -
    /// with how far short of them to stop.
    #[test]
    fn a_walk_takes_a_player_and_a_distance() {
        let cli = Cli::try_parse_from(["agent", "walk-to", "@friend.test", "--distance", "2.5"])
            .expect("parses");
        let Command::WalkTo(args) = cli.command else {
            panic!("walk-to");
        };
        assert_eq!(args.target, ["@friend.test"]);
        assert_eq!(args.distance, 2.5);
    }

    /// `--admin` takes a handle the way a person writes one - with its @, in
    /// any case - or a DID, and refuses what is neither before anything is
    /// looked up.
    #[test]
    fn an_admin_is_a_handle_or_a_did() {
        let admin = |raw: &str| {
            let cli = Cli::try_parse_from(["agent", "start", "--admin", raw])?;
            let Command::Start(args) = cli.command else {
                panic!("start");
            };
            Ok::<_, clap::Error>(args.admin)
        };
        assert_eq!(
            admin("@Codewright.bsky.social").unwrap().as_deref(),
            Some("codewright.bsky.social")
        );
        assert_eq!(
            admin("did:plc:z5yhcebtrvzblrojezn6pjgi")
                .unwrap()
                .as_deref(),
            Some("did:plc:z5yhcebtrvzblrojezn6pjgi")
        );
        for typo in [
            "codewright",
            "code wright.bsky.social",
            "@",
            "did:plc:",
            "-a.test",
        ] {
            assert!(admin(typo).is_err(), "{typo:?} was taken");
        }
        let cli = Cli::try_parse_from(["agent", "start"]).expect("parses");
        let Command::Start(args) = cli.command else {
            panic!("start");
        };
        assert_eq!(args.admin, None, "no admin unless one is named");
    }

    /// The label `start` hands its daemon is `run`'s alone - an operator
    /// cannot put a name beside a DID on `start` - and means nothing
    /// without the DID it labels.
    #[test]
    fn only_run_takes_the_admins_handle_and_only_with_an_admin() {
        let run = Cli::try_parse_from([
            "agent",
            "run",
            "--admin",
            "did:plc:admin",
            "--admin-handle",
            "admin.test",
        ])
        .expect("parses");
        let Command::Run(args) = run.command else {
            panic!("run");
        };
        assert_eq!(args.run.admin.as_deref(), Some("did:plc:admin"));
        assert_eq!(args.admin_handle.as_deref(), Some("admin.test"));

        assert!(
            Cli::try_parse_from(["agent", "run", "--admin-handle", "admin.test"]).is_err(),
            "a label with no admin"
        );
        assert!(
            Cli::try_parse_from([
                "agent",
                "start",
                "--admin",
                "did:plc:admin",
                "--admin-handle",
                "admin.test",
            ])
            .is_err(),
            "start resolves its own"
        );
    }

    /// A look is from the game's camera, straight ahead, unless it says
    /// otherwise; a point to look at takes minus signs, and a heading and a
    /// point are two answers to one question.
    #[test]
    fn a_look_takes_a_view_and_one_direction() {
        let parse = |args: &[&str]| {
            let cli = Cli::try_parse_from(["agent", "look"].iter().chain(args))?;
            let Command::Look(look) = cli.command else {
                panic!("look");
            };
            Ok::<_, clap::Error>(look)
        };
        let plain = parse(&[]).expect("parses");
        assert_eq!(plain.view, LookView::Play);
        assert_eq!((plain.heading, plain.at.as_deref()), (None, None));

        let eyes = parse(&["--view", "eyes", "--heading", "-90"]).expect("parses");
        assert_eq!((eyes.view, eyes.heading), (LookView::Eyes, Some(-90.0)));

        let at = parse(&["--at", "-12.5", "40"]).expect("parses");
        assert_eq!(at.at.as_deref(), Some(&[-12.5, 40.0][..]));

        assert!(parse(&["--heading", "90", "--at", "1", "2"]).is_err());
        assert!(
            parse(&["--at", "1"]).is_err(),
            "a point has two coordinates"
        );
    }

    /// `face` takes one player or two coordinates, minus signs and all.
    #[test]
    fn a_face_takes_a_player_or_a_point() {
        let target = |args: &[&str]| {
            let cli = Cli::try_parse_from(["agent", "face"].iter().chain(args))?;
            let Command::Face(face) = cli.command else {
                panic!("face");
            };
            Ok::<_, clap::Error>(face.target)
        };
        assert_eq!(target(&["@friend.test"]).unwrap(), ["@friend.test"]);
        assert_eq!(target(&["-4.5", "12"]).unwrap(), ["-4.5", "12"]);
        assert!(target(&[]).is_err(), "whom or where");
        assert!(target(&["1", "2", "3"]).is_err());
    }

    /// The edit commands take points and turns with minus signs, a
    /// placement by its index, and a record - the world unless the avatar
    /// is named (#1422).
    #[test]
    fn edits_take_points_indices_and_a_record() {
        let parse = |args: &[&str]| {
            Cli::try_parse_from(std::iter::once("agent").chain(args.iter().copied()))
                .map(|cli| cli.command)
        };
        let Command::Place(place) =
            parse(&["place", "lamp_post", "--at", "-4.5", "12", "--yaw", "-90"]).unwrap()
        else {
            panic!("place");
        };
        assert_eq!(place.slug, "lamp_post");
        assert_eq!(place.at.as_deref(), Some(&[-4.5, 12.0][..]));
        assert_eq!(place.yaw, Some(-90.0));
        assert!(!place.inventory);
        assert!(parse(&["place", "lamp_post", "--at", "1"]).is_err());
        let Command::Place(place) = parse(&["place", "Cat Cottage", "--inventory"]).unwrap() else {
            panic!("place");
        };
        assert_eq!(place.slug, "Cat Cottage");
        assert!(place.inventory);
        let Command::Lay(laid) = parse(&[
            "lay",
            "fence",
            "--points",
            "-4,2 8,2.5 8,-9",
            "--every",
            "3",
        ])
        .unwrap() else {
            panic!("lay");
        };
        assert_eq!(laid.what.as_deref(), Some("fence"));
        assert_eq!(laid.points.as_deref(), Some("-4,2 8,2.5 8,-9"));
        assert_eq!((laid.every, laid.again), (Some(3.0), None));
        assert!(parse(&["lay", "fence"]).is_err(), "through which points");
        assert!(parse(&["lay", "--again", "3", "--every", "10"]).is_ok());
        assert!(parse(&["lay", "fence", "--again", "3"]).is_err());
        let Command::Shape(ShapeArgs {
            action: ShapeAction::Add(hill),
        }) = parse(&[
            "shape", "add", "hill", "--points", "-40,12", "--height", "-6",
        ])
        .unwrap()
        else {
            panic!("shape add");
        };
        assert_eq!(
            (hill.kind.as_str(), hill.points.as_str()),
            ("hill", "-40,12")
        );
        assert_eq!(hill.numbers.height, Some(-6.0));
        assert!(parse(&["shape", "add", "hill"]).is_err(), "where");
        assert!(parse(&["shape", "move", "2", "--to", "-4", "9.5"]).is_ok());
        assert!(parse(&["shape", "move", "2", "--to", "1", "2", "--points", "1,2"]).is_err());
        assert!(parse(&["shape", "remove", "0", "--leave"]).is_ok());
        assert!(parse(&["shape", "list"]).is_ok());

        let Command::Follow(follow) = parse(&["follow", "@friend", "--standing"]).unwrap() else {
            panic!("follow");
        };
        assert!(follow.standing && !follow.run);
        let Command::Follow(follow) = parse(&["follow", "@friend"]).unwrap() else {
            panic!("follow");
        };
        assert!(!follow.standing);

        let Command::Move(moved) = parse(&["move", "3", "-1", "-2.5"]).unwrap() else {
            panic!("move");
        };
        assert_eq!(
            (
                moved.index.index,
                moved.index.copy,
                moved.x,
                moved.z,
                moved.yaw
            ),
            (3, None, -1.0, -2.5, None)
        );
        assert!(
            parse(&["remove", "-1"]).is_err(),
            "an index is never negative"
        );
        let Command::RenewFire(one) = parse(&["renew-fire", "3"]).unwrap() else {
            panic!("renew-fire");
        };
        assert_eq!((one.index, one.all), (Some(3), false));
        let Command::RenewFire(all) = parse(&["renew-fire", "--all"]).unwrap() else {
            panic!("renew-fire");
        };
        assert_eq!((all.index, all.all), (None, true));
        assert!(parse(&["renew-fire"]).is_err(), "one, or all by name");
        // A copy of an instance set (#1644).
        let Command::Remove(removed) = parse(&["remove", "4.17"]).unwrap() else {
            panic!("remove");
        };
        assert_eq!(
            removed.index,
            PlacementTarget {
                index: 4,
                copy: Some(17)
            }
        );
        let Command::Detach(detached) = parse(&["detach", "2.0"]).unwrap() else {
            panic!("detach");
        };
        assert_eq!(detached.copy.copy, Some(0));
        assert!(parse(&["remove", "4."]).is_err());
        assert!(parse(&["move", "4.x", "1", "2"]).is_err());

        let Command::Undo(undo) = parse(&["undo"]).unwrap() else {
            panic!("undo");
        };
        assert_eq!(undo.record, EditRecord::Room);
        let Command::Save(save) = parse(&["save", "avatar", "--wait"]).unwrap() else {
            panic!("save");
        };
        assert_eq!(save.record.record, EditRecord::Avatar);
        assert!(save.wait);
        // A held-back save's two answers (#2068), one at a time.
        assert!(!save.keep_mine && !save.take_theirs);
        let Command::Save(save) = parse(&["save", "--take-theirs"]).unwrap() else {
            panic!("save");
        };
        assert!(save.take_theirs && save.record.record == EditRecord::Room);
        assert!(parse(&["save", "--take-theirs", "--keep-mine"]).is_err());
        let Command::Revert(revert) = parse(&["revert", "inventory"]).unwrap() else {
            panic!("revert");
        };
        assert_eq!(revert.record, EditRecord::Inventory);
        assert!(parse(&["revert", "world"]).is_err());
    }

    /// The inventory's and the gifts' commands (#1423): an item by name, a
    /// player and an item for a gift, an offer by its number.
    #[test]
    fn inventory_and_gifts_take_names_players_and_offers() {
        let parse = |args: &[&str]| {
            Cli::try_parse_from(std::iter::once("agent").chain(args.iter().copied()))
                .map(|cli| cli.command)
        };
        let Command::Stash(stash) = parse(&["stash", "lighthouse"]).unwrap() else {
            panic!("stash");
        };
        assert_eq!(stash.what, "lighthouse");
        let Command::TakeOff(off) = parse(&["take-off", "Ship's Lantern"]).unwrap() else {
            panic!("take-off");
        };
        assert_eq!(off.item, "Ship's Lantern");
        assert!(parse(&["inventory"]).is_ok());
        assert!(parse(&["wear"]).is_err(), "wear what");

        let Command::Gift(gift) =
            parse(&["gift", "give", "@friend.test", "lantern", "--wait"]).unwrap()
        else {
            panic!("gift");
        };
        let GiftAction::Give(give) = gift.action else {
            panic!("give");
        };
        assert_eq!(
            (give.player.as_str(), give.item.as_str()),
            ("@friend.test", "lantern")
        );
        assert!(give.wait);
        let Command::Gift(gift) = parse(&["gift", "accept", "7"]).unwrap() else {
            panic!("gift");
        };
        assert!(
            matches!(gift.action, GiftAction::Accept(accept) if accept.offer.offer_id == 7 && !accept.wait)
        );
        assert!(parse(&["gift", "decline", "-1"]).is_err());
        // #1847: an accept may wait for a world to land; a decline may not.
        let Command::Gift(gift) = parse(&["gift", "accept", "7", "--wait"]).unwrap() else {
            panic!("gift");
        };
        assert!(
            matches!(gift.action, GiftAction::Accept(accept) if accept.offer.offer_id == 7 && accept.wait)
        );
        assert!(parse(&["gift", "decline", "7", "--wait"]).is_err());
    }

    /// The avatar's and the world's commands (#1843): the two stashes take
    /// an optional name, `load` takes one world and may wait for it, and
    /// `--account` reaches each of them wherever it stands.
    #[test]
    fn whole_avatars_and_worlds_take_a_name_and_load_may_wait() {
        let parse = |args: &[&str]| {
            Cli::try_parse_from(std::iter::once("agent").chain(args.iter().copied()))
                .map(|cli| cli.command)
        };
        let Command::StashAvatar(avatar) = parse(&["stash-avatar"]).unwrap() else {
            panic!("stash-avatar");
        };
        assert_eq!(avatar.name, None);
        let Command::StashAvatar(avatar) =
            parse(&["stash-avatar", "Sunday best", "--account", "a.test"]).unwrap()
        else {
            panic!("stash-avatar, named");
        };
        assert_eq!(avatar.name.as_deref(), Some("Sunday best"));
        assert_eq!(avatar.account.name.as_deref(), Some("a.test"));
        let Command::StashWorld(world) = parse(&["stash-world", "Harbour"]).unwrap() else {
            panic!("stash-world");
        };
        assert_eq!(world.name.as_deref(), Some("Harbour"));
        assert!(parse(&["stash-world", "a", "b"]).is_err(), "one name");

        let Command::Load(load) = parse(&["load", "Harbour", "--wait"]).unwrap() else {
            panic!("load");
        };
        assert_eq!(load.item, "Harbour");
        assert!(load.wait);
        let Command::Load(load) = parse(&["--account", "a.test", "load", "worlds_x"]).unwrap()
        else {
            panic!("load, slug");
        };
        assert!(!load.wait);
        assert_eq!(load.account.name.as_deref(), Some("a.test"));
        assert!(parse(&["load"]).is_err(), "load what");
    }

    /// A JSON set takes its value inline or from a file - one of them.
    #[test]
    fn a_json_set_takes_a_value_or_a_file() {
        let parse = |args: &[&str]| {
            Cli::try_parse_from(std::iter::once("agent").chain(args.iter().copied()))
                .map(|cli| cli.command)
        };
        let Command::Room(room) = parse(&["room", "set", "/environment/fog", "5000"]).unwrap()
        else {
            panic!("room");
        };
        let JsonAction::Set(set) = room.action else {
            panic!("set");
        };
        assert_eq!(
            (set.pointer.as_str(), set.value.as_deref()),
            ("/environment/fog", Some("5000"))
        );
        assert!(parse(&["avatar", "set", "", "--file", "a.json"]).is_ok());
        assert!(parse(&["room", "set", "/x"]).is_err(), "no value");
        assert!(parse(&["room", "set", "/x", "1", "--file", "a.json"]).is_err());
        let Command::Avatar(avatar) = parse(&["avatar", "get"]).unwrap() else {
            panic!("avatar");
        };
        assert!(matches!(avatar.action, AvatarAction::Get(get) if get.pointer.is_none()));
        let Command::Avatar(rolled) = parse(&["avatar", "roll", "--keep", "kind,hair"]).unwrap()
        else {
            panic!("avatar roll");
        };
        assert!(matches!(rolled.action, AvatarAction::Roll(roll) if roll.keep == ["kind", "hair"]));
        assert!(parse(&["avatar", "use", "7:kind=person", "--leave-mine"]).is_ok());
    }

    /// Unsaved edits are dropped or saved on a trip - not both - and saving
    /// at all is the operator's to allow at start.
    #[test]
    fn a_trip_drops_or_saves_edits_and_saving_is_allowed_at_start() {
        let travel = |extra: &[&str]| {
            Cli::try_parse_from(["agent", "travel", "home"].iter().chain(extra))
                .map(|cli| cli.command)
        };
        assert!(travel(&["--discard-edits"]).is_ok());
        assert!(travel(&["--save-edits"]).is_ok());
        assert!(travel(&["--discard-edits", "--save-edits"]).is_err());

        let Command::Start(start) = Cli::try_parse_from(["agent", "start", "--allow-save"])
            .unwrap()
            .command
        else {
            panic!("start");
        };
        assert!(start.allow_save);
        let Command::Start(start) = Cli::try_parse_from(["agent", "start"]).unwrap().command else {
            panic!("start");
        };
        assert!(!start.allow_save, "saving is off unless allowed");
    }

    /// Wearing the test airplane is an offline thing too.
    #[test]
    fn the_test_airplane_needs_offline() {
        assert!(Cli::try_parse_from(["agent", "start", "--offline", "--wear-airplane"]).is_ok());
        assert!(Cli::try_parse_from(["agent", "start", "--wear-airplane"]).is_err());
    }

    /// A stand-in is an offline thing; naming one online is a mistake.
    #[test]
    fn a_stand_in_needs_offline() {
        assert!(
            Cli::try_parse_from(["agent", "start", "--offline", "--stand-in", "did:plc:boat"])
                .is_ok()
        );
        assert!(Cli::try_parse_from(["agent", "start", "--stand-in", "did:plc:boat"]).is_err());
    }

    #[test]
    fn a_bare_pds_host_gets_https() {
        assert_eq!(pds_url("pds.example/").unwrap(), "https://pds.example");
        assert_eq!(
            pds_url("http://localhost:2583").unwrap(),
            "http://localhost:2583"
        );
        assert!(pds_url("   ").is_err());
        assert!(pds_url("ftp://pds.example").is_err());
    }

    #[test]
    fn a_room_is_named_by_a_did() {
        assert_eq!(room_did(" did:plc:abc ").unwrap(), "did:plc:abc");
        assert_eq!(
            room_did("did:web:host.example").unwrap(),
            "did:web:host.example"
        );
        assert!(room_did("alice.bsky.social").is_err());
        assert!(room_did("did:plc:").is_err());
        assert!(room_did("did::abc").is_err());
    }

    #[test]
    fn a_pasted_relay_url_is_cut_to_its_host() {
        assert_eq!(relay_host("wss://relay.example/").unwrap(), "relay.example");
        assert_eq!(relay_host(" relay.example ").unwrap(), "relay.example");
        assert!(relay_host("wss://").is_err());
        assert!(relay_host("relay.example/overlands/did").is_err());
    }

    /// `ui` alone asks what is open; its verbs take paths with spaces and
    /// `>`s as one argument, numbers with minus signs, and `--account`
    /// anywhere on the line (#1424).
    #[test]
    fn the_interface_takes_paths_numbers_and_an_account_anywhere() {
        let ui = |args: &[&str]| {
            let cli = Cli::try_parse_from(["agent", "ui"].iter().chain(args))?;
            let Command::Ui(ui) = cli.command else {
                panic!("ui");
            };
            Ok::<_, clap::Error>(ui)
        };
        assert!(ui(&[]).unwrap().action.is_none());
        assert!(ui(&["--picture"]).unwrap().picture);
        assert!(matches!(
            ui(&["show", "Avatar", "--picture"]).unwrap().action,
            Some(UiAction::Show { picture: true, .. })
        ));
        let typed = ui(&["type", "Avatar > Search", "lamp", "--enter"]).unwrap();
        assert!(matches!(
            typed.action,
            Some(UiAction::Type { ref path, ref text, enter: true })
                if path == "Avatar > Search" && text == "lamp"
        ));
        assert!(matches!(
            ui(&["set", "Avatar > hair > width", "-0.5"]).unwrap().action,
            Some(UiAction::Set { value, .. }) if value == -0.5
        ));
        assert!(matches!(
            ui(&["scroll", "Avatar", "-200"]).unwrap().action,
            Some(UiAction::Scroll { points, .. }) if points == -200.0
        ));
        assert!(matches!(
            ui(&["expand", "World Editor > oak  (Cuboid)"]).unwrap().action,
            Some(UiAction::Expand { path }) if path == "World Editor > oak  (Cuboid)"
        ));
        assert!(matches!(
            ui(&["collapse", "oak  (Cuboid)"]).unwrap().action,
            Some(UiAction::Collapse { path }) if path == "oak  (Cuboid)"
        ));
        assert!(ui(&["expand"]).is_err(), "an expand names a row");
        let at_the_end = ui(&["show", "World Editor", "--account", "did:plc:a"]).unwrap();
        assert_eq!(at_the_end.account.as_deref(), Some("did:plc:a"));
        assert!(ui(&["click"]).is_err(), "a click names a control");
    }

    /// `play check`, `play start <course>` and `play reset <name>` (#2012,
    /// #2013, #2021): a name with spaces is one argument, and `--account` stands
    /// anywhere on the line.
    #[test]
    fn play_takes_a_course_or_a_hunt_and_an_account_anywhere() {
        let play = |args: &[&str]| {
            let cli = Cli::try_parse_from(["agent", "play"].iter().chain(args))?;
            let Command::Play(play) = cli.command else {
                panic!("play");
            };
            Ok::<_, clap::Error>(play.action)
        };
        assert!(matches!(
            play(&["check"]).unwrap(),
            PlayAction::Check(AccountArg { name: None })
        ));
        assert!(matches!(
            play(&["start", "Ridge run", "--account", "did:plc:a"]).unwrap(),
            PlayAction::Start(CourseArg { ref course, ref account })
                if course == "Ridge run" && account.name.as_deref() == Some("did:plc:a")
        ));
        assert!(matches!(
            play(&["reset", "Lost seeds"]).unwrap(),
            PlayAction::Reset(NameArg { ref name, .. }) if name == "Lost seeds"
        ));
        assert!(play(&["start"]).is_err(), "a start names a course");
        assert!(play(&["reset"]).is_err(), "a reset names a hunt or a game");
        assert!(play(&[]).is_err(), "play takes a verb");
    }
}
