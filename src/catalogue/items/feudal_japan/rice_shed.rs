//! Rice shed - a poor Feudal-Japan secondary (#972). A hamlet's granary: a
//! box of silvered boards high on four posts, a round board on each against
//! the rats, a steep mossy straw roof with crossed poles, and the last
//! sheaves hung out to dry.

use crate::catalogue::items::util::{
    bind, cut_round, drum, firm, footing, jitter, limb, nest, slab,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::coats::Coat;
use super::garden::rock;
use super::joinery::{column, set, straw_rope, timber_frame};
use super::roofs::{Crest, Ends, Roof, Skin, bar};

pub struct RiceShed;

impl CatalogueEntry for RiceShed {
    fn slug(&self) -> &'static str {
        "rice_shed"
    }
    fn name(&self) -> &'static str {
        "Rice Shed"
    }
    fn description(&self) -> &'static str {
        "Granary of silvered boards on four rat-guarded posts under a steep mossy straw roof."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::FeudalJapan]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::FEUDAL_POOR
    }
    fn site(&self) -> crate::catalogue::SitePreference {
        crate::catalogue::SitePreference::ValleyFloor
    }

    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 4.0,
            min_spawn_dist: 22.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The floor of the box and the top of its walls; half its walls' sides.
const FLOOR: f32 = 1.72;
const HEAD: f32 = 3.32;
const HALF: [f32; 2] = [1.32, 0.98];

fn build_tree() -> Generator {
    let root = firm(slab([3.3, 0.30, 2.7], [0.0, 0.05, 0.0], Coat::Granite));
    let mut parts = vec![footing(3.3, 2.7, [0.0, 0.0], 4.0)];
    let mut plain = Vec::new();
    for (i, (x, z)) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]
        .into_iter()
        .enumerate()
    {
        let at = [x * 1.08, z * 0.76];
        parts.push(rock(
            [at[0], 0.20, at[1]],
            [0.25, 0.13, 0.24],
            i as f32,
            Coat::Stone,
        ));
        parts.push(column(at, [0.25, FLOOR], 0.115, Coat::SilverPlain));
        // The rats' board, a little out of true.
        parts.push(cut_round(
            &[
                (0.0, 0.0),
                (0.40, 0.0),
                (0.42, 0.035),
                (0.30, 0.075),
                (0.0, 0.085),
            ],
            16,
            [at[0], FLOOR - 0.24, at[1]],
            Coat::CypressEdge,
        ));
    }
    for z in [-0.76, 0.76] {
        plain.push(slab(
            [2.95, 0.17, 0.17],
            [0.0, FLOOR - 0.075, z],
            Coat::CedarPlain,
        ));
    }
    for x in [-1.08, 0.0, 1.08] {
        plain.push(slab(
            [0.15, 0.14, 2.35],
            [x, FLOOR + 0.07, 0.0],
            Coat::CedarPlain,
        ));
    }
    // The box, of boards laid flat, its frame outside.
    let high = HEAD + 0.15 - FLOOR - 0.12;
    parts.push(firm(slab(
        [2.0 * HALF[0], high, 2.0 * HALF[1]],
        [0.0, FLOOR + 0.12 + high / 2.0, 0.0],
        Coat::Silver(0.17),
    )));
    plain.extend(timber_frame(
        HALF,
        [FLOOR + 0.10, HEAD + 0.1],
        [3, 2],
        &[FLOOR + 0.19, HEAD - 0.02],
        0.12,
        Coat::CedarPlain,
    ));
    // The hatch in the front with its bar, and a paper charm on it.
    let z = -HALF[1] - 0.035;
    plain.push(slab(
        [0.80, 0.98, 0.06],
        [0.0, FLOOR + 0.72, z],
        Coat::HinokiPlain,
    ));
    for x in [-0.28, 0.0, 0.28] {
        plain.push(slab(
            [0.03, 0.96, 0.03],
            [x, FLOOR + 0.72, z - 0.03],
            Coat::CedarPlain,
        ));
    }
    plain.push(slab(
        [1.02, 0.085, 0.085],
        [0.0, FLOOR + 0.62, z - 0.075],
        Coat::CedarPlain,
    ));
    plain.push(slab(
        [0.15, 0.34, 0.012],
        [0.13, FLOOR + 0.98, z - 0.05],
        Coat::White,
    ));
    plain.push(slab(
        [0.07, 0.07, 0.014],
        [0.13, FLOOR + 1.06, z - 0.055],
        Coat::Vermilion,
    ));
    plain.push(slab(
        [0.022, 0.16, 0.014],
        [0.13, FLOOR + 0.93, z - 0.055],
        Coat::Cord,
    ));
    // The ladder: a log with notches cut into it, leaning on the sill.
    parts.push(limb(
        &[
            [0.42, 0.12, -2.05, 0.12],
            [0.40, 1.0, -1.55, 0.105],
            [0.38, FLOOR + 0.35, -1.10, 0.09],
        ],
        [8, 2],
        Coat::SilverPlain,
    ));
    for k in 0..6 {
        let t = (k as f32 + 0.6) / 6.0;
        let (y, z) = (0.12 + 1.85 * t, -2.05 + 0.98 * t);
        plain.push(slab(
            [0.26, 0.035, 0.13],
            [0.405, y, z - 0.075],
            Coat::HinokiPlain,
        ));
    }
    // The last sheaves of the year hang from a cane along the front, drying.
    for x0 in [-1.32_f32, 0.78] {
        for i in 0..3 {
            let x = x0 + 0.26 * i as f32;
            let long = 0.62 + 0.05 * jitter(i, 4);
            let y = HEAD - 0.62;
            parts.push(limb(
                &[
                    [x, y + 0.04, -1.24, 0.035],
                    [x, y - 0.10, -1.25, 0.042],
                    [x + 0.01, y - long * 0.7, -1.27, 0.105],
                    [x + 0.02, y - long, -1.28, 0.050],
                ],
                [8, 2],
                Coat::StrawPlain,
            ));
        }
    }
    plain.push(bar(
        [-1.55, HEAD - 0.26, -1.24],
        [1.55, HEAD - 0.25, -1.24],
        [0.05, 0.05],
        Coat::OldBamboo,
    ));
    for x in [-1.40, 1.40] {
        plain.push(bar(
            [x, HEAD - 0.25, -1.27],
            [x, HEAD - 0.12, -0.90],
            [0.05, 0.05],
            Coat::SilverPlain,
        ));
    }
    // A hoe and a straw hat left against a post.
    plain.push(bar(
        [1.42, 0.18, -0.98],
        [1.22, 1.52, -0.90],
        [0.036, 0.036],
        Coat::HinokiPlain,
    ));
    plain.push(bar(
        [1.44, 0.23, -0.98],
        [1.36, 0.20, -1.24],
        [0.15, 0.022],
        Coat::Iron,
    ));
    parts.extend(bind(plain));
    let mut hat = cut_round(
        &[
            (0.0, 0.17),
            (0.05, 0.16),
            (0.27, 0.0),
            (0.25, 0.0),
            (0.0, 0.13),
        ],
        14,
        [-1.08, 0.98, -0.89],
        Coat::StrawPlain,
    );
    hat.transform.rotation = crate::catalogue::items::util::quat_x(-1.35);
    parts.push(hat);
    parts.push(drum(0.03, 0.10, 6, [-1.08, 1.05, -0.84], Coat::CedarPlain));
    parts.extend(set(
        straw_rope([-0.62, 0.0, 0.0], [0.62, 0.0, 0.0], [0.09, 0.05], 3),
        [0.0, FLOOR + 1.27, -HALF[1] - 0.12],
        0.0,
    ));
    parts.push(
        Roof {
            half: [2.02, 1.72],
            run: 1.72,
            rise: 1.75,
            straight: 0.86,
            ends: Ends::Gablet(0.92, 0.30),
            lift: 0.20,
            reach: 1.3,
            over: 0.62,
            skin: Skin::OldStraw,
            frame: Coat::CedarPlain,
            tips: Coat::SilverPlain,
            crest: Crest::Poles,
        }
        .on([0.0, HEAD, 0.0]),
    );
    nest(root, parts)
}
