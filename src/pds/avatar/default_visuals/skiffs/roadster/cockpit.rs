//! The open car's cockpit: a trimmed well with a rolled coaming, two pleated
//! seats, a dash with its dials, the windscreen, the steering column and its
//! wheel - and on a tourer, the second row.
//!
//! The chase camera looks down into it from behind, so it is the best seen
//! room of the whole car. A closed car draws none of this: its cabin would
//! hide every part of it ([`super::hardtop`]).

use std::f32::consts::{FRAC_PI_2, PI};

use bevy::math::{Quat, Vec3};

use crate::pds::generator::Generator;
use crate::pds::{Fp, Spin, SpinTerm};

use super::super::super::common::{id_quat, prim, quat_x, quat_xyzw, sphere, sweep, with_cut};
use super::super::super::craftwork::machine_loads::{self, STRAP, dial, pane, pleated_seat};
use super::super::super::craftwork::{Coat, UPRIGHT, Work, along, fp4, stock};
use super::super::{STEER_GAIN, STEER_LIMIT_DEG, SkiffColours, dim};
use super::errand::Errand;
use super::{Fit, RoadsterPlan, SECTION};
use super::{TUB_HOLLOW, line};

/// How far ahead of the cockpit's forward lip the screen's feet stand, as a
/// fraction of the length (#1651).
///
/// Far enough that each raked post leaves the scuttle through its CROWN. At
/// 0.004, where the screen stood until #1651, a post broke out through the
/// scuttle's flat after face - the dash - instead, and the frame's lower part
/// stood proud of it in plain view of the chase camera, which looks into the
/// cockpit from behind.
const SCREEN_SET: f32 = 0.022;

/// The steering column's offset from the centreline and the wheel's outer
/// radius, as shares of the body's half-width at the seat cushion.
///
/// The radius is read off the WIDTH, as the offset is, so the rim's outboard
/// edge stands at 0.99 of the cushion's half-width on every body - inside the
/// flank. Drawn at 0.085 of the length, face-on now, the wheel spanned most
/// of the cockpit and its rim stood out past the flank (#1651).
const COLUMN_X: f32 = 0.44;
const WHEEL_R: f32 = 0.55;
/// How far the column runs on past its foot into the footwell floor, as a
/// fraction of the length (#1723).
const COLUMN_SEAT: f32 = 0.02;
/// The rim's tube radius and how far the rim stands proud of the boss toward
/// the driver - the dish a period wheel has - as fractions of the length.
const RIM_R: f32 = 0.0065;
const WHEEL_DISH: f32 = 0.012;
/// The boss at the wheel's centre and the spokes running out of it into the
/// rim, likewise.
const BOSS_R: f32 = 0.012;
const SPOKE_R: f32 = 0.0035;
/// How many degrees the steering wheel turns for each degree the front
/// wheels steer (#1653): a quarter turn at their full lock, which is as far
/// as the sanitiser lets a steer term turn anything. A real car's ratio is
/// twice this and more, and a wheel turned half as far barely reads from the
/// chase camera.
const STEERING_RATIO: f32 = 6.0;

/// How far the driver and the passenger sit off the centreline, over the
/// body's half-width at the seat.
const SEAT_X: f32 = 0.355;
/// How wide one of the two seats is, likewise.
const SEAT_WIDE: f32 = 0.66;
/// How many rolls it is stuffed in.
const SEAT_ROLLS: usize = 5;
/// The bench of a tourer, likewise.
const BENCH_WIDE: f32 = 1.22;
const BENCH_ROLLS: usize = 8;

/// The well's lining and its coaming, the seats, the dash, the screen and the
/// steering.
pub(super) fn build(kids: &mut Vec<Generator>, w: &mut Work, f: &Fit) {
    let (plan, c) = (f.plan, f.c);
    lining(kids, f);
    kids.push(screen(plan, c));
    glazing(w, f);
    kids.extend(steering(plan, c, plan.seat_z()));
    dash(w, f);
    seats(w, f);
    controls(w, f);
    if f.kit.errand == Errand::Polished {
        tonneau(w, f);
    }
}

/// The inside of the tub in the hide of the seats, and the padded roll of it
/// that runs round the rim: where an elbow lies.
fn lining(kids: &mut Vec<Generator>, f: &Fit) {
    let (plan, c) = (f.plan, f.c);
    let l = plan.length;
    let (aft, fwd) = plan.cockpit_z();
    let path: Vec<([f32; 3], f32)> = plan
        .run(aft - 0.004 * l, fwd + 0.004 * l)
        .into_iter()
        .map(|(p, r)| (p, dim(r * (TUB_HOLLOW + 0.022))))
        .collect();
    let mut inside = prim(
        with_cut(
            sweep(&path, 16, 2, f.carpet.clone()),
            [0.5, 1.0],
            [0.0, 1.0],
            0.95,
        ),
        [0.0, -0.002, 0.0],
        id_quat(),
    );
    inside.transform.scale.0[1] = SECTION;
    kids.push(inside);
    // One roll from the dash round behind the seats to the dash again: it
    // lies half in the rim it is stitched to.
    let r = l * 0.0082;
    let share = (1.0 + TUB_HOLLOW) / 2.0 + 0.01;
    let mut run: Vec<([f32; 3], f32)> = Vec::new();
    for t in [1.0f32, 0.66, 0.33, 0.06] {
        let z = aft + (fwd - aft) * t;
        run.push(([share * plan.half_width_at(z), r * 0.45, z], r));
    }
    let hw = plan.half_width_at(aft);
    for (x, up) in [(0.62f32, 0.36f32), (0.0, 0.60)] {
        run.push(([x * hw, up * plan.crown_at(aft), aft + l * 0.004], r));
    }
    let back: Vec<([f32; 3], f32)> = run
        .iter()
        .rev()
        .skip(1)
        .map(|&([x, y, z], r)| ([-x, y, z], r))
        .collect();
    run.extend(back);
    let path: Vec<([f32; 3], f32)> = run.iter().map(|&(p, r)| (p, dim(r))).collect();
    kids.push(prim(
        sweep(&path, 7, 3, c.leather.clone()),
        [0.0; 3],
        id_quat(),
    ));
}

/// The windscreen's stations: its foot, its half-width there, its top and how
/// far that lies aft of the foot (m).
fn screen_frame(plan: &RoadsterPlan) -> (Vec3, f32, f32) {
    let l = plan.length;
    let fz = plan.cockpit_z().1 + l * SCREEN_SET;
    let foot = plan.crown_at(fz) * 0.55;
    let post = plan.side_at(fz, foot) * 0.86;
    (Vec3::new(post, foot, fz), plan.screen_top(), l * 0.046)
}

/// The windscreen frame: a CLOSED loop - post, header, post, sill rail -
/// because an open U of thin chrome reads as a roll hoop rather than as a
/// screen frame.
///
/// It stands at the cockpit's FORWARD lip, not at the cowl: on the cowl it
/// leaves half a metre of bare scuttle behind it and reads as a hoop planted
/// in the bonnet. Its feet and its sill rail are buried in the scuttle just
/// ahead of the lip ([`SCREEN_SET`]), read at their own station.
fn screen(plan: &RoadsterPlan, c: &SkiffColours) -> Generator {
    let l = plan.length;
    let (foot, top, rake) = screen_frame(plan);
    let (post, foot, fz) = (foot.x, foot.y, foot.z);
    let r = l * 0.0058;
    // The corners are told twice, or a spline rounds them into a hoop.
    let head = top - l * 0.012;
    let near = 0.985;
    line(
        &[
            ([0.0, foot - l * 0.004, fz + l * 0.006], r),
            ([post, foot, fz], r),
            ([post * near, head, fz - rake * 0.93], r),
            ([post * 0.93, top, fz - rake], r),
            ([0.0, top, fz - rake], r),
            ([-post * 0.93, top, fz - rake], r),
            ([-post * near, head, fz - rake * 0.93], r),
            ([-post, foot, fz], r),
            ([0.0, foot - l * 0.004, fz + l * 0.006], r),
        ],
        6,
        c.brightwork.clone(),
    )
}

/// What says that there is glass in the frame. A material has no
/// transparency, so a whole pane would be a board: two bright streaks of sky
/// lie across it instead, with the clear view between them - and the screen's
/// middle bar, its clamps, a wiper and the mirror.
fn glazing(w: &mut Work, f: &Fit) {
    let (plan, p, k) = (f.plan, f.p, f.k);
    let (foot, top, rake) = screen_frame(plan);
    // A point of the pane: across from -1 to 1, up from 0 to 1.
    let on = |x: f32, t: f32| {
        Vec3::new(
            foot.x * 0.97 * x,
            foot.y + (top - foot.y) * t,
            foot.z - rake * t,
        )
    };
    let out = (on(1.0, 0.0) - on(-1.0, 0.0)).cross(on(0.0, 1.0) - on(0.0, 0.0));
    let low = ((plan.crown_at(foot.z) - foot.y) / (top - foot.y)).clamp(0.1, 0.8);
    let slope = 0.20;
    for (x, wide) in [
        (-0.62f32, 0.17f32),
        (-0.36, 0.05),
        (0.40, 0.13),
        (0.62, 0.045),
    ] {
        let streak = [
            on(x, low + 0.02),
            on(x + wide, low + 0.02),
            on(x + wide + slope, 0.955),
            on(x + slope, 0.955),
        ];
        pane(w, GLINT, &streak, out, 0.0);
        // Set in the frame it shines in, by a hair of itself at either end.
        w.bar(
            GLINT,
            on(x + wide * 0.5, low - 0.08).to_array(),
            on(x + wide * 0.5 + slope * 0.1, low + 0.10).to_array(),
            0.0054,
        )
        .bar(
            GLINT,
            on(x + wide * 0.5 + slope * 0.9, 0.90).to_array(),
            on(x + wide * 0.5 + slope, 1.0).to_array(),
            0.0054,
        );
    }
    w.bar(
        p.bright,
        on(0.0, 0.10).to_array(),
        on(0.0, 1.0).to_array(),
        0.0099 * k,
    );
    // A mirror amid the header, looking aft.
    let head = on(0.0, 1.0);
    w.block_turned(
        p.bright,
        [0.120 * k, 0.040 * k, 0.012 * k],
        (head + Vec3::new(0.0, 0.004 * k, -0.018 * k)).to_array(),
        fp4(Quat::from_rotation_x(0.18)),
    )
    .block_turned(
        GLINT,
        [0.106 * k, 0.028 * k, 0.016 * k],
        (head + Vec3::new(0.0, 0.004 * k, -0.018 * k)).to_array(),
        fp4(Quat::from_rotation_x(0.18)),
    );
    // Wing nuts the screen folds flat by, one a side at the scuttle.
    for side in [-1.0f32, 1.0] {
        let at = on(side * 1.03, low * 0.92);
        w.drum(
            p.bright,
            [0.017 * k, 0.030 * k],
            at.to_array(),
            along(Vec3::X),
            0.0,
        )
        .block(
            p.bright,
            [0.010 * k, 0.050 * k, 0.012 * k],
            [at.x + side * 0.016 * k, at.y, at.z],
        );
    }
}

/// Sky in a pane.
pub(super) const GLINT: Coat = Coat::metal([0.62, 0.74, 0.80], 0.12, 0.25);

/// The dash across the scuttle's flat after face: a plank of veneer cut to
/// its section, and the dials in it.
fn dash(w: &mut Work, f: &Fit) {
    let (plan, p, k) = (f.plan, f.p, f.k);
    let z = plan.cockpit_z().1;
    let (hw, crown) = (plan.half_width_at(z), plan.crown_at(z));
    let outline: Vec<[f32; 2]> = (0..=10)
        .map(|i| {
            let a = PI * i as f32 / 10.0;
            [0.93 * hw * a.cos(), 0.90 * crown * a.sin()]
        })
        .collect();
    w.sheet(p.wood, &outline, z - 0.004).block(
        p.wood,
        [1.70 * hw, 0.12 * crown, 0.014],
        [0.0, 0.02 * crown, z - 0.004],
    );
    // Two great ones before the driver, three small ones amid.
    let sz = plan.seat_z() + 0.062 * plan.length;
    let wx = -plan.half_width_at(sz) * COLUMN_X;
    let r = 0.036 * k;
    for (x, y, r, turn) in [
        (wx - 0.044 * k, 0.60 * crown, r, 0.7f32),
        (wx + 0.044 * k, 0.60 * crown, r, -0.9),
        (0.010 * k, 0.70 * crown, r * 0.62, 0.3),
        (0.066 * k, 0.62 * crown, r * 0.62, -0.5),
        (0.024 * k, 0.40 * crown, r * 0.62, 1.2),
    ] {
        // Kept within the section, where a narrow scuttle would let it out.
        let room = (1.0 - (y / crown).powi(2)).sqrt() * hw * 0.90 - r;
        let x = x.clamp(-room, room);
        // Seen from behind, so its face looks aft.
        w.put(
            &dial(p.bright, r, turn),
            Vec3::new(x, y, z - 0.008 * k),
            Quat::from_rotation_y(PI),
        );
    }
    // A grab handle before the passenger, and the glove box's knob.
    let hx = 0.56 * hw;
    let bar = [
        Vec3::new(hx - 0.050 * k, 0.40 * crown, z - 0.004),
        Vec3::new(hx - 0.044 * k, 0.42 * crown, z - 0.030 * k),
        Vec3::new(hx + 0.044 * k, 0.42 * crown, z - 0.030 * k),
        Vec3::new(hx + 0.050 * k, 0.40 * crown, z - 0.004),
    ];
    machine_loads::wire(w, p.bright, &bar, 0.006 * k);
}

/// The height of the well's floor at a station (m over the datum).
pub(super) fn floor(plan: &RoadsterPlan, z: f32) -> f32 {
    plan.sill_at(z) * (TUB_HOLLOW + 0.01)
}

/// The top of a seat's cushion on `side` (m), where somebody sits.
pub(super) fn on_seat(f: &Fit, side: f32) -> Vec3 {
    let sz = f.plan.seat_z();
    let cz = sz + 0.064 * f.plan.length;
    let hw = f.plan.half_width_at(sz);
    Vec3::new(side * SEAT_X * hw, sat_on(f, sz, SEAT_WIDE, SEAT_ROLLS), cz)
}

/// The top of a tourer's bench in the middle (m).
pub(super) fn on_bench(f: &Fit, bench: f32) -> f32 {
    sat_on(f, bench, BENCH_WIDE, BENCH_ROLLS)
}

/// How high the rolls of a seat come whose back's foot is at `sz`: its foot
/// is a plan's height, but how far a roll stands up follows its width.
fn sat_on(f: &Fit, sz: f32, wide: f32, rolls: usize) -> f32 {
    let l = f.plan.length;
    let cz = sz + 0.064 * l;
    let hw = f.plan.half_width_at(sz.min(cz));
    cushion(f, cz) - 0.036 * l + machine_loads::sitting(wide * hw, rolls)
}

/// How high over the datum a seat is set.
fn cushion(f: &Fit, z: f32) -> f32 {
    floor(f.plan, z) + 0.062 * f.plan.length
}

/// Two seats of rolled hide, and on a tourer a bench behind them.
fn seats(w: &mut Work, f: &Fit) {
    let (plan, p) = (f.plan, f.p);
    let l = plan.length;
    let mut row = |sz: f32, x: f32, wide: f32, rolls: usize| {
        let cz = sz + 0.064 * l;
        let hw = plan.half_width_at(sz.min(cz));
        let seat = pleated_seat(
            [p.leather, p.trim],
            wide * hw,
            l * 0.125,
            l * 0.112,
            0.20,
            rolls,
        );
        let high = cushion(f, cz);
        let foot = high - 0.036 * l;
        for side in if x > 0.0 {
            vec![-1.0f32, 1.0]
        } else {
            vec![0.0]
        } {
            let at = Vec3::new(side * x * hw, foot, cz);
            w.put(&seat, at, Quat::IDENTITY);
            // A plinth down to the floor of the well, whose sides close in.
            let low = floor(plan, cz) - 0.004 * l;
            w.block(
                stock::SHADE,
                [wide * hw * 0.55, foot + 0.010 * l - low, l * 0.09],
                [at.x * 0.80, (foot + 0.010 * l + low) / 2.0, cz],
            );
        }
    };
    row(plan.seat_z(), SEAT_X, SEAT_WIDE, SEAT_ROLLS);
    if let Some(bench) = plan.bench_z() {
        row(bench, 0.0, BENCH_WIDE, BENCH_ROLLS);
    }
}

/// The gear lever in its gaiter between the seats, and the brake outside the
/// driver's door.
fn controls(w: &mut Work, f: &Fit) {
    let (plan, p, k) = (f.plan, f.p, f.k);
    let l = plan.length;
    let z = plan.cockpit_z().1 - 0.060 * l;
    let low = floor(plan, z);
    let knob = Vec3::new(0.0, low + 0.090 * l, z - 0.018 * l);
    w.drum(
        STRAP,
        [0.030 * k, 0.030 * k],
        [0.0, low + 0.010 * k, z],
        UPRIGHT,
        0.5,
    )
    .bar(p.bright, [0.0, low, z], knob.to_array(), 0.0108 * k);
    machine_loads::ball(w, stock::SHADE, 0.017 * k, knob);
    let (foot, out) = f.on(-0.060 * l, -FRAC_PI_2 - 0.55, 0.004 * k);
    let top = foot + out * 0.016 * k + Vec3::new(0.0, 0.155 * k, -0.060 * k);
    w.bar(p.bright, foot.to_array(), top.to_array(), 0.0126 * k)
        .rod(
            STRAP,
            foot.lerp(top, 0.80).to_array(),
            (top + (top - foot) * 0.04).to_array(),
            0.012 * k,
            0.0,
        )
        .drum(
            p.bright,
            [0.022 * k, 0.020 * k],
            foot.to_array(),
            along(out),
            0.0,
        );
}

/// The other half of the well buttoned under its cover: nobody comes today.
fn tonneau(w: &mut Work, f: &Fit) {
    let (plan, p, k) = (f.plan, f.p, f.k);
    let (aft, fwd) = plan.cockpit_z();
    let aft = aft.max(plan.seat_z() - 0.020 * plan.length);
    let crown = plan.crown_at(fwd);
    // From the dash over the seat's back to the rim behind it.
    let rows: Vec<(f32, f32)> = vec![
        (fwd - 0.002, 0.34 * crown),
        (fwd + (aft - fwd) * 0.5, 0.40 * crown),
        (aft, 0.46 * crown),
    ];
    let rim = |z: f32| 0.90 * plan.half_width_at(z);
    for (i, pair) in rows.windows(2).enumerate() {
        let [(za, ya), (zb, yb)] = [pair[0], pair[1]];
        let lap = 0.004 * (i as f32);
        for (from, to) in [(0.02f32, 0.52f32), (0.52, 1.0)] {
            // Level to the middle of the seat, then down to the rim.
            let y = |y: f32, t: f32| {
                if t >= 1.0 {
                    0.012 * k
                } else {
                    y * (1.0 - 0.10 * t)
                }
            };
            let at = |t: f32, z: f32, h: f32| Vec3::new(t * rim(z), y(h, t) + lap * 0.2, z);
            let corners = [
                at(from, zb, yb),
                at(to, zb, yb),
                at(to, za, ya),
                at(from, za, ya),
            ];
            let out = (corners[1] - corners[0]).cross(corners[3] - corners[0]);
            let out = if out.y < 0.0 { -out } else { out };
            pane(w, p.canvas, &corners, out, 0.0);
        }
    }
    let piping: Vec<Vec3> = rows
        .iter()
        .map(|&(z, y)| Vec3::new(0.02 * rim(z), y, z))
        .collect();
    machine_loads::wire(w, p.trim, &piping, 0.006 * k);
    let edge: Vec<Vec3> = rows
        .iter()
        .map(|&(z, _)| Vec3::new(rim(z), 0.012 * k, z))
        .collect();
    machine_loads::wire(w, p.canvas, &edge, 0.010 * k);
    for i in 0..5 {
        let z = fwd + (aft - fwd) * (i as f32 + 0.5) / 5.0;
        w.stump(
            p.bright,
            [0.0162 * k, 0.014 * k, 0.0162 * k],
            [rim(z), 0.020 * k, z],
            UPRIGHT,
            0.3,
        );
    }
}

/// The steering column, and its wheel on a boss at the column's end.
///
/// The column comes out of the SCUTTLE - which is what a column comes
/// through; started from the footwell floor instead, it stands in mid-air -
/// and rises aft toward the seat.
///
/// The wheel is SQUARE TO ITS COLUMN by construction (#1651): it is drawn in
/// its own frame ([`wheel`]) and the boss carrying it is turned so that
/// frame's axis is the column's own direction, read off the column's two
/// points. So its face looks up the column at the seat and its top leans
/// forward, toward the screen, the way a real wheel's does. It was a flat
/// disc under a hand-set turn that tipped it some 75 degrees off square to
/// the column on the hero, its top leaning back over the seat, and the chase
/// camera - which looks down the column from behind - saw it tipped away
/// from it, a flat ellipse.
///
/// And it TURNS WITH THE STEERING (#1653). The boss carries a steer spin
/// about its own +Y - the column - that reads the car's turning about the
/// car's own up, as the front wheels' kingpins do, so it turns
/// [`STEERING_RATIO`] times as far as they do and saturates as they do. Read
/// about the column instead it would follow the car's lean into a bend too,
/// which the gait snaps in within a tenth of a second.
fn steering(plan: &RoadsterPlan, c: &SkiffColours, sz: f32) -> [Generator; 2] {
    let l = plan.length;
    let cushion = plan.half_width_at(sz + 0.062 * l);
    let wx = -cushion * COLUMN_X;
    let foot = Vec3::new(
        wx,
        plan.sill_at(0.0) * TUB_HOLLOW + l * 0.022,
        plan.cockpit_z().1 + l * 0.026,
    );
    let end = Vec3::new(wx, l * 0.052, sz + 0.120 * l);
    // Run on along its own line past the foot, down into the footwell floor
    // under the scuttle, so the column is fixed to the car (#1723): ended at
    // the foot it stood 3.4 to 6.4 mm clear of the bore wall.
    let seated = foot + (foot - end).normalize() * l * COLUMN_SEAT;
    let column = line(
        &[
            (seated.to_array(), l * 0.0048),
            (end.to_array(), l * 0.0048),
        ],
        6,
        c.machinery.clone(),
    );
    // The column stands in one x-plane, so one turn about x carries the
    // wheel's axis - its frame's +Y - up the column.
    let up_the_column = (end - foot).normalize();
    let mut boss = prim(
        sphere(dim(l * BOSS_R), 2, c.brightwork.clone()),
        end.to_array(),
        quat_xyzw(quat_x(up_the_column.z.atan2(up_the_column.y))),
    );
    boss.children = wheel(l, cushion * WHEEL_R, c);
    boss.spin = Some(Spin::about(
        [0.0, 1.0, 0.0],
        SpinTerm::Steer {
            gain: Fp(STEER_GAIN * STEERING_RATIO),
            limit: Fp(STEER_LIMIT_DEG * STEERING_RATIO),
            follow_yaw: true,
        },
    ));
    [column, boss]
}

/// The wheel of outer radius `outer` in its boss's frame - its axis +Y,
/// toward the driver, and its top +Z: a hide-bound rim, dished toward the
/// driver, on three spokes, the period's T - across the wheel and down to the
/// bottom of the rim - each run from the boss's centre into the middle of the
/// rim's tube.
///
/// The rim is a torus, which is a true ring: a lathe ending at a non-zero
/// radius is closed with a full disc ([`super::wheels`]). Its hide is the
/// trunk's, held clear of the coachwork it is seen against.
fn wheel(l: f32, outer: f32, c: &SkiffColours) -> Vec<Generator> {
    let (tube, dish) = (dim(l * RIM_R), l * WHEEL_DISH);
    let ring = outer - tube;
    let spoke = l * SPOKE_R;
    vec![
        prim(
            machine_loads::ring(tube, ring, c.trunk.clone()),
            [0.0, dish, 0.0],
            id_quat(),
        ),
        line(
            &[
                ([-ring, dish, 0.0], spoke),
                ([0.0; 3], spoke),
                ([ring, dish, 0.0], spoke),
            ],
            6,
            c.brightwork.clone(),
        ),
        line(
            &[([0.0; 3], spoke), ([0.0, dish, -ring], spoke)],
            6,
            c.brightwork.clone(),
        ),
    ]
}

#[cfg(test)]
mod tests {
    use bevy::math::{Affine3A, Vec3};

    use super::super::guard::{placed, plans, vertices};
    use super::*;
    use crate::pds::avatar::livery::skiff_colours;
    use crate::pds::avatar::parts::PartCtx;
    use crate::pds::generator::GeneratorKind;

    /// The steering's rim - the one torus anywhere under `parts` - and the
    /// frame it is drawn in, through every node above it.
    fn rim(parts: &[Generator]) -> (&Generator, Affine3A) {
        fn find(g: &Generator, parent: Affine3A) -> Option<(&Generator, Affine3A)> {
            let at = placed(g, parent);
            if matches!(g.kind, GeneratorKind::Torus { .. }) {
                return Some((g, at));
            }
            g.children.iter().find_map(|c| find(c, at))
        }
        parts
            .iter()
            .find_map(|p| find(p, Affine3A::IDENTITY))
            .expect("the wheel has a rim")
    }

    /// The column's two points - its seated end in the floor, then its end
    /// at the wheel: the steering's one top-level spine.
    fn column(parts: &[Generator]) -> (Vec3, Vec3) {
        let (g, points) = parts
            .iter()
            .find_map(|g| match &g.kind {
                GeneratorKind::Spine { points, .. } => Some((g, points)),
                _ => None,
            })
            .expect("the steering has a column");
        let at = placed(g, Affine3A::IDENTITY);
        let p = |i: usize| at.transform_point3(Vec3::from(points[i].position.0));
        (p(0), p(points.len() - 1))
    }

    /// No part of the screen frame stands against the dash (#1651): every
    /// vertex the mesher draws aft of the cockpit's forward lip stands clear
    /// above the scuttle's section there. So from the cockpit - the side the
    /// chase camera looks from - the frame rises out of the scuttle's crown,
    /// and its sill rail and its feet are buried in it.
    ///
    /// Before #1651 the feet stood 0.004 L ahead of the lip, each post broke
    /// out through the dash itself, and the frame stood up to 0.013 L proud of
    /// it inside the scuttle's section, on every body and blueprint.
    #[test]
    fn no_part_of_the_screen_frame_stands_against_the_dash() {
        let c = skiff_colours(&PartCtx::for_seed(0));
        for (plan, what) in plans() {
            let lip = plan.cockpit_z().1;
            let (hw, crown) = (plan.half_width_at(lip), plan.crown_at(lip));
            let frame = screen(&plan, &c);
            for v in vertices(&frame, placed(&frame, Affine3A::IDENTITY)) {
                let section = (v.x / hw).powi(2) + (v.y / crown).powi(2);
                assert!(
                    v.z >= lip || v.y <= 0.0 || section >= 1.0,
                    "{what}: the screen frame draws {v}, {} m behind the dash at z {lip} \
                     and inside the scuttle's section there ({section:.3} of it)",
                    lip - v.z
                );
            }
        }
    }

    /// The column's seated end stays inside the car (#1723): run on past its
    /// foot into the footwell floor so the column is fixed to the body, every
    /// vertex the mesher draws for it below the datum lies within the body's
    /// outer section at its station - in the floor's wall, or the footwell
    /// over it - never out through the tub's underside.
    #[test]
    fn the_column_is_seated_in_the_floor_and_buried_there() {
        let c = skiff_colours(&PartCtx::for_seed(0));
        for (plan, what) in plans() {
            let parts = steering(&plan, &c, plan.seat_z());
            let column = &parts[0];
            for v in vertices(column, placed(column, Affine3A::IDENTITY)) {
                let (hw, crown) = (plan.half_width_at(v.z), plan.crown_at(v.z));
                let section = (v.x / hw).powi(2) + (v.y / crown).powi(2);
                assert!(
                    v.y >= 0.0 || section < 1.0,
                    "{what}: the column draws {v} outside the tub's skin at z {} \
                     ({section:.3} of its section)",
                    v.z
                );
            }
        }
    }

    /// The wheel is square to its column, looks up it at the seat and leans
    /// its top forward toward the screen (#1651) - read off the drawn tree:
    /// the rim's ring axis through every node above it, against the column's
    /// own two points.
    ///
    /// Before #1651 the wheel was a disc whose axis stood some 75 degrees off
    /// the column's on the hero, its top leaning back over the seat.
    #[test]
    fn the_wheel_is_square_to_its_column_and_faces_the_seat() {
        let c = skiff_colours(&PartCtx::for_seed(0));
        for (plan, what) in plans() {
            let parts = steering(&plan, &c, plan.seat_z());
            let (foot, end) = column(&parts);
            let along = (end - foot).normalize();
            assert!(
                along.y > 0.0 && along.z < 0.0,
                "{what}: the column does not rise aft toward the seat"
            );
            let (_, frame) = rim(&parts);
            let axis = frame.transform_vector3(Vec3::Y).normalize();
            assert!(
                axis.dot(along) > 0.1f32.to_radians().cos(),
                "{what}: the rim's axis {axis} is {:.2} degrees off the column's {along}",
                axis.angle_between(along).to_degrees()
            );
            // It stands on the column's line, past its end toward the seat.
            let centre = Vec3::from(frame.translation) - end;
            assert!(
                centre.dot(along) > 0.0 && centre.reject_from(along).length() < 1e-4,
                "{what}: the rim's centre is {centre} off the column's end, not up its line"
            );
            // And its top - the ring's highest point - leans toward the screen.
            let up = (Vec3::Y - axis * axis.dot(Vec3::Y)).normalize();
            assert!(
                up.z > 0.0,
                "{what}: the wheel's top leans back, toward the seat ({up})"
            );
        }
    }

    /// The wheel turns with the steering (#1653): the part that carries the
    /// rim spins about the column - the axis the rim rings - reading the
    /// car's turning about the car's up, as the front wheels do, the same way
    /// round as they do and [`STEERING_RATIO`] times as far, saturating at the
    /// same rate of turn. Before #1653 it stood still.
    #[test]
    fn the_wheel_turns_with_the_steering() {
        let c = skiff_colours(&PartCtx::for_seed(0));
        for (plan, what) in plans() {
            let parts = steering(&plan, &c, plan.seat_z());
            let (_, rim) = rim(&parts);
            let ring = rim.transform_vector3(Vec3::Y).normalize();
            let hub = parts
                .iter()
                .find(|g| g.spin.is_some())
                .expect("a part of the steering turns");
            let spin = hub.spin.as_ref().expect("checked");
            let turns = placed(hub, Affine3A::IDENTITY)
                .transform_vector3(Vec3::from(spin.axis.0))
                .normalize();
            assert!(
                turns.dot(ring) > 0.1f32.to_radians().cos(),
                "{what}: it turns about {turns}, not the axis the rim rings, {ring}"
            );
            let [
                SpinTerm::Steer {
                    gain,
                    limit,
                    follow_yaw,
                },
            ] = spin.terms.as_slice()
            else {
                panic!(
                    "{what}: the wheel's spin is one steer term: {:?}",
                    spin.terms
                );
            };
            assert!(*follow_yaw, "{what}: a raked wheel must read the yaw");
            assert!(
                (gain.0 - STEERING_RATIO * STEER_GAIN).abs() < 1e-6 && gain.0 > 0.0,
                "{what}: gain {}",
                gain.0
            );
            assert!(
                (limit.0 / gain.0 - STEER_LIMIT_DEG / STEER_GAIN).abs() < 1e-4,
                "{what}: it saturates at {} deg/s, the front wheels at {}",
                limit.0 / gain.0,
                STEER_LIMIT_DEG / STEER_GAIN
            );
        }
    }

    /// The wheel stands inside the body's flank: in plan, no vertex of its
    /// rim is further out than the body's half-width at that vertex's own
    /// station (#1651). At 0.085 of the length - the disc's radius before
    /// #1651 - the wheel stood past the flank on every body, by as much as
    /// 0.015 of the length on the slimmest, which face-on is plain to see.
    #[test]
    fn the_wheel_stands_inside_the_bodys_flank() {
        let c = skiff_colours(&PartCtx::for_seed(0));
        for (plan, what) in plans() {
            let parts = steering(&plan, &c, plan.seat_z());
            let (g, frame) = rim(&parts);
            for v in vertices(g, frame) {
                let flank = plan.half_width_at(v.z);
                assert!(
                    v.x.abs() < flank,
                    "{what}: the rim draws {v}, {} m outside the flank at z {}",
                    v.x.abs() - flank,
                    v.z
                );
            }
        }
    }
}
