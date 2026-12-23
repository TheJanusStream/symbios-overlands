//! Gantry crane - an Industrial-Park yard crane (#1943), one of the three
//! showpieces of a part's slide and swell (#1940): a rail-mounted gantry
//! that travels its rails while its trolley crosses the bridge and its hook
//! rises and falls, so the load it carries traces a slow path through
//! three dimensions. Not the quayside container crane
//! (`container_crane_quay`): no boom over the water, no A-frame - a
//! double-girder bridge on four tubular legs, its trolley riding on top.
//!
//! What stands still, and is solid: the yard's apron (the footing), two
//! long rails on sleepers along Z and a buffer at each of their ends.
//!
//! What moves, every client moving it for itself, so none of it has a
//! collider:
//!
//! - **The gantry** - two girders across the span, joined at their ends,
//!   on four legs standing on two sills with a bogie wheel at each end -
//!   swings [`GANTRY_TRAVEL`] metres either way along the rails, once every
//!   [`GANTRY_PERIOD`] seconds. Its wheels roll with that travel, by a roll
//!   term of their own radius (a roll reads the part's motion, slide and
//!   all). The operator's cab and two amber beacons ride with it.
//! - **The trolley** on the girders swings [`TROLLEY_TRAVEL`] metres either
//!   way across the span, once every [`TROLLEY_PERIOD`] seconds, its work
//!   light hanging under it and shining down.
//! - **The hoist**: from a hidden reel node inside the trolley, whose
//!   origin is where the cables leave it, two cables hang [`CABLE`] metres
//!   to the hook block. The reel swells along its own +Y alone (weights
//!   `[0, 1, 0]`), so the cables stretch downward from the trolley. Beside
//!   the reel the hook block - its hook, spreader and load below it -
//!   swings [`HOOK_DROP`] metres either side of its rest along -Y. The
//!   swell and the swing share their period ([`HOOK_PERIOD`]) and phase,
//!   and the swell's amount is the drop over the cable's length, so the
//!   cables' lower ends and the block's top stay joined every frame: with
//!   `w` the swing's share of its reach at a moment, the cables end
//!   `CABLE x (1 + SWELL x w)` below the reel and the block's top stands
//!   `CABLE + HOOK_DROP x w` below it - the same, since `CABLE x SWELL` is
//!   `HOOK_DROP`. At Settings > Effects Reduced both are calmed alike, so
//!   they stay joined there too.
//!
//! The three periods (30, 17 and 13 seconds) share no factor, so the load's
//! path comes round again only after 6630 seconds - nearly two hours.
//!
//! Built in the yard's ground frame by [`assemble`] and [`nest`]; every part
//! that carries others stands axis-aligned, and the wheels' webs, authored
//! in their turned wheels' own frames, are the only exception.

use std::f32::consts::FRAC_PI_2;

use crate::catalogue::items::fx::light::{Lamp, lit};
use crate::catalogue::items::util::{
    assemble, bind, boss, cuboid_tapered, cushion, cut_round, firm, footing, id_quat, nest, plus,
    prim, quat_x, quat_y, quat_z, slab, sphere, thrown,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::{Fp, Fp3, Generator, Slide, SlideTerm, Spin, SpinTerm, Swell, SwellTerm};
use crate::seeded_defaults::ThemeArchetype;

use super::coats::{BLUE, Coat, RED};
use super::fittings::{Picture, bars, collar, hazard, ladder, plate, rail, rod};
use super::lorry::rotor;
use super::shipping_containers::container;

/// The apron's top - the footing's reveal over the ground.
pub(super) const APRON_TOP: f32 = 0.15;
/// The rails: half the span between them, half their length, their top.
pub(super) const RAIL_X: f32 = 7.0;
pub(super) const RAIL_HALF: f32 = 6.2;
const RAIL_TOP: f32 = 0.43;
/// The bogie wheels: radius, and how far along the sill from its middle.
pub(super) const WHEEL_R: f32 = 0.32;
const WHEEL_Z: f32 = 1.2;
/// The wheels' axles, a centimetre into the rail's top.
const WHEEL_Y: f32 = RAIL_TOP + WHEEL_R - 0.01;
/// The girders' underside and top, and how far each stands off the middle.
const GIRDER_BOTTOM: f32 = 8.0;
const GIRDER_TOP: f32 = 9.0;
const GIRDER_Z: f32 = 0.9;
/// A leg's radius, where it stands on its sill and how far out along Z.
pub(super) const LEG_R: f32 = 0.24;
const LEG_FOOT_Y: f32 = 1.5;
const LEG_FOOT_Z: f32 = 1.45;
/// How far the gantry travels either way along the rails (m), and how long
/// a there and back takes (s).
pub(super) const GANTRY_TRAVEL: f32 = 3.0;
pub(super) const GANTRY_PERIOD: f32 = 30.0;
/// How far the trolley crosses either way (m), and its period (s).
pub(super) const TROLLEY_TRAVEL: f32 = 4.0;
pub(super) const TROLLEY_PERIOD: f32 = 17.0;
/// The hoist: where the cables leave the trolley (the reel's origin), how
/// long they hang at rest, how far the hook rides either side of its rest,
/// and its period - the swell's as well.
pub(super) const REEL_Y: f32 = 9.2;
pub(super) const CABLE: f32 = 4.0;
pub(super) const HOOK_DROP: f32 = 2.0;
pub(super) const HOOK_PERIOD: f32 = 13.0;
/// The swell's amount: the hook's drop over the cable's length, so the
/// cables' lower ends ride with the block's top.
pub(super) const SWELL: f32 = HOOK_DROP / CABLE;
/// The hook block's top at rest, where the cables end.
pub(super) const HOOK_TOP: f32 = REEL_Y - CABLE;
/// The hook block's height, and how far apart the two cables hang.
pub(super) const BLOCK_H: f32 = 0.5;
pub(super) const CABLE_X: f32 = 0.12;
/// Spacing circle round the yard: the apron's far corners.
pub(super) const CLEARANCE: f32 = 10.5;
const APRON: [f32; 2] = [15.4, 13.4];

pub struct GantryCrane;

impl CatalogueEntry for GantryCrane {
    fn slug(&self) -> &'static str {
        "gantry_crane"
    }
    fn name(&self) -> &'static str {
        "Gantry crane"
    }
    fn description(&self) -> &'static str {
        "A yellow gantry that travels its rails, its trolley crossing with a polished turbine rotor on the hook."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::IndustrialPark]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::INDUSTRIAL_BAND
    }
    /// Placed from the Catalogue alone (#1940): a showpiece of motion, it
    /// changes no seeded world.
    fn seeds_worlds(&self) -> bool {
        false
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: CLEARANCE,
            min_spawn_dist: 24.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

fn swing(amplitude: f32, period: f32) -> SlideTerm {
    SlideTerm::Swing {
        amplitude: Fp(amplitude),
        period: Fp(period),
        phase: Fp::ZERO,
    }
}

/// One bogie wheel at `at`, its axle across the rails, rolling with the
/// gantry's travel; a red spoke across it, in the wheel's own frame (its own
/// +Y the axle), so the roll reads.
fn wheel(at: [f32; 3]) -> Generator {
    let rim = [(0.0, -0.08), (WHEEL_R, -0.08), (WHEEL_R, 0.08), (0.0, 0.08)];
    let mut wheel = prim(
        cut_round(&rim, 20, [0.0; 3], Coat::Steel).kind,
        at,
        quat_z(FRAC_PI_2),
    );
    wheel.spin = Some(Spin::about(
        [0.0, 1.0, 0.0],
        SpinTerm::Roll {
            radius: Fp(WHEEL_R),
        },
    ));
    wheel
        .children
        .push(slab([WHEEL_R * 1.7, 0.18, 0.09], [0.0; 3], Coat::Red));
    wheel
}

/// An amber beacon on the girder's top at `x`: its base and its lens, the
/// lens a light that breathes.
fn beacon(x: f32) -> Vec<Generator> {
    vec![
        collar(
            [x, GIRDER_TOP + 0.09, -GIRDER_Z],
            [0.0, 1.0, 0.0],
            [0.13, 0.12],
            Coat::Steel,
        ),
        lit(
            boss(
                [0.11, 0.15, 0.11],
                [8, 12],
                [x, GIRDER_TOP + 0.24, -GIRDER_Z],
                Coat::Lamp,
            ),
            Lamp::Beacon { over: 1.5 },
        ),
    ]
}

/// The hook block, swinging along -Y, and what hangs from it: a hook, two
/// slings, a spreader, and a turbine's rotor, polished, on its way to the
/// machine hall.
fn hook_block() -> Generator {
    let mut block = prim(
        cuboid_tapered([0.5, BLOCK_H, 0.32], 0.0, Coat::Red.into()),
        [0.0, HOOK_TOP - BLOCK_H * 0.5, 0.0],
        id_quat(),
    );
    block.slide = Some(Slide::along(
        [0.0, -1.0, 0.0],
        swing(HOOK_DROP, HOOK_PERIOD),
    ));
    let below = HOOK_TOP - BLOCK_H;
    let bar = below - 0.72;
    // The rotor's axis; its widest wheel hangs down to where the load may.
    let shaft = 3.46;
    let mut parts = vec![
        slab([0.52, 0.10, 0.34], [0.0, HOOK_TOP - 0.26, 0.0], Coat::White),
        collar(
            [0.0, HOOK_TOP - 0.25, 0.0],
            [0.0, 0.0, 1.0],
            [0.17, 0.40],
            Coat::Steel,
        ),
        rod(
            [0.0, below + 0.04, 0.0],
            [0.0, below - 0.22, 0.0],
            0.06,
            Coat::Steel,
        ),
        slab([0.20, 0.30, 0.12], [0.0, below - 0.32, 0.0], Coat::Yellow),
        rod(
            [0.0, below - 0.42, 0.0],
            [-1.05, bar + 0.05, 0.0],
            0.025,
            Coat::Steel,
        ),
        rod(
            [0.0, below - 0.42, 0.0],
            [1.05, bar + 0.05, 0.0],
            0.025,
            Coat::Steel,
        ),
        slab([2.5, 0.16, 0.16], [0.0, bar, 0.0], Coat::Yellow),
    ];
    for x in [-1.12, 1.12] {
        parts.push(slab(
            [0.14, bar - shaft + 0.06, 0.05],
            [x, (bar + shaft) / 2.0, 0.0],
            Coat::White,
        ));
        parts.push(collar(
            [x, shaft, 0.0],
            [1.0, 0.0, 0.0],
            [0.20, 0.16],
            Coat::White,
        ));
    }
    // The shaft and the last wheel are the load's longest and lowest: parts of
    // their own, so that the load can be measured.
    let mut own = vec![rod(
        [-1.52, shaft, 0.0],
        [1.52, shaft, 0.0],
        0.14,
        Coat::Bright,
    )];
    for i in 0..6 {
        let t = i as f32 / 5.0;
        let coat = if i % 2 == 0 {
            Coat::Copper
        } else {
            Coat::Bright
        };
        let at = [-0.82 + 1.64 * t, shaft, 0.0];
        let wheel = collar(at, [1.0, 0.0, 0.0], [0.36 + 0.32 * t, 0.20], coat);
        if i < 5 { &mut parts } else { &mut own }.push(wheel);
    }
    own.extend(bind(parts));
    nest(block, own)
}

/// The trolley: its frame on the girders, its hoist house, the reel and its
/// cables, the hook block and the work light under it.
fn trolley() -> Generator {
    let frame_bottom = GIRDER_TOP - 0.02;
    let frame_top = frame_bottom + 0.45;
    let mut frame = prim(
        cuboid_tapered([2.0, 0.45, 2.5], 0.0, Coat::Red.into()),
        [0.0, (frame_bottom + frame_top) * 0.5, 0.0],
        id_quat(),
    );
    frame.slide = Some(Slide::along(
        [1.0, 0.0, 0.0],
        swing(TROLLEY_TRAVEL, TROLLEY_PERIOD),
    ));

    // The reel: hidden in the frame, its origin where the cables leave it,
    // swelling along +Y alone so the cables stretch down from it.
    let mut reel = prim(
        sphere(0.03, 2, Coat::Steel.into()),
        [0.0, REEL_Y, 0.0],
        id_quat(),
    );
    reel.swell = Some(Swell {
        weights: Fp3([0.0, 1.0, 0.0]),
        keep_volume: false,
        terms: vec![SwellTerm::Swing {
            amount: Fp(SWELL),
            period: Fp(HOOK_PERIOD),
            phase: Fp::ZERO,
        }],
    });
    let cable = |x: f32| {
        prim(
            crate::catalogue::items::util::cylinder_tapered(
                0.028,
                CABLE,
                6,
                0.0,
                Coat::Steel.into(),
            ),
            [x, REEL_Y - CABLE * 0.5, 0.0],
            id_quat(),
        )
    };
    let reel = nest(reel, vec![cable(-CABLE_X), cable(CABLE_X)]);

    // The work light, on a rod hung under the frame beside the cables, below
    // the girders so it is seen and its pool is clear of them.
    let lens_y = GIRDER_BOTTOM - 0.15;
    let at = [0.6, lens_y, 0.0];
    let lens = lit(
        slab([0.2, 0.10, 0.2], at, Coat::Lamp),
        Lamp::Flood {
            over: lens_y,
            aim: [0.0, -1.0, 0.0],
        },
    );
    // The hood ends over the lens's lower half: its bell is closed below, so
    // what stood inside it would not be seen.
    let hood = [
        (0.26, 0.01),
        (0.28, 0.05),
        (0.12, 0.20),
        (0.05, 0.26),
        (0.0, 0.26),
    ];
    // The hoist's house, white, with a round roof, its drum and its picture.
    let house = frame_top - 0.01;
    let mut parts = vec![
        slab([1.6, 0.9, 1.8], [0.0, house + 0.45, 0.0], Coat::White),
        cushion(
            [0.95, 0.24, 1.02],
            [0.45, 0.45],
            [6, 20],
            [0.0, house + 0.92, 0.0],
            Coat::Steel,
        ),
        slab([1.63, 0.10, 1.83], [0.0, house + 0.18, 0.0], Coat::Blue),
        collar(
            [0.0, house + 1.18, 0.35],
            [0.0, 1.0, 0.0],
            [0.16, 0.16],
            Coat::Red,
        ),
        rod(
            plus(at, [0.0, 0.2, 0.0]),
            [0.6, frame_bottom + 0.1, 0.0],
            0.03,
            Coat::Steel,
        ),
        thrown(&hood, 14, at, Coat::Green),
    ];
    for x in [-0.86, 0.86] {
        let end = [x, frame_bottom + 0.24, 0.0];
        parts.push(collar(end, [1.0, 0.0, 0.0], [0.30, 0.36], Coat::Bright));
    }
    parts.extend(plate(
        Picture::Gear,
        0.34,
        [0.0, house + 0.52, -0.90],
        id_quat(),
    ));
    parts.extend(plate(
        Picture::Gear,
        0.34,
        [0.0, house + 0.52, 0.90],
        quat_y(2.0 * FRAC_PI_2),
    ));
    let mut parts = bind(parts);
    parts.extend([reel, hook_block(), lens]);
    nest(frame, parts)
}

/// The gantry: two girders joined at their ends, four legs on two sills, a
/// bogie wheel at each sill's end, the cab, the beacons and the trolley - the
/// near girder its root, carrying its travel.
fn gantry() -> Generator {
    let long = 2.0 * RAIL_X + 1.0;
    let middle = (GIRDER_TOP + GIRDER_BOTTOM) * 0.5;
    let girder = |z: f32| {
        prim(
            cuboid_tapered(
                [long, GIRDER_TOP - GIRDER_BOTTOM, 0.5],
                0.0,
                Coat::Yellow.into(),
            ),
            [0.0, middle, z],
            id_quat(),
        )
    };
    let mut near = girder(-GIRDER_Z);
    near.slide = Some(Slide::along(
        [0.0, 0.0, 1.0],
        swing(GANTRY_TRAVEL, GANTRY_PERIOD),
    ));
    let mut parts = vec![girder(GIRDER_Z)];
    let mut whole = Vec::new();
    let sill_bottom = WHEEL_Y + WHEEL_R - 0.02;
    for side in [-1.0f32, 1.0] {
        let x = side * RAIL_X;
        // The end tie across the girders' ends, inside their outer faces, and
        // a round white cap on each girder's end.
        parts.push(slab(
            [0.6, 0.6, 2.0 * GIRDER_Z + 0.4],
            [x, middle, 0.0],
            Coat::Yellow,
        ));
        for z in [-GIRDER_Z, GIRDER_Z] {
            let end = side * long / 2.0;
            parts.push(slab([0.10, 1.06, 0.56], [end, middle, z], Coat::White));
            // The rail the trolley runs on, and a line of white along the web.
            if side > 0.0 {
                let out = z + z.signum() * 0.25;
                parts.push(slab(
                    [long - 1.6, 0.14, 0.03],
                    [0.0, middle + 0.22, out],
                    Coat::White,
                ));
                parts.push(slab(
                    [long - 0.6, 0.06, 0.12],
                    [0.0, GIRDER_TOP + 0.01, z],
                    Coat::Steel,
                ));
            }
        }
        // The sill between its striped bumpers, the two legs on it and a tie
        // between them halfway up.
        let sill = 2.0 * (LEG_FOOT_Z + 0.25);
        parts.push(slab(
            [0.5, 0.5, sill],
            [x, sill_bottom + 0.25, 0.0],
            Coat::Yellow,
        ));
        for z in [-1.0f32, 1.0] {
            let foot = [x, LEG_FOOT_Y, z * LEG_FOOT_Z];
            let head = [x, GIRDER_BOTTOM + 0.05, z * GIRDER_Z];
            parts.push(rod(foot, head, LEG_R, Coat::Yellow));
            for (t, high) in [(0.10, 0.34), (0.17, 0.34)] {
                let at = std::array::from_fn(|k| foot[k] + (head[k] - foot[k]) * t);
                let along = std::array::from_fn(|k| head[k] - foot[k]);
                let coat = if t < 0.15 { Coat::White } else { Coat::Red };
                parts.push(collar(at, along, [LEG_R + 0.012, high], coat));
            }
            parts.push(slab(
                [0.46, 0.40, 0.14],
                [x, sill_bottom + 0.25, z * (sill / 2.0 + 0.05)],
                Coat::Red,
            ));
            whole.push(wheel([x, WHEEL_Y, z * WHEEL_Z]));
        }
        for tie_y in [3.4, 5.9] {
            let tie_z = LEG_FOOT_Z
                - (LEG_FOOT_Z - GIRDER_Z) * (tie_y - LEG_FOOT_Y)
                    / (GIRDER_BOTTOM + 0.05 - LEG_FOOT_Y);
            parts.push(rod(
                [x, tie_y, -tie_z],
                [x, tie_y, tie_z],
                0.10,
                Coat::Yellow,
            ));
        }
        parts.push(rod([x, 3.4, -1.30], [x, 5.9, 1.08], 0.06, Coat::Yellow));
        whole.extend(beacon(side * 6.95));
    }
    // The way up, and along the girder to the hoist.
    parts.extend(ladder(
        [-7.0, 1.6, -1.72],
        [-7.0, 8.95, -1.26],
        [1.0, 0.0, 0.0],
        Coat::White,
    ));
    let walk = GIRDER_TOP + 0.02;
    parts.extend(rail(
        &[[-7.3, walk, GIRDER_Z + 0.36], [7.3, walk, GIRDER_Z + 0.36]],
        Coat::White,
    ));
    parts.push(slab(
        [14.8, 0.06, 0.55],
        [0.0, walk - 0.03, GIRDER_Z + 0.22],
        Coat::Steel,
    ));
    // The driver's cab under the near girder by the right-hand legs, round at
    // the front, green glass to all sides.
    let cab = [5.9, GIRDER_BOTTOM - 0.80, -1.35];
    parts.push(cushion(
        [0.66, 0.80, 0.78],
        [0.35, 0.45],
        [10, 24],
        cab,
        Coat::White,
    ));
    parts.push(cushion(
        [0.685, 0.36, 0.805],
        [0.2, 0.45],
        [8, 24],
        plus(cab, [0.0, 0.18, 0.0]),
        Coat::Pane,
    ));
    parts.push(slab(
        [1.2, 0.12, 1.0],
        plus(cab, [0.0, 0.80, 0.1]),
        Coat::Steel,
    ));
    let mut parts = bind(parts);
    parts.extend(whole);
    parts.push(trolley());
    nest(near, parts)
}

/// The yard under the crane: what waits at its two ends for the hook, clear
/// of all that swings.
fn stock() -> Vec<Generator> {
    let mut out = Vec::new();
    let y = APRON_TOP;
    out.extend(container(
        [-2.9, y, 5.25],
        0.0,
        (BLUE, Coat::Blue),
        Picture::Drop,
    ));
    out.extend(container(
        [3.4, y, 5.25],
        0.0,
        (RED, Coat::Red),
        Picture::Flame,
    ));
    out.extend(rotor([4.4, y, -5.5], FRAC_PI_2, 3.0));
    out.extend(bars([0.4, y + 0.12, -5.6], 2.6, 0.13, 4, Coat::Copper));
    for x in [-0.5, 1.3] {
        out.push(slab([0.16, 0.12, 1.3], [x, y + 0.06, -5.6], Coat::Wood));
    }
    // Coils of strip, on their sides.
    for (i, x) in [-5.0, -3.75, -2.5].into_iter().enumerate() {
        let coat = [Coat::Bright, Coat::Copper, Coat::Bright][i];
        let ring = [
            (0.24, -0.45),
            (0.58, -0.45),
            (0.60, -0.40),
            (0.60, 0.40),
            (0.58, 0.45),
            (0.24, 0.45),
            (0.24, -0.45),
        ];
        let mut coil = cut_round(&ring, 26, [x, y + 0.58, -5.5], coat);
        coil.transform.rotation = quat_x(FRAC_PI_2);
        out.push(firm(coil));
        let core = [x, y + 0.58, -5.5];
        out.push(collar(core, [0.0, 0.0, 1.0], [0.25, 0.94], Coat::Steel));
        out.push(slab([0.34, 0.10, 0.94], [x, y + 0.05, -5.5], Coat::Wood));
    }
    // The painted field the load is set down in.
    for (size, at) in [
        ([9.0, 0.02, 0.14], [0.0, 0.0, -2.6]),
        ([9.0, 0.02, 0.14], [0.0, 0.0, 2.6]),
        ([0.14, 0.02, 5.06], [-4.43, 0.0, 0.0]),
        ([0.14, 0.02, 5.06], [4.43, 0.0, 0.0]),
    ] {
        out.push(slab(size, plus(at, [0.0, y + 0.008, 0.0]), Coat::Yellow));
    }
    out
}

fn build_tree() -> Generator {
    let mut parts = vec![firm(slab(
        [APRON[0] - 0.02, 0.10, APRON[1] - 0.02],
        [0.0, APRON_TOP - 0.045, 0.0],
        Coat::Setts,
    ))];
    for side in [-1.0f32, 1.0] {
        let x = side * RAIL_X;
        // Sleepers, a centimetre into the apron, and the rail a centimetre
        // into them.
        for k in 0..7 {
            parts.push(firm(slab(
                [1.0, 0.15, 0.24],
                [x, APRON_TOP - 0.01 + 0.075, -6.0 + 2.0 * k as f32],
                Coat::Wood,
            )));
        }
        parts.push(firm(slab(
            [0.12, 0.15, 2.0 * RAIL_HALF],
            [x, RAIL_TOP - 0.075, 0.0],
            Coat::Bright,
        )));
        // A striped buffer at each end, on the apron.
        for z in [-1.0f32, 1.0] {
            let at = [x, APRON_TOP - 0.01 + 0.225, z * (RAIL_HALF + 0.15)];
            parts.push(firm(slab([0.72, 0.45, 0.3], at, Coat::Red)));
            let yaw = if z < 0.0 { 0.0 } else { 2.0 * FRAC_PI_2 };
            parts.push(hazard([0.70, 0.30], plus(at, [0.0, 0.02, z * 0.15]), yaw));
        }
    }
    parts.extend(stock());
    let mut prims = vec![footing(APRON[0], APRON[1], [0.0, 0.0], CLEARANCE)];
    prims.extend(bind(parts));
    prims.push(gantry());
    assemble(prims)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalogue::items::measure::Bounds;
    use crate::catalogue::items::util::{Placed, motion_reach, placed, placed_at};
    use crate::pds::sanitize_generator;
    use crate::world_builder::spin::REDUCED_MOTION_SHARE;

    fn built() -> Generator {
        GantryCrane.build("")
    }

    /// The tree as a peer draws it: sanitised and through the wire.
    fn on_the_wire() -> Generator {
        let mut tree = built();
        sanitize_generator(&mut tree);
        serde_json::from_str(&serde_json::to_string(&tree).expect("writes")).expect("reads")
    }

    /// The path of the part whose slide's term says `which` of the three
    /// travels it is: the gantry's along Z, the trolley's along X, the
    /// hook's down.
    fn slider(tree: &Generator, axis: [f32; 3]) -> Vec<usize> {
        placed(tree)
            .into_iter()
            .find(|p| p.node.slide.as_ref().is_some_and(|s| s.axis.0 == axis))
            .expect("a sliding part")
            .path
    }

    fn reel_path(tree: &Generator) -> Vec<usize> {
        placed(tree)
            .into_iter()
            .find(|p| p.node.swell.is_some())
            .expect("a reel")
            .path
    }

    fn at<'a>(drawn: &'a [Placed<'a>], path: &[usize]) -> &'a Placed<'a> {
        drawn.iter().find(|p| p.path == path).expect("drawn")
    }

    /// The hoist's numbers fit: the swell's amount is the drop over the
    /// cable, on the wire's grid, and the three periods share no factor, so
    /// the load's path takes 6630 s to come round.
    #[test]
    fn the_hoist_and_the_travels_are_set_to_their_beats() {
        assert_eq!(SWELL, 0.5);
        assert_eq!(Fp(SWELL).on_wire().0, SWELL);
        let gcd = |mut a: u32, mut b: u32| {
            while b != 0 {
                (a, b) = (b, a % b);
            }
            a
        };
        let periods = [GANTRY_PERIOD, TROLLEY_PERIOD, HOOK_PERIOD].map(|p| p as u32);
        for (i, a) in periods.iter().enumerate() {
            for b in &periods[i + 1..] {
                assert_eq!(gcd(*a, *b), 1, "{a} s and {b} s share a factor");
            }
        }
        assert_eq!(periods.iter().product::<u32>(), 6630);
    }

    /// Over a whole hook cycle, at Effects as authored and Reduced and at
    /// the wall clock's seconds, each cable's lower end stays on the hook
    /// block's top, within a millimetre, and over it.
    #[test]
    fn the_cables_stay_joined_to_the_hook() {
        let tree = on_the_wire();
        let reel = reel_path(&tree);
        let hook = slider(&tree, [0.0, -1.0, 0.0]);
        let mut seen = 0;
        for start in [0.0, 1.8e9 + 0.37] {
            for calm in [1.0, REDUCED_MOTION_SHARE] {
                for k in 0..200 {
                    let now = start + f64::from(HOOK_PERIOD) * f64::from(k) / 200.0;
                    let drawn = placed_at(&tree, now, calm);
                    let block = at(&drawn, &hook);
                    let top = block.at([0.0, BLOCK_H * 0.5, 0.0]);
                    let cables: Vec<&Placed> = drawn
                        .iter()
                        .filter(|p| p.path.len() == reel.len() + 1 && p.path.starts_with(&reel))
                        .collect();
                    assert_eq!(cables.len(), 2);
                    for cable in cables {
                        let end = cable.at([0.0, -CABLE * 0.5, 0.0]);
                        assert!(
                            (end.y - top.y).abs() < 1e-3,
                            "at {now} s (calm {calm}) a cable ends at {}, the hook's top is at {}",
                            end.y,
                            top.y
                        );
                        assert!((end.z - top.z).abs() < 1e-3);
                        assert!((end.x - top.x).abs() < 0.25, "over the block");
                        seen += 1;
                    }
                }
            }
        }
        assert_eq!(seen, 2 * 2 * 200 * 2);
    }

    /// Over the load's long path - and at the bottom of every hook swing
    /// with the trolley at either end of the span - the load stays clear of
    /// the apron and of the legs, and the gantry's wheels stay on their
    /// rails.
    #[test]
    fn the_load_keeps_clear_and_the_gantry_keeps_its_rails() {
        let tree = on_the_wire();
        let hook = slider(&tree, [0.0, -1.0, 0.0]);
        let wheels: Vec<Vec<usize>> = placed(&tree)
            .into_iter()
            .filter(|p| p.node.spin.is_some())
            .map(|p| p.path)
            .collect();
        assert_eq!(wheels.len(), 4);
        let bottom_of_swing = f64::from(HOOK_PERIOD) * 0.25;
        let mut times: Vec<f64> = (0..1500).map(|k| f64::from(k) * 4.42).collect();
        times.extend((0..40).map(|k| bottom_of_swing + f64::from(HOOK_PERIOD) * f64::from(k)));
        let leg_inside = RAIL_X - LEG_R;
        let (mut lowest, mut widest) = (f32::INFINITY, 0.0_f32);
        for now in times {
            let drawn = placed_at(&tree, now, 1.0);
            let load = drawn
                .iter()
                .filter(|p| p.path.starts_with(&hook))
                .filter_map(|p| p.drawn)
                .reduce(|a, b| Bounds {
                    min: a.min.min(b.min),
                    max: a.max.max(b.max),
                })
                .expect("the hook draws");
            lowest = lowest.min(load.min.y);
            widest = widest.max(load.max.x.abs().max(load.min.x.abs()));
            for wheel in &wheels {
                let b = at(&drawn, wheel).drawn.expect("a wheel draws");
                assert!(
                    b.max.z < RAIL_HALF && b.min.z > -RAIL_HALF,
                    "at {now} s a wheel runs off its rail: {b:?}"
                );
            }
        }
        assert!(lowest > APRON_TOP + 0.5, "the load comes down to {lowest}");
        assert!(
            lowest < APRON_TOP + 0.8,
            "the reading saw the swing's bottom: {lowest}"
        );
        assert!(
            widest < leg_inside - 1.0,
            "the load reaches {widest} across the span"
        );
    }

    /// The bogie wheels roll with the gantry's travel by their own radius,
    /// about an axle across the rails.
    #[test]
    fn the_wheels_roll_with_the_travel() {
        let tree = on_the_wire();
        let mut wheels = 0;
        for p in placed(&tree) {
            let Some(spin) = &p.node.spin else { continue };
            assert_eq!(
                spin.terms,
                vec![SpinTerm::Roll {
                    radius: Fp(WHEEL_R)
                }]
            );
            let axle = p.toward(spin.axis.0);
            assert!((axle.x.abs() - 1.0).abs() < 1e-5, "an axle along {axle}");
            wheels += 1;
        }
        assert_eq!(wheels, 4);
    }

    /// Everything the crane draws, the gantry at either end of its travel
    /// and the trolley at either end of the span, stays inside its
    /// footprint.
    #[test]
    fn the_footprint_covers_the_crane_wherever_it_travels() {
        let gantry_end = f64::from(GANTRY_PERIOD) * 0.25;
        let trolley_end = f64::from(TROLLEY_PERIOD) * 0.25;
        let times = [
            0.0,
            gantry_end,
            gantry_end + f64::from(GANTRY_PERIOD) * 0.5,
            trolley_end,
            trolley_end + f64::from(TROLLEY_PERIOD) * 0.5,
        ];
        let reach = motion_reach(&on_the_wire(), &times);
        assert!(reach <= CLEARANCE, "the crane reaches {reach} m");
    }
}
