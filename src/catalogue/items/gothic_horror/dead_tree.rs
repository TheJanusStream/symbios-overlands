//! Dead tree - a Gothic-Horror prop: a broken-topped snag, a grey trunk
//! snapped off at 5.15 m into pale splinters, bare limbs clawing out of it,
//! roots clutching the ground, bracket fungi, ivy, an owl and a raven.
//!
//! The trunk, limbs, splinters and brackets are the Understory's
//! `fungus_snag` (#1708), which the owner judged the better tree; the set's
//! redraw (#972) kept them station by station and gave the snag its roots,
//! two claws over the break, its twigs and its birds.
//!
//! **Parts.** A 5 cm solid cube is the root and the trunk stands on it;
//! everything else hangs off the trunk. The ruin pass knocks each of a
//! member's top-level parts askew about its own origin, and a limb placed by
//! its stations has its origin at the tree's foot: knocked, it would swing
//! clear of the trunk. Carried by the trunk, the snag leans, falls or goes as
//! one piece.
//!
//! The spread is lopsided and overhangs the 1.6 m spacing circle by a twig's
//! length; raising the circle would move every seeded settlement that grows
//! a dead tree.

use crate::catalogue::items::util::{
    assemble, cuboid_tapered, finish, id_quat, lathe, nest, prim, prim_scaled, solid, sphere,
    spine, with_cut,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::{Generator, SovereignMaterialSettings};
use crate::seeded_defaults::ThemeArchetype;

use super::coats::Coat;
use super::haunts::{ivy, owl, raven};

pub struct DeadTree;

impl CatalogueEntry for DeadTree {
    fn slug(&self) -> &'static str {
        "dead_tree"
    }
    fn name(&self) -> &'static str {
        "Dead Tree"
    }
    fn description(&self) -> &'static str {
        "Bare dead snag clutching the ground with its roots, ivy up its trunk, an owl in it and a raven keeping watch."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Prop
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::GothicHorror]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::GOTHIC_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 1.6,
            min_spawn_dist: 18.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The trunk's silhouette, `(radius, height)` from the buried foot to the
/// point that closes the break.
const TRUNK: [(f32, f32); 10] = [
    (0.0, -0.3),
    (0.62, -0.3),
    (0.5, 0.0),
    (0.38, 0.4),
    (0.33, 1.2),
    (0.29, 2.5),
    (0.24, 3.8),
    (0.2, 4.7),
    (0.17, 5.2),
    (0.0, 5.25),
];

/// The splinters round the break: each a straight spine from its foot, 5 cm
/// thick on the trunk's rim at 5.15 m, out and up to a 1 cm point.
const SPLINTERS: [[f32; 3]; 5] = [
    [0.1533, 5.75, 0.0311],
    [0.0111, 5.5, 0.156],
    [-0.134, 5.95, 0.0806],
    [-0.1135, 5.6, -0.1076],
    [0.0591, 5.82, -0.1448],
];

/// Where each splinter leaves the break, in [`SPLINTERS`]' order.
const SPLINTER_FEET: [[f32; 3]; 5] = [
    [0.1333, 5.15, 0.027],
    [0.0096, 5.15, 0.1357],
    [-0.1165, 5.15, 0.0701],
    [-0.0987, 5.15, -0.0935],
    [0.0514, 5.15, -0.1259],
];

/// A limb or a twig: its stations, `(position, radius)`, from the trunk out.
type Stations = &'static [([f32; 3], f32)];

/// The limbs and twigs in the saved record's order: each bent limb comes
/// after the pale twig that forks off its middle station. `true` marks a
/// bark limb (six sides, three rings a segment), `false` a pale twig (four
/// sides, a straight segment).
const LIMBS: [(bool, Stations); 6] = [
    (
        false,
        &[
            ([0.7963, 3.505, 0.5447], 0.034),
            ([0.9939, 3.955, 0.2559], 0.01),
        ],
    ),
    (
        true,
        &[
            ([0.136, 2.9, 0.093], 0.085),
            ([0.7963, 3.505, 0.5447], 0.0595),
            ([1.4565, 4.0, 1.0965], 0.0255),
        ],
    ),
    (
        false,
        &[
            ([-0.7546, 4.27, 0.2683], 0.03),
            ([-0.6374, 4.72, 0.5981], 0.01),
        ],
    ),
    (
        true,
        &[
            ([-0.1422, 3.5, 0.0506], 0.075),
            ([-0.7546, 4.27, 0.2683], 0.0525),
            ([-1.3671, 4.9, 0.586], 0.0225),
        ],
    ),
    (
        true,
        &[
            ([-0.0153, 4.1, -0.1351], 0.065),
            ([-0.0769, 4.76, -0.6817], 0.0455),
        ],
    ),
    (
        true,
        &[
            ([0.1272, 2.2, -0.1267], 0.07),
            ([0.3753, 2.365, -0.3736], 0.049),
        ],
    ),
];

/// The bracket fungi, lowest first: each cap's radius and the centre it
/// shelves out from.
const BRACKETS: [(f32, [f32; 3]); 4] = [
    (0.26, [0.1639, 0.7, 0.4215]),
    (0.2, [0.0294, 0.95, 0.4146]),
    (0.24, [-0.3602, 1.6, -0.1778]),
    (0.18, [0.101, 2.4, -0.3415]),
];

/// Roots that clutch the ground, stations from the trunk out.
const ROOTS: [Stations; 6] = [
    &[
        ([0.30, 0.55, -0.18], 0.17),
        ([0.62, 0.20, -0.42], 0.13),
        ([0.98, 0.07, -0.50], 0.09),
        ([1.40, -0.06, -0.78], 0.03),
    ],
    &[
        ([-0.28, 0.60, -0.20], 0.18),
        ([-0.52, 0.22, -0.52], 0.13),
        ([-0.60, 0.08, -0.95], 0.08),
        ([-0.92, -0.06, -1.24], 0.03),
    ],
    &[
        ([0.02, 0.42, 0.34], 0.17),
        ([0.16, 0.16, 0.72], 0.12),
        ([-0.02, 0.05, 1.08], 0.07),
        ([0.12, -0.06, 1.42], 0.03),
    ],
    &[
        ([-0.36, 0.40, 0.12], 0.15),
        ([-0.78, 0.14, 0.30], 0.10),
        ([-1.14, 0.03, 0.22], 0.06),
        ([-1.42, -0.06, 0.42], 0.03),
    ],
    &[
        ([0.34, 0.36, 0.20], 0.13),
        ([0.74, 0.10, 0.44], 0.09),
        ([1.12, -0.06, 0.52], 0.03),
    ],
    &[
        ([0.04, 0.44, -0.36], 0.14),
        ([0.08, 0.13, -0.78], 0.09),
        ([0.34, -0.06, -1.18], 0.03),
    ],
];

/// Two great claws the redraw gave the crown: they rise past the break, so
/// the snag reads as a tree reaching up and not as a post.
const CLAWS: [Stations; 2] = [
    &[
        ([0.04, 4.15, 0.06], 0.13),
        ([0.40, 4.95, 0.34], 0.105),
        ([0.34, 5.85, 0.74], 0.075),
        ([0.70, 6.55, 0.80], 0.045),
        ([0.62, 7.05, 1.06], 0.012),
    ],
    &[
        ([-0.04, 3.75, -0.05], 0.12),
        ([-0.46, 4.40, -0.42], 0.095),
        ([-0.60, 5.35, -0.38], 0.07),
        ([-0.30, 6.10, -0.62], 0.045),
        ([-0.42, 6.62, -0.96], 0.012),
    ],
];

/// Twigs on the limbs' ends, fine as cracks against the sky.
const TWIGS: [Stations; 14] = [
    &[
        ([0.38, 5.40, 0.54], 0.055),
        ([0.80, 5.72, 0.36], 0.034),
        ([0.98, 6.22, 0.46], 0.01),
    ],
    &[
        ([0.34, 5.85, 0.74], 0.050),
        ([0.02, 6.32, 0.98], 0.030),
        ([0.08, 6.82, 1.20], 0.01),
    ],
    &[
        ([0.68, 6.52, 0.80], 0.032),
        ([1.02, 6.70, 0.62], 0.018),
        ([1.20, 7.02, 0.66], 0.01),
    ],
    &[
        ([-0.59, 5.30, -0.38], 0.050),
        ([-0.98, 5.70, -0.20], 0.030),
        ([-0.96, 6.22, -0.02], 0.01),
    ],
    &[
        ([-0.33, 6.02, -0.60], 0.032),
        ([0.06, 6.26, -0.74], 0.018),
        ([0.16, 6.66, -0.66], 0.01),
    ],
    &[
        ([1.40, 3.96, 1.05], 0.028),
        ([1.62, 4.35, 1.10], 0.018),
        ([1.56, 4.72, 1.24], 0.01),
    ],
    &[
        ([1.44, 3.99, 1.08], 0.022),
        ([1.78, 4.05, 1.36], 0.014),
        ([1.86, 4.30, 1.56], 0.01),
    ],
    &[
        ([1.10, 3.75, 0.80], 0.024),
        ([1.42, 3.62, 0.62], 0.014),
        ([1.72, 3.78, 0.52], 0.01),
    ],
    &[
        ([-1.33, 4.85, 0.57], 0.024),
        ([-1.42, 5.28, 0.50], 0.015),
        ([-1.30, 5.62, 0.58], 0.01),
    ],
    &[
        ([-1.35, 4.87, 0.58], 0.020),
        ([-1.70, 5.02, 0.72], 0.013),
        ([-1.84, 5.30, 0.70], 0.01),
    ],
    &[
        ([-1.02, 4.56, 0.41], 0.022),
        ([-1.38, 4.44, 0.26], 0.014),
        ([-1.62, 4.60, 0.12], 0.01),
    ],
    &[
        ([-0.077, 4.76, -0.68], 0.040),
        ([-0.26, 5.10, -1.02], 0.022),
        ([-0.18, 5.46, -1.22], 0.01),
    ],
    &[
        ([-0.09, 4.74, -0.66], 0.034),
        ([0.22, 4.96, -0.98], 0.018),
        ([0.52, 5.02, -1.10], 0.01),
    ],
    &[
        ([0.375, 2.365, -0.374], 0.046),
        ([0.72, 2.58, -0.62], 0.026),
        ([0.98, 2.94, -0.66], 0.01),
    ],
];

fn bark() -> SovereignMaterialSettings {
    Coat::Bark.into()
}

/// Bare, weathered heartwood: the splinters and the twigs.
fn pale_wood() -> SovereignMaterialSettings {
    finish([0.50, 0.47, 0.39], 0.95, 0.0)
}

/// One bracket fungus of cap radius `r` at `at`: a russet half-sphere
/// flattened to 0.28 of its height, over a cream underside 4% wider,
/// flattened to 0.12 and set 12 mm lower.
fn bracket(r: f32, at: [f32; 3]) -> [Generator; 2] {
    let cap = with_cut(
        sphere(r, 2, finish([0.40, 0.22, 0.12], 0.85, 0.0)),
        [0.0, 1.0],
        [0.5, 1.0],
        0.0,
    );
    let underside = sphere(r * 1.04, 2, Coat::Bone.into());
    [
        prim_scaled(cap, at, id_quat(), [1.0, 0.28, 1.0]),
        prim_scaled(
            underside,
            [at[0], at[1] - 0.012, at[2]],
            id_quat(),
            [1.0, 0.12, 1.0],
        ),
    ]
}

fn build_tree() -> Generator {
    let mut parts = Vec::new();
    for (foot, tip) in SPLINTER_FEET.into_iter().zip(SPLINTERS) {
        parts.push(prim(
            spine(&[(foot, 0.05), (tip, 0.01)], 4, 2, pale_wood()),
            [0.0; 3],
            id_quat(),
        ));
    }
    for (is_limb, stations) in LIMBS {
        let kind = if is_limb {
            spine(stations, 6, 3, bark())
        } else {
            spine(stations, 4, 2, pale_wood())
        };
        parts.push(prim(kind, [0.0; 3], id_quat()));
    }
    for (r, at) in BRACKETS {
        parts.extend(bracket(r, at));
    }
    for stations in ROOTS.into_iter().chain(CLAWS) {
        parts.push(prim(spine(stations, 8, 4, bark()), [0.0; 3], id_quat()));
    }
    for stations in TWIGS {
        parts.push(prim(spine(stations, 5, 3, bark()), [0.0; 3], id_quat()));
    }
    // An owl on the lowest limb, a raven on the highest splinter's foot.
    parts.extend(owl([0.40, 2.385, -0.38], 0.12, 0.92));
    parts.extend(raven([-1.10, 4.68, 0.46], 0.7, 1.0));
    let climb = ivy(
        &[
            &[
                [-0.16, 0.35],
                [-0.10, 1.0],
                [0.06, 1.6],
                [0.02, 2.3],
                [-0.08, 3.0],
            ],
            &[[0.06, 1.6], [0.17, 2.0]],
        ],
        0.13,
        0.07,
        7.5,
    );
    parts.push(climb.at([0.0, 0.0, -0.345]));
    let trunk = prim(solid(lathe(&TRUNK, 12, true, bark())), [0.0; 3], id_quat());
    assemble(vec![
        // The anchor: a 5 cm cube at the foot, the record's root.
        prim(
            solid(cuboid_tapered([0.05; 3], 0.0, Default::default())),
            [0.0; 3],
            id_quat(),
        ),
        nest(trunk, parts),
    ])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalogue::items::overhaul::assert_nothing_floats;

    /// Ruined, the snag keeps its limbs: a fought-over or uneasy settlement
    /// knocks its top-level parts askew one by one, and the trunk carries
    /// every limb, splinter and bracket, so none is knocked off it.
    #[test]
    fn a_ruined_snag_keeps_its_limbs() {
        for escalation in [0.5, 0.95] {
            for seed in 0..64_u64 {
                let mut g = DeadTree.build("");
                crate::pds::ruin::apply_ruin_bounded(
                    &mut g,
                    escalation,
                    seed,
                    DeadTree.ruin_max_lean(),
                );
                assert_nothing_floats(
                    &g,
                    &format!("dead_tree ruined at {escalation}, seed {seed}"),
                );
            }
        }
    }
}
