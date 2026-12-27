//! The game a seeded world came with (#2120), found again in its record and
//! taken out whole.

use super::RoomRecord;
use crate::pds::generator::{GeneratorKind, Placement};
use crate::pds::rules::{RuleAction, RuleTrigger, RulesParams};
use crate::seeded::names::GAME;
use crate::seeded::{Blueprint, Game};

/// Whether every piece `rules` name is a seeded game's, and there is one: an
/// owner who has built on it with pieces of their own has made it theirs.
fn is_seeded(rules: &RulesParams) -> bool {
    let mut pieces = rules.rules.iter().flat_map(|rule| {
        let areas: &[String] = match &rule.when {
            RuleTrigger::Entered(parts) => &parts.areas,
            RuleTrigger::Left(parts) => &parts.areas,
            _ => &[],
        };
        let shown = rule.then.iter().chain(&rule.wrong);
        let shown = shown.filter_map(|action| match action {
            RuleAction::Show(parts) | RuleAction::Hide(parts) => Some(&parts.piece),
            RuleAction::MoveTo(parts) => Some(&parts.area),
            _ => None,
        });
        areas.iter().chain(shown)
    });
    let first = pieces.next();
    first.is_some_and(|name| name.starts_with(GAME)) && pieces.all(|name| name.starts_with(GAME))
}

impl RoomRecord {
    /// What the game is called that this world was made with, while it is
    /// there.
    pub fn seeded_game(&self) -> Option<&str> {
        let ours = self.generators.iter().filter(
            |(_, built)| matches!(&built.kind, GeneratorKind::Rules(rules) if is_seeded(rules)),
        );
        // A copy somebody made of it has the later name.
        ours.map(|(name, _)| name.as_str()).min()
    }

    /// Takes the game out that this world was made with: its rules, all its
    /// pieces and what they were marked by. What else stands there stays, and
    /// the world made again from its line has no game either. Whether there
    /// was one.
    pub fn take_away_game(&mut self) -> bool {
        let title = self.seeded_game().map(str::to_string);
        let ours = |name: &str| name.starts_with(GAME) || title.as_deref() == Some(name);
        if !self.generators.keys().any(|name| ours(name)) {
            return false;
        }
        self.generators.retain(|name, _| !ours(name));
        self.traits.retain(|name, _| !ours(name));
        // The ground worn under its gates: a short line about one of them.
        let stood: Vec<[f32; 2]> = self
            .placements
            .iter()
            .filter(|one| one.generator_ref().is_some_and(ours))
            .filter_map(|one| match one {
                Placement::Absolute { transform, .. } => {
                    let [x, _, z] = transform.translation.0;
                    Some([x, z])
                }
                _ => None,
            })
            .collect();
        for built in self.generators.values_mut() {
            let GeneratorKind::Terrain(terrain) = &mut built.kind else {
                continue;
            };
            terrain.paths.lines.retain(|line| {
                let [_, middle, _] = line.as_slice() else {
                    return true;
                };
                let [x, z] = middle.0;
                let on = |p: &[f32; 2]| (p[0] - x).abs() < 0.02 && (p[1] - z).abs() < 0.02;
                !stood.iter().any(on)
            });
        }
        let grown = &mut self.grown;
        self.placements.retain(|placement| {
            let goes = placement.generator_ref().is_some_and(ours);
            if goes && let Some(grown) = grown {
                grown.unmark(placement);
            }
            !goes
        });
        if let Some(grown) = grown
            && let Some(Blueprint::Own(mut recipe)) = grown.blueprint()
        {
            recipe.game = Game::None;
            grown.recipe = Blueprint::Own(recipe).line();
        }
        true
    }
}
