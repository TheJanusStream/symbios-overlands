//! Doors (#2174): a part that opens when somebody comes near
//! ([`SpinTerm::Opens`](crate::pds::SpinTerm::Opens) and its sibling among the
//! slides), and shuts behind them.
//!
//! Nothing of it is on the wire. Every client sees for itself who stands
//! before a door - its own player, the others, and whoever lives in the world
//! ([`Comes`]) - and so a door stands open for everybody at once, give or take
//! a step. It is never solid, as nothing is that moves: nobody is shut out by
//! a slow machine or caught between door and post.
//!
//! A door is worked by the spinner of its part (`super::spin`), which asks
//! [`Comers`] once a frame. Where the effects are switched off it opens all
//! the same, at a stroke: a shut door one walks through is no help to anyone.

use bevy::ecs::entity::EntityHashMap;
use bevy::prelude::*;

use crate::pds::{GeneratorKind, SovereignTextureConfig};
use crate::state::{LocalPlayer, RemotePeer};

/// How long a door takes to open and to shut (s), and how long it waits
/// behind the last one through.
const OPENS_S: f32 = 0.55;
const SHUTS_S: f32 = 1.0;
const WAITS_S: f32 = 0.6;

/// How much further off one has to go for it to shut than one came for it to
/// open (m), and how far over or under a door somebody is on another floor.
const LEAVES_M: f32 = 0.5;
const STOREY_M: f32 = 2.6;

/// Who has not stirred further than this (m) for that long (s) has sat down
/// or stands at the bar, and the door is let go: it stays open for them only
/// where they stand in it, half as near as it opens from.
const STIRS_M: f32 = 0.4;
const RESTS_S: f32 = 4.0;
const IN_IT: f32 = 0.5;

/// Somebody who is no player and goes through doors all the same: a person who
/// lives there. Its animals do not, or every hen would work the tavern's.
#[derive(Component, Clone, Copy, Debug, Default)]
pub struct Comes;

/// A part of the world that is a door or a leaf of one, for what looks for
/// doors: the camera, which a shut one would stand before (#2174).
#[derive(Component, Clone, Copy, Debug, Default)]
pub struct Leaf;

/// A pane of glass that stands still and is not solid, as the daylight comes in
/// through it (`crate::ground_cover::daylight`). The camera stays on the body's
/// side of it (#2174).
#[derive(Component, Clone, Copy, Debug, Default)]
pub struct Pane;

/// Whether `kind` draws such a pane.
pub(crate) fn glazes(kind: &GeneratorKind) -> bool {
    matches!(kind, GeneratorKind::Plane { .. })
        && crate::mesher::prim_parts(kind).is_some_and(|parts| {
            !parts.solid && matches!(parts.material.texture, SovereignTextureConfig::Window(_))
        })
}

/// Somebody a door opens for.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Comer {
    at: Vec3,
    rests: bool,
}

/// Where everybody is that a door opens for, this frame.
#[derive(Resource, Clone, Debug, Default)]
pub(crate) struct Comers {
    here: Vec<Comer>,
    /// Where each of them last stirred to, and how long ago (s).
    stood: EntityHashMap<(Vec3, f32)>,
}

impl Comers {
    /// `who` is at `at`, `dt` seconds after they were last looked for, in
    /// `was`.
    fn see(&mut self, who: Entity, at: Vec3, dt: f32, was: &EntityHashMap<(Vec3, f32)>) {
        let (place, since) = match was.get(&who) {
            Some(&(place, since)) if place.distance_squared(at) <= STIRS_M * STIRS_M => {
                (place, since + dt)
            }
            _ => (at, 0.0),
        };
        self.stood.insert(who, (place, since));
        self.here.push(Comer {
            at,
            rests: since >= RESTS_S,
        });
    }
}

/// Look who is there.
#[allow(clippy::type_complexity)]
pub(super) fn see_who_comes(
    time: Res<Time>,
    mut comers: ResMut<Comers>,
    players: Query<(Entity, Ref<GlobalTransform>), With<LocalPlayer>>,
    others: Query<
        (Entity, Ref<GlobalTransform>, &InheritedVisibility),
        (Or<(With<RemotePeer>, With<Comes>)>, Without<LocalPlayer>),
    >,
) {
    let was = std::mem::take(&mut comers.stood);
    comers.here.clear();
    // A player is there in the first person too, where nothing is drawn of
    // them. Of the others who is hidden is not: one who has gone home for the
    // night stands where they went in, and a visitor who is muted, or of whom
    // no word has come yet, somewhere.
    let others = others
        .iter()
        .filter(|(.., seen)| seen.get())
        .map(|(who, at, _)| (who, at));
    for (who, at) in players.iter().chain(others) {
        // Nobody is where they stand before their first frame is laid out.
        if !at.is_added() {
            comers.see(who, at.translation(), time.delta_secs(), &was);
        }
    }
}

/// What a door remembers.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Door {
    /// How near somebody opens it (m).
    near: f32,
    /// How far open it is, and for how long nobody has been there (s).
    open: f32,
    alone: f32,
}

impl Door {
    pub(super) fn new(near: f32) -> Self {
        Self {
            near,
            open: 0.0,
            alone: f32::INFINITY,
        }
    }

    /// One frame of `dt` seconds for a door whose place is at `place` when it
    /// is shut - an open sliding one is drawn elsewhere - and `at_once` where
    /// nothing is to be seen moving.
    pub(super) fn step(&mut self, place: Vec3, comers: &Comers, dt: f32, at_once: bool) {
        let standing = self.alone < WAITS_S;
        let reach = self.near + if standing { LEAVES_M } else { 0.0 };
        let somebody = comers.here.iter().any(|who| {
            let off = who.at - place;
            let reach = if who.rests { self.near * IN_IT } else { reach };
            off.xz().length_squared() <= reach * reach && off.y.abs() <= STOREY_M
        });
        self.alone = if somebody { 0.0 } else { self.alone + dt };
        let opens = self.alone < WAITS_S;
        self.open = if at_once {
            if opens { 1.0 } else { 0.0 }
        } else if opens {
            (self.open + dt / OPENS_S).min(1.0)
        } else {
            (self.open - dt / SHUTS_S).max(0.0)
        };
    }

    /// How far open it is drawn, 0 to 1: slow off its post and slow up to it.
    pub(super) fn drawn(&self) -> f32 {
        self.open * self.open * (3.0 - 2.0 * self.open)
    }

    /// Stand `open` of the way.
    #[cfg(test)]
    pub(super) fn stand(&mut self, open: f32) {
        self.open = open;
    }

    pub(super) fn is_shut(&self) -> bool {
        self.open == 0.0
    }

    /// Shut, as it is on the record.
    pub(super) fn shut(&mut self) {
        *self = Self::new(self.near);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Somebody at each of `who`, all of them on their feet.
    fn there(who: &[Vec3]) -> Comers {
        let here = who.iter().map(|&at| Comer { at, rests: false });
        Comers {
            here: here.collect(),
            ..default()
        }
    }

    fn walk(door: &mut Door, who: &[Vec3], seconds: f32) -> f32 {
        for _ in 0..(seconds * 60.0).round() as usize {
            door.step(Vec3::ZERO, &there(who), 1.0 / 60.0, false);
        }
        door.drawn()
    }

    /// It opens for who comes near, stays open while they stand in it, and
    /// shuts behind them, with a moment's wait.
    #[test]
    fn a_door_opens_for_who_comes_and_shuts_behind_them() {
        let mut door = Door::new(2.4);
        assert_eq!(walk(&mut door, &[Vec3::new(3.0, 1.0, 0.0)], 2.0), 0.0);
        let half = walk(&mut door, &[Vec3::new(2.0, 1.0, 0.0)], 0.25);
        assert!(half > 0.0 && half < 1.0);
        assert_eq!(walk(&mut door, &[Vec3::new(0.0, 1.0, 0.0)], 1.0), 1.0);
        assert_eq!(
            walk(&mut door, &[Vec3::new(2.8, 1.0, 0.0)], 2.0),
            1.0,
            "on its edge it does not flap"
        );
        assert_eq!(walk(&mut door, &[], 0.5), 1.0, "it waits");
        assert_eq!(walk(&mut door, &[], 1.6), 0.0);
        assert!(door.is_shut());
    }

    /// Nobody upstairs opens the door below them.
    #[test]
    fn a_door_is_opened_on_its_own_floor() {
        let mut door = Door::new(2.4);
        assert_eq!(walk(&mut door, &[Vec3::new(0.5, 4.0, 0.0)], 1.0), 0.0);
    }

    /// Who has sat down beside a door lets it shut, and it opens again when
    /// they get up; who stands in it keeps it open for as long as they like.
    #[test]
    fn a_door_shuts_beside_who_has_sat_down() {
        let sit = |door: &mut Door, comers: &mut Comers, at: Vec3, seconds: f32| {
            for _ in 0..(seconds * 60.0).round() as usize {
                let was = std::mem::take(&mut comers.stood);
                comers.here.clear();
                comers.see(Entity::PLACEHOLDER, at, 1.0 / 60.0, &was);
                door.step(Vec3::ZERO, comers, 1.0 / 60.0, false);
            }
            door.drawn()
        };
        let (mut door, mut comers) = (Door::new(2.4), Comers::default());
        let stool = Vec3::new(1.7, 1.0, 0.0);
        assert_eq!(sit(&mut door, &mut comers, stool, RESTS_S - 0.5), 1.0);
        assert_eq!(sit(&mut door, &mut comers, stool, 3.0), 0.0);
        let up = stool + Vec3::Z * 0.5;
        assert_eq!(sit(&mut door, &mut comers, up, 1.0), 1.0);
        let sill = Vec3::new(0.5, 1.0, 0.0);
        assert_eq!(sit(&mut door, &mut comers, sill, 30.0), 1.0);
    }

    /// With the effects off it is open or shut and nothing between.
    #[test]
    fn a_door_opens_at_a_stroke_where_nothing_moves() {
        let mut door = Door::new(2.0);
        door.step(Vec3::ZERO, &there(&[Vec3::X]), 0.016, true);
        assert_eq!(door.drawn(), 1.0);
        door.step(Vec3::ZERO, &there(&[]), 5.0, true);
        assert!(door.is_shut());
    }
}
