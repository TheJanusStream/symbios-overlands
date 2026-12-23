//! What a seeded craft is fitted out with: the second layer of her drawing,
//! over the swept and turned shapes every family builds its hulls and bodies
//! from.
//!
//! A shape a player reads at the chase camera's twelve metres - a hull, a
//! deck, a sail, a spar - stays a prim of its own. Everything smaller is
//! DRAWN: a rope, a block, a cleat, a crate of apples is a few boxes, drums
//! and cut sheets of one [`Work`], and [`bound`] writes all of them into a
//! part or two, merged coat by coat, so that four hundred pieces cost a
//! craft some ten draws. The pen is the catalogue's own
//! ([`Wrought`](crate::catalogue::items::steampunk::wrought)), and so is the
//! binder.
//!
//! - [`sail`]: a bellied sheet between three or four corners, in one or two
//!   parts, and any point on it to lace something to.
//! - [`ropework`]: ropes, blocks, shrouds, coils, cleats, an anchor, fenders.
//! - [`planked`]: a swept hull laid in courses, with its painted lines.
//! - [`load`]: what a craft carries on her errand.
//! - [`boat_loads`]: what the longship, the junk and the scow carry beside.
//! - [`land_loads`]: what the wagon, the buggy, the armoured car and the rover
//!   carry.
//! - [`machine_loads`]: the goods, wheels, seats and dials of the tug, the
//!   runabout, the roadster and the cyclecar.
//! - [`air_loads`]: what a helicopter or an airplane carries beside, and the
//!   shell one looks into.
//! - [`plane_loads`]: what an airplane carries on her wings and in her cabin,
//!   and who flies with her.
//! - [`sky_loads`]: what only an airship does.
//! - [`device`]: the painted figure of each mood group, for a transom, a
//!   door, a cheek or a sail.
//! - [`lamp`]: the lamp each mood group hangs out.
//! - [`flag`]: a pennant that flies.
//! - [`thrift()`]: a drawing in fewer coats; [`coarse`]: a sweep in fewer rings.
//!
//! # Rules
//!
//! Every measure is a true metre in the craft's own frame, `+Z` ahead. A
//! drawing goes to the whole millimetre, so nothing under 3 mm. Every piece
//! has to touch the next one: `common::touch` reads a drawing piece by piece.
//! And nothing here may read as a letter.

pub(super) mod air_loads;
pub(super) mod boat_loads;
pub(super) mod device;
pub(super) mod flag;
pub(super) mod lamp;
pub(super) mod land_loads;
pub(super) mod load;
pub(super) mod machine_loads;
pub(super) mod plane_loads;
pub(super) mod planked;
pub(super) mod ropework;
pub(super) mod sail;
pub(super) mod sky_loads;
mod thrift;

use bevy::math::{Mat3, Quat, Vec3};

use crate::catalogue::items::steampunk::wrought::Wrought;
use crate::catalogue::items::util::bind_tight;
use crate::pds::generator::{Generator, UvMapping};
use crate::pds::texture::{
    SovereignMaterialSettings, SovereignPlankConfig, SovereignTextureConfig,
};
use crate::pds::types::{Fp, Fp3, Fp4, Fp64};

pub(super) use thrift::{coarse, thrift};

/// A drawing in a craft's own coats.
pub(super) type Work = Wrought<Coat>;

/// What runs along a surface: one pattern each, in greys, that the surface's
/// own colour tints. So every craft that is drawn shares the same three
/// bakes, whatever she is painted.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Grain {
    None,
    /// Laid boards with dark seams between them.
    Boards,
    /// One timber, its grain along it.
    Wood,
    /// Cloths sewn side by side.
    Cloth,
}

impl Grain {
    /// `m` with this grain: `boards` of them to the metre, turned by `turn`
    /// degrees from the surface's own U.
    pub(super) fn over(
        self,
        mut m: SovereignMaterialSettings,
        boards: f32,
        turn: f32,
    ) -> SovereignMaterialSettings {
        let (count, joint, grain, dark, normal) = match self {
            Self::None => return m,
            Self::Boards => (8.0, 0.07, 12.0, 0.70, 1.5),
            Self::Wood => (4.0, 0.0, 14.0, 0.68, 1.0),
            Self::Cloth => (7.0, 0.045, 4.0, 0.88, 0.35),
        };
        m.texture = SovereignTextureConfig::Plank(SovereignPlankConfig {
            plank_count: Fp64(count),
            joint_width: Fp64(joint),
            grain_scale: Fp64(grain),
            stagger: Fp64(0.0),
            knot_density: Fp64(0.0),
            grain_warp: Fp64(0.2),
            color_wood_light: Fp3([1.0; 3]),
            color_wood_dark: Fp3([dark; 3]),
            normal_strength: Fp(normal),
            ..Default::default()
        });
        m.uv_scale = Fp(boards / count as f32);
        m.uv_rotation = Fp(turn);
        m
    }
}

/// `part` with its texture thrown on it along `from`: the pattern then runs
/// straight through a swept shape, where the sweep's own UVs would cut it
/// into gores as the shape narrows.
pub(super) fn thrown(mut part: Generator, from: UvMapping) -> Generator {
    part.kind.set_uv_mapping(from);
    part
}

/// What a piece of a drawing is finished in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Coat {
    rgb: [f32; 3],
    rough: f32,
    metal: f32,
    glow: f32,
    grain: Grain,
}

impl Coat {
    pub(super) const fn new(rgb: [f32; 3], rough: f32) -> Self {
        Self {
            rgb,
            rough,
            metal: 0.0,
            glow: 0.0,
            grain: Grain::None,
        }
    }

    pub(super) const fn metal(rgb: [f32; 3], rough: f32, metal: f32) -> Self {
        Self {
            metal,
            ..Self::new(rgb, rough)
        }
    }

    /// The colour, the sheen and the glow of `m`, without its pattern.
    pub(super) fn like(m: &SovereignMaterialSettings) -> Self {
        let glow = m.emission_strength.0;
        Self {
            rgb: if glow > 0.0 {
                m.emission_color.0
            } else {
                m.base_color.0
            },
            rough: m.roughness.0,
            metal: m.metallic.0,
            glow,
            grain: Grain::None,
        }
    }

    /// Lighter or darker by `by`.
    pub(super) fn shade(self, by: f32) -> Self {
        Self {
            rgb: self.rgb.map(|v| (v * by).min(1.0)),
            ..self
        }
    }

    pub(super) fn grained(self, grain: Grain) -> Self {
        Self { grain, ..self }
    }

    pub(super) fn rgb(self) -> [f32; 3] {
        self.rgb
    }

    /// How light it is, from 0 to 1.
    pub(super) fn luma(self) -> f32 {
        let [r, g, b] = self.rgb;
        0.2126 * r + 0.7152 * g + 0.0722 * b
    }

    /// This coat if it can be told from `ground`, or else `other`.
    pub(super) fn clear_of(self, ground: Self, other: Self) -> Self {
        if (self.luma() - ground.luma()).abs() < 0.16 {
            other
        } else {
            self
        }
    }
}

impl From<Coat> for SovereignMaterialSettings {
    fn from(coat: Coat) -> Self {
        let mut m = Self {
            base_color: Fp3(coat.rgb),
            roughness: Fp(coat.rough),
            metallic: Fp(coat.metal),
            ..Default::default()
        };
        if coat.glow > 0.0 {
            m.emission_color = Fp3(coat.rgb);
            m.emission_strength = Fp(coat.glow);
        }
        // A bar's length is its own Y, which its faces have as V.
        coat.grain.over(m, 9.0, 90.0)
    }
}

/// The coats of what is the same on every craft, whoever sails her.
pub(super) mod stock {
    use super::Coat;

    pub(in super::super) const HEMP: Coat = Coat::new([0.52, 0.41, 0.26], 0.95);
    pub(in super::super) const IRON: Coat = Coat::metal([0.09, 0.09, 0.10], 0.60, 0.4);
    pub(in super::super) const BRASS: Coat = Coat::metal([0.72, 0.50, 0.20], 0.35, 0.6);
    pub(in super::super) const LIME: Coat = Coat::new([0.78, 0.76, 0.70], 0.80);
    pub(in super::super) const SHADE: Coat = Coat::new([0.035, 0.028, 0.022], 0.95);
    pub(in super::super) const CORK: Coat = Coat::new([0.78, 0.38, 0.11], 0.80);
}

/// The turn that lays a drawing's Y along `y` and its Z as near to `z` as a
/// right angle lets it.
pub(super) fn faced(y: Vec3, z: Vec3) -> Fp4 {
    let y = y.normalize_or(Vec3::Y);
    let x = y.cross(z).normalize_or(y.any_orthonormal_vector());
    fp4(Quat::from_mat3(&Mat3::from_cols(x, y, x.cross(y))))
}

/// The turn that carries a drawing's Y onto `y`, the shortest way.
pub(super) fn along(y: Vec3) -> Fp4 {
    fp4(Quat::from_rotation_arc(Vec3::Y, y.normalize_or(Vec3::Y)))
}

/// `q` with its scalar part not negative, and a turn of nothing told apart
/// from a very small one.
pub(super) fn fp4(q: Quat) -> Fp4 {
    if q.is_near_identity() {
        return Fp4([0.0, 0.0, 0.0, 1.0]);
    }
    let q = q.normalize();
    Fp4(if q.w < 0.0 { -q } else { q }.to_array())
}

/// No turn at all.
pub(super) const UPRIGHT: Fp4 = Fp4([0.0, 0.0, 0.0, 1.0]);

/// What the craft's own drawings want of the pen beyond the catalogue's.
impl Work {
    /// A flat strip from `a` to `b`, `[wide, thick]`, its flat side to `face`.
    pub(super) fn strip(
        &mut self,
        coat: Coat,
        [a, b]: [Vec3; 2],
        [wide, thick]: [f32; 2],
        face: Vec3,
    ) -> &mut Self {
        let run = b - a;
        self.block_turned(
            coat,
            [wide, run.length(), thick],
            ((a + b) / 2.0).to_array(),
            faced(run, face),
        )
    }

    /// A rope of one thickness from point to point. Where it bends, each
    /// stretch runs a little into the next: written to the millimetre, two
    /// ends that only met would part.
    pub(super) fn line(&mut self, coat: Coat, path: &[Vec3], radius: f32) -> &mut Self {
        let lap = (radius * 0.6).max(0.002);
        for (i, pair) in path.windows(2).enumerate() {
            let run = pair[1] - pair[0];
            // A stretch of nothing has no direction.
            if run.length() > 1.0e-3 {
                let over = run.normalize() * lap;
                let a = if i > 0 { pair[0] - over } else { pair[0] };
                let last = i + 2 == path.len();
                let b = if last { pair[1] } else { pair[1] + over };
                self.rod(coat, a.to_array(), b.to_array(), radius, 0.0);
            }
        }
        self
    }

    /// `what` set down at `at` and turned.
    pub(super) fn put(&mut self, what: &Self, at: Vec3, turn: Quat) -> &mut Self {
        self.set(what, at.to_array(), fp4(turn))
    }
}

/// All of `works`, drawn where they stand, in as few parts as they go into:
/// give the drawings that share their coats one after the other, for a part
/// costs one draw for each coat in it. A drawing with nothing in it is left
/// out: written down it would be an empty split, which no grammar parses, and
/// it would take the whole book with it.
pub(super) fn bound(works: &[Work]) -> Vec<Generator> {
    let drawn = works.iter().filter(|w| !w.is_empty());
    bind_tight(drawn.map(Work::here).collect())
}
