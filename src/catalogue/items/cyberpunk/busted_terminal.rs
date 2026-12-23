//! Busted terminal - a public screen nobody has mended for years (#972),
//! under its hood like a telephone's. The screen is cracked and shows only a
//! cat's face, dimly; somebody has set a plant on its head and a cushion at
//! its foot, where the real cat waits.

use crate::catalogue::items::util::{
    battered, carried, cushion, drum, firm, footing, limb, nest, quat_mul, quat_x, quat_z, slab,
    tipped, worn,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::coats::Coat;
use super::fx;
use super::market::{bar, cat, plant};
use super::pack::packed;
use super::tubes::{CAT, Sketch};

pub struct BustedTerminal;

impl CatalogueEntry for BustedTerminal {
    fn slug(&self) -> &'static str {
        "busted_terminal"
    }
    fn name(&self) -> &'static str {
        "Busted Terminal"
    }
    fn description(&self) -> &'static str {
        "A leaning public screen, cracked, with a plant on its head and a cat at its foot."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Prop
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Cyberpunk]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::CYBER_POOR
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 1.2,
            min_spawn_dist: 20.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

fn build_tree() -> Generator {
    let root = firm(slab([1.20, 0.18, 1.10], [0.0, 0.09, 0.0], Coat::Stone));
    // All of it leans back and to one side, as one.
    let lean = quat_mul(quat_x(0.07), quat_z(-0.055));
    let foot = [0.02, 0.17, 0.12];
    let mut shell = vec![
        firm(battered(
            [0.62, 1.20, 0.44],
            [0.0, -0.04, 0.0],
            [0.0, 0.10],
            0.05,
            Coat::Petrol,
        )),
        worn([0.92, 0.94, 0.10], 0.045, [0.0, 1.56, 0.20], Coat::Enamel),
        worn(
            [0.10, 0.926, 0.52],
            0.045,
            [-0.43, 1.56, -0.02],
            Coat::Enamel,
        ),
        worn(
            [0.10, 0.926, 0.52],
            0.045,
            [0.43, 1.56, -0.02],
            Coat::Enamel,
        ),
        worn([1.00, 0.12, 0.66], 0.05, [0.0, 2.06, -0.03], Coat::Red),
    ];
    let mut plain = vec![
        // the desk and its keys
        tipped(
            slab([0.72, 0.06, 0.40], [0.0, 1.17, -0.10], Coat::Zinc),
            quat_x(-0.16),
        ),
        slab([0.66, 0.60, 0.10], [0.0, 1.58, 0.10], Coat::Iron),
        slab([0.05, 0.40, 0.05], [0.33, 1.52, 0.02], Coat::Rubber),
        // the hatch at its foot, hanging by one hinge
        slab([0.44, 0.62, 0.03], [0.0, 0.52, -0.222], Coat::Dark),
        tipped(
            slab([0.44, 0.62, 0.025], [-0.10, 0.43, -0.27], Coat::Mint),
            quat_z(0.30),
        ),
    ];
    for (k, x) in [-0.20, -0.07, 0.06, 0.19].into_iter().enumerate() {
        for r in 0..2 {
            if k == 2 && r == 1 {
                continue;
            }
            let z = -0.05 - 0.10 * r as f32;
            let y = 1.215 + 0.16 * (z + 0.10);
            plain.push(slab([0.09, 0.03, 0.07], [x, y - 0.006, z], Coat::Cream));
        }
    }
    // Cables out of the hatch, and one up the back.
    for (k, coat) in [Coat::Red, Coat::Rubber, Coat::Yellow]
        .into_iter()
        .enumerate()
    {
        let x = 0.12 - 0.09 * k as f32;
        let out = -0.34 - 0.05 * k as f32;
        plain.push(bar([x, 0.60, -0.23], [x + 0.03, 0.42, out], 0.013, coat));
        plain.push(bar(
            [x + 0.03, 0.43, out],
            [x - 0.02, 0.05, out - 0.05],
            0.013,
            coat,
        ));
    }
    plain.push(bar(
        [0.20, 0.3, 0.24],
        [0.20, 2.0, 0.265],
        0.022,
        Coat::Rubber,
    ));
    plain.push(bar([0.28, 0.3, 0.24], [0.28, 1.4, 0.26], 0.016, Coat::Red));
    plain.push(slab([0.42, 0.34, 0.05], [-0.12, 1.62, 0.255], Coat::Zinc));
    for k in 0..4 {
        plain.push(slab(
            [0.36, 0.03, 0.04],
            [-0.12, 1.50 + 0.08 * k as f32, 0.275],
            Coat::Iron,
        ));
    }
    let mut lit = Sketch::default();
    // The screen: glass, the picture that is left, the crack.
    lit.bar(Coat::Black, [0.0, 1.60, 0.045], [0.58, 0.50, 0.03]);
    lit.picture(
        &CAT,
        [0.03, 1.60, 0.022],
        0.40,
        0.0085,
        [Coat::Cyan, Coat::Magenta, Coat::Cyan],
    );
    lit.line(
        Coat::Cream,
        &[
            [0.29, 1.80, 0.026],
            [0.19, 1.74, 0.026],
            [0.21, 1.66, 0.026],
            [0.10, 1.60, 0.026],
            [0.13, 1.47, 0.026],
        ],
        0.004,
    );
    lit.rod(Coat::Cream, [0.19, 1.74, 0.026], [0.12, 1.83, 0.026], 0.004);
    lit.rod(Coat::Cream, [0.10, 1.60, 0.026], [0.02, 1.56, 0.026], 0.004);
    lit.bar(Coat::Lantern, [-0.34, 2.02, -0.34], [0.10, 0.05, 0.05]);
    plain.push(lit.at([0.0; 3]));
    plain.extend(plant([-0.16, 2.12, 0.0], 0.62, Coat::Yellow, 9));
    plain.push(drum(0.07, 0.15, 10, [0.28, 2.19, -0.06], Coat::Red));
    shell.extend(plain);

    let mut parts = carried(shell, foot, lean, 1.0);
    parts[0].audio = fx::electric_crackle();
    parts.push(cushion(
        [0.21, 0.055, 0.19],
        [0.7, 0.9],
        [8, 18],
        [-0.36, 0.22, -0.34],
        Coat::Plum,
    ));
    parts.extend(cat([-0.36, 0.26, -0.33], 0.42, 0.35, Coat::Iron));
    // A bowl for it.
    parts.push(limb(
        &[[0.36, 0.18, -0.38, 0.05], [0.36, 0.24, -0.38, 0.08]],
        [12, 2],
        Coat::Cream,
    ));
    parts.push(fx::spark_burst([0.10, 0.70, -0.16], 0xB057_ED00));
    let paint = [(Coat::Rubber, Coat::Iron), (Coat::Dark, Coat::Iron)];
    let mut parts = packed(parts, &paint);
    parts.push(footing(1.1, 1.0, [0.0, 0.0], 1.2));
    nest(root, parts)
}
