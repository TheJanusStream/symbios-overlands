//! Monolith shard - an Alien-Monolithic prop. A blade broken from some
//! greater monolith, stuck askew in a seven-sided foot with splinters round
//! it. Its top has come apart, and the pieces still hang over the break in
//! the light that runs out of it and down a crack in each face. Lit trim the
//! ruin pass can darken.

use crate::catalogue::items::util::{
    aim_y, cylinder_tapered, glow, id_quat, nest, prim, quat_mul, quat_x, quat_y, quat_z, solid,
    strut, superellipsoid, torus,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::{Fp4, Generator, GeneratorKind};
use crate::seeded_defaults::ThemeArchetype;

use super::relic::{bevelled, drawn_in, honed, polished, round, turned};
use super::{ENERGY_BLUE, GLYPH_CYAN, GLYPH_VIOLET};

pub struct MonolithShard;

impl CatalogueEntry for MonolithShard {
    fn slug(&self) -> &'static str {
        "monolith_shard"
    }
    fn name(&self) -> &'static str {
        "Monolith Shard"
    }
    fn description(&self) -> &'static str {
        "A leaning blade of black glass, its broken top hanging in pieces over the light that cracks its face."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Prop
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::AlienMonolithic]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::MONOLITH_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 1.0,
            min_spawn_dist: 18.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The standing blade: its width, height and thickness, how much of its
/// thickness it loses by its top, and how it is turned in its foot.
const BLADE: [f32; 3] = [0.62, 1.50, 0.36];
const THINS: f32 = 0.16;
const TURN: f32 = 0.12;

/// The crack down the blade's face from the break: across and up, in metres
/// from the middle of the blade's foot.
const CRACK: [[f32; 2]; 8] = [
    [0.06, 1.49],
    [-0.03, 1.31],
    [0.08, 1.17],
    [-0.05, 0.97],
    [0.05, 0.83],
    [-0.09, 0.60],
    [0.00, 0.43],
    [-0.10, 0.22],
];
/// The shorter one down its back, to the second blade.
const BACK_CRACK: [[f32; 2]; 5] = [
    [0.02, 1.49],
    [0.11, 1.33],
    [0.01, 1.20],
    [0.10, 1.04],
    [0.04, 0.88],
];
/// Hair cracks leaving the front one: which corner, how far across and up.
const HAIRS: [(usize, [f32; 2]); 4] = [
    (1, [-0.13, -0.10]),
    (2, [0.12, -0.09]),
    (4, [0.14, -0.11]),
    (5, [-0.12, -0.05]),
];

/// The splinters round the foot: at which turn, how far out, how long, how
/// thick, and how far they lean outward.
const SPLINTERS: [[f32; 5]; 5] = [
    [0.10, 0.40, 0.62, 0.12, 0.42],
    [0.33, 0.36, 0.42, 0.10, 0.35],
    [0.52, 0.42, 0.80, 0.13, 0.38],
    [0.70, 0.38, 0.36, 0.09, 0.50],
    [0.88, 0.43, 0.50, 0.10, 0.45],
];

fn build_tree() -> Generator {
    let foot = drawn_in(
        cylinder_tapered(0.54, 0.10, 7, 0.0, honed()),
        [0.14, 0.14],
        0.0,
    );
    // A seven-sided thread of light in the foot's side.
    let mut thread = torus(0.013, 0.47, glow(ENERGY_BLUE, 2.2));
    if let GeneratorKind::Torus {
        minor_resolution,
        major_resolution,
        ..
    } = &mut thread
    {
        (*minor_resolution, *major_resolution) = (6, 7);
    }
    let mut parts = vec![prim(thread, [0.0, 0.075, 0.0], id_quat())];
    parts.extend(SPLINTERS.map(splinter));
    // Everything of the blade leans together.
    let lean = quat_mul(quat_z(-0.17), quat_x(0.10));
    parts.extend(turned(blade(), lean, [-0.14, 0.02, 0.0]));
    nest(prim(solid(foot), [0.0, 0.05, 0.0], id_quat()), parts)
}

fn splinter([turn, out, long, thick, lean]: [f32; 5]) -> Generator {
    let foot = round(out, turn, 0.03);
    let away = round(lean, turn, 1.0);
    let half = long * 0.5 / (1.0 + lean * lean).sqrt();
    prim(
        drawn_in(
            cylinder_tapered(thick, long, 5, 0.0, polished()),
            [0.88, 0.88],
            0.0,
        ),
        [0, 1, 2].map(|k| foot[k] + away[k] * half),
        quat_mul(aim_y(away), quat_y(turn * 9.0)),
    )
}

/// The blade and its broken top, standing straight on the origin: the four
/// pieces that hang over the break last.
fn blade() -> Vec<Generator> {
    let piece = |size: [f32; 3], at: [f32; 3], taper: [f32; 2], lean: f32, turn: Fp4| {
        let bevel = (size[0] * 0.12).min(size[2] * 0.2).min(0.035);
        prim(
            solid(drawn_in(bevelled(size, bevel, 1, polished()), taper, lean)),
            at,
            turn,
        )
    };
    let light = |half: [f32; 3], at: [f32; 3], color: [f32; 3]| {
        prim(
            superellipsoid(half, 1.0, 1.0, glow(color, 2.5)),
            at,
            id_quat(),
        )
    };
    let mut parts = vec![
        piece(
            BLADE,
            [0.0, BLADE[1] * 0.5, 0.0],
            [0.22, THINS],
            0.06,
            quat_y(TURN),
        ),
        piece(
            [0.44, 0.95, 0.30],
            [-0.25, 0.46, 0.10],
            [0.45, 0.35],
            -0.05,
            quat_mul(quat_y(-0.30), quat_z(0.05)),
        ),
    ];
    // The crack stands on the blade's face, so it is turned with it.
    let on_face = |side: f32, [x, y]: [f32; 2]| {
        let half = BLADE[2] * 0.5 * (1.0 - THINS * y / BLADE[1]);
        [x, y, side * (half + 0.001)]
    };
    let front = |at: [f32; 2]| on_face(-1.0, at);
    let run = |side: f32, corners: &[[f32; 2]]| -> Vec<Generator> {
        corners
            .windows(2)
            .enumerate()
            .map(|(k, pair)| {
                let thick = (0.017 - 0.0011 * k as f32).max(0.0101);
                let light = glow(GLYPH_CYAN, 2.4);
                strut(
                    on_face(side, pair[0]),
                    on_face(side, pair[1]),
                    thick,
                    5,
                    light,
                )
            })
            .collect()
    };
    let mut crack = run(-1.0, &CRACK);
    crack.extend(run(1.0, &BACK_CRACK));
    crack.extend(HAIRS.map(|(corner, [across, up])| {
        let [x, y] = CRACK[corner];
        let end = front([x + across, y + up]);
        strut(front([x, y]), end, 0.0101, 5, glow(GLYPH_VIOLET, 2.6))
    }));
    parts.extend(turned(crack, quat_y(TURN), [0.0; 3]));
    // Light standing in the two breaks.
    parts.push(light([0.17, 0.045, 0.09], [0.05, 1.535, 0.0], GLYPH_CYAN));
    parts.push(light(
        [0.095, 0.032, 0.055],
        [0.13, 2.045, 0.0],
        GLYPH_VIOLET,
    ));
    parts.extend([
        piece(
            [0.43, 0.46, 0.26],
            [0.10, 1.80, 0.0],
            [0.30, 0.25],
            0.05,
            quat_mul(quat_y(0.20), quat_z(-0.10)),
        ),
        piece(
            [0.25, 0.44, 0.17],
            [0.17, 2.27, 0.01],
            [0.88, 0.80],
            0.04,
            quat_mul(quat_y(0.42), quat_z(-0.20)),
        ),
        piece(
            [0.12, 0.17, 0.09],
            [-0.17, 1.68, -0.05],
            [0.5, 0.5],
            0.0,
            quat_mul(quat_y(0.70), quat_z(0.50)),
        ),
        piece(
            [0.09, 0.13, 0.07],
            [0.36, 2.03, 0.06],
            [0.5, 0.5],
            0.0,
            quat_mul(quat_y(-0.60), quat_z(-0.60)),
        ),
    ]);
    parts
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalogue::items::overhaul::{assert_no_z_fighting, assert_nothing_floats};
    use crate::catalogue::items::util::{
        assert_no_tilted_parents, assert_sanitize_stable, placed, triangle_count,
    };

    #[test]
    fn build_round_trips_through_sanitize() {
        assert_sanitize_stable(&build_tree(), "monolith_shard");
    }

    /// The broken top hangs so close over the light in its breaks that the
    /// whole blade reads as one thing: no piece drifts off alone.
    #[test]
    fn the_shard_hangs_together() {
        let shard = build_tree();
        assert_no_tilted_parents(&shard, "monolith_shard");
        assert_no_z_fighting(&shard, "monolith_shard");
        assert_nothing_floats(&shard, "monolith_shard");
    }

    /// Each crack lies in the blade's face along its whole run: half sunk,
    /// so it neither hides in the glass nor stands off it.
    #[test]
    fn the_crack_lies_in_the_blades_face() {
        let shard = build_tree();
        let nodes = placed(&shard);
        let blade = nodes
            .iter()
            .find(|p| matches!(&p.node.kind, GeneratorKind::Bevel { size, .. } if size.0 == BLADE))
            .expect("the standing blade");
        let into = blade.world.compute_affine().inverse();
        let mut seen = 0;
        for p in &nodes {
            let GeneratorKind::Cylinder { height, common, .. } = &p.node.kind else {
                continue;
            };
            if common.material.emission_strength.0 == 0.0 {
                continue;
            }
            seen += 1;
            for end in [-0.5, 0.5] {
                let at = into.transform_point3(p.at([0.0, end * height.0, 0.0]));
                let up = at.y / BLADE[1] + 0.5;
                let face = BLADE[2] * 0.5 * (1.0 - THINS * up);
                assert!(
                    (at.z.abs() - face).abs() < 0.004,
                    "a crack's end stands {} m off the face",
                    at.z.abs() - face
                );
                assert!(
                    at.x.abs() < BLADE[0] * 0.5 * 0.78,
                    "a crack leaves the face"
                );
            }
        }
        assert_eq!(seen, CRACK.len() - 1 + BACK_CRACK.len() - 1 + HAIRS.len());
    }

    #[test]
    fn its_cost_is_bounded() {
        let triangles = triangle_count(&build_tree());
        assert!(triangles < 4_500, "{triangles} triangles");
    }
}
