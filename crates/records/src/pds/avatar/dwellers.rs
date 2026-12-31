//! The bodies of those who live in a world (#2160): an animal of a named kind, or
//! somebody dressed as people of a style go.

use symbios_avatar::Archetype;
use symbios_avatar::animal::species;

use super::rolled;
use super::wardrobe::EngineAvatarRecord;
use crate::seeded::ThemeArchetype;
use crate::seeded::avatar::breed::Breed;
use crate::seeded::avatar::recipe::{AvatarKind, AvatarRecipe};

/// An animal called `who`, as the engine rolls one for `seed`, `young` of the way to
/// a calf or a kitten; none where the engine has no such animal. It is as its kind is
/// born and carries nothing else.
pub fn animal(who: &str, seed: u64, young: f32) -> Option<EngineAvatarRecord> {
    let kind = AvatarKind::Animal(Breed::pure(species::named(who)?));
    let mut body = rolled::donor(kind, seed)?;
    body.extras.clear();
    if let Archetype::Animal(animal) = &mut body.archetype {
        animal.traits.young = young.clamp(0.0, 1.0);
    }
    body.sanitize();
    Some(body)
}

/// Whether people of `style` may have wings or horns.
fn is_fabled(style: ThemeArchetype) -> bool {
    use ThemeArchetype as T;
    matches!(style, T::Fantasy | T::AlienOrganic | T::AlienMonolithic)
}

/// Somebody, as `seed` rolls them, in what people of `style` would wear. Only where
/// people are of all sorts are they more than people.
pub fn person(seed: u64, style: Option<ThemeArchetype>) -> Option<EngineAvatarRecord> {
    let mut recipe = AvatarRecipe::for_seed(seed);
    recipe.kind = AvatarKind::Person;
    if let Some(style) = style {
        recipe = recipe.restyled(style);
    }
    let mut body = rolled::body(&recipe)?;
    if !style.is_some_and(is_fabled) {
        body.extras.clear();
        body.sanitize();
    }
    Some(body)
}

/// The style a record calls `name`, as the World Editor's list has it.
pub fn style_named(name: &str) -> Option<ThemeArchetype> {
    ThemeArchetype::ALL
        .into_iter()
        .find(|style| style.label() == name)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A calf is a cow, and nobody is born with anything their kind is not.
    #[test]
    fn dwellers_are_of_the_kind_they_are_called() {
        let (cow, calf) = (animal("cow", 5, 0.0), animal("cow", 5, 0.9));
        assert!(cow.is_some() && calf.is_some() && cow != calf);
        assert!(animal("snark", 5, 0.0).is_none());
        for seed in 0..40 {
            assert!(animal("sheep", seed, 0.0).unwrap().extras.is_empty());
        }
        let style = style_named("Medieval");
        assert_eq!(style, Some(ThemeArchetype::Medieval));
        for seed in 0..60 {
            assert!(person(seed, style).unwrap().extras.is_empty(), "{seed}");
        }
        assert_ne!(
            person(3, style).unwrap().outfit,
            person(3, None).unwrap().outfit
        );
    }
}
