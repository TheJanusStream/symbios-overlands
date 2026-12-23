//! World Banner - a standard flying this world's own banner (#1783): a tall
//! oak pole on a stone foot, a gilt bud on top, and from a bar at its head,
//! on rings, the world's banner - its two colours, its division and its
//! mark, drawn from the world's record ([`crate::banner`]), so the owner's
//! change to it recolours this one with every other. A world with no banner
//! of its own flies undyed linen.
//!
//! The standard itself keeps to oak, stone and bronze (#972): whatever the
//! world's two colours are, nothing under them answers back. Only at a
//! hand's height is there any other colour: whoever has come here has tied a
//! ribbon round the pole.
//!
//! A seeded world stands one at its arrival, across the view from its gate
//! and ahead of its monument; an owner may stand more. An identity monument,
//! and themeless, as the cross-theme gate is: it is reached by its slug,
//! never drawn into a settlement's pools nor as a theme's monument.
//!
//! The banner is a [`Sign`](GeneratorKind::Sign) whose source is
//! [`SignSource::WorldBanner`],
//! double-sided as cloth is - seen from behind its mark is reversed, as a
//! real banner's is - lit by the world's light rather than shown unlit as a
//! portrait is, and cut to its swallowtail by its image's own alpha. It sways
//! from its bar, with the rings.

use std::f32::consts::FRAC_PI_2;

use crate::catalogue::items::util::{
    assemble, blade, boss, cut_round, firm, hoop, limb, planted, prim, quat_x, quat_y, round,
    round_x, strut, tipped, turning, windblown, worn,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::{
    AlphaModeKind, Fp, Fp2, Fp3, Generator, GeneratorKind, SignSource, SovereignMaterialSettings,
    SovereignTextureConfig,
};

use super::coats::{Coat, Dye, Wood};
use super::craft::bud;

/// The pole's top over the ground (m).
const POLE_TOP: f32 = 5.22;
/// The foot's top over the ground, and how far it is sunk below it - as
/// deep as a monument's must reach ([`required_depth`] of its clearance).
///
/// [`required_depth`]: crate::catalogue::items::foundation::required_depth
const FOOT_TOP: f32 = 0.14;
const FOOT_SINK: f32 = 1.0;
/// The bar the banner hangs from: its height over the ground, its length and
/// how far forward of the pole (toward the -Z front) it holds the cloth.
const BAR_Y: f32 = 4.85;
const BAR_LEN: f32 = 1.5;
const FORWARD: f32 = -0.19;
/// The banner's size (m): two wide by three high, as it is drawn.
pub const BANNER: [f32; 2] = [1.3, 1.95];

pub struct WorldBanner;

impl CatalogueEntry for WorldBanner {
    fn slug(&self) -> &'static str {
        "world_banner"
    }
    fn name(&self) -> &'static str {
        "World Banner"
    }
    fn description(&self) -> &'static str {
        "A tall standard flying this world's own banner - its colours and its mark, as the \
         world's owner sets them."
    }
    /// An identity monument, as the owner's portrait is: never settlement
    /// dressing, and themeless, so no theme's monument query reaches it.
    fn role(&self) -> StructureRole {
        StructureRole::Monument
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 1.0,
            min_spawn_dist: 6.0,
        }
    }
    fn build(&self, _local_did: &str) -> Generator {
        world_banner()
    }
}

/// The pole's radius at height `y`.
fn pole(y: f32) -> f32 {
    0.066 - 0.0055 * y
}

/// The standard (see the module docs).
pub fn world_banner() -> Generator {
    let mut parts = vec![
        // The foot, the root: flat, so nothing above inherits a tilt.
        firm(worn(
            [0.70, FOOT_TOP + FOOT_SINK, 0.70],
            0.028,
            [0.0, (FOOT_TOP - FOOT_SINK) * 0.5, 0.0],
            Coat::Stone,
        )),
        firm(cut_round(
            &[
                (0.0, 0.10),
                (0.265, 0.10),
                (0.265, 0.185),
                (0.235, 0.215),
                (0.170, 0.235),
                (0.140, 0.300),
                (0.155, 0.345),
                (0.135, 0.380),
                (0.0, 0.380),
            ],
            22,
            [0.0; 3],
            Coat::Stone,
        )),
        firm(limb(
            &[
                [0.0, 0.30, 0.0, pole(0.30)],
                [0.0, 2.00, 0.0, pole(2.00)],
                [0.0, 3.60, 0.0, pole(3.60)],
                [0.0, POLE_TOP, 0.0, pole(POLE_TOP)],
            ],
            [10, 2],
            Coat::Plain(Wood::Oak),
        )),
        bud([0.0, POLE_TOP - 0.01, 0.0], 0.36, Coat::Gilt),
    ];
    for y in [0.400, 2.300, BAR_Y - 0.22, BAR_Y + 0.10, POLE_TOP - 0.03] {
        parts.push(hoop(
            [pole(y) + 0.004, 0.016],
            [6, 14],
            [0.0, y, 0.0],
            Coat::Patina,
        ));
    }
    // Two irons that hold the bar off the pole, and two stays from above.
    for side in [-1.0_f32, 1.0] {
        parts.push(strut(
            [0.0, BAR_Y - 0.03, 0.0],
            [side * 0.16, BAR_Y, FORWARD],
            0.015,
            6,
            Coat::Iron.into(),
        ));
        parts.push(strut(
            [0.0, POLE_TOP - 0.05, 0.0],
            [side * 0.50, BAR_Y + 0.016, FORWARD],
            0.011,
            6,
            Coat::Iron.into(),
        ));
    }
    parts.push(cloth_on_its_bar());
    parts.extend(ribbons());
    assemble(parts)
}

/// The bar with its two knobs, and swaying from it the rings and the cloth.
fn cloth_on_its_bar() -> Generator {
    let half = BAR_LEN / 2.0;
    let bar = limb(
        &[
            [-half, BAR_Y, FORWARD, 0.024],
            [0.0, BAR_Y, FORWARD, 0.029],
            [half, BAR_Y, FORWARD, 0.024],
        ],
        [9, 2],
        Coat::Plain(Wood::Oak),
    );
    let mut parts = vec![banner_panel([0.0, BAR_Y - 0.05 - BANNER[1] * 0.5, FORWARD])];
    for side in [-1.0_f32, 1.0] {
        parts.push(boss(
            [0.052; 3],
            [8, 12],
            [side * (half + 0.025), BAR_Y, FORWARD],
            Coat::Gilt,
        ));
    }
    for i in 0..6 {
        let x = BANNER[0] * 0.92 * (i as f32 / 5.0 - 0.5);
        parts.push(tipped(
            hoop(
                [0.040, 0.011],
                [5, 12],
                [x, BAR_Y - 0.016, FORWARD],
                Coat::Bronze,
            ),
            round_x(),
        ));
    }
    turning(bar, [1.0, 0.0, 0.0], windblown(3.5), parts)
}

/// Ribbons that those who came have tied round the pole.
fn ribbons() -> Vec<Generator> {
    let mut parts = Vec::new();
    for (i, (turn, y, long, dye)) in [
        (-1.45_f32, 1.46, 0.42, Dye::Madder),
        (0.55, 1.40, 0.35, Dye::Ochre),
        (2.55, 1.52, 0.46, Dye::Indigo),
        (-2.75, 1.34, 0.30, Dye::Sage),
        (-0.55, 1.57, 0.38, Dye::Linen),
    ]
    .into_iter()
    .enumerate()
    {
        let r = pole(y);
        let coat = Coat::Cloth(dye);
        parts.push(hoop([r + 0.002, 0.012], [5, 12], [0.0, y, 0.0], coat));
        parts.push(boss(
            [0.019, 0.017, 0.019],
            [5, 7],
            round(turn, r + 0.012, y),
            coat,
        ));
        // Two ends to each, one shorter.
        for (side, share) in [(-0.16_f32, 1.0), (0.20, 0.72)] {
            let long = long * share;
            let run = [
                [0.0, 0.0, 0.0070],
                [0.030, -long * 0.30, 0.0070],
                [0.018 + 0.006 * i as f32, -long * 0.65, 0.0065],
                [0.048, -long, 0.0060],
            ];
            parts.push(planted(
                blade(turn + side, &run, 2.6, [6, 3], coat.into()),
                round(turn + side * 0.4, r + 0.006, y),
                quat_y(0.0),
            ));
        }
    }
    parts
}

/// The cloth: this world's banner, front on -Z, standing up by
/// `quat_x(FRAC_PI_2)` as a portrait panel does (see
/// [`pfp_panel`](crate::catalogue::items::util::pfp_panel) for why that
/// turn and no other draws it the right way round and up).
fn banner_panel(center: [f32; 3]) -> Generator {
    let kind = GeneratorKind::Sign {
        source: SignSource::WorldBanner,
        size: Fp2(BANNER),
        uv_repeat: Fp2([1.0, 1.0]),
        uv_offset: Fp2([0.0, 0.0]),
        material: SovereignMaterialSettings {
            // White, so the banner's own colours are its colours.
            base_color: Fp3([1.0, 1.0, 1.0]),
            roughness: Fp(0.9),
            metallic: Fp(0.0),
            uv_scale: Fp(1.0),
            texture: SovereignTextureConfig::None,
            ..Default::default()
        },
        double_sided: true,
        alpha_mode: AlphaModeKind::Mask { cutoff: Fp(0.5) },
        unlit: false,
        texture_filter: crate::pds::TextureFilter::default(),
    };
    prim(kind, center, quat_x(FRAC_PI_2))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalogue::items::util::{assert_no_tilted_parents, assert_sanitize_stable};

    fn walk(g: &Generator, at: [f32; 3], f: &mut dyn FnMut(&Generator, [f32; 3])) {
        let t = g.transform.translation.0;
        let here = [at[0] + t[0], at[1] + t[1], at[2] + t[2]];
        f(g, here);
        for c in &g.children {
            walk(c, here, f);
        }
    }

    #[test]
    fn build_round_trips_through_sanitize() {
        assert_sanitize_stable(&WorldBanner.build(""), "world_banner");
    }

    #[test]
    fn no_sub_assembly_hangs_off_a_tilted_root() {
        assert_no_tilted_parents(&WorldBanner.build(""), "world_banner");
    }

    /// It flies this world's banner - one, cut to its swallowtail, seen from
    /// both sides - over the heads of those walking under it, from the bar.
    #[test]
    fn it_flies_the_worlds_banner_overhead() {
        let mut panels = Vec::new();
        walk(&WorldBanner.build(""), [0.0; 3], &mut |g, at| {
            if let GeneratorKind::Sign {
                source,
                size,
                double_sided,
                alpha_mode,
                ..
            } = &g.kind
            {
                panels.push((
                    source.clone(),
                    size.0,
                    *double_sided,
                    alpha_mode.clone(),
                    at,
                ));
            }
        });
        let [(source, size, double_sided, alpha_mode, at)] = &panels[..] else {
            panic!("one banner, got {}", panels.len());
        };
        assert_eq!(*source, SignSource::WorldBanner);
        assert!(*double_sided);
        assert!(matches!(alpha_mode, AlphaModeKind::Mask { .. }));
        let (top, bottom) = (at[1] + size[1] * 0.5, at[1] - size[1] * 0.5);
        assert!(bottom > 2.5, "its foot hangs at {bottom} m");
        assert!(
            (BAR_Y - 0.1..BAR_Y).contains(&top),
            "it hangs from the bar at {BAR_Y}, its head at {top}"
        );
        assert!(size[0] < BAR_LEN, "the bar is wider than the cloth");
        // Two wide by three high, as it is drawn.
        let drawn = crate::banner::WIDTH as f32 / crate::banner::HEIGHT as f32;
        assert!((size[0] / size[1] - drawn).abs() < 1e-3);
    }
}
