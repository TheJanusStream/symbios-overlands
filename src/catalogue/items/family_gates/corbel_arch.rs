//! Corbel Arch Gateway - a family gate for Mesoamerica (#1796, redrawn
//! #972), stood beside the theme's own. A painted arch after the one at
//! Labna: a pointed vault that steps in course by course over a wooden beam
//! with a fire on it, a stepped fret on each pier, a thatched house with a
//! gold ancestor at its door in the frieze to either side, and on the roof a
//! pierced comb with the rain god's mask before it.
//!
//! `themes()` stays empty, as `civic_gateway`'s does: the gate reaches the
//! Mesoamerican pool through `kindred_gates`.

use crate::catalogue::items::fx::light::Lamp;
use crate::catalogue::items::mesoamerican::coats::{Coat, straw};
use crate::catalogue::items::mesoamerican::figures::{Crest, rain_god};
use crate::catalogue::items::mesoamerican::masonry::{boss, brazier, cushion, slab, worn};
use crate::catalogue::items::util::{
    attach, cuboid_tapered_xz, firm, footing, id_quat, nest, prim,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::{Fp3, Generator, GeneratorKind};

pub struct CorbelArchGateway;

impl CatalogueEntry for CorbelArchGateway {
    fn slug(&self) -> &'static str {
        "corbel_arch_gateway"
    }
    fn name(&self) -> &'static str {
        "Corbel Arch Gateway"
    }
    fn description(&self) -> &'static str {
        "Painted Maya arch: a fire burns in its stepped vault, between two thatched houses, under the rain god's mask."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Gateway
    }
    fn footprint(&self) -> Footprint {
        super::gate_footprint()
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// Half the opening between the piers' inner faces, and how deep the piers
/// are.
const HALF_OPENING: f32 = 1.30;
const DEPTH: f32 = 1.60;
/// The top of the platform, the underside of the beam that heads the
/// opening, and the springing line, where the vault begins.
const SLAB_TOP: f32 = 0.35;
const BEAM_UNDER: f32 = 3.05;
const SPRING: f32 = 3.37;
/// The vault's courses: how many, how high each is and how far it steps in.
const COURSES: usize = 5;
const COURSE: f32 = 0.34;
const STEP: f32 = 0.245;
/// Where the vault ends, and the top of the cornice over it.
const VAULT_TOP: f32 = SPRING + COURSE * COURSES as f32;
const ROOF: f32 = VAULT_TOP + 1.02;

/// The pier on the side `e`, the fret painted through it from its front to
/// its back, and the moulding round its head.
fn pier(e: f32) -> Vec<Generator> {
    let mut parts = vec![
        firm(worn(
            [1.90, 3.02, DEPTH],
            0.05,
            [e * 2.25, 1.84, 0.0],
            Coat::Lime,
        )),
        firm(worn(
            [1.93, 0.42, DEPTH + 0.14],
            0.05,
            [e * 2.275, 0.55, 0.0],
            Coat::Red,
        )),
        slab(
            [1.56, 0.10, DEPTH + 0.10],
            [e * 2.28, 0.88, 0.0],
            Coat::BluePaint,
        ),
    ];
    // The fret: from where to where each of its bars goes, on X and on Y. A
    // stair of three, and from its top a hook that curls back over it.
    for [near, far, low, high] in [
        [2.76, 3.10, 0.98, 2.90],
        [2.42, 2.76, 0.98, 1.62],
        [2.08, 2.42, 0.98, 1.30],
        [1.60, 2.76, 2.64, 2.90],
        [1.60, 1.86, 2.03, 2.64],
        [1.86, 2.38, 2.03, 2.27],
    ] {
        parts.push(slab(
            [far - near, high - low, DEPTH + 0.12],
            [e * (near + far) / 2.0, (low + high) / 2.0, 0.0],
            Coat::RedPaint,
        ));
    }
    parts.extend([
        firm(worn(
            [2.04, 0.16, DEPTH + 0.26],
            0.04,
            [e * 2.36, SPRING, 0.0],
            Coat::Lime,
        )),
        slab(
            [1.96, 0.14, DEPTH + 0.16],
            [e * 2.34, SPRING + 0.14, 0.0],
            Coat::BluePaint,
        ),
        firm(worn(
            [2.10, 0.16, DEPTH + 0.30],
            0.04,
            [e * 2.33, SPRING + 0.28, 0.0],
            Coat::Lime,
        )),
    ]);
    parts
}

/// The half of the vault on the side `e`: carved courses that step in over
/// one another, each with a nose of lime.
fn half_vault(e: f32) -> Vec<Generator> {
    const OUTER: f32 = 3.18;
    let mut parts = Vec::new();
    for i in 0..COURSES {
        let inner = HALF_OPENING - STEP * (i + 1) as f32;
        let y = SPRING + COURSE * (i as f32 + 0.5);
        let carved = inner + 0.22;
        parts.push(firm(slab(
            [OUTER - carved, COURSE, DEPTH],
            [e * (OUTER + carved) / 2.0, y, 0.0],
            if i == 0 { Coat::Lime } else { Coat::CarvedRed },
        )));
        // Every other nose stands prouder, so no two share a face.
        let proud = 0.10 + 0.02 * (i % 2) as f32;
        parts.push(firm(worn(
            [0.30, COURSE + 0.012, DEPTH + proud],
            0.03,
            [e * (inner + 0.15), y, 0.0],
            Coat::Lime,
        )));
    }
    parts
}

/// The thatched house in the frieze on the side `e`, right through the wall,
/// and the ancestor at its front door.
fn house(e: f32) -> Vec<Generator> {
    let x = e * 2.32;
    let sole = SPRING + 0.38;
    let thatch = cuboid_tapered_xz(
        [1.26, 0.50, DEPTH + 0.72],
        [0.60, 0.22],
        straw([0.60, 0.42, 0.17], 1.1),
    );
    vec![
        firm(slab(
            [0.92, 0.80, DEPTH + 0.22],
            [x, sole + 0.40, 0.0],
            Coat::Lime,
        )),
        slab(
            [0.46, 0.64, DEPTH + 0.26],
            [x, sole + 0.33, 0.0],
            Coat::Dark,
        ),
        firm(prim(thatch, [x, sole + 0.98, 0.0], id_quat())),
        cushion(
            [0.15, 0.19, 0.09],
            [0.8; 2],
            [8, 12],
            [x, sole + 0.20, -0.93],
            Coat::Gold,
        ),
        boss(
            [0.095, 0.10, 0.09],
            [8, 12],
            [x, sole + 0.46, -0.94],
            Coat::Gold,
        ),
    ]
}

/// The capstones that close the vault, and the cornice over them.
fn cornice() -> [Generator; 4] {
    let y = VAULT_TOP;
    [
        firm(worn(
            [4.64, 0.30, DEPTH + 0.04],
            0.03,
            [0.0, y + 0.13, 0.0],
            Coat::Lime,
        )),
        firm(worn(
            [6.55, 0.20, DEPTH + 0.22],
            0.05,
            [0.0, y + 0.36, 0.0],
            Coat::Lime,
        )),
        firm(slab(
            [6.30, 0.36, DEPTH + 0.10],
            [0.0, y + 0.62, 0.0],
            Coat::CarvedBlue,
        )),
        firm(worn(
            [6.75, 0.24, DEPTH + 0.36],
            0.05,
            [0.0, y + 0.90, 0.0],
            Coat::Red,
        )),
    ]
}

/// The pierced comb on the roof, the rain god before it and a fan of
/// feathers over him.
fn comb() -> Vec<Generator> {
    const Z: f32 = 0.12;
    let mut parts: Vec<Generator> = (0..6)
        .map(|i| {
            let x = -2.0 + 0.8 * i as f32;
            firm(worn(
                [0.34, 1.05, 0.42],
                0.04,
                [x, ROOF + 0.50, Z],
                Coat::Red,
            ))
        })
        .collect();
    parts.push(worn(
        [4.75, 0.18, 0.52],
        0.04,
        [0.0, ROOF + 0.62, Z],
        Coat::BluePaint,
    ));
    parts.push(firm(worn(
        [4.95, 0.22, 0.56],
        0.05,
        [0.0, ROOF + 1.10, Z],
        Coat::Lime,
    )));
    for x in [-1.75, -0.6, 0.6, 1.75] {
        parts.push(worn(
            [0.62, 0.34, 0.44],
            0.04,
            [x, ROOF + 1.34, Z],
            Coat::Lime,
        ));
    }
    parts.extend(rain_god([0.0, ROOF + 0.42, -0.62], 1.05));
    parts.push(boss(
        [0.24, 0.24, 0.36],
        [10, 16],
        [0.0, ROOF + 1.22, 0.06],
        Coat::Gold,
    ));
    let fan = Crest {
        at: [0.0, ROOF + 1.12, -0.02],
        hub: 0.20,
        feathers: 9,
        long: 1.15,
        half: 0.14,
        spread: 1.15,
        bend: 0.05,
    };
    parts.extend(fan.of(&[Coat::Green, Coat::Green, Coat::Teal]));
    parts
}

fn build_tree() -> Generator {
    let platform = firm(worn(
        [6.5, SLAB_TOP, 2.8],
        0.06,
        [0.0, SLAB_TOP / 2.0, 0.0],
        Coat::Stone,
    ));
    let mut parts = Vec::new();
    for e in [-1.0, 1.0] {
        parts.extend(pier(e));
        parts.extend(half_vault(e));
        parts.extend(house(e));
        parts.extend(brazier(
            [e * 2.15, SLAB_TOP - 0.01, -1.12],
            0.72,
            Some(Lamp::Flame { over: 1.2 }),
        ));
    }
    parts.extend(cornice());
    parts.extend(comb());
    // The beam that heads the opening, and the fire on it that lights the
    // vault.
    parts.push(firm(worn(
        [2.90, 0.28, 0.70],
        0.05,
        [0.0, BEAM_UNDER + 0.14, 0.0],
        Coat::Timber(0.2),
    )));
    parts.extend(brazier(
        [0.0, BEAM_UNDER + 0.27, 0.0],
        0.62,
        Some(Lamp::Flame { over: 2.4 }),
    ));
    // The walk-in zone under the beam, its edges bedded 4 cm in the piers,
    // the beam and the platform (#1006).
    let high = BEAM_UNDER - SLAB_TOP + 0.08;
    parts.push(prim(
        GeneratorKind::Gateway {
            size: Fp3([2.0 * HALF_OPENING + 0.08, high, 0.5]),
        },
        [0.0, SLAB_TOP - 0.04 + high / 2.0, 0.0],
        id_quat(),
    ));
    let mut gate = nest(platform, parts);
    attach(&mut gate, footing(6.4, 2.7, [0.0, 0.0], 3.5));
    gate
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_is_a_family_gate() {
        super::super::assert_family_gate(&CorbelArchGateway);
    }
}
