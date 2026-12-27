//! A game's rules held to their bounds (#2019): a sanitised
//! [`RulesParams`] is its own read-back, and a second pass changes nothing.
//!
//! - At most [`limits::MAX_RULES_PER_GAME`] rules, each with at most
//!   [`limits::MAX_RULE_ACTIONS`] actions in `then` and as many in `wrong`,
//!   and at most [`limits::MAX_RULE_AREAS`] areas in a trigger: the first
//!   ones are kept.
//! - A piece name (`piece`, each of `areas`, `area`, `game`) is cleaned and
//!   capped as a generator's key is ([`names::clean_name`] at
//!   [`limits::MAX_GENERATOR_NAME_CHARS`]), so it still names the key the
//!   sanitiser keeps; nothing left is the empty name, which names no piece.
//!   A key the sanitiser renames carries the rules' references with it
//!   (`RoomRecord::sanitize`).
//! - A hunt, course or timer name is cleaned and cut as a course's name is
//!   ([`limits::MAX_PLAY_NAME_CHARS`]).
//! - A message is cleaned as a name is and cut to
//!   [`limits::MAX_RULE_TEXT_CHARS`] characters.
//! - A timer's seconds are held to [`limits::MIN_RULE_TIMER_S`] -
//!   [`limits::MAX_RULE_TIMER_S`], a gate's order to 1 -
//!   [`limits::MAX_GATE_ORDER`].
//!
//! Nothing known is dropped for meaning nothing where it stands (`wrong` on
//! a trigger that is not an order): a later build may give it a meaning,
//! and dropping it on save would lose it silently. Unknown triggers,
//! actions and values are kept, and so are the names of unknown fields:
//! each refuses this build's save (#1111). A list past its cap is cut only
//! where the part cut away holds nothing unknown ([`cut`]).

use super::Sanitize;
use super::{limits, names};
use crate::pds::rules::{Rule, RuleAction, RuleTrigger, RulesParams};

/// Cut `list` to `cap`, unless the part the cut would take away holds
/// something this build does not know: then the list stays whole. A newer
/// build's 17th rule, or a typo in a 9th action, keeps the game inert and
/// its save refused (#1111); cutting the unknown away would turn that
/// refusal into a quiet save of what is left. The record's size limit still
/// bounds a list kept whole.
fn cut<T>(list: &mut Vec<T>, cap: usize, unknown: impl Fn(&T) -> bool) {
    if list.len() > cap && !list[cap..].iter().any(unknown) {
        list.truncate(cap);
    }
}

impl Sanitize for RulesParams {
    fn sanitize(&mut self) {
        cut(
            &mut self.rules,
            limits::MAX_RULES_PER_GAME,
            Rule::holds_unknown,
        );
        for rule in &mut self.rules {
            cut(
                &mut rule.then,
                limits::MAX_RULE_ACTIONS,
                RuleAction::holds_unknown,
            );
            cut(
                &mut rule.wrong,
                limits::MAX_RULE_ACTIONS,
                RuleAction::holds_unknown,
            );
            match &mut rule.when {
                RuleTrigger::Entered(parts) => parts.areas.truncate(limits::MAX_RULE_AREAS),
                RuleTrigger::Left(parts) => parts.areas.truncate(limits::MAX_RULE_AREAS),
                RuleTrigger::GatePassed(parts) => {
                    if let Some(gate) = &mut parts.gate {
                        *gate = (*gate).clamp(1, limits::MAX_GATE_ORDER);
                    }
                }
                _ => {}
            }
            for action in rule.then.iter_mut().chain(rule.wrong.iter_mut()) {
                match action {
                    RuleAction::Message(parts) => {
                        parts.text = names::clean_name(&parts.text, limits::MAX_RULE_TEXT_CHARS)
                            .unwrap_or_default();
                    }
                    RuleAction::StartTimer(parts) => {
                        parts.seconds = parts
                            .seconds
                            .clamp(limits::MIN_RULE_TIMER_S, limits::MAX_RULE_TIMER_S);
                    }
                    _ => {}
                }
            }
        }
        self.root_names_mut(&mut |name| {
            *name = names::clean_name(name, limits::MAX_GENERATOR_NAME_CHARS).unwrap_or_default();
        });
        self.play_names_mut(&mut super::play::play_name);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pds::rules::{
        EnterMode, EnteredParts, GateParts, MessageParts, PieceParts, Rule, StartTimerParts,
        TimerParts,
    };

    /// A hostile game is held to its bounds, and a second pass changes
    /// nothing.
    #[test]
    fn a_game_is_held_to_its_bounds_and_is_a_fixed_point() {
        let hide = |piece: &str| {
            RuleAction::Hide(PieceParts {
                piece: piece.into(),
                ..Default::default()
            })
        };
        let mut rule = Rule::new(
            RuleTrigger::Entered(EnteredParts {
                areas: (0..12).map(|i| format!("plate_{i}\u{200B}")).collect(),
                mode: EnterMode::Order,
                ..Default::default()
            }),
            (0..10).map(|i| hide(&format!(" door {i} "))).collect(),
        );
        rule.wrong = (0..9)
            .map(|_| {
                RuleAction::Message(MessageParts {
                    text: format!("  \u{202E}{}\n", "x".repeat(200)),
                    ..Default::default()
                })
            })
            .collect();
        let mut game = RulesParams {
            rules: vec![rule; 20],
            ..Default::default()
        };
        game.rules[1].when = RuleTrigger::GatePassed(GateParts {
            course: "c".repeat(40),
            gate: Some(0),
            ..Default::default()
        });
        game.rules[2].then = vec![RuleAction::StartTimer(StartTimerParts {
            timer: " Escape ".into(),
            seconds: 99_999,
            ..Default::default()
        })];
        game.rules[3].when = RuleTrigger::TimerRanOut(TimerParts {
            timer: "\u{2066}".into(),
            ..Default::default()
        });
        game.sanitize();

        assert_eq!(game.rules.len(), limits::MAX_RULES_PER_GAME);
        let first = &game.rules[0];
        assert_eq!(first.when.areas().len(), limits::MAX_RULE_AREAS);
        assert_eq!(first.when.areas()[0], "plate_0");
        assert_eq!(first.then.len(), limits::MAX_RULE_ACTIONS);
        assert_eq!(first.then[3].piece(), Some("door 3"));
        assert_eq!(first.wrong.len(), limits::MAX_RULE_ACTIONS);
        let RuleAction::Message(message) = &first.wrong[0] else {
            panic!("a message stays a message");
        };
        assert_eq!(message.text, "x".repeat(limits::MAX_RULE_TEXT_CHARS));
        let RuleTrigger::GatePassed(gate) = &game.rules[1].when else {
            panic!("a gate stays a gate");
        };
        assert_eq!(gate.gate, Some(1));
        assert_eq!(gate.course.chars().count(), limits::MAX_PLAY_NAME_CHARS);
        let RuleAction::StartTimer(timer) = &game.rules[2].then[0] else {
            panic!("a timer stays a timer");
        };
        assert_eq!(
            (timer.timer.as_str(), timer.seconds),
            ("Escape", limits::MAX_RULE_TIMER_S)
        );
        assert_eq!(game.rules[3].when.timer(), Some(""));
        assert!(!game.is_inert());

        let once = game.clone();
        game.sanitize();
        assert_eq!(game, once);
    }

    /// A gate past the last order is held to it; a timer of no time runs a
    /// second.
    #[test]
    fn counts_are_clamped_from_both_ends() {
        let mut game = RulesParams {
            rules: vec![Rule::new(
                RuleTrigger::GatePassed(GateParts {
                    gate: Some(u32::MAX),
                    ..Default::default()
                }),
                vec![RuleAction::StartTimer(StartTimerParts {
                    seconds: 0,
                    ..Default::default()
                })],
            )],
            ..Default::default()
        };
        game.sanitize();
        let RuleTrigger::GatePassed(gate) = &game.rules[0].when else {
            panic!("a gate stays a gate");
        };
        assert_eq!(gate.gate, Some(limits::MAX_GATE_ORDER));
        let RuleAction::StartTimer(timer) = &game.rules[0].then[0] else {
            panic!("a timer stays a timer");
        };
        assert_eq!(timer.seconds, limits::MIN_RULE_TIMER_S);
    }

    /// An unknown past a cap is never cut away (critic M1 of #2019): a
    /// newer build's 17th rule, or a 9th action this build cannot read,
    /// keeps its list whole, so the game stays inert and still refuses to be
    /// written; a second pass changes nothing. Past the caps, known parts
    /// are still cut.
    #[test]
    fn an_unknown_past_a_cap_keeps_its_list_whole() {
        let hide = || {
            RuleAction::Hide(PieceParts {
                piece: "door".into(),
                ..Default::default()
            })
        };
        let known = Rule::new(RuleTrigger::VisitBegan(Default::default()), vec![hide()]);
        let mut rules = vec![known.clone(); 18];
        rules[16].when = RuleTrigger::Unknown;
        let mut long = known.clone();
        long.then = (0..10).map(|_| hide()).collect();
        long.then[8] = RuleAction::Unknown;
        long.wrong = (0..10).map(|_| hide()).collect();
        rules[0] = long;
        let mut game = RulesParams {
            rules,
            ..Default::default()
        };
        game.sanitize();
        assert_eq!(game.rules.len(), 18, "the unknown 17th rule keeps them all");
        assert_eq!(
            game.rules[0].then.len(),
            10,
            "the unknown 9th action keeps them all"
        );
        assert_eq!(
            game.rules[0].wrong.len(),
            limits::MAX_RULE_ACTIONS,
            "a list past its cap holding nothing unknown is still cut"
        );
        assert!(game.is_inert());
        assert!(
            serde_json::to_string(&game).is_err(),
            "the game still refuses to be written"
        );
        let once = game.clone();
        game.sanitize();
        assert_eq!(game, once);

        // The same game with nothing unknown is cut to its caps.
        game.rules[16].when = RuleTrigger::VisitBegan(Default::default());
        game.rules[0].then[8] = hide();
        game.sanitize();
        assert_eq!(game.rules.len(), limits::MAX_RULES_PER_GAME);
        assert_eq!(game.rules[0].then.len(), limits::MAX_RULE_ACTIONS);
        assert!(!game.is_inert());
    }

    /// Unknown triggers and actions are kept (so the record refuses to
    /// save, #1111), and the game is inert.
    #[test]
    fn unknowns_are_kept_and_the_game_is_inert() {
        let game = RulesParams {
            rules: vec![Rule::new(RuleTrigger::Unknown, vec![RuleAction::Unknown])],
            ..Default::default()
        };
        let mut held = game.clone();
        held.sanitize();
        assert_eq!(held, game);
        assert!(held.is_inert());
        assert_eq!(
            held.unknowns(),
            [
                "an `on` value (rule 1's trigger)",
                "a `do` value (rule 1's then, action 1)"
            ]
        );
    }
}
