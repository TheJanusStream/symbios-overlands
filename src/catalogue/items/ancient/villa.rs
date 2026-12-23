//! Roman villa - the affluent residence of the AncientClassical kit, and
//! what a rich settlement may gather round. A temple's porch before a long
//! house of red and cream walls; behind it two tiled wings hold a court
//! with a pool between hedges and cypresses, a bronze sun god at its head
//! and a row of columns at its open end.
//!
//! Beside it lives [`build_kind`], a villa in one shape grammar: the World
//! Editor's default Shape (`default_shape_kind` in `crate::ui::room::widgets`)
//! since before the catalogue existed. The entry is not built of it.

use std::collections::HashMap;
use std::f32::consts::{FRAC_PI_2, PI};

use crate::catalogue::items::fx::light::Lamp;
use crate::catalogue::items::util::{
    attach, firm, footing, id_quat, nest, plus, quat_mul, quat_x, quat_y, slab, tipped, turned,
    worn,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::{Fp3, Generator, GeneratorKind};
use crate::seeded_defaults::{ProsperityBand, ProsperityTier, ThemeArchetype};

use super::coats::Coat;
use super::figures::bronze_god;
use super::fx;
use super::garden::{dove, garland, laurel, poppies, pot, pot_top, potted_cypress, tripod, wreath};
use super::house::{LEFT, RIGHT, door, window};
use super::order::{Entablature, Gable, Head, Order, palmette, roof, steps};
use super::relief::{Band, Relief, cover_tiles};
use crate::catalogue::items::util::bind_walls;

pub struct Villa;

impl CatalogueEntry for Villa {
    fn slug(&self) -> &'static str {
        "villa"
    }
    fn name(&self) -> &'static str {
        "Roman Villa"
    }
    fn description(&self) -> &'static str {
        "Villa of red and cream walls: a painted temple porch, tiled wings, a pool and cypresses in the court behind."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    /// Leads a settlement of its theme as its landmark (#1783).
    fn leads(&self) -> bool {
        true
    }
    /// An affluent residence - the prosperous end of the kit.
    fn prosperity_band(&self) -> ProsperityBand {
        ProsperityBand::only(ProsperityTier::Rich)
    }

    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::AncientClassical]
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 13.5,
            min_spawn_dist: 45.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The floor.
const FLOOR: f32 = 0.60;
/// The front of the long house, its back, and half its length.
const FACE: f32 = -4.75;
const BACK: f32 = -0.20;
const HALF: f32 = 9.55;
/// The tops of its walls and of the wings'.
const EAVES: f32 = 4.45;
const LOW: f32 = 3.85;
/// The wings: their inner face, and their end.
const COURT: f32 = 5.15;
const END: f32 = 7.75;

/// The porch: four Corinthian columns, red at the foot, under a blue gable
/// with a gold wreath; the great door behind.
fn porch() -> Vec<Generator> {
    let row = -7.25;
    let order = Order {
        radius: 0.30,
        height: 4.30,
        head: Head::Corinthian,
        dressed: true,
    };
    let mut parts = order.stand(
        FLOOR,
        &[[-3.35, row], [-1.35, row], [1.35, row], [3.35, row]],
        0.0,
    );
    let beam = Entablature {
        plan: [7.35, 2.95],
        at: [0.0, FLOOR + 4.29, -6.13],
        height: 0.92,
        frieze: Band::Lotus(Coat::Cream, Coat::Blue),
        reach: 0.27,
    };
    parts.extend(beam.build());
    parts.extend(
        Gable {
            size: [8.10, 1.55, 3.70],
            at: [0.0, beam.top() - 0.02, -6.05],
            turn: 0.0,
            field: Coat::Blue,
            courses: 6,
            crown: 0.62,
        }
        .build(),
    );
    let field = -6.05 - 1.85 + 0.20;
    parts.extend(wreath([0.0, beam.top() + 0.62, field], 0.36, id_quat()));
    let mut leaves = Relief::new(1.0);
    for e in [-1.0, 1.0] {
        for i in 0..6 {
            leaves = leaves.oval(
                [Coat::Gold, Coat::Cream][i % 2],
                [
                    e * (0.70 + 0.27 * i as f32),
                    0.40 - 0.045 * i as f32,
                    0.012 * (i % 2) as f32,
                ],
                [0.075, 0.24 - 0.022 * i as f32],
                0.09,
                e * [0.7, 1.9][i % 2],
            );
        }
    }
    parts.push(leaves.at([0.0, beam.top() + 0.08, field], id_quat()));
    parts.push(firm(slab(
        [6.6, 0.04, 2.3],
        [0.0, FLOOR + 0.004, -6.0],
        Coat::Lozenge(0.26),
    )));
    parts.extend(door(
        [1.60, 2.75],
        [0.0, FLOOR, FACE - 0.06],
        0.0,
        [Coat::Verdigris, Coat::Cream],
    ));
    for x in [-2.35, 2.35] {
        parts.extend(garland(
            [x - 0.72, FLOOR + 3.35, FACE - 0.08],
            [x + 0.72, FLOOR + 3.35, FACE - 0.08],
            0.36,
            0.075,
        ));
        parts.push(painted([1.10, 1.55]).at([x, FLOOR + 1.85, FACE - 0.045], id_quat()));
    }
    parts
}

/// A painted field in a gold line: blue, a white bird on a branch in it.
fn painted([wide, high]: [f32; 2]) -> Relief {
    Relief::new(1.0)
        .bar(Coat::Gold, [0.0; 3], [wide + 0.10, high + 0.10, 0.05], 0.0)
        .bar(Coat::Blue, [0.0, 0.0, -0.012], [wide, high, 0.05], 0.0)
        .oval(Coat::Cream, [0.0, 0.10, -0.024], [0.21, 0.13], 0.05, -0.15)
        .oval(Coat::Cream, [0.20, 0.25, -0.026], [0.08, 0.08], 0.05, 0.0)
        .oval(Coat::Ochre, [0.29, 0.25, -0.024], [0.045, 0.024], 0.05, 0.0)
        .oval(Coat::Cream, [-0.25, 0.02, -0.027], [0.06, 0.17], 0.05, 1.1)
        .bar(
            Coat::Ochre,
            [0.0, -0.10, -0.019],
            [wide * 0.72, 0.035, 0.05],
            0.12,
        )
        .oval(
            Coat::Laurel,
            [-0.22, -0.22, -0.022],
            [0.045, 0.12],
            0.05,
            0.6,
        )
        .oval(
            Coat::Laurel,
            [0.10, -0.20, -0.022],
            [0.045, 0.12],
            0.05,
            -0.5,
        )
        .oval(Coat::Red, [0.28, -0.24, -0.022], [0.06, 0.06], 0.05, 0.0)
}

/// Plastered walls of a box: cream over a red foot with a gold line, a
/// cornice under the eaves.
///
/// `low` sinks its lines a little below those of a wall it runs into.
fn walls(plan: [f32; 2], mid: [f32; 2], top: f32, low: f32) -> Vec<Generator> {
    let [w, d] = plan;
    let [x, z] = mid;
    let belt = |y: f32, high: f32, out: f32, coat: Coat| {
        slab([w + 2.0 * out, high, d + 2.0 * out], [x, y, z], coat)
    };
    vec![
        firm(belt(
            (top + FLOOR) / 2.0 - 0.05,
            top - FLOOR + 0.1,
            0.0,
            Coat::CreamWall,
        )),
        firm(belt(FLOOR + 0.52 - low, 1.12, 0.03, Coat::RedWall)),
        belt(FLOOR + 1.10 - low, 0.07, 0.055, Coat::Gold),
        belt(FLOOR + 0.12 - low, 0.30, 0.055, Coat::Black),
        belt(top - 0.36, 0.26, 0.03, Coat::Blue),
        belt(top - 0.20, 0.07, 0.07, Coat::Gold),
        firm(belt(top - 0.06, 0.22, 0.14, Coat::Marble)),
    ]
}

/// The long house, a roof along it for the `roofs`, windows and piers on its front.
fn house(roofs: &mut Vec<Generator>) -> Vec<Generator> {
    let deep = BACK - FACE;
    let mid = (BACK + FACE) / 2.0;
    let mut parts = walls([2.0 * HALF, deep], [0.0, mid], EAVES, 0.0);
    roofs.extend(
        Gable {
            size: [deep + 0.85, 1.42, 2.0 * HALF + 0.75],
            at: [0.0, EAVES + 0.02, mid],
            turn: FRAC_PI_2,
            field: Coat::Ochre,
            courses: 5,
            crown: 0.44,
        }
        .parts(),
    );
    let mut piers = Vec::new();
    for e in [-1.0, 1.0] {
        for x in [4.25, 6.90, HALF - 0.17] {
            piers.push([e * x, 0.0, FACE - 0.01]);
        }
    }
    let high = EAVES - FLOOR;
    let pier = Relief::new(1.0)
        .bar(
            Coat::Cream,
            [0.0, FLOOR + high / 2.0 - 0.06, 0.0],
            [0.36, high - 0.1, 0.22],
            0.0,
        )
        .bar(
            Coat::Gold,
            [0.0, EAVES - 0.62, 0.0],
            [0.46, 0.14, 0.32],
            0.0,
        )
        .bar(
            Coat::Cream,
            [0.0, FLOOR + 0.16, 0.0],
            [0.46, 0.34, 0.32],
            0.0,
        );
    parts.push(pier.each(&piers, id_quat()));
    for x in [-8.12, -5.58, 5.58, 8.12] {
        parts.push(window(
            [0.96, 1.36],
            [x, FLOOR + 2.10, FACE - 0.01],
            0.0,
            [Coat::Cream, Coat::Bronze],
        ));
        parts.extend(garland(
            [x - 0.78, EAVES - 0.66, FACE - 0.09],
            [x + 0.78, EAVES - 0.66, FACE - 0.09],
            0.24,
            0.055,
        ));
    }
    for (x, turn) in [(-HALF, LEFT), (HALF, RIGHT)] {
        parts.push(window(
            [0.96, 1.36],
            [x + 0.01 * x.signum(), FLOOR + 2.10, mid],
            turn,
            [Coat::Cream, Coat::Bronze],
        ));
    }
    parts
}

/// The two wings, and the tiled walk along each of them on the court.
fn wings(roofs: &mut Vec<Generator>) -> Vec<Generator> {
    let mut parts = Vec::new();
    let long = END - BACK + 0.2;
    let mid = (END + BACK) / 2.0 - 0.1;
    // A hand back from the long house's ends, so that no two walls share a
    // face.
    let outer = HALF - 0.05;
    let wide = outer - COURT;
    for e in [-1.0, 1.0] {
        let x = e * (outer + COURT) / 2.0;
        parts.extend(walls([wide, long], [x, mid], LOW, 0.015));
        roofs.extend(
            Gable {
                size: [wide + 0.75, 1.10, long + 0.45],
                at: [x, LOW + 0.02, mid + 0.10],
                turn: 0.0,
                field: Coat::Red,
                courses: 4,
                crown: 0.36,
            }
            .parts(),
        );
        for z in [1.7, 5.4] {
            parts.push(window(
                [0.90, 1.20],
                [e * (outer + 0.01), FLOOR + 1.95, z],
                if e > 0.0 { RIGHT } else { LEFT },
                [Coat::Cream, Coat::Bronze],
            ));
        }
        parts.push(window(
            [0.90, 1.20],
            [x, FLOOR + 1.95, END + 0.01],
            PI,
            [Coat::Cream, Coat::Bronze],
        ));
        // The court's side: a door between two pictures.
        let inward = if e > 0.0 { LEFT } else { RIGHT };
        parts.extend(door(
            [0.95, 2.05],
            [e * (COURT - 0.05), FLOOR, 3.60],
            inward,
            [Coat::Blue, Coat::Cream],
        ));
        for z in [1.45, 5.75] {
            parts.push(
                painted([0.95, 1.25]).at([e * (COURT - 0.02), FLOOR + 1.95, z], quat_y(inward)),
            );
        }
        // The walk's roof leans on the wing.
        let slope = 0.24_f32;
        let run = 1.62;
        let eave = [e * (COURT - run * slope.cos()), FLOOR + 2.72, 3.55];
        let facing = quat_mul(quat_y(inward), quat_x(-slope));
        let length = 7.0;
        parts.push(tipped(
            slab(
                [length, 0.09, run],
                plus(eave, turned(facing, [0.0, 0.0, run / 2.0])),
                Coat::Tiles,
            ),
            facing,
        ));
        parts.push(cover_tiles(
            [length - 0.04, 0.055, run],
            0.42,
            3,
            plus(eave, [0.0, 0.05, 0.0]),
            facing,
        ));
        parts.push(Band::Antefixes.run(
            [length, 0.26, 0.08],
            plus(eave, [-e * 0.02, 0.10, 0.0]),
            quat_y(inward),
        ));
    }
    parts
}

/// The court: columns along the walks and across the open end, the pool,
/// hedges, cypresses, the sun god.
fn court() -> Vec<Generator> {
    let order = Order {
        radius: 0.19,
        height: 2.52,
        head: Head::Doric,
        dressed: true,
    };
    let mut parts = order.stand(
        FLOOR,
        &[
            [-3.72, 1.10],
            [-3.72, 3.55],
            [-3.72, 6.00],
            [3.72, 1.10],
            [3.72, 3.55],
            [3.72, 6.00],
        ],
        0.0,
    );
    for e in [-1.0, 1.0] {
        parts.push(firm(slab(
            [0.40, 0.22, 7.0],
            [e * 3.72, FLOOR + 2.58, 3.55],
            Coat::Marble,
        )));
        parts.push(slab(
            [0.45, 0.06, 6.96],
            [e * 3.72, FLOOR + 2.54, 3.55],
            Coat::Red,
        ));
    }
    let tall = Order {
        radius: 0.24,
        height: 3.10,
        head: Head::Ionic,
        dressed: true,
    };
    let row = END - 0.35;
    parts.extend(tall.stand(
        FLOOR,
        &[[-4.55, row], [-1.55, row], [1.55, row], [4.55, row]],
        0.0,
    ));
    let beam = Entablature {
        plan: [9.75, 0.62],
        at: [0.0, FLOOR + 3.09, row],
        height: 0.72,
        frieze: Band::Lotus(Coat::Cream, Coat::Blue),
        reach: 0.17,
    };
    parts.extend(beam.build());
    let crests: Vec<[f32; 3]> = [-4.55, -1.55, 1.55, 4.55]
        .map(|x| [x, beam.top() - 0.02, row])
        .to_vec();
    parts.push(palmette(0.52).each(&crests, id_quat()));
    for x in [-3.05, 0.0, 3.05] {
        parts.extend(garland(
            [x - 1.15, FLOOR + 2.98, row],
            [x + 1.15, FLOOR + 2.98, row],
            0.30,
            0.060,
        ));
    }
    // The pool between its hedges.
    let [z, half, long] = [3.75, 0.95, 2.25];
    let brim = FLOOR + 0.42;
    for (size, at) in [
        ([2.0 * half, 0.26], [0.0, z - long + 0.13]),
        ([2.0 * half, 0.26], [0.0, z + long - 0.13]),
        ([0.26, 2.0 * long - 0.5], [-half + 0.13, z]),
        ([0.26, 2.0 * long - 0.5], [half - 0.13, z]),
    ] {
        let low = if size[0] < 0.5 { 0.012 } else { 0.0 };
        parts.push(firm(worn(
            [size[0], 0.52, size[1] + 2.0 * low],
            0.025,
            [at[0], brim - 0.26 - low, at[1]],
            Coat::Marble,
        )));
    }
    parts.push(slab(
        [2.0 * half - 0.4, 0.10, 2.0 * long - 0.4],
        [0.0, brim - 0.12, z],
        Coat::Water,
    ));
    parts.push(Band::Eggs(Coat::Gold, Coat::Blue).round_box(
        [2.0 * half, 2.0 * long],
        [0.20, 0.06],
        0.015,
        [0.0, FLOOR + 0.20, z],
    ));
    for e in [-1.0, 1.0] {
        for z in [2.05, 5.35] {
            parts.push(firm(worn(
                [0.62, 0.62, 1.95],
                0.12,
                [e * 2.0, FLOOR + 0.26, z],
                Coat::Laurel,
            )));
            parts.push(poppies(
                [e * 2.65, FLOOR, z + 0.55],
                7,
                0.44,
                if e > 0.0 { 5 } else { 9 },
            ));
        }
        parts.extend(potted_cypress(
            [e * 1.95, FLOOR - 0.01, 3.70],
            0.27,
            3.3,
            if e > 0.0 { 3 } else { 6 },
        ));
    }
    // The god at the pool's head, where the axis of the house ends.
    parts.push(firm(worn(
        [0.90, 0.85, 0.80],
        0.03,
        [0.0, FLOOR + 0.40, 0.85],
        Coat::Marble,
    )));
    parts.push(slab(
        [0.96, 0.06, 0.86],
        [0.0, FLOOR + 0.72, 0.85],
        Coat::Gold,
    ));
    let god = bronze_god([0.0; 3], 1.05, Coat::Bronze);
    parts.extend(crate::catalogue::items::util::carried(
        god,
        [0.0, FLOOR + 0.81, 0.85],
        quat_y(PI),
        1.0,
    ));
    parts.extend(dove([0.72, brim, 5.95], 2.2, Coat::Cream));
    parts
}

fn build_tree() -> Generator {
    let mut treads = steps([20.9, 16.9], [0.0; 3], 2, [FLOOR / 2.0, 0.40], Coat::Paving);
    let base = treads.remove(0);
    let mut parts = treads;
    parts.extend(porch());
    let mut roofs = Vec::new();
    parts.extend(house(&mut roofs));
    parts.extend(wings(&mut roofs));
    parts.push(roof(roofs));
    parts.extend(court());
    // Laurels under the front windows, fires at the steps.
    for (i, x) in [-6.90, 6.90].into_iter().enumerate() {
        let at = [x, FLOOR - 0.01, -5.75];
        parts.extend(pot(0.36, at, Coat::Blue));
        parts.extend(laurel(
            plus(at, [0.0, pot_top(0.36), 0.0]),
            1.95,
            0.56,
            i + 2,
        ));
    }
    for (i, x) in [-9.15, 9.15].into_iter().enumerate() {
        parts.extend(potted_cypress([x, FLOOR - 0.01, -5.95], 0.34, 4.3, i + 4));
    }
    let mut fires = Vec::new();
    for e in [-1.0, 1.0] {
        let foot = [e * 4.75, FLOOR - 0.01, -7.05];
        parts.extend(tripod(foot, 1.22, Some(Lamp::Flame { over: 1.4 })));
        fires.push([foot[0], foot[1] + 1.18, foot[2]]);
    }
    let mut villa = nest(base, bind_walls(parts));
    attach(&mut villa, footing(20.7, 16.7, [0.0, 0.0], 13.5));
    for (i, fire) in fires.into_iter().enumerate() {
        attach(&mut villa, fx::brazier_flame(fire, 0x511A + i as u64));
    }
    villa
}

/// A villa in one grammar: the World Editor's starting Shape grammar
/// (#1721). [`Villa`] itself is built of parts.
pub(crate) fn build_kind() -> GeneratorKind {
    let mut materials = HashMap::new();

    for (slot, coat) in [
        ("Marble", Coat::Marble),
        ("Sandstone", Coat::Stone),
        ("Travertine", Coat::Paving),
        ("Tile", Coat::Tiles),
        // The wall behind the columns, and the planted court.
        ("Shade", Coat::RedWall),
        ("Garden", Coat::Laurel),
    ] {
        materials.insert(slot.to_string(), coat.into());
    }

    // A Roman domus rendered in pure box-and-roof grammar. Footprint is
    // 20 (X) × 16 (Z); the front face is −Z. The pedimented porch is made
    // deeper (Z) than wide (X) so its `Roof(Gable)` ridges along Z and the
    // tympanum triangle faces the front (see interpreter `sx >= sz`).
    let grammar_source = [
        // ── 1. Massing: temple-front + flanking wings, rear peristyle garden ──
        "Lot --> Split(Z) { 9: HouseRange | 7: GardenRange }",
        "HouseRange --> Split(X) { 7: HouseWing | 6: CentralBlock | 7: HouseWing }",
        "CentralBlock --> Split(Z) { 7: FrontPorch | 2: HallLink }",
        // ── 2. Flanking wings - colonnade walls under a hipped tile roof ──
        "HouseWing --> Extrude(5.5) Split(Y) { 0.5: Stylobate | ~1: Colonnade | 0.6: Entablature | 1.6: HipRoof }",
        "HallLink --> Extrude(5.0) Split(Y) { 0.5: Stylobate | ~1: Colonnade | 0.6: Entablature | 1.2: HipRoof }",
        // ── 3. Temple front - a taller colonnade carrying a pediment ──
        "FrontPorch --> Extrude(7.0) Split(Y) { 0.5: Stylobate | ~1: Colonnade | 0.6: Architrave | 1.7: Pediment }",
        "Pediment --> Roof(Gable, 32, 0.4) { Slope: TileSlope | GableEnd: PedimentField }",
        "PedimentField --> Mat(\"Marble\") I(\"Tympanum\")",
        "Architrave --> Mat(\"Marble\") I(\"Architrave\")",
        // ── 4. Shared colonnade facade - entasis piers, shadowed bays ──
        "Colonnade --> Comp(Faces) { Side: ColonnadeFace }",
        "ColonnadeFace --> Repeat(X, 1.6) { ColumnBay }",
        "ColumnBay --> Split(X) { 0.5: Column | ~1: Intercolumniation }",
        // Depth matches the 0.5 bay slot so the turned shaft is circular
        // in plan rather than an oval; `Taper` then reads as entasis.
        "Column --> Extrude(0.5) Taper(0.12) Mat(\"Marble\") I(\"Column\")",
        "Intercolumniation --> Extrude(0.05) Mat(\"Shade\") I(\"Bay\")",
        // ── 5. Bases, cornices, tile roofs ──
        "Stylobate --> Mat(\"Sandstone\") I(\"Stylobate\")",
        "Entablature --> Mat(\"Marble\") I(\"Entablature\")",
        "HipRoof --> Roof(Hip, 22, 0.4) { Slope: TileSlope | All: TileSlope }",
        "TileSlope --> Mat(\"Tile\") I(\"Tile\")",
        // ── 6. Rear peristyle garden - low walks around a planted court ──
        "GardenRange --> Split(Z) { ~1: CourtBody | 3: RearPortico }",
        "CourtBody --> Split(X) { 3.5: GardenWalk | ~1: GardenCourt | 3.5: GardenWalk }",
        "GardenWalk --> Extrude(3.2) Split(Y) { 0.4: GardenBase | ~1: Colonnade | 0.5: Entablature }",
        "RearPortico --> Extrude(3.5) Split(Y) { 0.4: GardenBase | ~1: Colonnade | 0.6: Entablature }",
        "GardenBase --> Mat(\"Travertine\") I(\"GardenBase\")",
        "GardenCourt --> Extrude(0.3) Mat(\"Garden\") I(\"Garden\")",
    ]
    .join("\n");

    GeneratorKind::Shape {
        grammar_source,
        root_rule: "Lot".to_string(),
        footprint: Fp3([20.0, 0.0, 16.0]),
        seed: 99,
        materials,
        // The colonnade's shafts are turned; the entablature, architrave
        // and tympanum share the same marble but stay flat.
        round_meshes: vec!["Column".to_string()],
        solid_meshes: [
            "Stylobate",
            "Column",
            "Bay",
            "Entablature",
            "Architrave",
            "Tympanum",
            "Tile",
            "GardenBase",
            "Garden",
        ]
        .map(String::from)
        .to_vec(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Walks every line of the editor's grammar through the shared harness -
    /// the same `parse_statement` / `add_statement` path the runtime uses -
    /// then derives it and checks every `Mat("...")` slot resolves.
    #[test]
    fn the_editors_grammar_parses_and_derives() {
        crate::catalogue::items::shape_grammar_test::assert_grammar_parses_and_derives(
            build_kind(),
            "villa",
        );
    }
}
