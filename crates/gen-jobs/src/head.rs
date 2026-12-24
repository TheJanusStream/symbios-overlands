//! A person's head measure - the hat line a fitted headband seats against
//! (#1089) - taken where the whole body is (#1815).
//!
//! The engine measures the closed surface, `Parts::body`, which its
//! `serde-avatar` feature skips: a body built on the web's worker arrives in
//! the page without it, so a page that measured there would find no head and
//! wear a fitted circlet at its authored size. The worker measures instead,
//! before the body crosses, and the answer crosses beside it
//! ([`crate::GenResult::MeasuredAvatar`]). It lives here, and not in the app,
//! so that the worker and a native client run the one function on the one
//! surface: the app's dressing (`player::attachments`) calls [`hat_line`]
//! itself on a native body, and takes the worker's answer for a web one.

use serde::{Deserialize, Serialize};

/// The measured hat line of one built head: what a fitted headband seats
/// against, in head-local metres (relative to the head joint).
///
/// The engine's [`symbios_avatar::HatLine`], serialisable because it crosses
/// the worker boundary beside the body it measures
/// ([`crate::GenResult::MeasuredAvatar`]).
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
pub struct HatLine {
    /// The head joint the measurement is anchored to, an index into the
    /// body's `rig.joints`.
    pub head: usize,
    /// Height of the hat line above the head joint, metres.
    pub height: f32,
    /// The middle of that line, x and z off the head joint, metres: no head
    /// is centred over the joint it turns on.
    pub middle: [f32; 2],
    /// How wide a band there is inside, across the head and from front to
    /// back, metres, with room for the wearer's hair pressed flat.
    pub size: [f32; 2],
}

/// Whether a dressing reads a person's head on this rig: no wings and a human
/// trunk, the app's `RiggedKind::of_rig` answering `Person`. A beast and a
/// winged body are seated by their own rules and never measured, so the
/// worker spends nothing on them.
pub fn reads_a_persons_head(rig: &symbios_avatar::Rig) -> bool {
    rig.wings.is_none() && rig.anatomy.human_trunk()
}

/// The wearer's hat line - where it sits and how far round it is - as the
/// engine finds it: the widest level line round the bare head between the
/// eyes and the crown, which is where a band slides to.
///
/// `None` for a body with no measurable head, and the caller falls back to
/// authored size; a body that crossed the worker, whose closed surface stayed
/// behind, is one.
pub fn hat_line(avatar: &symbios_avatar::Avatar) -> Option<HatLine> {
    let line = avatar.hat_line()?;
    Some(HatLine {
        head: line.head,
        height: line.height,
        middle: line.middle,
        size: line.size,
    })
}
