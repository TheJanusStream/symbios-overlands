//! What a game ends with: something that was not there before, and is seen
//! from the other end of the world (#2120).

use super::*;
use crate::making::light::{Lamp, lit};
use crate::making::{Emitter, cylinder, id_quat, prim, sphere};
use crate::pds::generator::{EmitterShape, ParticleBlendMode};
use crate::pds::texture::{SovereignMaterialSettings, SovereignTextureConfig};
use crate::pds::{Fp, Fp3};
use crate::room::finds::stand::Thing;

/// What a prize is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Sight {
    /// Rockets over a cup.
    Fireworks,
    /// Lamps that rise into the sky.
    Lanterns,
    /// A beam up to the clouds, sparks about it.
    Beam,
    /// Petals of all colours out of a fountain.
    Petals,
}

const COLOURS: [[f32; 3]; 5] = [
    [1.0, 0.36, 0.2],
    [0.3, 0.75, 1.0],
    [1.0, 0.82, 0.25],
    [0.75, 0.4, 1.0],
    [0.35, 1.0, 0.55],
];

fn glow(color: [f32; 3], strength: f32) -> SovereignMaterialSettings {
    SovereignMaterialSettings {
        base_color: Fp3(color),
        emission_color: Fp3(color),
        emission_strength: Fp(strength),
        roughness: Fp(0.4),
        ..Default::default()
    }
}

fn faded([r, g, b]: [f32; 3], a: f32) -> [f32; 4] {
    [r, g, b, a]
}

fn sprite() -> SovereignTextureConfig {
    SovereignTextureConfig::SoftDisc(Default::default())
}

/// One rocket's burst `up` metres over the ground.
fn burst(color: [f32; 3], at: [f32; 3], seed: u64) -> Generator {
    Emitter {
        shape: EmitterShape::Sphere { radius: Fp(0.4) },
        rate: 0.0,
        burst: 60,
        max: 130,
        life: (1.1, 1.9),
        speed: (6.0, 11.0),
        gravity: 0.35,
        accel: [0.0; 3],
        drag: 0.9,
        size: (0.55, 0.12),
        start_color: faded(color, 1.0),
        end_color: faded(color, 0.0),
        blend: ParticleBlendMode::Additive,
        sprite: sprite(),
    }
    .at(at, seed)
}

/// What goes up from the ground all the time.
fn rising(color: [f32; 3], count: f32, wide: f32, size: f32, speed: f32, seed: u64) -> Generator {
    let life = 9.0;
    Emitter {
        shape: EmitterShape::Box {
            half_extents: Fp3([wide, 0.2, wide]),
        },
        rate: count / life,
        burst: 0,
        max: count as u32 + 8,
        life: (life * 0.7, life),
        speed: (0.1, 0.4),
        gravity: 0.0,
        accel: [0.05, speed / life * 2.0, 0.02],
        drag: 0.0,
        size: (size, size * 0.6),
        start_color: faded(color, 1.0),
        end_color: faded(color, 0.0),
        blend: ParticleBlendMode::Additive,
        sprite: sprite(),
    }
    .at([0.0, 1.6, 0.0], seed)
}

/// The prize as a piece: a cup on its steps, and over it what is seen from
/// afar. Hidden until the game is won.
pub(super) fn make(table: &mut Table) -> Thing {
    let sight = table.roll.pick(&[
        Sight::Fireworks,
        Sight::Fireworks,
        Sight::Lanterns,
        Sight::Beam,
        Sight::Petals,
    ]);
    let seed = u64::from(table.roll.seed32());
    let color = |k: u64| COLOURS[((seed + k) % COLOURS.len() as u64) as usize];
    let gold = SovereignMaterialSettings {
        base_color: Fp3([0.95, 0.68, 0.2]),
        emission_color: Fp3([1.0, 0.6, 0.15]),
        emission_strength: Fp(0.25),
        roughness: Fp(0.25),
        metallic: Fp(0.9),
        ..Default::default()
    };
    let top = made::DAIS;
    let mut built = made::dais(1.9, &table.coats);
    // The steps are drawn from a stone a quarter of a metre in the ground.
    let up = |y: f32| y + 0.25;
    let mut parts = vec![
        prim(
            cylinder(0.16, 0.5, 12, gold.clone()),
            [0.0, up(top + 0.25), 0.0],
            id_quat(),
        ),
        prim(
            sphere(0.42, 3, gold.clone()),
            [0.0, up(top + 0.85), 0.0],
            id_quat(),
        ),
        prim(
            cylinder(0.46, 0.34, 16, gold),
            [0.0, up(top + 1.08), 0.0],
            id_quat(),
        ),
        lit(
            prim(
                sphere(0.2, 3, glow([1.0, 0.8, 0.4], 3.0)),
                [0.0, up(top + 1.5), 0.0],
                id_quat(),
            ),
            Lamp::Beacon { over: 3.0 },
        ),
    ];
    match sight {
        Sight::Fireworks => {
            for (k, at) in [[0.0, 19.0, 0.0], [7.0, 15.0, 3.0], [-6.0, 17.0, -4.0]]
                .into_iter()
                .enumerate()
            {
                parts.push(burst(color(k as u64), at, seed + k as u64));
            }
        }
        Sight::Lanterns => {
            for k in 0..2 {
                parts.push(rising(color(k), 22.0, 5.0, 0.75, 26.0, seed + k));
            }
        }
        Sight::Beam => {
            let mut beam = glow(color(0), 1.6);
            beam.base_color = Fp3(color(0));
            parts.push(prim(
                cylinder(0.22, 60.0, 10, beam),
                [0.0, 32.0, 0.0],
                id_quat(),
            ));
            parts.push(rising(color(1), 40.0, 1.6, 0.3, 22.0, seed));
        }
        Sight::Petals => {
            for k in 0..3 {
                parts.push(
                    Emitter {
                        shape: EmitterShape::Point,
                        rate: 16.0,
                        burst: 0,
                        max: 60,
                        life: (2.2, 3.4),
                        speed: (7.0, 10.0),
                        gravity: 0.6,
                        accel: [0.0, 6.0, 0.0],
                        drag: 0.35,
                        size: (0.34, 0.2),
                        start_color: faded(color(k), 1.0),
                        end_color: faded(color(k), 0.3),
                        blend: ParticleBlendMode::Alpha,
                        sprite: sprite(),
                    }
                    .at([0.0, up(top + 1.6), 0.0], seed + k),
                );
            }
        }
    }
    built.children.extend(parts);
    table.make("prize", 2.2, built)
}

/// Where a game that ends in the town has its prize: before the visitor's
/// first view, and the plate to go again from beside it.
pub(super) fn home(field: &Field, table: &mut Table) -> Option<(Thing, Thing)> {
    let ahead = |out: f32| {
        [
            field.home[0] + field.toward[0] * out,
            field.home[1] + field.toward[1] * out,
        ]
    };
    // Its steps not over the foot of the board, nor at the visitor's.
    let clear = |p: &[f32; 2]| table.off(*p) > 4.2 && apart(*p, field.arrival) > 7.0;
    let at = [20.0, 26.0, 14.0, 34.0]
        .into_iter()
        .map(ahead)
        .filter(|&p| field.walked.under(p) == Under::Land)
        .filter_map(|p| field.room_by(p, 2.2, 0.0, 14.0))
        .find(clear)
        .or_else(|| field.room_by(field.home, 2.2, 14.0, 30.0).filter(clear))
        .or_else(|| {
            let near = |least| field.street_by(field.arrival, 2.2, least, 44.0);
            [8.0, 12.0, 16.0, 22.0]
                .into_iter()
                .filter_map(near)
                .find(clear)
        })
        .or_else(|| field.street_by(field.arrival, 2.2, 8.0, 44.0))?;
    let prize = make(table);
    table.stand(&prize, at, field.toward.map(|v| -v), None);
    let again = again(field, table, at, 6.0)?;
    Some((prize, again))
}

/// A plate that starts the game over, `off` metres from `at`: it is there
/// once the game is won.
pub(super) fn again(field: &Field, table: &mut Table, at: [f32; 2], off: f32) -> Option<Thing> {
    // Not at the feet of whoever arrives, where there is another place.
    let apart_from_them = |p: [f32; 2]| apart(p, field.arrival) > 6.0;
    let spot = field
        .room_where(at, 1.5, off, off + 12.0, apart_from_them)
        .or_else(|| field.room_by(at, 1.5, off, off + 12.0))
        .or_else(|| field.street_by(at, 1.5, off, off + 24.0))?;
    let coats = table.coats;
    let mut plate = made::board("Once more?\nStep on the light.", [1.2, 0.5], &coats);
    // Behind the light, seen over it.
    plate.transform.translation = Fp3([0.0, 0.0, 1.5]);
    let light = prim(
        cylinder(0.95, 0.3, 20, glow(coats.glow, 1.4)),
        [0.0, 0.13, 0.0],
        id_quat(),
    );
    let again = table.area("again", 2.0, vec![light, plate]);
    let back = unit([at[0] - spot[0], at[1] - spot[1]]);
    table.stand(&again, spot, back, None);
    table.wear(field, spot, back);
    Some(again)
}

/// A shaft of light over a point, to go to: a child of an area that is
/// waited for.
pub(super) fn shaft(coats: &Coats) -> Generator {
    prim(
        cylinder(0.07, 14.0, 8, glow(coats.glow, 1.8)),
        [0.0, 7.2, 0.0],
        id_quat(),
    )
}
