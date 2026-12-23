//! Banner pole - a Medieval prop. A blue mast wound with gold on three stone
//! steps: a red gonfalon with a lion's head swings from its bar, and a
//! two-coloured pennon streams downwind from the gilded spear above.

use std::f32::consts::FRAC_PI_2;

use crate::catalogue::items::util::{
    boss, carried, cut_round, drum, firm, helix, hoop, id_quat, limb, nest, plus, prim, quat_y,
    slab,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::coats::Coat;
use super::heraldry::{Charge, Gonfalon, pennon, shield};

/// The top of the steps, of the socket on them, and of the mast.
const STEPS: f32 = 0.42;
const SOCKET: f32 = 1.10;
const TOP: f32 = 5.35;
/// The gonfalon's bar.
const BAR: [f32; 3] = [0.0, 4.72, -0.42];

pub struct BannerPole;

impl CatalogueEntry for BannerPole {
    fn slug(&self) -> &'static str {
        "banner_pole"
    }
    fn name(&self) -> &'static str {
        "Banner Pole"
    }
    fn description(&self) -> &'static str {
        "The lord's colours: a red gonfalon with a gold lion and a long pennon on a blue and gold mast."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Prop
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Medieval]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::MEDIEVAL_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 1.4,
            min_spawn_dist: 20.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

fn build_tree() -> Generator {
    let step = |i: usize| {
        let (r, y) = (0.82 - 0.20 * i as f32, 0.07 + 0.14 * i as f32);
        firm(drum(r, 0.16, 8, [0.0, y, 0.0], Coat::Dressing))
    };
    let mut parts = vec![step(1), step(2)];
    // The socket: a turned stone that bears a shield to each side.
    let outline = [
        (0.27, 0.0),
        (0.27, 0.07),
        (0.215, 0.12),
        (0.215, 0.50),
        (0.27, 0.56),
        (0.27, 0.62),
        (0.12, 0.70),
        (0.0, 0.70),
    ];
    parts.push(firm(cut_round(
        &outline,
        8,
        [0.0, STEPS - 0.02, 0.0],
        Coat::Dressing,
    )));
    for i in 0..4 {
        let turn = quat_y(i as f32 * FRAC_PI_2);
        let (field, charge) = if i % 2 == 0 {
            (Coat::Lapis, Charge::Lily)
        } else {
            (Coat::Vermilion, Charge::Star)
        };
        let arms = shield([0.0, 0.0, -0.205], 0.40, field, (charge, Coat::Gold));
        parts.extend(carried(arms, [0.0, STEPS + 0.30, 0.0], turn, 1.0));
    }

    // The mast, wound with gold.
    let tall = TOP - SOCKET + 0.05;
    parts.push(firm(drum(
        0.075,
        tall,
        12,
        [0.0, TOP - tall / 2.0, 0.0],
        Coat::Lapis,
    )));
    let winding = helix(
        0.076,
        0.016,
        0.42,
        (TOP - SOCKET - 0.3) / 0.42,
        16,
        Coat::Gold.into(),
    );
    parts.push(prim(winding, [0.0, (TOP + SOCKET) / 2.0, 0.0], id_quat()));
    for (y, thick) in [(SOCKET + 0.06, 0.035), (TOP - 0.04, 0.04)] {
        parts.push(hoop([0.085, thick], [8, 16], [0.0, y, 0.0], Coat::Gold));
    }

    // An iron arm holds the bar out, and two cords stay its ends.
    let [_, y, z] = BAR;
    parts.push(slab([0.04, 0.05, 0.40], [0.0, y, z / 2.0], Coat::Iron));
    for e in [-1.0, 1.0] {
        let end = plus(BAR, [e * 0.66, 0.03, 0.0]);
        parts.push(limb(
            &[
                [0.0, y + 0.52, -0.06, 0.012],
                [end[0] * 0.55, y + 0.20, z * 0.62, 0.012],
                [end[0], end[1], end[2], 0.012],
            ],
            [5, 4],
            Coat::GoldCloth,
        ));
    }
    parts.push(boss([0.10; 3], [8, 12], [0.0, y + 0.52, 0.0], Coat::Gold));
    let banner = Gonfalon {
        wide: 1.20,
        tall: 2.60,
        field: Coat::RedCloth,
        border: Coat::GoldCloth,
        charge: Charge::Lion,
        metal: Coat::Gold,
    };
    parts.push(banner.swinging(BAR, 6.0));
    parts.push(pennon(
        [0.0, TOP - 0.02, 0.0],
        [0.72, 2.6],
        [Coat::BlueCloth, Coat::GoldCloth],
    ));
    nest(step(0), parts)
}
