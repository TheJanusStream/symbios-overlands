//! Drowned Abbey - a Gothic-Horror leader for the shore. A great abbey the
//! sea has taken back: a sea front whose rose has lost half its spokes, a
//! long roofless nave with one arch still thrown across it, a broken tower
//! with its bell fallen on the quay. In the east window the glass is whole,
//! and after dusk it is lit.
//!
//! Where the ruined chapel is a village chapel's last gable, this is a
//! monastery's whole plan, green with weed to where the tide has stood.

use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, PI, TAU};

use crate::catalogue::items::fx::light::Lamp;
use crate::catalogue::items::util::{
    attach, firm, footing, id_quat, jitter, limb, nest, plus, quat_mul, quat_x, quat_y, quat_z,
    thrown, tipped, turned, worn,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::{Fp4, Generator};
use crate::seeded_defaults::ThemeArchetype;

use super::coats::Coat;
use super::fx;
use super::haunts::{ivy, lantern_cage, lantern_glass, mourner, raven};
use super::stonework::{Portal, Window, arcade, buttress, door_leaf, face, pinnacle, rakes, sides};
use super::tracery::{Arch, P, Tracery, foil, moved, ring, spun};

pub struct DrownedAbbey;

impl CatalogueEntry for DrownedAbbey {
    fn slug(&self) -> &'static str {
        "drowned_abbey"
    }
    fn name(&self) -> &'static str {
        "Drowned Abbey"
    }
    fn description(&self) -> &'static str {
        "Roofless abbey on the shore: a half-lost rose over the sea door, a broken tower, its bell on the quay, one window still lit."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    /// Leads a settlement of its theme as its landmark (#1796).
    fn leads(&self) -> bool {
        true
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::GothicHorror]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::GOTHIC_BAND
    }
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

/// Spacing circle: the footing's half diagonal.
const CLEARANCE: f32 = 15.0;
/// The nave's middle (x) and the outer face of its walls from there.
const NX: f32 = -2.2;
const NAVE: f32 = 5.45;
const WALL: f32 = 0.90;
/// The outer faces of the sea front and the east wall, and their thickness.
const WEST: f32 = -9.70;
const EAST: f32 = 12.40;
const END: f32 = 1.10;
/// The bays between them.
const BAYS: usize = 5;
const BAY: f32 = (EAST - WEST - 2.0 * END) / BAYS as f32;
/// The nave's floor.
const FLOOR: f32 = 0.20;

fn aside(e: f32) -> Fp4 {
    quat_y(-e * FRAC_PI_2)
}

/// What is left of a wheel window of radius `r`: its rim, its eye, and eight
/// petals of twelve, a few with glass in them.
fn broken_wheel(r: f32) -> Tracery {
    let mut t = Tracery::new();
    let petal: [P; 7] = [
        [0.235, 0.0],
        [0.36, 0.060],
        [0.53, 0.115],
        [0.63, 0.100],
        [0.71, 0.0],
        [0.63, -0.100],
        [0.53, -0.115],
    ];
    let mut spoke = Tracery::new();
    spoke.bars(Coat::Trim, &spun(&petal, r, 0.0), [0.085, 0.16], 0.0, true);
    spoke.strut(
        Coat::Trim,
        [r * 0.70, 0.0, 0.0],
        [r * 0.98, 0.0, 0.0],
        [0.09, 0.16],
        0.0,
        0.0,
    );
    spoke.strut(
        Coat::Trim,
        [r * 0.17, 0.0, 0.0],
        [r * 0.25, 0.0, 0.0],
        [0.09, 0.16],
        0.0,
        0.0,
    );
    let spoke = t.motif(spoke);
    for k in 0..12 {
        // The storm came from the right.
        if !(10..=11).contains(&k) && !(0..=1).contains(&k) {
            t.set(spoke, [0.0; 3], quat_z(TAU * k as f32 / 12.0));
        }
    }
    let mut snapped = Tracery::new();
    snapped.strut(
        Coat::Trim,
        [r * 0.62, 0.0, 0.0],
        [r * 0.98, 0.0, 0.0],
        [0.10, 0.16],
        0.0,
        0.0,
    );
    t.add(snapped, [0.0; 3], quat_z(TAU / 12.0));
    t.bars(
        Coat::Trim,
        &foil([0.0; 2], r * 0.175, 6, 2, 0.0),
        [0.085, 0.17],
        0.0,
        true,
    );
    t.bars(
        Coat::Trim,
        &ring([0.0; 2], r * 0.985, 24),
        [0.14, 0.24],
        0.0,
        true,
    );
    for (k, coat) in [
        (5, Coat::Cobalt),
        (6, Coat::Ruby),
        (8, Coat::Cobalt),
        (3, Coat::Ruby),
    ] {
        t.plate(coat, &spun(&petal, r * 0.98, TAU * k as f32 / 12.0), 0.012);
    }
    t
}

/// The west front, to the sea: the stepped sea door, the broken rose, a
/// gable of which one slope still stands.
fn sea_front() -> Tracery {
    let mut t = Tracery::new();
    let portal = Portal {
        arch: Arch {
            half: 2.05,
            spring: 2.95,
            sharp: 1.0,
        },
        steps: 4,
        inward: 0.19,
        back: 0.23,
    };
    let (mouth, deep) = portal.mouth();
    let outline: Vec<P> = vec![
        [-5.5, 0.0],
        [5.5, 0.0],
        [5.5, 9.0],
        [5.0, 9.9],
        [4.55, 9.7],
        [4.1, 11.0],
        [3.55, 10.8],
        [3.0, 12.3],
        [2.35, 12.2],
        [1.75, 13.4],
        [1.20, 13.1],
        [0.60, 14.7],
        [0.15, 14.5],
        [-0.45, 15.8],
        [-0.85, 15.7],
        [-5.5, 9.6],
    ];
    const ROSE: f32 = 9.35;
    const R: f32 = 2.05;
    let rose = ring([0.0, ROSE], R, 24);
    let sill = [0.0, FLOOR];
    let outer = moved(&portal.arch.opening(0.0, 6), sill);
    let inner = moved(&mouth.opening(0.0, 6), sill);
    t.pierced(Coat::Stone, &outline, &[outer, rose.clone()], 0.0);
    t.pierced(
        Coat::Stone,
        &outline,
        &[inner.clone(), rose.clone()],
        END + 0.03,
    );
    let inward: Vec<P> = outline.iter().rev().copied().collect();
    t.reveal(Coat::Stone, &inward, [0.0, END], true);
    t.reveal(Coat::Stone, &rose, [0.0, END], true);
    t.reveal(Coat::Stone, &sides(&inner), [deep - 0.02, END], false);
    t.add(portal.orders(), [0.0, FLOOR, 0.0], id_quat());
    t.add(broken_wheel(R), [0.0, ROSE, 0.42], id_quat());
    t.roll(
        Coat::Trim,
        &ring([0.0, ROSE], R * 1.09, 24),
        0.20,
        0.0,
        true,
    );
    t.roll(
        Coat::Trim,
        &portal
            .arch
            .inset(-0.10)
            .head(6)
            .iter()
            .map(|&[x, y]| [x, y + FLOOR])
            .collect::<Vec<P>>(),
        0.18,
        0.0,
        false,
    );
    // One leaf hangs, half open; the other lies inside.
    let leaf = Arch {
        half: mouth.half - 0.03,
        ..mouth
    };
    t.add(
        door_leaf(leaf, 1.0),
        [-mouth.half, FLOOR + 0.02, deep + 0.10],
        quat_y(-0.85),
    );
    // What a visitor walks into.
    for e in [-1.0, 1.0] {
        t.solid(
            Coat::Stone,
            [3.35, 8.8, END - 0.08],
            [e * 3.75, 4.42, END / 2.0],
        );
    }
    // Courses, a gallery, the slope that stands.
    t.block(Coat::Trim, [11.06, 0.20, 0.36], [0.0, 6.95, 0.0]);
    t.add(arcade(10.6, 18, 0.50), [0.0, 6.35, 0.0], id_quat());
    t.strut(
        Coat::Trim,
        [-5.72, 9.42, END / 2.0],
        [-0.68, 15.95, END / 2.0],
        [0.22, END + 0.16],
        0.0,
        0.0,
    );
    let eye = foil([-1.05, 12.55], 0.42, 3, 4, FRAC_PI_2);
    t.plate(Coat::Dark, &eye, -0.006);
    t.roll(Coat::Trim, &eye, 0.10, 0.0, true);
    // Corner piers: one with its pinnacle, one without.
    let pier = t.motif(buttress(0.95, 8.8, &[1.45, 1.10, 0.75]));
    for x in [-5.05, -3.05, 3.05, 5.05] {
        t.set(pier, [x, 0.0, 0.0], id_quat());
    }
    t.add(pinnacle(0.86, 5.4), [-5.05, 8.7, 0.05], quat_z(0.02));
    t.add(pinnacle(0.62, 3.4), [-3.05, 8.6, -0.18], id_quat());
    // Weed to where the tide has stood.
    for e in [-1.0, 1.0] {
        t.block(Coat::Moss, [3.42, 0.62, 0.10], [e * 3.80, 0.42, -0.01]);
    }
    t
}

/// The three kinds of bay the nave's walls are made of, each facing the
/// front with the middle of its foot at the origin.
fn bays() -> [Tracery; 3] {
    let half = BAY / 2.0;
    let window = Window {
        arch: Arch {
            half: 1.05,
            spring: 5.55,
            sharp: 1.12,
        },
        sill: 2.05,
        lights: 2,
        deep: 0.34,
        glass: None,
    };
    let wall = |tops: &[P], open: bool| {
        let mut t = Tracery::new();
        let mut outline: Vec<P> = vec![[-half, 0.0], [half, 0.0]];
        outline.extend(tops);
        // Where two kinds meet, their ends do not share a plane.
        let less = 0.0008 * (tops.len() % 6) as f32;
        for p in &mut outline {
            p[0] *= 1.0 - less;
        }
        if open {
            let hole = window.hole(0.0);
            t.cut_with(
                Coat::Stone,
                &outline,
                std::slice::from_ref(&hole),
                [0.0, WALL],
            );
            t.block(Coat::Trim, [2.5, 0.16, WALL + 0.24], [0.0, 2.0, WALL / 2.0]);
            for e in [-1.0, 1.0] {
                t.solid(
                    Coat::Stone,
                    [half - 1.16, 7.0, WALL - 0.14],
                    [e * (half + 1.12) / 2.0, 3.52, WALL / 2.0],
                );
            }
        } else {
            t.cut(Coat::Stone, &outline, [0.0, WALL]);
        }
        t.solid(
            Coat::Stone,
            [BAY - 0.05, 1.88, WALL - 0.08],
            [0.0, 0.96, WALL / 2.0],
        );
        t.block(
            Coat::Moss,
            [BAY - 0.7, 0.55, WALL + 0.10],
            [0.0, 0.42, WALL / 2.0],
        );
        t
    };
    let mut whole = wall(
        &[
            [half, 9.9],
            [1.3, 10.4],
            [0.8, 10.1],
            [0.1, 10.7],
            [-0.7, 10.3],
            [-1.2, 9.6],
            [-half, 9.9],
        ],
        true,
    );
    whole.add(window.tracery(), [0.0; 3], id_quat());
    let mut broken = wall(
        &[
            [half, 9.9],
            [1.5, 9.2],
            [1.0, 9.5],
            [0.4, 8.5],
            [-0.3, 8.8],
            [-0.9, 8.3],
            [-1.4, 9.1],
            [-half, 9.9],
        ],
        true,
    );
    // A stump of its mullion, and one of its arches by the jamb.
    broken.spike(
        Coat::Trim,
        [0.17, 1.9, 0.22],
        [0.0, 2.0, WALL / 2.0],
        quat_z(0.015),
        0.25,
    );
    let light = Arch {
        half: 0.50,
        spring: 0.0,
        sharp: 1.1,
    };
    let head: Vec<P> = light.head(4).into_iter().take(6).collect();
    broken.bars(
        Coat::Trim,
        &moved(&head, [0.53, 5.45]),
        [0.13, 0.20],
        WALL / 2.0,
        false,
    );
    let fallen = wall(
        &[
            [half - 0.03, 9.9],
            [1.62, 8.2],
            [1.40, 8.3],
            [1.10, 5.9],
            [0.85, 5.8],
            [0.55, 3.9],
            [-0.35, 3.5],
            [-0.8, 4.4],
            [-1.15, 4.3],
            [-1.35, 6.9],
            [-1.62, 7.1],
            [-half + 0.03, 9.9],
        ],
        false,
    );
    [whole, broken, fallen]
}

/// The nave's walls and the arches thrown across it.
fn nave() -> Tracery {
    let mut t = Tracery::new();
    let bays = bays().map(|bay| t.motif(bay));
    let pier = t.motif(buttress(0.72, 8.4, &[1.30, 0.98, 0.66]));
    let first = WEST + END;
    for (e, kinds) in [(-1.0, [0, 1, 0, 2, 1]), (1.0, [1, 0, 2, 0, 0])] {
        for (i, kind) in kinds.into_iter().enumerate() {
            let z = first + BAY * (i as f32 + 0.5);
            t.set(bays[kind], [e * NAVE, 0.0, z], aside(e));
            // The tower stands where the first two of its side would.
            if i > 0 && (e < 0.0 || i > 1) {
                t.set(pier, [e * NAVE, 0.0, z - BAY / 2.0], aside(e));
            }
        }
    }
    // One arch whole, one snapped, on corbels between the bays.
    let arch = Arch {
        half: NAVE - WALL + 0.05,
        spring: 5.6,
        sharp: 0.62,
    };
    let [near, far] = [first + 2.0 * BAY, first + 3.0 * BAY];
    t.cut(
        Coat::Trim,
        &arch.band(0.44, arch.spring - 0.1, 8),
        [far - 0.26, far + 0.26],
    );
    let (outer, inner) = (arch.head(8), arch.inset(0.44).head(8));
    let mut stump: Vec<P> = outer[10..].to_vec();
    stump.push([-arch.half, arch.spring - 0.1]);
    stump.push([-arch.half + 0.44, arch.spring - 0.1]);
    stump.extend(inner[11..].iter().rev());
    t.cut(Coat::Trim, &stump, [near - 0.24, near + 0.24]);
    let mut right: Vec<P> = vec![[arch.half, arch.spring - 0.1]];
    right.extend(&outer[..4]);
    right.extend(inner[..3].iter().rev());
    right.push([arch.half - 0.44, arch.spring - 0.1]);
    t.cut(Coat::Trim, &right, [near - 0.24, near + 0.24]);
    for z in [near, far] {
        for e in [-1.0, 1.0] {
            t.spike(
                Coat::Carved,
                [0.66, 0.62, 0.74],
                [e * (NAVE - WALL - 0.18), 5.55, z],
                quat_z(PI),
                0.55,
            );
        }
    }
    t
}

/// The east wall, its great window still glazed.
fn east_wall() -> Tracery {
    let mut t = Tracery::new();
    let window = Window {
        arch: Arch {
            half: 2.30,
            spring: 6.3,
            sharp: 1.0,
        },
        sill: 2.9,
        lights: 3,
        deep: 0.40,
        glass: Some([Coat::Cobalt, Coat::Ruby]),
    };
    let hole = window.hole(0.0);
    const SHOULDER: f32 = 9.8;
    const PEAK: f32 = 15.4;
    // Its ends stand a finger proud of the bays they meet.
    const SIDE: f32 = NAVE + 0.012;
    let outline = [
        [-SIDE, 0.0],
        [SIDE, 0.0],
        [SIDE, SHOULDER],
        [0.0, PEAK],
        [-SIDE, SHOULDER],
    ];
    t.cut_with(
        Coat::Stone,
        &outline,
        std::slice::from_ref(&hole),
        [0.0, END + 0.03],
    );
    t.add(window.tracery(), [0.0; 3], id_quat());
    // Its glass is seen from the nave: the medallions come through.
    let mut sign = Tracery::new();
    let z = window.deep + 0.105;
    sign.plate(Coat::Ruby, &ring([0.0; 2], 0.46, 8), z);
    sign.plate(Coat::Amber, &ring([0.0; 2], 0.27, 4), z + 0.006);
    let sign = t.motif(sign);
    for x in [-1.5, 0.0, 1.5] {
        for i in 0..3 {
            t.set(sign, [x, 3.75 + 1.25 * i as f32, 0.0], id_quat());
        }
    }
    t.set(sign, [0.0, 8.35, 0.0], id_quat());
    t.add(
        rakes(NAVE, SHOULDER, PEAK, END + 0.14, 8),
        [0.0, 0.0, END / 2.0],
        id_quat(),
    );
    t.block(Coat::Trim, [5.4, 0.20, END + 0.26], [0.0, 2.84, END / 2.0]);
    t.solid(
        Coat::Stone,
        [2.0 * NAVE - 0.1, 2.7, END - 0.08],
        [0.0, 1.37, END / 2.0],
    );
    for e in [-1.0, 1.0] {
        t.solid(
            Coat::Stone,
            [2.92, 9.2, END - 0.10],
            [e * 3.88, 4.62, END / 2.0],
        );
        t.add(
            buttress(0.95, 8.8, &[1.0, 0.80, 0.55]),
            [e * 4.9, 0.0, 0.0],
            id_quat(),
        );
        t.add(pinnacle(0.70, 4.2), [e * 4.95, 8.7, 0.10], id_quat());
    }
    t.block(
        Coat::Moss,
        [2.0 * NAVE - 2.6, 0.62, END + 0.10],
        [0.0, 0.42, END / 2.0],
    );
    t
}

/// The tower at the sea front's corner: two stages, and the ragged half of a
/// third with the sky in its arches.
fn tower() -> Tracery {
    const H: f32 = 2.25;
    const FIRST: f32 = 6.4;
    const SECOND: f32 = 12.0;
    let mut t = Tracery::new();
    let slit = |sill: f32, half: f32, tall: f32| Window {
        arch: Arch {
            half,
            spring: sill + tall,
            sharp: 1.2,
        },
        sill,
        lights: 1,
        deep: 0.24,
        glass: None,
    };
    t.solid(
        Coat::Dark,
        [2.0 * H - 0.9, SECOND, 2.0 * H - 0.9],
        [0.0, SECOND / 2.0, 0.0],
    );
    t.solid(
        Coat::Sward,
        [2.0 * H - 0.4, 0.3, 2.0 * H - 0.4],
        [0.0, SECOND + 0.08, 0.0],
    );
    let mut low = face(H, [0.0, FIRST], &[(0.0, slit(2.4, 0.42, 1.9))]);
    low.block(Coat::Trim, [2.0 * H + 0.16, 0.22, 0.34], [0.0, FIRST, 0.02]);
    low.block(Coat::Moss, [2.0 * H - 1.0, 0.62, 0.12], [0.0, 0.42, 0.0]);
    let mut high = face(
        H,
        [FIRST, SECOND],
        &[(-0.80, slit(7.4, 0.40, 2.5)), (0.80, slit(7.4, 0.40, 2.5))],
    );
    high.add(
        arcade(2.0 * H - 1.0, 8, 0.42),
        [0.0, SECOND - 0.62, 0.0],
        id_quat(),
    );
    high.block(
        Coat::Trim,
        [2.0 * H + 0.16, 0.22, 0.34],
        [0.0, SECOND, 0.02],
    );
    let [low, high] = [low, high].map(|stage| t.motif(stage));
    let tops: [Vec<P>; 4] = [
        vec![
            [-H, 16.2],
            [-1.75, 15.7],
            [-1.45, 15.9],
            [-1.15, 14.6],
            [-0.75, 13.3],
            [-0.72, 12.9],
            [0.72, 12.9],
            [0.75, 13.5],
            [1.05, 13.2],
            [1.45, 14.0],
            [H, 13.6],
        ],
        vec![
            [-H, 13.6],
            [-1.2, 12.9],
            [-0.2, 13.6],
            [0.8, 12.8],
            [H, 13.2],
        ],
        vec![
            [-H, 13.2],
            [-0.9, 12.6],
            [0.3, 13.0],
            [1.2, 14.2],
            [1.6, 14.0],
            [H, 15.4],
        ],
        vec![
            [-H, 15.4],
            [-1.65, 14.9],
            [-1.2, 15.9],
            [-0.7, 16.9],
            [0.1, 17.2],
            [0.7, 16.9],
            [1.1, 17.5],
            [1.5, 17.2],
            [H, 16.2],
        ],
    ];
    for (k, top) in tops.iter().enumerate() {
        let turn = quat_y(k as f32 * FRAC_PI_2);
        let at = turned(turn, [0.0, 0.0, -H]);
        // The side to the nave has no windows below.
        if k != 1 {
            t.set(low, at, turn);
        }
        t.set(high, at, turn);
        let mut outline = vec![[-H, SECOND], [H, SECOND]];
        outline.extend(top.iter().rev());
        let mut wall = Tracery::new();
        let thick = [0.012 * k as f32, 0.46 - 0.02 * k as f32];
        if k == 3 {
            // An arch of the belfry, whole, with nothing hanging in it.
            let arch = Arch {
                half: 0.85,
                spring: 14.3,
                sharp: 1.1,
            };
            let hole = arch.opening(12.7, 6);
            wall.cut_with(Coat::Stone, &outline, std::slice::from_ref(&hole), thick);
            wall.roll(Coat::Trim, &arch.inset(-0.06).head(6), 0.14, 0.0, false);
        } else {
            wall.cut(Coat::Stone, &outline, thick);
        }
        t.add(wall, at, turn);
    }
    let mut pier = Tracery::new();
    for (foot, top, w) in [
        (0.0, 5.6, 1.15),
        (5.6, 10.6, 0.92),
        (10.6, SECOND + 0.5, 0.74),
    ] {
        pier.solid(
            Coat::Stone,
            [w, top - foot, w],
            [0.0, (top + foot) / 2.0, 0.0],
        );
        pier.spike(
            Coat::Trim,
            [w + 0.14, 0.42, w + 0.14],
            [0.0, top - 0.06, 0.0],
            id_quat(),
            0.40,
        );
    }
    let pier = t.motif(pier);
    for [x, z] in [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]] {
        t.set(pier, [x * (H - 0.12), 0.0, z * (H - 0.12)], id_quat());
    }
    // The stage's corner that stands, with its pinnacle.
    t.block(
        Coat::Stone,
        [0.72, 4.0, 0.72],
        [H - 0.14, SECOND + 2.0, -H + 0.14],
    );
    t.add(
        pinnacle(0.74, 4.0),
        [H - 0.14, SECOND + 3.9, -H + 0.14],
        quat_z(-0.03),
    );
    t
}

/// What the storm has left on the nave's floor and beside it, cut as one:
/// the columns, none of them whole, one on its side, masonry, pools, a few
/// monks' stones in the garth.
fn remains() -> Tracery {
    let mut t = Tracery::new();
    let mut base = Tracery::new();
    base.round(Coat::Carved, 0.66, [0.0, 0.24], 0.0);
    base.round(Coat::Carved, 0.54, [0.24, 0.42], 0.12);
    base.round(Coat::Carved, 0.47, [0.42, 0.54], 0.10);
    let base = t.motif(base);
    let mut head = Tracery::new();
    head.round(Coat::Carved, 0.49, [-0.46, -0.36], 0.0);
    head.round(Coat::Carved, 0.44, [-0.36, -0.20], 0.0);
    head.round(Coat::Carved, 0.56, [-0.20, 0.0], 0.0);
    head.round(Coat::Carved, 0.66, [0.0, 0.16], 0.0);
    let head = t.motif(head);
    for (i, h) in [3.3, 1.0, 4.9, 0.7, 0.9, 4.2, 1.7, 3.0_f32]
        .into_iter()
        .enumerate()
    {
        let x = NX + if i < 4 { -2.75 } else { 2.75 };
        let z = -5.6 + 3.9 * (i % 4) as f32;
        let y = FLOOR - 0.03;
        t.set(base, [x, y, z], id_quat());
        let mut shaft = Tracery::new();
        shaft.round(Coat::Carved, 0.41, [0.50, h - 0.02], 0.05);
        // What a visitor walks into.
        shaft.solid(
            Coat::Carved,
            [0.54, h - 0.05, 0.54],
            [0.0, h / 2.0 - 0.02, 0.0],
        );
        if h > 4.0 {
            t.set(head, [x, y + h, z], id_quat());
        } else {
            // It broke aslant.
            let turn = quat_mul(quat_y(2.5 * jitter(i, 23)), quat_z(0.24));
            shaft.block_turned(Coat::Carved, [0.56, 0.30, 0.50], [0.0, h, 0.0], turn);
        }
        t.merge(shaft, [x, y, z]);
    }
    let mut lying = Tracery::new();
    lying.round(Coat::Carved, 0.40, [-1.15, 1.15], 0.0);
    lying.solid(Coat::Carved, [0.54, 2.26, 0.54], [0.0; 3]);
    t.add(
        lying,
        [-0.1, FLOOR + 0.37, 5.1],
        quat_mul(quat_y(0.5), quat_z(FRAC_PI_2)),
    );
    for (i, (x, z, r)) in [
        (-6.0, 5.0, 0.62),
        (-5.4, 4.1, 0.40),
        (-6.1, 3.2, 0.48),
        (2.0, 0.4, 0.60),
        (1.4, 1.2, 0.42),
        (2.1, -0.7, 0.38),
        (-3.2, -3.4, 0.46),
        (-1.1, 6.4, 0.40),
        (-4.0, -7.6, 0.36),
        (1.7, 9.6, 0.44),
    ]
    .into_iter()
    .enumerate()
    {
        let size = [r * 1.7, r * 1.1, r * 1.25];
        let turn = quat_mul(quat_y(2.5 * jitter(i, 21)), quat_x(0.20 * jitter(i, 22)));
        t.solid_turned(Coat::Stone, size, [x, FLOOR + r * 0.42, z], turn);
    }
    for (i, (x, z, h)) in [
        (5.3, 0.6, 1.15),
        (6.5, 2.9, 0.95),
        (5.2, 5.2, 1.05),
        (6.3, 8.4, 0.85),
    ]
    .into_iter()
    .enumerate()
    {
        let lean = quat_mul(quat_y(0.25 * jitter(i, 3)), quat_z(0.16 * jitter(i, 4)));
        let at = [x, 0.10 + h / 2.0, z];
        t.solid_turned(Coat::Lichened, [0.58, h, 0.16], at, lean);
        let up = turned(lean, [0.0, h / 2.0, 0.0]);
        let lean = quat_mul(lean, quat_z(FRAC_PI_4));
        t.block_turned(Coat::Lichened, [0.40, 0.40, 0.14], plus(at, up), lean);
    }
    for (i, (x, z, r)) in [
        (-1.4_f32, 2.3_f32, 1.7_f32),
        (-4.7, 7.6, 1.15),
        (0.3, -4.6, 1.3),
        (-0.2, 9.0, 1.0),
    ]
    .into_iter()
    .enumerate()
    {
        let shore: Vec<P> = ring([0.0; 2], r, 18)
            .into_iter()
            .enumerate()
            .map(|(k, p)| p.map(|v| v * (1.0 + 0.16 * jitter(k, i + 20))))
            .collect();
        t.plate_turned(
            Coat::Water,
            &shore,
            [x, FLOOR + 0.022, z],
            quat_x(FRAC_PI_2),
        );
    }
    t
}

/// The leaf of the sea door that fell inside.
fn fallen_leaf() -> Tracery {
    let leaf = Arch {
        half: 1.25,
        spring: 2.95,
        sharp: 1.05,
    };
    let mut door = Tracery::new();
    door.add(door_leaf(leaf, 1.0), [0.0; 3], id_quat());
    door
}

/// The cloister garth beside the nave: three arches of its walk still stand,
/// the rest is broken down to the bench.
fn garth(stone: &mut Tracery) -> Generator {
    const LONG: f32 = 15.2;
    const MIDDLE: f32 = 4.3;
    let mut walk = Tracery::new();
    let arch = Arch {
        half: 0.82,
        spring: 1.75,
        sharp: 1.0,
    };
    let bays = [-6.2, -3.8, -1.4, 1.0];
    let holes = bays.map(|x| moved(&arch.opening(0.55, 5), [x, 0.0]));
    let outline: [P; 17] = [
        [-7.6, 0.0],
        [7.6, 0.0],
        [7.6, 1.00],
        [7.1, 1.15],
        [6.6, 0.62],
        [5.3, 0.70],
        [5.0, 1.60],
        [4.5, 1.95],
        [4.2, 0.60],
        [3.0, 0.55],
        [2.8, 1.50],
        [2.6, 2.30],
        [2.3, 2.70],
        [2.1, 3.30],
        [1.6, 3.50],
        [1.2, 3.72],
        [-7.6, 3.72],
    ];
    walk.cut_with(Coat::Stone, &outline, &holes, [-0.22, 0.22]);
    for (x, h) in [
        (-7.3, 3.5),
        (-5.0, 3.5),
        (-2.6, 3.5),
        (-0.2, 3.5),
        (2.25, 2.2),
    ] {
        walk.solid(Coat::Stone, [0.42, h, 0.38], [x, h / 2.0, 0.0]);
    }
    walk.solid(Coat::Stone, [LONG - 0.1, 0.45, 0.37], [0.0, 0.25, 0.0]);
    walk.block(Coat::Trim, [8.86, 0.14, 0.60], [-3.20, 3.78, 0.0]);
    // Two lights and a foil to a bay, drawn once.
    let mut net = Tracery::new();
    net.block(Coat::Trim, [0.10, 1.35, 0.15], [0.0, 1.22, 0.0]);
    let lights = Arch {
        half: 0.36,
        spring: 1.75,
        sharp: 1.0,
    };
    for e in [-1.0, 1.0] {
        net.bars(
            Coat::Trim,
            &moved(&lights.head(4), [e * 0.41, 0.0]),
            [0.08, 0.12],
            e * 0.008,
            false,
        );
    }
    net.bars(
        Coat::Trim,
        &foil([0.0, 2.57], 0.35, 4, 3, FRAC_PI_4),
        [0.06, 0.12],
        0.0,
        true,
    );
    let net = walk.motif(net);
    for x in &bays[..3] {
        walk.set(net, [*x, 0.0, 0.0], id_quat());
    }
    stone.join(walk, [8.02, 0.06, MIDDLE], aside(1.0));
    firm(worn(
        [5.3, 0.80, LONG + 0.3],
        0.10,
        [5.80, -0.21, MIDDLE],
        Coat::Sward,
    ))
}

/// The landing quay before the sea door: mooring posts, a stone mourner who
/// looks out to sea, the tower's bell on its side.
fn quay(stone: &mut Tracery) -> Vec<Generator> {
    let top = 0.30;
    let mut parts = vec![firm(worn(
        [11.0, 1.0, 2.75],
        0.08,
        [NX, top - 0.50, -10.83],
        Coat::Rubble,
    ))];
    for (i, x) in [NX - 1.9, NX + 1.9].into_iter().enumerate() {
        let lean = 0.05 - 0.09 * i as f32;
        parts.push(firm(limb(
            &[
                [x, 0.0, -11.85, 0.17],
                [x + lean, 0.75, -11.86, 0.155],
                [x + 1.6 * lean, 1.20, -11.88, 0.165],
            ],
            [10, 3],
            Coat::Bark,
        )));
        let mut rope = Tracery::new();
        for k in 0..3 {
            let y = 0.86 + 0.075 * k as f32;
            rope.block(Coat::Oak(0.12), [0.40, 0.055, 0.40], [0.0, y, 0.0]);
        }
        stone.join(rope, [x + lean, 0.0, -11.86], id_quat());
    }
    let [x, z] = [NX - 4.35, -11.25];
    parts.push(firm(worn(
        [1.15, 0.95, 1.05],
        0.05,
        [x, top + 0.40, z],
        Coat::Lichened,
    )));
    parts.extend(mourner([x, top + 0.86, z], 0.12, 1.30, 1.30));
    // The bell: its mouth to the sea, sunk where it struck.
    let skin = [
        (0.86, 0.0),
        (0.98, 0.03),
        (0.93, 0.15),
        (0.78, 0.42),
        (0.67, 0.80),
        (0.62, 1.22),
        (0.50, 1.50),
        (0.19, 1.62),
        (0.03, 1.63),
        (0.03, 1.48),
        (0.42, 1.36),
        (0.57, 0.86),
        (0.69, 0.38),
        (0.86, 0.0),
    ];
    let [x, z] = [NX + 4.05, -11.35];
    let lie = quat_mul(quat_y(0.55), quat_x(FRAC_PI_2 - 0.17));
    parts.push(firm(tipped(
        thrown(&skin, 26, [x, top + 0.80, z], Coat::Bronze),
        lie,
    )));
    let crown = turned(lie, [0.0, 1.62, 0.0]);
    parts.push(tipped(
        worn(
            [0.62, 0.30, 0.16],
            0.05,
            [x + crown[0], top + 0.80 + crown[1], z + crown[2]],
            Coat::Bronze,
        ),
        lie,
    ));
    parts
}

fn build_tree() -> Generator {
    let long = EAST - WEST - 2.0 * END;
    let floor = firm(worn(
        [2.0 * (NAVE - WALL) + 0.3, 0.80, long + 0.4],
        0.03,
        [NX, FLOOR - 0.40, (EAST + WEST) / 2.0],
        Coat::Flags,
    ));
    // All its masonry in one, so that what comes back is said once.
    let mut stone = Tracery::new();
    let fell = quat_mul(quat_y(0.35), quat_x(-FRAC_PI_2 + 0.02));
    for (part, at, turn) in [
        (sea_front(), [NX, 0.0, WEST], id_quat()),
        (nave(), [NX, 0.0, 0.0], id_quat()),
        (east_wall(), [NX, 0.0, EAST], quat_y(PI)),
        (tower(), [5.72, 0.0, -7.35], id_quat()),
        (remains(), [0.0; 3], id_quat()),
        (fallen_leaf(), [NX + 0.9, FLOOR + 0.015, -4.4], fell),
    ] {
        stone.join(part, at, turn);
    }
    let mut parts = vec![garth(&mut stone)];
    parts.extend(quay(&mut stone));
    // The lanterns either side of the sea door, still lit.
    for e in [-1.0, 1.0] {
        let at = [NX + e * 2.42, 3.55, WEST - 0.72];
        let flame = Some(Lamp::Flame { over: 3.2 });
        parts.push(lantern_glass(at, 0.85, Coat::Candle, flame));
        let mut arm = lantern_cage(0.85);
        arm.strut(
            Coat::Iron,
            [0.0, 0.50, 0.76],
            [0.0, 0.50, -0.05],
            [0.05, 0.06],
            0.0,
            0.0,
        );
        arm.strut(
            Coat::Iron,
            [0.0, 0.05, 0.76],
            [0.0, 0.48, 0.16],
            [0.035, 0.035],
            0.0,
            0.0,
        );
        arm.block(Coat::Iron, [0.035, 0.30, 0.035], [0.0, 0.37, 0.0]);
        stone.join(arm, at, id_quat());
    }
    // Ivy down the front from the broken side, and over the fallen bay.
    let climb: [&[P]; 3] = [
        &[[4.3, 10.4], [4.0, 8.8], [4.25, 7.2], [3.9, 5.4], [4.2, 3.6]],
        &[[3.95, 8.4], [3.0, 7.7], [2.3, 7.2]],
        &[[4.1, 6.2], [3.3, 5.4], [2.75, 4.2]],
    ];
    let leaves = ivy(&climb, 0.30, 0.42, 2.4);
    stone.join(leaves, [NX, 0.0, WEST - 0.012], id_quat());
    let climb: [&[P]; 2] = [
        &[[-1.5, 6.8], [-1.6, 4.6], [-1.2, 2.6], [-1.4, 0.8]],
        &[[-1.4, 4.0], [-0.2, 3.1], [0.7, 2.4]],
    ];
    let z = WEST + END + 3.5 * BAY;
    let leaves = ivy(&climb, 0.28, 0.36, 2.6);
    stone.join(leaves, [NX - NAVE - 0.012, 0.0, z], aside(-1.0));
    parts.push(stone.at([0.0; 3]));
    for (at, turn, size) in [
        ([NX + 3.75, 10.87, WEST + 0.4], 0.5, 1.7),
        ([NX + 4.0, 1.98, -11.05], 0.2, 1.3),
    ] {
        parts.extend(raven(at, turn, size));
    }
    let mut abbey = nest(floor, parts);
    attach(&mut abbey, footing(16.8, 25.2, [0.2, 0.2], CLEARANCE));
    attach(&mut abbey, fx::ground_mist([NX, 0.6, 1.5], 0x00AB_BE70));
    abbey.audio = fx::cold_wind();
    abbey
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalogue::items::util::has_emissive;

    #[test]
    fn its_sea_door_is_lit() {
        assert!(has_emissive(&DrownedAbbey.build("")));
    }
}
