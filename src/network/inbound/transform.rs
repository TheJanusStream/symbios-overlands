//! `Transform` - a peer's pose sample (#1161).
//!
//! The highest-rate message on the wire by a wide margin, and the only one
//! whose entire validation lives upstream: [`push_sample`](bevy_symbios_multiuser::smoother::TransformBuffer::push_sample)
//! performs the NaN/Inf rejection, the magnitude clamp, the quaternion
//! normalisation and the playout-timestamp anchoring, so the worst a
//! malicious peer achieves here is a silently discarded packet.

use bevy::prelude::*;
use bevy_symbios_multiuser::prelude::PeerId;

use super::{InboundBuffers, PeerParts};

/// Apply one peer's pose sample to its jitter buffer.
///
/// The parameter list is the point (#1161): it is the complete set of state
/// a `Transform` message can reach. A ctx struct carrying every one of the
/// system's seventeen parameters would have been shorter to write and
/// strictly worse to audit.
pub(super) fn handle(
    sender: PeerId,
    position: [f32; 3],
    rotation: [f32; 4],
    peers: &mut Query<PeerParts>,
    bufs: &mut InboundBuffers,
    metrics: &mut crate::diagnostics::MetricsRegistry,
    now: f64,
) {
    // Hand the wire-supplied pose to the upstream jitter buffer.
    // `push_sample` performs every guard the local code used to
    // do inline (NaN / Inf rejection, magnitude clamp via
    // `max_coord_abs`, quaternion normalisation, playout-timestamp
    // anchoring against same-frame bursts and clock-skew drift)
    // so the worst a malicious peer can do is have their packet
    // silently discarded.
    for (entity, peer, _tf, mut buf) in peers.iter_mut() {
        if peer.peer_id == sender {
            let accepted = buf.push_sample(
                Vec3::from_array(position),
                Quat::from_array(rotation),
                now,
                &bufs.smoother_cfg.0,
            );
            // A rejected sample (NaN/Inf or out-of-bounds) is silently
            // discarded by the smoother; count it (E-4).
            if !accepted {
                crate::diagnostics::samplers::transform_rejected(metrics);
                continue;
            }
            // The liveness fact the client already had and never
            // asked for (#1224 f335) - the jitter buffer stops
            // receiving, and nothing read that. Written to
            // `PeerResolve`, never to `RemotePeer`: a per-packet
            // write through a `Mut<RemotePeer>` would raise
            // `Changed<RemotePeer>` continuously.
            if let Ok(mut resolve) = bufs.resolve.get_mut(entity) {
                resolve.last_sample_at = Some(now);
            }
        }
    }
}

/// What a peer's winged body is doing (#1861), as its `Flight` message
/// says: heard `now` onto its body's [`PeerFlight`](crate::player::PeerFlight),
/// which keeps when each word came (#1877) - or taken off for a mode this
/// build does not know, from a newer peer. Only the sender's own body is
/// touched.
pub(super) fn handle_flight(
    sender: PeerId,
    mode: u8,
    now: f64,
    commands: &mut Commands,
    peers: &Query<PeerParts>,
) {
    let mode = crate::player::FlightMode::from_wire(mode);
    for (entity, peer, ..) in peers.iter() {
        if peer.peer_id != sender {
            continue;
        }
        // `try_` and silenced: the peer may leave in the frame its word
        // arrives (#1410).
        match mode {
            Some(mode) => {
                commands
                    .entity(entity)
                    .queue_silenced(move |mut body: EntityWorldMut| match body
                        .get_mut::<crate::player::PeerFlight>(
                    ) {
                        Some(mut flight) => flight.hear(mode, now),
                        None => {
                            body.insert(crate::player::PeerFlight::heard_at(mode, now));
                        }
                    });
            }
            None => {
                commands
                    .entity(entity)
                    .try_remove::<crate::player::PeerFlight>();
            }
        }
    }
}

/// What a peer does to those who live here (#2173), as its `Deed` message says:
/// told to them as the sender's own body's doing, and nobody else's. A wave is
/// the body's own greeting, as a "hello" in the chat is. A muted peer does
/// nothing here, as it says nothing.
pub(super) fn handle_deed(
    sender: PeerId,
    (deed, at): (u8, [f32; 3]),
    peers: &Query<PeerParts>,
    (did, emotes): (
        &mut MessageWriter<crate::life::deeds::Did>,
        &mut MessageWriter<crate::player::emote::EmoteRequest>,
    ),
) {
    use crate::life::deeds::{Deed, Did};
    let Some(deed) = Deed::of_wire(deed) else {
        return;
    };
    let Some((body, ..)) = peers
        .iter()
        .find(|(_, peer, ..)| peer.peer_id == sender && !peer.muted)
    else {
        return;
    };
    if deed == Deed::Wave {
        emotes.write_batch(crate::player::emote::request_for(body, "hello"));
    } else {
        let at = Vec3::from_array(at);
        did.write(Did { deed, by: body, at });
    }
}

/// Mark whether a peer looks out of its own eyes (#1746), as its
/// `FirstPerson` message says: its rig then reads its stride off its travel
/// against its facing (`player::rigged::motion::fill_rigged_drive`). Only the
/// sender's own body is touched, so the worst a peer can claim is a strafe
/// for itself.
pub(super) fn handle_first_person(
    sender: PeerId,
    on: bool,
    commands: &mut Commands,
    peers: &Query<PeerParts>,
) {
    for (entity, peer, ..) in peers.iter() {
        if peer.peer_id != sender {
            continue;
        }
        // `try_`: the peer may leave in the frame its word arrives (#1410).
        if on {
            commands
                .entity(entity)
                .try_insert(crate::player::InFirstPerson);
        } else {
            commands
                .entity(entity)
                .try_remove::<crate::player::InFirstPerson>();
        }
    }
}
