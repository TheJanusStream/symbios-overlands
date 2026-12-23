//! What the farm's carpenters and masons build with (#972): boarded walls
//! with real openings, the gambrel roof with its flared eaves, doors braced
//! with a cross, windows with shutters, the louvred cupola, the lantern.
//!
//! Every part faces the front (-Z) and is drawn but not solid until
//! [`firm`] makes it so. Whatever is made of boxes and straight rods is
//! packed away by [`bind_walls`] or [`bind`].

use std::f32::consts::FRAC_PI_2;

use crate::catalogue::items::fx::light::{Lamp, lit};
use crate::catalogue::items::util::{
    bind, bind_walls, boss, carried, cuboid_tapered, cuboid_tapered_xz, drum, firm, id_quat, limb,
    nest, plus, prim, quarter_turn, quat_x, quat_y, quat_z, slab, tipped,
};
use crate::pds::{Generator, SovereignMaterialSettings};

use super::coats::Coat;
use super::quilts::Figure;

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

/// A squared bar from `a` to `b` in the plane of the front, `wide` in that
/// plane and `thick` across it.
pub(super) fn brace(a: [f32; 3], b: [f32; 3], [wide, thick]: [f32; 2], coat: Coat) -> Generator {
    let [dx, dy] = [b[0] - a[0], b[1] - a[1]];
    let mid = [0, 1, 2].map(|i| (a[i] + b[i]) / 2.0);
    tipped(
        slab([dx.hypot(dy), wide, thick], mid, coat),
        quat_z(dy.atan2(dx)),
    )
}

/// `parts`, drawn round the origin with their front to -Z, set down at `at`
/// and turned about Y by `yaw` degrees: 90 looks to -X, -90 to +X. What
/// carries others is carried by a level peg inside it instead.
pub(super) fn stood(parts: Vec<Generator>, at: [f32; 3], yaw: f32) -> Vec<Generator> {
    carried(parts, at, quat_y(yaw.to_radians()), 1.0)
        .into_iter()
        .map(levelled)
        .collect()
}

/// A turned part with parts of its own, all hung on a small upright peg in
/// its middle: nothing that carries others may be turned, or their places in
/// the record are not where they stand.
fn levelled(mut part: Generator) -> Generator {
    let astray = |child: &Generator| child.transform.translation.0.iter().any(|v| *v != 0.0);
    if part.spin.is_some() || !part.children.iter().any(astray) {
        return part;
    }
    let held = std::mem::take(&mut part.children);
    let turn = part.transform.rotation;
    let mut peg = drum(0.03, 0.05, 6, part.transform.translation.0, Coat::Milk);
    part.transform.translation = crate::pds::Fp3([0.0; 3]);
    peg.children = vec![part];
    peg.children.extend(carried(held, [0.0; 3], turn, 1.0));
    peg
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

/// A roof whose slopes break: a gambrel, a gable with flared eaves, or a
/// plain one. Its ridge runs along Z, the gables look to the front and the
/// back.
#[derive(Clone, Copy)]
pub(super) struct Roof<'a> {
    /// Half of its line, from the ridge to the eave: how far out from the
    /// middle, how high over the wall's top.
    pub line: &'a [[f32; 2]],
    /// How long the building under it is, and how far the roof stands out
    /// past its gables.
    pub long: f32,
    pub out: f32,
    pub tiles: Coat,
    pub trim: Coat,
}

/// How thick a roof's boarding is with its shakes.
const COVER: f32 = 0.10;

impl Roof<'_> {
    /// The roof over `at`, the middle of the walls' top: solid slopes, the
    /// boards under their ends, a ridge board. It is one nested part, so that
    /// it falls as one.
    pub fn of(self, at: [f32; 3]) -> Generator {
        let whole = self.long + 2.0 * self.out;
        let mut parts = Vec::new();
        for e in [-1.0f32, 1.0] {
            for (i, run) in self.line.windows(2).enumerate() {
                let [[x0, y0], [x1, y1]] = [run[0], run[1]];
                let [dx, dy] = [x1 - x0, y1 - y0];
                let long = dx.hypot(dy);
                let turn = quat_z(e * dy.atan2(dx));
                // Off the line by half its thickness, outward.
                let over = |lift: f32| {
                    let mid = [(x0 + x1) / 2.0, (y0 + y1) / 2.0];
                    [
                        at[0] + e * (mid[0] - lift * dy / long),
                        at[1] + mid[1] + lift * dx / long,
                    ]
                };
                // Each course ends a little short of the one over it.
                let deep = whole - 0.024 * i as f32 - if e > 0.0 { 0.008 } else { 0.0 };
                let tiles = quarter_turn(SovereignMaterialSettings::from(self.tiles));
                let [x, y] = over(COVER / 2.0 - 0.004 * i as f32);
                parts.push(firm(tipped(
                    slab([long + 0.07, COVER, deep], [x, y, at[2]], tiles),
                    turn,
                )));
                let [x, y] = over(-0.055);
                for f in [-1.0, 1.0] {
                    let z = at[2] + f * (deep / 2.0 - 0.05);
                    let thick = 0.055 + 0.004 * i as f32 + if e > 0.0 { 0.002 } else { 0.0 };
                    parts.push(tipped(
                        slab([long + 0.02, 0.18, thick], [x, y, z], self.trim),
                        turn,
                    ));
                }
            }
            if let [.., [x, y]] = self.line {
                let eave = [at[0] + e * (x - 0.02), at[1] + y - 0.03, at[2]];
                parts.push(slab([0.05, 0.15, whole - 0.16], eave, self.trim));
            }
        }
        let top = self.line[0][1];
        // A small roof's ridge ends under a large one's.
        let ridge = if self.long < 2.0 { 0.20 } else { 0.24 };
        nest(
            firm(slab(
                [ridge, 0.12, whole + 0.04],
                plus(at, [0.0, top + 0.10, 0.0]),
                self.trim,
            )),
            bind_walls(parts),
        )
    }

    /// The wall under each end of it, `thick`, over `at` and no wider than
    /// `half` to either side: one part for the front and one for the back.
    pub fn gables(self, at: [f32; 3], half: f32, thick: f32, coat: Coat) -> [Vec<Generator>; 2] {
        [-1.0, 1.0].map(|f| {
            // A hair proud of the wall below, and up into the roof's boards.
            let z = at[2] + f * (self.long / 2.0 - thick / 2.0 + 0.015);
            let mut parts = Vec::new();
            for run in self.line.windows(2) {
                let [[x0, y0], [x1, y1]] = [run[0], run[1]];
                if x0 >= half - 0.01 {
                    break;
                }
                let share = ((half - x0) / (x1 - x0)).min(1.0);
                let [x1, y1] = [x0 + (x1 - x0) * share, y0 + (y1 - y0) * share];
                let lowest = x1 >= half - 0.01;
                if lowest && y1 > 0.03 {
                    // The line ends over the wall's top: straight down to it.
                    let sole = y1 + 0.02;
                    parts.push(firm(slab(
                        [2.0 * x1 - 0.008, sole, thick - 0.006],
                        [at[0], at[1] + sole / 2.0 - 0.03, z],
                        coat,
                    )));
                }
                let [y0, y1] = [y0 + 0.03, if lowest { y1 - 0.02 } else { y1 + 0.03 }];
                let taper = (1.0 - x0 / x1).min(0.99);
                parts.push(firm(prim(
                    cuboid_tapered_xz([2.0 * x1, y0 - y1, thick], [taper, 0.0], coat.into()),
                    [at[0], at[1] + (y0 + y1) / 2.0, z],
                    id_quat(),
                )));
            }
            parts
        })
    }
}

/// The louvred turret on a barn's ridge, `wide`, its foot at `at`: slats all
/// round, a bell-cast roof of shakes. A vane goes on [`Cupola::top`].
#[derive(Clone, Copy)]
pub(super) struct Cupola {
    pub wide: f32,
    pub walls: Coat,
    pub trim: Coat,
    pub tiles: Coat,
}

impl Cupola {
    /// How high its roof's point is over its foot.
    pub fn top(self) -> f32 {
        self.wide * 1.98
    }

    pub fn of(self, at: [f32; 3]) -> Generator {
        let w = self.wide;
        let on = |x: f32, y: f32, z: f32| plus(at, [x * w, y * w, z * w]);
        let mut parts = vec![
            slab(
                [w * 0.74, w * 0.66, w * 0.74],
                on(0.0, 0.70, 0.0),
                Coat::Dark,
            ),
            slab(
                [w * 1.12, w * 0.07, w * 1.12],
                on(0.0, 0.36, 0.0),
                self.trim,
            ),
            slab(
                [w * 1.14, w * 0.09, w * 1.14],
                on(0.0, 1.05, 0.0),
                self.trim,
            ),
        ];
        for (x, z) in [(-1.0, -1.0), (-1.0, 1.0), (1.0, -1.0), (1.0, 1.0)] {
            parts.push(slab(
                [w * 0.13, w * 0.70, w * 0.13],
                on(0.44 * x, 0.70, 0.44 * z),
                self.trim,
            ));
        }
        for i in 0..5 {
            let y = 0.46 + 0.12 * i as f32;
            let slat = slab(
                [w * 0.80, w * 0.022, w * 0.13],
                [0.0, y * w, -0.42 * w],
                self.walls,
            );
            let slat = tipped(slat, crate::catalogue::items::util::quat_x(-0.62));
            for k in 0..4 {
                parts.extend(carried(
                    vec![slat.clone()],
                    at,
                    quat_y(FRAC_PI_2 * k as f32),
                    1.0,
                ));
            }
        }
        let mut parts = bind(parts);
        for (size, y, taper) in [([1.42, 0.24], 1.20, 0.46), ([0.80, 0.66], 1.60, 0.96)] {
            let [wide, tall] = size.map(|side| side * w);
            parts.push(prim(
                cuboid_tapered([wide, tall, wide], taper, self.tiles.into()),
                on(0.0, y, 0.0),
                id_quat(),
            ));
        }
        parts.push(boss(
            [w * 0.055; 3],
            [6, 10],
            on(0.0, 1.95, 0.0),
            Coat::Copper,
        ));
        nest(
            firm(slab([w, w * 0.62, w], on(0.0, 0.06, 0.0), self.walls)),
            parts,
        )
    }
}

/// A dog-kennel's worth of wall on a roof's ridge or a hoist's hood: a small
/// gable roof, `over` wide and long, `rise` high, its eaves at `at`.
pub(super) fn hood(
    [over, long, rise]: [f32; 3],
    at: [f32; 3],
    [tiles, trim]: [Coat; 2],
) -> Generator {
    let half = over / 2.0;
    Roof {
        line: &[[0.0, rise], [half, 0.0]],
        long,
        out: 0.0,
        tiles,
        trim,
    }
    .of(at)
}

// ---------------------------------------------------------------------------
// Doors and windows
// ---------------------------------------------------------------------------

/// A window in a wall that faces the front.
#[derive(Clone, Copy)]
pub(super) struct Window {
    pub size: [f32; 2],
    /// Panes across and up.
    pub panes: [usize; 2],
    pub trim: Coat,
    /// Shutters folded back, and what is cut out of them.
    pub shutters: Option<Coat>,
    /// Curtains drawn aside.
    pub curtains: Option<Coat>,
}

impl Window {
    /// The window about its own middle, the wall's face at Z = 0: its glass
    /// stands `deep` behind that, in an opening of its size.
    ///
    /// It is one book of rules, so a house's windows cost one window.
    pub fn of(self, at: [f32; 3], deep: f32) -> Vec<Generator> {
        let [w, h] = self.size;
        let on = |x: f32, y: f32, z: f32| [x, y, z];
        let trim = self.trim;
        let mut parts = vec![pane([w + 0.02, h + 0.02], on(0.0, 0.0, deep))];
        // The sash: its bars, the middle one heavier where the two halves meet.
        // Whatever crosses is a hair deeper at its back and at its face.
        let layer = |back: f32, thick: f32| [deep - back - thick / 2.0, thick];
        let [upright, u_thick] = layer(0.018, 0.034);
        let [level, l_thick] = layer(0.0155, 0.0435);
        let [stile, s_thick] = layer(0.013, 0.055);
        let [rail, r_thick] = layer(0.0105, 0.0615);
        let [cloth, c_thick] = layer(0.008, 0.024);
        for i in 1..self.panes[0] {
            let x = w * (i as f32 / self.panes[0] as f32 - 0.5);
            parts.push(slab([0.030, h - 0.01, u_thick], on(x, 0.0, upright), trim));
        }
        for i in 1..self.panes[1] {
            let y = h * (i as f32 / self.panes[1] as f32 - 0.5);
            let thick = if 2 * i == self.panes[1] { 0.055 } else { 0.028 };
            parts.push(slab([w - 0.01, thick, l_thick], on(0.0, y, level), trim));
        }
        for e in [-1.0, 1.0] {
            parts.push(slab(
                [0.055, h, s_thick],
                on(e * (w / 2.0 - 0.025), 0.0, stile),
                trim,
            ));
            parts.push(slab(
                [w, 0.055, r_thick],
                on(0.0, e * (h / 2.0 - 0.025), rail),
                trim,
            ));
            // The casing on the wall.
            parts.push(slab(
                [0.12, h + 0.04, 0.07],
                on(e * (w / 2.0 + 0.055), 0.0, -0.015),
                trim,
            ));
            if let Some(coat) = self.curtains {
                let wide = w * 0.20;
                parts.push(slab(
                    [wide, h * 0.96, c_thick],
                    on(e * (w / 2.0 - wide / 2.0 - 0.05), 0.0, cloth),
                    coat,
                ));
            }
        }
        parts.push(slab(
            [w + 0.34, 0.15, 0.094],
            on(0.0, h / 2.0 + 0.085, -0.0235),
            trim,
        ));
        parts.push(slab(
            [w + 0.44, 0.05, 0.15],
            on(0.0, h / 2.0 + 0.18, -0.045),
            trim,
        ));
        parts.push(slab(
            [w + 0.36, 0.07, 0.19],
            on(0.0, -h / 2.0 - 0.045, -0.055),
            trim,
        ));
        if let Some(coat) = self.shutters {
            let wide = w * 0.46;
            for e in [-1.0, 1.0] {
                let x = e * (w / 2.0 + 0.13 + wide / 2.0);
                parts.push(slab([wide, h + 0.02, 0.05], on(x, 0.0, -0.015), coat));
                for y in [-0.40, 0.40] {
                    parts.push(slab([wide * 0.96, 0.07, 0.03], on(x, y * h, -0.045), coat));
                }
                parts.push(Figure::Heart.cut(
                    [wide * 0.50, wide * 0.50],
                    on(x, h * 0.13, -0.052),
                    trim,
                ));
            }
        }
        carried(bind(parts), at, id_quat(), 1.0)
    }
}

/// A room's glass, `wide` and `tall` about `at`: dark by day, lit from dusk.
fn pane([wide, tall]: [f32; 2], at: [f32; 3]) -> Generator {
    let [x, y] = [wide / 2.0, tall / 2.0];
    super::quilts::cutout(&[[-x, -y], [x, -y], [x, y], [-x, y]], at, Coat::Pane)
}

/// How a boarded door is braced.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Bracing {
    /// One long brace between two ledges.
    Zed,
    /// A cross in each half, as a barn's door has it.
    Crosses,
}

/// A boarded door leaf, `size` wide and tall, its foot's middle at `at`: a
/// frame and its bracing in the second paint.
pub(super) fn leaf(
    [wide, tall]: [f32; 2],
    at: [f32; 3],
    bracing: Bracing,
    boards: Coat,
    trim: Coat,
) -> Vec<Generator> {
    let on = |x: f32, y: f32, z: f32| [x, y, z];
    let bar = (wide * 0.10).clamp(0.09, 0.17);
    let mut parts = vec![firm(slab(
        [wide, tall, 0.07],
        on(0.0, tall / 2.0, 0.0),
        boards,
    ))];
    let rails: &[f32] = match bracing {
        Bracing::Zed => &[0.14, 0.86],
        Bracing::Crosses => &[0.0, 0.5, 1.0],
    };
    for &y in rails {
        let y = y * (tall - bar - 0.016) + bar / 2.0 + 0.008;
        parts.push(slab([wide - 0.01, bar, 0.05], on(0.0, y, -0.045), trim));
    }
    let edge = wide / 2.0 - bar / 2.0 - 0.008;
    match bracing {
        Bracing::Zed => {
            let [low, high] = [0.14, 0.86].map(|y| y * (tall - bar) + bar / 2.0);
            parts.push(brace(
                on(-edge, low + bar * 0.4, -0.042),
                on(edge, high - bar * 0.4, -0.042),
                [bar * 0.9, 0.04],
                trim,
            ));
        }
        Bracing::Crosses => {
            for e in [-1.0, 1.0] {
                parts.push(slab(
                    [bar, tall - 0.01, 0.045],
                    on(e * edge, tall / 2.0, -0.044),
                    trim,
                ));
            }
            for half in [0.0, 0.5] {
                let low = half * (tall - bar) + bar * 0.8;
                let high = low + (tall - bar) * 0.5 - bar * 0.6;
                for (e, thick) in [(-1.0, 0.030), (1.0, 0.036)] {
                    parts.push(brace(
                        on(-e * (edge - 0.03), low, -0.040),
                        on(e * (edge - 0.03), high, -0.040),
                        [bar * 0.8, thick],
                        trim,
                    ));
                }
            }
        }
    }
    carried(bind(parts), at, id_quat(), 1.0)
}

/// A house door, `size` wide and tall, about the middle of its foot: panels
/// below, lit glass above, a brass knob, a casing and a crown.
pub(super) fn front_door(
    [w, h]: [f32; 2],
    at: [f32; 3],
    [paint, trim]: [Coat; 2],
) -> Vec<Generator> {
    let on = |x: f32, y: f32, z: f32| plus(at, [x, y, z]);
    let mut parts = vec![
        firm(slab([w, h, 0.07], on(0.0, h / 2.0, 0.02), paint)),
        pane([w * 0.62, h * 0.30], on(0.0, h * 0.72, -0.030)),
        slab([0.035, h * 0.30, 0.03], on(0.0, h * 0.72, -0.030), paint),
        slab([w * 0.62, 0.035, 0.026], on(0.0, h * 0.72, -0.030), paint),
        slab([w + 0.40, 0.16, 0.10], on(0.0, h + 0.09, -0.03), trim),
        slab([w + 0.52, 0.06, 0.18], on(0.0, h + 0.20, -0.06), trim),
        boss(
            [0.035; 3],
            [6, 10],
            on(-w * 0.40, h * 0.47, -0.05),
            Coat::Copper,
        ),
        Figure::Tulip.cut([w * 0.34, h * 0.26], on(0.0, h * 0.16, -0.024), trim),
    ];
    for e in [-1.0, 1.0] {
        parts.push(slab(
            [0.14, h + 0.01, 0.10],
            on(e * (w / 2.0 + 0.07), h / 2.0, -0.02),
            trim,
        ));
    }
    parts
}

/// A square post, `tall` and `wide`, standing on `foot`: a block at its foot,
/// a collar, a cap.
pub(super) fn post(foot: [f32; 3], tall: f32, wide: f32, trim: Coat) -> Vec<Generator> {
    let on = |y: f32| plus(foot, [0.0, y, 0.0]);
    let w = wide;
    vec![
        firm(slab([w, tall, w], on(tall / 2.0), trim)),
        slab([w * 1.45, 0.35, w * 1.45], on(0.165), trim),
        slab([w * 1.62, 0.05, w * 1.62], on(0.355), trim),
        slab([w * 1.50, 0.06, w * 1.50], on(tall - 0.42), trim),
        slab([w * 1.55, 0.12, w * 1.55], on(tall - 0.05), trim),
    ]
}

/// The two curved brackets sawn for a post's head at `at` in the plane of the
/// front, each `reach` wide.
pub(super) fn brackets(at: [f32; 3], reach: f32, coat: Coat) -> Vec<Generator> {
    let sawn = [
        [0.0, 0.0],
        [1.0, 0.0],
        [0.98, -0.16],
        [0.78, -0.20],
        [0.60, -0.30],
        [0.46, -0.46],
        [0.38, -0.66],
        [0.22, -0.70],
        [0.17, -0.94],
        [0.0, -1.0],
    ];
    [-1.0f32, 1.0]
        .into_iter()
        .map(|e| {
            let mut outline = sawn.map(|[x, y]| [e * x * reach, y * reach]).to_vec();
            if e < 0.0 {
                outline.reverse();
            }
            super::quilts::cutout(&outline, at, coat)
        })
        .collect()
}

// ---------------------------------------------------------------------------
// Lamps
// ---------------------------------------------------------------------------

/// A barn lantern that hangs `drop` under `hook`: a tin font, a round glass
/// between two bent tubes, a chimney cap, a wire bail. It burns at every
/// hour; with `over` it lights what stands that far below it.
pub(super) fn lantern(hook: [f32; 3], drop: f32, over: Option<f32>) -> Vec<Generator> {
    let on = |x: f32, y: f32| plus(hook, [x, -drop - y, 0.0]);
    let glass = boss([0.090, 0.115, 0.090], [8, 12], on(0.0, 0.30), Coat::Lamp);
    let tin = Coat::Red;
    let mut frame = vec![
        rod(hook, on(0.0, 0.0), [0.010; 2], Coat::Iron),
        rod(on(0.0, 0.12), on(0.0, 0.06), [0.060, 0.045], tin),
        rod(on(0.0, 0.20), on(0.0, 0.12), [0.075, 0.035], tin),
        rod(on(0.0, 0.455), on(0.0, 0.40), [0.120, 0.075], tin),
        drum(0.124, 0.05, 14, on(0.0, 0.475), tin),
    ];
    for e in [-1.0, 1.0] {
        let bend = |x: f32, y: f32| {
            let [a, b, c] = on(e * x, y);
            [a, b, c, 0.013]
        };
        frame.extend(rods(
            &[
                bend(0.10, 0.47),
                bend(0.145, 0.40),
                bend(0.145, 0.16),
                bend(0.05, 0.09),
            ],
            tin,
        ));
        frame.push(rod(
            on(e * 0.13, 0.14),
            on(0.0, 0.0),
            [0.006; 2],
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

/// An iron arm out from a wall at `root` to `tip`, that holds a lantern.
pub(super) fn arm(root: [f32; 3], tip: [f32; 3]) -> Vec<Generator> {
    let on = |t: f32, down: f32| {
        [
            root[0] + (tip[0] - root[0]) * t,
            root[1] - down,
            root[2] + (tip[2] - root[2]) * t,
            0.013,
        ]
    };
    let mut parts = vec![rod(root, tip, [0.020, 0.015], Coat::Iron)];
    parts.extend(rods(
        &[on(0.0, 0.32), on(0.24, 0.24), on(0.52, 0.03)],
        Coat::Iron,
    ));
    parts
}

/// A ladder from `foot` to `head`, `wide`.
pub(super) fn ladder(foot: [f32; 3], head: [f32; 3], wide: f32, coat: Coat) -> Vec<Generator> {
    let along = [0, 1, 2].map(|i| head[i] - foot[i]);
    let long = along.iter().map(|v| v * v).sum::<f32>().sqrt();
    // Its rungs lie level, across the way it leans.
    let flat = along[0].hypot(along[2]).max(1e-3);
    let side = [
        along[2] / flat * wide / 2.0,
        0.0,
        -along[0] / flat * wide / 2.0,
    ];
    let on = |t: f32, e: f32| [0, 1, 2].map(|i| foot[i] + along[i] * t + side[i] * e);
    let mut parts = vec![
        rod(on(0.0, -1.0), on(1.0, -1.0), [0.032, 0.026], coat),
        rod(on(0.0, 1.0), on(1.0, 1.0), [0.032, 0.026], coat),
    ];
    let count = (long / 0.34) as usize;
    for i in 1..count {
        let t = i as f32 / count as f32;
        parts.push(rod(on(t, -1.0), on(t, 1.0), [0.018; 2], coat));
    }
    parts
}

/// A roof of one slope that leans on a wall facing the front: `wide`, `deep`
/// from the wall outward, falling by `fall`; the middle of its upper edge at
/// `at` on the wall's face.
pub(super) fn pent(
    [wide, deep, fall]: [f32; 3],
    at: [f32; 3],
    [tiles, trim]: [Coat; 2],
) -> Generator {
    let long = deep.hypot(fall);
    let lean = quat_x(-(fall / deep).atan());
    let on = |out: f32, up: f32| plus(at, [0.0, up - fall * out / deep, -out]);
    let mut parts = vec![firm(tipped(
        slab([wide, 0.09, long + 0.06], on(deep / 2.0, 0.045), tiles),
        lean,
    ))];
    for e in [-1.0, 1.0] {
        let end = plus(on(deep / 2.0, -0.055), [e * (wide / 2.0 - 0.05), 0.0, 0.0]);
        parts.push(tipped(slab([0.055, 0.14, long + 0.02], end, trim), lean));
    }
    parts.push(slab(
        [wide - 0.12, 0.13, 0.05],
        on(deep - 0.04, -0.050),
        trim,
    ));
    nest(
        slab([wide - 0.14, 0.12, 0.08], on(0.03, -0.07), trim),
        bind_walls(parts),
    )
}
