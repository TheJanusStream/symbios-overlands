//! The window for new avatars (#2121): some of them at a time as small
//! figures, as many as one likes to see (#2136), what each is made of as lines
//! to choose, roll or lock, one of them large and turning under the mouse, and
//! any of them tried on.
//!
//! It opens from the Avatar editor, which steps aside for it. Opening changes
//! nothing. What somebody tries on is theirs live and unsaved, as everything
//! that editor does, and Undo has the avatar from before back whole. What was
//! rolled is there as long as they are signed in.
//!
//! * [`picks`] - what is chosen and locked, and what a roll and a change make
//!   of it;
//! * [`window`] - the window and the bar it folds to;
//! * [`wear`] - putting one on, what of the owner's comes along, and the way
//!   back;
//! * [`typed`] - rolls and avatars in words, for an agent.
//!
//! It is the sister of the window for new worlds ([`crate::ui::new_world`]):
//! the pieces both are made of are in [`crate::ui::rolling`]. The figures are
//! the studio's ([`crate::figure_studio`]), and what a part can look like is
//! told by [`crate::pds::avatar::looks`].

use std::sync::Arc;

use bevy::prelude::*;

mod picks;
pub mod typed;
mod wear;
mod window;

pub use wear::{follow_new_avatar, wear_new_avatar};
pub use window::new_avatar_ui;

use crate::figure_studio::{Sitter, Ticket};
use crate::pds::AvatarRecord;
use crate::pds::avatar::looks::{Look, Offers, Search};
use crate::seeded::{AvatarPart, AvatarRecipe};
use crate::state::LocalSettings;
use crate::ui::rolling::Dice;
use crate::ui::rolling::count;
use crate::ui::rolling::history::Rolls;
use picks::Picks;

/// How many figures a roll has for somebody who never chose another number, and
/// for the agent client, which reads of them.
const FIGURES: usize = LocalSettings::NEW_AVATARS_SHOWN as usize;

/// One of the figures: rolled, or the avatar somebody wears that no recipe
/// says.
#[derive(Clone)]
pub(crate) enum Candidate {
    Rolled(AvatarRecipe),
    Own(Arc<Own>),
}

/// An avatar that was made by hand, or saved before anything could tell what
/// it was rolled from.
pub(crate) struct Own {
    record: Arc<AvatarRecord>,
    sitter: Sitter,
}

impl PartialEq for Candidate {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Rolled(one), Self::Rolled(other)) => one == other,
            (Self::Own(one), Self::Own(other)) => one.sitter.ticket() == other.sitter.ticket(),
            _ => false,
        }
    }
}

impl Candidate {
    fn own(record: &AvatarRecord) -> Self {
        let record = Arc::new(record.clone());
        let sitter = Sitter::saved(record.clone());
        Self::Own(Arc::new(Own { record, sitter }))
    }

    fn recipe(&self) -> Option<&AvatarRecipe> {
        match self {
            Self::Rolled(recipe) => Some(recipe),
            Self::Own(_) => None,
        }
    }

    fn sitter(&self) -> Sitter {
        match self {
            Self::Rolled(recipe) => recipe.into(),
            Self::Own(own) => own.sitter.clone(),
        }
    }

    /// Whether it has a head to look at from near: people and animals.
    fn has_a_face(&self) -> bool {
        match self {
            Self::Rolled(recipe) => recipe.kind.chassis().is_rigged(),
            Self::Own(own) => own.record.body.rigged_ref().is_some(),
        }
    }
}

/// The exploring under way: the rolls, what is locked, and who does it.
struct Exploring {
    /// Whose it is: another account starts afresh.
    did: String,
    rolls: Rolls<Candidate>,
    picks: Picks,
    dice: Dice,
    /// The last recipe that was picked: what a roll goes out from while the
    /// picked one is somebody's own.
    from: AvatarRecipe,
}

impl Exploring {
    /// The picked one's recipe, or what goes for it.
    fn recipe(&self) -> AvatarRecipe {
        *self.rolls.open().made().recipe().unwrap_or(&self.from)
    }

    /// What is picked is what rolls and changes go out from.
    fn look_at_picked(&mut self) {
        if let Some(recipe) = self.rolls.open().made().recipe() {
            self.from = *recipe;
        }
    }
}

/// A chosen look on its way: the number that gives it is being found.
struct Searching {
    search: Search,
    /// The line it is chosen in, which says it at once.
    part: AvatarPart,
    look: Look,
}

/// How the large figure is looked at.
#[derive(Clone, Copy, Debug, Default)]
struct Viewed {
    turned: f32,
    /// Where it is between the whole figure and its face, and where it goes.
    near: f32,
    to: f32,
}

/// The pictures on show while others are being made.
#[derive(Default)]
struct Pictures {
    /// The last finished figure at each tile's place, and the large one's.
    had: [Option<Ticket>; count::MOST],
    /// While a slider moves, the one step of it whose picture is made: the
    /// next begins when it is there, or none would ever be.
    step: Option<Candidate>,
    /// The frames the window is open, up to [`Self::AFTER`].
    open_for: u8,
}

impl Pictures {
    /// How many frames after its window the first figure is asked for. The
    /// first body a browser draws holds it up while its programs are compiled,
    /// and that is not to be the frame the window comes up in.
    const AFTER: u8 = 3;

    fn may_begin(&self) -> bool {
        self.open_for >= Self::AFTER
    }
}

/// What the window holds between two frames. It outlives its window, so that
/// what was rolled is there when it is opened again; a logout resets it.
#[derive(Resource)]
pub struct NewAvatar {
    exploring: Option<Exploring>,
    /// How many are shown at a time.
    count: usize,
    /// Whether what the owner made themselves comes along.
    keeps_own: bool,
    /// The recipe as text, while it is shown, and why it could not be read.
    text: Option<(String, Option<String>)>,
    worn: wear::Worn,
    viewed: Viewed,
    pictures: Pictures,
    searching: Option<Searching>,
    /// What there is to choose, for the kinds that were looked at last.
    offers: Vec<Offers>,
    /// The window opened this frame, or its tiles moved: the picked one gets
    /// the keyboard.
    opened: bool,
    /// The Avatar editor was open before, and comes back after.
    from_editor: bool,
    asked: Option<wear::Ask>,
    wear: wear::Wearing,
}

impl Default for NewAvatar {
    fn default() -> Self {
        Self {
            exploring: None,
            count: FIGURES,
            keeps_own: true,
            text: None,
            worn: wear::Worn::default(),
            viewed: Viewed::default(),
            pictures: Pictures::default(),
            searching: None,
            offers: Vec::new(),
            opened: false,
            from_editor: false,
            asked: None,
            wear: wear::Wearing::default(),
        }
    }
}

impl NewAvatar {
    /// Open the window over the Avatar editor, which steps aside for it.
    pub(crate) fn open(&mut self, panels: &mut crate::ui::toolbar::UiPanels) {
        self.from_editor = panels.avatar;
        panels.avatar = false;
        panels.new_avatar = true;
        self.opened = true;
    }

    /// Make sure there is something to show `did`: what was rolled before, or
    /// a first roll. The first figure is oneself. It is picked where its recipe
    /// is known, and else the one their account draws, whose lines there are to
    /// go on from.
    fn explore(&mut self, did: &str, now: f64) {
        let salt = crate::seeded::fnv1a_64(did);
        let worn = self.worn.candidate.clone();
        let stale = self.exploring.as_ref().is_none_or(|one| one.did != did);
        if !stale {
            let Some(one) = &mut self.exploring else {
                return;
            };
            // Back where they were, or on what they wear if they changed it
            // elsewhere meanwhile.
            if let Some(worn) = worn
                && one.rolls.find(&worn).is_none()
            {
                let tiles = Self::first(worn, salt, &one.picks, self.count, &mut one.dice);
                one.rolls.roll(tiles.0, false);
                one.rolls.pick(tiles.1);
                one.look_at_picked();
                self.pictures = Pictures::default();
            }
            return;
        }
        let own = AvatarRecipe::for_seed(salt);
        let picks = Picks::default();
        let mut dice = Dice::shaken(now, salt);
        let worn = worn.unwrap_or(Candidate::Rolled(own));
        let (tiles, picked) = Self::first(worn, salt, &picks, self.count, &mut dice);
        let mut rolls = Rolls::new(tiles);
        rolls.pick(picked);
        let mut exploring = Exploring {
            did: did.to_owned(),
            rolls,
            picks,
            dice,
            from: own,
        };
        exploring.look_at_picked();
        self.exploring = Some(exploring);
        self.pictures = Pictures::default();
        self.searching = None;
    }

    /// A roll that begins with `worn`, and which of it is picked.
    fn first(
        worn: Candidate,
        salt: u64,
        picks: &Picks,
        count: usize,
        dice: &mut Dice,
    ) -> (Vec<Candidate>, usize) {
        let from = worn.recipe().copied();
        let own = AvatarRecipe::for_seed(salt);
        let mut tiles = vec![worn];
        if from.is_none() {
            tiles.push(Candidate::Rolled(own));
        }
        let missing = count.saturating_sub(tiles.len());
        let rolled = beside(&tiles, picks, &from.unwrap_or(own), false, missing, dice);
        tiles.extend(rolled);
        (tiles, usize::from(from.is_none()))
    }

    /// The open page has as many figures as are to be shown: more are rolled
    /// with what is locked, and like the others where those are all alike.
    fn fill(&mut self) {
        let Some(exploring) = &mut self.exploring else {
            return;
        };
        let made = exploring.recipe();
        let Exploring {
            rolls, picks, dice, ..
        } = exploring;
        let moved = rolls.show(self.count, |page, missing| {
            beside(&page.tiles, picks, &made, page.is_alike(), missing, dice)
        });
        if moved {
            // Others stand there now: nobody's picture stands in for theirs.
            self.pictures.had = default();
            self.opened = true;
        }
    }
}

/// `count` more figures round `made`, beside those that are `there`.
fn beside(
    there: &[Candidate],
    picks: &Picks,
    made: &AvatarRecipe,
    alike: bool,
    count: usize,
    dice: &mut Dice,
) -> Vec<Candidate> {
    let there: Vec<AvatarRecipe> = there
        .iter()
        .filter_map(|one| one.recipe().copied())
        .collect();
    let rolled = picks.more(made, alike, &there, count, dice);
    rolled.into_iter().map(Candidate::Rolled).collect()
}

#[cfg(test)]
mod tests;
