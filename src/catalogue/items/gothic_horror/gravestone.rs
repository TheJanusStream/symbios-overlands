//! Gravestone - a Gothic Horror prop. A pointed headstone leaning a little,
//! an hourglass between two wings cut on its face, on a green grave with a
//! kerb round it; somebody has left a rose and a candle.

use crate::catalogue::items::fx::light::Lamp;
use crate::catalogue::items::util::{
    battered, cushion, firm, id_quat, nest, quat_mul, quat_x, quat_z, thrown, tipped, worn,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::coats::Coat;
use super::haunts::{candle, feathered_wing, ivy, rose};
use super::tracery::{Arch, P, Tracery};

pub struct Gravestone;

impl CatalogueEntry for Gravestone {
    fn slug(&self) -> &'static str {
        "gravestone"
    }
    fn name(&self) -> &'static str {
        "Gravestone"
    }
    fn description(&self) -> &'static str {
        "Leaning pointed headstone with a winged hourglass, a rose and a candle left on its grave."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Prop
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::GothicHorror]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::GOTHIC_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 0.8,
            min_spawn_dist: 18.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// Two bulbs and two caps: time, drawn flat, `h` high round the origin.
pub(super) fn hourglass_sign(t: &mut Tracery, h: f32, z: f32) {
    let bulbs: [P; 8] = [
        [-0.26, -0.42],
        [0.26, -0.42],
        [0.24, -0.20],
        [0.05, 0.0],
        [0.24, 0.20],
        [0.26, 0.42],
        [-0.26, 0.42],
        [-0.24, 0.20],
    ];
    let mut bulbs: Vec<P> = bulbs.map(|p| p.map(|v| v * h)).to_vec();
    bulbs.push([-0.05 * h, 0.0]);
    bulbs.push([-0.24 * h, -0.20 * h]);
    t.cut(Coat::Trim, &bulbs, [z - 0.03, z + 0.01]);
    for y in [-0.46, 0.46] {
        t.block(
            Coat::Trim,
            [0.74 * h, 0.11 * h, 0.065],
            [0.0, y * h, z - 0.01],
        );
    }
}

/// The headstone, its foot at the origin.
fn headstone() -> Tracery {
    let mut t = Tracery::new();
    let head = Arch {
        half: 0.31,
        spring: 0.80,
        sharp: 0.95,
    };
    let mut outline: Vec<P> = vec![[-0.38, -0.12], [0.38, -0.12], [0.38, 0.74], [0.31, 0.74]];
    outline.extend(head.head(6));
    outline.extend([[-0.31, 0.74], [-0.38, 0.74]]);
    t.cut(Coat::Carved, &outline, [-0.085, 0.085]);
    // A moulding round the face, and the shoulders' little balls.
    let mut rim = vec![[0.325, 0.10], [0.325, 0.66]];
    rim.extend(head.inset(0.055).head(6));
    rim.extend([[-0.325, 0.66], [-0.325, 0.10]]);
    t.plate(Coat::Sunk, &rim, -0.088);
    t.roll(Coat::Trim, &rim, 0.036, -0.085, true);
    for e in [-1.0, 1.0] {
        t.spike(
            Coat::Trim,
            [0.10, 0.16, 0.13],
            [e * 0.352, 0.735, 0.0],
            id_quat(),
            0.7,
        );
        let wing = feathered_wing(Coat::Trim, e, 0.27);
        t.add(wing, [e * 0.040, 0.835, -0.112], quat_z(-e * 0.62));
    }
    let mut glass = Tracery::new();
    hourglass_sign(&mut glass, 0.31, 0.0);
    t.add(glass, [0.0, 0.90, -0.115], id_quat());
    // Four lines nobody can read any more.
    for (i, w) in [0.44, 0.36, 0.42, 0.22].into_iter().enumerate() {
        t.block(
            Coat::Trim,
            [w, 0.022, 0.014],
            [0.0, 0.52 - 0.085 * i as f32, -0.084],
        );
    }
    t.add(rose(Coat::Trim, 0.055), [0.0, 1.17, -0.10], id_quat());
    t
}

fn build_tree() -> Generator {
    let kerb = firm(worn(
        [1.04, 0.30, 0.34],
        0.04,
        [0.0, 0.05, -0.50],
        Coat::Lichened,
    ));
    let lean = quat_mul(quat_z(0.045), quat_x(0.085));
    let mut parts = vec![
        headstone().at_turned([0.0, 0.18, -0.50], lean),
        firm(battered(
            [0.62, 1.0, 0.10],
            [0.0, 0.17, -0.45],
            [0.0; 2],
            0.02,
            Coat::Carved,
        )),
        firm(cushion(
            [0.43, 0.24, 0.74],
            [0.7, 0.45],
            [10, 20],
            [0.0, 0.05, 0.42],
            Coat::Sward,
        )),
        firm(worn(
            [0.62, 0.52, 0.15],
            0.05,
            [0.0, 0.16, 1.20],
            Coat::Lichened,
        )),
        ivy(
            &[
                &[[0.36, -0.10], [0.33, 0.30], [0.36, 0.62]],
                &[[0.34, 0.25], [0.14, 0.34]],
            ],
            0.075,
            0.05,
            15.0,
        )
        .at_turned([0.0, 0.18, -0.602], lean),
    ];
    parts[1] = tipped(parts[1].clone(), lean);
    for e in [-1.0, 1.0] {
        parts.push(firm(worn(
            [0.13, 0.26, 1.46],
            0.03,
            [e * 0.47, 0.06, 0.42],
            Coat::Lichened,
        )));
    }
    // The rose lies on the grave's foot, the candle burns in its jar.
    let jar = [
        (0.0, 0.0),
        (0.060, 0.0),
        (0.075, 0.05),
        (0.070, 0.11),
        (0.055, 0.115),
        (0.0, 0.05),
    ];
    parts.push(thrown(&jar, 12, [-0.27, 0.19, -0.63], Coat::Bronze));
    parts.extend(candle(
        [-0.27, 0.23, -0.63],
        0.15,
        Some(Lamp::Flame { over: 0.5 }),
    ));
    let mut flower = Tracery::new();
    flower.strut(
        Coat::Ivy,
        [0.0, 0.0, 0.0],
        [0.24, 0.02, 0.0],
        [0.012, 0.012],
        0.0,
        0.0,
    );
    flower.add(
        rose(Coat::Rose, 0.062),
        [0.0, 0.015, 0.0],
        crate::catalogue::items::util::quat_y(1.2),
    );
    parts.push(flower.at_turned([0.13, 0.215, -0.63], quat_z(0.05)));
    let mut grave = nest(kerb, parts);
    // The stone and its bed together stand over the plot's middle.
    grave.transform.translation.0[2] -= 0.2;
    grave
}
