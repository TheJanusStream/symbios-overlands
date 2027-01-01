//! The fires every theme burns with: a candle, a torch, a campfire, a
//! bonfire, a forge, a burning wreck and a flame of magic.
//!
//! Seven kits had each grown a flame of its own, all of them the same fifteen
//! soft drops a second, and four more themes stood solid cones on their coals.
//! This is the one place now. A fire is **one node**: its flames, drawn from
//! the flame books ([`crate::pds::fire`]), with its embers and its smoke as
//! children, and its light and its crackle on it where the item asks for them.
//! So a piece takes one line for its fire, a person who deletes it deletes all
//! of it, and a game that hides it hides its light with it.
//!
//! ```ignore
//! parts.push(Fire::of(Blaze::Campfire, 1.3).crackling(crackle).at([0.0, 0.4, 0.0], seed));
//! ```
//!
//! # What an older client sees
//!
//! Every emitter here still carries the settings a client without the books
//! draws: a stream of soft additive drops for the flames, stars for the
//! embers, puffs for the smoke - the fire the kits had. Its embers and its
//! smoke move by those same settings in both.
//!
//! # What a fire costs a record
//!
//! A palace is already as large as a record may be, and holds four fires. So
//! every setting here that can be the wire's own default is, and is left out
//! of the record: an ember's cone, its life and its drag, a drop's cone.
//!
//! # Sizes
//!
//! A fire is sized by how high its tallest flame leaps (`high`, metres), and
//! everything else follows. It stands with its foot in the fuel: give it the
//! top of the coals, and the flames begin a little under it.

use crate::making::Emitter;
use crate::making::light::Lamp;
use crate::pds::{
    AnimationFrameMode, EmitterShape, FireBookName, FireLook, Fp, Fp2, Fp3, Generator,
    GeneratorKind, LightSource, ParticleBlendMode, SovereignAudioConfig, SovereignFlameConfig,
    SovereignPuffConfig, SovereignSparkConfig, SovereignTextureConfig,
};
use overlands_records::catalogue::OpenFire;

/// What burns.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Blaze {
    /// One still leaf of flame: a candle, an oil lamp.
    Candle,
    /// Rags or pitch in a cresset: two tongues close together, a spark now
    /// and then.
    Torch,
    /// Logs, coals or a bowl of oil: licking tongues over a bed, embers, a
    /// thread of smoke.
    Campfire,
    /// A pyre: a roaring sheet with tongues in it, a stream of embers and a
    /// column of smoke.
    Bonfire,
    /// Coals under a blast, in a hearth with a chimney over it: a low, wide,
    /// hard fire that sheds sparks and leaves its smoke to the chimney.
    Forge,
    /// Oil, tar and rubber: broad flames low over what burns, and thick black
    /// smoke.
    Wreck,
    /// A flame of any colour, that burns nothing: no smoke, and motes in
    /// place of embers.
    Magic([f32; 3]),
}

/// A fire to be placed: what burns, how high, and what it brings.
pub(crate) struct Fire {
    blaze: Blaze,
    high: f32,
    /// How far the bed reaches from its middle; `None` for the blaze's own.
    bed: Option<f32>,
    /// How thick each puff of its smoke is (0 none, 0.5 black); `None` for the blaze's own.
    smoke: Option<f32>,
    light: Option<LightSource>,
    crackle: SovereignAudioConfig,
}

/// A flame picture's width for its height: the tongues' by its cell in the
/// book, 48 by 112; the wide fire's narrower than its 96 by 128, which stands
/// it up into one body over its basket instead of a hedge of flame.
const TONGUE: f32 = 48.0 / 112.0;
const SHEET: f32 = 0.6;

/// How far under the top of the fuel the flames begin, as a share of their
/// height.
const ROOT: f32 = 0.035;

impl Fire {
    /// `blaze`, its tallest flame `high` metres.
    pub(crate) fn of(blaze: Blaze, high: f32) -> Self {
        Self {
            blaze,
            high,
            bed: None,
            smoke: None,
            light: None,
            crackle: SovereignAudioConfig::None,
        }
    }

    /// A fire in `hue`, `high` metres: a wood fire of the kind that burns at that
    /// size, or a flame of that colour.
    pub(crate) fn in_colour(hue: [f32; 3], high: f32) -> Self {
        let [r, g, b] = hue;
        let wood = r >= 0.99 && g < 0.75 && b < 0.4 && b <= g * 0.6;
        let blaze = match high {
            _ if !wood => Blaze::Magic(hue),
            ..0.36 => Blaze::Candle,
            ..0.7 => Blaze::Torch,
            ..2.2 => Blaze::Campfire,
            _ => Blaze::Bonfire,
        };
        Self::of(blaze, high)
    }

    /// Over a bed `bed` metres from its middle to its rim.
    pub(crate) fn on(mut self, bed: f32) -> Self {
        self.bed = Some(bed);
        self
    }

    /// Without smoke of its own: indoors, or under a chimney that has some.
    pub(crate) fn smokeless(self) -> Self {
        self.smoky(0.0)
    }

    /// With puffs of smoke as thick as `thick`, 0 to 1: what burns is wet, or tar.
    pub(crate) fn smoky(mut self, thick: f32) -> Self {
        self.smoke = Some(thick);
        self
    }

    /// Lighting what stands round it, as `lamp`: for a fire whose fuel does
    /// not glow and so carries no light of its own.
    pub(crate) fn lit(mut self, lamp: Lamp) -> Self {
        let mut light = lamp.light(self.colours().1);
        // From the middle of the flames, not from the coals they stand on.
        light.offset = Fp3([0.0, self.high * 0.35, 0.0]);
        crate::pds::sanitize::Sanitize::sanitize(&mut light);
        self.light = Some(light);
        self
    }

    /// With the voice of a fire.
    pub(crate) fn crackling(mut self, crackle: SovereignAudioConfig) -> Self {
        self.crackle = crackle;
        self
    }

    /// Its colours, linear, rim, body and heart.
    fn colours(&self) -> ([f32; 3], [f32; 3], [f32; 3]) {
        let Blaze::Magic(hue) = self.blaze else {
            let wood = FireLook::default();
            return (wood.rim.0, wood.body.0, wood.heart.0);
        };
        // The same order as a wood fire's, whatever the hue: deep where it
        // thins, itself in the body, near white in the heart.
        (hue.map(|c| c * c * 0.7), hue, hue.map(|c| 0.3 + 0.7 * c))
    }

    fn look(&self, book: FireBookName, strength: f32) -> FireLook {
        let (rim, body, heart) = self.colours();
        FireLook {
            book,
            strength: Fp(strength),
            rim: Fp3(rim),
            body: Fp3(body),
            heart: Fp3(heart),
            ..Default::default()
        }
    }

    /// Standing flames, `count` of them, `high` the tallest, `spread` from
    /// the middle.
    fn flames(&self, book: FireBookName, count: u32, high: f32, spread: f32) -> FireLook {
        let shape = if book == FireBookName::Sheet {
            SHEET
        } else {
            TONGUE
        };
        let strength = if book == FireBookName::Calm { 3.2 } else { 2.5 };
        FireLook {
            count,
            size: Fp2([high * shape, high]),
            spread: Fp(spread),
            ..self.look(book, strength)
        }
    }

    /// The whole fire, the top of its fuel at `pos`.
    pub(crate) fn at(self, pos: [f32; 3], seed: u64) -> Generator {
        let h = self.high;
        let bed = |own: f32| self.bed.unwrap_or(own * h);
        let foot = [pos[0], pos[1] - h * ROOT, pos[2]];
        let (look, embers, smoke) = match self.blaze {
            Blaze::Candle => (self.flames(FireBookName::Calm, 1, h, 0.0), None, None),
            Blaze::Torch => (
                self.flames(FireBookName::Tongues, 2, h, bed(0.05)),
                Some((1.5, 0.8)),
                None,
            ),
            Blaze::Campfire => (
                self.flames(FireBookName::Tongues, 3, h, bed(0.11)),
                Some((6.0, 0.9)),
                Some((0.12, 1.0)),
            ),
            Blaze::Bonfire => (
                self.flames(FireBookName::Sheet, 3, h, bed(0.03)),
                Some((16.0, 0.7)),
                Some((0.26, 0.95)),
            ),
            Blaze::Forge => (
                self.flames(FireBookName::Tongues, 4, h, bed(0.3)),
                Some((9.0, 1.6)),
                None,
            ),
            Blaze::Wreck => (
                self.flames(FireBookName::Sheet, 3, h, bed(0.35)),
                Some((9.0, 0.7)),
                Some((0.6, 1.25)),
            ),
            Blaze::Magic(_) => (
                self.flames(FireBookName::Tongues, 3, h, bed(0.08)),
                Some((4.0, 0.7)),
                None,
            ),
        };
        let mut fire = drawn(self.drops(), look, foot, seed);
        if self.blaze == Blaze::Bonfire {
            // Tongues in front of and behind the sheet break its outline.
            fire.children.push(drawn(
                self.drops(),
                self.flames(FireBookName::Tongues, 2, h * 0.7, bed(0.03) * 2.0),
                [0.0; 3],
                seed ^ 0x55,
            ));
        }
        if let Some((rate, speed)) = embers {
            let look = FireLook {
                cover: Fp(0.5),
                ..self.look(FireBookName::Embers, 5.0)
            };
            fire.children.push(drawn(
                self.embers(rate, speed * h.sqrt()),
                look,
                [0.0, h * 0.12, 0.0],
                seed ^ 0x22,
            ));
        }
        let (own, size) = smoke.unwrap_or((0.0, 1.0));
        let thick = self.smoke.unwrap_or(own);
        if thick > 0.0 {
            fire.children.push(drawn(
                self.smoke_of(thick, size * h),
                self.look(FireBookName::Smoke, 2.5),
                [0.0, h * 0.58, 0.0],
                seed ^ 0x33,
            ));
        }
        fire.light = self.light;
        fire.audio = self.crackle;
        fire
    }

    /// What a client without the books draws for the flames: soft drops that
    /// rise and go out, as every kit had them.
    fn drops(&self) -> Emitter {
        let size = self.high / 1.4;
        let (rim, _, heart) = self.colours();
        // A candle's and a torch's drops keep close together.
        let shape = if self.high < 0.8 {
            EmitterShape::Cone {
                half_angle: Fp(0.3),
                height: Fp(0.25 * size),
            }
        } else {
            spray()
        };
        Emitter {
            shape,
            rate: 18.0,
            burst: 0,
            max: MANY,
            life: (0.5, 1.2),
            speed: (0.6 * size, 1.4 * size),
            gravity: 0.0,
            accel: [0.0, 0.4, 0.0],
            drag: 0.5,
            size: (0.32 * size, 0.0),
            start_color: [heart[0], heart[1], heart[2], 1.0],
            end_color: [rim[0], rim[1], rim[2], 0.0],
            blend: ParticleBlendMode::Additive,
            sprite: SovereignTextureConfig::Flame(SovereignFlameConfig::default()),
        }
    }

    /// Embers torn off the fire, `rate` a second at about `speed`.
    fn embers(&self, rate: f32, speed: f32) -> Emitter {
        // The spark picture is a wood fire's already, untinted.
        let sprite = if let Blaze::Magic(hue) = self.blaze {
            SovereignSparkConfig {
                color_core: Fp3(self.colours().2),
                color_tip: Fp3(hue),
                ..Default::default()
            }
        } else {
            SovereignSparkConfig::default()
        };
        Emitter {
            shape: spray(),
            rate,
            burst: 0,
            max: MANY,
            life: (1.0, 2.0),
            speed: (0.7 * speed, 1.3 * speed),
            gravity: 0.0,
            accel: [0.0; 3],
            drag: 0.5,
            size: (0.02 + 0.012 * self.high.sqrt(), 0.0),
            start_color: [1.0; 4],
            end_color: [1.0, 1.0, 1.0, 0.0],
            blend: ParticleBlendMode::Additive,
            sprite: SovereignTextureConfig::Spark(sprite),
        }
    }

    /// Smoke off the flames' tips, `thick` (0 to 1) and growing to `size` m.
    fn smoke_of(&self, thick: f32, size: f32) -> Emitter {
        let rise = 0.75 * self.high.sqrt();
        // Many thin puffs and not few thick ones: they run together into a
        // column where those stood in it like balls. What a puff costs is the
        // screen it covers, so a clean fire's thread is narrow and short: a
        // field of braziers paid three times as much for wide ones that hardly
        // showed.
        let (rate, life, wide) = if thick < 0.15 {
            (6.0, (2.0, 3.2), 0.65)
        } else {
            (9.0, (2.6, 4.2), 1.0)
        };
        let size = size * wide;
        // Wood smoke is grey; oil's and rubber's is black.
        let soot = if self.blaze == Blaze::Wreck {
            0.025
        } else {
            0.10
        };
        Emitter {
            shape: EmitterShape::Box {
                half_extents: Fp3([0.05 * self.high; 3]),
            },
            rate,
            burst: 0,
            max: MANY,
            life,
            speed: (0.9 * rise, 1.1 * rise),
            gravity: 0.0,
            accel: [0.0; 3],
            drag: 0.1,
            size: (0.26 * size, 0.8 * size),
            start_color: [soot, soot, soot * 1.05, thick],
            end_color: [soot * 1.3, soot * 1.3, soot * 1.35, 0.0],
            blend: ParticleBlendMode::Alpha,
            sprite: SovereignTextureConfig::Puff(SovereignPuffConfig::default()),
        }
    }
}

/// A fire somebody lit in a seeded world ([`OpenFire`]): lit by day as by night,
/// for some burn in a cave.
pub(crate) fn open(fire: &OpenFire) -> Generator {
    let mut burns = Fire::in_colour(fire.hue, fire.high)
        .on(fire.bed)
        .lit(fire.lamp);
    if fire.voiced {
        burns = burns.crackling(
            super::FireCrackle {
                noise: 0.6,
                pulse_hz: 13.0,
                pulse: 0.494,
                pitch_hz: 1700.0,
                rumble_hz: 72.0,
                rumble: 0.18,
            }
            .patch(),
        );
    }
    let mut burns = burns.at(fire.at, fire.seed);
    if let Some(light) = &mut burns.light {
        light.dusk_to_dawn = false;
    }
    burns
}

/// `emitter` at `pos`, drawn as `look` where the books are known.
fn drawn(emitter: Emitter, look: FireLook, pos: [f32; 3], seed: u64) -> Generator {
    let stands = look.book.stands();
    let mut node = looking(emitter.at(pos, seed), look);
    if let GeneratorKind::ParticleSystem(params) = &mut node.kind {
        // The wire's own, and of no consequence to a stream without an end.
        params.duration = Fp(1.0);
        if !stands {
            params.frame_mode = AnimationFrameMode::Still;
        }
    }
    node
}

/// The cone an emitter has when its record names none.
fn spray() -> EmitterShape {
    EmitterShape::Cone {
        half_angle: Fp(0.4),
        height: Fp(0.5),
    }
}

/// The most particles an emitter has when its record says nothing: more than
/// any here has alive.
const MANY: u32 = 128;

/// `node` with its emitter drawn as `look`.
fn looking(mut node: Generator, look: FireLook) -> Generator {
    if let GeneratorKind::ParticleSystem(params) = &mut node.kind {
        params.fire = Some(Box::new(look));
    }
    node
}

/// `node` - an emitter of its own kit's smoke, steam or haze - drawn from the
/// smoke book: rolling, and lit by the sky it rises into rather than glowing
/// by night as its flat dots did. No fire lights it: it left that behind in
/// the chimney.
pub(crate) fn as_smoke(node: Generator) -> Generator {
    looking(
        node,
        FireLook {
            book: FireBookName::Smoke,
            strength: Fp(0.0),
            ..Default::default()
        },
    )
}

/// `node` - an emitter of sparks - drawn as embers: streaks along their flight.
pub(crate) fn as_embers(node: Generator) -> Generator {
    looking(
        node,
        FireLook {
            book: FireBookName::Embers,
            strength: Fp(5.0),
            cover: Fp(0.5),
            ..Default::default()
        },
    )
}
