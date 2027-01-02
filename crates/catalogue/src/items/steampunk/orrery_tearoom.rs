//! Orrery tearoom - a Steampunk secondary one walks into (#2174): a pavilion
//! of cream tiles under a copper dome, where tea is served beneath the
//! planets. Two great wheels stand in mesh over its door, each on the rack
//! of its own leaf: when somebody comes the leaves slide apart, and the
//! wheels turn by just as much as they have slid. Over them a copper pot
//! the size of a child steams from its spout.
//!
//! Within, the dome is the night sky, and under it hangs the orrery: a lamp
//! for a sun, six brass arms, each with its planet, one with a moon and one
//! with a ring, all at their own slow pace over the floor, whose inlay shows
//! their paths. Leather booths by the windows, copper urns on the bar.

use std::f32::consts::{FRAC_PI_2, PI};

use crate::items::indoors::{
    OVER, Opening, Wall, burning, keeper, massed, pane, ringed, row, slid, stoop,
};
use crate::items::util::{
    attach, boss, carried, drum, finish, firm, footing, id_quat, jitter, limb, plus, quat_mul,
    quat_x, quat_y, quat_z, seat, slab, steady, thrown, tipped, turning, window_card, with_cut,
};
use crate::making::bind_tight;
use crate::making::light::Lamp;
use crate::making::wrought::{P, arc};
use crate::pds::{Fp, Generator, SovereignMaterialSettings, Spin, SpinTerm};
use crate::seeded::ThemeArchetype;
use crate::{CatalogueEntry, Footprint, StructureRole};

use super::coats::{Coat, Wrought};
use super::fittings::{dial, dome, gauge};
use super::flora::{bud, curl, fan, lily};
use super::fx;
use super::gears::{Run, Wheel};

/// The floor over the ground; the room's half width, its front, its far wall
/// and its ceiling; how thick the walls are.
const FLOOR: f32 = 0.36;
const SIDE: f32 = 4.00;
const NEAR: f32 = -2.70;
const FAR: f32 = 3.00;
const HIGH: f32 = 3.05;
const THICK: f32 = 0.34;
const FRONT: f32 = NEAR - THICK;
const BACK: f32 = FAR + THICK;
/// How high the walls go without, and the attic over the door with them.
const WALLS: f32 = 3.45;
const ATTIC: f32 = 4.02;
/// The doorway, half as wide, and its head.
const DOOR: f32 = 0.62;
const HEAD: f32 = 2.18;
/// The round opening in the ceiling and the middle of it, where the orrery
/// hangs, and how high the sky over it is.
const SKY: f32 = 2.02;
const HUB: [f32; 2] = [0.0, 0.12];
const VAULT: f32 = 1.75;
/// A window: its width, its sill, where its arch springs.
const WIDE: f32 = 1.50;
const SILL: f32 = 0.84;
const SPRING: f32 = 1.72;
/// The wheels over the door: teeth, and module.
const TEETH: usize = 24;
const MODULE: f32 = 0.05;

pub struct OrreryTearoom;

impl CatalogueEntry for OrreryTearoom {
    fn slug(&self) -> &'static str {
        "orrery_tearoom"
    }
    fn name(&self) -> &'static str {
        "Orrery Tearoom"
    }
    fn description(&self) -> &'static str {
        "Tearoom one walks into: wheels turn over the door as its leaves slide apart, brass planets go round under a painted sky, copper urns, leather booths and a great steaming pot on the roof."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Steampunk]
    }
    fn prosperity_band(&self) -> crate::seeded::ProsperityBand {
        super::STEAM_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 6.3,
            min_spawn_dist: 30.0,
        }
    }
    fn walk_in(&self) -> Option<f32> {
        Some(FLOOR - OVER)
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

// ---------------------------------------------------------------------------
// What it is put together from
// ---------------------------------------------------------------------------

/// The night in the dome, the paper on the walls, the leather of the booths
/// and a ceiling that does not shine.
fn night() -> SovereignMaterialSettings {
    finish([0.012, 0.075, 0.330], 0.9, 0.0)
}
fn paper() -> SovereignMaterialSettings {
    finish([0.055, 0.290, 0.370], 0.85, 0.0)
}
fn leather() -> SovereignMaterialSettings {
    finish([0.270, 0.070, 0.030], 0.50, 0.0)
}
/// The same leather for a drawing: what the channels of a back are cut from.
#[derive(Clone, Copy, PartialEq)]
struct Hide;

impl From<Hide> for SovereignMaterialSettings {
    fn from(_: Hide) -> Self {
        leather()
    }
}

fn plaster() -> SovereignMaterialSettings {
    finish([0.70, 0.60, 0.43], 0.92, 0.0)
}
fn marble() -> SovereignMaterialSettings {
    finish([0.66, 0.62, 0.55], 0.30, 0.0)
}

fn on(x: f32, up: f32, z: f32) -> [f32; 3] {
    [x, FLOOR + up, z]
}

/// A straight round bar from `a` to `b`, `ra` and `rb` thick.
fn rod(
    a: [f32; 3],
    b: [f32; 3],
    [ra, rb]: [f32; 2],
    coat: impl Into<SovereignMaterialSettings>,
) -> Generator {
    limb(
        &[[a[0], a[1], a[2], ra], [b[0], b[1], b[2], rb]],
        [10, 2],
        coat,
    )
}

/// A teacup on its saucer, by number: a full one, a turned down one.
fn cup() -> Wrought {
    let mut w = Wrought::new();
    w.drum(
        Coat::Milk,
        [0.075, 0.012],
        [0.0, 0.006, 0.0],
        quat_x(PI),
        0.3,
    );
    w.drum(
        Coat::Milk,
        [0.045, 0.055],
        [0.0, 0.040, 0.0],
        quat_x(PI),
        0.45,
    );
    w.drum(
        Coat::Copper,
        [0.0395, 0.012],
        [0.0, 0.0625, 0.0],
        id_quat(),
        0.0,
    );
    w.drum(
        Coat::Brass,
        [0.049, 0.007],
        [0.0, 0.0600, 0.0],
        id_quat(),
        0.0,
    );
    w.block(Coat::Milk, [0.028, 0.030, 0.008], [0.052, 0.045, 0.0]);
    w
}

/// A round teapot, `coat`, about 0.2 high, its spout to +X.
fn pot(coat: Coat) -> Wrought {
    let mut w = Wrought::new();
    w.drum(coat, [0.095, 0.075], [0.0, 0.050, 0.0], quat_x(PI), 0.35);
    w.drum(coat, [0.095, 0.070], [0.0, 0.122, 0.0], id_quat(), 0.45);
    w.drum(
        Coat::Brass,
        [0.055, 0.014],
        [0.0, 0.163, 0.0],
        id_quat(),
        0.3,
    );
    w.drum(
        Coat::Brass,
        [0.014, 0.026],
        [0.0, 0.182, 0.0],
        id_quat(),
        0.4,
    );
    w.drum(
        Coat::Brass,
        [0.060, 0.014],
        [0.0, 0.007, 0.0],
        id_quat(),
        0.0,
    );
    w.cane(
        coat,
        &[
            [0.070, 0.060, 0.0, 0.026],
            [0.130, 0.095, 0.0, 0.017],
            [0.160, 0.155, 0.0, 0.012],
        ],
    );
    w.cane(
        Coat::Brass,
        &[
            [-0.075, 0.140, 0.0, 0.009],
            [-0.150, 0.130, 0.0, 0.009],
            [-0.145, 0.070, 0.0, 0.009],
            [-0.080, 0.045, 0.0, 0.009],
        ],
    );
    w
}

/// Three plates one over another on a stem, with what belongs on them.
fn cakes() -> Wrought {
    let mut w = Wrought::new();
    w.rod(Coat::Brass, [0.0; 3], [0.0, 0.40, 0.0], 0.008, 0.0);
    w.drum(
        Coat::Brass,
        [0.05, 0.012],
        [0.0, 0.006, 0.0],
        id_quat(),
        0.4,
    );
    for (n, (r, y)) in [(0.15, 0.06), (0.115, 0.20), (0.08, 0.32)]
        .into_iter()
        .enumerate()
    {
        w.drum(Coat::Milk, [r, 0.010], [0.0, y, 0.0], quat_x(PI), 0.12);
        // One kind of cake to a plate.
        let mut cake = Wrought::new();
        let coat = [Coat::RedSilk, Coat::Rope, Coat::Silk][n];
        cake.drum(coat, [0.026, 0.034], [0.0; 3], id_quat(), 0.25);
        cake.drum(Coat::Milk, [0.018, 0.012], [0.0, 0.02, 0.0], id_quat(), 0.5);
        let mut plate = Wrought::new();
        plate.set(&cake, [0.0, y + 0.022, 0.04 - r], id_quat());
        w.round(&plate, [6, 5, 3][n], 0.4 * n as f32);
    }
    w.drum(Coat::Brass, [0.018, 0.03], [0.0, 0.41, 0.0], id_quat(), 0.4);
    w
}

// ---------------------------------------------------------------------------
// The walls
// ---------------------------------------------------------------------------

/// The frame of a window whose hole is in a wall with its face at z = 0, the
/// middle of its sill the origin: an arch of oxblood tile through the whole
/// wall, which also fills the corners of the hole, the peacock's fan in its
/// head, and bars.
fn arched() -> Wrought {
    let r = WIDE / 2.0;
    let spring = SPRING - SILL;
    let z = THICK / 2.0;
    let mut w = Wrought::new();
    const BAND: f32 = 0.335;
    w.strap(
        Coat::Garnet,
        &arc([0.0, spring], r + BAND / 2.0, [-0.10, PI + 0.10], 15),
        [BAND; 2],
        THICK + 0.06,
        z,
    );
    w.strap(
        Coat::Brass,
        &arc([0.0, spring], r + 0.015, [-0.05, PI + 0.05], 15),
        [0.04; 2],
        THICK + 0.10,
        z,
    );
    for e in [-1.0, 1.0] {
        w.block(
            Coat::Garnet,
            [0.172, spring + 0.06, THICK + 0.05],
            [e * (r + 0.074), spring / 2.0 - 0.02, z],
        );
        w.block(
            Coat::Brass,
            [0.24, 0.09, THICK + 0.13],
            [e * (r + 0.11), spring - 0.02, z],
        );
    }
    w.set(&fan(r, 5, FRAC_PI_2, 0.0), [0.0, spring, z], id_quat());
    w.block(Coat::Iron, [WIDE, 0.075, 0.10], [0.0, spring, z]);
    w.block(Coat::Iron, [0.045, spring, 0.06], [0.0, spring / 2.0, z]);
    w.block(
        Coat::Stone,
        [WIDE + 0.50, 0.11, THICK + 0.20],
        [0.0, -0.045, z - 0.02],
    );
    w
}

fn walls() -> Vec<Generator> {
    let wide = 2.0 * (SIDE + THICK);
    let tall = WALLS - 0.06;
    let hole = |x: f32| Opening::window(x, WIDE, [SILL, SPRING + WIDE / 2.0]);
    let door = Opening::door(0.0, 2.0 * DOOR, HEAD);
    let panes = |x: f32| {
        pane(
            [x, (SILL + SPRING) / 2.0, THICK / 2.0 + 0.02],
            [WIDE, SPRING - SILL],
            window_card([0.018, 0.205, 0.150], 4, 3, 0.10, 0.02),
        )
    };
    let frame = arched();
    let mut frames = Wrought::new();
    let mut parts = Vec::new();
    let front: &[Opening] = &[hole(-2.62), door, hole(2.62)];
    let one: &[Opening] = &[hole(0.0)];
    let back: &[Opening] = &[hole(-3.0)];
    for (long, openings, to, turn) in [
        (wide, front, on(0.0, 0.0, FRONT), id_quat()),
        (wide, back, on(0.0, 0.0, BACK), quat_y(PI)),
        (
            FAR - NEAR,
            one,
            on(SIDE + THICK, 0.0, -1.20),
            quat_y(-FRAC_PI_2),
        ),
        (
            FAR - NEAR,
            one,
            on(-SIDE - THICK, 0.0, -1.20),
            quat_y(FRAC_PI_2),
        ),
    ] {
        let side = long < wide;
        // A side's window is over the booth, not in its middle.
        let shift = if side { (NEAR + FAR) / 2.0 + 1.20 } else { 0.0 };
        let e = if to[0] > 0.0 { 1.0 } else { -1.0 };
        let moved: Vec<Opening> = openings
            .iter()
            .map(|hole| Opening {
                x: hole.x - if side { e * shift } else { 0.0 },
                ..*hole
            })
            .collect();
        let to_wall = plus(to, [0.0, 0.0, if side { shift } else { 0.0 }]);
        let wall = Wall {
            wide: long,
            tall,
            thick: THICK,
            openings: &moved,
        };
        parts.extend(carried(wall.of(Coat::Cream, paper()), to_wall, turn, 1.0));
        for hole in moved.iter().filter(|hole| hole.sill > 0.0) {
            parts.extend(carried(vec![panes(hole.x)], to_wall, turn, 1.0));
            frames.set(
                &frame,
                plus(to_wall, crate::making::turned(turn, [hole.x, SILL, 0.0])),
                turn,
            );
        }
    }
    parts.push(frames.part([0.0; 3], id_quat()));
    parts
}

/// The bands, the corner piers, the cornice, and the attic over the door.
fn dressing() -> Vec<Generator> {
    let mut parts = Vec::new();
    let [x, z] = [SIDE + THICK, (FRONT + BACK) / 2.0];
    let deep = (BACK - FRONT) / 2.0;
    for (y, tall, out, coat) in [
        (0.30, 0.60, 0.05, Coat::Oxblood),
        (0.64, 0.08, 0.08, Coat::Stone),
        (WALLS - 0.36, 0.16, 0.035, Coat::Garnet),
        (WALLS - 0.05, 0.22, 0.20, Coat::Stone),
        (WALLS + 0.09, 0.07, 0.28, Coat::Patina),
    ] {
        // Not across the door: its lower courses stop at the leaves.
        let low = y < 1.0;
        for e in [-1.0, 1.0] {
            if low {
                let from = 2.0 * DOOR + 0.10;
                let long = x + out - from;
                parts.push(slab(
                    [long, tall, 0.10],
                    on(e * (from + long / 2.0), y, FRONT - out + 0.05),
                    coat,
                ));
            }
            parts.push(slab(
                [0.10, tall, 2.0 * (deep + out) - 0.20],
                on(e * (x + out - 0.05), y, z),
                coat,
            ));
        }
        if !low {
            parts.push(slab(
                [2.0 * (x + out), tall, 0.10],
                on(0.0, y, FRONT - out + 0.05),
                coat,
            ));
        }
        parts.push(slab(
            [2.0 * (x + out), tall, 0.10],
            on(0.0, y, BACK + out - 0.05),
            coat,
        ));
    }
    // Iron piers at the corners, each with a brass bud on the cornice.
    for (px, pz) in [(-x, FRONT), (x, FRONT), (-x, BACK), (x, BACK)] {
        parts.push(firm(slab(
            [0.34, WALLS - 0.18, 0.34],
            on(px, (WALLS - 0.18) / 2.0, pz),
            Coat::Iron,
        )));
        for (y, out) in [(0.16, 0.46), (0.72, 0.42), (WALLS - 0.26, 0.44)] {
            parts.push(slab([out, 0.12, out], on(px, y, pz), Coat::Brass));
        }
        parts.push(slab(
            [0.42, 0.24, 0.42],
            on(px, WALLS + 0.21, pz),
            Coat::Stone,
        ));
    }
    for (px, pz) in [(-x, FRONT), (x, FRONT)] {
        parts.extend(bud(on(px, WALLS + 0.32, pz), 0.62, Coat::Brass));
    }
    // Iron strips, and fields of lozenges between, where a wall has no window.
    let foot = 0.72;
    let tall = WALLS - 0.48 - foot;
    let mut field = |middle: f32, long: f32, face: [f32; 3], turn| {
        let mut all = vec![slab(
            [long, tall - 0.24, 0.06],
            [middle, foot + tall / 2.0, -0.01],
            Coat::Diaper(0.34),
        )];
        for e in [-0.5, 0.5] {
            let x = middle + e * (long + 0.16);
            all.push(slab(
                [0.16, tall, 0.16],
                [x, foot + tall / 2.0, -0.01],
                Coat::Iron,
            ));
        }
        for y in [foot + 0.06, foot + tall - 0.06] {
            all.push(slab([long, 0.12, 0.12], [middle, y, -0.01], Coat::Garnet));
        }
        parts.extend(carried(all, face, turn, 1.0));
    };
    field(2.55, 2.10, on(0.0, 0.0, BACK), quat_y(PI));
    field(0.0, 1.55, on(0.0, 0.0, BACK), quat_y(PI));
    for e in [-1.0, 1.0] {
        field(
            0.0,
            1.90,
            on(e * (SIDE + THICK), 0.0, 1.62),
            quat_y(-e * FRAC_PI_2),
        );
    }
    // The attic, and a field of enamel for the wheels to stand before.
    parts.push(firm(slab(
        [3.10, ATTIC - WALLS + 0.10, 0.50],
        on(0.0, (ATTIC + WALLS) / 2.0, FRONT + 0.17),
        Coat::Cream,
    )));
    parts.push(slab(
        [3.34, 0.14, 0.72],
        on(0.0, ATTIC + 0.06, FRONT + 0.14),
        Coat::Stone,
    ));
    parts.push(slab(
        [2.70, ATTIC - HEAD - 0.20, 0.04],
        on(0.0, (ATTIC + HEAD) / 2.0 + 0.08, FRONT - 0.262),
        paper(),
    ));
    parts.push(slab(
        [2.60, ATTIC - HEAD - 0.22, 0.22],
        on(0.0, (ATTIC + HEAD) / 2.0 + 0.08, FRONT - 0.140),
        Coat::Garnet,
    ));
    let mut w = Wrought::new();
    let [low, high] = [HEAD + 0.18, ATTIC - 0.02];
    w.ring(
        Coat::Brass,
        &[[-1.35, low], [1.35, low], [1.35, high], [-1.35, high]],
        0.07,
        0.05,
        -0.30,
    );
    for e in [-1.0, 1.0] {
        w.coin(Coat::Brass, [0.05, 0.08], [e * 1.35, low, -0.31]);
        w.coin(Coat::Brass, [0.05, 0.08], [e * 1.35, high, -0.31]);
    }
    parts.push(w.part(on(0.0, 0.0, FRONT), id_quat()));
    parts
}

/// The two leaves with their racks, and the wheels that stand on these.
fn door() -> Vec<Generator> {
    const LEAF: f32 = DOOR + 0.03;
    const BY: f32 = 0.60;
    let pitch = PI * MODULE;
    let r = MODULE * TEETH as f32 / 2.0;
    // Where a wheel's pitch circle touches its rack.
    let line = HEAD + 0.13;
    let z = FRONT - 0.085;
    let mut parts = Vec::new();
    for e in [-1.0_f32, 1.0] {
        let middle = on(e * LEAF / 2.0, HEAD / 2.0, z);
        let panel = slab([LEAF - 0.006, HEAD - 0.04, 0.05], middle, Coat::Walnut);
        let mut w = Wrought::new();
        // Drawn about the foot of the meeting edge.
        for side in [-1.0, 1.0] {
            let z = 0.030 * side;
            w.block(
                Coat::Brass,
                [LEAF - 0.04, 0.20, 0.014],
                [e * LEAF / 2.0, 0.13, z],
            );
            w.block(
                Coat::Iron,
                [0.05, HEAD - 0.06, 0.020],
                [e * 0.030, HEAD / 2.0, z],
            );
            w.set(
                &ring([0.215, 0.05, 0.024]),
                [e * LEAF / 2.0, 1.45, z],
                id_quat(),
            );
            let whiplash = curl(Coat::Brass, 0.62, 0.032);
            w.set(
                &whiplash,
                [e * 0.20, 0.30, z * 1.1],
                if e > 0.0 { id_quat() } else { quat_y(PI) },
            );
            w.rod(
                Coat::Brass,
                [e * 0.085, 0.88, z * 2.3],
                [e * 0.085, 1.22, z * 2.3],
                0.016,
                0.0,
            );
            for y in [0.90, 1.20] {
                w.block(Coat::Brass, [0.02, 0.02, 0.05], [e * 0.085, y, z * 1.6]);
            }
        }
        w.coin(Coat::Amber, [0.20, 0.066], [e * LEAF / 2.0, 1.45, 0.0]);
        // A wheel of six spokes over each light.
        for i in 0..3 {
            w.block_turned(
                Coat::Brass,
                [0.022, 0.40, 0.078],
                [e * LEAF / 2.0, 1.45, 0.0],
                quat_z(PI / 3.0 * i as f32),
            );
        }
        w.coin(Coat::Brass, [0.055, 0.086], [e * LEAF / 2.0, 1.45, 0.0]);
        // The rack: its teeth up, as deep as the wheel, and a tooth of one
        // side where the other has a gap.
        w.block(
            Coat::OldBrass,
            [LEAF + 0.10, 0.09, 0.07],
            [
                e * (LEAF / 2.0 - 0.05),
                line - 0.115 + 0.003 * e,
                -0.045 + 0.003 * e,
            ],
        );
        w.block(
            Coat::Iron,
            [LEAF - 0.10, 0.10, 0.045],
            [e * LEAF / 2.0, line - 0.155, -0.010],
        );
        let shift = if e < 0.0 { 0.5 } else { 0.0 };
        for i in 0..=4 {
            let x = r - (i as f32 + shift) * pitch;
            if x > -0.07 {
                w.stump(
                    Coat::Brass,
                    [0.085, 0.10, 0.066],
                    [e * x, line - 0.030, -0.045 + 0.003 * e],
                    id_quat(),
                    0.45,
                );
            }
        }
        parts.push(slid(
            panel,
            e * BY,
            vec![w.part(on(0.0, 0.0, z), id_quat())],
        ));
        // The wheel: it has turned by the leaf's way over its own radius.
        let wheel = Wheel {
            thick: 0.072,
            arms: if e < 0.0 { 5 } else { 6 },
            coats: [Coat::Brass, Coat::Garnet, Coat::Steel],
        };
        let mut wheel = wheel.drawn(TEETH, MODULE).part(
            on(e * r, line + r, FRONT - 0.345 + 0.002 * e),
            quat_z(if e < 0.0 { 0.0 } else { PI / TEETH as f32 }),
        );
        let near = (2.3_f32.powi(2) + r.powi(2) - (LEAF / 2.0).powi(2)).sqrt();
        wheel.spin = Some(Spin::about(
            [0.0, 0.0, 1.0],
            SpinTerm::Opens {
                turn: Fp(e * (BY / r).to_degrees()),
                near: Fp(near),
            },
        ));
        parts.push(wheel);
        parts.push(rod(
            on(e * r, line + r, FRONT - 0.20),
            on(e * r, line + r, FRONT - 0.45),
            [0.045; 2],
            Coat::Steel,
        ));
    }
    // The rail the leaves run on, over the whole of their way.
    parts.push(slab(
        [4.0 * DOOR + 0.20, 0.07, 0.10],
        on(0.0, 0.0, FRONT - 0.10),
        Coat::Steel,
    ));
    // The jambs, lined in stone.
    for e in [-1.0, 1.0] {
        parts.push(slab(
            [0.05, HEAD, THICK - 0.02],
            on(e * (DOOR - 0.012), HEAD / 2.0, FRONT + THICK / 2.0),
            Coat::Stone,
        ));
    }
    parts
}

// ---------------------------------------------------------------------------
// The roof
// ---------------------------------------------------------------------------

/// The flat roof, the drum with its round lights, the copper dome, and the
/// small orrery on it that the wind would like to have.
fn roof() -> Vec<Generator> {
    let [hx, hz] = HUB;
    let mut parts = opened(
        [SIDE + THICK + 0.05, FRONT - 0.05, BACK + 0.05],
        [WALLS + 0.01, 0.10],
        &Coat::Patina.into(),
    );
    let foot = WALLS + 0.10;
    // The drum is open within: one looks up through it.
    let mut light = Wrought::new();
    light.coin(Coat::Room, [0.15, 0.04], [0.0, 0.34, -2.52]);
    light.set(&ring([0.165, 0.045, 0.07]), [0.0, 0.34, -2.525], id_quat());
    let mut w = Wrought::new();
    let mut wall = Wrought::new();
    wall.annulus(Coat::Ivory, [2.32, 0.40, 0.66], 24, 0.0);
    wall.annulus(Coat::Garnet, [2.46, 0.30, 0.14], 24, 0.25);
    wall.annulus(Coat::Stone, [2.50, 0.34, 0.10], 24, -0.29);
    w.set(
        &wall,
        [0.0, 0.33, 0.0],
        quat_mul(quat_y(PI / 24.0), quat_x(FRAC_PI_2)),
    );
    w.round(&light, 12, 0.0);
    parts.push(w.part(on(hx, foot, hz), id_quat()));
    // The dome is hollow too, for its foot would lie across the vault.
    let mut scales = dome(on(hx, foot + 0.66, hz), [2.46, 1.62], 28, 12, Coat::Scales);
    scales[0].kind = with_cut(scales[0].kind.clone(), [0.0, 1.0], [0.0, 1.0], 0.93);
    parts.extend(scales);
    // What the dome is founded on for whoever lands on it.
    parts.push(firm(drum(
        1.55,
        0.50,
        18,
        on(hx, foot + 1.62, hz),
        Coat::Patina,
    )));
    let top = on(hx, foot + 2.26, hz);
    parts.push(drum(0.32, 0.12, 16, top, Coat::Brass));
    parts.push(rod(
        top,
        plus(top, [0.0, 0.62, 0.0]),
        [0.055, 0.040],
        Coat::Steel,
    ));
    let sun = plus(top, [0.0, 0.78, 0.0]);
    parts.push(boss([0.20; 3], [10, 14], sun, Coat::Brass));
    // Two planets on one arm go round it.
    let hub = plus(sun, [0.0, -0.32, 0.0]);
    let mut arm = Wrought::new();
    arm.rod(
        Coat::Brass,
        plus(hub, [-0.50, 0.0, 0.0]),
        plus(hub, [0.80, 0.0, 0.0]),
        0.017,
        0.0,
    );
    for (x, ball, coat) in [(-0.50, 0.085, Coat::Copper), (0.80, 0.125, Coat::Enamel)] {
        let end = plus(hub, [x, 0.0, 0.0]);
        arm.rod(Coat::Brass, end, plus(end, [0.0, 0.18, 0.0]), 0.014, 0.0);
        ball_of(
            &mut arm,
            coat,
            ball,
            plus(end, [0.0, 0.18 + ball * 0.8, 0.0]),
        );
    }
    parts.push(turning(
        drum(0.07, 0.05, 10, hub, Coat::Steel),
        [0.0, 1.0, 0.0],
        steady(14.0),
        vec![arm.here()],
    ));
    parts
}

/// A brass ring for a round light: its radius, how wide and how deep it is.
fn ring(size: [f32; 3]) -> Wrought {
    let mut w = Wrought::new();
    w.annulus(Coat::Brass, size, 14, 0.0);
    w
}

/// A ball of straight rings round `at`: what can be bound, where a round one
/// takes a part of its own.
fn ball_of(w: &mut Wrought, coat: Coat, r: f32, at: [f32; 3]) {
    for (y, tall, wide, taper, turn) in [
        (0.25, 0.50, 1.0, 0.134, id_quat()),
        (0.73, 0.46, 0.866, 0.60, id_quat()),
        (-0.25, 0.50, 1.0, 0.134, quat_x(PI)),
        (-0.73, 0.46, 0.866, 0.60, quat_x(PI)),
    ] {
        w.drum(
            coat,
            [wide * r, tall * r],
            plus(at, [0.0, y * r, 0.0]),
            turn,
            taper,
        );
    }
}

/// The great pot on the attic, and its steam: the sign of the house.
fn sign() -> Vec<Generator> {
    let foot = on(-0.12, ATTIC + 0.13, FRONT + 0.14);
    let body = [
        (0.0, 0.0),
        (0.30, 0.0),
        (0.30, 0.06),
        (0.25, 0.09),
        (0.47, 0.30),
        (0.50, 0.46),
        (0.42, 0.66),
        (0.26, 0.78),
        (0.28, 0.82),
        (0.20, 0.90),
        (0.0, 0.94),
    ];
    let mut w = Wrought::new();
    for (r, y, h) in [(0.505, 0.44, 0.045), (0.285, 0.80, 0.04)] {
        w.drum(Coat::Brass, [r, h], [0.0, y, 0.0], id_quat(), 0.0);
    }
    ball_of(&mut w, Coat::Brass, 0.07, [0.0, 0.99, 0.0]);
    w.cane(
        Coat::Brass,
        &[
            [-0.36, 0.68, 0.0, 0.045],
            [-0.66, 0.74, 0.0, 0.042],
            [-0.78, 0.52, 0.0, 0.040],
            [-0.70, 0.28, 0.0, 0.040],
            [-0.44, 0.24, 0.0, 0.045],
        ],
    );
    let spout = [
        [0.36, 0.30, 0.0, 0.13],
        [0.60, 0.40, 0.0, 0.090],
        [0.72, 0.66, 0.0, 0.065],
        [0.88, 0.84, 0.0, 0.052],
    ];
    let spout = spout.map(|[x, y, z, r]| [foot[0] + x, foot[1] + y, foot[2] + z, r]);
    vec![
        thrown(&body, 22, foot, Coat::Copper),
        limb(&spout, [9, 3], Coat::Copper),
        w.part(foot, id_quat()),
        fx::steam_vent(plus(foot, [0.93, 0.92, 0.0]), 0x0EE1),
    ]
}

/// Behind: the boiler that heats the urns, its chimney and its pipes.
fn works() -> Vec<Generator> {
    let foot = on(1.35, 0.0, BACK + 0.72);
    let mut parts = vec![
        firm(slab(
            [2.3, 0.24, 1.10],
            plus(foot, [0.15, -0.14, -0.10]),
            Coat::Stone,
        )),
        firm(drum(
            0.50,
            1.62,
            18,
            plus(foot, [0.0, 0.79, 0.0]),
            Coat::Copper,
        )),
        boss(
            [0.50, 0.26, 0.50],
            [8, 18],
            plus(foot, [0.0, 1.60, 0.0]),
            Coat::Copper,
        ),
    ];
    let mut w = Wrought::new();
    for y in [0.10, 0.78, 1.52] {
        w.drum(Coat::Brass, [0.525, 0.07], [0.0, y, 0.0], id_quat(), 0.0);
    }
    let mut rivet = Wrought::new();
    rivet.coin(Coat::Brass, [0.018, 0.05], [0.0, 0.0, -0.50]);
    let mut ring = Wrought::new();
    ring.round(&rivet, 16, 0.0);
    for y in [0.20, 0.68, 0.88, 1.42] {
        w.set(&ring, [0.0, y, 0.0], id_quat());
    }
    // The fire door looks away from the house.
    w.set(
        Wrought::new()
            .coin(Coat::Steel, [0.20, 0.08], [0.0; 3])
            .coin(Coat::Fire, [0.11, 0.09], [0.0, 0.0, 0.0])
            .block(Coat::Steel, [0.03, 0.24, 0.10], [-0.04, 0.0, 0.0])
            .block(Coat::Steel, [0.03, 0.24, 0.10], [0.05, 0.0, 0.0]),
        [0.0, 0.42, 0.50],
        quat_y(PI),
    );
    // The chimney, up past the cornice.
    let flue = [0.92, 0.0, -0.10];
    for (r0, r1, y0, y1) in [(0.20, 0.17, 0.0, 2.2), (0.17, 0.15, 2.2, 4.7)] {
        w.rod(
            Coat::Steel,
            plus(flue, [0.0, y0, 0.0]),
            plus(flue, [0.0, y1, 0.0]),
            r0,
            1.0 - r1 / r0,
        );
    }
    for y in [0.9, 2.2, 3.3, 4.55] {
        w.drum(
            Coat::Brass,
            [0.215, 0.08],
            plus(flue, [0.0, y, 0.0]),
            id_quat(),
            0.0,
        );
    }
    w.drum(
        Coat::Steel,
        [0.24, 0.16],
        plus(flue, [0.0, 4.72, 0.0]),
        quat_x(PI),
        0.3,
    );
    w.cane(
        Coat::Steel,
        &[[0.30, 1.50, 0.0, 0.10], [0.92, 1.62, -0.10, 0.10]],
    );
    // Two pipes into the wall.
    for (x, y, coat) in [(-0.20, 1.95, Coat::Brass), (0.14, 2.12, Coat::Copper)] {
        w.cane(
            coat,
            &[[x, 1.55, 0.0, 0.05], [x, y, 0.0, 0.05], [x, y, -0.80, 0.05]],
        );
        w.coin(Coat::OldBrass, [0.11, 0.06], [x, y, -0.70]);
        w.drum(Coat::OldBrass, [0.075, 0.07], [x, y, 0.0], id_quat(), 0.0);
    }
    parts.push(w.part(foot, id_quat()));
    parts.extend(gauge(plus(foot, [0.0, 1.12, 0.48]), 0.13, quat_y(PI)));
    parts.push(fx::furnace_smoke(
        plus(foot, plus(flue, [0.0, 4.9, 0.0])),
        0x0EE2,
    ));
    // Coal for it, and crates of tea.
    for (i, (x, y, size)) in [
        (-1.45, 0.26, 0.62),
        (-2.10, 0.22, 0.54),
        (-1.52, 0.70, 0.44),
    ]
    .into_iter()
    .enumerate()
    {
        let at = on(x + 0.6, y, BACK + 0.48);
        let turn = quat_y(0.16 * jitter(i, 3));
        parts.push(tipped(
            slab([size, size * 0.84, size * 0.84], at, Coat::Walnut),
            turn,
        ));
        for e in [-0.5, 0.5] {
            parts.push(tipped(
                slab(
                    [size + 0.03, 0.05, size * 0.84 + 0.03],
                    plus(at, [0.0, e * size * 0.62, 0.0]),
                    Coat::OldBrass,
                ),
                turn,
            ));
        }
    }
    parts
}

// ---------------------------------------------------------------------------
// The sky and what moves in it
// ---------------------------------------------------------------------------

/// A flat roof or a ceiling with the square left open that the sky stands in:
/// `half` its width, from `z0` to `z1`, its underside at `low`.
fn opened(
    [half, z0, z1]: [f32; 3],
    [low, thick]: [f32; 2],
    coat: &SovereignMaterialSettings,
) -> Vec<Generator> {
    let [hx, hz] = HUB;
    [
        [-half, half, z0, hz - SKY],
        [-half, half, hz + SKY, z1],
        [-half, hx - SKY, hz - SKY, hz + SKY],
        [hx + SKY, half, hz - SKY, hz + SKY],
    ]
    .map(|[x0, x1, z0, z1]| {
        firm(slab(
            [x1 - x0, thick, z1 - z0],
            on((x0 + x1) / 2.0, low + thick / 2.0, (z0 + z1) / 2.0),
            coat.clone(),
        ))
    })
    .to_vec()
}

/// The ceiling with its round opening, the painted vault, its stars.
fn sky() -> Vec<Generator> {
    let [hx, hz] = HUB;
    let mut parts = Vec::new();
    // Round the square the circle stands in.
    parts.extend(opened(
        [SIDE + 0.02, NEAR - 0.02, FAR + 0.02],
        [HIGH, 0.14],
        &plaster(),
    ));
    let mut w = Wrought::new();
    let flat = quat_x(FRAC_PI_2);
    let mut round = Wrought::new();
    // Its corners, and two mouldings: a flat drawing laid against a ceiling.
    round.annulus(Coat::Silk, [SKY + 0.43, 0.86, 0.05], 24, 0.0);
    round.annulus(Coat::Brass, [SKY + 0.02, 0.10, 0.16], 24, 0.0);
    round.annulus(Coat::Garnet, [SKY + 0.17, 0.13, 0.09], 24, 0.0);
    round.annulus(Coat::Brass, [SKY + 0.86, 0.05, 0.08], 24, 0.0);
    let mut stud = Wrought::new();
    stud.coin(Coat::Brass, [0.035, 0.12], [0.0, SKY + 0.17, 0.0]);
    round.dialled(&stud, 24);
    w.set(&round, on(hx, HIGH - 0.01, hz), flat);
    w.block(
        Coat::Brass,
        [2.0 * SIDE, 0.05, 0.06],
        on(0.0, HIGH - 0.03, NEAR + 0.03),
    );
    w.block(
        Coat::Brass,
        [2.0 * SIDE, 0.05, 0.06],
        on(0.0, HIGH - 0.03, FAR - 0.03),
    );
    // Stars, each where it turns its face to the floor.
    let mut stars = [Wrought::new(), Wrought::new()];
    for (star, r) in stars.iter_mut().zip([0.075_f32, 0.042]) {
        let points: Vec<P> = (0..10_u32)
            .map(|i| {
                let turn = PI * i as f32 / 5.0;
                let r = if i.is_multiple_of(2) { r } else { 0.42 * r };
                [r * turn.sin(), r * turn.cos()]
            })
            .collect();
        star.sheet(Coat::Lamp, &points, 0.0);
    }
    for i in 0..30 {
        let t = 0.10 + 1.25 * ((i as f32 * 0.618_034).fract());
        let turn = 2.399_963 * i as f32;
        // On the inner face of the vault, which is hollowed toward its axis.
        let [r, y] = [0.94 * (SKY + 0.05) * t.cos(), (VAULT + 0.03) * t.sin()];
        // Its face looks along -Z: at the middle of the room.
        let way = quat_mul(quat_y(FRAC_PI_2 - turn), quat_x(-t));
        w.set(
            &stars[usize::from(i % 4 != 0)],
            on(hx + r * turn.cos(), HIGH + y, hz + r * turn.sin()),
            way,
        );
    }
    parts.push(w.part([0.0; 3], id_quat()));
    let mut shell: Vec<(f32, f32)> = Vec::new();
    for i in 0..=8 {
        let t = FRAC_PI_2 * i as f32 / 8.0;
        shell.push(((SKY + 0.05) * t.cos().max(0.0), (VAULT + 0.05) * t.sin()));
    }
    // Hollowed: an outline that ends off the axis is given a lid, and one
    // would look up at that.
    let mut vault = thrown(&shell, 28, on(hx, HIGH, hz), night());
    vault.kind = with_cut(vault.kind, [0.0, 1.0], [0.0, 1.0], 0.95);
    parts.push(vault);
    parts
}

/// One planet: how far out it goes, how far its arm is under the sun, how
/// fast it goes (degrees a second), how large it is and of what.
struct Planet {
    out: f32,
    under: f32,
    rate: f32,
    r: f32,
    coat: Coat,
    /// A ring round it; a moon, which goes round it on an arm of its own.
    ring: bool,
    moon: bool,
}

const PLANETS: [Planet; 6] = [
    planet(0.52, 0.34, 15.0, 0.060, Coat::Steel),
    planet(0.80, 0.42, 9.5, 0.095, Coat::Copper),
    Planet {
        moon: true,
        ..planet(1.12, 0.50, 6.5, 0.105, Coat::Enamel)
    },
    planet(1.42, 0.58, 4.5, 0.080, Coat::Garnet),
    planet(1.82, 0.66, 2.75, 0.190, Coat::Honey),
    Planet {
        ring: true,
        ..planet(2.32, 0.74, 1.75, 0.150, Coat::Patina)
    },
];

const fn planet(out: f32, under: f32, rate: f32, r: f32, coat: Coat) -> Planet {
    Planet {
        out,
        under,
        rate,
        r,
        coat,
        ring: false,
        moon: false,
    }
}

/// The orrery: a sun that lights the room, its stem out of the crown of the
/// vault with a wheel on it, and the planets on their arms.
fn orrery() -> Vec<Generator> {
    let [hx, hz] = HUB;
    let sun = on(hx, HIGH + 0.20, hz);
    let crown = HIGH + VAULT;
    let mut parts = vec![
        rod(
            on(hx, crown, hz),
            on(hx, HIGH - 0.66, hz),
            [0.045, 0.038],
            Coat::Brass,
        ),
        crate::making::light::lit(
            boss([0.23; 3], [12, 18], sun, Coat::Lamp),
            Lamp::Bulb { over: 3.5 },
        ),
    ];
    let mut w = Wrought::new();
    // The sun's cage, and rays of brass.
    let mut rib = Wrought::new();
    let bow: Vec<P> = arc([0.0, 0.0], 0.262, [-FRAC_PI_2, FRAC_PI_2], 9);
    rib.strap(Coat::Brass, &bow, [0.016; 2], 0.016, 0.0);
    w.round(&rib, 6, 0.0);
    let mut ray = Wrought::new();
    ray.sheet(
        Coat::Brass,
        &[[0.22, -0.030], [0.22, 0.030], [0.43, 0.0]],
        0.0,
    );
    w.round(&ray, 12, 0.13);
    w.drum(Coat::Steel, [0.07, 0.10], [0.0, 0.30, 0.0], id_quat(), 0.2);
    w.drum(
        Coat::OldBrass,
        [0.055, 0.50],
        [0.0, -0.60, 0.0],
        id_quat(),
        0.0,
    );
    ball_of(&mut w, Coat::Brass, 0.085, [0.0, -0.93, 0.0]);
    parts.push(w.part(sun, id_quat()));
    for (k, planet) in PLANETS.into_iter().enumerate() {
        let hub = plus(sun, [0.0, -planet.under, 0.0]);
        let turn = 2.45 * k as f32 + 0.6;
        let [c, s] = [turn.cos(), turn.sin()];
        let end = plus(hub, [planet.out * c, 0.0, planet.out * s]);
        let mut arm = Wrought::new();
        let tail = 0.16 + 0.05 * k as f32;
        arm.rod(
            Coat::Brass,
            plus(hub, [-tail * c, 0.0, -tail * s]),
            end,
            0.011 + 0.0012 * k as f32,
            0.0,
        );
        let weight = 0.030 + 0.006 * k as f32;
        arm.drum(
            Coat::OldBrass,
            [weight, 1.5 * weight],
            plus(hub, [-tail * c, 0.0, -tail * s]),
            id_quat(),
            0.0,
        );
        // It stands on a pin over its arm, or hangs under it.
        let up = if k % 2 == 0 { 1.0 } else { -1.0 };
        let at = plus(end, [0.0, up * (planet.r + 0.055), 0.0]);
        arm.rod(Coat::Brass, end, at, 0.010, 0.0);
        ball_of(&mut arm, planet.coat, planet.r, at);
        arm.drum(
            Coat::Brass,
            [planet.r * 1.012, planet.r * 0.10],
            at,
            quat_z(0.35),
            0.0,
        );
        if planet.ring {
            let mut ring = Wrought::new();
            ring.annulus(
                Coat::Brass,
                [1.72 * planet.r, 0.52 * planet.r, 0.012],
                20,
                0.0,
            );
            // What carries it, through the middle of the planet.
            ring.block(Coat::Brass, [3.44 * planet.r, 0.014, 0.008], [0.0; 3]);
            arm.set(&ring, at, quat_mul(quat_x(FRAC_PI_2 + 0.32), id_quat()));
        }
        let mut carried = vec![arm.here()];
        if planet.moon {
            let out = planet.r + 0.11;
            let mut moon = Wrought::new();
            moon.rod(Coat::Brass, at, plus(at, [out, 0.02, 0.0]), 0.007, 0.0);
            ball_of(&mut moon, Coat::Milk, 0.036, plus(at, [out, 0.02, 0.0]));
            carried.push(turning(
                drum(0.018, 2.0 * planet.r + 0.05, 8, at, Coat::Brass),
                [0.0, 1.0, 0.0],
                steady(6.0 * planet.rate),
                vec![moon.here()],
            ));
        }
        parts.push(turning(
            drum(0.062, 0.055, 12, hub, Coat::Steel),
            [0.0, 1.0, 0.0],
            steady(planet.rate),
            carried,
        ));
    }
    // The wheels that drive it, flat under the crown.
    let great = Run::new([0.0, 0.0], 36, 0.030, 3.0);
    let pinion = great.meshed(18, 0.7);
    let flat = quat_x(FRAC_PI_2);
    for (run, arms) in [(great, 6), (pinion, 0)] {
        let wheel = Wheel {
            thick: 0.05,
            arms,
            coats: [Coat::Brass, Coat::Copper, Coat::Steel],
        };
        let at = crate::making::turned(flat, [run.at[0], run.at[1], 0.0]);
        parts.push(wheel.turned_on(&run, plus(on(hx, HIGH + 0.98, hz), at), flat));
        if arms == 0 {
            let at = plus(on(hx, HIGH + 0.98, hz), at);
            parts.push(rod(at, plus(at, [0.0, 0.62, 0.0]), [0.022; 2], Coat::Steel));
        }
    }
    parts
}

/// The floor: octagons, the planets' paths laid in brass, a sun in the
/// middle; and the foot of the walls.
fn floor() -> Vec<Generator> {
    let [hx, hz] = HUB;
    let mut parts = vec![firm(slab(
        [2.0 * SIDE + 0.04, 0.12, FAR - NEAR + 0.04],
        on(0.0, -0.045, (NEAR + FAR) / 2.0),
        Coat::Floor,
    ))];
    let mut w = Wrought::new();
    let flat = quat_x(-FRAC_PI_2);
    let mut inlay = Wrought::new();
    for (k, r) in [0.52, 0.80, 1.12, 1.42, 1.82].into_iter().enumerate() {
        inlay.annulus(Coat::Brass, [r, 0.026, 0.030], 24, 0.003 * (k % 2) as f32);
    }
    inlay.coin(Coat::Enamel, [0.40, 0.024], [0.0; 3]);
    let mut ray = Wrought::new();
    ray.sheet(
        Coat::Brass,
        &[[-0.045, 0.12], [0.045, 0.12], [0.0, 0.36]],
        -0.017,
    );
    inlay.dialled(&ray, 12);
    inlay.coin(Coat::Brass, [0.12, 0.034], [0.0; 3]);
    w.set(&inlay, on(hx, 0.018, hz), flat);
    parts.push(w.part([0.0; 3], id_quat()));
    // The dado: boards, a rail, and a band of brass over it.
    let mut dado = |[wide, deep]: [f32; 2], x: f32, z: f32| {
        // Thicker than the boards, and a hair shorter.
        let thin = |v: f32, by: f32| if v < 0.1 { v + by } else { v - 0.2 * by };
        parts.push(firm(slab([wide, 0.76, deep], on(x, 0.38, z), Coat::Walnut)));
        parts.push(slab(
            [thin(wide, 0.05), 0.06, thin(deep, 0.05)],
            // A side's lies a hair over the one it meets in the corner.
            on(x, if wide < 0.1 { 0.779 } else { 0.775 }, z),
            Coat::Brass,
        ));
        parts.push(slab(
            [thin(wide, 0.03), 0.12, thin(deep, 0.03)],
            on(x, 0.065, z),
            Coat::Steel,
        ));
        parts.push(slab(
            [thin(wide, -0.02), 0.20, thin(deep, -0.02)],
            on(x, HIGH - 0.18, z),
            Coat::Garnet,
        ));
    };
    let long = SIDE - DOOR - 0.04;
    for e in [-1.0, 1.0] {
        dado([long, 0.05], e * (SIDE - long / 2.0), NEAR + 0.02);
        dado(
            [0.05, FAR - NEAR - 0.06],
            e * (SIDE - 0.02),
            (NEAR + FAR) / 2.0,
        );
    }
    dado([2.0 * SIDE - 0.06, 0.05], 0.0, FAR - 0.02);
    parts.push(slab(
        [2.0 * DOOR + 0.10, 0.20, 0.04],
        on(0.0, HIGH - 0.18, NEAR + 0.02),
        Coat::Garnet,
    ));
    // Panels of ribs on the boards.
    let mut w = Wrought::new();
    for i in 0..13 {
        let z = NEAR + 0.30 + 0.43 * i as f32;
        for e in [-1.0, 1.0] {
            w.block(
                Coat::Walnut,
                [0.03, 0.52, 0.045],
                on(e * (SIDE - 0.055), 0.43, z),
            );
        }
    }
    parts.push(w.part([0.0; 3], id_quat()));
    parts
}

// ---------------------------------------------------------------------------
// The room
// ---------------------------------------------------------------------------

/// How long a bench of a booth is.
const BENCH: f32 = 1.34;

/// One bench of a booth for two, its front to -Z: what is plain of it.
fn bench() -> Vec<Generator> {
    vec![
        firm(slab([BENCH, 0.34, 0.50], [0.0, 0.17, 0.02], Coat::Walnut)),
        firm(slab(
            [BENCH + 0.02, 1.13, 0.09],
            [0.0, 0.575, 0.30],
            Coat::Walnut,
        )),
        slab([BENCH + 0.06, 0.07, 0.16], [0.0, 1.17, 0.29], Coat::Brass),
        slab([BENCH + 0.02, 0.06, 0.03], [0.0, 0.06, -0.235], Coat::Brass),
        seat([0.0, 0.47, -0.03], 2),
    ]
}

/// The leather on it, in channels.
fn channels() -> crate::making::wrought::Wrought<Hide> {
    let mut w = crate::making::wrought::Wrought::new();
    w.block(Hide, [BENCH - 0.02, 0.12, 0.50], [0.0, 0.40, 0.0]);
    for (y, z, r) in [(0.42, -0.235, 0.048), (1.08, 0.225, 0.060)] {
        let end = BENCH / 2.0 - 0.004;
        w.rod(Hide, [-end, y, z], [end, y, z], r, 0.0);
    }
    for x in row(9, 0.146) {
        w.rod(Hide, [x, 0.44, 0.235], [x, 1.06, 0.235], 0.072, 0.0);
    }
    w
}

/// A booth against a wall at its back, which is +X: two benches, the table
/// between them, a lily over it.
fn booth(lamp: Option<Lamp>, n: usize) -> Vec<Generator> {
    const TOP: f32 = 0.74;
    // The table ends short of the benches: who goes to a place by the wall is
    // asked to sit down from where it ends.
    let mut parts = carried(bench(), [0.0, 0.0, 0.80], id_quat(), 1.0);
    parts.extend(carried(bench(), [0.0, 0.0, -0.80], quat_y(PI), 1.0));
    parts.push(firm(slab(
        [0.98, 0.05, 0.60],
        [0.18, TOP - 0.025, 0.0],
        marble(),
    )));
    parts.push(slab(
        [1.01, 0.03, 0.63],
        [0.18, TOP - 0.028, 0.0],
        Coat::Brass,
    ));
    parts.push(firm(drum(
        0.055,
        TOP - 0.05,
        10,
        [0.10, (TOP - 0.05) / 2.0, 0.0],
        Coat::Iron,
    )));
    parts.push(drum(0.21, 0.05, 16, [0.10, 0.025, 0.0], Coat::Iron));
    let mut w = Wrought::new();
    let arm = super::flora::bracket(Coat::Iron, 0.30, 0.36, 0.030);
    for turn in [0.0, PI] {
        w.set(&arm, [0.10, TOP - 0.06, 0.0], quat_y(turn));
    }
    w.set(
        &pot(Coat::Copper),
        [0.06, TOP, 0.04],
        quat_y(2.3 + n as f32),
    );
    for (x, z, turn) in [(-0.20, -0.17, 0.4), (-0.16, 0.18, 2.0), (0.32, 0.17, 3.9)] {
        w.set(&cup(), [x, TOP, z], quat_y(turn));
    }
    w.set(&cakes(), [0.44, TOP, -0.08], quat_y(n as f32));
    parts.push(w.part([0.0; 3], id_quat()));
    let neck = [0.0, 2.18, 0.0];
    parts.push(rod(
        [0.0, HIGH + 0.02, 0.0],
        plus(neck, [0.0, -0.02, 0.0]),
        [0.016; 2],
        Coat::Brass,
    ));
    parts.push(drum(0.07, 0.05, 12, [0.0, HIGH - 0.02, 0.0], Coat::Brass));
    parts.extend(lily(neck, 0.42, Coat::Lamp, lamp));
    parts
}

/// A stool at the bar, its front to -Z.
fn stool() -> Vec<Generator> {
    let mut parts = vec![
        firm(drum(0.19, 0.07, 16, [0.0, 0.705, 0.0], leather())),
        drum(0.20, 0.035, 16, [0.0, 0.66, 0.0], Coat::Brass),
        firm(drum(0.035, 0.64, 10, [0.0, 0.33, 0.0], Coat::Iron)),
        drum(0.20, 0.035, 16, [0.0, 0.0175, 0.0], Coat::Brass),
        drum(0.155, 0.02, 14, [0.0, 0.25, 0.0], Coat::Brass),
    ];
    parts.push(seat([0.0, 0.74, 0.0], 1));
    parts
}

/// An urn of copper, `s` high, its tap to -Z.
fn urn(s: f32) -> Wrought {
    let outline = [
        (0.20 * s, 0.0),
        (0.16 * s, 0.06 * s),
        (0.24 * s, 0.14 * s),
        (0.27 * s, 0.34 * s),
        (0.24 * s, 0.60 * s),
        (0.13 * s, 0.72 * s),
        (0.15 * s, 0.78 * s),
        (0.06 * s, 0.92 * s),
    ];
    let mut w = Wrought::new();
    for ring in outline.windows(2) {
        let [(a, y0), (b, y1)] = [ring[0], ring[1]];
        w.cane(Coat::Copper, &[[0.0, y0, 0.0, a], [0.0, y1, 0.0, b]]);
    }
    for (r, y) in [(0.262, 0.20), (0.262, 0.50), (0.158, 0.78)] {
        w.drum(
            Coat::Brass,
            [r * s, 0.030 * s],
            [0.0, y * s, 0.0],
            id_quat(),
            0.0,
        );
    }
    w.drum(
        Coat::Brass,
        [0.045 * s, 0.07 * s],
        [0.0, 0.95 * s, 0.0],
        id_quat(),
        0.4,
    );
    w.rod(
        Coat::Brass,
        [0.0, 0.13 * s, -0.20 * s],
        [0.0, 0.11 * s, -0.40 * s],
        0.022 * s,
        0.0,
    );
    w.rod(
        Coat::Brass,
        [0.0, 0.13 * s, -0.37 * s],
        [0.0, 0.03 * s, -0.37 * s],
        0.020 * s,
        0.0,
    );
    w.block(
        Coat::Ivory,
        [0.12 * s, 0.02 * s, 0.03 * s],
        [0.0, 0.17 * s, -0.33 * s],
    );
    w.coin(
        Coat::Brass,
        [0.075 * s, 0.05 * s],
        [0.0, 0.36 * s, -0.262 * s],
    );
    w.coin(
        Coat::Face,
        [0.062 * s, 0.05 * s],
        [0.0, 0.36 * s, -0.270 * s],
    );
    w.block_turned(
        Coat::Ink,
        [0.008 * s, 0.055 * s, 0.006 * s],
        [0.012 * s, 0.37 * s, -0.297 * s],
        quat_z(-0.7),
    );
    for e in [-1.0, 1.0] {
        w.cane(
            Coat::Brass,
            &[
                [e * 0.25 * s, 0.56 * s, 0.0, 0.016 * s],
                [e * 0.36 * s, 0.50 * s, 0.0, 0.016 * s],
                [e * 0.35 * s, 0.34 * s, 0.0, 0.016 * s],
                [e * 0.26 * s, 0.30 * s, 0.0, 0.016 * s],
            ],
        );
    }
    w
}

/// The bar, its urns, and the wall behind it with a great clock between
/// shelves of caddies.
fn bar() -> Vec<Generator> {
    const LONG: f32 = 4.10;
    const TOP: f32 = 1.06;
    const Z: f32 = 1.72;
    let at = |x: f32, y: f32, z: f32| on(x, y, Z + z);
    let mut parts = vec![
        firm(slab(
            [LONG, TOP - 0.05, 0.42],
            at(0.0, (TOP - 0.05) / 2.0, 0.03),
            Coat::Walnut,
        )),
        firm(slab(
            [LONG + 0.16, 0.06, 0.62],
            at(0.0, TOP - 0.03, 0.0),
            marble(),
        )),
        slab(
            [LONG + 0.19, 0.03, 0.65],
            at(0.0, TOP - 0.035, 0.0),
            Coat::Brass,
        ),
        slab([LONG + 0.04, 0.12, 0.47], at(0.0, 0.06, 0.03), Coat::Steel),
        rod(
            at(-LONG / 2.0, 0.20, -0.32),
            at(LONG / 2.0, 0.20, -0.32),
            [0.024; 2],
            Coat::Brass,
        ),
    ];
    let mut w = Wrought::new();
    // Its front: a peacock's fan in every panel.
    let shell = fan(0.34, 5, 0.95, 0.0);
    let mut panel = Wrought::new();
    panel.block(Coat::Garnet, [0.66, 0.58, 0.02], [0.0, 0.24, 0.03]);
    panel.ring(
        Coat::Brass,
        &[[-0.34, -0.07], [0.34, -0.07], [0.34, 0.55], [-0.34, 0.55]],
        0.022,
        0.020,
        0.015,
    );
    panel.set(&shell, [0.0; 3], id_quat());
    panel.block(Coat::Brass, [0.03, 0.03, 0.12], [0.40, -0.16, -0.045]);
    for x in row(5, 0.80) {
        w.set(&panel, at(x, 0.36, -0.215), id_quat());
    }
    // Three urns, the one in the middle on a block.
    let urn = urn(0.76);
    w.block(Coat::Walnut, [0.42, 0.13, 0.40], at(0.0, TOP + 0.065, 0.05));
    for (x, up) in [(-0.62, 0.0), (0.0, 0.13), (0.62, 0.0)] {
        w.set(&urn, at(x, TOP + up, 0.05), id_quat());
    }
    // Cups in stacks, a pot, cakes under glass.
    for (i, x) in [-1.20, -1.38, 1.18].into_iter().enumerate() {
        for k in 0..3 - i % 2 {
            w.set(
                &cup(),
                at(x, TOP + 0.052 * k as f32, 0.06 * jitter(i, 5)),
                quat_y(0.9 * k as f32 + i as f32),
            );
        }
    }
    w.set(&pot(Coat::Milk), at(-1.72, TOP, -0.06), quat_y(2.6));
    w.set(&cakes(), at(1.62, TOP, 0.02), id_quat());
    for x in [-1.50, -0.50, 0.50, 1.50] {
        parts.extend(carried(stool(), at(x, 0.0, -0.66), quat_y(PI), 1.0));
    }
    // The wall behind: shelves of walnut to either side of the clock.
    let caddies = [
        (Coat::Garnet, 0.20),
        (Coat::Enamel, 0.24),
        (Coat::Ivory, 0.17),
        (Coat::Patina, 0.22),
    ]
    .map(|(coat, tall)| {
        let mut w = Wrought::new();
        w.block(coat, [0.14, tall, 0.13], [0.0, tall / 2.0, 0.0]);
        w.drum(
            Coat::Brass,
            [0.045, 0.04],
            [0.0, tall + 0.02, 0.0],
            id_quat(),
            0.2,
        );
        w.block(Coat::Silk, [0.085, 0.075, 0.02], [0.0, tall / 2.0, -0.065]);
        w
    });
    let mut shelf = Wrought::new();
    for (row, y) in [1.28, 1.70, 2.12].into_iter().enumerate() {
        shelf.block(Coat::Walnut, [1.20, 0.04, 0.24], [0.0, y - 0.02, 0.0]);
        shelf.block(Coat::Brass, [1.20, 0.018, 0.012], [0.0, y + 0.035, -0.112]);
        for i in 0..5 {
            let j = i + 5 * row;
            let x = -0.46 + 0.23 * i as f32;
            if j % 4 == 2 {
                shelf.set(
                    &pot([Coat::Copper, Coat::Milk, Coat::Copper][row]),
                    [x, y, 0.0],
                    quat_y(0.5),
                );
                continue;
            }
            shelf.set(&caddies[(j + row) % 4], [x, y, 0.01], id_quat());
        }
    }
    for x in [-0.60, 0.60] {
        shelf.block(Coat::Brass, [0.03, 1.10, 0.03], [x, 1.78, -0.09]);
    }
    for x in [-1.36, 1.36] {
        w.set(&shelf, on(x, 0.0, FAR - 0.14), id_quat());
    }
    // Pipes from the works, down to the urns.
    for (x, coat) in [(0.52, Coat::Copper), (0.64, Coat::Brass)] {
        w.rod(
            coat,
            on(x, 0.02, FAR - 0.07),
            on(x, HIGH, FAR - 0.07),
            0.030,
            0.0,
        );
        for y in [0.95, 2.62] {
            w.drum(
                Coat::OldBrass,
                [0.048, 0.05],
                on(x, y, FAR - 0.07),
                id_quat(),
                0.0,
            );
        }
    }
    parts.push(w.part([0.0; 3], id_quat()));
    parts.extend(dial(on(0.0, 2.02, FAR - 0.01), 0.42, id_quat(), None));
    parts.push(keeper(
        on(0.0, 0.0, Z + 0.72),
        1.0,
        ThemeArchetype::Steampunk,
        0x0EEA,
    ));
    parts
}

/// A phonograph on its cabinet, its horn to -Z, its plate going round.
fn phonograph(foot: [f32; 3]) -> Vec<Generator> {
    let mut w = Wrought::new();
    w.block(Coat::Walnut, [0.62, 0.62, 0.50], [0.0, 0.36, 0.0]);
    for e in [-1.0, 1.0] {
        for f in [-1.0, 1.0] {
            w.block(Coat::Walnut, [0.05, 0.10, 0.05], [e * 0.27, 0.05, f * 0.21]);
        }
        w.block(Coat::Garnet, [0.26, 0.48, 0.02], [e * 0.15, 0.36, -0.25]);
        w.coin(Coat::Brass, [0.016, 0.03], [e * 0.045, 0.38, -0.27]);
    }
    w.block(Coat::Brass, [0.66, 0.03, 0.54], [0.0, 0.685, 0.0]);
    w.block(Coat::Walnut, [0.46, 0.15, 0.40], [0.0, 0.775, 0.0]);
    w.drum(
        Coat::Brass,
        [0.165, 0.02],
        [0.0, 0.860, 0.0],
        id_quat(),
        0.0,
    );
    w.cane(
        Coat::Brass,
        &[
            [0.0, 0.84, 0.22, 0.020],
            [0.0, 1.06, 0.26, 0.024],
            [0.0, 1.20, 0.14, 0.032],
            [0.0, 1.24, -0.02, 0.045],
        ],
    );
    w.cane(
        Coat::Brass,
        &[[0.0, 0.98, 0.25, 0.012], [0.07, 0.90, 0.06, 0.012]],
    );
    w.cane(
        Coat::Steel,
        &[
            [0.23, 0.78, 0.0, 0.012],
            [0.33, 0.78, 0.0, 0.012],
            [0.33, 0.70, 0.0, 0.012],
        ],
    );
    let mut horn = Wrought::new();
    horn.petal(
        Coat::Copper,
        &[
            [0.045, 0.0, 0.020],
            [0.085, 0.16, 0.036],
            [0.17, 0.31, 0.072],
            [0.34, 0.42, 0.140],
            [0.40, 0.41, 0.110],
        ],
    );
    let mut bell = Wrought::new();
    bell.round(&horn, 8, 0.2);
    w.set(&bell, [0.0, 1.24, -0.02], quat_x(-FRAC_PI_2 + 0.28));
    let mut plate = Wrought::new();
    plate.drum(Coat::Ink, [0.15, 0.012], [0.0; 3], id_quat(), 0.0);
    plate.drum(Coat::Garnet, [0.05, 0.016], [0.0; 3], id_quat(), 0.0);
    plate.block(Coat::Silk, [0.05, 0.018, 0.012], [0.02, 0.0, 0.0]);
    let mut plate = plate.part(plus(foot, [0.0, 0.878, 0.0]), id_quat());
    plate.spin = Some(Spin::about([0.0, 1.0, 0.0], steady(-90.0)));
    vec![
        firm(slab(
            [0.60, 0.66, 0.48],
            plus(foot, [0.0, 0.34, 0.0]),
            Coat::Walnut,
        )),
        w.part(foot, id_quat()),
        plate,
    ]
}

fn room() -> Vec<Generator> {
    let mut parts = floor();
    parts.extend(sky());
    parts.extend(orrery());
    parts.extend(bar());
    for (n, e) in [-1.0_f32, 1.0].into_iter().enumerate() {
        parts.extend(carried(
            booth(Some(Lamp::Bulb { over: 1.6 }), n),
            on(e * (SIDE - 0.74), 0.0, -1.42),
            if e > 0.0 { id_quat() } else { quat_y(PI) },
            1.0,
        ));
    }
    let mut backs = crate::making::wrought::Wrought::new();
    let back = channels();
    for e in [-1.0, 1.0] {
        for f in [-1.0, 1.0] {
            backs.set(
                &back,
                on(e * (SIDE - 0.74), 0.0, -1.42 + 0.80 * f),
                if f > 0.0 { id_quat() } else { quat_y(PI) },
            );
        }
    }
    parts.push(backs.part([0.0; 3], id_quat()));
    parts.extend(phonograph(on(-3.55, 0.0, 0.62)));
    // A fern in a copper tub, across from it.
    let tub = on(3.56, 0.0, 0.66);
    parts.extend(ringed(
        &[(0.20, 0.0), (0.27, 0.30), (0.29, 0.52)],
        16,
        tub,
        Coat::Copper,
    ));
    let mut fern = Wrought::new();
    for (i, lean) in [0.55, 0.85, 1.15].into_iter().enumerate() {
        let mut frond = Wrought::new();
        let (s, c) = f32::sin_cos(lean);
        frond.petal(
            Coat::Leaf,
            &[
                [0.02, 0.0, 0.015],
                [0.02 + 0.30 * s, 0.42 * c + 0.16, 0.075],
                [0.04 + 0.52 * s, 0.55 * c + 0.18, 0.055],
                [0.06 + 0.66 * s, 0.50 * c + 0.06, 0.0],
            ],
        );
        let mut ring = Wrought::new();
        ring.round(&frond, 7, 0.45 * i as f32);
        fern.set(&ring, [0.0; 3], id_quat());
    }
    parts.push(fern.part(plus(tub, [0.0, 0.48, 0.0]), id_quat()));
    parts.push(drum(
        0.275,
        0.03,
        16,
        plus(tub, [0.0, 0.47, 0.0]),
        Coat::Ink,
    ));
    parts.push(drum(
        0.30,
        0.05,
        16,
        plus(tub, [0.0, 0.50, 0.0]),
        Coat::Brass,
    ));
    burning(parts)
}

// ---------------------------------------------------------------------------
// Before the house
// ---------------------------------------------------------------------------

/// The lilies by the door, a table in the open, boxes of green under the
/// windows.
fn before() -> Vec<Generator> {
    let mut parts = Vec::new();
    for (e, lamp) in [(-1.0, Some(Lamp::Bulb { over: 2.0 })), (1.0, None)] {
        let foot = on(e * 1.58, 2.20, FRONT - 0.02);
        let on = |x: f32, y: f32, z: f32, r: f32| [foot[0] + e * x, foot[1] + y, foot[2] + z, r];
        parts.push(limb(
            &[
                on(0.0, -0.45, 0.02, 0.022),
                on(0.0, 0.0, -0.06, 0.030),
                on(0.0, 0.24, -0.26, 0.026),
                on(0.0, 0.20, -0.46, 0.022),
                on(0.0, 0.05, -0.50, 0.018),
            ],
            [7, 3],
            Coat::Iron,
        ));
        parts.extend(lily(
            plus(foot, [0.0, 0.07, -0.50]),
            0.40,
            Coat::NightLamp,
            lamp,
        ));
    }
    let mut w = Wrought::new();
    let mut trough = Wrought::new();
    trough.block(Coat::Iron, [1.56, 0.20, 0.26], [0.0; 3]);
    trough.block(Coat::Brass, [1.60, 0.03, 0.30], [0.0, 0.105, 0.0]);
    // One green tuft, one with a flower: each turned another way.
    let mut tuft = Wrought::new();
    for i in 0..2 {
        let turn = PI * i as f32;
        tuft.rod(
            Coat::Leaf,
            [0.0, -0.04, 0.0],
            [0.09 * turn.cos(), 0.15 + 0.02 * i as f32, 0.09 * turn.sin()],
            0.035,
            0.5,
        );
    }
    tuft.drum(Coat::Leaf, [0.085, 0.14], [0.0, 0.05, 0.0], id_quat(), 0.5);
    let flowers = [Coat::RedSilk, Coat::Silk].map(|coat| {
        let mut w = Wrought::new();
        w.set(&tuft, [0.0; 3], id_quat());
        w.drum(coat, [0.045, 0.05], [0.02, 0.15, -0.03], id_quat(), 0.5);
        w
    });
    for (i, x) in row(8, 0.19).enumerate() {
        trough.set(
            &flowers[i % 2],
            [x, 0.10, 0.04 * jitter(i, 2)],
            quat_y(1.3 * i as f32),
        );
    }
    for x in [-2.62, 2.62] {
        w.set(&trough, on(x, 0.66, FRONT - 0.24), id_quat());
    }
    parts.push(w.part([0.0; 3], id_quat()));
    // A round table with two chairs of bent iron, on the setts.
    let foot = [2.70, 0.0, FRONT - 1.35];
    let mut table = Wrought::new();
    table.drum(Coat::Brass, [0.37, 0.03], [0.0, 0.715, 0.0], id_quat(), 0.0);
    table.drum(Coat::Milk, [0.35, 0.035], [0.0, 0.725, 0.0], id_quat(), 0.0);
    let leg = super::flora::bracket(Coat::Iron, 0.30, 0.36, 0.030);
    let mut legs = Wrought::new();
    legs.round(&leg, 3, 0.4);
    table.set(&legs, [0.0, 0.70, 0.0], id_quat());
    table.set(&legs, [0.0, 0.02, 0.0], quat_x(PI));
    table.rod(Coat::Iron, [0.0, 0.01, 0.0], [0.0, 0.70, 0.0], 0.028, 0.0);
    table.set(&pot(Coat::Copper), [0.05, 0.743, 0.06], quat_y(0.7));
    table.set(&cup(), [-0.20, 0.743, -0.04], id_quat());
    table.set(&cup(), [0.20, 0.743, -0.12], quat_y(2.0));
    parts.push(firm(drum(
        0.10,
        0.68,
        10,
        plus(foot, [0.0, 0.34, 0.0]),
        Coat::Iron,
    )));
    parts.push(table.part(foot, id_quat()));
    let mut chair = Wrought::new();
    chair.drum(
        Coat::RedSilk,
        [0.20, 0.05],
        [0.0, 0.445, 0.0],
        id_quat(),
        0.1,
    );
    chair.drum(Coat::Iron, [0.21, 0.03], [0.0, 0.415, 0.0], id_quat(), 0.0);
    for e in [-1.0, 1.0] {
        chair.cane(
            Coat::Iron,
            &[
                [e * 0.15, 0.41, -0.13, 0.016],
                [e * 0.20, 0.0, -0.19, 0.014],
            ],
        );
        chair.cane(
            Coat::Iron,
            &[
                [e * 0.19, 0.0, 0.22, 0.014],
                [e * 0.17, 0.42, 0.16, 0.016],
                [e * 0.18, 0.76, 0.21, 0.016],
                [e * 0.10, 0.92, 0.23, 0.016],
                [0.0, 0.95, 0.235, 0.016],
            ],
        );
    }
    chair.rod(
        Coat::Iron,
        [0.0, 0.43, 0.17],
        [0.0, 0.95, 0.235],
        0.014,
        0.0,
    );
    let mut chairs = Wrought::new();
    for (e, turn) in [(-1.0, -FRAC_PI_2), (1.0, FRAC_PI_2)] {
        let at = plus(foot, [e * 0.66, 0.0, 0.0]);
        chairs.set(&chair, at, quat_y(turn));
        parts.push(tipped(seat(plus(at, [0.0, 0.47, 0.0]), 1), quat_y(turn)));
        parts.push(firm(drum(
            0.16,
            0.06,
            10,
            plus(at, [0.0, 0.405, 0.0]),
            Coat::Iron,
        )));
    }
    parts.push(chairs.part([0.0; 3], id_quat()));
    parts
}

fn build_tree() -> Generator {
    const EDGE: f32 = 0.38;
    let front = FRONT - 0.55;
    let (wide, deep) = (2.0 * (SIDE + THICK + EDGE), BACK + EDGE - front);
    let middle = (front + BACK + EDGE) / 2.0;
    let mut root = footing(wide - 0.2, deep - 0.2, [0.0, middle], 6.3);
    let mut parts = vec![
        firm(slab(
            [wide - 0.06, 0.76, deep - 0.06],
            [0.0, FLOOR - 0.14 - 0.38, middle],
            Coat::Oxblood,
        )),
        firm(slab(
            [wide, 0.15, deep],
            [0.0, FLOOR - 0.075, middle],
            Coat::Setts,
        )),
    ];
    parts.extend(carried(
        stoop(FLOOR, 2.0, Coat::Stone),
        [0.0, 0.0, front],
        id_quat(),
        1.0,
    ));
    parts.extend(walls());
    parts.extend(dressing());
    parts.extend(door());
    parts.extend(roof());
    parts.extend(sign());
    parts.extend(works());
    parts.extend(before());
    parts.extend(room());
    for part in bind_tight(massed(parts)) {
        attach(&mut root, part);
    }
    root
}
