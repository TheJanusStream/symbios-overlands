//! Pump house - a Steampunk secondary (#972): a beam engine in a glasshouse
//! of tiles. Three tall open arches to the front and three to the back show
//! it from both sides: the beam rocks on its column, its one end works the
//! piston and the other a crank, and the crank turns the flywheel. Outside, a
//! copper swan's neck gives the water into a basin.
//!
//! The engine is in step with itself. The beam swings as a sine, the crank's
//! pin rises as the sine of its turn, both of one period; so the connecting
//! rod, hung from the beam's end and swung back by the beam's own angle, ends
//! on the pin all the way round.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use crate::catalogue::items::fx::water_trickle;
use crate::catalogue::items::util::{
    bind, bind_walls, block, cut_round, drum, firm, footing, hoop, id_quat, limb, nest, plus, prim,
    quat_x, quat_y, quat_z, slab, steady, thrown, turning, with_cut,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::making::light::Lamp;
use crate::pds::{Fp, Generator, Spin, SpinTerm};
use crate::seeded::ThemeArchetype;

use super::coats::Coat;
use super::fittings::{dome, gauge, window};
use super::flora::{bud, crest, curl, fan, leaves, lily, railing};
use super::fx;
use super::masonry::{Arcade, door, moulding, quoins, steps};
use crate::catalogue::items::steampunk::coats::Wrought;
use crate::making::wrought::arc;

pub struct PumpHouse;

impl CatalogueEntry for PumpHouse {
    fn slug(&self) -> &'static str {
        "pump_house"
    }
    fn name(&self) -> &'static str {
        "Pump House"
    }
    fn description(&self) -> &'static str {
        "Tiled engine house with open arches: a beam engine rocks and turns its flywheel inside."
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
            clearance: 7.0,
            min_spawn_dist: 40.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

const FLOOR: f32 = 0.45;
/// The arches of its two long sides, and how far those stand from its middle.
const LONG: Arcade = Arcade {
    bays: 3,
    wide: 1.78,
    pier: 0.52,
    spring: 3.55,
    top: 5.05,
    thick: 0.44,
};
const DEEP: f32 = 5.4;

/// One stroke up and down (s): the flywheel then turns 45 degrees a second.
const STROKE: f32 = 8.0;
/// The beam's half, how far it swings (degrees), and where its pin is.
const BEAM: f32 = 2.05;
const SWING: f32 = 14.0;
const PIVOT: [f32; 3] = [-0.32, FLOOR + 3.72, 0.25];
/// The flywheel's middle: under the beam's end.
const WHEEL_Y: f32 = FLOOR + 1.42;

fn swing(amplitude: f32, phase: f32) -> SpinTerm {
    SpinTerm::Swing {
        amplitude: Fp(amplitude),
        period: Fp(STROKE),
        phase: Fp(phase),
    }
}

/// The turning axis of all the engine.
const ACROSS: [f32; 3] = [0.0, 0.0, 1.0];

fn build_tree() -> Generator {
    let wall = LONG.long();
    let half = (DEEP - LONG.thick) / 2.0;
    let mut walls = LONG.piers([0.0, FLOOR, -half], id_quat(), Coat::Cream);
    walls.extend(LONG.piers([0.0, FLOOR, half], quat_y(PI), Coat::Cream));
    for side in [-1.0, 1.0] {
        walls.push(firm(block(
            [LONG.thick, LONG.top, DEEP - 0.04],
            [
                side * (wall - LONG.thick) / 2.0,
                FLOOR + LONG.top / 2.0,
                0.0,
            ],
            Coat::Cream,
        )));
    }
    let plan = [wall, DEEP];
    let top = FLOOR + LONG.top;
    walls.extend(moulding(
        [0.0; 2],
        plan,
        top - 0.38,
        &[
            (0.30, 0.04, Coat::Diaper(0.20)),
            (0.10, 0.11, Coat::Ivory),
            (0.20, 0.24, Coat::Garnet),
            (0.10, 0.34, Coat::Ivory),
        ],
    ));
    let mut parts = bind_walls(walls);
    parts.push(footing(wall + 1.1, DEEP + 1.1, [0.0; 2], 7.0));
    // A parapet of oxblood in the front arches, open in the middle.
    for x in [LONG.bay(0), LONG.bay(2)] {
        parts.push(firm(block(
            [LONG.wide + 0.02, 0.86, 0.26],
            [x, FLOOR + 0.43, -half],
            Coat::Oxblood,
        )));
        parts.push(slab(
            [LONG.wide + 0.02, 0.07, 0.36],
            [x, FLOOR + 0.89, -half],
            Coat::Ivory,
        ));
    }
    for i in 0..3 {
        parts.push(firm(block(
            [LONG.wide + 0.02, 0.86, 0.26],
            [LONG.bay(i), FLOOR + 0.43, half],
            Coat::Oxblood,
        )));
    }
    let arches = LONG.arches(Coat::Ivory, Coat::Garnet);
    parts.push(arches.part([0.0, FLOOR, -half], id_quat()));
    parts.push(arches.part([0.0, FLOOR, half], quat_y(PI)));
    parts.push(quoins(plan, [FLOOR + 0.05, top - 0.42], 7, Coat::Garnet));
    // The iron in the arches: thin, for the engine is what is looked at.
    let mut bars = Wrought::new();
    let r = LONG.wide / 2.0;
    let shoot = curl(Coat::Iron, 0.62, 0.032);
    bars.pair(&shoot, [-r + 0.05, LONG.spring - 0.12, 0.0]);
    bars.block(
        Coat::Iron,
        [LONG.wide, 0.055, 0.055],
        [0.0, LONG.spring - 0.14, 0.0],
    );
    bars.strap(
        Coat::Iron,
        &arc([0.0, LONG.spring - 0.12], r * 0.52, [0.0, PI], 9),
        [0.035; 2],
        0.035,
        0.0,
    );
    for i in 0..3 {
        parts.push(bars.part([LONG.bay(i), FLOOR, -half], id_quat()));
        parts.push(bars.part([LONG.bay(i), FLOOR, half], id_quat()));
    }
    let side = quat_y(FRAC_PI_2);
    parts.push(door(1.3, 2.05, Coat::Garnet).part([-wall / 2.0 - 0.02, FLOOR, 0.9], side));
    let light = window(1.5, 1.75, 3, [Coat::Garnet, Coat::Ivory], 0.13);
    parts.push(light.part([wall / 2.0 + 0.02, FLOOR + 1.25, 0.0], quat_y(-FRAC_PI_2)));
    parts.extend(steps(
        0.0,
        2.3,
        -DEEP / 2.0 - 0.6,
        FLOOR,
        1,
        0.42,
        Coat::Stone,
    ));
    parts.extend(roof(top + 0.30));
    parts.extend(engine());
    parts.extend(spout());
    // What stands leans a little over its plinth in a worn world, and the
    // floor with it, so the plinth ends a hand under the floor.
    let floor = firm(slab(
        [wall + 1.2, FLOOR - 0.15, DEEP + 1.2],
        [0.0, (FLOOR - 0.15) / 2.0, 0.0],
        Coat::Stone,
    ));
    parts.push(firm(slab(
        [wall + 1.19, 0.28, DEEP + 1.19],
        [0.0, FLOOR - 0.14, 0.0],
        Coat::Stone,
    )));
    parts.push(firm(slab(
        [wall - 0.7, 0.04, DEEP - 0.7],
        [0.0, FLOOR + 0.02, 0.0],
        Coat::Floor,
    )));
    let mut root = nest(floor, bind(parts));
    root.audio = fx::engine_chug();
    root
}

/// The green copper roof, the fan on its front and the chimney through it.
fn roof(foot: f32) -> Vec<Generator> {
    let wall = LONG.long();
    let high = 1.85;
    let shell = |size: [f32; 3], narrow: [f32; 2], y: f32, coat: Coat| {
        firm(prim(
            crate::catalogue::items::util::cuboid_tapered_xz(size, narrow, coat.into()),
            [0.0, y + size[1] / 2.0, 0.0],
            id_quat(),
        ))
    };
    let mut parts = vec![
        shell(
            [wall + 0.36, high, DEEP + 0.36],
            [0.24, 0.42],
            foot,
            Coat::Scales,
        ),
        slab(
            [
                (wall + 0.36) * 0.76 + 0.24,
                0.16,
                (DEEP + 0.36) * 0.58 + 0.24,
            ],
            [0.0, foot + high + 0.04, 0.0],
            Coat::Garnet,
        ),
    ];
    let deck = foot + high + 0.12;
    let [long, deep] = [(wall + 0.36) * 0.76, (DEEP + 0.36) * 0.58];
    let edge = crest(long, 0.62);
    for side in [-1.0, 1.0] {
        parts.push(edge.part([0.0, deck, side * deep / 2.0], id_quat()));
    }
    for (x, z) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
        parts.extend(bud(
            [x * long / 2.0, deck, z * deep / 2.0],
            0.95,
            Coat::Brass,
        ));
    }
    // A dome of green glass gives the engine its light from above.
    parts.push(drum(1.24, 0.42, 24, [0.0, deck + 0.17, 0.0], Coat::Ivory));
    parts.push(hoop(
        [1.24, 0.06],
        [5, 24],
        [0.0, deck + 0.38, 0.0],
        Coat::Brass,
    ));
    parts.extend(dome(
        [0.0, deck + 0.36, 0.0],
        [1.16, 1.02],
        24,
        12,
        Coat::Sea,
    ));
    parts.extend(bud([0.0, deck + 1.36, 0.0], 0.62, Coat::Brass));
    // The peacock's fan over the middle arch, front and back.
    let shell = fan(1.55, 9, FRAC_PI_2 * 0.98, 0.0);
    for (z, turn) in [(-1.0, 0.0), (1.0, PI)] {
        let at = [0.0, foot + 0.04, z * (DEEP / 2.0 + 0.22)];
        parts.push(shell.part(at, quat_y(turn)));
        parts.push(slab(
            [3.5, 0.14, 0.30],
            [0.0, foot + 0.02, z * (DEEP / 2.0 + 0.24)],
            Coat::Brass,
        ));
    }
    // What carries the fan from behind: a dormer of the roof's own copper.
    parts.push(drum_across([0.0, foot + 0.02, 0.0], 1.40, DEEP + 0.30));
    let stack = [2.35, 1.20];
    parts.push(firm(thrown(
        &[
            (0.56, 0.0),
            (0.50, 0.4),
            (0.40, 4.0),
            (0.40, 4.2),
            (0.60, 4.55),
            (0.56, 4.62),
            (0.34, 4.55),
            (0.30, 3.8),
        ],
        16,
        [stack[0], foot + 0.4, stack[1]],
        Coat::Oxblood,
    )));
    for (y, r) in [(2.2, 0.475), (3.35, 0.445), (4.42, 0.555)] {
        parts.push(hoop(
            [r, 0.055],
            [5, 16],
            [stack[0], foot + 0.4 + y, stack[1]],
            Coat::Brass,
        ));
    }
    parts.push(
        leaves(Coat::Iron, 0.41, 0.75, 8, 0.0).part([stack[0], foot + 4.30, stack[1]], id_quat()),
    );
    parts.push(fx::steam_vent(
        [stack[0], foot + 5.1, stack[1]],
        0x57EA_90A2,
    ));
    parts
}

/// A half-round roof, a drum laid along Z.
fn drum_across(at: [f32; 3], r: f32, long: f32) -> Generator {
    let mut part = drum(r, long, 24, at, Coat::Patina);
    // Its upper half only: the lower would hang before the arches.
    part.kind = with_cut(part.kind, [0.0, 0.5], [0.0, 1.0], 0.0);
    part.transform.rotation = quat_x(-FRAC_PI_2);
    part
}

/// The engine: its bed, its column, its beam with what hangs from it, and its
/// wheel.
fn engine() -> Vec<Generator> {
    let [px, py, pz] = PIVOT;
    let crank = BEAM * SWING.to_radians().sin();
    let far = px + BEAM * (1.0 + SWING.to_radians().cos()) / 2.0;
    let rod = py - WHEEL_Y;
    let near = px - BEAM;
    let mut parts = vec![
        firm(block(
            [5.4, 0.34, 1.5],
            [-0.1, FLOOR + 0.17, pz],
            Coat::Garnet,
        )),
        slab([5.5, 0.07, 1.6], [-0.1, FLOOR + 0.36, pz], Coat::Ivory),
        // The column, fluted by its canes, and the entablature on it.
        firm(thrown(
            &[
                (0.42, 0.0),
                (0.42, 0.10),
                (0.24, 0.24),
                (0.19, 0.60),
                (0.165, 2.55),
                (0.24, 2.75),
                (0.34, 2.92),
                (0.34, 3.02),
                (0.0, 3.02),
            ],
            14,
            [px, FLOOR + 0.38, pz],
            Coat::Iron,
        )),
        leaves(Coat::Brass, 0.18, 0.62, 8, 0.0).part([px, FLOOR + 2.82, pz], id_quat()),
        // The cylinder, copper in brass hoops.
        firm(drum(0.40, 1.55, 18, [near, FLOOR + 1.16, pz], Coat::Copper)),
        hoop(
            [0.41, 0.045],
            [6, 20],
            [near, FLOOR + 0.46, pz],
            Coat::Brass,
        ),
        hoop(
            [0.41, 0.045],
            [6, 20],
            [near, FLOOR + 1.90, pz],
            Coat::Brass,
        ),
        hoop(
            [0.41, 0.030],
            [6, 20],
            [near, FLOOR + 1.20, pz],
            Coat::Brass,
        ),
        thrown(
            &[
                (0.40, 0.0),
                (0.36, 0.09),
                (0.15, 0.13),
                (0.12, 0.26),
                (0.0, 0.26),
            ],
            16,
            [near, FLOOR + 1.93, pz],
            Coat::Brass,
        ),
    ];
    let mut frame = Wrought::new();
    for z in [-0.30, 0.30] {
        frame.block(Coat::Iron, [0.34, 0.44, 0.10], [px, py - 0.10, pz + z]);
        frame.coin(Coat::Brass, [0.13, 0.16], [px, py, pz + z]);
        // The wheel's bearings.
        frame.block(
            Coat::Iron,
            [0.30, WHEEL_Y - FLOOR - 0.34, 0.12],
            [far, (WHEEL_Y + FLOOR + 0.34) / 2.0, pz + z * 1.5],
        );
        frame.coin(Coat::Brass, [0.15, 0.20], [far, WHEEL_Y, pz + z * 1.5]);
    }
    // The pipe that feeds the cylinder.
    frame.cane(
        Coat::Copper,
        &[
            [near, FLOOR + 1.72, pz + 0.30, 0.075],
            [near, FLOOR + 1.80, pz + 0.72, 0.075],
            [near, FLOOR + 1.60, pz + 0.98, 0.075],
            [near, FLOOR + 0.05, pz + 1.02, 0.075],
        ],
    );
    parts.push(frame.here());

    // The beam: a deep web of iron pierced by whips, brass along its edges.
    let mut beam = Wrought::new();
    let mut arm = Wrought::new();
    let line = |edge: f32| {
        [
            [0.0, 0.34],
            [0.55, 0.33],
            [1.15, 0.25],
            [1.70, 0.155],
            [2.05, 0.11],
        ]
        .map(|[x, y]| [x, y * edge])
    };
    let mut web = line(0.95).to_vec();
    web.extend(line(-0.95).iter().rev());
    arm.sheet(Coat::Garnet, &web, 0.0);
    arm.strap(Coat::Brass, &line(1.0), [0.075, 0.06], 0.20, 0.0);
    arm.strap(Coat::Brass, &line(-1.0), [0.075, 0.06], 0.20, 0.0);
    arm.coin(Coat::Brass, [0.145, 0.24], [BEAM, 0.0, 0.0]);
    arm.coin(Coat::Steel, [0.070, 0.42], [BEAM, 0.0, 0.0]);
    arm.coin(Coat::Brass, [0.11, 0.16], [1.12, 0.0, 0.0]);
    beam.pair(&arm, [0.0; 3]);
    beam.coin(Coat::Brass, [0.40, 0.22], [0.0; 3]);
    beam.coin(Coat::Garnet, [0.27, 0.28], [0.0; 3]);
    beam.coin(Coat::Steel, [0.10, 0.92], [0.0; 3]);

    // The connecting rod hangs from the far end, forked before the beam, and
    // swings back what the beam swings.
    let mut link = Wrought::new();
    for z in [-0.16, 0.16] {
        link.strap(
            Coat::Steel,
            &[[0.0, 0.0], [0.0, -rod * 0.30]],
            [0.10; 2],
            0.06,
            z,
        );
    }
    link.rod(
        Coat::Steel,
        [0.0, -rod * 0.27, 0.0],
        [0.0, -rod * 0.96, 0.0],
        0.075,
        0.25,
    );
    link.coin(Coat::Brass, [0.15, 0.20], [0.0, -rod, 0.0]);
    link.block(Coat::Brass, [0.18, 0.12, 0.44], [0.0, -rod * 0.29, 0.0]);
    let lean = (crank / rod).asin().to_degrees();
    let hung = |x: f32, what: Wrought, terms: Vec<SpinTerm>| {
        let mut part = what.part([px + x, py, pz], id_quat());
        part.spin = Some(Spin {
            axis: crate::pds::Fp3(ACROSS),
            terms,
        });
        part
    };
    let connecting = hung(BEAM, link, vec![swing(-SWING, 0.0), swing(lean, 90.0)]);
    let mut piston = Wrought::new();
    piston.rod(Coat::Steel, [0.0; 3], [0.0, -1.95, 0.0], 0.055, 0.0);
    piston.block(Coat::Brass, [0.20, 0.16, 0.34], [0.0, -0.02, 0.0]);
    let piston = hung(-BEAM, piston, vec![swing(-SWING, 0.0)]);
    let hub = beam.part([px, py, pz], id_quat());
    parts.push(turning(
        hub,
        ACROSS,
        swing(SWING, 0.0),
        vec![connecting, piston],
    ));

    // The flywheel behind, its crank before it: the pin starts out to +X,
    // where the beam is level.
    let mut wheel = Wrought::new();
    let r = 1.22;
    let rim = arc([0.0, 0.0], r - 0.09, [0.0, TAU * 23.0 / 24.0], 24);
    wheel.ring(Coat::Garnet, &rim, 0.18, 0.22, 0.42);
    let lip = arc([0.0, 0.0], r - 0.015, [0.0, TAU * 23.0 / 24.0], 24);
    wheel.ring(Coat::Brass, &lip, 0.05, 0.27, 0.42);
    let mut arm = Wrought::new();
    let path: Vec<[f32; 2]> = (0..=5)
        .map(|i| {
            let t = i as f32 / 5.0;
            [
                0.17 * (TAU * t).sin() * (1.0 - 0.3 * t),
                0.12 + t * (r - 0.27),
            ]
        })
        .collect();
    arm.strap(Coat::Garnet, &path, [0.16, 0.10], 0.11, 0.42);
    for i in 0..6 {
        wheel.set(&arm, [0.0; 3], quat_z(TAU * i as f32 / 6.0));
    }
    wheel.coin(Coat::Brass, [0.22, 0.30], [0.0, 0.0, 0.42]);
    wheel.coin(Coat::Steel, [0.075, 1.32], [0.0, 0.0, 0.10]);
    wheel.block(
        Coat::Steel,
        [crank + 0.20, 0.20, 0.10],
        [crank / 2.0, 0.0, 0.17],
    );
    wheel.coin(Coat::Brass, [0.16, 0.13], [0.0, 0.0, 0.17]);
    wheel.coin(Coat::Steel, [0.065, 0.36], [crank, 0.0, 0.06]);
    let mut wheel = wheel.part([far, WHEEL_Y, pz], id_quat());
    wheel.spin = Some(Spin::about(ACROSS, steady(360.0 / STROKE)));
    parts.push(wheel);

    // The governor before the beam's middle: two brass balls that fly out.
    let foot = [0.62, FLOOR + 0.38, pz - 0.52];
    let mut post = Wrought::new();
    post.rod(Coat::Brass, foot, plus(foot, [0.0, 1.0, 0.0]), 0.055, 0.35);
    post.drum(
        Coat::Iron,
        [0.16, 0.10],
        plus(foot, [0.0, 0.05, 0.0]),
        id_quat(),
        0.3,
    );
    parts.push(post.here());
    let mut arm = Wrought::new();
    arm.rod(Coat::Steel, [0.0, 0.72, 0.0], [0.33, 0.33, 0.0], 0.018, 0.0);
    arm.rod(
        Coat::Steel,
        [0.20, 0.47, 0.0],
        [0.03, 0.20, 0.0],
        0.014,
        0.0,
    );
    arm.drum(
        Coat::Brass,
        [0.10, 0.11],
        [0.35, 0.33, 0.0],
        id_quat(),
        0.35,
    );
    arm.drum(
        Coat::Brass,
        [0.10, 0.09],
        [0.35, 0.24, 0.0],
        quat_x(PI),
        0.35,
    );
    let mut balls = Wrought::new();
    balls.round(&arm, 2, 0.0);
    balls.rod(Coat::Steel, [0.0; 3], [0.0, 0.80, 0.0], 0.026, 0.0);
    balls.drum(Coat::Brass, [0.065, 0.10], [0.0, 0.20, 0.0], id_quat(), 0.0);
    balls.drum(Coat::Brass, [0.060, 0.10], [0.0, 0.74, 0.0], id_quat(), 0.4);
    let mut balls = balls.part(plus(foot, [0.0, 0.95, 0.0]), id_quat());
    balls.spin = Some(Spin::about([0.0, 1.0, 0.0], steady(180.0)));
    parts.push(balls);
    parts.extend(gauge([-1.42, FLOOR + 1.85, pz - 0.62], 0.24, id_quat()));
    let mut stand = Wrought::new();
    stand.rod(
        Coat::Brass,
        [-1.42, FLOOR + 0.38, pz - 0.60],
        [-1.42, FLOOR + 1.70, pz - 0.60],
        0.035,
        0.0,
    );
    parts.push(stand.here());
    // The rail visitors lean on, and the lamp over it all.
    for x in [LONG.bay(0), LONG.bay(2)] {
        parts.push(railing(1.7, 0.0 + 0.95).part([x, FLOOR + 0.04, -1.35], id_quat()));
    }
    let neck = [0.35, FLOOR + 4.86, -0.95];
    parts.push(limb(
        &[
            [neck[0], neck[1] + 0.50, neck[2], 0.03],
            [neck[0], neck[1] - 0.02, neck[2], 0.025],
        ],
        [6, 2],
        Coat::Brass,
    ));
    parts.extend(lily(
        neck,
        0.62,
        Coat::Amber,
        Some(Lamp::Bulb { over: 4.2 }),
    ));
    parts
}

/// The swan's neck and its basin, beside the door.
fn spout() -> Vec<Generator> {
    let x = -LONG.long() / 2.0;
    let [bx, bz] = [x - 1.75, -1.35];
    let mut parts = vec![
        firm(cut_round(
            &[
                (1.18, -0.05),
                (1.18, 0.10),
                (1.06, 0.16),
                (1.06, 0.60),
                (1.20, 0.64),
                (1.20, 0.76),
                (0.94, 0.76),
                (0.94, 0.50),
                (0.0, 0.50),
            ],
            16,
            [bx, 0.0, bz],
            Coat::Oxblood,
        )),
        hoop([1.13, 0.10], [6, 20], [bx, 0.72, bz], Coat::Ivory),
        drum(0.95, 0.04, 20, [bx, 0.62, bz], Coat::Water),
        limb(
            &[
                [x - 0.02, 1.55, bz, 0.12],
                [x - 0.45, 1.95, bz, 0.125],
                [x - 0.95, 2.75, bz, 0.115],
                [x - 1.35, 3.05, bz, 0.105],
                [bx, 2.72, bz, 0.10],
                [bx, 2.32, bz, 0.14],
            ],
            [10, 4],
            Coat::Copper,
        ),
        limb(
            &[
                [bx, 2.34, bz, 0.060],
                [bx + 0.01, 1.5, bz, 0.052],
                [bx, 0.60, bz, 0.075],
            ],
            [7, 3],
            Coat::Water,
        ),
    ];
    let mut metal = Wrought::new();
    metal.drum(
        Coat::Brass,
        [0.24, 0.08],
        [x - 0.04, 1.52, bz],
        quat_z(FRAC_PI_2),
        0.0,
    );
    metal.drum(
        Coat::Brass,
        [0.17, 0.08],
        [x - 0.95, 2.72, bz],
        quat_z(0.85),
        0.0,
    );
    metal.drum(Coat::Brass, [0.175, 0.07], [bx, 2.33, bz], id_quat(), 0.0);
    parts.push(metal.here());
    let mut spray = crate::catalogue::items::util::boss(
        [0.20, 0.04, 0.20],
        [4, 10],
        [bx, 0.645, bz],
        Coat::Water,
    );
    spray.audio = water_trickle();
    parts.push(spray);
    parts
}
