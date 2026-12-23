//! God poles - a Nordic prop: a small holy place. Three gods carved from
//! standing trunks: one-eyed Odin in the middle with his spear and his two
//! ravens, Thor with his red beard and his hammer on one side of him, Frey in
//! his pointed cap with a sheaf on the other, on a kerb of white stones with a
//! bowl for the offering.

use std::f32::consts::{FRAC_PI_2, PI};

use crate::catalogue::items::util::{
    attach, boss, carried, cushion, cylinder_tapered, firm, footing_disc, hoop, id_quat, jitter,
    limb, nest, plus, prim, quat_x, quat_y, quat_z, round, thrown, tipped, turns,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::arms::spears;
use super::beasts::bird;
use super::carving::{Braid, Carving};
use super::coats::Coat;
use super::green::grass;

pub struct TotemPole;

impl CatalogueEntry for TotemPole {
    fn slug(&self) -> &'static str {
        "totem_pole"
    }
    fn name(&self) -> &'static str {
        "Totem Pole"
    }
    fn description(&self) -> &'static str {
        "Three carved god poles - one-eyed Odin, red-bearded Thor, Frey in a pointed cap - round an offering bowl."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Prop
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Nordic]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::NORDIC_BAND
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

/// What tells one god from another.
struct God {
    /// Beard and hair, robe, and the belt over it.
    beard: Coat,
    robe: Coat,
    belt: Coat,
    /// How far the beard hangs down, in heads.
    long: f32,
    one_eyed: bool,
}

/// A god's trunk from the ground to the crown, `HIGH` in all, round the
/// origin and facing the front: a robe of tarred pine with carved arms, a
/// long face under a brow, a beard in locks.
const HIGH: f32 = 3.0;
const HEAD: f32 = 2.42;

fn god(god: &God) -> Vec<Generator> {
    let mut parts = Vec::new();
    // The robe's bands: a hem, a belt, and a braid down between them.
    for (up, r, thick, coat) in [
        (0.30, 0.335, 0.035, god.belt),
        (0.40, 0.330, 0.022, Coat::Chalk),
        (1.16, 0.305, 0.040, god.belt),
    ] {
        parts.push(hoop([r, thick], [6, 18], [0.0, up, 0.0], coat));
    }
    parts.extend(
        Braid {
            from: [0.0, 0.46, -0.325],
            to: [0.0, 1.10, -0.305],
            face: [0.0, 0.0, -1.0],
            swing: 0.085,
            cord: 0.026,
            waves: 1.5,
        }
        .of(&[Coat::Yellow, Coat::Chalk]),
    );
    for e in [-1.0, 1.0] {
        // Arms from the shoulder, folded before him.
        parts.push(limb(
            &[
                [e * 0.24, 2.02, 0.0, 0.10],
                [e * 0.36, 1.88, -0.04, 0.115],
                [e * 0.39, 1.62, -0.12, 0.100],
                [e * 0.30, 1.44, -0.27, 0.085],
                [e * 0.12, 1.44, -0.36, 0.070],
            ],
            [10, 3],
            god.robe,
        ));
        parts.push(tipped(
            hoop(
                [0.075, 0.022],
                [6, 12],
                [e * 0.165, 1.44, -0.345],
                Coat::Yellow,
            ),
            quat_z(FRAC_PI_2 - e * 0.25),
        ));
        parts.push(boss(
            [0.085, 0.060, 0.055],
            [6, 10],
            [e * 0.055, 1.44, -0.385],
            Coat::Honey,
        ));
        // Hair down over the shoulder.
        parts.push(limb(
            &[
                [e * 0.17, HEAD + 0.38, -0.05, 0.075],
                [e * 0.275, HEAD + 0.16, -0.06, 0.085],
                [e * 0.29, HEAD - 0.12, -0.09, 0.080],
                [e * 0.25, HEAD - 0.36, -0.16, 0.055],
                [e * 0.28, HEAD - 0.50, -0.20, 0.030],
            ],
            [8, 3],
            god.beard,
        ));
        // The brow's half, and the eye under it.
        parts.push(limb(
            &[
                [e * 0.02, HEAD + 0.13, -0.285, 0.036],
                [e * 0.11, HEAD + 0.185, -0.275, 0.044],
                [e * 0.21, HEAD + 0.12, -0.215, 0.026],
            ],
            [7, 3],
            god.beard,
        ));
        if god.one_eyed && e > 0.0 {
            // The eye he gave for wisdom: a shut lid.
            parts.push(limb(
                &[
                    [0.045, HEAD + 0.055, -0.262, 0.013],
                    [0.105, HEAD + 0.030, -0.262, 0.016],
                    [0.165, HEAD + 0.055, -0.232, 0.013],
                ],
                [6, 3],
                Coat::Black,
            ));
        } else {
            parts.push(boss(
                [0.056, 0.046, 0.030],
                [8, 12],
                [e * 0.105, HEAD + 0.055, -0.240],
                Coat::Chalk,
            ));
            parts.push(boss(
                [0.024, 0.028, 0.018],
                [6, 10],
                [e * 0.103, HEAD + 0.052, -0.262],
                Coat::Black,
            ));
        }
        // The moustache, rolled at its end.
        parts.push(limb(
            &[
                [e * 0.015, HEAD - 0.085, -0.300, 0.036],
                [e * 0.10, HEAD - 0.115, -0.290, 0.040],
                [e * 0.19, HEAD - 0.100, -0.245, 0.030],
                [e * 0.235, HEAD - 0.040, -0.215, 0.020],
            ],
            [7, 3],
            god.beard,
        ));
    }
    // The hair behind, plaited down his back, and shoulders under it.
    parts.push(cushion(
        [0.245, 0.30, 0.20],
        [0.8, 0.9],
        [8, 16],
        [0.0, HEAD - 0.01, 0.06],
        god.beard,
    ));
    parts.extend(
        Braid {
            from: [0.0, HEAD - 0.12, 0.28],
            to: [0.0, 1.30, 0.325],
            face: [0.0, 0.0, 1.0],
            swing: 0.055,
            cord: 0.048,
            waves: 2.5,
        }
        .of(&[god.beard, god.beard, god.beard]),
    );
    parts.push(cushion(
        [0.345, 0.16, 0.29],
        [0.9, 0.9],
        [8, 18],
        [0.0, 2.04, 0.0],
        god.robe,
    ));
    // Face, nose, mouth.
    parts.push(cushion(
        [0.215, 0.31, 0.225],
        [0.85, 0.85],
        [10, 18],
        [0.0, HEAD + 0.02, -0.045],
        Coat::Honey,
    ));
    parts.push(limb(
        &[
            [0.0, HEAD + 0.14, -0.262, 0.026],
            [0.0, HEAD + 0.04, -0.295, 0.034],
            [0.0, HEAD - 0.045, -0.320, 0.046],
        ],
        [8, 3],
        Coat::Honey,
    ));
    parts.push(boss(
        [0.055, 0.018, 0.02],
        [6, 10],
        [0.0, HEAD - 0.165, -0.262],
        Coat::Red,
    ));
    // The beard: a middle lock and two beside it.
    for (x, share, thick) in [
        (0.0, 1.0, 0.105),
        (-0.105, 0.78, 0.080),
        (0.105, 0.78, 0.080),
    ] {
        let down = god.long * share;
        parts.push(limb(
            &[
                [x * 1.1, HEAD - 0.19, -0.19, thick * 0.9],
                [x * 1.2, HEAD - 0.19 - down * 0.4, -0.285, thick],
                [
                    x * 1.0 + 0.02,
                    HEAD - 0.19 - down * 0.75,
                    -0.325,
                    thick * 0.66,
                ],
                [x * 0.8 - 0.01, HEAD - 0.19 - down, -0.335, 0.015],
            ],
            [8, 3],
            god.beard,
        ));
    }
    parts
}

/// His trunk, solid: what all else is carved on.
fn trunk(foot: [f32; 3], turn: f32, size: f32, robe: Coat) -> Generator {
    let part = firm(prim(
        cylinder_tapered(0.34, HIGH - 0.55, 18, 0.18, robe.into()),
        [0.0, (HIGH - 0.55) / 2.0 - 0.12, 0.0],
        id_quat(),
    ));
    carried(vec![part], foot, quat_y(turn), size).remove(0)
}

/// Thor's hammer, short in the haft, its head down before him.
fn hammer() -> Vec<Generator> {
    let mut c = Carving::new();
    let (y, z) = (1.44, -0.47);
    c.rod(Coat::Tarred, [0.0, y - 0.42, z], [0.0, y + 0.30, z], 0.032);
    for up in [0.02, 0.10, 0.18] {
        c.rod(
            Coat::Yellow,
            [0.0, y + up, z],
            [0.0, y + up + 0.03, z],
            0.038,
        );
    }
    c.bar(
        Coat::Steel,
        [-0.17, y - 0.50, z],
        [0.17, y - 0.50, z],
        [0.20, 0.20],
    );
    for e in [-1.0, 1.0] {
        c.stroke(
            Coat::Steel,
            [e * 0.17, y - 0.50, z],
            [e * 0.30, y - 0.50, z],
            [0.24, 0.24],
            0.35,
        );
        c.bar(
            Coat::Yellow,
            [e * 0.16, y - 0.50, z],
            [e * 0.19, y - 0.50, z],
            [0.23, 0.23],
        );
    }
    vec![c.at([0.0; 3], id_quat())]
}

/// Frey's cap and the sheaf in his arms.
fn harvest() -> Vec<Generator> {
    let mut parts = vec![
        limb(
            &[
                [0.0, HEAD + 0.24, -0.01, 0.245],
                [0.0, HEAD + 0.44, 0.0, 0.185],
                [0.02, HEAD + 0.66, 0.02, 0.105],
                [0.08, HEAD + 0.82, 0.03, 0.055],
                [0.17, HEAD + 0.84, 0.03, 0.040],
            ],
            [14, 4],
            Coat::Madder,
        ),
        boss([0.055; 3], [6, 10], [0.20, HEAD + 0.82, 0.03], Coat::Gilt),
        hoop(
            [0.235, 0.035],
            [6, 18],
            [0.0, HEAD + 0.24, -0.01],
            Coat::Fleece,
        ),
    ];
    let mut c = Carving::new();
    for i in 0..15 {
        let a = 0.34 * jitter(i, 5) + 0.05;
        let z = -0.45 - 0.05 * jitter(i, 6);
        let point = |t: f32| {
            [
                a.sin() * t + 0.04,
                1.44 + a.cos() * t,
                z - 0.10 * t.max(0.0),
            ]
        };
        c.bar(Coat::Yellow, point(-0.42), point(0.42), [0.016, 0.016]);
        c.stroke(Coat::Gilt, point(0.40), point(0.60), [0.052, 0.040], 0.85);
    }
    c.bar(
        Coat::Red,
        [-0.10, 1.40, -0.46],
        [0.18, 1.40, -0.46],
        [0.06, 0.17],
    );
    parts.push(c.at([0.0; 3], id_quat()));
    parts
}

fn build_tree() -> Generator {
    const ODIN: f32 = 1.30;
    let odin = God {
        beard: Coat::Chalk,
        robe: Coat::DarkKnots,
        belt: Coat::Yellow,
        long: 0.80,
        one_eyed: true,
    };
    let thor = God {
        beard: Coat::Red,
        robe: Coat::TarStaves(0.13),
        belt: Coat::Blue,
        long: 0.62,
        one_eyed: false,
    };
    let frey = God {
        beard: Coat::Yellow,
        robe: Coat::Knots,
        belt: Coat::Red,
        long: 0.34,
        one_eyed: false,
    };
    // The mound they stand on, kerbed with stones.
    let mound = firm(prim(
        cylinder_tapered(1.48, 0.30, 28, 0.10, Coat::Turf.into()),
        [0.0, 0.07, 0.0],
        id_quat(),
    ));
    let up = 0.20;
    let mut parts = Vec::new();
    for (i, turn) in turns(15) {
        let mut stone = cushion(
            [0.26, 0.17 + 0.03 * jitter(i, 1), 0.19],
            [0.7; 2],
            [7, 10],
            round(turn, 1.44, 0.12),
            if i % 3 == 0 {
                Coat::Chalk
            } else {
                Coat::Granite
            },
        );
        stone.transform.rotation = quat_y(FRAC_PI_2 - turn + 0.2 * jitter(i, 2));
        parts.push(stone);
    }
    // Odin: a broad hat, his spear, a raven on each side.
    let at = [0.0, up, 0.42];
    parts.push(trunk(at, 0.0, ODIN, odin.robe));
    let mut figure = god(&odin);
    let hat = [
        (0.0, 0.0),
        (0.30, 0.02),
        (0.44, -0.03),
        (0.46, 0.0),
        (0.30, 0.07),
        (0.21, 0.12),
        (0.17, 0.30),
        (0.09, 0.44),
        (0.0, 0.47),
    ];
    figure.push(tipped(
        thrown(&hat, 22, [0.0, HEAD + 0.27, -0.03], Coat::Woad),
        quat_x(0.10),
    ));
    figure.push(tipped(
        hoop(
            [0.224, 0.030],
            [6, 18],
            [0.0, HEAD + 0.385, -0.03],
            Coat::Yellow,
        ),
        quat_x(0.10),
    ));
    figure.extend(bird([-0.36, 2.02, -0.02], -PI * 0.62, 0.62, false));
    figure.extend(bird([0.36, 2.02, -0.02], -PI * 0.38, 0.62, false));
    figure.push(spears(&[([-0.56, 0.02, -0.24], [-0.53, 3.05, -0.10])]));
    parts.extend(carried(figure, at, id_quat(), ODIN));
    // Thor on his right hand, Frey on his left, each turned a little in.
    for (x, turn, who, more) in [
        (1.02, 0.24, &thor, hammer()),
        (-1.02, -0.24, &frey, harvest()),
    ] {
        let at = [x, up, -0.05];
        parts.push(trunk(at, turn, 1.0, who.robe));
        let mut figure = god(who);
        figure.extend(more);
        if x > 0.0 {
            // An iron cap with a rib over it.
            figure.push(boss(
                [0.235, 0.27, 0.245],
                [8, 18],
                [0.0, HEAD + 0.22, -0.02],
                Coat::Iron,
            ));
            figure.push(tipped(
                hoop(
                    [0.245, 0.030],
                    [6, 18],
                    [0.0, HEAD + 0.22, -0.02],
                    Coat::Gilt,
                ),
                quat_x(0.0),
            ));
            figure.push(limb(
                &[
                    [0.0, HEAD + 0.22, -0.268, 0.026],
                    [0.0, HEAD + 0.42, -0.19, 0.026],
                    [0.0, HEAD + 0.495, -0.02, 0.028],
                    [0.0, HEAD + 0.42, 0.15, 0.026],
                ],
                [6, 4],
                Coat::Gilt,
            ));
        }
        parts.extend(carried(figure, at, quat_y(turn), 1.0));
    }
    // The offering: a stone with a bowl of apples before them.
    parts.push(firm(cushion(
        [0.40, 0.25, 0.27],
        [0.4, 0.6],
        [8, 16],
        [0.0, 0.32, -0.98],
        Coat::Granite,
    )));
    let bowl = [
        (0.0, 0.0),
        (0.12, 0.0),
        (0.23, 0.08),
        (0.26, 0.16),
        (0.235, 0.16),
        (0.17, 0.08),
        (0.0, 0.05),
    ];
    parts.push(thrown(&bowl, 18, [0.0, 0.555, -0.98], Coat::Honey));
    for (i, turn) in turns(5) {
        let at = plus([0.0, 0.70, -0.98], round(turn, 0.115, 0.0));
        parts.push(boss(
            [0.068, 0.062, 0.068],
            [6, 10],
            at,
            [Coat::Red, Coat::Yellow][i % 2],
        ));
    }
    let tufts: Vec<_> = turns(14)
        .map(|(i, turn)| round(turn + 0.2, 1.36 + 0.08 * jitter(i, 9), 0.20))
        .filter(|[x, _, z]| !(*z < -0.6 && x.abs() < 0.6))
        .collect();
    parts.extend(grass(&tufts, 0.24, 2));
    let mut place = nest(mound, parts);
    attach(&mut place, footing_disc(1.5, 1.2));
    place
}
