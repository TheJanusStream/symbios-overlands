//! What the great city's pieces share beyond their walls (#972): the
//! sunburst of 1931, globes that burn at every hour, and who lives here -
//! cats and pigeons.

use std::f32::consts::{FRAC_PI_2, PI};

use crate::catalogue::items::fx::light::{Lamp, lit};
use crate::catalogue::items::util::{
    boss, carried, cone, cuboid_tapered, cylinder_tapered, disc, drum, limb, prim, quat_x, quat_y,
    quat_z, slab, thrown, turning, vane, with_cut,
};
use crate::pds::Generator;

use super::coats::Coat;

/// A half disc that stands up facing the front, its middle at `at`.
pub(super) fn half_disc(radius: f32, thick: f32, at: [f32; 3], coat: Coat) -> Generator {
    let whole = cylinder_tapered(radius, thick, 28, 0.0, coat.into());
    prim(
        with_cut(whole, [0.0, 0.5], [0.0, 1.0], 0.0),
        at,
        quat_x(-FRAC_PI_2),
    )
}

/// The sunburst, `radius` high over `at`, facing the front: rays that widen
/// outward over a dark half disc, and a sun half risen.
pub(super) fn sunburst(radius: f32, rays: usize, at: [f32; 3], back: Coat) -> Vec<Generator> {
    let [x, y, z] = at;
    let long = radius * 0.62;
    let wide = radius * 1.55 / rays as f32;
    let mut parts = vec![half_disc(radius, 0.10, [x, y, z], back)];
    parts.extend((0..rays).map(|i| {
        let turn = PI * (i as f32 + 0.5) / rays as f32;
        let out = radius * 0.62;
        prim(
            cuboid_tapered([wide, long, 0.09], 0.72, Coat::Gilt.into()),
            [x + out * turn.cos(), y + out * turn.sin(), z - 0.05],
            quat_z(turn + FRAC_PI_2),
        )
    }));
    parts.push(half_disc(
        radius * 0.24,
        0.16,
        [x, y - 0.02, z - 0.06],
        Coat::Gilt,
    ));
    parts
}

/// A globe of milk glass on a bronze collar, `radius` of it, its foot at
/// `at`; with a `lamp` it lights what stands below.
pub(super) fn globe(radius: f32, at: [f32; 3], lamp: Option<Lamp>) -> Vec<Generator> {
    let [x, y, z] = at;
    let collar = thrown(
        &[
            (0.0, 0.0),
            (0.30 * radius, 0.0),
            (0.34 * radius, 0.25 * radius),
            (0.72 * radius, 0.52 * radius),
            (0.72 * radius, 0.62 * radius),
            (0.0, 0.62 * radius),
        ],
        12,
        at,
        Coat::Bronze,
    );
    let glass = boss([radius; 3], [10, 16], [x, y + 1.38 * radius, z], Coat::Lamp);
    vec![
        collar,
        match lamp {
            Some(lamp) => lit(glass, lamp),
            None => glass,
        },
    ]
}

/// A [`globe`] on an iron arm from a wall that faces the front: `at` is the
/// foot of the globe, `reach` how far out it stands.
pub(super) fn wall_globe(
    radius: f32,
    at: [f32; 3],
    reach: f32,
    lamp: Option<Lamp>,
) -> Vec<Generator> {
    let [x, y, z] = at;
    let mut parts = globe(radius, at, lamp);
    parts.push(limb(
        &[
            [x, y - 1.5 * radius, z + reach + 0.05, 0.030],
            [x, y - 1.2 * radius, z + reach * 0.4, 0.030],
            [x, y + 0.05, z, 0.034],
        ],
        [6, 3],
        Coat::Iron,
    ));
    parts
}

/// The steel eagle of a tower's corner, leaning out over the street with
/// its wings swept up and back: it looks to the front, turned by `turn`, its
/// shoulders at `at`.
pub(super) fn eagle(at: [f32; 3], turn: f32, size: f32) -> Vec<Generator> {
    let steel = Coat::Steel;
    let mut parts = vec![
        limb(
            &[
                [0.0, -0.75, 0.50, 0.16],
                [0.0, -0.40, 0.20, 0.32],
                [0.0, 0.00, -0.15, 0.34],
                [0.0, 0.34, -0.42, 0.22],
                [0.0, 0.58, -0.58, 0.17],
            ],
            [12, 3],
            steel,
        ),
        // The head, its brow, its hooked beak.
        boss([0.17, 0.16, 0.24], [8, 12], [0.0, 0.70, -0.70], steel),
        slab([0.36, 0.05, 0.26], [0.0, 0.79, -0.80], steel),
        limb(
            &[
                [0.0, 0.70, -0.86, 0.095],
                [0.0, 0.67, -1.06, 0.070],
                [0.0, 0.52, -1.15, 0.012],
            ],
            [8, 3],
            Coat::Gilt,
        ),
    ];
    for side in [-1.0f32, 1.0] {
        // Four feathers a wing, the foremost the longest.
        for (i, (out, up, back)) in [
            (0.95, 1.35, 0.55),
            (0.98, 1.00, 0.78),
            (0.92, 0.62, 0.95),
            (0.78, 0.25, 1.05),
        ]
        .into_iter()
        .enumerate()
        {
            let from = 0.10 * i as f32;
            parts.push(limb(
                &[
                    [side * 0.20, 0.16 - from, -0.10 + from, 0.13],
                    [side * 0.58, 0.12 + 0.42 * up, 0.28 * back, 0.11],
                    [side * out, 0.10 + 0.9 * up, 0.85 * back, 0.020],
                ],
                [7, 4],
                steel,
            ));
        }
    }
    carried(parts, at, quat_y(turn), size)
}

/// A flag on its gilt-topped mast, `high` from its foot at `at`, that
/// stands in the wind: three bands of the taxis' yellow and the bronzes'
/// green.
pub(super) fn flag(at: [f32; 3], high: f32) -> Vec<Generator> {
    let [x, y, z] = at;
    let top = y + high;
    let band = |i: usize, coat: Coat| {
        let up = top - 0.42 - 0.34 * i as f32;
        [0.45, 1.25].map(|out| {
            // The middle band stands proud of the two it laps over.
            let thick = if i == 1 { 0.045 } else { 0.03 };
            let mut part = slab([0.82, 0.36, thick], [x + out, up, z], coat);
            part.transform.rotation = quat_y(if out < 1.0 { 0.10 } else { -0.10 });
            part
        })
    };
    let cloth = [Coat::Taxi, Coat::Bronze, Coat::Taxi]
        .into_iter()
        .enumerate()
        .flat_map(|(i, coat)| band(i, coat));
    vec![
        drum(0.05, high, 8, [x, y + high / 2.0, z], Coat::Iron),
        boss([0.12; 3], [8, 12], [x, top + 0.08, z], Coat::Gilt),
        turning(
            drum(0.062, 1.1, 8, [x, top - 0.76, z], Coat::Iron),
            [0.0, 1.0, 0.0],
            vane([1.0, 0.0, 0.0]),
            cloth.collect(),
        ),
    ]
}

/// A cat that sits and watches, 0.36 m high, its tail round its feet. It
/// looks to the front, turned by `turn`.
pub(super) fn cat(at: [f32; 3], turn: f32, coat: Coat) -> Vec<Generator> {
    let ear = |x: f32| {
        prim(
            cone(0.024, 0.055, 6, coat.into()),
            [x, 0.375, -0.075],
            quat_z(-x * 4.0),
        )
    };
    let parts = vec![
        limb(
            &[
                [0.0, 0.0, 0.06, 0.085],
                [0.0, 0.08, 0.05, 0.095],
                [0.0, 0.20, -0.02, 0.066],
                [0.0, 0.28, -0.05, 0.045],
            ],
            [10, 3],
            coat,
        ),
        boss([0.058, 0.052, 0.060], [8, 12], [0.0, 0.315, -0.080], coat),
        ear(-0.032),
        ear(0.032),
        limb(
            &[
                [0.03, 0.20, -0.05, 0.030],
                [0.035, 0.08, -0.085, 0.022],
                [0.035, 0.0, -0.10, 0.026],
            ],
            [6, 2],
            coat,
        ),
        limb(
            &[
                [-0.03, 0.20, -0.05, 0.030],
                [-0.035, 0.08, -0.085, 0.022],
                [-0.035, 0.0, -0.10, 0.026],
            ],
            [6, 2],
            coat,
        ),
        limb(
            &[
                [0.03, 0.02, 0.13, 0.022],
                [0.13, 0.02, 0.10, 0.022],
                [0.15, 0.02, -0.02, 0.020],
                [0.10, 0.02, -0.12, 0.016],
            ],
            [6, 3],
            coat,
        ),
    ];
    carried(parts, at, quat_y(turn), 1.0)
}

/// A pigeon on its feet, 0.2 m high, turned by `turn`.
pub(super) fn pigeon(at: [f32; 3], turn: f32) -> Vec<Generator> {
    let parts = vec![
        limb(
            &[
                [0.0, 0.17, -0.10, 0.022],
                [0.0, 0.10, -0.06, 0.050],
                [0.0, 0.085, 0.03, 0.055],
                [0.0, 0.075, 0.12, 0.022],
                [0.0, 0.07, 0.19, 0.014],
            ],
            [8, 2],
            Coat::Dove,
        ),
        boss([0.028; 3], [6, 8], [0.0, 0.195, -0.115], Coat::Bronze),
        limb(
            &[[0.0, 0.0, 0.0, 0.012], [0.0, 0.06, 0.0, 0.014]],
            [5, 2],
            Coat::Red,
        ),
    ];
    carried(parts, at, quat_y(turn), 1.0)
}

/// A roundel that faces the front: a gilt rim round a painted disc.
pub(super) fn roundel(radius: f32, at: [f32; 3], face: Coat) -> Vec<Generator> {
    let [x, y, z] = at;
    vec![
        disc(radius, 0.08, 28, at, Coat::Gilt),
        disc(radius * 0.82, 0.08, 28, [x, y, z - 0.03], face),
    ]
}
