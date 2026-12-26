//! Nordic "bring-it-to-life" helpers: small nested particle emitters and
//! spatial-audio patches that the kit's structures hang on signature
//! elements - woodsmoke from the mead hall's roof louver, leaping flame
//! and drifting embers on the signal beacon, a fire crackle on the brazier
//! and a low wind moan over the hall.
//!
//! Particle emitters are returned as [`Generator`] nodes (a
//! `GeneratorKind::ParticleSystem`) positioned in the prop's world frame,
//! so they drop straight into an [`assemble`](super::super::util::assemble)
//! list. Counts stay small (signature, not spectacle) and well within the
//! particle sanitiser's bounds. Audio patches return a
//! [`SovereignAudioConfig`] to assign to a node's `audio` field; the world
//! compiler plays it spatially at that node's position.

use bevy_symbios_audio::{
    BiquadLowpass, Connection, Gain, GraphNode, Lfo, LfoShape, NodeId, NodeKind, WhiteNoise,
};

use crate::catalogue::items::fx::fire::as_smoke;
use crate::catalogue::items::fx::{FireCrackle, node, patch};
use crate::making::Emitter;
use crate::pds::{
    EmitterShape, Fp, Fp3, Generator, ParticleBlendMode, SovereignAudioConfig, SovereignPuffConfig,
    SovereignTextureConfig,
};

// ---------------------------------------------------------------------------
// Particle emitters
// ---------------------------------------------------------------------------

/// A lazy grey-blue column of woodsmoke rising and spreading - the hearth
/// venting through a hall's roof louver or a croft's smoke hole.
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
            start_color: [0.62, 0.63, 0.66, 0.35],
            end_color: [0.72, 0.73, 0.76, 0.0],
            blend: ParticleBlendMode::Alpha,
            sprite: SovereignTextureConfig::Puff(SovereignPuffConfig {
                seed: (seed ^ 0x0057_0E00) as u32,
                color_base: Fp3([0.70, 0.71, 0.74]),
                color_shadow: Fp3([0.42, 0.43, 0.46]),
                ..Default::default()
            }),
        }
        .at(pos, seed),
    )
}

// ---------------------------------------------------------------------------
// Spatial audio patches
// ---------------------------------------------------------------------------

/// A warm, irregular fire crackle - band-passed noise pulsed by a slow LFO
/// over a low ember rumble. The voice of the beacon brazier.
pub(super) fn fire_crackle() -> SovereignAudioConfig {
    FireCrackle {
        noise: 0.6,
        pulse_hz: 13.0,
        pulse: 0.494,
        pitch_hz: 1600.0,
        rumble_hz: 70.0,
        rumble: 0.18,
    }
    .patch()
}

/// A low, hollow wind moan - band-limited noise breathing slowly through a
/// lowpass. The voice of the timbers of the great hall.
pub(super) fn wind_moan() -> SovereignAudioConfig {
    let noise = node(0, NodeKind::WhiteNoise(WhiteNoise { amplitude: 0.5 }));
    let lp = {
        let mut lp_in = std::collections::BTreeMap::new();
        lp_in.insert("in".to_string(), vec![Connection::from_node(NodeId(0))]);
        GraphNode {
            id: NodeId(1),
            kind: NodeKind::BiquadLowpass(BiquadLowpass {
                cutoff_hz: 320.0,
                q: 1.2,
            }),
            inputs: lp_in,
        }
    };
    // Slow swell so the wind rises and falls.
    let lfo = node(
        2,
        NodeKind::Lfo(Lfo {
            rate_hz: 0.25,
            shape: LfoShape::Sine,
            depth: 0.42,
            offset: 0.42,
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
