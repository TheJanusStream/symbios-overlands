//! Teleporter pre-targeted at the local user's DID. Built for the
//! "hand a friend a way back to my room" flow: drag this entry onto a
//! peer row in the People window, and the resulting [`ItemOffer`]
//! carries a portal whose `target_did` is already filled with the
//! sender's DID. When the recipient places it, stepping through
//! lands them in the sender's room.
//!
//! This is the only catalogue entry that consumes `local_did` in
//! [`CatalogueEntry::build`] - every other entry ignores the
//! parameter and produces a pure blueprint. The arrival position is
//! the room origin `(0, 0, 0)` so the portal lands somewhere
//! predictable inside the sender's room without depending on a
//! seeded-defaults round-trip.
//!
//! [`ItemOffer`]: crate::protocol::OverlandsMessage::ItemOffer

use crate::catalogue::{CatalogueEntry, StructureRole};
use crate::pds::{Fp3, Generator, GeneratorKind, SovereignAudioConfig};

pub struct MyTeleporter;

impl CatalogueEntry for MyTeleporter {
    fn slug(&self) -> &'static str {
        "my_teleporter"
    }
    fn name(&self) -> &'static str {
        "My Teleporter"
    }
    fn description(&self) -> &'static str {
        "Portal that returns to your own room - gift it so friends can drop by."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Tool
    }
    fn build(&self, local_did: &str) -> Generator {
        let mut g = Generator::from_kind(GeneratorKind::Portal {
            target_did: local_did.to_string(),
            target_pos: Fp3([0.0, 0.0, 0.0]),
            half: Default::default(),
        });
        // Concrete proof-of-concept for #301's per-construct audio
        // pipeline: a gentle low-frequency hum baked from a sine +
        // filter-swept LFO. Mirrored via SovereignAudioConfig so it
        // survives the PDS round-trip; the world-builder bakes and
        // attaches the spatial AudioPlayer at spawn time.
        g.audio = SovereignAudioConfig::from_patch(&teleporter_hum_patch());
        g
    }
}

/// Build a gentle teleporter hum - a quiet sine drone around 110 Hz
/// (low A) with a slow LFO modulating amplitude via a filter sweep.
/// Used by this entry as the
/// concrete proof-of-concept for #301's per-construct audio pipeline.
///
/// Reuses the impact patch's filter-as-amplitude-shaper trick (see
/// `audio_materials` module docstring) because the audio
/// crate has no direct amplitude-multiplier node.
pub fn teleporter_hum_patch() -> bevy_symbios_audio::AudioPatch {
    use bevy_symbios_audio::{
        AudioPatch, BiquadLowpass, Connection, GraphNode, Lfo, LfoShape, NodeGraph, NodeId,
        NodeKind, SineOsc,
    };
    let sine_id = NodeId(0);
    let lfo_id = NodeId(1);
    let filter_id = NodeId(2);

    let sine = GraphNode {
        id: sine_id,
        kind: NodeKind::Sine(SineOsc {
            freq_hz: 110.0,
            phase_offset: 0.0,
            // Slightly below unity so the filter sweep adding LFO
            // modulation doesn't push the output past 1.0 and into
            // clipping territory.
            amplitude: 0.6,
        }),
        inputs: std::collections::BTreeMap::new(),
    };
    let lfo = GraphNode {
        id: lfo_id,
        kind: NodeKind::Lfo(Lfo {
            rate_hz: 0.4,
            shape: LfoShape::Sine,
            // Output sweep [0, 1] for the filter modulation.
            depth: 0.5,
            offset: 0.5,
        }),
        inputs: std::collections::BTreeMap::new(),
    };
    let mut filter_inputs = std::collections::BTreeMap::new();
    filter_inputs.insert("in".to_string(), vec![Connection::from_node(sine_id)]);
    // LFO sweeps the filter cutoff between ~150 Hz and ~650 Hz, so the
    // 110 Hz sine fundamental plus its harmonics breathe in and out.
    filter_inputs.insert(
        "cutoff_hz".to_string(),
        vec![Connection::modulation(lfo_id, 500.0)],
    );
    let filter = GraphNode {
        id: filter_id,
        kind: NodeKind::BiquadLowpass(BiquadLowpass {
            cutoff_hz: 150.0,
            q: 1.5,
        }),
        inputs: filter_inputs,
    };

    AudioPatch {
        seed: 0,
        graph: NodeGraph {
            nodes: vec![sine, lfo, filter],
            output: filter_id,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pds::sanitize_generator;

    #[test]
    fn build_stamps_local_did_into_portal() {
        let mut g = MyTeleporter.build("did:example:alice");
        sanitize_generator(&mut g);
        match &g.kind {
            GeneratorKind::Portal {
                target_did,
                target_pos,
                ..
            } => {
                assert_eq!(target_did, "did:example:alice");
                assert_eq!(*target_pos, Fp3([0.0, 0.0, 0.0]));
            }
            other => panic!("expected Portal, got {other:?}"),
        }
    }

    #[test]
    fn build_with_empty_did_yields_empty_target() {
        // The editor's "+ From Catalogue" submenu seeds the tree
        // without a DID; the empty string round-trips so the user can
        // fill it in by hand later without surprise placeholders.
        let g = MyTeleporter.build("");
        match &g.kind {
            GeneratorKind::Portal { target_did, .. } => assert_eq!(target_did, ""),
            other => panic!("expected Portal, got {other:?}"),
        }
    }
}
