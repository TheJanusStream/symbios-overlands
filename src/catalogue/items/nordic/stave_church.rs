//! Stave church - a Nordic secondary. Roof over roof of split scales climbing
//! to a spire: an open gallery round the foot, the aisles, the nave with its
//! beasts on both gables, and a turret of three small roofs with a gilt vane.
//! Tarred staves, a red and yellow portal carved with gripping beasts, a round
//! apse behind.
//!
//! Every hipped skirt is one tapered block, so a tier is a roof and a wall;
//! only the nave's gable has courses of its own.

use std::f32::consts::{FRAC_PI_2, PI};

use crate::catalogue::items::util::{
    attach, carried, cuboid_tapered_xz, cut_round, cylinder_tapered, firm, footing, id_quat, limb,
    nest, prim, quat_y, slab, tipped, worn,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::arms::torch;
use super::beasts::{DARK, HONEYED, dragon};
use super::carving::{Carving, joined};
use super::coats::Coat;
use super::hall::{Dress, door, window, windows};
use super::roofs::{Gable, gilt_vane};

pub struct StaveChurch;

impl CatalogueEntry for StaveChurch {
    fn slug(&self) -> &'static str {
        "stave_church"
    }
    fn name(&self) -> &'static str {
        "Stave Church"
    }
    fn description(&self) -> &'static str {
        "Roof over roof of split scales to a gilt vane, beasts on the gables, a carved portal in an open gallery."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    /// Leads a settlement of its theme as its landmark (#1783).
    fn leads(&self) -> bool {
        true
    }
    /// The settlement's church - the established carved-timber register.
    /// The destitute end of the theme is the separate [`super::turf_house`].
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::NORDIC_BAND
    }

    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Nordic]
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 11.0,
            min_spawn_dist: 38.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// Half the width and half the length of the gallery, the aisles and the
/// nave. The church runs back from its gable at the front.
const GALLERY: [f32; 2] = [4.55, 5.75];
const AISLE: [f32; 2] = [3.30, 4.50];
const NAVE: [f32; 2] = [2.05, 3.30];
/// The heights where their roofs begin, and the nave's ridge.
const GALLERY_EAVES: f32 = 2.45;
const AISLE_EAVES: f32 = 4.75;
const NAVE_EAVES: f32 = 7.35;
const RIDGE: f32 = 11.10;

/// A hipped skirt of scales: its eaves `half` out with their lower edge at
/// `low`, its head `within` at `high`.
fn skirt(half: [f32; 2], within: [f32; 2], [low, high]: [f32; 2], coat: Coat) -> Vec<Generator> {
    let taper = [0, 1].map(|k| 1.0 - within[k] / half[k]);
    let mut parts = vec![firm(prim(
        cuboid_tapered_xz(
            [2.0 * half[0], high - low, 2.0 * half[1]],
            taper,
            coat.into(),
        ),
        [0.0, (low + high) / 2.0, 0.0],
        id_quat(),
    ))];
    // A second course over the first, halfway up, breaks the slope.
    let at = |t: f32| [0, 1].map(|k| half[k] + (within[k] - half[k]) * t + 0.07);
    let ([ax, az], [bx, bz]) = (at(0.42), at(0.97));
    let (y0, y1) = (low + (high - low) * 0.42, low + (high - low) * 0.97);
    parts.push(prim(
        cuboid_tapered_xz(
            [2.0 * ax, y1 - y0, 2.0 * az],
            [1.0 - bx / ax, 1.0 - bz / az],
            coat.into(),
        ),
        [0.0, (y0 + y1) / 2.0, 0.0],
        id_quat(),
    ));
    // The eaves board, a painted line all round.
    parts.push(slab(
        [2.0 * half[0] + 0.05, 0.13, 2.0 * half[1] + 0.05],
        [0.0, low - 0.045, 0.0],
        Coat::Red,
    ));
    parts
}

/// A box of upright staves with a post at each corner and more between.
fn staves(half: [f32; 2], [low, high]: [f32; 2], bays: [usize; 2]) -> Vec<Generator> {
    let mut parts = vec![firm(slab(
        [2.0 * half[0], high - low, 2.0 * half[1]],
        [0.0, (low + high) / 2.0, 0.0],
        Coat::TarStaves(0.24),
    ))];
    let mut c = Carving::new();
    let mut post = |x: f32, z: f32, wide: f32| {
        c.bar(
            Coat::Honey,
            [x, low + 0.02, z],
            [x, high - 0.02, z],
            [wide, wide],
        );
    };
    for e in [-1.0, 1.0] {
        for f in [-1.0, 1.0] {
            post(e * half[0], f * half[1], 0.26);
        }
        for i in 1..bays[0] {
            let x = half[0] * (2.0 * i as f32 / bays[0] as f32 - 1.0);
            post(x, e * half[1], 0.15);
        }
        for i in 1..bays[1] {
            let z = half[1] * (2.0 * i as f32 / bays[1] as f32 - 1.0);
            post(e * half[0], z, 0.15);
        }
    }
    parts.push(c.at([0.0; 3], id_quat()));
    parts
}

/// The gallery: a floor, a boarded breast, a row of turned columns with
/// arches between them, open in the middle of the front.
fn gallery() -> Vec<Generator> {
    let [hx, hz] = GALLERY;
    let mut parts = Vec::new();
    let door_half = 1.25;
    let breast = |size: [f32; 3], at: [f32; 3]| firm(slab(size, at, Coat::TarStaves(0.2)));
    let (y, high) = (0.88, 1.0);
    for e in [-1.0, 1.0] {
        parts.push(breast([0.13, high, 2.0 * hz], [e * hx, y, 0.0]));
        let long = hx - door_half;
        parts.push(breast(
            [long, high, 0.13],
            [e * (door_half + long / 2.0), y, -hz],
        ));
    }
    parts.push(breast([2.0 * hx, high, 0.13], [0.0, y, hz]));
    // The columns and arches of all four sides, one node each side's kind.
    let mut c = Carving::new();
    let mut run = |a: [f32; 2], b: [f32; 2], bays: usize| {
        let at = |t: f32, y: f32| [a[0] + (b[0] - a[0]) * t, y, a[1] + (b[1] - a[1]) * t];
        c.bar(Coat::Red, at(-0.01, 1.42), at(1.01, 1.42), [0.12, 0.22]);
        for i in 0..=bays {
            let t = i as f32 / bays as f32;
            c.bar(Coat::Honey, at(t, 1.42), at(t, 2.42), [0.13, 0.13]);
            c.bar(Coat::Yellow, at(t, 2.05), at(t, 2.13), [0.20, 0.20]);
            for f in [-1.0, 1.0] {
                let to = t + f * 0.46 / bays as f32;
                if (0.0..=1.0).contains(&to) {
                    c.bar(Coat::Honey, at(t, 2.08), at(to, 2.40), [0.10, 0.08]);
                }
            }
        }
    };
    run([-hx, -hz], [-door_half, -hz], 3);
    run([door_half, -hz], [hx, -hz], 3);
    parts.push(c.at([0.0; 3], id_quat()));
    let mut side = Carving::new();
    let bays = 7;
    let at = |t: f32, y: f32| [0.0, y, -hz + 2.0 * hz * t];
    side.bar(Coat::Red, at(-0.005, 1.42), at(1.005, 1.42), [0.22, 0.13]);
    for i in 1..bays {
        let t = i as f32 / bays as f32;
        side.bar(Coat::Honey, at(t, 1.42), at(t, 2.42), [0.13, 0.13]);
        side.bar(Coat::Yellow, at(t, 2.05), at(t, 2.13), [0.20, 0.20]);
        for f in [-1.0, 1.0] {
            side.bar(
                Coat::Honey,
                at(t, 2.08),
                at(t + f * 0.46 / bays as f32, 2.40),
                [0.08, 0.10],
            );
        }
    }
    parts.push(side.each(&[([-hx, 0.0, 0.0], id_quat()), ([hx, 0.0, 0.0], quat_y(PI))]));
    let mut back = Carving::new();
    back.bar(
        Coat::Red,
        [-hx - 0.02, 1.42, 0.0],
        [hx + 0.02, 1.42, 0.0],
        [0.11, 0.22],
    );
    for i in 0..=6 {
        let x = hx * (i as f32 / 3.0 - 1.0);
        back.bar(Coat::Honey, [x, 1.42, 0.0], [x, 2.42, 0.0], [0.13, 0.13]);
        back.bar(Coat::Yellow, [x, 2.05, 0.0], [x, 2.13, 0.0], [0.20, 0.20]);
    }
    parts.push(back.at([0.0, 0.0, hz], id_quat()));
    parts
}

/// The entrance: a gable of its own out of the gallery's roof, posts carved
/// from foot to head, beasts crossed over it, and the portal in the dark
/// behind.
fn portal() -> Vec<Generator> {
    let front = -GALLERY[1] - 0.55;
    let half = 1.30;
    let (eaves, ridge) = (2.72, 5.05);
    let mut parts = Vec::new();
    for e in [-1.0, 1.0] {
        parts.push(firm(slab(
            [0.34, eaves - 0.42, 0.34],
            [e * half, eaves / 2.0 - 0.01, front],
            Coat::DarkKnots,
        )));
        parts.push(slab(
            [0.28, 0.28, 2.3],
            [e * half, eaves - 0.28, front + 1.0],
            Coat::Knots,
        ));
        parts.extend(torch([e * half, 1.85, front - 0.18], id_quat(), 1.9));
    }
    parts.push(slab(
        [2.0 * half - 0.04, 0.34, 0.30],
        [0.0, eaves, front - 0.05],
        Coat::Knots,
    ));
    let roof = Gable {
        ridge: [-(front - 0.45 - AISLE[1]) / 2.0 - 0.1, ridge, 0.0],
        long: -(front - 0.45) - AISLE[1] + 0.2,
        run: half + 0.42,
        fall: (half + 0.42) * (ridge - eaves) / half,
        keel: 0.0,
        courses: 4,
        thick: 0.08,
        kick: 0.12,
        coat: Coat::HoneyScales,
    };
    // Its middle: the gable at the front, its other end in the aisle.
    let roof = Gable {
        ridge: [(-(front - 0.45) + AISLE[1] - 0.1) / 2.0, roof.ridge[1], 0.0],
        ..roof
    };
    let mut over = roof.slopes();
    over.push(roof.beam(0.09, 0.25, 0.20, Coat::Red));
    over.push(roof.wall(1.0, 0.52, 0.12, Coat::TarStaves(0.18)));
    over.extend(roof.barge(
        1.0,
        0.30,
        0.60,
        Coat::Red,
        &[Coat::Yellow, Coat::Chalk],
        Some((0.92, HONEYED)),
    ));
    parts.extend(carried(over, [0.0; 3], quat_y(FRAC_PI_2), 1.0));
    parts.extend(carried(
        door([1.35, 2.15], Coat::Staves(0.2), Dress::Carved),
        [0.0, 0.42, -AISLE[1] - 0.04],
        id_quat(),
        1.0,
    ));
    parts
}

/// The nave's gabled roof with a beast at each end of its ridge and braids
/// down its boards.
fn nave() -> Vec<Generator> {
    let run = NAVE[0] + 0.55;
    let roof = Gable {
        ridge: [0.0, RIDGE, 0.0],
        long: 2.0 * NAVE[1] + 1.1,
        run,
        fall: run * (RIDGE - NAVE_EAVES) / NAVE[0],
        keel: 0.0,
        courses: 7,
        thick: 0.085,
        kick: 0.14,
        coat: Coat::Scales,
    };
    let mut over = roof.slopes();
    over.push(roof.beam(0.12, 0.45, 0.38, Coat::Red));
    over.extend(roof.finials(0.45, 0.38, 1.15, HONEYED));
    for e in [-1.0, 1.0] {
        over.push(roof.wall(e, 0.52, 0.12, Coat::TarStaves(0.22)));
        over.extend(roof.barge(
            e,
            0.32,
            0.08,
            Coat::Red,
            if e > 0.0 {
                &[Coat::Yellow, Coat::Chalk]
            } else {
                &[]
            },
            None,
        ));
    }
    carried(over, [0.0; 3], quat_y(FRAC_PI_2), 1.0)
}

/// The ridge turret: three small tiers and a spire, a beast at each corner
/// of the lowest.
fn turret() -> Vec<Generator> {
    let mut parts = Vec::new();
    let mut y = RIDGE - 0.55;
    for (i, half) in [0.92_f32, 0.66, 0.44].into_iter().enumerate() {
        let high = 1.10 - 0.16 * i as f32;
        parts.push(slab(
            [2.0 * half, high + 0.5, 2.0 * half],
            [0.0, y + high / 2.0, 0.0],
            Coat::TarStaves(0.16),
        ));
        let mut c = Carving::new();
        for e in [-1.0, 1.0] {
            for f in [-1.0, 1.0] {
                c.bar(
                    Coat::Honey,
                    [e * half, y, f * half],
                    [e * half, y + high + 0.1, f * half],
                    [0.12, 0.12],
                );
            }
        }
        parts.push(c.at([0.0; 3], id_quat()));
        let eaves = y + high;
        let out = half + 0.34;
        let next = [half * 0.74, half * 0.74];
        if i < 2 {
            parts.push(prim(
                cuboid_tapered_xz(
                    [2.0 * out, 0.62, 2.0 * out],
                    [1.0 - next[0] / out; 2],
                    Coat::Scales.into(),
                ),
                [0.0, eaves + 0.31, 0.0],
                id_quat(),
            ));
        } else {
            parts.push(prim(
                cuboid_tapered_xz([2.0 * out, 2.35, 2.0 * out], [0.95; 2], Coat::Scales.into()),
                [0.0, eaves + 1.175, 0.0],
                id_quat(),
            ));
            parts.extend(gilt_vane([0.0, eaves + 2.25, 0.0], 1.15, 0.70));
        }
        parts.push(slab(
            [2.0 * out + 0.04, 0.08, 2.0 * out + 0.04],
            [0.0, eaves - 0.02, 0.0],
            Coat::Red,
        ));
        if i == 0 {
            for (yaw, x, z) in [(0.0, 1.0, 0.0), (PI, -1.0, 0.0)] {
                parts.extend(dragon(
                    [x * (out - 0.12), eaves + 0.16, z * (out - 0.12)],
                    yaw,
                    0.62,
                    DARK,
                    false,
                ));
            }
        }
        y = eaves + 0.45;
    }
    parts
}

/// The round apse at the back under a bell of scales.
fn apse() -> Vec<Generator> {
    let at = [0.0, 0.0, AISLE[1] + 0.55];
    let bell = [
        (0.0, 0.0),
        (2.12, 0.0),
        (1.72, 0.42),
        (1.20, 1.15),
        (0.62, 2.05),
        (0.16, 2.95),
        (0.0, 3.0),
    ];
    vec![
        firm(prim(
            cylinder_tapered(
                1.62,
                AISLE_EAVES - 0.6,
                22,
                0.0,
                Coat::TarStaves(0.24).into(),
            ),
            [at[0], (AISLE_EAVES - 0.6) / 2.0 + 0.5, at[2]],
            id_quat(),
        )),
        firm(cut_round(
            &bell,
            26,
            [at[0], AISLE_EAVES - 0.30, at[2]],
            Coat::Scales,
        )),
        limb(
            &[
                [at[0], AISLE_EAVES + 2.45, at[2], 0.07],
                [at[0], AISLE_EAVES + 3.15, at[2], 0.05],
                [at[0], AISLE_EAVES + 3.35, at[2], 0.09],
                [at[0], AISLE_EAVES + 3.55, at[2], 0.015],
            ],
            [9, 4],
            Coat::Gilt,
        ),
    ]
}

fn build_tree() -> Generator {
    let sole = firm(worn(
        [2.0 * GALLERY[0] + 0.7, 0.86, 2.0 * GALLERY[1] + 0.7],
        0.10,
        [0.0, 0.0, 0.0],
        Coat::FieldStone,
    ));
    let mut parts = gallery();
    let out = |half: [f32; 2], by: f32| half.map(|side| side + by);
    parts.extend(skirt(
        out(GALLERY, 0.50),
        out(AISLE, -0.10),
        [GALLERY_EAVES, AISLE_EAVES - 0.95],
        Coat::Scales,
    ));
    parts.extend(staves(AISLE, [0.3, AISLE_EAVES + 0.2], [4, 6]));
    parts.extend(skirt(
        out(AISLE, 0.45),
        out(NAVE, -0.05),
        [AISLE_EAVES, NAVE_EAVES - 0.95],
        Coat::Scales,
    ));
    parts.extend(staves(NAVE, [AISLE_EAVES + 0.4, NAVE_EAVES + 0.15], [3, 5]));
    parts.extend(nave());
    parts.extend(turret());
    parts.extend(apse());
    parts.extend(portal());
    // Light under the nave's eaves and in its gable.
    let y = NAVE_EAVES - 0.42;
    let lights: Vec<_> = (0..6)
        .map(|i| {
            let e = if i < 3 { -1.0 } else { 1.0 };
            let z = 1.98 * ((i % 3) as f32 - 1.0);
            ([e * (NAVE[0] + 0.03), y, z], -e * FRAC_PI_2)
        })
        .collect();
    parts.push(windows(&lights, [0.42, 0.50], Coat::Yellow, None));

    parts.extend(window(
        [0.0, NAVE_EAVES + 1.10, -NAVE[1] - 0.12],
        0.0,
        [0.62, 0.78],
        Coat::Yellow,
        None,
    ));
    // Steps up to the portal.
    for (i, (top, z)) in [(0.30, -6.75), (0.15, -7.20)].into_iter().enumerate() {
        parts.push(firm(tipped(
            worn(
                [3.2 + 0.5 * i as f32, 0.50, 0.95],
                0.05,
                [0.0, top - 0.25, z],
                Coat::Granite,
            ),
            id_quat(),
        )));
    }
    let mut church = nest(sole, joined(parts));
    attach(
        &mut church,
        footing(
            2.0 * GALLERY[0] + 0.4,
            2.0 * GALLERY[1] + 0.4,
            [0.0; 2],
            11.0,
        ),
    );
    church
}
