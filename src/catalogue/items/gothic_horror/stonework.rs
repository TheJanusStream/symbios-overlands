//! How the drowned parish builds in stone (#972): walls with traceried
//! windows and stepped portals, roses, buttresses, flyers, pinnacles with
//! crockets, spires, parapets, arcades. All of it is cut into a
//! [`Tracery`]: front toward -Z, X along the wall, and a wall's own face the
//! plane the caller names.

use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, PI, TAU};

use crate::catalogue::items::util::{id_quat, quat_mul, quat_x, quat_y, quat_z, turned};

use super::coats::Coat;
use super::ironwork::{hinge, scroll};
use super::tracery::{Arch, P, Tracery, foil, moved, ring, spun};

// ---------------------------------------------------------------------------
// Windows
// ---------------------------------------------------------------------------

/// The arch of a light with a cusp on either side: a trefoiled head.
fn cusped(arch: Arch, sill: f32) -> Vec<P> {
    let head = arch.head(4);
    let mut outline = vec![[-arch.half, sill], [arch.half, sill]];
    let depth = arch.half * 0.36;
    for (i, &p) in head.iter().enumerate() {
        // Half way up each side the stone comes in to a point.
        if i == 2 || i == 6 {
            let e = if i == 2 { 1.0 } else { -1.0 };
            let [a, b] = [head[i - 1], head[i + 1]];
            let toward = |q: P, u: f32| [0, 1].map(|k| p[k] + (q[k] - p[k]) * u);
            outline.push(toward(a, 0.45));
            outline.push([p[0] - e * depth, p[1] - depth * 0.25]);
            outline.push(toward(b, 0.45));
        } else {
            outline.push(p);
        }
    }
    outline
}

/// An opening's outline from the foot of one jamb over its head to the
/// other's.
pub(super) fn sides(opening: &[P]) -> Vec<P> {
    [&opening[1..], &opening[..1]].concat()
}

/// A pointed window: one, two or three lights under foils, stained glass
/// behind the tracery, a hood over it.
#[derive(Clone, Copy)]
pub(super) struct Window {
    pub arch: Arch,
    pub sill: f32,
    pub lights: usize,
    /// How far back the tracery stands from the wall's face.
    pub deep: f32,
    /// The ground of its glass and the colour of its medallions; none is an
    /// empty window.
    pub glass: Option<[Coat; 2]>,
}

impl Window {
    /// The hole it needs in its wall, moved to `x`.
    pub fn hole(self, x: f32) -> Vec<P> {
        moved(&self.arch.opening(self.sill, 5), [x, 0.0])
    }

    /// What its tracery is pierced with.
    fn holes(self) -> Vec<Vec<P>> {
        let w = self.arch.half;
        let rim = 0.10 * w.max(0.35);
        let bar = 0.085 * w.max(0.35);
        let n = self.lights as f32;
        let inner = w - rim;
        let half = (2.0 * inner - (n - 1.0) * bar) / (2.0 * n);
        let sill = self.sill + rim;
        let mut holes = Vec::new();
        for i in 0..self.lights {
            let x = -inner + half + i as f32 * (2.0 * half + bar);
            // The middle one of three goes higher.
            let mid = self.lights == 3 && i == 1;
            let drop = match self.lights {
                1 => 0.0,
                2 => w * 0.10,
                _ if mid => -w * 0.18,
                _ => w * 0.22,
            };
            let light = if self.lights == 1 {
                self.arch.inset(rim)
            } else {
                Arch {
                    half,
                    spring: self.arch.spring - drop,
                    sharp: 1.05,
                }
            };
            holes.push(moved(&cusped(light, sill), [x, 0.0]));
        }
        let apex = self.arch.apex();
        match self.lights {
            1 => {}
            2 => {
                let r = w * 0.36;
                let y = apex - w * 0.80;
                holes.push(foil([0.0, y], r, 4, 4, FRAC_PI_4));
            }
            _ => {
                let light = w * 0.62;
                holes.push(foil([0.0, apex - w * 0.62], w * 0.27, 4, 4, FRAC_PI_4));
                for e in [-1.0, 1.0] {
                    let at = [e * w * 0.44, self.arch.spring + light * 0.98 - w * 0.05];
                    holes.push(foil(at, w * 0.18, 3, 4, FRAC_PI_2));
                }
            }
        }
        holes
    }

    /// Its tracery, glass, hood and sill, for a wall whose face is the plane
    /// z = 0.
    pub fn tracery(self) -> Tracery {
        let mut t = Tracery::new();
        let outline = self.arch.opening(self.sill, 5);
        let holes = self.holes();
        let z = self.deep;
        // Its edge lies in the wall.
        let wide = self.arch.inset(-0.015).opening(self.sill - 0.015, 5);
        t.pierced(Coat::Trim, &wide, &holes, z);
        match self.glass {
            None => t.pierced(Coat::Trim, &wide, &holes, z + 0.10),
            Some([ground, _]) => t.plate(ground, &wide, z + 0.086),
        }
        // Every opening's inside and glass; two lights that are alike are
        // one, cut once.
        let mut first = None;
        for (i, hole) in holes.iter().enumerate() {
            let [mut low, mut high] = [[f32::MAX; 2], [f32::MIN; 2]];
            for p in hole {
                for k in 0..2 {
                    low[k] = low[k].min(p[k]);
                    high[k] = high[k].max(p[k]);
                }
            }
            let x = (low[0] + high[0]) / 2.0;
            let middle = self.lights == 3 && i == 1;
            let motif = match first {
                Some(light) if i < self.lights && !middle => light,
                _ => {
                    let mut inside = Tracery::new();
                    inside.reveal(Coat::Trim, &moved(hole, [-x, 0.0]), [z, z + 0.10], true);
                    if let Some([_, sign]) = self.glass {
                        let size = [(high[0] - low[0]) / 2.0, low[1], high[1]];
                        glaze(&mut inside, size, i >= self.lights, z + 0.086, sign);
                    }
                    t.motif(inside)
                }
            };
            first = first.or(Some(motif));
            t.set(motif, [x, 0.0, 0.0], id_quat());
        }
        // The hood, on its two stops, and the sill.
        let w = self.arch.half;
        let hood = self.arch.inset(-0.07 - 0.06 * w);
        let mut path = hood.head(6);
        path.insert(0, [hood.half, self.arch.spring - 0.25 * w]);
        path.push([-hood.half, self.arch.spring - 0.25 * w]);
        t.roll(Coat::Trim, &path, 0.075 + 0.05 * w, -0.005, false);
        for e in [-1.0, 1.0] {
            let stop = 0.11 + 0.08 * w;
            t.spike(
                Coat::Carved,
                [stop, stop * 1.2, stop],
                [
                    e * hood.half,
                    self.arch.spring - 0.25 * w + stop * 0.35,
                    0.0,
                ],
                quat_x(PI),
                0.55,
            );
        }
        t.roll(Coat::Trim, &sides(&outline), 0.05 + 0.03 * w, 0.012, false);
        let h = 0.10 + 0.05 * w;
        t.block_turned(
            Coat::Trim,
            [2.0 * w + 0.26 * w + 0.12, h, z + 0.20],
            [0.0, self.sill - h * 0.35, z * 0.42 - 0.06],
            quat_x(-0.28),
        );
        t
    }
}

/// What is painted on the glass of an opening round X = 0, `half` to either
/// side and from `low` to `high`: up a light a row of medallions by turns
/// round and pointed, an iron bar over each; one in the eye of a foil.
fn glaze(t: &mut Tracery, [half, low, high]: [f32; 3], eye: bool, z: f32, sign: Coat) {
    if eye {
        let y = (low + high) / 2.0;
        t.plate(sign, &ring([0.0, y], half * 1.05, 8), z - 0.012);
        t.plate(Coat::Amber, &ring([0.0, y], half * 0.42, 8), z - 0.024);
        return;
    }
    let step = half * 1.9;
    let n = ((high - low) / step).floor().max(1.0) as usize;
    for k in 0..n {
        let at = [0.0, low + step * (k as f32 + 0.5)];
        let (r, sides) = if k % 2 == 0 {
            (half * 0.72, 10)
        } else {
            (half * 0.92, 4)
        };
        t.plate(sign, &spun_ring(at, r, sides), z - 0.012);
        t.plate(Coat::Amber, &spun_ring(at, r * 0.45, sides), z - 0.024);
        t.block(
            Coat::Iron,
            [2.0 * half + 0.04, 0.022, 0.022],
            [0.0, low + step * (k + 1) as f32, z - 0.02],
        );
    }
}

/// A ring whose first corner is at its top.
fn spun_ring(at: P, r: f32, n: usize) -> Vec<P> {
    let turn = FRAC_PI_2 - PI / n as f32;
    moved(&spun(&ring([0.0; 2], r, n), 1.0, turn), at)
}

/// A rose window of radius `r` round the origin, for a wall whose face is
/// the plane z = 0 with a round hole of that size: twelve petals round an
/// eye, a trefoil between each two, ruby, cobalt and amber behind them.
pub(super) fn rose_window(r: f32, deep: f32) -> Tracery {
    let mut t = Tracery::new();
    const N: usize = 12;
    let eye = foil([0.0; 2], r * 0.17, 6, 2, 0.0);
    // Petal and trefoil come back twelve times: their insides are cut once.
    let sides = [deep, deep + 0.12];
    let mut inside = Tracery::new();
    let petal: [P; 7] = [
        [0.235, 0.0],
        [0.36, 0.058],
        [0.53, 0.112],
        [0.62, 0.095],
        [0.70, 0.0],
        [0.62, -0.095],
        [0.53, -0.112],
    ];
    let turn = |i: f32| TAU * i / N as f32;
    inside.reveal(Coat::Trim, &spun(&petal, r, 0.0), sides, true);
    let between = spun(
        &foil([r * 0.815, 0.0], r * 0.115, 3, 2, 0.0),
        1.0,
        turn(0.5),
    );
    inside.reveal(Coat::Trim, &between, sides, true);
    let inside = t.motif(inside);
    for i in 0..N {
        t.set(inside, [0.0; 3], quat_z(turn(i as f32)));
    }
    // The sheet comes back as well: a sixth of it, cut through the middle of
    // two petals, with a whole petal and two trefoils in it.
    let on = |i: f32, u: f32| [r * u * turn(i).cos(), r * u * turn(i).sin()];
    let mut sixth = vec![eye[2], eye[1]];
    sixth.extend(petal[..5].iter().map(|p| [r * p[0], r * p[1]]));
    sixth.extend((0..5).map(|k| on(k as f32 / 2.0, 1.012)));
    let last = spun(&petal, r, turn(2.0));
    sixth.extend([4, 5, 6, 0].map(|k| last[k]));
    sixth.push(eye[3]);
    let mut holes = vec![spun(&petal, r, turn(1.0))];
    holes.extend([0.5, 1.5].map(|i| foil(on(i, 0.815), r * 0.115, 3, 2, turn(i))));
    let mut sheet = Tracery::new();
    sheet.pierced(Coat::Trim, &sixth, &holes, deep);
    let sheet = t.motif(sheet);
    for i in 0..N / 2 {
        let z = -0.0015 * (i % 2) as f32;
        t.set(sheet, [0.0, 0.0, z], quat_z(turn(2.0 * i as f32)));
    }
    t.reveal(Coat::Trim, &eye, sides, true);
    let z = deep + 0.096;
    // Behind each petal a wedge, by turns ruby and cobalt; amber at its tip,
    // and the other colour in the trefoils.
    for i in 0..N {
        let [a, b] = [turn(i as f32 - 0.5), turn(i as f32 + 0.5)];
        let at = |a: f32, u: f32| [r * u * a.cos(), r * u * a.sin()];
        let colours = [Coat::Ruby, Coat::Cobalt];
        // Panes that meet lie a hair apart in depth.
        let z = z + 0.002 * (i % 2) as f32;
        t.plate(
            colours[i % 2],
            &[at(a, 0.2), at(a, 0.58), at(b, 0.58), at(b, 0.2)],
            z,
        );
        t.plate(
            Coat::Amber,
            &[at(a, 0.58), at(a, 0.72), at(b, 0.72), at(b, 0.58)],
            z + 0.004,
        );
        let [a, b] = [turn(i as f32), turn(i as f32 + 1.0)];
        t.plate(
            colours[(i / 3) % 2],
            &[
                at(a, 0.72),
                at(a, 1.0),
                at((a + b) / 2.0, 1.03),
                at(b, 1.0),
                at(b, 0.72),
            ],
            z + 0.008,
        );
    }
    t.plate(Coat::Amber, &ring([0.0; 2], r * 0.21, 12), z - 0.003);
    // Mouldings: round the eye, round the whole, and one proud of the wall.
    t.roll(
        Coat::Trim,
        &ring([0.0; 2], r * 0.205, 12),
        r * 0.045,
        deep,
        true,
    );
    t.roll(
        Coat::Trim,
        &ring([0.0; 2], r * 0.99, 24),
        r * 0.07,
        deep * 0.45,
        true,
    );
    t.roll(
        Coat::Trim,
        &ring([0.0; 2], r * 1.10, 24),
        r * 0.09,
        0.0,
        true,
    );
    // Little leaves set round its rim.
    let mut leaf = Tracery::new();
    leaf.spike(
        Coat::Trim,
        [r * 0.10, r * 0.13, r * 0.09],
        [0.0; 3],
        quat_x(-0.35),
        0.65,
    );
    let leaf = t.motif(leaf);
    for i in 0..16 {
        let a = TAU * i as f32 / 16.0;
        t.set(
            leaf,
            [-r * 1.12 * a.sin(), r * 1.12 * a.cos(), -0.01],
            quat_z(a),
        );
    }
    t
}

// ---------------------------------------------------------------------------
// Portals
// ---------------------------------------------------------------------------

/// A pointed portal cut into a wall in steps, oxblood doors at its end.
#[derive(Clone, Copy)]
pub(super) struct Portal {
    /// Its outermost arch.
    pub arch: Arch,
    /// How many steps, how far each comes in and goes back.
    pub steps: usize,
    pub inward: f32,
    pub back: f32,
}

impl Portal {
    /// The arch its doors fill, and how deep they stand.
    pub fn mouth(self) -> (Arch, f32) {
        let n = self.steps as f32;
        (self.arch.inset(self.inward * n), self.back * n)
    }

    /// The steps for a wall whose face is z = 0, its sill at y = 0.
    pub fn orders(self) -> Tracery {
        let mut t = Tracery::new();
        for k in 0..self.steps {
            let arch = self.arch.inset(self.inward * k as f32);
            let z = self.back * k as f32;
            let outline = arch.opening(0.0, 6);
            t.reveal(
                Coat::Stone,
                &sides(&outline),
                [z, z + self.back + 0.02],
                false,
            );
            t.plate(
                Coat::Trim,
                &arch.inset(-0.01).band(self.inward + 0.01, 0.0, 6),
                z + self.back,
            );
            // A roll on the edge of the step, a shaft and its capital under it.
            let edge = arch.inset(self.inward * 0.5);
            t.roll(
                Coat::Trim,
                &edge.head(6),
                self.inward * 0.36,
                z + self.back,
                false,
            );
            for e in [-1.0, 1.0] {
                let x = e * edge.half;
                let w = self.inward * 0.50;
                let zed = z + self.back - 0.02;
                t.strut(
                    Coat::Trim,
                    [x, 0.10, zed],
                    [x, arch.spring - 0.04, zed],
                    [w * 0.62, w * 0.62],
                    FRAC_PI_4,
                    0.0,
                );
                t.block(Coat::Trim, [w, 0.16, w], [x, 0.08, zed]);
                t.spike(
                    Coat::Carved,
                    [w * 1.2, w * 1.15, w * 1.2],
                    [x, arch.spring + 0.02, zed],
                    quat_x(PI),
                    0.45,
                );
            }
        }
        t
    }
}

/// One leaf of a pointed door, hung at the origin and reaching along +X to
/// the side `e`, its foot at y = 0: oxblood boards, two scrolled hinges, a
/// ring.
pub(super) fn door_leaf(arch: Arch, e: f32) -> Tracery {
    door_of(Coat::Oxblood(0.18), arch, e)
}

/// The same leaf in `coat`.
pub(super) fn door_of(coat: Coat, arch: Arch, e: f32) -> Tracery {
    let mut t = Tracery::new();
    // Half the opening, its hanging stile on the jamb.
    let mut outline = vec![[arch.half, 0.0]];
    outline.extend(arch.head(6).into_iter().take(7));
    outline.push([0.0, 0.0]);
    let outline: Vec<P> = outline
        .into_iter()
        .map(|[x, y]| [e * (arch.half - x), y])
        .collect();
    let outline = if e > 0.0 {
        outline.into_iter().rev().collect()
    } else {
        outline
    };
    t.cut(coat, &outline, [0.0, 0.07]);
    for y in [0.18, 0.72] {
        t.add(
            hinge(e, arch.half * 0.86),
            [e * 0.02, arch.spring * y + 0.12, -0.002],
            id_quat(),
        );
    }
    let at = [e * arch.half * 0.84, arch.spring * 0.47];
    t.bars(Coat::Iron, &ring(at, 0.075, 8), [0.018, 0.02], -0.018, true);
    t
}

// ---------------------------------------------------------------------------
// What stands up
// ---------------------------------------------------------------------------

/// A crocket: a bud of stone leaning out along -Z from the origin.
fn crocket(coat: Coat, size: f32) -> Tracery {
    let mut t = Tracery::new();
    t.spike(
        coat,
        [size * 0.55, size, size * 0.5],
        [0.0, -size * 0.1, size * 0.2],
        quat_x(-1.0),
        0.25,
    );
    t.spike(
        coat,
        [size * 0.75, size * 0.5, size * 0.6],
        [0.0, size * 0.42, -size * 0.55],
        quat_x(-0.2),
        0.6,
    );
    t
}

/// A fleuron on the origin, `h` high: a stem, four leaves, a bud.
pub(super) fn finial(coat: Coat, h: f32) -> Tracery {
    let mut t = Tracery::new();
    t.block(coat, [h * 0.16, h * 0.9, h * 0.16], [0.0, h * 0.40, 0.0]);
    t.block_turned(
        coat,
        [h * 0.30, h * 0.08, h * 0.30],
        [0.0, h * 0.16, 0.0],
        quat_y(FRAC_PI_4),
    );
    let bud = t.motif(crocket(coat, h * 0.36));
    for k in 0..4 {
        // Leaves that face away from each other do not share their sides.
        let turn = k as f32 * (FRAC_PI_2 + 0.02);
        t.set(bud, [0.0, h * 0.42, 0.0], quat_y(turn));
    }
    t.spike(
        coat,
        [h * 0.26, h * 0.40, h * 0.26],
        [0.0, h * 0.68, 0.0],
        quat_y(FRAC_PI_4),
        0.85,
    );
    t
}

/// A needle of four sides on the origin, `w` wide and `h` high, `n` crockets
/// up each of its corners, and a finial.
pub(super) fn needle(coat: Coat, trim: Coat, w: f32, h: f32, n: usize) -> Tracery {
    let mut t = Tracery::new();
    const TOP: f32 = 0.90;
    t.spike(coat, [w, h, w], [0.0; 3], id_quat(), TOP);
    let mut corner = Tracery::new();
    let bud = corner.motif(crocket(trim, (w * 0.30).max(0.05).min(0.14 + w * 0.05)));
    for i in 0..n {
        let u = (i as f32 + 0.6) / (n as f32 + 0.4);
        let out = w * 0.5 * std::f32::consts::SQRT_2 * (1.0 - TOP * u);
        corner.set(bud, [0.0, h * u, -out * 0.94], id_quat());
    }
    let corner = t.motif(corner);
    for k in 0..4 {
        t.set(corner, [0.0; 3], quat_y(FRAC_PI_4 + k as f32 * FRAC_PI_2));
    }
    let tip = (w * 0.75).clamp(0.12, 0.95);
    t.add(finial(trim, tip), [0.0, h - tip * 0.18, 0.0], id_quat());
    t
}

/// A pinnacle on the origin: a square shaft `w` wide with a gablet on each
/// side and a crocketed needle over them, `h` high in all.
pub(super) fn pinnacle(w: f32, h: f32) -> Tracery {
    let mut t = Tracery::new();
    let shaft = h * 0.34;
    t.block(Coat::Stone, [w, shaft, w], [0.0, shaft / 2.0, 0.0]);
    t.block(
        Coat::Trim,
        [w * 1.22, w * 0.16, w * 1.22],
        [0.0, w * 0.06, 0.0],
    );
    let mut gable = Tracery::new();
    gable.cut(
        Coat::Trim,
        &[
            [-w * 0.60, shaft - w * 0.10],
            [w * 0.60, shaft - w * 0.10],
            [0.0, shaft + w * 1.05],
        ],
        [-w * 0.60, -w * 0.42],
    );
    gable.plate(
        Coat::Dark,
        &moved(
            &Arch {
                half: w * 0.24,
                spring: 0.0,
                sharp: 1.1,
            }
            .opening(-shaft * 0.62, 3),
            [0.0, shaft * 0.72],
        ),
        -w * 0.507,
    );
    let gable = t.motif(gable);
    for k in 0..4 {
        t.set(gable, [0.0; 3], quat_y(k as f32 * FRAC_PI_2));
    }
    let rows = if h > 2.2 { 4 } else { 3 };
    t.add(
        needle(Coat::Trim, Coat::Trim, w * 0.90, h - shaft - w * 0.4, rows),
        [0.0, shaft, 0.0],
        id_quat(),
    );
    t
}

/// A buttress against a wall whose face is z = 0, `w` wide and `h` high:
/// it stands out by each of `out` in turn, a weathered slope at every
/// set-back.
pub(super) fn buttress(w: f32, h: f32, out: &[f32]) -> Tracery {
    let mut t = Tracery::new();
    let n = out.len() as f32;
    let mut y = -0.3;
    for (k, &d) in out.iter().enumerate() {
        let top = h * (k as f32 + 1.0) / n;
        let w = w - 0.03 * k as f32;
        // No two stages end in one plane at the back.
        let back = 0.2 - 0.005 * k as f32;
        t.solid(
            Coat::Stone,
            [w, top - y, d + back],
            [0.0, (top + y) / 2.0, (back - d) / 2.0],
        );
        let next = out.get(k + 1).copied().unwrap_or(0.0);
        let run = d - next;
        let rise = run * 1.7;
        t.strut(
            Coat::Trim,
            [0.0, top - 0.03, -d - 0.04],
            [0.0, top + rise, -next + 0.03],
            [w + 0.10, 0.10],
            0.0,
            0.0,
        );
        t.block(
            Coat::Stone,
            [w - 0.02, rise * 0.5, run * 0.55 + 0.1],
            [0.0, top + rise * 0.22, 0.05 - next - run * 0.24],
        );
        y = top - 0.02;
    }
    t.block(
        Coat::Trim,
        [w + 0.12, 0.16, out[0] + 0.12],
        [0.0, h * 0.10, -out[0] / 2.0],
    );
    t
}

/// A flying buttress in the plane of X and Y: from the wall at x = 0, its
/// head at `high`, down to a pier at x = `run`, its head there at `low`.
/// Its underside is a quarter of an arch and a quatrefoil opens it.
pub(super) fn flyer(run: f32, [high, low]: [f32; 2], thick: f32) -> Tracery {
    let mut t = Tracery::new();
    let deep = 0.34;
    let foot = low - 1.15 * run;
    let mut outline: Vec<P> = vec![[run + 0.05, foot], [run + 0.05, low], [-0.05, high]];
    let n = 7;
    outline.push([-0.05, high - deep]);
    for i in 1..n {
        let a = FRAC_PI_2 * i as f32 / n as f32;
        outline.push([run * 0.97 * a.sin(), foot + (high - deep - foot) * a.cos()]);
    }
    outline.push([run * 0.97, foot]);
    let eye = {
        // The widest place between the arch and the slope.
        let x = run * 0.76;
        let top = high + (low - high) * 0.76 - 0.05;
        let under = foot + (high - deep - foot) * (1.0 - 0.76_f32.powi(2) * 1.06).max(0.0).sqrt();
        let r = ((top - under) * 0.22).min(run * 0.14);
        foil([x, (top + under) / 2.0], r, 4, 3, FRAC_PI_4)
    };
    t.cut_with(Coat::Stone, &outline, &[eye], [-thick / 2.0, thick / 2.0]);
    t.strut(
        Coat::Trim,
        [-0.05, high + 0.02, 0.0],
        [run + 0.12, low + 0.02 - 0.12 * (high - low) / run, 0.0],
        [0.13, thick + 0.14],
        0.0,
        0.0,
    );
    let bud = t.motif(crocket(Coat::Trim, 0.24));
    let slope = ((high - low) / run).atan();
    for i in 0..4 {
        let u = (i as f32 + 0.5) / 4.0;
        t.set(
            bud,
            [run * u, high + (low - high) * u + 0.10, 0.0],
            quat_mul(quat_y(-FRAC_PI_2), quat_x(-slope * 0.6)),
        );
    }
    t
}

/// A star-shaped spire on the origin, `w` wide and `h` high: two needles of
/// four sides turned through one another, crockets up the larger one, a
/// gabled light on each side at its foot.
pub(super) fn spire(coat: Coat, w: f32, h: f32, n: usize) -> Tracery {
    let mut t = needle(coat, Coat::Trim, w, h, n);
    t.spike(
        coat,
        [w * 0.86, h * 0.97, w * 0.86],
        [0.0; 3],
        quat_y(FRAC_PI_4),
        0.93,
    );
    // The lights of its foot.
    let mut light = Tracery::new();
    let (half, tall) = (w * 0.13, h * 0.10);
    let arch = Arch {
        half,
        spring: tall,
        sharp: 1.15,
    };
    let gable: Vec<P> = vec![
        [-half * 1.5, 0.0],
        [half * 1.5, 0.0],
        [half * 1.5, tall * 1.05],
        [0.0, tall * 1.05 + half * 3.6],
        [-half * 1.5, tall * 1.05],
    ];
    light.cut_with(
        Coat::Trim,
        &gable,
        &[arch.opening(tall * 0.12, 3)],
        [0.0, w * 0.07],
    );
    light.plate(Coat::Amber, &arch.opening(0.05, 3), w * 0.055);
    light.block(
        Coat::Trim,
        [half * 2.8, tall * 0.98, w * 0.34],
        [0.0, tall * 0.5, w * 0.25],
    );
    light.add(
        finial(Coat::Trim, half * 1.8),
        [0.0, tall * 1.05 + half * 3.4, w * 0.035],
        id_quat(),
    );
    let light = t.motif(light);
    for k in 0..4 {
        let turn = quat_y(k as f32 * FRAC_PI_2);
        let at = turned(turn, [0.0, h * 0.035, -w * 0.50]);
        t.set(light, at, turn);
    }
    t
}

// ---------------------------------------------------------------------------
// Runs
// ---------------------------------------------------------------------------

/// A row of `n` little pointed arches hanging from a course, `long` in the
/// middle of X and `h` high from y = 0 up, proud of the plane z = 0.
pub(super) fn arcade(long: f32, n: usize, h: f32) -> Tracery {
    let mut t = Tracery::new();
    let w = long / n as f32;
    let arch = Arch {
        half: w * 0.38,
        spring: h * 0.18,
        sharp: 1.0,
    };
    // Low heads, so that some of the band is left over their points.
    let low = (0.86 * h / arch.apex()).min(1.0);
    let mut under = vec![[-w / 2.0, 0.0], [-arch.half, 0.0]];
    let head = arch.head(2).into_iter().rev();
    under.extend(head.map(|[x, y]| [x, y * low]));
    under.extend([[arch.half, 0.0], [w / 2.0, 0.0]]);
    let mut bay = Tracery::new();
    let sides = [-0.07, 0.03];
    let inward: Vec<P> = under.iter().rev().copied().collect();
    bay.edge(Coat::Trim, &inward, sides);
    under.extend([[w / 2.0, h], [-w / 2.0, h]]);
    for z in sides {
        bay.plate(Coat::Trim, &under, z);
    }
    let bay = t.motif(bay);
    for i in 0..n {
        t.set(
            bay,
            [w * (i as f32 + 0.5) - long / 2.0, 0.0, 0.0],
            id_quat(),
        );
    }
    for e in [-1.0, 1.0] {
        let at = [e * (long / 2.0 - 0.011), h / 2.0, -0.02];
        t.block(Coat::Trim, [0.02, h - 0.02, 0.09], at);
    }
    t.block(
        Coat::Trim,
        [long + 0.06, h * 0.26, 0.20],
        [0.0, h * 1.06, -0.05],
    );
    t
}

/// A parapet pierced with quatrefoils, `long` in the middle of X and `h`
/// high from y = 0, `n` of them.
pub(super) fn parapet(long: f32, n: usize, h: f32) -> Tracery {
    let mut t = Tracery::new();
    let w = long / n as f32;
    let r = (h * 0.36).min(w * 0.40);
    let mut bay = Tracery::new();
    let outline = [[-w / 2.0, 0.0], [w / 2.0, 0.0], [w / 2.0, h], [-w / 2.0, h]];
    let eye = foil([0.0, h * 0.5], r, 4, 2, FRAC_PI_4);
    bay.wall(Coat::Trim, &outline, &[eye], [-0.06, 0.06]);
    let bay = t.motif(bay);
    for i in 0..n {
        t.set(
            bay,
            [w * (i as f32 + 0.5) - long / 2.0, 0.0, 0.0],
            id_quat(),
        );
    }
    t.block(Coat::Trim, [long + 0.02, 0.10, 0.22], [0.0, h + 0.03, 0.0]);
    t.block(Coat::Trim, [long, 0.09, 0.18], [0.0, 0.03, 0.0]);
    t
}

/// An iron cresting along X on a ridge, `long` metres, its foot at y = 0.
pub(super) fn cresting(long: f32, h: f32) -> Tracery {
    let mut t = Tracery::new();
    let n = (long / (h * 1.1)).round().max(2.0) as usize;
    let step = long / n as f32;
    let mut unit = Tracery::new();
    unit.add(
        super::ironwork::spear(h * 0.55),
        [0.0, h * 0.45, 0.0],
        id_quat(),
    );
    unit.block(Coat::Iron, [0.035, h * 0.5, 0.035], [0.0, h * 0.23, 0.0]);
    for e in [-1.0, 1.0] {
        unit.add(
            scroll(e, h * 0.62, 0.026),
            [e * 0.02, 0.0, 0.004 * e],
            id_quat(),
        );
    }
    let unit = t.motif(unit);
    t.block(Coat::Iron, [long, 0.05, 0.06], [0.0, 0.0, 0.0]);
    for i in 0..n {
        t.set(
            unit,
            [-long / 2.0 + step * (i as f32 + 0.5), 0.0, 0.0],
            id_quat(),
        );
    }
    t
}

/// A gable's two raking copings, from the eaves at (+-`half`, `eaves`) to
/// the point at `peak`, crockets up them and a finial on the point; `deep`
/// is its thickness round z = 0.
pub(super) fn rakes(half: f32, eaves: f32, peak: f32, deep: f32, crockets: usize) -> Tracery {
    let mut t = Tracery::new();
    let bud = t.motif(crocket(Coat::Trim, 0.13 + half * 0.045));
    let slope = ((peak - eaves) / half).atan();
    for (k, e) in [-1.0, 1.0].into_iter().enumerate() {
        let deep = deep - 0.01 * k as f32;
        t.strut(
            Coat::Trim,
            [e * (half + 0.10), eaves - 0.10 * slope.tan() + 0.02, 0.0],
            [0.0, peak + 0.02, 0.0],
            [0.17, deep],
            0.0,
            0.0,
        );
        for i in 0..crockets {
            let u = (i as f32 + 0.7) / (crockets as f32 + 0.4);
            let at = [
                e * half * (1.0 - u),
                eaves + (peak - eaves) * u + 0.10,
                -deep * 0.18,
            ];
            t.set(bud, at, quat_mul(quat_y(-e * FRAC_PI_2), quat_x(-0.35)));
        }
    }
    t.add(
        finial(Coat::Trim, 0.35 + half * 0.16),
        [0.0, peak - 0.02, 0.0],
        id_quat(),
    );
    t
}

/// One face of a building for a wall in the plane z = 0, `half` to either
/// side of X = 0 and from `foot` to `top`: a sheet of stone with its windows
/// in it, each at its own X.
pub(super) fn face(half: f32, [foot, top]: [f32; 2], windows: &[(f32, Window)]) -> Tracery {
    let mut t = Tracery::new();
    let outline = [[-half, foot], [half, foot], [half, top], [-half, top]];
    let holes: Vec<Vec<P>> = windows.iter().map(|&(x, window)| window.hole(x)).collect();
    t.pierced(Coat::Stone, &outline, &holes, 0.0);
    windows_in(&mut t, windows);
    t
}

/// The windows of a wall whose face is z = 0, their insides and tracery.
/// Windows of one width are one window, cut once.
pub(super) fn windows_in(t: &mut Tracery, windows: &[(f32, Window)]) {
    for (i, &(_, window)) in windows.iter().enumerate() {
        let alike = |other: &Window| other.arch.half == window.arch.half;
        if windows[..i].iter().any(|(_, other)| alike(other)) {
            continue;
        }
        let mut whole = window.tracery();
        whole.reveal(
            Coat::Stone,
            &window.hole(0.0),
            [0.0, window.deep + 0.02],
            true,
        );
        let motif = t.motif(whole);
        for &(x, _) in windows[i..].iter().filter(|(_, other)| alike(other)) {
            t.set(motif, [x, 0.0, 0.0], id_quat());
        }
    }
}
