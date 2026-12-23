//! Owner Scrap Shrine - the Post-Apocalypse identity monument (#972): the
//! room owner's picture as the heart of a sun three and a half metres
//! across. The rays are what was at hand - the arrows of road signs,
//! ladles, hub caps on rods - and the frame is bent from chrome bumpers. A
//! street lamp leans over it, and at its foot stand two halves of a bathtub
//! full of flowers. Everybody's hand is on the stone.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use crate::catalogue::items::fx::light::{Lamp, lit};
use crate::catalogue::items::util::{
    boss, cushion, drum, firm, footing, id_quat, jitter, limb, nest, pfp_panel, plus, quat_mul,
    quat_x, quat_y, quat_z, slab, tipped, turns, worn,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::coats::{BONE, CORAL, Coat, DENIM, Hue, SUN, TURQUOISE};
use super::garden::{bush, flowers, grass, lettuce, sunflower};
use super::salvage::{bathtub, bound, hub_cap, jar, rod};
use super::stencils::{arrow, cut, hand, star};

/// The picture's side, the height of its middle, and the plane it hangs in.
const PANEL: f32 = 1.8;
const PANEL_Y: f32 = 3.15;
const FACE: f32 = -0.20;

pub struct PostApocMonument;

impl CatalogueEntry for PostApocMonument {
    fn slug(&self) -> &'static str {
        "post_apoc_monument"
    }
    fn name(&self) -> &'static str {
        "Owner Scrap Shrine"
    }
    fn description(&self) -> &'static str {
        "The owner's picture as the heart of a sun: its rays are road arrows, spoons and hub caps, flowers at its foot."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Monument
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::PostApoc]
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 2.7,
            min_spawn_dist: 8.0,
        }
    }
    fn build(&self, local_did: &str) -> Generator {
        build_tree(local_did)
    }
}

fn build_tree(did: &str) -> Generator {
    let root = firm(worn(
        [3.7, 0.44, 2.2],
        0.07,
        [0.0, 0.20, 0.0],
        Coat::Concrete,
    ));
    let mut whole = vec![firm(worn(
        [2.9, 0.34, 1.5],
        0.06,
        [0.0, 0.57, 0.05],
        Coat::Concrete,
    ))];
    whole.extend(rays());
    whole.extend(frame());
    let mut parts = vec![nest(footing(3.5, 2.0, [0.0, 0.0], 2.7), bound(whole))];
    parts.push(pfp_panel(did, PANEL, [0.0, PANEL_Y, FACE]));
    parts.extend(bound(foot()));
    parts.extend(lamp());
    nest(root, parts)
}

/// The disc behind the picture and the rays round it, on two posts.
fn rays() -> Vec<Generator> {
    let middle = |out: f32| [0.0, PANEL_Y, FACE + out];
    let face = quat_x(FRAC_PI_2);
    let mut parts = vec![
        tipped(
            drum(1.46, 0.07, 40, middle(0.17), Coat::Worn(Hue::Turquoise)),
            face,
        ),
        cut(&star(16, 0.80), [3.16; 2], middle(0.235), id_quat(), CORAL),
        // Its back: a second sun, for whoever comes from there.
        cut(&star(16, 0.72), [2.60; 2], middle(0.222), quat_y(PI), SUN),
        tipped(drum(0.78, 0.05, 32, middle(0.225), BONE), face),
        tipped(drum(0.62, 0.05, 32, middle(0.235), TURQUOISE), face),
    ];
    parts.push(hand(0.80, middle(0.268), quat_y(PI), BONE));
    for x in [-0.72, 0.72] {
        parts.push(firm(slab(
            [0.13, 3.30, 0.13],
            [x, 2.36, FACE + 0.32],
            Coat::Steel,
        )));
        parts.push(slab([0.34, 0.08, 0.34], [x, 0.76, FACE + 0.32], Coat::Iron));
        parts.push(rod(
            [x, 2.9, FACE + 0.38],
            [x, 0.60, FACE + 0.98],
            0.045,
            Coat::Steel,
        ));
    }
    for (i, turn) in turns(16) {
        let ray = quat_z(-turn);
        let at =
            |out: f32, back: f32| plus(middle(back), [out * turn.sin(), out * turn.cos(), 0.0]);
        let deep = 0.150 - 0.006 * (i % 2) as f32;
        match i % 4 {
            0 => {
                // A yellow arrow, as large as a door.
                parts.push(rod(at(1.30, 0.17), at(1.62, 0.17), 0.026, Coat::Steel));
                parts.push(arrow(0.62, at(1.72, deep), ray, SUN));
            }
            2 => {
                let coat = if i % 8 == 2 { CORAL } else { BONE };
                parts.push(rod(at(1.30, 0.17), at(1.56, 0.17), 0.024, Coat::Steel));
                parts.push(arrow(0.50, at(1.64, deep), ray, coat));
            }
            _ if i % 8 < 4 => {
                // A hub cap on its rod.
                parts.push(rod(at(1.36, 0.17), at(1.74, 0.17), 0.020, Coat::Steel));
                parts.push(hub_cap(0.125, at(1.78, 0.17), quat_x(-FRAC_PI_2)));
            }
            _ => {
                // A ladle, bowl outward.
                parts.push(rod(at(1.36, 0.17), at(1.76, 0.17), 0.020, Coat::Chrome));
                parts.push(tipped(
                    boss([0.095, 0.115, 0.035], [8, 16], at(1.80, 0.16), Coat::Chrome),
                    ray,
                ));
            }
        }
    }
    parts
}

/// The plate the picture is fixed to and the bumpers bent round it.
fn frame() -> Vec<Generator> {
    let half = PANEL / 2.0;
    let at = |x: f32, y: f32| [x, PANEL_Y + y, FACE];
    let mut parts = vec![firm(slab(
        [PANEL + 0.12, PANEL + 0.12, 0.09],
        plus(at(0.0, 0.0), [0.0, 0.0, 0.060]),
        Coat::Steel,
    ))];
    let r = 0.075;
    let e = half + 0.055;
    for (k, turn) in turns(4) {
        // One bumper to a side, its ends curled back over the corner.
        let roll = quat_z(turn);
        let run = [
            [-e - 0.02, e, 0.05],
            [-e + 0.10, e + 0.012, -0.005],
            [0.0, e + 0.020, -0.025],
            [e - 0.10, e + 0.012, -0.005],
            [e + 0.02, e, 0.05],
        ];
        let stations = run.map(|[x, y, z]| {
            let [x, y, _] = crate::catalogue::items::util::turned(roll, [x, y, 0.0]);
            [x, PANEL_Y + y, FACE + z, r - 0.002 * (k % 2) as f32]
        });
        parts.push(limb(&stations, [12, 4], Coat::Chrome));
        let [x, y, _] = crate::catalogue::items::util::turned(roll, [e, e, 0.0]);
        parts.push(boss(
            [0.105, 0.105, 0.085],
            [10, 18],
            [x, PANEL_Y + y, FACE],
            [SUN, CORAL][k % 2],
        ));
    }
    parts
}

/// The garden at its foot: two half tubs, hands on the stone, jars.
fn foot() -> Vec<Generator> {
    let mut parts = Vec::new();
    for (e, coat, salt) in [(1.0, CORAL, 1), (-1.0, TURQUOISE, 3)] {
        let at = [e * 1.18, 0.42, -0.66];
        parts.extend(crate::catalogue::items::util::carried(
            bathtub(coat, Coat::Soil),
            at,
            quat_y(0.10 * e),
            0.66,
        ));
        let bed = plus(at, [0.0, 0.42, 0.0]);
        parts.extend(sunflower(
            plus(bed, [0.36 * e, 0.0, 0.06]),
            1.05,
            0.22,
            -0.25 * e,
        ));
        parts.extend(sunflower(
            plus(bed, [0.05 * e, 0.0, 0.10]),
            0.76,
            0.18,
            0.10,
        ));
        parts.extend(flowers(
            plus(bed, [-0.12 * e, 0.0, -0.05]),
            0.24,
            0.30,
            8,
            [CORAL, BONE],
            salt,
        ));
        parts.extend(bush(plus(bed, [0.28 * e, 0.0, -0.05]), 0.20, 0.26, 6, salt));
    }
    parts.extend(lettuce([0.0, 0.74, -0.40], 0.20, 1));
    for (i, (x, coat)) in [
        (-1.40, SUN),
        (-0.72, DENIM),
        (0.02, CORAL),
        (0.66, TURQUOISE),
        (1.36, SUN),
    ]
    .into_iter()
    .enumerate()
    {
        parts.push(hand(
            0.29,
            [x, 0.215 + 0.01 * jitter(i, 1), -1.114],
            quat_z(0.30 * jitter(i, 2)),
            coat,
        ));
    }
    // Lights somebody lights: jars on the step.
    for (x, z, coat) in [
        (-0.44, -0.58, Coat::Bulb),
        (0.42, -0.60, Coat::Berry),
        (0.22, -0.52, Coat::Bulb),
    ] {
        parts.extend(jar([x, 0.89, z], coat));
    }
    for i in 0..7 {
        let turn = TAU * i as f32 / 7.0 + 0.3;
        parts.extend(grass(
            [2.0 * turn.cos(), 0.0, 1.28 * turn.sin()],
            0.30 + 0.06 * (i % 2) as f32,
            i % 3,
        ));
    }
    parts
}

/// The street lamp that bends over it from behind.
fn lamp() -> Vec<Generator> {
    let run = [
        [1.44, 0.30, 0.66, 0.075],
        [1.44, 3.20, 0.66, 0.062],
        [1.40, 4.90, 0.50, 0.052],
        [1.10, 5.55, 0.05, 0.046],
        [0.72, 5.62, -0.55, 0.042],
    ];
    let head = [0.62, 5.56, -0.74];
    let shade = quat_mul(quat_y(0.45), quat_x(0.12));
    vec![
        limb(&run, [12, 5], Coat::Worn(Hue::Bone)),
        tipped(
            cushion([0.17, 0.085, 0.34], [0.6, 0.7], [10, 20], head, CORAL),
            shade,
        ),
        lit(
            tipped(
                cushion(
                    [0.12, 0.05, 0.25],
                    [0.6, 0.7],
                    [8, 16],
                    plus(head, [0.0, -0.062, 0.0]),
                    Coat::Lamp,
                ),
                shade,
            ),
            Lamp::Street { over: 4.9 },
        ),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalogue::items::util::assert_owner_panel;

    #[test]
    fn carries_exactly_one_square_owner_panel() {
        assert_owner_panel(&PostApocMonument, "did:plc:test");
    }
}
