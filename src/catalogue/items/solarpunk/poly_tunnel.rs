//! Poly-tunnel - the poor greenhouse of the Solarpunk set. Willow rods bent
//! over two beds and tied to a ridge pole; the back is still covered by its
//! old film, patched with bits of solar cloth, and glows at night like a lantern, the front
//! is rolled up for the summer over tomatoes, beans and lettuces.

use std::f32::consts::{FRAC_PI_2, PI};

use crate::catalogue::items::util::{
    assemble, bind, drum, finish, firm, footing, hoop, limb, prim_scaled, quat_x, quat_z, slab,
    strut, thrown, tube, with_cut, worn,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::{Generator, SovereignMaterialSettings};
use crate::seeded_defaults::ThemeArchetype;

use super::coats::{Coat, Glass, LAMPLIGHT, dusk};
use super::joinery::cutout;
use super::plants::{Garden, Plant};

pub struct PolyTunnel;

const CLEARANCE: f32 = 4.0;

impl CatalogueEntry for PolyTunnel {
    fn slug(&self) -> &'static str {
        "poly_tunnel"
    }
    fn name(&self) -> &'static str {
        "Poly-Tunnel"
    }
    fn description(&self) -> &'static str {
        "Willow hoops over two beds: old patched film behind, tomatoes and beans in the open front."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Solarpunk]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::SOLAR_POOR
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: CLEARANCE,
            min_spawn_dist: 26.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The hoops' spread and rise over the kerb, and where the beds lie.
const SPREAD: f32 = 1.80;
const RISE: f32 = 2.15;
const KERB: f32 = 0.42;
/// The covered part starts here and runs to the back.
const COVER: [f32; 2] = [0.02, 2.98];

/// The point of a hoop `turn` round it from the right foot, `out` larger.
fn over(turn: f32, out: f32) -> [f32; 2] {
    [
        (SPREAD + out) * turn.cos(),
        KERB + (RISE + out) * turn.sin(),
    ]
}

/// The old film, with the lamp of the evening's work behind it.
fn film(color: [f32; 3]) -> SovereignMaterialSettings {
    dusk(finish(color, 0.30, 0.0), LAMPLIGHT, 0.42)
}

fn build_tree() -> Generator {
    let mut parts = vec![footing(4.25, 6.55, [0.0, 0.0], CLEARANCE)];
    parts.push(firm(slab([4.15, 0.22, 6.45], [0.0, 0.10, 0.0], Coat::Soil)));
    parts.push(firm(slab(
        [0.78, 0.06, 6.60],
        [0.0, 0.225, -0.02],
        Coat::Deck,
    )));
    // The beds between their boards.
    for s in [-1.0_f32, 1.0] {
        parts.push(firm(worn(
            [0.09, 0.40, 6.2],
            0.02,
            [s * 1.84, 0.24, 0.0],
            Coat::Honey,
        )));
        parts.push(firm(worn(
            [0.07, 0.34, 6.1],
            0.02,
            [s * 0.44, 0.21, 0.0],
            Coat::Honey,
        )));
        parts.push(slab([1.36, 0.30, 6.12], [s * 1.14, 0.20, 0.0], Coat::Soil));
        for z in [-3.07, 3.07_f32] {
            parts.push(firm(worn(
                [1.42, 0.36, 0.08],
                0.02,
                [s * 1.14, 0.22, z],
                Coat::Honey,
            )));
        }
    }
    // The hoops, the front one doubled.
    for z in [-3.02, -2.92, -2.0, -1.0, 0.0, 1.5, 3.02_f32] {
        let rod: Vec<[f32; 4]> = (0..=10)
            .map(|i| {
                let [x, y] = over(PI * i as f32 / 10.0, 0.0);
                let foot = if i % 10 == 0 { -0.2 } else { 0.0 };
                [x, y + foot, z, 0.030]
            })
            .collect();
        parts.push(limb(&rod, [6, 3], Coat::Ash));
    }
    let mut poles = Vec::new();
    for turn in [0.62, FRAC_PI_2, PI - 0.62] {
        let [x, y] = over(turn, -0.045);
        poles.push(strut(
            [x, y, -3.25],
            [x, y, 3.2],
            0.026,
            6,
            Coat::Honey.into(),
        ));
    }
    // Strings for the tomatoes, from the ridge to the beds.
    for z in [-2.6, -1.9, -1.2, -0.5_f32] {
        for s in [-1.0, 1.0] {
            poles.push(strut(
                [s * 0.9, 0.3, z],
                [s * 0.75, 2.36, z],
                0.007,
                4,
                Coat::Lime.into(),
            ));
        }
    }
    parts.extend(bind(poles));

    // The film over the back: half a pipe, a little taller than it is wide.
    let shell = |out: f32, from: f32, to: f32, z: [f32; 2], coat: SovereignMaterialSettings| {
        let r = SPREAD + out;
        let kind = with_cut(
            tube(r, 0.95 * r, z[1] - z[0], 22, coat),
            [from, to],
            [0.0, 1.0],
            0.0,
        );
        prim_scaled(
            kind,
            [0.0, KERB, (z[0] + z[1]) / 2.0],
            quat_x(FRAC_PI_2),
            [1.0, 1.0, (RISE + out) / r],
        )
    };
    parts.push(shell(0.055, 0.5, 1.0, COVER, film([0.72, 0.78, 0.62])));
    for (from, to, z, coat) in [
        (0.56, 0.66, [0.35, 1.05], Coat::Cells(Glass::Rose)),
        (0.84, 0.93, [1.55, 2.45], Coat::Cells(Glass::Sky)),
        (0.69, 0.76, [2.05, 2.55], Coat::Cells(Glass::Amber)),
    ] {
        parts.push(shell(0.068, from, to, z, coat.into()));
    }
    // Its back end, with a door found somewhere else.
    let mut end: Vec<[f32; 2]> = (0..=16).map(|i| over(PI * i as f32 / 16.0, 0.03)).collect();
    end.push([-SPREAD - 0.03, 0.1]);
    end.push([SPREAD + 0.03, 0.1]);
    parts.push(cutout(
        &end,
        [0.0, 0.0, 2.995],
        quat_x(0.0),
        film([0.74, 0.79, 0.64]),
    ));
    parts.extend(bind(back_door()));
    // The front's film, rolled up on the poles at its sides.
    for s in [-1.0_f32, 1.0] {
        let [x, y] = over(0.50, 0.09);
        let roll: Vec<[f32; 4]> = (0..=6)
            .map(|i| {
                let t = i as f32 / 6.0;
                let sag = 0.05 * (t * PI * 3.0).sin().abs();
                [
                    s * x,
                    y - sag,
                    -3.12 + 3.16 * t,
                    0.085 - 0.02 * (i % 2) as f32,
                ]
            })
            .collect();
        parts.push(limb(&roll, [8, 3], Coat::Lime));
    }

    // Rain is caught beside the door.
    parts.push(firm(thrown(
        &[
            (0.0, 0.0),
            (0.24, 0.0),
            (0.30, 0.35),
            (0.27, 0.72),
            (0.23, 0.72),
            (0.22, 0.60),
            (0.0, 0.60),
        ],
        16,
        [1.45, 0.20, -3.42],
        Coat::Honey,
    )));
    for y in [0.36, 0.76] {
        parts.push(hoop(
            [0.285, 0.014],
            [5, 18],
            [1.45, y, -3.42],
            Coat::Copper,
        ));
    }
    parts.push(drum(0.235, 0.03, 16, [1.45, 0.84, -3.42], Coat::Water));
    parts.push(firm(thrown(
        &[
            (0.0, 0.0),
            (0.12, 0.0),
            (0.13, 0.20),
            (0.07, 0.25),
            (0.0, 0.25),
        ],
        12,
        [0.62, 0.0, -3.62],
        Coat::Copper,
    )));
    parts.push(strut(
        [0.52, 0.08, -3.66],
        [0.30, 0.28, -3.74],
        0.018,
        6,
        Coat::Copper.into(),
    ));
    parts.push(limb(
        &[
            [0.72, 0.18, -3.60, 0.012],
            [0.82, 0.30, -3.57, 0.012],
            [0.66, 0.38, -3.61, 0.012],
            [0.60, 0.25, -3.63, 0.012],
        ],
        [5, 3],
        Coat::Copper,
    ));

    let y = 0.335;
    let mut bed = Garden::new(17).sides(4);
    for (i, z) in [-2.6, -1.9, -1.2, -0.5_f32].into_iter().enumerate() {
        let k = i as f32;
        bed = bed
            .with(Plant::Tomato(1.55 + 0.08 * k), [0.9, y, z], 80.0 * k)
            .with(
                Plant::Tomato(1.70 - 0.08 * k),
                [-0.9, y, z],
                30.0 + 80.0 * k,
            )
            .with(Plant::Lettuce(0.95), [0.62, y, z + 0.33], 40.0 * k)
            .with(Plant::Lettuce(1.05), [-0.63, y, z + 0.32], 55.0 * k)
            .with(Plant::Chard(1.15), [1.35, y, z + 0.30], 90.0 * k);
    }
    // Beans go up the open hoops.
    for (x, z, h, turn) in [
        (-1.62, -2.96, 1.75, 0.0),
        (-1.66, -2.02, 1.60, 120.0),
        (-1.66, -1.02, 1.70, 240.0),
        (1.62, -2.02, 1.50, 60.0),
    ] {
        bed = bed.with(Plant::Bean(h), [x, y - 0.05, z], turn);
    }
    parts.push(
        bed.all([
            (Plant::Nasturtium(6.0), [-1.35, 0.40, -3.08], 10.0),
            (Plant::Nasturtium(5.0), [-0.75, 0.40, -3.08], -15.0),
            (Plant::Nasturtium(6.0), [1.10, 0.40, -3.08], -20.0),
            (Plant::Sunflower(2.1), [-1.85, 0.0, -3.45], -15.0),
            (Plant::Sunflower(1.8), [-2.12, 0.0, -3.1], -40.0),
            (Plant::Tuft(1.3), [2.15, 0.0, -2.2], 60.0),
            (Plant::Tuft(1.2), [-2.2, 0.0, 0.8], 0.0),
            (Plant::Tuft(1.4), [2.2, 0.0, 1.9], 0.0),
            (Plant::Sunflower(1.9), [-1.45, 0.0, 3.42], 180.0),
            (Plant::Sunflower(1.5), [-1.75, 0.0, 3.36], 210.0),
            (Plant::Hollyhock(1.7), [1.42, 0.0, 3.42], 170.0),
            (Plant::Lavender(1.2), [0.98, 0.0, 3.44], 120.0),
            (Plant::Lavender(1.1), [-1.05, 0.0, 3.45], 60.0),
            (Plant::Butterfly(1.1), [0.35, 1.0, -3.35], 60.0),
        ])
        .grown(),
    );
    assemble(parts)
}

/// The door in the back end, its frame and the willow rods beside it, and a
/// fan of glass over it that nobody else had a use for.
fn back_door() -> Vec<Generator> {
    let z = 3.045;
    let bar = |from: [f32; 2], to: [f32; 2], out: f32, thick: f32, coat: Coat| {
        let [a, b] = [from, to].map(|[x, y]| [x, y, z + out]);
        strut(a, b, thick, 6, coat.into())
    };
    let mut door = vec![
        bar([-0.52, 0.12], [-0.52, 2.06], 0.0, 0.045, Coat::Honey),
        bar([0.52, 0.12], [0.52, 2.06], 0.0, 0.045, Coat::Honey),
        bar([-0.62, 2.02], [0.62, 2.02], 0.01, 0.050, Coat::Honey),
        bar([-1.78, 1.12], [-0.52, 1.12], -0.01, 0.024, Coat::Ash),
        bar([0.52, 1.12], [1.78, 1.12], -0.01, 0.024, Coat::Ash),
        bar([-1.16, 0.12], [-1.16, 2.06], -0.02, 0.026, Coat::Ash),
        bar([1.16, 0.12], [1.16, 2.06], -0.02, 0.026, Coat::Ash),
        slab([0.94, 1.76, 0.040], [0.0, 1.11, z - 0.01], Coat::Turquoise),
        slab([0.90, 0.12, 0.030], [0.0, 0.44, z + 0.02], Coat::Ash),
        slab([0.90, 0.12, 0.030], [0.0, 1.22, z + 0.02], Coat::Ash),
        bar([-0.40, 0.50], [0.40, 1.16], 0.02, 0.030, Coat::Ash),
        slab([0.05, 0.16, 0.050], [0.37, 1.02, z + 0.030], Coat::Copper),
    ];
    // Two panes in the door, and the fan.
    let pane = [
        [0.0, 0.0],
        [0.5, 0.32],
        [0.42, 0.72],
        [0.0, 1.0],
        [-0.42, 0.72],
        [-0.5, 0.32],
    ];
    let mut leaf = |at: [f32; 2], lean: f32, [w, h]: [f32; 2], coat: Coat| {
        // They overlap in the fan: each lies a little before the last.
        let out = 0.0025 * door.len() as f32 - 0.012;
        door.push(cutout(
            &pane.map(|[x, y]| [w * x, h * y]),
            [at[0], at[1], z + out],
            quat_z(lean),
            coat,
        ));
    };
    leaf([-0.21, 1.25], 0.0, [0.27, 0.66], Coat::Cells(Glass::Amber));
    leaf([0.21, 1.25], 0.0, [0.27, 0.66], Coat::Cells(Glass::Amber));
    for (lean, coat) in [
        (1.22, Glass::Leaf),
        (-1.22, Glass::Leaf),
        (0.62, Glass::Amber),
        (-0.62, Glass::Amber),
        (0.0, Glass::Rose),
    ] {
        let size = if lean == 0.0 { 0.46 } else { 0.42 };
        leaf([0.0, 2.05], lean, [0.22, size], Coat::Cells(coat));
    }
    door
}
