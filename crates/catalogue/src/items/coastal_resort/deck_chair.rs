//! Deck chair - a resort prop (#972): the best seat of the season. A sling
//! of rose and white stripes hangs in a folding frame of varnished wood, its
//! scalloped edge over the sitter's knees; a straw hat waits on its corner,
//! and beside it a little table with a glass of lemonade and a novel.

use bevy::math::Vec3;

use crate::items::util::{
    cut_round, firm, id_quat, limb, nest, planted, quat_mul, quat_x, quat_y, quat_z, slab, thrown,
};
use crate::pds::Generator;
use crate::seeded::{ProsperityBand, ThemeArchetype};
use crate::{CatalogueEntry, Footprint, StructureRole};

use super::RESORT_BAND;
use super::beach::lemonade;
use super::coats::{CORAL, Coat, Hue, TURQUOISE, WHITE};
use super::icing::{Icing, basis, bound, row, scallops, starfish};

pub struct DeckChair;

impl CatalogueEntry for DeckChair {
    fn slug(&self) -> &'static str {
        "deck_chair"
    }
    fn name(&self) -> &'static str {
        "Deck Chair"
    }
    fn description(&self) -> &'static str {
        "A sling of rose and white stripes in a folding frame, a straw hat and a glass of lemonade."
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
            clearance: 0.9,
            min_spawn_dist: 20.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// Where its long frame ends, up at the sitter's head, and where the short
/// one does, under the knees: height and depth.
const HEAD: [f32; 2] = [1.02, 0.50];
const KNEES: [f32; 2] = [0.44, -0.46];

/// The sling from the head to the knees, hanging as cloth does.
fn sling(wide: f32) -> Icing {
    const LINE: [[f32; 2]; 7] = [
        HEAD,
        [0.70, 0.330],
        [0.46, 0.175],
        [0.315, 0.020],
        [0.285, -0.130],
        [0.345, -0.300],
        KNEES,
    ];
    const STRIPES: usize = 9;
    let step = wide / STRIPES as f32;
    let mut w = Icing::new();
    for (i, coat) in [Coat::Cloth(Hue::Rose), Coat::Cloth(Hue::White)]
        .into_iter()
        .enumerate()
    {
        let mut stripe = Icing::new();
        for pair in LINE.windows(2) {
            let [a, b] = [pair[0], pair[1]].map(|[y, z]| Vec3::new(0.0, y, z));
            let run = b - a;
            let h = step * 0.502;
            stripe.sheet_turned(
                coat,
                &[
                    [-h, -0.004],
                    [h, -0.004],
                    [h, run.length() + 0.004],
                    [-h, run.length() + 0.004],
                ],
                a.to_array(),
                basis([1.0, 0.0, 0.0], run.to_array()),
            );
        }
        let count = [STRIPES.div_ceil(2), STRIPES / 2][i];
        w.set(&row(&stripe, count, 2.0 * step), [0.0; 3], id_quat());
    }
    w
}

fn build_tree() -> Generator {
    let teak = Coat::Paint(Hue::Teak);
    let seat = 0.54;
    // What one sits on, in the sling's own shade.
    let mut parts = vec![firm(slab(
        [seat - 0.06, 0.05, 0.34],
        [0.0, 0.240, -0.10],
        Coat::Cloth(Hue::Rose),
    ))];
    let mut frame = Vec::new();
    for e in [-1.0, 1.0] {
        let [out, inner] = [e * 0.335, e * 0.300];
        // The long frame from the ground in front up to the head, the short
        // one from the ground behind up to the knees, and the strut.
        frame.push(firm(limb(
            &[
                [out, 0.0, -0.52, 0.022],
                [out, HEAD[0] + 0.03, HEAD[1] + 0.015, 0.022],
            ],
            [8, 2],
            teak,
        )));
        frame.push(limb(
            &[
                [inner, 0.0, 0.62, 0.020],
                [inner, KNEES[0], KNEES[1], 0.020],
            ],
            [8, 2],
            teak,
        ));
        let strut = e * 0.370;
        frame.push(limb(
            &[[strut, 0.66, 0.135, 0.015], [strut, 0.165, 0.42, 0.015]],
            [8, 2],
            teak,
        ));
    }
    parts.extend(frame);
    let mut rails = Icing::new();
    let across = |y: f32, z: f32, half: f32| ([-half, y, z], [half, y, z]);
    for (y, z, half, thick) in [
        (HEAD[0], HEAD[1], 0.355, 0.046),
        (KNEES[0], KNEES[1], 0.320, 0.044),
        (0.045, -0.482, 0.335, 0.034),
        (0.040, 0.572, 0.300, 0.034),
        (0.165, 0.42, 0.370, 0.028),
    ] {
        let (a, b) = across(y, z, half);
        rails.bar(teak, a, b, thick);
    }
    for e in [-1.0, 1.0] {
        rails.block(Coat::Brass, [0.012, 0.045, 0.045], [e * 0.360, 0.66, 0.135]);
        // Arms to lie back on.
        rails.block_turned(
            teak,
            [0.062, 0.026, 0.60],
            [e * 0.365, 0.665, -0.090],
            quat_x(0.05),
        );
        rails.bar(
            teak,
            [e * 0.365, 0.655, -0.35],
            [e * 0.317, 0.375, -0.385],
            0.026,
        );
    }
    parts.push(rails.here());
    parts.push(sling(seat).here());
    parts.push(crate::items::util::seat([0.0, 0.30, -0.06], 1));
    // Its edge over the knees, and the cushion at the head.
    parts.push(
        scallops(
            seat,
            0.13,
            9,
            [Coat::Cloth(Hue::Rose), Coat::Cloth(Hue::White)],
        )
        .part([0.0, KNEES[0] + 0.010, KNEES[1] - 0.028], id_quat()),
    );
    let mut pillow = Icing::new();
    pillow.stump(
        TURQUOISE,
        [0.42, 0.055, 0.19],
        [0.0, 0.028, 0.0],
        id_quat(),
        0.25,
    );
    pillow.stump(
        TURQUOISE,
        [0.42, 0.045, 0.19],
        [0.0, -0.022, 0.0],
        quat_x(std::f32::consts::PI),
        0.25,
    );
    for e in [-1.0, 1.0] {
        pillow.bar(WHITE, [e * 0.14, 0.0, 0.07], [e * 0.14, 0.02, 0.18], 0.014);
    }
    parts.push(pillow.part([0.0, 0.850, 0.375], quat_x(-1.10)));
    // The hat hung over the frame's corner.
    let brim = [
        (0.0, 0.10),
        (0.060, 0.098),
        (0.082, 0.070),
        (0.088, 0.0),
        (0.165, -0.014),
        (0.168, -0.004),
        (0.092, 0.012),
    ];
    let slant = quat_mul(quat_z(-0.42), quat_x(0.30));
    let on = [0.345, 1.045, 0.505];
    parts.push(planted(thrown(&brim, 20, [0.0; 3], Coat::Straw), on, slant));
    parts.push(planted(
        cut_round(
            &[(0.0, 0.0), (0.0905, 0.010), (0.0885, 0.038), (0.0, 0.040)],
            20,
            [0.0; 3],
            CORAL,
        ),
        on,
        slant,
    ));
    // The table: a white tray on crossed legs.
    let table = [-0.62, 0.0, -0.22];
    let top = 0.50;
    parts.push(firm(cut_round(
        &[
            (0.0, 0.0),
            (0.19, 0.0),
            (0.215, 0.020),
            (0.215, 0.050),
            (0.200, 0.050),
            (0.195, 0.026),
            (0.0, 0.026),
        ],
        24,
        [table[0], top - 0.026, table[2]],
        WHITE,
    )));
    let mut legs = Icing::new();
    let mut leg = Icing::new();
    leg.bar(
        TURQUOISE,
        [0.17, 0.0, 0.0],
        [-0.11, top - 0.015, 0.0],
        0.024,
    );
    leg.bar(TURQUOISE, [0.10, 0.12, 0.0], [-0.05, 0.12, 0.087], 0.016);
    legs.round(&leg, 3, 0.3);
    parts.push(legs.part(table, id_quat()));
    parts.push(
        scallops(0.22, 0.05, 4, [TURQUOISE; 2])
            .part([table[0], top + 0.004, table[2] - 0.206], id_quat()),
    );
    parts.extend(lemonade([table[0] + 0.07, top, table[2] - 0.05]));
    let mut novel = Icing::new();
    novel.block(CORAL, [0.115, 0.010, 0.165], [0.0, 0.005, 0.0]);
    novel.block(WHITE, [0.108, 0.018, 0.157], [0.002, 0.018, 0.0]);
    novel.block(CORAL, [0.115, 0.008, 0.165], [0.0, 0.030, 0.0]);
    parts.push(novel.part([table[0] - 0.07, top, table[2] + 0.05], quat_y(0.5)));
    parts.push(starfish(0.055, Coat::Paint(Hue::Lemon)).part(
        [table[0] - 0.07, top + 0.040, table[2] + 0.05],
        quat_x(std::f32::consts::FRAC_PI_2),
    ));
    let root = parts.remove(0);
    nest(root, bound(parts))
}
