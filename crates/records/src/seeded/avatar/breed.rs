//! What an animal is: one of the engine's species, or a cross of two of one
//! family (#2128).

use symbios_avatar::AnimalParams;
use symbios_avatar::animal::species::{self, Family, Species};
use symbios_avatar::plan::{Cross, Rolls};

use crate::seeded::recipe::plain;

/// A species, or a cross of two.
#[derive(Clone, Copy, Debug)]
pub struct Breed {
    pub species: &'static Species,
    /// The other of a cross, and how far this one goes toward it, `0..=1`.
    cross: Option<(&'static Species, f32)>,
}

impl PartialEq for Breed {
    fn eq(&self, other: &Self) -> bool {
        let named = |of: &Self| (of.species.name, of.cross.map(|(with, at)| (with.name, at)));
        named(self) == named(other)
    }
}

impl Breed {
    pub fn pure(species: &'static Species) -> Self {
        Self {
            species,
            cross: None,
        }
    }

    /// `species` gone `share` of the way to `with`, or `species` alone where the
    /// two do not cross: with itself, or outside its family.
    pub fn cross(species: &'static Species, with: &'static Species, share: f32) -> Self {
        // As a record keeps it.
        let share = (share.clamp(0.0, 1.0) * 1000.0).round() / 1000.0;
        let crosses = with.family == species.family && with.name != species.name && share > 0.0;
        Self {
            species,
            cross: crosses.then_some((with, share)),
        }
    }

    /// The other of a cross.
    pub fn crossed(&self) -> Option<&'static Species> {
        self.cross.map(|(with, _)| with)
    }

    /// What a record says it is; the first species stands in for one this build
    /// does not know, as it does where the body is drawn.
    pub fn of(params: &AnimalParams) -> Self {
        match params.crossed() {
            Some((with, share)) => Self::cross(params.kind(), with, share),
            None => Self::pure(params.kind()),
        }
    }

    /// A plain one of it.
    pub fn params(&self) -> AnimalParams {
        AnimalParams {
            cross: self.cross.map(|(with, share)| Cross {
                with: with.name.into(),
                share,
            }),
            ..AnimalParams::of(self.species)
        }
    }

    /// The one `rolls` draws, of `family` or of any.
    pub fn drawn(family: Option<Family>, rolls: &Rolls) -> Self {
        let mut params = AnimalParams::default();
        params.reroll_kind(rolls, family);
        Self::of(&params)
    }

    /// `Wolf`, `Wolf and fox`.
    pub fn label(&self) -> String {
        let mut said = capital(self.species.name);
        if let Some(with) = self.crossed() {
            said += " and ";
            said += with.name;
        }
        said
    }

    /// How a recipe's line has it: `nine-tailed-fox`, `wolf+fox/0.4`.
    pub(super) fn written(&self) -> String {
        let word = |of: &Species| of.name.replace(' ', "-");
        match self.cross {
            Some((with, share)) => format!("{}+{}/{share}", word(self.species), word(with)),
            None => word(self.species),
        }
    }

    /// What [`Self::written`] wrote, `None` where this build does not know the
    /// species. A cross of two that do not cross is the first of them.
    pub(super) fn read(kind: &str, share: Option<&str>) -> Option<Self> {
        let find = |name: &str| {
            let same = |of: &&Species| plain(of.name) == plain(name);
            species::ALL.iter().find(same)
        };
        let Some((own, with)) = kind.split_once('+') else {
            return find(kind).map(Self::pure);
        };
        let own = find(own)?;
        let share = share
            .and_then(|share| share.trim().parse::<f32>().ok())
            .filter(|share| share.is_finite())
            .unwrap_or(0.5);
        Some(find(with).map_or(Self::pure(own), |with| Self::cross(own, with, share)))
    }
}

impl Breed {
    /// What a line written before there were species says: the plainest of its
    /// kind, and of a cross the one it was more of is no longer asked.
    pub(super) fn of_old(kind: &str) -> Option<Self> {
        let first = kind.split('+').next().unwrap_or(kind);
        let own = match plain(first).as_str() {
            "dog" => &species::RETRIEVER,
            "cat" => &species::HOUSE_CAT,
            // A horse is one now.
            _ => return Self::read(first, None),
        };
        Some(Self::pure(own))
    }
}

/// A name as it begins a line.
pub fn capital(name: &str) -> String {
    let mut letters = name.chars();
    letters.next().map_or_else(String::new, |first| {
        first.to_uppercase().chain(letters).collect()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What is written is read back the same, of every species and of every two
    /// that cross.
    #[test]
    fn every_breed_reads_back_as_it_was_written() {
        for own in &species::ALL {
            for with in &species::ALL {
                let breed = Breed::cross(own, with, 0.375);
                let crosses = own.family == with.family && own.name != with.name;
                assert_eq!(breed.crossed().is_some(), crosses, "{breed:?}");
                let written = breed.written();
                let (kind, share) = match written.split_once('/') {
                    Some((kind, share)) => (kind, Some(share)),
                    None => (written.as_str(), None),
                };
                assert_eq!(Breed::read(kind, share), Some(breed), "{written}");
                assert_eq!(Breed::of(&breed.params()), breed);
            }
        }
        assert_eq!(Breed::read("manticore", None), None);
    }

    /// What a line said of an animal before there were species is still some.
    #[test]
    fn a_line_from_before_there_were_species_is_read() {
        for (old, new) in [
            ("dog", &species::RETRIEVER),
            ("cat", &species::HOUSE_CAT),
            ("cat+horse", &species::HOUSE_CAT),
            ("horse+dog", &species::HORSE),
        ] {
            let read = Breed::read(old, None).or_else(|| Breed::of_old(old));
            assert_eq!(read, Some(Breed::pure(new)), "{old}");
        }
        assert_eq!(Breed::of_old("manticore"), None);
    }
}
