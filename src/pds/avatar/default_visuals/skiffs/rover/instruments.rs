//! What the rover carries on her deck: the instrument mast and its lit
//! camera head on every variant, and then the one mass that says which
//! machine she is - the surveyor's tilted solar panel and dish, the
//! carapace's chitin shell, or the monolith's upright lit slab.
//!
//! # The camera head is the fleet's one lit pane
//!
//! A boxy housing with a band of `window_material(window_light(tertiary))`
//! right ROUND it, so it reads lit from astern - which is where the chase
//! camera is - and not only from ahead. Her identity trim is the primary and
//! the pane is the tertiary: two light colours on one small machine, and at
//! 12 m they read as what they are, a lit instrument and a lit livery.
//!
//! Its top is held under rule 6's cap BY CONSTRUCTION
//! ([`RoverPlan::cap_y`]), never checked against it after the fact.

use std::f32::consts::{PI, TAU};

use bevy::math::{Quat, Vec3};

use crate::pds::avatar::default_visuals::lights;
use crate::pds::generator::Generator;
use crate::seeded_defaults::{ParticleAura, RoverVariant, WearTier};

use super::super::super::craftwork::land_loads::YOLK;
use super::super::super::craftwork::{UPRIGHT, Work, along, faced, fp4, stock};
use super::{
    Fit, MAST, NEAR, NO_TURN, RoverPlan, id_quat, line, plate, prim, quat_x, solid, superellipsoid,
    tapered_plate,
};

// ---------------------------------------------------------------------------
// The mast and the camera head
// ---------------------------------------------------------------------------

/// The mast's foot: its x over the deck's half-width on the NEAR side, and
/// its station over the length.
const MAST_AT: (f32, f32) = (0.58, 0.235);

/// The camera head's box `[x, y, z]` (of the length).
const HEAD: [f32; 3] = [0.085, 0.040, 0.060];

/// The camera head's TOP over the datum: [`MAST`] of the length over the
/// ground, or what rule 6's cap leaves - whichever is lower.
fn mast_top(plan: &RoverPlan) -> f32 {
    (MAST * plan.length - plan.datum_height()).min(plan.cap_y())
}

/// The instrument mast and its lit camera head, which has two eyes under
/// two lids and looks as if it had just heard something.
///
/// The monolith's is an OBELISK instead: one tapered plate, hard-edged, with
/// only a pane for a head - the same instrument in her own vocabulary, which
/// is why she has no separate housing.
pub(super) fn mast(kids: &mut Vec<Generator>, w: &mut Work, fit: &Fit) {
    let (plan, c, p) = (fit.plan, fit.c, fit.p);
    let l = plan.length;
    let (x, z) = (NEAR * plan.half_w() * MAST_AT.0, MAST_AT.1 * l);
    let [hx, hy, hz] = HEAD.map(|v| v * l);
    let yh = mast_top(plan) - hy * 0.5;
    if plan.variant == RoverVariant::Monolith {
        let h = yh - plan.top() + plan.at(0.010);
        kids.push(tapered_plate(
            [plan.at(0.058), h, plan.at(0.058)],
            &c.body,
            [x, plan.top() - plan.at(0.010) + h * 0.5, z],
            NO_TURN,
            0.06,
            [0.42, 0.42],
            [0.0; 2],
        ));
        let pane = plate(
            [plan.at(0.070), hy * 0.62, plan.at(0.070)],
            &c.glass,
            [x, yh, z],
            NO_TURN,
            0.06,
        );
        kids.push(work_light(pane, plan, [x, yh, z + plan.at(0.036)]));
        // Its foot in two steps, and two courses let into its faces.
        for (wide, y) in [(0.104f32, 0.006f32), (0.082, 0.018)] {
            w.block(
                p.under,
                [wide * l, 0.014 * l, wide * l],
                [x, plan.top() + y * l, z],
            );
        }
        for t in [0.30f32, 0.56] {
            let side = 0.058 * l * (1.0 - 0.42 * t) + 0.003 * l;
            w.block(
                p.frame,
                [side, 0.010 * l, side],
                [x, plan.top() - 0.010 * l + h * t, z],
            );
        }
        // Even she has eyes, two square ones over the light.
        for e in [-1.0f32, 1.0] {
            w.block(
                stock::LIME,
                [0.036 * l, 0.038 * l, 0.012 * l],
                [x + e * 0.0215 * l, yh - 0.036 * l, z + 0.023 * l],
            )
            .block(
                stock::SHADE,
                [0.016 * l, 0.022 * l, 0.014 * l],
                [x + e * 0.0175 * l, yh - 0.038 * l, z + 0.0240 * l],
            )
            .block(
                p.under,
                [0.040 * l, 0.009 * l, 0.018 * l],
                [x + e * 0.0215 * l, yh - 0.019 * l, z + 0.026 * l],
            );
        }
        return;
    }
    // The pole, in three lengths with a collar between each two, and the
    // cable that winds up it.
    let foot = 0.0;
    w.cane(
        p.body,
        &[
            [x, foot, z, plan.at(0.016)],
            [x, yh * 0.5, z, plan.at(0.014)],
            [x, yh, z, plan.at(0.012)],
        ],
    )
    .drum(
        p.arm,
        [0.030 * l, 0.018 * l],
        [x, plan.top() + 0.006 * l, z],
        UPRIGHT,
        0.25,
    );
    for t in [0.42f32, 0.72] {
        w.drum(
            p.frame,
            [0.019 * l, 0.012 * l],
            [x, yh * t, z],
            UPRIGHT,
            0.0,
        );
    }
    let up = |t: f32| plan.top() + (yh - 0.030 * l - plan.top()) * t;
    let wound: Vec<Vec3> = (0..=12)
        .map(|i| {
            let t = i as f32 / 12.0;
            let a = TAU * 2.0 * t;
            Vec3::new(x + 0.0165 * l * a.cos(), up(t), z + 0.0165 * l * a.sin())
        })
        .collect();
    w.line(YOLK, &wound, 0.0035 * l);
    // The neck it nods on.
    w.drum(
        p.arm,
        [0.013 * l, hx * 0.70],
        [x, yh - hy * 0.62, z],
        along(Vec3::X),
        0.0,
    );
    kids.push(plate([hx, hy, hz], &c.body, [x, yh, z], NO_TURN, 0.18));
    let pane = plate(
        [hx * 1.10, hy * 0.46, hz * 1.12],
        &c.glass,
        [x, yh, z],
        NO_TURN,
        0.18,
    );
    kids.push(work_light(pane, plan, [x, yh, z + hz * 0.56]));
    // Her eyes: a hood each, a white, a pupil and a glint; and the lids,
    // one a little lower than the other.
    let ahead = along(Vec3::Z);
    for e in [-1.0f32, 1.0] {
        let r = 0.0240 * l;
        let at = |dx: f32, dy: f32, dz: f32| {
            [
                x + e * 0.0245 * l + dx * l,
                yh + dy * l,
                z + hz * 0.5 + dz * l,
            ]
        };
        w.drum(p.body, [r, 0.040 * l], at(0.0, 0.003, 0.004), ahead, 0.0)
            .drum(
                p.arm,
                [r * 1.07, 0.007 * l],
                at(0.0, 0.003, 0.023),
                ahead,
                0.0,
            )
            .drum(
                stock::LIME,
                [r * 0.86, 0.004 * l],
                at(0.0, 0.003, 0.0260),
                ahead,
                0.0,
            )
            .drum(
                stock::SHADE,
                [r * 0.46, 0.004 * l],
                at(-e * 0.004, 0.002, 0.0275),
                ahead,
                0.0,
            )
            .drum(
                stock::LIME,
                [r * 0.15, 0.004 * l],
                at(-e * 0.004 + 0.004, 0.008, 0.0290),
                ahead,
                0.0,
            )
            .block_turned(
                p.body,
                [r * 2.24, 0.007 * l, 0.036 * l],
                at(0.0, if e > 0.0 { 0.0235 } else { 0.0190 }, 0.014),
                fp4(Quat::from_rotation_z(-e * 0.22)),
            );
    }
    // And an ear that listens.
    w.rod(
        p.arm,
        [x - hx * 0.40, yh + hy * 0.40, z - hz * 0.2],
        [x - hx * 0.56, yh + hy * 0.5 + 0.026 * l, z - hz * 0.3],
        0.0032 * l,
        0.0,
    );
}

/// The camera head's lit pane, throwing her one beam onto the ground ahead
/// from the front of the head at `at` (#1924): she carries no headlamp, and
/// a rover lights her way from the instruments that see it.
fn work_light(pane: Generator, plan: &RoverPlan, at: [f32; 3]) -> Generator {
    lights::headlight_at(pane, at, -plan.datum_height())
}

/// The variant's own mass.
pub(super) fn variant_mass(kids: &mut Vec<Generator>, w: &mut Work, fit: &Fit) {
    match fit.plan.variant {
        RoverVariant::Surveyor => {
            solar_panel(w, fit);
            dish(kids, w, fit);
        }
        RoverVariant::Carapace => carapace(kids, w, fit),
        RoverVariant::Monolith => monolith(kids, w, fit),
    }
}

// ---------------------------------------------------------------------------
// The surveyor: a tilted solar panel and a dish
// ---------------------------------------------------------------------------

/// The panel's tilt (rad), its run along the machine (of the length), its
/// half-width over the deck's, how far its low aft edge stands over the
/// deck's top (of the length).
const PANEL_TILT: f32 = 0.24;
const PANEL_RUN: (f32, f32) = (-0.490, -0.040);
const PANEL_W: f32 = 1.34;
const PANEL_LIFT: f32 = 0.030;

/// The solar panel's frame, as the five numbers every part of it reads.
///
/// A landmark struct because they travel together: the wing panel, the
/// pedestal and the aura's own mount are all placed in the panel's frame
/// rather than in the machine's.
#[derive(Clone, Copy, Debug)]
pub(super) struct Panel {
    /// The frame's centre (m, root-local).
    at: [f32; 3],
    /// Its face turned up and AFT (rad).
    tilt: f32,
    /// Half its width athwart the machine (m).
    pub(super) half_w: f32,
    /// Its length along its own slope (m).
    pub(super) run: f32,
    /// The frame's thickness, and each cell plate's (m).
    pub(super) thick: f32,
}

impl Panel {
    pub(super) fn of(plan: &RoverPlan) -> Self {
        let l = plan.length;
        let (z0, z1) = (PANEL_RUN.0 * l, PANEL_RUN.1 * l);
        let run = (z1 - z0) / PANEL_TILT.cos();
        Self {
            at: [
                0.0,
                plan.top() + PANEL_LIFT * l + PANEL_TILT.sin() * run * 0.5,
                (z0 + z1) * 0.5,
            ],
            tilt: PANEL_TILT,
            half_w: plan.half_w() * PANEL_W,
            run,
            thick: plan.at(0.014),
        }
    }

    /// A point in the panel's OWN frame: `dx` athwart, `dn` out of its face
    /// along the normal, `dz` along its slope (forward and UP).
    ///
    /// The face normal is `(0, cos t, -sin t)` and the slope `(0, sin t,
    /// cos t)`, which is what puts a cell plate proud of the frame rather
    /// than through it.
    pub(super) fn on(&self, dx: f32, dn: f32, dz: f32) -> [f32; 3] {
        let (s, co) = (self.tilt.sin(), self.tilt.cos());
        [
            self.at[0] + dx,
            self.at[1] + dn * co + dz * s,
            self.at[2] - dn * s + dz * co,
        ]
    }

    /// The turn that lays a plate in that frame.
    ///
    /// NEGATIVE: [`quat_x`] carries `+y` toward `+z`, so `-tilt` faces the
    /// panel up AND AFT - at the chase camera, which looks down 22.9 degrees
    /// from astern. Turned the other way she shows the camera her back.
    pub(super) fn rot(&self) -> [f32; 4] {
        quat_x(-self.tilt)
    }
}

/// A panel of cells in its frame, `[wide, run]`, lying in the plane of X and
/// Z round the origin and looking up: `n` columns and `rows` of them, so that
/// the frame shows between them as lines. `dead` is the column with a cell
/// that has failed.
pub(super) fn cells(
    fit: &Fit,
    [wide, run, thick]: [f32; 3],
    [n, rows]: [usize; 2],
    dead: Option<usize>,
) -> Work {
    let (p, l) = (fit.p, fit.plan.length);
    let mut w = Work::new();
    w.block(p.frame, [wide, thick, run], [0.0; 3]);
    let (cw, cz) = (wide * 0.97 / n as f32, run * 0.97 / rows as f32);
    let mut row = Work::new();
    let gap = 0.007 * l;
    for i in 0..n {
        let x = (i as f32 - (n - 1) as f32 * 0.5) * cw;
        row.block(p.cell, [cw - gap, thick, cz - gap], [x, 0.0, 0.0]);
    }
    for j in 0..rows {
        let z = (j as f32 - (rows - 1) as f32 * 0.5) * cz;
        w.set(&row, [0.0, 0.004 * l, z], UPRIGHT);
        // The fine lines that gather what each makes.
        w.block(
            p.frame,
            [wide * 0.95, thick, 0.0024 * l],
            [0.0, 0.0050 * l, z],
        );
    }
    if let Some(i) = dead {
        let x = (i as f32 - (n - 1) as f32 * 0.5) * cw;
        for j in [0usize, 1] {
            let z = (j as f32 - (rows - 1) as f32 * 0.5) * cz;
            w.block(p.primer, [cw - gap, thick, cz - gap], [x, 0.0058 * l, z])
                .block_turned(
                    stock::LIME,
                    [cw * 0.16, thick, cz * 0.86],
                    [x, 0.0072 * l, z],
                    fp4(Quat::from_rotation_y(0.7 - 1.4 * j as f32)),
                );
        }
    }
    w
}

/// A tilted solar panel on a pedestal and two struts: a battered machine's
/// has two cells that failed, and somebody has put plaster on them.
fn solar_panel(w: &mut Work, fit: &Fit) {
    let (plan, p) = (fit.plan, fit.p);
    let l = plan.length;
    let panel = Panel::of(plan);
    let dead = (fit.wear == WearTier::Battered).then_some(4);
    let turn = Quat::from_array(panel.rot());
    w.put(
        &cells(
            fit,
            [panel.half_w * 2.0, panel.run, panel.thick],
            [5, 6],
            dead,
        ),
        Vec3::from(panel.at),
        turn,
    );
    // Two ribs under it, that the struts take hold of.
    for s in [-1.0f32, 1.0] {
        w.bar(
            p.arm,
            panel.on(s * panel.half_w * 0.62, -0.012 * l, -panel.run * 0.46),
            panel.on(s * panel.half_w * 0.62, -0.012 * l, panel.run * 0.46),
            0.014 * l,
        );
        let head = panel.on(s * panel.half_w * 0.62, -0.012 * l, panel.run * 0.30);
        w.rod(
            p.arm,
            [
                s * plan.half_w() * 0.55,
                plan.top() - 0.008 * l,
                head[2] - 0.060 * l,
            ],
            head,
            0.0075 * l,
            0.0,
        );
    }
    // The pedestal, from inside the deck to inside the frame under its
    // middle: both ends reach IN, so touch reads a joint at each.
    w.rod(
        p.arm,
        [0.0, plan.top() - plan.at(0.010), panel.at[2]],
        panel.on(0.0, -plan.at(0.002), 0.0),
        plan.at(0.028),
        0.2,
    );
}

/// The dish's x over the deck's half-width on the FAR side, its station over
/// the length, its radius over the length, and how far its axis is turned
/// aft toward the chase camera (rad).
const DISH_AT: (f32, f32) = (0.46, 0.150);
const DISH_R: f32 = 0.115;
const DISH_TILT: f32 = 0.62;

/// A dish is a lamp shell turned inside out: the profile STARTS and ENDS ON
/// THE AXIS, or the Lathe caps its open end with a full disc and the dish is
/// a drum (the disc-cap trap, #1364).
fn dish_profile(r: f32) -> [(f32, f32); 8] {
    [
        (0.0, 0.0),
        (r * 0.45, r * 0.03),
        (r * 0.80, r * 0.14),
        (r, r * 0.30),
        (r * 0.97, r * 0.33),
        (r * 0.76, r * 0.19),
        (r * 0.42, r * 0.10),
        (0.0, r * 0.075),
    ]
}

/// The dish on a stem off the far side, its mouth turned up and aft, with
/// its horn on three legs before it.
fn dish(kids: &mut Vec<Generator>, w: &mut Work, fit: &Fit) {
    let (plan, c, p) = (fit.plan, fit.c, fit.p);
    let l = plan.length;
    let (x, z) = (-NEAR * plan.half_w() * DISH_AT.0, DISH_AT.1 * l);
    let r = DISH_R * l;
    // Under the cap by its own radius, so the dish's rim is what lands under
    // rule 6 rather than its centre.
    let y = (plan.top() + plan.at(0.120)).min(plan.cap_y() - r);
    w.rod(
        p.arm,
        [x, 0.0, z],
        [x, y + plan.at(0.004), z],
        plan.at(0.013),
        0.0,
    )
    .drum(
        p.arm,
        [0.026 * l, 0.018 * l],
        [x, plan.top() + 0.006 * l, z],
        UPRIGHT,
        0.25,
    );
    kids.push(solid(
        &dish_profile(r),
        20,
        true,
        &c.body,
        [x, y, z],
        quat_x(-DISH_TILT),
    ));
    let mut horn = Work::new();
    let head = r * 0.62;
    for i in 0..3 {
        let a = TAU * i as f32 / 3.0;
        horn.rod(
            p.arm,
            [r * 0.76 * a.cos(), r * 0.17, r * 0.76 * a.sin()],
            [0.0, head, 0.0],
            0.0036 * l,
            0.0,
        );
    }
    horn.drum(
        p.strip,
        [r * 0.13, r * 0.17],
        [0.0, head, 0.0],
        UPRIGHT,
        0.3,
    )
    .drum(
        p.frame,
        [r * 0.24, r * 0.05],
        [0.0, r * 0.085, 0.0],
        UPRIGHT,
        0.0,
    );
    w.put(
        &horn,
        Vec3::new(x, y, z),
        Quat::from_array(quat_x(-DISH_TILT)),
    );
}

// ---------------------------------------------------------------------------
// The carapace: a chitin shell over a dark running deck
// ---------------------------------------------------------------------------

/// The shell's half-width over the deck's, its half-length over the deck's
/// run, its half-height (of the length) and its centre over the deck's top
/// (of the length).
const SHELL_W: f32 = 1.34;
const SHELL_RUN: f32 = 0.545;
const SHELL_H: f32 = 0.082;
const SHELL_LIFT: f32 = 0.018;

/// The shell's box, as the two things laid on it read.
#[derive(Clone, Copy, Debug)]
pub(super) struct Shell {
    /// Its centre (m, root-local).
    pub(super) at: [f32; 3],
    /// Its half extents (m).
    pub(super) half: [f32; 3],
}

impl Shell {
    pub(super) fn of(plan: &RoverPlan) -> Self {
        let (_, _, zc, run) = plan.deck_run();
        Self {
            at: [0.0, plan.top() + SHELL_LIFT * plan.length, zc],
            half: [
                plan.half_w() * SHELL_W,
                SHELL_H * plan.length,
                run * SHELL_RUN,
            ],
        }
    }

    /// The shell's CROWN at station `z` (m over the datum) - the ellipsoid's
    /// own, which is what the exponent-1.0 form draws. The dorsal ridge, the
    /// primer patch and a carapace's antenna whip all stand off this rather
    /// than off the box's flat top, or they float at the ends.
    pub(super) fn crown(&self, z: f32) -> f32 {
        let t = ((z - self.at[2]).abs() / self.half[2]).min(0.999);
        self.at[1] + self.half[1] * (1.0 - t * t).sqrt()
    }

    /// The point on the shell over the share `x` of its half-width and `z` of
    /// its half-length, `out` of it, and the way the shell looks there.
    pub(super) fn on(&self, x: f32, z: f32, out: f32) -> (Vec3, Vec3) {
        let y = (1.0 - x * x - z * z).max(0.0).sqrt();
        let [a, b, c] = self.half;
        let way = Vec3::new(x / a, y / b, z / c).normalize();
        (
            Vec3::from(self.at) + Vec3::new(x * a, y * b, z * c) + way * out,
            way,
        )
    }
}

/// The one soft form on any skiff, and even here not a BlobGroup: a
/// Superellipsoid at exponent 1.0, in [`MaterialKit::skin`]'s CHITIN.
///
/// The Lathe form under a z scale draws the same silhouette for 219 B more
/// and a node scale she otherwise does not carry, and was rejected.
///
/// [`MaterialKit::skin`]: crate::seeded_defaults::MaterialKit::skin
fn carapace(kids: &mut Vec<Generator>, w: &mut Work, fit: &Fit) {
    let (plan, c, p) = (fit.plan, fit.c, fit.p);
    let l = plan.length;
    let s = Shell::of(plan);
    kids.push(prim(
        superellipsoid(s.half, 1.0, 1.0, 14, 24, c.shell.clone()),
        s.at,
        id_quat(),
    ));
    // **Identity**, on a machine whose deck edge is under her shell: a
    // dorsal RIDGE along the shell's crown, PROUD of it - a ridge sunk into
    // the shell is a hairline at 12 m.
    let pts: Vec<([f32; 3], f32)> = (0..7)
        .map(|k| {
            let z = s.at[2] + s.half[2] * (-0.80 + 1.60 * k as f32 / 6.0);
            ([0.0, s.crown(z) - plan.at(0.004), z], plan.at(0.0150))
        })
        .collect();
    kids.push(line(&pts, 6, &c.strip));
    // The seams of her plates, bowed over the shell from edge to edge.
    for z in [-0.56f32, -0.18, 0.22, 0.58] {
        let run: Vec<Vec3> = (0..=8)
            .map(|i| {
                let x = i as f32 / 4.0 - 1.0;
                let room = (1.0 - z * z).sqrt() * 0.97;
                let bow = z + 0.10 * (1.0 - x * x);
                s.on(x * room, bow.min(0.95), 0.0).0
            })
            .collect();
        w.line(p.under, &run, 0.0062 * l);
    }
    // Spots, as a beetle has them: big ones, in pairs.
    for (x, z, r) in [
        (0.46f32, -0.36f32, 0.034f32),
        (0.40, 0.04, 0.040),
        (0.36, 0.42, 0.028),
        (0.74, -0.06, 0.026),
    ] {
        for e in [-1.0f32, 1.0] {
            let (at, out) = s.on(e * x, z, 0.0);
            w.drum(
                p.under,
                [r * l, 0.007 * l],
                (at + out * 0.0005 * l).to_array(),
                along(out),
                0.12,
            );
        }
    }
    // Two feelers from under the shell's lip, curled at the tip, and two
    // eyes that never close.
    let lip = s.at[2] + s.half[2] * 0.93;
    for e in [-1.0f32, 1.0] {
        let x = e * s.half[0] * 0.16;
        let y = s.at[1] + 0.006 * l;
        w.cane(
            p.strip,
            &[
                [x, y, lip, 0.0060 * l],
                [x * 1.5, y + 0.070 * l, lip + 0.052 * l, 0.0048 * l],
                [x * 2.2, y + 0.118 * l, lip + 0.078 * l, 0.0040 * l],
                [x * 2.8, y + 0.126 * l, lip + 0.104 * l, 0.0034 * l],
                [x * 3.0, y + 0.108 * l, lip + 0.118 * l, 0.0030 * l],
            ],
        )
        .drum(
            p.strip,
            [0.009 * l, 0.014 * l],
            [x * 3.0, y + 0.106 * l, lip + 0.119 * l],
            UPRIGHT,
            0.0,
        );
        let (at, out) = s.on(e * 0.30, 0.88, 0.0);
        let turn = along(out);
        w.drum(
            stock::LIME,
            [0.026 * l, 0.026 * l],
            at.to_array(),
            turn,
            0.3,
        )
        .drum(
            stock::SHADE,
            [0.0140 * l, 0.006 * l],
            (at + out * 0.0135 * l).to_array(),
            turn,
            0.0,
        );
    }
}

// ---------------------------------------------------------------------------
// The monolith: an upright lit slab
// ---------------------------------------------------------------------------

/// The slab's half-width over the deck's, its run along the machine (of the
/// length) and its height (of the length).
pub(super) const SLAB_W: f32 = 0.74;
const SLAB_RUN: (f32, f32) = (-0.270, 0.090);
const SLAB_H: f32 = 0.185;

/// How far the slab's flanks are drawn in toward its roof, per axis
/// `[x, z]`, and how far up its own taper the flank seam is bedded.
const SLAB_TAPER: [f32; 2] = [0.16, 0.10];
const SEAM_AT: f32 = 0.55;

/// The slab's roof (m over the datum).
pub(super) fn slab_top(plan: &RoverPlan) -> f32 {
    plan.top() + SLAB_H * plan.length - plan.at(0.010)
}

/// An upright SLAB standing on the deck: plain, hard-edged and TALLER THAN
/// IT IS LONG, which is what makes it a standing stone rather than the crate
/// the first render drew.
///
/// Three lit seams, on the two surfaces a chase camera at 22.9 degrees of
/// look-down can see: one down the middle of its roof and one along each
/// flank. The flank seams lie ON the DRAWN flank at their own height - the
/// slab's taper has already drawn it in above the deck, and a seam cut to
/// the widest line hangs in the air (the armoured car's arches, again).
fn monolith(kids: &mut Vec<Generator>, w: &mut Work, fit: &Fit) {
    let (plan, c, p) = (fit.plan, fit.c, fit.p);
    let l = plan.length;
    let (z0, z1) = (SLAB_RUN.0 * l, SLAB_RUN.1 * l);
    let (hw, h, run) = (plan.half_w() * SLAB_W, SLAB_H * l, z1 - z0);
    let zc = (z0 + z1) * 0.5;
    let yc = plan.top() - plan.at(0.010) + h * 0.5;
    kids.push(tapered_plate(
        [hw * 2.0, h, run],
        &c.body,
        [0.0, yc, zc],
        NO_TURN,
        0.03,
        SLAB_TAPER,
        [0.0; 2],
    ));
    kids.push(plate(
        [plan.at(0.030), plan.at(0.014), run * 0.82],
        &c.strip,
        [0.0, slab_top(plan) - plan.at(0.004), zc],
        NO_TURN,
        0.10,
    ));
    for s in [-1.0f32, 1.0] {
        let x = hw * (1.0 - SLAB_TAPER[0] * SEAM_AT);
        kids.push(plate(
            [plan.at(0.016), h * 0.30, run * 0.78],
            &c.strip,
            [s * x, yc + h * 0.05, zc],
            NO_TURN,
            0.10,
        ));
    }
    // She stands on two steps, and nobody knows who cut them.
    for (grow, y) in [(0.030f32, 0.007f32), (0.014, 0.021)] {
        w.block(
            p.under,
            [2.0 * hw + grow * l, 0.016 * l, run + grow * l],
            [0.0, plan.top() + y * l, zc],
        );
    }
    // Each flank and the stern in courses: a frame of stone round the light,
    // and steps let into the corners, square within square.
    let lean = SLAB_TAPER[0] * hw;
    for s in [-1.0f32, 1.0] {
        let up = Vec3::new(-s * lean, h, 0.0);
        let out = Vec3::new(s * h, lean, 0.0).normalize();
        let mut face = Work::new();
        courses(&mut face, fit, [run * 0.90, h], true);
        w.set(&face, [s * hw, yc - h / 2.0, zc], faced(up, out));
    }
    let lean = SLAB_TAPER[1] * run / 2.0;
    for s in [-1.0f32, 1.0] {
        let up = Vec3::new(0.0, h, -s * lean);
        let out = Vec3::new(0.0, lean, s * h).normalize();
        let mut face = Work::new();
        courses(&mut face, fit, [hw * 1.70, h], false);
        w.set(
            &face,
            [0.0, yc - h / 2.0, zc + s * run / 2.0],
            faced(up, out),
        );
    }
}

/// The relief of one face of the slab, `[wide, high]`, over its foot at the
/// origin: a cornice and a sill, and over a light the chart of the worlds
/// alone, for whatever crosses one looks like a letter from afar. On the two
/// ends, where no light is, squares within squares at each corner and one
/// great roundel with a face in it that has seen worse roads.
fn courses(w: &mut Work, fit: &Fit, [wide, high]: [f32; 2], lit: bool) {
    let (p, l) = (fit.p, fit.plan.length);
    let t = 0.007 * l;
    w.block(
        p.relief,
        [wide, 0.016 * l, 2.0 * t],
        [0.0, high * 0.90, 0.0],
    )
    .block(
        p.relief,
        [wide * 0.94, 0.010 * l, 2.0 * t],
        [0.0, high * 0.80, 0.0],
    )
    .block(
        p.relief,
        [wide * 0.98, 0.012 * l, 2.0 * t],
        [0.0, high * 0.24, 0.0],
    );
    if lit {
        orrery(w, fit, [wide, high]);
        return;
    }
    let mut key = Work::new();
    let k = high * 0.115;
    // A stepped fret, which goes on for ever and says nothing.
    key.block(p.relief, [2.0 * k, 0.40 * k, 2.0 * t], [0.0, k, 0.0])
        .block(
            p.relief,
            [0.40 * k, 2.0 * k, 2.0 * t],
            [-0.8 * k, 0.2 * k, 0.0],
        )
        .block(
            p.relief,
            [1.3 * k, 0.40 * k, 2.0 * t],
            [-0.2 * k, -0.6 * k, 0.0],
        )
        .block(
            p.relief,
            [0.40 * k, 0.9 * k, 2.0 * t],
            [0.3 * k, -0.1 * k, 0.0],
        );
    for e in [-1.0f32, 1.0] {
        let x = e * (wide / 2.0 - 1.1 * k);
        let turn = if e > 0.0 {
            Quat::IDENTITY
        } else {
            Quat::from_rotation_z(PI)
        };
        w.put(&key, Vec3::new(x, high * 0.52, 0.0), turn);
    }
    let at = Vec3::new(0.0, high * 0.52, 0.0);
    let r = high * 0.235;
    let mut face = Work::new();
    let ahead = along(Vec3::Z);
    face.annulus(p.relief, [r, r * 0.22, 2.6 * t], 14, 0.0);
    for e in [-1.0f32, 1.0] {
        face.drum(
            stock::SHADE,
            [r * 0.15, 2.2 * t],
            [e * r * 0.34, r * 0.16, 0.0],
            ahead,
            0.0,
        )
        .block(
            p.relief,
            [r * 0.42, r * 0.12, 3.0 * t],
            [e * r * 0.34, r * 0.42, 0.0],
        );
    }
    face.block(
        p.relief,
        [r * 0.14, r * 0.46, 3.0 * t],
        [0.0, r * 0.06, 0.0],
    )
    .block(
        stock::SHADE,
        [r * 0.52, r * 0.10, 2.2 * t],
        [0.0, -r * 0.42, 0.0],
    );
    w.put(&face, at, Quat::IDENTITY);
}

/// The stone over a flank's light, cut through: a sun with its rays and four
/// worlds on one line, so that what shines is a chart and not a slab of glare.
fn orrery(w: &mut Work, fit: &Fit, [wide, high]: [f32; 2]) {
    let (p, l) = (fit.p, fit.plan.length);
    let (y, deep, z) = (high * 0.55, 0.014 * l, 0.006 * l);
    let (half, up) = (wide * 0.44, high * 0.155);
    let mut one = Work::new();
    // The line they all stand on, and the frame of the light.
    one.block(p.relief, [2.0 * half, 0.012 * high, deep], [0.0; 3]);
    for e in [-1.0f32, 1.0] {
        one.block(
            p.relief,
            [2.0 * half, 0.030 * high, deep],
            [0.0, e * up, 0.0],
        );
    }
    let r = high * 0.105;
    let ahead = along(Vec3::Z);
    one.annulus(p.relief, [r, r * 0.26, deep], 14, 0.0).drum(
        p.relief,
        [r * 0.42, deep],
        [0.0; 3],
        ahead,
        0.0,
    );
    let mut ray = Work::new();
    ray.block(
        p.relief,
        [r * 0.10, r * 0.56, deep * 0.96],
        [0.0, r * 1.18, 0.0],
    );
    one.dialled(&ray, 12);
    for (x, by) in [
        (-0.86f32, 0.34f32),
        (-0.52, 0.62),
        (0.50, 0.46),
        (0.82, 0.58),
    ] {
        let mut world = Work::new();
        world
            .annulus(p.relief, [r * by * 1.45, r * 0.11, deep * 0.94], 12, 0.0)
            .drum(p.relief, [r * by * 0.70, deep * 0.98], [0.0; 3], ahead, 0.0);
        one.put(&world, Vec3::new(x * half, 0.0, 0.0), Quat::IDENTITY);
    }
    w.put(&one, Vec3::new(0.0, y, z), Quat::IDENTITY);
}

// ---------------------------------------------------------------------------
// Where an aura issues from
// ---------------------------------------------------------------------------

/// Where a seeded aura issues from (root-local, m).
///
/// A flourish hovers over the deck, clear of the mast and the dish and over
/// whatever the variant stands on it, never inside a volume (#1367): over
/// the carapace's crown, over the monolith's slab, and off the surveyor's
/// panel face. Her 25 SpaceOutpost seeds carry no emitter at all - their
/// Thruster floors to Exhaust on a skiff and her servo drops it - so the
/// surveyor's mount is drawn by the guards and by nothing else.
///
/// An exhaust or a steam wisp leaves the ground between the rear tyres. Her
/// drive drops both, so no live seed reaches it; it is here because the
/// mount is total over [`ParticleAura`], and dust off the rear tyres is what
/// the wisp would be if #1381 ever wanted one. (It would not read: at 22.9
/// degrees of look-down nothing under the machine is ever in frame.)
pub(super) fn aura_mount(aura: ParticleAura, plan: &RoverPlan) -> [f32; 3] {
    if matches!(aura, ParticleAura::Exhaust | ParticleAura::Steam) {
        let a = plan.axle(-1.0);
        return [0.0, a.y - a.r * 0.80, a.z - a.r * 1.10];
    }
    let l = plan.length;
    match plan.variant {
        RoverVariant::Carapace => {
            let s = Shell::of(plan);
            let z = plan.deck_run().2;
            [0.0, s.crown(z) + 0.050 * l, z]
        }
        RoverVariant::Monolith => {
            let z = (SLAB_RUN.0 + SLAB_RUN.1) * 0.5 * l;
            [0.0, slab_top(plan) + 0.050 * l, z]
        }
        RoverVariant::Surveyor => Panel::of(plan).on(0.0, 0.060 * l, 0.0),
    }
}
