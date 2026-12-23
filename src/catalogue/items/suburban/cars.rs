//! The family's car (#972): a long low station wagon of the year, its flanks
//! panelled in redwood between ash battens, with fins, whitewalls and more
//! chrome than it needs. New at the kerb, and old under a tin roof.
//!
//! The body and the glasshouse are each one rolled shape ([`Shell`]); the
//! roof, the panelling and the chrome are the same shape a few millimetres
//! larger, cut to a band of height or a slice of its plan, so that nothing
//! has to be lined up.

use std::f32::consts::{FRAC_PI_2, PI};

use crate::catalogue::items::util::{
    boss, cushion, cut_round, drum, firm, hoop, id_quat, limb, pad, prim, quat_x, quat_z, slab,
    tipped, with_cut, worn,
};
use crate::pds::{Generator, SovereignMaterialSettings};

use super::coats::Coat;

const SIDES: [f32; 2] = [1.0, -1.0];
/// The whole of a cut.
const ALL: [f32; 2] = [0.0, 1.0];

/// A rolled body, nose to +X, and where its surface is.
pub(in crate::catalogue::items) struct Shell {
    pub half: [f32; 3],
    pub at: [f32; 3],
    /// Its roundness from sill to crown, and round its plan: 1 is an
    /// ellipse, toward 0 a box.
    pub rise: f32,
    pub plan: f32,
}

const BODY: Shell = Shell {
    half: [2.28, 0.33, 0.88],
    at: [0.0, 0.68, 0.0],
    rise: 0.45,
    plan: 0.25,
};
const CABIN: Shell = Shell {
    half: [1.55, 0.52, 0.76],
    at: [-0.62, 1.02, 0.0],
    rise: 0.50,
    plan: 0.30,
};
const BONNET: Shell = Shell {
    half: [0.80, 0.17, 0.64],
    at: [1.35, 0.93, 0.0],
    rise: 0.85,
    plan: 0.50,
};

impl Shell {
    /// The shell `grow` larger, kept between two shares of its height
    /// ([`Shell::share_at`]) and two turns of its plan.
    pub fn skin(
        &self,
        grow: f32,
        heights: [f32; 2],
        turns: [f32; 2],
        mesh: [u32; 2],
        coat: impl Into<SovereignMaterialSettings>,
    ) -> Generator {
        let half = self.half.map(|side| side + grow);
        let kind = pad(half, [self.rise, self.plan], mesh, coat.into());
        prim(with_cut(kind, turns, heights, 0.0), self.at, id_quat())
    }

    /// The share of the profile that lies below height `y`: a cut is a turn
    /// of the latitude, not metres.
    pub fn share_at(&self, y: f32) -> f32 {
        let k = ((y - self.at[1]) / self.half[1]).clamp(-1.0, 1.0);
        0.5 + k.signum() * k.abs().powf(1.0 / self.rise).asin() / PI
    }

    /// The turn of the plan, from the nose round the +Z flank, at which the
    /// flank stands at `x`.
    pub fn turn_at(&self, x: f32) -> f32 {
        let k = ((x - self.at[0]) / self.half[0]).clamp(-1.0, 1.0);
        (k.signum() * k.abs().powf(1.0 / self.plan)).acos() / (2.0 * PI)
    }

    pub fn band(&self, [low, high]: [f32; 2]) -> [f32; 2] {
        [self.share_at(low), self.share_at(high)]
    }
}

/// How a wagon has been kept.
pub(super) struct Kept {
    pub paint: Coat,
    pub roof: Coat,
    /// The panels between the battens.
    pub panels: Coat,
    /// Whether it still runs: four wheels, chrome, glass.
    pub runs: bool,
}

const WHEEL_X: f32 = 1.42;
const TYRE_R: f32 = 0.34;
const ASH: Coat = Coat::Paint([0.66, 0.44, 0.20]);

/// The wagon on the ground round the origin, its nose toward +X. The first
/// part is its body, which stands for the whole.
pub(super) fn wagon(kept: &Kept) -> Vec<Generator> {
    let bright = if kept.runs {
        Coat::Chrome
    } else {
        Coat::Paint([0.34, 0.27, 0.22])
    };
    let mut parts = vec![
        firm(BODY.skin(0.0, ALL, ALL, [20, 48], kept.paint)),
        BONNET.skin(0.0, [0.5, 1.0], ALL, [8, 28], kept.paint),
        slab([3.6, 0.10, 1.50], [0.0, 0.36, 0.0], Coat::Iron),
        BODY.skin(0.012, BODY.band([0.88, 0.905]), ALL, [4, 48], bright),
    ];
    // The glasshouse: glass, the roof over it, and its pillars.
    let [foot, head] = [CABIN.share_at(1.0), CABIN.share_at(1.40)];
    parts.push(firm(CABIN.skin(0.0, [0.45, 1.0], ALL, [18, 40], Coat::Sky)));
    parts.push(firm(CABIN.skin(
        0.016,
        [head, 1.0],
        ALL,
        [10, 40],
        kept.roof,
    )));
    for x in [0.62, -0.22, -1.10, -1.98] {
        let half = if x > 0.0 { 0.10 } else { 0.05 };
        let [a, b] = [CABIN.turn_at(x + half), CABIN.turn_at(x - half)];
        for turns in [[a, b], [1.0 - b, 1.0 - a]] {
            parts.push(CABIN.skin(0.012, [foot, head + 0.01], turns, [5, 4], kept.paint));
        }
    }
    parts.extend(flanks(kept.panels));
    parts.extend(ends(bright));
    for side in SIDES {
        for x in [WHEEL_X, -WHEEL_X] {
            parts.push(arch(x, side, kept.paint));
            if kept.runs || x < 0.0 {
                parts.extend(wheel([x, TYRE_R, side * 0.80], side, kept.runs));
            } else {
                parts.extend(blocks([x, side * 0.78]));
            }
        }
        parts.push(fin(side, kept.paint));
        parts.push(boss(
            [0.05, 0.075, 0.075],
            [6, 12],
            [-2.27, 1.075, side * 0.80],
            Coat::Tangerine,
        ));
    }
    parts
}

/// The panels of both flanks between their battens, the handles on them.
fn flanks(panels: Coat) -> Vec<Generator> {
    let [low, high] = [0.47, 0.855];
    let [a, b] = [BODY.turn_at(0.55), BODY.turn_at(-2.10)];
    let mut parts = Vec::new();
    for turns in [[a, b], [1.0 - b, 1.0 - a]] {
        parts.push(BODY.skin(0.006, BODY.band([low, high]), turns, [6, 10], panels));
    }
    for side in SIDES {
        let z = side * 0.888;
        for y in [low, high] {
            parts.push(slab([2.60, 0.05, 0.043], [-0.77, y, z], ASH));
        }
        for x in [0.53, -0.28, -1.08, -2.04] {
            parts.push(slab(
                [0.05, high - low, 0.030],
                [x, (low + high) / 2.0, z],
                ASH,
            ));
        }
        for x in [-0.12, -0.92] {
            parts.push(slab(
                [0.16, 0.025, 0.05],
                [x, 0.80, side * 0.90],
                Coat::Chrome,
            ));
        }
    }
    parts
}

/// Bumpers, grille, lamps and plates at the nose and the tail.
fn ends(bright: Coat) -> Vec<Generator> {
    let mut parts = Vec::new();
    for end in SIDES {
        parts.push(firm(cushion(
            [0.10, 0.085, 0.90],
            [0.7, 0.3],
            [8, 20],
            [end * 2.30, 0.47, 0.0],
            bright,
        )));
        for side in SIDES {
            parts.push(boss(
                [0.07, 0.12, 0.06],
                [8, 10],
                [end * 2.36, 0.50, side * 0.42],
                bright,
            ));
        }
        parts.push(slab(
            [0.03, 0.12, 0.34],
            [end * 2.285, 0.64, 0.0],
            Coat::Lemon,
        ));
    }
    parts.push(slab([0.05, 0.17, 1.02], [2.262, 0.79, 0.0], Coat::Dark));
    for y in [0.735, 0.79, 0.845] {
        parts.push(slab([0.05, 0.018, 1.04], [2.285, y, 0.0], bright));
    }
    for side in SIDES {
        for z in [0.61, 0.76] {
            let at = [2.235 - 0.6 * (z - 0.61), 0.80, side * z];
            let ring = drum(0.082, 0.07, 14, at, bright);
            parts.push(tipped(ring, quat_z(FRAC_PI_2)));
            parts.push(boss(
                [0.035, 0.064, 0.064],
                [6, 12],
                [at[0] + 0.03, at[1], at[2]],
                Coat::Pane,
            ));
        }
        // The mirror on its stalk.
        parts.push(boss(
            [0.035, 0.05, 0.075],
            [6, 10],
            [0.86, 1.06, side * 0.86],
            bright,
        ));
        parts.push(limb(
            &[
                [0.86, 0.96, side * 0.80, 0.011],
                [0.86, 1.05, side * 0.86, 0.011],
            ],
            [5, 2],
            bright,
        ));
    }
    parts
}

/// The wing's lip over a wheel, and the dark of its well.
fn arch(x: f32, side: f32, paint: Coat) -> Generator {
    let mut lip = hoop([0.40, 0.045], [8, 24], [x, TYRE_R, side * 0.845], paint);
    lip.kind = with_cut(lip.kind, [0.5, 1.0], ALL, 0.0);
    tipped(lip, quat_x(FRAC_PI_2))
}

/// A whitewall tyre with its cap, facing out.
fn wheel(at: [f32; 3], side: f32, runs: bool) -> Vec<Generator> {
    let out = quat_x(side * FRAC_PI_2);
    let [x, y, z] = at;
    let face = |far: f32| [x, y, z + side * far];
    let wall = if runs {
        Coat::White
    } else {
        Coat::Paint([0.20, 0.16, 0.12])
    };
    vec![
        firm(tipped(drum(TYRE_R, 0.20, 24, face(0.0), Coat::Rubber), out)),
        tipped(drum(TYRE_R * 0.78, 0.02, 24, face(0.095), wall), out),
        tipped(drum(TYRE_R * 0.56, 0.03, 20, face(0.098), Coat::Iron), out),
        tipped(
            cut_round(
                &[
                    (0.0, 0.0),
                    (0.15, 0.0),
                    (0.145, 0.03),
                    (0.06, 0.055),
                    (0.03, 0.09),
                    (0.0, 0.10),
                ],
                14,
                face(0.105),
                if runs { Coat::Chrome } else { wall },
            ),
            out,
        ),
    ]
}

/// What an axle stands on when its wheel is gone.
fn blocks([x, z]: [f32; 2]) -> Vec<Generator> {
    vec![
        firm(slab([0.42, 0.19, 0.22], [x, 0.095, z], Coat::Stone)),
        firm(slab(
            [0.22, 0.19, 0.42],
            [x + 0.02, 0.285, z * 0.96],
            Coat::Stone,
        )),
    ]
}

/// The tail fin: it leaves the waist behind the doors and ends over the lamp.
fn fin(side: f32, paint: Coat) -> Generator {
    limb(
        &[
            [-0.60, 0.95, side * 0.80, 0.030],
            [-1.30, 1.00, side * 0.81, 0.050],
            [-1.90, 1.055, side * 0.81, 0.070],
            [-2.24, 1.08, side * 0.80, 0.085],
        ],
        [8, 3],
        paint,
    )
}

/// What a family straps on its roof: two rails, the cases, a rolled tent.
/// `deck` is the roof's height.
pub(super) fn luggage(deck: f32) -> Vec<Generator> {
    let rail = |z: f32| {
        limb(
            &[
                [0.30, deck + 0.09, z, 0.016],
                [-1.75, deck + 0.09, z, 0.016],
            ],
            [6, 2],
            Coat::Chrome,
        )
    };
    let mut parts = vec![rail(0.52), rail(-0.52)];
    for x in [0.15, -0.55, -1.25, -1.65] {
        parts.push(slab(
            [0.035, 0.03, 1.08],
            [x, deck + 0.07, 0.0],
            Coat::Chrome,
        ));
        for z in [0.52, -0.52] {
            parts.push(drum(0.014, 0.12, 6, [x, deck + 0.03, z], Coat::Chrome));
        }
    }
    let y = deck + 0.09;
    parts.extend([
        worn(
            [0.72, 0.22, 0.46],
            0.05,
            [-0.20, y + 0.11, 0.20],
            Coat::Coral,
        ),
        slab([0.74, 0.03, 0.47], [-0.20, y + 0.11, 0.20], Coat::White),
        worn(
            [0.60, 0.20, 0.42],
            0.05,
            [-0.24, y + 0.10, -0.26],
            Coat::Butter,
        ),
        slab([0.05, 0.21, 0.43], [-0.40, y + 0.10, -0.26], Coat::Wood),
        slab([0.05, 0.21, 0.43], [-0.08, y + 0.10, -0.26], Coat::Wood),
        worn(
            [0.50, 0.17, 0.38],
            0.05,
            [-0.22, y + 0.285, 0.18],
            Coat::Powder,
        ),
        tipped(
            drum(0.13, 0.92, 12, [-0.86, y + 0.12, 0.0], Coat::Turquoise),
            quat_x(FRAC_PI_2),
        ),
        tipped(
            drum(0.136, 0.05, 12, [-0.86, y + 0.12, 0.25], Coat::Lemon),
            quat_x(FRAC_PI_2),
        ),
        tipped(
            drum(0.136, 0.05, 12, [-0.86, y + 0.12, -0.25], Coat::Lemon),
            quat_x(FRAC_PI_2),
        ),
    ]);
    parts
}
