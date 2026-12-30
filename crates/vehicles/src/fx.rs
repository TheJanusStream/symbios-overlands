//! Build-side avatar FX - turns an [`AvatarFx`] spec into the actual
//! `ParticleSystem` aura node and the spatial-audio voice, then hangs them
//! on a built avatar.
//!
//! The *selection* (which aura / voice, how dense) is the seeded
//! [`AvatarFx`] deriver; this module owns only the geometry/synth recipes,
//! reusing the shared catalogue FX toolkit (`catalogue::items::fx`)
//! so the avatar's steam/neon/ember emitters are built the exact same way
//! as the catalogue structures' signature FX. Emitter populations are kept
//! small (signature, not spectacle) and inside the particle sanitiser's
//! bounds so a built avatar round-trips [`crate::pds::sanitize_avatar_visuals`]
//! unchanged.

use std::collections::BTreeMap;

use bevy_symbios_audio::{
    AudioPatch, BiquadBandpass, BiquadHighpass, BiquadLowpass, BrownNoise, Connection, Gain,
    GraphNode, Lfo, LfoShape, NodeGraph, NodeId, NodeKind, PinkNoise, SawtoothOsc, SineOsc,
    SquareOsc, WhiteNoise,
};

use crate::making::Emitter;
use crate::pds::generator::{Generator, GeneratorKind};
use crate::pds::texture::{
    SovereignPuffConfig, SovereignSoftDiscConfig, SovereignSparkConfig, SovereignTextureConfig,
};
use crate::pds::types::{Fp, Fp3};
use crate::pds::{EmitterShape, ParticleBlendMode, SovereignAudioConfig};
use crate::seeded::{AvatarFx, AvatarSeed, AvatarVoice, ChassisFamily, ParticleAura};

use super::Propulsion;

/// Hang the FX on a freshly-built avatar root: push the aura emitter as a
/// child at `mount` (in the root's local frame) and set the body voice on
/// the root's `audio`. A no-op for `ParticleAura::None` / `AvatarVoice::None`.
///
/// `accent` is the avatar's primary accent - decorative auras (neon /
/// arcane motes) glow in it so the FX belongs to the avatar's palette.
pub(super) fn attach(
    root: &mut Generator,
    fx: &AvatarFx,
    mount: [f32; 3],
    accent: [f32; 3],
    family: ChassisFamily,
    seed: AvatarSeed,
) {
    if let Some(emitter) = aura_emitter(fx.aura, mount, accent, family, fx.intensity, seed) {
        root.children.push(emitter);
    }
    if let Some(audio) = voice_config(fx.voice, family, seed) {
        root.audio = audio;
    }
}

/// The fraction of the craft's own velocity a motion aura's particles inherit
/// at spawn, so the plume streams aft under way and just puffs at rest. `0`
/// for a static aura (a humanoid's motes hang around the figure) or a
/// non-vehicle. Runtime rate-coupling then thickens any `> 0` emitter with
/// speed - see `world_builder::particles`. Kept inside the particle
/// sanitiser's `[0, 2]` `inherit_velocity` band so the record round-trips
/// unchanged.
fn motion_inherit(aura: ParticleAura, is_vehicle: bool) -> f32 {
    match aura {
        // The chassis floors are always motion FX (only vehicles carry them).
        ParticleAura::Wake => 0.85,
        ParticleAura::Exhaust => 0.7,
        ParticleAura::Vent => 0.5,
        // A vehicle's steam / embers vent from working gear and trail aft too;
        // on a humanoid they hang around the figure.
        ParticleAura::Steam | ParticleAura::Embers if is_vehicle => 0.6,
        _ => 0.0,
    }
}

/// Set an already-built emitter node's `inherit_velocity` (no-op if the node
/// somehow isn't a `ParticleSystem`). [`Emitter::at`] hardcodes `0.0`, so a
/// motion aura patches it here rather than widening the shared catalogue
/// [`Emitter`] with a field every non-avatar call site would have to zero.
fn set_inherit_velocity(g: &mut Generator, inherit: f32) {
    if let GeneratorKind::ParticleSystem(p) = &mut g.kind {
        p.inherit_velocity = Fp(inherit);
    }
}

/// Grow an emitter's particle sprites by the visual root's uniform scale
/// (#1361), so a craft built at airship class puffs steam to match.
///
/// Everything else about the plume already rides that scale, because the
/// emitter node hangs under the scaled root and `world_builder::particles`
/// pushes both the emission volume and each particle's launch velocity through
/// the emitter's affine. The sprite is the exception: a particle spawns into
/// WORLD space ([`SimulationSpace::World`](crate::pds::generator::SimulationSpace),
/// so it is never parented to the
/// emitter) with its transform scale set straight from `start_size`. Left
/// alone, a funnel twice the size would vent the same small puffs.
///
/// Build the aura emitter for `aura`, or `None` for [`ParticleAura::None`].
/// `intensity` scales the emit rate + population; `accent` colours the
/// decorative auras; `family` picks the chassis-signature recipes (wake /
/// vent / exhaust) and aims the steam / embers aft on a surface craft instead
/// of letting them chimney straight up.
fn aura_emitter(
    aura: ParticleAura,
    pos: [f32; 3],
    accent: [f32; 3],
    family: ChassisFamily,
    intensity: f32,
    seed: AvatarSeed,
) -> Option<Generator> {
    let rate = |base: f32| base * intensity;
    let pop = |base: u32| ((base as f32 * intensity) as u32).min(120);
    let is_vehicle = !family.is_rigged();
    let emitter = match aura {
        ParticleAura::None => return None,
        // Pale steam / exhaust. On a surface craft it vents from working gear
        // and streams aft (near-neutral buoyancy + velocity inheritance)
        // rather than rising like a chimney; on a humanoid it plumes upward.
        ParticleAura::Steam => Emitter {
            shape: EmitterShape::Cone {
                half_angle: Fp(0.3),
                height: Fp(0.3),
            },
            rate: rate(6.0),
            burst: 0,
            max: pop(48),
            life: (1.6, 3.2),
            speed: (0.3, 0.8),
            gravity: if is_vehicle { 0.05 } else { -0.04 },
            accel: if is_vehicle {
                [0.0, 0.05, 0.0]
            } else {
                [0.0, 0.2, 0.0]
            },
            drag: 0.6,
            size: (0.18, 0.7),
            start_color: [0.72, 0.74, 0.76, 0.28],
            end_color: [0.82, 0.84, 0.86, 0.0],
            blend: ParticleBlendMode::Alpha,
            sprite: SovereignTextureConfig::Puff(SovereignPuffConfig {
                seed: (seed.shape() ^ 0x0057_EA00) as u32,
                color_base: Fp3([0.80, 0.82, 0.85]),
                color_shadow: Fp3([0.55, 0.57, 0.60]),
                ..Default::default()
            }),
        },
        // Faint rising neon motes in the accent colour.
        ParticleAura::NeonHaze => Emitter {
            shape: EmitterShape::Box {
                half_extents: Fp3([0.4, 0.5, 0.4]),
            },
            rate: rate(7.0),
            burst: 0,
            max: pop(44),
            life: (1.8, 3.6),
            speed: (0.1, 0.4),
            gravity: -0.02,
            accel: [0.0, 0.12, 0.0],
            drag: 0.5,
            size: (0.06, 0.0),
            start_color: [accent[0], accent[1], accent[2], 0.9],
            end_color: [accent[0], accent[1], accent[2], 0.0],
            blend: ParticleBlendMode::Additive,
            sprite: SovereignTextureConfig::SoftDisc(SovereignSoftDiscConfig {
                seed: (seed.shape() ^ 0x0E0E_4A2E) as u32,
                color_core: Fp3(accent),
                color_halo: Fp3(accent),
                ..Default::default()
            }),
        },
        // Slow drifting arcane / biolume motes - bigger, softer than neon.
        ParticleAura::ArcaneMotes => Emitter {
            shape: EmitterShape::Box {
                half_extents: Fp3([0.5, 0.6, 0.5]),
            },
            rate: rate(5.0),
            burst: 0,
            max: pop(40),
            life: (2.5, 5.0),
            speed: (0.05, 0.25),
            gravity: -0.015,
            accel: [0.0, 0.08, 0.0],
            drag: 0.6,
            size: (0.09, 0.03),
            start_color: [accent[0], accent[1], accent[2], 0.85],
            end_color: [accent[0], accent[1], accent[2], 0.0],
            blend: ParticleBlendMode::Additive,
            sprite: SovereignTextureConfig::SoftDisc(SovereignSoftDiscConfig {
                seed: (seed.shape() ^ 0x00A2_C0DE) as u32,
                color_core: Fp3(accent),
                color_halo: Fp3(accent),
                ..Default::default()
            }),
        },
        // A bright downward jet wash beneath the craft.
        ParticleAura::Thruster => Emitter {
            shape: EmitterShape::Sphere { radius: Fp(0.12) },
            rate: rate(14.0),
            burst: 0,
            max: pop(60),
            life: (0.4, 0.9),
            speed: (0.4, 1.0),
            gravity: 0.8,
            accel: [0.0, -0.6, 0.0],
            drag: 0.2,
            size: (0.14, 0.0),
            start_color: [0.7, 0.85, 1.0, 0.9],
            end_color: [0.2, 0.4, 0.9, 0.0],
            blend: ParticleBlendMode::Additive,
            sprite: SovereignTextureConfig::SoftDisc(SovereignSoftDiscConfig {
                seed: (seed.shape() ^ 0x0741_05E7) as u32,
                color_core: Fp3([0.85, 0.92, 1.0]),
                color_halo: Fp3([0.35, 0.55, 1.0]),
                ..Default::default()
            }),
        },
        // Warm upward embers arcing back down - scorched / frontier gear.
        ParticleAura::Embers => Emitter {
            shape: EmitterShape::Sphere { radius: Fp(0.1) },
            rate: rate(5.0),
            burst: 0,
            max: pop(40),
            life: (0.8, 1.8),
            speed: (0.6, 1.4),
            gravity: 0.4,
            accel: [0.0, 0.0, 0.0],
            drag: 0.25,
            size: (0.05, 0.0),
            start_color: [1.0, 0.78, 0.34, 1.0],
            end_color: [0.8, 0.22, 0.06, 0.0],
            blend: ParticleBlendMode::Additive,
            sprite: SovereignTextureConfig::Spark(SovereignSparkConfig {
                seed: (seed.shape() ^ 0x00E3_B005) as u32,
                points: 4,
                color_core: Fp3([1.0, 0.95, 0.7]),
                color_tip: Fp3([1.0, 0.5, 0.12]),
                ..Default::default()
            }),
        },
        // Boat chassis floor: a low, spreading whitewater wake-mist off the
        // stern. Non-glowing (it's water), it drifts down and back and thins
        // fast; velocity inheritance streams it into a proper trailing wake.
        ParticleAura::Wake => Emitter {
            shape: EmitterShape::Cone {
                half_angle: Fp(0.7),
                height: Fp(0.12),
            },
            rate: rate(6.0),
            burst: 0,
            max: pop(46),
            life: (0.7, 1.6),
            speed: (0.25, 0.7),
            gravity: 0.35,
            accel: [0.0, 0.0, 0.0],
            drag: 0.5,
            size: (0.12, 0.5),
            start_color: [0.86, 0.9, 0.94, 0.5],
            end_color: [0.94, 0.96, 0.98, 0.0],
            blend: ParticleBlendMode::Alpha,
            sprite: SovereignTextureConfig::Puff(SovereignPuffConfig {
                seed: (seed.shape() ^ 0x00A7_E600) as u32,
                color_base: Fp3([0.92, 0.95, 0.98]),
                color_shadow: Fp3([0.66, 0.72, 0.8]),
                ..Default::default()
            }),
        },
        // Airship chassis floor: a soft pale vapour puff venting under her
        // keel, drifting gently down and thinning.
        ParticleAura::Vent => Emitter {
            shape: EmitterShape::Cone {
                half_angle: Fp(0.45),
                height: Fp(0.14),
            },
            rate: rate(4.5),
            burst: 0,
            max: pop(38),
            life: (1.2, 2.6),
            speed: (0.12, 0.4),
            gravity: 0.12,
            accel: [0.0, -0.05, 0.0],
            drag: 0.55,
            size: (0.14, 0.55),
            start_color: [0.78, 0.8, 0.83, 0.34],
            end_color: [0.85, 0.87, 0.9, 0.0],
            blend: ParticleBlendMode::Alpha,
            sprite: SovereignTextureConfig::Puff(SovereignPuffConfig {
                seed: (seed.shape() ^ 0x0056_E070) as u32,
                color_base: Fp3([0.82, 0.84, 0.87]),
                color_shadow: Fp3([0.56, 0.58, 0.62]),
                ..Default::default()
            }),
        },
        // Skiff chassis floor: a thin grey-brown exhaust wisp off the
        // tailpipe, small and short-lived; the wake of a healthy engine, not
        // a smoke-belching wreck.
        ParticleAura::Exhaust => Emitter {
            shape: EmitterShape::Cone {
                half_angle: Fp(0.28),
                height: Fp(0.12),
            },
            rate: rate(4.0),
            burst: 0,
            max: pop(30),
            life: (0.8, 1.8),
            speed: (0.2, 0.5),
            gravity: -0.01,
            accel: [0.0, 0.03, 0.0],
            drag: 0.5,
            size: (0.07, 0.28),
            start_color: [0.4, 0.4, 0.42, 0.34],
            end_color: [0.55, 0.55, 0.57, 0.0],
            blend: ParticleBlendMode::Alpha,
            sprite: SovereignTextureConfig::Puff(SovereignPuffConfig {
                seed: (seed.shape() ^ 0x00E8_0A57) as u32,
                color_base: Fp3([0.48, 0.47, 0.46]),
                color_shadow: Fp3([0.28, 0.27, 0.26]),
                ..Default::default()
            }),
        },
    };
    let mut node = emitter.at(pos, seed.shape());
    // Motion auras inherit a fraction of the craft's velocity so the plume
    // streams aft under way (and the runtime thickens it with speed).
    let inherit = motion_inherit(aura, is_vehicle);
    if inherit > 0.0 {
        set_inherit_velocity(&mut node, inherit);
    }
    Some(node)
}

// ---------------------------------------------------------------------------
// Spatial-audio voices (#796, #1383, #1385)
//
// The three vehicle families no longer share one fixed 55 Hz drone, and a
// luminous style no longer *replaces* the drive (a cyberpunk skiff used to
// buzz like a sign with no machine underneath). Each craft speaks with its own
// DRIVE - an airship's rotor thump, a car's detuned putter, a dune buggy's
// air-cooled clatter and a cyclecar's electric whine, a motor boat's water-washed rumble and a steam tug's
// chuff, for a boat under sail no engine at all, only the wash along her hull
// and the wind in her rig, and under a junk's battened sails the same with
// her bamboo battens creaking over it, for a poled scow the lap of water and
// her sweep's creak, and for a horseless wagon the roll of iron tyres and a
// timber creak - and on a luminous *vehicle* that drive is mixed in UNDER the neon /
// arcane voice at low gain instead of being dropped. Which drive a boat or a
// skiff has is asked of the craft that is DRAWN (`boats::propulsion`,
// `skiffs::propulsion`), never of the type a seed picked, so the voice is
// right before every type is built.
//
// A voice is a construct patch: baked to ONE second and looped whole
// (`sound_bake::CONSTRUCT_PATCH_SECS`). So every pitch and
// every modulation rate here is a whole number of hertz, through [`hz`], or
// the loop seam steps once a second (#1385). Pitches are detuned a few
// percent per avatar and rounded after the detune, so the low voices keep
// three to five distinct pitches over the buckets and the high ones all
// seven; a modulator's rate rounds back to its own. The buckets also bound
// the number of distinct bakes. Patch construction is pure data (no
// `std::time`), so it is wasm-safe.
// ---------------------------------------------------------------------------

/// Build the spatial-audio voice config for `voice` on `family`, seeded by
/// `seed`, or `None` for [`AvatarVoice::None`].
fn voice_config(
    voice: AvatarVoice,
    family: ChassisFamily,
    seed: AvatarSeed,
) -> Option<SovereignAudioConfig> {
    voice_patch(voice, family, seed).map(|p| SovereignAudioConfig::from_patch(&p))
}

/// The raw [`AudioPatch`] for a voice on the craft `seed` draws. Split from
/// [`voice_config`] so tests can bake it.
fn voice_patch(
    voice: AvatarVoice,
    family: ChassisFamily,
    seed: impl Into<AvatarSeed>,
) -> Option<AudioPatch> {
    let seed = seed.into();
    driven_voice_patch(voice, family, drive_of(family, seed), detune_bucket(seed))
}

/// How the avatar for `seed` on `family` is driven. Every vehicle answers
/// for the craft it is DRAWN as (#1383, #1377, #1614, #1617, #1657) - the
/// Zeppelin's engine cars are an engine, as every old airship's rotors were;
/// a rigged body has none.
pub(super) fn drive_of(family: ChassisFamily, seed: impl Into<AvatarSeed>) -> Propulsion {
    let seed = seed.into();
    match family {
        ChassisFamily::Boat => super::boats::propulsion(seed),
        ChassisFamily::Skiff => super::skiffs::propulsion(seed),
        ChassisFamily::Helicopter => super::helicopters::propulsion(seed),
        ChassisFamily::Airplane => super::airplanes::propulsion(seed),
        ChassisFamily::Airship => super::airships::propulsion(seed),
        ChassisFamily::Humanoid
        | ChassisFamily::Beast
        | ChassisFamily::Winged
        | ChassisFamily::Dinosaur
        | ChassisFamily::Bug => Propulsion::Engine,
    }
}

/// The aura a craft driven by `drive` actually trails (#1377).
///
/// The aura is PICKED in `overlands_worlds`, by style and chassis family, and
/// that layer cannot see the drawn craft - so it floors every skiff to an
/// exhaust. A rolling wagon has no pipe and no boiler: its exhaust floor and
/// a Steampunk style's steam are both dropped here, where the drive is known.
/// Embers and motes stay - a lantern sparks, and a flourish is a flourish.
/// A poled scow keeps her steam (#1373): her stove steams, and the stovepipe
/// through her deckhouse roof is where it leaves.
///
/// A boiler always smokes (#1370, owner decision 2): a craft under steam
/// trails steam from her funnel where her style only picked the family's
/// wake floor - a ModernCity tug - and the steam and embers the boiler
/// themes pick stand, since both leave the same funnel mouth. A steam
/// dirigible's boiler smokes over her own family's floor the same way
/// (#1659): a GothicHorror one trails steam from her funnel, not the vent
/// puff under her keel.
///
/// An air-cooled engine has no radiator to steam (#1374, owner decision 5):
/// a Roadside dune buggy's picked steam is drawn as the exhaust wisp from
/// her stinger's mouth, at her own intensity, and a frontier buggy's embers
/// leave the same mouth. An airplane's engine is an air-cooled flat four too
/// (#1617): her picked steam is the wisp from the stack under her cowl. And
/// so is the trainer's flat six (#1621): hers leaves the stack under her
/// engine.
///
/// An electric motor has neither a pipe nor a boiler (#1376, owner decision
/// 6): a cyclecar drops her exhaust floor and any steam as a rolling wagon
/// does - no wisp behind a Solarpunk pod or a campus runabout - and her neon
/// haze stands, a flourish over her roof.
///
/// A DIESEL folds nothing at all (#1375, owner decision I), and that is worth
/// saying because the buggy's arm above looks like a precedent for one: a
/// diesel has a radiator, so unlike an air-cooled flat four there is nothing
/// to justify folding an IndustrialPark armoured car's steam away - a white
/// plume off a heavy diesel's pipe is what that theme's steam already looks
/// like - and a PostApoc raider's straight pipe throwing embers is a gift.
/// All three of her auras leave the one drawn pipe.
///
/// So does the air racer's electric airscrew (#1629): an electric motor,
/// with neither a pipe nor a boiler, whatever it turns.
///
/// A SERVO drops both, as a rolling wagon and an electric pod do (#1378,
/// owner decision K): six wheel motors have no pipe and no boiler. It is
/// what leaves her 25 SpaceOutpost seeds carrying no emitter at all - that
/// theme's Thruster floors to Exhaust on a skiff, and this drops it - while
/// the two alien themes' flourishes stand and hover over her deck.
pub(super) fn drawn_aura(aura: ParticleAura, drive: Propulsion) -> ParticleAura {
    match (aura, drive) {
        (
            ParticleAura::Exhaust | ParticleAura::Steam,
            Propulsion::Rolling
            | Propulsion::Electric
            | Propulsion::Servo
            | Propulsion::ElectricProp,
        ) => ParticleAura::None,
        (ParticleAura::Wake | ParticleAura::Vent, Propulsion::Steam) => ParticleAura::Steam,
        (
            ParticleAura::Steam,
            Propulsion::AirCooled
            | Propulsion::Propeller
            | Propulsion::PistonRotor
            | Propulsion::Radial
            | Propulsion::TwinRadial,
        ) => ParticleAura::Exhaust,
        (aura, _) => aura,
    }
}

/// The voice for an explicit drive and detune bucket: the family's drive, or
/// a luminous voice (with the drive mixed in underneath at low gain on a
/// *vehicle*, pure on a humanoid). Split from [`voice_patch`] so the tests
/// reach an engine boat before any boat type with an engine is drawn.
fn driven_voice_patch(
    voice: AvatarVoice,
    family: ChassisFamily,
    drive: Propulsion,
    bucket: u32,
) -> Option<AudioPatch> {
    let is_vehicle = !family.is_rigged();
    let detune = detune_factor(bucket);
    let mut g = GraphBuilder::new();
    let out = match voice {
        AvatarVoice::None => return None,
        AvatarVoice::Drive => family_drive(&mut g, family, drive, detune),
        AvatarVoice::NeonBuzz => {
            let lum = neon_buzz(&mut g, detune);
            mix_drive_under(&mut g, lum, family, drive, detune, is_vehicle)
        }
        AvatarVoice::ArcaneShimmer => {
            let lum = arcane_shimmer(&mut g, detune);
            mix_drive_under(&mut g, lum, family, drive, detune, is_vehicle)
        }
    };
    Some(g.into_patch(out, bucket))
}

/// What the seeded avatar for `seed` sounds like, in words (#1383) - the
/// render tool's `--outfit` line, so a survey can find a seed by its voice.
pub(super) fn voice_label(seed: impl Into<AvatarSeed>) -> String {
    let seed = seed.into();
    let family = seed.character.chassis;
    if family.is_rigged() {
        // A rigged family returns before any FX is attached.
        return "silent (a rigged body carries no seeded voice)".to_string();
    }
    let voice = AvatarFx::for_character(&seed.character).voice;
    let drive = drive_of(family, seed);
    let under = match (drive, family) {
        (Propulsion::Sail, ChassisFamily::Airship) => "air rush and wind",
        (Propulsion::Sail, _) => "wash and rig wind",
        (Propulsion::Engine, ChassisFamily::Boat) => "boat engine hum",
        (Propulsion::Engine, ChassisFamily::Airship | ChassisFamily::Helicopter) => "rotor thump",
        (
            Propulsion::Engine,
            ChassisFamily::Skiff
            | ChassisFamily::Humanoid
            | ChassisFamily::Beast
            | ChassisFamily::Winged
            | ChassisFamily::Dinosaur
            | ChassisFamily::Bug,
        ) => "putter",
        (Propulsion::Rolling, _) => "roll and creak",
        (Propulsion::Poled, _) => "lap and sweep creak",
        (Propulsion::Steam, _) => "chuff and thump",
        (Propulsion::AirCooled, _) => "air-cooled clatter",
        (Propulsion::Electric, _) => "motor whine",
        (Propulsion::Battened, _) => "batten creak",
        (Propulsion::Diesel, _) => "diesel rumble",
        (Propulsion::Servo, _) => "gear whirr",
        (Propulsion::Turbine, _) => "rotor chop and turbine whine",
        (Propulsion::PistonRotor, _) => "flat-six drone and rotor slap",
        (Propulsion::Radial, _) => "radial drone and airscrew thrum",
        (Propulsion::TwinRadial, _) => "twin radials beating and airscrews' thrum",
        (Propulsion::CoaxialTurbine, _) => "two rotors' double chop and turbine whine",
        (Propulsion::ElectricProp, _) => "racing motor whine and airscrew thrum",
        // No seed puts an engine under an airplane - hers is a propeller -
        // but a fixed-wing's engine turns one, so that is what is heard.
        (Propulsion::Propeller, _) | (Propulsion::Engine, ChassisFamily::Airplane) => {
            "flat-four drone and airscrew thrum"
        }
    };
    let bucket = detune_bucket(seed);
    match voice {
        AvatarVoice::None => "silent".to_string(),
        AvatarVoice::Drive => format!(
            "{}, {} ({under}), detune bucket {bucket}",
            voice.label(),
            drive.label()
        ),
        AvatarVoice::NeonBuzz | AvatarVoice::ArcaneShimmer => format!(
            "{} over the {under} ({}), detune bucket {bucket}",
            voice.label(),
            drive.label()
        ),
    }
}

/// Number of detune buckets - small so a family's drive bakes into at most
/// this many distinct patches (bounded audio-cache footprint) while still
/// spreading avatars across audibly different pitches.
const DETUNE_BUCKETS: u32 = 7;

/// A stable per-avatar detune bucket in `0..DETUNE_BUCKETS`.
fn detune_bucket(seed: impl Into<AvatarSeed>) -> u32 {
    ((seed.into().shape() ^ 0xEA57_1CE5_1DE0_0001) % DETUNE_BUCKETS as u64) as u32
}

/// The pitch multiplier for a bucket: ±3 % across the buckets, centred on 1.0.
fn detune_factor(bucket: u32) -> f32 {
    let centred = bucket as f32 - (DETUNE_BUCKETS - 1) as f32 * 0.5;
    1.0 + centred / ((DETUNE_BUCKETS - 1) as f32 * 0.5) * 0.03
}

/// A pitch or a rate, detuned and then rounded to a whole number of hertz,
/// so it closes the one-second loop it is baked into (#1385). Every voice
/// reaches its oscillators and modulators through this, and the rounding
/// comes AFTER the detune: 40 Hz x 0.97 is 38.8, which stepped at the seam.
fn hz(base: f32, detune: f32) -> f32 {
    (base * detune).round()
}

/// The drive sub-voice for a family (a vehicle always has one; a humanoid
/// never reaches this via `Drive`, but maps to the skiff putter as a harmless
/// default). A sailing craft has no engine note, whatever her family.
fn family_drive(
    g: &mut GraphBuilder,
    family: ChassisFamily,
    drive: Propulsion,
    detune: f32,
) -> NodeId {
    match (drive, family) {
        (Propulsion::Sail, _) => under_sail(g),
        (Propulsion::Engine, ChassisFamily::Boat) => boat_hum(g, detune),
        // No seed puts an engine under a helicopter - hers is a turbine -
        // but a rotorcraft's engine is the airship's rotor, so the walk over
        // every drive on every chassis hears a rotor there too.
        (Propulsion::Engine, ChassisFamily::Airship | ChassisFamily::Helicopter) => {
            airship_rotor(g, detune)
        }
        (
            Propulsion::Engine,
            ChassisFamily::Skiff
            | ChassisFamily::Humanoid
            | ChassisFamily::Beast
            | ChassisFamily::Winged
            | ChassisFamily::Dinosaur
            | ChassisFamily::Bug,
        ) => skiff_putter(g, detune),
        (Propulsion::Rolling, _) => wagon_roll(g),
        (Propulsion::Poled, _) => scow_lap(g),
        (Propulsion::Steam, _) => tug_chuff(g, detune),
        (Propulsion::AirCooled, _) => buggy_clatter(g, detune),
        (Propulsion::Electric, _) => motor_whine(g, detune),
        (Propulsion::Battened, _) => batten_creak(g),
        (Propulsion::Diesel, _) => diesel_rumble(g, detune),
        (Propulsion::Servo, _) => gear_whirr(g, detune),
        (Propulsion::Turbine, _) => turbine_chop(g, detune),
        (Propulsion::PistonRotor, _) => piston_chop(g, detune),
        (Propulsion::Radial, _) => radial_drone(g, detune),
        (Propulsion::TwinRadial, _) => twin_radial_drone(g, detune),
        (Propulsion::CoaxialTurbine, _) => coaxial_chop(g, detune),
        (Propulsion::ElectricProp, _) => racing_whine(g, detune),
        // As in `voice_label`: an engine under an airplane turns a
        // propeller, so the walk over every drive on every chassis hears one.
        (Propulsion::Propeller, _) | (Propulsion::Engine, ChassisFamily::Airplane) => {
            propeller_drone(g, detune)
        }
    }
}

/// Sum `luminous` with the family's drive at low gain when `is_vehicle`, else
/// return the luminous voice alone.
fn mix_drive_under(
    g: &mut GraphBuilder,
    luminous: NodeId,
    family: ChassisFamily,
    drive: Propulsion,
    detune: f32,
    is_vehicle: bool,
) -> NodeId {
    if !is_vehicle {
        return luminous;
    }
    let under = family_drive(g, family, drive, detune);
    // The craft sits quietly under the luminous voice - present, not
    // dominant. A `Gain` with several `"in"` connections sums them.
    let quiet = g.sink(NodeKind::Gain(Gain { gain: 0.14 }), &[under]);
    g.sink(NodeKind::Gain(Gain { gain: 1.0 }), &[luminous, quiet])
}

/// A boat under sail (#1383, owner decision C1; the owner's ear picked the
/// steady candidate): no engine and no tone, only the wash along her hull -
/// band-passed noise, softened - and a thin wind in the rig - pink noise
/// high-passed and banded up where rigging sings. Nothing in it oscillates,
/// so there is no pitch to detune and nothing to close at the loop seam; the
/// detune bucket still seeds the noise, so seven textures remain. RMS about
/// 0.11, near the skiff putter's.
fn under_sail(g: &mut GraphBuilder) -> NodeId {
    let noise = g.src(NodeKind::WhiteNoise(WhiteNoise { amplitude: 0.5 }));
    let band = g.sink(
        NodeKind::BiquadBandpass(BiquadBandpass {
            center_hz: 480.0,
            q: 0.8,
        }),
        &[noise],
    );
    let wash = g.sink(NodeKind::Gain(Gain { gain: 0.62 }), &[band]);
    let wash = g.sink(
        NodeKind::BiquadLowpass(BiquadLowpass {
            cutoff_hz: 700.0,
            q: 0.7,
        }),
        &[wash],
    );
    let air = g.src(NodeKind::PinkNoise(PinkNoise { amplitude: 0.5 }));
    let high = g.sink(
        NodeKind::BiquadHighpass(BiquadHighpass {
            cutoff_hz: 900.0,
            q: 0.7,
        }),
        &[air],
    );
    let rig = g.sink(
        NodeKind::BiquadBandpass(BiquadBandpass {
            center_hz: 1600.0,
            q: 1.2,
        }),
        &[high],
    );
    let wind = g.sink(NodeKind::Gain(Gain { gain: 0.30 }), &[rig]);
    g.sink(NodeKind::Gain(Gain { gain: 3.0 }), &[wash, wind])
}

/// A junk under battened sail (#1371; the owner's ear picked candidate j1
/// of the phase-1 bakes): the sail she has - [`under_sail`], node for node -
/// and the wood that makes her a junk, a dry bamboo creak over it: noise
/// banded narrow at 760 Hz, swelling once a second on a rising saw and let go
/// at the seam, the wagon's and the scow's creak (#1377, #1373) higher and
/// narrower. No oscillator, so the sailing no-tone rule holds for her unchanged
/// and there is nothing to detune; the bucket still seeds the noise. The
/// saw's rate is whole hertz and its offset equals its depth (#1385,
/// #1348). RMS about 0.10, a hair under the sail's own. Its noise seam is
/// the sail's, #1387's.
fn batten_creak(g: &mut GraphBuilder) -> NodeId {
    let sail = under_sail(g);
    let bamboo = g.src(NodeKind::WhiteNoise(WhiteNoise { amplitude: 0.5 }));
    let bamboo = g.sink(
        NodeKind::BiquadBandpass(BiquadBandpass {
            center_hz: 760.0,
            q: 7.0,
        }),
        &[bamboo],
    );
    let swell = g.src(NodeKind::Lfo(Lfo {
        rate_hz: 1.0,
        shape: LfoShape::Saw,
        depth: 0.5,
        offset: 0.5,
    }));
    let creak = g.vca(&[bamboo], swell);
    let creak = g.sink(NodeKind::Gain(Gain { gain: 1.4 }), &[creak]);
    g.sink(NodeKind::Gain(Gain { gain: 0.85 }), &[sail, creak])
}

/// A motor boat's engine - a low water-washed rumble: a deep fundamental over
/// a band-passed noise wash (the hull working through the water). The
/// runabout is the first boat to declare [`Propulsion::Engine`] (#1372), so
/// hers is the first seed to be heard with it; the steam tug (#1370) has a
/// drive of her own, [`tug_chuff`]. Its noise wash can join itself audibly at
/// the one-second loop seam on some detune buckets - #1387, a bake-side fix.
///
/// The wash used to swell at 0.4 Hz, which a one-second loop cannot hold: it
/// snapped back 4 dB every second (#1385). It is steady now, at the swell's
/// own RMS level (0.459 x sqrt(1.5)), matching the steady wash the owner
/// picked for the sail.
fn boat_hum(g: &mut GraphBuilder, detune: f32) -> NodeId {
    let rumble = g.src(NodeKind::Sine(sine(hz(40.0, detune), 0.34)));
    let noise = g.src(NodeKind::WhiteNoise(WhiteNoise { amplitude: 0.5 }));
    let band = g.sink(
        NodeKind::BiquadBandpass(BiquadBandpass {
            center_hz: 480.0,
            q: 0.8,
        }),
        &[noise],
    );
    let wash = g.sink(NodeKind::Gain(Gain { gain: 0.56 }), &[band]);
    let mix = g.sink(NodeKind::Gain(Gain { gain: 0.7 }), &[rumble, wash]);
    g.sink(
        NodeKind::BiquadLowpass(BiquadLowpass {
            cutoff_hz: 320.0,
            q: 0.9,
        }),
        &[mix],
    )
}

/// Airship engine - a hum amplitude-modulated by a 5 Hz rotor thump (the
/// beat of the props), matching the helicopter feel. The octave is twice the
/// rounded fundamental, so it stays a true octave on every bucket.
fn airship_rotor(g: &mut GraphBuilder, detune: f32) -> NodeId {
    let pitch = hz(52.0, detune);
    let fund = g.src(NodeKind::Sine(sine(pitch, 0.34)));
    let oct = g.src(NodeKind::Sine(sine(2.0 * pitch, 0.14)));
    let body = g.sink(NodeKind::Gain(Gain { gain: 0.8 }), &[fund, oct]);
    let thump = g.src(NodeKind::Lfo(Lfo {
        rate_hz: hz(5.0, detune),
        shape: LfoShape::Sine,
        depth: 0.495,
        offset: 0.495,
    }));
    let pumped = g.vca(&[body], thump);
    g.sink(
        NodeKind::BiquadLowpass(BiquadLowpass {
            cutoff_hz: 360.0,
            q: 1.0,
        }),
        &[pumped],
    )
}

/// A horseless wagon rolling (#1377; the owner's ear picked candidate w2 of
/// the phase-1 bakes): iron tyres on the track - brown noise low-passed,
/// steady - and a timber creak - narrow-band noise at 640 Hz - swelling once a
/// second on a saw and letting go. No oscillator, so nothing to detune; the
/// bucket still seeds the noise. The saw's rate is whole hertz and its offset
/// equals its depth, so it closes the one-second loop and never drives the
/// gain below zero (#1385, #1348); it lets go AT the seam by construction,
/// once a second, as it would anywhere.
///
/// Baked as the owner heard it, then taken down by 0.51 to the level the
/// other drives sit at: the candidate's RMS was 0.21 against the sail's 0.11.
fn wagon_roll(g: &mut GraphBuilder) -> NodeId {
    let tyres = g.src(NodeKind::BrownNoise(BrownNoise { amplitude: 0.7 }));
    let tyres = g.sink(
        NodeKind::BiquadLowpass(BiquadLowpass {
            cutoff_hz: 260.0,
            q: 0.7,
        }),
        &[tyres],
    );
    let tyres = g.sink(NodeKind::Gain(Gain { gain: 1.6 }), &[tyres]);
    let timber = g.src(NodeKind::WhiteNoise(WhiteNoise { amplitude: 0.5 }));
    let timber = g.sink(
        NodeKind::BiquadBandpass(BiquadBandpass {
            center_hz: 640.0,
            q: 6.0,
        }),
        &[timber],
    );
    let swell = g.src(NodeKind::Lfo(Lfo {
        rate_hz: 1.0,
        shape: LfoShape::Saw,
        depth: 0.5,
        offset: 0.5,
    }));
    let creak = g.vca(&[timber], swell);
    let creak = g.sink(NodeKind::Gain(Gain { gain: 2.2 }), &[creak]);
    g.sink(NodeKind::Gain(Gain { gain: 0.51 }), &[tyres, creak])
}

/// A working scow poled and sculled (#1373; the owner's ear picked candidate
/// s2 of the phase-1 bakes): water lapping a flat hull - two noise bands, the
/// slap and the slop, swelled at 2 Hz and 3 Hz so the two never beat into a
/// pattern shorter than the loop - under the sweep working in its crutch, a
/// timber creak swelling once a second on a rising saw and let go at the
/// seam: the wagon's creak (#1377), softer and lower. No oscillator, so
/// nothing to detune; the bucket still seeds the noise. Every rate is whole
/// hertz and every offset at least its depth (#1385, #1348). RMS about 0.05,
/// the quietest drive in the family - a scow makes no engine noise. Its
/// noise seam is #1387's.
fn scow_lap(g: &mut GraphBuilder) -> NodeId {
    let noise = g.src(NodeKind::WhiteNoise(WhiteNoise { amplitude: 0.5 }));
    let slap = g.sink(
        NodeKind::BiquadBandpass(BiquadBandpass {
            center_hz: 220.0,
            q: 1.1,
        }),
        &[noise],
    );
    let swell = g.src(NodeKind::Lfo(Lfo {
        rate_hz: 2.0,
        shape: LfoShape::Sine,
        depth: 0.40,
        offset: 0.60,
    }));
    let slap = g.vca(&[slap], swell);
    let noise = g.src(NodeKind::WhiteNoise(WhiteNoise { amplitude: 0.5 }));
    let slop = g.sink(
        NodeKind::BiquadBandpass(BiquadBandpass {
            center_hz: 440.0,
            q: 1.4,
        }),
        &[noise],
    );
    let swell = g.src(NodeKind::Lfo(Lfo {
        rate_hz: 3.0,
        shape: LfoShape::Triangle,
        depth: 0.45,
        offset: 0.55,
    }));
    let slop = g.vca(&[slop], swell);
    let lap = g.sink(NodeKind::Gain(Gain { gain: 1.0 }), &[slap, slop]);
    let lap = g.sink(
        NodeKind::BiquadLowpass(BiquadLowpass {
            cutoff_hz: 700.0,
            q: 0.7,
        }),
        &[lap],
    );
    let lap = g.sink(NodeKind::Gain(Gain { gain: 1.35 }), &[lap]);
    let water = g.sink(NodeKind::Gain(Gain { gain: 0.80 }), &[lap]);
    let timber = g.src(NodeKind::WhiteNoise(WhiteNoise { amplitude: 0.5 }));
    let timber = g.sink(
        NodeKind::BiquadBandpass(BiquadBandpass {
            center_hz: 560.0,
            q: 6.0,
        }),
        &[timber],
    );
    let swell = g.src(NodeKind::Lfo(Lfo {
        rate_hz: 1.0,
        shape: LfoShape::Saw,
        depth: 0.5,
        offset: 0.5,
    }));
    let creak = g.vca(&[timber], swell);
    let creak = g.sink(NodeKind::Gain(Gain { gain: 1.5 }), &[creak]);
    g.sink(NodeKind::Gain(Gain { gain: 1.0 }), &[water, creak])
}

/// A steam tug's engine (#1370; the owner's ear picked candidate t2 of the
/// phase-1 bakes): two heavy beats a second, the pace of a slow compound
/// engine, over the wash along her hull. Each beat is a chuff of exhaust
/// hiss AND a thump of the engine - a 46 Hz sine, detuned and rounded - under
/// one decaying envelope, and the thump is what keeps her a boat rather than
/// a locomotive. The envelope is a Saw LFO at depth -0.5 offset 0.5, falling
/// from one at each beat to nothing at its end, squared by a second in
/// series so each beat dies early: the first voice to ship a NEGATIVE depth,
/// and its trough is zero, never under it (#1348). Every rate is whole hertz,
/// and the seam never steps - each beat's own attack dwarfs it (#1385). RMS
/// about 0.14, between the sail and the motor boat's hum.
fn tug_chuff(g: &mut GraphBuilder, detune: f32) -> NodeId {
    let noise = g.src(NodeKind::WhiteNoise(WhiteNoise { amplitude: 0.5 }));
    let hiss = g.sink(
        NodeKind::BiquadBandpass(BiquadBandpass {
            center_hz: 900.0,
            q: 0.8,
        }),
        &[noise],
    );
    let hiss = g.sink(NodeKind::Gain(Gain { gain: 0.9 }), &[hiss]);
    let thump = g.src(NodeKind::Sine(sine(hz(46.0, detune), 0.30)));
    let body = g.sink(NodeKind::Gain(Gain { gain: 1.0 }), &[hiss, thump]);
    let decay = || {
        NodeKind::Lfo(Lfo {
            rate_hz: 2.0,
            shape: LfoShape::Saw,
            depth: -0.5,
            offset: 0.5,
        })
    };
    let fall = g.src(decay());
    let fall_again = g.src(decay());
    let beat = g.vca(&[body], fall);
    let beat = g.vca(&[beat], fall_again);
    let beat = g.sink(
        NodeKind::BiquadLowpass(BiquadLowpass {
            cutoff_hz: 1600.0,
            q: 0.7,
        }),
        &[beat],
    );
    let beat = g.sink(NodeKind::Gain(Gain { gain: 1.4 }), &[beat]);
    let noise = g.src(NodeKind::WhiteNoise(WhiteNoise { amplitude: 0.5 }));
    let wash = g.sink(
        NodeKind::BiquadBandpass(BiquadBandpass {
            center_hz: 480.0,
            q: 0.8,
        }),
        &[noise],
    );
    let wash = g.sink(
        NodeKind::BiquadLowpass(BiquadLowpass {
            cutoff_hz: 700.0,
            q: 0.7,
        }),
        &[wash],
    );
    let wash = g.sink(NodeKind::Gain(Gain { gain: 0.55 }), &[wash]);
    g.sink(NodeKind::Gain(Gain { gain: 1.0 }), &[beat, wash])
}

/// A dune buggy's air-cooled flat four on an open stinger (#1374; the
/// owner's ear picked candidate b1 of the phase-1 bakes): a raspy low firing
/// note - a 0.3-duty square at 29 Hz, the flat four's idle firing rate,
/// detuned and rounded, low-passed at 420 Hz - under a valve-train clatter
/// and a thin cooling-fan whine. The clatter is white noise banded at
/// 2.8 kHz and gated fourteen times a second by the tug's decay: a Saw LFO
/// at depth -0.5 offset 0.5, squared by a second in series, so each tick
/// dies early and its trough is zero, never under it (#1348). The first
/// voice to ship a SQUARE oscillator. Every rate is whole hertz; the tick's
/// envelope restarts at the loop seam, so the noise under it cannot step
/// there (#1385, #1387). RMS about 0.12, between the sail's and the tug's.
fn buggy_clatter(g: &mut GraphBuilder, detune: f32) -> NodeId {
    let fire = g.src(NodeKind::Square(SquareOsc {
        freq_hz: hz(29.0, detune),
        duty: 0.30,
        amplitude: 0.34,
        anti_alias: Default::default(),
    }));
    let fire = g.sink(
        NodeKind::BiquadLowpass(BiquadLowpass {
            cutoff_hz: 420.0,
            q: 0.9,
        }),
        &[fire],
    );
    let noise = g.src(NodeKind::WhiteNoise(WhiteNoise { amplitude: 0.5 }));
    let tick = g.sink(
        NodeKind::BiquadBandpass(BiquadBandpass {
            center_hz: 2800.0,
            q: 2.5,
        }),
        &[noise],
    );
    let decay = || {
        NodeKind::Lfo(Lfo {
            rate_hz: 14.0,
            shape: LfoShape::Saw,
            depth: -0.5,
            offset: 0.5,
        })
    };
    let fall = g.src(decay());
    let fall_again = g.src(decay());
    let tick = g.vca(&[tick], fall);
    let tick = g.vca(&[tick], fall_again);
    let tick = g.sink(NodeKind::Gain(Gain { gain: 1.6 }), &[tick]);
    let fan = g.src(NodeKind::Sine(sine(hz(660.0, detune), 0.025)));
    g.sink(NodeKind::Gain(Gain { gain: 0.35 }), &[fire, tick, fan])
}

/// A cyclecar's electric motor (#1376, owner decision 6, the owner's pick
/// c4): a 330 Hz whine and its 660 Hz second over a 110 Hz body, all three
/// swelling together once a second through one VCA - the one road craft that
/// sounds so; the air racer's whine (#1629) is the same chord a fifth up,
/// over her airscrew's thrum. Tonal only, with no noise layer, so it never
/// steps at the loop seam (0 of 7 buckets, pure or mixed; the noise that
/// does is #1387's). RMS about 0.095, between the putter's and the sail's.
fn motor_whine(g: &mut GraphBuilder, detune: f32) -> NodeId {
    let whine = g.src(NodeKind::Sine(sine(hz(330.0, detune), 0.20)));
    let second = g.src(NodeKind::Sine(sine(hz(660.0, detune), 0.07)));
    let body = g.src(NodeKind::Sine(sine(hz(110.0, detune), 0.16)));
    let swell = g.src(NodeKind::Lfo(Lfo {
        rate_hz: 1.0,
        shape: LfoShape::Sine,
        depth: 0.2,
        offset: 0.8,
    }));
    let whine = g.vca(&[whine, second, body], swell);
    g.sink(NodeKind::Gain(Gain { gain: 0.62 }), &[whine])
}

/// An armoured car's heavy diesel (#1375, owner decision G, the owner's pick
/// a4): a 33 Hz block note - a 0.42-duty square under a hard 200 Hz lowpass -
/// with its second and its fourth over it, the three loped together twice a
/// second through one VCA. The lowest voice on the road - the biplane's
/// 26 Hz radial sits under it in the air (#1623) - and the only one built
/// on a block note.
///
/// TONAL ONLY, with no noise layer, so it never steps at the loop seam (0 of
/// 7 buckets; the noise that does is #1387's). RMS about 0.128, between the
/// buggy's clatter and the tug's chuff - and since no armoured-car theme is
/// luminous, nothing is ever mixed over it and that level is what all 65 of
/// her seeds actually hear.
///
/// She carries a SQUARE, as the dune buggy does, so "has a square" no longer
/// names one craft: the buggy's is a 29 Hz firing note with a valve-train
/// clatter of banded noise gated over it, and this is a 33 Hz block note with
/// nothing over it at all.
fn diesel_rumble(g: &mut GraphBuilder, detune: f32) -> NodeId {
    let note = g.src(NodeKind::Square(SquareOsc {
        freq_hz: hz(33.0, detune),
        duty: 0.42,
        amplitude: 0.34,
        anti_alias: Default::default(),
    }));
    let block = g.sink(
        NodeKind::BiquadLowpass(BiquadLowpass {
            cutoff_hz: 200.0,
            q: 1.2,
        }),
        &[note],
    );
    let second = g.src(NodeKind::Sine(sine(hz(66.0, detune), 0.14)));
    let fourth = g.src(NodeKind::Sine(sine(hz(132.0, detune), 0.05)));
    let body = g.sink(NodeKind::Gain(Gain { gain: 1.0 }), &[block, second, fourth]);
    let lope = g.src(NodeKind::Lfo(Lfo {
        rate_hz: 2.0,
        shape: LfoShape::Sine,
        depth: 0.18,
        offset: 0.82,
    }));
    let pumped = g.vca(&[body], lope);
    g.sink(NodeKind::Gain(Gain { gain: 0.42 }), &[pumped])
}

/// A rover's gear train (#1378, owner decision I, the owner's pick r1): a
/// 150 Hz SAWTOOTH banded at 1100 Hz where a gear train sings, its level
/// breathing six times a second, over a 75 Hz body note. Six nodes, the
/// lightest voice in the fleet after the putter, and the only one that is
/// unmistakably a WHIRR rather than a hum or a rumble.
///
/// TONAL ONLY, with no noise layer, so it never steps at the loop seam (0 of
/// 7 buckets, pure and under both luminous voices; the noise that does step
/// is #1387's). RMS about 0.095, between the putter's 0.086 and the buggy's
/// clatter - a small machine's sound. Since all three of her themes are
/// luminous, what this pick really decides is what her 25 SpaceOutpost seeds
/// hear: the 29 alien ones carry it at 0.14 gain under a neon buzz or an
/// arcane shimmer.
///
/// It carries neither a Square (the buggy's and the armoured car's claim)
/// nor all-sines-with-a-330-Hz-sine (the cyclecar's), so it breaks no
/// oscillator claim any other skiff's test makes.
///
/// **Her pitches land on exact rounding ties, and no earlier voice's did.**
/// 150 x 0.99 is 148.5, 150 x 1.03 is 154.5 and 75 x 1.02 is 76.5;
/// [`hz`] rounds in f32, where `round` goes half AWAY FROM ZERO, so she
/// plays 146 147 149 150 152 153 155 over the seven buckets. A language that
/// rounds half to even writes 148 / 154 / 76 instead - which is why the
/// twin's checker had to be made f32-faithful before it could judge this
/// voice at all (#1378). Any base that is an odd multiple of 25 will tie.
fn gear_whirr(g: &mut GraphBuilder, detune: f32) -> NodeId {
    let gear = g.src(NodeKind::Sawtooth(SawtoothOsc {
        freq_hz: hz(150.0, detune),
        polarity: Default::default(),
        amplitude: 0.26,
        anti_alias: Default::default(),
    }));
    let gear = g.sink(
        NodeKind::BiquadBandpass(BiquadBandpass {
            center_hz: 1100.0,
            q: 1.4,
        }),
        &[gear],
    );
    let mesh = g.src(NodeKind::Lfo(Lfo {
        rate_hz: 6.0,
        shape: LfoShape::Sine,
        depth: 0.22,
        offset: 0.78,
    }));
    let gear = g.vca(&[gear], mesh);
    let body = g.src(NodeKind::Sine(sine(hz(75.0, detune), 0.18)));
    g.sink(NodeKind::Gain(Gain { gain: 0.72 }), &[gear, body])
}

/// A helicopter's turboshaft under her two-blade rotor (#1614, #1613
/// recommendation 9): the rotor's CHOP - brown noise banded low under a
/// 38 Hz thump, gated at the blade pass, six times a second, by the tug's
/// decaying saw squared through a second in series, so each slap starts hard
/// and dies early - over a turbine's steady WHINE, a 620 Hz tone and its
/// octave. The six is read off her drawn rotor
/// ([`UTILITY_BLADE_PASS_HZ`](super::helicopters::UTILITY_BLADE_PASS_HZ): two
/// blades at three turns a second), so what is heard is what is seen - and a
/// turbine type whose rotor turns otherwise will want its own rate here.
///
/// Every rate is whole hertz after the detune, the octave is twice the
/// rounded fundamental, and the slap's envelope restarts at the loop seam,
/// so the noise under it cannot step there (#1385, #1387). Not the
/// airship's rotor: that is a hum pumped by a sine at 5 Hz, all pitch and
/// no slap.
fn turbine_chop(g: &mut GraphBuilder, detune: f32) -> NodeId {
    let noise = g.src(NodeKind::BrownNoise(BrownNoise { amplitude: 0.7 }));
    let slap = g.sink(
        NodeKind::BiquadBandpass(BiquadBandpass {
            center_hz: 160.0,
            q: 0.9,
        }),
        &[noise],
    );
    let thump = g.src(NodeKind::Sine(sine(hz(38.0, detune), 0.22)));
    let body = g.sink(NodeKind::Gain(Gain { gain: 1.0 }), &[slap, thump]);
    let decay = || {
        NodeKind::Lfo(Lfo {
            rate_hz: hz(super::helicopters::UTILITY_BLADE_PASS_HZ, detune),
            shape: LfoShape::Saw,
            depth: -0.5,
            offset: 0.5,
        })
    };
    let fall = g.src(decay());
    let fall_again = g.src(decay());
    let chop = g.vca(&[body], fall);
    let chop = g.vca(&[chop], fall_again);
    let chop = g.sink(
        NodeKind::BiquadLowpass(BiquadLowpass {
            cutoff_hz: 900.0,
            q: 0.7,
        }),
        &[chop],
    );
    let chop = g.sink(NodeKind::Gain(Gain { gain: 1.5 }), &[chop]);
    let pitch = hz(620.0, detune);
    let whine = g.src(NodeKind::Sine(sine(pitch, 0.05)));
    let octave = g.src(NodeKind::Sine(sine(2.0 * pitch, 0.02)));
    g.sink(NodeKind::Gain(Gain { gain: 1.0 }), &[chop, whine, octave])
}

/// The coaxial's two rotors over a turbine (#1628 Q-H): the utility's WHINE
/// under a DOUBLE chop. Her two three-blade rotors turn opposite ways at
/// three turns a second, so a blade of one crosses a blade of the other
/// eighteen times a second, and each crossing is a slap - the utility's
/// brown noise banded low under a thump, a little lower, gated by a decaying
/// saw squared through a second in series. A saw at her blade pass rides the
/// gate, so every other slap is the heavier and they gallop in pairs nine
/// times a second: a sound no single rotor makes. The nine is read off her
/// drawn rotors
/// ([`COAXIAL_BLADE_PASS_HZ`](super::helicopters::COAXIAL_BLADE_PASS_HZ):
/// three blades at three turns a second), so what is heard is what is seen.
/// The tandem's two rotors turn as hers do, so she is heard by it too
/// (#1630 Q-H): the Chinook's wokka.
///
/// Every rate is whole hertz after the detune - the crossing twice the
/// rounded blade pass - and the chop's envelope dies to nothing and restarts
/// at the loop seam under a lowpass, so the noise under it cannot step
/// there (#1385, #1387).
fn coaxial_chop(g: &mut GraphBuilder, detune: f32) -> NodeId {
    let noise = g.src(NodeKind::BrownNoise(BrownNoise { amplitude: 0.7 }));
    let slap = g.sink(
        NodeKind::BiquadBandpass(BiquadBandpass {
            center_hz: 150.0,
            q: 0.9,
        }),
        &[noise],
    );
    let thump = g.src(NodeKind::Sine(sine(hz(36.0, detune), 0.22)));
    let body = g.sink(NodeKind::Gain(Gain { gain: 1.0 }), &[slap, thump]);
    let pass = hz(super::helicopters::COAXIAL_BLADE_PASS_HZ, detune);
    let crossing = || {
        NodeKind::Lfo(Lfo {
            rate_hz: 2.0 * pass,
            shape: LfoShape::Saw,
            depth: -0.5,
            offset: 0.5,
        })
    };
    let fall = g.src(crossing());
    let fall_again = g.src(crossing());
    let chop = g.vca(&[body], fall);
    let chop = g.vca(&[chop], fall_again);
    // Every other crossing the heavier: full at the pair's first, three
    // quarters at its second.
    let pair = g.src(NodeKind::Lfo(Lfo {
        rate_hz: pass,
        shape: LfoShape::Saw,
        depth: -0.25,
        offset: 0.75,
    }));
    let chop = g.vca(&[chop], pair);
    let chop = g.sink(
        NodeKind::BiquadLowpass(BiquadLowpass {
            cutoff_hz: 900.0,
            q: 0.7,
        }),
        &[chop],
    );
    let chop = g.sink(NodeKind::Gain(Gain { gain: 1.6 }), &[chop]);
    let pitch = hz(620.0, detune);
    let whine = g.src(NodeKind::Sine(sine(pitch, 0.05)));
    let octave = g.src(NodeKind::Sine(sine(2.0 * pitch, 0.02)));
    g.sink(NodeKind::Gain(Gain { gain: 1.0 }), &[chop, whine, octave])
}

/// An airplane's air-cooled flat four under her two-blade airscrew (#1617,
/// #1616 recommendation 10): the engine's DRONE - a 31 Hz firing note, a
/// 0.36-duty square under a 380 Hz lowpass, steadier than the dune buggy's
/// clatter because no valve train ticks over it - under the airscrew's
/// THRUM, brown noise banded low and gated at the blade pass, eight times a
/// second, by a decaying saw - each blade's swish starting firm and dying
/// away to nothing before the next. The eight is read off her drawn
/// airscrew at her cruise ([`BLADE_PASS_HZ`](super::airplanes::BLADE_PASS_HZ):
/// two blades at the four turns a second a spin is held to), so what is
/// heard flying is what is seen; the voice is a one-second loop and cannot
/// follow her speed.
///
/// Every rate is whole hertz after the detune and the thrum's envelope
/// restarts at the loop seam having died to NOTHING, so the seam is one more
/// blade's onset and the noise under it cannot step there (#1385, #1387) -
/// and every onset is rounded by a lowpass after the gate. Dying to a tenth
/// and unrounded, it stepped 1.17 times its own loop's largest step on a
/// bucket under the shimmer, whose own seam it landed on.
fn propeller_drone(g: &mut GraphBuilder, detune: f32) -> NodeId {
    let fire = g.src(NodeKind::Square(SquareOsc {
        freq_hz: hz(31.0, detune),
        duty: 0.36,
        amplitude: 0.30,
        anti_alias: Default::default(),
    }));
    let fire = g.sink(
        NodeKind::BiquadLowpass(BiquadLowpass {
            cutoff_hz: 380.0,
            q: 0.8,
        }),
        &[fire],
    );
    let thrum = airscrew_thrum(g, detune, super::airplanes::BLADE_PASS_HZ);
    let body = g.src(NodeKind::Sine(sine(hz(62.0, detune), 0.10)));
    g.sink(NodeKind::Gain(Gain { gain: 0.9 }), &[fire, thrum, body])
}

/// A two-blade airscrew's THRUM, the airplane family's (#1617, #1623):
/// brown noise banded low and gated at `blade_pass` by a decaying saw, each
/// blade's swish starting firm and dying away to nothing before the next,
/// and rounded by a lowpass after the gate. What [`propeller_drone`],
/// [`radial_drone`], [`twin_radial_drone`] and [`racing_whine`] carry under
/// their engines, node for node as the propeller voice first built it.
fn airscrew_thrum(g: &mut GraphBuilder, detune: f32, blade_pass: f32) -> NodeId {
    let noise = g.src(NodeKind::BrownNoise(BrownNoise { amplitude: 0.6 }));
    let swish = g.sink(
        NodeKind::BiquadBandpass(BiquadBandpass {
            center_hz: 220.0,
            q: 1.1,
        }),
        &[noise],
    );
    let fall = g.src(NodeKind::Lfo(Lfo {
        rate_hz: hz(blade_pass, detune),
        shape: LfoShape::Saw,
        depth: -0.5,
        offset: 0.5,
    }));
    let thrum = g.vca(&[swish], fall);
    // Rounded after the gate, as the turbine's chop is: each swish's onset
    // - the seam's among them - rises over a few samples rather than in one.
    let thrum = g.sink(
        NodeKind::BiquadLowpass(BiquadLowpass {
            cutoff_hz: 700.0,
            q: 0.7,
        }),
        &[thrum],
    );
    g.sink(NodeKind::Gain(Gain { gain: 1.3 }), &[thrum])
}

/// The biplane's seven-cylinder radial under her two-blade airscrew (#1623
/// Q-H): the engine's DRONE - a 26 Hz sawtooth under a 300 Hz lowpass, lower
/// and rounder than the high-wing's 31 Hz square, with its second harmonic
/// for the radial's throat - LOPED twice a second, the uneven beat a radial
/// runs with, as the armoured car's diesel is loped; under the high-wing's
/// airscrew thrum at her own blade pass
/// ([`BIPLANE_BLADE_PASS_HZ`](super::airplanes::BIPLANE_BLADE_PASS_HZ): her
/// airscrew is the high-wing's, at the same ceiling, which she reaches at
/// 16.4 m/s, under her level-flight speed), so what is heard flying level is
/// what is seen. The autogyro's too (#1624 Q-I): her radial and airscrew
/// are the biplane's, and hers reaches the same ceiling at her top speed.
///
/// Every rate is whole hertz after the detune - the lope's two is one
/// already - and the thrum's envelope dies to nothing and restarts at the
/// loop seam under a lowpass, so the noise under it cannot step there
/// (#1385, #1387).
fn radial_drone(g: &mut GraphBuilder, detune: f32) -> NodeId {
    let fire = g.src(NodeKind::Sawtooth(SawtoothOsc {
        freq_hz: hz(26.0, detune),
        polarity: Default::default(),
        amplitude: 0.30,
        anti_alias: Default::default(),
    }));
    let fire = g.sink(
        NodeKind::BiquadLowpass(BiquadLowpass {
            cutoff_hz: 300.0,
            q: 0.9,
        }),
        &[fire],
    );
    let throat = g.src(NodeKind::Sine(sine(hz(52.0, detune), 0.12)));
    let engine = g.sink(NodeKind::Gain(Gain { gain: 1.0 }), &[fire, throat]);
    let lope = g.src(NodeKind::Lfo(Lfo {
        rate_hz: 2.0,
        shape: LfoShape::Sine,
        depth: 0.22,
        offset: 0.78,
    }));
    let engine = g.vca(&[engine], lope);
    let thrum = airscrew_thrum(g, detune, super::airplanes::BIPLANE_BLADE_PASS_HZ);
    g.sink(NodeKind::Gain(Gain { gain: 0.9 }), &[engine, thrum])
}

/// The twin's two radials under her two-blade airscrews (#1625 Q-H): the
/// biplane's radial twice over - each engine a sawtooth and its second
/// harmonic under a 300 Hz lowpass - the second a hertz higher than the
/// first, 26 and 27 Hz, so the two beat once a second, the sound a twin
/// makes and a single never does. The beat is her uneven running, where the
/// biplane's lope is hers; under them the airscrews' thrum at their own
/// blade pass ([`TWIN_BLADE_PASS_HZ`](super::airplanes::TWIN_BLADE_PASS_HZ):
/// they reach the ceiling at 22 m/s, under her level-flight speed), so what
/// is heard flying level is what is seen.
///
/// Every rate is whole hertz after the detune, and the thrum's envelope
/// dies to nothing and restarts at the loop seam under a lowpass (#1385,
/// #1387).
fn twin_radial_drone(g: &mut GraphBuilder, detune: f32) -> NodeId {
    let engine = |g: &mut GraphBuilder, fire_hz: f32| {
        let fire = g.src(NodeKind::Sawtooth(SawtoothOsc {
            freq_hz: hz(fire_hz, detune),
            polarity: Default::default(),
            amplitude: 0.22,
            anti_alias: Default::default(),
        }));
        let fire = g.sink(
            NodeKind::BiquadLowpass(BiquadLowpass {
                cutoff_hz: 300.0,
                q: 0.9,
            }),
            &[fire],
        );
        let throat = g.src(NodeKind::Sine(sine(hz(fire_hz * 2.0, detune), 0.09)));
        g.sink(NodeKind::Gain(Gain { gain: 1.0 }), &[fire, throat])
    };
    let port = engine(g, 26.0);
    let starboard = engine(g, 27.0);
    let thrum = airscrew_thrum(g, detune, super::airplanes::TWIN_BLADE_PASS_HZ);
    g.sink(
        NodeKind::Gain(Gain { gain: 0.9 }),
        &[port, starboard, thrum],
    )
}

/// The air racer's electric motor under her two-blade airscrew (#1629
/// Q-H): a racing motor's WHINE - a 495 Hz tone and its octave over a
/// 165 Hz body, a fifth over the cyclecar's 330 and swelling once a second
/// through one VCA as hers does ([`motor_whine`]) - over the airplane
/// family's airscrew thrum at her own blade pass
/// ([`RACER_BLADE_PASS_HZ`](super::airplanes::RACER_BLADE_PASS_HZ): she
/// reaches the ceiling at 25 m/s, under her level-flight speed), so what is
/// heard flying level is what is seen. A one-second loop, as every voice is:
/// it cannot climb with her speed (#1629's correction to Q-H).
///
/// Every rate is whole hertz after the detune, and the thrum's envelope
/// dies to nothing and restarts at the loop seam under a lowpass (#1385,
/// #1387).
fn racing_whine(g: &mut GraphBuilder, detune: f32) -> NodeId {
    let whine = g.src(NodeKind::Sine(sine(hz(495.0, detune), 0.16)));
    let octave = g.src(NodeKind::Sine(sine(hz(990.0, detune), 0.05)));
    let body = g.src(NodeKind::Sine(sine(hz(165.0, detune), 0.12)));
    let swell = g.src(NodeKind::Lfo(Lfo {
        rate_hz: 1.0,
        shape: LfoShape::Sine,
        depth: 0.2,
        offset: 0.8,
    }));
    let motor = g.vca(&[whine, octave, body], swell);
    let thrum = airscrew_thrum(g, detune, super::airplanes::RACER_BLADE_PASS_HZ);
    g.sink(NodeKind::Gain(Gain { gain: 0.8 }), &[motor, thrum])
}

/// The bubble-canopy trainer's flat six under her two-blade rotor (#1621
/// Q-H): the engine's DRONE - the airplane's 0.36-duty square under a 380 Hz
/// lowpass, at 37 Hz where her flat four fires at 31, as six cylinders fire
/// faster than four - under the rotor's SLAP: the utility's chop, brown
/// noise banded low under a thump, gated at the blade pass by a decaying saw
/// squared through a second in series, heavier and lower - a 150 Hz band
/// under a 34 Hz thump - and five times a second, the rate her drawn rotor's
/// two blades pass at
/// ([`TRAINER_BLADE_PASS_HZ`](super::helicopters::TRAINER_BLADE_PASS_HZ):
/// two and a half turns a second). No whine over it: a piston engine has
/// no turbine to sing.
///
/// Every rate is whole hertz after the detune, and the slap's envelope dies
/// to nothing and restarts at the loop seam under a lowpass, so the noise
/// under it cannot step there (#1385, #1387).
fn piston_chop(g: &mut GraphBuilder, detune: f32) -> NodeId {
    let fire = g.src(NodeKind::Square(SquareOsc {
        freq_hz: hz(37.0, detune),
        duty: 0.36,
        amplitude: 0.26,
        anti_alias: Default::default(),
    }));
    let fire = g.sink(
        NodeKind::BiquadLowpass(BiquadLowpass {
            cutoff_hz: 380.0,
            q: 0.8,
        }),
        &[fire],
    );
    let noise = g.src(NodeKind::BrownNoise(BrownNoise { amplitude: 0.75 }));
    let slap = g.sink(
        NodeKind::BiquadBandpass(BiquadBandpass {
            center_hz: 150.0,
            q: 0.9,
        }),
        &[noise],
    );
    let thump = g.src(NodeKind::Sine(sine(hz(34.0, detune), 0.26)));
    let body = g.sink(NodeKind::Gain(Gain { gain: 1.0 }), &[slap, thump]);
    let decay = || {
        NodeKind::Lfo(Lfo {
            rate_hz: hz(super::helicopters::TRAINER_BLADE_PASS_HZ, detune),
            shape: LfoShape::Saw,
            depth: -0.5,
            offset: 0.5,
        })
    };
    let fall = g.src(decay());
    let fall_again = g.src(decay());
    let chop = g.vca(&[body], fall);
    let chop = g.vca(&[chop], fall_again);
    let chop = g.sink(
        NodeKind::BiquadLowpass(BiquadLowpass {
            cutoff_hz: 900.0,
            q: 0.7,
        }),
        &[chop],
    );
    let chop = g.sink(NodeKind::Gain(Gain { gain: 1.6 }), &[chop]);
    g.sink(NodeKind::Gain(Gain { gain: 0.9 }), &[fire, chop])
}

/// Skiff engine - a saw/sine putter around 78 Hz, chugged by a faster LFO;
/// the two oscillators sit one hertz apart, so they beat once a second for an
/// idling-motor waver. (They used to sit 1 % apart, a pair that can never
/// both be whole numbers of hertz, #1385.)
fn skiff_putter(g: &mut GraphBuilder, detune: f32) -> NodeId {
    let pitch = hz(78.0, detune);
    let saw = g.src(NodeKind::Sawtooth(SawtoothOsc {
        freq_hz: pitch,
        polarity: Default::default(),
        amplitude: 0.3,
        anti_alias: Default::default(),
    }));
    let sine = g.src(NodeKind::Sine(sine(pitch - 1.0, 0.22)));
    let body = g.sink(NodeKind::Gain(Gain { gain: 0.6 }), &[saw, sine]);
    let chug = g.src(NodeKind::Lfo(Lfo {
        rate_hz: hz(8.0, detune),
        shape: LfoShape::Sine,
        depth: 0.5,
        offset: 0.5,
    }));
    let pumped = g.vca(&[body], chug);
    g.sink(
        NodeKind::BiquadLowpass(BiquadLowpass {
            cutoff_hz: 520.0,
            q: 1.0,
        }),
        &[pumped],
    )
}

/// A buzzing, faintly flickering neon hum - a sawtooth through a bandpass,
/// tremolo'd by a 9 Hz LFO.
fn neon_buzz(g: &mut GraphBuilder, detune: f32) -> NodeId {
    let saw = g.src(NodeKind::Sawtooth(SawtoothOsc {
        freq_hz: hz(120.0, detune),
        polarity: Default::default(),
        amplitude: 0.4,
        anti_alias: Default::default(),
    }));
    let band = g.sink(
        NodeKind::BiquadBandpass(BiquadBandpass {
            center_hz: 900.0,
            q: 2.0,
        }),
        &[saw],
    );
    let lfo = g.src(NodeKind::Lfo(Lfo {
        rate_hz: 9.0,
        shape: LfoShape::Sine,
        depth: 0.25,
        offset: 0.7,
    }));
    g.vca(&[band], lfo)
}

/// A soft tonal shimmer - a high sine fifth swelling once a second.
///
/// The swell was 0.5 Hz, and a one-second loop played only its upper half: a
/// rise from 0.5 to 1 and back, every second. It is that, as a whole cycle
/// now (#1385): 1 Hz between 0.55 and 1.05, a level within 0.2 dB of what
/// played.
fn arcane_shimmer(g: &mut GraphBuilder, detune: f32) -> NodeId {
    let s1 = g.src(NodeKind::Sine(sine(hz(660.0, detune), 0.22)));
    let s2 = g.src(NodeKind::Sine(sine(hz(990.0, detune), 0.14)));
    let lfo = g.src(NodeKind::Lfo(Lfo {
        rate_hz: 1.0,
        shape: LfoShape::Sine,
        depth: 0.25,
        offset: 0.8,
    }));
    g.vca(&[s1, s2], lfo)
}

/// A plain sine oscillator (no phase offset).
fn sine(freq_hz: f32, amplitude: f32) -> SineOsc {
    SineOsc {
        freq_hz,
        phase_offset: 0.0,
        amplitude,
    }
}

/// Assembles an audio node graph with monotonic ids, so a luminous voice and
/// an engine sub-voice can be built into the *same* graph (disjoint ids) and
/// summed - the "engine under the luminous voice" path - with no hand
/// renumbering.
struct GraphBuilder {
    nodes: Vec<GraphNode>,
    next: u32,
}

impl GraphBuilder {
    fn new() -> Self {
        Self {
            nodes: Vec::new(),
            next: 0,
        }
    }

    fn push(&mut self, kind: NodeKind, inputs: BTreeMap<String, Vec<Connection>>) -> NodeId {
        let id = NodeId(self.next);
        self.next += 1;
        self.nodes.push(GraphNode { id, kind, inputs });
        id
    }

    /// A source node (oscillator / noise) with no inputs.
    fn src(&mut self, kind: NodeKind) -> NodeId {
        self.push(kind, BTreeMap::new())
    }

    /// A node fed `ins` on its `"in"` port - a filter, or (with several inputs)
    /// a summing bus.
    fn sink(&mut self, kind: NodeKind, ins: &[NodeId]) -> NodeId {
        let mut m = BTreeMap::new();
        m.insert(
            "in".to_string(),
            ins.iter().map(|&n| Connection::from_node(n)).collect(),
        );
        self.push(kind, m)
    }

    /// A VCA: the summed `signals` on `"in"`, amplitude-modulated by `ctrl` on
    /// the `"gain"` port (a `Gain { gain: 0.0 }` base, so the control LFO's
    /// offset sets the DC floor).
    fn vca(&mut self, signals: &[NodeId], ctrl: NodeId) -> NodeId {
        let mut m = BTreeMap::new();
        m.insert(
            "in".to_string(),
            signals.iter().map(|&n| Connection::from_node(n)).collect(),
        );
        m.insert("gain".to_string(), vec![Connection::from_node(ctrl)]);
        self.push(NodeKind::Gain(Gain { gain: 0.0 }), m)
    }

    /// Close the graph into an [`AudioPatch`]. `seed` only drives the noise /
    /// random-LFO draws, so it is the detune bucket - the noise varies per
    /// bucket, not unboundedly per avatar.
    fn into_patch(self, output: NodeId, seed: u32) -> AudioPatch {
        AudioPatch {
            seed,
            graph: NodeGraph {
                nodes: self.nodes,
                output,
            },
        }
    }
}

#[cfg(test)]
mod audio_tests {
    use super::*;
    use bevy_symbios_audio::bake;

    const VOICES: [AvatarVoice; 3] = [
        AvatarVoice::Drive,
        AvatarVoice::NeonBuzz,
        AvatarVoice::ArcaneShimmer,
    ];
    const DRIVES: [Propulsion; 17] = [
        Propulsion::Sail,
        Propulsion::Engine,
        Propulsion::Rolling,
        Propulsion::Poled,
        Propulsion::Steam,
        Propulsion::AirCooled,
        Propulsion::Electric,
        Propulsion::Battened,
        Propulsion::Diesel,
        Propulsion::Servo,
        Propulsion::Turbine,
        Propulsion::Propeller,
        Propulsion::PistonRotor,
        Propulsion::Radial,
        Propulsion::TwinRadial,
        Propulsion::CoaxialTurbine,
        Propulsion::ElectricProp,
    ];

    /// A beast is silent as a person is (#1808): a rigged family returns before
    /// any FX is attached, and the survey line says so rather than naming the
    /// drive a beast does not have.
    #[test]
    fn a_seeded_beast_carries_no_voice() {
        let beast = (0u64..)
            .find(|&s| ChassisFamily::for_seed(s) == ChassisFamily::Beast)
            .expect("some seed rolls a beast");
        assert_eq!(
            voice_label(beast),
            "silent (a rigged body carries no seeded voice)"
        );
    }

    /// Every voice patch there is: each voice on each chassis under each
    /// drive, on every detune bucket, labelled for a failure message. The
    /// drive is walked explicitly, so every drive's voice holds every rule
    /// on every chassis, whether or not a seed draws that pairing - a boiler
    /// under an airship's luminous voice is still walked.
    fn every_voice() -> Vec<(String, AudioPatch)> {
        let mut all = Vec::new();
        for voice in VOICES {
            for family in ChassisFamily::ALL {
                for drive in DRIVES {
                    for bucket in 0..DETUNE_BUCKETS {
                        if let Some(patch) = driven_voice_patch(voice, family, drive, bucket) {
                            all.push((
                                format!("{voice:?} on {family:?} {drive:?}, bucket {bucket}"),
                                patch,
                            ));
                        }
                    }
                }
            }
        }
        assert!(
            !all.is_empty(),
            "no voice built a patch - a walk would prove nothing"
        );
        all
    }

    /// The oscillators in a patch - the nodes that carry a pitch.
    fn oscillators(patch: &AudioPatch) -> Vec<&NodeKind> {
        patch
            .graph
            .nodes
            .iter()
            .map(|n| &n.kind)
            .filter(|k| {
                matches!(
                    k,
                    NodeKind::Sine(_)
                        | NodeKind::Square(_)
                        | NodeKind::Sawtooth(_)
                        | NodeKind::Triangle(_)
                )
            })
            .collect()
    }

    /// Bake a voice patch to a short buffer and assert it makes real,
    /// finite sound - a structural guard that the node graph is valid (no
    /// dangling refs / silence / NaN) before it ever reaches an ear.
    fn assert_audible(patch: &AudioPatch, label: &str) {
        let samples = bake(patch, 44_100, 0.4);
        assert!(!samples.is_empty(), "{label}: baked no samples");
        assert!(
            samples.iter().all(|s| s.is_finite()),
            "{label}: produced non-finite samples"
        );
        assert!(
            samples.iter().any(|s| s.abs() > 1e-3),
            "{label}: baked to silence"
        );
    }

    /// No avatar voice drives a `Gain` below zero (#1348): the VCA has no
    /// floor, so a trough below zero flips the voice's phase and it keeps
    /// sounding where the swell or the thump means to fall away. Every voice
    /// on every chassis and drive, over every detune bucket, since the drive
    /// a luminous vehicle carries is built into the same graph.
    #[test]
    fn no_avatar_voice_inverts_through_a_gain_trough() {
        use crate::sound_bake::checks::gain_troughs;
        for (label, patch) in every_voice() {
            let troughs = gain_troughs(&patch);
            assert!(troughs.is_empty(), "{label} flips phase: {troughs:?}");
        }
    }

    /// Every avatar voice closes its one-second loop (#1385): no oscillator
    /// and no LFO in it runs a fractional number of cycles a second, on any
    /// chassis, drive or detune bucket. A voice is a construct patch, baked
    /// to one second and looped whole, so a pitch of 40 Hz x 0.97 left a step
    /// at the seam 51-86 times the largest one inside the loop - a thump once
    /// a second on six buckets of seven. The bake now rounds such a rate, but
    /// a voice states the pitch it will be heard at.
    #[test]
    fn every_avatar_voice_closes_its_one_second_loop() {
        use crate::sound_bake::checks::off_loop_rates;
        let found: Vec<String> = every_voice()
            .iter()
            .flat_map(|(label, patch)| {
                off_loop_rates(patch)
                    .into_iter()
                    .map(move |(node, hz)| format!("{label}: node {} at {hz} Hz", node.0))
            })
            .collect();
        assert!(
            found.is_empty(),
            "{} rates leave the loop open:\n{}",
            found.len(),
            found.join("\n")
        );
    }

    /// The seam as the world plays it (#1385): a tonal voice baked through
    /// the construct bake job - the app's own rate, length and warm-up -
    /// steps across its loop seam by no more than the largest step inside
    /// the loop. The airship's rotor and the skiff's putter on their worst
    /// detune bucket, and the steam tug's chuff and thump (#1370) and the
    /// dune buggy's clatter over her firing note (#1374) on the same one,
    /// since a noise voice has no pitch to close and the luminous voices
    /// carry no filter to settle. With the warm-up at zero the rotor steps
    /// 5.4x (the control, run by hand in #1385).
    ///
    /// The TIGHTER of the two seam guards, and the narrower: it asks these
    /// ten for `seam <= inner` exactly, where
    /// [`every_avatar_voice_meets_itself_at_the_loop_seam`] walks all 350
    /// distinct patches at 1.05x, the ceiling that yardstick has once a fade
    /// has made the seam an ordinary step. Keep both: this one is the guard
    /// on the WARM-UP, and it would still hold with the fade removed.
    #[test]
    fn a_tonal_voice_meets_itself_at_the_loop_seam() {
        // Asked for each DRIVE explicitly: a skiff seed's drive is its drawn
        // craft's since #1377, and a wagon rolls on noise, which has no pitch
        // to close. The tug's thump is a pitch under her chuff, the buggy's
        // square a pitch under her clatter, the cyclecar's whine is nothing
        // but pitches (#1376), the armoured car's diesel is a block note
        // with nothing over it (#1375), the rover's gear whirr a banded
        // saw over a body note (#1378), the airplane's flat four a square
        // and its octave under her airscrew's thrum (#1617), the trainer's
        // flat six a square and a thump under her rotor's slap (#1621), the
        // biplane's radial a loped saw and its second under the same thrum
        // (#1623), the twin's two radials a hertz apart under it (#1625), the
        // coaxial's whine over her double chop (#1628) and the racer's motor
        // whine over her airscrew's thrum (#1629).
        for (family, drive) in [
            (ChassisFamily::Airship, Propulsion::Engine),
            (ChassisFamily::Skiff, Propulsion::Engine),
            (ChassisFamily::Boat, Propulsion::Steam),
            (ChassisFamily::Skiff, Propulsion::AirCooled),
            (ChassisFamily::Skiff, Propulsion::Electric),
            (ChassisFamily::Skiff, Propulsion::Diesel),
            (ChassisFamily::Skiff, Propulsion::Servo),
            (ChassisFamily::Helicopter, Propulsion::Turbine),
            (ChassisFamily::Airplane, Propulsion::Propeller),
            (ChassisFamily::Helicopter, Propulsion::PistonRotor),
            (ChassisFamily::Airplane, Propulsion::Radial),
            (ChassisFamily::Airplane, Propulsion::TwinRadial),
            (ChassisFamily::Helicopter, Propulsion::CoaxialTurbine),
            (ChassisFamily::Airplane, Propulsion::ElectricProp),
        ] {
            let patch =
                driven_voice_patch(AvatarVoice::Drive, family, drive, 0).expect("a drive voice");
            let (wav, _) = crate::sound_bake::bake_construct_wav_bytes(
                &SovereignAudioConfig::from_patch(&patch),
            )
            .expect("a patch bakes");
            // Mono 16-bit PCM behind a 44-byte header.
            let s: Vec<f32> = wav[44..]
                .as_chunks::<2>()
                .0
                .iter()
                .map(|b| f32::from(i16::from_le_bytes(*b)) / 32_768.0)
                .collect();
            let inner = s
                .windows(2)
                .map(|p| (p[1] - p[0]).abs())
                .fold(0.0f32, f32::max);
            let seam = (s[0] - s[s.len() - 1]).abs();
            assert!(
                seam <= inner,
                "{family:?} {drive:?}: the seam steps {seam:.4}, {:.1}x the largest step inside the loop ({inner:.4})",
                seam / inner
            );
        }
    }

    /// Every avatar voice meets itself at its loop seam (#1387) - all 413
    /// distinct patches (266 until the helicopter's turbine added 21,
    /// #1614, 287 until the airplane's propeller added 21 more, #1617, 308
    /// until the trainer's piston rotor added 21 more, #1621, 329 until the
    /// biplane's radial added 21 more, #1623, 350 until the twin's two
    /// radials added 21 more, #1625, 371 until the coaxial's double chop
    /// added 21 more, #1628, and 392 until the racer's whine added 21 more,
    /// #1629),
    /// on every detune bucket, not the seven tonal ones
    /// [`a_tonal_voice_meets_itself_at_the_loop_seam`] names on bucket 0.
    ///
    /// A closed rate and a warm filter (#1385) settle everything PERIODIC in
    /// a voice, but a NOISE source is not periodic: the seam joins two
    /// unrelated noise samples, and under a heavy low-pass the steps inside
    /// the loop are tiny while the seam's is not, so it reads as a soft tick
    /// once a second. Before the seam fade, 19 of these 266 stepped past
    /// their own loop's texture, in 7 of 38 voices - every one of them
    /// carrying a noise layer. The wagon's roll was worst at 6.29x, then the
    /// runabout's hum at 4.22x (the four buckets #1387 was filed on), the
    /// sail every sloop and longship wears at 3.35x, the junk's battens at
    /// 2.25x and the scow's lap at 2.21x. WHICH buckets fail is the dice:
    /// the bucket seeds the noise, which is why this walks every one.
    ///
    /// THE YARDSTICK HAS A CEILING OF 1.0 BY CONSTRUCTION, so this asks
    /// 1.05x and not `seam <= inner`. Past a fade the seam is an ORDINARY
    /// step of a continuous signal, and an ordinary step can be the largest
    /// in the loop: a clean voice that happens to start on its steepest slope
    /// already sits at 0.97-1.00 as shipped, and one went 0.71 -> 1.01 under
    /// the fade without a defect in it. Measured over all 266 afterwards:
    /// worst 1.008.
    #[test]
    fn every_avatar_voice_meets_itself_at_the_loop_seam() {
        // One bake each over the DISTINCT patches - 413 of the 2142 labelled
        // pairs, since a drive's voice is the same graph on every chassis
        // that carries it. Timed in one binary before it was written this
        // wide: 1.0 s at test-release, 7.9 s under the plain `cargo test`
        // the --lib gate runs. The alternative was to walk only the patches
        // holding a noise source, which are the only ones a sum-to-one fade
        // can move at all; at 7.9 s the whole census is worth its seat,
        // because a voice ACQUIRING a noise layer is exactly the change that
        // would reopen this.
        let mut seen = std::collections::BTreeSet::new();
        let mut worst = (0.0f32, String::new());
        for (label, patch) in every_voice() {
            if !seen.insert(format!("{patch:?}")) {
                continue;
            }
            let (wav, _) = crate::sound_bake::bake_construct_wav_bytes(
                &SovereignAudioConfig::from_patch(&patch),
            )
            .expect("a patch bakes");
            // Mono 16-bit PCM behind a 44-byte header.
            let s: Vec<f32> = wav[44..]
                .as_chunks::<2>()
                .0
                .iter()
                .map(|b| f32::from(i16::from_le_bytes(*b)) / 32_768.0)
                .collect();
            let inner = s
                .windows(2)
                .map(|p| (p[1] - p[0]).abs())
                .fold(0.0f32, f32::max);
            let ratio = (s[0] - s[s.len() - 1]).abs() / inner.max(1e-9);
            if ratio > worst.0 {
                worst = (ratio, label);
            }
        }
        assert_eq!(seen.len(), 413, "the census walked 413 distinct patches");
        assert!(
            worst.0 <= 1.05,
            "{}: the seam steps {:.2}x the largest step inside its own loop",
            worst.1,
            worst.0
        );
    }

    /// The seam fade's law SUMS TO ONE, so a purely tonal voice comes out of
    /// it unchanged (#1387): the cyclecar's whine, which is nothing but
    /// pitches (#1376), and the rover's gear whirr, a banded saw over a body
    /// note (#1378), on every detune bucket.
    ///
    /// Every rate in a voice closes its loop (#1385), so the tail past the
    /// loop's end is the SAME waveform as the loop's head - correlated, and
    /// correlated signals sum in AMPLITUDE. `g x + (1 - g) x` is `x`, so
    /// gains that sum to one leave the periodic part exact; an equal-power
    /// pair, which is what #1387 was filed asking for, peaks at 1.41 and
    /// leaves the faded window 2.0-2.3 dB hot on every tonal patch - a new
    /// swell once a second on all 266 voices to fix the 19 that ticked.
    ///
    /// THE LEVEL IS THE HALF THAT DISCRIMINATES THE LAW; the samples are the
    /// half that says the voice is untouched. The few LSB that do move are
    /// the patch's own residual settling, not the law's doing: the tail is a
    /// second further from a cold filter than the head is, and an
    /// equal-power fade would carry that drift too, on top of its 2 dB.
    #[test]
    fn a_sum_to_one_seam_fade_leaves_a_tonal_voice_alone() {
        for (drive, what) in [
            (Propulsion::Electric, "the cyclecar's whine"),
            (Propulsion::Servo, "the rover's gear whirr"),
        ] {
            for bucket in 0..DETUNE_BUCKETS {
                let patch =
                    driven_voice_patch(AvatarVoice::Drive, ChassisFamily::Skiff, drive, bucket)
                        .expect("a drive voice");
                let config = SovereignAudioConfig::from_patch(&patch);
                let faded = crate::sound_bake::bake_construct_wav_bytes(&config)
                    .expect("a patch bakes")
                    .0;
                let unfaded = bake_with_no_seam_fade(&config);
                let pcm = |wav: &[u8]| -> Vec<i32> {
                    wav[44..]
                        .as_chunks::<2>()
                        .0
                        .iter()
                        .map(|b| i32::from(i16::from_le_bytes(*b)))
                        .collect()
                };
                // The faded window: 10 ms at 22.05 kHz, at the loop's head.
                let window = (crate::sound_bake::CONSTRUCT_PATCH_LOOP_FADE_SECS
                    * crate::sound_bake::CONSTRUCT_PATCH_SAMPLE_RATE as f32)
                    as usize;
                let (a, b) = (pcm(&unfaded), pcm(&faded));
                let moved = a[..window]
                    .iter()
                    .zip(&b[..window])
                    .map(|(x, y)| x.abs_diff(*y))
                    .max()
                    .expect("the window holds samples");
                assert!(
                    moved <= 16,
                    "{what}, bucket {bucket}: the fade moved a tonal voice by {moved} LSB \
                     (measured 1-11 across both voices)"
                );
                let rms = |v: &[i32]| {
                    (v.iter().map(|x| f64::from(*x) * f64::from(*x)).sum::<f64>() / v.len() as f64)
                        .sqrt()
                };
                let db = 20.0 * (rms(&b[..window]) / rms(&a[..window]).max(1e-9)).log10();
                assert!(
                    db.abs() <= 0.25,
                    "{what}, bucket {bucket}: the faded window came out {db:+.2} dB \
                     (measured within 0.002 dB; an equal-power crossfade gives +2.0 to +2.3)"
                );
            }
        }
    }

    /// The same construct bake with the seam fade turned off - the loop
    /// exactly as it was before #1387, for a test that needs the before as
    /// well as the after.
    fn bake_with_no_seam_fade(config: &SovereignAudioConfig) -> Vec<u8> {
        let Some(gen_jobs::AudioBakeJob::Patch {
            patch,
            sample_rate,
            duration_secs,
            warmup_secs,
            ..
        }) = crate::sound_bake::construct_bake_job(config, false)
        else {
            panic!("a patch config bakes a Patch job");
        };
        match gen_jobs::GenJob::AudioBake(gen_jobs::AudioBakeJob::Patch {
            patch,
            sample_rate,
            duration_secs,
            warmup_secs,
            loop_fade_secs: 0.0,
        })
        .run()
        {
            gen_jobs::GenResult::Audio(bytes) => bytes,
            _ => panic!("an audio job bakes audio"),
        }
    }

    /// A craft under sail makes no engine note (#1383, owner decision C1):
    /// her voice holds no oscillator at all, on any family or bucket - the
    /// wash and the rig wind are noise. And it is still real sound. A junk
    /// sails too (#1371): her batten creak is noise over the same wash.
    #[test]
    fn a_sailing_craft_voice_holds_no_oscillator() {
        for drive in [Propulsion::Sail, Propulsion::Battened] {
            for family in ChassisFamily::ALL {
                for bucket in 0..DETUNE_BUCKETS {
                    let patch = driven_voice_patch(AvatarVoice::Drive, family, drive, bucket)
                        .expect("a drive voice");
                    assert!(
                        oscillators(&patch).is_empty(),
                        "{family:?} {drive:?}, bucket {bucket}: {:?}",
                        oscillators(&patch)
                    );
                    assert_audible(&patch, &format!("{family:?} {drive:?}"));
                }
            }
        }
    }

    /// A luminous boat under sail mixes the sail under her neon or arcane
    /// voice, not an engine: the only oscillators in her graph are the
    /// luminous voice's own - exactly as many as the same voice carries pure,
    /// on a humanoid.
    #[test]
    fn a_luminous_sailing_boat_holds_only_the_luminous_voices_oscillators() {
        for voice in [AvatarVoice::NeonBuzz, AvatarVoice::ArcaneShimmer] {
            let boat = driven_voice_patch(voice, ChassisFamily::Boat, Propulsion::Sail, 0).unwrap();
            let pure =
                driven_voice_patch(voice, ChassisFamily::Humanoid, Propulsion::Engine, 0).unwrap();
            assert_eq!(
                oscillators(&boat),
                oscillators(&pure),
                "{voice:?}: a sailing boat carries an oscillator the luminous voice does not"
            );
            assert!(
                boat.graph.nodes.len() > pure.graph.nodes.len(),
                "{voice:?}: the sail wash is missing from under the luminous voice"
            );
        }
    }

    /// The voice follows the DRAWN craft (#1383), in both directions: a
    /// boat seed is under power exactly when it is drawn as a runabout
    /// (#1372), whose drive voice hums; poled exactly when it is drawn as a
    /// scow (#1373), whose lap and creak are noise; under steam exactly when
    /// it is drawn as a steam tug (#1370), whose thump is a pitch under the
    /// chuff; under battened sail exactly when it is drawn as a junk
    /// (#1371), whose creak is noise; and every other boat seed - the SLOOPS
    /// and the LONGSHIPS - sails, on a patch with no oscillator in it.
    ///
    /// The sailing group used to count the seeds in it whose pick nothing
    /// drew, and assert that count was zero. Since #1382 collapsed the
    /// builder seam there is no unbuilt state left to count. What the group
    /// still guards is that it is a real PAIR rather than the sloop alone, so
    /// the `_ => Propulsion::Sail` arm is answering for more than one type -
    /// keying the voice to the FAMILY would get every other type wrong.
    #[test]
    fn a_boat_is_driven_as_the_craft_she_is_drawn_as() {
        use crate::seeded::BoatType;
        let (mut launches, mut scows, mut tugs, mut junks, mut sailing) = (0, 0, 0, 0, 0);
        let mut sails: Vec<BoatType> = Vec::new();
        for s in (0u64..400).filter(|&s| ChassisFamily::for_seed(s) == ChassisFamily::Boat) {
            let picked = BoatType::for_seed(s);
            let drive = drive_of(ChassisFamily::Boat, s);
            assert_eq!(
                drive,
                match picked {
                    BoatType::Runabout => Propulsion::Engine,
                    BoatType::Scow => Propulsion::Poled,
                    BoatType::SteamTug => Propulsion::Steam,
                    BoatType::Junk => Propulsion::Battened,
                    _ => Propulsion::Sail,
                },
                "seed {s} ({picked:?})"
            );
            let patch = voice_patch(AvatarVoice::Drive, ChassisFamily::Boat, s).unwrap();
            match picked {
                BoatType::Runabout => {
                    launches += 1;
                    assert!(
                        !oscillators(&patch).is_empty(),
                        "runabout seed {s} is silent of her engine"
                    );
                }
                BoatType::Scow => {
                    scows += 1;
                    assert!(oscillators(&patch).is_empty(), "scow seed {s} hums");
                }
                BoatType::SteamTug => {
                    tugs += 1;
                    assert!(
                        !oscillators(&patch).is_empty(),
                        "tug seed {s} is silent of her engine's thump"
                    );
                }
                BoatType::Junk => {
                    junks += 1;
                    assert!(oscillators(&patch).is_empty(), "junk seed {s} hums");
                }
                _ => {
                    sailing += 1;
                    if !sails.contains(&picked) {
                        sails.push(picked);
                    }
                    assert!(oscillators(&patch).is_empty(), "boat seed {s} hums");
                }
            }
        }
        assert!(
            launches > 5 && scows > 5 && tugs > 5 && junks > 5 && sailing > 5,
            "{launches} runabouts, {scows} scows, {tugs} tugs, {junks} junks, {sailing} \
             sailing"
        );
        // And the sailing group is the PAIR it is meant to be, not the sloop
        // alone - see the doc comment.
        sails.sort_by_key(|t| format!("{t:?}"));
        assert_eq!(
            sails,
            [BoatType::Longship, BoatType::Sloop],
            "the sailing arm answers for {sails:?}, not for both sailing types"
        );
    }

    #[test]
    fn each_family_drive_bakes_to_real_sound() {
        for (family, drive) in [
            (ChassisFamily::Boat, Propulsion::Sail),
            (ChassisFamily::Boat, Propulsion::Engine),
            (ChassisFamily::Airship, Propulsion::Engine),
            (ChassisFamily::Skiff, Propulsion::Engine),
            (ChassisFamily::Skiff, Propulsion::Rolling),
            (ChassisFamily::Boat, Propulsion::Poled),
            (ChassisFamily::Boat, Propulsion::Steam),
            (ChassisFamily::Skiff, Propulsion::AirCooled),
            (ChassisFamily::Skiff, Propulsion::Electric),
            (ChassisFamily::Boat, Propulsion::Battened),
            (ChassisFamily::Skiff, Propulsion::Diesel),
            (ChassisFamily::Skiff, Propulsion::Servo),
            (ChassisFamily::Helicopter, Propulsion::Turbine),
            (ChassisFamily::Airplane, Propulsion::Propeller),
            (ChassisFamily::Helicopter, Propulsion::PistonRotor),
            (ChassisFamily::Airplane, Propulsion::Radial),
            (ChassisFamily::Airplane, Propulsion::TwinRadial),
            (ChassisFamily::Helicopter, Propulsion::CoaxialTurbine),
            (ChassisFamily::Airplane, Propulsion::ElectricProp),
        ] {
            let patch = driven_voice_patch(AvatarVoice::Drive, family, drive, 3).expect("a drive");
            assert_audible(&patch, &format!("{family:?} {drive:?}"));
        }
    }

    #[test]
    fn luminous_vehicle_voices_bake_with_drive_underneath() {
        // A luminous *vehicle* carries its drive mixed in; a luminous
        // humanoid stays pure. Both must bake to sound, and the vehicle's
        // graph is strictly larger (the extra drive + mix nodes).
        for voice in [AvatarVoice::NeonBuzz, AvatarVoice::ArcaneShimmer] {
            let vehicle = voice_patch(voice, ChassisFamily::Skiff, 3).expect("vehicle voice");
            let humanoid = voice_patch(voice, ChassisFamily::Humanoid, 3).expect("humanoid voice");
            assert_audible(&vehicle, &format!("{voice:?} skiff"));
            assert_audible(&humanoid, &format!("{voice:?} humanoid"));
            assert!(
                vehicle.graph.nodes.len() > humanoid.graph.nodes.len(),
                "{voice:?}: vehicle should carry a drive under the luminous voice"
            );
        }
    }

    #[test]
    fn the_family_drives_are_distinct() {
        // The nineteen drive voices - sail, motor boat, rotor, putter,
        // wagon, scow, tug, buggy, cyclecar, junk, armoured car, rover,
        // helicopter, airplane, trainer, biplane, twin, coaxial, racer - are genuinely
        // different voices, not one shared hum. It is what
        // separates the buggy's square from the armoured car's, which a "has
        // a square" claim no longer can (#1375), and the rover's banded saw
        // from the putter's (#1378).
        let baked: Vec<Vec<f32>> = [
            (ChassisFamily::Boat, Propulsion::Sail),
            (ChassisFamily::Boat, Propulsion::Engine),
            (ChassisFamily::Airship, Propulsion::Engine),
            (ChassisFamily::Skiff, Propulsion::Engine),
            (ChassisFamily::Skiff, Propulsion::Rolling),
            (ChassisFamily::Boat, Propulsion::Poled),
            (ChassisFamily::Boat, Propulsion::Steam),
            (ChassisFamily::Skiff, Propulsion::AirCooled),
            (ChassisFamily::Skiff, Propulsion::Electric),
            (ChassisFamily::Boat, Propulsion::Battened),
            (ChassisFamily::Skiff, Propulsion::Diesel),
            (ChassisFamily::Skiff, Propulsion::Servo),
            (ChassisFamily::Helicopter, Propulsion::Turbine),
            (ChassisFamily::Airplane, Propulsion::Propeller),
            (ChassisFamily::Helicopter, Propulsion::PistonRotor),
            (ChassisFamily::Airplane, Propulsion::Radial),
            (ChassisFamily::Airplane, Propulsion::TwinRadial),
            (ChassisFamily::Helicopter, Propulsion::CoaxialTurbine),
            (ChassisFamily::Airplane, Propulsion::ElectricProp),
        ]
        .iter()
        .map(|&(family, drive)| {
            let patch = driven_voice_patch(AvatarVoice::Drive, family, drive, 3).unwrap();
            bake(&patch, 22_050, 0.3)
        })
        .collect();
        for i in 0..baked.len() {
            for j in i + 1..baked.len() {
                assert_ne!(baked[i], baked[j], "drives {i} and {j} are identical");
            }
        }
    }

    #[test]
    fn detune_is_bounded_and_bucketed() {
        for bucket in 0..DETUNE_BUCKETS {
            let f = detune_factor(bucket);
            assert!((0.97..=1.03).contains(&f), "detune {f} out of ±3%");
        }
        // Every seed lands in a valid bucket.
        for s in 0u64..500 {
            assert!(detune_bucket(s) < DETUNE_BUCKETS);
        }
    }

    /// Rounding to whole hertz (#1385) keeps the detune audible: the motor
    /// boat's 40 Hz still spreads over three pitches across the buckets, and
    /// the skiff's 78 Hz over five - the dune buggy's 29 Hz firing note
    /// (#1374) over three, the cyclecar's 330 Hz whine (#1376) over five, the
    /// armoured car's 33 Hz block note (#1375), over three, the airplane's
    /// 31 Hz flat four (#1617) over three, and the biplane's 26 Hz radial
    /// (#1623), the lowest tonal drive in the fleet now, over three.
    ///
    /// And the rover's 150 Hz gear tone (#1378) over five - which is
    /// measured HERE, through [`hz`]'s own f32 arithmetic, rather than
    /// worked out by hand: 150 x 0.99 and 150 x 1.03 land on exact .5 ties,
    /// where f32's `round` goes half AWAY FROM ZERO (149, 155) and a
    /// language that rounds half to even writes 148 and 154 instead. Hers is
    /// the first base in the fleet that is an odd multiple of 25, and so the
    /// first that can tie at all.
    #[test]
    fn whole_hertz_keeps_the_detune_spread() {
        for (family, base, fewest) in [
            (ChassisFamily::Boat, 40.0, 3),
            (ChassisFamily::Airship, 52.0, 5),
            (ChassisFamily::Skiff, 78.0, 5),
            (ChassisFamily::Skiff, 29.0, 3),
            (ChassisFamily::Skiff, 330.0, 5),
            (ChassisFamily::Skiff, 33.0, 3),
            (ChassisFamily::Skiff, 150.0, 5),
            (ChassisFamily::Helicopter, 620.0, 7),
            (ChassisFamily::Airplane, 31.0, 3),
            (ChassisFamily::Airplane, 26.0, 3),
        ] {
            let mut pitches: Vec<i32> = (0..DETUNE_BUCKETS)
                .map(|b| hz(base, detune_factor(b)) as i32)
                .collect();
            pitches.dedup();
            assert!(
                pitches.len() >= fewest,
                "{family:?}: {pitches:?} over {DETUNE_BUCKETS} buckets"
            );
        }
    }

    /// The skiff's voice follows the DRAWN craft (#1377), in both
    /// directions: every seed drawn as a wagon rolls, on a patch with no
    /// oscillator in it, and no other skiff seed does - they have engines -
    /// which is what keying the voice to the family would get wrong.
    #[test]
    fn a_skiff_rolls_exactly_when_it_is_drawn_as_a_wagon() {
        use crate::seeded::SkiffType;
        let (mut wagons, mut others) = (0, 0);
        for s in (0u64..400).filter(|&s| ChassisFamily::for_seed(s) == ChassisFamily::Skiff) {
            let wagon = SkiffType::for_seed(s) == SkiffType::Wagon;
            let drive = drive_of(ChassisFamily::Skiff, s);
            assert_eq!(drive == Propulsion::Rolling, wagon, "seed {s}: {drive:?}");
            if wagon {
                wagons += 1;
                let patch = voice_patch(AvatarVoice::Drive, ChassisFamily::Skiff, s).unwrap();
                assert!(oscillators(&patch).is_empty(), "wagon seed {s} hums");
            } else {
                others += 1;
            }
        }
        assert!(
            wagons > 10 && others > 10,
            "{wagons} wagons, {others} others"
        );
    }

    /// And the dune buggy's (#1374), both ways: every seed drawn as a buggy
    /// clatters - her voice carries the square of her 29 Hz FIRING NOTE - and
    /// no other skiff seed is air-cooled. Since #1378 every skiff seed draws
    /// its own type, so the others carry five real machines' drives rather
    /// than a group of roadster stand-ins.
    ///
    /// The note rather than the oscillator KIND, since #1375: the armoured
    /// car's diesel is a square too - a 33 Hz block note under a hard lowpass,
    /// with none of the buggy's banded clatter over it - so a bare "carries a
    /// square" claim names two craft now. Both halves are asked: the firing
    /// note is the buggy's alone, and a square at all belongs to one of those
    /// two types and nothing else.
    #[test]
    fn a_skiff_clatters_exactly_when_it_is_drawn_as_a_buggy() {
        use crate::seeded::SkiffType;
        let (mut buggies, mut others, mut squares) = (0, 0, 0);
        for s in (0u64..600).filter(|&s| ChassisFamily::for_seed(s) == ChassisFamily::Skiff) {
            let picked = SkiffType::for_seed(s);
            let buggy = picked == SkiffType::DuneBuggy;
            let drive = drive_of(ChassisFamily::Skiff, s);
            assert_eq!(drive == Propulsion::AirCooled, buggy, "seed {s}: {drive:?}");
            let patch = voice_patch(AvatarVoice::Drive, ChassisFamily::Skiff, s).unwrap();
            let oscs = oscillators(&patch);
            let firing = oscs.iter().any(|k| {
                matches!(k, NodeKind::Square(o) if o.freq_hz == hz(29.0, detune_factor(detune_bucket(s))))
            });
            assert_eq!(firing, buggy, "seed {s}: a 29 Hz firing note is {firing}");
            let square = oscs.iter().any(|k| matches!(k, NodeKind::Square(_)));
            let armoured = picked == SkiffType::ArmouredCar;
            assert_eq!(
                square,
                buggy || armoured,
                "seed {s} ({picked:?}): a square oscillator is {square}"
            );
            squares += usize::from(square && armoured);
            if buggy {
                buggies += 1;
            } else {
                others += 1;
            }
        }
        assert!(
            buggies > 10 && others > 10 && squares > 0,
            "{buggies} buggies, {others} others, {squares} armoured cars on a block note"
        );
    }

    /// And the armoured car's (#1375), both ways: every seed drawn as one
    /// rumbles - her voice is a 33 Hz block note under a hard lowpass, tonal
    /// only, with no noise in the graph at all - and no other skiff seed is a
    /// diesel. The rover picks that used to be drawn as roadsters and keep
    /// the putter are her own machines now, under a servo (#1378).
    #[test]
    fn a_skiff_rumbles_exactly_when_it_is_drawn_as_an_armoured_car() {
        use crate::seeded::SkiffType;
        let (mut cars, mut others) = (0, 0);
        for s in (0u64..600).filter(|&s| ChassisFamily::for_seed(s) == ChassisFamily::Skiff) {
            let car = SkiffType::for_seed(s) == SkiffType::ArmouredCar;
            let drive = drive_of(ChassisFamily::Skiff, s);
            assert_eq!(drive == Propulsion::Diesel, car, "seed {s}: {drive:?}");
            let patch = voice_patch(AvatarVoice::Drive, ChassisFamily::Skiff, s).unwrap();
            let block = oscillators(&patch).iter().any(|k| {
                matches!(k, NodeKind::Square(o) if o.freq_hz == hz(33.0, detune_factor(detune_bucket(s))))
            });
            assert_eq!(block, car, "seed {s}: a 33 Hz block note is {block}");
            if car {
                // Tonal only: nothing in her graph is noise, which is why she
                // can never step at the loop seam.
                assert!(
                    !patch
                        .graph
                        .nodes
                        .iter()
                        .any(|n| matches!(n.kind, NodeKind::WhiteNoise(_))),
                    "seed {s}: a noise layer under the diesel"
                );
                cars += 1;
            } else {
                others += 1;
            }
        }
        assert!(
            cars > 5 && others > 10,
            "{cars} armoured cars, {others} others"
        );
    }

    /// And the cyclecar's (#1376), both ways: every seed drawn as a cyclecar
    /// is electric and whines - her voice's oscillators are sines and nothing
    /// else, the 330 Hz whine among them - and no other skiff seed is
    /// electric. Since #1378 nothing is drawn as a stand-in roadster, and
    /// the rover's gear whirr is a SAWTOOTH, so it can never be taken for
    /// this one.
    #[test]
    fn a_skiff_hums_exactly_when_it_is_drawn_as_a_cyclecar() {
        use crate::seeded::SkiffType;
        let (mut cyclecars, mut others) = (0, 0);
        for s in (0u64..600).filter(|&s| ChassisFamily::for_seed(s) == ChassisFamily::Skiff) {
            let cyclecar = SkiffType::for_seed(s) == SkiffType::Cyclecar;
            let drive = drive_of(ChassisFamily::Skiff, s);
            assert_eq!(
                drive == Propulsion::Electric,
                cyclecar,
                "seed {s}: {drive:?}"
            );
            let patch = voice_patch(AvatarVoice::Drive, ChassisFamily::Skiff, s).unwrap();
            let oscs = oscillators(&patch);
            let whines = !oscs.is_empty()
                && oscs.iter().all(|k| matches!(k, NodeKind::Sine(_)))
                && oscs.iter().any(|k| {
                    matches!(k, NodeKind::Sine(o) if o.freq_hz == hz(330.0, detune_factor(detune_bucket(s))))
                });
            assert_eq!(whines, cyclecar, "seed {s}: a motor whine is {whines}");
            if cyclecar {
                cyclecars += 1;
            } else {
                others += 1;
            }
        }
        assert!(
            cyclecars > 5 && others > 10,
            "{cyclecars} cyclecars, {others} others"
        );
    }

    /// And the rover's (#1378), both ways: every seed drawn as a rover
    /// whirrs - her voice carries the SAWTOOTH of her 150 Hz GEAR TONE - and
    /// no other skiff seed drives a servo. She is the sixth and last skiff
    /// type, so between this test and the four beside it every skiff seed's
    /// drive is now named by the machine that is actually drawn, with no
    /// group of stand-in roadsters left over.
    ///
    /// And NO SQUARE anywhere in her graph, which is what keeps the claim
    /// `a_skiff_clatters_exactly_when_it_is_drawn_as_a_buggy` makes true: "a
    /// square belongs to the buggy or the armoured car and nothing else"
    /// would have been quietly broken by a third type built on one. Nor any
    /// NOISE, which is why she can never step at the one-second loop seam.
    #[test]
    fn a_skiff_whirrs_exactly_when_it_is_drawn_as_a_rover() {
        use crate::seeded::SkiffType;
        let (mut rovers, mut others) = (0, 0);
        for s in (0u64..600).filter(|&s| ChassisFamily::for_seed(s) == ChassisFamily::Skiff) {
            let rover = SkiffType::for_seed(s) == SkiffType::Rover;
            let drive = drive_of(ChassisFamily::Skiff, s);
            assert_eq!(drive == Propulsion::Servo, rover, "seed {s}: {drive:?}");
            let patch = voice_patch(AvatarVoice::Drive, ChassisFamily::Skiff, s).unwrap();
            let gear = oscillators(&patch).iter().any(|k| {
                matches!(k, NodeKind::Sawtooth(o) if o.freq_hz == hz(150.0, detune_factor(detune_bucket(s))))
            });
            assert_eq!(gear, rover, "seed {s}: a 150 Hz gear tone is {gear}");
            if rover {
                assert!(
                    !oscillators(&patch)
                        .iter()
                        .any(|k| matches!(k, NodeKind::Square(_))),
                    "seed {s}: a square oscillator under the gear whirr"
                );
                assert!(
                    !patch.graph.nodes.iter().any(|n| matches!(
                        n.kind,
                        NodeKind::WhiteNoise(_) | NodeKind::PinkNoise(_) | NodeKind::BrownNoise(_)
                    )),
                    "seed {s}: a noise layer under the gear whirr"
                );
                rovers += 1;
            } else {
                others += 1;
            }
        }
        assert!(
            rovers > 5 && others > 10,
            "{rovers} rovers, {others} others"
        );
    }

    /// A rolling craft trails neither exhaust nor steam, and keeps every
    /// other aura (#1377); nor does an electric one (#1376), nor a SERVO
    /// (#1378) - six wheel motors have no more of a pipe than one does. No
    /// other drive loses any: a diesel keeps all three of hers (#1375). A
    /// boiler turns the wake floor to steam (#1370), and an air-cooled
    /// engine turns a picked steam into her exhaust (#1374) - the buggy's,
    /// the airplane's and the trainer's; no other drive changes one.
    #[test]
    fn only_a_rolling_electric_or_servo_craft_drops_exhaust_and_steam() {
        use crate::seeded::ParticleAura as A;
        let all = [
            A::None,
            A::Steam,
            A::NeonHaze,
            A::Thruster,
            A::ArcaneMotes,
            A::Embers,
            A::Wake,
            A::Vent,
            A::Exhaust,
        ];
        for drive in DRIVES {
            for aura in all {
                let drawn = drawn_aura(aura, drive);
                let dropped = matches!(
                    drive,
                    Propulsion::Rolling
                        | Propulsion::Electric
                        | Propulsion::Servo
                        | Propulsion::ElectricProp
                ) && matches!(aura, A::Exhaust | A::Steam);
                // A boiler smokes over a family floor: a tug's wake, a
                // steam dirigible's vent (#1659).
                let promoted = drive == Propulsion::Steam && matches!(aura, A::Wake | A::Vent);
                let folded = matches!(
                    drive,
                    Propulsion::AirCooled
                        | Propulsion::Propeller
                        | Propulsion::PistonRotor
                        | Propulsion::Radial
                        | Propulsion::TwinRadial
                ) && aura == A::Steam;
                assert_eq!(
                    drawn,
                    if dropped {
                        A::None
                    } else if promoted {
                        A::Steam
                    } else if folded {
                        A::Exhaust
                    } else {
                        aura
                    },
                    "{aura:?} under {drive:?}"
                );
            }
        }
    }

    /// A drawn tug always smokes (#1370, owner decision 2): no seed drawn as
    /// a steam tug under 3000 trails a wake. Her boiler promotes the wake
    /// floor her style picked - a ModernCity tug's - to steam, and the
    /// boiler themes' own steam and embers stand. Asked of the emitter the
    /// record actually carries, by its recipe, so the promotion is proved on
    /// the tree and not only in [`drawn_aura`].
    #[test]
    fn a_steam_tug_never_trails_a_wake() {
        use crate::seeded::BoatType;
        // A recipe's fingerprint: its sprite's sizes and colours, which
        // neither the mount, the intensity nor the seed moves.
        let recipe = |g: &Generator| match &g.kind {
            GeneratorKind::ParticleSystem(p) => Some((p.start_size, p.end_size, p.start_color)),
            _ => None,
        };
        let of = |aura| {
            aura_emitter(
                aura,
                [0.0; 3],
                [0.0; 3],
                ChassisFamily::Boat,
                1.0,
                0u64.into(),
            )
            .as_ref()
            .and_then(recipe)
            .expect("a recipe")
        };
        let (wake, steam, embers) = (
            of(ParticleAura::Wake),
            of(ParticleAura::Steam),
            of(ParticleAura::Embers),
        );
        let (mut tugs, mut promoted) = (0, 0);
        for s in (0u64..3000).filter(|&s| {
            ChassisFamily::for_seed(s) == ChassisFamily::Boat
                && BoatType::for_seed(s) == BoatType::SteamTug
        }) {
            let (record, _) = super::super::build_for_seed(s);
            let tree = record.visuals().expect("a boat is an assembled tree");
            let fx: Vec<_> = tree.children.iter().filter_map(recipe).collect();
            assert_eq!(fx.len(), 1, "seed {s} carries {} emitters", fx.len());
            assert_ne!(fx[0], wake, "tug seed {s} trails a wake");
            assert!(
                fx[0] == steam || fx[0] == embers,
                "tug seed {s} trails neither steam nor embers"
            );
            promoted += usize::from(AvatarFx::for_seed(s).aura == ParticleAura::Wake);
            tugs += 1;
        }
        assert!(
            tugs > 30 && promoted > 0,
            "{tugs} tugs under 3000, {promoted} of them promoted from a wake"
        );
    }

    /// No drawn dune buggy steams (#1374, owner decision 5): an air-cooled
    /// engine has no radiator, so a Roadside buggy's picked steam is drawn as
    /// her exhaust and every buggy under 3000 trails the exhaust wisp or a
    /// frontier theme's embers. Asked of the emitter the record carries, by
    /// its recipe, as the tug's wake is - so the fold is proved on the tree
    /// and not only in [`drawn_aura`].
    #[test]
    fn a_dune_buggy_never_trails_steam() {
        use crate::seeded::SkiffType;
        let recipe = |g: &Generator| match &g.kind {
            GeneratorKind::ParticleSystem(p) => Some((p.start_size, p.end_size, p.start_color)),
            _ => None,
        };
        let of = |aura| {
            aura_emitter(
                aura,
                [0.0; 3],
                [0.0; 3],
                ChassisFamily::Skiff,
                1.0,
                0u64.into(),
            )
            .as_ref()
            .and_then(recipe)
            .expect("a recipe")
        };
        let (steam, exhaust, embers) = (
            of(ParticleAura::Steam),
            of(ParticleAura::Exhaust),
            of(ParticleAura::Embers),
        );
        let (mut buggies, mut folded) = (0, 0);
        for s in (0u64..4000).filter(|&s| {
            ChassisFamily::for_seed(s) == ChassisFamily::Skiff
                && SkiffType::for_seed(s) == SkiffType::DuneBuggy
        }) {
            let (record, _) = super::super::build_for_seed(s);
            let tree = record.visuals().expect("a skiff is an assembled tree");
            let fx: Vec<_> = tree.children.iter().filter_map(recipe).collect();
            assert_eq!(fx.len(), 1, "seed {s} carries {} emitters", fx.len());
            assert_ne!(fx[0], steam, "buggy seed {s} trails steam");
            assert!(
                fx[0] == exhaust || fx[0] == embers,
                "buggy seed {s} trails neither exhaust nor embers"
            );
            folded += usize::from(AvatarFx::for_seed(s).aura == ParticleAura::Steam);
            buggies += 1;
        }
        // Walked to 4000 since the airplane took the second sixth (#1617):
        // 62 under 3000 then, 87 when the helicopter alone had a sixth
        // (#1614) and 104 before either.
        assert!(
            buggies > 70 && folded > 0,
            "{buggies} buggies under 4000, {folded} of them folded from steam"
        );
    }

    /// The helicopter's chop is her drawn rotor's blade pass (#1614): every
    /// LFO in her turbine voice, on every detune bucket, runs at the rate
    /// her two blades pass at - so what is heard is what is seen, and a
    /// rotor turned faster takes its chop with it.
    #[test]
    fn a_helicopters_chop_is_her_rotors_blade_pass() {
        use super::super::helicopters::UTILITY_BLADE_PASS_HZ as BLADE_PASS_HZ;
        for bucket in 0..DETUNE_BUCKETS {
            let patch = driven_voice_patch(
                AvatarVoice::Drive,
                ChassisFamily::Helicopter,
                Propulsion::Turbine,
                bucket,
            )
            .expect("a drive voice");
            let rates: Vec<f32> = patch
                .graph
                .nodes
                .iter()
                .filter_map(|n| match &n.kind {
                    NodeKind::Lfo(l) => Some(l.rate_hz),
                    _ => None,
                })
                .collect();
            assert_eq!(rates, [BLADE_PASS_HZ; 2], "bucket {bucket}");
        }
    }

    /// The trainer's slap is her drawn rotor's blade pass (#1621): both
    /// LFOs in her piston voice, on every detune bucket, run at the rate her
    /// two blades pass at - five times a second, slower than the utility's
    /// six, so the two helicopters do not chop alike.
    #[test]
    fn a_trainers_slap_is_her_rotors_blade_pass() {
        use super::super::helicopters::{TRAINER_BLADE_PASS_HZ, UTILITY_BLADE_PASS_HZ};
        assert_eq!(TRAINER_BLADE_PASS_HZ, 5.0);
        assert_ne!(TRAINER_BLADE_PASS_HZ, UTILITY_BLADE_PASS_HZ);
        for bucket in 0..DETUNE_BUCKETS {
            let patch = driven_voice_patch(
                AvatarVoice::Drive,
                ChassisFamily::Helicopter,
                Propulsion::PistonRotor,
                bucket,
            )
            .expect("a drive voice");
            let rates: Vec<f32> = patch
                .graph
                .nodes
                .iter()
                .filter_map(|n| match &n.kind {
                    NodeKind::Lfo(l) => Some(l.rate_hz),
                    _ => None,
                })
                .collect();
            assert_eq!(rates, [TRAINER_BLADE_PASS_HZ; 2], "bucket {bucket}");
        }
    }

    /// The airplane's thrum is her drawn airscrew's blade pass at her
    /// cruise (#1617): the one LFO in her propeller voice, on every detune
    /// bucket, runs at the rate her two blades pass at when her airscrew
    /// turns at the ceiling a spin is held to - so what is heard flying is
    /// what is seen.
    #[test]
    fn an_airplanes_thrum_is_her_airscrews_blade_pass() {
        use super::super::airplanes::BLADE_PASS_HZ;
        for bucket in 0..DETUNE_BUCKETS {
            let patch = driven_voice_patch(
                AvatarVoice::Drive,
                ChassisFamily::Airplane,
                Propulsion::Propeller,
                bucket,
            )
            .expect("a drive voice");
            let rates: Vec<f32> = patch
                .graph
                .nodes
                .iter()
                .filter_map(|n| match &n.kind {
                    NodeKind::Lfo(l) => Some(l.rate_hz),
                    _ => None,
                })
                .collect();
            assert_eq!(rates, [BLADE_PASS_HZ], "bucket {bucket}");
        }
    }

    /// The biplane's thrum is her drawn airscrew's blade pass flying (#1623
    /// Q-H), and her lope is the radial's twice a second: the two LFOs in
    /// her radial voice, on every detune bucket, run at those two rates - so
    /// what is heard flying is what is seen, and her engine beats as a
    /// radial does where the high-wing's flat four runs steady.
    #[test]
    fn a_biplanes_thrum_is_her_airscrews_blade_pass_under_a_radials_lope() {
        use super::super::airplanes::{BIPLANE_BLADE_PASS_HZ, BLADE_PASS_HZ};
        assert_eq!(BIPLANE_BLADE_PASS_HZ, 8.0);
        assert_eq!(
            BIPLANE_BLADE_PASS_HZ, BLADE_PASS_HZ,
            "the high-wing's airscrew"
        );
        for bucket in 0..DETUNE_BUCKETS {
            let patch = driven_voice_patch(
                AvatarVoice::Drive,
                ChassisFamily::Airplane,
                Propulsion::Radial,
                bucket,
            )
            .expect("a drive voice");
            let rates: Vec<f32> = patch
                .graph
                .nodes
                .iter()
                .filter_map(|n| match &n.kind {
                    NodeKind::Lfo(l) => Some(l.rate_hz),
                    _ => None,
                })
                .collect();
            assert_eq!(rates, [2.0, BIPLANE_BLADE_PASS_HZ], "bucket {bucket}");
        }
    }

    /// The twin's thrum is her drawn airscrews' blade pass flying (#1625
    /// Q-H), over two radials a hertz apart, which beat once a second: on
    /// every detune bucket her voice's one LFO runs at the blade pass - no
    /// lope, the beat being her uneven running - and her two sawtooths fire
    /// a whole hertz or two apart, never together.
    #[test]
    fn a_twins_thrum_is_her_airscrews_blade_pass_over_two_beating_radials() {
        use super::super::airplanes::TWIN_BLADE_PASS_HZ;
        assert_eq!(TWIN_BLADE_PASS_HZ, 8.0);
        for bucket in 0..DETUNE_BUCKETS {
            let patch = driven_voice_patch(
                AvatarVoice::Drive,
                ChassisFamily::Airplane,
                Propulsion::TwinRadial,
                bucket,
            )
            .expect("a drive voice");
            let (mut rates, mut fires) = (Vec::new(), Vec::new());
            for n in &patch.graph.nodes {
                match &n.kind {
                    NodeKind::Lfo(l) => rates.push(l.rate_hz),
                    NodeKind::Sawtooth(s) => fires.push(s.freq_hz),
                    _ => {}
                }
            }
            assert_eq!(rates, [TWIN_BLADE_PASS_HZ], "bucket {bucket}");
            assert_eq!(fires.len(), 2, "bucket {bucket}: {fires:?}");
            let beat = fires[1] - fires[0];
            assert!(
                (1.0..=2.0).contains(&beat) && beat.fract() == 0.0,
                "bucket {bucket}: her engines fire at {fires:?}"
            );
        }
    }

    /// The racer's thrum is her drawn airscrew's blade pass flying (#1629
    /// Q-H), under a motor's whine a fifth over the cyclecar's: on every
    /// detune bucket her voice's two LFOs are the whine's swell, once a
    /// second, and the thrum at her blade pass; and both her body and her
    /// whine sit over the cyclecar's own on the same bucket.
    #[test]
    fn a_racers_thrum_is_her_airscrews_blade_pass_under_a_motor_whine() {
        use super::super::airplanes::RACER_BLADE_PASS_HZ;
        assert_eq!(RACER_BLADE_PASS_HZ, 8.0);
        let tones = |family: ChassisFamily, drive: Propulsion, bucket: u32| {
            let patch = driven_voice_patch(AvatarVoice::Drive, family, drive, bucket)
                .expect("a drive voice");
            let (mut rates, mut sines) = (Vec::new(), Vec::new());
            for n in &patch.graph.nodes {
                match &n.kind {
                    NodeKind::Lfo(l) => rates.push(l.rate_hz),
                    NodeKind::Sine(s) => sines.push(s.freq_hz),
                    _ => {}
                }
            }
            rates.sort_by(f32::total_cmp);
            sines.sort_by(f32::total_cmp);
            (rates, sines)
        };
        for bucket in 0..DETUNE_BUCKETS {
            let (rates, whine) = tones(ChassisFamily::Airplane, Propulsion::ElectricProp, bucket);
            assert_eq!(rates, [1.0, RACER_BLADE_PASS_HZ], "bucket {bucket}");
            let (_, cyclecar) = tones(ChassisFamily::Skiff, Propulsion::Electric, bucket);
            assert!(
                whine[0] > cyclecar[0] && whine[1] > cyclecar[1],
                "bucket {bucket}: her whine {whine:?} under the cyclecar's {cyclecar:?}"
            );
        }
    }

    /// The coaxial's chop is her drawn rotors' (#1628 Q-H): on every detune
    /// bucket her voice's two gating saws run at their blades' crossings,
    /// twice her blade pass, and the saw that pairs them at the blade pass
    /// itself - so the slaps gallop in pairs at the rate her rotors are seen
    /// to turn.
    #[test]
    fn a_coaxials_chop_gallops_in_pairs_at_her_rotors_blade_pass() {
        use super::super::helicopters::COAXIAL_BLADE_PASS_HZ;
        assert_eq!(COAXIAL_BLADE_PASS_HZ, 9.0);
        for bucket in 0..DETUNE_BUCKETS {
            let patch = driven_voice_patch(
                AvatarVoice::Drive,
                ChassisFamily::Helicopter,
                Propulsion::CoaxialTurbine,
                bucket,
            )
            .expect("a drive voice");
            let rates: Vec<f32> = patch
                .graph
                .nodes
                .iter()
                .filter_map(|n| match &n.kind {
                    NodeKind::Lfo(l) => Some(l.rate_hz),
                    _ => None,
                })
                .collect();
            let pass = COAXIAL_BLADE_PASS_HZ;
            assert_eq!(rates, [2.0 * pass, 2.0 * pass, pass], "bucket {bucket}");
        }
    }

    #[test]
    fn humanoid_luminous_voice_has_no_drive() {
        // Pure neon / arcane on a humanoid == the same voice with no vehicle
        // drive: the mix step is a no-op, so the node graph is drive-free.
        let human = voice_patch(AvatarVoice::NeonBuzz, ChassisFamily::Humanoid, 9).unwrap();
        // neon_buzz alone is 4 nodes (saw, bandpass, lfo, vca).
        assert_eq!(human.graph.nodes.len(), 4);
    }
}
