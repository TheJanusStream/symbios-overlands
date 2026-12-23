//! What the boomtown's carpenters turn, saw and hang (#972): porch posts
//! and their fretwork, boardwalks, doors and windows with their light, the
//! coal-oil lamp, the wheelwright's and the cooper's work.
//!
//! Every part faces the front (-Z) and is drawn but not solid until
//! [`firm`] makes it so. What is small and flat painted is made of boxes and
//! straight rods, for those [`bind`] packs away; a thing that comes back -
//! a post, a wheel's spokes, a barrel - is bound once and set down many
//! times.

use std::f32::consts::{FRAC_PI_2, FRAC_PI_4};

use crate::catalogue::items::fx::light::{Lamp, lit};
use crate::catalogue::items::util::{
    bind, boss, cuboid_tapered_xz, cushion, drum, firm, hoop, id_quat, limb, nest, plus, prim,
    quarter_turn, quat_mul, quat_x, quat_z, slab, tipped, tube, turns,
};
use crate::pds::Generator;

use super::coats::Coat;
use super::signs::cutout;

/// A straight round bar from `a` to `b`, `from` and `to` its thickness at
/// either end.
pub(super) fn rod(a: [f32; 3], b: [f32; 3], [from, to]: [f32; 2], coat: Coat) -> Generator {
    limb(
        &[[a[0], a[1], a[2], from], [b[0], b[1], b[2], to]],
        [10, 2],
        coat,
    )
}

/// A bent bar as a chain of straight ones, for small things that are bound.
pub(super) fn rods(stations: &[[f32; 4]], coat: Coat) -> Vec<Generator> {
    stations
        .windows(2)
        .map(|run| limb(run, [10, 2], coat))
        .collect()
}

// ---------------------------------------------------------------------------
// Porches
// ---------------------------------------------------------------------------

/// A turned porch post, `tall`, `wide` across its square ends, standing on
/// the origin: its rings are picked out in the second paint.
pub(super) fn turned_post(tall: f32, wide: f32, [paint, trim]: [Coat; 2]) -> Vec<Generator> {
    let (w, h) = (wide, tall);
    let at = |y: f32| [0.0, y, 0.0];
    let ring = |y: f32, r: f32| drum(r * w, 0.05, 14, at(y), trim);
    bind(vec![
        slab([w * 1.25, 0.10, w * 1.25], at(0.05), trim),
        slab([w, 0.75, w], at(0.47), paint),
        ring(0.89, 0.56),
        rod(at(0.90), at(1.05), [0.30 * w, 0.46 * w], paint),
        rod(at(1.04), at(h - 0.75), [0.46 * w, 0.32 * w], paint),
        ring(h - 0.74, 0.46),
        rod(at(h - 0.72), at(h - 0.60), [0.34 * w, 0.50 * w], paint),
        slab([w, 0.58, w], at(h - 0.31), paint),
        slab([w * 1.25, 0.06, w * 1.25], at(h - 0.03), trim),
    ])
}

/// The fretwork in a corner between a post and what it carries: sawn from
/// one board, `reach` along the beam and `drop` down the post, the corner at
/// `corner`; it opens toward `side` on X.
pub(super) fn fretwork(
    corner: [f32; 3],
    [reach, drop]: [f32; 2],
    side: f32,
    coat: Coat,
) -> Generator {
    const SAWN: [[f32; 2]; 14] = [
        [0.0, 0.0],
        [1.0, 0.0],
        [1.0, -0.10],
        [0.84, -0.11],
        [0.72, -0.24],
        [0.76, -0.38],
        [0.62, -0.50],
        [0.47, -0.45],
        [0.35, -0.55],
        [0.37, -0.70],
        [0.25, -0.79],
        [0.13, -0.88],
        [0.11, -1.0],
        [0.0, -1.0],
    ];
    // The street sees +X on its left.
    let mut outline = SAWN.map(|[x, y]| [-side * x * reach, y * drop]).to_vec();
    if side > 0.0 {
        outline.reverse();
    }
    cutout(&outline, corner, coat)
}

/// A balustrade of turned bars from `x0` to `x1` on X, or on Z when `along`
/// is 2; its foot at `at`.
pub(super) fn balustrade(
    at: [f32; 3],
    along: usize,
    [x0, x1]: [f32; 2],
    tall: f32,
    [paint, trim]: [Coat; 2],
) -> Vec<Generator> {
    let on = |s: f32, y: f32| {
        let mut spot = plus(at, [0.0, y, 0.0]);
        spot[along] += s;
        spot
    };
    let bar = |y: f32, size: [f32; 2], coat: Coat| {
        let mut all = [size[0]; 3];
        all[1] = size[1];
        all[along] = x1 - x0;
        slab(all, on((x0 + x1) / 2.0, y), coat)
    };
    let mut parts = vec![
        bar(tall - 0.03, [0.09, 0.06], trim),
        bar(0.10, [0.06, 0.06], trim),
    ];
    let count = ((x1 - x0) / 0.17).round().max(2.0) as usize;
    for i in 0..count {
        let s = x0 + (x1 - x0) * (i as f32 + 0.5) / count as f32;
        parts.push(rod(on(s, 0.10), on(s, tall - 0.05), [0.024, 0.017], paint));
    }
    parts
}

// ---------------------------------------------------------------------------
// Walls and roofs
// ---------------------------------------------------------------------------

/// A solid wall `wide`, `tall` and `thick` standing on the origin, its face
/// at Z = 0 to the front, with openings: each its middle on X, its width, its
/// foot and its head, from -X to +X and no two over one another.
pub(super) fn punched(
    [wide, tall, thick]: [f32; 3],
    openings: &[[f32; 4]],
    coat: Coat,
) -> Vec<Generator> {
    let mut parts = Vec::new();
    let mut piece = |x0: f32, x1: f32, y0: f32, y1: f32| {
        if x1 - x0 > 0.02 && y1 - y0 > 0.02 {
            parts.push(firm(slab(
                [x1 - x0, y1 - y0, thick],
                [(x0 + x1) / 2.0, (y0 + y1) / 2.0, thick / 2.0],
                coat,
            )));
        }
    };
    let mut from = -wide / 2.0;
    for &[x, w, foot, head] in openings {
        piece(from, x - w / 2.0, 0.0, tall);
        piece(x - w / 2.0, x + w / 2.0, 0.0, foot);
        piece(x - w / 2.0, x + w / 2.0, head, tall);
        from = x + w / 2.0;
    }
    piece(from, wide / 2.0, 0.0, tall);
    parts
}

/// A pitched roof and how it lies.
#[derive(Clone, Copy)]
pub(super) struct Roof {
    /// The room under it, along its ridge and across.
    pub over: [f32; 2],
    pub rise: f32,
    /// How far it stands out past the gables and past the eaves.
    pub out: [f32; 2],
    /// Whether its ridge runs along X; it runs along Z if not.
    pub along_x: bool,
    pub tiles: Coat,
    pub trim: Coat,
}

impl Roof {
    /// The roof with its eaves on `at`: a ridge beam that carries two solid
    /// slopes and the boards along their gables. It is one nested part, so
    /// that it falls as one.
    pub fn of(self, at: [f32; 3]) -> Generator {
        let [long, across] = self.over;
        let [side, eave] = self.out;
        let pitch = (self.rise / (across / 2.0)).atan();
        let slope = (across / 2.0).hypot(self.rise) + eave;
        // A place `s` along the ridge, `up`, and `c` across.
        let on = |s: f32, up: f32, c: f32| {
            let spot = if self.along_x { [s, up, c] } else { [c, up, s] };
            plus(at, spot)
        };
        let laid = |s: f32, up: f32, c: f32| if self.along_x { [s, up, c] } else { [c, up, s] };
        let whole = long + 2.0 * side;
        let mut parts = Vec::new();
        for e in [-1.0, 1.0] {
            // The middle of the slope, lifted off the rafters by half itself.
            let down = slope / 2.0;
            let lift = 0.045;
            let c = e * (down * pitch.cos() + lift * pitch.sin());
            let up = self.rise - down * pitch.sin() + lift * pitch.cos();
            let turn = if self.along_x {
                quat_x(e * pitch)
            } else {
                quat_z(-e * pitch)
            };
            let mut tiles: crate::pds::SovereignMaterialSettings = self.tiles.into();
            if !self.along_x {
                tiles = quarter_turn(tiles);
            }
            parts.push(firm(tipped(
                slab(laid(whole, 0.09, slope), on(0.0, up, c), tiles),
                turn,
            )));
            // The boards under the slope's two ends, and one along its eave.
            // Two slopes' boards cross at the ridge, one a hair thicker.
            let thick = if e < 0.0 { 0.050 } else { 0.056 };

            for f in [-1.0, 1.0] {
                let s = f * (whole / 2.0 - 0.035);
                let c = e * (down * pitch.cos() - 0.06 * pitch.sin());
                let up = self.rise - down * pitch.sin() - 0.06 * pitch.cos();
                parts.push(tipped(
                    slab(laid(thick, 0.17, slope - 0.02), on(s, up, c), self.trim),
                    turn,
                ));
            }
            let c = e * (slope * pitch.cos() - 0.03);
            let up = self.rise - slope * pitch.sin() - 0.02;
            parts.push(slab(
                laid(whole - 0.12, 0.13, 0.04),
                on(0.0, up, c),
                self.trim,
            ));
        }
        nest(
            slab(
                laid(whole + 0.03, 0.12, 0.16),
                on(0.0, self.rise + 0.075, 0.0),
                self.trim,
            ),
            parts,
        )
    }

    /// The two triangles of wall under its ends, `thick`, a little inside the
    /// walls below them.
    pub fn gables(self, at: [f32; 3], thick: f32, coat: Coat) -> Vec<Generator> {
        let [long, across] = self.over;
        [-1.0, 1.0]
            .into_iter()
            .map(|f| {
                let s = f * (long / 2.0 - thick / 2.0);
                let (size, taper, spot) = if self.along_x {
                    (
                        [thick, self.rise, across],
                        [0.0, 0.99],
                        [s, self.rise / 2.0, 0.0],
                    )
                } else {
                    (
                        [across, self.rise, thick],
                        [0.99, 0.0],
                        [0.0, self.rise / 2.0, s],
                    )
                };
                firm(prim(
                    cuboid_tapered_xz(size, taper, coat.into()),
                    plus(at, spot),
                    id_quat(),
                ))
            })
            .collect()
    }
}

// ---------------------------------------------------------------------------
// Doors and windows
// ---------------------------------------------------------------------------

/// A window's boards round an opening of `size` with its middle at `at` on a
/// wall's face: casing, a sill, and a peaked cap.
pub(super) fn casing(at: [f32; 3], [wide, tall]: [f32; 2], trim: Coat) -> Vec<Generator> {
    let on = |x: f32, y: f32, z: f32| plus(at, [x, y, z]);
    let mut parts = vec![
        slab(
            [wide + 0.36, 0.07, 0.20],
            on(0.0, -tall / 2.0 - 0.06, -0.07),
            trim,
        ),
        slab(
            [wide + 0.30, 0.13, 0.13],
            on(0.0, tall / 2.0 + 0.085, -0.035),
            trim,
        ),
        slab(
            [wide + 0.42, 0.05, 0.20],
            on(0.0, tall / 2.0 + 0.17, -0.07),
            trim,
        ),
    ];
    for e in [-1.0, 1.0] {
        parts.push(slab(
            [0.11, tall + 0.06, 0.10],
            on(e * (wide / 2.0 + 0.05), 0.0, -0.025),
            trim,
        ));
    }
    parts
}

/// A door leaf of four panels, `size` wide and tall, its foot's middle at
/// `at`: rails and stiles in the paint, the panels in the second.
pub(super) fn door(
    at: [f32; 3],
    [wide, tall]: [f32; 2],
    [paint, trim]: [Coat; 2],
) -> Vec<Generator> {
    let on = |x: f32, y: f32, z: f32| plus(at, [x, y, z]);
    let mut parts = vec![slab([wide, tall, 0.05], on(0.0, tall / 2.0, 0.0), paint)];
    for e in [-1.0, 1.0] {
        for (low, high) in [(0.08, 0.42), (0.50, 0.93)] {
            parts.push(slab(
                [wide * 0.34, tall * (high - low), 0.03],
                on(e * wide * 0.22, tall * (low + high) / 2.0, -0.025),
                trim,
            ));
        }
    }
    parts.push(boss(
        [0.035; 3],
        [6, 10],
        on(-wide * 0.42, tall * 0.46, -0.07),
        Coat::Brass,
    ));
    parts
}

/// A floor of boards on joists, `size` with its top at the height of `at`;
/// its boards lie across the way one walks.
pub(super) fn boardwalk([wide, thick, deep]: [f32; 3], at: [f32; 3], coat: Coat) -> Vec<Generator> {
    let [x, y, z] = at;
    let mut parts = vec![firm(slab(
        [wide, thick, deep],
        [x, y - thick / 2.0, z],
        coat,
    ))];
    let count = (wide / 0.9).round().max(1.0) as usize;
    for i in 0..=count {
        let along = x + (wide - 0.24) * (i as f32 / count as f32 - 0.5);
        parts.push(slab(
            [0.12, thick * 0.55, 0.06],
            [along, y - thick * 0.62, z - deep / 2.0 - 0.01],
            Coat::Raw,
        ));
    }
    parts
}

// ---------------------------------------------------------------------------
// Lamps
// ---------------------------------------------------------------------------

/// A coal-oil lantern that hangs `drop` under `hook`: a tin hood, a wire
/// cage, a glass that burns at every hour, a brass font. With `over` it
/// lights what stands that far below it.
pub(super) fn lantern(hook: [f32; 3], drop: f32, over: Option<f32>) -> Vec<Generator> {
    let on = |y: f32| plus(hook, [0.0, -drop - y, 0.0]);
    let glass = boss([0.085, 0.115, 0.085], [8, 12], on(0.27), Coat::Lamp);
    let mut frame = vec![
        rod(hook, on(0.02), [0.010; 2], Coat::Iron),
        rod(on(0.10), on(0.0), [0.055, 0.030], Coat::Iron),
        rod(on(0.165), on(0.095), [0.135, 0.050], Coat::Iron),
        drum(0.075, 0.035, 12, on(0.390), Coat::Brass),
        rod(on(0.465), on(0.400), [0.100, 0.105], Coat::Brass),
    ];
    for i in 0..4 {
        let turn = FRAC_PI_4 + FRAC_PI_2 * i as f32;
        let out = [0.105 * turn.cos(), 0.0, 0.105 * turn.sin()];
        frame.push(rod(
            plus(on(0.16), out),
            plus(on(0.42), out),
            [0.008; 2],
            Coat::Iron,
        ));
    }
    let mut parts = vec![match over {
        Some(over) => lit(glass, Lamp::Flame { over }),
        None => glass,
    }];
    parts.extend(bind(frame));
    parts
}

/// An iron arm that holds a lantern or a sign, out from a wall at `root` to
/// `tip`, a scroll under it.
pub(super) fn arm(root: [f32; 3], tip: [f32; 3]) -> Vec<Generator> {
    let along = [tip[0] - root[0], tip[2] - root[2]];
    let on = |t: f32, down: f32, thick: f32| {
        [
            root[0] + along[0] * t,
            root[1] - down,
            root[2] + along[1] * t,
            thick,
        ]
    };
    let mut parts = vec![rod(root, tip, [0.020, 0.016], Coat::Iron)];
    parts.extend(rods(
        &[
            on(0.02, 0.34, 0.016),
            on(0.22, 0.27, 0.014),
            on(0.40, 0.14, 0.013),
            on(0.62, 0.02, 0.012),
        ],
        Coat::Iron,
    ));
    parts
}

// ---------------------------------------------------------------------------
// Wheels and casks
// ---------------------------------------------------------------------------

/// How a wheel is made: its size, its spokes and its paints.
#[derive(Clone, Copy)]
pub(super) struct Wheel {
    pub radius: f32,
    pub spokes: usize,
    /// How far its rim stands out before its hub: a wheelwright dishes a
    /// wheel against the load's sway.
    pub dish: f32,
    pub wood: Coat,
    pub hub: Coat,
}

impl Wheel {
    /// The wheel round the origin, its axle along Z and its outer side to the
    /// front: felloe and iron tyre, spokes, a turned hub with its band.
    pub fn of(self) -> Vec<Generator> {
        let r = self.radius;
        let deep = 0.04 + 0.035 * r;
        // Open rings: a lathe would close them with a disc.
        let ring = |inner: f32, outer: f32, wide: f32, coat: Coat| {
            prim(
                tube(outer * r, inner * r, wide, 28, coat.into()),
                [0.0, 0.0, -self.dish],
                quat_x(-FRAC_PI_2),
            )
        };
        let mut parts = vec![
            ring(0.84, 0.965, 2.0 * deep, self.wood),
            ring(0.945, 1.0, 1.72 * deep, Coat::Iron),
        ];
        let mut inner = vec![
            rod(
                [0.0, 0.0, 0.15 * r],
                [0.0, 0.0, -0.20 * r],
                [0.15 * r, 0.12 * r],
                self.hub,
            ),
            rod(
                [0.0, 0.0, -0.10 * r],
                [0.0, 0.0, -0.13 * r],
                [0.145 * r; 2],
                Coat::Iron,
            ),
            rod(
                [0.0, 0.0, -0.19 * r],
                [0.0, 0.0, -0.27 * r],
                [0.075 * r, 0.06 * r],
                Coat::Iron,
            ),
        ];
        for (_, turn) in turns(self.spokes) {
            let on = |out: f32, z: f32| [out * r * turn.cos(), out * r * turn.sin(), z];
            inner.push(rod(
                on(0.10, 0.0),
                on(0.86, -self.dish),
                [0.032 + 0.012 * r, 0.022 + 0.008 * r],
                self.wood,
            ));
        }
        parts.extend(bind(inner));
        parts
    }
}

/// A cask `tall`, `half` its belly's half width, standing on the origin:
/// staves and four hoops; `lid` closes it, or it is open and full of that.
pub(super) fn cask(half: f32, tall: f32, wood: Coat, lid: Coat) -> Vec<Generator> {
    let (r, h) = (half, tall);
    let at = |y: f32| [0.0, y * h, 0.0];
    let mut parts = vec![
        rod(at(0.30), at(0.0), [0.965 * r, 0.80 * r], wood),
        drum(r * 0.985, 0.42 * h, 16, at(0.50), wood),
        rod(at(0.70), at(1.0), [0.965 * r, 0.80 * r], wood),
        drum(r * 0.70, 0.02, 16, [0.0, h + 0.004, 0.0], lid),
    ];
    for (y, out) in [(0.05, 0.855), (0.29, 1.005), (0.71, 1.005), (0.95, 0.855)] {
        parts.push(drum(r * out, 0.045 * h, 16, at(y), Coat::Iron));
    }
    bind(parts)
}

/// A crate of slats, `size`, standing on the origin.
pub(super) fn crate_box([wide, tall, deep]: [f32; 3]) -> Vec<Generator> {
    let mut parts = vec![slab(
        [wide - 0.05, tall * 0.90, deep - 0.05],
        [0.0, tall / 2.0, 0.0],
        Coat::Walnut,
    )];
    for i in 0..3 {
        let y = tall * (0.17 + 0.33 * i as f32);
        parts.push(slab([wide, tall * 0.27, deep], [0.0, y, 0.0], Coat::Raw));
    }
    for e in [-1.0, 1.0] {
        for f in [-1.0, 1.0] {
            parts.push(slab(
                [0.07, tall, 0.07],
                [e * (wide / 2.0 - 0.02), tall / 2.0, f * (deep / 2.0 - 0.02)],
                Coat::Silver,
            ));
        }
    }
    bind(parts)
}

/// A sack leaning on the origin, tied at its neck.
pub(super) fn sack(half: f32, tall: f32) -> Vec<Generator> {
    vec![
        cushion(
            [half, tall * 0.42, half * 0.78],
            [0.6, 0.85],
            [8, 14],
            [0.0, tall * 0.40, 0.0],
            Coat::Burlap,
        ),
        rod(
            [0.0, tall * 0.70, 0.0],
            [0.0, tall * 0.90, 0.0],
            [half * 0.60, half * 0.22],
            Coat::Burlap,
        ),
        rod(
            [0.0, tall * 0.88, 0.0],
            [0.0, tall, 0.0],
            [half * 0.20, half * 0.42],
            Coat::Burlap,
        ),
        drum(half * 0.26, 0.03, 10, [0.0, tall * 0.89, 0.0], Coat::Rope),
    ]
}

/// A pail with its bail, standing on the origin, full of `with`.
pub(super) fn pail(half: f32, coat: Coat, with: Coat) -> Vec<Generator> {
    let h = half * 1.9;
    let mut parts = vec![
        rod([0.0, h, 0.0], [0.0, 0.0, 0.0], [half, half * 0.76], coat),
        drum(half * 1.04, 0.022, 14, [0.0, h - 0.02, 0.0], Coat::Iron),
        drum(half * 0.90, 0.012, 14, [0.0, h + 0.004, 0.0], with),
    ];
    for i in 0..6 {
        let [a, b] = [i, i + 1].map(|k| {
            let turn = std::f32::consts::PI * k as f32 / 6.0;
            [half * turn.cos(), h + half * 0.9 * turn.sin(), 0.0]
        });
        parts.push(rod(a, b, [0.007; 2], Coat::Iron));
    }
    bind(parts)
}

/// A coil of rope hanging on a peg at `at`, facing the front.
pub(super) fn lasso(at: [f32; 3], radius: f32) -> Vec<Generator> {
    let middle = plus(at, [0.0, -radius * 0.9, -0.03]);
    vec![
        tipped(
            hoop([radius, 0.020], [6, 20], middle, Coat::Rope),
            quat_x(FRAC_PI_2),
        ),
        tipped(
            hoop(
                [radius * 0.92, 0.020],
                [6, 20],
                plus(middle, [0.02, -0.03, -0.03]),
                Coat::Rope,
            ),
            quat_mul(quat_x(FRAC_PI_2 - 0.10), quat_z(0.05)),
        ),
        rod(at, plus(at, [0.0, 0.01, -0.09]), [0.014; 2], Coat::Iron),
    ]
}
