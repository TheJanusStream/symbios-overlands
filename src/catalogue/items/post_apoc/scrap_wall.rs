//! Scrap wall - a Post-Apocalypse prop: a length of the camp's fence
//! (#972). Its foot is a quilt of painted sheet, its middle the front doors
//! of three cars, set side by side with their windows up, so that one looks
//! through a fence at whoever comes. The posts are road signs still, tins of
//! flowers hang on it, and a windmill on a bicycle wheel charges the lamps.

use std::f32::consts::PI;

use crate::catalogue::items::util::{
    firm, id_quat, nest, plus, quat_mul, quat_x, quat_y, quat_z, slab,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::coats::{BONE, CORAL, Coat, DENIM, Hue, RUST, SUN, TURQUOISE};
use super::garden::{bush, flowers, grass, sunflower};
use super::salvage::{bound, car_door, hub_cap, plate, pot, quilt, rod, stamped, windmill};
use super::stencils::{Sign, hand, sign};

pub struct ScrapWall;

impl CatalogueEntry for ScrapWall {
    fn slug(&self) -> &'static str {
        "scrap_wall"
    }
    fn name(&self) -> &'static str {
        "Scrap Wall"
    }
    fn description(&self) -> &'static str {
        "Fence of three car doors on a quilt of painted sheet, road signs and a small windmill on its posts."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Prop
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::PostApoc]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::POSTAPOC_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 2.0,
            min_spawn_dist: 18.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// Half its length, and where the quilt ends and the doors begin.
const HALF: f32 = 1.72;
const SILL: f32 = 0.92;

fn build_tree() -> Generator {
    // One long sheet, the back of it all.
    let mut root = plate_wall();
    root.kind = crate::catalogue::items::util::solid(root.kind);

    let quilted = [
        SUN,
        TURQUOISE,
        BONE,
        RUST,
        DENIM,
        CORAL,
        Coat::Paint(Hue::Leaf),
    ];
    let mut parts = stamped(
        quilt([2.0 * HALF, 0.84], [6, 2], &quilted, 5),
        [0.0, 0.50, -0.055],
        id_quat(),
    );
    // The posts: scaffold pipe, and two that carry their signs yet.
    let posts = [(-1.78, 2.48), (-0.58, 1.98), (0.58, 1.98), (1.78, 2.30)];
    for (x, high) in posts {
        parts.push(rod([x, -0.3, 0.03], [x, high, 0.03], 0.042, Coat::Steel));
        parts.push(slab([0.12, 0.05, 0.12], [x, 0.905, 0.02], Coat::Iron));
    }
    parts.push(plate(
        [2.0 * HALF + 0.27, 0.07, 0.16],
        [0.0, SILL, -0.02],
        id_quat(),
        Coat::Boards(0.12),
    ));
    parts.push(rod(
        [-1.80, 1.93, 0.03],
        [1.80, 1.93, 0.03],
        0.026,
        Coat::Steel,
    ));

    for (i, (x, coat, pane)) in [
        (1.16, Coat::Worn(Hue::Sun), Some(Coat::Glass)),
        (0.0, Coat::Worn(Hue::Coral), None),
        (-1.16, Coat::Worn(Hue::Turquoise), Some(Coat::Glass)),
    ]
    .into_iter()
    .enumerate()
    {
        let tilt = quat_z([0.012, -0.02, 0.016][i]);
        let mut door = stamped(car_door(coat, pane), [x, 1.47, -0.02], tilt);
        if i == 1 {
            // Hung from the other side of its car.
            door = stamped(
                car_door(coat, pane),
                [x, 1.47, -0.01],
                quat_mul(tilt, quat_y(PI)),
            );
        }
        parts.extend(door.into_iter().map(|part| {
            let body = matches!(part.kind, crate::pds::GeneratorKind::Superellipsoid { .. });
            if body { firm(part) } else { part }
        }));
    }
    parts.push(hand(0.34, [1.12, 1.27, -0.085], quat_z(0.12), BONE));

    // Signs on the outer posts, one bent.
    parts.extend(sign(
        Sign::Way(-0.6),
        0.52,
        [1.78, 2.14, -0.045],
        quat_z(0.05),
    ));
    parts.extend(sign(Sign::Bend, 0.46, [-0.60, 0.62, -0.125], quat_z(0.07)));
    parts.push(windmill(0.46, [-1.78, 2.46, -0.12], [SUN, CORAL], 40.0));
    parts.push(slab([0.09, 0.09, 0.16], [-1.78, 2.46, -0.02], Coat::Iron));

    // Tins wired to the fence, each with its flowers.
    for (i, (x, y, coat)) in [
        (0.58, 1.02, BONE),
        (-0.44, 1.02, SUN),
        (1.62, 1.02, TURQUOISE),
    ]
    .into_iter()
    .enumerate()
    {
        let at = [x, y - 0.065, -0.17];
        parts.push(slab(
            [0.05, 0.03, 0.10],
            plus(at, [0.0, 0.04, 0.06]),
            Coat::Iron,
        ));
        parts.extend(pot(0.085, 0.17, at, coat));
        let top = plus(at, [0.0, 0.18, 0.0]);
        match i {
            1 => parts.extend(bush(top, 0.10, 0.22, 6, 2)),
            _ => parts.extend(flowers(
                top,
                0.07,
                0.18,
                4,
                [[CORAL, SUN], [SUN, BONE]][i / 2],
                i,
            )),
        }
    }
    parts.push(hub_cap(0.15, [0.42, 0.55, -0.105], quat_x(-PI / 2.0)));
    parts.push(hub_cap(0.11, [0.76, 0.40, -0.105], quat_x(-PI / 2.0)));

    // Sunflowers that have grown up behind it, and grass along its foot.
    parts.extend(sunflower([0.66, 0.0, 0.34], 2.42, 0.23, 0.15));
    parts.extend(sunflower([0.20, 0.0, 0.40], 2.16, 0.19, -0.35));
    for (i, x) in [-1.62, -1.05, -0.30, 0.36, 0.98, 1.60]
        .into_iter()
        .enumerate()
    {
        let z = if i % 2 == 0 { -0.16 } else { 0.18 };
        parts.extend(grass([x, 0.0, z], 0.26 + 0.05 * (i % 2) as f32, i % 3));
    }
    nest(root, bound(parts))
}

/// The sheet behind the quilt, which stops a visitor.
fn plate_wall() -> Generator {
    slab(
        [2.0 * HALF, SILL, 0.05],
        [0.0, SILL / 2.0, 0.0],
        Coat::Ribbed(Hue::Zinc),
    )
}
