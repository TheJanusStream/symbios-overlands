//! Tidal station - a Solarpunk secondary that leads a settlement on its
//! shore (#1796). Three waves about to break over a quay: shells of
//! turquoise scales, lined with larch, each smaller than the one before it,
//! their mouths to the water (-Z). In each mouth stands a fan of coloured
//! panes and behind it a copper wheel. Along the quay's edge four water
//! lilies ride the swell on necks of ash and pump it to the wheels, and a
//! flower on a stalk of three twisted ribs turns 22 m up in the wind. One
//! comes in from the land side (+Z), over a step and through a leaf of a
//! door.

use std::f32::consts::{FRAC_PI_2, PI};

use crate::catalogue::items::fx::light::{Lamp, lit};
use crate::catalogue::items::util::{
    assemble, bind, boss, carried, cut_round, drum, firm, footing, glow, hoop, id_quat, lathe,
    limb, plus, prim_scaled, quat_mul, quat_x, quat_y, quat_z, round, slab, steady, strut, thrown,
    tipped, turning, turns, upright, with_cut, with_face, wobbling, worn,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::pds::generator::FaceKey;
use crate::seeded_defaults::ThemeArchetype;

use super::coats::{CORAL, CREAM, Coat, Glass, LAMPLIGHT, TURQUOISE};
use super::fx;
use super::joinery::{cutout, petals, swept};
use super::plants::{Garden, Plant, outward};

/// The spacing circle the settlement keeps round the station: the deck's
/// half diagonal.
const CLEARANCE: f32 = 13.5;
/// The quay: its width along the shore, its depth inland, the height of its
/// top. Its edge to the water is at -Z.
const DECK_W: f32 = 23.0;
const DECK_D: f32 = 15.0;
const DECK: f32 = 0.5;
/// How high the shells' kerbs stand on it.
const KERB: f32 = 0.9;
/// Where the lilies ride along the quay's edge.
const LILIES: [f32; 4] = [-9.3, -4.3, 0.7, 5.7];
/// Where the stalk stands.
const STALK: [f32; 2] = [8.75, 2.6];

pub struct TidalStation;

impl CatalogueEntry for TidalStation {
    fn slug(&self) -> &'static str {
        "tidal_station"
    }
    fn name(&self) -> &'static str {
        "Tidal Station"
    }
    fn description(&self) -> &'static str {
        "Three waves of turquoise scales over copper wheels, with lilies that ride the swell."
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
    /// It works the tide, so it stands where the land meets the water.
    fn site(&self) -> crate::catalogue::SitePreference {
        crate::catalogue::SitePreference::Shore
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: CLEARANCE,
            min_spawn_dist: 40.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

fn build_tree() -> Generator {
    let mut parts = vec![footing(DECK_W, DECK_D, [0.0, 0.0], CLEARANCE)];
    parts.push(firm(slab(
        [DECK_W + 0.1, 0.44, DECK_D + 0.1],
        [0.0, 0.21, 0.0],
        Coat::Mosaic(TURQUOISE),
    )));
    parts.push(firm(slab(
        [DECK_W - 0.5, 0.2, DECK_D - 0.5],
        [0.0, DECK - 0.1, 0.0],
        Coat::Deck,
    )));
    // The step on the land side, before the largest wave's door.
    let step = DECK_D / 2.0 + 0.35;
    parts.push(footing(3.0, 0.7, [WAVES[0].x, step], CLEARANCE));
    parts.push(firm(worn(
        [3.3, 0.27, 0.95],
        0.05,
        [WAVES[0].x, 0.125, step],
        Coat::Mosaic(CORAL),
    )));

    for (i, wave) in WAVES.iter().enumerate() {
        wave.build(i, &mut parts);
    }
    for (i, x) in LILIES.into_iter().enumerate() {
        parts.push(lily(i, x));
    }
    stalk(&mut parts);
    quay(&mut parts);
    parts.push(planting());
    let mut root = assemble(parts);
    root.audio = crate::catalogue::items::fx::water_trickle();
    root
}

/// One shell: where its middle stands, half its width at the mouth, how much
/// higher than wide it is, its mouth and its back end along Z.
struct Wave {
    x: f32,
    half: f32,
    tall: f32,
    mouth: f32,
    back: f32,
}

const WAVES: [Wave; 3] = [
    Wave {
        x: -6.3,
        half: 3.55,
        tall: 1.82,
        mouth: -3.3,
        back: 4.9,
    },
    Wave {
        x: 0.15,
        half: 2.65,
        tall: 1.72,
        mouth: -2.8,
        back: 3.9,
    },
    Wave {
        x: 4.85,
        half: 1.85,
        tall: 1.66,
        mouth: -2.3,
        back: 2.9,
    },
];

/// How far in a shell's lining lies, as a share of its skin's radius.
const THIN: f32 = 0.95;

/// A pane of the fan in a shell's mouth, from its foot up, as shares of its
/// breadth and its length.
const PANE: [[f32; 2]; 8] = [
    [0.0, 0.0],
    [0.38, 0.22],
    [0.50, 0.53],
    [0.36, 0.78],
    [0.0, 1.0],
    [-0.36, 0.78],
    [-0.50, 0.53],
    [-0.38, 0.22],
];

/// How wide a shell is on the way from its back to its mouth.
const FLARE: [[f32; 2]; 7] = [
    [0.0, 0.46],
    [0.16, 0.60],
    [0.36, 0.73],
    [0.58, 0.84],
    [0.78, 0.92],
    [0.92, 1.00],
    [1.0, 1.10],
];

impl Wave {
    fn long(&self) -> f32 {
        self.back - self.mouth
    }

    /// The shell's radius at the share `t` of the way to its mouth.
    fn wide(&self, t: f32) -> f32 {
        let k = (1..6).find(|&k| t <= FLARE[k][0]).unwrap_or(6);
        let ([t0, r0], [t1, r1]) = (FLARE[k - 1], FLARE[k]);
        self.half * (r0 + (r1 - r0) * (t - t0) / (t1 - t0))
    }

    /// The point at the angle `a` round the shell (0 its right foot, a
    /// quarter turn its top), `out` metres off its skin.
    fn on(&self, t: f32, a: f32, out: f32) -> [f32; 3] {
        let r = self.wide(t) + out;
        [
            self.x + r * a.cos(),
            DECK + KERB + self.tall * r * a.sin(),
            self.back - t * self.long(),
        ]
    }

    /// The shell: half a turned bell laid on its side, higher than it is
    /// wide, scales without and larch within.
    fn shell(&self) -> Generator {
        let outline = FLARE.map(|[t, r]| (self.half * r + 0.05, t * self.long()));
        let bell = with_cut(
            lathe(&outline, 28, true, Coat::Scales(TURQUOISE).into()),
            [0.0, 0.5],
            [0.0, 1.0],
            THIN,
        );
        prim_scaled(
            with_face(bell, FaceKey::Bore, Coat::Boards.into()),
            [self.x, DECK + KERB - 0.02, self.back],
            quat_x(-FRAC_PI_2),
            [1.0, 1.0, self.tall],
        )
    }

    fn build(&self, i: usize, parts: &mut Vec<Generator>) {
        parts.push(self.shell());

        // The kerbs it stands on, a stone to a side: nearly as straight as
        // the shell's foot, and broad enough for the difference.
        for side in [-1.0_f32, 1.0] {
            let foot = |t: f32| {
                let [x, _, z] = self.on(t, 0.0, -0.04);
                [self.x + side * (x - self.x), z]
            };
            let ([x0, z0], [x1, z1]) = (foot(0.0), foot(0.985));
            let (dx, dz) = (x1 - x0, z1 - z0);
            let stone = worn(
                [0.56, KERB + 0.12, dx.hypot(dz) + 0.16],
                0.06,
                [
                    (x0 + x1) / 2.0,
                    // Neighbours' kerbs meet: no two are of one height.
                    DECK + KERB / 2.0 - 0.02 - 0.004 * i as f32,
                    (z0 + z1) / 2.0,
                ],
                Coat::Mosaic(if i == 1 { CORAL } else { TURQUOISE }),
            );
            parts.push(firm(tipped(stone, quat_y(dx.atan2(dz)))));
        }

        // The ribs over it: the mouth's, and one behind it.
        let arch = |t: f32, out: f32, thick: f32| -> Vec<[f32; 4]> {
            (0..=8)
                .map(|k| {
                    let [x, y, z] = self.on(t, PI * k as f32 / 8.0, out);
                    [x, y, z, thick]
                })
                .collect()
        };
        parts.push(limb(&arch(1.0, 0.0, 0.15), [8, 5], Coat::Ash));
        if i < 2 {
            parts.push(limb(&arch(0.55, 0.05, 0.075), [6, 4], Coat::Ash));
        }
        // The crest runs up its back, and curls over the mouth.
        let mut crest: Vec<[f32; 4]> = [0.0, 0.16, 0.36, 0.67, 0.92, 1.0]
            .into_iter()
            .map(|t| {
                let [x, y, z] = self.on(t, FRAC_PI_2, 0.05);
                [x, y, z, 0.10 + 0.05 * t]
            })
            .collect();
        let tip = self.on(1.0, FRAC_PI_2, 0.0);
        for (dy, dz, thick) in [
            (0.42, -0.42, 0.135),
            (0.62, -0.95, 0.115),
            (0.50, -1.45, 0.090),
            (0.18, -1.70, 0.065),
            (-0.10, -1.55, 0.050),
            (-0.12, -1.28, 0.060),
        ] {
            let by = 0.32 + 0.19 * self.half;
            let [x, y, z] = plus(tip, [0.0, dy * by, dz * by]);
            crest.push([x, y, z, thick]);
        }
        parts.push(limb(&crest, [8, 3], Coat::Ash));
        // Foam: petals that lean out over the mouth on both sides of it.
        let size = 0.36 + 0.20 * self.half;
        let outline = [
            [-0.20, -0.35],
            [0.20, -0.35],
            [0.40, 0.30],
            [0.36, 0.86],
            [0.0, 1.45],
            [-0.36, 0.86],
            [-0.40, 0.30],
        ]
        .map(|[x, y]| [size * x, size * y]);
        let mut foam = Vec::new();
        for (k, a) in [0.42_f32, 0.72, 1.02, 1.32, 1.82, 2.12, 2.42, 2.72]
            .into_iter()
            .enumerate()
        {
            let lean = (self.tall * a.cos()).atan2(a.sin());
            let rise = [1.40, 1.22][k % 2];
            foam.push(cutout(
                &outline,
                self.on(0.985, a, 0.03 + 0.05 * (k % 2) as f32),
                quat_mul(quat_z(-lean), quat_x(-rise)),
                [
                    Coat::Lime,
                    Coat::Cells(Glass::Sky),
                    Coat::Turquoise,
                    Coat::Cells(Glass::Sky),
                ][k % 4],
            ));
        }
        parts.extend(bind(foam));
        self.fan(i, parts);
        self.end(i, parts);
        self.wheel(parts);
    }

    /// The fan in the mouth: an inner arch, rays from it to the outer one,
    /// and a pointed pane in every bay. One walks in under it.
    fn fan(&self, i: usize, parts: &mut Vec<Generator>) {
        let at = 0.94;
        let ring = |share: f32, a: f32| {
            let [x, y, z] = self.on(at, a, 0.0);
            let base = DECK + KERB;
            [self.x + share * (x - self.x), base + share * (y - base), z]
        };
        let inner = 0.60;
        let mut arch: Vec<[f32; 4]> = vec![{
            let [x, _, z] = ring(inner, 0.0);
            [x, DECK - 0.05, z, 0.085]
        }];
        arch.extend((0..=6).map(|k| {
            let [x, y, z] = ring(inner, PI * k as f32 / 6.0);
            [x, y, z, 0.075]
        }));
        arch.push({
            let [x, _, z] = ring(inner, PI);
            [x, DECK - 0.05, z, 0.085]
        });
        parts.push(limb(&arch, [7, 4], Coat::Honey));

        let bays = [9, 7, 5_i32][i];
        let glass = [Glass::Sky, Glass::Leaf, Glass::Amber, Glass::Rose];
        let mut small = Vec::new();
        for k in 0..=bays {
            let a = PI * (0.02 + 0.96 * k as f32 / bays as f32);
            small.push(strut(
                ring(inner, a),
                ring(0.98, a),
                0.035,
                5,
                Coat::Ash.into(),
            ));
            if k == bays {
                continue;
            }
            // From the middle of the fan outward the panes get warmer.
            let mid = PI * (0.02 + 0.96 * (k as f32 + 0.5) / bays as f32);
            let from_top = (k - bays / 2).unsigned_abs() as usize;
            let half = 0.44 * PI * 0.96 / bays as f32;
            // One outline for all, as long and as broad as its bay allows.
            let ([x0, y0, z], [x1, y1, _]) = (ring(0.612, mid), ring(0.960, mid));
            let ([ax, ay, _], [bx, by, _]) = (ring(0.80, mid - half), ring(0.80, mid + half));
            let (long, broad) = ((x1 - x0).hypot(y1 - y0), 0.92 * (bx - ax).hypot(by - ay));
            let pane = PANE.map(|[x, y]| [broad * x, long * y]);
            small.push(cutout(
                &pane,
                [x0, y0, z],
                quat_z(-(x1 - x0).atan2(y1 - y0)),
                Coat::Pane(glass[(from_top + i) % 4]),
            ));
        }
        parts.extend(bind(small));
    }

    /// The land side: a wall of cream plaster with a door like a leaf, or a
    /// round window.
    fn end(&self, i: usize, parts: &mut Vec<Generator>) {
        let half = 0.46 * self.half;
        let face = |off: f32| -> Vec<[f32; 2]> {
            let mut outline: Vec<[f32; 2]> = (0..=12)
                .map(|k| {
                    let a = PI * k as f32 / 12.0;
                    let r = half + off;
                    [self.x + r * a.cos(), DECK + KERB + self.tall * r * a.sin()]
                })
                .collect();
            outline.push([self.x - half - off, DECK - 0.05]);
            outline.push([self.x + half + off, DECK - 0.05]);
            outline
        };
        let out = self.back - 0.10;
        let sheet =
            |z: f32, off: f32, coat: Coat| cutout(&face(off), [0.0, 0.0, z], id_quat(), coat);
        parts.push(sheet(out - 0.30, 0.10, Coat::Room));
        parts.push(sheet(out, -0.01, Coat::Plaster(CREAM)));
        parts.push(firm(slab(
            [2.0 * half - 0.1, 2.3, 0.2],
            [self.x, DECK + 1.1, out - 0.16],
            Coat::Clay,
        )));
        parts.push(limb(
            &(0..=10)
                .map(|k| {
                    let [x, y, _] = self.on(0.0, PI * k as f32 / 10.0, 0.0);
                    [x, y, self.back, 0.085]
                })
                .collect::<Vec<_>>(),
            [7, 3],
            Coat::Ash,
        ));
        let mut small = Vec::new();
        if i == 0 {
            // The door and its frame.
            let leaf = [
                [0.55, 0.0],
                [0.68, 1.0],
                [0.56, 1.75],
                [0.0, 2.65],
                [-0.56, 1.75],
                [-0.68, 1.0],
                [-0.55, 0.0],
            ];
            let at = [self.x, DECK + 0.02, out + 0.05];
            parts.push(cutout(&leaf, at, id_quat(), Coat::Boards));
            let frame: Vec<[f32; 4]> = leaf
                .iter()
                .map(|&[x, y]| [at[0] + 1.10 * x, at[1] + 1.03 * y, at[2] + 0.02, 0.075])
                .collect();
            parts.push(limb(&frame, [7, 4], Coat::Turquoise));
            for (k, s) in [-1.0_f32, 1.0].into_iter().enumerate() {
                let pane = [[0.06, 1.05], [0.42, 1.25], [0.38, 1.70], [0.06, 2.20]];
                small.push(cutout(
                    &pane.map(|[x, y]| [s * x, y]),
                    plus(at, [0.0, 0.0, 0.04]),
                    id_quat(),
                    Coat::Pane([Glass::Amber, Glass::Leaf][k]),
                ));
            }
            small.push(strut(
                plus(at, [0.0, 0.0, 0.03]),
                plus(at, [0.0, 2.55, 0.03]),
                0.035,
                6,
                Coat::Turquoise.into(),
            ));
            parts.push(boss(
                [0.05; 3],
                [6, 8],
                plus(at, [0.16, 1.0, 0.08]),
                Coat::Copper,
            ));
        } else {
            // A round window with the panes of a daisy.
            let r = 0.46 * half;
            let at = [self.x, DECK + KERB + 0.95 * half, out + 0.045];
            parts.push(tipped(
                hoop(
                    [r, 0.055],
                    [6, 22],
                    plus(at, [0.0, 0.0, 0.01]),
                    Coat::Turquoise,
                ),
                upright(),
            ));
            for (_, a) in turns(7) {
                let on = |out: f32, turn: f32| [out * r * turn.cos(), out * r * turn.sin()];
                small.push(cutout(
                    &[on(0.2, a), on(0.95, a - 0.36), on(0.95, a + 0.36)],
                    at,
                    id_quat(),
                    Coat::Pane(if i == 1 { Glass::Amber } else { Glass::Rose }),
                ));
            }
            small.push(cutout(
                &(0..10)
                    .map(|k| {
                        let a = PI * k as f32 / 5.0;
                        [r * a.cos(), r * a.sin()]
                    })
                    .collect::<Vec<_>>(),
                plus(at, [0.0, 0.0, -0.02]),
                id_quat(),
                Coat::Shade,
            ));
        }
        parts.extend(bind(small));
    }

    /// The copper wheel in its casing, and the lamp over it.
    fn wheel(&self, parts: &mut Vec<Generator>) {
        let r = 0.40 * self.half;
        // Its casing stands in the deck.
        let y = DECK + 1.10 * r;
        let z = self.mouth + 0.52 * self.long();
        parts.push(firm(tipped(
            cut_round(
                &[
                    (0.0, -1.10 * r),
                    (0.30 * r, -1.04 * r),
                    (0.62 * r, -0.62 * r),
                    (1.02 * r, -0.10 * r),
                    (1.14 * r, 0.20 * r),
                    (1.12 * r, 0.30 * r),
                    (0.96 * r, 0.24 * r),
                    (0.86 * r, 0.0),
                    (0.0, -0.18 * r),
                ],
                20,
                [self.x, y, z],
                Coat::Turquoise,
            ),
            quat_x(-FRAC_PI_2),
        )));
        let face = z - 0.16 * r;
        let mut blades = Vec::new();
        for (k, a) in turns(9) {
            let turn = quat_mul(quat_z(a), quat_y(0.55));
            blades.push(cutout(
                &[
                    [0.0, 0.10 * r],
                    [0.23 * r, 0.52 * r],
                    [0.17 * r, 0.90 * r],
                    [-0.06 * r, 0.92 * r],
                    [-0.17 * r, 0.50 * r],
                ],
                [self.x, y, face - 0.002 * k as f32],
                turn,
                Coat::Copper,
            ));
        }
        blades = bind(blades);
        blades.push(boss(
            [0.20 * r, 0.20 * r, 0.26 * r],
            [8, 14],
            [self.x, y, face - 0.05],
            Coat::Saffron,
        ));
        let axle = boss(
            [0.14 * r, 0.14 * r, 0.20 * r],
            [6, 10],
            [self.x, y, face],
            Coat::Copper,
        );
        parts.push(turning(axle, [0.0, 0.0, 1.0], steady(28.0), blades));

        // A bell of a lamp on a cord, before the wheel.
        let hang = self.on(0.74, FRAC_PI_2, 0.0);
        let lamp = [hang[0], y + 1.55 * r + 0.35, hang[2]];
        parts.push(strut(lamp, hang, 0.016, 4, Coat::Bog.into()));
        let bell = cut_round(
            &[
                (0.0, 0.34),
                (0.07, 0.32),
                (0.27, 0.12),
                (0.24, -0.10),
                (0.31, -0.22),
                (0.0, -0.12),
            ],
            14,
            lamp,
            glow(LAMPLIGHT, 1.7),
        );
        let over = lamp[1] - DECK;
        parts.push(if self.half > 2.0 {
            lit(bell, Lamp::Bulb { over })
        } else {
            bell
        });
    }
}

/// A water lily on a neck of ash, at `x` along the quay's edge. It rides
/// just before the edge and nods with the swell; a copper ram under its neck
/// takes the stroke.
fn lily(i: usize, x: f32) -> Generator {
    let pivot = [x, DECK + 0.95, -5.75];
    let on = [x, 0.42, -8.22];
    let mut parts = vec![limb(
        &swept(
            [
                pivot,
                plus(pivot, [0.0, 1.5, -0.5]),
                plus(on, [0.0, 2.4, 0.25]),
                plus(on, [0.0, 0.1, 0.0]),
            ],
            [0.13, 0.075],
            7,
        ),
        [8, 4],
        Coat::Ash,
    )];
    parts.push(cut_round(
        &[
            (0.0, -0.42),
            (0.34, -0.36),
            (0.62, -0.10),
            (0.68, 0.06),
            (0.52, 0.14),
            (0.0, 0.14),
        ],
        16,
        on,
        Coat::Turquoise,
    ));
    let (petal, heart) = [
        (Coat::Coral, Glass::Amber),
        (Coat::Turquoise, Glass::Rose),
        (Coat::Saffron, Glass::Leaf),
    ][i % 3];
    let mut sheets = petals(
        6,
        0.4 * i as f32,
        [0.24, 0.98],
        &[
            [0.0, 0.0],
            [0.14, 0.02],
            [0.29, 0.38],
            [0.24, 0.72],
            [0.0, 1.06],
        ],
        &[petal],
    );
    sheets.extend(petals(
        4,
        0.7 + 0.4 * i as f32,
        [0.16, 0.42],
        &[
            [0.0, 0.0],
            [0.12, 0.02],
            [0.23, 0.32],
            [0.18, 0.56],
            [0.0, 0.80],
        ],
        &[Coat::Lime],
    ));
    let mut small = carried(sheets, plus(on, [0.0, 0.08, 0.0]), id_quat(), 1.0);
    parts.push(boss(
        [0.23, 0.20, 0.23],
        [7, 12],
        plus(on, [0.0, 0.24, 0.0]),
        Coat::Pane(heart),
    ));
    small.extend([
        strut(
            [x, DECK + 0.45, -6.35],
            [x, DECK + 1.72, -6.62],
            0.075,
            8,
            Coat::Copper.into(),
        ),
        strut(
            plus(pivot, [-0.42, 0.0, 0.0]),
            plus(pivot, [0.42, 0.0, 0.0]),
            0.11,
            10,
            Coat::Copper.into(),
        ),
    ]);
    parts.extend(bind(small));
    let axle = drum(0.10, 0.10, 8, pivot, Coat::Copper);
    turning(
        axle,
        [1.0, 0.0, 0.0],
        wobbling(3.5, 5.0 + 0.7 * i as f32),
        parts,
    )
}

/// The stalk: three ribs twisted into one, leaves of glass on it, and the
/// flower that turns at its head, 22 m up.
fn stalk(parts: &mut Vec<Generator>) {
    let [x, z] = STALK;
    let foot = [x, DECK, z];
    let head = 21.0_f32;
    // The ribs end inside the head.
    let (low, high) = (DECK + 0.2, head + 0.45);
    parts.push(firm(cut_round(
        &[
            (0.0, -0.05),
            (1.55, -0.05),
            (1.60, 0.20),
            (1.46, 0.50),
            (1.28, 0.50),
            (1.22, 0.36),
            (0.0, 0.36),
        ],
        26,
        foot,
        Coat::Mosaic(CORAL),
    )));
    parts.push(drum(
        1.25,
        0.08,
        22,
        plus(foot, [0.0, 0.36, 0.0]),
        Coat::Soil,
    ));
    let out = |t: f32| 0.72 * (1.0 - t).powi(2) + 0.13;
    for (k, a) in turns(3) {
        let run: Vec<[f32; 4]> = (0..=10)
            .map(|i| {
                let t = i as f32 / 10.0;
                let [dx, y, dz] = round(a + 4.6 * t, out(t), low + (high - low) * t);
                [x + dx, y, z + dz, 0.150 - 0.055 * t]
            })
            .collect();
        parts.push(limb(&run, [7, 4], [Coat::Ash, Coat::Honey, Coat::Ash][k]));
    }
    // Something for a visitor to run into.
    parts.push(firm(drum(0.34, 2.6, 8, [x, DECK + 1.3, z], Coat::Bog)));
    // The middle ring holds the lower leaves.
    for (t, r, coat) in [
        (0.17_f32, 0.62, Coat::Turquoise),
        (0.34, 0.445, Coat::Coral),
        (0.72, 0.25, Coat::Turquoise),
    ] {
        let y = low + (high - low) * t;
        parts.push(hoop([r, 0.055], [6, 18], [x, y, z], coat));
    }
    // Two whorls of leaves.
    let mut leaves = Vec::new();
    for (y, size, turn, glass) in [
        (7.6, 1.25_f32, 0.5, Glass::Leaf),
        (13.4, 0.95, 1.4, Glass::Amber),
    ] {
        let half = [
            [0.0, 0.0],
            [0.10, 0.02],
            [0.44, 0.72],
            [0.40, 1.30],
            [0.0, 2.05],
        ]
        .map(|[x, y]| [size * x, size * y]);
        let whorl = petals(3, turn, [0.10, 1.12], &half, &[Coat::Cells(glass)]);
        leaves.extend(carried(whorl, [x, y, z], id_quat(), 1.0));
    }
    parts.extend(bind(leaves));

    // The head: a bud of copper, and the flower on its nose.
    let hub = [x, head + 0.72, z - 1.55];
    parts.push(firm(tipped(
        thrown(
            &[
                (0.0, -0.95),
                (0.16, -0.80),
                (0.42, -0.25),
                (0.50, 0.25),
                (0.42, 0.95),
                (0.27, 1.40),
                (0.0, 1.42),
            ],
            18,
            [x, head + 0.72, z],
            Coat::Turquoise,
        ),
        quat_x(-FRAC_PI_2),
    )));
    parts.push(firm(thrown(
        &[
            (0.0, 0.0),
            (0.26, 0.0),
            (0.30, 0.16),
            (0.16, 0.42),
            (0.06, 0.80),
            (0.0, 0.86),
        ],
        12,
        [x, head + 1.05, z + 0.25],
        Coat::Pane(Glass::Rose),
    )));
    let blades = bind(petals(
        5,
        0.0,
        [0.20, 1.42],
        &[
            [0.0, 0.0],
            [0.17, 0.02],
            [0.56, 1.25],
            [0.54, 2.45],
            [0.28, 3.45],
            [0.0, 4.00],
        ],
        &[Coat::Cells(Glass::Amber), Coat::Cells(Glass::Sky)],
    ));
    let mut flower = carried(blades, hub, quat_x(-FRAC_PI_2), 1.0);
    flower.push(tipped(
        thrown(
            &[
                (0.0, -0.15),
                (0.44, -0.10),
                (0.46, 0.12),
                (0.24, 0.42),
                (0.0, 0.62),
            ],
            16,
            hub,
            Coat::Coral,
        ),
        quat_x(-FRAC_PI_2),
    ));
    let mut axle = boss([0.20, 0.20, 0.34], [6, 10], hub, Coat::Copper);
    axle.audio = fx::rotor_whoosh();
    parts.push(turning(axle, [0.0, 0.0, 1.0], steady(-26.0), flower));
}

/// What stands about on the quay: the arms' stools, a bench, a basket.
fn quay(parts: &mut Vec<Generator>) {
    for x in LILIES {
        for s in [-1.0_f32, 1.0] {
            let post = slab(
                [0.20, 1.24, 0.52],
                [x + s * 0.30, DECK + 0.58, -5.75],
                Coat::Honey,
            );
            parts.push(firm(post));
        }
    }
    let bench: Vec<[f32; 4]> = (0..=6)
        .map(|i| {
            let a = -0.35 - 1.1 * i as f32 / 6.0;
            let [x, _, z] = round(a, 2.2, 0.0);
            [8.0 + x, DECK + 0.44, -1.3 + z, 0.19]
        })
        .collect();
    parts.push(firm(limb(&bench, [8, 3], Coat::Honey)));
    for i in [1, 5] {
        let [x, _, z, _] = bench[i];
        parts.push(drum(0.17, 0.42, 10, [x, DECK + 0.18, z], Coat::Turquoise));
    }
    parts.push(thrown(
        &[
            (0.0, 0.0),
            (0.28, 0.0),
            (0.38, 0.30),
            (0.33, 0.52),
            (0.29, 0.50),
            (0.31, 0.30),
            (0.0, 0.26),
        ],
        14,
        [10.4, DECK - 0.01, -5.2],
        Coat::Straw,
    ));
    // Beds: before and behind the shells, where two of them meet.
    for (x, z, half) in BEDS {
        let bed = crate::catalogue::items::util::cushion(
            [half[0], 0.30, half[1]],
            [0.3, 0.9],
            [6, 22],
            [x, DECK + 0.20, z],
            Coat::Mosaic(CORAL),
        );
        parts.push(firm(bed));
        let earth = crate::catalogue::items::util::cushion(
            [half[0] - 0.12, 0.10, half[1] - 0.12],
            [0.3, 0.9],
            [4, 18],
            [x, DECK + 0.45, z],
            Coat::Soil,
        );
        parts.push(earth);
    }
}

/// The beds on the quay: their middle, and half their size.
const BEDS: [(f32, f32, [f32; 2]); 3] = [
    (-2.75, 3.3, [1.05, 1.25]),
    (2.95, 2.6, [0.80, 1.15]),
    (6.95, -1.55, [0.55, 0.9]),
];

fn planting() -> Generator {
    let mut bed = Garden::new(83).sides(4);
    for (i, (x, z, [hx, hz])) in BEDS.into_iter().enumerate() {
        let y = DECK + 0.50;
        let tall = match i {
            0 => Plant::Lemon(2.7),
            1 => Plant::Lemon(2.2),
            _ => Plant::Sunflower(1.9),
        };
        bed = bed.with(tall, [x, y, z], 180.0 * i as f32);
        for (k, a) in turns(6) {
            let at = [x + 0.74 * hx * a.cos(), y - 0.02, z + 0.74 * hz * a.sin()];
            let turn = outward(a);
            bed = match (k + i) % 4 {
                0 => bed.with(Plant::Fern(0.85), at, turn),
                1 => bed.with(Plant::Nasturtium(6.0), at, turn),
                2 => bed.with(Plant::Lavender(1.2), at, turn),
                _ => bed.with(Plant::Tuft(1.4), at, turn),
            };
        }
    }
    // Round the stalk.
    let [x, z] = STALK;
    for (k, a) in turns(10) {
        let at = plus([x, DECK + 0.40, z], round(a, 0.98, 0.0));
        let turn = outward(a);
        bed = match k % 4 {
            0 => bed.with(Plant::Sunflower(2.2), at, turn),
            1 => bed.with(Plant::Nasturtium(6.0), plus(at, round(a, 0.25, 0.04)), turn),
            2 => bed.with(Plant::Fern(0.9), at, turn),
            _ => bed.with(Plant::Lavender(1.3), at, turn),
        };
    }
    // Reeds stand in the water before the quay's edge.
    for (k, x) in [-10.9_f32, -7.1, -6.7, -2.0, 3.0, 3.3, 7.9, 8.2]
        .into_iter()
        .enumerate()
    {
        let deep = -7.72 - 0.12 * (k % 3) as f32;
        bed = bed.with(
            Plant::Reed(1.5 + 0.2 * (k % 4) as f32),
            [x, -0.1, deep],
            40.0 * k as f32,
        );
    }
    bed.with(Plant::Butterfly(1.3), [-3.0, 2.6, -3.9], 40.0)
        .with(Plant::Butterfly(1.2), [7.4, 2.4, -2.9], -30.0)
        .grown()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The stalk stands tall: its head tops 22 m.
    #[test]
    fn the_stalk_stands_tall_over_the_water() {
        let built = TidalStation.build("");
        let top = crate::catalogue::items::measure::solids(&built)
            .iter()
            .map(|s| s.bounds.max.y)
            .fold(0.0_f32, f32::max);
        assert!(top > 22.0, "the tallest solid tops {top} m");
    }
}
