//! Market stall - a greengrocer's stall under a striped tent roof, its
//! goods in tilted crates. An escalation-Calm scatter prop: open-air
//! commerce signals a peaceful, trading settlement in any setting.
//!
//! The serving side faces the -Z render front: fruit, melon and scale there,
//! more goods on the ground before the counter, and the vendor's own side
//! with a shelf behind it (+Z).
//!
//! **The roof is cloth, not boards** (#972). Every stripe is one gore: a
//! [`spine`] laid eave to eave over the ridge and flattened by its node's
//! scale, so it hangs in a real sag ([`gore`]). The gores hang deeper toward
//! the middle of the stall and lie on the rafters at its gables. A gore is
//! authored [`GORE_DRAFT`] times too large in height and depth and scaled
//! back, which is what makes it wide across the stall and thin through the
//! cloth. The scalloped edge is a hem with one half disc to a stripe, and it
//! sways in the wind with everything sewn to it.
//!
//! **A heap of fruit is one [`blob_group`]**: up to sixteen fruits with no
//! blend between them, over a bed of straw, with the half nobody sees cut
//! away ([`heap`]) - one node and one material, where the same fruits as
//! spheres would be sixteen of each.
//!
//! **What holds what.** The chest under the counter is the root; the counter
//! top carries its goods; one corner post carries the whole frame, and the
//! frame its roof, its shelf and what hangs from its beams, so a drag or a
//! ruin's lean takes them together.

use std::collections::HashMap;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

use crate::catalogue::items::fx::light::{Lamp, lit};
use crate::catalogue::items::util::{
    aim_y, blob_capsule, blob_ellipsoid, blob_group, cone, cuboid_tapered, cylinder_tapered, glow,
    id_quat, lathe, nest, prim, prim_scaled, quarter_turn, quat_mul, quat_x, quat_y, quat_z, solid,
    sphere, spine, strut, superellipsoid, tiles_per_metre, tint, torus, turning, wedge, windblown,
    with_cut,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::generator::{BlobElement, UvMapping};
use crate::pds::{
    Fp, Fp3, Fp64, Generator, GeneratorKind, PropMeshType, SovereignCactusSkinConfig,
    SovereignFlowerConfig, SovereignLeafConfig, SovereignMaterialSettings, SovereignPetalConfig,
    SovereignPlankConfig, SovereignTextureConfig,
};
use crate::seeded_defaults::{EscalationBand, EscalationTier, ThemeArchetype};

use super::{LANTERN_WARM, cloth};

pub struct MarketStall;

impl CatalogueEntry for MarketStall {
    fn slug(&self) -> &'static str {
        "market_stall"
    }
    fn name(&self) -> &'static str {
        "Market Stall"
    }
    fn description(&self) -> &'static str {
        "Greengrocer's stall under a striped tent roof, with fruit, flowers and a scale."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Prop
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        super::all_themes()
    }
    fn escalation_band(&self) -> EscalationBand {
        EscalationBand::only(EscalationTier::Calm)
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 1.5,
            min_spawn_dist: 20.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

// ---- The frame and its roof (metres; y up from the ground).

/// Corner posts, from the stall's centre, and their thickness.
const POST: [f32; 2] = [0.96, 0.62];
const POST_W: f32 = 0.075;
/// The roof's ridge and eaves: their heights, and how far an eave stands
/// out from the ridge.
const RIDGE: f32 = 2.44;
const EAVE: f32 = 1.98;
const EAVE_Z: f32 = 0.88;
/// Half the roof's width, and its stripes - odd, so both gables are red.
const HALF_W: f32 = 1.17;
const STRIPES: usize = 9;
const STRIPE_W: f32 = 2.0 * HALF_W / STRIPES as f32;
/// How far a gore hangs below the straight line from ridge to eave: over
/// the gables, and how much more in the middle of the stall.
const SAG: [f32; 2] = [0.02, 0.055];
/// How much too large a gore is authored in height and depth.
const GORE_DRAFT: f32 = 10.0;
/// The beams along the eaves, a hand below the roof's line over the posts so
/// the sagging cloth clears them.
const BEAM_Y: f32 = RIDGE - POST[1] * (RIDGE - EAVE) / EAVE_Z - 0.125;
/// The vendor's shelf.
const SHELF_Y: f32 = 1.30;

// ---- The counter.

/// The counter top's middle height and thickness.
const TOP_Y: f32 = 0.80;
const TOP_T: f32 = 0.045;
/// The level goods stand on.
const TOP: f32 = TOP_Y + TOP_T * 0.5;
/// The chest's depth range.
const CHEST_Z: [f32; 2] = [-0.47, 0.07];
/// The raked riser the crates lie on: its x range, depth, rise and middle.
const RISER_X: [f32; 2] = [-0.93, 0.45];
const RISER_D: f32 = 0.50;
const RISER_H: f32 = 0.20;
const RISER_Z: f32 = -0.27;
/// A crate, across and up the rake.
const CRATE: [f32; 2] = [0.44, 0.45];
/// How much of a crate is open, of its width and depth.
const CRATE_BORE: f32 = 0.93;
/// Mesh cells across a heap: about seven to a fruit, the fewest that keep
/// it round at arm's length.
const HEAP_CELLS: u32 = 26;

// ---- Colours.

const OAK: [f32; 3] = [0.52, 0.35, 0.19];
const OAK_DARK: [f32; 3] = [0.30, 0.18, 0.09];
const DEAL: [f32; 3] = [0.66, 0.49, 0.29];
const PAINT: [f32; 3] = [0.17, 0.42, 0.40];
const STRIPE_RED: [f32; 3] = [0.60, 0.13, 0.11];
const STRIPE_CREAM: [f32; 3] = [0.88, 0.82, 0.68];
const STRAW: [f32; 3] = [0.62, 0.53, 0.30];
const BURLAP: [f32; 3] = [0.78, 0.64, 0.43];
const BRASS: [f32; 3] = [0.72, 0.50, 0.18];
const IRON: [f32; 3] = [0.10, 0.10, 0.11];
const ZINC: [f32; 3] = [0.52, 0.55, 0.57];

/// Plain matt paint, skin or crust.
fn plain(color: [f32; 3], roughness: f32) -> SovereignMaterialSettings {
    SovereignMaterialSettings {
        base_color: Fp3(color),
        roughness: Fp(roughness),
        metallic: Fp(0.0),
        ..Default::default()
    }
}

fn metal(color: [f32; 3], roughness: f32) -> SovereignMaterialSettings {
    SovereignMaterialSettings {
        metallic: Fp(0.8),
        ..plain(color, roughness)
    }
}

/// Boards `width` metres wide with their grain along the face. No stagger:
/// it cuts each board into thirds, which is what made the old counter read
/// as brick (`util::upright_boards`).
fn boards(color: [f32; 3], width: f32) -> SovereignMaterialSettings {
    SovereignMaterialSettings {
        base_color: Fp3(color),
        roughness: Fp(0.8),
        metallic: Fp(0.0),
        uv_scale: tiles_per_metre(width * 4.0),
        texture: SovereignTextureConfig::Plank(SovereignPlankConfig {
            plank_count: Fp64(4.0),
            stagger: Fp64(0.0),
            knot_density: Fp64(0.1),
            color_wood_light: Fp3(tint(color, [1.18; 3])),
            color_wood_dark: Fp3(tint(color, [0.64; 3])),
            ..Default::default()
        }),
        ..Default::default()
    }
}

/// [`boards`] standing upright, or running away from the viewer on a top.
fn turned_boards(color: [f32; 3], width: f32) -> SovereignMaterialSettings {
    quarter_turn(boards(color, width))
}

fn bar(size: [f32; 3], at: [f32; 3], material: SovereignMaterialSettings) -> Generator {
    prim(cuboid_tapered(size, 0.0, material), at, id_quat())
}

/// A square bar between two points.
fn brace(from: [f32; 3], to: [f32; 3], width: f32) -> Generator {
    let d = [to[0] - from[0], to[1] - from[1], to[2] - from[2]];
    let length = d.iter().map(|c| c * c).sum::<f32>().sqrt();
    prim(
        cuboid_tapered([width, length, width], 0.0, turned_boards(OAK, width)),
        [0, 1, 2].map(|i| (from[i] + to[i]) * 0.5),
        aim_y(d.map(|c| c / length)),
    )
}

/// A fixed scatter in `[-1, 1]`, so no two fruits of a heap sit alike.
fn jitter(i: usize, salt: usize) -> f32 {
    let step = (i * 7 + salt * 13 + 1) as f32 * 0.618_034;
    step.fract() * 2.0 - 1.0
}

fn build_tree() -> Generator {
    let depth = CHEST_Z[1] - CHEST_Z[0];
    let mid_z = (CHEST_Z[0] + CHEST_Z[1]) * 0.5;
    let front = CHEST_Z[0];
    let trim = tint(PAINT, [0.72; 3]);

    let chest = prim(
        solid(cuboid_tapered(
            [1.80, 0.74, depth],
            0.0,
            turned_boards(PAINT, 0.10),
        )),
        [0.0, 0.42, mid_z],
        id_quat(),
    );
    let mut parts = vec![
        // The plinth it stands on, and the rail and stiles that panel its
        // front.
        prim(
            solid(cuboid_tapered(
                [1.86, 0.09, depth + 0.06],
                0.0,
                boards(OAK_DARK, 0.09),
            )),
            [0.0, 0.045, mid_z],
            id_quat(),
        ),
        bar(
            [1.84, 0.08, 0.03],
            [0.0, 0.74, front - 0.005],
            boards(trim, 0.09),
        ),
    ];
    for x in [-0.88, -0.30, 0.30, 0.88] {
        parts.push(bar(
            [0.07, 0.62, 0.03],
            [x, 0.40, front - 0.004],
            turned_boards(trim, 0.09),
        ));
    }
    parts.push(counter());
    parts.push(frame());
    parts.extend(ground_goods());
    nest(chest, parts)
}

// ---- The counter and what lies on it.

/// How steeply the riser and its crates tilt toward the customer.
fn rake() -> f32 {
    (RISER_H / RISER_D).atan()
}

/// A point of the riser's slope: `up` metres up the rake from its middle and
/// `out` metres off it.
fn on_rake(x: f32, up: f32, out: f32) -> [f32; 3] {
    let (s, c) = rake().sin_cos();
    [
        x,
        TOP + RISER_H * 0.5 + s * up + c * out,
        RISER_Z + c * up - s * out,
    ]
}

/// What a heap is of: its fruits across and up the rake, one fruit's
/// half-extents, its colour and its gloss.
struct Fruit {
    rows: [usize; 2],
    half: [f32; 3],
    color: [f32; 3],
    roughness: f32,
}

const AUBERGINES: Fruit = Fruit {
    rows: [5, 2],
    half: [0.041, 0.041, 0.108],
    color: [0.16, 0.03, 0.17],
    roughness: 0.28,
};
const ORANGES: Fruit = Fruit {
    rows: [4, 4],
    half: [0.054, 0.053, 0.054],
    color: [0.92, 0.38, 0.04],
    roughness: 0.55,
};
const APPLES: Fruit = Fruit {
    rows: [4, 4],
    half: [0.054, 0.050, 0.054],
    color: [0.62, 0.06, 0.05],
    roughness: 0.35,
};

/// A crate's fill: one layer of fruit, domed toward the middle, touching
/// without melting together, the hidden lower part cut off.
fn heap(fruit: &Fruit, salt: usize) -> GeneratorKind {
    let [nx, nz] = fruit.rows;
    // -1 to 1 across a row of n.
    let along = |i: usize, n: usize| 2.0 * i as f32 / (n - 1) as f32 - 1.0;
    let reach = |axis: usize| CRATE[axis] * CRATE_BORE * 0.5 - fruit.half[axis * 2] * 1.06 - 0.006;
    let mut fruits: Vec<BlobElement> = Vec::with_capacity(nx * nz);
    for i in 0..nx {
        for k in 0..nz {
            let (u, w) = (along(i, nx), along(k, nz));
            let n = i * nz + k;
            let size = 0.99 + 0.07 * jitter(n, salt + 3);
            fruits.push(BlobElement {
                rotation: quat_x(0.45 * jitter(n, salt + 4)),
                ..blob_ellipsoid(
                    [
                        u * reach(0) + 0.006 * jitter(n, salt),
                        0.05 * (1.0 - 0.5 * (u * u + w * w)) + 0.006 * jitter(n, salt + 1),
                        w * reach(1) + 0.006 * jitter(n, salt + 2),
                    ],
                    fruit.half.map(|h| h * size),
                    0.0,
                )
            });
        }
    }
    with_cut(
        blob_group(fruits, HEAP_CELLS, plain(fruit.color, fruit.roughness)),
        [0.0, 1.0],
        [0.42, 1.0],
        0.0,
    )
}

/// A slatted crate on the riser, bedded with straw and heaped with `fruit`,
/// a price card on its front.
fn crate_of(x: f32, fruit: &Fruit, salt: usize) -> Vec<Generator> {
    let tilt = quat_x(-rake());
    let up = 0.012;
    let on = |size: [f32; 3], up: f32, out: f32, m| {
        prim(cuboid_tapered(size, 0.0, m), on_rake(x, up, out), tilt)
    };
    let slats = |out: f32| {
        prim(
            with_cut(
                cuboid_tapered([CRATE[0], 0.052, CRATE[1]], 0.0, boards(DEAL, 0.055)),
                [0.0, 1.0],
                [0.0, 1.0],
                CRATE_BORE,
            ),
            on_rake(x, up, out),
            tilt,
        )
    };
    let bed = CRATE.map(|c| c * CRATE_BORE + 0.004);
    let face = up - CRATE[1] * 0.5;
    vec![
        slats(0.026),
        slats(0.096),
        on([bed[0], 0.085, bed[1]], up, 0.046, plain(STRAW, 0.95)),
        prim(heap(fruit, salt), on_rake(x, up, 0.085), tilt),
        on(
            [0.15, 0.075, 0.012],
            face - 0.004,
            0.085,
            plain(STRIPE_CREAM, 0.8),
        ),
        on(
            [0.10, 0.030, 0.012],
            face - 0.007,
            0.088,
            plain([0.30, 0.09, 0.07], 0.8),
        ),
    ]
}

/// A melon's rind: pale stripes on dark green, pole to pole.
fn rind() -> SovereignMaterialSettings {
    let pale = Fp3([0.30, 0.48, 0.18]);
    SovereignMaterialSettings {
        texture: SovereignTextureConfig::CactusSkin(SovereignCactusSkinConfig {
            rib_count: 9,
            areole_rows: 2,
            rib_depth: Fp64(0.15),
            color_skin: pale,
            color_valley: Fp3([0.05, 0.17, 0.05]),
            // No areoles and no spines: they wear the skin's own colour.
            color_areole: pale,
            color_spine: pale,
            spine_count: 0,
            normal_strength: Fp(0.2),
            ..Default::default()
        }),
        ..plain([0.16, 0.36, 0.12], 0.42)
    }
}

/// A whole melon lying on its side, and half of one leaning on it with its
/// cut face to the customer.
fn melons() -> Vec<Generator> {
    let (x, r) = (0.70, 0.135);
    let mut whole = superellipsoid([r, 0.175, r], 1.0, 1.0, rind());
    whole.set_uv_mapping(UvMapping::Fit);
    let lean = quat_x(-1.0);
    let at = [x + 0.02, TOP + 0.115, -0.36];
    vec![
        prim(
            whole,
            [x, TOP + r - 0.002, -0.08],
            quat_mul(quat_y(0.35), quat_z(FRAC_PI_2)),
        ),
        prim(
            with_cut(sphere(r, 4, rind()), [0.0, 1.0], [0.0, 0.5], 0.0),
            at,
            lean,
        ),
        // The white of the rind, and the flesh proud of it.
        prim(
            cylinder_tapered(r - 0.004, 0.012, 28, 0.0, plain([0.80, 0.86, 0.62], 0.5)),
            at,
            lean,
        ),
        prim(
            cylinder_tapered(r - 0.017, 0.018, 28, 0.0, plain([0.80, 0.10, 0.09], 0.35)),
            at,
            lean,
        ),
    ]
}

fn counter() -> Generator {
    let top = prim(
        solid(cuboid_tapered([2.02, TOP_T, 0.74], 0.0, boards(OAK, 0.18))),
        [0.0, TOP_Y, -0.21],
        id_quat(),
    );
    let width = RISER_X[1] - RISER_X[0];
    let mid = (RISER_X[0] + RISER_X[1]) * 0.5;
    let mut goods = vec![
        // The wedge rises toward -Z as built, so it is turned to rise away
        // from the customer. Its goods are the counter's, not its own: they
        // would turn with it.
        prim(
            wedge([width, RISER_H, RISER_D], boards(OAK_DARK, 0.12)),
            [mid, TOP + RISER_H * 0.5, RISER_Z],
            quat_y(PI),
        ),
        // The lip that keeps the crates from sliding off it.
        prim(
            cuboid_tapered([width + 0.02, 0.05, 0.025], 0.0, boards(OAK, 0.05)),
            on_rake(mid, -RISER_D.hypot(RISER_H) * 0.5 - 0.002, 0.02),
            quat_x(-rake()),
        ),
    ];
    let inset = CRATE[0] * 0.5 + 0.01;
    goods.extend(crate_of(RISER_X[0] + inset, &APPLES, 3));
    goods.extend(crate_of(mid, &ORANGES, 5));
    goods.extend(crate_of(RISER_X[1] - inset, &AUBERGINES, 8));
    goods.extend(melons());
    nest(top, goods)
}

// ---- The frame, its roof and what hangs from it.

/// How high the roof's cloth hangs at `x` across the stall, `a` of the way
/// from the ridge (0) to an eave (1).
fn cloth_y(x: f32, a: f32) -> f32 {
    let sag = SAG[0] + SAG[1] * (1.0 - (x / HALF_W).powi(2));
    // Over the ridge pole the cloth is held: little sag there.
    let slack = if a > 0.1 { 1.0 } else { 0.3 };
    RIDGE - a * (RIDGE - EAVE) - sag * 4.0 * a * (1.0 - a) * slack
}

/// One stripe of the roof, centred on `x`: a gore of cloth from eave to eave
/// over the ridge, sagging between them.
fn gore(x: f32, color: [f32; 3]) -> Generator {
    let stations = [-1.0_f32, -0.66, -0.33, -0.04, 0.04, 0.33, 0.66, 1.0].map(|u| {
        // A little wider than the stripe, so neighbours overlap.
        (
            [
                0.0,
                (cloth_y(x, u.abs()) - RIDGE) * GORE_DRAFT,
                u * EAVE_Z * GORE_DRAFT,
            ],
            STRIPE_W * 0.53,
        )
    });
    prim_scaled(
        spine(&stations, 10, 3, cloth(color)),
        [x, RIDGE, 0.0],
        id_quat(),
        [1.0, 1.0 / GORE_DRAFT, 1.0 / GORE_DRAFT],
    )
}

fn stripe(i: usize) -> (f32, [f32; 3]) {
    let color = if i.is_multiple_of(2) {
        STRIPE_RED
    } else {
        STRIPE_CREAM
    };
    (-HALF_W + STRIPE_W * (i as f32 + 0.5), color)
}

/// The scalloped edge of one eave (`side` -1 front, 1 back): the hem, which
/// is what turns in the wind, and a half disc below it in each stripe's
/// colour.
fn valance(side: f32) -> Generator {
    let z = side * (EAVE_Z + 0.004);
    let scallops = (0..STRIPES)
        .map(|i| {
            let (x, color) = stripe(i);
            prim(
                with_cut(
                    cylinder_tapered(STRIPE_W * 0.5, 0.012, 20, 0.0, plain(color, 0.95)),
                    [0.0, 0.5],
                    [0.0, 1.0],
                    0.0,
                ),
                [x, EAVE - 0.040, z],
                quat_x(FRAC_PI_2),
            )
        })
        .collect();
    turning(
        bar(
            [2.0 * HALF_W, 0.05, 0.018],
            [0.0, EAVE - 0.02, z],
            plain(STRIPE_CREAM, 0.95),
        ),
        [1.0, 0.0, 0.0],
        windblown(10.0),
        scallops,
    )
}

/// The vendor's shelf between the back posts: honey, cheese and a loaf.
fn shelf() -> Generator {
    let board = prim(
        solid(cuboid_tapered(
            [2.0 * POST[0] + 0.06, 0.03, 0.20],
            0.0,
            boards(OAK, 0.10),
        )),
        [0.0, SHELF_Y, POST[1] - 0.02],
        id_quat(),
    );
    let top = SHELF_Y + 0.015;
    let z = POST[1] - 0.03;
    let mut goods = Vec::new();
    for i in 0..5 {
        let x = -0.74 + 0.145 * i as f32;
        let jar = [(0.0, 0.0), (0.05, 0.0), (0.052, 0.09), (0.038, 0.125)];
        goods.push(nest(
            prim(
                lathe(&jar, 12, false, plain([0.80, 0.40, 0.04], 0.18)),
                [x, top, z],
                id_quat(),
            ),
            vec![prim(
                cylinder_tapered(0.046, 0.022, 14, 0.0, plain(STRIPE_CREAM, 0.8)),
                [x, top + 0.133, z],
                id_quat(),
            )],
        ));
    }
    goods.push(nest(
        prim(
            cylinder_tapered(0.15, 0.085, 24, 0.0, plain([0.86, 0.60, 0.16], 0.55)),
            [0.30, top + 0.0425, z],
            id_quat(),
        ),
        vec![prim(
            cylinder_tapered(0.125, 0.08, 24, 0.0, plain([0.90, 0.80, 0.52], 0.6)),
            [0.32, top + 0.124, z],
            id_quat(),
        )],
    ));
    goods.push(prim(
        superellipsoid(
            [0.15, 0.075, 0.075],
            1.0,
            0.9,
            plain([0.62, 0.36, 0.14], 0.8),
        ),
        [0.70, top + 0.073, z],
        quat_y(0.15),
    ));
    nest(board, goods)
}

/// A plait of garlic or onions hung from the back beam.
fn plait(x: f32, color: [f32; 3], radius: f32, salt: usize) -> Generator {
    let mut bulbs: Vec<BlobElement> = (0..9)
        .map(|i| {
            let turn = i as f32 * 2.4;
            blob_ellipsoid(
                [
                    0.034 * turn.cos(),
                    -0.06 - 0.04 * i as f32,
                    0.034 * turn.sin(),
                ],
                [radius * (1.0 + 0.08 * jitter(i, salt)); 3],
                0.006,
            )
        })
        .collect();
    bulbs.push(blob_capsule(
        [0.0, 0.02, 0.0],
        0.011,
        0.09,
        id_quat(),
        0.012,
    ));
    prim(
        blob_group(bulbs, 24, plain(color, 0.5)),
        [x, BEAM_Y - 0.07, POST[1] - 0.055],
        id_quat(),
    )
}

/// The hanging scale: a dial on a hook, and a brass pan on three rods. It
/// sways a little.
fn scale() -> Generator {
    let (x, z, y) = (0.62, -POST[1], BEAM_Y - 0.165);
    let facing = quat_x(FRAC_PI_2);
    let mut parts = vec![
        prim(
            cylinder_tapered(0.082, 0.045, 28, 0.0, metal(BRASS, 0.35)),
            [x, y - 0.21, z],
            facing,
        ),
        prim(
            cylinder_tapered(0.068, 0.055, 28, 0.0, plain([0.90, 0.87, 0.78], 0.5)),
            [x, y - 0.21, z],
            facing,
        ),
        prim(
            cuboid_tapered([0.010, 0.055, 0.062], 0.0, plain([0.45, 0.05, 0.04], 0.5)),
            [x + 0.012, y - 0.193, z],
            quat_z(-0.6),
        ),
        prim(
            lathe(
                &[
                    (0.0, 0.0),
                    (0.09, 0.006),
                    (0.135, 0.03),
                    (0.15, 0.055),
                    (0.143, 0.055),
                    (0.128, 0.036),
                    (0.085, 0.014),
                    (0.0, 0.010),
                ],
                18,
                false,
                metal(BRASS, 0.35),
            ),
            [x, y - 0.62, z],
            id_quat(),
        ),
    ];
    for i in 0..3 {
        let a = PI / 6.0 + i as f32 * TAU / 3.0;
        parts.push(strut(
            [x, y - 0.28, z],
            [x + 0.143 * a.cos(), y - 0.568, z + 0.143 * a.sin()],
            0.01,
            6,
            metal(BRASS, 0.35),
        ));
    }
    turning(
        prim(
            cylinder_tapered(0.01, 0.30, 8, 0.0, metal(IRON, 0.5)),
            [x, y, z],
            id_quat(),
        ),
        [1.0, 0.0, 0.0],
        windblown(3.0),
        parts,
    )
}

/// The lantern on the front beam, lit from dusk.
fn lantern() -> Generator {
    let (x, z, y) = (-0.58, -POST[1], BEAM_Y - 0.165);
    let iron = || metal(IRON, 0.45);
    let glass = [(0.045, 0.0), (0.066, 0.035), (0.066, 0.09), (0.045, 0.13)];
    let glass_y = y - 0.285;
    nest(
        prim(
            cylinder_tapered(0.01, 0.24, 8, 0.0, metal(IRON, 0.5)),
            [x, y + 0.03, z],
            id_quat(),
        ),
        vec![
            prim(cone(0.085, 0.07, 12, iron()), [x, y - 0.125, z], id_quat()),
            lit(
                prim(
                    lathe(&glass, 14, true, glow(LANTERN_WARM, 1.6)),
                    [x, glass_y, z],
                    id_quat(),
                ),
                Lamp::Bulb { over: glass_y },
            ),
            prim(torus(0.011, 0.069, iron()), [x, y - 0.222, z], id_quat()),
            prim(
                cylinder_tapered(0.066, 0.03, 12, 0.0, iron()),
                [x, y - 0.297, z],
                id_quat(),
            ),
        ],
    )
}

/// The whole frame, carried by its front left post: posts, beams, gables,
/// the roof over them and what hangs below.
fn frame() -> Generator {
    let [px, pz] = POST;
    let post = |x: f32, z: f32| {
        prim(
            solid(cuboid_tapered(
                [POST_W, BEAM_Y, POST_W],
                0.0,
                turned_boards(OAK, POST_W),
            )),
            [x, BEAM_Y * 0.5, z],
            id_quat(),
        )
    };
    let mut parts = vec![post(px, -pz), post(-px, pz), post(px, pz)];
    for z in [-pz, pz] {
        parts.push(bar(
            [2.0 * HALF_W - 0.10, 0.07, 0.06],
            [0.0, BEAM_Y, z],
            boards(OAK, 0.07),
        ));
    }
    for x in [-px, px] {
        let tie = BEAM_Y - 0.075;
        parts.push(bar(
            [0.06, 0.07, 2.0 * pz + 0.10],
            [x, tie, 0.0],
            boards(OAK, 0.07),
        ));
        // The king post, from the tie into the ridge pole.
        parts.push(bar(
            [0.056, RIDGE - 0.05 - tie, 0.056],
            [x, (RIDGE - 0.05 + tie) * 0.5, 0.0],
            turned_boards(OAK, 0.07),
        ));
        for side in [-1.0, 1.0] {
            parts.push(brace(
                [x, EAVE - 0.045, side * (EAVE_Z - 0.02)],
                [x, RIDGE - 0.055, 0.0],
                0.05,
            ));
        }
        parts.push(brace(
            [x, 1.55, -pz],
            [x - x.signum() * 0.32, BEAM_Y - 0.02, -pz],
            0.042,
        ));
    }
    let knobs = [-1.0, 1.0]
        .map(|side: f32| {
            prim(
                sphere(0.045, 3, metal(BRASS, 0.35)),
                [side * (HALF_W + 0.07), RIDGE - 0.05, 0.0],
                id_quat(),
            )
        })
        .to_vec();
    let mut cover = knobs;
    cover.extend((0..STRIPES).map(|i| {
        let (x, color) = stripe(i);
        gore(x, color)
    }));
    cover.extend([valance(-1.0), valance(1.0)]);
    parts.push(nest(
        bar(
            [2.0 * HALF_W + 0.10, 0.06, 0.06],
            [0.0, RIDGE - 0.05, 0.0],
            boards(OAK, 0.06),
        ),
        cover,
    ));
    parts.extend([
        shelf(),
        plait(-0.42, [0.86, 0.80, 0.72], 0.036, 1),
        plait(0.02, [0.42, 0.10, 0.13], 0.043, 2),
        scale(),
        lantern(),
    ]);
    nest(post(-px, -pz), parts)
}

// ---- On the ground before the counter.

/// A ribbed pumpkin of `radius` and `height` with a crooked stalk.
fn pumpkin(at: [f32; 2], radius: f32, height: f32, color: [f32; 3], turn: f32) -> Generator {
    let ribs = (0..9)
        .map(|i| {
            let a = i as f32 * TAU / 9.0 + turn;
            BlobElement {
                rotation: quat_y(-a),
                ..blob_ellipsoid(
                    [radius * 0.5 * a.cos(), 0.0, radius * 0.5 * a.sin()],
                    [radius * 0.52, height * 0.5, radius * 0.36],
                    radius * 0.05,
                )
            }
        })
        .collect();
    let [x, z] = at;
    let stalk = [
        ([0.0, 0.0, 0.0], 0.022),
        ([0.004, 0.035, 0.0], 0.014),
        ([0.028, 0.065, 0.006], 0.012),
    ];
    nest(
        prim(
            blob_group(ribs, 20, plain(color, 0.55)),
            [x, height * 0.5 - 0.004, z],
            id_quat(),
        ),
        vec![prim(
            spine(&stalk, 7, 2, plain([0.24, 0.27, 0.10], 0.9)),
            [x, height * 0.9, z],
            id_quat(),
        )],
    )
}

/// An open sack of potatoes, slumped forward.
fn sack() -> Generator {
    let (x, z) = (0.38, -0.76);
    let profile = [
        (0.0, 0.0),
        (0.155, 0.0),
        (0.19, 0.05),
        (0.198, 0.14),
        (0.18, 0.24),
        (0.158, 0.285),
        (0.188, 0.30),
        (0.198, 0.325),
        (0.18, 0.345),
        (0.145, 0.325),
        (0.0, 0.315),
    ];
    let mut weave = cloth(BURLAP);
    weave.uv_scale = Fp(6.0);
    let mut bag = lathe(&profile, 18, false, weave);
    if let Some(shape) = bag.torture_mut() {
        shape.bend = Fp3([0.012, 0.0, -0.02]);
    }
    let potatoes = (0..9)
        .map(|i| {
            let a = i as f32 * 2.4;
            let d = 0.105 * (i as f32 / 8.0).sqrt();
            BlobElement {
                rotation: quat_y(PI * jitter(i, 9)),
                ..blob_ellipsoid(
                    [
                        d * a.cos(),
                        0.035 * (1.0 - d / 0.12) + 0.006 * jitter(i, 4),
                        d * a.sin(),
                    ],
                    [0.055, 0.038, 0.042],
                    0.0,
                )
            }
        })
        .collect();
    nest(
        prim(bag, [x, 0.0, z], id_quat()),
        vec![prim(
            blob_group(potatoes, 20, plain([0.58, 0.40, 0.21], 0.9)),
            [x + 0.01, 0.33, z - 0.016],
            id_quat(),
        )],
    )
}

/// One kind of cut flower in the bucket.
struct Bunch {
    petal: [f32; 3],
    edge: [f32; 3],
    throat: [f32; 3],
    eye: [f32; 3],
    petals: u32,
    /// The stems' length, their first lean and how much more each next one
    /// leans, in degrees.
    stem: f32,
    lean: [f32; 2],
    /// Where the first stem points, in degrees about the bucket.
    turn: f32,
    /// A bloom's size, and whether the stems keep their leaves.
    bloom: f32,
    leaves: bool,
}

const PINKS: Bunch = Bunch {
    petal: [0.90, 0.36, 0.55],
    edge: [0.96, 0.62, 0.76],
    throat: [0.62, 0.12, 0.30],
    eye: [0.80, 0.58, 0.12],
    petals: 11,
    stem: 0.27,
    lean: [8.0, 3.4],
    turn: 47.0,
    bloom: 3.6,
    leaves: true,
};
const DAISIES: Bunch = Bunch {
    petal: [0.96, 0.88, 0.60],
    edge: [0.98, 0.95, 0.86],
    throat: [0.95, 0.70, 0.18],
    eye: [0.62, 0.34, 0.06],
    petals: 12,
    stem: 0.33,
    lean: [3.0, 2.6],
    turn: 141.0,
    bloom: 3.2,
    leaves: false,
};
/// Stems in a bunch, each a golden angle round from the last.
const STEMS: u32 = 11;

/// A bunch as an L-system: one straight stem a step, a pair of leaves on it
/// and a flower card at its tip.
fn bunch(kind: &Bunch) -> GeneratorKind {
    let mut materials = HashMap::new();
    materials.insert(0, plain([0.22, 0.36, 0.12], 0.8));
    if kind.leaves {
        materials.insert(
            2,
            SovereignMaterialSettings {
                texture: SovereignTextureConfig::Leaf(SovereignLeafConfig {
                    color_base: Fp3([0.13, 0.30, 0.08]),
                    color_edge: Fp3([0.22, 0.40, 0.12]),
                    ..Default::default()
                }),
                ..plain([0.20, 0.40, 0.13], 0.75)
            },
        );
    }
    materials.insert(
        3,
        SovereignMaterialSettings {
            texture: SovereignTextureConfig::Flower(SovereignFlowerConfig {
                variant_rows: 1,
                variant_cols: 1,
                petal: SovereignPetalConfig {
                    color_base: Fp3(kind.petal),
                    color_edge: Fp3(kind.edge),
                    color_throat: Fp3(kind.throat),
                    width: Fp64(0.36),
                    ..Default::default()
                },
                petal_count: kind.petals,
                center_radius: Fp64(0.22),
                center_color: Fp3(kind.eye),
                ..Default::default()
            }),
            ..plain(kind.petal, 0.6)
        },
    );
    let leaves = if kind.leaves {
        "[,(2)&(38)~(0,2.6,3.6,1)]/(180)[,(2)&(52)~(0,2.4,3.2,1)]"
    } else {
        ""
    };
    let Bunch {
        stem,
        lean: [lean, more],
        turn,
        bloom,
        ..
    } = kind;
    GeneratorKind::LSystem {
        source_code: format!(
            "omega: /({turn})A(0)\n\
             A(n) : n < {STEMS} -> [&({lean}+n*{more})!(0.005)F({stem}-n*0.006){leaves}F(0.05)\
             ,(3)[&(30)f(-0.05)~(0,{bloom}*1.6,{bloom},1)]]/(137.5)A(n+1)"
        ),
        finalization_code: "A(n) : * -> ".to_string(),
        iterations: STEMS + 1,
        seed: 1,
        angle: Fp(30.0),
        step: Fp(1.0),
        width: Fp(0.005),
        elasticity: Fp(0.0),
        tropism: None,
        materials,
        prop_mappings: HashMap::from([(0, PropMeshType::Leaf)]),
        prop_scale: Fp(0.045),
        mesh_resolution: 4,
    }
}

/// A zinc bucket of water with two bunches in it.
fn flower_bucket() -> Generator {
    let (x, z) = (0.80, -0.84);
    let profile = [
        (0.0, 0.0),
        (0.105, 0.0),
        (0.108, 0.012),
        (0.148, 0.27),
        (0.156, 0.278),
        (0.150, 0.286),
        (0.140, 0.27),
        (0.135, 0.22),
        (0.0, 0.22),
    ];
    let stems = |kind: &Bunch| prim(bunch(kind), [x, 0.20, z], id_quat());
    nest(
        prim(
            lathe(&profile, 20, false, metal(ZINC, 0.42)),
            [x, 0.0, z],
            id_quat(),
        ),
        vec![stems(&PINKS), stems(&DAISIES)],
    )
}

fn ground_goods() -> Vec<Generator> {
    vec![
        pumpkin([-0.62, -0.78], 0.19, 0.27, [0.86, 0.33, 0.05], 0.3),
        pumpkin([-0.27, -0.74], 0.135, 0.17, [0.90, 0.52, 0.12], 0.9),
        sack(),
        flower_bucket(),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalogue::items::overhaul::{assert_no_z_fighting, assert_nothing_floats};
    use crate::catalogue::items::util::{
        assert_no_tilted_parents, assert_sanitize_stable, motion_reach, placed, triangle_count,
    };
    use crate::pds::record_size::serialized_record_bytes;

    #[test]
    fn build_round_trips_through_sanitize() {
        assert_sanitize_stable(&build_tree(), "market_stall");
    }

    #[test]
    fn the_stall_stands_whole() {
        let stall = build_tree();
        assert_no_tilted_parents(&stall, "market_stall");
        assert_no_z_fighting(&stall, "market_stall");
        assert_nothing_floats(&stall, "market_stall");
    }

    /// The sagging cloth lies on its ridge pole and clears the beams under
    /// it: at the draft's first beam height the poles came through the
    /// middle stripes.
    #[test]
    fn the_roof_hangs_clear_of_its_beams() {
        let half_thick = STRIPE_W * 0.53 / GORE_DRAFT;
        for i in 0..STRIPES {
            let (x, _) = stripe(i);
            for edge in [-0.03, 0.03] {
                let under = cloth_y(x, (POST[1] + edge) / EAVE_Z) - half_thick;
                assert!(
                    under > BEAM_Y + 0.035,
                    "stripe {i}: cloth at {under}, the beam's top at {}",
                    BEAM_Y + 0.035
                );
            }
        }
    }

    /// Every fruit lies inside its crate's slats, over the straw, and the
    /// heap stands above the crate's rim.
    #[test]
    fn the_heaps_lie_in_their_crates() {
        // Out of the rake from the heap's own middle, as `crate_of` sets it.
        let (rim, straw) = (0.096 + 0.026 - 0.085, 0.046 + 0.0425 - 0.085);
        for (fruit, salt) in [(&APPLES, 3), (&ORANGES, 5), (&AUBERGINES, 8)] {
            let GeneratorKind::BlobGroup { elements, .. } = heap(fruit, salt) else {
                panic!("a heap is a blob group");
            };
            assert_eq!(elements.len(), fruit.rows[0] * fruit.rows[1]);
            let mut top = f32::MIN;
            for e in &elements {
                let ([x, y, z], half) = (e.position.0, e.radii.0);
                assert!(x.abs() + half[0] <= CRATE[0] * CRATE_BORE * 0.5 + 1e-4);
                assert!(z.abs() + half[2] <= CRATE[1] * CRATE_BORE * 0.5 + 1e-4);
                assert!(y - half[1] < straw, "a fruit hangs over the straw");
                top = top.max(y + half[1]);
            }
            assert!(top > rim + 0.03, "the heap's top {top}, the rim {rim}");
        }
    }

    /// The wind moves the scallops and the scale, and nothing of the stall
    /// leaves its footprint as they swing.
    #[test]
    fn it_sways_inside_its_footprint() {
        let stall = build_tree();
        let swaying = placed(&stall)
            .iter()
            .filter(|p| p.node.spin.is_some())
            .count();
        assert_eq!(swaying, 3, "two scalloped edges and the scale");
        let reach = motion_reach(&stall, &[0.0, 1.0, 2.0, 3.0]);
        let clearance = MarketStall.footprint().clearance;
        assert!(reach < clearance, "reaches {reach} of {clearance}");
    }

    /// The richest prop of the kit: what it costs is held here.
    #[test]
    fn its_cost_is_bounded() {
        let stall = build_tree();
        let triangles = triangle_count(&stall);
        assert!(triangles < 32_000, "{triangles} triangles");
        let bytes = serialized_record_bytes(&stall).expect("a stall serialises");
        assert!(bytes < 60 * 1024, "{bytes} bytes");
    }
}
