//! One piece of the market in few draws (#972). A part is one draw, and a
//! node of rules is one draw a coat, so what counts is how often a coat turns
//! up. [`bind`](crate::catalogue::items::util::bind) fills its books in the
//! order of a list, and a list that goes from stall to stall puts every coat
//! into every book. [`packed`] sorts first: it takes the small things apart
//! into rods, drums and boxes, lays each to its coat, and binds the lot, so
//! a coat costs one draw however much of the piece wears it.

use crate::catalogue::items::util::{bind_walls, id_quat, plus, slab, tipped, turned};
use crate::pds::{Generator, GeneratorKind, SovereignMaterialSettings, TransformData};

use super::coats::Coat;
use super::tubes::{Call, Sketch};

/// The most bytes of calls in one part, for a book to have room for two.
const PAGE: usize = 5_000;
/// The bytes of rules that surely fit one book together.
const SHELF: usize = 13_600;

/// Whether a part is only a shape at a place: nothing hangs on it, moves,
/// sounds or shines, and it is as wide as it is long.
fn still(part: &Generator) -> bool {
    let bare = Generator {
        transform: part.transform.clone(),
        ..Generator::from_kind(part.kind.clone())
    };
    let [a, b, c] = part.transform.scale.0;
    *part == bare && a == b && b == c
}

/// `part` in other coats: each first one of `paint` becomes the second.
fn repaint(part: &mut Generator, paint: &[[SovereignMaterialSettings; 2]]) {
    let new = |coat: &mut SovereignMaterialSettings| {
        if let Some([_, to]) = paint.iter().find(|[from, _]| *from == *coat) {
            *coat = to.clone();
        }
    };
    if let GeneratorKind::Shape { materials, .. } = &mut part.kind {
        materials.values_mut().for_each(new);
    } else if let Some(common) = part.kind.common_mut() {
        new(&mut common.material);
    }
}

/// What a still part comes to in the piece's own frame, and what of it only
/// a frame of its own can say, for it lies askew.
fn apart(part: &Generator) -> Option<[Sketch; 2]> {
    let TransformData {
        translation,
        rotation,
        scale,
    } = &part.transform;
    let (at, turn, by) = (translation.0, *rotation, scale.0[0]);
    let to = |v: [f32; 3]| plus(at, turned(turn, v.map(|v| v * by)));
    let level = turn == id_quat();
    let mut open = Sketch::default();
    let mut askew = Sketch::default();
    match &part.kind {
        GeneratorKind::Shape {
            grammar_source,
            materials,
            ..
        } => {
            for (coat, call) in Sketch::read(grammar_source, materials)? {
                match call.sized(by).rod_ends() {
                    Some([a, b]) => {
                        let ends = [a, b].map(|end| plus(at, turned(turn, end)));
                        open.tapered(&coat, ends, call.sized(by).rod_radii());
                    }
                    None if level => open.push(&coat, call.sized(by).moved(at)),
                    None => askew.push(&coat, call.sized(by)),
                }
            }
        }
        kind => {
            let common = kind.common()?;
            if common.solid {
                return None;
            }
            let coat = &common.material;
            match kind {
                GeneratorKind::Superellipsoid {
                    half_extents,
                    exponent_ns,
                    ..
                } => {
                    let half = half_extents.0.map(|v| v * by);
                    let (into, middle) = if level {
                        (&mut open, at)
                    } else {
                        (&mut askew, [0.0; 3])
                    };
                    into.lump(coat, middle, half, exponent_ns.0 > 0.6);
                }
                GeneratorKind::Torus {
                    minor_radius,
                    major_radius,
                    ..
                } => {
                    let r = major_radius.0;
                    let n = if r * by > 0.3 { 16 } else { 12 };
                    let spot = |i: usize| {
                        let (s, c) = (std::f32::consts::TAU * i as f32 / n as f32).sin_cos();
                        to([r * c, 0.0, r * s])
                    };
                    for i in 0..n {
                        let cord = minor_radius.0 * by;
                        open.tapered(coat, [spot(i), spot(i + 1)], [cord; 2]);
                    }
                }
                GeneratorKind::Spine { points, .. } => {
                    let run: Vec<[f32; 4]> = points
                        .iter()
                        .map(|p| {
                            let [x, y, z] = p.position.0;
                            [x, y, z, p.radius.0 * by]
                        })
                        .collect();
                    for pair in smooth(&run).windows(2) {
                        let ends = [pair[0], pair[1]].map(|[x, y, z, _]| to([x, y, z]));
                        open.tapered(coat, ends, [pair[0][3], pair[1][3]]);
                    }
                }
                _ => return None,
            }
        }
    }
    Some([open, askew])
}

/// The curve a limb's spine takes through its stations, in short lengths.
fn smooth(run: &[[f32; 4]]) -> Vec<[f32; 4]> {
    if run.len() < 3 {
        return run.to_vec();
    }
    const FINE: usize = 3;
    let last = run.len() - 1;
    let get = |i: usize, by: isize| run[i.saturating_add_signed(by).min(last)];
    let mut out = Vec::new();
    for i in 0..last {
        let [a, b, c, d] = [get(i, -1), get(i, 0), get(i, 1), get(i, 2)];
        for k in 0..FINE {
            let t = k as f32 / FINE as f32;
            out.push([0, 1, 2, 3].map(|j| {
                0.5 * (2.0 * b[j]
                    + (c[j] - a[j]) * t
                    + (2.0 * a[j] - 5.0 * b[j] + 4.0 * c[j] - d[j]) * t * t
                    + (3.0 * b[j] - a[j] - 3.0 * c[j] + d[j]) * t * t * t)
            }));
        }
    }
    out.push(run[last]);
    out
}

/// A box with its edges worn as the plain box it nearly is, which a book
/// holds; one that leans stays as it is.
fn squared(part: Generator) -> Generator {
    let GeneratorKind::Bevel { size, common, .. } = &part.kind else {
        return part;
    };
    if common.torture != Default::default() || !still(&part) {
        return part;
    }
    let mut plain = slab(size.0, [0.0; 3], common.material.clone());
    if let Some(new) = plain.kind.common_mut() {
        new.solid = common.solid;
    }
    plain.transform = part.transform;
    plain
}

/// `parts` in as few draws as their coats allow, first repainted by `paint`:
/// a small thing's colour that nobody would miss need not cost a draw.
pub(super) fn packed(parts: Vec<Generator>, paint: &[(Coat, Coat)]) -> Vec<Generator> {
    let paint: Vec<[SovereignMaterialSettings; 2]> = paint
        .iter()
        .map(|(from, to)| [(*from).into(), (*to).into()])
        .collect();
    let mut open = Sketch::default();
    // Every other part with the coat it is laid to; what stays alone has none.
    let mut rest: Vec<(Option<SovereignMaterialSettings>, Generator)> = Vec::new();
    for part in parts {
        let mut part = squared(part);
        repaint(&mut part, &paint);
        let Some([level, askew]) = still(&part).then(|| apart(&part)).flatten() else {
            let coat = part.kind.common().map(|c| c.material.clone());
            rest.push((coat, part));
            continue;
        };
        for (coat, call) in level.calls() {
            open.push(coat, call.clone());
        }
        let turn = part.transform.rotation;
        for (coat, one) in askew.by_coat(PAGE) {
            let lone = tipped(one.at(part.transform.translation.0), turn);
            rest.push((Some(coat), lone));
        }
    }
    let mut laid: Vec<(SovereignMaterialSettings, Vec<Generator>)> = Vec::new();
    let mut out = Vec::new();
    let pages = open.by_coat(PAGE).into_iter();
    let pages = pages.map(|(coat, one)| (Some(coat), one.centred()));
    for (coat, part) in pages.chain(rest) {
        let Some(coat) = coat else {
            out.push(part);
            continue;
        };
        match laid.iter_mut().find(|(known, _)| *known == coat) {
            Some((_, some)) => some.push(part),
            None => laid.push((coat, vec![part])),
        }
    }
    let laid = laid.into_iter().map(|(_, some)| some).collect();
    out.extend(shelved(laid).into_iter().flat_map(bind_walls));
    out.iter_mut().for_each(shorten);
    out
}

/// The parts of each coat, `laid`, on shelves of about a book each, the
/// largest first: a coat that starts at one book's end and runs on in the
/// next would cost a draw in both.
fn shelved(mut laid: Vec<Vec<Generator>>) -> Vec<Vec<Generator>> {
    let bytes = |some: &Vec<Generator>| -> usize {
        some.iter()
            .map(|part| match &part.kind {
                GeneratorKind::Shape { grammar_source, .. } => grammar_source.len(),
                _ => 60,
            })
            .sum()
    };
    laid.sort_by_key(|some| std::cmp::Reverse(bytes(some)));
    let mut shelves: Vec<(usize, Vec<Generator>)> = Vec::new();
    for some in laid {
        let long = bytes(&some);
        match shelves.iter_mut().find(|(room, _)| *room >= long) {
            Some((room, shelf)) => {
                *room -= long;
                shelf.extend(some);
            }
            None => shelves.push((SHELF.saturating_sub(long), some)),
        }
    }
    shelves.into_iter().map(|(_, shelf)| shelf).collect()
}

/// `.5` for `0.5` all through a node's rules: a fifteenth of their bytes.
fn shorten(part: &mut Generator) {
    let GeneratorKind::Shape { grammar_source, .. } = &mut part.kind else {
        return;
    };
    let mut short = String::with_capacity(grammar_source.len());
    let mut before = ' ';
    let mut rest = grammar_source.chars().peekable();
    while let Some(c) = rest.next() {
        let inside = before.is_alphanumeric() || before == '.' || before == '_';
        if c != '0' || inside || rest.peek() != Some(&'.') {
            short.push(c);
        }
        before = c;
    }
    *grammar_source = short;
}

impl Call {
    /// A rod's two ends, if this is one.
    fn rod_ends(&self) -> Option<[[f32; 3]; 2]> {
        let v = &self.given;
        matches!(self.shape, "N" | "K").then(|| {
            let a = [v[0], v[1], v[2]];
            [a, plus(a, [v[3], v[4], v[5]])]
        })
    }

    /// How thick a rod is at both its ends.
    fn rod_radii(&self) -> [f32; 2] {
        let (r, narrower) = (self.given[6], self.given.get(7).copied());
        [r, r * (1.0 - narrower.unwrap_or(0.0))]
    }
}
