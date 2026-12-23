//! What stands about a farmyard at harvest time (#972): the painted milk
//! churn, baskets, sheaves and bales, bee skeps, dry-stone walls, the split
//! rail fence, quilts on the line.
//!
//! What grows is the garden's of the Solarpunk set
//! ([`Garden`]): one part
//! for all the sunflowers, pumpkins and apples of a piece.

use std::f32::consts::{FRAC_PI_2, PI};

use crate::catalogue::items::solarpunk::plants::{Garden, Plant};
use crate::catalogue::items::util::{
    battered, bind, bind_walls, boss, carried, cushion, cut_round, drum, firm, hoop, id_quat,
    jitter, plus, quat_mul, quat_x, quat_y, quat_z, slab, tipped, turned, turning, turns,
    windblown, worn,
};
use crate::pds::{Fp4, Generator};

use super::carpentry::{rod, rods, stood};
use super::coats::Coat;
use super::quilts::{Block, Figure};

// ---------------------------------------------------------------------------
// The dairy
// ---------------------------------------------------------------------------

/// A milk churn 0.72 m tall, painted by hand: a band round its body with a
/// tulip and two hearts.
pub(super) fn churn(band: Coat, flower: Coat) -> Vec<Generator> {
    let r = 0.180;
    let outline = [
        (r * 0.94, 0.0),
        (r, 0.03),
        (r, 0.40),
        (r * 0.93, 0.455),
        (r * 0.60, 0.535),
        (r * 0.52, 0.600),
        (r * 0.68, 0.625),
        (r * 0.70, 0.670),
        (r * 0.30, 0.705),
        (0.0, 0.71),
    ];
    let mut parts = vec![
        firm(cut_round(&outline, 16, [0.0; 3], Coat::Zinc)),
        drum(r * 1.022, 0.22, 16, [0.0, 0.235, 0.0], band),
        drum(r * 1.045, 0.022, 16, [0.0, 0.350, 0.0], Coat::Gold),
        drum(r * 1.045, 0.022, 16, [0.0, 0.120, 0.0], Coat::Gold),
        Figure::Tulip.cut([0.125, 0.165], [0.0, 0.150, -r * 1.022 - 0.006], flower),
    ];
    for turn in [-52.0f32, 52.0] {
        let heart = Figure::Heart.cut([0.075, 0.075], [0.0, 0.190, -r * 1.022 - 0.005], flower);
        parts.extend(stood(vec![heart], [0.0; 3], turn));
    }
    for e in [-1.0f32, 1.0] {
        parts.extend(rods(
            &[
                [e * r * 0.86, 0.44, 0.0, 0.012],
                [e * r * 1.12, 0.50, 0.0, 0.012],
                [e * r * 1.02, 0.57, 0.0, 0.012],
                [e * r * 0.55, 0.57, 0.0, 0.012],
            ],
            Coat::Iron,
        ));
    }
    bind(parts)
}

/// A pail with its bail, standing on the origin, full of `with`.
pub(super) fn pail(half: f32, coat: Coat, with: Coat) -> Vec<Generator> {
    let h = half * 1.9;
    let mut parts = vec![
        rod([0.0, h, 0.0], [0.0; 3], [half, half * 0.76], coat),
        drum(half * 1.05, 0.024, 14, [0.0, h - 0.02, 0.0], Coat::Iron),
        drum(half * 0.90, 0.012, 14, [0.0, h + 0.004, 0.0], with),
    ];
    let bail: Vec<[f32; 4]> = (0..=5)
        .map(|k| {
            let turn = PI * k as f32 / 5.0;
            [half * turn.cos(), h + half * 0.9 * turn.sin(), 0.0, 0.008]
        })
        .collect();
    parts.extend(rods(&bail, Coat::Iron));
    bind(parts)
}

// ---------------------------------------------------------------------------
// Baskets and their fruit
// ---------------------------------------------------------------------------

/// A wicker basket, `half` across its rim and `tall`, standing on the origin;
/// `handle` arches over it.
pub(super) fn basket(half: f32, tall: f32, handle: bool) -> Vec<Generator> {
    let outline = [
        (half * 0.74, 0.0),
        (half * 0.92, tall * 0.55),
        (half, tall),
        (half * 0.93, tall),
        (half * 0.80, tall * 0.62),
        (0.0, tall * 0.60),
    ];
    let mut parts = vec![
        cut_round(&outline, 14, [0.0; 3], Coat::Wicker),
        hoop(
            [half * 0.98, (half * 0.055).max(0.0102)],
            [6, 16],
            [0.0, tall, 0.0],
            Coat::Burlap,
        ),
        hoop(
            [half * 0.80, (half * 0.045).max(0.0102)],
            [6, 16],
            [0.0, tall * 0.10, 0.0],
            Coat::Burlap,
        ),
    ];
    if handle {
        let arch: Vec<[f32; 4]> = (0..=6)
            .map(|k| {
                let turn = PI * k as f32 / 6.0;
                let [out, up] = [turn.cos() * half * 0.98, turn.sin() * half * 1.15];
                [out, tall + up, 0.0, half * 0.05]
            })
            .collect();
        parts.extend(bind(rods(&arch, Coat::Burlap)));
    }
    parts
}

/// `bed` with a heap of apples in a round of `half`, on top of `at`.
pub(super) fn heaped(mut bed: Garden, at: [f32; 3], half: f32, salt: usize) -> Garden {
    let size = 0.095;
    for (i, turn) in turns(6) {
        let out = half * 0.60;
        let spot = [
            at[0] + out * turn.cos(),
            at[1] - 0.030 + 0.012 * jitter(i, salt),
            at[2] + out * turn.sin(),
        ];
        bed = bed.leaning(Plant::Apple(size), spot, 90.0 + 60.0 * i as f32, 25.0);
    }
    for (i, turn) in turns(3) {
        let out = half * 0.24;
        let spot = [
            at[0] + out * (turn + 0.5).cos(),
            at[1] + 0.022,
            at[2] + out * (turn + 0.5).sin(),
        ];
        bed = bed.with(Plant::Apple(size * 1.04), spot, 40.0 + 120.0 * i as f32);
    }
    bed
}

// ---------------------------------------------------------------------------
// Hay and straw
// ---------------------------------------------------------------------------

/// A square bale of `size` (long, high, deep), its middle at `at`, turned by
/// `yaw` degrees: two strings round it.
pub(super) fn bale([long, high, deep]: [f32; 3], at: [f32; 3], yaw: f32) -> Vec<Generator> {
    let mut parts = vec![firm(worn([long, high, deep], 0.05, [0.0; 3], Coat::Hay))];
    for x in [-0.24, 0.24] {
        parts.push(slab(
            [0.022, high + 0.020, deep + 0.020],
            [x * long, 0.0, 0.0],
            Coat::Twine,
        ));
    }
    stood(parts, at, yaw)
}

/// A round bale lying on its side on the origin, its ends to the front and
/// the back: rolled up like a carpet, corded.
pub(super) fn round_bale(radius: f32, wide: f32) -> Vec<Generator> {
    let r = radius;
    let half = wide / 2.0;
    // Its end steps down from ring to ring, as the roll shows.
    let face = |s: f32| {
        [
            (0.0, s * (half + 0.045)),
            (0.20 * r, s * (half + 0.045)),
            (0.22 * r, s * (half + 0.008)),
            (0.54 * r, s * (half + 0.026)),
            (0.56 * r, s * (half - 0.016)),
            (0.88 * r, s * (half - 0.002)),
            (0.99 * r, s * (half - 0.070)),
        ]
    };
    let mut outline: Vec<(f32, f32)> = face(-1.0).to_vec();
    outline.push((1.01 * r, 0.0));
    outline.extend(face(1.0).into_iter().rev());
    let lying = quat_x(FRAC_PI_2);
    let mut parts = vec![firm(tipped(
        cut_round(&outline, 22, [0.0; 3], Coat::Hay),
        lying,
    ))];
    for z in [-0.62, -0.22, 0.22, 0.62] {
        let mut cord = drum(1.022 * r, 0.020, 22, [0.0, 0.0, z * half], Coat::Twine);
        cord.transform.rotation = lying;
        parts.push(cord);
    }
    carried(parts, [0.0, r, 0.0], id_quat(), 1.0)
}

/// A sheaf of wheat `tall` on the origin: its bound waist here, its ears in
/// `bed` by [`eared`].
pub(super) fn sheaf(tall: f32, tie: Coat) -> Vec<Generator> {
    let h = tall;
    let outline = [
        (0.0, 0.0),
        (0.20 * h, 0.0),
        (0.155 * h, 0.22 * h),
        (0.105 * h, 0.44 * h),
        (0.125 * h, 0.58 * h),
        (0.19 * h, 0.74 * h),
        (0.0, 0.80 * h),
    ];
    vec![
        cut_round(&outline, 12, [0.0; 3], Coat::Hay),
        drum(0.118 * h, 0.055 * h, 12, [0.0, 0.44 * h, 0.0], tie),
        rod(
            [0.0, 0.44 * h, -0.11 * h],
            [0.05 * h, 0.36 * h, -0.17 * h],
            [0.022 * h, 0.012 * h],
            tie,
        ),
        rod(
            [0.0, 0.44 * h, -0.11 * h],
            [-0.06 * h, 0.37 * h, -0.16 * h],
            [0.022 * h, 0.012 * h],
            tie,
        ),
    ]
}

/// The ears of a [`sheaf`] that stands at `at`.
pub(super) fn eared(mut bed: Garden, at: [f32; 3], tall: f32) -> Garden {
    for (i, turn) in turns(6) {
        let spot = [
            at[0] + 0.09 * tall * turn.cos(),
            at[1] + 0.52 * tall,
            at[2] + 0.09 * tall * turn.sin(),
        ];
        bed = bed.leaning(
            Plant::Wheat(0.56 * tall),
            spot,
            90.0 + 60.0 * i as f32,
            20.0 + 5.0 * jitter(i, 3),
        );
    }
    bed.with(
        Plant::Wheat(0.58 * tall),
        plus(at, [0.0, 0.54 * tall, 0.0]),
        20.0,
    )
}

/// A shock of maize: `n` dry stalks `tall` that lean together round `at`.
pub(super) fn shock(mut bed: Garden, at: [f32; 3], tall: f32, n: usize) -> Garden {
    for (i, turn) in turns(n) {
        let out = 0.21 * tall * (1.0 + 0.12 * jitter(i, 5));
        let spot = [at[0] + out * turn.cos(), at[1], at[2] + out * turn.sin()];
        // Its front looks to the middle.
        bed = bed.leaning(
            Plant::Maize(tall * (1.0 + 0.07 * jitter(i, 9))),
            spot,
            270.0 + turn.to_degrees(),
            13.0,
        );
    }
    bed
}

/// The cord round a [`shock`].
pub(super) fn shock_cord(at: [f32; 3], tall: f32) -> Vec<Generator> {
    vec![
        rod(
            at,
            plus(at, [0.0, 0.72 * tall, 0.0]),
            [0.026, 0.020],
            Coat::Oak,
        ),
        drum(
            0.075 * tall,
            0.05,
            12,
            plus(at, [0.0, 0.63 * tall, 0.0]),
            Coat::Twine,
        ),
    ]
}

/// A pitchfork from its tines at `foot` to its handle's end at `head`.
pub(super) fn pitchfork(foot: [f32; 3], head: [f32; 3]) -> Vec<Generator> {
    let on = |t: f32| [0, 1, 2].map(|i| foot[i] + (head[i] - foot[i]) * t);
    let mut parts = vec![rod(on(0.24), on(1.0), [0.019, 0.016], Coat::Oak)];
    let neck = on(0.20);
    parts.push(rod(on(0.26), neck, [0.022, 0.020], Coat::Iron));
    for x in [-0.09, -0.03, 0.03, 0.09] {
        parts.push(rod(
            neck,
            plus(on(0.14), [x, 0.0, 0.0]),
            [0.010; 2],
            Coat::Iron,
        ));
        parts.push(rod(
            plus(on(0.14), [x, 0.0, 0.0]),
            plus(on(0.0), [x * 1.1, 0.0, 0.0]),
            [0.010, 0.006],
            Coat::Iron,
        ));
    }
    parts
}

// ---------------------------------------------------------------------------
// Bees
// ---------------------------------------------------------------------------

/// A bee skep of coiled straw, 0.46 m tall, on the origin.
pub(super) fn skep() -> Vec<Generator> {
    const COILS: usize = 8;
    const HIGH: f32 = 0.42;
    let half = |t: f32| 0.215 * (1.0 - t.powf(2.6)).max(0.0).sqrt().max(0.10);
    let mut outline = vec![(0.0, 0.0)];
    for i in 0..COILS {
        let [low, high] = [i, i + 1].map(|k| k as f32 / COILS as f32);
        let r = half((low + high) / 2.0);
        outline.push((r - 0.016, low * HIGH + 0.002));
        outline.push((r, (low * 0.6 + high * 0.4) * HIGH));
        outline.push((r - 0.004, (low * 0.25 + high * 0.75) * HIGH));
    }
    outline.truncate(15);
    vec![
        cut_round(&capped(outline), 16, [0.0; 3], Coat::Straw),
        cushion(
            [0.045, 0.040, 0.020],
            [0.9; 2],
            [6, 10],
            [0.0, 0.045, -0.205],
            Coat::Dark,
        ),
        boss(
            [0.028, 0.030, 0.028],
            [6, 10],
            [0.0, HIGH * 0.80, 0.0],
            Coat::Straw,
        ),
    ]
}

/// `outline` closed on its axis.
fn capped(mut outline: Vec<(f32, f32)>) -> Vec<(f32, f32)> {
    if let Some(&(r, y)) = outline.last() {
        outline.push((0.0, y + 0.35 * r));
    }
    outline
}

/// Two boards on trestles for the bees: `n` skeps on a bench `long`, its
/// middle at the origin.
pub(super) fn bee_bench(n: usize, long: f32) -> Vec<Generator> {
    let mut parts = vec![firm(slab([long, 0.06, 0.52], [0.0, 0.43, 0.0], Coat::Grey))];
    for e in [-1.0, 1.0] {
        for f in [-1.0, 1.0] {
            parts.push(rod(
                [e * (long / 2.0 - 0.20), 0.42, f * 0.16],
                [e * (long / 2.0 - 0.10), 0.0, f * 0.24],
                [0.034; 2],
                Coat::Grey,
            ));
        }
    }
    let mut parts = bind_walls(parts);
    for i in 0..n {
        let x = long * ((i as f32 + 0.5) / n as f32 - 0.5);
        let size = 1.0 - 0.07 * (i % 2) as f32;
        parts.extend(carried(
            skep(),
            [x, 0.455, 0.0],
            quat_y(0.2 * jitter(i, 4)),
            size,
        ));
    }
    parts
}

// ---------------------------------------------------------------------------
// Walls and fences
// ---------------------------------------------------------------------------

/// A dry-stone wall from `a` to `b` on the ground, `tall` and `thick`: a
/// battered core, and capstones set on edge along its top.
pub(super) fn dry_wall(
    a: [f32; 2],
    b: [f32; 2],
    [tall, thick]: [f32; 2],
    salt: usize,
) -> Vec<Generator> {
    let [dx, dz] = [b[0] - a[0], b[1] - a[1]];
    let long = dx.hypot(dz);
    let turn = quat_y(-dz.atan2(dx));
    let mut parts = vec![firm(battered(
        [long, tall, thick],
        // Two walls that meet do not stand on one plane.
        [0.0, -0.01 - 0.004 * (salt % 6) as f32, 0.0],
        [0.0, 0.22],
        0.05,
        Coat::Fieldstone,
    ))];
    let count = (long / 0.27).round().max(1.0) as usize;
    let mut caps = Vec::new();
    for i in 0..count {
        let x = long * ((i as f32 + 0.5) / count as f32 - 0.5);
        let high = 0.20 + 0.05 * jitter(i, salt);
        let coat = [Coat::Stone, Coat::PaleStone, Coat::Stone][(i + salt) % 3];
        caps.push(tipped(
            slab(
                [
                    0.235 + 0.02 * jitter(i, salt + 1),
                    high,
                    thick * (0.86 + 0.08 * jitter(i, salt + 2)),
                ],
                [x, tall + high * 0.32, 0.01 * jitter(i, salt + 3)],
                coat,
            ),
            quat_z(0.16 + 0.10 * jitter(i, salt + 4)),
        ));
    }
    parts.extend(bind(caps));
    carried(
        parts,
        [(a[0] + b[0]) / 2.0, 0.0, (a[1] + b[1]) / 2.0],
        turn,
        1.0,
    )
}

/// A split rail from `a` to `b`: hewn, so it is never the same on two sides.
pub(super) fn split_rail(a: [f32; 3], b: [f32; 3], salt: usize) -> Generator {
    let run = [0, 1, 2].map(|i| b[i] - a[i]);
    let long = run.iter().map(|v| v * v).sum::<f32>().sqrt();
    let mid = [0, 1, 2].map(|i| (a[i] + b[i]) / 2.0);
    let roll = 0.55 + 0.35 * jitter(salt, 21);
    let turn = quat_mul(
        quat_y(-run[2].atan2(run[0])),
        quat_mul(quat_z((run[1] / long).asin()), quat_x(roll)),
    );
    let wide = 0.105 + 0.014 * jitter(salt, 22);
    tipped(slab([long, wide, wide * 0.80], mid, Coat::Grey), turn)
}

/// A hewn post `tall` on `foot`, leaning a hair, its head cut on a slant.
pub(super) fn hewn_post(foot: [f32; 3], tall: f32, salt: usize) -> Vec<Generator> {
    let lean = quat_mul(
        quat_x(0.025 * jitter(salt, 31)),
        quat_mul(
            quat_z(0.025 * jitter(salt, 32)),
            quat_y(0.10 * jitter(salt, 33)),
        ),
    );
    let parts = vec![
        firm(slab(
            [0.17, tall, 0.15],
            [0.0, tall / 2.0 - 0.02, 0.0],
            Coat::Grey,
        )),
        tipped(
            slab([0.165, 0.09, 0.145], [0.0, tall - 0.035, 0.0], Coat::Grey),
            quat_z(0.35),
        ),
    ];
    carried(parts, foot, lean, 1.0)
}

// ---------------------------------------------------------------------------
// The wash
// ---------------------------------------------------------------------------

/// A quilt hung over a line at `at`, `wide` and `long`, along the X of `turn`,
/// that swings in the wind: `block` sewn on both its sides, a border round it.
pub(super) fn hung_quilt(
    block: Block,
    [wide, long]: [f32; 2],
    (at, turn): ([f32; 3], Fp4),
    [border, ground]: [Coat; 2],
    coats: [Coat; 3],
) -> Generator {
    let half = wide.min(long) / 2.0;
    let middle = [0.0, -long / 2.0 + 0.02, 0.0];
    let mut parts = vec![
        // The hem over the line.
        slab([wide + 0.02, 0.045, 0.045], [0.0; 3], border),
        slab([wide, long, 0.022], middle, border),
        slab([wide * 0.86, long - wide * 0.14, 0.034], middle, ground),
    ];
    for yaw in [0.0f32, PI] {
        parts.extend(carried(
            block.sewn(half * 0.80, coats),
            plus(middle, [0.0, 0.0, if yaw == 0.0 { -0.017 } else { 0.017 }]),
            quat_y(yaw),
            1.0,
        ));
    }
    // What it turns on is a level peg in the hem.
    turning(
        drum(0.012, 0.030, 6, at, border),
        turned(turn, [1.0, 0.0, 0.0]),
        windblown(9.0),
        bind(carried(parts, at, turn, 1.0)),
    )
}

/// Wash on a line from `a` to `b`: the line itself, slack in its middle.
pub(super) fn line(a: [f32; 3], b: [f32; 3], slack: f32) -> Vec<Generator> {
    let stations: Vec<[f32; 4]> = (0..=6)
        .map(|k| {
            let t = k as f32 / 6.0;
            let down = slack * 4.0 * t * (1.0 - t);
            [
                a[0] + (b[0] - a[0]) * t,
                a[1] + (b[1] - a[1]) * t - down,
                a[2] + (b[2] - a[2]) * t,
                0.011,
            ]
        })
        .collect();
    rods(&stations, Coat::Linen)
}

/// A pie on a sill at `at`, cooling: a dish, its crust, a lattice.
pub(super) fn pie(at: [f32; 3]) -> Vec<Generator> {
    let on = |y: f32| plus(at, [0.0, y, 0.0]);
    let mut parts = vec![
        rod(on(0.0), on(0.055), [0.120, 0.150], Coat::Indigo),
        rod(on(0.050), on(0.075), [0.146, 0.120], Coat::Crust),
    ];
    for x in [-0.055, 0.0, 0.055] {
        parts.push(slab(
            [0.018, 0.012, 0.23],
            plus(on(0.079), [x, 0.0, 0.0]),
            Coat::Gold,
        ));
        parts.push(slab(
            [0.23, 0.014, 0.018],
            plus(on(0.081), [0.0, 0.0, x]),
            Coat::Gold,
        ));
    }
    parts
}

/// A cartwheel round the origin, its axle along Z: rim, tyre, hub, spokes.
pub(super) fn cartwheel(radius: f32, spokes: usize, [wood, hub]: [Coat; 2]) -> Vec<Generator> {
    let r = radius;
    let deep = 0.035 + 0.035 * r;
    let ring = |out: f32, thick: f32, coat: Coat| {
        let mut ring = hoop([out * r, thick], [6, 24], [0.0; 3], coat);
        ring.transform.rotation = quat_x(FRAC_PI_2);
        ring
    };
    let mut parts = vec![
        ring(0.92, 0.075 * r, wood),
        ring(0.975, 0.055 * r, Coat::Iron),
    ];
    let mut inner = vec![
        rod(
            [0.0, 0.0, 0.16 * r],
            [0.0, 0.0, -0.20 * r],
            [0.15 * r, 0.12 * r],
            hub,
        ),
        rod(
            [0.0, 0.0, -0.19 * r],
            [0.0, 0.0, -0.27 * r],
            [0.07 * r, 0.055 * r],
            Coat::Iron,
        ),
    ];
    for (_, turn) in turns(spokes) {
        let on = |out: f32| [out * r * turn.cos(), out * r * turn.sin(), 0.0];
        inner.push(rod(on(0.10), on(0.90), [deep * 0.55, deep * 0.42], wood));
    }
    parts.extend(bind(inner));
    parts
}

/// A wheelbarrow of boards, its wheel to the front, standing on the origin.
pub(super) fn barrow(coat: Coat) -> Vec<Generator> {
    let mut parts = vec![firm(slab([0.62, 0.05, 0.84], [0.0, 0.40, 0.08], coat))];
    for e in [-1.0f32, 1.0] {
        parts.push(tipped(
            slab([0.045, 0.32, 0.86], [e * 0.355, 0.53, 0.08], coat),
            quat_z(-e * 0.30),
        ));
        parts.push(rod(
            [e * 0.13, 0.27, -0.62],
            [e * 0.29, 0.50, 1.10],
            [0.028, 0.024],
            Coat::Oak,
        ));
        parts.push(rod(
            [e * 0.27, 0.42, 0.52],
            [e * 0.31, 0.0, 0.60],
            [0.028, 0.024],
            Coat::Oak,
        ));
    }
    parts.push(tipped(
        slab([0.70, 0.30, 0.045], [0.0, 0.53, -0.38], coat),
        quat_x(-0.38),
    ));
    let mut parts = bind_walls(parts);
    let wheel = cartwheel(0.24, 6, [Coat::Oak, Coat::Iron]);
    parts.extend(carried(wheel, [0.0, 0.24, -0.66], quat_y(FRAC_PI_2), 1.0));
    parts
}
