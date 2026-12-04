//! Headlamp helmet - a caver's or miner's hard hat with a lamp above the
//! brow (#1998): the first wearable whose light is a beam. A painted shell
//! over the crown, a short peak at the front, and on the shell's brow a
//! round housing whose glowing lens throws a spot ahead and down onto the
//! ground a few metres in front of the wearer, from dusk to dawn, as a
//! vehicle's headlamp lights the road (#1924).
//!
//! Fitted like the [`super::circlet`]: the entry declares
//! [`WearFit::HeadBand`] with the rim's bore, the rim circles the origin at
//! the hat line, and a dressing client scales the whole tree to the
//! wearer's brow (`src/player/attachments.rs`, `fitted_seat`). Drawn at
//! true size, not as an oversized draft: every part is at least the
//! sanitiser's 10 mm prim-local floor across, the peak included.
//!
//! **The light keeps its numbers on every head.** A light hangs on its node
//! as a child entity at its `offset` (`world_builder::light`), so the offset
//! scales with every ancestor - the fit and any draft alike - while Bevy
//! reads a light's `range` in world metres whatever its transform's scale.
//! The beam therefore stands at the lens's own place (no offset) and is
//! aimed and reached for a person's head height ([`HEADLAMP_OVER_M`]): on a
//! small head or a large one the lens moves with the shell, and the beam
//! still reaches the metres it says and shines the way it says (a uniform
//! scale turns no direction).

use std::f32::consts::FRAC_PI_2;

use crate::catalogue::items::fx::light::{Lamp, lit};
use crate::catalogue::items::util::{
    cuboid_tapered, cylinder_tapered, id_quat, lathe, nest, prim, prim_scaled, quat_x, solid, tube,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole, ThemeArchetype, WearFit};
use crate::pds::{Fp, Fp3, Generator, SovereignMaterialSettings};

use super::{aged_iron, brass};

/// The rim's authored **bore** (inner diameter), in worn metres - the
/// declared fit dimension, chosen as the circlet's is: 0.178 m is the
/// equivalent-circle diameter of a 0.559 m brow, the circlet's typical head
/// (the seeded heads measure 0.499-0.829 m round), so the fit scale stays
/// near 1 on a typical head and the decor size reads as a hat somebody
/// could wear.
const RIM_BORE: f32 = 0.178;

/// The rim's wall, outward from the bore (m): a rolled edge standing a
/// hair proud of the shell's foot, so the hat line reads as a rim.
const RIM_WALL: f32 = 0.012;

/// The rim's height (m), centred on the hat line.
const RIM_HEIGHT: f32 = 0.014;

/// The shell's radius at its foot (m), just inside the rim's outer face:
/// 11 mm of clearance over the bore, room for the scalp under the dome.
const SHELL_RADIUS: f32 = RIM_BORE / 2.0 + 0.011;

/// How high the shell's dome rises over the hat line (m): a vault taller
/// than it is half wide, as the skull's is above its widest line.
const SHELL_RISE: f32 = 0.125;

/// The shell's profile stations, from its foot up to its crown: a quarter
/// ellipse, seven stations at even steps of its angle (a coarse lathe, so
/// the shell stays cheap; the facets read as a pressed hard hat).
const SHELL_STATIONS: usize = 7;

/// Segments round the shell and the rim.
const ROUND: u32 = 24;

/// Where the lamp sits on the shell's brow (m over the hat line).
const LAMP_Y: f32 = 0.055;

/// The lamp housing's radius and depth (m), its axis along `+Z`.
const HOUSING_RADIUS: f32 = 0.024;
const HOUSING_DEPTH: f32 = 0.030;

/// The lens's radius and thickness (m): proud of the housing's face by most
/// of its thickness, so it is seen glowing from ahead and from the sides.
const LENS_RADIUS: f32 = 0.019;
const LENS_DEPTH: f32 = 0.012;

/// How high a worn helmet's lamp stands over the ground (m): a person's
/// brow, 1.6-1.8 m up on the seeded bodies - the mount's `over`.
pub(crate) const HEADLAMP_OVER_M: f32 = 1.7;

/// How far ahead of the wearer the beam meets the ground (m): a few steps
/// in front, where a walker looks for footing. From [`HEADLAMP_OVER_M`] up
/// the beam falls about 30 degrees, travels 3.45 m to the ground, and so
/// reaches 6.9 m (twice that, as every raked spot does), at the brightest
/// the power cap allows for that reach.
pub(crate) const HEADLAMP_AHEAD_M: f32 = 3.0;

/// A cool white, the lens's glow and so the beam's colour.
const LAMP_WHITE: [f32; 3] = [0.86, 0.93, 1.0];

/// Safety-yellow paint on a pressed shell.
fn shell_paint() -> SovereignMaterialSettings {
    SovereignMaterialSettings {
        base_color: Fp3([0.86, 0.62, 0.12]),
        roughness: Fp(0.42),
        metallic: Fp(0.0),
        uv_scale: Fp(1.0),
        ..Default::default()
    }
}

/// Black rubber - the rolled rim.
fn rubber() -> SovereignMaterialSettings {
    SovereignMaterialSettings {
        base_color: Fp3([0.06, 0.06, 0.06]),
        roughness: Fp(0.85),
        metallic: Fp(0.0),
        uv_scale: Fp(1.0),
        ..Default::default()
    }
}

/// The lens: lit glass, bright enough to read as the lamp at night and by
/// day (a worn item's glow shows at every hour).
fn lens_glass() -> SovereignMaterialSettings {
    SovereignMaterialSettings {
        base_color: Fp3([0.92, 0.96, 1.0]),
        emission_color: Fp3(LAMP_WHITE),
        emission_strength: Fp(3.0),
        roughness: Fp(0.08),
        metallic: Fp(0.0),
        uv_scale: Fp(1.0),
        ..Default::default()
    }
}

pub struct HeadlampHelmet;

impl CatalogueEntry for HeadlampHelmet {
    fn slug(&self) -> &'static str {
        "headlamp_helmet"
    }
    fn name(&self) -> &'static str {
        "Headlamp Helmet"
    }
    fn description(&self) -> &'static str {
        "A miner's hard hat with a lamp above the brow - worn, it fits the head and lights \
         the ground ahead after dark."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Attachment
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::IndustrialPark]
    }
    fn wear_socket(&self) -> Option<symbios_avatar::Socket> {
        Some(symbios_avatar::Socket::Crown)
    }
    fn wear_fit(&self) -> Option<WearFit> {
        Some(WearFit::HeadBand {
            inner_diameter: RIM_BORE,
        })
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 0.4,
            min_spawn_dist: 20.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The shell's radius at `y` over the hat line, on its quarter ellipse.
fn shell_radius_at(y: f32) -> f32 {
    let t = (y / SHELL_RISE).clamp(0.0, 1.0);
    SHELL_RADIUS * (1.0 - t * t).sqrt()
}

/// **The rim circles the origin** - the [`WearFit::HeadBand`] convention:
/// the root is the rim, axis-aligned at the origin, its bore the declared
/// fit, lying in the X-Z plane at `y = 0` (the hat line a fitted seat puts
/// the origin on). The shell domes up from inside the rim, the peak juts
/// out at the front (`+Z`: a crown seat applies no yaw, so the authored
/// front is the worn front), and the lamp sits on the shell's brow. Every
/// part sinks into the one it stands on - intersecting solids, never
/// coplanar, never gapped.
fn build_tree() -> Generator {
    let bore = RIM_BORE / 2.0;
    let rim = prim(
        solid(tube(bore + RIM_WALL, bore, RIM_HEIGHT, ROUND, rubber())),
        [0.0, 0.0, 0.0],
        id_quat(),
    );

    // The shell: a quarter ellipse turned about Y, its foot at the hat line
    // inside the rim, closed at the crown. Its foot's cap lies inside the
    // head.
    let stations: Vec<(f32, f32)> = (0..SHELL_STATIONS)
        .map(|i| {
            let a = FRAC_PI_2 * i as f32 / (SHELL_STATIONS - 1) as f32;
            let radius = if i + 1 == SHELL_STATIONS {
                0.0
            } else {
                SHELL_RADIUS * a.cos()
            };
            (radius, SHELL_RISE * a.sin())
        })
        .collect();
    let shell = prim(
        solid(lathe(&stations, ROUND, false, shell_paint())),
        [0.0, 0.0, 0.0],
        id_quat(),
    );

    // The peak: a flat disc drawn as an ellipse narrower across than deep,
    // set forward so only its front crescent leaves the shell - a short
    // brim over the brow wrapping a little round the temples - and dipped
    // ten degrees at the front. Its back half lies inside the shell.
    let peak = prim_scaled(
        solid(cylinder_tapered(0.12, 0.012, ROUND, 0.0, shell_paint())),
        [0.0, 0.0, 0.02],
        quat_x(10f32.to_radians()),
        [0.82, 1.0, 1.0],
    );

    // The lamp on the brow: a bracket sunk into the shell, the housing
    // standing out of it along +Z, and the lens proud of the housing's face.
    let face = shell_radius_at(LAMP_Y);
    let bracket = prim(
        cuboid_tapered([0.032, 0.040, 0.030], 0.0, brass()),
        [0.0, LAMP_Y, face - 0.002],
        id_quat(),
    );
    let housing_z = face + 0.018;
    let housing = prim(
        cylinder_tapered(HOUSING_RADIUS, HOUSING_DEPTH, 16, 0.0, aged_iron()),
        [0.0, LAMP_Y, housing_z],
        quat_x(FRAC_PI_2),
    );
    // The lens carries the beam (#1927: the light goes on the part the eye
    // reads as the lamp, and that part glows), at its own place - see the
    // module docs for why it stands off nothing. The aim is read in the
    // rim's frame, the lens's parent: ahead along +Z and down.
    let lens = lit(
        prim(
            cylinder_tapered(LENS_RADIUS, LENS_DEPTH, 16, 0.0, lens_glass()),
            [
                0.0,
                LAMP_Y,
                housing_z + HOUSING_DEPTH / 2.0 + LENS_DEPTH / 2.0 - 0.004,
            ],
            quat_x(FRAC_PI_2),
        ),
        Lamp::Headlight {
            over: HEADLAMP_OVER_M,
            ahead: HEADLAMP_AHEAD_M,
        },
    );

    nest(rim, vec![shell, peak, bracket, housing, lens])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalogue::items::overhaul::{assert_no_z_fighting, assert_nothing_floats};
    use crate::catalogue::items::util::assert_sanitize_stable;
    use crate::pds::LightShape;
    use bevy::math::{Quat, Vec3};

    #[test]
    fn build_round_trips_through_sanitize_and_draws_no_face_twice() {
        assert_sanitize_stable(&HeadlampHelmet.build(""), "headlamp_helmet");
        assert_no_z_fighting(&HeadlampHelmet.build(""), "headlamp_helmet");
        assert_nothing_floats(&HeadlampHelmet.build(""), "headlamp_helmet");
    }

    #[test]
    fn the_helmet_is_worn_at_the_crown_and_declares_its_rim() {
        assert_eq!(
            HeadlampHelmet.wear_socket(),
            Some(symbios_avatar::Socket::Crown)
        );
        assert_eq!(HeadlampHelmet.role(), StructureRole::Attachment);
        let fit = HeadlampHelmet.wear_fit().expect("a fitted helmet");
        assert_eq!(fit.band_mm(), 178, "whole millimetres on the wire");
        // The declared fit IS the rim the tree draws: its bore, at the
        // origin, unturned and unscaled.
        let tree = HeadlampHelmet.build("");
        let crate::pds::GeneratorKind::Tube { inner_radius, .. } = tree.kind else {
            panic!("the root is the rim");
        };
        assert_eq!(
            fit,
            WearFit::HeadBand {
                inner_diameter: inner_radius.0 * 2.0
            }
        );
        assert_eq!(tree.transform.translation, Fp3([0.0; 3]));
        assert_eq!(tree.transform.scale, Fp3([1.0; 3]));
    }

    /// The one light hangs on the glowing lens at its own place, so a fit's
    /// scale can move it only with the lens; it shines ahead and down onto
    /// the ground [`HEADLAMP_AHEAD_M`] in front of a head [`HEADLAMP_OVER_M`]
    /// up, reaching twice the beam's length to there, as bright as that
    /// reach allows, by night only.
    #[test]
    fn the_lens_throws_the_beam_ahead_and_down() {
        let tree = HeadlampHelmet.build("");
        let lit: Vec<&Generator> = tree
            .children
            .iter()
            .filter(|child| child.light.is_some())
            .collect();
        assert_eq!(lit.len(), 1, "one beam, on one part");
        assert!(tree.light.is_none());
        let lens = lit[0];
        let light = lens.light.as_ref().expect("lit");
        let glow = lens.kind.material().expect("a material");
        assert!(glow.emission_strength.0 >= 1.0, "the lens glows as a lamp");
        assert_eq!(light.color, glow.emission_color.on_wire());
        assert_eq!(light.offset, Fp3([0.0; 3]), "the beam stands at the lens");
        assert!(light.dusk_to_dawn, "a headlamp shines by night only");

        let LightShape::Spot { aim, .. } = light.shape else {
            panic!("a beam is a spot");
        };
        let turn = Quat::from_array(lens.transform.rotation.0);
        let shines = (turn * Vec3::from(aim.0)).normalize();
        let want = Vec3::new(0.0, -HEADLAMP_OVER_M, HEADLAMP_AHEAD_M).normalize();
        assert!((shines - want).length() < 1e-3, "it shines along {shines}");
        let throw = HEADLAMP_OVER_M.hypot(HEADLAMP_AHEAD_M);
        assert!(
            (light.range.0 - 2.0 * throw).abs() < 1e-3,
            "{}",
            light.range.0
        );
        assert_eq!(
            light.brightness.0,
            crate::pds::sanitize::light::max_light_brightness(light.range.0)
        );
    }

    /// The lamp stands on the shell's brow, in front of the head, and the
    /// peak juts out under it.
    #[test]
    fn the_lamp_sits_on_the_brow_over_the_peak() {
        let tree = HeadlampHelmet.build("");
        let lens = tree
            .children
            .iter()
            .find(|child| child.light.is_some())
            .expect("the lens");
        let [x, y, z] = lens.transform.translation.0;
        assert_eq!(x, 0.0, "on the centre line");
        assert!(
            y > RIM_HEIGHT && y < SHELL_RISE,
            "above the rim, below the crown"
        );
        assert!(z > SHELL_RADIUS, "in front of the shell");
    }
}
