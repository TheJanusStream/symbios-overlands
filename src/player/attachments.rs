//! Worn props on rigged bodies (#1058, epic #1054).
//!
//! An attachment is an overlands `Generator` tree pinned to a rig socket:
//! the record half is [`crate::pds::AttachmentRecord`] (an owned copy of the
//! item, the socket's stable name, a quantised offset), resolved alongside
//! the avatar record; this module is the runtime half. Attachment is nothing
//! more than parenting - the sibling crate spawns a real entity per rig
//! joint ([`AvatarJoints`]), so a prop rides its joint through every clip
//! and procedural gait for free, and **never** touches
//! `symbios_avatar::Rig::attach`, which after a build would desync the baked
//! inverse bindposes (the trap the engine's socket docs carry).
//!
//! Placement is graded exactly like resolution is:
//!
//!   - a socket name this build does not know → the prop is not worn (the
//!     record keeps it for the client that does);
//!   - a socket this body does not have (a tail prop on a biped) → not worn;
//!   - an **identity** offset → the engine seats the prop itself:
//!     [`symbios_avatar::Socket::seat`] pushes the socket's anchor outside
//!     the *measured* surface, so a first attach lands visible on every
//!     body instead of embedded in a chest ([`SEAT_MARGIN`] of air);
//!   - an identity offset **with a fit declaration** (#1089) → the prop is
//!     seated on the measured body itself: origin on the head axis at the
//!     measured hat line, subtree scaled across and along so the declared
//!     round band becomes the oval the head there needs ([`fitted_seat`],
//!     [`hat_line`]); an unmeasurable head falls back to the plain seat at
//!     authored size. A body built on the web's worker arrives without the
//!     closed surface the measure reads, so the worker measures it before it
//!     leaves and the answer rides beside it ([`CarriedHatLine`], #1815): a
//!     browser fits the same record a native client does;
//!   - an authored offset → taken verbatim, in the joint's rest-pose frame:
//!     a full transform, per-axis scale included (#1095);
//!   - a beast (#1807) → only what [`crate::pds::avatar::dresses`] allows,
//!     seated by its own rules in [`super::beast_seat`];
//!   - a winged body (#1879) → the same, at its own sockets, seated by its
//!     own rules in [`super::winged_seat`];
//!   - an insect or a spider → the same at its crown, neck and back, where the
//!     engine says those are on it, in [`super::shell_seat`].
//!
//! Props spawn through [`spawn_attachment_tree`] - the same avatar-mode
//! pipeline as generator bodies, colliders and room tags suppressed - always
//! with `is_local = false`: `AvatarVisualPrim` paths index into a record's
//! own `visuals` tree, which an attachment is not part of. The owner's own
//! props instead carry [`LocalAttachment`] on their root, the identity the
//! numeric editor (#1059) and the in-world offset gizmo (#1062) address them
//! by, and an `AttachmentPrim` on every node (#1098) so their PARTS can be
//! edited like a region asset's.

use bevy::prelude::*;
use bevy_symbios_avatar::{AvatarBody as BuiltBody, AvatarJoints};

pub(crate) use gen_jobs::HatLine;
#[cfg(not(target_arch = "wasm32"))]
pub(crate) use gen_jobs::hat_line;

use super::rigged::RiggedRoot;
use super::visuals::{AvatarSpawnDeps, spawn_attachment_tree};
use crate::pds::avatar::ResolvedAttachment;
use crate::state::{LiveAvatarRecord, LocalPlayer, RemotePeer};
use crate::world_builder::light::LightOwner;

/// Air left between a default-seated prop's origin and the skin, in metres.
const SEAT_MARGIN: f32 = 0.02;

/// The head measure a body's build took where the whole body was (#1815),
/// on the [`RiggedRoot`] the body hangs off.
///
/// Only a body built on the web's worker carries one: the measure
/// ([`hat_line`]) reads the closed surface, which stays behind in the worker,
/// so the worker takes it before the body leaves
/// ([`gen_jobs::GenResult::MeasuredAvatar`]). A native body has its surface
/// and is measured where it is dressed, as it always was; a worker that sent
/// no measure (an older `gen-worker.js` from a browser's cache) leaves none,
/// and a fitted prop keeps its authored size, as it did before.
#[derive(Component, Clone, Copy, Debug)]
pub(crate) struct CarriedHatLine(pub(crate) HatLine);

/// The root entity of one worn prop, a child of its rig joint's entity.
#[derive(Component)]
pub(super) struct AttachmentRoot;

/// Editor identity for one of the **local** player's worn props (#1062).
///
/// Only the local body's props carry it - exactly as `AvatarVisualPrim` only
/// rides local visuals - so a scene pick or a gizmo can never reach into a
/// peer's outfit. It carries everything the in-world offset editor needs
/// that the entity itself cannot answer:
///
///   - `rkey` - the record half of the `(rkey, socket)` pair an attachment
///     is addressed by. A worn prop is *not* a node in any visuals tree, so
///     an `AvatarVisualPrim` path cannot name one.
///   - `joint` + `rigged_root` - the carrying joint's index into
///     `Avatar::rig` and the body root it hangs off, which together give the
///     joint's **rest** frame in world space. The stored offset lives in
///     that frame, not in the animated one the joint entity is at.
#[derive(Component, Clone, Debug)]
pub(crate) struct LocalAttachment {
    /// Record key of the attachment record this prop was spawned from.
    pub(crate) rkey: String,
    /// Index of the carrying joint into the built body's `rig.joints`.
    pub(crate) joint: usize,
    /// The [`RiggedRoot`] the joint hierarchy hangs off - the entity whose
    /// `GlobalTransform` places the rig's rest frame in the world.
    pub(crate) rigged_root: Entity,
    /// The record's inventory provenance (#1097), so the scene menu can
    /// name the prop and offer Save-to-inventory without a record lookup.
    pub(crate) source: Option<String>,
}

impl LocalAttachment {
    /// Where the carrying joint sits **at rest**, in world space.
    ///
    /// The engine spawns joints at the bind pose - every joint unrotated at
    /// its rig position (see `bevy_symbios_avatar::spawn_joints`) - so the
    /// rest frame is the body root's frame translated by the joint's rig
    /// position, with no rotation of its own. This is the frame an
    /// attachment offset is authored and stored in; the joint entity's live
    /// `GlobalTransform` is the *animated* frame and drifts away from it
    /// every frame a clip plays.
    pub(crate) fn rest_frame(
        &self,
        avatar: &symbios_avatar::Avatar,
        root_world: &GlobalTransform,
    ) -> Option<GlobalTransform> {
        let joint = avatar.rig.joints.get(self.joint)?;
        Some(root_world.mul_transform(Transform::from_translation(joint.position)))
    }
}

/// What is currently worn on this rigged body, kept on the [`RiggedRoot`]
/// entity - deliberately, because a body rebuild replaces that entity and a
/// fresh root therefore re-dresses from the record without any bookkeeping.
///
/// Per prop (#1104): each worn record beside the entity it was spawned as,
/// so an edit to one prop replaces that prop alone and the rest of the
/// outfit stands untouched.
#[derive(Component, Default)]
pub(super) struct AttachmentsApplied {
    worn: Vec<(ResolvedAttachment, Entity)>,
}

/// Latch marking a rigged root as dressed exactly as its record says (#1135).
///
/// Sibling of `rigged::RiggedSteady`, and for the same reason: the compare it
/// guards is a value-equality over the full `ResolvedAttachment` list, which
/// carries every worn prop's `AttachmentRecord` `Generator` tree. A room of
/// peers in elaborate outfits paid that per body per frame to conclude
/// "unchanged" for thousands of consecutive frames.
///
/// A latch and not a `Changed<>` gate because the answer depends on more than
/// the record: props are also despawned by the orphan sweeps at the top of
/// this system, so the sweeps clear every latch on any frame they fire and
/// the whole set is re-derived from scratch. One frame of full work after a
/// sweep, which happens during outfit editing, is not worth being clever
/// about.
#[derive(Component)]
pub(super) struct AttachmentsSteady;

impl AttachmentsApplied {
    /// The prop entities currently worn, in record order.
    #[cfg(test)]
    pub(super) fn spawned(&self) -> Vec<Entity> {
        self.worn.iter().map(|(_, prop)| *prop).collect()
    }
}

/// What `record` says is worn, or `None` when it cannot say yet.
///
/// The three answers are distinct and the middle one is the point (#1112):
///
///   - `Some(&[…])` - a rigged body with its references resolved: dress
///     exactly this.
///   - `None` - a rigged body whose references have not resolved (a
///     live-preview broadcast carries rkeys only; `resolved` never rides the
///     wire). Nothing is known, so nothing changes: keep what is standing
///     until the resolution lands.
///   - `Some(&[])` - a generator body, which wears no rig attachments at
///     all. Genuinely empty, so anything standing comes off.
///
/// The render tool's `--rigged` sheet dresses from this too (#1482), so it
/// wears what the game would.
pub fn dressed_by(record: &crate::pds::AvatarRecord) -> Option<&[ResolvedAttachment]> {
    match record.body.rigged_ref() {
        Some(rig) => rig
            .resolved
            .as_ref()
            .map(|resolved| resolved.attachments.as_slice()),
        None => Some(&[]),
    }
}

/// From when a rigged body's outfit may change again, on the session's clock
/// ([`super::hotswap::peer_rest`], #2069).
#[derive(Component)]
pub(crate) struct DressedUntil(f64);

/// Dress every rigged body whose worn set differs from its record's.
///
/// Runs after [`super::rigged::land_rigged_builds`] in the Build set, so a
/// body landed this frame is dressed this frame. A per-prop diff (#1104):
/// a worn record equal by value to one already standing keeps its entity;
/// anything the record no longer says is despawned; anything new - or
/// changed, since a changed record is a new one - is spawned. Whole-outfit
/// replacement was the old behaviour and made every offset nudge blink the
/// entire loadout.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(super) fn sync_rigged_attachments(
    mut commands: Commands,
    live: Option<Res<LiveAvatarRecord>>,
    locals: Query<(), With<LocalPlayer>>,
    peers: Query<Ref<RemotePeer>>,
    dressed: Query<(), With<AttachmentsSteady>>,
    // Props orphaned from every hierarchy (#1077). Arming the in-world gizmo
    // on a worn prop deliberately detaches it from its joint - that is how
    // the gizmo renders a world pose mid-drag - and a body REBUILD landing
    // while it is armed despawns the root, the joints and every parented
    // prop, but not this one: with no `ChildOf` it survives the cascade,
    // the fresh root re-dresses a duplicate, and no ledger anywhere holds
    // the survivor. Detaching then removes the tracked prop and leaves the
    // phantom floating, which is exactly how the defect was found.
    //
    // The prop currently UNDER the gizmo is exempt (`Without<GizmoTarget>`):
    // parentless is its working state, and the release path drops its
    // markers - including against a parent that no longer exists - which
    // hands it to this sweep one frame later. The generator-visual twin of
    // this sweep is `despawn_orphan_avatar_visuals`, which cannot cover
    // props because a prop never carries `AvatarVisualPrim`.
    orphans: Query<
        Entity,
        (
            With<AttachmentRoot>,
            Without<ChildOf>,
            Without<transform_gizmo_bevy::GizmoTarget>,
        ),
    >,
    mut roots: Query<
        (
            Entity,
            &ChildOf,
            &BuiltBody,
            Option<&CarriedHatLine>,
            &AvatarJoints,
            Option<&mut AttachmentsApplied>,
            Option<&DressedUntil>,
        ),
        With<RiggedRoot>,
    >,
    // Parts of worn props that hang off nothing (#1107). A part under the
    // gizmo is detached from its prop exactly as a prop is detached from its
    // joint (#1077), so replacing that prop - any record edit to it, a
    // material change from the parts editor included - despawns the prop
    // and every PARENTED node while the floating part survives as a ghost
    // of the old geometry. Two answers: the replacement below despawns the
    // record's own parentless parts in the same frame, and this sweep
    // catches any other path - a part whose detached-from parent no longer
    // exists cannot be committed (`resolve_committed_local` needs that
    // parent's pose), so it is a ghost whether or not a gizmo still holds
    // it. A live drag keeps its part: detached, but from a parent that is
    // still there.
    part_orphans: Query<
        (
            Entity,
            &crate::world_builder::AttachmentPrim,
            Option<&crate::editor_gizmo::GizmoDetachedPrim>,
        ),
        Without<ChildOf>,
    >,
    part_parents: Query<
        (),
        Or<(
            With<AttachmentRoot>,
            With<crate::world_builder::AttachmentPrim>,
        )>,
    >,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
    mut deps: AvatarSpawnDeps,
    // Whose DID seeds the local body's worn lights: the account's, or a
    // guest's visit (#1967).
    seed: crate::guest::LocalSeed,
) {
    // Any sweep below removes a prop from under the record's feet, so the
    // dressed latches stop describing the world and every root is re-derived
    // this frame (#1135).
    let mut swept = false;
    for (ghost, _, detached) in &part_orphans {
        let drag_is_live = detached.is_some_and(|d| part_parents.contains(d.original_parent));
        if drag_is_live {
            continue;
        }
        swept = true;
        commands.entity(ghost).despawn();
        if let Some(metrics) = deps.caches.metrics.as_deref_mut() {
            crate::diagnostics::samplers::attachment_orphan_swept(metrics);
        }
    }
    for orphan in &orphans {
        swept = true;
        commands.entity(orphan).despawn();
        // Routed through the caches bundle (#924): this system already
        // carries `GeneratorCaches` inside `AvatarSpawnDeps`, and a sibling
        // `ResMut<MetricsRegistry>` beside it is a B0002 aliasing panic at
        // schedule build. Routine in small numbers during outfit editing
        // (#1077's gizmo-across-a-rebuild); growth outside an editing
        // session means a new path is orphaning props.
        if let Some(metrics) = deps.caches.metrics.as_deref_mut() {
            crate::diagnostics::samplers::attachment_orphan_swept(metrics);
        }
    }
    let now = deps.caches.time.elapsed_secs_f64();
    for (root, child_of, body, carried, joints, mut applied, rests) in &mut roots {
        let chassis = child_of.parent();
        // Whose record dresses this body: the local player's live record, or
        // the peer's fetched one. A chassis that is neither (mid-despawn)
        // keeps whatever it wears until it goes.
        // And whose DID seeds its props' lights (#1924).
        let (desired, source_changed, owner) = if locals.contains(chassis) {
            let owner = seed.did();
            match live.as_ref() {
                Some(live) => (Some(dressed_by(&live.0)), live.is_changed(), owner),
                None => (None, false, owner),
            }
        } else if let Ok(peer) = peers.get(chassis) {
            let changed = peer.is_changed();
            let peer = peer.into_inner();
            (
                peer.avatar.as_ref().map(dressed_by),
                changed,
                peer.did.as_deref(),
            )
        } else {
            continue;
        };
        // See `AttachmentsSteady`: skip the whole-outfit value comparison
        // below while nothing that feeds it can have moved.
        if source_changed || swept {
            // `try_*` at every command in this system that addresses a
            // rigged root or one of its joints (#1411): peers are dressed
            // by it too, and `network::lifecycle` despawns a peer - taking
            // the body parented under it - the frame its transport drops.
            commands.entity(root).try_remove::<AttachmentsSteady>();
        } else if dressed.contains(root) {
            continue;
        }
        // `None` is a WAIT, not an empty outfit (#1112) - the same rule
        // `kick_rigged_builds` applies to the body itself. A rigged record
        // whose references have not resolved yet cannot say what is worn,
        // and reading that as "wearing nothing" stripped every prop on
        // arrival of each live-preview broadcast and re-dressed it a
        // round-trip later, re-running the fitted props' measurements.
        let Some(Some(desired)) = desired else {
            continue;
        };

        // A peer's outfit is spawned on the frame, so it changes no oftener
        // than their body does (#2069). Not latched as dressed: the next
        // frame asks again, and dresses them in what their record says when
        // the time is up.
        let is_local = locals.contains(chassis);
        if !is_local && rests.is_some_and(|until| now < until.0) {
            continue;
        }

        // Compared through a borrowed slice rather than a collected `Vec` of
        // references: this ran per body per frame and the allocation was pure
        // churn on a heap that, on wasm, never shrinks (#1135).
        let already_worn: &[(ResolvedAttachment, Entity)] =
            applied.as_ref().map(|w| w.worn.as_slice()).unwrap_or(&[]);
        if already_worn.len() == desired.len()
            && already_worn.iter().zip(desired).all(|((a, _), b)| a == b)
        {
            // Dressed as described - latch it so the comparison is skipped
            // until the record changes or a sweep fires.
            commands.entity(root).try_insert(AttachmentsSteady);
            continue;
        }
        // Keep every standing prop the record still describes verbatim;
        // despawn the rest. A record edit changes the value, so an edited
        // prop is "gone" here and "new" below - replaced, alone.
        let mut kept: Vec<(ResolvedAttachment, Entity)> = Vec::new();
        if let Some(worn) = applied.as_mut() {
            for (record, prop) in worn.worn.drain(..) {
                if desired.contains(&record) && !kept.iter().any(|(k, _)| *k == record) {
                    kept.push((record, prop));
                } else {
                    commands.entity(prop).despawn();
                    // Its gizmo-detached parts are not in the cascade
                    // (#1107): take them with it, this frame, so the old
                    // geometry never draws beside the new.
                    for (ghost, marker, _) in &part_orphans {
                        if marker.rkey == record.rkey {
                            commands.entity(ghost).despawn();
                        }
                    }
                }
            }
        }
        let to_spawn: Vec<ResolvedAttachment> = desired
            .iter()
            .filter(|attachment| !kept.iter().any(|(k, _)| k == *attachment))
            .cloned()
            .collect();

        let start = bevy::platform::time::Instant::now();
        let mut spawned = kept;
        ensure_joint_visibility(&mut commands, joints);
        let carried = carried.map(|carried| carried.0);
        for (joint, transform, attachment) in placements(&body.avatar, carried, &to_spawn) {
            let Some(&carrier) = joints.0.get(joint) else {
                continue;
            };
            let prop = commands
                .spawn((
                    AttachmentRoot,
                    transform,
                    Visibility::default(),
                    ChildOf(carrier),
                ))
                .id();
            // Only the owner's own props are editable, so only they carry
            // the editor identity (#1062) - a peer's outfit can then never
            // be picked or dragged, the same invariant `AvatarVisualPrim`
            // holds for visuals.
            if is_local {
                commands.entity(prop).insert(LocalAttachment {
                    rkey: attachment.rkey.clone(),
                    joint,
                    rigged_root: root,
                    source: attachment.record.source.clone(),
                });
            }
            // `is_local = false` always (a prop is not a visuals-tree
            // node); the owner's own props get `AttachmentPrim` part
            // markers instead (#1098), keyed by their record.
            spawn_attachment_tree(
                &mut commands,
                prop,
                &attachment.record.item,
                &mut meshes,
                &mut materials,
                &mut images,
                &mut deps,
                false,
                is_local.then_some(attachment.rkey.as_str()),
                // A worn lamp shines (#1924), on the owner and on a peer,
                // seeded by whose prop it is: its owner and its record.
                Some(LightOwner {
                    did: owner,
                    prop: Some(attachment.rkey.as_str()),
                }),
            );
            spawned.push((attachment.clone(), prop));
        }
        // Record order, so the equality fast-path above compares like with
        // like next frame.
        spawned.sort_by_key(|(record, _)| {
            desired
                .iter()
                .position(|d| d == record)
                .unwrap_or(usize::MAX)
        });
        let rest = super::hotswap::peer_rest(start.elapsed().as_secs_f64());
        commands.entity(root).try_insert((
            AttachmentsApplied { worn: spawned },
            DressedUntil(now + rest),
        ));
    }
}

/// The joint an animal wears a socket at ([`super::beast_seat::carrier`],
/// [`super::winged_seat::carrier`], [`super::shell_seat::carrier`]).
type Carrier = fn(&symbios_avatar::Avatar, symbios_avatar::Socket) -> Option<usize>;

/// An animal's seat at a socket, on that joint, for a cut
/// ([`super::beast_seat::seat`], [`super::winged_seat::seat`],
/// [`super::shell_seat::seat`]).
type Seat = fn(&symbios_avatar::Avatar, symbios_avatar::Socket, usize, u32) -> Option<Transform>;

/// The head measure of a body that brought none with it.
///
/// None on a page, whose bodies leave their surface in the worker: there is
/// nothing left to measure. It is said here and not left to [`hat_line`] to
/// find out, since calling that links the engine's human figure, 0.5 MB, into a
/// page that has no other use for it (#2138).
#[cfg(not(target_arch = "wasm32"))]
fn measured_here(avatar: &symbios_avatar::Avatar) -> Option<HatLine> {
    hat_line(avatar)
}

#[cfg(target_arch = "wasm32")]
fn measured_here(_: &symbios_avatar::Avatar) -> Option<HatLine> {
    None
}

/// Which joint carries each wearable attachment, and at what local
/// transform. Pure - the whole placement decision, kept apart from the ECS
/// so it can be tested against a real build without a world.
///
/// `carried` is the head measure the body's build took, if it took one
/// ([`CarriedHatLine`]): a body from the web's worker, whose closed surface
/// stayed behind. Without one the body is measured here.
pub fn placements<'a>(
    avatar: &symbios_avatar::Avatar,
    carried: Option<HatLine>,
    desired: &'a [ResolvedAttachment],
) -> Vec<(usize, Transform, &'a ResolvedAttachment)> {
    let mut out = Vec::new();
    // One head measurement dresses the whole outfit: `hat_line` walks the
    // full body mesh, so it runs at most once per dress, and only when
    // something worn actually declares a fit - and not at all for a body
    // that brought its measure with it.
    let mut measured: Option<Option<HatLine>> = None;
    // What is drawn (#1875): the rig, which crosses the web's worker, and
    // never its anatomy, which reads a winged body as a beast.
    let kind = crate::pds::avatar::RiggedKind::of_rig(&avatar.rig);
    for attachment in desired {
        let Some(socket) = attachment.record.socket() else {
            info!(
                "attachment {} names socket '{}' this build does not know - not worn",
                attachment.rkey, attachment.record.socket
            );
            continue;
        };
        let Some(joint) = socket.joint(&avatar.rig) else {
            // A tail prop on a biped: the record is honoured by the body
            // that has the part.
            continue;
        };
        // A person's prop on a beast (#1803, D6 and D9): a beast's rig has a
        // joint for a hand - its fore paw - but is dressed only at its own
        // sockets and in what is cut for it, so the prop stays referenced and
        // unworn for a body that is. A person leaves off a beast's collar the
        // same way (#1807). Every socket a person's rig has is still theirs.
        // A winged body likewise, at its neck, crown and legs (#1879).
        let fit_beast_mm = attachment.record.fit_beast_mm;
        if !crate::pds::avatar::dresses(kind, socket, fit_beast_mm) {
            continue;
        }
        // A beast is measured by its own rules (#1807), and a winged body by
        // its own (#1879), and an insect by the engine's: nothing below reads a person's head, and an
        // authored offset is read in the joint the seat rides, since the
        // gizmo commits against that one.
        let animal = match kind {
            crate::pds::avatar::RiggedKind::Beast => Some((
                super::beast_seat::carrier as Carrier,
                super::beast_seat::seat as Seat,
            )),
            crate::pds::avatar::RiggedKind::Bug => Some((
                super::shell_seat::carrier as Carrier,
                super::shell_seat::seat as Seat,
            )),
            crate::pds::avatar::RiggedKind::Winged(_) => Some((
                super::winged_seat::carrier as Carrier,
                super::winged_seat::seat as Seat,
            )),
            _ => None,
        };
        if let Some((carrier, seat)) = animal {
            let Some(joint) = carrier(avatar, socket) else {
                continue;
            };
            let transform = if attachment.record.offset.is_identity() {
                seat(avatar, socket, joint, fit_beast_mm)
            } else {
                Some(transform_from_data(&attachment.record.offset))
            };
            if let Some(transform) = transform {
                out.push((joint, transform, attachment));
            }
            continue;
        }
        let transform = if attachment.record.offset.is_identity() {
            let fitted = (attachment.record.fit_band_mm != 0)
                .then(|| {
                    let hat = (*measured
                        .get_or_insert_with(|| carried.or_else(|| measured_here(avatar))))?;
                    let scale = fit_scale(hat.size, attachment.record.fit_band_mm)?;
                    Some(fitted_seat(&hat, avatar, socket, joint, scale))
                })
                .flatten();
            fitted.unwrap_or_else(|| seated_default(socket, avatar, joint))
        } else {
            // An authored offset - the gizmo's or the numeric editor's - is
            // always taken verbatim, fit included: arming the gizmo on a
            // fitted prop commits the then-current scale into the offset,
            // so manual control keeps the size the wearer saw.
            transform_from_data(&attachment.record.offset)
        };
        out.push((joint, transform, attachment));
    }
    out
}

/// The worn-subtree scale a fit declaration asks for (#1089): the oval the
/// wearer's head leaves a band, over the item's authored band inner diameter.
/// A head is longer than it is broad, and a round band on it would sink into
/// the forehead and stand off at the temples, so each way has its own scale
/// and the height the mean of the two.
///
/// `None` - no fit declared, or a measure that is none - is the authored-size
/// fallback, deliberately quiet: such a body wears the prop exactly as a
/// pre-fit client would.
pub(crate) fn fit_scale(size: [f32; 2], fit_band_mm: u32) -> Option<Vec3> {
    if fit_band_mm == 0 {
        return None;
    }
    let [x, z] = size.map(|size| size / (fit_band_mm as f32 / 1000.0));
    let scale = Vec3::new(x, (x * z).sqrt(), z);
    (scale.is_finite() && scale.min_element() > 0.0).then_some(scale)
}

/// Where the middle of a wearer's hat line lies in the standing body.
fn band_middle(hat: &HatLine, avatar: &symbios_avatar::Avatar) -> Vec3 {
    let [x, z] = hat.middle;
    avatar.rig.joints[hat.head].position + Vec3::new(x, hat.height, z)
}

/// The seat of a **fitted** headband (#1089): the prop origin lands in the
/// middle of the measured hat line, at the fit's scale.
///
/// Deliberately NOT [`symbios_avatar::Socket::seat`]: the generic seat
/// pushes an anchor *out of* the body so a first-attach prop is visible -
/// measured on the crown it lands 8-9 cm **forward** of the head axis
/// (the horizontal-push rule with a straight-up anchor), which is right
/// for a pendant and wrong for a band that must encircle the head. A
/// fitted band's authoring convention is therefore: the band circles the
/// **origin**, in the X-Z plane, at `y = 0` - and this seat puts that
/// origin exactly where the measurement says the band belongs.
fn fitted_seat(
    hat: &HatLine,
    avatar: &symbios_avatar::Avatar,
    socket: symbios_avatar::Socket,
    joint: usize,
    scale: Vec3,
) -> Transform {
    let world = band_middle(hat, avatar);
    Transform {
        translation: world - avatar.rig.joints[joint].position,
        rotation: outward_yaw(socket),
        scale,
    }
}

/// Give every joint entity the visibility components a worn prop's
/// inheritance chain needs. The engine spawns joints as bare transforms -
/// a rig is not a renderable - so parenting a `Visibility`-bearing prop
/// under one is Bevy's B0004 (an `InheritedVisibility` child below a
/// parent without it), warned at startup and undefined in behaviour.
/// `insert_if_new` keeps whatever a joint already carries; a few dozen
/// inserts per dress, only when an outfit actually changes.
pub fn ensure_joint_visibility(commands: &mut Commands, joints: &AvatarJoints) {
    for &joint in &joints.0 {
        commands
            .entity(joint)
            .try_insert_if_new(Visibility::default());
    }
}

/// The engine-seated default placement: the socket's anchor pushed outside
/// the measured surface, expressed in the carrying joint's rest frame -
/// which is the frame the joint entity's children live in - and yawed so
/// the item's authored **+Z face points out of the body** ([`outward_yaw`]).
fn seated_default(
    socket: symbios_avatar::Socket,
    avatar: &symbios_avatar::Avatar,
    joint: usize,
) -> Transform {
    match socket.seat(&avatar.rig, &avatar.parts.surface, SEAT_MARGIN) {
        Some(anchor) => Transform {
            translation: anchor.position - avatar.rig.joints[joint].position,
            rotation: upright_in_hand(socket, avatar) * outward_yaw(socket),
            ..Transform::default()
        },
        None => Transform::default(),
    }
}

/// The default-seat yaw that turns an item's authored `+Z` face out of the
/// body - **the attachment authoring convention** (#1087): author a
/// wearable with `+Z` as the side meant to be seen, and a default seat
/// shows that side, whatever socket it lands on.
///
/// Per-socket rather than from the anchor, because a limb anchor's
/// `direction` is the bone axis (down a thigh, along a forearm), not an
/// outward normal. Engine body space has left `+X`, forward `+Z` (pinned
/// by the engine's own side tests), so side sockets get a quarter turn and
/// the rear sockets a half. Sockets with no unambiguous facing - the
/// crown, the grips, the feet - stay unrotated; only yaw is ever applied,
/// never pitch or roll, so nothing tips a hat. An *authored* offset (the
/// gizmo's output) is always taken verbatim instead of this.
fn outward_yaw(socket: symbios_avatar::Socket) -> Quat {
    use std::f32::consts::{FRAC_PI_2, PI};
    use symbios_avatar::Socket;
    match socket {
        Socket::LeftShoulder | Socket::LeftHip => Quat::from_rotation_y(FRAC_PI_2),
        Socket::RightShoulder | Socket::RightHip => Quat::from_rotation_y(-FRAC_PI_2),
        Socket::Back | Socket::Tail => Quat::from_rotation_y(PI),
        _ => Quat::IDENTITY,
    }
}

/// What stands a held thing upright in a hand that hangs.
///
/// A body is built with its arms held out and stands with them down
/// ([`symbios_avatar::Rig::arm_drop`]), so a thing seated level in the hand of
/// the built body hung forty degrees off plumb in the standing one's: a
/// lantern leaned into the leg beside it. It is turned back by as much.
fn upright_in_hand(socket: symbios_avatar::Socket, avatar: &symbios_avatar::Avatar) -> Quat {
    use symbios_avatar::Socket;
    match socket {
        Socket::LeftHand => Quat::from_rotation_z(avatar.rig.arm_drop),
        Socket::RightHand => Quat::from_rotation_z(-avatar.rig.arm_drop),
        _ => Quat::IDENTITY,
    }
}

/// PDS `TransformData` → Bevy `Transform`, its rotation normalised (#1565).
fn transform_from_data(t: &crate::pds::TransformData) -> Transform {
    Transform::from(t)
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use crate::pds::avatar::wardrobe::{AttachmentRecord, engine_default_for_did};
    use crate::pds::types::Fp3;
    use crate::pds::{Generator, TransformData};

    /// The three answers `dressed_by` distinguishes (#1112). The middle
    /// one is the fix: a rigged record whose references have not resolved
    /// says *nothing*, and must not be read as "wearing nothing".
    ///
    /// It was read that way, and every live-preview broadcast - which
    /// carries rkeys only, because `resolved` is `#[serde(skip)]` - stripped
    /// the wearer's whole outfit on arrival and re-dressed it a wardrobe
    /// round-trip later, re-running each fitted prop's measurement.
    #[test]
    fn an_unresolved_rig_says_nothing_rather_than_nothing_worn() {
        let mut record = crate::pds::AvatarRecord::wearing("3jzfcijpj2z2a");
        assert_eq!(
            dressed_by(&record),
            None,
            "references not resolved yet: keep what is standing"
        );

        if let Some(rig) = record.body.rigged_mut() {
            rig.resolved = Some(crate::pds::avatar::ResolvedRig {
                body: engine_default_for_did("did:plc:dressed-by"),
                attachments: Vec::new(),
            });
        }
        assert_eq!(
            dressed_by(&record).map(<[_]>::len),
            Some(0),
            "resolved and wearing nothing is a real, empty answer"
        );

        let generator = crate::vehicles::avatar_for_seed(7);
        assert_eq!(
            dressed_by(&generator).map(<[_]>::len),
            Some(0),
            "a generator body wears no rig attachments at all"
        );
    }

    /// The catalogue's wearable `slug`, worn as the Wear button records it.
    fn catalogue_worn(slug: &str) -> ResolvedAttachment {
        let entry = crate::catalogue::entries()
            .iter()
            .find(|entry| entry.slug() == slug)
            .expect("a catalogue entry");
        let mut record = AttachmentRecord::with_fit(
            entry.build("did:plc:wear"),
            entry.wear_socket().expect("wearable"),
            entry.wear_fit(),
        );
        record.sanitize();
        worn(record)
    }

    fn slugs_placed(avatar: &symbios_avatar::Avatar, slugs: &[&str]) -> Vec<String> {
        slugs
            .iter()
            .filter(|slug| {
                let item = [catalogue_worn(slug)];
                !placements(avatar, None, &item).is_empty()
            })
            .map(|slug| String::from(*slug))
            .collect()
    }

    const PERSON_CUT: [&str; 5] = [
        "sashimono",
        "circlet",
        "headlamp_helmet",
        "ships_lantern",
        "satchel",
    ];
    const BEAST_CUT: [&str; 3] = ["beast_collar", "saddle_pad", "ear_bow"];
    const WINGED_CUT: [&str; 3] = ["beast_collar", "ear_bow", "leg_band"];

    /// A body as it is built here, and as the web's job for it comes back
    /// across the worker boundary, with the head measure the worker took
    /// there (#1815): over the worker's own msgpack codec, whose `serde(skip)`s
    /// drop what a page may not read. One build serves both, since the
    /// measure changes nothing in it: before the trip it is the body a native
    /// client holds. The premise of every test on it is checked here: what a
    /// body may not read there is gone.
    fn built_here_and_on_the_worker(
        body: &crate::pds::avatar::EngineAvatarRecord,
    ) -> (
        symbios_avatar::Avatar,
        symbios_avatar::Avatar,
        Option<HatLine>,
    ) {
        let built = crate::offload::GenJob::AvatarBuild {
            record: Box::new(body.clone()),
            atlas: 16,
            far_hair: false,
            far_body: None,
            measure_head: true,
            hat: None,
        }
        .run();
        let bytes = rmp_serde::to_vec_named(&built).expect("a result encodes");
        let crate::offload::GenResult::MeasuredAvatar {
            body: Some(back),
            hat_line: carried,
        } = rmp_serde::from_slice(&bytes).expect("a result decodes")
        else {
            panic!("no body came back");
        };
        let crate::offload::GenResult::MeasuredAvatar {
            body: Some(here), ..
        } = built
        else {
            panic!("the body does not build");
        };
        assert!(
            back.parts.body.positions.is_empty() && back.parts.zones.is_empty(),
            "the worker's body kept what it was to drop"
        );
        (*here, *back, carried)
    }

    /// Whether two seats turn the same way, to within a sixth of a degree.
    /// Through the dot of the two, not `Quat::angle_between`, whose `acos`
    /// near one reads float noise as a turn: two bit-identical rotations a
    /// few ulps short of unit length compare a milliradian and more apart.
    fn same_turn(a: Quat, b: Quat) -> bool {
        a.normalize().dot(b.normalize()).abs() > 1.0 - 1e-6
    }

    /// **A rotation is the same turn as itself** (#1879), which
    /// `angle_between` denied: a quaternion three ulps short of unit length,
    /// as one composed in `f32` is, read 1.2 milliradians from its own copy.
    #[test]
    fn a_rotation_is_the_same_turn_as_itself() {
        let short = 1.0 - 3.0 * f32::EPSILON / 2.0;
        let turn = Quat::from_xyzw(0.0, 0.0, 0.0, short.sqrt());
        assert!(turn.is_normalized(), "the premise: glam takes it as unit");
        println!("angle_between reads {:.5} rad", turn.angle_between(turn));
        assert!(same_turn(turn, turn));
        assert!(same_turn(turn, -turn), "a quaternion and its negation");
        assert!(!same_turn(turn, Quat::from_rotation_y(0.005)));
    }

    /// **A browser's beast is dressed as anyone's is** (#1813), and a
    /// browser's winged body (#1879). A body built on the web's worker comes
    /// back without its closed surface, its declared head and its wings'
    /// build, which is what every beast seat once read, so a collar, a pad and
    /// a bow were simply not worn there and nothing said so. A winged body
    /// wears its collar, a crown and a band on each leg the same there as
    /// here.
    #[test]
    fn a_body_from_the_web_worker_is_dressed_the_same() {
        use symbios_avatar::WingedFamily;
        let beast_worn: Vec<ResolvedAttachment> = BEAST_CUT
            .iter()
            .chain(["circlet"].iter())
            .map(|slug| catalogue_worn(slug))
            .collect();
        let mut winged_worn: Vec<ResolvedAttachment> = WINGED_CUT
            .iter()
            .chain(["circlet"].iter())
            .map(|slug| catalogue_worn(slug))
            .collect();
        let mut right = catalogue_worn("leg_band");
        right.record.socket = symbios_avatar::Socket::RightFoot.name().to_string();
        winged_worn.push(right);
        let beasts = crate::pds::avatar::locomotion::Beast::ALL.map(|family| {
            (
                format!("{family:?}"),
                crate::pds::avatar::locomotion::default_beast(family),
                &beast_worn,
            )
        });
        let winged = [WingedFamily::Bird, WingedFamily::Bat, WingedFamily::Glider].map(|family| {
            (
                format!("{family:?}"),
                crate::pds::avatar::locomotion::default_winged(family),
                &winged_worn,
            )
        });
        for (family, body, worn) in beasts.into_iter().chain(winged) {
            let (here, back, carried) = built_here_and_on_the_worker(&body);
            assert_eq!(
                carried, None,
                "{family}: an animal's head is not a person's"
            );
            let (there, here) = (
                placements(&back, carried, worn),
                placements(&here, None, worn),
            );
            assert_eq!(there.len(), worn.len(), "{family}: left something off");
            assert_eq!(here.len(), worn.len(), "{family}");
            for ((far, seat, _), (near, same, item)) in there.iter().zip(&here) {
                let name = item.record.socket.as_str();
                assert_eq!(far, near, "{family} at {name}: another joint");
                assert!(
                    seat.translation.distance(same.translation) < 1e-4
                        && (seat.scale - same.scale).abs().max_element() < 1e-4
                        && same_turn(seat.rotation, same.rotation),
                    "{family} at {name}: {seat:?} there, {same:?} here"
                );
            }
        }
    }

    /// **A browser's person wears a fitted circlet as a native client fits
    /// it** (#1815), to the bit. The measure reads the closed surface, which a
    /// body from the web's worker arrives without, so a browser once wore the
    /// circlet at its authored size where a native client fitted the same
    /// record; the worker now measures before the body leaves, and the page
    /// seats the band on the measure that came back. Several seeded persons,
    /// so one head that happens to fit its authored band proves nothing.
    ///
    /// And a body from a worker that sent no measure - an older
    /// `gen-worker.js` from a browser's cache, which answers a plain
    /// `GenResult::Avatar` - wears it at its authored size, at the plain
    /// seat, exactly as a browser did before.
    #[test]
    fn a_person_from_the_web_worker_wears_the_circlet_fitted_as_here() {
        use crate::pds::avatar::wardrobe::engine_default_for_seed;
        let worn = [catalogue_worn("circlet")];
        for seed in [0u64, 1, 2, 5, 7] {
            let (here, back, carried) =
                built_here_and_on_the_worker(&engine_default_for_seed(seed));
            let measured = hat_line(&here);
            assert!(
                measured.is_some(),
                "seed {seed}: the premise, a person's head measures"
            );
            assert_eq!(
                carried, measured,
                "seed {seed}: the worker measured another head"
            );

            let near = placements(&here, None, &worn);
            let far = placements(&back, carried, &worn);
            let (&[(joint, seat, _)], &[(same_joint, same, _)]) = (&far[..], &near[..]) else {
                panic!(
                    "seed {seed}: the circlet is not worn, {} there, {} here",
                    far.len(),
                    near.len()
                );
            };
            assert_ne!(
                same.scale,
                Vec3::ONE,
                "seed {seed}: the premise, a native client fits it"
            );
            assert_eq!(joint, same_joint, "seed {seed}: another joint");
            assert_eq!(
                seat, same,
                "seed {seed}: seated {seat:?} there, {same:?} here"
            );

            let older = placements(&back, None, &worn);
            let socket = worn[0].record.socket().expect("a socket this build knows");
            assert_eq!(
                older[0].1,
                seated_default(socket, &back, joint),
                "seed {seed}: with no measure, the plain seat at authored size"
            );
            assert_eq!(older[0].1.scale, Vec3::ONE, "seed {seed}");
        }
    }

    /// **A winged body wears an animal's cut at its own sockets, here or from
    /// the web's worker** (#1879): its collar, the bow and the circlet at its
    /// crown and a band on its leg, and none of a person's props nor the
    /// beast's saddle pad, though its rig has a joint for each - its back is
    /// where the wings fold, its hands a wing's wrists. Read off the rig as
    /// drawn, so a body that crossed the worker answers the same.
    #[test]
    fn a_winged_body_wears_its_cut_at_its_own_sockets() {
        use symbios_avatar::WingedFamily;
        for family in [WingedFamily::Bird, WingedFamily::Bat, WingedFamily::Glider] {
            let (here, back, _) = built_here_and_on_the_worker(
                &crate::pds::avatar::locomotion::default_winged(family),
            );
            for (how, avatar) in [("here", &here), ("from the worker", &back)] {
                assert!(
                    symbios_avatar::Socket::ALL
                        .iter()
                        .all(|socket| socket.joint(&avatar.rig).is_some()),
                    "the premise: a {family:?} {how} has a joint at every socket"
                );
                let mut cut = slugs_placed(avatar, &BEAST_CUT);
                cut.extend(slugs_placed(avatar, &WINGED_CUT));
                cut.sort();
                cut.dedup();
                assert_eq!(
                    cut,
                    ["beast_collar", "ear_bow", "leg_band"],
                    "a {family:?} {how}"
                );
                assert_eq!(
                    slugs_placed(avatar, &PERSON_CUT),
                    ["circlet", "headlamp_helmet"],
                    "a {family:?} {how}"
                );
                let circlet = [catalogue_worn("circlet")];
                let (_, seat, _) = placements(avatar, None, &circlet)[0];
                assert_eq!(
                    seat.scale,
                    Vec3::ONE,
                    "a {family:?} {how}: resized the circlet"
                );
            }
        }
    }

    /// **D9, by the record alone** (#1807): every client reads this off the
    /// record a peer sent, so what is refused here is refused everywhere. A
    /// banner names the same back a pad does, so a socket cannot refuse it.
    /// A person's head band stays the size it was authored between a beast's
    /// ears, though the engine will measure a beast's skull if it is asked.
    #[test]
    fn a_beast_wears_what_it_is_cut_for_and_the_circlet() {
        for family in crate::pds::avatar::locomotion::Beast::ALL {
            let avatar = symbios_avatar::Avatar::build_with(
                &crate::pds::avatar::locomotion::default_beast(family),
                &symbios_avatar::AvatarConfig {
                    atlas: 64,
                    ..Default::default()
                },
            )
            .expect("a beast builds");
            assert_eq!(
                slugs_placed(&avatar, &PERSON_CUT),
                ["circlet", "headlamp_helmet"],
                "{family:?}"
            );
            assert_eq!(slugs_placed(&avatar, &BEAST_CUT).len(), 3, "{family:?}");
            let circlet = [catalogue_worn("circlet")];
            let (joint, seat, _) = placements(&avatar, None, &circlet)[0];
            assert_eq!(seat.scale, Vec3::ONE, "{family:?}: resized the circlet");
            // An ear is a root on the head and a tip that springs.
            let joints = &avatar.rig.joints;
            let ears_hang_from = joints
                .iter()
                .filter(|tip| tip.role == symbios_avatar::Role::Spring)
                .filter_map(|tip| joints[tip.parent?].parent)
                .find(|&head| joints[head].zone == symbios_avatar::Zone::Head);
            assert_eq!(
                Some(joint),
                ears_hang_from,
                "{family:?}: rides the head joint the ears hang from"
            );

            // An authored offset is honoured on what is worn, and refuses
            // nothing it should not: a nudged banner is still a banner.
            let mut nudged = catalogue_worn("beast_collar");
            nudged.record.offset.translation.0 = [0.0, 0.1, 0.0];
            let nudged = [nudged];
            assert_eq!(
                placements(&avatar, None, &nudged)[0].1.translation,
                Vec3::new(0.0, 0.1, 0.0),
                "{family:?}"
            );
            let mut banner = catalogue_worn("sashimono");
            banner.record.offset.translation.0 = [0.0, 0.1, 0.0];
            assert!(
                placements(&avatar, None, &[banner]).is_empty(),
                "{family:?}"
            );
        }
    }

    /// And a person leaves a beast's cut off, whatever record it reached them
    /// on: a collar's fit is not a head band (#1807). What a person wore
    /// before is untouched.
    #[test]
    fn a_person_leaves_off_what_is_cut_for_a_beast() {
        let avatar = built();
        assert!(slugs_placed(&avatar, &BEAST_CUT).is_empty());
        assert_eq!(slugs_placed(&avatar, &PERSON_CUT).len(), 5);
    }

    fn built() -> symbios_avatar::Avatar {
        symbios_avatar::Avatar::build_with(
            &engine_default_for_did("did:plc:attachment-test"),
            &symbios_avatar::AvatarConfig {
                atlas: 128,
                ..Default::default()
            },
        )
        .expect("the seeded default engine body builds")
    }

    fn worn(record: AttachmentRecord) -> ResolvedAttachment {
        ResolvedAttachment {
            rkey: String::from("3jzfcijpj2z2a"),
            record,
        }
    }

    /// A world with every resource the spawn path reaches, one local chassis
    /// wearing one resolved crown, and the built body installed - the stage
    /// both #1077 tests play on, and `hotswap`'s #1104 guard.
    pub(in crate::player) fn dressed_app() -> (bevy::app::App, Entity) {
        use bevy::ecs::system::RunSystemOnce;

        // Everything `AvatarSpawnDeps` fans out to.
        let mut app = crate::player::visuals::spawn_path_app();
        app.init_resource::<crate::diagnostics::MetricsRegistry>();

        // A local chassis wearing one crown, resolved.
        let record = {
            let mut record = crate::pds::AvatarRecord::wearing("3jzfcijpj2z2a");
            if let Some(rig) = record.body.rigged_mut() {
                rig.resolved = Some(crate::pds::avatar::ResolvedRig {
                    body: engine_default_for_did("did:plc:attachment-test"),
                    attachments: vec![worn(AttachmentRecord::new(
                        Generator::default(),
                        symbios_avatar::Socket::Crown,
                    ))],
                });
            }
            record
        };
        app.insert_resource(crate::state::LiveAvatarRecord(record));
        let chassis = app
            .world_mut()
            .spawn((
                crate::state::LocalPlayer,
                bevy::prelude::Transform::default(),
                bevy::prelude::GlobalTransform::default(),
            ))
            .id();
        let avatar = built();
        let mut take = Some(avatar);
        app.world_mut()
            .run_system_once(
                move |mut commands: bevy::prelude::Commands,
                      mut meshes: bevy::prelude::ResMut<
                    bevy::prelude::Assets<bevy::prelude::Mesh>,
                >,
                      mut materials: bevy::prelude::ResMut<
                    bevy::prelude::Assets<bevy::prelude::StandardMaterial>,
                >,
                      mut images: bevy::prelude::ResMut<
                    bevy::prelude::Assets<bevy::prelude::Image>,
                >,
                      mut bindposes: bevy::prelude::ResMut<
                    bevy::prelude::Assets<bevy::mesh::skinning::SkinnedMeshInverseBindposes>,
                >| {
                    let Some(avatar) = take.take() else { return };
                    super::super::rigged::install_built_body(
                        &mut commands,
                        chassis,
                        0.9,
                        avatar,
                        &[],
                        &mut meshes,
                        &mut materials,
                        &mut images,
                        &mut bindposes,
                    );
                },
            )
            .expect("installs");

        // Dress.
        app.world_mut()
            .run_system_once(sync_rigged_attachments)
            .expect("dresses");
        let mut props = app
            .world_mut()
            .query_filtered::<Entity, With<AttachmentRoot>>();
        let prop = props.single(app.world()).expect("one worn prop");
        (app, prop)
    }

    /// **A lamp worn on a body from the web's worker is lit** (#1924). The
    /// worker sends back a drawable body and nothing of the worn props, which
    /// are dressed from the record here; the ship's lantern a person carries
    /// is dressed onto that body with its flame's light, as on a native one.
    #[test]
    fn a_lamp_worn_on_a_body_from_the_web_worker_is_lit() {
        use crate::pds::avatar::wardrobe::engine_default_for_seed;
        use bevy::ecs::system::RunSystemOnce;
        let body = engine_default_for_seed(5);
        let (_, back, carried) = built_here_and_on_the_worker(&body);
        let lantern = catalogue_worn("ships_lantern");
        assert!(
            !placements(&back, carried, std::slice::from_ref(&lantern)).is_empty(),
            "the premise: a person carries the lantern"
        );
        let mut app = crate::player::visuals::spawn_path_app();
        app.init_resource::<crate::diagnostics::MetricsRegistry>();
        let mut record = crate::pds::AvatarRecord::wearing("3jzfcijpj2z2a");
        if let Some(rig) = record.body.rigged_mut() {
            rig.resolved = Some(crate::pds::avatar::ResolvedRig {
                body,
                attachments: vec![lantern],
            });
        }
        app.insert_resource(crate::state::LiveAvatarRecord(record));
        let chassis = app
            .world_mut()
            .spawn((
                crate::state::LocalPlayer,
                bevy::prelude::Transform::default(),
                bevy::prelude::GlobalTransform::default(),
            ))
            .id();
        let mut take = Some(back);
        app.world_mut()
            .run_system_once(
                move |mut commands: Commands,
                      mut meshes: ResMut<Assets<Mesh>>,
                      mut materials: ResMut<Assets<StandardMaterial>>,
                      mut images: ResMut<Assets<Image>>,
                      mut bindposes: ResMut<
                    Assets<bevy::mesh::skinning::SkinnedMeshInverseBindposes>,
                >| {
                    let Some(avatar) = take.take() else { return };
                    super::super::rigged::install_built_body(
                        &mut commands,
                        chassis,
                        0.9,
                        avatar,
                        &[],
                        &mut meshes,
                        &mut materials,
                        &mut images,
                        &mut bindposes,
                    );
                },
            )
            .expect("installs");
        app.world_mut()
            .run_system_once(sync_rigged_attachments)
            .expect("dresses");
        let world = app.world_mut();
        let prop = world
            .query_filtered::<Entity, With<AttachmentRoot>>()
            .single(world)
            .expect("the lantern is worn");
        let lit: Vec<Entity> = world
            .query_filtered::<Entity, With<crate::world_builder::light::NodeLight>>()
            .iter(world)
            .collect();
        assert_eq!(lit.len(), 1, "the flame's light");
        let mut up = lit[0];
        while up != prop {
            up = world
                .get::<ChildOf>(up)
                .expect("the light hangs under the worn lantern")
                .parent();
        }
    }

    /// Whose client dresses a body, for [`worn_light_seed`].
    enum Wearer<'a> {
        /// The owner's own, signed in as this DID.
        Owner(&'a str),
        /// Another's, seeing a peer who announced this DID.
        Peer(&'a str),
        /// A guest's own, on a visit under this identifier (#1967).
        Guest(&'a str),
    }

    /// The seed of the light of the ship's lantern a person wears, dressed
    /// by the real system on `wearer`'s client onto a chassis spawned after
    /// `spare` other entities (each client numbers its own).
    fn worn_light_seed(wearer: Wearer, spare: usize) -> u64 {
        use crate::pds::avatar::wardrobe::engine_default_for_seed;
        use bevy::ecs::system::RunSystemOnce;
        let body = engine_default_for_seed(5);
        let (here, _, _) = built_here_and_on_the_worker(&body);
        let mut record = crate::pds::AvatarRecord::wearing("3jzfcijpj2z2a");
        if let Some(rig) = record.body.rigged_mut() {
            rig.resolved = Some(crate::pds::avatar::ResolvedRig {
                body,
                attachments: vec![catalogue_worn("ships_lantern")],
            });
        }
        let mut app = crate::player::visuals::spawn_path_app();
        app.init_resource::<crate::diagnostics::MetricsRegistry>();
        for _ in 0..spare {
            app.world_mut().spawn_empty();
        }
        let place = (
            bevy::prelude::Transform::default(),
            bevy::prelude::GlobalTransform::default(),
        );
        let chassis = match wearer {
            Wearer::Owner(_) | Wearer::Guest(_) => {
                if let Wearer::Owner(did) = wearer {
                    app.insert_resource(crate::player::visuals::signed_in(did));
                }
                if let Wearer::Guest(did) = wearer {
                    app.insert_resource(crate::guest::GuestVisit::new(did.to_owned()));
                }
                app.insert_resource(crate::state::LiveAvatarRecord(record));
                app.world_mut()
                    .spawn((crate::state::LocalPlayer, place))
                    .id()
            }
            Wearer::Peer(did) => {
                let peer = RemotePeer {
                    peer_id: serde_json::from_str("\"00000000-0000-0000-0000-000000000001\"")
                        .expect("a well-formed uuid"),
                    did: Some(String::from(did)),
                    handle: None,
                    muted: false,
                    avatar: Some(record),
                    build: None,
                    connected_at: 0.0,
                };
                app.world_mut().spawn((peer, place)).id()
            }
        };
        let mut take = Some(here);
        app.world_mut()
            .run_system_once(
                move |mut commands: Commands,
                      mut meshes: ResMut<Assets<Mesh>>,
                      mut materials: ResMut<Assets<StandardMaterial>>,
                      mut images: ResMut<Assets<Image>>,
                      mut bindposes: ResMut<
                    Assets<bevy::mesh::skinning::SkinnedMeshInverseBindposes>,
                >| {
                    let Some(avatar) = take.take() else { return };
                    super::super::rigged::install_built_body(
                        &mut commands,
                        chassis,
                        0.9,
                        avatar,
                        &[],
                        &mut meshes,
                        &mut materials,
                        &mut images,
                        &mut bindposes,
                    );
                },
            )
            .expect("installs");
        app.world_mut()
            .run_system_once(sync_rigged_attachments)
            .expect("dresses");
        let world = app.world_mut();
        let seeds: Vec<u64> = world
            .query::<&crate::world_builder::light::NodeLight>()
            .iter(world)
            .map(|light| light.seed)
            .collect();
        assert_eq!(seeds.len(), 1, "the lantern's flame");
        seeds[0]
    }

    /// **A worn lamp is seeded by whose it is, on every client** (#1924):
    /// the lantern its owner wears flickers in one phase on her own client
    /// and on a peer's - whose outfit is dressed without the editor's
    /// record marker, so its prop is named to the seed apart from it - and
    /// another player's lantern flickers apart from hers.
    #[test]
    fn a_worn_lamps_light_seed_is_its_owners_on_every_client() {
        let own = worn_light_seed(Wearer::Owner("did:plc:alice"), 0);
        let seen = worn_light_seed(Wearer::Peer("did:plc:alice"), 9);
        assert_eq!(own, seen, "her lantern on her client and a peer's");
        let other = worn_light_seed(Wearer::Peer("did:plc:bob"), 0);
        assert_ne!(own, other, "two players' lanterns");
    }

    /// **A guest's worn lamp is seeded from the visit** (#1967): the worn
    /// prop's light owner was the session's DID alone, so a guest's lantern
    /// had no owner and took the prop's own name for a seed. It flickers as
    /// a peer would see a body announced under the visit's identifier.
    #[test]
    fn a_guests_worn_lamp_is_seeded_from_the_visit() {
        let visit = crate::guest::guest_did(13);
        let own = worn_light_seed(Wearer::Guest(&visit), 0);
        let seen = worn_light_seed(Wearer::Peer(&visit), 9);
        assert_eq!(own, seen, "a guest's lantern is not the visit's");
    }

    /// #1135: a body already dressed as its record says latches, so the
    /// per-frame value comparison over the whole `ResolvedAttachment` list -
    /// every worn prop's `Generator` tree - stops running.
    ///
    /// Sequence: dress once, then stand still. Before the latch, every
    /// subsequent frame re-derived the same answer.
    #[test]
    fn a_dressed_body_latches_so_the_outfit_compare_stops_running() {
        use bevy::ecs::system::RunSystemOnce;
        let (mut app, _) = dressed_app();
        // `dressed_app` dresses on a frame where nothing was latched; the
        // next pass is the first that can conclude "already dressed".
        app.world_mut()
            .run_system_once(sync_rigged_attachments)
            .expect("second pass");

        let mut latched = app
            .world_mut()
            .query_filtered::<Entity, (With<AttachmentsSteady>, With<RiggedRoot>)>();
        assert_eq!(
            latched.iter(app.world()).count(),
            1,
            "the dressed root did not latch - the outfit compare will run every frame"
        );
    }

    /// And the latch releases on a record edit, or a wardrobe change would
    /// never reach the body. This is the failure a naive latch would ship:
    /// cheap, and permanently wrong.
    #[test]
    fn editing_the_record_releases_the_latch_and_the_outfit_follows() {
        use bevy::ecs::system::RunSystemOnce;
        let (mut app, prop) = dressed_app();
        app.world_mut()
            .run_system_once(sync_rigged_attachments)
            .expect("latching pass");

        // Take the crown off - a real record edit, which trips the resource's
        // change tick exactly as an editor click would.
        {
            let mut live = app
                .world_mut()
                .resource_mut::<crate::state::LiveAvatarRecord>();
            if let Some(rig) = live.0.body.rigged_mut()
                && let Some(resolved) = rig.resolved.as_mut()
            {
                resolved.attachments.clear();
            }
        }
        app.world_mut()
            .run_system_once(sync_rigged_attachments)
            .expect("undress");

        assert!(
            app.world().get_entity(prop).is_err(),
            "the crown is still worn - the latch swallowed a record edit"
        );
        let mut latched = app
            .world_mut()
            .query_filtered::<Entity, With<AttachmentsSteady>>();
        assert_eq!(
            latched.iter(app.world()).count(),
            0,
            "the latch survived the edit that released it"
        );
    }

    /// The parts editor's addressing contract (#1098): every node of the
    /// LOCAL player's worn prop carries an `AttachmentPrim` keyed by its
    /// record, with the item root at the empty path - so a tree row, a
    /// scene pick and a gizmo target all resolve to the same entity.
    #[test]
    fn a_local_props_parts_carry_attachment_prim_markers() {
        let (mut app, prop) = dressed_app();
        let mut parts = app
            .world_mut()
            .query::<(Entity, &crate::world_builder::AttachmentPrim, &ChildOf)>();
        let found: Vec<(Entity, crate::world_builder::AttachmentPrim, Entity)> = parts
            .iter(app.world())
            .map(|(e, marker, child_of)| (e, marker.clone(), child_of.parent()))
            .collect();
        assert!(
            !found.is_empty(),
            "the worn prop's nodes carry part markers"
        );
        assert!(
            found
                .iter()
                .all(|(_, marker, _)| marker.rkey == "3jzfcijpj2z2a"),
            "every marker names the prop's record: {found:?}"
        );
        let roots: Vec<_> = found
            .iter()
            .filter(|(_, marker, _)| marker.path.is_empty())
            .collect();
        assert_eq!(roots.len(), 1, "exactly one item root");
        assert_eq!(
            roots[0].2, prop,
            "the item root hangs directly off the prop root that carries LocalAttachment"
        );
    }

    /// The full dress-and-detach cycle through the REAL system (#1077): the
    /// record loses the prop and the sync must take every entity it spawned
    /// back out of the world.
    #[test]
    fn detaching_takes_the_prop_and_its_whole_tree_out_of_the_world() {
        use bevy::ecs::system::RunSystemOnce;
        let (mut app, prop) = dressed_app();
        // Every entity the prop carries, gathered before the detach so the
        // assertion afterwards is about THOSE entities and not about a query
        // that could simply have lost its marker.
        let mut tree = vec![prop];
        let mut cursor = 0;
        while cursor < tree.len() {
            if let Some(children) = app.world().get::<bevy::prelude::Children>(tree[cursor]) {
                tree.extend(children.iter());
            }
            cursor += 1;
        }

        // Detach: the record loses the prop, exactly as the editor tab does it.
        {
            let mut live = app
                .world_mut()
                .resource_mut::<crate::state::LiveAvatarRecord>();
            let rig = live.0.body.rigged_mut().expect("rigged");
            rig.resolved.as_mut().expect("resolved").attachments.clear();
            rig.attachments.clear();
        }
        app.world_mut()
            .run_system_once(sync_rigged_attachments)
            .expect("undresses");

        let survivors: Vec<Entity> = tree
            .iter()
            .copied()
            .filter(|&entity| app.world().get_entity(entity).is_ok())
            .collect();
        assert!(
            survivors.is_empty(),
            "detaching left {} of the prop's {} entities alive in the world",
            survivors.len(),
            tree.len(),
        );
    }

    #[test]
    fn a_prop_armed_with_the_gizmo_does_not_survive_a_body_rebuild_as_a_phantom() {
        // **The in-app repro of #1077, as found.** Arming the in-world gizmo
        // (#1062) detaches a worn prop from its joint - parentless is the
        // gizmo's working state - and every gizmo commit writes the record,
        // which is what schedules #1059's settle rebuild. When that rebuild
        // lands, the old root and its joints despawn and every PARENTED prop
        // dies through the cascade; the armed one has no ChildOf and
        // survives, tracked by no ledger, while the fresh root dresses a
        // duplicate. Detaching then removes the duplicate and the phantom
        // keeps floating where the drag left it - "detaching items does not
        // despawn them properly".
        //
        // The plain-detach test above passes with the sweep deleted, which is
        // exactly why this one exists: the defect needs the gizmo AND the
        // rebuild in the same scene.
        use bevy::ecs::system::RunSystemOnce;
        let (mut app, prop) = dressed_app();

        // Arm the gizmo: detach from the joint and float at a world pose,
        // exactly as `attach_or_release_attachment` does it.
        app.world_mut()
            .entity_mut(prop)
            .remove::<ChildOf>()
            .insert(transform_gizmo_bevy::GizmoTarget::default());

        // A rebuild lands: the old root is despawned and a fresh body is
        // installed, exactly as `land_rigged_builds` does it.
        let mut roots = app
            .world_mut()
            .query_filtered::<(Entity, &ChildOf), With<super::super::rigged::RiggedRoot>>();
        let (old_root, child_of) = roots.single(app.world()).expect("one root");
        let chassis = child_of.parent();
        let stale = vec![old_root];
        let avatar = built();
        let mut take = Some(avatar);
        app.world_mut()
            .run_system_once(
                move |mut commands: bevy::prelude::Commands,
                      mut meshes: bevy::prelude::ResMut<
                    bevy::prelude::Assets<bevy::prelude::Mesh>,
                >,
                      mut materials: bevy::prelude::ResMut<
                    bevy::prelude::Assets<bevy::prelude::StandardMaterial>,
                >,
                      mut images: bevy::prelude::ResMut<
                    bevy::prelude::Assets<bevy::prelude::Image>,
                >,
                      mut bindposes: bevy::prelude::ResMut<
                    bevy::prelude::Assets<bevy::mesh::skinning::SkinnedMeshInverseBindposes>,
                >| {
                    let Some(avatar) = take.take() else { return };
                    super::super::rigged::install_built_body(
                        &mut commands,
                        chassis,
                        0.9,
                        avatar,
                        &stale,
                        &mut meshes,
                        &mut materials,
                        &mut images,
                        &mut bindposes,
                    );
                },
            )
            .expect("rebuild lands");

        // The precondition IS the defect: the armed prop survived the cascade
        // that killed the root it belonged to. Without this assert, a future
        // where the gizmo stops detaching props would leave the sweep
        // untested rather than unnecessary.
        assert!(
            app.world().get_entity(prop).is_ok(),
            "the armed prop died with the root - the leak this test guards is gone and \
             so is its reason to exist"
        );

        // The sync re-dresses the fresh root; the armed prop is exempt from
        // the sweep while the gizmo holds it.
        app.world_mut()
            .run_system_once(sync_rigged_attachments)
            .expect("re-dresses");
        assert!(
            app.world().get_entity(prop).is_ok(),
            "the sweep took the prop out from under an armed gizmo"
        );

        // Release: the gizmo drops its markers (against a dead parent, the
        // release path can only drop them - there is nothing to reattach to).
        app.world_mut()
            .entity_mut(prop)
            .remove::<transform_gizmo_bevy::GizmoTarget>();
        app.world_mut()
            .run_system_once(sync_rigged_attachments)
            .expect("sweeps");

        assert!(
            app.world().get_entity(prop).is_err(),
            "the orphaned prop is still in the world after the gizmo released it - the \
             phantom the owner saw"
        );
        // And the sweep counted what it did (#1078): a swept orphan outside
        // an editing session is the signal a NEW leak path exists, so the
        // counter has to actually count for the invariant to mean anything.
        assert_eq!(
            app.world()
                .resource::<crate::diagnostics::MetricsRegistry>()
                .counter_value(crate::diagnostics::names::RUNTIME_ATTACHMENT_ORPHANS_SWEPT_COUNT),
            1,
            "one swept orphan must count exactly once"
        );
        // And exactly one prop remains: the fresh root's own dress.
        let mut props = app
            .world_mut()
            .query_filtered::<Entity, With<AttachmentRoot>>();
        assert_eq!(
            props.iter(app.world()).count(),
            1,
            "the fresh body should wear exactly its one recorded prop"
        );
    }

    /// #1104: an edit to one worn prop replaces that prop alone. A second
    /// prop is worn, the crown's offset is nudged, and after the sync the
    /// second prop is the same entity it was while the crown is a new one.
    /// Before the per-prop diff the whole outfit was despawned and
    /// respawned on any change.
    #[test]
    fn an_attachment_edit_respawns_only_the_edited_prop() {
        use bevy::ecs::system::RunSystemOnce;
        let (mut app, crown) = dressed_app();

        // Wear a second prop.
        {
            let mut live = app
                .world_mut()
                .resource_mut::<crate::state::LiveAvatarRecord>();
            let rig = live.0.body.rigged_mut().expect("rigged");
            let resolved = rig.resolved.as_mut().expect("resolved");
            resolved.attachments.push(ResolvedAttachment {
                rkey: String::from("3jzfcijpj2z2b"),
                record: AttachmentRecord::new(Generator::default(), symbios_avatar::Socket::Back),
            });
        }
        app.world_mut()
            .run_system_once(sync_rigged_attachments)
            .expect("dresses the second prop");
        let mut roots = app
            .world_mut()
            .query_filtered::<&AttachmentsApplied, With<RiggedRoot>>();
        let worn_before = roots.single(app.world()).expect("one root").spawned();
        assert_eq!(worn_before.len(), 2);
        assert_eq!(
            worn_before[0], crown,
            "the crown kept its entity through a wear"
        );
        let back = worn_before[1];

        // Nudge the crown's offset - the gizmo commit's write.
        {
            let mut live = app
                .world_mut()
                .resource_mut::<crate::state::LiveAvatarRecord>();
            let rig = live.0.body.rigged_mut().expect("rigged");
            let resolved = rig.resolved.as_mut().expect("resolved");
            resolved.attachments[0].record.offset.translation = Fp3([0.0, 0.05, 0.0]);
        }
        app.world_mut()
            .run_system_once(sync_rigged_attachments)
            .expect("re-dresses the crown");
        let worn_after = roots.single(app.world()).expect("one root").spawned();
        assert_eq!(worn_after.len(), 2);
        assert_ne!(worn_after[0], crown, "the edited crown is a fresh prop");
        assert!(
            app.world().get_entity(crown).is_err(),
            "the old crown is gone"
        );
        assert_eq!(
            worn_after[1], back,
            "the untouched back piece kept its entity"
        );
        assert!(app.world().get_entity(back).is_ok());
        let mut props = app
            .world_mut()
            .query_filtered::<Entity, With<AttachmentRoot>>();
        assert_eq!(
            props.iter(app.world()).count(),
            2,
            "no phantom, no duplicate"
        );
    }

    /// **#1107, reproduced.** A part under the gizmo is detached from its
    /// prop; editing that part (a material change from the parts editor)
    /// replaces the prop, whose despawn cascade cannot reach the floating
    /// part - the old geometry stayed in the world beside the new. After
    /// the sync exactly the fresh prop's parts may exist, and the detached
    /// one must be gone.
    #[test]
    fn editing_a_gizmo_held_part_leaves_no_ghost() {
        use crate::world_builder::AttachmentPrim;
        use bevy::ecs::system::RunSystemOnce;
        let (mut app, prop) = dressed_app();
        let mut parts = app.world_mut().query::<(Entity, &AttachmentPrim)>();
        let (root_part, _) = parts
            .iter(app.world())
            .find(|(_, marker)| marker.path.is_empty())
            .expect("the item root carries a marker");
        let before = parts.iter(app.world()).count();

        // Arm the gizmo on the part, exactly as `attach_or_release_prim`
        // does it: out of the hierarchy, remembering its parent.
        app.world_mut()
            .entity_mut(root_part)
            .remove::<ChildOf>()
            .insert((
                crate::editor_gizmo::GizmoDetachedPrim {
                    original_parent: prop,
                },
                transform_gizmo_bevy::GizmoTarget::default(),
            ));

        // The parts editor's edit: any change to the item tree.
        {
            let mut live = app
                .world_mut()
                .resource_mut::<crate::state::LiveAvatarRecord>();
            let rig = live.0.body.rigged_mut().expect("rigged");
            let resolved = rig.resolved.as_mut().expect("resolved");
            resolved.attachments[0].record.item.transform.translation = Fp3([0.0, 0.1, 0.0]);
        }
        app.world_mut()
            .run_system_once(sync_rigged_attachments)
            .expect("replaces the prop");

        assert!(
            app.world().get_entity(root_part).is_err(),
            "the gizmo-held part survived its prop's replacement - the ghost"
        );
        assert!(
            app.world().get_entity(prop).is_err(),
            "the old prop is gone"
        );
        assert_eq!(
            parts.iter(app.world()).count(),
            before,
            "exactly the fresh prop's parts exist - no ghost, no duplicate"
        );
        let mut parented = app
            .world_mut()
            .query_filtered::<&ChildOf, With<AttachmentPrim>>();
        assert!(
            parented.iter(app.world()).count() == before,
            "every remaining part hangs in the fresh prop's hierarchy"
        );
    }

    #[test]
    fn placement_seats_identity_offsets_and_honours_authored_ones() {
        let avatar = built();

        // Identity offset: the engine seats the prop outside the measured
        // surface. A crown prop must land above the head joint, not at it.
        let crown = worn(AttachmentRecord::new(
            Generator::default(),
            symbios_avatar::Socket::Crown,
        ));
        // Authored offset: taken verbatim in the joint's frame.
        let mut hand_record =
            AttachmentRecord::new(Generator::default(), symbios_avatar::Socket::LeftHand);
        hand_record.offset = TransformData {
            translation: Fp3([0.1, 0.2, 0.3]),
            ..Default::default()
        };
        let hand = worn(hand_record);
        // A socket from a future client is kept but not worn.
        let mut alien_record =
            AttachmentRecord::new(Generator::default(), symbios_avatar::Socket::Chest);
        alien_record.socket = String::from("third-elbow");
        let alien = worn(alien_record);
        // A tail prop on a biped resolves to no joint and is not worn.
        let tail = worn(AttachmentRecord::new(
            Generator::default(),
            symbios_avatar::Socket::Tail,
        ));

        let outfit = [crown, hand, alien, tail];
        let placed = placements(&avatar, None, &outfit);
        assert_eq!(placed.len(), 2, "two of four props are wearable here");

        let (crown_joint, crown_tf, _) = &placed[0];
        assert_eq!(
            symbios_avatar::Socket::Crown.joint(&avatar.rig),
            Some(*crown_joint)
        );
        assert!(
            crown_tf.translation.y > 0.0,
            "a seated crown prop sits above its joint, got {}",
            crown_tf.translation.y
        );

        let (hand_joint, hand_tf, _) = &placed[1];
        assert_eq!(
            symbios_avatar::Socket::LeftHand.joint(&avatar.rig),
            Some(*hand_joint)
        );
        assert!((hand_tf.translation - Vec3::new(0.1, 0.2, 0.3)).length() < 1e-6);
    }

    /// **A beast wears only at its own sockets** (#1803, owner decisions D6
    /// and D9): its rig has a joint for a hand - a fore paw - and for the
    /// face, but a person's prop seated there stays referenced and unworn,
    /// while one at the neck, the back or between the ears is worn. A
    /// person, the control, wears at every one of them.
    #[test]
    fn a_beast_wears_only_at_its_own_sockets() {
        use symbios_avatar::Socket;
        let beast = symbios_avatar::Avatar::build_with(
            &crate::pds::avatar::locomotion::default_beast(
                crate::pds::avatar::locomotion::Beast::Dog,
            ),
            &symbios_avatar::AvatarConfig {
                atlas: 64,
                ..Default::default()
            },
        )
        .expect("the default dog builds");
        let person = built();
        let outfit: Vec<ResolvedAttachment> = Socket::ALL
            .into_iter()
            .map(|socket| worn(AttachmentRecord::new(Generator::default(), socket)))
            .collect();
        for socket in [Socket::LeftHand, Socket::Face, Socket::Waist] {
            assert!(
                socket.joint(&beast.rig).is_some(),
                "the premise: a beast's rig has a joint for {}",
                socket.name()
            );
        }
        let seated = |avatar: &symbios_avatar::Avatar, outfit: &[ResolvedAttachment]| {
            placements(avatar, None, outfit)
                .into_iter()
                .map(|(_, _, a)| a.record.socket.clone())
                .collect::<Vec<String>>()
        };
        // Uncut, a beast wears the crown alone; cut for it, its three (#1807).
        assert_eq!(seated(&beast, &outfit), ["crown"]);
        let cut: Vec<ResolvedAttachment> = outfit
            .iter()
            .cloned()
            .map(|mut item| {
                item.record.fit_beast_mm = 200;
                item
            })
            .collect();
        assert_eq!(seated(&beast, &cut), ["crown", "neck", "back"]);
        let at_a_joint: Vec<&str> = Socket::ALL
            .into_iter()
            .filter(|socket| socket.joint(&person.rig).is_some())
            .map(Socket::name)
            .collect();
        assert_eq!(
            seated(&person, &outfit),
            at_a_joint,
            "a person is not dressed at every socket their rig has"
        );
    }

    /// The authoring convention: a default seat yaws the item's `+Z` face
    /// out of the body - `+X` on the left side, `-Z` at the back - and
    /// leaves facing-ambiguous sockets (crown, grips) unrotated. Caught
    /// in the wild by the first wearable (#1087): a hip satchel authored
    /// face-on-`+Z` wore with its flap toward the avatar's front.
    #[test]
    fn default_seats_yaw_the_authored_face_out_of_the_body() {
        let avatar = built();
        let face = |socket| {
            let joint = symbios_avatar::Socket::joint(socket, &avatar.rig).expect("resolves");
            seated_default(socket, &avatar, joint).rotation * Vec3::Z
        };
        assert!(
            (face(symbios_avatar::Socket::LeftHip) - Vec3::X).length() < 1e-5,
            "a left-hip seat faces the item +X (body left)"
        );
        assert!(
            (face(symbios_avatar::Socket::RightHip) - Vec3::NEG_X).length() < 1e-5,
            "a right-hip seat faces the item -X (body right)"
        );
        assert!(
            (face(symbios_avatar::Socket::Back) - Vec3::NEG_Z).length() < 1e-5,
            "a back seat faces the item away from the chest"
        );
        assert!(
            (face(symbios_avatar::Socket::Crown) - Vec3::Z).length() < 1e-5,
            "a crown seat never tips or spins the item"
        );
    }

    /// The whole in-world offset editor (#1062) rests on one cross-crate
    /// claim: the frame an attachment offset is stored in is the *bind
    /// pose*, and the bind pose puts every joint entity unrotated at its rig
    /// position. This checks that against the sibling crate's real spawn and
    /// pose systems rather than against a re-derivation of them - if the
    /// engine ever poses a rest body differently, every committed drag
    /// silently lands somewhere else, and this is the test that says so.
    #[test]
    fn the_rest_frame_is_where_the_engine_actually_puts_a_joint_at_rest() {
        use bevy::MinimalPlugins;
        use bevy::asset::AssetPlugin;
        use bevy::ecs::system::RunSystemOnce;
        use bevy::mesh::skinning::SkinnedMeshInverseBindposes;
        use bevy::transform::TransformPlugin;

        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default(), TransformPlugin));
        app.init_asset::<Mesh>();
        app.init_asset::<StandardMaterial>();
        app.init_asset::<crate::weathered::WeatheredMaterial>();
        app.init_asset::<Image>();
        app.init_asset::<SkinnedMeshInverseBindposes>();

        // A body somewhere other than the origin, turned: a rest frame that
        // only happens to be right at the identity would pass a weaker test.
        let root_tf =
            Transform::from_xyz(11.0, -0.75, -4.25).with_rotation(Quat::from_rotation_y(1.1));
        let root = app.world_mut().spawn((root_tf, Visibility::default())).id();
        let mut built = Some(built());
        app.world_mut()
            .run_system_once(
                move |mut commands: Commands,
                      mut meshes: ResMut<Assets<Mesh>>,
                      mut materials: ResMut<Assets<StandardMaterial>>,
                      mut images: ResMut<Assets<Image>>,
                      mut bindposes: ResMut<Assets<SkinnedMeshInverseBindposes>>| {
                    // `Avatar` withholds `Clone` deliberately, so the single
                    // build is taken out of an `Option` on the one run.
                    let Some(avatar) = built.take() else {
                        return;
                    };
                    bevy_symbios_avatar::spawn_avatar(
                        &mut commands,
                        root,
                        avatar,
                        0.0,
                        &mut meshes,
                        &mut materials,
                        &mut images,
                        &mut bindposes,
                    );
                },
            )
            .expect("spawns");

        // Pose it at rest through the engine's own writer, then propagate.
        let rest_pose = {
            let body = app
                .world()
                .get::<BuiltBody>(root)
                .expect("the body landed on the root");
            symbios_avatar::Pose::rest(&body.avatar.rig)
        };
        app.world_mut()
            .entity_mut(root)
            .insert(bevy_symbios_avatar::AvatarPose(rest_pose));
        app.world_mut()
            .run_system_once(bevy_symbios_avatar::spawn::apply_avatar_poses)
            .expect("poses");
        app.update();

        let joints = app
            .world()
            .get::<AvatarJoints>(root)
            .expect("joints")
            .0
            .clone();
        let body = app.world().get::<BuiltBody>(root).expect("body");
        let root_world = *app
            .world()
            .get::<GlobalTransform>(root)
            .expect("root global");

        for socket in [
            symbios_avatar::Socket::Crown,
            symbios_avatar::Socket::Chest,
            symbios_avatar::Socket::LeftHand,
            symbios_avatar::Socket::RightFoot,
        ] {
            let Some(joint) = socket.joint(&body.avatar.rig) else {
                continue;
            };
            let worn = LocalAttachment {
                rkey: String::from("3jzfcijpj2z2a"),
                joint,
                rigged_root: root,
                source: None,
            };
            let claimed = worn
                .rest_frame(&body.avatar, &root_world)
                .expect("the joint is in this rig");
            let actual = *app
                .world()
                .get::<GlobalTransform>(joints[joint])
                .expect("joint global");
            let (claimed, actual) = (claimed.compute_transform(), actual.compute_transform());
            assert!(
                claimed.translation.distance(actual.translation) < 1e-4,
                "{socket:?}: rest frame at {} but the engine posed the joint at {}",
                claimed.translation,
                actual.translation
            );
            assert!(
                claimed.rotation.angle_between(actual.rotation) < 1e-3,
                "{socket:?}: a rest joint is unrotated; the engine gave {:?}",
                actual.rotation
            );
        }
    }

    /// A released world pose converts back to the stored offset through the
    /// rest frame, and doing it through the *animated* joint instead - the
    /// obvious-looking shortcut, and what `resolve_committed_local` would do -
    /// gets a materially different answer. That difference is the bug the
    /// rest frame exists to prevent, so it is asserted rather than implied.
    #[test]
    fn an_offset_round_trips_through_the_rest_frame_but_not_an_animated_one() {
        let avatar = built();
        let joint = symbios_avatar::Socket::LeftHand
            .joint(&avatar.rig)
            .expect("a biped has a left hand");
        let worn = LocalAttachment {
            rkey: String::from("3jzfcijpj2z2a"),
            joint,
            rigged_root: Entity::PLACEHOLDER,
            source: None,
        };
        let root_world = GlobalTransform::from(
            Transform::from_xyz(-3.0, 0.4, 8.0).with_rotation(Quat::from_rotation_y(-0.7)),
        );
        let rest = worn
            .rest_frame(&avatar, &root_world)
            .expect("the joint is in this rig");

        let offset = Transform::from_xyz(0.06, -0.11, 0.03)
            .with_rotation(Quat::from_rotation_x(0.5))
            .with_scale(Vec3::splat(1.25));
        let released = rest.mul_transform(offset);

        let back = released.reparented_to(&rest);
        assert!((back.translation - offset.translation).length() < 1e-5);
        assert!(back.rotation.angle_between(offset.rotation) < 1e-4);
        assert!((back.scale - offset.scale).length() < 1e-5);

        // Mid-swing, the same world pose read against the live joint frame.
        let swung = rest.mul_transform(Transform::from_rotation(Quat::from_rotation_z(0.9)));
        let wrong = released.reparented_to(&swung);
        assert!(
            wrong.translation.distance(offset.translation) > 0.02,
            "an animated-frame commit must not accidentally agree; got {} vs {}",
            wrong.translation,
            offset.translation
        );
    }

    /// The measurement-fit guard (#1089): across seeded bodies the computed
    /// fit scale exists, stays in a wearable range, and actually *varies* -
    /// a fit that answers the same number on every head is an authored
    /// constant wearing a measurement's name. And the scale is not just
    /// computed but applied: the worn transform out of [`placements`]
    /// carries it.
    #[test]
    fn the_fit_scale_tracks_head_sizes_across_seeds() {
        use crate::pds::avatar::wardrobe::engine_default_for_seed;

        // The circlet's own declaration, straight from the registry so this
        // guard moves when the authored band does.
        let fit = crate::catalogue::by_slug("circlet")
            .expect("the circlet is registered")
            .wear_fit()
            .expect("the fit hero declares a fit");
        let band_mm = fit.band_mm();

        let mut scales = Vec::new();
        for seed in [0u64, 1, 2, 5, 7] {
            let avatar = symbios_avatar::Avatar::build_with(
                &engine_default_for_seed(seed),
                &symbios_avatar::AvatarConfig {
                    atlas: 128,
                    ..Default::default()
                },
            )
            .unwrap_or_else(|| panic!("seeded body {seed} builds"));
            let hat = hat_line(&avatar)
                .unwrap_or_else(|| panic!("seed {seed}: a humanoid head measures"));
            let scale = fit_scale(hat.size, band_mm)
                .unwrap_or_else(|| panic!("seed {seed}: a measured head fits"));
            assert!(
                scale.min_element() > 0.5 && scale.max_element() < 2.0,
                "seed {seed}: fit scale {scale} is outside the wearable range \
                 - either the measurement or the authored diameter is off"
            );
            scales.push((seed, scale.y));

            // And placements() applies it: a fitted identity-offset record
            // dresses at exactly that scale, seated on the head's
            // own axis at the hat line - NOT at the generic crown seat,
            // which stands 8-9 cm forward of the head (the render finding
            // that produced `fitted_seat`) - while an unfitted one keeps
            // the authored size at the generic seat.
            let mut fitted =
                AttachmentRecord::new(Generator::default(), symbios_avatar::Socket::Crown);
            fitted.fit_band_mm = band_mm;
            let plain = AttachmentRecord::new(Generator::default(), symbios_avatar::Socket::Crown);
            let outfit = [worn(fitted), worn(plain)];
            let placed = placements(&avatar, None, &outfit);
            assert_eq!(placed.len(), 2);
            assert!(
                (placed[0].1.scale - scale).length() < 1e-5,
                "seed {seed}: worn scale {:?} is not the computed fit {scale}",
                placed[0].1.scale
            );
            let joint = placed[0].0;
            let expected = band_middle(&hat, &avatar) - avatar.rig.joints[joint].position;
            assert!(
                (placed[0].1.translation - expected).length() < 1e-5,
                "seed {seed}: a fitted band seats at {:?}, expected the hat line {expected:?}",
                placed[0].1.translation
            );
            assert_eq!(
                placed[1].1.scale,
                Vec3::ONE,
                "seed {seed}: an unfitted prop must keep its authored size"
            );
            assert!(
                (placed[1].1.translation - placed[0].1.translation).length() > 0.02,
                "seed {seed}: the generic seat and the fitted seat should differ - \
                 if they agree, `fitted_seat` has stopped earning its existence"
            );
        }
        let (min, max) = scales.iter().fold((f32::MAX, f32::MIN), |(lo, hi), s| {
            (lo.min(s.1), hi.max(s.1))
        });
        assert!(
            max / min > 1.05,
            "the fit scale is flat across seeds ({scales:?}) - it is not measuring the head"
        );
    }

    /// The quiet fallbacks: no fit declared, and no measurement to fit to.
    /// Both wear at authored size, neither is an error - a pre-#1089 record
    /// and a creature head must dress exactly as they always did.
    #[test]
    fn the_fit_falls_back_to_authored_size() {
        assert_eq!(fit_scale([0.16, 0.2], 0), None, "no fit declared");
        assert_eq!(fit_scale([f32::NAN, 0.2], 178), None, "no measurable head");
        let snug =
            fit_scale([0.178, 0.178], 178).expect("a measured head and a declared fit scale");
        assert!(
            snug.distance(Vec3::ONE) < 1e-4,
            "a head as wide as the authored band wears it at 1.0, got {snug}"
        );
        let oval = fit_scale([0.089, 0.356], 178).expect("an oval head");
        assert!(
            oval.distance(Vec3::new(0.5, 1.0, 2.0)) < 1e-4,
            "an oval head draws the band out to its own shape, got {oval}"
        );
    }

    /// How far out the outermost drawn thing lies on the line through `at`
    /// along `out`, from `at`: below zero where all of it is behind.
    fn outermost_on_the_line(avatar: &symbios_avatar::Avatar, at: Vec3, out: Vec3) -> Option<f32> {
        // A body's halves meet in the middle, where a line may miss both.
        let at = at + Vec3::X * 0.0004;
        let mut far: Option<f32> = None;
        for drawn in &avatar.meshes {
            let points = &drawn.mesh.positions;
            for face in &drawn.mesh.faces {
                for next in 2..face.len() {
                    let [a, b, c] =
                        [face[0], face[next - 1], face[next]].map(|point| points[point as usize]);
                    let (ab, ac) = (b - a, c - a);
                    let across = out.cross(ac);
                    let steep = ab.dot(across);
                    if steep.abs() < 1e-12 {
                        continue;
                    }
                    let from = at - a;
                    let v = from.dot(across) / steep;
                    let w = out.dot(from.cross(ab)) / steep;
                    if v >= 0.0 && w >= 0.0 && v + w <= 1.0 {
                        let hit = ac.dot(from.cross(ab)) / steep;
                        far = Some(far.map_or(hit, |far| far.max(hit)));
                    }
                }
            }
        }
        far
    }

    #[test]
    fn a_seated_prop_stands_clear_of_the_measured_body() {
        // The whole reason seat() is used over the raw anchor: a chest prop
        // whose default placement is inside the ribcage is invisible, and
        // nobody's first attach should need the gizmo to find.
        for body in 0..9 {
            // The first of them in a wide parka, the last in a poncho.
            let avatar = symbios_avatar::Avatar::build_with(
                &engine_default_for_did(&format!("did:plc:attachment-test-{body}")),
                &symbios_avatar::AvatarConfig {
                    atlas: 64,
                    ..Default::default()
                },
            )
            .expect("a seeded body builds");
            for socket in [
                symbios_avatar::Socket::Chest,
                symbios_avatar::Socket::Back,
                symbios_avatar::Socket::Waist,
            ] {
                let attachment = worn(AttachmentRecord::new(Generator::default(), socket));
                let placed = placements(&avatar, None, std::slice::from_ref(&attachment));
                let (joint, transform, _) = placed.first().expect("wearable");
                let world = avatar.rig.joints[*joint].position + transform.translation;
                // Over what lies straight under it, the skin or the clothes. Not
                // over the nearest point: in the opening of a blazer that is the
                // buttoned edge below, which stands further out than the shirt.
                let out = Vec3::new(world.x, 0.0, world.z).normalize_or_zero();
                let clearance = -outermost_on_the_line(&avatar, world, out)
                    .unwrap_or_else(|| panic!("body {body}: nothing lies under {socket:?}"));
                assert!(
                    (SEAT_MARGIN * 0.25..SEAT_MARGIN * 3.0).contains(&clearance),
                    "body {body}: {socket:?} seated {clearance} m off the body"
                );
            }
        }
    }
}
