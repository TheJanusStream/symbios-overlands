//! The window for new worlds (#2119): some of them at a time as small models,
//! as many as one likes to see (#2136), what each is made of as lines to
//! choose, roll or lock, and a walk through any of them.
//!
//! Its owner opens it from the World Editor, in a world of their own.
//! Opening changes nothing. The world they pick becomes theirs live and
//! unsaved, as everything the World Editor does, and one step of its undo
//! takes it back; while they walk through it the window is a slim bar with
//! that step on it. What was rolled before is there as long as they are
//! signed in, whether the window is open or not.
//!
//! * [`picks`] - what is chosen and locked, and what a roll and a change
//!   make of it;
//! * [`window`] - the window and the bar;
//! * [`typed`] - the same rolls as text, for the agent client;
//! * [`walk`] - making the world picked, the way into it and the way back.
//!
//! The pieces that are not about worlds are in [`crate::ui::rolling`].

use bevy::prelude::*;

mod picks;
pub mod typed;
mod walk;
mod window;

pub use walk::{follow_new_world, land_new_world};
pub use window::new_world_ui;
pub(crate) use window::step_button;

use crate::seeded::Blueprint;
use crate::state::LocalSettings;
use crate::ui::rolling::Dice;
use crate::ui::rolling::count;
use crate::ui::rolling::history::Rolls;
use crate::ui::rolling::sketches::{Key, Sketches};
use picks::Picks;

/// How many worlds a roll has for somebody who never chose another number, and
/// for the agent client, which reads them.
const TILES: usize = LocalSettings::NEW_WORLDS_SHOWN as usize;

/// What a sketch says of a world besides its pictures.
#[derive(Clone, Debug)]
pub(crate) struct Said {
    name: String,
    words: Vec<String>,
    holds: Vec<String>,
    light: Option<crate::worlds::Light>,
}

/// The exploring under way: the rolls, what is locked, and who does it.
struct Exploring {
    /// Whose it is: another account starts afresh.
    did: String,
    rolls: Rolls<Blueprint>,
    picks: Picks,
    dice: Dice,
}

/// What the window holds between two frames. It outlives its window, so that
/// what was rolled is there when it is opened again; a logout resets it.
#[derive(Resource)]
pub struct NewWorld {
    exploring: Option<Exploring>,
    /// How many are shown at a time.
    count: usize,
    /// The world the window is to open on, where it is not theirs.
    on: Option<Blueprint>,
    sketches: Sketches<Said>,
    /// Whether what the owner placed themselves comes along.
    keeps_own: bool,
    /// The recipe as text, while it is shown, and why it could not be read.
    text: Option<(String, Option<String>)>,
    /// What the world they stand in says of itself.
    here: Here,
    /// They see it in a first visit's good light
    /// ([`crate::visit_light`]), whatever hour is its own.
    by_day: bool,
    /// The window opened this frame, or its tiles moved: the picked one gets
    /// the keyboard.
    opened: bool,
    /// The World Editor was open before, and comes back after.
    from_editor: bool,
    /// What was asked for and is yet to be begun.
    asked: Option<walk::Ask>,
    walk: walk::Walking,
}

impl Default for NewWorld {
    fn default() -> Self {
        Self {
            exploring: None,
            count: TILES,
            on: None,
            sketches: Sketches::default(),
            keeps_own: true,
            text: None,
            here: Here::default(),
            by_day: false,
            opened: false,
            from_editor: false,
            asked: None,
            walk: walk::Walking::default(),
        }
    }
}

/// The world its owner stands in, as far as the window asks.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Here {
    /// What it was made from, where it remembers.
    blueprint: Option<Blueprint>,
    /// In real Berlin the square it stands on, whatever made it.
    square: Option<Blueprint>,
    /// How much of it they placed themselves.
    own: crate::pds::Owners,
}

impl Here {
    fn of(record: &crate::pds::RoomRecord, did: &str) -> Self {
        let square = record.geo_source.as_ref();
        let square = square.and_then(|source| source.berlin_square());
        let seed = crate::seeded::fnv1a_64(did);
        Self {
            blueprint: record.grown.as_ref().and_then(|grown| grown.blueprint()),
            square: square.map(|square| Blueprint::Berlin(crate::seeded::Quarter { seed, square })),
            own: crate::pds::owners_count(record),
        }
    }
}

impl NewWorld {
    /// Open the window over the World Editor, which steps aside for it.
    pub(crate) fn open(&mut self, panels: &mut crate::ui::toolbar::UiPanels) {
        self.from_editor = panels.world_editor;
        panels.world_editor = false;
        panels.new_world = true;
        self.opened = true;
    }

    /// Open the window on `blueprint`: a world of the Catalogue's.
    pub(crate) fn open_on(
        &mut self,
        blueprint: Blueprint,
        panels: &mut crate::ui::toolbar::UiPanels,
    ) {
        self.on = Some(blueprint);
        self.open(panels);
    }

    /// The window comes up for `did`, who stands in `live`.
    fn opens(
        &mut self,
        did: &str,
        now: f64,
        live: Option<&crate::pds::RoomRecord>,
        settings: Option<&LocalSettings>,
    ) {
        self.opened = true;
        // From then on [`follow_new_world`] keeps it.
        if let Some(live) = live {
            self.here = Here::of(live, did);
        }
        if let Some(settings) = settings {
            self.count = count::nearest(settings.new_worlds_shown);
        }
        let on = self.on.take();
        self.explore(did, now, on);
        self.fill();
    }

    /// The open page has as many worlds as are to be shown: more are rolled
    /// with what is locked, and like the others where those are all alike.
    fn fill(&mut self) {
        let Some(Exploring {
            rolls, picks, dice, ..
        }) = &mut self.exploring
        else {
            return;
        };
        let moved = rolls.show(self.count, |page, missing| {
            picks.more(page.made(), page.is_alike(), &page.tiles, missing, dice)
        });
        if moved {
            self.sketches.clear(0..count::MOST);
            self.opened = true;
        }
    }

    /// Make sure there is something to show `did`: what was rolled before, or
    /// a first roll round the world they stand in - or round the one their
    /// account draws, where that does not say what it was made from. With
    /// `on`, that one is picked.
    fn explore(&mut self, did: &str, now: f64, on: Option<Blueprint>) {
        let salt = crate::seeded::fnv1a_64(did);
        let begin = on
            .or(self.here.blueprint)
            .or(self.here.square)
            .unwrap_or_else(|| Blueprint::for_seed(salt));
        let stale = self.exploring.as_ref().is_none_or(|one| one.did != did);
        if stale {
            let picks = Picks::new(&begin);
            let mut dice = Dice::shaken(now, salt);
            let mut tiles = vec![begin];
            tiles.extend(picks.more(&begin, false, &tiles, self.count - 1, &mut dice));
            self.exploring = Some(Exploring {
                did: did.to_owned(),
                rolls: Rolls::new(tiles),
                picks,
                dice,
            });
            return;
        }
        let Some(one) = &mut self.exploring else {
            return;
        };
        match one.rolls.find(&begin) {
            Some((page, tile)) => {
                one.rolls.go(page);
                one.rolls.pick(tile);
            }
            None => {
                let mut tiles = vec![begin];
                let missing = self.count - 1;
                tiles.extend(
                    one.picks
                        .more(&begin, false, &tiles, missing, &mut one.dice),
                );
                one.rolls.roll(tiles, false);
            }
        }
        one.picks.look_at(&begin);
    }
}

/// The text a sketch of `blueprint` is kept by.
fn key(blueprint: &Blueprint) -> Key {
    blueprint.line().into()
}

#[cfg(test)]
mod tests;
