//! Barrel fire - an old drum with a fire in it, kept by somebody who has
//! made a hearth of it (#972). A prosperity-Poor scatter prop.
//!
//! Whoever keeps it punched flowers into the drum for the draught, and they
//! glow; a kettle stands on two bars over the coals, a stool with a folded
//! blanket is drawn up, split wood lies ready. On the rim a pair of small
//! mittens is drying.
//!
//! The fire itself is particles ([`super::fx`]): two layers of flame,
//! embers and two of smoke. Only the coals, which do lie still, are drawn.

use crate::catalogue::items::fx::light::{Lamp, lit_at};
use crate::catalogue::items::util::{
    assemble, blob_ellipsoid, blob_group, carried, cushion, cut_round, cylinder_tapered, drum,
    firm, hoop, id_quat, limb, prim, quat_mul, quat_x, quat_y, quat_z, round, thrown, tipped,
    turns, upright, with_cut,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::{ProsperityBand, ProsperityTier, ThemeArchetype};

use super::coats::{Coat, Dye, Wood};
use super::fx;

/// The drum's height, its radius, and how much of that is bored out.
const HIGH: f32 = 0.88;
const R: f32 = 0.315;
const BORE: f32 = 0.92;
/// Where the coals lie.
const COALS: f32 = 0.40;
/// Every barrel burns the same fire, whatever world it stands in.
const FX_SEED: u64 = 0x0BA9_9E1F;

pub struct BarrelFire;

impl CatalogueEntry for BarrelFire {
    fn slug(&self) -> &'static str {
        "barrel_fire"
    }
    fn name(&self) -> &'static str {
        "Barrel Fire"
    }
    fn description(&self) -> &'static str {
        "A fire kept in an old drum punched with flowers, with a kettle on and mittens drying."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Prop
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        super::all_themes()
    }
    fn prosperity_band(&self) -> ProsperityBand {
        ProsperityBand::only(ProsperityTier::Poor)
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 1.0,
            min_spawn_dist: 20.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// A flower of seven holes in the drum's side at `turn`, the coals behind
/// it.
fn punched(turn: f32) -> Generator {
    let y = 0.585;
    let hole = |along: f32, up: f32, size: f32| {
        let a = turn + along / R;
        let mut spot = blob_ellipsoid(round(a, R - 0.002, y + up), [size, size, 0.011], 0.0);
        spot.rotation = quat_y(-a - std::f32::consts::FRAC_PI_2);
        spot
    };
    let mut holes = vec![hole(0.0, 0.0, 0.023)];
    for (_, a) in turns(6) {
        let (s, c) = a.sin_cos();
        holes.push(hole(0.062 * c, 0.062 * s, 0.019));
    }
    prim(
        blob_group(holes, 18, Coat::Embers.into()),
        [0.0; 3],
        id_quat(),
    )
}

fn kettle(at: [f32; 3]) -> Vec<Generator> {
    let enamel = Coat::Glaze([0.045, 0.150, 0.235]);
    let parts = vec![
        thrown(
            &[
                (0.0, 0.0),
                (0.098, 0.0),
                (0.122, 0.030),
                (0.122, 0.075),
                (0.095, 0.130),
                (0.055, 0.150),
                (0.0, 0.152),
            ],
            13,
            [0.0; 3],
            enamel,
        ),
        cut_round(
            &[
                (0.0, 0.0),
                (0.060, 0.0),
                (0.052, 0.016),
                (0.016, 0.026),
                (0.020, 0.044),
                (0.0, 0.050),
            ],
            12,
            [0.0, 0.144, 0.0],
            Coat::Dark,
        ),
        limb(
            &[
                [-0.095, 0.050, 0.0, 0.026],
                [-0.145, 0.085, 0.0, 0.018],
                [-0.170, 0.145, 0.0, 0.013],
                [-0.192, 0.158, 0.0, 0.013],
            ],
            [7, 2],
            enamel,
        ),
        limb(
            &[
                [-0.080, 0.128, 0.0, 0.010],
                [-0.075, 0.215, 0.0, 0.010],
                [0.0, 0.258, 0.0, 0.012],
                [0.075, 0.215, 0.0, 0.010],
                [0.080, 0.128, 0.0, 0.010],
            ],
            [5, 2],
            Coat::Iron,
        ),
    ];
    carried(parts, at, quat_y(0.6), 1.0)
}

/// A stool from the end of a log, a blanket folded on it and a mug.
fn stool(at: [f32; 3]) -> Vec<Generator> {
    let mut log = cut_round(
        &[
            (0.0, -0.24),
            (0.180, -0.24),
            (0.172, 0.10),
            (0.176, 0.395),
            (0.166, 0.405),
            (0.0, 0.405),
        ],
        11,
        [0.0; 3],
        Coat::Staves(Wood::Grey, 0.05),
    );
    log = firm(log);
    let fold = |y: f32, half: [f32; 2], dye: Dye| {
        cushion(
            [half[0], 0.018, half[1]],
            [0.35, 0.35],
            [6, 14],
            [-0.015, y, 0.02],
            Coat::Washed(dye),
        )
    };
    let mut parts = vec![
        log,
        drum(0.158, 0.02, 11, [0.0, 0.402, 0.0], Coat::Plain(Wood::New)),
        fold(0.424, [0.150, 0.118], Dye::Indigo),
        fold(0.455, [0.144, 0.113], Dye::Linen),
        fold(0.486, [0.147, 0.115], Dye::Indigo),
    ];
    parts.extend(carried(
        vec![
            cut_round(
                &[
                    (0.0, 0.0),
                    (0.040, 0.0),
                    (0.042, 0.085),
                    (0.036, 0.085),
                    (0.034, 0.055),
                    (0.0, 0.055),
                ],
                12,
                [0.0; 3],
                Coat::Tin,
            ),
            tipped(
                hoop([0.024, 0.010], [5, 9], [0.046, 0.045, 0.0], Coat::Tin),
                upright(),
            ),
        ],
        [0.045, 0.503, -0.015],
        quat_y(0.9),
        1.0,
    ));
    carried(parts, at, quat_y(0.5), 1.0)
}

/// A small mitten hung on the rim at `turn` to dry, its thumb to one side.
fn mitten(turn: f32, thumb: f32) -> Vec<Generator> {
    let wool = Coat::Washed(Dye::Madder);
    let parts = vec![
        limb(
            &[
                [0.0, -0.030, -0.040, 0.030],
                [0.0, -0.075, -0.048, 0.039],
                [0.0, -0.135, -0.052, 0.046],
                [0.0, -0.180, -0.050, 0.040],
                [0.0, -0.212, -0.047, 0.018],
            ],
            [8, 2],
            wool,
        ),
        limb(
            &[
                [thumb * 0.022, -0.075, -0.050, 0.019],
                [thumb * 0.066, -0.098, -0.052, 0.020],
                [thumb * 0.078, -0.138, -0.052, 0.012],
            ],
            [6, 2],
            wool,
        ),
        // The knitted cuff.
        limb(
            &[[0.0, 0.018, -0.022, 0.034], [0.0, -0.050, -0.044, 0.037]],
            [9, 2],
            Coat::Washed(Dye::Linen),
        ),
    ];
    let [x, _, z] = round(turn, R - 0.012, 0.0);
    carried(
        parts,
        [x, HIGH + 0.012, z],
        quat_y(-turn - std::f32::consts::FRAC_PI_2),
        1.0,
    )
}

fn firewood(at: [f32; 3]) -> Vec<Generator> {
    let split = |x: f32, y: f32, turn: f32, long: f32| {
        let log = drum(0.062, long, 5, [x, y, 0.0], Coat::Plain(Wood::Oak));
        let end = drum(0.052, long + 0.012, 5, [x, y, 0.0], Coat::Plain(Wood::New));
        let lay = quat_mul(quat_x(std::f32::consts::FRAC_PI_2), quat_y(turn));
        [tipped(log, lay), tipped(end, lay)]
    };
    let mut parts = Vec::new();
    for (x, y, turn, long) in [
        (-0.115, 0.050, 0.3, 0.38),
        (0.010, 0.050, 1.0, 0.41),
        (0.130, 0.052, 0.1, 0.36),
        (-0.050, 0.145, 0.7, 0.37),
        (0.075, 0.145, 0.2, 0.40),
        (0.015, 0.235, 0.5, 0.36),
    ] {
        parts.extend(split(x, y, turn, long));
    }
    carried(parts, at, quat_y(-0.35), 1.0)
}

fn build_tree() -> Generator {
    let shell = firm(prim(
        with_cut(
            cylinder_tapered(R, HIGH + 0.24, 20, 0.0, Coat::Rust.into()),
            [0.0, 1.0],
            [0.0, 1.0],
            BORE,
        ),
        [0.0, HIGH / 2.0 - 0.12, 0.0],
        id_quat(),
    ));
    let mut parts = vec![
        shell,
        drum(
            R * BORE + 0.01,
            0.10,
            16,
            [0.0, COALS - 0.08, 0.0],
            Coat::Dark,
        ),
        hoop(
            [R + 0.002, 0.018],
            [6, 22],
            [0.0, 0.300, 0.0],
            Coat::RustPlain,
        ),
        hoop(
            [R + 0.002, 0.018],
            [6, 22],
            [0.0, 0.775, 0.0],
            Coat::RustPlain,
        ),
        hoop([R - 0.012, 0.021], [6, 22], [0.0, HIGH, 0.0], Coat::Dark),
    ];
    parts.extend([-1.10_f32, 0.99, 3.09].map(punched));
    // The coals: one heap, no two of a size.
    let coals = turns(9)
        .map(|(i, turn)| {
            let out = [0.17, 0.10, 0.19][i % 3];
            let size = 0.072 + 0.014 * ((i * 5) % 3) as f32;
            blob_ellipsoid(
                round(turn, out, COALS + [0.0, 0.045, 0.01][i % 3]),
                [size, size * 0.72, size * 0.9],
                0.01,
            )
        })
        .collect();
    let over = HIGH + 0.25;
    parts.push(lit_at(
        prim(
            blob_group(coals, 16, Coat::Embers.into()),
            [0.0; 3],
            id_quat(),
        ),
        Lamp::Fire { over },
        [0.0, over, 0.0],
    ));
    for (x, y, z, turn) in [(0.10, 0.60, 0.05, 0.30), (-0.08, 0.57, 0.08, -0.38)] {
        parts.push(tipped(
            drum(0.026, 0.46, 6, [x, y, z], Coat::Dark),
            quat_mul(quat_z(turn), quat_x(-0.25)),
        ));
    }
    // Two bars across the back half, and the kettle on them.
    for z in [0.055, 0.185] {
        let half = (R * R - z * z).sqrt() + 0.045;
        parts.push(limb(
            &[
                [-half, HIGH + 0.026, z, 0.011],
                [half, HIGH + 0.026, z, 0.011],
            ],
            [6, 2],
            Coat::Iron,
        ));
    }
    parts.extend(kettle([0.045, HIGH + 0.036, 0.120]));
    parts.extend(mitten(-2.20, -1.0));
    parts.extend(mitten(-1.76, 1.0));
    parts.extend(stool([-0.74, 0.0, -0.20]));
    parts.extend(firewood([0.70, 0.0, 0.05]));

    // From the coals up: flame, embers, soot, and the pale smoke over it.
    let mut body = fx::flame_body([0.0, COALS + 0.12, 0.0], FX_SEED);
    body.audio = fx::fire_crackle();
    parts.extend([
        body,
        fx::flame_core([0.0, COALS + 0.18, 0.0], FX_SEED ^ 0x11),
        fx::embers([0.0, COALS + 0.32, 0.0], FX_SEED ^ 0x22),
        fx::smoke_soot([0.0, 1.20, 0.0], FX_SEED ^ 0x33),
        fx::smoke_plume([0.0, 1.98, 0.0], FX_SEED ^ 0x44),
    ]);
    assemble(parts)
}
