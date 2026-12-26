//! Mesoamerican "bring-it-to-life" helpers: small nested particle emitters
//! and spatial-audio patches that the kit's structures hang on signature
//! elements - sacrificial flame and embers on the fire bowls and temple
//! fire, thick copal incense at the shrine, hearth smoke from the adobe
//! hut, a fire crackle, and a slow ritual drum.
//!
//! Particle emitters are returned as positioned [`Generator`] nodes that
//! drop straight into an [`assemble`](super::super::util::assemble) list;
//! counts stay small and well within the particle sanitiser's bounds.
//! Audio patches return a [`SovereignAudioConfig`] for a node's `audio`
//! field.

use bevy_symbios_audio::{
    BiquadLowpass, Connection, Gain, GraphNode, Lfo, LfoShape, NodeId, NodeKind, SineOsc,
};

use crate::catalogue::items::fx::fire::{Blaze, Fire, as_smoke};
use crate::catalogue::items::fx::{FireCrackle, node, patch};
use crate::making::Emitter;
use crate::pds::{
    EmitterShape, Fp, Fp3, Generator, ParticleBlendMode, SovereignAudioConfig, SovereignPuffConfig,
    SovereignTextureConfig,
};

// ---------------------------------------------------------------------------
// Particle emitters
// ---------------------------------------------------------------------------

/// A sacrificial fire - the temple's atop the pyramid or a fire bowl ablaze,
/// `size` times a fire bowl's - `pos` a hand over its embers.
pub(super) fn sacred_flame([x, y, z]: [f32; 3], size: f32, seed: u64) -> Generator {
    Fire::of(Blaze::Campfire, 1.6 * size)
        .on(0.2 * size)
        .at([x, y - 0.06 * size, z], seed)
}

/// A thick white column of copal incense smoke - ritual offering at the
/// shrine, `size` times that one's.
pub(super) fn copal_smoke(pos: [f32; 3], size: f32, seed: u64) -> Generator {
    as_smoke(
        Emitter {
            shape: EmitterShape::Cone {
                half_angle: Fp(0.22),
                height: Fp(0.3),
            },
            rate: 9.0,
            burst: 0,
            max: 70,
            life: (3.0, 5.5),
            speed: (0.3, 0.8),
            gravity: -0.05,
            accel: [0.05, 0.22, 0.0],
            drag: 0.6,
            size: (0.25 * size, 1.3 * size),
            start_color: [0.88, 0.88, 0.86, 0.4],
            end_color: [0.92, 0.92, 0.9, 0.0],
            blend: ParticleBlendMode::Alpha,
            sprite: SovereignTextureConfig::Puff(SovereignPuffConfig {
                seed: (seed ^ 0x00C0_9A10) as u32,
                color_base: Fp3([0.92, 0.92, 0.90]),
                color_shadow: Fp3([0.70, 0.70, 0.68]),
                ..Default::default()
            }),
        }
        .at(pos, seed),
    )
}

/// A lazy grey column of hearth smoke - the adobe hut's cookfire venting.
pub(super) fn hearth_smoke(pos: [f32; 3], seed: u64) -> Generator {
    as_smoke(
        Emitter {
            shape: EmitterShape::Cone {
                half_angle: Fp(0.28),
                height: Fp(0.4),
            },
            rate: 8.0,
            burst: 0,
            max: 70,
            life: (2.5, 5.0),
            speed: (0.4, 1.0),
            gravity: -0.05,
            accel: [0.1, 0.25, 0.0],
            drag: 0.6,
            size: (0.3, 1.4),
            start_color: [0.60, 0.59, 0.56, 0.35],
            end_color: [0.70, 0.69, 0.66, 0.0],
            blend: ParticleBlendMode::Alpha,
            sprite: SovereignTextureConfig::Puff(SovereignPuffConfig {
                seed: (seed ^ 0x0057_0E00) as u32,
                color_base: Fp3([0.66, 0.65, 0.62]),
                color_shadow: Fp3([0.40, 0.39, 0.36]),
                ..Default::default()
            }),
        }
        .at(pos, seed),
    )
}

// ---------------------------------------------------------------------------
// Spatial audio patches
// ---------------------------------------------------------------------------

/// A warm, irregular fire crackle - band-passed noise pulsed by an LFO over
/// a low rumble. The voice of a fire bowl or the temple fire.
pub(super) fn fire_crackle() -> SovereignAudioConfig {
    FireCrackle {
        noise: 0.6,
        pulse_hz: 14.0,
        pulse: 0.485,
        pitch_hz: 1700.0,
        rumble_hz: 72.0,
        rumble: 0.16,
    }
    .patch()
}

/// A deep ritual drum - a low sine struck by a steady LFO pulse,
/// darkened by a lowpass: the heartbeat of the temple.
pub(super) fn ritual_drum() -> SovereignAudioConfig {
    let body = node(
        0,
        NodeKind::Sine(SineOsc {
            freq_hz: 58.0,
            phase_offset: 0.0,
            amplitude: 0.5,
        }),
    );
    // A steady 156 bpm pulse, falling to silence between beats so each one
    // reads as a strike.
    let pulse = node(
        1,
        NodeKind::Lfo(Lfo {
            rate_hz: 2.6,
            shape: LfoShape::Sine,
            depth: 0.506,
            offset: 0.506,
        }),
    );
    let mut vca_in = std::collections::BTreeMap::new();
    vca_in.insert("in".to_string(), vec![Connection::from_node(NodeId(0))]);
    vca_in.insert("gain".to_string(), vec![Connection::from_node(NodeId(1))]);
    let vca = GraphNode {
        id: NodeId(2),
        kind: NodeKind::Gain(Gain { gain: 0.0 }),
        inputs: vca_in,
    };
    let mut lp_in = std::collections::BTreeMap::new();
    lp_in.insert("in".to_string(), vec![Connection::from_node(NodeId(2))]);
    let lp = GraphNode {
        id: NodeId(3),
        kind: NodeKind::BiquadLowpass(BiquadLowpass {
            cutoff_hz: 220.0,
            q: 1.0,
        }),
        inputs: lp_in,
    };
    patch(vec![body, pulse, vca, lp], NodeId(3))
}
