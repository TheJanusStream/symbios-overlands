//! What moves and sounds in the university town (#972): leaves that come
//! down on the wind before the gate and the town hall, a soft resonant hum in
//! the clock tower, and the calm air of the quad.
//!
//! Particle emitters are returned as [`Generator`] nodes positioned in the
//! prop's own frame, so they go into its list of parts; their counts stay
//! small. Audio patches return a [`SovereignAudioConfig`] for a node's
//! `audio` field, played at that node's place.

use bevy_symbios_audio::{
    BiquadLowpass, Connection, Gain, GraphNode, Lfo, LfoShape, NodeId, NodeKind, SineOsc,
    WhiteNoise,
};

use crate::catalogue::items::fx::{node, patch};
use crate::making::Emitter;
use crate::pds::{
    EmitterShape, Fp3, Generator, ParticleBlendMode, SovereignAudioConfig, SovereignLeafConfig,
    SovereignTextureConfig,
};

// ---------------------------------------------------------------------------
// Particle emitters
// ---------------------------------------------------------------------------

/// Leaves coming down round `pos`, scarlet going over to gold, a dozen in
/// the air at a time.
pub(super) fn leaf_drift(pos: [f32; 3], seed: u64) -> Generator {
    Emitter {
        shape: EmitterShape::Box {
            half_extents: Fp3([3.4, 0.6, 1.6]),
        },
        rate: 2.2,
        burst: 0,
        max: 16,
        life: (4.0, 6.5),
        speed: (0.1, 0.4),
        gravity: 0.03,
        accel: [0.18, -0.10, 0.06],
        drag: 0.6,
        size: (0.15, 0.13),
        start_color: [1.0, 0.95, 0.9, 1.0],
        end_color: [1.0, 0.8, 0.45, 0.0],
        blend: ParticleBlendMode::Alpha,
        sprite: SovereignTextureConfig::Leaf(SovereignLeafConfig {
            color_base: Fp3([0.62, 0.075, 0.022]),
            color_edge: Fp3([0.72, 0.30, 0.040]),
            ..Default::default()
        }),
    }
    .at(pos, seed)
}

// ---------------------------------------------------------------------------
// Spatial audio patches
// ---------------------------------------------------------------------------

/// A soft resonant tower hum - two metallic sine partials under a slow
/// tremolo, the lingering ring of the clock-tower bell mechanism.
pub(super) fn tower_resonance() -> SovereignAudioConfig {
    let low = node(
        0,
        NodeKind::Sine(SineOsc {
            freq_hz: 165.0,
            phase_offset: 0.0,
            amplitude: 0.16,
        }),
    );
    let high = node(
        1,
        NodeKind::Sine(SineOsc {
            freq_hz: 247.5,
            phase_offset: 0.0,
            amplitude: 0.10,
        }),
    );
    let mut mix_in = std::collections::BTreeMap::new();
    mix_in.insert(
        "in".to_string(),
        vec![
            Connection::from_node(NodeId(0)),
            Connection::from_node(NodeId(1)),
        ],
    );
    let mix = GraphNode {
        id: NodeId(2),
        kind: NodeKind::Gain(Gain { gain: 1.0 }),
        inputs: mix_in,
    };
    // Slow tremolo so the ring breathes.
    let lfo = node(
        3,
        NodeKind::Lfo(Lfo {
            rate_hz: 0.4,
            shape: LfoShape::Sine,
            depth: 0.4,
            offset: 0.5,
        }),
    );
    let mut vca_in = std::collections::BTreeMap::new();
    vca_in.insert("in".to_string(), vec![Connection::from_node(NodeId(2))]);
    vca_in.insert("gain".to_string(), vec![Connection::from_node(NodeId(3))]);
    let vca = GraphNode {
        id: NodeId(4),
        kind: NodeKind::Gain(Gain { gain: 0.0 }),
        inputs: vca_in,
    };
    patch(vec![low, high, mix, lfo, vca], NodeId(4))
}

/// A calm airy quad bed - band-limited noise breathing slowly through a
/// lowpass, the quiet of an open campus lawn.
pub(super) fn campus_calm() -> SovereignAudioConfig {
    let noise = node(0, NodeKind::WhiteNoise(WhiteNoise { amplitude: 0.34 }));
    let lp = {
        let mut lp_in = std::collections::BTreeMap::new();
        lp_in.insert("in".to_string(), vec![Connection::from_node(NodeId(0))]);
        GraphNode {
            id: NodeId(1),
            kind: NodeKind::BiquadLowpass(BiquadLowpass {
                cutoff_hz: 480.0,
                q: 1.0,
            }),
            inputs: lp_in,
        }
    };
    let lfo = node(
        2,
        NodeKind::Lfo(Lfo {
            rate_hz: 0.18,
            shape: LfoShape::Sine,
            depth: 0.468,
            offset: 0.468,
        }),
    );
    let mut vca_in = std::collections::BTreeMap::new();
    vca_in.insert("in".to_string(), vec![Connection::from_node(NodeId(1))]);
    vca_in.insert("gain".to_string(), vec![Connection::from_node(NodeId(2))]);
    let vca = GraphNode {
        id: NodeId(3),
        kind: NodeKind::Gain(Gain { gain: 0.0 }),
        inputs: vca_in,
    };
    patch(vec![noise, lp, lfo, vca], NodeId(3))
}
