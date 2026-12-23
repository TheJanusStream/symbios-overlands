//! Owner Stele - the cross-theme fallback identity monument (#975), and the
//! reference every bespoke themed monument is built against.
//!
//! Every seeded room stands one of these beside its social gateway, turned to
//! face the arrival landing: a stepped stone plinth carrying a stele whose
//! bronze frame holds the room owner's profile picture on a square panel. The
//! stele is the fallback gate's sister: the same piers, cornice and bronze. It
//! is the first thing a visitor sees, and it answers the first question they
//! have - whose room is this.
//!
//! `themes()` is left empty on purpose. The seeded wiring reaches a bespoke
//! monument first via `entries_for(theme, Monument)`; this one is the
//! `by_slug("civic_monument")` fallback behind it, so a future theme that
//! ships without a monument still gets one.
//!
//! # The three things every monument in this family has to get right
//!
//! 1. **The panel is [`pfp_panel`] and nothing else.** Square, `uv_scale` 1.0,
//!    unlit, single-sided. See that helper for why each of those is not
//!    negotiable.
//! 2. **It has to read finished with the panel blank.** The image arrives over
//!    the network or not at all - a room owner with no picture leaves it at
//!    its tint forever, and the headless render tool never fetches one. So the
//!    *frame* carries the design: if the monument only works once a face
//!    appears in it, it does not work.
//! 3. **A backing plate behind the panel.** The panel is single-sided, so
//!    without one the monument is see-through from behind. The plate is also
//!    what the portrait reads as being fixed *to*.

use crate::catalogue::items::fx::light::{Lamp, lit};
use crate::catalogue::items::util::{
    assemble, blade, boss, carried, cushion, cut_round, disc, firm, footing, id_quat, limb,
    pfp_panel, planted, quat_y, quat_z, slab, thrown, tipped, worn,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::coats::{Coat, Dye};
use super::craft::bud;
use super::gateway::overthrow;

/// Panel side in metres. Monument scale: readable from the landing, which is
/// the far side of the gate's forecourt.
const PANEL: f32 = 1.8;
/// Height of the panel's centre above the ground.
const PANEL_Y: f32 = 3.06;
/// The wall's width and depth, how far out its pilasters stand, and the top
/// of its cornice.
const WIDE: f32 = 2.36;
const DEEP: f32 = 0.60;
const PILASTER: f32 = 1.28;
const TOP: f32 = 4.54;
/// The stone's front.
const FACE: f32 = -DEEP / 2.0;

pub struct CivicMonument;

impl CatalogueEntry for CivicMonument {
    fn slug(&self) -> &'static str {
        "civic_monument"
    }
    fn name(&self) -> &'static str {
        "Owner Stele"
    }
    fn description(&self) -> &'static str {
        "The owner's portrait in green bronze between two pilasters, and a book left on the step."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Monument
    }
    // themes() stays empty: this is the cross-theme fallback, reached by slug
    // only when a theme ships without its own monument.
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[]
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 2.6,
            min_spawn_dist: 8.0,
        }
    }

    fn build(&self, local_did: &str) -> Generator {
        build_tree(local_did)
    }
}

fn build_tree(did: &str) -> Generator {
    let step = |wide: f32, deep: f32, [low, high]: [f32; 2], z: f32| {
        firm(worn(
            [wide, high - low, deep],
            0.026,
            [0.0, (low + high) / 2.0, z],
            Coat::Stone,
        ))
    };
    let mut parts = vec![
        step(3.50, 2.50, [-0.10, 0.24], 0.0),
        footing(3.30, 2.30, [0.0, 0.0], 2.6),
        step(3.26, 1.96, [0.20, 0.44], 0.04),
        step(3.12, 1.06, [0.40, 0.78], 0.0),
        step(3.04, 0.94, [0.76, 0.86], 0.0),
        // The wall the portrait hangs on, of a darker stone than its frame.
        firm(slab([WIDE, 3.40, DEEP], [0.0, 2.50, 0.0], Coat::DarkStone)),
    ];
    parts.extend(frame());
    // The gate's bronze again, half as large.
    parts.extend(carried(overthrow(0.0), [0.0, TOP, 0.0], id_quat(), 0.62));

    parts.extend(portrait(did));
    parts.extend(sprig());
    for x in [-1.42, 1.42] {
        parts.extend(lamp(x));
    }
    parts.extend(book([0.62, 0.438, -0.700]));
    assemble(parts)
}

/// The two pilasters and the cornice across them: the gate's own piers and
/// lintel, on a wall instead of round an opening.
fn frame() -> Vec<Generator> {
    let mut parts = Vec::new();
    for side in [-1.0_f32, 1.0] {
        let ring = |wide: f32, deep: f32, [low, high]: [f32; 2], edge: f32| {
            worn(
                [wide, high - low, deep],
                edge,
                [side * PILASTER, (low + high) / 2.0, 0.0],
                Coat::Stone,
            )
        };
        parts.extend([
            ring(0.46, 0.82, [0.84, 0.98], 0.016),
            ring(0.42, 0.78, [0.97, 1.05], 0.030),
            firm(ring(0.36, 0.72, [1.00, 3.96], 0.020)),
            ring(0.395, 0.755, [3.78, 3.835], 0.022),
            ring(0.410, 0.770, [3.935, 4.02], 0.030),
            ring(0.470, 0.830, [4.005, 4.12], 0.016),
        ]);
    }
    for (wide, deep, low, high, edge) in [
        (3.02, 0.770, 4.10, 4.36, 0.016),
        (3.11, 0.860, 4.34, 4.43, 0.034),
        (3.24, 0.980, 4.42, TOP, 0.016),
    ] {
        parts.push(firm(worn(
            [wide, high - low, deep],
            edge,
            [0.0, (low + high) / 2.0, 0.0],
            Coat::Stone,
        )));
    }
    parts
}

/// The portrait: a dark plate, the panel before it, and a frame of bronze
/// round both that stands prouder than either.
///
/// The frame is four bars rather than one slab with the panel on top, so the
/// portrait sits *in* a reveal - the same reason a window gets a reveal
/// instead of a sticker.
fn portrait(did: &str) -> Vec<Generator> {
    let bar = 0.120;
    let half = (PANEL + bar) / 2.0;
    let mut parts = vec![
        slab(
            [PANEL + 0.10, PANEL + 0.10, 0.09],
            [0.0, PANEL_Y, FACE + 0.005],
            Coat::Dark,
        ),
        pfp_panel(did, PANEL, [0.0, PANEL_Y, FACE - 0.065]),
    ];
    for side in [-1.0_f32, 1.0] {
        parts.push(slab(
            [bar, PANEL + bar * 2.0, 0.150],
            [side * half, PANEL_Y, FACE - 0.040],
            Coat::Patina,
        ));
        parts.push(slab(
            [PANEL + 0.01, bar, 0.146],
            [0.0, PANEL_Y + side * half, FACE - 0.040],
            Coat::Patina,
        ));
        // A thin bright line along the inside, where a cloth has kept it.
        parts.push(slab(
            [0.022, PANEL, 0.016],
            [side * (half - 0.022), PANEL_Y, FACE - 0.114],
            Coat::Bronze,
        ));
        parts.push(slab(
            [PANEL - 0.06, 0.022, 0.016],
            [0.0, PANEL_Y + side * (half - 0.022), FACE - 0.112],
            Coat::Bronze,
        ));
        for up in [-1.0_f32, 1.0] {
            parts.push(boss(
                [0.075, 0.075, 0.034],
                [6, 12],
                [side * half, PANEL_Y + up * half, FACE - 0.112],
                Coat::Patina,
            ));
        }
    }
    parts
}

/// The sprig under the portrait: a bud between two leaves that curl back,
/// on the front and on the back. Behind, where no portrait hangs, a sun
/// stands over long hills.
fn sprig() -> Vec<Generator> {
    let mut parts = Vec::new();
    for z in [FACE - 0.006, -FACE + 0.006] {
        let y = 1.300;
        for side in [-1.0_f32, 1.0] {
            parts.push(limb(
                &[
                    [side * 0.015, y, z, 0.026],
                    [side * 0.170, y + 0.105, z, 0.030],
                    [side * 0.420, y + 0.120, z, 0.027],
                    [side * 0.610, y + 0.050, z, 0.022],
                    [side * 0.640, y - 0.065, z, 0.018],
                    [side * 0.555, y - 0.100, z, 0.016],
                    [side * 0.515, y - 0.030, z, 0.014],
                ],
                [7, 3],
                Coat::Bronze,
            ));
            parts.push(tipped(
                cushion(
                    [0.050, 0.150, 0.022],
                    [1.2, 1.0],
                    [7, 10],
                    [side * 0.200, y + 0.230, z],
                    Coat::Bronze,
                ),
                quat_z(-side * 0.85),
            ));
        }
        let mut head = bud([0.0, y - 0.02, z], 0.52, Coat::Bronze);
        head.transform.scale.0 = [0.62, 1.0, 0.24];
        parts.push(head);
    }
    let z = -FACE;
    parts.push(disc(0.47, 0.060, 40, [0.0, 3.10, z], Coat::Patina));
    parts.push(disc(0.40, 0.082, 40, [0.0, 3.10, z], Coat::Bronze));
    for (k, (rise, slip)) in [(0.10, 0.0_f32), (0.075, 1.1), (0.05, 2.3)]
        .into_iter()
        .enumerate()
    {
        let y = 2.72 - 0.20 * k as f32;
        let hill: Vec<[f32; 4]> = (0..11)
            .map(|i| {
                let x = -0.92 + 0.184 * i as f32;
                [
                    x,
                    y + rise * (x * 2.6 + slip).cos(),
                    z + 0.018 + 0.009 * k as f32,
                    0.034,
                ]
            })
            .collect();
        parts.push(limb(&hill, [7, 2], Coat::Patina));
    }
    parts
}

/// A flame in a bronze bowl on a turned stone.
fn lamp(x: f32) -> Vec<Generator> {
    let z = -0.74;
    let stone = firm(cut_round(
        &[
            (0.0, 0.40),
            (0.190, 0.40),
            (0.190, 0.520),
            (0.160, 0.555),
            (0.112, 0.585),
            (0.098, 0.680),
            (0.085, 1.240),
            (0.105, 1.275),
            (0.135, 1.300),
            (0.135, 1.340),
            (0.0, 1.340),
        ],
        16,
        [x, 0.0, z],
        Coat::Stone,
    ));
    let bowl = thrown(
        &[
            (0.0, 1.320),
            (0.060, 1.330),
            (0.075, 1.365),
            (0.190, 1.440),
            (0.262, 1.530),
            (0.275, 1.560),
            (0.250, 1.560),
            (0.180, 1.490),
            (0.0, 1.470),
        ],
        22,
        [x, 0.0, z],
        Coat::Patina,
    );
    let flame = thrown(
        &[
            (0.0, 0.0),
            (0.095, 0.010),
            (0.122, 0.070),
            (0.100, 0.160),
            (0.052, 0.260),
            (0.020, 0.340),
            (0.0, 0.385),
        ],
        12,
        [x, 1.505, z],
        Coat::Lamp,
    );
    let tongue = |dx: f32, dz: f32, lean: f32, size: f32| {
        planted(
            blade(
                0.0,
                &[
                    [0.0, 0.0, 0.034 * size],
                    [0.020, 0.090 * size, 0.040 * size],
                    [0.010, 0.190 * size, 0.022 * size],
                    [0.030, 0.265 * size, 0.004],
                ],
                1.5,
                [6, 2],
                Coat::Embers.into(),
            ),
            [x + dx, 1.500, z + dz],
            quat_z(lean),
        )
    };
    vec![
        stone,
        bowl,
        lit(flame, Lamp::Flame { over: 1.70 }),
        tongue(-0.105, 0.030, 0.10, 1.0),
        tongue(0.085, -0.055, -0.14, 0.85),
        tongue(0.020, 0.110, 0.0, 0.72),
        boss([0.185, 0.034, 0.185], [5, 14], [x, 1.500, z], Coat::Dark),
    ]
}

/// A book somebody was reading here, face up, a ribbon in it.
fn book(at: [f32; 3]) -> Vec<Generator> {
    let mut parts = vec![slab(
        [0.340, 0.012, 0.235],
        [0.0, 0.006, 0.0],
        Coat::Paint([0.115, 0.225, 0.240]),
    )];
    for side in [-1.0_f32, 1.0] {
        parts.push(tipped(
            cushion(
                [0.082, 0.017, 0.108],
                [0.5, 0.3],
                [5, 12],
                [side * 0.081, 0.025, 0.0],
                Coat::Paper,
            ),
            quat_z(side * 0.055),
        ));
    }
    parts.push(limb(
        &[
            [0.004, 0.036, 0.100, 0.010],
            [0.0, 0.034, -0.070, 0.010],
            [0.012, 0.020, -0.128, 0.010],
            [0.040, 0.010, -0.165, 0.010],
        ],
        [4, 2],
        Coat::Cloth(Dye::Madder),
    ));
    carried(parts, at, quat_y(-0.42), 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn carries_exactly_one_square_owner_panel() {
        crate::catalogue::items::util::assert_owner_panel(&CivicMonument, "did:plc:test");
    }
}
