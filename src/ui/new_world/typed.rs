//! The window's rolls for somebody without a screen (#2119): six worlds and
//! what is said of each, as text, and one of them by its recipe's line made
//! the world they stand in - with the same locks, the same dice and the same
//! way in as the window's.

use super::picks::{Part, Picks};
use super::walk::Ask;
use super::{Here, NewWorld};
use crate::pace::Pace;
use crate::seeded::Blueprint;
use crate::ui::rolling::Dice;
use crate::ui::rolling::lines::Lock;
use crate::worlds::Sketch;

/// The sliders by the word at their far end.
const SLIDERS: [&str; 5] = ["settled", "dramatic", "ancient", "strange", "lively"];

/// Six new worlds round `like` - or round the world there is, `live` of
/// `did` - that keep what `keep` names: a line of the window (`land`), its
/// kind alone (`land-kind`), or a slider by its far end (`settled`).
pub fn rolled(
    like: Option<Blueprint>,
    live: &crate::pds::RoomRecord,
    did: &str,
    keep: &[String],
    now: f64,
) -> Result<Vec<(Blueprint, Sketch)>, String> {
    let salt = crate::seeded::fnv1a_64(did);
    let here = Here::of(live, did);
    let from = like.or(here.blueprint).or(here.square);
    let from = from.unwrap_or_else(|| Blueprint::for_seed(salt));
    let mut picks = Picks::new(&from);
    for word in keep {
        hold(&mut picks, &from, word)?;
    }
    if picks.nothing_to_roll(&from) {
        return Err("all of it is kept, so there is nothing to roll".to_owned());
    }
    let mut dice = Dice::shaken(now, salt);
    let rolled = picks.roll(&from, false, super::TILES, &mut dice);
    Ok(rolled.into_iter().map(|one| (one, said(one))).collect())
}

/// What is said of `blueprint`'s world, without a picture.
pub fn said(blueprint: Blueprint) -> Sketch {
    let mut pace = Pace::at_once();
    let sketch = crate::worlds::sketch_in_steps(blueprint, &[], &mut pace);
    futures_lite::future::block_on(sketch)
}

fn hold(picks: &mut Picks, from: &Blueprint, word: &str) -> Result<(), String> {
    let word = word.trim().to_lowercase();
    let parts: &[Part] = match from {
        Blueprint::Own(_) => &Part::OWN,
        Blueprint::Berlin(_) => &Part::BERLIN,
    };
    let own = from.berlin().is_none();
    if let Some(slider) = SLIDERS.iter().position(|end| own && *end == word) {
        picks.holds.sliders[slider] = true;
        return Ok(());
    }
    let (name, lock) = match word.strip_suffix("-kind") {
        Some(name) => (name, Lock::Kind),
        None => (word.as_str(), Lock::Exact),
    };
    let part = parts.iter().find(|part| part.name().to_lowercase() == name);
    let Some(&part) = part.filter(|part| lock == Lock::Exact || part.has_kinds()) else {
        let mut can: Vec<String> = Vec::new();
        for part in parts {
            let name = part.name().to_lowercase();
            if part.has_kinds() {
                can.push(format!("{name}-kind"));
            }
            can.push(name);
        }
        if own {
            can.extend(SLIDERS.map(str::to_owned));
        }
        return Err(format!(
            "{word:?} is nothing a roll can keep here; it can keep {}",
            can.join(", ")
        ));
    };
    picks.set_lock(part, lock);
    Ok(())
}

impl NewWorld {
    /// Whether a world is being made.
    pub fn is_making(&self) -> bool {
        self.asked.is_some() || self.walk.making().is_some()
    }

    /// Have `blueprint`'s world, `name`, made and laid over the owner's own
    /// for good, with what they placed themselves if `keeps_own`.
    pub fn have(&mut self, blueprint: Blueprint, name: String, keeps_own: bool) {
        self.keeps_own = keeps_own;
        self.asked = Some(Ask::Walk {
            blueprint,
            name,
            for_good: true,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_typed_roll_keeps_what_it_is_told_to() {
        let from = Blueprint::read("7").expect("a seed is a recipe");
        let from = match from {
            Blueprint::Own(recipe) => recipe,
            Blueprint::Berlin(_) => crate::seeded::Recipe::for_seed(7),
        };
        let live = crate::worlds::build_room(7, "did:plc:me");
        let keep = [
            "land-kind".to_owned(),
            "Style".to_owned(),
            "ancient".to_owned(),
        ];
        let like = Some(Blueprint::Own(from));
        let rolled = rolled(like, &live, "did:plc:me", &keep, 1.0).expect("it rolls");
        assert_eq!(rolled.len(), 6);
        for (one, sketch) in rolled {
            let Blueprint::Own(one) = one else {
                panic!("a line of an own ground is kept");
            };
            assert_eq!((one.land, one.theme), (from.land, from.theme));
            assert_eq!(one.sliders.values()[2], from.sliders.values()[2]);
            assert!(!sketch.name.is_empty() && sketch.pictures.is_empty());
        }
        let odd = super::rolled(like, &live, "did:plc:me", &["style-kind".to_owned()], 1.0);
        let why = odd.expect_err("a style has no kinds");
        assert!(
            why.contains("land-kind") && why.contains("settled"),
            "{why}"
        );
    }
}
