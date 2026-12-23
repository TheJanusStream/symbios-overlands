//! Green-roof pavilion - a Solarpunk secondary that leads a settlement. Three
//! leaves as long as a house, the middle one of coloured solar glass, the
//! outer two of turf in flower, on four trunks that branch under them like
//! the veins they carry. Below is a round floor for a long summer: benches,
//! a hammock, lemon trees in tubs.

use std::f32::consts::{FRAC_PI_2, PI};

use crate::catalogue::items::fx::light::{Lamp, lit};
use crate::catalogue::items::util::{
    assemble, bind, blade, carried, drum, firm, footing, footing_disc, glow, id_quat, jitter, limb,
    plus, quat_mul, quat_y, quat_z, strut, thrown, turned,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::{Fp3, Fp4, Generator};
use crate::seeded_defaults::ThemeArchetype;

use super::coats::{CORAL, Coat, Glass, LAMPLIGHT, TURQUOISE};
use super::fx;
use super::joinery::{rib, swept, tub};
use super::plants::{Garden, Plant, outward};

pub struct GreenPavilion;

const CLEARANCE: f32 = 7.0;

impl CatalogueEntry for GreenPavilion {
    fn slug(&self) -> &'static str {
        "green_pavilion"
    }
    fn name(&self) -> &'static str {
        "Green-Roof Pavilion"
    }
    fn description(&self) -> &'static str {
        "Three great leaves on branching trunks, two of turf in flower and one of solar glass."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    /// Leads a settlement of its theme as its landmark (#1783).
    fn leads(&self) -> bool {
        true
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Solarpunk]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::SOLAR_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: CLEARANCE,
            min_spawn_dist: 38.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The floor: its depth's half, how much wider it is, its height.
const FLOOR_R: f32 = 3.05;
const LONG: f32 = 1.34;
const FLOOR: f32 = 0.36;

/// One leaf of the roof: a blade that runs from the back to the front, `at`
/// its middle, turned by `turn`. Its run is how far to the front, how high
/// and half how thick.
struct Leaf {
    run: [[f32; 3]; 7],
    wide: f32,
    at: [f32; 3],
    turn: Fp4,
}

impl Leaf {
    fn new(size: f32, wide: f32, at: [f32; 3], turn: Fp4) -> Self {
        let run = [
            [-4.05, 0.10, 0.012],
            [-3.10, 0.42, 0.070],
            [-1.60, 0.74, 0.106],
            [0.10, 0.84, 0.112],
            [1.80, 0.70, 0.096],
            [3.30, 0.42, 0.060],
            [4.55, 0.30, 0.003],
        ];
        Self {
            run: run.map(|[out, up, thick]| [out * size, up * size, thick]),
            wide,
            at,
            turn,
        }
    }

    /// The point `out` to the front and `side` of the way to the edge (its
    /// right is 1), on top of the leaf (`face` 1) or under it (-1).
    fn on(&self, out: f32, side: f32, face: f32) -> [f32; 3] {
        let k = (1..6).find(|&k| out <= self.run[k][0]).unwrap_or(6);
        let ([o0, u0, t0], [o1, u1, t1]) = (self.run[k - 1], self.run[k]);
        let s = ((out - o0) / (o1 - o0)).clamp(0.0, 1.0);
        let (up, thick) = (u0 + (u1 - u0) * s, t0 + (t1 - t0) * s);
        let curve = (1.0 - side * side).max(0.0).sqrt();
        let local = [side * thick * self.wide, up + face * thick * curve, -out];
        plus(self.at, turned(self.turn, local))
    }

    /// The leaf, its midrib with the tip curled up, and its veins below.
    fn build(&self, coat: Coat) -> Vec<Generator> {
        let body = blade(-FRAC_PI_2, &self.run, self.wide, [18, 4], coat.into());
        let mut parts = carried(vec![body], self.at, self.turn, 1.0);
        let end = self.run[6][0];
        let mut spine: Vec<[f32; 4]> = [-1.02, -0.8, -0.55, -0.25, 0.1, 0.45, 0.75, 0.95]
            .into_iter()
            .map(|t| {
                let [x, y, z] = self.on(t * end * if t < 0.0 { 0.9 } else { 1.0 }, 0.0, -1.0);
                [x, y - 0.03, z, 0.085 - 0.03 * f32::abs(t)]
            })
            .collect();
        for (out, up, thick) in [
            (1.08, 0.36, 0.045),
            (1.15, 0.62, 0.036),
            (1.12, 0.86, 0.028),
            (1.06, 0.88, 0.022),
        ] {
            let [x, y, z] = plus(
                self.at,
                turned(self.turn, [0.0, self.run[6][1] + up - 0.25, -out * end]),
            );
            spine.push([x, y, z, thick]);
        }
        parts.push(limb(&spine, [8, 3], Coat::Ash));
        let mut veins = Vec::new();
        for k in 0..7 {
            let from = (-0.78 + 0.235 * k as f32) * end * 0.92;
            for side in [-1.0_f32, 1.0] {
                let at =
                    |t: f32| plus(self.on(from + 1.05 * t, side * t, -1.0), [0.0, -0.025, 0.0]);
                veins.push(strut(at(0.0), at(0.52), 0.036, 6, Coat::Ash.into()));
                veins.push(strut(at(0.50), at(0.97), 0.028, 6, Coat::Ash.into()));
            }
        }
        parts.extend(bind(veins));
        parts
    }
}

fn build_tree() -> Generator {
    // The square footing is the root, for a stretched part would stretch what
    // hangs on it; the oval one round it follows the floor.
    let mut parts = vec![footing(5.4, 4.1, [0.0, 0.0], CLEARANCE)];
    let mut oval = footing_disc(FLOOR_R - 0.10, CLEARANCE);
    oval.transform.scale = Fp3([LONG, 0.99, 1.0]);
    parts.push(oval);
    let r = FLOOR_R;
    parts.push(firm(tub(
        &[
            (0.0, 0.0),
            (r, 0.0),
            (r + 0.03, 0.16),
            (r - 0.02, FLOOR - 0.02),
            (0.0, FLOOR - 0.02),
        ],
        LONG,
        40,
        [0.0; 3],
        Coat::Mosaic(TURQUOISE),
    )));
    parts.push(firm(tub(
        &[(0.0, 0.2), (r - 0.22, 0.2), (r - 0.22, FLOOR), (0.0, FLOOR)],
        LONG,
        40,
        [0.0; 3],
        Coat::Deck,
    )));
    // One long step to the front.
    parts.push(firm(tub(
        &[
            (0.0, 0.0),
            (0.98, 0.0),
            (1.0, 0.10),
            (0.96, 0.18),
            (0.0, 0.18),
        ],
        1.5,
        26,
        [0.0, 0.0, -r + 0.30],
        Coat::Mosaic(CORAL),
    )));

    let leaves = [
        (
            Leaf::new(1.0, 17.0, [0.0, 3.62, 0.15], id_quat()),
            Coat::Cells(Glass::Amber),
        ),
        (
            Leaf::new(
                0.88,
                16.5,
                [-2.55, 3.02, 0.35],
                quat_mul(quat_y(0.16), quat_z(0.24)),
            ),
            Coat::Sod,
        ),
        (
            Leaf::new(
                0.88,
                16.5,
                [2.55, 3.10, 0.10],
                quat_mul(quat_y(-0.16), quat_z(-0.24)),
            ),
            Coat::Sod,
        ),
    ];
    for (leaf, coat) in &leaves {
        parts.extend(leaf.build(*coat));
    }
    trunks(&mut parts, &leaves);
    furniture(&mut parts);

    // The turf in flower, and what hangs from its edges.
    let mut bed = Garden::new(29).sides(4);
    for (i, (leaf, coat)) in leaves.iter().enumerate() {
        if *coat != Coat::Sod {
            continue;
        }
        let end = leaf.run[6][0];
        for k in 0..64 {
            let t = (k as f32 * 0.618 + 0.2 * i as f32).fract();
            let side = 0.90 * jitter(k, 13 + i);
            let at = plus(
                leaf.on((-0.82 + 1.70 * t) * end, side, 1.0),
                [0.0, -0.03, 0.0],
            );
            bed = bed.with(Plant::Tuft(1.3 + 0.45 * jitter(k, 17)), at, 67.0 * k as f32);
        }
        let out: f32 = if i == 1 { -1.0 } else { 1.0 };
        for (k, t) in [-0.62, -0.34, -0.08, 0.20, 0.46, 0.68]
            .into_iter()
            .enumerate()
        {
            let at = leaf.on(t * end, out * 0.93, 1.0);
            let turn = if out > 0.0 { 90.0 } else { -90.0 };
            let plant = if k % 2 == 0 {
                Plant::Ivy(2.0 + (k % 3) as f32)
            } else {
                Plant::Nasturtium(6.0)
            };
            bed = bed.with(plant, at, turn + 20.0 * jitter(k, 23));
        }
    }
    parts.push(floor_plants(bed).grown());
    parts.push(fx::pollen_drift([0.0, 2.0, 0.0], 0x9A71_0001));
    let mut root = assemble(parts);
    root.audio = fx::birdsong();
    root
}

/// Four trunks that open into branches where the leaves need them.
fn trunks(parts: &mut Vec<Generator>, leaves: &[(Leaf, Coat); 3]) {
    let [mid, left, right] = [&leaves[0].0, &leaves[1].0, &leaves[2].0];
    for (sx, sz) in [(-1.0_f32, -1.0_f32), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
        let foot = [sx * 2.25, FLOOR - 0.03, sz * 1.45];
        let fork = [sx * 1.92, 2.05, sz * 1.42];
        parts.push(firm(limb(
            &swept(
                [
                    foot,
                    plus(foot, [sx * 0.18, 0.6, 0.0]),
                    plus(fork, [sx * 0.10, -0.7, 0.0]),
                    fork,
                ],
                [0.19, 0.125],
                6,
            ),
            [9, 3],
            Coat::Honey,
        )));
        let outer = if sx < 0.0 { left } else { right };
        // The leaves run to the front, which is -Z.
        let z = -sz;
        for (to, thick) in [
            (mid.on(z * 0.55, sx * 0.72, -1.0), 0.085),
            (mid.on(z * 2.45, sx * 0.58, -1.0), 0.075),
            (outer.on(z * 0.50, -sx * 0.15, -1.0), 0.085),
            (outer.on(z * 2.15, sx * 0.30, -1.0), 0.075),
        ] {
            let run = [to[0] - fork[0], to[1] - fork[1], to[2] - fork[2]];
            let along = |t: f32, up: f32| plus(fork, [run[0] * t, run[1] * up, run[2] * t]);
            parts.push(rib(
                [
                    plus(fork, [0.0, -0.10, 0.0]),
                    along(0.12, 0.45),
                    along(0.55, 0.80),
                    to,
                ],
                [thick, 0.040],
                Coat::Honey,
            ));
        }
        // A collar of broken tiles where the trunk meets the floor.
        parts.push(thrown(
            &[
                (0.0, 0.0),
                (0.33, 0.0),
                (0.31, 0.10),
                (0.20, 0.17),
                (0.0, 0.17),
            ],
            14,
            [foot[0], FLOOR - 0.01, foot[2]],
            Coat::Mosaic(CORAL),
        ));
    }
}

/// Benches at the back, a table and its stools, a hammock, three lanterns.
fn furniture(parts: &mut Vec<Generator>) {
    // The bench follows the floor's edge.
    let seat: Vec<[f32; 4]> = (0..=8)
        .map(|i| {
            let a = 0.62 + (PI - 1.24) * i as f32 / 8.0;
            [2.42 * LONG * a.cos(), FLOOR + 0.42, 2.42 * a.sin(), 0.07]
        })
        .collect();
    for (dy, out, thick) in [(0.0, 0.93, 0.055), (0.0, 1.0, 0.055), (0.36, 1.10, 0.045)] {
        let slat: Vec<[f32; 4]> = seat
            .iter()
            .map(|&[x, y, z, _]| [x * out, y + dy, z * out, thick])
            .collect();
        parts.push(limb(&slat, [6, 3], Coat::Honey));
    }
    let legs = [0, 2, 4, 6, 8].map(|i: usize| {
        let [x, y, z, _] = seat[i];
        [
            strut(
                [x * 0.97, FLOOR - 0.01, z * 0.97],
                [x * 0.965, y, z * 0.965],
                0.045,
                6,
                Coat::Bog.into(),
            ),
            strut(
                [x * 1.0, y - 0.02, z * 1.0],
                [x * 1.10, y + 0.36, z * 1.10],
                0.028,
                6,
                Coat::Bog.into(),
            ),
        ]
    });
    parts.extend(bind(legs.into_iter().flatten().collect()));
    // The table: a slice of a trunk.
    parts.push(firm(thrown(
        &[
            (0.0, 0.0),
            (0.30, 0.0),
            (0.10, 0.22),
            (0.12, 0.55),
            (0.62, 0.66),
            (0.64, 0.72),
            (0.0, 0.72),
        ],
        20,
        [0.25, FLOOR - 0.01, 0.55],
        Coat::Honey,
    )));
    for (x, z) in [(-0.72, 0.42), (1.12, 0.95), (0.42, -0.42_f32)] {
        parts.push(firm(drum(
            0.20,
            0.42,
            12,
            [x, FLOOR + 0.20, z],
            Coat::Coral,
        )));
    }
    parts.push(thrown(
        &[
            (0.0, 0.0),
            (0.09, 0.0),
            (0.12, 0.09),
            (0.06, 0.20),
            (0.05, 0.27),
            (0.075, 0.30),
            (0.0, 0.29),
        ],
        12,
        [0.12, FLOOR + 0.71, 0.60],
        Coat::Turquoise,
    ));
    parts.push(crate::catalogue::items::util::boss(
        [0.16, 0.06, 0.10],
        [6, 12],
        [0.48, FLOOR + 0.755, 0.46],
        Coat::Saffron,
    ));
    // The tubs of the lemon trees.
    for (x, z) in [(-3.05, -0.95), (3.15, 0.75_f32)] {
        parts.push(firm(thrown(
            &[
                (0.0, 0.0),
                (0.27, 0.0),
                (0.36, 0.40),
                (0.40, 0.46),
                (0.33, 0.47),
                (0.31, 0.40),
                (0.0, 0.42),
            ],
            16,
            [x, FLOOR - 0.02, z],
            Coat::Mosaic(TURQUOISE),
        )));
        parts.push(drum(0.315, 0.03, 14, [x, FLOOR + 0.40, z], Coat::Soil));
    }
    // The hammock between the right-hand trunks.
    let hang: Vec<([f32; 3], f32)> = (0..=6)
        .map(|i| {
            let t = i as f32 / 6.0;
            let sag = 4.0 * t * (1.0 - t);
            (
                [2.12, 1.72 - 0.86 * sag, -1.30 + 2.60 * t],
                0.012 + 0.03 * sag,
            )
        })
        .collect();
    let mut cloth = limb(
        &hang
            .iter()
            .map(|&([x, y, z], t)| [x / 9.0, y, z, t])
            .collect::<Vec<_>>(),
        [10, 3],
        Coat::Coral,
    );
    cloth.transform.scale = Fp3([9.0, 1.0, 1.0]);
    parts.push(cloth);
    // Lanterns under the glass.
    for (i, (x, y, z)) in [
        (-0.55, 2.95, -1.30),
        (0.62, 2.70, -0.25),
        (-0.30, 2.80, 1.25_f32),
    ]
    .into_iter()
    .enumerate()
    {
        parts.push(strut(
            [x, y + 0.20, z],
            [x, 4.42, z],
            0.010,
            4,
            Coat::Bog.into(),
        ));
        let bell = thrown(
            &[
                (0.0, 0.24),
                (0.05, 0.23),
                (0.17, 0.10),
                (0.15, -0.05),
                (0.20, -0.12),
                (0.0, -0.06),
            ],
            14,
            [x, y, z],
            glow(LAMPLIGHT, 1.6),
        );
        parts.push(if i == 1 {
            lit(bell, Lamp::Bulb { over: 2.7 })
        } else {
            bell
        });
    }
}

/// Lemon trees in their tubs, ferns at the edge, lavender by the step.
fn floor_plants(mut bed: Garden) -> Garden {
    let y = FLOOR - 0.02;
    for (x, z) in [(-3.05, -0.95), (3.15, 0.75_f32)] {
        bed = bed.with(Plant::Lemon(2.0), [x, y + 0.42, z], 40.0 * x);
    }
    for (i, a) in [-2.72_f32, -2.35, -0.80, -0.42, 0.28, 2.86]
        .into_iter()
        .enumerate()
    {
        let at = [2.98 * LONG * a.cos(), 0.0, 2.98 * a.sin()];
        let at = [at[0] * 1.06, 0.0, at[2] * 1.06];
        let plant = if i % 2 == 0 {
            Plant::Fern(1.0)
        } else {
            Plant::Lavender(1.4)
        };
        bed = bed.with(plant, at, outward(a));
    }
    bed.with(Plant::Lavender(1.3), [-1.75, 0.0, -3.25], 0.0)
        .with(Plant::Lavender(1.4), [1.80, 0.0, -3.22], 0.0)
        .with(Plant::Butterfly(1.2), [1.4, 1.15, -2.9], 30.0)
}
