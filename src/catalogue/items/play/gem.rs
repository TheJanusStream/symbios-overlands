//! A hunt's gem: a faceted cyan octahedron floating a metre up. Part of the
//! play kit's ready pieces (see the folder's module docs).

use crate::catalogue::{CatalogueEntry, StructureRole};
use crate::pds::{CollectibleToken, Generator};

pub struct Gem;

impl CatalogueEntry for Gem {
    fn slug(&self) -> &'static str {
        "play_gem"
    }
    fn name(&self) -> &'static str {
        "Hunt Gem"
    }
    fn description(&self) -> &'static str {
        "A cut gem to hide for a hunt: visitors find it by touching it, and the hunt counts \
         how many they have found."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Tool
    }
    fn build(&self, _local_did: &str) -> Generator {
        super::token(CollectibleToken::Gem)
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::{built, token_of};
    use super::*;
    use crate::pds::play::DEFAULT_COLLECTIBLE_TINT;

    #[test]
    fn it_is_a_gem_of_the_hunt() {
        let tree = built(&Gem);
        let piece = token_of(&tree, "play_gem");
        assert_eq!(piece.token, CollectibleToken::Gem);
        assert_eq!(piece.hunt, super::super::HUNT);
        assert_eq!(piece.tint.0, DEFAULT_COLLECTIBLE_TINT, "its own colours");
        assert!(tree.children.is_empty());
    }
}
