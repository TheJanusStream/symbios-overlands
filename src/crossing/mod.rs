//! Openings one walks, drives or flies through (#2101): going into one half
//! of a crossing ([`crate::pds::half`]) is coming out of the other, without a
//! stop and without a turn on the screen.
//!
//! # What happens in the step a body goes in
//!
//! After avian's step the body's middle has gone from one point to another.
//! Where that went through an opening that is open ([`door`]), the body is set
//! into the far one just as it went into this one ([`frame::Way`]): its place
//! in the opening, its speed, its spin and its heading, turned by what the one
//! opening is turned from the other. Everything that watches the body turns
//! with it in the same step - the drawn body between its two physics steps,
//! the camera, a flight's heading - so nothing on the screen moves but the
//! world. It is the body's **middle** that counts and not a touch, so a long
//! car goes through with half of itself already past the line.
//!
//! # No ping-pong
//!
//! Whoever came out of an opening is in it. It takes them in again only once
//! they have left it ([`CameOut`]), however long that takes.
//!
//! # Not on top of the portal
//!
//! A portal that says nothing of itself as a half has no [`Opening`] and is
//! touched as it always was (`player::portal`).

pub(crate) mod door;
pub mod frame;
pub(crate) mod journey;
pub(crate) mod over_there;
pub(crate) mod pass;
pub(crate) mod see_through;
#[cfg(test)]
mod tests;

use bevy::prelude::*;

use crate::pds::Half;

/// Which opening it is, for as long as the record keeps it: its placement and
/// the way down that placement's tree. Two of one name are told apart by it:
/// the lower counts.
pub type Key = (usize, Vec<usize>);

/// One half of a crossing as it stands in the world: on the portal's own
/// node, whose origin is the middle of the opening's floor and whose -Z is
/// its front.
#[derive(Component, Clone, Debug, PartialEq)]
pub struct Opening {
    pub half: Half,
    /// The region it leads to; empty for one to arrive at only.
    pub target_did: String,
    /// Where a one-way entrance sets its people down.
    pub target_pos: Vec3,
    /// Its width, height and depth as authored (m).
    pub size: Vec3,
    pub key: Key,
    /// Whether it can be come out of. A copy strewn by a scatter or a grid
    /// cannot: one name would stand in a hundred places.
    pub arrives: bool,
}

/// The opening the local body came out of and has not left yet: it does not
/// take them in again till they have. Session-scoped.
#[derive(Resource, Clone, Debug, Default, PartialEq)]
pub struct CameOut(pub Option<Key>);

/// Whether leaving this region would let go of unsaved work.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Unsaved {
    #[default]
    Nothing,
    /// There is some, and it is asked about.
    Asks,
    /// There is some, and it is being saved.
    Saving,
}

/// What the ui layer knows of unsaved work, for the openings that lead out of
/// the region (`ui::openings`). Session-scoped.
#[derive(Resource, Clone, Debug, Default, PartialEq)]
pub struct UnsavedWork {
    pub state: Unsaved,
    /// The region somebody has said they go to without saving.
    pub without: Option<String>,
}

impl UnsavedWork {
    /// Whether it keeps an opening to `target_did` shut.
    fn holds(&self, target_did: &str) -> Option<door::Why> {
        if self.without.as_deref() == Some(target_did) {
            return None;
        }
        match self.state {
            Unsaved::Nothing => None,
            Unsaved::Asks => Some(door::Why::Unsaved),
            Unsaved::Saving => Some(door::Why::Saving),
        }
    }
}

/// The local body went through an opening: whatever keeps a place or a
/// heading of it from the frame before turns by the same, and sees no jump.
#[derive(Message, Clone, Copy, Debug, PartialEq)]
pub struct CrossedOver {
    /// Where the body's middle was as it went in, and where it came out.
    pub from: Vec3,
    pub to: Vec3,
    /// How far it turned about Y (radians, positive to the left).
    pub yaw: f32,
    /// It comes from another region. It was put down there while that was
    /// built, and what follows it was still on its way to that place: `from`
    /// is no place it was seen at.
    pub landed: bool,
}

impl CrossedOver {
    /// `point` carried over with the body: as far from it and on the same
    /// side as before.
    pub fn carry(&self, point: Vec3) -> Vec3 {
        self.to + Quat::from_rotation_y(self.yaw) * (point - self.from)
    }
}

/// The crossing, for the app the local player runs in.
pub struct CrossingPlugin;

impl Plugin for CrossingPlugin {
    fn build(&self, app: &mut App) {
        use crate::state::AppState;
        app.init_resource::<CameOut>()
            .init_resource::<pass::Passing>()
            .init_resource::<UnsavedWork>()
            .add_message::<CrossedOver>()
            .add_systems(
                OnExit(AppState::InGame),
                |mut came_out: ResMut<CameOut>,
                 mut passing: ResMut<pass::Passing>,
                 mut unsaved: ResMut<UnsavedWork>,
                 mut there: ResMut<over_there::OverThere>| {
                    *there = over_there::OverThere::default();
                    *came_out = CameOut::default();
                    *unsaved = UnsavedWork::default();
                    *passing = pass::Passing::default();
                },
            )
            .init_resource::<over_there::OverThere>()
            .add_systems(
                Update,
                over_there::ask_over_there.run_if(in_state(AppState::InGame)),
            )
            .add_systems(
                FixedPostUpdate,
                (journey::watch, pass::look_for_crossing, pass::cross)
                    .chain()
                    // After avian's step, so the middle's way is this step's,
                    // and after the play kit has read the same step: a gate
                    // before the opening is passed before the opening is.
                    .after(avian3d::prelude::PhysicsSystems::Last)
                    .after(crate::player::apply_rule_move)
                    .run_if(in_state(AppState::InGame)),
            );
    }
}
