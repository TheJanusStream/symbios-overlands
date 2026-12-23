//! The older house of the street: a craftsman bungalow of moss-green boards
//! under one broad roof of shakes that comes down over a deep porch. Tapered
//! posts on piers of split stone, a wide dormer, rafters that show their
//! ends, a stone chimney up the side, and a swing on the porch.
//!
//! The front is at `-Z`. The roof with its dormer is one part.

use crate::catalogue::items::util::{
    attach, battered, bind, bind_walls, boss, drum, firm, footing, jitter, limb, nest, quat_x,
    slab, tipped, turning, wobbling, worn,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::SUB_BAND;
use super::coats::Coat;
use super::garden::{ball, cutout, stood, tub};
use super::house::{
    FRONT, GABLE, LEFT, REAR, RIGHT, aerial, door, doorstep, number_plate, porch_lamp, shaft,
    slope, window_at,
};

pub struct CraftsmanBungalow;

impl CatalogueEntry for CraftsmanBungalow {
    fn slug(&self) -> &'static str {
        "craftsman_bungalow"
    }
    fn name(&self) -> &'static str {
        "Craftsman Bungalow"
    }
    fn description(&self) -> &'static str {
        "An older house with an honest porch: tapered posts on stone piers, a broad shake roof and a porch swing."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    /// The kept end of the street - the destitute end of the theme stays the
    /// trailer-lot kit.
    fn prosperity_band(&self) -> ProsperityBand {
        SUB_BAND
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Suburban]
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 9.0,
            min_spawn_dist: 30.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

const MOSS: Coat = Coat::Boards([0.17, 0.27, 0.115]);
const CREAM: Coat = Coat::Paint([0.86, 0.70, 0.44]);
/// The porch's deck, the walls' faces, and the porch's edge.
const DECK: f32 = 0.52;
const HALF: f32 = 4.7;
const FACE: f32 = -1.5;
const BACK: f32 = 4.3;
const EDGE: f32 = -4.1;
/// The walls' head, and the ridge over the middle of the rooms.
const HEAD: f32 = 3.35;
const RIDGE: [f32; 2] = [-1.3, 5.55];
/// How far the roof reaches past the end walls.
const VERGE: f32 = 0.75;
/// The dormer's own ridge.
const DORMER: f32 = 5.68;
/// The top of the chimney's shaft.
const CHIMNEY: f32 = 6.5;

fn build_tree() -> Generator {
    let floor = firm(slab(
        [2.0 * HALF + 0.1, DECK - 0.04, BACK - EDGE],
        [0.0, (DECK - 0.16) / 2.0, (BACK + EDGE) / 2.0],
        Coat::Sandstone,
    ));
    let mut root = nest(floor, vec![roof()]);
    let mut parts = walls();
    parts.extend(porch());
    parts.extend(yard());
    for part in bind(parts) {
        attach(&mut root, part);
    }
    attach(&mut root, swing());
    attach(&mut root, footing(9.2, 8.2, [0.0, 0.1], 9.0));
    root
}

/// The roof over rooms and porch, the dormer in it, its brackets and the
/// rafters' ends.
fn roof() -> Generator {
    let wide = [-HALF - VERGE, HALF + VERGE];
    // Out in front is -Z: these slopes count forward from the middle.
    let [ridge, top] = RIDGE;
    let eave = [-EDGE + 0.55, 2.86];
    let mut parts = slope(eave, [ridge - 0.03, top], wide, Coat::Shakes);
    let low = [-BACK - 0.75, HEAD - 0.42];
    parts.extend(slope(
        low,
        [ridge + 0.03, top + 0.004],
        [wide[0] - 0.01, wide[1] + 0.01],
        Coat::Shakes,
    ));
    parts.push(slab(
        [2.0 * (HALF + VERGE) + 0.03, 0.10, 0.34],
        [0.0, top + 0.20, -ridge],
        CREAM,
    ));
    // The gables: shakes under the verge, a white lattice in the peak.
    let span = [-BACK, -FACE];
    let foot = HEAD - 0.12;
    let rise = top - foot;
    let turn = crate::catalogue::items::util::quat_y(LEFT);
    for s in [-1.0, 1.0] {
        let deep = span[1] - span[0];
        let peak = (ridge - span[0]) / deep;
        parts.push(cutout(
            &[
                [0.0, 0.0],
                [1.0, 0.0],
                [1.0, 0.36],
                [peak, 1.0],
                [0.0, 0.10],
            ],
            [deep, rise],
            [
                s * (HALF - 0.10),
                foot + rise / 2.0,
                -(span[0] + span[1]) / 2.0,
            ],
            turn,
            Coat::Shakes,
        ));
        for (z, y) in [(-ridge, top - 0.22), (2.9, 4.30), (-0.9, 4.36)] {
            parts.push(slab(
                [VERGE + 0.12, 0.13, 0.15],
                [s * (HALF + VERGE / 2.0 - 0.06), y, z],
                Coat::Wood,
            ));
            parts.push(limb(
                &[
                    [s * (HALF + VERGE - 0.14), y, z, 0.05],
                    [s * (HALF - 0.02), y - 0.62, z, 0.05],
                ],
                [4, 2],
                Coat::Wood,
            ));
        }
        parts.extend(window_at(
            [s * HALF, 4.25, 1.3],
            -s * LEFT,
            [0.80, 0.70],
            2,
            None,
        ));
    }
    // Rafters' ends along the porch.
    let fall = (top - eave[1]) / (eave[0] - ridge);
    for i in 0..13 {
        let x = -5.1 + 0.85 * i as f32;
        let end = slab(
            [0.10, 0.13, 0.95],
            [x, eave[1] + 0.09, -eave[0] + 0.36],
            Coat::Wood,
        );
        parts.push(tipped(end, quat_x(-fall.atan())));
    }
    parts.extend(dormer());
    parts.extend(aerial(1.8, [3.4, top - 0.30, 1.9]));
    let plate = firm(slab(
        [2.0 * HALF - 0.05, 0.24, 0.24],
        [0.0, HEAD - 0.10, FACE + 0.13],
        CREAM,
    ));
    nest(plate, bind_walls(parts))
}

/// The dormer: three windows in a row under a low gable.
fn dormer() -> Vec<Generator> {
    let z = -2.35;
    let mut parts = vec![firm(slab([3.3, 1.35, 3.0], [0.0, 4.36, z + 1.5], MOSS))];
    parts.extend(window_at(
        [0.0, 4.44, z],
        FRONT,
        [2.5, 0.72],
        3,
        Some(Coat::White),
    ));
    for s in [-1.0, 1.0] {
        parts.push(slab([0.14, 1.36, 0.14], [s * 1.62, 4.36, z + 0.02], CREAM));
    }
    let gable = [3.3, 0.62];
    parts.push(cutout(
        &GABLE,
        gable,
        [0.0, 5.32, z + 0.09],
        crate::catalogue::items::util::id_quat(),
        Coat::Shakes,
    ));
    let deep = [z - 0.62, z + 3.1];
    parts.extend(super::house::tray(
        [-2.12, 4.86],
        [0.03, DORMER],
        deep,
        Coat::Shakes,
    ));
    parts.extend(super::house::tray(
        [-0.03, DORMER],
        [2.12, 4.86],
        [deep[0] - 0.01, deep[1] + 0.01],
        Coat::Shakes,
    ));
    for x in [-1.55, 0.0, 1.55] {
        let y = 5.62 - 0.38 * f32::abs(x);
        parts.push(slab(
            [0.12, 0.14, 0.62],
            [x, y - 0.03, z - 0.28],
            Coat::Wood,
        ));
    }
    parts
}

fn walls() -> Vec<Generator> {
    let high = HEAD - DECK;
    let mid = DECK + high / 2.0;
    let deep = BACK - FACE;
    let mut parts = vec![
        firm(slab(
            [2.0 * HALF - 0.04, high, 0.24],
            [0.0, mid, FACE + 0.12],
            MOSS,
        )),
        firm(slab(
            [2.0 * HALF - 0.04, high, 0.24],
            [0.0, mid, BACK - 0.12],
            MOSS,
        )),
    ];
    for s in [-1.0, 1.0] {
        parts.push(firm(slab(
            [0.24, high - 0.02, deep - 0.03],
            [s * (HALF - 0.12), mid, (BACK + FACE) / 2.0],
            MOSS,
        )));
        for z in [FACE + 0.03, BACK - 0.03] {
            parts.push(slab(
                [0.26, high - 0.01, 0.20],
                [s * (HALF - 0.09), mid, z],
                CREAM,
            ));
        }
    }
    parts.extend(window_at(
        [-2.75, 1.85, FACE],
        FRONT,
        [2.4, 1.45],
        3,
        Some(Coat::White),
    ));
    parts.extend(window_at(
        [2.95, 1.85, FACE],
        FRONT,
        [2.0, 1.45],
        3,
        Some(Coat::White),
    ));
    for (x, wide) in [(-2.9, 1.7), (2.7, 1.9)] {
        parts.extend(window_at(
            [x, 1.95, BACK],
            REAR,
            [wide, 1.15],
            2,
            Some(Coat::Butter),
        ));
    }
    parts.extend(window_at(
        [HALF, 1.90, 1.9],
        RIGHT,
        [1.7, 1.2],
        2,
        Some(Coat::White),
    ));
    parts.extend(window_at(
        [-HALF, 1.90, 2.9],
        LEFT,
        [1.2, 1.2],
        2,
        Some(Coat::White),
    ));
    parts.extend(stood(door(Coat::Lemon), [0.35, DECK - 0.06, FACE], FRONT));
    parts.extend(stood(door(Coat::Turquoise), [0.1, DECK - 0.06, BACK], REAR));
    parts.extend(stood(doorstep(), [0.35, DECK, FACE - 0.1], FRONT));
    parts.extend(stood(porch_lamp(1.9), [1.35, DECK + 1.75, FACE], FRONT));
    parts.extend(stood(
        number_plate(CREAM),
        [-0.70, DECK + 1.55, FACE],
        FRONT,
    ));
    // The chimney up the west side, broad at its foot.
    parts.push(firm(battered(
        [0.85, 3.2, 1.9],
        [-HALF - 0.38, 0.0, 0.9],
        [0.0, 0.10],
        0.02,
        Coat::Sandstone,
    )));
    parts.push(shaft(
        [0.68, CHIMNEY - 3.1, 1.02],
        [-HALF - 0.36, 3.1, 0.9],
        Coat::Sandstone,
    ));
    parts.push(slab(
        [0.92, 0.12, 1.24],
        [-HALF - 0.36, CHIMNEY + 0.02, 0.9],
        CREAM,
    ));
    for z in [0.65, 1.15] {
        parts.push(drum(
            0.12,
            0.36,
            10,
            [-HALF - 0.36, CHIMNEY + 0.22, z],
            Coat::Coral,
        ));
    }
    parts
}

/// The porch: boards, piers with their tapered posts, low walls, the steps.
fn porch() -> Vec<Generator> {
    let mut parts = vec![firm(slab(
        [2.0 * HALF + 0.24, 0.11, FACE - EDGE + 0.10],
        [0.0, DECK - 0.055, (FACE + EDGE) / 2.0 - 0.03],
        Coat::Redwood,
    ))];
    let beam = 2.86;
    parts.push(firm(slab(
        [2.0 * HALF + 0.5, 0.26, 0.30],
        [0.0, beam, EDGE + 0.33],
        CREAM,
    )));
    // Joists from the wall out to the beam: the swing hangs from two.
    for x in [-3.65, -2.25, -0.6, 1.0, 2.6, 4.2] {
        parts.push(slab(
            [0.11, 0.16, 2.35],
            [x, 3.02, (FACE + EDGE) / 2.0 + 0.10],
            Coat::Wood,
        ));
    }
    for x in [-4.45, -1.35, 1.75, 4.45] {
        parts.push(firm(battered(
            [0.74, 1.42, 0.74],
            [x, 0.0, EDGE + 0.30],
            [0.12, 0.12],
            0.03,
            Coat::Sandstone,
        )));
        parts.push(slab([0.76, 0.09, 0.76], [x, 1.45, EDGE + 0.30], CREAM));
        parts.push(firm(battered(
            [0.46, 1.28, 0.46],
            [x, 1.47, EDGE + 0.30],
            [0.38, 0.38],
            0.02,
            CREAM,
        )));
        parts.push(slab([0.44, 0.10, 0.44], [x, 2.70, EDGE + 0.30], CREAM));
    }
    for (from, to) in [(-4.1, -1.7), (2.1, 4.1)] {
        let [mid, wide] = [(from + to) / 2.0, to - from];
        parts.push(firm(slab(
            [wide + 0.1, 0.92, 0.30],
            [mid, 0.46 + 0.0, EDGE + 0.30],
            Coat::Sandstone,
        )));
        parts.push(slab([wide, 0.08, 0.40], [mid, 0.95, EDGE + 0.30], CREAM));
        // Ferns along the wall.
        for i in 0..2 {
            let x = mid + (i as f32 - 0.5) * wide * 0.55;
            parts.push(drum(0.13, 0.20, 12, [x, 1.09, EDGE + 0.30], Coat::Coral));
            parts.push(boss(
                [0.24, 0.18, 0.22],
                [6, 12],
                [x, 1.30, EDGE + 0.30],
                Coat::Lawn,
            ));
        }
    }
    for s in [-1.0, 1.0] {
        let x = s * 4.45;
        parts.push(firm(slab(
            [0.26, 0.90, 1.9],
            [x, 0.45, -2.45],
            Coat::Sandstone,
        )));
        parts.push(slab([0.36, 0.08, 1.84], [x, 0.93, -2.42], CREAM));
    }
    for (i, z) in [EDGE - 0.60, EDGE - 0.25].into_iter().enumerate() {
        let up = 0.17 * (i + 1) as f32;
        let [wide, low] = [2.44 - 0.14 * i as f32, 0.04 * i as f32];
        let step = [wide, up + low, 0.40];
        parts.push(firm(slab(step, [0.2, (up - low) / 2.0, z], Coat::Stone)));
    }
    // A rocking chair with a cushion.
    parts.extend(stood(rocker(), [3.1, DECK, -2.55], 0.5));
    parts
}

fn rocker() -> Vec<Generator> {
    let mut parts = vec![
        worn([0.54, 0.05, 0.50], 0.02, [0.0, 0.42, 0.0], Coat::White),
        worn([0.44, 0.08, 0.42], 0.03, [0.0, 0.48, -0.01], Coat::Coral),
        tipped(
            worn([0.54, 0.80, 0.045], 0.02, [0.0, 0.84, 0.30], Coat::White),
            quat_x(0.22),
        ),
    ];
    for s in [-1.0, 1.0] {
        parts.push(limb(
            &[
                [s * 0.25, 0.10, -0.42, 0.018],
                [s * 0.25, 0.025, -0.15, 0.022],
                [s * 0.25, 0.025, 0.18, 0.022],
                [s * 0.25, 0.12, 0.50, 0.018],
            ],
            [6, 2],
            Coat::White,
        ));
        for z in [-0.20, 0.22] {
            parts.push(slab([0.045, 0.62, 0.045], [s * 0.25, 0.34, z], Coat::White));
        }
        parts.push(slab(
            [0.07, 0.035, 0.56],
            [s * 0.26, 0.66, 0.0],
            Coat::White,
        ));
    }
    parts
}

/// The bench that hangs from the porch's beams by four chains.
fn swing() -> Generator {
    let [x, z] = [-2.95, -2.75];
    let top = 2.92;
    let hub = drum(0.02, 0.10, 6, [x, top, z], Coat::Iron);
    let mut parts = vec![
        worn([1.45, 0.06, 0.52], 0.02, [x, DECK + 0.46, z], Coat::White),
        tipped(
            worn(
                [1.45, 0.52, 0.05],
                0.02,
                [x, DECK + 0.76, z + 0.27],
                Coat::White,
            ),
            quat_x(0.15),
        ),
        worn(
            [0.40, 0.34, 0.14],
            0.05,
            [x - 0.45, DECK + 0.68, z + 0.14],
            Coat::Turquoise,
        ),
    ];
    // The rod the chains hang from, under the joists.
    parts.push(slab([1.56, 0.05, 0.05], [x, top, z], Coat::Iron));
    for s in [-1.0, 1.0] {
        parts.push(slab(
            [0.06, 0.05, 0.56],
            [x + s * 0.70, DECK + 0.74, z],
            Coat::White,
        ));
        for f in [-1.0, 1.0] {
            let foot = [x + s * 0.70, DECK + 0.48, z + f * 0.22, 0.012];
            parts.push(limb(
                &[foot, [x + s * 0.70, top, z, 0.012]],
                [5, 2],
                Coat::Iron,
            ));
        }
    }
    turning(hub, [1.0, 0.0, 0.0], wobbling(4.0, 4.1), bind(parts))
}

/// Hydrangeas along the foot of the porch, a tub by the steps.
fn yard() -> Vec<Generator> {
    let mut parts = tub(0.36, [-1.55, 0.0, EDGE - 0.65]);
    for (i, x) in [-4.3, -3.5, -2.6, 2.3, 3.2, 4.2].into_iter().enumerate() {
        let r = 0.40 + 0.06 * jitter(i, 1);
        let z = EDGE - 0.42 + 0.08 * jitter(i, 2);
        parts.push(ball(r, [x, 0.02, z]));
        for k in 0..3 {
            let turn = 1.2 * k as f32 + jitter(i, 3) - 2.6;
            let at = [
                x + r * 0.75 * turn.cos(),
                r * (1.05 + 0.35 * jitter(i + k, 4)),
                z - r * 0.72 * turn.sin().abs(),
            ];
            parts.push(boss(
                [0.13, 0.11, 0.12],
                [6, 9],
                at,
                [Coat::Powder, Coat::Flamingo][i % 2],
            ));
        }
    }
    parts
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalogue::items::measure::chimney_tops;

    /// The chimney tops every ridge of the house, or its smoke would run
    /// down a slope: the main roof's, and the dormer's under it.
    #[test]
    fn the_chimney_tops_every_ridge_in_the_menu() {
        let tops = chimney_tops(&build_tree(), 1);
        assert_eq!(tops.len(), 1, "one hearth: {tops:?}");
        assert!(tops[0].y > RIDGE[1].max(DORMER) + 0.4, "{tops:?}");
    }
}
