//! Fortified ruin - the landmark of a Post-Apocalypse holdout: the tail of
//! an airliner that came down here and has been lived in since (#972).
//! Where it broke, its round end is closed with a wall of old windows and a
//! house door; the ribs that stand out before it carry a creeper and jars of
//! light; and on the tall fin somebody has painted a sun over the old
//! airline's colours. One of its engines turns in the wind on a mast, the
//! ring of the other is the hearth, the seats stand round it, and a fence of
//! doors and tin keeps the goats out of the lettuces.

use std::f32::consts::{FRAC_PI_2, PI};

use crate::catalogue::items::fx::light::{Lamp, lit};
use crate::catalogue::items::util::{
    attach, bind_walls, boss, carried, cushion, drum, firm, footing, hoop, id_quat, jitter, limb,
    plus, quat_mul, quat_x, quat_y, quat_z, slab, steady, thrown, tipped, turned, turning, turns,
    with_cut, worn,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::coats::{BONE, CORAL, Coat, DENIM, Hue, SUN, TURQUOISE};
use super::fx;
use super::garden::{bush, creeper, flowers, grass, lettuce, sunflower, tomato};
use super::salvage::{
    bathtub, bottles, bound, bunting, chimes, door_leaf, lights, oil_drum, quilt, rod, stamped,
    tyre, umbrella,
};
use super::stencils::{Sign, cut, fish, hand, sign, star};
use super::yard::{G, door, porthole, stood, window, yard};

pub struct FortifiedRuin;

impl CatalogueEntry for FortifiedRuin {
    fn slug(&self) -> &'static str {
        "fortified_ruin"
    }
    fn name(&self) -> &'static str {
        "Fortified Ruin"
    }
    fn description(&self) -> &'static str {
        "Tail of an airliner made a home: a front of odd windows, its bare ribs a pergola, a painted fin above."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Landmark
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::PostApoc]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::POSTAPOC_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 11.0,
            min_spawn_dist: 52.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The fuselage is drawn along +Z from its broken end at the origin, its
/// axis `AXIS` over the ground, and set down here: the tail runs back to
/// the viewer's left, so that the road sees its windows and its fin.
const AT: [f32; 3] = [-1.70, 0.0, -2.35];
const YAW: f32 = 0.52;
const R: f32 = 2.05;
const AXIS: f32 = G + 2.72;
/// The terrace's top, which is the floor inside.
const TERRACE: f32 = G + 1.05;

/// `parts` of the aircraft, from its own frame to where it lies.
fn landed(parts: Vec<Generator>) -> Vec<Generator> {
    carried(parts, AT, quat_y(YAW), 1.0)
}

fn build_tree() -> Generator {
    let mut whole = landed(fuselage());
    whole.extend(landed(front()));
    whole.extend(landed(tail()));
    whole.extend(terrace());
    whole.extend(fence());
    whole.extend(garden());
    whole.extend(gate());
    let mut root = stood(
        yard([9.6, 9.0]),
        footing(15.2, 14.2, [0.0, 0.0], 11.0),
        whole,
        vec![engine(), landed(lookout()), pergola(), hearth(), signs()],
    );
    root.audio = fx::desolate_wind();
    let mut fire = lit(
        boss(
            [0.42, 0.20, 0.42],
            [8, 16],
            plus(HEARTH, [0.0, 0.42, 0.0]),
            Coat::Ember,
        ),
        Lamp::Fire { over: 1.1 },
    );
    fire.audio = fx::fire_crackle();
    attach(&mut root, fire);
    attach(
        &mut root,
        fx::fire_flame(plus(HEARTH, [0.0, 0.56, 0.0]), 1.1, 0x0A57_F1E1),
    );
    root
}

/// The hull with its cheat lines, its portholes and the belly it lies on.
fn fuselage() -> Vec<Generator> {
    let run = [
        [0.0, AXIS, 0.0, R],
        [0.0, AXIS, 4.3, R],
        [0.0, AXIS + 0.18, 5.9, 1.86],
        [0.0, AXIS + 0.55, 7.5, 1.38],
        [0.0, AXIS + 0.90, 9.0, 0.78],
        [0.0, AXIS + 1.08, 10.1, 0.26],
    ];
    let mut parts = vec![firm(limb(&run, [32, 4], Coat::Worn(Hue::Bone)))];
    for side in [-1.0, 1.0] {
        // Two lines of paint along it, narrow enough to lie on the round.
        for (k, (y, high, coat)) in [
            (0.34, 0.20, CORAL),
            (-0.46, 0.34, TURQUOISE),
            (-0.72, 0.10, SUN),
        ]
        .into_iter()
        .enumerate()
        {
            let x = (R * R - y * y).sqrt();
            let lean = quat_z(side * f32::asin(y / R));
            parts.push(tipped(
                slab(
                    [0.045, high, 4.42 - 0.10 * k as f32],
                    [side * x, AXIS + y, 2.24],
                    coat,
                ),
                lean,
            ));
        }
        for i in 0..7 {
            let z = 0.72 + 0.58 * i as f32;
            let glass = match (i * 2 + (side > 0.0) as usize) % 5 {
                0 | 3 => Coat::Room,
                1 => Coat::Honey,
                _ => Coat::Glass,
            };
            parts.extend(porthole(
                [side * R, AXIS - 0.06, z],
                -side * FRAC_PI_2,
                0.165,
                glass,
            ));
        }
        // Patches where it was torn: tin in other colours.
        parts.extend(stamped(
            quilt(
                [1.36, 0.80],
                [3, 2],
                &[TURQUOISE, SUN, BONE, CORAL, DENIM],
                6,
            ),
            [side * 1.72, AXIS - 1.20, 2.30 + 0.8 * side],
            quat_mul(quat_y(-side * FRAC_PI_2), quat_x(0.62)),
        ));
        // The tyres and earth it was chocked with.
        for (k, z) in [0.9, 3.5].into_iter().enumerate() {
            let at = [side * (1.72 + 0.05 * k as f32), G + 0.13, z];
            parts.push(tyre(
                0.44,
                0.26,
                at,
                quat_y(k as f32),
                if k == 1 { SUN } else { Coat::Rubber },
            ));
        }
    }
    parts.push(firm(cushion(
        [1.62, 0.95, 2.9],
        [0.7, 0.5],
        [10, 24],
        [0.0, G + 0.02, 2.6],
        Coat::Ground,
    )));
    for i in 0..8 {
        let side = if i % 2 == 0 { -1.0 } else { 1.0 };
        let z = 0.55 + 0.62 * i as f32;
        parts.extend(grass([side * 1.52, G + 0.05, z], 0.46, i % 3));
    }
    parts
}

/// The wall that closes the broken end: boards, a door, four windows that
/// were never made for each other.
fn front() -> Vec<Generator> {
    let face = -0.02;
    let mut parts = vec![
        firm(tipped(
            drum(
                R - 0.05,
                0.24,
                32,
                [0.0, AXIS, face + 0.10],
                Coat::PaintedBoards(Hue::Turquoise, 0.16),
            ),
            quat_x(FRAC_PI_2),
        )),
        tipped(
            hoop([R, 0.075], [8, 40], [0.0, AXIS, face], CORAL),
            quat_x(FRAC_PI_2),
        ),
    ];
    let floor = TERRACE;
    let on = |x: f32, y: f32| [x, floor + y, face - 0.026];
    parts.extend(door(
        [0.92, 2.02],
        on(0.62, 0.0),
        id_quat(),
        [CORAL, SUN],
        Coat::Room,
    ));
    // A shop's window, a bus's, bottles in mortar, a washing machine's door.
    parts.extend(window(
        [1.12, 0.92],
        on(-0.82, 1.30),
        id_quat(),
        BONE,
        Coat::Room,
    ));
    parts.extend(window(
        [0.94, 0.46],
        on(-0.28, 2.32),
        id_quat(),
        SUN,
        Coat::Honey,
    ));
    parts.push(slab([0.68, 0.50, 0.06], on(-1.02, 0.42), Coat::Concrete));
    parts.push(bottles(
        [0.61, 0.44],
        plus(on(-1.02, 0.42), [0.0, 0.0, -0.046]),
        id_quat(),
        5,
    ));
    parts.extend(porthole(
        plus(on(0.70, 2.55), [0.0, 0.0, 0.0]),
        0.0,
        0.24,
        Coat::Room,
    ));
    parts.extend(porthole(
        plus(on(-1.30, 2.08), [0.0, 0.0, 0.0]),
        0.0,
        0.15,
        Coat::Mint,
    ));
    parts.extend(stamped(
        quilt([0.72, 0.62], [2, 2], &[SUN, BONE, CORAL, DENIM], 2),
        plus(on(-0.24, 0.40), [0.0, 0.0, -0.004]),
        id_quat(),
    ));
    parts.push(hand(
        0.30,
        plus(on(1.42, 1.15), [0.0, 0.0, -0.01]),
        quat_z(-0.15),
        BONE,
    ));
    // The sill of the shop window, and what stands on it.
    let sill = plus(on(-0.82, 0.78), [0.0, 0.0, -0.12]);
    parts.push(slab([1.26, 0.06, 0.26], sill, Coat::Wood));
    for (salt, x) in [0.40, 0.02, -0.38].into_iter().enumerate() {
        let foot = plus(sill, [x, 0.03, 0.0]);
        parts.extend(flowers(foot, 0.12, 0.24, 5, [CORAL, SUN], salt));
    }
    parts
}

/// The [`ribs`] where they lie, and the chimes on one of them: what swings
/// stands square to the piece's own frame, or its turn would carry it off.
fn pergola() -> Vec<Generator> {
    let mut parts = landed(ribs());
    let hook = turned(quat_y(YAW), [-1.30, AXIS + 1.32, -0.95]);
    parts.push(chimes(plus(AT, hook), 6));
    parts
}

/// The ribs and stringers that stick out where the hull broke: a pergola.
fn ribs() -> Vec<Generator> {
    let mut parts = Vec::new();
    for (k, z) in [-0.95, -1.85].into_iter().enumerate() {
        let r = R - 0.02 - 0.015 * k as f32;
        let mut rib = hoop(
            [r, 0.050],
            [8, 40],
            [0.0, AXIS, z],
            if k == 0 { BONE } else { TURQUOISE },
        );
        // Broken off where the terrace begins.
        rib.kind = with_cut(rib.kind, [0.40 + 0.02 * k as f32, 1.0], [0.0, 1.0], 0.0);
        let mut turn = quat_x(-FRAC_PI_2);
        turn = quat_mul(quat_z(-0.60 - 0.06 * k as f32), turn);
        parts.push(tipped(rib, turn));
    }
    for i in 0..9 {
        let turn = -0.30 + (PI + 0.60) * i as f32 / 8.0;
        let [x, y] = [(R - 0.02) * turn.cos(), AXIS + (R - 0.02) * turn.sin()];
        let far = -1.95 - 0.32 * jitter(i, 4).abs();
        parts.push(rod(
            [x, y, 0.04],
            [x, y, far],
            0.030,
            if i % 2 == 0 { BONE } else { Coat::Steel },
        ));
    }
    // The creeper over the top, and lights from rib to rib.
    let arc: Vec<Generator> = (0..6)
        .map(|i| {
            // Each over one of the stringers, which carries it.
            let turn = 0.635 + 0.4675 * i as f32;
            let out = R + 0.01;
            let at = [out * turn.cos(), out * turn.sin(), 0.12 * jitter(i, 1)];
            let lie = quat_mul(quat_z(turn - FRAC_PI_2), quat_x(FRAC_PI_2 - 0.25));
            let lie = quat_mul(lie, quat_z(jitter(i, 3)));
            let coat = [Coat::Leaf, Coat::Shade, Coat::Leaf, Coat::Shoot][i % 4];
            super::garden::spray(0.62, at, lie, coat)
        })
        .collect();
    for (k, z) in [-0.50, -1.02, -1.48].into_iter().enumerate() {
        let on = quat_z(0.05 * k as f32 - 0.05);
        parts.extend(stamped(arc.clone(), [0.0, AXIS, z], on));
    }
    parts.extend(lights(
        [1.72, AXIS + 0.98, -1.86],
        [-1.72, AXIS + 0.98, -1.86],
        0.22,
        8,
    ));
    let lamp = [0.0, AXIS + R - 0.28, -0.95];
    parts.push(rod(lamp, [0.0, AXIS + R - 0.03, -0.95], 0.014, Coat::Dark));
    parts.push(super::salvage::hub_cap(
        0.20,
        plus(lamp, [0.0, -0.05, 0.0]),
        id_quat(),
    ));
    parts.push(lit(
        drum(0.12, 0.09, 16, plus(lamp, [0.0, -0.09, 0.0]), Coat::Lamp),
        Lamp::Street { over: 4.4 },
    ));
    parts.push(rod(
        [-1.30, AXIS + 1.56, -0.95],
        [-1.30, AXIS + 1.32, -0.95],
        0.010,
        Coat::Dark,
    ));
    parts
}

/// The fin with its sun, the tailplanes, the cone at the end.
fn tail() -> Vec<Generator> {
    // A fin's outline as shares of its box: root below, leading edge left.
    const SWEPT: [[f32; 2]; 5] = [
        [0.0, 0.0],
        [0.96, 0.0],
        [1.0, 1.0],
        [0.64, 1.0],
        [0.10, 0.10],
    ];
    let mut parts = Vec::new();
    // In its own plane the fin runs along Z: 4.4 m of chord, 4.9 m high.
    let [chord, high] = [4.60, 4.90];
    let middle = [0.0, AXIS + 1.12 + high / 2.0, 7.70];
    for side in [-1.0, 1.0] {
        let out = quat_y(-side * FRAC_PI_2);
        // The outline starts at the nose: seen from the other side, mirrored.
        let seen = |[u, v]: [f32; 2]| if side > 0.0 { [u, v] } else { [1.0 - u, v] };
        let outline = SWEPT.map(seen);
        let on = |away: f32| [side * (0.13 + away), middle[1], middle[2]];
        parts.push(cut(&outline, [chord, high], on(0.0), out, TURQUOISE));
        // Two bands across its foot, as an airline has them.
        let band = |low: f32, up: f32, away: f32, coat: Coat| {
            let share = |v: f32| 0.10 + (v - 0.10) * 0.60;
            let end = |v: f32| 0.96 + 0.04 * v;
            let strip = [
                [share(low), 0.0],
                [end(low), 0.0],
                [end(up), 1.0],
                [share(up), 1.0],
            ];
            let strip = strip.map(seen);
            let y = middle[1] + ((low + up) / 2.0 - 0.5) * high;
            cut(
                &strip,
                [chord, (up - low) * high],
                [side * (0.13 + away), y, middle[2]],
                out,
                coat,
            )
        };
        parts.push(band(0.14, 0.24, 0.012, CORAL));
        parts.push(band(0.26, 0.30, 0.012, SUN));
        // The sun, high on it.
        let heart = [side * 0.146, AXIS + 1.12 + 3.10, 8.70];
        parts.push(cut(&star(12, 0.60), [2.30; 2], heart, out, SUN));
        parts.push(tipped(
            drum(0.60, 0.05, 28, plus(heart, [side * 0.004, 0.0, 0.0]), CORAL),
            quat_mul(out, quat_x(FRAC_PI_2)),
        ));
        parts.push(tipped(
            drum(
                0.44,
                0.05,
                28,
                plus(heart, [side * 0.018, 0.0, 0.0]),
                Coat::Lemon,
            ),
            quat_mul(out, quat_x(FRAC_PI_2)),
        ));
        // The tailplane on this side: two sheets and a rounded edge.
        let root = [side * 0.75, AXIS + 0.72, 7.70];
        let tip = [side * 4.10, AXIS + 0.98, 8.62];
        let lead = [root[0], root[1], root[2] - 0.75];
        parts.push(limb(
            &[
                [lead[0], lead[1], lead[2], 0.13],
                [tip[0], tip[1], tip[2] - 0.20, 0.075],
            ],
            [10, 2],
            BONE,
        ));
        let plane = [[0.0, 0.0], [1.0, 0.70], [1.0, 1.16], [0.0, 1.0]];
        let plane: Vec<[f32; 2]> = plane
            .into_iter()
            .map(|[u, v]| if side > 0.0 { [u, v] } else { [1.0 - u, v] })
            .collect();
        let lift = quat_z(side * f32::atan2(0.26, 3.35));
        for (e, coat) in [(-0.075, Coat::Steel), (0.075, TURQUOISE)] {
            parts.push(cut(
                &plane,
                [3.36, 2.05],
                [side * 2.42, AXIS + 0.85 + e, 7.98],
                quat_mul(lift, quat_x(FRAC_PI_2)),
                coat,
            ));
        }
        parts.push(rod(
            [side * 0.75, AXIS + 0.72, 9.0],
            [side * 4.10, AXIS + 0.98, 9.36],
            0.055,
            BONE,
        ));
        parts.push(rod(
            [side * 4.10, AXIS + 0.98, 8.45],
            [side * 4.10, AXIS + 0.98, 9.40],
            0.078,
            CORAL,
        ));
    }
    // The fin's edges, which close it.
    let foot = AXIS + 1.12;
    let z0 = middle[2] - chord / 2.0;
    let edge = |a: [f32; 2], b: [f32; 2], thick: [f32; 2], coat: Coat| {
        limb(
            &[
                [0.0, foot + a[1], z0 + a[0], thick[0]],
                [0.0, foot + b[1], z0 + b[0], thick[1]],
            ],
            [10, 2],
            coat,
        )
    };
    parts.push(edge([0.0, 0.0], [0.46, 0.49], [0.10, 0.15], BONE));
    parts.push(edge([0.46, 0.49], [2.94, 4.90], [0.15, 0.13], BONE));
    parts.push(edge([2.94, 4.90], [4.60, 4.90], [0.14, 0.13], CORAL));
    parts.push(edge([4.60, 4.90], [4.42, 0.0], [0.13, 0.14], BONE));
    parts
}

/// A post for the watch on the back of the hull: a rail, an umbrella, a
/// telescope of pipe, a ladder.
fn lookout() -> Vec<Generator> {
    let top = AXIS + R + 0.10;
    let z = 2.60;
    let mut parts = vec![
        slab([1.72, 0.12, 1.90], [0.0, top, z], Coat::Boards(0.15)),
        slab([0.12, 0.42, 1.60], [-0.62, top - 0.24, z], Coat::Wood),
        slab([0.12, 0.42, 1.60], [0.62, top - 0.24, z], Coat::Wood),
    ];
    let corners = [[-0.80, -0.88], [0.80, -0.88], [0.80, 0.88], [-0.80, 0.88]];
    for (k, [x, dz]) in corners.into_iter().enumerate() {
        parts.push(rod(
            [x, top - 0.02, z + dz],
            [x, top + 0.98, z + dz],
            0.028,
            SUN,
        ));
        let [x2, dz2] = corners[(k + 1) % 4];
        for y in [0.50, 0.96] {
            parts.push(rod(
                [x, top + y, z + dz],
                [x2, top + y, z + dz2],
                0.022,
                SUN,
            ));
        }
    }
    // Two tins wired to the rail, a car door for a shield toward the road.
    parts.extend(stamped(
        door_leaf(CORAL, Coat::Honey),
        [0.0, top + 0.55, z - 0.96],
        id_quat(),
    ));
    parts.extend(stamped(
        umbrella(1.18, [SUN, BONE], 2.28),
        [0.18, top + 2.28, z + 0.25],
        quat_z(-0.06),
    ));
    // The telescope on its three legs.
    let eye = [-0.45, top + 1.12, z - 0.30];
    let look = turned(quat_y(0.35), [0.0, 0.16, -1.0]);
    let along = |t: f32| plus(eye, look.map(|v| v * t));
    parts.push(rod(along(-0.30), along(0.18), 0.040, Coat::Amber));
    parts.push(rod(along(0.10), along(0.62), 0.058, Coat::Chrome));
    for (_, turn) in turns(3) {
        parts.push(rod(
            eye,
            plus(eye, [0.24 * turn.cos(), -1.08, 0.24 * turn.sin()]),
            0.014,
            Coat::Wood,
        ));
    }
    // The ladder up the far flank.
    for dz in [1.02, 1.42] {
        parts.push(rod(
            [2.55, G - 0.05, z + dz],
            [0.92, top + 0.10, z + dz],
            0.028,
            Coat::Steel,
        ));
    }
    for i in 0..10 {
        let t = 0.08 + 0.092 * i as f32;
        let [x, y] = [2.55 - 1.63 * t, G - 0.05 + (top + 0.15 - G) * t];
        parts.push(rod([x, y, z + 0.99], [x, y, z + 1.45], 0.018, Coat::Steel));
    }
    parts
}

/// The terrace before the door: broken runway, its steps, its rail.
fn terrace() -> Vec<Generator> {
    let turn = quat_y(YAW);
    let on = |x: f32, y: f32, z: f32| plus(AT, turned(turn, [x, y, z]));
    let stand = |part: Generator| firm(tipped(part, turn));
    let mut parts = vec![stand(worn(
        [5.60, 1.20, 2.90],
        0.06,
        on(0.0, TERRACE - 0.60, -1.30),
        Coat::Concrete,
    ))];
    // What was painted on the runway goes on over its edge.
    for i in 0..5 {
        let x = 1.90 - 0.95 * i as f32;
        parts.push(tipped(
            slab(
                [0.42, 0.016, 2.30],
                on(x, TERRACE + 0.004, -1.42),
                if i == 2 { SUN } else { BONE },
            ),
            turn,
        ));
    }
    for k in 0..3 {
        let k = k as f32;
        let high = 0.35 * (3.0 - k);
        parts.push(stand(slab(
            [1.90 - 0.03 * k, high, 0.42],
            on(0.62, G + high / 2.0 - 0.02 - 0.012 * k, -2.94 - 0.40 * k),
            if (k as usize).is_multiple_of(2) {
                Coat::Concrete
            } else {
                SUN
            },
        )));
    }
    for (i, (x, coat)) in [(-1.10, CORAL), (-1.75, BONE), (-2.40, TURQUOISE)]
        .into_iter()
        .enumerate()
    {
        let lean = quat_mul(turn, quat_z(0.25 * jitter(i, 2)));
        parts.push(hand(0.44, on(x, G + 0.52, -2.762), lean, coat));
    }
    parts
}

/// Where the ring of the second engine lies.
const HEARTH: [f32; 3] = [1.95, G, -6.10];

/// The hearth in an engine's cowl, a row of cabin seats, a pot over it.
fn hearth() -> Vec<Generator> {
    let cowl = [
        (0.78, 0.0),
        (0.92, 0.02),
        (0.98, 0.22),
        (0.90, 0.42),
        (0.80, 0.46),
        (0.72, 0.40),
        (0.70, 0.10),
        (0.0, 0.10),
    ];
    let mut parts = vec![
        firm(thrown(&cowl, 32, HEARTH, Coat::Worn(Hue::Turquoise))),
        drum(0.74, 0.12, 24, plus(HEARTH, [0.0, 0.20, 0.0]), Coat::Dark),
    ];
    for (i, turn) in turns(6) {
        let turn = turn + 0.3;
        parts.push(rod(
            plus(HEARTH, [0.60 * turn.cos(), 0.26, 0.60 * turn.sin()]),
            plus(
                HEARTH,
                [0.10 * turn.cos(), 0.62 + 0.03 * i as f32, 0.10 * turn.sin()],
            ),
            0.055,
            if i % 3 == 2 { Coat::Wood } else { Coat::Dark },
        ));
    }
    // Three seats in a row, their cloth the airline's, and a plank across
    // two drums.
    let bench = quat_y(-2.35);
    let on = |x: f32, y: f32| plus(HEARTH, turned(bench, [x, y, 2.05]));
    parts.push(tipped(
        firm(slab([2.10, 0.07, 0.42], on(0.0, 0.455), SUN)),
        bench,
    ));
    for (x, coat) in [(-0.72, CORAL), (0.72, DENIM)] {
        parts.push(drum(0.23, 0.44, 18, on(x, 0.21), coat));
    }
    for (yaw, out) in [(2.55, 2.0)] {
        let mut row = Vec::new();
        for k in 0..3 {
            let x = 0.56 * (k as f32 - 1.0);
            let cloth = if k == 1 { CORAL } else { DENIM };
            row.push(firm(cushion(
                [0.25, 0.09, 0.25],
                [0.35; 2],
                [8, 18],
                [x, 0.44, 0.0],
                cloth,
            )));
            row.push(tipped(
                firm(cushion(
                    [0.24, 0.36, 0.075],
                    [0.35; 2],
                    [8, 18],
                    [x, 0.84, 0.27],
                    cloth,
                )),
                quat_x(0.16),
            ));
            row.push(slab([0.30, 0.13, 0.03], [x, 1.06, 0.225], BONE));
        }
        for x in [-0.84, -0.28, 0.28, 0.84] {
            row.push(slab([0.05, 0.05, 0.42], [x, 0.62, -0.02], Coat::Steel));
            row.push(rod([x, 0.62, 0.12], [x, 0.36, 0.10], 0.018, Coat::Steel));
        }
        row.push(slab([1.72, 0.06, 0.40], [0.0, 0.33, 0.02], Coat::Steel));
        for x in [-0.56, 0.56] {
            row.push(rod([x, 0.0, -0.16], [x, 0.32, -0.02], 0.024, Coat::Steel));
            row.push(rod([x, 0.0, 0.20], [x, 0.32, 0.06], 0.024, Coat::Steel));
        }
        let turn = quat_y(yaw);
        let at = plus(HEARTH, turned(turn, [0.0, 0.0, out]));
        parts.extend(stamped(row, at, turn));
    }
    parts
}

/// The other engine on a mast: its fan goes round in the wind.
fn engine() -> Vec<Generator> {
    let [x, z] = [-6.60, 0.60];
    let hub = G + 5.10;
    let at = |dz: f32| [x, hub, z + dz];
    let cowl = [
        (1.02, 1.00),
        (0.90, 1.02),
        (1.10, 0.55),
        (1.24, -0.20),
        (1.26, -0.80),
        (1.18, -1.02),
        (1.10, -1.00),
        (1.06, -0.70),
        (1.02, 0.30),
        (0.92, 0.80),
        (0.0, 0.80),
    ];
    let mut parts = vec![
        firm(drum(
            0.16,
            hub - 0.9 - G + 0.2,
            16,
            [x, (hub - 0.9 + G) / 2.0 - 0.1, z],
            CORAL,
        )),
        drum(0.42, 0.24, 18, [x, G + 0.08, z], Coat::Concrete),
        slab([0.40, 0.50, 1.10], [x, hub - 1.25, z], Coat::Steel),
        tipped(
            thrown(&cowl, 36, at(0.0), Coat::Worn(Hue::Bone)),
            quat_x(FRAC_PI_2),
        ),
        tipped(
            hoop([1.20, 0.062], [8, 40], at(-1.0), CORAL),
            quat_x(FRAC_PI_2),
        ),
    ];
    for (i, turn) in turns(3) {
        let turn = turn + 0.52;
        let foot = [x + 1.05 * turn.cos(), G - 0.05, z + 1.05 * turn.sin()];
        parts.push(rod(
            foot,
            [x, G + 1.75 + 0.02 * i as f32, z],
            0.055,
            Coat::Steel,
        ));
    }
    const BLADE: [[f32; 2]; 6] = [
        [0.34, 0.0],
        [0.66, 0.0],
        [1.0, 0.72],
        [0.92, 1.0],
        [0.18, 1.0],
        [0.0, 0.70],
    ];
    let mut fan = Vec::new();
    for (i, turn) in turns(12) {
        let stand = quat_mul(quat_z(turn), quat_y(0.62));
        let middle = turned(quat_z(turn), [0.0, 0.60, 0.0]);
        let coat = [SUN, BONE, CORAL, BONE][i % 4];
        fan.push(cut(
            &BLADE,
            [0.42, 0.84],
            plus(at(-0.62), middle),
            stand,
            coat,
        ));
    }
    let mut fan = bound(fan);
    fan.push(tipped(
        thrown(
            &[
                (0.0, 0.52),
                (0.06, 0.48),
                (0.20, 0.24),
                (0.25, 0.0),
                (0.0, 0.0),
            ],
            20,
            at(-0.66),
            Coat::Chrome,
        ),
        quat_x(-FRAC_PI_2),
    ));
    let axle = slab([0.16, 0.16, 0.36], at(-0.52), Coat::Iron);
    parts.push(turning(axle, [0.0, 0.0, 1.0], steady(60.0), fan));
    parts.push(tipped(
        drum(0.12, 1.36, 12, at(0.20), Coat::Iron),
        quat_x(FRAC_PI_2),
    ));
    parts
}

/// Panels of fence round the yard behind and beside, two makes of them.
fn fence() -> Vec<Generator> {
    let quilted = [
        TURQUOISE,
        BONE,
        SUN,
        CORAL,
        BONE,
        DENIM,
        Coat::Paint(Hue::Rust),
    ];
    let mut plain = quilt([2.50, 1.30], [4, 2], &quilted, 11);
    let mut doors = vec![slab([2.50, 0.10, 0.10], [0.0, 0.62, 0.05], Coat::Steel)];
    doors.extend(carried(
        door_leaf(TURQUOISE, Coat::Clear),
        [0.70, 0.04, 0.0],
        quat_z(0.02),
        1.0,
    ));
    doors.extend(carried(
        door_leaf(SUN, Coat::Clear),
        [-0.44, 0.05, 0.0],
        quat_z(-0.03),
        1.0,
    ));
    for x in [-1.27, 1.27] {
        for parts in [&mut plain, &mut doors] {
            parts.push(rod([x, -1.0, 0.07], [x, 0.92, 0.07], 0.045, Coat::Steel));
        }
    }
    let mut parts = Vec::new();
    let mut sheets = Vec::new();
    let places: [(f32, f32, f32); 10] = [
        (7.95, -2.10, -1.42),
        (8.35, 0.55, -1.52),
        (8.25, 3.25, -1.75),
        (7.05, 5.60, -2.50),
        (4.65, 7.55, 3.60),
        (1.80, 8.15, 3.10),
        (-1.05, 8.00, 2.92),
        (-3.75, 7.15, 2.55),
        (-5.95, 5.45, 2.20),
        (-7.40, 3.10, 1.80),
    ];
    for (i, (x, z, yaw)) in places.into_iter().enumerate() {
        let panel = if i % 3 == 1 { &doors } else { &plain };
        let at = [x, G + 0.72 - 0.02 * (i % 2) as f32, z];
        parts.extend(stamped(panel.clone(), at, quat_y(yaw)));
        // The solid of a panel is one sheet behind it, painted on the side
        // that looks in: hands and fish by turns.
        let turn = quat_y(yaw);
        let sheet = plus(at, turned(turn, [0.0, -0.04, 0.045]));
        let (coat, on) = [
            (TURQUOISE, SUN),
            (BONE, CORAL),
            (SUN, TURQUOISE),
            (CORAL, BONE),
            (BONE, DENIM),
        ][i % 5];
        sheets.push(tipped(firm(slab([2.48, 1.26, 0.05], sheet, coat)), turn));
        let mut pictures = Vec::new();
        for x in [-0.62, 0.62] {
            let place = [x, 0.02, -0.027];
            if i % 5 % 2 == 0 {
                pictures.push(hand(0.74, place, quat_z(0.25 * x), on));
            } else {
                pictures.extend(fish(0.92, place, id_quat(), on));
            }
        }
        parts.extend(stamped(pictures, sheet, quat_mul(turn, quat_y(PI))));
    }
    parts.extend(bind_walls(sheets));
    parts
}

/// The way in between two pairs of drums.
fn gate() -> Vec<Generator> {
    let mut parts = Vec::new();
    for (e, coat, band) in [(1.0, Hue::Coral, BONE), (-1.0, Hue::Turquoise, SUN)] {
        let x = 0.60 + e * 4.65;
        let z = -7.55 + 0.25 * e;
        for (k, (dx, dz)) in [(0.0, 0.0), (0.66 * e, 0.12)].into_iter().enumerate() {
            let at = [x + dx, G - 0.01, z + dz];
            let hue = if k == 0 { coat } else { Hue::Sun };
            let mut drums = oil_drum(
                at,
                Coat::Paint(hue),
                if k == 0 { band } else { DENIM },
                true,
            )
            .into_iter();
            parts.extend(drums.next().map(firm));
            parts.extend(drums);
            let soil = plus(at, [0.0, 0.80, 0.0]);
            parts.push(drum(0.272, 0.05, 18, soil, Coat::Soil));
            if k == 0 {
                parts.extend(sunflower(soil, 1.8, 0.27, -0.25 * e));
                parts.extend(bush(soil, 0.24, 0.34, 7, 1));
            } else {
                parts.extend(flowers(soil, 0.22, 0.40, 8, [CORAL, BONE], 2));
            }
        }
    }
    parts
}

/// The signs over the way in, and the pennants between them.
fn signs() -> Vec<Generator> {
    let mut parts = Vec::new();
    for e in [1.0, -1.0] {
        let [x, z] = [0.60 + 4.10 * e, -7.65 + 0.25 * e];
        parts.push(rod([x, G - 0.15, z], [x, G + 3.05, z], 0.045, Coat::Steel));
    }
    parts.extend(sign(
        Sign::Way(0.0),
        0.74,
        [4.70, G + 2.62, -7.46],
        quat_y(0.10),
    ));
    parts.extend(sign(
        Sign::Halt,
        0.74,
        [-3.50, G + 2.62, -7.96],
        quat_y(-0.10),
    ));
    parts.extend(bunting(
        [4.70, G + 3.02, -7.40],
        [-3.50, G + 3.02, -7.90],
        0.55,
        22,
    ));
    parts
}

/// The beds along the hull and in the open.
fn garden() -> Vec<Generator> {
    let mut parts = Vec::new();
    // Raised beds of boards, in rows.
    for (i, [x, z, yaw]) in [
        [-5.10, -4.35, 0.30],
        [-7.00, -3.60, 0.30],
        [5.55, -0.95, -1.20],
        [-4.75, 3.50, 0.52],
    ]
    .into_iter()
    .enumerate()
    {
        let turn = quat_y(yaw);
        let on = |dx: f32, y: f32, dz: f32| plus([x, G, z], turned(turn, [dx, y, dz]));
        parts.push(tipped(
            firm(slab([1.30, 0.42, 2.70], on(0.0, 0.17, 0.0), Coat::Wood)),
            turn,
        ));
        parts.push(tipped(
            slab([1.18, 0.05, 2.58], on(0.0, 0.375, 0.0), Coat::Soil),
            turn,
        ));
        for k in 0..4 {
            let dz = -0.96 + 0.64 * k as f32;
            for dx in [-0.30, 0.30] {
                let foot = on(dx, 0.39, dz);
                if i % 2 == 0 {
                    parts.extend(lettuce(foot, 0.24, k % 2));
                } else {
                    parts.extend(tomato(foot, 0.95, 5, k % 2));
                }
            }
        }
    }
    // The washing, between the hull and the fence.
    let [a, b] = [[3.60, G + 1.95, 1.70], [7.10, G + 1.95, 1.10]];
    for [x, y, z] in [a, b] {
        parts.push(rod([x, G - 0.15, z], [x, y + 0.06, z], 0.040, Coat::Steel));
    }
    parts.push(super::salvage::sag(a, b, 0.14, 0.010, Coat::Dark));
    let along = quat_y(-(b[2] - a[2]).atan2(b[0] - a[0]));
    for (i, coat) in [CORAL, BONE, DENIM, SUN, TURQUOISE].into_iter().enumerate() {
        let high = [0.95, 0.62, 0.80][i % 3];
        let peg = super::salvage::hung(a, b, 0.14, 0.14 + 0.18 * i as f32);
        parts.push(tipped(
            slab(
                [0.54, high, 0.030],
                plus(peg, [0.0, 0.03 - high / 2.0, 0.0]),
                coat,
            ),
            along,
        ));
    }
    let tub = [5.70, G, -4.30];
    parts.extend(carried(bathtub(CORAL, Coat::Soil), tub, quat_y(-0.45), 1.0));
    parts.extend(bush(plus(tub, [-0.30, 0.64, 0.10]), 0.24, 0.34, 7, 2));
    parts.extend(flowers(
        plus(tub, [0.25, 0.64, -0.10]),
        0.22,
        0.40,
        8,
        [CORAL, BONE],
        1,
    ));
    // Sunflowers along the hull, where the wall keeps them warm.
    for i in 0..5 {
        let t = i as f32;
        let at = plus(
            AT,
            turned(
                quat_y(YAW),
                [-2.75 - 0.10 * (i % 2) as f32, 0.0, 1.05 + 0.85 * t],
            ),
        );
        parts.extend(sunflower(
            [at[0], G, at[2]],
            1.8,
            0.27,
            0.9 + 0.2 * jitter(i, 4),
        ));
    }
    // Ivy up the terrace.
    parts.extend(creeper(
        &[[0.0, 0.0], [0.35, 0.45], [0.20, 0.95], [0.75, 1.02]],
        0.42,
        plus(AT, turned(quat_y(YAW), [1.70, G, -2.76])),
        quat_y(YAW),
        3,
    ));
    for i in 0..18 {
        let turn = 0.35 * i as f32;
        let out = 6.2 + 2.4 * jitter(i, 8).abs();
        parts.extend(grass(
            [out * turn.cos(), G - 0.01, out * turn.sin()],
            0.36 + 0.08 * (i % 2) as f32,
            i % 3,
        ));
    }
    parts
}
