//! Coastal Resort gateway - the promenade gate (#972). Two slender minarets
//! under turquoise domes, and between them a pink wall with an arch of many
//! foils, a bulb at every cusp. On its cornice a great scallop opens, and two
//! sea-horses keep it, the way lions keep a coat of arms. Strings of bulbs
//! come down to it from the minarets' balconies.

use std::f32::consts::PI;

use crate::catalogue::items::fx::light::{Lamp, lit};
use crate::catalogue::items::util::{
    attach, boss, cut_round, firm, footing, id_quat, nest, plus, prim, quat_y, slab,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::{Fp3, Generator, GeneratorKind};
use crate::seeded_defaults::ThemeArchetype;

use super::beach::{bulb, strung, tub};
use super::coats::{Coat, Hue, TURQUOISE, WHITE};
use super::domes::minaret;
use super::figures::{gull, sea_horse};
use super::fx;
use super::icing::{
    Arch, Head, Icing, bound, column, cornice, cornice_high, head_line, knob, shell, starfish,
    waves,
};

pub struct CoastalResortGateway;

impl CatalogueEntry for CoastalResortGateway {
    fn slug(&self) -> &'static str {
        "coastal_resort_gateway"
    }
    fn name(&self) -> &'static str {
        "Promenade Gate"
    }
    fn description(&self) -> &'static str {
        "Two slender minarets, a many-foiled arch in bulbs, and a scallop kept by sea-horses."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Gateway
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::CoastalResort]
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 3.5,
            min_spawn_dist: 8.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The terrace's top, half the way between the jambs, the lintel's underside.
const SILL: f32 = 0.30;
const HALF: f32 = 1.62;
const LINTEL: f32 = 3.98;
/// The wall between the minarets: half its length, its thickness, its top.
const WALL: [f32; 3] = [2.16, 0.62, 4.62];
/// The arch before and behind the way: its width, where it springs, its foils.
const ARCH: [f32; 2] = [2.74, 2.34];
const FOILS: usize = 7;
/// A minaret: how far out, its shaft, and its height to the balcony.
const MINARET: [f32; 3] = [2.46, 0.40, 4.75];

/// What stands on the cornice at the height `up`: the shell between its two
/// keepers.
fn crest(up: f32) -> Vec<Generator> {
    let mut w = Icing::new();
    // A stepped foot, a scroll of waves on it.
    w.block(WHITE, [2.30, 0.20, 0.62], [0.0, up + 0.09, 0.0]);
    w.block(WHITE, [1.30, 0.17, 0.52], [0.0, up + 0.26, 0.0]);
    let one = shell(1.02, 11, [WHITE, Coat::Paint(Hue::Shell)], Coat::Gold);
    w.set(&one, [0.0, up + 0.30, -0.02], id_quat());
    // Pearls along its rim.
    for i in 0..11 {
        let a = -1.28 + 2.56 * (i as f32 + 0.5) / 11.0;
        let far = 1.02 * (1.0 - 0.20 * (a / 1.28).powi(2)) + 0.05;
        w.set(
            &knob(Coat::Bulb, 0.052),
            [far * a.sin(), up + 0.30 + far * a.cos(), -0.02],
            id_quat(),
        );
    }
    let mut parts = vec![w.here()];
    for e in [-1.0, 1.0] {
        // Each looks at the shell.
        let yaw = if e < 0.0 { 0.0 } else { PI };
        parts.push(cut_round(
            &[
                (0.0, 0.0),
                (0.25, 0.0),
                (0.25, 0.07),
                (0.19, 0.11),
                (0.19, 0.20),
                (0.23, 0.24),
                (0.0, 0.24),
            ],
            14,
            [e * 1.62, up - 0.01, 0.0],
            WHITE,
        ));
        parts.extend(sea_horse(
            [e * 1.62, up + 0.225, 0.0],
            yaw,
            1.22,
            Hue::Turquoise,
            Coat::Gold,
        ));
    }
    parts
}

/// The arch, its wall and what is piped on it, on the side `f` of the way.
fn face(f: f32) -> Icing {
    let mut w = Icing::new();
    // Bulbs in the hollow of every foil.
    let around = head_line(Head::Foils(FOILS), ARCH[0], ARCH[1], 0.17);
    for i in 0..=FOILS {
        let at = around[(i * 5).min(around.len() - 1)];
        w.set(&knob(Coat::Bulb, 0.062), [at[0], at[1], -0.05], id_quat());
    }
    // A slim column under either end of the arch, with bulbs up its side.
    for e in [-1.0, 1.0] {
        let x = e * (ARCH[0] / 2.0 + 0.10);
        w.set(
            &column(WHITE, 0.085, ARCH[1] - SILL + 0.03),
            [x, SILL - 0.01, 0.0],
            id_quat(),
        );
    }
    // The frieze over it.
    let long = 2.0 * WALL[0] - 0.62;
    w.set(
        &waves(TURQUOISE, long, 0.22, 11),
        [0.0, WALL[2] - 0.28, -0.012],
        id_quat(),
    );
    for y in [-0.42, -0.135] {
        w.block(WHITE, [long + 0.1, 0.045, 0.05], [0.0, WALL[2] + y, 0.0]);
    }
    for e in [-1.0, 1.0] {
        w.set(
            &starfish(0.17, Coat::Gold),
            [e * 1.72, 3.62, -0.02],
            id_quat(),
        );
    }
    let mut all = Icing::new();
    let turn = if f < 0.0 { 0.0 } else { PI };
    all.set(&w, [0.0, 0.0, f * (WALL[1] / 2.0 + 0.012)], quat_y(turn));
    all
}

fn build_tree() -> Generator {
    // The terrace in its white kerb, a lower step before and behind it.
    let root = firm(slab([6.05, 0.58, 2.80], [0.0, SILL - 0.31, 0.0], WHITE));
    let mut parts = vec![firm(slab(
        [5.70, 0.08, 2.45],
        [0.0, SILL - 0.04, 0.0],
        Coat::Terrace,
    ))];
    for f in [-1.0, 1.0] {
        parts.push(firm(cut_round(
            &[(0.0, -0.3), (1.90, -0.3), (1.90, 0.148), (0.0, 0.148)],
            32,
            [0.0, 0.0, f * 0.92],
            WHITE,
        )));
    }
    let [half, thick, top] = WALL;
    for e in [-1.0, 1.0] {
        let wide = half - HALF;
        parts.push(firm(slab(
            [wide, top - SILL + 0.06, thick - 0.03],
            [e * (HALF + wide / 2.0), (top + SILL - 0.06) / 2.0, 0.0],
            Coat::Stucco(Hue::Shell),
        )));
        // A white foot to it.
        parts.push(slab(
            [wide + 0.05, 0.34, thick + 0.09],
            [e * (HALF + wide / 2.0 + 0.03), SILL + 0.16, 0.0],
            WHITE,
        ));
    }
    parts.push(firm(slab(
        [2.0 * HALF + 0.06, top - LINTEL, thick - 0.034],
        [0.0, (top + LINTEL) / 2.0, 0.0],
        Coat::Stucco(Hue::Shell),
    )));
    let arch = Arch {
        long: 2.0 * half - 0.02,
        wide: ARCH[0],
        spring: ARCH[1],
        top: top - 0.004,
        thick,
        head: Head::Foils(FOILS),
    };
    parts.push(arch.draw(Coat::Stucco(Hue::Shell), WHITE).here());
    parts.push(face(-1.0).here());
    parts.push(face(1.0).here());
    // The shelf the arch springs from: it closes the wall's underside.
    for e in [-1.0, 1.0] {
        let wide = half - ARCH[0] / 2.0 - 0.02;
        parts.push(slab(
            [wide, 0.09, thick + 0.10],
            [e * (ARCH[0] / 2.0 + 0.01 + wide / 2.0), ARCH[1] - 0.02, 0.0],
            WHITE,
        ));
    }
    parts.extend(cornice(
        [2.0 * half, thick],
        [0.0, top - 0.02, 0.0],
        0.19,
        0.17,
    ));
    parts.extend(crest(top - 0.02 + cornice_high(0.19)));

    let [out, r, high] = MINARET;
    for e in [-1.0, 1.0] {
        let foot = [e * out, SILL, 0.0];
        parts.extend(minaret(
            foot,
            r,
            high,
            Coat::Stucco(Hue::Cream),
            Hue::Turquoise,
        ));
        // A globe on a bracket shows the way at night.
        let globe = [e * 1.90, 2.86, -0.72];
        let mut w = Icing::new();
        w.strap(
            Coat::Gold,
            &[[0.0, 0.0], [0.17, 0.05], [0.30, 0.16], [0.36, 0.30]],
            [0.05, 0.035],
            0.045,
            0.0,
        );
        w.stump(
            Coat::Gold,
            [0.15, 0.07, 0.15],
            [0.36, 0.325, 0.0],
            id_quat(),
            0.4,
        );
        parts.push(w.part([globe[0], globe[1] - 0.45, -0.36], quat_y(PI / 2.0)));
        parts.push(lit(
            boss([0.15; 3], [8, 12], globe, Coat::Globe),
            Lamp::Bulb { over: 2.5 },
        ));
        // Bulbs down from the balcony to the crest, before and behind.
        for f in [-1.0, 1.0] {
            let from = [e * (out - 0.28), SILL + high + 0.16, f * 0.30];
            let to = [e * 0.98, top + 0.72, f * 0.30];
            parts.push(strung(from, to, 0.20, 5, &[bulb(0.055)]).here());
            parts.extend(tub(
                [e * 2.42, SILL - 0.01, f * 1.02],
                0.25,
                Coat::Bloom,
                [0.32, 0.62],
            ));
        }
    }
    parts.extend(gull([0.62, SILL - 0.005, -1.62 + 0.30], 2.2));

    // The veil: its edges lie bedded in the jambs, the lintel and the floor.
    let tall = LINTEL - SILL + 0.09;
    let mut parts = bound(parts);
    parts.push(prim(
        GeneratorKind::Gateway {
            size: Fp3([2.0 * HALF + 0.09, tall, 0.36]),
        },
        plus([0.0, SILL - 0.045, 0.0], [0.0, tall / 2.0, 0.0]),
        id_quat(),
    ));
    let mut gate = nest(root, parts);
    attach(&mut gate, footing(5.6, 2.5, [0.0, 0.0], 3.5));
    gate.audio = fx::sea_breeze();
    gate
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The functional zone must survive assembly - a gateway without its
    /// `GeneratorKind::Gateway` child is set-dressing, not a gate.
    #[test]
    fn build_carries_exactly_one_gateway_zone() {
        fn count_zones(node: &Generator) -> usize {
            let own = matches!(node.kind, GeneratorKind::Gateway { .. }) as usize;
            own + node.children.iter().map(count_zones).sum::<usize>()
        }
        assert_eq!(count_zones(&CoastalResortGateway.build("")), 1);
    }
}
