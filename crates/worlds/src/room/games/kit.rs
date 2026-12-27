//! What every game is put together with: pieces under its mark, areas, and
//! rules in a line each.

use super::*;
use crate::pds::generator::GeneratorKind;
use crate::pds::play::{
    CollectibleParams, CollectibleToken, ZoneLook, ZoneParams, ZoneRole, ZoneShape,
};
use crate::pds::rules::{
    CourseParts, EnterMode, EnteredParts, GameParts, HuntParts, MessageParts, NoParts, PieceParts,
    Rule, RuleAction, RuleRepeat, RuleSound, RuleTrigger, RulesParams, SoundParts, StartTimerParts,
    TimerParts,
};
use crate::pds::{Fp3, limits};
use crate::room::finds::stand::{Put, Thing};
use crate::room::paths::off_segment;
use crate::room::settlement::facing;

/// A game laid out: what it adds to its world.
pub struct Laid {
    pub game: Game,
    /// What it is called, and its rules' name in the record.
    pub title: String,
    pub generators: Vec<(String, Generator)>,
    pub placements: Vec<Placement>,
    /// Short ways to be painted, each with a piece of the game's on its
    /// middle point: by that it is known as the game's.
    pub worn: Vec<[[f32; 2]; 3]>,
}

/// A game while it is laid out.
pub(super) struct Table {
    game: Game,
    pub roll: Roll,
    pub coats: Coats,
    pub title: String,
    generators: Vec<(String, Generator)>,
    placements: Vec<Placement>,
    worn: Vec<[[f32; 2]; 3]>,
    rules: Vec<Rule>,
}

/// The name of the piece `word`.
fn named(word: &str) -> String {
    format!("{GAME}{word}")
}

impl Table {
    pub fn new(game: Game, roll: Roll, coats: Coats) -> Self {
        Self {
            game,
            roll,
            coats,
            title: String::new(),
            generators: Vec::new(),
            placements: Vec::new(),
            worn: Vec::new(),
            rules: Vec::new(),
        }
    }

    /// Calls the game one of `titles`.
    pub fn call(&mut self, titles: &[&str]) {
        self.title = self.roll.pick(titles).to_string();
    }

    pub fn laid(mut self) -> Laid {
        let rules = GeneratorKind::Rules(RulesParams {
            rules: std::mem::take(&mut self.rules),
            ..Default::default()
        });
        self.generators
            .push((self.title.clone(), Generator::from_kind(rules)));
        Laid {
            game: self.game,
            title: self.title,
            generators: self.generators,
            placements: self.placements,
            worn: self.worn,
        }
    }

    /// Makes the piece `word`, to be stood later.
    pub fn make(&mut self, word: &str, room: f32, built: Generator) -> Thing {
        let name = named(word);
        self.generators.push((name.clone(), built));
        Thing { name, room }
    }

    /// Stands `thing` on the land at `at`, its front along `ahead`; on
    /// `floor` where it is told one.
    pub fn stand(&mut self, thing: &Thing, at: [f32; 2], ahead: [f32; 2], floor: Option<f32>) {
        let put = Put {
            at,
            yaw: facing(ahead),
            scale: 1.0,
            y: floor,
        };
        self.placements.push(put.placed(thing));
    }

    /// How far the nearest piece stands from `p` (m).
    pub fn off(&self, p: [f32; 2]) -> f32 {
        let at = |one: &Placement| match one {
            Placement::Absolute { transform, .. } => {
                let [x, _, z] = transform.translation.0;
                apart([x, z], p)
            }
            _ => f32::MAX,
        };
        self.placements.iter().map(at).fold(f32::MAX, f32::min)
    }

    /// A round area `wide` metres across that sets rules off, `children` in
    /// it to be seen while it is there.
    pub fn area(&mut self, word: &str, wide: f32, children: Vec<Generator>) -> Thing {
        let mut zone = Generator::from_kind(GeneratorKind::Zone(ZoneParams {
            shape: ZoneShape::Cylinder,
            size: Fp3([wide, 4.0, wide]),
            role: ZoneRole::Area,
            look: ZoneLook::None,
            ..Default::default()
        }));
        zone.children = children;
        self.make(word, wide * 0.3, zone)
    }

    /// A gate of the course the game is called after.
    pub fn gate(&mut self, word: &str, role: ZoneRole, order: u32) -> Thing {
        // The gates between keep the frame that shines when it is next.
        let cloth = match role {
            ZoneRole::Start => Some(made::Cloth::Start),
            ZoneRole::Finish => Some(made::Cloth::Finish),
            _ => None,
        };
        let mut zone = Generator::from_kind(GeneratorKind::Zone(ZoneParams {
            size: Fp3([6.0, 4.0, 2.0]),
            role,
            order,
            course: self.title.clone(),
            look: if cloth.is_some() {
                ZoneLook::None
            } else {
                ZoneLook::Frame
            },
            ..Default::default()
        }));
        if let Some(cloth) = cloth {
            zone.children = made::arch(6.4, cloth, &self.coats);
        }
        self.make(word, 3.2, zone)
    }

    /// The ground worn bare under a gate at `at`, which a run passes along
    /// `run`: in high grass it would stand there lost.
    /// Not under what stands there already.
    pub fn wear(&mut self, field: &Field, at: [f32; 2], run: [f32; 2]) {
        for long in [4.5, 3.0, 1.8] {
            let line = [-long, 0.0, long].map(|off| [at[0] + run[0] * off, at[1] + run[1] * off]);
            let clear = |&(there, r): &([f32; 2], f32)| off_segment(there, line[0], line[2]) > r;
            if field.stood.iter().all(clear) {
                self.worn.push(line);
                return;
            }
        }
    }

    /// A token of the hunt the game is called after.
    pub fn token(&mut self, token: CollectibleToken, tint: [f32; 3]) -> Thing {
        let kind = GeneratorKind::Collectible(CollectibleParams {
            hunt: self.title.clone(),
            token,
            tint: Fp3(tint),
            ..Default::default()
        });
        self.make("token", 1.0, Generator::from_kind(kind))
    }

    /// The board by the arrival, and the same words on arriving: what the
    /// game is called, and `told` in one sentence, with what else a reader
    /// may want to know under it.
    /// It keeps off the way to `first`, where the game begins.
    pub fn announce(
        &mut self,
        field: &Field,
        first: [f32; 2],
        told: &str,
        more: &str,
    ) -> Option<()> {
        // Before the visitor, a little to a side: beside what they look at.
        let [ax, az] = field.toward;
        let mut best: Option<(f32, [f32; 2])> = None;
        for out in [7.0, 8.5, 10.0, 12.0, 14.0] {
            for side in [3.2_f32, -3.2, 4.4, -4.4, 5.6, -5.6, 7.0, -7.0] {
                let at = [
                    field.arrival[0] + ax * out - az * side,
                    field.arrival[1] + az * out + ax * side,
                ];
                // A gate's pillar before it is a board nobody reads.
                let hidden = field.stood.iter().any(|&(there, r)| {
                    let [dx, dz] = [there[0] - field.arrival[0], there[1] - field.arrival[1]];
                    let to = [at[0] - field.arrival[0], at[1] - field.arrival[1]];
                    let long = (to[0] * to[0] + to[1] * to[1]).max(0.01);
                    let t = ((dx * to[0] + dz * to[1]) / long).clamp(0.0, 1.0);
                    let beside = [dx - to[0] * t, dz - to[1] * t];
                    let off = (beside[0] * beside[0] + beside[1] * beside[1]).sqrt();
                    t > 0.1 && off < r * 0.8 + 0.6
                });
                let score = out + side.abs() * 1.2 + if hidden { 20.0 } else { 0.0 };
                let off = [0.0, 0.25, 0.5, 0.75, 1.0].map(|t| {
                    let on = [0, 1].map(|k| field.arrival[k] + (first[k] - field.arrival[k]) * t);
                    apart(on, at)
                });
                let clear = off.into_iter().fold(f32::MAX, f32::min) > 2.8;
                if clear && field.free(at, 1.0) && best.is_none_or(|(kept, _)| score < kept) {
                    best = Some((score, at));
                }
            }
        }
        // Where there is no room ahead, anywhere near.
        let at = best.map(|(_, at)| at).or_else(|| {
            field
                .room_by(field.home, 1.0, 7.0, 24.0)
                .filter(|&at| apart(at, field.arrival) > 3.0)
                .or_else(|| field.street_by(field.arrival, 1.0, 4.0, 24.0))
        })?;
        let words = format!("{}\n{told}\n{more}", self.title.to_uppercase());
        let mut board = made::board(words.trim_end(), [2.5, 1.35], &self.coats);
        board.children.push(made::reading_lamp(2.75, &self.coats));
        let board = self.make("board", 1.3, board);
        let back = unit([field.arrival[0] - at[0], field.arrival[1] - at[1]]);
        self.stand(&board, at, back, None);
        self.when(began(), vec![say(&format!("{}: {told}", self.title))]);
        Some(())
    }

    /// Adds a rule that runs each time.
    pub fn when(&mut self, trigger: RuleTrigger, then: Vec<RuleAction>) {
        self.or_wrong(trigger, then, Vec::new());
    }

    /// [`Self::when`], with what happens at a wrong step of an order.
    pub fn or_wrong(
        &mut self,
        trigger: RuleTrigger,
        then: Vec<RuleAction>,
        wrong: Vec<RuleAction>,
    ) {
        // What is more than a rule may do is another rule's.
        let most = limits::MAX_RULE_ACTIONS;
        let mut wrong = Some(wrong);
        for part in then.chunks(most) {
            self.rules.push(Rule {
                wrong: wrong.take().unwrap_or_default(),
                repeat: RuleRepeat::Every,
                ..Rule::new(trigger.clone(), part.to_vec())
            });
        }
        debug_assert!(self.rules.len() <= limits::MAX_RULES_PER_GAME);
    }
}

pub(super) fn began() -> RuleTrigger {
    RuleTrigger::VisitBegan(NoParts::default())
}

pub(super) fn entered(area: &Thing) -> RuleTrigger {
    RuleTrigger::Entered(EnteredParts {
        areas: vec![area.name.clone()],
        ..Default::default()
    })
}

pub(super) fn in_order(areas: &[&Thing]) -> RuleTrigger {
    RuleTrigger::Entered(EnteredParts {
        areas: areas.iter().map(|area| area.name.clone()).collect(),
        mode: EnterMode::Order,
        ..Default::default()
    })
}

pub(super) fn completed(hunt: &str) -> RuleTrigger {
    RuleTrigger::HuntCompleted(HuntParts {
        hunt: hunt.into(),
        ..Default::default()
    })
}

fn course(name: &str) -> CourseParts {
    CourseParts {
        course: name.into(),
        ..Default::default()
    }
}

pub(super) fn started(name: &str) -> RuleTrigger {
    RuleTrigger::RunStarted(course(name))
}

pub(super) fn finished(name: &str) -> RuleTrigger {
    RuleTrigger::RunFinished(course(name))
}

fn timer(name: &str) -> TimerParts {
    TimerParts {
        timer: name.into(),
        ..Default::default()
    }
}

pub(super) fn ran_out(name: &str) -> RuleTrigger {
    RuleTrigger::TimerRanOut(timer(name))
}

fn piece(thing: &Thing) -> PieceParts {
    PieceParts {
        piece: thing.name.clone(),
        ..Default::default()
    }
}

pub(super) fn show(thing: &Thing) -> RuleAction {
    RuleAction::Show(piece(thing))
}

pub(super) fn hide(thing: &Thing) -> RuleAction {
    RuleAction::Hide(piece(thing))
}

pub(super) fn say(text: &str) -> RuleAction {
    RuleAction::Message(MessageParts {
        text: text.into(),
        ..Default::default()
    })
}

pub(super) fn sound(sound: RuleSound) -> RuleAction {
    RuleAction::Sound(SoundParts {
        sound,
        ..Default::default()
    })
}

pub(super) fn start_timer(name: &str, seconds: u32) -> RuleAction {
    RuleAction::StartTimer(StartTimerParts {
        timer: name.into(),
        seconds,
        ..Default::default()
    })
}

pub(super) fn stop_timer(name: &str) -> RuleAction {
    RuleAction::StopTimer(timer(name))
}

pub(super) fn stop_run() -> RuleAction {
    RuleAction::StopRun(NoParts::default())
}

pub(super) fn start_over(game: &str) -> RuleAction {
    RuleAction::StartOver(GameParts {
        game: game.into(),
        ..Default::default()
    })
}
