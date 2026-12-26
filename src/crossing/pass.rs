//! The step in which a body goes in, and the one in which it comes out: they
//! are the same.
//!
//! Two systems, as what finds the ground of the far side reads every body's
//! `Position` and what sets the body there writes it.

use avian3d::prelude::*;
use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use bevy_transform_interpolation::{RotationEasingState, TranslationEasingState};

use super::door::{self, Gate, Verdict};
use super::frame::{Frame, Reach, Way};
use super::journey::{Passage, Stage};
use super::{CameOut, CrossedOver, Key, Opening};
use crate::state::{CurrentRoomDid, LocalPlayer, TravelingTo};

/// A middle that moved farther than this in one step (m) did not move by
/// itself: 640 m/s, and nothing here goes a tenth of that.
const NOT_A_STEP_M: f32 = 10.0;

/// From how far over where it comes out (m) a body is let down onto the
/// ground there: low enough to pass under the top of an opening one fits
/// through.
const LET_DOWN_M: f32 = 0.3;

/// From how high instead, where the ground there is itself higher than that:
/// a step or a heap in the opening. Any ground that is still its floor
/// ([`ON_ITS_FLOOR_M`]) lies under it.
const LET_DOWN_HIGH_M: f32 = 0.7;

/// How far down it looks for that ground (m).
const LOOK_DOWN_M: f32 = 3.0;

/// How far the ground may lie from an opening's floor (m) and still be what
/// one stands on in it, rather than something below.
const ON_ITS_FLOOR_M: f32 = 0.6;

/// How far out of the far opening a body is moved at most (m), and by how much
/// at a time, where something stands in the way of it.
const CLEAR_MOST_M: f32 = 3.0;
const CLEAR_BY_M: f32 = 0.25;

/// What a body did as it went in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Going {
    pub point: Vec3,
    pub rotation: Quat,
    pub velocity: Vec3,
    pub spin: Vec3,
    /// How high it was over where it would have stood, where it was over the
    /// opening's own floor.
    pub over: Option<f32>,
    /// Whether it goes where its nose points, up as well: an airplane.
    pub plane: bool,
}

/// A body that has just gone in, and what becomes of it.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Crossing {
    /// Out of an opening, or onto a spot, in the region one is in.
    Here {
        at: Vec3,
        rotation: Quat,
        velocity: Vec3,
        spin: Vec3,
        yaw: f32,
        out_of: Option<Key>,
    },
    /// Into another region.
    Away(Passage),
}

/// What [`look_for_crossing`] found this step, for [`cross`] to do.
#[derive(Resource, Debug, Default)]
pub(crate) struct Passing(Option<Crossing>, Landed);

/// Whether a body found its place after a journey ([`CrossedOver::landed`]).
type Landed = bool;

impl Passing {
    pub(crate) fn set(&mut self, crossing: Crossing) {
        *self = Self(Some(crossing), false);
    }

    /// The same at the end of a journey.
    pub(crate) fn land(&mut self, crossing: Crossing) {
        *self = Self(Some(crossing), true);
    }
}

/// What a body passes through, or what is hung for its sake.
type Airy = Or<(With<Sensor>, With<door::Pane>)>;

/// The solid world a body is set down in: everything but itself, what one
/// walks through, and the panes, which are hung for one's sake.
#[derive(SystemParam)]
pub(crate) struct Solid<'w, 's> {
    spatial: SpatialQuery<'w, 's>,
    airy: Query<'w, 's, Entity, Airy>,
    ground: Option<Res<'w, crate::terrain::FinishedHeightMap>>,
}

/// A body to be set down.
pub(crate) struct Shape<'a> {
    pub entity: Entity,
    pub collider: &'a Collider,
    pub reach: Reach,
}

impl Solid<'_, '_> {
    fn filter(&self, body: &Shape) -> SpatialQueryFilter {
        crate::player::ground_ray_filter(body.entity, self.airy.iter())
    }

    /// The height of a body's middle as it stands on what is under `at`, if it
    /// is not in something already; `under` is the height of the opening's top.
    fn stand(
        &self,
        body: &Shape,
        at: Vec3,
        turned: Quat,
        under: f32,
        filter: &SpatialQueryFilter,
    ) -> Option<f32> {
        // Not from over the opening's top, or a small body would come to stand
        // on the roof of a low one.
        let high = (under - body.reach.top - at.y).min(LET_DOWN_HIGH_M);
        [LET_DOWN_M, high.max(LET_DOWN_M)]
            .into_iter()
            .find_map(|lift| {
                let from = at + Vec3::Y * lift;
                self.spatial
                    .cast_shape(
                        body.collider,
                        from,
                        turned,
                        Dir3::NEG_Y,
                        &ShapeCastConfig::from_max_distance(LOOK_DOWN_M + lift),
                        filter,
                    )
                    .filter(|hit| hit.distance > 0.0)
                    .map(|hit| from.y - hit.distance)
            })
    }

    /// How high a body whose middle is at `point` is over where it would stand
    /// on the floor of the opening `from` ([`Going::over`]).
    pub(crate) fn over(
        &self,
        from: &Frame,
        point: Vec3,
        turned: Quat,
        body: &Shape,
    ) -> Option<f32> {
        self.stand(body, point, turned, top_of(from), &self.filter(body))
            .filter(|&stands| on_floor(from, stands, body.reach))
            .map(|stands| (point.y - stands).max(0.0))
    }

    /// Where a body whose middle is to be at `at` fits: on the ground or over
    /// it as `height` makes of where it would stand there, and moved out along
    /// `out` until it is in nothing.
    fn fit(
        &self,
        at: Vec3,
        turned: Quat,
        out: Vec3,
        body: &Shape,
        under: f32,
        height: impl Fn(Vec3, f32) -> f32,
    ) -> Vec3 {
        let filter = self.filter(body);
        let settle = |at: Vec3| {
            let y = match self.stand(body, at, turned, under, &filter) {
                Some(stands) => height(at, stands),
                // Nothing under it: over a drop, or under the ground.
                None => self.ground.as_deref().map_or(at.y, |ground| {
                    at.y.max(ground.world_height_at(at.x, at.z) + body.reach.feet)
                }),
            };
            let at = Vec3::new(at.x, y, at.z);
            // A hair up: what one stands on is not in one's way.
            let clear = self
                .spatial
                .shape_intersections(body.collider, at + Vec3::Y * 0.05, turned, &filter)
                .is_empty();
            (at, clear)
        };
        // A long body has its own length to get out of the wall as well. One
        // that is clear nowhere is as far out as one looked.
        let steps = ((CLEAR_MOST_M + body.reach.ahead) / CLEAR_BY_M) as u32;
        let place = |step: u32| settle(at + out * (step as f32 * CLEAR_BY_M));
        (0..=steps)
            .map(place)
            .find(|(_, clear)| *clear)
            .unwrap_or_else(|| place(steps))
            .0
    }

    /// Where a body set down at `at` stands: on what is under it, moved along
    /// `out` where something is in its way.
    pub(crate) fn set_down(&self, at: Vec3, turned: Quat, out: Vec3, body: &Shape) -> Vec3 {
        self.fit(at, turned, out, body, f32::INFINITY, |at, stands| {
            at.y.max(stands)
        })
    }

    /// How a body that went in at one end of `way` as `going` says comes out of
    /// the other: as high over the floor as it was, standing where it stood,
    /// never in the ground and never in a wall.
    pub(crate) fn through(
        &self,
        way: &Way,
        going: &Going,
        body: &Shape,
        out_of: Option<Key>,
    ) -> Crossing {
        let turn = Quat::from_rotation_y(way.yaw());
        // What stands stays upright; an airplane goes the way its nose points,
        // up out of a hole as well.
        let rotation = if going.plane && !way.level() {
            way.whole_turn() * going.rotation
        } else {
            turn * going.rotation
        };
        let reach = body.reach;
        let highest = (way.to.size.y - reach.feet - reach.top).max(0.0);
        let lower = (way.to.size.y / way.from.size.y).min(1.0);
        let over = going.over.filter(|_| way.level());
        let out = if way.to.stands() {
            let out = way.to.out();
            Vec3::new(out.x, 0.0, out.z).normalize_or(Vec3::NEG_Z)
        } else {
            way.to.out()
        };
        let at = self.fit(
            way.point(going.point, reach),
            rotation,
            out,
            body,
            top_of(&way.to),
            |at, stands| match over {
                Some(over) if on_floor(&way.to, stands, reach) => {
                    stands + (over * lower).min(highest)
                }
                _ => at.y.max(stands),
            },
        );
        Crossing::Here {
            at,
            rotation,
            velocity: way.velocity(going.velocity),
            spin: way.velocity(going.spin),
            yaw: way.yaw(),
            out_of,
        }
    }
}

/// The height of an opening's top where it stands upright.
fn top_of(frame: &Frame) -> f32 {
    if frame.stands() {
        frame.floor.y + frame.size.y
    } else {
        f32::INFINITY
    }
}

/// Whether a body whose middle is at the height `stands` as it stands does so
/// on the floor of the opening `frame`, and not on something under it.
fn on_floor(frame: &Frame, stands: f32, reach: Reach) -> bool {
    (stands - reach.feet - frame.floor.y).abs() <= ON_ITS_FLOOR_M
}

/// Who was in what a step ago, for [`look_for_crossing`].
#[derive(Default)]
pub(crate) struct Standing {
    /// The body, how often it was set somewhere, and the region: a change of
    /// one of them, and the body did not walk to where it is.
    body: Option<(Entity, u64, String)>,
    /// The spaces it has walked into that were not open.
    waits_in: Vec<Key>,
}

/// Whether the local body's middle went into an open opening in this step.
///
/// **A space that turns open round somebody takes them in** as if they had
/// stepped into it then: they walked in while a game's rule had it hidden, or
/// while it was being asked about, and are on their way. Not who came out of
/// it, nor who was set down in it, till they have left it ([`CameOut`]); and
/// nobody while the World Editor is open, or an owner who builds in one would
/// be carried off.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(crate) fn look_for_crossing(
    bodies: Query<
        (
            Entity,
            &Collider,
            &Position,
            &Rotation,
            &LinearVelocity,
            &AngularVelocity,
            Has<RigidBodyDisabled>,
            Has<crate::player::AirplanePreset>,
        ),
        With<LocalPlayer>,
    >,
    openings: Query<(&Opening, &Gate, &GlobalTransform, Has<ColliderDisabled>)>,
    solid: Solid,
    room: Option<Res<CurrentRoomDid>>,
    (traveling, passage): (Option<Res<TravelingTo>>, Option<Res<Passage>>),
    relocations: Option<Res<crate::player::BodyRelocations>>,
    // A body set down by a game's rule, which counts as no relocation.
    set_down: Option<MessageReader<crate::player::FacingSet>>,
    mut came_out: ResMut<CameOut>,
    mut passing: ResMut<Passing>,
    editor: Option<Res<crate::play::rules::EditorOpen>>,
    mut before: Local<Option<(Entity, Vec3, u64)>>,
    mut standing: Local<Standing>,
) {
    let set_down = set_down.is_some_and(|mut set| set.read().count() > 0);
    if set_down || passing.0.is_some() {
        *before = None;
    }
    // Being landed this very step.
    if passing.0.is_some() {
        return;
    }
    let moved = relocations.map_or(0, |count| count.count());
    let Ok((entity, collider, at, rotation, velocity, spin, held, plane)) = bodies.single() else {
        *before = None;
        return;
    };
    let now = at.0;
    let last = before.replace((entity, now, moved));
    if held || traveling.is_some() || passage.is_some() || !now.is_finite() {
        *before = None;
        standing.waits_in.clear();
        return;
    }
    if came_out.0.as_ref().is_some_and(|key| {
        door::opening_of(
            key,
            openings.iter().map(|(opening, _, at, _)| (opening, at)),
        )
        .is_some_and(|frame| frame.left(now))
    }) {
        came_out.0 = None;
    }
    let here = room.as_deref().map_or("", |room| room.0.as_str());
    let is_same = standing.body.as_ref().is_some_and(|(was, count, room)| {
        *was == entity && *count == moved && room.as_str() == here
    });
    if set_down || !is_same {
        *standing = Standing {
            body: Some((entity, moved, here.to_owned())),
            waits_in: Vec::new(),
        };
        // Set down in a space, one is in it as who came out of it is.
        if came_out.0.is_none() {
            came_out.0 = openings
                .iter()
                .filter(|(opening, ..)| opening.arrives)
                .find(|(opening, _, at, _)| {
                    Frame::of(at, opening.size).is_some_and(|frame| frame.within(now))
                })
                .map(|(opening, ..)| opening.key.clone());
        }
    }
    let builds = editor.is_some_and(|open| open.0);
    let waited_in = std::mem::take(&mut standing.waits_in);
    if !builds {
        standing.waits_in.extend(
            openings
                .iter()
                .filter(|(opening, gate, at, hidden)| {
                    (*hidden || gate.verdict != Verdict::Open)
                        && came_out.0.as_ref() != Some(&opening.key)
                        && Frame::of(at, opening.size).is_some_and(|frame| frame.within(now))
                })
                .map(|(opening, ..)| opening.key.clone()),
        );
    }
    // A body that was set somewhere went through nothing on its way.
    let Some(last) = last
        .filter(|&(was, from, count)| {
            was == entity && count == moved && from.distance(now) < NOT_A_STEP_M
        })
        .map(|(_, from, _)| from)
    else {
        return;
    };
    let Some((_, from, opening, gate, stood)) = openings
        .iter()
        .filter(|(opening, gate, _, hidden)| {
            gate.verdict == Verdict::Open && !hidden && came_out.0.as_ref() != Some(&opening.key)
        })
        .filter_map(|(opening, gate, at, _)| {
            let frame = Frame::of(at, opening.size)?;
            let stood = !builds && frame.within(now) && waited_in.contains(&opening.key);
            let along = if stood {
                0.0
            } else {
                frame.entered(last, now)?
            };
            Some((along, frame, opening, gate, stood))
        })
        .min_by(|a, b| a.0.total_cmp(&b.0))
    else {
        return;
    };

    let body = Shape {
        entity,
        collider,
        reach: door::reach(collider),
    };
    let going = Going {
        point: now,
        rotation: rotation.0,
        velocity: velocity.0,
        spin: spin.0,
        over: solid.over(&from, now, rotation.0, &body),
        plane,
    };
    if opening.target_did != here {
        passing.0 = Some(Crossing::Away(Passage {
            target_did: opening.target_did.clone(),
            target_pos: opening.target_pos,
            left_did: here.to_owned(),
            name: opening.half.name.clone(),
            to: opening.half.to.clone(),
            from,
            curtain: opening.half.curtain.map(|colour| colour.0),
            going,
            stood,
            stage: Stage::AtTheLine,
        }));
        return;
    }
    let Some(far) = gate.far else {
        // A one-way entrance within the region: onto its spot, still going.
        passing.0 = Some(Crossing::Here {
            at: solid.set_down(opening.target_pos, going.rotation, Vec3::NEG_Z, &body),
            rotation: going.rotation,
            velocity: going.velocity,
            spin: going.spin,
            yaw: 0.0,
            out_of: None,
        });
        return;
    };
    let Some((key, to)) = openings
        .get(far)
        .ok()
        .and_then(|(opening, _, at, _)| Some((opening.key.clone(), Frame::of(at, opening.size)?)))
    else {
        return;
    };
    passing.0 = Some(solid.through(&Way::of(from, to, now), &going, &body, Some(key)));
}

/// The local body, with all of it that keeps a place or a heading.
type Body = (
    &'static mut Position,
    &'static mut Rotation,
    &'static mut Transform,
    &'static mut LinearVelocity,
    &'static mut AngularVelocity,
    Option<&'static mut TranslationEasingState>,
    Option<&'static mut RotationEasingState>,
    Option<&'static mut crate::player::Flight>,
    Option<&'static mut crate::player::footing::Footing>,
);

/// Set the body that went in down where it comes out.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(crate) fn cross(
    mut commands: Commands,
    mut passing: ResMut<Passing>,
    mut came_out: ResMut<CameOut>,
    mut bodies: Query<Body, With<LocalPlayer>>,
    mut cameras: Query<
        (&mut Transform, &mut GlobalTransform),
        (crate::camera::IsWorldCamera, Without<LocalPlayer>),
    >,
    relocations: Option<ResMut<crate::player::BodyRelocations>>,
    mut crossed: MessageWriter<CrossedOver>,
) {
    if passing.0.is_none() {
        return;
    }
    let landed = std::mem::take(&mut passing.1);
    let (Some(crossing), Ok(body)) = (passing.0.take(), bodies.single_mut()) else {
        return;
    };
    let (mut pos, mut rot, mut drawn, mut lin, mut ang, slide, swing, flight, footing) = body;
    match crossing {
        // Whoever knows of the unsaved work sets it out (`ui::openings`).
        Crossing::Away(passage) => {
            info!(
                "Crossing: setting out from {:.2} at {:.2} m/s for {}",
                passage.going.point,
                passage.going.velocity.length(),
                passage.target_did
            );
            commands.insert_resource(passage);
        }
        Crossing::Here {
            at,
            rotation,
            velocity,
            spin,
            yaw,
            out_of,
        } => {
            let over = CrossedOver {
                from: pos.0,
                to: at,
                yaw,
                landed,
            };
            info!(
                "Crossing: from {:.2} at {:.2} m/s to {:.2} at {:.2} m/s",
                pos.0,
                lin.0.length(),
                at,
                velocity.length()
            );
            let turn = Quat::from_rotation_y(yaw);
            // The step's own start, which the drawn body is eased from: as far
            // behind it there as it was here.
            if let Some(mut slide) = slide {
                slide.start = slide.start.map(|start| over.carry(start));
            }
            if let Some(mut swing) = swing {
                swing.start = swing.start.map(|start| rotation * rot.0.inverse() * start);
            }
            pos.0 = at;
            rot.0 = rotation;
            drawn.translation = at;
            drawn.rotation = rotation;
            lin.0 = velocity;
            ang.0 = spin;
            if let Some(mut flight) = flight {
                flight.turn_by(yaw);
            }
            if let Some(mut footing) = footing {
                footing.carried_over();
            }
            // The next step of this same frame walks by where the camera looks.
            for (mut camera, mut seen) in &mut cameras {
                camera.translation = over.carry(camera.translation);
                camera.rotation = turn * camera.rotation;
                *seen = GlobalTransform::from(*camera);
            }
            if let Some(mut relocations) = relocations {
                relocations.bump();
            }
            came_out.0 = out_of;
            crossed.write(over);
        }
    }
}
