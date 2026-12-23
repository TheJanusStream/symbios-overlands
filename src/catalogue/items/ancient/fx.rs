//! What burns, smokes, steams and runs in the painted town: small particle
//! emitters, counts kept low, and the crackle of a fire.
//!
//! An emitter is a node that stands in its piece's own frame, so it goes
//! straight among the piece's parts. A sound goes on the node it comes from;
//! the world plays it there.

use crate::catalogue::items::fx::{Emitter, FireCrackle};
use crate::pds::{
    EmitterShape, Fp, Fp3, Generator, ParticleBlendMode, SovereignAudioConfig,
    SovereignFlameConfig, SovereignPuffConfig, SovereignSparkConfig, SovereignTextureConfig,
};

/// A low altar flame licking up out of the brazier bowl.
pub(super) fn brazier_flame(pos: [f32; 3], seed: u64) -> Generator {
    flame(pos, 1.0, seed)
}

/// A flame `size` times a brazier's.
pub(super) fn flame(pos: [f32; 3], size: f32, seed: u64) -> Generator {
    Emitter {
        burst: 0,
        shape: EmitterShape::Cone {
            half_angle: Fp(0.3),
            height: Fp(0.25),
        },
        rate: 18.0,
        max: 80,
        life: (0.5, 1.2),
        speed: (0.6 * size, 1.4 * size),
        gravity: -0.1,
        accel: [0.0, 0.3, 0.0],
        drag: 0.3,
        size: (0.32 * size, 0.0),
        start_color: [1.0, 0.72, 0.24, 1.0],
        end_color: [0.80, 0.20, 0.05, 0.0],
        blend: ParticleBlendMode::Additive,
        sprite: SovereignTextureConfig::Flame(SovereignFlameConfig {
            seed: (seed ^ 0x00F1_A3E0) as u32,
            ..Default::default()
        }),
    }
    .at(pos, seed)
}

/// Glowing embers drifting up off the coals into the warm air.
pub(super) fn brazier_embers(pos: [f32; 3], seed: u64) -> Generator {
    Emitter {
        burst: 0,
        shape: EmitterShape::Sphere { radius: Fp(0.22) },
        rate: 5.0,
        max: 44,
        life: (1.0, 2.4),
        speed: (0.5, 1.4),
        gravity: -0.22,
        accel: [0.04, 0.36, 0.0],
        drag: 0.22,
        size: (0.05, 0.0),
        start_color: [1.0, 0.80, 0.38, 1.0],
        end_color: [0.9, 0.30, 0.06, 0.0],
        blend: ParticleBlendMode::Additive,
        sprite: SovereignTextureConfig::Spark(SovereignSparkConfig {
            seed: (seed ^ 0x0E_3BE0) as u32,
            points: 4,
            color_core: Fp3([1.0, 0.95, 0.7]),
            color_tip: Fp3([1.0, 0.5, 0.12]),
            ..Default::default()
        }),
    }
    .at(pos, seed)
}

/// A thin column of smoke or steam, `size` times what a small oven gives,
/// `color` where it leaves.
pub(super) fn wisp(pos: [f32; 3], size: f32, color: [f32; 3], seed: u64) -> Generator {
    let [r, g, b] = color;
    Emitter {
        burst: 0,
        shape: EmitterShape::Cone {
            half_angle: Fp(0.22),
            height: Fp(0.2),
        },
        rate: 6.0,
        max: 40,
        life: (2.5, 4.5),
        speed: (0.3, 0.7),
        gravity: -0.05,
        accel: [0.06, 0.2, 0.0],
        drag: 0.6,
        size: (0.18 * size, 0.9 * size),
        start_color: [r, g, b, 0.30],
        end_color: [r, g, b, 0.0],
        blend: ParticleBlendMode::Alpha,
        sprite: SovereignTextureConfig::Puff(SovereignPuffConfig {
            seed: (seed ^ 0x0057_0E00) as u32,
            color_base: Fp3(color),
            color_shadow: Fp3(color.map(|part| part * 0.7)),
            ..Default::default()
        }),
    }
    .at(pos, seed)
}

/// Smoke's grey and steam's white.
pub(super) const SMOKE: [f32; 3] = [0.62, 0.60, 0.57];
pub(super) const STEAM: [f32; 3] = [0.92, 0.94, 0.95];

/// A warm, irregular fire crackle - band-passed noise pulsed by a slow LFO
/// over a low ember rumble. The voice of the brazier coals.
pub(super) fn fire_crackle() -> SovereignAudioConfig {
    FireCrackle {
        noise: 0.55,
        pulse_hz: 12.0,
        pulse: 0.485,
        pitch_hz: 1600.0,
        rumble_hz: 68.0,
        rumble: 0.16,
    }
    .patch()
}
