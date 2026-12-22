//! Parked car - a Modern-City prop. A small rounded two-tone saloon with
//! round lamps, chrome and whitewall wheels, left at the kerb long enough
//! to get a ticket. Nose toward `+X`; the broadside is what reads.
//!
//! **Bodywork is one surface and the skins cut from it** (#972, after lesson
//! 38's "a car is a rolled edge"). The body and the cabin are each one
//! superellipsoid ([`Shell`]); the roof, the pillars, the waistband and the
//! chrome are the SAME superellipsoid a few millimetres larger, cut to a
//! band of height or a slice of its plan ([`Shell::skin`]). A skin lies on
//! its body everywhere, however it curves, with nothing to line up. What is
//! not a skin - a door line, a wiper, a lamp - asks the shell where its
//! surface is ([`Shell::half_width`], [`Shell::half_length`]).
//!
//! Real wheel openings: each wing is half a torus round its wheel, so the
//! arch is round and the tyre stands in it, where the shipped car's drums
//! stood outside a tapered box.

use std::f32::consts::{FRAC_PI_2, PI};

use crate::catalogue::items::util::{
    cuboid_tapered, cylinder_tapered, glow, id_quat, lathe, nest, prim, prim_scaled, quat_x,
    quat_z, solid, sphere, spine, strut, superellipsoid, torus, with_cut,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::{Fp, Fp3, Generator, GeneratorKind, SovereignMaterialSettings};
use crate::seeded_defaults::ThemeArchetype;

use super::TIRE_BLACK;

pub struct ParkedCar;

impl CatalogueEntry for ParkedCar {
    fn slug(&self) -> &'static str {
        "parked_car"
    }
    fn name(&self) -> &'static str {
        "Parked Car"
    }
    fn description(&self) -> &'static str {
        "Small rounded two-tone saloon with chrome trim, a parking ticket under its wiper."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Prop
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::ModernCity]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::CITY_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 1.6,
            min_spawn_dist: 20.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The lower paint, and the cream of the roof, the wheels and the pillars.
const PAINT: [f32; 3] = [0.20, 0.50, 0.52];
const CREAM: [f32; 3] = [0.90, 0.85, 0.72];
const CHROME: [f32; 3] = [0.90, 0.91, 0.92];
/// Glass by day: near black, a little blue.
const PANE: [f32; 3] = [0.09, 0.13, 0.15];
const TRIM: [f32; 3] = [0.07, 0.075, 0.08];

fn finish(color: [f32; 3], roughness: f32, metallic: f32) -> SovereignMaterialSettings {
    SovereignMaterialSettings {
        base_color: Fp3(color),
        roughness: Fp(roughness),
        metallic: Fp(metallic),
        ..Default::default()
    }
}

fn paint(color: [f32; 3]) -> SovereignMaterialSettings {
    finish(color, 0.22, 0.25)
}

fn chrome() -> SovereignMaterialSettings {
    finish(CHROME, 0.16, 0.7)
}

fn matt(color: [f32; 3]) -> SovereignMaterialSettings {
    finish(color, 0.85, 0.0)
}

/// A rolled body: a superellipsoid and where its surface is.
struct Shell {
    half: [f32; 3],
    at: [f32; 3],
    /// Its roundness from sill to crown, and round its plan: 1 is an
    /// ellipse, toward 0 a box.
    rise: f32,
    plan: f32,
}

/// A whole sweep: every height of a [`Shell::skin`], or its whole plan.
const ALL: [f32; 2] = [0.0, 1.0];

const BODY: Shell = Shell {
    half: [1.80, 0.31, 0.72],
    at: [0.0, 0.59, 0.0],
    rise: 0.60,
    plan: 0.42,
};
const CABIN: Shell = Shell {
    half: [0.98, 0.52, 0.62],
    at: [-0.20, 0.92, 0.0],
    rise: 0.70,
    plan: 0.50,
};
const BONNET: Shell = Shell {
    half: [0.80, 0.20, 0.58],
    at: [0.95, 0.80, 0.0],
    rise: 0.80,
    plan: 0.70,
};
const BOOT: Shell = Shell {
    half: [0.66, 0.19, 0.58],
    at: [-1.10, 0.80, 0.0],
    rise: 0.80,
    plan: 0.70,
};

impl Shell {
    /// The shell `grow` larger all round, kept between two heights (shares
    /// from [`Shell::share_at`]) and two turns of its plan, meshed in
    /// `rings` by `segments`.
    fn skin(
        &self,
        grow: f32,
        heights: [f32; 2],
        turns: [f32; 2],
        [rings, segments]: [u32; 2],
        material: SovereignMaterialSettings,
    ) -> Generator {
        let mut kind = superellipsoid(self.half.map(|h| h + grow), self.rise, self.plan, material);
        if let GeneratorKind::Superellipsoid {
            latitudes,
            longitudes,
            ..
        } = &mut kind
        {
            (*latitudes, *longitudes) = (rings, segments);
        }
        prim(with_cut(kind, turns, heights, 0.0), self.at, id_quat())
    }

    /// The share of the shell's profile that lies below height `y`: a
    /// skin's cuts are turns of its latitude, not metres.
    fn share_at(&self, y: f32) -> f32 {
        let k = ((y - self.at[1]) / self.half[1]).clamp(-1.0, 1.0);
        0.5 + k.signum() * k.abs().powf(1.0 / self.rise).asin() / PI
    }

    /// How much the plan has drawn in at height `y`, 1 at the waist.
    fn draw_in(&self, y: f32) -> f32 {
        let k = ((y - self.at[1]) / self.half[1]).abs().min(1.0);
        (1.0 - k.powf(2.0 / self.rise)).powf(self.rise * 0.5)
    }

    /// From the centre plane out to the flank, at `x` along the car and
    /// height `y`.
    fn half_width(&self, x: f32, y: f32) -> f32 {
        let s = self.draw_in(y);
        let k = ((x - self.at[0]) / (self.half[0] * s)).abs().min(1.0);
        self.half[2] * s * (1.0 - k.powf(2.0 / self.plan)).powf(self.plan * 0.5)
    }

    /// From the shell's middle out to its nose or tail, at `z` across the
    /// car and height `y`.
    fn half_length(&self, z: f32, y: f32) -> f32 {
        let s = self.draw_in(y);
        let k = (z / (self.half[2] * s)).abs().min(1.0);
        self.half[0] * s * (1.0 - k.powf(2.0 / self.plan)).powf(self.plan * 0.5)
    }
}

/// The glass's foot and head: the waist's chrome and the roof's edge.
const GLASS_FOOT: f32 = 0.934;
const GLASS_HEAD: f32 = 1.27;

/// Wheels: along the car, their middle's stand-out and their tyre.
const WHEEL_X: f32 = 1.13;
const WHEEL_Z: f32 = 0.67;
const TYRE_R: f32 = 0.30;
const TYRE_W: f32 = 0.18;

const SIDES: [f32; 2] = [1.0, -1.0];

/// A sphere pressed flat along the car: a lamp's lens.
fn lens(radius: f32, flat: f32, at: [f32; 3], material: SovereignMaterialSettings) -> Generator {
    prim_scaled(sphere(radius, 3, material), at, id_quat(), [flat, 1.0, 1.0])
}

/// A small chrome pressing: a handle, an overrider.
fn pressing(half: [f32; 3], at: [f32; 3]) -> Generator {
    prim(superellipsoid(half, 0.8, 0.8, chrome()), at, id_quat())
}

fn build_tree() -> Generator {
    let mut parts = vec![
        BONNET.skin(0.0, ALL, ALL, [14, 32], paint(PAINT)),
        BOOT.skin(0.0, ALL, ALL, [14, 32], paint(PAINT)),
        // The floor between the wheels, seen as a dark sill.
        prim(
            solid(cuboid_tapered([1.55, 0.07, 1.36], 0.0, matt(TRIM))),
            [0.0, 0.30, 0.0],
            id_quat(),
        ),
    ];
    parts.extend(trim());
    parts.push(cabin());
    for side in SIDES {
        parts.extend(flank(side));
        for end in SIDES {
            parts.extend(wheel(end * WHEEL_X, side));
        }
    }
    parts.extend(nose());
    parts.extend(tail());
    for end in SIDES {
        parts.push(bumper(end));
    }
    let mut body = BODY.skin(0.0, ALL, ALL, [24, 48], paint(PAINT));
    body.kind = solid(body.kind);
    nest(body, parts)
}

/// The glasshouse, with the roof, its pillars and the waist as skins of it,
/// the wipers and the ticket.
fn cabin() -> Generator {
    let foot = CABIN.share_at(GLASS_FOOT);
    let head = CABIN.share_at(GLASS_HEAD);
    let mut roof = CABIN.skin(0.014, [head, 1.0], ALL, [12, 48], paint(CREAM));
    roof.kind = solid(roof.kind);
    let mut parts = vec![
        roof,
        // Paint below the glass, and a chrome line between them.
        CABIN.skin(
            0.008,
            [0.44, CABIN.share_at(0.93)],
            ALL,
            [4, 48],
            paint(PAINT),
        ),
        CABIN.skin(
            0.011,
            [CABIN.share_at(0.924), CABIN.share_at(0.945)],
            ALL,
            [4, 48],
            chrome(),
        ),
    ];
    // Windscreen, door and rear pillars, as turns of the plan from the nose
    // round the +Z flank, and mirrored.
    for [from, to] in [[0.095, 0.120], [0.262, 0.276], [0.378, 0.412]] {
        for turns in [[from, to], [1.0 - to, 1.0 - from]] {
            parts.push(CABIN.skin(0.012, [foot, head + 0.01], turns, [8, 4], paint(CREAM)));
        }
    }
    // A point on the windscreen, `out` metres off the glass.
    let screen = |y: f32, z: f32, out: f32| [CABIN.at[0] + CABIN.half_length(z, y) + out, y, z];
    for [low, high] in [[-0.10, 0.17], [-0.40, -0.13]] {
        parts.push(strut(
            screen(0.985, low, 0.012),
            screen(1.09, high, 0.014),
            0.01,
            5,
            finish(TRIM, 0.6, 0.0),
        ));
    }
    // The ticket under the driver's wiper, lying on the raked glass.
    let (z, foot, head) = (-0.24, screen(1.0, -0.24, 0.0), screen(1.13, -0.24, 0.0));
    parts.push(prim(
        cuboid_tapered(
            [0.01, 0.15, 0.10],
            0.0,
            finish([0.95, 0.90, 0.55], 0.9, 0.0),
        ),
        [(foot[0] + head[0]) * 0.5 + 0.008, 1.065, z],
        quat_z((foot[0] - head[0]).atan2(head[1] - foot[1])),
    ));
    let mut glass = CABIN.skin(0.0, [0.45, 1.0], ALL, [24, 48], finish(PANE, 0.06, 0.35));
    glass.kind = solid(glass.kind);
    nest(glass, parts)
}

/// The chrome line round the body, and the one down the bonnet.
fn trim() -> Vec<Generator> {
    let waist = BODY.share_at(0.66);
    let crest = |x: f32| {
        let k = ((x - BONNET.at[0]) / BONNET.half[0]).abs();
        let rise = (1.0 - k.powf(2.0 / BONNET.rise)).powf(BONNET.rise * 0.5);
        BONNET.at[1] + BONNET.half[1] * rise
    };
    let line =
        [0.72, 0.95, 1.18, 1.40, 1.58, 1.68].map(|x| ([x - 1.2, crest(x) - 0.96, 0.0], 0.01));
    vec![
        BODY.skin(0.007, [waist, waist + 0.01], ALL, [4, 64], chrome()),
        prim(spine(&line, 6, 3, chrome()), [1.2, 0.963, 0.0], id_quat()),
    ]
}

/// One flank (`side` 1 for +Z): the door's two shut lines, its handle and
/// its mirror.
fn flank(side: f32) -> Vec<Generator> {
    let mut parts = Vec::new();
    for x in [0.54, -0.60] {
        let mid = BODY.half_width(x, 0.6);
        // A thread mostly sunk in the paint, following the flank's curve.
        let line = [0.36_f32, 0.44, 0.60, 0.74, 0.82, 0.87].map(|y| {
            let out = BODY.half_width(x, y) - mid - 0.005;
            ([0.0, y - 0.6, side * out], 0.01)
        });
        parts.push(prim(
            spine(&line, 6, 2, matt(TRIM)),
            [x, 0.6, side * mid],
            id_quat(),
        ));
    }
    parts.push(pressing(
        [0.065, 0.014, 0.014],
        [-0.42, 0.77, side * (BODY.half_width(-0.42, 0.77) + 0.012)],
    ));
    let z = BODY.half_width(0.42, 0.86);
    parts.push(strut(
        [0.46, 0.86, side * (z - 0.01)],
        [0.50, 0.99, side * (z + 0.09)],
        0.01,
        6,
        chrome(),
    ));
    parts.push(lens(0.055, 0.5, [0.50, 1.0, side * (z + 0.09)], chrome()));
    parts
}

/// A wheel in its arch: the wing over it, the dark of the well, the tyre,
/// and its whitewall rim and hub cap facing out.
fn wheel(x: f32, side: f32) -> Vec<Generator> {
    let out = quat_x(side * FRAC_PI_2);
    let (r, w) = (TYRE_R, TYRE_W * 0.5);
    let tyre = [
        (0.0, -w),
        (0.21, -w),
        (r - 0.025, -w + 0.01),
        (r, -w * 0.5),
        (r, w * 0.5),
        (r - 0.025, w - 0.01),
        (0.21, w),
        (0.0, w),
    ];
    let rim = [
        (0.0, 0.0),
        (0.20, 0.0),
        (0.20, 0.018),
        (0.18, 0.022),
        (0.15, 0.006),
        (0.0, 0.006),
    ];
    let cap = [
        (0.0, 0.0),
        (0.115, 0.0),
        (0.112, 0.016),
        (0.09, 0.032),
        (0.05, 0.043),
        (0.0, 0.046),
    ];
    let mut arch = torus(0.075, 0.385, paint(PAINT));
    if let GeneratorKind::Torus {
        minor_resolution, ..
    } = &mut arch
    {
        *minor_resolution = 12;
    }
    vec![
        prim_scaled(
            with_cut(arch, [0.5, 1.0], ALL, 0.0),
            [x, r, side * 0.66],
            quat_x(FRAC_PI_2),
            [1.0, 1.7, 1.0],
        ),
        prim(
            cylinder_tapered(0.32, 0.10, 28, 0.0, matt([0.03; 3])),
            [x, r + 0.05, side * 0.665],
            quat_x(FRAC_PI_2),
        ),
        prim(
            solid(lathe(&tyre, 28, false, matt(TIRE_BLACK))),
            [x, r, side * WHEEL_Z],
            out,
        ),
        prim(
            lathe(&rim, 28, false, paint(CREAM)),
            [x, r, side * (WHEEL_Z + w - 0.002)],
            out,
        ),
        prim(
            lathe(&cap, 18, false, chrome()),
            [x, r, side * (WHEEL_Z + w + 0.002)],
            out,
        ),
    ]
}

/// The face: lamps in their pods, amber lamps below them and the grille.
fn nose() -> Vec<Generator> {
    let mut parts = Vec::new();
    let lamp_x = 1.80;
    for side in SIDES {
        let z = side * 0.50;
        parts.push(prim(
            superellipsoid([0.42, 0.135, 0.135], 0.9, 1.0, paint(PAINT)),
            [lamp_x - 0.465, 0.70, z],
            id_quat(),
        ));
        parts.push(prim(
            cylinder_tapered(0.122, 0.05, 24, 0.0, chrome()),
            [lamp_x - 0.055, 0.70, z],
            quat_z(FRAC_PI_2),
        ));
        parts.push(lens(
            0.106,
            0.45,
            [lamp_x - 0.035, 0.70, z],
            glow([1.0, 0.93, 0.74], 0.7),
        ));
        parts.push(prim(
            sphere(0.032, 2, glow([1.0, 0.45, 0.05], 0.5)),
            [BODY.half_length(0.56, 0.53) + 0.004, 0.53, side * 0.56],
            id_quat(),
        ));
    }
    let x = BODY.half_length(0.0, 0.60);
    let oval = |half: [f32; 3], out: f32, m| {
        prim(
            superellipsoid(half, 0.6, 0.6, m),
            [x + out, 0.61, 0.0],
            id_quat(),
        )
    };
    parts.push(oval([0.03, 0.085, 0.27], -0.004, chrome()));
    parts.push(oval([0.03, 0.065, 0.25], 0.004, matt([0.03; 3])));
    for y in [0.585, 0.612, 0.639] {
        parts.push(prim(
            cuboid_tapered([0.012, 0.010, 0.46], 0.0, chrome()),
            [x + 0.030, y, 0.0],
            id_quat(),
        ));
    }
    parts
}

/// The back: round tail lamps in chrome cups, the boot's handle and the
/// tail pipe out of the underside.
fn tail() -> Vec<Generator> {
    let mut parts = Vec::new();
    let x = -BODY.half_length(0.50, 0.70);
    for side in SIDES {
        let z = side * 0.50;
        parts.push(prim(
            cylinder_tapered(0.075, 0.03, 20, 0.0, chrome()),
            [x - 0.002, 0.70, z],
            quat_z(FRAC_PI_2),
        ));
        parts.push(lens(
            0.06,
            0.6,
            [x - 0.012, 0.70, z],
            glow([0.85, 0.05, 0.03], 0.6),
        ));
    }
    parts.push(pressing(
        [0.016, 0.016, 0.07],
        [BOOT.at[0] - BOOT.half_length(0.0, 0.83) - 0.004, 0.83, 0.0],
    ));
    parts.push(prim(
        cylinder_tapered(0.024, 0.53, 10, 0.0, chrome()),
        [-1.565, 0.315, 0.38],
        quat_z(FRAC_PI_2),
    ));
    parts
}

/// A bumper (`end` 1 at the nose) swept round from arch to arch, with its
/// overriders and its number plate.
fn bumper(end: f32) -> Generator {
    let y = 0.40;
    let bar = [
        (1.53, -0.62, 0.034),
        (1.76, -0.63, 0.040),
        (1.88, -0.30, 0.046),
        (1.895, 0.0, 0.046),
        (1.88, 0.30, 0.046),
        (1.76, 0.63, 0.040),
        (1.53, 0.62, 0.034),
    ]
    .map(|(x, z, r)| ([end * x, 0.0, z], r));
    let mut parts: Vec<Generator> = SIDES
        .iter()
        .map(|side| pressing([0.045, 0.085, 0.035], [end * 1.90, y + 0.02, side * 0.34]))
        .collect();
    parts.push(prim(
        cuboid_tapered(
            [0.012, 0.10, 0.36],
            0.0,
            finish([0.88, 0.87, 0.80], 0.6, 0.0),
        ),
        [end * 1.945, y, 0.0],
        id_quat(),
    ));
    nest(
        prim(spine(&bar, 10, 4, chrome()), [0.0, y, 0.0], id_quat()),
        parts,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalogue::items::overhaul::{assert_no_z_fighting, assert_nothing_floats};
    use crate::catalogue::items::util::{
        assert_no_tilted_parents, assert_sanitize_stable, placed, triangle_count,
    };

    #[test]
    fn build_round_trips_through_sanitize() {
        assert_sanitize_stable(&build_tree(), "parked_car");
    }

    #[test]
    fn the_car_stands_whole() {
        let car = build_tree();
        assert_no_tilted_parents(&car, "parked_car");
        assert_no_z_fighting(&car, "parked_car");
        assert_nothing_floats(&car, "parked_car");
    }

    /// What the skins and the fittings rely on: a point the shell gives as
    /// its surface satisfies the superellipsoid's own equation, and a cut at
    /// a height is that height.
    #[test]
    fn a_shell_knows_its_own_surface() {
        for shell in [&BODY, &CABIN, &BONNET, &BOOT] {
            let on = |x: f32, y: f32, z: f32| {
                let k = |v: f32, h: f32, e: f32| (v / h).abs().powf(2.0 / e);
                let plan = k(x, shell.half[0], shell.plan) + k(z, shell.half[2], shell.plan);
                plan.powf(shell.plan / shell.rise) + k(y, shell.half[1], shell.rise)
            };
            for lift in [-0.6, 0.0, 0.7] {
                let y = lift * shell.half[1];
                let x = 0.5 * shell.half[0];
                let z = shell.half_width(shell.at[0] + x, shell.at[1] + y);
                assert!(
                    (on(x, y, z) - 1.0).abs() < 1e-3,
                    "flank off by {}",
                    on(x, y, z)
                );
                let z = 0.4 * shell.half[2];
                let x = shell.half_length(z, shell.at[1] + y);
                assert!(
                    (on(x, y, z) - 1.0).abs() < 1e-3,
                    "end off by {}",
                    on(x, y, z)
                );
                let turn = (shell.share_at(shell.at[1] + y) - 0.5) * PI;
                let back = turn.sin().abs().powf(shell.rise) * turn.signum();
                assert!(
                    (back - lift).abs() < 1e-3,
                    "a cut at {lift} lands at {back}"
                );
            }
        }
    }

    /// Four tyres stand on the ground, each inside its own arch, and nothing
    /// reaches lower.
    #[test]
    fn the_tyres_stand_on_the_ground_under_their_arches() {
        let car = build_tree();
        let nodes = placed(&car);
        let tyres: Vec<_> = nodes
            .iter()
            .filter(|p| match &p.node.kind {
                GeneratorKind::Lathe { points, .. } => points.iter().any(|q| q.radius.0 == TYRE_R),
                _ => false,
            })
            .collect();
        assert_eq!(tyres.len(), 4);
        let lowest = nodes
            .iter()
            .filter_map(|p| p.drawn.as_ref())
            .map(|b| b.min.y)
            .fold(f32::MAX, f32::min);
        assert!(lowest > -1e-3, "a part reaches {lowest} under the ground");
        for tyre in tyres {
            let hub = tyre.world.translation;
            assert!((hub.y - TYRE_R).abs() < 1e-4, "a tyre at {}", hub.y);
            let arch = nodes
                .iter()
                .filter(|p| matches!(p.node.kind, GeneratorKind::Torus { .. }))
                .find(|p| p.world.translation.distance(hub) < 0.05)
                .expect("an arch over every tyre");
            let GeneratorKind::Torus {
                minor_radius,
                major_radius,
                ..
            } = &arch.node.kind
            else {
                unreachable!()
            };
            assert!(
                major_radius.0 - minor_radius.0 > TYRE_R,
                "the arch bites the tyre"
            );
        }
    }

    #[test]
    fn its_cost_is_bounded() {
        let triangles = triangle_count(&build_tree());
        assert!(triangles < 27_000, "{triangles} triangles");
    }
}
