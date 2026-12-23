//! Clifftop lighthouse - a resort secondary that leads a crest (#972). A
//! slender white tower with a coral ribbon wound round it, a gallery on
//! scalloped brackets and a glass room under a turquoise dome, in which the
//! great lens turns; its lamp is lit at every hour, as a lamp is. At its foot
//! the keeper has a pistachio villa with fretwork in its gable, and before
//! both a round belvedere looks out: a brass telescope, a bench, a parasol.
//!
//! Where the classical [lighthouse](crate::catalogue::items::ancient) is a
//! working beacon on a harbour mole, this one is kept for the view.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use bevy::math::Vec3;

use crate::catalogue::items::fx::light::{Lamp, lit};
use crate::catalogue::items::util::{
    boss, cut_round, firm, footing, id_quat, limb, nest, plus, quat_x, quat_y, slab, steady,
    turned, turning,
};
use crate::catalogue::{CatalogueEntry, Footprint, SitePreference, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::RESORT_BAND;
use super::beach::{bench, canopy, flag, lemonade, oleander, palm, pennants, strung, tub};
use super::coats::{CORAL, Coat, Hue, LEMON, TURQUOISE, WHITE};
use super::domes::{Swell, dome, finial, fringe, ring};
use super::figures::gull;
use super::icing::{
    Arch, Awning, Head, Icing, balustrade, basis, bound, column, door, knob, rail, scallops, shell,
    slope, steps, urn, verge, window,
};

/// Spacing circle the settlement keeps round the headland.
const CLEARANCE: f32 = 9.0;
/// Top of the white platform everything stands on.
const PAD: f32 = 0.45;
/// The platform: its half width, its front and its back; the belvedere's
/// middle and radius before it.
const HALF: f32 = 5.9;
const EDGE: [f32; 2] = [-2.3, 5.6];
const VIEW: [f32; 2] = [-1.1, -2.6];
const VIEW_R: f32 = 4.7;
/// Where the tower stands, how thick it is below and above, and how high its
/// wall goes.
const TOWER: [f32; 2] = [2.75, 2.10];
const FOOT_R: f32 = 2.05;
const HEAD_R: f32 = 1.22;
const HIGH: f32 = 15.6;
/// The faces of the tower, so that the ribbon lies flat on them.
const SIDES: usize = 24;
/// The gallery's floor and radius, the glass room's radius and height.
const GALLERY: f32 = PAD + HIGH + 0.95;
const GALLERY_R: f32 = 2.10;
const GLASS_R: f32 = 1.18;
const GLASS: f32 = 1.75;
/// The keeper's villa: its middle, its size, its walls' height.
const VILLA: [f32; 2] = [-3.05, 2.45];
const VILLA_SIZE: [f32; 2] = [4.6, 4.7];
const EAVES: f32 = PAD + 2.85;

/// How far the lamp lights down over its own lantern room (m): the gallery
/// and the lantern's glazing, not the cliff some twenty metres under it,
/// which no light reaches (#1923).
const LANTERN_LIGHT_M: f32 = 4.0;
/// How fast the lens turns (degrees a second): once round in twenty.
const LENS_DEG_S: f32 = 18.0;

pub struct ClifftopLighthouse;

impl CatalogueEntry for ClifftopLighthouse {
    fn slug(&self) -> &'static str {
        "clifftop_lighthouse"
    }
    fn name(&self) -> &'static str {
        "Clifftop Lighthouse"
    }
    fn description(&self) -> &'static str {
        "A white tower wound with a coral ribbon, its lens turning, a keeper's villa and a belvedere."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    /// Leads a settlement of its theme as its landmark (#1783).
    fn leads(&self) -> bool {
        true
    }
    /// The headland, high over the sea.
    fn site(&self) -> SitePreference {
        SitePreference::Crest
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::CoastalResort]
    }
    fn prosperity_band(&self) -> ProsperityBand {
        RESORT_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: CLEARANCE,
            min_spawn_dist: 48.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The tower's radius at `t` of its height.
fn girth(t: f32) -> f32 {
    FOOT_R + (HEAD_R - FOOT_R) * t.powf(0.80)
}

/// The ribbon: flat pieces, one to a face of the tower, climbing round it.
fn ribbon() -> Icing {
    const TURNS: f32 = 2.5;
    let n = (TURNS * SIDES as f32) as usize;
    let wide = 0.105;
    let climb = 0.86 / n as f32;
    let at = |i: usize, t: f32| {
        let a = TAU * i as f32 / SIDES as f32;
        let r = girth(t) + 0.022;
        Vec3::new(r * a.cos(), HIGH * t, r * a.sin())
    };
    let mut w = Icing::new();
    for i in 0..n {
        let t = 0.045 + climb * i as f32;
        let [a, b] = [at(i, t), at(i + 1, t + climb)];
        let [d, c] = [at(i, t + wide), at(i + 1, t + wide + climb)];
        // The tower's right is the piece's left: seen from without.
        let x = (a - b).normalize();
        let up = (c + d - a - b) / 2.0;
        let z = x.cross(up).normalize();
        let y = z.cross(x);
        let flat = |p: Vec3| [(p - b).dot(x), (p - b).dot(y)];
        w.sheet_turned(
            CORAL,
            &[flat(b), flat(a), flat(d), flat(c)],
            b.to_array(),
            basis(x.to_array(), y.to_array()),
        );
    }
    w
}

/// The tower up to its gallery.
fn tower() -> Vec<Generator> {
    let [x, z] = TOWER;
    let at = |y: f32| [x, y, z];
    let line: Vec<(f32, f32)> = std::iter::once((0.0, 0.0))
        .chain((0..=6).map(|i| {
            let t = i as f32 / 6.0;
            (girth(t), HIGH * t)
        }))
        .chain([(0.0, HIGH)])
        .collect();
    let mut parts = vec![
        firm(cut_round(
            &line,
            SIDES as u32,
            at(PAD - 0.01),
            Coat::Stucco(Hue::White),
        )),
        ribbon().part(at(PAD), id_quat()),
    ];
    // Its foot, and a wreath of shells round it.
    parts.push(firm(cut_round(
        &[
            (0.0, 0.0),
            (FOOT_R + 0.34, 0.0),
            (FOOT_R + 0.34, 0.60),
            (FOOT_R + 0.10, 0.80),
            (0.0, 0.80),
        ],
        SIDES as u32,
        at(PAD - 0.012),
        WHITE,
    )));
    let mut wreath = Icing::new();
    let mut one = Icing::new();
    one.set(
        &shell(0.25, 7, [Coat::Paint(Hue::Shell), WHITE], WHITE),
        [0.0, 0.20, -FOOT_R - 0.35],
        id_quat(),
    );
    wreath.round(&one, 12, PI / 12.0);
    parts.push(wreath.part(at(PAD), id_quat()));
    // The door to the belvedere, and windows that follow the stairs.
    let mut openings = Icing::new();
    openings.set(
        &door([0.94, 1.85], Head::Round, TURQUOISE),
        [0.0, 0.0, -FOOT_R - 0.35],
        id_quat(),
    );
    openings.block(
        Coat::Stucco(Hue::White),
        [1.50, 2.62, 0.46],
        [0.0, 1.31, -FOOT_R - 0.115],
    );
    openings.set(
        &shell(0.42, 9, [CORAL, WHITE], Coat::Gold),
        [0.0, 2.62, -FOOT_R - 0.22],
        id_quat(),
    );
    let pane = window([0.46, 0.72], Head::Round, 2, None);
    for (t, yaw) in [
        (0.29, 2.75),
        (0.43, -0.55),
        (0.60, 1.20),
        (0.76, -2.10),
        (0.90, 0.10),
    ] {
        let turn = quat_y(yaw);
        let near = turned(turn, [0.0, HIGH * t - 0.40, -girth(t) - 0.030]);
        openings.set(&pane, near, turn);
    }
    parts.push(openings.part(at(PAD), id_quat()));
    parts
}

/// The gallery, the glass room, the lens that turns in it, the dome.
fn lantern() -> Vec<Generator> {
    let [x, z] = TOWER;
    let at = |y: f32| [x, y, z];
    let mut parts = vec![firm(cut_round(
        &[
            (0.0, 0.0),
            (HEAD_R, 0.0),
            (HEAD_R + 0.10, 0.16),
            (HEAD_R + 0.34, 0.42),
            (GALLERY_R - 0.10, 0.76),
            (GALLERY_R, 0.80),
            (GALLERY_R, 0.97),
            (0.0, 0.97),
        ],
        32,
        at(GALLERY - 0.97),
        WHITE,
    ))];
    parts.push(fringe(
        at(GALLERY - 0.16),
        GALLERY_R + 0.01,
        0.24,
        32,
        [TURQUOISE, WHITE],
    ));
    let r = GALLERY_R - 0.12;
    const FENCE: usize = 10;
    let half = PI / FENCE as f32;
    let side = 2.0 * r * half.sin();
    let mut span = Icing::new();
    span.set(
        &balustrade(WHITE, side - 0.13, 0.92, false),
        [0.0, 0.0, -r * half.cos()],
        id_quat(),
    );
    let mut post = Icing::new();
    post.block(WHITE, [0.14, 0.98, 0.14], [0.0, 0.48, -r]);
    post.set(&knob(TURQUOISE, 0.085), [0.0, 1.05, -r], id_quat());
    let mut fence = Icing::new();
    fence.round(&span, FENCE, 0.0);
    fence.round(&post, FENCE, half);
    parts.push(fence.part(at(GALLERY), id_quat()));
    // The glass room: a sill, eight bars, bars across, no glass to dull it.
    parts.push(firm(cut_round(
        &[
            (0.0, 0.0),
            (GLASS_R + 0.10, 0.0),
            (GLASS_R + 0.10, 0.52),
            (0.0, 0.52),
        ],
        24,
        at(GALLERY - 0.01),
        Coat::Stucco(Hue::White),
    )));
    let sill = GALLERY + 0.50;
    let mut bars = Icing::new();
    let mut bar = Icing::new();
    bar.block(
        WHITE,
        [0.075, GLASS + 0.05, 0.075],
        [0.0, GLASS / 2.0, -GLASS_R],
    );
    let mut across = Icing::new();
    let step = PI / 8.0;
    let wide = 2.0 * GLASS_R * step.tan();
    for y in [0.04, GLASS * 0.5, GLASS - 0.04] {
        across.block(WHITE, [wide, 0.055, 0.050], [0.0, y, -GLASS_R * step.cos()]);
    }
    // The foot of the lamp, which stands still in the turning lens.
    bars.block(Coat::Brass, [0.11, 0.48, 0.11], [0.0, 0.20, 0.0]);
    bars.round(&bar, 8, 0.0);
    bars.round(&across, 8, step);
    parts.push(bars.part(at(sill), id_quat()));
    let eaves = sill + GLASS;
    parts.push(ring(at(eaves - 0.02), GLASS_R + 0.04, [0.30, 0.26], 28));
    parts.push(fringe(
        at(eaves + 0.10),
        GLASS_R + 0.32,
        0.20,
        24,
        [TURQUOISE, WHITE],
    ));
    parts.extend(dome(
        at(eaves + 0.22),
        [GLASS_R * 0.98, 1.85],
        Swell::Onion,
        28,
        8,
        Hue::Turquoise,
    ));
    // The lamp stands still in the lens that turns round it.
    let lamp = sill + 0.80;
    parts.push(lit(
        boss([0.30, 0.44, 0.30], [10, 16], at(lamp), Coat::Beam),
        Lamp::Bulb {
            over: LANTERN_LIGHT_M,
        },
    ));
    let hub = cut_round(
        &[
            (0.0, 0.0),
            (0.50, 0.0),
            (0.56, 0.06),
            (0.56, 0.13),
            (0.0, 0.16),
        ],
        20,
        at(sill - 0.02),
        Coat::Brass,
    );
    let mut lens = Icing::new();
    let mut panel = Icing::new();
    // A bull's eye: rings of prisms round a burning glass.
    for (i, high) in [-0.52_f32, -0.36, 0.36, 0.52].into_iter().enumerate() {
        let wide = 0.70 - 0.10 * (high.abs() - 0.30);
        panel.block_turned(
            Coat::Mirror,
            [wide, 0.10, 0.045],
            [0.0, high, -0.56 + 0.10 * (high.abs() - 0.30)],
            quat_x([0.5, 0.3, -0.3, -0.5][i]),
        );
    }
    let eye = crate::catalogue::items::steampunk::wrought::arc([0.0; 2], 0.20, [0.0, TAU], 11);
    panel.sheet(Coat::Beam, &eye[..10], -0.60);
    panel.strap(
        Coat::Mirror,
        &crate::catalogue::items::steampunk::wrought::arc([0.0; 2], 0.25, [0.0, TAU], 11),
        [0.07; 2],
        0.07,
        -0.57,
    );
    for e in [-1.0, 1.0] {
        panel.block(Coat::Brass, [0.040, 1.30, 0.050], [e * 0.36, 0.0, -0.50]);
    }
    // An arm behind the glass holds its rings.
    panel.block(Coat::Brass, [0.72, 0.035, 0.030], [0.0, 0.0, -0.540]);
    panel.block(Coat::Brass, [0.72, 0.045, 0.042], [0.0, 0.64, -0.50]);
    // The lower one rests on the hub.
    panel.block(Coat::Brass, [0.72, 0.090, 0.042], [0.0, -0.66, -0.50]);
    lens.round(&panel, 4, 0.0);
    parts.push(turning(
        hub,
        [0.0, 1.0, 0.0],
        steady(LENS_DEG_S),
        vec![lens.part(at(lamp), id_quat())],
    ));
    parts.extend(gull(plus(at(GALLERY + 0.92), [-1.55, 0.0, -1.05]), 2.0));
    parts
}

/// The keeper's villa, its gable to the front, and the arch that joins it to
/// the tower.
fn villa() -> Vec<Generator> {
    let [x, z] = VILLA;
    let [w, d] = VILLA_SIZE;
    let skin = Coat::Stucco(Hue::Pistachio);
    let high = EAVES - PAD;
    let rise = 1.95;
    let front = z - d / 2.0;
    let mut parts = vec![firm(slab(
        [w, high + 0.1, d],
        [x, PAD + high / 2.0, z],
        skin,
    ))];
    let mut trim = Icing::new();
    for z in [front - 0.002, z + d / 2.0 + 0.002] {
        trim.sheet(
            skin,
            &[
                [x - w / 2.0, EAVES - 0.02],
                [x + w / 2.0, EAVES - 0.02],
                [x, EAVES + rise],
            ],
            z,
        );
    }
    trim.block(WHITE, [w + 0.10, 0.36, d + 0.10], [x, PAD + 0.16, z]);
    trim.block(WHITE, [w + 0.07, 0.13, d + 0.07], [x, EAVES - 0.10, z]);
    for ex in [-1.0, 1.0] {
        for ez in [-1.0, 1.0] {
            trim.block(
                WHITE,
                [0.20, high - 0.1, 0.20],
                [x + ex * w / 2.0, PAD + high / 2.0, z + ez * d / 2.0],
            );
        }
    }
    parts.push(trim.here());
    let out = w / 2.0 + 0.42;
    let pitch = rise / (w / 2.0);
    let [z0, z1] = [front - 0.50, z + d / 2.0 + 0.40];
    for e in [-1.0, 1.0] {
        parts.push(firm(slope(
            [
                x + e * out,
                EAVES + rise - pitch * out + 0.12,
                (z0 + z1) / 2.0,
            ],
            [x, EAVES + rise + 0.12, (z0 + z1) / 2.0],
            [z1 - z0, 0.11],
            Coat::Scales(Hue::Coral),
        )));
    }
    let fret = verge(out, pitch * out, 0.16, [WHITE; 2]);
    parts.push(fret.part([x, EAVES + rise + 0.02, z0 - 0.02], id_quat()));
    parts.push(fret.part([x, EAVES + rise + 0.02, z1 + 0.02], quat_y(PI)));
    let mut crest = Icing::new();
    crest.block(
        WHITE,
        [0.18, 0.08, z1 - z0 + 0.08],
        [x, EAVES + rise + 0.13, (z0 + z1) / 2.0],
    );
    parts.push(crest.here());
    parts.push(finial([x, EAVES + rise + 0.14, z0], 0.56));
    // Its windows and doors.
    let glazed = window([0.84, 1.28], Head::Round, 2, Some(TURQUOISE));
    let mut w1 = Icing::new();
    let mut set = |what: &Icing, at: [f32; 3], yaw: f32| {
        w1.set(what, at, quat_y(yaw));
    };
    set(
        &door([0.98, 1.92], Head::Flat, CORAL),
        [x + 1.05, PAD, front],
        0.0,
    );
    set(&glazed, [x - 0.95, PAD + 0.62, front], 0.0);
    set(
        &window([0.62, 0.66], Head::Round, 2, None),
        [x, EAVES + 0.32, front],
        0.0,
    );
    set(&glazed, [x - w / 2.0, PAD + 0.62, z - 1.05], FRAC_PI_2);
    set(&glazed, [x - w / 2.0, PAD + 0.62, z + 1.10], FRAC_PI_2);
    set(&glazed, [x - 1.05, PAD + 0.62, z + d / 2.0], PI);
    set(
        &door([0.90, 1.85], Head::Flat, TURQUOISE),
        [x + 0.95, PAD, z + d / 2.0],
        PI,
    );
    set(
        &Awning {
            wide: 1.55,
            out: 0.90,
            fall: 0.40,
            skirt: 0.16,
            stripes: 7,
            coats: [Coat::Cloth(Hue::Lemon), Coat::Cloth(Hue::White)],
        }
        .draw(),
        [x + 1.05, PAD + 2.58, front - 0.03],
        0.0,
    );
    set(
        &Awning {
            wide: 1.45,
            out: 0.80,
            fall: 0.36,
            skirt: 0.16,
            stripes: 7,
            coats: [Coat::Cloth(Hue::Lemon), Coat::Cloth(Hue::White)],
        }
        .draw(),
        [x + 0.95, PAD + 2.48, z + d / 2.0 + 0.03],
        PI,
    );
    parts.push(w1.here());
    // The joining arch, a walk on it.
    let [x0, x1] = [x + w / 2.0, TOWER[0] - FOOT_R + 0.12];
    let long = x1 - x0;
    let mid = (x0 + x1) / 2.0;
    let mut join = Icing::new();
    join.set(
        &Arch {
            long,
            wide: long - 0.24,
            spring: 1.72,
            top: 2.70,
            thick: 0.22,
            head: Head::Foils(3),
        }
        .draw(WHITE, TURQUOISE),
        [0.0; 3],
        id_quat(),
    );
    join.set(
        &column(WHITE, 0.055, 1.74),
        [-long / 2.0 + 0.10, 0.0, 0.0],
        id_quat(),
    );
    join.set(
        &column(WHITE, 0.055, 1.74),
        [long / 2.0 - 0.10, 0.0, 0.0],
        id_quat(),
    );
    join.block(WHITE, [long + 0.02, 0.12, 0.40], [0.0, 2.75, 0.0]);
    join.set(
        &scallops(long, 0.13, 7, [WHITE; 2]),
        [0.0, 2.70, -0.205],
        id_quat(),
    );
    parts.push(join.part([mid, PAD, 1.10], id_quat()));
    // The chimney.
    let stack = [x - 1.15, z + 1.10];
    let top = EAVES + 2.35;
    parts.push(firm(slab(
        [0.50, 2.0, 0.50],
        [stack[0], top - 1.0, stack[1]],
        Coat::Stucco(Hue::White),
    )));
    let mut cap = Icing::new();
    cap.block(WHITE, [0.64, 0.09, 0.64], [0.0; 3]);
    cap.stump(
        TURQUOISE,
        [0.27, 0.36, 0.27],
        [0.0, 0.21, 0.0],
        id_quat(),
        0.25,
    );
    cap.block(TURQUOISE, [0.27, 0.05, 0.27], [0.0, 0.41, 0.0]);
    cap.block(Coat::Dark, [0.15, 0.05, 0.15], [0.0, 0.42, 0.0]);
    parts.push(cap.part([stack[0], top, stack[1]], id_quat()));
    parts
}

/// The platform and the belvedere, fenced.
fn platform() -> Vec<Generator> {
    let [z0, z1] = EDGE;
    let [vx, vz] = VIEW;
    let mut parts = vec![
        firm(slab(
            [2.0 * HALF, PAD, z1 - z0],
            [0.0, PAD / 2.0 - 0.004, (z0 + z1) / 2.0],
            Coat::Terrace,
        )),
        firm(cut_round(
            &[(0.0, 0.0), (VIEW_R, 0.0), (VIEW_R, PAD), (0.0, PAD)],
            40,
            [vx, 0.0, vz],
            Coat::Terrace,
        )),
        footing(2.0 * HALF, z1 - z0, [0.0, (z0 + z1) / 2.0], CLEARANCE),
        footing(6.2, 3.6, [vx, vz - 1.7], CLEARANCE),
    ];
    parts.push(cut_round(
        &[
            (VIEW_R - 0.3, -0.02),
            (VIEW_R + 0.05, -0.02),
            (VIEW_R + 0.05, 0.26),
            (VIEW_R + 0.11, 0.29),
            (VIEW_R + 0.11, 0.41),
            (VIEW_R - 0.3, 0.41),
        ],
        40,
        [vx, 0.0, vz],
        WHITE,
    ));
    let mut edge = Icing::new();
    for (long, [ax, down, az], yaw) in [
        (2.0 * HALF, [0.0, 0.0, z1 + 0.02], PI),
        (2.0 * HALF, [0.0, 0.0, z0 - 0.02], 0.0),
        (z1 - z0, [HALF + 0.02, 0.004, (z0 + z1) / 2.0], -FRAC_PI_2),
        (z1 - z0, [-HALF - 0.02, 0.004, (z0 + z1) / 2.0], FRAC_PI_2),
    ] {
        let mut side = Icing::new();
        // The sides' run a hair under the others' at the corners.
        side.block(
            WHITE,
            [long + 0.04 - down, 0.27, 0.05],
            [0.0, 0.125 - down, 0.0],
        );
        side.block(
            WHITE,
            [long + 0.12 - down, 0.12, 0.12],
            [0.0, 0.34 - down, 0.0],
        );
        edge.set(&side, [ax, 0.0, az], quat_y(yaw));
    }
    parts.push(edge.here());
    // The fence follows the belvedere, and closes the corners.
    let r = VIEW_R - 0.16;
    let sides = 16.0;
    let half = PI / sides;
    let chord = 2.0 * r * half.sin();
    let one = balustrade(WHITE, chord - 0.20, 0.90, false);
    let mut post = Icing::new();
    post.block(WHITE, [0.24, 0.98, 0.24], [0.0, 0.48, 0.0]);
    post.block(WHITE, [0.32, 0.07, 0.32], [0.0, 0.98, 0.0]);
    let mut fence = Icing::new();
    for i in -4..=4_i32 {
        let yaw = TAU * i as f32 / sides;
        let at = plus(
            turned(quat_y(yaw), [0.0, PAD, -r * half.cos()]),
            [vx, 0.0, vz],
        );
        fence.set(&one, at, quat_y(yaw));
        parts.push(rail(chord, 0.90, at, yaw));
    }
    for i in -5..=4_i32 {
        let yaw = TAU * (i as f32 + 0.5) / sides;
        let at = plus(turned(quat_y(yaw), [0.0, PAD, -r]), [vx, 0.0, vz]);
        fence.set(&post, at, quat_y(yaw));
        let on = plus(at, [0.0, 1.01, 0.0]);
        if i.rem_euclid(3) == 1 {
            fence.set(&urn(0.60, Some(CORAL)), on, quat_y(yaw));
        } else {
            fence.set(&knob(WHITE, 0.13), plus(on, [0.0, 0.10, 0.0]), quat_y(yaw));
        }
    }
    let x1 = vx + VIEW_R + 0.10;
    let long = HALF - x1 - 0.10;
    fence.set(
        &balustrade(WHITE, long, 0.90, true),
        [(x1 + HALF) / 2.0, PAD, z0 + 0.14],
        id_quat(),
    );
    parts.push(rail(long, 0.90, [(x1 + HALF) / 2.0, PAD, z0 + 0.14], 0.0));
    parts.push(fence.here());
    // One comes up from the right, or by the keeper's back door.
    parts.extend(steps(
        [HALF, PAD, -0.95],
        -FRAC_PI_2,
        1.9,
        1,
        0.42,
        [Coat::Stucco(Hue::White), Coat::Paint(Hue::Cream)],
    ));
    parts.extend(steps(
        [VILLA[0] + 0.95, PAD, z1],
        PI,
        1.5,
        1,
        0.40,
        [Coat::Stucco(Hue::White), Coat::Paint(Hue::Cream)],
    ));
    parts
}

/// What stands on the belvedere and about the villa.
fn grounds() -> Vec<Generator> {
    let [vx, vz] = VIEW;
    let mut parts = Vec::new();
    // The telescope, a little over the horizon.
    let glass = [vx, PAD, vz - 3.05];
    let mut stand = Icing::new();
    for turn in [0.5_f32, 2.6, 4.7] {
        let [s, c] = [turn.sin(), turn.cos()];
        stand.bar(
            TURQUOISE,
            [0.42 * c, 0.0, 0.42 * s],
            [0.05 * c, 1.16, 0.05 * s],
            0.042,
        );
        stand.bar(
            Coat::Brass,
            [0.24 * c, 0.50, 0.24 * s],
            [0.0, 0.50, 0.0],
            0.020,
        );
    }
    stand.set(&knob(Coat::Brass, 0.085), [0.0, 1.22, 0.0], id_quat());
    parts.push(stand.part(glass, id_quat()));
    let tube = |from: f32, to: f32, r: [f32; 2]| {
        let up = 0.12_f32;
        let on = |l: f32| plus(glass, [0.0, 1.34 + l * up.sin(), -l * up.cos()]);
        let [a, b] = [on(from), on(to)];
        limb(
            &[[a[0], a[1], a[2], r[0]], [b[0], b[1], b[2], r[1]]],
            [12, 2],
            Coat::Brass,
        )
    };
    parts.push(firm(tube(-0.42, 0.55, [0.062, 0.070])));
    parts.push(tube(0.50, 0.78, [0.092, 0.095]));
    parts.push(tube(-0.60, -0.38, [0.045, 0.050]));
    // A bench to either side, a table under a parasol.
    for (yaw, out) in [(0.92, 3.55), (-0.92, 3.55)] {
        let at = plus(turned(quat_y(yaw), [0.0, PAD, -out]), [vx, 0.0, vz]);
        parts.push(bench(1.6).part(at, quat_y(yaw)));
    }
    let table = [vx + 1.15, PAD, vz - 0.35];
    parts.push(firm(cut_round(
        &[
            (0.0, 0.0),
            (0.22, 0.0),
            (0.035, 0.07),
            (0.030, 0.68),
            (0.44, 0.71),
            (0.44, 0.75),
            (0.0, 0.75),
        ],
        18,
        table,
        WHITE,
    )));
    parts.push(limb(
        &[
            [table[0], PAD + 0.7, table[2], 0.024],
            [table[0], PAD + 2.42, table[2], 0.022],
        ],
        [8, 2],
        WHITE,
    ));
    parts.push(
        canopy(
            1.10,
            0.44,
            12,
            0.18,
            [Coat::Cloth(Hue::Aqua), Coat::Cloth(Hue::White)],
        )
        .part(plus(table, [0.0, 2.02, 0.0]), id_quat()),
    );
    parts.push(finial(plus(table, [0.0, 2.44, 0.0]), 0.22));
    parts.extend(lemonade(plus(table, [0.14, 0.75, -0.14])));
    // The signal mast, pennants from its head to the tower.
    let mast = [HALF - 0.55, PAD, 4.75];
    parts.push(limb(
        &[
            [mast[0], PAD - 0.05, mast[2], 0.070],
            [mast[0], 7.4, mast[2], 0.040],
        ],
        [8, 2],
        WHITE,
    ));
    parts.push(boss(
        [0.085; 3],
        [6, 10],
        [mast[0], 7.44, mast[2]],
        Coat::Gold,
    ));
    parts.push(flag(1.45, 0.95, [LEMON, CORAL]).part([mast[0], 7.25, mast[2]], quat_y(0.7)));
    let tie = turned(quat_y(PI + 0.82), [0.0, 0.0, -1.90]);
    parts.push(
        strung(
            [mast[0], 6.2, mast[2]],
            [TOWER[0] + tie[0] * 0.9, 8.6, TOWER[1] + tie[2] * 0.9],
            0.18,
            7,
            &pennants(0.20, 0.30),
        )
        .here(),
    );
    parts.extend(palm([-5.15, 0.25, 5.15], 6.4, 2.0, [-0.15, 0.10]));
    parts.push(
        oleander(0.55, 1.0, Coat::Bloom, 14).part([VILLA[0] - 0.95, PAD - 0.02, -0.40], id_quat()),
    );
    parts.extend(tub(
        [VILLA[0] + 1.95, PAD - 0.004, -0.38],
        0.27,
        CORAL,
        [0.42, 0.90],
    ));
    parts.extend(tub(
        [TOWER[0] + 1.10, PAD - 0.004, -0.85],
        0.27,
        CORAL,
        [0.42, 0.90],
    ));
    parts
}

fn build_tree() -> Generator {
    let mut parts = platform();
    parts.extend(tower());
    parts.extend(villa());
    parts.extend(grounds());
    let root = parts.remove(0);
    let mut above = lantern();
    // The lens turns: it stays a part of its own beside what is bound.
    let turns = above
        .iter()
        .position(|part| part.spin.is_some())
        .expect("a lens");
    let lens = above.remove(turns);
    parts.extend(above);
    let mut parts = bound(parts);
    parts.push(lens);
    let mut root = nest(root, parts);
    root.audio = super::fx::sea_breeze();
    root
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The lamp is lit at every hour; the windows only from dusk.
    #[test]
    fn the_lighthouse_keeps_its_lamp() {
        let built = ClifftopLighthouse.build("");
        assert!(crate::catalogue::items::util::glows(&built));
    }
}
