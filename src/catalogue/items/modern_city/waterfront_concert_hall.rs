//! The concert hall (#972), which leads a harbour town: white shells that
//! rise in two groups off a limestone podium, each ribbed like the scallop it
//! is drawn from, a gilt rim to its open mouth, and in the mouth a fan of
//! bronze and glass that is a sunburst as wide as the hall. All mouths look
//! to the water on -Z, the stage house's to the land. The front shell is the
//! foyer, lit unevenly from dusk; before it stand a stepped portal, flags,
//! and a terrace with its parasols.
//!
//! Each shell is a quarter of a hollow sphere (its upper half behind the
//! mouth) stretched tall and pressed shallow, so that its mouth is a
//! pointed-looking half ellipse; rim, ribs, glass and fan are stretched the
//! same way.

use std::f32::consts::{FRAC_PI_2, PI};

use crate::catalogue::items::fx::light::Lamp;
use crate::catalogue::items::util::{
    assemble, boss, cylinder_tapered, drum, finish, firm, footing, from_dusk, hoop, id_quat,
    jitter, prim_scaled, quat_x, quat_y, quat_z, slab, sphere, thrown, tipped, with_cut, worn,
};
use crate::catalogue::{CatalogueEntry, Footprint, SitePreference, StructureRole};
use crate::pds::{Fp, Fp3, Generator, GeneratorKind, SovereignMaterialSettings};
use crate::seeded_defaults::ThemeArchetype;

use super::coats::{Coat, WARM};
use super::ornament::{flag, globe, half_disc, pigeon, sunburst};

/// Top of the podium the hall stands on.
const PODIUM_TOP: f32 = 1.2;
/// Half the podium's width (X) and depth (Z).
const PODIUM_HX: f32 = 15.0;
const PODIUM_HZ: f32 = 11.0;
/// How a shell's sphere is stretched up and pressed front to back.
const SHELL_RISE: f32 = 1.35;
const SHELL_DEPTH: f32 = 0.75;
/// Wall thickness of a shell, in its own (unscaled) metres.
const SHELL_WALL: f32 = 0.4;
/// The risers of the plaza steps down to the water.
const STEPS: usize = 3;
const STEP_RISE: f32 = 0.3;
const STEP_TREAD: f32 = 0.9;
/// Spacing circle the settlement keeps round the hall.
const CLEARANCE: f32 = 16.0;

pub struct WaterfrontConcertHall;

impl CatalogueEntry for WaterfrontConcertHall {
    fn slug(&self) -> &'static str {
        "waterfront_concert_hall"
    }
    fn name(&self) -> &'static str {
        "Waterfront Concert Hall"
    }
    fn description(&self) -> &'static str {
        "White scallop shells with gilt rims, sunbursts of glass in their mouths, on a terrace by the water."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    /// Leads a settlement of its theme as its landmark (#1783).
    fn leads(&self) -> bool {
        true
    }
    /// The harbour's edge, its foyer to the water.
    fn site(&self) -> SitePreference {
        SitePreference::Shore
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::ModernCity]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::CITY_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: CLEARANCE,
            min_spawn_dist: 44.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        let mut parts = podium();
        parts.extend(HALL.iter().flat_map(shell));
        parts.extend(portal());
        parts.extend(terrace());
        for at in [[-13.0, -9.6], [6.0, -9.6], [13.0, -9.6], [13.0, 1.4]] {
            parts.extend(standard(at));
        }
        for z in [-8.3, -5.5, -2.7] {
            parts.extend(flag([-14.0, PODIUM_TOP, z], 8.0));
        }
        assemble(parts)
    }
}

/// The glazed white of a shell: smooth, bright, a little glossy.
fn glaze() -> SovereignMaterialSettings {
    finish([0.88, 0.82, 0.70], 0.28, 0.0)
}

/// Glass that mirrors the sky by day; from dusk the rooms behind it light
/// it, each this strongly.
fn glass(strength: f32) -> SovereignMaterialSettings {
    from_dusk(SovereignMaterialSettings {
        emission_color: Fp3(WARM),
        emission_strength: Fp(strength),
        ..Coat::Sky.into()
    })
}

/// One shell: where its mouth stands, its radius, which way the mouth looks
/// along Z, how many ribs it has and how many bars its fan, and how strongly
/// each part of its glass is lit, from +X round to -X.
struct Shell {
    at: [f32; 2],
    radius: f32,
    looks: f32,
    ribs: usize,
    bars: usize,
    lit: &'static [f32],
}

/// Three great shells that rise toward the back, the foyer to the water; the
/// stage house's, turned to the land; and a pair of small ones over the
/// restaurant.
const HALL: [Shell; 6] = [
    Shell {
        at: [-3.5, -6.0],
        radius: 6.5,
        looks: -1.0,
        ribs: 7,
        bars: 11,
        lit: &[0.7, 1.5, 1.1, 1.6, 0.8, 1.3],
    },
    Shell {
        at: [-3.5, -2.5],
        radius: 8.5,
        looks: -1.0,
        ribs: 7,
        bars: 11,
        lit: &[0.5, 0.9, 0.4],
    },
    Shell {
        at: [-3.5, 1.5],
        radius: 10.5,
        looks: -1.0,
        ribs: 9,
        bars: 11,
        lit: &[0.35, 0.6, 0.25],
    },
    Shell {
        at: [-3.5, 9.6],
        radius: 6.0,
        looks: 1.0,
        ribs: 5,
        bars: 8,
        lit: &[0.4, 1.0, 0.6],
    },
    Shell {
        at: [10.5, 4.6],
        radius: 3.6,
        looks: -1.0,
        ribs: 5,
        bars: 5,
        lit: &[1.5, 1.0, 1.3],
    },
    Shell {
        at: [10.5, 6.8],
        radius: 4.4,
        looks: -1.0,
        ribs: 5,
        bars: 5,
        lit: &[0.6],
    },
];

/// The bore of a shell of outer radius `r`, as the fraction a hollow takes.
fn bore(r: f32) -> f32 {
    ((r - SHELL_WALL) / r).min(0.95)
}

/// The part of a round `kind` between these fractions of a turn.
fn arc(kind: GeneratorKind, from: f32, to: f32) -> GeneratorKind {
    with_cut(kind, [from, to], [0.0, 1.0], 0.0)
}

/// A thin half hoop that stands in a mouth, stretched as the mouth is.
fn arch(radius: f32, thick: f32, mesh: [u32; 2], at: [f32; 3], coat: Coat) -> Generator {
    let ring = hoop([radius, thick], mesh, at, coat);
    prim_scaled(
        arc(ring.kind, 0.0, 0.5),
        at,
        quat_x(-FRAC_PI_2),
        [1.0, 1.0, SHELL_RISE],
    )
}

fn shell(it: &Shell) -> Vec<Generator> {
    let r = it.radius;
    let ([x, z], s) = (it.at, it.looks);
    let y = PODIUM_TOP - 0.05;
    let inner = r * bore(r);
    // The sphere's +Z half is longitudes 0 to a half turn, and so is a
    // ring's.
    let behind = if s < 0.0 { [0.0, 0.5] } else { [0.5, 1.0] };
    let mut parts = vec![
        firm(prim_scaled(
            with_cut(sphere(r, 6, glaze()), behind, [0.5, 1.0], bore(r)),
            [x, y, z],
            id_quat(),
            [1.0, SHELL_RISE, SHELL_DEPTH],
        )),
        // The rim of the mouth.
        arch(
            r - SHELL_WALL / 2.0,
            0.23,
            [8, 36],
            [x, y, z + 0.04 * s],
            Coat::Gilt,
        ),
    ];
    // The ribs, from the rim to the foot of the back, just short of where
    // they would meet.
    let quarter = if s < 0.0 { [0.0, 0.235] } else { [0.765, 1.0] };
    for i in 0..it.ribs {
        let lean = 2.5 * ((i as f32 + 0.5) / it.ribs as f32 - 0.5);
        let (out, up) = (lean.sin(), SHELL_RISE * lean.cos());
        let ring = hoop([r, 0.085], [6, 18], [0.0; 3], glaze());
        parts.push(prim_scaled(
            arc(ring.kind, quarter[0], quarter[1]),
            [x, y, z],
            quat_z(up.atan2(out)),
            [out.hypot(up), 1.0, SHELL_DEPTH],
        ));
    }
    // The glass: a thin half disc a hand's depth inside the mouth, its rim
    // tucked into the wall, in as many parts as there are lights.
    let share = 0.5 / it.lit.len() as f32;
    for (i, &strength) in it.lit.iter().enumerate() {
        let from = share * i as f32;
        parts.push(prim_scaled(
            arc(
                cylinder_tapered(inner + 0.12, 0.08, 12 + 6 * r as u32, 0.0, glass(strength)),
                from + 0.0004,
                from + share - 0.0004,
            ),
            [x, y, z - 0.14 * s],
            quat_x(-FRAC_PI_2),
            [1.0, 1.0, SHELL_RISE],
        ));
    }
    // The fan: bars from the sun at its foot to the rim, two hoops across.
    let sun = 0.24 * r;
    let front = z + 0.02 * s;
    for i in 1..=it.bars {
        let turn = PI * i as f32 / (it.bars + 1) as f32;
        let (up, out) = turn.sin_cos();
        let (out, up) = (out, SHELL_RISE * up);
        let reach = out.hypot(up);
        let long = (inner + 0.12 - 0.85 * sun) * reach;
        let middle = 0.5 * (inner + 0.12 + 0.85 * sun);
        parts.push(tipped(
            slab(
                [0.13, long, 0.26],
                [x + middle * out, y + middle * up, front],
                Coat::Bronze,
            ),
            quat_z(up.atan2(out) - FRAC_PI_2),
        ));
    }
    for part in [0.50, 0.77] {
        parts.push(arch(part * r, 0.075, [6, 26], [x, y, front], Coat::Bronze));
    }
    for (radius, deep, coat) in [
        (sun, 0.40, Coat::Bronze),
        (0.72 * sun, 0.50, Coat::Gilt),
        (0.60 * sun, 0.56, Coat::Bronze),
    ] {
        let mut disc = half_disc(radius, deep, [x, y, front], coat);
        disc.transform.scale = Fp3([1.0, 1.0, SHELL_RISE]);
        parts.push(disc);
    }
    parts
}

/// The way in: a portal of limestone in steps before the foyer's glass,
/// three pairs of doors under a round canopy, a sunburst over them.
fn portal() -> Vec<Generator> {
    const X: f32 = -3.5;
    const Z: f32 = -6.7;
    let y = PODIUM_TOP;
    let step = |wide: f32, high: f32, deep: f32, coat: Coat| {
        firm(slab(
            [wide, high + 0.05, deep],
            [X, y + (high - 0.05) / 2.0, Z],
            coat,
        ))
    };
    let mut parts = vec![
        step(5.0, 3.55, 1.50, Coat::Stone),
        step(6.0, 2.95, 1.34, Coat::Limestone),
        step(7.0, 2.35, 1.18, Coat::Stone),
        slab([5.2, 0.12, 1.64], [X, y + 3.56, Z], Coat::Gilt),
        // The canopy, half a drum with a gilt edge.
        half_canopy(2.55, 0.34, [X, y + 2.86, Z - 0.70], Coat::Bronze),
        half_canopy(2.62, 0.10, [X, y + 2.86, Z - 0.70], Coat::Gilt),
        half_canopy(2.30, 0.10, [X, y + 2.67, Z - 0.70], Coat::Lamp),
    ];
    parts.extend(sunburst(1.75, 13, [X, y + 3.58, Z - 0.30], Coat::Bronze));
    for side in [-1.0f32, 0.0, 1.0] {
        let x = X + 1.42 * side;
        let front = Z - 0.75;
        parts.push(slab([1.26, 2.46, 0.16], [x, y + 1.21, front], Coat::Bronze));
        for half in [-0.28, 0.28] {
            parts.push(slab(
                [0.42, 1.90, 0.16],
                [x + half, y + 1.24, front - 0.03],
                Coat::Room,
            ));
            parts.push(slab(
                [0.05, 0.56, 0.10],
                [x + half * 0.22, y + 1.10, front - 0.10],
                Coat::Gilt,
            ));
        }
    }
    // What is played tonight, in two cases beside the doors.
    for side in [-1.0f32, 1.0] {
        let x = X + 3.02 * side;
        let front = Z - 0.60;
        parts.push(slab([0.78, 1.36, 0.14], [x, y + 1.30, front], Coat::Gilt));
        parts.push(slab(
            [0.66, 1.24, 0.14],
            [x, y + 1.30, front - 0.03],
            if side < 0.0 { Coat::Red } else { Coat::Cream },
        ));
        let sun = if side < 0.0 { Coat::Taxi } else { Coat::Blue };
        parts.push(half_disc(0.24, 0.05, [x, y + 1.24, front - 0.10], sun));
        parts.push(slab([0.50, 0.07, 0.05], [x, y + 1.02, front - 0.10], sun));
        // A bay in its tub.
        parts.extend(tub([X + 3.05 * side, Z - 1.35], 0.55));
    }
    parts
}

/// Half a drum that juts to the front, its flat side at `at`.
fn half_canopy(radius: f32, thick: f32, at: [f32; 3], coat: Coat) -> Generator {
    prim_scaled(
        arc(
            cylinder_tapered(radius, thick, 36, 0.0, coat.into()),
            0.5,
            1.0,
        ),
        at,
        id_quat(),
        [1.0, 1.0, 0.62],
    )
}

/// A clipped tree in a bronze tub on the podium.
fn tub([x, z]: [f32; 2], round: f32) -> Vec<Generator> {
    let y = PODIUM_TOP;
    vec![
        firm(thrown(
            &[
                (0.0, -0.03),
                (0.30, -0.03),
                (0.40, 0.50),
                (0.45, 0.50),
                (0.45, 0.60),
                (0.0, 0.60),
            ],
            16,
            [x, y, z],
            Coat::Bronze,
        )),
        drum(0.05, 0.9, 8, [x, y + 0.95, z], Coat::Wood),
        firm(boss(
            [round, round * 1.05, round],
            [10, 14],
            [x, y + 1.35 + round * 0.6, z],
            Coat::Leaf,
        )),
    ]
}

/// The podium, the broad steps down to the water between their cheeks, and
/// hedges along the edges nobody goes over.
fn podium() -> Vec<Generator> {
    let steps_front = -PODIUM_HZ - STEPS as f32 * STEP_TREAD;
    let [wide, deep] = [2.0 * PODIUM_HX, 2.0 * PODIUM_HZ];
    let mut parts = vec![
        firm(slab(
            [wide - 0.16, PODIUM_TOP - 0.1, deep - 0.16],
            [0.0, (PODIUM_TOP - 0.1) / 2.0, 0.0],
            Coat::Limestone,
        )),
        firm(slab(
            [wide, 0.22, deep],
            [0.0, PODIUM_TOP - 0.11, 0.0],
            Coat::Flags,
        )),
        footing(
            wide,
            PODIUM_HZ - steps_front,
            [0.0, (PODIUM_HZ + steps_front) * 0.5],
            CLEARANCE,
        ),
    ];
    // Each step a little narrower than the one below, so that no two ends
    // share a plane, all reaching under the podium's edge.
    for k in 0..STEPS {
        let top = STEP_RISE * (k + 1) as f32;
        let front = steps_front + k as f32 * STEP_TREAD;
        let back = -PODIUM_HZ + 0.2;
        parts.push(firm(slab(
            [26.0 - 0.4 * k as f32, top, back - front],
            [0.0, top * 0.5, (front + back) * 0.5],
            Coat::Flags,
        )));
    }
    for side in [-1.0f32, 1.0] {
        let x = side * 13.75;
        let middle = (steps_front - PODIUM_HZ) / 2.0;
        let long = -PODIUM_HZ - steps_front;
        parts.push(firm(slab(
            [1.7, PODIUM_TOP + 0.02, long + 0.1],
            [x, PODIUM_TOP / 2.0 + 0.01, middle + 0.1],
            Coat::Limestone,
        )));
        parts.push(firm(slab(
            [1.86, 0.16, long + 0.24],
            [x, PODIUM_TOP + 0.09, middle + 0.06],
            Coat::Stone,
        )));
        parts.push(worn(
            [1.36, 0.66, long - 0.3],
            0.35,
            [x, PODIUM_TOP + 0.46, middle + 0.06],
            Coat::Leaf,
        ));
    }
    // Hedges in their troughs: down both sides, and at the back corners.
    for (x, z, along) in [(-14.45, 7.6, 5.6), (14.45, 6.2, 8.0), (14.45, -5.2, 5.0)] {
        parts.push(firm(slab(
            [0.80, 0.50, along],
            [x, PODIUM_TOP + 0.23, z],
            Coat::Stone,
        )));
        parts.push(worn(
            [0.62, 0.72, along - 0.2],
            0.3,
            [x, PODIUM_TOP + 0.74, z],
            Coat::Leaf,
        ));
    }
    for [x, z, turn] in [[2.6, -8.7, 0.6], [3.3, -9.1, 2.4], [-9.2, -10.2, -0.9]] {
        parts.extend(pigeon([x, PODIUM_TOP, z], turn));
    }
    parts
}

/// The restaurant's terrace: round tables under parasols, chairs drawn up.
fn terrace() -> Vec<Generator> {
    let mut parts = Vec::new();
    for (i, ([x, z], coat)) in [
        ([7.6, -6.4], Coat::Taxi),
        ([11.2, -5.6], Coat::Red),
        ([9.2, -2.6], Coat::Cream),
        ([12.2, -1.6], Coat::Taxi),
        ([8.0, 0.8], Coat::Red),
    ]
    .into_iter()
    .enumerate()
    {
        let y = PODIUM_TOP;
        parts.push(firm(drum(0.62, 0.05, 20, [x, y + 0.74, z], Coat::Cream)));
        parts.push(drum(0.035, 2.66, 8, [x, y + 1.31, z], Coat::Iron));
        parts.push(drum(0.26, 0.05, 14, [x, y + 0.02, z], Coat::Iron));
        // Eight cloths on a parasol, drooping at the hem.
        parts.push(thrown(
            &[
                (0.0, 0.62),
                (0.10, 0.60),
                (0.80, 0.26),
                (1.42, 0.05),
                (1.43, -0.12),
                (1.40, -0.12),
                (0.78, 0.20),
                (0.0, 0.52),
            ],
            8,
            [x, y + 2.10, z],
            coat,
        ));
        for k in 0..3 {
            let turn = 2.1 * k as f32 + jitter(i, 9) * 1.4;
            let (s, c) = turn.sin_cos();
            let at = |out: f32, up: f32| [x + out * c, y + up, z + out * s];
            parts.push(firm(drum(0.21, 0.05, 12, at(0.95, 0.46), Coat::Wood)));
            parts.push(drum(0.045, 0.46, 6, at(0.95, 0.22), Coat::Iron));
            parts.push(tipped(
                slab([0.05, 0.46, 0.36], at(1.15, 0.72), Coat::Wood),
                quat_y(-turn),
            ));
        }
    }
    parts
}

/// A bronze standard on the plaza with a lit globe on it.
fn standard([x, z]: [f32; 2]) -> Vec<Generator> {
    const HIGH: f32 = 4.0;
    let mut parts = vec![firm(thrown(
        &[
            (0.0, -0.04),
            (0.34, -0.04),
            (0.34, 0.16),
            (0.20, 0.30),
            (0.15, 0.62),
            (0.19, 0.70),
            (0.095, 0.86),
            (0.070, HIGH - 0.30),
            (0.15, HIGH - 0.08),
            (0.15, HIGH),
            (0.0, HIGH),
        ],
        12,
        [x, PODIUM_TOP, z],
        Coat::Bronze,
    ))];
    parts.push(drum(0.135, 0.07, 12, [x, PODIUM_TOP + 1.0, z], Coat::Gilt));
    parts.extend(globe(
        0.32,
        [x, PODIUM_TOP + HIGH - 0.02, z],
        Some(Lamp::Bulb { over: 5.6 }),
    ));
    parts
}
