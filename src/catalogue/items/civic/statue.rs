//! Statue - the Wayfarer: a traveller in bronze who walks into the wind, a
//! hand on the hat, the cape blown out behind (#972). A prosperity-Rich
//! scatter prop.
//!
//! Nobody in particular, so at home everywhere: every settlement was
//! somebody's destination. The pose is what is read at a distance - the
//! long step, the lean, the arm up, the staff set ahead - so all of the
//! figure hangs on one line from the back heel to the brim. The bronze has
//! gone green but for the toe of the forward boot, which people touch.
//!
//! Somebody was sorry for a person out in all weathers, and has tied a
//! scarf round the neck: real wool, and red.

use crate::catalogue::items::util::{
    assemble, blade, blob_capsule, blob_ellipsoid, blob_group, boss, carried, cushion, drum, firm,
    hoop, id_quat, limb, planted, prim, quat_mul, quat_x, quat_y, quat_z, slab, thrown, tipped,
    up_along, worn,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::pds::generator::BlobElement;
use crate::seeded_defaults::{ProsperityBand, ProsperityTier, ThemeArchetype};

use super::coats::Coat;

/// The height the traveller walks on, and how much over life they are.
const PLINTH: f32 = 1.06;
const SIZE: f32 = 1.16;
/// They walk to the front, and to one side of it.
const TURN: f32 = 0.80;

pub struct Statue;

impl CatalogueEntry for Statue {
    fn slug(&self) -> &'static str {
        "statue"
    }
    fn name(&self) -> &'static str {
        "Statue"
    }
    fn description(&self) -> &'static str {
        "A bronze wayfarer striding into the wind. Somebody has tied on a real scarf."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Prop
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        super::all_themes()
    }
    fn prosperity_band(&self) -> ProsperityBand {
        ProsperityBand::only(ProsperityTier::Rich)
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 1.4,
            min_spawn_dist: 20.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// A limb of the body from one joint to the next.
fn bone(a: [f32; 3], b: [f32; 3], thick: f32) -> BlobElement {
    let run = [0, 1, 2].map(|k| b[k] - a[k]);
    let long = run.iter().map(|v| v * v).sum::<f32>().sqrt();
    let middle = [0, 1, 2].map(|k| (a[k] + b[k]) / 2.0);
    blob_capsule(middle, thick, long / 2.0, up_along(run), 0.035)
}

fn turned_blob(at: [f32; 3], half: [f32; 3], pitch: f32) -> BlobElement {
    BlobElement {
        rotation: quat_x(pitch),
        ..blob_ellipsoid(at, half, 0.03)
    }
}

/// The body, 1.8 m tall, its forward foot to the front.
fn body() -> Generator {
    let elbow = [0.375, 1.530, -0.175];
    let parts = vec![
        // The forward leg, set down flat, and the one that pushes off.
        bone([-0.085, 0.90, 0.0], [-0.100, 0.53, -0.255], 0.074),
        bone([-0.100, 0.53, -0.255], [-0.100, 0.12, -0.320], 0.058),
        turned_blob([-0.100, 0.052, -0.385], [0.052, 0.048, 0.130], 0.0),
        bone([0.085, 0.90, 0.02], [0.100, 0.50, 0.130], 0.074),
        bone([0.100, 0.50, 0.130], [0.100, 0.17, 0.425], 0.055),
        turned_blob([0.100, 0.075, 0.420], [0.048, 0.043, 0.118], -0.70),
        // The coat to the knee, pressed against the legs by the wind.
        turned_blob([0.0, 0.795, 0.015], [0.178, 0.255, 0.170], -0.10),
        turned_blob([0.0, 1.030, -0.025], [0.140, 0.130, 0.108], 0.0),
        turned_blob([0.0, 1.245, -0.075], [0.168, 0.185, 0.122], -0.18),
        turned_blob([0.0, 1.395, -0.110], [0.212, 0.066, 0.092], 0.0),
        bone([0.0, 1.46, -0.125], [0.0, 1.56, -0.150], 0.052),
        turned_blob([0.0, 1.645, -0.175], [0.080, 0.106, 0.094], 0.0),
        turned_blob([0.0, 1.578, -0.228], [0.048, 0.044, 0.042], 0.0),
        turned_blob([0.0, 1.640, -0.274], [0.017, 0.030, 0.022], 0.0),
        // The arm that holds the hat.
        bone([0.190, 1.395, -0.110], elbow, 0.055),
        bone(elbow, [0.225, 1.745, -0.250], 0.044),
    ];
    prim(
        blob_group(parts, 48, Coat::Patina.into()),
        [0.0; 3],
        id_quat(),
    )
}

/// One gore of the cape, from the shoulder `x` out behind.
fn gore(x: f32, yaw: f32, lift: f32, long: f32) -> Generator {
    let run = [
        [0.0, 0.0, 0.018],
        [0.105, -0.130, 0.018],
        [0.150, -0.340, 0.017],
        [0.235, -0.545, 0.016],
        [0.430 * long, -0.675 + lift * 0.4, 0.015],
        [0.650 * long, -0.700 + lift * 0.8, 0.013],
        [0.850 * long, -0.660 + lift, 0.004],
    ];
    planted(
        blade(
            std::f32::consts::FRAC_PI_2,
            &run,
            5.4,
            [7, 3],
            Coat::Patina.into(),
        ),
        [x, 1.440, -0.070],
        quat_y(yaw),
    )
}

fn wayfarer() -> Vec<Generator> {
    let mut parts = vec![body()];
    // The arm with the staff.
    parts.push(limb(
        &[
            [-0.180, 1.400, -0.110, 0.060],
            [-0.255, 1.275, -0.150, 0.054],
            [-0.285, 1.165, -0.240, 0.050],
            [-0.290, 1.170, -0.360, 0.042],
            [-0.290, 1.200, -0.455, 0.034],
        ],
        [9, 3],
        Coat::Patina,
    ));
    parts.push(boss(
        [0.042, 0.050, 0.046],
        [6, 9],
        [-0.291, 1.212, -0.480],
        Coat::Patina,
    ));
    parts.push(limb(
        &[
            [-0.305, 0.0, -0.700, 0.015],
            [-0.297, 0.800, -0.555, 0.017],
            [-0.288, 1.420, -0.442, 0.019],
            [-0.283, 1.780, -0.377, 0.026],
        ],
        [7, 2],
        Coat::Patina,
    ));
    // The hand on the crown, and the hat pulled down over the brow.
    parts.push(boss(
        [0.046, 0.030, 0.058],
        [6, 9],
        [0.175, 1.775, -0.262],
        Coat::Patina,
    ));
    let hat = thrown(
        &[
            (0.0, -0.030),
            (0.120, -0.020),
            (0.205, -0.022),
            (0.252, -0.040),
            (0.258, -0.026),
            (0.205, 0.000),
            (0.112, 0.014),
            (0.102, 0.070),
            (0.088, 0.118),
            (0.050, 0.130),
            (0.0, 0.112),
        ],
        20,
        [0.0; 3],
        Coat::Patina,
    );
    parts.push(planted(
        hat,
        [0.0, 1.728, -0.165],
        quat_mul(quat_x(-0.20), quat_z(-0.06)),
    ));
    // The cape: a yoke over the shoulders and four gores in the wind.
    parts.push(cushion(
        [0.222, 0.050, 0.120],
        [0.9, 0.8],
        [7, 14],
        [0.0, 1.428, -0.085],
        Coat::Patina,
    ));
    for (x, yaw, lift, long) in [
        (-0.135, -0.13, 0.10, 0.92),
        (-0.045, -0.05, -0.02, 1.06),
        (0.045, 0.04, 0.12, 1.12),
        (0.135, 0.14, 0.02, 0.96),
    ] {
        parts.push(gore(x, yaw, lift, long));
    }
    // A satchel at the hip, and its strap.
    parts.push(tipped(
        cushion(
            [0.042, 0.090, 0.115],
            [0.5, 0.5],
            [6, 12],
            [-0.205, 0.900, 0.060],
            Coat::Patina,
        ),
        quat_z(-0.12),
    ));
    parts.push(limb(
        &[
            [0.105, 1.445, -0.140, 0.014],
            [0.055, 1.340, -0.200, 0.014],
            [-0.040, 1.180, -0.195, 0.014],
            [-0.135, 1.030, -0.125, 0.014],
            [-0.205, 0.960, 0.0, 0.014],
        ],
        [5, 3],
        Coat::Bronze,
    ));
    // The toe that people touch.
    parts.push(boss(
        [0.0535, 0.0480, 0.062],
        [6, 10],
        [-0.100, 0.053, -0.458],
        Coat::Bronze,
    ));
    parts.extend(scarf());
    parts
}

/// The scarf: a loop round the neck and two ends, one down the chest and
/// one off with the wind.
fn scarf() -> Vec<Generator> {
    let red = || Coat::Paint([0.62, 0.045, 0.030]);
    let mut parts = vec![
        tipped(
            hoop([0.082, 0.038], [7, 16], [0.0, 1.500, -0.140], red()),
            quat_x(-0.22),
        ),
        tipped(
            hoop([0.088, 0.032], [7, 16], [0.0, 1.462, -0.130], red()),
            quat_mul(quat_x(-0.12), quat_z(0.12)),
        ),
        boss([0.040, 0.044, 0.034], [6, 9], [0.045, 1.462, -0.232], red()),
    ];
    let flying = [
        [0.0, 0.0, 0.020],
        [0.120, 0.050, 0.019],
        [0.260, 0.010, 0.018],
        [0.390, 0.060, 0.018],
        [0.520, 0.035, 0.017],
        [0.620, 0.090, 0.014],
    ];
    parts.push(planted(
        blade(
            std::f32::consts::FRAC_PI_2,
            &flying,
            3.0,
            [7, 3],
            red().into(),
        ),
        [0.075, 1.500, -0.075],
        quat_y(0.20),
    ));
    let hanging = [
        [0.0, 0.0, 0.017],
        [0.030, -0.110, 0.017],
        [0.022, -0.230, 0.016],
        [0.040, -0.330, 0.013],
    ];
    parts.push(planted(
        blade(
            -std::f32::consts::FRAC_PI_2,
            &hanging,
            3.0,
            [7, 3],
            red().into(),
        ),
        [0.050, 1.445, -0.232],
        quat_y(0.0),
    ));
    parts
}

fn build_tree() -> Generator {
    let stone = |wide: f32, [low, high]: [f32; 2], edge: f32| {
        worn(
            [wide, high - low, wide],
            edge,
            [0.0, (low + high) / 2.0, 0.0],
            Coat::Stone,
        )
    };
    let mut parts = vec![
        firm(stone(1.46, [-0.32, 0.150], 0.025)),
        firm(stone(1.12, [0.10, 0.290], 0.045)),
        firm(stone(0.92, [0.25, 0.940], 0.012)),
        stone(1.02, [0.885, 0.945], 0.028),
        firm(stone(1.10, [0.935, 1.030], 0.022)),
        drum(0.48, 0.09, 24, [0.0, PLINTH - 0.045, 0.0], Coat::Patina),
        // A plain bronze tablet on the front, its four nails.
        slab([0.46, 0.30, 0.03], [0.0, 0.585, -0.462], Coat::Patina),
    ];
    for x in [-0.195, 0.195] {
        for y in [0.470, 0.700] {
            parts.push(boss([0.012; 3], [4, 6], [x, y, -0.478], Coat::Bronze));
        }
    }
    // On it a road that goes over two hills into the sun.
    parts.push(limb(
        &[
            [-0.17, 0.515, -0.478, 0.012],
            [-0.06, 0.565, -0.479, 0.011],
            [0.02, 0.545, -0.479, 0.010],
            [0.10, 0.590, -0.478, 0.010],
            [0.17, 0.560, -0.478, 0.010],
        ],
        [5, 3],
        Coat::Bronze,
    ));
    parts.push(boss(
        [0.030, 0.030, 0.012],
        [5, 12],
        [0.095, 0.645, -0.478],
        Coat::Bronze,
    ));
    // Pebbles that those who set out have left on the step.
    for (i, (x, size)) in [
        (0.40, 0.034),
        (0.475, 0.026),
        (0.445, 0.021),
        (-0.44, 0.030),
    ]
    .into_iter()
    .enumerate()
    {
        parts.push(boss(
            [size, size * 0.62, size * 0.85],
            [5, 8],
            [x, 0.150 + size * 0.5, -0.640 + 0.03 * (i % 2) as f32],
            [Coat::DarkStone, Coat::PlainStone][i % 2],
        ));
    }
    parts.extend(carried(
        wayfarer(),
        [0.03, PLINTH - 0.004, 0.02],
        quat_y(TURN),
        SIZE,
    ));
    assemble(parts)
}
