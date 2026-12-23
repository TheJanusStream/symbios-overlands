//! Owner Vine Cradle - a family monument for worlds that grow their own
//! (#1796): Solarpunk and Alien-Organic.
//!
//! A frame nobody built: out of one ribbed bulb two stems rise, wind once
//! about a thinner shoot each, and roll up over the portrait into two
//! fiddleheads that face one another. Broad leaves hold the board from
//! below, seed pods hang lit from the stems, and a flower stands open where
//! the fiddleheads touch.
//!
//! See [`civic::monument`](crate::catalogue::items::civic::monument) for the
//! rules this family shares.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use crate::catalogue::items::solarpunk::joinery::curl;
use crate::catalogue::items::util::{
    assemble, bind, blade, boss, carried, cut_round, disc, drum, finish, firm, footing, glow, hoop,
    id_quat, limb, pfp_panel, plus, quat_x, quat_z, round, strut, thrown, tipped, turns, upright,
    worn,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::{Generator, SovereignMaterialSettings};
use crate::seeded_defaults::ThemeArchetype;

const PANEL: f32 = 1.5;
const PANEL_Y: f32 = 2.75;
/// The portrait's face, and the plane the stems stand in.
const FACE: f32 = -0.16;
const STEM_Z: f32 = 0.05;
const CLEARANCE: f32 = 2.6;

pub struct LivingFrameMonument;

impl CatalogueEntry for LivingFrameMonument {
    fn slug(&self) -> &'static str {
        "living_frame_monument"
    }
    fn name(&self) -> &'static str {
        "Owner Vine Cradle"
    }
    fn description(&self) -> &'static str {
        "Two stems out of one bulb, rolled up like young ferns over the owner's portrait."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Monument
    }
    // themes() stays empty: a family monument joins its themes' pools
    // through the kindred tables, never as a theme's own.
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[]
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: CLEARANCE,
            min_spawn_dist: 8.0,
        }
    }
    fn build(&self, local_did: &str) -> Generator {
        build_tree(local_did)
    }
}

/// The stems: a deep green with a shine of violet at the shoots and pods.
fn stalk() -> SovereignMaterialSettings {
    finish([0.13, 0.27, 0.10], 0.5, 0.0)
}
fn shoot() -> SovereignMaterialSettings {
    finish([0.38, 0.13, 0.36], 0.5, 0.0)
}
fn leaf() -> SovereignMaterialSettings {
    finish([0.17, 0.38, 0.09], 0.55, 0.0)
}
fn rind() -> SovereignMaterialSettings {
    finish([0.50, 0.30, 0.16], 0.7, 0.0)
}
fn petal() -> SovereignMaterialSettings {
    finish([0.86, 0.30, 0.26], 0.5, 0.0)
}
fn sap() -> SovereignMaterialSettings {
    glow([0.12, 0.85, 0.42], 1.5)
}

fn build_tree(did: &str) -> Generator {
    let mut parts = vec![firm(worn(
        [3.0, 0.30, 1.3],
        0.07,
        [0.0, 0.15, 0.0],
        finish([0.52, 0.46, 0.35], 0.9, 0.0),
    ))];
    parts.push(footing(2.9, 1.2, [0.0, 0.0], CLEARANCE));
    // The bulb, and the ribs that run down it into roots.
    parts.push(firm(thrown(
        &[
            (0.0, 0.0),
            (0.40, 0.0),
            (0.56, 0.22),
            (0.54, 0.48),
            (0.36, 0.78),
            (0.24, 0.98),
            (0.30, 1.10),
            (0.0, 1.06),
        ],
        22,
        [0.0, 0.26, 0.0],
        rind(),
    )));
    for (i, a) in turns(9) {
        let a = a + 0.2;
        let far = 1.25 + 0.16 * (i as f32 * 2.3).sin();
        // The kerb is longer than it is deep, and so are the roots.
        let foot = |out: f32, y: f32, thick: f32| {
            let [x, y, z] = round(a, out, y);
            let [x, z] = [x.clamp(-1.38, 1.38), (0.62 * z).clamp(-0.52, 0.52)];
            [x, y, z, thick]
        };
        let [x0, _, z0] = round(a, 0.25, 0.0);
        let [x1, _, z1] = round(a, 0.55, 0.0);
        parts.push(limb(
            &[
                [x0, 1.22, z0, 0.045],
                [x1, 0.76, z1, 0.070],
                foot(0.82, 0.42, 0.075),
                foot(far, 0.31, 0.045),
            ],
            [6, 3],
            if i % 3 == 0 { shoot() } else { stalk() },
        ));
    }

    board(&mut parts, did);
    for s in [-1.0_f32, 1.0] {
        stem(&mut parts, s);
    }
    flower(&mut parts);
    assemble(parts)
}

/// The board, round like a lily's pad, with a rim, and the portrait on it.
fn board(parts: &mut Vec<Generator>, did: &str) {
    parts.push(firm(disc(
        1.14,
        0.09,
        32,
        [0.0, PANEL_Y, FACE + 0.080],
        finish([0.055, 0.105, 0.070], 0.8, 0.0),
    )));
    parts.push(tipped(
        hoop([1.13, 0.060], [8, 40], [0.0, PANEL_Y, FACE + 0.075], rind()),
        upright(),
    ));
    parts.push(pfp_panel(did, PANEL, [0.0, PANEL_Y, FACE]));
    // Beads of sap round the rim, where the portrait leaves it free.
    for (i, a) in turns(4) {
        for off in [-0.24_f32, 0.0, 0.24] {
            let a = a + off;
            let r = 0.955 + 0.004 * i as f32;
            parts.push(boss(
                [0.036, 0.036, 0.030],
                [6, 8],
                [r * a.cos(), PANEL_Y + r * a.sin(), FACE + 0.030],
                sap(),
            ));
        }
    }
    // Veins on its back, as under a lily's pad.
    let mut veins = Vec::new();
    for (_, a) in turns(11) {
        let on = |r: f32| [r * a.cos(), PANEL_Y + r * a.sin(), FACE + 0.130];
        veins.push(strut(on(0.10), on(1.10), 0.030, 5, leaf()));
    }
    parts.extend(bind(veins));
    // Its stalk, out of the bulb.
    parts.push(firm(drum(0.13, 1.9, 10, [0.0, 2.02, FACE + 0.21], stalk())));
}

/// The line of the stem on side `s`, from the bulb to its fiddlehead.
fn line(s: f32) -> Vec<[f32; 4]> {
    let mut run = vec![
        [s * 0.12, 1.10, STEM_Z, 0.125],
        [s * 0.55, 1.30, STEM_Z, 0.120],
        [s * 1.12, 1.75, STEM_Z, 0.112],
        [s * 1.38, 2.50, STEM_Z, 0.105],
        [s * 1.32, 3.30, STEM_Z, 0.098],
        [s * 1.18, 3.85, STEM_Z, 0.092],
    ];
    let turn = if s > 0.0 {
        [0.35, 6.6]
    } else {
        [PI - 0.35, -6.6]
    };
    run.extend(curl(
        [s * 0.62, 4.16, STEM_Z],
        turn,
        [0.56, 0.12],
        [0.088, 0.040],
        10,
    ));
    run
}

fn stem(parts: &mut Vec<Generator>, s: f32) {
    let run = line(s);
    parts.push(limb(&run, [9, 3], stalk()));
    // The thinner shoot winds about it and leaves it with a curl.
    let mut vine: Vec<[f32; 4]> = (0..=8)
        .map(|i| {
            let t = i as f32 * 5.0 / 8.0;
            let k = (t as usize).min(4);
            let u = t - k as f32;
            let [x, y, z, r] = [0, 1, 2, 3].map(|j| run[k][j] + (run[k + 1][j] - run[k][j]) * u);
            let a = TAU * 1.5 * i as f32 / 8.0;
            [
                x + s * (r + 0.015) * a.cos(),
                y,
                z - (r + 0.015) * a.sin(),
                0.042,
            ]
        })
        .collect();
    let turn = if s > 0.0 { [PI, -5.2] } else { [0.0, 5.2] };
    vine.extend(curl(
        [s * 1.62, 4.05, STEM_Z],
        turn,
        [0.24, 0.07],
        [0.036, 0.028],
        7,
    ));
    parts.push(limb(&vine, [6, 3], shoot()));

    // Broad leaves: two hold the board from below, two stand off outside.
    for (at, turn, lean, size) in [
        ([s * 0.42, 1.28, -0.12], FRAC_PI_2, 0.62 * s, 0.98),
        ([s * 1.20, 1.88, -0.04], FRAC_PI_2, 1.10 * s, 0.80),
        ([s * 1.36, 2.95, 0.02], FRAC_PI_2, 1.32 * s, 0.70),
    ] {
        let part = blade(
            -turn,
            &[
                [0.0, 0.0, 0.020],
                [0.16, 0.30, 0.032],
                [0.24, 0.68, 0.036],
                [0.16, 1.05, 0.024],
                [-0.06, 1.34, 0.003],
            ],
            7.5,
            [8, 4],
            leaf(),
        );
        parts.extend(carried(vec![part], at, quat_z(-lean), size));
    }
    // Seed pods hang lit from the stem's shoulder.
    let mut cords = Vec::new();
    for (x, top, drop) in [
        (1.30_f32, 3.42, 0.34),
        (1.44, 2.30, 0.42),
        (1.02, 1.66, 0.26),
    ] {
        let from = [s * x, top, STEM_Z - 0.08];
        let to = plus(from, [s * 0.10, -drop, -0.12]);
        cords.push(strut(from, to, 0.014, 5, shoot()));
        parts.push(thrown(
            &[
                (0.0, -0.20),
                (0.05, -0.17),
                (0.095, -0.05),
                (0.07, 0.06),
                (0.0, 0.10),
            ],
            12,
            plus(to, [0.0, -0.05, 0.0]),
            sap(),
        ));
        for (_, a) in turns(3) {
            let sepal = blade(
                a,
                &[
                    [0.0, 0.10, 0.012],
                    [0.09, 0.03, 0.018],
                    [0.115, -0.10, 0.003],
                ],
                4.0,
                [6, 3],
                petal(),
            );
            parts.extend(carried(
                vec![sepal],
                plus(to, [0.0, -0.04, 0.0]),
                id_quat(),
                1.0,
            ));
        }
    }
    parts.extend(bind(cords));
}

/// The flower where the two fiddleheads touch.
fn flower(parts: &mut Vec<Generator>) {
    let at = [0.0, 4.52, STEM_Z - 0.10];
    parts.push(cut_round(
        &[
            (0.0, -0.75),
            (0.035, -0.70),
            (0.06, -0.10),
            (0.12, 0.02),
            (0.0, 0.06),
        ],
        8,
        at,
        stalk(),
    ));
    let mut whole = Vec::new();
    for (i, a) in turns(7) {
        whole.push(blade(
            a,
            &[
                [0.03, 0.0, 0.014],
                [0.18, 0.10, 0.026],
                [0.36, 0.13, 0.026],
                [0.52, 0.02, 0.003],
            ],
            5.6,
            [8, 4],
            if i % 2 == 0 {
                petal()
            } else {
                finish([0.93, 0.62, 0.30], 0.5, 0.0)
            },
        ));
    }
    whole.push(boss([0.11, 0.08, 0.11], [7, 12], [0.0, 0.05, 0.0], sap()));
    // It looks out to the front, a little up.
    let turn = quat_x(-FRAC_PI_2 + 0.45);
    parts.extend(carried(whole, plus(at, [0.0, 0.10, -0.06]), turn, 1.0));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalogue::items::overhaul::{assert_no_z_fighting, assert_nothing_floats};
    use crate::catalogue::items::util::{assert_owner_panel, assert_sanitize_stable};

    #[test]
    fn build_round_trips_through_sanitize() {
        assert_sanitize_stable(
            &LivingFrameMonument.build("did:plc:test"),
            "living_frame_monument",
        );
    }

    #[test]
    fn carries_exactly_one_square_owner_panel() {
        assert_owner_panel(&LivingFrameMonument, "did:plc:test");
    }

    #[test]
    fn nothing_z_fights_or_floats() {
        let built = LivingFrameMonument.build("did:plc:test");
        assert_no_z_fighting(&built, "living_frame_monument");
        assert_nothing_floats(&built, "living_frame_monument");
    }
}
