//! What is piped on the cake (#972): the season's white plaster and white
//! wood, drawn once and set many times. A drawing is an [`Icing`]; its boxes
//! and sheets are merged coat by coat, so that a hundred balusters are one
//! draw.
//!
//! Everything here has a scalloped edge: arches of many foils, hanging
//! tongues under a cornice, shells over doors, waves that run along a band.

use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, PI, TAU};

use bevy::math::{Mat3, Quat, Vec3};

use crate::catalogue::items::steampunk::wrought::{P, Wrought, arc};
use crate::catalogue::items::util::{
    bind_tight, bind_walls, firm, id_quat, plus, quat_mul, quat_x, quat_y, quat_z, slab, turned,
};
use crate::pds::{Fp4, Generator, GeneratorKind, SovereignMaterialSettings};

use super::coats::{Coat, Hue, WHITE};

/// A drawing in this theme's coats.
pub(in crate::catalogue::items) type Icing = Wrought<Coat>;

/// Everything of a piece in as few parts and bytes as it goes: what is drawn
/// alike lies side by side, so that its rules are written in one book and not
/// in each.
pub(in crate::catalogue::items) fn bound(mut parts: Vec<Generator>) -> Vec<Generator> {
    fn stamp(part: &Generator) -> &str {
        match &part.kind {
            GeneratorKind::Shape { grammar_source, .. } => grammar_source,
            _ => "",
        }
    }
    parts.sort_by(|a, b| stamp(a).cmp(stamp(b)));
    bind_tight(parts)
}

/// The same, and the white boxes that stop a visitor as one mass: the rails
/// under the balustrades, the hearts of the pillars.
pub(in crate::catalogue::items) fn bound_firm(parts: Vec<Generator>) -> Vec<Generator> {
    let white = SovereignMaterialSettings::from(WHITE);
    let (stops, parts) = parts.into_iter().partition(|part| {
        matches!(&part.kind, GeneratorKind::Cuboid { common, .. }
            if common.solid && common.material == white)
    });
    let mut all = bind_walls(stops);
    all.extend(bound(parts));
    all
}

/// The turn that lays a drawing's X along `x` and its Y as near to `y` as a
/// right angle lets it.
pub(in crate::catalogue::items) fn basis(x: [f32; 3], y: [f32; 3]) -> Fp4 {
    let x = Vec3::from(x).normalize();
    let z = x.cross(Vec3::from(y)).normalize();
    Fp4(Quat::from_mat3(&Mat3::from_cols(x, z.cross(x), z)).to_array())
}

/// `one` set `n` times along X, `step` apart, about the origin; written as a
/// few groups of a few each.
pub(in crate::catalogue::items) fn row(one: &Icing, n: usize, step: f32) -> Icing {
    let few = ((n as f32).sqrt().round() as usize).max(1);
    let x = |i: usize| (i as f32 - (n as f32 - 1.0) / 2.0) * step;
    let mut all = Icing::new();
    if n < 6 {
        for i in 0..n {
            all.set(one, [x(i), 0.0, 0.0], id_quat());
        }
        return all;
    }
    let mut group = Icing::new();
    for i in 0..few {
        group.set(one, [i as f32 * step, 0.0, 0.0], id_quat());
    }
    let whole = n / few;
    for i in 0..whole {
        all.set(&group, [x(i * few), 0.0, 0.0], id_quat());
    }
    for i in whole * few..n {
        all.set(one, [x(i), 0.0, 0.0], id_quat());
    }
    all
}

/// A ball, near enough: two stars of boxes, foot to foot.
pub(in crate::catalogue::items) fn knob(coat: Coat, r: f32) -> Icing {
    let mut w = Icing::new();
    for (i, turn) in [0.0, FRAC_PI_4].into_iter().enumerate() {
        let wide = r * [1.62, 1.60][i];
        // The second star's caps lie under the first one's.
        let less = [0.0, (0.05 * r).max(0.003)][i];
        let [high, mid] = [r - less, r * 0.48 - less / 2.0];
        let up = quat_y(turn);
        w.stump(coat, [wide, high, wide], [0.0, mid, 0.0], up, 0.48);
        w.stump(
            coat,
            [wide, high, wide],
            [0.0, -mid, 0.0],
            quat_mul(up, quat_x(PI)),
            0.48,
        );
    }
    w
}

/// An eight-sided shaft from the origin up: two boxes across each other.
pub(in crate::catalogue::items) fn shaft(coat: Coat, r: f32, high: f32, taper: f32) -> Icing {
    let mut w = Icing::new();
    for (i, turn) in [0.0, FRAC_PI_4].into_iter().enumerate() {
        let wide = r * [1.70, 1.69][i];
        w.stump(
            coat,
            [wide, high - 0.008 * i as f32, wide],
            [0.0, high / 2.0, 0.0],
            quat_y(turn),
            taper,
        );
    }
    w
}

/// A slender column from the origin up: a block, a ring, the shaft, a cup
/// and a block for what it carries.
pub(in crate::catalogue::items) fn column(coat: Coat, r: f32, high: f32) -> Icing {
    let mut w = Icing::new();
    let b = 0.9 * r;
    w.block(coat, [3.2 * r, b, 3.2 * r], [0.0, b / 2.0, 0.0]);
    w.block_turned(
        coat,
        [2.5 * r, b * 0.7, 2.5 * r],
        [0.0, b * 1.30, 0.0],
        quat_y(FRAC_PI_4),
    );
    let mut stem = shaft(coat, r, high - 2.9 * b, 0.16);
    stem.stump(
        coat,
        [3.1 * r, 1.5 * b, 3.1 * r],
        [0.0, high - 3.4 * b, 0.0],
        quat_x(PI),
        0.42,
    );
    w.set(&stem, [0.0, 1.4 * b, 0.0], id_quat());
    w.block(
        coat,
        [3.5 * r, b * 0.8, 3.5 * r],
        [0.0, high - 0.4 * b, 0.0],
    );
    w
}

/// A baluster `high` from the origin up: a square vase.
fn baluster(coat: Coat, high: f32) -> Icing {
    let wide = 0.115;
    let mut w = Icing::new();
    w.stump(
        coat,
        [wide, high * 0.20, wide],
        [0.0, high * 0.10, 0.0],
        quat_x(PI),
        0.50,
    );
    w.stump(
        coat,
        [wide, high * 0.62, wide],
        [0.0, high * 0.50, 0.0],
        id_quat(),
        0.62,
    );
    w.stump(
        coat,
        [wide * 0.92, high * 0.22, wide * 0.92],
        [0.0, high * 0.89, 0.0],
        quat_x(PI),
        0.50,
    );
    w
}

/// A balustrade `long` metres in the middle of X and `high`, its foot on the
/// origin's level: balusters between two rails, and a post with a ball on it
/// at either end if `posts`. Nothing of it is solid; [`rail`] is.
pub(in crate::catalogue::items) fn balustrade(
    coat: Coat,
    long: f32,
    high: f32,
    posts: bool,
) -> Icing {
    const APART: f32 = 0.235;
    let inner = if posts { long - 0.30 } else { long };
    let n = ((inner / APART).round() as usize).max(2);
    let mut w = Icing::new();
    let one = baluster(coat, high - 0.19);
    let all = row(&one, n, inner / n as f32);
    w.set(&all, [0.0, 0.10, 0.0], id_quat());
    w.block(coat, [inner, 0.10, 0.17], [0.0, 0.055, 0.0]);
    w.block(coat, [inner, 0.05, 0.13], [0.0, high - 0.105, 0.0]);
    w.block(coat, [inner, 0.065, 0.20], [0.0, high - 0.045, 0.0]);
    if posts {
        let mut post = Icing::new();
        post.block(coat, [0.212, high + 0.02, 0.212], [0.0, high / 2.0, 0.0]);
        post.block(coat, [0.27, 0.06, 0.27], [0.0, high + 0.03, 0.0]);
        post.set(&knob(coat, 0.10), [0.0, high + 0.14, 0.0], id_quat());
        for e in [-1.0, 1.0] {
            w.set(&post, [e * (long / 2.0 - 0.11), 0.0, 0.0], id_quat());
        }
    }
    w
}

/// What keeps a visitor behind a balustrade: a slim solid bar in the shadow
/// under its handrail.
pub(in crate::catalogue::items) fn rail(long: f32, high: f32, at: [f32; 3], yaw: f32) -> Generator {
    let mut bar = firm(slab(
        [long - 0.04, 0.045, 0.08],
        plus(at, [0.0, high - 0.15, 0.0]),
        WHITE,
    ));
    bar.transform.rotation = quat_y(yaw);
    bar
}

/// One hanging tongue `wide` across that starts at the origin's level and
/// ends round, `drop` below it.
fn tongue(wide: f32, drop: f32) -> Vec<P> {
    let h = wide / 2.0;
    let deep = (drop * 0.55).min(h * 1.1);
    let mut line = vec![[-h, 0.0], [-h, deep - drop]];
    line.extend((1..6).map(|i| {
        let a = PI * i as f32 / 6.0;
        [-h * a.cos(), deep - drop - deep * a.sin()]
    }));
    line.push([h, deep - drop]);
    line.push([h, 0.0]);
    line
}

/// `n` tongues side by side over `long` metres, in the two `coats` by turns,
/// hanging from the X axis and facing the front.
pub(in crate::catalogue::items) fn scallops(
    long: f32,
    drop: f32,
    n: usize,
    coats: [Coat; 2],
) -> Icing {
    let wide = long / n as f32;
    let one = |i: usize| {
        let mut w = Icing::new();
        // Every other one hangs a hair behind.
        w.sheet(
            coats[i],
            &tongue(wide * 1.004, drop * [1.0, 0.94][i]),
            0.004 * i as f32,
        );
        w
    };
    let mut w = Icing::new();
    let halves = [n.div_ceil(2), n / 2];
    for (i, count) in halves.into_iter().enumerate() {
        if count == 0 {
            continue;
        }
        let first = -long / 2.0 + wide * (i as f32 + 0.5);
        let middle = first + wide * (count as f32 - 1.0);
        w.set(
            &row(&one(i), count, 2.0 * wide),
            [middle, 0.0, 0.0],
            id_quat(),
        );
    }
    w
}

/// An awning in stripes: `out` from the wall, falling `fall`, its scalloped
/// skirt `skirt` deep. Its upper edge lies along X through the origin, and it
/// reaches to the front.
#[derive(Clone, Copy)]
pub(in crate::catalogue::items) struct Awning {
    pub wide: f32,
    pub out: f32,
    pub fall: f32,
    pub skirt: f32,
    pub stripes: usize,
    pub coats: [Coat; 2],
}

impl Awning {
    pub fn draw(&self) -> Icing {
        let wide = self.wide / self.stripes as f32;
        // Its cloth sags a little on its way.
        let run = [
            [0.0, 0.0],
            [self.out * 0.5, -self.fall * 0.62],
            [self.out, -self.fall],
        ];
        let stripe = |i: usize| {
            let mut w = Icing::new();
            for pair in run.windows(2) {
                let [[z0, y0], [z1, y1]] = [pair[0], pair[1]];
                let long = (z1 - z0).hypot(y1 - y0);
                let h = wide * 0.501;
                let turn = quat_x((z0 - z1).atan2(y1 - y0));
                w.sheet_turned(
                    self.coats[i],
                    &[[-h, 0.0], [h, 0.0], [h, long], [-h, long]],
                    [0.0, y0, -z0],
                    turn,
                );
            }
            w.sheet_turned(
                self.coats[i],
                &tongue(wide * 1.002, self.skirt),
                [0.0, -self.fall, -self.out],
                id_quat(),
            );
            w
        };
        let mut w = Icing::new();
        for (i, count) in [self.stripes.div_ceil(2), self.stripes / 2]
            .into_iter()
            .enumerate()
        {
            let first = -self.wide / 2.0 + wide * (i as f32 + 0.5);
            let middle = first + wide * (count as f32 - 1.0);
            w.set(
                &row(&stripe(i), count, 2.0 * wide),
                [middle, 0.0, 0.0],
                id_quat(),
            );
        }
        // Its cheeks, the rod it hangs from and the bar at its edge.
        for e in [-1.0, 1.0] {
            w.sheet_turned(
                self.coats[0],
                &[
                    [0.0, 0.0],
                    [self.out * 0.5, -self.fall * 0.62],
                    [self.out, -self.fall],
                    [0.0, -self.fall],
                ],
                [e * (self.wide / 2.0 - 0.012), 0.0, 0.0],
                quat_y(FRAC_PI_2),
            );
        }
        w.block(WHITE, [self.wide + 0.08, 0.07, 0.08], [0.0, 0.01, -0.02]);
        w.block(
            WHITE,
            [self.wide + 0.02, 0.035, 0.035],
            [0.0, -self.fall - 0.02, -self.out + 0.028],
        );
        w
    }
}

/// How an opening ends at its head.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::catalogue::items) enum Head {
    Flat,
    Round,
    /// So many foils.
    Foils(usize),
}

/// The line of a head over an opening `wide` across that springs at the
/// height `spring`, from its right end to its left, grown by `more`.
pub(in crate::catalogue::items) fn head_line(
    head: Head,
    wide: f32,
    spring: f32,
    more: f32,
) -> Vec<P> {
    let r = wide / 2.0 + more;
    match head {
        Head::Flat => vec![[r, spring + more], [-r, spring + more]],
        Head::Round => arc([0.0, spring], r, [0.0, PI], 11),
        Head::Foils(n) => {
            // The cusps lie on the half round; each foil is a half round of
            // its own between two of them.
            let step = PI / n as f32;
            let mut line = vec![[r, spring]];
            for i in 0..n {
                let middle = step * (i as f32 + 0.5);
                let [far, own] = [r * (step / 2.0).cos(), r * (step / 2.0).sin()];
                for k in 1..5 {
                    let a = middle - FRAC_PI_2 + PI * k as f32 / 5.0;
                    line.push([
                        far * middle.cos() + own * a.cos(),
                        spring + far * middle.sin() + own * a.sin(),
                    ]);
                }
                let cusp = step * (i as f32 + 1.0);
                line.push([r * cusp.cos(), spring + r * cusp.sin()]);
            }
            line
        }
    }
}

/// How high a head rises over its spring.
pub(in crate::catalogue::items) fn head_high(head: Head, wide: f32) -> f32 {
    head_line(head, wide, 0.0, 0.0)
        .iter()
        .map(|p| p[1])
        .fold(0.0, f32::max)
}

/// The wall over one arch: a panel `long` across from the spring to `top`,
/// `thick`, with the arch cut out of its middle, its soffit and a bead of
/// `bead` round it. It stands about the origin and faces the front.
#[derive(Clone, Copy)]
pub(in crate::catalogue::items) struct Arch {
    pub long: f32,
    pub wide: f32,
    pub spring: f32,
    pub top: f32,
    pub thick: f32,
    pub head: Head,
}

impl Arch {
    /// How wide it opens at its spring. Foils swell out past that, so it is
    /// less than `wide` where they would run out of the panel: an outline
    /// that crosses itself leaves its wall out.
    pub fn opening(&self) -> f32 {
        let line = head_line(self.head, 2.0, 0.0, 0.0);
        let most = |k: usize| line.iter().map(|p| p[k]).fold(0.0, f32::max);
        self.wide
            .min((self.long - 0.05) / most(0))
            .min(2.0 * (self.top - self.spring - 0.02) / most(1))
    }

    pub fn draw(&self, fill: Coat, bead: Coat) -> Icing {
        let mut w = Icing::new();
        let half = self.long / 2.0;
        let wide = self.opening();
        let mut panel = head_line(self.head, wide, self.spring, 0.0);
        panel.reverse();
        panel.insert(0, [-half, self.spring]);
        panel.push([half, self.spring]);
        panel.push([half, self.top]);
        panel.push([-half, self.top]);
        for z in [-0.5, 0.5] {
            w.sheet(fill, &panel, z * self.thick);
        }
        let mut line = head_line(self.head, wide, self.spring, 0.006);
        // Beside a wide ledge the bead runs on and closes it from below.
        if half - wide / 2.0 > 0.2 {
            line.insert(0, [half - 0.01, self.spring]);
            line.push([0.01 - half, self.spring]);
        }
        w.strap(bead, &line, [0.034; 2], self.thick + 0.05, 0.0);
        // Its ends and its top, or one sees between the sheets.
        w.block(
            fill,
            [self.long, 0.02, self.thick - 0.004],
            [0.0, self.top - 0.012, 0.0],
        );
        w
    }
}

/// A band of running waves, `n` crests over `long` metres and `high`, facing
/// the front about the origin.
pub(in crate::catalogue::items) fn waves(coat: Coat, long: f32, high: f32, n: usize) -> Icing {
    const CREST: [P; 18] = [
        [0.0, 0.0],
        [1.0, 0.0],
        [1.0, 0.06],
        [0.84, 0.15],
        [0.74, 0.30],
        [0.73, 0.50],
        [0.82, 0.61],
        [0.93, 0.57],
        [0.96, 0.45],
        [0.89, 0.40],
        [1.0, 0.47],
        [0.99, 0.66],
        [0.88, 0.82],
        [0.70, 0.88],
        [0.50, 0.80],
        [0.32, 0.58],
        [0.18, 0.28],
        [0.0, 0.06],
    ];
    let wide = long / n as f32;
    let crest = CREST.map(|[x, y]| [(x - 0.5) * wide, (y - 0.5) * high]);
    let mut one = Icing::new();
    one.sheet(coat, &crest, 0.0);
    row(&one, n, wide)
}

/// A scallop's shell, `r` from its hinge at the origin to its rim, opened
/// upward and facing the front: ribs in the two `coats` by turns, a knob at
/// the hinge.
pub(in crate::catalogue::items) fn shell(
    r: f32,
    ribs: usize,
    coats: [Coat; 2],
    hinge: Coat,
) -> Icing {
    const SPREAD: f32 = 1.28;
    let step = 2.0 * SPREAD / ribs as f32;
    let mut w = Icing::new();
    for i in 0..ribs {
        let a = -SPREAD + step * (i as f32 + 0.5);
        let far = r * (1.0 - 0.20 * (a / SPREAD).powi(2));
        let wide = 2.0 * far * 0.88 * (step / 2.0).tan() * 1.04;
        let deep = r * [0.15, 0.115][i % 2];
        let along = |l: f32| [l * a.sin(), l * a.cos(), 0.0];
        let turn = quat_z(-a);
        let long = far * 0.80;
        // Wider outward: its foot is at the rim.
        w.stump(
            coats[i % 2],
            [wide, long, deep],
            along(far * 0.08 + long / 2.0),
            quat_mul(turn, quat_z(PI)),
            0.86,
        );
        w.stump(
            coats[i % 2],
            [wide, far * 0.12, deep],
            along(far * 0.94),
            turn,
            0.42,
        );
    }
    w.block(hinge, [r * 0.42, r * 0.13, r * 0.17], [0.0, r * 0.05, 0.0]);
    w.set(
        &knob(hinge, r * 0.11),
        [0.0, r * 0.14, -r * 0.04],
        id_quat(),
    );
    w
}

/// A five-armed starfish, facing the front about the origin.
pub(in crate::catalogue::items) fn starfish(r: f32, coat: Coat) -> Icing {
    let mut arm = Icing::new();
    arm.stump(
        coat,
        [r * 0.52, r, r * 0.22],
        [0.0, r * 0.46, 0.0],
        id_quat(),
        0.72,
    );
    let mut w = Icing::new();
    w.dialled(&arm, 5);
    w
}

/// A window that stands on the origin in a wall whose face is z = 0, `wide`
/// and up to `spring` before its head: a room behind it, curtains drawn back
/// in it, white bars, a frame that stands out, a sill. With `shutters` it has
/// a louvred pair folded back.
pub(in crate::catalogue::items) fn window(
    [wide, spring]: [f32; 2],
    head: Head,
    rows: usize,
    shutters: Option<Coat>,
) -> Icing {
    let r = wide / 2.0;
    let rise = head_high(head, wide);
    let mut w = Icing::new();
    let mut pane = head_line(head, wide, spring, 0.0);
    pane.push([-r, 0.0]);
    pane.push([r, 0.0]);
    w.sheet(Coat::Room, &pane, -0.006);
    let top = spring + 0.4 * rise;
    for e in [-1.0, 1.0] {
        let fold = [
            [e * r * 0.98, top],
            [e * r * 0.30, top],
            [e * r * 0.72, spring * 0.42],
            [e * r * 0.80, spring * 0.10],
            [e * r * 0.98, spring * 0.10],
        ];
        w.sheet(Coat::Paint(Hue::Cream), &fold, -0.0105);
    }
    let bar = 0.040;
    let high = spring + rise * 0.96;
    w.block(WHITE, [bar * 1.4, high, bar], [0.0, high / 2.0, -0.030]);
    for i in 1..=rows {
        let y = spring * i as f32 / rows as f32;
        if i == rows && head == Head::Flat {
            break;
        }
        w.block(WHITE, [wide, bar * 0.8, bar * 0.8], [0.0, y, -0.030]);
    }
    let band = (wide * 0.10).clamp(0.08, 0.16);
    let mut path = vec![[r + band * 0.36, 0.0]];
    path.extend(head_line(head, wide, spring, band * 0.36));
    path.push([-r - band * 0.36, 0.0]);
    w.strap(WHITE, &path, [band; 2], 0.22, 0.0);
    w.block(
        WHITE,
        [wide + 3.4 * band, 0.085, 0.34],
        [0.0, -0.035, -0.01],
    );
    if let Some(coat) = shutters {
        let mut leaf = Icing::new();
        let (lw, lh) = (r - 0.02, spring - 0.04);
        leaf.block(coat, [lw, lh, 0.05], [0.0, lh / 2.0, 0.0]);
        let slats = ((lh / 0.17) as usize).max(3);
        let mut slat = Icing::new();
        slat.block_turned(
            coat,
            [lw - 0.12, 0.085, 0.03],
            [0.0, 0.0, 0.0],
            quat_x(0.55),
        );
        for i in 0..slats {
            let y = 0.10 + (lh - 0.20) * (i as f32 + 0.5) / slats as f32;
            leaf.set(&slat, [0.0, y, -0.030], id_quat());
        }
        for e in [-1.0, 1.0] {
            let x = e * (r + band * 1.15 + lw / 2.0);
            w.set(&leaf, [x, 0.02, -0.035], id_quat());
        }
    }
    w
}

/// A pair of glazed doors standing on the origin in a wall whose face is
/// z = 0: painted leaves with glass over a panel, a frame, a fanlight in its
/// head.
pub(in crate::catalogue::items) fn door([wide, spring]: [f32; 2], head: Head, coat: Coat) -> Icing {
    let r = wide / 2.0;
    let mut w = Icing::new();
    let mut pane = head_line(head, wide, spring, 0.0);
    pane.push([-r, 0.0]);
    pane.push([r, 0.0]);
    w.sheet(Coat::Room, &pane, -0.006);
    let mut leaf = Icing::new();
    let lw = r - 0.015;
    leaf.block(coat, [lw, spring * 0.36, 0.07], [0.0, spring * 0.18, 0.0]);
    leaf.block(
        WHITE,
        [lw * 0.62, spring * 0.20, 0.03],
        [0.0, spring * 0.18, -0.035],
    );
    for x in [-1.0, 1.0] {
        leaf.block(
            coat,
            [lw * 0.17, spring * 0.64, 0.062],
            [x * lw * 0.407, spring * 0.665, 0.0],
        );
    }
    leaf.block(coat, [lw, spring * 0.07, 0.068], [0.0, spring * 0.965, 0.0]);
    for y in [0.52, 0.70, 0.84] {
        leaf.block(WHITE, [lw * 0.70, 0.026, 0.036], [0.0, spring * y, 0.0]);
    }
    for e in [-1.0, 1.0] {
        w.set(&leaf, [e * r / 2.0, 0.0, -0.045], id_quat());
        w.block(
            Coat::Gold,
            [0.032, 0.17, 0.09],
            [e * 0.060, spring * 0.46, -0.075],
        );
    }
    let rise = head_high(head, wide);
    if rise > 0.0 {
        w.block(WHITE, [wide, 0.09, 0.10], [0.0, spring + 0.02, -0.040]);
        for a in [0.5, 1.0, 1.5, 2.0, 2.5] {
            let (s, c) = (PI * a / 3.0).sin_cos();
            w.bar(
                WHITE,
                [0.0, spring + 0.02, -0.030],
                [c * rise * 0.92, spring + s * rise * 0.92, -0.030],
                0.032,
            );
        }
    }
    let band = (wide * 0.10).clamp(0.10, 0.20);
    let mut path = vec![[r + band * 0.36, 0.0]];
    path.extend(head_line(head, wide, spring, band * 0.36));
    path.push([-r - band * 0.36, 0.0]);
    w.strap(WHITE, &path, [band; 2], 0.26, 0.0);
    w
}

/// A cornice round a box `size` across and deep: three white courses, each
/// wider than the one below, their foot at `at`, and tongues hanging under
/// them. Plain boxes and drawings, for `bind`.
pub(in crate::catalogue::items) fn cornice(
    [w, d]: [f32; 2],
    at: [f32; 3],
    out: f32,
    drop: f32,
) -> Vec<Generator> {
    let mut parts = Vec::new();
    let mut y = 0.0;
    for (share, high) in [(0.40, 0.30), (0.72, 0.34), (1.0, 0.36)] {
        let more = 2.0 * out * share;
        let high = high * out * 1.4;
        parts.push(slab(
            [w + more, high, d + more],
            plus(at, [0.0, y + high / 2.0, 0.0]),
            WHITE,
        ));
        y += high - 0.004;
    }
    if drop > 0.0 {
        let [fw, fd] = [w + 0.05, d + 0.05];
        let sides = [
            (fw, [0.0, 0.0, -fd / 2.0], 0.0),
            (fd, [fw / 2.0, 0.0, 0.0], -FRAC_PI_2),
            (fw, [0.0, 0.0, fd / 2.0], PI),
            (fd, [-fw / 2.0, 0.0, 0.0], FRAC_PI_2),
        ];
        let tongues = |long: f32| ((long / (drop * 1.15)).round() as usize).max(3);
        for (long, from, yaw) in sides {
            let edge = scallops(long, drop, tongues(long), [WHITE; 2]);
            parts.push(edge.part(plus(at, plus(from, [0.0, 0.03, 0.0])), quat_y(yaw)));
        }
    }
    parts
}

/// How high [`cornice`] is, `out` its reach.
pub(in crate::catalogue::items) fn cornice_high(out: f32) -> f32 {
    1.4 * out - 0.012
}

/// Solid steps `wide` across that climb from the ground to `top`, their
/// uppermost edge at `at` on Z, coming from the front turned by `yaw`: each
/// a block down to the ground in the first of the two `coats`, its tread in
/// the second.
pub(in crate::catalogue::items) fn steps(
    at: [f32; 3],
    yaw: f32,
    wide: f32,
    rise: usize,
    tread: f32,
    coats: [Coat; 2],
) -> Vec<Generator> {
    let [_, top, _] = at;
    let one = top / (rise as f32 + 1.0);
    let turn = quat_y(yaw);
    let mut parts = Vec::new();
    for i in 0..rise {
        let y = one * (i as f32 + 1.0);
        let out = tread * (rise - i) as f32;
        // Every block runs back under the floor it climbs to.
        let long = out + 0.25 - 0.03 * i as f32;
        let mid = turned(turn, [0.0, 0.0, long / 2.0 - out]);
        let mut block = firm(slab(
            [wide - 0.02 * i as f32, y + 0.30, long],
            [at[0] + mid[0], (y - 0.30) / 2.0, at[2] + mid[2]],
            coats[0],
        ));
        block.transform.rotation = turn;
        parts.push(block);
        let lip = turned(turn, [0.0, 0.0, -out - 0.02 + tread / 2.0]);
        let mut edge = slab(
            [wide + 0.06, 0.055, tread + 0.05],
            [at[0] + lip[0], y - 0.012, at[2] + lip[2]],
            coats[1],
        );
        edge.transform.rotation = turn;
        parts.push(edge);
    }
    parts
}

/// An urn with a ball of flowers, `high` from the origin up.
pub(in crate::catalogue::items) fn urn(high: f32, flowers: Option<Coat>) -> Icing {
    let h = high;
    let mut w = Icing::new();
    w.block(WHITE, [0.42 * h, 0.10 * h, 0.42 * h], [0.0, 0.05 * h, 0.0]);
    for (i, turn) in [0.0, FRAC_PI_4].into_iter().enumerate() {
        let k = 1.0 - 0.01 * i as f32;
        let up = quat_y(turn);
        let over = quat_mul(up, quat_x(PI));
        let one = |w: f32| w * h * k;
        w.stump(
            WHITE,
            [one(0.30), 0.14 * h, one(0.30)],
            [0.0, 0.16 * h, 0.0],
            up,
            0.55,
        );
        w.stump(
            WHITE,
            [one(0.58), 0.34 * h, one(0.58)],
            [0.0, 0.38 * h, 0.0],
            over,
            0.70,
        );
        w.stump(
            WHITE,
            [one(0.66), 0.09 * h, one(0.66)],
            [0.0, 0.585 * h, 0.0],
            over,
            0.16,
        );
    }
    match flowers {
        Some(coat) => {
            w.set(&knob(Coat::Leaf, 0.31 * h), [0.0, 0.72 * h, 0.0], id_quat());
            for i in 0..7 {
                let turn = TAU * i as f32 / 7.0;
                let up = 0.66 + 0.13 * (i % 3) as f32;
                let out = 0.30 - 0.07 * (i % 3) as f32;
                w.stump(
                    coat,
                    [0.15 * h, 0.11 * h, 0.15 * h],
                    [out * h * turn.cos(), (up + 0.08) * h, out * h * turn.sin()],
                    quat_y(turn),
                    0.4,
                );
            }
        }
        None => {
            w.set(&knob(WHITE, 0.19 * h), [0.0, 0.78 * h, 0.0], id_quat());
        }
    }
    w
}

/// A slope of a roof: a slab `wide` across and `thick`, its upper face's
/// middle line from `low` to `high`, its courses lying level.
pub(in crate::catalogue::items) fn slope(
    low: [f32; 3],
    high: [f32; 3],
    [wide, thick]: [f32; 2],
    coat: impl Into<SovereignMaterialSettings>,
) -> Generator {
    let [a, b] = [Vec3::from(low), Vec3::from(high)];
    // Down the slope is the slab's +Z, along its courses the X.
    let down = a - b;
    let along = Vec3::Y.cross(down).normalize();
    let out = down.cross(along).normalize();
    let mut part = slab(
        [wide, thick, down.length()],
        ((a + b) / 2.0 - out * thick / 2.0).to_array(),
        coat,
    );
    part.transform.rotation = basis(along.to_array(), out.to_array());
    part
}

/// A panel of white lattice `long` by `high` that stands on the origin and
/// faces the front: what closes the foot of a veranda.
pub(in crate::catalogue::items) fn lattice(coat: Coat, long: f32, high: f32) -> Icing {
    let mut w = Icing::new();
    let n = ((long / 0.24).round() as usize).max(2);
    let step = long / n as f32;
    let mut mesh = Icing::new();
    let rows = ((high / step).round() as usize).max(1);
    let up = high / rows as f32;
    for k in 0..rows {
        let y = up * k as f32;
        mesh.bar(
            coat,
            [-step / 2.0, y, 0.0],
            [step / 2.0, y + up, 0.0],
            0.026,
        );
        mesh.bar(
            coat,
            [step / 2.0, y, 0.008],
            [-step / 2.0, y + up, 0.008],
            0.026,
        );
    }
    w.set(&row(&mesh, n, step), [0.0; 3], id_quat());
    for y in [0.03, high - 0.03] {
        w.block(coat, [long, 0.07, 0.05], [0.0, y, -0.006]);
    }
    w
}

/// The verge of a gable whose half width is `half` and whose height is
/// `rise`, its ridge at the origin: boards with tongues along both slopes,
/// and in the peak a sunburst over a scalloped tie. Its depths leave 2 mm
/// between any two faces that look the same way.
pub(in crate::catalogue::items) fn verge(
    half: f32,
    rise: f32,
    drop: f32,
    coats: [Coat; 2],
) -> Icing {
    let long = half.hypot(rise);
    let lean = rise.atan2(half);
    let mut w = Icing::new();
    let n = (long / (drop * 1.1)).round() as usize;
    let edge = scallops(long, drop, n, coats);
    for e in [-1.0, 1.0] {
        let turn = quat_z(-e * lean);
        let middle = [e * half / 2.0, -rise / 2.0, 0.006 * e];
        w.set(&edge, middle, turn);
        w.block_turned(
            coats[0],
            [long, 0.13, 0.055],
            plus(middle, [0.0, 0.03, 0.011]),
            turn,
        );
    }
    // The sunburst.
    let down = 0.36 * rise;
    let r = down * half / rise;
    w.block(coats[0], [2.0 * r, 0.075, 0.06], [0.0, -down - 0.02, 0.012]);
    w.set(
        &scallops(1.7 * r, 0.7 * drop, 7, [coats[0]; 2]),
        [0.0, -down - 0.03, 0.0],
        id_quat(),
    );
    let sun = 0.30 * down;
    w.strap(
        coats[0],
        &arc([0.0, -down], sun, [0.0, PI], 7),
        [0.045; 2],
        0.05,
        0.012,
    );
    for i in 1..8 {
        let a = PI * i as f32 / 8.0;
        let (s, c) = a.sin_cos();
        // To the slope over it.
        let far = down / (s + c.abs() * rise / half) * 0.99;
        w.bar(
            coats[0],
            [sun * c, sun * s - down, 0.018],
            [far * c, far * s - down, 0.018],
            0.034,
        );
    }
    w
}
