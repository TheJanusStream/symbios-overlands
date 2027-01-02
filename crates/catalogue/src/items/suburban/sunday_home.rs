//! Sunday Home - a Suburban secondary building one walks into (#2174).
//! Somebody's own house with its door open: a butterfly roof over a wall of
//! split sandstone, a picture window, the children's lemonade stand on the
//! lawn. Within, the sofa looks into a fire, there is a lamp to read by, the
//! table is laid for pancakes, and what the children drew hangs on the wall.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use crate::items::fx::FireCrackle;
use crate::items::fx::fire::{Blaze, Fire};
use crate::items::indoors::{
    OVER, Opening, Swing, Wall, burning, hung, keeper, massed, pane, row, stoop,
};
use crate::items::util::{
    boss, cushion, cut_round, drum, firm, footing, glow, hoop, id_quat, limb, nest, plus, quat_mul,
    quat_x, quat_y, quat_z, seat, slab, textured, thrown, tint, tipped, turns, window_card, worn,
};
use crate::making::light::{Lamp, lit, lit_at};
use crate::making::wrought::{Wrought, arc};
use crate::making::{Emitter, bind_tight};
use crate::pds::{
    EmitterShape, Fp, Fp3, Fp64, Generator, ParticleBlendMode, SovereignEncausticConfig,
    SovereignMaterialSettings, SovereignPlankConfig, SovereignPuffConfig, SovereignTextureConfig,
};
use crate::seeded::{ProsperityBand, ThemeArchetype};
use crate::{CatalogueEntry, Footprint, StructureRole};

use super::SUB_BAND;
use super::coats::{Coat, MINT, POWDER, WHITE, stucco};
use super::garden::{Neck, ball, flamingo, screen, starburst, stood, tub};
use super::house::{
    FRONT, LEFT, REAR, RIGHT, aerial, can, chimney, number_plate, porch_lamp, tray,
};

type Draw = Wrought<Coat>;

pub struct SundayHome;

impl CatalogueEntry for SundayHome {
    fn slug(&self) -> &'static str {
        "sunday_home"
    }
    fn name(&self) -> &'static str {
        "Sunday Home"
    }
    fn description(&self) -> &'static str {
        "Walk in, the door is open: a sofa before the fire, a lamp to read by, pancakes on the table, a child's drawings."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    fn prosperity_band(&self) -> ProsperityBand {
        SUB_BAND
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Suburban]
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: CLEARANCE,
            min_spawn_dist: 24.0,
        }
    }

    fn walk_in(&self) -> Option<f32> {
        Some(FLOOR - OVER)
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

const CLEARANCE: f32 = 6.5;
/// The floor over the ground.
/// More than 0.3: nearer to the land than that, whoever lives here is stood on the land
/// under the floor.
const FLOOR: f32 = 0.34;
/// Half the house over its walls, how thick they are, and how high the two
/// long ones: over them stands a band of light up to the roof.
const HALF: [f32; 2] = [4.6, 3.2];
const THICK: f32 = 0.24;
const PLATE: f32 = 2.62;
/// The roof's underside over the floor: its left edge, the valley, its right
/// edge, and how far it reaches to the front and the back.
const LEFT_TIP: [f32; 2] = [-5.05, 3.92];
const VALLEY: [f32; 2] = [1.0, 2.63];
const RIGHT_TIP: [f32; 2] = [5.05, 3.42];
const EAVES: [f32; 2] = [-3.92, 3.72];

const PICTURE: Opening = Opening::window(-2.35, 3.30, [0.44, 2.44]);
const DOOR: Opening = Opening::door(0.42, 1.28, 2.20);
const KITCHEN: Opening = Opening::window(2.95, 2.10, [0.96, 2.26]);
/// As the back sees itself: the garden's window and the sink's.
const GARDEN: Opening = Opening::window(2.10, 2.60, [0.44, 2.44]);
const SINK: Opening = Opening::window(-2.75, 1.70, [1.16, 2.16]);
const DINING: Opening = Opening::window(-1.25, 1.50, [0.96, 2.26]);

/// Where the roof's underside is at `x`, over the floor.
fn under(x: f32) -> f32 {
    let [x0, y0] = VALLEY;
    let [x1, y1] = if x < x0 { LEFT_TIP } else { RIGHT_TIP };
    y0 + (x - x0) / (x1 - x0) * (y1 - y0)
}

/// Boards of oak underfoot, 0.12 m wide.
fn oak() -> SovereignMaterialSettings {
    const TAN: [f32; 3] = [0.46, 0.215, 0.080];
    textured(
        0.7,
        0.0,
        1.0 / 0.96,
        SovereignTextureConfig::Plank(SovereignPlankConfig {
            plank_count: Fp64(8.0),
            stagger: Fp64(0.5),
            knot_density: Fp64(0.02),
            joint_width: Fp64(0.012),
            color_wood_light: Fp3(tint(TAN, [1.15; 3])),
            color_wood_dark: Fp3(tint(TAN, [0.72; 3])),
            normal_strength: Fp(1.5),
            ..Default::default()
        }),
    )
}

/// The kitchen's lino: mint and cream, a hand and a half to a tile.
fn lino() -> SovereignMaterialSettings {
    textured(
        0.6,
        0.0,
        1.0 / 1.2,
        SovereignTextureConfig::Encaustic(SovereignEncausticConfig {
            scale: Fp64(4.0),
            pattern: bevy_symbios_texture::encaustic::EncausticPattern::Checkerboard,
            grout_width: Fp64(0.01),
            color_a: Fp3([0.74, 0.66, 0.50]),
            color_b: Fp3([0.16, 0.38, 0.30]),
            color_grout: Fp3([0.40, 0.38, 0.30]),
            ..Default::default()
        }),
    )
}

/// The plain paints of the rooms.
const CREAM: Coat = Coat::Paint([0.84, 0.72, 0.50]);
const TEAL: Coat = Coat::Paint([0.035, 0.27, 0.29]);
const HONEY: Coat = Coat::Paint([0.93, 0.68, 0.40]);
const BEAM: Coat = Coat::Paint([0.44, 0.205, 0.085]);
const OCHRE: Coat = Coat::Paint([0.80, 0.42, 0.06]);

/// A window one sees through, in its opening: a white frame as deep as the
/// wall, one sheet of glass or a few, a sill.
fn glazed(hole: &Opening, panes: u32) -> Vec<Generator> {
    let [wide, tall] = hole.size();
    let at = plus(hole.middle(), [0.0, 0.0, 0.10]);
    let frame = 0.05;
    let mut parts = vec![
        pane(at, [wide, tall], window_card(WHITE, panes, 1, 0.07, 0.025)),
        slab(
            [wide + 0.22, 0.07, THICK + 0.20],
            [hole.x, hole.sill - 0.005, THICK / 2.0 - 0.02],
            Coat::White,
        ),
        slab(
            [wide + 0.12, 0.07, THICK + 0.08],
            [hole.x, hole.head + 0.005, THICK / 2.0],
            Coat::White,
        ),
    ];
    for e in [-1.0, 1.0] {
        parts.push(slab(
            [frame, tall, THICK + 0.06],
            [
                hole.x + e * (wide / 2.0 - frame / 2.0 + 0.01),
                at[1],
                THICK / 2.0,
            ],
            Coat::White,
        ));
    }
    parts
}

/// Curtains drawn aside within a window, in `coat`, on a brass rod.
fn curtains(hole: &Opening, coat: Coat) -> Generator {
    let [wide, tall] = hole.size();
    let z = THICK + 0.09;
    let mut w = Draw::new();
    let high = tall + 0.16;
    w.rod(
        Coat::Lemon,
        [hole.x - wide / 2.0 - 0.24, hole.head + 0.10, z],
        [hole.x + wide / 2.0 + 0.24, hole.head + 0.10, z],
        0.014,
        0.0,
    );
    let mut folds = Draw::new();
    for i in 0..5 {
        folds.block_turned(
            coat,
            [0.085, high, 0.030],
            [0.066 * (i as f32 - 2.0), 0.0, 0.0],
            quat_y(0.55 * [1.0, -1.0][i % 2]),
        );
    }
    for e in [-1.0, 1.0] {
        w.set(
            &folds,
            [
                hole.x + e * (wide / 2.0 + 0.02),
                hole.head + 0.09 - high / 2.0,
                z,
            ],
            id_quat(),
        );
    }
    w.here()
}

/// The four walls, and the band of light between the long ones and the roof.
fn walls() -> Vec<Generator> {
    let [x, z] = HALF;
    let foot = FLOOR - 0.03;
    let cream = || stucco([0.90, 0.69, 0.33]);
    let mut parts = Vec::new();
    for (openings, out, yaw, coat) in [
        (&[PICTURE, DOOR, KITCHEN][..], -z, FRONT, MINT),
        (&[SINK, GARDEN][..], z, REAR, MINT),
    ] {
        let mut wall = Wall {
            wide: 2.0 * x - 0.04,
            tall: PLATE + 0.03,
            thick: THICK,
            openings,
        }
        .of(Coat::Boards(coat), cream());
        for hole in openings.iter().filter(|hole| hole.sill > 0.0) {
            wall.extend(glazed(hole, (hole.wide / 1.2).round() as u32));
        }
        // The plate, and the posts of the clerestory on it.
        let mut light = Draw::new();
        light.block(
            Coat::White,
            [2.0 * x, 0.09, THICK + 0.07],
            [0.0, PLATE + 0.045, THICK / 2.0],
        );
        let side = if yaw == FRONT { 1.0 } else { -1.0 };
        for i in 0..11 {
            let at = -4.45 + 0.89 * i as f32;
            let high = under(side * at) + 0.03 - PLATE;
            if high > 0.12 {
                light.block(
                    Coat::White,
                    [0.065, high, 0.13],
                    [at, PLATE + high / 2.0, THICK / 2.0],
                );
            }
        }
        light.bar(
            Coat::White,
            [
                side * LEFT_TIP[0] * 0.9,
                under(LEFT_TIP[0] * 0.9) - 0.03,
                0.12,
            ],
            [side * VALLEY[0], VALLEY[1] + 0.05, 0.12],
            0.08,
        );
        wall.push(light.here());
        parts.extend(stood(wall, [0.0, foot + 0.01, out], yaw));
    }
    // The left end is stone from the ground to the roof, and the hearth is in it.
    let deep = 2.0 * z;
    let high = under(-x) + 0.10;
    parts.push(firm(slab(
        [THICK + 0.10, high + FLOOR + 0.2, deep + 0.10],
        [-x + THICK / 2.0 - 0.02, (high + FLOOR - 0.2) / 2.0, 0.0],
        Coat::Sandstone,
    )));
    let high = under(x - THICK) + 0.05;
    let mut wall = Wall {
        wide: deep - 2.0 * THICK + 0.02,
        tall: high,
        thick: THICK,
        openings: &[DINING],
    }
    .of(Coat::Boards(POWDER), stucco([0.34, 0.55, 0.50]));
    wall.extend(glazed(&DINING, 1));
    // The corners, white.
    parts.extend(stood(wall, [x, foot, 0.0], RIGHT));
    for e in [-1.0, 1.0] {
        parts.push(slab(
            [0.13, high, THICK + 0.05],
            [x - 0.04, FLOOR + high / 2.0 - 0.04, e * (z - THICK / 2.0)],
            Coat::White,
        ));
    }
    parts
}

/// The butterfly roof, and the beams under it that show their ends.
fn roof() -> Vec<Generator> {
    let up = |[x, y]: [f32; 2]| [x, y + FLOOR];
    let mut parts = tray(
        up(LEFT_TIP),
        up([VALLEY[0] + 0.03, VALLEY[1]]),
        EAVES,
        Coat::Pebbles,
    );
    parts.extend(tray(
        up([VALLEY[0] - 0.03, VALLEY[1] + 0.004]),
        up(RIGHT_TIP),
        [EAVES[0] + 0.012, EAVES[1] - 0.012],
        Coat::Pebbles,
    ));
    // Within, boards the colour of honey: the day that comes in under the
    // roof warms on them.
    let inner = HALF[0] - THICK + 0.02;
    for (x0, x1) in [(-inner, VALLEY[0]), (VALLEY[0], inner)] {
        let [y0, y1] = [under(x0), under(x1)];
        let lean = ((y1 - y0) / (x1 - x0)).atan();
        parts.push(tipped(
            slab(
                [
                    (x1 - x0).hypot(y1 - y0),
                    0.024,
                    2.0 * (HALF[1] - THICK) + 0.02,
                ],
                [(x0 + x1) / 2.0, FLOOR + (y0 + y1) / 2.0 - 0.008, 0.0],
                HONEY,
            ),
            quat_z(lean),
        ));
    }
    for x in [-4.0, -2.75, -1.5, -0.25, 2.25, 3.5] {
        parts.push(slab(
            [0.11, 0.20, EAVES[1] - EAVES[0] - 0.5],
            [x, FLOOR + under(x) - 0.075, (EAVES[0] + EAVES[1]) / 2.0],
            BEAM,
        ));
    }
    // The valley's own beam, broad and low, with its gutter's spout.
    parts.push(slab(
        [0.30, 0.13, EAVES[1] - EAVES[0] - 0.3],
        [
            VALLEY[0],
            FLOOR + VALLEY[1] - 0.03,
            (EAVES[0] + EAVES[1]) / 2.0,
        ],
        BEAM,
    ));
    parts.extend(chimney(
        [0.80, 2.25, 1.60],
        [-HALF[0] + 0.32, FLOOR + 3.25, 0.15],
    ));
    parts.extend(aerial(1.5, [3.2, FLOOR + under(3.2) + 0.14, 1.9]));
    parts
}

/// The hearth in the stone wall: a breast to the roof, a slab to sit on that
/// runs along it, a shelf of redwood, and a fire.
fn hearth() -> Vec<Generator> {
    let wall = -HALF[0] + THICK + 0.02;
    let z = 0.15;
    let (deep, wide, mouth) = (0.52, 2.50, [1.24, 0.40, 1.22]);
    let x = wall + deep / 2.0 - 0.02;
    let [open, low, head] = mouth;
    let pier = (wide - open) / 2.0;
    let top = under(wall + deep) + 0.04;
    let mut parts = vec![
        firm(slab(
            [deep, top - head, wide],
            [x, FLOOR + (top + head) / 2.0, z],
            Coat::Sandstone,
        )),
        firm(slab(
            [deep + 0.34, low - 0.06, 4.6],
            [x + 0.17, FLOOR + (low - 0.06) / 2.0, z - 0.1],
            Coat::Sandstone,
        )),
        firm(slab(
            [deep + 0.42, 0.08, 4.68],
            [x + 0.19, FLOOR + low - 0.04, z - 0.1],
            Coat::Stone,
        )),
        slab(
            [0.05, head - low, open],
            [wall + 0.02, FLOOR + (head + low) / 2.0, z],
            Coat::Dark,
        ),
        slab(
            [0.34, 0.11, wide + 0.5],
            [wall + deep + 0.08, FLOOR + 1.50, z],
            Coat::Wood,
        ),
    ];
    for e in [-1.0, 1.0] {
        parts.push(firm(slab(
            [deep - 0.005, head - low, pier],
            [x, FLOOR + (head + low) / 2.0, z + e * (open + pier) / 2.0],
            Coat::Sandstone,
        )));
    }
    let bed = [x + 0.02, FLOOR + low, z];
    let mut logs = Draw::new();
    for (dx, dy, lean) in [(-0.10, 0.07, 0.12), (0.11, 0.07, -0.10), (0.0, 0.18, 0.28)] {
        logs.drum(
            Coat::Wood,
            [0.065, 0.66],
            [dx, dy, 0.0],
            quat_mul(quat_y(lean), quat_x(FRAC_PI_2)),
            0.0,
        );
    }
    for e in [-1.0, 1.0] {
        logs.block(Coat::Iron, [0.42, 0.04, 0.03], [0.0, 0.02, 0.24 * e]);
        logs.block(Coat::Iron, [0.03, 0.24, 0.032], [0.20, 0.14, 0.24 * e]);
    }
    parts.push(logs.part(bed, id_quat()));
    parts.push(
        Fire::of(Blaze::Campfire, 0.55)
            .smokeless()
            .on(0.20)
            .lit(Lamp::Fire { over: 1.5 })
            .crackling(
                FireCrackle {
                    noise: 0.5,
                    pulse_hz: 11.0,
                    pulse: 0.49,
                    pitch_hz: 1600.0,
                    rumble_hz: 70.0,
                    rumble: 0.14,
                }
                .patch(),
            )
            .at(plus(bed, [0.0, 0.20, 0.0]), 0x5D0),
    );
    // On the shelf: a clock like the sun, photographs, a vase.
    let shelf = [wall + deep + 0.07, FLOOR + 1.555, z];
    let mut small = Draw::new();
    for (i, [at, wide, high]) in [[-1.15, 0.20, 0.26], [-0.86, 0.24, 0.18], [0.95, 0.19, 0.24]]
        .into_iter()
        .enumerate()
    {
        // The frames lean back a little, their faces to the room.
        let turn = quat_mul(quat_y(-FRAC_PI_2), quat_x(-0.10));
        let on = [0.0, high / 2.0, at];
        small.block_turned(
            [Coat::White, Coat::Lemon, Coat::Wood][i],
            [wide, high, 0.022],
            on,
            turn,
        );
        small.block_turned(
            [Coat::Powder, CREAM, Coat::Coral][i],
            [wide - 0.06, high - 0.06, 0.030],
            on,
            turn,
        );
    }
    parts.push(small.part(shelf, id_quat()));
    parts.push(thrown(
        &[
            (0.0, 0.0),
            (0.05, 0.0),
            (0.09, 0.08),
            (0.06, 0.20),
            (0.025, 0.28),
            (0.04, 0.34),
            (0.0, 0.33),
        ],
        14,
        plus(shelf, [0.0, 0.0, 1.20]),
        Coat::Tangerine,
    ));
    let mut clock = starburst(0.46, [0.0; 3], Coat::Lemon, Coat::White);
    clock.push(slab([0.012, 0.075, 0.02], [0.0, 0.032, -0.035], Coat::Iron));
    clock.push(tipped(
        slab([0.012, 0.060, 0.02], [0.024, 0.0, -0.037], Coat::Iron),
        quat_z(FRAC_PI_2),
    ));
    parts.extend(stood(clock, [wall + deep + 0.01, FLOOR + 2.25, z], RIGHT));
    parts
}

/// The way in: a tangerine leaf with three lights, a starburst round its
/// knob, a white frame, the number and a lamp beside it.
fn entrance() -> Vec<Generator> {
    let face = -HALF[1];
    let wide = DOOR.wide - 0.12;
    let high = DOOR.head - 0.07;
    let hinge = [DOOR.x - wide / 2.0, FLOOR + 0.012, face + THICK - 0.06];
    let at = |x: f32, y: f32, z: f32| plus(hinge, [x, y, z]);
    let mut leaf = vec![slab(
        [wide, high, 0.055],
        at(wide / 2.0 + 0.005, high / 2.0, 0.0),
        Coat::Tangerine,
    )];
    for i in 0..3 {
        let [x, y] = [0.30 + 0.24 * i as f32, 1.78 - 0.24 * i as f32];
        leaf.push(slab([0.235, 0.235, 0.066], at(x, y, 0.0), Coat::White));
        leaf.push(slab([0.185, 0.185, 0.078], at(x, y, 0.0), Coat::Pane));
    }
    for z in [-0.045, 0.045] {
        leaf.extend(starburst(
            0.17,
            at(wide - 0.14, 0.98, z),
            Coat::Chrome,
            Coat::Chrome,
        ));
    }
    let mut parts = vec![hung(hinge, high, 1.0, Swing::Inward, Coat::Chrome, leaf)];
    for e in [-1.0, 1.0] {
        parts.push(slab(
            [0.12, DOOR.head + 0.02, THICK + 0.10],
            [
                DOOR.x + e * (DOOR.wide / 2.0 + 0.005),
                FLOOR + DOOR.head / 2.0 - 0.02,
                face + THICK / 2.0,
            ],
            Coat::White,
        ));
    }
    parts.push(slab(
        [DOOR.wide + 0.24, 0.10, THICK + 0.12],
        [DOOR.x, FLOOR + DOOR.head + 0.01, face + THICK / 2.0],
        Coat::White,
    ));
    parts.extend(stood(
        unlit(porch_lamp(1.9)),
        [DOOR.x + 1.02, FLOOR + 1.80, face],
        FRONT,
    ));
    parts.extend(stood(
        number_plate(Coat::Iron),
        [DOOR.x + 1.04, FLOOR + 1.35, face],
        FRONT,
    ));
    // The mat, within and without.
    parts.push(worn(
        [0.92, 0.03, 0.52],
        0.01,
        [DOOR.x, FLOOR + 0.022, face - 0.42],
        OCHRE,
    ));
    parts
}

/// `parts` whose lamp only glows: a house has four lights to give, and this
/// one wants them within.
fn unlit(mut parts: Vec<Generator>) -> Vec<Generator> {
    for part in &mut parts {
        part.light = None;
    }
    parts
}

/// A turned leg of the decade, thin at its foot, leaning out.
fn leg(top: [f32; 3], foot: [f32; 3]) -> [[f32; 4]; 2] {
    [
        [top[0], top[1], top[2], 0.022],
        [foot[0], foot[1], foot[2], 0.011],
    ]
}

/// Four such legs under something `wide` by `deep` whose underside is at
/// `high`.
fn legs([wide, deep]: [f32; 2], high: f32) -> Draw {
    let mut w = Draw::new();
    for e in [-1.0, 1.0] {
        for f in [-1.0, 1.0] {
            w.cane(
                Coat::Wood,
                &leg(
                    [
                        e * (wide / 2.0 - 0.10),
                        high + 0.01,
                        f * (deep / 2.0 - 0.08),
                    ],
                    [e * (wide / 2.0 - 0.02), 0.0, f * (deep / 2.0 - 0.01)],
                ),
            );
        }
    }
    w
}

/// A sofa with room for three, looking to the front.
fn sofa() -> Vec<Generator> {
    let wide = 2.25;
    let mut parts = vec![
        firm(slab([wide, 0.14, 0.78], [0.0, 0.25, 0.02], TEAL)),
        firm(tipped(
            cushion(
                [wide / 2.0, 0.27, 0.085],
                [0.25, 0.2],
                [6, 16],
                [0.0, 0.64, 0.37],
                TEAL,
            ),
            quat_x(0.16),
        )),
        legs([wide - 0.1, 0.80], 0.19).here(),
        seat([0.0, 0.475, -0.03], 3),
    ];
    for x in row(3, 0.70) {
        parts.push(cushion(
            [0.345, 0.075, 0.35],
            [0.4, 0.25],
            [6, 14],
            [x, 0.395, -0.05],
            Coat::Turquoise,
        ));
    }
    for e in [-1.0, 1.0] {
        parts.push(firm(cushion(
            [0.065, 0.13, 0.38],
            [0.35, 0.25],
            [6, 12],
            [e * (wide / 2.0 + 0.02), 0.46, 0.02],
            TEAL,
        )));
    }
    for (x, coat, turn) in [(-0.86, Coat::Lemon, 0.25), (0.84, Coat::Tangerine, -0.3)] {
        parts.push(tipped(
            cushion(
                [0.20, 0.19, 0.065],
                [0.6, 0.55],
                [6, 12],
                [x, 0.62, 0.20],
                coat,
            ),
            quat_mul(quat_y(turn), quat_x(0.24)),
        ));
    }
    parts
}

/// A shell of an armchair on wooden legs, and the stool for one's feet.
fn armchair() -> Vec<Generator> {
    vec![
        firm(cushion(
            [0.36, 0.10, 0.34],
            [0.5, 0.45],
            [6, 14],
            [0.0, 0.36, 0.0],
            Coat::Coral,
        )),
        firm(tipped(
            cushion(
                [0.37, 0.42, 0.075],
                [0.55, 0.45],
                [8, 14],
                [0.0, 0.78, 0.33],
                Coat::Coral,
            ),
            quat_x(0.22),
        )),
        cushion(
            [0.055, 0.15, 0.27],
            [0.5; 2],
            [6, 10],
            [-0.385, 0.50, 0.06],
            Coat::Coral,
        ),
        cushion(
            [0.055, 0.15, 0.27],
            [0.5; 2],
            [6, 10],
            [0.385, 0.50, 0.06],
            Coat::Coral,
        ),
        legs([0.66, 0.64], 0.28).here(),
        seat([0.0, 0.455, -0.02], 1),
        cushion(
            [0.25, 0.07, 0.20],
            [0.5, 0.4],
            [6, 14],
            [0.0, 0.33, -0.86],
            Coat::Coral,
        ),
        legs([0.48, 0.38], 0.28).part([0.0, 0.0, -0.86], id_quat()),
    ]
}

/// The lamp to read by: a brass rod that bends over from a heavy foot, a
/// shade like a top, and its pool of light.
fn reading_lamp() -> Vec<Generator> {
    let head = [0.0, 1.50, -0.52];
    vec![
        firm(drum(0.17, 0.045, 18, [0.0, 0.022, 0.0], Coat::Iron)),
        limb(
            &[
                [0.0, 0.03, 0.0, 0.014],
                [0.0, 1.00, 0.02, 0.013],
                [0.0, 1.55, -0.06, 0.013],
                [0.0, 1.78, -0.28, 0.012],
                [0.0, 1.70, -0.50, 0.012],
            ],
            [7, 4],
            Coat::Lemon,
        ),
        cut_round(
            &[
                (0.215, -0.06),
                (0.22, -0.055),
                (0.13, 0.13),
                (0.03, 0.21),
                (0.0, 0.21),
            ],
            20,
            head,
            Coat::Lemon,
        ),
        lit(
            boss(
                [0.085; 3],
                [8, 12],
                plus(head, [0.0, -0.01, 0.0]),
                glow([1.0, 0.76, 0.46], 1.7),
            ),
            Lamp::Bulb { over: 1.9 },
        ),
    ]
}

/// A table like a painter's palette, with what lies on it.
fn coffee_table() -> Vec<Generator> {
    let mut parts = vec![
        firm(cushion(
            [0.36, 0.028, 0.62],
            [0.35, 0.95],
            [5, 26],
            [0.0, 0.40, 0.0],
            Coat::Wood,
        )),
        legs([0.50, 0.90], 0.385).here(),
    ];
    let mut w = Draw::new();
    // Two picture papers, one open.
    w.block_turned(
        Coat::Tangerine,
        [0.20, 0.012, 0.27],
        [0.03, 0.436, 0.30],
        quat_y(0.3),
    );
    w.block_turned(
        Coat::White,
        [0.19, 0.012, 0.26],
        [0.05, 0.446, 0.27],
        quat_y(-0.15),
    );
    w.block_turned(
        Coat::Turquoise,
        [0.15, 0.008, 0.12],
        [0.05, 0.4535, 0.29],
        quat_y(-0.15),
    );
    for e in [-1.0, 1.0] {
        w.block_turned(
            Coat::White,
            [0.155, 0.006, 0.21],
            [-0.02 + e * 0.072, 0.442, -0.30],
            quat_z(e * 0.10),
        );
    }
    parts.push(w.here());
    parts.extend(mug([0.18, 0.427, -0.02], Coat::Lemon));
    parts.extend(mug([-0.17, 0.427, 0.06], Coat::Turquoise));
    parts
}

/// A mug standing on `foot`, with something in it.
fn mug(foot: [f32; 3], coat: Coat) -> Vec<Generator> {
    let mut w = Draw::new();
    w.drum(coat, [0.040, 0.09], [0.0, 0.045, 0.0], id_quat(), 0.0);
    w.drum(
        Coat::Wood,
        [0.033, 0.01],
        [0.0, 0.0875, 0.0],
        id_quat(),
        0.0,
    );
    w.ring(
        coat,
        &arc([0.048, 0.048], 0.024, [0.0, TAU * 7.0 / 8.0], 7),
        0.010,
        0.012,
        0.0,
    );
    vec![w.part(foot, quat_y(foot[2] * 9.0))]
}

/// The television on its legs, its aerial like a rabbit's ears, in the
/// corner. Somebody forgot it: it glows to itself.
fn television() -> Vec<Generator> {
    let mut parts = vec![
        firm(slab([0.92, 0.62, 0.42], [0.0, 0.62, 0.0], Coat::Wood)),
        legs([0.86, 0.40], 0.31).here(),
        cushion(
            [0.285, 0.215, 0.035],
            [0.35, 0.35],
            [8, 20],
            [-0.11, 0.64, -0.200],
            glow([0.16, 0.34, 0.40], 0.55),
        ),
    ];
    let mut w = Draw::new();
    w.block(CREAM, [0.68, 0.52, 0.02], [-0.11, 0.64, -0.215]);
    w.block(Coat::Lemon, [0.14, 0.24, 0.02], [0.335, 0.55, -0.214]);
    for y in [0.76, 0.84] {
        w.coin(Coat::Chrome, [0.032, 0.04], [0.335, y, -0.225]);
    }
    for e in [-1.0, 1.0] {
        w.rod(
            Coat::Chrome,
            [0.0, 0.95, 0.05],
            [e * 0.34, 1.42, 0.10],
            0.006,
            0.0,
        );
    }
    parts.push(w.here());
    parts.push(boss(
        [0.09, 0.04, 0.07],
        [6, 12],
        [0.0, 0.94, 0.05],
        Coat::Iron,
    ));
    parts
}

/// The open shelves between the room and the kitchen, seen from both sides,
/// 1.8 m along X: books, a wireless, a globe, a ship, something green.
fn shelves() -> Vec<Generator> {
    let wide = 1.80;
    let high = 1.86;
    let mut parts = vec![
        // What one walks into: its two ends and its foot.
        firm(slab([wide, 0.34, 0.34], [0.0, 0.29, 0.0], Coat::Wood)),
        legs([wide, 0.34], 0.13).here(),
    ];
    for e in [-1.0, 0.0, 1.0] {
        parts.push(firm(slab(
            [0.035, high - 0.45, 0.30],
            [e * (wide / 2.0 - 0.02), (high + 0.45) / 2.0, 0.0],
            CREAM,
        )));
    }
    let boards = [0.86, 1.30, high];
    for y in boards {
        parts.push(firm(slab(
            [wide + 0.02, 0.035, 0.34],
            [0.0, y, 0.0],
            Coat::Wood,
        )));
    }
    for (x, coat) in [(-0.45, Coat::Turquoise), (0.45, Coat::Lemon)] {
        for z in [-0.172, 0.172] {
            parts.push(slab([0.80, 0.27, 0.02], [x, 0.29, z], coat));
        }
    }
    let mut books = Draw::new();
    let paints = [
        Coat::Coral,
        Coat::Powder,
        Coat::Lemon,
        Coat::White,
        Coat::Mint,
        Coat::Iron,
        Coat::Tangerine,
    ];
    for (from, y, n) in [(-0.84, 0.46, 9), (0.08, 0.8775, 8), (-0.50, 1.3175, 8)] {
        let mut x = from;
        for i in 0..n {
            let thick = 0.032 + 0.014 * ((i * 3) % 4) as f32 / 3.0;
            let tall = 0.21 + 0.018 * ((i * 5) % 7) as f32;
            books.block(
                paints[(i * 2 + n) % 7],
                [thick, tall, 0.17],
                [x + thick / 2.0, y + tall / 2.0, 0.0],
            );
            x += thick + 0.003;
        }
        // The last one leans.
        books.block_turned(
            paints[n % 7],
            [0.032, 0.25, 0.17],
            [x + 0.055, y + 0.122, 0.0],
            quat_z(0.26),
        );
    }
    // The wireless.
    books.block(Coat::Mint, [0.40, 0.23, 0.18], [-0.44, 0.9925, 0.0]);
    books.block(Coat::White, [0.20, 0.15, 0.20], [-0.52, 0.9925, 0.0]);
    books.coin(Coat::Lemon, [0.055, 0.21], [-0.33, 0.9925, 0.0]);
    // A sailing boat of wood.
    books.block(Coat::Coral, [0.24, 0.05, 0.08], [0.30, 1.345, 0.0]);
    books.rod(Coat::Wood, [0.30, 1.34, 0.0], [0.30, 1.70, 0.0], 0.007, 0.0);
    books.sheet(
        Coat::White,
        &[[0.312, 1.40], [0.43, 1.40], [0.312, 1.68]],
        0.0,
    );
    books.sheet(
        Coat::Powder,
        &[[0.288, 1.40], [0.20, 1.40], [0.288, 1.60]],
        0.0,
    );
    parts.push(books.here());
    // The world, and two pots of leaves on the top.
    parts.push(boss(
        [0.13; 3],
        [8, 14],
        [0.66, 1.475, 0.0],
        Coat::Turquoise,
    ));
    parts.push(tipped(
        hoop([0.145, 0.010], [5, 18], [0.66, 1.475, 0.0], Coat::Lemon),
        quat_mul(quat_y(0.5), quat_x(FRAC_PI_2)),
    ));
    parts.push(drum(0.07, 0.03, 12, [0.66, 1.332, 0.0], Coat::Wood));
    for (x, coat) in [(-0.55, Coat::Tangerine), (0.42, Coat::White)] {
        parts.extend(stood(pot_plant(coat), [x, high + 0.0175, 0.0], x * 3.0));
    }
    parts.push(cushion(
        [0.11, 0.07, 0.08],
        [0.8; 2],
        [6, 12],
        [0.0, high + 0.075, 0.02],
        OCHRE,
    ));
    parts
}

/// A pot with long leaves that bend over, 0.5 m high.
fn pot_plant(coat: Coat) -> Vec<Generator> {
    let mut w = Draw::new();
    let mut blade = Draw::new();
    blade.petal(
        Coat::Paint([0.10, 0.27, 0.07]),
        &[
            [0.01, 0.14, 0.016],
            [0.06, 0.34, 0.030],
            [0.16, 0.44, 0.026],
            [0.28, 0.40, 0.001],
        ],
    );
    w.round(&blade, 7, 0.0);
    let mut young = Draw::new();
    young.petal(
        Coat::Paint([0.20, 0.38, 0.10]),
        &[
            [0.01, 0.14, 0.014],
            [0.04, 0.42, 0.024],
            [0.11, 0.56, 0.001],
        ],
    );
    w.round(&young, 5, 0.4);
    vec![
        cut_round(
            &[
                (0.0, 0.0),
                (0.07, 0.0),
                (0.10, 0.15),
                (0.085, 0.15),
                (0.0, 0.13),
            ],
            14,
            [0.0; 3],
            coat,
        ),
        w.here(),
    ]
}

/// The kitchen along the back wall, drawn facing the room from the middle of
/// its worktop: cupboards in mint, the sink under the window, the stove with
/// a kettle on it.
fn kitchen() -> Vec<Generator> {
    let wide = 3.20;
    let mut parts = vec![
        firm(slab([wide, 0.78, 0.56], [0.0, 0.49, 0.0], Coat::Mint)),
        firm(slab(
            [wide + 0.06, 0.045, 0.64],
            [0.0, 0.902, -0.015],
            Coat::Lemon,
        )),
        slab([wide, 0.10, 0.50], [0.0, 0.05, 0.02], Coat::Iron),
        slab([wide + 0.02, 0.24, 0.03], [0.0, 1.045, 0.275], Coat::White),
    ];
    let mut w = Draw::new();
    for (i, x) in row(5, 0.63).enumerate() {
        if i == 3 {
            continue;
        }
        w.block(Coat::White, [0.57, 0.50, 0.03], [x, 0.39, -0.285]);
        w.block(Coat::White, [0.57, 0.155, 0.03], [x, 0.755, -0.285]);
        for y in [0.60, 0.755] {
            w.block(Coat::Chrome, [0.16, 0.018, 0.03], [x, y, -0.31]);
        }
    }
    // The sink and its tap, before the window.
    w.block(Coat::Chrome, [0.60, 0.012, 0.40], [-0.32, 0.927, -0.02]);
    w.block(Coat::Iron, [0.50, 0.014, 0.30], [-0.32, 0.929, -0.02]);
    w.rod(
        Coat::Chrome,
        [-0.32, 0.92, 0.20],
        [-0.32, 1.16, 0.20],
        0.014,
        0.0,
    );
    w.rod(
        Coat::Chrome,
        [-0.32, 1.15, 0.21],
        [-0.32, 1.12, 0.00],
        0.012,
        0.0,
    );
    // The stove.
    let x = 0.63;
    w.block(Coat::White, [0.60, 0.80, 0.04], [x, 0.49, -0.285]);
    w.block(Coat::Iron, [0.42, 0.24, 0.05], [x, 0.42, -0.29]);
    w.block(Coat::Chrome, [0.46, 0.02, 0.04], [x, 0.60, -0.325]);
    for i in 0..4 {
        w.coin(
            Coat::Iron,
            [0.025, 0.05],
            [x - 0.18 + 0.12 * i as f32, 0.78, -0.31],
        );
    }
    w.block(Coat::White, [0.60, 0.014, 0.54], [x, 0.930, -0.01]);
    for (dx, dz) in [(-0.14, -0.13), (0.14, -0.13), (-0.14, 0.12), (0.14, 0.12)] {
        w.drum(
            Coat::Iron,
            [0.085, 0.016],
            [x + dx, 0.942, dz],
            id_quat(),
            0.0,
        );
    }
    // A cup towel, jars in a row, a cutting board with a loaf.
    w.block(Coat::Coral, [0.20, 0.34, 0.012], [-1.22, 0.62, -0.322]);
    for (i, r) in [0.075, 0.065, 0.055].into_iter().enumerate() {
        let high = 0.24 - 0.04 * i as f32;
        let at = [1.12 + 0.17 * i as f32, 0.925 + high / 2.0, 0.14];
        w.drum(
            [Coat::Tangerine, Coat::White, Coat::Turquoise][i],
            [r, high],
            at,
            id_quat(),
            0.0,
        );
        w.drum(
            Coat::Wood,
            [r * 0.9, 0.03],
            plus(at, [0.0, high / 2.0 + 0.01, 0.0]),
            id_quat(),
            0.0,
        );
    }
    w.block_turned(
        Coat::Wood,
        [0.34, 0.022, 0.22],
        [-1.10, 0.936, -0.04],
        quat_y(0.2),
    );
    parts.push(w.here());
    parts.push(tipped(
        cushion(
            [0.13, 0.06, 0.065],
            [0.8, 0.6],
            [6, 14],
            [-1.12, 1.0, -0.04],
            OCHRE,
        ),
        quat_y(0.2),
    ));
    // The kettle, red, and its steam.
    let kettle = [x - 0.14, 0.95, 0.12];
    parts.push(cut_round(
        &[
            (0.0, 0.0),
            (0.105, 0.0),
            (0.11, 0.05),
            (0.075, 0.14),
            (0.03, 0.165),
            (0.0, 0.18),
        ],
        16,
        kettle,
        Coat::Coral,
    ));
    let mut spout = Draw::new();
    spout.cane(
        Coat::Coral,
        &[[0.07, 0.06, 0.0, 0.026], [0.18, 0.15, 0.0, 0.014]],
    );
    spout.strap(
        Coat::Iron,
        &arc([0.0, 0.13], 0.085, [0.2, PI - 0.2], 7),
        [0.016; 2],
        0.022,
        0.0,
    );
    parts.push(spout.part(kettle, quat_y(0.5)));
    parts.push(steam(plus(kettle, [0.16, 0.17, -0.09])));
    // The cupboard on the wall beside the window.
    parts
}

/// The breath of a kettle.
fn steam(at: [f32; 3]) -> Generator {
    Emitter {
        shape: EmitterShape::Cone {
            half_angle: Fp(0.15),
            height: Fp(0.05),
        },
        rate: 5.0,
        burst: 0,
        max: 16,
        life: (1.2, 2.2),
        speed: (0.18, 0.32),
        gravity: 0.0,
        accel: [0.0, 0.06, 0.0],
        drag: 0.5,
        size: (0.05, 0.26),
        start_color: [0.95, 0.95, 0.95, 0.30],
        end_color: [0.95, 0.95, 0.95, 0.0],
        blend: ParticleBlendMode::Alpha,
        sprite: SovereignTextureConfig::Puff(SovereignPuffConfig::default()),
    }
    .at(at, 0x7EA)
}

/// The refrigerator, round-shouldered, with a drawing under a magnet.
fn fridge() -> Vec<Generator> {
    let mut parts = vec![
        firm(worn(
            [0.72, 1.62, 0.62],
            0.09,
            [0.0, 0.85, 0.0],
            Coat::Coral,
        )),
        slab([0.66, 0.06, 0.54], [0.0, 0.03, 0.0], Coat::Iron),
    ];
    let mut w = Draw::new();
    w.block(Coat::Chrome, [0.70, 0.016, 0.64], [0.0, 1.22, 0.0]);
    w.block(Coat::Chrome, [0.035, 0.26, 0.05], [-0.25, 1.05, -0.325]);
    w.block(Coat::Chrome, [0.035, 0.15, 0.05], [-0.25, 1.37, -0.325]);
    w.set(&drawing(1), [0.10, 0.80, -0.316], quat_z(0.05));
    parts.push(w.here());
    parts.push(boss(
        [0.19, 0.11, 0.16],
        [7, 14],
        [0.10, 1.72, 0.0],
        Coat::Turquoise,
    ));
    parts
}

/// One of a child's drawings, 0.34 by 0.26 about the origin: a house under
/// the sun, a cat, a flower as high as a tree, a boat.
fn drawing(which: usize) -> Draw {
    let mut w = Draw::new();
    w.block(Coat::White, [0.34, 0.26, 0.008], [0.0; 3]);
    let z = -0.0065;
    let green = Coat::Paint([0.12, 0.34, 0.08]);
    let round =
        |at: [f32; 2], r: f32, n: usize| arc(at, r, [0.0, TAU * (n - 1) as f32 / n as f32], n);
    match which {
        0 => {
            w.sheet(
                Coat::Coral,
                &[[-0.10, -0.09], [0.04, -0.09], [0.04, 0.02], [-0.10, 0.02]],
                z,
            );
            w.sheet(
                Coat::Turquoise,
                &[[-0.13, 0.02], [0.07, 0.02], [-0.03, 0.10]],
                z,
            );
            w.sheet(
                Coat::Iron,
                &[
                    [-0.05, -0.09],
                    [-0.01, -0.09],
                    [-0.01, -0.02],
                    [-0.05, -0.02],
                ],
                z - 0.004,
            );
            w.sheet(Coat::Lemon, &round([0.115, 0.075], 0.032, 9), z);
            w.sheet(
                green,
                &[
                    [-0.15, -0.11],
                    [0.15, -0.11],
                    [0.15, -0.085],
                    [-0.15, -0.095],
                ],
                z - 0.008,
            );
        }
        1 => {
            w.sheet(OCHRE, &round([-0.02, -0.03], 0.060, 10), z);
            w.sheet(OCHRE, &round([-0.02, 0.055], 0.042, 9), z - 0.004);
            for e in [-1.0, 1.0] {
                let x = -0.02 + e * 0.028;
                w.sheet(
                    OCHRE,
                    &[[x - 0.016, 0.08], [x + 0.016, 0.08], [x + e * 0.008, 0.118]],
                    z,
                );
                w.sheet(
                    Coat::Iron,
                    &round([x * 1.0 - e * 0.012, 0.06], 0.006, 6),
                    z - 0.008,
                );
            }
            w.strap(
                OCHRE,
                &[[0.03, -0.07], [0.09, -0.06], [0.11, 0.0], [0.09, 0.05]],
                [0.016, 0.010],
                0.004,
                z,
            );
        }
        2 => {
            w.strap(
                green,
                &[[0.02, -0.11], [0.01, 0.0], [0.02, 0.05]],
                [0.012; 2],
                0.004,
                z,
            );
            for i in 0..6 {
                let a = TAU * i as f32 / 6.0;
                w.sheet(
                    Coat::Flamingo,
                    &round([0.02 + 0.036 * a.cos(), 0.06 + 0.036 * a.sin()], 0.021, 7),
                    z - 0.004 * (i % 2) as f32,
                );
            }
            w.sheet(Coat::Lemon, &round([0.02, 0.06], 0.021, 8), z - 0.008);
            w.sheet(
                Coat::Powder,
                &[[-0.14, 0.07], [-0.05, 0.07], [-0.07, 0.10], [-0.12, 0.10]],
                z,
            );
        }
        _ => {
            w.sheet(
                Coat::Powder,
                &[
                    [-0.15, -0.11],
                    [0.15, -0.11],
                    [0.15, -0.045],
                    [0.05, -0.06],
                    [-0.05, -0.04],
                    [-0.15, -0.055],
                ],
                z,
            );
            w.sheet(
                Coat::Tangerine,
                &[[-0.06, -0.06], [0.06, -0.06], [0.09, -0.01], [-0.09, -0.01]],
                z - 0.004,
            );
            w.sheet(
                Coat::Iron,
                &[
                    [-0.004, -0.01],
                    [0.004, -0.01],
                    [0.004, 0.10],
                    [-0.004, 0.10],
                ],
                z - 0.008,
            );
            w.sheet(
                Coat::Lemon,
                &[[0.008, 0.005], [0.075, 0.005], [0.008, 0.095]],
                z,
            );
        }
    }
    for e in [-1.0, 1.0] {
        w.block(
            Coat::Lemon,
            [0.045, 0.022, 0.006],
            [e * 0.13, 0.127, -0.004],
        );
    }
    w
}

/// The board between the kitchen and the table, with Sunday's baking on it.
fn peninsula() -> Vec<Generator> {
    let wide = 2.05;
    let mut parts = vec![
        firm(slab([wide, 0.88, 0.34], [0.0, 0.44, 0.04], Coat::White)),
        firm(slab(
            [wide + 0.10, 0.05, 0.56],
            [0.0, 0.905, -0.02],
            Coat::Lemon,
        )),
        slab([wide + 0.02, 0.10, 0.32], [0.0, 0.05, 0.04], Coat::Iron),
    ];
    let mut w = Draw::new();
    for x in row(6, 0.335) {
        w.block(Coat::Turquoise, [0.29, 0.66, 0.02], [x, 0.49, -0.135]);
    }
    // A cake on its foot, cut; a bowl and a spoon.
    let cake = [-0.62, 0.93, 0.0];
    w.drum(
        Coat::White,
        [0.05, 0.11],
        plus(cake, [0.0, 0.055, 0.0]),
        id_quat(),
        0.0,
    );
    w.drum(
        Coat::White,
        [0.17, 0.016],
        plus(cake, [0.0, 0.118, 0.0]),
        id_quat(),
        0.0,
    );
    w.drum(
        Coat::Flamingo,
        [0.135, 0.11],
        plus(cake, [0.0, 0.18, 0.0]),
        id_quat(),
        0.0,
    );
    w.drum(
        Coat::White,
        [0.138, 0.022],
        plus(cake, [0.0, 0.245, 0.0]),
        id_quat(),
        0.0,
    );
    for (_, turn) in turns(7) {
        w.drum(
            Coat::Coral,
            [0.018, 0.03],
            plus(cake, [0.10 * turn.cos(), 0.268, 0.10 * turn.sin()]),
            id_quat(),
            0.4,
        );
    }
    parts.push(w.here());
    parts.push(cut_round(
        &[
            (0.0, 0.0),
            (0.07, 0.0),
            (0.16, 0.11),
            (0.148, 0.11),
            (0.0, 0.03),
        ],
        16,
        [0.10, 0.93, 0.0],
        Coat::Powder,
    ));
    for (i, (x, z, coat)) in [
        (0.06, 0.02, Coat::Tangerine),
        (0.14, 0.03, Coat::Lemon),
        (0.10, -0.05, Coat::Coral),
    ]
    .into_iter()
    .enumerate()
    {
        parts.push(boss(
            [0.046; 3],
            [6, 10],
            [x, 1.02 + 0.01 * i as f32, z],
            coat,
        ));
    }
    parts
}

/// The table laid for four: pancakes, juice, plates and cups.
fn breakfast() -> Vec<Generator> {
    const TOP: f32 = 0.76;
    let mut parts = vec![
        firm(cut_round(
            &[
                (0.0, 0.0),
                (0.60, 0.0),
                (0.645, 0.022),
                (0.64, 0.035),
                (0.0, 0.035),
            ],
            30,
            [0.0, TOP - 0.035, 0.0],
            Coat::White,
        )),
        // The foot of a tulip.
        thrown(
            &[
                (0.0, 0.0),
                (0.30, 0.0),
                (0.28, 0.02),
                (0.09, 0.07),
                (0.045, 0.30),
                (0.07, 0.60),
                (0.17, 0.725),
                (0.0, 0.725),
            ],
            18,
            [0.0; 3],
            Coat::White,
        ),
    ];
    let mut place = Draw::new();
    let z = -0.43;
    place.drum(
        Coat::Turquoise,
        [0.125, 0.012],
        [0.0, TOP + 0.006, z],
        id_quat(),
        0.0,
    );
    place.drum(
        Coat::White,
        [0.095, 0.012],
        [0.0, TOP + 0.011, z],
        id_quat(),
        0.0,
    );
    for (x, long) in [(-0.16, 0.15), (0.16, 0.16)] {
        place.block(Coat::Chrome, [0.014, 0.006, long], [x, TOP + 0.003, z]);
    }
    place.drum(
        OCHRE,
        [0.028, 0.10],
        [0.13, TOP + 0.05, z + 0.17],
        id_quat(),
        0.0,
    );
    let mut w = Draw::new();
    for (_, turn) in turns(4) {
        w.set(&place, [0.0; 3], quat_y(turn));
    }
    // The stack in the middle, butter and syrup on it.
    w.drum(
        Coat::White,
        [0.15, 0.014],
        [0.0, TOP + 0.007, 0.0],
        id_quat(),
        0.0,
    );
    for i in 0..6 {
        w.drum(
            [OCHRE, Coat::Paint([0.66, 0.30, 0.07])][i % 2],
            [0.110 - 0.003 * (i % 3) as f32, 0.022],
            [
                0.006 * (i % 3) as f32,
                TOP + 0.025 + 0.021 * i as f32,
                0.005 * (i % 2) as f32,
            ],
            id_quat(),
            0.0,
        );
    }
    w.block_turned(
        Coat::Lemon,
        [0.045, 0.022, 0.045],
        [0.0, TOP + 0.153, 0.0],
        quat_y(0.4),
    );
    parts.push(w.here());
    // The jug of juice.
    parts.push(cut_round(
        &[
            (0.0, 0.0),
            (0.055, 0.0),
            (0.065, 0.10),
            (0.045, 0.19),
            (0.055, 0.23),
            (0.0, 0.22),
        ],
        14,
        [0.20, TOP, 0.16],
        Coat::Tangerine,
    ));
    parts
}

/// A chair of one bent shell on four legs.
fn chair(coat: Coat) -> Vec<Generator> {
    vec![
        firm(cushion(
            [0.215, 0.028, 0.205],
            [0.5, 0.4],
            [5, 14],
            [0.0, 0.445, 0.0],
            coat,
        )),
        tipped(
            cushion(
                [0.20, 0.17, 0.022],
                [0.6, 0.6],
                [6, 14],
                [0.0, 0.74, 0.235],
                coat,
            ),
            quat_x(0.16),
        ),
        {
            let mut w = legs([0.44, 0.42], 0.425);
            for e in [-1.0, 1.0] {
                w.rod(
                    Coat::Wood,
                    [e * 0.10, 0.44, 0.17],
                    [e * 0.09, 0.70, 0.245],
                    0.011,
                    0.0,
                );
            }
            w.here()
        },
        seat([0.0, 0.475, -0.01], 1),
    ]
}

/// A saucer of white enamel with a light under it, hung over the table.
fn pendant(hook: [f32; 3], drop: f32) -> Vec<Generator> {
    let at = plus(hook, [0.0, -drop, 0.0]);
    vec![
        drum(
            0.008,
            drop,
            5,
            plus(hook, [0.0, -drop / 2.0, 0.0]),
            Coat::Iron,
        ),
        cut_round(
            &[
                (0.33, -0.07),
                (0.335, -0.06),
                (0.20, 0.06),
                (0.06, 0.12),
                (0.0, 0.14),
            ],
            24,
            at,
            Coat::Tangerine,
        ),
        lit(
            boss(
                [0.15, 0.10, 0.15],
                [8, 14],
                plus(at, [0.0, -0.04, 0.0]),
                glow([1.0, 0.76, 0.46], 1.6),
            ),
            Lamp::Bulb { over: 1.9 },
        ),
    ]
}

/// The lamp of the decade, hung in the middle of the room: a brass ball and
/// twelve arms, a little globe at the end of each, one light for them all.
fn sputnik(hook: [f32; 3], drop: f32) -> Vec<Generator> {
    let at = plus(hook, [0.0, -drop, 0.0]);
    let warm = glow([1.0, 0.76, 0.46], 1.7);
    let mut w = Draw::new();
    w.rod(Coat::Lemon, [0.0, 0.0, 0.0], [0.0, drop, 0.0], 0.009, 0.0);
    let mut globes = Vec::new();
    for (ring, n, up, long) in [(0, 5, -0.45_f32, 0.36), (1, 7, 0.28, 0.42)] {
        for i in 0..n {
            let turn = TAU * (i as f32 + 0.5 * ring as f32) / n as f32;
            let end = [
                long * up.cos() * turn.cos(),
                long * up.sin(),
                long * up.cos() * turn.sin(),
            ];
            w.rod(Coat::Lemon, [0.0; 3], end, 0.008, 0.0);
            globes.push(boss([0.042; 3], [6, 9], plus(at, end), warm.clone()));
        }
    }
    let first = globes.remove(0);
    let mut parts = vec![
        w.part(at, id_quat()),
        boss([0.075; 3], [8, 12], at, Coat::Lemon),
        lit_at(first, Lamp::Bulb { over: 2.3 }, plus(at, [0.0, -0.10, 0.0])),
    ];
    parts.extend(globes);
    parts
}

/// The dog, asleep where the fire warms it: curled up, its nose on its tail.
fn dog() -> Vec<Generator> {
    const TAWNY: Coat = Coat::Paint([0.60, 0.29, 0.09]);
    const PALE: Coat = Coat::Paint([0.84, 0.72, 0.52]);
    vec![
        limb(
            &[
                [-0.02, 0.10, 0.20, 0.100],
                [0.17, 0.12, 0.13, 0.125],
                [0.24, 0.12, -0.06, 0.120],
                [0.12, 0.12, -0.21, 0.110],
                [-0.05, 0.11, -0.25, 0.080],
            ],
            [12, 3],
            TAWNY,
        ),
        // Its head lies on its paws, the muzzle pale.
        boss([0.095, 0.080, 0.090], [8, 12], [-0.16, 0.115, -0.19], TAWNY),
        boss([0.075, 0.045, 0.050], [7, 10], [-0.25, 0.085, -0.13], PALE),
        boss([0.018; 3], [5, 7], [-0.32, 0.095, -0.095], Coat::Iron),
        cushion(
            [0.030, 0.065, 0.055],
            [1.0; 2],
            [6, 9],
            [-0.145, 0.115, -0.285],
            BEAM,
        ),
        cushion(
            [0.050, 0.060, 0.026],
            [1.0; 2],
            [6, 9],
            [-0.090, 0.120, -0.110],
            BEAM,
        ),
        limb(
            &[
                [0.02, 0.07, -0.16, 0.045],
                [-0.12, 0.04, -0.07, 0.036],
                [-0.24, 0.035, -0.02, 0.034],
            ],
            [7, 3],
            TAWNY,
        ),
        limb(
            &[
                [-0.06, 0.07, 0.24, 0.040],
                [-0.21, 0.04, 0.19, 0.030],
                [-0.29, 0.035, 0.07, 0.022],
                [-0.27, 0.035, 0.0, 0.012],
            ],
            [7, 3],
            TAWNY,
        ),
    ]
}

/// What the children left on the rug: bricks, and a train of wood.
fn toys() -> Draw {
    let mut w = Draw::new();
    let wheel = |w: &mut Draw, x: f32| {
        for e in [-1.0, 1.0] {
            w.coin(Coat::Iron, [0.035, 0.02], [x, 0.035, e * 0.058]);
        }
    };
    w.block(Coat::Coral, [0.24, 0.05, 0.09], [0.0, 0.065, 0.0]);
    w.drum(
        Coat::Turquoise,
        [0.042, 0.15],
        [-0.03, 0.13, 0.0],
        quat_z(FRAC_PI_2),
        0.0,
    );
    w.block(Coat::Turquoise, [0.07, 0.13, 0.085], [0.08, 0.155, 0.0]);
    w.block(Coat::Lemon, [0.095, 0.018, 0.105], [0.08, 0.228, 0.0]);
    w.drum(
        Coat::Lemon,
        [0.018, 0.07],
        [-0.07, 0.195, 0.0],
        id_quat(),
        0.0,
    );
    wheel(&mut w, -0.07);
    wheel(&mut w, 0.07);
    for i in 0..2 {
        let x = 0.28 + 0.23 * i as f32;
        let coat = [Coat::Lemon, Coat::Powder][i];
        w.block(coat, [0.18, 0.08, 0.09], [x, 0.08, 0.0]);
        w.block(Coat::Wood, [0.07, 0.016, 0.02], [x - 0.115, 0.06, 0.0]);
        wheel(&mut w, x - 0.05);
        wheel(&mut w, x + 0.05);
    }
    for (i, [x, y, z]) in [
        [0.05, 0.04, 0.42],
        [0.15, 0.04, 0.45],
        [0.10, 0.118, 0.43],
        [-0.16, 0.04, 0.34],
    ]
    .into_iter()
    .enumerate()
    {
        w.block_turned(
            [Coat::Tangerine, Coat::Mint, Coat::Lemon, Coat::Powder][i],
            [0.078; 3],
            [x, y, z],
            quat_y(0.5 * i as f32),
        );
    }
    w
}

/// Everything in the room.
fn furniture() -> Vec<Generator> {
    let on = |x: f32, z: f32| [x, FLOOR + 0.012, z];
    let mut parts = Vec::new();
    // Before the fire.
    let rug = on(-2.35, 0.10);
    parts.push(drum(1.42, 0.022, 32, rug, CREAM));
    parts.push(drum(1.24, 0.030, 32, rug, Coat::Tangerine));
    parts.push(drum(1.08, 0.037, 32, rug, CREAM));
    parts.push(drum(0.55, 0.043, 28, rug, Coat::Turquoise));
    parts.extend(stood(sofa(), on(-1.25, 0.15), LEFT));
    parts.extend(stood(coffee_table(), plus(rug, [0.0, 0.0, 0.05]), 0.12));
    parts.extend(stood(armchair(), on(-2.85, -2.05), PI + 0.35));
    parts.extend(burning(stood(reading_lamp(), on(-3.55, -2.45), PI - 0.75)));
    parts.extend(stood(television(), on(-3.62, 2.35), -0.85));
    parts.push(toys().part(plus(rug, [0.55, 0.02, -1.35]), quat_y(0.5)));
    parts.extend(stood(shelves(), on(0.72, 1.92), FRAC_PI_2));

    // The kitchen and the table.
    let back = HALF[1] - THICK;
    parts.extend(stood(kitchen(), on(2.62, back - 0.30), FRONT));
    parts.extend(stood(fridge(), on(3.96, 1.72), LEFT));
    parts.extend(stood(peninsula(), on(3.28, 0.62), FRONT));
    let table = on(2.85, -1.45);
    parts.extend(stood(breakfast(), table, FRAC_PI_2 / 2.0));
    for (i, (_, turn)) in turns(4).enumerate() {
        let turn = turn + FRAC_PI_2 / 2.0;
        let coat = [Coat::Turquoise, Coat::Lemon, Coat::Coral, Coat::Mint][i];
        // Its back to the room, and drawn up as far as one sits.
        let out = 0.80;
        parts.extend(stood(
            chair(coat),
            plus(table, [out * turn.sin(), 0.0, out * turn.cos()]),
            turn,
        ));
    }
    let over = [-1.75, FLOOR + under(-1.75) + 0.01, -0.75];
    parts.extend(burning(sputnik(over, 0.72)));
    parts.extend(stood(dog(), on(-3.05, 0.95), 0.6));
    let hook = [table[0], FLOOR + under(table[0]) + 0.01, table[2]];
    parts.extend(burning(pendant(hook, 1.05)));

    // The drawings, on the wall between the window and the fridge, and a
    // ladder of pencil strokes: how tall they were.
    let wall = HALF[0] - THICK - 0.005;
    for (i, [z, y, lean]) in [
        [0.02, 1.62, 0.05],
        [0.42, 1.58, -0.04],
        [0.02, 1.28, -0.03],
        [0.42, 1.24, 0.06],
    ]
    .into_iter()
    .enumerate()
    {
        let which = [0, 2, 3, 0][i];
        if i == 3 {
            continue;
        }
        parts.push(drawing(which).part(
            [wall, FLOOR + y, z],
            quat_mul(quat_y(FRAC_PI_2), quat_z(lean)),
        ));
    }
    // A picture over the television, and one by the door: two shapes each.
    let mut art = Draw::new();
    art.block(Coat::Wood, [0.94, 0.66, 0.035], [0.0; 3]);
    art.block(CREAM, [0.86, 0.58, 0.045], [0.0; 3]);
    art.sheet(
        Coat::Turquoise,
        &arc([-0.16, 0.02], 0.19, [0.0, TAU * 15.0 / 16.0], 16),
        -0.025,
    );
    art.sheet(
        Coat::Tangerine,
        &[[-0.05, -0.20], [0.30, -0.12], [0.16, 0.20]],
        -0.028,
    );
    art.sheet(
        Coat::Lemon,
        &arc([0.17, 0.12], 0.075, [0.0, TAU * 9.0 / 10.0], 10),
        -0.031,
    );
    art.sheet(
        Coat::Iron,
        &[
            [-0.36, -0.205],
            [0.36, -0.235],
            [0.36, -0.222],
            [-0.36, -0.193],
        ],
        -0.034,
    );
    parts.push(art.part([-0.10, FLOOR + 1.62, back - 0.015], id_quat()));
    // Coats on their hooks by the door.
    let mut hooks = Draw::new();
    hooks.block(Coat::Wood, [0.85, 0.10, 0.03], [0.0; 3]);
    for (i, x) in row(3, 0.27).enumerate() {
        hooks.coin(
            [Coat::Lemon, Coat::Coral, Coat::Turquoise][i],
            [0.035, 0.07],
            [x, 0.0, -0.03],
        );
    }
    hooks.stump(
        Coat::Lemon,
        [0.36, 0.66, 0.11],
        [-0.27, -0.36, -0.07],
        id_quat(),
        0.5,
    );
    hooks.stump(
        Coat::Coral,
        [0.22, 0.34, 0.09],
        [0.0, -0.20, -0.06],
        id_quat(),
        0.35,
    );
    parts.push(hooks.part([1.50, FLOOR + 1.66, -HALF[1] + THICK + 0.018], quat_y(PI)));
    parts
}

/// The stand on the lawn where the children sell lemonade: a striped awning
/// on two posts, a painted lemon for a sign, a jug and glasses.
fn lemonade_stand() -> Vec<Generator> {
    let mut parts = vec![
        firm(slab([1.20, 0.74, 0.46], [0.0, 0.37, 0.0], Coat::White)),
        firm(slab([1.30, 0.04, 0.56], [0.0, 0.76, 0.0], Coat::Wood)),
    ];
    let mut w = Draw::new();
    for x in row(4, 0.30) {
        w.block(Coat::Mint, [0.14, 0.70, 0.01], [x, 0.37, -0.234]);
    }
    for e in [-1.0, 1.0] {
        w.block(Coat::White, [0.045, 1.70, 0.045], [e * 0.58, 0.90, 0.21]);
    }
    for i in 0..7 {
        let x = 0.20 * (i as f32 - 3.0);
        let coat = [Coat::Lemon, Coat::White][i % 2];
        w.block_turned(coat, [0.20, 0.014, 0.80], [x, 1.70, -0.10], quat_x(-0.28));
        w.sheet(
            coat,
            &[
                [x - 0.10, 1.59],
                [x + 0.10, 1.59],
                [x + 0.10, 1.50],
                [x, 1.45],
                [x - 0.10, 1.50],
            ],
            -0.478,
        );
    }
    // The sign: a lemon and its leaf on a board.
    w.block(Coat::White, [0.50, 0.40, 0.03], [0.0, 0.44, -0.252]);
    let lemon: Vec<[f32; 2]> = (0..14)
        .map(|i| {
            let a = TAU * i as f32 / 14.0;
            let r = if i % 7 == 0 { 0.165 } else { 0.115 };
            [r * a.cos() * 1.05, 0.43 + 0.115 * a.sin()]
        })
        .collect();
    w.sheet(Coat::Lemon, &lemon, -0.270);
    w.sheet(
        Coat::Paint([0.12, 0.34, 0.08]),
        &[[0.05, 0.53], [0.11, 0.60], [0.20, 0.59], [0.13, 0.535]],
        -0.272,
    );
    for (i, x) in [0.10, 0.24, 0.38].into_iter().enumerate() {
        w.drum(
            Coat::Lemon,
            [0.032, 0.10],
            [x, 0.83, -0.05 + 0.06 * (i % 2) as f32],
            id_quat(),
            0.0,
        );
    }
    parts.push(w.here());
    parts.push(cut_round(
        &[
            (0.0, 0.0),
            (0.09, 0.0),
            (0.10, 0.16),
            (0.07, 0.25),
            (0.085, 0.29),
            (0.0, 0.28),
        ],
        14,
        [-0.26, 0.78, 0.0],
        Coat::Lemon,
    ));
    parts
}

/// The garden at the house's foot.
fn garden() -> Vec<Generator> {
    let front = -HALF[1];
    let mut parts = Vec::new();
    // A bench of redwood slats under the kitchen's window.
    let mut slats = Draw::new();
    for i in 0..4 {
        slats.block(
            Coat::Wood,
            [1.90, 0.035, 0.085],
            [0.0, 0.445, -0.16 + 0.105 * i as f32],
        );
    }
    for e in [-1.0, 1.0] {
        slats.block(Coat::Iron, [0.05, 0.43, 0.34], [e * 0.70, 0.215, 0.0]);
    }
    let bench = [3.0, FLOOR, front - 0.40];
    parts.push(slats.part(bench, id_quat()));
    parts.push(firm(slab(
        [1.86, 0.04, 0.36],
        plus(bench, [0.0, 0.415, 0.0]),
        Coat::Wood,
    )));
    parts.push(seat(plus(bench, [0.0, 0.463, 0.0]), 3));
    parts.extend(stood(lemonade_stand(), [-2.35, 0.0, -4.85], 0.12));
    parts.extend(stood(screen(1.15, 1.72), [4.62, 0.075, -4.02], RIGHT + 0.0));
    parts.extend(tub(0.27, [1.72, FLOOR, front - 0.42]));
    for (i, x) in [-4.0, -3.25, -1.35].into_iter().enumerate() {
        parts.push(ball([0.36, 0.30, 0.33][i], [x, -0.02, front - 0.48]));
    }
    for (x, r) in [(-3.2, 0.34), (-1.1, 0.30), (0.3, 0.36)] {
        parts.push(ball(r, [x, -0.02, -front + 0.46]));
    }
    // The Sunday paper, rolled up where it was thrown, a band round it.
    let mut paper = Draw::new();
    let along = quat_x(FRAC_PI_2);
    paper.drum(Coat::White, [0.036, 0.34], [0.0; 3], along, 0.0);
    paper.drum(Coat::Tangerine, [0.038, 0.03], [0.0; 3], along, 0.0);
    parts.push(paper.part([0.72, FLOOR + 0.036, front - 0.62], quat_y(0.5)));
    // And the milk, two bottles of it.
    for (x, z) in [(1.32, -0.24), (1.43, -0.19)] {
        parts.push(cut_round(
            &[
                (0.0, 0.0),
                (0.040, 0.0),
                (0.042, 0.15),
                (0.022, 0.20),
                (0.025, 0.25),
                (0.0, 0.25),
            ],
            12,
            [x, FLOOR, front + z],
            Coat::White,
        ));
    }
    parts.extend(flamingo(Neck::High, [-4.35, 0.0, -4.25], 0.5, 1.0));
    parts.extend(flamingo(Neck::Feeding, [-3.75, 0.0, -4.55], 2.5, 1.0));
    parts.extend(can(0.24, 0.72, [4.98, 0.0, 1.9], Coat::Tin));
    parts.extend(can(0.24, 0.72, [4.98, 0.0, 2.5], Coat::Tin));
    parts
}

fn build_tree() -> Generator {
    let [x, z] = HALF;
    // The slab the house stands on, and runs out before its door.
    let sole = firm(slab(
        [2.0 * x + 0.20, FLOOR + 0.05, 2.0 * z + 0.20],
        [0.0, (FLOOR - 0.05) / 2.0 - 0.01, 0.0],
        Coat::Stone,
    ));
    let porch = [5.15, 1.40];
    let mut parts = vec![
        footing(2.0 * x, 2.0 * z, [0.0, 0.0], CLEARANCE),
        footing(porch[0] - 0.1, porch[1], [2.15, -z - 0.6], CLEARANCE),
        firm(slab(
            [porch[0], FLOOR + 0.04, porch[1]],
            [2.15, (FLOOR - 0.04) / 2.0, -z - porch[1] / 2.0 + 0.10],
            Coat::Terrazzo,
        )),
        slab(
            [2.0 * (x - THICK), 0.02, 2.0 * (z - THICK) + 0.04],
            [0.0, FLOOR, 0.0],
            oak(),
        ),
        // The kitchen's own floor.
        slab(
            [3.40, 0.02, 2.55],
            [x - THICK - 1.69, FLOOR + 0.005, z - THICK - 1.26],
            lino(),
        ),
    ];
    parts.extend(stood(
        stoop(FLOOR, 1.9, Coat::Stone),
        [DOOR.x, 0.0, -z - porch[1] + 0.10],
        FRONT,
    ));
    parts.extend(walls());
    parts.extend(roof());
    parts.extend(burning(hearth()));
    parts.extend(entrance());
    parts.extend(stood(
        vec![curtains(&PICTURE, OCHRE), curtains(&KITCHEN, Coat::Lemon)],
        [0.0, FLOOR - 0.02, -z],
        FRONT,
    ));
    parts.extend(stood(
        vec![curtains(&GARDEN, OCHRE)],
        [0.0, FLOOR - 0.02, z],
        REAR,
    ));
    parts.extend(furniture());
    parts.extend(garden());
    parts.push(keeper(
        [2.75, FLOOR, 1.45],
        1.0,
        ThemeArchetype::Suburban,
        0x5D4,
    ));
    nest(sole, bind_tight(massed(parts)))
}
