//! What kind of body a rigged avatar is (#1875): a person, a beast, a winged
//! body, an insect or a spider, or one this build cannot read - [`RiggedKind`],
//! asked two ways.
//!
//! * **Of the record** ([`RiggedKind::of_record`]), where the editor and every
//!   other reader of the record ask what is stored: its archetype.
//! * **Of the rig** ([`RiggedKind::of_rig`]), where the player asks what is
//!   drawn: a rig that crawls ([`symbios_avatar::Rig::crawl`]) is an insect's or
//!   a spider's, one carrying wings ([`symbios_avatar::Rig::wings`], which
//!   crosses the web's worker) is winged, one with a person's trunk a
//!   person, any other a beast. A browser holding an older cached
//!   gen-worker.js builds a winged record as the stand-in person it knew,
//!   and that body is a person to everything that moves or dresses it.
//!
//! Neither asks the anatomy or the leg count. A winged body's head and trunk
//! are both a beast's kind (`HeadKind::Beast`, `TrunkKind::Beast`), so every
//! "not a human trunk" test reads it as a beast; and the engine's leg count
//! (`ground_contacts().len() == 4`) reads a bat or a glider as a beast and a
//! bird as a person.

use symbios_avatar::{Archetype, Rig, WingedFamily};

use super::EngineAvatarRecord;

/// The kind of body a rigged avatar is (#1875). A winged body carries the sort
/// of wings it is born with, which decides its posture: a bird stands on two
/// legs, a bat and a glider go on four (the owner's decision on #1859).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RiggedKind {
    /// A person: the humanoid plan, a person's trunk.
    Person,
    /// A beast: on four legs, or a dinosaur on two, which lies as level over them.
    Beast,
    /// A winged body: a bird, a bat or a glider.
    Winged(WingedFamily),
    /// An insect, a spider or a scorpion, on six legs or eight. One with wings is
    /// one too, and not [`Self::Winged`]: they are no limbs of it, and it walks,
    /// gestures and is dressed as those without.
    Bug,
    /// A body plan this build cannot read. Only a record says so: whatever
    /// draws one draws the canon person, which its rig reads as.
    Unknown,
}

impl RiggedKind {
    /// What `body` is stored as: its archetype, and of an animal whether its
    /// family is one that flies, or has its bones outside.
    pub fn of_record(body: &EngineAvatarRecord) -> Self {
        match &body.archetype {
            Archetype::Humanoid(_) => Self::Person,
            Archetype::Animal(params) => {
                let family = params.kind().family;
                match family.wings() {
                    Some(wings) => Self::Winged(wings),
                    None if family.is_shelled() => Self::Bug,
                    None => Self::Beast,
                }
            }
            _ => Self::Unknown,
        }
    }

    /// What `rig` draws: a bug when it crawls; winged when it carries wings, led by the family its
    /// wings were grown for ([`symbios_avatar::Wings::kinship()`], read off
    /// its stance on a rig from a build older than the kinship); a person
    /// when its trunk is a person's; a beast otherwise. Never
    /// [`Self::Unknown`]: a rig is always drawn as something.
    pub fn of_rig(rig: &Rig) -> Self {
        if rig.crawl.is_some() {
            Self::Bug
        } else if let Some(wings) = &rig.wings {
            Self::Winged(wings.kinship(rig).leading)
        } else if rig.anatomy.human_trunk() {
            Self::Person
        } else {
            Self::Beast
        }
    }

    /// Whether this is a winged body, whichever family leads it.
    pub fn is_winged(self) -> bool {
        matches!(self, Self::Winged(_))
    }

    /// Whether the body lies level over its legs, however many it has: a beast, an
    /// insect or a spider, and a winged body a bat or a glider leads (the owner's
    /// decision on #1859). It lies on its capsule, and is best seen from the side.
    pub fn lies_level(self) -> bool {
        matches!(
            self,
            Self::Beast | Self::Bug | Self::Winged(WingedFamily::Bat | WingedFamily::Glider)
        )
    }

    /// Whether a body of this kind and one of `other` are the same kind of
    /// body, a winged body's leading family aside: a bird made a bat is still
    /// winged.
    pub fn same_body(self, other: Self) -> bool {
        std::mem::discriminant(&self) == std::mem::discriminant(&other)
    }
}

/// A rolled body of each kind: `seeds` rolls of each, as the engine's own
/// re-roll draws them (what flies may be a bird, a bat or a glider), and one of
/// each sort that flies, which so few rolls may not reach; dinosaurs, insects and
/// spiders among them.
#[cfg(any(test, feature = "test-kit"))]
pub fn rolled_bodies(seeds: std::ops::Range<i64>) -> Vec<EngineAvatarRecord> {
    let sorts = [WingedFamily::Bird, WingedFamily::Bat, WingedFamily::Glider];
    let one = |name| super::locomotion::default_animal(name).archetype;
    let plans = [
        Archetype::Humanoid(Default::default()),
        Archetype::Animal(Default::default()),
        super::locomotion::default_winged(WingedFamily::Bird).archetype,
        one("triceratops"),
        one("ladybird"),
    ];
    let mut bodies = Vec::new();
    for plan in plans {
        for seed in seeds.clone() {
            let mut body = EngineAvatarRecord::rolled("Kind", plan.clone(), seed);
            body.sanitize();
            bodies.push(body);
        }
    }
    bodies.extend(sorts.map(super::locomotion::default_winged));
    bodies
}

#[cfg(test)]
mod tests {
    use super::*;

    /// **What a record says is what its skeleton shows** (#1875): a beast goes on
    /// four legs, or on two and says so; a person has a person's trunk, and so it is
    /// with what flies. An insect's says nothing: only the built one's rig does,
    /// which `offload`'s tests hold.
    #[test]
    fn a_person_and_a_beast_are_told_by_their_rigs() {
        for body in rolled_bodies(0..4) {
            let rig = Rig::from_skeleton(&body.skeleton()).expect("rigs");
            match &body.archetype {
                Archetype::Humanoid(_) => {
                    assert_eq!(RiggedKind::of_rig(&rig), RiggedKind::Person);
                    assert_ne!(rig.ground_contacts().len(), 4);
                }
                Archetype::Animal(_) => {
                    let kind = RiggedKind::of_record(&body);
                    if kind == RiggedKind::Bug {
                        continue;
                    }
                    if kind.is_winged() {
                        assert_eq!(rig.ground_contacts().len() == 4, kind.lies_level());
                    } else {
                        assert_eq!(RiggedKind::of_rig(&rig), kind);
                    }
                }
                _ => {}
            }
        }
        let unknown = EngineAvatarRecord {
            archetype: Archetype::Unknown {
                type_name: String::from("network.symbios.avatar.archetype#kite"),
                fields: serde_json::Map::new(),
            },
            ..EngineAvatarRecord::default()
        };
        assert_eq!(RiggedKind::of_record(&unknown), RiggedKind::Unknown);
    }

    /// **What flies goes on the legs of its sort** (#1875): a bird stands on two
    /// and a bat or a glider goes on four, a griffin with its wings is a beast;
    /// and one kind is the same body as another only within its own plan.
    #[test]
    fn what_flies_goes_on_the_legs_of_its_sort() {
        use WingedFamily::{Bat, Bird, Glider};
        for sort in [Bird, Bat, Glider] {
            let body = crate::pds::avatar::locomotion::default_winged(sort);
            assert_eq!(RiggedKind::of_record(&body), RiggedKind::Winged(sort));
        }
        let griffin = crate::pds::avatar::locomotion::Beast::Griffin;
        let griffin = crate::pds::avatar::locomotion::default_beast(griffin);
        assert_eq!(RiggedKind::of_record(&griffin), RiggedKind::Beast);
        // Nor is one that flies by its arms or by wings that are no limbs.
        for (name, kind) in [
            ("pteranodon", RiggedKind::Beast),
            ("tyrannosaurus", RiggedKind::Beast),
            ("butterfly", RiggedKind::Bug),
            ("tarantula", RiggedKind::Bug),
        ] {
            let body = crate::pds::avatar::locomotion::default_animal(name);
            assert_eq!(RiggedKind::of_record(&body), kind, "{name}");
        }
        assert!(!RiggedKind::Winged(Bird).lies_level());
        assert!(RiggedKind::Winged(Bat).lies_level() && RiggedKind::Winged(Glider).lies_level());
        assert!(RiggedKind::Beast.lies_level() && !RiggedKind::Person.lies_level());
        assert!(RiggedKind::Bug.lies_level());
        assert!(RiggedKind::Winged(Bird).same_body(RiggedKind::Winged(Bat)));
        for (a, b) in [
            (RiggedKind::Person, RiggedKind::Winged(Bird)),
            (RiggedKind::Winged(Bat), RiggedKind::Beast),
            (RiggedKind::Person, RiggedKind::Beast),
            (RiggedKind::Bug, RiggedKind::Beast),
        ] {
            assert!(!a.same_body(b) && !b.same_body(a), "{a:?} and {b:?}");
        }
    }
}
