//! Shapes the shared street pieces have in common (#972): the bud on top of
//! a post, the curled end of an iron, cloth that hangs in folds, a lashing.

use super::coats::Coat;
use crate::catalogue::items::util::{
    cut_round, drum, firm, helix, id_quat, nest, prim, prim_scaled, slab, soil, spine, thrown,
    up_along,
};
use crate::pds::{Fp2, Generator, SovereignMaterialSettings};

/// The folder's one ornament: a closed bud, `high` from its collar to its
/// tip.
pub(super) fn bud(foot: [f32; 3], high: f32, coat: Coat) -> Generator {
    // A small one keeps its outline and gives up its collar.
    let (outline, sides): (&[(f32, f32)], u32) = if high < 0.15 {
        (
            &[
                (0.0, 0.0),
                (0.15, 0.03),
                (0.29, 0.42),
                (0.11, 0.82),
                (0.0, 1.0),
            ],
            8,
        )
    } else {
        (
            &[
                (0.0, 0.0),
                (0.19, 0.0),
                (0.19, 0.06),
                (0.12, 0.16),
                (0.29, 0.43),
                (0.11, 0.82),
                (0.0, 1.0),
            ],
            10,
        )
    };
    let outline: Vec<(f32, f32)> = outline.iter().map(|(r, y)| (r * high, y * high)).collect();
    thrown(&outline, sides, foot, coat)
}

/// A curl round `hub`: `n` points between two angles while its radius goes
/// from one to the other. An iron's end, a leaf's tip.
pub(super) fn curl(
    hub: [f32; 2],
    radius: [f32; 2],
    angle: [f32; 2],
    n: usize,
) -> impl Iterator<Item = [f32; 2]> {
    (0..n).map(move |i| {
        let t = i as f32 / (n - 1) as f32;
        let r = radius[0] + (radius[1] - radius[0]) * t;
        let (s, c) = (angle[0] + (angle[1] - angle[0]) * t).sin_cos();
        [hub[0] + r * c, hub[1] + r * s]
    })
}

/// A cloth hung by its upper edge, the middle of which is at `top`: `wide`,
/// `long` and `thick`, its hem waving through `waves` from left to right. Toward the
/// top it is `gather`ed narrower and its folds lie flatter by `pinch`, both
/// as shares.
///
/// It is one [`spine`] along the hem, stretched to its height by the node's
/// scale, so the folds run its whole length as they do in linen.
pub(super) fn hung(
    [wide, long, thick]: [f32; 3],
    waves: &[f32],
    [gather, pinch]: [f32; 2],
    top: [f32; 3],
    coat: impl Into<SovereignMaterialSettings>,
) -> Generator {
    /// How much too large it is authored, so that it can be thin.
    const LARGER: f32 = 4.0;
    let half = thick * LARGER / 2.0;
    let last = (waves.len() - 1) as f32;
    let hem: Vec<([f32; 3], f32)> = waves
        .iter()
        .enumerate()
        .map(|(i, z)| {
            let x = (i as f32 / last - 0.5) * wide;
            ([x * LARGER, 0.0, z * LARGER], half)
        })
        .collect();
    let mut kind = spine(&hem, 10, 2, coat.into());
    if let Some(common) = kind.common_mut() {
        common.torture.taper = Fp2([gather, pinch]);
    }
    prim_scaled(
        kind,
        [top[0], top[1] - long / 2.0, top[2]],
        id_quat(),
        [1.0 / LARGER, long / (2.0 * half), 1.0 / LARGER],
    )
}

/// A piece of a fought-over place that holds together: `root`, and all the
/// rest on one stone let into the ground at `at`, `wide` and `deep`.
///
/// The ruin pass (`pds::ruin`) knocks about whatever hangs from a piece's
/// root, each part by itself, and takes a third of it away. These pieces
/// stand in such places only, so none would ever be seen as it was drawn -
/// and they are what somebody has mended already. What is dug in deeper
/// than half a metre the pass takes for a footing, and leaves standing.
pub(super) fn held(
    root: Generator,
    [wide, deep]: [f32; 2],
    [x, z]: [f32; 2],
    parts: Vec<Generator>,
) -> Generator {
    let stone = firm(slab([wide, 0.64, deep], [x, -0.305, z], Coat::DarkStone));
    nest(root, vec![nest(stone, parts)])
}

/// Cord wound round a joint: `turns` of it, its middle at `at`, round the
/// line `along`.
pub(super) fn lashing(
    at: [f32; 3],
    along: [f32; 3],
    [radius, high]: [f32; 2],
    turns: f32,
) -> Generator {
    let wire = 0.011;
    prim(
        helix(radius, wire, high / turns, turns, 12, Coat::Rope.into()),
        at,
        up_along(along),
    )
}

/// An open tin with earth in it, `radius` and `high`. What grows in it is
/// planted at [`tin_earth`].
pub(super) fn tin(foot: [f32; 3], [radius, high]: [f32; 2], coat: Coat) -> Vec<Generator> {
    let rim = [
        (0.0, 0.0),
        (radius, 0.0),
        (radius, high),
        (radius + 0.005, high + 0.004),
        (radius - 0.004, high + 0.006),
        (radius - 0.008, high - 0.03),
        (0.0, high - 0.03),
    ];
    vec![
        cut_round(&rim, 14, foot, coat),
        drum(
            radius - 0.006,
            0.03,
            10,
            [foot[0], foot[1] + tin_earth(high) - 0.015, foot[2]],
            soil(),
        ),
    ]
}

/// How high the earth stands in a [`tin`] so `high`.
pub(super) fn tin_earth(high: f32) -> f32 {
    high - 0.015
}
