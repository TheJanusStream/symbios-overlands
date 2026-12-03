//! A hunt's coin: a gold disc floating a metre up, turning and bobbing. Part
//! of the play kit's ready pieces (see the folder's module docs).

use crate::catalogue::{CatalogueEntry, StructureRole};
use crate::pds::{CollectibleToken, Generator};

pub struct Coin;

impl CatalogueEntry for Coin {
    fn slug(&self) -> &'static str {
        "play_coin"
    }
    fn name(&self) -> &'static str {
        "Hunt Coin"
    }
    fn description(&self) -> &'static str {
        "A spinning gold coin to hide for a hunt: visitors find it by touching it, and the \
         hunt counts how many they have found."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Tool
    }
    fn build(&self, _local_did: &str) -> Generator {
        super::token(CollectibleToken::Coin)
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::{built, token_of};
    use super::*;
    use crate::pds::play::DEFAULT_COLLECTIBLE_TINT;

    #[test]
    fn it_is_a_coin_of_the_hunt() {
        let tree = built(&Coin);
        let piece = token_of(&tree, "play_coin");
        assert_eq!(piece.token, CollectibleToken::Coin);
        assert_eq!(piece.hunt, super::super::HUNT);
        assert_eq!(piece.tint.0, DEFAULT_COLLECTIBLE_TINT, "its own colours");
        assert!(tree.children.is_empty());
    }
}
