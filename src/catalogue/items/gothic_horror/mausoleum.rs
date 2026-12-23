//! Mausoleum - a chapel for one family. Bronze doors stand ajar on candles
//! nobody has seen anyone light; over them, on the porch, a hooded mourner
//! with great wings bows over an hourglass.

use std::f32::consts::{FRAC_PI_2, PI};

use crate::catalogue::items::fx::light::Lamp;
use crate::catalogue::items::util::{
    attach, battered, firm, footing, id_quat, nest, quat_y, quat_z, thrown, worn,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::coats::Coat;
use super::fx;
use super::haunts::{candle, ivy, mourner, rose};
use super::stonework::{
    Portal, Window, arcade, buttress, cresting, door_of, face, pinnacle, rakes, rose_window,
};
use super::tracery::{Arch, P, Tracery, moved, ring};

/// The floor inside, half the chapel's width, its front and its back.
const FLOOR: f32 = 0.62;
const H: f32 = 1.95;
const FRONT: f32 = -1.35;
const BACK: f32 = 2.10;
/// Where its walls end and its roof does; the top of the porch.
const EAVES: f32 = 3.70;
const RIDGE: f32 = 6.70;
const PORCH: f32 = 3.62;

pub struct Mausoleum;

impl CatalogueEntry for Mausoleum {
    fn slug(&self) -> &'static str {
        "mausoleum"
    }
    fn name(&self) -> &'static str {
        "Mausoleum"
    }
    fn description(&self) -> &'static str {
        "Family tomb with bronze doors ajar on candlelight; a hooded, winged mourner holds an hourglass over them."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    /// Leads a settlement of its theme as its landmark (#1783).
    fn leads(&self) -> bool {
        true
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::GothicHorror]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::GOTHIC_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 5.0,
            min_spawn_dist: 36.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The outline of an end wall.
fn gable() -> [P; 5] {
    [
        [-H, FLOOR],
        [H, FLOOR],
        [H, EAVES],
        [0.0, RIDGE],
        [-H, EAVES],
    ]
}

/// The front: the portal, its doors ajar, the porch before it.
fn front() -> Generator {
    let mut t = Tracery::new();
    let portal = Portal {
        arch: Arch {
            half: 0.92,
            spring: 1.55,
            sharp: 1.0,
        },
        steps: 2,
        inward: 0.12,
        back: 0.16,
    };
    let (mouth, deep) = portal.mouth();
    let sill = [0.0, FLOOR];
    t.pierced(
        Coat::Stone,
        &gable(),
        &[moved(&portal.arch.opening(0.012, 6), sill)],
        0.0,
    );
    t.add(portal.orders(), [0.0, FLOOR, 0.0], id_quat());
    for (e, open) in [(-1.0, 0.35), (1.0, 0.95)] {
        t.add(
            door_of(Coat::Bronze, mouth, -e),
            [e * mouth.half, FLOOR, deep + 0.03],
            quat_y(e * open),
        );
    }
    t.add(rakes(H, EAVES, RIDGE, 0.42, 6), [0.0, 0.0, 0.12], id_quat());
    // The porch: a slab on two clustered pillars, arches between them.
    let mut pillar = Tracery::new();
    pillar.solid(Coat::Stone, [0.26, 2.45, 0.26], [0.0, FLOOR + 1.25, 0.0]);
    for [x, z] in [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]] {
        let [x, z] = [x * 0.14, z * 0.14];
        pillar.strut(
            Coat::Trim,
            [x, FLOOR + 0.2, z],
            [x, PORCH - 0.75, z],
            [0.12, 0.12],
            0.785,
            0.0,
        );
    }
    pillar.block(Coat::Trim, [0.54, 0.24, 0.54], [0.0, FLOOR + 0.12, 0.0]);
    pillar.spike(
        Coat::Trim,
        [0.62, 0.34, 0.62],
        [0.0, PORCH - 0.45, 0.0],
        quat_z(PI),
        0.4,
    );
    let pillar = t.motif(pillar);
    for e in [-1.0, 1.0] {
        t.set(pillar, [e * 1.24, 0.0, -0.86], id_quat());
    }
    t.solid(Coat::Stone, [3.06, 0.30, 1.30], [0.0, PORCH - 0.31, -0.64]);
    t.block(Coat::Trim, [3.26, 0.14, 1.42], [0.0, PORCH - 0.07, -0.66]);
    t.add(arcade(2.96, 7, 0.34), [0.0, PORCH - 0.78, -1.10], id_quat());
    for e in [-1.0, 1.0] {
        t.add(
            arcade(0.9, 2, 0.34),
            [e * 1.42, PORCH - 0.78, -0.62],
            quat_y(-e * FRAC_PI_2),
        );
        t.add(
            pinnacle(0.30, 1.7),
            [e * 1.40, PORCH - 0.02, -1.10],
            id_quat(),
        );
    }
    // The stone the mourner stands on.
    t.spike(
        Coat::Trim,
        [1.25, 0.34, 0.95],
        [0.0, PORCH - 0.02, -0.62],
        id_quat(),
        0.25,
    );
    t.at([0.0, 0.0, FRONT])
}

/// The two flanks, the back with its rose, the roof.
fn body() -> Generator {
    let mut t = Tracery::new();
    let long = BACK - FRONT;
    let mid = (BACK + FRONT) / 2.0;
    let window = Window {
        arch: Arch {
            half: 0.42,
            spring: 2.55,
            sharp: 1.15,
        },
        sill: 1.35,
        lights: 2,
        deep: 0.16,
        glass: Some([Coat::Cobalt, Coat::Amber]),
    };
    let half = long / 2.0;
    let mut flank = face(
        half,
        [FLOOR, EAVES],
        &[(-half * 0.5, window), (half * 0.5, window)],
    );
    flank.block(Coat::Trim, [long, 0.16, 0.30], [0.0, EAVES - 0.02, -0.02]);
    flank.block(Coat::Trim, [long, 0.12, 0.14], [0.0, 1.16, 0.0]);
    let flank = t.motif(flank);
    let mut pier = Tracery::new();
    pier.add(buttress(0.36, 3.3, &[0.55, 0.36]), [0.0; 3], id_quat());
    let pier = t.motif(pier);
    let tip = t.motif(pinnacle(0.34, 1.9));
    for e in [-1.0, 1.0] {
        let turn = quat_y(-e * FRAC_PI_2);
        t.set(flank, [e * H, 0.0, mid], turn);
        for z in [FRONT + 0.20, mid, BACK - 0.20] {
            t.set(pier, [e * (H - 0.02), 0.0, z], turn);
            t.set(tip, [e * (H + 0.18), 3.16, z], id_quat());
        }
        let run = [H + 0.12, RIDGE - EAVES + 0.12];
        t.solid_turned(
            Coat::Slate,
            [
                0.15 + 0.004 * e,
                run[0].hypot(run[1]),
                long - 0.10 + 0.004 * e,
            ],
            [e * run[0] / 2.0, (RIDGE + EAVES) / 2.0 - 0.06, mid],
            quat_z(e * run[0].atan2(run[1])),
        );
    }
    t.add(
        cresting(long - 0.5, 0.42),
        [0.0, RIDGE + 0.02, mid + 0.1],
        quat_y(FRAC_PI_2),
    );
    let mut back = Tracery::new();
    const R: f32 = 0.95;
    let eye = [0.0, 3.55];
    back.pierced(Coat::Stone, &gable(), &[ring(eye, R, 24)], 0.0);
    back.reveal(Coat::Stone, &ring(eye, R, 24), [0.0, 0.26], true);
    back.add(rose_window(R, 0.24), [eye[0], eye[1], 0.0], id_quat());
    back.add(rakes(H, EAVES, RIDGE, 0.42, 6), [0.0, 0.0, 0.12], id_quat());
    t.add(back, [0.0, 0.0, BACK], quat_y(PI));
    // What is inside: dark behind the glass, a lobby behind the doors.
    t.solid(
        Coat::Dark,
        [2.0 * H - 0.6, 3.6, 2.0],
        [0.0, FLOOR + 1.6, 0.72],
    );
    for e in [-1.0, 1.0] {
        t.solid(
            Coat::Dark,
            [0.86, 3.0, 0.85],
            [e * 1.40, FLOOR + 1.4, FRONT + 0.84],
        );
    }
    t.at([0.0; 3])
}

fn build_tree() -> Generator {
    let base = firm(battered(
        [5.4, 1.10, 5.2],
        [0.0, -0.48, 0.0],
        [0.03; 2],
        0.08,
        Coat::Rubble,
    ));
    let mut parts = vec![
        front(),
        body(),
        firm(worn(
            [4.9, 0.10, 4.7],
            0.02,
            [0.0, FLOOR - 0.03, 0.02],
            Coat::Flags,
        )),
        firm(worn(
            [2.9, 0.56, 1.2],
            0.04,
            [0.0, 0.12, -2.75],
            Coat::Flags,
        )),
        firm(worn([3.3, 0.40, 1.2], 0.04, [0.0, 0.0, -3.10], Coat::Flags)),
    ];
    parts.extend(mourner([0.0, PORCH + 0.31, FRONT - 0.60], 0.0, 1.25, 1.45));
    // The candles inside, on two steps.
    parts.push(firm(worn(
        [1.0, 0.22, 0.34],
        0.02,
        [0.0, FLOOR + 0.12, -0.46],
        Coat::Trim,
    )));
    for (i, (x, h)) in [
        (0.02, 0.34),
        (-0.26, 0.20),
        (0.27, 0.25),
        (-0.42, 0.13),
        (0.43, 0.15),
    ]
    .into_iter()
    .enumerate()
    {
        let lamp = (i == 0).then_some(Lamp::Flame { over: 1.0 });
        let z = -0.47 + 0.05 * (i % 2) as f32;
        parts.extend(candle([x, FLOOR + 0.22, z], h, lamp));
    }
    // An urn at either side of the steps, ivy and roses on the left.
    let urn = [
        (0.0, 0.0),
        (0.20, 0.0),
        (0.20, 0.07),
        (0.09, 0.13),
        (0.11, 0.22),
        (0.26, 0.42),
        (0.30, 0.62),
        (0.21, 0.76),
        (0.25, 0.84),
        (0.10, 0.93),
        (0.05, 1.05),
        (0.0, 1.10),
    ];
    for e in [-1.0, 1.0] {
        let x = e * 2.05;
        parts.push(firm(worn(
            [0.62, 1.05, 0.62],
            0.04,
            [x, 0.42, -2.55],
            Coat::Lichened,
        )));
        parts.push(firm(thrown(&urn, 16, [x, 0.94, -2.55], Coat::Carved)));
    }
    let climb: [&[P]; 3] = [
        &[
            [-1.75, 0.5],
            [-1.55, 1.5],
            [-1.80, 2.4],
            [-1.55, 3.2],
            [-1.20, 4.1],
        ],
        &[[-1.60, 1.2], [-1.25, 1.9], [-1.15, 2.6]],
        &[[-1.55, 3.3], [-1.70, 4.0]],
    ];
    let mut wall = ivy(&climb, 0.17, 0.17, 5.0);
    let bloom = wall.motif(rose(Coat::Rose, 0.10));
    for [x, y] in [
        [-1.50, 1.25],
        [-1.80, 2.0],
        [-1.24, 2.25],
        [-1.62, 2.9],
        [-1.40, 3.7],
    ] {
        wall.set(bloom, [x, y, -0.10], id_quat());
    }
    parts.push(wall.at([0.0, 0.0, FRONT - 0.03]));
    let mut tomb = nest(base, parts);
    attach(&mut tomb, footing(5.3, 5.1, [0.0, 0.0], 5.0));
    attach(&mut tomb, fx::ground_mist([0.0, 0.3, -2.0], 0x60F0_3A05));
    tomb
}
