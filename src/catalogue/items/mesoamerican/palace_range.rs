//! Palace range - a Mesoamerican secondary in the manner of the Puuc
//! quadrangles: a long low building round three sides of a raised court.
//!
//! Where the [step pyramid](super::step_pyramid) is the theme's vertical
//! statement, the range is its horizontal one. Its walls are drawn by a
//! grammar (`palace_range.cga`), which carves the plan with `ShapeU`: the
//! range takes the three `Shape` parts, the court the `Remainder`. The
//! elevation is the Puuc order, bottom to top: a plain wall broken by a
//! rhythm of doorways, a bound moulding, a deep mosaic frieze, a cornice of
//! three courses, and stepped merlons, over which some palaces raise a
//! pierced comb.
//!
//! **One building, one decision.** The frieze's mosaic, the rhythm of its
//! doors and its crown are each a `Pick`, so all three wings agree; only
//! what varies bay by bay (a door, a curtained one, a niche) is rolled bay
//! by bay.
//!
//! What no grammar draws stands on it as parts of its own: the rain god's
//! face at the corners and over the court, two serpents down the cheeks of
//! the stair with a fire over each, and in the court the ruler's throne, a
//! jaguar with a head at either end.

use std::collections::HashMap;
use std::f32::consts::TAU;

use crate::catalogue::items::fx::light::Lamp;
use crate::catalogue::items::street::statements;
use crate::catalogue::items::util::{
    attach, boss, carried, cushion, cut_round, firm, footing, hoop, id_quat, limb, slab, strut,
    tooth, worn,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::{Fp3, Fp4, Generator, GeneratorKind, SovereignMaterialSettings};
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::MESO_BAND;
use super::coats::{Coat, render};
use super::figures::{SERPENT, serpent, standard};
use super::masonry::{blaze, brazier};

/// The lot the grammar fills, its stair included.
const LOT_X: f32 = 24.0;
const LOT_Z: f32 = 21.0;
/// The podium's top.
const PODIUM: f32 = 2.4;
/// The middle of the frieze.
const FRIEZE: f32 = 6.07;

pub struct PalaceRange;

impl CatalogueEntry for PalaceRange {
    fn slug(&self) -> &'static str {
        "palace_range"
    }
    fn name(&self) -> &'static str {
        "Palace Range"
    }
    fn description(&self) -> &'static str {
        "Palace round a raised court: painted doorways under a mosaic frieze, rain-god masks and a jaguar throne."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    /// Leads a settlement of its theme as its landmark (#1783).
    fn leads(&self) -> bool {
        true
    }
    /// The dressed-stone city, not the farming settlement - the destitute end
    /// of the theme stays the [`adobe_hut`](super::adobe_hut) kit.
    fn prosperity_band(&self) -> ProsperityBand {
        MESO_BAND
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Mesoamerican]
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 12.0,
            min_spawn_dist: 44.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The palette, keyed by the `Mat("...")` names the grammar emits.
fn materials() -> HashMap<String, SovereignMaterialSettings> {
    let cloth = render(
        [0.05, 0.36, 0.42],
        [0.03, 0.24, 0.30],
        [0.95, 1.2, 10.0, 1.0],
    );
    [
        ("Stone", Coat::Stone.into()),
        ("Lime", Coat::Lime.into()),
        ("Red", Coat::Red.into()),
        ("Blue", Coat::Blue.into()),
        ("Carved", Coat::CarvedRed.into()),
        ("Plaza", Coat::Paving.into()),
        ("Shadow", Coat::Dark.into()),
        ("Cloth", cloth),
        ("Ochre", Coat::Ochre.into()),
    ]
    .map(|(slot, material)| (slot.to_string(), material))
    .into()
}

fn build_kind() -> GeneratorKind {
    GeneratorKind::Shape {
        grammar_source: statements(include_str!("palace_range.cga")).join("\n"),
        root_rule: "Lot".to_string(),
        footprint: Fp3([LOT_X, 0.0, LOT_Z]),
        seed: 7,
        materials: materials(),
        // Engaged half-columns, not square pickets.
        round_meshes: vec!["Colonnette".to_string()],
        // What a visitor stands on or walks into: a doorway's dark is a
        // room nobody has drawn, and closes it.
        solid_meshes: [
            "Comb", "Deck", "Floor", "Lintel", "Merlon", "Podium", "Rim", "Room", "Step", "Wall",
        ]
        .map(str::to_string)
        .to_vec(),
    }
}

/// The rain god as a frieze shows him, `size` times 1.46 m wide: scrolled
/// eyes, a row of teeth, and a long curled nose.
fn mask(at: [f32; 3], size: f32) -> Vec<Generator> {
    let mut parts = vec![worn([1.46, 1.10, 0.34], 0.05, [0.0; 3], Coat::Blue)];
    for e in [-1.0, 1.0] {
        parts.push(cushion(
            [0.24, 0.21, 0.10],
            [0.45; 2],
            [8, 14],
            [e * 0.36, 0.13, -0.18],
            Coat::LimePaint,
        ));
        parts.push(boss(
            [0.115, 0.125, 0.08],
            [8, 12],
            [e * 0.34, 0.09, -0.26],
            Coat::Obsidian,
        ));
        let brow = [
            [e * 0.10, 0.30, -0.20, 0.055],
            [e * 0.34, 0.42, -0.22, 0.070],
            [e * 0.60, 0.34, -0.20, 0.060],
            [e * 0.66, 0.16, -0.18, 0.045],
            [e * 0.58, 0.08, -0.18, 0.03],
        ];
        parts.push(limb(&brow, [8, 3], Coat::RedPaint));
        parts.push(cushion(
            [0.13, 0.24, 0.12],
            [0.4; 2],
            [8, 14],
            [e * 0.70, -0.10, -0.10],
            Coat::OchrePaint,
        ));
        parts.push(cushion(
            [0.07, 0.12, 0.08],
            [0.6; 2],
            [8, 12],
            [e * 0.70, -0.10, -0.20],
            Coat::BluePaint,
        ));
    }
    parts.push(cushion(
        [0.46, 0.17, 0.09],
        [0.35; 2],
        [8, 16],
        [0.0, -0.36, -0.16],
        Coat::RedPaint,
    ));
    for i in 0..6 {
        let long = if i == 0 || i == 5 { 0.17 } else { 0.13 };
        let at = [-0.325 + 0.13 * i as f32, -0.30, -0.23];
        parts.push(slab([0.095, long, 0.09], at, Coat::Bone));
    }
    let nose = [
        [0.0, 0.10, -0.14, 0.13],
        [0.0, 0.02, -0.34, 0.125],
        [0.0, -0.12, -0.55, 0.115],
        [0.0, -0.10, -0.78, 0.10],
        [0.0, 0.08, -0.88, 0.085],
        [0.0, 0.22, -0.80, 0.065],
        [0.0, 0.22, -0.68, 0.04],
    ];
    parts.push(limb(&nose, [10, 4], Coat::Lime));
    parts.push(boss(
        [0.10, 0.10, 0.05],
        [6, 12],
        [0.0, 0.36, -0.19],
        Coat::OchrePaint,
    ));
    carried(parts, at, id_quat(), size)
}

/// The jaguar throne: a red cat spotted with jade, a head at either end,
/// its back the seat.
fn throne(at: [f32; 3], size: f32) -> Vec<Generator> {
    let red = |half, square: f32, mesh, at| cushion(half, [square; 2], mesh, at, Coat::Red);
    let mut parts = vec![firm(cushion(
        [0.86, 0.26, 0.34],
        [0.55, 0.35],
        [10, 18],
        [0.0, 0.62, 0.0],
        Coat::Red,
    ))];
    for e in [-1.0, 1.0] {
        parts.push(firm(red(
            [0.27, 0.25, 0.25],
            0.9,
            [10, 16],
            [e * 1.02, 0.80, 0.0],
        )));
        parts.push(cushion(
            [0.16, 0.12, 0.17],
            [0.8; 2],
            [8, 14],
            [e * 1.24, 0.72, 0.0],
            Coat::LimePaint,
        ));
        parts.push(boss(
            [0.05, 0.045, 0.06],
            [6, 10],
            [e * 1.39, 0.79, 0.0],
            Coat::Obsidian,
        ));
        parts.push(cushion(
            [0.13, 0.045, 0.13],
            [0.8; 2],
            [6, 12],
            [e * 1.29, 0.665, 0.0],
            Coat::Dark,
        ));
        for z in [-1.0, 1.0] {
            parts.push(red(
                [0.055, 0.09, 0.075],
                0.9,
                [8, 12],
                [e * 0.95, 1.06, z * 0.17],
            ));
            parts.push(boss(
                [0.045, 0.05, 0.04],
                [8, 12],
                [e * 1.20, 0.88, z * 0.12],
                Coat::Jade,
            ));
            parts.push(tooth(
                0.028,
                0.13,
                6,
                [e * 1.33, 0.64, z * 0.08],
                Coat::Bone,
            ));
            parts.push(red(
                [0.13, 0.32, 0.12],
                0.6,
                [8, 12],
                [e * 0.62, 0.32, z * 0.20],
            ));
            parts.push(red(
                [0.18, 0.075, 0.14],
                0.6,
                [6, 12],
                [e * 0.69, 0.08, z * 0.20],
            ));
            for [x, y] in [[0.18, 0.66], [0.42, 0.56], [0.62, 0.70], [0.36, 0.76]] {
                parts.push(boss(
                    [0.055, 0.05, 0.02],
                    [6, 10],
                    [e * x, y, z * 0.335],
                    Coat::Jade,
                ));
            }
        }
    }
    parts.push(firm(worn(
        [1.30, 0.09, 0.62],
        0.03,
        [0.0, 0.90, 0.0],
        Coat::OchrePaint,
    )));
    carried(parts, at, id_quat(), size)
}

/// The stair's side `e`: its cheek, the serpent that lies down it, and at
/// its head a fire and a standard.
fn stair_side(e: f32) -> Vec<Generator> {
    let mut parts = vec![firm(strut(
        [e * 3.42, -0.25, -10.75],
        [e * 3.42, 2.32, -7.05],
        0.36,
        4,
        Coat::Red.into(),
    ))];
    let path: Vec<[f32; 3]> = (0..9)
        .map(|i| {
            let t = i as f32 / 8.0;
            let sway = 0.13 * (t * TAU * 1.5).sin();
            [e * 3.42 + sway, 2.95 - 2.35 * t, -6.9 - 3.95 * t]
        })
        .collect();
    parts.extend(serpent(&path, [0.10, 0.30], 10, SERPENT, 1.25));
    let hearth = [e * 4.55, PODIUM - 0.02, -6.55];
    parts.extend(brazier(hearth, 1.25, Some(Lamp::Fire { over: 2.0 })));
    let seed = if e < 0.0 { 0x9A1A_CE01 } else { 0x9A1A_CE02 };
    parts.extend(blaze(hearth, 1.25, seed));
    parts.extend(standard(
        [e * 2.55, PODIUM - 0.02, -6.6],
        3.6,
        Coat::RedPaint,
    ));
    parts
}

/// The court: the throne on its round dais, and two braziers before the
/// back range.
fn court() -> Vec<Generator> {
    const DAIS: [f32; 3] = [0.0, PODIUM - 0.04, -1.6];
    let outline = [
        (0.0, 0.0),
        (2.35, 0.0),
        (2.35, 0.16),
        (2.2, 0.16),
        (2.2, 0.34),
        (0.0, 0.34),
    ];
    let mut parts = vec![
        firm(cut_round(&outline, 32, DAIS, Coat::Lime)),
        hoop([2.21, 0.05], [6, 36], [0.0, 2.60, DAIS[2]], Coat::RedPaint),
    ];
    parts.extend(throne([0.0, 2.70, DAIS[2]], 1.25));
    for x in [-3.9, 3.9] {
        parts.extend(brazier([x, PODIUM - 0.02, 2.1], 1.0, None));
    }
    parts
}

fn build_tree() -> Generator {
    // Under the podium, whose foot has leaned in a little where the footing
    // shows, and under its stair.
    let mut root = footing(LOT_X - 0.2, 17.6, [0.0, 1.6], 12.0);
    attach(&mut root, footing(7.0, 3.4, [0.0, -8.8], 12.0));
    // `ShapeU` closes its U toward low Z, so left alone the palace would
    // show its blank back to whoever approaches. The half turn brings the
    // court and its stair to the front, and maps the grammar, which starts
    // at its lot's corner, into negative space: hence +footprint/2.
    let mut range = Generator::from_kind(build_kind());
    range.transform.rotation = Fp4([0.0, 1.0, 0.0, 0.0]);
    range.transform.translation = Fp3([LOT_X / 2.0, 0.0, LOT_Z / 2.0]);
    attach(&mut root, range);

    let mut parts = Vec::new();
    for x in [-7.71, 7.71] {
        parts.extend(mask([x, FRIEZE, -6.32], 1.22));
    }
    parts.extend(mask([0.0, FRIEZE, 2.90], 1.22));
    for e in [-1.0, 1.0] {
        parts.extend(stair_side(e));
    }
    parts.extend(court());
    for part in parts {
        attach(&mut root, part);
    }
    root
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalogue::items::shape_grammar_test::assert_grammar_parses_and_derives;
    use crate::catalogue::items::util::plus;
    use symbios_shape::grammar::parse_statement;
    use symbios_shape::{Interpreter, Quat as SQuat, Scope, ShapeModel, Vec3 as SVec3};

    /// Derives the palace at `seed` through the statement path the runtime
    /// uses.
    fn derive_range(seed: u64) -> ShapeModel {
        let mut interp = Interpreter::new();
        for line in statements(include_str!("palace_range.cga")) {
            interp
                .add_statement(parse_statement(&line).expect("statement parses"))
                .expect("statement accepted");
        }
        interp.seed = seed;
        let lot = SVec3::new(LOT_X.into(), 0.0, LOT_Z.into());
        interp
            .derive(Scope::new(SVec3::ZERO, SQuat::IDENTITY, lot), "Lot")
            .expect("palace range derives")
    }

    fn count(model: &ShapeModel, mesh: &str) -> usize {
        model.terminals.iter().filter(|t| t.mesh_id == mesh).count()
    }

    /// Where the terminals of `mesh` reach on `axis`, over the whole model.
    fn reach(model: &ShapeModel, mesh: &str, axis: usize) -> [f64; 2] {
        model
            .terminals
            .iter()
            .filter(|t| t.mesh_id == mesh)
            .flat_map(|t| {
                [0.0, 1.0].into_iter().flat_map(move |x| {
                    [0.0, 1.0].into_iter().flat_map(move |y| {
                        [0.0, 1.0].into_iter().map(move |z| {
                            let corner = t.scope.size * SVec3::new(x, y, z);
                            (t.scope.position + t.scope.rotation * corner)[axis]
                        })
                    })
                })
            })
            .fold([f64::MAX, f64::MIN], |[low, high], at| {
                [low.min(at), high.max(at)]
            })
    }

    #[test]
    fn grammar_parses_and_derives() {
        assert_grammar_parses_and_derives(build_kind(), "palace_range");
    }

    /// The half turn puts the court and its stair on the approach side.
    /// Without it the item presents a blank back wall.
    #[test]
    fn the_court_is_turned_to_face_the_approach() {
        let palace = PalaceRange.build("");
        let range = &palace.children[1];
        assert!(matches!(range.kind, GeneratorKind::Shape { .. }));
        assert_eq!(range.transform.rotation.0, [0.0, 1.0, 0.0, 0.0]);
        let [x, _, z] = plus(
            palace.transform.translation.0,
            range.transform.translation.0,
        );
        assert_eq!([x, z], [LOT_X / 2.0, LOT_Z / 2.0]);
    }

    /// Every mesh the item says is solid or round is one the grammar draws,
    /// and every slot it paints has a material.
    #[test]
    fn its_lists_name_what_is_drawn() {
        let GeneratorKind::Shape {
            solid_meshes,
            round_meshes,
            materials,
            grammar_source,
            ..
        } = build_kind()
        else {
            panic!("the range is a grammar");
        };
        for mesh in solid_meshes.iter().chain(&round_meshes) {
            assert!(
                grammar_source.contains(&format!("I(\"{mesh}\")")),
                "nothing draws {mesh}"
            );
        }
        for slot in grammar_source.split("Mat(\"").skip(1) {
            let slot = slot.split('"').next().expect("a name");
            assert!(materials.contains_key(slot), "no material for {slot}");
        }
    }

    /// The walls stand on the podium's top, clear of its rim, and the steps
    /// reach back to it: the podium leans in as it rises, so neither may be
    /// measured from its sole.
    #[test]
    fn the_range_stands_inside_the_podium() {
        let model = derive_range(7);
        for axis in [0, 2] {
            let [low, high] = reach(&model, "Rim", axis);
            let [from, to] = reach(&model, "Wall", axis);
            assert!(
                from - low > 0.4 && high - to > 0.4,
                "axis {axis}: walls {from:.2}..{to:.2}, rim {low:.2}..{high:.2}"
            );
        }
        let [_, rim] = reach(&model, "Rim", 2);
        let [step, _] = reach(&model, "Step", 2);
        assert!(step < rim, "daylight behind the steps: {step:.2}, {rim:.2}");
    }

    /// The elevation is pierced, and carries its mouldings: "it derives" is
    /// not "it has doorways".
    #[test]
    fn the_range_is_pierced_and_moulded() {
        for seed in 0..8 {
            let model = derive_range(seed);
            for (mesh, least) in [
                ("Room", 12),
                ("Lintel", 12),
                ("Post", 24),
                ("Moulding", 40),
                ("Step", 8),
                ("Floor", 1),
                ("Deck", 3),
                ("Merlon", 30),
            ] {
                let drawn = count(&model, mesh);
                assert!(drawn >= least, "seed {seed}: {drawn} of {mesh}");
            }
        }
    }

    /// The frieze and the crown are each one decision for the whole palace,
    /// and across palaces each comes out in every one of its ways.
    #[test]
    fn a_palace_wears_one_frieze_and_one_crown() {
        let (mut round, mut square, mut combed, mut plain) = (0, 0, 0, 0);
        for seed in 0..12 {
            let model = derive_range(seed);
            let [bosses, colonnettes] = ["Boss", "Colonnette"].map(|m| count(&model, m));
            assert!(
                bosses == 0 || colonnettes == 0,
                "seed {seed}: {bosses} bosses beside {colonnettes} colonnettes"
            );
            assert!(bosses + colonnettes >= 20, "seed {seed}: a bare frieze");
            *(if bosses > 0 { &mut square } else { &mut round }) += 1;
            *(if count(&model, "Comb") > 0 {
                &mut combed
            } else {
                &mut plain
            }) += 1;
        }
        assert!(round > 0 && square > 0, "one frieze only");
        assert!(combed > 0 && plain > 0, "one crown only");
    }
}
