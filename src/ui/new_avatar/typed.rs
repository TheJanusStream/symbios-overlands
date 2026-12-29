//! The window's rolls for somebody without a screen (#2121): nine avatars and
//! what is said of each, as text, and one of them put on by its recipe's line -
//! with the same locks, the same dice and the same way of taking along what
//! somebody made themselves as the window's.

use super::picks::{self, Picks};
use super::wear::Mine;
use super::{Candidate, NewAvatar};
use crate::pds::AvatarRecord;
use crate::pds::avatar::words::AvatarWords;
use crate::seeded::{AvatarKind, AvatarLine, AvatarRecipe};
use crate::ui::rolling::Dice;
use crate::ui::rolling::lines::Lock;

/// The lines that go by one word on every body, and the sliders by the word at
/// their far end.
const WORDS: [(&str, AvatarLine); 7] = [
    ("kind", AvatarLine::Kind),
    ("style", AvatarLine::Style),
    ("finish", AvatarLine::Finish),
    ("ornate", AvatarLine::Ornateness),
    ("worn", AvatarLine::Wear),
    ("strange", AvatarLine::Strange),
    ("cartoon", AvatarLine::Cartoon),
];

/// The word of a line of the window: `kind`, `hair`, `fur`.
fn word(line: AvatarLine, kind: AvatarKind) -> String {
    let own = WORDS.iter().find(|(_, of)| *of == line);
    own.map_or_else(
        || picks::name(line, kind).to_lowercase(),
        |(word, _)| (*word).to_owned(),
    )
}

/// What a roll from a `kind` can keep.
fn words(kind: AvatarKind) -> Vec<(String, AvatarLine, Lock)> {
    let lines = picks::lines(kind).into_iter();
    let lines = lines.chain(picks::sliders(kind));
    let mut words: Vec<_> = lines
        .map(|line| (word(line, kind), line, Lock::Exact))
        .collect();
    words.insert(1, ("family".to_owned(), AvatarLine::Kind, Lock::Kind));
    words
}

impl NewAvatar {
    /// Nine new avatars round `like` - or round `worn`, what `did` wears, or
    /// where that says no recipe round the one their account draws - that keep
    /// what `keep` names: a line of the window (`hair`), or `family` for a kind
    /// of the same family.
    pub fn rolled(
        &mut self,
        like: Option<AvatarRecipe>,
        worn: &AvatarRecord,
        did: &str,
        keep: &[String],
        now: f64,
    ) -> Result<Vec<AvatarRecipe>, String> {
        let salt = crate::seeded::fnv1a_64(did);
        let from = like.or_else(|| {
            self.worn.read(worn, salt);
            self.worn.candidate.as_ref()?.recipe().copied()
        });
        let from = from.unwrap_or_else(|| AvatarRecipe::for_seed(salt));
        let can = words(from.kind);
        let mut picks = Picks::default();
        for asked in keep {
            let asked = asked.trim().to_lowercase();
            let Some((_, line, lock)) = can.iter().find(|(word, ..)| *word == asked) else {
                let can: Vec<&str> = can.iter().map(|(word, ..)| word.as_str()).collect();
                return Err(format!(
                    "{asked:?} is nothing a roll can keep here; it can keep {}",
                    can.join(", ")
                ));
            };
            picks.set_lock(*line, *lock);
        }
        if picks.nothing_to_roll(&from) {
            return Err("all of it is kept, so there is nothing to roll".to_owned());
        }
        let mut dice = Dice::shaken(now, salt);
        Ok(picks.roll(&from, false, super::FIGURES, &mut dice))
    }

    /// The avatar `recipe` says as `did`, who wears `worn`, would put it on:
    /// with what they made themselves if `keeps_own`.
    pub fn dressed(
        &mut self,
        recipe: AvatarRecipe,
        worn: &AvatarRecord,
        did: &str,
        keeps_own: bool,
    ) -> AvatarRecord {
        let salt = crate::seeded::fnv1a_64(did);
        let brought = keeps_own.then(|| super::wear::Brought::of(worn, &mut self.worn, salt));
        let made = super::wear::made(&Candidate::Rolled(recipe), brought);
        self.worn.know(recipe, made.bare);
        made.record
    }

    /// How many things `did` made themselves on `worn` and put on, which come
    /// along to a body that can have them.
    pub fn own_things(&mut self, worn: &AvatarRecord, did: &str) -> usize {
        self.worn.read(worn, crate::seeded::fnv1a_64(did));
        match self.worn.mine {
            Mine::Held(things) => things,
            Mine::Parts { added, .. } => added,
            Mine::Unknown => 0,
        }
    }
}

/// What is said of `recipe`'s avatar.
pub fn said(recipe: &AvatarRecipe) -> AvatarWords {
    let record = crate::vehicles::avatar_for_recipe(recipe);
    crate::vehicles::words_for(recipe, &record)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::seeded::AvatarPart;

    const DID: &str = "did:plc:me";

    #[test]
    fn a_typed_roll_keeps_what_it_is_told_to() {
        let from = AvatarRecipe::for_seed(7).with("kind=person");
        let worn = crate::vehicles::avatar_for_recipe(&from);
        let mut state = NewAvatar::default();
        let keep = ["Hair".to_owned(), "strange".to_owned()];
        let rolled = state
            .rolled(Some(from), &worn, DID, &keep, 1.0)
            .expect("it rolls");
        assert_eq!(rolled.len(), super::super::FIGURES);
        for one in &rolled {
            assert_eq!(one.kind, from.kind);
            assert_eq!(one.root(AvatarPart::Hair), from.root(AvatarPart::Hair));
            assert_eq!(one.strange, from.strange);
            assert!(!said(one).name.is_empty());
        }
        let boat = AvatarRecipe::for_seed(7).with("kind=boat/galleon");
        let odd = state.rolled(Some(boat), &worn, DID, &["hair".to_owned()], 1.0);
        let why = odd.expect_err("a boat has no hair");
        assert!(why.contains("family") && why.contains("worn"), "{why}");
    }
}
