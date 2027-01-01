//! What a town builds and moors at its water (#2117): the quay's wall in
//! lengths, piers, bollards, goods on the stones, a crane, a harbour light,
//! and a fleet - each in the manner of the town's theme ([`look`]).
//!
//! A seeded harbour front lays them out (`overlands_worlds::room::town`) as
//! sets, so a drawing here is made once and stands many times. Nothing here
//! is an entry of the Catalogue: a length of quay wall means nothing without
//! its quay.
//!
//! The frame of each: `-Z` looks out over the water, `y` = 0 is the ground
//! behind the quay for what stands on land, the water's own level for what
//! floats. A boat lies along X, her stem toward +X.

use std::f32::consts::FRAC_PI_2;

use super::{PAINT_WHITE, RUBBER, concrete, lamp, paint, steel, timber, timber_plain};
use crate::items::pirate::hull::{Hull, moved};
use crate::items::util::{
    bind, bind_walls, boss, cuboid_tapered, cushion, cylinder_tapered, firm, id_quat, nest,
    on_the_waves, prim, quat_mul, quat_y, quat_z, slab, solid, textured,
};
use crate::making::light::{Lamp, lit};
use crate::making::wrought::Wrought;
use crate::pds::{
    Fp, Fp3, Fp64, Generator, SovereignAshlarConfig, SovereignMaterialSettings,
    SovereignTextureConfig,
};
use crate::seeded::ThemeArchetype;
use overlands_records::entry::waterside::{
    Boat, PIER_WIDE, PIERS, Piece, QUAY, QUAY_STANDS, QUAY_TOP,
};

/// How much longer than its share a length of quay is drawn (m), so that the
/// lengths of a bow close.
const LAP: f32 = 0.7;
/// How deep its face reaches under the ground behind it (m).
const QUAY_DEEP: f32 = 8.0;
/// How far its stones reach back from the face (m).
const QUAY_BROAD: f32 = 4.9;

/// `piece` in the manner of `theme`.
pub(crate) fn piece(theme: ThemeArchetype, piece: Piece) -> Generator {
    let look = &look(theme);
    match piece {
        Piece::Quay => quay(look),
        Piece::Pier(which) => pier(look, which),
        Piece::Bollard => bollard(look),
        Piece::Lamp => pier_lamp(look),
        Piece::Goods(which) => goods(look, which),
        Piece::Crane => crane(look),
        Piece::Beacon => beacon(look),
        Piece::Boat {
            size,
            colour,
            under_sail,
        } => {
            let [half, _] = size.half();
            on_the_waves(boat(look, size, colour, under_sail), 2.0 * half)
        }
    }
}

/// What a town's waterside is built of.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Built {
    /// Dressed stone with a cap along the edge.
    Stone,
    /// Piles and planks.
    Timber,
    /// Poured, a striped edge, tyres down its face.
    Poured,
    /// Smooth and dark, a line of light along the edge.
    Strange,
}

/// The sail a town's boats carry.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Sail {
    /// Three-cornered, behind the mast and before it.
    Sloop,
    /// One broad cloth on a yard.
    Square,
    /// Battened like a fan.
    Junk,
    /// None: she has an engine and a wheelhouse.
    Launch,
    /// None, and no water touches her: a smooth hull that glows below.
    Skimmer,
}

/// How a town of a theme builds at the water.
#[derive(Clone, Copy, Debug)]
struct Look {
    built: Built,
    sail: Sail,
    /// The large ship's: `Launch` for a freighter.
    ship: Sail,
    stone: [f32; 3],
    /// The boats' paint, by turns, and their sails'.
    hulls: [[f32; 3]; 3],
    cloth: [[f32; 3]; 2],
    /// What burns in its lamps.
    light: [f32; 3],
}

const OAK: [f32; 3] = [0.30, 0.17, 0.085];
const PINE: [f32; 3] = [0.58, 0.41, 0.24];
const TAR: [f32; 3] = [0.06, 0.045, 0.038];
const CANVAS: [f32; 3] = [0.84, 0.76, 0.60];
const WHITE: [f32; 3] = [0.86, 0.86, 0.82];
const WARM: [f32; 3] = [1.0, 0.62, 0.26];

/// The waterside of a town of `theme`.
fn look(theme: ThemeArchetype) -> Look {
    use ThemeArchetype as T;
    let base = Look {
        built: Built::Stone,
        sail: Sail::Sloop,
        ship: Sail::Square,
        stone: [0.50, 0.47, 0.42],
        hulls: [OAK, [0.05, 0.20, 0.36], [0.46, 0.08, 0.05]],
        cloth: [CANVAS, [0.62, 0.20, 0.10]],
        light: WARM,
    };
    match theme {
        T::Medieval => base,
        T::AncientClassical => Look {
            sail: Sail::Square,
            stone: [0.74, 0.69, 0.60],
            hulls: [[0.05, 0.22, 0.42], [0.60, 0.42, 0.14], [0.52, 0.10, 0.06]],
            cloth: [[0.88, 0.82, 0.70], [0.66, 0.12, 0.07]],
            ..base
        },
        T::Mesoamerican => Look {
            sail: Sail::Square,
            stone: [0.62, 0.56, 0.44],
            hulls: [[0.62, 0.24, 0.08], [0.06, 0.38, 0.33], PINE],
            cloth: [[0.86, 0.74, 0.44], [0.08, 0.44, 0.40]],
            ..base
        },
        T::Nordic => Look {
            built: Built::Timber,
            sail: Sail::Square,
            stone: [0.40, 0.40, 0.39],
            hulls: [TAR, PINE, [0.44, 0.09, 0.04]],
            cloth: [[0.60, 0.10, 0.06], CANVAS],
            ..base
        },
        T::FeudalJapan => Look {
            sail: Sail::Junk,
            ship: Sail::Junk,
            stone: [0.43, 0.43, 0.41],
            hulls: [[0.44, 0.24, 0.11], TAR, [0.55, 0.08, 0.04]],
            cloth: [[0.78, 0.66, 0.44], [0.60, 0.15, 0.08]],
            light: [1.0, 0.48, 0.20],
            ..base
        },
        T::Pirate => Look {
            built: Built::Timber,
            stone: [0.66, 0.53, 0.38],
            hulls: [[0.04, 0.24, 0.46], [0.60, 0.06, 0.03], [0.03, 0.38, 0.36]],
            cloth: [CANVAS, [0.07, 0.07, 0.08]],
            ..base
        },
        T::WildWest | T::RuralFarmland => Look {
            built: Built::Timber,
            stone: [0.52, 0.42, 0.31],
            hulls: [PINE, WHITE, [0.44, 0.10, 0.06]],
            ..base
        },
        T::GothicHorror => Look {
            stone: [0.24, 0.24, 0.27],
            hulls: [TAR, [0.10, 0.09, 0.12], [0.24, 0.05, 0.06]],
            cloth: [[0.34, 0.31, 0.32], [0.20, 0.05, 0.07]],
            light: [0.62, 1.0, 0.52],
            ..base
        },
        T::Fantasy => Look {
            stone: [0.58, 0.58, 0.66],
            hulls: [[0.30, 0.13, 0.46], [0.05, 0.36, 0.42], [0.74, 0.60, 0.30]],
            cloth: [[0.90, 0.84, 0.95], [0.40, 0.70, 0.86]],
            light: [0.55, 0.80, 1.0],
            ..base
        },
        T::Steampunk => Look {
            sail: Sail::Launch,
            ship: Sail::Square,
            stone: [0.42, 0.30, 0.23],
            hulls: [[0.42, 0.20, 0.08], [0.07, 0.24, 0.22], [0.40, 0.06, 0.05]],
            ..base
        },
        T::Solarpunk => Look {
            stone: [0.70, 0.67, 0.56],
            hulls: [WHITE, [0.09, 0.42, 0.30], [0.86, 0.55, 0.14]],
            cloth: [[0.92, 0.90, 0.80], [0.30, 0.62, 0.36]],
            ..base
        },
        T::CoastalResort => Look {
            built: Built::Timber,
            stone: [0.82, 0.76, 0.66],
            hulls: [WHITE, [0.05, 0.46, 0.50], [0.90, 0.36, 0.25]],
            cloth: [WHITE, [0.95, 0.62, 0.30]],
            ..base
        },
        T::Suburban | T::CivicCampus | T::SportsRec => Look {
            sail: Sail::Sloop,
            ship: Sail::Sloop,
            stone: [0.60, 0.58, 0.54],
            hulls: [WHITE, [0.04, 0.14, 0.34], [0.64, 0.08, 0.06]],
            cloth: [WHITE, [0.09, 0.30, 0.62]],
            ..base
        },
        T::ModernCity | T::IndustrialPark | T::Roadside | T::PostApoc => {
            let worn = theme == T::PostApoc;
            Look {
                built: Built::Poured,
                sail: Sail::Launch,
                ship: Sail::Launch,
                stone: if worn {
                    [0.36, 0.33, 0.29]
                } else {
                    [0.52, 0.52, 0.50]
                },
                hulls: if worn {
                    [[0.36, 0.16, 0.08], [0.28, 0.30, 0.28], [0.12, 0.22, 0.26]]
                } else {
                    [[0.05, 0.16, 0.34], [0.60, 0.09, 0.05], WHITE]
                },
                light: [1.0, 0.84, 0.60],
                ..base
            }
        }
        T::Cyberpunk => Look {
            built: Built::Strange,
            sail: Sail::Launch,
            ship: Sail::Launch,
            stone: [0.10, 0.10, 0.13],
            hulls: [[0.05, 0.05, 0.08], [0.24, 0.04, 0.20], [0.03, 0.18, 0.24]],
            light: [1.0, 0.12, 0.62],
            ..base
        },
        T::SpaceOutpost => Look {
            built: Built::Strange,
            sail: Sail::Skimmer,
            ship: Sail::Skimmer,
            stone: [0.60, 0.59, 0.56],
            hulls: [WHITE, [0.86, 0.44, 0.12], [0.24, 0.26, 0.30]],
            light: [0.36, 0.78, 1.0],
            ..base
        },
        T::AlienOrganic => Look {
            built: Built::Strange,
            sail: Sail::Skimmer,
            ship: Sail::Skimmer,
            stone: [0.22, 0.11, 0.17],
            hulls: [[0.36, 0.10, 0.24], [0.14, 0.30, 0.20], [0.46, 0.26, 0.12]],
            light: [0.48, 1.0, 0.40],
            ..base
        },
        T::AlienMonolithic => Look {
            built: Built::Strange,
            sail: Sail::Skimmer,
            ship: Sail::Skimmer,
            stone: [0.06, 0.06, 0.08],
            hulls: [[0.05, 0.05, 0.07], [0.10, 0.10, 0.13], [0.03, 0.05, 0.10]],
            light: [0.20, 0.46, 1.0],
            ..base
        },
    }
}

/// Stones laid in courses.
fn masonry(color: [f32; 3]) -> SovereignMaterialSettings {
    textured(
        0.92,
        0.0,
        0.34,
        SovereignTextureConfig::Ashlar(SovereignAshlarConfig {
            rows: 5,
            cols: 3,
            color_stone: Fp3(color),
            color_mortar: Fp3(color.map(|c| c * 0.55)),
            cell_variance: Fp64(0.16),
            mortar_size: Fp64(0.02),
            chisel_depth: Fp64(0.4),
            bevel: Fp64(0.5),
            normal_strength: Fp(2.6),
            ..Default::default()
        }),
    )
}

/// A coat of paint a drawing is made with: a colour, and how it takes the
/// light.
#[derive(Clone, Copy, PartialEq)]
enum Coat {
    Paint([f32; 3]),
    Cloth([f32; 3]),
    Iron,
}

impl From<Coat> for SovereignMaterialSettings {
    fn from(coat: Coat) -> Self {
        match coat {
            Coat::Paint(color) => paint(color),
            Coat::Cloth(color) => Self {
                base_color: Fp3(color),
                roughness: Fp(0.95),
                ..Default::default()
            },
            Coat::Iron => steel([0.10, 0.10, 0.11]),
        }
    }
}

/// One length of the quay's wall: its top the ground's height and a hand
/// more, its face down into the water. A solid block with nothing over its
/// top, so that the box a walker meets is the stone they see.
fn quay(look: &Look) -> Generator {
    let long = QUAY + LAP;
    let (face, back) = (-QUAY_STANDS, -QUAY_STANDS + QUAY_BROAD);
    let middle = (face + back) * 0.5;
    let top = QUAY_TOP;
    let block = |size: [f32; 3], at: [f32; 3], coat: SovereignMaterialSettings| {
        prim(solid(cuboid_tapered(size, 0.0, coat)), at, id_quat())
    };
    let body = |coat: SovereignMaterialSettings| {
        block(
            [long, QUAY_DEEP, QUAY_BROAD],
            [0.0, top - 0.02 - QUAY_DEEP * 0.5, middle],
            coat,
        )
    };
    let edge = |wide: f32, coat: SovereignMaterialSettings| {
        block(
            [long, 0.34, wide],
            [0.0, top - 0.17, face + wide * 0.5 - 0.10],
            coat,
        )
    };
    let light = look.stone.map(|c| (c * 1.25).min(0.95));
    match look.built {
        Built::Stone => nest(body(masonry(look.stone)), vec![edge(0.85, paint(light))]),
        Built::Poured => {
            let mut parts = vec![edge(0.5, paint([0.80, 0.56, 0.05]))];
            // Tyres hung down the face for whatever comes alongside.
            for x in [-2.7, 0.0, 2.7] {
                parts.push(block(
                    [0.75, 0.75, 0.24],
                    [x, -0.85, face - 0.10],
                    paint(RUBBER),
                ));
            }
            nest(body(concrete(look.stone)), parts)
        }
        Built::Strange => {
            let glow = lamp(look.light, 2.4);
            nest(
                body(SovereignMaterialSettings {
                    roughness: Fp(0.35),
                    metallic: Fp(0.25),
                    ..paint(look.stone)
                }),
                vec![
                    edge(0.6, paint(look.stone.map(|c| c * 0.6 + 0.02))),
                    block([long, 0.09, 0.06], [0.0, -0.42, face - 0.02], glow),
                ],
            )
        }
        Built::Timber => {
            // Planks along the top, boards down the face between piles.
            let mut parts = vec![
                edge(0.42, timber_plain(OAK)),
                block(
                    [long, QUAY_DEEP - 0.3, 0.16],
                    [0.0, -QUAY_DEEP * 0.5, face - 0.05],
                    timber(OAK),
                ),
            ];
            for k in 0..4 {
                let x = -long * 0.5 + 0.6 + 2.0 * k as f32;
                parts.push(prim(
                    solid(cylinder_tapered(0.19, QUAY_DEEP, 9, 0.0, timber_plain(TAR))),
                    [x, top - 0.06 - QUAY_DEEP * 0.5, face - 0.22],
                    id_quat(),
                ));
            }
            nest(body(timber(PINE.map(|c| c * 0.8))), parts)
        }
    }
}

/// A pier of [`PIERS`]' length `which`, its origin at the quay's face, its
/// deck's top at `y` = 0: nothing stands over the deck.
fn pier(look: &Look, which: usize) -> Generator {
    let long = PIERS[which.min(PIERS.len() - 1)];
    let deck = match look.built {
        Built::Poured | Built::Strange => concrete(look.stone),
        _ => timber(PINE.map(|c| c * 0.78)),
    };
    let post = match look.built {
        Built::Poured | Built::Strange => paint(look.stone.map(|c| c * 0.7)),
        _ => timber_plain(TAR),
    };
    let root = prim(
        solid(cuboid_tapered([PIER_WIDE, 0.16, long + 1.0], 0.0, deck)),
        [0.0, -0.08, -(long - 1.0) * 0.5],
        id_quat(),
    );
    let mut parts = Vec::new();
    for side in [-1.0, 1.0] {
        parts.push(slab(
            [0.2, 0.32, long],
            [side * (PIER_WIDE * 0.5 - 0.12), -0.33, -long * 0.5],
            post.clone(),
        ));
    }
    let bays = (long / 4.0) as usize;
    for k in 0..=bays {
        let z = -1.2 - (long - 1.7) * k as f32 / bays as f32;
        for side in [-1.0, 1.0] {
            parts.push(prim(
                cylinder_tapered(0.17, 7.6, 8, 0.0, post.clone()),
                [side * (PIER_WIDE * 0.5 - 0.06), -4.0, z],
                id_quat(),
            ));
        }
    }
    let mut parts = bind(parts);
    if parts.is_empty() {
        return root;
    }
    let first = parts.remove(0);
    let mut children = vec![first];
    children.extend(parts);
    nest(root, children)
}

/// A bollard with a turn of rope round it.
fn bollard(look: &Look) -> Generator {
    let (body, cap) = match look.built {
        Built::Timber => (timber_plain(OAK), timber_plain(PINE)),
        Built::Strange => (paint(look.stone.map(|c| c * 0.7)), lamp(look.light, 2.0)),
        _ => (steel([0.10, 0.10, 0.11]), paint(PAINT_WHITE)),
    };
    let root = prim(
        solid(cylinder_tapered(0.22, 0.95, 12, 0.12, body.clone())),
        [0.0, 0.42, 0.0],
        id_quat(),
    );
    nest(
        root,
        vec![
            prim(
                cylinder_tapered(0.29, 0.13, 12, 0.0, cap),
                [0.0, 0.92, 0.0],
                id_quat(),
            ),
            prim(
                cylinder_tapered(0.30, 0.2, 12, 0.0, paint([0.62, 0.48, 0.28])),
                [0.0, 0.34, 0.0],
                id_quat(),
            ),
        ],
    )
}

/// A post at a pier's end with a lamp that burns from dusk.
fn pier_lamp(look: &Look) -> Generator {
    let post = match look.built {
        Built::Stone | Built::Timber => timber_plain(OAK),
        _ => steel([0.20, 0.20, 0.22]),
    };
    let root = prim(
        solid(cylinder_tapered(0.09, 3.2, 8, 0.2, post.clone())),
        [0.0, 1.5, 0.0],
        id_quat(),
    );
    nest(
        root,
        vec![
            prim(
                cuboid_tapered([0.42, 0.07, 0.42], 0.4, post),
                [0.0, 3.46, 0.0],
                id_quat(),
            ),
            lit(
                prim(
                    cuboid_tapered([0.28, 0.36, 0.28], 0.0, lamp(look.light, 3.0)),
                    [0.0, 3.24, 0.0],
                    id_quat(),
                ),
                Lamp::Bulb { over: 3.2 },
            ),
        ],
    )
}

/// Goods set down on the quay, one of three heaps.
fn goods(look: &Look, which: usize) -> Generator {
    let modern = matches!(look.built, Built::Poured | Built::Strange);
    let box_of = |color: [f32; 3]| if modern { paint(color) } else { timber(color) };
    let crate_at = |size: f32, at: [f32; 3], turn: f32, color: [f32; 3]| {
        let mut one = prim(
            solid(cuboid_tapered(
                [size, size * 0.86, size],
                0.0,
                box_of(color),
            )),
            [at[0], at[1] + size * 0.43, at[2]],
            quat_y(turn),
        );
        one.transform.rotation = quat_y(turn);
        one
    };
    let cask = |at: [f32; 3], color: [f32; 3]| {
        let mut hoops = vec![prim(
            solid(cylinder_tapered(0.40, 1.05, 12, 0.0, box_of(color))),
            [at[0], at[1] + 0.52, at[2]],
            id_quat(),
        )];
        for y in [0.24, 0.80] {
            hoops.push(prim(
                cylinder_tapered(0.425, 0.08, 12, 0.0, steel([0.12, 0.12, 0.13])),
                [at[0], at[1] + y, at[2]],
                id_quat(),
            ));
        }
        hoops
    };
    let [a, b, c] = look.hulls;
    let wood = if modern { b } else { PINE };
    let mut parts = match which {
        0 => {
            let mut parts = vec![
                crate_at(1.25, [0.0, 0.0, 0.0], 0.1, wood),
                crate_at(1.05, [1.35, 0.0, 0.2], -0.2, if modern { a } else { OAK }),
                crate_at(0.95, [0.35, 1.07, 0.05], 0.5, wood),
            ];
            parts.extend(cask([-1.25, 0.0, 0.25], OAK));
            parts
        }
        1 => {
            let mut parts = cask([0.0, 0.0, 0.0], OAK);
            parts.extend(cask([0.92, 0.0, 0.1], PINE));
            parts.extend(cask([0.42, 0.0, 0.86], OAK));
            parts.extend(cask([0.46, 1.05, 0.32], PINE));
            parts
        }
        // Nets on a rail, floats in them, or on a poured quay a stack of
        // drums and boxes.
        _ if modern => vec![
            crate_at(2.1, [0.0, 0.0, 0.0], 0.0, a),
            crate_at(2.1, [2.3, 0.0, 0.1], 0.0, c),
            crate_at(2.1, [1.0, 1.81, 0.05], 0.06, b),
        ],
        _ => {
            let mut parts = Vec::new();
            for x in [-1.7, 1.7] {
                parts.push(prim(
                    solid(cylinder_tapered(0.07, 1.7, 7, 0.0, timber_plain(OAK))),
                    [x, 0.85, 0.0],
                    id_quat(),
                ));
            }
            parts.push(slab([3.7, 0.10, 0.10], [0.0, 1.62, 0.0], timber_plain(OAK)));
            for (k, x) in [-1.15_f32, -0.2, 0.8].into_iter().enumerate() {
                let color = [[0.20, 0.26, 0.24], [0.34, 0.24, 0.14], [0.16, 0.22, 0.30]][k];
                parts.push(slab(
                    [0.95, 1.2 - 0.14 * k as f32, 0.16],
                    [x, 1.0 + 0.07 * k as f32, 0.0],
                    paint(color),
                ));
                parts.push(boss(
                    [0.13; 3],
                    [6, 10],
                    [x + 0.35, 0.42 + 0.1 * k as f32, -0.12],
                    paint([0.86, 0.36, 0.08]),
                ));
            }
            parts
        }
    };
    let root = parts.remove(0);
    nest(root, parts)
}

/// A crane on the quay's edge, its jib out over the water: a tread-wheel
/// crane of timber, or a steel one.
fn crane(look: &Look) -> Generator {
    let modern = matches!(look.built, Built::Poured | Built::Strange);
    let (beam, frame) = if modern {
        (Coat::Paint([0.78, 0.40, 0.05]), Coat::Iron)
    } else {
        (Coat::Paint(OAK), Coat::Paint([0.20, 0.12, 0.07]))
    };
    let house = if modern { look.hulls[1] } else { PINE };
    let root = prim(
        solid(cuboid_tapered(
            [2.6, 2.9, 3.0],
            0.08,
            if modern { paint(house) } else { timber(house) },
        )),
        [0.0, 1.35, 0.9],
        id_quat(),
    );
    let mut w = Wrought::new();
    let head = [0.0, 8.6, -5.4];
    w.bar(frame, [0.0, 2.6, 0.7], [0.0, 6.9, 0.7], 0.42);
    for x in [-0.5, 0.5] {
        w.bar(beam, [x, 3.0, 0.2], [x * 0.3, head[1], head[2]], 0.2);
        w.bar(frame, [x, 2.8, 2.0], [x * 0.2, 6.8, 0.7], 0.14);
    }
    for t in [0.2_f32, 0.42, 0.64, 0.84] {
        let at = |x: f32| {
            let near = x * (1.0 - 0.7 * t);
            [near, 3.0 + (head[1] - 3.0) * t, 0.2 + (head[2] - 0.2) * t]
        };
        w.bar(frame, at(-0.5), at(0.5), 0.12);
    }
    let line = Coat::Paint([0.36, 0.28, 0.18]);
    w.bar(line, [0.0, 6.85, 0.7], head, 0.05);
    w.bar(line, head, [0.0, 2.4, head[2]], 0.05);
    // What hangs on the rope.
    w.block(
        Coat::Paint(if modern { look.hulls[0] } else { PINE }),
        [1.1, 0.9, 1.1],
        [0.0, 1.95, head[2]],
    );
    nest(root, vec![w.here()])
}

/// The harbour light at a mole's head: a small tower in the town's stone, a
/// lantern under a cap, lit from dusk.
fn beacon(look: &Look) -> Generator {
    let bands = match look.built {
        Built::Strange => [look.stone, look.stone.map(|c| c * 1.6 + 0.03)],
        _ => [WHITE, look.hulls[2]],
    };
    let foot = match look.built {
        Built::Poured | Built::Strange => concrete(look.stone),
        _ => masonry(look.stone),
    };
    let root = prim(
        solid(cylinder_tapered(3.0, 1.6, 20, 0.08, foot)),
        [0.0, 0.4, 0.0],
        id_quat(),
    );
    let mut parts = Vec::new();
    let mut y = 1.2;
    for k in 0..5 {
        let r = 1.75 - 0.15 * k as f32;
        parts.push(prim(
            solid(cylinder_tapered(r, 1.75, 18, 0.085, paint(bands[k % 2]))),
            [0.0, y + 0.875, 0.0],
            id_quat(),
        ));
        y += 1.75;
    }
    parts.push(prim(
        cylinder_tapered(1.55, 0.22, 18, 0.0, paint([0.16, 0.16, 0.18])),
        [0.0, y + 0.1, 0.0],
        id_quat(),
    ));
    parts.push(lit(
        prim(
            cylinder_tapered(0.72, 1.35, 12, 0.0, lamp(look.light, 4.5)),
            [0.0, y + 0.88, 0.0],
            id_quat(),
        ),
        Lamp::Bulb { over: 9.0 },
    ));
    parts.push(prim(
        cylinder_tapered(1.08, 0.95, 12, 0.92, paint(look.hulls[2])),
        [0.0, y + 2.0, 0.0],
        id_quat(),
    ));
    nest(root, parts)
}

/// A boat of the town's fleet afloat, `y` = 0 the water: `paint` which of
/// its three colours she wears, under sail or with her sail stowed.
fn boat(look: &Look, size: Boat, colour: usize, under_sail: bool) -> Generator {
    let rig = if size == Boat::Large {
        look.ship
    } else {
        look.sail
    };
    if rig == Sail::Skimmer {
        return skimmer(look, size, colour);
    }
    let hull = look.hulls[colour % 3];
    let trim = look.hulls[(colour + 1) % 3];
    let cloth = look.cloth[colour % 2];
    let [long, beam] = size.half();
    let engine = rig == Sail::Launch;
    let lines = match size {
        Boat::Small => Hull {
            fore: long,
            aft: long * 0.86,
            beam: beam * 0.95,
            depth: 0.92,
            sheer: [0.55, 0.24],
            rocker: [0.30, 0.10],
            rake: 0.16,
            transom: if rig == Sail::Square { 0.12 } else { 0.64 },
            bilge: 1.42,
            strakes: 4,
            over: false,
        },
        Boat::Middle => Hull {
            fore: long,
            aft: long * 0.84,
            beam: beam * 0.92,
            depth: 2.0,
            sheer: [1.05, if engine { 0.2 } else { 0.55 }],
            rocker: [0.6, 0.18],
            rake: 0.2,
            transom: if rig == Sail::Square { 0.16 } else { 0.66 },
            bilge: 1.48,
            strakes: 5,
            over: false,
        },
        Boat::Large => Hull {
            fore: long,
            aft: long * 0.82,
            beam: beam * 0.94,
            depth: 4.3,
            sheer: [1.7, if engine { 0.7 } else { 1.9 }],
            rocker: [1.0, 0.3],
            rake: 0.17,
            transom: 0.68,
            bilge: 1.5,
            strakes: 6,
            over: false,
        },
    };
    let draught = lines.depth * if size == Boat::Small { 0.3 } else { 0.38 };
    // Her bottom, her sides, and a strake of another colour under the rail.
    let below = if engine { [0.36, 0.07, 0.05] } else { TAR };
    let coats: Vec<Coat> = (0..lines.strakes)
        .map(|k| {
            Coat::Paint(if (k as f32) < lines.strakes as f32 * 0.4 {
                below
            } else if k + 1 == lines.strakes {
                trim
            } else {
                hull
            })
        })
        .collect();
    let mut parts = lines.planks(&coats, [-1.0, 0.995]);
    parts.extend(lines.wale(
        1.0,
        0.03 + 0.03 * lines.beam,
        [-1.01, 0.99],
        Coat::Paint(OAK),
    ));
    parts.push(lines.keelson(
        0.05 + 0.03 * lines.beam,
        0.22 * lines.depth,
        Coat::Paint(OAK),
    ));
    parts.extend(lines.board(
        0.05 * lines.depth + 0.03,
        &[Coat::Paint(hull), Coat::Paint(trim)],
    ));
    // Her floor, or her deck.
    let deck = lines.depth * if size == Boat::Small { 0.46 } else { 0.86 };
    let planks = timber(PINE);
    parts.push(firm(cushion(
        [lines.fore * 0.84, 0.10 * lines.depth, lines.beam * 0.88],
        [0.35, 0.9],
        [6, 20],
        [0.02 * lines.fore, deck - 0.08 * lines.depth, 0.0],
        planks,
    )));
    let mut w = Wrought::new();
    let oak = Coat::Paint(OAK);
    match (size, engine) {
        (Boat::Small, _) => {
            for x in [-1.5, -0.1, 1.2] {
                w.block(oak, [0.28, 0.06, 1.5], [x, 0.74, 0.0]);
            }
            for z in [-0.42, 0.42] {
                let paddle = Coat::Paint(PINE);
                w.bar(paddle, [-1.7, 0.80, z], [1.3, 0.84, z], 0.05);
                w.block(paddle, [0.7, 0.03, 0.17], [1.6, 0.85, z]);
            }
        }
        (Boat::Middle, true) => {
            let white = Coat::Paint(WHITE);
            let glass = Coat::Paint([0.05, 0.09, 0.11]);
            w.block(white, [3.0, 1.0, 2.3], [-0.2, deck + 0.5, 0.0]);
            w.block(glass, [2.7, 0.7, 2.14], [-0.35, deck + 1.35, 0.0]);
            w.block(
                Coat::Paint(trim),
                [3.3, 0.16, 2.6],
                [-0.35, deck + 1.78, 0.0],
            );
            w.bar(
                Coat::Iron,
                [-1.4, deck + 1.8, 0.0],
                [-1.7, deck + 4.4, 0.0],
                0.08,
            );
            w.block(oak, [1.3, 0.5, 1.2], [-3.4, deck + 0.25, 0.0]);
        }
        (Boat::Large, true) => freight(&mut w, look, deck, colour),
        (Boat::Middle, false) => {
            w.block(oak, [2.3, 0.55, 1.9], [-2.4, deck + 0.28, 0.0]);
            w.block(Coat::Paint(trim), [2.5, 0.1, 2.1], [-2.4, deck + 0.6, 0.0]);
            mast(&mut w, rig, [0.7, deck, 0.0], 9.2, cloth, under_sail);
        }
        (Boat::Large, false) => {
            // A house aft with lit windows, a hatch, and two or three masts.
            w.block(Coat::Paint(hull), [4.6, 1.9, 5.0], [-7.2, deck + 1.1, 0.0]);
            w.block(oak, [5.0, 0.18, 5.4], [-7.2, deck + 2.1, 0.0]);
            w.block(oak, [2.6, 0.5, 2.2], [-0.4, deck + 0.35, 0.0]);
            let bow = lines.skin(1.0, 1.0, 1.0);
            w.rod(
                oak,
                [bow[0] - 2.0, bow[1] - 0.6, 0.0],
                [bow[0] + 4.6, bow[1] + 1.5, 0.0],
                0.17,
                0.5,
            );
            for (x, high) in [(5.2, 15.5), (-1.6, 18.5), (-8.0, 12.5)] {
                mast(&mut w, rig, [x, deck, 0.0], high, cloth, under_sail);
            }
            let rope = Coat::Paint([0.24, 0.19, 0.13]);
            w.bar(
                rope,
                [bow[0] + 4.4, bow[1] + 1.4, 0.0],
                [5.2, deck + 15.0, 0.0],
                0.05,
            );
            w.bar(
                rope,
                [5.2, deck + 15.2, 0.0],
                [-1.6, deck + 18.0, 0.0],
                0.05,
            );
            w.bar(
                rope,
                [-1.6, deck + 18.0, 0.0],
                [-8.0, deck + 12.2, 0.0],
                0.05,
            );
            for (x, high) in [(5.2, 12.0), (-1.6, 14.5)] {
                for z in [-1.0, 1.0] {
                    for lean in [-1.2, 0.4] {
                        let foot = [x + lean, deck + 0.7, z * lines.beam * 0.92];
                        w.bar(rope, foot, [x, deck + high, 0.0], 0.06);
                    }
                }
            }
        }
    }
    parts.push(w.here());
    let mut parts = moved(parts, [0.0, -draught, 0.0]);
    let at = parts.len() - 2;
    let root = parts.remove(at);
    // The deck carries the rest: level, unscaled.
    nest(root, bind_walls(parts))
}

/// A mast at `foot`, `high` metres, and its sail: set, or stowed.
fn mast(
    w: &mut Wrought<Coat>,
    rig: Sail,
    foot: [f32; 3],
    high: f32,
    cloth: [f32; 3],
    under_sail: bool,
) {
    let [x, y, _] = foot;
    let oak = Coat::Paint(OAK);
    let cloth = Coat::Cloth(cloth);
    w.rod(
        oak,
        [x, y - 0.6, 0.0],
        [x, y + high, 0.0],
        0.010 * high + 0.03,
        0.45,
    );
    match rig {
        Sail::Square => {
            // One yard on a small mast, two on a tall one.
            let sails: &[(f32, f32, f32)] = if high > 11.0 {
                &[(0.60, 0.36, 0.13), (0.92, 0.27, 0.64)]
            } else {
                &[(0.88, 0.36, 0.26)]
            };
            for &(top, half, low) in sails {
                let (top, low, half) = (y + high * top, y + high * low, half * high);
                w.rod(
                    oak,
                    [x + 0.16, top, -half],
                    [x + 0.16, top, half],
                    0.10,
                    0.0,
                );
                if under_sail {
                    bellied(w, cloth, x + 0.24, [top, low], half * 0.94);
                } else {
                    w.block(cloth, [0.42, 0.42, half * 1.8], [x + 0.2, top - 0.18, 0.0]);
                }
            }
        }
        Sail::Junk => {
            let (aft, top) = (high * 0.42, y + high * 0.95);
            let tack = y + high * 0.16;
            let lean = high * 0.10;
            if under_sail {
                let outline = [
                    [x + lean, tack],
                    [x + lean * 0.8, top - high * 0.14],
                    [x - aft * 0.35, top],
                    [x - aft * 0.95, top - high * 0.22],
                    [x - aft, tack + high * 0.02],
                ];
                w.sheet(cloth, &outline, 0.10);
            }
            // Its battens, one over the other, or all in a bundle below.
            for k in 0..5 {
                let t = k as f32 / 4.0;
                let low = if under_sail {
                    tack + (top - high * 0.2 - tack) * t
                } else {
                    tack + 0.14 * k as f32
                };
                let up = if under_sail { 0.06 * high * t } else { 0.0 };
                w.bar(oak, [x + lean, low, 0.12], [x - aft, low + up, 0.12], 0.07);
            }
        }
        _ => {
            let boom = high * 0.46;
            let low = y + high * 0.13;
            w.rod(oak, [x, low, 0.0], [x - boom, low + 0.15, 0.0], 0.075, 0.3);
            let stay = [x + high * 0.42, y + 0.4];
            if under_sail {
                w.sheet(
                    cloth,
                    &[
                        [x - 0.12, low + 0.12],
                        [x - 0.12, y + high * 0.95],
                        [x - boom, low + 0.28],
                    ],
                    0.0,
                );
                w.sheet(
                    cloth,
                    &[stay, [x + 0.25, y + high * 0.78], [x + 0.5, y + 0.7]],
                    0.0,
                );
            } else {
                w.block(
                    cloth,
                    [boom * 0.94, 0.30, 0.26],
                    [x - boom * 0.52, low + 0.28, 0.0],
                );
            }
            let rope = Coat::Paint([0.30, 0.25, 0.18]);
            w.bar(
                rope,
                [stay[0], stay[1], 0.0],
                [x, y + high * 0.9, 0.0],
                0.03,
            );
        }
    }
}

/// A square sail full of wind: three cloths, one over the other, from `top`
/// to `low` before the mast at `x`, `half` to either side.
fn bellied(w: &mut Wrought<Coat>, cloth: Coat, x: f32, [top, low]: [f32; 2], half: f32) {
    let out = [0.0, 0.16, 0.13, 0.02].map(|share| x + share * (top - low));
    let up = [0.0, 0.34, 0.68, 1.0].map(|share| top + (low - top) * share);
    let wide = [1.0, 1.02, 1.05, 1.08].map(|share| share * half);
    for k in 0..3 {
        let (dx, dy) = (out[k] - out[k + 1], up[k] - up[k + 1]);
        let long = (dx * dx + dy * dy).sqrt();
        let (a, b) = (wide[k + 1], wide[k]);
        let turn = quat_mul(quat_z(-libm::atan2f(dx, dy)), quat_y(FRAC_PI_2));
        w.sheet_turned(
            cloth,
            &[[-a, 0.0], [a, 0.0], [b, long], [-b, long]],
            [out[k + 1], up[k + 1], 0.0],
            turn,
        );
    }
}

/// What a freighter carries: her house aft, a funnel, boxes on her deck.
fn freight(w: &mut Wrought<Coat>, look: &Look, deck: f32, colour: usize) {
    let white = Coat::Paint(WHITE.map(|c| c * 0.95));
    let glass = Coat::Paint([0.05, 0.09, 0.11]);
    let of = |k: usize| Coat::Paint(look.hulls[(colour + k) % 3]);
    w.block(white, [4.6, 3.0, 5.2], [-7.0, deck + 1.6, 0.0]);
    w.block(white, [3.4, 2.0, 4.4], [-7.2, deck + 4.1, 0.0]);
    w.block(glass, [3.48, 0.8, 4.48], [-7.2, deck + 4.35, 0.0]);
    w.block(of(1), [4.0, 0.2, 5.4], [-7.2, deck + 5.2, 0.0]);
    w.drum(of(2), [0.8, 3.0], [-8.6, deck + 6.4, 0.0], id_quat(), 0.1);
    w.bar(
        Coat::Iron,
        [-6.2, deck + 5.2, 0.0],
        [-6.2, deck + 9.0, 0.0],
        0.16,
    );
    for (k, x) in [-2.4_f32, 1.0, 4.4].into_iter().enumerate() {
        w.block(of(k), [3.1, 1.5, 2.3], [x, deck + 0.9, -1.25]);
        w.block(of(k + 1), [3.1, 1.5, 2.3], [x, deck + 0.9, 1.25]);
        if k != 1 {
            w.block(of(k + 2), [3.1, 1.5, 2.3], [x, deck + 2.42, 0.3]);
        }
    }
    w.bar(Coat::Iron, [7.6, deck, 0.0], [7.6, deck + 6.0, 0.0], 0.2);
    w.bar(
        Coat::Iron,
        [7.6, deck + 5.6, 0.0],
        [2.6, deck + 7.4, 0.0],
        0.12,
    );
}

/// A smooth hull a hand over the water, light under it.
fn skimmer(look: &Look, size: Boat, colour: usize) -> Generator {
    let [long, beam] = size.half();
    let high = 0.30 * beam + 0.3;
    let shell = SovereignMaterialSettings {
        roughness: Fp(0.28),
        metallic: Fp(0.35),
        ..paint(look.hulls[colour % 3])
    };
    let rise = high + 0.35;
    let root = firm(cushion(
        [long, high, beam],
        [0.7, 1.0],
        [10, 24],
        [0.0, rise, 0.0],
        shell.clone(),
    ));
    let mut parts = vec![
        cushion(
            [long * 0.8, 0.10, beam * 0.8],
            [1.0, 1.0],
            [6, 20],
            [0.0, rise - high * 0.96, 0.0],
            lamp(look.light, 3.0),
        ),
        boss(
            [long * 0.34, high * 0.8, beam * 0.6],
            [8, 18],
            [long * 0.12, rise + high * 0.72, 0.0],
            SovereignMaterialSettings {
                roughness: Fp(0.1),
                ..paint([0.03, 0.05, 0.08])
            },
        ),
    ];
    if size != Boat::Small {
        for z in [-1.0, 1.0] {
            parts.push(cushion(
                [long * 0.42, high * 0.34, 0.16 * beam],
                [0.8, 1.0],
                [8, 16],
                [-long * 0.42, rise + high * 0.35, z * beam * 0.98],
                shell.clone(),
            ));
        }
        parts.push(slab(
            [long * 0.26, high * 1.7, 0.12],
            [-long * 0.66, rise + high * 1.35, 0.0],
            shell,
        ));
    }
    nest(root, parts)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::items::util::assert_sanitize_stable;

    /// Every piece of every theme's waterside is one the sanitiser leaves
    /// alone, and none is so long that a harbour of it fills a record.
    #[test]
    fn every_waterside_is_sound() {
        for theme in ThemeArchetype::ALL {
            let mut all = vec![
                Piece::Quay,
                Piece::Bollard,
                Piece::Lamp,
                Piece::Crane,
                Piece::Beacon,
            ];
            all.extend((0..PIERS.len()).map(Piece::Pier));
            all.extend((0..3).map(Piece::Goods));
            for size in [Boat::Small, Boat::Middle, Boat::Large] {
                all.extend([false, true].map(|under_sail| Piece::Boat {
                    size,
                    colour: 1,
                    under_sail,
                }));
            }
            for what in all {
                let built = piece(theme, what);
                assert_sanitize_stable(&built, "waterside");
                let bytes = serde_json::to_string(&built)
                    .expect("a piece is written")
                    .len();
                assert!(bytes < 24_000, "{theme:?} {what:?}: {bytes} bytes");
            }
        }
    }
}
