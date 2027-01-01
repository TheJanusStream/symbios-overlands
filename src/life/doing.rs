//! What a body does with itself while its owner grazes, sleeps or talks (#2160): the
//! engine's gestures, asked for now and then, and a head that stays down in the
//! grass.

use std::sync::Arc;

use symbios_avatar::Rig;
use symbios_avatar::anim::{Graze, Pose};

use super::round::{Act, share};
use crate::pds::avatar::RiggedKind;

/// What somebody is doing, and since when.
#[derive(Clone, Debug)]
pub(super) struct Doing {
    act: Option<Act>,
    /// How long until they do some small thing again (s), and how many they did.
    next: f32,
    count: u64,
    seed: u64,
    /// Whether they are down, sitting or lying, and have to be asked to get up.
    down: Option<&'static str>,
    /// How far the head is in the grass, and how far the eyes are shut.
    pub(super) grass: f32,
    pub(super) lids: f32,
    clock: f32,
    /// How this body gets its muzzle down there, if it is one that can.
    graze: Option<Arc<Graze>>,
}

/// What each kind of body does, by what it is asked for.
struct Ways {
    /// Goes down and stays there: sitting, lying, asleep.
    down: [&'static str; 3],
    /// Small things it does standing, in the grass, at its coat, and with somebody.
    stands: &'static [&'static str],
    grazes: &'static [&'static str],
    grooms: &'static [&'static str],
    talks: &'static [&'static str],
    /// How long between two of them, at the least (s).
    rest: f32,
}

const UP: &str = symbios_avatar::anim::emote::GET_UP;

/// What one does who is stroked.
pub(super) fn pleased(kind: RiggedKind, who: &str) -> Option<&'static str> {
    match kind {
        RiggedKind::Beast if matches!(who, "retriever" | "corgi" | "wolf" | "fox") => Some("Wag"),
        RiggedKind::Beast | RiggedKind::Winged(_) => Some("Head Tilt"),
        _ => None,
    }
}

fn ways_of(kind: RiggedKind, who: &str) -> Ways {
    match kind {
        RiggedKind::Person => Ways {
            down: ["", "", ""],
            stands: &[],
            grazes: &[],
            grooms: &[],
            talks: &["Head Nod", "Head Nod", "Greeting"],
            rest: 4.0,
        },
        RiggedKind::Winged(symbios_avatar::WingedFamily::Bird) => Ways {
            down: ["Perch", "Roost", "Roost"],
            stands: &["Head Tilt", "Head Tilt", "Shake"],
            grazes: &["Peck"],
            grooms: &["Preen", "Preen", "Wing Stretch", "Shake"],
            talks: &["Head Tilt", "Call"],
            rest: 2.2,
        },
        RiggedKind::Winged(_) => Ways {
            down: ["Rest", "Rest", "Rest"],
            stands: &["Head Tilt"],
            grazes: &["Head Tilt"],
            grooms: &["Groom", "Stretch"],
            talks: &["Head Tilt"],
            rest: 5.0,
        },
        RiggedKind::Bug => Ways {
            down: ["Lie Down", "Lie Down", "Lie Down"],
            stands: &[],
            grazes: &["Groom"],
            grooms: &["Groom"],
            talks: &["Greeting"],
            rest: 6.0,
        },
        _ => Ways {
            down: ["Sit", "Lie Down", "Lie Down"],
            stands: &["Ear Flick", "Head Tilt", "Ear Flick", "Yawn"],
            grazes: &["Ear Flick"],
            grooms: &["Shake", "Ear Flick"],
            talks: if matches!(who, "retriever" | "corgi" | "wolf" | "fox") {
                &["Wag", "Wag", "Pant", "Head Tilt"]
            } else {
                &["Head Tilt", "Ear Flick"]
            },
            rest: 5.0,
        },
    }
}

impl Doing {
    pub(super) fn new(seed: u64, graze: Option<Arc<Graze>>) -> Self {
        Self {
            act: None,
            next: 1.0,
            count: 0,
            seed,
            down: None,
            grass: 0.0,
            lids: 0.0,
            clock: 10.0 * share(seed, [0, 0, 0]),
            graze,
        }
    }

    /// The next `dt` seconds of `act`, or of being on the way somewhere; what the body
    /// is to be asked for in this frame. `kind` and `who` are what it is.
    pub(super) fn go_on(
        &mut self,
        dt: f32,
        act: Option<Act>,
        (kind, who): (RiggedKind, &str),
    ) -> Option<&'static str> {
        let ways = ways_of(kind, who);
        self.clock += dt;
        let ease = 1.0 - (-2.2 * dt).exp();
        // Between two bites it goes a step with the head still low.
        let grazes = self.graze.is_some() && act == Some(Act::Graze);
        self.grass += (f32::from(u8::from(grazes)) - self.grass) * ease;
        let asleep = act == Some(Act::Sleep);
        self.lids += (f32::from(u8::from(asleep)) - self.lids) * ease;
        if act != self.act {
            self.act = act;
            self.next = 0.4 + 2.0 * share(self.seed, [1, self.count, 1]);
            let wanted = match act {
                Some(Act::Sit) => Some(ways.down[0]),
                Some(Act::Lie) => Some(ways.down[1]),
                Some(Act::Sleep) => Some(ways.down[2]),
                _ => None,
            }
            .filter(|name| !name.is_empty());
            if wanted != self.down {
                // Whoever goes gets up by going.
                let up = self.down.is_some() && act.is_some();
                self.down = wanted;
                return wanted.or(up.then_some(UP));
            }
            return None;
        }
        self.next -= dt;
        if self.next > 0.0 {
            return None;
        }
        self.count += 1;
        let of = match act {
            Some(Act::Stand) => ways.stands,
            Some(Act::Graze) => ways.grazes,
            Some(Act::Groom) => ways.grooms,
            Some(Act::Talk) => ways.talks,
            _ => &[],
        };
        let draw = |of: u64| share(self.seed, [2, self.count, of]);
        // One who grazes is not always at it with the ears.
        let often = if grazes { 2.5 } else { 1.0 };
        self.next = ways.rest * often * (0.7 + 1.6 * draw(1));
        of.get((draw(2) * of.len() as f32) as usize).copied()
    }

    /// It has found something: a bird pecks as soon as it has its head up again.
    pub(super) fn relishes(&mut self) {
        self.next = self.next.min(0.3);
    }

    /// Lays the head in the grass, over whatever `pose` the body is in.
    pub(super) fn lay(&self, rig: &Rig, pose: &mut Pose) {
        let Some(graze) = self.graze.as_ref().filter(|_| self.grass > 0.01) else {
            return;
        };
        // It tears at the grass, looks for the next tuft and tears again.
        let tears = (self.clock * 0.7).sin().max(0.0);
        let bite = 0.045 * tears * (0.5 - 0.5 * (self.clock * 5.5).cos());
        let side = 0.2 * (self.clock * 0.23).sin() + 0.09 * (self.clock * 0.61).sin();
        // Eased at both ends: a head is not dropped, nor thrown up.
        let down = self.grass * self.grass * (3.0 - 2.0 * self.grass);
        graze.lay(rig, pose, down * (1.0 - bite), side);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Whatever is asked for is in the body's own roster.
    #[test]
    fn nobody_is_asked_for_what_they_cannot() {
        use symbios_avatar::WingedFamily;
        use symbios_avatar::anim::{emote, gesture};
        let rosters: [(RiggedKind, &[&str]); 4] = [
            (RiggedKind::Person, gesture::ROSTER),
            (RiggedKind::Beast, emote::ROSTER),
            (
                RiggedKind::Winged(WingedFamily::Bird),
                symbios_avatar::anim::winged::plumed::ROSTER,
            ),
            (RiggedKind::Bug, symbios_avatar::anim::crawl::ROSTER),
        ];
        for (kind, roster) in rosters {
            let ways = ways_of(kind, "retriever");
            let all = [
                ways.stands,
                ways.grazes,
                ways.grooms,
                ways.talks,
                &ways.down,
            ];
            for name in all.into_iter().flatten().filter(|name| !name.is_empty()) {
                assert!(roster.contains(name), "{kind:?}: {name}");
            }
        }
    }

    /// One who lies down is asked to once, and to get up once.
    #[test]
    fn one_lies_down_once_and_gets_up_once() {
        let cow = symbios_avatar::animal::species::named("cow").expect("a cow");
        let params = symbios_avatar::AnimalParams::of(cow);
        let bones = symbios_avatar::BodyPlan::skeleton(&params, &Default::default());
        let rig = Rig::from_skeleton(&bones).expect("a cow's");
        let mut doing = Doing::new(4, Graze::of(&rig).map(Arc::new));
        let mut asked = Vec::new();
        for act in [Act::Lie, Act::Graze] {
            for _ in 0..600 {
                asked.extend(doing.go_on(0.02, Some(act), (RiggedKind::Beast, "cow")));
            }
        }
        assert_eq!(asked[..2], ["Lie Down", UP]);
        assert!(
            asked[2..].iter().all(|name| *name == "Ear Flick"),
            "{asked:?}"
        );
        assert!(doing.grass > 0.95 && doing.lids < 0.05);
    }
}
