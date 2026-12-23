//! Mead hall - the Nordic landmark. A long house that bows out like a ship:
//! its ridge rises to the middle as a keel does, raking posts prop its eaves
//! from outside, shields hang between them. Before the door a carved porch
//! between two fires; beasts rear from both ends of the ridge and cross over
//! every gable, and the hearths' smoke goes up through the louvre.

use std::f32::consts::{FRAC_PI_2, PI};

use crate::catalogue::items::fx::light::Lamp;
use crate::catalogue::items::util::{
    attach, carried, cushion, drum, firm, footing, id_quat, nest, quat_y, slab, thrown, turning,
    windblown, worn,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::arms::{fire_bowl, shields_of, torch};
use super::beasts::{DARK, HONEYED};
use super::carving::{Carving, joined};
use super::coats::Coat;
use super::fx;
use super::hall::{Dress, Hall, door, windows};
use super::roofs::{Gable, beam, gilt_vane, louvre, pennant, pole};

pub struct MeadHall;

impl CatalogueEntry for MeadHall {
    fn slug(&self) -> &'static str {
        "mead_hall"
    }
    fn name(&self) -> &'static str {
        "Mead Hall"
    }
    fn description(&self) -> &'static str {
        "Bow-walled hall under a keel-curved scale roof, beasts on its ridge, shields and fires at its carved porch."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Landmark
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Nordic]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::NORDIC_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 16.0,
            min_spawn_dist: 55.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

const HALL: Hall = Hall {
    long: 17.6,
    end: 2.55,
    bow: 1.15,
    foot: 0.60,
    wall: 2.85,
    steep: 1.42,
    eave: 0.80,
    past: 0.75,
};
/// The porch's front, half its width, and its ridge.
const PORCH: f32 = -6.35;
const PORCH_HALF: f32 = 1.62;
const PORCH_EAVES: f32 = 3.35;
const PORCH_RIDGE: f32 = 6.20;

/// The hall's own walls, roof and beasts.
fn hall() -> Vec<Generator> {
    let roof = HALL.roof(8, 0.095, Coat::Scales);
    let mut parts = HALL.walls(Coat::Pine(0.24), Coat::Knots);
    parts.extend(HALL.posts(
        &[-8.0, -6.45, -4.9, -3.35, 3.35, 4.9, 6.45, 8.0],
        0.155,
        Some(1.30),
        Coat::Tarred,
    ));
    parts.extend(roof.slopes());
    parts.push(roof.beam(0.17, 0.75, 0.55, Coat::DarkKnots));
    parts.extend(roof.finials(0.75, 0.55, 1.50, DARK));
    for e in [-1.0, 1.0] {
        parts.push(roof.wall(e, 0.72, 0.16, Coat::TarStaves(0.24)));
        parts.extend(roof.barge(e, 0.44, 0.10, Coat::Red, &[Coat::DarkKnots], None));
        // A tie beam across the gable, a window over it, and one below.
        let x = e * (HALL.long / 2.0 + 0.04);
        parts.push(slab(
            [0.26, 0.40, 2.0 * HALL.end - 0.11],
            [x, HALL.foot + HALL.wall - 0.08, 0.0],
            Coat::DarkKnots,
        ));
    }
    // Between the posts: shields, and in every other bay a window.
    let mut spots = Vec::new();
    let mut lights = Vec::new();
    for e in [-1.0, 1.0] {
        for (i, x) in [-7.22_f32, -5.67, -4.12, 4.12, 5.67, 7.22]
            .into_iter()
            .enumerate()
        {
            let slope = (HALL.out(x + 0.1) - HALL.out(x - 0.1)) / 0.2;
            let yaw = if e < 0.0 {
                slope.atan()
            } else {
                PI - slope.atan()
            };
            let z = e * (HALL.out(x) + 0.02);
            if i % 3 == 1 {
                lights.push(([x, HALL.foot + 1.35, z], yaw));
            } else {
                spots.push(([x, HALL.foot + 1.50, z + e * 0.09], quat_y(yaw)));
            }
        }
    }
    // The back has no porch: three more, over a bench.
    for x in [-1.9, 0.0, 1.9] {
        spots.push(([x, HALL.foot + 1.65, HALL.out(x) + 0.11], quat_y(PI)));
    }
    // Each hangs on a peg in the wall, clear of the carved plate.
    for &([x, y, z], _) in &spots {
        parts.push(slab(
            [0.06, 0.06, 0.20],
            [x, y, z - 0.06 * z.signum()],
            Coat::Tarred,
        ));
    }
    parts.extend(shields_of(4, 0.50, &spots, 0));
    parts.push(windows(&lights, [0.62, 0.62], Coat::Chalk, None));
    let gables = |up: f32, out: f32| {
        [-1.0, 1.0].map(|e| {
            let face = e * (HALL.long / 2.0 + out);
            ([face, HALL.foot + up, 0.0], -e * FRAC_PI_2)
        })
    };
    parts.push(windows(
        &gables(1.45, 0.07),
        [0.95, 0.80],
        Coat::Chalk,
        Some(Coat::Blue),
    ));
    parts.push(windows(
        &gables(HALL.wall + 1.15, 0.14),
        [0.55, 0.62],
        Coat::Chalk,
        None,
    ));
    let top = roof.ridge[1] + roof.lift(-3.1);
    parts.extend(louvre(
        [-3.1, top - 0.30, 0.0],
        [1.9, 0.85, 1.15],
        Coat::HoneyScales,
    ));
    parts.extend(gilt_vane([0.0, roof.ridge[1] + roof.keel, 0.0], 1.85, 1.05));
    parts
}

/// The porch: four carved posts, a steep gable of its own, a braid up
/// everything one meets, and the door behind.
fn porch() -> Vec<Generator> {
    let wall = -HALL.out(0.0);
    let deep = wall - PORCH;
    let mid = (wall + PORCH) / 2.0;
    let mut parts = Vec::new();
    for e in [-1.0, 1.0] {
        let x = e * PORCH_HALF;
        parts.push(firm(slab(
            [0.40, PORCH_EAVES - 0.75, 0.40],
            [x, (PORCH_EAVES + 0.05) / 2.0, PORCH + 0.05],
            Coat::DarkKnots,
        )));
        parts.push(firm(worn(
            [0.62, 0.30, 0.62],
            0.05,
            [x, 0.72, PORCH + 0.05],
            Coat::Granite,
        )));
        let capital = [
            (0.0, 0.0),
            (0.24, 0.0),
            (0.33, 0.12),
            (0.33, 0.20),
            (0.24, 0.30),
            (0.0, 0.30),
        ];
        parts.push(thrown(
            &capital,
            16,
            [x, PORCH_EAVES - 0.76, PORCH + 0.05],
            Coat::Yellow,
        ));
        // Low side walls one sees over.
        parts.push(firm(slab(
            [0.14, 1.05, deep - 0.3],
            [x, HALL.foot + 0.50, mid + 0.05],
            Coat::Staves(0.2),
        )));
        parts.push(slab(
            [0.24, 0.13, deep - 0.2],
            [x, HALL.foot + 1.06, mid + 0.05],
            Coat::Red,
        ));
        parts.push(slab(
            [0.30, 0.34, deep + 0.5],
            [x, PORCH_EAVES - 0.32, mid - 0.15],
            Coat::Knots,
        ));
        parts.push(beam(
            [x, PORCH_EAVES - 1.05, PORCH + 0.03],
            [x - e * 0.95, PORCH_EAVES + 0.02, PORCH + 0.03],
            [0.20, 0.18],
            [0.0, 0.0, -1.0],
            Coat::Red,
        ));
        parts.extend(torch([x, 2.35, PORCH - 0.16], id_quat(), 2.2));
    }
    // The tie beam, a strip of knots let into it.
    parts.push(slab(
        [2.0 * PORCH_HALF - 0.14, 0.44, 0.37],
        [0.0, PORCH_EAVES, PORCH + 0.02],
        Coat::Red,
    ));
    parts.push(slab(
        [2.0 * PORCH_HALF - 0.30, 0.25, 0.06],
        [0.0, PORCH_EAVES, PORCH - 0.175],
        Coat::DarkKnots,
    ));
    let rise = PORCH_RIDGE - PORCH_EAVES;
    let roof = Gable {
        ridge: [-(PORCH - 0.6 - 1.2) / 2.0, PORCH_RIDGE, 0.0],
        long: -PORCH + 0.6 - 1.2,
        run: PORCH_HALF + 0.55,
        fall: (PORCH_HALF + 0.55) * rise / PORCH_HALF,
        keel: 0.0,
        courses: 5,
        thick: 0.085,
        kick: 0.14,
        coat: Coat::HoneyScales,
    };
    let mut over = roof.slopes();
    over.push(roof.beam(0.11, 0.40, 0.30, Coat::Red));
    over.push(roof.wall(1.0, 0.72, 0.14, Coat::TarStaves(0.18)));
    over.extend(roof.barge(
        1.0,
        0.36,
        0.75,
        Coat::Red,
        &[Coat::Yellow, Coat::Chalk],
        Some((1.20, HONEYED)),
    ));
    parts.extend(carried(over, [0.0; 3], quat_y(FRAC_PI_2), 1.0));
    // A sun wheel in the gable: rays round a boss, in paint.
    let mut sun = Carving::new();
    sun.plate(Coat::Yellow, [0.0, 0.0, 0.0], [0.50, 0.50], 0.06);
    sun.plate(Coat::Red, [0.0, 0.0, -0.02], [0.42, 0.42], 0.06);
    for i in 0..8 {
        let (s, c) = (PI * i as f32 / 4.0).sin_cos();
        let z = -0.056 - 0.001 * i as f32;
        sun.stroke(
            Coat::Chalk,
            [0.08 * c, 0.08 * s, z],
            [0.40 * c, 0.40 * s, z],
            [0.13, 0.02],
            0.8,
        );
    }
    sun.knob(Coat::Gilt, [0.0, 0.0, -0.07], [0.12, 0.12], 0.10, 0.5);
    parts.push(sun.at([0.0, PORCH_EAVES + 1.18, PORCH + 0.05], id_quat()));
    parts.extend(carried(
        door([1.55, 2.35], Coat::Staves(0.2), Dress::Carved),
        [0.0, HALL.foot, wall - 0.04],
        id_quat(),
        1.0,
    ));
    parts
}

/// The terrace the hall stands on and the steps up to it.
fn terrace() -> Vec<Generator> {
    let mut parts = Vec::new();
    for (i, (top, z)) in [(0.40, PORCH - 0.62), (0.20, PORCH - 1.12)]
        .into_iter()
        .enumerate()
    {
        parts.push(firm(worn(
            [4.6 + 0.8 * i as f32, 0.60, 1.0],
            0.06,
            [0.0, top - 0.30, z],
            Coat::Granite,
        )));
    }
    parts.push(firm(worn(
        [4.4, 0.90, 3.2],
        0.08,
        [0.0, HALL.foot - 0.43, PORCH + 1.20],
        Coat::FieldStone,
    )));
    parts
}

/// The fires, the banners, the benches and the ale outside.
fn forecourt() -> Vec<Generator> {
    let mut parts = Vec::new();
    for e in [-1.0, 1.0] {
        parts.extend(fire_bowl(
            [e * 3.05, 0.0, PORCH - 0.75],
            1.15,
            Lamp::Fire { over: 1.2 },
        ));
        // A banner on a tall mast, a raven on its cloth.
        let at = [e * 4.75, 0.0, PORCH - 0.25];
        parts.push(firm(pole(
            [at[0], -0.3, at[2]],
            [at[0], 6.3, at[2]],
            0.085,
            Coat::Honey,
        )));
        let hub = [at[0], 5.9, at[2]];
        let coat = if e < 0.0 { Coat::Madder } else { Coat::Woad };
        parts.push(turning(
            drum(0.105, 0.50, 9, hub, Coat::Gilt),
            [0.0, 1.0, 0.0],
            windblown(12.0),
            vec![
                pennant([hub[0], hub[1] + 0.12, hub[2]], PI, 2.3, coat),
                pennant([hub[0], hub[1] - 0.10, hub[2]], PI, 1.6, Coat::Yellow),
            ],
        ));
        // A bench under the shields.
        let x = e * 5.7;
        let z = -HALL.out(5.7) - 0.62;
        parts.push(firm(worn(
            [2.3, 0.11, 0.46],
            0.03,
            [x, 0.56, z],
            Coat::Pine(0.15),
        )));
        for f in [-0.9, 0.9] {
            parts.push(firm(slab(
                [0.13, 0.72, 0.38],
                [x + f, 0.17, z],
                Coat::Tarred,
            )));
        }
    }
    // A cask of mead at the porch.
    let cask = [
        (0.0, 0.0),
        (0.34, 0.0),
        (0.42, 0.28),
        (0.44, 0.50),
        (0.42, 0.72),
        (0.34, 1.0),
        (0.30, 1.0),
        (0.30, 0.93),
        (0.0, 0.93),
    ];
    let mut hoops = Carving::new();
    let (x, z) = (2.55, -4.50);
    parts.push(firm(thrown(&cask, 18, [x, 0.0, z], Coat::Staves(0.10))));
    for (y, r) in [(0.14, 0.40), (0.80, 0.41)] {
        hoops.rod(Coat::Iron, [x, y, z], [x, y + 0.055, z], r);
    }
    parts.push(hoops.at([0.0; 3], id_quat()));

    parts
}

fn build_tree() -> Generator {
    // The terrace of field stones, bowed as the walls are.
    let plinth = firm(cushion(
        [HALL.long / 2.0 + 0.75, 0.62, HALL.end + HALL.bow + 0.55],
        [0.2, 0.55],
        [8, 40],
        [0.0, 0.0, 0.0],
        Coat::FieldStone,
    ));
    let mut parts = hall();
    parts.extend(porch());
    parts.extend(terrace());
    parts.extend(forecourt());
    let mut house = nest(plinth, joined(parts));
    attach(&mut house, footing(17.0, 5.6, [0.0, 0.0], 16.0));
    attach(&mut house, footing(3.9, 4.0, [0.0, PORCH + 1.4], 16.0));
    let top = HALL.foot + HALL.wall + (HALL.end + HALL.bow) * HALL.steep;
    attach(
        &mut house,
        fx::hearth_smoke([-3.1, top + 1.5, 0.0], 0x4EAD_DA11),
    );
    house.audio = fx::wind_moan();
    house
}
