//! Cathedral - the Gothic Horror landmark, the lit hero of the parish. A west
//! front with a great rose over a deep stepped portal, between two unequal
//! towers: one carries its spire, the other was never finished, or fell.
//! Behind it a tall narrow nave on flying buttresses, and round its east end
//! a ring of chapels, each under its own little spire. After dusk every
//! window burns ruby, cobalt and amber.

use std::f32::consts::{FRAC_PI_2, PI};

use crate::catalogue::items::fx::light::Lamp;
use crate::catalogue::items::util::{
    attach, cut_round, drum, firm, footing, footing_disc, id_quat, nest, quat_mul, quat_x, quat_y,
    quat_z, tipped, turned, worn,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::{Fp4, Generator};
use crate::seeded_defaults::ThemeArchetype;

use super::coats::Coat;
use super::fx;
use super::haunts::{ivy, lantern_cage, lantern_glass, raven};
use super::stonework::{
    Portal, Window, arcade, buttress, cresting, door_leaf, face, finial, flyer, parapet, pinnacle,
    rakes, rose_window, spire,
};
use super::tracery::{Arch, P, Tracery, foil, moved, ring};

/// The floor inside, and the top of the plinth.
const FLOOR: f32 = 0.60;
/// Half the nave's width and half the building's with its aisles.
const NAVE: f32 = 3.1;
const AISLE: f32 = 4.9;
/// The heads of the aisles' and the nave's walls, and the ridge.
const LOW: f32 = 5.2;
const EAVES: f32 = 9.8;
const RIDGE: f32 = 14.8;
/// The west front's face, and half its width between the towers.
const WEST: f32 = -7.3;
const FRONT: f32 = 2.35;
/// A tower's side, its middle on X and on Z.
const TOWER: f32 = 3.2;
const TOWER_AT: [f32; 2] = [3.95, -6.35];
/// The bays of the nave: how many, how long, and where the first begins.
const BAYS: usize = 4;
const BAY: f32 = 2.4;
const FIRST: f32 = -4.7;
/// Where the apse is struck from.
const APSE: f32 = FIRST + BAY * BAYS as f32;

pub struct Cathedral;

impl CatalogueEntry for Cathedral {
    fn slug(&self) -> &'static str {
        "cathedral"
    }
    fn name(&self) -> &'static str {
        "Cathedral"
    }
    fn description(&self) -> &'static str {
        "Tall limestone cathedral: a great rose over a stepped portal, one spire and one broken tower, a nave on flying buttresses."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Landmark
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::GothicHorror]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::GOTHIC_BAND
    }
    fn site(&self) -> crate::catalogue::SitePreference {
        crate::catalogue::SitePreference::Crest
    }

    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 12.0,
            min_spawn_dist: 54.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The turn that takes a wall drawn to the front to the side `e` of X.
fn aside(e: f32) -> Fp4 {
    quat_y(-e * FRAC_PI_2)
}

/// The west front between its towers.
fn west_front() -> Tracery {
    let mut t = Tracery::new();
    let portal = Portal {
        arch: Arch {
            half: 1.68,
            spring: 2.35,
            sharp: 1.0,
        },
        steps: 4,
        inward: 0.19,
        back: 0.27,
    };
    const ROSE: f32 = 8.45;
    const R: f32 = 1.70;
    const SHOULDER: f32 = 10.6;
    const PEAK: f32 = 15.9;
    let eye = foil([0.0, 12.45], 0.52, 3, 4, FRAC_PI_2);
    let outline = [
        [-FRONT, FLOOR],
        [FRONT, FLOOR],
        [FRONT, SHOULDER],
        [0.0, PEAK],
        [-FRONT, SHOULDER],
    ];
    let holes = [
        moved(&portal.arch.opening(0.012, 6), [0.0, FLOOR]),
        ring([0.0, ROSE], R, 24),
        eye.clone(),
    ];
    t.pierced(Coat::Stone, &outline, &holes, 0.0);
    // The back of its gable, over the roof.
    t.plate(
        Coat::Stone,
        &[[-FRONT, SHOULDER], [FRONT, SHOULDER], [0.0, PEAK]],
        0.62,
    );
    t.add(rose_window(R, 0.30), [0.0, ROSE, 0.0], id_quat());
    t.reveal(Coat::Stone, &ring([0.0, ROSE], R, 24), [0.0, 0.32], true);
    t.reveal(Coat::Trim, &eye, [0.0, 0.25], true);
    t.plate(Coat::Amber, &ring([0.0, 12.45], 0.54, 10), 0.22);
    t.roll(
        Coat::Trim,
        &foil([0.0, 12.45], 0.60, 3, 4, FRAC_PI_2),
        0.10,
        0.0,
        true,
    );
    t.add(portal.orders(), [0.0, FLOOR, 0.0], id_quat());
    // The doors, a stone post between them, light in the wheel over them.
    let (mouth, deep) = portal.mouth();
    let leaf_arch = Arch {
        spring: 2.0,
        ..mouth
    };
    for e in [-1.0, 1.0] {
        t.add(
            door_leaf(
                Arch {
                    half: leaf_arch.half - 0.02,
                    ..leaf_arch
                },
                -e,
            ),
            [e * leaf_arch.half, FLOOR, deep + 0.10],
            id_quat(),
        );
    }
    t.block(
        Coat::Trim,
        [0.16, 3.7, 0.20],
        [0.0, FLOOR + 1.85, deep + 0.08],
    );
    t.plate(
        Coat::Dark,
        &moved(&mouth.inset(-0.05).opening(0.0, 6), [0.0, FLOOR]),
        deep + 0.20,
    );
    let wheel = foil([0.0, FLOOR + 3.0], 0.42, 6, 3, 0.0);
    let head = Arch {
        half: mouth.half,
        spring: 0.0,
        sharp: mouth.sharp,
    };
    t.cut_with(
        Coat::Trim,
        &moved(&head.opening(-0.12, 6), [0.0, FLOOR + 2.35]),
        &[wheel],
        [deep + 0.02, deep + 0.09],
    );
    t.plate(
        Coat::Ruby,
        &ring([0.0, FLOOR + 3.0], 0.46, 10),
        deep + 0.095,
    );
    t.plate(
        Coat::Amber,
        &ring([0.0, FLOOR + 3.0], 0.20, 8),
        deep + 0.080,
    );
    // A gable over the portal, standing free of the wall.
    let hood: [P; 3] = [[-1.98, 3.3], [1.98, 3.3], [0.0, 7.15]];
    let under = moved(
        &portal.arch.inset(-0.05).opening(3.3 - FLOOR, 6),
        [0.0, FLOOR],
    );
    // The gable is what is left over the arch: down one side of it, round,
    // and down the other.
    let mut over: Vec<P> = vec![hood[1], hood[2], hood[0]];
    over.extend(under[2..].iter().rev().filter(|p| p[1] > 3.32).copied());
    t.cut_with(
        Coat::Trim,
        &over,
        &[foil([0.0, 6.30], 0.20, 3, 3, FRAC_PI_2)],
        [-0.34, -0.20],
    );
    t.add(
        rakes(1.98, 3.3, 7.15, 0.24, 6),
        [0.0, 0.0, -0.27],
        id_quat(),
    );
    for e in [-1.0, 1.0] {
        t.block(
            Coat::Stone,
            [0.42, 2.9, 0.42],
            [e * 2.02, FLOOR + 1.4, -0.16],
        );
        t.add(pinnacle(0.40, 2.6), [e * 2.03, 3.32, -0.176], id_quat());
    }
    // Courses, the gallery over the rose, the gable's copings.
    t.block(
        Coat::Trim,
        [2.0 * FRONT + 0.1, 0.16, 0.24],
        [0.0, 6.42, -0.02],
    );
    t.add(
        arcade(2.0 * FRONT - 0.06, 11, 0.42),
        [0.0, 10.22, 0.0],
        id_quat(),
    );
    t.add(
        parapet(2.0 * FRONT - 0.10, 6, 0.62),
        [0.0, 10.80, -0.08],
        id_quat(),
    );
    t.add(
        rakes(FRONT, SHOULDER, PEAK, 0.80, 7),
        [0.0, 0.0, 0.31],
        id_quat(),
    );
    t
}

/// A window of the towers' stages, `h` from sill to springing.
fn tall_light(half: f32, sill: f32, h: f32, lights: usize, glass: [Coat; 2]) -> Window {
    Window {
        arch: Arch {
            half,
            spring: sill + h,
            sharp: 1.15,
        },
        sill,
        lights,
        deep: 0.20,
        glass: Some(glass),
    }
}

/// The two towers: the one toward -X whole, the other broken off.
fn towers() -> Tracery {
    const H: f32 = TOWER / 2.0;
    const FIRST_STAGE: f32 = 5.6;
    const SECOND: f32 = 10.6;
    const BELFRY: f32 = 15.4;
    let trimmed = |mut stage: Tracery, top: f32| {
        stage.block(Coat::Trim, [TOWER + 0.16, 0.20, 0.30], [0.0, top, 0.02]);
        stage
    };
    let low = || {
        let window = tall_light(0.52, 2.0, 1.9, 1, [Coat::Cobalt, Coat::Ruby]);
        trimmed(face(H, [FLOOR, FIRST_STAGE], &[(0.0, window)]), FIRST_STAGE)
    };
    let middle = || {
        let window = tall_light(0.62, 6.6, 1.9, 2, [Coat::Ruby, Coat::Cobalt]);
        let mut stage = face(H, [FIRST_STAGE, SECOND], &[(0.0, window)]);
        stage.add(
            arcade(TOWER - 0.7, 6, 0.36),
            [0.0, SECOND - 0.52, 0.0],
            id_quat(),
        );
        trimmed(stage, SECOND)
    };
    // The corners: stepped piers, set square, that end in pinnacles.
    let corner = |top: f32| {
        let mut t = Tracery::new();
        let steps = [(0.0, 0.92), (FIRST_STAGE - 0.6, 0.76), (SECOND - 0.6, 0.62)];
        for (i, &(foot, w)) in steps.iter().enumerate() {
            let head = steps.get(i + 1).map_or(top, |next| next.0);
            if foot >= top {
                continue;
            }
            t.block(
                Coat::Stone,
                [w, head - foot, w],
                [0.0, (head + foot) / 2.0, 0.0],
            );
            t.spike(
                Coat::Trim,
                [w + 0.12, 0.34, w + 0.12],
                [0.0, head - 0.06, 0.0],
                id_quat(),
                0.34,
            );
        }
        t.block(Coat::Trim, [1.04, 0.22, 1.04], [0.0, 1.0, 0.0]);
        t
    };
    let corners = [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]];
    let set_corners = |t: &mut Tracery, top: f32| {
        let pier = t.motif(corner(top));
        for [x, z] in corners {
            t.set(pier, [x * (H - 0.10), 0.0, z * (H - 0.10)], id_quat());
        }
    };
    let turn = |k: usize| quat_y(k as f32 * FRAC_PI_2);
    let out = |k: usize| turned(turn(k), [0.0, 0.0, -H]);

    // The whole one.
    let mut whole = Tracery::new();
    whole.solid(
        Coat::Dark,
        [TOWER - 0.8, BELFRY, TOWER - 0.8],
        [0.0, BELFRY / 2.0, 0.0],
    );
    let [first, second] = [low(), middle()].map(|stage| whole.motif(stage));
    let belfry = {
        let window = tall_light(0.40, 11.3, 2.1, 1, [Coat::Amber, Coat::Ruby]);
        let mut stage = face(H, [SECOND, BELFRY], &[(-0.57, window), (0.57, window)]);
        stage.add(
            arcade(TOWER - 0.7, 6, 0.36),
            [0.0, BELFRY - 0.50, 0.0],
            id_quat(),
        );
        stage.add(
            parapet(TOWER - 0.5, 4, 0.58),
            [0.0, BELFRY + 0.06, -0.05],
            id_quat(),
        );
        trimmed(stage, BELFRY)
    };
    let belfry = whole.motif(belfry);
    for k in 0..4 {
        // What faces the nave is seen only over its roof.
        if k != 3 {
            whole.set(first, out(k), turn(k));
        }
        whole.set(second, out(k), turn(k));
        whole.set(belfry, out(k), turn(k));
    }
    set_corners(&mut whole, BELFRY);
    let tip = whole.motif(pinnacle(0.52, 3.3));
    for [x, z] in corners {
        whole.set(
            tip,
            [x * (H - 0.10), BELFRY + 0.1, z * (H - 0.10)],
            id_quat(),
        );
    }
    whole.solid(
        Coat::Lead,
        [TOWER - 0.1, 0.24, TOWER - 0.1],
        [0.0, BELFRY + 0.075, 0.0],
    );
    whole.add(
        spire(Coat::Lead, 2.35, 8.6, 7),
        [0.0, BELFRY + 0.1, 0.0],
        quat_mul(quat_z(0.012), quat_x(0.01)),
    );
    whole.add(
        super::ironwork::cross(1.5),
        [0.0, BELFRY + 8.85, 0.0],
        id_quat(),
    );

    // The broken one.
    let mut broken = Tracery::new();
    let top = 11.2;
    broken.solid(
        Coat::Dark,
        [TOWER - 0.8, top, TOWER - 0.8],
        [0.0, top / 2.0, 0.0],
    );
    broken.solid(
        Coat::Sward,
        [TOWER - 0.4, 0.3, TOWER - 0.4],
        [0.0, top + 0.05, 0.0],
    );
    let [first, second] = [low(), middle()].map(|stage| broken.motif(stage));
    for k in 0..4 {
        if k != 1 {
            broken.set(first, out(k), turn(k));
        }
        broken.set(second, out(k), turn(k));
    }
    set_corners(&mut broken, SECOND + 0.4);
    // What stands of the belfry: ragged walls with half an arch in them.
    let ragged: [Vec<P>; 4] = [
        vec![
            [-H, SECOND],
            [H, SECOND],
            [H, 13.9],
            [H - 0.25, 14.3],
            [H - 0.55, 13.7],
            [H - 0.72, 13.8],
            [H - 0.90, 13.2],
            [0.30, 12.4],
            [0.24, 11.5],
            [-0.55, 11.5],
            [-0.60, 12.0],
            [-0.95, 11.7],
            [-H, 12.3],
        ],
        vec![
            [-H, SECOND],
            [H, SECOND],
            [H, 12.2],
            [0.7, 11.8],
            [0.1, 12.9],
            [-0.6, 12.5],
            [-H, 13.95],
        ],
        vec![
            [-H, SECOND],
            [H, SECOND],
            [H, 11.7],
            [0.4, 12.1],
            [-0.5, 11.5],
            [-H, 12.3],
        ],
        vec![
            [-H, SECOND],
            [H, SECOND],
            [H, 12.25],
            [0.8, 11.6],
            [0.0, 11.9],
            [-H, 11.6],
        ],
    ];
    for (k, edge) in ragged.iter().enumerate() {
        let mut wall = Tracery::new();
        let deep = 0.34 - 0.02 * k as f32;
        wall.cut(Coat::Stone, edge, [0.012 * (k + 1) as f32, deep]);
        broken.add(wall, out(k), turn(k));
    }
    let [x, z] = TOWER_AT;
    let mut both = Tracery::new();
    both.merge(whole, [-x, 0.0, z]);
    both.merge(broken, [x, 0.0, z]);
    both
}

/// The nave's two flanks: aisle and clerestory, a pier and a flyer to each
/// bay.
fn flanks() -> Tracery {
    let mut t = Tracery::new();
    let mut bay = Tracery::new();
    let low = Window {
        arch: Arch {
            half: 0.60,
            spring: 3.35,
            sharp: 1.1,
        },
        sill: 1.75,
        lights: 2,
        deep: 0.18,
        glass: Some([Coat::Cobalt, Coat::Ruby]),
    };
    let high = Window {
        arch: Arch {
            half: 0.66,
            spring: 8.15,
            sharp: 1.1,
        },
        sill: 7.15,
        lights: 2,
        deep: 0.18,
        glass: Some([Coat::Ruby, Coat::Cobalt]),
    };
    let half = BAY / 2.0;
    bay.add(
        face(half, [FLOOR, LOW], &[(0.0, low)]),
        [0.0, 0.0, -AISLE],
        id_quat(),
    );
    bay.add(
        face(half, [6.3, EAVES], &[(0.0, high)]),
        [0.0, 0.0, -NAVE],
        id_quat(),
    );
    bay.add(
        arcade(BAY - 0.62, 4, 0.30),
        [0.0, LOW - 0.36, -AISLE],
        id_quat(),
    );
    bay.add(
        parapet(BAY - 0.03, 3, 0.52),
        [0.0, EAVES + 0.02, -NAVE - 0.10],
        id_quat(),
    );
    let bay = t.motif(bay);
    let mut pier = Tracery::new();
    pier.add(
        buttress(0.56, 7.4, &[1.35, 1.12, 0.92]),
        [0.0, 0.0, -AISLE],
        id_quat(),
    );
    pier.add(pinnacle(0.54, 3.5), [0.0, 7.35, -AISLE - 0.42], id_quat());
    pier.add(
        flyer(2.1, [9.3, 7.9], 0.26),
        [0.0, 0.0, -NAVE],
        quat_y(FRAC_PI_2),
    );
    let pier = t.motif(pier);
    for e in [-1.0, 1.0] {
        for i in 0..BAYS {
            let z = FIRST + BAY * (i as f32 + 0.5);
            t.set(bay, [0.0, 0.0, z], aside(e));
            t.set(pier, [0.0, 0.0, z + half], aside(e));
        }
    }
    let long = BAY * BAYS as f32;
    let mid = FIRST + long / 2.0;
    t.solid(
        Coat::Dark,
        [2.0 * AISLE - 0.9, LOW, long + 0.2],
        [0.0, LOW / 2.0, mid - 0.2],
    );
    t.solid(
        Coat::Dark,
        // It begins behind the doors.
        [2.0 * NAVE - 0.8, EAVES, long + 1.46],
        [0.0, EAVES / 2.0, mid - 0.47],
    );
    // The roofs: lead on the aisles and the steep one of the nave.
    for (k, e) in [-1.0, 1.0].into_iter().enumerate() {
        let sheet = |t: &mut Tracery, a: P, b: P, long: f32, z: f32, thick: f32| {
            let run = [b[0] - a[0], b[1] - a[1]];
            t.solid_turned(
                Coat::Lead,
                [thick, run[0].hypot(run[1]), long + 0.008 * e],
                [e * (a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0, z],
                quat_z(-e * run[0].atan2(run[1])),
            );
        };
        let thick = 0.16 + 0.004 * k as f32;
        let (low, high) = ([AISLE + 0.14, LOW - 0.02], [NAVE + 0.02, EAVES - 0.05]);
        sheet(&mut t, low, [NAVE - 0.05, 6.75], long - 0.02, mid, thick);
        sheet(&mut t, high, [-0.04, RIDGE], long + 1.98, mid - 0.95, thick);
        t.block(
            Coat::Trim,
            [0.24, 0.16, long - 0.06],
            [e * (AISLE + 0.06), LOW - 0.02, mid],
        );
        // The aisle's end beside the choir.
        let end = [
            [NAVE - 0.4, FLOOR],
            [AISLE, FLOOR],
            [AISLE, LOW],
            [NAVE - 0.4, 6.9],
        ];
        t.plate(Coat::Stone, &end.map(|[x, y]| [e * x, y]), APSE - 0.05);
        t.strut(
            Coat::Trim,
            [e * (AISLE + 0.16), LOW + 0.03, APSE - 0.02],
            [e * (NAVE - 0.1), 6.88, APSE - 0.02],
            [0.24, 0.20 - 0.01 * k as f32],
            0.0,
            0.0,
        );
    }
    t.add(
        cresting(long + 1.4, 0.62),
        [0.0, RIDGE + 0.04, mid - 0.4],
        quat_y(FRAC_PI_2),
    );
    // A little lead spire where nave and choir meet.
    t.block(Coat::Lead, [0.95, 1.4, 0.95], [0.0, RIDGE - 0.1, 2.5]);
    t.add(
        spire(Coat::Lead, 0.86, 4.6, 4),
        [0.0, RIDGE + 0.55, 2.5],
        id_quat(),
    );
    t
}

/// The east end: five tall walls round the choir, and against them five
/// chapels.
fn apse() -> Tracery {
    let mut t = Tracery::new();
    const TURN: f32 = PI / 5.0;
    const OUT: f32 = 5.15;
    let side = NAVE * (TURN / 2.0).tan();
    let mut wall = Tracery::new();
    let window = Window {
        arch: Arch {
            half: 0.48,
            spring: 8.15,
            sharp: 1.15,
        },
        sill: 6.4,
        lights: 1,
        deep: 0.18,
        glass: Some([Coat::Cobalt, Coat::Amber]),
    };
    wall.add(
        face(side, [4.0, EAVES], &[(0.0, window)]),
        [0.0, 0.0, -NAVE],
        id_quat(),
    );
    wall.add(
        parapet(2.0 * side - 0.08, 2, 0.52),
        [0.0, EAVES + 0.02, -NAVE - 0.10],
        id_quat(),
    );
    let wall = t.motif(wall);
    let mut chapel = Tracery::new();
    let light = Window {
        arch: Arch {
            half: 0.40,
            spring: 2.95,
            sharp: 1.2,
        },
        sill: 1.45,
        lights: 1,
        deep: 0.16,
        glass: Some([Coat::Cobalt, Coat::Ruby]),
    };
    let w = 1.72;
    chapel.solid(
        Coat::Stone,
        [w, 4.4 - FLOOR, 1.9],
        [0.0, (4.4 + FLOOR) / 2.0, -OUT + 1.32],
    );
    chapel.add(
        face(w / 2.0 + 0.01, [FLOOR, 4.4], &[(0.0, light)]),
        [0.0, 0.0, -OUT],
        id_quat(),
    );
    for e in [-1.0, 1.0] {
        chapel.block(
            Coat::Stone,
            [0.34, 3.9, 0.60],
            [e * (w / 2.0), 1.95, -OUT + 0.18],
        );
        chapel.spike(
            Coat::Trim,
            [0.42, 0.95, 0.62],
            [e * (w / 2.0), 3.85, -OUT + 0.18],
            id_quat(),
            0.9,
        );
    }
    chapel.block(Coat::Trim, [w + 0.22, 0.18, 2.2], [0.0, 4.42, -OUT + 1.0]);
    chapel.spike(
        Coat::Lead,
        [w + 0.04, 2.5, w + 0.30],
        [0.0, 4.48, -OUT + 0.98],
        id_quat(),
        0.94,
    );
    chapel.add(
        finial(Coat::Trim, 0.55),
        [0.0, 6.85, -OUT + 0.98],
        id_quat(),
    );
    let chapel = t.motif(chapel);
    let mut pier = Tracery::new();
    pier.block(
        Coat::Stone,
        [0.42, EAVES - 0.5, 0.60],
        [0.0, EAVES / 2.0, 0.0],
    );
    pier.add(pinnacle(0.455, 2.5), [0.0, EAVES - 0.35, 0.0], id_quat());
    let pier = t.motif(pier);
    for k in -2..=2 {
        let turn = quat_y(PI + k as f32 * TURN);
        t.set(wall, [0.0; 3], turn);
        t.set(chapel, [0.0; 3], turn);
        if k > -2 {
            let turn = quat_y(PI + (k as f32 - 0.5) * TURN);
            let out = NAVE / (TURN / 2.0).cos() + 0.12;
            t.set(pier, turned(turn, [0.0, 0.0, -out]), turn);
        }
    }
    t
}

fn build_tree() -> Generator {
    let plinth = firm(worn(
        [12.9, 0.90, 13.6],
        0.10,
        [0.0, 0.15, -1.55],
        Coat::Rubble,
    ));
    let mut parts = vec![
        firm(drum(5.65, 0.86, 20, [0.0, 0.15, APSE], Coat::Rubble)),
        firm(drum(2.74, EAVES, 10, [0.0, EAVES / 2.0, APSE], Coat::Dark)),
        // The choir's roof, half in the nave's.
        firm(tipped(
            cut_round(
                &[(NAVE + 0.30, 0.0), (0.02, RIDGE - EAVES - 0.1)],
                10,
                [0.0, EAVES - 0.03, APSE - 0.05],
                Coat::Lead,
            ),
            quat_y(PI / 10.0),
        )),
    ];
    // All its masonry in one, so that what comes back is said once.
    let mut stone = Tracery::new();
    for (part, z) in [
        (west_front(), WEST),
        (flanks(), 0.0),
        (apse(), APSE),
        (towers(), 0.0),
    ] {
        stone.join(part, [0.0, 0.0, z], id_quat());
    }
    for (w, d, y) in [(4.4, 1.5, 0.20), (3.8, 1.0, 0.42)] {
        let at = [0.0, y - 0.2, WEST - 0.9 - d / 2.0];
        parts.push(firm(worn([w, 0.40, d], 0.05, at, Coat::Flags)));
    }
    // Two lanterns on brackets beside the portal.
    for e in [-1.0, 1.0] {
        let at = [e * 2.03, 2.62, WEST - 0.86];
        let flame = Some(Lamp::Flame { over: 2.4 });
        parts.push(lantern_glass(at, 0.78, Coat::Candle, flame));
        let mut arm = lantern_cage(0.78);
        arm.strut(
            Coat::Iron,
            [0.0, 0.46, 0.56],
            [0.0, 0.46, -0.05],
            [0.04, 0.05],
            0.0,
            0.0,
        );
        arm.strut(
            Coat::Iron,
            [0.0, 0.10, 0.56],
            [0.0, 0.44, 0.12],
            [0.03, 0.03],
            0.0,
            0.0,
        );
        arm.block(Coat::Iron, [0.03, 0.26, 0.03], [0.0, 0.34, 0.0]);
        stone.join(arm, at, id_quat());
    }
    // Ivy pours out of the broken tower and climbs the front beside it.
    let [x, z] = TOWER_AT;
    let climb: [&[P]; 2] = [
        &[
            [-1.1, 0.5],
            [-0.9, 3.0],
            [-1.15, 5.8],
            [-0.7, 8.4],
            [-0.95, 10.9],
            [-0.7, 11.7],
        ],
        &[[-1.0, 4.4], [0.2, 5.3], [0.9, 7.2], [1.15, 9.2]],
    ];
    let leaves = ivy(&climb, 0.27, 0.30, 2.6);
    stone.join(leaves, [x, 0.0, z - TOWER / 2.0 - 0.012], id_quat());
    parts.push(stone.at([0.0; 3]));
    for (at, turn, size) in [
        ([x + 0.05, 11.50, z - TOWER / 2.0 + 0.16], 0.5, 1.5),
        ([x + 1.30, 14.22, z - TOWER / 2.0 + 0.16], -0.4, 1.5),
    ] {
        parts.extend(raven(at, turn, size));
    }
    let mut cathedral = nest(plinth, parts);
    // A box under nave and towers, and a drum under the round choir, a little
    // lower: a box that long would stick its corners out of a slope there.
    attach(&mut cathedral, footing(12.6, 13.3, [0.0, -1.6], 12.0));
    let mut choir = footing_disc(5.35, 12.0);
    choir.transform.translation.0[1] -= 0.02;
    choir.transform.translation.0[2] = APSE;
    attach(&mut cathedral, choir);
    attach(
        &mut cathedral,
        fx::ground_mist([0.0, 0.4, WEST - 3.0], 0xC47E_D4A1),
    );
    cathedral.audio = fx::ghostly_drone();
    cathedral
}
