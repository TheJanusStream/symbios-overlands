//! The transit stop (#972): a shelter of green iron and glass with the
//! manners of an old underground entrance. Slim turned posts carry a shallow
//! vault of sky glass on iron ribs; a sunburst stands on its front, a clock
//! hangs under it, and the back and one end are glazed over fluted panels,
//! so that a street goes on behind whoever waits.
//!
//! Beside it stands the stop's own post, a yellow roundel under a globe. A
//! berlin street sees it from all sides: nothing here has a back.

use std::f32::consts::{FRAC_PI_2, PI};

use crate::items::util::{
    assemble, cut_round, drum, firm, footing, hoop, limb, plane, prim, quat_mul, quat_x, quat_y,
    slab, tipped, upright, window_card,
};
use crate::making::light::Lamp;
use crate::pds::Generator;
use crate::seeded::ThemeArchetype;
use crate::{CatalogueEntry, Footprint, StructureRole};

use super::coats::{BRONZE_GREEN, Coat};
use super::ornament::{globe, pigeon, roundel, sunburst};

/// The kerb it stands on: its size and its top.
const KERB: [f32; 2] = [8.8, 3.0];
const FLOOR: f32 = 0.16;
/// The posts' rows, and where along them they stand.
const BACK: f32 = 1.05;
const FRONT: f32 = -1.0;
const POSTS: [f32; 4] = [-3.9, -1.3, 1.3, 3.9];
/// The eaves, and the vault over them: half its width and its rise.
const EAVES: f32 = 2.84;
const VAULT: [f32; 2] = [1.62, 0.52];

pub struct TransitStop;

impl CatalogueEntry for TransitStop {
    fn slug(&self) -> &'static str {
        "transit_stop"
    }
    fn name(&self) -> &'static str {
        "Transit Stop"
    }
    fn description(&self) -> &'static str {
        "Green iron shelter under a vault of glass, a clock and a bench below, a yellow roundel on its post."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::ModernCity]
    }
    fn prosperity_band(&self) -> crate::seeded::ProsperityBand {
        super::CITY_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 6.0,
            min_spawn_dist: 30.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        let mut parts = vec![
            firm(slab(
                [KERB[0], FLOOR, KERB[1]],
                [0.0, FLOOR / 2.0, 0.0],
                Coat::Flags,
            )),
            // The line nobody stands over.
            slab([KERB[0] - 0.2, 0.03, 0.22], [0.0, FLOOR, -1.32], Coat::Taxi),
        ];
        parts.extend(POSTS.iter().map(|&x| post(x, BACK)));
        parts.extend([POSTS[0], POSTS[3]].map(|x| post(x, FRONT)));
        parts.extend(vault());
        parts.extend(screens());
        parts.extend(bench(-1.5));
        parts.extend(bench(1.5));
        parts.extend(clock([0.0, 2.42, -0.35]));
        parts.extend(sign([4.95, 0.0, -0.6]));
        parts.extend(pigeon([-2.4, EAVES + 0.42, -0.62], 0.7));
        parts.extend(pigeon([-2.05, EAVES + 0.44, -0.55], -0.5));
        parts.push(footing(KERB[0], KERB[1], [0.0, 0.0], 6.0));
        assemble(parts)
    }
}

/// A turned iron post from its collar to its capital.
fn post(x: f32, z: f32) -> Generator {
    const TURNED: [(f32, f32); 9] = [
        (0.13, 0.0),
        (0.13, 0.20),
        (0.085, 0.30),
        (0.060, 0.42),
        (0.050, 2.35),
        (0.085, 2.45),
        (0.060, 2.52),
        (0.120, 2.68),
        (0.0, 2.68),
    ];
    firm(cut_round(&TURNED, 10, [x, FLOOR, z], Coat::Bronze))
}

/// A point of the vault, from its front eaves (0) to its back ones (1).
fn vault_at(along: f32) -> [f32; 2] {
    let across = 2.0 * along - 1.0;
    [
        EAVES + VAULT[1] * (1.0 - across * across),
        VAULT[0] * across,
    ]
}

/// The roof: glass between iron ribs, a gutter and its gilt line, a
/// sunburst over the middle of the front.
fn vault() -> Vec<Generator> {
    const PANES: usize = 6;
    let long = KERB[0] - 0.3;
    let mut parts = Vec::new();
    for i in 0..PANES {
        let [y0, z0] = vault_at(i as f32 / PANES as f32);
        let [y1, z1] = vault_at((i + 1) as f32 / PANES as f32);
        let (dy, dz) = (y1 - y0, z1 - z0);
        parts.push(firm(tipped(
            slab(
                [long, 0.035, dy.hypot(dz) + 0.01],
                [0.0, (y0 + y1) / 2.0, (z0 + z1) / 2.0],
                Coat::Sky,
            ),
            quat_x(-dy.atan2(dz)),
        )));
        if i > 0 {
            parts.push(slab([long + 0.02, 0.06, 0.05], [0.0, y0, z0], Coat::Bronze));
        }
    }
    for x in [-4.27, -3.9, -1.3, 1.3, 3.9, 4.27] {
        let rib: Vec<[f32; 4]> = (0..=6)
            .map(|i| {
                let [y, z] = vault_at(i as f32 / 6.0);
                [x, y - 0.02, z, 0.045]
            })
            .collect();
        parts.push(limb(&rib, [6, 2], Coat::Bronze));
    }
    for z in [-VAULT[0], VAULT[0]] {
        parts.push(slab(
            [long + 0.16, 0.18, 0.08],
            [0.0, EAVES - 0.02, z],
            Coat::Bronze,
        ));
        parts.push(slab(
            [long + 0.20, 0.03, 0.10],
            [0.0, EAVES - 0.06, z],
            Coat::Gilt,
        ));
    }
    // What the ribs rest on, over the posts from front to back.
    for x in [-3.9, -1.3, 1.3, 3.9] {
        parts.push(slab(
            [0.07, 0.09, 2.0 * VAULT[0]],
            [x, EAVES - 0.04, 0.0],
            Coat::Bronze,
        ));
    }
    parts.extend(sunburst(
        0.52,
        9,
        [0.0, EAVES + 0.05, -VAULT[0] - 0.02],
        Coat::Bronze,
    ));
    parts
}

/// The glazing between the back posts and at one end, over fluted panels.
fn screens() -> Vec<Generator> {
    let pane = |size: [f32; 2], panes: (u32, u32)| {
        plane(
            size,
            window_card(BRONZE_GREEN, panes.0, panes.1, 0.08, 0.04),
        )
    };
    let mut parts = Vec::new();
    for x in [-2.6, 0.0, 2.6] {
        parts.push(prim(
            pane([2.50, 1.55], (4, 2)),
            [x, FLOOR + 1.56, BACK],
            quat_x(-FRAC_PI_2),
        ));
        parts.push(firm(slab(
            [2.50, 0.55, 0.05],
            [x, FLOOR + 0.48, BACK],
            Coat::Fluted,
        )));
        parts.push(slab(
            [2.52, 0.06, 0.09],
            [x, FLOOR + 0.78, BACK],
            Coat::Bronze,
        ));
    }
    let mid = (BACK + FRONT) / 2.0;
    parts.push(prim(
        pane([1.95, 1.55], (3, 2)),
        [POSTS[0], FLOOR + 1.56, mid],
        quat_mul(quat_y(FRAC_PI_2), quat_x(-FRAC_PI_2)),
    ));
    parts.push(firm(slab(
        [0.05, 0.55, 1.95],
        [POSTS[0], FLOOR + 0.48, mid],
        Coat::Bronze,
    )));
    parts
}

/// A bench of cedar slats on two scrolls of iron.
fn bench(x: f32) -> Vec<Generator> {
    let mut parts: Vec<Generator> = [0.42, 0.55, 0.68]
        .map(|z| firm(slab([2.1, 0.05, 0.11], [x, FLOOR + 0.47, z], Coat::Wood)))
        .into();
    parts.push(crate::items::util::seat([x, FLOOR + 0.495, 0.55], 3));
    for (y, z) in [(0.68, 0.80), (0.84, 0.84)] {
        parts.push(slab([2.1, 0.11, 0.04], [x, FLOOR + y, z], Coat::Wood));
    }
    for side in [-0.85, 0.85] {
        parts.push(limb(
            &[
                [x + side, FLOOR, 0.40, 0.030],
                [x + side, FLOOR + 0.22, 0.52, 0.026],
                [x + side, FLOOR + 0.43, 0.40, 0.026],
                [x + side, FLOOR + 0.43, 0.70, 0.026],
                [x + side, FLOOR + 0.92, 0.88, 0.022],
            ],
            [6, 3],
            Coat::Iron,
        ));
        parts.push(limb(
            &[
                [x + side, FLOOR + 0.43, 0.66, 0.026],
                [x + side, FLOOR, 0.78, 0.030],
            ],
            [6, 2],
            Coat::Iron,
        ));
    }
    parts
}

/// The clock under the vault: a face to each side, ten past ten.
fn clock([x, y, z]: [f32; 3]) -> Vec<Generator> {
    let mut parts = vec![
        drum(0.022, 0.92, 6, [x, y + 0.47, z], Coat::Iron),
        tipped(
            drum(0.25, 0.14, 20, [x, y, z], Coat::Bronze),
            quat_x(FRAC_PI_2),
        ),
    ];
    for side in [-1.0f32, 1.0] {
        let out = z + side * 0.07;
        parts.push(tipped(
            drum(0.21, 0.02, 20, [x, y, out], Coat::Cream),
            quat_x(FRAC_PI_2),
        ));
        parts.push(tipped(
            hoop([0.23, 0.02], [5, 20], [x, y, out], Coat::Gilt),
            upright(),
        ));
        for (turn, long) in [(PI / 3.0, 0.16), (-PI / 3.2, 0.11)] {
            let (s, c) = (turn * -side).sin_cos();
            parts.push(crate::items::util::strut(
                [x, y, out + side * 0.016],
                [x + long * s, y + long * c, out + side * 0.016],
                0.010,
                5,
                Coat::Black.into(),
            ));
        }
    }
    parts
}

/// The stop's own post: a roundel to each side, a lit globe on top.
fn sign([x, _, z]: [f32; 3]) -> Vec<Generator> {
    const TURNED: [(f32, f32); 8] = [
        (0.17, 0.0),
        (0.17, 0.12),
        (0.10, 0.22),
        (0.075, 0.60),
        (0.055, 0.70),
        (0.045, 3.30),
        (0.090, 3.40),
        (0.0, 3.40),
    ];
    let mut parts = vec![firm(cut_round(&TURNED, 10, [x, 0.0, z], Coat::Bronze))];
    for part in roundel(0.42, [x, 2.55, z - 0.07], Coat::Taxi) {
        parts.push(part);
    }
    for mut part in roundel(0.42, [x, 2.55, z - 0.07], Coat::Taxi) {
        let at = part.transform.translation.0;
        part.transform.translation.0 = [at[0], at[1], 2.0 * z - at[2]];
        parts.push(part);
    }
    for side in [-1.0f32, 1.0] {
        parts.push(slab(
            [0.62, 0.13, 0.05],
            [x, 2.55, z + side * 0.125],
            Coat::Bronze,
        ));
    }
    parts.extend(globe(0.19, [x, 3.38, z], Some(Lamp::Bulb { over: 3.6 })));
    parts
}
