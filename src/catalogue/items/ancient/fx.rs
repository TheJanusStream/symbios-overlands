//! What burns, smokes, steams and runs in the painted town: small particle
//! emitters, counts kept low, and the crackle of a fire.
//!
//! An emitter is a node that stands in its piece's own frame, so it goes
//! straight among the piece's parts. A sound goes on the node it comes from;
//! the world plays it there.

use crate::catalogue::items::fx::FireCrackle;
use crate::catalogue::items::fx::fire::{Blaze, Fire, as_smoke};
use crate::making::Emitter;
use crate::pds::{
    EmitterShape, Fp, Fp3, Generator, ParticleBlendMode, SovereignAudioConfig, SovereignPuffConfig,
    SovereignTextureConfig,
};

/// The fire in a tripod's bowl, `pos` a hand over its coals.
pub(super) fn brazier_flame(pos: [f32; 3], seed: u64) -> Generator {
    fire(pos, 1.05, seed)
}

/// The same under a porch, where smoke would hang in the ceiling. The villa's
/// record is as full as a record may be, and has no room for smoke either.
pub(super) fn porch_flame([x, y, z]: [f32; 3], seed: u64) -> Generator {
    Fire::of(Blaze::Campfire, 1.05)
        .smokeless()
        .at([x, y - 0.03, z], seed)
}

/// A fire leaping `high` metres, `pos` a hand over its coals.
pub(super) fn fire([x, y, z]: [f32; 3], high: f32, seed: u64) -> Generator {
    Fire::of(Blaze::Campfire, high).at([x, y - 0.03, z], seed)
}

/// The great fire of a lighthouse, the top of its coals at `pos`.
pub(super) fn beacon(pos: [f32; 3], seed: u64) -> Generator {
    Fire::of(Blaze::Bonfire, 2.8).on(0.10).at(pos, seed)
}

/// A thin column of smoke or steam, `size` times what a small oven gives,
/// `color` where it leaves.
pub(super) fn wisp(pos: [f32; 3], size: f32, color: [f32; 3], seed: u64) -> Generator {
    let [r, g, b] = color;
    as_smoke(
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
        .at(pos, seed),
    )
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
