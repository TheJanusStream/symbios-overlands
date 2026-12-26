//! Through an opening into another region (#2101).
//!
//! The journey is the one every door makes (`player::portal`): the question
//! about unsaved work, the region asked for a few steps ahead, the swap, the
//! curtain. This keeps what the body was doing as it went in ([`Passage`]) and,
//! once the far region stands, sets it down in the far opening doing the same.
//!
//! **Nothing is swapped without the far owner's yes.** The opening was found
//! open before anybody could go in ([`super::door`]), off an answer that may be
//! two minutes old. The journey enters on one that is a quarter of a minute old
//! at the most, or asks the far server again (`crate::next_region`), and the
//! record it brings has the last word ([`Passage::refused`]) before anything of
//! this region is let go.
//!
//! **A journey that comes to nothing gives the body back**: out of the opening
//! it went into, a step before it, at rest ([`watch`]) - whatever stopped it, a
//! refusal, a network that was not there, or the traveller themself. Who stood
//! in a space as it turned open is left standing there.

use avian3d::prelude::*;
use bevy::prelude::*;

use super::Opening;
use super::door::{self, Why, why_not};
use super::frame::{Frame, Way};
use super::pass::{Crossing, Going, Passing, Shape, Solid};
use crate::pds::{RoomRecord, halves_of};
use crate::state::{CurrentRoomDid, LiveAvatarRecord, LocalPlayer, TravelPhase, TravelingTo};

/// How far before the opening a body is set down that did not get through,
/// beside its own length (m).
const BACK_M: f32 = 0.5;

/// How many frames the far region is let stand, and how many steps of the
/// physics it takes, until what a body stands on is there to be found.
const STAND_FRAMES: u8 = 3;
const STAND_STEPS: u8 = 2;

/// How far it has come.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Stage {
    /// Over the line, and nothing set in motion yet: whoever knows of the
    /// unsaved work has the last word (`ui::openings`).
    AtTheLine,
    /// The word was no.
    TurnedBack,
    OnTheWay,
    /// The far region stands; being found a place in it.
    Landing {
        frames: u8,
        steps: u8,
    },
    /// Its opening is not there after all: the journey ends as any other.
    Lost,
}

/// A body on its way from an opening in one region to one in another.
/// Session-scoped (`ui::logout::session_scoped_resources!`).
#[derive(Resource, Clone, Debug, PartialEq)]
pub struct Passage {
    pub(crate) target_did: String,
    pub(crate) target_pos: Vec3,
    /// The region it left, this half's name in it and the far half's there.
    pub(crate) left_did: String,
    pub(crate) name: String,
    pub(crate) to: String,
    pub(crate) from: Frame,
    /// The colour its opening gives the curtain, if it gives one (#2102).
    pub(crate) curtain: Option<[f32; 3]>,
    pub(crate) going: Going,
    /// It turned open round a body that stood in it.
    pub(crate) stood: bool,
    pub(crate) stage: Stage,
}

impl Passage {
    /// One under way from the half `name` of `left` to the half `to` of
    /// `target`, walking north through an opening on the origin.
    #[cfg(test)]
    pub(crate) fn under_way(left: &str, name: &str, target: &str, to: &str) -> Self {
        Self {
            target_did: target.into(),
            target_pos: Vec3::ZERO,
            left_did: left.into(),
            name: name.into(),
            to: to.into(),
            from: Frame {
                floor: Vec3::ZERO,
                turn: Quat::from_rotation_y(std::f32::consts::PI),
                size: Vec3::new(3.0, 3.0, 0.0),
            },
            curtain: None,
            going: Going {
                point: Vec3::new(0.0, 0.9, 0.0),
                rotation: Quat::IDENTITY,
                velocity: Vec3::NEG_Z,
                spin: Vec3::ZERO,
                over: Some(0.0),
                plane: false,
            },
            stood: false,
            stage: Stage::OnTheWay,
        }
    }

    /// Why the region that was brought takes nobody in here, if it does not.
    /// Asked before it is swapped in. A one-way entrance needs no yes.
    pub(crate) fn refused(&self, record: Option<&RoomRecord>) -> Option<Why> {
        if self.to.is_empty() {
            return None;
        }
        let mut halves = record.map(halves_of).unwrap_or_default();
        for placed in &mut halves {
            use crate::pds::sanitize::Sanitize as _;
            placed.half.sanitize();
        }
        why_not(&halves, &self.to, &self.left_did, &self.name)
    }

    /// Whether it has to have the far owner's yes, and for the region `did`.
    pub(crate) fn needs_a_yes(&self, did: &str) -> bool {
        self.target_did == did && !self.to.is_empty()
    }

    /// Whether somebody is on their way to the half `to` of the region `did`.
    pub(crate) fn goes_to(&self, did: &str, to: &str) -> bool {
        self.stage != Stage::TurnedBack && self.target_did == did && self.to == to
    }

    /// Whether it is going to come out of the opening `half` names.
    pub(crate) fn comes_out_of(&self, room: Option<&str>, name: &str) -> bool {
        room == Some(self.target_did.as_str()) && !name.is_empty() && self.to == name
    }

    /// The far region is built: whether this passage sees to the landing, and
    /// the journey's own release is not to.
    pub(crate) fn lands(&mut self, target_did: &str) -> bool {
        if self.target_did != target_did {
            return false;
        }
        match &mut self.stage {
            Stage::Lost => false,
            Stage::Landing { frames, .. } => {
                *frames = frames.saturating_add(1);
                true
            }
            _ => {
                self.stage = Stage::Landing {
                    frames: 0,
                    steps: 0,
                };
                true
            }
        }
    }
}

/// See to a passage: land it, or give the body back.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(crate) fn watch(
    mut commands: Commands,
    passage: Option<ResMut<Passage>>,
    traveling: Option<Res<TravelingTo>>,
    room: Option<Res<CurrentRoomDid>>,
    live: Option<Res<LiveAvatarRecord>>,
    bodies: Query<(Entity, &Collider, &Rotation), With<LocalPlayer>>,
    openings: Query<(&Opening, &GlobalTransform)>,
    solid: Solid,
    mut passing: ResMut<Passing>,
) {
    let Some(mut passage) = passage else {
        return;
    };
    let Ok((entity, collider, turned)) = bodies.single() else {
        return;
    };
    let body = Shape {
        entity,
        collider,
        reach: door::reach(collider),
    };
    let on_the_way = traveling.as_deref().is_some_and(|travel| {
        travel.target_did == passage.target_did && travel.phase != TravelPhase::Rebuilding
    });
    match passage.stage {
        Stage::AtTheLine => return,
        Stage::OnTheWay | Stage::Lost if on_the_way => return,
        Stage::Landing { frames, steps } if on_the_way => {
            if let Stage::Landing { steps, .. } = &mut passage.stage {
                *steps = steps.saturating_add(1);
            }
            if frames < STAND_FRAMES || steps < STAND_STEPS {
                return;
            }
            let Some(crossing) = land(&passage, &body, &openings, &solid) else {
                warn!("Crossing: the far opening is not in the region that was built");
                passage.stage = Stage::Lost;
                return;
            };
            // The hold of the journey gives this back as it lets go.
            if let Crossing::Here { velocity, spin, .. } = &crossing {
                let chassis = live.as_deref().map(|live| live.0.locomotion.kind_tag());
                let mut momentum = crate::player::HeldMomentum::new(*velocity, *spin, chassis);
                momentum.release();
                commands.entity(entity).try_insert(momentum);
            }
            passing.land(crossing);
            commands.remove_resource::<TravelingTo>();
            commands.remove_resource::<Passage>();
            return;
        }
        _ => {}
    }
    // Over, one way or another. In the region it set out for it was landed as
    // any journey is; still in its own it never left.
    commands.remove_resource::<Passage>();
    if room
        .as_deref()
        .is_some_and(|room| room.0 != passage.left_did)
    {
        return;
    }
    // One who stood in it stands where they stood, and is in the way of nothing.
    if passage.stood {
        return;
    }
    let from = &passage.from;
    let local = from.to_local(passage.going.point);
    let across = (from.size.x * 0.5 - body.reach.side).max(0.0);
    let deep = if from.is_space() {
        from.size.z * 0.5
    } else {
        0.0
    };
    // Out of the side it came in from: a line has a front, a space has four.
    let back = if from.is_space() && local.z > 0.0 {
        1.0
    } else {
        -1.0
    };
    let before = from.to_world(Vec3::new(
        local.x.clamp(-across, across),
        body.reach.feet,
        back * (deep + body.reach.ahead + BACK_M),
    ));
    let out = from.out() * -back;
    passing.set(Crossing::Here {
        at: solid.set_down(before, turned.0, out, &body),
        rotation: turned.0,
        velocity: Vec3::ZERO,
        spin: Vec3::ZERO,
        yaw: 0.0,
        out_of: None,
    });
}

/// Where and how the body comes out over there: of the opening it was meant
/// for, or for a one-way entrance on its spot. `None` where that opening is not
/// to be found.
fn land(
    passage: &Passage,
    body: &Shape,
    openings: &Query<(&Opening, &GlobalTransform)>,
    solid: &Solid,
) -> Option<Crossing> {
    let going = &passage.going;
    if passage.to.is_empty() {
        let at = solid.set_down(passage.target_pos, going.rotation, Vec3::NEG_Z, body);
        return Some(Crossing::Here {
            at,
            rotation: going.rotation,
            velocity: going.velocity,
            spin: going.spin,
            yaw: 0.0,
            out_of: None,
        });
    }
    let (far, at) = openings
        .iter()
        .filter(|(opening, _)| opening.arrives && opening.half.name == passage.to)
        .min_by(|(a, _), (b, _)| a.key.cmp(&b.key))?;
    let way = Way::of(passage.from, Frame::of(at, far.size)?, going.point);
    Some(solid.through(&way, going, body, Some(far.key.clone())))
}
