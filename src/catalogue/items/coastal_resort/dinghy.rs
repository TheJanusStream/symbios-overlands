//! Dinghy - a resort prop (#972): the hotel's own little boat, drawn up on
//! two chocks. Lapped white planks under a turquoise strake, lemon yellow
//! within, and over her a small sail in the colours of the ices with the
//! town's shell on it. Oars, a picnic and a lifebelt are aboard already.

use std::f32::consts::{FRAC_PI_2, PI};

use bevy::math::Vec3;

use crate::catalogue::items::pirate::hull::{Hull, moved};
use crate::catalogue::items::util::{
    cushion, firm, id_quat, limb, nest, quat_x, quat_y, quat_z, slab, thrown, worn,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::RESORT_BAND;
use super::beach::{heap, pennant};
use super::coats::{CORAL, Coat, Hue, LEMON, TURQUOISE, WHITE};
use super::figures::lifebelt;
use super::icing::{Icing, basis, bound, shell, starfish};

pub struct Dinghy;

impl CatalogueEntry for Dinghy {
    fn slug(&self) -> &'static str {
        "dinghy"
    }
    fn name(&self) -> &'static str {
        "Dinghy"
    }
    fn description(&self) -> &'static str {
        "The hotel's little boat, white and turquoise, a sail in the colours of the ices set to dry."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Prop
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::CoastalResort]
    }
    fn prosperity_band(&self) -> ProsperityBand {
        RESORT_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 2.2,
            min_spawn_dist: 22.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

const HULL: Hull = Hull {
    fore: 1.62,
    aft: 1.36,
    beam: 0.64,
    depth: 0.54,
    sheer: [0.30, 0.14],
    rocker: [0.20, 0.06],
    rake: 0.12,
    transom: 0.72,
    bilge: 1.40,
    strakes: 6,
    over: false,
};
/// How high her keel lies on the chocks.
const UP: f32 = 0.20;
/// Her mast, a little before amidships.
const MAST: f32 = 0.52;

/// The sail: cloths side by side from the mast aft, each a colour of its
/// own, bellied by a breath of wind, the shell on it.
fn sail() -> Icing {
    const CLOTHS: usize = 6;
    const ROWS: usize = 5;
    let hues: [Hue; CLOTHS] = [
        Hue::White,
        Hue::Aqua,
        Hue::White,
        Hue::Lemon,
        Hue::White,
        Hue::Shell,
    ];
    let (tack, head) = (0.98_f32, 3.02_f32);
    let long = 1.52;
    // Across the sail and up it, from the mast.
    let point = |u: f32, v: f32| {
        let high = (head - tack) * (1.0 - 0.94 * u);
        let foot = tack + 0.10 * u;
        let belly = 0.17 * (PI * u.powf(0.8)).sin() * (1.0 - 0.75 * v * v);
        Vec3::new(MAST - 0.055 - long * u, foot + high * v, belly)
    };
    let mut w = Icing::new();
    for (i, hue) in hues.into_iter().enumerate() {
        let [u0, u1] = [i, i + 1].map(|k| k as f32 / CLOTHS as f32);
        for k in 0..ROWS {
            let [v0, v1] = [k, k + 1].map(|k| k as f32 / ROWS as f32);
            let [a, b, c, d] = [point(u0, v0), point(u1, v0), point(u1, v1), point(u0, v1)];
            // A plane through its lower edge and the middle of its upper.
            let x = (b - a).normalize();
            let up = (c + d - a - b) / 2.0;
            let z = x.cross(up).normalize();
            let y = z.cross(x);
            let flat = |p: Vec3| [(p - a).dot(x), (p - a).dot(y)];
            w.sheet_turned(
                Coat::Cloth(hue),
                &[flat(a), flat(b), flat(c), flat(d)],
                a.to_array(),
                basis(x.to_array(), y.to_array()),
            );
        }
    }
    let on = point(0.30, 0.34);
    for e in [-1.0, 1.0] {
        w.set(
            &shell(0.23, 7, [CORAL, Coat::Paint(Hue::Shell)], CORAL),
            [on.x, on.y - 0.02, on.z + 0.022 * e],
            quat_y(if e < 0.0 { 0.0 } else { PI }),
        );
    }
    w
}

fn build_tree() -> Generator {
    let at = |t: f32| HULL.skin(t, 1.0, 1.0);
    let mut parts = Vec::new();
    for (i, t) in [-0.05_f32, 0.44, -0.66].into_iter().enumerate() {
        let [x, y, z] = at(t);
        let wide = 2.0 * z * [0.90, 0.80, 0.90][i];
        parts.push(firm(worn(
            [0.20, 0.034, wide],
            0.012,
            [x, y - 0.13, 0.0],
            Coat::Paint(Hue::Teak),
        )));
    }
    parts.push(firm(cushion(
        [1.18, 0.075, 0.42],
        [0.35, 0.95],
        [8, 22],
        [0.02, 0.135, 0.0],
        Coat::Lying(Hue::Lemon, 0.10),
    )));
    parts.extend(HULL.planks(
        &[WHITE, WHITE, WHITE, WHITE, WHITE, TURQUOISE],
        [-1.0, 0.995],
    ));
    parts.extend(HULL.wale(0.80, 0.014, [-1.0, 0.985], Coat::Gold));
    parts.extend(HULL.wale(1.0, 0.026, [-1.01, 0.99], CORAL));
    parts.push(HULL.keelson(0.040, 0.13, TURQUOISE));
    parts.extend(HULL.board(0.045, &[WHITE, WHITE, WHITE, TURQUOISE, TURQUOISE]));
    parts.extend(HULL.quarters(0.026, CORAL));
    parts.extend(HULL.ribs(&[-0.62, -0.30, 0.20, 0.62], 0.014, LEMON));
    // Her name is a shell.
    let [stern, high, _] = HULL.skin(-1.0, 1.0, 1.0);
    parts.push(
        shell(0.13, 7, [Coat::Gold, LEMON], Coat::Gold)
            .part([stern - 0.030, high - 0.30, 0.0], quat_y(FRAC_PI_2)),
    );
    // Oars over the thwarts.
    for z in [-0.21_f32, 0.23] {
        let y = at(-0.05)[1] - 0.085;
        parts.push(limb(
            &[[0.95, y + 0.075, z, 0.016], [-0.75, y, z, 0.019]],
            [7, 2],
            Coat::Paint(Hue::Deck),
        ));
        let mut blade = worn([0.40, 0.014, 0.10], 0.006, [-0.93, y - 0.008, z], TURQUOISE);
        blade.transform.rotation = id_quat();
        parts.push(blade);
    }
    // Mast, boom, stay and sheet.
    parts.push(limb(
        &[[MAST, 0.10, 0.0, 0.034], [MAST, 3.18, 0.0, 0.020]],
        [10, 2],
        Coat::Paint(Hue::Teak),
    ));
    let mut rig = Icing::new();
    let teak = Coat::Paint(Hue::Teak);
    rig.bar(teak, [MAST, 0.955, 0.0], [MAST - 1.62, 1.050, 0.0], 0.036);
    rig.bar(Coat::Rope, [MAST, 3.10, 0.0], [1.60, 0.98, 0.0], 0.010);
    for e in [-1.0, 1.0] {
        let [x, y, z] = at(0.10);
        rig.bar(Coat::Rope, [MAST, 3.05, 0.0], [x, y, e * z], 0.009);
    }
    rig.bar(
        Coat::Rope,
        [MAST - 1.50, 1.03, 0.0],
        [-1.28, 0.62, 0.0],
        0.010,
    );
    rig.block(Coat::Gold, [0.05, 0.05, 0.05], [MAST, 3.20, 0.0]);
    rig.set(
        &pennant(CORAL, 0.13, 0.36),
        [MAST - 0.01, 3.10, 0.0],
        quat_z(-FRAC_PI_2),
    );
    parts.push(rig.here());
    parts.push(sail().here());
    // The picnic: a basket with a checked cloth, and a bottle.
    let [bx, by] = [0.12, 0.215];
    let mut basket = Icing::new();
    let straw = Coat::Straw;
    basket.stump(
        straw,
        [0.34, 0.20, 0.24],
        [0.0, 0.10, 0.0],
        quat_x(PI),
        0.16,
    );
    for i in 0..3 {
        let y = 0.045 + 0.06 * i as f32;
        let out = 0.300 + 0.018 * i as f32;
        basket.block(Coat::Rope, [out, 0.014, out - 0.100], [0.0, y, 0.0]);
    }
    basket.block(Coat::Rope, [0.355, 0.022, 0.255], [0.0, 0.20, 0.0]);
    basket.block(
        Coat::Cloth(Hue::White),
        [0.30, 0.03, 0.20],
        [0.0, 0.212, 0.0],
    );
    for i in 0..3 {
        let x = -0.10 + 0.10 * i as f32;
        basket.block(
            Coat::Cloth(Hue::Coral),
            [0.045, 0.036, 0.204],
            [x, 0.212, 0.0],
        );
    }
    let hoop = crate::catalogue::items::steampunk::wrought::arc([0.0, 0.19], 0.145, [0.0, PI], 9);
    basket.strap(straw, &hoop, [0.022; 2], 0.030, 0.0);
    parts.push(basket.part([bx, by, 0.02], quat_y(0.4)));
    parts.push(thrown(
        &[
            (0.0, 0.0),
            (0.036, 0.0),
            (0.038, 0.15),
            (0.014, 0.21),
            (0.013, 0.28),
            (0.0, 0.28),
        ],
        10,
        [bx + 0.22, by - 0.01, -0.14],
        Coat::Paint(Hue::Pistachio),
    ));
    // The belt hangs on her side.
    let [x, y, z] = HULL.skin(-0.30, 0.86, -1.0);
    parts.extend(lifebelt([x, y - 0.11, z - 0.075], 0.155, CORAL));
    let mut parts = moved(parts, [0.0, UP, 0.0]);
    // Two chocks under her, on raked sand.
    for t in [-0.52_f32, 0.46] {
        let [x, _, _] = HULL.skin(t, 0.0, 1.0);
        let keel = UP + HULL.keel(t) - 0.03;
        parts.push(firm(slab(
            [0.13, keel + 0.12, 0.62],
            [x, (keel - 0.12) / 2.0, 0.0],
            Coat::Paint(Hue::Deck),
        )));
        let mut horns = Icing::new();
        for e in [-1.0, 1.0] {
            horns.bar(
                Coat::Paint(Hue::Deck),
                [0.0, keel - 0.06, e * 0.20],
                [0.0, keel + 0.17, e * 0.36],
                0.085,
            );
        }
        parts.push(horns.part([x, 0.0, 0.0], id_quat()));
    }
    parts.push(heap([2.05, 1.15], 0.09));
    parts
        .push(starfish(0.10, Coat::Paint(Hue::Rose)).part([0.72, 0.082, -0.72], quat_x(FRAC_PI_2)));
    let root = parts.remove(0);
    nest(root, bound(parts))
}
