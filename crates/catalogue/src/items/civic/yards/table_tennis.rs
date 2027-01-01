//! Table tennis - the table of cast concrete with a net of steel sheet that
//! stands in every yard of the city, rain or snow (#2162). It is laid to the
//! game's own measure, 2.74 by 1.52 metres and 0.76 high.
//!
//! The corners are worn round and the lines rubbed thin. Two bats and a ball
//! lie where they were put down, and the next to play is on the line: a
//! snail, on its way to the net.

use std::f32::consts::FRAC_PI_2;

use crate::items::util::{assemble, battered, boss, firm, id_quat, quat_mul, quat_x, quat_y, worn};
use crate::pds::Generator;
use crate::{CatalogueEntry, Footprint, StructureRole};

use super::super::life;
use super::coats::{Coat, DARK, RED, STEEL, paint};
use super::kit::{Drawing, built, oval};

/// The table: its length, its width, its top, and how thick it is cast.
const LONG: f32 = 2.74;
const WIDE: f32 = 1.52;
const TOP: f32 = 0.76;
const THICK: f32 = 0.075;
/// The net's top over the table.
const NET: f32 = 0.1525;

/// The bats' wood, in the colour of the snail's house.
const HANDLE: Coat = paint([0.56, 0.27, 0.10]);
const WHITE: Coat = paint([0.83, 0.82, 0.77]);

pub struct YardTableTennis;

impl CatalogueEntry for YardTableTennis {
    fn slug(&self) -> &'static str {
        "yard_table_tennis"
    }
    fn name(&self) -> &'static str {
        "Concrete Table Tennis"
    }
    fn description(&self) -> &'static str {
        "The concrete table with its steel net, two bats and a ball left on it."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Yard
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 1.7,
            min_spawn_dist: 20.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The lines, a hair over the concrete.
fn lines() -> Drawing {
    let mut it = Drawing::new();
    let high = 0.004;
    let y = TOP;
    let in_from = 0.035;
    for z in [-1.0, 1.0] {
        let at = [0.0, y, z * (WIDE / 2.0 - in_from)];
        it.block(WHITE, [LONG - 2.0 * in_from, high, 0.020], at);
    }
    for x in [-1.0, 1.0] {
        let at = [x * (LONG / 2.0 - in_from), y, 0.0];
        it.block(WHITE, [0.020, high - 0.001, WIDE - 2.0 * in_from], at);
        // The middle line, which hands have rubbed away before the net.
        it.block(
            WHITE,
            [1.02, high, 0.010],
            [x * (LONG / 2.0 - in_from - 0.52), y, 0.0],
        );
    }
    it
}

/// The net: a punched sheet folded over at its top, on three feet.
fn net() -> Drawing {
    let mut it = Drawing::new();
    let half = WIDE / 2.0 + 0.045;
    it.block(
        Coat::Punched,
        [0.006, NET - 0.030, 2.0 * half],
        [0.0, TOP + 0.014 + (NET - 0.030) / 2.0, 0.0],
    );
    let y = TOP + NET - 0.012;
    it.cane(
        STEEL,
        &[
            [0.0, TOP - 0.055, -half, 0.011],
            [0.0, y - 0.030, -half, 0.011],
            [0.0, y, -half + 0.030, 0.011],
            [0.0, y, half - 0.030, 0.011],
            [0.0, y - 0.030, half, 0.011],
            [0.0, TOP - 0.055, half, 0.011],
        ],
    );
    for z in [-0.52, 0.0, 0.52] {
        it.block(STEEL, [0.100, 0.008, 0.050], [0.0, TOP + 0.003, z]);
        it.block(STEEL, [0.018, 0.070, 0.030], [0.0, TOP + 0.040, z]);
        for x in [-0.034, 0.034] {
            it.drum(STEEL, [0.0085, 0.010], [x, TOP + 0.011, z], id_quat(), 0.3);
        }
    }
    it
}

/// A bat lying on its face, its handle toward +Y of the drawing.
fn bat() -> Drawing {
    let mut it = Drawing::new();
    let mut face = oval([0.0, 0.0], [0.076, 0.080], 14);
    // Where the blade runs into the handle.
    for p in &mut face {
        if p[1] > 0.06 {
            p[0] *= 0.80;
            p[1] += 0.010;
        }
    }
    for (coat, z) in [
        (RED, -0.0052),
        (HANDLE, -0.0026),
        (HANDLE, 0.0),
        (DARK, 0.0026),
    ] {
        it.sheet(coat, &face, z);
    }
    it.block(HANDLE, [0.026, 0.110, 0.021], [0.0, 0.130, -0.001]);
    it.block(DARK, [0.0265, 0.008, 0.0215], [0.0, 0.178, -0.001]);
    it
}

fn build_tree() -> Generator {
    let slab_of =
        |size: [f32; 3], at: [f32; 3], edge: f32| firm(worn(size, edge, at, Coat::Concrete));
    // The slab, and the thickened middle it was cast with.
    let top = slab_of([LONG, THICK, WIDE], [0.0, TOP - THICK / 2.0, 0.0], 0.055);
    let mut all = vec![top];
    for side in [-1.0, 1.0] {
        let leg = battered(
            [0.30, TOP - THICK + 0.31, 1.02],
            [side * 0.80, -0.30, 0.0],
            [0.25, 0.12],
            0.04,
            Coat::Concrete,
        );
        all.push(firm(leg));
    }
    let flat = quat_x(-FRAC_PI_2);
    let mut drawn = Drawing::new();
    // The beam from leg to leg.
    drawn.block(Coat::Concrete, [1.50, 0.16, 0.20], [0.0, 0.52, 0.0]);
    drawn
        .set(&lines(), [0.0; 3], id_quat())
        .set(&net(), [0.0; 3], id_quat())
        .set(
            &bat(),
            [0.86, TOP + 0.011, -0.30],
            quat_mul(quat_y(-0.8), flat),
        )
        // The other lies on its black side.
        .set(
            &bat(),
            [-0.98, TOP + 0.012, 0.30],
            quat_mul(quat_y(2.1), quat_x(FRAC_PI_2)),
        );
    all.extend(built(Vec::new(), &drawn));
    all.push(boss([0.020; 3], [8, 12], [-0.72, TOP + 0.020, 0.06], WHITE));
    all.extend(life::snail(
        [0.44, TOP + 0.002, 0.004],
        FRAC_PI_2 + 0.12,
        0.095,
    ));
    assemble(all)
}
