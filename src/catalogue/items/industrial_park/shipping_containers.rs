//! Shipping containers - an Industrial-Park prop: four steel boxes as the
//! crane set them down, two side by side and two across their backs with
//! their doors to the front. Each wears its line's paint and its picture,
//! white on the ribbed side, as large as the side takes.

use std::collections::HashMap;
use std::f32::consts::{FRAC_PI_2, PI};

use crate::catalogue::items::util::{
    bind_walls, firm, id_quat, nest, number, numbers, plus, prim, quat_y, slab, tipped, turned,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::{Fp3, Generator, GeneratorKind};
use crate::seeded_defaults::ThemeArchetype;

use super::coats::{BLUE, Coat, GREEN, RED, YELLOW};
use super::fittings::{Picture, stencil};

pub struct ShippingContainers;

impl CatalogueEntry for ShippingContainers {
    fn slug(&self) -> &'static str {
        "shipping_containers"
    }
    fn name(&self) -> &'static str {
        "Shipping Containers"
    }
    fn description(&self) -> &'static str {
        "Four ribbed steel containers in bright paint, a gear, a flame and a hand white on their sides."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Prop
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::IndustrialPark]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::INDUSTRIAL_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 2.5,
            min_spawn_dist: 22.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// A container's length, height and width.
pub(super) const SIZE: [f32; 3] = [5.5, 2.6, 2.4];

/// What stands round a container's skin, as one ornament: a frame of posts
/// and rails, steel castings at the corners, a white band on both long sides,
/// and the two door leaves at its +X end with their lock bars. The rules that
/// say where name no paint, so that a stack of containers in one book says
/// them once.
fn frame(paint: Coat) -> GeneratorKind {
    let [w, h, d] = SIZE;
    let boxed = |size: [f32; 3], at: [f32; 3]| {
        let corner = [
            at[0] + (w - size[0]) / 2.0,
            at[1] - size[1] / 2.0,
            at[2] + (d - size[2]) / 2.0,
        ];
        format!("~1: B({},{})", numbers(&corner), numbers(&size))
    };
    let [mut posts, mut castings, mut bands] = [const { Vec::new() }; 3];
    let (mut bars, mut handles) = (Vec::new(), Vec::new());
    for z in [-1.0, 1.0] {
        let side = z * (d / 2.0 - 0.06);
        for x in [-1.0, 1.0] {
            let at = [x * (w / 2.0 - 0.07), h / 2.0, side];
            posts.push(boxed([0.14, h - 0.1, 0.14], at));
            for y in [0.1, h - 0.1] {
                let at = [x * (w / 2.0 - 0.10), y, z * (d / 2.0 - 0.09)];
                castings.push(boxed([0.26, 0.20, 0.22], at));
            }
        }
        for y in [0.075, h - 0.075] {
            posts.push(boxed([w - 0.1, 0.13, 0.11], [0.0, y, side]));
        }
        let band = [0.0, 0.40, z * (d / 2.0 - 0.045)];
        bands.push(boxed([w - 1.0, 0.16, 0.03], band));
    }
    for x in [-1.0, 1.0] {
        for y in [0.085, h - 0.085] {
            let at = [x * (w / 2.0 - 0.05), y, 0.0];
            posts.push(boxed([0.12, 0.13, d - 0.2], at));
        }
    }
    let leaf = d / 2.0 - 0.18;
    for z in [-1.0, 1.0] {
        let at = [w / 2.0 - 0.07, h / 2.0, z * (leaf / 2.0 + 0.015)];
        posts.push(boxed([0.07, h - 0.34, leaf], at));
        for (bar, long) in [(0.22, 0.15), (0.80, 0.32)] {
            let x = w / 2.0 + 0.005;
            let foot = [x + w / 2.0, 0.16, z * bar + d / 2.0];
            bars.push(format!("~1: D({},{})", numbers(&foot), number(h - 0.32)));
            let at = [x + 0.03, 1.05, z * (bar - long / 2.0 + 0.02)];
            handles.push(boxed([0.035, 0.05, long], at));
        }
    }
    let laid = |bits: Vec<String>| bits.join(" | ");
    GeneratorKind::Shape {
        grammar_source: format!(
            "Lot --> Size(0.001, 0.001, 0.001) Split(Z) {{ ~1: Fr | ~1: Ca | ~1: Ba | ~1: Lo }}\n\
             Fr --> Mat(\"Frame\") FrB\nCa --> Mat(\"Steel\") CaB\nBa --> Mat(\"White\") BaB\nLo --> Mat(\"Bright\") LoB\n\
             FrB --> Split(Z) {{ {} }}\nCaB --> Split(Z) {{ {} | {} }}\nBaB --> Split(Z) {{ {} }}\nLoB --> Split(Z) {{ {} }}\n\
             B(x, y, z, a, b, c) --> Translate(x, y, z) Size(a, b, c) I(\"Bar\")\n\
             D(x, y, z, l) --> Translate(x - 0.028, y, z - 0.028) Size(0.056, l, 0.056) I(\"Disc\")",
            laid(posts),
            laid(castings),
            laid(handles),
            laid(bands),
            laid(bars),
        ),
        root_rule: "Lot".to_string(),
        footprint: Fp3([0.001, 0.0, 0.001]),
        seed: 1,
        materials: HashMap::from(
            [
                ("Frame", paint),
                ("Steel", Coat::Steel),
                ("White", Coat::White),
                ("Bright", Coat::Bright),
            ]
            .map(|(slot, coat)| (slot.to_string(), coat.into())),
        ),
        round_meshes: vec!["Disc".to_string()],
        solid_meshes: vec!["None".to_string()],
    }
}

/// A container standing on `sole`, turned by `yaw`, its doors at its own +X
/// end: a ribbed skin inside its [`frame`], and its picture white on both
/// long sides.
pub(super) fn container(
    sole: [f32; 3],
    yaw: f32,
    paint: ([f32; 3], Coat),
    wears: Picture,
) -> Vec<Generator> {
    let [w, h, d] = SIZE;
    let turn = quat_y(yaw);
    let put = |at: [f32; 3]| plus(sole, turned(turn, at));
    let skin = slab(
        [w - 0.16, h - 0.10, d - 0.10],
        put([0.0, h / 2.0, 0.0]),
        Coat::Ribbed(paint.0, 0.24),
    );
    let mut out = vec![
        firm(tipped(skin, turn)),
        prim(frame(paint.1), put([-w / 2.0, 0.0, -d / 2.0]), turn),
    ];
    for (z, facing) in [(-1.0, 0.0), (1.0, PI)] {
        let at = put([-1.25 * z, h / 2.0 + 0.2, z * (d / 2.0 - 0.042)]);
        out.push(stencil(wears, Coat::White, 1.45, at, quat_y(yaw + facing)));
    }
    out
}

fn build_tree() -> Generator {
    let up = SIZE[1] + 0.005;
    let mut parts = container([0.05, 0.0, 1.22], 0.0, (GREEN, Coat::Green), Picture::Drop);
    // Two across their backs, their doors to the front.
    for (x, askew, paint, wears) in [
        (-1.36, 0.02, (YELLOW, Coat::Yellow), Picture::Hand),
        (1.24, -0.04, (RED, Coat::Red), Picture::Flame),
    ] {
        parts.extend(container([x, up, 0.0], FRAC_PI_2 + askew, paint, wears));
    }
    let mut first = container([-0.05, 0.0, -1.22], 0.0, (BLUE, Coat::Blue), Picture::Gear);
    let mut root = first.remove(0);
    root.transform.rotation = id_quat();
    parts.extend(first);
    nest(root, bind_walls(parts))
}
