//! Raven inn - a Gothic-horror secondary one walks into (#2174). Nothing of
//! it stands straight: the upper storey leans out over the door on its
//! brackets and a little to one side as well, the slates droop at the eaves,
//! the chimney has thought better of it twice on its way up. An iron raven
//! swings in a ring over the step, and the leaded windows are warm.
//!
//! Within it is snug, and not quite right. A fire burns in a pointed hearth
//! a little too green. The tall clock's hands go backwards. A gentleman in
//! a gilt frame has a raven's head, and the raven on the stand by the fire
//! is stuffed, surely - but it turns its head to whoever comes near. Candles
//! in bottles, wing chairs, and somebody's scythe left with the coats.

use std::f32::consts::{FRAC_PI_2, PI};

use crate::items::fx::fire::{Fire, as_smoke};
use crate::items::indoors::{
    Joinery, OVER, Opening, Swing, Wall, burning, hung, keeper, massed, pane, ringed, row, stoop,
};
use crate::items::solarpunk::plants::{Garden, Plant};
use crate::items::util::{
    attach, boss, carried, cushion, drum, finish, firm, footing, glow, hoop, id_quat, jitter, limb,
    plus, quat_mul, quat_x, quat_y, quat_z, round_x, seat, slab, tipped, turning, windblown,
    window_card,
};
use crate::making::light::{Lamp, lit};
use crate::making::{Emitter, bind_tight};
use crate::pds::{
    EmitterShape, Fp, Fp3, Fp4, Generator, ParticleBlendMode, SovereignMaterialSettings,
    SovereignPuffConfig, SovereignTextureConfig, SpinTerm,
};
use crate::seeded::ThemeArchetype;
use crate::{CatalogueEntry, Footprint, StructureRole};

use super::coats::{Coat, boards, render};
use super::haunts::{ivy, lantern, raven};
use super::stonework::{Window, door_of, rakes, windows_in};
use super::tracery::{Arch, P, Tracery};

/// The floor over the ground; the room's half width, its front, its far wall
/// and its ceiling; how thick the walls are.
const FLOOR: f32 = 0.38;
const SIDE: f32 = 3.50;
const NEAR: f32 = -2.00;
const FAR: f32 = 3.20;
const HIGH: f32 = 2.95;
const THICK: f32 = 0.40;
const FRONT: f32 = NEAR - THICK;
const BACK: f32 = FAR + THICK;
/// The doorway under its point, and where the windows are.
const DOOR: Arch = Arch {
    half: 0.70,
    spring: 1.72,
    sharp: 1.0,
};
const WINDOW: Opening = Opening::window(0.0, 1.50, [0.98, 2.16]);
/// Where the fire is on the left wall.
const HEARTH: f32 = 0.95;

pub struct RavenInn;

impl CatalogueEntry for RavenInn {
    fn slug(&self) -> &'static str {
        "raven_inn"
    }
    fn name(&self) -> &'static str {
        "Raven Inn"
    }
    fn description(&self) -> &'static str {
        "Crooked inn one walks into: leaded windows, candles in bottles, a clock that runs backwards, a fire a little too green and a stuffed raven that is surely only stuffed."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::GothicHorror]
    }
    fn prosperity_band(&self) -> crate::seeded::ProsperityBand {
        super::GOTHIC_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 6.3,
            min_spawn_dist: 30.0,
        }
    }
    fn walk_in(&self) -> Option<f32> {
        Some(FLOOR - OVER)
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

// ---------------------------------------------------------------------------
// What it is put together from
// ---------------------------------------------------------------------------

/// The inn's own paints, flat, for what is small: dark polished wood, worn
/// velvet in two colours, brass, bottle glass and the paper on the walls.
fn walnut() -> SovereignMaterialSettings {
    finish([0.115, 0.050, 0.028], 0.55, 0.0)
}
fn velvet() -> SovereignMaterialSettings {
    finish([0.270, 0.022, 0.034], 0.9, 0.0)
}
fn moleskin() -> SovereignMaterialSettings {
    finish([0.060, 0.150, 0.115], 0.9, 0.0)
}
fn brass() -> SovereignMaterialSettings {
    finish([0.55, 0.36, 0.12], 0.38, 0.7)
}
fn paper() -> SovereignMaterialSettings {
    render(
        [0.105, 0.310, 0.265],
        [0.070, 0.215, 0.190],
        [0.9, 9.0, 0.6],
    )
}
fn bottle(i: usize) -> SovereignMaterialSettings {
    const GLASS: [[f32; 3]; 4] = [
        [0.035, 0.110, 0.045],
        [0.160, 0.050, 0.014],
        [0.030, 0.050, 0.130],
        [0.170, 0.014, 0.030],
    ];
    finish(GLASS[i % GLASS.len()], 0.12, 0.1)
}

/// The green of the fire.
const GREEN: [f32; 3] = [0.62, 1.0, 0.36];

fn on(x: f32, up: f32, z: f32) -> [f32; 3] {
    [x, FLOOR + up, z]
}

/// A straight round bar from `a` to `b`, `ra` and `rb` thick.
fn rod(
    a: [f32; 3],
    b: [f32; 3],
    [ra, rb]: [f32; 2],
    coat: impl Into<SovereignMaterialSettings>,
) -> Generator {
    limb(
        &[[a[0], a[1], a[2], ra], [b[0], b[1], b[2], rb]],
        [10, 2],
        coat,
    )
}

/// A bottle standing on `foot`, `h` high.
fn flask(foot: [f32; 3], h: f32, coat: SovereignMaterialSettings) -> Vec<Generator> {
    let r = h * 0.17;
    ringed(
        &[(r, 0.0), (r, 0.58 * h), (0.36 * r, 0.76 * h), (0.36 * r, h)],
        10,
        foot,
        coat,
    )
}

/// A candle stuck in a bottle, wax run down its neck; `lamp` where it is one
/// that lights the place.
fn bottled(foot: [f32; 3], i: usize, lamp: Option<Lamp>) -> Vec<Generator> {
    let h = 0.24 + 0.03 * jitter(i, 3);
    let up = |y: f32| plus(foot, [0.0, y, 0.0]);
    let long = 0.10 + 0.04 * jitter(i, 5).abs();
    let mut parts = flask(foot, h, bottle(i));
    parts.push(rod(up(h - 0.01), up(h + long), [0.019, 0.017], Coat::Wax));
    parts.push(rod(up(h * 0.80), up(h + 0.02), [0.034, 0.018], Coat::Wax));
    let turn = 2.1 * i as f32;
    let side = [0.030 * turn.cos(), 0.0, 0.030 * turn.sin()];
    parts.push(rod(
        plus(up(h * 0.48), side),
        plus(up(h * 0.86), side.map(|v| v * 0.6)),
        [0.008, 0.016],
        Coat::Wax,
    ));
    let flame = boss(
        [0.016, 0.040, 0.016],
        [6, 8],
        up(h + long + 0.032),
        Coat::Candle,
    );
    parts.push(match lamp {
        Some(lamp) => lit(flame, lamp),
        None => flame,
    });
    parts
}

// ---------------------------------------------------------------------------
// The ground floor
// ---------------------------------------------------------------------------

/// A casement in a hole of a wall whose face is z = 0, its middle at `x`:
/// leaded panes in a black frame that was hung by eye.
fn casement(x: f32, lean: f32) -> Vec<Generator> {
    let [wide, tall] = WINDOW.size();
    let y = WINDOW.middle()[1];
    let mut parts = vec![pane(
        [x, y, THICK * 0.5],
        [wide, tall],
        window_card([0.035, 0.035, 0.040], 7, 6, 0.16, 0.02),
    )];
    let oak: SovereignMaterialSettings = Coat::Wood.into();
    let mut frame = vec![
        slab(
            [wide + 0.36, 0.17, 0.14],
            [0.0, tall / 2.0 + 0.05, 0.0],
            oak.clone(),
        ),
        slab(
            [wide + 0.30, 0.13, 0.20],
            [0.0, -tall / 2.0 - 0.04, -0.02],
            oak.clone(),
        ),
        slab([0.08, tall + 0.04, 0.09], [0.0, 0.0, 0.03], oak.clone()),
    ];
    for e in [-1.0, 1.0] {
        frame.push(slab(
            [0.15, tall + 0.08, 0.12],
            [e * (wide / 2.0 + 0.05), 0.0, 0.0],
            oak.clone(),
        ));
    }
    parts.extend(carried(frame, [x, y, -0.03], quat_z(lean), 1.0));
    // And within.
    for (size, at) in [
        (
            [wide + 0.26, 0.11, 0.06],
            [x, y + tall / 2.0 + 0.045, THICK + 0.02],
        ),
        (
            [wide + 0.30, 0.06, 0.20],
            [x, y - tall / 2.0 - 0.01, THICK + 0.03],
        ),
        ([0.10, tall, 0.05], [x - wide / 2.0 - 0.04, y, THICK + 0.02]),
        ([0.10, tall, 0.05], [x + wide / 2.0 + 0.04, y, THICK + 0.02]),
    ] {
        parts.push(slab(size, at, walnut()));
    }
    parts
}

/// The four walls of grey stone, papered within over an oxblood dado.
fn walls() -> Vec<Generator> {
    let wide = 2.0 * (SIDE + THICK);
    let tall = HIGH + 0.25;
    let at = |x: f32| Opening { x, ..WINDOW };
    let door = Opening::door(0.0, 2.0 * DOOR.half, DOOR.apex());
    let mut front = Wall {
        wide,
        tall,
        thick: THICK,
        openings: &[at(-2.28), door, at(2.28)],
    }
    .of(Coat::Stone, paper());
    front.extend(casement(-2.28, 0.045));
    front.extend(casement(2.28, -0.035));
    front.push(doorway());
    let mut parts = carried(front, on(0.0, 0.0, FRONT), id_quat(), 1.0);
    let mut back = Wall {
        wide,
        tall,
        thick: THICK,
        openings: &[at(2.30)],
    }
    .of(Coat::Stone, paper());
    back.extend(casement(2.30, 0.03));
    parts.extend(carried(back, on(0.0, 0.0, BACK), quat_y(PI), 1.0));
    for e in [-1.0, 1.0] {
        let window = at(-0.95);
        let openings: &[Opening] = if e > 0.0 { &[window] } else { &[] };
        let mut side = Wall {
            wide: FAR - NEAR,
            tall,
            thick: THICK,
            openings,
        }
        .of(Coat::Stone, paper());
        if e > 0.0 {
            side.extend(casement(-0.95, -0.03));
        }
        parts.extend(carried(
            side,
            on(e * (SIDE + THICK), 0.0, (NEAR + FAR) / 2.0),
            quat_y(-e * FRAC_PI_2),
            1.0,
        ));
    }
    // The dado and its rail, and the boards the floor is laid with.
    let mut dado = |size: [f32; 3], x: f32, z: f32| {
        parts.push(firm(slab(
            [size[0], 0.92, size[2]],
            on(x, 0.46, z),
            Coat::Oxblood(0.16),
        )));
        let rail = [size[0], 0.07, size[2]].map(|v| if v < 0.1 { v + 0.05 } else { v });
        parts.push(slab(
            [rail[0], 0.07, rail[2]],
            on(x, if size[0] < 0.1 { 0.957 } else { 0.945 }, z),
            walnut(),
        ));
    };
    let long = SIDE - DOOR.half - 0.10;
    for e in [-1.0, 1.0] {
        let x = e * (SIDE - long / 2.0);
        dado([long, 0.0, 0.05], x, NEAR + 0.02);
        dado(
            [0.05, 0.0, FAR - NEAR - 0.06],
            e * (SIDE - 0.02),
            (NEAR + FAR) / 2.0,
        );
    }
    dado([2.0 * SIDE - 0.06, 0.0, 0.05], 0.0, FAR - 0.02);
    parts.push(firm(slab(
        [2.0 * SIDE + 0.04, 0.12, FAR - NEAR + 0.04],
        on(0.0, -0.045, (NEAR + FAR) / 2.0),
        boards([0.25, 0.155, 0.095], 0.24),
    )));
    parts.push(firm(slab(
        [2.0 * SIDE + 0.04, 0.14, FAR - NEAR + 0.04],
        on(0.0, HIGH + 0.07, (NEAR + FAR) / 2.0),
        boards([0.34, 0.27, 0.19], 0.30),
    )));
    // Beams that have sagged, each its own way.
    for (i, x) in [-2.45, -0.85, 0.80, 2.45].into_iter().enumerate() {
        let beam = slab(
            [0.20, 0.24, FAR - NEAR + 0.10],
            on(x, HIGH - 0.10, (NEAR + FAR) / 2.0),
            walnut(),
        );
        let sag = [0.011, -0.014, 0.012, -0.009][i];
        parts.push(tipped(
            beam,
            quat_mul(quat_x(sag), quat_z(0.06 * jitter(i, 4))),
        ));
    }
    parts
}

/// The pointed head of the doorway and the mouldings round it, for a wall
/// whose face is z = 0.
fn doorway() -> Generator {
    let mut t = Tracery::new();
    let apex = DOOR.apex();
    for e in [-1.0, 1.0] {
        // The stone between the point and the square hole, lined where it
        // shows.
        let head = DOOR.head(4);
        let arch: Vec<P> = if e > 0.0 {
            head[..5].to_vec()
        } else {
            head[4..].to_vec()
        };
        let out = e * (DOOR.half + 0.01);
        let mut stone = arch.clone();
        let mut corner = vec![[0.0, apex + 0.01], [out, apex + 0.01], [out, DOOR.spring]];
        if e < 0.0 {
            corner.reverse();
        }
        stone.extend(corner);
        stone.reverse();
        let faces = [0.01, THICK - 0.01];
        for face in faces {
            t.plate(Coat::Trim, &stone, face);
        }
        t.edge(Coat::Trim, &arch, faces);
    }
    let round = |by: f32| -> Vec<P> {
        let arch = Arch {
            half: DOOR.half + by,
            ..DOOR
        };
        let mut path = vec![[arch.half, 0.0]];
        path.extend(arch.head(6));
        path.push([-arch.half, 0.0]);
        path
    };
    t.roll(Coat::Trim, &round(0.08), 0.13, -0.01, false);
    t.roll(Coat::Trim, &round(0.24), 0.10, -0.03, false);
    t.at([0.0; 3])
}

/// The two leaves of the door, shut: oxblood boards, scrolled hinges, a
/// little amber window in each.
fn door() -> Vec<Generator> {
    let z = FRONT + 0.20;
    [-1.0, 1.0]
        .into_iter()
        .map(|e: f32| {
            let hinge = on(e * (DOOR.half - 0.012), 0.02, z);
            let arch = Arch {
                half: DOOR.half - 0.016,
                spring: DOOR.spring - 0.03,
                ..DOOR
            };
            let mut leaf = vec![door_of(Coat::Oxblood(0.17), arch, -e).at(hinge)];
            // One pane through the boards, and the irons round it on both
            // faces.
            leaf.push(slab(
                [0.16, 0.28, 0.13],
                plus(hinge, [-e * 0.34, 1.62, 0.035]),
                Coat::Amber,
            ));
            for z in [-0.012, 0.082] {
                leaf.push(slab(
                    [0.22, 0.34, 0.02],
                    plus(hinge, [-e * 0.34, 1.62, z]),
                    Coat::Iron,
                ));
            }
            leaf.push(slab(
                [0.018, 0.30, 0.138],
                plus(hinge, [-e * 0.34, 1.62, 0.035]),
                Coat::Iron,
            ));
            hung(hinge, 2.05, -e, Swing::Inward, Coat::Iron, leaf)
        })
        .collect()
}

// ---------------------------------------------------------------------------
// Over it
// ---------------------------------------------------------------------------

/// The upper storey: its half width, its front and back and its height, on
/// a floor of its own that leans.
const UP: f32 = 4.20;
const UP_Z: [f32; 2] = [-2.95, 3.75];
const STOREY: f32 = 2.35;
const PEAK: f32 = 4.60;
const LEAN: f32 = 0.052;

/// The storey that hangs out over the street, its gable and the roof: all in
/// a frame of its own, and that frame put down crooked.
fn upper() -> Vec<Generator> {
    let [front, back] = UP_Z;
    let middle = (front + back) / 2.0;
    let deep = back - front;
    let plaster = render([0.52, 0.48, 0.38], [0.36, 0.34, 0.27], [0.6, 5.0, 1.4]);
    let mut parts = vec![firm(slab(
        [2.0 * UP, STOREY, deep],
        [0.0, STOREY / 2.0, middle],
        plaster,
    ))];
    let black: SovereignMaterialSettings = finish([0.060, 0.045, 0.036], 0.9, 0.0);
    // Timbers on a face `long` wide, its plane at z = 0.
    let frame = |long: f32, studs: &[f32], braces: &[(f32, f32)]| {
        let mut parts = Vec::new();
        for (y, h, out) in [(0.05, 0.30, 0.10), (STOREY - 0.06, 0.24, 0.08)] {
            parts.push(slab(
                [long + 0.14, h, 0.16],
                [0.0, y, 0.08 - out],
                black.clone(),
            ));
        }
        for &x in studs {
            let stud = slab([0.19, STOREY, 0.10], [x, STOREY / 2.0, 0.0], black.clone());
            parts.push(tipped(stud, quat_z(0.02 * (3.0 * x).sin())));
        }
        for &(x, e) in braces {
            let at = |x: f32, y: f32| [x, y, 0.0];
            let brace = slab([0.15, 2.05, 0.09], at(x, 1.12), black.clone());
            parts.push(tipped(brace, quat_z(e * 0.46)));
        }
        parts
    };
    let studs = [-4.10, -2.95, -1.20, 1.20, 2.95, 4.10];
    parts.extend(carried(
        frame(2.0 * UP, &studs, &[(-3.52, -1.0), (3.52, 1.0)]),
        [0.0, 0.0, front],
        id_quat(),
        1.0,
    ));
    parts.extend(carried(
        frame(
            2.0 * UP,
            &[-4.1, -1.4, 1.4, 4.1],
            &[(-2.7, 1.0), (2.7, -1.0), (0.0, 1.0)],
        ),
        [0.0, 0.0, back],
        quat_y(PI),
        1.0,
    ));
    for e in [-1.0, 1.0] {
        parts.extend(carried(
            frame(deep, &[-3.2, -1.1, 1.1, 3.2], &[(-2.1, 1.0), (2.1, -1.0)]),
            [e * UP, -0.012, middle],
            quat_y(-e * FRAC_PI_2),
            1.0,
        ));
    }
    parts.extend(upstairs_windows());
    parts.extend(roof());
    parts
}

/// The two windows over the street, one of them with somebody still up, and
/// the shutters that hang by a hinge.
fn upstairs_windows() -> Vec<Generator> {
    let z = UP_Z[0];
    let mut parts = Vec::new();
    for (x, lean, glass) in [(-2.06, 0.05, Coat::Amber), (2.08, -0.06, Coat::Marsh)] {
        let mut window = vec![
            slab([0.92, 1.24, 0.06], [0.0; 3], Coat::Dark),
            slab(
                [0.84, 1.16, 0.06],
                [0.0, 0.0, -0.008],
                match glass {
                    Coat::Amber => glass.into(),
                    _ => SovereignMaterialSettings::from(Coat::Moon),
                },
            ),
        ];
        for k in row(3, 0.21) {
            window.push(slab([0.022, 1.18, 0.05], [k, 0.0, -0.022], Coat::Iron));
        }
        for k in row(4, 0.23) {
            window.push(slab([0.86, 0.022, 0.05], [0.0, k, -0.019], Coat::Iron));
        }
        for (size, at) in [
            ([1.15, 0.13, 0.17], [0.0, 0.66, -0.02]),
            ([1.16, 0.11, 0.22], [0.0, -0.66, -0.04]),
            ([0.12, 1.24, 0.14], [-0.50, 0.0, -0.02]),
            ([0.12, 1.24, 0.14], [0.50, 0.0, -0.02]),
        ] {
            window.push(slab(size, at, Coat::Wood));
        }
        for (e, droop) in [(-1.0, 0.0), (1.0, 0.16)] {
            let mut leaf = vec![slab([0.42, 1.16, 0.045], [0.0; 3], velvet())];
            for y in [-0.36, 0.36] {
                leaf.push(slab([0.39, 0.09, 0.078], [0.0, y, 0.0], Coat::Iron));
            }
            window.extend(carried(
                leaf,
                [e * 0.79, -0.25 * droop, -0.055],
                quat_z(droop),
                1.0,
            ));
        }
        parts.extend(carried(window, [x, 1.24, z - 0.05], quat_z(lean), 1.0));
    }
    parts
}

/// The gable with its rose-red light, and slates that droop at the eaves.
fn roof() -> Vec<Generator> {
    let [front, back] = UP_Z;
    let middle = (front + back) / 2.0;
    let deep = back - front + 0.70;
    let window = Window {
        arch: Arch {
            half: 0.64,
            spring: 1.45,
            sharp: 1.15,
        },
        sill: 0.55,
        lights: 2,
        deep: 0.16,
        glass: Some([Coat::Ruby, Coat::Amber]),
    };
    let gable: Vec<P> = vec![[-UP, 0.0], [UP, 0.0], [0.0, PEAK]];
    let mut t = Tracery::new();
    t.pierced(Coat::Oxblood(0.22), &gable, &[window.hole(0.0)], 0.0);
    windows_in(&mut t, &[(0.0, window)]);
    t.join(rakes(UP, 0.0, PEAK, 0.34, 7), [0.0, 0.0, -0.22], id_quat());
    let mut parts = vec![t.at([0.0, STOREY, front - 0.02])];
    let mut rear = Tracery::new();
    rear.plate(Coat::Oxblood(0.22), &gable, 0.0);
    parts.push(rear.at_turned([0.0, STOREY, back + 0.02], quat_y(PI)));
    for (size, y, out, coat) in [
        (
            [1.00, 1.30, 0.10],
            1.30,
            0.06,
            SovereignMaterialSettings::from(Coat::Wood),
        ),
        ([0.76, 1.06, 0.10], 1.30, 0.08, Coat::Dark.into()),
        ([0.07, 1.08, 0.10], 1.30, 0.10, Coat::Wood.into()),
        ([0.78, 0.07, 0.10], 1.42, 0.095, Coat::Wood.into()),
        ([1.20, 0.10, 0.24], 0.62, 0.10, Coat::Wood.into()),
    ] {
        parts.push(slab(size, [0.35, STOREY + y, back + out], coat));
    }
    // Each side: the steep slope, and the droop at its foot.
    let slope = PEAK.atan2(UP);
    let long = PEAK.hypot(UP);
    const SKIN: f32 = 0.16;
    for e in [-1.0, 1.0] {
        let lift = SKIN / 2.0;
        let at = [
            e * (UP / 2.0 + lift * slope.sin()),
            STOREY + PEAK / 2.0 + lift * slope.cos(),
            middle,
        ];
        parts.push(firm(tipped(
            slab([long + 0.10, SKIN, deep - 0.02 * e], at, Coat::Slate),
            quat_z(-e * slope),
        )));
        let flat = 0.42;
        let foot = [e * (UP + 0.30), STOREY - 0.02, middle];
        parts.push(firm(tipped(
            slab([1.15, 0.13, deep + 0.10], foot, Coat::Slate),
            quat_z(-e * flat),
        )));
    }
    parts.push(rod(
        [0.0, STOREY + PEAK + 0.10, front - 0.30],
        [0.0, STOREY + PEAK + 0.10, back + 0.32],
        [0.11; 2],
        Coat::Iron,
    ));
    parts
}

/// The brackets the storey hangs out on, the chimney that bends twice, and
/// its smoke, which has the fire's green in it.
fn outside() -> Vec<Generator> {
    let mut parts = Vec::new();
    for x in [-3.60, -1.12, 1.12, 3.60] {
        parts.push(rod(
            on(x, 2.20, FRONT + 0.02),
            on(x, HIGH + 0.26, FRONT - 0.48),
            [0.085, 0.085],
            Coat::Wood,
        ));
        parts.push(slab(
            [0.22, 0.62, 0.14],
            on(x, 2.42, FRONT - 0.05),
            Coat::Wood,
        ));
    }
    // Behind: the winter's wood in a heap under the eaves.
    for (row, n) in [(0, 5), (1, 4), (2, 3)] {
        for i in 0..n {
            let x = -2.45 + 0.30 * i as f32 + 0.15 * row as f32;
            let y = 0.135 + 0.235 * row as f32;
            let out = 0.03 * jitter(i + 7 * row, 3);
            parts.push(rod(
                on(x, y, BACK + 0.02),
                on(x, y, BACK + 0.22 + out),
                [0.135, 0.140],
                if (i + row) % 3 == 1 {
                    Coat::Wood
                } else {
                    Coat::Bone
                },
            ));
        }
    }
    // And a low door for who would rather not be seen to come.
    for (size, y, out, coat) in [
        (
            [1.36, 2.16, 0.10],
            1.08,
            0.03,
            SovereignMaterialSettings::from(Coat::Trim),
        ),
        ([0.98, 1.92, 0.10], 0.96, 0.05, velvet()),
        ([0.94, 0.08, 0.10], 0.45, 0.065, Coat::Iron.into()),
        ([0.94, 0.08, 0.10], 1.50, 0.065, Coat::Iron.into()),
        ([0.06, 0.16, 0.10], 0.98, 0.07, Coat::Iron.into()),
    ] {
        let x = if size[0] < 0.1 { 0.62 } else { 0.25 };
        parts.push(slab(size, on(x, y, BACK + out), coat));
    }
    // The stack, in four lengths.
    let z = HEARTH;
    let x = -SIDE - THICK - 0.22;
    let brick = super::coats::bricks([0.235, 0.080, 0.055]);
    parts.push(firm(slab([0.66, 2.60, 1.60], on(x, 1.30, z), Coat::Stone)));
    parts.push(firm(slab([0.60, 0.90, 1.20], on(x, 2.95, z), Coat::Stone)));
    let mut foot = on(x, 3.30, z);
    for (i, (long, lean, wide)) in [(2.60, 0.0, 0.80), (1.9, 0.10, 0.74), (1.9, -0.13, 0.70)]
        .into_iter()
        .enumerate()
    {
        let turn: f32 = lean;
        let up = [-turn.sin() * long, turn.cos() * long, 0.0];
        let at = [0, 1, 2].map(|k| foot[k] + up[k] / 2.0);
        parts.push(firm(tipped(
            slab([0.56, long + 0.10, wide], at, brick.clone()),
            quat_z(turn),
        )));
        foot = plus(foot, up);
        if i > 0 {
            parts.push(tipped(
                slab([0.68, 0.14, wide + 0.12], foot, Coat::Wood),
                quat_z(turn),
            ));
        }
    }
    for dz in [-0.17, 0.17] {
        let pot = plus(foot, [0.0, 0.05, dz]);
        parts.push(rod(
            pot,
            plus(pot, [0.02, 0.46, 0.0]),
            [0.13, 0.10],
            velvet(),
        ));
    }
    parts.push(green_smoke(plus(foot, [0.0, 0.60, 0.0])));
    parts.extend(raven(plus(foot, [0.05, 0.07, 0.42]), 0.9, 0.95));
    parts
}

fn green_smoke(at: [f32; 3]) -> Generator {
    as_smoke(
        Emitter {
            burst: 0,
            shape: EmitterShape::Cone {
                half_angle: Fp(0.20),
                height: Fp(0.2),
            },
            rate: 6.0,
            max: 48,
            life: (3.0, 5.5),
            speed: (0.35, 0.8),
            gravity: -0.04,
            accel: [0.12, 0.16, 0.04],
            drag: 0.6,
            size: (0.28, 1.25),
            start_color: [0.46, 0.58, 0.48, 0.34],
            end_color: [0.56, 0.62, 0.58, 0.0],
            blend: ParticleBlendMode::Alpha,
            sprite: SovereignTextureConfig::Puff(SovereignPuffConfig {
                seed: 0x6EE2,
                color_base: Fp3([0.62, 0.68, 0.62]),
                color_shadow: Fp3([0.34, 0.40, 0.36]),
                ..Default::default()
            }),
        }
        .at(at, 0x6EE2),
    )
}

/// A raven seen from the side, looking to -X, its feet at the origin: cut
/// from sheet iron for the sign, painted for the portrait.
fn silhouette(size: f32) -> Vec<P> {
    [
        [0.02, 0.0],
        [0.10, 0.10],
        [0.30, 0.06],
        [0.46, -0.06],
        [0.48, 0.02],
        [0.30, 0.20],
        [0.16, 0.36],
        [0.0, 0.47],
        [-0.06, 0.60],
        [-0.15, 0.66],
        [-0.26, 0.63],
        [-0.30, 0.57],
        [-0.46, 0.50],
        [-0.29, 0.49],
        [-0.24, 0.42],
        [-0.25, 0.28],
        [-0.17, 0.13],
        [-0.04, 0.06],
    ]
    .map(|p: P| p.map(|v| v * size))
    .to_vec()
}

/// The inn's sign: an iron raven in a ring on a bracket over the door, which
/// the wind swings.
fn sign() -> Vec<Generator> {
    let x = 1.28;
    let front = UP_Z[0] + 0.02;
    let arm = on(x, 3.02, front);
    let end = plus(arm, [0.0, 0.0, -1.10]);
    let mut parts = vec![
        rod(plus(arm, [0.0, 0.0, 0.10]), end, [0.030, 0.022], Coat::Iron),
        rod(
            plus(arm, [0.0, 0.52, 0.10]),
            plus(arm, [0.0, 0.01, -0.72]),
            [0.018; 2],
            Coat::Iron,
        ),
    ];
    let hang = plus(arm, [0.0, 0.0, -0.64]);
    let eye = plus(hang, [0.0, -0.60, 0.0]);
    let mut bird = Tracery::new();
    bird.cut(Coat::Iron, &silhouette(0.78), [-0.014, 0.014]);
    let mut swinging = vec![
        tipped(hoop([0.42, 0.024], [6, 22], eye, brass()), round_x()),
        bird.at_turned(plus(eye, [0.0, -0.26, 0.06]), quat_y(FRAC_PI_2)),
        rod(
            plus(eye, [0.0, -0.26, -0.33]),
            plus(eye, [0.0, -0.26, 0.33]),
            [0.022; 2],
            brass(),
        ),
    ];
    for dz in [-0.14, 0.14] {
        swinging.push(rod(
            plus(hang, [0.0, 0.0, dz]),
            plus(eye, [0.0, 0.395, dz]),
            [0.010; 2],
            Coat::Iron,
        ));
    }
    parts.push(turning(
        drum(0.035, 0.05, 8, hang, Coat::Iron),
        [0.0, 0.0, 1.0],
        windblown(9.0),
        bind_tight(swinging),
    ));
    parts
}

/// Before the house: the lantern by the door, a bench under a window, a cask
/// with a candle, pumpkins on the step, ivy up the corner.
fn before(joinery: &Joinery) -> Vec<Generator> {
    let mut parts = Vec::new();
    let hook = on(-1.14, 2.24, FRONT - 0.42);
    parts.push(rod(
        plus(hook, [0.0, 0.05, 0.44]),
        plus(hook, [0.0, 0.05, -0.03]),
        [0.018; 2],
        Coat::Iron,
    ));
    parts.extend(lantern(
        plus(hook, [0.0, -0.22, 0.0]),
        0.50,
        Coat::Candle,
        Some(Lamp::Flame { over: 2.0 }),
    ));
    parts.extend(carried(
        joinery.bench(1.50, 2),
        on(-2.45, 0.0, FRONT - 0.34),
        id_quat(),
        1.0,
    ));
    let cask = on(1.50, 0.0, FRONT - 0.36);
    parts.extend(ringed(
        &[(0.21, 0.0), (0.27, 0.34), (0.21, 0.68)],
        14,
        cask,
        finish([0.19, 0.12, 0.075], 0.85, 0.0),
    ));
    for y in [0.10, 0.26, 0.46, 0.60] {
        let r = 0.262 - 0.28 * (y - 0.35_f32).powi(2) * 2.0;
        parts.push(drum(
            r + 0.012,
            0.035,
            14,
            plus(cask, [0.0, y, 0.0]),
            Coat::Iron,
        ));
    }
    parts.push(drum(0.19, 0.02, 14, plus(cask, [0.0, 0.68, 0.0]), walnut()));
    parts.extend(bottled(plus(cask, [0.03, 0.69, 0.0]), 1, None));
    let mut garden = Garden::new(0x6A7E);
    for (x, z, size) in [
        (2.20, -0.48, 0.42),
        (2.66, -0.34, 0.30),
        (-3.60, -0.40, 0.36),
    ] {
        garden = garden.with(Plant::Gourd(size), on(x, 0.0, FRONT + z), 40.0 * x);
    }
    parts.push(garden.grown());
    let run: [&[P]; 2] = [
        &[[3.55, 0.0], [3.62, 1.1], [3.42, 1.9], [3.60, 2.7]],
        &[[3.62, 1.1], [3.74, 2.1]],
    ];
    parts.push(ivy(&run, 0.17, 0.24, 4.5).at(on(0.0, 0.0, FRONT - 0.01)));
    parts
}

// ---------------------------------------------------------------------------
// The room
// ---------------------------------------------------------------------------

/// The hearth against a wall behind it, its front to -Z: a pointed arch of
/// stone under a hood, a shelf with bottles, and the fire.
fn hearth() -> Vec<Generator> {
    const WIDE: f32 = 2.10;
    const DEEP: f32 = 0.66;
    let arch = Arch {
        half: 0.64,
        spring: 0.52,
        sharp: 0.55,
    };
    let top = arch.apex() + 0.20;
    let side = WIDE / 2.0 - arch.half;
    let mut parts = vec![
        firm(slab(
            [WIDE + 0.30, 0.07, DEEP + 0.55],
            [0.0, 0.035, -(DEEP + 0.55) / 2.0],
            Coat::Flags,
        )),
        slab(
            [2.0 * arch.half + 0.10, top, 0.05],
            [0.0, top / 2.0, -0.075],
            finish([0.045, 0.050, 0.042], 0.95, 0.0),
        ),
        firm(slab(
            [WIDE - 0.10, 0.22, DEEP - 0.10],
            [0.0, top + 0.10, -(DEEP - 0.10) / 2.0 - 0.012],
            Coat::Trim,
        )),
        firm(slab(
            [WIDE + 0.24, 0.09, DEEP + 0.16],
            [0.0, top + 0.25, -(DEEP + 0.16) / 2.0 - 0.008],
            walnut(),
        )),
    ];
    for e in [-1.0, 1.0] {
        parts.push(firm(slab(
            [side, top, DEEP],
            [e * (arch.half + side / 2.0), top / 2.0, -DEEP / 2.0],
            Coat::Stone,
        )));
    }
    // The pointed mouth and its roll.
    let mut t = Tracery::new();
    let outline = vec![
        [-WIDE / 2.0, 0.07],
        [WIDE / 2.0, 0.07],
        [WIDE / 2.0, top],
        [-WIDE / 2.0, top],
    ];
    t.pierced(
        Coat::Trim,
        &outline,
        &[arch.opening(0.10, 5)],
        -DEEP - 0.012,
    );
    let mut path = vec![[arch.half, 0.07]];
    path.extend(arch.head(5));
    path.push([-arch.half, 0.07]);
    t.bars(Coat::Trim, &path, [0.05, 0.16], -DEEP + 0.06, false);
    let wider = Arch {
        half: arch.half + 0.10,
        ..arch
    };
    let mut path = vec![[wider.half, 0.07]];
    path.extend(wider.head(5));
    path.push([-wider.half, 0.07]);
    t.roll(Coat::Trim, &path, 0.09, -DEEP - 0.02, false);
    parts.push(t.at([0.0; 3]));
    // The breast goes on up to the ceiling, a little askew.
    let tall = HIGH - top - 0.28;
    parts.push(firm(tipped(
        slab(
            [1.50, tall + 0.04, 0.44],
            [0.02, top + 0.30 + tall / 2.0, -0.224],
            render([0.30, 0.29, 0.25], [0.19, 0.19, 0.16], [0.8, 4.0, 1.0]),
        ),
        quat_z(0.02),
    )));
    // Logs on two irons, and what burns on them.
    for e in [-1.0, 1.0] {
        parts.push(slab(
            [0.04, 0.05, 0.44],
            [e * 0.24, 0.17, -0.40],
            Coat::Iron,
        ));
        parts.push(rod(
            [e * 0.24, 0.06, -0.60],
            [e * 0.24, 0.42, -0.60],
            [0.022; 2],
            Coat::Iron,
        ));
        parts.push(rod(
            [e * 0.24, 0.41, -0.60],
            [e * 0.24, 0.47, -0.60],
            [0.036, 0.018],
            brass(),
        ));
    }
    for (y, z, turn) in [
        (0.25, -0.46, 0.06),
        (0.25, -0.31, -0.08),
        (0.37, -0.38, 0.03),
    ] {
        let at = |x: f32| [x, y + turn * x, z + 0.5 * turn * x];
        parts.push(rod(at(-0.42), at(0.42), [0.070, 0.060], Coat::Bone));
    }
    // The shelf: candles at either end, an hourglass, a row of jars.
    let shelf = top + 0.295;
    for (i, x) in [-1.02, 1.00].into_iter().enumerate() {
        parts.extend(bottled(
            [x, shelf, -0.62 + 0.10 * (i % 2) as f32],
            i + 2,
            None,
        ));
    }
    let glass = [0.74, shelf, -0.60];
    for (y, [low, high]) in [(0.02, [0.072, 0.012]), (0.145, [0.012, 0.072])] {
        let foot = plus(glass, [0.0, y, 0.0]);
        parts.push(rod(
            foot,
            plus(foot, [0.0, 0.13, 0.0]),
            [low, high],
            bottle(0),
        ));
    }
    for y in [0.0, 0.275] {
        let foot = plus(glass, [0.0, y, 0.0]);
        parts.push(rod(
            foot,
            plus(foot, [0.0, 0.025, 0.0]),
            [0.092; 2],
            brass(),
        ));
    }
    for i in 0..3 {
        let turn = 2.1 * i as f32;
        let foot = plus(glass, [0.08 * turn.cos(), 0.01, 0.08 * turn.sin()]);
        parts.push(rod(foot, plus(foot, [0.0, 0.28, 0.0]), [0.010; 2], brass()));
    }
    parts
}

/// A gentleman in a gilt frame, hung askew: the face of it is z = 0.
fn portrait() -> Vec<Generator> {
    let mut t = Tracery::new();
    let rect = |w: f32, h: f32| -> Vec<P> { vec![[-w, -h], [w, -h], [w, h], [-w, h]] };
    t.cut(Coat::Gilt, &rect(0.40, 0.50), [-0.06, 0.0]);
    t.plate(Coat::OldBone, &rect(0.33, 0.43), -0.064);
    // Shoulders in black, a collar, a red scarf, and the head that goes
    // with the sign.
    t.plate(
        Coat::Dark,
        &[
            [-0.31, -0.42],
            [0.31, -0.42],
            [0.27, -0.18],
            [0.12, -0.06],
            [-0.12, -0.06],
            [-0.27, -0.18],
        ],
        -0.068,
    );
    t.plate(
        Coat::Wax,
        &[[-0.10, -0.05], [0.0, -0.26], [0.10, -0.05], [0.0, 0.0]],
        -0.072,
    );
    t.plate(
        Coat::Rose,
        &[[-0.045, -0.13], [0.0, -0.27], [0.045, -0.13], [0.0, -0.09]],
        -0.076,
    );
    t.plate(
        Coat::Raven,
        &[
            [0.085, -0.06],
            [0.115, 0.10],
            [0.085, 0.22],
            [0.0, 0.27],
            [-0.085, 0.24],
            [-0.13, 0.17],
            [-0.29, 0.09],
            [-0.13, 0.08],
            [-0.08, 0.02],
            [-0.085, -0.06],
        ],
        -0.080,
    );
    t.plate(
        Coat::Gilt,
        &[
            [-0.055, 0.155],
            [-0.03, 0.155],
            [-0.03, 0.18],
            [-0.055, 0.18],
        ],
        -0.084,
    );
    // His hat.
    t.plate(
        Coat::Dark,
        &[[-0.20, 0.235], [0.17, 0.235], [0.17, 0.262], [-0.20, 0.262]],
        -0.086,
    );
    t.plate(
        Coat::Dark,
        &[[-0.11, 0.25], [0.10, 0.25], [0.11, 0.40], [-0.12, 0.40]],
        -0.091,
    );
    vec![t.at([0.0; 3])]
}

/// What moves in a piece that stands turned by `turn` at `to`. Its pin stays
/// square to the house, for a part that turns may not be turned itself;
/// what hangs on the pin is turned with the piece.
fn rigged(
    (to, turn): ([f32; 3], Fp4),
    pin: Generator,
    axis: [f32; 3],
    term: SpinTerm,
    parts: Vec<Generator>,
) -> Generator {
    let mut pin = carried(vec![pin], to, turn, 1.0).remove(0);
    pin.transform.rotation = id_quat();
    turning(pin, axis, term, carried(parts, to, turn, 1.0))
}

/// The raven on its stand, stuffed: it looks round at whoever comes close.
/// Its front is -Z.
fn stuffed(place: ([f32; 3], Fp4)) -> Vec<Generator> {
    const S: f32 = 1.55;
    let up = 1.16;
    let at = |x: f32, y: f32, z: f32| [x * S, up + y * S, z * S];
    let on = |x: f32, y: f32, z: f32, r: f32| {
        let [x, y, z] = at(x, y, z);
        [x, y, z, r * S]
    };
    let mut parts = vec![
        drum(0.24, 0.05, 16, [0.0, 0.025, 0.0], walnut()),
        rod([0.0, 0.04, 0.0], [0.0, 0.30, 0.0], [0.075, 0.035], walnut()),
        firm(drum(0.040, 0.80, 10, [0.0, 0.68, 0.0], walnut())),
        rod([0.0, 1.02, 0.0], [0.0, 1.10, 0.0], [0.040, 0.20], walnut()),
        drum(0.22, 0.06, 16, [0.0, 1.13, 0.0], walnut()),
        slab([0.15, 0.05, 0.01], [0.0, 1.13, -0.218], brass()),
        limb(
            &[
                on(0.0, 0.13, 0.19, 0.014),
                on(0.0, 0.165, 0.10, 0.055),
                on(0.0, 0.195, 0.01, 0.080),
                on(0.0, 0.235, -0.06, 0.074),
                on(0.0, 0.275, -0.098, 0.050),
            ],
            [10, 3],
            Coat::Raven,
        ),
        tipped(
            cushion(
                [0.040, 0.010, 0.11].map(|v| v * S),
                [0.6; 2],
                [6, 10],
                at(0.0, 0.115, 0.23),
                Coat::Raven,
            ),
            quat_x(0.35),
        ),
    ];
    for e in [-1.0, 1.0] {
        let wing = cushion(
            [0.017, 0.055, 0.155].map(|v| v * S),
            [0.9, 0.8],
            [6, 12],
            at(e * 0.072, 0.190, 0.055),
            Coat::Raven,
        );
        parts.push(tipped(wing, quat_mul(quat_y(e * 0.16), quat_x(0.42))));
        parts.push(rod(
            at(e * 0.035, 0.14, 0.0),
            at(e * 0.038, -0.005, -0.01),
            [0.016 * S, 0.012 * S],
            Coat::Iron,
        ));
        parts.push(rod(
            at(e * 0.038, 0.004, 0.02),
            at(e * 0.044, 0.004, -0.06),
            [0.010 * S; 2],
            Coat::Iron,
        ));
    }
    // The head turns on its neck.
    let neck = at(0.0, 0.320, -0.112);
    let head = vec![
        boss(
            [0.054, 0.052, 0.062].map(|v| v * S),
            [8, 12],
            neck,
            Coat::Raven,
        ),
        rod(
            at(0.0, 0.328, -0.165),
            at(0.0, 0.300, -0.278),
            [0.026 * S, 0.008 * S],
            Coat::Iron,
        ),
        boss(
            [0.052, 0.011, 0.011].map(|v| v * S),
            [4, 8],
            at(0.0, 0.340, -0.140),
            glow([0.45, 1.0, 0.35], 1.6),
        ),
    ];
    let mut parts = carried(parts, place.0, place.1, 1.0);
    parts.push(rigged(
        place,
        drum(0.045 * S, 0.02, 10, neck, Coat::Raven),
        [0.0, 1.0, 0.0],
        SpinTerm::Opens {
            turn: Fp(-64.0),
            near: Fp(2.1),
        },
        head,
    ));
    parts
}

/// The tall clock, its back to the wall and its foot on the origin: a
/// pointed hood, a pale face, a pendulum, and hands that go the wrong way.
fn clock(place: ([f32; 3], Fp4)) -> Vec<Generator> {
    let wood = walnut();
    let mut parts = vec![
        firm(slab([0.60, 0.52, 0.36], [0.0, 0.26, -0.20], wood.clone())),
        slab([0.68, 0.07, 0.42], [0.0, 0.035, -0.205], wood.clone()),
        slab([0.66, 0.06, 0.40], [0.0, 0.53, -0.20], wood.clone()),
        slab([0.44, 1.05, 0.05], [0.0, 1.06, -0.05], Coat::Dark),
        firm(slab([0.62, 0.62, 0.36], [0.0, 1.87, -0.20], wood.clone())),
        slab([0.72, 0.06, 0.42], [0.0, 1.56, -0.20], wood.clone()),
        slab([0.74, 0.07, 0.43], [0.0, 2.19, -0.20], wood.clone()),
    ];
    for e in [-1.0, 1.0] {
        parts.push(slab(
            [0.09, 1.02, 0.30],
            [e * 0.205, 1.05, -0.18],
            wood.clone(),
        ));
        parts.push(tipped(
            slab(
                [0.50, 0.075, 0.405 + 0.01 * e],
                [e * 0.17, 2.34, -0.20],
                wood.clone(),
            ),
            quat_z(-e * 0.86),
        ));
        parts.push(rod(
            [e * 0.30, 2.21, -0.34],
            [e * 0.30, 2.42, -0.34],
            [0.030, 0.006],
            brass(),
        ));
    }
    parts.push(rod(
        [0.0, 2.48, -0.34],
        [0.0, 2.72, -0.34],
        [0.034, 0.006],
        brass(),
    ));
    parts.push(tipped(
        slab([0.34, 0.34, 0.30], [0.0, 2.225, -0.20], Coat::Oxblood(0.1)),
        quat_z(PI / 4.0),
    ));
    let face = [0.0, 1.87, -0.385];
    let flat = |r: f32, z: f32, coat: SovereignMaterialSettings| {
        rod(
            plus(face, [0.0, 0.0, z]),
            plus(face, [0.0, 0.0, z - 0.02]),
            [r; 2],
            coat,
        )
    };
    parts.push(flat(0.265, 0.0, brass()));
    parts.push(flat(0.235, -0.008, Coat::Bone.into()));
    // Thirteen hours.
    for i in 0..13 {
        let turn = 2.0 * PI * i as f32 / 13.0;
        let at = plus(face, [0.195 * turn.sin(), 0.195 * turn.cos(), -0.026]);
        parts.push(tipped(
            slab([0.016, 0.045, 0.012], at, Coat::Dark),
            quat_z(-turn),
        ));
    }
    let mut parts = carried(parts, place.0, place.1, 1.0);
    for (long, wide, rate, z, start) in [
        (0.17, 0.018, -18.0, -0.046, 0.9),
        (0.11, 0.026, -1.5, -0.036, 2.2),
    ] {
        let hub = plus(face, [0.0, 0.0, z]);
        let turn: f32 = start;
        let tip = plus(hub, [-turn.sin() * long, turn.cos() * long, 0.0]);
        let hand = rod(hub, tip, [wide * 0.6, wide * 0.25], Coat::Iron);
        parts.push(rigged(
            place,
            slab([0.035, 0.035, 0.010], hub, Coat::Iron),
            [0.0, 0.0, 1.0],
            SpinTerm::Constant { rate: Fp(rate) },
            vec![hand],
        ));
    }
    let pin = [0.0, 1.50, -0.13];
    parts.push(rigged(
        place,
        slab([0.05, 0.03, 0.03], pin, Coat::Iron),
        [0.0, 0.0, 1.0],
        SpinTerm::Swing {
            amplitude: Fp(7.0),
            period: Fp(2.0),
            phase: Fp(0.0),
        },
        vec![
            rod(pin, plus(pin, [0.0, -0.72, 0.0]), [0.008; 2], brass()),
            rod(
                plus(pin, [0.0, -0.74, 0.012]),
                plus(pin, [0.0, -0.74, -0.012]),
                [0.082; 2],
                brass(),
            ),
        ],
    ));
    parts
}

/// The bar: pointed panels in its front, and what stands on it.
fn bar() -> Vec<Generator> {
    const LONG: f32 = 2.90;
    const TOP: f32 = 1.08;
    let mut parts = vec![
        firm(slab(
            [LONG, TOP - 0.05, 0.46],
            [0.0, (TOP - 0.05) / 2.0, 0.02],
            walnut(),
        )),
        firm(slab(
            [LONG + 0.14, 0.07, 0.66],
            [0.0, TOP - 0.035, 0.0],
            velvet(),
        )),
        slab([LONG + 0.05, 0.12, 0.52], [0.0, 0.06, 0.02], Coat::Dark),
        rod(
            [-LONG / 2.0, 0.20, -0.30],
            [LONG / 2.0, 0.20, -0.30],
            [0.022; 2],
            brass(),
        ),
    ];
    for x in [-1.30, 0.0, 1.30] {
        parts.push(slab([0.04, 0.04, 0.12], [x, 0.20, -0.25], brass()));
    }
    let mut t = Tracery::new();
    let arch = Arch {
        half: 0.20,
        spring: 0.52,
        sharp: 1.0,
    };
    let mut panel = Tracery::new();
    panel.plate(Coat::Oxblood(0.14), &arch.opening(0.18, 4), 0.0);
    let mut path = arch.opening(0.18, 4);
    path.push(path[0]);
    panel.roll(Coat::Oak(0.2), &path, 0.045, -0.004, false);
    let panel = t.motif(panel);
    for x in row(6, 0.48) {
        t.set(panel, [x, 0.0, -0.218], id_quat());
    }
    parts.push(t.at([0.0; 3]));
    // Two taps, mugs, and a bowl of something under a cloth.
    parts.extend(bottled(
        [-1.20, TOP, -0.12],
        5,
        Some(Lamp::Flame { over: 1.1 }),
    ));
    for (i, x) in [-0.72, -0.52, 0.86].into_iter().enumerate() {
        let foot = [x, TOP, -0.06 + 0.09 * (i % 2) as f32];
        let pewter = finish([0.20, 0.21, 0.22], 0.42, 0.6);
        parts.push(rod(
            foot,
            plus(foot, [0.0, 0.15, 0.0]),
            [0.056, 0.048],
            pewter.clone(),
        ));
        parts.push(drum(
            0.040,
            0.01,
            10,
            plus(foot, [0.0, 0.151, 0.0]),
            Coat::Wax,
        ));
        parts.push(slab(
            [0.045, 0.09, 0.016],
            plus(foot, [0.068, 0.075, 0.0]),
            pewter,
        ));
    }
    let keg = [0.15, TOP + 0.23, 0.06];
    let end = |z: f32| plus(keg, [0.0, 0.0, z]);
    let staves = finish([0.24, 0.145, 0.08], 0.8, 0.0);
    parts.push(rod(end(0.0), end(-0.24), [0.20, 0.165], staves.clone()));
    parts.push(rod(end(0.0), end(0.20), [0.20, 0.17], staves));
    for z in [-0.20, 0.0, 0.16] {
        parts.push(rod(
            end(z - 0.016),
            end(z + 0.016),
            [0.207 - 0.13 * z.abs(); 2],
            Coat::Iron,
        ));
    }
    parts.push(rod(end(-0.23), end(-0.34), [0.022; 2], brass()));
    parts.push(rod(
        plus(end(-0.30), [0.0, 0.07, 0.0]),
        plus(end(-0.30), [0.0, -0.07, 0.0]),
        [0.014; 2],
        brass(),
    ));
    for x in [-0.12, 0.12] {
        parts.push(slab(
            [0.06, 0.12, 0.36],
            plus(keg, [x, -0.17, 0.0]),
            walnut(),
        ));
    }
    parts
}

/// The shelves behind the bar, against the wall: bottles by the dozen under
/// pointed heads, two of the jars with a light of their own.
fn bottles() -> Vec<Generator> {
    const LONG: f32 = 2.80;
    let mut parts = vec![
        firm(slab([LONG, 0.94, 0.30], [0.0, 0.47, -0.15], walnut())),
        slab([LONG + 0.06, 0.05, 0.34], [0.0, 0.968, -0.16], velvet()),
        slab([LONG + 0.10, 0.09, 0.30], [0.0, 2.56, -0.14], walnut()),
        slab([LONG - 0.02, 1.60, 0.03], [0.0, 1.76, -0.015], Coat::Dark),
    ];
    for x in row(4, (LONG - 0.06) / 3.0) {
        parts.push(slab([0.06, 1.58, 0.22], [x, 1.75, -0.125], walnut()));
        parts.push(rod(
            [x, 2.60, -0.24],
            [x, 2.84, -0.24],
            [0.034, 0.006],
            brass(),
        ));
    }
    for x in row(6, 0.45) {
        parts.push(slab([0.38, 0.70, 0.03], [x, 0.48, -0.300], velvet()));
        parts.push(rod(
            [x + 0.13, 0.55, -0.31],
            [x + 0.13, 0.55, -0.345],
            [0.012, 0.020],
            brass(),
        ));
    }
    let mut heads = Tracery::new();
    let bay = (LONG - 0.06) / 3.0;
    let arch = Arch {
        half: bay / 2.0 - 0.04,
        spring: 0.0,
        sharp: 0.72,
    };
    let mut head = Tracery::new();
    let rise = arch.apex() + 0.03;
    let mut outline: Vec<P> = vec![
        [bay / 2.0, 0.0],
        [bay / 2.0, rise],
        [-bay / 2.0, rise],
        [-bay / 2.0, 0.0],
    ];
    outline.extend(arch.head(5).into_iter().rev());
    head.plate(Coat::Wood, &outline, 0.0);
    let head = heads.motif(head);
    for x in row(3, bay) {
        heads.set(head, [x, 2.52 - rise, -0.232], id_quat());
    }
    parts.push(heads.at([0.0; 3]));
    for (k, y) in [0.98, 1.42, 1.84].into_iter().enumerate() {
        if k > 0 {
            parts.push(slab(
                [LONG - 0.08, 0.035, 0.20],
                [0.0, y - 0.0175, -0.12],
                walnut(),
            ));
        }
        for i in 0..15 {
            let x = (i as f32 - 7.0) * 0.178;
            let near = ((x / bay + 1.5).fract() - 0.0).min(1.0 - (x / bay + 1.5).fract());
            if near < 0.10 || (i * 5 + k * 3) % 11 == 4 {
                continue;
            }
            let salt = i * 3 + k * 7;
            let h = 0.25 + 0.05 * jitter(salt, 2);
            let foot = [x, y, -0.125 + 0.02 * jitter(salt, 8)];
            if salt % 5 == 1 {
                // A squat jar with a cork.
                parts.push(rod(
                    foot,
                    plus(foot, [0.0, 0.16, 0.0]),
                    [0.062; 2],
                    bottle(salt + 1),
                ));
                parts.push(rod(
                    plus(foot, [0.0, 0.15, 0.0]),
                    plus(foot, [0.0, 0.20, 0.0]),
                    [0.050, 0.044],
                    Coat::Wood,
                ));
            } else {
                parts.extend(flask(foot, h, bottle(salt)));
                if salt % 3 == 0 {
                    parts.push(drum(
                        h * 0.188,
                        h * 0.24,
                        10,
                        plus(foot, [0.0, h * 0.30, 0.0]),
                        Coat::Bone,
                    ));
                }
            }
        }
    }
    for (x, y) in [(-0.20, 1.42), (0.96, 1.84)] {
        parts.push(rod(
            [x, y, -0.17],
            [x, y + 0.17, -0.17],
            [0.075, 0.068],
            Coat::Marsh,
        ));
        parts.push(drum(0.080, 0.04, 12, [x, y + 0.18, -0.17], brass()));
    }
    parts
}

/// A wing chair in velvet, its front to -Z.
fn wing_chair(cloth: &SovereignMaterialSettings) -> Vec<Generator> {
    let mut parts = vec![
        firm(slab([0.66, 0.26, 0.60], [0.0, 0.29, 0.0], cloth.clone())),
        slab([0.50, 0.10, 0.54], [0.0, 0.44, -0.042], velvet()),
        firm(tipped(
            slab([0.645, 0.92, 0.14], [0.0, 0.84, 0.30], cloth.clone()),
            quat_x(0.10),
        )),
        rod(
            [-0.35, 1.30, 0.34],
            [0.35, 1.30, 0.34],
            [0.095; 2],
            cloth.clone(),
        ),
    ];
    for e in [-1.0, 1.0] {
        parts.push(slab(
            [0.13, 0.25, 0.58],
            [e * 0.32, 0.52, 0.0],
            cloth.clone(),
        ));
        parts.push(rod(
            [e * 0.32, 0.655, -0.30],
            [e * 0.32, 0.655, 0.26],
            [0.075; 2],
            cloth.clone(),
        ));
        parts.push(slab(
            [0.09, 0.50, 0.30],
            [e * 0.315, 0.98, 0.18],
            cloth.clone(),
        ));
        for z in [-0.25, 0.25] {
            parts.push(rod(
                [e * 0.27, 0.0, z],
                [e * 0.27, 0.18, z],
                [0.022, 0.036],
                walnut(),
            ));
        }
    }
    parts.push(seat([0.0, 0.49, -0.04], 1));
    parts
}

/// A round table on one foot, and what is on it.
fn table(r: f32, salt: usize) -> Vec<Generator> {
    const TOP: f32 = 0.74;
    let mut parts = vec![
        firm(drum(r, 0.05, 20, [0.0, TOP - 0.025, 0.0], walnut())),
        drum(r * 0.94, 0.008, 20, [0.0, TOP + 0.001, 0.0], moleskin()),
        rod(
            [0.0, 0.10, 0.0],
            [0.0, TOP - 0.04, 0.0],
            [0.075, 0.045],
            walnut(),
        ),
        drum(0.090, 0.10, 12, [0.0, 0.34, 0.0], walnut()),
    ];
    for i in 0..3 {
        let turn = 2.1 * i as f32 + 0.4;
        parts.push(rod(
            [0.0, 0.20, 0.0],
            [0.62 * r * turn.cos(), 0.03, 0.62 * r * turn.sin()],
            [0.045, 0.028],
            walnut(),
        ));
    }
    let on = |x: f32, z: f32| [x * r, TOP + 0.004, z * r];
    parts.extend(bottled(on(0.10, 0.12), salt, None));
    // Cards on the table, and glasses of something red.
    for i in 0..4 {
        let at = on(-0.28 + 0.16 * i as f32, -0.42 + 0.05 * (i % 2) as f32);
        let coat = if i == 2 { Coat::Rose } else { Coat::Bone };
        parts.push(tipped(
            slab(
                [0.055, 0.004 + 0.002 * i as f32, 0.085],
                plus(at, [0.0, 0.003, 0.0]),
                coat,
            ),
            quat_y(0.5 - 0.35 * i as f32),
        ));
    }
    for (x, z) in [(-0.55, 0.15), (0.52, -0.20)] {
        let foot = on(x, z);
        parts.push(drum(
            0.034,
            0.008,
            10,
            plus(foot, [0.0, 0.004, 0.0]),
            bottle(0),
        ));
        parts.push(rod(
            foot,
            plus(foot, [0.0, 0.08, 0.0]),
            [0.008; 2],
            bottle(0),
        ));
        parts.push(rod(
            plus(foot, [0.0, 0.075, 0.0]),
            plus(foot, [0.0, 0.145, 0.0]),
            [0.020, 0.040],
            bottle(3),
        ));
    }
    parts
}

/// Pegs by the door: a cloak, a tall hat - and a scythe, whoever left it.
/// The wall's face is z = 0 and looks to -Z.
fn pegs() -> Vec<Generator> {
    let black: SovereignMaterialSettings = finish([0.030, 0.028, 0.036], 0.95, 0.0);
    let mut parts = vec![slab([1.10, 0.10, 0.04], [0.0, 1.78, -0.02], walnut())];
    for x in row(4, 0.28) {
        parts.push(rod(
            [x, 1.78, -0.03],
            [x, 1.81, -0.13],
            [0.014, 0.018],
            brass(),
        ));
    }
    let hang = -0.42;
    parts.push(rod(
        [hang, 1.76, -0.11],
        [hang, 0.62, -0.13],
        [0.06, 0.17],
        black.clone(),
    ));
    parts.push(rod(
        [hang, 1.84, -0.12],
        [hang, 1.58, -0.12],
        [0.05, 0.13],
        black.clone(),
    ));
    parts.push(rod(
        [-0.14, 1.76, -0.17],
        [-0.14, 1.96, -0.17],
        [0.095, 0.105],
        black.clone(),
    ));
    parts.push(drum(0.17, 0.018, 14, [-0.14, 1.765, -0.17], black));
    parts.push(drum(0.108, 0.035, 14, [-0.14, 1.79, -0.17], velvet()));
    // The scythe leans on the boards.
    let foot = [0.32, 0.02, -0.36];
    let head = [0.40, 1.96, -0.09];
    parts.push(rod(foot, head, [0.020, 0.018], Coat::Wood));
    let mut blade = Tracery::new();
    blade.cut(
        Coat::Iron,
        &[
            [0.0, 0.04],
            [-0.02, -0.04],
            [-0.26, 0.0],
            [-0.48, -0.10],
            [-0.64, -0.26],
            [-0.50, -0.02],
            [-0.28, 0.07],
        ],
        [-0.006, 0.006],
    );
    parts.push(blade.at([0.40, 1.92, -0.13]));
    parts
}

/// The ring of bottles over the middle of the room.
fn chandelier(hook: [f32; 3], drop: f32) -> Vec<Generator> {
    const R: f32 = 0.42;
    let eye = plus(hook, [0.0, -drop, 0.0]);
    let mut parts = vec![
        hoop([R, 0.026], [6, 24], eye, Coat::Iron),
        rod(
            hook,
            plus(hook, [0.0, -drop * 0.45, 0.0]),
            [0.014; 2],
            Coat::Iron,
        ),
    ];
    let knot = plus(hook, [0.0, -drop * 0.45, 0.0]);
    for i in 0..3 {
        let turn = 2.0 * PI * i as f32 / 3.0 + 0.5;
        let at = plus(eye, [R * turn.cos(), 0.0, R * turn.sin()]);
        parts.push(rod(knot, at, [0.010; 2], Coat::Iron));
    }
    for i in 0..5 {
        let turn = 2.0 * PI * i as f32 / 5.0;
        let at = plus(eye, [R * turn.cos(), 0.02, R * turn.sin()]);
        let lamp = (i == 0).then_some(Lamp::Flame { over: 1.9 });
        parts.push(drum(0.055, 0.02, 10, plus(at, [0.0, 0.004, 0.0]), brass()));
        parts.extend(bottled(at, i + 7, lamp));
    }
    carried(parts, [0.0; 3], id_quat(), 1.0)
}

/// A rug in rings of two colours.
fn rug(at: [f32; 3], r: f32) -> Vec<Generator> {
    [
        (1.0, 0.008, velvet()),
        (0.88, 0.011, finish([0.48, 0.36, 0.17], 0.95, 0.0)),
        (0.80, 0.014, moleskin()),
        (0.46, 0.017, velvet()),
        (0.36, 0.020, finish([0.48, 0.36, 0.17], 0.95, 0.0)),
        (0.28, 0.023, moleskin()),
    ]
    .into_iter()
    .map(|(k, h, coat)| drum(r * k, h, 24, plus(at, [0.0, h / 2.0 + 0.015, 0.0]), coat))
    .collect()
}

/// A spider's net across the corner of the ceiling at `at`, reaching along
/// +X and +Z by `e` and `f`.
fn web(at: [f32; 3], [e, f]: [f32; 2]) -> Vec<Generator> {
    let silk = finish([0.50, 0.52, 0.52], 0.8, 0.0);
    let mut parts = Vec::new();
    let ends = [
        [e * 0.62, 0.0, 0.0],
        [e * 0.42, -0.24, f * 0.14],
        [e * 0.20, -0.44, f * 0.22],
        [e * 0.10, -0.26, f * 0.44],
        [0.0, 0.0, f * 0.62],
    ];
    for end in ends {
        parts.push(rod(
            at,
            plus(at, end),
            [0.0042, 0.0032].map(|r: f32| r.max(0.0101) * 0.5 + 0.005),
            silk.clone(),
        ));
    }
    for k in [0.45, 0.72, 0.95] {
        for pair in ends.windows(2) {
            let [a, b] = [pair[0], pair[1]].map(|end| plus(at, end.map(|v| v * k)));
            parts.push(rod(a, b, [0.0101; 2], silk.clone()));
        }
    }
    parts
}

fn room() -> Vec<Generator> {
    let joinery = Joinery {
        board: walnut(),
        leg: walnut(),
        pad: Some(velvet()),
    };
    let mut parts = Vec::new();
    // The left wall looks to +X.
    let from_left = quat_y(-FRAC_PI_2);
    let from_right = quat_y(FRAC_PI_2);
    parts.extend(carried(
        hearth(),
        on(-SIDE + 0.01, 0.0, HEARTH),
        from_left,
        1.0,
    ));
    // The fire stands in the room's own frame: nothing that burns is turned.
    parts.push(
        Fire::in_colour(GREEN, 0.85)
            .on(0.17)
            .smokeless()
            .lit(Lamp::Fire { over: 1.9 })
            .at(on(-SIDE + 0.41, 0.36, HEARTH), 0x6EEF),
    );
    parts.extend(carried(
        portrait(),
        on(-SIDE + 0.535, 2.24, HEARTH + 0.02),
        quat_mul(from_left, quat_z(0.07)),
        1.0,
    ));
    parts.extend(rug(on(-1.55, 0.0, HEARTH), 1.05));
    for (z, turn, cloth) in [
        (HEARTH - 0.82, 0.38, moleskin()),
        (HEARTH + 0.90, -0.38, velvet()),
    ] {
        parts.extend(carried(
            wing_chair(&cloth),
            on(-1.38, 0.0, z),
            quat_y(FRAC_PI_2 + turn),
            1.0,
        ));
    }
    // Somebody comes past the raven on the way to the fire.
    parts.extend(stuffed((on(-2.98, 0.0, -0.66), quat_y(-2.2))));
    parts.extend(clock((on(-0.72, 0.0, FAR - 0.05), quat_z(0.030))));
    // The bar across the corner, and who stands behind it.
    parts.extend(carried(bar(), on(1.98, 0.0, 1.48), id_quat(), 1.0));
    parts.extend(carried(
        bottles(),
        on(2.02, 0.0, FAR - 0.05),
        id_quat(),
        1.0,
    ));
    parts.push(keeper(
        on(2.0, 0.0, 2.30),
        1.0,
        ThemeArchetype::GothicHorror,
        0x006A_7E11,
    ));
    for x in [1.32, 2.30] {
        parts.extend(carried(stool(), on(x, 0.0, 0.84), quat_y(PI), 1.0));
    }
    // By the right window a settle and a table, cards dealt.
    parts.extend(carried(
        joinery.settle(1.40, 2),
        on(SIDE - 0.36, 0.0, -0.82),
        from_right,
        1.0,
    ));
    parts.extend(carried(
        table(0.44, 3),
        on(2.28, 0.0, -0.84),
        id_quat(),
        1.0,
    ));
    parts.extend(carried(
        joinery.chair(),
        on(1.50, 0.0, -0.84),
        quat_y(-FRAC_PI_2 - 0.12),
        1.0,
    ));
    // By the left window a bench and a smaller one.
    parts.extend(carried(
        joinery.settle(1.50, 2),
        on(-2.25, 0.0, NEAR + 0.36),
        quat_y(PI),
        1.0,
    ));
    parts.extend(carried(pegs(), on(1.62, 0.0, NEAR + 0.06), quat_y(PI), 1.0));
    parts.extend(chandelier(on(0.15, HIGH + 0.01, 0.10), 0.80));
    parts.extend(web(on(SIDE - 0.03, HIGH - 0.03, NEAR + 0.03), [-1.0, 1.0]));
    parts.extend(web(on(-SIDE + 0.03, HIGH - 0.03, FAR - 0.03), [1.0, -1.0]));
    burning(parts)
}

/// A bar stool, its front to -Z.
fn stool() -> Vec<Generator> {
    let mut parts = vec![
        firm(drum(0.19, 0.06, 14, [0.0, 0.70, 0.0], velvet())),
        drum(0.20, 0.03, 14, [0.0, 0.665, 0.0], walnut()),
        drum(0.165, 0.022, 14, [0.0, 0.28, 0.0], brass()),
    ];
    for i in 0..4 {
        let turn = FRAC_PI_2 * i as f32 + 0.78;
        let [x, z] = [turn.cos(), turn.sin()];
        parts.push(rod(
            [0.19 * x, 0.0, 0.19 * z],
            [0.11 * x, 0.66, 0.11 * z],
            [0.020, 0.024],
            walnut(),
        ));
    }
    parts.push(seat([0.0, 0.73, 0.0], 1));
    parts
}

fn build_tree() -> Generator {
    const DECK: [f32; 2] = [-3.40, 3.85];
    let (left, right) = (-4.75, 4.20);
    let wide = right - left;
    let middle = [(left + right) / 2.0, (DECK[0] + DECK[1]) / 2.0];
    let deep = DECK[1] - DECK[0];
    let mut root = footing(wide - 0.2, deep - 0.2, middle, 6.3);
    let mut parts = vec![
        firm(slab(
            [wide - 0.06, 0.76, deep - 0.06],
            [middle[0], FLOOR - 0.14 - 0.38, middle[1]],
            Coat::Rubble,
        )),
        firm(slab(
            [wide, 0.15, deep],
            [middle[0], FLOOR - 0.075, middle[1]],
            Coat::Flags,
        )),
    ];
    parts.extend(carried(
        stoop(FLOOR, 2.1, Coat::Trim),
        [0.0, 0.0, DECK[0]],
        id_quat(),
        1.0,
    ));
    parts.extend(walls());
    parts.extend(door());
    parts.extend(carried(
        upper(),
        on(0.0, HIGH + 0.22, 0.0),
        quat_z(LEAN),
        1.0,
    ));
    parts.extend(outside());
    parts.extend(sign());
    let bench = Joinery {
        board: Coat::Wood.into(),
        leg: Coat::Wood.into(),
        pad: None,
    };
    parts.extend(before(&bench));
    parts.extend(room());
    for part in bind_tight(massed(parts)) {
        attach(&mut root, part);
    }
    root
}
