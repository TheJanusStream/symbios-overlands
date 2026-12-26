//! Pipework - a Steampunk prop (#972): a steam calliope. Nine whistles, brass
//! and copper, stand graded on their manifold over a chest of cream tiles;
//! before them turns the pinned barrel that plays them, driven through a
//! pair of wheels by the spring in its drum.

use crate::catalogue::items::util::{block, firm, id_quat, quat_x, quat_y, round_x, slab, steady};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::{Generator, Spin};
use crate::seeded::ThemeArchetype;

use super::coats::Coat;
use super::fittings::{gauge, handwheel, pipe};
use super::flora::{bracket, stand};
use super::fx;
use super::gears::{Run, Wheel, sideways};
use crate::catalogue::items::steampunk::coats::Wrought;

pub struct Pipework;

impl CatalogueEntry for Pipework {
    fn slug(&self) -> &'static str {
        "pipework"
    }
    fn name(&self) -> &'static str {
        "Pipework"
    }
    fn description(&self) -> &'static str {
        "A steam calliope: nine graded whistles on a copper manifold, played by a pinned barrel."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Prop
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Steampunk]
    }
    fn prosperity_band(&self) -> crate::seeded::ProsperityBand {
        super::STEAM_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 2.0,
            min_spawn_dist: 20.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

const WHISTLES: usize = 9;
/// The manifold's height and depth, and the chest's top.
const MAIN: [f32; 2] = [0.86, 0.13];
const TOP: f32 = 0.56;
/// The barrel's axle: its height and its depth.
const BARREL: [f32; 2] = [0.82, -0.17];

/// Where the whistle `i` stands along the chest, how long its bell is and how
/// wide.
fn whistle(i: usize) -> [f32; 3] {
    let t = i as f32 / (WHISTLES - 1) as f32;
    // The line of the bells' tops swings as a stem does.
    let swing = t * t * (3.0 - 2.0 * t);
    [-1.16 + 2.20 * t, 0.34 + 0.92 * swing, 0.056 + 0.040 * t]
}

fn build_tree() -> Generator {
    let [main_y, main_z] = MAIN;
    let mut parts = vec![
        slab([3.02, 0.12, 0.70], [0.0, 0.06, 0.0], Coat::Garnet),
        slab([2.98, 0.07, 0.68], [0.0, TOP - 0.035, 0.0], Coat::Garnet),
    ];
    let mut metal = Wrought::new();
    for i in 0..WHISTLES {
        let [x, long, r] = whistle(i);
        let mut coat = [Coat::Brass, Coat::Copper];
        coat.rotate_left(i % 2);
        let at = |y: f32| [x, y, main_z];
        let up = id_quat();
        metal.drum(Coat::OldBrass, [r * 0.42, 0.26], at(main_y + 0.13), up, 0.0);
        metal.drum(coat[1], [r * 0.80, 0.055], at(main_y + 0.17), up, 0.0);
        let bowl = main_y + 0.30;
        metal.drum(coat[1], [r * 1.02, 0.10], at(bowl), up, 0.0);
        metal.drum(Coat::Steel, [r * 0.55, 0.12], at(bowl + 0.08), up, 0.0);
        let mouth = bowl + 0.105;
        metal.drum(coat[0], [r, long], at(mouth + long / 2.0), up, 0.0);
        metal.drum(coat[1], [r * 1.14, 0.030], at(mouth + 0.018), up, 0.0);
        metal.drum(coat[1], [r * 1.10, 0.034], at(mouth + long), up, 0.0);
        let head = mouth + long + 0.015;
        metal.drum(coat[0], [r * 0.98, r * 0.80], at(head + r * 0.40), up, 0.55);
        metal.drum(coat[1], [r * 0.28, r * 1.3], at(head + r * 1.2), up, 0.6);
    }
    // The barrel's cradles and its pillow blocks.
    for x in [-1.30, 1.06] {
        metal.block(Coat::Walnut, [0.09, 0.30, 0.30], [x, TOP + 0.13, BARREL[1]]);
        metal.block(
            Coat::Brass,
            [0.10, 0.07, 0.17],
            [x, BARREL[0] + 0.04, BARREL[1]],
        );
    }
    parts.push(metal.here());
    for x in [-0.98, -0.10, 0.78] {
        parts.push(
            bracket(Coat::Iron, 0.16, 0.28, 0.028)
                .part([x, main_y - 0.03, main_z + 0.18], quat_y(1.571)),
        );
    }
    // The barrel, with a pin for every note.
    let mut barrel = Wrought::new();
    let round = round_x();
    barrel.drum(Coat::Brass, [0.125, 2.24], [0.0; 3], round, 0.0);
    for x in [-1.10, 1.10] {
        barrel.drum(Coat::Garnet, [0.150, 0.05], [x, 0.0, 0.0], round, 0.0);
    }
    barrel.drum(Coat::Steel, [0.030, 2.62], [0.06, 0.0, 0.0], round, 0.0);
    let mut pin = Wrought::new();
    pin.block(Coat::Iron, [0.026, 0.045, 0.026], [0.0, 0.14, 0.0]);
    for k in 0..44 {
        let x = -1.02 + 0.2525 * ((k * 5) % 9) as f32 + 0.03 * (k % 3) as f32;
        barrel.set(
            &pin,
            [x, 0.0, 0.0],
            quat_x(k as f32 * 0.71 + 0.33 * ((k / 9) % 5) as f32),
        );
    }
    let run = Run::new([BARREL[1], BARREL[0]], 32, 0.0125, 7.5);
    let mut turns = barrel.part([-0.12, BARREL[0], BARREL[1]], id_quat());
    // The barrel turns with its wheel, whose axis looks the other way.
    turns.spin = Some(Spin::about([-1.0, 0.0, 0.0], steady(run.rate)));
    parts.push(turns);
    let wheel = Wheel {
        thick: 0.05,
        arms: 5,
        coats: [Coat::Copper, Coat::Garnet, Coat::Steel],
    };
    let along = |run: &Run| [1.17, run.at[1], run.at[0]];
    parts.push(wheel.turned_on(&run, along(&run), sideways()));
    let drive = run.meshed(16, 0.35);
    let small = Wheel { arms: 0, ..wheel };
    parts.push(small.turned_on(&drive, along(&drive), sideways()));
    // The spring in its drum, on the drive's shaft.
    let mut spring = Wrought::new();
    let at = |x: f32| [x, drive.at[1], drive.at[0]];
    spring.drum(Coat::Brass, [0.150, 0.16], at(1.30), round, 0.0);
    spring.drum(Coat::Garnet, [0.110, 0.19], at(1.30), round, 0.0);
    spring.drum(Coat::Brass, [0.040, 0.24], at(1.30), round, 0.0);
    spring.block(
        Coat::Walnut,
        [0.13, drive.at[1] - TOP - 0.08, 0.20],
        [1.30, (drive.at[1] + TOP - 0.08) / 2.0, drive.at[0]],
    );
    parts.push(spring.here());
    parts.extend(pipe(
        &[
            [1.22, main_y, main_z],
            [0.6, main_y, main_z],
            [-0.6, main_y, main_z],
            [-1.30, main_y, main_z],
            [-1.56, main_y - 0.12, main_z],
            [-1.64, main_y - 0.36, main_z],
            [-1.64, 0.30, main_z],
            [-1.64, 0.02, main_z],
        ],
        0.072,
        [Coat::Copper, Coat::Brass],
    ));
    let mut tap = Wrought::new();
    tap.rod(
        Coat::Brass,
        [-1.64, 0.40, main_z],
        [-1.64, 0.40, main_z - 0.24],
        0.028,
        0.0,
    );
    tap.set(
        &handwheel(Coat::Garnet, 0.125),
        [-1.64, 0.40, main_z - 0.23],
        id_quat(),
    );
    parts.push(tap.here());
    parts.extend(gauge([-1.42, TOP + 0.50, -0.02], 0.135, id_quat()));
    let mut post = Wrought::new();
    post.rod(
        Coat::Brass,
        [-1.42, TOP - 0.01, 0.0],
        [-1.42, TOP + 0.44, 0.0],
        0.020,
        0.0,
    );
    parts.push(post.here());
    parts.push(fx::wisp(
        [whistle(6)[0], main_y + 0.42, main_z - 0.10],
        0x5e01,
    ));
    let chest = firm(block([2.90, 0.46, 0.62], [0.0, 0.29, 0.0], Coat::Cream));
    stand(chest, parts)
}
