//! Whether an opening is open, and what stands in it while it is not.
//!
//! An open one shows nothing: what one sees of it is what its owner built
//! round it. A shut one is filled by a dull pane that is as solid as a wall,
//! so that nobody walks into a hole that leads nowhere, and says why
//! ([`Why::words`]) to whoever comes near.

use avian3d::prelude::*;
use bevy::platform::collections::HashMap;
use bevy::prelude::*;

use super::frame::{Frame, Reach};
use super::journey::Passage;
use super::{CameOut, Key, Opening, UnsavedWork};
use crate::guest::GuestRefusal;
use crate::next_region::NextRegion;
use crate::pds::half::{MOST_HALVES, answer_of};
use crate::pds::{FarAnswer, PlacedHalf, half_named};
use crate::state::{CurrentRoomDid, LocalPlayer};

/// Why nobody goes in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Why {
    /// Its own owner has it shut.
    OwnLatch,
    /// The far half's owner has theirs shut.
    FarLatch,
    /// No half of that name stands there.
    NobodyThere,
    /// The far half does not lead back here: its owner has not said yes.
    LeadsElsewhere,
    /// It names itself as the far half.
    Itself,
    /// It names a far half and no region.
    NowhereYet,
    /// The body is wider than the narrower of the two.
    TooWide,
    /// The body is taller than the lower of the two.
    TooTall,
    /// The far world does not take in a guest.
    Guests(GuestRefusal),
    /// The far world could not be asked just now.
    OutOfReach,
    /// The far world was asked and there is none to be had.
    NoWorldThere,
    /// There is unsaved work here, and nobody has said what becomes of it.
    Unsaved,
    /// It is being saved.
    Saving,
}

impl Why {
    /// What one reads in front of it.
    pub fn words(self) -> &'static str {
        match self {
            Self::OwnLatch => "This opening is shut.",
            Self::FarLatch => "Shut from the other side.",
            Self::NobodyThere => "Nothing answers to that name there.",
            Self::LeadsElsewhere => "The opening over there does not lead back here.",
            Self::Itself => "This opening leads to itself.",
            Self::NowhereYet => "This opening leads nowhere yet.",
            Self::TooWide => "You are too wide for this opening.",
            Self::TooTall => "You are too tall for this opening.",
            Self::Guests(refusal) => refusal.sentence(),
            Self::OutOfReach => "The other side cannot be reached just now.",
            Self::NoWorldThere => "There is no world on the other side.",
            Self::Unsaved => "You have unsaved changes to this world.",
            Self::Saving => "Saving…",
        }
    }
}

/// Why the half called `to` among `halves` takes in nobody from the half `from`
/// of the region `here`, if it does not: its owner's yes, or the lack of it.
pub(crate) fn why_not(halves: &[PlacedHalf], to: &str, here: &str, from: &str) -> Option<Why> {
    refusal(half_named(halves, to), here, from)
}

/// The same of the half itself, `None` where there is none of that name.
fn refusal(far: Option<&PlacedHalf>, here: &str, from: &str) -> Option<Why> {
    match answer_of(far, here, from) {
        FarAnswer::Yes => None,
        FarAnswer::NobodyThere => Some(Why::NobodyThere),
        FarAnswer::LeadsElsewhere => Some(Why::LeadsElsewhere),
        FarAnswer::Shut => Some(Why::FarLatch),
    }
}

/// How an opening stands to the local body.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Verdict {
    /// A game's rule hides it, or it stands since this moment and nobody has
    /// looked whether one does: nothing at all to a visitor.
    #[default]
    Hidden,
    /// Not found out yet: held shut till it is.
    Asking,
    Open,
    /// A place to arrive at only: nothing happens to who walks through.
    ArriveOnly,
    Shut(Why),
}

/// An opening's [`Verdict`], and the opening one comes out of where that
/// stands in this region.
#[derive(Component, Clone, Copy, Debug, Default, PartialEq)]
pub struct Gate {
    pub verdict: Verdict,
    pub far: Option<Entity>,
}

/// How far `collider`'s body reaches from its middle.
pub(crate) fn reach(collider: &Collider) -> Reach {
    let around = collider.aabb(Vec3::ZERO, Quat::IDENTITY, 0.0);
    Reach {
        side: around.max.x.max(-around.min.x),
        ahead: around.max.z.max(-around.min.z),
        feet: -around.min.y,
        top: around.max.y,
    }
}

/// Whether a body fits through openings of these sizes: the narrower and the
/// lower count.
pub(crate) fn fits(body: Reach, sizes: &[Vec3]) -> Result<(), Why> {
    let least = sizes.iter().copied().fold(Vec3::INFINITY, Vec3::min);
    if body.side * 2.0 > least.x {
        Err(Why::TooWide)
    } else if body.feet + body.top > least.y {
        Err(Why::TooTall)
    } else {
        Ok(())
    }
}

/// Find out for every opening whether it is open.
///
/// Every frame, off the openings as they stand rather than off the record: an
/// owner who shuts a half, renames it or takes it away sees it at once.
///
/// One that a game has hidden is none for as long as it is, and can be come
/// out of all the same: hidden or not, its owner's yes is what the record says.
/// So it is between two regions, where nobody sees the far one's rules.
#[allow(clippy::type_complexity)]
pub(crate) fn judge(
    mut openings: Query<(
        Entity,
        &Opening,
        Ref<GlobalTransform>,
        Has<ColliderDisabled>,
        &mut Gate,
    )>,
    room: Option<Res<CurrentRoomDid>>,
    bodies: Query<&Collider, With<LocalPlayer>>,
    next: Option<Res<NextRegion>>,
    unsaved: Option<Res<UnsavedWork>>,
) {
    if openings.is_empty() {
        return;
    }
    let here = room.as_deref().map_or("", |room| room.0.as_str());
    let body = bodies.single().ok().map(reach);
    let mut standing: Vec<(Entity, Frame, PlacedHalf)> = openings
        .iter()
        .filter(|(_, opening, ..)| opening.arrives)
        .filter_map(|(entity, opening, at, ..)| {
            let placed = PlacedHalf {
                half: opening.half.clone(),
                target_did: opening.target_did.clone(),
                placement: opening.key.0,
                path: opening.key.1.clone(),
                at: at.translation().to_array(),
                size: opening.size.to_array(),
            };
            Some((entity, Frame::of(&at, opening.size)?, placed))
        })
        .collect();
    standing.sort_by(|(_, _, a), (_, _, b)| (a.placement, &a.path).cmp(&(b.placement, &b.path)));
    // As many as anybody who asks from outside is told of (`pds::halves_of`).
    standing.truncate(MOST_HALVES);
    let mut named = HashMap::new();
    for (entity, frame, placed) in &standing {
        if !placed.half.name.is_empty() {
            named
                .entry(placed.half.name.as_str())
                .or_insert((*entity, *frame, placed));
        }
    }
    let around = Around {
        here,
        named: &named,
        next: next.as_deref(),
        unsaved: unsaved.as_deref(),
    };

    for (_, opening, at, hidden, mut gate) in &mut openings {
        // The rules hide what they hide at the end of the frame it is built in.
        if hidden || at.is_added() {
            gate.set_if_neq(Gate::default());
            continue;
        }
        let size = Frame::of(&at, opening.size).map(|frame| frame.size);
        let now = verdict(opening, size, body, &around);
        gate.set_if_neq(now);
    }
}

/// What an opening is judged by: what stands in this region, and what is known
/// of the next.
struct Around<'a> {
    here: &'a str,
    /// The halves that stand here, the first of each name.
    named: &'a HashMap<&'a str, (Entity, Frame, &'a PlacedHalf)>,
    next: Option<&'a NextRegion>,
    unsaved: Option<&'a UnsavedWork>,
}

/// The state of `opening` to a body: first what its own owner says, then the
/// far one, then whether the body fits, and only where nothing else keeps it
/// shut what becomes of unsaved work.
fn verdict(opening: &Opening, size: Option<Vec3>, body: Option<Reach>, around: &Around) -> Gate {
    let Around { here, named, .. } = *around;
    let shut = |why| Gate {
        verdict: Verdict::Shut(why),
        far: None,
    };
    let half = &opening.half;
    if opening.target_did.is_empty() {
        return if half.to.is_empty() {
            Gate {
                verdict: Verdict::ArriveOnly,
                far: None,
            }
        } else {
            shut(Why::NowhereYet)
        };
    }
    if half.shut {
        return shut(Why::OwnLatch);
    }
    let mut sizes: Vec<Vec3> = size.into_iter().collect();
    let mut far = None;
    let away = opening.target_did != here;
    if away {
        match around
            .next
            .and_then(|next| next.over_there(&opening.target_did))
        {
            // Whoever has never been asked is asked a few steps before the
            // door. A one-way entrance waits for no answer: its journey asks.
            None if half.to.is_empty() => {}
            None => {
                return Gate {
                    verdict: Verdict::Asking,
                    far: None,
                };
            }
            Some(Err(why @ Why::Guests(_))) => return shut(*why),
            Some(_) if half.to.is_empty() => {}
            Some(Err(why)) => return shut(*why),
            Some(Ok(over_there)) => {
                let there = half_named(over_there, &half.to);
                if let Some(why) = refusal(there, here, &half.name) {
                    return shut(why);
                }
                sizes.extend(there.map(|placed| Vec3::from_array(placed.size)));
            }
        }
    } else if !half.to.is_empty() {
        if half.to == half.name {
            return shut(Why::Itself);
        }
        let there = named.get(half.to.as_str());
        if let Some(why) = refusal(there.map(|(.., placed)| *placed), here, &half.name) {
            return shut(why);
        }
        far = there.map(|(entity, ..)| *entity);
        sizes.extend(there.map(|(_, frame, _)| frame.size));
    }
    if let Some(body) = body
        && let Err(why) = fits(body, &sizes)
    {
        return shut(why);
    }
    if away
        && let Some(why) = around
            .unsaved
            .and_then(|unsaved| unsaved.holds(&opening.target_did))
    {
        return shut(why);
    }
    Gate {
        verdict: Verdict::Open,
        far,
    }
}

/// What stands in a shut opening, a child of it.
#[derive(Component)]
pub(crate) struct Pane {
    size: Vec3,
}

/// The thickness of a pane in a line (m): one feels a wall, not a sheet.
const PANE_M: f32 = 0.12;

/// From how near (m) the pane of an opening that is being asked about is seen.
const SEEN_ASKING_M: f32 = 4.0;

/// Hang a pane in every opening that is shut or not yet found out, and take it
/// away from one that is open.
///
/// **It never becomes solid round a body**: hung while somebody stands in the
/// opening, it is something one can walk out of (a [`Sensor`]) till they have.
/// The same for who is on their way out of it, before they are there and until
/// they have left it: the far world's own opening back is not found out yet
/// when they arrive.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(crate) fn hang_panes(
    mut commands: Commands,
    openings: Query<(
        Entity,
        &Opening,
        &Gate,
        Ref<GlobalTransform>,
        Option<&Children>,
    )>,
    (came_out, passage, room): (
        Option<Res<CameOut>>,
        Option<Res<Passage>>,
        Option<Res<CurrentRoomDid>>,
    ),
    mut panes: Query<(Entity, &Pane, Has<Sensor>, &mut Visibility)>,
    bodies: Query<(&Position, &Collider), With<LocalPlayer>>,
    meshes: Option<ResMut<Assets<Mesh>>>,
    materials: Option<ResMut<Assets<StandardMaterial>>>,
    mut look: Local<Option<Handle<StandardMaterial>>>,
) {
    // An app that draws nothing hangs solid panes all the same.
    let mut assets = meshes.zip(materials);
    let room = room.as_deref().map(|room| room.0.as_str());
    for (entity, opening, gate, at, children) in &openings {
        // Not where it is going to stand yet, so nobody can be found in it.
        if at.is_added() {
            continue;
        }
        let hung = children
            .into_iter()
            .flatten()
            .find(|child| panes.contains(**child))
            .copied();
        let wants = matches!(gate.verdict, Verdict::Asking | Verdict::Shut(_));
        if !wants {
            if let Some(pane) = hung {
                commands.entity(pane).try_despawn();
            }
            continue;
        }
        let Some(frame) = Frame::of(&at, opening.size) else {
            continue;
        };
        let coming_out = opening.arrives
            && (came_out
                .as_deref()
                .is_some_and(|out| out.0.as_ref() == Some(&opening.key))
                || passage
                    .as_deref()
                    .is_some_and(|passage| passage.comes_out_of(room, &opening.half.name)));
        let in_it = coming_out
            || bodies.single().is_ok_and(|(at, collider)| {
                let body = reach(collider);
                frame.holds(at.0, body.side.max(body.ahead).max(PANE_M))
            });
        // Round somebody who stands in a space it would be a fog.
        let round_one = bodies.single().is_ok_and(|(at, _)| frame.within(at.0));
        // One that is only not found out yet looks shut to nobody but who has
        // come up to it: from afar nobody has asked.
        let seen = gate.verdict != Verdict::Asking
            || bodies
                .single()
                .is_ok_and(|(at, _)| frame.distance(at.0) < SEEN_ASKING_M);
        let sight = if seen && !round_one {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        let size = Vec3::new(
            opening.size.x,
            opening.size.y,
            if frame.is_space() {
                opening.size.z
            } else {
                PANE_M
            },
        );
        if let Some((pane, hung, airy, mut shown)) = hung.and_then(|pane| panes.get_mut(pane).ok())
        {
            if hung.size == size {
                if airy && !in_it {
                    commands.entity(pane).try_remove::<Sensor>();
                } else if coming_out && !airy {
                    commands.entity(pane).try_insert(Sensor);
                }
                shown.set_if_neq(sight);
                continue;
            }
            commands.entity(pane).try_despawn();
        }
        let mut pane = commands.spawn((
            Pane { size },
            Transform::from_xyz(0.0, size.y * 0.5, 0.0),
            sight,
            Collider::cuboid(size.x, size.y, size.z),
            ChildOf(entity),
        ));
        if in_it {
            pane.insert(Sensor);
        }
        if let Some((meshes, materials)) = assets.as_mut() {
            let material = look.get_or_insert_with(|| {
                materials.add(StandardMaterial {
                    base_color: Color::srgba(0.36, 0.38, 0.42, 0.72),
                    alpha_mode: AlphaMode::Blend,
                    perceptual_roughness: 0.95,
                    reflectance: 0.1,
                    double_sided: true,
                    cull_mode: None,
                    ..default()
                })
            });
            pane.insert((
                Mesh3d(meshes.add(Cuboid::from_size(size))),
                MeshMaterial3d(material.clone()),
            ));
        }
    }
}

/// The opening `key` names, among those that stand.
pub(crate) fn opening_of<'a>(
    key: &Key,
    openings: impl IntoIterator<Item = (&'a Opening, &'a GlobalTransform)>,
) -> Option<Frame> {
    openings
        .into_iter()
        .find(|(opening, _)| opening.key == *key && opening.arrives)
        .and_then(|(opening, at)| Frame::of(at, opening.size))
}

/// The openings of any app that draws a world, the game and the drawing tool
/// alike: which are shut, and the panes in them.
pub(crate) fn register(app: &mut App) {
    app.add_systems(Update, (judge, hang_panes).chain());
}
