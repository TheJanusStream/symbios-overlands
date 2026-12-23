//! The clubhouse (#972): three round pavilions joined in a row, the middle
//! one the largest, each under a pointed tent hung from its own mast, in
//! white with one of the festival's colours. They are glass all round to the
//! terrace, lit warm from dusk, cups on a shelf behind the panes. Out on the
//! terrace stand round tables under parasols; the Wave runs along the white
//! wall behind, where a kicker, a swimmer and a dancer play.

use std::f32::consts::{PI, TAU};

use crate::catalogue::items::util::{
    attach, bind, boss, cut_round, drum, firm, footing, limb, nest, quat_y, round, slab, strut,
    turning, vane, worn,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::bands::{Wave, ropes, sheet, swell};
use super::cloth::{Tent, mast};
use super::coats::{BANDS, Coat};
use super::figures::Figure;
use super::kit::{ball, banner, set, tub};

pub struct Clubhouse;

impl CatalogueEntry for Clubhouse {
    fn slug(&self) -> &'static str {
        "clubhouse"
    }
    fn name(&self) -> &'static str {
        "Clubhouse"
    }
    fn description(&self) -> &'static str {
        "Three round pavilions with pointed striped tents for roofs, glass to the terrace, parasols before it."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    /// Leads a settlement of its theme as its landmark (#1783).
    fn leads(&self) -> bool {
        true
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::SportsRec]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::SPORTS_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 8.0,
            min_spawn_dist: 38.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

const FLOOR: f32 = 0.55;

/// One pavilion: its middle, its radius, its wall's height, how far its tent
/// rises over that, and its colour.
struct Pavilion {
    at: [f32; 2],
    r: f32,
    wall: f32,
    rise: f32,
    coat: Coat,
}

const ROW: [Pavilion; 3] = [
    Pavilion {
        at: [3.75, 1.35],
        r: 1.72,
        wall: 2.35,
        rise: 1.75,
        coat: Coat::Sky,
    },
    Pavilion {
        at: [0.0, 0.95],
        r: 2.20,
        wall: 2.70,
        rise: 2.35,
        coat: Coat::Yellow,
    },
    Pavilion {
        at: [-3.75, 1.35],
        r: 1.72,
        wall: 2.35,
        rise: 1.75,
        coat: Coat::Leaf,
    },
];

impl Pavilion {
    fn built(&self, trim: &mut Vec<Generator>) -> Vec<Generator> {
        let [x, z] = self.at;
        let (r, wall) = (self.r, self.wall);
        let mut parts = vec![
            // Glass all round, a room behind it; the white wall is its back.
            firm(drum(
                r - 0.06,
                wall + 0.1,
                40,
                [x, FLOOR + wall / 2.0 - 0.02, z],
                Coat::Room,
            )),
            cut_round(
                &[
                    (0.0, 0.0),
                    (r + 0.05, 0.0),
                    (r + 0.05, 0.26),
                    (r, 0.30),
                    (0.0, 0.30),
                ],
                40,
                [x, FLOOR - 0.03, z],
                Coat::White,
            ),
            cut_round(
                &[
                    (0.0, 0.0),
                    (r, 0.0),
                    (r + 0.06, 0.06),
                    (r + 0.06, 0.40),
                    (r, 0.44),
                    (0.0, 0.44),
                ],
                40,
                [x, FLOOR + wall - 0.36, z],
                Coat::White,
            ),
            drum(r + 0.075, 0.13, 40, [x, FLOOR + wall - 0.13, z], self.coat),
        ];
        let posts = if r > 2.0 { 18 } else { 14 };
        for i in 0..posts {
            let [px, _, pz] = round(TAU * (i as f32 + 0.5) / posts as f32, r - 0.02, 0.0);
            trim.push(drum(
                0.045,
                wall - 0.3,
                8,
                [x + px, FLOOR + wall / 2.0, z + pz],
                Coat::White,
            ));
        }
        let tent = Tent {
            top: [x, FLOOR + wall + self.rise, z],
            neck: 0.10,
            eave: [r + 0.62, FLOOR + wall - 0.02],
            gores: 16,
            sag: 0.16 * self.rise,
        };
        parts.extend(tent.cloth(&[
            Coat::Acrylic,
            Coat::Acrylic,
            self.coat.cloth(),
            Coat::Acrylic,
        ]));
        trim.extend(tent.rim(0.03, Coat::White));
        for i in 0..8 {
            let [cx, cy, cz] = tent.corner(2 * i);
            let k = r / (r + 0.62);
            trim.push(strut(
                [x + (cx - x) * k, cy - 0.30, z + (cz - z) * k],
                [cx, cy, cz],
                0.022,
                6,
                Coat::White.into(),
            ));
        }
        let tip = FLOOR + wall + self.rise + 0.62;
        parts.push(mast([x, tip - 1.1, z], [x, tip, z], 0.055, Coat::White));
        let ring = [x, FLOOR + wall + self.rise, z];
        parts.push(boss([0.15, 0.10, 0.15], [8, 14], ring, self.coat));
        let pennant = sheet(
            [0.74, 0.34],
            &[[0.0, 0.0], [0.0, 1.0], [1.0, 0.5]],
            self.coat,
        );
        parts.push(turning(
            drum(0.036, 0.36, 8, [x, tip - 0.2, z], Coat::White),
            [0.0, 1.0, 0.0],
            vane([-1.0, 0.0, 0.0]),
            vec![set(pennant, [x - 0.39, tip - 0.37, z], quat_y(0.0))],
        ));
        parts
    }
}

fn build_tree() -> Generator {
    let sole = firm(worn(
        [12.0, 0.62, 7.0],
        0.10,
        [0.0, FLOOR - 0.31, 0.0],
        Coat::Paving,
    ));
    let mut trim = Vec::new();
    let mut parts = Vec::new();
    for pavilion in &ROW {
        parts.extend(pavilion.built(&mut trim));
    }
    // What joins them: low white links with a flat roof.
    for side in [-1.0, 1.0] {
        parts.push(firm(slab(
            [1.6, 2.06, 1.9],
            [side * 2.15, FLOOR + 1.0, 1.55],
            Coat::White,
        )));
        parts.push(slab(
            [1.7, 0.12, 2.04],
            [side * 2.15, FLOOR + 2.03, 1.55],
            Coat::Sky,
        ));
        trim.push(slab(
            [0.66, 1.2, 0.08],
            [side * 1.98, FLOOR + 1.16, 0.60],
            Coat::Room,
        ));
    }
    // The wall behind, long and white, with the Wave and three players.
    const WALL: f32 = 3.12;
    parts.push(firm(worn(
        [11.3, 2.10, 0.24],
        0.06,
        [0.0, FLOOR + 1.03, WALL],
        Coat::Render,
    )));
    trim.extend(
        Wave {
            at: [0.0, FLOOR + 0.66, WALL + 0.12],
            long: 11.2,
            band: 0.17,
            rise: 0.17,
            yaw: PI,
        }
        .boards(0.06, BANDS),
    );
    for (x, figure, coats) in [
        (-3.8, Figure::Kicker, [Coat::Deep, Coat::Orange]),
        (0.0, Figure::Swimmer, [Coat::Deep, Coat::Sky]),
        (3.8, Figure::Dancer, [Coat::Deep, Coat::Yellow]),
    ] {
        let up = FLOOR + if x == 0.0 { 1.02 } else { 0.98 };
        trim.push(figure.drawn([x, up, WALL + 0.126], quat_y(PI), 1.0, coats));
    }
    // The door, its hood, and the cups behind the panes to either side.
    let front = ROW[1].at[1] - ROW[1].r;
    trim.push(slab(
        [1.24, 2.16, 0.16],
        [0.0, FLOOR + 1.06, front + 0.05],
        Coat::White,
    ));
    trim.push(slab(
        [1.04, 1.98, 0.16],
        [0.0, FLOOR + 1.02, front + 0.025],
        Coat::Room,
    ));
    trim.push(slab(
        [0.05, 1.98, 0.17],
        [0.0, FLOOR + 1.02, front + 0.012],
        Coat::White,
    ));
    for x in [-0.12, 0.12] {
        trim.push(strut(
            [x, FLOOR + 0.80, front - 0.09],
            [x, FLOOR + 1.35, front - 0.09],
            0.018,
            8,
            Coat::Silver.into(),
        ));
        for y in [0.82, 1.33] {
            trim.push(strut(
                [x, FLOOR + y, front - 0.09],
                [x, FLOOR + y, front],
                0.014,
                6,
                Coat::Silver.into(),
            ));
        }
    }
    for (i, turn) in [-0.72_f32, -0.40, 0.40, 0.72].into_iter().enumerate() {
        let r = ROW[1].r - 0.015;
        let [cx, _, cz] = [-r * turn.sin(), 0.0, ROW[1].at[1] - r * turn.cos()];
        let y = FLOOR + 1.10 + 0.04 * (i % 2) as f32;
        parts.push(cut_round(
            &[
                (0.0, 0.0),
                (0.10, 0.0),
                (0.035, 0.07),
                (0.03, 0.16),
                (0.12, 0.26),
                (0.155, 0.44),
                (0.0, 0.44),
            ],
            14,
            [cx, y, cz],
            Coat::Gold,
        ));
        trim.push(set(
            slab([0.42, 0.05, 0.12], [cx, y - 0.02, cz], Coat::Ash),
            [cx, y - 0.02, cz],
            quat_y(turn),
        ));
    }

    // The terrace: tables under parasols, stools round them.
    for (i, [x, z]) in [[3.9, -1.95], [-3.95, -2.0]].into_iter().enumerate() {
        let coats = [[Coat::Orange, Coat::White], [Coat::Sky, Coat::White]][i];
        parts.push(limb(
            &[[x, FLOOR - 0.02, z, 0.032], [x, FLOOR + 2.35, z, 0.026]],
            [8, 2],
            Coat::White,
        ));
        let shade = Tent {
            top: [x, FLOOR + 2.36, z],
            neck: 0.05,
            eave: [1.22, FLOOR + 1.96],
            gores: 8,
            sag: 0.05,
        };
        parts.extend(shade.cloth(&coats));
        parts.push(firm(cut_round(
            &[
                (0.0, 0.0),
                (0.24, 0.0),
                (0.24, 0.03),
                (0.05, 0.07),
                (0.05, 0.66),
                (0.50, 0.70),
                (0.50, 0.74),
                (0.0, 0.74),
            ],
            22,
            [x, FLOOR - 0.01, z],
            Coat::White,
        )));
        for k in 0..4 {
            let [sx, _, sz] = round(TAU * (k as f32 / 4.0 + 0.09), 0.86, 0.0);
            parts.push(firm(cut_round(
                &[
                    (0.0, 0.0),
                    (0.16, 0.0),
                    (0.11, 0.09),
                    (0.08, 0.20),
                    (0.11, 0.32),
                    (0.20, 0.42),
                    (0.18, 0.46),
                    (0.0, 0.46),
                ],
                16,
                [x + sx, FLOOR - 0.01, z + sz],
                BANDS[(k + i) % 4],
            )));
        }
    }
    // Four ropes of colour lie along the terrace's edge as its low rail.
    for side in [-1.0_f32, 1.0] {
        parts.extend(ropes(
            |t| {
                let x = side * (1.55 + 4.2 * t);
                [x, FLOOR + 0.46 + 0.07 * swell(t), -3.30]
            },
            9,
            0.040,
            BANDS,
        ));
        for x in [1.55, 3.65, 5.75] {
            trim.push(firm(drum(
                0.05,
                0.86,
                10,
                [side * x, FLOOR + 0.40, -3.30],
                Coat::White,
            )));
        }
        parts.extend(tub(
            [side * 1.22, FLOOR - 0.01, -2.55],
            0.33,
            4 + side as usize,
        ));
        parts.extend(banner(
            [side * 5.55, FLOOR - 0.05, -0.95],
            5.0,
            [0.62, 2.3],
            &[if side > 0.0 { Coat::Leaf } else { Coat::Sky }, Coat::White],
        ));
    }
    // One long step down to the lawn.
    parts.push(firm(worn(
        [3.0, 0.50, 0.62],
        0.06,
        [0.0, 0.03, -3.62],
        Coat::Paving,
    )));
    trim.extend(ball(
        [1.9, FLOOR + 0.14, -1.70],
        0.15,
        &[Coat::White, Coat::Leaf, Coat::White, Coat::Yellow],
    ));
    parts.extend(bind(trim));
    let mut root = nest(sole, parts);
    attach(&mut root, footing(11.6, 6.6, [0.0, 0.0], 8.0));
    root
}
