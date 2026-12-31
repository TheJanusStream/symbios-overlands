//! Colonnade - an AncientClassical secondary. A stoa, where the town meets
//! in the shade: five Ionic columns on three steps, a lotus frieze, a tiled
//! roof with its row of painted leaves, and behind them a red wall with
//! garlands over a marble bench.

use std::f32::consts::{FRAC_PI_2, PI};

use crate::items::util::{attach, firm, footing, id_quat, nest, quat_y, slab, worn};
use crate::pds::Generator;
use crate::seeded::ThemeArchetype;
use crate::{CatalogueEntry, Footprint, StructureRole};

use super::coats::Coat;
use super::garden::{Amphora, dove, garland, laurel, pot, pot_top, wreath};
use super::order::{Entablature, Gable, Head, Order, steps};
use super::relief::{Band, Relief};
use crate::items::util::bind;

pub struct Colonnade;

impl CatalogueEntry for Colonnade {
    fn slug(&self) -> &'static str {
        "colonnade"
    }
    fn name(&self) -> &'static str {
        "Colonnade"
    }
    fn description(&self) -> &'static str {
        "Painted stoa: Ionic columns under a tiled roof, a bench along its garlanded red wall, laurels at its ends."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::AncientClassical]
    }
    fn prosperity_band(&self) -> crate::seeded::ProsperityBand {
        super::ANCIENT_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 6.0,
            min_spawn_dist: 30.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The floor.
const FLOOR: f32 = 0.90;
/// The columns' height, their line on Z, and the wall's face.
const TALL: f32 = 3.55;
const ROW: f32 = -1.02;
const WALL: f32 = 0.82;
/// The length between the outer columns' middles.
const LONG: f32 = 8.0;

/// The wall behind the columns: red over a dark foot, cream piers at its
/// ends, a garland and a wreath to every bay.
fn wall() -> Vec<Generator> {
    let mid = FLOOR + TALL / 2.0;
    let mut parts = vec![
        firm(slab(
            [LONG + 0.5, TALL + 0.04, 0.34],
            [0.0, mid, WALL + 0.17],
            Coat::RedWall,
        )),
        slab(
            [LONG, 0.10, 0.06],
            [0.0, FLOOR + 2.74, WALL - 0.01],
            Coat::Gold,
        ),
        slab(
            [LONG, 0.52, 0.05],
            [0.0, FLOOR + 0.26, WALL - 0.005],
            Coat::Black,
        ),
        slab(
            [LONG, 0.06, 0.07],
            [0.0, FLOOR + 0.55, WALL - 0.01],
            Coat::Ochre,
        ),
    ];
    for x in [-1.0, 1.0] {
        parts.push(firm(worn(
            [0.52, TALL + 0.03, 0.62],
            0.03,
            [x * (LONG / 2.0 + 0.10), mid, WALL + 0.17],
            Coat::Marble,
        )));
    }
    for i in 0..4 {
        let x = (i as f32 - 1.5) * LONG / 4.0;
        let y = FLOOR + 2.56;
        parts.extend(garland(
            [x - 0.80, y, WALL - 0.06],
            [x + 0.80, y, WALL - 0.06],
            0.38,
            0.075,
        ));
        if i % 2 == 0 {
            parts.extend(wreath([x, FLOOR + 1.62, WALL - 0.05], 0.24, id_quat()));
        }
        // Slim painted candelabra between the bays.
        if i > 0 {
            let x = x - LONG / 8.0;
            parts.push(slab(
                [0.07, 2.15, 0.05],
                [x, FLOOR + 1.62, WALL - 0.005],
                Coat::Ochre,
            ));
        }
    }
    // The street's side: four painted fields between flat piers.
    let back = WALL + 0.34;
    parts.push(slab(
        [LONG, 0.72, 0.05],
        [0.0, FLOOR + 0.36, back + 0.005],
        Coat::Black,
    ));
    parts.push(slab(
        [LONG, 0.07, 0.08],
        [0.0, FLOOR + 0.75, back + 0.005],
        Coat::Gold,
    ));
    let mut fields = Relief::new(1.0);
    for i in 0..4 {
        let x = (i as f32 - 1.5) * 1.94;
        for (wide, high, out, coat) in [
            (1.52, 1.92, 0.0, Coat::Cream),
            (1.42, 1.82, 0.012, [Coat::Ochre, Coat::Blue][i % 2]),
            (1.20, 1.60, 0.024, Coat::Cream),
            (1.16, 1.56, 0.036, [Coat::Ochre, Coat::Blue][i % 2]),
        ] {
            fields = fields.bar(coat, [x, 0.0, -out], [wide, high, 0.03], 0.0);
        }
        if i < 3 {
            fields = fields.bar(
                Coat::Cream,
                [x + 0.97, 0.15, -0.02],
                [0.24, 2.60, 0.10],
                0.0,
            );
        }
    }
    parts.push(fields.at([0.0, FLOOR + 1.86, back + 0.005], quat_y(PI)));
    for i in 0..4 {
        let x = (i as f32 - 1.5) * 1.94;
        parts.extend(wreath([x, FLOOR + 1.98, back + 0.09], 0.36, quat_y(PI)));
    }
    // The bench: a marble seat on four feet, blue cushions at one end.
    parts.push(firm(worn(
        [5.4, 0.10, 0.50],
        0.03,
        [0.0, FLOOR + 0.46, WALL - 0.36],
        Coat::Marble,
    )));
    for x in [-2.4, -0.8, 0.8, 2.4] {
        parts.push(firm(slab(
            [0.16, 0.44, 0.40],
            [x, FLOOR + 0.21, WALL - 0.36],
            Coat::Marble,
        )));
    }
    parts.push(crate::items::util::seat(
        [0.9, FLOOR + 0.51, WALL - 0.37],
        6,
    ));
    for (x, coat) in [(-2.05, Coat::Blue), (-1.35, Coat::Ochre)] {
        parts.push(crate::items::util::seat([x, FLOOR + 0.62, WALL - 0.37], 1));
        parts.push(crate::items::util::cushion(
            [0.30, 0.075, 0.23],
            [0.6, 0.4],
            [8, 14],
            [x, FLOOR + 0.57, WALL - 0.36],
            coat,
        ));
    }
    parts
}

fn build_tree() -> Generator {
    let mut tread = steps(
        [LONG + 1.75, 3.7],
        [0.0, 0.0, 0.0],
        3,
        [FLOOR / 3.0, 0.32],
        Coat::Marble,
    );
    let base = tread.remove(0);
    let mut parts = tread;
    parts.push(firm(slab(
        [LONG + 0.10, 0.05, 1.70],
        [0.0, FLOOR, -0.05],
        Coat::Lozenge(0.22),
    )));
    let order = Order {
        radius: 0.27,
        height: TALL,
        head: Head::Ionic,
        dressed: false,
    };
    let spots: Vec<[f32; 2]> = (0..5)
        .map(|i| [(i as f32 / 4.0 - 0.5) * LONG, ROW])
        .collect();
    parts.extend(order.stand(FLOOR, &spots, 0.0));
    parts.extend(wall());
    let beam = Entablature {
        plan: [LONG + 0.62, 2.52],
        at: [0.0, FLOOR + TALL - 0.01, (ROW + WALL + 0.34) / 2.0],
        height: 0.88,
        frieze: Band::Lotus(Coat::Cream, Coat::Blue),
        reach: 0.26,
    };
    parts.extend(beam.build());
    let [w, d] = beam.cornice();
    let roof = Gable {
        size: [d + 0.10, 0.92, w + 0.05],
        at: [0.0, beam.top() - 0.02, beam.at[2]],
        turn: FRAC_PI_2,
        field: Coat::Red,
        courses: 4,
        crown: 0.46,
    };
    parts.extend(roof.build());
    // Laurels in pots before the end columns, and a jar for whoever is
    // thirsty.
    for e in [-1.0, 1.0] {
        let at = [e * (LONG / 2.0 - 1.0), FLOOR - 0.01, 0.18];
        parts.extend(pot(0.26, at, Coat::Blue));
        let top = [at[0], at[1] + pot_top(0.26), at[2]];
        parts.extend(laurel(top, 1.35, 0.38, if e > 0.0 { 3 } else { 8 }));
    }
    let water = Amphora {
        foot: [3.72, FLOOR + 0.01, 0.42],
        radius: 0.22,
        height: 0.78,
    };
    parts.extend(water.of(Coat::Clay));
    parts.extend(dove([1.15, FLOOR / 3.0, -1.66], 0.9, Coat::Cream));
    let mut stoa = nest(base, bind(parts));
    attach(&mut stoa, footing(LONG + 1.6, 3.5, [0.0, 0.0], 6.0));
    stoa
}
